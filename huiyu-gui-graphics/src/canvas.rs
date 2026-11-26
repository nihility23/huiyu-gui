/// 画布上下文，用于管理绘图状态和环境
pub struct CanvasContext{

}

/// 画笔，用于描述线条绘制的样式属性
pub struct Pen{
}
/// 画布，提供图形绑定的目标区域
pub struct Canvas{

}

/// 画笔的默认实现
impl Default for Pen{
    fn default() -> Self{
        Self{
        }
    }
}