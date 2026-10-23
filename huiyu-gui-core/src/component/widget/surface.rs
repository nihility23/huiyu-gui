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
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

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
    /// 之后 render 不再输出曲面内容。
    pub fn destroy(&mut self) {
        self.state = SurfaceState::Destroyed;
        self.locked = false;
        self.back_buffer.clear();
        self.front_buffer.clear();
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
}

impl Widget for Surface {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        // 曲面已销毁：不输出任何内容（连背景/边框也不画，符合 surfaceDestroyed 语义）
        if self.state == SurfaceState::Destroyed {
            return;
        }

        // 绘制背景
        if let Some(bg_style) = self.background_color.clone() {
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(
                huiyu_gui_graphics::shape::ShapeAttr(bg_rect, draw_attr)
            ));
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
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
        for shape in &self.front_buffer {
            render.draw_shape(shape.clone().translate(dx, dy));
        }
        render.pop_clip();
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        // 尺寸变化触发 surfaceChanged 语义（Created 态下记录变更并标脏）
        if (width - self.width).abs() > 0.01 || (height - self.height).abs() > 0.01 {
            self.width = width;
            self.height = height;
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
            "create" => {
                if value == "true" { self.create(); }
                return;
            }
            "destroy" => {
                if value == "true" { self.destroy(); }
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
