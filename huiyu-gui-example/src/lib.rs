//! Huiyu GUI 示例库：桌面 / Web(WASM) / Android 三端共享的应用装配。
//!
//! [`view`] 模块内含各 `#[view]` 视图——宏在编译期把对应 `.ui` 内容内嵌并经注册表登记，
//! 因此三端产物都不依赖运行期的 `.ui` 文件系统。三端入口由门面 `huiyu_gui::app_main!`
//! 一次性生成（见文件末尾）：启动页、装配函数 [`configure`] 与桌面日志均作为宏参数串接；
//! 图片等二进制资源由打包时 `build.rs` 扫描 `assets/` 自动内嵌（**Web 的字体除外**：改随产物
//! 分发由宿主页预取，避开 19MB 内嵌带来的 wasm 体积瓶颈），应用侧无需再声明。
//! 展开后分平台入口仅为：桌面 bin 调 [`desktop_main`]（宏生成）、wasm 模块实例化自动执行
//! `#[wasm_bindgen(start)]` 入口、Android 导出 `android_main`。

pub mod view;

/// **临时**：M23·G8 真机补测的场景探针（环境变量缺席时零行为变化，测完整块删除）。
///
/// 仅非 wasm 目标：Web 侧既无 OS 输入合成问题（另有 wasm A/B 脚本），也没有可起的线程。
#[cfg(not(target_arch = "wasm32"))]
pub mod g8_probe;

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::theme::{light_theme, register_theme, set_theme_by_type, Color, ThemeType};

/// 配置浅色主题、注册示例 "rose" 主题（三端共用；启动页已上提为 `app_main!` 参数）。
///
/// 示例界面均为浅色设计，切到浅色主题避免 Input/Select/TextArea/滚动条沿用默认深灰
/// 而呈现近黑。"rose" 演示【Rust 侧扩展自定义主题】：以浅色为基准改几处关键色后按名注册，
/// 运行时可用 `set_theme_by_name("rose")` 切换（见 launcher 视图的主题按钮）。
fn configure(_app: &mut Application) {
    // 全局默认窗口图标（标题栏 / 任务栏）：此后凡 DSL 未声明 icon 的窗口都沿用此图标。
    Application::set_default_window_icon("assets/image/huiyu图标_深空蓝_透明底.png");

    // M22·B 通道自定义组件注册（应用装配期、启动页解析前，一次注册全局可达）：
    // Gauge 工厂 + 属性元数据声明（后者供 catalog 第二来源/设计器目录），见 view/custom_component.rs。
    view::custom_component::register();

    // **临时**（M23·G8 真机补测）：`HYGUI_G8_PROBE=<场景>` 时延时自导航到压力夹具。
    // 环境变量没设时这里直接返回，产品路径零变化；测完随 g8_probe 模块整块删除。
    #[cfg(not(target_arch = "wasm32"))]
    g8_probe::spawn_if_requested();

    set_theme_by_type(ThemeType::Light);

    let mut rose = light_theme();
    rose.primary_color = Color::rgb(233, 30, 99);
    rose.surface_color = Color::rgb(255, 245, 248);
    rose.background_color = Color::rgb(252, 228, 236);
    rose.on_surface_color = Color::rgb(60, 20, 35);
    rose.on_background_color = Color::rgb(60, 20, 35);
    rose.label_text_color = Color::rgb(60, 20, 35);
    rose.border_color = Color::rgb(240, 180, 200);
    register_theme("rose", rose);
}

/// 桌面日志初始化（仅桌面；宏参数 `desktop_setup` 引用，项目约定诊断需 DEBUG 级别）。
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn init_logging() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();
    tracing::debug!("Starting Huiyu GUI Example");
}

// 三端统一入口：一次调用生成桌面 `desktop_main()`、Web `#[wasm_bindgen(start)]` 入口
// 与 Android `android_main`（展开规则与约束见 `huiyu_gui::app_main!` 文档）。
// 图片资源由 build.rs 在 Web/Android 打包时扫描 assets/ 自动内嵌；字体仅 Android 内嵌，
// Web 随产物分发（见 huiyu-gui-build 的 stage_web_fonts 与 web 宿主页模板）。
huiyu_gui::app_main! {
    start_view = "ui/ac/launcher",
    configure = crate::configure,
    desktop_setup = crate::init_logging,
}
