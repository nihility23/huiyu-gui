//! 新建项目真实落盘脚手架（简约版 0.1.8）。
//!
//! 支持两类可直接 `cargo run` 的工程：
//! - [`ProjectKind::Console`]：零 GUI 依赖的控制台项目，输出 `Hello, world!`；
//! - [`ProjectKind::Gui`]：基于 `huiyu-gui` 与 `.ui` DSL 的桌面应用。
//!
//! 创建前预检（名称合法 / 目录不冲突），绝不覆盖既有工程。

use std::path::{Path, PathBuf};

/// 项目类型（新建向导二选一）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectKind {
    Console,
    Gui,
}

impl ProjectKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Console => "控制台项目",
            Self::Gui => "HuiyuGUI 项目",
        }
    }

    pub fn from_id(id: &str) -> Self {
        if id == "gui" || id == "huiyugui" {
            Self::Gui
        } else {
            Self::Console
        }
    }
}

/// 框架门面 crate 的绝对路径（designer 与门面同处 workspace）。
fn framework_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("huiyu-gui")
}

/// 项目名预检：仅允许 ASCII 字母/数字/下划线/连字符，且不以数字开头。
pub fn validate_name(name: &str) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("项目名称不能为空".into());
    }
    if n.len() > 64 {
        return Err("项目名称过长（上限 64 字符）".into());
    }
    let mut chars = n.chars();
    let first = chars.next().unwrap();
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err("项目名称须以字母或下划线开头".into());
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err("项目名称仅允许字母、数字、下划线与连字符".into());
    }
    Ok(())
}

/// 目标目录预检：不存在或为空目录才可创建（绝不覆盖既有工程）。
pub fn validate_target(root: &Path) -> Result<(), String> {
    if root.exists() {
        if !root.is_dir() {
            return Err(format!("目标路径不是目录：{}", root.display()));
        }
        let mut entries = std::fs::read_dir(root)
            .map_err(|e| format!("无法读取目标目录：{}", e))?;
        if entries.next().is_some() {
            return Err(format!("目标目录非空，已拒绝覆盖：{}", root.display()));
        }
    }
    Ok(())
}

/// 按类型创建真实工程脚手架，返回工程根路径。
pub fn create_project(root: &Path, name: &str, kind: ProjectKind) -> Result<PathBuf, String> {
    let name = name.trim();
    validate_name(name)?;
    validate_target(root)?;
    let src = root.join("src");
    std::fs::create_dir_all(&src).map_err(|e| format!("创建 src 失败：{}", e))?;

    let manifest = match kind {
        ProjectKind::Console => format!(
            r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "{name}"
path = "src/main.rs"
"#,
            name = name
        ),
        ProjectKind::Gui => {
            let fw = framework_dir();
            if !fw.join("Cargo.toml").is_file() {
                return Err(format!("未找到框架门面 crate：{}", fw.display()));
            }
            format!(
                r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[dependencies]
huiyu-gui = {{ path = "{fw}" }}
tracing = "0.1.44"
"#,
                name = name,
                fw = fw.to_string_lossy().replace('\\', "/"),
            )
        }
    };
    std::fs::write(root.join("Cargo.toml"), manifest)
        .map_err(|e| format!("写入 Cargo.toml 失败：{}", e))?;

    let main_rs = match kind {
        ProjectKind::Console => "fn main() {\n    println!(\"Hello, world!\");\n}\n".to_string(),
        ProjectKind::Gui => r#"//! 由 Huiyu Studio 新建项目向导生成。
//! `assets/ui/main.ui` 中的 `@click: "on_refresh"` 与下方 `#[callback] async fn on_refresh`
//! 一一对应：在设计器中点「事件 / 回调」行或按 F12 可在此快速定位。
use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::theme::{set_theme_by_type, ThemeType};
use huiyu_gui::huiyu_gui_macros::{view, view_impl};

#[view("ui/main.ui")]
pub struct MainView {
    /// 状态提示（`{{status_text}}` 绑定界面 Label）
    pub status_text: String,
}

#[view_impl]
impl MainView {
    #[callback]
    async fn on_create(&mut self) {
        self.status_text = "就绪：点击「刷新数据」试试回调关联".to_string();
    }

    #[callback]
    async fn on_refresh(&mut self) {
        self.status_text = "已刷新数据".to_string();
        global_api::notification("提示", "on_refresh 回调已触发", MessageType::Success, 1800);
    }
}

fn configure(_app: &mut Application) {
    set_theme_by_type(ThemeType::DarkGray);
}

huiyu_gui::app_main! {
    start_view = "ui/main",
    configure = configure,
}

fn main() { desktop_main(); }
"#
        .to_string(),
    };
    std::fs::write(src.join("main.rs"), main_rs)
        .map_err(|e| format!("写入 src/main.rs 失败：{}", e))?;

    if kind == ProjectKind::Gui {
        let ui = root.join("assets").join("ui");
        std::fs::create_dir_all(&ui).map_err(|e| format!("创建 assets/ui 失败：{}", e))?;
        let main_ui = format!(
            r#"# 项目概览看板（业务首页）
Window {{
    name: "main"
    background-color: #252B30
    width: match_parent
    height: match_parent
    VLayout {{
        width: match_parent
        height: match_parent
        padding: 24px
        space: 12px
        Label {{ text: "{name} · 项目概览" font-size: 20px color: #DFE3E6 width: wrap_content height: wrap_content }}
        Label {{ text: "在 Huiyu Studio 中打开 assets/ui/main.ui 开始所见即所得设计" font-size: 13px color: #93A0A8 width: wrap_content height: wrap_content }}
        Label {{ text: {{{{status_text}}}} font-size: 13px color: #9BD6B0 width: wrap_content height: wrap_content }}
        Button {{ text: "刷新数据" width: 120px height: 36px background-color: #3C7E9E color: #F5F8FA @click: "on_refresh" }}
    }}
}}
"#,
            name = name
        );
        std::fs::write(ui.join("main.ui"), main_ui)
            .map_err(|e| format!("写入 assets/ui/main.ui 失败：{}", e))?;
    }

    let _ = std::fs::write(root.join(".gitignore"), "/target\n/data\n");
    Ok(root.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_and_target_precheck() {
        assert!(validate_name("my_app-1").is_ok());
        assert!(validate_name("1bad").is_err());
        assert!(validate_name("中文名").is_err());
        let dir = std::env::temp_dir().join("huiyu-scaffold-precheck");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("existing.txt"), "x").unwrap();
        assert!(validate_target(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn create_console_project_writes_helloworld() {
        let root = std::env::temp_dir().join("huiyu-scaffold-console");
        let _ = std::fs::remove_dir_all(&root);
        create_project(&root, "hello_world", ProjectKind::Console).unwrap();
        assert!(root.join("Cargo.toml").is_file());
        let main = std::fs::read_to_string(root.join("src/main.rs")).unwrap();
        assert!(main.contains("Hello, world!"));
        assert!(!root.join("assets/ui/main.ui").exists());
        assert!(!std::fs::read_to_string(root.join("Cargo.toml")).unwrap().contains("huiyu-gui"));
        assert!(create_project(&root, "hello_world", ProjectKind::Console).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn create_gui_project_writes_ui() {
        let root = std::env::temp_dir().join("huiyu-scaffold-gui");
        let _ = std::fs::remove_dir_all(&root);
        create_project(&root, "demo_app", ProjectKind::Gui).unwrap();
        assert!(root.join("Cargo.toml").is_file());
        assert!(root.join("src/main.rs").is_file());
        assert!(root.join("assets/ui/main.ui").is_file());
        let main_rs = std::fs::read_to_string(root.join("src/main.rs")).unwrap();
        assert!(main_rs.contains("#[view(\"ui/main.ui\")]"), "脚手架 view 路径须带 .ui 后缀");
        let cargo = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("tracing"), "脚手架须显式声明 tracing 依赖");
        let ui = std::fs::read_to_string(root.join("assets/ui/main.ui")).unwrap();
        assert!(ui.contains("demo_app · 项目概览") && !ui.contains("登录"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
