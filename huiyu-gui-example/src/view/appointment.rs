//! 预约挂号管理后台示例（七尾医疗服务后台）
//!
//! 基于 DSL `.ui` 文件搭建的多页面医院挂号管理后台，共 8 个页面：
//!
//! - `appointment/appointment_home`            : 首页仪表盘（Window 根，统计卡 + 柱状/趋势图 + 实时表格）
//! - `appointment/appointment_detail`          : 挂号详情（患者信息 + 预约信息）
//! - `appointment/appointment_schedule`        : 医生排班（周视图表格 + 分页）
//! - `appointment/appointment_schedule_detail` : 排班详情弹窗（左侧信息 + 月历）
//! - `appointment/appointment_schedule_setting`: 排班设置弹窗（接诊开关 + 月历）
//! - `appointment/appointment_doctor_form`     : 新增医生信息表单
//! - `appointment/appointment_dept_form`       : 新增科室信息表单
//! - `appointment/appointment_notice_form`     : 新增消息公告表单（富文本）
//!
//! 导航约定：首页 `appointment_home` 根为 `Window`，通过 `navigate_to_view_in_place`
//! 复用当前窗口返回；其余页面根为 `VLayout`，通过 `navigate_to_view` 原地替换内容。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::huiyu_gui_macros::view;

/// 导航到指定视图（目标为 VLayout 根时在当前窗口内原地替换）
fn nav(ui_name: &str) {
    debug!("navigate to appointment view: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 返回首页（目标为 Window 根，复用当前窗口不新建窗口）
fn nav_home(ui_name: &str) {
    debug!("navigate in place to appointment home: {}", ui_name);
    global_api::get_instance().navigate_to_view_in_place(ui_name);
}

/// 弹出"功能开发中"提示（用于尚未实现的菜单项）
fn todo(title: &str) {
    debug!("appointment todo: {}", title);
    global_api::notification(title, "该功能模块为静态示例，暂未接入", MessageType::Info, 1800);
}

// ===================== 首页（Window 根） =====================

#[view("appointment/appointment_home.ui")]
pub struct AppointmentHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentHome {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn back_to_launcher(&mut self) { nav_home("ac/launcher"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
}

// ===================== 挂号详情 =====================

#[view("appointment/appointment_detail.ui")]
pub struct AppointmentDetail;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentDetail {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_schedule(&mut self) { nav("appointment/appointment_schedule"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_nucleic(&mut self) { todo("预约核酸检测"); }
    #[callback] pub async fn goto_physical(&mut self) { todo("预约体检"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
    #[callback]
    pub async fn save_detail(&mut self) {
        debug!("appointment detail: save");
        global_api::notification("挂号详情", "保存成功", MessageType::Success, 2000);
    }
}

// ===================== 医生排班 =====================

#[view("appointment/appointment_schedule.ui")]
pub struct AppointmentSchedule;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentSchedule {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_schedule(&mut self) { nav("appointment/appointment_schedule"); }
    #[callback] pub async fn goto_appointment_schedule_detail(&mut self) { nav("appointment/appointment_schedule_detail"); }
    #[callback] pub async fn goto_appointment_schedule_setting(&mut self) { nav("appointment/appointment_schedule_setting"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_nucleic(&mut self) { todo("预约核酸检测"); }
    #[callback] pub async fn goto_physical(&mut self) { todo("预约体检"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
    #[callback] pub async fn prev_week(&mut self) { todo("上一周"); }
    #[callback] pub async fn this_week(&mut self) { todo("本周"); }
    #[callback] pub async fn next_week(&mut self) { todo("下一周"); }
    #[callback] pub async fn search(&mut self) { todo("搜索"); }
    #[callback] pub async fn prev_page(&mut self) { todo("上一页"); }
    #[callback] pub async fn page_1(&mut self) { todo("第 1 页"); }
    #[callback] pub async fn page_2(&mut self) { todo("第 2 页"); }
    #[callback] pub async fn page_3(&mut self) { todo("第 3 页"); }
    #[callback] pub async fn page_10(&mut self) { todo("第 10 页"); }
    #[callback] pub async fn next_page(&mut self) { todo("下一页"); }
    #[callback] pub async fn goto_page(&mut self) { todo("跳转页码"); }
}

// ===================== 排班详情弹窗 =====================

#[view("appointment/appointment_schedule_detail.ui")]
pub struct AppointmentScheduleDetail;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentScheduleDetail {
    #[callback] pub async fn goto_appointment_schedule(&mut self) { nav("appointment/appointment_schedule"); }
    #[callback] pub async fn goto_appointment_schedule_setting(&mut self) { nav("appointment/appointment_schedule_setting"); }
    #[callback]
    pub async fn close_reservation(&mut self) {
        debug!("schedule detail: close reservation");
        global_api::notification("关闭预约", "已关闭该医生当日预约", MessageType::Warning, 2000);
    }
}

// ===================== 排班设置弹窗 =====================

#[view("appointment/appointment_schedule_setting.ui")]
pub struct AppointmentScheduleSetting;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentScheduleSetting {
    #[callback] pub async fn goto_appointment_schedule(&mut self) { nav("appointment/appointment_schedule"); }
    #[callback]
    pub async fn save_setting(&mut self) {
        debug!("schedule setting: save");
        global_api::notification("排班设置", "保存成功", MessageType::Success, 2000);
    }
}

// ===================== 新增医生信息 =====================

#[view("appointment/appointment_doctor_form.ui")]
pub struct AppointmentDoctorForm;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentDoctorForm {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_dept_form(&mut self) { nav("appointment/appointment_dept_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn goto_package(&mut self) { todo("体检套餐管理"); }
    #[callback] pub async fn goto_baike(&mut self) { todo("健康百科"); }
    #[callback] pub async fn goto_guide(&mut self) { todo("就诊指南"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
    #[callback]
    pub async fn save_doctor(&mut self) {
        debug!("doctor form: save");
        global_api::notification("医生信息", "保存成功", MessageType::Success, 2000);
    }
    #[callback] pub async fn cancel_doctor(&mut self) { nav("appointment/appointment_doctor_form"); }
}

// ===================== 新增科室信息 =====================

#[view("appointment/appointment_dept_form.ui")]
pub struct AppointmentDeptForm;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentDeptForm {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_dept_form(&mut self) { nav("appointment/appointment_dept_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn goto_package(&mut self) { todo("体检套餐管理"); }
    #[callback] pub async fn goto_baike(&mut self) { todo("健康百科"); }
    #[callback] pub async fn goto_guide(&mut self) { todo("就诊指南"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
    #[callback]
    pub async fn save_dept(&mut self) {
        debug!("dept form: save");
        global_api::notification("科室信息", "保存成功", MessageType::Success, 2000);
    }
    #[callback] pub async fn cancel_dept(&mut self) { nav("appointment/appointment_dept_form"); }
}

// ===================== 新增消息公告 =====================

#[view("appointment/appointment_notice_form.ui")]
pub struct AppointmentNoticeForm;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AppointmentNoticeForm {
    #[callback] pub async fn goto_appointment_home(&mut self) { nav_home("appointment/appointment_home"); }
    #[callback] pub async fn goto_appointment_detail(&mut self) { nav("appointment/appointment_detail"); }
    #[callback] pub async fn goto_appointment_doctor_form(&mut self) { nav("appointment/appointment_doctor_form"); }
    #[callback] pub async fn goto_appointment_notice_form(&mut self) { nav("appointment/appointment_notice_form"); }
    #[callback] pub async fn goto_fee(&mut self) { todo("费用管理"); }
    #[callback] pub async fn goto_admin(&mut self) { todo("管理员管理"); }
    #[callback] pub async fn goto_role(&mut self) { todo("角色管理"); }
    #[callback] pub async fn goto_title(&mut self) { todo("职称管理"); }
    #[callback] pub async fn goto_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn rich_tool(&mut self) { todo("富文本工具"); }
    #[callback] pub async fn on_account_profile(&mut self) { todo("个人中心"); }
    #[callback] pub async fn on_account_password(&mut self) { todo("修改密码"); }
    #[callback] pub async fn on_account_logout(&mut self) { todo("退出登录"); }
    #[callback]
    pub async fn save_notice(&mut self) {
        debug!("notice form: save");
        global_api::notification("消息公告", "发布成功", MessageType::Success, 2000);
    }
    #[callback] pub async fn cancel_notice(&mut self) { nav("appointment/appointment_notice_form"); }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn appointment_views_are_registered() {
        for name in [
            "appointment/appointment_home",
            "appointment/appointment_detail",
            "appointment/appointment_schedule",
            "appointment/appointment_schedule_detail",
            "appointment/appointment_schedule_setting",
            "appointment/appointment_doctor_form",
            "appointment/appointment_dept_form",
            "appointment/appointment_notice_form",
        ] {
            let v = global_api::create_view(name)
                .unwrap_or_else(|| panic!("view '{}' not registered", name));
            assert!(!v.get_ui_content().trim().is_empty(), "view '{}' empty content", name);
        }
    }

    #[test]
    fn appointment_home_is_window_root() {
        // 首页根为 Window，可独立启动；其余页面根为 VLayout，原地替换。
        assert!(global_api::check_ui_is_window_root("appointment/appointment_home"));
        assert!(!global_api::check_ui_is_window_root("appointment/appointment_detail"));
        assert!(!global_api::check_ui_is_window_root("appointment/appointment_schedule"));
        assert!(!global_api::check_ui_is_window_root("appointment/appointment_notice_form"));
    }
}
