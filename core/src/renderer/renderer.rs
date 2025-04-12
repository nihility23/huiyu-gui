use render_tiny_skia::renderer::renderer::TinySkiaRenderer;

// #[cfg(all(feature = "renderer-tiny-skia",feature = "default"))]
pub fn create_render<'a>(width: u32, height: u32)->TinySkiaRenderer<'a>{
    TinySkiaRenderer::new(width, height)
}
