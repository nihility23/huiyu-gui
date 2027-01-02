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
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

use crate::component::widget::widget_trait::{DndAuto, Widget};

/// Code 的落点/选区是 `(行, 列)` 二维坐标，而 DnD 总线的 `drop_index_at`/`drag_insert_rect`
/// 以单个 `usize` 传递索引——此处按「行 ≪ 20 | 列」线性编码（单行字符数远小于 2^20，不会碰撞）。
const CODE_COL_BITS: usize = 20;

/// `(行, 列)` → 总线索引。
fn pos_to_index(pos: (usize, usize)) -> usize {
    (pos.0 << CODE_COL_BITS) | pos.1
}

/// 总线索引 → `(行, 列)`。
fn index_to_pos(index: usize) -> (usize, usize) {
    (index >> CODE_COL_BITS, index & ((1usize << CODE_COL_BITS) - 1))
}

/// 支持的语言（决定关键字表与注释/属性规则）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodeLang {
    Rust,
    Ui,
    Toml,
    Json,
    CCpp,
    Sql,
    Plain,
}

impl CodeLang {
    pub fn from_dsl(s: &str) -> CodeLang {
        match s.trim().to_ascii_lowercase().as_str() {
            "rust" | "rs" => CodeLang::Rust,
            "ui" | "huiyu" | "dsl" => CodeLang::Ui,
            "toml" | "cargo" => CodeLang::Toml,
            "json" => CodeLang::Json,
            "c" | "cpp" | "cc" | "cxx" | "c++" | "h" | "hpp" | "hh" => CodeLang::CCpp,
            "sql" => CodeLang::Sql,
            _ => CodeLang::Plain,
        }
    }

    /// 按文件路径/URL 的**扩展名**推断语言：应用侧只需把打开文件的路径交给 `Code`，
    /// 无需自行维护「扩展名→语言键」映射（该决策归框架，与 `from_str` 同一别名表）。
    ///
    /// 例：`a.rs`→Rust、`b.ui`→Ui、`Cargo.toml`→Toml、无扩展名/未知→Plain。
    pub fn from_path(path: &str) -> CodeLang {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        CodeLang::from_dsl(ext)
    }

    /// 该文本是否是**已知**的语言键 / 别名（advice §85：`Code` 未知 `language` 静默退化 plain）。
    ///
    /// 与 [`Self::from_dsl`] 用同一张别名表：未知值仍由 `from_dsl` 回退 `Plain`（语义不变），
    /// 但绑定层可据本方法在退化时发一条统一诊断，避免「写错语言名→整行不着色却毫无提示」。
    pub fn is_known_key(s: &str) -> bool {
        matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "rust" | "rs" | "ui" | "huiyu" | "dsl" | "toml" | "cargo" | "json" | "c" | "cpp"
                | "cc" | "cxx" | "c++" | "h" | "hpp" | "hh" | "sql" | "plain"
        )
    }

    /// 语言键文本（对应 DSL `language` 属性取值：rust/ui/toml/json/cpp/sql/plain）。
    pub fn key(self) -> &'static str {
        match self {
            CodeLang::Rust => "rust",
            CodeLang::Ui => "ui",
            CodeLang::Toml => "toml",
            CodeLang::Json => "json",
            CodeLang::CCpp => "cpp",
            CodeLang::Sql => "sql",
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

/// C/C++ 关键字（含常见标准类型关键字与流程/存储控制字）。
const C_KEYWORDS: &[&str] = &[
    "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern",
    "for", "goto", "if", "inline", "register", "restrict", "return", "sizeof", "static",
    "struct", "switch", "typedef", "union", "volatile", "while", "_Bool",
    // C++ 增量
    "class", "namespace", "template", "typename", "public", "private", "protected", "virtual",
    "override", "final", "new", "delete", "this", "using", "operator", "friend", "constexpr",
    "true", "false", "nullptr",
];

/// C/C++ 常见类型名（视为类型色）。
const C_TYPES: &[&str] = &[
    "int", "char", "short", "long", "float", "double", "unsigned", "signed", "void",
    "size_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t",
    "uint64_t", "bool", "string", "vector", "map", "set",
];

/// JSON 字面量关键字（true/false/null）。JSON 的键由字符串+冒号识别（见 `tokenize` 字符串分支）。
const JSON_KEYWORDS: &[&str] = &["true", "false", "null"];

/// Huiyu .ui DSL 常用属性/事件词（供 UI 语言代码提示）。
const UI_ATTR_KEYWORDS: &[&str] = &[
    "id", "width", "height", "min-width", "min-height", "max-width", "max-height",
    "background-color", "color", "font-size", "font-family", "text", "language",
    "padding", "space", "margin", "visible", "readonly", "word-wrap",
    "show-line-numbers", "scroll-on-set", "code-completion", "code-hover-hints",
    "breakpoint-gutter", "double-click-select-line", "layout", "orientation",
    "match_parent", "wrap_content", "drop-target", "draggable",
    "on-click", "on-input", "on-change", "on-cursorchange", "on-breakpoint", "on-select", "on-confirm",
];

/// Cargo.toml 常用键名（供 TOML 语言代码提示）。
const TOML_KEYWORDS: &[&str] = &[
    "name", "version", "edition", "authors", "description", "dependencies",
    "dev-dependencies", "build-dependencies", "features", "default", "path",
    "workspace", "members", "resolver", "true", "false",
];

/// 通用代码提示候选（框架不解释业务语义；文本用于插入，说明行可选）。
/// 由宿主通过 [`Code::set_completion_items`] / [`Code::set_member_completion_items`] 注入。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeHintEntry {
    /// 候选文本（接受补全时插入编辑器的词）。
    pub text: String,
    /// 可选说明行（补全浮层尾列展示；亦可与 [`Code::set_hover_hints`] 配合做悬浮说明）。
    pub detail: Vec<String>,
}

impl CodeHintEntry {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), detail: Vec::new() }
    }

    pub fn with_detail(mut self, detail: Vec<String>) -> Self {
        self.detail = detail;
        self
    }
}

/// 代码提示浮层状态（纯内存态，不序列化、不入 DSL）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionState {
    /// 触发补全时正在输入的前缀（用于接受候选时回滚替换）。
    pub prefix: String,
    /// 当前候选列表（已按相关性排序）。
    pub items: Vec<CodeHintEntry>,
    /// 当前高亮候选下标。
    pub selected: usize,
}

/// 悬浮说明卡当前状态（纯内存态；仅 `code-hover-hints` 开启且注入了说明时出现）。
#[derive(Clone, Debug, PartialEq, Eq)]
struct CodeHoverState {
    /// 命中的词（小写，用于判「是否换词」）。
    word: String,
    /// 命中词所在显示行（说明卡按此行定位，不依赖真实光标行）。
    line: usize,
    /// 说明行（按注入顺序展示）。
    lines: Vec<String>,
}

///  smart Home：行内首个非空白字符的列（0 基）；整行空白（含纯空行）返回 0。
/// 纯函数，供 core 单测。
pub fn first_non_blank_col(line: &str) -> usize {
    let idx = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    // 整行皆空白（含纯空行）无「首个非空白列」，归 0；否则返回前导空白长度（tab 已展开口径下
    // 以原始字符列计，渲染期光标列同样按原始字符列寻址，二者一致）。
    if idx == line.chars().count() {
        0
    } else {
        idx
    }
}

///  括号匹配：给定光标 `(行, 列)`，返回与光标处（或其左一格）括号**配对的括号位置** `(行, 列)`；
/// 光标不在括号上、或全文无配对则 `None`。逐行流扫描，跳过字符串字面量与 `//` 行注释；
/// 跨行字符串按逐行独立处理（与分词器同限，作高亮启发足够）。纯函数，供 core 单测。
pub fn match_bracket(text: &str, cursor_line: usize, cursor_col: usize) -> Option<(usize, usize)> {
    bracket_pair(text, cursor_line, cursor_col).map(|(_, partner)| partner)
}

///  括号配对（含锚点）：返回 `((锚点行, 锚点列), (配对行, 配对列))`。锚点即光标处或其左一格的括号。
/// 纯函数，供 core 单测与渲染高亮同用。
pub fn bracket_pair(text: &str, cursor_line: usize, cursor_col: usize) -> Option<((usize, usize), (usize, usize))> {
    let is_open = |c: char| matches!(c, '(' | '[' | '{');
    let is_close = |c: char| matches!(c, ')' | ']' | '}');
    let closes = |c: char| match c {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => '\0',
    };
    let lines: Vec<Vec<char>> = text.split('\n').map(|l| l.chars().collect()).collect();
    // 候选锚点：光标处字符，或光标左一格（多数编辑器在括号右侧也高亮其左括号）。
    let row = lines.get(cursor_line)?;
    let mut start: Option<(usize, usize)> = None;
    for cc in [cursor_col, cursor_col.saturating_sub(1)] {
        if cc < row.len() && (is_open(row[cc]) || is_close(row[cc])) {
            start = Some((cursor_line, cc));
            break;
        }
    }
    let start = start?;
    let mut stack: Vec<(usize, usize, char)> = Vec::new();
    let mut map: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    for (li, row) in lines.iter().enumerate() {
        let mut in_str = false;
        let mut quote = '"';
        let mut ci = 0usize;
        while ci < row.len() {
            let c = row[ci];
            if !in_str && c == '/' && ci + 1 < row.len() && row[ci + 1] == '/' {
                break; // 行注释，后续忽略
            }
            if in_str {
                if c == '\\' {
                    ci += 2;
                    continue;
                }
                if c == quote {
                    in_str = false;
                }
                ci += 1;
                continue;
            }
            if c == '"' || c == '\'' {
                in_str = true;
                quote = c;
                ci += 1;
                continue;
            }
            if is_open(c) {
                stack.push((li, ci, c));
            } else if is_close(c)
                && let Some((ol, oc, obc)) = stack.pop()
                    && closes(obc) == c {
                        map.insert((ol, oc), (li, ci));
                        map.insert((li, ci), (ol, oc));
                    }
            ci += 1;
        }
    }
    let partner = *map.get(&start)?;
    Some((start, partner))
}

///  代码折叠：按花括号块给出可折叠区间 `(起始行, 结束行)`（0 基，仅收跨行的块，起始=锚点行）。
/// 逐行计花括号并跳过字符串/行注释，栈配对 `{...}`；同不成对的左括号（如未闭合）自然被忽略。
/// 纯函数，供 core 单测。
pub fn foldable_regions(lines: &[String]) -> Vec<(usize, usize)> {
    let mut stack: Vec<usize> = Vec::new();
    let mut regions: Vec<(usize, usize)> = Vec::new();
    for (li, line) in lines.iter().enumerate() {
        let cs: Vec<char> = line.chars().collect();
        let mut in_str = false;
        let mut quote = '"';
        let mut ci = 0usize;
        while ci < cs.len() {
            let c = cs[ci];
            if !in_str && c == '/' && ci + 1 < cs.len() && cs[ci + 1] == '/' {
                break;
            }
            if in_str {
                if c == '\\' {
                    ci += 2;
                    continue;
                }
                if c == quote {
                    in_str = false;
                }
                ci += 1;
                continue;
            }
            if c == '"' || c == '\'' {
                in_str = true;
                quote = c;
                ci += 1;
                continue;
            }
            if c == '{' {
                stack.push(li);
            } else if c == '}'
                && let Some(o) = stack.pop()
                    && o < li {
                        regions.push((o, li));
                    }
            ci += 1;
        }
    }
    regions.sort_unstable();
    regions
}

///  折叠态下的可见源行索引序列：对每个锚点在 `collapsed` 中的区间 `(a,b)`，隐藏 `a+1..=b`
/// 各行（锚点行 `a` 自身保留显示）。区间重叠/嵌套按「任一道折叠命中即隐藏」处理。纯函数，供 core 单测。
pub fn visible_line_indices(
    total: usize,
    collapsed: &std::collections::HashSet<usize>,
    regions: &[(usize, usize)],
) -> Vec<usize> {
    if total == 0 {
        return Vec::new();
    }
    let mut hidden = vec![false; total];
    let last = total - 1;
    for &(a, b) in regions {
        if collapsed.contains(&a) {
            let hi = b.min(last);
            if a < hi {
                hidden[a + 1..=hi].fill(true);
            }
        }
    }
    (0..total).filter(|&j| !hidden[j]).collect()
}

///  Word Wrap：一行 `char_count` 个字符在每视觉行最多 `max_cols` 列下折算出的视觉行数。
/// `max_cols==0` 视为不换行（恒 1 行）。纯函数，供 core 单测。
pub fn wrap_row_count(char_count: usize, max_cols: usize) -> usize {
    if max_cols == 0 || char_count == 0 {
        return 1;
    }
    char_count.div_ceil(max_cols)
}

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

    // 整行注释（rust/cpp: //；ui/toml: #；sql: -- 与 #）。前导空白后判定。
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    let line_comment_prefixes: &[&str] = match lang {
        CodeLang::Rust | CodeLang::CCpp => &["//"],
        CodeLang::Ui | CodeLang::Toml => &["#"],
        CodeLang::Sql => &["--", "#"],
        CodeLang::Json | CodeLang::Plain => &[],
    };
    if line_comment_prefixes.iter().any(|p| trimmed.starts_with(*p)) {
        if !indent.is_empty() {
            out.push((indent.to_string(), TokenKind::Plain));
        }
        out.push((trimmed.to_string(), TokenKind::Comment));
        return out;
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
            // JSON：字符串后紧跟 `:` 视为键（属性色），否则为值字符串。
            let mut kind = TokenKind::String;
            if lang == CodeLang::Json {
                let mut k = i;
                while k < n && b[k] == ' ' {
                    k += 1;
                }
                if k < n && b[k] == ':' {
                    kind = TokenKind::Property;
                }
            }
            out.push((s, kind));
            continue;
        }
        // SQL 行内注释：`--`（MySQL 要求后跟空白或行尾，且前置空白/行首）、`#`，以及单行 `/* ... */`。
        // 字符串分支在前，故引号内的 "--" / "#" / "/*" 不会被误判为注释。
        if lang == CodeLang::Sql {
            let prev_blank = i == 0 || b[i - 1].is_whitespace() || b[i - 1] == ';';
            if prev_blank
                && ((c == '-' && i + 1 < n && b[i + 1] == '-'
                    && (i + 2 >= n || b[i + 2].is_whitespace()))
                    || c == '#')
            {
                flush_plain!(out, cur);
                let s: String = b[i..].iter().collect();
                out.push((s, TokenKind::Comment));
                break;
            }
            if c == '/' && i + 1 < n && b[i + 1] == '*' {
                flush_plain!(out, cur);
                let rest: String = b[i..].iter().collect();
                let close = rest.find("*/").map(|p| p + 2).unwrap_or(rest.len());
                let comment = rest[..close].to_string();
                i += comment.chars().count();
                out.push((comment, TokenKind::Comment));
                continue;
            }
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
        CodeLang::Toml if next == Some('=') => return TokenKind::Property,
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
        CodeLang::CCpp => {
            if C_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if C_TYPES.contains(&word) {
                TokenKind::Type
            } else if next == Some('(') {
                TokenKind::Func
            } else {
                TokenKind::Plain
            }
        }
        CodeLang::Json => {
            if JSON_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else {
                TokenKind::Plain
            }
        }
        // SQL 当前仅区分注释色，其余标识符保持正文色，避免改变既有编辑可读性。
        CodeLang::Sql => TokenKind::Plain,
        CodeLang::Plain => TokenKind::Plain,
    }
}

/// 撤销/重做快照：保留编辑前全文与光标/选区，使 Ctrl+Z 回到可继续编辑的状态。
#[derive(Clone, Debug, PartialEq, Eq)]
struct CodeSnapshot {
    text: String,
    cursor_line: usize,
    cursor_col: usize,
    sel_start: Option<(usize, usize)>,
    sel_end: Option<(usize, usize)>,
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
    /// 是否启用代码提示 / 自动补全（DSL `code-completion: true|false`，默认开）。
    pub completion_enabled: bool,
    /// 是否启用悬浮说明卡（DSL `code-hover-hints: true|false`，默认关）。
    /// 仅决定「是否显示注入的说明」，框架不内置任何业务/语言说明数据。
    pub hover_hints_enabled: bool,
    /// 纵向滚动偏移（逻辑像素）。
    pub scroll_y: f32,
    /// 等宽字体族名。
    pub font_family: String,
    /// DSL 字符串 `id`（`id: "xxx"`）：使 Code 可被 `global_api::with_widget_by_id::<Code>` 按 id 命中，
    /// 供宿主视图命令式定位光标/滚动（如查找跳转 [`Code::cursor_to`] / [`Code::reveal_range`]）。
    /// 由 `create_widget` 统一从 `id:` 属性经 [`Widget::set_dsl_id`] 回填。
    pub id: String,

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
    /// 选区固定端（`(行, 列)`，0 基字符列）；与 `sel_end` 同为 `Some` 且不相等即构成非空选区。
    pub sel_start: Option<(usize, usize)>,
    /// 选区活动端（拖动扩展时跟随鼠标落点）。
    pub sel_end: Option<(usize, usize)>,
    /// 是否正在进行原生「按下拖动扩展选区」（供注册表移动/抬起链判定）。
    pub is_dragging: bool,
    /// 是否正在拖拽纵向滚动条滑块（供注册表/宿主移动/抬起链判定；与 `is_dragging` 互斥）。
    pub is_scrollbar_dragging: bool,
    /// 起拖时鼠标 y 与滑块顶部的偏移（拖拽 1:1 直接落位用）。
    pub scrollbar_drag_offset: f32,
    /// 选区高亮底色。
    pub selection_color: Color,
    /// 是否按词软换行（Word Wrap）。为真时超宽行折为多视觉行显示、不出现横向溢出；
    /// 为假时维持等宽单行口径（`dnd_geom` 反算不受影响）。默认关。
    pub word_wrap: bool,
    /// 当前处于折叠（收起）态的锚点行集合（0 基，锚点=块起始行）。渲染期跳过其被折叠区间。
    pub collapsed: std::collections::HashSet<usize>,
    /// 括号匹配高亮底色（内部固定语义色，非 DSL 配置项）。
    pub bracket_match_color: Color,
    /// 诊断标记行集（0 基）。gutter 画圆点标记、对应行文字下方画波浪下划线。
    /// 由宿主经 [`Code::set_diagnostics`] 灌入（复用问题面板数据源的错误行）。
    pub diagnostic_lines: std::collections::HashSet<usize>,
    /// 断点行集合（0 基）。行号槽左缘绘制红色圆点；点击行号槽切换并派发 `@breakpoint`。
    pub breakpoint_lines: std::collections::HashSet<usize>,
    /// 是否启用行号槽点击切换断点（DSL `breakpoint-gutter: true|false`）。
    pub breakpoint_gutter: bool,
    /// 双击选整行而非选词（DSL `double-click-select-line: true|false`，默认关，保持通用编辑器选词语义）。
    /// 典型场景：SQL 编辑器双击某条语句整行选中后直接「运行选中」。
    pub double_click_selects_line: bool,
    /// 最近一次行号槽点击切换的断点行（1 基），供宿主回调读取。
    pub last_breakpoint_line: Option<usize>,
    ///  残余：渲染期缓存的等宽几何三标量 `(单字符宽, 内容区绝对 x, 有效行高)`。
    /// 等宽字体下仅凭三者即可在交互期无 render 反算「屏幕坐标 ↔ `(行, 列)`」，
    /// 与 [`Code::set_cursor_from_click`] 同一口径；`None` = 尚未渲染、未就绪。
    dnd_geom: RefCell<Option<(f32, f32, f32)>>,
    /// 按行文本缓存的分词着色结果（Phase 6 性能：滚动/重绘时相同行零重分词，仅语言切换整体失效）。
    /// `Box<dyn Widget>` 仅需 `Send`（`String`/`TokenKind` 皆 `Send`），`RefCell` 承载 `&self` 渲染路径的内部可变。
    token_cache: RefCell<HashMap<String, Vec<(String, TokenKind)>>>,
    /// 宿主注入的通用补全候选（默认空，不干预现有语言内置候选）。
    completion_items: Vec<CodeHintEntry>,
    /// 宿主注入的成员作用域候选（键为作用域名的小写形式，如 `db.table`；支持 `xxx.` 触发）。
    member_hints: HashMap<String, Vec<CodeHintEntry>>,
    /// 宿主注入的悬浮说明（词的小写形式 → 说明行）。
    hover_hints: HashMap<String, Vec<String>>,
    /// 代码提示浮层当前状态；`None` = 未显示。
    completion: Option<CompletionState>,
    /// 悬浮说明卡当前状态；`None` = 未显示。
    hover: Option<CodeHoverState>,
    /// 悬浮说明卡内容滚动偏移（逻辑像素，正值=内容上移）。仅在说明行数超出
    /// 卡片可视行数（滚轮滚动卡片）时可非零；换词 / 收起时复位 0。
    hover_scroll: f32,
    /// 渲染期缓存的悬浮卡屏幕矩形 `(x, y, w, h)`，供滚轮命中判定（用 `Cell`：
    /// 渲染路径只有 `&self`）。未显示或未渲染时为 `None`。
    hover_card_rect: std::cell::Cell<Option<(f32, f32, f32, f32)>>,
    /// 撤销栈（栈顶 = 最近一次编辑前的状态），上限 256 条。
    undo_stack: Vec<CodeSnapshot>,
    /// 重做栈（栈顶 = 最近一次被撤销的状态）。
    redo_stack: Vec<CodeSnapshot>,
    /// 原子编辑批处理标志：抑制「替换选区 + 插入」等复合编辑在中间 set_lines 重复入栈。
    history_lock: bool,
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
            completion_enabled: true,
            hover_hints_enabled: false,
            breakpoint_lines: std::collections::HashSet::new(),
            breakpoint_gutter: true,
            double_click_selects_line: false,
            last_breakpoint_line: None,
            scroll_y: 0.0,
            font_family: "Consolas".to_string(),
            id: String::new(),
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
            sel_start: None,
            sel_end: None,
            is_dragging: false,
            is_scrollbar_dragging: false,
            scrollbar_drag_offset: 0.0,
            selection_color: Color::rgb(38, 79, 120),
            word_wrap: false,
            collapsed: std::collections::HashSet::new(),
            bracket_match_color: Color::rgba(90, 130, 90, 120),
            diagnostic_lines: std::collections::HashSet::new(),
            dnd_geom: RefCell::new(None),
            token_cache: RefCell::new(HashMap::new()),
            completion_items: Vec::new(),
            member_hints: HashMap::new(),
            hover_hints: HashMap::new(),
            completion: None,
            hover: None,
            hover_scroll: 0.0,
            hover_card_rect: std::cell::Cell::new(None),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            history_lock: false,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        if self.text != text {
            self.text = text.to_string();
            // 文本整体重写后旧选区坐标已失意义，一并作废。
            self.clear_selection();
            self.close_hover();
            // 内容变短后旧 scroll_y / cursor_line 可能越界：若不夹回，首行会被旧偏移推出裁剪区，
            // 表现为「绑定换了新 SQL，编辑区却一片空白」。
            let line_count = self.text.split('\n').count().max(1);
            self.cursor_line = self.cursor_line.min(line_count - 1);
            self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll());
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
        self.close_hover();
    }

    /// 整树重建后回注纵向滚动偏移（按当前 `max_scroll` 夹取，越界压回）。供
    /// 框架滚动快照/回注机制（`collect_scroll_offsets`/`apply_scroll_offset`）在 resize/reload
    /// 后保住 `Code` 的滚动位置，与 List/Tree/Table 的 `restore_scroll_offset` 同名同义。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.scroll_y = offset.clamp(0.0, self.max_scroll());
        self.close_hover();
    }

    // ===== 纵向滚动条拖拽（与 TextArea/RichEditor 同族的按下-拖动-抬起链） =====

    /// 滚动条几何 `(track_x, track_w, track_top, track_h, thumb_h, thumb_y)`；
    /// 内容未溢出（无滚动条）时返回 `None`。与 `render` 末尾的滑块绘制段严格同口径
    /// （bar_w=8、滑块最低高 24、按 `scroll_y/max_scroll` 比例落位）。
    fn scrollbar_geom(&self) -> Option<(f32, f32, f32, f32, f32, f32)> {
        let ch = self.content_height();
        if ch <= self.height || self.height <= 0.0 {
            return None;
        }
        let track_h = self.height;
        let thumb_h = (self.height / ch * track_h).max(24.0);
        let max_s = self.max_scroll();
        let t = if max_s > 0.0 { self.scroll_y / max_s } else { 0.0 };
        let thumb_y = self.y + (track_h - thumb_h) * t;
        let bar_w = 8.0;
        Some((self.x + self.width - bar_w - 1.0, bar_w, self.y, track_h, thumb_h, thumb_y))
    }

    /// 按下点是否命中滚动条滑块（x 向 ±3px 容差、y 向滑块段，与 RichEditor 同法）。
    /// 几何只用组件自身字段，无需 render 上下文——Tab/Splitter 页内桥（无 render）同样可用。
    pub fn scrollbar_thumb_hit(&self, x: f32, y: f32) -> bool {
        if let Some((sx, sw, _, _, th, ty)) = self.scrollbar_geom() {
            x >= sx - 3.0 && x <= sx + sw + 3.0 && y >= ty && y <= ty + th
        } else {
            false
        }
    }

    /// 起拖滚动条滑块：记录按下点与滑块顶部的偏移（1:1 直接落位，Code 无滚动动画）。
    pub fn begin_scrollbar_drag(&mut self, y: f32) {
        if let Some((_, _, _, _, _, ty)) = self.scrollbar_geom() {
            self.is_scrollbar_dragging = true;
            self.scrollbar_drag_offset = y - ty;
        }
    }

    /// 拖拽续传：把鼠标 y 按滑块在轨道上的比例映射为 `scroll_y`（1:1 直接落位）。
    pub fn scroll_from_drag(&mut self, y: f32) {
        if let Some((_, _, track_top, track_h, thumb_h, _)) = self.scrollbar_geom() {
            let max_scroll = self.max_scroll();
            let denom = (track_h - thumb_h).max(1.0);
            let ratio = ((y - track_top - self.scrollbar_drag_offset) / denom).clamp(0.0, 1.0);
            self.scroll_y = ratio * max_scroll;
            self.close_hover();
        }
    }

    /// 结束滚动条拖拽；返回是否确有进行中的拖拽需收尾（调用方据此标脏/清拖拽目标）。
    pub fn end_scrollbar_drag(&mut self) -> bool {
        let was = self.is_scrollbar_dragging;
        self.is_scrollbar_dragging = false;
        was
    }

    // ===== Phase 3：编辑能力（光标 / 增删改），仅在 `!readonly` 且聚焦时生效 =====

    /// 设置聚焦态（由点击/失焦路由调用）。失焦即收起代码提示浮层。
    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
        if !focused {
            self.close_completion();
            self.close_hover();
        }
    }

    /// 文本按 `\n` 拆为可拥有所有权的行向量。
    fn owned_lines(&self) -> Vec<String> {
        self.text.split('\n').map(|s| s.to_string()).collect()
    }

    /// 由行向量重组全文；仅在文本确有变化时记录撤销快照。
    fn set_lines(&mut self, lines: Vec<String>) {
        let joined = lines.join("\n");
        if joined == self.text {
            return;
        }
        if !self.history_lock {
            self.push_history();
        }
        self.text = joined;
    }

    /// 当前编辑状态快照（撤销/重做单位）。
    fn snapshot(&self) -> CodeSnapshot {
        CodeSnapshot {
            text: self.text.clone(),
            cursor_line: self.cursor_line,
            cursor_col: self.cursor_col,
            sel_start: self.sel_start,
            sel_end: self.sel_end,
        }
    }

    /// 把编辑前状态压入撤销栈并清空重做栈；上限 256 条防止无界增长。
    fn push_history(&mut self) {
        if self.history_lock {
            return;
        }
        self.undo_stack.push(self.snapshot());
        if self.undo_stack.len() > 256 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    /// 开启一次原子编辑：先记编辑前快照，期间禁止中间步骤重复入栈
    /// （如「替换选区 + 插入新文本」应只对应一次 Ctrl+Z）。
    fn begin_atomic_edit(&mut self) {
        if !self.history_lock {
            self.push_history();
            self.history_lock = true;
        }
    }

    fn end_atomic_edit(&mut self) {
        self.history_lock = false;
    }

    fn restore_snapshot(&mut self, snap: CodeSnapshot) {
        self.text = snap.text;
        self.cursor_line = snap.cursor_line;
        self.cursor_col = snap.cursor_col;
        self.sel_start = snap.sel_start;
        self.sel_end = snap.sel_end;
        self.after_edit();
    }

    /// 撤销上一次编辑（Ctrl+Z）；返回是否发生了恢复。
    pub fn undo(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        let Some(prev) = self.undo_stack.pop() else { return false; };
        let cur = self.snapshot();
        self.redo_stack.push(cur);
        self.restore_snapshot(prev);
        true
    }

    /// 重做最近一次被撤销的编辑（Ctrl+Shift+Z）；返回是否发生了恢复。
    pub fn redo(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        let Some(next) = self.redo_stack.pop() else { return false; };
        let cur = self.snapshot();
        self.undo_stack.push(cur);
        self.restore_snapshot(next);
        true
    }

    /// 是否可撤销 / 可重做（供宿主工具栏或测试查询）。
    pub fn can_undo(&self) -> bool { !self.undo_stack.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo_stack.is_empty() }

    /// 清空撤销/重做历史（宿主切换到另一份文档时调用，避免跨文档撤销）。
    pub fn clear_history(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// 切换选中文本（或光标所在单词）的大小写：全大写转小写，否则转大写。
    /// 有选区时替换后保留选区高亮，便于再次按键来回切换；整次操作只占一条撤销记录。
    pub fn toggle_case(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        let had_selection = self.has_nonempty_selection();
        let (target, word_span) = if had_selection {
            (self.get_selected_text(), None)
        } else {
            let Some((lo, hi, word)) = self.word_at_cursor() else { return false; };
            (Some(word), Some((lo, hi)))
        };
        let Some(text) = target.filter(|s| !s.is_empty()) else { return false; };
        let has_alpha = text.chars().any(|c| c.is_alphabetic());
        if !has_alpha {
            return false;
        }
        let converted = if text == text.to_uppercase() && text != text.to_lowercase() {
            text.to_lowercase()
        } else {
            text.to_uppercase()
        };
        if converted == text {
            return false;
        }
        let sel_anchor = self.sel_ordered().map(|(s, _)| s);
        // 无选区时先把当前词设为选区，令 insert_str 走「替换选区」而非原地插入。
        if let Some((lo, hi)) = word_span {
            let cl = self.cursor_line;
            self.sel_start = Some((cl, lo));
            self.sel_end = Some((cl, hi));
        }
        self.begin_atomic_edit();
        self.insert_str(&converted);
        self.end_atomic_edit();
        if had_selection
            && let Some(s) = sel_anchor {
                // insert_str 已清掉旧选区且把光标移到替换文本末尾；恢复选区覆盖新文本。
                let (end_line, end_col) = (self.cursor_line, self.cursor_col);
                self.sel_start = Some(s);
                self.sel_end = Some((end_line, end_col));
            } else if let Some((lo, _)) = word_span {
                // 无选区：清掉临时选区并把光标停在替换后的词尾。
                self.clear_selection();
                self.cursor_col = lo + converted.chars().count();
            }
        self.after_edit();
        true
    }

    /// 光标所在连续词 `(起始列, 结束列, 文本)`（字母/数字/下划线），供 Ctrl+Shift+U 无选区时使用。
    fn word_at_cursor(&self) -> Option<(usize, usize, String)> {
        let lines = self.owned_lines();
        let line = lines.get(self.cursor_line)?;
        let chars: Vec<char> = line.chars().collect();
        let mut lo = self.cursor_col.min(chars.len());
        let mut hi = lo;
        while lo > 0 && Self::is_word_char(chars[lo - 1]) {
            lo -= 1;
        }
        while hi < chars.len() && Self::is_word_char(chars[hi]) {
            hi += 1;
        }
        if lo == hi {
            None
        } else {
            Some((lo, hi, chars[lo..hi].iter().collect()))
        }
    }

    /// 编辑后同步：高亮当前行 = 光标行，并滚动使光标可见。
    /// 任何编辑/光标移动都先收起提示浮层；后续仅由字符输入或 `Ctrl+Space` 重新打开。
    fn after_edit(&mut self) {
        self.current_line = self.cursor_line;
        self.ensure_cursor_visible();
        self.close_completion();
        self.close_hover();
    }

    // ===== 通用提示注入（框架只给数据入口，不内置任何业务/语言知识） =====

    /// 注入全局补全候选，注入顺序即候选优先级；传空列表即清空注入、恢复纯内置行为。
    /// 默认不注入 ⇒ 其他项目/未开启场景与旧版完全一致。
    pub fn set_completion_items<I: IntoIterator<Item = CodeHintEntry>>(&mut self, items: I) {
        self.completion_items = items.into_iter().filter(|e| !e.text.is_empty()).collect();
        self.close_completion();
        self.close_hover();
    }

    /// 注入「作用域.成员」候选（键为作用域名，查找时不区分大小写）。
    /// 光标前为 `db.table.` 一类作用域前缀时仅展示对应成员，不混入全局候选。
    pub fn set_member_completion_items<I, K, V>(&mut self, items: I)
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: IntoIterator<Item = CodeHintEntry>,
    {
        self.member_hints = items
            .into_iter()
            .map(|(k, v)| {
                (
                    k.into().to_ascii_lowercase(),
                    v.into_iter().filter(|e| !e.text.is_empty()).collect::<Vec<_>>(),
                )
            })
            .collect();
        self.close_completion();
    }

    /// 注入词 → 悬浮说明行（查找时不区分大小写）；仅 `code-hover-hints: true` 时展示。
    pub fn set_hover_hints<I, K, V>(&mut self, hints: I)
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: IntoIterator,
        V::Item: Into<String>,
    {
        self.hover_hints = hints
            .into_iter()
            .map(|(k, v)| {
                (
                    k.into().to_ascii_lowercase(),
                    v.into_iter().map(Into::into).collect::<Vec<String>>(),
                )
            })
            .collect();
        self.close_hover();
    }

    /// 收起悬浮说明卡（同步复位卡片内容滚动偏移与缓存矩形）。
    pub fn close_hover(&mut self) {
        self.hover = None;
        self.hover_scroll = 0.0;
        self.hover_card_rect.set(None);
    }

    /// 悬浮说明卡是否可见（供测试与宿主查询）。
    pub fn is_hover_open(&self) -> bool {
        self.hover.is_some()
    }

    /// 悬浮说明能力是否已启用且注入了数据（宿主遍历时的快速门）。
    pub fn hover_hints_active(&self) -> bool {
        self.hover_hints_enabled && !self.hover_hints.is_empty()
    }

    /// 悬浮说明卡当前快照 `(词, 说明行)`（供测试与宿主查询）。
    pub fn hover_snapshot(&self) -> Option<(String, Vec<String>)> {
        self.hover.as_ref().map(|h| (h.word.clone(), h.lines.clone()))
    }

    /// 悬浮说明卡最近一次渲染的屏幕矩形 `(x, y, w, h)`（供宿主叠加层命中判定；
    /// 未显示或尚未渲染时为 `None`）。
    pub fn hover_card_rect(&self) -> Option<(f32, f32, f32, f32)> {
        self.hover_card_rect.get()
    }

    /// 按鼠标位置只读取词并展示注入的悬浮说明；不改动真实光标。
    /// 返回是否发生「显示 / 换词 / 收起」跃变（宿主据此标脏）。
    pub fn handle_hover(&mut self, x: f32, y: f32) -> bool {
        let next = self.hover_entry_at(x, y);
        if next == self.hover {
            return false;
        }
        self.hover = next;
        // 换词 / 收起跃变时复位卡片内容滚动偏移：新卡从顶部展示。
        self.hover_scroll = 0.0;
        true
    }

    /// 悬浮说明卡行高（与 [`Self::render_hover`] 同口径：字号 +5，下限 14）。
    fn hover_row_h(&self) -> f32 {
        (self.font_size + 5.0).max(14.0)
    }

    /// 滚轮滚动悬浮说明卡：指针在卡内且说明行数超出可视行数时**消费**增量（恒返回
    /// `true`，含滚到边界后——避免冒泡给编辑器 `scroll_by` 把悬浮卡收掉），外层不得
    /// 再转发编辑器滚动。`delta` 语义与 [`Self::scroll_by`] 一致：正值 = 内容向上滚。
    pub fn hover_wheel_scroll(&mut self, x: f32, y: f32, delta: f32) -> bool {
        let Some(h) = self.hover.as_ref() else { return false };
        let Some((cx, cy, cw, ch)) = self.hover_card_rect.get() else { return false };
        if x < cx || x > cx + cw || y < cy || y > cy + ch {
            return false;
        }
        let row_h = self.hover_row_h();
        let list_h = ch - 8.0;
        let content_h = h.lines.len() as f32 * row_h;
        if content_h <= list_h + 0.5 {
            return false;
        }
        let max_off = (content_h - list_h).max(0.0);
        self.hover_scroll = (self.hover_scroll + delta).clamp(0.0, max_off);
        true
    }

    // ===== 代码提示 / 自动补全 =====

    /// 收起代码提示浮层。
    pub fn close_completion(&mut self) {
        self.completion = None;
    }

    /// 当前提示浮层是否可见（供测试与宿主查询）。
    pub fn is_completion_open(&self) -> bool {
        self.completion.is_some()
    }

    /// 当前提示候选与高亮下标（只读快照，供测试与宿主查询）。
    pub fn completion_snapshot(&self) -> Option<(Vec<String>, usize)> {
        self.completion.as_ref().map(|s| (
            s.items.iter().map(|e| e.text.clone()).collect(),
            s.selected,
        ))
    }

    /// 当前语言对应的静态候选词表（关键字 / 属性 / 字面量）。
    fn static_candidates(&self) -> &'static [&'static str] {
        match self.lang {
            CodeLang::Rust => RUST_KEYWORDS,
            CodeLang::Ui => UI_ATTR_KEYWORDS,
            CodeLang::Toml => TOML_KEYWORDS,
            CodeLang::Json => JSON_KEYWORDS,
            CodeLang::CCpp => C_KEYWORDS,
            CodeLang::Sql => &[],
            CodeLang::Plain => &[],
        }
    }

    /// 当前语言对应的类型候选词表。
    fn type_candidates(&self) -> &'static [&'static str] {
        match self.lang {
            CodeLang::Rust => RUST_TYPES,
            CodeLang::Ui => UI_TYPES,
            CodeLang::Toml => &[],
            CodeLang::Json => &[],
            CodeLang::CCpp => C_TYPES,
            CodeLang::Sql => &[],
            CodeLang::Plain => &[],
        }
    }

    /// 从当前文档中收集标识符（自后向前，最近输入的优先），与静态表一同作为补全源。
    fn document_identifiers(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for line in self.text.lines().rev() {
            let mut word = String::new();
            for c in line.chars().chain(std::iter::once(' ')) {
                if Self::is_word_char(c) {
                    word.push(c);
                } else {
                    if word.len() >= 2 && !word.chars().all(|x| x.is_ascii_digit()) && seen.insert(word.clone()) {
                        out.push(std::mem::take(&mut word));
                    } else {
                        word.clear();
                    }
                }
            }
            if out.len() >= 48 {
                break;
            }
        }
        out
    }

    /// 生成候选文本：注入候选（按注入顺序）→ 关键字/属性 → 当前文档标识符 → 类型。
    /// 按前缀不区分大小写过滤、去重，上限 12 条，兼顾浮层展示与上下键遍历。
    pub fn completion_candidates(&self, prefix: &str) -> Vec<String> {
        self.completion_entries_for(None, prefix)
            .into_iter()
            .map(|e| e.text)
            .collect()
    }

    /// 带说明行的通用候选生成；`scope` 为 `Some` 时仅取该作用域的成员候选。
    fn completion_entries_for(&self, scope: Option<&str>, prefix: &str) -> Vec<CodeHintEntry> {
        let needle = prefix.to_ascii_lowercase();
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        let mut push = |s: &str, detail: &[String]| {
            // 排除正在输入的前缀自身（否则按 Enter 等于没补全）。
            if !prefix.is_empty() && s.eq_ignore_ascii_case(prefix) {
                return;
            }
            let key = s.to_ascii_lowercase();
            if !needle.is_empty() && !key.starts_with(&needle) {
                return;
            }
            if seen.insert(key) {
                items.push(CodeHintEntry { text: s.to_string(), detail: detail.to_vec() });
            }
        };
        if let Some(scope) = scope {
            let full = scope.to_ascii_lowercase();
            let last = full.rsplit('.').next().unwrap_or("").to_string();
            let entries = self.member_hints.get(&full).or_else(|| self.member_hints.get(&last));
            if let Some(entries) = entries {
                for e in entries {
                    push(&e.text, &e.detail);
                }
            }
            items.truncate(12);
            return items;
        }
        for e in &self.completion_items {
            push(&e.text, &e.detail);
        }
        for s in self.static_candidates() {
            push(s, &[]);
        }
        for s in self.document_identifiers() {
            push(&s, &[]);
        }
        for s in self.type_candidates() {
            push(s, &[]);
        }
        items.truncate(12);
        items
    }

    /// 光标左侧当前正在输入的标识符前缀；光标前不是词字符时返回 `None`。
    fn current_word_prefix(&self) -> Option<String> {
        let lines = self.owned_lines();
        let line = lines.get(self.cursor_line)?;
        let chars: Vec<char> = line.chars().collect();
        let col = self.cursor_col.min(chars.len());
        let mut start = col;
        while start > 0 && Self::is_word_char(chars[start - 1]) {
            start -= 1;
        }
        if start == col {
            None
        } else {
            Some(chars[start..col].iter().collect())
        }
    }

    /// 光标前若是 `scope.` 形式，返回 `(作用域, 点号后已输入的前缀)`。
    /// 作用域可以是带点的复合名（如 `db.table`），查找时优先全名、再回退最后一段。
    fn current_member_scope(&self) -> Option<(String, String)> {
        let lines = self.owned_lines();
        let line = lines.get(self.cursor_line)?;
        let chars: Vec<char> = line.chars().collect();
        let col = self.cursor_col.min(chars.len());
        let mut start = col;
        while start > 0 && Self::is_word_char(chars[start - 1]) {
            start -= 1;
        }
        if start == 0 || chars[start - 1] != '.' {
            return None;
        }
        let mut scope_start = start - 1;
        while scope_start > 0 && (Self::is_word_char(chars[scope_start - 1]) || chars[scope_start - 1] == '.') {
            scope_start -= 1;
        }
        let scope: String = chars[scope_start..start - 1].iter().collect();
        let prefix: String = chars[start..col].iter().collect();
        if scope.is_empty() {
            None
        } else {
            Some((scope, prefix))
        }
    }

    /// 输入字符后自动刷新提示：标识符词尾或注入了成员候选时的 `xxx.` 之后生成候选。
    fn refresh_completion(&mut self) {
        self.close_completion();
        self.close_hover();
        if !self.completion_enabled || self.readonly {
            return;
        }
        let scope_prefix = self.current_member_scope();
        let prefix = match &scope_prefix {
            Some((_, p)) => p.clone(),
            None => match self.current_word_prefix() {
                Some(p) => p,
                None => return,
            },
        };
        if !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_digit()) {
            return;
        }
        let scope = scope_prefix.as_ref().map(|(s, _)| s.as_str());
        let items = self.completion_entries_for(scope, &prefix);
        if !items.is_empty() {
            self.completion = Some(CompletionState { prefix, items, selected: 0 });
        }
    }

    /// 显式唤出提示（`Ctrl+Space`）：即使前缀为空也展示当前语言的首批候选。
    pub fn trigger_completion(&mut self) -> bool {
        if !self.completion_enabled || self.readonly {
            return false;
        }
        self.close_hover();
        let scope = self.current_member_scope().map(|(s, _)| s);
        let prefix = self.current_word_prefix().unwrap_or_default();
        let items = self.completion_entries_for(scope.as_deref(), &prefix);
        if items.is_empty() {
            self.close_completion();
            return false;
        }
        self.completion = Some(CompletionState { prefix, items, selected: 0 });
        true
    }

    /// 移动提示浮层高亮项；`delta` 为 ±1，循环取模。
    pub fn move_completion_selection(&mut self, delta: i32) -> bool {
        let Some(st) = self.completion.as_mut() else { return false };
        if st.items.is_empty() {
            return false;
        }
        let len = st.items.len() as i32;
        st.selected = (st.selected as i32 + delta).rem_euclid(len) as usize;
        true
    }

    /// 接受当前高亮候选：回滚并替换正在输入的前缀，随后收起浮层。
    pub fn accept_completion(&mut self) -> bool {
        let Some((item, prefix_len)) = self.completion.as_ref()
            .and_then(|st| st.items.get(st.selected).map(|e| (e.text.clone(), st.prefix.chars().count())))
        else { return false };
        self.close_completion();
        // insert_str 为「在光标处插入、保留光标后原文」，故先逐字符删掉正在输入的前缀再插入候选。
        for _ in 0..prefix_len {
            if !self.backspace() {
                break;
            }
        }
        self.insert_str(&item);
        self.close_completion();
        true
    }

    /// 在光标处绘制代码提示浮层（内容裁剪之外、最顶层）。空间不足时自动向上翻转。
    /// 候选可携带一行说明（`detail[0]`），以次要灰度尾列展示。
    /// 补全 / 悬浮说明浮层配色：按当前 Code 背景明暗自适应，浅色主题下不再出现
    /// 「深色底 + 深色字」的不可读组合；框架不绑定任何业务语义或固定主题名。
    fn popup_palette(&self) -> (Color, Color, Color, Color, Color, Color) {
        let lum = (self.bg.red as f32 * 0.299 + self.bg.green as f32 * 0.587 + self.bg.blue as f32 * 0.114) / 255.0;
        if lum >= 0.5 {
            (
                Color::rgb(203, 213, 225), // border
                Color::rgb(255, 255, 255), // bg
                Color::rgb(219, 234, 254), // selected bg
                self.fg,                   // fg
                Color::rgb(100, 116, 139), // muted
                self.fg,                   // selected fg
            )
        } else {
            (
                Color::rgb(96, 120, 152),
                Color::rgb(34, 38, 46),
                Color::rgb(52, 92, 142),
                self.fg,
                Color::rgb(160, 172, 188),
                Color::rgb(255, 255, 255),
            )
        }
    }

    fn render_completion(&self, render: &mut dyn Render, lh: f32, content_x: f32) {
        let Some(st) = self.completion.as_ref() else { return };
        if st.items.is_empty() || !self.completion_enabled {
            return;
        }
        let font = Font::new(self.font_family.clone(), self.font_size);
        let row_h = lh.max(18.0);
        let max_visible = 8usize;
        let visible = st.items.len().min(max_visible);
        let offset = if st.selected >= max_visible { st.selected - max_visible + 1 } else { 0 };
        let max_text_w = st.items[offset..offset + visible].iter().map(|e| {
            let w = render.get_text_width_font(&e.text, self.font_size, &self.font_family, false, false);
            match e.detail.first() {
                Some(d) if !d.is_empty() => w + 12.0
                    + render.get_text_width_font(d, self.font_size, &self.font_family, false, false),
                _ => w,
            }
        }).fold(0.0_f32, f32::max);
        let popup_w = (max_text_w + 24.0).clamp(140.0, (self.width - 16.0).max(140.0));
        let popup_h = visible as f32 * row_h + 8.0;
        let anchor_y = self.y + self.cursor_line as f32 * lh - self.scroll_y;
        let mut top = anchor_y + lh;
        if top + popup_h > self.y + self.height {
            top = (anchor_y - popup_h).max(self.y + 2.0);
        }
        let left = (content_x + 4.0)
            .min(self.x + self.width - popup_w - 2.0)
            .max(self.x + 2.0);
        // 1px 边框 + 与编辑区明暗一致的浮层底，避免浅色主题「深底深字」不可读。
        let (border, bg, sel_bg, fg, muted, sel_fg) = self.popup_palette();
        Self::draw_rect(render, left - 1.0, top - 1.0, popup_w + 2.0, popup_h + 2.0, border);
        Self::draw_rect(render, left, top, popup_w, popup_h, bg);
        for i in 0..visible {
            let idx = offset + i;
            let entry = &st.items[idx];
            let row_top = top + 4.0 + i as f32 * row_h;
            if idx == st.selected {
                Self::draw_rect(render, left + 2.0, row_top, popup_w - 4.0, row_h, sel_bg);
            }
            let baseline = row_top + (row_h - self.font_size) * 0.5;
            let color = if idx == st.selected { sel_fg } else { fg };
            Self::draw_text(render, left + 10.0, baseline, &entry.text, &font, color);
            if let Some(detail) = entry.detail.first()
                && !detail.is_empty() {
                    let text_w = render.get_text_width_font(&entry.text, self.font_size, &self.font_family, false, false);
                    let dx = left + 10.0 + text_w + 12.0;
                    let avail = (left + popup_w - 8.0 - dx).max(0.0);
                    if avail > 12.0 {
                        let short = self.truncate_to_width(render, detail, avail);
                        Self::draw_text(render, dx, baseline, &short, &font, muted);
                    }
                }
        }
    }

    /// 只读取词查注入的悬浮说明，不改动真实光标；命中词变化时返回新的悬浮卡状态。
    fn hover_entry_at(&self, x: f32, y: f32) -> Option<CodeHoverState> {
        if !self.hover_hints_enabled
            || self.hover_hints.is_empty()
            || self.is_completion_open()
            || self.is_dragging
            || self.is_scrollbar_dragging
        {
            return None;
        }
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        let (line, col) = self.caret_at_cached(x, y)?;
        let lines = self.owned_lines();
        let row = self.expand_tabs(lines.get(line)?);
        let chars: Vec<char> = row.chars().collect();
        let mut start = col.min(chars.len());
        while start > 0 && Self::is_word_char(chars[start - 1]) {
            start -= 1;
        }
        let mut end = start;
        while end < chars.len() && Self::is_word_char(chars[end]) {
            end += 1;
        }
        if start == end {
            return None;
        }
        let word: String = chars[start..end].iter().collect();
        let key = word.to_ascii_lowercase();
        let detail = self.hover_hints.get(&key)?.clone();
        if detail.is_empty() {
            return None;
        }
        Some(CodeHoverState { word: key, line, lines: detail })
    }

    /// 在悬浮词所在行下方绘制注入的说明卡（内容裁剪之外；空间不足向上翻转）。
    /// 说明行数超出可视行数时卡片定高并绘制迷你滚动条，滚轮经
    /// [`Self::hover_wheel_scroll`] 滚动内容（`hover_scroll` 偏移）。
    fn render_hover(&self, render: &mut dyn Render, lh: f32, content_x: f32) {
        self.hover_card_rect.set(None);
        let Some(h) = self.hover.as_ref() else { return };
        if !self.hover_hints_enabled || self.is_completion_open() {
            return;
        }
        let font = Font::new(self.font_family.clone(), self.font_size);
        // 悬浮说明用比代码行更紧凑的行距，给有限的编辑区腾出更多可读列信息。
        let row_h = self.hover_row_h();
        let max_w = (self.width - 32.0).max(120.0);
        let anchor_y = self.y + h.line as f32 * lh - self.scroll_y;
        let below = anchor_y + lh;
        let bottom = self.y + self.height - 2.0;
        // 优先放悬浮行下方；下方不足则向上翻转，并按可用高度裁可视行数，避免卡片被编辑区裁切。
        let (top, avail) = if bottom - below >= 100.0 || bottom - below >= anchor_y - self.y {
            (below, bottom - below)
        } else {
            (self.y + 2.0, (anchor_y - self.y - 2.0).max(0.0))
        };
        let max_lines = ((avail - 8.0) / row_h).floor().clamp(1.0, 10.0) as usize;
        // 内容溢出：卡片定高为可视行数（滚轮滚动内容，高度不随偏移抖动），右侧留滚动条车道。
        let overflow = h.lines.len() > max_lines;
        let bar_lane = if overflow { 8.0 } else { 0.0 };
        let start = if overflow {
            ((self.hover_scroll / row_h).floor() as usize).min(h.lines.len() - 1)
        } else {
            0
        };
        let shown: Vec<String> = h.lines.iter().skip(start).take(max_lines)
            .map(|s| self.truncate_to_width(render, s, max_w))
            .collect();
        if shown.is_empty() {
            return;
        }
        let card_w = (shown.iter()
            .map(|s| render.get_text_width_font(s, self.font_size, &self.font_family, false, false))
            .fold(0.0_f32, f32::max) + 20.0 + bar_lane)
            .clamp(140.0, (self.width - 8.0).max(140.0));
        let card_h = if overflow {
            max_lines as f32 * row_h + 8.0
        } else {
            shown.len() as f32 * row_h + 8.0
        };
        let top = top.min(bottom - card_h).max(self.y + 2.0);
        let left = (content_x + 4.0)
            .min(self.x + self.width - card_w - 2.0)
            .max(self.x + 2.0);
        let (border, bg, _sel_bg, fg, muted, _sel_fg) = self.popup_palette();
        Self::draw_rect(render, left - 1.0, top - 1.0, card_w + 2.0, card_h + 2.0, border);
        Self::draw_rect(render, left, top, card_w, card_h, bg);
        for (i, line) in shown.iter().enumerate() {
            let row_top = top + 4.0 + i as f32 * row_h;
            let baseline = row_top + (row_h - self.font_size) * 0.5;
            let color = if i == 0 { fg } else { muted };
            Self::draw_text(render, left + 10.0, baseline, line, &font, color);
        }
        if overflow {
            // 迷你滚动条：轨道贴卡右内缘，滑块按可视/内容行数比例落位（最低 16px）。
            let content_h = h.lines.len() as f32 * row_h;
            let list_h = card_h - 8.0;
            let track_x = left + card_w - 6.0;
            let track_y = top + 4.0;
            let thumb_h = (list_h * list_h / content_h).clamp(16.0, list_h);
            let t = if content_h > list_h { self.hover_scroll / (content_h - list_h) } else { 0.0 };
            let thumb_y = track_y + (list_h - thumb_h) * t.clamp(0.0, 1.0);
            Self::draw_rect(render, track_x, track_y, 3.0, list_h, border);
            Self::draw_rect(render, track_x, thumb_y, 3.0, thumb_h, muted);
        }
        self.hover_card_rect.set(Some((left, top, card_w, card_h)));
    }

    /// 按字体真实测宽截断单行，防止悬浮/补全说明溢出浮层。
    fn truncate_to_width(&self, render: &mut dyn Render, s: &str, max_w: f32) -> String {
        if s.is_empty() {
            return String::new();
        }
        if render.get_text_width_font(s, self.font_size, &self.font_family, false, false) <= max_w {
            return s.to_string();
        }
        let mut out = String::new();
        for c in s.chars() {
            let next = format!("{}{}…", out, c);
            if render.get_text_width_font(&next, self.font_size, &self.font_family, false, false) > max_w {
                break;
            }
            out.push(c);
        }
        if out.is_empty() {
            "…".to_string()
        } else {
            format!("{}…", out)
        }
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

    ///  供宿主命令式滚动使当前光标行可见（成员跳转 / 跳首个问题）——外部改了
    /// `cursor_line` 后调此即把该行滚入视口。公开的 `ensure_cursor_visible` 薄封装。
    pub fn reveal_cursor(&mut self) {
        self.current_line = self.cursor_line;
        self.ensure_cursor_visible();
    }

    /// 把视图滚到底的公开运行期入口（无需 `render`）。`Code` 内容高按逻辑行
    /// 数算（无软换行），`max_scroll()` 不依赖 render 即精确，故直接落到底。
    pub fn scroll_to_end(&mut self) {
        self.scroll_y = self.max_scroll();
    }

    /// 把视图滚到光标可见的公开运行期入口（无需 `render`），委托 [`Code::reveal_cursor`]。
    pub fn scroll_to_cursor(&mut self) {
        self.reveal_cursor();
    }

    /// 在光标处插入一个字符（有非空选区先替换选区）。
    pub fn insert_char(&mut self, c: char) {
        if self.readonly {
            return;
        }
        self.begin_atomic_edit();
        if self.has_nonempty_selection() {
            self.delete_selection();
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
        self.end_atomic_edit();
        // 字符输入自动唤出/更新补全；非词字符（空格/标点/换行）保持收起。
        // 例外：注入了成员候选时输入 `.` 也要立刻展示 `作用域.` 成员。
        if Self::is_word_char(c) || (c == '.' && !self.member_hints.is_empty()) {
            self.refresh_completion();
        }
    }

    /// 在光标处插入换行（有非空选区先替换选区）。
    pub fn insert_newline(&mut self) {
        if self.readonly {
            return;
        }
        self.begin_atomic_edit();
        if self.has_nonempty_selection() {
            self.delete_selection();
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
        self.end_atomic_edit();
    }

    /// 退格：先删选区；否则删光标前一个字符，或合并到上一行末尾。返回是否发生变化。
    pub fn backspace(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        if self.has_nonempty_selection() {
            return self.delete_selection();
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

    /// 前向删除：先删选区；否则删光标后一个字符，或把下一行并入当前行。返回是否发生变化。
    pub fn delete_forward(&mut self) -> bool {
        if self.readonly {
            return false;
        }
        if self.has_nonempty_selection() {
            return self.delete_selection();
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

    /// 光标移动（方向键 / Home / End）。移动前收起选区。返回是否处理。
    pub fn move_cursor(&mut self, key: &str) -> bool {
        self.clear_selection();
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
            // smart Home：先到首个非空白列，再按回列 0（光标已在缩进列则切换）。
            "Home" => {
                let ind = first_non_blank_col(&lines[cur_line]);
                self.cursor_col = if self.cursor_col == ind { 0 } else { ind };
            }
            "End" => self.cursor_col = lines[cur_line].chars().count(),
            _ => return false,
        }
        self.after_edit();
        true
    }

    /// 处理命名按键（Backspace/Delete/Enter/Tab/方向键/Home/End）。返回是否处理。
    /// 可打印字符经 `handle_char_input` → `insert_char` 单独到达，与此路径互斥。
    pub fn handle_key(&mut self, key: &str) -> bool {
        // 提示浮层展开时优先截获选择/确认/取消键，避免误换行或插入缩进。
        if self.completion.is_some() {
            match key {
                "Escape" => {
                    self.close_completion();
                    return true;
                }
                "ArrowDown" => return self.move_completion_selection(1),
                "ArrowUp" => return self.move_completion_selection(-1),
                "Enter" | "Tab" => return self.accept_completion(),
                _ => {}
            }
        }
        // Ctrl+Space 在中文 Windows 下常被输入法热键吞掉，Ctrl+J 作为无冲突备用手动唤出键；
        // Ctrl+字母组合在事件层规范为小写（"Ctrl+j"），故此处忽略大小写匹配。
        if key == "Ctrl+Space" || key.eq_ignore_ascii_case("Ctrl+J") {
            return self.trigger_completion();
        }
        // 全选/复制在只读态同样可用（便于复制只读代码/日志）。
        match key {
            "Ctrl+a" => {
                self.select_all();
                return true;
            }
            "Ctrl+c" => {
                let t = self
                    .get_selected_text()
                    .unwrap_or_else(|| self.owned_lines().get(self.cursor_line).cloned().unwrap_or_default());
                if !t.is_empty() {
                    crate::platform::clipboard_put(&t);
                }
                return true;
            }
            _ => {}
        }
        if self.readonly {
            return false;
        }
        match key {
            "Ctrl+z" => self.undo(),
            "Ctrl+Shift+z" | "Ctrl+y" => self.redo(),
            "Ctrl+Shift+u" => self.toggle_case(),
            "Ctrl+x" => {
                if let Some(t) = self.get_selected_text() {
                    crate::platform::clipboard_put(&t);
                    self.delete_selection();
                    true
                } else {
                    false
                }
            }
            "Ctrl+v" => {
                if let Some(t) = crate::platform::clipboard_get() {
                    self.insert_str(&t);
                    true
                } else {
                    false
                }
            }
            "Backspace" => self.backspace(),
            "Delete" => self.delete_forward(),
            "Enter" => {
                self.insert_newline();
                true
            }
            "Tab" => {
                self.begin_atomic_edit();
                for _ in 0..self.tab_size {
                    self.insert_char(' ');
                }
                self.end_atomic_edit();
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

    /// 双击选词的字符类：标识符（字母/数字/下划线）整体成词，其余按单字符/标点处理。
    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    /// 双击选整行并落光标：选区 `[行首, 行尾)`（不含换行符），光标停到行尾，返回选中文本。
    /// 双击空行时只定位光标、清空选区。仅在 `double_click_selects_line` 为真时由双击链调用。
    fn select_line_at_pos(&mut self, pos: (usize, usize)) -> Option<String> {
        let lines = self.owned_lines();
        let line = lines.get(pos.0)?;
        let len = line.chars().count();
        self.cursor_line = pos.0;
        self.current_line = pos.0;
        self.is_dragging = false;
        if len == 0 {
            self.cursor_col = 0;
            self.clear_selection();
            return None;
        }
        self.cursor_col = len;
        self.sel_start = Some((pos.0, 0));
        self.sel_end = Some((pos.0, len));
        self.get_selected_text().filter(|s| !s.is_empty())
    }

    /// 双击选词并落光标：光标停到词尾，选区 `[词首, 词尾)`，返回选中文本。
    /// 双击空白行或行尾时只把光标定位到点击处、清空选区，不误选 neighboring 词。
    /// `double_click_selects_line` 为真时改为整行选中（SQL 编辑器等「双击一行即执行」场景）。
    fn select_word_at_pos(&mut self, pos: (usize, usize)) -> Option<String> {
        if self.double_click_selects_line {
            return self.select_line_at_pos(pos);
        }
        let lines = self.owned_lines();
        let line = lines.get(pos.0)?;
        let chars: Vec<char> = line.chars().collect();
        let col = pos.1.min(chars.len());
        // 点击落在字符右半或行尾时，优先取左侧字符（IDE 语义：落在 "foo|bar" 边界且 col 指向右侧首字符时选右侧词）。
        let anchor = if col < chars.len() { col } else { col.saturating_sub(1) };
        let (start, end) = if chars.get(anchor).is_some_and(|c| Self::is_word_char(*c)) {
            let mut s = anchor;
            while s > 0 && Self::is_word_char(chars[s - 1]) {
                s -= 1;
            }
            let mut e = anchor + 1;
            while e < chars.len() && Self::is_word_char(chars[e]) {
                e += 1;
            }
            (s, e)
        } else if col < chars.len() {
            (col, col + 1)
        } else {
            (col, col)
        };
        self.cursor_line = pos.0;
        self.cursor_col = end;
        self.current_line = pos.0;
        self.is_dragging = false;
        if start == end {
            self.clear_selection();
            None
        } else {
            self.sel_start = Some((pos.0, start));
            self.sel_end = Some((pos.0, end));
            self.get_selected_text().filter(|s| !s.is_empty())
        }
    }

    /// 双击选词（带 render 几何，坐标口径与 `set_cursor_from_click` 一致）。
    pub fn select_word_at(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Option<String> {
        self.set_cursor_from_click(x, y, render);
        let pos = (self.cursor_line, self.cursor_col);
        self.select_word_at_pos(pos)
    }

    /// 双击选词（无 render 宿主桥，坐标口径与 `caret_at_cached` 一致）。
    pub fn select_word_at_cached(&mut self, x: f32, y: f32) -> Option<String> {
        let pos = self.caret_at_cached(x, y)?;
        self.select_word_at_pos(pos)
    }

    // ===== 外部程序化定位（查找跳转等）：按整文档字节偏移落光标并滚动，供 with_widget_by_id 调用 =====

    /// 把整文档字节偏移折算为 `(行, 字符列)`（行/列均 0 基，列按字符计，与编辑器内部光标口径一致）。
    /// 越界夹到文档长度、向前吸附到字符边界，避免非边界位置 panic。纯换算，可单测。
    fn byte_to_pos(text: &str, byte: usize) -> (usize, usize) {
        let mut b = byte.min(text.len());
        while b > 0 && !text.is_char_boundary(b) {
            b -= 1;
        }
        let before = &text[..b];
        let line = before.matches('\n').count();
        let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col = before[line_start..].chars().count();
        (line, col)
    }

    /// 将光标定位到整文档字节偏移 `byte_offset` 处：清选区、同步当前行高亮、把所在行滚入可视区。
    /// 仅移动视图，**不改文本、不触发 `@input`**（编辑回写仍走 `@input→model` 唯一链路）。
    /// 当前行高亮即时可见；光标竖线另需聚焦且可编辑态才绘制（见渲染）。
    pub fn cursor_to(&mut self, byte_offset: usize) {
        let (line, col) = Self::byte_to_pos(&self.text, byte_offset);
        self.cursor_line = line;
        self.cursor_col = col;
        self.current_line = line;
        self.clear_selection();
        self.ensure_cursor_visible();
    }

    /// 定位并选中 `[byte_start, byte_end)` 命中区间：光标落到起点、高亮该区间、滚动可见。
    /// 选区高亮与当前行高亮均**不依赖焦点**，故查找浮条持有焦点时编辑器里仍能看到命中位置；
    /// 起止相同则退化为 `cursor_to`（只落光标不高亮）。同样不改文本、不触发 `@input`。
    pub fn reveal_range(&mut self, byte_start: usize, byte_end: usize) {
        let s = Self::byte_to_pos(&self.text, byte_start);
        let e = Self::byte_to_pos(&self.text, byte_end);
        self.cursor_line = s.0;
        self.cursor_col = s.1;
        self.current_line = s.0;
        if s == e {
            self.clear_selection();
        } else {
            self.sel_start = Some(s);
            self.sel_end = Some(e);
        }
        self.ensure_cursor_visible();
    }

    ///  代码折叠：切换某锚点行的折叠态（该锚点为 [`foldable_regions`] 给出的块起始行时有效）。
    /// 折叠状态模型即 `collapsed` 集合；渲染折叠布局与光标几何联动属后续实机验证项。
    pub fn toggle_fold(&mut self, line: usize) {
        if self.collapsed.contains(&line) {
            self.collapsed.remove(&line);
        } else {
            self.collapsed.insert(line);
        }
    }

    ///  折叠/展开光标所在（或最内层包含光标）的花括号块：按 [`foldable_regions`]
    /// 反查包含 `cursor_line` 的最深锚点后切换其折叠态（`toggle_fold` 同一状态模型）。
    /// 光标不在任何跨行块内返回 `false`（调用方可回显提示）。供宿主 UI 命令式触发。
    pub fn toggle_fold_at_cursor(&mut self) -> bool {
        let regions = foldable_regions(&self.owned_lines());
        // 最内层 = 锚点行最大且仍 ≤ 光标行的包含区间（嵌套时先折叠最里层，IDEA 同口径）。
        let anchor = regions
            .iter()
            .filter(|(a, b)| *a <= self.cursor_line && self.cursor_line <= *b)
            .map(|(a, _)| *a)
            .max();
        match anchor {
            Some(a) => {
                self.toggle_fold(a);
                true
            }
            None => false,
        }
    }

    ///  诊断回显：灌入错误/警告行号（0 基），gutter 画标记、行下画波浪线。
    /// 数据源由宿主提供（复用问题面板 / 构建诊断），组件只按行号呈现。
    pub fn set_diagnostics(&mut self, lines: &[usize]) {
        self.diagnostic_lines = lines.iter().copied().collect();
    }

    /// 断点回显：灌入断点行号（0 基），行号槽绘制红色圆点。
    pub fn set_breakpoints(&mut self, lines: impl IntoIterator<Item = usize>) {
        self.breakpoint_lines = lines.into_iter().collect();
    }

    /// 切换某行（0 基）断点，返回切后是否处于「已设断点」态。
    pub fn toggle_breakpoint_line(&mut self, line0: usize) -> bool {
        if self.breakpoint_lines.remove(&line0) {
            false
        } else {
            self.breakpoint_lines.insert(line0);
            true
        }
    }

    /// 用渲染帧缓存的等宽几何反算点击是否落在行号槽，返回 0 基行号。
    /// 与 `caret_at_cached` 共用 `dnd_geom`，因此渲染/命中完全同坐标（含滚动偏移）。
    pub fn breakpoint_line_at_cached(&self, x: f32, y: f32) -> Option<usize> {
        if !self.breakpoint_gutter || !self.show_line_numbers {
            return None;
        }
        let (_, content_x, lh) = *self.dnd_geom.borrow().as_ref()?;
        let gutter_w = content_x - self.x;
        if gutter_w <= 0.0 || lh <= 0.0 {
            return None;
        }
        if x < self.x || x >= content_x || y < self.y || y >= self.y + self.height {
            return None;
        }
        let idx = ((y - self.y + self.scroll_y) / lh).floor() as usize;
        (idx < self.text.split('\n').count()).then_some(idx)
    }

    /// 点击行号槽切换断点，命中则返回 1 基行号（未命中行号槽返回 `None`）。
    pub fn toggle_breakpoint_at_cached(&mut self, x: f32, y: f32) -> Option<usize> {
        let idx = self.breakpoint_line_at_cached(x, y)?;
        self.last_breakpoint_line = Some(idx + 1);
        self.toggle_breakpoint_line(idx);
        Some(idx + 1)
    }

    // ====================  残余：文字选区基座 + 拖拽缓存反算 ====================
    /// 归一化选区为有序 `(起点, 终点)`（按 `(行, 列)` 字典序比较）；无选区或空选区返回 `None`。
    fn sel_ordered(&self) -> Option<((usize, usize), (usize, usize))> {
        let (a, b) = (self.sel_start?, self.sel_end?);
        if a == b {
            return None;
        }
        Some(if a < b { (a, b) } else { (b, a) })
    }

    /// 是否存在非空选区。
    pub fn has_nonempty_selection(&self) -> bool {
        self.sel_ordered().is_some()
    }

    /// 清除选区（不动光标）。
    pub fn clear_selection(&mut self) {
        self.sel_start = None;
        self.sel_end = None;
    }

    /// 全选：锚点置首行首列、活动端置末行末列，光标移到文末。
    pub fn select_all(&mut self) {
        let lines = self.owned_lines();
        let last = lines.len() - 1;
        let last_col = lines[last].chars().count();
        self.sel_start = Some((0, 0));
        self.sel_end = Some((last, last_col));
        self.cursor_line = last;
        self.cursor_col = last_col;
        self.current_line = last;
    }

    /// 取选中的文本（跨行以 `\n` 连接，保留行内原有的 `\t`）；无选区或选中为空返回 `None`。
    pub fn get_selected_text(&self) -> Option<String> {
        let (s, e) = self.sel_ordered()?;
        let lines = self.owned_lines();
        if s.0 >= lines.len() {
            return None;
        }
        let e0 = e.0.min(lines.len() - 1);
        let mut out = String::new();
        if s.0 == e0 {
            let l = &lines[s.0];
            let b0 = char_to_byte(l, s.1.min(l.chars().count()));
            let b1 = char_to_byte(l, e.1.min(l.chars().count()));
            if b1 > b0 {
                out.push_str(&l[b0..b1]);
            }
        } else {
            for (idx, l) in lines.iter().enumerate().take(e0.saturating_add(1)).skip(s.0) {
                if idx == s.0 {
                    out.push_str(&l[char_to_byte(l, s.1.min(l.chars().count()))..]);
                    out.push('\n');
                } else if idx == e0 {
                    let b1 = char_to_byte(l, e.1.min(l.chars().count()));
                    out.push_str(&l[..b1]);
                } else {
                    out.push_str(l);
                    if idx < e0 {
                        out.push('\n');
                    }
                }
            }
        }
        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }

    /// 删除当前选区：跨行时把尾行余下部分并回首行前缀；光标落到选区起点。
    /// 返回是否发生变化（无选区返回 `false`）。
    pub fn delete_selection(&mut self) -> bool {
        let Some((s, e)) = self.sel_ordered() else {
            self.clear_selection();
            return false;
        };
        let mut lines = self.owned_lines();
        if s.0 >= lines.len() {
            self.clear_selection();
            return false;
        }
        let e0 = e.0.min(lines.len() - 1);
        if s.0 == e0 {
            let l = &lines[s.0];
            let b0 = char_to_byte(l, s.1.min(l.chars().count()));
            let b1 = char_to_byte(l, e.1.min(l.chars().count()));
            if b1 > b0 {
                lines[s.0].replace_range(b0..b1, "");
            }
        } else {
            // 先以值副本取出「首行前缀 + 尾行后缀」，避开随后 `splice` 对 `lines` 的可变借用。
            let (prefix, suffix) = {
                let head = &lines[s.0];
                let tail = &lines[e0];
                (
                    head[..char_to_byte(head, s.1.min(head.chars().count()))].to_string(),
                    tail[char_to_byte(tail, e.1.min(tail.chars().count()))..].to_string(),
                )
            };
            let merged = format!("{}{}", prefix, suffix);
            lines.splice(s.0..e0 + 1, std::iter::once(merged));
        }
        self.set_lines(lines);
        self.cursor_line = s.0;
        self.cursor_col = s.1;
        self.clear_selection();
        self.after_edit();
        true
    }

    /// 在光标处插入一段文本（有选区先替换）；内嵌 `\n` 按行拆开并接回原行余下部分。
    pub fn insert_str(&mut self, s: &str) {
        if self.readonly || s.is_empty() {
            return;
        }
        let filtered = s.replace('\r', "");
        if filtered.is_empty() {
            return;
        }
        self.begin_atomic_edit();
        if self.has_nonempty_selection() {
            self.delete_selection();
        }
        let mut lines = self.owned_lines();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let cl = self.cursor_line.min(lines.len() - 1);
        let col = self.cursor_col;
        let (head, tail) = {
            let cur = &lines[cl];
            let b = char_to_byte(cur, col.min(cur.chars().count()));
            (cur[..b].to_string(), cur[b..].to_string())
        };
        let mut parts = filtered.split('\n');
        let first = parts.next().unwrap_or("").to_string();
        let rest: Vec<String> = parts.map(|p| p.to_string()).collect();
        let added = rest.len();
        let mut new_lines: Vec<String> = Vec::with_capacity(added + 1);
        new_lines.push(format!("{}{}", head, first));
        new_lines.extend(rest);
        // 末段接回原行光标后的内容；光标停在插入末尾。
        let last_idx = new_lines.len() - 1;
        // `end_col` = 插入内容落在末行的字符数（尚未接回 tail 前），同行/多行插入均适用。
        let end_col = new_lines[last_idx].chars().count();
        new_lines[last_idx].push_str(&tail);
        lines.splice(cl..cl + 1, new_lines);
        self.cursor_line = cl + added;
        self.cursor_col = end_col;
        self.set_lines(lines);
        self.after_edit();
        self.end_atomic_edit();
    }

    /// 渲染期刷新等宽几何缓存（与 `set_cursor_from_click` 完全同口径：内容区 x = 组件 x + 行号槽宽）。
    fn capture_dnd_geom(&self, char_w: f32, content_x: f32, lh: f32) {
        *self.dnd_geom.borrow_mut() = Some((char_w, content_x, lh));
    }

    /// 用缓存把屏幕坐标反算成 `(行, 列)`；缓存未就绪返回 `None`。
    /// 列基准是 `expand_tabs` 后的显示行（与渲染/光标绘制一致）。
    fn caret_at_cached(&self, click_x: f32, click_y: f32) -> Option<(usize, usize)> {
        let (char_w, content_x, lh) = (*self.dnd_geom.borrow())?;
        if lh <= 0.0 {
            return None;
        }
        let lines = self.owned_lines();
        let total = lines.len().max(1);
        let mut line = ((click_y - self.y + self.scroll_y) / lh).floor() as i64;
        line = line.max(0).min((total - 1) as i64);
        let mut col = ((click_x - content_x - 4.0) / char_w.max(1.0)).round() as i64;
        if col < 0 {
            col = 0;
        }
        let llen = self.expand_tabs(&lines[line as usize]).chars().count() as i64;
        if col > llen {
            col = llen;
        }
        Some((line as usize, col as usize))
    }

    /// 给定 `(行, 列)` 求其插入位屏幕坐标 `(x_abs, y_top_abs, line_h)`；缓存未就绪返回 `None`。
    fn caret_screen(&self, pos: (usize, usize)) -> Option<(f32, f32, f32)> {
        let (char_w, content_x, lh) = (*self.dnd_geom.borrow())?;
        let x_abs = content_x + 4.0 + pos.1 as f32 * char_w;
        let y_abs = self.y + pos.0 as f32 * lh - self.scroll_y;
        Some((x_abs, y_abs, lh))
    }

    /// 当前非空选区的屏幕包围盒 `(x, y, w, h)`；无选区或缓存未就绪返回 `None`。
    /// 与 TextArea/Input 同法：包围盒仅作「按下是否拖起选区」的粗判，逐行精确高亮由 render 负责。
    fn selection_screen_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let (s, e) = self.sel_ordered()?;
        let p1 = self.caret_screen(s)?;
        let p2 = self.caret_screen(e)?;
        let left = p1.0.min(p2.0);
        let right = p1.0.max(p2.0);
        let top = p1.1.min(p2.1);
        let bottom = (p1.1 + p1.2).max(p2.1 + p2.2);
        Some((left, top, (right - left).max(1.0), (bottom - top).max(1.0)))
    }

    /// 供注册表按下链判定：按下点 `(x,y)` 是否应作为「拖起当前选区」交给 DnD 总线（而非原生扩展选区）。
    pub fn press_starts_text_drag(&self, x: f32, y: f32) -> bool {
        if !self.has_nonempty_selection() {
            return false;
        }
        self.selection_screen_rect()
            .map(|(rx, ry, rw, rh)| x >= rx && x <= rx + rw && y >= ry && y <= ry + rh)
            .unwrap_or(false)
    }

    /// 开始原生「按下拖动扩展选区」：锚点与活动端均落在按下处（后续移动只推活动端）。
    pub fn start_drag_selection(&mut self, x: f32, y: f32, render: &mut dyn Render) {
        self.set_cursor_from_click(x, y, render);
        let pos = (self.cursor_line, self.cursor_col);
        self.sel_start = Some(pos);
        self.sel_end = Some(pos);
        self.is_dragging = true;
    }

    /// 拖动中扩展选区（仅推活动端）。返回是否发生变化（需重绘）。
    pub fn update_drag_selection(&mut self, x: f32, y: f32, render: &mut dyn Render) -> bool {
        if self.dnd_geom.borrow().is_none() {
            // 尚未渲染过：就地按同一口径补一次几何捕获，保证首次拖动也能反算落点。
            let char_w = render.get_text_width_font("0", self.font_size, &self.font_family, false, false);
            let digits = self.text.split('\n').count().max(1).to_string().len() as f32;
            let gutter_w = if self.show_line_numbers { digits * char_w + self.font_size } else { 0.0 };
            let lh = self.eff_line_height();
            self.capture_dnd_geom(char_w, self.x + gutter_w, lh);
        }
        let Some(pos) = self.caret_at_cached(x, y) else {
            return false;
        };
        if self.sel_end == Some(pos) {
            return false;
        }
        self.sel_end = Some(pos);
        self.cursor_line = pos.0;
        self.cursor_col = pos.1;
        self.current_line = pos.0;
        true
    }

    /// 结束拖动扩展选区：返回选中的文本（空选区则清选区并返回 `None`）。
    pub fn end_drag_selection(&mut self) -> Option<String> {
        self.is_dragging = false;
        if self.has_nonempty_selection() {
            self.get_selected_text()
        } else {
            self.clear_selection();
            None
        }
    }

    // =====  页内宿主桥接（Tab 等内容容器）：无 render 上下文的聚焦/拖选对 =====
    // 宿主桥（如 TabControl::handle_content_click/mouse_move）拿不到 `&mut dyn Render`，
    // 与 DnD 总线同理改用 `caret_at_cached` 缓存等宽几何反算落点（口径与
    // `set_cursor_from_click`/`update_drag_selection` 完全一致；几何由渲染帧 capture_dnd_geom 捕获）。

    /// 无 render 版起选：聚焦 + 用缓存几何把光标落到按下点并锚定选区两端。
    /// 几何未就绪（首帧未渲染）时退化为仅聚焦 + 起拖（与带 render 版的「空操作落点」同容错）。
    pub fn start_drag_selection_cached(&mut self, x: f32, y: f32) {
        self.set_focused(true);
        if let Some(pos) = self.caret_at_cached(x, y) {
            self.cursor_line = pos.0;
            self.cursor_col = pos.1;
            self.current_line = pos.0;
            self.clear_selection();
            self.sel_start = Some(pos);
            self.sel_end = Some(pos);
        }
        self.is_dragging = true;
    }

    /// 无 render 版续选：拖动中仅推活动端（同 [`update_drag_selection`](Self::update_drag_selection)，
    /// 但不做渲染期补捕获——Tab 桥无 render；首帧渲染后几何必已就绪）。返回是否变化（需重绘）。
    pub fn update_drag_selection_cached(&mut self, x: f32, y: f32) -> bool {
        let Some(pos) = self.caret_at_cached(x, y) else {
            return false;
        };
        if self.sel_end == Some(pos) {
            return false;
        }
        self.sel_end = Some(pos);
        self.cursor_line = pos.0;
        self.cursor_col = pos.1;
        self.current_line = pos.0;
        true
    }

    fn draw_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    fn draw_circle(render: &mut dyn Render, cx: f32, cy: f32, r: f32, color: Color) {
        if r <= 0.0 {
            return;
        }
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Circle(ShapeAttr(Circle::new(cx, cy, r), attr)));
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

/// 选区起止（行列）：`(起始, 结束)`，任一为 `None` 表示无选区。
type CodeSelection = (Option<(usize, usize)>, Option<(usize, usize)>);

struct CodeRuntimeState {
    text: Option<String>,
    cursor: (usize, usize),
    selection: CodeSelection,
    scroll_y: f32,
    focused: bool,
    collapsed: std::collections::HashSet<usize>,
    breakpoints: std::collections::HashSet<usize>,
    /// 已打开的代码提示浮层：回调后整树重建会新建 Code 实例，不回注则
    /// 手动唤出（Ctrl+Space / Ctrl+j）的候选列表瞬间消失。
    completion: Option<CompletionState>,
    /// 宿主注入的通用提示数据与开关：整树重建后不丢（应用层也可每次刷新重注）。
    hover_hints_enabled: bool,
    completion_items: Vec<CodeHintEntry>,
    member_hints: HashMap<String, Vec<CodeHintEntry>>,
    hover_hints: HashMap<String, Vec<String>>,
    hover: Option<CodeHoverState>,
    /// 撤销/重做栈：回调后整树重建须一并迁移，否则每次按键后 Ctrl+Z 都会失效。
    undo: Vec<CodeSnapshot>,
    redo: Vec<CodeSnapshot>,
}

impl Widget for Code {
    fn runtime_state_snapshot(&self, bound_attrs: &[String]) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let text_bound = bound_attrs.iter().any(|a| matches!(a.as_str(), "text" | "value" | "code"));
        Some(Box::new(CodeRuntimeState {
            text: (!text_bound).then(|| self.text.clone()),
            cursor: (self.cursor_line, self.cursor_col),
            selection: (self.sel_start, self.sel_end),
            scroll_y: self.scroll_y,
            focused: self.is_focused,
            collapsed: self.collapsed.clone(),
            breakpoints: self.breakpoint_lines.clone(),
            completion: self.completion.clone(),
            hover_hints_enabled: self.hover_hints_enabled,
            completion_items: self.completion_items.clone(),
            member_hints: self.member_hints.clone(),
            hover_hints: self.hover_hints.clone(),
            hover: self.hover.clone(),
            undo: self.undo_stack.clone(),
            redo: self.redo_stack.clone(),
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<CodeRuntimeState>() else { return };
        if let Some(text) = st.text { self.text = text; }
        let lines: Vec<&str> = self.text.split('\n').collect();
        let clamp = |(line, col): (usize, usize)| {
            let line = line.min(lines.len() - 1);
            (line, col.min(lines[line].chars().count()))
        };
        (self.cursor_line, self.cursor_col) = clamp(st.cursor);
        self.current_line = self.cursor_line;
        self.sel_start = st.selection.0.map(clamp);
        self.sel_end = st.selection.1.map(clamp);
        self.collapsed = st.collapsed.into_iter().filter(|line| *line < lines.len()).collect();
        self.breakpoint_lines = st.breakpoints.into_iter().filter(|line| *line < lines.len()).collect();
        self.scroll_y = st.scroll_y.clamp(0.0, self.max_scroll());
        self.is_focused = st.focused;
        self.completion = st.completion;
        self.hover_hints_enabled = st.hover_hints_enabled;
        self.completion_items = st.completion_items;
        self.member_hints = st.member_hints;
        self.hover_hints = st.hover_hints;
        self.hover = st.hover.filter(|h| h.line < lines.len());
        self.undo_stack = st.undo;
        self.redo_stack = st.redo;
    }
    // =====  残余：文字选区拖拽（TextArea/Input 同法，等宽多行版）=====

    /// 仅当按下落在非空选区内时才是拖拽源（携带选区文本）；区外/无选区交原生拖动扩展选区。
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        if !self.has_nonempty_selection() {
            return None;
        }
        let rect = self.selection_screen_rect()?;
        if !(x >= rect.0 && x <= rect.0 + rect.2 && y >= rect.1 && y <= rect.1 + rect.3) {
            return None;
        }
        let text = self.get_selected_text()?;
        Some((pos_to_index(self.sel_start?), text, rect))
    }

    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.get_selected_text().map(|s| Box::new(s) as Box<dyn std::any::Any + Send + Sync>)
    }

    /// 落点插入位：把 `(x,y)` 用缓存等宽几何反算成 `(行, 列)` 再编码为总线索引；框外/未就绪则 `None`。
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        self.caret_at_cached(x, y).map(pos_to_index)
    }

    /// 插入指示线：落点光标处一条 2px 竖线（该行行高）。
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (cx, cy, ch) = self.caret_screen(index_to_pos(index))?;
        Some((cx - 1.0, cy, 2.0, ch))
    }

    /// 边缘自动滚动：拖拽悬停上/下缘时按一个行高步进纵向滚动。
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let lh = self.eff_line_height();
        let before = self.scroll_y;
        if y < self.y + edge {
            self.scroll_y = (self.scroll_y - lh).max(0.0);
        } else if y > self.y + self.height - edge {
            self.scroll_y = (self.scroll_y + lh).min(self.max_scroll());
        } else {
            return false;
        }
        (self.scroll_y - before).abs() > 0.01
    }

    fn dnd_requires_item_source(&self) -> bool {
        true
    }

    fn dnd_accepts_text(&self) -> bool {
        true
    }

    /// 同源移动：把当前选区文本搬到落点光标处。落点落在选区内/紧贴视为不动（交应用侧 `@drop`）。
    /// 删选区后落点需按 `(行, 列)` 位移校正（三分支）。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        if self.readonly {
            return DndAuto::Ignored;
        }
        let Some(text) = self.get_selected_text() else {
            return DndAuto::Ignored;
        };
        let Some(caret) = self.caret_at_cached(x, y) else {
            return DndAuto::Ignored;
        };
        let Some((s, e)) = self.sel_ordered() else {
            return DndAuto::Ignored;
        };
        if caret >= s && caret <= e {
            return DndAuto::Ignored;
        }
        // 删选区使起点及其后的坐标整体前移，据此校正落点；落点在选区之前则不受影响。
        let new_caret = if caret >= e {
            if caret.0 == e.0 && s.0 == e.0 {
                // 同行选区、落点在其右侧：仅列前移选区字符数。
                (caret.0, caret.1 - (e.1 - s.1))
            } else if caret.0 == e.0 {
                // 跨行选区、落点在尾行尾侧：尾行余下部分并回首行，行号落到首行。
                (s.0, s.1 + (caret.1 - e.1))
            } else {
                // 落点在选区下方：行号前移被合并的行数，列不变。
                (caret.0 - (e.0 - s.0), caret.1)
            }
        } else {
            caret
        };
        self.delete_selection();
        self.cursor_line = new_caret.0;
        self.cursor_col = new_caret.1;
        self.insert_str(&text);
        DndAuto::Restructured
    }

    /// 跨控件复制：在落点光标处插入拖来的文字（有选区先替换）。
    fn dnd_insert_text(&mut self, text: &str, x: f32, y: f32) -> bool {
        if self.readonly || text.is_empty() {
            return false;
        }
        let Some(caret) = self.caret_at_cached(x, y) else {
            return false;
        };
        self.clear_selection();
        self.cursor_line = caret.0;
        self.cursor_col = caret.1;
        self.insert_str(text);
        true
    }

    ///  残余：文字拖拽落地后交回全文快照，总线据此补发 `@input`（与逐键输入同一条绑定链路）。
    fn dnd_text_snapshot(&self) -> Option<String> {
        Some(self.text.clone())
    }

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
            digits * char_w + self.font_size
        } else {
            0.0
        };
        if self.show_line_numbers {
            Self::draw_rect(render, self.x, self.y, gutter_w, self.height, self.gutter_bg);
        }

        let content_x = self.x + gutter_w;
        let content_w = (self.width - gutter_w).max(0.0);
        let content_h = self.height;

        // 残余：每帧捕获等宽几何三标量，供 DnD 总线在交互期无 render 反算落点。
        self.capture_dnd_geom(char_w, content_x, lh);

        // 裁剪到内容可视框，杜绝长行/多行溢出。
        render.push_clip(content_x as i32, self.y as i32, content_w.max(0.0) as u32, content_h.max(0.0) as u32);

        let first = ((self.scroll_y / lh).floor() as usize).min(nlines.saturating_sub(1));
        let visible = (content_h / lh).ceil() as usize + 1;
        let last = (first + visible).min(nlines);

        // 逐行选区高亮所需的有序选区（等宽假设下直接由列号算像素宽，与光标竖线同一口径）。
        let sel_range = self.sel_ordered();

        for (idx, raw) in lines.iter().enumerate().take(last).skip(first) {
            let line = self.expand_tabs(raw);
            let top = self.y + idx as f32 * lh - self.scroll_y;
            let baseline = top + (lh - self.font_size) * 0.5;

            // 当前行高亮底。
            if idx == self.current_line {
                render.pop_clip();
                Self::draw_rect(render, self.x, top, self.width, lh, self.current_line_color);
                render.push_clip(content_x as i32, self.y as i32, content_w.max(0.0) as u32, content_h.max(0.0) as u32);
            }

            // 选区高亮：跨行选区在每个相交行各画一段矩形（首/尾行取列边界，中间行整行）。
            if let Some((s, e)) = sel_range
                && idx >= s.0 && idx <= e.0 {
                    let col_from = if idx == s.0 { s.1 } else { 0 };
                    let line_chars = line.chars().count();
                    let col_to = if idx == e.0 { e.1 } else { line_chars };
                    if col_to > col_from {
                        // 用真实文本测宽而非 `字符数 * char_w`：中文/全角字符约为 ASCII 两倍宽，
                        // 否则整行选中的高亮会提前截断（光标与文字却已到行尾）。
                        let before: String = line.chars().take(col_from).collect();
                        let upto: String = line.chars().take(col_to).collect();
                        let before_w =
                            render.get_text_width_font(&before, self.font_size, &self.font_family, false, false);
                        let upto_w =
                            render.get_text_width_font(&upto, self.font_size, &self.font_family, false, false);
                        let sel_w = (upto_w - before_w).max(char_w);
                        Self::draw_rect(render, content_x + 4.0 + before_w, top, sel_w, lh, self.selection_color);
                    } else if col_to == col_from && idx != s.0 && idx != e.0 {
                        // 中间行恰为空行：整行高亮（保证选区在视觉上不“断链”）。
                        Self::draw_rect(render, content_x + 4.0, top, char_w, lh, self.selection_color);
                    }
                }

            // 逐 token 着色绘制（优先命中按行缓存，避免滚动/重绘每帧重复分词）。
            let mut run_x = content_x + 4.0;
            for (tok, kind) in self.tokens_cached(&line) {
                let color = self.color_of(kind);
                Self::draw_text(render, run_x, baseline, &tok, &font, color);
                run_x += render.get_text_width_font(&tok, self.font_size, &self.font_family, false, false);
            }

            // 诊断波浪线：该行被标记为错误/警告时，在文字基线下方画一段段红色短划（近似波浪）。
            if self.diagnostic_lines.contains(&idx) {
                let uw = (run_x - (content_x + 4.0)).max(char_w);
                let uy = top + lh - 3.0;
                let dash = (char_w * 2.0).max(3.0);
                let step = dash * 1.6;
                let mut dx = 0.0;
                let red = Color::rgb(210, 80, 90);
                while dx < uw {
                    let seg = (uw - dx).min(dash);
                    Self::draw_rect(render, content_x + 4.0 + dx, uy, seg, 1.5, red);
                    dx += step;
                }
            }
        }

        // 括号匹配高亮：聚焦编辑态下，把光标处括号与其配对括号各画一块底色。
        // 纯附加绘制，不改任何行几何 / dnd_geom / 光标反算口径；每帧扫描一次全文（仅聚焦时）。
        if self.is_focused && !self.readonly
            && let Some((a, b)) = bracket_pair(&self.text, self.cursor_line, self.cursor_col) {
                for (bi, bc) in [a, b] {
                    if bi < first || bi >= last {
                        continue;
                    }
                    // 选区优先：被选中的括号不再叠加半透明括号匹配底色，
                    // 否则选区内出现混色块，与整行选区底色不一致（如双击整行后光标停在 `)` 后）。
                    if let Some((s, e)) = sel_range
                        && (bi > s.0 || (bi == s.0 && bc >= s.1))
                        && (bi < e.0 || (bi == e.0 && bc < e.1))
                    {
                        continue;
                    }
                    let raw = lines.get(bi).copied().unwrap_or("");
                    let expanded = self.expand_tabs(raw);
                    let col = bc.min(expanded.chars().count());
                    let prefix: String = expanded.chars().take(col).collect();
                    let bx = content_x + 4.0
                        + render.get_text_width_font(&prefix, self.font_size, &self.font_family, false, false);
                    let btop = self.y + bi as f32 * lh - self.scroll_y;
                    Self::draw_rect(render, bx, btop, char_w, lh, self.bracket_match_color);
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
                // 错误/警告行在 gutter 左缘画一个红色方块标记。
                if self.diagnostic_lines.contains(&idx) {
                    let d = (self.font_size * 0.4).max(4.0);
                    Self::draw_rect(render, self.x + 2.0, top + (lh - d) * 0.5, d, d, Color::rgb(210, 80, 90));
                }
                // 断点在行号左侧画醒目的红色实心圆（IDE 口径：点击行号槽可切换）。
                if self.breakpoint_lines.contains(&idx) {
                    let r = (self.font_size * 0.32).max(3.5);
                    let cx = self.x + (gutter_w * 0.30).max(r + 3.0);
                    let cy = top + lh * 0.5;
                    Self::draw_circle(render, cx, cy, r, Color::rgb(232, 82, 92));
                    Self::draw_circle(render, cx, cy, r * 0.36, Color::rgb(255, 232, 232));
                }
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

        // 代码提示浮层与悬浮说明卡：绘制在内容裁剪之外，位于最上层（补全优先）。
        self.render_completion(render, lh, content_x);
        self.render_hover(render, lh, content_x);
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
            "language" | "lang" => {
                // advice §85：未知 language 过去静默退化 plain（整行不着色、无任何提示）。
                // 语义照旧回退 Plain，仅补一条统一降级诊断（按原值去重，正确写法不误报）。
                if !CodeLang::is_known_key(value) {
                    huiyu_gui_ui::degrade::degrade_warn(
                        huiyu_gui_ui::degrade::DegradeDomain::AttrValue,
                        &format!("Code.language={}", value.trim()),
                        &format!("未知代码语言 {:?}，已静默退化为 plain（整行不着色）", value.trim()),
                        "language 可用值：rust / ui / toml / json / cpp / plain",
                    );
                }
                self.set_language(CodeLang::from_dsl(value))
            }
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
            // Word Wrap 开关（`{{}}` 绑定运行期回推亦走此路径）。
            "word-wrap" => self.word_wrap = matches!(value.trim(), "true" | "1" | "on"),
            // 代码提示开关：关闭时立即收起浮层，避免残留。
            "code-completion" | "completion" => {
                self.completion_enabled = matches!(value.trim(), "true" | "1" | "on");
                if !self.completion_enabled {
                    self.close_completion();
                }
            }
            // 悬浮说明开关：默认关；不配置或关闭时即便注入了说明数据也不绘制。
            "code-hover-hints" | "hover-hints" => {
                self.hover_hints_enabled = matches!(value.trim(), "true" | "1" | "on");
                if !self.hover_hints_enabled {
                    self.close_hover();
                }
            }
            "breakpoint-gutter" => {
                self.breakpoint_gutter = matches!(value.trim(), "true" | "1" | "on");
            }
            "double-click-select-line" | "select-line-on-double-click" => {
                self.double_click_selects_line = matches!(value.trim(), "true" | "1" | "on");
            }
            // 配色双路径之运行期路（工厂臂负责静态路）。统一走 parse_color_style
            // 支持 `var(--token)`；色串解析失败保持原值。
            "current-line-color" | "selection-color" | "gutter-background-color" | "gutter-color" => {
                if let Some(huiyu_gui_ui::style::color_style::ColorStyle::Color(c)) =
                    crate::ui::gradient_util::parse_color_style(value)
                {
                    match attr_name {
                        "current-line-color" => self.current_line_color = c,
                        "selection-color" => self.selection_color = c,
                        "gutter-background-color" => self.gutter_bg = c,
                        "gutter-color" => self.gutter_fg = c,
                        _ => {}
                    }
                }
            }
            // 建树期 create_widget 臂支持背景 / 前景 / 语法色，但运行期 set_attr 过去只覆盖
            // current-line/selection/gutter 四类 ⇒ 换肤时 Code 底色与词法色停在首帧。
            // 统一走 parse_color_style，与其余控件同口径支持 `var(--token)` 与纯色。
            "background-color" | "color" | "keyword-color" | "string-color" | "comment-color"
            | "number-color" | "type-color" | "func-color" => {
                if let Some(huiyu_gui_ui::style::color_style::ColorStyle::Color(c)) =
                    crate::ui::gradient_util::parse_color_style(value)
                {
                    match attr_name {
                        "background-color" => self.bg = c,
                        "color" => self.fg = c,
                        "keyword-color" => self.keyword_color = c,
                        "string-color" => self.string_color = c,
                        "comment-color" => self.comment_color = c,
                        "number-color" => self.number_color = c,
                        "type-color" => self.type_color = c,
                        "func-color" => self.func_color = c,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// DSL 字符串 `id` 访问器：接入 `global_api::with_widget_by_id::<Code>` 通配命中（供宿主命令式光标定位）。
    fn dsl_id(&self) -> &str {
        &self.id
    }

    /// DSL 字符串 `id` 写入器：`create_widget` 拿到 `id:` 属性后统一回填。
    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/code.rs");
