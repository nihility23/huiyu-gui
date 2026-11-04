//! Android 运行期（dangerous）权限桥。
//!
//! Android 的 `CAMERA` / `RECORD_AUDIO` 等危险权限必须**运行期弹框授予**，系统只在 Java 侧
//! 维护授权状态，故这里经 JNI 调 `Context.checkSelfPermission` 查询、经壳 Activity 的静态桥
//! `requestRuntimePermissions` 弹框。`NativeActivity` 不会把 `onRequestPermissionsResult`
//! 转发到 native，结果只能靠**轮询** `checkSelfPermission` 确认（与原先 `android_camera.rs`
//! 内联实现同源，现抽出供摄像头/麦克风共用）。
//!
//! 由 `android_platform::install()` 注入 core 的
//! [`PermissionOps`](huiyu_gui_core::platform::PermissionOps) 槽：麦克风采集线程（core 内建
//! cpal，运行在 `mic-*` 线程）在开流前调 `platform::ensure_permission("android.permission.RECORD_AUDIO", stop)`。
//! 30s 轮询发生在采集线程内，UI 消息循环不受影响。

#[cfg(feature = "sys-camera")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "sys-camera")]
use std::time::{Duration, Instant};

use huiyu_gui_core::platform::PermissionOps;
use jni::objects::JValue;

use crate::android_platform::{activity_class, android_context};

/// `PackageManager.PERMISSION_GRANTED`
const PERMISSION_GRANTED: i32 = 0;

/// 注入 core 权限槽的实现（零大小，真正的状态在系统侧）。
pub struct AndroidPermissions;

impl PermissionOps for AndroidPermissions {
    fn is_granted(&self, permission: &str) -> bool {
        is_granted(permission)
    }

    fn request(&self, permission: &str) -> Result<(), String> {
        request(permission)
    }
}

/// `Context.checkSelfPermission(String)` → int（0=GRANTED）。线程安全，可从采集线程直调。
pub(crate) fn is_granted(permission: &str) -> bool {
    let Some((vm, activity)) = android_context() else { return false };
    let Ok(mut env) = vm.attach_current_thread() else { return false };
    let Ok(name) = env.new_string(permission) else { return false };
    matches!(
        env.call_method(
            &activity,
            "checkSelfPermission",
            "(Ljava/lang/String;)I",
            &[JValue::Object(&name).into()]
        )
        .and_then(|v| v.i()),
        Ok(v) if v == PERMISSION_GRANTED
    )
}

/// 发起系统授权弹窗：`Activity.requestPermissions` 只能在主线程调（内部 FragmentManager
/// `commitNow`），故经壳 Activity 的静态桥 `runOnUiThread` 投递（见 HuiyuActivity.java）。
/// 权限名由本侧传入，Java 桥不硬编码，同一入口可申请任意 dangerous 权限。
pub(crate) fn request(permission: &str) -> Result<(), String> {
    let (vm, activity) = android_context().ok_or("未取得 Activity 上下文")?;
    let mut env = vm.attach_current_thread().map_err(|e| format!("附加 JNI 线程失败：{e}"))?;
    // 取 Activity 的运行时类（而非字符串类名）：采集线程是 native 线程，
    // FindClass 只认 boot classloader，找不到应用壳类（详见 android_platform::activity_class）。
    let class = activity_class(&mut env, &activity).ok_or("取 Activity 运行时类失败")?;
    let name = env.new_string(permission).map_err(|e| e.to_string())?;
    let array = env
        .new_object_array(1, "java/lang/String", &name)
        .map_err(|e| e.to_string())?;
    let r = env.call_static_method(
        class,
        "requestRuntimePermissions",
        "(Landroid/app/Activity;[Ljava/lang/String;)V",
        &[
            JValue::Object(&activity).into(),
            JValue::Object(&array).into(),
        ],
    );
    match r {
        Ok(_) => {
            // Java 桥内部已 try/catch，正常不会有挂起异常；留着兜底（如壳类缺失）
            if env.exception_check().unwrap_or(true) {
                env.exception_clear().ok();
                return Err(format!("系统拒绝弹出 {permission} 授权框（Activity 可能不在前台）"));
            }
            Ok(())
        }
        Err(e) => {
            env.exception_clear().ok();
            Err(format!("申请 {permission} 权限失败：{e}"))
        }
    }
}

/// 确保已授予 `permission`：已授予直接返回；否则弹窗并**轮询等待**（上限 30s）。
/// 全程在调用线程内（摄像头/麦克风的采集线程），`stop` 置位则立即放弃。
/// 返回 `Err((_, false))` 表示「真失败」（需报终态），`Err((_, true))` 表示「用户已取消」（静默）。
// 唯一调用方是 android_camera.rs（相机授权）；关掉 sys-camera 后不再有引用，
// 用同一开关门控，避免 dead_code 警告。
#[cfg(feature = "sys-camera")]
pub(crate) fn ensure(permission: &str, stop: &AtomicBool) -> Result<(), (String, bool)> {
    if is_granted(permission) {
        return Ok(());
    }
    request(permission).map_err(|e| (e, false))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        if stop.load(Ordering::SeqCst) {
            return Err(("已取消".to_string(), true));
        }
        if is_granted(permission) {
            tracing::debug!("[AndroidPermissions] '{permission}' 已授予");
            return Ok(());
        }
    }
    Err((format!("权限 {permission} 未授予（授权框超时或被拒）"), false))
}
