//! 课程中心三区联动示例
//!
//! 演示 core 层新增的**局部子树刷新**能力（`Application::update_region_from_view`）：
//! - `course_home.ui` 为主界面 shell，含固定的 header、左侧插槽 `left_slot`、中央插槽 `center_slot`；
//! - 点击 header 导航（nav_1 / nav_2）→ 仅替换 `left_slot` 与 `center_slot`，header 不刷新；
//! - 点击左侧分类（cat_1 / cat_2 / cat_3）→ 仅替换 `center_slot`，header 与左侧不刷新。
//!
//! 每个区域片段都是一个独立的 `#[view]`，其工厂在 ctor 阶段注册；联动时按 `ui_name`
//! 取出片段 `.ui` 内容，交给 `update_region_from_view` 局部重建目标插槽子树。
//! 片段视图本身从不作为独立窗口渲染，仅用于提供 UI 文本内容。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::huiyu_gui_macros::view;

/// 课程中心主界面（三区联动 shell）
#[view("course/course_home.ui")]
pub struct CourseHome;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CourseHome {
    /// header：切换到「基础课程」——联动刷新左侧栏与中央区，header 自身不刷新
    #[callback]
    pub async fn nav_1(&mut self) {
        debug!("course home: nav_1 -> basic");
        let app = global_api::get_instance();
        app.update_region_from_view("left_slot", "course/left_basic");
        app.update_region_from_view("center_slot", "course/center_basic");
    }

    /// header：切换到「进阶课程」——联动刷新左侧栏与中央区，header 自身不刷新
    #[callback]
    pub async fn nav_2(&mut self) {
        debug!("course home: nav_2 -> advance");
        let app = global_api::get_instance();
        app.update_region_from_view("left_slot", "course/left_advance");
        app.update_region_from_view("center_slot", "course/center_advance");
    }

    /// 左侧分类 1：联动刷新左侧栏（移动高亮）与中央区
    #[callback]
    pub async fn cat_1(&mut self) {
        debug!("course home: cat_1");
        let app = global_api::get_instance();
        app.update_region_from_view("left_slot", "course/left_cat1");
        app.update_region_from_view("center_slot", "course/center_cat1");
    }

    /// 左侧分类 2：联动刷新左侧栏（移动高亮）与中央区
    #[callback]
    pub async fn cat_2(&mut self) {
        debug!("course home: cat_2");
        let app = global_api::get_instance();
        app.update_region_from_view("left_slot", "course/left_cat2");
        app.update_region_from_view("center_slot", "course/center_cat2");
    }

    /// 左侧分类 3：联动刷新左侧栏（移动高亮）与中央区
    #[callback]
    pub async fn cat_3(&mut self) {
        debug!("course home: cat_3");
        let app = global_api::get_instance();
        app.update_region_from_view("left_slot", "course/left_cat3");
        app.update_region_from_view("center_slot", "course/center_cat3");
    }

    /// 中央卡片「立即学习」：弹出通知，不触发任何区域刷新
    #[callback]
    pub async fn open_course(&mut self) {
        debug!("course home: open_course");
        global_api::notification("课程中心", "已加入学习计划", MessageType::Success, 2500);
    }

    /// 返回首页（回到启动时的首页 ac/launcher，当前窗口内原地替换，不新建窗口）
    #[callback]
    pub async fn back_to_launcher(&mut self) {
        debug!("course home: back to launcher");
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
    }
}

// ===================== 区域内容片段（仅提供 .ui 文本，不作为独立界面渲染） =====================

/// 左侧栏片段 · 基础课程分区
#[view("course/left_basic.ui")]
pub struct LeftBasic;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LeftBasic {}

/// 左侧栏片段 · 进阶课程分区
#[view("course/left_advance.ui")]
pub struct LeftAdvance;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LeftAdvance {}

/// 左侧栏片段 · 分类1（高亮「编程开发」，供 cat_1 联动写回 left_slot）
#[view("course/left_cat1.ui")]
pub struct LeftCat1;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LeftCat1 {}

/// 左侧栏片段 · 分类2（高亮「产品设计」，供 cat_2 联动写回 left_slot）
#[view("course/left_cat2.ui")]
pub struct LeftCat2;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LeftCat2 {}

/// 左侧栏片段 · 分类3（高亮「数据科学」，供 cat_3 联动写回 left_slot）
#[view("course/left_cat3.ui")]
pub struct LeftCat3;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LeftCat3 {}

/// 中央区片段 · 基础课程总览
#[view("course/center_basic.ui")]
pub struct CenterBasic;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CenterBasic {}

/// 中央区片段 · 进阶课程总览
#[view("course/center_advance.ui")]
pub struct CenterAdvance;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CenterAdvance {}

/// 中央区片段 · 分类 1
#[view("course/center_cat1.ui")]
pub struct CenterCat1;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CenterCat1 {}

/// 中央区片段 · 分类 2
#[view("course/center_cat2.ui")]
pub struct CenterCat2;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CenterCat2 {}

/// 中央区片段 · 分类 3
#[view("course/center_cat3.ui")]
pub struct CenterCat3;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CenterCat3 {}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn course_views_are_registered() {
        for name in [
            "course/course_home",
            "course/left_basic",
            "course/left_advance",
            "course/left_cat1",
            "course/left_cat2",
            "course/left_cat3",
            "course/center_basic",
            "course/center_advance",
            "course/center_cat1",
            "course/center_cat2",
            "course/center_cat3",
        ] {
            assert!(global_api::create_view(name).is_some(), "view '{}' not registered", name);
        }
    }

    #[test]
    fn course_home_has_slots_and_snippets_parse() {
        let home = global_api::create_view("course/course_home").unwrap();
        let ui = home.get_ui_content();
        assert!(ui.contains("left_slot"), "course_home missing left_slot");
        assert!(ui.contains("center_slot"), "course_home missing center_slot");
        // 每个片段都应能取到非空 UI 内容
        for name in ["course/left_basic", "course/center_cat1"] {
            let v = global_api::create_view(name).unwrap();
            assert!(!v.get_ui_content().trim().is_empty(), "snippet '{}' empty content", name);
        }
    }
}
