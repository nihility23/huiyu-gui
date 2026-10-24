//! 网卡（网络接口）枚举门面（非 DSL 组件）
//!
//! 与 [`Camera`](crate::component::widget::camera::Camera) 同款「非 DSL 组件」形态：没有 widget 实例、
//! 不参与布局与绘制，只有一组**静态方法**对着进程级查询；视图侧把结果格式化后写进普通 `Label`
//! 的 `{{字段}}` 绑定即可（见 `ac/network.ui` 示例）。
//!
//! 平台后端（`sys-network` feature 门控）：
//! - **桌面 / Android / iOS**：core 内建 [`if_addrs::get_if_addrs`]（Windows 走
//!   `GetAdaptersAddresses`，类 Unix 走 `getifaddrs`），**无需注入**；
//! - **Web**：浏览器沙箱不暴露网卡清单，由 `huiyu-gui-platform-web` 注入
//!   [`NetworkOps`](crate::platform::NetworkOps)，只返回一条「浏览器视角」的虚拟接口
//!   （`navigator.onLine` 在线状态 + `navigator.connection.type` 连接类型）。
//!
//! 已知取舍（v1）：
//! - **不含 MAC 地址**：if-addrs 不提供，跨端取 MAC 需要 ioctl/sysctl 分支，留作后续扩展；
//! - 原生端的连接类型由接口名**启发式**推断（`wl*` → Wi-Fi、`en*/eth*` → 以太网、
//!   `rmnet*/ccmni*` → 蜂窝），不保证准确；Web 端以浏览器上报为准。

use std::net::IpAddr;

/// 一个网络接口上的一条地址（IPv4 或 IPv6）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkAddress {
    /// IP 地址。
    pub ip: IpAddr,
    /// 子网掩码（与 `ip` 同族；取不到时为 `None`）。
    pub netmask: Option<IpAddr>,
    /// CIDR 前缀长度（如 `24`、`64`）。
    pub prefix_len: Option<u8>,
}

/// 一个网络接口（网卡）及其全部地址与状态。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkInterfaceInfo {
    /// 系统标识名：类 Unix 为 `en0`/`eth0`/`wlan0`，Windows 为适配器唯一名（GUID 形状）。
    pub name: String,
    /// 友好名（仅 Windows 提供，如「以太网」「WLAN」；其余平台为 `None`）。
    pub friendly_name: Option<String>,
    /// 系统接口索引（`if_nametoindex` / Windows `IfIndex`）。
    pub index: Option<u32>,
    /// 是否回环接口（所有地址都是 127.0.0.1 / ::1）。
    pub is_loopback: bool,
    /// 是否处于 up（operational up）状态。
    pub is_up: bool,
    /// 是否点对点接口（VPN/隧道类）。
    pub is_p2p: bool,
    /// 该接口上的地址表（可能同时含 IPv4 与 IPv6）。
    pub addresses: Vec<NetworkAddress>,
}

/// 当前网络连接类型。
///
/// 原生端由接口名启发式推断（见模块文档），Web 端取自 `navigator.connection.type`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkConnectionType {
    /// 有线以太网。
    Ethernet,
    /// Wi-Fi 无线局域网。
    Wifi,
    /// 蜂窝移动网络。
    Cellular,
    /// 未知/无法判定（含无网络）。
    Unknown,
}

impl NetworkConnectionType {
    /// 稳定的短名称（便于直接拼进 UI 文本或日志）。
    pub fn as_str(self) -> &'static str {
        match self {
            NetworkConnectionType::Ethernet => "ethernet",
            NetworkConnectionType::Wifi => "wifi",
            NetworkConnectionType::Cellular => "cellular",
            NetworkConnectionType::Unknown => "unknown",
        }
    }

    /// 面向用户的中文名称。
    pub fn label(self) -> &'static str {
        match self {
            NetworkConnectionType::Ethernet => "有线以太网",
            NetworkConnectionType::Wifi => "Wi-Fi",
            NetworkConnectionType::Cellular => "蜂窝移动网络",
            NetworkConnectionType::Unknown => "未知",
        }
    }
}

/// 是否存在内建（core 内）的网卡枚举后端：仅原生目标且开启 `sys-network`。
#[cfg(all(feature = "sys-network", not(target_arch = "wasm32")))]
const BUILTIN_NETWORK: bool = true;
#[cfg(not(all(feature = "sys-network", not(target_arch = "wasm32"))))]
const BUILTIN_NETWORK: bool = false;

/// 网卡枚举门面（非 DSL 组件，全部为静态方法）。
pub struct Network;

impl Network {
    /// 当前平台是否具备网卡枚举能力：原生端取决于 `sys-network`，Web 端取决于能力槽是否注入。
    pub fn supported() -> bool {
        BUILTIN_NETWORK || crate::platform::network_ops_available()
    }

    /// 枚举本机全部网络接口（含回环），按系统返回顺序排列。
    ///
    /// 无后端或枚举失败时返回空表。原生端一次性读取系统接口表，耗时在毫秒级；
    /// Web 端只能返回虚拟接口（原因见模块文档）。
    pub fn list_interfaces() -> Vec<NetworkInterfaceInfo> {
        if BUILTIN_NETWORK {
            #[cfg(all(feature = "sys-network", not(target_arch = "wasm32")))]
            return native::list();
            #[cfg(not(all(feature = "sys-network", not(target_arch = "wasm32"))))]
            return Vec::new();
        }
        crate::platform::list_network_interfaces()
    }

    /// 当前是否联网。
    ///
    /// 原生端判据 = 存在「非回环 + up + 至少一条非 link-local 地址」的接口；
    /// Web 端即 `navigator.onLine`。无后端时恒 `false`。
    pub fn is_online() -> bool {
        if BUILTIN_NETWORK {
            return Self::list_interfaces()
                .iter()
                .any(|i| is_usable(i));
        }
        crate::platform::network_is_online()
    }

    /// 当前连接类型（原生端启发式、Web 端取浏览器上报）。
    pub fn connection_type() -> NetworkConnectionType {
        if BUILTIN_NETWORK {
            return Self::list_interfaces()
                .iter()
                .find(|i| is_usable(i))
                .map(guess_type_from_name)
                .unwrap_or(NetworkConnectionType::Unknown);
        }
        crate::platform::network_connection_type()
    }

    /// 本机首选 IP：优先第一个「非回环 + up」接口的 IPv4 全局地址，退化到其 IPv6 地址。
    ///
    /// 适合展示「本机地址」；无可用地址返回 `None`。
    pub fn primary_ip() -> Option<IpAddr> {
        let list = Self::list_interfaces();
        let usable = || list.iter().filter(|i| is_usable(i));
        usable()
            .flat_map(|i| i.addresses.iter())
            .find(|a| a.ip.is_ipv4() && !a.ip.is_loopback())
            .or_else(|| {
                usable()
                    .flat_map(|i| i.addresses.iter())
                    .find(|a| !a.ip.is_loopback() && !a.ip.is_unspecified())
            })
            .map(|a| a.ip)
    }
}

/// 接口是否「可用于承载流量」：非回环、处于 up、且至少一条非 link-local 地址。
fn is_usable(i: &NetworkInterfaceInfo) -> bool {
    !i.is_loopback
        && i.is_up
        && i.addresses
            .iter()
            .any(|a| !is_link_local(&a.ip))
}

fn is_link_local(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_link_local(),
        IpAddr::V6(v6) => (v6.segments()[0] & 0xffc0) == 0xfe80,
    }
}

/// 由接口名启发式推断连接类型（原生端只能看到名字，见模块文档「已知取舍」）。
fn guess_type_from_name(i: &NetworkInterfaceInfo) -> NetworkConnectionType {
    let name = i.name.to_ascii_lowercase();
    let friendly = i.friendly_name.as_deref().unwrap_or("").to_ascii_lowercase();
    // 系统标识名用**前缀**判定（`en0`/`eth0`/`wlan0`/`rmnet0`）；友好名（Windows 中文名）用包含。
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| name.starts_with(p));
    let friendly_has = |needles: &[&str]| needles.iter().any(|k| friendly.contains(k));
    if starts(&["wl", "wlan", "wifi"]) || friendly_has(&["wi-fi", "wifi", "无线"]) {
        NetworkConnectionType::Wifi
    } else if starts(&["rmnet", "ccmni", "wwan", "pdp"]) || friendly_has(&["蜂窝", "cell"]) {
        NetworkConnectionType::Cellular
    } else if starts(&["en", "eth"]) || friendly_has(&["以太", "ethernet"]) {
        NetworkConnectionType::Ethernet
    } else {
        NetworkConnectionType::Unknown
    }
}

/// 原生后端（if-addrs）：把「一地址一条目」的扁平结果按接口名归并成接口级结构。
#[cfg(all(feature = "sys-network", not(target_arch = "wasm32")))]
mod native {
    use super::{NetworkAddress, NetworkInterfaceInfo};
    use if_addrs::{get_if_addrs, IfAddr};
    use std::net::IpAddr;

    pub(super) fn list() -> Vec<NetworkInterfaceInfo> {
        let Ok(items) = get_if_addrs() else {
            tracing::warn!("[Network] get_if_addrs 失败，返回空表");
            return Vec::new();
        };
        let mut out: Vec<NetworkInterfaceInfo> = Vec::with_capacity(items.len());
        for item in items {
            let (addr, netmask, prefix_len) = match &item.addr {
                IfAddr::V4(v4) => (
                    IpAddr::V4(v4.ip),
                    Some(IpAddr::V4(v4.netmask)),
                    Some(v4.prefixlen),
                ),
                IfAddr::V6(v6) => (
                    IpAddr::V6(v6.ip),
                    Some(IpAddr::V6(v6.netmask)),
                    Some(v6.prefixlen),
                ),
            };
            // Windows 的 `GetAdaptersAddresses` 是一个适配器多条地址，用接口名归并；
            // 类 Unix 的 getifaddrs 同样一地址一条目，故两端共用这套归并逻辑。
            if let Some(exist) = out.iter_mut().find(|i| i.name == item.name) {
                exist.is_loopback = exist.is_loopback && item.addr.is_loopback();
                exist.addresses.push(NetworkAddress { ip: addr, netmask, prefix_len });
                continue;
            }
            out.push(NetworkInterfaceInfo {
                name: item.name.clone(),
                #[cfg(windows)]
                friendly_name: {
                    let a = item.adapter_name.trim();
                    if a.is_empty() { None } else { Some(a.to_string()) }
                },
                #[cfg(not(windows))]
                friendly_name: None,
                index: item.index,
                is_loopback: item.addr.is_loopback(),
                is_up: item.is_oper_up(),
                is_p2p: item.is_p2p(),
                addresses: vec![NetworkAddress { ip: addr, netmask, prefix_len }],
            });
        }
        out
    }
}
