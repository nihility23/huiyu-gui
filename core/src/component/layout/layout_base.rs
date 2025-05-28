use graphics::style::bounds::Bounds;
use graphics::style::gravity::Gravity;
use graphics::style::margin::Margin;
use graphics::style::padding::Padding;
use graphics::style::size::Size;
use crate::component::layout::absolute_layout::AbsoluteLayout;
use crate::component::layout::grid_layout::GridLayout;
use crate::component::layout::linear_layout::LinearLayout;
use crate::component::layout::relative_layout::RelativeLayout;


pub enum Layout{
    LinearLayout(LinearLayout),
    RelativeLayout(RelativeLayout),
    GridLayout(GridLayout),
    AbsoluteLayout(AbsoluteLayout),
}

#[derive(Default)]
pub struct LayoutBase{
    pub size: Option<Size>,
    pub padding: Option<Padding>,
    pub margin: Option<Margin>,
    pub gravity: Option<Gravity>,
    pub layout_gravity: Option<Gravity>,
    pub weight: Option<i32>,
    pub min_size: Option<Size>,
    pub max_size: Option<Size>,
}

pub trait LayoutTrait{
    fn computeBounds(base_bounds: Bounds)->Bounds;
}
