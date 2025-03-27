use winit::platform::windows::Color;

pub struct LayoutBase{
    width: LayoutSize,
    height: LayoutSize,
    color: Color,
    padding: SizeUnit,
    margin: SizeUnit,
    gravity: Gravity,
    layout_gravity: Gravity,
}

pub struct LinearLayout{
    layout_base: LayoutBase,
    orientation: Orientation,
}

pub enum LayoutSize{
    MatchParent,
    WrapContent,
    Value(SizeUnit),
}

pub enum SizeUnit{
    // 像素
    Px(f32),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(f32),
    // 相对长度单位。相对于视口*宽度的 1%
    Vw(f32),
    // 相对长度单位。相对于视口*高度的 1%
    Vh(f32),
}
pub enum Orientation{
    Horizontal,
    Vertical,
}

pub enum Gravity{
    Left,
    Right,
    Center,
    CenterVertical,
    CenterHorizontal,
    Top,
    Bottom,
}