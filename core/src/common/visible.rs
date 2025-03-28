

pub trait Visible{
    fn get_real_visible_bounds(&self) ->Bounds;

    fn calculate_real_visible_bounds(&self) ->Bounds;
}

#[derive(Default,Clone,Copy)]
pub struct Bounds{
    pub x:f32,
    pub y:f32,
    pub width:f32,
    pub height:f32,
}
