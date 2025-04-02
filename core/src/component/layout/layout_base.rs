// use std::alloc::Layout;
// use crate::common::layout::*;
// use crate::component::widget::widget::Widget;

use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::padding::Padding;
use crate::style::size::Size;

pub enum Layout{
    LinearLayout(),
}

pub struct LayoutBase{
    pub size: Size,
    pub padding: Padding,
    pub margin: Margin,
    pub gravity: Gravity,
    pub layout_gravity: Gravity,
}
//
// pub struct LinearLayout{
//     pub layout: Layout,
//     pub orientation: Orientation,
//     pub components: Vec<Component>
// }
//

//
// pub struct AbsoluteLayout {
//     pub layout: Layout,
// }
//
