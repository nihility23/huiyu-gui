//! 画布绘制 trait 和状态管理
//! 
//! 定义画布绘制的抽象接口和状态结构，
//! 提供基本的 2D 图形绘制能力，包括形状、文本和图像绘制。

use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::image::Image;
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_graphics::transform::Transform;

/// 画布绘制特征 trait
/// 
/// 定义所有画布实现必须提供的基本绘制方法，
/// 包括几何图形绘制、变换操作和状态管理等。
pub trait CanvasTrait{

    /// 调整画布尺寸
    fn resize(&mut self, width: u32, height: u32);

    /// 旋转变换
    fn rotate(&mut self, angle: f32);

    /// 平移变换
    fn translate(&mut self, x: i32, y: i32);

    /// 缩放变换
    fn scale(&mut self, factor_x: f32, factor_y: f32);

    /// 清除指定区域
    fn clear(&mut self, x:i32, y:i32, width:u32, height:u32);

    /// 清除整个画布
    fn clear_all(&mut self);

    /// 应用绘制属性（如线宽、填充模式等）
    fn draw_attr(&mut self, draw_attr: &DrawAttr);

    /// 应用颜色样式
    fn color_style(&mut self, color_style: &ColorStyle);

    /// 绘制路径
    fn draw_path(&mut self, path:&Path);

    /// 绘制矩形
    fn draw_rect(&mut self, x: i32, y: i32, width:u32, height:u32);

    /// 绘制三角形
    fn draw_triangle(&mut self, x1:u32, y1:u32, x2:u32, y2:u32, x3:u32, y3:u32);

    /// 绘制多边形
    fn draw_polygon(&mut self, vec: Vec<(u32,u32)>);

    /// 绘制圆形
    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32);

    /// 绘制直线
    fn draw_line(&mut self, x1:u32, y1:u32, x2:u32, y2:u32);

    /// 绘制圆弧
    fn draw_arc(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    /// 绘制椭圆（通过半径参数）
    fn draw_ellipse(&mut self, center_x: i32, center_y: i32, radius_a: u32, radius_b: u32);

    /// 绘制椭圆（通过边界框参数）
    fn draw_ellipse_a(&mut self, x: i32, y: i32, width:u32, height:u32);

    /// 绘制扇形
    fn draw_sector(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    /// 绘制文本
    fn draw_text(&mut self, x: i32, y: i32, text:&str, width:u32, height:u32);

    /// 绘制图像
    fn draw_image(&mut self, x: i32, y: i32, width:u32, height:u32, image: &Image);

    /// 刷新缓冲区，将绘制内容输出到显示设备
    fn flush(&mut self);
}

/// 画布状态结构体
/// 
/// 存储画布的当前绘制状态，包括属性、颜色样式、锚点、变换和裁剪区域。
#[derive(Clone)]
pub struct CanvasState{
    /// 当前绘制属性（线宽、填充等）
    draw_attr: Option<DrawAttr>,
    /// 当前颜色样式
    color_style: Option<ColorStyle>,
    /// 锚点位置
    anchor: Point,
    /// 变换矩阵
    transform: Transform,
    /// 裁剪区域
    clip: Option<Rect>,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self{
            draw_attr: None,
            color_style: None,
            anchor: Point::default(),
            transform: Transform::default(),
            clip: None,
        }
    }
}

/// 带状态管理的画布实现 trait
/// 
/// 扩展 CanvasTrait，增加状态切换能力，
/// 允许在保存和恢复画布状态之间进行切换。
pub trait CanvasImplTrait : CanvasTrait{
    /// 更改画布状态
    fn change_state(&mut self, canvas_state: &CanvasState);
}

/// 路径构建器结构体
/// 
/// 用于构建复杂的矢量路径，支持移动、连线、闭合等操作。
pub struct PathBuilder {
    // fn new()->Self;
    //
    // fn move_to(&mut self, x: f32, y: f32);
    //
    // fn line_to(&mut self, x: f32, y: f32);
    //
    // fn close(&mut self);
    //
    // fn to_path(&self)->Box<dyn Path>;
}

/// 路径结构体
/// 
/// 表示由一系列点和线段组成的矢量路径。
pub struct Path{

}