//! 画布控件模块
//! 提供2D绘图功能的画布组件，支持通过 View 的 on_update 生命周期方法进行绘制更新
/// `draw_rect_with_border` 的参数包，避免长参数列表。
/// `draw_round_rect_with_border` 的参数包，避免长参数列表。
/// `draw_ellipse_with_border` 的参数包，避免长参数列表。
/// `draw_arc` 的参数包，避免长参数列表。
/// `draw_sector_with_border` 的参数包，避免长参数列表。
/// `draw_image` 的参数包，避免长参数列表。
pub struct DrawImageArgs {
    pub data: StdArc<Vec<u8>>,
    pub img_width: u32,
    pub img_height: u32,
    pub dst_x: f32,
    pub dst_y: f32,
    pub dst_width: f32,
    pub dst_height: f32,
}

pub struct DrawSectorWithBorderArgs {
    pub center_x: f32,
    pub center_y: f32,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
    pub fill_color: Color,
    pub stroke_color: Color,
    pub stroke_width: f32,
}

pub struct DrawArcArgs {
    pub center_x: f32,
    pub center_y: f32,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
    pub color: Color,
    pub width: f32,
}

pub struct DrawEllipseWithBorderArgs {
    pub center_x: f32,
    pub center_y: f32,
    pub radius_a: f32,
    pub radius_b: f32,
    pub fill_color: Color,
    pub stroke_color: Color,
    pub stroke_width: f32,
}

pub struct DrawRoundRectWithBorderArgs {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub radius: f32,
    pub fill_color: Color,
    pub stroke_color: Color,
    pub stroke_width: f32,
}

pub struct DrawRectWithBorderArgs {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub fill_color: Color,
    pub stroke_color: Color,
    pub stroke_width: f32,
}

use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::arc::Arc;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::transform::Affine;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight};
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use std::sync::Arc as StdArc;
use std::cell::RefCell;

/// 画布结构体
/// 存储绘制命令列表，render 时通过 Render trait 输出
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Canvas {
    /// UI 中声明的 id 名（多画布场景按此分发各自的绘制逻辑）
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub background_color: Option<ColorStyle>,
    pub border_color: Option<ColorStyle>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// 存储的绘制命令
    shapes: Vec<Shape>,
    /// 绘制内容烘焙时的画布原点（滚动时据此平移 shapes，使其跟随画布移动）
    #[bind(skip)]
    painted_x: f32,
    #[bind(skip)]
    painted_y: f32,
    /// 当前用户变换矩阵：后续所有 draw_* 烘焙到各自 Shape 的 DrawAttr.transform，
    /// 渲染时与 DPI 缩放复合后作用于填充与描边（HTML5 Canvas 语义）。
    pub transform: Affine,
    /// save()/restore() 用的变换状态栈
    transform_stack: Vec<Affine>,
    /// 是否需要重绘
    #[bind(skip)]
    pub dirty: bool,
    /// 本帧脏子矩形集合（绝对逻辑像素，与 shape 烘焙坐标同一空间）。非空时 [`Canvas::render`]
    /// 把绘制裁剪收窄到其并集与画布矩形的交集，仅重绘变化子区、其余像素沿用上一帧（配合
    /// [`crate::app::app::Application::request_redraw_dirty`] 实现 Android `invalidate(Rect)` 式的
    /// 部分重绘）；空则走整画布路径。属于面向 Chart/Surface/富交互画布等高性能场景的通用优化原语。
    damage_rects: Vec<[f32; 4]>,
    /// 鼠标高频事件（`@mousedrag`/`@mousemove`）节流间隔（毫秒），0 表示不节流（每帧系统事件都派发）。
    /// 面向 Chart/Surface/富交互画布等拖拽/悬停高频场景：把这些每次光标移动都会触发的回调限频到
    /// 至多每 `event_throttle_ms` 毫秒一次（前缘触发，首个事件立即派发），显著降低回调重入与重绘开销。
    /// `@mousedown`/`@mouseup` 为离散事件不受影响；拖拽结束时 `@mouseup` 仍携带最终坐标，故节流只丢弃
    /// 中间采样点、不丢手势终值。可经 DSL 属性 `event-throttle: "33"`（≈30fps）配置。
    #[bind("event-throttle")]
    pub event_throttle_ms: u64,
    /// **静态层位图缓存**（opt-in，默认关闭 → 零回归）：声明 `shapes[0..static_layer_count]`
    /// 为「静态层」——一次性离屏光栅化为位图并缓存，后续每帧只把该位图贴回、仅重新光栅化
    /// 叠加层 `shapes[static_layer_count..]`。用于巨型矢量画布（如 ECG 12 导联折线，单条 Polyline
    /// 横跨全宽、bbox 逐图元剔除失效）：点击触发的全量重绘与拖拽触发的局部重绘都无需再逐帧
    /// 重建/光栅化数万顶点。0 表示关闭（走原逐 shape 重绘路径）。
    #[bind(skip)]
    static_layer_count: usize,
    /// 已缓存的静态层位图 + 其校验键。`render` 为 `&self`，故用 `RefCell` 内部可变。
    #[bind(skip)]
    static_cache: RefCell<Option<CachedStaticLayer>>,
}

/// 静态层位图缓存项：位图（尺寸 + 预乘 RGBA，用 `Arc` 共享避免每帧克隆数万字节）+ 校验键。
struct CachedStaticLayer {
    width_px: u32,
    height_px: u32,
    premul_rgba: StdArc<Vec<u8>>,
    key: StaticCacheKey,
}

/// 静态层缓存校验键：静态层数量、烘焙原点(painted_x/y)、画布逻辑尺寸、DPI 缩放。
/// 命中即复用位图；任一不符即离屏重捕获。
#[derive(Clone, Copy)]
struct StaticCacheKey {
    count: usize,
    painted_x: f32,
    painted_y: f32,
    width: f32,
    height: f32,
    scale_factor: f32,
}

impl StaticCacheKey {
    fn matches(&self, other: &StaticCacheKey) -> bool {
        self.count == other.count
            && (self.painted_x - other.painted_x).abs() < 0.5
            && (self.painted_y - other.painted_y).abs() < 0.5
            && (self.width - other.width).abs() < 0.5
            && (self.height - other.height).abs() < 0.5
            && (self.scale_factor - other.scale_factor).abs() < 1e-3
    }
}

impl Canvas {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            shapes: Vec::new(),
            painted_x: x,
            painted_y: y,
            transform: Affine::identity(),
            transform_stack: Vec::new(),
            dirty: true,
            damage_rects: Vec::new(),
            event_throttle_ms: 0,
            static_layer_count: 0,
            static_cache: RefCell::new(None),
        }
    }

    /// 锁定绘制原点：首条 shape 烘焙时记录当前画布位置，供 render 平移对齐。
    /// （on_update/按钮重绘发生在布局位置，滚动只发生在 render 期间，故此处取到的是未滚动坐标。）
    fn mark_paint_origin(&mut self) {
        if self.shapes.is_empty() {
            self.painted_x = self.x;
            self.painted_y = self.y;
        }
    }

    /// 清除所有绘制命令
    pub fn clear_shapes(&mut self) {
        self.shapes.clear();
        self.painted_x = self.x;
        self.painted_y = self.y;
        self.dirty = true;
        // 内容整体重置 → 静态层位图失效，下次 render 重新离屏捕获。
        self.static_cache.borrow_mut().take();
    }

    /// 声明静态层边界：`shapes[0..count]` 为可缓存的静态层，`render` 会一次性把它们离屏
    /// 光栅化为位图并缓存，后续每帧仅回贴位图、只重新光栅化叠加层 `shapes[count..]`。
    /// `count == 0` 关闭该优化（走原逐 shape 重绘路径）。应用侧典型用法：烘焙静态层后
    /// `canvas.set_static_layer_count(canvas.shape_count())`；静态内容变化时先 `clear_shapes`
    /// （自动失效缓存）再重新烘焙。校验键含数量/原点/尺寸/DPI，任一变化自动重捕获。
    pub fn set_static_layer_count(&mut self, count: usize) {
        self.static_layer_count = count;
    }

    /// 显式失效静态层位图缓存（下次 `render` 重新离屏捕获）。用于「静态 shape 数量不变但
    /// 内容变了」的场景（如数据刷新后重烘焙且图元数相同）；[`Canvas::clear_shapes`] 已隐含此调用。
    pub fn invalidate_static_cache(&mut self) {
        self.static_cache.borrow_mut().take();
    }

    /// 当前已入队 shape 数量。应用侧把它作为"静态层末尾"的快照位置。
    pub fn shape_count(&self) -> usize { self.shapes.len() }

    /// 截断到前 n 个 shape（丢弃后续所有），并置 dirty=true。
    /// 应用侧典型用法：烘焙静态层 → mark = canvas.shape_count() →
    /// 每帧 canvas.truncate_shapes(mark) + 追加新叠加层，静态层 shapes 完全复用。
    /// n > shape_count() 时视为无操作（Vec::truncate 语义）；n == 0 时相当于 clear_shapes 但
    /// **不重置 painted_x/y**，因此仍会走滚动平移分支——若需要"回到初始态"请调 clear_shapes。
    pub fn truncate_shapes(&mut self, n: usize) {
        if n < self.shapes.len() {
            self.shapes.truncate(n);
            self.dirty = true;
        }
    }

    /// 登记本帧**唯一**脏子矩形（覆盖式，绝对逻辑像素 `x,y,w,h`）：`render` 据此把绘制裁剪收窄到
    /// 该区域。用于「仅局部内容变化」的场景（如 Chart 单条柱、选区框变化），配合
    /// [`crate::app::app::Application::request_redraw_dirty`] 实现只重绘子区、其余像素沿用上一帧。
    /// 尺寸 <= 0 视为无变化、不登记。
    pub fn set_damage_rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.damage_rects.clear();
        self.add_damage_rect(x, y, width, height);
    }

    /// 追加一个脏子矩形（多次调用取并集），用于同一帧内多个不相邻区域同时变化的场景。
    pub fn add_damage_rect(&mut self, x: f32, y: f32, width: f32, height: f32) {
        if width > 0.0 && height > 0.0 {
            self.damage_rects.push([x, y, width, height]);
        }
    }

    /// 清空脏子矩形，恢复整画布绘制路径（全量重绘前应调用）。
    pub fn clear_damage_rects(&mut self, ) {
        self.damage_rects.clear();
    }

    /// 计算本帧有效裁剪矩形（绝对逻辑像素 `(x, y, w, h)`）：
    /// - 无脏子矩形时取画布自身矩形（兜底防止绘制内容溢出到相邻区域）；
    /// - 有脏子矩形时取其并集与画布矩形的交集，把重绘收窄到变化子区。
    fn effective_clip(&self) -> (i32, i32, u32, u32) {
        let (ax, ay, aw, ah) = (self.x, self.y, self.width.max(0.0), self.height.max(0.0));
        if self.damage_rects.is_empty() {
            return (ax as i32, ay as i32, aw as u32, ah as u32);
        }
        let (canvas_x1, canvas_y1) = (ax + aw, ay + ah);
        let (mut ux0, mut uy0, mut ux1, mut uy1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &[rx, ry, rw, rh] in &self.damage_rects {
            ux0 = ux0.min(rx);
            uy0 = uy0.min(ry);
            ux1 = ux1.max(rx + rw);
            uy1 = uy1.max(ry + rh);
        }
        let ix0 = ax.max(ux0);
        let iy0 = ay.max(uy0);
        let ix1 = canvas_x1.min(ux1);
        let iy1 = canvas_y1.min(uy1);
        let w = (ix1 - ix0).max(0.0);
        let h = (iy1 - iy0).max(0.0);
        (ix0 as i32, iy0 as i32, w as u32, h as u32)
    }

    /// 绘制矩形
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制带边框的矩形
    pub fn draw_rect_with_border(&mut self, args: DrawRectWithBorderArgs) {
    let DrawRectWithBorderArgs { x, y, width, height, fill_color, stroke_color, stroke_width } = args;
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制圆形
    pub fn draw_circle(&mut self, center_x: f32, center_y: f32, radius: f32, color: Color) {
        self.mark_paint_origin();
        let circle = Circle::new(center_x, center_y, radius);
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Circle(
            huiyu_gui_graphics::shape::ShapeAttr(circle, draw_attr)
        ));
        self.dirty = true;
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
        let draw_attr = self.bake(self.stroke_color(color, width));
        self.shapes.push(Shape::Line(
            huiyu_gui_graphics::shape::ShapeAttr(line, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制文本
    pub fn draw_text(&mut self, x: i32, y: i32, text: String, font_size: f32, color: Color) {
        self.mark_paint_origin();
        let text_shape = Text::new(x, y, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.shapes.push(Shape::Text(
            huiyu_gui_graphics::shape::ShapeAttr(text_shape, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制加粗文本（增量 API，不影响既有 `draw_text` 调用方）：同 [`Self::draw_text`]，
    /// 但字体字重为 Bold（字重经 Font 传入光栅化器，由渲染层真正按粗体字形渲染）。
    /// 用于小字号、低对比背景（如波形网格上的逐搏心率标注）等需要提高笔画覆盖率、
    /// 增强可读性的场景。
    pub fn draw_text_bold(&mut self, x: i32, y: i32, text: String, font_size: f32, color: Color) {
        self.mark_paint_origin();
        let mut font = Font::new("Microsoft YaHei".to_string(), font_size);
        font.weight = FontWeight::Bold;
        let text_shape = Text::new(x, y, text).with_font(font);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.shapes.push(Shape::Text(
            huiyu_gui_graphics::shape::ShapeAttr(text_shape, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制折线路径：将一组依次连接的点作为单个 Shape 提交，一次 stroke 完成整条折线。
    /// 相比逐段调用 `draw_line`，避免每段各自的 PathBuilder 构建、pixmap 写锁获取与脏区登记，
    /// 显著降低折线图、坐标轴、连续轮廓等大量线段的绘制开销。
    ///
    /// - `points`：依次连接的顶点序列（至少 2 点，少于 2 点不产生任何绘制）。
    /// - `color` / `width`：整条折线统一的描边颜色与线宽。
    pub fn draw_path(&mut self, points: &[Point], color: Color, width: f32) {
        if points.len() < 2 {
            return;
        }
        self.mark_paint_origin();
        let draw_attr = self.bake(self.stroke_color(color, width));
        self.shapes.push(Shape::Polyline(
            huiyu_gui_graphics::shape::ShapeAttr(Polyline::from_points(points.to_vec()), draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制多条折线/线段：每个子序列是一条独立折线，全部合并为单个 Shape 一次 stroke 完成。
    /// 适合网格线、刻度线等由多条互不相连线段组成的场景。
    /// 不足 2 点的子序列会被自动忽略；若全部无效则不产生任何绘制。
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
        let draw_attr = self.bake(self.stroke_color(color, width));
        self.shapes.push(Shape::Polyline(
            huiyu_gui_graphics::shape::ShapeAttr(Polyline::new(subpaths), draw_attr)
        ));
        self.dirty = true;
    }

    /// 添加任意 Shape
    pub fn add_shape(&mut self, shape: Shape) {
        self.mark_paint_origin();
        self.shapes.push(shape);
        self.dirty = true;
    }

    // ==================== 变换状态（仿 HTML5/Android Canvas） ====================

    /// 压入当前变换矩阵（与 restore 成对使用）
    pub fn save(&mut self) {
        self.transform_stack.push(self.transform);
    }

    /// 弹出并恢复之前保存的变换矩阵；栈空时不做任何事
    pub fn restore(&mut self) {
        if let Some(t) = self.transform_stack.pop() {
            self.transform = t;
        }
    }

    /// 平移：在当前变换右侧复合平移（后续绘制相对移动 dx/dy）
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.transform = self.transform.then_translate(dx, dy);
    }

    /// 缩放：在当前变换右侧复合缩放
    pub fn scale(&mut self, sx: f32, sy: f32) {
        self.transform = self.transform.then_scale(sx, sy);
    }

    /// 旋转（弧度）：绕当前变换原点旋转
    pub fn rotate(&mut self, rad: f32) {
        self.transform = self.transform.then_rotate(rad);
    }

    /// 旋转（弧度）：绕画布坐标点 (cx, cy) 旋转
    pub fn rotate_at(&mut self, rad: f32, cx: f32, cy: f32) {
        self.transform = self.transform.then_rotate_at(rad, cx, cy);
    }

    /// 直接设置当前变换矩阵
    pub fn set_transform(&mut self, transform: Affine) {
        self.transform = transform;
    }

    /// 重置为单位矩阵（不清空变换栈）
    pub fn reset_transform(&mut self, ) {
        self.transform = Affine::identity();
    }

    /// 将当前变换烘焙到绘制属性（单位矩阵时不附加，保持零开销）
    fn bake(&self, attr: DrawAttr) -> DrawAttr {
        if self.transform.is_identity() {
            attr
        } else {
            attr.transform(self.transform)
        }
    }

    /// 构造单色填充属性
    fn fill_color(&self, color: Color) -> DrawAttr {
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)))
    }

    /// 构造单色描边属性
    fn stroke_color(&self, color: Color, width: f32) -> DrawAttr {
        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(width.max(1.0) as u32).color_style(ColorStyle::Color(color)))
    }

    // ==================== 补全的绘图方法 ====================

    /// 绘制圆角矩形（填充）
    pub fn draw_round_rect(&mut self, x: i32, y: i32, width: i32, height: i32, radius: f32, color: Color) {
        self.mark_paint_origin();
        let rect = Rectangle::new_with_radius(x, y, width, height, Radius::new_with_same(Unit::Px(radius as i32)));
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)));
        self.dirty = true;
    }

    /// 绘制圆角矩形（填充 + 描边）
    pub fn draw_round_rect_with_border(&mut self, args: DrawRoundRectWithBorderArgs) {
    let DrawRoundRectWithBorderArgs { x, y, width, height, radius, fill_color, stroke_color, stroke_width } = args;
        self.mark_paint_origin();
        let rect = Rectangle::new_with_radius(x, y, width, height, Radius::new_with_same(Unit::Px(radius as i32)));
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)));
        self.dirty = true;
    }

    /// 绘制圆形（填充 + 描边）
    pub fn draw_circle_with_border(&mut self, center_x: f32, center_y: f32, radius: f32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
        self.mark_paint_origin();
        let circle = Circle::new(center_x, center_y, radius);
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Circle(huiyu_gui_graphics::shape::ShapeAttr(circle, draw_attr)));
        self.dirty = true;
    }

    /// 绘制圆环轮廓（仅描边，不填充）
    pub fn draw_circle_outline(&mut self, center_x: f32, center_y: f32, radius: f32, color: Color, width: f32) {
        self.mark_paint_origin();
        let circle = Circle::new(center_x, center_y, radius);
        let draw_attr = self.bake(self.stroke_color(color, width));
        self.shapes.push(Shape::Circle(huiyu_gui_graphics::shape::ShapeAttr(circle, draw_attr)));
        self.dirty = true;
    }

    /// 绘制椭圆（中心 + 两半轴，填充）
    pub fn draw_ellipse(&mut self, center_x: f32, center_y: f32, radius_a: f32, radius_b: f32, color: Color) {
        self.mark_paint_origin();
        let ellipse = Ellipse { center: Point::new(center_x as i32, center_y as i32), radius_a, radius_b };
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Ellipse(huiyu_gui_graphics::shape::ShapeAttr(ellipse, draw_attr)));
        self.dirty = true;
    }

    /// 绘制椭圆（中心 + 两半轴，填充 + 描边）
    pub fn draw_ellipse_with_border(&mut self, args: DrawEllipseWithBorderArgs) {
    let DrawEllipseWithBorderArgs { center_x, center_y, radius_a, radius_b, fill_color, stroke_color, stroke_width } = args;
        self.mark_paint_origin();
        let ellipse = Ellipse { center: Point::new(center_x as i32, center_y as i32), radius_a, radius_b };
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Ellipse(huiyu_gui_graphics::shape::ShapeAttr(ellipse, draw_attr)));
        self.dirty = true;
    }

    /// 绘制轴对齐椭圆（以外接矩形定位，填充）
    pub fn draw_ellipse_in_box(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        self.mark_paint_origin();
        let ellipse_a = EllipseA { x, y, width, height };
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::EllipseA(huiyu_gui_graphics::shape::ShapeAttr(ellipse_a, draw_attr)));
        self.dirty = true;
    }

    /// 绘制弧线段（仅描边）。角度为弧度，以 x 轴正方向为 0、逆时针为正
    /// （屏幕 y 轴向下，视觉表现为顺时针；与 Sector 一致）。
    pub fn draw_arc(&mut self, args: DrawArcArgs) {
    let DrawArcArgs { center_x, center_y, radius, start_angle, end_angle, color, width } = args;
        self.mark_paint_origin();
        let arc = Arc { center: Point::new(center_x as i32, center_y as i32), radius: radius.max(0.0) as u32, start_angle, end_angle };
        let draw_attr = self.bake(self.stroke_color(color, width));
        self.shapes.push(Shape::Arc(huiyu_gui_graphics::shape::ShapeAttr(arc, draw_attr)));
        self.dirty = true;
    }

    /// 绘制扇形（填充，由圆心与起止角围成饼图区）。角度为弧度，约定同 draw_arc
    pub fn draw_sector(&mut self, center_x: f32, center_y: f32, radius: f32, start_angle: f32, end_angle: f32, color: Color) {
        self.mark_paint_origin();
        let sector = Sector { center: Point::new(center_x as i32, center_y as i32), radius: radius.max(0.0) as i32, start_angle, end_angle };
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Sector(huiyu_gui_graphics::shape::ShapeAttr(sector, draw_attr)));
        self.dirty = true;
    }

    /// 绘制扇形（填充 + 描边）
    pub fn draw_sector_with_border(&mut self, args: DrawSectorWithBorderArgs) {
    let DrawSectorWithBorderArgs { center_x, center_y, radius, start_angle, end_angle, fill_color, stroke_color, stroke_width } = args;
        self.mark_paint_origin();
        let sector = Sector { center: Point::new(center_x as i32, center_y as i32), radius: radius.max(0.0) as i32, start_angle, end_angle };
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Sector(huiyu_gui_graphics::shape::ShapeAttr(sector, draw_attr)));
        self.dirty = true;
    }

    /// 绘制三角形（填充）
    pub fn draw_triangle(&mut self, p1: &Point, p2: &Point, p3: &Point, color: Color) {
        self.mark_paint_origin();
        let triangle = Triangle { p1: p1.clone(), p2: p2.clone(), p3: p3.clone() };
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Triangle(huiyu_gui_graphics::shape::ShapeAttr(triangle, draw_attr)));
        self.dirty = true;
    }

    /// 绘制三角形（填充 + 描边）
    pub fn draw_triangle_with_border(&mut self, p1: &Point, p2: &Point, p3: &Point, fill_color: Color, stroke_color: Color, stroke_width: f32) {
        self.mark_paint_origin();
        let triangle = Triangle { p1: p1.clone(), p2: p2.clone(), p3: p3.clone() };
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Triangle(huiyu_gui_graphics::shape::ShapeAttr(triangle, draw_attr)));
        self.dirty = true;
    }

    /// 绘制多边形（首尾自动闭合，填充，环绕规则 Non-Zero）
    pub fn draw_polygon(&mut self, points: &[Point], color: Color) {
        self.fill_polygon(points, color, false);
    }

    /// 绘制多边形（首尾自动闭合，填充，**奇偶规则 Even-Odd**）：
    /// 自相交多边形（如五角星）的重叠区域将留空不填充。
    pub fn draw_polygon_even_odd(&mut self, points: &[Point], color: Color) {
        self.fill_polygon(points, color, true);
    }

    /// 绘制多边形（填充 + 描边，可选奇偶规则）
    pub fn draw_polygon_with_border(&mut self, points: &[Point], fill_color: Color, stroke_color: Color, stroke_width: f32, even_odd: bool) {
        if points.len() < 3 {
            return;
        }
        self.mark_paint_origin();
        let polygon = Polygon { points: points.to_vec(), even_odd };
        let draw_attr = self.bake(
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
                .stroke_attr(StrokeAttr::new().line_width(stroke_width.max(1.0) as u32).color_style(ColorStyle::Color(stroke_color))),
        );
        self.shapes.push(Shape::Polygon(huiyu_gui_graphics::shape::ShapeAttr(polygon, draw_attr)));
        self.dirty = true;
    }

    /// 多边形填充内部实现（奇偶规则可选）
    fn fill_polygon(&mut self, points: &[Point], color: Color, even_odd: bool) {
        if points.len() < 3 {
            return;
        }
        self.mark_paint_origin();
        let polygon = Polygon { points: points.to_vec(), even_odd };
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Polygon(huiyu_gui_graphics::shape::ShapeAttr(polygon, draw_attr)));
        self.dirty = true;
    }

    /// 填充闭合路径（单轮廓，首尾自动闭合，环绕规则）
    pub fn fill_path(&mut self, points: &[Point], color: Color) {
        self.fill_polygon(points, color, false);
    }

    /// 填充闭合路径（单轮廓，**奇偶规则**，自交处留空）
    pub fn fill_path_even_odd(&mut self, points: &[Point], color: Color) {
        self.fill_polygon(points, color, true);
    }

    /// 填充多轮廓路径：每条子轮廓首尾自动闭合；`even_odd` 为 true 时
    /// 内层轮廓区域留空（外圆+内圆=圆环、矩形内挖孔等效果）。
    pub fn fill_contours(&mut self, contours: &[&[Point]], color: Color, even_odd: bool) {
        let subpaths: Vec<Vec<Point>> = contours
            .iter()
            .filter(|c| c.len() >= 3)
            .map(|c| c.to_vec())
            .collect();
        if subpaths.is_empty() {
            return;
        }
        self.mark_paint_origin();
        let mut polyline = Polyline::new(subpaths);
        if even_odd {
            polyline = polyline.with_even_odd();
        }
        let draw_attr = self.bake(self.fill_color(color));
        self.shapes.push(Shape::Polyline(huiyu_gui_graphics::shape::ShapeAttr(polyline, draw_attr)));
        self.dirty = true;
    }

    /// 绘制圆环（奇偶规则双轮廓填充：外半径覆盖、内半径挖孔）
    pub fn draw_ring(&mut self, center_x: f32, center_y: f32, outer_radius: f32, inner_radius: f32, color: Color) {
        if inner_radius >= outer_radius || outer_radius <= 0.0 {
            return;
        }
        let outer = circle_contour(center_x, center_y, outer_radius, 64);
        let inner = circle_contour(center_x, center_y, inner_radius.max(0.0), 64);
        self.fill_contours(&[&outer, &inner], color, true);
    }

    /// 绘制图像：将 RGBA 像素数据绘制到目标矩形区域（自动缩放）。
    /// `data` 为非预乘 RGBA8；已预乘的数据请用 `add_shape(Shape::Image(ImageData::new_premultiplied(..)))`。
    pub fn draw_image(&mut self, args: DrawImageArgs) {
    let DrawImageArgs { data, img_width, img_height, dst_x, dst_y, dst_width, dst_height } = args;
        if img_width == 0 || img_height == 0 || dst_width <= 0.0 || dst_height <= 0.0 {
            return;
        }
        self.mark_paint_origin();
        self.shapes.push(Shape::Image(ImageData::new(data, img_width, img_height, dst_x, dst_y, dst_width, dst_height)));
        self.dirty = true;
    }
}

/// 采样圆轮廓：以 `segments` 段折线逼近圆周（用于多轮廓奇偶填充的圆环等）
fn circle_contour(cx: f32, cy: f32, radius: f32, segments: usize) -> Vec<Point> {
    let segments = segments.max(8);
    (0..segments)
        .map(|i| {
            let a = std::f32::consts::PI * 2.0 * i as f32 / segments as f32;
            Point::new((cx + radius * a.cos()) as i32, (cy + radius * a.sin()) as i32)
        })
        .collect()
}

impl Widget for Canvas {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        // 有效裁剪区：默认整画布；登记脏子矩形时收窄到变化子区（部分重绘），
        // 使背景/边框/图元都只在该子区内落笔，其余像素沿用上一帧。
        let (kx, ky, kw, kh) = self.effective_clip();
        render.push_clip(kx, ky, kw, kh);
        // 裁剪区的逻辑坐标边界（供逐图元包围盒相交测试）
        let (kx1, ky1, kx2, ky2) = (kx as f32, ky as f32, kx as f32 + kw as f32, ky as f32 + kh as f32);

        // 绘制背景
        if let Some(bg_style) = self.background_color.clone() {
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(
                huiyu_gui_graphics::shape::ShapeAttr(bg_rect, draw_attr)
            ));
        }

        // 绘制边框（用单个 stroke 矩形替代4个填充矩形）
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

        // 绘制所有存储的形状：
        // 1) 按 (当前位置 - 烘焙原点) 平移，使内容随 ScrollView 滚动与背景/边框同步位移；
        // 2) truncate_shapes 逐图元剔除：包围盒整体落在裁剪区外的图元直接跳过，
        //    不进入后端绘制路径（bounding_box 返回 None 者保守一律绘制）。
        let dx = self.x - self.painted_x;
        let dy = self.y - self.painted_y;
        let n = self.static_layer_count;
        if n > 0 && n <= self.shapes.len() {
            // ===== 静态层位图缓存路径（opt-in）=====
            // 把 shapes[0..n] 一次性离屏光栅化为位图并缓存，之后每帧只贴回位图、仅重新
            // 光栅化叠加层 shapes[n..]。命中时巨画布的数万顶点不再逐帧重建/光栅化——
            // 点击(全量重绘)与拖拽(局部重绘)同时受益。
            let sf = render.get_scale_factor();
            let key = StaticCacheKey {
                count: n,
                painted_x: self.painted_x,
                painted_y: self.painted_y,
                width: self.width,
                height: self.height,
                scale_factor: sf,
            };
            let need_capture = match self.static_cache.borrow().as_ref() {
                Some(c) => !c.key.matches(&key),
                None => true,
            };
            if need_capture {
                // 预平移到画布局部坐标（减去烘焙原点）后离屏捕获；仅在静态层变化时执行一次。
                let local: Vec<Shape> = self.shapes[..n]
                    .iter()
                    .map(|s| s.clone().translate(-self.painted_x, -self.painted_y))
                    .collect();
                let captured = render
                    .rasterize_static_bitmap(&local, self.width, self.height)
                    .map(|bmp| CachedStaticLayer {
                        width_px: bmp.width,
                        height_px: bmp.height,
                        premul_rgba: StdArc::new(bmp.premul_rgba),
                        key,
                    });
                *self.static_cache.borrow_mut() = captured;
            }
            // 命中缓存：位图贴回当前画布矩形（draw_shape 会自动烘焙当前 clip、把落笔收窄到脏区），
            // 再仅重新光栅化叠加层。未命中（后端不支持离屏捕获）则回退逐 shape 全量重绘。
            let replay = self
                .static_cache
                .borrow()
                .as_ref()
                .map(|c| (c.width_px, c.height_px, c.premul_rgba.clone()));
            match replay {
                Some((bw, bh, arc)) => {
                    let img = ImageData::new_premultiplied(arc, bw, bh, self.x, self.y, self.width, self.height);
                    render.draw_shape(Shape::Image(img));
                    for shape in &self.shapes[n..] {
                        let translated = shape.clone().translate(dx, dy);
                        if let Some([bx0, by0, bx1, by1]) = translated.bounding_box()
                            && (bx1 < kx1 || bx0 > kx2 || by1 < ky1 || by0 > ky2) {
                                continue;
                            }
                        render.draw_shape(translated);
                    }
                }
                None => {
                    for shape in &self.shapes {
                        let translated = shape.clone().translate(dx, dy);
                        if let Some([bx0, by0, bx1, by1]) = translated.bounding_box()
                            && (bx1 < kx1 || bx0 > kx2 || by1 < ky1 || by0 > ky2) {
                                continue;
                            }
                        render.draw_shape(translated);
                    }
                }
            }
        } else {
            for shape in &self.shapes {
                let translated = shape.clone().translate(dx, dy);
                if let Some([bx0, by0, bx1, by1]) = translated.bounding_box()
                    && (bx1 < kx1 || bx0 > kx2 || by1 < ky1 || by0 > ky2) {
                        continue;
                    }
                render.draw_shape(translated);
            }
        }

        render.pop_clip();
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

    /// Canvas 声明为可交互：其矩形需被 ScrollView 命中并转发 mousedown/mousedrag/mouseup，
    /// 使画布在滚动容器内同样支持框选、平行尺、测幅值等自定义鼠标交互（与顶层一致）。
    fn is_interactive(&self) -> bool { true }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}
