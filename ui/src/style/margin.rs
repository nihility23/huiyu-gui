use crate::style::unit::I32Unit;

#[derive(Default,Clone,Copy,Debug)]
pub struct Margin{
    pub left:I32Unit,
    pub right:I32Unit,
    pub top:I32Unit,
    pub bottom:I32Unit,
}