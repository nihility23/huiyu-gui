pub struct ToolBarButton {
    pub label: String,
    pub icon: Option<char>,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_enabled: bool,
    pub id: usize,
    /// @click 回调 handler 名（点击该按钮时冒泡派发）
    pub click_handler: Option<String>,
}

impl ToolBarButton {
    pub fn new(label: &str, id: usize) -> Self {
        Self {
            label: label.to_string(),
            icon: None,
            is_hovered: false,
            is_pressed: false,
            is_enabled: true,
            id,
            click_handler: None,
        }
    }

    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_click_handler(mut self, handler: &str) -> Self {
        self.click_handler = Some(handler.to_string());
        self
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_enabled = enabled;
    }
}

use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::shape::ShapeAttr;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::{Clickable, Widget};

pub struct ToolBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub buttons: Vec<ToolBarButton>,
    pub is_focused: bool,
    button_width: f32,
    spacing: f32,
}

impl ToolBar {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            buttons: Vec::new(),
            is_focused: false,
            button_width: 40.0,
            spacing: 5.0,
        }
    }

    pub fn add_button(&mut self, label: &str, id: usize) {
        self.buttons.push(ToolBarButton::new(label, id));
    }

    pub fn add_button_with_icon(&mut self, label: &str, icon: char, id: usize) {
        let btn = ToolBarButton::new(label, id).with_icon(icon);
        self.buttons.push(btn);
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        let mut x_offset = self.x + self.spacing;
        for (i, btn) in self.buttons.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + self.button_width {
                if !btn.is_enabled {
                    return None;
                }
                // 按下反馈：置该按钮 pressed、清除其余
                for (j, b) in self.buttons.iter_mut().enumerate() {
                    b.is_pressed = j == i;
                }
                return Some(i);
            }
            x_offset += self.button_width + self.spacing;
        }

        None
    }

    /// 取第 index 个按钮的 @click handler 名
    pub fn button_handler(&self, index: usize) -> Option<String> {
        self.buttons.get(index).and_then(|b| b.click_handler.clone())
    }

    /// 清除所有按钮的按下态（鼠标释放时调用）
    pub fn clear_pressed(&mut self) {
        for b in self.buttons.iter_mut() {
            b.is_pressed = false;
        }
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        for (i, btn) in self.buttons.iter_mut().enumerate() {
            let mut x_offset = self.x + self.spacing;
            for _ in 0..i {
                x_offset += self.button_width + self.spacing;
            }

            btn.is_hovered = mx >= x_offset && mx <= x_offset + self.button_width
                && my >= self.y && my <= self.y + self.height;
        }
    }

    /// 清除所有按钮悬停/按下态（鼠标移出工具栏时调用）
    pub fn clear_states(&mut self) {
        for btn in self.buttons.iter_mut() {
            btn.is_hovered = false;
            btn.is_pressed = false;
        }
    }
}

impl ToolBar {
    pub fn render(&self, render: &mut dyn Render) {
        let draw_rect = |render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, color: Color| {
            let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        };

        draw_rect(render, self.x, self.y, self.width, self.height, Color::rgb(50, 50, 55));

        let border_width = 1.0;
        draw_rect(render, self.x, self.y, self.width, border_width, Color::rgb(80, 80, 90));
        draw_rect(render, self.x, self.y + self.height - border_width, self.width, border_width, Color::rgb(80, 80, 90));

        let mut x_offset = self.x + self.spacing;
        for btn in &self.buttons {
            let bg_color = if !btn.is_enabled {
                Color::rgb(55, 55, 60)
            } else if btn.is_pressed {
                Color::rgba(80, 120, 220, 150)
            } else if btn.is_hovered {
                Color::rgba(100, 150, 250, 80)
            } else {
                Color::rgb(60, 60, 65)
            };
            draw_rect(render, x_offset, self.y + 4.0, self.button_width, self.height - 8.0, bg_color);

            if (btn.is_hovered || btn.is_pressed) && btn.is_enabled {
                let border_color = Color::rgb(100, 150, 250);
                draw_rect(render, x_offset, self.y + 4.0, self.button_width, border_width, border_color);
                draw_rect(render, x_offset, self.y + self.height - 4.0 - border_width, self.button_width, border_width, border_color);
                draw_rect(render, x_offset, self.y + 4.0, border_width, self.height - 8.0, border_color);
                draw_rect(render, x_offset + self.button_width - border_width, self.y + 4.0, border_width, self.height - 8.0, border_color);
            }

            let text_color = if btn.is_enabled {
                Color::rgb(220, 220, 220)
            } else {
                Color::rgb(100, 100, 110)
            };

            if let Some(icon) = btn.icon {
                let text = Text::new((x_offset + 12.0) as i32, (self.y + (self.height - 14.0) / 2.0) as i32, icon.to_string())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
            } else {
                let text = Text::new((x_offset + 5.0) as i32, (self.y + (self.height - 12.0) / 2.0) as i32, btn.label.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
                let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
            }

            x_offset += self.button_width + self.spacing;
        }
    }
}

impl Clickable for ToolBar {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for ToolBar {
    fn render(&self, render: &mut dyn Render) {
        ToolBar::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}
