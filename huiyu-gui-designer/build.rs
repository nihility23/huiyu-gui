//! 设计器构建脚本：**仅**在 Windows/MSVC 下把同目录 `app.manifest`（Per-Monitor V2 DPI 感知）
//! 嵌入可执行文件。
//!
//! 设计器是纯桌面 bin，资源走运行期 `FsAssetProvider`，不需要 example 那套编译期资源内嵌，
//! 但**仍然需要 DPI 清单**：Windows 上若 exe 未声明 PerMonitorV2，系统只按主屏 DPI 位图缩放，
//! 多屏不同缩放（主屏 200% + 扩展屏 100%）下把窗口拖到另一块屏时 OS 不派发 WM_DPICHANGED，
//! winit 拿到的 scale_factor 恒为主屏值，据此渲染的界面在 100% 屏上被放大约 2 倍且永不重排
//! （即「拖到扩展屏后按钮变得很大」）。
//!
//! DPI 清单烘焙与自定义 cfg 登记均归框架构建 crate（`huiyu_gui_build::embed_windows_dpi_manifest`
//! / `register_embedded_asset_cfg`，与 example 及 `rust-template/build.rs` 同源），设计器不再自造 bespoke 子集——避免手抄漂移。
//! 后者只是把 `app_main!` 用到的 `cfg(hygui_embedded_assets)` 登记进 check-cfg：`app_main!` 在**本 crate**展开，
//! cfg 登记不跨 crate 继承，缺这一行就每次构建吃一条 `unexpected_cfgs` 警告（advice §11）。
//! `huiyu-gui-build` 经本 crate `[build-dependencies]` 引入（仓内路径依赖，仅 std、零外部依赖）。

fn main() {
    huiyu_gui_build::embed_windows_dpi_manifest();
    huiyu_gui_build::register_embedded_asset_cfg();
}
