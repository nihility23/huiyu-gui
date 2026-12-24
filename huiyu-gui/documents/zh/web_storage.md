# Web 端 KV 存储（localStorage / sessionStorage）

## 概述

提供一组**仅在 Web(WASM) 端生效**的字符串 KV 读写 API，直连浏览器原生 `window.localStorage` 与 `window.sessionStorage`：

| 域 | 门面前缀 | 浏览器对象 | 生命周期 |
|----|----------|------------|----------|
| 持久域 | `local_storage_*` | `localStorage` | 同源跨会话保留，直到显式删除或浏览器清理站点数据 |
| 会话域 | `session_store_*` | `sessionStorage` | 仅当前标签页会话有效，关闭标签页即失效 |

实现沿用平台能力槽架构：

- core 定义 [`WebKvOps` / `WebKvScope`](../../../huiyu-gui-core/src/platform.rs) 与统一门面；
- [`huiyu-gui-platform-web/src/web_kv.rs`](../../../huiyu-gui-platform-web/src/web_kv.rs) 在 `install()` 时注入 `web_sys::Storage` 实现；
- **桌面 / Android / iOS 不注入**，门面一律 no-op（`set` 返回 `Err`）+ 按操作名去重的一次性 `warn!`，绝不静默冒充可用。

与 [`settings`](settings.md) 的分工：`settings_*` 是四端统一的进程级 typed `Value` 表（桌面落 `settings.toml`，Web/移动端内存降级）；本 API 专注 Web 端浏览器原生 Storage，适合需要与前端页面 / JS 共享、或要求 Web 端真正跨会话持久的轻量字符串偏好。

---

## 1. 门面 API

全部位于 `huiyu_gui::core::platform`（亦可用 `huiyu_gui_core::platform`）。

### 能力探测

| 函数 | 签名 | 说明 |
|------|------|------|
| `web_kv_tier` | `pub fn web_kv_tier() -> CapabilityTier` | Web 端为 `Native`；其余端为 `Unavailable` |
| `web_kv_available` | `pub fn web_kv_available() -> bool` | 是否可读写浏览器 Storage（仅 Web 为 `true`） |
| `set_web_kv_ops` | `pub fn set_web_kv_ops(ops: Arc<dyn WebKvOps>)` | 注入实现，仅 Web backend 启动时调用 |

### 按存储域（通用）

| 函数 | 签名 | 说明 |
|------|------|------|
| `web_kv_get` | `(scope: WebKvScope, key: &str) -> Option<String>` | 读；不存在 / 不可用返回 `None` |
| `web_kv_set` | `(scope: WebKvScope, key: &str, value: &str) -> Result<(), String>` | 写；配额超限 / 隐私模式禁用返回 `Err` |
| `web_kv_remove` | `(scope: WebKvScope, key: &str)` | 删 |
| `web_kv_clear` | `(scope: WebKvScope)` | 清空该域 |
| `web_kv_keys` | `(scope: WebKvScope) -> Vec<String>` | 枚举该域全部 key |

`WebKvScope::{LocalStorage, SessionStore}` 二选一。

### 便捷别名

- `local_storage_get` / `local_storage_set` / `local_storage_remove` / `local_storage_clear` / `local_storage_keys`
- `session_store_get` / `session_store_set` / `session_store_remove` / `session_store_clear` / `session_store_keys`

参数与返回同 `web_kv_*`，只是固定了 `scope`。

---

## 2. 用法

```rust
use huiyu_gui::core::platform::{web_kv_available, local_storage_get, local_storage_set};

// 跨平台偏好持久化：Web 端落 localStorage，桌面端可继续走 settings / 文件
fn save_skin(skin: &str) {
    if web_kv_available() {
        let _ = local_storage_set("skin", skin);
    } else {
        // 桌面 / 移动端：走各自的持久化路径
    }
}

fn load_skin() -> Option<String> {
    web_kv_available().then(|| local_storage_get("skin")).flatten()
}
```

或者直接按目标平台分支：

```rust
#[cfg(target_arch = "wasm32")]
fn persist(key: &str, value: &str) -> Result<(), String> {
    huiyu_gui::core::platform::session_store_set(key, value)
}
```

复杂结构可先自行编码为 JSON / 逗号串再写入（API 只收 `&str`，不引序列化依赖）。

---

## 3. 平台与边界

| 端 | `web_kv_tier()` | 读写行为 |
|----|-----------------|----------|
| Web (wasm32) | `Native` | 真实读写 `localStorage` / `sessionStorage` |
| 桌面 / Android / iOS | `Unavailable` | `get` 返 `None`、`set` 返 `Err`、`remove`/`clear` no-op、`keys` 返空表；每类操作一次性 `warn!` |
| core 单测 / headless | `Unavailable` | 同上（可经 `set_web_kv_ops` 注入内存实现做测试） |

已知浏览器约束：

- **同源策略**：`localStorage` 按协议 + 主机 + 端口隔离；`file://` 与不同端口间不共享。
- **异常**：隐私模式、禁用第三方 Cookie / 站点存储时 `window.local_storage()` 或 `set_item` 可能抛 `SecurityError` / `QuotaExceededError`；`set` 会返回带 `{:?}` 诊断的 `Err(String)`，不会 panic。
- **容量**：一般为 5–10 MB / 域，仅适合偏好与少量缓存。
- **JS 互操作**：`web_sys::Storage` 非 `Send/Sync`，`WebKv` 每次调用临时从 `web_sys::window()` 取句柄，本身零大小且满足 `Send + Sync`。

---

## 相关

- [设置持久化 settings](settings.md)（四端统一 typed KV，桌面落文件）
- [运行期权限 permissions](permissions.md)
- 源码：[`platform.rs`](../../../huiyu-gui-core/src/platform.rs) · [`web_kv.rs`](../../../huiyu-gui-platform-web/src/web_kv.rs)
