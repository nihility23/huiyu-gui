use winit::dpi::Position;
use crate::component::layout::layout_base::LayoutBase;

pub struct AbsoluteLayout {
    pub layout_base: LayoutBase,
    pub position: Position,
}