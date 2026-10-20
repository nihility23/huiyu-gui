//! Web 平台能力实现（core::platform 槽的 web-sys 后端）
//!
//! `start()` 启动时注入到 [`huiyu_gui_core::platform`] 能力槽：
//! - [`WebClipboard`]：`navigator.clipboard`（async API，读经 `paste_async`
//!   回投；`write_text` 内部 spawn fire-and-forget）；
//! - [`WebPicker`]：优先 File System Access API（`showOpenFilePicker`），
//!   不支持时回退隐藏 `<input type="file">` + change 监听；
//!   选中的文件字节注册进 common 动态资源表，返回虚拟路径（`picked://名称`）。
//! - [`WebWebview`]：Html 组件的 iframe 叠加层（wasm 单线程直接操作 DOM，无需事件循环代理）。
//! - [`WebBrowser`]：Link 组件 href 跳转（按 target 语义同页导航或开新标签页）。
//!
//! 注：wasm 单线程世界 web-sys 对象均 `!Send`，配套 `BoxFuture` 在 wasm 下
//! 无 `Send` bound（见 core::platform 的 cfg 分裂）。

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use huiyu_gui_core::platform::{BoxFuture, BrowserOps, ClipboardOps, FilePickerOps, HtmlContent, WebviewOps};
use js_sys::{Array, ArrayBuffer, Object, Reflect, Uint8Array};
use wasm_bindgen::prelude::JsValue;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Event, HtmlIFrameElement, HtmlInputElement, Window};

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

/// Web 文件选择（打开模式）。
pub struct WebPicker;

impl FilePickerOps for WebPicker {
    fn pick_open(&self, _title: &str, filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        // filters 借用不能跨 await：拷 owned 移入 future
        let owned: Vec<(String, Vec<String>)> = filters
            .iter()
            .map(|(n, exts)| (n.to_string(), exts.iter().map(|e| e.to_string()).collect()))
            .collect();
        Box::pin(async move {
            let window = web_sys::window()?;
            if has_fs_access(&window) {
                pick_with_fs_access(&window, &owned).await
            } else {
                pick_with_input(&window, &owned).await
            }
        })
    }
}

/// 是否支持 File System Access API（Chrome/Edge 支持；Firefox/Safari 回退 input）。
fn has_fs_access(window: &Window) -> bool {
    Reflect::has(window.as_ref(), &JsValue::from_str("showOpenFilePicker")).unwrap_or(false)
}

/// File System Access 路径：showOpenFilePicker → [FileHandle] → getFile() → File。
async fn pick_with_fs_access(window: &Window, filters: &[(String, Vec<String>)]) -> Option<String> {
    let func_val = Reflect::get(window.as_ref(), &JsValue::from_str("showOpenFilePicker")).ok()?;
    let func: &js_sys::Function = func_val.dyn_ref()?;
    // 选项对象：{ multiple: false, types: [{ description, accept: [".png",...] }] }
    let opts = Object::new();
    let _ = Reflect::set(&opts, &"multiple".into(), &false.into());
    if !filters.is_empty() {
        let types = Array::new();
        for (name, exts) in filters {
            if exts.is_empty() {
                continue;
            }
            let t = Object::new();
            let _ = Reflect::set(&t, &"description".into(), &JsValue::from_str(name));
            let accept = Array::new();
            for e in exts {
                accept.push(&JsValue::from_str(&format!(".{}", e)));
            }
            let _ = Reflect::set(&t, &"accept".into(), &accept);
            types.push(&t);
        }
        let _ = Reflect::set(&opts, &"types".into(), &types);
    }
    let promise_val = func.call1(window.as_ref(), &opts).ok()?;
    // 用户取消抛 AbortError → Err → None
    let handles_val = JsFuture::from(promise_val.dyn_into::<js_sys::Promise>().ok()?).await.ok()?;
    let handles: &Array = handles_val.dyn_ref()?;
    let handle = handles.get(0);
    let get_file_val = Reflect::get(&handle, &"getFile".into()).ok()?;
    let get_file: &js_sys::Function = get_file_val.dyn_ref()?;
    let file_promise = get_file.call0(&handle).ok()?;
    let file_val = JsFuture::from(file_promise.dyn_into::<js_sys::Promise>().ok()?).await.ok()?;
    let file: &web_sys::File = file_val.dyn_ref()?;
    read_file_to_dynamic_asset(file).await
}

/// `<input type="file">` 回退：动态创建隐藏 input，change 事件经 oneshot 回传 File。
async fn pick_with_input(window: &Window, filters: &[(String, Vec<String>)]) -> Option<String> {
    let doc = window.document()?;
    let input: HtmlInputElement = doc.create_element("input").ok()?.dyn_into().ok()?;
    input.set_type("file");
    let accept = filters
        .iter()
        .flat_map(|(_, exts)| exts.iter())
        .map(|e| format!(".{}", e))
        .collect::<Vec<_>>()
        .join(",");
    if !accept.is_empty() {
        input.set_accept(&accept);
    }

    let (tx, rx) = tokio::sync::oneshot::channel::<web_sys::File>();
    let mut tx = Some(tx);
    let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |ev: Event| {
        let Some(el) = ev.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return };
        let Some(files) = el.files() else { return };
        if let Some(file) = files.get(0) {
            if let Some(s) = tx.take() {
                let _ = s.send(file);
            }
        }
    }) as Box<dyn FnMut(Event)>);
    input
        .add_event_listener_with_callback("change", closure.as_ref().unchecked_ref())
        .ok()?;
    // 挂到 body 保证 Firefox 等对游离元素 click() 的兼容性（视觉隐藏即可）
    input.set_hidden(true);
    if let Some(body) = doc.body() {
        let _ = body.append_child(&input);
    }
    input.click();

    let file = rx.await.ok()?;
    let _ = input.remove_event_listener_with_callback("change", closure.as_ref().unchecked_ref());
    drop(closure);
    let _ = input.remove();
    read_file_to_dynamic_asset(&file).await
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
    Some(huiyu_gui_common::asset::register_dynamic_asset(
        &format!("picked://{}", name),
        bytes,
    ))
}

/// 构造 Web 剪贴板/选择器/WebView/浏览器并注入 core 能力槽（`start()` 调用一次）。
pub fn install() {
    huiyu_gui_core::platform::set_clipboard_ops(Arc::new(WebClipboard));
    huiyu_gui_core::platform::set_file_picker_ops(Arc::new(WebPicker));
    huiyu_gui_core::platform::set_webview_ops(Arc::new(WebWebview));
    huiyu_gui_core::platform::set_browser_ops(Arc::new(WebBrowser));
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
