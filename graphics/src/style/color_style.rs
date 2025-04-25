use crate::style::color::Color;
use crate::style::gradient::Gradient;

#[derive(Default,Debug,Clone)]
pub enum ColorStyle{
    #[default]
    None,
    Color(Color),
    Gradient(Gradient)
}