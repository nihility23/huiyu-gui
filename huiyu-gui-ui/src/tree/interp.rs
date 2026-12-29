//!  组：`{{}}` 绑定表达式的子词法器 + 递归下降解析器 + 求值器
//!
//! 落点与理由见 `huiyu-gui/roadmap/Roadmap.md` 的  章（A1/A2/A4/A5/C2/C3）。要点：
//!
//! - **不进主词法器**：DSL 主词法（`tokenizer.rs`）的 skip 表把 `；` 与空白当属性分隔符，
//!   且 Ident 类不含 `+ * / ( )`，未识别字符直接 `panic`。故 `{{...}}` 整段由主词法器以
//!   `Token::InterpRaw` 原样吞下，**内部**再由本文件自有的子词法器处理，互不污染。
//! - **语法边界写死**：表达式内不得出现 `}` 字符（`{{` 的匹配正则即 `[^{}]*`）。
//! - **零新依赖**：语法封闭、无扩展需求，不引 pest/nom（wasm 体积与四端一致性代价）。
//! - **绝不 panic**：所有失败路径都走 [`Diag`]，由调用侧 `warn_once` 后**保持属性原值**。
//! - **作用域（C3）**：表达式只看**视图字段**；行模板的 `$field` / `@` 前缀不参与求值，
//!   命中即出定向诊断，避免 designer `框架改造与待确认能力.md` §2.4 记录的混用坑。

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, RwLock};

use huiyu_gui_common::Value;

// ======================== 1. 诊断 ========================

/// 表达式编译期/运行期的统一诊断载体。
///
/// `offset` 是相对**被解析的那段表达式原文**的字节偏移；模板混排（[`render_template`]）
/// 会把标记内的偏移换算回整串坐标，便于编辑器/日志定位。
#[derive(Debug, Clone, PartialEq)]
pub struct Diag {
    /// 人读诊断文本
    pub message: String,
    /// 出错位置（字节偏移）
    pub offset: usize,
}

impl Diag {
    fn at(offset: usize, message: impl Into<String>) -> Self {
        Self { message: message.into(), offset }
    }
}

// ======================== 2. AST ========================

/// 二元运算符（A2 语法域定死，无扩展位）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

/// 一期函数白名单（定长表；未知名 ⇒ 诊断，不做动态注册）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    Min,
    Max,
    Abs,
    Clamp,
    Round,
    Floor,
    Ceil,
    Sgn,
    Len,
    Upper,
    Lower,
    Trim,
    Fmt,
    /// 按当前语言翻译源串（`tr("确定")`，源串即 key）
    Tr,
    /// 翻译 + `{0}`/`{1}`… 占位符替换（`tr_fmt("你好 {0}"name)`）
    TrFmt,
}

impl Function {
    /// 白名单全表（文档与诊断文本都由此派生，避免两处手抄漂移）
    pub const ALL: &'static [Function] = &[
        Function::Min,
        Function::Max,
        Function::Abs,
        Function::Clamp,
        Function::Round,
        Function::Floor,
        Function::Ceil,
        Function::Sgn,
        Function::Len,
        Function::Upper,
        Function::Lower,
        Function::Trim,
        Function::Fmt,
        Function::Tr,
        Function::TrFmt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Function::Min => "min",
            Function::Max => "max",
            Function::Abs => "abs",
            Function::Clamp => "clamp",
            Function::Round => "round",
            Function::Floor => "floor",
            Function::Ceil => "ceil",
            Function::Sgn => "sgn",
            Function::Len => "len",
            Function::Upper => "upper",
            Function::Lower => "lower",
            Function::Trim => "trim",
            Function::Fmt => "fmt",
            Function::Tr => "tr",
            Function::TrFmt => "tr_fmt",
        }
    }

    pub fn from_name(s: &str) -> Option<Function> {
        Function::ALL.iter().find(|f| f.name() == s).copied()
    }

    /// 实参个数区间（`(下界, 上界)`，`usize::MAX` = 可变长）
    pub fn arity(self) -> (usize, usize) {
        match self {
            Function::Min | Function::Max => (1, usize::MAX),
            Function::Clamp => (3, 3),
            Function::Fmt => (2, 2),
            // tr_fmt：首参为待译 key，其后为可变长实参（至少 2 个：key + 1 个占位实参）
            Function::TrFmt => (2, usize::MAX),
            _ => (1, 1),
        }
    }

    /// 白名单文本（诊断用）
    pub fn whitelist_text() -> &'static str {
        "min max abs clamp round floor ceil sgn len upper lower trim fmt tr tr_fmt"
    }
}

/// 表达式语法树。求值结果统一复用 `huiyu_gui_common::value::Value`（A3：不新建第三套值类型）。
#[derive(Debug, Clone, PartialEq)]
pub enum Ast {
    Num(f64),
    Str(String),
    Bool(bool),
    /// 视图字段名（值恒按**文本**取回，不做二次类型猜测）
    Field(String),
    Not(Box<Ast>),
    Neg(Box<Ast>),
    Binary(BinOp, Box<Ast>, Box<Ast>),
    Ternary(Box<Ast>, Box<Ast>, Box<Ast>),
    Call(Function, Vec<Ast>),
}

// ======================== 3. 子词法器 ========================

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Op(&'static str),
}

/// 运算符表：**最长优先**排列（`<=` 必须先于 `<`，`!=` 先于 `!`），逐项 `starts_with` 匹配。
const OPS: &[&str] = &[
    "<=", ">=", "==", "!=", "&&", "||",
    "+", "-", "*", "/", "%", "<", ">", "(", ")", "?", ":", ",", "!",
];

/// 表达式内的标识符类：`[A-Za-z_][A-Za-z0-9_]*`。
///
/// 刻意**不含** `-` `$` `@`：
/// - `-` 是减法运算符（`{{w-20}}` 按减法解，比旧「静默空值」更符合意图）；
/// - `$` / `@` 前缀属行模板与回调作用域，一期不参与表达式求值（C3 定向诊断）。
fn is_ident_char(c: u8, first: bool) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || (!first && c.is_ascii_digit())
}

/// 纯字段名判定：`tokenizer.rs` 用它决定产出 `AttrValue::Interpolation`（纯字段，语义与历史
/// 完全一致 ⇒ 既有页面零行为变化）还是 `AttrValue::Expression`。
pub fn is_pure_field(inner: &str) -> bool {
    let b = inner.as_bytes();
    if b.is_empty() {
        return false;
    }
    if !is_ident_char(b[0], true) {
        return false;
    }
    b[1..].iter().all(|c| is_ident_char(*c, false))
}

/// 表达式子词法器。整段失败都以 [`Diag`] 返回，绝不 panic。
fn lex(src: &str) -> Result<Vec<(Tok, usize)>, Diag> {
    let b = src.as_bytes();
    let mut out: Vec<(Tok, usize)> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        // 空白：表达式内部自由跳过（**不**继承主词法器 skip 表，故 `,` 在此是实参分隔符）
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // 数字字面量：`123` / `1.5`（不支持指数与后缀单位——单位属 DSL 属性值层）
        if c.is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text = &src[start..i];
            let v: f64 = text
                .parse()
                .map_err(|_| Diag::at(start, format!("数字字面量无效: {text}")))?;
            out.push((Tok::Num(v), start));
            continue;
        }
        // 行模板/回调前缀：一期明确不参与表达式求值 ⇒ 定向诊断（C3）
        if c == b'$' || c == b'@' {
            return Err(Diag::at(
                i,
                "表达式只认视图字段名：`$field` / `@` 前缀属行模板与回调作用域，一期不参与表达式求值",
            ));
        }
        // 标识符：字段名 / `true` `false` / 函数名
        if is_ident_char(c, true) {
            let start = i;
            while i < b.len() && is_ident_char(b[i], false) {
                i += 1;
            }
            out.push((Tok::Ident(src[start..i].to_string()), start));
            continue;
        }
        // 字符串字面量：单双引号皆可，支持最小转义 `\\` `\"` `\'` `\n` `\t`
        if c == b'"' || c == b'\'' {
            let start = i;
            let quote = c;
            i += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < b.len() {
                if b[i] == b'\\' {
                    i += 1;
                    match b.get(i).copied() {
                        Some(b'n') => s.push('\n'),
                        Some(b't') => s.push('\t'),
                        // 其余转义（`\\` `\"` `\'`）按字面输出
                        Some(x) => s.push(x as char),
                        None => return Err(Diag::at(start, "字符串字面量未闭合")),
                    }
                    i += 1;
                    continue;
                }
                if b[i] == quote {
                    i += 1;
                    closed = true;
                    break;
                }
                // 非 ASCII 内容（中文等）按字符边界推进
                let ch = src[i..].chars().next().unwrap_or('\u{0}');
                s.push(ch);
                i += ch.len_utf8();
            }
            if !closed {
                return Err(Diag::at(start, "字符串字面量未闭合"));
            }
            out.push((Tok::Str(s), start));
            continue;
        }
        // 运算符（最长优先）
        let mut hit = false;
        for op in OPS {
            if src[i..].starts_with(op) {
                out.push((Tok::Op(op), i));
                i += op.len();
                hit = true;
                break;
            }
        }
        if hit {
            continue;
        }
        let ch = src[i..].chars().next().unwrap_or('?');
        return Err(Diag::at(i, format!("表达式不支持的字符 `{ch}`")));
    }
    Ok(out)
}

// ======================== 4. 递归下降解析器 ========================

/// 优先级由低到高：三元 ⇒ `||` ⇒ `&&` ⇒ 等值 ⇒ 关系 ⇒ 加减 ⇒ 乘除模 ⇒ 一元 ⇒ 原子。
/// 三元与括号内的假分支均**右结合**（`a ? b : c ? d : e` ≡ `a ? b : (c ? d : e)`）。
struct Parser<'t> {
    toks: &'t [(Tok, usize)],
    pos: usize,
}

impl<'t> Parser<'t> {
    fn peek(&self) -> Option<&'t Tok> {
        self.toks.get(self.pos).map(|t| &t.0)
    }

    /// 当前 token 的偏移；已到末尾时退回首 token（诊断定位用，不参与语义）
    fn here(&self) -> usize {
        match self.toks.get(self.pos) {
            Some((_, o)) => *o,
            None => self.toks.last().map(|(_, o)| *o).unwrap_or(0),
        }
    }

    fn eat(&mut self, op: &str) -> bool {
        if matches!(self.peek(), Some(Tok::Op(o)) if *o == op) {
            self.pos += 1;
            return true;
        }
        false
    }

    fn expect_op(&mut self, op: &str) -> Result<(), Diag> {
        if self.eat(op) {
            Ok(())
        } else {
            Err(Diag::at(self.here(), format!("表达式缺少 `{op}`")))
        }
    }

    fn ternary(&mut self) -> Result<Ast, Diag> {
        let cond = self.or()?;
        if self.eat("?") {
            let a = self.ternary()?;
            self.expect_op(":")?;
            let b = self.ternary()?;
            return Ok(Ast::Ternary(Box::new(cond), Box::new(a), Box::new(b)));
        }
        Ok(cond)
    }

    fn or(&mut self) -> Result<Ast, Diag> {
        let mut l = self.and()?;
        while self.eat("||") {
            let r = self.and()?;
            l = Ast::Binary(BinOp::Or, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn and(&mut self) -> Result<Ast, Diag> {
        let mut l = self.equality()?;
        while self.eat("&&") {
            let r = self.equality()?;
            l = Ast::Binary(BinOp::And, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn equality(&mut self) -> Result<Ast, Diag> {
        let mut l = self.compare()?;
        loop {
            let op = if self.eat("==") {
                BinOp::Eq
            } else if self.eat("!=") {
                BinOp::Ne
            } else {
                break;
            };
            let r = self.compare()?;
            l = Ast::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn compare(&mut self) -> Result<Ast, Diag> {
        let mut l = self.additive()?;
        loop {
            let op = if self.eat("<=") {
                BinOp::Le
            } else if self.eat(">=") {
                BinOp::Ge
            } else if self.eat("<") {
                BinOp::Lt
            } else if self.eat(">") {
                BinOp::Gt
            } else {
                break;
            };
            let r = self.additive()?;
            l = Ast::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn additive(&mut self) -> Result<Ast, Diag> {
        let mut l = self.multiplicative()?;
        loop {
            let op = if self.eat("+") {
                BinOp::Add
            } else if self.eat("-") {
                BinOp::Sub
            } else {
                break;
            };
            let r = self.multiplicative()?;
            l = Ast::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn multiplicative(&mut self) -> Result<Ast, Diag> {
        let mut l = self.unary()?;
        loop {
            let op = if self.eat("*") {
                BinOp::Mul
            } else if self.eat("/") {
                BinOp::Div
            } else if self.eat("%") {
                BinOp::Rem
            } else {
                break;
            };
            let r = self.unary()?;
            l = Ast::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn unary(&mut self) -> Result<Ast, Diag> {
        if self.eat("-") {
            return Ok(Ast::Neg(Box::new(self.unary()?)));
        }
        if self.eat("!") {
            return Ok(Ast::Not(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Ast, Diag> {
        let Some(tok) = self.peek().cloned() else {
            return Err(Diag::at(self.here(), "表达式不完整（已到末尾）"));
        };
        match tok {
            Tok::Num(n) => {
                self.pos += 1;
                Ok(Ast::Num(n))
            }
            Tok::Str(s) => {
                self.pos += 1;
                Ok(Ast::Str(s))
            }
            Tok::Ident(name) => {
                // 仅当标识符后紧跟 `(` 才按函数解析：`len`/`max` 这类名仍可做视图字段名
                if matches!(self.toks.get(self.pos + 1), Some((Tok::Op("("), _))) {
                    return self.call(name);
                }
                self.pos += 1;
                Ok(match name.as_str() {
                    "true" => Ast::Bool(true),
                    "false" => Ast::Bool(false),
                    _ => Ast::Field(name),
                })
            }
            Tok::Op("(") => {
                self.pos += 1;
                let inner = self.ternary()?;
                self.expect_op(")")?;
                Ok(inner)
            }
            Tok::Op(o) => Err(Diag::at(self.here(), format!("运算符 `{o}` 两侧缺少操作数"))),
        }
    }

    /// 函数调用：白名单命中 + 实参数区间校验（编译期即出诊断）
    fn call(&mut self, name: String) -> Result<Ast, Diag> {
        let off = self.here();
        let Some(func) = Function::from_name(&name) else {
            return Err(Diag::at(
                off,
                format!("未知函数 `{name}`；一期白名单: {}", Function::whitelist_text()),
            ));
        };
        self.pos += 1; // 标识符
        self.expect_op("(")?;
        let mut args: Vec<Ast> = Vec::new();
        if !self.eat(")") {
            loop {
                args.push(self.ternary()?);
                if self.eat(",") {
                    continue;
                }
                self.expect_op(")")?;
                break;
            }
        }
        let (lo, hi) = func.arity();
        if args.len() < lo || args.len() > hi {
            let want = if hi == usize::MAX {
                format!("至少 {lo} 个")
            } else if lo == hi {
                format!("{lo} 个")
            } else {
                format!("{lo}~{hi} 个")
            };
            return Err(Diag::at(
                off,
                format!("函数 `{}` 需要 {want}实参，实际 {} 个", func.name(), args.len()),
            ));
        }
        Ok(Ast::Call(func, args))
    }
}

/// 解析整段表达式原文（首尾多余内容 ⇒ 诊断）
pub fn parse(src: &str) -> Result<Ast, Diag> {
    let toks = lex(src)?;
    if toks.is_empty() {
        return Err(Diag::at(0, "空表达式"));
    }
    let mut p = Parser { toks: &toks, pos: 0 };
    let ast = p.ternary()?;
    if p.pos < toks.len() {
        return Err(Diag::at(
            toks[p.pos].1,
            format!("表达式有多余内容: {:?}", toks[p.pos].0),
        ));
    }
    Ok(ast)
}

// ======================== 5. AST intern（编译期解析一次） ========================

/// intern 表容量上限：超出后**只跳过登记**、不再扩容。
/// 上限的存在是为了让「运行期动态拼出的表达式原文」不能把进程级缓存吃满
/// （表达式原文都来自 `.ui` 静态文本，正常工程远不会触顶）。
const MAX_INTERN: usize = 4096;

/// 进程级 AST intern 缓存：**只缓存解析成功项**（失败项每次重算，避免把语法错固化成条目）。
///
/// 偏离 Roadmap A3 的「`ViewInfo` 两张表」：AST 与视图生命周期无关（同一原文跨视图复用），
/// 放 `ViewInfo` 既要多改两张表的 clone/序列化口径，又要在每次整树重建时重放；
/// 进程级只读缓存等价且更省。详见 Roadmap  就地留因。
static AST_INTERN: LazyLock<RwLock<HashMap<String, Arc<Ast>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

/// 取（并缓存）表达式原文对应的 AST。
///
/// 锁中毒由其它线程 panic 引起，与本模块无关；此处**接管中毒内部数据**而非 `unwrap`，
/// 以免一次无关 panic 把全部绑定表达式求值变成级联失败。
pub fn ast_of(src: &str) -> Result<Arc<Ast>, Diag> {
    let trimmed = src.trim();
    if let Some(hit) = AST_INTERN
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .get(trimmed)
    {
        return Ok(hit.clone());
    }
    let arc = Arc::new(parse(trimmed)?);
    {
        let mut w = AST_INTERN.write().unwrap_or_else(|p| p.into_inner());
        if w.len() < MAX_INTERN {
            w.insert(trimmed.to_string(), arc.clone());
        }
    }
    Ok(arc)
}

// ======================== 6. 求值 ========================

/// 取值收敛：`Value::String` **就是**字段原文，不做二次类型猜测；
/// 数值化只在 `to_num` 里按需发生，且**拒绝非有限值**（NaN/inf 绝不下传）。
fn to_num(v: &Value) -> Option<f64> {
    let n = match v {
        Value::F64(x) => *x,
        Value::F32(x) => *x as f64,
        Value::I8(x) => *x as f64,
        Value::I16(x) => *x as f64,
        Value::I32(x) => *x as f64,
        Value::I64(x) => *x as f64,
        Value::I128(x) => *x as f64,
        Value::ISize(x) => *x as f64,
        Value::U8(x) => *x as f64,
        Value::U16(x) => *x as f64,
        Value::U32(x) => *x as f64,
        Value::U64(x) => *x as f64,
        Value::U128(x) => *x as f64,
        Value::USize(x) => *x as f64,
        // 字符不参与数值收敛（`'a' + 1` 走文本拼接语义）
        Value::Char(_) => return None,
        Value::Bool(_) => return None,
        Value::String(s) => match s.trim().parse::<f64>() {
            Ok(x) => x,
            Err(_) => return None,
        },
        Value::Array(_) => return None,
    };
    n.is_finite().then_some(n)
}

/// 文本形态：数值走 `Value::to_string`（`120.0` ⇒ `"120"`），其余按其 Display
fn text(v: &Value) -> String {
    v.to_string()
}

/// 诊断里描述值类型（避免把原文打进日志造成刷屏）
fn kind_text(v: &Value) -> &'static str {
    match v {
        Value::Bool(_) => "布尔",
        Value::String(_) => "文本",
        Value::Array(_) => "数组",
        Value::Char(_) => "字符",
        _ => "数值",
    }
}

/// 数值结果的有限性守卫（除零/溢出 ⇒ 诊断，绝不下传 NaN —— A5 铁律）
fn ok_num(n: f64) -> Result<Value, Diag> {
    if n.is_finite() {
        Ok(Value::F64(n))
    } else {
        Err(Diag::at(0, "运算结果不是有限数（已拦截 NaN/inf，绝不下传）"))
    }
}

/// 布尔判定（truthiness）：布尔原值 ⇒ 数值 `!= 0` ⇒ 文本 `true/false` ⇒ 非空
fn truth(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        _ => match to_num(v) {
            Some(n) => n != 0.0,
            None => match v.as_str() {
                Some(s) => {
                    let t = s.trim();
                    !t.is_empty() && !t.eq_ignore_ascii_case("false")
                }
                None => true,
            },
        },
    }
}

/// 把「已求值的属性文本」按表达式的真值口径折成布尔。
///
/// 存在理由：`rail-visible: {{…}}` 这类**以布尔语义消费绑定结果**的场合需要一个与 `truth`
/// 同源的判据。自行再写一份 `matches!(s, "true" | "1" | "yes")` 会立刻漂移——尤其漏掉
/// 「数值 0 为假」这条：`rail-visible: {{rows}}` 取到的是行数文本，`"0"` 非空、按纯文本判真
/// 就成了「表空着也显示常驻层」。故本函数按 [`Value::String`] 走同一个 `truth` 实现，
/// 自动获得「可转数 ⇒ 按数值、`"true"`/`"false"` ⇒ 按字面、其余非空 ⇒ 真」的既有分级。
pub fn truth_of_text(value: &str) -> bool {
    truth(&Value::String(value.to_string()))
}

/// 两个操作数都必须是数值（关系/乘除模一元用），否则诊断
fn both_num(op: BinOp, a: &Value, b: &Value) -> Result<(f64, f64), Diag> {
    match (to_num(a), to_num(b)) {
        (Some(x), Some(y)) => Ok((x, y)),
        _ => Err(Diag::at(
            0,
            format!(
                "运算符 `{}` 两侧需为数值，实际 {} / {}",
                op_text(op),
                kind_text(a),
                kind_text(b)
            ),
        )),
    }
}

fn op_text(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::And => "&&",
        BinOp::Or => "||",
    }
}

/// 求值入口。`field` 是「字段名 → 视图当前值（文本）」的取回闭包（由调用侧持视图锁提供）。
pub fn eval(ast: &Ast, field: &dyn Fn(&str) -> Option<String>) -> Result<Value, Diag> {
    match ast {
        Ast::Num(n) => Ok(Value::F64(*n)),
        Ast::Str(s) => Ok(Value::String(s.clone())),
        Ast::Bool(b) => Ok(Value::Bool(*b)),
        Ast::Field(name) => match field(name) {
            // 字段值恒按文本承载：`"120px"` 不会被视为数值
            Some(v) => Ok(Value::String(v)),
            None => Err(Diag::at(
                0,
                format!("未知字段 `{name}`（表达式只看视图字段；`$field` 行模板作用域不参与）"),
            )),
        },
        Ast::Not(x) => Ok(Value::Bool(!truth(&eval(x, field)?))),
        Ast::Neg(x) => {
            let v = eval(x, field)?;
            let n = to_num(&v).ok_or_else(|| {
                Diag::at(0, format!("一元 `-` 只支持数值，实际是{}", kind_text(&v)))
            })?;
            ok_num(-n)
        }
        Ast::Ternary(c, a, b) => {
            if truth(&eval(c, field)?) {
                eval(a, field)
            } else {
                eval(b, field)
            }
        }
        Ast::Binary(op, l, r) => eval_binary(*op, l, r, field),
        Ast::Call(f, args) => {
            let mut vals: Vec<Value> = Vec::with_capacity(args.len());
            for a in args {
                vals.push(eval(a, field)?);
            }
            eval_call(*f, &vals)
        }
    }
}

fn eval_binary(
    op: BinOp,
    l: &Ast,
    r: &Ast,
    field: &dyn Fn(&str) -> Option<String>,
) -> Result<Value, Diag> {
    // `&&` / `||` **短路**：右操作数只在需要时求值，故 `bad && (10 / 0 > 0)` 不会因除零而失败
    match op {
        BinOp::And => {
            if !truth(&eval(l, field)?) {
                return Ok(Value::Bool(false));
            }
            return Ok(Value::Bool(truth(&eval(r, field)?)));
        }
        BinOp::Or => {
            if truth(&eval(l, field)?) {
                return Ok(Value::Bool(true));
            }
            return Ok(Value::Bool(truth(&eval(r, field)?)));
        }
        _ => {}
    }
    let a = eval(l, field)?;
    let b = eval(r, field)?;
    match op {
        // `+`：两侧**都可转数**才做数值加，否则退化为文本拼接
        BinOp::Add => match (to_num(&a), to_num(&b)) {
            (Some(x), Some(y)) => ok_num(x + y),
            _ => Ok(Value::String(format!("{}{}", text(&a), text(&b)))),
        },
        BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => {
            let (x, y) = both_num(op, &a, &b)?;
            match op {
                BinOp::Sub => ok_num(x - y),
                BinOp::Mul => ok_num(x * y),
                BinOp::Div => {
                    if y == 0.0 {
                        Err(Diag::at(0, "除数为 0：按「保持属性原值」处理，绝不下传 NaN"))
                    } else {
                        ok_num(x / y)
                    }
                }
                BinOp::Rem => {
                    if y == 0.0 {
                        Err(Diag::at(0, "取模除数为 0：按「保持属性原值」处理"))
                    } else {
                        ok_num(x % y)
                    }
                }
                _ => Err(Diag::at(0, format!("内部错误：未处理的数值运算符 {}", op_text(op)))),
            }
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let (x, y) = both_num(op, &a, &b)?;
            Ok(Value::Bool(match op {
                BinOp::Lt => x < y,
                BinOp::Le => x <= y,
                BinOp::Gt => x > y,
                BinOp::Ge => x >= y,
                _ => false,
            }))
        }
        // `==` / `!=`：数值优先，否则退化为**文本比较**（`name == "abc"`、`flag == "true"` 都可用）
        BinOp::Eq | BinOp::Ne => {
            let eq = match (to_num(&a), to_num(&b)) {
                (Some(x), Some(y)) => x == y,
                _ => text(&a) == text(&b),
            };
            Ok(Value::Bool(if op == BinOp::Ne { !eq } else { eq }))
        }
        // 逻辑运算已在函数开头短路返回；兜底出诊断而非 `unreachable!()`（A5：不留任何 panic 路径）
        BinOp::And | BinOp::Or => Err(Diag::at(0, "内部错误：逻辑运算符未被短路分支处理")),
    }
}

fn eval_call(f: Function, vals: &[Value]) -> Result<Value, Diag> {
    let num = |i: usize| -> Result<f64, Diag> {
        to_num(&vals[i]).ok_or_else(|| {
            Diag::at(
                0,
                format!(
                    "函数 `{}` 的第 {} 个实参需为数值，实际是{}",
                    f.name(),
                    i + 1,
                    kind_text(&vals[i])
                ),
            )
        })
    };
    let txt = |i: usize| -> String { text(&vals[i]) };
    match f {
        Function::Min => {
            let mut m = num(0)?;
            for i in 1..vals.len() {
                m = m.min(num(i)?);
            }
            ok_num(m)
        }
        Function::Max => {
            let mut m = num(0)?;
            for i in 1..vals.len() {
                m = m.max(num(i)?);
            }
            ok_num(m)
        }
        Function::Abs => ok_num(num(0)?.abs()),
        Function::Clamp => {
            let v = num(0)?;
            let lo = num(1)?;
            let hi = num(2)?;
            if lo > hi {
                return Err(Diag::at(0, "clamp 的下界大于上界"));
            }
            ok_num(v.clamp(lo, hi))
        }
        Function::Round => ok_num(num(0)?.round()),
        Function::Floor => ok_num(num(0)?.floor()),
        Function::Ceil => ok_num(num(0)?.ceil()),
        // IEEE `signum` 对 ±0 返回 ±1，与直觉不符 ⇒ 0 显式归 0
        Function::Sgn => {
            let n = num(0)?;
            ok_num(if n == 0.0 { 0.0 } else { n.signum() })
        }
        // 字符数（按 `chars()` 计，中文算 1）
        Function::Len => Ok(Value::F64(txt(0).chars().count() as f64)),
        Function::Upper => Ok(Value::String(txt(0).to_uppercase())),
        Function::Lower => Ok(Value::String(txt(0).to_lowercase())),
        Function::Trim => Ok(Value::String(txt(0).trim().to_string())),
        // 数值定小数位：`fmt(v, digits)`。
        // 一期**不支持**花括号占位模板形态——表达式内禁止出现 `}`（A1 语法边界），二者不可兼得。
        Function::Fmt => {
            let v = num(0)?;
            let d = num(1)?;
            if !(0.0..=20.0).contains(&d) {
                return Err(Diag::at(0, "fmt 的小数位需在 0..=20"));
            }
            Ok(Value::String(format!("{:.*}", d as usize, v)))
        }
        // 翻译。`tr` 直接查表（未命中回退源串，见 common::i18n）；
        // `tr_fmt` 先译 key（译文中自带 `{0}`/`{1}`…），再把实参逐个填入占位符。
        Function::Tr => Ok(Value::String(huiyu_gui_common::i18n::translate(&txt(0)))),
        Function::TrFmt => {
            let mut s = huiyu_gui_common::i18n::translate(&txt(0));
            for (i, val) in vals.iter().enumerate().skip(1) {
                let ph = format!("{{{}}}", i - 1);
                s = s.replace(&ph, &text(val));
            }
            Ok(Value::String(s))
        }
    }
}

// ======================== 7. 统一出口：标记求值与模板渲染（C2） ========================

/// 单个 `{{...}}` 标记内原文的求值出口（整值即一个绑定的形态）。
///
/// 两条口径刻意与历史一致，以保证既有页面零行为变化：
/// - **纯字段名**（`is_pure_field`）⇒ 直接取字段，缺字段 ⇒ 空串、**不出诊断**
///   （旧 `AttrValue::Interpolation` 就是这个语义；诊断留复合表达式）；
/// - 复合表达式 ⇒ 解析 + 求值，任何失败都以 [`Diag`] 上抛，由调用侧决定「保持属性原值」。
pub fn eval_marker(inner: &str, field: &dyn Fn(&str) -> Option<String>) -> Result<String, Diag> {
    let src = inner.trim();
    if src.is_empty() {
        return Err(Diag::at(0, "空的 `{{}}` 标记"));
    }
    if is_pure_field(src) {
        return Ok(field(src).unwrap_or_default());
    }
    let ast = ast_of(src)?;
    Ok(text(&eval(&ast, field)?))
}

/// **模板渲染统一出口**（C2）：把混排文本里的每个 `{{...}}` 标记就地替换，静态文本原样保留。
///
/// 取代此前 `apply_attr_bindings` 内联扫描与 `eval_layout_expr` 两份重复实现。
/// 返回 `(结果, 首个诊断)`：诊断只回首条（避免刷屏），偏移已换算到整串坐标。
///
/// ⚠ **本函数只负责「合成」，不负责「下发」**：失败的标记在返回串里出**空串**（纯字段缺值不算
/// 失败，同样出空串但**不带诊断**——历史口径），而拿到 `(out, diag)` 的调用侧自行决定粒度。
/// 绑定下发侧（core 的 `WidgetFactory::eval_binding_expr`）采**属性级冻结**：只要 `diag` 非空，
/// 整个属性保持原值，合成出的带洞文本绝不下屏（2026-11-13 用户拍板定案 A，安全性优先；
/// 钉它的常驻门禁是 core 侧 `template_eval_failure_freezes_the_whole_attribute`）。
/// 本层保持「纯合成 + 回报诊断」的分工，正是为了让调用侧能够单选粒度。
pub fn render_template(src: &str, field: &dyn Fn(&str) -> Option<String>) -> (String, Option<Diag>) {
    let mut out = String::with_capacity(src.len());
    let b = src.as_bytes();
    let mut i = 0usize;
    let mut diag: Option<Diag> = None;
    while i < b.len() {
        // 字面量转义（advice §22）：`\{{` 输出字面 `{{`，不进绑定求值；
        // 反引号模板里可直接写 `` `请填写 \{{变量名}}` `` 展示占位符示例。
        if b[i] == b'\\'
            && i + 1 < b.len()
            && matches!(b[i + 1], b'{' | b'}' | b'\\')
        {
            out.push(b[i + 1] as char);
            i += 2;
            continue;
        }
        if i + 1 < b.len() && b[i] == b'{' && b[i + 1] == b'{' {
            match src[i + 2..].find("}}") {
                Some(rel) => {
                    let raw = &src[i + 2..i + 2 + rel];
                    // 标记在整串中的起始偏移（含前导空白修正），供诊断定位
                    let base = i + 2 + (raw.len() - raw.trim_start().len());
                    match eval_marker(raw, field) {
                        Ok(s) => out.push_str(&s),
                        Err(d) => {
                            if diag.is_none() {
                                diag = Some(Diag { message: d.message, offset: base + d.offset });
                            }
                        }
                    }
                    i = i + 2 + rel + 2;
                }
                // 不成对的 `{{`：原样输出该字符，避免越界（与旧扫描一致）
                None => {
                    out.push('{');
                    i += 1;
                }
            }
        } else {
            // 按 UTF-8 字符边界推进（静态文本可能含中文）
            let ch = match src[i..].chars().next() {
                Some(c) => c,
                None => break,
            };
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    (out, diag)
}

// ======================== 8. 字段集抽取（喂 B1 倒排索引） ========================

fn collect_fields(ast: &Ast, out: &mut Vec<String>) {
    match ast {
        Ast::Field(name) => {
            if !out.iter().any(|f| f == name) {
                out.push(name.clone());
            }
        }
        Ast::Not(x) | Ast::Neg(x) => collect_fields(x, out),
        Ast::Binary(_, l, r) => {
            collect_fields(l, out);
            collect_fields(r, out);
        }
        Ast::Ternary(c, a, b) => {
            collect_fields(c, out);
            collect_fields(a, out);
            collect_fields(b, out);
        }
        Ast::Call(_, args) => {
            for a in args {
                collect_fields(a, out);
            }
        }
        Ast::Num(_) | Ast::Str(_) | Ast::Bool(_) => {}
    }
}

/// 收集 AST 引用的全部字段名（去重、保持首次出现顺序）
pub fn fields_of(ast: &Ast, out: &mut Vec<String>) {
    collect_fields(ast, out);
}

/// 抽取一段表达式原文里的字段名；解析失败 ⇒ `None`
pub fn field_names(src: &str) -> Option<Vec<String>> {
    let ast = ast_of(src).ok()?;
    let mut out = Vec::new();
    collect_fields(&ast, &mut out);
    Some(out)
}

/// 把**绑定文本**（`attr_bindings` / `layout_bindings` 的 expr 列）引用的字段名去重收进 `out`。
///
/// 三种入表形态与 core 侧 `eval_binding_expr` 一一对应，抽字段口径必须与求值口径**同源**：
/// 1. **裸字段名**（`AttrValue::Interpolation` 入表）⇒ 该字段本身；
/// 2. **`{{表达式}}`**（`AttrValue::Expression` 入表时已包回花括号）⇒ AST 抽取；
/// 3. **混排模板**（反引号串，内含 0..n 个 `{{}}` 标记）⇒ 逐标记抽取后合并。
///
/// ⚠ 形态 3 的「模板里多个字段必须全部登记」是判据 3 点名的静默 bug 源：漏登一个字段，
/// 该绑定就永远等不到那个字段的变化 ⇒ 「改了字段画面不动」。
/// 解析失败的标记（语法错）**跳过**而不拖累其余字段——求值侧会以 [`Diag`] 点名，这里不该重复报错。
pub fn fields_of_binding(src: &str, out: &mut Vec<String>) {
    if !src.contains("{{") {
        // 形态 1：裸字段名。登记表里只可能出现标识符，但此处对奇怪内容也只会安静地不收。
        let name = src.trim();
        if is_pure_field(name) && !out.iter().any(|f| f == name) {
            out.push(name.to_string());
        }
        return;
    }
    let b = src.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'\\'
            && i + 1 < b.len()
            && matches!(b[i + 1], b'{' | b'}' | b'\\')
        {
            i += 2;
            continue;
        }
        if i + 1 < b.len() && b[i] == b'{' && b[i + 1] == b'{' {
            match src[i + 2..].find("}}") {
                Some(rel) => {
                    let inner = src[i + 2..i + 2 + rel].trim();
                    if !inner.is_empty() {
                        if is_pure_field(inner) {
                            // 纯字段标记沿用旧口径：不解析，直接登记
                            if !out.iter().any(|f| f == inner) {
                                out.push(inner.to_string());
                            }
                        } else if let Ok(ast) = ast_of(inner) {
                            collect_fields(&ast, out);
                        }
                    }
                    i = i + 2 + rel + 2;
                }
                // 不成对的 `{{`：与 [`render_template`] 同处理——原样跳过一字符，不越界
                None => i += 1,
            }
        } else {
            // 静态文本不产字段，但仍需按字符边界推进（可能含中文）
            let ch = match src[i..].chars().next() {
                Some(c) => c,
                None => break,
            };
            i += ch.len_utf8();
        }
    }
}

/// 绑定原文 → 字段集 intern 表容量上限（与 [`MAX_INTERN`] 同理由：只登记、不扩容）。
const MAX_FIELDS_INTERN: usize = 4096;

/// 进程级**字段集** intern：同一绑定原文在每轮回调收尾都要抽一次字段，逐轮重算即白付
/// 一次解析（表达式还要 lex+parse）。返回 `Arc` 让调用方零克隆取用。
///
/// 与 [`AST_INTERN`] 同样偏离 Roadmap A3 的「放 `ViewInfo` 两张表」，理由一致：字段集只由
/// 原文决定、与视图生命周期无关，放 `ViewInfo` 反而要在每次整树重建时重放。留因见 。
static FIELDS_INTERN: LazyLock<RwLock<HashMap<String, Arc<Vec<String>>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// 取（并缓存）一段绑定文本引用的全部字段名。**永不失败**：解析不出来的部分按空集处理。
pub fn bound_fields(src: &str) -> Arc<Vec<String>> {
    if let Some(hit) = FIELDS_INTERN
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .get(src)
    {
        return hit.clone();
    }
    let mut v = Vec::new();
    fields_of_binding(src, &mut v);
    let arc = Arc::new(v);
    {
        let mut w = FIELDS_INTERN.write().unwrap_or_else(|p| p.into_inner());
        if w.len() < MAX_FIELDS_INTERN {
            w.insert(src.to_string(), arc.clone());
        }
    }
    arc
}

// ======================== 9. 诊断去重（复用  口径） ========================

static DIAG_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 同一条表达式在同一偏移上的诊断**只 warn 一次**（进程级去重）。
///
/// 口径与 `component/widget/widget_trait.rs` 的 `warn_unknown_tag_once` 一致：插入成功才打印。
/// 绑定重放每轮回调都会跑，不去重即日志刷屏。
pub fn warn_diag_once(src: &str, diag: &Diag) {
    let key = format!("{}\u{1}{}", src, diag.offset);
    let need_warn = DIAG_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key);
    if need_warn {
        tracing::warn!("绑定表达式 `{{{{{src}}}}}` 诊断 [列 {}]: {}", diag.offset, diag.message);
    }
}

// ======================== 10. 门禁单测 ========================

#[cfg(test)]
mod tests {
    use super::*;

    /// 视图字段表（表达式里的字段一律按**文本**取回，与运行期 `get_field` 同口径）
    fn fmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// 求值并把结果转文本；失败时返回诊断消息，便于金标表逐条断言
    fn ev(expr: &str, f: &HashMap<String, String>) -> Result<String, String> {
        let get = |name: &str| f.get(name).cloned();
        eval_marker(expr, &get).map_err(|d| d.message)
    }

    fn std_fields() -> HashMap<String, String> {
        fmap(&[
            ("w", "100"),
            ("h", "50"),
            ("count", "3"),
            ("zero", "0"),
            ("neg", "-5"),
            ("f", "1.5"),
            ("name", "abc"),
            ("empty", ""),
            ("ok", "true"),
            ("bad", "false"),
            ("unit", "120px"),
            ("n1", "10"),
            ("n2", "3"),
        ])
    }

    /// 判据 2：求值金标表（正向）——覆盖优先级、括号、字符串 `+`、函数、三元、短路、类型收敛
    const GOLDEN_OK: &[(&str, &str)] = &[
        // ---- 算术与优先级 ----
        ("1 + 2 * 3", "7"),
        ("(1 + 2) * 3", "9"),
        ("2 * 3 + 4 * 5", "26"),
        ("1 + 2 + 3", "6"),
        ("10 - 3 - 2", "5"),
        ("10 / 4", "2.5"),
        ("7 % 3", "1"),
        ("-3 + 1", "-2"),
        ("2 * -3", "-6"),
        ("-(2 * 3)", "-6"),
        ("w * 0.6", "60"),
        ("w + 20", "120"),
        ("f + f", "3"),
        ("1 / 3", "0.3333333333333333"),
        // ---- 字段类型收敛 ----
        ("n1 + n2", "13"),
        ("'x' + w", "x100"),
        ("name + '!'", "abc!"),
        ("'a' + 'b'", "ab"),
        // ---- 比较（数值）----
        ("count > 0", "true"),
        ("count >= 3", "true"),
        ("count < 0", "false"),
        ("w == 100", "true"),
        ("w != 100", "false"),
        ("neg < 0", "true"),
        // ---- 比较（文本退化）----
        ("name == 'abc'", "true"),
        ("name != 'abd'", "true"),
        ("ok == 'true'", "true"),
        // ---- 逻辑与短路 ----
        ("ok && (count > 0)", "true"),
        ("bad || ok", "true"),
        ("bad && ok", "false"),
        ("!bad", "true"),
        ("!!ok", "true"),
        ("zero || count", "true"),
        ("zero && count", "false"),
        // 短路使除零右侧不被求值
        ("bad && (10 / 0 > 0)", "false"),
        ("ok || (10 / 0 > 0)", "true"),
        // ---- 三元 ----
        ("ok ? 'yes' : 'no'", "yes"),
        ("bad ? 'yes' : 'no'", "no"),
        ("count > 0 ? '#2ecc71' : '#e74c3c'", "#2ecc71"),
        ("ok ? bad ? 'a' : 'b' : 'c'", "b"),
        ("bad ? 'a' : ok ? 'b' : 'c'", "b"),
        // ---- 函数白名单 ----
        ("min(w, h)", "50"),
        ("max(w, h)", "100"),
        ("min(3, 1, 2)", "1"),
        ("abs(neg)", "5"),
        ("clamp(200, 0, 100)", "100"),
        ("clamp(-5, 0, 100)", "0"),
        ("clamp(50, 0, 100)", "50"),
        ("round(1.6)", "2"),
        ("round(1.4)", "1"),
        ("floor(1.9)", "1"),
        ("ceil(1.1)", "2"),
        ("sgn(-3)", "-1"),
        ("sgn(0)", "0"),
        ("sgn(8)", "1"),
        ("len(name)", "3"),
        ("len('')", "0"),
        ("len(empty)", "0"),
        ("len('中文abc')", "5"),
        ("upper(name)", "ABC"),
        ("lower('ABC')", "abc"),
        ("trim('  x  ')", "x"),
        ("fmt(f, 2)", "1.50"),
        ("fmt(w, 0)", "100"),
        ("fmt(1 / 3, 3)", "0.333"),
        // ---- 嵌套组合 ----
        ("(min(w, h) + max(w, h)) / 2", "75"),
        ("w > h ? 'big' : 'small'", "big"),
        ("len(name) + 1", "4"),
    ];

    /// 判据 2：求值金标表（反向）——逐条要求出诊断而非 panic、且不下传 NaN
    const GOLDEN_ERR: &[&str] = &[
        // 除零 / 模零：绝不下传 NaN
        "10 / 0",
        "10 % 0",
        "w / zero",
        // 语法不完整
        "a +",
        "(",
        "1 + (2",
        "1 2",
        "1 = 2",
        // 未知函数 / 未知字段 / 实参数
        "nope(1)",
        "foo * 2",
        "min()",
        "clamp(1, 2)",
        "fmt(1)",
        "abs(1, 2)",
        // 类型不匹配
        "name + 1 > 2",
        "name * 2",
        "-name",
        // 一期不支持的写法（都须出诊断，不得 panic）
        "a.b",
        "arr[0]",
        "$item + 1",
        "@cb",
        "",
    ];

    #[test]
    fn golden_eval_table_ok() {
        let f = std_fields();
        assert!(GOLDEN_OK.len() >= 40, "金标表正向条目不得少于 40 条");
        for (expr, want) in GOLDEN_OK {
            let got = ev(expr, &f).unwrap_or_else(|e| panic!("表达式 {expr:?} 求值失败: {e}"));
            assert_eq!(got, *want, "表达式 {expr:?} 结果不符");
        }
    }

    #[test]
    fn golden_eval_table_err_never_panics() {
        let f = std_fields();
        assert!(
            GOLDEN_OK.len() + GOLDEN_ERR.len() >= 40,
            "金标表总条目不得少于 40 条"
        );
        for expr in GOLDEN_ERR {
            // 失败必须以诊断返回；若代码里有 panic 残留，测试框架会直接把本用例判失败
            let msg = ev(expr, &f)
                .err()
                .unwrap_or_else(|| panic!("表达式 {expr:?} 本应出诊断，实际成功"));
            assert!(!msg.is_empty(), "表达式 {expr:?} 的诊断文本不得为空");
            assert!(
                !msg.contains("nan") && !msg.contains("NaN 结果"),
                "表达式 {expr:?} 不得把 NaN 当结果下传: {msg}"
            );
        }
    }

    #[test]
    fn div_zero_is_diagnosis_not_nan() {
        let f = std_fields();
        // 反向确认：成功路径里不会出现 NaN/inf 文本
        for (expr, want) in GOLDEN_OK {
            assert!(!want.contains("NaN") && !want.contains("inf"), "{expr} ⇒ {want}");
        }
        assert!(ev("w / zero", &f).is_err());
    }

    #[test]
    fn pure_field_keeps_legacy_empty_on_missing() {
        // 纯字段名沿用旧口径：缺字段 ⇒ 空串且**不出诊断**（既有页面零行为变化的关键）
        let f = std_fields();
        assert_eq!(ev("name", &f).unwrap(), "abc");
        assert_eq!(ev("no_such_field", &f).unwrap(), "");
    }

    /// advice §22：`\{{` 转义出字面 `{{变量}}`，允许 UI 展示模板占位符示例而不被当绑定。
    #[test]
    fn escaped_double_braces_render_literally_and_register_no_fields() {
        let f = std_fields();
        let get = |name: &str| f.get(name).cloned();
        let (s, d) = render_template(r"请填写 \{{变量名}} 或 \{{name}}", &get);
        assert_eq!(s, "请填写 {{变量名}} 或 {{name}}");
        assert!(d.is_none());
        let mut out = Vec::new();
        fields_of_binding(r"请填写 \{{变量名}} 与 {{name}}", &mut out);
        assert_eq!(out, vec!["name".to_string()], "转义标记不得登记字段");
    }

    #[test]
    fn is_pure_field_matches_dsl_fields_only() {
        assert!(is_pure_field("username"));
        assert!(is_pure_field("c_accent"));
        assert!(is_pure_field("_x9"));
        // 带运算符/空白/引号 ⇒ 表达式域
        assert!(!is_pure_field("w + 1"));
        assert!(!is_pure_field("w-20"));
        assert!(!is_pure_field("$item"));
        assert!(!is_pure_field("@cb"));
        assert!(!is_pure_field(""));
        assert!(!is_pure_field("1st"));
    }

    #[test]
    fn render_template_mixes_static_text_and_exprs() {
        let f = std_fields();
        let get = |name: &str| f.get(name).cloned();
        let (s, d) = render_template("共 {{len(name)}} 项，剩余 {{count - 1}}", &get);
        assert_eq!(s, "共 3 项，剩余 2");
        assert!(d.is_none(), "不应有诊断: {d:?}");

        // 纯字段标记：缺字段 ⇒ 空串、无诊断（旧口径）
        let (s, d) = render_template("[{{nope}}]", &get);
        assert_eq!(s, "[]");
        assert!(d.is_none());

        // 表达式失败：该标记出空串 + 首条诊断。**这是「合成」层的读数，不代表下发**——
        // 绑定下发侧按定案 A 做属性级冻结（带洞文本永不下屏），见 core 的
        // `template_eval_failure_freezes_the_whole_attribute`。此处断言的是解释器契约本身：
        // 单个标记失败不拖累其余标记的合成，且偏移已换算回整串坐标。
        let (s, d) = render_template("a{{w / zero}}b", &get);
        assert_eq!(s, "ab");
        let diag = d.expect("应有诊断");
        assert_eq!(diag.offset, 3, "偏移应换算到整串坐标");

        // 不成对的 `{{` 原样输出，不越界
        let (s, d) = render_template("{{x", &get);
        assert_eq!(s, "{{x");
        assert!(d.is_none());

        // 中文静态文本按字符边界推进
        let (s, _) = render_template("值:{{w + 0}}。", &get);
        assert_eq!(s, "值:100。");
    }

    #[test]
    fn ast_intern_reuses_same_arc() {
        let src = "w * 0.6 + 1";
        let a = ast_of(src).unwrap();
        let b = ast_of("  w * 0.6 + 1 ").unwrap();
        assert!(Arc::ptr_eq(&a, &b), "同原文（含前后空白）应命中同一 intern 条目");
        // 失败项不入缓存：每次都重算，不会把语法错固化
        assert!(ast_of("w +").is_err());
        assert!(ast_of("w +").is_err());
    }

    #[test]
    fn fields_of_collects_deduped_order() {
        let ast = parse("a + b * 2 > len(c) ? a : b").unwrap();
        let mut v = Vec::new();
        fields_of(&ast, &mut v);
        assert_eq!(v, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(field_names("min(x, y) + x").unwrap(), vec!["x".to_string(), "y".to_string()]);
    }

    /// 三种入表形态的字段抽取必须与求值口径同源，
    /// **模板多字段必须全登记** —— 漏登即「改了字段画面不动」的静默 bug。
    #[test]
    fn bound_fields_covers_all_three_binding_forms() {
        // 形态 1：裸字段名
        assert_eq!(*bound_fields("count"), vec!["count".to_string()]);
        assert_eq!(*bound_fields("  username "), vec!["username".to_string()]);
        // 形态 2：整值表达式
        assert_eq!(*bound_fields("{{w * 0.6}}"), vec!["w".to_string()]);
        assert_eq!(
            *bound_fields("{{ok ? '#2ecc71' : accent}}"),
            vec!["ok".to_string(), "accent".to_string()]
        );
        // 形态 3：混排模板（多字段、纯字段与表达式混用、顺序 = 首次出现）
        assert_eq!(
            *bound_fields("共 {{len(items)}} 项，剩余 {{total - used}}，当前 {{name}}"),
            vec!["items".to_string(), "total".to_string(), "used".to_string(), "name".to_string()]
        );
        // 去重：同一字段跨标记只登记一次
        assert_eq!(*bound_fields("{{a}}-{{a + b}}"), vec!["a".to_string(), "b".to_string()]);
        // 语法错的标记跳过，不拖累同串其余字段（求值侧另有诊断）
        assert_eq!(*bound_fields("{{a +}} 与 {{b}}"), vec!["b".to_string()]);
        // 不成对的 `{{`、纯静态文本 ⇒ 空集，且绝不 panic
        assert!(bound_fields("纯静态文本").is_empty());
        assert!(bound_fields("{{x").is_empty());
        // intern 复用同一 Arc（逐轮回放不得重复解析）
        assert!(Arc::ptr_eq(&bound_fields("{{w * 0.6}}"), &bound_fields("{{w * 0.6}}")));
    }

    #[test]
    fn function_table_and_names() {
        assert_eq!(Function::ALL.len(), 15);
        assert!(Function::ALL.iter().all(|f| Function::from_name(f.name()) == Some(*f)));
        assert!(Function::from_name("print").is_none());
        assert_eq!(Function::Min.arity(), (1, usize::MAX));
        assert_eq!(Function::Clamp.arity(), (3, 3));
        assert_eq!(Function::Tr.arity(), (1, 1));
        assert_eq!(Function::TrFmt.arity(), (2, usize::MAX));
    }

    /// `tr` / `tr_fmt` 求值臂（命中译文 / 缺译回退源串 / `{0}` 占位替换）。
    ///
    /// 本例是 ui crate 内唯一改动 i18n 全局态的测试：其余用例不调 `translate`，
    /// 故无跨线程串扰；起手 `clear_catalogs` + 置语言，保证自身断言确定性。
    #[test]
    fn tr_and_tr_fmt_eval_arms() {
        use huiyu_gui_common::i18n;
        let f = std_fields(); // name="abc"
        i18n::clear_catalogs();
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        m.insert("你好 {0}".to_string(), "Hello {0}".to_string());
        i18n::register_catalog("en", m);
        i18n::set_locale("en");
        // tr 命中译文
        assert_eq!(ev("tr('确定')", &f).unwrap(), "OK");
        // tr 缺译回退源串（绝不为空）
        assert_eq!(ev("tr('取消')", &f).unwrap(), "取消");
        // tr 作用于字段文本（name="abc" 未登记 ⇒ 回退源串）
        assert_eq!(ev("tr(name)", &f).unwrap(), "abc");
        // tr_fmt：先译 key（"你好 {0}"→"Hello {0}"），再填 {0}←name
        assert_eq!(ev("tr_fmt('你好 {0}', name)", &f).unwrap(), "Hello abc");
        // tr_fmt 缺译时 key 原样作模板，仍完成占位替换
        assert_eq!(ev("tr_fmt('再见 {0}', name)", &f).unwrap(), "再见 abc");
        // 复位，避免万一的跨例污染
        i18n::clear_catalogs();
        i18n::set_locale("");
    }

    #[test]
    fn warn_diag_once_dedups() {
        let d = Diag::at(0, "测试诊断");
        warn_diag_once("w / 0", &d);
        // 第二次同 key 不再插入（进程级去重），此处只断言不 panic、不阻塞
        warn_diag_once("w / 0", &d);
        warn_diag_once("w / 1", &d);
    }

    #[test]
    fn value_number_text_has_no_trailing_dot() {
        // `Value::F64` 的 Display 口径：整数值不带 `.0`（下发给 width 等要能被 f32 parse）
        let f = std_fields();
        assert_eq!(ev("w + 0", &f).unwrap(), "100");
        assert!(ev("w + 20", &f).unwrap().parse::<f32>().is_ok());
        // 带单位的字段值不得被当作数值
        assert!(ev("unit + 1", &f).unwrap() == "120px1");
    }

    /// `truth_of_text` 必须与表达式内的 `truth` **同源**。
    ///
    /// 钉住分级里最容易漏的那一档：`rail-visible: {{rows}}` 取到的是**行数文本**，
    /// `"0"` 非空 ⇒ 若按「非空文本为真」判，空表也会显示一条常驻层（正好是该建议要消除的反面）。
    /// 走同一个 `truth` 实现即自动获得「可转数 ⇒ 按数值、`true`/`false` ⇒ 按字面、其余非空 ⇒ 真」。
    #[test]
    fn truth_of_text_shares_the_expression_gradation() {
        // 真：布尔字面、非零数值、任意非空文本（`0px` 不是合法数 ⇒ 落「非空文本」档，与表达式内同判）
        for truthy in ["true", "TRUE", "  yes  ", "1", "3", "0.5", "-5", "abc", "0px"] {
            assert!(truth_of_text(truthy), "`{truthy}` 应判真");
        }
        // 假：空/全空白、`false` 字面、数值 0（含 `"0.0"`、`"-0"`）
        for falsy in ["", "   ", "false", "FALSE", "0", "0.0", "-0"] {
            assert!(!truth_of_text(falsy), "`{falsy}` 应判假");
        }
        // 与 `truth` 对同一文本的判定逐字一致（本函数只是 `Value::String` 包装，不得另立判据）
        for s in ["true", "false", "0", "3", "", "abc", "120px"] {
            assert_eq!(truth_of_text(s), truth(&Value::String(s.to_string())), "`{s}`");
        }
    }
}
