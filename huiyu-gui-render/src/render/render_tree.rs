use std::cell::RefCell;
use std::rc::{Rc, Weak};
use huiyu_gui_graphics::shape::Shape;

pub struct RenderNode{
    shape: Shape,
    parent: RefCell<Weak<RefCell<RenderNode>>>,
    children: RefCell<Vec<Rc<RefCell<RenderNode>>>>,
}