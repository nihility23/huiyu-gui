//! 视频组件（纯 Rust，无控制条）
//!
//! 只负责把解码出来的最新一帧画面按 contain 缩放绘制到组件区域，
//! 不绘制任何播放/暂停/进度条等控制 UI。播放控制全部通过
//! [`Widget::set_attr`]（`src`/`play`/`pause`/`stop`/`seek`/`volume`/`loop`）
//! 转发给后端播放引擎 [`VideoEngine`]，进度/结束通过 `@time`/`@ended`
//! 回调（由动画 tick 派发）暴露给 DSL 或 Rust 编排。
//!
//! 支持两种输入：MP4(H.264，含 AAC 音轨，音视频同步) 与裸 H.264 流(固定帧率)。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use std::sync::Arc;

use crate::component::widget::audio_host::AudioPlayer;
#[cfg(not(target_arch = "wasm32"))]
use crate::component::widget::audio_host::AudioHost;
use crate::component::widget::image::ImageFit;
use crate::component::widget::video_player::{VideoCmd, VideoEngine};
use crate::component::widget::widget_trait::Widget;

/// 视频组件
pub struct Video {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 播放引擎（首次加载源时惰性创建）
    engine: Option<VideoEngine>,
    /// 共享音频输出句柄（来自全局音频宿主；无设备时为 None，仅播画面）
    /// 仅在原生引擎路径下读写；Web(wasm) 走原生 `<video>` 叠加，不触碰本字段。
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    player: Option<Arc<AudioPlayer>>,

    /// 叠加层句柄（= .ui 的 id）：仅 Web 端使用，由 create 分支填充，平台侧据此
    /// 幂等地创建/更新/销毁原生 `<video>` 叠加层。桌面/Android 下为空且不被读取。
    pub handle: String,

    /// 源路径
    pub src: Option<String>,
    /// 是否自动播放
    pub autoplay: bool,
    /// 是否循环
    pub loop_play: bool,
    /// 音量 0.0~1.0
    pub volume: f32,
    /// 裸流帧率
    fps: f64,
    /// 适配模式
    pub fit: ImageFit,
    /// 背景色
    pub background_color: Option<ColorStyle>,

    /// 上一次读到的帧序号（用于判定是否需要重绘）
    last_frame_seq: u64,
    /// 上一次是否处于结束态（用于边沿触发 @ended）
    last_ended: bool,
    /// 是否注册了 @time 回调
    pub has_time_cb: bool,
    /// 是否注册了 @ended 回调
    pub has_ended_cb: bool,
}

/// [`Video::tick`] 的返回信息
pub struct VideoTickInfo {
    /// 有新帧需要重绘
    pub frame_changed: bool,
    /// 本 tick 刚从非结束进入结束（边沿）
    pub ended_edge: bool,
    /// 当前播放位置（秒）
    pub position_secs: f64,
}

impl Video {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            engine: None,
            player: None,
            handle: String::new(),
            src: None,
            autoplay: false,
            loop_play: false,
            volume: 1.0,
            fps: 25.0,
            fit: ImageFit::Contain,
            background_color: None,
            last_frame_seq: 0,
            last_ended: false,
            has_time_cb: false,
            has_ended_cb: false,
        }
    }

    /// 确保引擎与音频句柄就绪（音频设备不可用时 player 保持 None，仍可静音播放）
    /// 仅原生目标：wasm 无法 `std::thread::spawn`/`sleep`，引擎创建即 panic，故 Web 不编译本函数。
    #[cfg(not(target_arch = "wasm32"))]
    fn ensure_engine(&mut self) {
        if self.engine.is_none() {
            self.engine = Some(VideoEngine::new());
        }
        if self.player.is_none() {
            self.player = AudioHost::new_player().ok();
        }
    }

    /// 加载源：
    /// - 原生（桌面/Android）：读字节交给内建 [`VideoEngine`] 解码线程；
    /// - Web(wasm32)：**不创建线程引擎**（wasm 无法 spawn/sleep，创建即 panic），
    ///   仅记录 src；真实播放交由浏览器原生 `<video>` 叠加层，在建树/刷新后由
    ///   [`crate::ui::widget_factory::WidgetFactory::sync_video_for_view`] 经
    ///   [`crate::platform::video_upsert`] 惰性创建（此时才知 window_id）。
    fn load_src(&mut self, path: &str) {
        self.src = Some(path.to_string());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bytes = match read_media_bytes(path) {
                Some(b) => b,
                None => {
                    tracing::warn!("Video: 无法读取源文件 '{}'", path);
                    // 仍创建引擎以便 render 显示错误占位
                    self.ensure_engine();
                    return;
                }
            };
            self.ensure_engine();
            let data = Arc::new(bytes);
            if let Some(engine) = &self.engine {
                engine.send(VideoCmd::Load {
                    data,
                    r#loop: self.loop_play,
                    volume: self.volume,
                    auto_play: self.autoplay,
                    fps: self.fps,
                    player: self.player.clone(),
                });
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = path;
        }
    }

    /// 每 tick 由动画驱动调用：读取共享状态，判定重绘与事件。
    pub fn tick(&mut self) -> VideoTickInfo {
        let Some(engine) = &self.engine else {
            return VideoTickInfo { frame_changed: false, ended_edge: false, position_secs: 0.0 };
        };
        let shared = engine.shared();
        let (seq, ended, position) = {
            let s = shared.lock().unwrap();
            (s.frame_seq, s.ended, s.position_secs)
        };
        let frame_changed = seq != self.last_frame_seq;
        self.last_frame_seq = seq;
        let ended_edge = ended && !self.last_ended;
        self.last_ended = ended;
        VideoTickInfo { frame_changed, ended_edge, position_secs: position }
    }

    /// 根据 fit 计算实际绘制矩形
    fn calc_draw_rect(&self, img_w: f32, img_h: f32) -> (f32, f32, f32, f32) {
        match self.fit {
            ImageFit::Fill => (self.x, self.y, self.width, self.height),
            ImageFit::Cover => {
                let scale = (self.width / img_w).max(self.height / img_h);
                let dw = img_w * scale;
                let dh = img_h * scale;
                (self.x + (self.width - dw) / 2.0, self.y + (self.height - dh) / 2.0, dw, dh)
            }
            // 其余（Contain/ScaleDown/FitWidth/FitHeight/None）统一按 contain 处理，
            // 保证画面完整不溢出；视频通常使用 Contain。
            _ => {
                let scale = (self.width / img_w).min(self.height / img_h);
                let dw = img_w * scale;
                let dh = img_h * scale;
                (self.x + (self.width - dw) / 2.0, self.y + (self.height - dh) / 2.0, dw, dh)
            }
        }
    }
}

impl Widget for Video {
    fn render(&self, render: &mut dyn Render) {
        // 背景（视频默认黑底）
        let bg_style = self.background_color.clone().unwrap_or(ColorStyle::Color(Color::rgb(0, 0, 0)));
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));

        let mut status_text: Option<String> = None;
        if let Some(engine) = &self.engine {
            let shared = engine.shared();
            let guard = shared.lock().unwrap();
            if let Some(ref frame) = guard.frame {
                let (dx, dy, dw, dh) =
                    self.calc_draw_rect(frame.width as f32, frame.height as f32);
                // 视频帧由 yuv420_to_rgba 生成，alpha 恒为 255，预乘值与原值完全相同，
                // 故可直接标记为已预乘，让后端跳过每帧对整幅画面（可达数 MB）的
                // RGBA→预乘逐像素转换，降低播放时的渲染开销。
                let img = ImageData::new_premultiplied(
                    Arc::clone(&frame.rgba),
                    frame.width,
                    frame.height,
                    dx,
                    dy,
                    dw,
                    dh,
                );
                render.draw_shape(Shape::Image(img));
            } else if let Some(ref err) = guard.error {
                status_text = Some(err.clone());
            } else if self.src.is_some() {
                status_text = Some("Loading…".to_string());
            }
        } else if self.src.is_some() {
            status_text = Some("Loading…".to_string());
        }

        // 无帧时绘制占位/错误文字
        if let Some(text) = status_text {
            let tx = (self.x + self.width / 2.0 - 30.0) as i32;
            let ty = (self.y + (self.height - 12.0) / 2.0) as i32;
            let shape = Text::new(tx, ty, text)
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let color = if self.src.is_some() {
                Color::rgb(200, 100, 100)
            } else {
                Color::rgb(150, 150, 160)
            };
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(shape, attr)));
        }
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
        match attr_name {
            "width" => {
                if let Ok(w) = value.parse::<f32>() {
                    self.width = w;
                }
            }
            "height" => {
                if let Ok(h) = value.parse::<f32>() {
                    self.height = h;
                }
            }
            "src" => self.load_src(value),
            "autoplay" => self.autoplay = parse_bool(value),
            "loop" => {
                self.loop_play = parse_bool(value);
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::SetLoop(self.loop_play));
                }
            }
            "volume" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.volume = v.clamp(0.0, 1.0);
                    if let Some(e) = &self.engine {
                        e.send(VideoCmd::SetVolume(self.volume));
                    }
                }
            }
            "fps" => {
                if let Ok(f) = value.parse::<f64>() {
                    self.fps = f;
                }
            }
            "play" => {
                if self.engine.is_none() {
                    if let Some(src) = self.src.clone() {
                        self.load_src(&src);
                    }
                }
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::Play);
                }
            }
            "pause" => {
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::Pause);
                }
            }
            "stop" => {
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::Stop);
                }
            }
            "seek" => {
                if let Ok(s) = value.parse::<f64>() {
                    if let Some(e) = &self.engine {
                        e.send(VideoCmd::Seek(s));
                    }
                }
            }
            "background-color" => {
                if let Some(cs) = crate::ui::gradient_util::parse_color_style(value) {
                    self.background_color = Some(cs);
                }
            }
            "fit" => {
                self.fit = match value {
                    "contain" | "Contain" => ImageFit::Contain,
                    "cover" | "Cover" => ImageFit::Cover,
                    "fill" | "Fill" => ImageFit::Fill,
                    _ => ImageFit::Contain,
                };
            }
            _ => {}
        }
    }
}

/// 解析布尔（"true"/"1"/"yes"/空串视为 true）
fn parse_bool(v: &str) -> bool {
    matches!(v.trim().to_lowercase().as_str(), "true" | "1" | "yes" | "on" | "")
}

/// 读取媒体文件字节：依次尝试原路径、可执行文件目录、当前目录。
/// 仅原生目标（Web 走内嵌资源 + 原生 `<video>` 叠加，不经此路径）。
#[cfg(not(target_arch = "wasm32"))]
fn read_media_bytes(path: &str) -> Option<Vec<u8>> {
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
