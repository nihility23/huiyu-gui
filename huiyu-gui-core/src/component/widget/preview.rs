//! 文档预览组件（Preview）——真实视觉页面渲染（桌面优先）
//!
//! 把 pdf / word / excel / markdown 按 `src` 扩展名（或显式 `type`）分派到
//! [`preview_backend`] 的纯 Rust 后端，渲染成 RGBA 页面位图，经
//! `render.draw_shape(Shape::Image(..))` 画进软件帧缓冲——与 `Image`/`Video` **完全同源**的
//! 渲染模型（不走任何平台原生视图）。
//!
//! 组件本身**无条件编译**（不因 feature / 平台分叉工厂、布局、热重载链路）：非桌面或未开
//! `preview` feature 时，[`preview_backend`] 由 `mod.rs` 的 `#[path]` 换成桩（`render_page`
//! 恒 `None`、`PREVIEW_ENABLED=false`），组件据此退化为「占位色块 + 一行提示」——对齐
//! `Html`/`Video` 既有降级范式，零回归。
//!
//! 渲染模型（仿 `image.rs` 的后台解码 + 全局缓存管线）：
//! - 按物理像素（DPI 折算后的 `dst_w×dst_h`）出图，避免逻辑分辨率位图被上采样发虚；
//! - 全局页缓存 [`PAGE_CACHE`] 以 `(路径,类型,页,宽,高)` 为键跨整树重建复用，FIFO 预算淘汰；
//! - 后台线程读字节 → `render_page` → 写缓存 → 投递 `RenderRequest` 唤醒重绘；[`INFLIGHT`]
//!   去重同键只起一个线程，[`FAILED`] 记录已尝试失败的键避免每帧重排线程；
//! - 惰性渲染：只栅格化当前可见页，不一次性渲染整本（大文档内存有界）。
//!
//! 交互（`is_interactive=true`）：滚轮上/下翻页、`show_toolbar` 时点工具栏 ‹ ›、
//! `PageUp/PageDown/Home/End` 键翻页；翻页改 `page` → 标脏 + 派发 `@change`（值=当前页）；
//! 首次取到页面后由后续任一交互事件冲刷一次 `@load`（对齐 Video 的 best-effort `@load`）。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

use crate::component::widget::image::ImageFit;
use crate::component::widget::preview_backend::{
    PreviewKind, RenderedPage, detect_kind, PREVIEW_ENABLED, render_page,
};
use crate::component::widget::widget_trait::Widget;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

/// 页缓存字节预算：一页按显示物理分辨率出图约 1~4 MB，64MB 容纳数十页同时约束常驻内存。
/// 与 `image.rs` 的 `SCALED_CACHE_BUDGET` 同一思路，超预算从最早插入的一条开始 FIFO 淘汰。
const PAGE_CACHE_BUDGET: usize = 64 * 1024 * 1024;

/// 缓存 / 去重键：`(源路径, 类型判别码, 页序号, 物理宽, 物理高)`。
/// 含类型码是因为同一路径可被显式 `type` 改判类型；含物理宽高是因为换 DPI/尺寸需重渲染。
type PageKey = (String, u8, u32, u32, u32);

/// 类型 → 判别码（进缓存键用，避免给 `PreviewKind` 派生 `Hash`）。
fn kind_code(kind: PreviewKind) -> u8 {
    match kind {
        PreviewKind::Pdf => 0,
        PreviewKind::Word => 1,
        PreviewKind::Excel => 2,
        PreviewKind::Markdown => 3,
    }
}

/// 全局页缓存：`(路径,类型,页,尺寸) -> 已渲染页`。整树重建后新实例据此跨访问复用同一位图。
static PAGE_CACHE: Lazy<Mutex<PageCacheStore>> = Lazy::new(|| Mutex::new(PageCacheStore::default()));

/// [`PAGE_CACHE`] 的存储：map + FIFO 淘汰队列 + 当前占用字节数（结构对齐 `image.rs`）。
#[derive(Default)]
struct PageCacheStore {
    map: HashMap<PageKey, Arc<RenderedPage>>,
    /// 插入顺序队列，超预算时从队首淘汰
    order: VecDeque<PageKey>,
    /// 当前占用字节数（各缓存页 rgba 长度之和）
    total_bytes: usize,
}

impl PageCacheStore {
    fn get(&self, key: &PageKey) -> Option<Arc<RenderedPage>> {
        self.map.get(key).map(Arc::clone)
    }

    fn insert(&mut self, key: PageKey, page: Arc<RenderedPage>) {
        let bytes = page.rgba.len();
        if let Some(old) = self.map.insert(key.clone(), Arc::clone(&page)) {
            self.total_bytes = self.total_bytes.saturating_sub(old.rgba.len());
        } else {
            self.order.push_back(key);
        }
        self.total_bytes += bytes;
        while self.total_bytes > PAGE_CACHE_BUDGET {
            match self.order.pop_front() {
                Some(k) => {
                    if let Some(v) = self.map.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(v.rgba.len());
                    }
                }
                None => break,
            }
        }
    }
}

use once_cell::sync::Lazy;

/// 正在后台渲染的键集合（去重）：同一路径同页同尺寸在渲染完成前只起一个线程，
/// 避免被屏上多个 `Preview` 或逐帧重绘各自 spawn 一份重复渲染。
#[cfg(not(target_arch = "wasm32"))]
static INFLIGHT: Lazy<Mutex<HashSet<PageKey>>> = Lazy::new(|| Mutex::new(HashSet::new()));

/// 已尝试且失败的键集合：挡掉「文件缺失 / 渲染返回 None」导致的每帧重排后台线程。
/// 成功渲染后从本表摘除（下次换尺寸/页会重新尝试一次）。规模受不同失败键数约束。
#[cfg(not(target_arch = "wasm32"))]
static FAILED: Lazy<Mutex<HashSet<PageKey>>> = Lazy::new(|| Mutex::new(HashSet::new()));

/// 文档预览控件。
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Preview {
    /// 控件 x 坐标
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 显示区域宽度
    pub width: f32,
    /// 显示区域高度
    pub height: f32,
    /// 页面适配模式（复用 `ImageFit`；默认 Contain 让整页可见）
    pub fit: ImageFit,
    /// 背景色（页面加载前 / 留白处填充；支持纯色与渐变）
    pub background_color: Option<ColorStyle>,
    /// 当前页（0 基）。可 `{{}}` 绑定；翻页方法写它、绑定回推亦写它，渲染据它取页。
    pub page: u32,
    /// 是否在底部绘制翻页工具栏（‹ 页/总 ›）。
    pub show_toolbar: bool,
    /// 文档源路径（走方法型 setter `set_src`，需读字节 + 后台渲染，不参与字段宏）。
    #[bind(skip)]
    pub src: Option<String>,
    /// 文档类型（`set_src` 按扩展名探测，或 DSL `type` 显式覆盖）。
    #[bind(skip)]
    pub kind: PreviewKind,
    /// 文档总页数：首次成功渲染后由后端回报（PDF/Word/Excel 精确；Markdown 按内容高度推算）。
    #[bind(skip)]
    total_pages: Cell<u32>,
    /// 当前持有并展示的已渲染页（`render(&self)` 经 `ensure_page_ready` 从缓存非阻塞回填）。
    #[bind(skip)]
    rendered: RefCell<Option<Arc<RenderedPage>>>,
    /// 与 `rendered` 对应的缓存键，用于判定持有的页是否即当前请求（page/尺寸变化即失效）。
    #[bind(skip)]
    held_key: RefCell<Option<PageKey>>,
    /// 当前请求是否已判失败（缓存/渲染皆未命中且键在 FAILED 内）。
    #[bind(skip)]
    load_error: Cell<bool>,
    /// 首次取到页面后置位，待后续任一交互事件冲刷成一次 `@load`。
    #[bind(skip)]
    pending_load: Cell<bool>,
    /// 是否已派发过 `@load`（换 src 复位；一个源只 announce 一次，翻页不再重复 @load）。
    #[bind(skip)]
    announced_load: Cell<bool>,
}

impl Preview {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            fit: ImageFit::Contain,
            background_color: None,
            page: 0,
            show_toolbar: false,
            src: None,
            kind: PreviewKind::Markdown,
            total_pages: Cell::new(0),
            rendered: RefCell::new(None),
            held_key: RefCell::new(None),
            load_error: Cell::new(false),
            pending_load: Cell::new(false),
            announced_load: Cell::new(false),
        }
    }

    /// 设置文档源：空串 = 未指定（清空、不渲染占位/loading，对齐 Image）；否则探测类型、
    /// 清当前持有页与状态，令下一次 render 据新 `page`/尺寸从缓存拾取或起后台渲染。
    pub fn set_src(&mut self, path: &str) {
        if path.trim().is_empty() {
            self.src = None;
            self.kind = PreviewKind::Markdown;
            self.clear_held();
            self.total_pages.set(0);
            self.announced_load.set(false);
            self.pending_load.set(false);
            return;
        }
        self.src = Some(path.to_string());
        self.kind = detect_kind(path);
        self.clear_held();
        self.load_error.set(false);
        self.total_pages.set(0);
        self.announced_load.set(false);
        self.pending_load.set(false);
    }

    /// 清空当前持有页与键（换源 / 换页后令 `ensure_page_ready` 重新判定与拾取）。
    fn clear_held(&mut self) {
        *self.rendered.borrow_mut() = None;
        *self.held_key.borrow_mut() = None;
    }

    /// DSL `type` 显式覆盖类型（pdf/word/excel/markdown 及常见扩展名别名）；未知串保持探测结果。
    fn apply_type(&mut self, raw: &str) {
        let k = match raw.trim().to_ascii_lowercase().as_str() {
            "pdf" => PreviewKind::Pdf,
            "doc" | "docx" | "word" => PreviewKind::Word,
            "xls" | "xlsx" | "xlsm" | "excel" => PreviewKind::Excel,
            "md" | "markdown" => PreviewKind::Markdown,
            _ => return,
        };
        self.kind = k;
    }

    /// 渲染前非阻塞确保当前页就绪：命中缓存即回填 `rendered` 并（首次）置 `pending_load`；
    /// 未命中且能力启用、未失败、未在进行中则起后台线程（同一键全局去重）。全程只读锁 + Arc 克隆。
    fn ensure_page_ready(&self, tw: u32, th: u32, dpi: f32) {
        let Some(path) = self.src.as_ref() else { return };
        let key: PageKey = (path.clone(), kind_code(self.kind), self.page, tw, th);
        // 已持有当前键对应的页 → 无需任何动作（逐帧重绘走这条快路径）。
        if let Some(hk) = self.held_key.borrow().as_ref() {
            if *hk == key {
                return;
            }
        }
        // 缓存命中：回填并回报总页数；首次取到页面置 pending_load（待交互冲刷 @load）。
        if let Some(page) = PAGE_CACHE.lock().unwrap().get(&key) {
            self.total_pages.set(page.total_pages.max(1));
            *self.rendered.borrow_mut() = Some(page);
            *self.held_key.borrow_mut() = Some(key);
            self.load_error.set(false);
            if !self.announced_load.get() {
                self.pending_load.set(true);
            }
            return;
        }
        // 未命中：桌面 + 能力启用时按需起后台渲染（去重 + 失败护栏）。
        #[cfg(not(target_arch = "wasm32"))]
        {
            if !PREVIEW_ENABLED {
                return;
            }
            if FAILED.lock().unwrap().contains(&key) {
                self.load_error.set(true);
                return;
            }
            if INFLIGHT.lock().unwrap().insert(key.clone()) {
                Self::spawn_render(key, self.kind, self.page, tw, th, dpi);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            // Web：无后台线程 + 桩后端（render_page 恒 None），如实显示占位，不反复拾取。
            let _ = (dpi, &key);
        }
    }

    /// 起后台线程渲染指定键（同键进程内只起一个）。线程内读字节 → `render_page` → 写缓存 /
    /// 记失败 → 移出 in-flight → 投递 `RenderRequest` 唤醒重绘。只碰本模块互斥量与既有 UI 通道。
    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_render(key: PageKey, kind: PreviewKind, page: u32, tw: u32, th: u32, dpi: f32) {
        std::thread::spawn(move || {
            let path = key.0.clone();
            let outcome = match huiyu_gui_common::asset::global_provider().load(&path) {
                Ok(bytes) => render_page(&bytes, kind, page, tw, th, dpi),
                Err(_) => None,
            };
            match outcome {
                Some(rp) => {
                    PAGE_CACHE.lock().unwrap().insert(key.clone(), Arc::new(rp));
                    FAILED.lock().unwrap().remove(&key);
                }
                None => {
                    FAILED.lock().unwrap().insert(key.clone());
                }
            }
            INFLIGHT.lock().unwrap().remove(&key);
            // 唤醒 UI：投递一次重绘，令 render 经 ensure_page_ready 拾取渲染结果。
            if let Some(sender) = crate::app::app::Application::get_ui_sender() {
                if let Some(window_id) = crate::app::app::Application::get_current_window_id() {
                    let _ = sender.send(crate::event::UiMessage::RenderRequest(window_id));
                }
            }
        });
    }

    /// 按 `fit` 计算页面位图在控件矩形内的绘制矩形（逻辑像素）。
    fn draw_rect(&self, iw: f32, ih: f32) -> (f32, f32, f32, f32) {
        let (w, h) = (self.width, self.height);
        if iw <= 0.0 || ih <= 0.0 {
            return (self.x, self.y, w, h);
        }
        match self.fit {
            ImageFit::Fill => (self.x, self.y, w, h),
            ImageFit::Cover => {
                let s = (w / iw).max(h / ih);
                let (dw, dh) = (iw * s, ih * s);
                (self.x + (w - dw) / 2.0, self.y + (h - dh) / 2.0, dw, dh)
            }
            ImageFit::FitWidth => {
                let s = w / iw;
                let dh = ih * s;
                (self.x, self.y + (h - dh) / 2.0, w, dh)
            }
            ImageFit::FitHeight => {
                let s = h / ih;
                let dw = iw * s;
                (self.x + (w - dw) / 2.0, self.y, dw, h)
            }
            // Contain / ScaleDown / None：等比完整显示、居中（None 对整页而言与 Contain 同义）。
            _ => {
                let s = (w / iw).min(h / ih);
                let (dw, dh) = (iw * s, ih * s);
                (self.x + (w - dw) / 2.0, self.y + (h - dh) / 2.0, dw, dh)
            }
        }
    }

    /// 工具栏矩形（底部一条，`show_toolbar` 时高 28 逻辑像素）。
    fn toolbar_rect(&self) -> (f32, f32, f32, f32) {
        const BAR_H: f32 = 28.0;
        let h = BAR_H.min(self.height);
        (self.x, self.y + self.height - h, self.width, h)
    }

    /// 翻到指定页（钳制到 `[0, total-1]`）；返回是否发生变化。
    pub fn goto_page(&mut self, target: u32) -> bool {
        let total = self.total_pages.get();
        let clamped = if total == 0 { target } else { target.min(total - 1) };
        if clamped != self.page {
            self.page = clamped;
            true
        } else {
            false
        }
    }

    /// 滚轮翻页：正增量（向上滚）= 上一页，负增量 = 下一页。返回是否翻页。
    pub fn wheel_page(&mut self, delta_y: f32) -> bool {
        if self.total_pages.get() == 0 || delta_y.abs() < 0.5 {
            return false;
        }
        if delta_y > 0.0 {
            self.goto_page(self.page.saturating_sub(1))
        } else {
            self.goto_page(self.page + 1)
        }
    }

    /// 工具栏点击翻页：命中底部条左/右三分之一分别上/下一页。返回是否翻页。
    pub fn click_page(&mut self, x: f32, y: f32) -> bool {
        if !self.show_toolbar || self.total_pages.get() == 0 {
            return false;
        }
        let (bx, by, bw, bh) = self.toolbar_rect();
        if x < bx || x > bx + bw || y < by || y > by + bh {
            return false;
        }
        let third = bw / 3.0;
        if x < bx + third {
            self.goto_page(self.page.saturating_sub(1))
        } else if x > bx + 2.0 * third {
            self.goto_page(self.page + 1)
        } else {
            false
        }
    }

    /// 键盘翻页：PageDown/↓/→ 下一页，PageUp/↑/← 上一页，Home/End 首/末页。返回是否翻页。
    pub fn key_page(&mut self, key: &str) -> bool {
        match key {
            "PageDown" | "ArrowDown" | "ArrowRight" => self.wheel_page(-1.0),
            "PageUp" | "ArrowUp" | "ArrowLeft" => self.wheel_page(1.0),
            "Home" => self.goto_page(0),
            "End" => {
                let total = self.total_pages.get();
                if total == 0 {
                    false
                } else {
                    self.goto_page(total - 1)
                }
            }
            _ => false,
        }
    }

    /// 取走「首次加载完成」旗标：置位过则返回一次 true 并复位（供事件派发点冲刷 `@load`）。
    pub fn take_pending_load(&self) -> bool {
        if self.pending_load.get() {
            self.pending_load.set(false);
            self.announced_load.set(true);
            true
        } else {
            false
        }
    }

    /// 画一行居中文案（加载中 / 失败 / 未启用占位）。
    fn draw_hint(&self, render: &mut dyn Render, msg: &str, color: Color) {
        let tx = (self.x + (self.width - (msg.chars().count() as f32) * 7.0) / 2.0).max(self.x + 4.0);
        let ty = (self.y + (self.height - 14.0) / 2.0).max(self.y + 4.0);
        let text = Text::new(tx as i32, ty as i32, msg.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
        let draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw)));
    }
}

impl Widget for Preview {
    fn render(&self, render: &mut dyn Render) {
        let sf = render.get_scale_factor().max(1.0);
        let tw = (self.width * sf).round().max(1.0) as u32;
        let th = (self.height * sf).round().max(1.0) as u32;
        self.ensure_page_ready(tw, th, sf);

        // 背景（页面就绪前的留白 / 未指定底色时的浅灰）。
        let bg = self
            .background_color
            .clone()
            .unwrap_or(ColorStyle::Color(Color::rgb(240, 240, 243)));
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            bg_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(bg)),
        )));

        let held = self.rendered.borrow().clone();
        if let Some(page) = held {
            if page.w > 0 && page.h > 0 {
                let (dx, dy, dw, dh) = self.draw_rect(page.w as f32, page.h as f32);
                let img = if page.premultiplied {
                    ImageData::new_premultiplied(Arc::clone(&page.rgba), page.w, page.h, dx, dy, dw, dh)
                } else {
                    ImageData::new(Arc::clone(&page.rgba), page.w, page.h, dx, dy, dw, dh)
                };
                // 裁剪到控件矩形（Cover / 溢出时不越界）。
                render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
                render.draw_shape(Shape::Image(img));
                render.pop_clip();
            }
        } else if self.src.is_some() {
            // 无当前页数据：区分「未启用能力 / 加载失败 / 加载中」三种占位文案。
            if !PREVIEW_ENABLED {
                self.draw_hint(render, "预览能力未启用", Color::rgb(150, 150, 160));
            } else if self.load_error.get() {
                self.draw_hint(render, "文档加载失败", Color::rgb(200, 110, 110));
            } else {
                self.draw_hint(render, "文档加载中…", Color::rgb(150, 150, 160));
            }
        }

        // 工具栏绘制于最上层（z-order 之上，对齐「组件内弹层须在 render 末尾绘制」）。
        if self.show_toolbar {
            let (bx, by, bw, bh) = self.toolbar_rect();
            let bar = Rectangle::new(bx as i32, by as i32, bw as i32, bh as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(
                bar,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(20, 20, 24, 170)))),
            )));
            let total = self.total_pages.get().max(if self.src.is_some() { 1 } else { 0 });
            let label = format!("‹  {} / {}  ›", self.page + 1, total);
            let lx = (bx + (bw - (label.chars().count() as f32) * 7.0) / 2.0).max(bx + 4.0);
            let ly = (by + (bh - 13.0) / 2.0).max(by + 2.0);
            let text = Text::new(lx as i32, ly as i32, label)
                .with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
            let draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(235, 235, 240))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw)));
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn is_interactive(&self) -> bool {
        true
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // src 走方法型 setter（读字节 + 后台渲染）；type 为显式类型覆盖；fit 为枚举需字符串映射。
        match attr_name {
            "src" => {
                self.set_src(value);
                return;
            }
            "type" => {
                self.apply_type(value);
                // 类型改变可能影响渲染分派，令下一次 render 重取（不清 src）。
                *self.held_key.borrow_mut() = None;
                return;
            }
            "fit" => {
                self.fit = match value {
                    "contain" | "Contain" => ImageFit::Contain,
                    "cover" | "Cover" => ImageFit::Cover,
                    "fill" | "Fill" => ImageFit::Fill,
                    "fit-width" | "FitWidth" => ImageFit::FitWidth,
                    "fit-height" | "FitHeight" => ImageFit::FitHeight,
                    "none" | "None" => ImageFit::None,
                    _ => ImageFit::Contain,
                };
                return;
            }
            _ => {}
        }
        // 其余可解析字段（page / show-toolbar / background-color）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}
