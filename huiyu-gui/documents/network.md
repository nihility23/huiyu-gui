# Network 网卡与网络状态

## 概述

网卡（Network）是**按平台分叉后端的网络接口枚举门面**：一次性读出本机接口表（名字 / 友好名 / 索引 / up / 回环 / 点对点 / 地址表），并给出「当前是否联网」「连接类型」「本机首选 IP」三个常用派生结论。它是纯查询组件，**不持有任何句柄、不需要关闭**。

| 平台 | 后端 | 数据来源 |
|------|------|----------|
| 桌面（Windows / macOS / Linux） | core 内建 `if-addrs` | Windows `GetAdaptersAddresses`、类 Unix `getifaddrs` |
| Android / iOS | core 内建 `if-addrs` | 同上（类 Unix 路径） |
| Web | `huiyu-gui-platform-web` 注入 `NetworkOps` | 浏览器沙箱**不暴露网卡**：只返回一条虚拟接口 + `navigator.onLine` / `navigator.connection.type` |

::: warning Network 与 Microphone / Camera 一样不是 DSL 组件
`Network` 标签不会被 `create_widget` 解析——它是**纯静态 API 门面**，在 Rust 回调中命令式调用；DSL 侧用普通 `Label` 承接结果即可。
:::

原生内建后端由 core 的 `sys-network` feature 门控（默认开启）；Web 能力由平台 crate 启动时经 `platform::set_network_ops` 注入。两者都没有时 `network_supported()` 为 `false`，枚举返回空表。

## 代码演示

DSL 侧只需要普通文本承接（示例页为「三张概要卡 + 接口清单」）：

```qml
VLayout {
    HLayout {
        VLayout {
            Label { text: "在线状态" font-size: 12px color: #909399 width: match_parent height: 20px }
            Label { text: {{online_text}} font-size: 22px font-weight: bold color: #1f2329 width: match_parent height: 30px }
        }
        VLayout {
            Label { text: "连接类型" font-size: 12px color: #909399 width: match_parent height: 20px }
            Label { text: {{type_text}} font-size: 22px font-weight: bold color: #1f2329 width: match_parent height: 30px }
        }
    }
    Label { text: {{interfaces_text}} font-size: 13px color: #606266 width: match_parent height: wrap_content multiline: true }
    Button { text: "重新枚举" @click: "refresh_network" }
}
```

Rust 回调侧格式化（经 `global_api` 门面，底层转发 core 静态门面 `Network`）：

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn refresh_network(&mut self) {
    if !global_api::network_supported() {
        self.online_text = "不可用".to_string();
        return;
    }
    self.online_text = if global_api::network_is_online() { "在线" } else { "离线" }.to_string();
    self.type_text = global_api::network_connection_type().label().to_string();
    self.ip_text = global_api::network_primary_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "—".to_string());

    let mut out = String::new();
    for i in global_api::network_list_interfaces() {
        // NetworkInterfaceInfo 字段见下节；地址是「一接口多地址」（IPv4 + IPv6 并存）
        out.push_str(&format!("{} [{}] {}\n", i.name, if i.is_up { "up" } else { "down" },
            i.addresses.iter().map(|a| a.ip.to_string()).collect::<Vec<_>>().join(" · ")));
    }
    self.interfaces_text = out.trim_end().to_string();
}
```

完整示例见 `assets/ac/network.ui` + `view/network.rs`（启动中心「网卡与网络状态」页：概要三卡 + 接口清单 + 重新枚举）。

## Network API（global_api 门面函数，全部为静态查询）

| 函数 | 说明 |
|------|------|
| `network_supported() -> bool` | 当前平台是否具备枚举后端（原生看 `sys-network`，Web 看能力槽是否注入） |
| `network_list_interfaces() -> Vec<NetworkInterfaceInfo>` | 枚举**全部**接口（含回环），按系统返回顺序排列；无后端或枚举失败返回空表 |
| `network_is_online() -> bool` | 原生判据 = 存在「非回环 + up + 至少一条非 link-local 地址」的接口；Web 即 `navigator.onLine` |
| `network_connection_type() -> NetworkConnectionType` | 当前连接类型（原生启发式、Web 取浏览器上报），枚举值 `Ethernet` / `Wifi` / `Cellular` / `Unknown` |
| `network_primary_ip() -> Option<IpAddr>` | 本机首选 IP：优先第一个「非回环 + up」接口的 IPv4 全局地址，退化到其 IPv6 地址 |

## 数据结构

`NetworkInterfaceInfo`（一个网卡）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `name` | `String` | 系统标识名：类 Unix 为 `en0` / `eth0` / `wlan0`，Windows 为适配器唯一名（GUID 形状） |
| `friendly_name` | `Option<String>` | 友好名（**仅 Windows** 提供，如「以太网」「WLAN」；其余平台为 `None`） |
| `index` | `Option<u32>` | 系统接口索引（`if_nametoindex` / Windows `IfIndex`） |
| `is_loopback` | `bool` | 是否回环接口（所有地址都是 `127.0.0.1` / `::1`） |
| `is_up` | `bool` | 是否处于 up（operational up）状态 |
| `is_p2p` | `bool` | 是否点对点接口（VPN / 隧道类） |
| `addresses` | `Vec<NetworkAddress>` | 该接口上的地址表（可能同时含 IPv4 与 IPv6） |

`NetworkAddress`（一条地址）：`ip: IpAddr`、`netmask: Option<IpAddr>`（与 `ip` 同族，取不到为 `None`）、`prefix_len: Option<u8>`（CIDR 前缀，如 `24` / `64`）。

`NetworkConnectionType`：`Ethernet` / `Wifi` / `Cellular` / `Unknown`，另提供 `as_str()`（稳定短名，便于拼 UI/日志）与 `label()`（中文名）。

## 平台差异与已知取舍

- **Web 端拿不到真实网卡**：浏览器沙箱不暴露接口清单，后端只返回一条 `name = "browser"` 的虚拟接口（`addresses` 为空），在线状态与连接类型取自浏览器 API。故 Web 页面上看到的是「浏览器视角」，不是机器真实网卡表。
- **连接类型在原生端是启发式**：只能看接口名推断（`wl*` / `wlan*` → Wi-Fi、`en*` / `eth*` → 以太网、`rmnet*` / `ccmni*` → 蜂窝），Windows 还会结合友好名（含「无线」「以太」等）判断，**不保证准确**；要精确判定需要平台专属 API（如 Windows `INetworkListManager`、Android `ConnectivityManager`）。
- **不含 MAC 地址**：`if-addrs` 不提供，跨端取 MAC 需要 ioctl / sysctl 分支，留作后续扩展。
- **不做 Wi-Fi 扫描 / 连接 / 吞吐统计**：本组件只做「看」，不做「管」。
- **开销**：原生端一次枚举是毫秒级系统调用，但**不建议逐帧轮询**；示例页只在进入与点击「重新枚举」时各读一次（`network_connection_type()` / `network_is_online()` 在原生端内部也会各枚举一次，若同一帧要拿多个结论，建议直接基于 `list_interfaces()` 自行计算）。

## 注意

- 回环接口也会出现在结果里（`is_loopback = true`），做「可用地址」筛选时按需过滤。
- `is_up` 反映的是**接口状态**，不等于「能上外网」；`network_is_online()` 用的是「非回环 + up + 非 link-local 地址」的组合判据，也仍可能被防火墙 / 路由策略影响。
- Web 端 `navigator.connection` 是实验性 API（部分浏览器不可用），取不到时 `connection_type()` 返回 `Unknown`，不会 panic。

## 相关组件

- [Microphone 麦克风采集](microphone.md)
- [Camera 摄像头采集](camera.md)
- [Label 文本标签](label.md)
