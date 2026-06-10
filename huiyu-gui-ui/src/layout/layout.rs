//! 布局核心模块
//! 
//! 定义 LayoutCore 结构体和 WidgetBase trait，
//! 提供组件的位置、尺寸、样式属性管理和几何计算功能。

use crate::style::background::Background;
use crate::style::border::Border;
use crate::style::color::Color;
use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::padding::Padding;
use crate::style::edge::Edge;
use crate::style::position::Position;
use crate::style::radius::Radius;
use crate::style::unit::Unit;

/// 布局核心数据结构
/// 
/// 存储组件的所有布局相关属性，
/// 包括位置、尺寸、边距、内边距、背景、边框等。
#[derive(Clone)]
pub struct LayoutCore {
    /// 组件唯一标识符
    pub id: i64,
    /// X 坐标位置
    pub x: f32,
    /// Y 坐标位置
    pub y: f32,
    /// 宽度
    pub width: f32,
    /// 高度
    pub height: f32,
    /// 最小宽度限制
    pub min_width: f32,
    /// 最小高度限制
    pub min_height: f32,
    /// 最大宽度限制
    pub max_width: f32,
    /// 最大高度限制
    pub max_height: f32,
    /// 内边距
    pub padding: Padding,
    /// 外边距
    pub margin: Margin,
    /// 背景样式（可选）
    pub background: Option<Background>,
    /// 边框样式（可选）
    pub border: Option<Border>,
    /// 内容对齐方式（可选）
    pub gravity: Option<Gravity>,
    /// 布局对齐方式（可选）
    pub layout_gravity: Option<Gravity>,
    /// 权重值（用于弹性布局）
    pub weight: f32,
    /// 是否可见
    pub visible: bool,
    /// 是否启用（可交互）
    pub enabled: bool,
    /// 不透明度（0-255）
    pub opacity: u8,
}

/// LayoutCore 的默认实现
impl Default for LayoutCore {
    fn default() -> Self {
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            min_width: 0.0,
            min_height: 0.0,
            max_width: f32::MAX,
            max_height: f32::MAX,
            padding: Edge::new_same("0"),
            margin: Edge::new_same("0"),
            background: None,
            border: None,
            gravity: None,
            layout_gravity: None,
            weight: 0.0,
            visible: true,
            enabled: true,
            opacity: 255,
        }
    }
}

/// LayoutCore 的构造方法实现
impl LayoutCore {
    /// 使用默认值创建新的 LayoutCore 实例
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置位置坐标（链式调用）
    pub fn with_position(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;
        self
    }

    /// 设置尺寸（链式调用）
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// 设置背景颜色（链式调用）
    pub fn with_background_color(mut self, color: Color) -> Self {
        self.background = Some(Background::Color(color));
        self
    }

    /// 设置边框样式（链式调用）
    pub fn with_border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// 设置内边距（链式调用）
    pub fn with_padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// 设置外边距（链式调用）
    pub fn with_margin(mut self, margin: Margin) -> Self {
        self.margin = margin;
        self
    }

    /// 设置可见性（链式调用）
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// 设置启用状态（链式调用）
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置不透明度（链式调用）
    pub fn with_opacity(mut self, opacity: u8) -> Self {
        self.opacity = opacity;
        self
    }

    /// 获取矩形区域坐标 (x, y, width, height)
    pub fn get_rect(&self) -> (f32, f32, f32, f32) {
        (self.x, self.y, self.width, self.height)
    }

    /// 检查点是否在组件区域内
    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }
}

/// 组件基础 trait
/// 
/// 定义所有 UI 组件必须实现的基本接口，
/// 提供对布局核心属性的统一访问方式。
pub trait WidgetBase: Send {
    /// 获取布局核心的不可变引用
    fn core(&self) -> &LayoutCore;
    /// 获取布局核心的可变引用
    fn core_mut(&mut self) -> &mut LayoutCore;

    fn get_id(&self) -> i64 {
        self.core().id
    }

    fn set_id(&mut self, id: i64) {
        self.core_mut().id = id;
    }

    fn get_x(&self) -> f32 {
        self.core().x
    }

    fn set_x(&mut self, x: f32) {
        self.core_mut().x = x;
    }

    fn get_y(&self) -> f32 {
        self.core().y
    }

    fn set_y(&mut self, y: f32) {
        self.core_mut().y = y;
    }

    fn get_width(&self) -> f32 {
        self.core().width
    }

    fn set_width(&mut self, width: f32) {
        self.core_mut().width = width;
    }

    fn get_height(&self) -> f32 {
        self.core().height
    }

    fn set_height(&mut self, height: f32) {
        self.core_mut().height = height;
    }

    fn get_position(&self) -> Position {
        Position { x: Unit::Px(self.core().x as i32), y: Unit::Px(self.core().y as i32) }
    }

    fn set_position(&mut self, position: Position) {
        self.core_mut().x = position.x.to_f32();
        self.core_mut().y = position.y.to_f32();
    }

    fn get_padding(&self) -> Padding {
        self.core().padding
    }

    fn set_padding(&mut self, padding: Padding) {
        self.core_mut().padding = padding;
    }

    fn get_margin(&self) -> Margin {
        self.core().margin
    }

    fn set_margin(&mut self, margin: Margin) {
        self.core_mut().margin = margin;
    }

    fn get_background_color(&self) -> Option<Color> {
        match &self.core().background {
            Some(Background::Color(c)) => Some(*c),
            _ => None,
        }
    }

    fn set_background_color(&mut self, color: Color) {
        self.core_mut().background = Some(Background::Color(color));
    }

    fn get_border(&self) -> Option<Border> {
        self.core().border.clone()
    }

    fn set_border(&mut self, border: Border) {
        self.core_mut().border = Some(border);
    }

    fn get_border_color(&self) -> Option<Color> {
        self.core().border.as_ref().map(|b| b.color)
    }

    fn set_border_color(&mut self, color: Color) {
        let border = self.core_mut().border.get_or_insert(Border::default());
        border.color = color;
    }

    fn get_border_width(&self) -> f32 {
        self.core().border.as_ref().map(|b| b.width.to_f32()).unwrap_or(0.0)
    }

    fn set_border_width(&mut self, width: f32) {
        let border = self.core_mut().border.get_or_insert(Border::default());
        border.width = Unit::Px(width as i32);
    }

    fn get_border_radius(&self) -> Radius {
        self.core().border.as_ref().map(|b| b.radius).unwrap_or_default()
    }

    fn set_border_radius(&mut self, radius: Radius) {
        let border = self.core_mut().border.get_or_insert(Border::default());
        border.radius = radius;
    }

    fn get_gravity(&self) -> Option<Gravity> {
        self.core().gravity
    }

    fn set_gravity(&mut self, gravity: Gravity) {
        self.core_mut().gravity = Some(gravity);
    }

    fn get_layout_gravity(&self) -> Option<Gravity> {
        self.core().layout_gravity
    }

    fn set_layout_gravity(&mut self, gravity: Gravity) {
        self.core_mut().layout_gravity = Some(gravity);
    }

    fn get_weight(&self) -> f32 {
        self.core().weight
    }

    fn set_weight(&mut self, weight: f32) {
        self.core_mut().weight = weight;
    }

    fn is_visible(&self) -> bool {
        self.core().visible
    }

    fn set_visible(&mut self, visible: bool) {
        self.core_mut().visible = visible;
    }

    fn is_enabled(&self) -> bool {
        self.core().enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.core_mut().enabled = enabled;
    }

    fn get_opacity(&self) -> u8 {
        self.core().opacity
    }

    fn set_opacity(&mut self, opacity: u8) {
        self.core_mut().opacity = opacity;
    }

    fn contains_point(&self, x: f32, y: f32) -> bool {
        self.core().contains_point(x, y)
    }
}
