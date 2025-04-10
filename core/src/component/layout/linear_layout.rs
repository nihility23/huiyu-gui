use crate::component::layout::layout_base::LayoutBase;
use crate::component::widget::widget::WidgetBase;
use graphics::style::orientation::Orientation;

pub struct LinearLayout{
    pub layout_base: LayoutBase,
    pub orientation: Orientation,
    pub widgets: Vec<Box<dyn WidgetBase>>
}

impl LinearLayout{
    pub fn new() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Horizontal,
            widgets : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_vertical_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            widgets : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_horizontal_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            widgets : Vec::new(),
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