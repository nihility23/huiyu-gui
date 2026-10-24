//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/microphone`）。
//! 演示**非 DSL 组件** [`Microphone`]（core 内静态门面，四端各有一套采集后端）：
//!
//! 1. 「刷新设备」→ `microphone_list_devices` 只读枚举（原生由 cpal 当场枚举设备表，
//!    不碰设备也不开流、不会弹授权；Web 受浏览器限制，**首次多半为空**，要等一次授权后
//!    才拿得到真实名称与数量）；
//! 2. 「打开麦克风」→ `microphone_open` 发出打开请求（0 号设备、48kHz）。
//!    ⚠ **本调用是异步受理**：返回 true 只代表「请求已发出」——Web 要走 `getUserMedia`，
//!    Android 要过 `RECORD_AUDIO` 运行期授权，桌面/iOS 要开流，都不会在本次调用内出结果；
//!    终态由 core 弹全局通知播报，本页靠 `on_frame_tick` 轮询 `microphone_is_open` 追踪；
//! 3. 电平表：`FrameAnimation`（30fps）驱动 `on_frame_tick`，节流到约 100ms 读一次
//!    `microphone_level` / `microphone_peak` / `microphone_level_db`，经 `{{}}` 绑定回推
//!    `Progress.value` 与文本（绑定重放对「文本未变」的 Label 不做标脏，故无谓帧不重绘）；
//! 4. 「开始录音」→ `microphone_start_record`：原生端由独立写盘线程边收边落盘（44 字节
//!    RIFF/PCM16 头，停止时回填长度），Web 端在内存累积、停止时打包 Blob 直接下载；
//!    「停止录音」→ `microphone_stop_record` 返回最终路径（Web 为下载文件名）；
//! 5. 设备回收挂生命周期钩子 `on_leave`（导航离开 / 关窗）：关流并结束进行中的录音。
//!
//! 状态文本经 `{{status_label}}` 等属性绑定动态更新（回调后框架自动 apply_attr_bindings）。
//! `open` 返回 `false` 只发生在「本平台发不出请求」时（无后端 / Web 非安全上下文）。
//! 真机侧需事先声明权限：Android `android.permission.RECORD_AUDIO`、
//! iOS `NSMicrophoneUsageDescription`（iOS 壳还需把 AVAudioSession 切到 PlayAndRecord）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 本示例麦克风的逻辑 id（全局注册表键）
const MIC_ID: &str = "demo_mic";

/// 期望采样率（`0` = 系统默认；48kHz 是四端都支持的常见值）
const SAMPLE_RATE: u32 = 48_000;

/// 电平刷新节流：每 3 个 tick（约 100ms）采样一次
const LEVEL_EVERY: u64 = 3;

/// 采集/录音统计刷新节流：约 1 秒一次（tick 数与 [`LEVEL_EVERY`] 必须整除）
const STATS_EVERY: u64 = 30;

/// 录音落盘路径：桌面/移动端写 `target/mic_demo.wav`；Web 端后端只用文件名做下载名。
fn record_path() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        "mic_demo.wav".to_string()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target/mic_demo.wav")
            .to_string_lossy()
            .to_string()
    }
}

/// 保留一位小数（电平百分比：避免 `to_string` 吐出一长串浮点尾数）
fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

/// 麦克风采集视图模型
#[view("ac/microphone.ui")]
pub struct MicrophoneView {
    /// 顶栏：采集后端能力（`{{support_text}}` 绑定）
    pub support_text: String,
    /// 设备清单（`{{devices_text}}` 绑定）
    pub devices_text: String,
    /// 采集状态：采样率 / 声道 / 块序号（`{{capture_text}}` 绑定）
    pub capture_text: String,
    /// 电平文本：RMS / dBFS / 峰值（`{{level_text}}` 绑定）
    pub level_text: String,
    /// RMS 百分比（`Progress.value` 绑定，0~100）
    pub level_percent: f32,
    /// 峰值百分比（`Progress.value` 绑定，0~100）
    pub peak_percent: f32,
    /// 录音状态（`{{record_text}}` 绑定）
    pub record_text: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 帧计数（仅用于节流，不绑定任何组件）
    tick: u64,
    /// 上一轮看到的「是否已打开」，用于只在跃变时刷新统计文本
    was_open: bool,
}

impl MicrophoneView {
    /// 重新枚举设备清单（只读设备表；Web 端首次调用会触发后台刷新，多半返回空表）。
    /// 返回枚举到的设备数（供调用方拼状态文本，避免再枚举一次）。
    fn reload_devices(&mut self) -> usize {
        if !global_api::microphone_supported() {
            self.devices_text = "当前平台没有可用的麦克风采集后端".to_string();
            return 0;
        }
        let devices = global_api::microphone_list_devices();
        let count = devices.len();
        if devices.is_empty() {
            self.devices_text = "未枚举到设备：Web 端需先允许一次麦克风授权才会返回真实名称与数量".to_string();
            return 0;
        }
        let mut out = String::new();
        for d in devices.iter().take(8) {
            let tag = if d.is_default { "（默认）" } else { "" };
            out.push_str(&format!("[{}] {}{}\n", d.index, d.name, tag));
        }
        if devices.len() > 8 {
            out.push_str(&format!("…… 其余 {} 个设备未展开\n", devices.len() - 8));
        }
        self.devices_text = out.trim_end().to_string();
        count
    }

    /// 刷新采集统计与录音进度（两个文本都只在有变化时才会真正重绘）。
    fn reload_capture(&mut self) {
        if !global_api::microphone_is_open(MIC_ID) {
            self.capture_text = "未打开（点「打开麦克风」后此处显示采样率与已收块数）".to_string();
            self.record_text = "未录音".to_string();
            return;
        }
        let rate = global_api::microphone_sample_rate(MIC_ID);
        let channels = global_api::microphone_channels(MIC_ID);
        let seq = global_api::microphone_seq(MIC_ID);
        let samples = global_api::microphone_read_pcm(MIC_ID, |c| c.pcm.len()).unwrap_or(0);
        self.capture_text = format!(
            "采样率 {} Hz · 声道 {} · 已收 {} 块（最近一块 {} 个采样点）",
            rate, channels, seq, samples
        );
        let frames = global_api::microphone_recorded_frames(MIC_ID);
        self.record_text = if global_api::microphone_is_recording(MIC_ID) {
            let secs = if rate > 0 { frames as f64 / rate as f64 } else { 0.0 };
            format!(
                "录音中 · 已录 {} 帧（约 {:.1} 秒）\n目标文件：{}",
                frames,
                secs,
                record_path()
            )
        } else if frames > 0 {
            format!("已停止 · 本次共录 {} 帧", frames)
        } else {
            "未录音".to_string()
        };
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl MicrophoneView {
    /// 视图创建：给出操作引导并做一次设备枚举
    async fn on_create(&mut self) {
        debug!("[MicrophoneView] View created");
        self.support_text = if global_api::microphone_supported() {
            format!("采集后端可用 · 期望 {} Hz", SAMPLE_RATE)
        } else {
            "当前平台无采集后端".to_string()
        };
        self.level_text = "—".to_string();
        self.status_label = "点「打开麦克风」开始采集（首次会弹系统/浏览器授权）".to_string();
        self.reload_devices();
        self.reload_capture();
    }

    /// 「刷新设备」：重新枚举设备清单
    #[callback]
    async fn refresh_devices(&mut self) {
        debug!("[MicrophoneView] refresh_devices");
        let count = self.reload_devices();
        self.status_label = format!(
            "已重新枚举设备：{} 个（Web 端未授权时可能只看到占位名）",
            count
        );
    }

    /// 「打开麦克风」：发出打开请求（异步受理，就绪后电平表自动跳动）
    #[callback]
    async fn open_microphone(&mut self) {
        debug!("[MicrophoneView] open_microphone");
        if global_api::microphone_is_open(MIC_ID) {
            self.status_label = "麦克风已处于打开状态".to_string();
            return;
        }
        // 0 号设备、期望 48kHz（后端按该采样率协商，取不到则回落到设备默认值）
        if !global_api::microphone_open(MIC_ID, 0, SAMPLE_RATE) {
            // 只有「请求根本没发出去」才走到这里，后续不会再有回报
            let err = global_api::microphone_error(MIC_ID).unwrap_or_else(|| "未知错误".to_string());
            self.status_label = format!("打开麦克风失败：{}", err);
            return;
        }
        self.status_label =
            "已请求打开麦克风（异步受理）：首次会弹系统/浏览器授权，就绪后电平表自动开始跳动"
                .to_string();
    }

    /// 「关闭」：通知采集侧退出并立即返回（不 join，不等设备真正释放）
    #[callback]
    async fn close_microphone(&mut self) {
        debug!("[MicrophoneView] close_microphone");
        if global_api::microphone_close(MIC_ID) {
            self.status_label = "麦克风已关闭（进行中的录音同时结束）".to_string();
        } else {
            self.status_label = "当前没有打开中的麦克风".to_string();
        }
        self.was_open = false;
        self.level_percent = 0.0;
        self.peak_percent = 0.0;
        self.level_text = "—".to_string();
        self.reload_capture();
    }

    /// 「开始录音」：把后续音频块同时写入 WAV（原生写盘线程 / Web 内存累积）
    #[callback]
    async fn start_record(&mut self) {
        debug!("[MicrophoneView] start_record");
        if !global_api::microphone_is_open(MIC_ID) {
            self.status_label = "请先打开麦克风再录音".to_string();
            return;
        }
        let path = record_path();
        if global_api::microphone_start_record(MIC_ID, &path) {
            self.status_label = format!("开始录音 → {}", path);
        } else {
            self.status_label = "开始录音失败：麦克风尚未就绪，或已在录音".to_string();
        }
        self.reload_capture();
    }

    /// 「停止录音」：收尾 WAV 头并返回最终路径（Web 端为触发的下载文件名）
    #[callback]
    async fn stop_record(&mut self) {
        debug!("[MicrophoneView] stop_record");
        match global_api::microphone_stop_record(MIC_ID) {
            Some(path) => self.status_label = format!("录音已保存：{}", path),
            None => self.status_label = "当前没有进行中的录音".to_string(),
        }
        self.reload_capture();
    }

    /// 逐帧轮询共享态：30fps 太密，节流到约 100ms 刷新电平、约 1s 刷新统计
    #[callback]
    async fn on_frame_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.tick % LEVEL_EVERY != 0 {
            return;
        }
        let open = global_api::microphone_is_open(MIC_ID);
        if open != self.was_open {
            self.was_open = open;
            self.status_label = if open {
                "麦克风已就绪，电平表随输入实时刷新".to_string()
            } else {
                "麦克风已关闭".to_string()
            };
            // Web 端只有授权成功后才拿得到真实设备名，故跃变时补一次枚举
            self.reload_devices();
            self.reload_capture();
        }
        if !open {
            self.level_percent = 0.0;
            self.peak_percent = 0.0;
            self.level_text = "—".to_string();
            return;
        }
        let level = global_api::microphone_level(MIC_ID).clamp(0.0, 1.0);
        let peak = global_api::microphone_peak(MIC_ID).clamp(0.0, 1.0);
        let db = global_api::microphone_level_db(MIC_ID);
        self.level_percent = round1(level * 100.0);
        self.peak_percent = round1(peak * 100.0);
        self.level_text = format!("RMS {:.3}（{:.1} dBFS） · 峰值 {:.3}", level, db, peak);
        if self.tick % STATS_EVERY == 0 {
            self.reload_capture();
        }
    }

    /// 视图离开（导航离开本页 / 关闭窗口）：关流并结束录音，避免采集线程在页面下线后仍占用设备
    async fn on_leave(&mut self) {
        debug!("[MicrophoneView] view leaving, release microphone");
        global_api::microphone_close(MIC_ID);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn microphone_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/microphone")
            .expect("view 'ac/microphone' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "microphone empty content");
        // 根为 Window，可经 navigate_to_view 新开窗口进入
        assert!(global_api::check_ui_is_window_root("ac/microphone"));
        for cb in [
            "refresh_devices",
            "open_microphone",
            "close_microphone",
            "start_record",
            "stop_record",
            "on_frame_tick",
        ] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 电平表与逐帧驱动齐备
        assert!(ui.contains("Progress"), "missing Progress level meter");
        assert!(ui.contains("FrameAnimation"), "missing FrameAnimation tick driver");
    }
}
