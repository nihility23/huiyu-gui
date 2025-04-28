
pub trait CanvasImpl{
    // fn new (width: u32, height: u32) -> Box<dyn CanvasImpl>;
    fn render(&mut self);
}

pub struct PathBuilder {
    // fn new()->Self;
    //
    // fn move_to(&mut self, x: f32, y: f32);
    //
    // fn line_to(&mut self, x: f32, y: f32);
    //
    // fn close(&mut self);
    //
    // fn to_path(&self)->Box<dyn Path>;
}

pub struct Path{

}