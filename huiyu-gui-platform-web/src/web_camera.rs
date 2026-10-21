//! Web 摄像头后端（core 的 [`CameraOps`](huiyu_gui_core::platform::CameraOps) 槽实现）
//!
//! 由 `web_platform::install()` 注入。桌面平台不注入（core 内建 nokhwa 采集线程），
//! 本模块只在 wasm32 目标编译。
//!
//! 取帧路线：**`getUserMedia` 拿 `MediaStream` → 隐藏 `<video>` 接流 → 离屏 `<canvas>`
//! 每帧 `drawImage` + `getImageData` 读出 RGBA → [`Camera::publish`] 交 core 上屏。**
//! 不用 `MediaStreamTrackProcessor`/`VideoFrame`：那套 API 至今只有 Chromium 完整可用
//! （Safari/Firefox 缺 `VideoFrame::copyTo` 或未实现），而 canvas 取帧在各浏览器一致，
//! 且 `drawImage` 顺带完成缩放（预降采样零额外代码）。代价是一次 CPU 拷贝，预览尺寸下可忽略。
//!
//! ⚠ 三条 Web 世界特有的约束（决定下面的形状，改动前请一并读）：
//! 1. **不能阻塞**：`open`/`close` 跑在浏览器主线程上，授权是 Promise，故 `open` 只登记任务
//!    立即返回，终态稍后经 `report_*` 回报（core 的 `open` 已是异步受理语义）；
//! 2. **`!Send` 句柄**：`MediaStream`/`HtmlVideoElement` 都不能进 `Arc`，运行态放
//!    `thread_local` 表里（与 web_platform.rs 的 `WEBVIEWS`/`VIDEOS` 同款），
//!    `WebCamera` 本身是零大小 struct 才能满足 `CameraOps: Send + Sync`；
//! 3. **必须挂载 video 元素**：游离的 `<video>` 在 Safari 上不启动解码管线（永远取不到帧），
//!    故挂进 DOM 但用屏外定位藏起来；同时 canvas 上下文以 `alpha: false` 创建，使读回的
//!    alpha 恒 255——core 的帧契约与 [`Camera::publish`] 文档都假定非预乘且完全不透明。

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use huiyu_gui_core::component::widget::camera::{Camera, CameraDevice};
use huiyu_gui_core::platform::CameraOps;
use js_sys::{Array, Date, Object, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::JsValue;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    CanvasRenderingContext2d, Event, HtmlCanvasElement, HtmlVideoElement, MediaDevices,
    MediaStream, MediaStreamConstraints, MediaStreamTrack,
};

/// 首帧等待上限：授权已通过却始终没有画面，基本是设备被别的程序/标签页独占（getUserMedia
/// 仍可能成功返回一个起不来的流）。超时后判终态失败，好让用户从 `has_active` 的保活 tick
/// 里解脱出来，而不是举着「打开中」不动。
const FIRST_FRAME_TIMEOUT_MS: f64 = 8000.0;

/// 单个摄像头在 JS 侧的运行态（一 id 一份，close 即摘除）。
struct WebCam {
    /// 隐藏但已挂载的接流元素：帧数据源（`videoWidth/Height` 兼作「是否已出帧」判据）
    video: HtmlVideoElement,
    /// 离屏取帧画布（不进 DOM）
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    /// 需要它来 `getVideoTracks()` 停轨归还设备，以及 `close` 时摘掉 srcObject
    stream: MediaStream,
    /// `setInterval` 句柄，close 时 `clearInterval`
    interval: i32,
    /// 泵帧闭包必须与 interval 同生命周期持有：被 GC 掉回调就哑了（不报错，只是再也不出帧）。
    /// 只持有不读取，故名字带下划线。
    _pump: Closure<dyn FnMut()>,
    /// 轨道 `ended` 回调（设备被拔/系统收回采集权），同样需持有以防提前释放
    _on_ended: Closure<dyn FnMut(Event)>,
    /// 是否已回报过就绪（首个成功帧决定，之后不再重复 report）
    ready: bool,
    /// 受理时刻（[`Date::now`] 毫秒），用于首帧超时判定
    started_at: f64,
}

thread_local! {
    /// 已就绪/正在出帧的采集实例：id → 运行态。泵帧定时器回调按 id 查这张表。
    static WEBCAMS: RefCell<HashMap<String, WebCam>> = RefCell::new(HashMap::new());
    /// 「授权等待期间被 close」的 id 集合。getUserMedia 的 Promise 无法取消，用户点了取消
    /// 按钮后流照样可能到手——不记这一笔就会拿到一个没人要的 MediaStream，摄像头指示灯
    /// 常亮却永不上屏（直到下次同 id 重开被覆盖，泄漏窗口极长）。
    static CANCELLED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// `enumerateDevices` 的结果缓存。浏览器只给 Promise，而 [`CameraOps::list_devices`] 必须
    /// 同步返回（调用点就在一次点击回调里，同步 await 等于冻住浏览器主线程），故只能
    /// 「返回上次缓存 + 后台刷新一次」：首次多半为空是正常的，label 也要授权后才可读。
    static DEVICES: RefCell<Vec<CameraDevice>> = RefCell::new(Vec::new());
    /// 是否已有一次枚举在飞：避免业务侧反复调 list 时堆一串 Promise（结果只会互相覆盖）。
    static REFRESHING: Cell<bool> = Cell::new(false);
}

/// 后台发起一次设备枚举，结果写回 [`DEVICES`]。无 `mediaDevices` 或已有刷新在飞则直接跳过。
fn refresh_devices() {
    if media_devices().is_none() || REFRESHING.with(|r| r.get()) {
        return;
    }
    REFRESHING.with(|r| r.set(true));
    spawn_local(async move {
        let list = enumerate_video_inputs().await;
        DEVICES.with(|d| *d.borrow_mut() = list);
        REFRESHING.with(|r| r.set(false));
    });
}

/// `navigator.mediaDevices.enumerateDevices()` → 视频输入设备表。
///
/// `index` 按 videoinput 在结果里的出现顺序从 0 编号，与 [`device_id_for`] 选设备的口径一致
/// （所以本表第 N 项就是 `camera_open(_, N, ..)` 会去取的那颗）。
async fn enumerate_video_inputs() -> Vec<CameraDevice> {
    let mut out: Vec<CameraDevice> = Vec::new();
    let Some(md) = media_devices() else { return out };
    // `enumerate_devices` 是带 [Throws] 的 getter（非安全上下文直接抛），故返回 Result<Promise>
    let Ok(promise) = md.enumerate_devices() else { return out };
    let Ok(value) = JsFuture::from(promise).await else { return out };
    let Some(arr) = value.dyn_ref::<Array>() else { return out };
    let mut seen = 0usize;
    for i in 0..arr.length() {
        let dev = arr.get(i);
        let kind = Reflect::get(&dev, &"kind".into())
            .ok()
            .and_then(|v| v.as_string());
        if kind.as_deref() != Some("videoinput") {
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
        // 未授权时 label 是空串（规范如此）：直接给空名会让用户看到一排空白条目，
        // 故补上可辨识的占位名并说明「授权后才有真名称」，免得被当成枚举失败。
        let name = if label.trim().is_empty() {
            format!("摄像头 {seen}（需先允许访问才能看到名称）")
        } else {
            label
        };
        out.push(CameraDevice {
            index: seen,
            name,
            unique_id: device_id,
        });
        seen += 1;
    }
    out
}

/// 摄像头采集的 Web 后端。零大小：真正的状态都在 [`WEBCAMS`]（web-sys 句柄 `!Send`）。
pub struct WebCamera;

impl CameraOps for WebCamera {
    fn open(&self, id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
        // 没有 mediaDevices 就等于没有接口：非安全上下文（http:// 且非 localhost）、
        // 老浏览器都会这样。此时返回 false，让 core 立即把实例标记为失败并给出可操作文案。
        if media_devices().is_none() {
            tracing::warn!("[WebCamera] navigator.mediaDevices 不可用（需 HTTPS 或 localhost）");
            return false;
        }
        // 同一 id 重开：清掉上一轮可能残留的「已取消」标记，否则这次授权一到手就被误丢弃
        CANCELLED.with(|s| {
            s.borrow_mut().remove(id);
        });
        let id = id.to_string();
        // spawn_local 把控制权立刻还给调用方（点击回调所在的浏览器主线程）
        spawn_local(async move { start_stream(id, index, width, height, fps).await });
        true
    }

    /// 停表 → 停轨 → 摘 srcObject → 移出 DOM。全程不 await，立即返回。
    fn close(&self, id: &str) {
        // 先记取消：可能正有一次 getUserMedia 在飞（见 [`CANCELLED`]）
        CANCELLED.with(|s| {
            s.borrow_mut().insert(id.to_string());
        });
        teardown(id);
    }

    /// 枚举设备：立即返回缓存并后台发起一次 `enumerateDevices`（原因见 [`DEVICES`]）。
    fn list_devices(&self) -> Vec<CameraDevice> {
        refresh_devices();
        DEVICES.with(|d| d.borrow().clone())
    }
}

/// 授权 + 建元素 + 起泵帧的完整异步流程（跑在 [`spawn_local`] 的局部 future 上）。
async fn start_stream(id: String, index: usize, width: u32, height: u32, fps: u32) {
    let Some(md) = media_devices() else {
        fail(&id, "浏览器未提供 mediaDevices 接口（页面需 HTTPS 或 localhost 安全上下文）");
        return;
    };
    let device = device_id_for(index).await;
    // 先按理想分辨率/帧率（以及 index 指定的设备）请求；被拒再退化为「只要视频」——
    // 大量内置摄像头不支持给定的 frameRate/分辨率组合而抛 OverconstrainedError，
    // 一次约束失败就判死会误伤本来可用的设备。
    let stream = match get_user_media(&md, width, height, fps, device.as_deref()).await {
        Ok(s) => s,
        Err(first) => {
            tracing::debug!("[WebCamera] '{id}' 精确约束取流失败，退化重试: {first:?}");
            match get_user_media(&md, 0, 0, 0, None).await {
                Ok(s) => s,
                Err(e) => {
                    fail(&id, &describe_error(&e));
                    return;
                }
            }
        }
    };
    // 授权期间用户已经点了关闭/离开本页：拿到流就得当场归还，不能再占着设备
    if is_cancelled(&id) {
        stop_tracks(&stream);
        return;
    }
    if let Err(e) = attach_and_pump(&id, stream, width, height, fps) {
        fail(&id, &e);
    }
}

/// 把流接到隐藏 `<video>` 上，建离屏 canvas，起 setInterval 泵。失败返回可读原因。
///
/// `width/height` 只用作 canvas 初值（首帧前 `videoWidth` 还是 0）；真正出帧后每轮
/// 都按 [`Camera::preview_target`] 校正，不依赖这里的值。
fn attach_and_pump(
    id: &str,
    stream: MediaStream,
    width: u32,
    height: u32,
    fps: u32,
) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "无法取到 window（非浏览器环境）".to_string())?;
    let document = window.document().ok_or_else(|| "无法取到 document".to_string())?;
    let body = document.body();

    // —— 接流元素：必须进 DOM（游离 video 在 Safari 不启动解码），但要用屏外定位藏住，
    //    否则它会盖在满屏画布上。muted + autoplay + playsinline 是移动端硬要求。
    let video = document
        .create_element("video")
        .ok()
        .and_then(|el| el.dyn_into::<HtmlVideoElement>().ok())
        .ok_or_else(|| "创建 video 元素失败".to_string())?;
    video.set_muted(true);
    video.set_autoplay(true);
    // playsinline（iOS Safari 不内联就会强制全屏）：web-sys 未给 video 元素绑这个 IDL
    // 属性，只认 attribute 写法。
    let _ = video.set_attribute("playsinline", "");
    let style = video.style();
    let _ = style.set_property("position", "fixed");
    let _ = style.set_property("left", "-10000px");
    let _ = style.set_property("top", "0");
    let _ = style.set_property("width", "1px");
    let _ = style.set_property("height", "1px");
    let _ = style.set_property("opacity", "0");
    let _ = style.set_property("pointer-events", "none");
    video.set_src_object(Some(&stream));
    if let Some(b) = &body {
        let _ = b.append_child(&video);
    }
    // 有声轨才会被自动播放策略拦；纯视频 + muted 属例外，允许直接起播。失败不判死：
    // 帧流已在跑，canvas 取帧不依赖 play() 的 Promise。
    let _ = video.play();

    // —— 取帧画布：`alpha:false` 让读回的像素 alpha 恒 255，正好满足 core 的帧契约
    let canvas = document
        .create_element("canvas")
        .ok()
        .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
        .ok_or_else(|| "创建 canvas 元素失败".to_string())?;
    let vw = video.video_width().max(width);
    let vh = video.video_height().max(height);
    canvas.set_width(vw.max(1));
    canvas.set_height(vh.max(1));
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"alpha".into(), &JsValue::FALSE);
    let ctx = canvas
        .get_context_with_context_options("2d", &opts)
        .ok()
        .flatten()
        .or_else(|| canvas.get_context("2d").ok().flatten())
        .and_then(|o| o.dyn_into::<CanvasRenderingContext2d>().ok())
        .ok_or_else(|| "创建 2D 上下文失败".to_string())?;

    // —— 泵帧定时器：core 的 LoadingTick 只管「把帧刷上屏」，取帧必须由 JS 侧自己驱动
    //    （浏览器不提供 requestAnimationFrame 的 Rust 侧取消句柄语义，setInterval 更直观）
    let started_at = Date::now();
    let pump_id = id.to_string();
    let pump = Closure::wrap(Box::new(move || pump_tick(&pump_id)) as Box<dyn FnMut()>);
    let ms = frame_interval_ms(fps);
    let interval = window
        .set_interval_with_callback_and_timeout_and_arguments_0(
            pump.as_ref().unchecked_ref(),
            ms,
        )
        .map_err(|e| format!("启动取帧定时器失败: {e:?}"))?;

    // 轨道意外结束（拔摄像头、系统收回权限、切到别的 App 独占）→ 给出终态而不是干转到超时
    let ended_id = id.to_string();
    let on_ended = Closure::wrap(Box::new(move |_ev: Event| {
        teardown(&ended_id);
        Camera::report_error(&ended_id, "摄像头画面已中断（设备被拔出或采集权被系统收回）");
    }) as Box<dyn FnMut(Event)>);
    if let Some(track) = first_video_track(&stream) {
        track.set_onended(Some(on_ended.as_ref().unchecked_ref()));
    }

    WEBCAMS.with(|c| {
        c.borrow_mut().insert(
            id.to_string(),
            WebCam {
                video,
                canvas,
                ctx,
                stream,
                interval,
                _pump: pump,
                _on_ended: on_ended,
                ready: false,
                started_at,
            },
        );
    });
    tracing::debug!("[WebCamera] '{id}' 已接流，等待首帧（每 {ms}ms 取一帧）");
    Ok(())
}

/// 每个泵帧周期做一次「画 → 读 → 交帧」，并在首个成功帧上回报就绪。
fn pump_tick(id: &str) {
    enum Tick {
        /// 还没出帧，继续等
        Idle,
        /// 已就绪/已取消，本 id 不再需要泵（表里没有这项了）
        Dead,
        /// 首帧超时
        Timeout,
        /// 取到一帧（`first` 标记首个成功帧，需要先报就绪再投帧）
        Frame { rgba: Vec<u8>, width: u32, height: u32, first: bool },
    }

    // 借用期内只做 JS 调用，出借用后再回调 core——report/publish 会拿 core 的注册表锁，
    // 把 JS 句柄借用夹在里面等于把两个不同世界的锁串成嵌套，将来任何一处回调本模块都会死锁。
    let tick = WEBCAMS.with(|cell| {
        let mut map = cell.borrow_mut();
        let Some(cam) = map.get_mut(id) else { return Tick::Dead };
        let (vw, vh) = (cam.video.video_width(), cam.video.video_height());
        if vw == 0 || vh == 0 {
            // videoWidth 为 0 即「解码管线还没吐出任何一帧」：授权刚过、设备启动中都会这样
            if !cam.ready && Date::now() - cam.started_at > FIRST_FRAME_TIMEOUT_MS {
                return Tick::Timeout;
            }
            return Tick::Idle;
        }
        // 预降采样：core 按绑定曲面的 contain 适配尺寸写入 preview_target，这里直接把它当
        // canvas 尺寸——drawImage 天然缩放，UI 侧随后退化为≈1:1 拷贝（同桌面 worker 策略）。
        let (tw, th) = Camera::preview_target(id);
        let (cw, ch) = fit_size(vw, vh, tw, th);
        if cw == 0 || ch == 0 {
            return Tick::Idle;
        }
        if cam.canvas.width() != cw || cam.canvas.height() != ch {
            cam.canvas.set_width(cw);
            cam.canvas.set_height(ch);
        }
        if cam
            .ctx
            .draw_image_with_html_video_element_and_dw_and_dh(&cam.video, 0.0, 0.0, cw as f64, ch as f64)
            .is_err()
        {
            return Tick::Idle;
        }
        let Ok(image) = cam.ctx.get_image_data(0.0, 0.0, cw as f64, ch as f64) else {
            return Tick::Idle;
        };
        let first = !cam.ready;
        cam.ready = true;
        // `Clamped<Vec<u8>>` 已是拥有物，取 `.0` 直接搬走，不再多拷一份整幅帧
        Tick::Frame { rgba: image.data().0, width: cw, height: ch, first }
    });

    match tick {
        Tick::Frame { rgba, width, height, first } => {
            // 顺序要紧：publish 只在实例已 open 时入库，首帧若先投帧会被丢弃（画面停在黑屏）
            if first {
                tracing::debug!("[WebCamera] '{id}' 首帧 {width}x{height}");
                Camera::report_opened(id);
            }
            Camera::publish(id, rgba, width, height);
        }
        Tick::Timeout => {
            teardown(id);
            Camera::report_error(
                id,
                "未取得摄像头画面（设备可能被其他程序或标签页独占）",
            );
        }
        // Dead：close 已摘除运行态，定时器也已清 —— 正常收尾，无需动作
        Tick::Dead | Tick::Idle => {}
    }
}

// ---------------------------------------------------------------------------
// 资源回收与工具
// ---------------------------------------------------------------------------

/// 摘除一个 id 的全部 JS 侧资源：停表、停轨、断流、离 DOM。可重复调用（no-op 安全）。
fn teardown(id: &str) {
    let taken = WEBCAMS.with(|cell| cell.borrow_mut().remove(id));
    if let Some(cam) = taken {
        if let Some(window) = web_sys::window() {
            window.clear_interval_with_handle(cam.interval);
        }
        stop_tracks(&cam.stream);
        cam.video.set_src_object(None);
        cam.video.remove();
        tracing::debug!("[WebCamera] '{id}' 已释放设备");
    }
}

/// 停掉流里所有视频轨道 —— 这是浏览器真正归还摄像头的动作（仅 remove 元素不够）。
fn stop_tracks(stream: &MediaStream) {
    let tracks = stream.get_video_tracks();
    for i in 0..tracks.length() {
        if let Ok(track) = tracks.get(i).dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}

fn first_video_track(stream: &MediaStream) -> Option<MediaStreamTrack> {
    let tracks = stream.get_video_tracks();
    if tracks.length() == 0 {
        return None;
    }
    tracks.get(0).dyn_into::<MediaStreamTrack>().ok()
}

fn media_devices() -> Option<MediaDevices> {
    // `media_devices` 是带 [Throws] 的 getter（非安全上下文直接抛错），故绑定返回 Result
    web_sys::window()?.navigator().media_devices().ok()
}

fn is_cancelled(id: &str) -> bool {
    CANCELLED.with(|s| s.borrow().contains(id))
}

/// 终态失败：回报 core（置 error + 弹通知）并清掉取消标记，避免残留影响同 id 的下次打开。
fn fail(id: &str, msg: &str) {
    CANCELLED.with(|s| {
        s.borrow_mut().remove(id);
    });
    Camera::report_error(id, msg);
}

/// `index` → `deviceId`。0 号一律返回 `None`（用浏览器默认设备）：授权前枚举到的
/// deviceId 在 Firefox/Safari 上与授权后不一致（临时 id），拿它做 `exact` 反而会失败。
/// 只有明确要第 2 个及以后的摄像头（多摄笔记本、移动设备前后置）才值得按序指定。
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
        if kind.as_deref() != Some("videoinput") {
            continue;
        }
        if seen == index {
            return Reflect::get(&dev, &"deviceId".into())
                .ok()
                .and_then(|v| v.as_string());
        }
        seen += 1;
    }
    // index 越界：交回默认设备，至少给用户一个能动的画面
    None
}

/// 组 `getUserMedia` 的 video 约束。全零且无指定设备时直接给 `true`（最保守、兼容性最好）。
///
/// 用裸 `Object`+`Reflect` 而不是 `web_sys::MediaTrackConstraints`：约束字典是普通 JS 对象，
/// 少开一组 feature 少一份编译面，也顺带避开 `ConstrainU32` 那类联合类型的包装噪声。
fn video_constraints(width: u32, height: u32, fps: u32, device_id: Option<&str>) -> JsValue {
    if width == 0 && height == 0 && fps == 0 && device_id.is_none() {
        return JsValue::from_bool(true);
    }
    let o = Object::new();
    if let Some(d) = device_id {
        let t = Object::new();
        let _ = Reflect::set(&t, &"exact".into(), &JsValue::from_str(d));
        let _ = Reflect::set(&o, &"deviceId".into(), &t);
    }
    set_ideal(&o, "width", width as f64);
    set_ideal(&o, "height", height as f64);
    set_ideal(&o, "frameRate", fps as f64);
    o.into()
}

fn set_ideal(o: &Object, key: &str, value: f64) {
    if value <= 0.0 {
        return;
    }
    let t = Object::new();
    let _ = Reflect::set(&t, &"ideal".into(), &JsValue::from_f64(value));
    let _ = Reflect::set(o, &JsValue::from_str(key), &t);
}

/// 取流（一次 `getUserMedia` 调用）。返回的 Promise 结果即 `MediaStream`。
async fn get_user_media(
    md: &MediaDevices,
    width: u32,
    height: u32,
    fps: u32,
    device_id: Option<&str>,
) -> Result<MediaStream, JsValue> {
    let c = MediaStreamConstraints::new();
    c.set_audio_bool(false);
    c.set_video(&video_constraints(width, height, fps, device_id));
    let promise = md.get_user_media_with_constraints(&c)?;
    let value = JsFuture::from(promise).await?;
    value.dyn_into::<MediaStream>()
}

/// 泵帧间隔（毫秒）。取帧是一次 `getImageData` 的 CPU 拷贝，比设备帧率更密毫无意义，
/// 故下限 16ms（≈60fps 上限）；`fps` 缺省/异常时按 30fps（与 core 预览驱动的 33ms 对齐）。
fn frame_interval_ms(fps: u32) -> i32 {
    if fps == 0 {
        return 33;
    }
    (1000 / fps as i32).clamp(16, 200)
}

/// 出帧尺寸：目标比源小才缩（只缩不放，同桌面 worker 的判据），并保持源宽高比，
/// 免得 `drawImage` 拉变形后 core 再按 contain 摆一次会歪。
fn fit_size(vw: u32, vh: u32, tw: u32, th: u32) -> (u32, u32) {
    if tw < 2 || th < 2 || tw >= vw || th >= vh {
        return (vw, vh);
    }
    let scale = (tw as f64 / vw as f64).min(th as f64 / vh as f64);
    let cw = ((vw as f64) * scale).round().max(1.0) as u32;
    let ch = ((vh as f64) * scale).round().max(1.0) as u32;
    (cw, ch)
}

/// `DOMException`/`Error` → 用户能看懂的一句话（附带该错误码对应的处置建议）。
fn describe_error(err: &JsValue) -> String {
    let name = Reflect::get(err, &"name".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let detail = Reflect::get(err, &"message".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let hint = match name.as_str() {
        "NotAllowedError" | "PermissionDeniedError" | "SecurityError" => {
            "授权被拒绝（请在浏览器地址栏的摄像头权限处允许后重试）"
        }
        "NotFoundError" | "DevicesNotFoundError" => "未检测到摄像头设备",
        "NotReadableError" | "TrackStartError" => "设备被其他程序或标签页占用",
        "OverconstrainedError" | "ConstraintNotSatisfiedError" => "请求的分辨率/帧率设备不支持",
        "NotSupportedError" => "该浏览器不支持 getUserMedia（需 HTTPS 或 localhost）",
        _ => "浏览器拒绝开启摄像头",
    };
    if detail.is_empty() {
        format!("{hint}（{name}）")
    } else {
        format!("{hint}：{detail}")
    }
}
