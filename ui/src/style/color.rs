#[derive(Debug,Clone, Copy, PartialEq, Eq)]
pub struct Color{
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8
}

pub enum ColorType{
    rgb(u8, u8, u8, u8),
    rgba(u8, u8, u8, u8),
    hsl(Color, Color, Color),
    hsla(Color, Color, Color, Color),
    hex(Color, Color, Color),
    hexa(Color, Color, Color, Color),
}

impl Color {
    pub fn rgb(r:u8,g:u8,b:u8) -> Color {
        Color{red:r,green:g,blue:b,alpha:255}
    }
    pub fn rgba(r:u8,g:u8,b:u8,alpha:u8) -> Color {
        Color{red:r,green:g,blue:b,alpha:alpha}
    }

    pub fn hsl(h:u16,s:f32,l:f32) -> Color {
        let (r, g, b) = hsl_to_rgb(h,s,l);
        Color::rgb(r,g,b)
    }
    pub fn hsla(h:u16,s:f32,l:f32,a:f32) -> Color {
        let (r, g, b, a) = hsla_to_rgba(h,s,l,a);
        Color::rgba(r,g,b,a)
    }

    pub fn is_color(str : &str)->bool {
        if color_hsl_reg.is_match(str)
        || color_hsla_reg.is_match(str)
        || color_rgb_reg.is_match(str)
        || color_rgba_reg.is_match(str)
        || color_hex_reg.is_match(str)
        || color_hexa_reg.is_match(str)
        {
            return true
        }
        false
    }
}
impl Default for Color {
    fn default() -> Color {
        Color{red:0,green:0,blue:0,alpha:255}
    }
}
impl From<&str> for Color {
    fn from(s: &str) -> Color {
        let s1 = s.replace(' ', "").into();


        // if(color_rgb_reg.is_match(s1)) {
        //     let caps = color_rgb_reg.captures(s1).unwrap();
        //     return Self::rgb(caps[1].parse().unwrap(),caps[2].parse().unwrap(),caps[3].parse().unwrap());
        // }
        // if(color_hex_reg.is_match(s1)) {
        //     let caps = color_hex_reg.captures(s1).unwrap();
        //     return Self::rgb(u8::from_str_radix(caps[1].trim(), 16).unwrap().into(),u8::from_str_radix(caps[2].trim(), 16).unwrap().into(),u8::from_str_radix(caps[3].trim(), 16).unwrap().into());
        // }
        // if(color_hsl_reg.is_match(s1)) {
        //     let caps = color_hsl_reg.captures(s1).unwrap();
        //     return Self::hsl(caps[1].parse().unwrap(),caps[2].parse().unwrap(),caps[3].parse().unwrap());
        // }
        // if(color_rgba_reg.is_match(s1)) {
        //     let caps = color_rgba_reg.captures(s1).unwrap();
        //     return Self::rgba(caps[1].parse().unwrap(),caps[2].parse().unwrap(),caps[3].parse().unwrap(),caps[4].parse().unwrap());
        // }
        // if(color_hexa_reg.is_match(s1)) {
        //     let caps = color_hexa_reg.captures(s1).unwrap();
        //     return Self::rgba(u8::from_str_radix(caps[1].trim(), 16).unwrap().into(),u8::from_str_radix(caps[2].trim(), 16).unwrap().into(),u8::from_str_radix(caps[3].trim(), 16).unwrap().into(),u8::from_str_radix(caps[4].trim(), 16).unwrap().into());
        // }
        // if(color_hsla_reg.is_match(s1)) {
        //     let caps = color_hsla_reg.captures(s1).unwrap();
        //     return Self::hsla(caps[1].parse().unwrap(),caps[2].parse().unwrap(),caps[3].parse().unwrap(),caps[4].parse().unwrap());
        // }
        Color::rgb(0,0,0)
    }
}

/// 将HSL颜色值转换为RGB颜色值
/// h: 色相 (0-360)
/// s: 饱和度 (0.0-1.0)
/// l: 亮度 (0.0-1.0)
/// 返回: (r, g, b) 每个分量范围0-255
pub fn hsl_to_rgb(h: u16, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    (
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}
pub fn hsla_to_rgba(h:u16, s:f32, l:f32, a:f32) -> (u8, u8, u8, u8)  {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    (r, g, b, (a*255.0) as u8 )
}
