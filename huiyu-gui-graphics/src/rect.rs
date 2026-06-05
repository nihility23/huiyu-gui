
/// 矩形区域，使用浮点坐标描述二维矩形范围
#[derive(Debug, Clone)]
pub struct Rect{
    /// 左上角 X 坐标
    x: f32,
    /// 左上角 Y 坐标
    y: f32,
    /// 矩形宽度
    width: f32,
    /// 矩形高度
    height: f32,
}

impl Rect{
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self{
        Self{
            x,y,width,height
        }
    }

    /// 设置宽度（链式调用）
    pub fn width(mut self, width: f32)->Self{
        self.width = width;
        self
    }

    /// 设置高度（链式调用）
    pub fn height(mut self, height: f32)->Self{
        self.height = height;
        self
    }

    /// 设置 X 坐标（链式调用）
    pub fn x(mut self, x: f32)->Self{
        self.x = x;
        self
    }

    /// 设置 Y 坐标（链式调用）
    pub fn y(mut self, y: f32)->Self{
        self.y = y;
        self
    }

    /// 获取 X 坐标
    pub fn get_x(&self) -> f32 {
        self.x
    }

    /// 获取 Y 坐标
    pub fn get_y(&self) -> f32 {
        self.y
    }

    /// 获取宽度
    pub fn get_width(&self) -> f32 {
        self.width
    }

    /// 获取高度
    pub fn get_height(&self) -> f32 {
        self.height
    }
}