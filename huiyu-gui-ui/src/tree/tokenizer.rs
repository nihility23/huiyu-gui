//! UI 文件词法分析器和语法解析器模块
//!
//! 实现 UI 布局文件的解析功能，将文本格式的 UI 描述转换为组件树结构。
//! 支持组件定义、属性设置、嵌套结构和伪类选择器等语法。
//! 使用 logos 进行高性能词法分析。
//!
//! 属性分隔语法：多条属性之间用 `;` 或空白（含换行）分隔。
//! - 单行书写多个属性时用 `;` 分隔：`Button { width: 100px; height: 40px; enabled: true }`
//! - 多行逐行书写时 `;` 可写可不写（省略时靠换行分隔）

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, RwLock};

use logos::Lexer;
use logos::Logos;

use super::interp;
use crate::degrade::{DegradeDomain, degrade_warn as unified_degrade_warn};

/// 全局组件 ID 计数器
static COMPONENT_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// 生成唯一的组件 ID
fn generate_component_id() -> u64 {
    COMPONENT_ID_COUNTER.fetch_add(1, Ordering::SeqCst)
}

#[derive(Debug, PartialEq, Clone)]
pub struct Component {
    pub id: u64,
    pub tag: String,
    pub attributes: HashMap<String, AttrValue>,
    pub hover_attributes: HashMap<String, AttrValue>,
    /// `:clicked` 伪类属性：鼠标点击后【锁定】的选中态样式（镜像 `:hover`）。
    /// 对 Tree/List/Table 用于配置选中行背景色；对 Button 用于配置点击后保持的高亮色。
    pub clicked_attributes: HashMap<String, AttrValue>,
    /// `:pressed` 伪类属性：鼠标【按住不放】期间的即时态样式（镜像 `:hover`/`:clicked`）。
    /// 松开鼠标即恢复；对 Button 用于配置按下时的背景/边框/文本色，覆盖主题默认按下色。
    pub pressed_attributes: HashMap<String, AttrValue>,
    /// `:active` 伪类属性：当前项【选中/激活】态样式（镜像 `:hover`/`:clicked`/`:pressed`）。
    /// 由框架内建的 active 状态驱动（active-group 互斥单选 / 可编程设置），
    /// 渲染优先级压在 `:hover` 之上，用于导航条等「当前项高亮」，根治手工逐字段设色与悬停冲突。
    pub active_attributes: HashMap<String, AttrValue>,
    pub children: Vec<Component>,
}

impl Component {
    pub fn new(tag: String) -> Self {
        Self {
            id: generate_component_id(),
            tag,
            attributes: HashMap::new(),
            hover_attributes: HashMap::new(),
            clicked_attributes: HashMap::new(),
            pressed_attributes: HashMap::new(),
            active_attributes: HashMap::new(),
            children: Vec::new(),
        }
    }

    /// 为本节点及其**全部后代**重新分配唯一组件 id（走进程级原子计数器）。
    ///
    /// 供  自定义组件模板展开使用：模板定义体被克隆内联到每个使用处时，必须换用全新 id，
    /// 否则同一模板实例化 N 次会撞进同一 `component.id`，导致 widget 注册、`{{}}` 绑定、
    /// `@event` 回调路由与脏标记全部串到一处。就地修改，返回自身以便链式调用。
    pub fn assign_new_ids(&mut self) -> &mut Self {
        self.id = generate_component_id();
        for child in &mut self.children {
            child.assign_new_ids();
        }
        self
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum AttrValue {
    Number(f32, Option<String>),   // 数字，可选单位 "px"
    String(String),
    Color(String),                  // 颜色值，如 #ff00ff
    Url(String),                    // url() 类型，如 url("a.png")
    Border(Box<AttrValue>, Box<AttrValue>, Box<AttrValue>), // border: (厚度, 样式, 颜色)
    MatchParent,
    WrapContent,
    Weight(i32),                    // 权重值
    Interpolation(String),         // 如 {{username}}（整值即一个绑定，静态文本无法混排）
    /// `{{}}` 内的**表达式原文**（不含花括号，如 `w * 0.6`、`count > 0`）。
    /// 编译期由 `interp` 解析一次（进程级 intern），运行期每轮绑定重放按视图字段求值；
    /// 任何失败 ⇒ 去重诊断 + **保持属性原值不变**。
    /// 纯字段名仍走 [`AttrValue::Interpolation`]（⇒ 既有页面零行为变化）。
    Expression(String),
    Template(String),              // 反引号 `...` 模板：内含 {{field}} 的文本模板，运行时就位替换（`""` 双引号则不替换，保持字面）
    Bool(bool),                    // 布尔值
    Values(Vec<AttrValue>),        // 一个属性的多个值（CSS 简写风格，如 margin: 10px 20px）
}

impl AttrValue {
    /// 词法层"关键词字符串"取值口径的统一真源。
    ///
    /// 供语义枚举解析（[`super::attr_enum::get_attr_enum`]）与两处 `get_attr_string`
    /// 共用，消除 core / ui 各自复制的 match 分支。变体口径与历史 `get_attr_string`
    /// 逐字一致：String / Color / Url / Template 原样；Interpolation / Expression
    /// 包回 `{{…}}` 初值标记（绑定重放会覆盖）；其余（Number / Bool / Values …）返回 None。
    pub fn keyword(&self) -> Option<String> {
        match self {
            AttrValue::String(s) => Some(s.clone()),
            AttrValue::Color(c) => Some(c.clone()),
            AttrValue::Url(u) => Some(u.clone()),
            AttrValue::Interpolation(s) => Some(format!("{{{{{}}}}}", s)),
            AttrValue::Expression(s) => Some(format!("{{{{{}}}}}", s)),
            AttrValue::Template(s) => Some(s.clone()),
            _ => None,
        }
    }

    /// 把「长度型」属性值折算为像素（tab-width 解析链路抽出的纯函数，脱离工厂即可单测）。
    /// - `%`：以 `percent_base` 为参照轴换算（如标签条主轴长度按组件自身尺寸换算）；
    /// - `dp`/`pt`：按框架既有 DPI 口径换算（96/160、96/72）；
    /// - 裸数与 `px`：原样取值，`percent_base` 不参与；
    /// - 串式：`"70%"` 走百分比、`"280px"`/`"280"` 走数值；
    /// - 其余（颜色 / `match_parent` / 表达式 / `wrap_content` 等非长度值）返回 `None`，交由调用方回退默认。
    pub fn resolve_length_px(&self, percent_base: f32) -> Option<f32> {
        match self {
            AttrValue::Number(v, Some(u)) if u == "%" => Some(*v / 100.0 * percent_base),
            AttrValue::Number(v, Some(u)) if u == "dp" => Some(*v * 96.0 / 160.0),
            AttrValue::Number(v, Some(u)) if u == "pt" => Some(*v * 96.0 / 72.0),
            AttrValue::Number(v, _) => Some(*v),
            AttrValue::String(s) => {
                let s = s.trim();
                if let Some(pct) = s.strip_suffix('%') {
                    pct.trim().parse::<f32>().ok().map(|p| p / 100.0 * percent_base)
                } else {
                    s.trim_end_matches("px").trim().parse::<f32>().ok()
                }
            }
            _ => None,
        }
    }
}

// ==================== GridView 真实件委托：注入单元的标记契约 ====================
//
// 这条契约天生横跨两个 crate：几何算式在 `huiyu-gui-core` 的 `GridView`（列数 / 间距 / 委托模板
// 自报高 / 滚动偏移四者耦合，布局层看不到运行期控件），消费方却是本 crate 的 `locate`（只读
// `&Component` 属性树）。于是把「属性名 + 编解码」与 `Component` 放在同一处当**唯一真源**：
// core 侧烘、locate 侧读，两侧都不必再复制一份键名或分隔符口径。
//
// 键名一旦分叉，症状是静默的：注入节点被当成「无 marker 的模板母版」⇒ 网格建了件却一格不画。

/// 注入单元的几何标记属性名：值 `"{x},{y},{w},{h}"`（像素，已由 `GridView::cell_rect` 算好）。
pub const GRID_CELL_MARKER: &str = "grid-cell";
/// 注入单元携带的**源数据下标**属性名（诊断与增量对账用；几何判据只看 [`GRID_CELL_MARKER`]）。
pub const GRID_ITEM_INDEX_ATTR: &str = "grid-item";

/// 把单元矩形烘成标记字符串（f32 的 `Display` 是最短往返表示，`parse::<f32>` 回来逐位相同）。
pub fn bake_cell_marker(x: f32, y: f32, w: f32, h: f32) -> String {
    format!("{x},{y},{w},{h}")
}

/// 解析标记字符串。任一字段缺位 / 非数、或多出字段 ⇒ `None`
/// （宁可按「没有 marker」退回模板母版路径，也不拿半截几何摆位）。
pub fn parse_cell_marker(raw: &str) -> Option<(f32, f32, f32, f32)> {
    let mut it = raw.split(',');
    let mut next = || it.next()?.trim().parse::<f32>().ok();
    let (x, y, w, h) = (next()?, next()?, next()?, next()?);
    if it.next().is_some() {
        return None;
    }
    Some((x, y, w, h))
}

/// 读某节点上的注入几何；缺属性 = 委托模板母版 ⇒ `None`。
pub fn cell_marker_of(node: &Component) -> Option<(f32, f32, f32, f32)> {
    match node.attributes.get(GRID_CELL_MARKER) {
        Some(AttrValue::String(raw)) => parse_cell_marker(raw),
        _ => None,
    }
}

// ======================== 2. 词法分析 (Logos Lexer) ========================

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Ident(String),          // 标识符：组件名、属性名、变量名
    Colon,                  // :
    LBrace,                 // {
    RBrace,                 // }
    Number(f32),            // 数字（支持浮点数）
    Unit(String),           // 单位，如 "px"
    Color(String),          // 颜色值，如 #ff00ff
    MatchParent,            // match_parent
    WrapContent,            // wrap_content
    StringLit(String),      // "字符串"（双引号：字面量，内部 {{}} 不替换）
    TemplateLit(String),    // `模板`（反引号：内部 {{field}} 运行时替换）
    InterpolationStart,     // {{
    InterpolationEnd,       // }}
    /// `{{...}}` 整段原文（主词法器抢占最长匹配后**不再拆内部 token**，
    /// 交 `tree::interp` 的自有子词法器处理）
    InterpRaw(String),
    Url(String),            // url(...) 里的内容
    Bool(bool),             // 布尔值
}

/// logos 原始 token 枚举，用于驱动词法分析
#[derive(Logos, Debug, PartialEq, Clone)]
// 属性分隔符约定：`;` 与 `,` 连同空白/换行一起作为"可跳过的分隔符"，
// 因此多条属性之间既可用空白（含换行）分隔，也可显式用 `;` 分隔。
// 效果：单行书写多个属性时用 `;` 分隔（如 `width: 100px; height: 40px;`），
// 多行逐行书写时 `;` 可写可不写——分号处处可选，永不改变解析结果。
#[logos(skip r"[ \t\n\r,;]+")]
#[logos(skip r"//[^\n]*")]
// 行注释以 `#` 开头，但颜色字面量也以 `#` 开头（如 #ff00ff）。
// 若注释规则匹配 `#` 后紧跟十六进制字符的颜色，会将其当作注释整体丢弃，
// 导致颜色值丢失、解析器错位（表现为 "Expected identifier, got LBrace"）。
// 因此约定：`#` 后紧跟十六进制字符时视为颜色，不作为注释；
// 真正的注释要求 `#` 后先出现一个非十六进制的字符（通常是空格、或换行）。
// 注：第二个字符类不得排除 `\n`，否则「空注释行」（只有一个 `#` 紧跟换行）将既
// 不匹配注释、也不匹配颜色，logos 报 Err → panic（曾在 GUI 里打死 UI 线程致整窗卡死）。
// 仍由尾部 `[^\n]*` 把注释严格约束在本行内，不会跨行吞掉后续内容。
#[logos(skip r"#[^0-9a-fA-F][^\n]*")]
pub(crate) enum RawToken {
    #[token("{{")]
    InterpolationStart,
    #[token("}}")]
    InterpolationEnd,
    // `{{...}}` 整段抢占**最长匹配**，内部的运算符/括号/逗号/中文不被主词法器拆开。
    // 语法边界写死：表达式内不得出现 `}` 字符（故 `[^{}]*` 已足够）；无法整体匹配时（如 `{{a}`）
    // logos 自动回落到上面的 `{{` token，由解析侧容错处理。
    // **被否备选（勿再走一遍）**：给主词法器加 `+ - * / ( ) ,` 运算符臂——`；` 在 skip 表里
    // 同时承担「属性分隔」与 `AttrValue::Values` 数组语义（如 `values: 1,2,3`），改 skip 即全局破。
    #[regex(r"\{\{[^{}]*\}\}")]
    InterpRaw,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(":")]
    Colon,
    #[token("match_parent")]
    MatchParent,
    #[token("wrap_content")]
    WrapContent,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("url")]
    Url,
    // 支持可选前导负号：用于 PropertyAnimation 的 from/to、绝对坐标 x/y 等需要负值的场景。
    // 安全性：DSL 中的连字符只出现在以字母开头的标识符里（如 font-size、ease-in-out），
    // logos 按最长匹配整体识别为 Ident，不会走到本规则的 `-`；因此本规则只匹配
    // 独立出现的负数（如 `to: -680`），不会与既有属性名/颜色冲突。
    #[regex(r"-?[0-9]+\.?[0-9]*", parse_number)]
    Number(f32),
    #[regex(r"#[0-9a-fA-F]{6}")]
    Color6,
    #[regex(r"#[0-9a-fA-F]{8}")]
    Color8,
    #[regex(r"#[0-9a-fA-F]{3}")]
    Color3,
    /// 非法位数十六进制颜色：整段吞掉并交给 warn_bad_color_once 定向诊断，
    /// 不再被静默拆成「合法颜色 + 数字」。声明在 Color3/6/8 之后，同长度由合法颜色优先。
    #[regex(r"#[0-9a-fA-F][0-9a-fA-F]*")]
    BadColor,
    // 支持 `\"` 转义（advice §84）：`\"` 不终止字符串，`\\` 表示一个字面反斜杠。
    // 写成 `(\\.|[^"\\])*` —— 转义对优先，其余任意非引号/非反斜杠字符（含换行）照收。
    #[regex(r#""(\\.|[^"\\])*""#)]
    DoubleString,
    #[regex(r#"'[^']*'"#)]
    SingleString,
    // 反引号模板：整体贪婪匹配 `...`，其间可含空格、中文、{{field}} 等，
    // 由 logos 一次性吞掉，内部的花括号不会被拆成独立 token。
    #[regex(r"`[^`]*`")]
    BacktickString,
    #[regex(r"[a-zA-Z_$@][a-zA-Z0-9_$@\-]*")]
    Ident,
    // 放开**裸写**的「`|` 组合值」（如 `gravity: left|bottom`）。`|` 不在标识符字符类内，
    // 旧行为下裸组合值会被拆成两段 `AttrValue::Values`、落到取值口即「该轴未声明」静默不生效，
    // 只能整体加引号。本规则让 logos 在同一位置对 `ident|ident[|...]` 取**最长匹配**、整体吞成
    // 一个 Ident（与引号版产出同一 `AttrValue::String` ⇒ gravity / justify 消费口零改动即认）。
    // 不误伤：① `{{...}}` 里的 `|`（逻辑或 / 按位或）由 InterpRaw 从 `{{` 起整体抢占、走不到这里；
    // ② Unit 规则 `px|hx|dp|pt|xh` 是「五个单位串的或」而非含字面 `|`、不产 `|`；③ 属性名 / tag 恒无 `|`。
    // 组合值裸写仍**不得在 `|` 两侧留空格**（空格属 skip、会打断整体匹配）；要带空格请用引号版。
    #[regex(r"[a-zA-Z_$@][a-zA-Z0-9_$@\-]*(\|[a-zA-Z_$@][a-zA-Z0-9_$@\-]*)+")]
    PipeIdent,
    #[token("%")]
    #[regex(r"px|hx|dp|pt|xh")]
    Unit,
}

fn parse_number(lex: &mut Lexer<RawToken>) -> Option<f32> {
    let slice = lex.slice();
    slice.parse().ok()
}

/// 反转义双引号串里的 `\"` 与 `\\`（advice §84）。
///
/// 词法正则已把 `\"` / `\\` 当作转义整体吞入，这里还原为字面字符。
/// 只处理这两种转义：`\n`、`\t` 等**不**转换——与 `Code` 组件的既有口径一致
/// （`Code::set_text` 不做 `\n` 换行反转义，多行代码靠真实跨行字符串）。
/// 因此本改动只新增「串内可写双引号」，不改变任何既有转义序列的语义。
fn unescape_double_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek().copied() {
                Some('"') => { chars.next(); out.push('"'); }
                Some('\\') => { chars.next(); out.push('\\'); }
                _ => out.push('\\'), // `\n` 等保持原样（连同反斜杠）
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// 将 logos 的 RawToken 转换为高级 Token
fn convert_token(raw: RawToken, lex: &Lexer<RawToken>) -> Option<Token> {
    match raw {
        RawToken::Colon => Some(Token::Colon),
        RawToken::LBrace => Some(Token::LBrace),
        RawToken::RBrace => Some(Token::RBrace),
        RawToken::InterpolationStart => Some(Token::InterpolationStart),
        RawToken::InterpolationEnd => Some(Token::InterpolationEnd),
        RawToken::InterpRaw => {
            // 去掉首尾 `{{` `}}`，保留内部原文（含前后空白），由 `interp` 子词法器接手
            let s = lex.slice();
            Some(Token::InterpRaw(s[2..s.len() - 2].to_string()))
        }
        RawToken::MatchParent => Some(Token::MatchParent),
        RawToken::WrapContent => Some(Token::WrapContent),
        RawToken::True => Some(Token::Bool(true)),
        RawToken::False => Some(Token::Bool(false)),
        RawToken::Number(n) => Some(Token::Number(n)),
        RawToken::Color6 => {
            let s = lex.slice().to_string();
            Some(Token::Color(s))
        }
        RawToken::Color8 => {
            let s = lex.slice().to_string();
            Some(Token::Color(s))
        }
        RawToken::Color3 => {
            let s = lex.slice();
            let mut expanded = String::from("#");
            for c in s.chars().skip(1) {
                expanded.push(c);
                expanded.push(c);
            }
            Some(Token::Color(expanded))
        }
        RawToken::BadColor => {
            // 报定向诊断后保留为字符串字面量占位：既不伪造颜色值，也不让下游把下一个属性名
            // 误当作本属性的值而吞掉后续属性/组件（直接返回 None 会破坏 token 对齐）。
            warn_bad_color_once(lex.slice());
            Some(Token::StringLit(lex.slice().to_string()))
        }
        RawToken::DoubleString => {
            let s = lex.slice();
            let content = unescape_double_quoted(&s[1..s.len()-1]);
            Some(Token::StringLit(content))
        }
        RawToken::SingleString => {
            let s = lex.slice();
            let content = s[1..s.len()-1].to_string();
            Some(Token::StringLit(content))
        }
        RawToken::BacktickString => {
            // 去掉首尾反引号，保留内部原样文本（含 {{field}} 标记），交由运行时替换
            let s = lex.slice();
            let content = s[1..s.len()-1].to_string();
            Some(Token::TemplateLit(content))
        }
        RawToken::Ident => {
            let s = lex.slice().to_string();
            Some(Token::Ident(s))
        }
        RawToken::PipeIdent => {
            // 裸写 `|` 组合值（如 `left|bottom`）整体吞成一个 Ident，
            // 下游按单值解析为 `AttrValue::String("left|bottom")` ⇒ 与引号版同形态、消费口零改动。
            let s = lex.slice().to_string();
            Some(Token::Ident(s))
        }
        RawToken::Unit => {
            let s = lex.slice().to_string();
            Some(Token::Unit(s))
        }
        RawToken::Url => {
            // url 后面需要手动解析 (...) 内容
            // logos 不支持可变长度上下文，所以这里返回 None，
            // 由 tokenize() 函数特殊处理
            None
        }
    }
}

/// 使用 logos 进行词法分析，返回 Token 列表
fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut lex = RawToken::lexer(input);

    while let Some(result) = lex.next() {
        if let Ok(raw) = result {
            if raw == RawToken::Url {
                // logos 的 #[token("url")] 会匹配裸词 `url`，与 CSS 函数 url(...) 及「名为 url 的属性」
                // 共用同一 token。仅当其后首个非空白字符为 '(' 时才是 url() 函数，需吞掉 (...) 内容；
                // 否则 `url` 是被当作属性名/标识符使用（如 Html 的 `url: "https://..."`），按普通 Ident
                // 输出。此前无条件进 parse_url_content，遇 `url:` 会 panic "Expected '(' after url" 打死 UI 线程。
                let is_url_fn = lex
                    .remainder()
                    .chars()
                    .find(|c| !c.is_whitespace())
                    == Some('(');
                if is_url_fn
                    && let Some(url_content) = parse_url_content(lex.remainder())
                {
                    // 特殊处理 url(...) 语法
                    tokens.push(Token::Url(url_content.content));
                    // 将 lexer 前进到 url(...) 之后的位置
                    lex.bump(url_content.consumed_bytes);
                } else {
                    // url(...) 未闭合 / 畸形时降级为普通标识符，不 panic、不吞后续结构
                    if is_url_fn {
                        warn_parse_once(None);
                    }
                    tokens.push(Token::Ident("url".to_string()));
                }
            } else if let Some(token) = convert_token(raw, &lex) {
                tokens.push(token);
            }
        } else {
            // 未识别字符**不再 panic**。
            // 旧行为在此 `panic!("Unexpected character in UI file")`，历史上曾在 GUI 里打死 UI 线程
            // 致整窗卡死（见上方颜色/注释规则的注释）。表达式接入后，主词法器仍可能遇到残留的
            // 畸形写法（如表达式外的裸中文、`{{` 落单），统一改为「跳过 + 去重告警」，
            // 页面其余部分照常工作。
            //
            // **绝不能再手动 bump**：logos 派生的错误分支是
            // `fn _error(lex) { lex.bump_unchecked(1); lex.error(); }`，而
            // `error()` 内部 `token_end = source.find_boundary(token_end)` 已把游标推到
            // **下一个字符边界**（对 `&str` 逐字节前跳到 UTF-8 边界），
            // 即返回时游标必然已前进、`slice()` 就是那段非法文本；
            // 此处再 bump 一次会跨进下一个字符中间，命中 logos 的
            // `assert!(source.is_boundary(token_end), "Invalid Lexer bump")`。
            let bad = lex.slice();
            if bad.is_empty() {
                // 理论不可达（logos 保证前跳）；兜底「停词法」而非死循环，交给解析侧报结构错误
                break;
            }
            warn_lex_once(bad);
        }
    }

    tokens
}

/// url(...) 内容解析结果
struct UrlParseResult {
    content: String,
    consumed_bytes: usize,
}

/// 解析 url(...) 的内容，返回内容和消耗的字节数；畸形写法返回 `None`（不 panic）。
fn parse_url_content(remainder: &str) -> Option<UrlParseResult> {
    let mut chars = remainder.chars().peekable();
    let mut consumed = 0usize;

    // 跳过空白
    while let Some(&ch) = chars.peek() {
        if ch == ' ' || ch == '\n' || ch == '\t' || ch == '\r' {
            consumed += ch.len_utf8();
            chars.next();
        } else {
            break;
        }
    }

    // 期望 '('
    match chars.peek() {
        Some(&'(') => {
            consumed += '('.len_utf8();
            chars.next();
        }
        _ => return None,
    }

    // 跳过空白
    while let Some(&ch) = chars.peek() {
        if ch == ' ' || ch == '\n' || ch == '\t' || ch == '\r' {
            consumed += ch.len_utf8();
            chars.next();
        } else {
            break;
        }
    }

    // 检查是否有引号
    let mut has_quotes = false;
    let mut quote_char = '"';
    if let Some(&ch) = chars.peek()
        && (ch == '"' || ch == '\'') {
            has_quotes = true;
            quote_char = ch;
            consumed += ch.len_utf8();
            chars.next();
        }

    // 读取内容
    let mut content = String::new();
    while let Some(&ch) = chars.peek() {
        if has_quotes && ch == quote_char {
            consumed += ch.len_utf8();
            chars.next();
            // 跳过引号后的空白
            while let Some(&ch2) = chars.peek() {
                if ch2 == ' ' || ch2 == '\n' || ch2 == '\t' || ch2 == '\r' {
                    consumed += ch2.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            break;
        } else if !has_quotes && ch == ')' {
            break;
        } else {
            content.push(ch);
            consumed += ch.len_utf8();
            chars.next();
        }
    }

    // 期望 ')'
    match chars.peek() {
        Some(&')') => {
            consumed += ')'.len_utf8();
        }
        _ => return None,
    }

    Some(UrlParseResult {
        content,
        consumed_bytes: consumed,
    })
}

/// 同一个非法片段的**进程级去重告警**表（口径同 `warn_unknown_tag_once`）。
/// 以「整段非法文本」为键：多字节字符被 logos 前跳后可能一次覆盖多个字节，
/// 按键去重比按字符去重更贴近「同一处写法只报一次」的意图。
static LEX_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 同一种非法写法只告警一次（畸形 .ui 往往同一字符成百次出现，不去重即刷屏）。
/// 锁中毒由其它线程 panic 引起，与本模块无关 ⇒ 接管中毒内部数据而非 `unwrap`。
fn warn_lex_once(bad: &str) {
    let need_warn = LEX_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(bad.to_string());
    if need_warn {
        // 统一诊断出口（advice §85）：本表保留以兼容原去重口径，实际输出收敛到单一出口。
        unified_degrade_warn(
            DegradeDomain::Lex,
            &format!("lex={bad}"),
            "UI 文件含无法识别的文本，已跳过（不再 panic）",
            "检查该处是否有拼写错误或非法字符",
        );
    }
}

/// 非法位数颜色字面量的进程级去重诊断表（如 `#12345` / `#1234567`）。
static BAD_COLOR_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// `#` 后紧跟十六进制字符但位数不是 3 / 6 / 8 时给出定向诊断（不再静默拆成颜色 + 数字）。
fn warn_bad_color_once(slice: &str) {
    let need_warn = BAD_COLOR_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(slice.to_string());
    if need_warn {
        unified_degrade_warn(
            DegradeDomain::Lex,
            &format!("bad-color={slice}"),
            &format!("非法颜色字面量 '{slice}'：十六进制位数只能是 3 / 6 / 8"),
            "改写成 #rgb / #rrggbb / #rrggbbaa；若想写注释请以 '# '（井号加空格）或 '//' 开头",
        );
    }
}

/// 属性值/结构位置意外 token 的**进程级去重告警**表（口径同 [`warn_lex_once`]）
static PARSE_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 语法侧容错的告警出口：同一种意外 token（含 `None` = 文件提前结束）只报一次。
fn warn_parse_once(tok: Option<&Token>) {
    let key = format!("{tok:?}");
    let need_warn = PARSE_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key);
    if need_warn {
        // 统一诊断出口（advice §85）：本表保留以兼容原去重口径，实际输出收敛到单一出口。
        unified_degrade_warn(
            DegradeDomain::Parse,
            &format!("parse={tok:?}"),
            "UI 文件结构异常，遇到意外 token，已跳过该处（不再 panic）",
            "检查该处的括号配对与属性分隔（; 或空白）",
        );
    }
}

/// 伪类块（`:hover` / `:clicked` / `:pressed` / `:active`）里写了却不被消费的属性。
///
/// 工厂侧伪类只解析颜色三件套（`background-color` / `border-color` / `color`，见
/// `pseudo_color`），`border-width` 等尺寸属性在伪类块里写了会被静默忽略（`button.md` 已
/// 明示）。这类误写构建期即可判定，纳入 §85「静态前置」诊断：按 `tag + 伪类 + 属性名`
/// 去重，报一次「写了不响」并给出改法（写到组件常态属性上）。
fn warn_pseudo_unsupported(tag: &str, pseudo: &str, key: &str) {
    if !matches!(key, "border-width") {
        return;
    }
    unified_degrade_warn(
        DegradeDomain::AttrValue,
        &format!("pseudo:{tag}:{pseudo}.{key}"),
        &format!("{tag} 的 :{pseudo} 块里写了 {key}，但伪类只支持颜色（background-color/border-color/color），border-width 被忽略"),
        "把 border-width 写到组件的常态属性上（边框粗细只有常态一个值）",
    );
}

/// 双引号串内含 `{{…}}` 的**进程级去重告警**表（口径同 [`warn_lex_once`]）。
/// 键 = 「属性名 + 截断后的字面量内容」：属性名必须入键，否则不同属性上的同类误写会互相压制；
/// 内容也入键，否则同一属性下的多处误写只报第一条。
static QUOTE_INTERP_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 双引号是**字面量**：里面的 `{{…}}` 既不成 [`AttrValue::Interpolation`]、也不成 [`AttrValue::Template`]
/// ⇒ 绑定压根没登记、屏上原样画 `{{field}}`，而过去全程静默。
/// 本函数只告警、**不改语义**：把双引号一并接进插值分流会推翻既有页面的字面量口径，风险远大于收益。
fn warn_quoted_interp(key: &str, value: &AttrValue) {
    match value {
        AttrValue::String(s) => {
            if !s.contains("{{") {
                return;
            }
            let sample: String = s.chars().take(48).collect();
            let need_warn = QUOTE_INTERP_WARNED
                .write()
                .unwrap_or_else(|p| p.into_inner())
                .insert(format!("{key}={sample}"));
            if need_warn {
                // 统一诊断出口（advice §85）：本表保留以兼容原去重口径与单测，实际输出收敛到单一出口。
                unified_degrade_warn(
                    DegradeDomain::Binding,
                    &format!("{key}={sample}"),
                    &format!("属性 {key} 的双引号串内含 {{{{…}}}} 占位符（{sample}）：双引号是字面量，既不登记绑定也不做模板替换，屏上会原样显示这串文本"),
                    "需反应式取值请改用反引号模板（`{{field}}`）或去掉引号裸写 {{field}}；若由组件自行解析占位符或本就是展示花括号的说明文字可忽略",
                );
            }
        }
        // 复合值下钻：`Values` 来自多值简写，`Border` 来自 border 三段简写
        AttrValue::Values(items) => items.iter().for_each(|v| warn_quoted_interp(key, v)),
        AttrValue::Border(a, b, c) => [a, b, c].iter().for_each(|v| warn_quoted_interp(key, v)),
        _ => {}
    }
}

/// 文字色 `color` 写渐变时的解析期兜底诊断（advice §84/§85）。
///
/// 文字走单色字形光栅化，`ColorStyle::Gradient` 在文字路径只会取首色，写渐变不会报错；
/// 这里只报一次诊断、不改语义（值仍按既有逻辑解析）。渐变用于 `background-color` /
/// `border-color` 是合法写法，故只匹配精确键 `color`，不误伤这两个属性。
fn warn_unsupported_text_gradient(key: &str, value: &AttrValue) {
    if key != "color" {
        return;
    }
    fn gradient_str(v: &AttrValue) -> Option<&str> {
        match v {
            AttrValue::String(s) if s.contains("gradient(") => Some(s),
            AttrValue::Values(items) => items.iter().find_map(gradient_str),
            _ => None,
        }
    }
    if let Some(s) = gradient_str(value) {
        let sample: String = s.chars().take(48).collect();
        unified_degrade_warn(
            DegradeDomain::AttrValue,
            "text-color=gradient",
            &format!("属性 color 写了渐变（{sample}），但文字色仅支持纯色：字形光栅按单色取首色标，渐变不会生效"),
            "改用 color: #RRGGBB；渐变请写在 background-color / border-color 上",
        );
    }
}

/// `{{...}}` 的分流：
/// - 纯字段名 ⇒ [`AttrValue::Interpolation`]，语义与历史完全一致（⇒ 既有页面零行为变化）；
/// - 含运算符/函数/三元 ⇒ [`AttrValue::Expression`]，存原文（不含花括号）。
fn interp_attr_value(raw: &str) -> AttrValue {
    let inner = raw.trim();
    if interp::is_pure_field(inner) {
        AttrValue::Interpolation(inner.to_string())
    } else {
        AttrValue::Expression(inner.to_string())
    }
}

// ======================== 3. 语法分析 (Parser) ========================

/// 行模板锚点标签：其子树由 List / Table / Tree / GridView / Repeater 等按行数据自行展开
/// `{{}}`，故双引号串内的 `{{field}}` 是合法写法，不适用 `warn_quoted_interp` 的字面量告警。
const ROW_TEMPLATE_TAGS: &[&str] = &[
    "ListItemLayout", "TreeItemLayout", "TableRowLayout", "GridItemLayout",
    "TableColumnLayout", "Column", "Option", "Radio", "DropdownItem", "Repeater",
];

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn consume(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        self.pos += 1;
        tok
    }

    /// `expect` **不再 panic**。
    ///
    /// 命中则消费；不命中同样消费（保证游标必然前进）并去重告警；token 已耗尽时只告警不消费。
    /// 畸形 .ui（尤其是词法侧跳过非法文本后留下的结构残渣）最多丢一段，不再打死 UI 线程。
    fn expect(&mut self, expected: Token) {
        let got = self.peek().cloned();
        let Some(got) = got else {
            warn_parse_once(None);
            return;
        };
        self.pos += 1;
        if got != expected {
            warn_parse_once(Some(&got));
        }
    }

    /// [`Self::expect`] 的标识符版：同样「不命中 ⇒ 跳过 + 告警」，返回空名而非 panic。
    /// 空 tag 会在 `widget_factory` 那侧命中「未知组件」去重告警，用户仍能看到问题出在哪。
    fn expect_ident(&mut self) -> String {
        let got = self.peek().cloned();
        match got {
            Some(Token::Ident(s)) => {
                self.pos += 1;
                s
            }
            Some(_) => {
                self.pos += 1;
                warn_parse_once(got.as_ref());
                String::new()
            }
            None => {
                warn_parse_once(None);
                String::new()
            }
        }
    }

    /// 解析一个伪类块 `:hover { ... }` / `:clicked { ... }` / `:pressed { ... }`，
    /// 将属性写入 [Component] 对应的 map。调用方已消费 `:` 与伪类名 `pseudo`；
    /// 此处消费紧随其后的 `{ key: value ... }`。未知伪类经统一诊断出口告警并跳过整块（不 panic）。
    fn parse_pseudo_block(&mut self, component: &mut Component, pseudo: &str, in_row_template: bool) {
        // 目标伪类桶：:hover / :clicked / :pressed / :active 四选一；未知伪类告警后跳过块内容。
        let bucket = match pseudo {
            "hover" => Some(0u8),
            "clicked" => Some(1u8),
            "pressed" => Some(2u8),
            "active" => Some(3u8),
            other => {
                unified_degrade_warn(
                    DegradeDomain::Parse,
                    &format!("pseudo=:{other}"),
                    &format!("未知伪类 :{other}，仅支持 :hover / :clicked / :pressed / :active"),
                    "改用上述四种伪类之一，或检查拼写",
                );
                None
            }
        };
        self.expect(Token::LBrace);
        while let Some(tok) = self.peek() {
            if *tok == Token::RBrace {
                break;
            }
            let (key, value) = self.parse_attribute(in_row_template);
            if let Some(bucket) = bucket {
                // advice §85 静态诊断：伪类块不支持的属性（如 border-width）写了会被忽略，报一次。
                warn_pseudo_unsupported(&component.tag, pseudo, &key);
                let map = match bucket {
                    1 => &mut component.clicked_attributes,
                    2 => &mut component.pressed_attributes,
                    3 => &mut component.active_attributes,
                    _ => &mut component.hover_attributes,
                };
                map.insert(key, value);
            }
        }
        self.expect(Token::RBrace);
    }

    /// 解析整个程序：一个或多个顶层组件
    pub fn parse_program(&mut self) -> Vec<Component> {
        let mut components = Vec::new();
        while self.pos < self.tokens.len() {
            components.push(self.parse_component(false));
        }
        components
    }

    /// 解析单个组件，例如 `VLayout { ... }` 或 `Label { text: "Hi" }`
    fn parse_component(&mut self, parent_in_row_template: bool) -> Component {
        let tag = self.expect_ident();
        let in_row_template = parent_in_row_template || ROW_TEMPLATE_TAGS.contains(&tag.as_str());
        let mut component = Component::new(tag);
        
        if let Some(Token::Colon) = self.peek() {
            self.consume();
            let pseudo = self.expect_ident();
            self.parse_pseudo_block(&mut component, &pseudo, in_row_template);
            return component;
        }
        
        if let Some(Token::LBrace) = self.peek() {
            self.consume();
            while let Some(tok) = self.peek() {
                if *tok == Token::RBrace {
                    break;
                }
                
                if let Some(Token::Colon) = self.peek() {
                    self.consume();
                    let pseudo = self.expect_ident();
                    self.parse_pseudo_block(&mut component, &pseudo, in_row_template);
                    continue;
                }
                
                if let Token::Ident(_) = tok {
                    let next_pos = self.pos + 1;
                    
                    if next_pos < self.tokens.len() && self.tokens[next_pos] == Token::LBrace {
                        component.children.push(self.parse_component(in_row_template));
                        continue;
                    }
                }
                let (key, value) = self.parse_attribute(in_row_template);
                component.attributes.insert(key, value);
            }
            self.expect(Token::RBrace);
        }
        
        component
    }

    /// 解析一个属性: `key : value`
    fn parse_attribute(&mut self, in_row_template: bool) -> (String, AttrValue) {
        let key = self.expect_ident();
        self.expect(Token::Colon);
        
        let value = if key == "weight" {
            // `weight` 的数值简写；此处不得 `unwrap()`（文件截断时 peek 为 None ⇒ panic）
            match self.peek().cloned() {
                Some(Token::Number(n)) => {
                    self.consume();
                    // `Weight(i32)` 是历史口径：小数四舍五入后再转整数，避免 `1.6` 被静默截成 `1`
                    AttrValue::Weight(n.round() as i32)
                }
                _ => self.parse_attr_value(),
            }
        } else if key == "border" && self.is_border_shorthand() {
            // CSS 三段简写（厚度 线型 颜色，如 `1px solid #ccc`）才走本分支。
            // 其余写法（`border: false`、`border: "none"`、`border: #ccc`、`border: {{expr}}`）
            // 是「开关 / 单值」语义，交给下面的一般分支：旧代码对 border 无条件按三段强读，
            // 凑不满三段会在 unwrap() 上 panic，还会把下一个属性名当作三段之一吞掉。
            let val1 = self.parse_single_attr_value_border();
            let val2 = self.parse_single_attr_value_border();
            let val3 = self.parse_single_attr_value_border();
            if let (Some(a), Some(b), Some(c)) = (val1, val2, val3) {
                AttrValue::Border(Box::new(a), Box::new(b), Box::new(c))
            } else {
                warn_parse_once(None);
                AttrValue::String(String::new())
            }
        } else {
            // 一般属性：支持"一个属性多个值"（CSS 简写风格，如 margin: 10px 20px 30px 40px）。
            // 单值时保持原样返回（向后兼容），多值时返回 AttrValue::Values。
            self.parse_attr_values()
        };
        
        // 双引号内的 `{{}}` 是最难查的一类误写（不报错、不告警，直接把占位符画上屏）
        // ⇒ 在此统一提示。行模板子树（ROW_TEMPLATE_TAGS）由组件按行展开 `{{}}`，属合法写法，故豁免；
        // 只告警，不改上面已算好的 value。
        if !in_row_template {
            warn_quoted_interp(&key, &value);
        }
        warn_unsupported_text_gradient(&key, &value);

        (key, value)
    }

    /// 解析一个属性的值，支持多个连续值：
    /// - 只有一个值时直接返回该值（与旧的单值行为一致）
    /// - 有多个连续值时返回 AttrValue::Values(vec)
    ///
    /// 多值的边界由 `is_next_token_attr_name_or_end` 判定：当遇到下一个属性名
    /// (`Ident` 紧跟 `:`)、子组件标签 (`Ident` 紧跟 `{`) 或结束符 `}` 时停止贪婪读取。
    fn parse_attr_values(&mut self) -> AttrValue {
        let mut values: Vec<AttrValue> = Vec::new();
        while let Some(v) = self.parse_single_attr_value() {
            values.push(v);
            if self.is_next_token_attr_name_or_end() {
                break;
            }
        }
        match values.len() {
            // 无法按值解析（如首个 token 是 url/特殊值）时，回退到旧的单值逻辑
            0 => self.parse_attr_value(),
            1 => values.into_iter().next().unwrap(),
            _ => AttrValue::Values(values),
        }
    }
    
    /// 专门为 border 解析单个值，不提前终止
    fn parse_single_attr_value_border(&mut self) -> Option<AttrValue> {
        match self.peek() {
            Some(Token::Number(n)) => {
                let n = *n;
                self.consume();
                let unit = match self.peek().cloned() {
                    Some(Token::Unit(u)) => {
                        self.consume();
                        Some(u)
                    }
                    _ => None,
                };
                Some(AttrValue::Number(n, unit))
            }
            Some(Token::Color(c)) => {
                let c = c.clone();
                self.consume();
                Some(AttrValue::Color(c))
            }
            Some(Token::StringLit(s)) => {
                let s = s.clone();
                self.consume();
                Some(AttrValue::String(s))
            }
            Some(Token::Ident(ident)) => {
                let s = ident.clone();
                self.consume();
                Some(AttrValue::String(s))
            }
            _ => None,
        }
    }

    /// 判断 `border` 的后续 token 是否构成 CSS 三段简写（厚度 + 线型 + 颜色）。
    /// 第一段须为数值（可带单位），第二段须为线型关键字（`solid`/`dashed`/`dotted` 等），
    /// 第三段为颜色 / 颜色串 / 标识符；避免把任意三个连续 token 误当简写吞掉后续属性。
    fn is_border_shorthand(&self) -> bool {
        let mut k = self.pos;
        if !matches!(self.tokens.get(k), Some(Token::Number(_))) {
            return false;
        }
        k += 1;
        if matches!(self.tokens.get(k), Some(Token::Unit(_))) {
            k += 1;
        }
        const STYLES: &[&str] = &[
            "solid", "dashed", "dotted", "double", "none",
            "groove", "ridge", "inset", "outset",
        ];
        if !matches!(self.tokens.get(k), Some(Token::Ident(s)) if STYLES.contains(&s.as_str())) {
            return false;
        }
        k += 1;
        matches!(
            self.tokens.get(k),
            Some(Token::Color(_) | Token::StringLit(_) | Token::Ident(_))
        )
    }

    /// 检查下一个 token 是否是一个属性名或者结束标记
    fn is_next_token_attr_name_or_end(&self) -> bool {
        let pos1 = self.pos;
        if pos1 >= self.tokens.len() {
            return true;
        }
        // 检查是否是 RBrace（组件结束）
        if matches!(self.tokens[pos1], Token::RBrace) {
            return true;
        }
        // 检查是否是下一个属性名（Ident 后面跟着 Colon）
        let pos2 = pos1 + 1;
        if pos2 < self.tokens.len()
            && matches!(&self.tokens[pos1], Token::Ident(_)) && matches!(self.tokens[pos2], Token::Colon) {
                return true;
            }
        // 检查是否是 Ident 后面跟着 LBrace（组件标签）
        if pos2 < self.tokens.len()
            && matches!(&self.tokens[pos1], Token::Ident(_)) && matches!(self.tokens[pos2], Token::LBrace) {
                return true;
            }
        false
    }

    /// 容错扫描：`{{` 未能被主词法器整体吞下（形如 `{{a}` 少一个右括号、`{{` 落单未闭合）时的残局。
    ///
    /// 旧实现用 `expect_ident()` + `expect(Token::InterpolationEnd)` 硬读，任何偏差都 panic
    /// （与 `tokenize` 的旧 panic 臂同类的打死 UI 线程风险）。现改为：把到最近 `}}` / `}` / 输入
    /// 结束之间可拼的文本收进 [`AttrValue::Expression`]，交 `interp` 在运行期出诊断 ⇒ 不 panic。
    fn scan_interp_tolerant(&mut self) -> AttrValue {
        let mut buf = String::new();
        while let Some(tok) = self.peek().cloned() {
            match tok {
                Token::InterpolationEnd => {
                    self.consume();
                    break;
                }
                // 遇到 `}` 即组件结束，**不消费**，交外层循环收尾
                Token::RBrace => break,
                Token::Ident(s) | Token::StringLit(s) | Token::TemplateLit(s) => {
                    buf.push_str(&s);
                    self.consume();
                }
                Token::InterpRaw(s) => {
                    buf.push_str(&s);
                    self.consume();
                }
                Token::Number(n) => {
                    buf.push_str(&n.to_string());
                    self.consume();
                }
                Token::Unit(u) => {
                    buf.push_str(&u);
                    self.consume();
                }
                Token::InterpolationStart => {
                    buf.push_str("{{");
                    self.consume();
                }
                // 其余 token（`:` `,` `{` 等）无法拼为表达式文本：直接停止，不吃掉后续属性分隔结构
                _ => break,
            }
        }
        interp_attr_value(&buf)
    }

    /// 解析单个属性值（现在不常用，但保留以防万一）
    fn parse_single_attr_value(&mut self) -> Option<AttrValue> {
        match self.peek() {
            Some(Token::Number(n)) => {
                let n = *n;
                self.consume();
                let unit = match self.peek().cloned() {
                    Some(Token::Unit(u)) => {
                        self.consume();
                        Some(u)
                    }
                    _ => None,
                };
                Some(AttrValue::Number(n, unit))
            }
            Some(Token::Color(c)) => {
                let c = c.clone();
                self.consume();
                Some(AttrValue::Color(c))
            }
            Some(Token::MatchParent) => {
                self.consume();
                Some(AttrValue::MatchParent)
            }
            Some(Token::WrapContent) => {
                self.consume();
                Some(AttrValue::WrapContent)
            }
            Some(Token::StringLit(s)) => {
                let s = s.clone();
                self.consume();
                Some(AttrValue::String(s))
            }
            Some(Token::TemplateLit(s)) => {
                let s = s.clone();
                self.consume();
                Some(AttrValue::Template(s))
            }
            Some(Token::InterpRaw(raw)) => {
                let raw = raw.clone();
                self.consume();
                // 表达式后可跟单位（如 `width: {{w + 20}}px`）：主词法器把 `px` 当独立 Unit token，
                // 不吞就会残留到下一轮 `parse_attribute` 并在 `expect_ident()` 上 panic。
                // 单位在此丢弃：locate 拿到的是已解析的纯数值文本，带不带 `px` 对布局结果一致。
                if matches!(self.peek(), Some(Token::Unit(_))) {
                    self.consume();
                }
                Some(interp_attr_value(&raw))
            }
            Some(Token::InterpolationStart) => {
                self.consume(); // 吃掉 '{{'
                Some(self.scan_interp_tolerant())
            }
            Some(Token::Bool(b)) => {
                let b = *b;
                self.consume();
                Some(AttrValue::Bool(b))
            }
            Some(Token::Url(u)) => {
                let u = u.clone();
                self.consume();
                Some(AttrValue::Url(u))
            }
            Some(Token::Ident(ident)) => {
                let s = ident.clone();
                self.consume();
                Some(AttrValue::String(s))
            }
            _ => None,
        }
    }

    /// 解析属性值
    fn parse_attr_value(&mut self) -> AttrValue {
        // token 已耗尽（文件截断）不得 `unwrap()` panic，退化为空字符串
        if self.peek().is_none() {
            warn_parse_once(None);
            return AttrValue::String(String::new());
        }
        match self.peek().unwrap() {
            Token::Number(n) => {
                let n = *n;
                self.consume();
                let unit = match self.peek().cloned() {
                    Some(Token::Unit(u)) => {
                        self.consume();
                        Some(u)
                    }
                    _ => None,
                };
                AttrValue::Number(n, unit)
            }
            Token::Color(c) => {
                let c = c.clone();
                self.consume();
                AttrValue::Color(c)
            }
            Token::MatchParent => {
                self.consume();
                AttrValue::MatchParent
            }
            Token::WrapContent => {
                self.consume();
                AttrValue::WrapContent
            }
            Token::StringLit(s) => {
                let s = s.clone();
                self.consume();
                AttrValue::String(s)
            }
            Token::TemplateLit(s) => {
                let s = s.clone();
                self.consume();
                AttrValue::Template(s)
            }
            Token::Ident(s) => {
                let s = s.clone();
                self.consume();
                AttrValue::String(s)
            }
            Token::Url(s) => {
                let s = s.clone();
                self.consume();
                AttrValue::Url(s)
            }
            Token::InterpRaw(raw) => {
                let raw = raw.clone();
                self.consume();
                // 同 `parse_single_attr_value`：丢弃紧随的单位，避免残留 token 打死解析
                if matches!(self.peek(), Some(Token::Unit(_))) {
                    self.consume();
                }
                interp_attr_value(&raw)
            }
            Token::InterpolationStart => {
                self.consume(); // 吃掉 '{{'
                self.scan_interp_tolerant()
            }
            _ => {
                // （语法侧）：属性值位置的意外 token **不再 panic**。
                // 进到此处意味着 `parse_attr_values` 一个值都没读到（如 `{{"}"}}` 这类
                // 主词法器只能整段丢弃的畸形写法）。旧行为直接 `panic!`，曾在 GUI 里打死 UI 线程。
                if matches!(self.peek(), Some(Token::RBrace)) {
                    // `}` 是组件收尾，**必须留给外层**（消费掉会让 `expect(RBrace)` 越界）；
                    // 外层循环见到 `}` 即 break ⇒ 不存在原地踏步。
                    warn_parse_once(self.peek());
                    return AttrValue::String(String::new());
                }
                // 其余 token 必须消费，否则外层 `parse_component` 循环会在同一位置死循环。
                let tok = self.consume();
                warn_parse_once(Some(&tok));
                AttrValue::String(String::new())
            }
        }
    }
}

// ======================== 4. 一个辅助函数：从字符串解析出 Tree ========================

/// 运行期解析入口（兼容签名）：结构错时经 `tracing::error!` 回报（§29 建议 3），
/// 返回截断解析结果——与既有行为完全一致，不改任何调用方。
///
/// 新代码建议改用 [`try_parse_layout`] 拿到 `Result`；编译期门禁由
/// `validate_layout_structure` + `#[view]` 宏承担，本条覆盖「绕过宏、运行期动态解析」的路径。
pub fn parse_layout(input: &str) -> Vec<Component> {
    match try_parse_layout(input) {
        Ok(comps) => comps,
        Err(e) => {
            tracing::error!(
                "parse_layout: .ui 结构校验失败，已返回截断解析结果（可能表现为组件缺失/白屏）。\
                 错误详情: {}；新代码请改用 try_parse_layout 获取 Result。",
                e
            );
            parse_layout_unchecked(input)
        }
    }
}

/// 运行期解析入口（Result 版，§29 建议 3）：先过结构校验，失败返回带行号的错误串，
/// 成功才交给解析器构树。
pub fn try_parse_layout(input: &str) -> Result<Vec<Component>, String> {
    validate_layout_structure(input)?;
    Ok(parse_layout_unchecked(input))
}

/// 只构树、不校验（parse_layout / try_parse_layout 的公共实现）。
fn parse_layout_unchecked(input: &str) -> Vec<Component> {
    let tokens = tokenize(input);
    let mut parser = Parser::new(tokens);
    let mut components = parser.parse_program();
    // `Case` / `When` / `Else` 是构建期结构节点：在此脱糖为普通组件树上的 `hidden` 表达式，
    // 保证 `locate` 与 `layout_results` 从一开始就逐位对齐（不新增第二套求值器）。
    super::case_when::fold_case_when(&mut components);
    components
}

// ======================== 4b. 结构校验（编译期门禁用） ========================

/// 对 `.ui` 原文做**纯结构**校验：花括号配平 + `{{...}}` 插值闭合。
///
/// 设计要点：
/// - 用与运行期**同一个** logos 词法器（[`tokenize`] 的 RawToken）取 token 流，
///   字符串字面量、反引号模板、`{{...}}` 整段插值、注释都已整体成 token 或被跳过，
///   因此其中的 `{` / `}` 不会被误计——这正是对原文数括号做不到的。
/// - 只校语法结构，**不碰语义**（tag 拼错、属性名拼错仍会解成未知组件，属另一类问题）。
/// - 返回 `Result<(), String>`，错误串带行号与成因，供 `#[view]` 在宏展开期拼进
///   `compile_error!`，把「运行期静默白屏」提前为「编译期红编」。
pub fn validate_layout_structure(input: &str) -> Result<(), String> {
    let mut lex = RawToken::lexer(input);
    let mut depth: i32 = 0;
    let mut interp_open = false;

    while let Some(result) = lex.next() {
        let span = lex.span();
        let line = input[..span.start].bytes().filter(|&b| b == b'\n').count() + 1;
        let raw = if let Ok(r) = result { r } else {
            // 未闭合 `{{name` 这类畸形在 logos 层直接出 Err（无闭合 `}}` ⇒ InterpRaw 最长匹配失败，
            // `{{` 单独又与后续标识符粘连失败）。运行期 tokenize 选择跳过，但编译期门禁必须拦下——
            // 这正是「语法错能绿编、运行期白屏」的典型形态。
            let bad = lex.slice();
            if bad.contains("{{") {
                return Err(format!("第 {} 行：未闭合的 '{{{{' 插值（词法器无法解析 '{}'）", line, bad));
            }
            continue; // 其余畸形字符与 tokenize 同口径跳过
        };
        match raw {
            RawToken::LBrace => depth += 1,
            RawToken::RBrace => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!("第 {} 行：多余的 '}}'（组件收尾多于开始）", line));
                }
            }
            RawToken::InterpolationStart => {
                if interp_open {
                    return Err(format!("第 {} 行：嵌套的 '{{{{'（表达式内不得再开插值）", line));
                }
                interp_open = true;
            }
            RawToken::InterpolationEnd => {
                if !interp_open {
                    return Err(format!("第 {} 行：多余的 '}}}}'", line));
                }
                interp_open = false;
            }
            _ => {}
        }
    }
    if interp_open {
        return Err("文件结尾：存在未闭合的 '{{' 插值".to_string());
    }
    if depth > 0 {
        return Err(format!("文件结尾：缺少 {} 个 '}}'（组件未闭合）", depth));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- validate_layout_structure：编译期结构门禁 ----

    #[test]
    fn validate_structure_accepts_balanced_ui() {
        let ok = r#"Window {
            VLayout {
                Button { text: "hi" }
                Label { text: {{name}} }
            }
        }"#;
        assert!(validate_layout_structure(ok).is_ok(), "{:?}", validate_layout_structure(ok));
    }

    #[test]
    fn validate_structure_rejects_missing_brace() {
        let bad = r#"Window { VLayout { Button { text: "hi" } }"#;
        let err = validate_layout_structure(bad).unwrap_err();
        assert!(err.contains("缺少"), "err={}", err);
    }

    #[test]
    fn per_item_at_select_survives_as_attribute() {
        // §84 逐项 @select：菜单项级 `@select: "handler"` 必须作为普通属性留在 attributes，
        // 供 core 的 build_context_menu_items 读出来烘进 command（再经 child_handler 直投）。
        let input = r#"ContextMenu {
            ContextMenuItem { label: "复制" @select: "on_copy" }
            ContextMenuItem { label: "粘贴" command: "on_paste" }
        }"#;
        let comps = parse_layout(input);
        assert_eq!(comps.len(), 1);
        let items = &comps[0].children;
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0].attributes.get("@select"), Some(AttrValue::String(s)) if s == "on_copy"));
        assert!(matches!(items[1].attributes.get("command"), Some(AttrValue::String(s)) if s == "on_paste"));
    }

    #[test]
    fn validate_structure_rejects_extra_brace_with_line() {
        let bad = "Window { Button { text: \"hi\" }\n} }";
        let err = validate_layout_structure(bad).unwrap_err();
        assert!(err.contains("多余") && err.contains("第 2 行"), "err={}", err);
    }

    #[test]
    fn validate_structure_ignores_braces_in_literals_and_interp() {
        let ok = r#"Window {
            Label { text: "literal { braces }" }
            Label { text: `templ { braces } {{name}}` }
            Button { text: {{a + b}} }
        }"#;
        assert!(validate_layout_structure(ok).is_ok(), "{:?}", validate_layout_structure(ok));
    }

    #[test]
    fn validate_structure_rejects_unclosed_interpolation() {
        // 插值开滚筒但全文无 `}}`：词法器出 InterpolationStart 后不再有闭合，走到尾部检查。
        let bad = r#"Window { Label { text: {{name"#;
        let err = validate_layout_structure(bad).unwrap_err();
        assert!(err.contains("插值") || err.contains("{{"), "err={}", err);
    }

    #[test]
    fn try_parse_layout_returns_err_on_structure_fault() {
        let bad = r#"Window { Label { text: "hi" }"#;
        let err = try_parse_layout(bad).unwrap_err();
        assert!(err.contains("}") , "err={}", err);
    }

    #[test]
    fn try_parse_layout_ok_path_matches_parse_layout() {
        let ok = r#"Window { Label { text: "hi" } }"#;
        let via_try = try_parse_layout(ok).unwrap();
        let via_plain = parse_layout(ok);
        assert_eq!(via_try.len(), via_plain.len(), "两条入口构树结果必须一致");
    }

    #[test]
    fn parse_layout_still_returns_components_on_fault() {
        // 兼容口径：结构错不 panic、不返回空，仍给出截断解析结果（错误经 tracing::error! 回报）。
        let comps = parse_layout(r#"Window { Label { text: "hi" }"#);
        assert!(!comps.is_empty(), "截断解析仍应产出已配平的前缀组件");
    }

    fn attrs_of(input: &str) -> HashMap<String, AttrValue> {
        let comps = parse_layout(input);
        assert_eq!(comps.len(), 1, "expected exactly one root component");
        comps[0].attributes.clone()
    }

    #[test]
    fn pseudo_border_width_emits_degrade_diagnostic() {
        // advice §85 静态前置：伪类块里写 border-width（写了被忽略）应经统一出口报一次，
        // 且只诊断不改语义——属性仍照原样进 hover_attributes。
        let subject = "pseudo:Button:hover.border-width";
        assert!(!crate::degrade::is_degrade_warned(DegradeDomain::AttrValue, subject));
        let comps = parse_layout(
            r#"Button { :hover { border-width: 4px background-color: #fff } }"#,
        );
        assert_eq!(comps.len(), 1);
        assert!(
            comps[0].hover_attributes.contains_key("border-width"),
            "诊断不得改变语义：border-width 仍进伪类属性表"
        );
        assert!(
            crate::degrade::is_degrade_warned(DegradeDomain::AttrValue, subject),
            "伪类 border-width 应命中统一降级诊断出口"
        );
        // 支持项不应误报。
        assert!(!crate::degrade::is_degrade_warned(
            DegradeDomain::AttrValue,
            "pseudo:Button:hover.background-color"
        ));
    }

    #[test]
    fn text_color_gradient_emits_degrade_diagnostic() {
        // advice §84：文字色渐变走单色光栅，按建议的降级分支报一次诊断，但不改解析结果。
        let subject = "text-color=gradient";
        assert!(!crate::degrade::is_degrade_warned(DegradeDomain::AttrValue, subject));
        let a = attrs_of(
            r#"Label { color: "linear-gradient(to right, #f00, #00f)" background-color: "linear-gradient(to right, #fff, #000)" }"#,
        );
        assert!(matches!(a.get("color"), Some(AttrValue::String(s)) if s.contains("linear-gradient")));
        assert!(
            crate::degrade::is_degrade_warned(DegradeDomain::AttrValue, subject),
            "文字色渐变应命中统一降级诊断"
        );
    }

    #[test]
    fn single_line_semicolon_separated() {
        let a = attrs_of(r#"Window { title: "T"; width: 800px; height: 600px; }"#);
        assert!(matches!(a.get("width"), Some(AttrValue::Number(800.0, Some(u))) if u == "px"));
        assert!(matches!(a.get("height"), Some(AttrValue::Number(600.0, Some(u))) if u == "px"));
    }

    #[test]
    fn multi_line_without_semicolon() {
        let a = attrs_of("Window {\n  width: 800px\n  height: 600px\n}");
        assert!(matches!(a.get("width"), Some(AttrValue::Number(800.0, _))));
    }

    #[test]
    fn bare_ident_value_then_semicolon() {
        let a = attrs_of(r#"VLayout { orientation: horizontal; spacing: 10px }"#);
        assert!(matches!(a.get("orientation"), Some(AttrValue::String(s)) if s == "horizontal"));
        assert!(matches!(a.get("spacing"), Some(AttrValue::Number(10.0, _))));
    }

    #[test]
    fn mixed_semicolon_optional() {
        let a = attrs_of("Button {\n  width: 100px;\n  height: 40px\n  enabled: true;\n}");
        assert!(matches!(a.get("height"), Some(AttrValue::Number(40.0, _))));
        assert!(matches!(a.get("enabled"), Some(AttrValue::Bool(true))));
    }

    ///  词法钉子：`tab-width: 70%` 里的 `%` 必须作为 Unit token 附着到数字，
    /// 产出 `AttrValue::Number(70.0, Some("%"))`——这是消费口 `resolve_length_px` 命中 `%` 分支的前提。
    /// 若 `%` 被当非法字符丢弃，会退化成 `Number(70.0, None)`（⇒ 被误读成 70px），本条钉死这一回归。
    #[test]
    fn percent_unit_attaches_to_number_for_tab_width() {
        let a = attrs_of(r#"Tab { tab-width: 70% }"#);
        assert!(
            matches!(a.get("tab-width"), Some(AttrValue::Number(v, Some(u)))
                if (*v - 70.0).abs() < 1e-3 && u == "%"),
            "`70%` 应产出 Number(70, Some(\"%\"))，实际={:?}",
            a.get("tab-width")
        );
        // 串式写法（带引号）落到 String，交给 resolve_length_px 的字符串分支
        let a = attrs_of(r#"Tab { tab-width: "70%" }"#);
        assert!(matches!(a.get("tab-width"), Some(AttrValue::String(s)) if s == "70%"));
    }

    ///  解析逻辑钉子：`resolve_length_px` 对六种长度写法的折算——`%` 按 percent_base、
    /// 裸数/px 原样、dp/pt 按 DPI、串式 `%`/`px`，非长度值返回 None（不得被误当 0）。
    #[test]
    fn resolve_length_px_covers_all_unit_forms() {
        let pct = |v: f32| AttrValue::Number(v, Some("%".to_string()));
        let px = |v: f32| AttrValue::Number(v, Some("px".to_string()));
        let dp = |v: f32| AttrValue::Number(v, Some("dp".to_string()));
        let pt = |v: f32| AttrValue::Number(v, Some("pt".to_string()));
        let bare = |v: f32| AttrValue::Number(v, None);

        // % 按参照轴换算：400 的 70% = 280
        assert!((pct(70.0).resolve_length_px(400.0).unwrap() - 280.0).abs() < 1e-3);
        // 裸数 / px：原样取，percent_base 不参与
        assert_eq!(bare(280.0).resolve_length_px(400.0), Some(280.0));
        assert_eq!(px(280.0).resolve_length_px(400.0), Some(280.0));
        // dp/pt：按框架 DPI 口径（96/160、96/72）
        assert!((dp(160.0).resolve_length_px(0.0).unwrap() - 96.0).abs() < 1e-3);
        assert!((pt(72.0).resolve_length_px(0.0).unwrap() - 96.0).abs() < 1e-3);
        // 串式："70%" 走百分比、"280px"/"280" 走数值
        assert!((AttrValue::String("70%".to_string()).resolve_length_px(400.0).unwrap() - 280.0).abs() < 1e-3);
        assert_eq!(AttrValue::String("280px".to_string()).resolve_length_px(400.0), Some(280.0));
        assert_eq!(AttrValue::String("280".to_string()).resolve_length_px(400.0), Some(280.0));
        // 非长度值 ⇒ None
        assert_eq!(AttrValue::MatchParent.resolve_length_px(400.0), None);
        assert_eq!(AttrValue::String("wrap_content".to_string()).resolve_length_px(400.0), None);
    }

    #[test]
    fn border_shorthand_then_semicolon() {
        let a = attrs_of(r#"Button { border: 1px solid #ff0000; radius: 4px }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Border(..))));
        assert!(matches!(a.get("radius"), Some(AttrValue::Number(4.0, _))));
    }

    /// `border` 早先被无条件按三段简写强读，`border: false` 这类开关写法会在 unwrap() 上 panic。
    /// 现只在词形确实凑足三段时才走简写，单值写法（布尔 / 字符串 / 仅颜色）归为普通值。
    #[test]
    fn border_bool_and_string_switches_are_single_values() {
        let a = attrs_of(r#"Table { border: false; row-line: true }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Bool(false))),
            "border: false 应为单值布尔，实际={:?}", a.get("border"));
        assert!(matches!(a.get("row-line"), Some(AttrValue::Bool(true))), "相邻属性不得被简写吞掉");

        let a = attrs_of(r#"Table { border: "none"; border-width: 2 }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::String(s)) if s == "none"),
            "border: \"none\" 应为单值字符串，实际={:?}", a.get("border"));
        assert!(matches!(a.get("border-width"), Some(AttrValue::Number(2.0, _))));
    }

    /// 只写颜色的 `border: #ff0000` 凑不满三段：旧实现会把下一个属性名当作第二段吞掉再 panic。
    #[test]
    fn border_color_only_does_not_swallow_next_attr() {
        let a = attrs_of(r#"Box { border: #ff0000; color: #00ff00 }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Color(c)) if c == "#ff0000"),
            "实际={:?}", a.get("border"));
        assert!(matches!(a.get("color"), Some(AttrValue::Color(c)) if c == "#00ff00"),
            "下一个属性不得被当作简写段消耗，实际={:?}", a.get("color"));
    }

    /// 不带单位的三段（`1 solid #ccc`）仍属简写，保持原有行为。
    #[test]
    fn border_shorthand_without_unit() {
        let a = attrs_of(r#"Button { border: 1 solid #cccccc; radius: 4px }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Border(..))));
        assert!(matches!(a.get("radius"), Some(AttrValue::Number(4.0, _))));
    }

    /// 单行配色串写在双引号内：`#` 颜色与逗号不得被拆开（否则 DSL 直写行颜色到不了组件）。
    #[test]
    fn row_color_spec_keeps_hash_and_comma_inside_quotes() {
        let a = attrs_of(r#"Table { row-bg-color: "1=#FFF7E6, u4=#F0F9EB"; row-text-color: "1=#B88230" }"#);
        assert!(matches!(a.get("row-bg-color"), Some(AttrValue::String(s)) if s == "1=#FFF7E6, u4=#F0F9EB"),
            "实际={:?}", a.get("row-bg-color"));
        assert!(matches!(a.get("row-text-color"), Some(AttrValue::String(s)) if s == "1=#B88230"));
    }

    #[test]
    fn nested_children_with_semicolon() {
        let comps = parse_layout(
            r#"Window { title: "T"; VLayout { width: match_parent; height: match_parent; } }"#,
        );
        assert_eq!(comps.len(), 1);
        assert_eq!(comps[0].children.len(), 1);
        let child = &comps[0].children[0];
        assert_eq!(child.tag, "VLayout");
        assert!(matches!(child.attributes.get("width"), Some(AttrValue::MatchParent)));
    }

    #[test]
    fn semicolon_directly_before_child() {
        let comps = parse_layout(r#"Window { title: "T"; Label { text: "hi" } }"#);
        assert_eq!(comps[0].children.len(), 1);
        assert_eq!(comps[0].children[0].tag, "Label");
    }

    #[test]
    fn backtick_template_captures_raw_with_markers() {
        // 反引号模板：内部静态文本与 {{field}} 一并保留为 Template，运行时替换
        let a = attrs_of(r#"Label { text: `当前：{{ctx_status}}（共 {{n}} 项）` }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::Template(s)) if s == "当前：{{ctx_status}}（共 {{n}} 项）"));
    }

    #[test]
    fn double_quote_stays_literal_no_marker_token() {
        // 双引号：字面量，{{}} 不拆分为插值 token
        let a = attrs_of(r#"Label { text: "count: {{n}}" }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::String(s)) if s == "count: {{n}}"));
    }

    /// §84：双引号串内支持 `\"` 转义——`\"` 不再提前终止字符串，反解为字面双引号。
    #[test]
    fn double_quote_string_supports_escaped_quote() {
        // DSL 源里写 \" ，解析结果应是字面 `"`。
        let a = attrs_of(r#"Label { text: "say \"hi\" now" }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::String(s)) if s == "say \"hi\" now"),
            "串内 \\\" 必须反解为字面双引号，实得 {:?}", a.get("text"));
    }

    /// 只反转义 `\"` / `\\`，`\n` 等保持原样（与 Code 组件口径一致）。
    #[test]
    fn double_quote_escape_keeps_other_backslash_sequences() {
        let a = attrs_of(r#"Label { text: "a\nb\\c\"d" }"#);
        // 期望：a\nb\c"d —— `\n` 原样两字符，`\\`→`\`，`\"`→`"`
        assert!(matches!(a.get("text"), Some(AttrValue::String(s)) if s == "a\\nb\\c\"d"),
            "只反转义 \\\" 与 \\\\，其余反斜杠序列原样，实得 {:?}", a.get("text"));
    }

    /// 双引号里的 `{{}}` 过去**全程静默**——既不成 `Interpolation` 也不成
    /// `Template`，绑定压根没登记，占位符原样画上屏。现改为「语义不动 + 去重告警」。
    #[test]
    fn quoted_interpolation_keeps_literal_but_warns_once() {
        // ① 字面量语义零回归：仍是 AttrValue::String，内容一字不改
        let a = attrs_of(r#"Label { text: "{{m58_summary}}" }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::String(s)) if s == "{{m58_summary}}"));

        // ② 告警已按「属性名 + 内容」入去重表
        let key = "text={{m58_summary}}";
        assert!(
            QUOTE_INTERP_WARNED.read().unwrap().contains(key),
            "双引号内含插值花括号应登记去重告警，实际表内 {} 条",
            QUOTE_INTERP_WARNED.read().unwrap().len()
        );
        // ③ 去重：同写法再解一次不新增条目（`insert` 返回 false 即命中已有键，表不 mutate）
        let _ = attrs_of(r#"Label { text: "{{m58_summary}}" }"#);
        assert!(
            !QUOTE_INTERP_WARNED.write().unwrap().insert(key.to_string()),
            "同一写法必须落在同一条键上（否则重解一次 .ui 就刷屏一次）"
        );
    }

    #[test]
    fn row_template_quoted_interp_is_not_warned() {
        let key = "text={{row_template_probe}}";
        let _ = parse_layout(r#"List { ListItemLayout { Label { text: "{{row_template_probe}}" } } }"#);
        assert!(
            !QUOTE_INTERP_WARNED.read().unwrap().contains(key),
            "行模板子树内双引号 {{}} 由组件按行展开，不应告警"
        );
        let _ = attrs_of(r#"Label { text: "{{row_template_probe}}" }"#);
        assert!(
            QUOTE_INTERP_WARNED.read().unwrap().contains(key),
            "普通组件内双引号 {{}} 仍应告警"
        );
    }

    /// 告警只钉「双引号」这一种误写，正确的两个通道（反引号模板 / 裸 `{{}}`）不得误报。
    #[test]
    fn proper_binding_forms_do_not_trigger_quoted_interp_warning() {
        let _ = attrs_of(r#"Label { text: "纯静态文字" }"#);
        let tpl = attrs_of(r#"Label { text: `共 {{m58_n}} 条` }"#);
        let bare = attrs_of(r#"Label { text: {{m58_raw}} }"#);
        assert!(matches!(tpl.get("text"), Some(AttrValue::Template(s)) if s == "共 {{m58_n}} 条"));
        assert!(matches!(bare.get("text"), Some(AttrValue::Interpolation(f)) if f == "m58_raw"));
        let set = QUOTE_INTERP_WARNED.read().unwrap();
        assert!(!set.iter().any(|k| k.contains("m58_n")), "反引号模板是正确写法，不得告警");
        assert!(!set.iter().any(|k| k.contains("m58_raw")), "裸 {{{{}}}} 是正确写法，不得告警");
    }

    #[test]
    fn single_value_stays_scalar_not_list() {
        // 单值必须保持旧的标量形态（向后兼容），不能包成 Values
        let a = attrs_of(r#"Box { width: 100px; margin: 8px }"#);
        assert!(matches!(a.get("width"), Some(AttrValue::Number(100.0, _))));
        assert!(matches!(a.get("margin"), Some(AttrValue::Number(8.0, _))));
    }

    #[test]
    fn multi_value_numbers_collected_as_values() {
        let a = attrs_of(r#"Box { margin: 10px 20px 30px 40px; width: 100px }"#);
        match a.get("margin") {
            Some(AttrValue::Values(vs)) => {
                assert_eq!(vs.len(), 4);
                assert!(matches!(vs[0], AttrValue::Number(10.0, _)));
                assert!(matches!(vs[3], AttrValue::Number(40.0, _)));
            }
            other => panic!("expected Values, got {:?}", other),
        }
        // 相邻的多值不能吞掉后面的独立属性 width
        assert!(matches!(a.get("width"), Some(AttrValue::Number(100.0, _))));
    }

    #[test]
    fn multi_value_two_terms() {
        let a = attrs_of("Box {\n  padding: 10px 20px\n  color: #ff0000\n}");
        match a.get("padding") {
            Some(AttrValue::Values(vs)) => assert_eq!(vs.len(), 2),
            other => panic!("expected Values, got {:?}", other),
        }
        assert!(matches!(a.get("color"), Some(AttrValue::Color(_))));
    }

    #[test]
    fn color_8_hex_alpha_single_token() {
        // #rrggbbaa 必须整体识别为单个颜色 token（曾被拆成 #rrggbb + 残串），
        // 否则主题/组件写 alpha 色会解析断裂
        let a = attrs_of(r#"Box { background-color: #112233aa; color: #ff0000 }"#);
        assert!(matches!(a.get("background-color"), Some(AttrValue::Color(c)) if c == "#112233aa"),
            "8 位 alpha 颜色应完整保留，实际={:?}", a.get("background-color"));
        assert!(matches!(a.get("color"), Some(AttrValue::Color(c)) if c == "#ff0000"));
    }

    #[test]
    fn multi_value_mixed_units_and_bare_ident() {
        // 两个值之间无分隔符时靠 is_next_token_attr_name_or_end 断开，
        // 裸标识符值后紧跟另一个属性名不会误合并
        let a = attrs_of(r#"Box { font: 12px bold; size: large }"#);
        match a.get("font") {
            Some(AttrValue::Values(vs)) => {
                assert_eq!(vs.len(), 2);
                assert!(matches!(vs[1], AttrValue::String(ref s) if s == "bold"));
            }
            other => panic!("expected Values, got {:?}", other),
        }
        assert!(matches!(a.get("size"), Some(AttrValue::String(s)) if s == "large"));
    }

    #[test]
    fn hover_and_clicked_pseudo_classes() {
        // 内联写法：Button { ... :hover {...} :clicked {...} }
        let comps = parse_layout(
            r#"Button { text: "Hi"; width: 100px; :hover { background-color: #ecf5ff } :clicked { background-color: #c0c4cc; color: #ffffff } }"#,
        );
        let b = &comps[0];
        assert!(matches!(b.attributes.get("width"), Some(AttrValue::Number(100.0, _))));
        // 颜色字面量解析为 AttrValue::Color
        assert!(matches!(b.hover_attributes.get("background-color"), Some(AttrValue::Color(c)) if c == "#ecf5ff"));
        assert!(matches!(b.clicked_attributes.get("background-color"), Some(AttrValue::Color(c)) if c == "#c0c4cc"));
        assert!(matches!(b.clicked_attributes.get("color"), Some(AttrValue::Color(c)) if c == "#ffffff"));
    }

    #[test]
    fn clicked_pseudo_named_color_is_string() {
        let comps = parse_layout(r#"Tree { :clicked { background-color: gray } }"#);
        assert!(matches!(comps[0].clicked_attributes.get("background-color"), Some(AttrValue::String(s)) if s == "gray"));
    }

    #[test]
    fn negative_number_value() {
        // PropertyAnimation 的 to/from 等需要负数（如绝对坐标完全移出视口左侧）
        let a = attrs_of(r#"PropertyAnimation { from: 1060; to: -680; duration: 10000 }"#);
        assert!(matches!(a.get("from"), Some(AttrValue::Number(v, _)) if (*v - 1060.0).abs() < 1e-3));
        assert!(matches!(a.get("to"), Some(AttrValue::Number(v, _)) if (*v + 680.0).abs() < 1e-3));
    }

    #[test]
    fn hyphenated_ident_not_split_by_negative_support() {
        // 含连字符的属性名应整体识别为 Ident，不被负数规则拆断
        let a = attrs_of(r#"Button { border-left-width: 1; font-size: 12px }"#);
        assert!(matches!(a.get("border-left-width"), Some(AttrValue::Number(1.0, _))));
        assert!(matches!(a.get("font-size"), Some(AttrValue::Number(12.0, _))));
    }

    #[test]
    fn unknown_pseudo_class_does_not_panic() {
        let comps = parse_layout(r#"Button { :bogus { color: #ffffff } text: "ok" }"#);
        assert_eq!(comps.len(), 1, "未知伪类应跳过整块而不丢弃宿主组件");
        assert!(
            comps[0].hover_attributes.is_empty()
                && comps[0].clicked_attributes.is_empty()
                && comps[0].pressed_attributes.is_empty()
                && comps[0].active_attributes.is_empty(),
            "未知伪类不得写入任何伪类桶"
        );
        assert!(
            matches!(comps[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "ok"),
            "块内属性消费后应继续正常解析宿主后续属性"
        );
    }

    #[test]
    fn url_as_attr_name_does_not_panic() {
        // 回归（#8）：`url` 作为**属性名**（Html 组件 `url: "https://..."`）曾被无条件当作 url() 函数、
        // 进 parse_url_content 遇 `:` panic "Expected '(' after url" 打死 UI 线程。现按先行 lookahead
        // 判定：后随非空白非 `(` 则降级为普通 Ident，必须能正常解析为字符串值。
        let a = attrs_of(r#"Html { id: "web"; url: "https://www.baidu.com"; width: 400px; height: 300px }"#);
        assert!(matches!(a.get("url"), Some(AttrValue::String(s)) if s == "https://www.baidu.com"),
            "url 作属性名应解析为字符串值，实际={:?}", a.get("url"));
    }

    #[test]
    fn url_fn_value_still_parses() {
        // `url` 作函数值（如 `background: url("res/a.png")`）仍须正确产出 AttrValue::Url，
        // 不被属性名降级误伤。
        let a = attrs_of(r#"Box { background: url("res/a.png") }"#);
        assert!(matches!(a.get("background"), Some(AttrValue::Url(u)) if u == "res/a.png"),
            "url() 函数值应解析为 AttrValue::Url，实际={:?}", a.get("background"));
    }

    #[test]
    #[test]
    fn malformed_url_fn_does_not_panic() {
        let comps = parse_layout(r#"Box { background: url("res/a.png" width: 10px }"#);
        assert_eq!(comps.len(), 1, "url() 未闭合时不得 panic 或丢弃宿主组件");
        assert!(
            matches!(comps[0].attributes.get("width"), Some(AttrValue::Number(10.0, Some(u))) if u == "px"),
            "畸形 url() 之后的属性仍应正常解析，实际={:?}",
            comps[0].attributes
        );
    }

    #[test]
    fn attr_name_may_also_be_url_fn_value() {
        // 同一行内属性名 `url` 后跟 `url(...)` 函数值：两个 url 角色不同，都不得 panic。
        let a = attrs_of(r#"Html { url: url("https://x.com/a") }"#);
        assert!(matches!(a.get("url"), Some(AttrValue::Url(u)) if u == "https://x.com/a"),
            "属性名 url + url() 函数值应各自正确解析，实际={:?}", a.get("url"));
    }

    /// 全量资源门禁：随仓发布的每个 `.ui`（example + designer）都必须能被运行期词法分析器吃掉。
    /// `ast::tests` 的 diff-free 门禁只管「读得进、写得回」（设计器那一半），本门禁补的是
    /// 「造得出控件」（运行期构建那一半）——两者词法规则不同，`border: false` 被三段简写强读
    /// 至 panic 那一类只走本条路径才会暴露（参见 `border_bool_and_string_switches_are_single_values`）。
    #[test]
    fn every_shipped_ui_asset_parses() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(rd) = std::fs::read_dir(dir) else { return };
            let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            entries.sort();
            for p in entries {
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("ui") {
                    out.push(p);
                }
            }
        }

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        let mut files = Vec::new();
        walk(&root.join("huiyu-gui-example").join("assets").join("ui"), &mut files);
        walk(&root.join("huiyu-gui-designer").join("assets").join("ui"), &mut files);
        assert!(files.len() > 40, "扫到资源过少（仅 {}），疑似目录错位", files.len());

        let mut bad: Vec<String> = Vec::new();
        for f in &files {
            let src = std::fs::read_to_string(f).unwrap();
            // panic 即词法/语法不吃这种写法，catch_unwind 汇总后一次报全
            let r = std::panic::catch_unwind(|| parse_layout(&src));
            match r {
                Ok(comps) if comps.is_empty() => bad.push(format!("{:?} 解析为空", f.file_name().unwrap())),
                Ok(_) => {}
                Err(_) => bad.push(format!("{:?} 解析 panic", f.file_name().unwrap())),
            }
        }
        assert!(bad.is_empty(), "{} 个文件中有 {} 个无法构建：\n{}", files.len(), bad.len(), bad.join("\n"));
    }

    // ====================  表达式词法门禁（判据 1） ====================

    /// 判据 1：表达式写法经 `parse_layout` 产出 `AttrValue::Expression` 且**不 panic**。
    /// 改造前这些写法会一路走到 `tokenize` 的「未识别字符」panic 臂（曾在 GUI 里打死 UI 线程）。
    #[test]
    fn expression_forms_parse_to_expression() {
        let cases: &[(&str, &str, &str)] = &[
            (r#"Label { text: {{a + b}} }"#, "text", "a + b"),
            (r#"Label { text: {{min(a, b)}} }"#, "text", "min(a, b)"),
            (r#"Label { text: {{c ? "x" : "y"}} }"#, "text", "c ? \"x\" : \"y\""),
            (r#"Label { width: {{w * 0.6}} }"#, "width", "w * 0.6"),
            (r#"Label { visible: {{count > 0}} }"#, "visible", "count > 0"),
            // 背景色三元（触发来例）：色值里含 `"#`，故本行需用 `r##"…"##` 包裹
            (r##"Label { background-color: {{ok ? "#2ecc71" : "#e74c3c"}} }"##, "background-color", "ok ? \"#2ecc71\" : \"#e74c3c\""),
            // 前后空白不影响分流
            (r#"Label { text: {{ w + 1 }} }"#, "text", "w + 1"),
            // 带单位后缀：`px` 在此丢弃（否则残留 Unit token 会打死下一轮 `parse_attribute`），
            // 表达式本身仍完整产出——对应判据 2 的「带单位结果」口径。
            (r#"Label { width: {{w + 20}}px }"#, "width", "w + 20"),
        ];
        for (src, key, want) in cases {
            let a = attrs_of(src);
            assert!(
                matches!(a.get(*key), Some(AttrValue::Expression(s)) if s == *want),
                "{src} 应产出 Expression({want:?})，实际={:?}",
                a.get(*key)
            );
        }
    }

    /// 零回归钉子（A3）：纯字段名继续走 `Interpolation`，语义与历史完全一致。
    /// （存量 `.ui` 里的全部 `{{}}` 都是纯字段名，这一条决定既有页面行为不变）
    #[test]
    fn pure_field_still_yields_interpolation() {
        let a = attrs_of(r#"Label { text: {{username}} }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::Interpolation(s)) if s == "username"));
        // 带空白的同一字段名也归纯字段
        let a = attrs_of(r#"Label { text: {{ username }} }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::Interpolation(s)) if s == "username"));
        // 下划线/数字字段名同理
        let a = attrs_of(r#"Label { text: {{c_accent2}} }"#);
        assert!(matches!(a.get("text"), Some(AttrValue::Interpolation(s)) if s == "c_accent2"));
        // 含 `-` 不再算纯字段名：旧实现把 `w-20` 当整体 Ident ⇒ `get_field` 必取不到 ⇒ 静默空值，
        // 现按减法解释并走表达式通道（失败时还有诊断可看，不再是默默为空）
        let a = attrs_of(r#"Label { width: {{w-20}} }"#);
        assert!(matches!(a.get("width"), Some(AttrValue::Expression(s)) if s == "w-20"));
    }

    /// 判据 1（后半）：残留不支持写法走容错分支，出的是**属性值**而非 panic。
    #[test]
    fn malformed_and_unsupported_forms_do_not_panic() {
        // `{{"}"}}`：内含 `}` ⇒ 主正则不匹配，且 logos 在此不做「回退到最近接受态」，
        // 而是把 `{{"` 整段报 Err 丢弃 ⇒ 值位直接落到 `RBrace`，由 `parse_attr_value` 的容错臂接住；
        // `{{字段}}`：中文在表达式内 ⇒ 运行期由 `interp` 出诊断；
        // `{{a +}}`：语法错 ⇒ 运行期诊断（词法侧能整体吞下）。
        for src in [
            r#"Label { text: {{"}"}} }"#,
            r#"Label { text: {{字段}} }"#,
            r#"Label { text: {{a +}} }"#,
            r#"Label { text: {{a b}} }"#,
            r#"Label { gravity: left|bottom }"#,
            r#"Label { text: {{unknown_fn(a)}} }"#,
        ] {
            let r = std::panic::catch_unwind(|| parse_layout(src));
            assert!(r.is_ok(), "畸形/不支持写法不得 panic: {src}");
        }
    }

    /// 表达式不得干扰多值与简写语义：`values: 1,2,3` 仍走 `Values`，`border` 上的 `{{}}` 归单值。
    #[test]
    fn expression_does_not_disturb_values_and_border() {
        let a = attrs_of(r#"Chart { values: 1,2,3 }"#);
        assert!(matches!(a.get("values"), Some(AttrValue::Values(v)) if v.len() == 3));
        // `border` 的三段简写判定只看「数值/颜色/字符串/标识符」，`InterpRaw` 直接断路 ⇒ 归单值分支；
        // 纯字段名依旧走 `Interpolation`（零回归），含运算符才走 `Expression`。
        let a = attrs_of(r#"Button { border: {{ok}}; radius: 4px }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Interpolation(s)) if s == "ok"),
            "border 的纯字段绑定不得被三段简写吞掉，实际={:?}", a.get("border"));
        assert!(matches!(a.get("radius"), Some(AttrValue::Number(4.0, _))), "相邻属性需完好");
        let a = attrs_of(r#"Button { border: {{w > 0}}; radius: 4px }"#);
        assert!(matches!(a.get("border"), Some(AttrValue::Expression(s)) if s == "w > 0"),
            "border 的表达式不得被三段简写吞掉，实际={:?}", a.get("border"));
        assert!(matches!(a.get("radius"), Some(AttrValue::Number(4.0, _))), "相邻属性需完好");
    }

    /// 合法 3 / 6 / 8 位 hex 必须继续由 Color3/6/8 精确吃掉，且不触发 bad-color 诊断。
    #[test]
    fn valid_hex_colors_emit_no_bad_color_diagnostic() {
        let cases = [
            ("#fff", "#ffffff"),
            ("#AbC", "#AAbbCC"),
            ("#123456", "#123456"),
            ("#12345678", "#12345678"),
        ];
        for (raw, want) in cases {
            let a = attrs_of(&format!("Label {{ background-color: {raw} }}"));
            assert!(
                matches!(a.get("background-color"), Some(AttrValue::Color(c)) if c == want),
                "{raw} 应解析为 Color({want:?})，实际={:?}",
                a.get("background-color")
            );
            assert!(
                !crate::degrade::is_degrade_warned(DegradeDomain::Lex, &format!("bad-color={raw}")),
                "合法颜色 {raw} 不得触发 bad-color 诊断"
            );
        }
        // `# ` 注释与含 hex 字符的注释仍按注释跳过，不产生颜色或诊断
        let a = attrs_of("Label {\n  # 注释内容 abc123\n  background-color: #fff\n}");
        assert!(matches!(a.get("background-color"), Some(AttrValue::Color(c)) if c == "#ffffff"));
    }

    /// 非法位数 hex（1/2/4/5/7/9 位）不再静默拆成「颜色 + 数字」，而是整段吞掉并给定向诊断。
    #[test]
    fn bad_hex_digit_counts_emit_targeted_diagnostic() {
        for raw in ["#1", "#12", "#1234", "#12345", "#1234567", "#123456789"] {
            let src = format!("Label {{ background-color: {raw} }}");
            let r = std::panic::catch_unwind(|| parse_layout(&src));
            assert!(r.is_ok(), "非法位数颜色不得 panic: {src}");
            assert!(
                crate::degrade::is_degrade_warned(DegradeDomain::Lex, &format!("bad-color={raw}")),
                "{raw} 应命中统一降级诊断 bad-color={raw}"
            );
        }
    }

    /// 非法 hex 后紧跟的合法属性与后续组件必须照常解析（不吞掉后续结构）。
    #[test]
    fn bad_hex_does_not_swallow_following_attributes() {
        let comps = parse_layout("Label { background-color: #12345; width: 80px }\nButton { text: \"ok\" }");
        assert_eq!(comps.len(), 2, "后续组件不得被非法颜色吞掉");
        assert_eq!(comps[1].tag, "Button");
        assert!(matches!(comps[0].attributes.get("width"), Some(AttrValue::Number(80.0, _))),
            "相邻合法属性 width 应完好，实际={:?}", comps[0].attributes.get("width"));
        assert!(crate::degrade::is_degrade_warned(DegradeDomain::Lex, "bad-color=#12345"));
    }
}

