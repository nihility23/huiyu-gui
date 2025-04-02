use crate::component::layout::layout_base::Layout;
use crate::component::widget::widget::Widget;

pub enum Component {
    Widget(Widget),
    Layout(Layout),
}