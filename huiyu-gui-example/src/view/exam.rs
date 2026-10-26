//! 健康体检系统示例
//!
//! 基于 DSL `.ui` 文件搭建的多页面体检系统，包含两类角色工作台：
//!
//! 医生（张明）：
//! - `exam/exam_home`          : 医生首页（Window 根，统计卡 + 排队人员网格）
//! - `exam/exam_appointment`   : 预约周视图
//! - `exam/exam_appointment_list` : 预约列表表格
//! - `exam/exam_schedule`      : 我的排班
//! - `exam/exam_report`        : 报告列表
//! - `exam/exam_settings`      : 设置（个人信息）
//!
//! 导检员（王丽）：
//! - `exam/exam_guide_home`    : 导检员首页（Window 根，各科室排队柱状图）
//! - `exam/exam_personnel`     : 人员今日预约
//! - `exam/exam_department`    : 科室排队情况 + 调度弹窗
//!
//! 导航约定：统一走 `navigate_to_view`，按**目标视图根类型**决定：
//! 两个首页（`exam_home` / `exam_guide_home`）根为 `Window` → 新开顶层窗口；
//! 其余页面根为 `VLayout` → 在当前窗口内原地替换内容。
//! （Android 单窗口：`Window` 根同样原地替换，不区分根类型。）
//! 例外：应用内的「首页」标签走 `navigate_to_view_in_place`（见 [`nav_in_place`]），
//! 复用当前窗口不另开新窗——否则在已开的体检窗口里点一下「首页」标签就会多弹一个窗口。
//! 首页不再提供「返回首页」按钮，退出体检应用直接关掉该窗口。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::huiyu_gui_macros::view;

/// 导航到指定视图：目标根为 `Window`（首页）则新开窗口，否则在当前窗口内原地替换。
fn nav(ui_name: &str) {
    debug!("navigate to exam view: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 在当前窗口内原地导航：用于应用内「首页」标签——
/// 即使目标根为 `Window` 也**不**新建窗口，避免同一应用内翻页时窗口越点越多。
fn nav_in_place(ui_name: &str) {
    debug!("navigate in place to exam view: {}", ui_name);
    global_api::get_instance().navigate_to_view_in_place(ui_name);
}

// ===================== 医生端 =====================

/// 医生首页
#[view("ui/exam/exam_home.ui")]
pub struct ExamHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamHome {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback]
    pub async fn fill_report(&mut self) {
        debug!("exam home: fill report");
        global_api::notification("填写报告", "已打开报告填写页", MessageType::Info, 2000);
    }
    #[callback]
    pub async fn call_number(&mut self) {
        debug!("exam home: call number");
        global_api::notification("叫号", "已呼叫当前排队人员", MessageType::Success, 2000);
    }
}

/// 预约周视图
#[view("ui/exam/exam_appointment.ui")]
pub struct ExamAppointment;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamAppointment {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback] pub async fn goto_exam_appointment_list(&mut self) { nav("ui/exam/exam_appointment_list"); }
    #[callback] pub async fn switch_day(&mut self) { debug!("appointment: switch to day view"); }
    #[callback] pub async fn switch_week(&mut self) { debug!("appointment: switch to week view"); }
    #[callback] pub async fn prev_week(&mut self) { debug!("appointment: previous week"); }
    #[callback] pub async fn next_week(&mut self) { debug!("appointment: next week"); }
}

/// 预约列表表格
#[view("ui/exam/exam_appointment_list.ui")]
pub struct ExamAppointmentList;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamAppointmentList {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
}

/// 我的排班
#[view("ui/exam/exam_schedule.ui")]
pub struct ExamSchedule;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamSchedule {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
}

/// 报告列表
#[view("ui/exam/exam_report.ui")]
pub struct ExamReport;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamReport {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback] pub async fn filter_all(&mut self) { debug!("report: filter all"); }
    #[callback] pub async fn filter_done(&mut self) { debug!("report: filter done"); }
    #[callback] pub async fn filter_undone(&mut self) { debug!("report: filter undone"); }
    #[callback]
    pub async fn view_report(&mut self) {
        debug!("report: view detail");
        global_api::notification("查看报告", "已打开体检报告详情", MessageType::Info, 2000);
    }
}

/// 设置（个人信息）
#[view("ui/exam/exam_settings.ui")]
pub struct ExamSettings;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamSettings {
    #[callback] pub async fn goto_exam_home(&mut self) { nav_in_place("ui/exam/exam_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_schedule(&mut self) { nav("ui/exam/exam_schedule"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback] pub async fn goto_password(&mut self) { debug!("settings: change password"); }
    #[callback] pub async fn goto_logout(&mut self) { debug!("settings: logout"); }
    #[callback]
    pub async fn save_profile(&mut self) {
        debug!("settings: save profile");
        global_api::notification("个人信息", "保存成功", MessageType::Success, 2000);
    }
}

// ===================== 导检员端 =====================

/// 导检员首页（柱状图）
#[view("ui/exam/exam_guide_home.ui")]
pub struct ExamGuideHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamGuideHome {
    #[callback] pub async fn goto_exam_guide_home(&mut self) { nav_in_place("ui/exam/exam_guide_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_personnel(&mut self) { nav("ui/exam/exam_personnel"); }
    #[callback] pub async fn goto_exam_department(&mut self) { nav("ui/exam/exam_department"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
}

/// 人员今日预约
#[view("ui/exam/exam_personnel.ui")]
pub struct ExamPersonnel;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamPersonnel {
    #[callback] pub async fn goto_exam_guide_home(&mut self) { nav_in_place("ui/exam/exam_guide_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_personnel(&mut self) { nav("ui/exam/exam_personnel"); }
    #[callback] pub async fn goto_exam_department(&mut self) { nav("ui/exam/exam_department"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback] pub async fn dispatch(&mut self) { debug!("personnel: dispatch"); }
    #[callback]
    pub async fn start_exam(&mut self) {
        debug!("personnel: start exam");
        global_api::notification("开始体检", "已通知人员开始体检", MessageType::Success, 2000);
    }
    #[callback] pub async fn in_exam(&mut self) { debug!("personnel: exam in progress"); }
    #[callback]
    pub async fn confirm_done(&mut self) {
        debug!("personnel: confirm done");
        global_api::notification("确认完成", "该人员体检已完成", MessageType::Success, 2000);
    }
}

/// 科室排队情况 + 调度弹窗
#[view("ui/exam/exam_department.ui")]
pub struct ExamDepartment;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamDepartment {
    #[callback] pub async fn goto_exam_guide_home(&mut self) { nav_in_place("ui/exam/exam_guide_home"); }
    #[callback] pub async fn goto_exam_appointment(&mut self) { nav("ui/exam/exam_appointment"); }
    #[callback] pub async fn goto_exam_personnel(&mut self) { nav("ui/exam/exam_personnel"); }
    #[callback] pub async fn goto_exam_department(&mut self) { nav("ui/exam/exam_department"); }
    #[callback] pub async fn goto_exam_report(&mut self) { nav("ui/exam/exam_report"); }
    #[callback] pub async fn goto_exam_settings(&mut self) { nav("ui/exam/exam_settings"); }
    #[callback]
    pub async fn confirm_dispatch(&mut self) {
        debug!("department: confirm dispatch");
        global_api::notification("调度", "已将人员调往外科", MessageType::Success, 2000);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn exam_views_are_registered() {
        for name in [
            "ui/exam/exam_home",
            "ui/exam/exam_appointment",
            "ui/exam/exam_appointment_list",
            "ui/exam/exam_schedule",
            "ui/exam/exam_report",
            "ui/exam/exam_settings",
            "ui/exam/exam_guide_home",
            "ui/exam/exam_personnel",
            "ui/exam/exam_department",
        ] {
            let v = global_api::create_view(name)
                .unwrap_or_else(|| panic!("view '{}' not registered", name));
            assert!(!v.get_ui_content().trim().is_empty(), "view '{}' empty content", name);
        }
    }

    #[test]
    fn exam_home_and_guide_are_window_roots() {
        // 首页根为 Window，可独立启动（按规则经 navigate_to_view 新开窗口）；其余页面根为 VLayout。
        assert!(global_api::check_ui_is_window_root("ui/exam/exam_home"));
        assert!(global_api::check_ui_is_window_root("ui/exam/exam_guide_home"));
        assert!(!global_api::check_ui_is_window_root("ui/exam/exam_appointment"));
        assert!(!global_api::check_ui_is_window_root("ui/exam/exam_department"));
    }
}
