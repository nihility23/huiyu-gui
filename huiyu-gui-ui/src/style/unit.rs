//! 单位模块
//! 
/// 定义 UI 框架使用的各种长度单位类型，
/// 支持像素、点、设备独立像素等多种单位，
/// 并提供单位转换和解析功能。

use crate::style::unit::Unit::{Dp, Hx, Pt, Px, Xh};
use huiyu_gui_common::util::str_util;

/// 单位枚举
/// 
/// 定义框架支持的所有长度单位类型，
/// 不同单位会根据 DPI 进行自动转换。
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Unit{
    // 像素
    /// 像素单位（绝对值）
    Px(i32),
    // 绝对长度单位，1pt = 1/72 of 1in印刷页; 浏览器上满足公式： px = pt * DPI / 72; DPI是96情况下，那么实际上 9pt = 9 * 1/72 * 96 = 12px （pt中的inch和dpi中的i相乘约掉了） 1pt = 1.333333px
    /// 点单位（印刷行业标准）
    Pt(i32),
    // android上的单位
    /// 设备独立像素（Android 平台）
    Dp(i32),
    // 框架特有单位,(字体时候代表Pt,桌面应用代表Px,android代表Dp)
    /// 框架自适应单位（根据上下文自动选择）
    Xh(i32),
    // DPI相关单位，根据DPI缩放，保证不同分辨率下大小一致
    // 公式: px = hx * dpi / 96 (96是标准DPI)
    /// 高 DPI 缩放单位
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
