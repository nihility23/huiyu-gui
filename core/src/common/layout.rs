/***
    布局相关的枚举/类
    尺寸和位置
 */
use crate::common::layout::StyleSizeUnit::Px;
use crate::widget::widget::Widget;
use crate::window::window::Window;


/***
    渲染树根据该接口进行递归调用获取实际布局尺寸
 */
pub trait LayoutBase{
    // 计算布局大小
    fn calc_layout_bounds(&mut self)->Bounds;
}


#[derive(Default,Clone,Copy)]
pub struct Bounds{
    pub x:f32,
    pub y:f32,
    pub width:f32,
    pub height:f32,
}
pub enum Component{
    Widget(Widget),
    Layout(Layout),
}
#[derive(Default)]
pub enum Orientation{
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Default)]
pub enum Gravity{
    #[default]
    Left,
    Right,
    Center,
    CenterVertical,
    CenterHorizontal,
    Top,
    Bottom,
}

#[derive(Default)]
pub enum LayoutSize{
    #[default]
    MatchParent,
    WrapContent,
    Value(StyleSizeUnit),
}

pub enum StyleSizeUnit{
    // 像素
    Px(i32),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(i32),
    // 相对长度单位。相对于视口*宽度的 1%
    Vw(i32),
    // 相对长度单位。相对于视口*高度的 1%
    Vh(i32),
}

impl Default for StyleSizeUnit {
    fn default() -> Self {
        Px(0)
    }
}

impl StyleSizeUnit{
    pub fn get_value(&self,win: &Window) -> i32{
        match self {
            StyleSizeUnit::Px(x) => *x,
            StyleSizeUnit::Pt(x) => *x,
            StyleSizeUnit::Vw(x) => (*x)*win.width,
            StyleSizeUnit::Vh(x) => (*x)*win.height,
        }
    }
}

#[derive(Default)]
pub struct Layout{
    pub width: LayoutSize,
    pub height: LayoutSize,
    pub padding_left: StyleSizeUnit,
    pub padding_right: StyleSizeUnit,
    pub padding_top: StyleSizeUnit,
    pub padding_bottom: StyleSizeUnit,
    pub margin_left: StyleSizeUnit,
    pub margin_right: StyleSizeUnit,
    pub margin_top: StyleSizeUnit,
    pub margin_bottom: StyleSizeUnit,
    pub gravity: Gravity,
    pub layout_gravity: Gravity,
}

impl Layout{
    pub fn new () -> Self {
        Self::default()
    }
}