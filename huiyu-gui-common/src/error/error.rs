//! # 错误类型定义
//!
//! 定义 GUI 框架中使用的各类错误变体，包括 UI 错误、解析错误和未知错误。

use crate::error::error::Error::UiError;
use crate::error::error::Error::ParseError;
use crate::error::error::Error::UnKnowError;

/// 框架统一错误枚举，表示运行时可能出现的各类错误
pub enum Error{
    /// UI 相关的错误，携带错误描述信息
    UiError(String),
    /// 解析错误，携带文件名和行号信息
    ParseError(String,i32),


    /// 未知的错误类型，携带错误描述信息
    UnKnowError(String),
}


impl Error{
    /// 获取错误的可读消息字符串
    ///
    /// 根据不同的错误变体返回格式化的错误描述信息
    pub fn error_msg(&self)->String{
        let res ;
        match self{
            UiError(msg)=>{res = msg.to_string();}
            ParseError(file_name,line_number)=>{res = format!("Parse Error: {} at line {}:{}",file_name,line_number,file_name);}
            UnKnowError(msg)=>{res = msg.to_string();}
        }
        res.to_string()
    }
}
