//! 摄像头实时预览示例（Camera + Surface 联动）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/camera`）。
//! 演示**非 DSL 组件** [`Camera`]（core 内静态门面，nokhwa 后端）与 DSL `Surface` 的配合：
//!
//! 1. 「打开摄像头」→ `global_api::camera_open` 启动采集线程（0 号设备，1280x720），
//!    成功后 `camera_bind_surface` 把帧上屏目标绑定到本页 `cam_surface` 曲面；
//! 2. 实时预览无需任何手动重绘：`LoadingTick`（33ms）驱动 `Camera::tick_paint_all`
//!    把「比上次已上屏更新的帧」以 `Shape::Image` 提交到曲面双缓冲并只标脏该曲面，
//!    随后框架自动走**增量重绘**（只重画曲面矩形，不整窗全量重渲，保证连续帧帧率）；
//! 3. 「抓取一帧」→ `camera_read` 只读访问最新帧（尺寸/帧号，避免拷贝像素）；
//! 4. 「关闭摄像头」/「返回首页」→ `camera_close` 停线程并释放设备。
//!
//! 状态文本经 `{{status_label}}` 属性绑定动态更新（回调后框架自动 apply_attr_bindings）。
//! 仅原生桌面平台（Windows/macOS/Linux）支持；其余平台 open 返回 false 并给出错误提示。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 本示例摄像头的逻辑 id（全局注册表键）
const CAM_ID: &str = "demo_cam";

/// 预览曲面的 DSL 字符串 id（与 camera.ui 中 Surface { id: cam_surface } 一致）
const SURFACE_ID: &str = "cam_surface";

/// 临时诊断：GUI 子系统无控制台，写入 target/camera_diag.log
fn diag(msg: &str) {
    use std::io::Write;
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/camera_diag.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let _ = writeln!(f, "{msg}");
    }
}

/// 摄像头预览视图模型
#[view("ac/camera.ui")]
pub struct CameraView {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CameraView {
    /// 视图创建：给出操作引导（此时尚未打开摄像头）
    async fn on_create(&mut self) {
        diag("[DIAG camera] on_create");
        debug!("[CameraView] View created");
        self.status_label = "点击「打开摄像头」开始实时预览".to_string();
    }

    /// 「打开摄像头」：启动采集线程并绑定预览曲面
    #[callback]
    async fn open_camera(&mut self) {
        diag("[DIAG camera] open_camera callback FIRED");
        if global_api::camera_is_open(CAM_ID) {
            self.status_label = "摄像头已处于打开状态".to_string();
            return;
        }
        // 0 号设备、期望 1280x720@30fps（后端按该分辨率取可用最高帧率格式）
        if global_api::camera_open(CAM_ID, 0, 1280, 720, 30) {
            let bound = global_api::camera_bind_surface(CAM_ID, SURFACE_ID);
            self.status_label = if bound {
                "摄像头已打开，帧流已绑定预览曲面（实时上屏中）".to_string()
            } else {
                "摄像头已打开，但未找到预览曲面（无法实时上屏）".to_string()
            };
        } else {
            let err = global_api::camera_error(CAM_ID).unwrap_or_else(|| "未知错误".to_string());
            self.status_label = format!("打开摄像头失败：{}", err);
        }
    }

    /// 「抓取一帧」：只读访问最新帧，汇报尺寸与帧号（不拷贝像素）
    #[callback]
    async fn capture_frame(&mut self) {
        diag("[DIAG camera] capture_frame callback FIRED");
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

    /// 「关闭摄像头」：停止采集线程并释放设备
    #[callback]
    async fn close_camera(&mut self) {
        let before = global_api::camera_is_open(CAM_ID);
        let seq_before = global_api::camera_frame_seq(CAM_ID).unwrap_or(0);
        let r = global_api::camera_close(CAM_ID);
        let after = global_api::camera_is_open(CAM_ID);
        diag(&format!(
            "[DIAG camera] close: is_open_before={before} seq_before={seq_before} close_ret={r} is_open_after={after}"
        ));
        if r {
            self.status_label = "摄像头已关闭，设备已释放".to_string();
        } else {
            self.status_label = "当前没有打开中的摄像头".to_string();
        }
    }

    /// 返回首页：先释放摄像头设备，避免采集线程在离开页面后持续占用
    #[callback]
    async fn back_to_launcher(&mut self) {
        diag("[DIAG camera] back_to_launcher callback FIRED");
        debug!("[CameraView] back to launcher");
        global_api::camera_close(CAM_ID);
        diag("[DIAG camera] back: -> navigate ac/launcher (sent)");
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn camera_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/camera")
            .expect("view 'ac/camera' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "camera empty content");
        // 根为 Window，可经 navigate_to_view_in_place 原地进入
        assert!(global_api::check_ui_is_window_root("ac/camera"));
        // 预览曲面与回调齐备
        assert!(ui.contains("cam_surface"), "missing cam_surface");
        assert!(ui.contains("open_camera"), "missing open_camera callback");
        assert!(ui.contains("capture_frame"), "missing capture_frame callback");
        assert!(ui.contains("close_camera"), "missing close_camera callback");
    }
}
