use huiyu_gui_render_tiny_skia::renderer::canvas::TinySkiaCanvas;

pub fn create_canvas_impl(width: u32, height: u32) ->TinySkiaCanvas{
    TinySkiaCanvas::new(width, height)
}