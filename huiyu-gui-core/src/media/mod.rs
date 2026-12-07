//! 媒体容器解封装器（纯 Rust，只拆容器不解码）
//!
//! 与 `ui` / `event` 平级的独立子系统，收拢视频/音频链路共用的容器解封装代码：
//! - [`mp4_demux`]：MP4(MPEG-4 Part 12) 抽 H.264(AVC) 视频轨 + AAC 音频轨信息；
//! - [`mkv_demux`]：Matroska/WebM EBML 抽取器，取单条视频轨（V_VP9 / V_MJPEG）逐帧块；
//! - [`flv_demux`]：FLV(Flash Video) 抽单条 H.264(AVC) 视频轨 + 一路 AAC 音频轨。
//!
//! 三者被视频引擎（`component::widget::video_player`）与 AAC 音频解码
//! （`component::widget::audio_host`）共用，故 `video` 与 `sys-audio` 任一开启时才编译；
//! 两者皆关时无使用方，连同模块一起摘除。

// 解封装器（纯 Rust，只拆容器不解码）：被视频引擎与 AAC 音频解码共用，
// 故 `video` 与 `sys-audio` 任一开启时才编译；两者皆关时无使用方，连同模块一起摘除。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod mp4_demux;
// 纯 Rust Matroska/WebM EBML 抽取器，取单条视频轨（V_VP9 / V_MJPEG）逐帧块（绕开上游
// oximedia-container 的 map_codec_id 缺映射）。VP9 经 rusty_vp9、MJPEG 经 rusty_jpeg 逐帧解码。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod mkv_demux;
// 纯 Rust FLV(Flash Video) 解封装器：抽单条 H.264(AVC) 视频轨 + 一路 AAC 音频轨，
// 视频 AVCC 载荷/音频 ASC+裸 AU 皆与 MP4 同构，直接复用既有 rusty_h264/rusty_aac 解码链。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod flv_demux;
