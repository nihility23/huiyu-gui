use crate::component::widget::common::Alignment;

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
