
#[derive(Debug, Clone)]
pub struct Rect{
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Rect{
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self{
        Self{
            x,y,width,height
        }
    }

    pub fn width(mut self, width: f32)->Self{
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32)->Self{
        self.height = height;
        self
    }

    pub fn x(mut self, x: f32)->Self{
        self.x = x;
        self
    }

    pub fn y(mut self, y: f32)->Self{
        self.y = y;
        self
    }

    pub fn get_x(&self) -> f32 {
        self.x
    }

    pub fn get_y(&self) -> f32 {
        self.y
    }

    pub fn get_width(&self) -> f32 {
        self.width
    }

    pub fn get_height(&self) -> f32 {
        self.height
    }
}