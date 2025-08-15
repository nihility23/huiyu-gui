
/***
    背景
 */
use crate::style::color::Color;
use crate::style::gradient::Gradient;

#[derive(Default,Debug,Clone,Debug)]
pub struct  Background{
    pub color: Option<Color>,
    pub gradient: Option<Gradient>,
    pub image_url: Option<String>,
}

impl From<&str> for Background {
    fn from(s: &str) -> Background {



    }
}