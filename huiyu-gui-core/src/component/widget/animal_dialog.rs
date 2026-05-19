use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

pub struct AnimalOption {
    pub name: String,
    pub icon: char,
    pub description: String,
}

impl AnimalOption {
    pub fn new(name: &str, icon: char, description: &str) -> Self {
        Self {
            name: name.to_string(),
            icon,
            description: description.to_string(),
        }
    }
}

pub struct AnimalDialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_modal: bool,
    pub title: String,
    pub animals: Vec<AnimalOption>,
    pub selected_animal: Option<usize>,
    pub result: Option<AnimalDialogResult>,
    pub is_focused: bool,
}

pub enum AnimalDialogResult {
    Ok(usize),
    Cancel,
}

impl AnimalDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            title: "Select Animal".to_string(),
            animals: Vec::new(),
            selected_animal: None,
            result: None,
            is_focused: false,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn add_animal(&mut self, name: &str, icon: char, description: &str) {
        self.animals.push(AnimalOption::new(name, icon, description));
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.selected_animal = None;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn select_animal(&mut self, index: usize) {
        if index < self.animals.len() {
            self.selected_animal = Some(index);
        }
    }

    pub fn confirm(&mut self) {
        if let Some(selected) = self.selected_animal {
            self.result = Some(AnimalDialogResult::Ok(selected));
            self.hide();
        }
    }

    pub fn cancel(&mut self) {
        self.result = Some(AnimalDialogResult::Cancel);
        self.hide();
    }
}

impl AnimalDialog {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_visible {
            return;
        }

        if self.is_modal {
            let mask_rect = Rectangle::new(0, 0, 800, 600);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));
        }

        let dialog_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, draw_attr)));

        let border_width = 2.0;
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));

        let title_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 30);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, draw_attr)));

        let title_text = Text::new((self.x + 10.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

        let item_height = 40.0;
        for (i, animal) in self.animals.iter().enumerate() {
            let item_y = self.y + 40.0 + (i as f32) * item_height;
            let is_selected = self.selected_animal == Some(i);

            if is_selected {
                let item_rect = Rectangle::new((self.x + 10.0) as i32, item_y as i32, (self.width - 20.0) as i32, (item_height - 5.0) as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(100, 150, 250, 80))));
                render.draw_shape(Shape::Rectangle(ShapeAttr(item_rect, draw_attr)));
            }

            let icon_text = Text::new((self.x + 20.0) as i32, (item_y + 25.0) as i32, animal.icon.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), 20.0));
            let icon_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

            let name_text = Text::new((self.x + 50.0) as i32, (item_y + 18.0) as i32, animal.name.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let name_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(name_text, name_draw_attr)));

            let desc_text = Text::new((self.x + 50.0) as i32, (item_y + 32.0) as i32, animal.description.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let desc_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(150, 150, 150)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(desc_text, desc_draw_attr)));
        }

        let btn_width = 80.0;
        let btn_height = 30.0;
        let btn_y = self.y + self.height - 50.0;

        let cancel_x = self.x + self.width - 180.0;
        let cancel_rect = Rectangle::new(cancel_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, draw_attr)));

        let cancel_text = Text::new((cancel_x + 15.0) as i32, (btn_y + 20.0) as i32, "Cancel".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let cancel_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(cancel_text, cancel_draw_attr)));

        let ok_x = self.x + self.width - 90.0;
        let ok_rect = Rectangle::new(ok_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(100, 150, 250))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(ok_rect, draw_attr)));

        let ok_text = Text::new((ok_x + 28.0) as i32, (btn_y + 20.0) as i32, "OK".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let ok_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(255, 255, 255)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(ok_text, ok_draw_attr)));
    }
}
