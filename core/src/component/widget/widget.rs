use crate::component::layout::layout_base::LayoutBase;
use crate::graphics::image::Image;
use crate::style::background::Background;
use crate::style::border::Border;
use crate::style::bounds::Bounds;
use crate::style::color::Color;
use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::padding::Padding;
use crate::style::position::Position;
use crate::style::size::{Size, SizeUnit};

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

    fn get_size(&self) -> &Size;

    fn get_width(&self) -> SizeUnit;

    fn set_width(&mut self, width: SizeUnit);

    fn set_height(&mut self, height: SizeUnit);

    fn get_height(&self) -> SizeUnit;

    // 内边距
    fn set_padding(&mut self, padding:Padding);

    fn get_padding(&self) -> &Padding;

    fn set_padding_left(&mut self, padding_left: i32);
    
    fn set_padding_right(&mut self, padding_left: i32);
    
    fn set_padding_up(&mut self, padding_left: i32);
    
    fn set_padding_bottom(&mut self, padding_left: i32);

    fn get_padding_left(&self)->i32;

    fn get_padding_right(&self)->i32;

    fn get_padding_up(&self)->i32;

    fn get_padding_bottom(&self)->i32;

    // 外边距
    fn set_margin(&mut self, margin:Margin);

    fn get_margin(&self) -> &Margin;

    fn set_margin_left(&mut self, margin_left:i32);
    fn get_margin_left(&self)->i32;

    fn set_margin_right(&mut self, margin_left:i32);
    fn get_margin_right(&self)->i32;

    fn set_margin_top(&mut self, margin_left:i32);
    fn get_margin_top(&self)->i32;

    fn set_margin_bottom(&mut self, margin_left:i32);
    fn get_margin_bottom(&self)->i32;


    // 背景
    fn set_background_color(&mut self, color: Color);

    fn get_background_color(&self) -> &Color;

    fn set_background_image(&mut self, image: Image);

    fn get_background_image(&self) -> &Image;

    // 边框
    fn set_border(&mut self, border:Border);

    fn get_border(&self) -> &Border;

    fn set_border_color(&mut self, color: Color);

    fn get_border_color(&self) -> &Color;

    fn set_border_width(&mut self, border_width: i32);

    fn get_border_width(&self) -> i32;

    fn set_border_radius(&mut self, border_radius: i32);

    fn get_border_radius(&self) -> i32;

    // 位置
    fn set_position(&mut self, position:Position);

    fn get_position(&self) -> Position;

    // 权重
    fn set_weight(&mut self, weight:i32);

    fn get_weight(&self) -> i32;

    // 重力
    fn set_gravity(&mut self, gravity:Gravity);

    fn get_gravity(&self) -> Gravity;

    // 相对于父重力
    fn set_layout_gravity(&mut self, gravity:Gravity);

    fn get_layout_gravity(&self) -> Gravity;

    // 经过绘图三部曲算出来的区域
    fn get_bounds(&self) -> Bounds;

    fn get_global_position(&self) -> Position;

    fn get_local_position(&self)->Position;

    fn get_real_size(&self)->Size;

    fn get_parent()->Option<Self>;

    fn get_children(&self)->Vec<Self>;
}

pub struct Widget {
    id: i64,
    // 用户直接配置
    layout_base: LayoutBase,
    parent: Option<Box<dyn WidgetBase>>,
    children: Option<Vec<dyn WidgetBase>>,
    bounds: Bounds,
    background: Background,
}

impl WidgetBase for Widget {
    fn set_id(&mut self, id: i64) {
        self.id = id;
    }

    fn get_id(&self) -> i64 {
        self.id
    }

    fn set_size(&mut self, size: Size) {
        self.layout_base.size = size;
    }

    fn get_size(&self) -> &Size {
        &self.layout_base.size
    }

    fn get_width(&self) -> SizeUnit {
        self.layout_base.size.width
    }

    fn set_width(&mut self, width: SizeUnit) {
        self.layout_base.size.width = width;
    }

    fn set_height(&mut self, height: SizeUnit) {
        self.layout_base.size.height = height;
    }

    fn get_height(&self) -> SizeUnit {
        self.layout_base.size.height
    }

    fn set_padding(&mut self, padding: Padding) {
        todo!()
    }

    fn get_padding(&self) -> &Padding {
        todo!()
    }

    fn set_padding_left(&mut self, padding_left: i32) {
        todo!()
    }

    fn set_padding_right(&mut self, padding_left: i32) {
        todo!()
    }

    fn set_padding_up(&mut self, padding_left: i32) {
        todo!()
    }

    fn set_padding_bottom(&mut self, padding_left: i32) {
        todo!()
    }

    fn get_padding_left(&self) -> i32 {
        todo!()
    }

    fn get_padding_right(&self) -> i32 {
        todo!()
    }

    fn get_padding_up(&self) -> i32 {
        todo!()
    }

    fn get_padding_bottom(&self) -> i32 {
        todo!()
    }

    fn set_margin(&mut self, margin: Margin) {
        todo!()
    }

    fn get_margin(&self) -> &Margin {
        todo!()
    }

    fn set_margin_left(&mut self, margin_left: i32) {
        todo!()
    }

    fn get_margin_left(&self) -> i32 {
        todo!()
    }

    fn set_margin_right(&mut self, margin_left: i32) {
        todo!()
    }

    fn get_margin_right(&self) -> i32 {
        todo!()
    }

    fn set_margin_top(&mut self, margin_left: i32) {
        todo!()
    }

    fn get_margin_top(&self) -> i32 {
        todo!()
    }

    fn set_margin_bottom(&mut self, margin_left: i32) {
        todo!()
    }

    fn get_margin_bottom(&self) -> i32 {
        todo!()
    }

    fn set_background_color(&mut self, color: Color) {
        todo!()
    }

    fn get_background_color(&self) -> &Color {
        todo!()
    }

    fn set_background_image(&mut self, image: Image) {
        todo!()
    }

    fn get_background_image(&self) -> &Image {
        todo!()
    }

    fn set_border(&mut self, border: Border) {
        todo!()
    }

    fn get_border(&self) -> &Border {
        todo!()
    }

    fn set_border_color(&mut self, color: Color) {
        todo!()
    }

    fn get_border_color(&self) -> &Color {
        todo!()
    }

    fn set_border_width(&mut self, border_width: i32) {
        todo!()
    }

    fn get_border_width(&self) -> i32 {
        todo!()
    }

    fn set_border_radius(&mut self, border_radius: i32) {
        todo!()
    }

    fn get_border_radius(&self) -> i32 {
        todo!()
    }

    fn set_position(&mut self, position: Position) {
        todo!()
    }

    fn get_position(&self) -> Position {
        todo!()
    }

    fn set_weight(&mut self, weight: i32) {
        todo!()
    }

    fn get_weight(&self) -> i32 {
        todo!()
    }

    fn set_gravity(&mut self, gravity: Gravity) {
        todo!()
    }

    fn get_gravity(&self) -> Gravity {
        todo!()
    }

    fn set_layout_gravity(&mut self, gravity: Gravity) {
        todo!()
    }

    fn get_layout_gravity(&self) -> Gravity {
        todo!()
    }

    fn get_bounds(&self) -> Bounds {
        todo!()
    }

    fn get_global_position(&self) -> Position {
        todo!()
    }

    fn get_local_position(&self) -> Position {
        todo!()
    }

    fn get_real_size(&self) -> Size {
        todo!()
    }

    fn get_parent() -> Option<Self> {
        todo!()
    }

    fn get_children(&self) -> Vec<Self> {
        todo!()
    }
}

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