#[cfg(test)]
mod degraded_tests {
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
        tray.set_menu(vec![TrayMenu::new("open", "打开"), TrayMenu::new("quit", "退出")]);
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
/// 仅供单测重置一次性告警登记，避免测试间互相污染。
#[cfg(test)]
pub(crate) fn reset_m36_warns() {
    if let Some(set) = M36_WARNED.get() {
        set.lock().expect("platform slots lock poisoned").clear();
    }
}
/// 仅供单测清空 M36 两槽，避免并行测试间互相污染。
#[cfg(test)]
pub(crate) fn clear_m36_ops() {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.tray = None;
    guard.notification = None;
}
/// 仅供单测清空 Web KV 槽与告警登记，避免并行测试间互相污染。
#[cfg(test)]
pub(crate) fn clear_web_kv_ops() {
    slots().lock().expect("platform slots lock poisoned").web_kv = None;
    if let Some(set) = WEB_KV_WARNED.get() {
        set.lock().expect("platform slots lock poisoned").clear();
    }
}
/// M36 门面单测：三态档位 + 未注入 no-op（不 panic）+ 注入后转发正确。
/// 全局槽在单测进程内共享，故本测试串行跑完并在末尾清空，避免污染其它测试。
#[cfg(test)]
mod m36_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockTray {
        clicks: AtomicUsize,
        menu: Vec<TrayMenu>,
    }
    impl TrayOps for MockTray {
        fn tier(&self) -> CapabilityTier { CapabilityTier::Degraded }
        fn set_icon(&self, _: &str, _: &str) {}
        fn set_menu(&self, _items: Vec<TrayMenu>) {}
        fn menu(&self) -> Vec<TrayMenu> { self.menu.clone() }
        fn tooltip(&self) -> String { "mock".to_string() }
        fn icon(&self) -> String { "mock.png".to_string() }
        fn set_click_handler(&self, _: Option<Arc<dyn Fn(&str) + Send + Sync>>) {}
        fn click(&self, _: &str) -> bool { self.clicks.fetch_add(1, Ordering::SeqCst); true }
    }

    struct MockNotification {
        calls: AtomicUsize,
    }
    impl NotificationOps for MockNotification {
        fn tier(&self) -> CapabilityTier { CapabilityTier::Native }
        fn show(&self, _: &str, _: &str, _: MessageType, _: u64) -> bool {
            self.calls.fetch_add(1, Ordering::SeqCst);
            true
        }
    }

    /// 全局槽在测试进程内共享，故意合为**一个**测试串行执行，避免并行互相污染。
    #[test]
    fn facade_tier_noop_and_forwarding() {
        // —— 第一程：未注入 → Unavailable + no-op ——
        clear_m36_ops();
        reset_m36_warns();
        assert_eq!(tray_tier(), CapabilityTier::Unavailable);
        assert_eq!(notification_tier(), CapabilityTier::Unavailable);

        tray_set_icon("x.png", "tip");
        tray_set_menu(vec![TrayMenu::new("a", "A")]);
        assert!(tray_menu().is_empty());
        assert!(tray_tooltip().is_empty());
        assert!(tray_icon().is_empty());
        assert!(!tray_click("a"));
        assert!(!notification_show("t", "m", MessageType::Info, 1000));

        // 一次性 warn：去重表按**操作名**去重（上面 7 种操作各登记一次），
        // 同一操作重复调用不新增登记 → 不刷屏。
        let before = M36_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(before, 7, "7 种未实现操作应各登记一次，实得 {before}");
        tray_click("a");
        let after = M36_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(after, before, "tray.click 重复调用不得新增告警登记");

        // —— 第二程：注入 mock → 档位与转发正确 ——
        clear_m36_ops();
        let tray = Arc::new(MockTray { clicks: AtomicUsize::new(0), menu: vec![TrayMenu::new("ok", "OK")] });
        let notif = Arc::new(MockNotification { calls: AtomicUsize::new(0) });
        set_tray_ops(tray.clone());
        set_notification_ops(notif.clone());

        assert_eq!(tray_tier(), CapabilityTier::Degraded);
        assert_eq!(notification_tier(), CapabilityTier::Native);
        assert_eq!(tray_menu().len(), 1);
        assert_eq!(tray_tooltip(), "mock");
        assert!(tray_click("ok"));
        assert_eq!(tray.clicks.load(Ordering::SeqCst), 1);
        assert!(notification_show("标题", "内容", MessageType::Warning, 500));
        assert_eq!(notif.calls.load(Ordering::SeqCst), 1);

        clear_m36_ops();
    }
}
#[cfg(test)]
mod web_kv_tests {
    use super::*;
    use std::collections::HashMap;

    struct MockWebKv {
        local: Mutex<HashMap<String, String>>,
        session: Mutex<HashMap<String, String>>,
    }

    impl MockWebKv {
        fn new() -> Self {
            Self { local: Mutex::new(HashMap::new()), session: Mutex::new(HashMap::new()) }
        }
        fn map(&self, scope: WebKvScope) -> &Mutex<HashMap<String, String>> {
            match scope {
                WebKvScope::LocalStorage => &self.local,
                WebKvScope::SessionStore => &self.session,
            }
        }
    }

    impl WebKvOps for MockWebKv {
        fn get(&self, scope: WebKvScope, key: &str) -> Option<String> {
            self.map(scope).lock().unwrap().get(key).cloned()
        }
        fn set(&self, scope: WebKvScope, key: &str, value: &str) -> Result<(), String> {
            self.map(scope).lock().unwrap().insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn remove(&self, scope: WebKvScope, key: &str) {
            self.map(scope).lock().unwrap().remove(key);
        }
        fn clear(&self, scope: WebKvScope) {
            self.map(scope).lock().unwrap().clear();
        }
        fn keys(&self, scope: WebKvScope) -> Vec<String> {
            let mut keys: Vec<String> = self.map(scope).lock().unwrap().keys().cloned().collect();
            keys.sort();
            keys
        }
    }

    /// 全局槽共享，故意合为**一个**测试串行执行，避免并行互相污染。
    #[test]
    fn web_kv_facade_only_web_slot() {
        // —— 第一程：未注入（桌面/移动端）→ Unavailable + no-op + Err ——
        clear_web_kv_ops();
        assert_eq!(web_kv_tier(), CapabilityTier::Unavailable);
        assert!(!web_kv_available());
        assert_eq!(local_storage_get("skin"), None);
        assert!(local_storage_set("skin", "blue").is_err());
        assert_eq!(session_store_get("skin"), None);
        assert!(session_store_set("skin", "blue").is_err());
        local_storage_remove("skin");
        local_storage_clear();
        session_store_remove("skin");
        session_store_clear();
        assert!(local_storage_keys().is_empty());
        assert!(session_store_keys().is_empty());

        let warned = WEB_KV_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(warned, 5, "5 种未实现操作应各登记一次，实得 {warned}");
        local_storage_get("skin");
        assert_eq!(
            WEB_KV_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0),
            warned,
            "重复调用不得新增告警登记"
        );

        // —— 第二程：注入 Web 实现 → 两域隔离且 CRUD 正确 ——
        let mock = Arc::new(MockWebKv::new());
        set_web_kv_ops(mock);
        assert_eq!(web_kv_tier(), CapabilityTier::Native);
        assert!(web_kv_available());

        local_storage_set("skin", "green").unwrap();
        session_store_set("skin", "purple").unwrap();
        assert_eq!(local_storage_get("skin").as_deref(), Some("green"));
        assert_eq!(session_store_get("skin").as_deref(), Some("purple"));
        assert_eq!(local_storage_keys(), vec!["skin".to_string()]);
        assert_eq!(session_store_keys(), vec!["skin".to_string()]);

        local_storage_remove("skin");
        assert_eq!(local_storage_get("skin"), None);
        assert_eq!(session_store_get("skin").as_deref(), Some("purple"));

        session_store_clear();
        assert!(session_store_keys().is_empty());
        assert_eq!(web_kv_get(WebKvScope::LocalStorage, "skin"), None);

        clear_web_kv_ops();
        assert_eq!(web_kv_tier(), CapabilityTier::Unavailable);
    }
}
