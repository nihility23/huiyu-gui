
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
}