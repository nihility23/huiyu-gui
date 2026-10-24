//! Web 网卡后端（core 的 [`NetworkOps`](huiyu_gui_core::platform::NetworkOps) 槽实现）
//!
//! 由 `web_platform::install()` 注入；只在 wasm32 目标编译。
//!
//! ⚠ 浏览器**不暴露**网卡清单：Web 世界没有 `getifaddrs` 的等价物，`navigator.connection`
//! 只给「连接类型 / 带宽档位」这类粗粒度信息，WebRTC 的 ICE 候选也拿不到接口名与掩码。
//! 故本后端只返回**一条虚拟接口**（`name = "browser"`、地址表为空），真实可用信息由
//! [`Network::is_online`](huiyu_gui_core::component::widget::network::Network::is_online)
//! 与 [`Network::connection_type`](huiyu_gui_core::component::widget::network::Network::connection_type)
//! 走独立字段提供。需要「本机 IP」的宿主必须改由服务端探测，不能指望浏览器自报。
//!
//! `navigator.connection`（Network Information API）目前仅 Chromium 系实现，Firefox/Safari
//! 上属性不存在，本模块统一回退 `Unknown`，不猜。

use huiyu_gui_core::component::widget::network::{NetworkConnectionType, NetworkInterfaceInfo};
use huiyu_gui_core::platform::NetworkOps;
use js_sys::Reflect;
use wasm_bindgen::prelude::JsValue;

/// 网卡枚举的 Web 后端。零大小：状态全在 `navigator` 里，无本地句柄。
pub struct WebNetwork;

impl NetworkOps for WebNetwork {
    /// 只返回一条「浏览器视角」的虚拟接口：在线状态取自 `navigator.onLine`，无地址。
    ///
    /// 接口名固定 `browser`，便于 UI 侧识别「这不是真实网卡」；地址表恒空，
    /// 因此 `Network::primary_ip` 在 Web 端恒为 `None`（见模块文档）。
    fn list_interfaces(&self) -> Vec<NetworkInterfaceInfo> {
        vec![NetworkInterfaceInfo {
            name: "browser".to_string(),
            friendly_name: Some("浏览器网络".to_string()),
            index: None,
            is_loopback: false,
            is_up: self.is_online(),
            is_p2p: false,
            addresses: Vec::new(),
        }]
    }

    /// `navigator.onLine`：只表示「是否有网络链路」，不代表能访问外网（服务器可能不可达）。
    fn is_online(&self) -> bool {
        web_sys::window()
            .map(|w| w.navigator().on_line())
            .unwrap_or(false)
    }

    /// `navigator.connection.type`（仅 Chromium 系提供）。
    ///
    /// 刻意**不**用 `effectiveType` 反推接入方式：它描述的是带宽档位（`4g`/`3g`…），
    /// 在有线/Wi-Fi 下同样会给 `4g`，据此判成蜂窝是错误信息。缺失即 `Unknown`。
    fn connection_type(&self) -> NetworkConnectionType {
        let Some(conn) = connection() else {
            return NetworkConnectionType::Unknown;
        };
        match read_str(&conn, "type").as_deref() {
            Some("wifi") => NetworkConnectionType::Wifi,
            Some("ethernet") => NetworkConnectionType::Ethernet,
            Some("cellular") => NetworkConnectionType::Cellular,
            // "none"/"unknown"/"other"/"bluetooth"/"wimax"：既非本框架枚举项，也无从确认接入方式
            _ => NetworkConnectionType::Unknown,
        }
    }
}

/// 取 `navigator.connection`；Firefox/Safari 上属性不存在，返回 `None`。
fn connection() -> Option<JsValue> {
    let nav: JsValue = web_sys::window()?.navigator().into();
    let conn = Reflect::get(&nav, &JsValue::from_str("connection")).ok()?;
    if conn.is_undefined() || conn.is_null() {
        None
    } else {
        Some(conn)
    }
}

fn read_str(obj: &JsValue, key: &str) -> Option<String> {
    Reflect::get(obj, &JsValue::from_str(key)).ok()?.as_string()
}
