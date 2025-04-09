
/***
    背景
 */
use render::graphics::image::Image;
use crate::style::color::Color;
use crate::style::gradient::Gradient;

#[derive(Default)]
pub struct  Background{
    pub color: Option<Color>,
    pub gradient: Option<Gradient>,
    pub image: Option<Image>,
}
