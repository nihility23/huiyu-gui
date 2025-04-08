

#[derive(Debug, Copy, Clone)]
pub struct Color{
    pub red: i32,
    pub green: i32,
    pub blue: i32,
    pub alpha: i32
}

impl Color {
    pub fn rgb(r:i32,g:i32,b:i32) -> Color {
        Color{red:r,green:g,blue:b,alpha:255}
    }
    pub fn rgba(r:i32,g:i32,b:i32,alpha:i32) -> Color {
        Color{red:r,green:g,blue:b,alpha:alpha}
    }

}