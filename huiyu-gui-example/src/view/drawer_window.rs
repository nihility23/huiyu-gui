//! 侧滑抽屉示例（Drawer）
//!
//! 从启动中心（`ac/launcher`）卡片进入（`ac/drawer_window`）。DSL 中声明一个
//! `placement: right` 的 [`Drawer`](huiyu_gui::core::component::widget::drawer::Drawer) 浮层：
//! 贴右缘、全高、宽 30%，带全窗半透明遮罩与标题栏 ✕ 关闭按钮；内容子组件
//! （Input/CheckBox/Button）由 Drawer 内部创建并持有，不进主注册表，事件经宿主下钻分发。
//!
//! - **打开/关闭**：按钮回调调 [`global_api::show_drawer_by_ui_name`] /
//!   [`global_api::hide_drawer_by_ui_name`]；面板内 ✕、点遮罩（`close-on-click-modal`）、
//!   Esc 均可关闭，统一派发 `@click(value="close")` 与 `@close`。
//! - **数据闭环**：面板内 Input/CheckBox 的 `{{drawer_name}}` / `{{drawer_enabled}}`
//!   双向绑定实时回写模型字段，「面板内提交」回调直接读取验证。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 侧滑抽屉演示视图模型
#[view("ac/drawer_window.ui")]
pub struct DrawerWindow {
    /// 抽屉内姓名输入（`{{drawer_name}}` 双向绑定回写）
    pub drawer_name: String,
    /// 抽屉内接收通知勾选（`{{drawer_enabled}}` 双向绑定回写）
    pub drawer_enabled: bool,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DrawerWindow {
    /// 「打开抽屉」：经全局 API 显示视图内的 Drawer（注册 Overlay 模态浮层）。
    #[callback]
    async fn open_drawer(&mut self) {
        debug!("[DrawerWindow] open drawer");
        global_api::show_drawer_by_ui_name("ac/drawer_window");
    }

    /// 「编程关闭」：不点 ✕/遮罩/Esc，改由 API 主动隐藏抽屉。
    #[callback]
    async fn close_drawer(&mut self) {
        debug!("[DrawerWindow] hide drawer via API");
        global_api::hide_drawer_by_ui_name("ac/drawer_window");
    }

    /// 返回首页（回到启动中心 ac/launcher，当前窗口内原地替换，不新建窗口）。
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[DrawerWindow] Button[返回首页] @click -> back to launcher");
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    /// Drawer @click：任何关闭途径都会额外派发 Click 事件，value 携带 "close"。
    #[callback]
    async fn on_drawer_action(&mut self, event: &Event) {
        let r = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[DrawerWindow] Drawer @click -> result={}", r);
    }

    /// Drawer @close：✕ / 点遮罩 / Esc / API 关闭时派发。
    #[callback]
    async fn on_drawer_close(&mut self) {
        debug!("[DrawerWindow] Drawer @close -> 关闭");
    }

    /// 抽屉内容子组件：内部 Button「面板内提交」@click（经事件 value 冒泡命中本回调）。
    /// 读取抽屉内 `{{drawer_name}}` / `{{drawer_enabled}}` 双向绑定回写的模型值，演示内容子件交互闭环。
    #[callback]
    async fn on_drawer_submit(&mut self) {
        debug!("[DrawerWindow] Drawer 内部提交 -> name={:?} enabled={}", self.drawer_name, self.drawer_enabled);
        global_api::notification("Drawer 内部提交",
            &format!("姓名: {}  通知: {}", if self.drawer_name.is_empty() { "(空)" } else { &self.drawer_name }, self.drawer_enabled),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn drawer_window_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/drawer_window")
            .expect("view 'ac/drawer_window' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "drawer_window empty content");
        assert!(global_api::check_ui_is_window_root("ac/drawer_window"));
        // Drawer 浮层声明 + placement + 内容子件绑定与回调齐备
        assert!(ui.contains("Drawer"), "missing Drawer block");
        assert!(ui.contains("placement"), "missing placement attr");
        assert!(ui.contains("close-on-click-modal"), "missing close-on-click-modal attr");
        assert!(ui.contains("{{drawer_name}}"), "missing inner input binding");
        assert!(ui.contains("{{drawer_enabled}}"), "missing inner checkbox binding");
        assert!(ui.contains("on_drawer_submit"), "missing inner button callback");
        assert!(ui.contains("on_drawer_close"), "missing close callback");
    }
}
