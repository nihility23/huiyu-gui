//! Huiyu Studio · 独立编辑窗口视图（`ui/detached_editor`）——M15·B1 标签页拆出为独立顶层窗。
//!
//! 由工作台编辑器标签条右键「拆出为独立窗口」触发：工作台把该文档路径经
//! [`nav_context`](huiyu_gui::core::app::nav_context)（键 [`DETACHED_DOC_KEY`]）写入后
//! `navigate_to_view("ui/detached_editor")`。本视图根为 `Window`，桌面多窗支持下框架走
//! `CreateWindowForView` 新建一个**真实系统顶层窗口**承载它（与 F5 独立窗口预览同源机制）。
//!
//! `on_create` 消费式取回路径 → 读文件 → 填 `Code` 文本/语言/面包屑。编辑经 `@input` 回写本视图
//! 字段（独立窗自成一份文档态，与工作台共享视图态解耦）。

use tracing::debug;
use huiyu_gui::core::app::nav_context;
use huiyu_gui::core::component::widget::code::CodeLang;
use huiyu_gui::common::util::file_util;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project;

/// 跨视图传参键：待拆出文档的绝对路径（工作台 `set`、本视图 `on_create` `take`）。
pub const DETACHED_DOC_KEY: &str = "detached_doc";

/// 独立编辑窗口视图模型。字段须覆盖 `detached_editor.ui` 中全部 `{{占位符}}`：
/// - `doc_title`：面包屑文档路径（`{{doc_title}}`）
/// - `doc_lang`：语言标识（`{{doc_lang}}`，同时驱动 `Code.language`）
/// - `doc_text`：文档全文（`{{doc_text}}`，`Code.text`）
/// - `status_label`：底部状态栏文本（`{{status_label}}`）
#[view("ui/detached_editor.ui")]
pub struct DetachedEditorView {
    pub doc_title: String,
    pub doc_lang: String,
    pub doc_text: String,
    pub status_label: String,
}

impl DetachedEditorView {
    /// 据路径装载文档：读文本 + 推断语言 + 面包屑标题。路径空则留空态提示。
    fn load_doc(&mut self, path: &str) {
        if path.is_empty() {
            self.doc_title = "（未指定文档）".to_string();
            self.doc_text = String::new();
            self.doc_lang = "plain".to_string();
            self.status_label = "独立窗口未携带文档路径".to_string();
            return;
        }
        self.doc_text = file_util::read_text_file(path);
        self.doc_lang = CodeLang::from_path(path).key().to_string();
        self.doc_title = path.to_string();
        self.status_label = format!("独立编辑：{}", project::file_name_of(path));
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DetachedEditorView {
    /// 视图创建：消费式取回导航上下文里的文档路径并装载。
    async fn on_create(&mut self) {
        let path = nav_context::take(DETACHED_DOC_KEY).unwrap_or_default();
        debug!("[DetachedEditor] created, doc = {}", path);
        self.load_doc(&path);
    }

    /// `Code @input`：把编辑后的全文回写视图字段（绑定 `text: {{doc_text}}` 每次回调后被重放推回，
    /// 不回写会以旧值覆盖刚敲入字符；回写后相同文本 `set_text` 为 no-op，光标不受扰）。
    #[callback]
    async fn on_detached_input(&mut self, event: &huiyu_gui::core::event::Event) {
        self.doc_text = event.text();
    }
}
