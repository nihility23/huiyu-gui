//! 进度条控件模块
//! 提供进度条组件，支持确定进度和不确定（动画）两种模式

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::widget::widget_trait::Widget;
use crate::component::widget::common::LayoutDirection;

/// 进度条状态枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ProgressStatus {
    /// 正常状态
    Normal,
    /// 成功状态
    Success,
    /// 警告状态
    Warning,
    /// 错误状态
    Error,
}

/// 进度条控件结构体
/// 用于显示操作进度的条形指示器
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Progress {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 当前进度值（需按 min/max 夹取，不参与字段宏，由 set_attr 手动处理）
    #[bind(skip)]
    pub value: f32,
    /// 最小值
    pub min_value: f32,
    /// 最大值
    pub max_value: f32,
    /// 进度条方向
    pub orientation: LayoutDirection,
    /// 是否显示百分比文本
    pub show_percentage: bool,
    /// 是否为不确定进度模式（动画滚动效果）
    pub indeterminate: bool,
    /// 不确定模式动画偏移量
    #[bind(skip)]
    pub indeterminate_offset: f32,
    /// 进度条状态
    pub status: ProgressStatus,
    /// 进度条填充颜色（可选，覆盖默认状态颜色）
    #[bind("color")]
    pub fill_color: Option<Color>,
    /// 轨道背景颜色
    #[bind("background-color")]
    pub track_color: Option<Color>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 条形高度（当方向为水平时为条形高度，垂直时为条形宽度）
    pub bar_thickness: f32,
    /// 百分比文字位置："start" / "center" / "end"（默认 center，向后兼容）
    pub text_position: String,
}

impl Progress {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            value: 0.0,
            min_value: 0.0,
            max_value: 100.0,
            orientation: LayoutDirection::Horizontal,
            show_percentage: false,
            indeterminate: false,
            indeterminate_offset: 0.0,
            status: ProgressStatus::Normal,
            fill_color: None,
            track_color: None,
            border_radius: 0.0,
            bar_thickness: 0.0, // 0 表示自动（使用控件高度/宽度）
            text_position: "center".to_string(),
        }
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
        self.value = self.value.clamp(min, max);
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min_value, self.max_value);
    }

    /// 获取百分比（0~100）
    pub fn get_percentage(&self) -> f32 {
        let range = self.max_value - self.min_value;
        if range == 0.0 {
            return 0.0;
        }
        (self.value - self.min_value) / range * 100.0
    }

    /// 推进不确定模式动画
    pub fn tick(&mut self) {
        if self.indeterminate {
            self.indeterminate_offset += 2.0;
            let max_offset = match self.orientation {
                LayoutDirection::Horizontal => self.width,
                LayoutDirection::Vertical => self.height,
            };
            if self.indeterminate_offset > max_offset {
                self.indeterminate_offset = -max_offset * 0.4;
            }
        }
    }

    /// 获取当前状态对应的填充颜色
    fn get_fill_color(&self) -> Color {
        if let Some(color) = self.fill_color {
            return color;
        }
        match self.status {
            ProgressStatus::Normal => Color::rgb(100, 150, 250),
            ProgressStatus::Success => Color::rgb(82, 196, 26),
            ProgressStatus::Warning => Color::rgb(250, 173, 20),
            ProgressStatus::Error => Color::rgb(245, 63, 63),
        }
    }

    /// 获取轨道背景颜色
    fn get_track_color(&self) -> Color {
        self.track_color.unwrap_or(Color::rgb(40, 40, 45))
    }
}

impl Progress {
    pub fn render(&self, render: &mut dyn Render) {
        // 先用背景色填充整个 Progress 区域，清除旧内容（避免增量渲染时残影）。
        // 该底色矩形与轨道同盒，若设了 border-radius 需一并倒角：否则直角底色的四角会
        // 从圆角轨道下方露出，表现为「填充/轨道倒了角、背景却没跟着倒」。半径取
        // border-radius 与盒子短边一半的较小值，与轨道渲染的收敛规则保持一致。
        let box_r = match self.orientation {
            LayoutDirection::Horizontal => (self.border_radius.min(self.height / 2.0)).max(0.0) as i32,
            LayoutDirection::Vertical => (self.border_radius.min(self.width / 2.0)).max(0.0) as i32,
        };
        let bg_color = Color::rgba(30, 30, 35, 255);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        let bg_rect = if box_r > 0 {
            Rectangle::new_with_radius(
                self.x as i32, self.y as i32, self.width as i32, self.height as i32,
                Radius::new_with_same(Unit::Px(box_r)),
            )
        } else {
            Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32)
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let fill_color = self.get_fill_color();
        let track_color = self.get_track_color();

        match self.orientation {
            LayoutDirection::Horizontal => self.render_horizontal(render, fill_color, track_color),
            LayoutDirection::Vertical => self.render_vertical(render, fill_color, track_color),
        }

        // 绘制百分比文字（位置由 text_position 决定：start/center/end，默认居中向后兼容）
        if self.show_percentage && !self.indeterminate {
            let percentage = self.get_percentage();
            let percent_text = format!("{:.0}%", percentage);
            let font_size = 10.0;
            // 使用渲染器测量文本宽度，实现按位置对齐
            let text_width = render.get_text_width(&percent_text, font_size);
            let (text_x, text_y) = self.compute_text_pos(font_size, text_width);
            let text_color = Color::rgb(220, 220, 220);
            let text_shape = Text::new(text_x as i32, text_y as i32, percent_text)
                .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        }
    }

    /// 计算百分比文字左上角坐标（纯几何，供单测）。
    /// 主轴随 orientation 切换：水平沿宽度、垂直沿高度（垂直填充自底向上，故 end=顶部、start=底部）；
    /// 副轴恒居中。贴端保留 4px 内缩避免文字与端点齐平被裁。center 分支与旧渲染完全一致。
    fn compute_text_pos(&self, font_size: f32, text_width: f32) -> (f32, f32) {
        const PAD: f32 = 4.0;
        match self.orientation {
            LayoutDirection::Horizontal => {
                let text_y = self.y + (self.height - font_size) / 2.0;
                let text_x = match self.text_position.as_str() {
                    "start" => self.x + PAD,
                    "end" => self.x + self.width - text_width - PAD,
                    _ => self.x + (self.width - text_width) / 2.0,
                };
                (text_x, text_y)
            }
            LayoutDirection::Vertical => {
                let text_x = self.x + (self.width - text_width) / 2.0;
                let text_y = match self.text_position.as_str() {
                    "start" => self.y + self.height - font_size - PAD,
                    "end" => self.y + PAD,
                    _ => self.y + (self.height - font_size) / 2.0,
                };
                (text_x, text_y)
            }
        }
    }

    fn render_horizontal(&self, render: &mut dyn Render, fill_color: Color, track_color: Color) {
        let bar_height = if self.bar_thickness > 0.0 {
            self.bar_thickness
        } else {
            self.height
        };
        let bar_y = self.y + (self.height - bar_height) / 2.0;
        // 圆角半径（倒角）：不超过条形厚度的一半，避免圆角相互吞没
        let r = (self.border_radius.min(bar_height / 2.0)).max(0.0) as i32;
        let radius = Radius::new_with_same(Unit::Px(r));

        // 绘制轨道背景
        let track_rect = Rectangle::new_with_radius(self.x as i32, bar_y as i32, self.width as i32, bar_height as i32, radius.clone());
        let track_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, track_draw_attr)));

        if self.indeterminate {
            // 不确定模式：绘制滑动条
            let slide_width = self.width * 0.3;
            let slide_x = self.x + self.indeterminate_offset;
            let slide_rect = Rectangle::new_with_radius(
                slide_x.max(self.x) as i32,
                bar_y as i32,
                slide_width as i32,
                bar_height as i32,
                radius,
            );
            let slide_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(slide_rect, slide_draw_attr)));
        } else {
            // 确定模式：根据百分比绘制填充
            let percentage = self.get_percentage() / 100.0;
            let fill_width = self.width * percentage;
            if fill_width > 0.0 {
                let fill_rect = Rectangle::new_with_radius(
                    self.x as i32,
                    bar_y as i32,
                    fill_width as i32,
                    bar_height as i32,
                    radius,
                );
                let fill_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect, fill_draw_attr)));
            }
        }
    }

    fn render_vertical(&self, render: &mut dyn Render, fill_color: Color, track_color: Color) {
        let bar_width = if self.bar_thickness > 0.0 {
            self.bar_thickness
        } else {
            self.width
        };
        let bar_x = self.x + (self.width - bar_width) / 2.0;
        // 圆角半径（倒角）：不超过条形宽度的一半
        let r = (self.border_radius.min(bar_width / 2.0)).max(0.0) as i32;
        let radius = Radius::new_with_same(Unit::Px(r));

        // 绘制轨道背景
        let track_rect = Rectangle::new_with_radius(bar_x as i32, self.y as i32, bar_width as i32, self.height as i32, radius.clone());
        let track_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, track_draw_attr)));

        if self.indeterminate {
            // 不确定模式：绘制滑动条
            let slide_height = self.height * 0.3;
            let slide_y = self.y + self.height - self.indeterminate_offset - slide_height;
            let slide_rect = Rectangle::new_with_radius(
                bar_x as i32,
                slide_y.max(self.y).min(self.y + self.height - slide_height) as i32,
                bar_width as i32,
                slide_height as i32,
                radius,
            );
            let slide_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(slide_rect, slide_draw_attr)));
        } else {
            // 确定模式：根据百分比从底部向上填充
            let percentage = self.get_percentage() / 100.0;
            let fill_height = self.height * percentage;
            if fill_height > 0.0 {
                let fill_rect = Rectangle::new_with_radius(
                    bar_x as i32,
                    (self.y + self.height - fill_height) as i32,
                    bar_width as i32,
                    fill_height as i32,
                    radius,
                );
                let fill_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect, fill_draw_attr)));
            }
        }
    }
}

impl Widget for Progress {
    fn render(&self, render: &mut dyn Render) {
        Progress::render(self, render);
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
        // value 需按 min/max 夹取（宏只做裸赋值不夹取），不走字段宏。
        if attr_name == "value" {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                self.value = v.clamp(self.min_value, self.max_value);
            }
            return;
        }
        // 其余可解析字段（color/background-color/min-value/max-value/show-percentage/indeterminate 等）
        // 交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    #[test]
    fn center_horizontal_is_backward_compatible() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "center".to_string();
        let (x, y) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, (200.0 - 30.0) / 2.0); // 85，与旧渲染一致
        assert_eq!(y, (20.0 - 10.0) / 2.0);   // 5
    }

    #[test]
    fn start_horizontal_uses_pad() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "start".to_string();
        let (x, _) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, 4.0);
    }

    #[test]
    fn end_horizontal_uses_track_right_minus_pad() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "end".to_string();
        let (x, _) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, 200.0 - 30.0 - 4.0); // 166
    }

    #[test]
    fn end_vertical_is_at_top() {
        let mut p = Progress::new(0.0, 0.0, 20.0, 200.0);
        p.orientation = LayoutDirection::Vertical;
        p.text_position = "end".to_string();
        let (_, y) = p.compute_text_pos(10.0, 8.0);
        assert_eq!(y, 4.0); // 顶部（垂直填充自底向上，end=顶）
    }

    #[test]
    fn start_vertical_is_at_bottom() {
        let mut p = Progress::new(0.0, 0.0, 20.0, 200.0);
        p.orientation = LayoutDirection::Vertical;
        p.text_position = "start".to_string();
        let (_, y) = p.compute_text_pos(10.0, 8.0);
        assert_eq!(y, 200.0 - 10.0 - 4.0); // 底部
    }

    #[test]
    fn set_attr_binds_text_position() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.set_attr("text-position", "end");
        assert_eq!(p.text_position, "end");
    }
}
