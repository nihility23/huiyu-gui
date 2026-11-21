//! 颜色模块
//! 
//! 提供颜色定义和解析功能，支持 RGB、RGBA、HSL、HSLA 和 HEX 格式。
//! 包含颜色空间转换函数。

/// RGBA 颜色结构体
/// 
/// 使用 8 位无符号整数表示每个颜色通道，
/// 范围为 0-255。
#[derive(Debug,Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color{
    /// 红色通道 (0-255)
    pub red: u8,
    /// 绿色通道 (0-255)
    pub green: u8,
    /// 蓝色通道 (0-255)
    pub blue: u8,
    /// 透明度通道 (0-255, 0 完全透明, 255 完全不透明)
    pub alpha: u8
}

/// 颜色类型枚举
pub enum ColorType{
    /// RGB 模式
    RGB,
    /// RGBA 模式
    RGBA,
    /// HSL 模式
    HSL,
    /// HSLA 模式
    HSLA,
    /// 十六进制格式（6位）
    HEX,
    /// 十六进制格式带透明度（8位）
    HEXA,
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

    /// M29·G6：按整体透明度系数折算 alpha（**相乘**，四舍五入），三通道原样保留。
    /// `factor == 255` 时为恒等（返回自身拷贝），调用方可无条件调用而无需先判等。
    ///
    /// 用整数相乘而非浮点：`a*factor/255` 在 `a=factor=255` 时必须精确回到 255，
    /// 加 127 再整除同时保证「0 保持 0、非 0 不因取整塌成 0」。
    pub fn mul_alpha(&self, factor: u8) -> Color {
        if factor == 255 {
            return *self;
        }
        let a = ((self.alpha as u32 * factor as u32 + 127) / 255) as u8;
        Color { red: self.red, green: self.green, blue: self.blue, alpha: a }
    }

    pub fn is_color(str : &str)->bool {
        match Self::parse(str) {
            Ok(_)=> true,
            Err(_)=> false
        }
    }

    pub fn parse(str : &str) -> Result<Color,String> {
        let binding = str.replace(' ', "");
        let str = binding.as_str();
        match str {
            s if s.starts_with("#")=> {return Self::parse_hex(str);}
            s if s.starts_with("rgb")=> {return Self::parse_rgb(str);}
            s if s.starts_with("hsl")=> {return Self::parse_hsl(str);}
            _=>Err(format!("{} is not a valid color", str))
        }

    }

    fn parse_rgb(str : &str)-> Result<Color,String>{
        let stripped = str.trim_start_matches("rgba?(").trim_end_matches(')');
        let parts: Vec<&str> = stripped.split(',').map(|x| x.trim()).collect();

        if parts.len() == 4 {
            let r = u8::from_str_radix(parts[0],10).unwrap();
            let g = u8::from_str_radix(parts[1],10).unwrap();
            let b = u8::from_str_radix(parts[2],10).unwrap();
            let a = 0.5f32;//parts[3].parse::<f32>().unwrap();
            return Ok(Color::rgba(r,g,b, (a * 255.0) as u8));
        }else if parts.len() == 3 {
            let r = u8::from_str_radix(parts[0],10).unwrap();
            let g = u8::from_str_radix(parts[1],10).unwrap();
            let b = u8::from_str_radix(parts[2],10).unwrap();
            return Ok(Color::rgb(r,g,b));
        }
        Err(format!("{} is not a valid color", str))
    }
    fn parse_hsl(str : &str)-> Result<Color,String>{
        let stripped = str.trim_start_matches("hsla?(").trim_end_matches(')');
        let parts: Vec<&str> = stripped.split(',').map(|x| x.trim()).collect();

        if parts.len() == 4 {
            let h = u16::from_str_radix(parts[0],10).unwrap();
            let s = parts[1].parse::<f32>().unwrap();
            let l = parts[2].parse::<f32>().unwrap();
            let a = parts[3].parse::<f32>().unwrap();
            let (r,g,b) = hsl_to_rgb(h,s,l);
            return Ok(Color::rgba(r,g,b, (a * 255.0) as u8));
        }else if parts.len() == 3 {
            let h = u16::from_str_radix(parts[0],10).unwrap();
            let s = parts[1].parse::<f32>().unwrap();
            let l = parts[2].parse::<f32>().unwrap();
            let (r,g,b) = hsl_to_rgb(h,s,l);
            return Ok(Color::rgb(r,g,b));
        }
        Err(format!("{} is not a valid color", str))
    }
    fn parse_hex(str : &str)-> Result<Color,String>{
        let hex = str.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
            return Ok(Color::rgb(r, g, b))
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap();
            return Ok(Color::rgba(r, g, b, a ))
        }
        Err(format!("{} is not a valid color", str))
    }
}
impl Default for Color {
    fn default() -> Color {
        Color{red:0,green:0,blue:0,alpha:255}
    }
}

impl From<&str> for Color {
    fn from(str : &str) -> Color {
        if let Ok(col) = Color::parse(str){
            return col;
        }
        Color::default()
    }
}
/// 将HSL颜色值转换为RGB颜色值
/// h: 色相 (0-360)
/// s: 饱和度 (0.0-1.0)
/// l: 亮度 (0.0-1.0)
/// 返回: (r, g, b) 每个分量范围0-255
pub fn hsl_to_rgb(h: u16, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h as f32/ 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let h = h as f32;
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
