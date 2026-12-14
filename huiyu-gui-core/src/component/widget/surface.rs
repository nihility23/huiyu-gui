//! 曲面控件模块（Surface）
//!
//! 仿 Android `SurfaceView` 的设计：在视图层级中嵌入一块**独立的绘制曲面**，
//! 拥有自己的缓冲与生命周期，适合承载需要高频/自定义绘制的区域
//! （实时曲线、动画帧、类视频画面等），与相邻普通组件的绘制彼此隔离。
//!
//! 与 [`canvas`](super::canvas) 的区别：
//! - Canvas 是「命令录制型」画布，调用即入队、渲染时直接输出；
//! - Surface 采用 Android SurfaceView 的**双缓冲 + lock/post** 模型：
//!   绘制命令写入「后备缓冲」，调用 [`Surface::unlock_canvas_and_post`] 提交后才
//!   交换到「前台缓冲」并标脏重绘，从而避免半帧撕裂；并显式管理
//!   `created / changed / destroyed` 生命周期，销毁后不再输出内容。
//!
//! **高频刷新（视频 / 摄像头）**：在 wgpu 后端可叠加 GPU **流层**通道
//! （[`StreamSurface`](huiyu_gui_graphics::render::StreamSurface)）——DSL 里加一行
//! `stream: "true"`，`set_frame_premultiplied` 的像素即改走层自持纹理，仅在
//! present 时与 UI 合成一次，完全绕过 UI 光栅通道；同时提供
//! [`Surface::stream_handle`] 让**生产者线程**（解码 / 采集）长期持有句柄、
//! **脱离 widget `Arc<Mutex<..>>` 锁** 直送帧，天然匹配 30/60/120 FPS 高频提交。
//! 后端不支持流层时（tiny-skia / vello_cpu / wasm / ios / android）自动回落到
//! CPU 双缓冲通路，行为与升级前完全一致，业务代码无需分支。
//!
//! **能力上限（无需配置）**：Surface 本身按调用节拍原样提交每一帧，节流与合批由
//! 生产者自行决定——
//! - **CPU 后端**：单格 1080p → 单元格双线性缩放约 1-2ms + 增量脏区 present ≈ 20ms，
//!   33ms 预算富余，稳扛 30 FPS；多格并发达标需按每格分辨率再打折（720p 以下同样 30）。
//! - **GPU 后端**（wgpu + `stream: "true"` 挂接成功）：`push_frame` 只做一次
//!   CPU memcpy 到 ring slot，present 门按 `stream_has_pending` 独立放行，
//!   实际帧率受屏 vsync 封顶（60Hz 屏 → 60 FPS，120Hz 屏 → 120 FPS）。

use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::render::{Render, StreamHandle, StreamSurface};
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use std::sync::Arc;

/// 曲面生命周期状态（对应 Android `SurfaceHolder.Callback` 的三种回调时机）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceState {
    /// 曲面尚未创建（视图刚挂载、尚未取得有效尺寸前）
    Uncreated,
    /// 曲面有效，可锁定并绘制
    Created,
    /// 曲面已销毁，缓冲被释放，不再输出任何内容
    Destroyed,
}

/// 图像/视频帧在曲面上的适配模式（决定 [`Surface::set_frame`] 的缩放与对齐）；
/// 语义与 CSS `object-fit` 一致，可经 DSL `fit: "contain"` 等设定。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SurfaceFit {
    /// 等比缩放至**完全可见**（长边贴边、短边留白居中）——摄像头/视频预览默认。
    #[default]
    Contain,
    /// 等比缩放至**完全覆盖**曲面（可能裁掉超出部分），中心对齐。
    Cover,
    /// 非等比拉伸铺满曲面（改变宽高比）。
    Fill,
    /// 按源像素尺寸居中显示，**不缩放**（可能溢出被裁剪到曲面矩形）。
    None,
}

impl SurfaceFit {
    /// 解析 DSL / 命令式字符串（大小写不敏感、支持首尾空白）；未知值返回 `None`。
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "contain" => Some(Self::Contain),
            "cover" => Some(Self::Cover),
            "fill" => Some(Self::Fill),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    /// [`parse`](Self::parse) 的反向映射：把档位登记给 GPU 流层
    /// （[`StreamHandle::set_fit`](huiyu_gui_graphics::render::StreamHandle::set_fit)）时用，
    /// 两侧共用同一张词表，杜绝「这里写 cover、后端认不出」的静默失配（`advice §6.3`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contain => "contain",
            Self::Cover => "cover",
            Self::Fill => "fill",
            Self::None => "none",
        }
    }
}

/// 曲面控件
///
/// 拥有独立的后备/前台双缓冲绘制列表，通过生命周期状态机控制是否可绘制与可见。
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Surface {
    /// UI 中声明的 id 名（多曲面场景按此分发各自的绘制逻辑）
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[bind(skip)]
    pub background_color: Option<ColorStyle>,
    #[bind(skip)]
    pub border_color: Option<ColorStyle>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// 层级提示：true 表示希望悬浮在窗口内容之上。
    /// 本框架为单渲染通道，实际叠放次序由 `.ui` 声明顺序决定；此字段作为
    /// 支持独立曲面后端的合成提示保留，可经运行时属性 `z-order-on-top` 更新。
    pub z_order_on_top: bool,
    /// GPU 流层的合成次序（DSL `below-ui: true`）：默认 `false`，流层画在 UI 画面之上
    /// （历史行为，零回归）；置 `true` 则流层画在 UI **之下**，UI 侧在本矩形打透明洞
    /// （[`Render::punch_transparent`]）让视频透出——这样全窗 Passthrough overlay 上的
    /// 协作光标等 UI 内容不会被视频帧抹掉。仅在 `stream: "true"` 时参与合成，
    /// CPU 双缓冲通路下无意义。
    #[bind(skip)]
    pub below_ui: bool,
    /// 图像帧适配模式：影响 [`Surface::set_frame`] 系列的缩放与对齐；
    /// DSL 里通过 `fit: "contain|cover|fill|none"` 声明，默认 `contain`。
    #[bind(skip)]
    pub fit: SurfaceFit,
    /// **GPU 流层句柄**（可选）：挂接后，[`Surface::set_frame_premultiplied`] 的像素
    /// 直接经 [`StreamSurface::acquire_layer`] 交给 wgpu 呈现面自持的纹理，仅在
    /// present 时与 UI 画面合成一次——**绕过 UI 的 msaa→resolve→composite 光栅通道**，
    /// 于是「一次 hover 触发整页重画 + 顺带重传视频纹理」这条链被切断，天然适配
    /// 30/60 FPS 视频/摄像头高频刷新。后端不支持（tiny-skia / vello_cpu / wasm）或
    /// 未挂接时为 `None`，`set_frame*` 回落到下方 CPU 双缓冲通路，行为完全兼容。
    ///
    /// 挂接入口：DSL 声明 `stream: "true"`，或运行时 `global_api::attach_surface_stream(id)`。
    #[bind(skip)]
    stream_layer: Option<Arc<dyn StreamHandle>>,
    /// 挂接时从呈现面取回的 **流注册表句柄**（`advice §10.12` 在册自愈的正确拿法）：
    /// `render` 打洞前须复核本 id 是否仍在册，但 `render` 跑在 `Window::draw()` 内、同线程已持
    /// 本窗口的 `Arc<Mutex<Window>>`；若此刻再走 `Application::peek_stream_surface()`→
    /// `stream_surface_of_window()`→`window.lock()`（阻塞 std Mutex）即同线程重入自死锁（§10.10
    /// 家族）。故在 `attach_stream`（非窗口锁上下文）存下这份 Arc，`render` 直接经它调 `is_registered`
    /// ——只走呈现面自持的 `layers` 短锁、绝不触窗口锁，锁序 window→hub.layers 与 present 同序。
    /// 生命周期与 `stream_layer` 严格同步：挂接时存、解挂时清。
    #[bind(skip)]
    stream_hub: Option<Arc<dyn StreamSurface>>,
    /// DSL 声明的流层意图（`stream: "true"`）；实际挂接需等 id 就绪且窗口已呈现，
    /// `set_size` 首次拿到有效尺寸时会自动重试。
    #[bind(skip)]
    stream_wanted: bool,
    /// 当前生命周期状态
    #[bind(skip)]
    state: SurfaceState,
    /// 是否处于「已锁定绘制」状态（lock 与 post 之间）
    #[bind(skip)]
    locked: bool,
    /// 后备缓冲：锁定期间的所有绘制命令写入此处
    #[bind(skip)]
    back_buffer: Vec<Shape>,
    /// 前台缓冲：post 提交后由渲染管线输出的内容
    #[bind(skip)]
    front_buffer: Vec<Shape>,
    /// 缓冲内容烘焙时的曲面原点（滚动时据此平移，使内容跟随曲面移动）
    #[bind(skip)]
    painted_x: f32,
    #[bind(skip)]
    painted_y: f32,
    /// 生命周期事件计数，便于示例/调试观测（surfaceCreated/Changed/Destroyed 次数）
    #[bind(skip)]
    pub created_count: u32,
    #[bind(skip)]
    pub changed_count: u32,
    #[bind(skip)]
    pub destroyed_count: u32,
    /// 是否需要重绘
    #[bind(skip)]
    pub dirty: bool,
}

impl Surface {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            z_order_on_top: false,
            below_ui: false,
            fit: SurfaceFit::default(),
            stream_layer: None,
            stream_hub: None,
            stream_wanted: false,
            // 构造即视为曲面已创建（对应 SurfaceView 被添加到窗口时触发 surfaceCreated）
            state: SurfaceState::Created,
            locked: false,
            back_buffer: Vec::new(),
            front_buffer: Vec::new(),
            painted_x: x,
            painted_y: y,
            created_count: 1,
            changed_count: 0,
            destroyed_count: 0,
            dirty: true,
        }
    }

    // ===== 生命周期 =====

    /// 当前生命周期状态
    pub fn state(&self) -> SurfaceState {
        self.state
    }

    /// 曲面是否有效（处于 Created 态，可锁定绘制）
    pub fn is_valid(&self) -> bool {
        self.state == SurfaceState::Created
    }

    /// 前台缓冲是否已有**已提交**的绘制内容（即成功 lock→draw→post 过至少一帧）。
    /// 供宿主只读探测「曲面已存在但尚未绘制」——例如连续 `update_region` 重建把
    /// 一次性脏标记提前消耗后，仍需据实际缓冲状态补绘。纯读，不标脏、不触发重绘。
    pub fn has_content(&self) -> bool {
        !self.front_buffer.is_empty()
    }

    /// 重新创建曲面（从 Destroyed/Uncreated 恢复到 Created），清空缓冲并标脏。
    /// 对应 Android `surfaceCreated`。
    pub fn create(&mut self) {
        self.state = SurfaceState::Created;
        self.locked = false;
        self.back_buffer.clear();
        self.front_buffer.clear();
        self.painted_x = self.x;
        self.painted_y = self.y;
        self.created_count += 1;
        self.dirty = true;
    }

    /// 曲面尺寸变化（对应 Android `surfaceChanged`）：记录变更次数并锁定新原点，
    /// 已提交内容按新尺寸需由上层重绘；此处仅标脏，不主动清空前台缓冲。
    pub fn notify_changed(&mut self) {
        if self.state == SurfaceState::Created {
            self.changed_count += 1;
            self.dirty = true;
        }
    }

    /// 销毁曲面（对应 Android `surfaceDestroyed`）：释放双缓冲、退出锁定态，
    /// 之后 render 不再输出曲面内容。已挂接的 GPU 流层同时释放（避免残留纹理）。
    pub fn destroy(&mut self) {
        self.state = SurfaceState::Destroyed;
        self.locked = false;
        self.back_buffer.clear();
        self.front_buffer.clear();
        if self.stream_layer.is_some() {
            if let Some(hub) = crate::app::app::Application::peek_stream_surface() {
                if !self.id.is_empty() {
                    hub.drop_layer(&self.id);
                }
            }
            self.stream_layer = None;
        }
        self.destroyed_count += 1;
        self.dirty = true;
    }

    // ===== 锁定 / 提交（仿 lockCanvas / unlockCanvasAndPost）=====

    /// 锁定曲面后备缓冲以开始绘制。仅当曲面有效（Created 态）时成功。
    /// 返回是否进入锁定态。锁定期间的绘制写入后备缓冲。
    pub fn lock_canvas(&mut self) -> bool {
        if self.state != SurfaceState::Created {
            return false;
        }
        self.locked = true;
        self.back_buffer.clear();
        // 锁定即开始一帧新内容时记录烘焙原点，供 render 平移对齐（未滚动坐标）
        true
    }

    /// 当前是否处于锁定态
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// 提交后备缓冲并解锁（对应 `unlockCanvasAndPost`）：将后备缓冲交换到前台，
    /// 标记需要重绘。未锁定或曲面无效时为无害空操作。
    pub fn unlock_canvas_and_post(&mut self) {
        if !self.locked || self.state != SurfaceState::Created {
            return;
        }
        std::mem::swap(&mut self.front_buffer, &mut self.back_buffer);
        self.back_buffer.clear();
        // 以前台缓冲首帧烘焙原点为准做滚动平移
        self.painted_x = self.x;
        self.painted_y = self.y;
        self.locked = false;
        self.dirty = true;
    }

    /// 锁定烘焙原点：后备缓冲首条 shape 写入时记录当前曲面位置，供 render 平移对齐。
    fn mark_paint_origin(&mut self) {
        if self.back_buffer.is_empty() {
            self.painted_x = self.x;
            self.painted_y = self.y;
        }
    }

    // ===== 绘制 API（写入后备缓冲）=====

    /// 清空后备缓冲（仅影响当前正在构建的一帧）
    pub fn clear(&mut self) {
        self.back_buffer.clear();
        self.painted_x = self.x;
        self.painted_y = self.y;
    }

    /// 清空并提交：立即产出「空帧」到前台（用于擦除曲面内容）
    pub fn clear_and_post(&mut self) {
        self.back_buffer.clear();
        std::mem::swap(&mut self.front_buffer, &mut self.back_buffer);
        self.back_buffer.clear();
        self.dirty = true;
    }

    /// 绘制矩形
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
    }

    /// 绘制带边框的矩形
    pub fn draw_rect_with_border(&mut self, x: i32, y: i32, width: i32, height: i32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
            .stroke_attr(StrokeAttr::new().line_width(stroke_width as u32).color_style(ColorStyle::Color(stroke_color)));
        self.back_buffer.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
    }

    /// 绘制圆形
    pub fn draw_circle(&mut self, center_x: f32, center_y: f32, radius: f32, color: Color) {
        self.mark_paint_origin();
        let circle = Circle::new(center_x, center_y, radius);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Circle(
            huiyu_gui_graphics::shape::ShapeAttr(circle, draw_attr)
        ));
    }

    /// 绘制线段
    pub fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, color: Color, width: f32) {
        self.mark_paint_origin();
        let line = Line {
            p1: Point::new(x1, y1),
            p2: Point::new(x2, y2),
            width,
            color,
        };
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Line(
            huiyu_gui_graphics::shape::ShapeAttr(line, draw_attr)
        ));
    }

    /// 绘制文本
    pub fn draw_text(&mut self, x: i32, y: i32, text: String, font_size: f32, color: Color) {
        self.mark_paint_origin();
        let text_shape = Text::new(x, y, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Text(
            huiyu_gui_graphics::shape::ShapeAttr(text_shape, draw_attr)
        ));
    }

    /// 绘制一条连续折线（单个 Shape 一次 stroke），适合曲线、轮廓等。
    pub fn draw_path(&mut self, points: &[Point], color: Color, width: f32) {
        if points.len() < 2 {
            return;
        }
        self.mark_paint_origin();
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Polyline(
            huiyu_gui_graphics::shape::ShapeAttr(Polyline::from_points(points.to_vec()), draw_attr)
        ));
    }

    /// 绘制多条独立折线/线段并合并为单个 Shape，适合网格线、刻度线等。
    pub fn draw_paths(&mut self, subpaths: &[&[Point]], color: Color, width: f32) {
        let subpaths: Vec<Vec<Point>> = subpaths
            .iter()
            .filter(|s| s.len() >= 2)
            .map(|s| s.to_vec())
            .collect();
        if subpaths.is_empty() {
            return;
        }
        self.mark_paint_origin();
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
        self.back_buffer.push(Shape::Polyline(
            huiyu_gui_graphics::shape::ShapeAttr(Polyline::new(subpaths), draw_attr)
        ));
    }

    /// 追加任意 Shape 到后备缓冲
    pub fn add_shape(&mut self, shape: Shape) {
        self.mark_paint_origin();
        self.back_buffer.push(shape);
    }

    // ===== 一等「图像 / 视频曲面」入口 =====
    //
    // 手写 `lock_canvas → clear → add_shape(Shape::Image(..)) → unlock_canvas_and_post`
    // 的四步样板 + 手工算 contain 缩放 + 居中，对**每 tick 都要贴帧**的实时视频/摄像头
    // 场景既易错又难复用；下面这组方法把这四步封成一次调用，同时把「帧缓冲所有权」
    // 交给 `Arc<Vec<u8>>`——上层若要**零拷贝 / 环形缓冲提交**（如 SRS WebRTC 每帧到达
    // 都要贴到 `rtc_cell_*` 曲面），只要维护固定容量的 `Arc<Vec<u8>>` 池、每帧仅
    // clone 一次 Arc 而非整幅像素即可（Arc 引用计数递增是 O(1)，不涉及 buffer 内容拷贝）。

    /// 用一帧 RGBA 图像替换曲面内容（**未预乘**版）：内部完成
    /// `lock_canvas → clear → add_shape → unlock_canvas_and_post` 的四步样板，
    /// 按 [`Surface::fit`] 计算目标矩形（`contain`/`cover`/`fill`/`none`）并居中；
    /// 传入 `Arc<Vec<u8>>` 让帧缓冲所有权随 Arc 移交，避免每帧整幅拷贝。
    ///
    /// 数据契约：`rgba.len() == fw * fh * 4`（RGBA8）；曲面处于 `Destroyed`/
    /// `Uncreated` 或尚未测得有效尺寸时为无害 no-op。
    pub fn set_frame(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) {
        self.set_frame_inner(rgba, fw, fh, false);
    }

    /// [`Surface::set_frame`] 的**已预乘**变体：跳过内部按 alpha 逐像素预乘转换，
    /// 直接把 `premultiplied=true` 交给渲染后端。视频/摄像头帧 alpha 常恒为 255，
    /// 此时源像素与预乘结果**完全相同**，走此入口可为每帧省下数 MB 的整幅转换开销。
    pub fn set_frame_premultiplied(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) {
        self.set_frame_inner(rgba, fw, fh, true);
    }

    /// 强制 `contain` 语义的一次贴帧（临时覆盖 [`Surface::fit`]，不影响后续帧）。
    pub fn set_frame_contain(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) {
        let prev = self.fit;
        self.fit = SurfaceFit::Contain;
        self.set_frame_inner(rgba, fw, fh, false);
        self.fit = prev;
    }

    /// 强制 `cover` 语义的一次贴帧（临时覆盖 [`Surface::fit`]）。
    pub fn set_frame_cover(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) {
        let prev = self.fit;
        self.fit = SurfaceFit::Cover;
        self.set_frame_inner(rgba, fw, fh, false);
        self.fit = prev;
    }

    /// 强制 `fill` 语义的一次贴帧（非等比拉伸铺满；临时覆盖 [`Surface::fit`]）。
    pub fn set_frame_fill(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) {
        let prev = self.fit;
        self.fit = SurfaceFit::Fill;
        self.set_frame_inner(rgba, fw, fh, false);
        self.fit = prev;
    }

    /// 共享实现：区分 `premul` 标记选择 `ImageData::new` vs `new_premultiplied`。
    ///
    /// **通路优先级**：
    /// 1. 已挂接 GPU 流层且像素已预乘（视频/摄像头帧常见）——直接 `push_frame` 交给
    ///    呈现面自持纹理，跳过 `lock/clear/add_shape/post` 四步与后续 UI 光栅；渲染门
    ///    按 `PresentSurface::stream_has_pending` 放行一次 present，UI 帧本身零脏。
    /// 2. 否则走 CPU 双缓冲：`lock_canvas → clear → add_shape(Image) → unlock_and_post`。
    ///
    /// **不做节流**：Surface 按调用节拍原样提交每一帧；生产者按业务节拍（30/60/120 FPS）
    /// 直接调用，需要合批/丢帧请在采集或解码侧处理。
    fn set_frame_inner(&mut self, rgba: Arc<Vec<u8>>, fw: u32, fh: u32, premul: bool) {
        // 首选通路：已挂流层 + 已预乘 → GPU 直传，跳过 CPU 双缓冲。
        let mut used_stream = false;
        if premul {
            if let Some(layer) = self.stream_layer.as_ref() {
                // 每次交帧前把当前 fit 登记过去：`set_frame_contain` 一类「临时覆盖」入口
                // 只改 `self.fit` 一帧，不同步到层就会按旧映射画（GPU 通路与 CPU 通路行为分叉）。
                // 同值时后端内部比对后直接 no-op，不制造额外提交（`advice §6.3`）。
                layer.set_fit(self.fit.as_str());
                if layer.push_frame(&rgba[..], fw, fh) {
                    crate::app::app::Application::request_redraw_dirty_static();
                    used_stream = true;
                }
                // 层被拒（后端异常/尺寸非法）：静默回落到 CPU 双缓冲，行为等同未挂接。
            }
        }
        if !used_stream {
            if !self.lock_canvas() {
                return;
            }
            self.clear();
            if self.width > 0.0 && self.height > 0.0 && fw > 0 && fh > 0 {
                let (dw, dh) = match self.fit {
                    SurfaceFit::Fill => (self.width, self.height),
                    SurfaceFit::None => (fw as f32, fh as f32),
                    SurfaceFit::Contain => {
                        let s = (self.width / fw as f32).min(self.height / fh as f32);
                        (fw as f32 * s, fh as f32 * s)
                    }
                    SurfaceFit::Cover => {
                        let s = (self.width / fw as f32).max(self.height / fh as f32);
                        (fw as f32 * s, fh as f32 * s)
                    }
                };
                let dx = self.x + (self.width - dw) / 2.0;
                let dy = self.y + (self.height - dh) / 2.0;
                let img = if premul {
                    ImageData::new_premultiplied(rgba, fw, fh, dx, dy, dw, dh)
                } else {
                    ImageData::new(rgba, fw, fh, dx, dy, dw, dh)
                };
                self.add_shape(Shape::Image(img));
            }
            self.unlock_canvas_and_post();
        }
    }

    // ===== 高频刷新：GPU 流层接入（StreamSurface 桥）=====
    //
    // 「Surface 组件」在 CPU 后端只是**命令双缓冲**——每帧照样走 UI 的
    // msaa→resolve→composite 光栅与整幅上屏；wgpu 后端额外提供
    // [`StreamSurface`] 通道，帧落在层自持的纹理里、仅在 present 时与 UI 合成一次。
    // 这组方法把该通道桥进 Surface，让「高频视频/摄像头帧」能一键从 CPU 双缓冲
    // 升级到 GPU 直传，业务代码只需多写一句 `stream: "true"`（DSL）或
    // `attach_surface_stream(id)`（运行时）。挂接失败（后端不支持 / 窗口未起）
    // 时，`set_frame*` 会自动回落到上方双缓冲路径，行为与升级前完全一致。

    /// 挂接 GPU 流层（若后端支持）。成功返回 `true`，此后 `set_frame_premultiplied`
    /// 直接走 `push_frame` 通道；返回 `false` = 后端不支持 / id 未就绪 / 申请被拒
    /// （超限或层序冲突——**被拒时留一条带原因的 warn**，`advice §6.3`），
    /// `set_frame*` 继续走 CPU 双缓冲。
    ///
    /// **需要 Surface 已完成 DSL id 回填且窗口已呈现**——DSL 里 `stream: "true"`
    /// 只置意图位，实际挂接由 `set_size`（首次布局完成）时自动重试；命令式调用可显式
    /// 触发。同 `id` 重复调用是幂等的（复用同一层，纹理不重建）。
    pub fn attach_stream(&mut self) -> bool {
        if self.stream_layer.is_some() {
            self.stream_wanted = true;
            return true;
        }
        if self.id.is_empty() {
            // id 还没回填：记下意图，等 DSL 或 set_size 再来。
            self.stream_wanted = true;
            return false;
        }
        let Some(hub) = crate::app::app::Application::peek_stream_surface() else {
            // 后端不支持流层：保留意图（切后端/重建窗口时可再试），回落 CPU 通路。
            self.stream_wanted = true;
            return false;
        };
        // 用带原因的入口（`advice §6.3`）：「层数超限」与「层序声明冲突」对使用方是不同的
        // 处置（减层 / 改声明），一律静默回落 CPU 正是台账抱怨的「只能靠截图发现」。
        // 合成次序取 DSL `below-ui`（默认 false = 历史行为）：全窗 Passthrough overlay 之上
        // 还要画协作光标时须声明 `below-ui: true`，让视频落到 UI 之下、不抹掉光标。
        let layer = match hub.try_acquire_layer(&self.id, self.below_ui) {
            Ok(layer) => layer,
            Err(reason) => {
                tracing::warn!("Surface `{}`: GPU 流层挂接失败（{reason}），本曲面回落 CPU 双缓冲通路", self.id);
                return false;
            }
        };
        layer.set_rect(self.x, self.y, self.width, self.height);
        // 把宿主的 fit 一并登记到层上（`advice §6.3`）：层的 quad 原本只会按矩形拉伸，而 CPU
        // 通路默认 contain 留白——不登记则「挂上 GPU 反而变形」，使用方只能自己重算 contain
        // 矩形（于是每个使用方各算一遍、各自出错）。这条差异现在由框架抹平。
        layer.set_fit(self.fit.as_str());
        self.stream_layer = Some(layer);
        // 存一份呈现面句柄，供 `render` 无锁复核在册（详见 `stream_hub` 字段注释）：此刻不在窗口锁
        // 上下文（`peek_stream_surface` 能取到锁即为证），故可安全握有 hub Arc，后续 `render` 经它查
        // `is_registered` 而不必再跳窗口锁。
        self.stream_hub = Some(hub);
        self.stream_wanted = true;
        // 挂接后清空 CPU 前台缓冲，避免与流层双份显示；背景/边框仍由 render 走 UI 通路。
        self.front_buffer.clear();
        self.dirty = true;
        true
    }

    /// 解挂 GPU 流层；后续 `set_frame*` 回到 CPU 双缓冲通路。幂等：未挂接时无害 no-op。
    pub fn detach_stream(&mut self) {
        if self.stream_layer.is_some() {
            // 优先用挂接时存下的 hub（与 stream_layer 同生命周期），省一次窗口锁跳转；万一 hub 未存
            // （历史/异常态）再回落 `peek_stream_surface`，行为不劣于改动前。
            let hub = self.stream_hub.clone()
                .or_else(crate::app::app::Application::peek_stream_surface);
            if let Some(hub) = hub {
                if !self.id.is_empty() {
                    hub.drop_layer(&self.id);
                }
            }
            self.stream_layer = None;
            self.stream_hub = None;
            self.dirty = true;
        }
        self.stream_wanted = false;
    }

    /// 当前是否已挂接 GPU 流层（高频帧走 GPU 直传，不走 UI 光栅）。
    pub fn is_stream_attached(&self) -> bool {
        self.stream_layer.is_some()
    }

    /// `render` 打洞判据的**纯逻辑**（`advice §10.12` 的可测出口）：三条件全真才在 UI 帧上打透明洞——
    /// 声明了 `below_ui`、widget 侧仍握流层句柄、且该层**当前仍在呈现面在册**。
    ///
    /// 抽成无副作用的关联函数，是为了让「层已不在册 ⇒ 不 punch」这条自愈语义能在无运行期 hub 的
    /// 单测里被直接钉住：`render` 里 `Application::peek_stream_surface()` 无头会返 `None` →
    /// `registered=true`，命不到「不在册」分支，故不能只靠端到端 `render` 测试覆盖这一档。
    fn should_punch(below_ui: bool, has_stream_handle: bool, layer_registered: bool) -> bool {
        below_ui && has_stream_handle && layer_registered
    }

    /// 取出流层句柄的**独立拷贝**：视频生产者线程 clone 一份即可**长期持有、脱离 UI 锁**
    /// 交帧——直接调 `layer.push_frame(&pixels, w, h)` +
    /// `Application::get_instance().request_redraw_dirty()`，后续帧不再触碰
    /// Surface widget 所在的 `Arc<Mutex<dyn Widget>>`。未挂接返回 `None`。
    ///
    /// 该入口是「高频刷新」的正解：UI tick 只负责查询几何 / 处理输入，帧本身由
    /// 采集线程按原生节拍（30/60/120 FPS）直送 GPU，中间不再有 widget 锁竞争与
    /// Shape 队列重建。挂接前的探测请走 [`Surface::peek_stream_ready`]。
    pub fn stream_handle(&self) -> Option<Arc<dyn StreamHandle>> {
        self.stream_layer.as_ref().map(Arc::clone)
    }

    /// 只读探测：流层是否可用（已挂接即 `true`）。用于视图层判断能否省掉 CPU 双缓冲
    /// 兜底逻辑；不做任何挂接动作，也不标脏。
    pub fn peek_stream_ready(&self) -> bool {
        self.stream_layer.is_some()
    }

    /// 直接从 Surface 侧向流层推一帧**已预乘** RGBA8：若已挂接则交给层并唤醒一次
    /// 脏渲染；未挂接 / 后端不支持返回 `false`（调用方可回落到 `set_frame_premultiplied`
    /// 走 CPU 通路）。相较 [`Surface::stream_handle`] 省一次 `Arc::clone`，但要求调用方
    /// 已握有 widget 引用（在 UI 线程 / tick 回调里方便用）；**生产线程应优先**
    /// [`Surface::stream_handle`] 拿句柄后脱离 widget 锁交帧。
    pub fn push_stream_frame(&self, rgba: &[u8], fw: u32, fh: u32) -> bool {
        if let Some(layer) = self.stream_layer.as_ref() {
            if layer.push_frame(rgba, fw, fh) {
                crate::app::app::Application::request_redraw_dirty_static();
                return true;
            }
        }
        false
    }

    /// 同步流层的显示矩形到当前 `x/y/width/height`；未挂接为 no-op。
    ///
    /// `set_position` / `set_size` 内部会自动调用，业务侧一般无需手动触发；例外是
    /// 「父容器手动移动 Surface 而没走 set_position」这类绕过布局的路径，可显式调用
    /// 本方法补一次同步。`set_rect` 内部比对同值不置脏，重复调用不制造多余提交。
    pub fn sync_stream_rect(&self) {
        if let Some(layer) = self.stream_layer.as_ref() {
            layer.set_rect(self.x, self.y, self.width, self.height);
        }
    }
}

/// 曲面运行期态快照（整树重建搬运）：GPU 流层挂接/层序、CPU 双缓冲与生命周期态。
///
/// 为什么必须搬：整树重建走 `WidgetRegistry::clear()` + 全新实例，旧实例的 `stream_layer`
/// 句柄、`below_ui`、前台缓冲全归零。视频格的流层靠 producer 线程长期持有仍在呈现面在册，
/// 新实例却「不知已挂接、不声明 below_ui」⇒ 重建首帧不再打洞、不透明背景把视频整格盖掉，
/// 直到下一拍业务侧 `sync_layers` 重挂才恢复——这就是全量更新时视频「抖一下/闪一帧」的
/// 框架侧根因。CPU 通路的 Surface（如共享屏）同理：前台缓冲空了首帧就是空白。
/// 不搬 `id/x/y/width/height`（新实例已按最新布局与 DSL 重建），回注时把流层矩形/fit
/// 对齐到新几何即可。
struct SurfaceRuntimeState {
    stream_layer: Option<Arc<dyn StreamHandle>>,
    stream_hub: Option<Arc<dyn StreamSurface>>,
    stream_wanted: bool,
    /// `None` = DSL 用 `{{}}` 绑定声明，归模型所有（不认领，避免旧值盖新值）。
    below_ui: Option<bool>,
    fit: Option<SurfaceFit>,
    state: SurfaceState,
    locked: bool,
    back_buffer: Vec<Shape>,
    front_buffer: Vec<Shape>,
    painted_x: f32,
    painted_y: f32,
    created_count: u32,
    changed_count: u32,
    destroyed_count: u32,
}

impl Widget for Surface {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        // 曲面已销毁：不输出任何内容（连背景/边框也不画，符合 surfaceDestroyed 语义）
        if self.state == SurfaceState::Destroyed {
            return;
        }

        // below_ui 流层：视频画在 UI 之下，须在 UI 画面上把本矩形擦为全透明（预乘 alpha=0），
        // 否则不透明的 UI 底色会把下面的视频整块盖住（表现为「挂接成功却看不见」）。
        // 与 Scene3D 的 z-order=below 同一套机制；不支持打洞的后端 punch_transparent 为 no-op，
        // 下方流层自然退回「被 UI 遮盖」的旧表现，不会崩。
        //
        // `advice §10.12` 在册复核：句柄在（`stream_layer.is_some()`）不代表层还在呈现面登记——
        // 若某条释放路径已 `drop_layer` 摘走本 id 而 widget 侧句柄未被同步清（内嵌宿主等 GC 命中不到
        // 的形态），继续打洞就会留下「洞开着、底下没视频」的永不自愈黑洞。故仅对 below_ui 且已持句柄
        // 的曲面（视频专属、热路径低频）追加一次 `is_registered` 只读探测：层已不在册即视为未挂流、
        // 不打洞（回落到画背景/前台缓冲），待下一次挂接恢复。后端不覆写 `is_registered` 时恒 `true`，
        // 等价旧行为，CPU 通路零回归。判据本体抽成 `Self::should_punch`（可脱离运行期 hub 单测）。
        //
        // **锁安全（本函数的关键）**：探测必须走 `attach_stream` 存下的 `self.stream_hub`，**绝不可**改调
        // `Application::peek_stream_surface()`——`render` 跑在 `Window::draw()` 内、同线程已持本窗口的
        // `Arc<Mutex<Window>>`，而 `peek_stream_surface`→`stream_surface_of_window`→`window.lock()` 是
        // 阻塞 std Mutex，对同一窗口同线程重入即自死锁（§10.10 家族，advice 10.12 commit B 实测把主线程
        // 钉死 18s+、泵在 sync_view_data 排队、视频永不提交致黑屏）。存下的 hub Arc 与 widget 同生命周期，
        // 调其 `is_registered` 只过呈现面自持的 `layers` 短锁、不触窗口锁，锁序 window→hub.layers 与
        // present 完全一致、无 ABBA。无运行期 hub（headless）时本字段为 `None` → `true`。
        let layer_registered = self.stream_hub.as_ref()
            .map(|hub| hub.is_registered(&self.id))
            .unwrap_or(true);
        let punch = Self::should_punch(self.below_ui, self.stream_layer.is_some(), layer_registered);

        if punch {
            render.punch_transparent(
                self.x as i32,
                self.y as i32,
                self.width.max(0.0) as u32,
                self.height.max(0.0) as u32,
            );
        }

        // 绘制背景
        if let Some(bg_style) = self.background_color.clone() {
            // 打洞态跳过：铺回去就等于没打洞（视频整格黑，浮层也照常压在画面上）。
            if !punch {
                let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style));
                render.draw_shape(Shape::Rectangle(
                    huiyu_gui_graphics::shape::ShapeAttr(bg_rect, draw_attr)
                ));
            }
        }

        // 绘制边框（单个 stroke 矩形）
        if let Some(border_style) = self.border_color.clone() {
            let bw = self.border_width.unwrap_or(1.0);
            let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new()
                    .line_width(bw as u32)
                    .color_style(border_style));
            render.draw_shape(Shape::Rectangle(
                huiyu_gui_graphics::shape::ShapeAttr(border_rect, draw_attr)
            ));
        }

        // 绘制已提交（前台）缓冲内容：
        // 1) 按 (当前位置 - 烘焙原点) 平移，使内容随 ScrollView 滚动与背景同步位移；
        // 2) 裁剪到曲面自身矩形，兜底防止内容溢出到相邻区域。
        let dx = self.x - self.painted_x;
        let dy = self.y - self.painted_y;
        // 打洞态同样不画前台缓冲：CPU 位图一落进洞里，视频就又被盖住了。
        if !punch {
            render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
            for shape in &self.front_buffer {
                render.draw_shape(shape.clone().translate(dx, dy));
            }
            render.pop_clip();
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        // 流层挂接时同步矩形，让 GPU 直传的画面跟着布局移动；未挂接为 no-op。
        if let Some(layer) = self.stream_layer.as_ref() {
            layer.set_rect(self.x, self.y, self.width, self.height);
        }
    }

    fn set_size(&mut self, width: f32, height: f32) {
        // 尺寸变化触发 surfaceChanged 语义（Created 态下记录变更并标脏）
        if (width - self.width).abs() > 0.01 || (height - self.height).abs() > 0.01 {
            self.width = width;
            self.height = height;
            if let Some(layer) = self.stream_layer.as_ref() {
                layer.set_rect(self.x, self.y, self.width, self.height);
            } else if self.stream_wanted && !self.id.is_empty() {
                // DSL 声明了 stream: "true" 但初次挂接时机未到（窗口/尺寸未就绪）：
                // 首次拿到有效宽高时补一次挂接尝试；后端不支持则再次静默回落。
                self.attach_stream();
            }
            self.notify_changed();
        }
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

    // ===== 运行期态自述：整树重建后流层/双缓冲原地接续 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let bound = |name: &str| bound_attrs.iter().any(|a| a == name);
        let below_ui = (!bound("below-ui")).then_some(self.below_ui);
        let fit = (!bound("fit")).then_some(self.fit);
        // 全新即默认的曲面无需搬运（绝大多数非视频 Surface / 无内容 Surface 走早退）。
        let idle = self.stream_layer.is_none()
            && self.stream_hub.is_none()
            && !self.stream_wanted
            && below_ui != Some(true)
            && fit.map_or(true, |f| f == SurfaceFit::Contain)
            && self.state == SurfaceState::Created
            && !self.locked
            && self.front_buffer.is_empty()
            && self.back_buffer.is_empty()
            && self.created_count <= 1
            && self.changed_count == 0
            && self.destroyed_count == 0;
        if idle {
            return None;
        }
        Some(Box::new(SurfaceRuntimeState {
            stream_layer: self.stream_layer.clone(),
            stream_hub: self.stream_hub.clone(),
            stream_wanted: self.stream_wanted,
            below_ui,
            fit,
            state: self.state,
            locked: self.locked,
            back_buffer: self.back_buffer.clone(),
            front_buffer: self.front_buffer.clone(),
            painted_x: self.painted_x,
            painted_y: self.painted_y,
            created_count: self.created_count,
            changed_count: self.changed_count,
            destroyed_count: self.destroyed_count,
        }))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<SurfaceRuntimeState>() else { return };
        self.stream_layer = st.stream_layer;
        self.stream_hub = st.stream_hub;
        self.stream_wanted = st.stream_wanted;
        if let Some(below_ui) = st.below_ui {
            self.below_ui = below_ui;
        }
        if let Some(fit) = st.fit {
            self.fit = fit;
        }
        self.state = st.state;
        self.locked = st.locked;
        self.back_buffer = st.back_buffer;
        self.front_buffer = st.front_buffer;
        self.painted_x = st.painted_x;
        self.painted_y = st.painted_y;
        self.created_count = st.created_count;
        self.changed_count = st.changed_count;
        self.destroyed_count = st.destroyed_count;
        // 流层句柄随实例接续后，显示矩形与适配档位须跟新布局/新 fit 对齐，
        // 否则重建首帧层还停在旧位置或旧档位（与 CPU 通路表现分叉）。
        if let Some(layer) = self.stream_layer.as_ref() {
            layer.set_rect(self.x, self.y, self.width, self.height);
            layer.set_fit(self.fit.as_str());
        }
        self.dirty = true;
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 颜色类需额外置脏重绘；create/destroy 为生命周期命令，均手动处理
        match attr_name {
            "background-color" => {
                self.background_color = crate::ui::gradient_util::parse_color_style(value);
                self.dirty = true;
                return;
            }
            "border-color" => {
                self.border_color = crate::ui::gradient_util::parse_color_style(value);
                self.dirty = true;
                return;
            }
            "below-ui" => {
                let want = value.eq_ignore_ascii_case("true");
                if want != self.below_ui {
                    // 同 id 的流层一旦按某个 below_ui 建过，后端拒绝语义相反的复用（见
                    // StreamHub::try_acquire_layer）；已挂接时改声明会「改了不生效」。此处显式告警，
                    // 并给出可操作建议（detach 后重新挂接），而不是静默失败。
                    if self.stream_layer.is_some() {
                        tracing::warn!(
                            "Surface `{}`: below-ui 从 {} 改为 {} 但流层已挂接，层序不可热切换；\
                             请先 detach_stream 再 attach_stream 生效",
                            self.id, self.below_ui, want
                        );
                    }
                    self.below_ui = want;
                    self.dirty = true;
                }
                return;
            }
            "create" => {
                if value == "true" { self.create(); }
                return;
            }
            "destroy" => {
                if value == "true" { self.destroy(); }
                return;
            }
            "fit" => {
                if let Some(f) = SurfaceFit::parse(value) {
                    self.fit = f;
                    // 已挂流层则同步映射（未挂接时 attach_stream 会读 `self.fit`，此处 no-op）。
                    if let Some(layer) = self.stream_layer.as_ref() {
                        layer.set_fit(f.as_str());
                    }
                    self.dirty = true;
                }
                return;
            }
            "stream" => {
                // DSL 开关：`stream: "true"` 声明走 GPU 流层（wgpu 后端），
                // `stream: "false"` 或未写则维持默认 CPU 双缓冲通路。
                // 挂接时机——id 已回填则立即挂接；否则记下意图，`set_size` 首次
                // 拿到有效尺寸时再试（后端不支持时会永久静默回落 CPU）。
                let want = value.eq_ignore_ascii_case("true");
                if want {
                    self.stream_wanted = true;
                    if !self.id.is_empty() {
                        self.attach_stream();
                    }
                } else {
                    self.detach_stream();
                }
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 新建 Surface 的默认状态：CPU 双缓冲通路、无流层挂接、fit 默认 contain。
    #[test]
    fn surface_defaults_to_cpu_pipeline() {
        let s = Surface::new(0.0, 0.0, 320.0, 180.0);
        assert!(!s.is_stream_attached(), "默认不应挂接流层");
        assert!(!s.stream_wanted, "默认不应有流层意图");
        assert_eq!(s.fit, SurfaceFit::Contain, "默认 fit 应为 contain");
        assert_eq!(s.state(), SurfaceState::Created);
        assert!(!s.below_ui, "默认流层画在 UI 之上（历史行为），below_ui 应为 false");
    }

    /// DSL `below-ui: true` 须在挂接**之前**落地：工厂臂先于 `set_attr("stream","true")` 写它，
    /// attach_stream 读取该字段决定层序。本用例钉住 set_attr 对两种布尔写法的解析（与
    /// catalog 的 Bool 属性口径一致），保证「写 true 却仍画在上层抹掉协作光标」不再复发。
    #[test]
    fn below_ui_attr_parses_and_flips_back() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("below_probe");
        s.set_attr("below-ui", "true");
        assert!(s.below_ui, "set_attr('below-ui','true') 应置位");
        s.set_attr("below-ui", "false");
        assert!(!s.below_ui, "set_attr('below-ui','false') 应复位");
    }

    /// DSL `stream: "true"` 在无 Application 单例（未起窗）时**记下意图但不挂接**，
    /// 且不改变 set_frame 的 CPU 行为——为「业务在 CPU 后端也照写不误」铺路。
    #[test]
    fn dsl_stream_true_marks_intent_only_when_backend_absent() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell");
        s.set_attr("stream", "true");
        assert!(s.stream_wanted, "声明 stream=true 后意图位应置起");
        // 无 wgpu 呈现面时 attach 失败回落：stream_layer 保持 None。
        assert!(!s.is_stream_attached(), "无后端时应静默回落 CPU 通路");
    }

    /// `detach_stream` 幂等：未挂接时也是 no-op（不 panic、不置脏之外的副作用）。
    #[test]
    fn detach_stream_is_idempotent() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell2");
        s.detach_stream();
        s.detach_stream();
        assert!(!s.is_stream_attached());
        assert!(!s.stream_wanted);
    }

    /// `set_frame_premultiplied` 在无流层挂接时应走 CPU 双缓冲：post 一次后
    /// `has_content() == true` 且 dirty 置起（旧行为完全保留，非回归）。
    #[test]
    fn set_frame_premultiplied_falls_back_to_cpu_when_no_stream() {
        let mut s = Surface::new(10.0, 20.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell3");
        let px = Arc::new(vec![0u8; 16 * 9 * 4]);
        s.set_frame_premultiplied(px, 16, 9);
        assert!(s.has_content(), "CPU 通路下 set_frame 应产出前台缓冲");
        assert!(s.dirty, "post 后应标脏");
        assert!(!s.is_stream_attached());
    }

    /// `SurfaceFit::parse` 覆盖四种 CSS object-fit 关键字，大小写/空白容错。
    #[test]
    fn surface_fit_parse_covers_all_variants() {
        assert_eq!(SurfaceFit::parse("contain"), Some(SurfaceFit::Contain));
        assert_eq!(SurfaceFit::parse(" COVER "), Some(SurfaceFit::Cover));
        assert_eq!(SurfaceFit::parse("Fill"), Some(SurfaceFit::Fill));
        assert_eq!(SurfaceFit::parse("none"), Some(SurfaceFit::None));
        assert_eq!(SurfaceFit::parse("nonsense"), None);
    }

    /// `destroy` 后不应残留流层引用（避免纹理泄漏）；本用例在无后端下校验状态位。
    #[test]
    fn destroy_clears_stream_layer_reference() {
        let mut s = Surface::new(0.0, 0.0, 100.0, 100.0);
        s.set_dsl_id("probe_cell4");
        // 即便 attach 失败（stream_layer=None），destroy 也不应 panic。
        s.destroy();
        assert_eq!(s.state(), SurfaceState::Destroyed);
        assert!(!s.is_stream_attached());
    }

    /// `as_str` 与 `parse` 必须同表往返（`advice §6.3`）：登记给 GPU 流层的字符串一旦与后端
    /// 词表漂移，`set_fit` 会被静默忽略，表现为「DSL 写了 cover 却没生效」。
    #[test]
    fn surface_fit_as_str_round_trips_with_parse() {
        for f in [SurfaceFit::Contain, SurfaceFit::Cover, SurfaceFit::Fill, SurfaceFit::None] {
            assert_eq!(SurfaceFit::parse(f.as_str()), Some(f), "{f:?} 的 as_str / parse 表不一致");
        }
    }

    /// 未挂接流层时改 `fit` 只动字段：不得顺手挂接、不得 panic（后端缺席的机器上
    /// `set_attr("fit")` 是每帧都可能被绑定重放触达的常规路径）。
    #[test]
    fn fit_attr_without_stream_attached_only_updates_field() {
        let mut s = Surface::new(0.0, 0.0, 100.0, 50.0);
        s.set_dsl_id("probe_cell5");
        s.set_attr("fit", "cover");
        assert_eq!(s.fit, SurfaceFit::Cover, "合法值应落到字段");
        s.set_attr("fit", "scale-down");
        assert_eq!(s.fit, SurfaceFit::Cover, "非法值不得改动档位（保持上一有效值）");
        assert!(!s.is_stream_attached(), "改 fit 不该顺手挂接流层");
    }

    // ---- `below-ui`：视频画在 UI 之下 + UI 帧打洞（advice 10.3）----

    /// 只记 punch 与 shape 数的探针渲染器。
    struct PunchProbe {
        punches: Vec<(i32, i32, u32, u32)>,
        shapes: usize,
    }
    impl PunchProbe {
        fn new() -> Self { Self { punches: Vec::new(), shapes: 0 } }
    }
    impl Render for PunchProbe {
        fn draw_shape(&mut self, _shape: Shape) { self.shapes += 1; }
        fn draw_image(&mut self, _d: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _w: u32, _h: u32) {}
        fn set_scale_factor(&mut self, _sf: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _w: u32, _h: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
        fn render_to_buffer(&mut self, _b: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _w: u32, _h: u32) {}
        fn pop_clip(&mut self) {}
        fn punch_transparent(&mut self, x: i32, y: i32, w: u32, h: u32) { self.punches.push((x, y, w, h)); }
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 最小流层句柄：只为让 `is_stream_attached()` 为真，不碰 GPU。
    struct FakeLayer;
    impl StreamHandle for FakeLayer {
        fn push_frame(&self, _rgba: &[u8], _w: u32, _h: u32) -> bool { false }
        fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
        fn seq(&self) -> u64 { 0 }
    }

    fn attached_surface(below_ui: bool) -> Surface {
        let mut s = Surface::new(10.0, 20.0, 320.0, 180.0);
        s.set_dsl_id("probe_video");
        s.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        s.below_ui = below_ui;
        s.stream_layer = Some(Arc::new(FakeLayer) as Arc<dyn StreamHandle>);
        s
    }

    /// `below-ui: true` 且已挂流层 ⇒ 本件矩形必须打透明洞，且**不得**再铺背景/画前台缓冲
    /// （那会把洞填回去，视频又被盖住）。这条正是「挂接成功却整格黑」的回归点。
    #[test]
    fn below_ui_punches_hole_and_skips_background() {
        let s = attached_surface(true);
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert_eq!(probe.punches, vec![(10, 20, 320, 180)], "必须按本件矩形打一个洞");
        assert_eq!(probe.shapes, 0, "打洞态不得再铺背景/前台缓冲（会把洞填掉）");
    }

    /// 默认（above-ui）逐位保持原行为：不打洞、背景照画。新增分支不能改变老路径。
    #[test]
    fn above_ui_keeps_opaque_background_and_no_punch() {
        let s = attached_surface(false);
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert!(probe.punches.is_empty(), "above-ui 不得打洞");
        assert_eq!(probe.shapes, 1, "above-ui 应照旧铺一块背景");
    }

    /// 未挂流层时 `below-ui: true` 也不能打洞：洞背后没有视频，只会把父背景擦成透明（黑块）。
    /// DSL 先写属性、挂接后到的顺序必须安全。
    #[test]
    fn below_ui_without_stream_does_not_punch() {
        let mut s = attached_surface(true);
        s.stream_layer = None;
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert!(probe.punches.is_empty(), "未挂流层不得打洞");
        assert_eq!(probe.shapes, 1, "未挂流层应照常画背景");
    }

    /// `advice §10.12` punch 回归钉（判据内核，脱离运行期 hub）：句柄残留但层已从呈现面摘走时，
    /// **绝不再打洞**——这正是「洞开着、底下没视频」永不自愈黑洞的自愈点。三档真值 + 缺档一并钉死。
    #[test]
    fn stale_stream_handle_must_not_punch() {
        assert!(Surface::should_punch(true, true, true), "正常挂流的 below_ui 曲面必须打洞");
        assert!(!Surface::should_punch(true, true, false), "层不在册时残留句柄不得打洞（§10.12 自愈）");
        assert!(!Surface::should_punch(true, false, true), "未挂流层不得打洞");
        assert!(!Surface::should_punch(false, true, true), "above-ui 不得打洞");
    }

    /// `advice §10.12` 两头清里的 **widget 半边**：`detach_stream` 必须清掉自持句柄，
    /// 让 `is_stream_attached()` 转假。无运行期 hub（headless）时 `peek_stream_surface()` 返 `None`，
    /// 内部跳过 `hub.drop_layer` 但仍清自身句柄、不得 panic——残留句柄正是黑洞根因。
    #[test]
    fn detach_stream_clears_widget_side_handle() {
        let mut s = attached_surface(true);
        assert!(s.is_stream_attached(), "前置：句柄已挂");
        s.detach_stream();
        assert!(!s.is_stream_attached(), "detach_stream 必须清掉 widget 侧残留句柄");
        assert!(!s.stream_wanted, "并撤掉挂接意图，避免 set_size 首帧自动重挂");
    }

    // ---- 运行期态搬运：全量重建后流层/双缓冲原地接续（视频不闪帧）----

    /// 记录 `set_rect`/`set_fit` 调用的流层句柄，用于验证回注后几何同步。
    struct RecordingLayer {
        rects: std::sync::Mutex<Vec<(f32, f32, f32, f32)>>,
        fits: std::sync::Mutex<Vec<String>>,
    }

    impl RecordingLayer {
        fn new() -> Self {
            Self { rects: std::sync::Mutex::new(Vec::new()), fits: std::sync::Mutex::new(Vec::new()) }
        }
    }

    impl StreamHandle for RecordingLayer {
        fn push_frame(&self, _rgba: &[u8], _w: u32, _h: u32) -> bool { false }
        fn set_rect(&self, x: f32, y: f32, w: f32, h: f32) {
            self.rects.lock().unwrap().push((x, y, w, h));
        }
        fn seq(&self) -> u64 { 0 }
        fn set_fit(&self, fit: &str) {
            self.fits.lock().unwrap().push(fit.to_string());
        }
    }

    /// 全量重建会造一个全新 `Surface` 实例：运行期态须把已挂流层、`below_ui`、
    /// `fit` 原样搬过去，回注后的首帧就要能打洞，而不是等下一拍业务侧重挂。
    #[test]
    fn runtime_state_restores_stream_layer_and_punch_after_rebuild() {
        let rec = Arc::new(RecordingLayer::new());
        let mut old = Surface::new(10.0, 20.0, 320.0, 180.0);
        old.set_dsl_id("rebuild_video");
        old.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        old.below_ui = true;
        old.fit = SurfaceFit::Cover;
        old.stream_layer = Some(rec.clone() as Arc<dyn StreamHandle>);
        old.stream_wanted = true;
        old.front_buffer.push(Shape::Image(ImageData::new_premultiplied(
            Arc::new(vec![0u8; 4]), 1, 1, 10.0, 20.0, 320.0, 180.0,
        )));

        let state = Widget::runtime_state_snapshot(&old, &[])
            .expect("挂流/自定义层序的曲面必须产出运行期态");

        // 模拟重建：新实例只有 DSL 的缺省值（未声明 stream/below-ui，fit 回默认）。
        let mut fresh = Surface::new(40.0, 50.0, 400.0, 200.0);
        fresh.set_dsl_id("rebuild_video");
        fresh.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        fresh.front_buffer.push(Shape::Image(ImageData::new_premultiplied(
            Arc::new(vec![0u8; 4]), 1, 1, 40.0, 50.0, 400.0, 200.0,
        )));
        Widget::restore_runtime_state(&mut fresh, state);

        assert!(fresh.is_stream_attached(), "重建后必须接续同一流层句柄");
        assert!(fresh.below_ui, "below_ui 属运行期声明（DSL 未写），重建后不得回退");
        assert_eq!(fresh.fit, SurfaceFit::Cover, "fit 运行期档位须保留");
        assert!(fresh.stream_wanted);
        assert!(fresh.has_content(), "CPU 前台缓冲应随运行期态搬运（原缓冲被替换为旧内容）");

        // 回注时已把新几何同步给流层（矩形 + fit），不另等业务 tick。
        let rects = rec.rects.lock().unwrap().clone();
        assert_eq!(rects.last().copied(), Some((40.0, 50.0, 400.0, 200.0)), "流层矩形须对齐新几何");
        let fits = rec.fits.lock().unwrap().clone();
        assert_eq!(fits.last().map(|s| s.as_str()), Some("cover"), "流层 fit 须对齐回注后的档位");

        // 首帧即可打洞（重建前的老毛病：不打洞 + 铺不透明背景 → 视频整格闪黑）。
        let mut probe = PunchProbe::new();
        Widget::render(&fresh, &mut probe);
        assert_eq!(probe.punches, vec![(40, 50, 400, 200)], "重建后首帧必须继续打洞");
        assert_eq!(probe.shapes, 0, "打洞态不得再画背景/前台缓冲");
    }

    /// CPU 通路（如共享屏）：前台帧与烘焙原点须跨重建存活，且平移按「新位置 − 旧原点」对齐。
    #[test]
    fn runtime_state_restores_cpu_front_buffer_and_origin() {
        let mut old = Surface::new(10.0, 20.0, 320.0, 180.0);
        old.set_dsl_id("rebuild_cpu");
        old.set_frame_premultiplied(Arc::new(vec![0u8; 4]), 1, 1);
        assert!(old.has_content(), "前置：CPU 通路已提交一帧");
        let state = Widget::runtime_state_snapshot(&old, &[])
            .expect("已有前台帧的曲面必须产出运行期态");

        let mut fresh = Surface::new(15.0, 20.0, 320.0, 180.0);
        fresh.set_dsl_id("rebuild_cpu");
        Widget::restore_runtime_state(&mut fresh, state);
        assert!(fresh.has_content(), "重建后前台缓冲不得清空（否则首帧空白）");
        assert_eq!(fresh.painted_x, 10.0, "烘焙原点按旧位置保留，render 才能平移对齐");
        assert_eq!(fresh.painted_y, 20.0);
        assert!(!fresh.is_stream_attached());
        let mut probe = PunchProbe::new();
        Widget::render(&fresh, &mut probe);
        assert_eq!(probe.shapes, 1, "前台帧应照常绘出");
        assert!(probe.punches.is_empty());
    }

    /// 全新默认曲面无运行期态可搬，返回 `None`（不给整树重建增加无谓的搬运）。
    #[test]
    fn runtime_state_is_none_for_pristine_surface() {
        let s = Surface::new(0.0, 0.0, 100.0, 50.0);
        assert!(Widget::runtime_state_snapshot(&s, &[]).is_none());
    }

    /// 绑定属性（`{{}}`）归模型所有：回注不得拿旧值盖掉绑定重放刚推下来的新值。
    #[test]
    fn runtime_state_skips_bound_fit_and_below_ui() {
        let mut old = Surface::new(0.0, 0.0, 100.0, 50.0);
        old.fit = SurfaceFit::Fill;
        old.below_ui = true;
        // 带一帧前台内容，确保快照不为空（否则运行期态与全新实例等价，本就返回 None）。
        old.set_frame_premultiplied(Arc::new(vec![0u8; 4]), 1, 1);
        let bound = vec!["fit".to_string(), "below-ui".to_string()];
        let state = Widget::runtime_state_snapshot(&old, &bound)
            .expect("有前台帧的曲面仍应出快照（仅不认领绑定字段）");

        let mut fresh = Surface::new(0.0, 0.0, 100.0, 50.0);
        fresh.fit = SurfaceFit::Cover;
        fresh.below_ui = false;
        Widget::restore_runtime_state(&mut fresh, state);
        assert_eq!(fresh.fit, SurfaceFit::Cover, "绑定字段保留重放后的新值");
        assert!(!fresh.below_ui, "绑定字段保留重放后的新值");
        assert!(fresh.has_content(), "非绑定字段照常搬运");
    }
}
