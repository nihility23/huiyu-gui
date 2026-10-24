//! Android Html 组件后端：JNI 直嵌 `android.webkit.WebView` 叠加层（feature `sys-webview`）。
//!
//! 仅在 feature `sys-webview` 下编译。core 只定义 [`WebviewOps`] 抽象槽，本模块提供 Android 注入体。
//!
//! ## 为什么不用 wry
//!
//! wry 0.57 的 Android 后端要求 Activity 继承 `AppCompatActivity`（生成的 `WryActivity`），
//! 且**一个 Activity 只有一个 WebView 作为内容视图**（Tauri「整 app 即网页」模型）。本框架是
//! NativeActivity + softbuffer 自绘画布 + 多句柄叠加，两者根本冲突，故直接 JNI 操作框架自带的
//! `android.webkit.WebView`：Java 桥 `HuiyuWebview`（壳工程模板固定 FQN）把 WebView 挂到
//! NativeActivity 窗口的 content 父容器上，SurfaceView 挖洞机制保证恒绘制在画布之上——
//! 叠加语义与桌面 wry 子窗口完全一致（恒最上层、按矩形定位、自捕获触摸）。
//!
//! ## 线程模型
//!
//! [`AndroidWebview`]（注入槽实现，被 UI 逻辑线程调用）只把调用打包成 owned [`HtmlCommand`]
//! 经 `event_loop_proxy` 投递回 winit 事件循环线程（`NativeApp::user_event`），与桌面
//! `DesktopWebview` 同款；区别是真实 WebView 句柄**全部存于 Java 侧**（`HuiyuWebview.VIEWS`），
//! Rust 无状态——所有桥方法内部 `runOnUiThread` 投递，天然满足 WebView 的主线程契约
//! （winit 循环跑在 android_native_app_glue 线程，并非 Java UI 线程，直接操作会崩）。
//!
//! 事件回投（@load/@message/@navigate/@titlechange/@evalresult/@historystate）由 Java 桥经
//! [`Java_com_huiyu_gui_example_HuiyuWebview_nEvent`] 进入本模块，从 [`proxy_slot`] 取代理投递
//! `UserEvent::HtmlEvent`，主循环 `user_event` 里走 core `dispatch_html_event` 命中 DSL 回调。
//!
//! key 约定：`"<window_id>|<handle>"`（handle = DSL 组件 id，约定不含 '|'），Java 不解析、
//! 原样回传；回投侧按首个分隔符反解 window_id，省去 Rust 侧维护键表。

use std::sync::{Arc, Mutex, OnceLock};

use huiyu_gui_core::app::app::{Application, HtmlCommand, HtmlEventKind, HtmlEventMsg, UserEvent};
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};
use jni::objects::{JClass, JObject, JValue};
use tracing::warn;
use winit::event_loop::EventLoopProxy;

use crate::android_platform::android_context;

/// Java 桥类全限定名（点分形式，供 `ClassLoader.loadClass` 使用；与 `nEvent` 导出符号
/// `Java_com_huiyu_gui_example_HuiyuWebview_nEvent` 必须保持同一类）。
const BRIDGE_CLASS: &str = "com.huiyu.gui.example.HuiyuWebview";

// Java 桥类 FQN（模板固定字面量，与 `HuiyuActivity` 同款约束，第三方勿改）：
// 决定 `nEvent` 的 JNI 导出符号名，也是 native 线程加载桥类的唯一入口。
// ⚠ 桥方法全部声明在 `HuiyuWebview` 上，**不在 Activity 类上**——故不能像 SAF/权限桥
// 那样复用 `activity_class`（那是 HuiyuActivity 的运行期类，调 upsert 必 NoSuchMethodError，
// 表现为 Html 区域只剩占位底色 = 白屏）；改为经 Activity 的 ClassLoader.loadClass 取桥类
// （native 线程 FindClass 只认 boot classloader 的原因见 android_platform::activity_class）。

/// winit 事件循环代理槽：`install` 存入，供 Java UI 线程的 `nEvent` 回投取用
/// （不借道 `global_api::get_instance()`——那是对 `Application` 的跨线程 `&mut` 解引用，
/// 与主循环对其它字段的并发写构成数据竞争；独立 Mutex 槽与 android_platform 的 pick_slot 同款范式）。
fn proxy_slot() -> &'static Mutex<Option<Arc<EventLoopProxy<UserEvent>>>> {
    static SLOT: OnceLock<Mutex<Option<Arc<EventLoopProxy<UserEvent>>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// 注入 Android 真嵌 WebView 后端（`android_platform::install` 在 proxy 就绪时调用一次）。
pub fn install(proxy: Arc<EventLoopProxy<UserEvent>>) {
    *proxy_slot().lock().expect("android webview proxy slot poisoned") = Some(proxy.clone());
    huiyu_gui_core::platform::set_webview_ops(Arc::new(AndroidWebview { proxy }));
}

/// 注入槽实现：发射后不管地把调用投递回 winit 主循环线程（与桌面 `DesktopWebview` 逐行同构）。
pub struct AndroidWebview {
    proxy: Arc<EventLoopProxy<UserEvent>>,
}

impl AndroidWebview {
    fn send(&self, cmd: HtmlCommand) {
        // 消息泵未就绪的极早期投递失败静默丢弃——随后建树/resize 的 sync 会重新幂等 upsert。
        let _ = self.proxy.send_event(UserEvent::HtmlOp(cmd));
    }
}

impl WebviewOps for AndroidWebview {
    fn upsert(&self, handle: &str, window_id: u64, content: &HtmlContent, x: f32, y: f32, w: f32, h: f32, new_window: &str, hosts: &str) {
        self.send(HtmlCommand::Upsert {
            handle: handle.to_string(),
            window_id,
            content: content.clone(),
            x,
            y,
            w,
            h,
            new_window: new_window.to_string(),
            hosts: hosts.to_string(),
        });
    }

    fn set_bounds(&self, handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32) {
        self.send(HtmlCommand::SetBounds {
            handle: handle.to_string(),
            window_id,
            x,
            y,
            w,
            h,
        });
    }

    fn set_visible(&self, handle: &str, window_id: u64, visible: bool) {
        self.send(HtmlCommand::SetVisible {
            handle: handle.to_string(),
            window_id,
            visible,
        });
    }

    fn evaluate(&self, handle: &str, window_id: u64, js: &str) {
        self.send(HtmlCommand::Evaluate {
            handle: handle.to_string(),
            window_id,
            js: js.to_string(),
        });
    }

    fn evaluate_result(&self, handle: &str, window_id: u64, js: &str) {
        self.send(HtmlCommand::EvaluateResult {
            handle: handle.to_string(),
            window_id,
            js: js.to_string(),
        });
    }

    fn go_back(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::GoBack { handle: handle.to_string(), window_id });
    }

    fn go_forward(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::GoForward { handle: handle.to_string(), window_id });
    }

    fn reload(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::Reload { handle: handle.to_string(), window_id });
    }

    fn query_history(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::QueryHistory { handle: handle.to_string(), window_id });
    }

    fn close(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::Close {
            handle: handle.to_string(),
            window_id,
        });
    }
}

/// 逻辑像素矩形 → 物理像素（按窗口 scale_factor；桌面 webview `to_rect` 同式，尺寸钳 0）。
fn to_px(x: f32, y: f32, w: f32, h: f32, scale: f32) -> (i32, i32, i32, i32) {
    (
        (x * scale).round() as i32,
        (y * scale).round() as i32,
        (w * scale).round().max(0.0) as i32,
        (h * scale).round().max(0.0) as i32,
    )
}

/// 取指定窗口的 scale_factor 快照（winit 线程同步上下文，`blocking_read` 桥接 tokio RwLock、
/// 锁窗口 Mutex 读后立即释放——与桌面 `snapshot_window` 同款；不持窗口锁做 JNI，无锁序风险）。
fn scale_of(app: &Application, window_id: u64) -> Option<f32> {
    let windows = app.windows.blocking_read();
    let win = windows.get(&window_id)?;
    let scale = win.lock().ok()?.winit_window.scale_factor() as f32;
    Some(scale)
}

/// Html 内容地址规整成 WebView 可直接加载的 URL（桌面 `to_wry_url` 的 Android 简化版）：
/// - 已带协议（`scheme://`、`data:`、`about:`、`blob:`）→ 原样；
/// - 以 `/` 开头的绝对磁盘路径 → `file:///` + 逐段百分号编码；
/// - 相对路径：APK 沙箱无 exe 目录上溯语义、无法解析——留警告后原样交 WebView（Android
///   场景应使用完整 URL）；
/// - 其余原样。
fn to_android_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.contains("://")
        || lower.starts_with("data:")
        || lower.starts_with("about:")
        || lower.starts_with("blob:")
    {
        return trimmed.to_string();
    }
    if let Some(rest) = trimmed.strip_prefix('/') {
        let encoded = rest
            .split('/')
            .map(percent_encode_segment)
            .collect::<Vec<_>>()
            .join("/");
        return format!("file:///{encoded}");
    }
    warn!("Html url 非协议开头且非绝对路径，Android 无法解析本地相对文件：{trimmed}");
    trimmed.to_string()
}

/// URL 路径单段百分号编码：保留 RFC3986 unreserved 与 `:`，其余字节转 %XX（桌面同式）。
fn percent_encode_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for b in seg.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// key = `"<window_id>|<handle>"`（Java 桥不解析、原样回传；回投按首个 '|' 反解）。
fn bridge_key(handle: &str, window_id: u64) -> String {
    format!("{window_id}|{handle}")
}

/// 字符串 → Java String 载体（失败得 null，桥侧对 null 参数按 no-op 处理）。
fn jstr<'e>(env: &mut jni::JNIEnv<'e>, s: &str) -> JObject<'e> {
    env.new_string(s)
        .map(|o| o.into())
        .unwrap_or_else(|_| JObject::null())
}

/// 取 Java 桥类 `HuiyuWebview`（**不是** Activity 的运行期类，桥方法不在 Activity 上）。
///
/// 为什么不 `FindClass("com/huiyu/gui/example/HuiyuWebview")`：本函数跑在 winit 事件循环
/// 线程（android_native_app_glue 的 native 线程），`FindClass` 在那里只认 boot classloader，
/// 找不到应用 dex 里的类；且本 .so 由 NativeActivity 直接 dlopen，ART 不会为它记录应用
/// classloader 作兜底。故先取 Activity 所属应用的 ClassLoader 再 `loadClass`（与
/// `android_platform::activity_class` 解决 SAF 桥同因，只是目标是另一个类）。
fn bridge_class<'e>(env: &mut jni::JNIEnv<'e>, activity: &JObject<'_>) -> Option<JClass<'e>> {
    // 一段“取 ClassLoader → loadClass”的直链：任一步失败都得 Option，避免深嵌套。
    let loaded = (|| -> Option<JObject<'e>> {
        let host = env.get_object_class(activity).ok()?;
        let loader = env
            .call_method(&host, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])
            .ok()?
            .l()
            .ok()?;
        if loader.is_null() {
            return None;
        }
        let name = env.new_string(BRIDGE_CLASS).ok()?;
        let cls = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&name)],
            )
            .ok()?
            .l()
            .ok()?;
        if cls.is_null() { None } else { Some(cls) }
    })();
    if let Some(cls) = loaded {
        return Some(JClass::from(cls));
    }
    // 兜底：若调用线程本就由 Java 创建，FindClass 可用。先清掉 loadClass 的挂起异常——
    // 未处理的 Java 异常会让下一次 JNI 入口直接 abort（表现为闪退）。
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
    }
    env.find_class("com/huiyu/gui/example/HuiyuWebview").ok()
}

/// 打开桥调用通道：取 (JNIEnv, Activity, 桥类) 并执行 `f`；上下文缺失/attach 失败仅告警丢弃。
///
/// 闭包第三参是**桥类** `HuiyuWebview` 的 `JClass`（经 ClassLoader 加载），不是 Activity 类，
/// 也不是类名字符串（字符串类名走 `FindClass`，在 native 事件线程只会失败，见 [`bridge_class`]）。
fn with_bridge(
    method: &str,
    f: impl FnOnce(&mut jni::JNIEnv<'_>, &JObject<'static>, &JClass<'_>) -> jni::errors::Result<()>,
) {
    let Some((vm, activity)) = android_context() else {
        warn!("HtmlOp: ndk-context 无 Activity，丢弃 {method}");
        return;
    };
    let Ok(mut env) = vm.attach_current_thread() else {
        warn!("HtmlOp: JNI attach 失败，丢弃 {method}");
        return;
    };
    let Some(class) = bridge_class(&mut env, &activity) else {
        warn!("HtmlOp: 取 HuiyuWebview 桥类失败，丢弃 {method}");
        return;
    };
    if let Err(e) = f(&mut env, &activity, &class) {
        warn!("HtmlOp: 桥调用 {method} 失败：{e}");
    }
    // 清掉挂起异常，避免污染事件线程的后续 JNI（否则下一次 JNI 入口可能直接 abort）
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
    }
}

/// 主循环线程（`NativeApp::user_event`）：据 [`HtmlCommand`] 调 Java 桥（桥内 runOnUiThread 落 UI 线程）。
pub fn apply_html_command(app: &Application, cmd: HtmlCommand) {
    match cmd {
        HtmlCommand::Upsert {
            handle,
            window_id,
            content,
            x,
            y,
            w,
            h,
            new_window,
            hosts,
        } => {
            let Some(scale) = scale_of(app, window_id) else {
                tracing::debug!("HtmlOp::Upsert: window {window_id} 不存在，跳过 handle {handle}");
                return;
            };
            let (px, py, pw, ph) = to_px(x, y, w, h, scale);
            let (is_url, payload) = match &content {
                HtmlContent::Url(u) => (true, to_android_url(u)),
                HtmlContent::Html(s) => (false, s.clone()),
            };
            let key = bridge_key(&handle, window_id);
            with_bridge("upsert", |env, activity, class| {
                let (jk, jc, jn, jh) = (
                    jstr(env, &key),
                    jstr(env, &payload),
                    jstr(env, &new_window),
                    jstr(env, &hosts),
                );
                env.call_static_method(
                    class,
                    "upsert",
                    "(Landroid/app/Activity;Ljava/lang/String;ZLjava/lang/String;IIIILjava/lang/String;Ljava/lang/String;)V",
                    &[
                        JValue::Object(activity),
                        JValue::Object(&jk),
                        JValue::Bool(is_url as u8), // jni 0.21 的 jboolean 就是 u8（0/1）
                        JValue::Object(&jc),
                        JValue::Int(px),
                        JValue::Int(py),
                        JValue::Int(pw),
                        JValue::Int(ph),
                        JValue::Object(&jn),
                        JValue::Object(&jh),
                    ],
                )
                .map(|_| ())
            });
        }
        HtmlCommand::SetBounds { handle, window_id, x, y, w, h } => {
            let Some(scale) = scale_of(app, window_id) else { return };
            let (px, py, pw, ph) = to_px(x, y, w, h, scale);
            let key = bridge_key(&handle, window_id);
            with_bridge("setBounds", |env, activity, class| {
                let jk = jstr(env, &key);
                env.call_static_method(
                    class,
                    "setBounds",
                    "(Landroid/app/Activity;Ljava/lang/String;IIII)V",
                    &[
                        JValue::Object(activity),
                        JValue::Object(&jk),
                        JValue::Int(px),
                        JValue::Int(py),
                        JValue::Int(pw),
                        JValue::Int(ph),
                    ],
                )
                .map(|_| ())
            });
        }
        HtmlCommand::SetVisible { handle, window_id, visible } => {
            let key = bridge_key(&handle, window_id);
            with_bridge("setVisible", |env, activity, class| {
                let jk = jstr(env, &key);
                env.call_static_method(
                    class,
                    "setVisible",
                    "(Landroid/app/Activity;Ljava/lang/String;Z)V",
                    &[JValue::Object(activity), JValue::Object(&jk), JValue::Bool(visible as u8)],
                )
                .map(|_| ())
            });
        }
        HtmlCommand::Evaluate { handle, window_id, js } => {
            eval_impl(bridge_key(&handle, window_id), js, "evaluate");
        }
        HtmlCommand::EvaluateResult { handle, window_id, js } => {
            eval_impl(bridge_key(&handle, window_id), js, "evaluateResult");
        }
        HtmlCommand::Navigate { handle, window_id, url } => {
            let key = bridge_key(&handle, window_id);
            let url = to_android_url(&url);
            with_bridge("navigateTo", |env, activity, class| {
                let (jk, ju) = (jstr(env, &key), jstr(env, &url));
                env.call_static_method(
                    class,
                    "navigateTo",
                    "(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)V",
                    &[JValue::Object(activity), JValue::Object(&jk), JValue::Object(&ju)],
                )
                .map(|_| ())
            });
        }
        HtmlCommand::GoBack { handle, window_id } => key_only("goBack", &handle, window_id),
        HtmlCommand::GoForward { handle, window_id } => key_only("goForward", &handle, window_id),
        HtmlCommand::Reload { handle, window_id } => key_only("reload", &handle, window_id),
        HtmlCommand::QueryHistory { handle, window_id } => key_only("queryHistory", &handle, window_id),
        HtmlCommand::Close { handle, window_id } => key_only("close", &handle, window_id),
    }
}

/// evaluate / evaluateResult 共用（两参 (key, js)，仅 Java 方法名不同）。
fn eval_impl(key: String, js: String, method: &'static str) {
    with_bridge(method, |env, activity, class| {
        let (jk, jj) = (jstr(env, &key), jstr(env, &js));
        env.call_static_method(
            class,
            method,
            "(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(activity), JValue::Object(&jk), JValue::Object(&jj)],
        )
        .map(|_| ())
    });
}

/// 仅 (activity, key) 两参的桥方法（goBack/goForward/reload/queryHistory/close）。
fn key_only(method: &'static str, handle: &str, window_id: u64) {
    let key = bridge_key(handle, window_id);
    with_bridge(method, |env, activity, class| {
        let jk = jstr(env, &key);
        env.call_static_method(
            class,
            method,
            "(Landroid/app/Activity;Ljava/lang/String;)V",
            &[JValue::Object(activity), JValue::Object(&jk)],
        )
        .map(|_| ())
    });
}

/// 窗口关闭清场（`NativeApp::window_event` 的 CloseRequested 调用）：按 key 前缀销毁该窗全部 WebView。
pub fn close_window(window_id: u64) {
    let prefix = format!("{window_id}|");
    with_bridge("closeWindow", |env, activity, class| {
        let jk = jstr(env, &prefix);
        env.call_static_method(
            class,
            "closeWindow",
            "(Landroid/app/Activity;Ljava/lang/String;)V",
            &[JValue::Object(activity), JValue::Object(&jk)],
        )
        .map(|_| ())
    });
}

/// JString（可 null）→ Rust String。
fn java_str(env: &mut jni::JNIEnv<'_>, s: &jni::objects::JString<'_>) -> Option<String> {
    if s.is_null() {
        return None;
    }
    env.get_string(s).ok().map(Into::into)
}

/// Java 桥 `nEvent` 的 JNI 导出（可能在 UI 线程或 WebView JS 线程调用；仅做队列投递，无线程约束）。
///
/// # Safety
/// JNI 约定：由 VM 调用，env/key/kind/payload 为 VM 提供的合法引用。
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_huiyu_gui_example_HuiyuWebview_nEvent(
    mut env: jni::JNIEnv<'_>,
    _class: jni::objects::JClass<'_>,
    key: jni::objects::JString<'_>,
    kind: jni::objects::JString<'_>,
    payload: jni::objects::JString<'_>,
) {
    let Some(k) = java_str(&mut env, &key) else { return };
    let Some(kind_s) = java_str(&mut env, &kind) else { return };
    let payload_s = java_str(&mut env, &payload).unwrap_or_default();
    // key = "<window_id>|<handle>"：按首个分隔符反解（handle 约定不含 '|'）。
    let Some((wid_s, handle)) = k.split_once('|') else {
        warn!("nEvent: key 无分隔符，丢弃：{k}");
        return;
    };
    let Ok(window_id) = wid_s.parse::<u64>() else {
        warn!("nEvent: window_id 解析失败，丢弃：{k}");
        return;
    };
    let kind = match kind_s.as_str() {
        "load" => HtmlEventKind::Load(payload_s),
        "message" => HtmlEventKind::Message(payload_s),
        "navigate" => HtmlEventKind::Navigate(payload_s),
        "titlechange" => HtmlEventKind::TitleChange(payload_s),
        "evalresult" => HtmlEventKind::EvalResult(payload_s),
        "historystate" => HtmlEventKind::HistoryState(payload_s),
        other => {
            warn!("nEvent: 未知事件种类 {other}，丢弃");
            return;
        }
    };
    // FFI 边界（extern "system"）绝不能 panic：锁中毒时丢弃本次回投即可，否则 panic
    // 跨 FFI 展开会 abort 整个进程（表现为闪退）。
    let Some(proxy) = proxy_slot().lock().ok().and_then(|slot| slot.clone()) else {
        return; // 泵未就绪的极早期回投：静默丢弃
    };
    let _ = proxy.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
        window_id,
        handle: handle.to_string(),
        kind,
    }));
}
