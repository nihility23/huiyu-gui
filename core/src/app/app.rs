use winit::window::Window;

pub struct Application{
    windows: Vec<Window>,
}

impl Application{
    pub fn new() -> Application{
        Application{windows: Vec::new()}
    }

    pub fn exec(&mut self){

    }
}