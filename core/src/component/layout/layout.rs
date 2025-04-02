// use std::alloc::Layout;
// use crate::common::layout::*;
// use crate::component::widget::widget::Widget;

pub struct Layout{

}
//
// pub struct LinearLayout{
//     pub layout: Layout,
//     pub orientation: Orientation,
//     pub components: Vec<Component>
// }
//
// pub struct GridLayout{
//     pub layout: Layout,
// }
//
// pub struct AbsoluteLayout {
//     pub layout: Layout,
// }
//
// impl LinearLayout{
//     pub fn new() -> LinearLayout{
//         LinearLayout{
//             orientation: Orientation::Horizontal,
//             components : Vec::new(),
//             layout: Default::default(),
//         }
//     }
//
//     pub fn new_vertical_layout() -> LinearLayout{
//         LinearLayout{
//             orientation: Orientation::Vertical,
//             components : Vec::new(),
//             layout: Default::default(),
//         }
//     }
//
//     pub fn new_horizontal_layout() -> LinearLayout{
//         LinearLayout{
//             orientation: Orientation::Vertical,
//             components : Vec::new(),
//             layout: Default::default(),
//         }
//     }
//
//     pub fn set_orientation(&mut self, orientation: Orientation){
//         self.orientation = orientation;
//     }
//
//     pub fn set_layout(&mut self, layout: Layout){
//         self.layout = layout;
//     }
//
//     pub fn add_widget(&mut self, widget: Widget){
//         self.components.push(Component::Widget(widget));
//     }
//     pub fn add_layout(&mut self, layout: Layout){
//         self.components.push(Component::Layout(layout));
//     }
// }