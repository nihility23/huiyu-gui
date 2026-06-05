//! 画布控件模块
//! 提供2D绘图功能的画布组件，支持绑定图形、图像绘制以及画布状态管理

use huiyu_gui_render_tiny_skia::TinySkiaCanvas;
use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::image::Image;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_graphics::canvas_trait::{CanvasImplTrait, CanvasState, CanvasTrait, Path};


/// 画布结构体
/// 提供绑定的绘图表面，支持各种2D图形绘制操作和状态管理
pub struct Canvas {
    /// 画布的具体实现（使用trait object实现多态）
    canvas_impl: Box<dyn CanvasImplTrait>,
    /// 画布状态栈，用于保存和恢复绘图状态
    states: Vec<CanvasState>,
}



/// 画布核心功能的实现
impl Canvas {
    /// 创建指定尺寸的新画布实例
    fn new(width: u32, height: u32)->Self{
        Self{
            canvas_impl: Box::new(TinySkiaCanvas::new(width, height)),
            states: vec![CanvasState::default()],
        }
    }

    fn save(&mut self){
        let last_state = Clone::clone(self.states.last().unwrap());
        self.states.push(last_state);
    }

    fn restore(&mut self){
        self.states.pop();
        self.canvas_impl.change_state(self.states.last().unwrap());
    }
}
impl CanvasTrait for Canvas {

    fn resize(&mut self, width: u32, height: u32) {
        self.canvas_impl.resize(width, height);
    }

    fn rotate(&mut self, angle: f32) {
        self.canvas_impl.rotate(angle);
    }

    fn translate(&mut self, x: i32, y: i32) {
        self.canvas_impl.translate(x, y);
    }

    fn scale(&mut self, factor_x: f32, factor_y: f32) {
        self.canvas_impl.scale(factor_x, factor_y);
    }

    fn clear(&mut self, x: i32, y: i32, width: u32, height: u32) {
        self.canvas_impl.clear(x, y, width, height);
    }

    fn clear_all(&mut self) {
        self.canvas_impl.clear_all();
    }

    fn draw_attr(&mut self, draw_attr: &DrawAttr) {
        self.canvas_impl.draw_attr(draw_attr);
    }

    fn color_style(&mut self, color_style: &ColorStyle) {
        self.canvas_impl.color_style(color_style);
    }

    fn draw_path(&mut self, path: &Path) {
        self.canvas_impl.draw_path(path);
    }

    fn draw_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        self.canvas_impl.draw_rect(x, y, width, height);
    }

    fn draw_triangle(&mut self, x1: u32, y1: u32, x2: u32, y2: u32, x3: u32, y3: u32) {
        self.canvas_impl.draw_triangle(x1, y1, x2, y2, x3, y3);
    }

    fn draw_polygon(&mut self, vec: Vec<(u32, u32)>) {
        self.canvas_impl.draw_polygon(vec);
    }

    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32) {
        self.canvas_impl.draw_circle(center_x, center_y, radius);
    }

    fn draw_line(&mut self, x1: u32, y1: u32, x2: u32, y2: u32) {
        self.canvas_impl.draw_line(x1, y1, x2, y2);
    }

    fn draw_arc(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32) {
        self.canvas_impl.draw_arc(center_x, center_y, radius, start_angle, end_angle);
    }

    fn draw_ellipse(&mut self, center_x: i32, center_y: i32, radius_a: u32, radius_b: u32) {
        self.canvas_impl.draw_ellipse(center_x, center_y, radius_a, radius_b);
    }

    fn draw_ellipse_a(&mut self, x: i32, y: i32, width: u32, height: u32) {
        self.canvas_impl.draw_ellipse_a(x, y, width, height);
    }

    fn draw_sector(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32) {
        self.canvas_impl.draw_sector(center_x, center_y, radius, start_angle, end_angle);
    }

    fn draw_text(&mut self, x: i32, y: i32, text: &str, width: u32, height: u32) {
        self.canvas_impl.draw_text(x, y, text, width, height);
    }

    fn draw_image(&mut self, x: i32, y: i32, width: u32, height: u32, image: &Image) {
        self.canvas_impl.draw_image(x, y, width, height, image);
    }

    fn flush(&mut self) {
        self.canvas_impl.flush();
    }
}
