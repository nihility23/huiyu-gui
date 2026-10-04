//! 启动中心（Launcher）
//!
//! 应用起始页，以卡片形式汇集各大示例应用的入口，避免把所有示例的导航按钮杂糅在一起。
//! 点击卡片按钮进入各自分类的 home 页：
//!
//! - `ac/launcher` → 组件示例库   `ac/all_components`      （VLayout 根）
//! - `ac/launcher` → 课程中心     `course/course_home`     （VLayout 根）
//! - `ac/launcher` → 健康体检系统 `exam/exam_home`         （Window 根）
//! - `ac/launcher` → 预约挂号后台 `appointment/appointment_home`（Window 根）
//! - `ac/launcher` → 奇偶填充蒙版 `ac/evenodd_mask`        （Window 根，Canvas 绘图示例）
//! - `ac/launcher` → 富文本编辑器 `ac/richtext`            （Window 根，RichEditor 示例）
//! - `ac/launcher` → 心电图查看器 `ecg/ecg_home`           （Window 根，12 导联 ECG 示例）
//!
//! 为保持单窗口一致体验，各入口统一使用 `navigate_to_view_in_place`：
//! 即使目标是 Window 根，也复用当前启动窗口原地替换，而非另开新弹窗。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_macros::view;

/// 在当前窗口内原地进入目标 home 页（对 Window 根也不新建窗口）
fn enter(ui_name: &str) {
    debug!("launcher enter: {}", ui_name);
    Application::get_instance().navigate_to_view_in_place(ui_name);
}

/// 启动中心视图模型
#[view("ac/launcher.ui")]
pub struct Launcher;

#[huiyu_gui_macros::view_impl]
impl Launcher {
    #[callback] pub async fn goto_ac_home(&mut self) { enter("ac/all_components"); }
    #[callback] pub async fn goto_course_home(&mut self) { enter("course/course_home"); }
    #[callback] pub async fn goto_exam_home(&mut self) { enter("exam/exam_home"); }
    #[callback] pub async fn goto_appointment_home(&mut self) { enter("appointment/appointment_home"); }
    #[callback] pub async fn goto_evenodd_mask(&mut self) { enter("ac/evenodd_mask"); }
    #[callback] pub async fn goto_richtext(&mut self) { enter("ac/richtext"); }
    #[callback] pub async fn goto_ecg(&mut self) { enter("ecg/ecg_home"); }
}

#[cfg(test)]
mod tests {
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    #[test]
    fn launcher_is_registered_and_window_root() {
        let v = WidgetFactory::create_view("ac/launcher")
            .expect("view 'ac/launcher' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "launcher empty content");
        // 启动页根为 Window，可作为独立起始窗口。
        assert!(WidgetFactory::check_ui_is_window_root("ac/launcher"));
    }
}
