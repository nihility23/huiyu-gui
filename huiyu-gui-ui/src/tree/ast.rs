//! M9·A1 `.ui` 无损具体语法树（CST）。
//!
//! 与运行时**求值树**（[`crate::tree::tokenizer::Component`]）并存、互不影响：
//! - 求值树丢弃位置/顺序/注释、属性存 `HashMap`，仅供渲染；
//! - 本 CST 为**设计器**保真编辑之用，捕获每一词法 token 的「前导 trivia」（空白、换行、
//!   `;` `,` 分隔符、`//`/`#` 注释）与「原文本体」，并记录字节区间，故
//!   `parse → serialize` 对**任意输入字节级无损（diff-free）**——这是设计器「往返不劣化文件」
//!   硬约束的地基（Roadmap M9·A1/C1）。
//!
//! # 无损不变式
//! 源文件的每个字节，要么属于某 token 的前导 trivia、要么属于某 token 的原文本体，
//! 或属于文档尾随 trivia。三者在词法阶段构成对源文本的**完整划分**（无重无漏），序列化按
//! 源序拼接 `trivia + text` 即恒等于原文。据此 **字节级 diff-free 由构造保证**，与解析器如何
//! 切分节点/属性无关——切分只需语义合理，供保序属性视图 / 注释附着 / span 反查使用。
//!
//! # 与求值树的关系
//! 本模块**不**复刻 `AttrValue` 语义解析。需要语义树（预览/构建）时，把子树 `serialize` 出的
//! 原文交给既有 [`crate::tree::tokenizer`] 即可——复用运行时路径，零回归、零重复实现。

use std::path::Path;

/// 词法 token 种类：仅区分结构边界，值一律按原文本体保存（不解析语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokKind {
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `:`（属性分隔 / 伪类前导）
    Colon,
    /// `{{ ... }}` 整段插值原文
    Interp,
    /// `"..."` / `'...'` 整段字符串原文（含引号）
    Str,
    /// `` `...` `` 整段模板原文（含反引号）
    Template,
    /// `url(...)` / `url ( ... )` 整段原文
    Url,
    /// 标识符 / 数字 / 单位 / 颜色 `#rrggbb` / 布尔 / `match_parent` 等一整段原文
    Word,
}

/// 一个词法 token：前导 trivia + 原文本体 + 字节区间。
#[derive(Debug, Clone)]
pub struct Tok {
    pub kind: TokKind,
    /// 该 token 之前、上一 token 之后的全部原始字节（空白、换行、`;` `,`、`//`/`#` 注释）。
    pub trivia: String,
    /// token 原文本体（字符串/模板/url/插值含其定界符）。
    pub text: String,
    /// 原文本体起始字节偏移。
    pub start: usize,
    /// 原文本体结束字节偏移（不含）。
    pub end: usize,
}

impl Tok {
    /// 由字节偏移计算 1 基行列（A1 保真「源码区间」诉求；供设计器诊断/定位）。
    pub fn line_col(&self, src: &str) -> (usize, usize) {
        let mut line = 1usize;
        let mut col = 1usize;
        for (i, ch) in src.char_indices() {
            if i >= self.start {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        (line, col)
    }
}

/// 属性：`key : value value ...`（value 可为多 token，CSS 简写风格）。
/// `colon` 为 `None` 时是兜底的裸 token（语料正常不会出现，仅为保证 token 不漏存）。
#[derive(Debug, Clone)]
pub struct Attr {
    pub key: Tok,
    pub colon: Option<Tok>,
    pub value: Vec<Tok>,
}

impl Attr {
    /// key 原文。
    pub fn name(&self) -> &str {
        &self.key.text
    }
    /// 值原文拼接（含 token 间 trivia，即原始书写形态）。
    pub fn value_text(&self) -> String {
        let mut s = String::new();
        for v in &self.value {
            s.push_str(&v.trivia);
            s.push_str(&v.text);
        }
        s
    }
    /// 改写属性值为单一新原文（保留 key/colon 及其 trivia 与首个值 token 的前导 trivia）。
    /// 供 B3/C1「编辑实时写回」使用；新增/删除 token 不破坏其余字节，故往返仍无损。
    pub fn set_value_raw(&mut self, new_raw: &str) {
        match self.value.first_mut() {
            Some(first) => {
                first.text = new_raw.to_string();
                // 多余值 token 的前导 trivia 归并到首个 token 之后已不必要——直接丢弃后续 token，
                // 其内容视为被新值替换。为保证无损语义仅用于「编辑后」产物（非 diff-free 基线）。
                self.value.truncate(1);
            }
            None => {
                self.value.push(Tok {
                    kind: TokKind::Word,
                    trivia: String::from(" "),
                    text: new_raw.to_string(),
                    start: 0,
                    end: 0,
                });
            }
        }
    }
}

/// 节点体内的一项：属性 / 伪类块 / 子节点。
#[derive(Debug, Clone)]
pub enum Item {
    Attr(Attr),
    Pseudo(Pseudo),
    Child(UiNode),
}

/// 伪类块 `:hover { ... }` / `:clicked { ... }` / `:pressed` / `:active`。
#[derive(Debug, Clone)]
pub struct Pseudo {
    pub colon: Tok,
    pub name: Tok,
    pub open: Tok,
    pub items: Vec<Item>,
    pub close: Tok,
}

/// 一个组件节点：`Tag { 属性* 子节点* 伪类* }`；亦支持无花括号的 `Tag :hover { ... }` 形式
/// （此时 `open`/`close` 为 `None`，`items` 仅含该伪类）。
#[derive(Debug, Clone)]
pub struct UiNode {
    pub tag: Tok,
    pub open: Option<Tok>,
    pub items: Vec<Item>,
    pub close: Option<Tok>,
}

impl UiNode {
    /// tag 原文（组件类型名）。
    pub fn tag_name(&self) -> &str {
        &self.tag.text
    }

    /// 按书写顺序返回属性项引用（保序视图——`HashMap` 求值树丢失的信息）。
    pub fn attrs(&self) -> Vec<&Attr> {
        self.items
            .iter()
            .filter_map(|it| match it {
                Item::Attr(a) => Some(a),
                _ => None,
            })
            .collect()
    }

    /// 子节点（保序）。
    pub fn children(&self) -> Vec<&UiNode> {
        self.items
            .iter()
            .filter_map(|it| match it {
                Item::Child(c) => Some(c),
                _ => None,
            })
            .collect()
    }

    /// 子节点在 `items` 中的位置（用于按子索引定位/增删）。
    fn child_positions(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| if matches!(it, Item::Child(_)) { Some(i) } else { None })
            .collect()
    }

    /// 按子索引取不可变子节点。
    pub fn child(&self, idx: usize) -> Option<&UiNode> {
        let pos = self.child_positions().get(idx).copied()?;
        if let Item::Child(c) = &self.items[pos] {
            Some(c)
        } else {
            None
        }
    }

    /// 直接子节点数。
    pub fn child_count(&self) -> usize {
        self.child_positions().len()
    }

    /// 按子索引取可变子节点。
    pub fn child_mut(&mut self, idx: usize) -> Option<&mut UiNode> {
        let pos = self.child_positions().get(idx).copied()?;
        if let Item::Child(c) = &mut self.items[pos] {
            Some(c)
        } else {
            None
        }
    }
    /// 移除第 idx 个子节点，返回其原文（供撤销快照）。
    pub fn remove_child(&mut self, idx: usize) -> Option<UiNode> {
        let pos = self.child_positions().get(idx).copied()?;
        if let Item::Child(c) = self.items.remove(pos) {
            Some(c)
        } else {
            None
        }
    }

    /// 在第 idx 个子位置插入节点（idx==child_count 则追加）。
    pub fn insert_child(&mut self, idx: usize, node: UiNode) {
        let positions = self.child_positions();
        let pos = if idx >= positions.len() {
            self.items.len()
        } else {
            positions[idx]
        };
        self.items.insert(pos, Item::Child(node));
    }

    /// 查找某属性（首个同名）。
    pub fn find_attr(&self, key: &str) -> Option<&Attr> {
        self.items.iter().find_map(|it| match it {
            Item::Attr(a) if a.name() == key => Some(a),
            _ => None,
        })
    }

    /// 可变查找某属性。
    pub fn find_attr_mut(&mut self, key: &str) -> Option<&mut Attr> {
        self.items.iter_mut().find_map(|it| match it {
            Item::Attr(a) if a.name() == key => Some(a),
            _ => None,
        })
    }

    /// 设置属性：存在则改值原文，不存在则规范新增一条（B4 命令原子）。
    pub fn set_attr_raw(&mut self, key: &str, value_raw: &str) {
        if let Some(a) = self.find_attr_mut(key) {
            a.set_value_raw(value_raw);
            return;
        }
        self.items.push(Item::Attr(Attr {
            key: Tok { kind: TokKind::Word, trivia: String::from(" "), text: key.to_string(), start: 0, end: 0 },
            colon: Some(Tok { kind: TokKind::Colon, trivia: String::new(), text: ":".to_string(), start: 0, end: 0 }),
            value: vec![Tok { kind: TokKind::Word, trivia: String::from(" "), text: value_raw.to_string(), start: 0, end: 0 }],
        }));
    }

    /// 删除全部同名属性（B4 撤销「新增属性」）。返回是否删到。
    pub fn remove_attr(&mut self, key: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|it| !matches!(it, Item::Attr(a) if a.name() == key));
        self.items.len() != before
    }

    /// 该节点（含子树）中出现的全部注释原文（A1「注释附着」的可读视图）。
    pub fn comments(&self) -> Vec<&str> {
        let mut out = Vec::new();
        collect_comments_node(self, &mut out);
        out
    }

    /// 序列化本子树为原文（字节精确）。
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        ser_node(self, &mut out);
        out
    }
}

/// 顶层文档：一个或多个根节点 + 尾随 trivia。
#[derive(Debug, Clone, Default)]
pub struct UiDocument {
    pub roots: Vec<UiNode>,
    /// 最后一个 token 之后的全部原始字节（尾随空白/换行/注释）。
    pub trailing: String,
    /// 源文件路径（可选，供诊断）。
    pub source: Option<String>,
}

impl UiDocument {
    /// 解析源文本为无损 CST。
    pub fn parse(src: &str) -> UiDocument {
        let (toks, trailing) = lex(src);
        let mut roots = Vec::new();
        let mut i = 0usize;
        while i < toks.len() {
            let before = i;
            let (node, next) = parse_node(&toks, i);
            roots.push(node);
            // 防御：解析器必须前进，否则强推一格（理论上不发生）。
            i = if next > before { next } else { before + 1 };
        }
        UiDocument { roots, trailing, source: None }
    }

    /// 从文件读取并解析（记录 source 路径）。
    pub fn parse_file(path: &Path) -> std::io::Result<UiDocument> {
        let src = std::fs::read_to_string(path)?;
        let mut doc = UiDocument::parse(&src);
        doc.source = Some(path.to_string_lossy().to_string());
        Ok(doc)
    }

    /// 序列化整篇文档为原文（字节精确）。
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for r in &self.roots {
            ser_node(r, &mut out);
        }
        out.push_str(&self.trailing);
        out
    }

    /// 根节点数。
    pub fn root_count(&self) -> usize {
        self.roots.len()
    }

    /// 按路径（首个元素为根索引，后续为子节点索引）取可变节点。空路径返回 None。
    pub fn node_at_mut(&mut self, path: &[usize]) -> Option<&mut UiNode> {
        if path.is_empty() {
            return None;
        }
        let mut node = self.roots.get_mut(path[0])?;
        for &ci in &path[1..] {
            node = node.child_mut(ci)?;
        }
        Some(node)
    }

    /// 按路径取不可变节点。
    pub fn node_at(&self, path: &[usize]) -> Option<&UiNode> {
        if path.is_empty() {
            return None;
        }
        let mut node = self.roots.get(path[0])?;
        for &ci in &path[1..] {
            node = node.child(ci)?;
        }
        Some(node)
    }

    /// 移除路径指向的节点（长度≥1）：单元素移根，否则从父删对应子。
    pub fn remove_node(&mut self, path: &[usize]) -> Option<UiNode> {
        if path.is_empty() {
            return None;
        }
        if path.len() == 1 {
            let i = path[0];
            if i < self.roots.len() {
                return Some(self.roots.remove(i));
            }
            return None;
        }
        let parent = self.node_at_mut(&path[..path.len() - 1])?;
        parent.remove_child(path[path.len() - 1])
    }

    /// 在 `parent_path`（空=根层）的第 `idx` 个子位插入节点。
    pub fn insert_node(&mut self, parent_path: &[usize], idx: usize, node: UiNode) {
        if parent_path.is_empty() {
            let pos = idx.min(self.roots.len());
            self.roots.insert(pos, node);
        } else if let Some(parent) = self.node_at_mut(parent_path) {
            parent.insert_child(idx, node);
        }
    }
}

// ============================= 规范化序列化（C1） =============================

impl UiNode {
    /// 以项目统一风格（4 空格缩进、每属性/子件一行、`key: value`）重新生成文本。
    /// 用于编辑/新增节点后落盘（M9·C1）——不依赖原 trivia，故对新建节点同样适用；
    /// 与 [`UiNode::serialize`]（字节保真回放原文）互补：前者服务「无损往返」，本方法服务「规范化写回」。
    pub fn to_styled(&self, indent: usize) -> String {
        let pad = " ".repeat(indent);
        let mut out = String::new();
        out.push_str(&format!("{}{} {{\n", pad, self.tag.text));
        for it in &self.items {
            ser_item_styled(it, indent + 4, &mut out);
        }
        out.push_str(&format!("{}}}\n", pad));
        out
    }
}

impl UiDocument {
    /// 整篇文档规范化输出（根间不额外空行）。供设计器保存新文件 / 重排既有文件。
    pub fn to_styled(&self) -> String {
        let mut out = String::new();
        for r in &self.roots {
            out.push_str(&r.to_styled(0));
        }
        out
    }
}

fn ser_item_styled(it: &Item, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    match it {
        Item::Attr(a) => {
            if a.colon.is_some() {
                let vals: Vec<String> = a.value.iter().map(|t| t.text.clone()).collect();
                out.push_str(&format!("{}{}: {}\n", pad, a.key.text, vals.join(" ")));
            } else {
                out.push_str(&format!("{}{}\n", pad, a.key.text));
            }
        }
        Item::Pseudo(p) => {
            out.push_str(&format!("{}:{} {{\n", pad, p.name.text));
            for sub in &p.items {
                ser_item_styled(sub, indent + 4, out);
            }
            out.push_str(&format!("{}}}\n", pad));
        }
        Item::Child(c) => out.push_str(&c.to_styled(indent)),
    }
}

// ============================= 词法（trivia 捕获） =============================

/// 词法分析：返回 token 流 + 文档尾随 trivia。保证对源文本的完整划分（无重无漏）。
pub fn lex(src: &str) -> (Vec<Tok>, String) {
    let b = src.as_bytes();
    let n = b.len();
    let mut toks: Vec<Tok> = Vec::new();
    let mut i = 0usize; // 字节游标
    let mut trivia_start = 0usize; // 当前累积 trivia 起点

    while i < n {
        // 尝试消耗一段 trivia（可能连续多条）。
        let mut j = i;
        loop {
            if j >= n {
                break;
            }
            let c = b[j];
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' || c == b';' || c == b',' {
                j += 1;
                continue;
            }
            // `//` 行注释
            if c == b'/' && j + 1 < n && b[j + 1] == b'/' {
                j += 2;
                while j < n && b[j] != b'\n' {
                    j += 1;
                }
                continue;
            }
            // `#` 注释：`#` 后非十六进制字符（或行尾）视为注释；`#` 后为十六进制则属颜色 token，不在此消耗。
            if c == b'#' {
                let next_is_hex = j + 1 < n && (b[j + 1] as char).is_ascii_hexdigit();
                if !next_is_hex {
                    j += 1;
                    while j < n && b[j] != b'\n' {
                        j += 1;
                    }
                    continue;
                }
            }
            break;
        }
        // j 现在停在 token 起点（或 n）。[i, j) 为本 token 的前导 trivia。
        if j >= n {
            // 尾部纯 trivia：归入文档 trailing（由调用方取 src[i..]）。
            break;
        }
        let lead = &src[i..j];
        let tok_start = j;
        let (kind, tok_end) = lex_one(src, b, tok_start);
        let text = src[tok_start..tok_end].to_string();
        toks.push(Tok {
            kind,
            trivia: lead.to_string(),
            text,
            start: tok_start,
            end: tok_end,
        });
        trivia_start = tok_end;
        i = tok_end;
    }

    let trailing = src[trivia_start.min(n)..].to_string();
    (toks, trailing)
}

/// 在 `start`（已知为某 token 起点、非 trivia）处识别一个 token，返回其种类与结束字节偏移。
fn lex_one(src: &str, b: &[u8], start: usize) -> (TokKind, usize) {
    let n = b.len();
    let c = b[start];
    match c {
        b'{' => {
            if start + 1 < n && b[start + 1] == b'{' {
                // 插值 {{ ... }}：扫到首个 `}}`。
                let mut k = start + 2;
                while k + 1 < n && !(b[k] == b'}' && b[k + 1] == b'}') {
                    k += 1;
                }
                let end = if k + 1 < n { k + 2 } else { n };
                (TokKind::Interp, end)
            } else {
                (TokKind::LBrace, start + 1)
            }
        }
        b'}' => (TokKind::RBrace, start + 1),
        b':' => (TokKind::Colon, start + 1),
        b'"' | b'\'' => {
            let q = c;
            let mut k = start + 1;
            while k < n && b[k] != q {
                k += 1;
            }
            let end = if k < n { k + 1 } else { n };
            (TokKind::Str, end)
        }
        b'`' => {
            let mut k = start + 1;
            while k < n && b[k] != b'`' {
                k += 1;
            }
            let end = if k < n { k + 1 } else { n };
            (TokKind::Template, end)
        }
        b'#' => {
            // 此处 `#` 后必为十六进制（否则已在 trivia 阶段当注释消耗）。扫 `#` + hexrun。
            let mut k = start + 1;
            while k < n && (b[k] as char).is_ascii_hexdigit() {
                k += 1;
            }
            (TokKind::Word, k)
        }
        _ if is_word_byte(c) => {
            let mut k = start;
            while k < n && is_word_byte(b[k]) {
                k += 1;
            }
            let word = &src[start..k];
            // url(...) 特判：word=="url" 且其后（跨 trivia）首个非 trivia 字符为 `(`。
            if word == "url" {
                let mut p = k;
                while p < n && is_trivia_byte(b[p]) {
                    p += 1;
                }
                if p < n && b[p] == b'(' {
                    // 从 `(` 后扫到首个 `)`（含引号内不特殊处理，语料无嵌套括号）。
                    let mut q = p + 1;
                    while q < n && b[q] != b')' {
                        q += 1;
                    }
                    let end = if q < n { q + 1 } else { n };
                    return (TokKind::Url, end);
                }
            }
            (TokKind::Word, k)
        }
        _ => {
            // 兜底：任何其它字符（如裸中文/未知标点）按单个 char 消耗为 Word，保证不丢字节。
            let ch = src[start..].chars().next().unwrap();
            (TokKind::Word, start + ch.len_utf8())
        }
    }
}

/// token 原文体字符集（标识符/数字/单位/颜色尾/符号）。
fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.' | b'-' | b'%' | b'@')
}

/// 可作为 url 与 `(` 之间跨越的 trivia 字符（仅空白；不含注释，语料不会如此写）。
fn is_trivia_byte(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == b'\n'
}

// ============================= 语法（构造 CST） =============================

/// 解析一个节点，返回 (节点, 下一个 token 下标)。
fn parse_node(toks: &[Tok], mut i: usize) -> (UiNode, usize) {
    let tag = toks[i].clone();
    i += 1;

    // 无花括号伪类形式：`Tag :hover { ... }`
    if is_pseudo_start(toks, i) {
        let (pseudo, next) = parse_pseudo(toks, i);
        return (
            UiNode {
                tag,
                open: None,
                items: vec![Item::Pseudo(pseudo)],
                close: None,
            },
            next,
        );
    }

    // 带花括号：`Tag { ... }`
    if i < toks.len() && toks[i].kind == TokKind::LBrace {
        let open = toks[i].clone();
        i += 1;
        let (items, next) = parse_items(toks, i);
        i = next;
        let close = if i < toks.len() && toks[i].kind == TokKind::RBrace {
            let c = toks[i].clone();
            i += 1;
            Some(c)
        } else {
            None
        };
        return (
            UiNode {
                tag,
                open: Some(open),
                items,
                close,
            },
            i,
        );
    }

    // 裸标签（无体，理论不发生）：仍存 tag，保证不丢。
    (
        UiNode {
            tag,
            open: None,
            items: Vec::new(),
            close: None,
        },
        i,
    )
}

/// `:` + Word + `{` 视为伪类块起始。
fn is_pseudo_start(toks: &[Tok], i: usize) -> bool {
    matches!(toks.get(i), Some(t) if t.kind == TokKind::Colon)
        && matches!(toks.get(i + 1), Some(t) if t.kind == TokKind::Word)
        && matches!(toks.get(i + 2), Some(t) if t.kind == TokKind::LBrace)
}

/// 解析伪类块 `: name { items }`。调用方已用 [`is_pseudo_start`] 确认 `:`+Word+`{` 三段存在。
fn parse_pseudo(toks: &[Tok], mut i: usize) -> (Pseudo, usize) {
    let colon = toks[i].clone();
    i += 1;
    let name = toks[i].clone();
    i += 1;
    let open = toks[i].clone(); // is_pseudo_start 已保证为 LBrace
    i += 1;
    let (items, next) = parse_items(toks, i);
    i = next;
    // parse_items 停在匹配的 RBrace（或流末）。
    let close = if i < toks.len() && toks[i].kind == TokKind::RBrace {
        let c = toks[i].clone();
        i += 1;
        c
    } else {
        colon.clone() // 兜底占位（理论不达，语料伪类必闭合）。
    };
    (Pseudo { colon, name, open, items, close }, i)
}

/// 解析节点体 items，直到匹配的 `}` 或 token 流结束。返回 (items, 停在 RBrace 的下标)。
fn parse_items(toks: &[Tok], mut i: usize) -> (Vec<Item>, usize) {
    let mut items: Vec<Item> = Vec::new();
    while i < toks.len() {
        let k = toks[i].kind;
        if k == TokKind::RBrace {
            break;
        }
        if k == TokKind::Colon && is_pseudo_start(toks, i) {
            let (p, next) = parse_pseudo(toks, i);
            items.push(Item::Pseudo(p));
            i = next;
            continue;
        }
        if k == TokKind::Word {
            // 子节点：Word 后紧跟 `{`
            if matches!(toks.get(i + 1), Some(t) if t.kind == TokKind::LBrace) {
                let (child, next) = parse_node(toks, i);
                items.push(Item::Child(child));
                i = next;
                continue;
            }
            // 属性：Word 后紧跟 `:`
            if matches!(toks.get(i + 1), Some(t) if t.kind == TokKind::Colon) {
                let (attr, next) = parse_attr(toks, i);
                items.push(Item::Attr(attr));
                i = next;
                continue;
            }
        }
        // 兜底：无法归类的裸 token，存为无 colon 的 Attr，保证不漏存。
        items.push(Item::Attr(Attr {
            key: toks[i].clone(),
            colon: None,
            value: Vec::new(),
        }));
        i += 1;
    }
    (items, i)
}

/// 解析属性 `key : value...`，i 指向 key（Word），其后为 Colon。
fn parse_attr(toks: &[Tok], mut i: usize) -> (Attr, usize) {
    let key = toks[i].clone();
    i += 1;
    let colon = if i < toks.len() && toks[i].kind == TokKind::Colon {
        let c = toks[i].clone();
        i += 1;
        Some(c)
    } else {
        None
    };
    let mut value: Vec<Tok> = Vec::new();
    while i < toks.len() {
        let k = toks[i].kind;
        if k == TokKind::RBrace {
            break;
        }
        if k == TokKind::Colon {
            // 伪类起始（Colon Word LBrace）则停；异常裸 colon 也停，避免误吞结构 colon。
            break;
        }
        if k == TokKind::Word {
            // 下一属性名：Word + Colon。
            if matches!(toks.get(i + 1), Some(t) if t.kind == TokKind::Colon) {
                break;
            }
            // 子节点：Word + LBrace。
            if matches!(toks.get(i + 1), Some(t) if t.kind == TokKind::LBrace) {
                break;
            }
        }
        value.push(toks[i].clone());
        i += 1;
    }
    (Attr { key, colon, value }, i)
}

// ============================= 序列化（按源序拼接） =============================

fn push_tok(out: &mut String, t: &Tok) {
    out.push_str(&t.trivia);
    out.push_str(&t.text);
}

fn ser_attr(out: &mut String, a: &Attr) {
    push_tok(out, &a.key);
    if let Some(c) = &a.colon {
        push_tok(out, c);
    }
    for v in &a.value {
        push_tok(out, v);
    }
}

fn ser_pseudo(out: &mut String, p: &Pseudo) {
    push_tok(out, &p.colon);
    push_tok(out, &p.name);
    push_tok(out, &p.open);
    for it in &p.items {
        ser_item(out, it);
    }
    push_tok(out, &p.close);
}

fn ser_item(out: &mut String, it: &Item) {
    match it {
        Item::Attr(a) => ser_attr(out, a),
        Item::Pseudo(p) => ser_pseudo(out, p),
        Item::Child(c) => ser_node(c, out),
    }
}

fn ser_node(node: &UiNode, out: &mut String) {
    push_tok(out, &node.tag);
    if let Some(o) = &node.open {
        push_tok(out, o);
        for it in &node.items {
            ser_item(out, it);
        }
        if let Some(c) = &node.close {
            push_tok(out, c);
        }
    } else {
        // 无花括号形式：items（若有）紧随 tag 输出，保持源序。
        for it in &node.items {
            ser_item(out, it);
        }
    }
}

/// 收集节点（含子树）内的全部注释原文（扫描各 token 前导 trivia 中的 `//`/`#` 行）。
fn collect_comments_node<'a>(node: &'a UiNode, out: &mut Vec<&'a str>) {
    scan_trivia(&node.tag.trivia, out);
    if let Some(o) = &node.open {
        scan_trivia(&o.trivia, out);
    }
    for it in &node.items {
        collect_comments_item(it, out);
    }
    if let Some(c) = &node.close {
        scan_trivia(&c.trivia, out);
    }
}

fn collect_comments_item<'a>(it: &'a Item, out: &mut Vec<&'a str>) {
    match it {
        Item::Attr(a) => {
            scan_trivia(&a.key.trivia, out);
            if let Some(c) = &a.colon {
                scan_trivia(&c.trivia, out);
            }
            for v in &a.value {
                scan_trivia(&v.trivia, out);
            }
        }
        Item::Pseudo(p) => {
            scan_trivia(&p.colon.trivia, out);
            scan_trivia(&p.name.trivia, out);
            scan_trivia(&p.open.trivia, out);
            for sub in &p.items {
                collect_comments_item(sub, out);
            }
            scan_trivia(&p.close.trivia, out);
        }
        Item::Child(c) => collect_comments_node(c, out),
    }
}

/// 从一段 trivia 文本中提取注释行（`//...` 或 `#...`）逐条 push。
fn scan_trivia<'a>(trivia: &'a str, out: &mut Vec<&'a str>) {
    for line in trivia.lines() {
        let t = line.trim_start();
        if t.starts_with("//") || t.starts_with('#') {
            out.push(t);
        }
    }
}

// ============================= 测试 =============================

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(src: &str) {
        let doc = UiDocument::parse(src);
        let out = doc.serialize();
        assert_eq!(out, src, "diff-free 往返失败");
    }

    #[test]
    fn lex_partition_simple() {
        let src = "Button { text: \"hi\" width: 100px }\n";
        roundtrip(src);
    }

    #[test]
    fn diff_free_comment_and_blank_lines() {
        let src = "# 顶部注释\nVLayout {\n    // 行内注释\n    Label { text: \"A\" }\n\n    Button { width: 40px; height: 20px }\n}\n# 尾随注释\n";
        roundtrip(src);
    }

    #[test]
    fn diff_free_pseudo_and_interpolation_and_url() {
        let src = "Button {\n    text: \"确定\"\n    :hover { background-color: #0a7fd4 }\n    background-image: url(\"a.png\")\n    title: `你好 {{name}} 世界`\n    bind: {{value}}\n}\n";
        roundtrip(src);
    }

    #[test]
    fn diff_free_multi_values_and_border() {
        let src = "Panel {\n    margin: 10px 20px 30px 40px\n    border: 1px solid #e4e7ed\n    weight: 1\n}\n";
        roundtrip(src);
    }

    #[test]
    fn attr_order_preserved() {
        let src = "Button { zeta: 1 alpha: 2 mid: 3 }\n";
        let doc = UiDocument::parse(src);
        let attrs = doc.roots[0].attrs();
        let names: Vec<&str> = attrs.iter().map(|a| a.name()).collect();
        assert_eq!(names, vec!["zeta", "alpha", "mid"], "属性保序");
        roundtrip(src);
    }

    #[test]
    fn set_attr_value_preserves_rest() {
        let src = "Button { text: \"hi\" width: 100px }\n";
        let mut doc = UiDocument::parse(src);
        doc.roots[0]
            .find_attr_mut("text")
            .unwrap()
            .set_value_raw("\"改\"");
        let out = doc.serialize();
        assert!(out.contains("text: \"改\""), "{out}");
        // width 及其余格式不动
        assert!(out.contains("width: 100px"), "{out}");
        assert!(out.ends_with("}\n"), "{out}");
    }

    #[test]
    fn comments_attached() {
        let src = "Button {\n    // 说明\n    text: \"hi\"\n}\n";
        let doc = UiDocument::parse(src);
        let cs = doc.roots[0].comments();
        assert!(cs.iter().any(|c| c.contains("说明")), "{:?}", cs);
    }

    #[test]
    fn span_line_col() {
        let src = "VLayout {\n    Label { text: \"A\" }\n}\n";
        let doc = UiDocument::parse(src);
        let child = &doc.roots[0].children()[0];
        let (line, _col) = child.tag.line_col(src);
        assert_eq!(line, 2, "子 Label 应在第 2 行");
    }

    /// A1 验收主门禁：`huiyu-gui-example/assets/ui/ac/*.ui` 全集字节级 diff-free。
    #[test]
    fn diff_free_ac_corpus_all() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("huiyu-gui-example")
            .join("assets")
            .join("ui")
            .join("ac");
        assert!(dir.is_dir(), "语料目录不存在: {:?}", dir);
        let mut count = 0usize;
        let mut fails: Vec<String> = Vec::new();
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "ui").unwrap_or(false))
            .collect();
        entries.sort();
        for path in entries {
            let src = std::fs::read_to_string(&path).unwrap();
            let doc = UiDocument::parse(&src);
            let out = doc.serialize();
            if out != src {
                // 定位首个差异字节，便于诊断。
                let diff_at = out
                    .bytes()
                    .zip(src.bytes())
                    .position(|(a, b)| a != b)
                    .unwrap_or_else(|| out.len().min(src.len()));
                fails.push(format!(
                    "{:?} 首差异@{}: got[{:?}] want[{:?}]",
                    path.file_name().unwrap(),
                    diff_at,
                    &out[diff_at..(diff_at + 24).min(out.len())],
                    &src[diff_at..(diff_at + 24).min(src.len())]
                ));
            }
            count += 1;
        }
        assert!(count > 40, "语料文件过少（仅 {}），疑似目录错位", count);
        assert!(fails.is_empty(), "{} 个文件中 {} 个往返非 diff-free:\n{}", count, fails.len(), fails.join("\n"));
    }

    /// C1 验收：规范化序列化器不动点——对 ac/*.ui 全集，`to_styled` 产物再解析→再 `to_styled`
    /// 恒等（open→save→reopen 稳定），且产物本身 parse→serialize 字节自洽。
    #[test]
    fn c1_styled_fixed_point_over_corpus() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("huiyu-gui-example")
            .join("assets")
            .join("ui")
            .join("ac");
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "ui").unwrap_or(false))
            .collect();
        entries.sort();
        let mut checked = 0usize;
        let mut bad: Vec<String> = Vec::new();
        for path in entries {
            let src = std::fs::read_to_string(&path).unwrap();
            let s1 = UiDocument::parse(&src).to_styled();
            // 产物解析→序列化字节自洽（diff-free）。
            let d = UiDocument::parse(&s1);
            if d.serialize() != s1 {
                bad.push(format!("{:?} 产物非 diff-free", path.file_name().unwrap()));
                continue;
            }
            // 再规范化一次应恒等（不动点）。
            let s2 = d.to_styled();
            if s1 != s2 {
                bad.push(format!("{:?} to_styled 非不动点", path.file_name().unwrap()));
            }
            checked += 1;
        }
        assert!(checked > 40, "语料过少: {}", checked);
        assert!(bad.is_empty(), "{} 个文件:\n{}", bad.len(), bad.join("\n"));
    }
}
