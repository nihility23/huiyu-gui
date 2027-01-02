//! 通用文本溢出处理
//!
//! 把散落在各文本组件（Label / Button / Tab 页签 / Table 单元格 / List 行）里、历史上
//! 各自为政（且多为「完全不做」）的**省略号截断**与**最大行数**收敛成**唯一一份**实现，
//! 保证同一 `elide` / `max-lines` 声明在六件里行为一致。
//!
//! 换行算法与 `Label::render_multiline``
//! **同源**：逐字累加宽度、放不下即断行（CJK 逐字天然可断、拉丁单词极少中途断开），宽度经
//! `Render::get_text_width` 的**真实字体度量**测量——与渲染侧一致，避免与布局侧启发式
//! （`locate::estimate_text_width`）分叉。

use huiyu_gui_graphics::render::Render;

/// 省略号截断方向。对应 DSL `elide: start | middle | end`（缺省/不识别 = `None` 不截断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Elide {
    /// 不省略（默认）：仅按 `max-lines` 硬截断行数、不加省略号。
    #[default]
    None,
    /// 头部省略：`…剩余文本`。
    Start,
    /// 中间省略：`开头…结尾`。
    Middle,
    /// 尾部省略：`文本内容…`（最常见）。
    End,
}

impl Elide {
    /// 解析 DSL 字符串（大小写不敏感、`trim`）；不识别一律落 [`Elide::None`]，绝不 panic。
    pub fn from_dsl(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "start" => Elide::Start,
            "middle" => Elide::Middle,
            "end" => Elide::End,
            _ => Elide::None,
        }
    }

    /// 是否需要在截断处补省略号。
    pub fn is_active(self) -> bool {
        !matches!(self, Elide::None)
    }
}

/// 省略号字形（U+2026 HORIZONTAL ELLIPSIS）。
const ELLIPSIS: &str = "\u{2026}";

/// 按宽度软换行、截断到 `max_lines` 行，并对末行按 `mode` 施加省略号，返回最终要绘制的行。
///
/// - `max_w`：可用宽度（逻辑像素）；`<= 0` 由内部钳到 `1.0`，调用方无需先判。
/// - `max_lines`：`None` 不限行数；`Some(n)`（`n >= 1`）最多 `n` 行，超出即截断。`Some(0)` 视为不限
///   （与组件字段「0=不限」口径一致）。
/// - `mode`：省略号方向；[`Elide::None`] 时只做行数硬截断、不加省略号。
///
/// 语义（供六件与文档引用、并被本模块单测钉住）：
/// 1. 先按 `\n` 分段 + 逐字软换行得到自然行序列（与 `render_multiline` 同式，零回归）；
/// 2. `max_lines` 截断行数——内容从**底部**移除；
/// 3. 需要截断（行数被 `max_lines` 砍掉，**或**末行自身宽度超过 `max_w`）且 `mode` 生效时，
///    对**末行**加省略号：多行被砍的场景强制按 `End` 语义（内容在下方被裁），单行/首行场景按请求的 `mode`；
/// 4. 宽度足以容纳全部内容时原样返回、不加任何省略号。
pub fn wrap_and_elide(
    render: &dyn Render,
    text: &str,
    font_size: f32,
    max_w: f32,
    max_lines: Option<usize>,
    mode: Elide,
) -> Vec<String> {
    let max_w = max_w.max(1.0);
    let width_of = |s: &str| render.get_text_width(s, font_size);

    // 1) 逐字软换行（与 render_multiline 同源）。
    let mut lines: Vec<String> = Vec::new();
    for seg in text.split('\n') {
        let mut cur = String::new();
        let mut cur_w = 0.0f32;
        for ch in seg.chars() {
            let mut buf = [0u8; 4];
            let cw = width_of(ch.encode_utf8(&mut buf));
            if !cur.is_empty() && cur_w + cw > max_w {
                lines.push(std::mem::take(&mut cur));
                cur_w = 0.0;
            }
            cur.push(ch);
            cur_w += cw;
        }
        lines.push(cur);
    }

    // 2) max_lines 截断（0/None 不限）。
    let cap = match max_lines {
        Some(n) if n > 0 => Some(n),
        _ => None,
    };

    // 单行 + 省略号：直接对整段文本做单行省略（**不预折行**）。
    // 若先按宽度软折行再截到首行，Start/Middle 只会作用在「首个折行块」而非全串——
    // 于是 `elide: start` 的单行 Label 会显示前半段并被头部省略号误伤。整段直接省略才符合直觉。
    if cap == Some(1) && mode.is_active() {
        if width_of(text) <= max_w + 0.5 {
            return vec![text.to_string()];
        }
        return vec![elide_line(render, text, font_size, max_w, mode)];
    }

    let truncated = if let Some(n) = cap {
        if lines.len() > n {
            lines.truncate(n);
            true
        } else {
            false
        }
    } else {
        false
    };

    // 3) 末行省略号。
    if !mode.is_active() {
        return lines;
    }
    let last_needs_ellipsis = match lines.last() {
        Some(last) => truncated || width_of(last) > max_w + 0.5,
        None => false,
    };
    if !last_needs_ellipsis {
        return lines;
    }
    // 多行被截断 ⇒ 内容在下方消失 ⇒ 末行按 End 语义；否则（单行 / 首行自身超宽）用请求方向。
    let eff = if truncated && lines.len() > 1 { Elide::End } else { mode };
    let last = lines.pop().unwrap_or_default();
    lines.push(elide_line(render, &last, font_size, max_w, eff));
    lines
}

/// 把单行 `s` 缩到 `max_w` 内并按 `mode` 放省略号。假设调用方已确认需要省略号。
fn elide_line(render: &dyn Render, s: &str, font_size: f32, max_w: f32, mode: Elide) -> String {
    let ell_w = render.get_text_width(ELLIPSIS, font_size);
    // 连省略号本身都放不下：退化为空串（宁可不出字，也不越界）。
    if max_w < ell_w {
        return String::new();
    }
    let chars: Vec<char> = s.chars().collect();
    let width_of = |c: char| {
        let mut buf = [0u8; 4];
        render.get_text_width(c.encode_utf8(&mut buf), font_size)
    };
    match mode {
        Elide::End => {
            let mut out = String::new();
            let mut w = 0.0f32;
            for &c in &chars {
                let cw = width_of(c);
                if w + cw + ell_w > max_w {
                    break;
                }
                out.push(c);
                w += cw;
            }
            out.push_str(ELLIPSIS);
            out
        }
        Elide::Start => {
            let mut kept: Vec<char> = Vec::new();
            let mut w = 0.0f32;
            for &c in chars.iter().rev() {
                let cw = width_of(c);
                if w + cw + ell_w > max_w {
                    break;
                }
                kept.push(c);
                w += cw;
            }
            kept.reverse();
            let mut out = String::from(ELLIPSIS);
            out.extend(kept);
            out
        }
        Elide::Middle => {
            let half = (max_w - ell_w) / 2.0;
            let mut head = String::new();
            let mut hw = 0.0f32;
            let mut split = 0usize;
            for (i, &c) in chars.iter().enumerate() {
                let cw = width_of(c);
                if hw + cw > half {
                    split = i;
                    break;
                }
                head.push(c);
                hw += cw;
                split = i + 1;
            }
            let mut tail: Vec<char> = Vec::new();
            let mut tw = 0.0f32;
            for &c in chars[split..].iter().rev() {
                let cw = width_of(c);
                // 尾部预算须扣掉已用的头部宽 hw 与省略号 ell_w，否则 head+…+tail 总宽越界。
                if hw + tw + cw + ell_w > max_w {
                    break;
                }
                tail.push(c);
                tw += cw;
            }
            tail.reverse();
            head.push_str(ELLIPSIS);
            head.extend(tail);
            head
        }
        Elide::None => s.to_string(),
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/text_overflow.rs");
