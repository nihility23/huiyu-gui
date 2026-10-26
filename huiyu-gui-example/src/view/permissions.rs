//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/permissions`）。
//! 演示 core 的**通用运行期权限桥**（[`platform::PermissionOps`] → [`global_api::permission_*`]）：
//!
//! 1. Android 的 `CAMERA` / `RECORD_AUDIO` 是 dangerous 权限，安装后必须运行期弹系统授权框；
//!    `INTERNET` 是普通权限，清单声明后安装即授予、**无法**也无法再弹框——页面照实区分两者；
//! 2. 「进入」即查询三项权限的当前状态（Android 经 JNI `checkSelfPermission`，毫秒级、线程安全）；
//! 3. 「申请授权」走 `permission_request`（不阻塞 UI 回调，Android 内部 `runOnUiThread` 投递），
//!    结果靠轮询：`FrameAnimation` 帧回调在**有待确认的申请时**每 200ms 查一次系统状态，
//!    用户点「允许/拒绝」后页面自动刷新，30s 无结果则停止轮询；
//! 4. 桌面 / iOS / Web 没有运行期危险权限（安装即生效 / Info.plist / 浏览器自己弹框），
//!    `permission_available()` 为 false——页面据此展示「后端是否可用」，而不是「权限被拒绝」；
//! 5. 权限本身由**打包选项**写进壳工程清单：
//!    `cargo hygui android --permissions network,camera,microphone`（缺省三组全开，`none` 全不声明）。
//!
//! 打开摄像头/麦克风时 core 仍会自己 `ensure_permission`（采集线程里等授权），本页只是把
//! 「授权」这一步显式暴露出来，便于在真机上先把权限理清再进采集页。

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 三项权限的 Android 原生名（与 `huiyu-gui-platform-android` 的 `permissions.rs` 同源）
const PERM_NETWORK: &str = "android.permission.INTERNET";
const PERM_CAMERA: &str = "android.permission.CAMERA";
const PERM_MICROPHONE: &str = "android.permission.RECORD_AUDIO";

/// 授权框等待上限：超时后停止逐帧轮询（用户可再点一次「申请授权」）
const WAIT_TIMEOUT: Duration = Duration::from_secs(30);
/// 轮询间隔：授权框停留期间每 200ms 查一次系统状态（足够跟手，也不打爆 JNI）
const POLL_INTERVAL: Duration = Duration::from_millis(200);
/// 发起后多久仍未授予就给一次「可能已被永久拒绝」提示（系统对 USER_FIXED 权限会静默忽略请求）
const HINT_AFTER: Duration = Duration::from_secs(3);

/// 待确认的授权申请（`None` = 空闲，帧回调直接返回，零系统调用）
struct Pending {
    started: Instant,
    last_poll: Instant,
    /// 本次申请的权限名与中文名：轮询时据此判断「这一项」是否已授予（单项成功也要收尾）
    permission: &'static str,
    label: &'static str,
    /// 是否已提示过「系统可能不会弹框」（USER_FIXED 时 request 静默无效）
    hinted: bool,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

/// 帧回调本次要做什么（空闲 / 该查一次状态 / 已超时）
enum Tick {
    Idle,
    Poll,
    Timeout,
}

/// 取一次待办状态（顺带节流与超时清理，避免在帧回调里直接持锁做 JNI 查询）
fn tick_state() -> Tick {
    let Ok(mut guard) = PENDING.lock() else { return Tick::Idle };
    let Some(pending) = guard.as_mut() else { return Tick::Idle };
    if pending.started.elapsed() >= WAIT_TIMEOUT {
        *guard = None;
        return Tick::Timeout;
    }
    if pending.last_poll.elapsed() >= POLL_INTERVAL {
        pending.last_poll = Instant::now();
        return Tick::Poll;
    }
    Tick::Idle
}

/// 开始等待一次授权结果
fn mark_pending(permission: &'static str, label: &'static str) {
    let now = Instant::now();
    if let Ok(mut guard) = PENDING.lock() {
        *guard = Some(Pending { started: now, last_poll: now, permission, label, hinted: false });
    }
}

/// 本次在途申请的目标（权限名 + 中文名）；拿不到锁视为空闲
fn pending_target() -> Option<(&'static str, &'static str)> {
    let guard = PENDING.lock().ok()?;
    guard.as_ref().map(|p| (p.permission, p.label))
}

/// 已等待超过 [`HINT_AFTER`] 仍未授予时返回一次 true（只提示一次）：此时多半是系统已固定拒绝
fn take_stuck_hint() -> bool {
    let Ok(mut guard) = PENDING.lock() else { return false };
    let Some(pending) = guard.as_mut() else { return false };
    if pending.hinted || pending.started.elapsed() < HINT_AFTER {
        return false;
    }
    pending.hinted = true;
    true
}

/// 结束等待（已拿到结果或用户再次点击）
fn clear_pending() {
    if let Ok(mut guard) = PENDING.lock() {
        *guard = None;
    }
}

/// 运行期权限视图模型
#[view("ui/ac/permissions.ui")]
pub struct PermissionsView {
    /// 顶栏：已授予数量（`{{count_text}}` 绑定）
    pub count_text: String,
    /// 网络权限状态（`{{network_state}}` 绑定）
    pub network_state: String,
    /// 摄像头权限状态（`{{camera_state}}` 绑定）
    pub camera_state: String,
    /// 麦克风权限状态（`{{microphone_state}}` 绑定）
    pub microphone_state: String,
    /// 权限来源与平台差异说明（`{{detail_text}}` 绑定）
    pub detail_text: String,
    /// 打包选项提示（`{{pack_text}}` 绑定）
    pub pack_text: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
}

impl PermissionsView {
    /// 刷新三项权限状态；返回是否**三项全部已授予**（仅 Android 有意义）。
    ///
    /// 无权限桥的平台不把「查不到」说成「被拒绝」：改为展示各后端是否可用。
    fn sync_states(&mut self) -> bool {
        if !global_api::permission_available() {
            self.count_text = "无需运行期授权".to_string();
            self.network_state = if global_api::network_supported() {
                "后端可用".to_string()
            } else {
                "无网卡后端".to_string()
            };
            self.camera_state = if global_api::camera_supported() {
                "后端可用".to_string()
            } else {
                "无摄像头后端".to_string()
            };
            self.microphone_state = if global_api::microphone_supported() {
                "后端可用".to_string()
            } else {
                "无麦克风后端".to_string()
            };
            self.detail_text =
                "当前平台没有运行期权限桥：桌面安装即生效，iOS 由 Info.plist 的用法说明承担，Web 由浏览器\
                 在调用摄像头/麦克风时自己弹框。卡片上的「不可用」指本机没有对应后端，不是权限被拒。"
                    .to_string();
            return false;
        }

        let network = global_api::permission_is_granted(PERM_NETWORK);
        let camera = global_api::permission_is_granted(PERM_CAMERA);
        let microphone = global_api::permission_is_granted(PERM_MICROPHONE);
        let granted = [network, camera, microphone].iter().filter(|v| **v).count();
        self.count_text = format!("已授予 {granted}/3");
        // 卡片里只放单行短状态（详情在下方说明卡）：状态变短也不会留下旧字形残影
        self.network_state = if network { "已授予" } else { "未声明" }.to_string();
        self.camera_state = if camera { "已授予" } else { "未授予" }.to_string();
        self.microphone_state = if microphone { "已授予" } else { "未授予" }.to_string();
        self.detail_text = if network {
            "Android：INTERNET 是普通权限，清单声明后安装即生效；CAMERA / RECORD_AUDIO 是 dangerous \
             权限，必须运行期点「允许」。授权结果由系统记忆，可随时在系统设置里撤销；采集开流前 \
             core 也会各自再确认一次。"
        } else {
            "Android：网络权限当前未声明（普通权限无法运行期申请）——需用打包选项 \
             --permissions network 重新出包并重装；摄像头 / 麦克风是 dangerous 权限，点「申请授权」\
             会弹系统对话框。"
        }
        .to_string();
        network && camera && microphone
    }

    /// 进入页面 / 点「重新检查」：查一次状态并给打包提示
    fn reload(&mut self) {
        let all = self.sync_states();
        self.pack_text =
            "清单权限由打包选项写入：cargo hygui android --permissions network,camera,microphone\
             （缺省全开；none 全不声明；运行期弹框只对已声明的权限有效）。"
                .to_string();
        self.status_label = if !global_api::permission_available() {
            "当前平台没有运行期权限桥（仅 Android 需要）".to_string()
        } else if all {
            "三项权限均已授予".to_string()
        } else {
            "已刷新权限状态；未授予项可点「申请授权」".to_string()
        };
    }

    /// 发起一次授权申请（`label` 用于文案）
    fn request(&mut self, permission: &'static str, label: &'static str) {
        if !global_api::permission_available() {
            self.status_label = format!("{label}权限：当前平台没有运行期权限桥（仅 Android 需要）");
            return;
        }
        if global_api::permission_is_granted(permission) {
            self.sync_states();
            self.status_label = format!("{label}权限已授予，无需再申请");
            return;
        }
        match global_api::permission_request(permission) {
            Ok(()) => {
                mark_pending(permission, label);
                self.status_label =
                    format!("已发起{label}授权框：请在系统对话框中点「允许」（本页会自动刷新）");
            }
            Err(e) => {
                clear_pending();
                self.status_label = format!("申请{label}权限失败：{e}");
            }
        }
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl PermissionsView {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：进入即查询一次三项权限
    async fn on_create(&mut self) {
        debug!("[PermissionsView] View created");
        clear_pending();
        self.reload();
    }

    /// 视图销毁：停止轮询（帧回调随视图一起停）
    async fn on_destroy(&mut self) {
        debug!("[PermissionsView] View destroyed");
        clear_pending();
    }

    /// 「重新检查」
    #[callback]
    async fn refresh_permissions(&mut self) {
        debug!("[PermissionsView] refresh_permissions");
        clear_pending();
        self.reload();
    }

    /// 网络权限：普通权限，只能检查（不能用运行期弹框补声明）
    #[callback]
    async fn request_network(&mut self) {
        self.sync_states();
        if !global_api::permission_available() {
            self.status_label =
                "当前平台没有运行期权限桥（网络权限由安装包声明或浏览器负责）".to_string();
        } else if global_api::permission_is_granted(PERM_NETWORK) {
            self.status_label = "网络权限已生效（INTERNET 是普通权限，安装即授予）".to_string();
        } else {
            self.status_label =
                "清单里没有声明 INTERNET：普通权限无法运行期申请，请用 --permissions network 重新出包"
                    .to_string();
        }
    }

    /// 摄像头权限：dangerous，弹系统授权框
    #[callback]
    async fn request_camera(&mut self) {
        self.request(PERM_CAMERA, "摄像头");
    }

    /// 麦克风权限：dangerous，弹系统授权框
    #[callback]
    async fn request_microphone(&mut self) {
        self.request(PERM_MICROPHONE, "麦克风");
    }

    /// 逐帧轮询：仅在有未完成的授权申请时查系统状态（空闲时立即返回，不碰 JNI）
    #[callback]
    async fn on_frame_tick(&mut self) {
        match tick_state() {
            Tick::Idle => {}
            Tick::Poll => {
                let all = self.sync_states();
                // 拿本次申请的目标：单项授予也要立即收尾，否则会一直轮询到 30s 再误报「超时」
                let target = pending_target();
                if all {
                    clear_pending();
                    self.status_label = "三项权限均已授予".to_string();
                } else if let Some((permission, label)) = target {
                    if global_api::permission_is_granted(permission) {
                        clear_pending();
                        self.status_label = format!("{label}权限已授予");
                    } else if take_stuck_hint() {
                        // 两次拒绝后 Android 会静默忽略后续请求：尽早说清楚去系统设置
                        self.status_label = format!(
                            "若系统没有弹出{label}授权框（已被永久拒绝），需到「设置 → 应用 → 权限」里手动开启"
                        );
                    }
                }
            }
            Tick::Timeout => {
                self.sync_states();
                self.status_label =
                    "授权未完成：可再点「申请授权」；若已被永久拒绝，需去系统设置里开启".to_string();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn permissions_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/permissions")
            .expect("view 'ac/permissions' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "permissions empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回
        assert!(!global_api::check_ui_is_window_root("ui/ac/permissions"));
        for cb in [
            "refresh_permissions",
            "request_network",
            "request_camera",
            "request_microphone",
            "on_frame_tick",
        ] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        for field in [
            "count_text",
            "network_state",
            "camera_state",
            "microphone_state",
            "detail_text",
            "pack_text",
            "status_label",
        ] {
            assert!(ui.contains(field), "missing binding {field}");
        }
    }
}
