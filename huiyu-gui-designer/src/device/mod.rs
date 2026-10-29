//! 设备工作台底座：进程级共享状态 + 设备轮询线程。
//!
//! 设备表缓存走静态量、置原子脏标记，视图只读缓存、所有 adb 阻塞调用都发生在后台线程。
//! 一次性操作结果（pair/connect/install 等）的回投不再自造样板，改用框架并发投递原语
//! [`huiyu_gui::core::common::task`]（`task::spawn` 起线程、帧 tick `task::take_result` 取回）。

pub mod adb;
pub mod logcat;
pub mod pipeline;
pub mod screenshot;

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

/// 直接按行索引设定选中（点击设备行：Phase 6 交互，替代仅游标 prev/next）。
/// 越界收敛到最后一台；置脏让 UI 下一 tick 重排高亮。
pub fn set_selected(idx: usize) {
    let len = DEVICES.lock().map(|g| g.len()).unwrap_or(0);
    if len == 0 {
        return;
    }
    SELECTED.store(idx.min(len - 1), Ordering::Relaxed);
    DEVICES_DIRTY.store(true, Ordering::Relaxed);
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

/// 设备行项（Phase 6：设备列表由纯文本升级为可点击 `List` 的数据行）。
/// List 显示读 `value`（见 list.rs `display_value`），`serial` 供二级展示/调试，
/// `icon` 为选中游标图片路径（选中行 = 箭头图标，其余为空 → 模板 Image 空路径跳过绘制）。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct DeviceItem {
    pub value: String,
    pub serial: String,
    pub icon: String,
}

/// 设备表 → 行项列表（选中行带箭头图标游标，离线注明状态）。与 [`render_devices`] 同源，
/// 供绑定 `{{device_list}}` 的 List 渲染，点击回调回传行索引经 [`set_selected`] 落选。
pub fn device_rows(selected: usize) -> Vec<DeviceItem> {
    let Some(guard) = DEVICES.lock().ok() else {
        return Vec::new();
    };
    if guard.is_empty() {
        // 空态占位行：把配对/连接指引呈现为一行（点击对 len==0 的 set_selected 为无害 no-op）。
        return vec![DeviceItem {
            value: "暂无设备：USB 插线并允许调试，或走上方无线配对/连接\n（也可先启动模拟器，emulator-5554 会被自动列出）".to_string(),
            serial: String::new(),
            icon: String::new(),
        }];
    }
    guard
        .iter()
        .enumerate()
        .map(|(i, dev)| {
            let icon = if i == selected { "assets/image/arrow-right-2.png" } else { "" };
            let state = if dev.state == "device" {
                dev.kind().label().to_string()
            } else {
                format!("{}（{}）", dev.kind().label(), dev.state)
            };
            DeviceItem {
                value: format!("{:>2}. {} · {}\n     {}", i + 1, dev.display_name(), state, dev.serial),
                serial: dev.serial.clone(),
                icon: icon.to_string(),
            }
        })
        .collect()
}

/// 是否存在状态可用（state=="device"）的在线设备（供按钮 `enabled` 绑定）。
pub fn has_online_device() -> bool {
    DEVICES
        .lock()
        .map(|g| g.iter().any(|d| d.state == "device"))
        .unwrap_or(false)
}
