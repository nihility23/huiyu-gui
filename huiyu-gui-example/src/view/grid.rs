//! 网格布局示例视图模块
//!
//! 关联 grid.ui 布局文件，用于演示 GridLayout 布局类型：
//! 子组件按等宽等高单元格、指定列数自动换行排布。

use huiyu_gui_macros::view;

/// 网格布局视图模型
#[view("grid.ui")]
pub struct GridModel;

/// 网格布局视图模型实现
#[huiyu_gui_macros::view_impl]
impl GridModel {}
