//! 视图 trait 定义模块
//! 定义了视图的生命周期接口，包括创建、销毁、更新、渲染等回调方法

use async_trait::async_trait;
use crate::event::callback::CallbackHandler;
use crate::component::widget::select::SelectOption;

/// 视图 trait
/// 定义了 UI 视图的完整生命周期和交互接口
/// 实现此 trait 的结构体可以作为一个完整的视图页面使用
#[allow(clippy::double_must_use)] // async_trait 展开自带 #[must_use]
#[async_trait]
pub trait View: Send + CallbackHandler {
    /// 视图创建时的回调
    /// 在视图首次加载并完成组件注册后调用
    async fn on_create(&mut self){}
    
    /// 视图销毁时的回调
    /// 在视图被卸载前调用，用于清理资源
    async fn on_destroy(&mut self){}
    
    /// 视图**脏渲染收尾**回调（按  订正口径）。
    ///
    /// ⚠ 旧文档写的是「当视图需要刷新数据或状态时调用」——那句**不成立**，与实现差距过大，
    /// 害得业务把「投一次重绘」当成「一定能跑到这里」。真实触发面只有**两处**：
    /// 1. `render_dirty_window` 的**收尾**（清完脏位之后，经 [`WidgetFactory::on_dirty_update`]）；
    /// 2. 窗口 **resize** 的收尾。
    ///
    /// 由此推出三条容易踩空的性质：
    /// - **不保证被调用**：脏渲染开头有一道早退门（无任何脏位、无 overlay 变更、无需整帧重绘、
    /// 帧可复用 ⇒ 直接 `return`，走不到收尾）。所以光投一次脏渲染 ≠ 会跑 `on_update`，
    /// 显式催刷请用 [`global_api::request_view_update`]（它自己按正确顺序顶门 + 投递）。
    /// - **全量重绘不叫它**：`request_redraw()` / `request_redraw_for_view()` 投的是
    /// `RenderRequest` 那条臂，画完就走，**不**回调 `on_update`。「重绘一次顺便刷个数据」
    /// 这个直觉是错的。
    /// - **拿不到视图锁就让路一帧**（不阻塞渲染节拍）：跳过的这轮由回调收尾补投回来，
    /// 但**不是**同步立即执行。
    ///
    /// 另有一条同名陷阱（已把它从「静默失效」改成「本轮生效」）：`on_update` 不是
    /// `#[callback]`，在它里面 `await sync_view_data` / `apply_attr_bindings` / `apply_layout_bindings`
    /// 等于去 `try_lock` 自己**正持着**的那把 `view_ref`——改造前让路分支直接返回，什么都不做且
    /// 不报错。现在框架会记下请求并在钩子返回、锁放手后**就地补做**被请求的那几步
    /// （见 [`WidgetFactory::on_dirty_update`]）。
    ///
    /// 但**首选仍是** [`global_api::request_data_sync`]：它只投一条 UI 消息、不取锁，走的泵收尾
    /// 三步齐全（含布局绑定与一次脏渲染），而本钩子的补做刻意**不**再请求渲染——补做后由
    /// widget 自身标脏、下一帧上屏。
    ///
    /// 定位：本回调适合「画完这一帧之后顺手补算一点东西」（画布重登记、时钟对齐），
    /// **不适合**当响应式数据刷新的钩子。跨视图改模型请用 [`global_api::with_view_mut`]。
    ///
    /// [`WidgetFactory::on_dirty_update`]: crate::ui::widget_factory::WidgetFactory::on_dirty_update
    /// [`global_api::request_view_update`]: crate::common::global_api::request_view_update
    /// [`global_api::request_data_sync`]: crate::common::global_api::request_data_sync
    /// [`global_api::with_view_mut`]: crate::common::global_api::with_view_mut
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

    /// 获取 Vec&lt;T&gt; 字段的值转为 Vec&lt;Box&lt;dyn ListItemData&gt;>，用于 List 数据绑定
    /// 
    /// # 参数
    /// - `name`: 字段名
    /// 获取字段值作为 Vec<Box&lt;dyn ListItemData&gt;>（用于 List 数据绑定）
    fn get_field_as_any_vec(&self, _name: &str) -> Option<Vec<Box<dyn crate::component::widget::list::ListItemData>>> { None }

    /// 数据视图的按需读取协议；返回 None 的手写 View 继续使用完整快照。
    fn list_row_count(&self, _name: &str) -> Option<usize> { None }
    fn list_rows(&self, _name: &str, _range: std::ops::Range<usize>) -> Option<Vec<Box<dyn crate::component::widget::list::ListItemData>>> { None }

    /// 获取单个字段的原始值（用于 Tree 等非 List 组件的数据绑定）
    /// 返回 Box<dyn Any + Send + Sync>，调用方通过 downcast 获取具体类型
    fn get_field_any(&self, _name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> { None }

    /// 获取字段值作为 `Vec<Box<dyn TreeItemData>>`（用于 Tree 数据绑定）
    /// 对于非 Vec 字段（如 tree_data: T），返回包含单个元素的 Vec
    /// 此方法能正确递归构建子树，因为返回的是 `Box<dyn TreeItemData>`
    /// 默认实现：通过 get_field_any 获取原始值，然后尝试构造 AnyTreeItemData
    fn get_field_as_tree_items(&self, name: &str) -> Option<Vec<Box<dyn crate::component::widget::tree::TreeItemData>>> {
        // 默认实现：尝试通过 get_field_any 获取值，然后包装为 AnyTreeItemData
        // 注意：这种方式无法提取 children，因为 Box<dyn Any> 无法调用 TreeItemData 方法
        // 子类应该覆盖此方法以提供正确的实现
        let _ = name;
        None
    }

    /// 获取字段值作为 Vec<Box&lt;dyn TableItemData&gt;>（用于 Table 数据绑定）
    fn get_field_as_table_items(&self, _name: &str) -> Option<Vec<Box<dyn crate::component::widget::table::TableItemData>>> { None }

    /// advice #33：`Tab { pages: {{field}} }` 声明式页集合的统一取值口。
    ///
    /// 默认实现复用 `get_field_as_any_vec` / `get_field_any`：
    /// - `Vec<TabDynamicPage>` 直接使用；
    /// - `Vec<T: FieldGettable>` 逐项派生：`title` 取 `title`/`name`/`display_value`，
    ///   `type_key` 取 `type`/`template`，其余标量字段全进 `vars`（同时驱动逐页
    ///   `TabItemLayout` header 与 `TabTemplate` 内容）。
    /// 业务手写 View 可覆写本方法提供自定义转换。
    fn get_tab_pages(&self, name: &str) -> Option<Vec<crate::component::widget::tab::TabDynamicPage>> {
        use crate::component::widget::list::ListItemData;
        use crate::component::widget::tab::TabDynamicPage;
        if let Some(any) = self.get_field_any(name)
            && let Some(pages) = any.downcast_ref::<Vec<TabDynamicPage>>() {
                return Some(pages.clone());
            }
        let items = self.get_field_as_any_vec(name)?;
        Some(items.iter().map(|item| {
            let title = item.get_value("title")
                .or_else(|| item.get_value("name"))
                .unwrap_or_else(|| item.display_value());
            let type_key = item.get_value("type")
                .or_else(|| item.get_value("template"))
                .unwrap_or_default();
            let mut vars: std::collections::HashMap<String, String> = std::collections::HashMap::new();
            for key in ListItemData::get_field_names(item.as_ref()) {
                if let Some(val) = item.get_value(&key) {
                    vars.insert(key, val);
                }
            }
            vars.insert("title".to_string(), title.clone());
            TabDynamicPage { title, type_key, vars }
        }).collect())
    }

    ///  按字段名重排 `Vec<T>` 绑定模型的行：把 `from` 处元素取出插到 `to` 处（`to` 为**移除后**的目标索引）。
    ///
    /// 框架在同源拖拽重排（List/Table/Tree）完成组件内重排后调用，使模型与视图保持同一顺序——
    /// 模型始终是权威源，否则后续任何一次数据同步都会把组件拽回旧顺序。
    /// 默认 `false`（该字段不是可重排的 `Vec<T>` 模型）；派生宏 `view_impl` 为每个 `Vec<T>` 字段生成实现。
    fn reorder_field_items(&mut self, _name: &str, _from: usize, _to: usize) -> bool { false }

    ///  **脏字段协议**：本视图自上次回灌以来被显式标脏的字段名（`data:` / `options` 等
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
    /// ⚠  修订：`#[view_impl]` 宏**不再无条件**返回 `Some(&self.dirty_fields)`。那等于把上面
    /// 那段自陈的「绝不能发生的静默回归」重新塞回每个宏视图的默认结局——本仓 9 个分页视图正是
    /// 这么坏的（「换页码高亮会动、行数据不变」：高亮走标量快照自动重放、行集走脏集，而脏集从未
    /// 被填过）。现改为**惰性 opt-in**：宏生成的实现带 `throttle_enabled` 位，从未 `mark_dirty`
    /// 过**集合类字段**就返回 `None`（逐字等同  之前的全量），首次显式标脏才转入 `Some(..)`。
    /// 于是「忘标」的代价从静默陈旧变成「多回灌一轮」——与本框架对「未知」的一贯态度同向。
    ///
    /// ⚠ **定位必须写死**（Roadmap B4 的文档口径）：`mark_dirty` 是**回灌节流工具**，
    /// 不是响应式属性系统 —— 它不保证 property change 通知语义，忘标只是「这一轮不回灌」，
    /// 标多只是「多回灌几条」，两者都不构成任何一致性契约。等价于 QML 的 `notify` 属另一量级
    /// 改造（边界条目已登记不做）。
    ///
    ///  订正：本方法**不再是节流的唯一入口**——宏视图的集合类绑定字段改动会被框架按
    /// `(len, 首行键)` 指纹自动并入脏集（见 [`Self::collection_diff`]），`mark_dirty` 退化为
    /// **可选**的强制节流 / 补漏手段（显式标脏 ⇒ 恒取并集、并把该视图的 `throttle_enabled` 粘住）。
    fn dirty_fields(&self) -> Option<&[String]> {
        None
    }

    /// [`Self::dirty_fields`] 的反操作：一轮回灌**确实做完**之后清空脏集。
    ///
    /// 只在真正执行了回灌的路径上调用；因渲染让路而早退的那一轮**不得**清 —— 否则等于把
    /// 「没回灌」固化成「已回灌」，该字段的改动会永久丢失（与  快照的同一口径）。
    ///
    /// 宏生成的实现只清脏集、**不**回退 `throttle_enabled`（opt-in 一旦打开即粘住）。
    fn clear_dirty(&mut self) {}

    /// **集合自动标脏**：本视图参与指纹 diff 的绑定字段名清单。
    ///
    /// 返回空切片（默认实现）= 该视图**不参与**自动 diff（手写 `impl View` 的测试替身、设计器
    /// `ContentView`），框架收尾一律按 [`Self::dirty_fields`] 的旧三态处理，行为零变化。
    /// `#[view_impl]` 宏为每个 `Vec<T>` 绑定字段生成实现（与 `mark_dirty` 的集合名单同源）。
    fn collection_field_names(&self) -> &'static [&'static str] {
        &[]
    }

    /// 与上次提交的指纹快照比对，返回**自那以来被替换过**的集合绑定字段名。
    ///
    /// 语义边界（必读）：
    /// - 指纹 = `(len, 首行键)`，**不 clone 整表**。等长且首行键不变的中间行就地改动属于
    /// 已知漏判面（ 定案接受：业务形态以「整页换行 Vec」为主，等长换页必动首行）；
    /// - 本方法是**比较**，不消费快照——快照由 [`Self::commit_collection_snapshot`] 在
    /// 回灌**确实做完**后推进，早退轮（让路 / 重入转投）不推进，与 [`Self::clear_dirty`] 同口径；
    /// - 返回值只作**增量标脏**（并进脏集 ⇒ 多回灌），从不作过滤判据「没变所以不回灌」——
    /// 「未知 ⇒ 全量」的  定案不因本方法改变，见 `callback_pump::merge_collection_diff`。
    fn collection_diff(&self) -> Vec<String> {
        Vec::new()
    }

    /// 一轮回灌**确实做完**之后把当前指纹提交为快照（与 [`Self::clear_dirty`] 同一调用点）。
    ///
    /// 只在真正执行了回灌的路径上调用；未回灌就提交等于把「没同步」固化成「已同步」，
    /// 该字段此后的首轮回灌会被指纹误判成「没变」——与  快照、`clear_dirty` 的口径逐字一致。
    fn commit_collection_snapshot(&mut self) {}

    /// 集合类绑定字段（`Vec<T>`）的**当前行数**。
    ///
    /// 这是 [`Self::get_field`] 「`Vec<T>` 一律 `None`」那条口径的**唯一豁免口**，且只为
    /// 「以数据驱动显隐」这一件事存在：`rail-visible: {{rows}}` 走标准属性求值口时，`rows` 是
    /// 集合字段 ⇒ `get_field` 回 `None` ⇒ 按「未知字段」出诊断 ⇒ 属性级冻结 ⇒ 该声明永远不生效。
    /// 框架侧（`WidgetFactory::eval_rail_visible_expr`）在常规取不到值时回退本方法，把行数当
    /// 文本交出，配合 `interp::truth_of_text`（数值 0 为假）让 `{{rows}}` 与 `{{rows > 0}}`
    /// 两种写法同时成立。
    ///
    /// ⚠ 边界必须写死，否则本方法会被误当成「集合字段也能绑属性」的口子：
    /// - **只有**常驻层显隐绑定回退它；`text`/`width`/`color` 等一切属性与布局绑定仍按
    /// 「`Vec<T>` 不可绑」处理（那些通道拿到行数字符串只会画出 `"3"` 这种错值，静默且难查）；
    /// - 只读长度，不复制行数据（成本与 `collection_diff` 的指纹同量级）。
    ///
    /// 默认 `None` = 该字段不是可数行的集合（手写 `impl View` 的测试替身、设计器 `ContentView`
    /// 因此零参与）；`#[view_impl]` 宏为每个 `Vec<T>` 绑定字段生成 `Some(len)`。
    fn collection_row_count(&self, _name: &str) -> Option<usize> {
        None
    }

    /// **类型识别口**：把本视图向下转型回具体的模型结构体。
    ///
    /// 它只为一件事存在——**跨视图写模型**。需求形态很常见：「A 页做完一件事，改 B 页那一行」
    /// （提交诊断成功 → 回列表把那行刷成「已诊断」，且不能把用户从第 N 页弹回第 1 页）。
    /// 而 `View` 侧的字段通道只有 `set_field(&str, &str)` / `get_field(&str)` 这对**标量**口，
    /// 集合类（`Vec<Row>`）只有 `get_field_as_table_items` 等**只读**口 ⇒ 跨视图写集合此前
    /// 入口为零，业务只能去逆向工程渲染器：进程级队列存意图 + `request_full_render()` 顶开
    /// `render_dirty_window` 的早退门 + `request_redraw_dirty_for_view()` 催一次脏渲染，
    /// 指望对端的 `on_update` 恰好被调到（顺序写反一半就是「数据改了、屏幕不更新」的静默失效）。
    /// 有了本方法，那套通路塌成三行：拿 `ViewRef` → `as_any_mut()` → downcast 后直接改字段。
    ///
    /// 为什么返回 `Option` 而不是早期方案的 `&dyn Any`：`View` 没有 `'static` 上界，
    /// 默认体里写不出 `self as &dyn Any`；而 `where Self: Sized` 的默认实现会被踢出 vtable
    /// ⇒ `dyn View` 上根本调不到，恰好的是这个方法要解决的问题。故缺省 `None`
    /// （手写 `impl View` 的测试替身、设计器 `ContentView` 零参与、零改动），
    /// `#[view_impl]` 宏为每个宏视图代生成 `Some(self)`（**业务零代码**，原始硬性要求）。
    ///
    /// 用法与配套门面见 [`global_api::with_view_mut`]（可写）与 [`global_api::with_view`]（只读）；
    /// 那里写清了取锁语义与**锁环**警告，本方法本身不取任何锁。
    ///
    /// [`global_api::with_view_mut`]: crate::common::global_api::with_view_mut
    /// [`global_api::with_view`]: crate::common::global_api::with_view
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        None
    }

    /// [`Self::as_any`] 的可变版：跨视图写模型真正落在这上面。
    ///
    /// 与只读版的分工不是「两个功能」，而是**借用能否外流**：`as_any` 拿到的是 `&Any`，
    /// 适合「先看一眼对端状态再决定做什么」；改字段必须走本方法。二者独立覆写——
    /// 宏两个都代生，手写实现只覆写 `as_any` 时本方法照旧 `None`（不会被悄悄当成可写）。
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }
}
