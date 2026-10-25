//! 设备工作台底座：进程级共享状态 + 设备轮询线程 + 后台任务回投。
//!
//! 状态全部走静态量（与 example/usb.rs 的「static 缓存 + 原子脏标记 + 帧 tick 取回」
//! 同法）：视图只读缓存、置标记，所有 adb 阻塞调用都发生在后台线程。

pub mod adb;
pub mod logcat;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use adb::DeviceInfo;

/// 当前生效的 adb 路径（手填优先，未手填时存自动探测结果）。
static ADB_PATH: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);
/// 最近一次设备表。
pub static DEVICES: Mutex<Vec<DeviceInfo>> = Mutex::new(Vec::new());
/// 设备表有新快照（tick 取回重建列表文本）。
static DEVICES_DIRTY: AtomicBool = AtomicBool::new(false);
/// 选中设备下标（▶ 游标，列表变短时 tick 侧自动收敛）。
pub static SELECTED: AtomicUsize = AtomicUsize::new(0);
/// 轮询线程只启动一次。
static POLL_STARTED: AtomicBool = AtomicBool::new(false);
/// 后台操作完成文案（pair/connect/install 等，tick 取回写状态栏）。
pub static PENDING_MSG: Mutex<Option<String>> = Mutex::new(None);

/// 取当前 adb 路径：优先手填/已解析缓存，为空则现场跑一次定位链并缓存。
pub fn adb_path() -> Option<PathBuf> {
    {
        let guard = ADB_PATH.lock().ok()?;
        if let Some(opt) = guard.as_ref() {
            return opt.clone();
        }
    }
    let found = adb::resolve_adb();
    if let Ok(mut guard) = ADB_PATH.lock() {
        *guard = Some(found.clone());
    }
    found
}

/// 手填 adb 路径（设置面板「应用」按钮）：传空串 = 清除手填重新自动探测。
pub fn set_adb_path_override(path: &str) {
    let parsed = if path.trim().is_empty() {
        None
    } else {
        Some(PathBuf::from(path.trim()))
    };
    if let Ok(mut guard) = ADB_PATH.lock() {
        *guard = Some(parsed);
    }
    DEVICES_DIRTY.store(true, Ordering::Relaxed);
}

/// adb 来源说明（状态栏文案：手填 / 自动探测 / 未找到）。
pub fn adb_status_text() -> String {
    match adb_path() {
        Some(p) => format!("adb: {}", p.display()),
        None => "未找到 adb：装 Android Platform-Tools 或在上方手填路径（也可设 ANDROID_HOME）".to_string(),
    }
}

/// 启动设备轮询（幂等）：2s 一次 `adb devices -l`，内容变化才置脏。
pub fn ensure_polling() {
    if POLL_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(|| loop {
        poll_once();
        thread::sleep(Duration::from_secs(2));
    });
}

/// 立即刷一次设备表（轮询体与「刷新」按钮共用；阻塞，仅限后台线程调用）。
pub fn poll_once() {
    let Some(adb) = adb_path() else { return };
    if let Ok(list) = adb::list_devices(&adb) {
        let changed = DEVICES.lock().map(|old| old.as_slice() != list.as_slice()).unwrap_or(true);
        if changed {
            if let Ok(mut guard) = DEVICES.lock() {
                *guard = list;
            }
            DEVICES_DIRTY.store(true, Ordering::Relaxed);
        }
    }
}

/// 取走「有新设备表」标记。
pub fn take_devices_dirty() -> bool {
    DEVICES_DIRTY.swap(false, Ordering::Relaxed)
}

/// 当前选中设备（越界自动收敛后返回）。
pub fn selected_device() -> Option<DeviceInfo> {
    let guard = DEVICES.lock().ok()?;
    if guard.is_empty() {
        return None;
    }
    let mut idx = SELECTED.load(Ordering::Relaxed) % guard.len();
    // 循环找第一台状态可用设备；全不可用则退回原游标。
    for _ in 0..guard.len() {
        let dev = &guard[idx];
        if dev.state == "device" {
            return Some(dev.clone());
        }
        idx = (idx + 1) % guard.len();
    }
    guard.get(SELECTED.load(Ordering::Relaxed) % guard.len()).cloned()
}

/// 选中设备强制收敛到可用（离线/不存在时归零）；调用方随后置 dirty 让 UI 反映。
pub fn clamp_selected() {
    let len = DEVICES.lock().map(|g| g.len()).unwrap_or(0);
    let cur = SELECTED.load(Ordering::Relaxed);
    if len == 0 {
        SELECTED.store(0, Ordering::Relaxed);
    } else if cur >= len {
        SELECTED.store(0, Ordering::Relaxed);
    }
}

/// 循环移动选中游标（`step` 为正负一跳）。
pub fn step_selected(step: isize) {
    let len = DEVICES.lock().map(|g| g.len()).unwrap_or(0);
    if len == 0 {
        return;
    }
    let cur = SELECTED.load(Ordering::Relaxed) as isize;
    SELECTED.store(((cur + step).rem_euclid(len as isize)) as usize, Ordering::Relaxed);
    DEVICES_DIRTY.store(true, Ordering::Relaxed);
}

/// 起后台线程跑一条 adb 流程，完成文案统一进 [`PENDING_MSG`]（tick 取回写状态栏）。
/// `desc` 会拼在文案前缀，多步骤操作在闭包内自行拼接完整结论。
pub fn run_in_bg<F>(f: F)
where
    F: FnOnce() -> String + Send + 'static,
{
    thread::spawn(move || {
        let msg = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .unwrap_or_else(|_| "后台任务 panic（详见控制台日志）".to_string());
        if let Ok(mut guard) = PENDING_MSG.lock() {
            *guard = Some(msg);
        }
    });
}

/// 取走一条待显示的操作结果文案。
pub fn take_pending_msg() -> Option<String> {
    PENDING_MSG.lock().ok().and_then(|mut g| g.take())
}

/// 设备清单渲染文本（`{{devices_text}}` 绑定；选中项前加 ▶，离线置灰措辞）。
pub fn render_devices(selected: usize) -> String {
    let Some(guard) = DEVICES.lock().ok() else {
        return "（设备表读取失败）".to_string();
    };
    if guard.is_empty() {
        return "暂无设备：USB 插线并允许调试，或走上方无线配对/连接\n（也可先启动模拟器，emulator-5554 会被自动列出）"
            .to_string();
    }
    let mut out = String::new();
    for (i, dev) in guard.iter().enumerate() {
        let cursor = if i == selected { "▶" } else { "  " };
        let state = if dev.state == "device" {
            dev.kind().label().to_string()
        } else {
            format!("{}({})", dev.kind().label(), dev.state)
        };
        out.push_str(&format!(
            "{cursor} {:>2}. {} · {state}\n      {}\n",
            i + 1,
            dev.display_name(),
            dev.serial
        ));
    }
    out.trim_end().to_string()
}
