//! Code 代码编辑器组件（Phase 2：只读语法高亮 + 行号槽 + 等宽字体 + 纵向滚动）。
//!
//! 定位：为 Huiyu Studio 提供带颜色标注的源码浏览/编辑区。本阶段先做**只读渲染**
//! （高亮 + 行号 + 自绘滚动条），编辑光标/选区/键盘在 Phase 3 复用 TextArea 的成熟
//! 按键链再叠加。语法着色用内置轻量分词器，按 `language` 选择关键字表：
//! `rust` / `ui`（Huiyu .ui DSL）/ `toml` / `plain`。
//!
//! 渲染坐标一律逻辑像素，缩放由底层 Render 依 scale_factor 处理；绘制前 push_clip
//! 到组件矩形，杜绝长行/多行溢出。

use std::cell::RefCell;
use std::collections::HashMap;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

use crate::component::widget::widget_trait::Widget;

/// 支持的语言（决定关键字表与注释/属性规则）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodeLang {
    Rust,
    Ui,
    Toml,
    Plain,
}

impl CodeLang {
    pub fn from_str(s: &str) -> CodeLang {
        match s.trim().to_ascii_lowercase().as_str() {
            "rust" | "rs" => CodeLang::Rust,
            "ui" | "huiyu" | "dsl" => CodeLang::Ui,
            "toml" | "cargo" => CodeLang::Toml,
            _ => CodeLang::Plain,
        }
    }

    /// 按文件路径/URL 的**扩展名**推断语言：应用侧只需把打开文件的路径交给 `Code`，
    /// 无需自行维护「扩展名→语言键」映射（该决策归框架，与 [`from_str`] 同一别名表）。
    ///
    /// 例：`a.rs`→Rust、`b.ui`→Ui、`Cargo.toml`→Toml、无扩展名/未知→Plain。
    pub fn from_path(path: &str) -> CodeLang {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        CodeLang::from_str(ext)
    }

    /// 语言键文本（对应 DSL `language` 属性取值：rust/ui/toml/plain）。
    pub fn key(self) -> &'static str {
        match self {
            CodeLang::Rust => "rust",
            CodeLang::Ui => "ui",
            CodeLang::Toml => "toml",
            CodeLang::Plain => "plain",
        }
    }
}

/// 词法单元类别（映射到颜色）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenKind {
    Keyword,
    Type,
    Func,
    String,
    Number,
    Comment,
    Property,
    Punct,
    Plain,
}

/// Rust 关键字集合。
const RUST_KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "async", "await", "box", "do", "macro", "yield",
];

/// Rust 常见类型/标准库名。
const RUST_TYPES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
    "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result", "Some", "None",
    "Ok", "Err", "Box", "Rc", "Arc", "HashMap", "BTreeMap",
];

/// Huiyu .ui DSL 的容器/布局标签（视为类型色）。
const UI_TYPES: &[&str] = &[
    "Window", "VLayout", "HLayout", "BoxLayout", "FloatLayout", "GridLayout", "PathLayout",
    "ScrollView", "Surface", "Mask", "Theme",
];

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}
fn is_ident_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// 第 `col` 个字符（0 基）在字符串中的字节下标；越界返回字符串长度。
fn char_to_byte(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map(|(i, _)| i).unwrap_or(line.len())
}

/// 对单行做词法切分，返回 (片段文本, 类别) 序列（保持原文顺序，拼接可还原整行）。
pub fn tokenize(line: &str, lang: CodeLang) -> Vec<(String, TokenKind)> {
    let mut out: Vec<(String, TokenKind)> = Vec::new();
    if lang == CodeLang::Plain {
        if !line.is_empty() {
            out.push((line.to_string(), TokenKind::Plain));
        }
        return out;
    }

    // 整行注释（rust: //；ui/toml: #）。前导空白后判定。
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    let line_comment_prefix: Option<&str> = match lang {
        CodeLang::Rust => Some("//"),
        CodeLang::Ui | CodeLang::Toml => Some("#"),
        CodeLang::Plain => None,
    };
    if let Some(pfx) = line_comment_prefix {
        if trimmed.starts_with(pfx) {
            if !indent.is_empty() {
                out.push((indent.to_string(), TokenKind::Plain));
            }
            out.push((trimmed.to_string(), TokenKind::Comment));
            return out;
        }
    }

    let b: Vec<char> = line.chars().collect();
    let n = b.len();
    let mut i = 0usize;
    let mut cur = String::new(); // 累积普通空白/其它字符
    macro_rules! flush_plain {
        ($out:expr, $cur:expr) => {
            if !$cur.is_empty() {
                $out.push(($cur.clone(), TokenKind::Plain));
                $cur.clear();
            }
        };
    }

    while i < n {
        let c = b[i];
        // 字符串
        if c == '"' || c == '\'' {
            flush_plain!(out, cur);
            let quote = c;
            let mut s = String::new();
            s.push(quote);
            i += 1;
            while i < n {
                let d = b[i];
                s.push(d);
                i += 1;
                if d == '\\' && i < n {
                    s.push(b[i]);
                    i += 1;
                    continue;
                }
                if d == quote {
                    break;
                }
            }
            out.push((s, TokenKind::String));
            continue;
        }
        // 数字
        if c.is_ascii_digit() {
            flush_plain!(out, cur);
            let mut s = String::new();
            while i < n && (b[i].is_ascii_digit() || b[i] == '.' || b[i] == '_'
                || b[i] == 'x' || b[i] == 'X' || b[i] == 'f' || b[i] == '%'
                || (b[i] as u8).is_ascii_alphabetic())
            {
                s.push(b[i]);
                i += 1;
            }
            out.push((s, TokenKind::Number));
            continue;
        }
        // 标识符 / 关键字 / 类型 / 函数 / 属性
        if is_ident_start(c) {
            flush_plain!(out, cur);
            let mut word = String::new();
            let start = i;
            while i < n && is_ident_char(b[i]) {
                word.push(b[i]);
                i += 1;
            }
            // 前瞻：跳过空白看下一个非空字符
            let mut j = i;
            while j < n && b[j] == ' ' {
                j += 1;
            }
            let next = if j < n { Some(b[j]) } else { None };
            let kind = classify_word(&word, next, lang, start, &b);
            out.push((word, kind));
            continue;
        }
        // 标点
        if matches!(c, '{' | '}' | '[' | ']' | '(' | ')' | ':' | ';' | ',' | '<' | '>' | '@' | '#' | '$') {
            flush_plain!(out, cur);
            out.push((c.to_string(), TokenKind::Punct));
            i += 1;
            continue;
        }
        // 其它（含运算符、空白）：并入 plain 流
        cur.push(c);
        i += 1;
    }
    flush_plain!(out, cur);
    out
}

/// 依据语言与上下文把一个标识符归类。
fn classify_word(word: &str, next: Option<char>, lang: CodeLang, _start: usize, _b: &[char]) -> TokenKind {
    // 属性键：ui 里 `key:`、toml 里 `key =`
    match lang {
        CodeLang::Ui => {
            if next == Some(':') {
                return TokenKind::Property;
            }
        }
        CodeLang::Toml => {
            if next == Some('=') {
                return TokenKind::Property;
            }
        }
        _ => {}
    }
    match lang {
        CodeLang::Rust => {
            if RUST_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if RUST_TYPES.contains(&word) {
                TokenKind::Type
            } else if next == Some('(') {
                TokenKind::Func
            } else if word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                TokenKind::Type
            } else {
                TokenKind::Plain
            }
        }
        CodeLang::Ui => {
            if UI_TYPES.contains(&word) || word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                TokenKind::Type
            } else if next == Some('(') {
                TokenKind::Func
            } else {
                TokenKind::Plain
            }
        }
        CodeLang::Toml => {
            if word == "true" || word == "false" {
                TokenKind::Keyword
            } else {
                TokenKind::Plain
            }
        }
        CodeLang::Plain => TokenKind::Plain,
    }
}

/// Code 代码编辑器组件。
pub struct Code {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 源码全文（含换行）。
    pub text: String,
    /// 语言（决定着色规则）。
    pub lang: CodeLang,
    /// 字号（逻辑像素）。
    pub font_size: f32,
    /// 行高（逻辑像素）；<=0 时按 font_size*1.5 计算。
    pub line_height: f32,
    /// Tab 宽度（空格数）。
    pub tab_size: usize,
    /// 是否显示行号槽。
    pub show_line_numbers: bool,
    /// 是否只读（Phase 2 恒为真，仅影响后续编辑能力）。
    pub readonly: bool,
    /// 纵向滚动偏移（逻辑像素）。
    pub scroll_y: f32,
    /// 等宽字体族名。
    pub font_family: String,

    // ===== 配色 =====
    pub bg: Color,
    pub fg: Color,
    pub gutter_bg: Color,
    pub gutter_fg: Color,
    pub keyword_color: Color,
    pub type_color: Color,
    pub func_color: Color,
    pub string_color: Color,
    pub number_color: Color,
    pub comment_color: Color,
    pub property_color: Color,
    pub punct_color: Color,
    pub current_line_color: Color,
    pub scrollbar_color: Color,

    /// 当前行（0 基，用于高亮；Phase 3 随光标更新）。
    pub current_line: usize,
    /// 是否聚焦（编辑态）；仅 `!readonly` 时由点击置真并接收按键/字符。
    pub is_focused: bool,
    /// 光标行（0 基）。
    pub cursor_line: usize,
    /// 光标列（0 基，按字符计，非字节）。
    pub cursor_col: usize,
    /// 按行文本缓存的分词着色结果（Phase 6 性能：滚动/重绘时相同行零重分词，仅语言切换整体失效）。
    /// `Box<dyn Widget>` 仅需 `Send`（`String`/`TokenKind` 皆 `Send`），`RefCell` 承载 `&self` 渲染路径的内部可变。
    token_cache: RefCell<HashMap<String, Vec<(String, TokenKind)>>>,
}

impl Code {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            text: String::new(),
            lang: CodeLang::Plain,
            font_size: 14.0,
            line_height: 0.0,
            tab_size: 4,
            show_line_numbers: true,
            readonly: true,
            scroll_y: 0.0,
            font_family: "Consolas".to_string(),
            bg: Color::rgb(30, 30, 35),
            fg: Color::rgb(210, 214, 222),
            gutter_bg: Color::rgb(24, 24, 28),
            gutter_fg: Color::rgb(110, 114, 124),
            keyword_color: Color::rgb(86, 156, 214),
            type_color: Color::rgb(78, 201, 176),
            func_color: Color::rgb(220, 220, 170),
            string_color: Color::rgb(206, 145, 120),
            number_color: Color::rgb(181, 206, 168),
            comment_color: Color::rgb(110, 140, 90),
            property_color: Color::rgb(156, 220, 254),
            punct_color: Color::rgb(180, 180, 190),
            current_line_color: Color::rgb(40, 44, 52),
            scrollbar_color: Color::rgb(90, 94, 104),
            current_line: 0,
            is_focused: false,
            cursor_line: 0,
            cursor_col: 0,
            token_cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn set_text(&mut self, text: &str) {
        if self.text != text {
            self.text = text.to_string();
        }
    }

    pub fn set_language(&mut self, lang: CodeLang) {
        self.lang = lang;
        // 语言变了，旧的按行着色结果全部作废。
        self.token_cache.borrow_mut().clear();
    }

    /// 取某行的着色 token：优先命中按行文本缓存，未命中则分词并回填。
    /// 缓存以「行文本」为键，编辑产生的新行自然重算、相同行零重分词；规模超上限整体清空防止无界增长。
    fn tokens_cached(&self, line: &str) -> Vec<(String, TokenKind)> {
        if let Some(hit) = self.token_cache.borrow().get(line) {
            return hit.clone();
        }
        let tokens = tokenize(line, self.lang);
        let mut cache = self.token_cache.borrow_mut();
        if cache.len() >= 8192 {
            cache.clear();
        }
        cache.insert(line.to_string(), tokens.clone());
        tokens
    }

    /// 有效行高。
    fn eff_line_height(&self) -> f32 {
        if self.line_height > 0.0 {
            self.line_height
        } else {
            self.font_size * 1.5
        }
    }

    fn color_of(&self, kind: TokenKind) -> Color {
        match kind {
            TokenKind::Keyword => self.keyword_color,
            TokenKind::Type => self.type_color,
            TokenKind::Func => self.func_color,
            TokenKind::String => self.string_color,
            TokenKind::Number => self.number_color,
            TokenKind::Comment => self.comment_color,
            TokenKind::Property => self.property_color,
            TokenKind::Punct => self.punct_color,
            TokenKind::Plain => self.fg,
        }
    }

    /// 展开 Tab 为空格（用于显示与测量）。
    fn expand_tabs(&self, line: &str) -> String {
        if !line.contains('\t') {
            return line.to_string();
        }
        let mut out = String::with_capacity(line.len() + 8);
        for ch in line.chars() {
            if ch == '\t' {
                for _ in 0..self.tab_size {
                    out.push(' ');
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// 内容总高度（逻辑像素）。
    pub fn content_height(&self) -> f32 {
        let lines = self.text.lines().count().max(1);
        lines as f32 * self.eff_line_height()
    }

    /// 最大滚动偏移。
    fn max_scroll(&self) -> f32 {
        (self.content_height() - self.height).max(0.0)
    }

    /// 滚动一帧（delta 语义：正值=向下）。供中心滚轮派发调用。
    pub fn scroll_by(&mut self, delta: f32) {
        self.scroll_y = (self.scroll_y + delta).clamp(0.0, self.max_scroll());
    }

    // ===== Phase 3：编辑能力（光标 / 增删改），仅在 `!readonly` 且聚焦时生效 =====

    /// 设置聚焦态（由点击/失焦路由调用）。
    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
    }

    /// 文本按 `\n` 拆为可拥有所有权的行向量。
    fn owned_lines(&self) -> Vec<String> {
        self.text.split('\n').map(|s| s.to_string()).collect()
    }

    /// 由行向量重组全文。
    fn set_lines(&mut self, lines: Vec<String>) {
        self.text = lines.join("\n");
    }

    /// 编辑后同步：高亮当前行 = 光标行，并滚动使光标可见。
    fn after_edit(&mut self) {
        self.current_line = self.cursor_line;
        self.ensure_cursor_visible();
    }

    /// 把光标滚动进可视区（纵向）。
    fn ensure_cursor_visible(&mut self) {
        let lh = self.eff_line_height();
        let top = self.cursor_line as f32 * lh;
        if top < self.scroll_y {
            self.scroll_y = top;
        } else if top + lh > self.scroll_y + self.height {
            self.scroll_y = top + lh - self.height;
        }
        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll());
    }

    /// 在光标处插入一个字符。
    pub fn insert_char(&mut self, c: char) {
        if self.readonly {
            return;
        }
        let mut lines = self.owned_lines();
        if self.cursor_line >= lines.len() {
            lines.push(String::new());
        }
        let byte = char_to_byte(&lines[self.cursor_line], self.cursor_col);
        lines[self.cursor_line].insert(byte, c);
        self.cursor_col += 1;
        self.set_lines(lines);
        self.after_edit();
    }

    /// 在光标处插入换行。
    pub fn insert_newline(&mut self) {
        if self.readonly {
            return;
        }
        let mut lines = self.owned_lines();
        if self.cursor_line >= lines.len() {
            lines.push(String::new());
        }
        let byte = char_to_byte(&lines[self.cursor_line], self.cursor_col);
        let rest = lines[self.cursor_line][byte..].to_string();
        lines[self.cursor_line].truncate(byte);
        lines.insert(self.cursor_line + 1, rest);
        self.cursor_line += 1;
        self.cursor_col = 0;
        self.set_lines(lines);
        self.after_edit();
    }

    /// 退格：删光标前一个字符，或合并到上一行末尾。返回是否发生变化。
    pub fn backspace(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        let mut lines = self.owned_lines();
        if lines.is_empty() {
            lines.push(String::new());
        }
        if self.cursor_col > 0 {
            let b0 = char_to_byte(&lines[self.cursor_line], self.cursor_col - 1);
            let b1 = char_to_byte(&lines[self.cursor_line], self.cursor_col);
            lines[self.cursor_line].replace_range(b0..b1, "");
            self.cursor_col -= 1;
        } else if self.cursor_line > 0 {
            let cur = lines.remove(self.cursor_line);
            let prev = self.cursor_line - 1;
            self.cursor_col = lines[prev].chars().count();
            lines[prev].push_str(&cur);
            self.cursor_line = prev;
        } else {
            return false;
        }
        self.set_lines(lines);
        self.after_edit();
        true
    }

    /// 前向删除：删光标后一个字符，或把下一行并入当前行。返回是否发生变化。
    pub fn delete_forward(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        let mut lines = self.owned_lines();
        if lines.is_empty() {
            return false;
        }
        let cl = self.cursor_line.min(lines.len() - 1);
        let llen = lines[cl].chars().count();
        if self.cursor_col < llen {
            let b0 = char_to_byte(&lines[cl], self.cursor_col);
            let b1 = char_to_byte(&lines[cl], self.cursor_col + 1);
            lines[cl].replace_range(b0..b1, "");
        } else if cl + 1 < lines.len() {
            let nxt = lines.remove(cl + 1);
            lines[cl].push_str(&nxt);
        } else {
            return false;
        }
        self.set_lines(lines);
        self.after_edit();
        true
    }

    /// 光标移动（方向键 / Home / End）。返回是否处理。
    pub fn move_cursor(&mut self, key: &str) -> bool {
        let lines = self.owned_lines();
        let nlines = lines.len().max(1);
        let cur_line = self.cursor_line.min(nlines - 1);
        match key {
            "ArrowLeft" => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if self.cursor_line > 0 {
                    self.cursor_line -= 1;
                    self.cursor_col = lines[self.cursor_line].chars().count();
                }
            }
            "ArrowRight" => {
                let llen = lines[cur_line].chars().count();
                if self.cursor_col < llen {
                    self.cursor_col += 1;
                } else if self.cursor_line + 1 < nlines {
                    self.cursor_line += 1;
                    self.cursor_col = 0;
                }
            }
            "ArrowUp" => {
                if self.cursor_line > 0 {
                    self.cursor_line -= 1;
                    let llen = lines[self.cursor_line].chars().count();
                    self.cursor_col = self.cursor_col.min(llen);
                }
            }
            "ArrowDown" => {
                if self.cursor_line + 1 < nlines {
                    self.cursor_line += 1;
                    let llen = lines[self.cursor_line].chars().count();
                    self.cursor_col = self.cursor_col.min(llen);
                }
            }
            "Home" => self.cursor_col = 0,
            "End" => self.cursor_col = lines[cur_line].chars().count(),
            _ => return false,
        }
        self.after_edit();
        true
    }

    /// 处理命名按键（Backspace/Delete/Enter/Tab/方向键/Home/End）。返回是否处理。
    /// 可打印字符经 `handle_char_input` → `insert_char` 单独到达，与此路径互斥。
    pub fn handle_key(&mut self, key: &str) -> bool {
        if self.readonly {
            return false;
        }
        match key {
            "Backspace" => self.backspace(),
            "Delete" => self.delete_forward(),
            "Enter" => {
                self.insert_newline();
                true
            }
            "Tab" => {
                for _ in 0..self.tab_size {
                    self.insert_char(' ');
                }
                true
            }
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End" => self.move_cursor(key),
            _ => false,
        }
    }

    /// 由点击坐标定位光标（近似：等宽假设下按字符宽度折算列）。
    pub fn set_cursor_from_click(&mut self, x: f32, y: f32, render: &mut dyn Render) {
        let lh = self.eff_line_height();
        let char_w = render.get_text_width_font("0", self.font_size, &self.font_family, false, false);
        let total = self.text.split('\n').count().max(1);
        let digits = total.to_string().len() as f32;
        let gutter_w = if self.show_line_numbers { digits * char_w + self.font_size } else { 0.0 };
        let content_x = self.x + gutter_w;
        let mut line = ((y - self.y + self.scroll_y) / lh).floor() as i64;
        line = line.max(0).min((total - 1) as i64);
        let mut col = ((x - content_x - 4.0) / char_w.max(1.0)).round() as i64;
        if col < 0 {
            col = 0;
        }
        let llen = self.owned_lines()[line as usize].chars().count() as i64;
        if col > llen {
            col = llen;
        }
        self.cursor_line = line as usize;
        self.cursor_col = col as usize;
        self.current_line = self.cursor_line;
    }

    fn draw_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    fn draw_text(render: &mut dyn Render, x: f32, y: f32, s: &str, font: &Font, color: Color) {
        if s.is_empty() {
            return;
        }
        let shape = Text::new(x as i32, y as i32, s.to_string()).with_font(font.clone());
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(shape, attr)));
    }
}

impl Widget for Code {
    fn render(&self, render: &mut dyn Render) {
        let lh = self.eff_line_height();
        let font = Font::new(self.font_family.clone(), self.font_size);

        // 背景铺满组件矩形。
        Self::draw_rect(render, self.x, self.y, self.width, self.height, self.bg);

        // 行号槽宽度：按总行数位数计算。
        // 注：`text.lines()` 对空字符串返回空切片（长度 0），索引上界必须取 `lines.len()`，
        // 不能拿 `total`（= len.max(1)，空文本时为 1）当上界，否则 `lines[0]` 越界 panic。
        let lines: Vec<&str> = self.text.lines().collect();
        let nlines = lines.len();
        let total = nlines.max(1);
        let digits = (total.max(1).to_string().len()) as f32;
        let char_w = render.get_text_width_font("0", self.font_size, &self.font_family, false, false);
        let gutter_w = if self.show_line_numbers {
            digits * char_w + self.font_size as f32
        } else {
            0.0
        };
        if self.show_line_numbers {
            Self::draw_rect(render, self.x, self.y, gutter_w, self.height, self.gutter_bg);
        }

        let content_x = self.x + gutter_w;
        let content_w = (self.width - gutter_w).max(0.0);
        let content_h = self.height;

        // 裁剪到内容可视框，杜绝长行/多行溢出。
        render.push_clip(content_x as i32, self.y as i32, content_w.max(0.0) as u32, content_h.max(0.0) as u32);

        let first = ((self.scroll_y / lh).floor() as usize).min(nlines.saturating_sub(1));
        let visible = (content_h / lh).ceil() as usize + 1;
        let last = (first + visible).min(nlines);

        for idx in first..last {
            let line = self.expand_tabs(lines[idx]);
            let top = self.y + idx as f32 * lh - self.scroll_y;
            let baseline = top + (lh - self.font_size) * 0.5;

            // 当前行高亮底。
            if idx == self.current_line {
                render.pop_clip();
                Self::draw_rect(render, self.x, top, self.width, lh, self.current_line_color);
                render.push_clip(content_x as i32, self.y as i32, content_w.max(0.0) as u32, content_h.max(0.0) as u32);
            }

            // 逐 token 着色绘制（优先命中按行缓存，避免滚动/重绘每帧重复分词）。
            let mut run_x = content_x + 4.0;
            for (tok, kind) in self.tokens_cached(&line) {
                let color = self.color_of(kind);
                Self::draw_text(render, run_x, baseline, &tok, &font, color);
                run_x += render.get_text_width_font(&tok, self.font_size, &self.font_family, false, false);
            }
        }

        // 编辑光标（聚焦且非只读时）：竖线绘制在光标列，随光标滚动。
        if self.is_focused && !self.readonly && self.cursor_line >= first && self.cursor_line < last {
            let lines_owned = self.owned_lines();
            let raw = lines_owned.get(self.cursor_line).map(|s| s.as_str()).unwrap_or("");
            let expanded = self.expand_tabs(raw);
            let col = self.cursor_col.min(expanded.chars().count());
            let prefix: String = expanded.chars().take(col).collect();
            let cx = content_x + 4.0
                + render.get_text_width_font(&prefix, self.font_size, &self.font_family, false, false);
            let ctop = self.y + self.cursor_line as f32 * lh - self.scroll_y;
            Self::draw_rect(render, cx, ctop + 1.0, 1.5, (lh - 2.0).max(1.0), self.fg);
        }
        render.pop_clip();

        // 行号（裁剪到槽内）。
        if self.show_line_numbers {
            render.push_clip(self.x as i32, self.y as i32, gutter_w.max(0.0) as u32, content_h.max(0.0) as u32);
            for idx in first..last {
                let top = self.y + idx as f32 * lh - self.scroll_y;
                let baseline = top + (lh - self.font_size) * 0.5;
                let num = (idx + 1).to_string();
                let nw = render.get_text_width_font(&num, self.font_size, &self.font_family, false, false);
                let nx = self.x + gutter_w - nw - self.font_size * 0.5;
                let color = if idx == self.current_line { self.fg } else { self.gutter_fg };
                Self::draw_text(render, nx, baseline, &num, &font, color);
            }
            render.pop_clip();
        }

        // 纵向滚动条（内容溢出时）。
        let ch = self.content_height();
        if ch > self.height && self.height > 0.0 {
            let track_h = self.height;
            let thumb_h = (self.height / ch * track_h).max(24.0);
            let max_s = self.max_scroll();
            let t = if max_s > 0.0 { self.scroll_y / max_s } else { 0.0 };
            let thumb_y = self.y + (track_h - thumb_h) * t;
            let bar_w = 8.0;
            Self::draw_rect(render, self.x + self.width - bar_w - 1.0, thumb_y, bar_w, thumb_h, self.scrollbar_color);
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "text" | "value" | "code" => self.set_text(value),
            "language" | "lang" => self.set_language(CodeLang::from_str(value)),
            // 直接交文件路径：由框架按扩展名定语言（应用侧无需自维护映射表）。
            "path" | "file" | "source-file" => self.set_language(CodeLang::from_path(value)),
            "font-size" => {
                if let Ok(v) = value.trim_end_matches("px").trim().parse::<f32>() {
                    self.font_size = v;
                }
            }
            "line-height" => {
                if let Ok(v) = value.trim_end_matches("px").trim().parse::<f32>() {
                    self.line_height = v;
                }
            }
            "tab-size" => {
                if let Ok(v) = value.trim().parse::<usize>() {
                    self.tab_size = v.max(1);
                }
            }
            "show-line-numbers" => self.show_line_numbers = matches!(value.trim(), "true" | "1" | "on"),
            "readonly" | "read-only" => self.readonly = matches!(value.trim(), "true" | "1" | "on"),
            _ => {}
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_keywords_and_types_colored() {
        let toks = tokenize("fn main() { let x: u32 = 42; }", CodeLang::Rust);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("fn"), Some(TokenKind::Keyword));
        assert_eq!(find("let"), Some(TokenKind::Keyword));
        assert_eq!(find("u32"), Some(TokenKind::Type));
        assert_eq!(find("42"), Some(TokenKind::Number));
        assert_eq!(find("main"), Some(TokenKind::Func));
    }

    #[test]
    fn comment_and_string_detection() {
        let toks = tokenize("// hello world", CodeLang::Rust);
        assert!(toks.iter().any(|(_, k)| *k == TokenKind::Comment));
        let toks2 = tokenize("let s = \"abc\";", CodeLang::Rust);
        assert!(toks2.iter().any(|(t, k)| *k == TokenKind::String && t.contains("abc")));
    }

    #[test]
    fn ui_property_and_tag() {
        let toks = tokenize("Button { text: \"ok\" width: 100px }", CodeLang::Ui);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("Button"), Some(TokenKind::Type));
        assert_eq!(find("text"), Some(TokenKind::Property));
        assert_eq!(find("width"), Some(TokenKind::Property));
    }

    #[test]
    fn plain_lang_no_highlight() {
        let toks = tokenize("anything 123 // x", CodeLang::Plain);
        assert!(toks.iter().all(|(_, k)| *k == TokenKind::Plain));
    }

    #[test]
    fn from_path_infers_by_extension() {
        assert_eq!(CodeLang::from_path("a/b/main.rs"), CodeLang::Rust);
        assert_eq!(CodeLang::from_path("C:\\proj\\layout.UI"), CodeLang::Ui);
        assert_eq!(CodeLang::from_path("Cargo.toml"), CodeLang::Toml);
        assert_eq!(CodeLang::from_path("README"), CodeLang::Plain);
        assert_eq!(CodeLang::from_path("data.json"), CodeLang::Plain);
        // key() 与 DSL language 取值一致
        assert_eq!(CodeLang::from_path("x.rs").key(), "rust");
        assert_eq!(CodeLang::from_path("x.ui").key(), "ui");
    }

    #[test]
    fn scroll_clamped() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = (0..100).map(|i| format!("line {}", i)).collect::<Vec<_>>().join("\n");
        code.scroll_by(1e9);
        assert_eq!(code.scroll_y, code.max_scroll());
        assert!(code.max_scroll() > 0.0);
        code.scroll_by(-1e9);
        assert_eq!(code.scroll_y, 0.0);
    }

    /// 可编辑 Code 的辅助构造：非只读、光标置于文末。
    fn editable(text: &str) -> Code {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.readonly = false;
        code.text = text.to_string();
        let lines = code.owned_lines();
        code.cursor_line = lines.len() - 1;
        code.cursor_col = lines[code.cursor_line].chars().count();
        code
    }

    #[test]
    fn insert_and_readonly_guard() {
        let mut code = editable("ab");
        code.insert_char('c');
        assert_eq!(code.text, "abc");
        assert_eq!(code.cursor_col, 3);
        // 只读态拒绝编辑
        let mut ro = Code::new(0.0, 0.0, 400.0, 300.0);
        ro.text = "x".to_string();
        ro.readonly = true;
        ro.cursor_line = 0;
        ro.cursor_col = 1;
        ro.insert_char('y');
        assert_eq!(ro.text, "x");
    }

    #[test]
    fn newline_backspace_and_cursor_move() {
        let mut code = editable("ab");
        code.insert_newline();
        assert_eq!(code.text, "ab\n");
        assert_eq!(code.cursor_line, 1);
        assert_eq!(code.cursor_col, 0);
        // 第二行敲入再退格回到首行末尾
        code.insert_char('c');
        assert!(code.backspace());
        assert_eq!(code.cursor_line, 1);
        assert!(code.backspace()); // 合并回上一行
        assert_eq!(code.text, "ab");
        assert_eq!(code.cursor_line, 0);
        assert_eq!(code.cursor_col, 2);
        // 方向键移动不改变文本
        assert!(code.move_cursor("ArrowLeft"));
        assert_eq!(code.cursor_col, 1);
        assert!(!code.handle_key("F5")); // 未识别按键不处理
    }

    #[test]
    fn delete_forward_merges_next_line() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.readonly = false;
        code.text = "ab\ncd".to_string();
        code.cursor_line = 0;
        code.cursor_col = 2;
        assert!(code.delete_forward()); // 行末前删 → 并入下一行
        assert_eq!(code.text, "abcd");
    }

    /// 空操作渲染器：仅统计矢量图元绘制次数，供 `Code::render` 走查不 panic。
    struct NoopRender {
        draws: usize,
    }
    impl NoopRender {
        fn new() -> Self {
            Self { draws: 0 }
        }
    }
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {
            self.draws += 1;
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    /// 回归：空文本的 Code 渲染不得越界 panic（`text.lines()` 对空串返回长度 0）。
    /// 同时验证背景与行号槽仍各绘制一次（`draw_shape` 命中 2 次），内容行循环自然跳过。
    #[test]
    fn render_empty_text_no_panic() {
        let code = Code::new(0.0, 0.0, 200.0, 100.0);
        assert!(code.text.is_empty());
        assert!(code.show_line_numbers);
        let mut render = NoopRender::new();
        code.render(&mut render);
        // 背景矩形 + 行号槽矩形各一次；空内容不进入逐行/token 绘制循环。
        assert_eq!(render.draws, 2, "空文本应仅铺背景与行号槽，无内容行图元");
    }

    /// 多行文本正常绘制：背景 + 行号槽 + 每行至少一个 token 图元，且不 panic。
    #[test]
    fn render_multiline_no_panic() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = "fn a()\nlet b = 1;\n".to_string();
        let mut render = NoopRender::new();
        code.render(&mut render);
        // 至少背景 + 行号槽 + 若干行文字图元。
        assert!(render.draws >= 2);
    }
}
