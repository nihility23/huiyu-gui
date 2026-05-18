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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return false;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / self.item_height) as usize;

        if item_index < self.flat_items.len() {
            let (gi, ii) = self.flat_items[item_index];
            if gi < self.groups.len() && ii < self.groups[gi].items.len() && self.groups[gi].items[ii].enabled {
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

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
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
}
