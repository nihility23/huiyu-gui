//! 无边框窗口示例（borderless）
//!
//! 从启动中心（`ac/launcher`）卡片经 `navigate_to_view` **另开新窗口**进入（`ac/borderless_window`）。
//! Window 根声明 `borderless: true`，建窗时解析为 `WindowConfig.decorations = false`，平台层
//! 经 `with_decorations(false)` 移除系统标题栏与边框——因此窗口的移动与关闭全部由内容自理：
//!
//! - **拖动**：自绘标题条左侧覆盖透明 [`MouseArea`](huiyu_gui::core::component::widget::mouse_area::MouseArea)，
//!   `@mousedown` 回调里调 [`Application::drag_current_window`]，事件回投 winit 主线程执行
//!   `drag_window()` 进入 OS 级移动循环。
//! - **关闭**：标题条右侧 ✕ 按钮 `@click` 回调里调 [`Application::close_current_window`]，
//!   同样回投主线程走与点击系统关闭按钮一致的销毁流程（本示例从 launcher 另开新窗，
//!   关掉它即回到 launcher；若关掉的是最后一个窗口则应用退出）。
//!
//! 注意：无边框属系统窗口装饰，**仅建窗时生效**——必须走 `navigate_to_view`（Window 根 → 新窗口），
//! 原地导航复用旧窗口无法改变边框。拖动/关闭均按「当前活跃窗口」解析，多窗并存时亦可改用
//! 带 id 的 [`Application::drag_window`] / [`Application::close_window`] 精确指定。

use tracing::debug;
use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 无边框窗口演示视图模型
#[view("ui/ac/borderless_window.ui")]
pub struct BorderlessWindow;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl BorderlessWindow {
    /// ✕ 按钮 / 正文关闭按钮：程序化关闭当前窗口（主线程销毁；末窗则退出事件循环）。
    #[callback]
    async fn on_close_click(&mut self) {
        debug!("[BorderlessWindow] close clicked, window will be destroyed on main thread");
        Application::close_current_window();
    }

    /// 标题条 MouseArea @mousedown：发起系统级窗口拖动（跟随鼠标移动无边框窗口）。
    #[callback]
    async fn on_titlebar_mousedown(&mut self, _event: &Event) {
        debug!("[BorderlessWindow] titlebar pressed, start system drag");
        Application::drag_current_window();
    }

    /// 「换成气泡图标」按钮：运行时替换当前窗口的任务栏/标题栏图标为 bubble.png。
    #[callback]
    async fn on_icon_bubble_click(&mut self) {
        debug!("[BorderlessWindow] switch window icon to bubble.png");
        Application::set_current_window_icon("assets/image/bubble.png");
    }

    /// 「换回全局图标」按钮：运行时替换回示例的全局默认图标（深空蓝·透明底）。
    #[callback]
    async fn on_icon_deepblue_click(&mut self) {
        debug!("[BorderlessWindow] switch window icon back to global default");
        Application::set_current_window_icon("assets/image/huiyu图标_深空蓝_透明底.png");
    }

    /// 「恢复默认图标」按钮：传空串清除自定义图标，回退系统默认。
    #[callback]
    async fn on_icon_reset_click(&mut self) {
        debug!("[BorderlessWindow] reset window icon to default");
        Application::set_current_window_icon("");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn borderless_window_view_is_registered_and_window_root() {
        let v = global_api::create_view("ui/ac/borderless_window")
            .expect("view 'ac/borderless_window' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "borderless_window empty content");
        assert!(global_api::check_ui_is_window_root("ui/ac/borderless_window"));
        // 无边框属性 + 图标声明 + 拖动/关闭/换图标回调齐备
        assert!(ui.contains("borderless"), "missing borderless attr");
        assert!(ui.contains("icon"), "missing icon attr");
        assert!(ui.contains("MouseArea"), "missing MouseArea drag layer");
        assert!(ui.contains("on_titlebar_mousedown"), "missing drag callback");
        assert!(ui.contains("on_close_click"), "missing close callback");
        assert!(ui.contains("on_icon_bubble_click"), "missing icon switch callback");
        assert!(ui.contains("on_icon_deepblue_click"), "missing deep-blue icon callback");
        assert!(ui.contains("on_icon_reset_click"), "missing icon reset callback");
    }
}
