use std::time::Instant;

pub struct CarouselItem {
    pub content: String,
}

impl CarouselItem {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_string(),
        }
    }
}

pub struct Carousel {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    items: Vec<CarouselItem>,
    pub current_index: usize,
    pub autoplay: bool,
    pub autoplay_interval: u64,
    last_autoplay: Instant,
    pub animation_progress: f32,
    pub is_animating: bool,
    swipe_start_x: Option<f32>,
}

impl Carousel {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            items: Vec::new(),
            current_index: 0,
            autoplay: false,
            autoplay_interval: 3000,
            last_autoplay: Instant::now(),
            animation_progress: 0.0,
            is_animating: false,
            swipe_start_x: None,
        }
    }

    pub fn add_item(&mut self, content: &str) {
        self.items.push(CarouselItem {
            content: content.to_string(),
        });
    }

    pub fn set_autoplay(&mut self, enabled: bool) {
        self.autoplay = enabled;
        self.last_autoplay = Instant::now();
    }

    pub fn set_autoplay_interval(&mut self, interval_ms: u64) {
        self.autoplay_interval = interval_ms;
    }

    pub fn next(&mut self) {
        if self.items.is_empty() { return; }
        self.current_index = (self.current_index + 1) % self.items.len();
        self.start_animation();
    }

    pub fn prev(&mut self) {
        if self.items.is_empty() { return; }
        self.current_index = (self.current_index + self.items.len() - 1) % self.items.len();
        self.start_animation();
    }

    pub fn go_to(&mut self, index: usize) {
        if index < self.items.len() && index != self.current_index {
            self.current_index = index;
            self.start_animation();
        }
    }

    fn start_animation(&mut self) {
        self.is_animating = true;
        self.animation_progress = 0.0;
    }

    pub fn update(&mut self) {
        if self.autoplay && !self.items.is_empty() {
            let elapsed = self.last_autoplay.elapsed().as_millis() as u64;
            if elapsed >= self.autoplay_interval {
                self.next();
                self.last_autoplay = Instant::now();
            }
        }

        if self.is_animating {
            self.animation_progress += 0.05;
            if self.animation_progress >= 1.0 {
                self.animation_progress = 1.0;
                self.is_animating = false;
            }
        }
    }

    pub fn handle_swipe_start(&mut self, x: f32) {
        self.swipe_start_x = Some(x);
    }

    pub fn handle_swipe_end(&mut self, x: f32) {
        if let Some(start_x) = self.swipe_start_x {
            let dx = x - start_x;
            if dx.abs() > 50.0 {
                if dx > 0.0 {
                    self.prev();
                } else {
                    self.next();
                }
            }
            self.swipe_start_x = None;
        }
    }

    pub fn get_current_item(&self) -> Option<&CarouselItem> {
        self.items.get(self.current_index)
    }

    pub fn get_items(&self) -> &[CarouselItem] {
        &self.items
    }

    pub fn get_item_count(&self) -> usize {
        self.items.len()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = 0;
    }
}
