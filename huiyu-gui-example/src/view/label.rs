//! 标签视图模块
//! 
//! 实现一个简单的标签展示视图，用于演示基本的视图定义和 UI 绑定机制。
//! 该视图关联 label.ui 布局文件。

use huiyu_gui_macros::view;

/// 标签视图模型
/// 
/// 通过 #[view] 宏绑定到 label.ui 布局文件，
/// 定义标签页面的数据模型结构。
#[view("label.ui")]
pub struct LabelModel;

/// 标签视图模型实现
/// 
/// 为 LabelModel 提供默认的视图实现，
/// 包含生命周期管理方法（on_create、on_destroy 等）。
#[huiyu_gui_macros::view_impl]
impl LabelModel {}
