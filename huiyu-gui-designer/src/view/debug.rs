//! 调试模式视图（`ui/debug`，crate 内 `assets/ui/debug.ui`）——对齐原型屏④。
//!
//! 当前为调试界面样式还原（工具条 + 调用栈/断点 + 只读代码 + 表达式/变量），数据为占位演示；
//! 真实调试后端（DAP/CDB）接入留待后续阶段。由工作台经 `navigate_to_view_in_place("ui/debug")` 原地进入。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 调试视图展示的当前挂起文档（占位演示源码，真实接入后取当前断点文件）。
const DEBUG_SAMPLE: &str = r#"fn main() {
    let mut count = 0;
    for i in 0..10 {
        count += i;          // ← 断点：device.rs 行 241
    }
    println!("sum = {count}");
}
"#;

/// 调试模式视图模型。
#[view("ui/debug.ui")]
pub struct DebugView {
    /// 状态栏 / 工具条状态文本（`{{status_label}}`）
    pub status_label: String,
    /// 当前展示文档语言（`{{current_code_lang}}`）
    pub current_code_lang: String,
    /// 当前展示文档文本（`{{current_code_text}}`，只读）
    pub current_code_text: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DebugView {
    /// 视图创建：播种占位文档与初始状态。
    async fn on_create(&mut self) {
        debug!("[Debug] view created");
        self.current_code_text = DEBUG_SAMPLE.to_string();
        self.current_code_lang = "rust".to_string();
        self.status_label = "调试已停止 · 点 ▶ 启动附加到运行中的示例进程".to_string();
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        // 本视图的 nav_* 回调仍供顶部「视图」菜单项导航使用（非 rail 专用，按实际保留）。
    }

    /// 原地切回工作台（`ui/main`）。
    #[callback]
    async fn back_to_workbench(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }

    /// 原地返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    // ===== Activity Bar（pages/activity_bar.ui）导航：当前页（调试）仅刷新，其余原地切换 =====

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
    async fn nav_wizard(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    #[callback]
    async fn nav_debug(&mut self) {}

    /// 启动 / 继续调试（占位）。
    #[callback]
    async fn on_run(&mut self) {
        self.status_label = "调试运行中 · 断点：device.rs:241（占位，未附加真实后端）".to_string();
    }

    /// 停止调试（占位）。
    #[callback]
    async fn on_stop(&mut self) {
        self.status_label = "调试已停止".to_string();
    }
}
