use crate::component::widget::common::Alignment;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::shape::ShapeAttr;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

#[derive(Clone)]
pub struct TableColumn {
    pub title: String,
    pub width: f32,
    pub align: Alignment,
}

impl TableColumn {
    pub fn new(title: &str, width: f32) -> Self {
        Self {
            title: title.to_string(),
            width,
            align: Alignment::Start,
        }
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }
}

#[derive(Clone)]
pub struct TableCell {
    pub content: String,
}

impl TableCell {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
        }
    }
}

pub struct Table {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    columns: Vec<TableColumn>,
    data: Vec<Vec<TableCell>>,
    pub selected_row: Option<usize>,
    pub selected_col: Option<usize>,
    pub scroll_offset: f32,
    pub row_height: f32,
    pub header_height: f32,
    pub is_focused: bool,
    sort_column: Option<usize>,
    sort_ascending: bool,
}

impl Table {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            columns: Vec::new(),
            data: Vec::new(),
            selected_row: None,
            selected_col: None,
            scroll_offset: 0.0,
            row_height: 30.0,
            header_height: 40.0,
            is_focused: false,
            sort_column: None,
            sort_ascending: true,
        }
    }

    pub fn add_column(&mut self, title: &str, width: f32) {
        self.columns.push(TableColumn {
            title: title.to_string(),
            width,
            align: Alignment::Start,
        });
    }

    pub fn add_column_with_align(&mut self, title: &str, width: f32, align: Alignment) {
        self.columns.push(TableColumn {
            title: title.to_string(),
            width,
            align,
        });
    }

    pub fn add_row(&mut self, cells: Vec<&str>) {
        let row = cells.into_iter()
            .map(|s| TableCell::new(s))
            .collect();
        self.data.push(row);
    }

    pub fn add_row_with_cells(&mut self, cells: Vec<TableCell>) {
        self.data.push(cells);
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<(usize, usize)> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        if my >= self.y && my <= self.y + self.header_height {
            let mut x_offset = self.x;
            for (i, col) in self.columns.iter().enumerate() {
                if mx >= x_offset && mx <= x_offset + col.width {
                    self.sort_by_column(i);
                    return Some((0, i));
                }
                x_offset += col.width;
            }
        }

        let relative_y = my - self.y - self.header_height + self.scroll_offset;
        let row_index = (relative_y / self.row_height) as usize;

        if row_index < self.data.len() {
            let mut x_offset = self.x;
            for (i, col) in self.columns.iter().enumerate() {
                if mx >= x_offset && mx <= x_offset + col.width {
                    self.selected_row = Some(row_index);
                    self.selected_col = Some(i);
                    return Some((row_index, i));
                }
                x_offset += col.width;
            }
        }

        None
    }

    fn sort_by_column(&mut self, col_index: usize) {
        if col_index >= self.columns.len() {
            return;
        }

        if let Some(sort_col) = self.sort_column {
            if sort_col == col_index {
                self.sort_ascending = !self.sort_ascending;
            } else {
                self.sort_column = Some(col_index);
                self.sort_ascending = true;
            }
        } else {
            self.sort_column = Some(col_index);
            self.sort_ascending = true;
        }

        self.data.sort_by(|a, b| {
            if let Some(col_idx) = self.sort_column {
                if col_idx < a.len() && col_idx < b.len() {
                    if self.sort_ascending {
                        a[col_idx].content.cmp(&b[col_idx].content)
                    } else {
                        b[col_idx].content.cmp(&a[col_idx].content)
                    }
                } else {
                    std::cmp::Ordering::Equal
                }
            } else {
                std::cmp::Ordering::Equal
            }
        });
    }

    pub fn get_columns(&self) -> &[TableColumn] {
        &self.columns
    }

    pub fn get_data(&self) -> &[Vec<TableCell>] {
        &self.data
    }

    pub fn get_row_count(&self) -> usize {
        self.data.len()
    }

    pub fn get_col_count(&self) -> usize {
        self.columns.len()
    }

    pub fn clear_data(&mut self) {
        self.data.clear();
        self.selected_row = None;
        self.selected_col = None;
    }
}

impl Table {
    pub fn render(&self, render: &mut dyn Render) {
        let border_width = 1.0;
        let border_color = Color::rgb(80, 80, 90);
        let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
        let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
        let left_rect = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));
        let right_rect = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color))))));

        self.render_header(render);

        let start_row = (self.scroll_offset / self.row_height) as usize;
        let visible_rows = ((self.height - self.header_height) / self.row_height) as usize + 2;

        for i in start_row..(start_row + visible_rows).min(self.data.len()) {
            let row_y = self.y + self.header_height + (i as f32) * self.row_height - self.scroll_offset;
            if row_y + self.row_height > self.y + self.height {
                break;
            }
            self.render_row(render, i, row_y);
        }
    }

    fn render_header(&self, render: &mut dyn Render) {
        let header_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.header_height as i32);
        let header_color = Color::rgb(70, 70, 80);
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_color))))));

        let mut x_offset = self.x;
        for (i, col) in self.columns.iter().enumerate() {
            if Some(i) == self.sort_column {
                let sort_color = Color::rgba(100, 150, 250, 80);
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x_offset as i32, self.y as i32, col.width as i32, self.header_height as i32), DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(sort_color))))));
            }

            let line_color = Color::rgb(100, 100, 110);
            let line_rect = Rectangle::new((x_offset + col.width - 1.0) as i32, self.y as i32, 1, self.header_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(line_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color))))));

            let title_with_sort = if Some(i) == self.sort_column {
                format!("{} {}", col.title, if self.sort_ascending { "↑" } else { "↓" })
            } else {
                col.title.clone()
            };
            let text_color = Color::rgb(220, 220, 220);
            let text = Text::new(
                (x_offset + 10.0) as i32,
                (self.y + self.header_height / 2.0 + 5.0) as i32,
                title_with_sort,
            ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            render.draw_shape(Shape::Text(ShapeAttr(text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

            x_offset += col.width;
        }
    }

    fn render_row(&self, render: &mut dyn Render, row_idx: usize, y: f32) {
        let row_color = if Some(row_idx) == self.selected_row {
            Color::rgba(100, 150, 250, 80)
        } else if row_idx % 2 == 0 {
            Color::rgb(50, 50, 55)
        } else {
            Color::rgb(45, 45, 50)
        };

        let row_rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, self.row_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(row_rect, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(row_color))))));

        let mut x_offset = self.x;
        for (col_idx, col) in self.columns.iter().enumerate() {
            if col_idx < self.data[row_idx].len() {
                let cell = &self.data[row_idx][col_idx];

                let text_x = match col.align {
                    Alignment::Start => x_offset + 10.0,
                    Alignment::Center => x_offset + col.width / 2.0 - render.get_text_width(&cell.content, 14.0) / 2.0,
                    Alignment::End => x_offset + col.width - 10.0 - render.get_text_width(&cell.content, 14.0),
                    Alignment::Stretch => x_offset + 10.0,
                };

                let text_color = Color::rgb(220, 220, 220);
                let text = Text::new(
                    text_x as i32,
                    (y + self.row_height / 2.0 + 5.0) as i32,
                    cell.content.clone(),
                ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(text, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
            }
            x_offset += col.width;
        }
    }
}
