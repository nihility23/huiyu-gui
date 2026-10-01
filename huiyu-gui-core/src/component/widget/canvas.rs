//! 画布控件模块
//! 提供2D绘图功能的画布组件，支持通过 View 的 on_update 生命周期方法进行绘制更新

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

/// 画布结构体
/// 存储绘制命令列表，render 时通过 Render trait 输出
pub struct Canvas {
    /// UI 中声明的 id 名（多画布场景按此分发各自的绘制逻辑）
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub background_color: Option<Color>,
    pub border_color: Option<Color>,
    pub border_width: Option<f32>,
    pub border_radius: f32,
    /// 存储的绘制命令
    shapes: Vec<Shape>,
    /// 绘制内容烘焙时的画布原点（滚动时据此平移 shapes，使其跟随画布移动）
    painted_x: f32,
    painted_y: f32,
    /// 是否需要重绘
    pub dirty: bool,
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
            dirty: true,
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
    }

    /// 绘制矩形
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        self.shapes.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制带边框的矩形
    pub fn draw_rect_with_border(&mut self, x: i32, y: i32, width: i32, height: i32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
        self.mark_paint_origin();
        let rect = Rectangle::new(x, y, width, height);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)))
            .stroke_attr(StrokeAttr::new().line_width(stroke_width as u32).color_style(ColorStyle::Color(stroke_color)));
        self.shapes.push(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
        self.dirty = true;
    }

    /// 绘制圆形
    pub fn draw_circle(&mut self, center_x: f32, center_y: f32, radius: f32, color: Color) {
        self.mark_paint_origin();
        let circle = Circle::new(center_x, center_y, radius);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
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
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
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
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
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
        let draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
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
}

impl Widget for Canvas {
    fn render(&self, render: &mut dyn Render) {
        // 绘制背景
        if let Some(bg_color) = self.background_color {
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(
                huiyu_gui_graphics::shape::ShapeAttr(bg_rect, draw_attr)
            ));
        }

        // 绘制边框（用单个 stroke 矩形替代4个填充矩形）
        if let Some(border_color) = self.border_color {
            let bw = self.border_width.unwrap_or(1.0);
            let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new()
                    .line_width(bw as u32)
                    .color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(
                huiyu_gui_graphics::shape::ShapeAttr(border_rect, draw_attr)
            ));
        }

        // 绘制所有存储的形状：
        // 1) 按 (当前位置 - 烘焙原点) 平移，使内容随 ScrollView 滚动与背景/边框同步位移；
        // 2) 裁剪到画布自身矩形，兜底防止绘制内容溢出到相邻区域。
        let dx = self.x - self.painted_x;
        let dy = self.y - self.painted_y;
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
        for shape in &self.shapes {
            render.draw_shape(shape.clone().translate(dx, dy));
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::widget_trait::parse_color;
        match attr_name {
            "id" => self.id = value.to_string(),
            "background-color" => self.background_color = parse_color(value),
            "border-color" => self.border_color = parse_color(value),
            _ => {}
        }
    }
}
