//! 按钮控件模块
//! 提供可交互的按钮UI组件，支持多种状态（正常、悬停、按下、禁用）和自定义样式

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, Clickable, ClickCallback, parse_color};

/// 按钮控件结构体
/// 一个可交互的按钮UI元素，支持点击事件处理和多种视觉状态
pub struct Button {
    /// 按钮的x坐标位置
    pub x: f32,
    /// 按钮的y坐标位置
    pub y: f32,
    /// 按钮的宽度
    pub width: f32,
    /// 按钮的高度
    pub height: f32,
    /// 按钮上显示的文本标签
    pub label: String,
    /// 文本字体大小
    pub font_size: f32,
    /// 鼠标是否悬停在按钮上
    pub is_hovered: bool,
    /// 按钮是否处于按下状态
    pub is_pressed: bool,
    /// 按钮是否处于点击锁定（选中）状态：点击后保持高亮，再次点击取消
    pub is_clicked: bool,
    /// 按钮是否被禁用（禁用时不可交互）
    pub is_disabled: bool,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 悬停状态的边框颜色（可选）
    pub hover_border_color: Option<String>,
    /// 悬停状态的文本颜色（可选）
    pub hover_text_color: Option<String>,
    /// 点击锁定态（:clicked）的背景颜色（可选）
    pub clicked_bg_color: Option<String>,
    /// 点击锁定态（:clicked）的边框颜色（可选）
    pub clicked_border_color: Option<String>,
    /// 点击锁定态（:clicked）的文本颜色（可选）
    pub clicked_text_color: Option<String>,
    /// 文本颜色（可选，支持颜色字符串解析）
    pub text_color: Option<String>,
    /// 背景颜色（可选，支持颜色字符串解析）
    pub bg_color: Option<String>,
    /// 点击事件回调函数（私有）
    click_callback: Option<ClickCallback>,
}

/// 按钮核心功能的实现
impl Button {
    /// 创建一个新的按钮实例
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            x, y, width, height,
            label: label.to_string(),
            font_size: 14.0,
            is_hovered: false,
            is_pressed: false,
            is_clicked: false,
            is_disabled: false,
            border_width: None,
            border_color: None,
            border_radius: 4.0,
            hover_bg_color: None,
            hover_border_color: None,
            hover_text_color: None,
            clicked_bg_color: None,
            clicked_border_color: None,
            clicked_text_color: None,
            text_color: None,
            bg_color: None,
            click_callback: None,
        }
    }
    
    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    /// 翻转点击锁定（选中）态：点击一次进入 `:clicked` 高亮，再次点击退出。
    /// 仅当 `.ui` 为按钮配置了 `:clicked` 样式时才会产生视觉变化。
    pub fn toggle_clicked(&mut self) {
        if !self.is_disabled {
            self.is_clicked = !self.is_clicked;
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }
}

impl Button {
    pub fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        tracing::debug!("Button::render called: x={}, y={}, w={}, h={}, label='{}'", 
                       self.x, self.y, self.width, self.height, self.label);
        
        let theme = crate::theme::get_theme();

        // 点击锁定态（:clicked）背景：仅当配置了 clicked_bg_color 时生效，
        // 位于 pressed 之后、hover 之前——选中态优先级高于悬停，但按下瞬时反馈仍最高。
        let clicked_bg = if self.is_clicked && !self.is_disabled {
            self.clicked_bg_color.as_ref().and_then(|c| parse_color(c))
        } else {
            None
        };

        let bg_color = if self.is_disabled {
            theme.button_bg_disabled
        } else if self.is_pressed {
            theme.button_bg_pressed
        } else if let Some(c) = clicked_bg {
            c
        } else if self.is_hovered {
            if let Some(ref color) = self.hover_bg_color {
                parse_color(color).unwrap_or(theme.button_bg_hover)
            } else {
                theme.button_bg_hover
            }
        } else if let Some(ref color) = self.bg_color {
            parse_color(color).unwrap_or(theme.button_bg_normal)
        } else {
            theme.button_bg_normal
        };

        let actual_border_width = self.border_width.unwrap_or(2.0);
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let button_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);

            // 合并 fill 和 stroke 到一次绘制，避免分开绘制产生间隙和角落"十"字
            let mut draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    parse_color(color).unwrap_or(theme.button_border_normal)
                } else if self.is_disabled {
                    theme.button_border_disabled
                } else if self.is_pressed {
                    theme.button_border_pressed
                } else if self.is_clicked && self.clicked_border_color.is_some() {
                    if let Some(ref color) = self.clicked_border_color {
                        parse_color(color).unwrap_or(theme.button_border_normal)
                    } else {
                        theme.button_border_normal
                    }
                } else if self.is_hovered {
                    if let Some(ref color) = self.hover_border_color {
                        parse_color(color).unwrap_or(theme.button_border_hover)
                    } else {
                        theme.button_border_hover
                    }
                } else {
                    theme.button_border_normal
                };
                draw_attr = draw_attr
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
            }

            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));
        } else {
            let button_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));

            if actual_border_width > 0.0 {
                let border_color = if let Some(ref color) = self.border_color {
                    parse_color(color).unwrap_or(theme.button_border_normal)
                } else if self.is_disabled {
                    theme.button_border_disabled
                } else if self.is_pressed {
                    theme.button_border_pressed
                } else if self.is_hovered {
                    theme.button_border_hover
                } else {
                    theme.button_border_normal
                };
                let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

                let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));

                let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));

                let left_rect = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));

                let right_rect = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));
            }
        }

        let text_color = if self.is_disabled {
            Color::rgb(120, 120, 130)
        } else if self.is_clicked && self.clicked_text_color.is_some() {
            if let Some(ref color) = self.clicked_text_color {
                parse_color(color).unwrap_or(self.text_color.as_ref().and_then(|c| parse_color(c)).unwrap_or(Color::rgb(255, 255, 255)))
            } else {
                self.text_color.as_ref().and_then(|c| parse_color(c)).unwrap_or(Color::rgb(255, 255, 255))
            }
        } else if self.is_hovered {
            if let Some(ref color) = self.hover_text_color {
                parse_color(color).unwrap_or(self.text_color.as_ref().and_then(|c| parse_color(c)).unwrap_or(Color::rgb(255, 255, 255)))
            } else {
                self.text_color.as_ref().and_then(|c| parse_color(c)).unwrap_or(Color::rgb(255, 255, 255))
            }
        } else if let Some(ref color) = self.text_color {
            parse_color(color).unwrap_or(Color::rgb(255, 255, 255))
        } else {
            Color::rgb(255, 255, 255)
        };
        let text_x = self.x + (self.width - render.get_text_width(&self.label, self.font_size)) / 2.0;
        let text_y = self.y + (self.height - self.font_size) / 2.0;
        let text = Text::new(text_x as i32, text_y as i32, self.label.clone())
            .with_font(huiyu_gui_ui::style::font::Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
    }
}

impl Widget for Button {
    fn render(&self, render: &mut dyn Render) {
        Button::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "text" => self.label = value.to_string(),
            "color" => self.text_color = Some(value.to_string()),
            "font-size" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.font_size = v;
                }
            }
            "background-color" => self.bg_color = Some(value.to_string()),
            "border-color" => self.border_color = Some(value.to_string()),
            _ => {}
        }
    }
}

impl Clickable for Button {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            tracing::debug!("Button '{}' clicked, executing callback", self.label);
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}
