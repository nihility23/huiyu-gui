//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/network`）。
//! 演示**非 DSL 组件** [`Network`]（core 内静态门面）：
//!
//! 1. 原生端（`sys-network` feature）由 if-addrs 一次性读取系统接口表，按接口名把
//!    「一地址一条目」的扁平结果归并成接口级结构（名字/友好名/索引/up/回环/点对点/地址表）；
//!    详情字段（网关/DNS/MTU/MAC/DHCP）由平台补充数据源填充：Windows 走 PowerShell
//!    `Get-Net*` 单次调用、Linux 读 `/proc/net/route` 与 `/sys/class/net`，取不到即 `None`；
//! 2. Web 端浏览器**不暴露网卡**：后端只返回一条虚拟接口「browser」，在线状态取
//!    `navigator.onLine`、连接类型取 `navigator.connection.type`（取不到即「未知」）；
//! 3. 连接类型在原生端是**启发式**推断（`wl*` → Wi-Fi、`en*/eth*` → 以太网、
//!    `rmnet*/ccmni*` → 蜂窝），不保证准确；Web 端以浏览器上报为准；
//! 4. 「进入」与「重新枚举」各做一次系统枚举（后者走 `network_refresh()` 强制重算并
//!    回写 2 秒 TTL 缓存）；30fps 的 tick 只读一个原子标记（网络探测结果回投），
//!    不碰系统接口表；
//! 5. 「网络探测」演示 D1：TCP 握手计时 + DNS 解析在**后台线程**跑，结果经原子标记回投
//!    （不在 UI 消息循环里同步等待）；Web 端没有原生 socket，直接给出不支持提示；
//! 6. 概要区展示 C2 快照字段（计费网络 / 省流量 / 快照年龄），接口清单展示 C1 详情与
//!    C3 的计费标记——取不到一律显示「—/无法判定」，不拿 0 或空串冒充。
//!
//! `Network` **只做看、不做管**：改 IP/网关、Wi-Fi 扫描、流量统计明确不在门面内
//! （Roadmap M14 E 组），本页亦不提供入口。

#[cfg(not(target_arch = "wasm32"))]
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 清单最多展开的接口条数（每个接口 3 行，过多会溢出卡片）
const MAX_LISTED: usize = 4;

/// D1 探测目标：443 端口握手一次 + 域名解析，3s 超时（断网时能较快失败）
/// （Web 端没有原生 socket，探测分支不参与编译）
#[cfg(not(target_arch = "wasm32"))]
const PROBE_HOST: &str = "www.baidu.com";
#[cfg(not(target_arch = "wasm32"))]
const PROBE_PORT: u16 = 443;
#[cfg(not(target_arch = "wasm32"))]
const PROBE_TIMEOUT_MS: u32 = 3000;

/// 后台探测结果（`None` = 尚无结果）与完成标记（由帧 tick 轮询取回）
static PROBE_RESULT: Mutex<Option<String>> = Mutex::new(None);
static PROBE_DONE: AtomicBool = AtomicBool::new(false);

/// 后台枚举完成标记：进入页面 / 点「重新枚举」时，把可能耗时数秒的枚举（Windows 的
/// PowerShell `Get-Net*` 详情查询冷启动即需 2~4 秒）放到后台线程强制刷新 core 的 2 秒快照缓存，
/// 完成后由帧 tick 取回并只读缓存刷新文本——避免在 UI 消息循环里同步阻塞导致页面切换后仍显示旧内容。
static NET_REFRESH_DONE: AtomicBool = AtomicBool::new(false);

/// 起后台线程强制刷新一次网络快照（写入 core 缓存后置位 [`NET_REFRESH_DONE`]）。
///
/// `network_refresh` 是**阻塞**调用（同 `tcp_ping`/`dns_lookup`），不能在 `on_create`/回调里
/// 直接在 UI 线程跑，否则整个消息循环连同页面切换都会被卡住数秒。
fn schedule_network_refresh() {
    NET_REFRESH_DONE.store(false, Ordering::Relaxed);
    std::thread::spawn(|| {
        let _ = global_api::network_refresh();
        NET_REFRESH_DONE.store(true, Ordering::Relaxed);
    });
}

/// `Option<bool>` 的三态展示：取不到与「否」必须区分（C3 契约）
fn tri(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "是",
        Some(false) => "否",
        None => "无法判定",
    }
}

/// `Option<T>` 的展示：`None` 显示为「—」而非 0/空串
fn or_dash<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map(|x| x.to_string()).unwrap_or_else(|| "—".to_string())
}

/// 详情字段的数据源说明（不同平台能力差异大，页面上要照实标注）
fn source_text() -> &'static str {
    #[cfg(windows)]
    {
        "PowerShell Get-Net*（Windows）"
    }
    #[cfg(target_os = "linux")]
    {
        "/proc/net/route + /sys/class/net（Linux）"
    }
    #[cfg(target_os = "android")]
    {
        "if-addrs（Android 详情暂缺）"
    }
    #[cfg(target_os = "macos")]
    {
        "if-addrs（macOS 详情暂缺）"
    }
    #[cfg(target_os = "ios")]
    {
        "if-addrs（iOS 详情暂缺）"
    }
    #[cfg(target_arch = "wasm32")]
    {
        "浏览器 navigator（无接口详情）"
    }
}

/// 网卡信息视图模型
#[view("ui/ac/network.ui")]
pub struct NetworkView {
    /// 顶栏：接口总数（`{{count_text}}` 绑定）
    pub count_text: String,
    /// 概要卡：在线状态（`{{online_text}}` 绑定）
    pub online_text: String,
    /// 概要卡：连接类型（`{{type_text}}` 绑定）
    pub type_text: String,
    /// 概要卡：本机首选 IP（`{{ip_text}}` 绑定）
    pub ip_text: String,
    /// 快照属性：计费网络 / 省流量 / 快照年龄（`{{detail_text}}` 绑定）
    pub detail_text: String,
    /// 接口清单（`{{interfaces_text}}` 绑定）
    pub interfaces_text: String,
    /// D1 探测结果（`{{probe_text}}` 绑定）
    pub probe_text: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
}

impl NetworkView {
    /// 读取快照并刷新全部文本（走 core 的 2 秒缓存，毫秒级、不阻塞 UI）。
    ///
    /// 强制重算由后台线程 [`schedule_network_refresh`] 负责：进入页面与点「重新枚举」都先起后台
    /// 刷新、完成后经帧 tick 回投再调本函数读缓存。Web 端只有虚拟接口。
    fn reload(&mut self) {
        if !global_api::network_supported() {
            self.count_text = "无枚举后端".to_string();
            self.online_text = "不可用".to_string();
            self.type_text = "未知".to_string();
            self.ip_text = "—".to_string();
            self.detail_text = "计费网络：无法判定 · 省流量模式：无法判定".to_string();
            self.interfaces_text =
                "当前平台没有网卡枚举后端：原生端需开启 core 的 sys-network feature，\nWeb 端需由平台层注入 NetworkOps 能力槽"
                    .to_string();
            self.probe_text = "无后端时不做探测".to_string();
            self.status_label = "网卡枚举不可用".to_string();
            return;
        }

        // C2：读快照缓存拿全量数据（接口表 + 在线 + 类型 + 计费）；后台线程刚强制刷新过，
        // 此处命中缓存不二次枚举，故不阻塞 UI（快照年龄按缓存已过期时间填写）。
        let snap = global_api::network_snapshot();
        self.online_text = if snap.online { "在线" } else { "离线" }.to_string();
        self.type_text = snap.connection_type.label().to_string();
        // 首选 IP 走同一份缓存（refresh 刚写回，不会二次枚举）
        self.ip_text = global_api::network_primary_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "—".to_string());
        self.count_text = format!("共 {} 个接口", snap.interfaces.len());
        self.detail_text = format!(
            "计费网络：{} · 省流量模式：{} · 快照年龄：{} ms\n详情数据源：{}",
            tri(snap.metered),
            tri(snap.save_data),
            snap.age_ms,
            source_text()
        );

        if snap.interfaces.is_empty() {
            self.interfaces_text = "未读取到任何接口（系统调用失败或后端不可用）".to_string();
            self.status_label = "接口表为空".to_string();
            return;
        }

        let mut out = String::new();
        for i in snap.interfaces.iter().take(MAX_LISTED) {
            let state = if i.is_up { "up" } else { "down" };
            let addrs = if i.addresses.is_empty() {
                "无地址".to_string()
            } else {
                i.addresses
                    .iter()
                    .map(|a| match a.prefix_len {
                        Some(p) => format!("{}/{}", a.ip, p),
                        None => a.ip.to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            // 友好名仅 Windows 提供（「以太网」「WLAN」），与系统标识名不同才并列显示；
            // Windows 的标识名是 GUID 形状（太长且不可读），此时只显示友好名。
            let title = match i.friendly_name.as_deref() {
                Some(f) if !f.is_empty() && f != i.name => {
                    if i.name.starts_with('{') && i.name.ends_with('}') {
                        f.to_string()
                    } else {
                        format!("{}（{}）", f, i.name)
                    }
                }
                _ => i.name.clone(),
            };
            out.push_str(&format!("{} [{}] {}\n", title, state, addrs));
            // C1 详情一行：取不到显示「—」（不拿 0/空串冒充）
            let mut extras: Vec<String> = vec![
                format!("网关 {}", or_dash(i.gateway)),
                format!("MTU {}", or_dash(i.mtu)),
                format!("DHCP {}", tri(i.is_dhcp)),
                format!("MAC {}", or_dash(i.hw_addr.clone())),
            ];
            if i.is_loopback {
                extras.push("回环".to_string());
            }
            if i.is_p2p {
                extras.push("点对点".to_string());
            }
            out.push_str(&format!("    {}\n", extras.join(" · ")));
            let dns = if i.dns.is_empty() {
                "—".to_string()
            } else {
                i.dns
                    .iter()
                    .map(|ip| ip.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            out.push_str(&format!("    DNS {}\n", dns));
        }
        if snap.interfaces.len() > MAX_LISTED {
            out.push_str(&format!(
                "…… 其余 {} 个接口未展开\n",
                snap.interfaces.len() - MAX_LISTED
            ));
        }
        self.interfaces_text = out.trim_end().to_string();
        self.status_label = format!(
            "已读取快照：{} 个接口，本机{}",
            snap.interfaces.len(),
            self.online_text
        );
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl NetworkView {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：进入即起后台线程读一次接口表（不阻塞 UI，结果由帧 tick 回投）
    async fn on_create(&mut self) {
        debug!("[NetworkView] View created");
        self.probe_text = "未探测（点「网络探测」在后台线程跑 TCP 握手 + DNS 解析）".to_string();
        if global_api::network_supported() {
            self.status_label = "正在后台读取网络快照…".to_string();
            schedule_network_refresh();
        } else {
            // 无后端：直接给出说明文本（不碰任何系统调用）
            self.reload();
        }
    }

    /// 「重新枚举」：起后台线程强制重算快照（网络热插拔后立即反映，不阻塞 UI）
    #[callback]
    async fn refresh_network(&mut self) {
        debug!("[NetworkView] refresh_network");
        if global_api::network_supported() {
            self.status_label = "正在后台重新枚举…".to_string();
            schedule_network_refresh();
        } else {
            self.reload();
        }
    }

    /// 「网络探测」（D1）：TCP 握手计时 + DNS 解析在后台线程跑，结果由帧 tick 回投
    #[callback]
    async fn probe_network(&mut self) {
        debug!("[NetworkView] probe_network");
        #[cfg(target_arch = "wasm32")]
        {
            self.probe_text =
                "Web 端没有原生 socket，无法做 TCP 探测；DNS 解析同样不可用（D1 仅原生端）"
                    .to_string();
            self.status_label = "当前平台不支持网络探测".to_string();
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            PROBE_DONE.store(false, Ordering::Relaxed);
            *PROBE_RESULT.lock().unwrap() = None;
            self.probe_text = format!(
                "探测中：TCP {}:{}（{} ms 超时）+ DNS 解析，后台线程执行、结果由帧 tick 取回",
                PROBE_HOST, PROBE_PORT, PROBE_TIMEOUT_MS
            );
            self.status_label = "探测已启动（不阻塞 UI 消息循环）".to_string();
            std::thread::spawn(|| {
                let ping = global_api::network_tcp_ping(PROBE_HOST, PROBE_PORT, PROBE_TIMEOUT_MS);
                let addrs = global_api::network_dns_lookup(PROBE_HOST);
                let ping_text = match ping {
                    Some(ms) => format!("TCP {}:{} 握手耗时 {} ms", PROBE_HOST, PROBE_PORT, ms),
                    None => format!(
                        "TCP {}:{} 连接失败或超过 {} ms",
                        PROBE_HOST, PROBE_PORT, PROBE_TIMEOUT_MS
                    ),
                };
                let dns_text = if addrs.is_empty() {
                    format!("DNS {} 未解析到地址", PROBE_HOST)
                } else {
                    format!(
                        "DNS {} → {}",
                        PROBE_HOST,
                        addrs
                            .iter()
                            .map(|a: &IpAddr| a.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                *PROBE_RESULT.lock().unwrap() = Some(format!("{}\n{}", ping_text, dns_text));
                PROBE_DONE.store(true, Ordering::Relaxed);
            });
        }
    }

    /// 逐帧轮询：先取回后台枚举结果（刷新文本），再取回探测结果——两者都只读原子标记/缓存，不碰系统调用
    #[callback]
    async fn on_frame_tick(&mut self) {
        // 后台线程已完成强制刷新（缓存已就绪）：只读缓存刷新文本，不阻塞 UI
        if NET_REFRESH_DONE.swap(false, Ordering::Relaxed) {
            self.reload();
        }
        if !PROBE_DONE.load(Ordering::Relaxed) {
            return;
        }
        PROBE_DONE.store(false, Ordering::Relaxed);
        if let Some(text) = PROBE_RESULT.lock().unwrap().take() {
            self.probe_text = text;
            self.status_label = "网络探测完成".to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn network_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/network").expect("view 'ac/network' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "network empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回
        assert!(!global_api::check_ui_is_window_root("ui/ac/network"));
        for cb in ["refresh_network", "probe_network", "on_frame_tick"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        for field in [
            "interfaces_text",
            "detail_text",
            "probe_text",
            "status_label",
        ] {
            assert!(ui.contains(field), "missing binding {field}");
        }
    }
}
