//! 示例导航视图模块
//!
//! 提供 6 个基于 DSL `.ui` 文件搭建的示例界面，界面之间通过顶部导航栏按钮切换：
//! - `examples_home`  : 起始导航页（Window 根，唯一入口）
//! - `learning_home`  : 在线学习平台首页
//! - `student_form`   : 新增学生表单
//! - `course_list`    : 课程卡片列表
//! - `library`        : 图书馆书籍网格
//! - `course_detail`  : 课程详情页
//!
//! 除起始页 `examples_home` 外，其余界面均以 `VLayout` 为根（非 Window），
//! 通过 `Application::navigate_to_view` 在当前窗口内原地替换内容实现切换，不会重复弹窗。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 导航到指定示例视图（当前窗口内原地替换）
fn nav(ui_name: &str) {
    debug!("navigate to example view: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 起始导航页视图模型
#[view("ac/examples_home.ui")]
pub struct ExamplesHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ExamplesHome {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
    #[callback]
    pub async fn goto_course_home(&mut self) { nav("course/course_home"); }
    #[callback]
    pub async fn goto_all_components(&mut self) { nav("ac/all_components"); }
    #[callback]
    pub async fn goto_exam_home(&mut self) { nav("exam/exam_home"); }
    #[callback]
    pub async fn goto_exam_guide_home(&mut self) { nav("exam/exam_guide_home"); }
    #[callback]
    pub async fn goto_appointment_home(&mut self) { nav("appointment/appointment_home"); }
}

/// 在线学习平台首页视图模型
#[view("course/learning_home.ui")]
pub struct LearningHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LearningHome {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
}

/// 新增学生表单视图模型
#[view("course/student_form.ui")]
pub struct StudentForm;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl StudentForm {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
    #[callback]
    pub async fn reset_form(&mut self) { debug!("student form reset"); }
    #[callback]
    pub async fn save_student(&mut self) { debug!("student form saved"); }
}

/// 课程卡片列表视图模型
#[view("course/course_list.ui")]
pub struct CourseList;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CourseList {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
    #[callback]
    pub async fn select_menu(&mut self) { debug!("course menu selected"); }
}

/// 图书馆书籍网格视图模型
#[view("course/library.ui")]
pub struct Library;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl Library {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
    #[callback]
    pub async fn search_book(&mut self) { debug!("library search"); }
}

/// 课程详情视图模型
#[view("course/course_detail.ui")]
pub struct CourseDetail;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CourseDetail {
    #[callback]
    pub async fn goto_learning_home(&mut self) { nav("course/learning_home"); }
    #[callback]
    pub async fn goto_student_form(&mut self) { nav("course/student_form"); }
    #[callback]
    pub async fn goto_course_list(&mut self) { nav("course/course_list"); }
    #[callback]
    pub async fn goto_library(&mut self) { nav("course/library"); }
    #[callback]
    pub async fn goto_course_detail(&mut self) { nav("course/course_detail"); }
    #[callback]
    pub async fn enroll_course(&mut self) { debug!("course enroll"); }
    #[callback]
    pub async fn favorite_course(&mut self) { debug!("course favorite"); }
}
