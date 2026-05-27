use huiyu_gui_macros::view;

#[view("label1.ui")]
pub struct Label1Model;

#[huiyu_gui_macros::view_impl]
impl Label1Model {}
