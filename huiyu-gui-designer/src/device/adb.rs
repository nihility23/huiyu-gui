//! adb 可执行定位与命令封装（设备工作台的地基层）。
//!
//! 全部子进程调用均为**阻塞式**（`Command::output`），只允许在后台线程经
//! [`crate::device::run_in_bg`] / [`crate::device::logcat`] 调度，绝不在 UI 回调里直调
//! （约定同 example/usb.rs「不在 UI 消息循环里同步阻塞」）。
//!
//! 定位链与打包脚本 build_android.ps1 的已验证逻辑对齐：
//! 手填覆盖 > `ANDROID_HOME` / `ANDROID_SDK_ROOT` > `%LOCALAPPDATA%\Android\Sdk`
//! > 各盘符根 `X:\Android\Sdk`（Windows）/ `$HOME/Android/Sdk`（类 Unix）。

use std::path::PathBuf;
use std::process::Command;

/// 设备种类（按序列号形态判定，与 adb 传输层一一对应）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    /// USB 物理设备（常规序列号）
    Usb,
    /// 本地模拟器（`emulator-5554` 系）
    Emulator,
    /// 无线调试（mDNS 句柄 `adb-<serial>-<hash>._adb-tls-connect._tcp` 或 `ip:port`）
    Wireless,
    /// 离线/未授权等异常状态载体
    Offline,
}

impl DeviceKind {
    /// UI 展示标签。
    pub fn label(self) -> &'static str {
        match self {
            DeviceKind::Usb => "USB",
            DeviceKind::Emulator => "模拟器",
            DeviceKind::Wireless => "无线",
            DeviceKind::Offline => "离线",
        }
    }

    /// 按序列号与状态判定种类。`state` 非 `device`（offline/unauthorized 等）一律归 `Offline`，
    /// 后续操作按钮据此置灰。
    pub fn of(serial: &str, state: &str) -> DeviceKind {
        if state != "device" {
            return DeviceKind::Offline;
        }
        if serial.starts_with("emulator-") {
            DeviceKind::Emulator
        } else if serial.contains("_adb-tls-connect") || serial.contains(":") {
            DeviceKind::Wireless
        } else {
            DeviceKind::Usb
        }
    }
}

/// `adb devices -l` 单行解析结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    /// adb 序列号（`-s` 目标句柄，原样回传即可寻址）
    pub serial: String,
    /// 状态原文：device / offline / unauthorized / ...
    pub state: String,
    /// `model:` 字段（如 `PLA110`，可能缺失）
    pub model: Option<String>,
    /// `product:` 字段（可能缺失）
    pub product: Option<String>,
}

impl DeviceInfo {
    /// 设备种类（由序列号形态 + 状态派生）。
    pub fn kind(&self) -> DeviceKind {
        DeviceKind::of(&self.serial, &self.state)
    }

    /// 展示名：model 优先，退 product，再退序列号前缀。
    pub fn display_name(&self) -> String {
        self.model
            .clone()
            .or_else(|| self.product.clone())
            .unwrap_or_else(|| self.serial.chars().take(16).collect())
    }
}

/// 探测 adb 可执行文件路径（定位链见模块注释）；找不到返回 `None`，由 UI 给指引文案。
pub fn resolve_adb() -> Option<PathBuf> {
    // 候选 SDK 根（顺序即优先级）。
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT", "HUIYU_ANDROID_SDK"] {
        if let Some(p) = std::env::var_os(var).map(PathBuf::from) {
            roots.push(p);
        }
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            roots.push(PathBuf::from(local).join("Android").join("Sdk"));
        }
        // 各盘符根 X:\Android\Sdk（用户常把 SDK 放数据盘；不存在的盘符 exists() 快速为 false）。
        for drive in b'A'..=b'Z' {
            roots.push(PathBuf::from(format!(
                "{}:\\Android\\Sdk",
                (drive as char).to_ascii_uppercase()
            )));
        }
    }
    #[cfg(unix)]
    {
        if let Some(home) = std::env::var_os("HOME") {
            roots.push(PathBuf::from(home).join("Android").join("Sdk"));
        }
        roots.push(PathBuf::from("/opt/android-sdk"));
    }

    let exe = if cfg!(windows) { "adb.exe" } else { "adb" };
    roots
        .into_iter()
        .map(|r| r.join("platform-tools").join(exe))
        .find(|p| p.is_file())
}

/// 跑一条 adb 子命令并合并捕获 stdout+stderr（`adb_args` 不含 adb 自身）。
/// Err 只表示「拉不起来进程」；命令本身的失败文本以 Ok 原文返回，由调用方判词。
pub fn capture<I, S>(adb: &PathBuf, args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let out = Command::new(adb)
        .args(args)
        .output()
        .map_err(|e| format!("启动 adb 失败：{e}"))?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    if !err.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&err);
    }
    Ok(text)
}

/// `adb devices -l` → 设备表。首行 `List of devices attached` 跳过；
/// 每行 `<serial> <state> [key:value ...]`，model/product 从 key:value 段提取。
pub fn list_devices(adb: &PathBuf) -> Result<Vec<DeviceInfo>, String> {
    let text = capture(adb, ["devices", "-l"])?;
    Ok(parse_devices(&text))
}

/// 解析 `adb devices -l` 输出文本（拆纯函数便于单测）。
pub fn parse_devices(text: &str) -> Vec<DeviceInfo> {
    let mut devices = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches(['\r']);
        let mut it = line.split_whitespace();
        let (Some(serial), Some(state)) = (it.next(), it.next()) else { continue };
        if serial == "List" || state == "devices" {
            continue; // 表头 "List of devices attached"
        }
        if state == "offline" || state == "unauthorized" || state == "no" {
            // "no permissions"（两词）等异常行：serial 有效、状态归 offline。
            devices.push(DeviceInfo {
                serial: serial.to_string(),
                state: "offline".to_string(),
                model: None,
                product: None,
            });
            continue;
        }
        let mut model = None;
        let mut product = None;
        for kv in it {
            if let Some(v) = kv.strip_prefix("model:") {
                model = Some(v.to_string());
            } else if let Some(v) = kv.strip_prefix("product:") {
                product = Some(v.to_string());
            }
        }
        devices.push(DeviceInfo {
            serial: serial.to_string(),
            state: state.to_string(),
            model,
            product,
        });
    }
    devices
}

/// 无线配对：`adb pair <ip:port> <code>`。成功文本以 `Successfully paired` 开头。
pub fn pair(adb: &PathBuf, addr: &str, code: &str) -> Result<String, String> {
    capture(adb, ["pair", addr, code])
}

/// 无线/网络连接：`adb connect <ip:port 或 设备名>`。
pub fn connect(adb: &PathBuf, addr: &str) -> Result<String, String> {
    capture(adb, ["connect", addr])
}

/// 断开连接：`adb disconnect <addr>`。
#[allow(dead_code)]
pub fn disconnect(adb: &PathBuf, addr: &str) -> Result<String, String> {
    capture(adb, ["disconnect", addr])
}

/// 安装 APK（`install -r`，保留数据覆盖安装）。
pub fn install(adb: &PathBuf, serial: &str, apk: &std::path::Path) -> Result<String, String> {
    capture(adb, ["-s", serial, "install", "-r", &apk.to_string_lossy()])
}

/// 卸载包名。
pub fn uninstall(adb: &PathBuf, serial: &str, pkg: &str) -> Result<String, String> {
    capture(adb, ["-s", serial, "uninstall", pkg])
}

/// 强制停止应用。
pub fn force_stop(adb: &PathBuf, serial: &str, pkg: &str) -> Result<String, String> {
    capture(
        adb,
        ["-s", serial, "shell", "am", "force-stop", pkg],
    )
}

/// monkey 拉起应用主 Activity（比 am start 稳：不用手填启动组件名）。
pub fn launch(adb: &PathBuf, serial: &str, pkg: &str) -> Result<String, String> {
    capture(
        adb,
        ["-s", serial, "shell", "monkey", "-p", pkg, "1"],
    )
}

/// 截屏为 PNG 字节：`exec-out screencap -p`（exec-out 不带行尾转换，字节安全）。
pub fn screencap(adb: &PathBuf, serial: &str) -> Result<Vec<u8>, String> {
    let out = Command::new(adb)
        .args(["-s", serial, "exec-out", "screencap", "-p"])
        .output()
        .map_err(|e| format!("启动 adb 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "screencap 失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    if out.stdout.len() < 8 || &out.stdout[1..4] != b"PNG" {
        return Err("screencap 输出不是 PNG（设备可能不支持 exec-out）".to_string());
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_header_and_three_kind_lines() {
        let text = "List of devices attached\r\n\
                    3B6F6KE61QHX49X0 device product:PLA110 model:PLA110 device:OP5FAA transport_id:3\r\n\
                    emulator-5554 device product:raven model:Pixel_6_Pro device:raven transport_id:1\r\n\
                    adb-3B6F6KE61QHX49X0-UfQdjQ._adb-tls-connect._tcp device product:PLA110 model:PLA110 device:OP5FAA transport_id:4\r\n\
                    ZZZ123 offline transport_id:5\r\n";
        let list = parse_devices(text);
        assert_eq!(list.len(), 4);
        assert_eq!(list[0].kind(), DeviceKind::Usb);
        assert_eq!(list[0].model.as_deref(), Some("PLA110"));
        assert_eq!(list[1].kind(), DeviceKind::Emulator);
        assert_eq!(list[2].kind(), DeviceKind::Wireless);
        assert_eq!(list[3].kind(), DeviceKind::Offline);
    }

    #[test]
    fn parse_ip_port_is_wireless() {
        let list = parse_devices("192.168.2.18:35241 device product:x model:y\n");
        assert_eq!(list[0].kind(), DeviceKind::Wireless);
    }

    #[test]
    fn parse_offline_no_permissions_line() {
        // 「no permissions」是两词状态，serial 仍有效，整体归 Offline。
        let list = parse_devices("1234567890ABCDEF no permissions (udev rules missing)\n");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].kind(), DeviceKind::Offline);
    }
}
