//! UI 文件词法分析器和语法解析器模块
//!
//! 实现 UI 布局文件的解析功能，将文本格式的 UI 描述转换为组件树结构。
//! 支持组件定义、属性设置、嵌套结构和伪类选择器等语法。
//! 使用 logos 进行高性能词法分析。
//!
//! 属性分隔语法：多条属性之间用 `;` 或空白（含换行）分隔。
//! - 单行书写多个属性时用 `;` 分隔：`Button { width: 100px; height: 40px; enabled: true }`
//! - 多行逐行书写时 `;` 可写可不写（省略时靠换行分隔）

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use logos::Lexer;
use logos::Logos;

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
    /// 供 M22 自定义组件模板展开使用：模板定义体被克隆内联到每个使用处时，必须换用全新 id，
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
    Template(String),              // 反引号 `...` 模板：内含 {{field}} 的文本模板，运行时就位替换（`""` 双引号则不替换，保持字面）
    Bool(bool),                    // 布尔值
    Values(Vec<AttrValue>),        // 一个属性的多个值（CSS 简写风格，如 margin: 10px 20px）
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
enum RawToken {
    #[token("{{")]
    InterpolationStart,
    #[token("}}")]
    InterpolationEnd,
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
    #[regex(r#""[^"]*""#)]
    DoubleString,
    #[regex(r#"'[^']*'"#)]
    SingleString,
    // 反引号模板：整体贪婪匹配 `...`，其间可含空格、中文、{{field}} 等，
    // 由 logos 一次性吞掉，内部的花括号不会被拆成独立 token。
    #[regex(r"`[^`]*`")]
    BacktickString,
    #[regex(r"[a-zA-Z_$@][a-zA-Z0-9_$@\-]*")]
    Ident,
    #[token("%")]
    #[regex(r"px|hx|dp|pt|xh")]
    Unit,
}

fn parse_number(lex: &mut Lexer<RawToken>) -> Option<f32> {
    let slice = lex.slice();
    slice.parse().ok()
}

/// 将 logos 的 RawToken 转换为高级 Token
fn convert_token(raw: RawToken, lex: &Lexer<RawToken>) -> Option<Token> {
    match raw {
        RawToken::Colon => Some(Token::Colon),
        RawToken::LBrace => Some(Token::LBrace),
        RawToken::RBrace => Some(Token::RBrace),
        RawToken::InterpolationStart => Some(Token::InterpolationStart),
        RawToken::InterpolationEnd => Some(Token::InterpolationEnd),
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
        RawToken::DoubleString => {
            let s = lex.slice();
            let content = s[1..s.len()-1].to_string();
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
        match result {
            Ok(raw) => {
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
                    if is_url_fn {
                        // 特殊处理 url(...) 语法
                        let remainder = lex.remainder();
                        let url_content = parse_url_content(remainder);
                        tokens.push(Token::Url(url_content.content));
                        // 将 lexer 前进到 url(...) 之后的位置
                        lex.bump(url_content.consumed_bytes);
                    } else {
                        tokens.push(Token::Ident("url".to_string()));
                    }
                } else if let Some(token) = convert_token(raw, &lex) {
                    tokens.push(token);
                }
            }
            Err(_) => {
                // logos 遇到无法识别的字符时会跳过，继续解析
                // 但我们保持与原有一致的行为：遇到非法字符 panic
                let failed_slice = lex.slice();
                panic!("Unexpected character in UI file: {:?}", failed_slice);
            }
        }
    }

    tokens
}

/// url(...) 内容解析结果
struct UrlParseResult {
    content: String,
    consumed_bytes: usize,
}

/// 解析 url(...) 的内容，返回内容和消耗的字节数
fn parse_url_content(remainder: &str) -> UrlParseResult {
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
        _ => panic!("Expected '(' after url"),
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
    if let Some(&ch) = chars.peek() {
        if ch == '"' || ch == '\'' {
            has_quotes = true;
            quote_char = ch;
            consumed += ch.len_utf8();
            chars.next();
        }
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
        _ => panic!("Expected ')' to close url()"),
    }

    UrlParseResult {
        content,
        consumed_bytes: consumed,
    }
}

// ======================== 3. 语法分析 (Parser) ========================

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

    fn expect(&mut self, expected: Token) {
        let got = self.consume();
        if got != expected {
            panic!("Expected {:?}, got {:?}", expected, got);
        }
    }

    fn expect_ident(&mut self) -> String {
        match self.consume() {
            Token::Ident(s) => s,
            other => panic!("Expected identifier, got {:?}", other),
        }
    }

    /// 解析一个伪类块 `:hover { ... }` / `:clicked { ... }` / `:pressed { ... }`，
    /// 将属性写入 [Component] 对应的 map。调用方已消费 `:` 与伪类名 `pseudo`；
    /// 此处消费紧随其后的 `{ key: value ... }`。未知伪类直接 panic（与原兜底行为一致）。
    fn parse_pseudo_block(&mut self, component: &mut Component, pseudo: &str) {
        // 目标伪类桶：:hover / :clicked / :pressed / :active 四选一；未知伪类直接 panic。
        let bucket = match pseudo {
            "hover" => 0u8,
            "clicked" => 1u8,
            "pressed" => 2u8,
            "active" => 3u8,
            other => panic!("Unknown pseudo-class: :{}", other),
        };
        self.expect(Token::LBrace);
        while let Some(tok) = self.peek() {
            if *tok == Token::RBrace {
                break;
            }
            let (key, value) = self.parse_attribute();
            let map = match bucket {
                1 => &mut component.clicked_attributes,
                2 => &mut component.pressed_attributes,
                3 => &mut component.active_attributes,
                _ => &mut component.hover_attributes,
            };
            map.insert(key, value);
        }
        self.expect(Token::RBrace);
    }

    /// 解析整个程序：一个或多个顶层组件
    pub fn parse_program(&mut self) -> Vec<Component> {
        let mut components = Vec::new();
        while self.pos < self.tokens.len() {
            components.push(self.parse_component());
        }
        components
    }

    /// 解析单个组件，例如 `VLayout { ... }` 或 `Label { text: "Hi" }`
    fn parse_component(&mut self) -> Component {
        let tag = self.expect_ident();
        let mut component = Component::new(tag);
        
        if let Some(Token::Colon) = self.peek() {
            self.consume();
            let pseudo = self.expect_ident();
            self.parse_pseudo_block(&mut component, &pseudo);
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
                    self.parse_pseudo_block(&mut component, &pseudo);
                    continue;
                }
                
                if let Token::Ident(_) = tok {
                    let next_pos = self.pos + 1;
                    
                    if next_pos < self.tokens.len() && self.tokens[next_pos] == Token::LBrace {
                        component.children.push(self.parse_component());
                        continue;
                    }
                }
                let (key, value) = self.parse_attribute();
                component.attributes.insert(key, value);
            }
            self.expect(Token::RBrace);
        }
        
        component
    }

    /// 解析一个属性: `key : value`
    fn parse_attribute(&mut self) -> (String, AttrValue) {
        let key = self.expect_ident();
        self.expect(Token::Colon);
        
        let value = if key == "weight" {
            if let Token::Number(n) = self.peek().unwrap() {
                let n = *n as i32;
                self.consume();
                AttrValue::Weight(n)
            } else {
                self.parse_attr_value()
            }
        } else if (key == "border" || key == "focus_border") && self.is_border_shorthand() {
            // CSS 三段简写（厚度 线型 颜色，如 `1px solid #ccc`）才走本分支。
            // 其余写法（`border: false`、`border: "none"`、`border: #ccc`、`border: {{expr}}`）
            // 是「开关 / 单值」语义，交给下面的一般分支：旧代码对 border 无条件按三段强读，
            // 凑不满三段会在 unwrap() 上 panic，还会把下一个属性名当作三段之一吞掉。
            let val1 = self.parse_single_attr_value_border().unwrap();
            let val2 = self.parse_single_attr_value_border().unwrap();
            let val3 = self.parse_single_attr_value_border().unwrap();
            AttrValue::Border(Box::new(val1), Box::new(val2), Box::new(val3))
        } else {
            // 一般属性：支持"一个属性多个值"（CSS 简写风格，如 margin: 10px 20px 30px 40px）。
            // 单值时保持原样返回（向后兼容），多值时返回 AttrValue::Values。
            self.parse_attr_values()
        };
        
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

    /// 判断 border / focus_border 的后续 token 是否构成 CSS 三段简写（厚度 线型 颜色）。
    /// 逐段消耗「数值（可带单位）/ 颜色 / 字符串 / 标识符」；遇到属性名（`Ident` 紧跟 `:`）、
    /// 子组件标签（`Ident` 紧跟 `{`）、右花括号或不属于简写词形的 token 即停。
    /// 只有能连足三段时才按简写读，否则归为「开关 / 单值」写法。
    fn is_border_shorthand(&self) -> bool {
        let mut parts = 0usize;
        let mut k = self.pos;
        while k < self.tokens.len() {
            if matches!(self.tokens[k], Token::RBrace) {
                break;
            }
            // 属性名或子组件标签：简写到此为止（剩余段数不足）
            if let Token::Ident(_) = &self.tokens[k] {
                if matches!(self.tokens.get(k + 1), Some(Token::Colon) | Some(Token::LBrace)) {
                    break;
                }
            }
            match &self.tokens[k] {
                Token::Number(_) => {
                    parts += 1;
                    k += 1;
                    // 单位跟在其后，与数值同属一段
                    if matches!(self.tokens.get(k), Some(Token::Unit(_))) {
                        k += 1;
                    }
                }
                Token::Color(_) | Token::StringLit(_) | Token::Ident(_) => {
                    parts += 1;
                    k += 1;
                }
                _ => break,
            }
            if parts >= 3 {
                return true;
            }
        }
        false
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
        if pos2 < self.tokens.len() {
            if matches!(&self.tokens[pos1], Token::Ident(_)) && matches!(self.tokens[pos2], Token::Colon) {
                return true;
            }
        }
        // 检查是否是 Ident 后面跟着 LBrace（组件标签）
        if pos2 < self.tokens.len() {
            if matches!(&self.tokens[pos1], Token::Ident(_)) && matches!(self.tokens[pos2], Token::LBrace) {
                return true;
            }
        }
        false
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
            Some(Token::InterpolationStart) => {
                self.consume(); // 吃掉 '{{'
                let ident = self.expect_ident();
                self.expect(Token::InterpolationEnd);
                Some(AttrValue::Interpolation(ident))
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
            Token::InterpolationStart => {
                self.consume(); // 吃掉 '{{'
                let ident = self.expect_ident();
                self.expect(Token::InterpolationEnd);
                AttrValue::Interpolation(ident)
            }
            _ => panic!("Unexpected attribute value token: {:?}", self.peek()),
        }
    }
}

// ======================== 4. 一个辅助函数：从字符串解析出 Tree ========================

pub fn parse_layout(input: &str) -> Vec<Component> {
    let tokens = tokenize(input);
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attrs_of(input: &str) -> HashMap<String, AttrValue> {
        let comps = parse_layout(input);
        assert_eq!(comps.len(), 1, "expected exactly one root component");
        comps[0].attributes.clone()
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
    fn unknown_pseudo_class_panics() {
        let r = std::panic::catch_unwind(|| parse_layout(r#"Button { :bogus { color: #ffffff } }"#));
        assert!(r.is_err(), "未知伪类应 panic");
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
}
