//! M36 · 系统托盘 / 通知的**桌面降级实现**（纯 Rust，不引 FFI）。
//!
//! 约束（用户 2026-12-20 拍板）：不引入 FFI、保持纯 Rust；桌面先降级实现，
//! 其余平台待实现。因此这里**不接 OS 托盘外壳、不发 OS Toast**：
//! - [`DegradedTray`]：内存态托盘模型（图标路径 / tooltip / 菜单 / 点击回调）。
//!   语义完整、可测、可被上层驱动；真 OS 托盘图标留作后续替换本实现（注入另一个
//!   `TrayOps` 即可，core 与业务零改动）。
//! - [`DegradedNotification`]：转发到已有应用内 `Notification` 浮层
//!   （`global_api::notification`），不弹系统通知中心。
//!
//! 两者都如实上报 [`CapabilityTier::Degraded`]，门面 `tray_tier()` /
//! `notification_tier()` 据此向页面暴露「降级」态，绝不冒充原生。

use huiyu_gui_core::component::widget::common::MessageType;
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::platform::{CapabilityTier, NotificationOps, TrayMenu, TrayOps};
use std::sync::{Arc, Mutex};

/// 托盘内存态：图标/tooltip/菜单/回调都在本进程内，不落 OS。
#[derive(Default)]
struct TrayState {
    icon: String,
    tooltip: String,
    menu: Vec<TrayMenu>,
    handler: Option<Arc<dyn Fn(&str) + Send + Sync>>,
}

/// 桌面降级托盘后端（纯 Rust，无 OS 依赖）。
pub struct DegradedTray {
    state: Mutex<TrayState>,
}

impl DegradedTray {
    pub fn new() -> Self {
        Self { state: Mutex::new(TrayState::default()) }
    }
}

impl Default for DegradedTray {
    fn default() -> Self {
        Self::new()
    }
}

impl TrayOps for DegradedTray {
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }

    fn set_icon(&self, icon_path: &str, tooltip: &str) {
        let mut state = self.state.lock().expect("degraded tray lock poisoned");
        state.icon = icon_path.to_string();
        state.tooltip = tooltip.to_string();
    }

    fn set_menu(&self, items: Vec<TrayMenu>) {
        self.state.lock().expect("degraded tray lock poisoned").menu = items;
    }

    fn menu(&self) -> Vec<TrayMenu> {
        self.state.lock().expect("degraded tray lock poisoned").menu.clone()
    }

    fn tooltip(&self) -> String {
        self.state.lock().expect("degraded tray lock poisoned").tooltip.clone()
    }

    fn icon(&self) -> String {
        self.state.lock().expect("degraded tray lock poisoned").icon.clone()
    }

    fn set_click_handler(&self, handler: Option<Arc<dyn Fn(&str) + Send + Sync>>) {
        self.state.lock().expect("degraded tray lock poisoned").handler = handler;
    }

    fn click(&self, action: &str) -> bool {
        // 先取出勾选的 handler 与命中判定，再**释放锁**后回调：
        // 回调里若再次 set_menu/tray_click，不会因持锁重入而死锁。
        let (handler, hit) = {
            let state = self.state.lock().expect("degraded tray lock poisoned");
            let hit = state.menu.iter().any(|item| item.action == action && item.enabled);
            (state.handler.clone(), hit)
        };
        if hit {
            if let Some(handler) = handler {
                handler(action);
            }
        }
        hit
    }
}

/// 桌面降级通知后端：转发到应用内 `Notification` 浮层（非 OS Toast）。
pub struct DegradedNotification;

impl NotificationOps for DegradedNotification {
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }

    fn show(&self, title: &str, message: &str, message_type: MessageType, duration_ms: u64) -> bool {
        // 转发既有应用内浮层通路；UiMessage::ShowNotification 已被 app 主循环消费，
        // 这里只是把「OS 通知」语义接到应用内实现，零新增 FFI/依赖。
        global_api::notification(title, message, message_type, duration_ms);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn tray_reports_degraded_tier() {
        assert_eq!(DegradedTray::new().tier(), CapabilityTier::Degraded);
        assert_eq!(DegradedNotification.tier(), CapabilityTier::Degraded);
    }

    #[test]
    fn tray_stores_icon_tooltip_and_menu() {
        let tray = DegradedTray::new();
        tray.set_icon("tray.png", "健康助手");
        tray.set_menu(vec![
            TrayMenu::new("open", "打开"),
            TrayMenu::new("quit", "退出"),
        ]);
        assert_eq!(tray.icon(), "tray.png");
        assert_eq!(tray.tooltip(), "健康助手");
        let menu = tray.menu();
        assert_eq!(menu.len(), 2);
        assert_eq!(menu[0].action, "open");
        assert_eq!(menu[1].label, "退出");
    }

    #[test]
    fn tray_click_dispatches_only_enabled_actions() {
        let tray = DegradedTray::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let hits_c = hits.clone();
        let seen_c = seen.clone();
        tray.set_click_handler(Some(Arc::new(move |action: &str| {
            hits_c.fetch_add(1, Ordering::SeqCst);
            seen_c.lock().unwrap().push(action.to_string());
        })));
        let mut disabled = TrayMenu::new("off", "禁用项");
        disabled.enabled = false;
        tray.set_menu(vec![TrayMenu::new("on", "启用项"), disabled]);

        assert!(tray.click("on"));
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(!tray.click("off"), "禁用项不得派发");
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(!tray.click("missing"), "未知 action 不得派发");
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert_eq!(seen.lock().unwrap().as_slice(), &["on".to_string()]);
    }

    #[test]
    fn tray_click_without_handler_still_reports_hit() {
        let tray = DegradedTray::new();
        tray.set_menu(vec![TrayMenu::new("open", "打开")]);
        assert!(tray.click("open"), "命中即 true，与是否注册回调无关");
    }
}
