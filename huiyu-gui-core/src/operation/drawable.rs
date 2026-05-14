use huiyu_gui_ui::style::position::Position;
use huiyu_gui_ui::style::size::Size;
use crate::component::layout::layout_base::LayoutMode;

pub trait Drawable{
    // 绘图三部曲
    fn measure(&mut self, width_mode: LayoutMode, height_mode: LayoutMode)->Size;

    fn layout(&mut self)->Position;

    fn draw(&mut self);
}