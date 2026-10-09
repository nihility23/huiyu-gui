//! Web(WASM) 入口。
//!
//! 由 `wasm-pack build --target web` 编成 `.wasm` + JS 绑定；页面实例化模块时
//! `#[wasm_bindgen(start)]` 自动执行 [`main`]。职责仅剩两步：
//! 1. 注入编译期内嵌资源（字体/图片，见 `crate::assets`）——浏览器既无文件系统也无系统字体；
//! 2. 装配应用后调用平台 backend 的 [`huiyu_gui_platform_web::start`]，由其内部经
//!    `EventLoop::spawn_app` 非阻塞地驱动 winit 事件循环（panic hook 均在 start 内）。
//!
//! 注：事件循环接缝（原 core `Application::run`/`exec`）已拆出到 `huiyu-gui-platform-web`。

use huiyu_gui_core::app::app::Application;
use wasm_bindgen::prelude::*;

/// Web 启动点：`#[wasm_bindgen(start)]` 使模块实例化时自动调用。
///
/// `start()` 为同步非阻塞：tokio_with_wasm 无自有 Runtime，直接适配 JS 事件循环，
/// 后台任务经 `spawn_local` 在微任务队列永久存活，函数返回后控制权即交回浏览器。
#[wasm_bindgen(start)]
pub fn main() {
    crate::assets::install_embedded_assets();

    let app = Application::new();
    crate::configure(app);

    huiyu_gui_platform_web::start();
}
