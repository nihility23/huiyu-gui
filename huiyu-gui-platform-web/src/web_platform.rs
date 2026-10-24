//! Web 平台能力实现（core::platform 槽的 web-sys 后端）
//!
//! `start()` 启动时注入到 [`huiyu_gui_core::platform`] 能力槽：
//! - [`WebClipboard`]：`navigator.clipboard`（async API，读经 `paste_async`
//!   回投；`write_text` 内部 spawn fire-and-forget）；
//! - [`WebPicker`]：打开/目录/保存三模式。优先 File System Access API
//!   （`showOpenFilePicker`/`showDirectoryPicker`/`showSaveFilePicker`，保存句柄存 thread-local
//!   供 `write_file` 回写），不支持时回退隐藏 `<input type="file">` + change 监听（无保存/目录）；
//!   选中的文件字节注册进 common 动态资源表，返回虚拟路径（`picked://名称`）。
//! - [`WebWebview`]：Html 组件的 iframe 叠加层（wasm 单线程直接操作 DOM，无需事件循环代理）。
//! - [`WebBrowser`]：Link 组件 href 跳转（按 target 语义同页导航或开新标签页）。
//! - [`WebWindow`]：`Window` 根视图的承载策略（浏览器没有页内第二个顶层窗口，
//!   改以一个**标签页**为一个窗口；配套 [`startup_view_from_url`] 读 URL 参数定启动页）。
//! - [`WebCamera`](super::web_camera::WebCamera)：摄像头采集（getUserMedia 取流 +
//!   离屏 canvas 逐帧取 RGBA，实现在同目录 `web_camera.rs`）。
//!
//! 注：wasm 单线程世界 web-sys 对象均 `!Send`，配套 `BoxFuture` 在 wasm 下
//! 无 `Send` bound（见 core::platform 的 cfg 分裂）。

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use huiyu_gui_core::platform::{BoxFuture, BrowserOps, ClipboardOps, FilePickerOps, HtmlContent, VideoOps, WebviewOps, WindowOps};
use js_sys::{Array, ArrayBuffer, Object, Reflect, Uint8Array};
use wasm_bindgen::prelude::JsValue;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Blob, BlobPropertyBag, Event, HtmlIFrameElement, HtmlInputElement, HtmlVideoElement, Url, Window};

// 与 core/lib 成员同款别名：oneshot 通道类型经 tokio_with_wasm 放宽 Send 约束。
use tokio_with_wasm as tokio;

/// 取 `navigator.clipboard`（非安全上下文/不支持时 None）。
fn clipboard_api() -> Option<web_sys::Clipboard> {
    Some(web_sys::window()?.navigator().clipboard())
}

/// Web 剪贴板（文本通道）。
pub struct WebClipboard;

impl ClipboardOps for WebClipboard {
    /// 浏览器无法同步读剪贴板（readText 返回 Promise）——恒 `None`，
    /// 粘贴由 core 侧经 `paste_async` + PasteResult 回投走异步路径。
    fn get_text(&self) -> Option<String> {
        None
    }

    /// 写入剪贴板：`write_text` 的 Promise 经 spawn_local 吞掉（fire-and-forget）。
    fn put_text(&self, text: &str) {
        let Some(cb) = clipboard_api() else { return };
        let promise = cb.write_text(text);
        spawn_local(async move {
            if JsFuture::from(promise).await.is_err() {
                tracing::warn!("web 剪贴板写入失败（权限或非安全上下文）");
            }
        });
    }

    /// 异步读取剪贴板文本（`navigator.clipboard.readText`）。
    fn paste_async(&self) -> BoxFuture<Option<String>> {
        Box::pin(async move {
            let cb = clipboard_api()?;
            let val = JsFuture::from(cb.read_text()).await.ok()?;
            val.as_string()
        })
    }
}

/// `pick_save` 拿到的 `FileSystemFileHandle` 暂存表：`save://<token>` → handle，供 `write_file` 取回。
/// wasm 单线程世界，`JsValue`（`!Send`）按线程持有即可，无跨线程访问。
thread_local! {
    static SAVE_HANDLES: RefCell<HashMap<String, JsValue>> = RefCell::new(HashMap::new());
}

/// 调 `this[method]()` 并 await 其 Promise（File System Access 的句柄方法多为异步）。
async fn js_call0(this: &JsValue, method: &str) -> Result<JsValue, JsValue> {
    let f = Reflect::get(this, &JsValue::from_str(method))?.dyn_into::<js_sys::Function>()?;
    let p = f.call0(this)?.dyn_into::<js_sys::Promise>()?;
    JsFuture::from(p).await
}

/// 调 `this[method](arg)` 并 await 其 Promise。
async fn js_call1(this: &JsValue, method: &str, arg: &JsValue) -> Result<JsValue, JsValue> {
    let f = Reflect::get(this, &JsValue::from_str(method))?.dyn_into::<js_sys::Function>()?;
    let p = f.call1(this, arg)?.dyn_into::<js_sys::Promise>()?;
    JsFuture::from(p).await
}

/// 由文件后缀推断一个合法 MIME 类型。File System Access 规范里 `accept` 字典的**键必须是
/// 合法 MIME 类型**（`type/subtype`），否则 `showOpenFilePicker` 在弹出前即抛
/// `TypeError: Invalid type`。未知/自定义后缀统一归入 `application/octet-stream`（合法 MIME，
/// 实际过滤仍由后缀数组生效，与桌面按后缀过滤语义一致）。
fn ext_to_mime(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        // 图像
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" | "pjpeg" | "pjp" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/vnd.microsoft.icon",
        "avif" => "image/avif",
        "tiff" | "tif" => "image/tiff",
        // 视频
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "ogg" | "ogv" => "video/ogg",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "mkv" => "video/x-matroska",
        // 音频
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        "m4a" => "audio/mp4",
        // 文档 / 数据
        "pdf" => "application/pdf",
        "txt" | "text" | "log" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "xml" => "text/xml",
        "html" | "htm" => "text/html",
        "md" => "text/markdown",
        "css" => "text/css",
        "js" => "text/javascript",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        "gz" | "tgz" => "application/gzip",
        "rar" => "application/vnd.rar",
        "7z" => "application/x-7z-compressed",
        // 其余（含业务自定义后缀）：合法 MIME 兜底，过滤交给后缀数组
        _ => "application/octet-stream",
    }
}

/// 往选项对象写 `{ types: [{ description, accept: { <mime>: [".ext",...] } }] }`（无过滤器则不写）。
///
/// 关键：File System Access 的 `accept` 是「MIME 类型 → 后缀数组」的**字典**（record），
/// 而非数组。早期实现把 `accept` 建成 `[".png", ...]` 数组，会被 Chrome 判为非法 type，
/// 在弹出对话框**之前**抛 `TypeError: Failed to execute 'showOpenFilePicker': Invalid type: 0`，
/// 表现为「点了没反应、也没有原生面板回退」。此处按推断 MIME 把同组后缀归并成字典。
fn apply_types(opts: &Object, filters: &[(String, Vec<String>)]) {
    if filters.is_empty() {
        return;
    }
    let types = Array::new();
    for (name, exts) in filters {
        if exts.is_empty() {
            continue;
        }
        let t = Object::new();
        let _ = Reflect::set(&t, &"description".into(), &JsValue::from_str(name));
        // 按推断出的 MIME 归并后缀：同 MIME 的多个后缀合入同一数组，满足 accept 字典结构。
        let mut by_mime: HashMap<&'static str, Vec<String>> = HashMap::new();
        for e in exts {
            by_mime.entry(ext_to_mime(e)).or_default().push(format!(".{}", e));
        }
        let accept = Object::new();
        for (mime, arr) in by_mime {
            let a = Array::new();
            for s in &arr {
                a.push(&JsValue::from_str(s));
            }
            let _ = Reflect::set(&accept, &JsValue::from_str(mime), &a);
        }
        let _ = Reflect::set(&t, &"accept".into(), &accept);
        types.push(&t);
    }
    let _ = Reflect::set(opts, &"types".into(), &types);
}

/// Web 文件选择（打开 / 目录 / 保存三模式，优先 File System Access API，回退 `<input>`）。
pub struct WebPicker;

impl FilePickerOps for WebPicker {
    fn pick_open(&self, _title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>> {
        // filters 借用不能跨 await：拷 owned 移入 future
        let owned: Vec<(String, Vec<String>)> = filters
            .iter()
            .map(|(n, exts)| (n.to_string(), exts.iter().map(|e| e.to_string()).collect()))
            .collect();
        Box::pin(async move {
            let Some(window) = web_sys::window() else { return Vec::new() };
            if has_fs_access(&window, "showOpenFilePicker") {
                pick_open_fs_access(&window, &owned, multiple).await
            } else {
                pick_open_input(&window, &owned, multiple).await
            }
        })
    }

    /// **同步发起**：进入本函数即在当前（手势）同步栈内调用 `showOpenFilePicker()` / `input.click()`
    /// 触发原生面板，返回的 future **只等结果**。供 [`request_file_pick`] 在用户手势激活态有效时调用，
    /// 规避 Chromium transient user activation 约束（脱离手势的异步栈里发起会被 `SecurityError` 静默拒绝）。
    fn begin_pick_open(&self, _title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>> {
        // filters 借用不能跨 await：同步段即拷 owned 移入各分支
        let owned: Vec<(String, Vec<String>)> = filters
            .iter()
            .map(|(n, exts)| (n.to_string(), exts.iter().map(|e| e.to_string()).collect()))
            .collect();
        let Some(window) = web_sys::window() else {
            return Box::pin(async { Vec::new() });
        };
        let fsa = has_fs_access(&window, "showOpenFilePicker");
        if fsa {
            // FSA 分支：**同步** call1 拿 Promise（激活态有效时面板即弹），future 仅 await 结果
            match begin_pick_open_fs(&window, owned, multiple) {
                Some(fut) => fut,
                // call1 抛错（非手势被拒 / 参数异常）：与异步版一致返回空表，不静默回退
                None => Box::pin(async { Vec::new() }),
            }
        } else {
            // `<input>` 回退分支：**同步**建元素 + click()（激活态内即弹），future 仅 await change
            begin_pick_open_input(&window, owned, multiple)
        }
    }

    fn pick_directory(&self, _title: &str) -> BoxFuture<Option<String>> {
        Box::pin(async move {
            let window = web_sys::window()?;
            if !has_fs_access(&window, "showDirectoryPicker") {
                // `<input>` 无法选目录（`webkitdirectory` 非标准且语义不同）：无 FS Access 即不支持。
                tracing::warn!("web: 当前浏览器不支持目录选择（无 File System Access API）");
                return None;
            }
            let func_val = Reflect::get(window.as_ref(), &JsValue::from_str("showDirectoryPicker")).ok()?;
            let func: &js_sys::Function = func_val.dyn_ref()?;
            let promise_val = func.call0(window.as_ref()).ok()?;
            let handle = JsFuture::from(promise_val.dyn_into::<js_sys::Promise>().ok()?).await.ok()?;
            let name = Reflect::get(&handle, &"name".into()).ok()?.as_string().unwrap_or_default();
            // 目录无「字节」可注册，返回伪路径仅作标识（Web 侧无法据此枚举内容）。
            Some(format!("picked://{}", name))
        })
    }

    fn pick_save(&self, _title: &str, default_name: &str, filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        let owned: Vec<(String, Vec<String>)> = filters
            .iter()
            .map(|(n, exts)| (n.to_string(), exts.iter().map(|e| e.to_string()).collect()))
            .collect();
        let default_name = default_name.to_string();
        Box::pin(async move {
            let window = web_sys::window()?;
            if !has_fs_access(&window, "showSaveFilePicker") {
                tracing::warn!("web: 当前浏览器不支持保存对话框（无 File System Access API）");
                return None;
            }
            let func_val = Reflect::get(window.as_ref(), &JsValue::from_str("showSaveFilePicker")).ok()?;
            let func: &js_sys::Function = func_val.dyn_ref()?;
            let opts = Object::new();
            if !default_name.is_empty() {
                let _ = Reflect::set(&opts, &"suggestedName".into(), &JsValue::from_str(&default_name));
            }
            apply_types(&opts, &owned);
            let promise_val = func.call1(window.as_ref(), &opts).ok()?;
            let handle = JsFuture::from(promise_val.dyn_into::<js_sys::Promise>().ok()?).await.ok()?;
            // 用 core 的 token 计数器给保存句柄一个唯一虚拟键，交给 write_file 认领。
            let key = format!("save://{}", huiyu_gui_core::platform::next_pick_token());
            SAVE_HANDLES.with(|m| m.borrow_mut().insert(key.clone(), handle));
            Some(key)
        })
    }

    fn write_file(&self, target: &str, bytes: Vec<u8>) -> BoxFuture<bool> {
        let target = target.to_string();
        Box::pin(async move { do_write_file(target, bytes).await.is_some() })
    }
}

/// 向 `save://` 句柄回写字节（`createWritable → write → close`）；任一环节失败返回 `None`。
/// 拆成独立 async fn 是为了能在其内部用 `?`（`write_file` 本体返回 `bool`，不能直接 `?`）。
async fn do_write_file(target: String, bytes: Vec<u8>) -> Option<()> {
    let handle = SAVE_HANDLES.with(|m| m.borrow().get(&target).cloned())?;
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes.as_slice()));
    let opts = BlobPropertyBag::new();
    let blob = Blob::new_with_buffer_source_sequence_and_options(&parts, &opts).ok()?;
    let writable = js_call0(&handle, "createWritable").await.ok()?;
    js_call1(&writable, "write", &blob).await.ok()?;
    js_call0(&writable, "close").await.ok()?;
    Some(())
}

/// 是否支持指定 File System Access API（Chrome/Edge 支持；Firefox/Safari 回退 input）。
fn has_fs_access(window: &Window, api: &str) -> bool {
    Reflect::has(window.as_ref(), &JsValue::from_str(api)).unwrap_or(false)
}

/// File System Access 路径：showOpenFilePicker → [FileHandle] → getFile() → File。
/// `multiple` 为真时逐个读取所有句柄；用户取消抛 AbortError → 返回空表。
async fn pick_open_fs_access(window: &Window, filters: &[(String, Vec<String>)], multiple: bool) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(func_val) = Reflect::get(window.as_ref(), &JsValue::from_str("showOpenFilePicker")) else { return out };
    let Some(func) = func_val.dyn_ref::<js_sys::Function>() else { return out };
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"multiple".into(), &multiple.into());
    apply_types(&opts, filters);
    let Ok(promise_val) = func.call1(window.as_ref(), &opts) else { return out };
    let Ok(handles_val) = JsFuture::from(promise_val.dyn_into::<js_sys::Promise>().unwrap()).await else { return out };
    let Ok(handles) = handles_val.dyn_into::<Array>() else { return out };
    for i in 0..handles.length() {
        let handle = handles.get(i);
        if let Ok(file_val) = js_call0(&handle, "getFile").await {
            if let Ok(file) = file_val.dyn_into::<web_sys::File>() {
                if let Some(key) = read_file_to_dynamic_asset(&file).await {
                    out.push(key);
                }
            }
        }
        if !multiple {
            break;
        }
    }
    out
}

/// `<input type="file">` 回退：动态创建隐藏 input，change 事件经 oneshot 回传选中的 File 表。
async fn pick_open_input(window: &Window, filters: &[(String, Vec<String>)], multiple: bool) -> Vec<String> {
    let mut out = Vec::new();
    let Some(doc) = window.document() else { return out };
    let Ok(el) = doc.create_element("input") else { return out };
    let Ok(input) = el.dyn_into::<HtmlInputElement>() else { return out };
    input.set_type("file");
    if multiple {
        input.set_multiple(true);
    }
    let accept = filters
        .iter()
        .flat_map(|(_, exts)| exts.iter())
        .map(|e| format!(".{}", e))
        .collect::<Vec<_>>()
        .join(",");
    if !accept.is_empty() {
        input.set_accept(&accept);
    }

    let (tx, rx) = tokio::sync::oneshot::channel::<Vec<web_sys::File>>();
    let mut tx = Some(tx);
    let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |ev: Event| {
        let Some(el) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
        let Some(files) = el.files() else { return };
        let mut v = Vec::new();
        for i in 0..files.length() {
            if let Some(f) = files.get(i) {
                v.push(f);
            }
        }
        if !v.is_empty() {
            if let Some(s) = tx.take() {
                let _ = s.send(v);
            }
        }
    }) as Box<dyn FnMut(Event)>);
    if input
        .add_event_listener_with_callback("change", closure.as_ref().unchecked_ref())
        .is_err()
    {
        return out;
    }
    // 挂到 body 保证 Firefox 等对游离元素 click() 的兼容性（视觉隐藏即可）
    input.set_hidden(true);
    if let Some(body) = doc.body() {
        let _ = body.append_child(&input);
    }
    input.click();

    let files = match rx.await {
        Ok(f) => f,
        Err(_) => {
            let _ = input.remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
            return out;
        }
    };
    let _ = input.remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
    drop(closure);
    let _ = input.remove();
    for f in files {
        if let Some(key) = read_file_to_dynamic_asset(&f).await {
            out.push(key);
        }
        if !multiple {
            break;
        }
    }
    out
}

/// FSA 分支的**同步发起**：在当前栈立即 `showOpenFilePicker.call1(..)` 拿到 Promise（须在用户手势
/// 激活态有效时调用，否则浏览器抛 `SecurityError` 令 `call1` 返回 Err）；成功则返回仅 await 结果的
/// future，失败返回 `None`（由调用方回退为空表）。逻辑与 [`pick_open_fs_access`] 同源，仅把触发前移。
fn begin_pick_open_fs(window: &Window, filters: Vec<(String, Vec<String>)>, multiple: bool) -> Option<BoxFuture<Vec<String>>> {
    let func_val = Reflect::get(window.as_ref(), &JsValue::from_str("showOpenFilePicker")).ok()?;
    let func: &js_sys::Function = func_val.dyn_ref()?;
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"multiple".into(), &multiple.into());
    apply_types(&opts, &filters);
    // 关键：此处**同步**调用即弹面板（激活态有效时）；Promise 在手势栈内取出，await 移到返回的 future
    let promise_val = match func.call1(window.as_ref(), &opts) {
        Ok(v) => v,
        // 非手势/参数异常被拒：与异步版一致返回 None，由调用方回退为空表
        Err(_) => return None,
    };
    let promise = promise_val.dyn_into::<js_sys::Promise>().ok()?;
    Some(Box::pin(async move { pick_open_fs_finish(promise, multiple).await }))
}

/// FSA 分支的收尾：await 已在手势栈内取回的 Promise → 逐个 `getFile()` → 读字节注册虚拟路径。
async fn pick_open_fs_finish(promise: js_sys::Promise, multiple: bool) -> Vec<String> {
    let mut out = Vec::new();
    // 用户取消（AbortError）/ 缺手势（NotAllowedError）等被拒情形：返回空表，与异步分支一致
    let Ok(handles_val) = JsFuture::from(promise).await else { return out };
    let Ok(handles) = handles_val.dyn_into::<Array>() else { return out };
    for i in 0..handles.length() {
        let handle = handles.get(i);
        if let Ok(file_val) = js_call0(&handle, "getFile").await {
            if let Ok(file) = file_val.dyn_into::<web_sys::File>() {
                if let Some(key) = read_file_to_dynamic_asset(&file).await {
                    out.push(key);
                }
            }
        }
        if !multiple {
            break;
        }
    }
    out
}

/// `<input>` 分支的**同步发起**：在当前栈建隐藏 input、设 accept、挂 change 监听、`append`、
/// `click()`（须在用户手势激活态内，否则 `.click()` 被浏览器静默忽略）；返回仅 await oneshot
/// `change` 结果并读字节的 future。逻辑与 [`pick_open_input`] 同源，仅把触发前移到同步段。
fn begin_pick_open_input(window: &Window, filters: Vec<(String, Vec<String>)>, multiple: bool) -> BoxFuture<Vec<String>> {
    let Some(doc) = window.document() else { return Box::pin(async { Vec::new() }) };
    let Ok(el) = doc.create_element("input") else { return Box::pin(async { Vec::new() }) };
    let Ok(input) = el.dyn_into::<HtmlInputElement>() else { return Box::pin(async { Vec::new() }) };
    input.set_type("file");
    if multiple {
        input.set_multiple(true);
    }
    let accept = filters
        .iter()
        .flat_map(|(_, exts)| exts.iter())
        .map(|e| format!(".{}", e))
        .collect::<Vec<_>>()
        .join(",");
    if !accept.is_empty() {
        input.set_accept(&accept);
    }

    let (tx, rx) = tokio::sync::oneshot::channel::<Vec<web_sys::File>>();
    let mut tx = Some(tx);
    let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |ev: Event| {
        let Some(el) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
        let Some(files) = el.files() else { return };
        let mut v = Vec::new();
        for i in 0..files.length() {
            if let Some(f) = files.get(i) {
                v.push(f);
            }
        }
        if !v.is_empty() {
            if let Some(s) = tx.take() {
                let _ = s.send(v);
            }
        }
    }) as Box<dyn FnMut(Event)>);
    if input
        .add_event_listener_with_callback("change", closure.as_ref().unchecked_ref())
        .is_err()
    {
        return Box::pin(async { Vec::new() });
    }
    // 挂到 body 保证 Firefox 等对游离元素 click() 的兼容性（视觉隐藏即可）
    input.set_hidden(true);
    if let Some(body) = doc.body() {
        let _ = body.append_child(&input);
    }
    // 关键：`.click()` 在**同步段**（手势激活态有效时）即弹出文件选择
    input.click();

    // 返回仅等待结果的 future：await change → 读字节 → 清理监听器/元素
    Box::pin(async move {
        let mut out = Vec::new();
        let files = match rx.await {
            Ok(f) => f,
            Err(_) => {
                let _ = input.remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
                return out;
            }
        };
        let _ = input.remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
        drop(closure);
        let _ = input.remove();
        for f in files {
            if let Some(key) = read_file_to_dynamic_asset(&f).await {
                out.push(key);
            }
            if !multiple {
                break;
            }
        }
        out
    })
}

/// 读 File 字节并注册进动态资源表，返回虚拟路径键（`picked://<文件名>`）。
async fn read_file_to_dynamic_asset(file: &web_sys::File) -> Option<String> {
    let name = file.name();
    // File 经 web-sys 继承链 Deref 到 Blob：array_buffer() 返回 Promise<ArrayBuffer>
    let ab_val = JsFuture::from(file.array_buffer()).await.ok()?;
    let bytes = Uint8Array::new(ab_val.dyn_ref::<ArrayBuffer>()?).to_vec();
    if bytes.is_empty() {
        return None;
    }
    let key = huiyu_gui_common::asset::register_dynamic_asset(&format!("picked://{}", name), bytes);
    Some(key)
}

/// 构造 Web 剪贴板/选择器/WebView/视频/浏览器/顶层窗口/摄像头并注入 core 能力槽（`start()` 调用一次）。
pub fn install() {
    huiyu_gui_core::platform::set_clipboard_ops(Arc::new(WebClipboard));
    huiyu_gui_core::platform::set_file_picker_ops(Arc::new(WebPicker));
    huiyu_gui_core::platform::set_webview_ops(Arc::new(WebWebview));
    huiyu_gui_core::platform::set_video_ops(Arc::new(WebVideo));
    huiyu_gui_core::platform::set_browser_ops(Arc::new(WebBrowser));
    huiyu_gui_core::platform::set_window_ops(Arc::new(WebWindow));
    huiyu_gui_core::platform::set_camera_ops(Arc::new(super::web_camera::WebCamera));
}

// ---------------------------------------------------------------------------
// 外部浏览器（Link href 跳转）
// ---------------------------------------------------------------------------

/// Link 组件 href 的 Web 后端：按 HTML `target` 语义分流——
/// 空/`_self` 用 `location.href` 当前页跳转；`_blank` 及具名 target 用
/// `window.open(url, target)` 开新标签页（具名则复用同名窗口/标签）。
pub struct WebBrowser;

impl BrowserOps for WebBrowser {
    fn open(&self, url: &str, target: &str) {
        let Some(window) = web_sys::window() else { return };
        match target {
            "" | "_self" => {
                if let Err(e) = window.location().set_href(url) {
                    tracing::warn!("Link href 跳转失败: {:?}", e);
                }
            }
            // _blank 与具名 target：window.open 第二参直接传语义值
            _ => {
                if window.open_with_url_and_target(url, target).is_err() {
                    // 弹窗被浏览器拦截等失败：降级为当前页跳转，不静默丢失点击
                    tracing::warn!("window.open({:?}) 失败，回退当前页跳转", target);
                    let _ = window.location().set_href(url);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 顶层窗口（Window 根视图 → 新开浏览器标签页）
// ---------------------------------------------------------------------------

/// URL 上携带「本页面实例应渲染的视图名」的查询参数键。
/// 写出侧见 [`WebWindow::open_view_window`]，读取侧见 [`startup_view_from_url`]。
pub const VIEW_QUERY_KEY: &str = "view";

/// 由当前页 URL 派生「渲染指定视图」的同页地址：剥掉既有 query/fragment 后挂上 `?view=`。
///
/// 用字符串裁剪而非 `web_sys::Url`：`Url::new` 在 `file://` 等无 base 的宿主上会报错，
/// 而裁剪拼接对 http 静态服务器与本地双击 index.html 两种场景同样成立。
///
/// 不做百分号转义：视图名由 `#[view("...")]` 给定，本仓惯例是 ASCII 路径式命名
/// （`ac/camera`、`exam/exam_home`），其中 `/ . _ -` 均为 query 值的合法字符，写入侧与
/// 读取侧同源，转义反而需要两侧各接一个 js-sys 调用。若将来出现含 `% & = + #` 的视图名，
/// 需同时改本函数与 [`startup_view_from_url`]。
fn tab_url_for_view(ui_name: &str) -> Option<String> {
    let href = web_sys::window()?.location().href().ok()?;
    let base = href.split(|c| c == '?' || c == '#').next().unwrap_or(href.as_str());
    Some(format!("{base}?{VIEW_QUERY_KEY}={ui_name}"))
}

/// `Window` 根视图的 Web 承载策略：浏览器里没有「同一页面里的第二个顶层窗口」——页内
/// 再 append 一个 `<canvas>` 只会与铺满视口的原画布重叠，故把**一个标签页当作一个窗口**：
/// 新开 `?view=<ui_name>` 的本页地址，新页实例启动时读该参数、首帧即渲染目标视图。
///
/// 与桌面原生窗口的语义差异（使用方需知道）：
/// - 新标签页是一个**全新的应用实例**，不共享当前页面的模型状态（导航无法传参）；
/// - 关窗即关标签页，由浏览器接管；每个标签页各自跑一份渲染/动画循环。
pub struct WebWindow;

impl WindowOps for WebWindow {
    fn open_view_window(&self, ui_name: &str) -> bool {
        let Some(window) = web_sys::window() else { return false };
        let Some(url) = tab_url_for_view(ui_name) else {
            tracing::warn!("无法由当前页 URL 派生新标签页地址，视图 '{ui_name}' 回退原生建窗路径");
            return false;
        };
        // 弹窗需用户手势授权：点击回调经 JS 微任务续体执行，浏览器仍视作短时内的用户
        // 激活（实测一般放行）；被拦时 `window.open` 返回 Ok(None)，与 [`WebBrowser`] 同策
        // 降级为当前页跳转，不静默丢失用户点击。
        let opened = window
            .open_with_url_and_target(&url, "_blank")
            .map(|w| w.is_some())
            .unwrap_or(false);
        if opened {
            tracing::debug!("新开标签页承载 Window 根视图: {url}");
            return true;
        }
        match window.location().set_href(&url) {
            Ok(()) => {
                tracing::warn!("window.open 被拦截，Window 根视图 '{ui_name}' 降级为当前页跳转");
                true
            }
            Err(e) => {
                tracing::warn!("打开视图 '{ui_name}' 失败: {e:?}");
                false
            }
        }
    }
}

/// 读取 URL 上指定的启动视图名（`?view=`），供启动路径覆盖编译期 `start_view`。
///
/// 采信前校验「已注册且根为 `Window`」：原生启动路径对非 Window 根直接 panic
/// （见 handler 的 `startup_wasm`），手改/过期的 URL 参数不能把应用带进这个坑，
/// 所以校验不过（包括视图工厂尚未注册完）一律回退编译期入口并留 warn。
pub fn startup_view_from_url() -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    let query = search.strip_prefix('?').unwrap_or(search.as_str());
    let raw = query
        .split('&')
        .find_map(|pair| pair.split_once('=').filter(|(k, _)| *k == VIEW_QUERY_KEY).map(|(_, v)| v))?;
    if raw.is_empty() {
        return None;
    }
    let view = raw.to_string();
    if !huiyu_gui_core::common::global_api::check_ui_is_window_root(&view) {
        tracing::warn!("URL ?view='{view}' 不是已注册的 Window 根视图，回退默认启动页");
        return None;
    }
    Some(view)
}

// ---------------------------------------------------------------------------
// WebView（Html 组件 iframe 叠加层）
// ---------------------------------------------------------------------------

thread_local! {
    /// handle -> 已挂载的 `<iframe>`。web 单线程、典型单窗口，按 handle 全局唯一即可，
    /// 无需按 `window_id` 分桶（多窗口场景由 DOM body 的同一叠加层容纳，重叠由 widget 矩形决定）。
    /// 注：web-sys 0.3.106 起不再提供 `Window::eval` 绑定，执行 JS 改经 Reflect 取 iframe
    /// 窗口的 eval 函数调用（见 evaluate）。
    static WEBVIEWS: RefCell<HashMap<String, HtmlIFrameElement>> = RefCell::new(HashMap::new());
}

/// 把逻辑像素矩形写成 iframe 的 CSS 定位（画布为 `position:fixed; inset:0` 全屏，
/// 故 widget 的逻辑坐标即等于视口 CSS 坐标，无需叠加画布偏移或乘 DPR）。
fn apply_bounds(frame: &HtmlIFrameElement, x: f32, y: f32, w: f32, h: f32) {
    let style = frame.style();
    let _ = style.set_property("position", "fixed");
    let _ = style.set_property("left", &format!("{}px", x.round() as i32));
    let _ = style.set_property("top", &format!("{}px", y.round() as i32));
    let _ = style.set_property("width", &format!("{}px", w.max(0.0).round() as i32));
    let _ = style.set_property("height", &format!("{}px", h.max(0.0).round() as i32));
    let _ = style.set_property("border", "none");
    let _ = style.set_property("z-index", "1");
}

/// Html 组件 Web 后端：以绝对定位的 `<iframe>` 叠加在满屏画布之上，覆盖 Html 组件的逻辑矩形。
/// `url` 走 `src`、内联 `html` 走 `srcdoc`。单线程 wasm 直接操作 DOM，方法同步、即时生效。
pub struct WebWebview;

impl WebviewOps for WebWebview {
    fn upsert(&self, handle: &str, _window_id: u64, content: &HtmlContent, x: f32, y: f32, w: f32, h: f32, _new_window: &str, _hosts: &str) {
        // Web 语义差异：`target=_blank` 由 iframe 的 sandbox `allow-popups` 自然处理（开浏览器新标签）；
        // `hosts` 白名单不在本迭代强制（iframe 导航由同源策略/浏览器接管）。
        let document = match web_sys::window().and_then(|w| w.document()) {
            Some(d) => d,
            None => return,
        };
        WEBVIEWS.with(|cell| {
            let mut map = cell.borrow_mut();
            let frame = match map.get(handle) {
                Some(f) => f.clone(),
                None => {
                    let Ok(el) = document.create_element("iframe") else { return };
                    let Ok(frame) = el.dyn_into::<HtmlIFrameElement>() else { return };
                    // 隔离：不给脚本提权以外的能力，保持与桌面 child webview 等价的展示语义。
                    frame.set_attribute("sandbox", "allow-scripts allow-same-origin allow-forms allow-popups")
                        .ok();
                    apply_bounds(&frame, x, y, w, h);
                    if let Some(body) = document.body() {
                        let _ = body.append_child(&frame);
                    }
                    map.insert(handle.to_string(), frame.clone());
                    frame
                }
            };
            apply_bounds(&frame, x, y, w, h);
            match content {
                HtmlContent::Url(u) => {
                    // src() 返回 String：仅在变化时重设，避免同内容重复触发导航。
                    if frame.src().as_str() != u.as_str() {
                        frame.set_src(u);
                    }
                }
                HtmlContent::Html(s) => {
                    // web-sys 0.3.106 起 get_attribute 直接返回 Option<String>（不再 Result）。
                    let cur = frame.get_attribute("srcdoc");
                    if cur.as_deref() != Some(s.as_str()) {
                        frame.set_srcdoc(s);
                    }
                }
            }
        });
    }

    fn set_bounds(&self, handle: &str, _window_id: u64, x: f32, y: f32, w: f32, h: f32) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                apply_bounds(frame, x, y, w, h);
            }
        });
    }

    fn set_visible(&self, handle: &str, _window_id: u64, visible: bool) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                let _ = frame.style().set_property("display", if visible { "block" } else { "none" });
            }
        });
    }

    fn evaluate(&self, handle: &str, _window_id: u64, js: &str) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                // web-sys 0.3.106 移除了 Window::eval 绑定：经 Reflect 取 iframe 窗口的
                // eval 全局函数再 call1 执行，语义与原 win.eval(js) 等价（火后不管）。
                if let Some(win) = frame.content_window() {
                    if let Ok(eval_val) = js_sys::Reflect::get(win.as_ref(), &JsValue::from_str("eval")) {
                        if let Some(eval_fn) = eval_val.dyn_ref::<js_sys::Function>() {
                            let _ = eval_fn.call1(win.as_ref(), &JsValue::from_str(js));
                        }
                    }
                }
            }
        });
    }

    fn evaluate_result(&self, handle: &str, window_id: u64, js: &str) {
        // Web 无 wry 的 native→DSL 回传通道（iframe 脚本与宿主不同源），@evalresult 无法回传；
        // 降级为与 evaluate 相同的“只写”语义，保持 API 一致不 panic。
        self.evaluate(handle, window_id, js);
    }

    fn go_back(&self, handle: &str, _window_id: u64) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                if let Some(hist) = frame.content_window().and_then(|w| w.history().ok()) {
                    let _ = hist.back();
                }
            }
        });
    }

    fn go_forward(&self, handle: &str, _window_id: u64) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                if let Some(hist) = frame.content_window().and_then(|w| w.history().ok()) {
                    let _ = hist.forward();
                }
            }
        });
    }

    fn reload(&self, handle: &str, _window_id: u64) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow().get(handle) {
                if let Some(win) = frame.content_window() {
                    let _ = win.location().reload();
                }
            }
        });
    }

    fn query_history(&self, _handle: &str, _window_id: u64) {
        // Web iframe 跨域无法查询内部导航历史，降级为 no-op。
    }

    fn close(&self, handle: &str, _window_id: u64) {
        WEBVIEWS.with(|cell| {
            if let Some(frame) = cell.borrow_mut().remove(handle) {
                // HtmlIFrameElement 经 Deref 链到 Element::remove()，直接从 DOM 摘除。
                frame.remove();
            }
        });
    }
}
// ---------------------------------------------------------------------------
// 原生 <video> 叠加层（Video 组件 Web 后端）
// ---------------------------------------------------------------------------

/// 已挂载的 `<video>` 及其 objectURL（close 时 revoke 防泄漏）。
/// `src_path` 记录当前已加载的资源路径，供 `upsert` 判定 src 是否变更（变更则换源）。
struct VideoEntry {
    el: HtmlVideoElement,
    object_url: String,
    src_path: String,
}

thread_local! {
    /// handle -> 已挂载的 `<video>`。web 单线程、典型单窗口，按 handle 全局唯一即可
    /// （与 WEBVIEWS 同款：多窗口场景由同一 body 叠加层容纳，重叠由 widget 矩形决定）。
    static VIDEOS: RefCell<HashMap<String, VideoEntry>> = RefCell::new(HashMap::new());
}

/// 按资源路径后缀推断 MIME（供 Blob 类型标注；浏览器仍可嗅探容器，缺省按 mp4）。
fn video_mime(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".webm") {
        "video/webm"
    } else if lower.ends_with(".ogg") || lower.ends_with(".ogv") {
        "video/ogg"
    } else if lower.ends_with(".mov") {
        "video/quicktime"
    } else {
        "video/mp4"
    }
}

/// 把逻辑像素矩形写成 `<video>` 的 CSS 定位（同 iframe：画布 `position:fixed; inset:0` 全屏，
/// 故 widget 的逻辑坐标即等于视口 CSS 坐标，无需叠加画布偏移或乘 DPR）。
fn apply_video_bounds(el: &HtmlVideoElement, x: f32, y: f32, w: f32, h: f32) {
    let style = el.style();
    let _ = style.set_property("position", "fixed");
    let _ = style.set_property("left", &format!("{}px", x.round() as i32));
    let _ = style.set_property("top", &format!("{}px", y.round() as i32));
    let _ = style.set_property("width", &format!("{}px", w.max(0.0).round() as i32));
    let _ = style.set_property("height", &format!("{}px", h.max(0.0).round() as i32));
    // 与组件 render 的 contain 语义对齐：画面完整显示、等比缩放、留黑边。
    let _ = style.set_property("object-fit", "contain");
    let _ = style.set_property("background", "#000");
    let _ = style.set_property("z-index", "1");
}

/// 取资源字节 → `Blob` → `objectURL`（供首次创建与换源复用）。资源不存在/构造失败返回 `None`（内部已 warn）。
/// 资源解析链：动态表（如文件选择器回投的 `picked://`）→ 宿主页预取表 → 内嵌表。
fn video_object_url(src_path: &str) -> Option<String> {
    let load = match huiyu_gui_common::asset::global_provider().load(src_path) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!("WebVideo: 资源加载失败 '{}'：{}", src_path, e);
            return None;
        }
    };
    let mime = video_mime(src_path);
    let parts = Array::new();
    parts.push(&Uint8Array::from(load.as_slice()));
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = match Blob::new_with_buffer_source_sequence_and_options(&parts, &opts) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!("WebVideo: 构造 Blob 失败：{:?}", e);
            return None;
        }
    };
    match Url::create_object_url_with_blob(&blob) {
        Ok(u) => Some(u),
        Err(e) => {
            tracing::warn!("WebVideo: 创建 objectURL 失败：{:?}", e);
            None
        }
    }
}

/// Video 组件 Web 后端：以绝对定位的浏览器原生 `<video>` 叠加在满屏画布之上，覆盖 Video 组件的
/// 逻辑矩形。视频字节由 `.ui` 声明的资源路径经全局资源提供者（wasm 内嵌字节表）取出，转
/// `Blob → objectURL` 交给元素；解码/渲染/音频全部交浏览器原生实现（GPU 合成），彻底规避
/// wasm32 单线程世界无法 `std::thread::spawn`/`sleep` 跑纯 Rust 解码线程的限制。
///
/// 方法语义与 [`WebWebview`] 对齐：`upsert` 幂等（首次创建取字节，之后仅校正 bounds，避免重复
/// 下载/重建 objectURL），`set_bounds`/`set_visible` 直接改 CSS，播放控制直调媒体元素方法。
/// 已知限制：有声 `autoplay` 可能被浏览器自动播放策略拦截（需用户手势），此时首帧为黑——属平台
/// 侧策略，非框架缺陷；`@time`/`@ended` 回传在 Web 端暂不接（与 Html `@evalresult` 同源缺口）。
pub struct WebVideo;

impl VideoOps for WebVideo {
    fn upsert(&self, handle: &str, _window_id: u64, src_path: &str, x: f32, y: f32, w: f32, h: f32, autoplay: bool, r#loop: bool, volume: f32) {
        let document = match web_sys::window().and_then(|w| w.document()) {
            Some(d) => d,
            None => return,
        };
        VIDEOS.with(|cell| {
            let mut map = cell.borrow_mut();
            // 已创建：校正位置尺寸；src 未变则就此返回（幂等，避免 resize/重建树重复下载与打断播放）；
            // src 变更则换源（revoke 旧 objectURL → 取新字节重建 → set_src + load）。
            if let Some(entry) = map.get_mut(handle) {
                apply_video_bounds(&entry.el, x, y, w, h);
                if entry.src_path == src_path {
                    return;
                }
                if let Some(new_url) = video_object_url(src_path) {
                    let _ = Url::revoke_object_url(&entry.object_url);
                    entry.el.set_src(&new_url);
                    entry.el.load();
                    entry.object_url = new_url;
                    entry.src_path = src_path.to_string();
                    if autoplay {
                        let _ = entry.el.play();
                    }
                } else {
                    tracing::warn!("WebVideo: 换源加载失败 '{}'，保留旧叠加层", src_path);
                }
                return;
            }
            // 首次创建：取字节 → Blob → objectURL（一次性，之后不重复下载）。
            let Some(object_url) = video_object_url(src_path) else { return };
            let Ok(el) = document.create_element("video") else { return };
            let Ok(video) = el.dyn_into::<HtmlVideoElement>() else { return };
            video.set_src(&object_url);
            video.set_autoplay(autoplay);
            video.set_loop(r#loop);
            video.set_volume(volume.clamp(0.0, 1.0) as f64);
            video.set_controls(false);
            // playsinline：iOS/Safari 内联播放，不强制全屏（web-sys 无绑定，直接写属性）。
            let _ = video.set_attribute("playsinline", "");
            apply_video_bounds(&video, x, y, w, h);
            if let Some(body) = document.body() {
                let _ = body.append_child(&video);
            }
            // 显式 play()：部分浏览器对 set_autoplay 时序敏感，补一次触发（被拦截则忽略）。
            if autoplay {
                let _ = video.play();
            }
            map.insert(handle.to_string(), VideoEntry { el: video, object_url, src_path: src_path.to_string() });
        });
    }

    fn set_bounds(&self, handle: &str, _window_id: u64, x: f32, y: f32, w: f32, h: f32) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                apply_video_bounds(&entry.el, x, y, w, h);
            }
        });
    }

    fn set_visible(&self, handle: &str, _window_id: u64, visible: bool) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                let _ = entry.el.style().set_property("display", if visible { "block" } else { "none" });
            }
        });
    }

    fn play(&self, handle: &str, _window_id: u64) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                let _ = entry.el.play();
            }
        });
    }

    fn pause(&self, handle: &str, _window_id: u64) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                let _ = entry.el.pause();
            }
        });
    }

    fn stop(&self, handle: &str, _window_id: u64) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                let _ = entry.el.pause();
                entry.el.set_current_time(0.0);
            }
        });
    }

    fn seek(&self, handle: &str, _window_id: u64, secs: f64) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                entry.el.set_current_time(secs);
            }
        });
    }

    fn set_volume(&self, handle: &str, _window_id: u64, volume: f32) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                entry.el.set_volume(volume.clamp(0.0, 1.0) as f64);
            }
        });
    }

    fn set_loop(&self, handle: &str, _window_id: u64, r#loop: bool) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow().get(handle) {
                entry.el.set_loop(r#loop);
            }
        });
    }

    fn close(&self, handle: &str, _window_id: u64) {
        VIDEOS.with(|cell| {
            if let Some(entry) = cell.borrow_mut().remove(handle) {
                // 必须先 pause 再摘 DOM：从文档移除 <video> 并不会停止播放，元素被 GC 前音频
                // 仍会继续出声（切页后“视频还在响”的直接原因）。
                let _ = entry.el.pause();
                // 清空 src 并 load()：进入 empty state，终止进行中的解码/网络请求，释放管线资源。
                let _ = entry.el.remove_attribute("src");
                entry.el.load();
                entry.el.remove();
                let _ = Url::revoke_object_url(&entry.object_url);
            }
        });
    }
}
