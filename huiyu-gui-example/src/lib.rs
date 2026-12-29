//! Huiyu GUI 示例库：桌面 / Web(WASM) / Android 三端共享的应用装配。
//!
//! [`view`] 模块内含各 `#[view]` 视图——宏在编译期把对应 `.ui` 内容内嵌并经注册表登记，
//! 因此三端产物都不依赖运行期的 `.ui` 文件系统。三端入口由门面 `huiyu_gui::app_main!`
//! 一次性生成（见文件末尾）：启动页、装配函数 `configure` 与桌面日志均作为宏参数串接；
//! 图片等二进制资源由打包时 `build.rs` 扫描 `assets/` 自动内嵌（**Web 的字体除外**：改随产物
//! 分发由宿主页预取，避开 19MB 内嵌带来的 wasm 体积瓶颈），应用侧无需再声明。
//! 展开后分平台入口仅为：桌面 bin 调 [`desktop_main`]（宏生成）、wasm 模块实例化自动执行
//! `#[wasm_bindgen(start)]` 入口、Android 导出 `android_main`。

pub mod view;
/// 换肤色板与主题/Style token 装配（仿 ecg-mis 架构，示例三套皮肤（默认蓝/护眼绿/典雅紫））。
pub mod skin_store;
// Word 预览后端（docboss），仅桌面 + preview feature 参与编译（见文件内 cfg）。
mod preview_word;

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
fn configure(_app: &mut Application) {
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

    // 换肤装配：注册三套由 SkinPalette 派生的命名 Theme 与运行期 Style token，
    // 并恢复上次选择的皮肤（桌面 data/skin.txt，其它端内存默认浅色）。
    // launcher 主题按钮经 skin_store::apply 同时切换 Theme + set_style_tokens，不重建 widget。
    skin_store::init();

    // 实机对照：登记一条常驻导航层 rail（48px 左侧条带，框架独占、跨导航不销毁），
    // 但用 retain_persistent_on 把它**门控**到 rail+overlay 演示页——只有进入 `ui/ac/rail_overlay_demo`
    // 时才叠加/内缩/收事件，其余所有示例页一律排除 ⇒ 那些页面逐帧外观与无 rail 时完全一致（零回归）。
    // register_rail_active_key 建立「内容 ui_name → rail 高亮项」映射（业务约定，框架不内置）：进入演示页
    // 时 sync_persistent_active 点亮 rail 的「演」钮（active-value: "demo"，见 assets/ui/rail.ui）。
    global_api::set_persistent_layer("ui/rail", global_api::Dock::Left(48.0));
    global_api::register_rail_active_key("ui/ac/rail_overlay_demo", "demo");
    global_api::register_rail_active_key("ui/ac/rail_overlay_window", "demo");
    global_api::retain_persistent_on(&["ui/ac/rail_overlay_demo"]);

    // Word 预览后端：把基于 docboss 的渲染器注入 core（仅桌面 + preview feature）。
    #[cfg(all(feature = "preview", any(windows, target_os = "macos", target_os = "linux")))]
    preview_word::register();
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

/// 换肤回归测试：钉住三套皮肤（默认蓝 / 护眼绿 / 典雅紫）在运行时
/// 都能按名切换，且命名 Theme 与 Style token 表同步由同一份 SkinPalette 派生。
///
/// 全局 `CURRENT_THEME` / `STYLE_TOKENS` 是共享可变态，故三次切换收敛进单个 test 顺序执行，
/// 避免与并行用例争写；用 `apply_without_persist` 避免单测写本地皮肤偏好文件。
#[cfg(test)]
mod theme_switch_tests {
    use super::*;
    use huiyu_gui::core::theme::{Color, current_theme_name, get_theme};
    use huiyu_gui::core::ui::style_sheet;
    use skin_store::{ALL, Skin};

    fn hex_color(hex: &str) -> Color {
        let h = hex.trim_start_matches('#');
        let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap();
        Color::rgb(ch(0), ch(2), ch(4))
    }

    #[test]
    fn three_skins_switch_theme_and_style_tokens_together() {
        let _g = crate::skin_store::tests::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        skin_store::register_themes();
        for skin in ALL {
            skin_store::apply_without_persist(skin);
            assert_eq!(current_theme_name(), skin.name());
            assert_eq!(skin_store::current(), skin);
            let p = skin.palette();
            assert_eq!(get_theme().primary_color, hex_color(p.primary), "{} 主色", skin.label());
            assert_eq!(get_theme().surface_color, hex_color(p.surface), "{} 表面色", skin.label());
            assert_eq!(style_sheet::style_tokens(), p.tokens(), "{} token 表", skin.label());
        }
        // 切回默认蓝：证明运行时可反复重应用（非一次性）
        skin_store::apply_without_persist(Skin::Blue);
        assert_eq!(current_theme_name(), "blue");
        assert_eq!(skin_store::current(), Skin::Blue);
    }
}

// ==================== advice §29：类型安全浮层句柄与编译期名称校验 ====================
#[cfg(test)]
mod named_overlay_tests {
    use huiyu_gui::huiyu_gui_macros::overlay_names;

    // ui 路径相对本文件（src/lib.rs），故为 ../assets/ui/...；
    // 编译期即断言 `ctx_menu` / `second_rail_modal` 在对应 .ui 中确已声明。
    #[overlay_names(ui = "../assets/ui/ac/all_components.ui")]
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    enum MenuOverlays {
        #[menu("ctx_menu")]
        CtxMenu,
    }

    #[overlay_names(ui = "../assets/ui/ac/rail_overlay_window.ui")]
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    enum DialogOverlays {
        #[dialog("second_rail_modal")]
        SecondRailModal,
    }

    #[test]
    fn overlay_names_generate_typed_handles_and_compile_time_check() {
        assert_eq!(MenuOverlays::CtxMenu.as_str(), "ctx_menu");
        assert_eq!(MenuOverlays::CtxMenu.menu_name().unwrap().as_str(), "ctx_menu");
        assert!(MenuOverlays::CtxMenu.dialog_name().is_none());
        assert_eq!(MenuOverlays::ALL.len(), 1);

        assert_eq!(DialogOverlays::SecondRailModal.as_str(), "second_rail_modal");
        assert_eq!(
            DialogOverlays::SecondRailModal.dialog_name().unwrap().as_str(),
            "second_rail_modal"
        );
        assert!(DialogOverlays::SecondRailModal.menu_name().is_none());
        assert_eq!(DialogOverlays::ALL.len(), 1);

        // 未注册视图时 show/hide/toggle/popup 全为安全 no-op（不 panic、不误弹）。
        DialogOverlays::SecondRailModal.show();
        DialogOverlays::SecondRailModal.hide();
        DialogOverlays::SecondRailModal.toggle();
        assert!(!MenuOverlays::CtxMenu.popup(10.0, 10.0));
    }
}
