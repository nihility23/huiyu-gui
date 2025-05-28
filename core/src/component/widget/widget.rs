use crate::component::layout::layout_base::LayoutBase;
use graphics::image::Image;
use graphics::style::background::Background;
use graphics::style::border::Border;
use graphics::style::bounds::Bounds;
use graphics::style::color::Color;
use graphics::style::gravity::Gravity;
use graphics::style::margin::Margin;
use graphics::style::padding::Padding;
use graphics::style::position::Position;
use graphics::style::radius::Radius;
use graphics::style::size::{Size};
use graphics::style::unit::{I32Unit, U32Unit};

pub trait Drawable{
    // 绘图三部曲
    fn measure(&mut self)->Size;

    fn layout(&mut self)->Position;

    fn draw(&mut self);
}

pub trait WidgetBase : Drawable{
    // 用户设置区域
    fn set_id(&mut self,id:i64);

    fn get_id(&self)->i64;
    // 宽高
    fn set_size(&mut self, size:Size);

    fn get_size(&self) -> Option<Size>;

    fn get_width(&self) -> Option<U32Unit>;

    fn set_width(&mut self, width: U32Unit);

    fn set_height(&mut self, height: U32Unit);

    fn get_height(&self) -> Option<U32Unit>;

    // 内边距
    fn set_padding(&mut self, padding:Padding);

    fn get_padding(&self) -> Option<Padding>;

    fn set_padding_left(&mut self, padding_left: I32Unit);
    
    fn set_padding_right(&mut self, padding_left: I32Unit);
    
    fn set_padding_top(&mut self, padding_left: I32Unit);
    
    fn set_padding_bottom(&mut self, padding_left: I32Unit);

    fn get_padding_left(&self)->Option<I32Unit>;

    fn get_padding_right(&self)->Option<I32Unit>;

    fn get_padding_top(&self)->Option<I32Unit>;

    fn get_padding_bottom(&self)->Option<I32Unit>;

    // 外边距
    fn set_margin(&mut self, margin:Margin);

    fn get_margin(&self) -> Option<Margin>;

    fn set_margin_left(&mut self, margin_left:I32Unit);
    fn get_margin_left(&self)->Option<I32Unit>;

    fn set_margin_right(&mut self, margin_left:I32Unit);
    fn get_margin_right(&self)->Option<I32Unit>;

    fn set_margin_top(&mut self, margin_left:I32Unit);
    fn get_margin_top(&self)->Option<I32Unit>;

    fn set_margin_bottom(&mut self, margin_left:I32Unit);
    fn get_margin_bottom(&self)->Option<I32Unit>;


    // 背景
    fn set_background_color(&mut self, color: Color);

    fn get_background_color(&self) -> Option<Color>;

    fn set_background_image(&mut self, image: Image);

    fn get_background_image(&self) -> Option<Image>;

    // 边框
    fn set_border(&mut self, border:Border);

    fn get_border(&self) -> Option<Border>;

    fn set_border_color(&mut self, color: Color);

    fn get_border_color(&self) -> Option<Color>;

    fn set_border_width(&mut self, border_width: I32Unit);

    fn get_border_width(&self) -> Option<I32Unit>;

    fn set_border_radius(&mut self, border_radius: Radius);

    fn get_border_radius(&self) -> Option<Radius>;

    // 位置
    fn set_position(&mut self, position:Position);

    fn get_position(&self) -> Option<Position>;

    // 权重
    fn set_weight(&mut self, weight:I32Unit);

    fn get_weight(&self) -> Option<I32Unit>;

    // 重力
    fn set_gravity(&mut self, gravity:Gravity);

    fn get_gravity(&self) -> Option<Gravity>;

    // 相对于父重力
    fn set_layout_gravity(&mut self, gravity:Gravity);

    fn get_layout_gravity(&self) -> Option<Gravity>;

    // 经过绘图三部曲算出来的区域,肯定有值
    fn get_bounds(&self) -> Bounds;

    fn get_global_position(&self) -> Position;

    fn get_local_position(&self) -> Position;

    fn get_real_size(&self)->Size;

}

pub struct Widget {
    // 唯一id
    id: i64,
    // 父对象
    parent: Option<Box<dyn WidgetBase>>,

    // 用户直接配置
    //// 布局相关
    layout_base: Option<LayoutBase>,
    //// 位置大小
    bounds: Option<Bounds>,
    //// 背景
    background: Option<Background>,
    //// 边框
    border: Option<Border>,

    // 布局后计算的位置和大小
    // real_size: Bounds,

}

impl Widget{
    pub fn new()->Self{
        Self{
            id:0,
            parent: None,
            layout_base: None,
            bounds: None,
            background: None,
            border: None,
        }
    }
}

// impl WidgetBase for Widget {
//     fn set_id(&mut self, id: i64) {
//         self.id = id;
//     }
//
//     fn get_id(&self) -> i64 {
//         self.id
//     }
//
//     fn set_size(&mut self, size: Size) {
//         self.layout_base.size = Some(size);
//     }
//
//     fn get_size(&self) -> Option<Size> {
//         self.layout_base.size
//     }
//
//     fn get_width(&self) -> Option<U32Unit> {
//         if let Some(size) = self.layout_base.size {
//             return Some(size.width);
//         };
//         None
//     }
//
//     fn set_width(&mut self, width: U32Unit) {
//         if self.layout_base.size.is_some() {
//             self.layout_base.size.unwrap().width = width;
//         }else{
//             self.layout_base.size = Some(Size{
//                 width,
//                 ..Default::default()
//             })
//         }
//     }
//
//     fn set_height(&mut self, height: U32Unit) {
//         if self.layout_base.size.is_some() {
//             self.layout_base.size.unwrap().height = height;
//         }else{
//             self.layout_base.size = Some(Size{
//                 height,
//                 ..Default::default()
//             })
//         }
//     }
//
//     fn get_height(&self) -> Option<U32Unit> {
//         if let Some(size) = self.layout_base.size {
//             return Some(size.height);
//         }
//         None
//     }
//
//     fn set_padding(&mut self, padding: Padding) {
//         self.layout_base.padding = Some(padding);
//     }
//
//     fn get_padding(&self) -> Option<Padding> {
//         self.layout_base.padding
//     }
//
//     fn set_padding_left(&mut self, padding_left: I32Unit) {
//         if let Some(padding) = self.layout_base.padding.as_mut() {
//             padding.left = padding_left;
//         }else {
//             self.layout_base.padding = Some(Padding{left: padding_left, ..Default::default()})
//         }
//     }
//
//     fn set_padding_right(&mut self, padding_right: I32Unit) {
//         if let Some(padding) = self.layout_base.padding.as_mut() {
//             padding.right = padding_right;
//         }else {
//             self.layout_base.padding = Some(Padding{right: padding_right, ..Default::default()})
//         }
//     }
//
//     fn set_padding_top(&mut self, padding_top: I32Unit) {
//         if let Some(padding) = self.layout_base.padding.as_mut() {
//             padding.top = padding_top;
//         }else {
//             self.layout_base.padding = Some(Padding{top: padding_top, ..Default::default()})
//         }
//     }
//
//     fn set_padding_bottom(&mut self, padding_bottom: I32Unit) {
//         if let Some(padding) = self.layout_base.padding.as_mut() {
//             padding.bottom = padding_bottom;
//         }else {
//             self.layout_base.padding = Some(Padding{bottom: padding_bottom, ..Default::default()})
//         }
//     }
//
//     fn get_padding_left(&self) -> Option<I32Unit> {
//         if let Some(padding) = self.layout_base.padding {
//             return Some(padding.left);
//         }
//         None
//     }
//
//     fn get_padding_right(&self) -> Option<I32Unit> {
//         if let Some(padding) = self.layout_base.padding {
//             return Some(padding.right);
//         }
//         None
//     }
//
//     fn get_padding_top(&self) -> Option<I32Unit> {
//         if let Some(padding) = self.layout_base.padding {
//             return Some(padding.top);
//         }
//         None
//     }
//
//     fn get_padding_bottom(&self) -> Option<I32Unit> {
//         if let Some(padding) = self.layout_base.padding {
//             return Some(padding.bottom);
//         }
//         None
//     }
//
//     fn set_margin(&mut self, margin: Margin) {
//         self.layout_base.margin = Some(margin);
//     }
//
//     fn get_margin(&self) -> Option<Margin> {
//         self.layout_base.margin
//     }
//
//     fn set_margin_left(&mut self, margin_left: I32Unit) {
//         if let Some(margin) = self.layout_base.margin.as_mut() {
//             margin.left = margin_left;
//         }else {
//             self.layout_base.margin = Some(Margin{left: margin_left, ..Default::default()})
//         }
//     }
//
//     fn get_margin_left(&self) -> Option<I32Unit> {
//         if let Some(margin) = self.layout_base.margin {
//             return Some(margin.left);
//         }
//         None
//     }
//
//     fn set_margin_right(&mut self, margin_right: I32Unit) {
//         if let Some(margin) = self.layout_base.margin.as_mut() {
//             margin.right = margin_right;
//         }else {
//             self.layout_base.margin = Some(Margin{right: margin_right, ..Default::default()})
//         }
//     }
//
//     fn get_margin_right(&self) -> Option<I32Unit> {
//         if let Some(margin) = self.layout_base.margin {
//             return Some(margin.right);
//         }
//         None
//     }
//
//     fn set_margin_top(&mut self, margin_top: I32Unit) {
//         if let Some(margin) = self.layout_base.margin.as_mut() {
//             margin.top = margin_top;
//         }else {
//             self.layout_base.margin = Some(Margin{top: margin_top, ..Default::default()})
//         }
//     }
//
//     fn get_margin_top(&self) -> Option<I32Unit> {
//         if let Some(margin) = self.layout_base.margin {
//             return Some(margin.top);
//         }
//         None
//     }
//
//     fn set_margin_bottom(&mut self, margin_bottom: I32Unit) {
//         if let Some(margin) = self.layout_base.margin.as_mut() {
//             margin.bottom = margin_bottom;
//         }else {
//             self.layout_base.margin = Some(Margin{bottom: margin_bottom, ..Default::default()})
//         }
//     }
//
//     fn get_margin_bottom(&self) -> Option<I32Unit> {
//         if let Some(margin) = self.layout_base.margin {
//             return Some(margin.bottom);
//         }
//         None
//     }
//
//     fn set_background_color(&mut self, color: Color) {
//         if let Some(background) = self.background.as_mut() {
//             background.color = Some(color);
//         }else {
//             self.background = Some(Background{color: Some(color), ..Default::default()})
//         }
//     }
//
//     fn get_background_color(&self) -> Option<Color> {
//         if let Some(background) = self.background.as_ref() {
//             return background.color.clone();
//         }
//         None
//     }
//
//     fn set_background_image(&mut self, image: Image) {
//         if let Some(background) = self.background.as_mut() {
//             background.image = Some(image);
//         }else {
//             self.background = Some(Background{image: Some(image), ..Default::default()})
//         }
//     }
//
//     fn get_background_image(&self) -> Option<Image> {
//         if let Some(background) = self.background.as_ref() {
//             return background.image.clone();
//         }
//         None
//     }
//
//     fn set_border(&mut self, border: Border) {
//         self.border = Some(border);
//     }
//
//     fn get_border(&self) -> Option<Border> {
//         self.border.clone()
//     }
//
//     fn set_border_color(&mut self, color: Color) {
//         if let Some(border) = self.border.as_mut() {
//             border.color = color;
//         }else {
//             self.border = Some(Border{color: color, ..Default::default()})
//         }
//     }
//
//     fn get_border_color(&self) -> Option<Color> {
//         if let Some(border) = self.border.as_ref() {
//             return Some(border.color.clone());
//         }
//         None
//     }
//
//     fn set_border_width(&mut self, border_width: I32Unit) {
//         if let Some(border) = self.border.as_mut() {
//             border.width = border_width;
//         }else {
//             self.border = Some(Border{width: border_width, ..Default::default()})
//         }
//     }
//
//     fn get_border_width(&self) -> Option<I32Unit> {
//         if let Some(border) = self.border.as_ref() {
//             return Some(border.width);
//         }
//         None
//     }
//
//     fn set_border_radius(&mut self, border_radius: Radius) {
//         if let Some(border) = self.border.as_mut() {
//             border.radius = border_radius;
//         }else {
//             self.border = Some(Border{radius: border_radius, ..Default::default()})
//         }
//     }
//
//     fn get_border_radius(&self) -> Option<Radius> {
//         if let Some(border) = self.border.as_ref() {
//             return Some(border.radius);
//         }
//         None
//     }
//
//     fn set_position(&mut self, position: Position) {
//
//     }
//
//     fn get_position(&self) -> Option<Position> {
//         None
//     }
//
//     fn set_weight(&mut self, weight: I32Unit) {
//         self.layout_base.borrow().unwrap().weight = Some(weight);
//     }
//
//     fn get_weight(&self) -> Option<I32Unit> {
//         self.layout_base.weight
//     }
//
//     fn set_gravity(&mut self, gravity: Gravity) {
//         self.layout_base.gravity = Some(gravity);
//     }
//
//     fn get_gravity(&self) -> Option<Gravity> {
//         self.layout_base.gravity
//     }
//
//     fn set_layout_gravity(&mut self, gravity: Gravity) {
//         self.layout_base.layout_gravity = Some(gravity);
//     }
//
//     fn get_layout_gravity(&self) -> Option<&Gravity> {
//         Some(&self.layout_base.borrow()?.layout_gravity.unwrap())
//     }
//
//     fn get_bounds(&self) -> &Bounds {
//         &self.bounds.unwrap()
//     }
//
//     // fn get_global_position(&self) -> &Position {
//     //     &self.real_position.unwrap()
//     // }
//     //
//     // fn get_local_position(&self) -> &Position {
//     //     &self.real_position.unwrap()
//     // }
//     //
//     // fn get_real_size(&self) -> &Size {
//     //     &self.real_size.unwrap()
//     // }
// }

impl Drawable for Widget {
    fn measure(&mut self) -> Size {
        todo!()
    }

    fn layout(&mut self) -> Position {
        todo!()
    }

    fn draw(&mut self) {
        todo!()
    }
}