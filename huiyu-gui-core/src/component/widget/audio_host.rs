//! 全局音频宿主 + 平台音频后端抽象
//!
//! 桌面（启用 feature `sys-audio`）：rodio 的 `MixerDeviceSink` 内含 `cpal::Stream`，它
//! **不是 `Send`/`Sync`**，无法放进要求 `Widget: Send` 的组件或存进全局静态。这里用**一条
//! 专用的音频宿主线程**独占 `MixerDeviceSink`（进程级单例），对外只交出可跨线程传递的
//! [`AudioPlayer`]（内部全是 `Arc`/`Mutex` 包裹的 `Send` 类型，故 `AudioPlayer: Send + Sync`）。
//! 所有 Audio / Video 组件共用同一个默认输出设备，各持一个 Player，互不干扰。
//!
//! Web/精简构建（未启用 `sys-audio`）：[`AudioPlayer`] / [`AudioDecoder`] 退化为惰性后端——
//! 播放方法皆为空操作、`AudioHost::new_player` 恒返回错误。组件类型与控制流保持不变，仅实际
//! 发声缺失（视频可静音继续播放画面）。如此把 `rodio` 依赖完全隔离在本文件的 `cfg` 块内，
//! 使 `huiyu-gui-core` 在未启用音频的平台（如 wasm32）也能编译。

use std::sync::Arc;
use std::time::Duration;

/// 解码后的音频流（后端中立句柄）。
pub struct AudioDecoder {
    #[cfg(feature = "sys-audio")]
    inner: rodio::Decoder<std::io::Cursor<Vec<u8>>>,
    #[cfg(not(feature = "sys-audio"))]
    #[allow(dead_code)]
    _priv: (),
}

impl AudioDecoder {
    /// 从字节解码一路音频；未启用后端或解码失败均返回 `Err`。
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        #[cfg(feature = "sys-audio")]
        {
            rodio::Decoder::new(std::io::Cursor::new(data))
                .map(|inner| Self { inner })
                .map_err(|e| e.to_string())
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            let _ = data;
            Err("当前构建未启用音频支持（sys-audio）".to_string())
        }
    }

    /// 音频总时长（秒）；未知或未启用后端返回 `None`。
    pub fn total_duration_secs(&self) -> Option<f64> {
        #[cfg(feature = "sys-audio")]
        {
            use rodio::Source as _;
            self.inner.total_duration().map(|d| d.as_secs_f64())
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            None
        }
    }
}

/// 可跨线程共享的播放句柄（后端中立）。
pub struct AudioPlayer {
    #[cfg(feature = "sys-audio")]
    inner: Arc<rodio::Player>,
    #[cfg(not(feature = "sys-audio"))]
    #[allow(dead_code)]
    _priv: (),
}

impl AudioPlayer {
    /// 设置音量（0.0~1.0）。
    pub fn set_volume(&self, v: f32) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.set_volume(v);
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            let _ = v;
        }
    }

    /// 从暂停态恢复播放。
    pub fn play(&self) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.play();
        }
    }

    /// 暂停播放。
    pub fn pause(&self) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.pause();
        }
    }

    /// 清空播放队列。
    pub fn clear(&self) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.clear();
        }
    }

    /// 停止播放并清空队列。
    pub fn stop(&self) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.stop();
        }
    }

    /// 队列是否已排空（未启用后端恒视为已排空，让上层逻辑自然走到结束态）。
    pub fn empty(&self) -> bool {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.empty()
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            true
        }
    }

    /// 当前播放位置。
    pub fn get_pos(&self) -> Duration {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.get_pos()
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            Duration::ZERO
        }
    }

    /// 尝试定位到指定时间；未启用后端返回 `Err`。
    pub fn try_seek(&self, pos: Duration) -> Result<(), String> {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.try_seek(pos).map_err(|e| e.to_string())
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            let _ = pos;
            Err("当前构建未启用音频支持（sys-audio）".to_string())
        }
    }

    /// 追加一路解码后的音频到队列尾部。
    pub fn append(&self, source: AudioDecoder) {
        #[cfg(feature = "sys-audio")]
        {
            self.inner.append(source.inner);
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            let _ = source;
        }
    }
}

/// 宿主状态：保存与音频线程通信的请求发送端，或设备打开失败的原因。
#[cfg(feature = "sys-audio")]
struct HostState {
    req_tx: Option<std::sync::mpsc::Sender<std::sync::mpsc::Sender<Arc<AudioPlayer>>>>,
    error: Option<String>,
}

#[cfg(feature = "sys-audio")]
impl HostState {
    /// 懒初始化：spawn 音频宿主线程，等待设备打开结果（就绪或失败）。
    fn init() -> HostState {
        let (req_tx, req_rx) = std::sync::mpsc::channel::<std::sync::mpsc::Sender<Arc<AudioPlayer>>>();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Option<String>>();

        let spawned = std::thread::Builder::new()
            .name("huiyu-audio-host".to_string())
            .spawn(move || {
                // 打开默认输出设备；失败则回报错误并退出线程。
                let mut handle = match rodio::DeviceSinkBuilder::open_default_sink() {
                    Ok(h) => h,
                    Err(e) => {
                        let _ = ready_tx.send(Some(format!("打开音频设备失败: {e}")));
                        return;
                    }
                };
                handle.log_on_drop(false);
                // 克隆出 Send+Sync 的 Mixer 句柄用于创建 Player；
                // handle(MixerDeviceSink) 本身留在本线程直到进程结束。
                let mixer = handle.mixer().clone();
                let _ = ready_tx.send(None);

                // 为每个请求创建一个新的 Player 并回交（包进中立的 AudioPlayer）。
                for reply in req_rx.iter() {
                    let player = Arc::new(AudioPlayer {
                        inner: Arc::new(rodio::Player::connect_new(&mixer)),
                    });
                    if reply.send(player).is_err() {
                        // 请求方已丢弃，忽略
                    }
                }

                // req_rx 关闭（进程退出）后，drop(handle) 释放设备。
                drop(handle);
            });

        if spawned.is_err() {
            return HostState { req_tx: None, error: Some("无法创建音频宿主线程".to_string()) };
        }

        match ready_rx.recv() {
            Ok(None) => HostState { req_tx: Some(req_tx), error: None },
            Ok(Some(err)) => HostState { req_tx: None, error: Some(err) },
            Err(_) => HostState {
                req_tx: None,
                error: Some("音频宿主线程异常退出".to_string()),
            },
        }
    }

    /// 申请一个新的 Player；设备不可用时返回错误字符串。
    fn new_player(&self) -> Result<Arc<AudioPlayer>, String> {
        let tx = self
            .req_tx
            .as_ref()
            .ok_or_else(|| self.error.clone().unwrap_or_else(|| "音频设备不可用".to_string()))?;
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        tx.send(reply_tx).map_err(|_| "音频宿主线程已退出".to_string())?;
        reply_rx.recv().map_err(|_| "音频宿主未响应".to_string())
    }
}

/// 进程级音频宿主单例（仅启用 sys-audio 时持有状态）。
#[cfg(feature = "sys-audio")]
static HOST: std::sync::OnceLock<HostState> = std::sync::OnceLock::new();

/// 全局音频宿主入口。
pub struct AudioHost;

impl AudioHost {
    /// 获取一个新的可跨线程播放句柄。
    pub fn new_player() -> Result<Arc<AudioPlayer>, String> {
        #[cfg(feature = "sys-audio")]
        {
            HOST.get_or_init(HostState::init).new_player()
        }
        #[cfg(not(feature = "sys-audio"))]
        {
            Err("当前构建未启用音频支持（sys-audio）".to_string())
        }
    }
}
