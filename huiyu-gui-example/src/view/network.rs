//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/network`）。
//! 演示**非 DSL 组件** [`Network`]（core 内静态门面）：
//!
//! 1. 原生端（`sys-network` feature）由 if-addrs 一次性读取系统接口表，按接口名把
//!    「一地址一条目」的扁平结果归并成接口级结构（名字/友好名/索引/up/回环/点对点/地址表）；
//! 2. Web 端浏览器**不暴露网卡**：后端只返回一条虚拟接口「browser」，在线状态取
//!    `navigator.onLine`、连接类型取 `navigator.connection.type`（取不到即「未知」）；
//! 3. 连接类型在原生端是**启发式**推断（`wl*` → Wi-Fi、`en*/eth*` → 以太网、
//!    `rmnet*/ccmni*` → 蜂窝），不保证准确；Web 端以浏览器上报为准；
//! 4. 本页只在「进入」与「重新枚举」时读取一次接口表（不挂 FrameAnimation），
//!    避免对系统接口表做无谓的高频轮询；状态经 `{{}}` 绑定回推文本。
//!
//! 不含 MAC 地址（if-addrs 不提供，跨端取 MAC 需要 ioctl/sysctl 分支），也不做 Wi-Fi 扫描/连接。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 清单最多展开的接口条数（其余折叠成一行说明，避免一长串文本溢出卡片）
const MAX_LISTED: usize = 12;

/// 网卡信息视图模型
#[view("ac/network.ui")]
pub struct NetworkView {
    /// 顶栏：接口总数（`{{count_text}}` 绑定）
    pub count_text: String,
    /// 概要卡：在线状态（`{{online_text}}` 绑定）
    pub online_text: String,
    /// 概要卡：连接类型（`{{type_text}}` 绑定）
    pub type_text: String,
    /// 概要卡：本机首选 IP（`{{ip_text}}` 绑定）
    pub ip_text: String,
    /// 接口清单（`{{interfaces_text}}` 绑定）
    pub interfaces_text: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
}

impl NetworkView {
    /// 读取一次接口表并刷新全部文本（原生端毫秒级；Web 端只有虚拟接口）。
    fn reload(&mut self) {
        if !global_api::network_supported() {
            self.count_text = "无枚举后端".to_string();
            self.online_text = "不可用".to_string();
            self.type_text = "未知".to_string();
            self.ip_text = "—".to_string();
            self.interfaces_text =
                "当前平台没有网卡枚举后端：原生端需开启 core 的 sys-network feature，\nWeb 端需由平台层注入 NetworkOps 能力槽"
                    .to_string();
            self.status_label = "网卡枚举不可用".to_string();
            return;
        }

        let list = global_api::network_list_interfaces();
        let online = global_api::network_is_online();
        self.online_text = if online { "在线" } else { "离线" }.to_string();
        self.type_text = global_api::network_connection_type().label().to_string();
        self.ip_text = global_api::network_primary_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "—".to_string());
        self.count_text = format!("共 {} 个接口", list.len());

        if list.is_empty() {
            self.interfaces_text = "未读取到任何接口（系统调用失败或后端不可用）".to_string();
            self.status_label = "接口表为空".to_string();
            return;
        }

        let mut out = String::new();
        for i in list.iter().take(MAX_LISTED) {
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
            // 友好名仅 Windows 提供（「以太网」「WLAN」），与系统标识名不同才并列显示
            let mut extras: Vec<&str> = Vec::new();
            if let Some(f) = i.friendly_name.as_deref() {
                if !f.is_empty() && f != i.name {
                    extras.push(f);
                }
            }
            if i.is_loopback {
                extras.push("回环");
            }
            if i.is_p2p {
                extras.push("点对点");
            }
            out.push_str(&format!("{} [{}] {}", i.name, state, addrs));
            if !extras.is_empty() {
                out.push_str(&format!(" · {}", extras.join(" · ")));
            }
            out.push('\n');
        }
        if list.len() > MAX_LISTED {
            out.push_str(&format!("…… 其余 {} 个接口未展开\n", list.len() - MAX_LISTED));
        }
        self.interfaces_text = out.trim_end().to_string();
        self.status_label = format!(
            "已重新读取接口表：{} 个接口，本机{}",
            list.len(),
            self.online_text
        );
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl NetworkView {
    /// 视图创建：进入即读一次接口表
    async fn on_create(&mut self) {
        debug!("[NetworkView] View created");
        self.reload();
    }

    /// 「重新枚举」：再读一次接口表（网络热插拔后手动刷新）
    #[callback]
    async fn refresh_network(&mut self) {
        debug!("[NetworkView] refresh_network");
        self.reload();
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn network_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/network").expect("view 'ac/network' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "network empty content");
        // 根为 Window，可经 navigate_to_view 新开窗口进入
        assert!(global_api::check_ui_is_window_root("ac/network"));
        assert!(ui.contains("refresh_network"), "missing refresh_network callback");
        assert!(ui.contains("interfaces_text"), "missing interfaces_text binding");
    }
}
