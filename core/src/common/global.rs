use crate::app::app::Application;
use std::sync::OnceLock;

pub static GL: OnceLock<Global> = OnceLock::new();

pub struct Global{
}

impl Global{
    pub fn new(application: &'static Application) -> Global{
        Global{}
    }
}

pub fn get_global() -> &'static Global{
    GL.get().unwrap()
}