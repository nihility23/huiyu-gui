use crate::style::unit::U32Unit;

#[derive(Default,Clone,Copy,Debug)]
pub struct Padding{
    pub left:U32Unit,
    pub right:U32Unit,
    pub top:U32Unit,
    pub bottom:U32Unit,
}