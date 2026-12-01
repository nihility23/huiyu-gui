//! 文档预览后端（真实实现）。
//!
//! 由 `widget/mod.rs` 的 `#[cfg]` 选择：仅在 **桌面 target 且开启 `preview` feature** 时
//! 顶替 `preview_backend_stub.rs` 编译进来；其余情形组件走桩实现（`render_page` 恒 `None` → 占位）。
//!
//! 契约（与 `preview_backend_stub.rs` 严格同形，`preview.rs` 组件据此**无 `#[cfg]` 分叉**调用）：
//! [`PreviewKind`] / [`RenderedPage`] / [`detect_kind`] / [`render_page`] / `PREVIEW_ENABLED`。
//!
//! 每个后端的真实 API 均在依赖探针阶段核实：
//! - PDF   → `zpdf`：`PdfDocument::open` → `interpret_page` → `cpu::CpuRenderer::render_display_list`
//!   出预乘 RGBA（`premultiplied = true`）。
//! - Word  → `docboss-core/layout/render`：`read(bytes)` → `layout_document(&doc)`（`Page.width/height`
//!   单位为点、`pages.len()` 即精确总页）→ `render_page(&layout, idx, scale)` 出 `Pixmap`
//!   （RGBA 直通、top-left 行主序，`premultiplied = false`）。
//! - Excel → `betteroffice-xlsx`：`Workbook::open` → `sheet_count()`（精确页数）→ `render_sheet` 出
//!   PNG 字节，经 `image` 解码为 RGBA（`premultiplied = false`）。
//! - Markdown → `pulldown-cmark` 解析 + `cosmic-text` 光栅：后端按 `box_h` 把整篇切成虚拟页，只栅格
//!   化当前页（内存有界），`premultiplied = false`。
//!
//! 各后端彼此独立按子 feature 门控：某子开关关闭时，对应 `render_*` 退化为返回 `None` 的同名函数
//! （组件据此画「该类型未启用渲染」占位，不影响其余类型）。

use std::sync::Arc;

/// 文档类型（按 `src` 扩展名探测，或 DSL 显式 `type` 指定）。与桩实现同形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PreviewKind {
    Pdf,
    Word,
    Excel,
    Markdown,
}

/// 渲染好的一页：RGBA 位图 + 页数信息。与桩实现同形。
pub struct RenderedPage {
    /// RGBA8 像素（`w*h*4` 字节），行主序、左上原点。
    pub rgba: Arc<Vec<u8>>,
    pub w: u32,
    pub h: u32,
    /// 文档总页数（分页导航用）。
    pub total_pages: u32,
    /// `rgba` 是否已预乘 alpha（zpdf=true，其余=false）。组件据此选 `ImageData` 构造方式。
    pub premultiplied: bool,
}

/// 该能力在当前构建中启用。
pub const PREVIEW_ENABLED: bool = true;

/// 按扩展名探测文档类型。纯逻辑，与桩实现逐字一致。
pub fn detect_kind(path: &str) -> PreviewKind {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    let ext = ext.split(['?', '#']).next().unwrap_or(ext);
    match ext {
        "pdf" => PreviewKind::Pdf,
        "doc" | "docx" => PreviewKind::Word,
        "xls" | "xlsx" | "xlsm" => PreviewKind::Excel,
        _ => PreviewKind::Markdown,
    }
}

/// 渲染指定页为 RGBA 位图。`page` 为 0 基页序号；`box_w`/`box_h` 为目标**物理像素**尺寸
/// （组件已按 DPI 折算）；`dpi` 供后端按分辨率出图。
#[allow(clippy::too_many_arguments)]
pub fn render_page(
    bytes: &[u8],
    kind: PreviewKind,
    page: u32,
    box_w: u32,
    box_h: u32,
    dpi: f32,
) -> Option<RenderedPage> {
    if bytes.is_empty() || box_w == 0 || box_h == 0 {
        return None;
    }
    match kind {
        PreviewKind::Pdf => render_pdf(bytes, page, box_w, box_h, dpi),
        PreviewKind::Word => render_word(bytes, page, box_w, box_h, dpi),
        PreviewKind::Excel => render_excel(bytes, page, box_w, box_h, dpi),
        PreviewKind::Markdown => render_markdown(bytes, page, box_w, box_h, dpi),
    }
}

/// 目标物理像素下、把 `pt_w × pt_h` 点版面铺满 `box` 的缩放（像素/点）。
fn fit_scale(pt_w: f32, pt_h: f32, box_w: u32, box_h: u32) -> f32 {
    let sw = box_w as f32 / pt_w.max(1.0);
    let sh = box_h as f32 / pt_h.max(1.0);
    sw.min(sh).clamp(0.1, 12.0)
}

/// 解 PNG/JPEG 字节为 RGBA8（Excel 后端出 PNG 用）。
#[cfg(feature = "preview-office")]
fn decode_to_rgba(bytes: &[u8]) -> Option<(u32, u32, Arc<Vec<u8>>)> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some((w, h, Arc::new(img.into_raw())))
}

// ---- PDF：zpdf ------------------------------------------------------------

#[cfg(feature = "preview-pdf")]
fn render_pdf(bytes: &[u8], page: u32, box_w: u32, box_h: u32, _dpi: f32) -> Option<RenderedPage> {
    use zpdf::RenderBackend;
    let doc = zpdf::PdfDocument::open(Arc::<[u8]>::from(bytes)).ok()?;
    let count = doc.page_count();
    if count == 0 {
        return None;
    }
    let idx = (page as usize).min(count - 1);
    let pdf_page = doc.page(idx).ok()?;
    let scale = fit_scale(pdf_page.width() as f32, pdf_page.height() as f32, box_w, box_h);
    let ip = zpdf::interpret_page(&doc, idx, zpdf::PageInterpretOptions::default()).ok()?;
    let mut renderer = zpdf::cpu::CpuRenderer::new()
        .with_fonts(&ip.fonts)
        .with_images(&ip.images);
    let out = renderer.render_display_list(&ip.display_list, scale).ok()?;
    Some(RenderedPage {
        rgba: Arc::new(out.data),
        w: out.width,
        h: out.height,
        total_pages: count as u32,
        premultiplied: true,
    })
}

#[cfg(not(feature = "preview-pdf"))]
fn render_pdf(_: &[u8], _: u32, _: u32, _: u32, _: f32) -> Option<RenderedPage> {
    None
}

// ---- Word：docboss --------------------------------------------------------

#[cfg(feature = "preview-office")]
fn render_word(bytes: &[u8], page: u32, box_w: u32, box_h: u32, _dpi: f32) -> Option<RenderedPage> {
    let doc = docboss_core::read(bytes).ok()?;
    let layout = docboss_layout::layout_document(&doc);
    let count = layout.pages.len();
    if count == 0 {
        return None;
    }
    let idx = (page as usize).min(count - 1);
    let scale = fit_scale(layout.pages[idx].width, layout.pages[idx].height, box_w, box_h);
    let pm = docboss_render::render_page(&layout, idx, scale).ok()?;
    Some(RenderedPage {
        rgba: Arc::new(pm.data),
        w: pm.width,
        h: pm.height,
        total_pages: count as u32,
        premultiplied: false,
    })
}

#[cfg(not(feature = "preview-office"))]
fn render_word(_: &[u8], _: u32, _: u32, _: u32, _: f32) -> Option<RenderedPage> {
    None
}

// ---- Excel：betteroffice-xlsx --------------------------------------------

#[cfg(feature = "preview-office")]
fn render_excel(bytes: &[u8], page: u32, box_w: u32, box_h: u32, _dpi: f32) -> Option<RenderedPage> {
    let wb = betteroffice_xlsx::Workbook::open(bytes).ok()?;
    let count = wb.sheet_count();
    if count == 0 {
        return None;
    }
    let idx = page.min(count as u32 - 1);
    let opts = betteroffice_xlsx::RenderOptions {
        range: None,
        scale: 1.0,
        max_width: Some(box_w),
        max_height: Some(box_h),
    };
    let png = wb.render_sheet(betteroffice_xlsx::SheetId(idx), &opts).ok()?;
    let (w, h, rgba) = decode_to_rgba(&png.bytes)?;
    Some(RenderedPage {
        rgba,
        w,
        h,
        total_pages: count as u32,
        premultiplied: false,
    })
}

#[cfg(not(feature = "preview-office"))]
fn render_excel(_: &[u8], _: u32, _: u32, _: u32, _: f32) -> Option<RenderedPage> {
    None
}

// ---- Markdown：pulldown-cmark + cosmic-text ------------------------------

#[cfg(feature = "preview-markdown")]
fn render_markdown(bytes: &[u8], page: u32, box_w: u32, box_h: u32, dpi: f32) -> Option<RenderedPage> {
    let src = String::from_utf8_lossy(bytes);
    let scale = dpi.max(1.0);
    let w = box_w;
    let h = box_h;
    let margin = (24.0 * scale) as u32;
    let content_w = w.saturating_sub(margin.saturating_mul(2)).max(24) as f32;

    // 布局：量每块高 → 累计 y 与总高（决定虚拟页数）。
    let blocks = md::parse_blocks(&src);
    let mut laid: Vec<md::Laid> = Vec::with_capacity(blocks.len());
    let mut y = margin;
    for b in &blocks {
        let (gap_before, gap_after) = md::block_gaps(b, scale);
        y += gap_before;
        let bh = md::measure_block(b, content_w, scale);
        laid.push(md::Laid { block: b.clone(), y, h: bh });
        y += bh + gap_after;
    }
    let total_h = (y + margin).max(h);
    let total_pages = (total_h as f32 / h as f32).ceil() as u32;
    let total_pages = if total_pages == 0 { 1 } else { total_pages };
    let idx = page.min(total_pages - 1);
    let page_start = idx * h;

    // 仅栅格化当前页（内存有界）：白底 + 与本页区间相交的块。
    let mut buf = vec![255u8; (w as usize).checked_mul(h as usize)?.checked_mul(4)?];
    for l in &laid {
        if l.y + l.h <= page_start || l.y >= page_start + h {
            continue;
        }
        let oy = l.y as i32 - page_start as i32;
        md::draw_block(&mut buf, w, h, &l.block, margin, oy, content_w, scale, l.h);
    }
    Some(RenderedPage {
        rgba: Arc::new(buf),
        w,
        h,
        total_pages,
        premultiplied: false,
    })
}

#[cfg(not(feature = "preview-markdown"))]
fn render_markdown(_: &[u8], _: u32, _: u32, _: u32, _: f32) -> Option<RenderedPage> {
    None
}

/// Markdown → 虚拟分页光栅化：`pulldown-cmark` 取块级结构，`cosmic-text` 量高与栅格。
#[cfg(feature = "preview-markdown")]
mod md {
    use cosmic_text::{
        Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, SwashCache, Weight,
    };
    use once_cell::sync::Lazy;
    use std::sync::Mutex;

    // 全局字体库：FontSystem 构造需扫描系统字体（耗时），进程内建一次；后台线程经 Mutex 复用。
    static FONT_SYSTEM: Lazy<Mutex<FontSystem>> = Lazy::new(|| Mutex::new(FontSystem::new()));

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Kind {
        Heading,
        Paragraph,
        Code,
        Quote,
        Item,
    }

    #[derive(Clone)]
    pub struct Block {
        pub kind: Kind,
        /// Heading 级别（1..=6）；Item 表示列表嵌套深度。
        pub level: u8,
        pub text: String,
    }

    #[derive(Clone)]
    pub struct Laid {
        pub block: Block,
        pub y: u32,
        pub h: u32,
    }

    /// 解析 CommonMark 为块级列表。只依赖 `Event::Start` 界定块边界、忽略 `Event::End`
    /// （行内强调/链接的起止不影响纯文本聚合），从而规避 pulldown-cmark 版本敏感的 `TagEnd` 变体。
    pub fn parse_blocks(md: &str) -> Vec<Block> {
        use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

        fn hl(l: HeadingLevel) -> u8 {
            match l {
                HeadingLevel::H1 => 1,
                HeadingLevel::H2 => 2,
                HeadingLevel::H3 => 3,
                HeadingLevel::H4 => 4,
                HeadingLevel::H5 => 5,
                HeadingLevel::H6 => 6,
            }
        }

        fn flush(cur: &mut Option<Block>, out: &mut Vec<Block>) {
            if let Some(b) = cur.take() {
                if !b.text.trim().is_empty() {
                    out.push(b);
                }
            }
        }

        fn push(cur: &mut Option<Block>, s: &str) {
            if let Some(b) = cur.as_mut() {
                b.text.push_str(s);
            }
        }

        let mut out: Vec<Block> = Vec::new();
        let mut cur: Option<Block> = None;
        let mut list_depth: i32 = 0;
        for ev in Parser::new(md) {
            match ev {
                Event::Start(tag) => {
                    // 行内标签：不动 cur，文本继续并入当前块。
                    if matches!(
                        &tag,
                        Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
                    ) {
                        continue;
                    }
                    // 块内段落：Item/Quote 的正文由嵌套 Paragraph 承载，复用当前块而非新建。
                    let reuse = matches!(
                        cur.as_ref().map(|b| b.kind),
                        Some(Kind::Item) | Some(Kind::Quote)
                    );
                    if matches!(&tag, Tag::Paragraph) && reuse {
                        continue;
                    }
                    flush(&mut cur, &mut out);
                    cur = match tag {
                        Tag::Heading { level, .. } => {
                            Some(Block { kind: Kind::Heading, level: hl(level), text: String::new() })
                        }
                        Tag::Paragraph => Some(Block { kind: Kind::Paragraph, level: 0, text: String::new() }),
                        Tag::CodeBlock(_) => Some(Block { kind: Kind::Code, level: 0, text: String::new() }),
                        Tag::BlockQuote(_) => Some(Block { kind: Kind::Quote, level: 0, text: String::new() }),
                        Tag::List(_) => {
                            list_depth += 1;
                            None
                        }
                        Tag::Item => Some(Block {
                            kind: Kind::Item,
                            level: (list_depth.max(1) - 1) as u8,
                            text: String::new(),
                        }),
                        _ => None,
                    };
                }
                Event::End(TagEnd::List(_)) => list_depth -= 1,
                Event::Text(t) => push(&mut cur, &t),
                Event::Code(t) => push(&mut cur, &t),
                Event::SoftBreak | Event::HardBreak => {
                    if let Some(b) = cur.as_mut() {
                        b.text.push(if b.kind == Kind::Code { '\n' } else { ' ' });
                    }
                }
                Event::Rule => {
                    flush(&mut cur, &mut out);
                    out.push(Block { kind: Kind::Paragraph, level: 0, text: "— — — — — — — — — —".to_string() });
                }
                _ => {}
            }
        }
        flush(&mut cur, &mut out);
        if out.is_empty() {
            out.push(Block { kind: Kind::Paragraph, level: 0, text: md.to_string() });
        }
        out
    }

    pub fn block_gaps(b: &Block, s: f32) -> (u32, u32) {
        let g = (8.0 * s) as u32;
        match b.kind {
            Kind::Heading => ((18.0 * s) as u32, g),
            Kind::Code => ((10.0 * s) as u32, (10.0 * s) as u32),
            Kind::Item => (0, (2.0 * s) as u32),
            _ => (g, g),
        }
    }

    fn block_px(b: &Block, s: f32) -> f32 {
        let base = match b.kind {
            Kind::Heading => match b.level {
                1 => 30.0,
                2 => 24.0,
                3 => 20.0,
                4 => 18.0,
                5 => 16.0,
                _ => 15.0,
            },
            Kind::Code => 14.0,
            _ => 15.0,
        };
        (base * s).max(8.0)
    }

    fn block_attrs(b: &Block) -> Attrs<'static> {
        let a = Attrs::new();
        match b.kind {
            Kind::Heading => a.family(Family::SansSerif).weight(Weight::BOLD),
            Kind::Code => a.family(Family::Monospace).weight(Weight::NORMAL),
            Kind::Quote => a.family(Family::Serif).style(Style::Italic).weight(Weight::NORMAL),
            _ => a.family(Family::SansSerif).weight(Weight::NORMAL),
        }
    }

    fn indent_px(b: &Block, s: f32) -> f32 {
        match b.kind {
            Kind::Item => 18.0 * s * (b.level as f32 + 1.0),
            Kind::Quote => 20.0 * s,
            _ => 0.0,
        }
    }

    fn display_text(b: &Block) -> String {
        match b.kind {
            Kind::Item => format!("•  {}", b.text.trim()),
            _ => b.text.clone(),
        }
    }

    pub fn measure_block(b: &Block, content_w: f32, s: f32) -> u32 {
        let px = block_px(b, s);
        let text = display_text(b);
        if text.trim().is_empty() {
            return (px * 1.2) as u32;
        }
        let wrap = (content_w - indent_px(b, s)).max(16.0);
        let metrics = Metrics::new(px, px * 1.2);
        let mut fs = FONT_SYSTEM.lock().unwrap();
        let mut buf = Buffer::new(&mut fs, metrics);
        let mut buf = buf.borrow_with(&mut fs);
        buf.set_size(Some(wrap), None);
        let attrs = block_attrs(b);
        buf.set_text(&text, &attrs, Shaping::Advanced);
        buf.shape_until_scroll(true);
        let mut bottom = px * 1.2;
        for run in buf.layout_runs() {
            let bot = run.line_top + run.line_height;
            if bot > bottom {
                bottom = bot;
            }
        }
        bottom.ceil().max(px) as u32
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_block(
        buf: &mut Vec<u8>,
        w: u32,
        h: u32,
        b: &Block,
        margin: u32,
        oy: i32,
        content_w: f32,
        s: f32,
        bh: u32,
    ) {
        // 装饰背景（须在文字之前铺）。
        let top = oy.max(0) as u32;
        match b.kind {
            Kind::Code => fill_rect(buf, w, h, margin, top, content_w as u32, bh, [240, 240, 242, 255]),
            Kind::Quote => fill_rect(buf, w, h, margin, top, (3.0 * s) as u32, bh, [150, 150, 160, 255]),
            _ => {}
        }

        let text = display_text(b);
        if text.trim().is_empty() {
            return;
        }
        let px = block_px(b, s);
        let indent = indent_px(b, s);
        let x0 = margin as i32 + indent as i32;
        let wrap = (content_w - indent).max(16.0);
        let metrics = Metrics::new(px, px * 1.2);
        let color = match b.kind {
            Kind::Code => Color::rgb(40, 44, 52),
            Kind::Quote => Color::rgb(90, 90, 100),
            _ => Color::rgb(20, 20, 24),
        };
        let mut fs = FONT_SYSTEM.lock().unwrap();
        let mut bf = Buffer::new(&mut fs, metrics);
        let mut bf = bf.borrow_with(&mut fs);
        bf.set_size(Some(wrap), None);
        let attrs = block_attrs(b);
        bf.set_text(&text, &attrs, Shaping::Advanced);
        bf.shape_until_scroll(true);
        let mut swash = SwashCache::new();
        bf.draw(&mut swash, color, |x, y, gw, gh, c| {
            let (r, g, bl, a) = c.as_rgba_tuple();
            if a == 0 {
                return;
            }
            let inv = 255u16.saturating_sub(a as u16);
            for row in 0..gh as i32 {
                let py = oy + y + row;
                if py < 0 || py as u32 >= h {
                    continue;
                }
                for col in 0..gw as i32 {
                    let pxx = x0 + x + col;
                    if pxx < 0 || pxx as u32 >= w {
                        continue;
                    }
                    let i = (py as usize * w as usize + pxx as usize) * 4;
                    buf[i] = ((inv as u32 * buf[i] as u32 + a as u32 * r as u32) >> 8) as u8;
                    buf[i + 1] = ((inv as u32 * buf[i + 1] as u32 + a as u32 * g as u32) >> 8) as u8;
                    buf[i + 2] = ((inv as u32 * buf[i + 2] as u32 + a as u32 * bl as u32) >> 8) as u8;
                    buf[i + 3] = 255;
                }
            }
        });
    }

    fn fill_rect(buf: &mut Vec<u8>, w: u32, h: u32, x: u32, y: u32, rw: u32, rh: u32, c: [u8; 4]) {
        for row in y..(y + rh).min(h) {
            for col in x..(x + rw).min(w) {
                let i = (row as usize * w as usize + col as usize) * 4;
                buf[i] = c[0];
                buf[i + 1] = c[1];
                buf[i + 2] = c[2];
                buf[i + 3] = c[3];
            }
        }
    }
}
