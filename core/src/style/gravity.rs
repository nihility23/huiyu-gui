
#[derive(Default,Copy, Clone)]
pub enum Gravity{
    #[default]
    Left,
    Right,
    Center,
    CenterVertical,
    CenterHorizontal,
    Top,
    Bottom,
}