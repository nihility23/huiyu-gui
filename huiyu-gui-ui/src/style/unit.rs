use crate::style::unit::Unit::{Dp, Hx, Pt, Px, Xh};
use huiyu_gui_common::util::str_util;

// #[derive(Debug, PartialEq, Clone, Copy)]
// pub enum IntType{
//     U32(u32),
//     I32(i32),
// }
// 
// impl Default for IntType {
//     fn default() -> Self {
//         IntType::I32(0)
//     }
// }
// 
// impl From<i32> for IntType {
//     fn from(value: i32) -> Self {
//         IntType::I32(value)
//     }
// }
// 
// impl From<u32> for IntType {
//     fn from(value: u32) -> Self {
//         IntType::U32(value)
//     }
// }
// 
// impl IntType {
//     pub fn to_float(&self) -> f32 {
//         match self {
//             IntType::U32(x) => *x as f32,
//             IntType::I32(x) => *x as f32,
//         }
//     }
// 
//     pub fn is_zero(&self) -> bool {
//         match self {
//             IntType::U32(x) => *x == 0,
//             IntType::I32(x) => *x == 0,
//         }
//     }
// }
// 
// pub trait IntTypeTrait{
//     fn to_float(&self) -> f32;
//     fn parse(s: &str) -> IntType;
//     fn default()->IntType;
// }
// impl IntTypeTrait for u32{
//     fn to_float(&self) -> f32{
//         *self as f32
//     }
// 
//     fn parse(s: &str) -> IntType {
//         IntType::U32(s.parse::<u32>().unwrap())
//     }
// 
//     fn default() -> IntType {
//         IntType::U32(0)
//     }
// }
// impl IntTypeTrait for i32{
//     fn to_float(&self) -> f32 {
//         *self as f32
//     }
// 
//     fn parse(s: &str) -> IntType {
//         IntType::I32(s.parse::<i32>().unwrap())
//     }
// 
//     fn default() -> IntType {
//         IntType::I32(0)
//     }
// }

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Unit{
    // 像素
    Px(i32),
    // 绝对长度单位，1pt = 1/72 of 1in印刷页; 浏览器上满足公式： px = pt * DPI / 72; DPI是96情况下，那么实际上 9pt = 9 * 1/72 * 96 = 12px （pt中的inch和dpi中的i相乘约掉了） 1pt = 1.333333px
    Pt(i32),
    // android上的单位
    Dp(i32),
    // 框架特有单位,(字体时候代表Pt,桌面应用代表Px,android代表Dp)
    Xh(i32),
    // DPI相关单位，根据DPI缩放，保证不同分辨率下大小一致
    // 公式: px = hx * dpi / 96 (96是标准DPI)
    Hx(i32),
}

impl Default for Unit {
    fn default() -> Self {
        Xh(0)
    }
}


impl Unit{
    pub fn str_to_unit(str: &str) -> Result<Unit,String>{
        let trim_str = str.trim();
        if str_util::is_number(trim_str){
            return Ok(Xh(trim_str.parse::<i32>().unwrap()));
        }
        if trim_str.len()<3{
            return Err("Not a valid unit".to_string())
        }
        let value_str = trim_str[0..trim_str.len()-2].trim();
        if !str_util::is_number(value_str){
            return Err("Not a valid unit".to_string())
        }
        let value = value_str.parse::<i32>().unwrap();
        let unit_str = trim_str[trim_str.len()-2..].trim();
        match unit_str{
            "px" => Ok(Px(value)),
            "pt" => Ok(Pt(value)),
            "dp" => Ok(Dp(value)),
            "xh" => Ok(Xh(value)),
            "hx" => Ok(Hx(value)),
            _=>Err("Not a valid unit".to_string())
        }
    }

    pub fn is_zero(&self)->bool{
        match self {
            Px(e)=> *e == 0,
            Pt(e)=> *e == 0,
            Dp(e)=> *e == 0,
            Xh(e)=> *e == 0,
            Hx(e)=> *e == 0,
        }
    }

    pub fn to_f32(&self)->f32{
        match self {
            Px(v) => *v as f32,
            Pt(v) => *v as f32,
            Dp(v) => *v as f32,
            Xh(v) => *v as f32,
            Hx(v) => *v as f32,
        }
    }

    pub fn to_px(&self, dpi: f32) -> i32 {
        match self {
            Px(v) => *v,
            Pt(v) => (*v as f32 * dpi / 72.0) as i32,
            Dp(v) => (*v as f32 * dpi / 160.0) as i32,
            Xh(v) => *v,
            Hx(v) => (*v as f32 * dpi / 96.0) as i32,
        }
    }

    pub fn to_px_f32(&self, dpi: f32) -> f32 {
        match self {
            Px(v) => *v as f32,
            Pt(v) => *v as f32 * dpi / 72.0,
            Dp(v) => *v as f32 * dpi / 160.0,
            Xh(v) => *v as f32,
            Hx(v) => *v as f32 * dpi / 96.0,
        }
    }
}
