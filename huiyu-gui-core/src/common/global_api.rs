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
use crate::component::widget::canvas::Canvas;
use crate::component::widget::common::MessageType;
use crate::component::widget::context_menu::ContextMenu;
use crate::component::widget::list::List;
use crate::component::widget::menu_bar::MenuBar;
use crate::component::widget::surface::Surface;
use crate::component::widget::tree::Tree;
use crate::ui::view::View;
use crate::ui::widget_factory::WidgetFactory;
use crate::ui::ViewId;

// ==================== 视图工厂 / 注册表 ====================

/// 通过 `ui_name` 创建一个已注册的视图实例（转发 [`WidgetFactory::create_view`]）。
pub fn create_view(ui_name: &str) -> Option<Box<dyn View>> {
    WidgetFactory::create_view(ui_name)
}

/// 判断指定 `ui_name` 的 `.ui` 根节点是否为 `Window`（转发 [`WidgetFactory::check_ui_is_window_root`]）。
pub fn check_ui_is_window_root(ui_name: &str) -> bool {
    WidgetFactory::check_ui_is_window_root(ui_name)
}

/// 编程式注册一条应用内全局快捷键（转发 [`WidgetFactory::register_global_shortcut`]）。
pub fn register_global_shortcut(combo: &str, handler: &str) {
    WidgetFactory::register_global_shortcut(combo, handler)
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

// ==================== Surface / Video ====================

/// 遍历所有视图的全部 Surface 分发绘制并自动重绘（转发 [`WidgetFactory::update_all_surfaces`]）。
pub fn update_all_surfaces<F>(f: F) -> usize
where
    F: FnMut(&mut Surface),
{
    WidgetFactory::update_all_surfaces(f)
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

/// 按 DSL 字符串 `id` 命中一个 Tree 并执行回调（转发 [`WidgetFactory::with_tree_by_id`]）。
pub fn with_tree_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut Tree),
{
    WidgetFactory::with_tree_by_id(id, f)
}

/// 按 DSL 字符串 `id` 命中一个 List 并执行回调（转发 [`WidgetFactory::with_list_by_id`]）。
pub fn with_list_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut List),
{
    WidgetFactory::with_list_by_id(id, f)
}

/// 按 DSL 字符串 `id` 命中一个 MenuBar 并执行回调（转发 [`WidgetFactory::with_menu_bar_by_id`]）。
pub fn with_menu_bar_by_id<F>(id: &str, f: F) -> bool
where
    F: FnMut(&mut MenuBar),
{
    WidgetFactory::with_menu_bar_by_id(id, f)
}

/// 按 `name` 命中一个 ContextMenu 并执行回调（转发 [`WidgetFactory::with_context_menu_by_name`]）。
pub fn with_context_menu_by_name<F>(name: &str, f: F) -> bool
where
    F: FnMut(&mut ContextMenu),
{
    WidgetFactory::with_context_menu_by_name(name, f)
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

// ==================== Form 校验 ====================

/// 校验当前视图的表单（转发 [`WidgetFactory::validate_form_by_ui_name`]）。
pub fn validate_form_by_ui_name(ui_name: &str) -> bool {
    WidgetFactory::validate_form_by_ui_name(ui_name)
}

/// 重置当前视图表单的所有字段（转发 [`WidgetFactory::reset_form_fields_by_ui_name`]）。
pub fn reset_form_fields_by_ui_name(ui_name: &str) {
    WidgetFactory::reset_form_fields_by_ui_name(ui_name)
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

/// 获取当前窗口所绑定视图的逻辑尺寸 `(宽, 高)`（转发 [`Application::get_current_view_size`]）。
pub fn get_current_view_size() -> Option<(f32, f32)> {
    Application::get_current_view_size()
}
