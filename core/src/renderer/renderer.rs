use render_tiny_skia::renderer::renderer::TinySkiaRenderer;

// #[cfg(all(feature = "renderer-tiny-skia",feature = "default"))]
pub fn create_render<T,D>(width: u32, height: u32)->TinySkiaRenderer<'static, T, D>{
    TinySkiaRenderer::new(width, height)
}

// pub fn create_renderer(){
//
// }