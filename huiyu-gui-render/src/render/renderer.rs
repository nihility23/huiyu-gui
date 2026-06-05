//! 渲染器接口定义
//! 
//! 定义渲染器的核心 trait，负责将图形数据渲染到窗口缓冲区。
//! 支持尺寸调整、缓冲区渲染和图形绘制等基本操作。

use huiyu_gui_graphics::shape::Shape;
use softbuffer::Buffer;
use std::sync::Arc;
use winit::window::Window;

/// 渲染器 trait
/// 
/// 定义渲染器的标准接口，所有渲染后端都必须实现此 trait。
/// 负责将图形数据转换为可在窗口上显示的像素数据。
pub trait Renderer{
    /// 缓冲区元素类型
    type Item;

    /// 调整渲染器尺寸以匹配窗口大小
    fn resize(&mut self, width: u32, height: u32);

    /// 将图形渲染到指定的缓冲区
    fn render(&mut self, buffer: Buffer<Self::Item,Self::Item>);

    /// 向渲染器添加要绘制的图形
    fn draw_shape(&mut self, shape: Shape);

}
