//! Android 软键盘桥（IMESoftKeyboard → HuiyuIme Java 代理）。
//!
//! 链路闭环的两半：
//! - **弹/收（Rust → Java）**：core 在点击后把聚焦输入的键盘类型写入
//!   `Application::ime_mode`（0=无 1=单行 2=多行 3=数字 4=密码，见 app.rs 字段注释），
//!   winit 主线程 `about_to_wait` 轮询该原子信号，跃迁时调 [`apply_mode`] 经 JNI 调壳类
//!   `HuiyuIme.show/hide`（内部再 runOnUiThread，在 android.R.id.content 上懒建 1×1
//!   透明 EditText 代理并 requestFocus + showSoftInput）；
//! - **文本回传（Java → Rust）**：winit 0.30.13 的 Android 后端**不实现 InputConnection**
//!   （NDK AKeyEvent 无 unicode 访问器，NativeActivity 默认通道的 commitText 会退化成
//!   sendKeyEvent(keycode=UNKNOWN) 被丢弃），故 HuiyuIme 代理 EditText 交出自定义
//!   InputConnection，把 commit/preedit/删除/回车经 `nText` JNI 符号（本文件导出）回投
//!   `UiMessage::ImeText`，汇入 core 既有 handle_ime_commit/handle_ime_preedit/handle_key_event
//!   编辑链——与桌面 Ime::Commit 处理体同构。
//!
//! ⚠ 桥类 FQN `com.huiyu.gui.example.HuiyuIme` 是固定字面量（与 HuiyuActivity/HuiyuWebview
//!   同款约束）：`nText` 的 JNI 符号名由它派生，勿改 Java 类路径/类名，否则回传断链。
//! ⚠ 桥类经 Activity 的 ClassLoader.loadClass 获取：native 线程 FindClass 只认 boot
//!   classloader 找不到应用 dex 类，且本 .so 由 NativeActivity 直接 dlopen、无 JNI_OnLoad
//!   （同 `webview::bridge_class`，见 `android_platform::activity_class` 注释）。

use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::event::UiMessage;
use jni::objects::{JClass, JObject, JValue};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use std::sync::atomic::{AtomicUsize, Ordering};
use tracing::warn;

/// Java 桥类 FQN（点分形式，供 ClassLoader.loadClass；与 `nText` 导出符号
/// `Java_com_huiyu_gui_example_HuiyuIme_nText` 必须保持同一类）。
const BRIDGE_CLASS: &str = "com.huiyu.gui.example.HuiyuIme";

/// 桥类全局引用缓存（`NewGlobalRef` 产出的 jclass 原始指针；进程内不释放）。
/// 约每帧都会按 ime_mode 查询，避免每次都走 ClassLoader.loadClass。
static CLASS_SLOT: AtomicUsize = AtomicUsize::new(0);

/// 取（并缓存）Java 桥类 `HuiyuIme`。失败返回 None（壳缺该类 → 键盘能力整体不可用）。
fn bridge_class<'e>(env: &mut jni::JNIEnv<'e>, activity: &JObject<'_>) -> Option<JClass<'e>> {
    let cached = CLASS_SLOT.load(Ordering::SeqCst);
    if cached != 0 {
        // SAFETY: 本函数首次成功时 new_global_ref 产出、永不删除（全局引用不受 GC 移动影响）。
        return Some(unsafe { JClass::from(JObject::from_raw(cached as jni::sys::jobject)) });
    }
    // 一段「取 ClassLoader → loadClass」直链：任一步失败都得 None，避免深嵌套。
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
        if cls.is_null() {
            None
        } else {
            Some(cls)
        }
    })();
    if let Some(cls) = loaded {
        if let Ok(g) = env.new_global_ref(&cls) {
            // GlobalRef 无 into_raw：取原始指针后 forget，缓存随进程存活（同 install_activity）。
            let raw = g.as_obj().as_raw() as usize;
            std::mem::forget(g);
            CLASS_SLOT.store(raw, Ordering::SeqCst);
        }
        return Some(JClass::from(cls));
    }
    // 兜底：调用线程若由 Java 创建则 FindClass 可用。先清 loadClass 的挂起异常——
    // 未处理异常会让下一次 JNI 入口直接 abort（表现为闪退）。
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
    }
    env.find_class("com/huiyu/gui/example/HuiyuIme").ok()
}

/// 按 ime_mode 跃迁应用软键盘状态：0 → 收起；1..4 → 以对应 inputType 弹出。
///
/// 由 winit 主线程 `about_to_wait` 在检测到信号跃迁时调用。HuiyuIme 内部自切 UI 线程并
/// 吞掉「Activity 非前台/已销毁」等异常，此处只保证：任一失败分支都清挂起异常、绝不 panic
/// （本线程后续还要继续 JNI 调用，挂起异常会在下一次 JNI 入口触发 ART abort）。
pub(crate) fn apply_mode(mode: u8) {
    let Some((vm, activity)) = crate::android_platform::android_context() else {
        warn!("android_ime: 无 Activity 上下文，丢弃键盘跃迁 mode={mode}");
        return;
    };
    let Ok(mut env) = vm.attach_current_thread() else {
        warn!("android_ime: JNI attach 失败，丢弃键盘跃迁 mode={mode}");
        return;
    };
    let Some(class) = bridge_class(&mut env, &activity) else {
        // 模板未升级的旧壳缺 HuiyuIme 类：首次告警可见，键盘不弹（文本也无回传）。
        warn!("android_ime: 取 HuiyuIme 桥类失败（壳工程缺该类？），丢弃跃迁 mode={mode}");
        return;
    };
    let r = if mode == 0 {
        env.call_static_method(
            &class,
            "hide",
            "(Landroid/app/Activity;)V",
            &[JValue::Object(&activity).into()],
        )
    } else {
        env.call_static_method(
            &class,
            "show",
            "(Landroid/app/Activity;I)V",
            &[JValue::Object(&activity).into(), JValue::Int(mode as i32).into()],
        )
    };
    if env.exception_check().unwrap_or(false) {
        env.exception_clear().ok();
        warn!("android_ime: 桥调用 show/hide 失败（见 logcat HuiyuIme 相关堆栈）");
    } else if let Err(e) = r {
        warn!("android_ime: 桥调用 show/hide JNI 出错：{e}");
    }
}

/// 壳 `HuiyuIme` `nText` 的 JNI 导出：把 InputConnection 回调回投 UI 消息循环
/// （`kind` 语义见 `UiMessage::ImeText` 注释；Java 侧已吞 UnsatisfiedLinkError，
/// .so 与本符号版本不匹配时仅丢输入不崩进程）。
///
/// # Safety
/// JNI 约定：由 VM 在 Activity UI 线程调用，env/text 为 VM 提供的合法引用（text 可为 null）。
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_huiyu_gui_example_HuiyuIme_nText(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    kind: jint,
    text: jstring,
) {
    // FFI 边界（extern "system"）绝不 panic：字符串读取失败按空串处理，通道断开静默丢弃。
    // SAFETY: `text` 是 VM 传入的合法 jstring（可为 null），env 由 VM 提供。
    let js = unsafe { JObject::from_raw(text) };
    let s = if js.is_null() {
        String::new()
    } else {
        let jstr: jni::objects::JString = js.into();
        env.get_string(&jstr).map(|s| s.into()).unwrap_or_default()
    };
    if let Some(sender) = Application::get_ui_sender() {
        let _ = sender.send(UiMessage::ImeText { kind, text: s });
    }
}
