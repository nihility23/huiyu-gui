use huiyu_gui_ui::style::bounds::Bounds;
use huiyu_gui_ui::style::gravity::Gravity;
use huiyu_gui_ui::style::margin::Margin;
use huiyu_gui_ui::style::padding::Padding;
use huiyu_gui_ui::style::size::Size;
use crate::component::layout::absolute_layout::AbsoluteLayout;
use crate::component::layout::constraint_layout::ConstraintLayout;
use crate::component::layout::grid_layout::GridLayout;
use crate::component::layout::linear_layout::LinearLayout;
use crate::component::layout::relative_layout::RelativeLayout;
use crate::component::widget::widget::WidgetBase;

pub enum Layout{
    LinearLayout(LinearLayout),
    RelativeLayout(RelativeLayout),
    GridLayout(GridLayout),
    AbsoluteLayout(AbsoluteLayout),
    ConstraintLayout(ConstraintLayout)
}

pub enum LayoutNode{
    Layout(Layout),
    Widget(Box<dyn WidgetBase>),
    None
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


pub enum LayoutMode{
    Exactly(u32),
    AtMost(u32),
    None
}