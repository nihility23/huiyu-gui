use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ListStyle {
    Plain,
    Card,
    Compact,
    Large,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionMode {
    None,
    Single,
    Multiple,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ListOrientation {
    Vertical,
    Horizontal,
}

#[derive(Clone)]
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub enabled: bool,
    pub selected: bool,
}

impl ListItem {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            subtitle: String::new(),
            enabled: true,
            selected: false,
        }
    }

    pub fn with_subtitle(mut self, subtitle: &str) -> Self {
        self.subtitle = subtitle.to_string();
        self
    }
}

#[derive(Clone)]
pub struct ListGroup {
    pub title: String,
    pub items: Vec<ListItem>,
    pub collapsed: bool,
}

impl ListGroup {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            items: Vec::new(),
            collapsed: false,
        }
    }

    pub fn add_item(&mut self, item: ListItem) {
        self.items.push(item);
    }
}

pub struct List {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    groups: Vec<ListGroup>,
    flat_items: Vec<(usize, usize)>,

    pub style: ListStyle,
    pub selection_mode: SelectionMode,
    pub orientation: ListOrientation,

    selected_indices: Vec<(usize, usize)>,

    pub scroll_offset: f32,
    pub item_height: f32,

    pub is_focused: bool,
    hovered_index: Option<(usize, usize)>,
    is_pressed: bool,
}

impl List {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            groups: Vec::new(),
            flat_items: Vec::new(),
            style: ListStyle::Plain,
            selection_mode: SelectionMode::Single,
            orientation: ListOrientation::Vertical,
            selected_indices: Vec::new(),
            scroll_offset: 0.0,
            item_height: 40.0,
            is_focused: false,
            hovered_index: None,
            is_pressed: false,
        }
    }

    pub fn add_group(&mut self, group: ListGroup) {
        self.groups.push(group);
        self.rebuild_flat_list();
    }

    pub fn add_item(&mut self, group_index: usize, item: ListItem) {
        if group_index < self.groups.len() {
            self.groups[group_index].add_item(item);
            self.rebuild_flat_list();
        }
    }

    pub fn clear(&mut self) {
        self.groups.clear();
        self.flat_items.clear();
        self.selected_indices.clear();
        self.rebuild_flat_list();
    }

    fn rebuild_flat_list(&mut self) {
        self.flat_items.clear();
        for (gi, group) in self.groups.iter().enumerate() {
            if !group.collapsed {
                for ii in 0..group.items.len() {
                    self.flat_items.push((gi, ii));
                }
            }
        }
    }

    pub fn get_selected_ids(&self) -> Vec<String> {
        self.selected_indices
            .iter()
            .filter(|(gi, ii)| *gi < self.groups.len() && *ii < self.groups[*gi].items.len())
            .map(|(gi, ii)| self.groups[*gi].items[*ii].id.clone())
            .collect()
    }
}

impl Clickable for List {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return false;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / self.item_height) as usize;

        if item_index < self.flat_items.len() {
            let (gi, ii) = self.flat_items[item_index];
            if gi < self.groups.len() && ii < self.groups[gi].items.len() && self.groups[gi].items[ii].enabled {
                self.is_pressed = true;
                match self.selection_mode {
                    SelectionMode::None => {}
                    SelectionMode::Single => {
                        for (old_gi, old_ii) in std::mem::take(&mut self.selected_indices) {
                            if old_gi < self.groups.len() && old_ii < self.groups[old_gi].items.len() {
                                self.groups[old_gi].items[old_ii].selected = false;
                            }
                        }
                        self.groups[gi].items[ii].selected = true;
                        self.selected_indices.push((gi, ii));
                    }
                    SelectionMode::Multiple => {
                        if self.groups[gi].items[ii].selected {
                            self.groups[gi].items[ii].selected = false;
                            self.selected_indices.retain(|(old_gi, old_ii)| old_gi != &gi || old_ii != &ii);
                        } else {
                            self.groups[gi].items[ii].selected = true;
                            self.selected_indices.push((gi, ii));
                        }
                    }
                }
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

impl Hoverable for List {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_index = None;
            return;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / self.item_height) as usize;

        if item_index < self.flat_items.len() {
            self.hovered_index = Some(self.flat_items[item_index]);
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }
}

impl List {
    pub fn render(&self, render: &mut dyn Render) {
        let border_width = 1.0;
        let border_color = Color::rgb(80, 80, 90);

        let draw_rect = |render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, color: Color| {
            let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        };

        draw_rect(render, self.x, self.y, self.width, border_width, border_color);
        draw_rect(render, self.x, self.y + self.height - border_width, self.width, border_width, border_color);
        draw_rect(render, self.x, self.y, border_width, self.height, border_color);
        draw_rect(render, self.x + self.width - border_width, self.y, border_width, self.height, border_color);

        if self.groups.is_empty() {
            return;
        }

        let mut y_offset = self.y - self.scroll_offset;

        for (gi, group) in self.groups.iter().enumerate() {
            if y_offset + 30.0 >= self.y && y_offset <= self.y + self.height {
                draw_rect(render, self.x, y_offset, self.width, 30.0, Color::rgb(60, 60, 65));
                let text = Text::new((self.x + 10.0) as i32, (y_offset + 20.0) as i32, group.title.clone());
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
                draw_rect(render, self.x, y_offset + 30.0, self.width, border_width, border_color);
            }
            y_offset += 30.0;

            if !group.collapsed {
                for (ii, item) in group.items.iter().enumerate() {
                    if y_offset + self.item_height >= self.y && y_offset <= self.y + self.height {
                        let is_selected = self.selected_indices.contains(&(gi, ii));
                        let is_hovered = self.hovered_index == Some((gi, ii));

                        let bg_color = if is_selected {
                            Color::rgba(100, 150, 250, 100)
                        } else if is_hovered {
                            Color::rgb(70, 70, 80)
                        } else {
                            Color::rgb(50, 50, 55)
                        };

                        draw_rect(render, self.x, y_offset, self.width, self.item_height, bg_color);

                        let title_color = if item.enabled {
                            Color::rgb(220, 220, 220)
                        } else {
                            Color::rgb(120, 120, 130)
                        };
                        let text = Text::new((self.x + 10.0) as i32, (y_offset + self.item_height / 2.0 + 4.0) as i32, item.title.clone());
                        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color)));
                        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
                    }
                    y_offset += self.item_height;
                }
            }
        }

        if self.is_focused {
            let border_width = 2.0;
            let focus_border_color = Color::rgb(100, 150, 250);
            draw_rect(render, self.x, self.y, self.width, border_width, focus_border_color);
            draw_rect(render, self.x, self.y + self.height - border_width, self.width, border_width, focus_border_color);
            draw_rect(render, self.x, self.y, border_width, self.height, focus_border_color);
            draw_rect(render, self.x + self.width - border_width, self.y, border_width, self.height, focus_border_color);
        }

        let total_height = self.flat_items.len() as f32 * self.item_height;
        if total_height > self.height && total_height > 0.0 {
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / total_height) * (self.height - scrollbar_height);
            draw_rect(render, self.x + self.width - 8.0, scrollbar_y, 6.0, scrollbar_height, Color::rgba(100, 100, 110, 180));
        }
    }
}
