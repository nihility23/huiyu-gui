//! 新建项目向导视图（`ui/wizard`，crate 内 `assets/ui/wizard.ui`）——对齐原型屏③。
//!
//! 当前为向导样式还原（步骤条 + 构建套件卡片 + 构建配置 + 项目摘要），交互为占位导航：
//! 取消/上一步回首页，下一步/完成进入工作台。真实项目脚手架生成在后续批次接入。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 新建项目向导视图模型。
#[view("ui/wizard.ui")]
pub struct WizardView {
    /// 底部状态栏文本（`{{status}}`）
    pub status: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WizardView {
    /// 视图创建：初始状态文案。
    async fn on_create(&mut self) {
        debug!("[Wizard] view created");
        self.status = "新建应用项目：选择模板 → 名称与路径 → 构建套件 → 版本控制。".to_string();
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        // 本视图的 nav_* 回调仍供顶部「窗口」菜单项导航使用（非 rail 专用，按实际保留）。
    }

    /// 返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 「取消 / 上一步」（片段沿用 mode_welcome 命名）：返回首页。
    #[callback]
    async fn mode_welcome(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 「下一步 / 完成」（片段沿用 on_menu_new 命名）：进入工作台开始编辑。
    #[callback]
    async fn on_menu_new(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }

    // ===== Activity Bar（pages/activity_bar.ui）导航：当前页（向导）仅刷新，其余原地切换 =====

    #[callback]
    async fn nav_welcome(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }
    #[callback]
    async fn nav_edit(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }
    #[callback]
    async fn nav_designer(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/designer");
    }
    #[callback]
    async fn nav_wizard(&mut self) {}
    #[callback]
    async fn nav_debug(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/debug");
    }
}
