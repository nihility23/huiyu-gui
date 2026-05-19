use huiyu_gui_ui::style::color::Color;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

pub struct TabPage {
    pub title: String,
    pub is_visible: bool,
}

impl TabPage {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            is_visible: false,
        }
    }
}

pub struct TabControl {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pages: Vec<TabPage>,
    pub selected_index: usize,
    pub tab_height: f32,
    pub tab_padding: f32,
    pub is_focused: bool,
    pub animation_progress: f32,
    pub is_animating: bool,
    hovered_tab: Option<usize>,
    is_pressed: bool,
}

impl TabControl {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            pages: Vec::new(),
            selected_index: 0,
            tab_height: 40.0,
            tab_padding: 20.0,
            is_focused: false,
            animation_progress: 0.0,
            is_animating: false,
            hovered_tab: None,
            is_pressed: false,
        }
    }

    pub fn add_page(&mut self, title: &str) -> usize {
        let index = self.pages.len();
        self.pages.push(TabPage::new(title));
        index
    }

    pub fn select_page(&mut self, index: usize) {
        if index < self.pages.len() && index != self.selected_index {
            self.selected_index = index;
            self.start_animation();
        }
    }

    fn start_animation(&mut self) {
        self.is_animating = true;
        self.animation_progress = 0.0;
    }

    pub fn update_animation(&mut self, delta: f32) {
        if self.is_animating {
            self.animation_progress += delta;
            if self.animation_progress >= 1.0 {
                self.animation_progress = 1.0;
                self.is_animating = false;
            }
        }
    }

    pub fn get_page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn get_selected_title(&self) -> Option<&str> {
        self.pages.get(self.selected_index).map(|page| page.title.as_str())
    }
}

impl Clickable for TabControl {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let tab_width = (self.width / self.pages.len() as f32).max(100.0);
        let tab_x = self.x;
        let tab_y = self.y;

        if mx >= tab_x && mx <= tab_x + self.width && my >= tab_y && my <= tab_y + self.tab_height {
            let clicked_index = ((mx - tab_x) / tab_width) as usize;
            if clicked_index < self.pages.len() {
                self.select_page(clicked_index);
                self.is_pressed = true;
                return true;
            }
        }
        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

impl Hoverable for TabControl {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let tab_width = (self.width / self.pages.len() as f32).max(100.0);
        let tab_x = self.x;
        let tab_y = self.y;

        if mx >= tab_x && mx <= tab_x + self.width && my >= tab_y && my <= tab_y + self.tab_height {
            let hovered_index = ((mx - tab_x) / tab_width) as usize;
            if hovered_index < self.pages.len() {
                self.hovered_tab = Some(hovered_index);
                return;
            }
        }
        self.hovered_tab = None;
    }

    fn is_hovered(&self) -> bool {
        self.hovered_tab.is_some()
    }
}

impl TabControl {
    pub fn render(&self, render: &mut dyn Render) {
        let header_rect = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: self.width as i32,
            height: self.tab_height as i32,
            radius: None,
        };
        let header_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(45, 45, 50)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(header_rect, header_draw_attr)));

        let mut x_offset = self.x;
        for (i, page) in self.pages.iter().enumerate() {
            let tab_width = self.tab_padding + page.title.len() as f32 * 8.0;
            let is_selected = i == self.selected_index;
            let is_hovered = self.hovered_tab == Some(i);

            let tab_rect = Rectangle {
                x: x_offset as i32,
                y: self.y as i32,
                width: tab_width as i32,
                height: self.tab_height as i32,
                radius: None,
            };
            let tab_color = if is_selected {
                Color::rgb(60, 60, 70)
            } else if is_hovered {
                Color::rgb(55, 55, 65)
            } else {
                Color::rgb(45, 45, 50)
            };

            let tab_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(tab_color),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(tab_rect, tab_draw_attr)));

            let border_width = 1.0;
            let border_color = Color::rgb(80, 80, 90);
            let border_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(border_color),
                }),
                clip_mask: None,
                transform: None,
            };

            let tab_top = Rectangle {
                x: x_offset as i32,
                y: self.y as i32,
                width: tab_width as i32,
                height: border_width as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(tab_top, border_draw_attr.clone())));

            let tab_bottom = Rectangle {
                x: x_offset as i32,
                y: (self.y + self.tab_height - border_width) as i32,
                width: tab_width as i32,
                height: border_width as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(tab_bottom, border_draw_attr.clone())));

            let tab_left = Rectangle {
                x: x_offset as i32,
                y: self.y as i32,
                width: border_width as i32,
                height: self.tab_height as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(tab_left, border_draw_attr.clone())));

            let tab_right = Rectangle {
                x: (x_offset + tab_width - border_width) as i32,
                y: self.y as i32,
                width: border_width as i32,
                height: self.tab_height as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(tab_right, border_draw_attr)));

            let text_color = if is_selected {
                Color::rgb(100, 150, 250)
            } else {
                Color::rgb(200, 200, 200)
            };
            let text = Text::new((x_offset + 10.0) as i32, (self.y + self.tab_height - 12.0) as i32, page.title.clone());
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

            if is_selected {
                let underline_y = self.y + self.tab_height - 2.0;
                let underline_width = tab_width * 0.8;
                let underline_rect = Rectangle {
                    x: (x_offset + (tab_width - underline_width) / 2.0) as i32,
                    y: underline_y as i32,
                    width: underline_width as i32,
                    height: 2,
                    radius: None,
                };
                let underline_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(Color::rgb(100, 150, 250)),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(underline_rect, underline_draw_attr)));
            }

            x_offset += tab_width;
        }

        let content_rect = Rectangle {
            x: self.x as i32,
            y: (self.y + self.tab_height) as i32,
            width: self.width as i32,
            height: (self.height - self.tab_height) as i32,
            radius: None,
        };
        let content_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(50, 50, 55)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(content_rect, content_draw_attr)));

        let border_width = 1.0;
        let border_color = Color::rgb(80, 80, 90);
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let content_top = Rectangle {
            x: self.x as i32,
            y: (self.y + self.tab_height) as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(content_top, border_draw_attr.clone())));

        let content_bottom = Rectangle {
            x: self.x as i32,
            y: (self.y + self.height - border_width) as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(content_bottom, border_draw_attr.clone())));

        let content_left = Rectangle {
            x: self.x as i32,
            y: (self.y + self.tab_height) as i32,
            width: border_width as i32,
            height: (self.height - self.tab_height) as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(content_left, border_draw_attr.clone())));

        let content_right = Rectangle {
            x: (self.x + self.width - border_width) as i32,
            y: (self.y + self.tab_height) as i32,
            width: border_width as i32,
            height: (self.height - self.tab_height) as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(content_right, border_draw_attr)));

        if self.selected_index < self.pages.len() {
            let current_page = &self.pages[self.selected_index];
            let content_text = format!("Content of Tab: {}", current_page.title);
            let text = Text::new((self.x + 20.0) as i32, (self.y + self.tab_height + 30.0) as i32, content_text);
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 180))));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
    }
}
