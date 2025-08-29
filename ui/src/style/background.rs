
/***
    背景
 */
use crate::style::color::Color;
use crate::style::gradient::Gradient;

#[derive(Debug,Clone,PartialEq)]
pub enum Background{
    color(Color),
    gradient(Gradient),
    image_url(String),
}

impl From<&str> for Background {
    fn from(s: &str) -> Background {
        // if Color::is_color(s.trim()) {
        //     return
        // }
        Background::color(Color::default())
    }
}

impl Default for Background {
    fn default() -> Background {
        Background::color(Color::default())
    }
}