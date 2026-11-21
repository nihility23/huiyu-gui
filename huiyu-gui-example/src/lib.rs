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

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::theme::{light_theme, register_theme, set_theme_by_type, Color, ThemeType};

/// 配置浅色主题、注册示例 "rose" 主题（三端共用；启动页已上提为 `app_main!` 参数）。
///
/// 示例界面均为浅色设计，切到浅色主题避免 Input/Select/TextArea/滚动条沿用默认深灰
/// 而呈现近黑。"rose" 演示【Rust 侧扩展自定义主题】：以浅色为基准改几处关键色后按名注册，
/// 运行时可用 `set_theme_by_name("rose")` 切换（见 launcher 视图的主题按钮）。
fn configure(_app: &mut Application) {
    // `cb-hang` 验证 feature：把看门狗判死阈值压到 1500ms，使 `cb_burn` 的 3s 忙等能被真实检出。
    // 必须早于泵线程首轮（看门狗首次读阈值 Lazy），configure 正是这个时机。
    //
    // ⚠ 已显式给出 `HYGUI_CB_DEADLOCK_MS` 时**不覆盖**：M72 的验收要证明「不开看门狗也会有
    // `callback.stall_scale`」，那条腿必须能把阈值调大（如 600000）让看门狗整轮沉默。
    #[cfg(all(feature = "cb-hang", not(target_arch = "wasm32")))]
    {
        // SAFETY: 启动装配期、事件循环尚未起，无并发读写 env。
        if std::env::var_os("HYGUI_CB_DEADLOCK_MS").is_none() {
            unsafe { std::env::set_var("HYGUI_CB_DEADLOCK_MS", "1500") };
        }
        tracing::info!(
            "cb-hang: HYGUI_CB_DEADLOCK_MS={:?}",
            std::env::var("HYGUI_CB_DEADLOCK_MS")
        );
    }
    // 全局默认窗口图标（标题栏 / 任务栏）：此后凡 DSL 未声明 icon 的窗口都沿用此图标。
    Application::set_default_window_icon("assets/image/huiyu图标_深空蓝_透明底.png");

    // M22·B 通道自定义组件注册（应用装配期、启动页解析前，一次注册全局可达）：
    // Gauge 工厂 + 属性元数据声明（后者供 catalog 第二来源/设计器目录），见 view/custom_component.rs。
    view::custom_component::register();
    // M27·L1 演示片段登记：Loader 在**运行期**按 `source` 读 `.ui` 片段，而 `build.rs` 的内嵌
    // 白名单有意排除 `.ui`（视图 DSL 由 `#[view]` 宏单独烤入）⇒ Web/Android 无运行期文件系统可读。
    // 这里把示例的三份片段按 DSL 里逐字相同的路径键烘进动态资源表，四端取到同一份字节。
    view::loader::register_fragments();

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

    // M38·R1 实机对照：登记一条常驻导航层 rail（48px 左侧条带，框架独占、跨导航不销毁），
    // 但用 retain_persistent_on 把它**门控**到 rail+overlay 演示页——只有进入 `ui/ac/rail_overlay_demo`
    // 时才叠加/内缩/收事件，其余所有示例页一律排除 ⇒ 那些页面逐帧外观与无 rail 时完全一致（零回归）。
    // register_rail_active_key 建立「内容 ui_name → rail 高亮项」映射（业务约定，框架不内置）：进入演示页
    // 时 sync_persistent_active 点亮 rail 的「演」钮（active-value: "demo"，见 assets/ui/rail.ui）。
    global_api::set_persistent_layer("ui/rail", global_api::Dock::Left(48.0));
    global_api::register_rail_active_key("ui/ac/rail_overlay_demo", "demo");
    global_api::retain_persistent_on(&["ui/ac/rail_overlay_demo"]);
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
