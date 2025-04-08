
pub trait Renderer{
    fn render(&mut self);
}

pub struct TinySkiaRender{

}

impl Renderer for TinySkiaRender{
    fn render(&mut self) {
        todo!()
    }
}