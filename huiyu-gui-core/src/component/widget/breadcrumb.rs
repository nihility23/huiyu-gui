use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

impl BreadcrumbItem {
    pub fn new(label: &str, href: Option<&str>) -> Self {
        Self {
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
        }
    }
}

pub struct Breadcrumb {
    pub x: f32,
    pub y: f32,
    items: Vec<BreadcrumbItem>,
    separator: String,
}

impl Breadcrumb {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x, y,
            items: Vec::new(),
            separator: "›".to_string(),
        }
    }

    pub fn add_item(&mut self, label: &str, href: Option<&str>) {
        self.items.push(BreadcrumbItem {
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
        });
    }

    pub fn add_items(&mut self, items: Vec<&str>) {
        for (i, label) in items.iter().enumerate() {
            self.add_item(label, None);
        }
    }

    pub fn set_separator(&mut self, separator: &str) {
        self.separator = separator.to_string();
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        let mut x_offset = self.x;
        for (i, item) in self.items.iter().enumerate() {
            let item_width = (item.label.len() as f32) * 8.0;
            if mx >= x_offset && mx <= x_offset + item_width && my >= self.y && my <= self.y + 20.0 {
                return Some(i);
            }
            x_offset += item_width + 10.0;

            if i < self.items.len() - 1 {
                let sep_width = 10.0;
                x_offset += sep_width;
            }
        }
        None
    }

    pub fn get_items(&self) -> &[BreadcrumbItem] {
        &self.items
    }

    pub fn get_item_count(&self) -> usize {
        self.items.len()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

impl Breadcrumb {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        let mut x_offset = self.x;

        for (i, item) in self.items.iter().enumerate() {
            let is_last = i == self.items.len() - 1;
            let text_color = if is_last {
                Color::rgb(220, 220, 220)
            } else {
                Color::rgb(100, 150, 250)
            };

            let text = Text::new(x_offset as i32, (self.y + 15.0) as i32, item.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            x_offset += render.get_text_width(&item.label, 14.0) + 5.0;

            if !is_last {
                let sep_text = Text::new(x_offset as i32, (self.y + 15.0) as i32, self.separator.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let sep_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 150))));
                render.draw_shape(Shape::Text(ShapeAttr(sep_text, sep_draw_attr)));
                x_offset += render.get_text_width(&self.separator, 14.0) + 5.0;
            }
        }
    }
}
