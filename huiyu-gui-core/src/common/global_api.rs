//! 全局静态 API 门面（global facade）
//!
//! 本文件把散落在 [`WidgetFactory`] / [`Application`] 上、**无 `self` 参数、操作进程级
//! 全局静态状态**（视图注册表、工厂表、全局快捷键、应用单例等）的静态关联函数，统一收敛
//! 为一个公开的自由函数入口。定位：给 `#[view]`/`#[callback]` 宏展开出的用户代码、示例、
//! 以及各平台 backend 提供一个稳定、集中的「全局操作 API」，替代直接依赖 god-object
//! `WidgetFactory` 的公开方法面。
//!
//! 约定：这些方法在 [`WidgetFactory`] / [`Application`] 上的**原方法体保持不变**、仅降级为
//! `pub(crate)`（core crate 内部仍可直接调用）；对外一律经由本模块的 `pub` 门面转发。
//! 门面只做参数透传，不含业务逻辑，故与 `common` 下其它纯工具（dpi/global 等）同层。

use crate::app::app::Application;
use crate::component::widget::camera::{Camera, CameraFrame};
use crate::component::widget::microphone::Microphone;
use crate::component::widget::network::Network;
use crate::component::widget::usb::Usb;
use crate::component::widget::canvas::Canvas;
use crate::component::widget::common::MessageType;
use crate::component::widget::context_menu::{ContextMenuItem, ContextMenu};
use crate::component::widget::list::List;
use crate::component::widget::menu_bar::MenuBar;
use crate::component::widget::rich_text::RichEditor;
use crate::component::widget::surface::Surface;
use crate::component::widget::tree::Tree;
use crate::component::widget::WidgetRegistry;
use crate::event::Shortcut;
use crate::ui::view::View;
use crate::ui::widget_factory::{ViewRef, WidgetFactory};
use crate::ui::ViewId;
use huiyu_gui_ui::tree::tokenizer::Component;
use once_cell::sync::Lazy;
use std::sync::{Arc, Mutex};

// 摄像头设备列表的返回项：随门面一同导出，调用方不必再深入 `component::widget::camera` 路径取类型。
pub use crate::component::widget::camera::CameraDevice;
// 麦克风/网卡门面的返回项同样随门面导出（见下方「麦克风/网卡」段）。
pub use crate::component::widget::microphone::{
    MicrophoneChunk, MicrophoneDevice, MicrophoneOptions, MicrophoneSink, PermissionState,
};
pub use crate::component::widget::network::{
    NetworkAddress, NetworkChangeListener, NetworkConnectionType, NetworkInterfaceInfo,
    NetworkSnapshot,
};
// USB 设备门面的返回项/回调类型同样随门面导出（见下方「USB 设备」段）。
pub use crate::component::widget::usb::{UsbDeviceInfo, UsbHotplugEvent, UsbHotplugListener};
// 文件对话框模式：随 [`open_native`] 门面一同导出，调用方无需再深入 `component::widget::file_dialog` 取类型。
pub use crate::component::widget::file_dialog::FileDialogMode;

// ==================== 全局默认窗口图标 ====================

/// 进程级默认窗口图标资源路径（标题栏 / Windows 任务栏图标）。
///
/// 建窗时若某窗口 DSL 未声明 `icon`，各平台 backend 回退使用此路径（见 desktop
/// `handler.rs` 的 `with_window_icon`）。空串表示不设默认（用系统默认图标）。
static DEFAULT_WINDOW_ICON: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

/// 设置全局默认窗口图标资源路径（如 `assets/image/xxx.png`）；空串清除。
///
/// 通常在应用装配阶段（`configure`）调用一次，之后所建窗口（未显式声明 `icon` 者）即沿用。
pub fn set_default_window_icon(path: &str) {
    *DEFAULT_WINDOW_ICON.lock().unwrap() = path.to_string();
}

/// 读取全局默认窗口图标资源路径（空串表示未设置）。
pub fn get_default_window_icon() -> String {
    DEFAULT_WINDOW_ICON.lock().unwrap().clone()
}

// ==================== 视图工厂 / 注册表 ====================

/// 通过 `ui_name` 创建一个已注册的视图实例（转发 [`WidgetFactory::create_view`]）。
pub fn create_view(ui_name: &str) -> Option<Box<dyn View>> {
    WidgetFactory::create_view(ui_name)
}

/// 快照全部**编译期已注册**视图的 `ui_name`（已排序，转发 [`WidgetFactory::registered_view_names`]）。
/// 供「以实际注册表为准」的全量自测使用，避免手写名单与被测集合漂移。
pub fn registered_view_names() -> Vec<String> {
    WidgetFactory::registered_view_names()
}

/// 判断指定 `ui_name` 的 `.ui` 根节点是否为 `Window`（转发 [`WidgetFactory::check_ui_is_window_root`]）。
pub fn check_ui_is_window_root(ui_name: &str) -> bool {
    WidgetFactory::check_ui_is_window_root(ui_name)
}

/// 编程式注册一条应用内全局快捷键（转发 [`WidgetFactory::register_global_shortcut`]）。
///
/// `combo` 接受 [`Shortcut`] 枚举（推荐，拼写错误在编译期暴露），也兼容原有 DSL 文本
/// 写法（`"Ctrl+s"` 等，内部经 [`Shortcut::parse`] 解析）。
pub fn register_global_shortcut(combo: impl Into<Shortcut>, handler: &str) {
    WidgetFactory::register_global_shortcut(combo, handler)
}

/// 跨视图共享回调的实现体（导出 [`crate::event::callback::SharedCallback`]）。
/// 命名与 [`register_global_shortcut`] 对齐：都是「装配期登记一次、运行期按名解析」。
pub use crate::event::callback::SharedCallback;

/// 登记一条**跨视图共享**的回调实现。
///
/// 存在的理由：`Include` 只做编译期文本内联，片段 `.ui` 里的 `@click: "mc_close"` 会把
/// `mc_close` 登记进**宿主**视图的路由表，而末端只有「宿主宏生成的分派臂」一种可执行体 ⇒
/// 每个宿主都得抄一份同名转发壳，否则事件发出来了没人接。登记本条后，宿主**不实现**该名字时
/// 框架自动回落到共享实现（自己实现了则**宿主优先**）。完整口径见 `documents/zh/include.md`。
///
/// 需要 `async` 逻辑（弹框、拉数据、发导航）时实现 [`SharedCallback`] 并走本入口；
/// 只有一行的同步逻辑用 [`register_global_callback_fn`] 更短。示例：
/// ```ignore
/// struct McClose;
/// #[async_trait]
/// impl SharedCallback for McClose {
/// async fn handle(&self, _view: &mut dyn View, _event: &Event) {
/// message_center::close().await;
/// }
/// }
/// global_api::register_global_callback("mc_close"std::sync::Arc::new(McClose));
/// ```
pub fn register_global_callback(name: &str, handler: Arc<dyn SharedCallback>) {
    crate::event::callback::register_global_callback(name, handler)
}

/// [`register_global_callback`] 的**同步便捷形态**（无 await 需求的片段逻辑用它即可）：
/// 登记一个当场把宿主模型改完就返回的闭包/函数。
pub fn register_global_callback_fn<F>(name: &str, f: F)
where
    F: Fn(&mut dyn View, &crate::event::Event) + Send + Sync + 'static,
{
    crate::event::callback::register_global_callback_fn(name, f)
}

/// 撤销一条共享回调（热重载 / 单测拆除现场），返回是否确实移除了。
pub fn unregister_global_callback(name: &str) -> bool {
    crate::event::callback::unregister_global_callback(name)
}

/// 当前已登记的共享回调条数（诊断用）。
pub fn global_callback_count() -> usize {
    crate::event::callback::global_callback_count()
}

/// 注册一个视图工厂函数（转发 [`WidgetFactory::register_view_factory`]，`#[view]` 宏展开代码调用）。
pub fn register_view_factory(ui_name: &str, factory: fn() -> Box<dyn View>) {
    WidgetFactory::register_view_factory(ui_name, factory)
}

/// 运行期登记一个「内容视图」（F5，转发 [`WidgetFactory::register_content_view`]）：
/// 把任意 `.ui` 文本以 `ui_name` 注册，之后 [`Application::navigate_to_view`](crate::app::app::Application::navigate_to_view)
/// 即可据此建视图——`Window` 根在支持多窗口的桌面/iOS 上会**新开一个独立顶层窗口**（Web 为新标签页）。
/// 供设计器「打开预览」把当前 `.ui` 作只读顶层窗口呈现，无需预定义 `#[view]` 结构体。
/// 建议每次用**唯一名**（如带计数/时间戳）登记以穿透解析缓存。
pub fn register_content_view(ui_name: &str, ui_str: &str) {
    WidgetFactory::register_content_view(ui_name, ui_str)
}

/// 停靠方位（转发 [`crate::ui::persistent_layer::Dock`]）：供 `configure` 阶段声明常驻层停靠侧与条带厚度。
pub use crate::ui::persistent_layer::Dock;

/// 常驻层停靠锚（转发 [`crate::ui::persistent_layer::LayerAnchor`]）：四边通长条带（`Edge`）、
/// 占用型角落块（`Corner`）或覆盖式自由矩形（`Overlay`， 组）。供
/// [`set_persistent_layer_anchor`]/[`set_persistent_layer_overlay`] 登记。
pub use crate::ui::persistent_layer::{Corner, LayerAnchor, LayerPass};

/// 登记框架级「常驻导航层」（Rail）规格：由框架独占、跨 `navigate_to_view` 不销毁的常驻子视图。
///
/// **多例**：本函数可多次调用登记**多条**常驻层（如左 `Dock::Left(48)` + 顶 `Dock::Top(32)`），
/// 各自独立构建、跨导航均不销毁；同名 `ui_name` 去重（仅更新其停靠方位）。四边条带用本函数，
/// **角落停靠**用 [`set_persistent_layer_anchor`]。真正的 RailView 实例在首次有真实窗口尺寸时由框架
/// 惰性构建（见 [`WidgetFactory::ensure_persistent_layer`]）。
///
/// ⚠ **默认叠加面是「所有窗口 × 所有界面」**（把这条写死）：登记完成后，任何窗口的任何内容
/// 界面都会叠上这条常驻层、内容沿停靠轴内缩。要关掉只有四道口（优先级由高到低）：
/// - **运行期按页即时显隐**：[`set_persistent_visible`]——唯一「调用即见效」
///   的口，压过下面三层，按「窗 × 页」持久登记；
/// - **页面自述（静态首选）**：该内容的 `.ui` 根写 `persistent-layer: none`（等价 `dialog: true`）——解析时
///   自动回报，**无需持有 window_id**，`navigate_to_view` 每次新建的对话框窗自动生效；
/// - **运行期整窗**：[`set_persistent_retained_for_window`]（弹层窗 / 独立预览窗传 `false`）；
/// - **运行期名单**：[`retain_persistent_on`] / [`exclude_persistent_on`]（进程级、逐字匹配，见下）。
///
/// 完整口径与示例见 `documents/zh/application.md` §2.2 与 `documents/zh/container.md` 的 Window 常驻层开关小节。
pub fn set_persistent_layer(ui_name: &str, dock: Dock) {
    WidgetFactory::set_persistent_layer_spec(ui_name, dock)
}

/// 登记任意停靠锚（四边条带 [`LayerAnchor::Edge`] 或占用型角落 [`LayerAnchor::Corner`]）的常驻层规格。
///
/// 与 [`set_persistent_layer`] 同为多例登记（可多次调用、同名去重），差别仅在锚形态：角落块贴窗口某角
/// 放置 `w × h` 矩形、内容沿其所触两边让位。示例见 ReadMe §3.8。
pub fn set_persistent_layer_anchor(ui_name: &str, anchor: LayerAnchor) {
    WidgetFactory::set_persistent_layer_anchor(ui_name, anchor)
}

/// 登记**覆盖式（overlay）**常驻层规格：悬浮于内容之上、内容**不让位**，
/// 事件不走「矩形不相交双发」而按 `pass` 粒度处理（[`LayerPass::Blocking`] 命中优先拦截 /
/// [`LayerPass::Passthrough`] 仅装饰穿透）。
///
/// 矩形 `(x, y, w, h)` 为窗口逻辑像素、随 resize 夹到窗口内；`w`/`h` 传 `f32::INFINITY`
/// 表示沿该轴拉伸到窗口边（如全宽半透明顶条 = `set_persistent_layer_overlay("ui/banner", 0., 0., f32::INFINITY, 32., Blocking)`）。
/// 与 [`set_persistent_layer`] 同为多例登记：同屏可并存「贴边让位 rail（双发）+ 覆盖条（命中优先）」（F2）。
pub fn set_persistent_layer_overlay(ui_name: &str, x: f32, y: f32, w: f32, h: f32, pass: LayerPass) {
    WidgetFactory::set_persistent_layer_anchor(ui_name, LayerAnchor::overlay_pass(x, y, w, h, pass))
}

/// 登记一条「内容视图 → 常驻层高亮项」映射（configure 阶段调用，同名 `ui_name` 去重）。
///
/// rail 上按钮统一挂 `active-group: "nav"` 并以 `active-value` 作项 key；导航到某内容视图时，
/// 框架经 `sync_persistent_active` 查本表点亮对应按钮。视图与按钮的对应关系属**应用业务约定**，
/// 由应用自行登记，框架不再内置任何具体视图名映射。示例：
/// ```ignore
/// global_api::register_rail_active_key("ui/welcome", "welcome");
/// global_api::register_rail_active_key("ui/settings", "tools");
/// ```
pub fn register_rail_active_key(ui_name: &str, key: &'static str) {
    crate::ui::persistent_layer::register_rail_active_key(ui_name, key)
}

/// 登记常驻层**白名单**保留策略：rail 只显示在 `ui_names` 列出的内容界面，其余界面不显示。
///
/// 名单口径（写死）：**进程级**（不区分窗口）、按内容界面的 `.ui` 名**逐字**匹配
///（与 `#[view]` 里的资源路径同源、**不带 .ui 后缀**），多一个少一个都不报错；某界面若自己在
/// DSL 里写了 `persistent-layer`，那份声明**压过**本名单 ⇒ 对话框页请优先用 DSL，不要再往这里追加名字。
///
/// 「不显示」同时作用于三链路：①不渲染叠加；②内容内缩让位**取消**（内容铺满整窗、不留白条）；
/// ③鼠标事件不再发给 rail。与 [`exclude_persistent_on`] **互斥**、后设覆盖先设；未登记任何
/// retain/exclude 时默认**全部界面显示**（零回归）。定位为 `configure`/装配期登记，运行期改动
/// 在下一次导航 / resize / 整树重排生效。示例：
/// ```ignore
/// global_api::set_persistent_layer("ui/rail", Dock::Left(48.0));
/// global_api::retain_persistent_on(&["ui/home", "ui/settings"]); // 仅这两个界面显示 rail
/// ```
pub fn retain_persistent_on(ui_names: &[&str]) {
    WidgetFactory::retain_persistent_on(ui_names)
}

/// 登记常驻层**黑名单**保留策略：除 `ui_names` 列出的内容界面外，其余界面都显示 rail。
///
/// 语义与 [`retain_persistent_on`] 对称（不显示界面同样取消叠加 / 内缩 / 事件三链路）；与后者
/// **互斥**、后设覆盖先设。示例：登录页不显示常驻条、内容铺满整窗：
/// ```ignore
/// global_api::set_persistent_layer("ui/rail", Dock::Left(48.0));
/// global_api::exclude_persistent_on(&["ui/login"]); // 除登录页外都显示 rail
/// ```
pub fn exclude_persistent_on(ui_names: &[&str]) {
    WidgetFactory::exclude_persistent_on(ui_names)
}

/// 清除常驻层保留策略、恢复到**全部界面显示**（回到 [`retain_persistent_on`]/[`exclude_persistent_on`] 均未登记时的默认态）。
///
/// 只动**进程级**默认策略；窗口级覆盖需逐个 [`clear_persistent_retention_for_window`]。
pub fn clear_persistent_retention() {
    WidgetFactory::clear_persistent_retention()
}

// ---------- 常驻层的**窗口级**显示门控（多窗场景，仅 Rust API，DSL 不暴露） ----------
//
// 为何要按窗区分：`set_persistent_layer` 登记的 rail 是**进程单例**（一个 ui_name 一份 widget 树、
// 一份几何），而一个应用可以同时开着主窗与弹层/独立预览窗。只有「窗口级显示门控 + 按窗过滤
// rail 重排」两件都做齐，才能避免一个不显示 rail 的窗口拿自己的尺寸去重排那条共享 rail（旧版串扰根因）。
//
// `window` 取 **winit 运行期窗口 id**（`u64`）：可用 [`get_current_window_id`]（回调体内常取这个）、
// [`get_focused_window_id`]、[`get_all_window_ids`] 或 [`get_window_id_by_view_id`] 拿到。窗口关闭时
// 框架自动回收其条目（id 会被 OS 复用，不回收会让新窗继承旧策略）。

/// **窗口级**总开关：`retained=false` ⇒ `window` 这个窗口任何页面都不显示常驻层（内容铺满整窗、
/// 不给 rail 让位、rail 也不吃它的鼠标），`true` ⇒ 该窗全部页面都显示。典型用法：弹层窗/独立
/// 预览窗不要侧边导航条。示例：
/// ```ignore
/// if let Some(w) = global_api::get_current_window_id() {
/// global_api::set_persistent_retained_for_window(w, false);
/// }
/// ```
/// 与进程级 [`retain_persistent_on`] 是**覆盖**而非求交：该窗一旦登记，其判定不再看全局策略。
pub fn set_persistent_retained_for_window(window: u64, retained: bool) {
    WidgetFactory::set_persistent_retained_for_window(window, retained)
}

/// **运行期按页即时显隐**常驻层：在「`window` 窗 × 当前内容界面
/// `view_id`」维度命令式收起（`false`）/ 展开（`true`）rail，**调用即见效**——内部登记运行期覆盖
/// 后当场完成内容内缩重排（收起：回收铺满；展开：让位内缩）与全量渲染请求（清残影），
/// 无需业务再触发导航 / resize。覆盖压过窗口级 / DSL / 进程级三层，按页持久（重新导航回该页
/// 保持该态）；`window` 传 `None` 自动反查所在窗。转发
/// [`WidgetFactory::set_persistent_visible`]，签名与回调示例见那里。示例：
/// ```ignore
/// #[callback]
/// async fn nav_toggle_rail(&mut self, _event: &Event) {
/// let w = global_api::get_current_window_id();
/// let shown = global_api::is_persistent_retained_for_view(w, self.view_id);
/// global_api::set_persistent_visible(w, self.view_id, !shown).await;
/// }
/// ```
pub async fn set_persistent_visible(window: Option<u64>, view_id: ViewId, visible: bool) -> bool {
    WidgetFactory::set_persistent_visible(window, view_id, visible).await
}

/// 查询「`window` 窗 × 内容视图 `view_id`」此刻**生效**的常驻层显隐判定（四层短路后的结果，
/// 与渲染叠加 / 内容内缩 / 事件收件三链路同一口径）。做「收起/展开」切换按钮的现值读取用。
pub fn is_persistent_retained_for_view(window: Option<u64>, view_id: ViewId) -> bool {
    WidgetFactory::is_persistent_retained_for_view(window, view_id)
}

/// **窗口级**白名单：`window` 里 rail 只在 `ui_names` 列出的内容界面显示（语义同
/// [`retain_persistent_on`]，但只影响这一窗）。
pub fn retain_persistent_on_window(window: u64, ui_names: &[&str]) {
    WidgetFactory::retain_persistent_on_window(window, ui_names)
}

/// **窗口级**黑名单：`window` 里除 `ui_names` 外的内容界面都显示 rail（语义同
/// [`exclude_persistent_on`]，但只影响这一窗）。
pub fn exclude_persistent_on_window(window: u64, ui_names: &[&str]) {
    WidgetFactory::exclude_persistent_on_window(window, ui_names)
}

/// 摘除某窗的**窗口级**策略，使其回落进程级默认策略（= 引入本特性前该窗的行为）。
/// 窗口销毁时框架已自动调用，通常无需手动清理。
pub fn clear_persistent_retention_for_window(window: u64) {
    WidgetFactory::clear_persistent_retention_for_window(window)
}


// ==================== 视图注册表查询 ====================

/// 取指定视图的 `ViewRef` 句柄（转发 [`WidgetFactory::get_view_ref`]）。
pub fn get_view_ref(view_id: ViewId) -> Option<ViewRef> {
    WidgetFactory::get_view_ref(view_id)
}

// ====================  跨视图读写模型 ====================

/// [`with_view`] / [`with_view_mut`] 的失败原因。
///
/// 为什么不用 `Option` 一把梭： 抱怨的正是「拼错一半就是静默不刷新」。跨视图
/// downcast 有三种完全不同的成因（视图已关 / 视图没提供类型识别口 / 类型认错了），
/// 混成一个 `None` 就等于让调用方继续靠读框架源码定位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewAccessError {
    /// 该 `view_id` 不在全局视图注册表里（视图已销毁，或 id 记错 / 被复用）。
    NotRegistered,
    /// 目标视图**没有实现** [`View::as_any`]：手写 `impl View` 的类型走 trait 缺省 `None`。
    /// 用 `#[view]` 宏声明的视图不会落到这一档（宏代生 `Some(self)`）。
    NoTypeIdentity,
    /// 类型不匹配：该视图的模型不是 `T`（同名视图换过实现、或 id 指向了别的页面）。
    TypeMismatch,
}

/// **只读**地访问某个视图的模型对象（按其具体结构体类型 `T`）。
///
/// 典型用途：A 页要判断「B 页是否还有未保存的编辑」——`get_field` 只能拿到标量字符串，
/// 而判据藏在 B 页的 `Vec<Row>` / 嵌套结构里。写入用 [`with_view_mut`]。
pub async fn with_view<T, F, R>(view_id: ViewId, f: F) -> Result<R, ViewAccessError>
where
    T: std::any::Any + Send,
    F: FnOnce(&T) -> R + Send,
    R: Send,
{
    let view_ref = WidgetFactory::get_view_ref(view_id).ok_or(ViewAccessError::NotRegistered)?;
    let guard = view_ref.lock().await;
    let any = guard.as_any().ok_or(ViewAccessError::NoTypeIdentity)?;
    any.downcast_ref::<T>().ok_or(ViewAccessError::TypeMismatch).map(f)
}

/// **跨视图写模型**的唯一正门：取到目标视图的模型 `T`，在闭包里直接改它的字段。
///
/// 需求形态：「A 窗做完一件事，改 B 窗那一行」——列表的行是 `Vec<CaseRow>`，
/// 而 `View` 侧只有吃标量的 `set_field(&str, &str)`，跨视图写集合此前入口为零，业务只能
/// 自己「入队 + 顶门 + 催脏渲染」去换一次 `on_update`（那三步依赖 `app.rs` 的私有渲染时序，
/// 框架一改就静默失效）。本门面 + `#[view]` 宏代生的 [`View::as_any_mut`] 把那条通路
/// 收编成一次调用：
/// ```ignore
/// // 提交成功后，在查看器的回调里直接刷列表页那一行（不必自己导航、不必自己催刷）
/// let _ = global_api::with_view_mut::<CaseManageView, _, _>(list_view_id, |v| {
/// if let Some(row) = v.rows.iter_mut().find(|r| r.id == case_id) {
/// row.status = "已诊断".to_string();
/// }
/// }).await;
/// global_api::request_data_sync(list_view_id);   // 交泵回灌，页码原地不动
/// ```
///
/// **取锁语义是「必达」而非「让路」**：这里 `lock().await` 而不是 `try_lock`——改数据属于
/// [`WidgetFactory::lock_for_render`] 分类里的「结果不可丢路径」（渲染跳一帧有下一帧补，
/// 这行状态改晚了就是改丢了）。框架侧统一 try_lock 的那些站点是渲染/取值路径，别拿来当先例。
///
/// ⚠ **锁环警告**（本函数唯一真实的坑）：`#[callback]` 回调体在整轮内**持着自己视图的锁**，
/// 在此 `await` 目标视图的锁即「持 A 等 B」。若 B 页的回调同时又 `with_view_mut(A)`，两任务
/// 互等 ⇒ 死锁（表现为两个页面一起卡住，不是崩溃）。两条规避任选其一：
/// - **单向依赖**：约定只由「发起方」写「接收方」，接收方不回写发起方；
/// - **只投递意图**：改不动就退化成 [`request_view_update`] + 对端 `on_update` 里自己消费
///   （该路径全程不取对端锁，天然无环）。
///
/// 返回值：闭包的产出原样交出；三种失败原因见 [`ViewAccessError`]。改完模型**不会**自动
/// 回灌视图——视图重绘由调用方按需要 [`request_data_sync`] / [`request_view_update`] 触发
/// （不在本函数里偷偷做，是因为「改一行」有时要连着改五处再一起刷）。
///
/// [`request_view_update`]: crate::common::global_api::request_view_update
pub async fn with_view_mut<T, F, R>(view_id: ViewId, f: F) -> Result<R, ViewAccessError>
where
    T: std::any::Any + Send,
    F: FnOnce(&mut T) -> R + Send,
    R: Send,
{
    let view_ref = WidgetFactory::get_view_ref(view_id).ok_or(ViewAccessError::NotRegistered)?;
    let mut guard = view_ref.lock().await;
    let any = guard.as_any_mut().ok_or(ViewAccessError::NoTypeIdentity)?;
    any.downcast_mut::<T>().ok_or(ViewAccessError::TypeMismatch).map(f)
}

/// 按 `ui_name` 反查**当前存活**视图的 id（未注册返回 `None`）。
///
/// 跨视图写模型的前置步骤：`view_id` 是 `u64`，会被 OS/注册表复用，业务把 id 存下来隔了
/// 一轮导航再用即可能指向另一个页面。故**取 id 时按 ui_name 现查**，别只信缓存的 id
/// （ 绕过段里 `note_list_view()` + `view_ui_name` 复核那对组合的框架版）。
pub fn view_id_by_ui_name(ui_name: &str) -> Option<ViewId> {
    WidgetFactory::view_id_by_ui_name(ui_name)
}

/// 同步版取视图组件注册表（转发 [`WidgetFactory::get_widget_registry_sync`]）。
pub fn get_widget_registry_sync(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
    WidgetFactory::get_widget_registry_sync(view_id)
}

/// 异步版取视图组件注册表（转发 [`WidgetFactory::get_widget_registry`]）。
pub async fn get_widget_registry(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
    WidgetFactory::get_widget_registry(view_id).await
}

// ====================  事件冒泡阻断（代码通道，与 DSL `stop-propagation` 折叠同一配置） ====================

/// 事件类型（转发 [`crate::event::EventType]）：[`set_widget_stop_propagation`] 的入参元素类型，
/// 随门面一同导出，用户侧无需再深入 `crate::event` 取类型（与 `Dock`/`LayerAnchor` 同款约定）。
pub use crate::event::EventType;

/// 运行期给某视图的某组件登记「冒泡阻断」范围（DSL `stop-propagation` 的**动态版**，可反复覆盖）。
///
/// `events` 为空切片 = 阻断全部可冒泡事件；否则仅阻断列出的事件类型（如 `&[EventType::Click]`）。
/// 与 DSL 通道折叠到注册表同一 `stop_propagation_config`，判据唯一；冒泡检测据此决定命中后是否
/// 仍向父链上抛祖先同型事件。装配期或任意拿到 `view_id` 处皆可调用。示例：
/// ```ignore
/// global_api::set_widget_stop_propagation(view_id, btn_id, &[EventType::Click]);
/// ```
pub fn set_widget_stop_propagation(view_id: ViewId, widget_id: u64, events: &[EventType]) {
    WidgetFactory::set_widget_stop_propagation(view_id, widget_id, events)
}

/// 撤销某组件的冒泡阻断预设（[`set_widget_stop_propagation`] 的反操作），回到「照旧上抛父链」。
pub fn clear_widget_stop_propagation(view_id: ViewId, widget_id: u64) {
    WidgetFactory::clear_widget_stop_propagation(view_id, widget_id)
}

// ==================== 单节点增量更新（P1-4） ====================

/// 单节点增量更新：直接在当前 widget 实例上应用一批几何/显示类属性，不重解析 DSL 文本。
///
/// 首期支持：`x` / `y` / `width` / `height` / `visible` / `opacity`。成功返回 `true`
/// （已标脏、请求重绘；改尺寸且父容器为布局容器时已标记父布局待重排）；
/// 任一属性不受支持、值非法或 widget id 不存在则返回 `false` 且不改树，
/// 调用方应回退整篇重建路径（如 `update_region`）。
/// ```ignore
/// if !global_api::patch_widget_attrs(wid, &[("x", "120"), ("y", "64")]) {
///     // 回退整篇重建
/// }
/// ```
pub fn patch_widget_attrs(widget_id: u64, attrs: &[(&str, &str)]) -> bool {
    WidgetFactory::patch_widget_attrs(widget_id, attrs)
}

/// 按「DSL `id:` 根节点 + 子索引路径」在指定视图中查出对应 widget id（配合
/// [`patch_widget_attrs`] 使用；如 designer 预览插槽 `preview_slot` 下的节点）。
/// 路径每段是父节点 `children` 下标；查不到或未进主注册表返回 `None`。
pub fn widget_id_at_dsl_path(view_id: ViewId, root_dsl_id: &str, path: &[usize]) -> Option<u64> {
    WidgetFactory::widget_id_at_dsl_path(view_id, root_dsl_id, path)
}

/// 按「DSL `id:` 根节点 + 子索引路径」取对应 widget 的当前绝对几何 `(x, y, width, height)`。
///
/// 配合 [`patch_widget_attrs`] 做增量更新：调用方以按下时的几何为基准、叠加文档增量换算
/// 目标几何（可抹平布局流偏移/缩放倍率等差异）。查不到返回 `None`。
pub fn widget_geometry_at_dsl_path(
    view_id: ViewId,
    root_dsl_id: &str,
    path: &[usize],
) -> Option<(f32, f32, f32, f32)> {
    WidgetFactory::widget_geometry_at_dsl_path(view_id, root_dsl_id, path)
}

// ==================== 拖放指示层 Overlay 原语（P1-6） ====================

pub use crate::component::widget::widget_trait::DropIndicatorStyle;

/// 设置/更新**当前视图**的框架内建拖放指示层（插入线或半透明 ghost 候选框）。
///
/// 走装饰型 Overlay 通路：恒绘于所有普通组件之上，但对点击/悬停/右键全部透明（不吞事件）；
/// `rect = None` 或零面积等价于清除。松手/拖放取消/失配收尾时框架自动清除。
/// ```ignore
/// global_api::set_drop_indicator(Some((100.0, 200.0, 180.0, 2.0)), DropIndicatorStyle::default());
/// ```
pub fn set_drop_indicator(rect: Option<(f32, f32, f32, f32)>, style: DropIndicatorStyle) {
    let Some(view_id) = get_current_view_id() else { return };
    set_drop_indicator_in_view(view_id, rect, style);
}

/// 指定视图版 [`set_drop_indicator`]（无当前视图/明确持有 `view_id` 时使用）。
pub fn set_drop_indicator_in_view(
    view_id: ViewId,
    rect: Option<(f32, f32, f32, f32)>,
    style: DropIndicatorStyle,
) {
    let Some(reg) = get_widget_registry_sync(view_id) else { return };
    if let Ok(mut r) = reg.lock() {
        r.set_drop_indicator(rect, style);
    }
    request_redraw_for_view(view_id);
}

/// 清除**当前视图**的拖放指示层（[`set_drop_indicator`] 传 `None` 的便捷入口）。
pub fn clear_drop_indicator() {
    let Some(view_id) = get_current_view_id() else { return };
    clear_drop_indicator_in_view(view_id);
}

/// 指定视图版 [`clear_drop_indicator`]。
pub fn clear_drop_indicator_in_view(view_id: ViewId) {
    let Some(reg) = get_widget_registry_sync(view_id) else { return };
    if let Ok(mut r) = reg.lock() {
        r.clear_drop_indicator();
    }
    request_redraw_for_view(view_id);
}

// ==================== 辅助线 Overlay 原语（P2-8） ====================

pub use crate::component::widget::widget_trait::{GuideAxis, GuideLineStyle};

/// 设置/更新**当前视图**的框架内建辅助线层（拖拽吸附参考线）。
///
/// `lines` 为 `(方向, 坐标)` 列表（与 `viewport` 同坐标系，窗口/区域坐标）；`viewport = None`
/// 取整窗。走装饰型 Overlay 通路：恒绘于所有普通组件之上，但对点击/悬停/右键/悬停短路全部
/// 透明（不吞事件）；传空列表等价于清除。拖拽松手/取消/失配收尾时框架自动清除。
/// ```ignore
/// global_api::set_guide_lines(&[(GuideAxis::Vertical, 120.0)], None, GuideLineStyle::default());
/// ```
pub fn set_guide_lines(
    lines: &[(GuideAxis, f32)],
    viewport: Option<(f32, f32, f32, f32)>,
    style: GuideLineStyle,
) {
    let Some(view_id) = get_current_view_id() else { return };
    set_guide_lines_in_view(view_id, lines, viewport, style);
}

/// 指定视图版 [`set_guide_lines`]（无当前视图/明确持有 `view_id` 时使用）。
pub fn set_guide_lines_in_view(
    view_id: ViewId,
    lines: &[(GuideAxis, f32)],
    viewport: Option<(f32, f32, f32, f32)>,
    style: GuideLineStyle,
) {
    let Some(reg) = get_widget_registry_sync(view_id) else { return };
    if let Ok(mut r) = reg.lock() {
        r.set_guide_lines(lines, viewport, style);
    }
    request_redraw_for_view(view_id);
}

/// 清除**当前视图**的辅助线层。
pub fn clear_guide_lines() {
    let Some(view_id) = get_current_view_id() else { return };
    clear_guide_lines_in_view(view_id);
}

/// 指定视图版 [`clear_guide_lines`]。
pub fn clear_guide_lines_in_view(view_id: ViewId) {
    let Some(reg) = get_widget_registry_sync(view_id) else { return };
    if let Ok(mut r) = reg.lock() {
        r.clear_guide_lines();
    }
    request_redraw_for_view(view_id);
}

// ==================== 整帧离屏导出（P2-10） ====================

/// 把**当前视图**的整帧（内容树 + 常驻层 + 全部 Overlay：下拉/弹层/拖放指示/辅助线/
/// 徽标/通知）离屏合成并写为 PNG。
///
/// 供自动化截图取证使用（替代平台 `CopyFromScreen`）：跨平台走同一软渲光栅路径，
/// 不依赖窗口句柄、不改写屏幕渲染器的帧缓冲与脏区记账。返回 `true` = 写盘成功；
/// 无当前窗口/视图未注册/尺寸为 0/路径不可写一律返回 `false`（绝不 panic）。
/// ```ignore
/// global_api::export_frame("target/screenshot.png");
/// ```
pub fn export_frame(path: &str) -> bool {
    let Some(view_id) = get_current_view_id() else {
        tracing::warn!("export_frame: 无当前视图（headless 或尚未建窗），导出跳过");
        return false;
    };
    export_frame_in_view(view_id, path)
}

/// 指定视图版 [`export_frame`]（明确持有 `view_id` 时使用）。
pub fn export_frame_in_view(view_id: ViewId, path: &str) -> bool {
    crate::common::frame_export::export_view_frame(view_id, path)
}

/// 指定视图版整帧导出到**非预乘 RGBA8**（不写盘）：返回 `(物理宽, 物理高, 像素)`。
///
/// 与 [`export_frame_in_view`] 同一条合成序列，供自动化直接取像素比对（免 PNG 编解码）。
/// 视图未注册/尺寸为 0/超面积上限返回 `None`。
pub fn export_frame_rgba(view_id: ViewId) -> Option<(u32, u32, Vec<u8>)> {
    crate::common::frame_export::render_view_frame_rgba(view_id, None)
}

/// 在**回调体内**即时阻断当前事件继续向父链冒泡（按条件拦截的编程式入口）。
///
/// handler 形参为 `&Event`（不可变），无法直接改事件字段，故走本进程级即时标志。仅在**串行兜底路径**
/// （无 TaskOps 槽位、回调就地跑完，如 core 单测/headless）能即时生效——并发回调路径下祖先事件已先行
/// 入队、同轮无法回收。需要**确定性**阻断时请优先用 [`set_widget_stop_propagation`] 或 DSL `stop-propagation`。
/// 依「回调派发链路」锁序约束，须在 UI 线程回调作用域内调用，不得跨 await 持视图锁。示例：
/// ```ignore
/// #[callback]
/// async fn on_confirm(&mut self, event: &Event) {
/// if self.edit_mode { global_api::stop_current_propagation(); }
/// }
/// ```
pub fn stop_current_propagation() {
    WidgetFactory::stop_current_propagation()
}


/// 取指定视图的组件列表快照（转发 [`WidgetFactory::get_view_components`]）。
pub fn get_view_components(view_id: ViewId) -> Option<Vec<Component>> {
    WidgetFactory::get_view_components(view_id)
}

/// 标记指定视图首帧已渲染（转发 [`WidgetFactory::set_first_render_done`]）。
pub fn set_first_render_done(view_id: ViewId) {
    WidgetFactory::set_first_render_done(view_id)
}

/// 查询指定视图的窗口逻辑尺寸 `(宽, 高)`（转发 [`WidgetFactory::view_window_size`]）。
pub fn view_window_size(view_id: ViewId) -> Option<(f32, f32)> {
    WidgetFactory::view_window_size(view_id)
}

// ====================  键盘焦点导航门面（调试 / 无头测试用） ====================

/// 焦点沿 Tab 链**向前**移动一格（当前视图；环绕）。返回移动后的焦点 widget id（空链返 `None`）。
///
/// 说明：Tab 键的**生产路径**在 `WidgetRegistry::handle_key_event`（app.rs 派发、失焦件的
/// `@blur/@change` 走完整业务链）；本门面为**调试/无头测试**提供直接移焦入口，会请求一次重绘
/// 以刷新焦点环，但**不**派发失焦件的事件（无 app 事件循环）。需完整语义请用键盘 Tab。
pub fn focus_next() -> Option<u64> {
    let view_id = get_current_view_id()?;
    let reg = get_widget_registry_sync(view_id)?;
    let next = {
        let mut r = reg.lock().ok()?;
        r.focus_next();
        r.focused_widget_id()
    };
    request_redraw_for_view(view_id);
    next
}

/// 焦点沿 Tab 链**向后**移动一格（Shift-Tab 语义，当前视图；环绕）。见 [`focus_next`] 说明。
pub fn focus_prev() -> Option<u64> {
    let view_id = get_current_view_id()?;
    let reg = get_widget_registry_sync(view_id)?;
    let prev = {
        let mut r = reg.lock().ok()?;
        r.focus_prev();
        r.focused_widget_id()
    };
    request_redraw_for_view(view_id);
    prev
}

/// 读**当前视图**的中心焦点 widget id（`None`=无焦点）。见 [`focus_next`]。
pub fn focused_widget_id() -> Option<u64> {
    let view_id = get_current_view_id()?;
    let reg = get_widget_registry_sync(view_id)?;
    reg.lock().ok().and_then(|r| r.focused_widget_id())
}

// ====================  无障碍树查询门面（仅数据面）====================

/// 查询指定视图的**无障碍树**（源组件树的结构投影，见 [`crate::component::widget::a11y::A11yNode`]）。
///
/// 遍历该视图折叠完毕的源树：命中 `accessible-hidden: true` 的节点连同子树**不进树**（判据 4）；
/// `role` 取 `accessible-role` 否则按标签默认映射；`name` 取 `accessible-name` 否则回退
/// `text`/`label`/`title`；禁用件带 `enabled: false` 状态位、仍进树。
/// **仅数据面**——不驱动任何平台原生无障碍桥（UIA / AX / ATK 显式不做，属 roadmap 边界）。视图未注册时返回空 `Vec`。
pub fn query_accessibility_tree(view_id: ViewId) -> Vec<crate::component::widget::a11y::A11yNode> {
    let Some(reg) = get_widget_registry_sync(view_id) else {
        return Vec::new();
    };
    reg.lock().map(|r| r.query_accessibility_tree()).unwrap_or_default()
}

// ==================== 浮层 / 弹窗按 ui_name 派发 ====================

/// 通过 ui_name 显示 Popup（转发 [`WidgetFactory::show_popup_by_ui_name`]）。
pub fn show_popup_by_ui_name(ui_name: &str) {
    WidgetFactory::show_popup_by_ui_name(ui_name)
}

/// 通过 ui_name 显示 Dialog（转发 [`WidgetFactory::show_dialog_by_ui_name`]）。
pub fn show_dialog_by_ui_name(ui_name: &str) {
    WidgetFactory::show_dialog_by_ui_name(ui_name)
}

/// 按 Dialog 的 `name` 显示对话框（转发 [`WidgetFactory::show_dialog_by_name`]）。
/// DSL 里给 Dialog 写 `name: "xxx"` 即可用本入口按名打开（区别于忽略名称的 [`show_dialog_by_ui_name`]）。
pub fn show_dialog_by_name(name: &str) {
    WidgetFactory::show_dialog_by_name(name)
}

/// 按 Dialog 的 `name` 隐藏对话框（转发 [`WidgetFactory::hide_dialog_by_name`]）。
pub fn hide_dialog_by_name(name: &str) {
    WidgetFactory::hide_dialog_by_name(name)
}

/// 按 Dialog 的 `name` 切换对话框显隐（转发 [`WidgetFactory::toggle_dialog_by_name`]）。
pub fn toggle_dialog_by_name(name: &str) {
    WidgetFactory::toggle_dialog_by_name(name)
}

/// 通过 ui_name 显示 Drawer 侧滑抽屉（转发 [`WidgetFactory::show_drawer_by_ui_name`]）。
pub fn show_drawer_by_ui_name(ui_name: &str) {
    WidgetFactory::show_drawer_by_ui_name(ui_name)
}

/// 通过 ui_name 隐藏 Drawer 侧滑抽屉（转发 [`WidgetFactory::hide_drawer_by_ui_name`]）。
pub fn hide_drawer_by_ui_name(ui_name: &str) {
    WidgetFactory::hide_drawer_by_ui_name(ui_name)
}

/// 按 FloatLayout 的 `name` 显示悬浮窗（转发 [`WidgetFactory::show_float_layout_by_name`]）。
pub fn show_float_layout_by_name(name: &str) {
    WidgetFactory::show_float_layout_by_name(name)
}

/// 按 FloatLayout 的 `name` 隐藏悬浮窗（转发 [`WidgetFactory::hide_float_layout_by_name`]）。
pub fn hide_float_layout_by_name(name: &str) {
    WidgetFactory::hide_float_layout_by_name(name)
}

/// 按 FloatLayout 的 `name` 切换悬浮窗显隐（转发 [`WidgetFactory::toggle_float_layout_by_name`]）。
pub fn toggle_float_layout_by_name(name: &str) {
    WidgetFactory::toggle_float_layout_by_name(name)
}

/// 按 SpeedDial 的 `name` 显示悬浮按钮（转发 [`WidgetFactory::show_speed_dial_by_name`]）。
/// 声明式等价写法为 `visible: {{字段}}`（由框架在绑定重放中自动同步），本命令式入口供
/// 无法用模型字段表达的临时触发场景使用。
pub fn show_speed_dial_by_name(name: &str) {
    WidgetFactory::show_speed_dial_by_name(name)
}

/// 按 SpeedDial 的 `name` 隐藏悬浮按钮（转发 [`WidgetFactory::hide_speed_dial_by_name`]）。
pub fn hide_speed_dial_by_name(name: &str) {
    WidgetFactory::hide_speed_dial_by_name(name)
}

/// 按 SpeedDial 的 `name` 切换悬浮按钮显隐（转发 [`WidgetFactory::toggle_speed_dial_by_name`]）。
/// 常规“按页/按状态显隐”请优先用 DSL 的 `visible: {{字段}}` 声明式绑定，避免逐帧命令式比对。
pub fn toggle_speed_dial_by_name(name: &str) {
    WidgetFactory::toggle_speed_dial_by_name(name)
}

/// 按 Dropdown 的 `name` 显示下拉菜单（展开面板并注册 Overlay，转发 [`WidgetFactory::show_dropdown_by_name`]）。
/// 声明式等价写法为 `is_expanded: {{字段}}`（由框架在绑定重放中自动同步），本命令式入口供
/// 无法用模型字段表达的临时触发场景使用。
pub fn show_dropdown(name: &str) {
    WidgetFactory::show_dropdown_by_name(name)
}

/// 按 Dropdown 的 `name` 隐藏下拉菜单（收起面板并注销 Overlay，转发 [`WidgetFactory::hide_dropdown_by_name`]）。
pub fn hide_dropdown(name: &str) {
    WidgetFactory::hide_dropdown_by_name(name)
}

/// 按 Dropdown 的 `name` 切换下拉菜单显隐（转发 [`WidgetFactory::toggle_dropdown_by_name`]）。
/// 常规“按页/按状态显隐”请优先用 DSL 的 `is_expanded: {{字段}}` 声明式绑定，避免逐帧命令式比对。
pub fn toggle_dropdown(name: &str) {
    WidgetFactory::toggle_dropdown_by_name(name)
}

/// 通过 ui_name 显示 MessageBox（转发 [`WidgetFactory::show_message_box_by_ui_name`]）。
pub fn show_message_box_by_ui_name(ui_name: &str) {
    WidgetFactory::show_message_box_by_ui_name(ui_name)
}

/// 通过 ui_name 显示 ProgressDialog（转发 [`WidgetFactory::show_progress_dialog_by_ui_name`]）。
pub fn show_progress_dialog_by_ui_name(ui_name: &str) {
    WidgetFactory::show_progress_dialog_by_ui_name(ui_name)
}

/// 通过 ui_name 显示 AnimalDialog（转发 [`WidgetFactory::show_animal_dialog_by_ui_name`]）。
pub fn show_animal_dialog_by_ui_name(ui_name: &str) {
    WidgetFactory::show_animal_dialog_by_ui_name(ui_name)
}

/// 在指定窗口坐标弹出名为 `name` 的上下文菜单（转发 [`WidgetFactory::show_context_menu`]）。
pub fn show_context_menu(name: &str, x: f32, y: f32) -> bool {
    WidgetFactory::show_context_menu(name, x, y)
}

/// 按 ui_name 隐藏当前 Popup（[`show_popup_by_ui_name`] 的反操作，转发 [`WidgetFactory::hide_popup_by_ui_name`]）。
pub fn hide_popup_by_ui_name(ui_name: &str) {
    WidgetFactory::hide_popup_by_ui_name(ui_name)
}

/// 按 ui_name 隐藏当前 Dialog（[`show_dialog_by_ui_name`] 的反操作，转发 [`WidgetFactory::hide_dialog_by_ui_name`]）。
pub fn hide_dialog_by_ui_name(ui_name: &str) {
    WidgetFactory::hide_dialog_by_ui_name(ui_name)
}

/// 按 ui_name 打开文件对话框（转发 [`WidgetFactory::show_file_dialog_by_ui_name`]）。
pub fn show_file_dialog_by_ui_name(ui_name: &str) {
    WidgetFactory::show_file_dialog_by_ui_name(ui_name)
}

// ==================== Canvas 分发 / 只读 ====================

/// 遍历所有视图的全部 Canvas 分发绘制并自动重绘（转发 [`WidgetFactory::update_all_canvases`]）。
pub fn update_all_canvases<F>(f: F) -> usize
where
    F: FnMut(&mut Canvas),
{
    WidgetFactory::update_all_canvases(f)
}

/// [`update_all_canvases`] 的增量变体（转发 [`WidgetFactory::update_all_canvases_incremental`]）。
pub fn update_all_canvases_incremental<F>(f: F) -> usize
where
    F: FnMut(&mut Canvas),
{
    WidgetFactory::update_all_canvases_incremental(f)
}

/// [`update_all_canvases`] 的限定视图变体（转发 [`WidgetFactory::update_canvases_in_view`]）。
pub fn update_canvases_in_view<F>(view_id: ViewId, f: F) -> usize
where
    F: FnMut(&mut Canvas),
{
    WidgetFactory::update_canvases_in_view(view_id, f)
}

/// [`update_canvases_in_view`] 的增量变体（转发 [`WidgetFactory::update_canvases_in_view_incremental`]）。
pub fn update_canvases_in_view_incremental<F>(view_id: ViewId, f: F) -> usize
where
    F: FnMut(&mut Canvas),
{
    WidgetFactory::update_canvases_in_view_incremental(view_id, f)
}

/// 只读查询指定 `id` 的 Canvas 状态（转发 [`WidgetFactory::read_canvas_by_id`]）。
pub fn read_canvas_by_id<R, F>(id: &str, f: F) -> Option<R>
where
    F: FnMut(&Canvas) -> R,
{
    WidgetFactory::read_canvas_by_id(id, f)
}

/// [`read_canvas_by_id`] 的限定视图变体（转发 [`WidgetFactory::read_canvas_by_id_in_view`]）。
pub fn read_canvas_by_id_in_view<R, F>(view_id: ViewId, id: &str, f: F) -> Option<R>
where
    F: FnMut(&Canvas) -> R,
{
    WidgetFactory::read_canvas_by_id_in_view(view_id, id, f)
}

/// 限定某 ui_name 视图内的 Canvas 分发绘制（转发 [`WidgetFactory::update_canvas_by_ui_name`]）。
pub fn update_canvas_by_ui_name<F>(ui_name: &str, f: F) -> bool
where
    F: FnMut(&mut Canvas),
{
    WidgetFactory::update_canvas_by_ui_name(ui_name, f)
}

/// 为指定 `id` 的 Canvas 登记一个脏矩形（局部重绘，转发 [`WidgetFactory::set_canvas_damage_rect`]）。
pub fn set_canvas_damage_rect(id: &str, x: f32, y: f32, width: f32, height: f32) {
    WidgetFactory::set_canvas_damage_rect(id, x, y, width, height)
}

/// 清空指定 `id` 的 Canvas 的全部脏矩形（转发 [`WidgetFactory::clear_canvas_damage_rects`]）。
pub fn clear_canvas_damage_rects(id: &str) {
    WidgetFactory::clear_canvas_damage_rects(id)
}

// ==================== Surface / Video ====================

/// 遍历所有视图的全部 Surface 分发绘制并自动重绘（转发 [`WidgetFactory::update_all_surfaces`]）。
pub fn update_all_surfaces<F>(f: F) -> usize
where
    F: FnMut(&mut Surface),
{
    WidgetFactory::update_all_surfaces(f)
}

/// **定向更新单个 Surface**：按 DSL `id` 精确命中一个曲面并回调（转发
/// [`WidgetFactory::update_surface`]）。相较 [`update_all_surfaces`] 遍历全应用所有曲面，
/// 本入口走 `dsl_index` 的 O(1) 查表 + 只标脏**该**曲面（走增量重绘、**不**登记
/// `needs_full_render`），适合**少量目标 + 高频 tick** 的场景（视频/实时曲线/动画帧
/// 每 tick 只需刷 1~N 格时）；宿主内部件（放进 ScrollView / Tab / Splitter / Dialog
/// 的 Surface）同样可寻址，业务不必再按 `surface.id.strip_prefix(...)` 字符串匹配。
/// 返回是否命中；命中即自动标脏，回调结束后框架 `render_dirty_window` 干净重绘，
/// **无需**再手触 `request_redraw`。示例：
/// ```ignore
/// // RTC 视频格：只刷这 6 格 + 1 屏共享，不再遍历整个应用所有曲面
/// for i in 0..6 {
/// if let Some((rgba, w, h)) = hub.take_frame(i) {
/// global_api::update_surface(&format!("rtc_cell_{i}"), |s| s.set_frame_premultiplied(rgba, w, h));
/// }
/// }
/// ```
pub fn update_surface<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut Surface),
{
    WidgetFactory::update_surface(id, f)
}

/// [`update_surface`] 的**多 id 版**（转发 [`WidgetFactory::update_surfaces`]）：按给定
/// id 列表逐个命中并回调，命中即各自标脏走增量重绘；返回**实际命中数量**（用于兜底
/// 判定，为 0 时可退回 [`update_all_surfaces`] 全量遍历）。
pub fn update_surfaces<F>(ids: &[&str], f: F) -> usize
where
    F: FnMut(&mut Surface),
{
    WidgetFactory::update_surfaces(ids, f)
}

/// [`update_surface`] 的**限定视图**变体（转发 [`WidgetFactory::update_surface_in_view`]）：
/// 只在指定视图注册表内查找，规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误
/// 视图的歧义。
pub fn update_surface_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut Surface),
{
    WidgetFactory::update_surface_in_view(view_id, id, f)
}

/// 一等「图像/视频曲面」入口：按 DSL `id` 命中一个 Surface 并贴上一帧 RGBA
///（**未预乘**，转发 [`WidgetFactory::set_surface_frame`]）。缩放模式取该曲面 DSL 声明的
/// `fit`（未声明默认 `contain`）——`Surface::set_frame*` 已把 `lock_canvas → clear →
/// add_shape(Shape::Image) → unlock_canvas_and_post` 的四步样板合并成一次调用，同时
/// 处理 object-fit / 居中 / clear / post，避免业务侧重复手写易错代码。
///
/// **零拷贝 / 环形缓冲提交**：入参是 `Arc<Vec<u8>>`，帧缓冲所有权随 Arc 引用计数移交；
/// 上层维护固定容量的 `Vec<Arc<Vec<u8>>>` 池、每帧仅 `Arc::clone` 一次即可复用底层
/// buffer（Arc 计数递增是 O(1)，不涉及像素拷贝）。命中即自动标脏，无需再 `request_redraw`。
/// 参见 [`Surface::set_frame`](crate::component::widget::surface::Surface::set_frame)。
/// ```ignore
/// // 采集线程一帧画面直接甩给曲面（无需手写四步样板）
/// global_api::set_surface_frame("preview", std::sync::Arc::new(rgba), w, h);
/// ```
pub fn set_surface_frame(id: &str, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) -> bool {
    WidgetFactory::set_surface_frame(id, rgba, fw, fh)
}

/// [`set_surface_frame`] 的**已预乘**变体（转发
/// [`WidgetFactory::set_surface_frame_premultiplied`]）：跳过每帧整幅 alpha 转换，
/// 直接把 `premultiplied=true` 交给渲染后端。视频/摄像头帧 alpha 常恒为 255，源
/// 像素即预乘结果——走这条入口可为连续帧场景省下数 MB / 帧的转换开销。
pub fn set_surface_frame_premultiplied(id: &str, rgba: Arc<Vec<u8>>, fw: u32, fh: u32) -> bool {
    WidgetFactory::set_surface_frame_premultiplied(id, rgba, fw, fh)
}

// ==================== Surface 高频刷新（GPU 流层桥）====================

/// 按 DSL `id` 挂接一个 Surface 的 **GPU 流层**（转发
/// [`WidgetFactory::attach_surface_stream`]）。挂接成功后，同一 Surface 的
/// [`set_surface_frame_premultiplied`] 会自动改走 GPU 直传（层自持纹理 + present 时
/// 与 UI 合成一次），**绕过 UI 的 msaa→resolve→composite 光栅通道**；一次 hover
/// 触发整页重画 + 顺带重传视频纹理的浪费就此切断。返回 `true` = 命中且挂接成功；
/// `false` = id 未命中或后端不支持流层（后者会自动回落 CPU 双缓冲，业务代码不分叉、
/// 行为与升级前完全一致）。同 id 幂等。
///
/// 典型用法（wgpu 后端下 30/60 FPS 视频刷新）：
/// ```ignore
/// // on_create 里为每格视频挂一次；非 wgpu 后端返回 false、后续走 CPU 兜底。
/// for i in 0..6 {
///     global_api::attach_surface_stream(&format!("rtc_cell_{i}"));
/// }
/// // 或直接 DSL：Surface { id: "rtc_cell_0", stream: "true", fit: "contain", ... }
/// ```
/// 参见 [`Surface::attach_stream`](crate::component::widget::surface::Surface::attach_stream)。
pub fn attach_surface_stream(id: &str) -> bool {
    WidgetFactory::attach_surface_stream(id)
}

/// 按 DSL `id` 解挂 GPU 流层（转发 [`WidgetFactory::detach_surface_stream`]）；
/// 后续 `set_surface_frame*` 回到 CPU 双缓冲通路。幂等：未挂接时为无害 no-op。
pub fn detach_surface_stream(id: &str) -> bool {
    WidgetFactory::detach_surface_stream(id)
}

/// 设置某个 Surface 的**流层层序**：`below_ui = true` ⇒ 视频合成在 UI 之下，UI 帧在该矩形
/// `punch_transparent` 打洞。于是下拉 / Tooltip / 右键菜单这些浮层能**压在视频之上**，
/// 而不是被视频帧盖住（`advice 10.3`：顶栏下拉往下展开必然进视频区）。
///
/// - 缺省 `false`（above-ui）：视频盖住一切 UI，与改造前逐位相同；
/// - **层序建层即定死**：`try_acquire_layer` 拒绝反向复用，故必须在 `attach_surface_stream`
///   之前设（`sync_layers` 就是先设后挂）。已挂接后再改只会告警并保持原层序——这是刻意的
///   保守：热切层序会让贴在层上的既有帧短暂落到错误一侧；
/// - 返回 `false` = id 未命中（未建件 / 已销毁）。后端不支持打洞时（无 `punch_transparent`
///   实现）不要开这个开关——洞背后没有视频，只会露出清屏色。
pub fn set_surface_stream_below_ui(id: &str, below_ui: bool) -> bool {
    WidgetFactory::with_widget_by_id::<crate::component::widget::surface::Surface, _>(
        id,
        |s: &mut crate::component::widget::surface::Surface| {
            // `set_attr` 在 `Widget` trait 上（与运行期绑定重放同一条入口）。
            use crate::component::widget::widget_trait::Widget as _;
            s.set_attr("below-ui", if below_ui { "true" } else { "false" });
        },
    )
}

/// 按 DSL `id` **只读**取出 Surface 的 GPU 流层句柄拷贝（转发
/// [`WidgetFactory::surface_stream_handle`]）；这是「高频刷新」的**正解**入口：
/// 视频/摄像头**生产者线程**（openh264 解码 / MediaRecorder / 采集回调）拿到
/// `Arc<dyn StreamHandle>` 之后即可**脱离 UI 锁、脱离 widget 生命周期**长期持有，
/// 每帧直接 `layer.push_frame(&pixels, w, h)` +
/// `Application::get_instance().request_redraw_dirty()`——UI tick 不再参与像素搬运，
/// 也不再有 `Arc<Mutex<dyn Widget>>` 竞争。
///
/// 返回 `None` = 未挂接 / 后端不支持流层；调用方回落到 [`set_surface_frame_premultiplied`]
/// 走 CPU 通路即可。用法示例见
/// [`Surface::stream_handle`](crate::component::widget::surface::Surface::stream_handle)
/// 与 `huiyu-gui-example/src/view/m105_stream_probe.rs`。
/// ```ignore
/// // 视图 on_create 里为解码线程准备一份长期句柄（拿不到则退回 CPU 通路）：
/// if let Some(layer) = global_api::surface_stream_handle("rtc_cell_0") {
///     rtc::spawn_decoder(layer); // 生产者线程自行 push_frame
/// } else {
///     // CPU 兜底：tick 里调 set_surface_frame_premultiplied
/// }
/// ```
pub fn surface_stream_handle(id: &str) -> Option<Arc<dyn huiyu_gui_graphics::render::StreamHandle>> {
    WidgetFactory::surface_stream_handle(id)
}

/// 按 DSL `id` 只读探测：该 Surface 是否已成功挂接 GPU 流层
/// （转发 [`WidgetFactory::is_surface_stream_attached`]）。用于业务在 tick 里判断
/// 「GPU 直传通了吗」并相应切换帧提交策略。未命中 id / 未挂接均返回 `false`。
pub fn is_surface_stream_attached(id: &str) -> bool {
    WidgetFactory::is_surface_stream_attached(id)
}

/// 列出当前呈现面上**在册**的 GPU 流层 id（转发 [`WidgetFactory::stream_layers`]）。
///
/// 这是「不必自持一份名单与呈现面对账」的那半答案（`advice §4.3`）：切布局 / 分支重建后拿它
/// 核对一次，就知道有没有层还在白占名额。后端不支持流层或未起窗 ⇒ 空表。
/// ```ignore
/// // 切完布局后自检：页面上只剩 2 格视频，在册却更多就是漏放的句柄
/// let alive = global_api::stream_layers();
/// assert!(alive.len() <= 2, "残留流层: {alive:?}");
/// ```
pub fn stream_layers() -> Vec<String> {
    WidgetFactory::stream_layers()
}

/// 当前后端愿意承接的最大流层数（转发 [`WidgetFactory::stream_layer_capacity`]，
/// `advice §6.3`）。档位由 `HYGUI_STREAM_MAX_LAYERS` 或 [`Application`] 建表时的
/// `StreamHub::with_max_layers` 决定，本接口读的是**实际生效值**，可据此提前决定降几路而不必
/// 等挂接失败。返回 `0` = 后端不支持流层（此时 `set_surface_frame_premultiplied` 走 CPU 双缓冲）。
///
/// [`Application`]: crate::app::app::Application
pub fn stream_layer_capacity() -> usize {
    WidgetFactory::stream_layer_capacity()
}

/// 只读探测当前视图是否存在前台缓冲为空的 Surface（转发 [`WidgetFactory::any_surface_blank`]）。
pub fn any_surface_blank() -> bool {
    WidgetFactory::any_surface_blank()
}

/// 让视图中的 Video 加载并播放指定路径（转发 [`WidgetFactory::video_load_and_play`]）。
pub fn video_load_and_play(path: &str) -> usize {
    WidgetFactory::video_load_and_play(path)
}

/// 向视图中的全部 Video 发送播放控制命令（转发 [`WidgetFactory::video_command`]）。
pub fn video_command(cmd: &str) -> usize {
    WidgetFactory::video_command(cmd)
}

// ==================== 按 id / name 命中特定组件 ====================

/// 通配版：按 DSL 字符串 `id` 命中任意组件类型 `T` 并执行回调（转发
/// [`WidgetFactory::with_widget_by_id`]）。三条命中依据：
///
/// ① **主注册表内一律命中**：构建期 `WidgetFactory::build_widgets_recursive` 会把 `id:`
/// 登记进 `WidgetRegistry` 的 `dsl_id → widget_id` 索引，任何 tag 只要写了 `id:` 即可，
/// 无需自带 `id` 字段、也无需覆写 `Widget::dsl_id`（Label / Input / Select / Button 等全部适用，
/// O(1) 查表）。新增组件无需再加专名门面。
/// ② 主表按 `Widget::dsl_id()` 的兼容比对（旧路径，索引未命中时兜底）。
/// ③ **宿主内部件**同理可寻址：ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
/// FloatLayout 内容区的子件不进主表，改由宿主自持「DSL id → 子件」明细，经
/// [`Widget::inner_dsl_entries`] 统一交出，容器实现内部已递归下钻（多层嵌套同样覆盖）。
/// 明细里的 id 取自模板的 `id:` 属性，与内部件是否覆写 `dsl_id` 无关。
///
/// 于是**任何组件、在任何位置，只要写了 `id:` 即可被命中**，无需自带 `id` 字段。
/// 命中后自动标脏宿主 widget 触发重绘（宿主内部件路径按宿主类型区分：ScrollView 内容走脏区
/// 标脏，页内/面板内件走整帧重绘），返回是否命中。
/// ```ignore
/// global_api::with_widget_by_id::<Mask>("dim_mask", |m| m.visible = false);
/// ```
pub fn with_widget_by_id<T, F>(id: &str, f: F) -> bool
where
    T: crate::component::widget::widget_trait::Widget + 'static,
    F: FnMut(&mut T),
{
    WidgetFactory::with_widget_by_id::<T, F>(id, f)
}

/// 按 `(view_id, DSL id)` 通配命中视图内任意组件类型 `T`（转发
/// [`WidgetFactory::with_widget_by_id_in_view`]）。只在指定视图注册表内查找，规避多视图
/// Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义；常配合 [`get_current_view_id`]
/// 精确定位当前视图内的组件。
pub fn with_widget_by_id_in_view<T, F>(view_id: ViewId, id: &str, f: F) -> bool
where
    T: crate::component::widget::widget_trait::Widget + 'static,
    F: FnMut(&mut T),
{
    WidgetFactory::with_widget_by_id_in_view::<T, F>(view_id, id, f)
}

/// 按 DSL 字符串 `id` **只读**取一个组件并求值（转发 [`WidgetFactory::peek_widget_by_id`]）。
///
/// 与 [`with_widget_by_id`] 的分工就在「只读」二字：那条**命中即自动标脏宿主 widget**（改完属性
/// 当然要重画），本条**不标脏、不改状态、不逼出一次重绘**。于是「每帧都要查一次几何、但又不该
/// 每帧都把页面画脏」的场景有了正确入口——最典型的是给流层 / 3D 视口登记显示矩形：每帧读某容器
/// 的实际落位喂给它，若用 `with_widget_by_id` 就会把该容器永久标脏，把整窗的零脏早退优化作废
/// （实测症状：`perf|render.incr` 每帧 `dirty=1/N`，看着像"页面在动"，其实是查询自己制造的脏）。
///
/// 逐视图注册表查找、首个命中即返回（寻址口径与 [`with_widget_by_id`] 一致，宿主内部件同样可命中）。
/// 返回 `None` = 未命中（会打一次去重告警）。
/// ```ignore
/// // 只想知道舞台控件现在落在哪，不想因此重画它
/// let rect = global_api::peek_widget_by_id::<Label, _, _>("stage", |w| (w.x, w.y, w.width, w.height));
/// ```
pub fn peek_widget_by_id<T, R, F>(id: &str, f: F) -> Option<R>
where
    T: crate::component::widget::widget_trait::Widget + 'static,
    F: Fn(&T) -> R,
{
    WidgetFactory::peek_widget_by_id::<T, R, _>(id, f)
}

// ==================== 进程内事件注入 ====================

/// 把 `.ui` 里写的字符串 `id:` 换成事件派发用的**数值 widget id**
///（转发 [`WidgetFactory::dsl_widget_id`]）。主表件与宿主内部件（Dialog 内、Tab 页内、
/// ScrollView 内、Splitter 面板内）同样可寻址，口径与 [`with_widget_by_id`] 的寻址一致。
///
/// 它是 [`trigger_widget_event`] 的前置入口：拿到一次数值 id 后可以反复用（同一视图未重建前
/// 不变），比每条注入都重走一次下钻便宜。无人值守回归更直接的写法是直接用
/// [`trigger_widget_event_by_id`]。
pub fn widget_id_by_dsl_id(view_id: ViewId, id: &str) -> Option<u64> {
    WidgetFactory::dsl_widget_id(view_id, id)
}

/// **进程内**派发一次已注册的事件回调，不经系统输入队列
///（转发 [`WidgetFactory::trigger_event`]，与鼠标点击汇在同一个派发入口）。
///
/// 为何需要它：向窗口 `PostMessageW(WM_MOUSEMOVE / WM_LBUTTONDOWN / WM_LBUTTONUP)` **不会**
/// 触发任何 `@click` 回调（框架只收平台送进来的真实输入），而 `SendInput` 那条路必须把窗口
/// 置前、会真实移动用户的鼠标 ⇒ 后台 / 无头桌面的界面回归做不到。本接口把「已接线的回调」
/// 直接递进回调体系，不依赖前台、不动鼠标。完整口径见 `documents/zh/ui_automation.md`。
///
/// ⚠ **它只跑回调，不重做鼠标那一段机械过程**：不做坐标命中、不向上冒泡给祖先、不会先翻
/// 组件自身交互态（故 `CheckBox` / `Switch` 的勾选态不会变、`Button` 不会经 pressed 态）、
/// `event.value` / `item` / `item_index` 全为空（需要这些请自己造 `Event` 走
/// [`WidgetFactory::dispatch_event`] 那条公开入口）。需要「点哪一格」的语义请把下标写进
/// 业务自己的入参，或干脆按数值 id 逐项注入。
///
/// 返回 `false` = 视图不存在 / 该件未注册这一事件的回调（后者与真实鼠标同样不会跑回调）。
pub async fn trigger_widget_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool {
    WidgetFactory::trigger_event(view_id, widget_id, event_type).await
}

/// [`trigger_widget_event`] 的 DSL id 版，按 `.ui` 里写的 `id:` +
/// 事件类型直接注入一次回调（转发 [`WidgetFactory::trigger_event_by_dsl_id`]）。
///
/// 与 [`with_widget_by_id_in_view`] 同样只查**该视图**的注册表，避免多视图 Include 同一 `.ui`
/// 时命中陈旧那份。语义边界与返回值口径同 [`trigger_widget_event`]。
/// ```ignore
/// // 登录后自动跑一次「查设备」：无需置前窗口、不碰用户鼠标
/// global_api::trigger_widget_event_by_id(view_id, "query_btn", global_api::EventType::Click).await;
/// ```
pub async fn trigger_widget_event_by_id(view_id: ViewId, id: &str, event_type: EventType) -> bool {
    WidgetFactory::trigger_event_by_dsl_id(view_id, id, event_type).await
}

// ==================== Table 几何查询====================

/// 按 DSL `id` **只读**查询表格单元格的屏幕矩形（转发
/// [`WidgetFactory::table_cell_rect`]）。
///
/// 为什么需要它：DSL 里的 `Column width` 是**比例而非像素**（列总宽小于容器宽时被等比
/// 撑满），按字面值算出的 x 根本点不中；以前既无文档也无入口可验证，只能靠截图反推。
/// 本函数返回的是拉伸后的实际生效几何，与 `Table::render_cell_*` / `Label::render` 日志
/// 以及鼠标点击坐标同一坐标系（逻辑像素）。
///
/// `None` = 未找到该 id 的 Table，或该格当前不可见（下标越界 / 属折叠组）。
/// 只读、不标脏、不逼出重绘（区别于 [`with_widget_by_id`]）。
/// ```ignore
/// if let Some(r) = global_api::table_cell_rect("log_table", 3, 4) {
/// tracing::debug!("操作列格: x={} y={} w={} h={}"r.x, r.y, r.width, r.height);
/// }
/// ```
pub fn table_cell_rect(id: &str, row: usize, col: usize) -> Option<crate::component::widget::table::TableCellRect> {
    WidgetFactory::table_cell_rect(id, row, col)
}

/// 按 DSL `id` 取出表格**拉伸后实际生效**的各列宽（转发
/// [`WidgetFactory::table_column_widths`]）。顺序与 DSL 声明一致（含锁定列）。
/// `None` = 未命中该 id 的 Table（空表为 `Some(vec![])`）。行步进/行高直接读
/// [`Table::row_pitch`](crate::component::widget::table::Table::row_pitch) 等同出口。
pub fn table_column_widths(id: &str) -> Option<Vec<f32>> {
    WidgetFactory::table_column_widths(id)
}

/// 按 DSL `id` 只读查询某数据行的顶缘屏幕 y（含表头带高与纵向滚动偏移）。
/// `None` = 未命中该 id 的 Table，或该行当前不在可见槽位（折叠组/越界）。
pub fn table_row_y(id: &str, row: usize) -> Option<f32> {
    WidgetFactory::peek_widget_by_id::<crate::component::widget::table::Table, _, _>(id, |t| t.row_y(row))
        .flatten()
}

/// 按 DSL 字符串 `id` 命中一个 Tree 并执行回调（转发 [`WidgetFactory::with_tree_by_id`]）。
pub fn with_tree_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut Tree),
{
    WidgetFactory::with_tree_by_id(id, f)
}

/// 按 `(view_id, DSL id)` 精确定位一个 Tree（转发 [`WidgetFactory::with_tree_by_id_in_view`]）。
/// 相较 [`with_tree_by_id`] 遍历所有视图、首个命中即返回，本函数只在指定视图注册表内查找，
/// 规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
pub fn with_tree_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut Tree),
{
    WidgetFactory::with_tree_by_id_in_view(view_id, id, f)
}

/// 按 DSL 字符串 `id` 命中一个 Tab 并执行回调（转发 [`WidgetFactory::with_tab_by_id`]）。
/// 用于运行时命令式切换标签栏方位等（见示例「标签页」页 tab_position 切换按钮）。
pub fn with_tab_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut crate::component::widget::tab::TabControl),
{
    WidgetFactory::with_tab_by_id(id, f)
}

/// 按 `(view_id, DSL id)` 精确定位一个 Tab（转发 [`WidgetFactory::with_tab_by_id_in_view`]）。
/// 相较 [`with_tab_by_id`] 遍历所有视图、首个命中即返回，本函数只在指定视图注册表内查找，
/// 规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
/// 常配合 [`get_current_view_id`] 定位当前焦点视图内的 Tab。
pub fn with_tab_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut crate::component::widget::tab::TabControl),
{
    WidgetFactory::with_tab_by_id_in_view(view_id, id, f)
}

/// 按 DSL 字符串 `id` 命中一个 List 并执行回调（转发 [`WidgetFactory::with_list_by_id`]）。
pub fn with_list_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut List),
{
    WidgetFactory::with_list_by_id(id, f)
}

/// 按 `(view_id, DSL id)` 精确定位一个 List（转发 [`WidgetFactory::with_list_by_id_in_view`]）。
/// 相较 [`with_list_by_id`] 遍历所有视图、首个命中即返回，本函数只在指定视图注册表内查找，
/// 规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
pub fn with_list_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut List),
{
    WidgetFactory::with_list_by_id_in_view(view_id, id, f)
}

/// 按 DSL 字符串 `id` 命中一个 ScrollView 并执行回调（转发 [`WidgetFactory::with_scrollview_by_id`]）。
/// 供分屏对比里同步两条滚动条、程序化横向复位等命令式操作 —— 回调里可写 `scroll_offset_x`
/// 或调 `restore_scroll_offset_x`（后者对 offset<=0 早退，需要回零时请直接改字段）。
/// 依赖 widget_factory 在 ScrollView 创建时把 DSL `id` 属性写入 `ScrollView::id` 字段。
pub fn with_scrollview_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
{
    WidgetFactory::with_scrollview_by_id(id, f)
}

/// 按 `(view_id, DSL id)` 精确定位一个 ScrollView（转发 [`WidgetFactory::with_scrollview_by_id_in_view`]）。
/// 相较 [`with_scrollview_by_id`] 遍历所有视图、首个命中即返回，本函数只在指定视图注册表内查找，
/// 规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
pub fn with_scrollview_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
{
    WidgetFactory::with_scrollview_by_id_in_view(view_id, id, f)
}

/// 按 DSL 字符串 `id` 命中一个 MenuBar 并执行回调（转发 [`WidgetFactory::with_menu_bar_by_id`]）。
pub fn with_menu_bar_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut MenuBar),
{
    WidgetFactory::with_menu_bar_by_id(id, f)
}

/// 按 `(view_id, DSL id)` 精确定位一个 MenuBar（转发 [`WidgetFactory::with_menu_bar_by_id_in_view`]）。
/// 相较 [`with_menu_bar_by_id`] 遍历所有视图、首个命中即返回，本函数只在指定视图注册表内查找，
/// 规避多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
pub fn with_menu_bar_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where
    F: FnMut(&mut MenuBar),
{
    WidgetFactory::with_menu_bar_by_id_in_view(view_id, id, f)
}

/// 按 DSL 字符串 `id` 命中一个 Scene3D 并执行回调（转发
/// [`WidgetFactory::with_scene3d_by_id`]）。仅 `3d` feature 下存在。
/// 命中后自动标脏宿主 widget，下帧 present 重新收集视口合成。
/// ```ignore
/// global_api::with_scene3d_by_id("main_scene", |s| {
/// s.remove_by_name("red");
/// });
/// ```
#[cfg(feature = "3d")]
pub fn with_scene3d_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut crate::component::widget::scene3d::Scene3D),
{
    crate::ui::widget_factory::WidgetFactory::with_scene3d_by_id(id, f)
}

/// 按 `name` 命中一个 ContextMenu 并执行回调（转发 [`WidgetFactory::with_context_menu_by_name`]）。
pub fn with_context_menu_by_name<F>(name: &str, f: F) -> bool
where
    F: FnMut(&mut ContextMenu),
{
    WidgetFactory::with_context_menu_by_name(name, f)
}

/// 编程式替换名为 `name` 的 ContextMenu 的全部菜单项（转发 [`WidgetFactory::set_context_menu_items`]）。
pub fn set_context_menu_items(name: &str, items: Vec<ContextMenuItem>) -> bool {
    WidgetFactory::set_context_menu_items(name, items)
}

// ==================== RichText ====================

/// 向指定 `name` 的 RichEditor 光标处内联插入一张图片（转发 [`WidgetFactory::richtext_insert_image`]）。
pub fn richtext_insert_image(name: &str, path: &str) -> bool {
    WidgetFactory::richtext_insert_image(name, path)
}

/// 只读取指定 `name` 的 RichEditor 当前纯文本（转发 [`WidgetFactory::richtext_get_plain`]）。
pub fn richtext_get_plain(name: &str) -> Option<String> {
    WidgetFactory::richtext_get_plain(name)
}

/// 按 DSL `name` 命中一个 RichEditor 并执行回调（转发 [`WidgetFactory::richtext_hit_by_name`]）。
pub fn richtext_hit_by_name<F>(name: &str, f: F) -> bool
where
    F: FnMut(&mut RichEditor),
{
    WidgetFactory::richtext_hit_by_name(name, f)
}

// ==================== Form 校验 ====================

/// 校验当前视图的表单（转发 [`WidgetFactory::validate_form_by_ui_name`]）。
pub fn validate_form_by_ui_name(ui_name: &str) -> bool {
    WidgetFactory::validate_form_by_ui_name(ui_name)
}

/// 重置当前视图表单的所有字段（转发 [`WidgetFactory::reset_form_fields_by_ui_name`]）。
pub fn reset_form_fields_by_ui_name(ui_name: &str) {
    WidgetFactory::reset_form_fields_by_ui_name(ui_name)
}

/// 清除当前视图表单的校验状态（转发 [`WidgetFactory::clear_form_validate_by_ui_name`]）。
pub fn clear_form_validate_by_ui_name(ui_name: &str) {
    WidgetFactory::clear_form_validate_by_ui_name(ui_name)
}

// ==================== Application 单例 / 全局状态 ====================

/// 获取已初始化的应用单例实例（转发 [`Application::get_instance`]，必须在 `Application::new()` 之后调用）。
pub fn get_instance() -> &'static mut Application {
    Application::get_instance()
}

/// 显示全局通知（转发 [`Application::notification`]）。
pub fn notification(
    title: &str,
    message: &str,
    message_type: MessageType,
    duration_ms: u64,
) {
    Application::notification(title, message, message_type, duration_ms)
}

/// 显示全局通知并指定弹出位置（六向，转发 [`Application::notification_with_position`]）。
///
/// `position` 取 [`NotificationPosition`] 枚举（TopRight/BottomRight/TopLeft/
/// BottomLeft/TopCenter/BottomCenter）。
pub fn notification_with_position(
    title: &str,
    message: &str,
    message_type: MessageType,
    duration_ms: u64,
    position: crate::component::widget::notification::NotificationPosition,
) {
    Application::notification_with_position(title, message, message_type, duration_ms, position)
}

/// 获取当前窗口所绑定视图的逻辑尺寸 `(宽, 高)`（转发 [`Application::get_current_view_size`]）。
pub fn get_current_view_size() -> Option<(f32, f32)> {
    Application::get_current_view_size()
}

/// 获取当前（焦点优先）窗口 id（转发 [`Application::get_current_window_id`]）。
pub fn get_current_window_id() -> Option<u64> {
    Application::get_current_window_id()
}

/// 获取当前获得系统焦点的窗口 id（转发 [`Application::get_focused_window_id`]）。
pub fn get_focused_window_id() -> Option<u64> {
    Application::get_focused_window_id()
}

/// 获取当前窗口所绑定的视图 id（转发 [`Application::get_current_view_id`]）。
pub fn get_current_view_id() -> Option<ViewId> {
    Application::get_current_view_id()
}

/// 按视图 id 反查其所在窗口 id（转发 [`Application::get_window_id_by_view_id`]）。
pub fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64> {
    Application::get_window_id_by_view_id(view_id)
}

/// 获取全部存活窗口 id（转发 [`Application::get_all_window_ids`]）。
pub fn get_all_window_ids() -> Vec<u64> {
    Application::get_all_window_ids()
}

/// 请求指定视图所在窗口全量重绘（转发 [`Application::request_redraw_for_view`]）。
pub fn request_redraw_for_view(view_id: ViewId) {
    Application::request_redraw_for_view(view_id)
}

/// 请求指定视图所在窗口按脏区重绘（转发 [`Application::request_redraw_dirty_for_view`]）。
pub fn request_redraw_dirty_for_view(view_id: ViewId) {
    Application::request_redraw_dirty_for_view(view_id)
}

/// 请求把某视图模型的**数据绑定字段**（`data:`/options：List/Table/Tree/Cascader 行 Vec、
/// Select options）回推到组件，并刷新该视图所在窗口（转发 [`WidgetFactory::request_data_sync`]）。
///
/// 非阻塞、线程安全，**在回调内调用亦安全**（只投一条 UI 消息，不取视图锁）。需先拿到自己的
/// `view_id`（如 [`get_current_view_id`]，或导航的返回值）。
///
/// 何时需要：只改 `{{}}` 属性绑定（text/value）无需调用，回调收尾会自动重放。但回调改的是
/// **行数据模型**、且所在派发路径不自动补数据回推时必须显式调一次——异步回投、定时器 tick
/// 回调（如 FrameAnimation 的 `@triggered`）、后台线程写完模型均属此类，否则画面停在旧数据、
/// 要等下一次点击才更新。
pub fn request_data_sync(view_id: ViewId) {
    WidgetFactory::request_data_sync(view_id)
}

/// 限定字段集的数据回灌（高频事件出口）。
///
/// 与 [`request_data_sync`] 的区别：后者整表全量回灌，本函数只回推 `fields` 点名的模型字段。
/// 搜索框 `on_search` 这类逐字符高频回调应改调本函数，传实际改动的字段名（如 `&["words"]`），
/// 避免每一次按键都重烘整张表。
///
/// 语义边界：
/// - 非阻塞、任意线程可调用（内部只投递一条 UI 消息，不取视图锁）；
/// - 空 `fields` 是空操作，**不会**退化成全量，传错字段名等同于本次不回灌；
/// - 只回灌行数据模型的绑定字段；`{{}}` 属性 / 布局绑定的重放仍照常进行。
pub fn request_data_sync_fields(view_id: ViewId, fields: &[&str]) {
    WidgetFactory::request_data_sync_fields(view_id, fields)
}

/// **显式请某个视图跑一次 `on_update`**。
///
/// 为什么需要这么个函数：`on_update` 的文档曾写着「当视图需要刷新数据或状态时调用」，
/// 读起来像「刷一下就一定会调它」，实际**只有两条路径的收尾**会回调它——脏渲染收尾
/// （[`WidgetFactory::on_dirty_update`]）与 resize 收尾。而 `request_redraw()` /
/// [`request_redraw_for_view`] 投的是全量重绘那条臂，它**根本不叫** `on_update`。
/// 于是「让一个没被点过的视图自己刷一次」在框架侧没有入口，业务只能自己拼两步：
/// 先 `registry.request_full_render()` 顶开 `render_dirty_window` 开头的早退门
/// （页面静止时全是 `no_dirty`，光投脏渲染会被这道门直接 `return` 挡在收尾之前），
/// 再投一次 `RenderDirtyRequest`。**两步顺序不能反**，写反一半的症状是
/// 「数据明明改了、屏幕上不更新」——正是需要框架统一接管的原因。本函数把这条
/// 未成文时序收进框架，业务只调一次。
///
/// 与 [`with_view_mut`] 的分工（两者互补，不是二选一）：
/// - 知道自己要改对端哪几行、且对端模型可达 ⇒ [`with_view_mut`] 直接写模型（不绕 `on_update`）；
/// - 只想让对端「自己重新算一遍」（分页位置、远端时间戳、缓存过期）⇒ 本函数，
///   全程**不取对端视图锁**，天然没有 [`with_view_mut`] 那条锁环风险。
///
/// 边界（必须知道，否则又会变成新的静默失效）：
/// - 视图必须仍挂在一个**存活窗口**上；已随窗口销毁、或本身就是常驻层这类无窗视图 ⇒ 消息无处投递；
/// - `on_update` 跑的是对端自己的逻辑，本函数只保证「会去调」，不保证「改了什么」；
/// - 需要顺带回灌集合绑定的，回调里再调 [`request_data_sync`]（`on_update` 里调它**是有效的**，
///   因为那已处在泵之外的一条独立 await 上——但**不要**在 `on_update` 里直接 `sync_view_data`，
///   那会去 try_lock 自己正持着的那把视图锁，静默空操作，见 [`WidgetFactory::on_dirty_update`] 注释）。
///
/// 返回 `false` = 该 `view_id` 已不在全局视图注册表里（视图销毁 / id 记错）。
/// 注意这**不代表** `on_update` 一定跑成——是否真执行还取决于窗口存活与渲染让路，
/// 那两层在投递时刻无从判定，故不假装能判定。
///
/// [`with_view_mut`]: crate::common::global_api::with_view_mut
pub fn request_view_update(view_id: ViewId) -> bool {
    // ① 顶门：置「本视图需要整帧重绘」位。必须**先于**②——早退门的判据里
    // `needs_full_render` 是渲染侧唯一的放行信号，页面静止时其余脏位全为空。
    let registered = match WidgetFactory::get_widget_registry_sync(view_id) {
        Some(reg) => {
            // 用 try_lock：本函数可能在回调体内被调（正持某视图的注册表锁），
            // 而顶门属于「让路可补」类——拿不到锁说明该视图正在建/毁组件树，
            // 那次重建末尾本来就会 `request_full_render()`，无须在此阻塞。
            if let Ok(mut r) = reg.try_lock() {
                r.request_full_render();
            }
            true
        }
        None => false,
    };
    // ② 催一次脏渲染：`on_update` 就挂在它收尾（顺序反了会被①之前的早退门挡掉）。
    Application::request_redraw_dirty_for_view(view_id);
    registered
}

/// 反查**当前视图**内某注入子件所属 Repeater 的上下文 `(repeater_widget_id, item_index)`
/// （转发 [`WidgetFactory::repeater_context`]，`view_id` 取 [`get_current_view_id`]）。
///
/// 供 Repeater 委托内 `@click` 回调回答「点的是第几项」：形参 `widget_id` 即回调
/// `event.widget_id`（注入项自身或其任意后代 id 均可命中）。非 Repeater 注入子件返回 `None`。
pub fn repeater_context(widget_id: u64) -> Option<(u64, usize)> {
    let view_id = get_current_view_id()?;
    WidgetFactory::repeater_context(view_id, widget_id)
}

/// 反查**当前视图**内某 Repeater 注入子件当前项的指定字段值
/// （转发 [`WidgetFactory::repeater_item_field`]，`view_id` 取 [`get_current_view_id`]）。
///
/// 委托内 `@click` 回调可用 `event.widget_id` + 字段名读出被点项的数据（字段名即委托里
/// `{{字段}}` 引用的名）。命中依赖 [`repeater_context`]，非注入子件返回 `None`。
pub fn repeater_item_field(widget_id: u64, field: &str) -> Option<String> {
    let view_id = get_current_view_id()?;
    WidgetFactory::repeater_item_field(view_id, widget_id, field)
}

/// 反查**当前视图**内某 Repeater 注入子件所属的完整嵌套链（outer → inner）
/// （转发 [`WidgetFactory::repeater_context_path`]，`view_id` 取 [`get_current_view_id`]）。
///
/// 嵌套 Repeater 场景下返回从最外层到就近内层的 `[(rid, item_index), …]`；单层时单元素。
/// 非注入子件返回 `None`。
pub fn repeater_context_path(widget_id: u64) -> Option<Vec<(u64, usize)>> {
    let view_id = get_current_view_id()?;
    WidgetFactory::repeater_context_path(view_id, widget_id)
}

/// 沿嵌套链反查**当前视图**内某注入子件的字段值：就近项优先，未命中逐层向外查找
/// （转发 [`WidgetFactory::repeater_item_field_path`]，`view_id` 取 [`get_current_view_id`]）。
pub fn repeater_item_field_path(widget_id: u64, field: &str) -> Option<String> {
    let view_id = get_current_view_id()?;
    WidgetFactory::repeater_item_field_path(view_id, widget_id, field)
}

/// 运行期设置**当前活跃窗口**的渲染分辨率缩放比（「性能档」，转发
/// [`Application::set_render_scale`]）。`1.0` 逐像素（默认），`0.5` 只按 1/4 像素数
/// 光栅化 + 上传（Retina 软路径提速），合法区间 `(0, 4]`。
pub fn set_current_window_render_scale(scale: f32) {
    Application::get_instance().set_render_scale(scale)
}

/// 运行期设置**指定窗口**的渲染分辨率缩放比（转发 [`Application::set_window_render_scale`]）。
pub fn set_window_render_scale(window_id: u64, scale: f32) {
    Application::get_instance().set_window_render_scale(window_id, scale)
}

/// 运行期替换指定窗口的 **OS 标题栏 / 任务栏文本**（Web 为浏览器标签页标题，转发
/// [`Application::set_window_title`]）。补齐 `advice §11`。
///
/// `window_id` 取 winit 运行期窗口 id（`get_current_window_id` / `get_focused_window_id` /
/// `get_window_id_by_view_id` 等）。经事件循环回投 winit 主线程执行 `Window::set_title`：
/// 桌面即时生效，Web 同步 `document.title`，android / iOS 无系统标题栏静默忽略。
/// 典型用法：入会成功 / 改名 / 切会后把会议名写进系统标题栏。
/// ```ignore
/// if let Some(w) = global_api::get_current_window_id() {
///     global_api::set_window_title(w, &format!("{meeting_name} · {meeting_id}"));
/// }
/// ```
pub fn set_window_title(window_id: u64, title: &str) {
    Application::set_window_title(window_id, title)
}

/// 运行期替换**当前活跃窗口**的标题（转发 [`Application::set_current_window_title`]）。
/// 返回是否成功解析到目标窗口并投递事件。目标窗解析规则同 [`get_current_window_id`]。
pub fn set_current_window_title(title: &str) -> bool {
    Application::set_current_window_title(title)
}

// ==================== 窗级模态 ====================

/// 以**当前活跃窗口为父窗**模态打开一个视图（转发 [`Application::open_modal_view`]）。
///
/// 与 [`Application::navigate_to_view`] 的唯一差别：新窗存活期间**父窗输入被拦截**
/// （鼠标/键盘/滚轮/IME 全吞，画面照旧渲染），其它独立顶层窗不受影响。目标视图根须为 `Window`。
/// 等价 DSL 写法是在目标 `.ui` 根写 `modal: true`（可选 `owner: "ui/xxx"` 指名父视图）。
///
/// 结果回抛：子窗关闭（自报结果或 ✕）时父视图收到 `on_modal_result`，`event.text()` 为结果串、
/// `event.item_data` 为子视图 `ui_name`。Android 单窗口 / Web 新标签页无父窗可挡 ⇒ 退化为普通导航
/// 并告警一次（那两个平台请用页内 `Dialog { modal: true }`）。完整口径见 `documents/zh/application.md` §3.1。
pub fn open_modal_view(ui_name: &str) {
    Application::get_instance().open_modal_view(ui_name)
}

/// [`open_modal_view`] 的**显式父窗版**（转发 [`Application::open_modal_view_from`]）。
///
/// 供发起处不在父窗上下文的场景（后台任务回投、全局快捷键、共享回调）：自己给定父窗 id 与父视图 id。
/// `owner_window_id == 0` 时归属仍建立但不拦截任何窗（宁可漏挡不误挡）并告警一次。
pub fn open_modal_view_from(ui_name: &str, owner_window_id: u64, owner_view_id: ViewId) {
    Application::get_instance().open_modal_view_from(ui_name, owner_window_id, owner_view_id)
}

/// 模态子窗**自报结果并关窗**（转发 [`Application::close_modal_view_with_result`]）。
///
/// 在子窗回调里调（如「确定」按钮）；调用方视图优先取正在跑回调的那个视图（task-local，
/// 多窗并发时比「当前焦点窗」准）。返回 `false` = 调用方不在模态子窗里，**不会**误关普通窗口。
/// 只想关窗不带结果用 [`Application::close_current_window`]，父视图同样收到 `on_modal_result`（结果串为空）。
pub fn close_modal_view_with_result(value: &str) -> bool {
    Application::close_modal_view_with_result(value)
}

/// 当前存活的模态归属条数（转发 [`crate::window::modal::active_count`]，诊断用）。
pub fn modal_active_count() -> usize {
    crate::window::modal::active_count()
}

// ==================== 国际化 i18n ====================

/// 按当前语言翻译源串（转发 [`huiyu_gui_common::i18n::translate`]，源串即 key）。
///
/// 视图 Rust 侧（`#[view]`/`#[callback]`）可直接调用；DSL 侧等价写法是 `{{tr("确定")}}`。
/// 未命中任何 catalog 时**原样返回源串**（缺译不空）。
pub fn tr(src: &str) -> String {
    huiyu_gui_common::i18n::translate(src)
}

/// 翻译 + 占位符替换（对应 DSL `tr_fmt`）：先按当前语言译 `key`，再把译文里的
/// `{0}`/`{1}`… 依次替换为 `args`。缺译时 `key` 原样作模板、仍完成替换。
pub fn tr_fmt(key: &str, args: &[&str]) -> String {
    let mut s = huiyu_gui_common::i18n::translate(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{}}}", i), a);
    }
    s
}

/// 当前语言标签（转发 [`huiyu_gui_common::i18n::locale`]）。
pub fn locale() -> String {
    huiyu_gui_common::i18n::locale()
}

/// 已登记 catalog 的语言标签清单（排序，供诊断 / 语言菜单）。
pub fn available_locales() -> Vec<String> {
    huiyu_gui_common::i18n::available_locales()
}

/// 从资源 `assets/locales/{lang}.toml` 载入并登记该语言的 catalog，成功返回 `true`。
///
/// 经 [`huiyu_gui_common::asset::global_provider`] 取字节：桌面读文件系统、Web/Android/iOS 读内嵌
/// 资源表（四端同一入口）。路径沿用框架统一的 `assets/` 前缀约定（与图片/字体引用串同源，
/// 桌面经 `crate_asset_roots` 回退命中 `<crate>/assets/locales/*.toml`）。文本按**极简 flat-TOML**
/// （`"源串" = "译文"` + `#` 注释）解析，不引第三方 toml 库。
/// 找不到文件、或解析不出任何条目都返回 `false`，调用方据此决定是否回退（如内嵌 catalog）。
pub fn load_locale(lang: &str) -> bool {
    let path = format!("assets/locales/{lang}.toml");
    match huiyu_gui_common::asset::global_provider().load(&path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let map = huiyu_gui_common::i18n::parse_catalog(&text);
            if map.is_empty() {
                return false;
            }
            huiyu_gui_common::i18n::register_catalog(lang, map);
            true
        }
        Err(_) => false,
    }
}

/// 切换当前语言并把**全部已注册视图**的 `{{tr(...)}}` 绑定即时重放（不重建视图）。
///
/// 只做 [`huiyu_gui_common::i18n::set_locale`] 会改状态却不刷新已渲染文本；本函数随后遍历所有
/// `view_id`，对每个视图跑**全量** [`WidgetFactory::apply_attr_bindings`]（无字段脏门，会以新
/// locale 重算每条 `{{}}` 并下发）、标一次整帧重绘、再请求该窗口重绘。故语言切换后画面即时更新
/// 且组件实例、布局、滚动位置全部保留（判据「不重建」）。
///
/// 静态字面量文本（如未经 `{{tr(...)}}` 包裹的 `text:"确定"`）**不受影响**——见 i18n 文档偏差登记。
pub async fn set_locale(lang: &str) {
    huiyu_gui_common::i18n::set_locale(lang);
    for view_id in WidgetFactory::all_view_ids() {
        WidgetFactory::apply_attr_bindings(view_id).await;
        if let Some(reg) = get_widget_registry_sync(view_id) {
            reg.lock().unwrap().request_full_render();
        }
        request_redraw_for_view(view_id);
    }
}

// ==================== 应用设置持久化 Settings ====================

/// 初始化设置存储：按 `app_id` 定位平台配置目录（Win `%APPDATA%\<app>`、mac
/// `~/Library/Application Support/<app>`、Linux `$XDG_CONFIG_HOME`|`~/.config/<app>`），并在
/// **桌面**尝试读回既有文件（转发 [`huiyu_gui_common::settings::init`]）。非桌面仅登记
/// 路径、不触碰文件系统（内存降级）。通常在 `configure` 阶段调一次。
pub fn settings_init(app_id: &str) {
    huiyu_gui_common::settings::init(app_id);
}

/// 读一个键（内存保真：返回当初 [`settings_set`] 进去的 `Value`）。转发 [`huiyu_gui_common::settings::get`]。
pub fn settings_get(key: &str) -> Option<huiyu_gui_common::Value> {
    huiyu_gui_common::settings::get(key)
}

/// 写一个键（仅标脏、不即时落盘；由 [`settings_flush`] 或 common 侧节流决定）。转发 [`huiyu_gui_common::settings::set`]。
pub fn settings_set(key: &str, value: huiyu_gui_common::Value) {
    huiyu_gui_common::settings::set(key, value);
}

/// 删除一个键，返回被删值（真删才标脏）。转发 [`huiyu_gui_common::settings::remove`]。
pub fn settings_remove(key: &str) -> Option<huiyu_gui_common::Value> {
    huiyu_gui_common::settings::remove(key)
}

/// 强制落盘（桌面写文件、其它端 no-op 返 `false`）。转发 [`huiyu_gui_common::settings::flush`]。
pub fn settings_flush() -> bool {
    huiyu_gui_common::settings::flush()
}

/// 当前平台是否真正跨会话持久（桌面文件后端 `true`、Web/Android/iOS 内存降级 `false`）。
/// 演示 / 诊断据此如实显示「本端不跨会话持久」（偏差登记 3）。
pub fn settings_persistent() -> bool {
    huiyu_gui_common::settings::backend_is_file()
}

/// 全部键（排序，供诊断 / 演示遍历）。转发 [`huiyu_gui_common::settings::keys`]。
pub fn settings_keys() -> Vec<String> {
    huiyu_gui_common::settings::keys()
}

// ==================== 命令行参数 argv ====================

/// 应用可读命令行参数表（保序、不含程序名）。桌面在 `desktop_main` 中 `Application::new()`
/// **之前**调 [`crate::app::argv::pre_parse`] 写入；**Web/Android/iOS 入口不调** ⇒ 恒为空表（不适用）。
/// 转发 [`crate::app::argv::app_args`]。
pub fn app_args() -> Vec<String> {
    crate::app::argv::app_args()
}

/// 框架保留参数清单（`--hy-*` 起头）；一期仅识别不赋义。转发 [`crate::app::argv::framework_args`]。
pub fn framework_args() -> Vec<String> {
    crate::app::argv::framework_args()
}

// ==================== Camera 摄像头 ====================

/// 打开摄像头并启动持续采集（转发 [`Camera::open`]）。
///
/// **异步受理语义**：返回 `true` 只代表「请求已发出」（桌面已起采集线程 / Web 与移动端已发起
/// 授权与开流），**不代表已就绪**——真正的就绪/失败稍后由采集侧回报，框架会弹一条全局通知，
/// 预览帧到达后自动上屏。返回 `false` 才表示彻底不可用（本平台无摄像头后端）。
/// 需要精确状态时轮询 [`camera_is_open`] / [`camera_error`]。
pub fn camera_open(id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
    Camera::open(id, index, width, height, fps)
}

/// 当前平台是否具备可用的摄像头采集后端（转发 [`Camera::supported`]）。
/// 桌面在开启 `camera` feature（默认关）时内建 nokhwa、恒为真；未开该 feature 或 Web/Android/iOS
/// 时取决于对应 backend 是否已注入能力槽。
pub fn camera_supported() -> bool {
    Camera::supported()
}

/// 运行期启用/停用**内建采集**，返回切换前的档位（转发 [`Camera::set_enabled`]，`advice §1.1`）。
///
/// 应用自己要独占摄像头（例如直接持 nokhwa/AVFoundation 采集）时，在启动处
/// `camera_set_enabled(false)` 即可：`camera_open` 一律拒绝受理且原因可从 [`camera_error`] 读到，
/// [`camera_supported`] 同步转 `false`；枚举设备、关设备、已绑定曲面的帧上屏**不受影响**
/// （采集与渲染解耦，不必为关采集而丢掉预览/抓帧/录像）。
/// 恢复用 `camera_set_enabled(prev)`——返回值正是为了让调用方成对恢复。
pub fn camera_set_enabled(enabled: bool) -> bool {
    Camera::set_enabled(enabled)
}

/// 内建采集当前是否允许开设备（转发 [`Camera::is_enabled`]）。
pub fn camera_is_enabled() -> bool {
    Camera::is_enabled()
}

/// 枚举系统上可用的摄像头设备（转发 [`Camera::list_devices`]）。
///
/// 返回项的 `index` 可直接传给 [`camera_open`] 选中指定的镜头（多摄笔记本、手机前后置等）。
/// 各端时延与完整度不同：桌面/Android/iOS 当场枚举并全量返回（只读设备清单，不碰设备也不开流，
/// 不会弹系统授权框）；Web 因 `enumerateDevices` 只能异步，本函数立即返回后端缓存并在后台刷新，
/// **首次调用很可能为空表**，成功开过一次摄像头后再调才是带名称的完整信息。
/// 无后端或枚举失败时返回空表。
pub fn camera_list_devices() -> Vec<CameraDevice> {
    Camera::list_devices()
}

/// 关闭摄像头并释放设备（转发 [`Camera::close`]）。返回是否实际关闭了一个实例。
pub fn camera_close(id: &str) -> bool {
    Camera::close(id)
}

/// 摄像头是否处于打开状态（转发 [`Camera::is_open`]）。
pub fn camera_is_open(id: &str) -> bool {
    Camera::is_open(id)
}

/// 摄像头最近一次错误信息（转发 [`Camera::error`]）。
pub fn camera_error(id: &str) -> Option<String> {
    Camera::error(id)
}

/// 把摄像头帧上屏目标绑定到指定 Surface（转发 [`Camera::bind_surface`]）。
///
/// 无需等摄像头就绪：open 刚受理时就可以（也应该）先绑定，帧一到就能上屏。
pub fn camera_bind_surface(id: &str, surface_id: &str) -> bool {
    Camera::bind_surface(id, surface_id)
}

/// 抓取摄像头当前最新帧（转发 [`Camera::capture`]，克隆廉价：Arc 像素）。
pub fn camera_capture(id: &str) -> Option<CameraFrame> {
    Camera::capture(id)
}

/// 抓取摄像头**原始分辨率**帧（S5，转发 [`Camera::capture_full`]）。
/// 与 `camera_capture` 同帧号同时间戳，区别只在尺寸——后者可能已被预降采样到预览尺寸。
/// 只保留最新一帧，应用侧编码/推流应在下一帧到来前取走，靠 `frame_seq` 判新旧。
pub fn camera_capture_full(id: &str) -> Option<CameraFrame> {
    Camera::capture_full(id)
}

/// 只读访问摄像头最新帧（转发 [`Camera::read`]，避免拷贝像素）。
pub fn camera_read<R>(id: &str, f: impl FnMut(&CameraFrame) -> R) -> Option<R> {
    Camera::read(id, f)
}

/// 摄像头当前帧序号（转发 [`Camera::frame_seq`]，0 表示尚无帧）。
pub fn camera_frame_seq(id: &str) -> Option<u64> {
    Camera::frame_seq(id)
}

/// 当前平台是否具备摄像头**录像**后端（转发 [`Camera::record_supported`]）。
/// 仅桌面三端 + `sys-camera-record` 为真；无后端时 [`camera_start_record`] 恒返回 `false`。
pub fn camera_record_supported() -> bool {
    Camera::record_supported()
}

/// 开始录像并落 H.264/MP4（转发 [`Camera::start_record`]）。
///
/// 要求该 id 已打开且已就绪（`camera_is_open`）；返回 `true` 只代表写盘线程已起、
/// 文件已创建，编码进度看 [`camera_recorded_frames`]，错误看 [`camera_record_error`]。
pub fn camera_start_record(id: &str, path: &str) -> bool {
    Camera::start_record(id, path)
}

/// 停止录像并封盘，返回落盘路径（转发 [`Camera::stop_record`]）。未在录像时返回 `None`。
/// 写盘线程还需几毫秒写 moov，紧接着就播放可能失败。
pub fn camera_stop_record(id: &str) -> Option<String> {
    Camera::stop_record(id)
}

/// 是否正在录像（转发 [`Camera::is_recording`]）。
pub fn camera_is_recording(id: &str) -> bool {
    Camera::is_recording(id)
}

/// 已写入 MP4 的帧数（录像进度；转发 [`Camera::recorded_frames`]）。
pub fn camera_recorded_frames(id: &str) -> u64 {
    Camera::recorded_frames(id)
}

/// 本次（或最近一次）录像的落盘路径（转发 [`Camera::record_path`]，停录后仍保留）。
pub fn camera_record_path(id: &str) -> Option<String> {
    Camera::record_path(id)
}

/// 最近一次录像错误（转发 [`Camera::record_error`]）。
pub fn camera_record_error(id: &str) -> Option<String> {
    Camera::record_error(id)
}

// ==================== 输入→渲染延迟（M104·S7） ====================

/// 读取「输入入队 → 渲染开始」延迟分位数 `(样本数, P50us, P95us, P99us, maxus)`。
///
/// 需先开 `HYGUI_PERF=1`（未开时记录器零开销、样本恒空）。S7 夹具/应用侧据此报告延迟上界，
/// 标清后端、scale、样本数；估算不充作实测。
pub fn input_latency_summary() -> (usize, u128, u128, u128, u128) {
    crate::common::perf::latency_summary("input")
}

/// 清空延迟样本（每轮压力测试开始前调用，避免跨轮污染）。
pub fn reset_input_latency() {
    crate::common::perf::reset_latency();
}

// ==================== Microphone 麦克风 ====================

/// 打开麦克风并开始持续采集（转发 [`Microphone::open`]）。
///
/// **异步受理语义**：返回 `true` 只代表「请求已发出」（Web 还要弹授权、原生还要开流），
/// **不代表已就绪**——真正的就绪/失败稍后由采集侧回报，框架会弹一条全局通知。
/// 返回 `false` 才表示彻底不可用（无后端），原因见 [`microphone_error`]。
/// `sample_rate` 为期望采样率，`0` = 用系统默认。
pub fn microphone_open(id: &str, index: usize, sample_rate: u32) -> bool {
    Microphone::open(id, index, sample_rate)
}

/// 当前平台是否具备可用的麦克风采集后端（转发 [`Microphone::supported`]）。
pub fn microphone_supported() -> bool {
    Microphone::supported()
}

/// 枚举系统上的麦克风输入设备（转发 [`Microphone::list_devices`]）。
///
/// 原生端当场枚举全量返回（不会弹授权框）；Web 因 `enumerateDevices` 只能异步，
/// 本函数立即返回后端缓存并在后台刷新，**首次调用很可能为空表**。
pub fn microphone_list_devices() -> Vec<MicrophoneDevice> {
    Microphone::list_devices()
}

/// 关闭麦克风并释放设备（转发 [`Microphone::close`]，同时结束录音）。返回是否实际关闭了一个实例。
pub fn microphone_close(id: &str) -> bool {
    Microphone::close(id)
}

/// 麦克风是否处于打开（已就绪）状态（转发 [`Microphone::is_open`]）。
pub fn microphone_is_open(id: &str) -> bool {
    Microphone::is_open(id)
}

/// 麦克风最近一次错误信息（转发 [`Microphone::error`]）。
pub fn microphone_error(id: &str) -> Option<String> {
    Microphone::error(id)
}

/// 最近一块的 RMS 电平，归一化 0.0~1.0（转发 [`Microphone::level`]）。
pub fn microphone_level(id: &str) -> f32 {
    Microphone::level(id)
}

/// 最近一块的峰值，归一化 0.0~1.0（转发 [`Microphone::peak`]）。
pub fn microphone_peak(id: &str) -> f32 {
    Microphone::peak(id)
}

/// 最近一块的 RMS 电平（dBFS，-120 为静音下限；转发 [`Microphone::level_db`]）。
pub fn microphone_level_db(id: &str) -> f32 {
    Microphone::level_db(id)
}

/// 实际采样率（Hz；0 表示尚未就绪；转发 [`Microphone::sample_rate`]）。
pub fn microphone_sample_rate(id: &str) -> u32 {
    Microphone::sample_rate(id)
}

/// 实际声道数（0 表示尚未就绪；转发 [`Microphone::channels`]）。
pub fn microphone_channels(id: &str) -> u16 {
    Microphone::channels(id)
}

/// 当前 PCM 块序号（0 表示尚无数据；转发 [`Microphone::seq`]）。
pub fn microphone_seq(id: &str) -> u64 {
    Microphone::seq(id)
}

/// 抓取最近一块 PCM（转发 [`Microphone::capture`]，克隆廉价：Arc 像素）。
pub fn microphone_capture(id: &str) -> Option<MicrophoneChunk> {
    Microphone::capture(id)
}

/// 只读访问最近一块 PCM（转发 [`Microphone::read_pcm`]），避免拷贝采样点。
pub fn microphone_read_pcm<R>(id: &str, f: impl FnOnce(&MicrophoneChunk) -> R) -> Option<R> {
    Microphone::read_pcm(id, f)
}

/// 开始录音并落 WAV（转发 [`Microphone::start_record`]）。Web 端 `path` 仅作下载文件名。
pub fn microphone_start_record(id: &str, path: &str) -> bool {
    Microphone::start_record(id, path)
}

/// 停止录音并收尾 WAV（转发 [`Microphone::stop_record`]）。未在录音时返回 `None`。
pub fn microphone_stop_record(id: &str) -> Option<String> {
    Microphone::stop_record(id)
}

/// 是否正在录音（转发 [`Microphone::is_recording`]）。
pub fn microphone_is_recording(id: &str) -> bool {
    Microphone::is_recording(id)
}

/// 已写入的采样帧数（录音进度；转发 [`Microphone::recorded_frames`]）。
pub fn microphone_recorded_frames(id: &str) -> u64 {
    Microphone::recorded_frames(id)
}

/// 本次（或最近一次）录音的保存目标：原生为路径，Web 为下载文件名（转发 [`Microphone::record_path`]）。
/// 停止录音后仍保留，供 UI 常驻展示。
pub fn microphone_record_path(id: &str) -> Option<String> {
    Microphone::record_path(id)
}

/// 用完整参数打开麦克风（转发 [`Microphone::open_with`]）。
pub fn microphone_open_with(id: &str, options: &MicrophoneOptions) -> bool {
    Microphone::open_with(id, options)
}

/// 切换到另一个采集设备，保留静音/增益/消费者（转发 [`Microphone::switch_device`]）。
pub fn microphone_switch_device(id: &str, index: usize) -> bool {
    Microphone::switch_device(id, index)
}

/// 预查询麦克风运行期权限（转发 [`Microphone::permission`]）。
pub fn microphone_permission() -> PermissionState {
    Microphone::permission()
}

/// 软静音开关（转发 [`Microphone::set_muted`]）。
pub fn microphone_set_muted(id: &str, muted: bool) -> bool {
    Microphone::set_muted(id, muted)
}

/// 是否处于软静音（转发 [`Microphone::is_muted`]）。
pub fn microphone_is_muted(id: &str) -> bool {
    Microphone::is_muted(id)
}

/// 设置软件增益 dB（转发 [`Microphone::set_gain_db`]）。
pub fn microphone_set_gain_db(id: &str, db: f32) -> bool {
    Microphone::set_gain_db(id, db)
}

/// 当前软件增益 dB（转发 [`Microphone::gain_db`]）。
pub fn microphone_gain_db(id: &str) -> f32 {
    Microphone::gain_db(id)
}

/// 实际送出（静音/增益后）的 RMS 电平（转发 [`Microphone::level_out`]）。
pub fn microphone_level_out(id: &str) -> f32 {
    Microphone::level_out(id)
}

/// 实际送出的峰值（转发 [`Microphone::peak_out`]）。
pub fn microphone_peak_out(id: &str) -> f32 {
    Microphone::peak_out(id)
}

/// 设置推送式 PCM 消费者（转发 [`Microphone::set_sink`]）。
pub fn microphone_set_sink(id: &str, sink: Option<MicrophoneSink>) -> bool {
    Microphone::set_sink(id, sink)
}

/// 推送消费因过慢而丢掉的块数（转发 [`Microphone::dropped_chunks`]）。
pub fn microphone_dropped_chunks(id: &str) -> u64 {
    Microphone::dropped_chunks(id)
}

/// 线性插值重采样（转发 [`Microphone::resample_i16`]）。
pub fn microphone_resample_i16(input: &[i16], from_rate: u32, to_rate: u32) -> Vec<i16> {
    Microphone::resample_i16(input, from_rate, to_rate)
}

/// 把任意 16bit PCM 打包成 WAV（转发 [`Microphone::encode_wav`]）。
pub fn microphone_encode_wav(pcm: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
    Microphone::encode_wav(pcm, sample_rate, channels)
}

// ==================== Network 网卡 ====================

/// 当前平台是否具备网卡枚举能力（转发 [`Network::supported`]）。
pub fn network_supported() -> bool {
    Network::supported()
}

/// 枚举本机全部网络接口（转发 [`Network::list_interfaces`]）。
///
/// 原生端一次性读取系统接口表（含回环接口），Web 端只能返回一条「浏览器视角」的虚拟接口。
pub fn network_list_interfaces() -> Vec<NetworkInterfaceInfo> {
    Network::list_interfaces()
}

/// 当前是否联网（转发 [`Network::is_online`]）。
pub fn network_is_online() -> bool {
    Network::is_online()
}

/// 当前连接类型（转发 [`Network::connection_type`]）。
pub fn network_connection_type() -> NetworkConnectionType {
    Network::connection_type()
}

/// 本机首选 IP（转发 [`Network::primary_ip`]）。
pub fn network_primary_ip() -> Option<std::net::IpAddr> {
    Network::primary_ip()
}

/// 一次性网络快照（接口 + 在线 + 连接类型 + 计费/省流量；转发 [`Network::snapshot`]）。
pub fn network_snapshot() -> NetworkSnapshot {
    Network::snapshot()
}

/// 强制刷新网络快照（转发 [`Network::refresh`]）。
pub fn network_refresh() -> NetworkSnapshot {
    Network::refresh()
}

/// 是否计费网络（转发 [`Network::metered`]）。
pub fn network_metered() -> Option<bool> {
    Network::metered()
}

/// 是否开启省流量模式（转发 [`Network::save_data`]）。
pub fn network_save_data() -> Option<bool> {
    Network::save_data()
}

/// TCP 连接探测（转发 [`Network::tcp_ping`]；阻塞，勿在 UI 回调直接调）。
pub fn network_tcp_ping(host: &str, port: u16, timeout_ms: u32) -> Option<u32> {
    Network::tcp_ping(host, port, timeout_ms)
}

/// DNS 解析（转发 [`Network::dns_lookup`]；阻塞，勿在 UI 回调直接调）。
pub fn network_dns_lookup(host: &str) -> Vec<std::net::IpAddr> {
    Network::dns_lookup(host)
}

/// 注册网络变化回调（转发 [`Network::set_change_listener`]）。
pub fn network_set_change_listener(listener: Option<NetworkChangeListener>) -> bool {
    Network::set_change_listener(listener)
}

// ==================== USB 设备 ====================

/// 当前平台是否具备 USB 后端（转发 [`Usb::supported`]）。
///
/// v1 仅桌面（Windows/macOS/Linux）内建 nusb 后端为真；Web/Android/iOS 未注入
/// [`UsbOps`](crate::platform::UsbOps) 能力槽时为假。
pub fn usb_supported() -> bool {
    Usb::supported()
}

/// 枚举系统上的 USB 设备（转发 [`Usb::list_devices`]；只读描述符，不打开设备）。
///
/// 无后端或枚举失败时返回空表。返回项的 `id` 是后续 `usb_open` / 读写的句柄键。
pub fn usb_list_devices() -> Vec<UsbDeviceInfo> {
    Usb::list_devices()
}

/// 打开 USB 设备并占用接口 0（转发 [`Usb::open`]）。
///
/// 失败返回 `false`，原因见 [`usb_error`]；重复打开是幂等的。
pub fn usb_open(id: &str) -> bool {
    Usb::open(id)
}

/// 打开 USB 设备并占用指定接口（复合设备用；转发 [`Usb::open_interface`]）。
pub fn usb_open_interface(id: &str, interface: u8) -> bool {
    Usb::open_interface(id, interface)
}

/// 关闭 USB 句柄并释放接口（转发 [`Usb::close`]）；返回是否确实关闭。
pub fn usb_close(id: &str) -> bool {
    Usb::close(id)
}

/// USB 句柄是否处于打开状态（转发 [`Usb::is_open`]）。
pub fn usb_is_open(id: &str) -> bool {
    Usb::is_open(id)
}

/// USB 句柄最近一次失败原因（转发 [`Usb::error`]；成功打开/关闭会清除）。
pub fn usb_error(id: &str) -> Option<String> {
    Usb::error(id)
}

/// 从 IN 端点读一次（转发 [`Usb::read`]；**阻塞**，最长 `timeout_ms`）。
///
/// 返回 `None` = 失败（原因见 [`usb_error`]）；`Some(空表)` = 超时无数据。
pub fn usb_read(id: &str, endpoint: u8, max_len: usize, timeout_ms: u32) -> Option<Vec<u8>> {
    Usb::read(id, endpoint, max_len, timeout_ms)
}

/// 向 OUT 端点写一次（转发 [`Usb::write`]；**阻塞**到完成或报错）。
pub fn usb_write(id: &str, endpoint: u8, data: &[u8]) -> bool {
    Usb::write(id, endpoint, data)
}

/// 注册 USB 热插拔回调（转发 [`Usb::set_hotplug_listener`]）。
///
/// 桌面端为轮询线程（2 秒一轮，回调在后台线程执行、不得阻塞）；无后端时返回 `false`。
pub fn usb_set_hotplug_listener(listener: Option<UsbHotplugListener>) -> bool {
    Usb::set_hotplug_listener(listener)
}

// ==================== 运行期权限（仅 Android） ====================
//
// 桌面/iOS/Web 没有「运行期危险权限」概念（安装即生效 / 浏览器自己弹框），
// 这几项在那些平台返回「不可用」而不是「被拒绝」——调用方应先看 permission_available()。

/// 当前平台是否具备运行期权限桥（转发 [`crate::platform::permission_available`]）。
///
/// 仅 Android 为真（`CAMERA` / `RECORD_AUDIO` 等 dangerous 权限必须运行期弹框）；
/// 桌面/iOS/Web 恒假，页面据此展示平台差异说明而非「权限被拒」。
pub fn permission_available() -> bool {
    crate::platform::permission_available()
}

/// 查询某项运行期权限是否已授予（转发 [`crate::platform::permission_is_granted`]）。
///
/// 权限名用平台原生写法（Android：`android.permission.CAMERA`）。无权限桥的平台恒 `false`；
/// Android 上 `INTERNET` 这类普通权限安装即授予，查询返回 `true` 且**无法**再弹框。
pub fn permission_is_granted(permission: &str) -> bool {
    crate::platform::permission_is_granted(permission)
}

/// 发起系统授权弹窗（转发 [`crate::platform::permission_request`]）。
///
/// **不阻塞**：立即返回、不在 UI 回调里等用户点授权框；结果由调用方轮询
/// [`permission_is_granted`] 确认（示例页在帧 tick 里刷新状态）。无权限桥的平台返回 `Err`。
pub fn permission_request(permission: &str) -> Result<(), String> {
    crate::platform::permission_request(permission)
}

// ==================== 文件选择（原生面板） ====================
//
// 四端统一经 crate::platform 的文件选择能力槽：桌面回退内建 rfd，Web/Android/iOS 由
// 各自 platform 成员注入实现。应用侧无需再直依 core 内部的 file_dialog 路径。

/// 当前平台是否具备可用的文件选择后端。
/// 桌面（内建 rfd）与 Web/Android/iOS（已注入能力槽）均为真。
pub fn pick_supported() -> bool {
    crate::platform::has_file_picker()
}

/// 弹出原生面板选择**单个文件**，返回其路径；用户取消返回 `None`。
///
/// 路径形状分两类：桌面为真实绝对路径；Web/Android/iOS 为文件字节已注册进动态资源表的
/// 虚拟路径（`picked://...`），可直接交给资源入口（`AssetProvider`、`Image` 的 src 等）读取。
///
/// `filters` 为 `(显示名, [扩展名...])`，扩展名**不带点**，如 `&[("图片", &["png","jpg"])]`；
/// 传空表表示不过滤。
pub async fn pick_file(title: &str, filters: &[(&str, &[&str])]) -> Option<String> {
    crate::platform::pick_open(title, filters).await
}

/// 弹出原生面板选择**多个文件**，返回路径表（取消为空表）。
/// 面板不支持多选时退化为单选，故返回表可能只有 0/1 项。
pub async fn pick_files(title: &str, filters: &[(&str, &[&str])]) -> Vec<String> {
    crate::platform::pick_open_multi(title, filters, true).await
}

/// 弹出原生面板选择一个**目录**，返回目录路径；平台不支持或取消返回 `None`。
pub async fn pick_folder(title: &str) -> Option<String> {
    crate::platform::pick_directory(title).await
}

/// 弹出原生**保存**面板选定写入目标，`default_name` 为建议文件名（可空）。
/// 返回的路径需交给 [`write_file`] 落字节；取消返回 `None`。
pub async fn pick_save_path(title: &str, default_name: &str, filters: &[(&str, &[&str])]) -> Option<String> {
    crate::platform::pick_save(title, default_name, filters).await
}

/// 把字节写到 [`pick_save_path`] 返回的目标。
///
/// ****：`Result<(), String>` 而非 `bool` —— `Err` 串自带类别
/// （权限 / 路径不存在 / 磁盘满 / 被占用）与 OS 原文，可直接上屏提示。
pub async fn write_file(target: &str, bytes: &[u8]) -> Result<(), String> {
    crate::platform::write_file(target, bytes.to_vec()).await
}

/// 读取 `path` 的**字节**（与 [`write_file`] 对称）。
///
/// `pick_file` 只能拿到路径、却没有对应的读入口，业务因此被迫自己 `std::fs` —— 而 `std::fs`
/// 在 wasm 不存在，等于把业务代码钉死在桌面端。本接口把这一环收回框架侧，四端同一口径：
///
/// - **桌面**：读真实文件系统（`pick_file` 返回的绝对路径直接可用），读不到再回落动态资源表；
/// - **Web / Android / iOS**：`pick_file` 返回的是字节已注册进动态资源表的 `picked://...`，
///   本接口即从该表取回；传真实路径会得 `Err`（沙箱内根本读不到），文案会说明这一点。
///
/// 文本导入（CSV / JSON / 配置）请用 [`read_text`]，它带 UTF-8 解码失败的可处置提示。
pub async fn read_file(path: &str) -> Result<Vec<u8>, String> {
    crate::platform::read_file(path).await
}

/// 读取 `path` 并按 UTF-8 解码为文本（/，[`read_file`] 的文本专用入口）。
///
/// 非 UTF-8 内容的错误串自带处置建议：Excel 在中文 Windows 上「另存为 CSV」默认存 GBK，
/// 若不分开提示，用户只会看到一个没头没尾的「无效参数」。
pub async fn read_text(path: &str) -> Result<String, String> {
    crate::platform::read_text(path).await
}

/// 把内存里的字节写成**内容哈希命名**的临时预览件，返回绝对路径（可直接喂 `Image.src` /
/// 其它只认路径的 `src` 绑定）。
///
/// 「图片只认路径、而要显示的是刚拿到的字节」是每个做预览的业务都会踩的形状（上传回显、
/// 报告预览、导出缩略图）。三件事必须一起做，缺一就有一个坑：
///
/// 1. **名字取内容哈希**（[`content_hash_hex`]，FNV-1a 64）+ 调用方给的 `prefix`：同内容 ⇒ 同路径，
///    直接吃解码缓存；换内容 ⇒ 必换名，绕开「字段级最小重放同值不下发」导致屏上 per-widget
///    旧位图刷不掉的问题（恒用固定名时同一个窗里换图永远换不掉）；
/// 2. **写完点名 [`invalidate_image_cache`]**：临时目录里的同名旧件可能被上一轮写坏过（半截文件），
///    而图片缓存按路径为键、不看 mtime；
/// 3. **平台分叉收在这里**：桌面写 `std::env::temp_dir()`；wasm 没有可写的临时目录，如实报错
///    （调用方据此降级，而不是拿到一个永远解不出来的路径）。
///
/// `ext` 不带点。文件不会自动清理（进程退出后由系统临时目录策略回收）；同一 `prefix` + 同一内容
/// 反复写只会反复覆盖同一个文件，不会堆积。
pub fn write_temp_preview(prefix: &str, ext: &str, bytes: &[u8]) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (prefix, ext, bytes);
        Err("当前平台不支持本地临时件".to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let file = std::env::temp_dir().join(format!(
            "huiyu-tmp-{prefix}-{}.{ext}",
            content_hash_hex(bytes)
        ));
        let path = file.to_string_lossy().into_owned();
        std::fs::write(&file, bytes).map_err(|e| format!("写入临时预览件失败：{e}"))?;
        invalidate_image_cache(&path);
        Ok(path)
    }
}

/// 把「刚拿到的一串字节」注册成 `Image.src` 可直接读取的**虚拟路径**（`picked://...`），
/// 四端通用（桌面 / Web / Android / iOS），**不依赖本地文件系统**。
///
/// 与 [`write_temp_preview`] 的取舍：那个接口桌面落真实临时文件、wasm 直接报错，
/// 于是所有「网络取回字节 → 屏上预览」的业务（报告预览、签名回显、导出缩略图）都必须在
/// 业务侧再做一次平台分叉，否则 Web 端就是一片空白。本接口把这件事收回框架：
/// 字节注册进 `huiyu_gui_common::asset` 的动态资源表，返回 `picked://` 虚拟路径，
/// 而所有 `AssetProvider`（Fs / Embedded）取字节时都**优先查动态表**，`Image.src` 无需改动即可读。
///
/// 命名沿用内容哈希（[`content_hash_hex`]）：同内容 ⇒ 同路径 ⇒ 命中解码缓存；换内容 ⇒ 换名，
/// 绕开「字段级最小重放同值不下发」导致旧位图刷不掉的问题。写表后点名
/// [`invalidate_image_cache`]，避免同名旧件残留的解码结果被复用。
///
/// 返回的虚拟路径**只在本进程有效**（动态资源表是内存态），恰好契合「临时预览」的生命周期——
/// 但这也意味着它不能当持久化路径写进库里或发给别的进程。
pub fn register_preview_asset(prefix: &str, ext: &str, bytes: &[u8]) -> String {
    let path = format!("picked://preview-{prefix}-{}.{ext}", content_hash_hex(bytes));
    let key = huiyu_gui_common::asset::register_dynamic_asset(&path, bytes.to_vec());
    invalidate_image_cache(&key);
    key
}

/// 字节内容的短指纹：**FNV-1a 64 位**，取十六进制 16 位（小写）。
///
/// 用途是「同内容 ⇒ 同字符串」的**命名**，不是校验和、也不是抗碰撞的安全哈希——
/// 临时件命名、缓存键这类场景够了，且不引任何依赖。空字节也有确定值（FNV 偏移基）。
pub fn content_hash_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// 按 `mode`（[`FileDialogMode::Open`] / [`FileDialogMode::Directory`] / [`FileDialogMode::Save`]）
/// 调起对应的原生面板，返回选中路径；取消返回 `None`。
///
/// [`crate::component::widget::file_dialog::open_native`] 的门面转发，使示例与视图回调无需再
/// 深入 `component::widget::file_dialog` 路径。`filters` 为 `(显示名, [扩展名...])`（扩展名不带点），
/// 仅 `Open`/`Save` 模式生效；`Directory` 模式忽略 `filters`。路径形状与 [`pick_file`] 一致
/// （桌面为真实绝对路径，其余三端为 `picked://...` 虚拟路径）。
pub async fn open_native(
    mode: &FileDialogMode,
    title: &str,
    filters: &[(&str, &[&str])],
) -> Option<String> {
    crate::component::widget::file_dialog::open_native(mode, title, filters).await
}

/// [`open_native`] 的多选版（仅 `Open` 模式）：一次选中多个文件，返回路径表（取消为空表）。
pub async fn open_native_multi(title: &str, filters: &[(&str, &[&str])], multiple: bool) -> Vec<String> {
    crate::component::widget::file_dialog::open_native_multi(title, filters, multiple).await
}

/// 把字节写到 [`open_native`] 以 `Save` 模式拿到的目标路径。
///
/// ****：`Result<(), String>`，语义与 [`write_file`] 完全一致。
pub async fn save_bytes(target: &str, bytes: Vec<u8>) -> Result<(), String> {
    crate::component::widget::file_dialog::save_bytes(target, bytes).await
}

// ==================== 图片缓存失效 ====================

/// 失效**某一张**图片的框架缓存，返回摘掉的条目数（0 表示该路径本来就没缓存过）。
///
/// 为什么需要它：`Image { src }` 的解码缓存与缩放缓存都**只认路径串**，不看 mtime /
/// 字节数 ⇒ 「把 `avatar.png` 原地覆盖成另一张图」后界面**仍显示旧图**。
/// 写完文件的业务侧必须紧跟着调一次本接口，否则要么换文件名（把旧图永久留在缓存里），
/// 要么重启进程。
///
/// ```ignore
/// global_api::save_bytes(&path, &png).await?;
/// global_api::invalidate_image_cache(&path);       // 同名覆盖后必调
/// // 屏上已有的 Image 控件还需重新回推一次 src 才会取新图（见下）
/// ```
///
/// ⚠ 只清**全局两张表**，不动已在屏上的 `Image` 控件（它们的解码/缩放缓存是 per-widget 的）：
/// 失效后要让界面真的变新，需再 `set_src` 一次或让 `src: "{{…}}"` 绑定回推一次。
/// 若该路径此刻正在后台解码（见 [`image_is_decoding`]），无需重复触发——解码线程自己会补一次。
pub fn invalidate_image_cache(path: &str) -> usize {
    crate::common::asset_image::invalidate(path)
}

/// 失效**某个目录下**的全部图片缓存（`\` 与 `/` 等价，尾部分隔符可写可不写），返回条目数。
///
/// 适合「整批导出 / 批量替换资源」。前缀为空是**安全空操作**（返回 0 并 `warn`）——
/// 要清全部请用 [`clear_image_cache`]。
pub fn invalidate_image_cache_prefix(dir: &str) -> usize {
    crate::common::asset_image::invalidate_prefix(dir)
}

/// 清空**全部**图片缓存（解码 + 缩放 + 失败告警去重登记），返回条目数。
///
/// 面向「换皮肤 / 切资源包」这类一次性动作；单张图请优先 [`invalidate_image_cache`]。
pub fn clear_image_cache() -> usize {
    crate::common::asset_image::clear_all()
}

/// 当前**已缓存**的图片路径清单（排序）：诊断用，用于确认「哪张图还留着旧解码结果」。
pub fn image_cache_paths() -> Vec<String> {
    crate::common::asset_image::cached_paths()
}

/// 解码缓存当前占用字节数：诊断用（预算 64 MB，超预算按 FIFO 淘汰，见 `asset_image`）。
pub fn image_cache_bytes() -> usize {
    crate::common::asset_image::cache_bytes()
}

/// 该路径此刻是否**正在**后台解码（非 Web 才有真实含义，Web 恒为同步解码 ⇒ `false`）。
///
/// 失效后若想立刻让屏上的图变新，先看这个：为 `true` 说明已有线程在解、它结束前会自己
/// 补一次并唤醒重绘；为 `false` 才需要业务侧重新回推 `src`。
#[cfg(not(target_arch = "wasm32"))]
pub fn image_is_decoding(path: &str) -> bool {
    crate::common::asset_image::is_decoding(path)
}

/// Web 侧无后台解码线程（[`image_is_decoding`] 的占位实现），恒 `false`。
#[cfg(target_arch = "wasm32")]
pub fn image_is_decoding(_path: &str) -> bool {
    false
}

// ==================== 字体库（自定义字体注册 / 回退） ====================

/// 自定义字体登记项（[`register_font`] 登记、[`registered_fonts`] 返回）。
pub use huiyu_gui_common::util::font_util::RegisteredFont;

/// 登记一个自定义字体别名：`name` 可作为 DSL `font-family` / `font_family` 使用，
/// `path` 为字体文件路径（经资源提供者解析：相对资源根、绝对路径均可）。
///
/// 登记时即时校验路径可读；同名（忽略 ASCII 大小写）再次登记会覆盖。新建的渲染器
/// 实例（含各后端）装字体库时按别名加载并解析到字体内部真实族名，见
/// [`huiyu_gui_common::util::font_util::register_font`]。返回 `Err` 为入参非法或文件不可读。
pub fn register_font(name: &str, path: &str) -> Result<(), String> {
    huiyu_gui_common::util::font_util::register_font(name, path)
}

/// 注销一个自定义字体别名（同 [`register_font`] 的 `name`），返回是否确实移除了。
pub fn unregister_font(name: &str) -> bool {
    huiyu_gui_common::util::font_util::unregister_font(name)
}

/// 当前已登记的自定义字体（按登记顺序）。
pub fn registered_fonts() -> Vec<RegisteredFont> {
    huiyu_gui_common::util::font_util::registered_fonts()
}

// ==================== 文本测量 measure_text ====================

/// [`measure_text`] 的样式入参：描述一段文本在 **Label 排版口径**下的测量样式。
///
/// 字段对齐 Label 的 DSL 属性（`font-size` / `multiline` / `line-height` / `max-lines`），供
/// [`measure_text`] 构造合成 Label、走布局侧 `content_size_with_context` 的**同一估算出口**。
/// [`Default`] 给出一段常规单行 14px 文本（`multiline: false`、`line_height: 0.0` 表示沿用内置行高
/// `font-size + 4`、`max_lines: 0` 表示不限行数）。
#[derive(Debug, Clone, Copy)]
pub struct MeasureStyle {
    /// 字号（逻辑像素），对应 DSL `font-size`；`<= 0` 时回落 14。
    pub font_size: f32,
    /// 是否粗体。**布局侧估算不以字重换算宽度**（估算按 1em / 0.75em 系数，与字重无关），
    /// 保留此字段仅为与渲染侧真实 shaping 的调用面对齐，不改变估算结果。
    pub bold: bool,
    /// 是否多行（对应 DSL `multiline`）：`true` 时高度按 `max_width` 逐字贪心折行估行数。
    pub multiline: bool,
    /// 行高（逻辑像素）：`> 0` 生效，否则沿用内置 `font-size + 4`（见 `Label::effective_line_height`）。
    pub line_height: f32,
    /// 最大行数（对应 DSL `max-lines`）：`> 0` 时折行行数钳到此值（与渲染侧 `wrap_and_elide` 的行数
    /// 上限同源）；`0` 不限。仅在 `multiline: true` 时对高度估算起作用。
    pub max_lines: usize,
}

impl Default for MeasureStyle {
    fn default() -> Self {
        Self { font_size: 14.0, bold: false, multiline: false, line_height: 0.0, max_lines: 0 }
    }
}

/// 按 DSL `id` 写 Label 文本（转发 [`WidgetFactory::set_label_text`]）。
///
/// **写文本一律走这里**，不要再用 `with_widget_by_id(|l: &mut Label| l.set_text(..))`
/// 直接改字段：那条路绕过 C8 判据，会出现「旧字形残影叠加」或「画面停在旧值」
/// （`advice 10.9③`）。本入口与 `{{text}}` 绑定重放同一条腿——判据、去重、标脏、
/// 是否请整帧都由 [`Label::text_change_needs_full_render`] 一处决定。
///
/// 返回 `false` = 该 `id` 未命中 Label（写错 id / 尚未建件 / 宿主内部件）。
pub fn set_label_text(id: &str, text: &str) -> bool {
    WidgetFactory::set_label_text(id, text)
}

/// 按 DSL `id` 运行期切换 `Layout` 的方向（`vertical`/`v` ↔ `horizontal`/`h`）。
///
/// 这是**布局属性**，走 `apply_layout_attr` 的完整闭环：写回 Component 树 → 让位重排 → 整树重建，
/// 下一帧即按新方向排布。只改 widget 实例字段不会生效。
/// 与 `direction: {{expr}}` 数据绑定共用同一份 `locate::flow_is_vertical` 判据。
///
/// 返回 `false`：`id` 未命中 / 值非法（非 vertical|horizontal|v|h）/ 该 widget 不在任何视图。
pub async fn set_layout_direction(id: &str, direction: &str) -> bool {
    WidgetFactory::set_layout_direction(id, direction).await
}

/// 对外文本测量门面：在 Label 排版口径下估算一段文本的 `(宽, 高)`（逻辑像素）。
///
/// **复用布局侧唯一出口** [`huiyu_gui_ui::tree::locate::content_size_with_context`]——即主布局引擎
/// 为 Label `wrap_content` 取数所用的同一启发式（CJK/全角≈1em、其余≈0.75em、逐字贪心折行），本函数
/// **不新写第二套估算**，故与真实布局对 `wrap_content` 的取值逐位一致。
///
/// - `w`：文本自然宽（单行即整段估算宽；无 padding/margin ⇒ 纯文本估算宽）。
/// - `h`：`multiline: true` 时按 `max_width` 折行估行数（`max_lines > 0` 再截断）× 行高；
///   否则单行高（约 `font-size`）。
///
/// **口径边界（务必诚实）**：这是**布局侧估算**、非渲染侧真实字形 shaping。cosmic-text 真机排版宽度
/// 与 1em/0.75em 启发式存在差异，折行数可能相差 ±1 行，故本 API 面向「`wrap_content` 尺寸调试 /
/// 自绘预排」，**不承诺与光栅像素逐位相等**。需要与渲染完全同源的度量请走渲染上下文
/// （`Render::get_text_width`）。
pub fn measure_text(text: &str, style: &MeasureStyle, max_width: f32) -> (f32, f32) {
    use huiyu_gui_ui::tree::locate::content_size_with_context;
    use huiyu_gui_ui::tree::tokenizer::AttrValue;

    let mut c = Component::new("Label".to_string());
    let fs = if style.font_size > 0.0 { style.font_size } else { 14.0 };
    c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
    c.attributes.insert("font-size".to_string(), AttrValue::Number(fs, Some("px".to_string())));
    c.attributes.insert("multiline".to_string(), AttrValue::Bool(style.multiline));
    if style.line_height > 0.0 {
        c.attributes
            .insert("line-height".to_string(), AttrValue::Number(style.line_height, Some("px".to_string())));
    }
    if style.max_lines > 0 {
        c.attributes.insert(
            "max-lines".to_string(),
            AttrValue::Number(style.max_lines as f32, Some("px".to_string())),
        );
    }
    // `width` 作为「无 available_width 上下文」时的回退基准（clamp 语义：折行参照系取 max_width）。
    if max_width > 0.0 {
        c.attributes.insert("width".to_string(), AttrValue::Number(max_width, Some("px".to_string())));
    }

    let w = content_size_with_context(&c, "width", 0.0, 0.0);
    let h = content_size_with_context(&c, "height", max_width, 0.0);
    (w, h)
}

// ==================== 回调取消（句柄 /  定点取消与回执） ====================

/// 回调取消的三件套随门面导出：句柄、取句柄的唯一入口、登记式清理。
/// 背景与边界见 [`crate::app::cancellation`] 模块头；这里只是把常用入口收到一处。
pub use crate::app::cancellation::{current_cancel_handle, CancelHandle, CancelScope};
/// 丢弃回执类型，随门面导出以便业务侧直接匹配。
pub use crate::app::cancellation::CancelReport;

/// 定向取消某视图的在途回调与全部积压，返回被置位的令牌个数（0 = 该视图无在途任务）。
///
/// 只动**这一个**视图：其它视图的积压一条不动（与看门狗旧的全量广播正相反，钝刀效应见
/// Roadmap）。典型用法是「这一步已作废，把排队的后续点击丢掉」：
/// ```ignore
/// if view_id == mine { global_api::cancel_view_callbacks(view_id); }
/// ```
/// 语义与看门狗判死时的取消**完全一致**（置位 + 唤醒，任务在下一个让出点退出、本轮 future
/// 被 drop）。它**打不断同步死循环**——那条路上 `select!` 的取消分支压根没机会被 poll。
pub fn cancel_view_callbacks(view_id: ViewId) -> usize {
    crate::app::callback_pump::cancel_view_callbacks(view_id)
}

/// 取走累计的丢弃回执，最旧在前；空 = 期间没有取消发生。
///
/// 每次取消丢弃多少积压、当时停在哪个阶段、跑了几轮，都在 [`CancelReport`] 里；字段与
/// `perf|callback.cancel` 那一行**同源**，可与日志逐字对照。回执队列有上限
/// （32 条/进程，见 `callback_pump::CANCEL_REPORT_CAP`），溢出条数看
/// [`cancel_reports_dropped`]。可在回调体内调用。
pub fn take_cancel_reports() -> Vec<CancelReport> {
    crate::app::callback_pump::take_cancel_reports()
}

/// 溢出丢弃的回执条数：进程级累计，[`take_cancel_reports`] 不清零。
/// 非零 = 「取消比业务消费得快」，该提高补偿频率，或只关心最近一条。
pub fn cancel_reports_dropped() -> u64 {
    crate::app::callback_pump::cancel_reports_dropped()
}

// ==================== 渲染停摆取证（仅调试构建） ====================

/// 请求「下一次**主线程**增量渲染先同步忙等 `ms` 毫秒」（0 = 撤销）。
///
/// 只给夹具页的取证按钮用：这是制造 D2「渲染卡死」现场的唯一手段——回调侧再慢也是
/// 泵/回调停摆，验不到「心跳仍在推进但主线程卡在渲染」那一臂。
///
/// 边界：
/// - **release 无效**（编译出常量 0），它不是生产开关；
/// - 一次性的，且仅当主线程已进入 `incremental-render` 档时才被消费（泵侧的同一渲染
///   调用不消费），否则忙等会落在 ui-loop 上、只验出「泵停摆」；
/// - 忙等会真的把主线程按住，`HYGUI_RENDER_DEADLOCK_MS` 超阈后看门狗会 dump 并（若开启）
///   取消回调——这正是要读的读数。
pub fn request_render_hang(ms: u64) {
    crate::app::main_phase::request_render_hang(ms)
}

// ==================== 后台任务取消 ====================

/// 取消一条在途后台任务（[`Task`](crate::app::background_task::Task) 返回的 token）。
///
/// 返回 `true` = 确实取消了一条在途任务；`false` = 该 token 不在途（未发起 / 已完成 /
/// 已被取代 / 已取消过），幂等无副作用。
///
/// 取消后：done handler 仍会被调一次，但事件类型是 `TaskCancelled`（`Task::take` 返回
/// `TaskOutcome::Cancelled`），结果已丢弃。⚠ native 的阻塞线程不可中断，那段活儿会跑完——
/// 取消是「不再要这个结果」，不是「让它停下」（见 `app::background_task` 模块头）。
pub fn cancel_task(token: u64) -> bool {
    crate::app::background_task::Task::cancel(token)
}

#[cfg(test)]
mod measure_text_tests {
    use super::{measure_text, MeasureStyle};

    #[test]
    fn single_line_measures_natural_width_and_one_line_height() {
        let s = MeasureStyle { font_size: 16.0, ..Default::default() };
        // "abcd"：4 ASCII × 0.75em × 16 = 48 宽；单行高 = font_size（无 padding）
        let (w, h) = measure_text("abcd", &s, 0.0);
        assert!((w - 48.0).abs() < 0.5, "ASCII 宽应≈4*0.75*16=48，实得 {w}");
        assert!((h - 16.0).abs() < 0.5, "单行高应≈font_size=16，实得 {h}");
    }

    #[test]
    fn cjk_fullwidth_counts_one_em() {
        let s = MeasureStyle { font_size: 20.0, ..Default::default() };
        // "中文测试"：4 CJK × 1em × 20 = 80
        let (w, _h) = measure_text("中文测试", &s, 0.0);
        assert!((w - 80.0).abs() < 0.5, "CJK 宽应≈4*20=80，实得 {w}");
    }

    #[test]
    fn multiline_height_wraps_by_max_width() {
        let s = MeasureStyle { font_size: 10.0, multiline: true, line_height: 12.0, ..Default::default() };
        // 每 ASCII 字 0.75*10=7.5；12 字、max_width=48 → 每行 6 字 → 2 行 × 行高 12 = 24
        let (_w, h) = measure_text("aaaaaaaaaaaa", &s, 48.0);
        assert!((h - 24.0).abs() < 0.5, "2 行 × 行高 12 应=24，实得 {h}");
    }

    #[test]
    fn max_lines_caps_height() {
        let s = MeasureStyle { font_size: 10.0, multiline: true, line_height: 12.0, max_lines: 1, ..Default::default() };
        // 同上会折成 2 行，但 max_lines=1 截断 → 1 行高 = 12
        let (_w, h) = measure_text("aaaaaaaaaaaa", &s, 48.0);
        assert!((h - 12.0).abs() < 0.5, "max_lines=1 应截到 1 行高=12，实得 {h}");
    }
}

#[cfg(test)]
mod i18n_facade_tests {
    use super::{set_locale, tr, tr_fmt};
    use crate::component::widget::label::Label;
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use crate::ui::widget_factory::WidgetFactory;
    use crate::ui::ViewId;
    use async_trait::async_trait;
    use huiyu_gui_common::i18n;
    use std::collections::HashMap;

    /// 本模块两用例都改**进程级全局 i18n 表**（`clear_catalogs`/`set_locale`/`register_catalog`），
    /// lib 测试默认并行 ⇒ 一例清表会让另一例正在读的 catalog 落空 ⇒ 用静态锁串行化（`into_inner` 容忍 panic 毒化）。
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 探针视图：一个带 `id: "theLabel"` 的 Label，其 `text` 绑定 `{{tr("确定")}}`（无字段依赖）。
    struct I18nProbeView {
        ui_name: String,
    }

    #[async_trait]
    impl CallbackHandler for I18nProbeView {}

    #[async_trait]
    impl View for I18nProbeView {
        fn get_ui_content(&self) -> &str {
            r#"Label { id: "theLabel" text: {{tr("确定")}} width: 100px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
    }

    /// 读回当前 Label 控件的 `text`（按 DSL id 寻址，不重建、不重新取视图）。
    fn label_text(view_id: ViewId) -> Option<String> {
        let reg = WidgetFactory::get_widget_registry_sync(view_id)?;
        let reg = reg.lock().unwrap();
        let (_id, ptr) = reg.resolve_dsl_id("theLabel")?;
        let w = ptr.lock().ok()?;
        w.as_any().downcast_ref::<Label>().map(|l| l.text.clone())
    }

    #[test]
    fn tr_and_tr_fmt_facades_hit_and_fall_back() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        i18n::clear_catalogs();
        i18n::set_locale("en");
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        m.insert("你好 {0}".to_string(), "Hello {0}".to_string());
        i18n::register_catalog("en", m);
        assert_eq!(tr("确定"), "OK");
        assert_eq!(tr("取消"), "取消");
        assert_eq!(tr_fmt("你好 {0}", &["Ann"]), "Hello Ann");
        i18n::clear_catalogs();
        i18n::set_locale("");
    }

    // 测试串行锁：故意跨 await 持有以隔离进程级 i18n 全局状态，所有用例按同一顺序获取，不构成死锁
    #[allow(clippy::await_holding_lock)]
    #[tokio::test]
    async fn set_locale_replays_tr_bindings_across_views_without_rebuild() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        i18n::clear_catalogs();
        i18n::set_locale("zh");
        i18n::set_fallback("");
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        i18n::register_catalog("en", m);

        let view = Box::new(I18nProbeView { ui_name: "ui/__test_i18n_probe".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;

        // 初始 locale=zh（无 zh catalog）⇒ tr 回退源串
        assert_eq!(label_text(view_id).as_deref(), Some("确定"), "切换前应显示源串");

        // 切到 en ⇒ 全视图重放应即时把组件文本刷成 OK（不重建视图）
        set_locale("en").await;
        assert_eq!(
            label_text(view_id).as_deref(),
            Some("OK"),
            "切语言后应即时刷新为译文（不重建视图）"
        );

        // 切回 zh ⇒ 回退源串
        set_locale("zh").await;
        assert_eq!(label_text(view_id).as_deref(), Some("确定"), "切回应回退源串");

        WidgetFactory::unregister_view(view_id).await;
        i18n::clear_catalogs();
        i18n::set_locale("");
    }
}

#[cfg(test)]
mod settings_facade_tests {
    use super::{settings_get, settings_keys, settings_persistent, settings_remove, settings_set};
    use huiyu_gui_common::Value;

    /// 门面纯转发契约：`set`/`get`/`remove`/`keys` 走 common 全局表、get 内存保真；持久性谓词与
    /// common 同值。原子写 / 节流 / typed round-trip 已在 common `settings` 侧直测覆盖，此处不重复
    /// （故意不调 `settings_flush`——未定路径时它会安全 no-op，但调了会依赖执行顺序，故略去）。
    #[test]
    fn settings_facade_forwards_to_common_store() {
        // 起始复位：清掉可能残留的本用例 key，令断言与执行序无关。
        for k in ["__facade_a", "__facade_b"] {
            settings_remove(k);
        }

        settings_set("__facade_a", Value::I64(42));
        settings_set("__facade_b", Value::String("你好".into()));

        assert_eq!(settings_get("__facade_a"), Some(Value::I64(42)), "get 应内存保真转发");
        assert_eq!(settings_get("__facade_b"), Some(Value::String("你好".into())));
        assert_eq!(settings_get("__facade_absent"), None, "不存在的键返回 None");

        let keys = settings_keys();
        assert!(keys.contains(&"__facade_a".to_string()), "keys 应含已设键");
        assert!(keys.contains(&"__facade_b".to_string()));

        // 持久性谓词与 common 侧常量同值（桌面 true / Web·Android·iOS false）。
        assert_eq!(settings_persistent(), huiyu_gui_common::settings::backend_is_file());

        assert_eq!(settings_remove("__facade_a"), Some(Value::I64(42)), "remove 回被删值");
        assert_eq!(settings_get("__facade_a"), None);
        assert_eq!(settings_remove("__facade_a"), None, "重复删返回 None");
        assert_eq!(settings_remove("__facade_b"), Some(Value::String("你好".into())));
    }
}

/// 跨视图读写模型门面 + 显式催刷 `on_update`。
#[cfg(test)]
mod view_access_facade_tests {
    use super::{request_view_update, with_view, with_view_mut, ViewAccessError};
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use crate::ui::widget_factory::WidgetFactory;
    use async_trait::async_trait;
    use std::any::Any;

    /// 手写 `impl View` 的替身：两个新口子都带缺省实现，存量手写视图（设计器 `ContentView`、
    /// 各测试替身）必须**一行不改照样编译**，并如实报「不认识自己」。
    struct BareView {
        ui_name: String,
    }

    #[async_trait]
    impl CallbackHandler for BareView {}

    #[async_trait]
    impl View for BareView {
        fn get_ui_content(&self) -> &str {
            r#"Label { text: "裸视图" width: 80px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
    }

    /// `#[view_impl]` 宏代生后的等价形态（宏产物真身由 `huiyu-gui-example` 的用例覆盖，
    /// 那里才是真的跑宏）。`rows` 是原始需求点名的场景：`Vec<T>` 集合字段，标量口到不了。
    struct TypedView {
        ui_name: String,
        rows: Vec<String>,
        page: usize,
    }

    #[async_trait]
    impl CallbackHandler for TypedView {}

    #[async_trait]
    impl View for TypedView {
        fn get_ui_content(&self) -> &str {
            r#"Label { text: "带类型识别" width: 80px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
        fn as_any(&self) -> Option<&dyn Any> {
            Some(self)
        }
        fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
            Some(self)
        }
    }

    fn typed_view() -> TypedView {
        TypedView {
            ui_name: "ui/__test_view_access_typed".to_string(),
            rows: vec!["未诊断".to_string()],
            page: 3,
        }
    }

    /// 缺省实现的两条硬结论：trait 对象层报 `None`；门面把它翻成**可诊断**的第三种原因，
    /// 不与「类型认错」混成一个 `None`（ 抱怨的正是静默失效）。
    #[tokio::test]
    async fn hand_written_view_declines_type_identity_without_breaking() {
        let view = Box::new(BareView { ui_name: "ui/__test_view_access_bare".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;

        let view_ref = WidgetFactory::get_view_ref(view_id).expect("注册后应拿得到 ViewRef");
        {
            let mut guard = view_ref.lock().await;
            assert!(guard.as_any().is_none(), "未覆写 as_any 的手写视图应为 None");
            assert!(guard.as_any_mut().is_none(), "as_any_mut 同理，不得被悄悄当成可写");
        }

        assert_eq!(
            with_view_mut::<TypedView, _, usize>(view_id, |_| 0).await.unwrap_err(),
            ViewAccessError::NoTypeIdentity,
            "视图没提供类型识别口要说清楚，不能与认错类型混为一谈"
        );

        WidgetFactory::unregister_view(view_id).await;
    }

    /// 本批要交付的那件事：**跨视图把一行集合数据改掉**（且不动页码）。
    /// 旧框架做不到——`set_field(&str, &str)` 只吃标量，业务只能自己「入队 + 顶门 + 催脏」。
    #[tokio::test]
    async fn cross_view_write_reaches_the_collection_field() {
        let view_id = WidgetFactory::register_view_from_box(Box::new(typed_view())).await;
        assert_eq!(
            with_view::<TypedView, _, String>(view_id, |v| v.rows.join("|")).await.unwrap(),
            "未诊断"
        );

        let page_before = with_view_mut::<TypedView, _, usize>(view_id, |v| {
            v.rows[0] = "已诊断".to_string();
            v.rows.push("新增一行".to_string());
            v.page
        })
        .await
        .expect("带类型识别的视图应可被 downcast 并写入");

        assert_eq!(page_before, 3, "闭包返回值须原样交出（调用方据此判断命中与否）");
        let after = with_view::<TypedView, _, (String, usize)>(view_id, |v| (v.rows.join("|"), v.page))
            .await
            .unwrap();
        assert_eq!(after.0, "已诊断|新增一行", "集合字段的改动必须真的落进对端模型");
        assert_eq!(after.1, 3, "没碰的字段一格都不该动（原始要求：不能把用户弹回第 1 页）");

        WidgetFactory::unregister_view(view_id).await;
    }

    /// 三种失败因由可区分，且注销后回到「未注册」而非残留命中。
    #[tokio::test]
    async fn view_access_errors_are_distinguishable() {
        assert_eq!(
            with_view::<TypedView, _, ()>(u64::MAX, |_| ()).await.unwrap_err(),
            ViewAccessError::NotRegistered,
            "压根没这个视图 ⇒ 未注册"
        );

        let view_id = WidgetFactory::register_view_from_box(Box::new(typed_view())).await;
        assert_eq!(
            with_view::<BareView, _, ()>(view_id, |_| ()).await.unwrap_err(),
            ViewAccessError::TypeMismatch,
            "id 指的是另一页 ⇒ 类型认错，得与「已销毁」区分开"
        );

        WidgetFactory::unregister_view(view_id).await;
        assert_eq!(
            with_view::<TypedView, _, ()>(view_id, |_| ()).await.unwrap_err(),
            ViewAccessError::NotRegistered,
            "视图已销毁 ⇒ 缓存的 id 不得再命中任何东西"
        );
    }

    /// `request_view_update` 的离线可验证半边：把「先顶门、后投递」这条未成文时序收进框架。
    /// 无头环境没有 UI 消息循环，故只钉「不 panic + 报注册状态 + 门确实被顶开」三条。
    #[tokio::test]
    async fn request_view_update_nudges_the_gate_and_is_headless_safe() {
        // 未注册（含「应用尚未启动」的 headless 单测进程）⇒ false 且绝不 panic
        assert!(!request_view_update(u64::MAX), "视图不在册要如实报 false");

        let view = Box::new(BareView { ui_name: "ui/__test_view_update_probe".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;
        assert!(request_view_update(view_id), "在册视图应报 true");

        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        assert!(
            reg.lock().unwrap().needs_full_render(),
            "早退门的 `needs_full_render` 必须被顶开——否则脏渲染会在收尾（即 `on_update`）之前就 return"
        );

        WidgetFactory::unregister_view(view_id).await;
    }
}

/// 按 DSL id 操作网格，覆盖主树及宿主内部网格。
pub fn with_grid_by_id<F>(id: &str, f: F) -> bool
where F: FnMut(&mut crate::component::widget::grid_view::GridView) {
    with_widget_by_id::<crate::component::widget::grid_view::GridView, _>(id, f)
}

pub fn with_grid_by_id_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
where F: FnMut(&mut crate::component::widget::grid_view::GridView) {
    with_widget_by_id_in_view::<crate::component::widget::grid_view::GridView, _>(view_id, id, f)
}

/// 按 `active-group` + `active-value` 点亮跨视图的按钮选中态（如换肤对话框的当前皮肤）。
/// 先经 `has_active_key` 做成员资格守卫，避免把不含该组的视图里的按钮全清掉。
/// 返回是否至少命中一个视图。
pub fn set_active_by_key(group: &str, key: &str) -> bool {
    let mut hit = false;
    for reg in WidgetFactory::snapshot_widget_registries() {
        let mut r = reg.lock().unwrap();
        if r.has_active_key(group, key) {
            r.set_active_by_key(group, key);
            hit = true;
        }
    }
    hit
}
