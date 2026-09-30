//! 文本标签控件模块
//! 提供静态文本显示组件，支持多种字体样式、对齐方式和预设样式变体

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, parse_color};

/// 水平对齐方式枚举
/// 定义文本的水平对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HAlign {
    /// 左对齐
    Left,
    /// 居中对齐
    Center,
    /// 右对齐
    Right,
}

/// 垂直对齐方式枚举
/// 定义文本的垂直对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    /// 顶部对齐
    Top,
    /// 垂直居中
    Center,
    /// 底部对齐
    Bottom,
}

/// 字体粗细枚举
/// 定义支持的字体权重
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    /// 正常粗细
    Normal,
    /// 粗体
    Bold,
    /// 细体
    Light,
}

/// 文本标签结构体
/// 用于显示静态文本的UI组件，支持背景、边框和多行显示
pub struct Label {
    /// 显示的文本内容
    pub text: String,
    /// 文本颜色
    pub color: Color,
    /// 背景颜色（可选）
    pub background_color: Option<Color>,
    /// 字体大小
    pub font_size: f32,
    /// 字体粗细
    pub font_weight: FontWeight,
    /// 水平对齐方式
    pub h_align: HAlign,
    /// 垂直对齐方式
    pub v_align: VAlign,
    /// 是否支持多行文本
    pub multiline: bool,
    /// 是否根据文本自动调整尺寸
    pub auto_size: bool,
    /// 控件是否可见
    pub visible: bool,
    /// 控件不透明度（0-255）
    pub opacity: u8,
    /// 标签的x坐标位置
    pub x: f32,
    /// 标签的y坐标位置
    pub y: f32,
    /// 标签的宽度
    pub width: f32,
    /// 标签的高度
    pub height: f32,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 鼠标是否悬停在标签上
    pub is_hovered: bool,
    /// 悬停状态的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 悬停状态的文本颜色（可选）
    pub hover_color: Option<String>,
}

impl Label {
    pub fn new(x: f32, y: f32, text: &str) -> Self {
        let width = (text.len() as f32) * 8.0;
        let height = 20.0;

        Self {
            x, y,
            width,
            height,
            text: text.to_string(),
            color: crate::theme::get_theme().label_text_color,
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            h_align: HAlign::Left,
            v_align: VAlign::Center,
            multiline: false,
            auto_size: true,
            visible: true,
            opacity: 255,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            is_hovered: false,
            hover_bg_color: None,
            hover_color: None,
        }
    }

    pub fn with_size(x: f32, y: f32, width: f32, height: f32, text: &str) -> Self {
        Self {
            x, y, width, height,
            text: text.to_string(),
            color: crate::theme::get_theme().label_text_color,
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            h_align: HAlign::Left,
            v_align: VAlign::Center,
            multiline: false,
            auto_size: false,
            visible: true,
            opacity: 255,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            is_hovered: false,
            hover_bg_color: None,
            hover_color: None,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        if self.auto_size {
            self.width = (self.text.len() as f32) * 8.0;
        }
    }

    pub fn get_text(&self) -> &str {
        &self.text
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_background(&mut self, color: Color) {
        self.background_color = Some(color);
    }

    pub fn clear_background(&mut self) {
        self.background_color = None;
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
        if self.auto_size {
            self.height = size + 6.0;
        }
    }

    pub fn set_font_weight(&mut self, weight: FontWeight) {
        self.font_weight = weight;
    }

    pub fn set_h_align(&mut self, align: HAlign) {
        self.h_align = align;
    }

    pub fn set_v_align(&mut self, align: VAlign) {
        self.v_align = align;
    }

    pub fn set_multiline(&mut self, multiline: bool) {
        self.multiline = multiline;
        if multiline && self.auto_size {
            let lines: Vec<&str> = self.text.split('\n').collect();
            self.height = (lines.len() as f32) * (self.font_size + 4.0);
        }
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl Label {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        if !self.visible {
            tracing::debug!("Label not visible, skipping");
            return;
        }
        
        tracing::debug!("Label::render called: x={}, y={}, w={}, h={}, text='{}'", 
                       self.x, self.y, self.width, self.height, self.text);

        let _theme = crate::theme::get_theme();

        let has_background = self.background_color.is_some();
        let actual_border_width = self.border_width.unwrap_or(0.0);
        let has_border = actual_border_width > 0.0;
        let has_hover_bg = self.is_hovered && self.hover_bg_color.is_some();
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if has_background || has_border || has_hover_bg {
            let bg_color = if self.is_hovered {
                if let Some(ref hover_bg) = self.hover_bg_color {
                    parse_color(hover_bg).unwrap_or(Color::rgba(60, 60, 65, self.opacity))
                } else if let Some(bg_color) = self.background_color {
                    Color::rgba(
                        (bg_color.red as f32 * 1.1).min(255.0) as u8,
                        (bg_color.green as f32 * 1.1).min(255.0) as u8,
                        (bg_color.blue as f32 * 1.1).min(255.0) as u8,
                        self.opacity,
                    )
                } else {
                    Color::rgba(60, 60, 65, self.opacity)
                }
            } else if let Some(bg_color) = self.background_color {
                Color::rgba(bg_color.red, bg_color.green, bg_color.blue, self.opacity)
            } else {
                Color::rgba(50, 50, 55, self.opacity)
            };
            let bg_rect = if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius)
            } else {
                Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32)
            };
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));



            if has_border {
                let border_color = if let Some(ref color) = self.border_color {
                    parse_color(color).unwrap_or(Color::rgba(80, 80, 90, 255))
                } else {
                    Color::rgba(80, 80, 90, 255)
                };
                
                if radius > 0.0 {
                    let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                    let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                    let border_attr = DrawAttr::new()
                        .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_attr)));
                } else {
                    let border_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

                    let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_attr.clone())));

                    let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_attr.clone())));

                    let left_rect = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_attr.clone())));

                    let right_rect = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_attr)));
                }
            }
        }

        if self.text.is_empty() {
            return;
        }

        let color_with_opacity = if self.is_hovered {
            if let Some(ref hover_c) = self.hover_color {
                parse_color(hover_c).map(|c| Color::rgba(c.red, c.green, c.blue, self.opacity))
                    .unwrap_or_else(|| Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity))
            } else {
                Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity)
            }
        } else {
            Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity)
        };

        if self.multiline {
            self.render_multiline(render, color_with_opacity);
        } else {
            self.render_singleline(render, color_with_opacity);
        }
    }

    fn render_singleline(&self, render: &mut dyn huiyu_gui_graphics::render::Render, color: Color) {
        use huiyu_gui_ui::style::font::Font;
        let theme = crate::theme::get_theme();
        
        let text_width = render.get_text_width(&self.text, self.font_size);
        let text_height = self.font_size;
        
        let text_x = match self.h_align {
            HAlign::Left => self.x,
            HAlign::Center => self.x + (self.width - text_width) / 2.0,
            HAlign::Right => self.x + self.width - text_width,
        };
        
        let text_y = match self.v_align {
            VAlign::Top => self.y,
            VAlign::Center => self.y + (self.height - text_height) / 2.0,
            VAlign::Bottom => self.y + self.height - text_height,
        };

        if matches!(self.font_weight, FontWeight::Bold) {
            let shadow_color = Color::rgba(
                color.red / 2,
                color.green / 2,
                color.blue / 2,
                self.opacity / 2
            );
            let text = Text::new((text_x + 1.0) as i32, (text_y + 1.0) as i32, self.text.clone())
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(shadow_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }

        let text = Text::new(text_x as i32, text_y as i32, self.text.clone())
            .with_font(Font::new(theme.font_family.clone(), self.font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
    }

    fn render_multiline(&self, render: &mut dyn huiyu_gui_graphics::render::Render, color: Color) {
        use huiyu_gui_ui::style::font::Font;
        let theme = crate::theme::get_theme();
        
        let lines: Vec<&str> = self.text.split('\n').collect();
        let line_height = self.font_size + 4.0;
        let total_text_height = lines.len() as f32 * line_height;
        
        let start_y = match self.v_align {
            VAlign::Top => self.y,
            VAlign::Center => self.y + (self.height - total_text_height) / 2.0,
            VAlign::Bottom => self.y + self.height - total_text_height,
        };

        for (i, line) in lines.iter().enumerate() {
            let line_y = start_y + (i as f32) * line_height;
            let line_width = render.get_text_width(line, self.font_size);

            let text_x = match self.h_align {
                HAlign::Left => self.x,
                HAlign::Center => self.x + (self.width - line_width) / 2.0,
                HAlign::Right => self.x + self.width - line_width,
            };

            if matches!(self.font_weight, FontWeight::Bold) {
                let shadow_color = Color::rgba(
                    color.red / 2,
                    color.green / 2,
                    color.blue / 2,
                    self.opacity / 2
                );
                let text = Text::new((text_x + 1.0) as i32, (line_y + 1.0) as i32, line.to_string())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(shadow_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }

            let text = Text::new(text_x as i32, line_y as i32, line.to_string())
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }
    }
}

impl Label {
    pub fn title(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(24.0);
        label.set_font_weight(FontWeight::Bold);
        label.set_color(Color::rgba(255, 255, 255, 255));
        label
    }

    pub fn subtitle(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(16.0);
        label.set_color(Color::rgba(200, 200, 200, 255));
        label
    }

    pub fn body(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(14.0);
        label.set_color(Color::rgba(220, 220, 220, 255));
        label
    }

    pub fn hint(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(12.0);
        label.set_color(Color::rgba(150, 150, 160, 255));
        label
    }

    pub fn error(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 100, 100, 255));
        label
    }

    pub fn success(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 250, 100, 255));
        label
    }

    pub fn warning(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 200, 100, 255));
        label
    }

    pub fn highlight(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 150, 250, 255));
        label
    }
}

impl Widget for Label {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        Label::render(self, render);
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
        match attr_name {
            "text" => self.text = value.to_string(),
            "color" => {
                if let Some(c) = parse_color(value) {
                    self.color = c;
                }
            }
            "font-size" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.font_size = v;
                }
            }
            "background-color" => self.background_color = parse_color(value),
            "border-color" => self.border_color = Some(value.to_string()),
            _ => {}
        }
    }
}
