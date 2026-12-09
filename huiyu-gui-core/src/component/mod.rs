//! 组件模块
//! 提供GUI系统的核心组件功能，控件模块提供各种可交互的UI元素

pub mod widget;

/// 数据密集视图的虚拟可视区间基座：List / Tree / GridView 共用的**唯一**一套
/// 「滚动偏移 → 该渲染哪几行」算式与排序过滤行号映射表。
pub mod virtual_view;

pub(crate) mod model_rows;
