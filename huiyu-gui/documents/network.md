# Network 网卡与网络状态

## 概述

网卡（Network）是**按平台分叉后端的网络接口枚举门面**：一次性读出本机接口表（名字 / 友好名 / 索引 / up / 回环 / 点对点 / 地址表 / 网关 / DNS / DHCP / MTU / MAC），并给出「当前是否联网」「连接类型」「计费网络」「省流量」「本机首选 IP」等派生结论。它是纯查询组件，**不持有任何句柄、不需要关闭**，也不修改任何网络配置。

| 平台 | 后端 | 数据来源 |
|------|------|----------|
| 桌面（Windows / macOS / Linux） | core 内建 `if-addrs` | Windows `GetAdaptersAddresses`、类 Unix `getifaddrs`；详情另见下表 |
| Android / iOS | core 内建 `if-addrs` | 同上（类 Unix 路径）；详情字段恒 `None` |
| Web | `huiyu-gui-platform-web` 注入 `NetworkOps` | 浏览器沙箱**不暴露网卡**：只返回一条虚拟接口 + `navigator.onLine` / `navigator.connection.type` / `connection.saveData` |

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
    // C2：一次 refresh 拿全量快照（接口表 + 在线 + 类型 + 计费），展示不再各自枚举
    let snap = global_api::network_refresh();
    self.online_text = if snap.online { "在线" } else { "离线" }.to_string();
    self.type_text = snap.connection_type.label().to_string();
    self.ip_text = global_api::network_primary_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "—".to_string());

    let mut out = String::new();
    for i in snap.interfaces.iter() {
        // NetworkInterfaceInfo 字段见下节；地址是「一接口多地址」（IPv4 + IPv6 并存）
        out.push_str(&format!("{} [{}] {}\n", i.name, if i.is_up { "up" } else { "down" },
            i.addresses.iter().map(|a| a.ip.to_string()).collect::<Vec<_>>().join(" · ")));
        // C1 详情：取不到显示「—」而非 0/空串；DHCP 是三态（Option<bool>）
        out.push_str(&format!("    网关 {} · MTU {} · DHCP {} · MAC {}\n",
            i.gateway.map(|g| g.to_string()).unwrap_or_else(|| "—".into()),
            i.mtu.map(|m| m.to_string()).unwrap_or_else(|| "—".into()),
            match i.is_dhcp { Some(true) => "是", Some(false) => "否", None => "无法判定" },
            i.hw_addr.clone().unwrap_or_else(|| "—".into())));
    }
    self.interfaces_text = out.trim_end().to_string();
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/network.ui` + `view/network.rs`（启动中心「网卡与网络状态」页：概要三卡 + 快照属性 + 接口详情清单 + 重新枚举 + 后台网络探测）。

## Network API（global_api 门面函数，全部为静态查询）

| 函数 | 说明 |
|------|------|
| `network_supported() -> bool` | 当前平台是否具备枚举后端（原生看 `sys-network`，Web 看能力槽是否注入） |
| `network_list_interfaces() -> Vec<NetworkInterfaceInfo>` | 枚举**全部**接口（含回环），按系统返回顺序排列；无后端或枚举失败返回空表 |
| `network_is_online() -> bool` | 原生判据 = 存在「非回环 + up + 至少一条非 link-local 地址」的接口；Web 即 `navigator.onLine` |
| `network_connection_type() -> NetworkConnectionType` | 当前连接类型（原生启发式、Web 取浏览器上报），枚举值 `Ethernet` / `Wifi` / `Cellular` / `Unknown` |
| `network_primary_ip() -> Option<IpAddr>` | 本机首选 IP：优先第一个「非回环 + up」接口的 IPv4 全局地址，退化到其 IPv6 地址 |
| `network_snapshot() -> NetworkSnapshot` | 一次返回接口表 + 在线 + 类型 + 计费 + 省流量，带 **2 秒 TTL 缓存**（同一帧多次读只枚举一次） |
| `network_refresh() -> NetworkSnapshot` | 强制重新枚举并回写缓存（网络热插拔后立即刷新用） |
| `network_metered() -> Option<bool>` | 是否计费网络（`None` = 本平台无法判定；C3） |
| `network_save_data() -> Option<bool>` | 是否开启省流量模式（`None` = 无法判定） |
| `network_tcp_ping(host, port, timeout_ms) -> Option<u32>` | TCP 握手耗时（毫秒），失败/超时返回 `None`（D1；**调用方应在后台线程跑**） |
| `network_dns_lookup(host) -> Vec<IpAddr>` | 域名解析，失败返回空表（D1；wasm 恒空） |
| `network_set_change_listener(Option<NetworkChangeListener>) -> bool` | 注册/取消变化监听（D2；Web 挂浏览器事件，原生 3s 轮询；重复注册以最后一次为准） |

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
| `gateway` | `Option<IpAddr>` | 默认网关（取不到为 `None`） |
| `dns` | `Vec<IpAddr>` | DNS 服务器（取不到为空表；Linux 为系统级 `/etc/resolv.conf`，不保证按接口精确） |
| `is_dhcp` | `Option<bool>` | 是否经 DHCP 获得地址（仅 Windows 能判定；其余平台 `None`） |
| `mtu` | `Option<u32>` | 接口 MTU（取不到为 `None`） |
| `hw_addr` | `Option<String>` | 硬件地址/MAC（形如 `00-11-22-33-44-55`） |

`NetworkAddress`（一条地址）：`ip: IpAddr`、`netmask: Option<IpAddr>`（与 `ip` 同族，取不到为 `None`）、`prefix_len: Option<u8>`（CIDR 前缀，如 `24` / `64`）。

`NetworkConnectionType`：`Ethernet` / `Wifi` / `Cellular` / `Unknown`，另提供 `as_str()`（稳定短名，便于拼 UI/日志）与 `label()`（中文名）。

`NetworkSnapshot`（`network_snapshot` / `network_refresh` 的返回项）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `interfaces` | `Vec<NetworkInterfaceInfo>` | 本机全部接口（含回环） |
| `online` | `bool` | 是否联网 |
| `connection_type` | `NetworkConnectionType` | 连接类型 |
| `metered` | `Option<bool>` | 是否计费网络（`None` = 无法判定） |
| `save_data` | `Option<bool>` | 是否省流量模式（`None` = 无法判定） |
| `age_ms` | `u64` | 快照年龄（毫秒）：刚生成时为 0，从缓存取出时按已过时间填写 |

`NetworkChangeListener = Arc<dyn Fn(&NetworkSnapshot) + Send + Sync>`：变化监听回调，收到的是**变化后的新快照**。

## 接口详情数据源

`if-addrs` 只给地址与掩码，详情由各平台的补充数据源填充，**取不到就是 `None` / 空表**（不拿 0 或空串冒充）：

| 平台 | 数据源 | 提供字段 |
|------|--------|----------|
| Windows | 单次 PowerShell 调用 `Get-NetIPConfiguration` / `Get-NetAdapter` / `Get-NetIPInterface`（UTF-8 + 无窗口），按接口友好名（`InterfaceAlias`）匹配 | 网关 / DNS / MTU / MAC / DHCP |
| Linux | `/proc/net/route`（默认网关）、`/sys/class/net/<if>/address`（MAC）、`.../mtu`、`/etc/resolv.conf`（系统级 DNS） | 网关 / DNS / MTU / MAC（DHCP 恒 `None`） |
| macOS / Android / iOS / Web | 暂不提供 | 全 `None` / 空表 |

::: tip 为什么 Windows 不用 `GetAdaptersAddresses` FFI
core 不引入 `windows` 依赖也不写 `unsafe`（纯 Rust 铁律）；PowerShell 方案每次真实枚举只起 **1 个**子进程（脚本输出在模块内再缓存 2 秒，按接口逐个问详情不会放大成 N 次），失败即返 `None`，不影响主流程。若将来需要避免子进程开销，再在桌面平台 crate 里（而非 core）实现 FFI 并注入能力槽。
:::

## 快照缓存（C2）

`is_online()` / `connection_type()` / `list_interfaces()` / `primary_ip()` / `metered()` / `save_data()` 全部走同一份 2 秒 TTL 快照：同一帧里连续调用 N 次只发生 **1 次**系统枚举（测试用 `__enumeration_count()` 断言）。网络热插拔后最多滞后一个 TTL；立即反映变化用 `network_refresh()`。「进入页面 + 重新枚举各一次」的设计无需保留——逐帧读快照也不会打爆系统调用。

## 诊断与变化通知（D1 / D2）

- **TCP 探测**：`network_tcp_ping(host, port, timeout_ms)` 用 `TcpStream::connect_timeout` 计时，返回 `Option<u32>`（失败/超时为 `None`）；`network_dns_lookup(host)` 用 `ToSocketAddrs` 解析。两者都是**阻塞调用**，必须在后台线程（或异步任务的阻塞段）执行，不得在 UI 消息循环里同步等；示例页把结果经原子标记回投给帧 tick。
- **变化监听**：`network_set_change_listener(Some(Arc::new(|snap| { ... })))` 注册后：
  - **Web**：`platform-web` 挂 `window` 的 `online`/`offline` 与 `navigator.connection` 的 `change` 事件，事件到达时强制 `refresh()` 一次再回调（关 Wi-Fi / 拔网线基本即时触发）；
  - **原生**：后台线程每 3 秒强制刷新一次快照，与上次的指纹（在线上/类型/接口名与地址）比较，有变化才回调；
  - 重复 `set` 以最后一次为准，`None` 取消；Windows 的 `NotifyIpInterfaceChange` 未采用（需 core 引入 windows-rs FFI），当前统一走轮询。
  - 回调内不得再调 `Network::*`（会与监听线程/事件重入互相等待）。

## 平台差异与已知取舍

- **Web 端拿不到真实网卡**：浏览器沙箱不暴露接口清单，后端只返回一条 `name = "browser"` 的虚拟接口（`addresses` 为空），在线状态与连接类型取自浏览器 API。故 Web 页面上看到的是「浏览器视角」，不是机器真实网卡表。
- **连接类型在原生端是启发式**：只能看接口名推断（`wl*` / `wlan*` → Wi-Fi、`en*` / `eth*` → 以太网、`rmnet*` / `ccmni*` → 蜂窝），Windows 还会结合友好名（含「无线」「wlan」「以太」等）判断，**不保证准确**；要精确判定需要平台专属 API（如 Windows `INetworkListManager`、Android `ConnectivityManager`）。
- **详情字段的平台差异**：MAC / MTU 仅 Windows 与 Linux 提供，网关 / DNS 仅 Windows 与 Linux 提供，DHCP 仅 Windows 能判定；macOS / Android / iOS / Web 恒 `None`（Roadmap M14 C1 的已知取舍）。
- **计费 / 省流量标记**：当前只有 Web 端点亮（`navigator.connection.type` / `saveData`）；原生端返回 `None`——`None` 表示「无法判定」，与「不计费」严格区分。
- **不做 Wi-Fi 扫描 / 连接 / 吞吐统计 / 改 IP 与网关**：本组件只做「看」，不做「管」（Roadmap M14 E 组已登记不做）。
- **开销**：原生端一次枚举是毫秒级系统调用，已由 2 秒 TTL 缓存兜住；逐帧读 `snapshot()` 只会在每个 TTL 边界发生一次真实枚举。`network_refresh()` 是强制枚举，适合「重新枚举」按钮，不适合逐帧调用。

## 注意

- **Windows 的 `name` / `friendly_name` 易混**：`if-addrs` 在 Windows 上把友好名填在 `name`、把适配器唯一名（GUID 形状）填在 `adapter_name`；本组件已对调成「`name` = GUID 唯一名、`friendly_name` = 可读名（如 `WLAN 3`）」。UI 展示请优先 `friendly_name`（示例页已做），拿 `name` 直接上屏会是一串 GUID。
- **Windows 详情已真机对账（2026-10）**：`WLAN 3` 的网关 / 掩码（`/24` = `255.255.255.0`）/ DHCP / DNS / MTU / MAC 与本机 `ipconfig /all` 逐项一致（详情匹配用的是友好名 `InterfaceAlias`，不是 GUID）。
- 回环接口也会出现在结果里（`is_loopback = true`），做「可用地址」筛选时按需过滤。
- `is_up` 反映的是**接口状态**，不等于「能上外网」；`network_is_online()` 用的是「非回环 + up + 非 link-local 地址」的组合判据，也仍可能被防火墙 / 路由策略影响。
- Web 端 `navigator.connection` 是实验性 API（部分浏览器不可用），取不到时 `connection_type()` 返回 `Unknown`，不会 panic。
- `tcp_ping` / `dns_lookup` 在 wasm 上恒返回 `None` / 空表（浏览器不暴露原生 socket）；变化监听在 Web 端由平台后端直接挂浏览器事件（不需要宿主自己监听）。
- 变化监听的回调在原生端运行于框架后台线程、在 Web 端运行于 JS 事件回调线程，都**不得**再调 `Network::*`，也不要长时间阻塞。

## 相关组件

- [Microphone 麦克风采集](microphone.md)
- [Camera 摄像头采集](camera.md)
- [Label 文本标签](label.md)
- [Usb USB 设备接入](usb.md)
- [Permissions 运行期权限](permissions.md)
