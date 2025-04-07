use crate::window::window::Window;

#[derive(Default,Copy, Clone)]
pub struct Size{
    pub width: SizeUnit,
    pub height: SizeUnit,
}

#[derive(Copy, Clone)]
pub enum SizeUnit{
    // 像素
    Px(i32),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(i32),
    // 相对长度单位。相对于视口*宽度的 1%
    Vw(i32),
    // 相对长度单位。相对于视口*高度的 1%
    Vh(i32),
}

impl Default for SizeUnit {
    fn default() -> Self {
        SizeUnit::Px(0)
    }
}

impl SizeUnit{
    pub fn get_value(&self,win: &Window) -> i32{
        match self {
            SizeUnit::Px(x) => *x,
            SizeUnit::Pt(x) => *x,
            SizeUnit::Vw(x) => (*x)*win.get_width(),
            SizeUnit::Vh(x) => (*x)*win.get_height(),
        }
    }
}