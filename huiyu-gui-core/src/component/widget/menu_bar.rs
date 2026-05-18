use crate::component::widget::common::Alignment;

#[derive(Clone)]
pub enum MenuItemType {
    Normal,
    Checkbox,
    Radio,
    Separator,
}

pub struct MenuItem {
    pub label: String,
    pub item_type: MenuItemType,
    pub enabled: bool,
    pub checked: bool,
    pub shortcut: Option<String>,
    pub submenu: Option<Vec<MenuItem>>,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            item_type: MenuItemType::Normal,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
        }
    }

    pub fn with_shortcut(mut self, shortcut: &str) -> Self {
        self.shortcut = Some(shortcut.to_string());
        self
    }

    pub fn with_submenu(mut self, submenu: Vec<MenuItem>) -> Self {
        self.submenu = Some(submenu);
        self
    }

    pub fn set_checkbox(mut self) -> Self {
        self.item_type = MenuItemType::Checkbox;
        self
    }

    pub fn set_radio(mut self) -> Self {
        self.item_type = MenuItemType::Radio;
        self
    }

    pub fn set_separator() -> Self {
        Self {
            label: "".to_string(),
            item_type: MenuItemType::Separator,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
        }
    }
}

pub struct MenuBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    menus: Vec<MenuItem>,
    open_menu_index: Option<usize>,
    hovered_menu_index: Option<usize>,
    hovered_item_index: Option<(usize, usize)>,
    pub is_focused: bool,
}

impl MenuBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            x, y,
            width,
            height: 30.0,
            menus: Vec::new(),
            open_menu_index: None,
            hovered_menu_index: None,
            hovered_item_index: None,
            is_focused: false,
        }
    }

    pub fn add_menu(&mut self, menu: MenuItem) {
        self.menus.push(menu);
    }

    pub fn open_menu_at_index(&mut self, index: usize) {
        self.open_menu_index = Some(index);
    }

    pub fn close_menu(&mut self) {
        self.open_menu_index = None;
        self.hovered_item_index = None;
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<(usize, Option<usize>)> {
        let mut x_offset = self.x;
        for (i, menu) in self.menus.iter().enumerate() {
            let menu_width = (menu.label.len() as f32) * 10.0 + 20.0;
            if mx >= x_offset && mx <= x_offset + menu_width && my >= self.y && my <= self.y + self.height {
                self.open_menu_index = Some(i);
                return Some((i, None));
            }
            x_offset += menu_width;
        }

        if let Some(menu_idx) = self.open_menu_index {
            if let Some(submenu) = &self.menus[menu_idx].submenu {
                let menu_width = (self.menus[menu_idx].label.len() as f32) * 10.0 + 20.0;
                let menu_x = self.x + (0..menu_idx).map(|i| {
                    (self.menus[i].label.len() as f32) * 10.0 + 20.0
                }).sum::<f32>();
                let menu_y = self.y + self.height;
                
                let mut item_y = menu_y;
                for (i, item) in submenu.iter().enumerate() {
                    if mx >= menu_x && mx <= menu_x + 150.0 && item_y >= item_y && my <= item_y + 25.0 {
                        return Some((menu_idx, Some(i)));
                    }
                    item_y += 25.0;
                }
            }
        }

        None
    }

    pub fn get_menus(&self) -> &[MenuItem] {
        &self.menus
    }

    pub fn get_menu_count(&self) -> usize {
        self.menus.len()
    }
}
