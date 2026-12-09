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
use huiyu_gui::core::theme::{light_theme, register_theme, set_theme_by_type, Color, Theme, ThemeType};

/// 配置浅色主题、注册示例 "rose" 主题（三端共用；启动页已上提为 `app_main!` 参数）。
///
/// 示例界面均为浅色设计，切到浅色主题避免 Input/Select/TextArea/滚动条沿用默认深灰
/// 而呈现近黑。"rose" 演示【Rust 侧扩展自定义主题】：以浅色为基准改几处关键色后按名注册，
/// 运行时可用 `set_theme_by_name("rose")` 切换（见 launcher 视图的主题按钮）。
fn configure(app: &mut Application) {
    // `cb-hang` 验证 feature：把看门狗判死阈值压到 1500ms，使 `cb_burn` 的 3s 忙等能被真实检出。
    // 必须早于泵线程首轮（看门狗首次读阈值 Lazy），configure 正是这个时机。
    //
    // ⚠ 已显式给出 `HYGUI_CB_DEADLOCK_MS` 时**不覆盖**： 的验收要证明「不开看门狗也会有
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

    // 通道自定义组件注册（应用装配期、启动页解析前，一次注册全局可达）：
    // Gauge 工厂 + 属性元数据声明（后者供 catalog 第二来源/设计器目录），见 view/custom_component.rs。
    view::custom_component::register();
    // 演示片段登记：Loader 在**运行期**按 `source` 读 `.ui` 片段，而 `build.rs` 的内嵌
    // 白名单有意排除 `.ui`（视图 DSL 由 `#[view]` 宏单独烤入）⇒ Web/Android 无运行期文件系统可读。
    // 这里把示例的三份片段按 DSL 里逐字相同的路径键烘进动态资源表，四端取到同一份字节。
    view::loader::register_fragments();

    set_theme_by_type(ThemeType::Light);

    // rose：以 light（已对齐 Element Plus）为基准，按 Element 取色法把所有色相相关字段
    // 统一改写为玫红色系（见 [`build_rose_theme`]）。此处仅登记，切换由 launcher 主题按钮触发。
    register_theme("rose", build_rose_theme());

    // 实机对照：登记一条常驻导航层 rail（48px 左侧条带，框架独占、跨导航不销毁），
    // 但用 retain_persistent_on 把它**门控**到 rail+overlay 演示页——只有进入 `ui/ac/rail_overlay_demo`
    // 时才叠加/内缩/收事件，其余所有示例页一律排除 ⇒ 那些页面逐帧外观与无 rail 时完全一致（零回归）。
    // register_rail_active_key 建立「内容 ui_name → rail 高亮项」映射（业务约定，框架不内置）：进入演示页
    // 时 sync_persistent_active 点亮 rail 的「演」钮（active-value: "demo"，见 assets/ui/rail.ui）。
    global_api::set_persistent_layer("ui/rail", global_api::Dock::Left(48.0));
    global_api::register_rail_active_key("ui/ac/rail_overlay_demo", "demo");
    global_api::register_rail_active_key("ui/ac/rail_overlay_window", "demo");
    global_api::retain_persistent_on(&["ui/ac/rail_overlay_demo"]);

    // advice §5.1 起窗引导模态（bootstrap-modal）演示腿：`--hy-start-view=ui/ac/m107_bootstrap_main`
    // 命中时改走 `Application::start_guarded(main, guard)`——主视图刚落位、框架 `fire_bootstrap_modal_if_pending`
    // 即自动以主窗为父弹 `ui/ac/m107_bootstrap_guard`（DSL 侧 `modal: true` 声明）。业务无须再立 lobby 中转视图。
    // 未命中该 start-view 时（走 launcher 或 m10x 其它页），本块**不动** pending，configure 后宏内的
    // `set_start_view(...)` 覆盖起始视图即可——start_guarded 只演示一次、不干扰其它页。
    //
    // 注：`app_main!` 生成的 desktop_main 顺序为 `pre_parse(argv) → configure(app) → set_start_view(...)`：
    // 本处 `start_guarded` 已把 start_view_name 与 pending_bootstrap_modal 一起装配好，紧接的
    // `set_start_view(override)` 只重写 start_view_name（值相同、幂等），不会清 pending。
    if huiyu_gui::core::app::argv::start_view_override().as_deref() == Some(view::m107_bootstrap_guarded::M107_MAIN_UI) {
        app.start_guarded(
            view::m107_bootstrap_guarded::M107_MAIN_UI,
            view::m107_bootstrap_guarded::M107_GUARD_UI,
        );
        tracing::debug!("[configure] start_guarded 已登记：main=ui/ac/m107_bootstrap_main, guard=ui/ac/m107_bootstrap_guard");
    }
}

/// 构建示例 "rose" 自定义主题（Rust 侧扩展通道）。
///
/// 以 [`light_theme`]（已对齐 Element Plus）为基准，按 Element 取色法把**所有色相相关字段**
/// 统一改写为玫红色系（Material pink：500 `#E91E63` / 300 `#F06292` / 100 `#F8BBD0` / 50 `#FCE4EC`），
/// 使主色、强调态、选中态、焦点环、悬浮底色全链路一致。抽出为独立函数供 [`configure`] 注册与单测复用。
pub fn build_rose_theme() -> Theme {
    let mut rose = light_theme();
    // 基础色
    rose.primary_color = Color::rgb(233, 30, 99);
    rose.surface_color = Color::rgb(255, 245, 248);
    rose.background_color = Color::rgb(252, 228, 236);
    rose.on_surface_color = Color::rgb(60, 20, 35);
    rose.on_background_color = Color::rgb(60, 20, 35);
    rose.label_text_color = Color::rgb(60, 20, 35);
    rose.border_color = Color::rgb(248, 187, 208);
    rose.border_focused_color = Color::rgb(233, 30, 99);
    rose.focus_ring_color = Color::rgb(233, 30, 99);
    // Button
    rose.button_bg_hover = Color::rgb(252, 228, 236);
    rose.button_bg_pressed = Color::rgb(248, 187, 208);
    rose.button_border_hover = Color::rgb(244, 143, 177);
    rose.button_border_pressed = Color::rgb(233, 30, 99);
    rose.button_text_color = Color::rgb(106, 51, 70);
    // Input
    rose.input_fg_color = Color::rgb(106, 51, 70);
    rose.input_cursor_color = Color::rgb(233, 30, 99);
    rose.input_selection_color = Color::rgba(233, 30, 99, 80);
    rose.input_border_hover = Color::rgb(240, 98, 146);
    rose.input_border_focused = Color::rgb(233, 30, 99);
    // Select
    rose.select_option_bg_hover = Color::rgb(252, 228, 236);
    rose.select_option_text_color = Color::rgb(106, 51, 70);
    // List
    rose.list_item_bg_hover = Color::rgb(252, 228, 236);
    rose.list_item_bg_selected = Color::rgba(233, 30, 99, 40);
    rose.list_button_bg_hover = Color::rgb(252, 228, 236);
    rose.list_button_text_hover = Color::rgb(233, 30, 99);
    rose.list_item_text_color = Color::rgb(106, 51, 70);
    // CheckBox
    rose.checkbox_checked_bg = Color::rgb(233, 30, 99);
    rose.checkbox_hover_bg = Color::rgb(252, 228, 236);
    rose.checkbox_border_hover = Color::rgb(233, 30, 99);
    rose.checkbox_text_color = Color::rgb(106, 51, 70);
    // Radio
    rose.radio_selected_dot = Color::rgb(233, 30, 99);
    rose.radio_border_focused = Color::rgb(233, 30, 99);
    rose.radio_text_color = Color::rgb(106, 51, 70);
    // Dialog
    rose.dialog_title_bg_color = Color::rgb(248, 187, 208);
    rose.dialog_mask_color = Color::rgba(120, 20, 60, 110);
    rose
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

/// 主题切换回归测试：钉住五套主题（light / gray / dark_gray / rose / ocean）在运行时
/// 都能按名切换、并把新的颜色值应用到全局 [`get_theme`]。
///
/// - light/gray/dark_gray：core 启动即预注册；
/// - rose：走 Rust 侧 [`register_theme`] 通道（[`build_rose_theme`] 复用真实取色）；
/// - ocean：走 DSL 侧通道——把**真实的** launcher.ui 过一遍 `parse_layout` +
///   `extract_dsl_themes`，验证 `Theme { ... }` 块（含 8 位 hex 半透明色）被正确提取注册。
///
/// 注：全局 `CURRENT_THEME` 是共享可变态，故本用例把五次切换收敛进单个 test 函数顺序执行，
/// 避免与并行用例争写；每次 `set_theme_by_name` 后都立即 drop 读锁再切下一个，防 RwLock 自死锁。
#[cfg(test)]
mod theme_switch_tests {
    use super::*;
    use huiyu_gui::core::theme::{current_theme_name, extract_dsl_themes, get_registered_theme, get_theme, set_theme_by_name};
    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn rgb(t: Color, r: u8, g: u8, b: u8) -> bool {
        t == Color::rgb(r, g, b)
    }

    #[test]
    fn five_themes_switch_and_apply_colors_at_runtime() {
        // ---- light：Element Plus 浅色 ----
        assert!(set_theme_by_name("light"), "light 应已预注册");
        assert_eq!(current_theme_name(), "light");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 64, 158, 255), "light 主色应为 #409EFF");
            assert!(rgb(t.background_color, 242, 243, 245), "light 背景应为 #f2f3f5");
            assert!(rgb(t.on_surface_color, 48, 49, 51), "light 表面文字应为 #303133");
        }

        // ---- gray：Element 中性浅灰 ----
        assert!(set_theme_by_name("gray"), "gray 应已预注册");
        assert_eq!(current_theme_name(), "gray");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 64, 158, 255), "gray 主色应为 #409EFF");
            assert!(rgb(t.surface_color, 240, 242, 245), "gray 表面应为 #f0f2f5");
            assert!(rgb(t.background_color, 235, 237, 240), "gray 背景应为 #ebedf0");
        }

        // ---- dark_gray：Element Plus 暗色 ----
        assert!(set_theme_by_name("dark_gray"), "dark_gray 应已预注册");
        assert_eq!(current_theme_name(), "dark_gray");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 64, 158, 255), "dark_gray 主色应为 #409EFF");
            assert!(rgb(t.background_color, 20, 20, 20), "dark_gray 背景应为 #141414");
            assert!(rgb(t.on_surface_color, 229, 234, 243), "dark_gray 表面文字应为 #e5eaf3");
        }

        // ---- rose：Rust 侧 register_theme 通道 ----
        register_theme("rose", build_rose_theme());
        assert!(set_theme_by_name("rose"), "rose 注册后应可切换");
        assert_eq!(current_theme_name(), "rose");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 233, 30, 99), "rose 主色应为 #E91E63");
            assert!(rgb(t.background_color, 252, 228, 236), "rose 背景应为 #fce4ec");
            // 未覆写的字段应沿用 light 基准（验证继承链未被破坏）。
            assert!(rgb(t.select_dropdown_bg, 255, 255, 255), "rose 下拉底应沿用 light 白");
        }

        // ---- ocean：DSL 侧 Theme 块通道（解析真实 launcher.ui）----
        let src = include_str!("../assets/ui/ac/launcher.ui");
        let mut comps = parse_layout(src);
        extract_dsl_themes(&mut comps);
        assert!(
            get_registered_theme("ocean").is_some(),
            "ocean 应由 DSL Theme 块解析并注册"
        );
        assert!(set_theme_by_name("ocean"), "ocean 注册后应可切换");
        assert_eq!(current_theme_name(), "ocean");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 79, 195, 247), "ocean 主色应为 #4fc3f7");
            assert!(rgb(t.background_color, 8, 32, 46), "ocean 背景应为 #08202e");
            // 8 位 hex 半透明字段：#4fc3f750 → alpha 0x50=80。
            assert_eq!(
                t.input_selection_color,
                Color::rgba(79, 195, 247, 80),
                "ocean 选区色应为 #4fc3f750（8 位 hex alpha）"
            );
            // #000000aa → alpha 0xaa=170。
            assert_eq!(
                t.dialog_mask_color,
                Color::rgba(0, 0, 0, 170),
                "ocean 遮罩色应为 #000000aa（8 位 hex alpha）"
            );
        }

        // ---- 切回 light：证明运行时可反复重应用（非一次性）----
        assert!(set_theme_by_name("light"), "应能切回 light");
        {
            let t = get_theme();
            assert!(rgb(t.primary_color, 64, 158, 255), "切回 light 主色应恢复 #409EFF");
            assert!(rgb(t.background_color, 242, 243, 245), "切回 light 背景应恢复 #f2f3f5");
        }
    }
}
