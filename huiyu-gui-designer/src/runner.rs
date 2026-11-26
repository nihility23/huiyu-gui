//! 运行配置镜像（进程级共享状态）。
//!
//! 由工作台设备页输入框 `@confirm` 回调镜像写入（crate 名 / 应用包名 / 屏幕方向）。
//! 空值 = 未设置，读取方可回退内置默认。
//!
//! 历史注记：本模块原含「执行器选择 + 桌面 cargo run 真实进程会话」链路，
//! 因调试视图从未接线（从未有任何调用方）已整体移除；如需复用请查阅 git 历史。

use std::sync::Mutex;

/// 运行配置默认 crate 名（与工作台 `DEFAULT_CRATE` 同值——工作台首帧 `on_create` 会镜像覆写）。
pub const DEFAULT_CRATE: &str = "huiyu-gui-example";
/// 运行配置默认应用包名（Android 安装/拉起用）。
pub const DEFAULT_PKG: &str = "com.huiyu.gui.example";

static CRATE_NAME: Mutex<String> = Mutex::new(String::new());
static APP_ID: Mutex<String> = Mutex::new(String::new());
static ORIENTATION: Mutex<String> = Mutex::new(String::new());

fn conf_set(slot: &Mutex<String>, value: &str) {
    // 手填清空 = 回落默认：直接存空串，由读取方兜底。
    if let Ok(mut g) = slot.lock() {
        *g = value.trim().to_string();
    }
}

/// 写入 crate 名（工作台回调镜像用）。
pub fn set_crate_name(value: &str) {
    conf_set(&CRATE_NAME, value);
}

/// 写入应用包名。
pub fn set_app_id(value: &str) {
    conf_set(&APP_ID, value);
}

/// 写入屏幕方向。
pub fn set_orientation(value: &str) {
    conf_set(&ORIENTATION, value);
}
