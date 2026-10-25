//! 设备调试工作台主视图（`designer/main`）。
//!
//! 首期（M9·F 先行批次）承载 S1 设备发现 + S3 实时 logcat：
//! - 设备表 / logcat 缓冲 / 后台任务结果都住在 [`crate::device`] 的静态量里，
//!   本视图只做「tick 取回 → 写字段 → 框架重绘」（与 example/usb.rs 同法）；
//! - 所有 adb 阻塞调用经 [`crate::device::run_in_bg`] 落后台线程，UI 回调零系统调用；
//! - Input 一律用 `@confirm` 把文本存进视图字段，动作按钮读字段执行——
//!   避免在回调里同步跑子进程。

use tracing::debug;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

use crate::device::{self, logcat};

/// 默认卸载/查询包名（示例工程身份，与 Cargo.toml metadata.hygui 一致）。
const DEFAULT_PKG: &str = "com.huiyu.gui.example";

/// 从 `event.value` 取输入框文本（@confirm/@change 载荷）。
fn event_text(event: &Event) -> String {
    event
        .value
        .as_ref()
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

/// 级别文本 → 字符（"all"/空 = 不过滤）。
fn parse_level(text: &str) -> Option<char> {
    let t = text.trim().to_uppercase();
    if t.is_empty() || t == "ALL" {
        None
    } else {
        t.chars().next().filter(|c| matches!(c, 'V' | 'D' | 'I' | 'W' | 'E' | 'F'))
    }
}

/// 设备工作台视图模型
#[view("designer/main.ui")]
pub struct WorkbenchView {
    /// 顶栏 adb 定位状态（`{{adb_status}}`）
    pub adb_status: String,
    /// 设备清单文本（`{{devices_text}}`）
    pub devices_text: String,
    /// 设备台数（`{{count_text}}`）
    pub count_text: String,
    /// logcat 采集状态（`{{log_status}}`）
    pub log_status: String,
    /// logcat 面板文本（`{{log_text}}`）
    pub log_text: String,
    /// 底部状态条（`{{status_label}}`）
    pub status_label: String,

    // ===== 以下为动作按钮读取的输入暂存（不直接绑定展示） =====
    /// 配对地址 IP:port（无线调试弹窗上的端口，每次打开会变）
    pub pair_addr: String,
    /// 配对码 6 位
    pub pair_code: String,
    /// 连接地址 IP:port 或 mDNS 名
    pub conn_addr: String,
    /// logcat tag 过滤（空 = 全量；默认 HuiyuGui）
    pub log_tag: String,
    /// logcat 关键字过滤
    pub keyword: String,
    /// logcat 级别过滤文本（all/V/D/I/W/E）
    pub level: String,
    /// 卸载目标包名
    pub pkg: String,
    /// adb 路径手填暂存（不绑定展示，Input 自持文本）
    pub adb_override_input: String,
    /// 「暂停/恢复」按钮文案（`{{pause_text}}`）
    pub pause_text: String,
}

impl WorkbenchView {
    /// 设备表 → 文本三件套（tick 与手动刷新共用）。
    fn refresh_devices_text(&mut self) {
        device::clamp_selected();
        let idx = device::SELECTED.load(std::sync::atomic::Ordering::Relaxed);
        self.devices_text = device::render_devices(idx);
        let n = device::DEVICES.lock().map(|g| g.len()).unwrap_or(0);
        self.count_text = format!("共 {n} 台");
    }

    /// 按当前过滤设置重算 log 文本（改过滤/暂停中强刷共用）。
    /// 同步推进 SENT 节流位：快照与视图一致性由 render_tail 单源保证。
    fn refresh_log_text(&mut self) {
        self.log_text = logcat::render_tail(parse_level(&self.level), &self.keyword);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WorkbenchView {
    /// 视图创建：拉起设备轮询线程（幂等）+ 初始文案。
    async fn on_create(&mut self) {
        debug!("[Workbench] view created");
        device::ensure_polling();
        self.adb_status = device::adb_status_text();
        self.log_tag = "HuiyuGui".to_string();
        self.pkg = DEFAULT_PKG.to_string();
        self.log_text = "（未开始采集：选中设备后点「开始采集」）".to_string();
        self.pause_text = "暂停".to_string();
        self.status_label = "欢迎使用设备工作台：设备每 2s 自动刷新；无线调试先在手机开发者选项开启「无线调试」".to_string();
        self.refresh_devices_text();
    }

    /// 帧 tick：取回设备表脏标记 / log 新行 / 后台任务结果。
    async fn on_frame_tick(&mut self) {
        if device::take_devices_dirty() {
            self.refresh_devices_text();
        }
        if let Some(text) = logcat::snapshot(parse_level(&self.level), &self.keyword) {
            self.log_text = text;
        }
        if let Some(msg) = device::take_pending_msg() {
            self.status_label = msg;
        }
        let running = logcat::is_running();
        let want = if running {
            format!("采集中 · {} · tag={}", logcat::current_serial(), if self.log_tag.is_empty() { "全量" } else { &self.log_tag })
        } else {
            "未采集".to_string()
        };
        if self.log_status != want {
            self.log_status = want;
        }
    }

    /// 「立即刷新」：清 adb 探测缓存重走定位链 + 后台立刻轮一次。
    #[callback]
    async fn refresh_devices(&mut self) {
        debug!("[Workbench] refresh_devices");
        self.adb_status = device::adb_status_text();
        device::run_in_bg(|| {
            device::poll_once();
            let n = device::DEVICES.lock().map(|g| g.len()).unwrap_or(0);
            format!("设备刷新完成：共 {n} 台")
        });
    }

    /// adb 路径手填（@confirm 存值，「应用」按钮生效）。
    #[callback]
    async fn cb_adb_path(&mut self, event: &Event) {
        self.adb_override_input = event_text(event);
    }

    /// 「应用路径」：手填生效（空串=恢复自动探测）并重刷界面。
    #[callback]
    async fn apply_adb_path(&mut self) {
        debug!("[Workbench] apply_adb_path: {:?}", self.adb_override_input);
        device::set_adb_path_override(&self.adb_override_input.clone());
        self.adb_status = device::adb_status_text();
        device::run_in_bg(|| {
            device::poll_once();
            "adb 路径已应用，设备表重探完成".to_string()
        });
    }

    #[callback]
    async fn cb_pair_addr(&mut self, event: &Event) {
        self.pair_addr = event_text(event);
    }
    #[callback]
    async fn cb_pair_code(&mut self, event: &Event) {
        self.pair_code = event_text(event);
    }

    /// 「配对」：adb pair（后台）。弹窗端口每次打开会变——失败提示里带这句。
    #[callback]
    async fn do_pair(&mut self) {
        let (addr, code) = (self.pair_addr.clone(), self.pair_code.clone());
        if addr.trim().is_empty() || code.trim().is_empty() {
            self.status_label = "配对需完整：IP:端口 + 配对码（都来自手机「无线调试」弹窗，端口每次打开会变）".to_string();
            return;
        }
        debug!("[Workbench] do_pair {addr} {code}");
        self.status_label = format!("正在配对 {addr} …");
        device::run_in_bg(move || match device::adb_path() {
            None => "配对失败：未找到 adb".to_string(),
            Some(adb) => {
                let out = device::adb::pair(&adb, &addr, &code).unwrap_or_else(|e| e);
                if out.contains("Successfully paired") {
                    format!("配对成功：{addr}（接着用主页面连接端口点「连接」）")
                } else {
                    format!("配对失败（排查：弹窗端口是否当次打开的新值 / 与手机同网段 / 关 AP 隔离）。原文：{}", out.trim())
                }
            }
        });
    }

    #[callback]
    async fn cb_conn_addr(&mut self, event: &Event) {
        self.conn_addr = event_text(event);
    }

    /// 「连接」：adb connect（后台）。留空则尝试 mDNS 自动发现的句柄名。
    #[callback]
    async fn do_connect(&mut self) {
        let addr = self.conn_addr.clone();
        debug!("[Workbench] do_connect {addr}");
        self.status_label = if addr.trim().is_empty() {
            "正在经 mDNS 自动发现连接（adb connect 无需参数由 daemon 处理，v1 请填 IP:端口）".to_string()
        } else {
            format!("正在连接 {addr} …")
        };
        device::run_in_bg(move || match device::adb_path() {
            None => "连接失败：未找到 adb".to_string(),
            Some(adb) => {
                let out = device::adb::connect(&adb, &addr).unwrap_or_else(|e| e);
                if out.contains("connected") {
                    format!("连接成功：{addr}（已进设备列表）")
                } else {
                    format!("连接失败：{out}（排查：用主页面「手机 IP + 连接端口」，不是配对弹窗的端口）")
                }
            }
        });
    }

    #[callback]
    async fn prev_device(&mut self) {
        device::step_selected(-1);
        self.refresh_devices_text();
    }

    #[callback]
    async fn next_device(&mut self) {
        device::step_selected(1);
        self.refresh_devices_text();
    }

    #[callback]
    async fn cb_log_tag(&mut self, event: &Event) {
        self.log_tag = event_text(event);
    }
    #[callback]
    async fn cb_keyword(&mut self, event: &Event) {
        self.keyword = event_text(event);
        // 暂停中改过滤也要即时反映（snapshot 在暂停期不产新）。
        self.refresh_log_text();
    }
    #[callback]
    async fn cb_level(&mut self, event: &Event) {
        self.level = event_text(event);
        self.refresh_log_text();
    }

    /// 「开始采集」：对选中设备起 logcat 流（换设备直接再点一次即迁移）。
    #[callback]
    async fn start_log(&mut self) {
        let Some(dev) = device::selected_device() else {
            self.status_label = "先选中一台在线设备（▶ 游标用「上一台/下一台」移动）".to_string();
            return;
        };
        debug!("[Workbench] start_log -> {}", dev.serial);
        if let (Some(adb), Some(serial)) = (device::adb_path(), Some(dev.serial.clone())) {
            logcat::start(adb, serial, self.log_tag.clone());
            self.status_label = format!("开始采集 {} 的 logcat（tag={:?}）", dev.display_name(), self.log_tag.clone());
        } else {
            self.status_label = "未找到 adb，无法采集".to_string();
        }
    }

    /// 「停止采集」：终止流并保留缓冲。
    #[callback]
    async fn stop_log(&mut self) {
        logcat::stop();
        self.status_label = "已停止采集（缓冲保留，可「保存」导出）".to_string();
    }

    /// 「暂停/恢复」按钮：UI 跟随冻结切换（采集继续）。
    #[callback]
    async fn toggle_pause(&mut self) {
        let now_paused = !logcat::is_paused();
        logcat::set_paused(now_paused);
        self.pause_text = if now_paused { "恢复跟随".to_string() } else { "暂停".to_string() };
        self.status_label = if now_paused {
            "已暂停滚动：日志继续入缓冲，恢复时一次追平".to_string()
        } else {
            "已恢复实时跟随".to_string()
        };
    }

    /// 「清空」：缓冲与计数清零。
    #[callback]
    async fn clear_log(&mut self) {
        logcat::clear_buf();
        self.log_text = "（已清空）".to_string();
    }

    /// 「保存」：当前缓冲全文落盘 target/designer_logcat_<秒>.txt。
    #[callback]
    async fn save_log(&mut self) {
        debug!("[Workbench] save_log");
        device::run_in_bg(|| {
            let name = format!(
                "target/designer_logcat_{}.txt",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            match logcat::dump_to_file(&name) {
                Ok(n) => format!("已保存 {n} 行到 {name}"),
                Err(e) => e,
            }
        });
    }

    #[callback]
    async fn cb_pkg(&mut self, event: &Event) {
        self.pkg = event_text(event);
    }

    /// 「卸载应用」：对选中设备卸载包名（先停再卸，避免常驻进程拦卸载）。
    #[callback]
    async fn uninstall_app(&mut self) {
        let Some(dev) = device::selected_device() else {
            self.status_label = "先选中一台在线设备".to_string();
            return;
        };
        let pkg = self.pkg.clone();
        debug!("[Workbench] uninstall {pkg} from {}", dev.serial);
        self.status_label = format!("正在卸载 {pkg} …");
        device::run_in_bg(move || match device::adb_path() {
            None => "卸载失败：未找到 adb".to_string(),
            Some(adb) => {
                let _ = device::adb::force_stop(&adb, &dev.serial, &pkg);
                let out = device::adb::uninstall(&adb, &dev.serial, &pkg).unwrap_or_else(|e| e);
                if out.contains("Success") {
                    format!("已卸载 {pkg}（{}/{}）", dev.display_name(), dev.kind().label())
                } else {
                    format!("卸载失败：{}", out.trim())
                }
            }
        });
    }
}
