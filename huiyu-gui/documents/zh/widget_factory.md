# WidgetFactory 视图与组件工厂

## 概述

`WidgetFactory` 是 huiyu-gui 的**视图 / 组件工厂与应用级公用 API 入口**，围绕全局
`VIEW_REGISTRY`（视图注册表）与 `VIEW_FACTORY_REGISTRY`（工厂注册表）工作：
负责视图注册与生命周期、数据绑定同步、组件查找与命令式驱动、Canvas / Surface / Tree /
Video / RichEditor 操作、浮层显隐、表单校验、布局 / 渲染、热重载、导航与局部刷新。

- 定义：[`huiyu-gui-core/src/ui/widget_factory.rs`](../../../huiyu-gui-core/src/ui/widget_factory.rs) 的 `impl WidgetFactory`
- **调用入口**：本章列出的工厂静态方法在 core 内均为 `pub(crate)`，应用侧统一经公开门面
  `huiyu_gui_core::common::global_api` 的**同名自由函数**调用（签名一致、直接转发；经 `huiyu-gui` 门面 crate 时为
  `huiyu_gui::core::common::global_api`）。下表以 `xxx(...)` 列出方法名，仅表示归属 `WidgetFactory` 模块。
- **全部为静态关联函数**（无 `self`），导入门面后以 `global_api::xxx(...)` 调用。
- `*_by_id` / `*_by_name` / `*_by_ui_name` 一类会**遍历全部视图**按标识命中；多数命中后自动 `mark_dirty` 触发重绘。

> 视图工厂由 `#[view("x.ui")]` 宏在编译期以 `ui_name`（不含 `.ui`）注册，`create_view` 据此构建实例。

---

## 1. 视图工厂注册与创建

| 方法 | 签名 | 说明 |
|------|------|------|
| `register_view_factory` | `pub fn register_view_factory(ui_name: &str, factory: ViewFactory)` | 注册视图工厂（`#[view]` 宏生成的 `ctor` 在启动时调用）。 |
| `create_view` | `pub fn create_view(ui_name: &str) -> Option<Box<dyn View>>` | 按 `ui_name` 创建一个视图实例（未注册返回 `None`）。 |
| `check_ui_is_window_root` | `pub fn check_ui_is_window_root(ui_name: &str) -> bool` | 判断某视图 `.ui` 的根节点是否为 `Window`。 |

## 2. 注册表 / 引用访问

| 方法 | 签名 | 说明 |
|------|------|------|
| `dispatch_event` | `pub async fn dispatch_event(view_id: ViewId, event: Event) -> bool` | **事件派发正门**：在短读锁内查全局注册表的回调路由（`(widget_id, event_type)`，`event.value` 兜底），再交给该视图回调 FIFO；执行时锁住视图模型跑 `handle_callback`，随后重放绑定与回灌。返回是否命中并受理（`false` = 未注册，调用方可继续冒泡），**不保证回调已执行完**。全程**不克隆注册表**，每事件成本与全应用组件数无关。 |
| `trigger_event` | `pub async fn trigger_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool` | `dispatch_event` 的按件构造形式（内部 `Event::new(event_type, widget_id)`）。 |
| `widget_id_by_dsl_id`（公开门面） | `pub fn widget_id_by_dsl_id(view_id: ViewId, id: &str) -> Option<u64>` | 在指定视图内把 DSL 字符串 `id:` 换算成数值 widget id；主表件与宿主内部件采用同一寻址口径。 |
| `trigger_widget_event`（公开门面） | `pub async fn trigger_widget_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool` | 按数值 id 做进程内空载荷事件注入，不经系统输入队列；返回是否命中并受理。 |
| `trigger_widget_event_by_id`（公开门面） | `pub async fn trigger_widget_event_by_id(view_id: ViewId, id: &str, event_type: EventType) -> bool` | 按 DSL id 注入 `@click` 等已接线事件，适合后台 / 无人值守回归；不模拟鼠标机械过程。 |
| `get_view_registry` | `pub fn get_view_registry() -> Arc<AsyncMutex<ViewRegistry>>` | ⚠ **已弃用**：返回 `ViewRegistry` 的**整体深拷贝**包装（逐视图递归拷整棵 DSL 组件树与全部绑定表）。对其中 `window_width/height/dpi` 的写入会随克隆丢弃（写尺寸须走 `update_view_window_size`）；用作派发入口则是每个事件白拷一次全应用组件树，请改走 `dispatch_event` / `trigger_event`。 |
| `get_view_ref` | `pub fn get_view_ref(view_id: ViewId) -> Option<ViewRef>` | 获取指定视图的运行时模型引用。 |
| `get_widget_registry_sync` | `pub fn get_widget_registry_sync(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>>` | 同步获取某视图的组件注册表。 |
| `get_widget_registry` | `pub async fn get_widget_registry(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>>` | 异步版本（转调 `_sync`）。 |
| `get_view_components` | `pub fn get_view_components(view_id: ViewId) -> Option<Vec<Component>>` | 获取某视图的组件树副本。 |
| `clear_registry_sync` | `pub fn clear_registry_sync()` | 清空全局视图注册表（同步）。 |
| `clear_registry` | `pub async fn clear_registry()` | 清空全局视图注册表（异步）。 |
| `set_first_render_done` | `pub fn set_first_render_done(view_id: ViewId)` | 标记视图首帧已完成。 |

> 进程内注入的调用示例、DSL id 生命周期、空载荷与“已受理 ≠ 已完成”口径，以及
> `PostMessageW` / `SendInput` 的实测边界，见 [界面自动化与进程内事件注入](ui_automation.md)。

## 3. 视图注册与注销（生命周期）

| 方法 | 签名 | 说明 |
|------|------|------|
| `register_view` | `pub async fn register_view<V: View + 'static>(view: Box<V>) -> ViewId` | 注册一个具体视图：解析 `.ui` → 布局 → 建组件 → 触发 `on_create` → 同步数据与属性绑定。 |
| `register_view_from_box` | `pub async fn register_view_from_box(view: Box<dyn View>) -> ViewId` | 以 `dyn View` 注册（同上流程，视图名 `dynamic_view`）。 |
| `register_view_with_box` | `pub async fn register_view_with_box(view_name: String, ui_name: String, view: Box<dyn View>, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId` | 用已解析的组件 / 布局注册视图（底层入口）。 |
| `register_view_with_components` | `pub async fn register_view_with_components(view_name: String, ui_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId` | 以组件树注册（无模型引用，不触发数据同步）。 |
| `register_view_with_components_and_view_ref` | `pub async fn register_view_with_components_and_view_ref(view_name: String, ui_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>, view_ref: Option<ViewRef>) -> ViewId` | 同上并可携带模型引用，注册后重推 options 与 `{{}}` 属性绑定。 |
| `unregister_view` | `pub async fn unregister_view(view_id: ViewId)` | 注销视图并触发其模型 `on_destroy`。 |
| `remove_orphan_view` | `pub fn remove_orphan_view(view_id: ViewId)` | 仅从注册表移除某视图的组件树，**不触发 `on_destroy`**。专用于清理启动路径"孤儿视图"（与窗口视图共享同一模型 `Arc`，误触 `on_destroy` 会伤及存活模型）。 |

> 名字两轴：以上 `register_*` 入口的 `ui_name` 是**唯一寻址键**，必须传来源 `.ui` 路径
> （不含 `.ui` 后缀）；`view_name` 只是展示名（`Window` 根传 `title`）。启动窗的内容视图同样按 `.ui`
> 路径登记（来源名由 `WindowDefinition::view_ui_name()` 给出），曾经把标题当 `ui_name` 登记、导致
> 常驻层名单对启动页失效的旧口径已废止——完整口径与对照表见
> [Application · 2.1 视图的两轴名字](application.md)。
>
> 常驻层门控已扩为**三层**（窗口级 ＞ 界面级 DSL ＞ 进程级名单）：对话框类页面请改在 `.ui` 里自写
> `persistent-layer: none`，不要再往 `exclude_persistent_on` 名单里追加名字（见
> [Application · 2.2](application.md)）；只读门面 `WidgetFactory::dsl_persistent_retention(ui_name)` 回报某界面
> 是否自己声明过（`None` = 未声明，走名单）。

## 4. 浮层显示 / 隐藏（按 ui_name 遍历命中）

| 方法 | 签名 | 说明 |
|------|------|------|
| `show_popup_by_ui_name` / `hide_popup_by_ui_name` | `pub fn show_popup_by_ui_name(_ui_name: &str)` / `hide...` | 显示 / 隐藏视图内的 `Popup`。 |
| `show_dialog_by_ui_name` / `hide_dialog_by_ui_name` | `pub fn show_dialog_by_ui_name(_ui_name: &str)` / `hide...` | 显示 / 隐藏 `Dialog`（注册 / 注销 Overlay）。 |
| `show_file_dialog_by_ui_name` | `pub fn show_file_dialog_by_ui_name(_ui_name: &str)` | 显示 `FileDialog` 模态浮层。 |
| `show_message_box_by_ui_name` | `pub fn show_message_box_by_ui_name(_ui_name: &str)` | 显示 `MessageBox` 模态浮层。 |
| `show_progress_dialog_by_ui_name` | `pub fn show_progress_dialog_by_ui_name(_ui_name: &str)` | 显示 `ProgressDialog` 模态浮层。 |
| `show_animal_dialog_by_ui_name` | `pub fn show_animal_dialog_by_ui_name(_ui_name: &str)` | 显示 `AnimalDialog` 模态浮层。 |

> 参数名带 `_` 前缀：当前实现遍历全部视图命中第一个同类浮层，`ui_name` 暂未参与过滤。

## 5. Canvas 操作

| 方法 | 签名 | 说明 |
|------|------|------|
| `update_canvas_by_ui_name` | `pub fn update_canvas_by_ui_name<F>(_ui_name: &str, f: F) -> bool` | 命中**第一个** Canvas，执行绘制闭包并标脏；主注册表无则回退 ScrollView 内部缓存。 |
| `update_all_canvases` | `pub fn update_all_canvases<F>(f: F) -> usize` | 遍历所有视图全部 Canvas 各回调一次并标脏（按 `canvas.id` 分发），返回访问数量。**会标脏**。 |
| `read_canvas_by_id` | `pub fn read_canvas_by_id<R, F>(id: &str, f: F) -> Option<R>` | 按 `id` **只读**查询 Canvas，**绝不标脏**（纯读尺寸等请用它，别用 `update_all_canvases` 以免连锁重绘）。 |
| `set_canvas_damage_rect` | `pub fn set_canvas_damage_rect(id: &str, x: f32, y: f32, width: f32, height: f32)` | 按 `id` 登记 Canvas 本帧脏子矩形（绝对逻辑像素）并标脏，供增量重绘裁剪。 |
| `clear_canvas_damage_rects` | `pub fn clear_canvas_damage_rects(id: &str)` | 按 `id` 清空 Canvas 脏子矩形，恢复整画布绘制（全量重绘前必调）。 |

## 6. Tree / List / Tab / ScrollView / MenuBar / Surface / Video / RichEditor 命令式驱动

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_tree_by_id` / `with_tree_by_id_in_view` | `pub fn with_tree_by_id<F>(id: &str, f: F) -> bool` / `with_tree_by_id_in_view(view_id, id, f)` | 按 DSL 字符串 `id` 命中 `Tree`，执行 `&mut Tree` 闭包（如 `expand_all`）并标脏重绘。 |
| `with_tab_by_id` / `with_tab_by_id_in_view` | `pub fn with_tab_by_id<F>(id: &str, f: F) -> bool` / `with_tab_by_id_in_view(view_id, id, f)` | 命中 `TabControl`（运行时切换标签栏方位等）。 |
| `with_list_by_id` / `with_list_by_id_in_view` | `pub fn with_list_by_id<F>(id: &str, f: F) -> bool` / `with_list_by_id_in_view(view_id, id, f)` | 命中 `List`。 |
| `with_scrollview_by_id` / `with_scrollview_by_id_in_view` | `pub fn with_scrollview_by_id<F>(id: &str, f: F) -> bool` / `with_scrollview_by_id_in_view(view_id, id, f)` | 命中 `ScrollView`（读写 `scroll_offset_x` 等，需 `.ui` 写 `id:`）。 |
| `with_menu_bar_by_id` / `with_menu_bar_by_id_in_view` | `pub fn with_menu_bar_by_id<F>(id: &str, f: F) -> bool` / `with_menu_bar_by_id_in_view(view_id, id, f)` | 命中 `MenuBar`。 |
| `with_scene3d_by_id` | `pub fn with_scene3d_by_id<F>(id: &str, f: F) -> bool` | 命中 `Scene3D`（仅 `3d` feature），命中后自动标脏、下帧重新收集视口合成。 |
| `with_widget_by_id` / `with_widget_by_id_in_view` | `pub fn with_widget_by_id<T, F>(id: &str, f: F) -> bool` / `with_widget_by_id_in_view::<T, F>(view_id, id, f)` | **通配版**：按 `id` 命中任意组件类型 `T`，免为每种类型再加专名门面。三条命中依据：① 主注册表内经 `WidgetRegistry` 的 `dsl_id` 索引 O(1) 命中；② 主表按 `Widget::dsl_id()` 兼容比对；③ **宿主内部件**（`ScrollView` 内容 / `Tab` 页 / `Splitter` 面板 / `Dialog`、`Drawer`、`FloatLayout` 内容区）由宿主自持「DSL id → 子件」明细，经 `Widget::inner_dsl_entries` 统一交出并递归下钻。**任何 tag、在任何位置，只要 `.ui` 写了 `id:` 即可命中**，无需自带 `id` 字段或覆写 `dsl_id`。 |
| `update_all_surfaces` | `pub fn update_all_surfaces<F>(f: F) -> usize` | 遍历所有 `Surface` 各回调一次并标脏，返回访问数量。 |
| `any_surface_blank` | `pub fn any_surface_blank() -> bool` | **只读**探测：任一视图（含插槽 ScrollView 内部）存在**已创建但前台无内容**的 `Surface`（`!has_content()`）则返回 `true`。**不 `mark_dirty`**、不登记渲染，可安全在 `on_update` 每渲染调用；用于快速连点 `update_region` 把一次性脏标记提前消耗后的**自愈补绘**（详见 [Surface · 片段就绪首绘](surface.md)）。
| `video_load_and_play` | `pub fn video_load_and_play(path: &str) -> usize` | 让视图中的 `Video` 载入并播放 `path`，返回命中数量。 |
| `video_command` | `pub fn video_command(cmd: &str) -> usize` | 向全部 `Video` 发送播放控制：`"play"` / `"pause"` / `"stop"`。 |
| `richtext_hit_by_name` | `pub fn richtext_hit_by_name<F>(name: &str, f: F) -> bool` | 按 `name` 命中 `RichEditor` 执行闭包并标脏。 |
| `richtext_insert_image` | `pub fn richtext_insert_image(name: &str, path: &str) -> bool` | 向指定 `RichEditor` 光标处内联插入图片。 |
| `richtext_get_plain` | `pub fn richtext_get_plain(name: &str) -> Option<String>` | 只读获取指定 `RichEditor` 的纯文本（去样式标记），用于统计字数等。 |

> `*_in_view` 变体只在指定视图注册表内查找，规避多视图 `Include` 同名 `id`（或导航残留旧视图）命中错误视图；
> 常配合 `global_api::get_current_view_id()` 定位当前视图。

**回调里不必再自己猜视图 id**：`Event` 带 `view_id: Option<u64>`，派发入口
（`dispatch_event` / `dispatch_event_status` / `dispatch_named_callback` —— 鼠标、DSL 注入、后台回投的**唯一收口**）
统一回填宿主视图 id。回调直接读它即可走 `with_*_by_id_in_view`：

```rust
#[callback]
async fn on_search(&mut self, event: &Event) {
    let Some(view_id) = event.view_id else { return };
    global_api::with_tree_by_id_in_view(view_id, "ac_tree", |t| t.set_search_keyword("x"));
}
```

- 同一 `.ui` 开两片时，`with_tree_by_id` 只命中「注册表里先命中的那份」；带 `view_id` 才精确到本窗。
- 手工构造的事件（单测 / 后台回投带原视图）用 `Event::with_view_id(id)` 显式指定；已指定者派发入口**不覆盖**。

```rust
use huiyu_gui_core::common::global_api;

// 点击按钮展开全部树节点（.ui 中 Tree 需写 id: "ac_tree"）
global_api::with_tree_by_id("ac_tree", |tree| tree.expand_all());
```

## 7. 表单校验（按 ui_name 遍历命中）

| 方法 | 签名 | 说明 |
|------|------|------|
| `validate_form_by_ui_name` | `pub fn validate_form_by_ui_name(_ui_name: &str) -> bool` | 校验视图内所有表单字段，写入 / 清除错误并重绘；返回是否全部通过。 |
| `reset_form_fields_by_ui_name` | `pub fn reset_form_fields_by_ui_name(_ui_name: &str)` | 重置所有字段到初始值并清除错误（仿 `resetFields`）。 |
| `clear_form_validate_by_ui_name` | `pub fn clear_form_validate_by_ui_name(_ui_name: &str)` | 清除所有校验提示但保留字段值（仿 `clearValidate`）。 |

## 8. 数据绑定同步（View → Widget）

回调收尾的**三段**（① 标量绑定重放 / ② 布局重排 / ③ 行数据回灌）都由本节入口承担。`{{}}` 的语法域与
求值口径见 [表达式绑定 bindingExpression](binding_expression.md)，仓库级的分档说明见根 `ReadMe.md` §6.12.4。

| 方法 | 签名 | 说明 |
|------|------|------|
| `sync_view_data` | `pub async fn sync_view_data(view_id: ViewId)` | **全量**行数据回灌：从视图读数据字段推送到 Select options / List / Tree / Table，并重建数据缓存。 |
| `sync_view_data_for` | `pub async fn sync_view_data_for(view_id: ViewId, dirty: &[String])` | **按脏集过滤**的回灌入口：只推名单内的字段，`dirty` 为空 ⇒ 整轮直接返回。存在的理由是集合类绑定（`data:` / options 的行 Vec）**不做自动 diff**——逐元素比较与被它替代的「整表 clone + 重建缓存」同量级，故改由视图侧 `mark_dirty("字段")` 显式声明改了哪个集合。框架侧由回调收尾按档位调用，应用一般无需直调。 |
| `sync_list_data_to_cache` | `pub async fn sync_list_data_to_cache(view_id: ViewId)` | 同步 List / Tree 数据到 widget 与缓存（供 resize 重建后恢复）。 |
| `sync_bindings_to_view` | `pub async fn sync_bindings_to_view(view_id: ViewId)` | 把输入组件当前值反向同步回模型字段（widget → model）。 |
| `apply_attr_bindings` | `pub async fn apply_attr_bindings(view_id: ViewId) -> ReplayOutcome` | **全量**重放：把模型 `{{}}` 绑定属性的当前值应用到对应 widget 属性（model → widget）。改造后只剩**四处**入口用它——视图注册、建窗注册、`UpdateRegion` 片段重建、`SyncViewData` 消息（含 `request_data_sync`）——外加对照测试；回调收尾已改到下行的最小重放。 |
| `apply_attr_bindings_min` | `pub async fn apply_attr_bindings_min(view_id: ViewId) -> MinReplay` | **字段级最小重放**（回调收尾的 ① 段专用）：按视图侧「字段值快照」只推自上次观测以来确实变过的字段，未变字段其全部绑定整条跳过。返回 `MinReplay { calls, skipped, applied, changed_layout }`——`calls` 与 `ReplayOutcome::calls` 同口径可直接对比降幅，`applied = false` 表示本轮一条都没推（渲染让路 / 重入降级），`changed_layout` 即 ② 段的前置门读数。首轮无快照 ⇒ 全部推一次，故**与全量重放的首帧终值严格相等**。 |
| `apply_layout_bindings` | `pub async fn apply_layout_bindings(view_id: ViewId)` | 布局类 `{{}}` 绑定（`width` `height` `x` `y` `weight` `min_*/max_*` `padding*` `margin*` `space` `gap` `hidden`）求值后写回组件属性树并**重跑 locate 重排**（复用 resize 的整树重建管线，保留滚动 / 焦点 / Tab / Tree 展开态）。`applied_layout`（上次解析值 + 当时窗口尺寸）的兜底判据保留不删。 |
| `apply_layout_bindings_gated` | `pub async fn apply_layout_bindings_gated(view_id: ViewId, bound_fields_dirty: Option<bool>)` | 前置门包装：`Some(false)`（① 段确认无布局绑定字段变化）⇒ 直接返回，连 DSL 树克隆都省；`None`（未知）⇒ 照常执行，宁可多排不可漏排。 |
| `request_data_sync` | `pub fn request_data_sync(view_id: ViewId)` | **非阻塞、线程安全**地请求「回推数据 + 重放绑定 + 重绘所在窗口」：只向 UI 消息循环投一条 `UiMessage::SyncViewData`，由循环取出时执行 `sync_view_data` + `apply_attr_bindings` + `apply_layout_bindings` + 脏区渲染（三步都是**全量**，与是否脏集无关）。回调内 / 异步任务 / 定时器 tick / 后台线程改完**行数据模型**（`data:`/options）后需要立刻上屏时用它，详见下条说明。 |

### 求值与下发：只有一个出口，降级粒度为「属性级冻结」

三形态绑定（裸字段名 / `{{表达式}}` / 反引号模板）的下发全部经私有
`eval_binding_expr` → `huiyu_gui_ui::tree::interp::render_template`（收口，此前有两份重复扫描）。
解释器层只负责「合成 + 回报诊断」，**粒度由下发侧定**：拿到任一诊断 ⇒ 整个属性保持原值，
合成出的带空洞文本绝不下屏（宁可整串旧，不给用户看半截）。完整口径与理由见
[binding_expression.md · §9](binding_expression.md)，钉住该粒度的常驻门禁是
`template_eval_failure_freezes_the_whole_attribute`（它不能被判据 5 代替：那条只比两条函数的**终值**、比不出粒度）。

求值**失败不烧死绑定**：`field_stamp` 在整轮绑定遍历末尾无条件写入，故失败那一轮只是没下发，
字段恢复后同一句会照常被重推（不是永久静默）。

### 回调收尾的三段与分档

| 段 | 入口 | 触发范围 | 最小化判据 |
|------|------|------|------|
| ① 标量绑定重放 | `apply_attr_bindings_min` | **所有**事件（per-attr 短比较，成本与回灌不是一个量级） | 字段值快照：只推确实变过的字段 |
| ② 布局重排 | `apply_layout_bindings_gated` → `apply_layout_bindings` | 同上 | 复用 ① 的 `changed_layout`；无变化即早退 |
| ③ 行数据回灌 | `sync_view_data` / `sync_view_data_for` | **仅低频**事件 | 按视图脏集折 `Skip` / `Only(fields)` / `Full` 三档；**读不到脏集 ⇒ 未知，必须折成 `Full`**（宏视图未显式标过脏即属此类） |

- ③ 的事件档位沿用既有定案：`Scroll` / `Wheel` / `MouseMove` / `MouseDrag` / `Input` 这类每帧都来的
  高频事件不回灌。低频档内的三档由 `View::dirty_fields()` 驱动，**惰性 opt-in**：`#[view_impl]`
  生成的实现带一位 `throttle_enabled`，从未 `mark_dirty` 过**集合类字段**（`Vec<T>` 绑定字段）就恒返回
  `None`（= 不参与 ⇒ 全量），首次显式标脏才转入 `Some(..)`；`clear_dirty` 只清脏集、不回退该开关。
  改造前宏视图无条件返回 `Some(&self.dirty_fields)`，而 `Some(&[])` = 整轮跳过，于是「忘登记脏字段」
  的默认结局是静默陈旧（典型：换页码高亮会动、行数据不变）——现该代价改成「多回灌一次」。
  `HYGUI_SYNC_STRICT=1` 可把低频档一律退回全量（回归保险）。
- ①② 同样有回归保险：`HYGUI_REPLAY_STRICT=1` 把字段级最小重放与布局前置门整体退回改造前的全量剖面，
  与 ③ 的 `HYGUI_SYNC_STRICT` 配对，供同一 exe 交叉跑两档取证。两档**终值恒等、只有成本不同**
  （门禁 `strict_replay_stage_matches_min_replay_end_state` 钉住），故读数里的降幅不会被「少推东西」污染——
  比对时以 `replay_calls=` 相等为准、`replay_skipped=` 只反映省掉的下发数。
- `mark_dirty` 是**回灌节流工具，不是响应式属性系统**：漏标只是这一轮不回灌、多标只是多回灌一条。
- `apply_attr_bindings_min` 与其余三个会锁视图的入口共用三条铁律：**首行重入降级**（回调内 `await`
  自己 ⇒ 转投 `UiMessage::SyncViewData`、下帧生效）、**持 `VIEW_REGISTRY` 锁期间绝不下发**（先取快照
  再放锁）、**渲染让路时绝不写快照**（写了就等于把「没推」固化成「已推」）。
- 已知语义差异：外部 `set_widget_attr` 直接覆盖某绑定属性后，若绑定字段本身没再变，下一轮**不会**把它
  纠正回模型值——需要强制纠正就走 `request_data_sync` / `update_region`，或经历一次整树重建。

### 何时需要 `request_data_sync`

本框架 model → widget 走**显式回推**，不是响应式脏标记：`data:` / options 绑定（Select options、
List / Tree / Table / Cascader 的行 Vec）只在 `sync_view_data` / `sync_view_data_for` 里回推，而它们
仅被四条路径调用——**视图注册**、**点击派发**（任一 handler 真跑过后）、**`update_region` 片段重建**、
**低频事件的回调任务收尾**（`ReadMe.md` §6.12.4：`@scroll` / `@mousemove` / `@mousedrag` / `wheel` 这类
每帧都来的事件**被排除**，以免整表全量重推把滚动拖成卡顿）。

- 异步回投、定时器 tick 回调（如 `FrameAnimation` / `Timer` 的 `@triggered`）、后台线程写完模型都**不在**上述路径里，
  表现为「模型已变、画面要等下一次点击才更新」——此时必须显式调一次 `request_data_sync`。
- 只改 `{{}}` 属性绑定（text / value 等）**无需**调用，回调收尾会自动重放绑定（这一步对所有事件都执行，
  改造后是按字段值快照的**最小**重放，未变字段整条跳过，终值与全量一致）。
- ⚠ 改了**行数据**又走回调收尾时还要看脏集：视图**参与**脏集协议（即曾显式
  `mark_dirty("<集合字段>")` 过一次）而脏集为空 ⇒ 这一整轮回灌会被**跳过**。因此一旦决定参与节流，
  每次集合变更都要 `mark_dirty("字段名")`；不参与（默认）则无需登记，框架每轮全量回灌。两档只是
  成本取舍，都不会静默丢数据：拿不准就显式 `request_data_sync(view_id)`（后者永远全量，不依赖脏集）。
- **为什么不直接 `sync_view_data(view_id).await`**：该方法要异步锁视图的 `view_ref`，而回调
  （`handle_callback`）执行期间正持着同一把锁，回调内直接 await 即自死锁（现已被降级为「转投消息、
  下帧生效」，但语义仍是「这帧不做」，故显式要求立刻上屏仍应写 `request_data_sync`）。`request_data_sync`
  全程只碰 `ui_sender` 无界通道、不取任何视图锁，消息被取出时那把锁已释放，故**在回调内调用亦安全**。
- ⚠ **高频源请自行节流**：该消息不参与鼠标事件的合并，逐帧 / 逐包投递会在无界通道里积压成一串
  「数据回推 + 绑定重放 + 渲染」，画面要等队列排空才追上。

```rust
use huiyu_gui_core::common::global_api;

// 后台任务 / 定时回调里改完模型行数据后，让本帧就反映到画面上
// （view_id 取自 get_current_view_id() 或导航的返回值）
self.rows.push(new_row);
global_api::request_data_sync(view_id);
```

### 跨视图读写与显式催刷

需求形态：**A 窗做完一件事，改 B 窗的一行**（如提交成功后把列表那一行刷成「已诊断」，且不许把用户
从第 N 页弹回第 1 页）。改造前框架不给这条路——`View` 无法向下转型，跨视图唯一写口 `set_field(&str,&str)`
只吃标量，`Vec<T>` 行模型的 `set` 臂是空块；于是业务只能自己「入队 + 顶门 + 催脏渲染」，
拼错一半就是静默不刷新。现在三件套齐了：

| 方法 | 签名 | 说明 |
|------|------|------|
| `View::as_any` | `fn as_any(&self) -> Option<&dyn Any>` | **类型识别口**（H58）。缺省 `None`（手写 `impl View` 的替身 / 设计器 `ContentView` 不参与，零破坏）；`#[view_impl]` 宏**一律代生** `Some(self)`，业务零代码。返回 `Option` 而非 `&dyn Any`：trait 没有 `'static` 上界，且 `where Self: Sized` 的写法会把方法踢出 vtable、`dyn View` 反而调不到。 |
| `View::as_any_mut` | `fn as_any_mut(&mut self) -> Option<&mut dyn Any>` | 同上可变版，跨视图改集合字段的落点。 |
| `with_view` | `pub async fn with_view<T, F, R>(view_id: ViewId, f: F) -> Result<R, ViewAccessError>` | 在**对方**视图的锁内读它的具体模型（`T` 须为 `Any + Send`）。 |
| `with_view_mut` | `pub async fn with_view_mut<T, F, R>(view_id: ViewId, f: F) -> Result<R, ViewAccessError>` | 跨视图**写**入口。取锁是 `lock().await`（「改数据不可丢」档，非渲染路径）：回调在途时会排队而不是把这次写丢掉。<br>⚠ **锁环警告**：回调整轮持着自己视图的锁，A 写 B 且 B 同时写 A ⇒ ABBA 死锁。规避只有两条——**单向依赖**，或只投递意图（进程级队列）由对方自己消费。 |
| `view_id_by_ui_name` | `pub fn view_id_by_ui_name(ui_name: &str) -> Option<ViewId>` | 按 `.ui` 名反查视图 id（跨视图通路的第一步：先在目标页还在时被记下，用前再复核存活——`u64` 会被复用）。 |
| `request_view_update` | `pub fn request_view_update(view_id: ViewId) -> bool` | **显式催一次 `on_update`**（H59）。内部按不可反的顺序做两步：① `registry.request_full_render()` 顶开脏渲染的早退门；② `request_redraw_dirty_for_view(view_id)` 投一次脏渲染。**顺序反了 = 被早退门挡掉、什么都不发生**。返回该视图是否在册（不代表 `on_update` 一定跑成：拿不到锁仍会让路一帧）。 |
| `ViewAccessError` | `enum { NotRegistered, NoTypeIdentity, TypeMismatch }` | 三种失败可分辨：视图未注册 / 该视图没提供类型识别（手写 `impl View`）/ downcast 类型不符。**不会** panic、不会静默。 |

```rust
use huiyu_gui_core::common::global_api;

// B 窗（病例列表）的视图 id 在切走之前记下
let list_view = global_api::view_id_by_ui_name("ui/case_manage");

// A 窗（查看器）的提交回调里，直接改 B 窗那一行
#[callback]
async fn on_submit_ok(&mut self, event: &Event) {
    let Some(list_id) = self.list_view else { return };
    let r = global_api::with_view_mut::<CaseManage, _, _>(list_id, |m| {
        if let Some(row) = m.rows.iter_mut().find(|r| r.id == self.case_id) {
            row.status = "已诊断".to_string();
        }
        m.page // 保留页码：只改行，绝不重置分页状态
    })
    .await;
    if r.is_ok() {
        global_api::request_view_update(list_id); // 顶门 + 催一次脏渲染
    }
}
```

### `on_update` 的真实触发口径（订正，旧文档那句「视图需要刷新数据或状态时调用」不成立）

只有**两条**路径的收尾会调到它：`render_dirty_window` 清完脏位之后（经 `on_dirty_update`）、
以及窗口 resize 的收尾。由此三条性质：

- **不保证被调用**：脏渲染开头有一道早退门（无脏件、无 overlay 变更、无需整帧重绘、帧可复用 ⇒ 直接
  `return`）。想「一定要跑到」，用 `global_api::request_view_update`。
- **全量重绘不叫它**：`request_redraw()` / `request_redraw_for_view()` 走 `RenderRequest` 那条臂，
  画完就走，**不**回调 `on_update`。
- **拿不到视图锁就让路一帧**（不阻塞渲染节拍），由回调收尾补投，不是同步立即执行。

定位：适合「画完这一帧之后顺手补算一点东西」（画布重登记、时钟对齐），**不适合**当响应式数据刷新钩子——
跨视图改模型请用 `with_view_mut`。

**H60 补记**：在 `on_update` 里 `await sync_view_data` / `apply_attr_bindings` /
`apply_layout_bindings` 过去是**静默空操作**（钩子正持着自己那把 `view_ref`，让路版取锁直接失败）。
现在框架认出这种上下文，在钩子返回、锁放手后**就地补做被请求过的那几步**（按服务位记掩码，
没请求过的一步都不补）。刻意**不**沿用回调侧的「转投 `SyncViewData` 消息」：那条臂末尾会调
`render_dirty_window`，而其收尾正是 `on_dirty_update` ⇒ 一行无条件写在 `on_update` 里的请求就是
每帧消息环。首选仍是 `request_data_sync`（只投消息、不取锁、三步齐全并附一次脏渲染）。

门禁测试：`cross_view_write_reaches_the_collection_field`、`hand_written_view_declines_type_identity_without_breaking`、
`view_access_errors_are_distinguishable`、`request_view_update_nudges_the_gate_and_is_headless_safe`（`global_api`）、
`macro_derived_views_offer_type_identity_for_cross_view_write`（example，钉**宏真身**代生）、
`sync_requested_inside_on_update_is_replayed_after_the_hook`、`a_quiet_hook_triggers_no_extra_replay`、
`lifecycle_scope_defers_by_mask_and_yields_to_the_callback_branch`。

## 9. 构建 / 布局 / 尺寸

| 方法 | 签名 | 说明 |
|------|------|------|
| `build_widgets_for_view_sync` | `pub fn build_widgets_for_view_sync(view_id: ViewId, components: &[Component], layout_results: &[LayoutResult])` | 整树重建：清旧组件、按新布局重建，并在重建前后保存 / 恢复 Select、滚动偏移、Tab、Tree 展开 / 选中等状态，末尾强制全量渲染防残影。 |
| `build_widgets_for_view` | `pub async fn build_widgets_for_view(view_id: ViewId, components: &[Component], layout_results: &[LayoutResult])` | 上者的异步包装。 |
| `set_view_window_size` | `pub fn set_view_window_size(view_id: ViewId, width: u32, height: u32)` | 写入视图窗口尺寸并同步组件注册表。 |
| `set_view_dpi` | `pub fn set_view_dpi(view_id: ViewId, dpi: f32)` | 写入视图 DPI。 |
| `set_view_window_size_and_dpi` | `pub fn set_view_window_size_and_dpi(view_id: ViewId, width: u32, height: u32, dpi: f32)` | 同时写入尺寸与 DPI。 |
| `update_view_window_size` | `pub fn update_view_window_size(view_id: ViewId, width: u32, height: u32, dpi: f32) -> Option<(u32, u32, Vec<Component>)>` | **resize 首选**：把新尺寸 / DPI 写入**全局**注册表并返回更新前旧尺寸与组件模板（经已弃用的 `get_view_registry` 克隆写入会被静默丢弃）。 |
| `view_window_size` | `pub fn view_window_size(view_id: ViewId) -> Option<(f32, f32)>` | 只读获取视图当前记录的窗口逻辑尺寸。 |
| `update_view_layout_results` | `pub fn update_view_layout_results(view_id: ViewId, layout_results: Vec<LayoutResult>)` | 更新视图布局结果缓存。 |

## 10. 渲染

| 方法 | 签名 | 说明 |
|------|------|------|
| `render_tree_for_view` | `pub async fn render_tree_for_view(render: &mut dyn Render, view_id: ViewId)` | 异步渲染视图整树（转调 `_async` 版）。 |
| `render_tree_for_view_async` | `pub async fn render_tree_for_view_async(render: &mut dyn Render, view_id: ViewId)` | 渲染视图整树；首帧渲染后触发模型 `on_render`。 |
| `render_tree_for_view_sync` | `pub fn render_tree_for_view_sync(render: &mut dyn Render, view_id: ViewId)` | 同步渲染整树；入口统一复位所有 Canvas 脏子矩形。 |
| `render_with_layout` | `pub fn render_with_layout(render: &mut dyn Render, view_id: ViewId, components: &[Component], layout_results: &[LayoutResult])` | 以传入的组件 / 布局写回注册表并渲染。 |

## 11. 热重载 / 导航 / 局部刷新 / 脏回调

| 方法 | 签名 | 说明 |
|------|------|------|
| `reload_view` | `pub async fn reload_view(view_id: ViewId) -> bool` | 热重载视图：调 `View::reload_ui()` 重读 `.ui` → 解析 → 布局 → 重建（内部 `build_widgets_for_view_sync`）。返回是否成功。 |
| `reload_view_sync` | `pub fn reload_view_sync(view_id: ViewId) -> bool` | 同步版热重载（用当前 tokio `Handle::block_on` 锁模型）。 |
| `navigate_to_view` | `pub async fn navigate_to_view(current_view_id: ViewId, ui_name: &str, new_window: bool) -> Option<(ViewId, bool)>` | 底层导航：`new_window && Window 根` 新建窗口；否则当前窗口原地替换（触发 `on_leave` / `on_create`）。返回 `(新视图 id, 是否新窗口)`。门面 `Application::navigate_to_view` 在 Android（单窗口）恒传 `new_window=false`。 |
| `update_region` | `pub fn update_region(view_id: ViewId, slot: &str, content_ui: &str) -> bool` | 局部刷新：命中 `id == slot` 节点，用 `content_ui` 替换其子树，仅重建并重绘该区域。 |
| `on_dirty_update` | `pub async fn on_dirty_update(view_id: ViewId)` | 增量重绘后回调模型 `on_update`（`View::on_update` 的唯一真实触发口，见上文触发口径）。取锁是让路版：回调在途时跳一帧。 起，钩子体内对本视图请求过的 `sync_view_data` / `apply_attr_bindings` / `apply_layout_bindings` 会在锁放手后**就地补做**。 |
| `on_view_leave` | `pub async fn on_view_leave(view_id: ViewId)` | 触发模型 `on_leave`（导航离开前）。 |

## 12. 全局快捷键与上下文菜单

| 方法 | 签名 | 说明 |
|------|------|------|
| `register_global_shortcut` | `pub fn register_global_shortcut(combo: impl Into<Shortcut>, handler: &str)` | 编程式注册**应用内全局快捷键**（与焦点无关）：当 `combo` 精确命中时调用当前视图的 `#[callback]` 方法 `handler`。内部用高位合成 widget id 登记到各视图 `callback_handlers` 与 `WidgetRegistry::global_shortcuts`。`combo` 推荐传 [`Shortcut`] 枚举，也兼容原有文本写法（如 `"Ctrl+Alt+g"`，内部解析为枚举；规范编码与 `@keydown` 一致：`Ctrl+Shift+Alt+` 前缀、字母小写）。只作用于调用时**已存在**的视图，一般放在 `on_create`。 |
| `show_context_menu` | `pub fn show_context_menu(name: &str, x: f32, y: f32) -> bool` | 在窗口坐标 `(x, y)` 弹出**命名上下文菜单**（名为 `name` 且已声明 `MenuItem` 子节点的 `Popup`），供 `@contextmenu` 回调解析出右键坐标后调用。返回是否命中并弹出。 |

```rust
// 无论焦点在哪，按 Ctrl+Alt+G 都回调 on_global_prog（通常在 on_create 里注册）
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::event::{Shortcut, ShortcutKey};

// 推荐：强类型枚举，拼错修饰键/键名在编译期就暴露
global_api::register_global_shortcut(
    Shortcut::CtrlAlt(ShortcutKey::Char('g')),
    "on_global_prog",
);
// 兼容：DSL 文本入口，内部仍解析为同一个 Shortcut 枚举
global_api::register_global_shortcut("Ctrl+Alt+g", "on_global_prog");
```

> `Shortcut` / `ShortcutKey` 定义在 `huiyu-gui-core/src/event/keyboard.rs`：基础键（字符、编辑键、方向键、F1–F24）与修饰键组合都是枚举变体；`Display` 产出唯一规范编码，注册表去重与命中判定只按枚举比较。
>
> 全局快捷键的 DSL 方式（`@globalkeydown`）、组合键编码规则与完整机制，见仓库根 `ReadMe.md` §6.10「键盘事件与全局快捷键」（不在本站点章节内）。
>
> **派发粒度（`advice §8.2`）**：全局键是**应用级**的——按键到来时框架遍历**全部存活视图**、谁登记了这组键谁触发，不按「收到按键的窗口」归属 view。因此模态子窗开着时，父窗登记的 `Ctrl+S` 仍会触发（模态挡板只拦指针/输入事件）；零命中按未绑定处理并留一条 `debug` 日志。

## 13. 事件冒泡与阻断（stop-propagation）

嵌套结构里「点内层件连带触发外层容器同型回调」即**事件冒泡**。框架对**主递归落入主表的件**（顶层
`Window` / 布局容器里的件）维护一条**真父链**：命中某个后代件时，`WidgetRegistry::bubble_events` 会
**自内向外**沿父链合成祖先的同型事件一并派发（内层先、外层后），于是不必逐层手写转发即可让祖先的
`@click` 收到。参与冒泡的是离散交互事件族：`@click` / `@doubleclick` / `@contextmenu` / `@change` /
`@input` / `@select`；指针移动 / 悬停 / 滚轮 / 键盘等高频或语义上不该冒泡的事件原样透传。

> 宿主内部件（`ScrollView` 内容 / `Dialog` / `Splitter`、`Tab` 页内件）**不进主表、无父链**，其语义事件
> 仍由各自宿主的上抛通道承担，不与本冒泡链形成双轨。合成的祖先事件不带 `value`，未注册该回调的祖先
> 在派发时判 `Miss`、无副作用——因此**不写阻断 = 与旧版逐字一致**（向后兼容底线）。

**阻断上抛**有两条通道，折叠进同一份配置、判据唯一（不会分叉）：

*通道①·DSL 声明式*——在组件块里写 `stop-propagation`（与 `@click` 同级）：

| 写法 | 含义 |
|------|------|
| 不写 `stop-propagation` | 该件事照旧沿父链上抛（默认） |
| `stop-propagation: true` | 该件所有可冒泡事件命中后**不再上抛祖先** |
| `stop-propagation: "click"` | 仅阻断 `@click` 一族 |
| `stop-propagation: "click,change"` | 阻断列出的多事件（逗号分隔，事件名以 `@event` 名为准） |

```qml
VLayout {
    @click: "on_card_click"            // ← 祖先监听：点卡片内任何后代都会收到
    Button {
        text: "删除"
        @click: "on_delete"
        stop-propagation: "click"      // ← 命中本按钮 @click 后不再上抛触发 on_card_click
    }
}
```

*通道②·代码经 `global_api` 门面*——与 `register_global_shortcut` 同款无 `self`、进程级透传函数：

| 方法 | 签名 | 说明 |
|------|------|------|
| `set_widget_stop_propagation` | `pub fn set_widget_stop_propagation(view_id: ViewId, widget_id: u64, events: &[EventType])` | 动态版 DSL 属性：给某件某几类事件开阻断（`events` 为空 = 阻断全部可冒泡事件），可反复覆盖。落进与 DSL 同一份 `stop_propagation_config`。 |
| `clear_widget_stop_propagation` | `pub fn clear_widget_stop_propagation(view_id: ViewId, widget_id: u64)` | 撤销该件预设的阻断，回到「照旧上抛」。 |
| `stop_current_propagation` | `pub fn stop_current_propagation()` | **回调体内**即时阻断当前这条派发链：置位后本链剩余（更外层祖先）事件不再派发。 |

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::event::EventType;

// ① 按件预设（装配期 / 运行期，等价 stop-propagation: "click"）
global_api::set_widget_stop_propagation(view_id, btn_id, &[EventType::Click]);

// ② 回调体内按条件即时阻断：仅编辑态拦下上抛、否则照旧放行
#[callback]
async fn on_delete(&mut self, event: &Event) {
    self.do_delete();
    if self.edit_mode {
        global_api::stop_current_propagation(); // 本次不再上抛祖先 on_card_click
    }
}
```

> ⚠ `stop_current_propagation()` 只能在**串行兜底路径**（回调就地跑完，含无头单测 / headless）即时生效——
> 并发回调路径下祖先事件已先行入队，读不到该标志。需要**确定性阻断**请用配置通道（DSL `stop-propagation`
> 或 `set_widget_stop_propagation`），二者落进同一份配置、判据唯一。

### 设计定案：阻断按「逐件」而非「组件类型预设」（2026-11-09）

框架**不为任何组件类型（Button / Switch / Checkbox / 列表行内件等）预置默认阻断**，只交付上面两条按需
通道。这是经用户确认的定案，依据三条机制事实：

1. **冒泡是「祖先侧 opt-in + 同型合成」**：只有祖先显式声明了同型回调（如卡片 `@click`），点后代才会
   连带触发它；未声明则合成事件判 `Miss`、零副作用。因此不想要某叶子上抛，最精确的落点就是**在该叶子上
   写 `stop-propagation`**——粒度天然是「件」级。同一个 Button，在「整卡可点」里要冒泡、在「行内删除」里要
   阻断，**类型级一刀切必然选错一边**。
2. **事件类型不同、误触发面很窄**：Button 发 `Click`，Switch / Checkbox / Radio / Slider 发 `Change`，
   Input 发 `Input` / `Change`。冒泡按同型补齐，故一个 `@click` 卡片**不会**被切开关误触（`Change` ≠ `Click`）；
   真正会连带触发外层 `@click` 的，基本只有 Click 族叶子。
3. **宿主内部件不在本通道覆盖内**：`ScrollView` 内容 / `Dialog` / `List`、`Table` 行内件 / `Tab` 页内件 /
   常驻 overlay 件均**不进主表、无父链**，其事件由各自宿主上抛通道承担（见本节开头灰框）。想给「列表行内
   件」预设阻断，得改到各宿主内部、而非这条通用冒泡链——不属本能力范围。

> 结论：默认保持「不写 = 零行为变化」，需要拦就在具体叶子上写 `stop-propagation`。若日后出现
> 「整行/整卡可点 + 行内多个按钮都要静默」的高频真实页面，再评估是否在**容器侧**加一个反向开关
> （如 `click-bubble`）以一处收口，而**不是**回退到组件类型白名单预设。

---

## 相关组件

- [Application 应用与窗口管理](application.md)
- [Include 文件引用](include.md)
- [Container 容器](container.md)
- [Canvas 画布](canvas.md)
- [Timer 定时器](timer.md)
- [表达式绑定 bindingExpression](binding_expression.md)

> 事件分发流程图见仓库根 `ReadMe.md` §6.6。
