use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::Component;

use crate::component::widget::widget_trait::{Widget, Clickable};
use crate::operation::hoverable::Hoverable;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionMode {
    None,
    Single,
    Multiple,
}

pub struct List {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pub item_count: usize,
    pub item_height: f32,
    item_layout_template: Option<Component>,

    pub selection_mode: SelectionMode,
    selected_index: Option<usize>,

    pub scroll_offset: f32,
    pub is_focused: bool,
    hovered_index: Option<usize>,
    is_pressed: bool,

    pub background_color: Option<Color>,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    pub hover_bg_color: Option<String>,
}

impl List {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            item_count: 0,
            item_height: 50.0,
            item_layout_template: None,
            selection_mode: SelectionMode::Single,
            selected_index: None,
            scroll_offset: 0.0,
            is_focused: false,
            hovered_index: None,
            is_pressed: false,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
        }
    }

    pub fn set_item_layout_template(&mut self, template: Component) {
        self.item_layout_template = Some(template);
    }

    pub fn set_item_count(&mut self, count: usize) {
        self.item_count = count;
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    fn resolve_index_var(text: &str, index: usize) -> String {
        text.replace("$index", &index.to_string())
    }

    fn render_template_item(&self, render: &mut dyn Render, template: &Component, item_y: f32, index: usize) {
        let tag = template.tag.as_str();
        match tag {
            "HLayout" | "VLayout" | "BoxLayout" => {
                self.render_layout_item(render, template, item_y, index);
            }
            "Label" | "Text" => {
                self.render_label_item(render, template, item_y, index);
            }
            "Button" => {
                self.render_button_item(render, template, item_y, index);
            }
            _ => {}
        }

        for child in &template.children {
            self.render_template_item(render, child, item_y, index);
        }
    }

    fn render_layout_item(&self, render: &mut dyn Render, component: &Component, item_y: f32, _index: usize) {
        let layout_width = self.width;
        let layout_height = component.attributes.get("height")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(self.item_height);

        let bg_color = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .map(|c| crate::component::widget::widget_trait::parse_color(&c))
            .flatten();

        if let Some(color) = bg_color {
            let radius = self.border_radius.min(self.width.min(layout_height) / 2.0);
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, item_y as i32, layout_width as i32, layout_height as i32, rounded_radius);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                let rect = Rectangle::new(self.x as i32, item_y as i32, layout_width as i32, layout_height as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            }
        }
    }

    fn render_label_item(&self, render: &mut dyn Render, component: &Component, item_y: f32, index: usize) {
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = Self::resolve_index_var(&raw_text, index);

        let font_size = component.attributes.get("font-size")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .map(|c| crate::component::widget::widget_trait::parse_color(&c))
            .flatten()
            .unwrap_or(Color::rgb(220, 220, 220));

        let width = component.attributes.get("width")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(100.0);

        let height = component.attributes.get("height")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(self.item_height);

        let h_align = component.attributes.get("h-align")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::String(s) => Some(s.clone()),
                _ => None,
            });

        let text_x = match h_align.as_deref() {
            Some("center") => self.x + (width - text.len() as f32 * font_size * 0.6) / 2.0,
            Some("right") => self.x + width - text.len() as f32 * font_size * 0.6,
            _ => self.x + 10.0,
        };

        let text_y = item_y + height / 2.0 + font_size * 0.35;

        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_item(&self, render: &mut dyn Render, component: &Component, item_y: f32, index: usize) {
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = Self::resolve_index_var(&raw_text, index);

        let font_size = component.attributes.get("font-size")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(14.0);

        let width = component.attributes.get("width")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(80.0);

        let height = component.attributes.get("height")
            .and_then(|v| match v {
                huiyu_gui_ui::tree::tokenizer::AttrValue::Number(n, _) => Some(*n),
                _ => None,
            })
            .unwrap_or(self.item_height);

        let bg_color = Color::rgb(60, 60, 70);
        let rect = Rectangle::new(self.x as i32, item_y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let text_x = self.x + (width - text.len() as f32 * font_size * 0.6) / 2.0;
        let text_y = item_y + height / 2.0 + font_size * 0.35;
        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn draw_item_background(&self, render: &mut dyn Render, y: f32, is_hovered: bool, is_selected: bool) {
        let bg_color = if is_selected {
            Color::rgba(100, 150, 250, 100)
        } else if is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::component::widget::widget_trait::parse_color(hover_bg)
                    .unwrap_or(Color::rgb(70, 70, 80))
            } else {
                Color::rgb(70, 70, 80)
            }
        } else if let Some(ref bg) = self.background_color {
            *bg
        } else {
            Color::rgb(50, 50, 55)
        };

        let radius = self.border_radius.min(self.width.min(self.item_height) / 2.0);
        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let rect = Rectangle::new_with_radius(self.x as i32, y as i32, self.width as i32, self.item_height as i32, rounded_radius);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, self.item_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    fn draw_border(&self, render: &mut dyn Render) {
        use crate::component::widget::widget_trait::parse_color;

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(Color::rgb(80, 80, 90))
        } else if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
            let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
            let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
            let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
        }
    }

    fn draw_scrollbar(&self, render: &mut dyn Render) {
        let total_height = self.item_count as f32 * self.item_height;
        if total_height > self.height && total_height > 0.0 {
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / total_height) * (self.height - scrollbar_height);
            let rect = Rectangle::new((self.x + self.width - 8.0) as i32, scrollbar_y as i32, 6, scrollbar_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(100, 100, 110, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }
}

impl Widget for List {
    fn render(&self, render: &mut dyn Render) {
        if self.item_count == 0 && self.item_layout_template.is_none() {
            return;
        }

        self.draw_border(render);

        if let Some(ref template) = self.item_layout_template {
            for i in 0..self.item_count {
                let item_y = self.y + (i as f32) * self.item_height - self.scroll_offset;

                if item_y + self.item_height < self.y || item_y > self.y + self.height {
                    continue;
                }

                let is_hovered = self.hovered_index == Some(i);
                let is_selected = self.selected_index == Some(i);
                self.draw_item_background(render, item_y, is_hovered, is_selected);

                self.render_template_item(render, template, item_y, i);
            }
        } else {
            for i in 0..self.item_count {
                let item_y = self.y + (i as f32) * self.item_height - self.scroll_offset;

                if item_y + self.item_height < self.y || item_y > self.y + self.height {
                    continue;
                }

                let is_hovered = self.hovered_index == Some(i);
                let is_selected = self.selected_index == Some(i);
                self.draw_item_background(render, item_y, is_hovered, is_selected);

                let text = Text::new(
                    (self.x + 10.0) as i32,
                    (item_y + self.item_height / 2.0 + 4.0) as i32,
                    i.to_string(),
                ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }
        }

        self.draw_scrollbar(render);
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
}

impl Clickable for List {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Hoverable for List {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_index = None;
            return;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / self.item_height) as usize;

        if item_index < self.item_count {
            self.hovered_index = Some(item_index);
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }
}
