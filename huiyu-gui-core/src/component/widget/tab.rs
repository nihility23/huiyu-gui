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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let tab_width = (self.width / self.pages.len() as f32).max(100.0);
        let tab_x = self.x;
        let tab_y = self.y;

        if mx >= tab_x && mx <= tab_x + self.width && my >= tab_y && my <= tab_y + self.tab_height {
            let clicked_index = ((mx - tab_x) / tab_width) as usize;
            if clicked_index < self.pages.len() {
                self.select_page(clicked_index);
                return true;
            }
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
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

    pub fn get_page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn get_selected_title(&self) -> Option<&str> {
        self.pages.get(self.selected_index).map(|page| page.title.as_str())
    }
}
