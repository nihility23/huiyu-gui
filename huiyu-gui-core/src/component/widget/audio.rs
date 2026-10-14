//! 音频组件（纯 Rust，无控制条）
//!
//! 用 rodio(内部 symphonia，纯 Rust) 解码并播放音频文件(mp3/wav/flac/ogg/mp4-aac 等)，
//! 通过全局音频宿主 [`AudioHost`] 申请一个可跨线程的 [`rodio::Player`] 句柄直接控制播放。
//! 组件本身不渲染任何控制 UI（无控制条），播放控制经 [`Widget::set_attr`]
//! （`src`/`play`/`pause`/`stop`/`seek`/`volume`/`loop`）触发，进度/结束经
//! `@time`/`@ended` 回调（由动画 tick 派发）暴露。

use huiyu_gui_graphics::render::Render;
use std::sync::Arc;
use std::time::Duration;

use crate::component::widget::audio_host::{AudioDecoder, AudioHost, AudioPlayer};
use crate::component::widget::widget_trait::Widget;

/// 音频组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Audio {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 播放句柄（来自全局音频宿主）
    #[bind(skip)]
    player: Option<Arc<AudioPlayer>>,
    /// 源路径
    #[bind(skip)]
    src: Option<String>,
    /// 已加载的音频字节（用于播放/循环时重新解码）
    #[bind(skip)]
    data: Option<Arc<Vec<u8>>>,
    /// 总时长（秒，未知为 0）
    #[bind(skip)]
    duration_secs: f64,
    /// 音量 0.0~1.0
    #[bind(skip)]
    volume: f32,
    /// 是否循环
    #[bind("loop")]
    loop_play: bool,
    /// 是否自动播放
    autoplay: bool,
    /// 是否已装载到 player(用于区分首次播放与恢复)
    #[bind(skip)]
    started: bool,
    /// 当前逻辑播放态
    #[bind(skip)]
    playing: bool,
    /// 上一次是否已报告结束（边沿触发 @ended）
    #[bind(skip)]
    last_ended: bool,

    /// 是否注册 @time 回调
    #[bind(skip)]
    pub has_time_cb: bool,
    /// 是否注册 @ended 回调
    #[bind(skip)]
    pub has_ended_cb: bool,
}

/// [`Audio::tick`] 返回信息
pub struct AudioTickInfo {
    /// 刚从非结束进入结束（边沿）
    pub ended_edge: bool,
    /// 当前播放位置（秒）
    pub position_secs: f64,
}

impl Audio {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            player: None,
            src: None,
            data: None,
            duration_secs: 0.0,
            volume: 1.0,
            loop_play: false,
            autoplay: false,
            started: false,
            playing: false,
            last_ended: false,
            has_time_cb: false,
            has_ended_cb: false,
        }
    }

    fn ensure_player(&mut self) {
        if self.player.is_none() {
            self.player = AudioHost::new_player().ok();
        }
    }

    /// 探测音频总时长（不解码全部内容，读取容器/元数据时间信息）
    fn probe_duration(data: &[u8]) -> f64 {
        match AudioDecoder::new(data.to_vec()) {
            Ok(dec) => dec.total_duration_secs().unwrap_or(0.0),
            Err(_) => 0.0,
        }
    }

    /// 把已加载字节重新解码并装载到 player（从头开始，保持暂停态由调用者决定）
    fn reload_into_player(&mut self) -> bool {
        let (Some(player), Some(data)) = (self.player.clone(), self.data.clone()) else {
            return false;
        };
        player.clear();
        match AudioDecoder::new((*data).clone()) {
            Ok(dec) => {
                player.set_volume(self.volume);
                player.append(dec);
                true
            }
            Err(e) => {
                tracing::warn!("Audio: 解码失败: {e}");
                false
            }
        }
    }

    /// 加载源文件
    fn load_src(&mut self, path: &str) {
        self.src = Some(path.to_string());
        let bytes = match read_audio_bytes(path) {
            Some(b) => b,
            None => {
                tracing::warn!("Audio: 无法读取源文件 '{}'", path);
                self.data = None;
                self.duration_secs = 0.0;
                return;
            }
        };
        self.ensure_player();
        self.duration_secs = Self::probe_duration(&bytes);
        self.data = Some(Arc::new(bytes));
        self.started = false;
        self.playing = false;
        self.last_ended = false;
        if self.autoplay {
            self.play();
        }
    }

    /// 从当前进度恢复播放；若尚未装载则从头装载播放。
    pub fn play(&mut self) {
        self.ensure_player();
        if self.data.is_none() {
            return;
        }
        let Some(player) = self.player.clone() else { return };
        if self.started && !player.empty() {
            player.play();
        } else {
            if self.reload_into_player() {
                player.play();
                self.started = true;
            }
        }
        self.playing = true;
        self.last_ended = false;
    }

    pub fn pause(&mut self) {
        if let Some(p) = &self.player {
            p.pause();
        }
        self.playing = false;
    }

    pub fn stop(&mut self) {
        if let Some(p) = &self.player {
            p.clear();
        }
        self.started = false;
        self.playing = false;
        self.last_ended = false;
    }

    fn seek(&mut self, secs: f64) {
        if let Some(p) = &self.player {
            let _ = p.try_seek(Duration::from_secs_f64(secs.max(0.0)));
        }
    }

    /// 每 tick 由动画驱动调用：检测进度与结束边沿，处理循环。
    pub fn tick(&mut self) -> AudioTickInfo {
        if !self.playing {
            return AudioTickInfo { ended_edge: false, position_secs: self.current_pos() };
        }
        let Some(player) = self.player.clone() else {
            return AudioTickInfo { ended_edge: false, position_secs: 0.0 };
        };

        // 音频队列排空即视为播放结束
        let finished = player.empty();
        let pos = player.get_pos().as_secs_f64();
        let reached_end = finished
            || (self.duration_secs > 0.0 && pos >= self.duration_secs - 0.05);

        if reached_end {
            if self.loop_play {
                if self.reload_into_player() {
                    player.play();
                }
                return AudioTickInfo { ended_edge: false, position_secs: 0.0 };
            }
            self.playing = false;
        }

        let ended_edge = reached_end && !self.loop_play && !self.last_ended;
        self.last_ended = reached_end;
        AudioTickInfo { ended_edge, position_secs: if reached_end { self.duration_secs } else { pos } }
    }

    fn current_pos(&self) -> f64 {
        self.player.as_ref().map(|p| p.get_pos().as_secs_f64()).unwrap_or(0.0)
    }
}

impl Widget for Audio {
    fn render(&self, _render: &mut dyn Render) {
        // 无控制条：音频组件不渲染任何内容
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 命令/带副作用的属性需手动处理（不可仅写入字段）
        match attr_name {
            "src" => {
                self.load_src(value);
                return;
            }
            "volume" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.volume = v.clamp(0.0, 1.0);
                    if let Some(p) = &self.player {
                        p.set_volume(self.volume);
                    }
                }
                return;
            }
            "play" => {
                self.play();
                return;
            }
            "pause" => {
                self.pause();
                return;
            }
            "stop" => {
                self.stop();
                return;
            }
            "seek" => {
                if let Ok(s) = value.parse::<f64>() {
                    self.seek(s);
                }
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

/// 读取音频文件字节：原路径 → 可执行文件目录。
fn read_audio_bytes(path: &str) -> Option<Vec<u8>> {
    if let Ok(b) = std::fs::read(path) {
        return Some(b);
    }
    let p = std::path::Path::new(path);
    if !p.is_absolute() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if let Ok(b) = std::fs::read(dir.join(path)) {
                    return Some(b);
                }
            }
        }
    }
    None
}
