//! 键盘导航 / 声明式动作 / 无障碍 演示页（五处同步的 ⑤）
//!
//! 本页汇集  四个子块的可运行演示，配套权威文档见
//! `documents/zh/focus_navigation.md`、`documents/zh/action.md`、`documents/zh/accessibility.md`：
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
//! 诚实边界：按 2026-11-20 定案，框架不提供独立的 `test_driver` 门面（见
//! `documents/zh/focus_navigation.md` §8 与 `roadmap/RoadmapFinished.md`）。判据 5 改用既有无头能力取证：
//! 无头断言复用既有焦点单测（`focus_chain_tests` / `focus_modal_tests` / `a11y_tests` 的表驱动与脚本化
//! 按键序列用例）及本页测试（对真实 `.ui` 的焦点链 / Tab 顺序 / 无障碍树投影断言）；`global_api`
//! 提供无障碍查询与事件注入 API，`focus_next/prev` 需真实窗口、无头侧驱动同实现的 `WidgetRegistry`
//! 方法。真按键脚本走平台级输入注入工具（Windows `SendInput` / macOS `CGEvent` / 自动化脚本），
//! 框架内不开门面；实机走查仍可手动按键演示。未做屏幕阅读器实机取证（UIA/AX/ATK 原生桥显式不做）。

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

    /// 解析示例页 `.ui` 为源组件树（与运行期同一份 DSL 文本）。
    fn page_components() -> Vec<huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component> {
        let v = global_api::create_view("ui/ac/focus_accessibility")
            .expect("view 'ac/focus_accessibility' not registered");
        let ui = v.get_ui_content();
        huiyu_gui::core::ui::builder::UiBuilder::parse(&ui)
            .unwrap_or_else(|e| panic!("focus_accessibility DSL 解析失败：{e}"));
        huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout(&ui)
    }

    /// 按 widget id 在源树里前序查组件。
    fn find<'a>(
        nodes: &'a [huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component],
        id: u64,
    ) -> Option<&'a huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component> {
        for n in nodes {
            if n.id == id {
                return Some(n);
            }
            if let Some(hit) = find(&n.children, id) {
                return Some(hit);
            }
        }
        None
    }

    /// 组件用于快照断言的语义标签：`text` 优先、回退 `placeholder`（均无则空串）。
    fn label_of(c: &huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component) -> String {
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::AttrValue;
        ["text", "placeholder"]
            .iter()
            .find_map(|k| match c.attributes.get(*k) {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// 无头焦点回归（①）：对真实示例页 `.ui` 解析出的源组件树收集 Tab 链，并在控件注册表层用
    /// 脚本化 Tab / Shift-Tab / Enter 走一遍，钉住焦点顺序（tab-index>0 优先升序、focusable:false
    /// 与 enabled:false 跳过）与环绕 / 反向 / Enter 合成 Click。
    #[test]
    fn focus_chain_and_scripted_keys_on_example_page() {
        use huiyu_gui::core::component::widget::button::Button;
        use huiyu_gui::core::component::widget::widget_trait::{
            collect_focus_chain, Widget, WidgetRegistry,
        };
        use huiyu_gui::core::event::{EventType, KeyMods};
        use std::sync::{Arc, Mutex};

        let comps = page_components();
        let chain = collect_focus_chain(&comps, &|_| true);
        let labels: Vec<String> = chain
            .iter()
            .map(|&id| {
                let c = find(&comps, id).expect("链上的 id 必来自源树");
                format!("{}:{}", c.tag, label_of(c))
            })
            .collect();
        assert_eq!(
            labels,
            vec![
                "Button:tab-index 1",
                "Button:tab-index 2",
                "Button:← 返回首页",
                "Input:输入框",
                "CheckBox:复选",
                "Link:链接(可聚焦)",
                "Switch:",
                "Button:打开外层 Dialog",
                "Button:", // ③ Action 引用的 Button（源树里只有 action:"save"，无 text）
                "Button:刷新无障碍树",
                "Button:自定义角色/名称",
                "Input:外层内输入框",
                "Button:打开内层 Dialog",
                "Input:内层内输入框",
                "Button:确定",
            ],
            "示例页 Tab 链语义顺序不符（新增/删除可聚焦件或改了 tab-index/focusable/enabled？）"
        );

        // 控件注册表层脚本化按键：为链上每个 id 插入实建件（Button 可作为通用可点击实建件）。
        let mut reg = WidgetRegistry::new();
        for &id in &chain {
            let b = Button::new(0.0, 0.0, 10.0, 10.0, "x");
            reg.insert(id, Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>)));
        }
        reg.set_focus_source(&comps);
        assert_eq!(reg.current_focus_chain(), chain, "注册表现算链应与纯函数一致");

        let mods = KeyMods::default();
        let mut visited = Vec::new();
        for _ in 0..chain.len() {
            reg.handle_key_event("Tab", mods);
            visited.push(reg.focused_widget_id().expect("Tab 后应有焦点"));
        }
        assert_eq!(visited, chain, "脚本化 Tab 序列应逐件走完整条链");
        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(chain[0]), "链尾 Tab 应环绕至链首");

        // Shift-Tab 反向：链首 → 链尾。
        let mut shift = KeyMods::default();
        shift.shift = true;
        reg.handle_key_event("Tab", shift);
        assert_eq!(reg.focused_widget_id(), Some(chain[chain.len() - 1]), "Shift-Tab 应反向环绕");

        // Enter 键盘激活：回到链首（tab-index 1 的 Button）按 Enter 应合成 Click。
        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(chain[0]));
        let evs = reg.handle_key_event("Enter", mods);
        assert_eq!(evs.len(), 1, "Enter 激活 Button 应合成一条事件: {evs:?}");
        assert_eq!(evs[0].event_type, EventType::Click);
        assert_eq!(evs[0].widget_id, chain[0]);
    }

    /// 无头无障碍回归（④）：对同一示例页源树做无障碍投影快照——`accessible-role/name` 覆盖、
    /// `disabled` 状态位、`accessible-hidden` 整子树剔除都按文档口径落地。
    #[test]
    fn accessibility_projection_of_example_page() {
        use huiyu_gui::core::component::widget::widget_trait::build_a11y_nodes;

        let comps = page_components();
        let tree = build_a11y_nodes(&comps);
        assert_eq!(tree.len(), 1, "示例页根为单个 VLayout");
        assert_eq!(tree[0].role, "generic");
        let mut dump = String::new();
        super::render_nodes(&tree, 0, &mut dump);
        assert!(
            dump.contains("button “提交按钮”"),
            "accessible-role/name 应覆盖默认映射:\n{dump}"
        );
        assert!(
            dump.contains("button “禁用(disabled)” [disabled]"),
            "enabled:false 应带 disabled 状态位:\n{dump}"
        );
        assert!(
            !dump.contains("对辅助技术隐藏"),
            "accessible-hidden 子树不应进树:\n{dump}"
        );
        assert!(
            dump.contains("text “键盘导航 · 声明式动作 · 无障碍（M33）”"),
            "正常文本节点应保留:\n{dump}"
        );
        assert!(super::count_nodes(&tree) > 20, "示例页无障碍树不应为空壳");
    }
}
