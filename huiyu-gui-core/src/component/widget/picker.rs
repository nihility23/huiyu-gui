//! 选择器控件模块
//! 提供下拉选择器组件，支持颜色、日期、时间等多种选择类型

use crate::component::widget::common::LayoutDirection;
use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

/// 选择器类型枚举
/// 定义支持的不同数据选择类型
pub enum PickerType {
    /// 颜色选择器
    Color,
    /// 日期选择器
    Date,
    /// 时间选择器
    Time,
    /// 日期时间选择器
    DateTime,
    /// 自定义类型（带标识字符串）
    Custom(String),
}

/// 选择器结构体
/// 下拉式选择组件，允许用户从预定义选项中选择值
pub struct Picker {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 控件是否可见
    pub is_visible: bool,
    /// 下拉面板是否展开
    pub is_expanded: bool,
    /// 控件是否获得焦点
    pub is_focused: bool,
    /// 选择器的类型
    pub picker_type: PickerType,
    /// 当前选中的值（可选）
    pub value: Option<String>,
    /// 选择器的标题/提示文本
    pub title: String,
    /// 下拉方向（垂直或水平）
    pub direction: LayoutDirection,
}

impl Picker {
    pub fn new(x: f32, y: f32, width: f32, height: f32, picker_type: PickerType) -> Self {
        Self {
            x, y, width, height,
            is_visible: true,
            is_expanded: false,
            is_focused: false,
            picker_type,
            value: None,
            title: "Select".to_string(),
            direction: LayoutDirection::Vertical,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = Some(value.to_string());
    }

    pub fn get_value(&self) -> Option<&String> {
        self.value.as_ref()
    }

    pub fn expand(&mut self) {
        self.is_expanded = true;
    }

    pub fn collapse(&mut self) {
        self.is_expanded = false;
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}

impl Picker {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        let bg_color = if self.is_focused {
            Color::rgb(60, 60, 70)
        } else {
            Color::rgb(50, 50, 55)
        };

        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(bg_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
        };

        let border_width = 1.0;
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let display_text = self.value.as_ref().map(|s| s.as_str()).unwrap_or(&self.title);
        let display_text_obj = Text::new((self.x + 10.0) as i32, (self.y + (self.height - 14.0) / 2.0) as i32, display_text.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let display_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(display_text_obj, display_text_draw_attr)));

        let arrow_x = self.x + self.width - 20.0;
        let arrow_y = self.y + (self.height - 12.0) / 2.0;

        let arrow_text = if self.is_expanded { "▲" } else { "▼" };
        let arrow_text_obj = Text::new(arrow_x as i32, (arrow_y + 3.0) as i32, arrow_text.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let arrow_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(arrow_text_obj, arrow_text_draw_attr)));
    }
}

impl Widget for Picker {
    fn render(&self, render: &mut dyn Render) {
        Picker::render(self, render);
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

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
