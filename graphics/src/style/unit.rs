

#[derive(Debug, Copy, Clone)]
pub enum Unit<T>{
    // 像素
    Px(T),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(T),
    // 相对长度单位。相对于视口*宽度的 1%
    Vw(T),
    // 相对长度单位。相对于视口*高度的 1%
    Vh(T),
}

impl Default for Unit<i32> {
    fn default() -> Self {
        Unit::Px(0)
    }
}

impl Default for Unit<u32> {
    fn default() -> Self {
        Unit::Px(0)
    }
}

pub type I32Unit = Unit<i32>;
pub type U32Unit = Unit<u32>;

impl Unit<i32> {
    pub fn is_zero(self) -> bool {
        match self {
            Unit::Px(x) => x == 0,
            Unit::Pt(x) => x == 0,
            Unit::Vw(x) => x == 0,
            Unit::Vh(x) => x == 0,
        }
    }
}

impl Unit<u32> {
    pub fn is_zero(self) -> bool {
        match self {
            Unit::Px(x) => x == 0,
            Unit::Pt(x) => x == 0,
            Unit::Vw(x) => x == 0,
            Unit::Vh(x) => x == 0,
        }
    }
}