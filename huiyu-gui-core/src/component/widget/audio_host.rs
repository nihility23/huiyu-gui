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
/// sys-audio 下为**已解码进内存的 PCM 缓冲**（rodio `SamplesBuffer`），可直接 append 进 Player；
/// 未启用后端时为惰性占位。AAC 解码由 rusty_aac 承担（不再借道 symphonia）。
pub struct AudioDecoder {
    #[cfg(feature = "sys-audio")]
    inner: rodio::buffer::SamplesBuffer,
    #[cfg(not(feature = "sys-audio"))]
    #[allow(dead_code)]
    _priv: (),
}

impl AudioDecoder {
    /// 从字节解码一路音频（**仅 AAC**：MP4 容器内的 mp4a 轨，或裸 ADTS `.aac`）；
    /// 未启用后端 / 格式不支持 / 解码失败均返回 `Err`（上层降级为无声画面）。
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        #[cfg(feature = "sys-audio")]
        {
            let (channels, sample_rate, samples) = decode_aac_to_pcm(&data)?;
            let ch = std::num::NonZeroU16::new(channels).ok_or("非法声道数 0")?;
            let sr = std::num::NonZeroU32::new(sample_rate).ok_or("非法采样率 0")?;
            Ok(Self {
                inner: rodio::buffer::SamplesBuffer::new(ch, sr, samples),
            })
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

/// 用 rusty_aac 把 MP4 / FLV / 裸 ADTS 的 AAC 码流解码为交织 f32 PCM（[-1,1]）。
/// 返回 `(声道数, 采样率, 样本)`。MP4/FLV 经自写解封装抽 esds/flv 的 AudioSpecificConfig
/// 逐 AU 解码（二者音频 AU 皆为无 ADTS 的裸 access unit）；裸 ADTS 由 `AacDecoder` 从帧头自学配置后逐帧解。单包失败跳过（解码器仍可继续）。
#[cfg(feature = "sys-audio")]
fn decode_aac_to_pcm(data: &[u8]) -> Result<(u16, u32, Vec<f32>), String> {
    use rusty_aac::AacDecoder;
    let is_flv = data.len() >= 3 && &data[0..3] == b"FLV";
    let is_mp4 = data.len() > 12 && &data[4..8] == b"ftyp";
    let mut pcm: Vec<f32> = Vec::new();
    let mut channels = 0u16;
    let mut sample_rate = 0u32;

    if is_flv {
        // FLV：经 flv_demux 抽 esds 等价的 AudioSpecificConfig + 裸 AAC AU 序列。
        let track = crate::component::widget::flv_demux::demux(data)
            .map_err(|e| format!("FLV 音轨解封装失败: {e}"))?;
        let asc = track.asc.ok_or("FLV 无 AAC 音频配置(ASC)")?;
        let mut dec = AacDecoder::with_config_bytes(&asc)
            .map_err(|e| format!("AudioSpecificConfig 解析失败: {e}"))?;
        for au in &track.audio {
            if let Ok(frame) = dec.decode(&au.data, Some(au.pts)) {
                channels = frame.channels;
                sample_rate = frame.sample_rate;
                pcm.extend_from_slice(&frame.samples);
            }
        }
    } else if is_mp4 {
        let track = crate::component::widget::mp4_demux::demux_audio(data)
            .map_err(|e| format!("MP4 音轨解封装失败: {e}"))?;
        let mut dec = AacDecoder::with_config_bytes(&track.asc)
            .map_err(|e| format!("AudioSpecificConfig 解析失败: {e}"))?;
        for au in &track.samples {
            let start = au.offset as usize;
            let end = start + au.size as usize;
            if end > data.len() {
                continue;
            }
            if let Ok(frame) = dec.decode(&data[start..end], Some(au.pts)) {
                channels = frame.channels;
                sample_rate = frame.sample_rate;
                pcm.extend_from_slice(&frame.samples);
            }
        }
    } else if rusty_aac::is_adts(data) {
        // 裸 ADTS：逐帧按 frameLength（字节3 低2位<<11 | 字节4<<3 | 字节5>>5）切片喂入。
        let mut dec = AacDecoder::new();
        let mut pos = 0usize;
        while pos + 7 <= data.len() && rusty_aac::is_adts(&data[pos..]) {
            let flen = (((data[pos + 3] & 0x03) as usize) << 11)
                | ((data[pos + 4] as usize) << 3)
                | ((data[pos + 5] as usize) >> 5);
            if flen == 0 || pos + flen > data.len() {
                break;
            }
            if let Ok(frame) = dec.decode(&data[pos..pos + flen], None) {
                channels = frame.channels;
                sample_rate = frame.sample_rate;
                pcm.extend_from_slice(&frame.samples);
            }
            pos += flen;
        }
    } else {
        return Err("当前音频解码仅支持 AAC（MP4 内 mp4a 轨、FLV 内 AAC 轨或裸 ADTS .aac）".to_string());
    }

    if pcm.is_empty() || channels == 0 || sample_rate == 0 {
        return Err("未解码出有效音频样本（可能非 AAC 轨或码流损坏）".to_string());
    }
    Ok((channels, sample_rate, pcm))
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

#[cfg(all(test, feature = "sys-audio"))]
mod tests {
    use super::decode_aac_to_pcm;

    /// 端到端验证：huiyu-gui-example/assets/video/oceans.mp4 的 AAC 音轨完整解码为 PCM。
    /// 该流音/视频各约 46.5s；rusty_aac 必须解出全时长（此前 symphonia 会中途提前终止致音频消失）。
    #[test]
    fn decode_oceans_aac_full_length() {
        // 资产位于示例工程（与 video_player.rs 的 ws.join("huiyu-gui-example/...") 同一约定）：
        // CARGO_MANIFEST_DIR = huiyu-gui-core，需上溯一级到仓库根再进 huiyu-gui-example。
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../huiyu-gui-example/assets/video/oceans.mp4");
        let data = std::fs::read(path).expect("读取 oceans.mp4 失败");
        let (ch, rate, samples) = decode_aac_to_pcm(&data).expect("AAC 解码失败");
        let frames = samples.len() / ch as usize;
        let secs = frames as f64 / rate as f64;
        eprintln!("AAC 解码: channels={ch} rate={rate} frames={frames} 时长={secs:.2}s");
        assert!(ch >= 1 && ch <= 8, "声道数异常: {ch}");
        assert!(rate >= 8000 && rate <= 96000, "采样率异常: {rate}");
        // 源音轨 ~46.6s：至少应解出绝大部分（阈值 40s，容错边缘丢帧）
        assert!(secs > 40.0, "解码时长过短({secs:.2}s)，疑似提前终止");
    }
}
