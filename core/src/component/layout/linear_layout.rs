use crate::component::component::Component;
use crate::component::layout::layout_base::{Layout, LayoutBase};
use crate::component::widget::widget::Widget;
use crate::style::orientation::Orientation;

pub struct LinearLayout{
    pub layout_base: LayoutBase,
    pub orientation: Orientation,
    pub components: Vec<Component>
}

impl LinearLayout{
    pub fn new() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Horizontal,
            components : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_vertical_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            components : Vec::new(),
            layout_base: Default::default(),
        }
    }

    pub fn new_horizontal_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            components : Vec::new(),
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

    pub fn add_component(mut self, component: Component)->Self{
        self.components.push(component);
        self
    }

    pub fn add_widget(mut self, widget: Widget)->Self{
        self.components.push(Component::Widget(widget));
        self
    }

    pub fn add_layout(mut self, layout: Layout)->Self{
        self.components.push(Component::Layout(layout));
        self
    }
}