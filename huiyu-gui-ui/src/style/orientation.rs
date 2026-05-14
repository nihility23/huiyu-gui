use std::default::Default;

#[derive(Default,Debug,Clone,PartialEq)]
pub enum Orientation{
    #[default]
    Horizontal,
    Vertical,
    None
}

impl From<&str> for Orientation{
    fn from(value: &str) -> Self {
        match value {
            "Horizontal" => Self::Horizontal,
            "vertical" => Self::Vertical,
            _ => Self::None
        }
    }
}