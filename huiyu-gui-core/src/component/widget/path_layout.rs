//! M10·档2：PathLayout 路径布局容器
//! PathLayout 把子件按弧长沿声明式路径均匀/间距分布，位相可偏置、可选朝向跟随切线。
//! 布局为纯函数（路径+子件数→坐标/角度），重排仅写 position/rotation。
//!
//! UI 文件示例：
//! ```ui
//! PathLayout {
//!     id: "arc_menu"
//!     path: "M 0,100 A 100,100 0 0,1 200,100"
//!     distribute: "uniform"
//!     offset: 0.05
//!     rotate-along: true
//!     Button { text: "A" }
//!     Button { text: "B" }
//!     Button { text: "C" }
//! }
//! ```

use crate::component::widget::widget_trait::Widget;
use crate::component::widget::path_geom::{
    PathSource, PathPolyline, DistributeMode, build_polyline, compute_path_positions,
};
use huiyu_gui_graphics::render::Render;

/// 路径布局容器
pub struct PathLayout {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 路径来源
    pub path_source: PathSource,
    /// 分布模式
    pub distribute: DistributeMode,
    /// 起始偏移比例 [0,1]（相移）
    pub offset: f32,
    /// 子件朝向是否跟随切线
    pub rotate_along: bool,
    /// distribute=Spacing 时的间距（px）
    pub spacing: f32,
    /// 预计算折线
    polyline: PathPolyline,
    /// 背景色（可选）
    pub background_color: Option<huiyu_gui_ui::style::color_style::ColorStyle>,
}

impl PathLayout {
    pub fn new(x: f32, y: f32, width: f32, height: f32, path_source: PathSource) -> Self {
        let polyline = build_polyline(&path_source);
        Self {
            x, y, width, height,
            path_source,
            distribute: DistributeMode::Uniform,
            offset: 0.0,
            rotate_along: false,
            spacing: 0.0,
            polyline,
            background_color: None,
        }
    }

    /// 计算 n 个子件沿路径的分布位置（绝对坐标）
    pub fn compute_child_positions(&self, n: usize) -> Vec<(f32, f32, f32)> {
        compute_path_positions(&self.polyline, n, self.offset, self.distribute, self.spacing)
            .into_iter()
            .map(|(px, py, angle)| (self.x + px, self.y + py, angle))
            .collect()
    }

    /// 刷新内部 polyline（若路径属性被修改后需重算）
    pub fn rebuild_polyline(&mut self) {
        self.polyline = build_polyline(&self.path_source);
    }

    /// 获取折线引用（供外部定位算法使用）
    pub fn polyline_ref(&self) -> &PathPolyline {
        &self.polyline
    }
}

impl Widget for PathLayout {
    fn render(&self, _render: &mut dyn Render) {
        // PathLayout 本身不渲染内容（子件由渲染管线独立分发），
        // 仅可选绘制背景
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
