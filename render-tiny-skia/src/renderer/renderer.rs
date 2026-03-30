use std::cell::RefCell;
use graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use graphics::basic_shape::arc::Arc;
use graphics::basic_shape::circle::Circle;
use graphics::basic_shape::line::Line;
use graphics::basic_shape::point::Point;
use graphics::basic_shape::polygon::Polygon;
use graphics::basic_shape::rectangle::Rectangle;
use graphics::basic_shape::sector::Sector;
use graphics::basic_shape::triangle::Triangle;
use graphics::image::Image;
use graphics::shape::Shape;
use render::render::renderer::Renderer;
use softbuffer::Buffer;
use std::rc::Rc;
use std::time::Instant;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, PixmapMut, Rect, Shader, Transform};
use winit::window::Window;
use graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use render::render::layer::Layer;
use ui::style::color::Color;
use ui::style::color_style::ColorStyle;
use ui::style::gradient::Gradient;
use util::util::time_util;

pub struct TinySkiaRenderer{
    width: u32,
    height: u32,
    layers: Vec<Layer>,
    pixmap: RefCell<Pixmap>,
}

impl Renderer for TinySkiaRenderer{
    type Item = Rc<Window>;
     fn resize(&mut self, width: u32, height: u32) {
        if(self.width == width && self.height == height){
            return;
        }
        self.width = width;
        self.height = height;
        self.pixmap = RefCell::new(Pixmap::new(width, height).unwrap());
    }
    fn render(&mut self, buffer: Buffer<'_, Rc<Window>, Rc<Window>>) {
        let start = Instant::now();
        for layer in self.layers.iter(){
            for shape in layer.shapes.iter(){
                match shape {
                    Shape::Rectangle(rectangle) => { self.draw_rectangle(&(rectangle.0),&rectangle.1)}
                    Shape::Polygon(polygon) => {self.draw_polygon(&(polygon.0),&polygon.1)}
                    Shape::Triangle(triangle) => {self.draw_triangle(&(triangle.0),&triangle.1)}
                    Shape::Circle(circle) => {self.draw_circle(&(circle.0),&circle.1)}
                    Shape::Line(line) => {self.draw_line(&(line.0),&line.1)}
                    Shape::Arc(arc) => {self.draw_arc(&(arc.0),&arc.1)}
                    Shape::Ellipse(ellipse) => {self.draw_ellipse(&(ellipse.0),&ellipse.1)}
                    Shape::EllipseA(ellipseA) => {self.draw_ellipseA(&(ellipseA.0),&ellipseA.1)}
                    Shape::Sector(sector) => {self.draw_sector(&(sector.0),&sector.1)}
                }
            }
            let s2 = start.elapsed().subsec_micros();
            println!("draw one shape cost {:.3?} us",(s2 as f64 / 1000.0));
        }

        buffer.present().unwrap();
    }

    fn draw_shape(&mut self, shape: Shape) {
        self.layers[0].shapes.push(shape);
    }
}

impl TinySkiaRenderer{
    pub fn new(width: u32, height: u32) -> Self{
        Self{
            width,
            height,
            layers: vec![Layer::new(width,height,vec![])],
            pixmap: RefCell::new(Pixmap::new(width, height).unwrap()),
        }
    }

    // 将能合并的图形合并绘制
    fn merge_and_render(&self, pixmap_mut: &mut PixmapMut) {
        // 能合并的图形为相同颜色和相同线条的图形

        for layer in self.layers.iter(){

            // match shape {
            //     Shape::Rectangle(rectangle) => { self.draw_rectangle(pixmap_mut,&(rectangle.0),&rectangle.1)}
            //     Shape::Polygon(polygon) => {self.draw_polygon(pixmap_mut,&(polygon.0),&polygon.1)}
            //     Shape::Triangle(triangle) => {self.draw_triangle(pixmap_mut,&(triangle.0),&triangle.1)}
            //     Shape::Circle(circle) => {self.draw_circle(pixmap_mut,&(circle.0),&circle.1)}
            //     Shape::Line(line) => {self.draw_line(pixmap_mut,&(line.0),&line.1)}
            //     Shape::Arc(arc) => {self.draw_arc(pixmap_mut,&(arc.0),&arc.1)}
            //     Shape::Ellipse(ellipse) => {self.draw_ellipse(pixmap_mut,&(ellipse.0),&ellipse.1)}
            //     Shape::EllipseA(ellipseA) => {self.draw_ellipseA(pixmap_mut,&(ellipseA.0),&ellipseA.1)}
            //     Shape::Sector(sector) => {self.draw_sector(pixmap_mut,&(sector.0),&sector.1)}
            // }
        }
    }

    fn draw_rectangle(&self, rectangle: &Rectangle, draw_attr: &DrawAttr) {
        let path;
        if rectangle.radius.is_none() || rectangle.radius.unwrap().is_zero() {
            path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32,rectangle.y as f32,rectangle.width as f32,rectangle.height as f32).unwrap());
        }else {
            path = self.round_rectangle_path(rectangle);
        }
        self.draw_path(&path, draw_attr);
    }

    fn round_rectangle_path(&self, rectangle: &Rectangle) -> Path {
        let radius = rectangle.radius.unwrap();
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(rectangle.x as f32, rectangle.y  as f32 + radius.top_left.to_f32());
        // 左上角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32,
            rectangle.y as f32 + radius.top_left.to_f32(),
            rectangle.x as f32+ radius.top_left.to_f32(),
            rectangle.y as f32,
            -180.0,
            radius.top_left.to_f32(),
            radius.top_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x  as f32+ rectangle.width  as f32- radius.top_left.to_f32(), rectangle.y as f32);
        // 右上角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32 - radius.top_left.to_f32(),
            rectangle.y as f32,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + radius.top_left.to_f32(),
            -90.0,
            radius.top_left.to_f32(),
            radius.top_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + rectangle.width as f32, rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right.to_f32());
        // 右下角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right.to_f32(),
            rectangle.x as f32 + rectangle.width as f32 - radius.bottom_right.to_f32(),
            rectangle.y as f32 + rectangle.height as f32,
            0.0,
            radius.bottom_right.to_f32(),
            radius.bottom_right.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + radius.bottom_left.to_f32(), rectangle.y as f32+ rectangle.height as f32);
        // 左下角
        Self::arc_to(
            &mut path_builder,
            rectangle.x  as f32+ radius.bottom_left.to_f32(),
            rectangle.y  as f32+ rectangle.height as f32,
            rectangle.x as f32,
            rectangle.y  as f32+ rectangle.height as f32 - radius.bottom_left.to_f32(),
            -180.0,
            radius.bottom_left.to_f32(),
            radius.bottom_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32, rectangle.y as f32+ radius.bottom_left.to_f32());
        path_builder.close();
        path_builder.finish().unwrap()
    }
    

    fn draw_circle(&self, circle: &Circle, draw_attr: &DrawAttr) {
        // 圆形
        let path = PathBuilder::from_circle(circle.center.x as f32, circle.center.y as f32, circle.radius as f32).unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_ellipse(&self, ellipse: &Ellipse, draw_attr: &DrawAttr) {
        // 圆形
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(ellipse.center.x as f32 - ellipse.radius_a, ellipse.center.y  as f32);
        // 左上角
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 - ellipse.radius_a ,
            ellipse.center.y as f32,
            ellipse.center.x as f32,
            ellipse.center.y as f32- ellipse.radius_b,
            -180.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        // 右上角
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32,
            ellipse.center.y as f32- ellipse.radius_b,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            -90.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        // 右下角
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            ellipse.center.x as f32 ,
            ellipse.center.y as f32 + ellipse.radius_b,
            0.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        // 左下角
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 ,
            ellipse.center.y as f32 + ellipse.radius_b,
            ellipse.center.x as f32 - ellipse.radius_a,
            ellipse.center.y  as f32,
            -180.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path( &path, draw_attr);
    }

    fn draw_ellipseA(&self, ellipse_a: &EllipseA, draw_attr: &DrawAttr) {
        // 圆形
        let path = PathBuilder::from_oval(Rect::from_xywh(ellipse_a.x as f32,ellipse_a.y as f32,ellipse_a.width as f32,ellipse_a.height as f32).unwrap()).unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_triangle(&self, triangle: &Triangle, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(triangle.p1.x as f32, triangle.p1.y as f32);
        path_builder.line_to(triangle.p2.x as f32, triangle.p2.y as f32);
        path_builder.line_to(triangle.p3.x as f32, triangle.p3.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path( &path,draw_attr);
    }

    fn draw_polygon(&self, polygon: &Polygon, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        let p = polygon.points.iter().next().unwrap();
        path_builder.move_to(p.x as f32 , p.y as f32);
        for p in polygon.points.iter() {
            path_builder.line_to(p.x as f32 , p.y as f32);
        }
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path( &path,draw_attr);
    }

    fn draw_sector(&self, sector: &Sector, draw_attr: &DrawAttr) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f,center_y_f);
        let x_start = center_x_f + radius_f * (sector.start_angle.to_radians().cos());
        let y_start = center_y_f - radius_f * (sector.start_angle.to_radians().sin());
        let x_end = center_x_f + radius_f * (sector.end_angle.to_radians().cos());
        let y_end = center_y_f - radius_f * (sector.end_angle.to_radians().sin());
        path_builder.line_to(x_start, y_start);
        Self::arc_to(
            &mut path_builder,
            x_start,
            y_start,
            x_end,
            y_end,
            sector.start_angle as f64,
            radius_f,
            radius_f,
            false,
            false,
        );
        path_builder.line_to(center_x_f,center_y_f);
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_line(&self, line: &Line, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(line.p1.x as f32, line.p1.y as f32);
        path_builder.line_to(line.p2.x as f32, line.p2.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_stroke_path(&path, draw_attr.stroke_attr.as_ref().unwrap());
    }

    fn draw_arc(&self, arc: &Arc, draw_attr: &DrawAttr) {
        let radius_f = arc.radius as f32;
        let center_x_f = arc.center.x as f32;
        let center_y_f = arc.center.y as f32;
        let mut path_builder = PathBuilder::new();
        let x_start = center_x_f + radius_f * (arc.start_angle.to_radians().cos());
        let y_start = center_y_f - radius_f * (arc.start_angle.to_radians().sin());
        let x_end = center_x_f + radius_f * (arc.end_angle.to_radians().cos());
        let y_end = center_y_f - radius_f * (arc.end_angle.to_radians().sin());
        path_builder.move_to(x_start, y_start);
        Self::arc_to(
            &mut path_builder,
            x_start,
            y_start,
            x_end,
            y_end,
            arc.start_angle as f64,
            radius_f,
            radius_f,
            false,
            false,
        );
        let path = path_builder.finish().unwrap();
        self.draw_stroke_path(&path, draw_attr.stroke_attr.as_ref().unwrap());
    }

    fn draw_point(&self, point: &Point, color_style: ColorStyle) {
        todo!()
    }

    fn draw_image(&self, image: &Image) {
        todo!()
    }

    fn draw_text(&self, text: &str, x: i32, y: i32, size: i32, color_style: ColorStyle) {
        todo!()
    }

    fn draw_rects(&self){
        let mut pb = PathBuilder::new();
        let i:i32 = 0;
        let start = 5;
        let max = 1000;
        let width = 10.0;
        let height = 10.0;
        for i in 0..max{
            for j in 0..max{
                let (x,y) = ((start+i*15) as f32, (start+j*15) as f32);
                pb.move_to(x,y);
                pb.line_to(x+width,y);
                pb.line_to(x+width,y+height);
                pb.line_to(x,y+height);
                pb.line_to(x,y);
                pb.close()
            }
        }
        let path = pb.finish().unwrap();
        self.draw_fill_path(&path, &FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,200,0))));
    }

    pub fn draw_path(&self, path: &Path, draw_attr: &DrawAttr) {
        if let Some(fill_attr) = &draw_attr.fill_attr{
            self.draw_fill_path(path, fill_attr);
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr{
            self.draw_stroke_path(path, stroke_path);
        }
    }

    pub fn draw_stroke_path(
        &self,
        path: &Path,
        stroke_attr: &StrokeAttr
    ) {
        let paint = Self::create_tiny_skia_paint(&stroke_attr.color_style);
        self.pixmap.borrow_mut().stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: stroke_attr.line_width as f32,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }

    pub fn draw_fill_path(
        &self,
        path: &Path,
        fill_attr: &FillAttr
    ) {
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        self.pixmap.borrow_mut().fill_path(
            path,
            &paint,
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }

    fn create_tiny_skia_paint(color_style: & ColorStyle)->Paint {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        match color_style {
            ColorStyle::Gradient(grad) => {
                paint.shader = Self::create_tiny_skia_gradient(grad).unwrap();
            }
            ColorStyle::Color(color) => {
                paint.set_color(tiny_skia::Color::from_rgba8(color.red,color.green,color.blue,color.alpha));
            }
            ColorStyle::None=>{}
        }
        paint
    }


    fn create_tiny_skia_gradient(gradient: &Gradient)-> Option<Shader>{
        // 定义\平渐\
        // LinearGradient::new(
        //     Point::from_xy(x, y),
        //     Point::from_xy(x, y + h),
        //     vec![
        //         GradientStop::new(0.0, *color1),
        //         GradientStop::new(1.0, *color2),
        //     ],
        //     tiny_skia::SpreadMode::Pad,
        //     Transform::identity(),
        // )
        None
    }

    fn arc_to(
        path: &mut PathBuilder,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        start_angle: f64,
        radius_a: f32,
        radius_b: f32,
        large_arc: bool,
        sweep: bool,
    ) {
        let svg_arc = kurbo::SvgArc {
            from: kurbo::Point::new(f64::from(x1), f64::from(y1)),
            to: kurbo::Point::new(f64::from(x2), f64::from(y2)),
            radii: kurbo::Vec2::new(f64::from(radius_a), f64::from(radius_b)),
            x_rotation: start_angle,
            large_arc,
            sweep,
        };

        match kurbo::Arc::from_svg_arc(&svg_arc) {
            Some(arc) => {
                arc.to_cubic_beziers(0.1, |p1, p2, p| {
                    path.cubic_to(
                        p1.x as f32,
                        p1.y as f32,
                        p2.x as f32,
                        p2.y as f32,
                        p.x as f32,
                        p.y as f32,
                    );
                });
            }
            None => {
                path.line_to(x2, y2);
            }
        }
    }
}

