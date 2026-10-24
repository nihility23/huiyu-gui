//! USB 设备接入门面（非 DSL 组件，v1 仅桌面）
//!
//! 与 [`Camera`](crate::component::widget::camera::Camera) /
//! [`Microphone`](crate::component::widget::microphone::Microphone) /
//! [`Network`](crate::component::widget::network::Network) 同款「非 DSL 组件」形态：
//! 没有 widget 实例、不参与布局与绘制，只有一组**静态方法**按逻辑 `id` 管理已打开的句柄；
//! 视图侧把结果格式化后写进普通 `Label` 的 `{{字段}}` 绑定即可（见 `ac/usb.ui` 示例）。
//!
//! ## 平台矩阵（v1 = 简单落地）
//! - **桌面（Windows / macOS / Linux）**：core 内建 [`nusb`] 后端（`sys-usb` feature 门控）。
//!   Windows 走 WinUSB、macOS 走 IOKit、Linux 走 usbfs，全 Rust、无 C/FFI；
//! - **Web / Android / iOS**：**不做**（WebUSB 只能用户手势选设备、Android 需 `UsbManager` JNI、
//!   iOS 无通用 USB 主机 API），由 `huiyu-gui-platform-*` 按需注入
//!   [`UsbOps`](crate::platform::UsbOps) 能力槽；未注入时 [`Usb::supported`] 恒 `false`。
//!
//! ## 语义（与采集类组件的关键差异）
//! USB 是「命令 + 请求/响应」而不是持续采流：**不设常驻采集线程**，读写由调用方在回调里发起。
//! [`Usb::read`] / [`Usb::write`] 是**阻塞调用**（读受 `timeout_ms` 约束，写依赖系统/设备完成），
//! 不要在 UI 消息循环线程里同步等待——放到后台线程后经帧回调 / 原子标记把结果取回（示例页即此法）。
//!
//! ## 平台前置条件（必须写进部署文档，否则打开必然失败）
//! - **Windows**：目标设备（或接口）必须绑定 **WinUSB** 驱动——设备固件写 WCID / MS OS 描述符，
//!   或用 Zadig 手工安装；被系统类驱动（HID / 大容量存储 / 串口）占用的接口无法直接 claim。
//! - **Linux**：`/dev/bus/usb/...` 需可写（udev 规则放行非 root）。
//! - **macOS**：沙箱应用需 `com.apple.security.device.usb` 授权；带内核驱动的设备不可访问。
//!
//! ## 明确不做（v1 边界）
//! 驱动安装、内核驱动解绑/替换、CDC-ACM 之上的串口协议解析、固件升级、断线自动重连。

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

/// 是否存在内建（core 内）的 USB 后端：仅桌面三目标且开启 `sys-usb`。
#[cfg(all(
    feature = "sys-usb",
    any(windows, target_os = "macos", target_os = "linux")
))]
const BUILTIN_USB: bool = true;
#[cfg(not(all(
    feature = "sys-usb",
    any(windows, target_os = "macos", target_os = "linux")
)))]
const BUILTIN_USB: bool = false;

/// 一台 USB 设备的摘要信息（[`Usb::list_devices`] 的返回项）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsbDeviceInfo {
    /// 门面内部句柄键（**不透明**）：`Usb::open` / `Usb::close` / 读写都以它为准。
    /// 有序列号时为 `vid:pid:序列号`（跨插拔稳定），否则为 `vid:pid:总线#地址`。
    pub id: String,
    /// 厂商 ID（`idVendor`）。
    pub vendor_id: u16,
    /// 产品 ID（`idProduct`）。
    pub product_id: u16,
    /// 序列号（设备描述符未提供或系统未缓存时为 `None`）。
    pub serial_number: Option<String>,
    /// 厂商字符串（Windows 不缓存，通常为 `None`）。
    pub manufacturer: Option<String>,
    /// 产品字符串（同上）。
    pub product: Option<String>,
    /// 总线/主机控制器标识（Linux 为总线号，Windows/macOS 为控制器标识）。
    pub bus: String,
    /// 设备在总线内的地址（`bDeviceAddress` 语义，取不到为 `None`）。
    pub device_address: Option<u8>,
    /// 设备类（`bDeviceClass`；`0x00` 表示按接口分别声明）。
    pub class_code: u8,
    /// 设备子类（`bDeviceSubClass`）。
    pub subclass_code: u8,
    /// 设备协议（`bDeviceProtocol`）。
    pub protocol_code: u8,
    /// 该设备的接口号清单（复合设备可挑一个传给 [`Usb::open_interface`]）。
    pub interfaces: Vec<u8>,
}

impl UsbDeviceInfo {
    /// `vid:pid` 短串（如 `046d:c52b`），便于日志与 UI 展示。
    pub fn vid_pid(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.product_id)
    }

    /// 设备类的可读名称（仅覆盖常见类，其余给「其他」）。
    pub fn class_label(&self) -> &'static str {
        match self.class_code {
            0x00 => "按接口声明",
            0x01 => "音频",
            0x02 => "CDC 通信",
            0x03 => "人机接口 HID",
            0x07 => "打印机",
            0x08 => "大容量存储",
            0x09 => "集线器",
            0x0a => "CDC 数据",
            0x0b => "智能卡",
            0x0e => "视频",
            0x0f => "个人健康",
            0xdc => "诊断",
            0xe0 => "无线控制器",
            0xef => "复合设备",
            0xfe => "应用专用",
            0xff => "厂商自定义",
            _ => "其他",
        }
    }
}

/// 热插拔事件（回调在后台轮询线程执行，**不得阻塞**）。
#[derive(Clone, Debug)]
pub struct UsbHotplugEvent {
    /// `true` = 插入，`false` = 拔出。
    pub connected: bool,
    /// 相关设备摘要（拔出时是最后一次枚举到的快照）。
    pub device: UsbDeviceInfo,
}

/// 热插拔回调类型。
pub type UsbHotplugListener = std::sync::Arc<dyn Fn(&UsbHotplugEvent) + Send + Sync + 'static>;

/// 句柄级错误表：打开/读写失败时记录最后一条原因（`Usb::error` 读取）。
static ERRORS: Lazy<Mutex<HashMap<String, String>>> = Lazy::new(|| Mutex::new(HashMap::new()));

fn set_error(id: &str, message: impl Into<String>) {
    if let Ok(mut guard) = ERRORS.lock() {
        guard.insert(id.to_string(), message.into());
    }
}

fn clear_error(id: &str) {
    if let Ok(mut guard) = ERRORS.lock() {
        guard.remove(id);
    }
}

/// USB 设备接入门面（非 DSL 组件，全部为静态方法）。
pub struct Usb;

impl Usb {
    /// 当前平台是否具备 USB 后端：桌面取决于 `sys-usb`，其余端取决于能力槽是否注入。
    pub fn supported() -> bool {
        BUILTIN_USB || crate::platform::usb_ops_available()
    }

    /// 枚举系统上的 USB 设备（只读描述符，**不打开设备、不触发授权**）。
    ///
    /// 桌面端一次性读取系统设备表（毫秒级）。无后端或枚举失败时返回空表。
    pub fn list_devices() -> Vec<UsbDeviceInfo> {
        if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            return native::list();
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            return Vec::new();
        }
        crate::platform::usb_list_devices()
    }

    /// 打开设备并占用**接口 0**（多数单接口设备够用）。
    ///
    /// 成功返回 `true` 并清除该 `id` 的历史错误；失败返回 `false`，
    /// 原因经 [`Usb::error`] 读取（找不到设备、驱动未绑定、接口被占用等）。
    /// 对已打开的 `id` 重复调用是幂等的（直接返回 `true`）。
    pub fn open(id: &str) -> bool {
        Self::open_interface(id, 0)
    }

    /// 打开设备并占用指定接口号（复合设备用 [`UsbDeviceInfo::interfaces`] 里的一项）。
    pub fn open_interface(id: &str, interface: u8) -> bool {
        let result = if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            {
                native::open(id, interface)
            }
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            {
                Err("当前构建未启用 USB 后端".to_string())
            }
        } else {
            crate::platform::usb_open(id, interface)
        };
        match result {
            Ok(()) => {
                clear_error(id);
                true
            }
            Err(message) => {
                set_error(id, message);
                false
            }
        }
    }

    /// 关闭句柄并释放接口（不阻塞；重复关闭返回 `false`）。
    pub fn close(id: &str) -> bool {
        let closed = if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            {
                native::close(id)
            }
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            {
                false
            }
        } else {
            crate::platform::usb_close(id)
        };
        if closed {
            clear_error(id);
        }
        closed
    }

    /// 指定 `id` 是否处于打开状态。
    pub fn is_open(id: &str) -> bool {
        if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            {
                return native::is_open(id);
            }
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            {
                return false;
            }
        }
        crate::platform::usb_is_open(id)
    }

    /// 最近一次失败原因（成功打开/关闭会清除）。
    pub fn error(id: &str) -> Option<String> {
        ERRORS.lock().ok().and_then(|g| g.get(id).cloned())
    }

    /// 从 IN 端点读一次数据（**阻塞**，最长 `timeout_ms`）。
    ///
    /// `endpoint` 是完整端点地址（IN 端点 bit7 必须为 1，如 `0x81`）；端点类型（bulk / interrupt）
    /// 由接口描述符自动判定。返回 `None` = 调用失败（原因见 [`Usb::error`]）；
    /// 返回 `Some(空 Vec)` = **超时且无数据**（不是错误，轮询读取时可据此继续）。
    ///
    /// 每次调用临时打开端点、建一个传输缓冲，适合低频「命令 + 应答」；高频收包请自己起
    /// 后台线程循环读取并把结果经 sink/原子标记回投，不要逐帧调本函数。
    pub fn read(id: &str, endpoint: u8, max_len: usize, timeout_ms: u32) -> Option<Vec<u8>> {
        let result = if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            {
                native::read(id, endpoint, max_len, timeout_ms)
            }
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            {
                Err("当前构建未启用 USB 后端".to_string())
            }
        } else {
            crate::platform::usb_read(id, endpoint, max_len, timeout_ms)
        };
        match result {
            Ok(data) => Some(data),
            Err(message) => {
                set_error(id, message);
                None
            }
        }
    }

    /// 向 OUT 端点写一次数据（**阻塞**直到完成或系统报错）。
    ///
    /// `endpoint` bit7 必须为 0（如 `0x01`）。返回是否全部发出；失败原因见 [`Usb::error`]。
    pub fn write(id: &str, endpoint: u8, data: &[u8]) -> bool {
        let result = if BUILTIN_USB {
            #[cfg(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            ))]
            {
                native::write(id, endpoint, data)
            }
            #[cfg(not(all(
                feature = "sys-usb",
                any(windows, target_os = "macos", target_os = "linux")
            )))]
            {
                Err("当前构建未启用 USB 后端".to_string())
            }
        } else {
            crate::platform::usb_write(id, endpoint, data)
        };
        match result {
            Ok(()) => true,
            Err(message) => {
                set_error(id, message);
                false
            }
        }
    }

    /// 注册热插拔回调（`None` = 停止监听）。返回是否成功启动/停止。
    ///
    /// 桌面端用**本框架自己的轮询线程**（2 秒一轮，比较设备 id 集合），不依赖 nusb 的 hotplug
    /// 特性；回调在后台线程执行，不得阻塞。Web / Android / iOS 无后端时恒 `false`。
    /// 注册时已有的设备**不会**被当作「刚插入」回调，只有之后的变化才触发。
    pub fn set_hotplug_listener(listener: Option<UsbHotplugListener>) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = listener;
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            watch::set_listener(listener)
        }
    }
}

// -----------------------------------------------------------------------------
// 热插拔轮询（原生；无后端时直接拒绝）
// -----------------------------------------------------------------------------

#[cfg(not(target_arch = "wasm32"))]
mod watch {
    use super::{Usb, UsbDeviceInfo, UsbHotplugEvent, UsbHotplugListener};
    use once_cell::sync::Lazy;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    struct Watcher {
        stop: Arc<AtomicBool>,
    }

    static WATCHER: Lazy<Mutex<Option<Watcher>>> = Lazy::new(|| Mutex::new(None));

    pub(super) fn set_listener(listener: Option<UsbHotplugListener>) -> bool {
        // 先停旧监听（重复注册以最后一次为准）
        if let Ok(mut guard) = WATCHER.lock() {
            if let Some(old) = guard.take() {
                old.stop.store(true, Ordering::SeqCst);
            }
        }
        let Some(listener) = listener else {
            return true;
        };
        if !Usb::supported() {
            return false;
        }
        // 注册时刻的设备表作为基线：之后才发事件，避免一注册就把现存设备当“刚插入”
        let mut last: HashMap<String, UsbDeviceInfo> = Usb::list_devices()
            .into_iter()
            .map(|d| (d.id.clone(), d))
            .collect();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("usb-hotplug".to_string())
            .spawn(move || {
                while !thread_stop.load(Ordering::SeqCst) {
                    // 分段睡眠：停止指令最多滞后 500ms
                    for _ in 0..4 {
                        if thread_stop.load(Ordering::SeqCst) {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(500));
                    }
                    let now: HashMap<String, UsbDeviceInfo> = Usb::list_devices()
                        .into_iter()
                        .map(|d| (d.id.clone(), d))
                        .collect();
                    for (id, device) in now.iter() {
                        if !last.contains_key(id) {
                            listener(&UsbHotplugEvent {
                                connected: true,
                                device: device.clone(),
                            });
                        }
                    }
                    for (id, device) in last.iter() {
                        if !now.contains_key(id) {
                            listener(&UsbHotplugEvent {
                                connected: false,
                                device: device.clone(),
                            });
                        }
                    }
                    last = now;
                }
            })
            .is_ok();
        if !spawned {
            return false;
        }
        if let Ok(mut guard) = WATCHER.lock() {
            *guard = Some(Watcher { stop });
        }
        true
    }
}

// -----------------------------------------------------------------------------
// 桌面内建后端（nusb）：枚举 / 打开 / 读写
// -----------------------------------------------------------------------------

#[cfg(all(
    feature = "sys-usb",
    any(windows, target_os = "macos", target_os = "linux")
))]
mod native {
    use super::UsbDeviceInfo;
    use nusb::MaybeFuture;
    use nusb::descriptors::TransferType;
    use nusb::transfer::{Bulk, BulkOrInterrupt, EndpointType, In, Interrupt, Out};
    use once_cell::sync::Lazy;
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::sync::Mutex;
    use std::time::Duration;

    /// 端点传输类型（描述符里只关心这两种）。
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind {
        Bulk,
        Interrupt,
    }

    /// 打开中的设备：`Device` 只为保活（drop 即释放），实际读写经 `Interface` 克隆。
    struct Handle {
        _device: nusb::Device,
        interface: nusb::Interface,
        kinds: HashMap<u8, Kind>,
    }

    static HANDLES: Lazy<Mutex<HashMap<String, Handle>>> = Lazy::new(|| Mutex::new(HashMap::new()));

    /// 句柄键：有序列号时跨插拔稳定，否则退化为「总线#地址」。
    fn device_key(info: &nusb::DeviceInfo) -> String {
        match info.serial_number() {
            Some(serial) if !serial.is_empty() => format!(
                "{:04x}:{:04x}:{}",
                info.vendor_id(),
                info.product_id(),
                serial
            ),
            _ => format!(
                "{:04x}:{:04x}:{}#{}",
                info.vendor_id(),
                info.product_id(),
                info.bus_id(),
                info.device_address()
            ),
        }
    }

    pub(super) fn list() -> Vec<UsbDeviceInfo> {
        let Ok(devices) = nusb::list_devices().wait() else {
            tracing::warn!("[Usb] nusb::list_devices 失败，返回空表");
            return Vec::new();
        };
        devices
            .map(|info| UsbDeviceInfo {
                id: device_key(&info),
                vendor_id: info.vendor_id(),
                product_id: info.product_id(),
                serial_number: info.serial_number().map(str::to_string),
                manufacturer: info.manufacturer_string().map(str::to_string),
                product: info.product_string().map(str::to_string),
                bus: info.bus_id().to_string(),
                device_address: Some(info.device_address()),
                class_code: info.class(),
                subclass_code: info.subclass(),
                protocol_code: info.protocol(),
                interfaces: info.interfaces().map(|i| i.interface_number()).collect(),
            })
            .collect()
    }

    pub(super) fn open(id: &str, interface: u8) -> Result<(), String> {
        // 幂等：已打开直接成功（重复点「打开」不应报错）
        if HANDLES.lock().map(|g| g.contains_key(id)).unwrap_or(false) {
            return Ok(());
        }
        let info = nusb::list_devices()
            .wait()
            .map_err(|e| format!("USB 枚举失败：{e}"))?
            .find(|d| device_key(d) == id)
            .ok_or_else(|| format!("未找到设备 '{id}'（可能已拔出，或 id 已过期，请重新枚举）"))?;
        let device = info.open().wait().map_err(|e| {
            format!("打开设备失败：{e}（Windows 需先为该设备/接口绑定 WinUSB 驱动）")
        })?;
        // macOS：厂商类设备可能不会被系统自动配置，主动补一次配置
        #[cfg(target_os = "macos")]
        if device.active_configuration().is_err() {
            let _ = device.set_configuration(1).wait();
        }
        let interface_handle = device
            .claim_interface(interface)
            .wait()
            .map_err(|e| format!("占用接口 {interface} 失败：{e}（可能已被系统类驱动占用）"))?;
        // 记录端点类型：bulk/interrupt 由描述符决定，读写时按地址查表
        let mut kinds = HashMap::new();
        if let Some(desc) = interface_handle.descriptor() {
            for endpoint in desc.endpoints() {
                let kind = match endpoint.transfer_type() {
                    TransferType::Bulk => Kind::Bulk,
                    TransferType::Interrupt => Kind::Interrupt,
                    // 控制传输走 default control pipe，等时传输不在 v1 范围
                    _ => continue,
                };
                kinds.insert(endpoint.address(), kind);
            }
        }
        let mut guard = HANDLES
            .lock()
            .map_err(|_| "USB 句柄表锁中毒".to_string())?;
        guard.insert(
            id.to_string(),
            Handle {
                _device: device,
                interface: interface_handle,
                kinds,
            },
        );
        Ok(())
    }

    pub(super) fn close(id: &str) -> bool {
        HANDLES
            .lock()
            .map(|mut guard| guard.remove(id).is_some())
            .unwrap_or(false)
    }

    pub(super) fn is_open(id: &str) -> bool {
        HANDLES.lock().map(|g| g.contains_key(id)).unwrap_or(false)
    }

    /// 取出接口克隆与端点类型（锁内只拷贝，传输在锁外做）。
    fn endpoint_parts(id: &str, endpoint: u8) -> Result<(nusb::Interface, Kind), String> {
        let guard = HANDLES
            .lock()
            .map_err(|_| "USB 句柄表锁中毒".to_string())?;
        let handle = guard
            .get(id)
            .ok_or_else(|| format!("设备 '{id}' 尚未打开（先调用 Usb::open）"))?;
        let kind = *handle
            .kinds
            .get(&endpoint)
            .ok_or_else(|| format!("接口上没有端点 0x{endpoint:02X}（可读接口描述符确认地址）"))?;
        Ok((handle.interface.clone(), kind))
    }

    pub(super) fn read(
        id: &str,
        endpoint: u8,
        max_len: usize,
        timeout_ms: u32,
    ) -> Result<Vec<u8>, String> {
        if endpoint & 0x80 == 0 {
            return Err(format!(
                "端点 0x{endpoint:02X} 不是 IN 端点（bit7 必须为 1，读用 0x81 这类地址）"
            ));
        }
        let (interface, kind) = endpoint_parts(id, endpoint)?;
        let timeout = (timeout_ms > 0).then(|| Duration::from_millis(u64::from(timeout_ms)));
        let len = max_len.max(1);
        match kind {
            Kind::Bulk => read_endpoint::<Bulk>(&interface, endpoint, len, timeout),
            Kind::Interrupt => read_endpoint::<Interrupt>(&interface, endpoint, len, timeout),
        }
    }

    pub(super) fn write(id: &str, endpoint: u8, data: &[u8]) -> Result<(), String> {
        if endpoint & 0x80 != 0 {
            return Err(format!(
                "端点 0x{endpoint:02X} 不是 OUT 端点（bit7 必须为 0，写用 0x01 这类地址）"
            ));
        }
        let (interface, kind) = endpoint_parts(id, endpoint)?;
        match kind {
            Kind::Bulk => write_endpoint::<Bulk>(&interface, endpoint, data),
            Kind::Interrupt => write_endpoint::<Interrupt>(&interface, endpoint, data),
        }
    }

    /// 单次 IN 传输：临时端点 + 1 个传输缓冲（低频命令应答场景足够）。
    fn read_endpoint<T: EndpointType + BulkOrInterrupt>(
        interface: &nusb::Interface,
        address: u8,
        len: usize,
        timeout: Option<Duration>,
    ) -> Result<Vec<u8>, String> {
        let endpoint = interface
            .endpoint::<T, In>(address)
            .map_err(|e| format!("打开 IN 端点 0x{address:02X} 失败：{e}"))?;
        let mut reader = endpoint.reader(len).with_num_transfers(1);
        if let Some(timeout) = timeout {
            reader = reader.with_read_timeout(timeout);
        }
        let mut buf = vec![0u8; len];
        match reader.read(&mut buf) {
            // 超时无数据 = 合法空结果（轮询语义），不当作错误
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                Ok(Vec::new())
            }
            Err(e) => Err(format!("读取端点 0x{address:02X} 失败：{e}")),
            Ok(0) => Ok(Vec::new()),
            Ok(n) => {
                buf.truncate(n);
                Ok(buf)
            }
        }
    }

    /// 单次 OUT 传输：写入并 flush（阻塞到传输完成）。
    fn write_endpoint<T: EndpointType + BulkOrInterrupt>(
        interface: &nusb::Interface,
        address: u8,
        data: &[u8],
    ) -> Result<(), String> {
        let endpoint = interface
            .endpoint::<T, Out>(address)
            .map_err(|e| format!("打开 OUT 端点 0x{address:02X} 失败：{e}"))?;
        let mut writer = endpoint.writer(data.len().max(1)).with_num_transfers(1);
        writer
            .write_all(data)
            .map_err(|e| format!("写入端点 0x{address:02X} 失败：{e}"))?;
        writer
            .flush()
            .map_err(|e| format!("提交端点 0x{address:02X} 传输失败：{e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 类名映射（纯函数，不依赖设备）。
    #[test]
    fn class_label_covers_common_classes() {
        let mut info = UsbDeviceInfo {
            id: "0000:0000:test".to_string(),
            vendor_id: 0x046d,
            product_id: 0xc52b,
            serial_number: None,
            manufacturer: None,
            product: None,
            bus: "0".to_string(),
            device_address: None,
            class_code: 0x03,
            subclass_code: 0,
            protocol_code: 0,
            interfaces: vec![0],
        };
        assert_eq!(info.class_label(), "人机接口 HID");
        assert_eq!(info.vid_pid(), "046d:c52b");
        info.class_code = 0xff;
        assert_eq!(info.class_label(), "厂商自定义");
    }

    /// 打开不存在的 id：必须返回 false 并留下可读错误，而不是 panic。
    #[test]
    fn open_unknown_device_reports_error() {
        if !Usb::supported() {
            return;
        }
        let id = "0000:0000:no-such-usb-device";
        assert!(!Usb::open(id));
        let error = Usb::error(id).unwrap_or_default();
        assert!(!error.is_empty(), "失败必须给出原因");
        assert!(!Usb::is_open(id));
    }
}
