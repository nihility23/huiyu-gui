use crate::component::layout::layout_base::{LayoutBase, LayoutNode};
use huiyu_gui_ui::layout::layout::WidgetBase;

pub struct GridLayout{
    pub layout_base: LayoutBase,
    pub rows: usize,
    pub cols: usize,
    pub components: Vec<LayoutNode>,
}