use num_traits::Zero;

trait AllowedNum {
    fn is_zero(self) -> bool;
    fn to_f32(self) -> f32;
}
impl AllowedNum for i32 {
    fn is_zero(self) -> bool {
        self == 0
    }

    fn to_f32(self) -> f32 {
        self as f32
    }
}
impl AllowedNum for u32 {
    fn is_zero(self) -> bool {
        self == 0
    }

    fn to_f32(self) -> f32 {
        self as f32
    }
}


#[derive(Debug, Copy, Clone)]
pub enum Unit<T: AllowedNum >{
    // 像素
    Px(T),
    // 绝对长度单位，1pt = 1/72 of 1in
    Pt(T),
    // android上的单位
    Dp(T)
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
impl <T: AllowedNum>Unit<T> {
    pub fn is_zero(self) -> bool {
        match self {
            Unit::Px(x) => x.is_zero(),
            Unit::Pt(x) => x.is_zero(),
            Unit::Dp(x) => x.is_zero(),
        }
    }

    pub fn to_f32(self) -> f32 {
        match self {
            Unit::Px(x) => x.to_f32(),
            Unit::Pt(x) => x.to_f32(),
            Unit::Dp(x) => x.to_f32(),
        }
    }
}