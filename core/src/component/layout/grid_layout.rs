use crate::component::component::Component;
use crate::component::layout::layout_base::LayoutBase;

pub struct GridLayout{
    pub layout_base: LayoutBase,
    pub rows: usize,
    pub cols: usize,
    pub components: Vec<Component>,
}