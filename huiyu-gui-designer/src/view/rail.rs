//! 框架常驻导航层（Rail / Activity Bar）视图 —— `ui/rail`（`assets/ui/rail.ui`）。
//!
//! 这是**全仓唯一**持有 5 个导航回调（`nav_welcome/nav_edit/nav_designer/nav_wizard/nav_debug`）之处，
//! 取代旧版「5 个根视图各 `Include` 一份 activity_bar + 各写 5 字段 5 回调」的 25+25 样板。
//!
//! 本视图由框架独占（见 `global_api::set_persistent_layer` 与 `WidgetFactory::ensure_persistent_layer`）：
//! 首次有真实窗口尺寸时惰性构建，此后跨 `navigate_to_view` **不销毁**，默认停靠窗口左侧 48px 条带。
//! M15·C3：条带里的两个把手（`layer-dock`/`layer-strip`）由框架直接消化——拖顶部把手换边、
//! 拖底部把手改厚度，本视图无需为此写任何回调。把手在 rail.ui 里被做成**无文案、与条带同色**
//! 的隐形热区（原型 modeRail 没有这两处文字），只保留可拖能力。
//! 当前项高亮由内建 `:active` 状态驱动——导航时框架经 `sync_persistent_active(内容 ui_name)`
//! 把对应按钮在 `active-group: "nav"` 内置为 active，本视图模型无需任何底色字段。

use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project;

/// 常驻导航层视图模型。rail.ui 中各按钮用静态底色 + `:active` 高亮，无 `{{占位符}}`，故无字段。
#[view("ui/rail.ui")]
pub struct RailView {}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl RailView {
    // ===== Activity Bar 导航：点击原地切换到对应根视图（当前项高亮由框架 sync_persistent_active 维护）=====

    /// 「欢迎」：切换到欢迎页。
    #[callback]
    async fn nav_welcome(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }
    /// 「编辑」：切换到工作台。
    #[callback]
    async fn nav_edit(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }
    /// 「设计」：切换到设计模式。
    #[callback]
    async fn nav_designer(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/designer");
    }
    /// 「向导」：切换到新建项目向导。
    #[callback]
    async fn nav_wizard(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    /// 「调试」：M22 起**不再打开独立页 `ui/debug`**——带 [`project::PENDING_DEBUG_KEY`] 信号
    /// 切到工作台（`ui/main`，原地导航必重建），工作台 `on_create` 消费该信号后在编辑视图内
    /// 就地进入调试态：输出面板切「调试控制台」并显现「▶运行/■停止/执行器」调试工具条。
    #[callback]
    async fn nav_debug(&mut self) {
        global_api::get_instance().navigate_to_view_in_place_with("ui/main", project::PENDING_DEBUG_KEY, "1");
    }
}
