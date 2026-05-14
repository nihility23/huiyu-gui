
#[derive(Default,Clone,Debug)]
pub enum Transform{
    #[default]
    None,
    Translate(Translate),
    Scale(Scale),
    Rotate(Rotation),
}



#[derive(Debug, Clone)]
pub struct Translate{
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Scale{
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Rotation{
    pub angle: f32,
}