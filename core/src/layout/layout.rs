use crate::common::layout::*;
use crate::widget::widget::*;

pub struct LinearLayout{
    pub layout_base: LayoutBase,
    pub orientation: Orientation,
    pub visual_components: Vec<VisualComponent>
}

pub struct GridLayout{
    pub layout_base: LayoutBase,
}

pub struct AbsoluteLayout {
    pub layout_base: LayoutBase,
}

impl LinearLayout{
    pub fn new() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Horizontal,
            visual_components : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_vertical_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            visual_components : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_horizontal_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            visual_components : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn set_orientation(&mut self, orientation: Orientation){
        self.orientation = orientation;
    }

    pub fn set_layout_base(&mut self, layout_base: LayoutBase){
        self.layout_base = layout_base;
    }

    pub fn add_widget(&mut self, widget: Widget){
        self.visual_components.push(VisualComponent::Widget(widget));
    }
    pub fn add_layout(&mut self, layout: Layout){
        self.visual_components.push(VisualComponent::Layout(layout));
    }
}