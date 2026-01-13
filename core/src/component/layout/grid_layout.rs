use crate::component::layout::layout_base::{LayoutBase, LayoutNode};
use crate::component::widget::widget::WidgetBase;

pub struct GridLayout{
    pub layout_base: LayoutBase,
    pub rows: usize,
    pub cols: usize,
    pub components: Vec<LayoutNode>,
}