#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImageFit {
    Contain,
    Cover,
    Fill,
    None,
}

pub struct Image {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub data: Option<Vec<u8>>,
    pub fit: ImageFit,
    pub border_radius: f32,
    pub is_loading: bool,
    pub load_error: bool,
}

impl Image {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            data: None,
            fit: ImageFit::Contain,
            border_radius: 0.0,
            is_loading: false,
            load_error: false,
        }
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = radius;
    }

    pub fn load_from_bytes(&mut self, data: Vec<u8>) {
        self.data = Some(data);
        self.is_loading = false;
        self.load_error = false;
    }
}
