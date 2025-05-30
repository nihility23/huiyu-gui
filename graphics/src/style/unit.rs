

#[derive(Debug, Copy, Clone)]
pub enum Unit<T>{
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

impl Unit<i32> {
    pub fn is_zero(self) -> bool {
        match self {
            Unit::Px(x) => x == 0,
            Unit::Pt(x) => x == 0,
            Unit::Dp(x) => x == 0,
        }
    }

    pub fn to_f32(self) -> f32 {
        match self {
            Unit::Px(x) => x as f32,
            Unit::Pt(x) => x as f32,
            Unit::Dp(x) => x as f32,
        }
    }
}

impl Unit<u32> {
    pub fn is_zero(self) -> bool {
        match self {
            Unit::Px(x) => x == 0,
            Unit::Pt(x) => x == 0,
            Unit::Dp(x) => x == 0,
        }
    }

    pub fn to_f32(self) -> f32 {
        match self {
            Unit::Px(x) => x as f32,
            Unit::Pt(x) => x as f32,
            Unit::Dp(x) => x as f32,
        }
    }
}