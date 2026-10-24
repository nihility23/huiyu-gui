//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/usb`）。
//! 演示**非 DSL 组件** [`Usb`]（core 内静态门面，v1 仅桌面内建 nusb 后端）：
//!
//! 1. 「重新枚举」一次性读取系统 USB 设备表（只读描述符，**不打开设备、不触发授权**），
//!    结果放静态缓存，视图只保存选中下标——避免把设备列表塞进视图字段；
//! 2. 「打开」占用**接口 0**（复合设备需按其接口表挑一个走 `usb_open_interface`）；
//!    失败原因（驱动未绑定 / 接口被系统类驱动占用 / id 已过期）统一经 `usb_error` 读取；
//! 3. 「端点读写演示」向 OUT 端点 `0x01` 写一小段字节、再从 IN 端点 `0x81` 读一次
//!    （800ms 超时）。端点地址因设备而异，这里只为演示 API 形状：设备固件不配合时，
//!    写失败或读超时都属正常，页面上照实标注；
//! 4. 读写在**后台线程**执行，结果经原子标记由帧 tick 回投（与 `ac/network` 的探测同法），
//!    不在 UI 消息循环里同步阻塞；
//! 5. 「热插拔监听」注册 core 的 2 秒轮询回调，事件先在回调里计数，再由帧 tick 取回并刷新清单；
//!    注册时已有的设备不算「刚插入」。
//!
//! Web / Android / iOS 未接入 USB 后端（WebUSB 需手势授权、Android 需 `UsbManager` JNI、
//! iOS 无通用 USB 主机 API），`usb_supported()` 为 false 时页面只给说明，不假装可用。

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 清单最多展开的设备条数（每台 2 行，过多会溢出卡片）
const MAX_LISTED: usize = 6;

/// 最近一次枚举结果（`reload` 写、回调按 `selected` 读；视图字段不持有设备表）
static DEVICES: Mutex<Vec<global_api::UsbDeviceInfo>> = Mutex::new(Vec::new());
/// 后台端点读写结果与完成标记（由帧 tick 取回）
static IO_RESULT: Mutex<Option<String>> = Mutex::new(None);
static IO_DONE: AtomicBool = AtomicBool::new(false);
/// 热插拔事件计数与最近一条文案（回调在 core 的轮询线程执行，不得触碰视图）
static HOTPLUG_COUNT: AtomicU32 = AtomicU32::new(0);
static HOTPLUG_LAST: Mutex<Option<String>> = Mutex::new(None);
/// 是否已注册热插拔监听（与门面侧的真实状态保持同步）
static WATCHING: AtomicBool = AtomicBool::new(false);

/// 按选中下标取设备快照（越界返回 `None`）
fn device_at(index: usize) -> Option<global_api::UsbDeviceInfo> {
    DEVICES.lock().ok().and_then(|g| g.get(index).cloned())
}

/// 设备清单文本：每台两行（标题 + id），选中项前加「▶」
fn render_devices(list: &[global_api::UsbDeviceInfo], selected: usize) -> String {
    if list.is_empty() {
        return "未发现 USB 设备（或枚举失败）；被系统类驱动占用的设备也会出现在列表里".to_string();
    }
    let mut out = String::new();
    for (i, device) in list.iter().take(MAX_LISTED).enumerate() {
        let cursor = if i == selected { "▶" } else { "  " };
        let state = if global_api::usb_is_open(&device.id) {
            "已打开"
        } else {
            "未打开"
        };
        let name = device
            .product
            .clone()
            .or_else(|| device.manufacturer.clone())
            .unwrap_or_else(|| device.class_label().to_string());
        out.push_str(&format!(
            "{} {:>2}. {} [{}] {} · 接口 {:?}\n      id {}\n",
            cursor,
            i + 1,
            name,
            state,
            device.vid_pid(),
            device.interfaces,
            device.id
        ));
    }
    if list.len() > MAX_LISTED {
        out.push_str(&format!(
            "…… 其余 {} 台未展开\n",
            list.len() - MAX_LISTED
        ));
    }
    out.trim_end().to_string()
}

/// USB 设备视图模型
#[view("ac/usb.ui")]
pub struct UsbView {
    /// 顶栏：设备总数（`{{count_text}}` 绑定）
    pub count_text: String,
    /// 概要卡：后端（`{{backend_text}}` 绑定）
    pub backend_text: String,
    /// 概要卡：已打开句柄数（`{{opened_text}}` 绑定）
    pub opened_text: String,
    /// 概要卡：热插拔监听状态（`{{watch_text}}` 绑定）
    pub watch_text: String,
    /// 设备清单（`{{devices_text}}` 绑定）
    pub devices_text: String,
    /// 选中设备详情（`{{selected_text}}` 绑定）
    pub selected_text: String,
    /// 端点读写结果（`{{io_text}}` 绑定）
    pub io_text: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 当前选中下标（0 起；切换按钮循环移动）
    pub selected: usize,
}

impl UsbView {
    /// 重新枚举并刷新全部文本（桌面端毫秒级；无后端时给出能力说明）。
    fn reload(&mut self) {
        if !global_api::usb_supported() {
            if let Ok(mut guard) = DEVICES.lock() {
                guard.clear();
            }
            self.count_text = "无枚举后端".to_string();
            self.backend_text = "不可用".to_string();
            self.opened_text = "—".to_string();
            self.watch_text = "不可用".to_string();
            self.selected_text = "（无设备）".to_string();
            self.devices_text =
                "当前平台没有 USB 后端：v1 仅桌面（Windows / macOS / Linux）内建 nusb；\nWeb / Android / iOS 未接入（WebUSB 需手势授权、Android 需 UsbManager JNI、iOS 无通用主机 API）"
                    .to_string();
            return;
        }

        let list = global_api::usb_list_devices();
        let opened = list
            .iter()
            .filter(|d| global_api::usb_is_open(&d.id))
            .count();
        self.count_text = format!("共 {} 台设备", list.len());
        self.backend_text = "桌面 nusb".to_string();
        self.opened_text = format!("{opened} 个");
        self.watch_text = if WATCHING.load(Ordering::Relaxed) {
            "监听中（2s）".to_string()
        } else {
            "未监听".to_string()
        };
        if self.selected >= list.len() {
            self.selected = 0;
        }
        self.devices_text = render_devices(&list, self.selected);
        if let Ok(mut guard) = DEVICES.lock() {
            *guard = list;
        }
        self.sync_selected();
    }

    /// 把当前选中设备写进详情文本（打开状态实时查门面，不缓存）
    fn sync_selected(&mut self) {
        let Some(device) = device_at(self.selected) else {
            self.selected_text = "（无设备，点「重新枚举」）".to_string();
            return;
        };
        let opened = if global_api::usb_is_open(&device.id) {
            "已打开"
        } else {
            "未打开"
        };
        self.selected_text = format!(
            "{} · {} · {} · {}\n序列号 {} · 总线 {} · 地址 {} · 设备类 0x{:02X}（{}）\n厂商 {} · 产品 {}",
            device.vid_pid(),
            device.class_label(),
            opened,
            if device.interfaces.is_empty() {
                "无接口".to_string()
            } else {
                format!("接口 {:?}", device.interfaces)
            },
            device.serial_number.as_deref().unwrap_or("—"),
            device.bus,
            device
                .device_address
                .map(|a| a.to_string())
                .unwrap_or_else(|| "—".to_string()),
            device.class_code,
            device.class_label(),
            device.manufacturer.as_deref().unwrap_or("—"),
            device.product.as_deref().unwrap_or("—"),
        );
    }

    /// 循环切换选中设备（`step` 可为负）
    fn step_selected(&mut self, step: i64) {
        let len = DEVICES.lock().map(|g| g.len()).unwrap_or(0);
        if len == 0 {
            self.selected_text = "（无设备）".to_string();
            self.status_label = "没有可切换的设备，先点「重新枚举」".to_string();
            return;
        }
        self.selected = ((self.selected as i64 + step).rem_euclid(len as i64)) as usize;
        self.devices_text = DEVICES
            .lock()
            .map(|g| render_devices(&g, self.selected))
            .unwrap_or_default();
        self.sync_selected();
        self.status_label = format!("已选中第 {} 台（共 {len} 台）", self.selected + 1);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl UsbView {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    /// 视图创建：进入即枚举一次并注册热插拔监听
    async fn on_create(&mut self) {
        debug!("[UsbView] View created");
        self.io_text = "未做端点读写（需先打开设备；0x01/0x81 只是演示地址，实际以描述符为准）"
            .to_string();
        if global_api::usb_supported() {
            let listener: global_api::UsbHotplugListener =
                Arc::new(|event: &global_api::UsbHotplugEvent| {
                    HOTPLUG_COUNT.fetch_add(1, Ordering::Relaxed);
                    let name = event
                        .device
                        .product
                        .clone()
                        .unwrap_or_else(|| event.device.vid_pid());
                    let text = format!(
                        "{} {}（{}）",
                        if event.connected { "插入" } else { "拔出" },
                        name,
                        event.device.id
                    );
                    if let Ok(mut guard) = HOTPLUG_LAST.lock() {
                        *guard = Some(text);
                    }
                });
            WATCHING.store(
                global_api::usb_set_hotplug_listener(Some(listener)),
                Ordering::Relaxed,
            );
        }
        self.reload();
        self.status_label = if global_api::usb_supported() {
            format!("进入即枚举：{}", self.count_text)
        } else {
            "当前平台没有 USB 后端（v1 仅桌面）".to_string()
        };
    }

    /// 视图销毁：停止热插拔监听（后台轮询线程随之中止）
    async fn on_destroy(&mut self) {
        debug!("[UsbView] View destroyed");
        if WATCHING.swap(false, Ordering::Relaxed) {
            global_api::usb_set_hotplug_listener(None);
        }
    }

    /// 「重新枚举」：只读描述符，不打开设备
    #[callback]
    async fn refresh_usb(&mut self) {
        debug!("[UsbView] refresh_usb");
        self.reload();
        self.status_label = if global_api::usb_supported() {
            format!("已重新枚举：{}", self.count_text)
        } else {
            "当前平台没有 USB 后端".to_string()
        };
    }

    #[callback]
    async fn select_prev(&mut self) {
        self.step_selected(-1);
    }

    #[callback]
    async fn select_next(&mut self) {
        self.step_selected(1);
    }

    /// 「打开」：占用接口 0（幂等；失败原因经 Usb::error 读取）
    #[callback]
    async fn open_selected(&mut self) {
        debug!("[UsbView] open_selected");
        let Some(device) = device_at(self.selected) else {
            self.status_label = "没有可打开的设备".to_string();
            return;
        };
        if global_api::usb_is_open(&device.id) {
            self.status_label = format!("{} 已经打开（重复打开是幂等的）", device.vid_pid());
        } else if global_api::usb_open(&device.id) {
            self.status_label = format!("已打开 {}（接口 0）", device.vid_pid());
        } else {
            self.status_label = format!(
                "打开失败：{}（Windows 需 WinUSB 驱动，Linux 需 udev 放行）",
                global_api::usb_error(&device.id).unwrap_or_else(|| "未知原因".to_string())
            );
        }
        self.reload();
    }

    /// 「关闭」：释放接口（重复关闭返回 false，不是错误）
    #[callback]
    async fn close_selected(&mut self) {
        debug!("[UsbView] close_selected");
        let Some(device) = device_at(self.selected) else {
            self.status_label = "没有可关闭的设备".to_string();
            return;
        };
        self.status_label = if global_api::usb_close(&device.id) {
            format!("已关闭 {}", device.vid_pid())
        } else {
            format!("{} 本来就未打开", device.vid_pid())
        };
        self.reload();
    }

    /// 「热插拔监听」：切换注册状态（回调在 core 的轮询线程，事件由帧 tick 取回）
    #[callback]
    async fn toggle_watch(&mut self) {
        debug!("[UsbView] toggle_watch");
        if !global_api::usb_supported() {
            self.status_label = "当前平台没有 USB 后端，无法监听热插拔".to_string();
            return;
        }
        if WATCHING.load(Ordering::Relaxed) {
            global_api::usb_set_hotplug_listener(None);
            WATCHING.store(false, Ordering::Relaxed);
            self.watch_text = "未监听".to_string();
            self.status_label = "已停止热插拔监听".to_string();
            return;
        }
        let listener: global_api::UsbHotplugListener =
            Arc::new(|event: &global_api::UsbHotplugEvent| {
                HOTPLUG_COUNT.fetch_add(1, Ordering::Relaxed);
                let name = event
                    .device
                    .product
                    .clone()
                    .unwrap_or_else(|| event.device.vid_pid());
                let text = format!(
                    "{} {}（{}）",
                    if event.connected { "插入" } else { "拔出" },
                    name,
                    event.device.id
                );
                if let Ok(mut guard) = HOTPLUG_LAST.lock() {
                    *guard = Some(text);
                }
            });
        if global_api::usb_set_hotplug_listener(Some(listener)) {
            WATCHING.store(true, Ordering::Relaxed);
            self.watch_text = "监听中（2s）".to_string();
            self.status_label = "热插拔监听已启动：注册前已插着的设备不算「刚插入」".to_string();
        } else {
            self.watch_text = "启动失败".to_string();
            self.status_label = "热插拔监听启动失败".to_string();
        }
    }

    /// 「端点读写演示」：后台线程写 0x01、读 0x81，结果经原子标记回投
    #[callback]
    async fn loopback_io(&mut self) {
        debug!("[UsbView] loopback_io");
        if !global_api::usb_supported() {
            self.io_text = "当前平台没有 USB 后端，无法做端点读写".to_string();
            self.status_label = "不支持端点读写".to_string();
            return;
        }
        let Some(device) = device_at(self.selected) else {
            self.status_label = "没有可读写的设备".to_string();
            return;
        };
        if !global_api::usb_is_open(&device.id) {
            self.io_text = "设备尚未打开：先点「打开」占用接口".to_string();
            self.status_label = "请先打开设备".to_string();
            return;
        }

        #[cfg(target_arch = "wasm32")]
        {
            let _ = device;
            self.io_text = "Web 端没有 USB 后端（WebUSB 需用户手势选设备，v1 未接入）".to_string();
            self.status_label = "Web 端不支持".to_string();
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            IO_DONE.store(false, Ordering::Relaxed);
            if let Ok(mut guard) = IO_RESULT.lock() {
                *guard = None;
            }
            self.io_text =
                "后台线程：先向 OUT 0x01 写 9 字节，再从 IN 0x81 读一次（800ms 超时）".to_string();
            self.status_label = "端点读写已启动（不阻塞 UI 消息循环）".to_string();
            let id = device.id.clone();
            std::thread::spawn(move || {
                let payload = b"HUIYU-USB";
                let written = global_api::usb_write(&id, 0x01, payload);
                let text = if !written {
                    format!(
                        "写入端点 0x01 失败：{}",
                        global_api::usb_error(&id).unwrap_or_else(|| "未知原因".to_string())
                    )
                } else {
                    match global_api::usb_read(&id, 0x81, 64, 800) {
                        None => format!(
                            "已写出 {} 字节；读取端点 0x81 失败：{}",
                            payload.len(),
                            global_api::usb_error(&id).unwrap_or_else(|| "未知原因".to_string())
                        ),
                        Some(data) if data.is_empty() => format!(
                            "已写出 {} 字节；800ms 内 0x81 无回包（超时属正常，需设备固件配合）",
                            payload.len()
                        ),
                        Some(data) => format!(
                            "已写出 {} 字节；0x81 读回 {} 字节：{:02X?}",
                            payload.len(),
                            data.len(),
                            data
                        ),
                    }
                };
                if let Ok(mut guard) = IO_RESULT.lock() {
                    *guard = Some(text);
                }
                IO_DONE.store(true, Ordering::Relaxed);
            });
        }
    }

    /// 逐帧轮询：只读原子标记，取回后台读写结果与热插拔事件（后者顺带刷新清单）
    #[callback]
    async fn on_frame_tick(&mut self) {
        if IO_DONE.swap(false, Ordering::Relaxed) {
            if let Some(text) = IO_RESULT.lock().ok().and_then(|mut g| g.take()) {
                self.io_text = text;
                self.status_label = "端点读写演示结束".to_string();
            }
        }
        let events = HOTPLUG_COUNT.swap(0, Ordering::Relaxed);
        if events > 0 {
            if let Some(text) = HOTPLUG_LAST.lock().ok().and_then(|g| g.clone()) {
                self.status_label = format!("收到 {events} 个热插拔事件，最近：{text}");
            }
            self.reload();
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn usb_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ac/usb").expect("view 'ac/usb' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "usb empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回
        assert!(!global_api::check_ui_is_window_root("ac/usb"));
        for cb in [
            "refresh_usb",
            "select_prev",
            "select_next",
            "open_selected",
            "close_selected",
            "toggle_watch",
            "loopback_io",
            "on_frame_tick",
        ] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        for field in [
            "count_text",
            "backend_text",
            "opened_text",
            "watch_text",
            "devices_text",
            "selected_text",
            "io_text",
            "status_label",
        ] {
            assert!(ui.contains(field), "missing binding {field}");
        }
    }
}
