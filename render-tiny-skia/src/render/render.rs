use render::render::renderer::Renderer;

pub struct TinySkiaRenderer{

}

impl Renderer for TinySkiaRenderer{
    fn render(&mut self) {
        todo!()
    }
}

impl TinySkiaRenderer{
    pub fn new() -> Self{
        Self{}
    }
}