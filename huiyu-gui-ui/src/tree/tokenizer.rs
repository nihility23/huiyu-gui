//! UI 文件词法分析器和语法解析器模块
//! 
//! 实现 UI 布局文件的解析功能，将文本格式的 UI 描述转换为组件树结构。
//! 支持组件定义、属性设置、嵌套结构和伪类选择器等语法。

use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;
use std::sync::atomic::{AtomicU64, Ordering};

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
    pub children: Vec<Component>,
}

impl Component {
    pub fn new(tag: String) -> Self {
        Self {
            id: generate_component_id(),
            tag,
            attributes: HashMap::new(),
            hover_attributes: HashMap::new(),
            children: Vec::new(),
        }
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
    Interpolation(String),         // 如 {{username}}
    Bool(bool),                    // 布尔值
}

// ======================== 2. 词法分析 (Tokenizer) ========================

#[derive(Debug, PartialEq, Clone)]
enum Token {
    Ident(String),          // 标识符：组件名、属性名、变量名
    Colon,                  // :
    LBrace,                 // {
    RBrace,                 // }
    Number(f32),            // 数字（支持浮点数）
    Unit(String),           // 单位，如 "px"
    Color(String),          // 颜色值，如 #ff00ff
    MatchParent,            // match_parent
    WrapContent,            // wrap_content
    StringLit(String),      // "字符串"
    InterpolationStart,     // {{
    InterpolationEnd,       // }}
    Url(String),            // url(...) 里的内容
    Bool(bool),             // 布尔值
}

struct Tokenizer<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().peekable(),
        }
    }

    fn next_token(&mut self) -> Option<Token> {
        while let Some(&c) = self.chars.peek() {
            match c {
                ' ' | '\n' | '\t' | '\r' | ',' | ';' => {
                    self.chars.next();
                    continue;
                }
                ':' => {
                    self.chars.next();
                    return Some(Token::Colon);
                }
                '{' => {
                    self.chars.next();
                    if let Some(&'{') = self.chars.peek() {
                        self.chars.next();
                        return Some(Token::InterpolationStart);
                    }
                    return Some(Token::LBrace);
                }
                '}' => {
                    self.chars.next();
                    if let Some(&'}') = self.chars.peek() {
                        self.chars.next();
                        return Some(Token::InterpolationEnd);
                    }
                    return Some(Token::RBrace);
                }
                '"' | '\'' => {
                    let quote_char = c;
                    self.chars.next();
                    let mut s = String::new();
                    while let Some(&ch) = self.chars.peek() {
                        if ch == quote_char {
                            break;
                        }
                        s.push(ch);
                        self.chars.next();
                    }
                    self.chars.next(); // 吃掉结尾的引号
                    return Some(Token::StringLit(s));
                }
                '#' => {
                    self.chars.next();
                    // 尝试解析颜色值：# 后跟3位或6位十六进制数字
                    let mut color = String::from("#");
                    for _ in 0..6 {
                        if let Some(&c) = self.chars.peek() {
                            if c.is_ascii_hexdigit() {
                                color.push(c);
                                self.chars.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if color.len() == 7 {
                        return Some(Token::Color(color));
                    } else if color.len() == 4 {
                        let mut expanded = String::from("#");
                        for c in color.chars().skip(1) {
                            expanded.push(c);
                            expanded.push(c);
                        }
                        return Some(Token::Color(expanded));
                    } else {
                        // 不是有效的颜色值，视为注释：跳过到行尾
                        while let Some(&c) = self.chars.peek() {
                            if c == '\n' {
                                break;
                            }
                            self.chars.next();
                        }
                        continue;
                    }
                }
                '0'..='9' => {
                    let mut num_str = String::new();
                    while let Some(&d) = self.chars.peek() {
                        if d.is_ascii_digit() {
                            num_str.push(d);
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Some(&'.') = self.chars.peek() {
                        num_str.push('.');
                        self.chars.next();
                        while let Some(&d) = self.chars.peek() {
                            if d.is_ascii_digit() {
                                num_str.push(d);
                                self.chars.next();
                            } else {
                                break;
                            }
                        }
                    }
                    let num: f32 = num_str.parse().unwrap_or(0.0);
                    return Some(Token::Number(num));
                }
                '/' => {
                    self.chars.next();
                    if let Some(&'/') = self.chars.peek() {
                        // // 注释：跳过到行尾
                        self.chars.next();
                        while let Some(&c) = self.chars.peek() {
                            if c == '\n' {
                                break;
                            }
                            self.chars.next();
                        }
                        continue;
                    } else {
                        panic!("Unexpected character: /");
                    }
                }
                _ if c.is_ascii_alphabetic() || c == '@' || c == '$' => {
                    let mut ident = String::new();
                    ident.push(c);
                    self.chars.next();
                    while let Some(&ch) = self.chars.peek() {
                        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '@' || ch == '-' || ch == '$' {
                            ident.push(ch);
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    if ident == "match_parent" {
                        return Some(Token::MatchParent);
                    }
                    if ident == "wrap_content" {
                        return Some(Token::WrapContent);
                    }
                    if ident == "px" || ident == "hx" || ident == "dp" || ident == "pt" || ident == "xh" {
                        return Some(Token::Unit(ident));
                    }
                    if ident == "url" {
                        // 吃掉后面可能的空格，然后检查是否是 '('
                        while let Some(&ch) = self.chars.peek() {
                            if ch == ' ' || ch == '\n' || ch == '\t' || ch == '\r' {
                                self.chars.next();
                            } else {
                                break;
                            }
                        }
                        if let Some(&'(') = self.chars.peek() {
                            self.chars.next();
                            // 现在读取直到遇到 ')'，并且处理可能的引号！
                            let mut content = String::new();
                            // 首先跳过 url( 后的可能的空格
                            while let Some(&ch) = self.chars.peek() {
                                if ch == ' ' || ch == '\n' || ch == '\t' || ch == '\r' {
                                    self.chars.next();
                                } else {
                                    break;
                                }
                            }
                            
                            // 检查是否有引号开头
                            let mut has_quotes = false;
                            let mut quote_char = '"';
                            if let Some(&ch) = self.chars.peek() {
                                if ch == '"' || ch == '\'' {
                                    has_quotes = true;
                                    quote_char = ch;
                                    self.chars.next(); // 跳过开始引号
                                }
                            }
                            
                            // 读取内容直到对应的结束字符
                            while let Some(&ch) = self.chars.peek() {
                                if has_quotes && ch == quote_char {
                                    // 找到结束引号
                                    self.chars.next();
                                    // 跳过后面的可能空格直到 )
                                    while let Some(&ch2) = self.chars.peek() {
                                        if ch2 == ' ' || ch2 == '\n' || ch2 == '\t' || ch2 == '\r' {
                                            self.chars.next();
                                        } else {
                                            break;
                                        }
                                    }
                                    break;
                                } else if !has_quotes && ch == ')' {
                                    // 没有引号，直接到 )
                                    break;
                                } else {
                                    content.push(ch);
                                    self.chars.next();
                                }
                            }
                            
                            // 现在应该到 ) 了
                            if let Some(&')') = self.chars.peek() {
                                self.chars.next();
                            } else {
                                panic!("Expected ')' to close url()");
                            }
                            
                            return Some(Token::Url(content));
                        }
                    }
                    return Some(Token::Ident(ident));
                }
                _ => panic!("Unexpected character: {}", c),
            }
        }
        None
    }

    fn collect(mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(tok) = self.next_token() {
            tokens.push(tok);
        }
        tokens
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

    fn unconsume(&mut self) {
        if self.pos > 0 {
            self.pos -= 1;
        }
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
            if pseudo == "hover" {
                self.expect(Token::LBrace);
                while let Some(tok) = self.peek() {
                    if *tok == Token::RBrace {
                        break;
                    }
                    let (key, value) = self.parse_attribute();
                    component.hover_attributes.insert(key, value);
                }
                self.expect(Token::RBrace);
            } else {
                panic!("Unknown pseudo-class: :{}", pseudo);
            }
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
                    if pseudo == "hover" {
                        self.expect(Token::LBrace);
                        while let Some(tok) = self.peek() {
                            if *tok == Token::RBrace {
                                break;
                            }
                            let (key, value) = self.parse_attribute();
                            component.hover_attributes.insert(key, value);
                        }
                        self.expect(Token::RBrace);
                        continue;
                    } else {
                        panic!("Unknown pseudo-class: :{}", pseudo);
                    }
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
        } else if key == "border" || key == "focus_border" {
            // 专门处理 border 和 focus_border 属性，三个值
            let val1 = self.parse_single_attr_value_border().unwrap();
            let val2 = self.parse_single_attr_value_border().unwrap();
            let val3 = self.parse_single_attr_value_border().unwrap();
            AttrValue::Border(Box::new(val1), Box::new(val2), Box::new(val3))
        } else {
            // 先尝试解析布尔值 (true/false)
            if let Some(Token::Ident(s)) = self.peek() {
                if s == "true" {
                    self.consume();
                    return (key, AttrValue::Bool(true));
                }
                if s == "false" {
                    self.consume();
                    return (key, AttrValue::Bool(false));
                }
            }
            self.parse_attr_value()
        };
        
        (key, value)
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
            Some(Token::InterpolationStart) => {
                self.consume(); // 吃掉 '{{'
                let ident = self.expect_ident();
                self.expect(Token::InterpolationEnd);
                Some(AttrValue::Interpolation(ident))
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
    let tokenizer = Tokenizer::new(input);
    let tokens = tokenizer.collect();
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
