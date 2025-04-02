
use crate::component::layout::absolute_layout::AbsoluteLayout;
use crate::component::layout::grid_layout::GridLayout;
use crate::component::layout::linear_layout::LinearLayout;
use crate::component::layout::relative_layout::RelativeLayout;
use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::padding::Padding;
use crate::style::size::Size;

pub enum Layout{
    LinearLayout(LinearLayout),
    RelativeLayout(RelativeLayout),
    GridLayout(GridLayout),
    AbsoluteLayout(AbsoluteLayout),
}

#[derive(Default)]
pub struct LayoutBase{
    pub size: Size,
    pub padding: Padding,
    pub margin: Margin,
    pub gravity: Gravity,
    pub layout_gravity: Gravity,
    pub weight: i32
}
