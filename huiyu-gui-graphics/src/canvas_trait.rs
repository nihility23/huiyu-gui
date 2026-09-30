use crate::attr::DrawAttr;
use crate::basic_shape::point::Point;
use crate::image::Image;
use crate::rect::Rect;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::transform::Transform;

/// 画布绘制特性，定义了所有图形绑定的基础操作接口
pub trait CanvasTrait{

    /// 调整画布尺寸
    fn resize(&mut self, width: u32, height: u32);

    /// 旋转变换
    fn rotate(&mut self, angle: f32);

    /// 平移变换
    fn translate(&mut self, x: i32, y: i32);

    /// 缩放变换
    fn scale(&mut self, factor_x: f32, factor_y: f32);

    /// 清除指定矩形区域的内容
    fn clear(&mut self, x:i32, y:i32, width:u32, height:u32);

    /// 清除整个画布内容
    fn clear_all(&mut self);

    /// 设置绘制属性（描边、填充、裁剪等）
    fn draw_attr(&mut self, draw_attr: &DrawAttr);

    /// 设置颜色样式
    fn color_style(&mut self, color_style: &ColorStyle);

    /// 绘制路径
    fn draw_path(&mut self, path:&Path);

    /// 绘制矩形
    fn draw_rect(&mut self, x: i32, y: i32, width:u32, height:u32);

    /// 绘制三角形，参数为三个顶点的坐标
    fn draw_triangle(&mut self, x1:u32, y1:u32, x2:u32, y2:u32, x3:u32, y3:u32);

    /// 绘制多边形，参数为顶点坐标向量
    fn draw_polygon(&mut self, vec: Vec<(u32,u32)>);

    /// 绘制圆形
    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32);

    /// 绘制线段
    fn draw_line(&mut self, x1:u32, y1:u32, x2:u32, y2:u32);

    /// 绘制弧形
    fn draw_arc(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    /// 绘制椭圆（通过中心点和两个半径）
    fn draw_ellipse(&mut self, center_x: i32, center_y: i32, radius_a: u32, radius_b: u32);

    /// 绘制椭圆（通过外接矩形）
    fn draw_ellipse_a(&mut self, x: i32, y: i32, width:u32, height:u32);

    /// 绘制扇形
    fn draw_sector(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    /// 绘制文本
    fn draw_text(&mut self, x: i32, y: i32, text:&str, width:u32, height:u32);

    /// 绘制图像
    fn draw_image(&mut self, x: i32, y: i32, width:u32, height:u32, image: &Image);

    /// 刷新缓冲区，将绑制的图形输出到目标表面
    fn flush(&mut self);
}

/// 画布状态，保存当前绘图上下文的所有状态信息
#[allow(dead_code)]
#[derive(Clone)]
pub struct CanvasState{
    /// 当前绘制属性（描边/填充等）
    draw_attr: Option<DrawAttr>,
    /// 当前颜色样式
    color_style: Option<ColorStyle>,
    /// 锚点位置
    anchor: Point,
    /// 当前变换矩阵
    transform: Transform,
    /// 裁剪区域
    clip: Option<Rect>,
}

/// 画布状态的默认实现：所有属性均为空/默认值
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
/// 画布实现特性，扩展 CanvasTrait 以支持状态切换
pub trait CanvasImplTrait : CanvasTrait{
    /// 切换画布状态
    fn change_state(&mut self, canvas_state: &CanvasState);
}

/// 路径构建器，用于构造复杂的绑制路径
pub struct PathBuilder {
}

/// 路径，表示由多个线段或曲线组成的图形轨迹
pub struct Path{

}
