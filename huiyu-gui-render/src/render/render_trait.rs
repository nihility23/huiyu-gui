//! 渲染后端创建工厂
//! 
//! 根据编译特性选择合适的渲染后端实现，
//! 提供统一的渲染器创建接口。

use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::render::Render;

/// 创建渲染器实例
/// 
/// 根据启用的编译特性返回对应的渲染后端实现。
/// 默认使用 tiny-skia 渲染后端。
/// 
/// # 参数
/// * `width` - 渲染区域宽度
/// * `height` - 渲染区域高度
/// 
/// # 返回值
/// 返回实现了 Render trait 的渲染器实例
#[cfg(feature = "tiny-skia")]
pub fn create_render(width: u32, height: u32) -> Box<dyn Render> {
    Box::new(huiyu_gui_render_tiny_skia::TinySkiaRender::new(width, height))
}

/// 无可用渲染后端的备用实现
/// 
/// 当没有启用任何渲染后端特性时调用，会触发 panic。
#[cfg(not(feature = "tiny-skia"))]
pub fn create_render(_width: u32, _height: u32) -> Box<dyn Render> {
    panic!("No render backend available. Please enable a feature like 'tiny-skia'")
}
