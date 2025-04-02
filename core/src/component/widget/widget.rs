// use crate::common::layout::{Layout, Component, Bounds, LayoutBase};
//
// trait WidgetBase : LayoutBase{
//
// }
// pub struct Widget {
//     // 用户直接配置
//     layout_base: Layout,
//     parent: Option<Box<Component>>,
//     children: Option<Vec<Component>>,
//
//     // 布局后的实际定位信息，相对坐标/绝对坐标
//     real_relative_bounds:Bounds,
//     real_absolute_bounds:Bounds,
//     // 布局后需要剪切的区域
//     clip_relative_bounds:Bounds,
//     clip_absolute_bounds:Bounds,
// }
//
// impl LayoutBase for Widget {
//     fn calc_layout_bounds(&mut self) -> Bounds {
//         self.real_absolute_bounds
//     }
//
// }
//
// impl Widget {
//     fn get_real_base_pos(&self) -> (f32, f32) {
//         (0.0, 0.0)
//     }
// }