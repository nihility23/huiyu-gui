use crate::component::layout::layout::Layout;
use crate::component::widget::widget::Widget;

pub enum Component {
    Widget(Widget),
    Layout(Layout),
}