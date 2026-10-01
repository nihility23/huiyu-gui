//! 全局音频宿主（纯 Rust）
//!
//! rodio 的 `MixerDeviceSink` 内含 `cpal::Stream`，它 **不是 `Send`/`Sync`**，
//! 无法放进要求 `Widget: Send` 的组件里，也不能存进全局静态。
//!
//! 这里用**一条专用的音频宿主线程**独占 `MixerDeviceSink`（进程级单例），
//! 对外只交回可跨线程传递的 `Arc<rodio::Player>`（`Player` 内部全是
//! `Arc`/`Mutex` 包裹的 `Send` 类型，故 `Player: Send + Sync`）。
//!
//! 这样所有 Audio / Video 组件共用同一个默认输出设备，各自持有一个 Player，
//! 互不干扰，也不违反组件的 `Send` 约束。

use std::sync::mpsc;
use std::sync::{Arc, OnceLock};

/// 宿主状态：保存与音频线程通信的请求发送端，或设备打开失败的原因。
struct HostState {
    req_tx: Option<mpsc::Sender<mpsc::Sender<Arc<rodio::Player>>>>,
    error: Option<String>,
}

static HOST: OnceLock<HostState> = OnceLock::new();

impl HostState {
    /// 懒初始化：spawn 音频宿主线程，等待设备打开结果（就绪或失败）。
    fn init() -> HostState {
        let (req_tx, req_rx) = mpsc::channel::<mpsc::Sender<Arc<rodio::Player>>>();
        let (ready_tx, ready_rx) = mpsc::channel::<Option<String>>();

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

                // 为每个请求创建一个新的 Player 并回交。
                for reply in req_rx.iter() {
                    let player = Arc::new(rodio::Player::connect_new(&mixer));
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
    fn new_player(&self) -> Result<Arc<rodio::Player>, String> {
        let tx = self
            .req_tx
            .as_ref()
            .ok_or_else(|| self.error.clone().unwrap_or_else(|| "音频设备不可用".to_string()))?;
        let (reply_tx, reply_rx) = mpsc::channel();
        tx.send(reply_tx).map_err(|_| "音频宿主线程已退出".to_string())?;
        reply_rx.recv().map_err(|_| "音频宿主未响应".to_string())
    }
}

/// 全局音频宿主入口。
pub struct AudioHost;

impl AudioHost {
    /// 获取一个新的可跨线程播放句柄。
    pub fn new_player() -> Result<Arc<rodio::Player>, String> {
        HOST.get_or_init(HostState::init).new_player()
    }
}
