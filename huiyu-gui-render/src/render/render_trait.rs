use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::render::Render;

#[cfg(feature = "tiny-skia")]
pub fn create_render(width: u32, height: u32) -> Box<dyn Render> {
    Box::new(huiyu_gui_render_tiny_skia::TinySkiaRender::new(width, height))
}

#[cfg(not(feature = "tiny-skia"))]
pub fn create_render(_width: u32, _height: u32) -> Box<dyn Render> {
    panic!("No render backend available. Please enable a feature like 'tiny-skia'")
}
