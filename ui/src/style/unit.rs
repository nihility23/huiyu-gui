use lombok::{Builder, Data};
use util::util::str_util;
use crate::style::unit::Unit::{Dp, Pt, Px, Xh};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum IntType{
    U32(u32),
    I32(i32),
}

impl Default for IntType {
    fn default() -> Self {
        IntType::U32(0)
    }
}

impl IntType {
    pub fn to_float(&self) -> f32 {
        match self {
            IntType::U32(x) => *x as f32,
            IntType::I32(x) => *x as f32,
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            IntType::U32(x) => *x == 0,
            IntType::I32(x) => *x == 0,
        }
    }
    pub fn parse<F>(s: &str) -> IntType{
        IntType::I32(s.parse().unwrap())
    }
}

pub trait IntTypeTrait{
    fn to_float(&self) -> f32;
    fn parse(s: &str) -> IntType;
    fn default()->IntType;
}
impl IntTypeTrait for u32{
    fn to_float(&self) -> f32{
        *self as f32
    }

    fn parse(s: &str) -> IntType {
        IntType::U32(s.parse::<u32>().unwrap())
    }

    fn default() -> IntType {
        IntType::U32(0)
    }
}
impl IntTypeTrait for i32{
    fn to_float(&self) -> f32 {
        *self as f32
    }

    fn parse(s: &str) -> IntType {
        IntType::I32(s.parse::<i32>().unwrap())
    }

    fn default() -> IntType {
        IntType::I32(0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Unit{
    // 像素
    Px(IntType),
    // 绝对长度单位，1pt = 1/72 of 1in印刷页; 浏览器上满足公式： px = pt * DPI / 72; DPI是96情况下，那么实际上 9pt = 9 * 1/72 * 96 = 12px （pt中的inch和dpi中的i相乘约掉了） 1pt = 1.333333px
    Pt(IntType),
    // android上的单位
    Dp(IntType),
    // 框架特有单位,(字体时候代表Pt,桌面应用代表Px,android代表Dp)
    Xh(IntType),
}

impl Default for Unit {
    fn default() -> Self {
        Xh(IntType::default())
    }
}


impl Unit{
    pub fn default<T:IntTypeTrait>()->Unit{
        Xh(T::default())
    }

    pub fn default_i32()->Unit{
        Xh(IntType::I32(0))
    }

    pub fn default_u32()->Unit{
        Xh(IntType::U32(0))
    }
    pub fn str_to_unit<T:IntTypeTrait>(str: &str) -> Result<Unit,String>{
        let trim_str = str.trim();
        if str_util::is_number(trim_str){
            return Ok(Xh(T::parse(trim_str)));
        }
        if trim_str.len()<3{
            return Err("Not a valid unit".to_string())
        }
        let value_str = trim_str[0..trim_str.len()-2].trim();
        if !str_util::is_number(value_str){
            return Err("Not a valid unit".to_string())
        }
        let value = T::parse(value_str);
        let unit_str = trim_str[trim_str.len()-2..].trim();
        match unit_str{
            "px" => Ok(Px(value)),
            "pt" => Ok(Pt(value)),
            "dp" => Ok(Dp(value)),
            "xh" => Ok(Xh(value)),
            _=>Err("Not a valid unit".to_string())
        }
    }

    pub fn is_zero(&self)->bool{
        match self {
            Px(e)=> e.is_zero(),
            Pt(e)=> e.is_zero(),
            Dp(e)=> e.is_zero(),
            Xh(e)=> e.is_zero(),
        }
    }
}

pub fn test_unit(){
    let unit_str = "32px";
    let unit = Unit::str_to_unit::<u32>(unit_str).unwrap();
    println!("{:?}",unit);
    match unit {
        Unit::Px(x) => {
            match x {
                IntType::U32(x) => {println!("u32 = {}",x)},
                IntType::I32(x) => {println!("i32 = {}", x);}
            }
        }
        _ => println!("{:?}",unit)
    }
}