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
use huiyu_gui_graphics::basic_shape::arc::Arc;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::transform::Affine;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use std::sync::Arc as StdArc;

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
    /// 当前用户变换矩阵：后续所有 draw_* 烘焙到各自 Shape 的 DrawAttr.transform，
    /// 渲染时与 DPI 缩放复合后作用于填充与描边（HTML5 Canvas 语义）。
    pub transform: Affine,
    /// save()/restore() 用的变换状态栈
    transform_stack: Vec<Affine>,
    /// 是否需要重绘
    pub dirty: bool,
    /// 本帧脏子矩形集合（绝对逻辑像素，与 shape 烘焙坐标同一空间）。
    /// 非空时 `render` 把裁剪收窄到这些矩形的并集，使增量重绘仅光栅化/拷贝/提交真正变化的子区域；
    /// 为空表示整画布脏（首帧 / 整屏变化 / resize 兜底），行为与历史一致。
    damage_rects: Vec<(f32, f32, f32, f32)>,
    // ==================== 测幅值交互 ====================
    /// 测量模式开关：为 true 时 render 叠加半透明蒙版，接受按下/拖拽/抬起框选
    pub measure_mode: bool,
    /// 是否正在拖拽框选中（按下未抬起）
    pub is_selecting: bool,
    /// 框选起点（绝对逻辑像素）
    pub sel_x0: f32,
    pub sel_y0: f32,
    /// 框选当前点（绝对逻辑像素）
    pub sel_x1: f32,
    pub sel_y1: f32,
    /// 已确定的测量选区（绝对逻辑像素，测量完成后保留用于持续显示选框）
    pub result: Option<(f32, f32, f32, f32)>,
    /// 已确定的最大值标注点（绝对逻辑像素）
    pub peak: Option<(f32, f32)>,
    // ==================== 平行尺交互 ====================
    /// 平行尺模式开关：为 true 时 render 叠加两条竖向卡尺线并显示间期/心率
    pub ruler_mode: bool,
    /// 卡尺线 1 的横坐标（绝对逻辑像素）
    pub ruler_x1: f32,
    /// 卡尺线 2 的横坐标（绝对逻辑像素）
    pub ruler_x2: f32,
    /// 1 秒占多少像素（线间距换算为时间所需，由 View 按当前波速注入）
    pub ruler_px_per_sec: f32,
    /// 当前拖拽对象：0=未拖拽 1=线1 2=线2 3=整体平移
    pub ruler_drag: u8,
    /// 按下时的参照鼠标 x 与两线初始位置（整体平移据此计算偏移）
    pub ruler_start_x: f32,
    pub ruler_start_x1: f32,
    pub ruler_start_x2: f32,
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
            measure_mode: false,
            is_selecting: false,
            sel_x0: 0.0,
            sel_y0: 0.0,
            sel_x1: 0.0,
            sel_y1: 0.0,
            result: None,
            peak: None,
            ruler_mode: false,
            ruler_x1: 0.0,
            ruler_x2: 0.0,
            ruler_px_per_sec: 0.0,
            ruler_drag: 0,
            ruler_start_x: 0.0,
            ruler_start_x1: 0.0,
            ruler_start_x2: 0.0,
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

    /// 设置本帧唯一脏子矩形（清空旧记录）。坐标为绝对逻辑像素。
    /// 供增量重绘时把渲染裁剪收窄到实际变化区域。
    pub fn set_damage_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.damage_rects.clear();
        self.damage_rects.push((x, y, w, h));
    }

    /// 追加一个脏子矩形（多处局部变化时并入并集）。坐标为绝对逻辑像素。
    pub fn add_damage_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.damage_rects.push((x, y, w, h));
    }

    /// 清空脏子矩形集合 = 整画布脏（首帧 / 整屏变化 / resize 兜底）。
    pub fn clear_damage_rects(&mut self) {
        self.damage_rects.clear();
    }

    // ==================== 测幅值交互方法 ====================

    /// 进入/退出测量模式。退出时清除选框与峰值标注。
    pub fn set_measure_mode(&mut self, on: bool) {
        self.measure_mode = on;
        if on {
            self.ruler_mode = false;
            self.ruler_drag = 0;
        } else {
            self.is_selecting = false;
        }
        self.dirty = true;
    }

    /// 设置测量结果选区与峰值点（绝对逻辑像素），用于测量完成后持续显示选框。
    pub fn set_measure_result(&mut self, rect: Option<(f32, f32, f32, f32)>, peak: Option<(f32, f32)>) {
        self.result = rect;
        self.peak = peak;
        self.dirty = true;
    }

    /// 按下开始框选：记录起点，清选区结果。
    pub fn begin_selection(&mut self, x: f32, y: f32) {
        self.is_selecting = true;
        self.sel_x0 = x;
        self.sel_y0 = y;
        self.sel_x1 = x;
        self.sel_y1 = y;
        self.result = None;
        self.peak = None;
        self.dirty = true;
    }

    /// 拖拽更新框选当前点。
    pub fn update_selection(&mut self, x: f32, y: f32) {
        self.sel_x1 = x;
        self.sel_y1 = y;
        self.dirty = true;
    }

    /// 抬起结束框选，返回归一化后的选区矩形 (x0,y0,x1,y1)（绝对逻辑像素）。
    /// 非选框状态返回 None。
    pub fn finish_selection(&mut self) -> Option<(f32, f32, f32, f32)> {
        if !self.is_selecting {
            return None;
        }
        self.is_selecting = false;
        self.dirty = true;
        Some((
            self.sel_x0.min(self.sel_x1),
            self.sel_y0.min(self.sel_y1),
            self.sel_x0.max(self.sel_x1),
            self.sel_y0.max(self.sel_y1),
        ))
    }

    // ==================== 平行尺交互方法 ====================

    /// 进入平行尺模式：放置两条竖向卡尺线并注入波速换算基准。与测量模式互斥。
    pub fn enable_ruler(&mut self, x1: f32, x2: f32, px_per_sec: f32) {
        self.ruler_mode = true;
        self.measure_mode = false;
        self.is_selecting = false;
        self.result = None;
        self.peak = None;
        self.ruler_x1 = x1;
        self.ruler_x2 = x2;
        self.ruler_px_per_sec = px_per_sec;
        self.ruler_drag = 0;
        self.dirty = true;
    }

    /// 退出平行尺模式。
    pub fn disable_ruler(&mut self) {
        self.ruler_mode = false;
        self.ruler_drag = 0;
        self.dirty = true;
    }

    /// 按下选择拖拽对象：命中某条线（阈值内）拖该线，两线之间拖整体平移，否则拖最近的一条。
    /// 返回是否进入拖拽。
    pub fn ruler_begin_drag(&mut self, x: f32) -> bool {
        if !self.ruler_mode {
            return false;
        }
        let thr = 8.0;
        let d1 = (x - self.ruler_x1).abs();
        let d2 = (x - self.ruler_x2).abs();
        let lo = self.ruler_x1.min(self.ruler_x2);
        let hi = self.ruler_x1.max(self.ruler_x2);
        self.ruler_start_x = x;
        self.ruler_start_x1 = self.ruler_x1;
        self.ruler_start_x2 = self.ruler_x2;
        self.ruler_drag = if d1 <= thr && d1 <= d2 {
            1
        } else if d2 <= thr {
            2
        } else if x > lo && x < hi {
            3
        } else if d1 <= d2 {
            1
        } else {
            2
        };
        self.dirty = true;
        true
    }

    /// 拖拽更新卡尺线位置（依拖拽对象移动单线或整体平移，并夹取到画布范围）。
    pub fn ruler_drag_move(&mut self, x: f32) {
        match self.ruler_drag {
            1 => self.ruler_x1 = x,
            2 => self.ruler_x2 = x,
            3 => {
                let d = x - self.ruler_start_x;
                self.ruler_x1 = self.ruler_start_x1 + d;
                self.ruler_x2 = self.ruler_start_x2 + d;
            }
            _ => return,
        }
        let max_x = self.x + self.width;
        self.ruler_x1 = self.ruler_x1.clamp(self.x, max_x);
        self.ruler_x2 = self.ruler_x2.clamp(self.x, max_x);
        self.dirty = true;
    }

    /// 抬起结束拖拽。
    pub fn ruler_end_drag(&mut self) {
        if self.ruler_drag != 0 {
            self.ruler_drag = 0;
            self.dirty = true;
        }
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
    pub fn draw_rect_with_border(&mut self, x: i32, y: i32, width: i32, height: i32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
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
    pub fn reset_transform(&mut self) {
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
    pub fn draw_round_rect_with_border(&mut self, x: i32, y: i32, width: i32, height: i32, radius: f32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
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
    pub fn draw_ellipse_with_border(&mut self, center_x: f32, center_y: f32, radius_a: f32, radius_b: f32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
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
    pub fn draw_arc(&mut self, center_x: f32, center_y: f32, radius: f32, start_angle: f32, end_angle: f32, color: Color, width: f32) {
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
    pub fn draw_sector_with_border(&mut self, center_x: f32, center_y: f32, radius: f32, start_angle: f32, end_angle: f32, fill_color: Color, stroke_color: Color, stroke_width: f32) {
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
    pub fn draw_image(&mut self, data: StdArc<Vec<u8>>, img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_width: f32, dst_height: f32) {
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

/// 以绝对逻辑像素坐标填充一个矩形到 render（用于测幅值蒙版/边框的即时叠加绘制）。
/// 宽或高非正时不产生任何绘制。
fn draw_filled_rect(render: &mut dyn Render, x0: f32, y0: f32, x1: f32, y1: f32, color: Color) {
    let w = (x1 - x0).max(0.0);
    let h = (y1 - y0).max(0.0);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let rect = Rectangle::new(x0 as i32, y0 as i32, w as i32, h as i32);
    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Rectangle(
        huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
    ));
}

/// 以绝对逻辑像素坐标绘制一个矩形描边轮廓（用于测幅值选框边框）。
fn draw_rect_border(render: &mut dyn Render, x0: f32, y0: f32, x1: f32, y1: f32, color: Color, width: f32) {
    let w = (x1 - x0).max(0.0);
    let h = (y1 - y0).max(0.0);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let rect = Rectangle::new(x0 as i32, y0 as i32, w as i32, h as i32);
    let draw_attr = DrawAttr::new()
        .stroke_attr(StrokeAttr::new().line_width(width.max(1.0) as u32).color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Rectangle(
        huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
    ));
}

/// 以绝对逻辑像素坐标绘制一条线段到 render（用于平行尺卡尺线的即时叠加绘制）。
fn draw_line_abs(render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
    let line = Line {
        p1: Point::new(x1 as i32, y1 as i32),
        p2: Point::new(x2 as i32, y2 as i32),
        width,
        color,
    };
    let draw_attr = DrawAttr::new()
        .stroke_attr(StrokeAttr::new().line_width(width.max(1.0) as u32).color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Line(
        huiyu_gui_graphics::shape::ShapeAttr(line, draw_attr)
    ));
}

/// 以绝对逻辑像素坐标绘制一段文本到 render（用于平行尺间期/心率标注）。
fn draw_text_abs(render: &mut dyn Render, x: f32, y: f32, text: String, font_size: f32, color: Color) {
    let text_shape = Text::new(x as i32, y as i32, text)
        .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    render.draw_shape(Shape::Text(
        huiyu_gui_graphics::shape::ShapeAttr(text_shape, draw_attr)
    ));
}

impl Widget for Canvas {
    fn render(&self, render: &mut dyn Render) {
        // 脏子矩形裁剪：仅当声明了 damage_rects 时启用（增量局部重绘路径）。
        // damage_rects 为空时维持历史行为——背景/边框整幅绘制、形状裁剪到画布矩形，零回归。
        let has_damage = !self.damage_rects.is_empty();
        if has_damage {
            let (mut ux1, mut uy1) = (f32::MAX, f32::MAX);
            let (mut ux2, mut uy2) = (f32::MIN, f32::MIN);
            for &(rx, ry, rw, rh) in &self.damage_rects {
                ux1 = ux1.min(rx);
                uy1 = uy1.min(ry);
                ux2 = ux2.max(rx + rw);
                uy2 = uy2.max(ry + rh);
            }
            // 与画布矩形求交，得到本帧实际裁剪区域。
            let cx1 = ux1.max(self.x);
            let cy1 = uy1.max(self.y);
            let cx2 = ux2.min(self.x + self.width);
            let cy2 = uy2.min(self.y + self.height);
            let cw = (cx2 - cx1).max(0.0);
            let ch = (cy2 - cy1).max(0.0);
            // 脏区与画布无交集：整帧无可见变化，直接跳过（含背景/边框），沿用上一帧像素。
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
            // 外层裁剪把背景/边框也收窄到脏区：增量路径下其余像素须保持不变，
            // 否则整幅背景覆盖会把脏区外的画面抹成背景色，抵消子区域收益。
            render.push_clip(cx1 as i32, cy1 as i32, cw as u32, ch as u32);
        }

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
        // 2) 裁剪到画布自身矩形，兜底防止绘制内容溢出到相邻区域（存在外层脏区裁剪时取交集）。
        let dx = self.x - self.painted_x;
        let dy = self.y - self.painted_y;
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
        for shape in &self.shapes {
            render.draw_shape(shape.clone().translate(dx, dy));
        }

        // 测幅值蒙版与选框叠加：坐标为绝对逻辑像素，与鼠标事件同一空间，仍受画布矩形裁剪。
        let cx = self.x;
        let cy = self.y;
        let cx2 = self.x + self.width;
        let cy2 = self.y + self.height;
        // 当前选区：拖拽中优先取实时框，否则取测量完成后的持久结果
        let sel = if self.is_selecting {
            Some((
                self.sel_x0.min(self.sel_x1),
                self.sel_y0.min(self.sel_y1),
                self.sel_x0.max(self.sel_x1),
                self.sel_y0.max(self.sel_y1),
            ))
        } else {
            self.result
        };
        let mask_color = Color::rgba(0, 0, 0, 90);
        let border_color = Color::rgb(0, 0, 255);
        if self.measure_mode {
            match sel {
                Some((sx0, sy0, sx1, sy1)) => {
                    // 收窄到画布矩形
                    let sx0 = sx0.max(cx);
                    let sy0 = sy0.max(cy);
                    let sx1 = sx1.min(cx2);
                    let sy1 = sy1.min(cy2);
                    // 选区之外四块暗矩形，形成挖孔蒙版
                    draw_filled_rect(render, cx, cy, sx0, sy1, mask_color);
                    draw_filled_rect(render, sx1, cy, cx2, sy1, mask_color);
                    draw_filled_rect(render, sx0, cy, sx1, sy0, mask_color);
                    draw_filled_rect(render, sx0, sy1, sx1, cy2, mask_color);
                    // 选区蓝色边框
                    draw_rect_border(render, sx0, sy0, sx1, sy1, border_color, 1.5);
                }
                None => {
                    // 尚无选区：整幅暗化提示进入测量
                    draw_filled_rect(render, cx, cy, cx2, cy2, mask_color);
                }
            }
        } else if let Some((sx0, sy0, sx1, sy1)) = self.result {
            // 退出测量模式后仍保留选框边框
            draw_rect_border(render, sx0, sy0, sx1, sy1, border_color, 1.5);
        }
        // 峰值标注圆点
        if let Some((px, py)) = self.peak {
            let circle = Circle::new(px, py, 4.0);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
            render.draw_shape(Shape::Circle(
                huiyu_gui_graphics::shape::ShapeAttr(circle, draw_attr)
            ));
        }

        // 平行尺：两条竖向卡尺线 + 顶部连接括号 + 间期/心率标注
        if self.ruler_mode {
            let lo = self.ruler_x1.min(self.ruler_x2);
            let hi = self.ruler_x1.max(self.ruler_x2);
            let cal = Color::rgb(0, 150, 60);
            let top = self.y;
            let bot = self.y + self.height;
            draw_line_abs(render, self.ruler_x1, top, self.ruler_x1, bot, cal, 1.5);
            draw_line_abs(render, self.ruler_x2, top, self.ruler_x2, bot, cal, 1.5);
            // 顶部括号：水平连线 + 两端向下短刻度
            let by = self.y + 10.0;
            draw_line_abs(render, self.ruler_x1, by, self.ruler_x2, by, cal, 1.0);
            draw_line_abs(render, self.ruler_x1, by, self.ruler_x1, by + 6.0, cal, 1.0);
            draw_line_abs(render, self.ruler_x2, by, self.ruler_x2, by + 6.0, cal, 1.0);
            // 间期换算：线间距(px) / px_per_sec * 1000 = ms；心率 = 60000 / ms
            let ms = if self.ruler_px_per_sec > 0.0 {
                (hi - lo) / self.ruler_px_per_sec * 1000.0
            } else {
                0.0
            };
            let label = if ms > 0.5 {
                format!("{:.0} ms · {:.0} bpm", ms, 60000.0 / ms)
            } else {
                "0 ms".to_string()
            };
            let text_w = label.len() as f32 * 7.0;
            let tx = ((lo + hi) * 0.5 - text_w * 0.5).clamp(self.x + 2.0, (self.x + self.width - text_w - 2.0).max(self.x + 2.0));
            draw_text_abs(render, tx, self.y + 26.0, label, 13.0, cal);
        }

        render.pop_clip();

        // 与上面的外层脏区裁剪配对弹出。
        if has_damage {
            render.pop_clip();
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
