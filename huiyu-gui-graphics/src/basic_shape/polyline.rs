use crate::basic_shape::point::Point;

/// 折线路径：由若干条子路径组成，每条子路径是一组依次连接的点。
///
/// 用于一次绘制多条线段/折线：整个 Polyline 作为单个 Shape 提交，
/// 渲染时合并为一个矢量路径、一次 stroke 完成，避免逐条线段各自构建
/// Path、各自获取 pixmap 写锁、各自登记脏区所带来的重复开销。
/// 适合网格线、坐标轴、折线图、刻度线等大量线段的绘制场景。
#[derive(Clone)]
pub struct Polyline {
    /// 子路径列表；每个 `Vec<Point>` 是一条连续折线（至少 2 点）。
    /// 单条折线放 1 个子路径；多条独立线段放多个子路径，合并为一次绘制。
    pub subpaths: Vec<Vec<Point>>,
    /// 填充时是否使用**奇偶规则（Even-Odd）**：
    /// 配合多子路径可实现挖孔效果（如外圆+内圆两条闭合轮廓构成圆环，
    /// 填充时内圈区域留空）；仅在有 fill_attr 时生效。
    pub even_odd: bool,
}

impl Polyline {
    /// 由多条子路径创建
    pub fn new(subpaths: Vec<Vec<Point>>) -> Self {
        Polyline { subpaths, even_odd: false }
    }

    /// 由单个折线点序列创建（最常见用法：一条连续折线）
    pub fn from_points(points: Vec<Point>) -> Self {
        Polyline { subpaths: vec![points], even_odd: false }
    }

    /// 启用奇偶填充规则（链式调用）
    pub fn with_even_odd(mut self) -> Self {
        self.even_odd = true;
        self
    }
}
