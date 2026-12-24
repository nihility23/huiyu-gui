//! Android 平台能力实现（core::platform 槽的 JNI 后端）
//!
//! `run()` 启动时注入到 [`huiyu_gui_core::platform`] 能力槽：
//! - [`AndroidClipboard`]：`ClipboardManager`（getSystemService("clipboard")），
//!   读写均为同步 JNI 调用，Android 端无需异步回投；
//! - [`AndroidPicker`]：SAF（打开 `ACTION_OPEN_DOCUMENT` / 目录 `ACTION_OPEN_DOCUMENT_TREE` /
//!   保存 `ACTION_CREATE_DOCUMENT`，支持 MIME 过滤与多选）。winit 独占 ActivityCallbacks，
//!   `on_result` 回调到不了 Rust，故由壳工程自定义 Activity（`HuiyuActivity`）接管：
//!   Rust 经 JNI 调其静态 `openDocument(Activity, mimeCsv, multiple, mode, arg)`（内部 runOnUiThread
//!   发 startActivityForResult），Activity 在 `onActivityResult` 按模式用 ContentResolver
//!   读字节/取 uri 后调 `static native nDeliver` 回投——本模块导出该 JNI 符号，
//!   经全局 oneshot 通道唤醒 await 中的 future；选中的文件字节注册进 common 动态资源表，
//!   返回虚拟路径（`picked://名称`）；保存产出的可写 uri 存本地表，`write_file` 经 `writeDocument` 回写；
//! - `android_camera::AndroidCamera`：NDK Camera2（`ACameraManager` +
//!   `AImageReader`）真采集，在独立采集线程里跑，经 `Camera::publish` 交 core 上屏。
//!
//! ⚠ `nDeliver` 的 JNI 符号名与壳工程包名/类名严格对应：
//! `com.huiyu.gui.example.HuiyuActivity` → `Java_com_huiyu_gui_example_HuiyuActivity_nDeliver`。

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use huiyu_gui_core::platform::{BoxFuture, ClipboardOps, FilePickerOps};
// 以下两项仅 no-op 桩（未开 sys-webview）使用；真嵌路径的导入在 webview.rs 内。
#[cfg(not(feature = "sys-webview"))]
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};
use jni::objects::{JByteArray, JClass, JObject, JObjectArray, JString, JValue};
use jni::JNIEnv;
use tracing::{debug, warn};

/// SAF 面板回投结果（按模式区分负载；与 `nDeliver` 的 kind 一一对应）。
enum PickResult {
    /// 打开模式：(显示名, 字节) 列表（多选时多项；空表视为取消）。
    Files(Vec<(String, Vec<u8>)>),
    /// 目录模式：持久化 tree URI 的字符串标识。
    Directory(String),
    /// 保存模式：可写文档 URI（存 save_uris 表待 write_file 认领）。
    SaveUri(String),
    /// 取消/失败。
    Cancelled,
}

/// 在途文件选择回投通道（同一时刻仅一个 SAF 面板；后发起者覆盖前者认领）。
fn pick_slot() -> &'static Mutex<Option<tokio::sync::oneshot::Sender<PickResult>>> {
    static SLOT: OnceLock<Mutex<Option<tokio::sync::oneshot::Sender<PickResult>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// SAF 回投等待上限（秒）：壳 dex 与 .so 版本不匹配（nDeliver 符号签名漂移）时 Java 侧
/// safeDeliver 会静默吞掉 UnsatisfiedLinkError，本侧 await 永无结果——发起组件（Upload/
/// FileDialog）的 pick_token 将**永久卡在途态**，幂等守卫从此挡住一切再次点击（表现为
/// 「选完图没回显、再点没反应」）。超时按取消收尾：tokio time 特征已由 lib.rs 定时器在用。
const PICK_DELIVER_TIMEOUT_SECS: u64 = 180;

/// 等待 nDeliver 回投并记录收尾原因（诊断日志：真机「再点没反应」时据此分段定位断链位置）。
async fn await_pick(rx: tokio::sync::oneshot::Receiver<PickResult>, kind: &str) -> Option<PickResult> {
    match tokio::time::timeout(
        std::time::Duration::from_secs(PICK_DELIVER_TIMEOUT_SECS),
        rx,
    )
    .await
    {
        Ok(Ok(r)) => Some(r),
        // 发送端被丢弃：仅可能是再次发起选择覆盖了在途认领（正常收尾），不是异常。
        Ok(Err(_)) => {
            debug!("[SAF] {kind} 回投通道被关闭（被后发起的选择覆盖）");
            None
        }
        Err(_) => {
            warn!("[SAF] {kind} 面板结果超 {PICK_DELIVER_TIMEOUT_SECS}s 未回投：壳 dex 与 .so 可能版本不匹配（nDeliver 签名漂移被静默吞掉），按取消收尾以防组件卡在途态");
            None
        }
    }
}

/// `pick_save` 产出的可写文档 URI 表：`save://<token>` → content URI，供 `write_file` 取回。
fn save_uris() -> &'static Mutex<HashMap<String, String>> {
    static MAP: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 把 core 传入的扩展名过滤器压成 SAF 需要的逗号分隔 MIME 串（未知扩展丢弃；全空即不过滤）。
fn exts_to_mime_csv(filters: &[(&str, &[&str])]) -> String {
    let mut mimes: Vec<&str> = Vec::new();
    for (_, exts) in filters {
        for ext in *exts {
            if let Some(m) = ext_to_mime(ext) {
                if !mimes.contains(&m) {
                    mimes.push(m);
                }
            }
        }
    }
    mimes.join(",")
}

/// 常见扩展名 → MIME（SAF `EXTRA_MIME_TYPES` 只认 MIME，不认扩展名）。未命中返回 `None`（=该项不过滤）。
fn ext_to_mime(ext: &str) -> Option<&'static str> {
    let e = ext.to_ascii_lowercase();
    Some(match e.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/vnd.microsoft.icon",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "json" => "application/json",
        "xml" => "text/xml",
        "html" | "htm" => "text/html",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        _ => return None,
    })
}

/// 壳 Activity 的 JNI 全局引用（`NewGlobalRef` 产出的原始 jobject；进程内不释放）。
///
/// 为什么不用 `ndk_context::android_context().context()` 当 Activity：**它不是 Activity**。
/// android-activity 0.6 用 `activity.getApplication()` 的结果初始化 ndk-context（见其
/// `init.rs` 的 `initialize_android_context`），拿到的是 `android.app.Application`。
/// Application 当 `Context` 用没问题（剪贴板 `getSystemService`、`checkSelfPermission`），
/// 但壳桥 `openDocument(Activity, …)` / `requestCameraPermission(Activity, …)` /
/// `writeDocument(Activity, …)` 的形参类型是 **Activity**，传 Application 会被 ART 判为参数
/// 类型不符（`IllegalArgumentException`），面板依旧不弹——这也是「点上传没反应」的第二层原因。
/// Activity 只能从 `AndroidApp::activity_as_ptr()` 另取（启动时见 [`install_activity`]）。
static ACTIVITY: AtomicUsize = AtomicUsize::new(0);

/// 启动时（`android_main` 线程，JNI 已 attach）把 `AndroidApp` 手里的 Activity 复制成
/// **自有**全局引用存入静态槽，供 [`android_context`] 之后从任意 native 线程使用。
///
/// `AndroidApp::activity_as_ptr()` 返回的是「我们不拥有」的全局引用（android-activity 持有，
/// 其文档明确要求不得接管/删除），故必须 `new_global_ref` 另建一份再 `into_raw` 存原始指针。
pub(crate) fn install_activity(app: &winit::platform::android::activity::AndroidApp) {
    let raw = app.activity_as_ptr();
    if raw.is_null() {
        warn!("[android] AndroidApp::activity_as_ptr 为空，SAF/摄像头/WebView 桥将不可用");
        return;
    }
    let ctx = ndk_context::android_context();
    let Ok(vm) = (unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }) else {
        warn!("[android] install_activity: 取 JavaVM 失败");
        return;
    };
    let Ok(env) = vm.attach_current_thread() else {
        warn!("[android] install_activity: JNI attach 失败");
        return;
    };
    let activity = unsafe { JObject::from_raw(raw.cast()) };
    match env.new_global_ref(&activity) {
        Ok(g) => {
            // GlobalRef 没有 into_raw（只在 Drop 里 DeleteGlobalRef）：先取原始指针，再
            // forget 掉壳——全局引用随进程存活，不交还给 Drop 删除。
            let raw = g.as_obj().as_raw() as usize;
            std::mem::forget(g);
            let prev = ACTIVITY.swap(raw, Ordering::SeqCst);
            if prev != 0 {
                // android_main 重入（Activity 销毁重建）：新引用已生效，旧引用随进程存活（可忽略）。
                debug!("[android] install_activity: 替换旧的 Activity 全局引用");
            }
        }
        Err(e) => warn!("[android] install_activity: 创建 Activity 全局引用失败：{e}"),
    }
}

/// 取 (JavaVM, 当前 Activity JObject)。
///
/// Activity 优先取 [`install_activity`] 存入的全局引用（原生线程上有效、且类型真是 Activity）；
/// 未安装时退回 ndk-context 的 Context（实为 Application，仅供剪贴板等 Context 级调用）。
pub(crate) fn android_context() -> Option<(jni::JavaVM, JObject<'static>)> {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let raw = ACTIVITY.load(Ordering::SeqCst);
    if raw == 0 {
        debug!("[android] Activity 全局引用未安装，退回 ndk-context 的 Context（Activity 形参桥调用会失败）");
        let activity = unsafe { JObject::from_raw(ctx.context() as jni::sys::jobject) };
        if activity.is_null() {
            return None;
        }
        return Some((vm, activity));
    }
    // SAFETY: `raw` 是本模块 new_global_ref 产出的全局引用，永不删除；全局引用本身即保证
    // 底层对象不被 GC 回收，故可安全地以 JObject 视图借出（JObject 析构不 DeleteLocalRef）。
    let activity = unsafe { JObject::from_raw(raw as jni::sys::jobject) };
    Some((vm, activity))
}

/// 取 Activity 的**运行时类**引用（`GetObjectClass`）。
///
/// 为什么不用字符串类名调 `call_static_method("com/huiyu/gui/example/HuiyuActivity", …)`：
/// 那条路径内部走 JNI `FindClass`，而 `FindClass` 在**非 Java 创建的 native 线程**
/// （本项目的 `huiyu-ui-loop` 消息循环线程、摄像头采集线程）里只认 **boot classloader**，
/// 找不到应用 dex 里的壳类 → `ClassNotFoundException`，方法根本不执行（SAF 面板不弹）。
/// 且本 .so 由 NativeActivity 直接 `dlopen`（不经 `System.loadLibrary`/`JNI_OnLoad`），
/// ART 不会为它记录应用 classloader 作为兜底，所以字符串类名在这里必然失败。
/// 从 Activity 实例取类则天然是应用类，且与调用线程无关。
pub(crate) fn activity_class<'e>(env: &mut JNIEnv<'e>, activity: &JObject<'_>) -> Option<JClass<'e>> {
    env.get_object_class(activity).ok().filter(|c| !c.is_null())
}

/// 取 ClipboardManager（context.getSystemService("clipboard")）。
fn clipboard_manager<'e>(env: &mut JNIEnv<'e>, activity: &JObject<'_>) -> Option<JObject<'e>> {
    let name = env.new_string("clipboard").ok()?;
    env.call_method(
        activity,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&name).into()],
    )
    .ok()?
    .l()
    .ok()
    .filter(|o| !o.is_null())
}

/// Android 剪贴板（文本通道，同步可用）。
pub struct AndroidClipboard;

impl ClipboardOps for AndroidClipboard {
    fn get_text(&self) -> Option<String> {
        let (vm, activity) = android_context()?;
        let mut env = vm.attach_current_thread().ok()?;
        let cm = clipboard_manager(&mut env, &activity)?;
        let clip = env
            .call_method(&cm, "getPrimaryClip", "()Landroid/content/ClipData;", &[])
            .ok()?
            .l()
            .ok()?;
        if clip.is_null() {
            return None;
        }
        let item = env
            .call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(0).into()])
            .ok()?
            .l()
            .ok()?;
        if item.is_null() {
            return None;
        }
        // item.coerceToText(context) → CharSequence → String
        let cs = env
            .call_method(
                &item,
                "coerceToText",
                "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                &[JValue::Object(&activity).into()],
            )
            .ok()?
            .l()
            .ok()?;
        let s = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
        let jstr: JString = s.into();
        Some(env.get_string(&jstr).ok()?.into())
    }

    fn put_text(&self, text: &str) {
        let Some((vm, activity)) = android_context() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let Some(cm) = clipboard_manager(&mut env, &activity) else { return };
        let Ok(jtxt) = env.new_string(text) else { return };
        // ClipData.newText(CharSequence) → cm.setPrimaryClip(data)
        let data = match env.call_static_method(
            "android/content/ClipData",
            "newText",
            "(Ljava/lang/CharSequence;)Landroid/content/ClipData;",
            &[JValue::Object(&jtxt).into()],
        ) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => return,
        };
        let _ = env.call_method(
            &cm,
            "setPrimaryClip",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&data).into()],
        );
    }
}

/// 拉起 SAF 选择面板（同步 JNI，不返回非 Send 对象；失败以 Err 表达）。
///
/// `mode` 0=打开/1=目录/2=保存；`mime_csv` 逗号分隔 MIME（可空）；`multiple` 打开多选；
/// `arg` 保存建议文件名。先挂好回投 sender 再调用；面板结果（含取消）经壳 Activity 的 `nDeliver` 回投。
fn launch_saf_panel(mode: i32, mime_csv: &str, multiple: bool, arg: &str) -> Result<(), String> {
    let (vm, activity) = android_context().ok_or_else(|| "ndk-context 无 Activity".to_string())?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("JNI attach 失败：{e}"))?;
    let class = activity_class(&mut env, &activity).ok_or_else(|| "取 Activity 运行时类失败".to_string())?;
    let mime_j = env.new_string(mime_csv).map_err(|e| e.to_string())?;
    let arg_j = env.new_string(arg).map_err(|e| e.to_string())?;
    // 壳 Activity 的静态桥方法：内部 runOnUiThread + startActivityForResult
    let r = env.call_static_method(
        class,
        "openDocument",
        "(Landroid/app/Activity;Ljava/lang/String;ZILjava/lang/String;)V",
        &[
            JValue::Object(&activity).into(),
            JValue::Object(&mime_j).into(),
            JValue::Bool(multiple as u8).into(),
            JValue::Int(mode).into(),
            JValue::Object(&arg_j).into(),
        ],
    );
    // 无论成败都要清掉挂起异常：本线程（UI 消息循环）之后还要继续跑 JNI，
    // 挂着的 ClassNotFoundException/NoSuchMethodError 会让下一次 JNI 入口直接
    // 触发 ART abort（native 异常未被检查），表现就是整个进程闪退。
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
        return Err("Java 侧抛出异常（见 logcat 的 HuiyuActivity 相关堆栈）".to_string());
    }
    r.map(|_| ()).map_err(|e| format!("调用 openDocument 失败：{e}"))
}

/// Android 文件选择（SAF，打开/目录/保存三模式）。
pub struct AndroidPicker;

impl FilePickerOps for AndroidPicker {
    fn pick_open(&self, _title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>> {
        let mime_csv = exts_to_mime_csv(filters);
        // 先挂回投通道再拉起面板（onResult 可能在 await 恢复前到达）
        let (tx, rx) = tokio::sync::oneshot::channel::<PickResult>();
        if let Ok(mut slot) = pick_slot().lock() {
            *slot = Some(tx);
        }
        if let Err(e) = launch_saf_panel(0, &mime_csv, multiple, "") {
            // 拉起失败：无人回投，取回 sender 并以取消结束（清掉槽位，免得后续点击被幂等守卫挡住）
            warn!("[AndroidPicker] 拉起打开面板失败：{e}");
            if let Ok(mut slot) = pick_slot().lock() {
                let _ = slot.take();
            }
            return Box::pin(async move { Vec::new() });
        }
        // future 体内不再持有 JNIEnv/JObject（原生 BoxFuture 需 Send）
        Box::pin(async move {
            let files = match await_pick(rx, "打开").await {
                Some(PickResult::Files(f)) => f,
                _ => return Vec::new(),
            };
            let mut out = Vec::new();
            for (name, bytes) in files {
                if bytes.is_empty() {
                    continue;
                }
                out.push(huiyu_gui_common::asset::register_dynamic_asset(
                    &format!("picked://{}", name),
                    bytes,
                ));
            }
            out
        })
    }

    fn pick_directory(&self, _title: &str) -> BoxFuture<Option<String>> {
        let (tx, rx) = tokio::sync::oneshot::channel::<PickResult>();
        if let Ok(mut slot) = pick_slot().lock() {
            *slot = Some(tx);
        }
        if let Err(e) = launch_saf_panel(1, "", false, "") {
            warn!("[AndroidPicker] 拉起目录面板失败：{e}");
            if let Ok(mut slot) = pick_slot().lock() {
                let _ = slot.take();
            }
            return Box::pin(async move { None });
        }
        Box::pin(async move {
            match await_pick(rx, "目录").await {
                Some(PickResult::Directory(p)) => Some(p),
                _ => None,
            }
        })
    }

    fn pick_save(&self, _title: &str, default_name: &str, filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        let mime_csv = exts_to_mime_csv(filters);
        let (tx, rx) = tokio::sync::oneshot::channel::<PickResult>();
        if let Ok(mut slot) = pick_slot().lock() {
            *slot = Some(tx);
        }
        if let Err(e) = launch_saf_panel(2, &mime_csv, false, default_name) {
            warn!("[AndroidPicker] 拉起保存面板失败：{e}");
            if let Ok(mut slot) = pick_slot().lock() {
                let _ = slot.take();
            }
            return Box::pin(async move { None });
        }
        Box::pin(async move {
            match await_pick(rx, "保存").await {
                Some(PickResult::SaveUri(uri)) => {
                    // 用 core 的 token 计数器给可写 uri 一个唯一虚拟键，交给 write_file 认领。
                    let key = format!("save://{}", huiyu_gui_core::platform::next_pick_token());
                    save_uris()
                        .lock()
                        .expect("android save uris poisoned")
                        .insert(key.clone(), uri);
                    Some(key)
                }
                _ => None,
            }
        })
    }

    fn write_file(&self, target: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), String>> {
        let target = target.to_string();
        // 先取回 URI（锁当场释放），再在同步上下文做 JNI 写（不跨 await 持 JNI 引用）。
        let uri = match save_uris()
            .lock()
            .expect("android save uris poisoned")
            .get(&target)
            .cloned()
        {
            Some(u) => u,
            // 以往这里只回 `false`，调用方分不清「句柄过期」与「写失败」，
            // 前者只能重选保存位置、重试一万次也没用，必须说开。
            None => {
                return Box::pin(async move {
                    Err(format!("保存目标句柄已失效（需重新选择保存位置）：{target}"))
                })
            }
        };
        let ok = write_document_blocking(&uri, &bytes);
        Box::pin(async move {
            if ok {
                Ok(())
            } else {
                Err(format!(
                    "写入文件失败（系统拒绝该保存请求：可能被取消、权限不足或目标不可写）：{target}"
                ))
            }
        })
    }
}

/// 同步 JNI：调壳 Activity 的 `writeDocument(Activity, String uri, byte[] data)` 把字节写入文档。
fn write_document_blocking(uri: &str, bytes: &[u8]) -> bool {
    let Some((vm, activity)) = android_context() else { return false };
    let Ok(mut env) = vm.attach_current_thread() else { return false };
    let Some(class) = activity_class(&mut env, &activity) else { return false };
    let Ok(uri_j) = env.new_string(uri) else { return false };
    let Ok(data_j) = env.byte_array_from_slice(bytes) else { return false };
    let r = env.call_static_method(
        class,
        "writeDocument",
        "(Landroid/app/Activity;Ljava/lang/String;[B)Z",
        &[
            JValue::Object(&activity).into(),
            JValue::Object(&uri_j).into(),
            JValue::Object(&data_j).into(),
        ],
    );
    // 同 launch_saf_panel：失败先清异常，避免污染调用线程的后续 JNI
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
        return false;
    }
    r.and_then(|v| v.z()).unwrap_or(false)
}

/// 从一个可能为 null 的 JString 取 Rust String（null → None）。
fn read_string(env: &mut JNIEnv<'_>, js: &JString<'_>) -> Option<String> {
    if js.is_null() {
        return None;
    }
    env.get_string(js).ok().map(|s| s.into())
}

/// 壳 Activity `nDeliver` 的 JNI 导出：按 `kind` 回投面板结果（见 Java 侧 nDeliver 注释）。
///
/// # Safety
/// JNI 约定：由 VM 在 Activity UI 线程调用，env/names/datas/extra 为 VM 提供的合法引用（可为 null）。
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_huiyu_gui_example_HuiyuActivity_nDeliver(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    kind: i32,
    names: JObjectArray<'_>,
    datas: JObjectArray<'_>,
    extra: JString<'_>,
) {
    let result: PickResult = match kind {
        0 => {
            let mut files = Vec::new();
            if !names.is_null() && !datas.is_null() {
                let len = env.get_array_length(&names).unwrap_or(0);
                let dlen = env.get_array_length(&datas).unwrap_or(0);
                let n = len.min(dlen);
                for i in 0..n {
                    let name_obj = match env.get_object_array_element(&names, i) {
                        Ok(o) => o,
                        Err(_) => continue,
                    };
                    let name_js: JString = name_obj.into();
                    let name: String = match env.get_string(&name_js) {
                        Ok(s) => s.into(),
                        Err(_) => continue,
                    };
                    let bytes = match env.get_object_array_element(&datas, i) {
                        Ok(o) => {
                            let jb: JByteArray = o.into();
                            env.convert_byte_array(&jb).unwrap_or_default()
                        }
                        Err(_) => Vec::new(),
                    };
                    files.push((name, bytes));
                }
            }
            if files.is_empty() {
                PickResult::Cancelled
            } else {
                PickResult::Files(files)
            }
        }
        1 => read_string(&mut env, &extra)
            .map(PickResult::Directory)
            .unwrap_or(PickResult::Cancelled),
        2 => read_string(&mut env, &extra)
            .map(PickResult::SaveUri)
            .unwrap_or(PickResult::Cancelled),
        _ => PickResult::Cancelled,
    };
    // FFI 边界（extern "system"）绝不能 panic：锁中毒时丢弃本次回投即可，
    // 否则 panic 跨 FFI 展开会直接 abort 整个进程（表现为闪退）。
    if let Ok(mut slot) = pick_slot().lock() {
        if let Some(tx) = slot.take() {
            debug!("[SAF] nDeliver 已回投 kind={kind}");
            let _ = tx.send(result);
        } else {
            // 槽为空 = 面板结果没人认领：要么发起了两次以上选择（前一次被覆盖后关闭，正常），
            // 要么回投晚于超时收尾（罕见）。留痕供真机日志定位。
            warn!("[SAF] nDeliver 回投时不在途（kind={kind}）：结果丢弃");
        }
    }
}

/// 构造 Android 剪贴板/选择器/权限桥并注入 core 能力槽（`run()` 调用一次）。
pub fn install() {
    huiyu_gui_core::platform::set_clipboard_ops(Arc::new(AndroidClipboard));
    huiyu_gui_core::platform::set_file_picker_ops(Arc::new(AndroidPicker));
    // 运行期权限桥（JNI checkSelfPermission + 壳 Activity `requestRuntimePermissions` 弹框）：
    // 供 core 内建的麦克风采集线程（RECORD_AUDIO）与本成员摄像头（CAMERA）共用。
    huiyu_gui_core::platform::set_permission_ops(Arc::new(crate::permissions::AndroidPermissions));
    // Camera 组件：NDK Camera2 采集后端（纯 FFI，无 Java 桥类）；open 只受理请求并在采集
    // 线程里等权限/建会话，终态与帧回报走 Camera::report_opened / report_error / publish。
    #[cfg(feature = "sys-camera")]
    huiyu_gui_core::platform::set_camera_ops(Arc::new(crate::android_camera::AndroidCamera));
    // Html 组件 WebView：feature `sys-webview` 开时注入 JNI 真嵌实现（见 [`crate::webview`]，
    // 把 android.webkit.WebView 叠加到 NativeActivity 窗口）；关时注入 no-op 桩——
    // Html 组件退化为占位色块（既有默认行为，零回归）。
    #[cfg(feature = "sys-webview")]
    {
        // proxy 已由 run() 在 install() 之前设入 Application；缺泵（理论不可达）则不注入，
        // webview_available()=false，Html 仅占位——比塞一个静默无效的桩更诚实。
        if let Some(proxy) = huiyu_gui_core::common::global_api::get_instance().event_loop_proxy.clone() {
            crate::webview::install(proxy);
        }
    }
    #[cfg(not(feature = "sys-webview"))]
    huiyu_gui_core::platform::set_webview_ops(Arc::new(AndroidWebview));
    // M36：四端统一的纯 Rust 降级托盘 / 通知（内存态 + 应用内浮层，不弹 OS Toast）。
    huiyu_gui_core::platform::set_tray_ops(Arc::new(huiyu_gui_core::platform::DegradedTray::new()));
    huiyu_gui_core::platform::set_notification_ops(Arc::new(
        huiyu_gui_core::platform::DegradedNotification,
    ));
}

/// Android WebView no-op 桩（见 [`install`]）：各方法空实现，使 `webview_available()` 为真但
/// 不做任何叠加，Html 组件仅按自身 `render` 画占位底色。无需 wry 依赖。
/// 仅在未开 `sys-webview` 时存在；开启后由 [`crate::webview`] 提供真嵌实现。
#[cfg(not(feature = "sys-webview"))]
pub struct AndroidWebview;

#[cfg(not(feature = "sys-webview"))]
impl WebviewOps for AndroidWebview {
    fn upsert(&self, _handle: &str, _window_id: u64, _content: &HtmlContent, _x: f32, _y: f32, _w: f32, _h: f32, _new_window: &str, _hosts: &str) {}
    fn set_bounds(&self, _handle: &str, _window_id: u64, _x: f32, _y: f32, _w: f32, _h: f32) {}
    fn set_visible(&self, _handle: &str, _window_id: u64, _visible: bool) {}
    fn evaluate(&self, _handle: &str, _window_id: u64, _js: &str) {}
    fn evaluate_result(&self, _handle: &str, _window_id: u64, _js: &str) {}
    fn go_back(&self, _handle: &str, _window_id: u64) {}
    fn go_forward(&self, _handle: &str, _window_id: u64) {}
    fn reload(&self, _handle: &str, _window_id: u64) {}
    fn query_history(&self, _handle: &str, _window_id: u64) {}
    fn close(&self, _handle: &str, _window_id: u64) {}
}
