//! 视频组件（纯 Rust，无控制条）
//!
//! 只负责把解码出来的最新一帧画面按 contain 缩放绘制到组件区域，
//! 不绘制任何播放/暂停/进度条等控制 UI。播放控制全部通过
//! [`Widget::set_attr`]（`src`/`play`/`pause`/`stop`/`seek`/`volume`/`loop`）
//! 转发给后端播放引擎 [`VideoEngine`]，进度/结束通过 `@time`/`@ended`
//! 回调（由动画 tick 派发）暴露给 DSL 或 Rust 编排。
//!
//! 支持三种输入：MP4(H.264，含 AAC 音轨，音视频同步)、裸 H.264 流(固定帧率)、
//! 以及 Matroska/WebM 容器内的 VP9/MJPEG（纯 Rust `rusty_vp9`/`rusty_jpeg`，默认构建即支持，无音轨）。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use std::sync::{Arc, Mutex};

use crate::app::app::Application;
use crate::component::widget::audio_host::AudioPlayer;
#[cfg(not(target_arch = "wasm32"))]
use crate::component::widget::audio_host::AudioHost;
use crate::component::widget::image::ImageFit;
use crate::component::widget::video_player::{VideoCmd, VideoEngine, VideoShared};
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
    /// 是否请求挂接 GPU 流层（DSL `stream: "true"`，opt-in）。后端不支持时静默回落 CPU。
    pub stream_wanted: bool,
    /// GPU 流层显示矩形是否已按当前几何同步（rect 变化时才更新，避免每拍写后端）。
    stream_rect: (f32, f32, f32, f32),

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

/// [`Video`] 的运行期播放态——供窗口缩放/热重载整树重建前采集、重建后回注。
///
/// 背景：Video 的播放引擎 [`VideoEngine`]、音频句柄 `player`、运行期 `src` 全部**存活于
/// 本 widget 结构体内**。窗口最大化触发 `build_widgets_for_view_sync` 先 `clear()` 再从 DSL
/// 整树重建——新实例的 `engine` 为 `None`、`src` 复位成 DSL 默认值（通常是并不存在的占位路径），
/// 而旧引擎被 `drop` 时其工作线程退出、音频静音，表现为「放大窗口后音视频全无、画面黑屏」。
/// 故须在重建前抓出实际加载源与播放位置/状态，重建后回注（与 `get_all_select_states`/
/// `get_all_scroll_offsets` 等「clear 前抓取、重建后回注」机制同源同法）。
pub struct VideoRuntimeState {
    /// 运行期实际加载的源路径/URL（可能与 DSL 默认 src 不同：如用户选择的本地文件）
    pub src: String,
    /// 抓取瞬间是否处于播放态（回注后据此续播）
    pub playing: bool,
    /// 抓取瞬间的播放位置（秒，回注后据此 seek 续播）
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
            stream_wanted: false,
            stream_rect: (0.0, 0.0, 0.0, 0.0),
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
            // 本地 .flv/.mp4/.webm 等：读字节交给内建 VideoEngine 解码线程。
            // （远程 HLS/M3U8 点播不在框架内建，交由宿主页面/应用侧自行取流。）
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
            // Web：委托浏览器原生 `<video>` 叠加层。`window_id` 平台侧忽略（叠加层按 handle
            // 全局唯一定位），传 0 占位；坐标取组件当前逻辑矩形（与 sync_video_for_view 同源）。
            // upsert 幂等：句柄不存在则取内嵌/动态字节建元素，已存在且 src 未变则仅校正 bounds。
            crate::platform::video_upsert(
                &self.handle,
                0,
                path,
                self.x,
                self.y,
                self.width,
                self.height,
                self.autoplay,
                self.loop_play,
                self.volume,
            );
        }
    }

    /// 每 tick 由动画驱动调用：读取共享状态，判定重绘与事件。
    pub fn tick(&mut self) -> VideoTickInfo {
        let Some(engine) = &self.engine else {
            return VideoTickInfo { frame_changed: false, ended_edge: false, position_secs: 0.0 };
        };
        let shared = engine.shared();

        // A3：GPU 流层挂接 + 矩形同步（UI 线程，幂等）。仅在 DSL 声明 `stream: "true"` 时
        // 尝试，后端不支持 / 名额已满则保持 None、静默回落 CPU 光栅。层 id 用组件 handle
        // （.ui 的 id 或兜底唯一名），与 Surface 的 stream 层共用一个注册表。
        if self.stream_wanted {
            self.ensure_stream_layer(&shared);
        }

        let (seq, ended, position, gpu_painted) = {
            let s = shared.lock().unwrap();
            (s.frame_seq, s.ended, s.position_secs, s.gpu_painted_seq)
        };
        // GPU 直传的帧已进层纹理、并自行唤醒了 render；这里不再标脏（否则每帧多一次
        // 无谓 UI 重绘，抵消流层意义）。ended/@time 回调仍照常派发。
        let frame_changed = seq != self.last_frame_seq && seq > gpu_painted;
        self.last_frame_seq = seq;
        let ended_edge = ended && !self.last_ended;
        self.last_ended = ended;
        VideoTickInfo { frame_changed, ended_edge, position_secs: position }
    }

    /// 幂等挂接 GPU 流层并把句柄注入 `shared.stream_layer`，同时同步显示矩形。
    fn ensure_stream_layer(&mut self, shared: &Arc<Mutex<VideoShared>>) {
        let bound = {
            let s = shared.lock().unwrap();
            (s.stream_layer.is_some(), s.frame.is_some())
        };
        if !bound.0 {
            let Some(hub) = Application::peek_stream_surface() else { return };
            let fit = match self.fit {
                ImageFit::Fill => "fill",
                ImageFit::Cover => "cover",
                _ => "contain",
            };
            let layer = match hub.try_acquire_layer(&self.handle, false) {
                Ok(layer) => layer,
                Err(reason) => {
                    tracing::warn!("Video '{}': GPU 流层挂接失败（{reason}），回落 CPU 绘制", self.handle);
                    return;
                }
            };
            layer.set_fit(fit);
            shared.lock().unwrap().stream_layer = Some(layer);
        }
        // 矩形跟随布局：同值 set_rect 内部比对后 no-op，不会每拍制造提交。
        let rect = (self.x, self.y, self.width, self.height);
        if rect != self.stream_rect {
            if let Some(layer) = shared.lock().unwrap().stream_layer.as_ref() {
                layer.set_rect(rect.0, rect.1, rect.2, rect.3);
            }
            self.stream_rect = rect;
        }
    }

    /// 在整树重建（`clear()` 前）采集当前运行期播放态。未加载任何源时返回 `None`
    /// （无需回注，保留由 DSL 默认 src 接管重建）。
    ///
    /// 原生目标从引擎共享态读出「是否播放中 + 当前位置」；wasm 无引擎（Web 走叠加层同步），
    /// 仅记录 src、视为零位置暂停态（回注时据 src 重建叠加层，不依赖播放态）。
    pub fn capture_runtime_state(&self) -> Option<VideoRuntimeState> {
        let src = self.src.clone()?;
        let (playing, position_secs) = match &self.engine {
            Some(e) => {
                let shared = e.shared();
                let s = shared.lock().unwrap();
                (s.playing && !s.ended, s.position_secs)
            }
            None => (false, 0.0),
        };
        Some(VideoRuntimeState { src, playing, position_secs })
    }

    /// 在整树重建后回注运行期播放态到新实例。
    ///
    /// 新实例的 `src` 已被 DSL 重建设成默认占位值；与抓到的实际源不同则 `load_src` 重载真实源
    /// （复用重建时已创建的引擎工作线程 + 新建音频句柄），再按抓取位置 `seek` 续播、按抓取态
    /// 决定是否 `play`。seek/play 均经命令队列排在 Load 之后，由工作线程顺序处理，无需等待解码就绪。
    pub fn restore_runtime_state(&mut self, st: &VideoRuntimeState) {
        // 与当前 src 不同才加载，避免对 DSL 已加载的同一源重复解封装
        if self.src.as_deref() != Some(st.src.as_str()) {
            self.load_src(&st.src);
        }
        if st.position_secs > 0.0 {
            self.set_attr("seek", &st.position_secs.to_string());
        }
        if st.playing {
            self.set_attr("play", "");
        }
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
            // A3：已挂 GPU 流层时，帧由层纹理在 present 阶段合成，UI 侧跳过画帧，
            // 否则同一帧画两遍（UI 光栅一次 + 流层合成一次）。背景仍由 UI 画。
            let streamed = guard.stream_layer.is_some();
            if streamed {
                // 流层路径下错误态仍需文字提示（层里无内容时 UI 应给出可见反馈）。
                if guard.error.is_some() {
                    status_text = guard.error.clone();
                }
            } else if let Some(ref frame) = guard.frame {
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
                #[cfg(target_arch = "wasm32")]
                crate::platform::video_set_loop(&self.handle, 0, self.loop_play);
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::SetLoop(self.loop_play));
                }
            }
            "volume" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.volume = v.clamp(0.0, 1.0);
                    #[cfg(target_arch = "wasm32")]
                    crate::platform::video_set_volume(&self.handle, 0, self.volume);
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
                #[cfg(target_arch = "wasm32")]
                crate::platform::video_play(&self.handle, 0);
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
                #[cfg(target_arch = "wasm32")]
                crate::platform::video_pause(&self.handle, 0);
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::Pause);
                }
            }
            "stop" => {
                #[cfg(target_arch = "wasm32")]
                crate::platform::video_stop(&self.handle, 0);
                if let Some(e) = &self.engine {
                    e.send(VideoCmd::Stop);
                }
            }
            "seek" => {
                if let Ok(s) = value.parse::<f64>() {
                    #[cfg(target_arch = "wasm32")]
                    crate::platform::video_seek(&self.handle, 0, s);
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
            "stream" => {
                self.stream_wanted = parse_bool(value);
                if !self.stream_wanted {
                    // 运行期关闭：已从共享态摘除句柄，层随弱引用回收；下帧回到 UI 光栅。
                    if let Some(engine) = &self.engine {
                        engine.shared().lock().unwrap().stream_layer = None;
                    }
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// **A3 门禁**：`stream` 属性必须经 `set_attr` 双入口生效（DSL 静态臂与运行期绑定同源）。
    /// 未声明时默认 false（opt-in，避免默认后端每帧尝试挂层的噪声与双份显示风险）。
    #[test]
    fn stream_attr_is_opt_in_and_reversible() {
        let mut v = Video::new(0.0, 0.0, 320.0, 180.0);
        assert!(!v.stream_wanted, "默认不得请求流层（零回归）");
        v.set_attr("stream", "true");
        assert!(v.stream_wanted, "set_attr('stream', true) 必须置位意图");
        v.set_attr("stream", "false");
        assert!(!v.stream_wanted, "set_attr('stream', false) 必须撤销意图");
    }
}
