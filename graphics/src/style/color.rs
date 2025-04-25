

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Color{
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8
}

impl Color {
    pub fn rgb(r:u8,g:u8,b:u8) -> Color {
        Color{red:r,green:g,blue:b,alpha:255}
    }
    pub fn rgba(r:u8,g:u8,b:u8,alpha:u8) -> Color {
        Color{red:r,green:g,blue:b,alpha:alpha}
    }

}