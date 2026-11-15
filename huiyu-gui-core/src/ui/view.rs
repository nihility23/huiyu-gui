//! 视图 trait 定义模块
//! 定义了视图的生命周期接口，包括创建、销毁、更新、渲染等回调方法

use async_trait::async_trait;
use crate::event::callback::CallbackHandler;
use crate::component::widget::select::SelectOption;

/// 视图 trait
/// 定义了 UI 视图的完整生命周期和交互接口
/// 实现此 trait 的结构体可以作为一个完整的视图页面使用
#[async_trait]
pub trait View: Send + CallbackHandler {
    /// 视图创建时的回调
    /// 在视图首次加载并完成组件注册后调用
    async fn on_create(&mut self){}
    
    /// 视图销毁时的回调
    /// 在视图被卸载前调用，用于清理资源
    async fn on_destroy(&mut self){}
    
    /// 视图更新时的回调
    /// 当视图需要刷新数据或状态时调用
    async fn on_update(&mut self){}
    
    /// 首次渲染完成后的回调
    /// 仅在视图第一次渲染完成后调用一次
    async fn on_render(&mut self){}
    
    /// 视图离开时的回调
    /// 当导航到其他视图时调用
    async fn on_leave(&mut self){}
    
    /// 获取 UI 布局内容
    /// 
    /// # 返回值
    /// 返回 UI 布局的字符串内容（通常是 XML 格式）
    fn get_ui_content(&self) -> &str;
    
    /// 获取 UI 名称
    /// 
    /// # 返回值
    /// 返回视图的 UI 名称标识符
    fn get_ui_name(&self) -> &str;
    
    /// 获取 UI 文件路径（可选）
    /// 
    /// # 返回值
    /// 返回 UI 布局文件的路径，用于热重载功能
    fn get_ui_path(&self) -> Option<&str> { None }
    
    /// 重新加载 UI 内容
    /// 
    /// # 返回值
    /// 返回是否成功重新加载
    fn reload_ui(&mut self) -> bool { false }
    
    /// 设置字段值（用于数据绑定）
    /// 
    /// # 参数
    /// - `name`: 字段名
    /// - `value`: 字段值
    fn set_field(&mut self, _name: &str, _value: &str) {}
    
    /// 获取字段值（用于数据绑定）
    /// 
    /// # 参数
    /// - `name`: 字段名
    /// 
    /// # 返回值
    /// 返回字段值的字符串表示
    fn get_field(&self, _name: &str) -> Option<String> { None }
    
    /// 获取 Select 组件的选项列表
    /// 
    /// # 参数
    /// - `field_name`: 关联的字段名
    /// 
    /// # 返回值
    /// 返回选项列表，如果没有则返回 None
    fn get_select_options(&self, _field_name: &str) -> Option<Vec<SelectOption>> { None }

    /// 获取 Vec<T> 字段的值转为 Vec<Box<dyn ListItemData>>，用于 List 数据绑定
    /// 
    /// # 参数
    /// - `name`: 字段名
    /// 获取字段值作为 Vec<Box<dyn ListItemData>>（用于 List 数据绑定）
    fn get_field_as_any_vec(&self, _name: &str) -> Option<Vec<Box<dyn crate::component::widget::list::ListItemData>>> { None }

    /// 获取单个字段的原始值（用于 Tree 等非 List 组件的数据绑定）
    /// 返回 Box<dyn Any + Send + Sync>，调用方通过 downcast 获取具体类型
    fn get_field_any(&self, _name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> { None }

    /// 获取字段值作为 Vec<Box<dyn TreeItemData>>（用于 Tree 数据绑定）
    /// 对于非 Vec 字段（如 tree_data: T），返回包含单个元素的 Vec
    /// 此方法能正确递归构建子树，因为返回的是 Box<dyn TreeItemData>
    /// 默认实现：通过 get_field_any 获取原始值，然后尝试构造 AnyTreeItemData
    fn get_field_as_tree_items(&self, name: &str) -> Option<Vec<Box<dyn crate::component::widget::tree::TreeItemData>>> {
        // 默认实现：尝试通过 get_field_any 获取值，然后包装为 AnyTreeItemData
        // 注意：这种方式无法提取 children，因为 Box<dyn Any> 无法调用 TreeItemData 方法
        // 子类应该覆盖此方法以提供正确的实现
        let _ = name;
        None
    }

    /// 获取字段值作为 Vec<Box<dyn TableItemData>>（用于 Table 数据绑定）
    fn get_field_as_table_items(&self, _name: &str) -> Option<Vec<Box<dyn crate::component::widget::table::TableItemData>>> { None }

    /// M15·B2 按字段名重排 `Vec<T>` 绑定模型的行：把 `from` 处元素取出插到 `to` 处（`to` 为**移除后**的目标索引）。
    ///
    /// 框架在同源拖拽重排（List/Table/Tree）完成组件内重排后调用，使模型与视图保持同一顺序——
    /// 模型始终是权威源，否则后续任何一次数据同步都会把组件拽回旧顺序。
    /// 默认 `false`（该字段不是可重排的 `Vec<T>` 模型）；派生宏 `view_impl` 为每个 `Vec<T>` 字段生成实现。
    fn reorder_field_items(&mut self, _name: &str, _from: usize, _to: usize) -> bool { false }

    /// M25·B4 **脏字段协议**：本视图自上次回灌以来被显式标脏的字段名（`data:` / `options` 等
    /// **集合类**绑定字段）。返回非 `None` 即表示该视图**参与**节流，框架收尾只回灌这些字段；
    /// 返回空切片表示「本轮没有脏字段」⇒ 整轮回灌跳过。
    ///
    /// 三态为什么编码在 `Option` 里而不是「默认实现返回空切片」（Roadmap 原案）：默认实现覆盖的是
    /// **所有存量视图**——它们从不调用 `mark_dirty`（此前根本没有这个 API），若空切片即代表
    /// 「跳过整轮」，等于让每一个既有页面在第一次点击后 List/Table 不再更新。那属静默回归，
    /// 比少省一点性能严重得多。故：
    /// - `None` = **不参与**（默认实现、手写 `impl View` 的测试替身、设计器 `ContentView`）⇒ 一律全量；
    /// - `Some(&[])` = 参与且无脏字段 ⇒ 跳过整轮；
    /// - `Some(fields)` = 只回灌 `fields`。
    ///
    /// ⚠ M42 修订：`#[view_impl]` 宏**不再无条件**返回 `Some(&self.dirty_fields)`。那等于把上面
    /// 那段自陈的「绝不能发生的静默回归」重新塞回每个宏视图的默认结局——本仓 9 个分页视图正是
    /// 这么坏的（「换页码高亮会动、行数据不变」：高亮走标量快照自动重放、行集走脏集，而脏集从未
    /// 被填过）。现改为**惰性 opt-in**：宏生成的实现带 `throttle_enabled` 位，从未 `mark_dirty`
    /// 过**集合类字段**就返回 `None`（逐字等同 M25·B4 之前的全量），首次显式标脏才转入 `Some(..)`。
    /// 于是「忘标」的代价从静默陈旧变成「多回灌一轮」——与本框架对「未知」的一贯态度同向。
    ///
    /// ⚠ **定位必须写死**（Roadmap B4 的文档口径）：`mark_dirty` 是**回灌节流工具**，
    /// 不是响应式属性系统 —— 它不保证 property change 通知语义，忘标只是「这一轮不回灌」，
    /// 标多只是「多回灌几条」，两者都不构成任何一致性契约。等价于 QML 的 `notify` 属另一量级
    /// 改造（M25 边界条目已登记不做）。
    fn dirty_fields(&self) -> Option<&[String]> {
        None
    }

    /// [`Self::dirty_fields`] 的反操作：一轮回灌**确实做完**之后清空脏集。
    ///
    /// 只在真正执行了回灌的路径上调用；因渲染让路而早退的那一轮**不得**清 —— 否则等于把
    /// 「没回灌」固化成「已回灌」，该字段的改动会永久丢失（与 M25·B2 快照的同一口径）。
    ///
    /// M42：宏生成的实现只清脏集、**不**回退 `throttle_enabled`（opt-in 一旦打开即粘住）。
    fn clear_dirty(&mut self) {}
}
