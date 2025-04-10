use softbuffer::Buffer;
use render::render::renderer::Renderer;

pub struct TinySkiaRenderer{

}

impl<T, D> Renderer<T, D> for TinySkiaRenderer{
    fn begin(&mut self, buffer: Buffer<T, D>) {
        todo!()
    }

    fn render(&mut self) {
        todo!()
    }

    fn draw_rentangle(&mut self, width: u32, height: u32) {
        // let mut pixmap_mut = tiny_skia::PixmapMut::from_bytes(
        //     bytemuck::cast_slice_mut(buffer),
        //     width,
        //     height,
        // ).unwrap();
    }

    fn flush(&mut self, buffer: Buffer<T, D>) {
        todo!()
    }
}

impl TinySkiaRenderer{
    pub fn new() -> Self{
        Self{}
    }
}