//!
//! 从启动中心（`ac/launcher`）/ 组件示例库进入的演示页（`ac/camera`）。
//! 演示**非 DSL 组件** [`Camera`]（core 内静态门面，四端各有一套采集后端）与 DSL `Surface` 的配合：
//!
//! 1. 「打开摄像头」→ `global_api::camera_open` 发出打开请求（0 号设备，1280x720）。
//!    ⚠ **本调用是异步受理**：返回 true 只代表「请求已发出」——桌面要重开设备、Web 要走
//!    `getUserMedia`、Android/iOS 要过系统授权，都不会在本次调用内出结果；故紧接着就用
//!    `camera_bind_surface` 把帧上屏目标绑定到本页 `cam_surface` 曲面（绑定时不要求已就绪），
//!    终态由 core 弹全局通知播报；
//! 2. 实时预览无需任何手动重绘：`LoadingTick`（33ms）驱动 `Camera::tick_paint_all`
//!    把「比上次已上屏更新的帧」以 `Shape::Image` 提交到曲面双缓冲并只标脏该曲面，
//!    随后框架自动走**增量重绘**（只重画曲面矩形，不整窗全量重渲，保证连续帧帧率）；
//! 3. 「抓取一帧」→ `camera_read` 只读访问最新帧（尺寸/帧号，避免拷贝像素）；
//! 4. 「开始录像 / 停止录像」→ `camera_start_record` / `camera_stop_record`：采集帧在
//!    **预览降采样之前**送独立编码线程（openh264 → H.264 → `mp4` crate 封装 `avc1` 轨），
//!    产物是标准 MP4；停止后 `record_info` 常驻显示落盘路径（`on_frame_tick` 只在录制中
//!    刷新进度，不会把停止后的路径刷掉）；
//! 5. 「关闭摄像头」→ `camera_close` 停线程并释放设备（进行中的录像一并封盘）；
//!    设备回收另有生命周期钩子 `on_leave`（导航离开 / 关窗）兜住；
//! 6. 「← 返回首页」→ `navigate_to_view_in_place("ui/ac/launcher")`：本页根为 `VLayout`（非
//!    Window），原地进入、原地返回，不会额外弹窗。
//!
//! 状态文本经 `{{status_label}}` 属性绑定动态更新（回调后框架自动 apply_attr_bindings）。
//! 四端均可采集：桌面（nokhwa）/ Web（`getUserMedia` + 离屏 canvas 取帧）/ Android（NDK
//! Camera2）/ iOS（AVFoundation）。`open` 返回 `false` 只发生在「本平台发不出请求」时
//! （未注入后端、或 Web 不在 HTTPS/localhost 安全上下文）。真机侧需事先声明权限：
//! Android `android.permission.CAMERA`、iOS `NSCameraUsageDescription`。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 本示例摄像头的逻辑 id（全局注册表键）
const CAM_ID: &str = "demo_cam";

/// 预览曲面的 DSL 字符串 id（与 camera.ui 中 Surface { id: cam_surface } 一致）
const SURFACE_ID: &str = "cam_surface";

/// 录像进度刷新节流：每 3 个 tick（约 100ms）采样一次
const RECORD_EVERY: u64 = 3;

/// 录像落盘路径：桌面写 `target/camera_demo.mp4`（每次开始录像覆盖同名文件）；
/// Web 端无文件系统，路径只用于展示（其录像后端未编译进来，`camera_record_supported` 为 false）。
fn record_path() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        "camera_demo.mp4".to_string()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target/camera_demo.mp4")
            .to_string_lossy()
            .to_string()
    }
}

/// 摄像头预览视图模型
#[view("ui/ac/camera.ui")]
pub struct CameraView {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 录像结果栏（`{{record_info}}` 绑定）：录制中显示进度，停止后路径常驻
    pub record_info: String,
    /// 帧计数（仅用于节流，不绑定任何组件）
    tick: u64,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CameraView {
    /// 视图创建：给出操作引导（此时尚未打开摄像头）
    async fn on_create(&mut self) {
        debug!("[CameraView] View created");
        self.status_label = "点击「打开摄像头」开始实时预览".to_string();
        self.record_info = if global_api::camera_record_supported() {
            format!("录像输出：{}（点「开始录像」开始，H.264/MP4）", record_path())
        } else {
            "当前平台未编译录像后端（openh264 仅桌面三端），预览与抓帧不受影响".to_string()
        };
    }

    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        debug!("[CameraView] goto_examples_home");
        // 先封盘/释放设备，再去首页——on_leave 也会兜一次，此处提前做是为了让用户
        // 一回首页就能找到刚录好的 MP4
        global_api::camera_close(CAM_ID);
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 「打开摄像头」：发出打开请求并绑定预览曲面
    #[callback]
    async fn open_camera(&mut self) {
        if global_api::camera_is_open(CAM_ID) {
            self.status_label = "摄像头已处于打开状态".to_string();
            return;
        }
        // 0 号设备、期望 1280x720@30fps（后端按该分辨率取可用最高帧率格式）
        if !global_api::camera_open(CAM_ID, 0, 1280, 720, 30) {
            // 只有「请求根本没发出去」才走到这里（无后端 / Web 非安全上下文），后续不会再有回报
            let err = global_api::camera_error(CAM_ID).unwrap_or_else(|| "未知错误".to_string());
            self.status_label = format!("打开摄像头失败：{}", err);
            return;
        }
        // 异步受理：此刻设备多半还在授权/开流中，先把上屏目标登记好，就绪后画面自动上屏
        let bound = global_api::camera_bind_surface(CAM_ID, SURFACE_ID);
        self.status_label = if bound {
            "已请求打开摄像头（首次会弹系统授权），就绪后画面自动上屏".to_string()
        } else {
            "已请求打开摄像头，但未找到预览曲面（无法实时上屏）".to_string()
        };
    }

    /// 「抓取一帧」：只读访问最新帧，汇报尺寸与帧号（不拷贝像素）
    #[callback]
    async fn capture_frame(&mut self) {
        match global_api::camera_read(CAM_ID, |frame| {
            (frame.width, frame.height, frame.rgba.len())
        }) {
            Some((w, h, len)) => {
                let seq = global_api::camera_frame_seq(CAM_ID).unwrap_or(0);
                self.status_label =
                    format!("已抓取最新帧：{}x{}（RGBA {} KB，第 {} 帧）", w, h, len / 1024, seq);
            }
            None => {
                self.status_label = "尚无帧数据：请先打开摄像头".to_string();
            }
        }
    }

    /// 「开始录像」：采集帧在预览降采样之前送编码线程，落盘为 MP4
    #[callback]
    async fn start_record(&mut self) {
        debug!("[CameraView] start_record");
        if !global_api::camera_record_supported() {
            self.record_info = "当前平台未编译录像后端（openh264 仅桌面三端）".to_string();
            return;
        }
        if !global_api::camera_is_open(CAM_ID) {
            self.status_label = "请先打开摄像头再录像".to_string();
            return;
        }
        let path = record_path();
        if global_api::camera_start_record(CAM_ID, &path) {
            self.status_label = format!("开始录像 → {}", path);
            self.record_info = format!("● 录像中 → {}", path);
        } else {
            let err = global_api::camera_record_error(CAM_ID)
                .unwrap_or_else(|| "已在录像，或摄像头尚未就绪".to_string());
            self.status_label = format!("开始录像失败：{}", err);
            self.record_info = format!("开始录像失败：{}", err);
        }
    }

    /// 「停止录像」：摘发送端触发写盘线程封盘；路径立即回填到 `{{record_info}}` 并常驻
    #[callback]
    async fn stop_record(&mut self) {
        debug!("[CameraView] stop_record");
        match global_api::camera_stop_record(CAM_ID) {
            Some(path) => {
                // ⚠ 封盘（写 moov）在写盘线程收尾，这里读到的帧数可能略滞后；
                // 路径本身已是最终目标，先常驻展示，避免「录完路径消失」
                let frames = global_api::camera_recorded_frames(CAM_ID);
                self.record_info = format!("已保存：{}（共 {} 帧）", path, frames);
                self.status_label = format!("录像已保存：{}", path);
            }
            None => {
                let last = global_api::camera_record_path(CAM_ID)
                    .unwrap_or_else(|| record_path());
                self.record_info = format!("当前没有进行中的录像（最近一次保存：{}）", last);
                self.status_label = "当前没有进行中的录像".to_string();
            }
        }
    }

    /// 逐帧轮询录像进度：30fps 太密，节流到约 100ms；
    /// **只在录制中**改写 `record_info`，停止后保留路径不被覆盖
    #[callback]
    async fn on_frame_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.tick % RECORD_EVERY != 0 {
            return;
        }
        if !global_api::camera_is_recording(CAM_ID) {
            return;
        }
        let frames = global_api::camera_recorded_frames(CAM_ID);
        let path = global_api::camera_record_path(CAM_ID).unwrap_or_else(record_path);
        self.record_info = format!("● 录像中 · 已写 {} 帧 → {}", frames, path);
    }

    /// 「关闭摄像头」：通知采集侧退出并立即返回（不 join，不等设备真正释放）
    #[callback]
    async fn close_camera(&mut self) {
        let recording = global_api::camera_is_recording(CAM_ID);
        let r = global_api::camera_close(CAM_ID);
        if r {
            self.status_label = "摄像头已关闭，设备已释放".to_string();
            if recording {
                // close 会顺带封盘：路径照常常驻，提示这段录像已随设备关闭而结束
                let path = global_api::camera_record_path(CAM_ID).unwrap_or_else(record_path);
                self.record_info = format!("录像已随摄像机关闭而结束，已保存：{}", path);
            }
        } else {
            self.status_label = "当前没有打开中的摄像头".to_string();
        }
    }

    /// 视图离开（导航离开本页 / 关闭窗口）：释放摄像头设备，避免采集线程在页面下线后持续占用。
    /// 「返回首页」回调也会走这里兜一次（close 幂等）。
    async fn on_leave(&mut self) {
        debug!("[CameraView] view leaving, release camera");
        global_api::camera_close(CAM_ID);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn camera_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/camera")
            .expect("view 'ac/camera' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "camera empty content");
        // 根为 VLayout（非 Window）：原地导航进入/返回，不新开窗口
        assert!(!global_api::check_ui_is_window_root("ui/ac/camera"));
        // 预览曲面、录像入口与返回首页回调齐备
        assert!(ui.contains("cam_surface"), "missing cam_surface");
        for cb in [
            "open_camera",
            "capture_frame",
            "start_record",
            "stop_record",
            "close_camera",
            "goto_examples_home",
            "on_frame_tick",
        ] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 录像路径常驻栏与进度轮询
        assert!(ui.contains("record_info"), "missing record_info binding");
        assert!(ui.contains("FrameAnimation"), "missing FrameAnimation tick driver");
    }
}
