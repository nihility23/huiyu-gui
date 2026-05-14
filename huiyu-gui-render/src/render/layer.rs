use huiyu_gui_graphics::shape::Shape;

pub struct Layer{
    pub shapes: Vec<Shape>,
    pub width: u32,
    pub height: u32,
}

impl Layer {
    pub fn new(width: u32, height: u32, shapes: Vec<Shape>) -> Layer {
        Layer{
            width,
            height,
            shapes
        }
    }
}