use huiyu_gui_render_tiny_skia::renderer::renderer::TinySkiaRenderer;

// #[cfg(all(feature = "renderer-tiny-skia",feature = "default"))]
pub fn create_render(width: u32, height: u32)->TinySkiaRenderer{
    TinySkiaRenderer::new(width, height)
}
