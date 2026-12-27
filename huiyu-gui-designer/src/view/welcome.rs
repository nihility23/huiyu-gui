//! Huiyu Studio · 简约欢迎首页视图 —— `ui/welcome`（`assets/ui/welcome.ui`）。
//!
//! 应用启动视图（`app_main! start_view = "ui/welcome"`）。仅保留「新建项目 / 打开项目 /
//! 最近项目 / 退出」四个真实入口，语义色从当前护眼主题派生，与工作台一致。
//! 经 `goto_workbench` 把工程根放进导航上下文并原地切到 `ui/main`。

use tracing::debug;
use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::common::global_api;
use huiyu_gui::common::value;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project::{self, OpenFileItem};
use crate::theme_colors;

/// 首页视图模型（字段覆盖 `welcome.ui` 的全部 `{{占位符}}`）。
#[view("ui/welcome.ui")]
pub struct WelcomeView {
    /// 底部状态栏提示（`{{home_status}}`）。
    pub home_status: String,
    /// 最近项目列表（`{{recent_projects}}`）。
    pub recent_projects: Vec<OpenFileItem>,
    /// 语义色（跟随 5 套护眼主题）。
    pub c_bg: String,
    pub c_panel: String,
    pub c_panel2: String,
    pub c_border: String,
    pub c_text: String,
    pub c_text_muted: String,
    pub c_accent: String,
    pub c_on_accent: String,
    pub c_skin_name: String,
}

impl WelcomeView {
    /// 从当前 Theme 刷新语义色与主题名。
    fn refresh_theme_colors(&mut self) {
        let c = theme_colors::current();
        self.c_bg = c.bg;
        self.c_panel = c.panel;
        self.c_panel2 = c.panel2;
        self.c_border = c.border;
        self.c_text = c.text;
        self.c_text_muted = c.muted;
        self.c_accent = c.accent;
        self.c_on_accent = c.on_accent;
        let skin = crate::theme_skins::current();
        self.c_skin_name = format!("Huiyu GUI {} · {}", env!("CARGO_PKG_VERSION"), crate::theme_skins::display_name(skin));
    }

    /// 打开工作台：只接受用户明确选择的真实工程根，绝不回退当前工作目录（避免误开设计器源码）。
    fn goto_workbench(&mut self, root: &str) {
        let root = root.trim();
        if root.is_empty() || !std::path::Path::new(root).is_dir() {
            self.home_status = "请通过「打开项目」选择真实的项目文件夹。".to_string();
            return;
        }
        let root = project::canonical_root_str(root);
        project::remember_project_root(&root);
        debug!("[Welcome] 切换工作台，工程根 = {}", root);
        if !project::has_project_marker(std::path::Path::new(&root)) {
            self.home_status = format!("已打开目录 {}（未发现 Cargo.toml / .ui，可按目录浏览）", root);
        }
        global_api::get_instance()
            .navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WelcomeView {
    /// 视图创建：刷新主题色并加载最近项目（工作区内真实目录）。
    async fn on_create(&mut self) {
        debug!("[Welcome] view created");
        self.refresh_theme_colors();
        self.home_status = "新建项目或选择真实项目目录打开".to_string();
        // 最近项目只列出用户实际打开/创建过的绝对路径工程，绝不预置设计器自身源码目录。
        self.recent_projects = project::load_recent_roots()
            .into_iter()
            .map(|root| {
                let name = std::path::Path::new(&root)
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| root.clone());
                OpenFileItem::with_meta(&name, &root, "项目", "最近")
            })
            .collect();
    }

    #[callback]
    async fn on_menu_new(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }

    #[callback]
    async fn on_menu_open(&mut self) {
        match global_api::pick_folder("选择要打开的项目文件夹").await {
            Some(root) => self.goto_workbench(&root),
            None => {
                self.home_status = "已取消打开：未选择项目文件夹。".to_string();
            }
        }
    }

    /// 欢迎页「打开项目」别名（若 DSL 使用此回调名）。
    #[callback]
    async fn open_project(&mut self) {
        self.on_menu_open().await;
    }

    #[callback]
    async fn on_menu_exit(&mut self) {
        let wid = Application::get_current_window_id().unwrap_or(0);
        Application::close_window(wid);
    }

    #[callback]
    async fn on_menu_about(&mut self) {
        self.home_status = format!("Huiyu-gui-designer v{}", env!("CARGO_PKG_VERSION"));
    }

    /// DSL 遗留回调兜底（欢迎页已去掉全部禁用菜单项）。
    #[callback]
    async fn on_menu_todo(&mut self) {
        debug!("[Welcome] on_menu_todo");
    }

    /// 快捷键：Ctrl+N 新建 / Ctrl+O 打开 / Ctrl+Q 退出。
    #[callback]
    async fn on_welcome_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        match k {
            "Ctrl+n" | "3" => self.on_menu_new().await,
            "Ctrl+o" => self.on_menu_open().await,
            "Ctrl+q" => self.on_menu_exit().await,
            _ => {}
        }
    }

    #[callback]
    async fn wl_welcome(&mut self) {
        self.home_status = "欢迎 · 新建项目或打开已有工程".to_string();
    }

    #[callback]
    async fn wl_projects(&mut self) {
        self.on_menu_open().await;
    }

    #[callback]
    async fn wl_examples(&mut self) {
        self.on_menu_open().await;
    }

    #[callback]
    async fn wl_updates(&mut self) {
        self.home_status = format!("Huiyu-gui-designer v{}（离线版本）", env!("CARGO_PKG_VERSION"));
    }

    #[callback]
    async fn wl_community(&mut self) {
        self.home_status = "离线文档见工作区 ReadMe.md 与 documents/zh/".to_string();
    }

    /// 最近项目点击：按 index 取路径进入工作台。
    #[callback]
    async fn open_recent(&mut self, index: usize, _item_value: value::ItemValue<OpenFileItem>) {
        let path = match self.recent_projects.get(index) {
            Some(p) => p.path.clone(),
            None => return,
        };
        self.goto_workbench(&path);
    }

    #[callback]
    async fn open_example_card(&mut self) {
        self.on_menu_open().await;
    }
}
