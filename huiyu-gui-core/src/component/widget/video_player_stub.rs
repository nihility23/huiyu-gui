//! 视频播放引擎的「未启用解码」空实现（未开 `video` feature 时由 `mod.rs` 的
//! `#[path]` 顶替 `video_player.rs`）。
//!
//! 为什么要留同名 API：`Video` 组件（`video.rs`）与它的耦合点是四个类型——
//! [`VideoFrame`] / [`VideoShared`] / [`VideoCmd`] / [`VideoEngine`]，而组件本身要无条件编译
//! （DSL 里照常解析、布局照常参与、`@time`/`@ended` 回调照常注册）。把这些类型做成空壳，
//! 组件与工厂/布局/热重载链路一行都不用改，行为降级为「黑底 + 一行提示文字」：
//! [`VideoEngine::send`] 收到 `Load` 时把 [`VideoShared::error`] 置成说明文案，
//! `Video::render` 的既有分支（有 error 且无帧 → 画红字）自动把它显示出来。
//!
//! 取舍：不建线程、不解封装、不碰 rusty_*——关掉 `video` 的构建里，
//! 视频解码器（rusty_h264 / rusty_vp9 / rusty_jpeg）与三个解封装器根本不进依赖图/编译单元。

use std::sync::{Arc, Mutex};

use huiyu_gui_graphics::render::StreamHandle;

use crate::component::widget::audio_host::AudioPlayer;

/// 供 UI 读取的一帧（空实现下永远为 `None`，保留字段与真实现同形）。
pub struct VideoFrame {
    /// RGBA8888 像素
    pub rgba: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
}

/// 与 UI 线程共享的视频状态（字段与真实现一一对应，`Video::tick` 无需分叉）。
pub struct VideoShared {
    pub frame: Option<VideoFrame>,
    /// 帧序号：每产生一帧自增，UI 侧据此判定是否需要重绘
    pub frame_seq: u64,
    /// 空实现下恒 0：无解码线程、无 GPU 流层（字段与真实现同形，组件代码不分叉）。
    pub gpu_painted_seq: u64,
    /// 空实现下恒 None：wasm/未开 video 时不支持流层。
    pub stream_layer: Option<Arc<dyn StreamHandle>>,
    pub duration_secs: f64,
    pub position_secs: f64,
    pub playing: bool,
    pub ready: bool,
    pub ended: bool,
    pub error: Option<String>,
}

impl VideoShared {
    fn new() -> Self {
        Self {
            frame: None,
            frame_seq: 0,
            gpu_painted_seq: 0,
            stream_layer: None,
            duration_secs: 0.0,
            position_secs: 0.0,
            playing: false,
            ready: false,
            ended: false,
            error: None,
        }
    }
}

/// 未启用解码时统一写入 [`VideoShared::error`] 的文案（渲染层直接显示）。
pub const VIDEO_DISABLED_REASON: &str =
    "视频解码未启用（构建未开 feature `video`）";

/// 发给工作线程的控制命令。变体与真实现一致（`Video::set_attr` 照常下发），
/// 空实现只消化 `Load`/`Stop`，其余命令落在共享态上的可观测效果本来就是「保持不变」。
pub enum VideoCmd {
    Load {
        data: Arc<Vec<u8>>,
        r#loop: bool,
        volume: f32,
        auto_play: bool,
        fps: f64,
        /// 音频输出句柄；空实现不播音频，仅为保持构造处签名一致
        player: Option<Arc<AudioPlayer>>,
    },
    Play,
    Pause,
    Stop,
    Seek(f64),
    SetVolume(f32),
    SetLoop(bool),
}

/// 引擎句柄（空实现：无线程、无通道，只有一个可锁的共享态）。
pub struct VideoEngine {
    shared: Arc<Mutex<VideoShared>>,
}

impl VideoEngine {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Mutex::new(VideoShared::new())),
        }
    }

    pub fn shared(&self) -> Arc<Mutex<VideoShared>> {
        Arc::clone(&self.shared)
    }

    pub fn send(&self, cmd: VideoCmd) {
        match cmd {
            // 加载即定论：没有解码器可等，直接把原因写进 error 让 `Video::render` 显示。
            VideoCmd::Load { .. } => {
                if let Ok(mut s) = self.shared.lock() {
                    s.error = Some(VIDEO_DISABLED_REASON.to_string());
                    s.playing = false;
                    s.ready = false;
                }
            }
            // 停止：复位播放位置（与真实现「Stop 归零」的语义对齐，进度条/回调不受影响）。
            VideoCmd::Stop => {
                if let Ok(mut s) = self.shared.lock() {
                    s.playing = false;
                    s.ended = false;
                    s.position_secs = 0.0;
                }
            }
            // Play/Pause/Seek/SetVolume/SetLoop 无解码器可作用：保持 error 文案不变。
            _ => {}
        }
    }
}

impl Default for VideoEngine {
    fn default() -> Self {
        Self::new()
    }
}
