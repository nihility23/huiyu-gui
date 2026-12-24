//! Web 端 KV 存储后端：`window.localStorage` / `window.sessionStorage`。
//!
//! 由 `web_platform::install()` 注入 core 的 [`WebKvOps`] 槽；桌面 / Android / iOS
//! 不注入本后端，因此这些端调用 `local_storage_*` / `session_store_*` 一律返回
//! `Unavailable` 档位 + no-op + 一次性 warn。
//!
//! 实现要点：
//! - `web_sys::Storage` 是非 `Send/Sync` 的 JS 对象，故本后端**不持有** Storage 实例，
//!   每次操作临时从 `web_sys::window()` 取，使 `WebKv` 本身可满足 `Send + Sync`；
//! - `get_item/set_item/key/length` 均可能抛 `SecurityError`（隐私模式 / 禁用第三方存储）
//!   或 `QuotaExceededError`，`set` 如实把错误转成 `Err(String)`，其余按不可用处理；
//! - `keys()` 用 `length()` + `key(i)` 逐项枚举，不引任何额外 JS 依赖。

use huiyu_gui_core::platform::{CapabilityTier, WebKvOps, WebKvScope};

/// Web `Storage` 能力实现（零大小，线程安全）。
pub struct WebKv;

impl WebKvOps for WebKv {
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Native
    }

    fn get(&self, scope: WebKvScope, key: &str) -> Option<String> {
        storage(scope)?.get_item(key).ok().flatten()
    }

    fn set(&self, scope: WebKvScope, key: &str, value: &str) -> Result<(), String> {
        let store = storage(scope)
            .ok_or_else(|| "无法获取浏览器 window / Storage（非浏览器环境或存储被禁用）".to_string())?;
        store.set_item(key, value).map_err(|e| format!("写入浏览器 Storage 失败: {e:?}"))
    }

    fn remove(&self, scope: WebKvScope, key: &str) {
        if let Some(store) = storage(scope) {
            let _ = store.remove_item(key);
        }
    }

    fn clear(&self, scope: WebKvScope) {
        if let Some(store) = storage(scope) {
            let _ = store.clear();
        }
    }

    fn keys(&self, scope: WebKvScope) -> Vec<String> {
        let Some(store) = storage(scope) else { return Vec::new() };
        let Ok(len) = store.length() else { return Vec::new() };
        (0..len).filter_map(|i| store.key(i).ok().flatten()).collect()
    }
}

/// 按存储域取当前窗口的 `Storage` 句柄；非浏览器环境或 `SecurityError` 时返回 `None`。
fn storage(scope: WebKvScope) -> Option<web_sys::Storage> {
    let window = web_sys::window()?;
    match scope {
        WebKvScope::LocalStorage => window.local_storage().ok().flatten(),
        WebKvScope::SessionStore => window.session_storage().ok().flatten(),
    }
}
