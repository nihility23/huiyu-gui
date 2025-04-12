use crate::style::color::Color;
use crate::style::gradient::Gradient;

pub enum ColorStyle{
    Color(Color),
    Gradient(Gradient)
}
