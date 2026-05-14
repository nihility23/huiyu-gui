use std::str::FromStr;
use crate::style::unit::Unit::*;

trait AllowedNum {
    fn is_zero(&self) -> bool;
    fn to_f32(&self) -> f32;

    fn parse(str: &str) -> Self where Self: Sized;
}
impl AllowedNum for i32 {
    fn is_zero(&self) -> bool {
        *self == 0
    }

    fn to_f32(&self) -> f32 {
        *self as f32
    }

    fn parse(str: &str) -> Self {
        i32::from_str(str).unwrap()
    }

}
impl AllowedNum for u32 {
    fn is_zero(&self) -> bool {
        *self == 0
    }

    fn to_f32(&self) -> f32 {
        *self as f32
    }

    fn parse(str: &str) -> Self {
        u32::from_str(str).unwrap()
    }
}


#[derive(Debug, Copy, Clone)]
pub enum Unit<T: AllowedNum >{
    // 像素
    Px(T),
    // 绝对长度单位，1pt = 1/72 of 1in印刷页; 浏览器上满足公式： px = pt * DPI / 72; DPI是96情况下，那么实际上 9pt = 9 * 1/72 * 96 = 12px （pt中的inch和dpi中的i相乘约掉了） 1pt = 1.333333px
    Pt(T),
    // android上的单位
    Dp(T),
    // 框架特有单位,(字体时候代表Pt,桌面应用代表Px,android代表Dp)
    Xh(T),
}



impl Default for Unit<i32> {
    fn default() -> Self {
        Unit::Xh(0)
    }
}

impl Default for Unit<u32> {
    fn default() -> Self {
        Unit::Xh(0)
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
            Unit::Xh(x) => x.is_zero(),
        }
    }

    pub fn to_f32(self) -> f32 {
        match self {
            Unit::Px(x) => x.to_f32(),
            Unit::Pt(x) => x.to_f32(),
            Unit::Dp(x) => x.to_f32(),
            Unit::Xh(x) => x.to_f32(),
        }
    }
}

impl U32Unit {
    pub fn str_to_u32_unit(str: &str) -> Result<Unit<u32>,String>{
        Unit::str_to_unit(str)
    }
}

impl I32Unit {
    pub fn str_to_i32_unit(str: &str) -> Result<Unit<i32>,String>{
        Unit::str_to_unit(str)
    }
}

impl Unit<dyn AllowedNum>{
    pub fn str_to_unit(str: &str) -> Result<dyn AllowedNum,String>{
        let trim_str = str.trim();
        if util::util::str_util::is_number(trim_str){
            return Ok(Xh(AllowedNum::parse(trim_str)));
        }
        if trim_str.len()<3{
            return Err("Not a valid unit".to_string())
        }
        let value_str = trim_str[0..trim_str.len()-2].trim();
        if !util::util::str_util::is_number(value_str){
            return Err("Not a valid unit".to_string())
        }
        let value = AllowedNum::parse(trim_str);
        let unit_str = trim_str[trim_str.len()-2..].trim();
        match unit_str{
            "px" => Ok(Px(value)),
            "pt" => Ok(Pt(value)),
            "dp" => Ok(Dp(value)),
            "xh" => Ok(Xh(value)),
            _=>Err("Not a valid i32 unit".to_string())
        }
    }
}