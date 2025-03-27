/***
    布局相关的枚举/类
    尺寸和位置
 */
use crate::widget::widget::Widget;

pub struct Layout{

}
pub enum VisualComponent{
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

#[derive(Default)]
pub enum StyleSizeUnit{
    // 像素
    #[default]
    Px(i32),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(i32),
    // 相对长度单位。相对于视口*宽度的 1%
    Vw(i32),
    // 相对长度单位。相对于视口*高度的 1%
    Vh(i32),
}

#[derive(Default)]
pub struct LayoutBase{
    pub width: LayoutSize,
    pub height: LayoutSize,
    pub padding: StyleSizeUnit,
    pub margin: StyleSizeUnit,
    pub gravity: Gravity,
    pub layout_gravity: Gravity,
}

impl LayoutBase{
    pub fn new () -> Self {
        Self::default()
    }
}