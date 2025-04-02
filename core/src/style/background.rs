
/***
    背景
 */
use crate::graphics::image::Image;
use crate::style::color::Color;
use crate::style::gradient::Gradient;

pub enum Background{
    Color(Color),
    Gradient(Gradient),
    Image(Image),
}