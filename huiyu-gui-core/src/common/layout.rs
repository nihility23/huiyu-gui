// /***
//     布局相关的枚举/类
//     尺寸和位置
//  */
// use crate::component::widget::widget::Widget;
//
//
// /***
//     渲染树根据该接口进行递归调用获取实际布局尺寸
//  */
// pub trait LayoutBase{
//     // 计算布局大小
//     fn calc_layout_bounds(&mut self)->Bounds;
// }
//
//
// #[derive(Default,Clone,Copy)]
// pub struct Bounds{
//     pub x:f32,
//     pub y:f32,
//     pub width:f32,
//     pub height:f32,
// }
// pub enum Component{
//     // Widget(Widget),
//     Layout(Layout),
// }

//

//
// #[derive(Default)]
// pub enum LayoutSize{
//     #[default]
//     MatchParent,
//     WrapContent,
//     // Value(SizeUnit),
// }
//
//
//
//
//
//
// #[derive(Default)]
// pub struct Layout{
//     pub size:LayoutSize,
//     pub padding: Padding,
//     pub margin: Margin,
//     pub gravity: Gravity,
//     pub layout_gravity: Gravity,
// }
//
// impl Layout{
//     pub fn new () -> Self {
//         Self::default()
//     }
// }