
#[derive(Default,Copy, Clone,Debug)]
pub enum Gravity{
    #[default]
    Left,
    Right,
    Center,
    CenterVertical,
    CenterHorizontal,
    Top,
    Bottom,
    None
}

impl From<&str> for Gravity{
    fn from(value: &str) -> Self {
        match value {
            "left" => Self::Left,
            "right" => Self::Right,
            "center" => Self::Center,
            "center_vertical" => Self::CenterVertical,
            "center_horizontal" => Self::CenterHorizontal,
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            _ => Self::None,
        }
    }
}