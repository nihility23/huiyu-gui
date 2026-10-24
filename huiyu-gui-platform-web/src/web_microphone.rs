//! Web 麦克风后端（core 的 [`MicrophoneOps`](huiyu_gui_core::platform::MicrophoneOps) 槽实现）
//!
//! 由 `web_platform::install()` 注入。桌面/Android/iOS 不注入（core 内建 cpal 采集线程），
//! 本模块只在 wasm32 目标编译。
//!
//! 采集路线：**`getUserMedia({audio})` 拿 `MediaStream` → `AudioContext` 接
//! `MediaStreamAudioSourceNode` → `ScriptProcessorNode` 音频回调里逐块读单声道 PCM →
//! [`Microphone::publish_pcm`] 交 core 算电平/入库。**
//!
//! 为何用 `ScriptProcessor` 而不是 `AudioWorklet`：后者要求在独立 JS 模块里注册处理器
//! （需另外分发一个 worklet 文件并由宿主页 `addModule`），本框架的 Web 产物是单个 wasm 模块 +
//! 一份 index.html，没有额外的 JS 资产位。`ScriptProcessor` 虽已标注废弃，但四端浏览器仍全部可用，
//! 且回调在音频线程上按固定块大小触发，正好匹配 core 的「一块 PCM 一份电平」模型。
//!
//! ⚠ 三条 Web 世界约束（同 `web_camera.rs`）：
//! 1. **不能阻塞**：`open`/`close` 跑在浏览器主线程，授权是 Promise，故 `open` 只登记任务立即返回；
//! 2. **`!Send` 句柄**：`AudioContext`/`MediaStream` 不能进 `Arc`，运行态放 `thread_local` 表，
//!    `WebMicrophone` 本身是零大小 struct 才能满足 `MicrophoneOps: Send + Sync`；
//! 3. **必须把节点接到 destination**：只连 source→processor 不接输出，多数浏览器不会驱动音频图
//!    （回调永不触发）。故串一个 `gain=0` 的 `GainNode` 到 destination：既不回放也不产生回声。

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use huiyu_gui_core::component::widget::microphone::{
    Microphone, MicrophoneDevice, MicrophoneOptions, PermissionState,
};
use huiyu_gui_core::platform::MicrophoneOps;
use js_sys::{Array, Object, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::JsValue;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AudioContext, AudioProcessingEvent, GainNode, MediaDevices, MediaStream,
    MediaStreamAudioSourceNode, MediaStreamConstraints, MediaStreamTrack, ScriptProcessorNode,
};

/// 音频回调的块大小（采样点）。4096 @48kHz ≈ 85ms 一块：足够低延迟又不至于让回调过于频繁。
const BUFFER_FRAMES: u32 = 4096;

/// 单个麦克风在 JS 侧的运行态（一 id 一份，close 即摘除）。
struct WebMic {
    ctx: AudioContext,
    source: MediaStreamAudioSourceNode,
    processor: ScriptProcessorNode,
    /// 零增益汇点：仅用于把音频图接到 destination（见模块文档第 3 条约束）
    sink: GainNode,
    /// 需要它来 `get_audio_tracks()` 停轨归还设备
    stream: MediaStream,
    /// 回调闭包必须与节点同生命周期持有：被 GC 掉就再也不出 PCM（不报错，只是静默）
    _on_audio: Closure<dyn FnMut(AudioProcessingEvent)>,
}

thread_local! {
    /// 正在采集的实例：id → 运行态。
    static WEBMICS: RefCell<HashMap<String, WebMic>> = RefCell::new(HashMap::new());
    /// 「授权等待期间被 close」的 id 集合：getUserMedia 的 Promise 无法取消，流照样可能到手，
    /// 不记这一笔就会拿到一个没人要的流（麦克风指示灯常亮）。
    static CANCELLED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// `enumerateDevices` 的结果缓存（同步接口只能「返回缓存 + 后台刷新」）。
    static DEVICES: RefCell<Vec<MicrophoneDevice>> = RefCell::new(Vec::new());
    /// 是否已有一次枚举在飞。
    static REFRESHING: Cell<bool> = Cell::new(false);
    /// 最近一次 getUserMedia 反映的授权状态：首次打开前为 Prompt。
    static PERMISSION: Cell<PermissionState> = Cell::new(PermissionState::Prompt);
}

/// 麦克风采集的 Web 后端。零大小：真正的状态都在 [`WEBMICS`]（web-sys 句柄 `!Send`）。
pub struct WebMicrophone;

impl MicrophoneOps for WebMicrophone {
    fn open(
        &self,
        id: &str,
        index: usize,
        _sample_rate: u32,
        options: &MicrophoneOptions,
    ) -> bool {
        if media_devices().is_none() {
            tracing::warn!("[WebMicrophone] navigator.mediaDevices 不可用（需 HTTPS 或 localhost）");
            return false;
        }
        // 同一 id 重开：清掉上一轮可能残留的「已取消」标记
        CANCELLED.with(|s| {
            s.borrow_mut().remove(id);
        });
        let id = id.to_string();
        let options = options.clone();
        // spawn_local 把控制权立刻还给调用方（点击回调所在的浏览器主线程）
        spawn_local(async move { start_capture(id, index, options).await });
        true
    }

    /// 摘节点 → 停轨 → 关 AudioContext。全程不 await，立即返回。
    fn close(&self, id: &str) {
        CANCELLED.with(|s| {
            s.borrow_mut().insert(id.to_string());
        });
        teardown(id);
    }

    /// 枚举设备：立即返回缓存并后台刷新（原因同 `WebCamera::list_devices`）。
    fn list_devices(&self) -> Vec<MicrophoneDevice> {
        refresh_devices();
        DEVICES.with(|d| d.borrow().clone())
    }

    /// 把 WAV 交给浏览器下载（Blob + 隐藏 `<a download>`）。录制结束的点击就是用户手势，
    /// 满足下载的 user-activation 要求。
    fn save_recording(&self, name: &str, bytes: &[u8]) -> bool {
        download_wav(name, bytes)
    }

    /// 最近一次 getUserMedia 的结果（首次打开前 Prompt）。
    fn permission_state(&self) -> PermissionState {
        PERMISSION.with(|p| p.get())
    }
}

/// 授权 + 建音频图 + 接回调的完整异步流程。
async fn start_capture(id: String, index: usize, options: MicrophoneOptions) {
    let Some(md) = media_devices() else {
        fail(&id, "浏览器未提供 mediaDevices 接口（页面需 HTTPS 或 localhost 安全上下文）");
        return;
    };
    let device = device_id_for(index).await;
    let stream = match get_user_audio(&md, device.as_deref(), &options).await {
        Ok(s) => s,
        Err(e) => {
            if error_name(&e).contains("NotAllowed") || error_name(&e) == "SecurityError" {
                PERMISSION.with(|p| p.set(PermissionState::Denied));
            }
            fail(&id, &describe_error(&e));
            return;
        }
    };
    // 授权期间用户已经点了关闭/离开本页：拿到流就得当场归还
    if is_cancelled(&id) {
        stop_tracks(&stream);
        return;
    }
    PERMISSION.with(|p| p.set(PermissionState::Granted));
    let Ok(ctx) = AudioContext::new() else {
        stop_tracks(&stream);
        fail(&id, "浏览器无法创建 AudioContext");
        return;
    };
    let source = match ctx.create_media_stream_source(&stream) {
        Ok(n) => n,
        Err(_) => {
            stop_tracks(&stream);
            fail(&id, "无法把麦克风流接入 AudioContext");
            return;
        }
    };
    let processor = match ctx
        .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
            buffer_frames(options.buffer_frames), 1, 1,
        ) {
        Ok(n) => n,
        Err(_) => {
            stop_tracks(&stream);
            fail(&id, "浏览器不支持 ScriptProcessorNode（无法读取 PCM）");
            return;
        }
    };
    let Ok(sink) = ctx.create_gain() else {
        stop_tracks(&stream);
        fail(&id, "无法创建音频汇点");
        return;
    };
    sink.gain().set_value(0.0); // 静音：只驱动音频图，不产生回放
    if source.connect_with_audio_node(&processor).is_err()
        || processor.connect_with_audio_node(&sink).is_err()
        || sink.connect_with_audio_node(&ctx.destination()).is_err()
    {
        stop_tracks(&stream);
        fail(&id, "连接音频节点失败");
        return;
    }
    let rate = ctx.sample_rate() as u32;
    let cb_id = id.clone();
    let on_audio = Closure::<dyn FnMut(AudioProcessingEvent)>::new(move |ev: AudioProcessingEvent| {
        // input_buffer 与 get_channel_data 都带 [Throws]，故两层 Result 都要接住
        let Ok(buffer) = ev.input_buffer() else { return };
        let Ok(data) = buffer.get_channel_data(0) else { return };
        let samples: Vec<i16> = data
            .iter()
            .map(|v| (v.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
            .collect();
        Microphone::publish_pcm(&cb_id, samples, rate, 1);
    });
    processor.set_onaudioprocess(Some(on_audio.as_ref().unchecked_ref()));
    // 自动播放策略下 ctx 可能处于 suspended：用户手势触发的路径此处 resume 即生效
    let _ = ctx.resume();
    WEBMICS.with(|m| {
        m.borrow_mut().insert(
            id.clone(),
            WebMic {
                ctx,
                source,
                processor,
                sink,
                stream,
                _on_audio: on_audio,
            },
        );
    });
    Microphone::report_opened(&id);
}

/// 摘除实例：断节点、停轨、关上下文。
fn teardown(id: &str) {
    let taken = WEBMICS.with(|c| c.borrow_mut().remove(id));
    if let Some(mic) = taken {
        mic.processor.set_onaudioprocess(None);
        let _ = mic.processor.disconnect();
        let _ = mic.source.disconnect();
        let _ = mic.sink.disconnect();
        stop_tracks(&mic.stream);
        let _ = mic.ctx.close();
    }
}

fn stop_tracks(stream: &MediaStream) {
    let tracks = stream.get_audio_tracks();
    for i in 0..tracks.length() {
        if let Ok(track) = tracks.get(i).dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}

fn media_devices() -> Option<MediaDevices> {
    // `media_devices` 是带 [Throws] 的 getter（非安全上下文直接抛错），故绑定返回 Result
    web_sys::window()?.navigator().media_devices().ok()
}

fn is_cancelled(id: &str) -> bool {
    CANCELLED.with(|s| s.borrow().contains(id))
}

/// 终态失败：回报 core（置 error + 弹通知）并清掉取消标记。
fn fail(id: &str, msg: &str) {
    CANCELLED.with(|s| {
        s.borrow_mut().remove(id);
    });
    Microphone::report_error(id, msg);
}

/// 后台发起一次设备枚举，结果写回 [`DEVICES`]。
fn refresh_devices() {
    if media_devices().is_none() || REFRESHING.with(|r| r.get()) {
        return;
    }
    REFRESHING.with(|r| r.set(true));
    spawn_local(async move {
        let list = enumerate_audio_inputs().await;
        DEVICES.with(|d| *d.borrow_mut() = list);
        REFRESHING.with(|r| r.set(false));
    });
}

async fn enumerate_audio_inputs() -> Vec<MicrophoneDevice> {
    let mut out: Vec<MicrophoneDevice> = Vec::new();
    let Some(md) = media_devices() else { return out };
    let Ok(promise) = md.enumerate_devices() else { return out };
    let Ok(value) = JsFuture::from(promise).await else { return out };
    let Some(arr) = value.dyn_ref::<Array>() else { return out };
    let mut seen = 0usize;
    for i in 0..arr.length() {
        let dev = arr.get(i);
        let kind = Reflect::get(&dev, &"kind".into())
            .ok()
            .and_then(|v| v.as_string());
        if kind.as_deref() != Some("audioinput") {
            continue;
        }
        let label = Reflect::get(&dev, &"label".into())
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        let device_id = Reflect::get(&dev, &"deviceId".into())
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        // 未授权时 label 是空串（规范如此）：补可辨识的占位名，免得被当成枚举失败
        let name = if label.trim().is_empty() {
            format!("麦克风 {seen}（需先允许访问才能看到名称）")
        } else {
            label
        };
        out.push(MicrophoneDevice {
            index: seen,
            name,
            unique_id: device_id,
            is_default: seen == 0,
        });
        seen += 1;
    }
    out
}

/// `index` → `deviceId`。0 号一律用浏览器默认设备（授权前枚举到的 deviceId 可能是临时 id）。
async fn device_id_for(index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }
    let md = media_devices()?;
    let list = JsFuture::from(md.enumerate_devices().ok()?).await.ok()?;
    let arr = list.dyn_ref::<Array>()?;
    let mut seen = 0usize;
    for i in 0..arr.length() {
        let dev = arr.get(i);
        let kind = Reflect::get(&dev, &"kind".into())
            .ok()
            .and_then(|v| v.as_string());
        if kind.as_deref() != Some("audioinput") {
            continue;
        }
        if seen == index {
            return Reflect::get(&dev, &"deviceId".into())
                .ok()
                .and_then(|v| v.as_string());
        }
        seen += 1;
    }
    None // index 越界：交回默认设备
}

/// ScriptProcessor 的块大小：必须是 256 的倍数且在 [256, 16384] 内。
fn buffer_frames(wanted: Option<u32>) -> u32 {
    let frames = wanted.unwrap_or(BUFFER_FRAMES).clamp(256, 16384);
    frames / 256 * 256
}

/// 取麦克风流。语音相关的三个约束默认关（让电平表与 PCM 反映原始输入），
/// 可由 [`MicrophoneOptions`] 逐项开启；声道数默认单声道。
async fn get_user_audio(
    md: &MediaDevices,
    device_id: Option<&str>,
    options: &MicrophoneOptions,
) -> Result<MediaStream, JsValue> {
    let c = MediaStreamConstraints::new();
    let audio = Object::new();
    if let Some(d) = device_id {
        let inner = Object::new();
        let _ = Reflect::set(&inner, &"exact".into(), &JsValue::from_str(d));
        let _ = Reflect::set(&audio, &"deviceId".into(), &inner);
    }
    for (key, value) in [
        ("echoCancellation", options.echo_cancel.unwrap_or(false)),
        ("noiseSuppression", options.noise_suppress.unwrap_or(false)),
        ("autoGainControl", options.auto_gain.unwrap_or(false)),
    ] {
        let _ = Reflect::set(&audio, &JsValue::from_str(key), &JsValue::from_bool(value));
    }
    let channels = options.channels.unwrap_or(1).max(1);
    let _ = Reflect::set(&audio, &"channelCount".into(), &JsValue::from_f64(channels as f64));
    c.set_audio(&audio.into());
    let promise = md.get_user_media_with_constraints(&c)?;
    let value = JsFuture::from(promise).await?;
    value.dyn_into::<MediaStream>()
}

/// DOMException 的 `name` 字段（区分授权拒绝与设备被占）。
fn error_name(err: &JsValue) -> String {
    Reflect::get(err, &"name".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

/// `DOMException` → 用户能看懂的一句话（带处置建议）。
fn describe_error(err: &JsValue) -> String {
    let name = error_name(err);
    let detail = Reflect::get(err, &"message".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let hint = match name.as_str() {
        "NotAllowedError" | "PermissionDeniedError" | "SecurityError" => {
            "麦克风授权被拒绝（请在浏览器地址栏的麦克风权限处允许后重试）"
        }
        "NotFoundError" | "DevicesNotFoundError" => "未检测到麦克风设备",
        "NotReadableError" | "TrackStartError" => "麦克风被其他程序或标签页占用",
        "OverconstrainedError" | "ConstraintNotSatisfiedError" => "请求的音频参数设备不支持",
        "NotSupportedError" => "该浏览器不支持 getUserMedia（需 HTTPS 或 localhost）",
        _ => "浏览器拒绝开启麦克风",
    };
    if detail.is_empty() {
        format!("{hint}（{name}）")
    } else {
        format!("{hint}：{detail}")
    }
}

/// 把 WAV 字节打包成 Blob 并触发浏览器下载。
fn download_wav(name: &str, bytes: &[u8]) -> bool {
    let Some(window) = web_sys::window() else { return false };
    let Some(document) = window.document() else { return false };
    let parts = Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes).buffer());
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("audio/wav");
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag) else {
        return false;
    };
    // objectURL 是静态方法（非 Window 上的属性），用完必须 revoke，否则 Blob 永不释放
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Ok(el) = document.create_element("a") else { return false };
    let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return false;
    };
    a.set_href(&url);
    a.set_download(name);
    a.click();
    // 下载启动后再回收 objectURL（立刻 revoke 会让部分浏览器拿不到数据）
    let cb = Closure::<dyn FnMut()>::new(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref::<js_sys::Function>(),
        10_000,
    );
    cb.forget(); // 让闭包活到定时器触发（一次性泄漏一个闭包，可接受）
    true
}
