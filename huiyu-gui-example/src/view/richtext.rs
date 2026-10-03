//! 富文本编辑器示例（RichEditor）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/richtext`）。页面主体是一个 [`RichEditor`]
//! 组件：顶部为**组件内自绘的多行分组工具栏**（仿 wangEditor：正文/字号/字体下拉 · 加粗/斜体/下划线/删除线 ·
//! 字色/底色 · 无序/有序/待办列表 · 左中右/两端对齐 · 链接/图片/表格/代码/引用 · 撤销/重做 · 全屏），
//! 下方为可编辑内容区，编辑/样式/换行/光标/滚动逻辑复用 TextArea 引擎并叠加样式层（详见
//! `component/widget/rich_text.rs`）。
//!
//! 本 View 仅承担两件事，演示「组件自绘 UI + 事件冒泡到 View」的协作方式：
//! 1. **图片内联**：点工具栏图片按钮 → RichEditor 派发 `@image` 事件（`event.value` 携带编辑器 `name`）
//!    → 本 View 回调调用操作系统**原生**文件选择器 [`open_native`] 取回图片路径
//!    → 经 [`WidgetFactory::richtext_insert_image`] 按 `name` 回插到编辑器光标处（内部 `mark_dirty` 触发重绘）。
//! 2. **字数统计**：编辑器失焦且内容变化时派发 `@change`（携带纯文本）；本 View 读取后刷新底部 `{{status_label}}`。
//!    图片插入后同样手动读取 [`WidgetFactory::richtext_get_plain`] 统计一次。
//!
//! 加粗/斜体/对齐/列表/链接（Ctrl+K 自绘 mini 输入行）等样式操作全部在组件内完成，无需 View 参与；
//! `#[view]` 宏仅支持基元/String 字段，故本视图只保留一个 `status_label` 绑定字段。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::component::widget::file_dialog::{FileDialogMode, open_native};
use huiyu_gui_core::event::Event;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_macros::view;

/// 富文本编辑器演示视图模型
#[view("ac/richtext.ui")]
pub struct RichTextDemo {
    /// 底部状态文本（`{{status_label}}` 绑定），展示当前纯文本字数
    pub status_label: String,
}

#[huiyu_gui_macros::view_impl]
impl RichTextDemo {
    /// 视图创建：初始化状态文本
    async fn on_create(&mut self) {
        debug!("[RichTextDemo] View created");
        self.status_label = "尚未输入内容".to_string();
    }

    /// 返回首页（当前窗口内原地替换，不新建窗口）
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[RichTextDemo] back to launcher");
        Application::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    /// 工具栏「图片」按钮触发 `@image`：调起原生文件选择器，选中后经 WidgetFactory 回插到编辑器。
    /// `event.value` 携带编辑器 `name`（本例为 "editor"）。
    #[callback]
    async fn on_pick_image(&mut self, event: &Event) {
        // 目标编辑器名（缺省回退 "editor"）
        let editor_name = event
            .value
            .as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("editor")
            .to_string();

        let picked = open_native(
            &FileDialogMode::Open,
            "选择图片",
            &[("图片", &["png", "jpg", "jpeg", "bmp", "gif"][..])][..],
        )
        .await;

        match picked {
            Some(path) => {
                let ok = WidgetFactory::richtext_insert_image(&editor_name, &path);
                debug!("[RichTextDemo] insert image '{}' -> hit={}", path, ok);
                self.refresh_count();
            }
            None => {
                debug!("[RichTextDemo] image pick cancelled");
            }
        }
        Application::get_instance().request_redraw();
    }

    /// 编辑器失焦且内容变化时派发 `@change`（携带纯文本）：刷新底部字数统计。
    #[callback]
    async fn on_content_change(&mut self, event: &Event) {
        let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let count = text.chars().count();
        self.status_label = if count == 0 {
            "尚未输入内容".to_string()
        } else {
            format!("当前纯文本共 {} 字", count)
        };
        debug!("[RichTextDemo] content changed, plain_len={}", count);
    }
}

/// 非回调逻辑：从编辑器读回纯文本并刷新字数状态。
impl RichTextDemo {
    fn refresh_count(&mut self) {
        if let Some(plain) = WidgetFactory::richtext_get_plain("editor") {
            let count = plain.chars().count();
            self.status_label = if count == 0 {
                "尚未输入内容".to_string()
            } else {
                format!("当前纯文本共 {} 字", count)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    #[test]
    fn richtext_view_is_registered_and_window_root() {
        let v = WidgetFactory::create_view("ac/richtext")
            .expect("view 'ac/richtext' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "richtext empty content");
        // 根为 Window，可经 navigate_to_view_in_place 原地进入
        assert!(WidgetFactory::check_ui_is_window_root("ac/richtext"));
        // 编辑器与回调齐备
        assert!(ui.contains("RichEditor"), "missing RichEditor");
        assert!(ui.contains("editor"), "missing editor name");
        assert!(ui.contains("on_pick_image"), "missing on_pick_image callback");
        assert!(ui.contains("on_content_change"), "missing on_content_change callback");
    }
}
