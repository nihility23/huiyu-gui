//! 视图导航上下文（跨视图传值基座）——M17 L8。
//!
//! 背景：[`Application::navigate_to_view_in_place`](crate::app::app::Application::navigate_to_view_in_place)
//! 会重建目标视图、丢失其内部态，而框架原本不提供「切换视图时携带参数、目标视图回读」的通道，
//! 逼应用自造进程级 `static + Mutex` 影子变量在视图间传值（易漏清、跨视图耦合、并发隐患）。
//!
//! 本模块把这层通用能力收归框架：一个按键值对（`String → String`）形式的**进程级上下文袋**，
//! 供导航前写入、目标视图 `on_create`/回调内读取。两种读取语义：
//! - [`take`]：消费式（取出即清除）——一次性传参，如首页选定工程根 → 工作台打开后即清，避免重复消费；
//! - [`get`]：持久式（读取不清除）——供视图重建后恢复状态，如返回工作台时据当前工程根重扫项目树。
//!
//! 便捷组合：[`Application::navigate_to_view_in_place_with`](crate::app::app::Application::navigate_to_view_in_place_with)
//! 先 [`set`] 再原地导航，一步完成「带 payload 切视图」。
//!
//! 存储用 `OnceLock<Mutex<HashMap<..>>>`：进程级单例、惰性初始化，`lock().ok()` 吞掉毒锁 panic
//! 与既有 `common::task` 队列同源做法；wasm 单线程下 `Mutex` 恒无竞争，行为一致。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static BAG: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn bag() -> &'static Mutex<HashMap<String, String>> {
    BAG.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 写入上下文值（持久式，多次 [`get`] 可读，直到 [`take`]/[`remove`] 或被同名覆盖）。
///
/// 毒锁（前次持有者 panic）时静默跳过——上下文袋是尽力而为的传值通道，不该因单次写失败打死 UI。
pub fn set(key: &str, value: &str) {
    if let Ok(mut m) = bag().lock() {
        m.insert(key.to_string(), value.to_string());
    }
}

/// 读取上下文值克隆（不清除）。无该键返回 `None`。
pub fn get(key: &str) -> Option<String> {
    bag().lock().ok().and_then(|m| m.get(key).cloned())
}

/// 取出并清除上下文值（消费式，一次性）。无该键返回 `None`。
pub fn take(key: &str) -> Option<String> {
    bag().lock().ok().and_then(|mut m| m.remove(key))
}

/// 显式清除某键；返回该键原本是否存在。
pub fn remove(key: &str) -> bool {
    bag().lock().ok().map(|mut m| m.remove(key).is_some()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_then_get_is_non_consumptive() {
        set("t.get", "v");
        assert_eq!(get("t.get").as_deref(), Some("v"));
        // get 不清除，可重复读
        assert_eq!(get("t.get").as_deref(), Some("v"));
        remove("t.get");
        assert_eq!(get("t.get"), None);
    }

    #[test]
    fn take_is_consumptive() {
        set("t.take", "x");
        assert_eq!(take("t.take").as_deref(), Some("x"));
        // 取后即消费，二次取为空
        assert_eq!(take("t.take"), None);
    }

    #[test]
    fn missing_key_reads_none() {
        assert_eq!(get("t.absent"), None);
        assert_eq!(take("t.absent"), None);
        assert!(!remove("t.absent"));
    }

    #[test]
    fn overwrite_replaces_value() {
        set("t.over", "a");
        set("t.over", "b");
        assert_eq!(get("t.over").as_deref(), Some("b"));
        remove("t.over");
    }
}
