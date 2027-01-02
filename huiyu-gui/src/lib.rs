//! # HuiYu GUI 库根模块
//!
//! 本模块作为 HuiYu GUI 框架的统一入口，重新导出所有子 crate 的公共 API，
//! 包括通用基础库、核心库、图形库、过程宏、渲染引擎和 UI 组件库。

/// 通用基础库，提供值类型、错误处理、工具函数等公共基础设施
/// （稳定别名 `common`：`#[view]` 宏与 build.rs 生成代码以 `::huiyu_gui::common::…` 全路径引用，
/// 应用侧只需依赖本门面即可，无需直依 huiyu-gui-core/common 子 crate）。
pub use huiyu_gui_common as common;
pub use huiyu_gui_core;
/// core 的稳定别名（`app_main!` 宏体以 `$crate::core::…` 全路径引用，应用侧也可用
/// `huiyu_gui::core::…` 代替直接依赖 huiyu-gui-core）。
pub use huiyu_gui_core as core;
/// GUI 核心库
pub use huiyu_gui_graphics;
pub use huiyu_gui_macros;
// CPU 软渲后端仅在开启 `tiny-skia` 渲染器时存在（桌面/Android/iOS 默认）；web 走 GPU 直出时
// 依赖图内无 render-tiny-skia，本重导出随之 cfg 掉（与 `wgpu` 互斥）。
#[cfg(feature = "tiny-skia")]
pub use huiyu_gui_render_tiny_skia;
// vello_cpu 纯 CPU 软渲后端（门面 feature `vello-cpu`，默认关），与 tiny-skia 并列可选。
#[cfg(feature = "vello-cpu")]
pub use huiyu_gui_render_vello_cpu;
pub use huiyu_gui_ui;
/// 内置控件工厂装配层（`widgets::register_all()` / `widgets::verify_registered()`）。
pub use huiyu_gui_widgets as widgets;

// 平台 backend 成员（事件循环接缝）按对应 feature 转接：应用侧经门面即可拿到
// `run()`/`start()` 入口。各成员内部已按 target 短路，非匹配目标下为空壳。
// web 两条渲染路径（GPU 直出 / 叠加 `tiny-skia` 的软渲回退）共用同一 platform_web 重导出，
// 差异在 platform-web 自身的 wgpu/soft feature（handler 内 cfg 分支，soft 优先）。
#[cfg(any(feature = "windows", feature = "linux", feature = "mac"))]
pub use huiyu_gui_platform_desktop as platform_desktop;
#[cfg(feature = "android")]
pub use huiyu_gui_platform_android as platform_android;
#[cfg(feature = "web")]
pub use huiyu_gui_platform_web as platform_web;
#[cfg(feature = "ios")]
pub use huiyu_gui_platform_ios as platform_ios;

/// 离屏光栅化（不建窗、不进组件树，把一段 `Canvas` 绘制指令画成位图）。
///
/// 仅在 `tiny-skia` 软渲后端可用（桌面 / Android / iOS 默认；Web 走 GPU 直出时无此模块）。
#[cfg(feature = "tiny-skia")]
pub mod offscreen;
#[cfg(feature = "tiny-skia")]
pub use offscreen::{render_offscreen, OffscreenFrame};
// 入口伴生外部 crate 重导出（应用侧据此免直依，各自仅一个 feature 启用）：
// - Web：$crate 不能用作 #[...] 属性路径的起始段（E0433），app_main! 内部在
//   __huiyu_web_entry 模块中先写 `use $crate::wasm_bindgen;`，属性宏再以裸名
//   `#[wasm_bindgen::prelude::wasm_bindgen(start, wasm_bindgen = $crate::wasm_bindgen)]`
//   展开；args 里的 wasm_bindgen = 参数控制生成码的 crate 运行时路径。
//   手写入口若不用 app_main!，可写全路径：
//   `#[huiyu_gui::wasm_bindgen::prelude::wasm_bindgen(start, wasm_bindgen = ::huiyu_gui::wasm_bindgen)]`。
// - Android：$crate 在类型路径合法，app_main! 内
//   `pub fn android_main(app: $crate::android_activity::AndroidApp)` 直接展开即可。
#[cfg(feature = "web")]
pub use wasm_bindgen;
#[cfg(feature = "android")]
pub use android_activity;

/// 三端统一入口宏：一次调用生成桌面 / Web(WASM) / Android 全部启动接线。
///
/// 把原先每个平台入口重复的样板收敛为一条流水线：编译期内嵌资源注入（仅 Web/Android，自动）
/// `Application::new()` → 用户 `configure` → `set_start_view(start_view)` →
/// 对应平台 backend 成员的 `run()` / `start()`（事件循环接缝，见各 platform 成员）。
///
/// **资源内嵌无需在应用侧声明**：图片等二进制资源由打包时 `build.rs`（huiyu-gui-build 托管
/// 生成）扫描 `assets/` 自动生成为 `$OUT_DIR/hygui_assets.rs` 并置 `cfg(hygui_embedded_assets)`；
/// 本宏据此在 Web/Android 入口自动调用安装函数。应用侧不再手写 `assets.rs`，宏也不再收 `assets` 参数。
/// 桌面不置该 cfg，走运行期 `FsAssetProvider`（文件系统），零内嵌开销。
///
/// **例外：Web 的字体不内嵌**（一份 msyh.ttc 近 19MB，内嵌后 wasm 达 26.7MB，首屏下载成最大瓶颈）：
/// 改由打包工具随产物分发 + 宿主页 `init()` 前 fetch，本宏随后调 `install_prefetched_assets()`
/// 在内嵌表外再包一层预取表（见 `huiyu-gui-platform-web::web_asset`）。
///
/// **调用位置：应用 crate 的 `src/lib.rs` crate 根**（`[lib] crate-type = ["cdylib", "rlib"]`：
/// cdylib 承载 wasm / Android 入口，桌面 bin 调用生成的 `desktop_main`）：
///
/// ```ignore
/// // src/lib.rs
/// huiyu_gui::app_main! {
///     start_view = "ac/launcher",                       // 启动页（必填，原 set_start_view 的参数）
///     configure = crate::configure,                     // 可选：fn(&mut Application)，主题/自定义装配
///     desktop_setup = crate::init_logging,              // 可选：fn()，仅桌面入口前置（日志初始化等）
/// }
///
/// // src/main.rs（桌面 bin 壳——一行宏生成完整 fn main()，含跨平台 cfg 分派）
/// huiyu_gui::app_main_bin!(my_app);
/// // Windows 双击不弹控制台由框架托管的 build.rs 注入 /SUBSYSTEM:WINDOWS 实现
/// // （crate 级 windows_subsystem attribute 是 Rust 硬限制、无法由宏产生）。
/// ```
///
/// 生成规则（按 target cfg 互斥编译，未命中目标下零开销）：
/// - `desktop_main`：非 wasm32 / android / ios 的原生桌面，阻塞运行 `platform_desktop::run()`；
/// - `__huiyu_web_entry::__huiyu_start`：带 `#[wasm_bindgen(start)]`，模块实例化自动执行，
///   `platform_web::start()` 非阻塞立即返回（JS 事件循环接管）；
/// - `android_main(AndroidApp)`：android-activity native-activity 导出符号，
///   `platform_android::run(app)` 阻塞运行。
///
/// 使用约束（Rust 机制硬性要求，无法由门面代受）：
/// 1. 宏体已改用 `$crate::wasm_bindgen` / `$crate::android_activity` 经门面重导出，
///    **应用侧无需直依 `wasm-bindgen` / `android-activity`**：只需 huiyu-gui 开对应
///    feature（web/android），`app_main!` 展开即可直接运行；
/// 2. 参数顺序固定，除 `start_view` 外均可省略；`configure`/`desktop_setup`
///    必须写 `crate::` 全路径（web/android 入口展开在嵌套 mod 内，裸名不可见）；
/// 3. `desktop_setup` 指向的函数由用户自行按 cfg 门控定义（如 `tracing_subscriber` 仅桌面存在）；
/// 4. 资源内嵌依赖 crate 存在 `build.rs`（由 `cargo hygui` 打包或 `init` 托管生成）；缺失时
///    cfg 不置位，桌面照常运行、Web/Android 则不内嵌资源（运行期取不到字体/图片）；
///    **业务 crate 无需为该 cfg 登记 `check-cfg`**：`app_main!` 用到的 `cfg(hygui_embedded_assets)`
///    已全部收进生成物里的 `__huiyu_embedded_assets` 模块（自带 `#[allow(unexpected_cfgs)]`），
///    不再把框架的 cfg 命名责任传给调用方；老项目里已登记的 check-cfg 与
///    `huiyu_gui_build::register_embedded_asset_cfg()` 均属无害冗余；
/// 5. Web 部署必须把 `target/web/<crate>/assets/`（字体 + `hygui-assets.json` 清单）与 index.html
///    一同分发，且自写宿主页需在 `init()` 前完成预取并暴露 `window.hyguiGetAsset(path)`；
///    字体缺失下 wasm 会在文本 shaping 处 panic（宿主页模板已改为预取失败即硬报错、不启动）。
#[macro_export]
macro_rules! app_main {
    (
        start_view = $start_view:expr,
        $( configure = $configure:path, )?
        $( desktop_setup = $desktop_setup:path, )?
    ) => {
        // 编译期内嵌资源桥：本宏用到的 `cfg(hygui_embedded_assets)` 全部收在下面
        // 两个自带 `#[allow(unexpected_cfgs)]` 的生成物里 ⇒ 宏展开代码虽属应用 crate，业务侧也
        // 不必再为它登记 `check-cfg`（`check-cfg` 不跨 crate 继承，框架侧登记无效；换 feature 同样告警）。
        #[allow(unexpected_cfgs)]
        #[doc(hidden)]
        pub mod __huiyu_embedded_assets {
            // 安装函数由 build.rs 在 Web/Android/iOS 目标生成（桌面 cfg 不命中 ⇒ include! 被剥离、
            // `env!("OUT_DIR")` 不参与展开，故无 build.rs 也不报错）。
            #[cfg(hygui_embedded_assets)]
            include!(concat!(env!("OUT_DIR"), "/hygui_assets.rs"));
        }

        /// 装配编译期内嵌资源表；未启用内嵌（build.rs 未产出资源表）时为空实现，
        /// 因此三个入口的调用点自身不必再判 cfg。
        #[doc(hidden)]
        #[allow(unexpected_cfgs)]
        pub fn __huiyu_install_embedded_assets_if_any() {
            #[cfg(hygui_embedded_assets)]
            __huiyu_embedded_assets::__hygui_install_embedded_assets();
        }

        /// 桌面入口装配（由 `app_main!` 生成）：argv 预解析 → 单实例占用 → 日志前置 → 装配应用 → 启动页 → 阻塞事件循环。
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        pub fn desktop_main() {
            $($desktop_setup();)?
            // argv：装配应用前先把命令行归成框架保留位 / 应用可读表（Web/Android/iOS 入口不调 ⇒ 空表）。
            // 必须在 `Application::new()` 之前，使后续 `global_api::app_args()` 与任何启动期回调都能读到。
            $crate::core::app::argv::pre_parse(std::env::args());
            // 单实例：抢不到实例锁即为他实例 ⇒ 已把 argv 转发给首实例，直接退出（不新开窗口）；
            // 抢到则 listener 存入进程守卫，待 `platform_desktop::run()` 装配 event_loop_proxy 后起 accept 线程。
            if !$crate::core::app::single_instance::acquire_or_forward(
                &$crate::core::app::single_instance::default_app_id(),
            ) {
                std::process::exit(0);
            }
            $crate::widgets::register_all();
            let application = $crate::core::app::app::Application::new();
            $($configure(&mut *application);)?
            // 启动视图：`--hy-start-view=<ui_name>`（框架保留位）可覆盖编译期声明，
            // 供无人值守回放 / CI 门禁首帧即落夹具页；未给则逐字用 `start_view`（既有行为）。
            match $crate::core::app::argv::start_view_override() {
                Some(ui_name) => application.set_start_view(&ui_name),
                None => application.set_start_view($start_view),
            }
            // 事件循环接缝在平台 backend 成员（原 core Application::run）。
            $crate::platform_desktop::run();
        }

        /// Web(WASM) 入口（由 `app_main!` 生成）：页面实例化 wasm 模块时自动执行。
        /// `start()` 同步非阻塞：后台任务经 spawn_local 在 JS 微任务队列永久存活。
        #[cfg(target_arch = "wasm32")]
        #[doc(hidden)]
        pub mod __huiyu_web_entry {
            // $crate 不能用于属性宏路径的 :: 段；将重导出引入模块作用域后以裸名引用即可。
            #[allow(unused_imports)]
            use $crate::wasm_bindgen;
            #[wasm_bindgen::prelude::wasm_bindgen(start, wasm_bindgen = $crate::wasm_bindgen)]
            pub fn __huiyu_start() {
                // 编译期内嵌资源注入（build.rs 生成表时才有；否则桌面式回退不生效）。
                $crate::__huiyu_install_embedded_assets_if_any();
                // 宿主页预取表包一层：Web 的字体不再内嵌（省掉 wasm 里约 19MB），
                // 改由 index.html 在 init() 前 fetch；必须紧跟在内嵌表装配之后。
                $crate::platform_web::install_prefetched_assets();
                $crate::widgets::register_all();
            let application = $crate::core::app::app::Application::new();
                $($configure(&mut *application);)?
                application.set_start_view($start_view);
                $crate::platform_web::start();
            }
        }

        /// Android 入口（由 `app_main!` 生成）：native-activity 模式下系统加载 `.so` 后
        /// 查找并调用导出符号 `android_main`；`AndroidApp` 交给平台成员构建事件循环。
        #[cfg(target_os = "android")]
        #[doc(hidden)]
        pub mod __huiyu_android_entry {
            #[unsafe(no_mangle)]
            pub fn android_main(app: $crate::android_activity::AndroidApp) {
                // 编译期内嵌资源注入（build.rs 生成表时才有）。
                $crate::__huiyu_install_embedded_assets_if_any();
                $crate::widgets::register_all();
            let application = $crate::core::app::app::Application::new();
                $($configure(&mut *application);)?
                application.set_start_view($start_view);
                $crate::platform_android::run(app);
            }
        }

        /// iOS 入口（由 `app_main!` 生成）：iOS 无 `main`，生命周期由 Xcode 壳工程的
        /// Objective-C `AppDelegate` 驱动。壳在 `application:didFinishLaunchingWithOptions:`
        /// 内调用本导出符号（`extern "C"`），装配应用并阻塞运行 winit 事件循环。
        /// 符号名固定为 `huiyu_ios_main`（由 huiyu-gui-build 生成的 iOS 壳工程按此声明 `extern`）。
        #[cfg(target_os = "ios")]
        #[doc(hidden)]
        pub mod __huiyu_ios_entry {
            #[unsafe(no_mangle)]
            pub extern "C" fn huiyu_ios_main() {
                // 编译期内嵌资源注入（build.rs 生成表时才有）。
                $crate::__huiyu_install_embedded_assets_if_any();
                $crate::widgets::register_all();
            let application = $crate::core::app::app::Application::new();
                $($configure(&mut *application);)?
                application.set_start_view($start_view);
                $crate::platform_ios::run();
            }
        }
    };
}

/// 桌面 bin 入口宏：`app_main!` 在 lib.rs 生成 `desktop_main()` 后，本宏在 bin crate 的
/// `src/main.rs` 一次调用即生成完整 `fn main()`，消除每个项目重复手写的入口样板。
///
/// ```ignore
/// // src/main.rs —— 全部内容仅此一行（Windows 不弹控制台已由框架托管的 build.rs
/// // 注入 `/SUBSYSTEM:WINDOWS` + `/ENTRY:mainCRTStartup` 实现，无需 crate 级 attribute）
/// huiyu_gui::app_main_bin!(my_app);
/// ```
///
/// 参数 `$app` 是业务 lib crate 名（其 `src/lib.rs` 调过 `app_main!`，因而导出
/// `desktop_main`）。宏体内用 `$app::desktop_main` 全路径调用——bin crate 与 lib crate
/// 同名时路径即 `my_app::desktop_main`（Cargo 允许同包 bin/lib 同名，二者是不同 crate）。
///
/// 生成的 `fn main()` 内含四端 cfg 分派：桌面调用 `desktop_main()`，Web/Android/iOS 目标下
/// 为空函数体（这些平台的真正入口由 lib.rs 的 `app_main!` 在 cdylib 里生成，不走 bin）。
/// 注：crate 级 `#![cfg_attr(windows, windows_subsystem = "windows")]` 无法由宏产生
/// （Rust 语法硬限制：inner attribute 不在 item 产生式内），故隐藏控制台改由 build.rs
/// 链接参数完成，等价于该 attribute 且同样对每个项目免手写。
#[macro_export]
macro_rules! app_main_bin {
    ($app:ident) => {
        fn main() {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            $app::desktop_main();
            #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
            {}
        }
    };
}
