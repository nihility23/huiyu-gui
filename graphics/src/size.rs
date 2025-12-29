use serde::Serialize;

#[derive(Debug,Serialize,Clone,PartialEq,Copy)]
pub struct Size{
    pub width: i32,
    pub height: i32,
}