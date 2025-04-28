use render::render::canvas::Canvas;
use render_tiny_skia::renderer::canvas::TinySkiaCanvas;

pub fn create_canvas(width: u32, height: u32) ->TinySkiaCanvas{
    TinySkiaCanvas::new(width, height)
}