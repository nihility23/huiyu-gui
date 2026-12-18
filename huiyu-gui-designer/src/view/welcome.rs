//! Huiyu Studio · 首页（欢迎 / 主页）视图 —— `ui/welcome`（`assets/ui/welcome.ui`）。
//!
//! 应用启动视图（`app_main! start_view = "ui/welcome"`）。全屏欢迎页占满窗口主体，
//! 不显示工作台的左侧项目树 / 右侧属性栏。用户在此「新建项目 / 打开项目 / 打开最近项目 / 示例」
//! 后，经 [`WelcomeView::goto_workbench`] 把待打开工程根携带进框架导航上下文并
//! `navigate_to_view_in_place_with("ui/main", ...)`
//! 原地切换到工作台视图（[`crate::view::workbench::WorkbenchView`]），工作台 `on_create` 消费工程根、
//! 展示左侧项目树。首页 ↔ 工作台 复用同一窗口（两视图根均为 `Window`，走原地导航不另开新窗）。
//!
//! 布局对齐原型屏⑤「欢迎页」：左导航（欢迎/项目管理/示例与教程/更新与公告/社区与文档 + 最近会话）
//! | 右内容区（快速入口卡 + 最近项目 + 示例与教程），主体经 `Include{pages/home.ui}` 内联烤入。

use tracing::debug;
use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::common::global_api;
use huiyu_gui::common::value;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project::{self, OpenFileItem};

/// 首页视图模型。字段须覆盖 `welcome.ui` 及其 Include 的 `pages/home.ui` 中全部 `{{占位符}}`：
/// - `home_status`：底部状态栏文本（`{{home_status}}`）
/// - `recent_projects`：最近项目 / 最近会话列表（`{{recent_projects}}`，两处 List 共用）
#[view("ui/welcome.ui")]
pub struct WelcomeView {
    /// 底部状态栏提示文本（`{{home_status}}`）。
    pub home_status: String,
    /// 最近项目列表（`{{recent_projects}}`，绑定左导航「最近会话」与右内容「最近项目」两处 List）。
    pub recent_projects: Vec<OpenFileItem>,
}

impl WelcomeView {
    /// 打开工作台：把 `root`（空 = 当前工作目录）作为待打开工程根携带进导航上下文，
    /// 经框架 `navigate_to_view_in_place_with` 一步写入并原地导航到 `ui/main`；
    /// 工作台 `on_create` 经 [`project::take_pending_project_root`] 消费该根并扫描项目树。
    fn goto_workbench(&mut self, root: &str) {
        let root = if root.trim().is_empty() {
            std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| ".".to_string())
        } else {
            root.trim().to_string()
        };
        debug!("[Welcome] 切换工作台，工程根 = {}", root);
        global_api::get_instance()
            .navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WelcomeView {
    /// 视图创建：初始状态栏提示 + 播种最近项目（工作区内真实 crate 目录，相对运行 cwd）。
    async fn on_create(&mut self) {
        debug!("[Welcome] view created");
        self.home_status = "选择「新建项目 / 打开项目」，或从下方「最近项目 / 示例」开始。".to_string();
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护，
        // 本视图无需再维护 nav_bg_* 底色字段。
        // 演示数据对齐原型⑤：名称 + 类型芯片（Rust/.ui）+ 相对时间；path 为可打开的真实工程根。
        self.recent_projects = vec![
            OpenFileItem::with_meta("huiyu-gui-designer（界面设计器）", "huiyu-gui-designer", "Rust", "今天 10:24"),
            OpenFileItem::with_meta("huiyu-gui-example（组件示例集）", "huiyu-gui-example", "Rust", "昨天 18:02"),
            OpenFileItem::with_meta("huiyu-gui-core（GUI 框架核心）", "huiyu-gui-core", "Rust", "3 天前"),
        ];
    }

    // ===== 菜单 / 快速入口卡：新建 / 打开 / 退出 / 关于 =====

    #[callback]
    async fn on_menu_new(&mut self) {
        // 新建项目：进入新建项目向导（ui/wizard）。
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    #[callback]
    async fn on_menu_open(&mut self) {
        // 打开项目：弹出原生目录选择器（系统文件管理器），选中目录作为工程根进入工作台；
        // 用户取消则停留首页并提示，不做导航（对齐原型 openOpenDialog 的「浏览磁盘…」真实语义）。
        match global_api::pick_folder("选择要打开的项目文件夹").await {
            Some(root) => self.goto_workbench(&root),
            None => {
                self.home_status = "已取消打开：未选择项目文件夹。".to_string();
            }
        }
    }
    #[callback]
    async fn on_menu_exit(&mut self) {
        let wid = Application::get_current_window_id().unwrap_or(0);
        Application::close_window(wid);
    }
    #[callback]
    async fn on_menu_about(&mut self) {
        self.home_status = "Huiyu-gui-designer · 基于 Huiyu GUI 的跨平台界面设计器 · 版本 1.0".to_string();
    }
    /// 仅工作台可用的菜单项在欢迎页已一律 `enabled: false`（见 welcome.ui），点击被菜单拦截、
    /// 不进回调。此函数仅作为 DSL `@click` 的兜底存档（若将来某项漏配 enabled 也不刷
    /// Unhandled callback），只写 debug 日志、不再改状态栏摆出「点了却像能用的样子」。
    #[callback]
    async fn on_menu_todo(&mut self) {
        debug!("[Welcome] 已禁用菜单项被触发（应检查 welcome.ui 的 enabled:false）");
    }

    /// 欢迎页快捷键统一入口（`@globalkeydown` 在 welcome.ui 根容器）：只处理菜单里仍启用并
    /// 承诺了 `shortcut:` 的 5 项，编码沿用框架 `combo_key_label` 口径，由
    /// `menu_shortcut_hints_are_all_bound_in_key_handlers` 门禁钉住两侧一致。
    #[callback]
    async fn on_welcome_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        match k {
            "Ctrl+n" | "3" => self.on_menu_new().await,
            "Ctrl+o" => self.on_menu_open().await,
            "Ctrl+q" => self.on_menu_exit().await,
            "5" => self.wl_welcome().await,
            _ => {}
        }
    }

    // ===== 左导航栏：欢迎 / 项目管理 / 示例与教程 / 更新与公告 / 社区与文档 =====

    /// 「欢迎」：已在首页，更新状态栏提示。
    #[callback]
    async fn wl_welcome(&mut self) {
        self.home_status = "欢迎 · 新建项目、打开项目，或从示例开始。".to_string();
    }
    /// 「项目管理」/「打开最近项目」/「查看全部」：进入工作台（当前目录）。
    #[callback]
    async fn wl_projects(&mut self) {
        self.goto_workbench("");
    }
    /// 「示例与教程」/「浏览全部示例」：打开示例工程进入工作台。
    #[callback]
    async fn wl_examples(&mut self) {
        self.goto_workbench("huiyu-gui-example");
    }
    /// 「更新与公告」：报告构建期注入的真实 crate 版本（不发起在线更新检查、不谎报「最新」）。
    #[callback]
    async fn wl_updates(&mut self) {
        self.home_status = format!(
            "更新与公告 · Huiyu-gui-designer v{}（构建版本；在线更新检查未接入）。",
            env!("CARGO_PKG_VERSION")
        );
    }
    /// 「社区与文档」：给出本仓内可读的真实文档入口路径（当前平台无 open_url，不做伪跳转）。
    #[callback]
    async fn wl_community(&mut self) {
        self.home_status =
            "社区与文档 · 离线文档见工作区 ReadMe.md 与 documents/zh/；在线入口待平台提供 open_url 后接入。".to_string();
    }

    // ===== 列表 / 卡片点击 =====

    /// 最近项目 / 最近会话点击（两处 List 共用）：按 index 取路径，打开并进入工作台。
    #[callback]
    async fn open_recent(&mut self, index: usize, _item_value: value::ItemValue<OpenFileItem>) {
        let path = match self.recent_projects.get(index) {
            Some(p) => p.path.clone(),
            None => return,
        };
        self.goto_workbench(&path);
    }
    /// 示例与教程卡网格点击：打开示例工程进入工作台。
    #[callback]
    async fn open_example_card(&mut self) {
        self.goto_workbench("huiyu-gui-example");
    }
}
