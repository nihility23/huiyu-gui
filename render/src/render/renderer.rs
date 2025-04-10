use softbuffer::Buffer;

pub trait Renderer<T,D>{
    fn begin(&mut self, buffer: Buffer<T,D>);

    fn render(&mut self);

    fn draw_rentangle(&mut self, width: u32, height: u32);

    fn flush(&mut self, buffer: Buffer<T,D>);
}
