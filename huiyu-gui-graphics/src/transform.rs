
/// 变换枚举，支持平移、缩放、旋转变换或无变换
#[derive(Default,Clone,Debug)]
pub enum Transform{
    /// 无变换（默认）
    #[default]
    None,
    /// 平移变换
    Translate(Translate),
    /// 缩放变换
    Scale(Scale),
    /// 旋转变换
    Rotate(Rotation),
}



/// 平移变换，沿 X/Y 轴移动指定距离
#[derive(Debug, Clone)]
pub struct Translate{
    /// X 轴偏移量
    pub x: f32,
    /// Y 轴偏移量
    pub y: f32,
}

/// 缩放变换，按 X/Y 轴分别缩放
#[derive(Debug, Clone)]
pub struct Scale{
    /// X 轴缩放比例
    pub x: f32,
    /// Y 轴缩放比例
    pub y: f32,
}

/// 旋转变换，绕原点旋转指定角度
#[derive(Debug, Clone)]
pub struct Rotation{
    /// 旋转角度（弧度）
    pub angle: f32,
}