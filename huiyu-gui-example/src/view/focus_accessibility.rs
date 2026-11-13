//! 键盘导航 / 声明式动作 / 无障碍 演示页（M33 五处同步的 ⑤）
//!
//! 本页汇集 M33 四个子块的可运行演示，配套权威文档见
//! `documents/focus_navigation.md`、`documents/action.md`、`documents/accessibility.md`：
//!
//! 1. **① Tab / Shift-Tab 焦点遍历**：一组混合容器里的 8 个可聚焦件（含 `tab-index` 覆盖、
//!    `focusable: false` 退出、`disabled` 件不入链）。按 `Tab` 前进、`Shift-Tab` 后退即走完整链；
//!    聚焦无自带焦点态的件（Button/CheckBox/Link…）时由注册表画通用焦点环。
//! 2. **② 模态焦点域**：外层 Dialog 打开后按 `Tab` **出不去**（焦点封闭在弹窗内），关闭后焦点**归还**
//!    给打开前的焦点件；再嵌套一层内层 Dialog 验证栈式逐层归还。
//! 3. **③ 声明式 Action**：一份 `Action { id: "save"; shortcut: "Ctrl+S"; on-trigger: "on_save" }` 被
//!    `Button` / `MenuItem` / `ToolButton` 三处 `action: "save"` 引用 ⇒ 同一 handler + 同一快捷键。
//! 4. **④ 无障碍树读数**：「刷新无障碍树」按钮调 `global_api::query_accessibility_tree(current_view)`，
//!    把视图源树的结构投影（role / name / 禁用与隐藏状态位、`accessible-hidden` 子树剔除）格式化展示。
//!
//! 根为 `VLayout`（非 `Window`）：进入本页为原地替换，「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口。UI 见 `assets/ui/ac/focus_accessibility.ui`。
//!
//! 诚实边界：判据 5（脚本化按键序列 + 无头断言）依赖 `test_driver` 门面（M37·W4，当前未实现），故
//! ①②的实机走查为**手动按键演示**、无头测试只钉住页面装配正确（各标签/回调齐备、纯函数格式化单测），
//! 未做全示例页脚本回归、未做屏幕阅读器取证（见各文档 §已知边界）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::a11y::A11yNode;
use huiyu_gui::huiyu_gui_macros::view;

/// 把无障碍树格式化成缩进文本（`role “name” [disabled] [hidden]` 每节点一行）。
/// 纯函数、可无头单测——演示页与测试共用同一份渲染口径。
fn render_nodes(nodes: &[A11yNode], depth: usize, out: &mut String) {
    for n in nodes {
        for _ in 0..depth {
            out.push_str("  ");
        }
        out.push_str(&n.role);
        if let Some(nm) = &n.name {
            out.push_str(&format!(" “{}”", nm));
        }
        if !n.enabled {
            out.push_str(" [disabled]");
        }
        if !n.visible {
            out.push_str(" [hidden]");
        }
        out.push('\n');
        render_nodes(&n.children, depth + 1, out);
    }
}

/// 统计无障碍树节点总数（含子树）。
fn count_nodes(nodes: &[A11yNode]) -> usize {
    nodes.iter().map(|n| 1 + count_nodes(&n.children)).sum()
}

/// 键盘导航 / 动作 / 无障碍演示视图模型。
#[view("ui/ac/focus_accessibility.ui")]
pub struct FocusAccessibilityDemo {
    /// ④ 无障碍树读数（格式化文本）
    pub a11y_dump: String,
    /// 底部状态回显
    pub status: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl FocusAccessibilityDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    async fn on_create(&mut self) {
        debug!("[FocusAccessibilityDemo] View created");
        self.status = "① 按 Tab/Shift-Tab 走焦点链 · ② 打开弹窗试封闭/归还 · ③ Ctrl+S 触发 save · ④ 点『刷新无障碍树』".to_string();
        self.a11y_dump = "（点『刷新无障碍树』按钮读取本视图的可访问性树）".to_string();
    }

    // ===== ③ Action 三消费的落点：同一 handler =====

    /// `Action { id: "save" }` 的 on-trigger handler——Button/MenuItem/ToolButton 三处引用它。
    #[callback]
    async fn on_save(&mut self) {
        self.status = "③ on_save 触发（Button / 菜单项 / 工具栏 三处引用同一 Action:save ⇒ 同一 handler + 快捷键 Ctrl+S）".to_string();
    }

    // ===== ② 模态焦点域：嵌套两层 Dialog 的开 / 关 =====

    /// 打开外层 Dialog（此后 Tab 应封闭在外层作用域内）。
    #[callback]
    async fn open_outer(&mut self) {
        global_api::show_dialog_by_name("k2_outer");
        self.status = "② 外层 Dialog 已打开：按 Tab 出不去；关闭后焦点归还给『打开外层』按钮".to_string();
    }

    /// 在外层里打开内层 Dialog（栈式嵌套，各压各弹）。
    #[callback]
    async fn open_inner(&mut self) {
        global_api::show_dialog_by_name("k2_inner");
        self.status = "② 内层 Dialog 已打开（第二层模态栈帧）：Tab 现封闭于内层；关闭先归还外层".to_string();
    }

    // ===== ④ 无障碍树读数 =====

    /// 刷新无障碍树：取当前视图的 `A11yNode` 树格式化到 `a11y_dump`（演示 role/name/状态位/hidden 剔除）。
    #[callback]
    async fn refresh_a11y(&mut self) {
        match global_api::get_current_view_id() {
            Some(vid) => {
                let tree = global_api::query_accessibility_tree(vid);
                let total = count_nodes(&tree);
                let mut dump = String::new();
                render_nodes(&tree, 0, &mut dump);
                self.a11y_dump = dump;
                self.status = format!("④ 无障碍树共 {} 个节点（accessible-hidden 子树不计入）", total);
            }
            None => {
                self.status = "④ 取不到当前视图 id（无可用视图）".to_string();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::core::component::widget::a11y::A11yNode;

    #[test]
    fn focus_accessibility_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/focus_accessibility")
            .expect("view 'ac/focus_accessibility' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "focus_accessibility empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/focus_accessibility"));
        // ① 焦点遍历：tab-index 覆盖 + focusable opt-out
        assert!(ui.contains("tab-index"), "missing tab-index demo");
        assert!(ui.contains("focusable: false"), "missing focusable opt-out demo");
        // ③ 一份 Action 被三处引用同一 id
        assert!(ui.contains("Action"), "missing Action declaration");
        assert!(ui.contains("action: \"save\""), "missing action reference");
        assert!(ui.contains("on-trigger: \"on_save\""), "missing on-trigger handler");
        // ④ 无障碍属性 + 查询门面的刷新回调
        assert!(ui.contains("accessible-role"), "missing accessible-role");
        assert!(ui.contains("accessible-hidden"), "missing accessible-hidden");
        for h in ["goto_examples_home", "on_save", "open_outer", "open_inner", "refresh_a11y"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// 纯函数格式化：role / name / 状态位 / 缩进层级正确，disabled・hidden 带标记。
    #[test]
    fn render_and_count_format_nodes() {
        let leaf = A11yNode {
            role: "button".into(),
            name: Some("保存".into()),
            enabled: false,
            visible: true,
            hidden_from_a11y: false,
            children: vec![],
        };
        let root = A11yNode {
            role: "generic".into(),
            name: None,
            enabled: true,
            visible: false,
            hidden_from_a11y: false,
            children: vec![leaf],
        };
        let tree = vec![root];
        assert_eq!(super::count_nodes(&tree), 2);
        let dump = {
            let mut s = String::new();
            super::render_nodes(&tree, 0, &mut s);
            s
        };
        assert!(dump.contains("generic [hidden]"), "root 应标 hidden: {dump}");
        assert!(dump.contains("  button “保存” [disabled]"), "子节点缩进 + disabled 标记: {dump}");
    }
}
