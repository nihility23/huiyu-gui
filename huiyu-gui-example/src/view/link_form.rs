//! Link / Form 组件示例视图
//!
//! 演示 `Link` 文字链接的多种语义类型与交互态，以及 `Form`/`FormItem` 的
//! 标签布局与规则校验：字段失焦/修改时自动校验，配合提交/重置/清除命令式 API。
//! 注：示例主体不使用 ScrollView，以保证 FormItem 及其字段控件注册进主 WidgetRegistry。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_macros::view;

/// Link / Form 示例视图模型
#[view("link_form.ui")]
pub struct LinkForm;

#[huiyu_gui_macros::view_impl]
impl LinkForm {
    /// 返回示例导航首页（在当前窗口内原地替换，不新建窗口）
    #[callback]
    pub async fn goto_examples_home(&mut self) {
        debug!("navigate to examples_home");
        Application::get_instance().navigate_to_view_in_place("examples_home");
    }

    /// Link 点击回调（演示用，仅记录日志）
    #[callback]
    pub async fn on_link_click(&mut self) {
        debug!("[link_form] Link clicked");
    }

    /// 提交：对全部字段执行校验，返回是否整体通过
    #[callback]
    pub async fn on_submit(&mut self) {
        let ok = WidgetFactory::validate_form_by_ui_name(&self.ui_name);
        debug!("[link_form] validate result = {}", ok);
    }

    /// 重置：所有字段还原初始值并清除错误
    #[callback]
    pub async fn on_reset(&mut self) {
        WidgetFactory::reset_form_fields_by_ui_name(&self.ui_name);
        debug!("[link_form] fields reset");
    }

    /// 清除校验：仅清除错误提示，保留字段值
    #[callback]
    pub async fn on_clear(&mut self) {
        WidgetFactory::clear_form_validate_by_ui_name(&self.ui_name);
        debug!("[link_form] validation cleared");
    }
}
