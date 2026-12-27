//! Huiyu Studio · 简约新建项目向导视图（`ui/wizard`）——对齐简约版原型屏②。
//!
//! 单页二选一：「控制台项目」（HelloWorld，零 GUI 依赖）或「HuiyuGUI 项目」（.ui 桌面应用），
//! 填写名称与路径后直接真实落盘脚手架，成功即进工作台。去掉了旧版五步、工具链多选、
//! 版本控制与模拟进度日志。正文经 `WidgetFactory::update_region("wiz_slot", 片段)` 整块重建。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project;
use crate::scaffold::ProjectKind;
use crate::theme_colors;

/// 转义烤入 DSL 字符串值的双引号。
fn dsl_quote(s: &str) -> String {
    s.replace('"', "'")
}

#[view("ui/wizard.ui")]
pub struct WizardView {
    /// 底部状态栏文本（`{{status}}`）。
    pub status: String,
    /// 语义色（跟随 5 套护眼主题）。
    pub c_bg: String,
    pub c_panel: String,
    pub c_panel2: String,
    pub c_border: String,
    pub c_text: String,
    pub c_text_muted: String,
    pub c_accent: String,
    pub c_on_accent: String,

    // ===== 向导内部状态（不进 DSL；#[view] 要求字段可 Display/FromStr/Default） =====
    pub kind: String,
    pub name: String,
    pub path: String,
}

impl WizardView {
    fn project_kind(&self) -> ProjectKind {
        ProjectKind::from_id(&self.kind)
    }
}

impl WizardView {
    /// 父目录：手填优先，留空回退上次使用目录。
    fn effective_parent(&self) -> String {
        let p = self.path.trim();
        if !p.is_empty() {
            return p.trim_end_matches(['\\', '/']).to_string();
        }
        project::load_wizard_parent()
    }

    /// 目标工程根 = 父目录 / 项目名称（若父目录末段已是项目名则不重复拼接）。
    fn effective_root(&self) -> String {
        let parent = self.effective_parent();
        let name = self.name.trim();
        if std::path::Path::new(&parent)
            .file_name()
            .and_then(|s| s.to_str())
            == Some(name)
        {
            return parent;
        }
        format!("{}/{}", parent.replace('\\', "/"), name)
    }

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
    }

    /// 烤入当前主题色与选中态重建表单片段。
    fn render_step(&mut self) {
        let c = theme_colors::current();
        let sel_border = &c.accent;
        let normal_border = &c.border;
        let kind = self.project_kind();
        let body = format!(
            "VLayout {{ width: match_parent height: wrap_content space: 14px padding: 4px\n\
            \x20   Label {{ text: \"选择项目类型\" font-size: 24px font-weight: bold color: {text} width: match_parent height: wrap_content }}\n\
            \x20   Label {{ text: \"两种项目都会生成可直接编译运行的 Rust 工程\" font-size: 13px color: {muted} width: match_parent height: wrap_content }}\n\
            \x20   HLayout {{ width: match_parent height: wrap_content space: 16px\n\
            \x20       VLayout {{ width: 0 height: 196px weight: 1 space: 10px padding: 20px background-color: {panel} border: 2px solid {con_border} border-radius: 10px\n\
            \x20           Label {{ text: \"{con_mark}\" font-size: 11px color: {accent} width: match_parent height: wrap_content }}\n\
            \x20           Label {{ text: \"控制台项目\" font-size: 18px font-weight: bold color: {text} width: match_parent height: wrap_content }}\n\
            \x20           Label {{ text: \"输出 Hello, world! 到控制台，零 GUI 依赖，快速验证工具链\" font-size: 12px color: {muted} width: match_parent height: wrap_content multiline: true }}\n\
            \x20           Button {{ text: \"选择控制台项目\" width: wrap_content height: 28px font-size: 12px color: {on_accent} background-color: {accent} border-width: 0 border-radius: 5px @click: \"wiz_kind_console\" }}\n\
            \x20       }}\n\
            \x20       VLayout {{ width: 0 height: 196px weight: 1 space: 10px padding: 20px background-color: {panel} border: 2px solid {gui_border} border-radius: 10px\n\
            \x20           Label {{ text: \"{gui_mark}\" font-size: 11px color: {accent} width: match_parent height: wrap_content }}\n\
            \x20           Label {{ text: \"HuiyuGUI 项目\" font-size: 18px font-weight: bold color: {text} width: match_parent height: wrap_content }}\n\
            \x20           Label {{ text: \"基于 .ui DSL 的桌面应用，含 main.ui 与窗口入口，支持所见即所得设计\" font-size: 12px color: {muted} width: match_parent height: wrap_content multiline: true }}\n\
            \x20           Button {{ text: \"选择 HuiyuGUI 项目\" width: wrap_content height: 28px font-size: 12px color: {on_accent} background-color: {accent} border-width: 0 border-radius: 5px @click: \"wiz_kind_gui\" }}\n\
            \x20       }}\n\
            \x20   }}\n\
            \x20   Label {{ text: \"项目名称\" font-size: 12px color: {muted} width: match_parent height: wrap_content }}\n\
            \x20   Input {{ placeholder: \"项目名称（默认 helloworld）\" text: \"{name}\" @input: \"wiz_name_ok\" width: match_parent height: 36px font-size: 13px color: {text} background-color: {bg} border: 1px solid {border} border-radius: 6px }}\n\
            \x20   Label {{ text: \"项目位置（父目录，将在其下创建「项目名称」子目录）\" font-size: 12px color: {muted} width: match_parent height: wrap_content }}\n\
            \x20   HLayout {{ width: match_parent height: 36px space: 8px\n\
            \x20       Input {{ placeholder: \"例如 E:/huiyu\" text: \"{path}\" @input: \"wiz_path_ok\" width: 0 height: 36px weight: 1 font-size: 13px color: {text} background-color: {bg} border: 1px solid {border} border-radius: 6px }}\n\
            \x20       Button {{ text: \"选择目录\" width: 96px height: 36px font-size: 12px color: {text} background-color: {panel} border: 1px solid {border} border-radius: 6px @click: \"wiz_pick_path\" }}\n\
            \x20   }}\n\
            \x20   Label {{ text: \"将创建：{root} · 类型：{kind} · 构建套件：{kit}\" font-size: 11.5px color: {accent} width: match_parent height: wrap_content multiline: true }}\n\
            }}\n",
            text = c.text,
            muted = c.muted,
            panel = c.panel,
            bg = c.bg,
            border = c.border,
            accent = c.accent,
            on_accent = c.on_accent,
            con_border = if kind == ProjectKind::Console { sel_border } else { normal_border },
            gui_border = if kind == ProjectKind::Gui { sel_border } else { normal_border },
            con_mark = if kind == ProjectKind::Console { "当前选择 · 推荐先试" } else { "控制台 · HelloWorld" },
            gui_mark = if kind == ProjectKind::Gui { "当前选择" } else { "GUI · .ui 应用" },
            name = dsl_quote(&self.name),
            path = dsl_quote(&self.effective_parent()),
            root = dsl_quote(&self.effective_root()),
            kind = kind.label(),
            kit = dsl_quote(&crate::runner::kit_summary()),
        );
        global_api::get_instance().update_region("wiz_slot", &body);
    }

    /// 创建完成：真实落盘并导航到工作台。
    fn finish_create(&mut self) {
        let root = std::path::PathBuf::from(self.effective_root());
        let kind = self.project_kind();
        // 父目录不存在时先建（例如首次创建 E:/huiyu/helloworld）。
        if let Some(parent) = root.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            let msg = format!("创建父目录 {} 失败：{}", parent.display(), e);
            self.status = msg.clone();
            global_api::notification("新建项目失败", &msg, MessageType::Error, 4200);
            return;
        }
        if let Err(e) = crate::scaffold::create_project(&root, self.name.trim(), kind) {
            self.status = format!("创建失败：{}", e);
            global_api::notification("新建项目失败", &e, MessageType::Error, 4200);
            debug!("[Wizard] create failed: {}", e);
            return;
        }
        project::save_wizard_parent(&self.effective_parent());
        project::remember_project_root(&root.to_string_lossy());
        let root = root.to_string_lossy().to_string();
        self.status = format!("已创建 {}：{}", kind.label(), root);
        global_api::notification(
            "新建项目",
            &format!("{} {} 已创建，运行中可点「运行」", kind.label(), self.name),
            MessageType::Success,
            3200,
        );
        debug!("[Wizard] create finished, root = {}", root);
        global_api::get_instance().navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WizardView {
    async fn on_create(&mut self) {
        debug!("[Wizard] view created");
        self.refresh_theme_colors();
        self.kind = "console".to_string();
        self.name = "helloworld".to_string();
        self.path = project::load_wizard_parent();
        self.status = "选择项目类型，填写名称与父目录后点「创建项目」".to_string();
        self.render_step();
    }

    #[callback]
    async fn on_wizard_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        if k == "Escape" || k == "Ctrl+h" {
            self.go_home().await;
        }
    }

    #[callback]
    async fn wiz_kind_console(&mut self) {
        self.kind = "console".to_string();
        self.status = "已选择：控制台项目（输出 Hello, world!）".to_string();
        self.render_step();
    }

    #[callback]
    async fn wiz_kind_gui(&mut self) {
        self.kind = "gui".to_string();
        self.status = "已选择：HuiyuGUI 项目（.ui 桌面应用）".to_string();
        self.render_step();
    }

    #[callback]
    async fn wiz_name_ok(&mut self, event: &Event) {
        // @input 实时存值；不重建片段，避免输入光标丢失。
        self.name = event.text();
        self.status = format!("将创建：{} · 类型：{}", self.effective_root(), self.project_kind().label());
    }

    #[callback]
    async fn wiz_path_ok(&mut self, event: &Event) {
        self.path = event.text();
        self.status = format!("将创建：{} · 类型：{}", self.effective_root(), self.project_kind().label());
    }

    /// 「选择目录」：原生目录选择器选父目录，项目根自动拼「父目录/项目名称」。
    #[callback]
    async fn wiz_pick_path(&mut self) {
        if let Some(dir) = global_api::pick_folder("选择项目父目录").await {
            self.path = dir;
            self.status = format!("将创建：{}", self.effective_root());
            self.render_step();
        }
    }

    /// 「创建项目」：真实落盘。
    #[callback]
    async fn wiz_next(&mut self) {
        self.finish_create();
    }

    #[callback]
    async fn wiz_cancel(&mut self) {
        self.go_home().await;
    }

    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 常驻导航层回调（保留避免 Rail 点击落空）。
    #[callback]
    async fn nav_welcome(&mut self) { self.go_home().await; }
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
    async fn on_menu_new(&mut self) {
        let root = self.effective_root();
        global_api::get_instance().navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsl_quote_escapes_double_quote() {
        assert_eq!(dsl_quote("a\"b"), "a'b");
        assert_eq!(dsl_quote("plain"), "plain");
    }

    #[test]
    fn kind_label_and_id() {
        assert_eq!(ProjectKind::Console.label(), "控制台项目");
        assert_eq!(ProjectKind::Gui.label(), "HuiyuGUI 项目");
        assert_eq!(ProjectKind::from_id("gui"), ProjectKind::Gui);
        assert_eq!(ProjectKind::from_id("console"), ProjectKind::Console);
    }
}
