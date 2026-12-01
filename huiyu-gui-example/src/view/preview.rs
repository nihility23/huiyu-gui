//! 文档预览示例（Preview）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/preview`）。主体是一个 [`Preview`]
//! 组件：把 `src` 指向的文档（`pdf` / `word` / `excel` / `markdown`）渲染成真实视觉页面位图，
//! 画进组件矩形——与 `Image`/`Video` 同源的软件渲染模型，不走任何平台原生视图。
//!
//! 本 View 只做三件事，演示「组件自绘 + 分页交互 + 事件冒泡到 View」的协作方式：
//! 1. **切源**：顶部按钮把绑定字段 `{{doc_src}}` 改为内置示例（`assets/docs/*`），或经
//!    [`global_api::open_native`] 取回本地任意文档路径；`src` 绑定回推经 `set_attr("src")` 触发重新渲染。
//! 2. **翻页读数**：组件内置滚轮 / 工具栏 ‹ › / 键盘 PageUp·PageDown·Home·End 分页，
//!    每次翻页派发 `@change`（值 = 当前页），本 View 刷新底部 `{{event_log}}`。
//! 3. **加载回报**：首次取到页面后组件冲刷一次 `@load`，本 View 回显「文档已就绪」。
//!
//! 真实渲染仅在**桌面 + 开启 `preview` feature** 时可用；其余平台或未开 feature 时，Preview
//! 照常解析、布局，退化为占位色块 + 一行提示（零回归）。详见 `documents/zh/preview.md`。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::global_api::FileDialogMode;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 文档预览演示视图模型
#[view("ui/ac/preview.ui")]
pub struct PreviewDemo {
    /// 当前预览文档源（绑定到 Preview 的 `src`）；按钮切换 / 文件选择写它触发重渲染。
    pub doc_src: String,
    /// 顶部状态文本（`{{status_label}}` 绑定）：展示当前源类型与能力边界。
    pub status_label: String,
    /// 事件回投日志（`{{event_log}}` 绑定）：回显 @change / @load。
    pub event_log: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl PreviewDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：默认展示内置 Markdown 示例（真实渲染需桌面 + preview feature）。
    async fn on_create(&mut self) {
        debug!("[PreviewDemo] View created");
        if self.doc_src.trim().is_empty() {
            self.doc_src = "assets/docs/demo.md".to_string();
        }
        self.status_label = "当前：Markdown 示例（滚轮 / 工具栏 / PageUp·Down 翻页）".to_string();
        self.event_log = "（等待翻页 @change / 首次加载 @load）".to_string();
    }

    /// 切到内置 Markdown 示例（无需真实文件即可演示分页）。
    #[callback]
    async fn pick_markdown(&mut self) {
        self.doc_src = "assets/docs/demo.md".to_string();
        self.status_label = "当前：Markdown 示例".to_string();
    }

    /// 切到内置 PDF 示例（需仓内放置 `assets/docs/demo.pdf`，否则显示「文档加载失败」）。
    #[callback]
    async fn pick_pdf(&mut self) {
        self.doc_src = "assets/docs/demo.pdf".to_string();
        self.status_label = "当前：PDF 示例".to_string();
    }

    /// 切到内置 Word 示例。
    #[callback]
    async fn pick_word(&mut self) {
        self.doc_src = "assets/docs/demo.docx".to_string();
        self.status_label = "当前：Word 示例".to_string();
    }

    /// 切到内置 Excel 示例。
    #[callback]
    async fn pick_excel(&mut self) {
        self.doc_src = "assets/docs/demo.xlsx".to_string();
        self.status_label = "当前：Excel 示例".to_string();
    }

    /// 「选择文件…」：调起原生文件选择器，选中任意文档后按路径驱动预览。
    #[callback]
    async fn pick_document(&mut self) {
        let filters = [
            ("文档", &["pdf", "doc", "docx", "xls", "xlsx", "xlsm", "md", "markdown"][..]),
        ];
        match global_api::open_native(&FileDialogMode::Open, "选择要预览的文档", &filters[..]).await {
            Some(path) => {
                debug!("[PreviewDemo] picked '{}'", path);
                self.doc_src = path;
                self.status_label = "当前：本地选择的文档".to_string();
            }
            None => {
                self.status_label = "已取消文件选择".to_string();
            }
        }
    }

    /// `@change`：翻页时派发，值 = 当前页（0 基）。回显到事件日志条。
    #[callback]
    async fn on_page_change(&mut self, event: &Event) {
        let page = event
            .value
            .as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        self.event_log = format!("@change → 当前页（0 基）：{}", page);
    }

    /// `@load`：首次取到页面后冲刷一次。回显「文档已就绪」。
    #[callback]
    async fn on_doc_load(&mut self, event: &Event) {
        let page = event
            .value
            .as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("0")
            .to_string();
        self.event_log = format!("@load → 文档已就绪（首页={}）", page);
        debug!("[PreviewDemo] doc loaded");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn preview_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/preview")
            .expect("view 'ac/preview' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "preview empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回。
        assert!(!global_api::check_ui_is_window_root("ui/ac/preview"));
        // 预览件与回调齐备。
        assert!(ui.contains("Preview"), "missing Preview");
        assert!(ui.contains("on_page_change"), "missing on_page_change callback");
        assert!(ui.contains("on_doc_load"), "missing on_doc_load callback");
    }
}
