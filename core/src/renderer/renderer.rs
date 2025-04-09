use render_tiny_skia::render::render::TinySkiaRenderer;

// #[cfg(all(feature = "render-tiny-skia",feature = "default"))]
pub fn create_render()->TinySkiaRenderer{
    TinySkiaRenderer::new()
}

// pub fn create_renderer(){
//
// }