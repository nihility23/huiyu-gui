//! 启动中心（Launcher）
//!
//! 应用起始页，以卡片形式汇集各大示例应用的入口，避免把所有示例的导航按钮杂糅在一起。
//! 点击卡片按钮进入各自分类的 home 页：
//!
//! - `ac/launcher` → 组件示例库   `ac/all_components`      （VLayout 根）
//! - `ac/launcher` → 健康体检系统 `exam/exam_home`         （Window 根）
//! - `ac/launcher` → 奇偶填充蒙版 `ac/evenodd_mask`        （Window 根，Canvas 绘图示例）
//! - `ac/launcher` → MouseArea 交互 `ac/mouse_area`         （Window 根，仿 QML MouseArea 覆盖层示例）
//! - `ac/launcher` → 摄像头预览   `ac/camera`              （Window 根，Camera + Surface 示例）
//! - `ac/launcher` → 网页嵌入     `ac/html`                （Window 根，Html + WebView 叠加示例）
//! - `ac/launcher` → 富文本编辑器 `ac/richtext`            （Window 根，RichEditor 示例）
//! - `ac/launcher` → 麦克风采集   `ac/microphone`          （Window 根，Microphone + Progress 电平表 + WAV 录音）
//! - `ac/launcher` → 网卡信息     `ac/network`             （Window 根，Network 接口枚举与地址/状态）
//! - `ac/launcher` → USB 设备     `ac/usb`                 （Window 根，Usb 枚举/句柄/端点读写，v1 仅桌面）
//! - `ac/launcher` → 运行期权限   `ac/permissions`         （Window 根，网络/摄像头/麦克风授权页，Android 主用）
//!
//! 导航约定：统一走 `navigate_to_view`，由**目标视图的根类型**决定导航方式：
//! 目标是 `Window` 根 → 新开一个顶层窗口；目标是非 `Window` 根（如 `ac/all_components` 的 `VLayout`）
//! → 在当前启动窗口内原地替换内容。Android 单窗口（winit 后端只支持一个窗口）：`Window` 根
//! 同样原地替换——根是否为 `Window` 没有区别，只要目标界面在当前界面显示出来。
//!
//! 方向上不一样：组件总览 `ac/all_components` 的「返回首页」（ac/launcher 根为 `Window`）属于**在当前窗口内返回**，
//! 走 `navigate_to_view_in_place`，不因为目标是 `Window` 根而再弹一个启动中心窗口；
//! 其余 `Window` 根示例页不再放返回按钮（它们本身就是独立窗口，关掉即回到启动中心）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::theme::set_theme_by_name;
use huiyu_gui::huiyu_gui_macros::view;

/// 进入目标 home 页：目标根为 `Window` 则新开窗口，否则在当前窗口内原地替换
///（Android 单窗口恒为原地替换，不区分根类型）。
fn enter(ui_name: &str) {
    debug!("launcher enter: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 切换全局主题并对当前窗口执行一次全量重绘（重绘时各组件按新主题的默认色重建）。
fn switch_theme(name: &str) {
    debug!("launcher switch theme: {}", name);
    if set_theme_by_name(name) {
        global_api::get_instance().request_redraw();
    } else {
        debug!("theme '{}' not registered", name);
    }
}

/// 启动中心视图模型
#[view("ac/launcher.ui")]
pub struct Launcher;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl Launcher {
    #[callback] pub async fn goto_ac_home(&mut self) { enter("ac/all_components"); }
    #[callback] pub async fn goto_exam_home(&mut self) { enter("exam/exam_home"); }
    #[callback] pub async fn goto_evenodd_mask(&mut self) { enter("ac/evenodd_mask"); }
    #[callback] pub async fn goto_mouse_area(&mut self) { enter("ac/mouse_area"); }
    #[callback] pub async fn goto_camera(&mut self) { enter("ac/camera"); }
    #[callback] pub async fn goto_html(&mut self) { enter("ac/html"); }
    #[callback] pub async fn goto_richtext(&mut self) { enter("ac/richtext"); }
    #[callback] pub async fn goto_layout_bind(&mut self) { enter("ac/layout_bind"); }
    #[callback] pub async fn goto_microphone(&mut self) { enter("ac/microphone"); }
    #[callback] pub async fn goto_network(&mut self) { enter("ac/network"); }
    #[callback] pub async fn goto_usb(&mut self) { enter("ac/usb"); }
    #[callback] pub async fn goto_permissions(&mut self) { enter("ac/permissions"); }

    /// 无边框窗口演示：`ac/borderless_window` 根为 Window → `navigate_to_view` 另开新窗——
    /// 系统边框仅建窗时生效，原地导航复用旧窗口时 borderless 属性不起作用。
    ///（Android 单窗口不建新窗、且无系统窗口装饰，本例仅桌面有意义。）
    #[callback] pub async fn goto_borderless_window(&mut self) {
        debug!("launcher open new window: ac/borderless_window");
        global_api::get_instance().navigate_to_view("ac/borderless_window");
    }

    /// 侧滑抽屉演示：Drawer 为应用内 Overlay 浮层，不依赖系统窗口能力；
    /// 本页根为 Window，按统一规则经 `navigate_to_view` 新开窗口展示（Android：原地替换）。
    #[callback] pub async fn goto_drawer_window(&mut self) { enter("ac/drawer_window"); }

    // 主题切换演示：三个预设 + 一个 DSL 自定义(ocean) + 一个 Rust 自定义(rose)
    #[callback] pub async fn theme_light(&mut self) { switch_theme("light"); }
    #[callback] pub async fn theme_gray(&mut self) { switch_theme("gray"); }
    #[callback] pub async fn theme_dark_gray(&mut self) { switch_theme("dark_gray"); }
    #[callback] pub async fn theme_ocean(&mut self) { switch_theme("ocean"); }
    #[callback] pub async fn theme_rose(&mut self) { switch_theme("rose"); }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn launcher_is_registered_and_window_root() {
        let v = global_api::create_view("ac/launcher")
            .expect("view 'ac/launcher' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "launcher empty content");
        // 启动页根为 Window，可作为独立起始窗口。
        assert!(global_api::check_ui_is_window_root("ac/launcher"));
    }
}
