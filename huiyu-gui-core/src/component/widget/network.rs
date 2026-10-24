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
//! ## 详情字段（网关 / DNS / MTU / MAC / DHCP）
//! if-addrs 只给地址与掩码，详情由各平台的补充数据源填充，**取不到就是 `None`/空表**：
//! - **Windows**：Windows PowerShell 的 `Get-NetIPConfiguration` / `Get-NetAdapter` /
//!   `Get-NetIPInterface`（单次调用、UTF-8 输出，按接口友好名匹配）。不用 core 直接
//!   `GetAdaptersAddresses` FFI，避免给核心 crate 引入 windows 依赖与 unsafe。
//! - **Linux**：`/proc/net/route`（默认网关）、`/sys/class/net/<if>/address`（MAC）、
//!   `/sys/class/net/<if>/mtu`、`/etc/resolv.conf`（系统级 DNS，非按接口精确）。
//! - **macOS / Android / iOS / Web**：暂不提供，恒 `None`。
//!
//! ## 快照与缓存（C2）
//! [`Network::snapshot`] 一次返回接口表 + 在线状态 + 连接类型 + 计费/省流量标记，并做
//! **2 秒 TTL 缓存**：同一帧内连续读只发生一次系统枚举，热插拔后最多滞后一个 TTL；
//! 需要立即反映变化用 [`Network::refresh`]。[`Network::is_online`] / [`Network::connection_type`]
//! 等便捷方法都走同一份缓存。
//!
//! 已知取舍（v1）：
//! - 原生端的连接类型由接口名**启发式**推断（`wl*` → Wi-Fi、`en*/eth*` → 以太网、
//!   `rmnet*/ccmni*` → 蜂窝），不保证准确；Web 端以浏览器上报为准；
//! - 计费/省流量标记目前只有 Web 端点亮（原生端返回 `None`，见 [`Network::metered`]）；
//! - 本门面**只读**：改 IP/网关、Wi-Fi 扫描、流量统计都不在 API 内（见 Roadmap M14 E 组）。

use crate::common::time_compat::Instant;
use once_cell::sync::Lazy;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

/// 快照缓存有效期：同一帧内多次读只枚举一次系统接口表。
const SNAPSHOT_TTL: Duration = Duration::from_millis(2000);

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
    /// 默认网关（取不到为 `None`）。
    pub gateway: Option<IpAddr>,
    /// DNS 服务器（取不到为空表；Linux 为系统级 `/etc/resolv.conf`，不保证按接口精确）。
    pub dns: Vec<IpAddr>,
    /// 是否经 DHCP 获得地址（仅 Windows 能判定；其余平台 `None`）。
    pub is_dhcp: Option<bool>,
    /// 接口 MTU（取不到为 `None`）。
    pub mtu: Option<u32>,
    /// 硬件地址（MAC，形如 `00-11-22-33-44-55`，取不到为 `None`）。
    pub hw_addr: Option<String>,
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

/// 一次网络状态快照（接口表 + 连接属性），由 [`Network::snapshot`] 返回。
#[derive(Clone, Debug)]
pub struct NetworkSnapshot {
    /// 本机全部接口（含回环），同 [`Network::list_interfaces`]。
    pub interfaces: Vec<NetworkInterfaceInfo>,
    /// 是否联网（判据见 [`Network::is_online`]）。
    pub online: bool,
    /// 连接类型。
    pub connection_type: NetworkConnectionType,
    /// 是否计费网络（`None` = 本平台无法判定）。
    pub metered: Option<bool>,
    /// 是否开启省流量模式（`None` = 本平台无法判定）。
    pub save_data: Option<bool>,
    /// 快照年龄（毫秒）：刚生成时为 0，从缓存取出时按已过时间填写。
    pub age_ms: u64,
}

/// 是否存在内建（core 内）的网卡枚举后端：仅原生目标且开启 `sys-network`。
#[cfg(all(feature = "sys-network", not(target_arch = "wasm32")))]
const BUILTIN_NETWORK: bool = true;
#[cfg(not(all(feature = "sys-network", not(target_arch = "wasm32"))))]
const BUILTIN_NETWORK: bool = false;

/// 缓存条目：生成时刻 + 快照（不含年龄，读取时再算）。
static SNAPSHOT_CACHE: Lazy<Mutex<Option<(Instant, NetworkSnapshot)>>> = Lazy::new(|| Mutex::new(None));

/// 系统枚举次数（缓存命中不计数）。供测试与性能取证使用。
static ENUMERATION_COUNT: AtomicU64 = AtomicU64::new(0);

/// 网卡枚举门面（非 DSL 组件，全部为静态方法）。
pub struct Network;

impl Network {
    /// 当前平台是否具备网卡枚举能力：原生端取决于 `sys-network`，Web 端取决于能力槽是否注入。
    pub fn supported() -> bool {
        BUILTIN_NETWORK || crate::platform::network_ops_available()
    }

    /// 一次性读取「接口表 + 在线状态 + 连接类型 + 计费/省流量」，带 2 秒 TTL 缓存。
    ///
    /// 这是 UI 侧的首选入口：同一帧里多处读状态只发生一次系统枚举。
    pub fn snapshot() -> NetworkSnapshot {
        let now = Instant::now();
        if let Ok(guard) = SNAPSHOT_CACHE.lock() {
            if let Some((at, snap)) = guard.as_ref() {
                let age = now.duration_since(*at);
                if age < SNAPSHOT_TTL {
                    let mut out = snap.clone();
                    out.age_ms = age.as_millis().min(u64::MAX as u128) as u64;
                    return out;
                }
            }
        }
        Self::refresh()
    }

    /// 强制重新枚举并写入缓存（网络热插拔后立即刷新用）。
    pub fn refresh() -> NetworkSnapshot {
        ENUMERATION_COUNT.fetch_add(1, Ordering::Relaxed);
        let interfaces = Self::enumerate();
        let (online, connection_type) = if BUILTIN_NETWORK {
            (
                interfaces.iter().any(is_usable),
                interfaces
                    .iter()
                    .find(|i| is_usable(i))
                    .map(guess_type_from_name)
                    .unwrap_or(NetworkConnectionType::Unknown),
            )
        } else {
            (
                crate::platform::network_is_online(),
                crate::platform::network_connection_type(),
            )
        };
        let snap = NetworkSnapshot {
            interfaces,
            online,
            connection_type,
            metered: crate::platform::network_is_metered(),
            save_data: crate::platform::network_save_data(),
            age_ms: 0,
        };
        if let Ok(mut guard) = SNAPSHOT_CACHE.lock() {
            *guard = Some((Instant::now(), snap.clone()));
        }
        snap
    }

    /// 枚举本机全部网络接口（含回环），按系统返回顺序排列。走快照缓存。
    ///
    /// 无后端或枚举失败时返回空表。原生端一次性读取系统接口表，耗时在毫秒级；
    /// Web 端只能返回虚拟接口（原因见模块文档）。
    pub fn list_interfaces() -> Vec<NetworkInterfaceInfo> {
        Self::snapshot().interfaces
    }

    /// 当前是否联网。走快照缓存。
    ///
    /// 原生端判据 = 存在「非回环 + up + 至少一条非 link-local 地址」的接口；
    /// Web 端即 `navigator.onLine`。无后端时恒 `false`。
    pub fn is_online() -> bool {
        Self::snapshot().online
    }

    /// 当前连接类型（原生端启发式、Web 端取浏览器上报）。走快照缓存。
    pub fn connection_type() -> NetworkConnectionType {
        Self::snapshot().connection_type
    }

    /// 是否计费网络（蜂窝/按流量计费）：`None` 表示本平台无法判定。
    ///
    /// 目前只有 Web 端能给出（`navigator.connection` 的 `type=cellular` 推断）；
    /// Android 的 `isActiveNetworkMetered`、iOS 的 `isExpensive` 待接入平台后端。
    pub fn metered() -> Option<bool> {
        Self::snapshot().metered
    }

    /// 是否开启省流量模式：`None` 表示无法判定（当前仅 Web 端可用）。
    pub fn save_data() -> Option<bool> {
        Self::snapshot().save_data
    }

    /// 本机首选 IP：优先第一个「非回环 + up」接口的 IPv4 全局地址，退化到其 IPv6 地址。
    ///
    /// 适合展示「本机地址」；无可用地址返回 `None`。
    pub fn primary_ip() -> Option<IpAddr> {
        let snap = Self::snapshot();
        let list = &snap.interfaces;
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

    // -------------------------------------------------------------------------
    // D1 诊断（纯 std，Web 不可用）
    // -------------------------------------------------------------------------

    /// TCP 连接探测：返回建立连接耗时（毫秒），超时/失败返回 `None`。
    ///
    /// **阻塞调用**（最长 `timeout_ms`），不要在 UI 回调里直接调；放到后台线程或
    /// 采集线程使用。`host` 可为主机名或 IP。Web 端 `std::net` 不可用，恒 `None`。
    pub fn tcp_ping(host: &str, port: u16, timeout_ms: u32) -> Option<u32> {
        tcp_ping_impl(host, port, timeout_ms)
    }

    /// DNS 解析（A/AAAA，取决于系统）：返回地址表，失败为空表。
    ///
    /// 同样**阻塞**，不要在 UI 回调里直接调。Web 端恒空。
    pub fn dns_lookup(host: &str) -> Vec<IpAddr> {
        dns_lookup_impl(host)
    }

    // -------------------------------------------------------------------------
    // D2 变化通知
    // -------------------------------------------------------------------------

    /// 注册网络变化回调（`None` = 停止监听）。返回是否成功启动/停止。
    ///
    /// - 原生端：后台线程每 3 秒 [`Network::refresh`] 一次，比较「在线状态 / 连接类型 /
    ///   接口名与地址集合」，有变化才回调（回调在后台线程执行，不得阻塞）；
    /// - Web 端：由平台后端监听 `window` 的 `online`/`offline` 与 `navigator.connection`
    ///   的 `change` 事件，事件到达时强制刷新一次快照再回调（无后端时返回 `false`）。
    ///
    /// 重复注册以最后一次为准。
    pub fn set_change_listener(listener: Option<NetworkChangeListener>) -> bool {
        set_change_listener_impl(listener)
    }

    // -------------------------------------------------------------------------
    // 内部
    // -------------------------------------------------------------------------

    /// 原生的系统枚举（不经过缓存）；无后端时走能力槽。
    fn enumerate() -> Vec<NetworkInterfaceInfo> {
        if BUILTIN_NETWORK {
            #[cfg(all(feature = "sys-network", not(target_arch = "wasm32")))]
            return native::list();
            #[cfg(not(all(feature = "sys-network", not(target_arch = "wasm32"))))]
            return Vec::new();
        }
        crate::platform::list_network_interfaces()
    }

    /// 系统枚举次数（缓存命中不计数）。测试/性能取证用。
    #[doc(hidden)]
    pub fn __enumeration_count() -> u64 {
        ENUMERATION_COUNT.load(Ordering::Relaxed)
    }

    /// 清空快照缓存（测试用）。
    #[doc(hidden)]
    pub fn __reset_snapshot_cache() {
        if let Ok(mut guard) = SNAPSHOT_CACHE.lock() {
            *guard = None;
        }
        ENUMERATION_COUNT.store(0, Ordering::Relaxed);
    }
}

/// 网络变化回调（在后台线程调用，不得阻塞）。
pub type NetworkChangeListener = std::sync::Arc<dyn Fn(&NetworkSnapshot) + Send + Sync + 'static>;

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
    if starts(&["wl", "wlan", "wifi"]) || friendly_has(&["wi-fi", "wifi", "wlan", "无线"]) {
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
            // 字段映射（易错点）：if-addrs 在 Windows 上把 `name` 填成**友好名**（如 "WLAN 3"），
            // 唯一名（GUID 形状的 `AdapterName`）才在 `adapter_name` 里；类 Unix 只有 `name`
            // （`en0`/`eth0`）。这里统一成「name = 系统标识名，friendly_name = 友好名」。
            // 注意 Windows 详情数据源是按**友好名**（`InterfaceAlias`）匹配的。
            #[cfg(windows)]
            let (name, friendly_name) = {
                let unique = item.adapter_name.trim();
                let friendly = item.name.trim();
                let name = if unique.is_empty() {
                    friendly.to_string()
                } else {
                    unique.to_string()
                };
                let friendly_name = if friendly.is_empty() {
                    None
                } else {
                    Some(friendly.to_string())
                };
                (name, friendly_name)
            };
            #[cfg(not(windows))]
            let (name, friendly_name): (String, Option<String>) = (item.name.clone(), None);
            // Windows 的 `GetAdaptersAddresses` 是一个适配器多条地址，用接口名归并；
            // 类 Unix 的 getifaddrs 同样一地址一条目，故两端共用这套归并逻辑。
            if let Some(exist) = out.iter_mut().find(|i| i.name == name) {
                exist.is_loopback = exist.is_loopback && item.addr.is_loopback();
                exist.addresses.push(NetworkAddress { ip: addr, netmask, prefix_len });
                continue;
            }
            let details = details_for(&name, friendly_name.as_deref());
            out.push(NetworkInterfaceInfo {
                name,
                friendly_name,
                index: item.index,
                is_loopback: item.addr.is_loopback(),
                is_up: item.is_oper_up(),
                is_p2p: item.is_p2p(),
                addresses: vec![NetworkAddress { ip: addr, netmask, prefix_len }],
                gateway: details.gateway,
                dns: details.dns,
                is_dhcp: details.is_dhcp,
                mtu: details.mtu,
                hw_addr: details.hw_addr,
            });
        }
        // 回环接口没有网关/DNS/MAC 意义，清掉以免 UI 误导
        for i in out.iter_mut().filter(|i| i.is_loopback) {
            i.gateway = None;
            i.dns.clear();
            i.is_dhcp = None;
            i.hw_addr = None;
        }
        out
    }

    /// 接口详情（各平台补充数据源；取不到就给默认空值）。
    #[derive(Default)]
    pub(super) struct NetDetails {
        pub gateway: Option<IpAddr>,
        pub dns: Vec<IpAddr>,
        pub is_dhcp: Option<bool>,
        pub mtu: Option<u32>,
        pub hw_addr: Option<String>,
    }

    #[cfg(windows)]
    fn details_for(_name: &str, friendly: Option<&str>) -> NetDetails {
        windows::details_for(friendly)
    }

    #[cfg(target_os = "linux")]
    fn details_for(name: &str, _friendly: Option<&str>) -> NetDetails {
        linux::details_for(name)
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    fn details_for(_name: &str, _friendly: Option<&str>) -> NetDetails {
        NetDetails::default()
    }

    /// Linux：/proc/net/route + /sys/class/net + /etc/resolv.conf。
    #[cfg(target_os = "linux")]
    mod linux {
        use super::NetDetails;
        use std::fs;
        use std::net::{IpAddr, Ipv4Addr};

        pub(super) fn details_for(name: &str) -> NetDetails {
            let mut d = NetDetails::default();
            d.mtu = fs::read_to_string(format!("/sys/class/net/{name}/mtu"))
                .ok()
                .and_then(|s| s.trim().parse().ok());
            d.hw_addr = fs::read_to_string(format!("/sys/class/net/{name}/address"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            d.gateway = gateway(name);
            d.dns = system_dns();
            d
        }

        /// `/proc/net/route`：Destination 全 0 且带 RTF_GATEWAY(0x2) 的行。
        fn gateway(name: &str) -> Option<IpAddr> {
            let text = fs::read_to_string("/proc/net/route").ok()?;
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() < 4 || cols[0] != name || cols[1] != "00000000" {
                    continue;
                }
                let flags = u32::from_str_radix(cols[3], 16).unwrap_or(0);
                if flags & 0x2 == 0 {
                    continue;
                }
                let raw = u32::from_str_radix(cols[2], 16).ok()?;
                return Some(IpAddr::V4(Ipv4Addr::from(raw.to_le_bytes())));
            }
            None
        }

        /// 系统级 DNS（/etc/resolv.conf 的 nameserver 行）。
        fn system_dns() -> Vec<IpAddr> {
            let Ok(text) = fs::read_to_string("/etc/resolv.conf") else {
                return Vec::new();
            };
            text.lines()
                .filter_map(|line| {
                    let mut parts = line.split_whitespace();
                    if parts.next() != Some("nameserver") {
                        return None;
                    }
                    parts.next()?.parse().ok()
                })
                .collect()
        }
    }

    /// Windows：单次 PowerShell 调用取全部接口详情（UTF-8 输出，按友好名匹配）。
    ///
    /// 不用 `GetAdaptersAddresses` FFI：那需要给 core 新增 windows crate 依赖与约百行
    /// unsafe 结构体遍历，收益只是省一次进程调用；外层还有 2 秒快照缓存兜底。
    #[cfg(windows)]
    mod windows {
        use super::NetDetails;
        use crate::common::time_compat::Instant;
        use once_cell::sync::Lazy;
        use std::net::IpAddr;
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        use std::sync::Mutex;
        use std::time::Duration;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        /// 脚本输出缓存的有效期：一次枚举会按接口逐个问详情，靠它把 N 次子进程压到 1 次。
        const OUTPUT_TTL: Duration = Duration::from_millis(2000);

        /// 上次脚本输出（时刻 + 全文，失败缓空串）。
        static OUTPUT: Lazy<Mutex<Option<(Instant, String)>>> = Lazy::new(|| Mutex::new(None));

        /// 输出每行：`友好名 \t 网关(逗号分隔) \t DNS(逗号分隔) \t MTU \t MAC \t DHCP(True/False)`
        const SCRIPT: &str = r#"
$ErrorActionPreference='SilentlyContinue';
[Console]::OutputEncoding=[Text.Encoding]::UTF8;
$mtu=@{}; $dhcp=@{};
Get-NetIPInterface -AddressFamily IPv4 | % { $mtu[$_.InterfaceAlias]=$_.NlMtu; $dhcp[$_.InterfaceAlias]=($_.Dhcp -eq 'Enabled') };
$mac=@{}; Get-NetAdapter | % { $mac[$_.InterfaceAlias]=$_.MacAddress };
Get-NetIPConfiguration | % {
  $gw=($_.IPv4DefaultGateway | % { $_.NextHop }) -join ',';
  $dns=($_.DNSServer | % { $_.ServerAddresses }) -join ',';
  "$($_.InterfaceAlias)`t$gw`t$dns`t$($mtu[$_.InterfaceAlias])`t$($mac[$_.InterfaceAlias])`t$($dhcp[$_.InterfaceAlias])"
} | Select-Object -First 64"#;

        pub(super) fn details_for(friendly: Option<&str>) -> NetDetails {
            let Some(friendly) = friendly.filter(|f| !f.is_empty()) else {
                return NetDetails::default();
            };
            let text = script_output();
            let Some(line) = text
                .lines()
                .find(|l| l.split('\t').next().map(|n| n.trim()) == Some(friendly))
            else {
                return NetDetails::default();
            };
            parse_line(line)
        }

        /// 取脚本输出（`OUTPUT_TTL` 内复用同一份）。
        ///
        /// 详情按接口逐个查，一次枚举就是 N 次询问；没有这层缓存会起 N 个 PowerShell
        /// 子进程。失败也缓存空串，避免每个接口都重试一次启动失败。
        fn script_output() -> String {
            if let Ok(guard) = OUTPUT.lock() {
                if let Some((at, text)) = guard.as_ref() {
                    if at.elapsed() < OUTPUT_TTL {
                        return text.clone();
                    }
                }
            }
            let text = run_script().unwrap_or_default();
            if let Ok(mut guard) = OUTPUT.lock() {
                *guard = Some((Instant::now(), text.clone()));
            }
            text
        }

        fn run_script() -> Option<String> {
            let out = Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
            Some(String::from_utf8_lossy(&out.stdout).into_owned())
        }

        fn parse_line(line: &str) -> NetDetails {
            let mut cols = line.split('\t');
            let _alias = cols.next();
            let gateway = cols.next().and_then(first_ip);
            let dns = cols
                .next()
                .map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect())
                .unwrap_or_default();
            let mtu = cols.next().and_then(|s| s.trim().parse().ok());
            let hw_addr = cols
                .next()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != "-");
            let is_dhcp = cols.next().and_then(|s| match s.trim().to_ascii_lowercase().as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            });
            NetDetails { gateway, dns, is_dhcp, mtu, hw_addr }
        }

        fn first_ip(s: &str) -> Option<IpAddr> {
            s.split(',').find_map(|v| v.trim().parse().ok())
        }
    }
}

// -----------------------------------------------------------------------------
// D1 / D2 的平台分叉实现（wasm 下 std::net 与线程都不可用）
// -----------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
fn tcp_ping_impl(host: &str, port: u16, timeout_ms: u32) -> Option<u32> {
    use std::net::{TcpStream, ToSocketAddrs};
    let timeout = Duration::from_millis(timeout_ms.max(1) as u64);
    let addrs: Vec<_> = (host, port).to_socket_addrs().ok()?.collect();
    for addr in addrs {
        let start = Instant::now();
        if TcpStream::connect_timeout(&addr, timeout).is_ok() {
            return Some(start.elapsed().as_millis().min(u64::MAX as u128) as u32);
        }
    }
    None
}

#[cfg(target_arch = "wasm32")]
fn tcp_ping_impl(_host: &str, _port: u16, _timeout_ms: u32) -> Option<u32> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn dns_lookup_impl(host: &str) -> Vec<IpAddr> {
    use std::net::ToSocketAddrs;
    let mut out: Vec<IpAddr> = Vec::new();
    if let Ok(addrs) = (host, 0u16).to_socket_addrs() {
        for a in addrs {
            if !out.contains(&a.ip()) {
                out.push(a.ip());
            }
        }
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn dns_lookup_impl(_host: &str) -> Vec<IpAddr> {
    Vec::new()
}

/// 变化监听线程的运行态：取走句柄即停（置位 + 唤醒，不 join）。
#[cfg(not(target_arch = "wasm32"))]
struct ChangeWatcher {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(not(target_arch = "wasm32"))]
static WATCHER: Lazy<Mutex<Option<ChangeWatcher>>> = Lazy::new(|| Mutex::new(None));

#[cfg(not(target_arch = "wasm32"))]
fn set_change_listener_impl(listener: Option<NetworkChangeListener>) -> bool {
    // 先停掉旧监听（无论是否要起新的）
    if let Ok(mut guard) = WATCHER.lock() {
        if let Some(old) = guard.take() {
            old.stop.store(true, Ordering::SeqCst);
        }
    }
    let Some(listener) = listener else {
        return true;
    };
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let thread_stop = stop.clone();
    let spawned = std::thread::Builder::new()
        .name("network-watch".to_string())
        .spawn(move || {
            let mut last = Network::refresh();
            let mut last_key = snapshot_key(&last);
            while !thread_stop.load(Ordering::SeqCst) {
                // 分段睡眠，停止指令最多滞后 250ms
                for _ in 0..12 {
                    if thread_stop.load(Ordering::SeqCst) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
                let now = Network::refresh();
                let key = snapshot_key(&now);
                if key != last_key {
                    last_key = key;
                    last = now;
                    listener(&last);
                }
            }
        })
        .is_ok();
    if !spawned {
        return false;
    }
    if let Ok(mut guard) = WATCHER.lock() {
        *guard = Some(ChangeWatcher { stop });
    }
    true
}

#[cfg(target_arch = "wasm32")]
fn set_change_listener_impl(listener: Option<NetworkChangeListener>) -> bool {
    // Web 无后台线程：交给平台后端挂浏览器事件（online/offline/connection.change）。
    crate::platform::network_set_change_listener(listener)
}

/// 变化判定的指纹：在线状态 + 连接类型 + 每个接口的 up 与地址集合。
#[cfg(not(target_arch = "wasm32"))]
fn snapshot_key(snap: &NetworkSnapshot) -> String {
    let mut out = format!("{}:{:?}", snap.online, snap.connection_type);
    for i in &snap.interfaces {
        out.push('|');
        out.push_str(&i.name);
        out.push(':');
        out.push_str(if i.is_up { "up" } else { "down" });
        for a in &i.addresses {
            out.push(',');
            out.push_str(&a.ip.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C2：同一 TTL 内连续读只发生一次枚举。
    ///
    /// 只验证能力槽路径（原生内建路径在测试机上也会枚举，同样受缓存约束，
    /// 但计数断言与机器上是否有网卡无关）。
    #[test]
    fn snapshot_is_cached_within_ttl() {
        Network::__reset_snapshot_cache();
        let _ = Network::snapshot();
        let after_first = Network::__enumeration_count();
        for _ in 0..5 {
            let _ = Network::snapshot();
        }
        assert_eq!(
            Network::__enumeration_count(),
            after_first,
            "TTL 内不应重复枚举"
        );
        Network::refresh();
        assert_eq!(
            Network::__enumeration_count(),
            after_first + 1,
            "refresh 必须强制重算"
        );
    }

    /// D1：本机回环端口探测应命中（100ms 量级），关闭端口应返回 None。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn tcp_ping_reports_open_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let rtt = Network::tcp_ping("127.0.0.1", port, 500);
        assert!(rtt.is_some(), "本地监听端口应探测成功");
        // 取一个刚释放的端口，探测应失败
        drop(listener);
        assert!(Network::tcp_ping("127.0.0.1", port, 200).is_none());
    }

    /// D1：本地域名解析（localhost 一定存在）。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn dns_lookup_localhost() {
        let ips = Network::dns_lookup("localhost");
        assert!(!ips.is_empty(), "localhost 应能解析出至少一个地址");
    }
}
