use softbuffer::Surface;

pub struct Window{
    pub width:i32,
    pub height:i32,

    // pub surface: Surface<>,
}

impl Window{
    pub fn new(width : i32, height: i32) -> Window{
        Window{
            width,
            height
        }
    }

    pub fn show(&self){

    }
}