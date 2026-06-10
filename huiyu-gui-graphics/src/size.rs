use serde::Serialize;

/// 二维尺寸，用于描述宽度和高度
#[derive(Debug,Serialize,Clone,PartialEq,Copy)]
pub struct Size{
    /// 宽度
    pub width: i32,
    /// 高度
    pub height: i32,
}