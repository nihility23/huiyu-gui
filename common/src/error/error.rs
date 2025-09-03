use crate::error::error::Error::UiError;
use crate::error::error::Error::ParseError;
use crate::error::error::Error::UnKnowError;

pub enum Error{
    UiError(String),
    ParseError(String,i32),


    UnKnowError(String),
}


impl Error{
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
