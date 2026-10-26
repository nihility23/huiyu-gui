# Usb USB 设备接入

## 概述

USB 设备（Usb）是**按平台分叉后端的 USB 设备门面**：枚举系统设备表、按句柄打开/关闭设备、在 bulk / interrupt 端点上做一次读写。它与 [Camera](camera.md) / [Microphone](microphone.md) / [Network](network.md) 同属「非 DSL 组件」——没有 widget 实例、不参与布局与绘制，只提供一组静态方法。

v1 是**简单落地**：只做桌面三平台，Web / Android / iOS 不接入。

| 平台 | 后端 | 说明 |
|------|------|------|
| 桌面（Windows / macOS / Linux） | core 内建 [`nusb`](https://docs.rs/nusb)（`sys-usb` feature，默认开启） | Windows 走 WinUSB、macOS 走 IOKit、Linux 走 usbfs；全 Rust、无 C/FFI |
| Web | 未接入 | WebUSB 只能由用户手势选设备，且需 HTTPS 安全上下文；当前 `usb_supported()` 恒 `false` |
| Android | 未接入 | 需 `UsbManager` + JNI + 设备授权弹窗，v1 不做 |
| iOS | 未接入 | 无通用 USB 主机 API，v1 不做 |

::: warning Usb 不是 DSL 组件
`Usb` 标签不会被 `create_widget` 解析——它是**纯静态 API 门面**，在 Rust 回调中命令式调用；DSL 侧用普通 `Label` 承接结果即可（示例页 `ac/usb`）。
:::

Web / Android / iOS 由 `huiyu-gui-platform-*` 按需注入能力槽 `platform::UsbOps`（`platform::set_usb_ops`）；未注入时 `usb_supported()` 为 `false`，枚举返回空表、打开必然失败。能力槽保留是为了将来接 WebUSB / Android，而不是当前可用。

## 代码演示

DSL 侧只需要普通文本承接与几个按钮：

```qml
VLayout {
    Label { text: {{devices_text}} font-size: 13px color: #606266 width: match_parent height: wrap_content multiline: true }
    Button { text: "重新枚举" @click: "refresh_usb" }
    Button { text: "打开" @click: "open_selected" }
    Button { text: "端点读写演示" @click: "loopback_io" }
}
```

Rust 回调侧（经 `global_api` 门面）：

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn refresh_usb(&mut self) {
    if !global_api::usb_supported() {
        self.devices_text = "当前平台没有 USB 后端（v1 仅桌面）".to_string();
        return;
    }
    // 只读描述符，不打开设备、不触发授权
    let devices = global_api::usb_list_devices();
    self.devices_text = devices
        .iter()
        .map(|d| {
            format!(
                "{} {} · {} · 接口 {:?} · id {}",
                d.vid_pid(),
                d.product.as_deref().unwrap_or("（无产品名）"),
                d.class_label(),
                d.interfaces,
                d.id
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
}

#[callback]
async fn open_selected(&mut self) {
    let Some(device) = global_api::usb_list_devices().into_iter().next() else { return };
    // 单接口设备用 usb_open（占用接口 0）；复合设备用 usb_open_interface(id, n)
    if !global_api::usb_open(&device.id) {
        // 失败原因统一从门面读取（驱动未绑定 / 接口被占用 / id 已过期）
        self.status = global_api::usb_error(&device.id).unwrap_or_else(|| "未知原因".to_string());
    }
}

#[callback]
async fn loopback_io(&mut self) {
    let Some(device) = global_api::usb_list_devices().into_iter().next() else { return };
    if !global_api::usb_is_open(&device.id) {
        self.io_text = "先打开设备".to_string();
        return;
    }
    // 读写在后台线程跑：read 最长阻塞 timeout_ms，写阻塞到完成
    let id = device.id.clone();
    std::thread::spawn(move || {
        let ok = global_api::usb_write(&id, 0x01, b"HUIYU-USB");
        let data = global_api::usb_read(&id, 0x81, 64, 800);
        tracing::info!("write={ok} read={data:?}");
    });
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/usb.ui` + `view/usb.rs`（启动中心「USB 设备」页：枚举 / 选中切换 / 打开关闭 / 热插拔监听 / 后台端点读写）。

## Usb API（global_api 门面函数）

| 函数 | 说明 |
|------|------|
| `usb_supported() -> bool` | 当前平台是否具备 USB 后端（桌面看 `sys-usb`，其余端看能力槽是否注入） |
| `usb_list_devices() -> Vec<UsbDeviceInfo>` | 枚举系统 USB 设备（只读描述符，不打开设备）；无后端或枚举失败返回空表 |
| `usb_open(id) -> bool` | 打开设备并占用**接口 0**；失败原因经 `usb_error` 读取；重复打开幂等 |
| `usb_open_interface(id, interface) -> bool` | 打开设备并占用指定接口（复合设备用） |
| `usb_close(id) -> bool` | 关闭句柄并释放接口；重复关闭返回 `false` |
| `usb_is_open(id) -> bool` | 句柄是否处于打开状态 |
| `usb_error(id) -> Option<String>` | 最近一次失败原因（成功打开/关闭会清除） |
| `usb_read(id, endpoint, max_len, timeout_ms) -> Option<Vec<u8>>` | 从 IN 端点读一次（**阻塞**）：`None` = 失败，`Some(空表)` = 超时无数据 |
| `usb_write(id, endpoint, data) -> bool` | 向 OUT 端点写一次（**阻塞**到完成或报错） |
| `usb_set_hotplug_listener(Option<UsbHotplugListener>) -> bool` | 注册/停止热插拔回调（桌面为 2 秒轮询；无后端恒 `false`） |

## 数据结构

`UsbDeviceInfo`（一台设备）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `String` | 门面内部句柄键（**不透明**）：有序列号为 `vid:pid:序列号`，否则为 `vid:pid:总线#地址` |
| `vendor_id` / `product_id` | `u16` | `idVendor` / `idProduct` |
| `serial_number` | `Option<String>` | 序列号（描述符未提供或系统未缓存时为 `None`） |
| `manufacturer` / `product` | `Option<String>` | 厂商 / 产品字符串（**Windows 不缓存，通常为 `None`**） |
| `bus` | `String` | 总线 / 主机控制器标识（Linux 为总线号，Windows/macOS 为控制器标识） |
| `device_address` | `Option<u8>` | 设备在总线内的地址 |
| `class_code` / `subclass_code` / `protocol_code` | `u8` | 设备描述符中的类 / 子类 / 协议；`class_code = 0x00` 表示按接口分别声明 |
| `interfaces` | `Vec<u8>` | 接口号清单（复合设备可挑一个传给 `usb_open_interface`） |

另提供 `vid_pid()`（`046d:c52b` 短串）与 `class_label()`（常见类的中文名，如「人机接口 HID」「大容量存储」「厂商自定义」）。

`UsbHotplugEvent`：`connected: bool`（`true` 插入 / `false` 拔出）+ `device: UsbDeviceInfo`（拔出时为最后一次枚举到的快照）。

`UsbHotplugListener = Arc<dyn Fn(&UsbHotplugEvent) + Send + Sync>`：热插拔回调，**运行在后台轮询线程**。

## 端点读写语义

- **端点地址是完整地址**：IN 端点 bit7 必须为 1（如 `0x81`），OUT 端点 bit7 必须为 0（如 `0x01`）；写反会被门面直接拒绝并给出可读错误。
- **传输类型由接口描述符判定**：只支持 bulk 与 interrupt 两类；控制传输走默认管道、等时传输不在 v1 范围（枚举时直接跳过，读写时报「接口上没有端点」）。
- **`usb_read` 的三种结果**：`None` = 调用失败（句柄未打开 / 端点不存在 / 系统报错）；`Some(空表)` = 到 `timeout_ms` 仍无数据（**轮询语义，不是错误**）；`Some(数据)` = 读到的字节。
- **`usb_write` 阻塞到系统确认完成**，返回是否全部发出；bulk 端点无应答是设备侧行为，不看返回值的「业务含义」。
- 每次调用临时打开端点、建一个传输缓冲，适合低频「命令 + 应答」；**高频收包请自己起后台线程循环读取**，把结果经 sink / 原子标记回投，不要逐帧调 `usb_read`。

::: tip 不要在 UI 消息循环里同步等待
`usb_read` 最长阻塞 `timeout_ms`、`usb_write` 阻塞到完成。示例页把读写放进后台线程，结果经原子标记由 `FrameAnimation` 的帧回调取回（与 `ac/network` 的探测同法）。
:::

## 热插拔监听

`usb_set_hotplug_listener(Some(Arc::new(|event| { ... })))` 注册后：

- 桌面端用**框架自己的轮询线程**（2 秒一轮，比较设备 `id` 集合），不依赖 nusb 的 hotplug 特性；
- **注册时已插着的设备不算「刚插入」**，只有之后的变化才回调（基线快照）；
- 重复注册以**最后一次**为准，传 `None` 停止监听（停止最多滞后 500ms）；
- 回调在后台线程执行，**不得阻塞**，也不要再调 `Usb::*`（会与轮询线程互相等待）。

## 平台前置条件

打开设备失败大多是系统侧前置条件没满足，不是框架问题：

| 平台 | 前置条件 |
|------|----------|
| Windows | 目标设备（或接口）必须绑定 **WinUSB** 驱动：设备固件写 WCID / MS OS 描述符，或用 Zadig 手工安装；被系统类驱动（HID / 大容量存储 / 串口）占用的接口**无法直接 claim** |
| Linux | `/dev/bus/usb/...` 需可写（udev 规则放行非 root，常见发行版默认只有 root 可写） |
| macOS | 沙箱应用需 `com.apple.security.device.usb` 授权；带内核驱动的设备不可访问 |

## 平台差异与已知取舍

- **仅桌面**：WebUSB 需要用户手势授权且不能后台枚举、Android 需要 `UsbManager` JNI 与运行时授权、iOS 没有通用 USB 主机 API——三者当前均未接入，`usb_supported()` 为 `false` 时页面只给说明，不假装可用。
- **不做驱动安装 / 内核驱动解绑 / CDC-ACM 之上的串口协议解析 / 固件升级 / 断线自动重连**：这些都需要平台特权或设备协议知识，不属于 v1 边界。
- **`id` 的不稳定性**：无序列号的设备在重新插拔后 `vid:pid:总线#地址` 可能变化，旧 `id` 上的句柄需重新枚举后再打开。
- **Windows 的字符串描述符**：系统不缓存厂商 / 产品字符串，`manufacturer` / `product` 通常为 `None`；需要名字时按 `vid_pid` 自行维护映射表。
- **端点地址因设备而异**：示例页的 `0x01` / `0x81` 只是演示形状，真实设备必须以接口描述符为准（`UsbDeviceInfo::interfaces` 只给接口号，端点表需从设备文档获取）。
- **macOS 的配置兜底**：厂商类设备可能不会被系统自动配置，`open` 时若发现无活动配置会主动 `set_configuration(1)`。

## 注意

- **打开是幂等的**：对已打开的 `id` 重复调用 `usb_open` 直接返回 `true`，不会重复占用接口。
- **失败原因统一走 `usb_error`**：`usb_open` / `usb_read` / `usb_write` 只返回布尔 / `Option`，具体文案（「打开设备失败：…（Windows 需先为该设备/接口绑定 WinUSB 驱动）」）由门面记录，成功打开 / 关闭时清除。
- **句柄与接口是进程级共享状态**：同一 `id` 关闭后，所有视图对该 `id` 的读写都会立即失效；关闭前请确认没有后台线程还在用。
- **枚举不触发授权**：`usb_list_devices` 只读系统设备表，不会弹出任何权限提示；真正的权限/占用问题在 `usb_open` 时暴露。
- **无后端时一切为假**：`usb_supported()` 为 `false` 时，`usb_list_devices` 返回空表、`usb_open` 失败、`usb_set_hotplug_listener` 返回 `false`，不会 panic。

## 相关组件

- [Camera 摄像头采集](camera.md)
- [Microphone 麦克风采集](microphone.md)
- [Network 网卡与网络状态](network.md)
- [Label 文本标签](label.md)
- [Permissions 运行期权限](permissions.md)
