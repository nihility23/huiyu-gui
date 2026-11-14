//! 状态机与隐式动画演示页（M26 五处同步的 ⑤）
//!
//! 本页演示 M26 新增的**三个保留结构标签**（`VisualState` / `VisualStateTransition` /
//! `ImplicitAnimation`）在视图 DSL 里的声明式语义。三标签走 catalog `RESERVED_TAGS` 非可视件通道
//! ——构建期由 `WidgetFactory::collect_state_declarations` 从源树锁步摘除（同步删 `components`
//! 与 `layout_results` 同下标，规避 `build_widgets_recursive` 位置配对错位），按**宿主 widget id**
//! 归组登记进 `WidgetRegistry`；运行期由 `reconcile_states`（V1/V2/V3 状态跃变）与
//! `set_widget_attr` 拦截（V4 隐式动画）驱动，`tick_loading_widgets` 每帧按 `now_ms` 推进
//! `active_tweens`（状态过渡与隐式动画**共用同一条时间轴**，轻量 `StateTween` 复用 `EasingCurve::apply`）。
//!
//! 三个演示分区（对应计划 §5 V1-V5）：
//! 1. **VisualState 折叠卡片**：宿主 `VLayout` 直接子节点里挂 `VisualState { name: "expanded"
//!    when: {{expanded}} height: 200px background-color: #ecf5ff }` + 两条 `VisualStateTransition`
//!    分别给 height 与 background-color 起 300ms ease-in-out 补间。base 态（`when` 全假）回落至
//!    宿主 DSL 声明的字面量（80px / #ffffff），此值经 `collect_states_walk` 烘进 `host_base`、供
//!    补间 `from` 与基态复位取值。
//! 2. **ImplicitAnimation 面板**：宿主 `background-color` 绑 `{{panel_bg}}` 字段，一条
//!    `ImplicitAnimation { property: "background-color" duration: 400 easing: "ease-out" }` 声明拦截
//!    该属性写入。回调翻转 `panel_bg` ⇒ `apply_callback_replay` 经 `set_widget_attr` 下发 ⇒ V4 拦截点
//!    判 (host, attr) 命中隐式动画 + 可补间 + 非高频轮 ⇒ 起 `StateTween` 到 `active_tweens`（**不**
//!    立即写），`tick_loading_widgets` 逐帧插值写回并固化终值进 `attr_value_memo`。
//! 3. **V5 绑定优先诊断**：宿主 `background-color` 绑 `{{conflict_bg}}`，同时 `VisualState` 覆盖块
//!    声明同名属性 + 一个非绑定属性（`padding-left`）。跃变到 warn 态时 `reconcile_states` 判
//!    `(host, "background-color")` 在 `attr_bindings` 里 ⇒ `warn_state_conflict_once` **去重**告警 +
//!    跳过（绑定赢，状态让位）；`padding-left` 未被绑定 ⇒ 走 V2/V3（命中过渡起补间，否则立即赋值）。
//!
//! 已知边界（诚实标注，与 Roadmap M26 决策一致）：
//! - **仅宿主自身**：覆盖块只改声明它的容器/视图根自己的属性，不支持命名后代 `target:` 叠加。
//! - **补间覆盖**：数值属性与颜色（`*-color`/`background`）走补间；文本内容为字符串不可插值 ⇒
//!   落「立即赋值」（终值即目标串）。Opacity 全渲染链未接线，本轮不新拉通路（淡入观感改由
//!   颜色/背景过渡承载）。
//! - **高频零补间**：Scroll/MouseMove 等高频回调轮次内，过渡与隐式动画一律落立即赋值，不起
//!   `active_tweens`；判据唯一复用 `callback_pump::is_high_frequency`（`in_high_freq_round`）。
//! - 折叠卡片 `height` 变化涉及父 VLayout 回流，观感以实机为准；无头判据钉的是 tween 端点/告警
//!   去重/高频门计数，不判视觉重排。
//!
//! 权威文档见 `documents/visual_state.md`。UI 见 `assets/ui/ac/state_machine.ui`。
//! 根为 `VLayout`（非 `Window`）：进入本页为原地替换，「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 状态机与隐式动画演示视图模型。
#[view("ui/ac/state_machine.ui")]
pub struct StateMachineDemo {
    /// ① 折叠卡片命名态 `expanded` 的 `when` 源字段：true ⇒ 命名态激活（200px + #ecf5ff 补间）；
    /// false ⇒ 回落基态（80px + #ffffff）。
    pub expanded: bool,
    /// ② 隐式动画面板的 `background-color` 绑定源字段：toggle_panel_bg 在两档颜色间翻转，
    /// 每次经 `apply_callback_replay` → `set_widget_attr` 下发时被 V4 拦截点起一条 400ms ease-out 补间。
    pub panel_bg: String,
    /// ③ V5 冲突演示：宿主 `background-color` 的**绑定**源字段（VisualState 覆盖同名属性时会被
    /// 绑定优先规则跳过 ⇒ `warn_state_conflict_once` 去重告警一次）。
    pub conflict_bg: String,
    /// ③ V5 冲突演示：命名态 `warn` 的 `when` 源字段。true ⇒ 跃变到 warn，触发 V5 检查。
    pub show_conflict: bool,
    /// 底部状态回显。
    pub status: String,
}

/// ② 面板两档背景色（浅蓝 ↔ 浅黄），供 ImplicitAnimation 补间端点。
const PANEL_A: &str = "#dbeafe";
const PANEL_B: &str = "#fef3c7";

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl StateMachineDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值。注册流程随后跑一次全量绑定重放完成首帧求值——
    /// `panel_bg` / `conflict_bg` 会经 `set_widget_attr` 下发到宿主，此时 V4 拦截会起一条
    /// 从"未初始化"到 PANEL_A 的补间；`reconcile_states` 首帧登记基线（`active_state[host] = None`）、
    /// 不重复下发覆盖块（`expanded = false`、`show_conflict = false`）。
    async fn on_create(&mut self) {
        debug!("[StateMachineDemo] View created");
        self.expanded = false;
        self.panel_bg = PANEL_A.to_string();
        self.conflict_bg = PANEL_A.to_string();
        self.show_conflict = false;
        self.status = "（初始：collapsed · panel=A · 未触发 V5）".to_string();
    }

    /// ① 切换 expanded：驱动 VisualState `when: {{expanded}}` 求值翻转 ⇒ `reconcile_states` 判跃变
    /// → 对「旧态覆盖 ∪ 新态覆盖」的每个属性：V5 通过（card_host 无绑定）→ V2 命中两条过渡 → 起 300ms
    /// ease-in-out 补间；回基态时把覆盖属性复位到 `host_base`（DSL 声明的 80px / #ffffff）同样起补间。
    #[callback]
    async fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
        self.status = format!(
            "① expanded = {} → VisualState 跃变至 {}（height + background-color 300ms ease-in-out 补间）",
            self.expanded,
            if self.expanded { "expanded 命名态" } else { "base 基态" },
        );
    }

    /// ② 切换 panel_bg：改字段 ⇒ 回调收尾的 `apply_callback_replay` 走字段级最小重放把
    /// `background-color` 经 `set_widget_attr` 下发；V4 拦截点判 (host, attr) 命中 `ImplicitAnimation`
    /// + 属性可补间（颜色） + 非高频轮 ⇒ 起一条 400ms ease-out 补间到 `active_tweens`（**不**立即写），
    /// `tick_loading_widgets` 逐帧插值写回目标件、终值固化进 `attr_value_memo`。
    #[callback]
    async fn toggle_panel_bg(&mut self) {
        self.panel_bg = if self.panel_bg == PANEL_A { PANEL_B.to_string() } else { PANEL_A.to_string() };
        self.status = format!(
            "② panel_bg = {} → ImplicitAnimation 拦截 set_widget_attr 起 400ms ease-out 补间",
            self.panel_bg,
        );
    }

    /// ③ 触发 V5 冲突：翻转 `show_conflict` ⇒ 下一轮回调收尾的 `reconcile_states` 判到 (conflict_host)
    /// 跃变至 warn 态；遍历覆盖属性 (background-color / padding-left) 时——
    /// - `background-color` 在 `attr_bindings` 里（DSL `background-color: {{conflict_bg}}` 已登记）
    ///   ⇒ `warn_state_conflict_once` **去重**打一条 warn（同 (host, attr) 只一次，避免每轮刷屏）+ 跳过；
    /// - `padding-left` 未被绑定 ⇒ 走 V2/V3（本页声明了 `from: "*" to: "warn" property: "padding-left"`
    ///   的过渡 ⇒ 命中起补间；回基态时无匹配的 `from: "warn"` ⇒ 落 V3 立即赋值）。
    ///
    /// 观察点：告警只打一次（首次跃变到 warn 时），后续翻转 warn↔base 只在 padding 上来回过渡/立即，
    /// 颜色始终跟 `conflict_bg` 绑定值（本页里保持 PANEL_A 常量、未翻转，故肉眼看上去颜色不变）。
    #[callback]
    async fn trigger_conflict(&mut self) {
        self.show_conflict = !self.show_conflict;
        self.status = format!(
            "③ show_conflict = {} → 跃变到 warn：background-color 被绑定赢（V5 去重告警一次）、padding-left 未被绑定生效",
            self.show_conflict,
        );
    }

    /// 复位：三态字段全归初值。三态字段的翻转会在下一轮回调收尾里同时驱动
    /// `reconcile_states` 与 `apply_callback_replay`——card_host 从 expanded→base、conflict_host 从
    /// warn→base、panel_host 从当前色回落 PANEL_A（各自按过渡/隐式动画规则起补间或立即赋值）。
    #[callback]
    async fn reset_states(&mut self) {
        self.expanded = false;
        self.panel_bg = PANEL_A.to_string();
        self.conflict_bg = PANEL_A.to_string();
        self.show_conflict = false;
        self.status = "已复位：collapsed · panel=A · 未触发 V5".to_string();
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    /// 门禁侧钉子：本页必须真的把三个 M26 结构标签写进 `.ui`，且宿主归属正确（三 tag 都落在
    /// 具体 VLayout 直接子节点里，非视图根直属 ⇒ 不会走 `collect_states_walk` 的 `None` 告警丢弃分支）；
    /// 控制回调齐备；根为 VLayout（原地进入/返回）。
    #[test]
    fn state_machine_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/state_machine")
            .expect("view 'ac/state_machine' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "state_machine empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/state_machine"));
        // 三个 M26 结构标签都在页面里出现
        assert!(ui.contains("VisualState"), "missing VisualState tag");
        assert!(ui.contains("VisualStateTransition"), "missing VisualStateTransition tag");
        assert!(ui.contains("ImplicitAnimation"), "missing ImplicitAnimation tag");
        // ① VisualState 折叠卡片：when 走 M25 唯一求值器（`{{expanded}}` 表达式形态）+
        // 覆盖块两属性（数值 height + 颜色 background-color）。
        assert!(ui.contains("when: {{expanded}}"), "missing when binding expression");
        assert!(ui.contains("name: \"expanded\""), "missing state name");
        // ② ImplicitAnimation：property 限定 + 绑定的宿主字段。
        assert!(ui.contains("property: \"background-color\""), "missing implicit anim property");
        assert!(ui.contains("{{panel_bg}}"), "missing panel_bg binding");
        // ③ V5 冲突演示：宿主既有 {{conflict_bg}} 绑定、又挂 VisualState 覆盖同名属性。
        assert!(ui.contains("{{conflict_bg}}"), "missing conflict_bg binding (V5 demo)");
        assert!(ui.contains("name: \"warn\""), "missing warn state name (V5 demo)");
        // 五个控制回调全部落页
        for h in [
            "toggle_expanded", "toggle_panel_bg", "trigger_conflict", "reset_states", "goto_examples_home",
        ] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }
}
