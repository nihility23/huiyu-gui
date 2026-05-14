use crate::component::layout::layout_base::{Layout, LayoutBase, LayoutMode, LayoutNode};
use huiyu_gui_ui::style::orientation::Orientation;
use huiyu_gui_ui::style::position::Position;
use huiyu_gui_ui::style::size::Size;
use crate::operation::drawable::Drawable;

pub struct LinearLayout{
    pub layout_base: LayoutBase,
    pub orientation: Orientation,
    pub layout_nodes: Vec<LayoutNode>
}

impl Drawable for LinearLayout{
    fn measure(&mut self, width_mode: LayoutMode, height_mode: LayoutMode) -> Size {
        // 计算宽高
        
        
        return Size{}
    }

    fn layout(&mut self) -> Position {
        todo!()
    }

    fn draw(&mut self) {
        todo!()
    }
}

impl LinearLayout{
    pub fn new() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Horizontal,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_vertical_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_horizontal_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn set_orientation(mut self, orientation: Orientation)->Self{
        self.orientation = orientation;
        self
    }

    pub fn set_layout(mut self, layout_base: LayoutBase)->Self{
        self.layout_base = layout_base;
        self
    }
}