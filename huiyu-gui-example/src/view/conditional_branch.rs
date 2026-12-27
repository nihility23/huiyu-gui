//! 条件分支组件演示页（`Case` / `When` / `Else`，以组件形式提供条件）
//!
//! 本页演示**条件分支组件**：在 `.ui` 的 `Case` 容器里按序写 `When { condition: {{...}} ... }` 与
//! 可选 `Else { ... }`，框架在解析期把结构节点脱糖为各分支的 `hidden: {{表达式}}`（见
//! `huiyu_gui_ui::tree::case_when::fold_case_when`），命中语义交给运行期既有 `hidden` 通道
//! （布局绑定 → `eval_binding_expr` 解析 → 重排 → `is_hidden_component` 级联截断）。因此：
//! 求值为真的**第一个**分支照常构建，其余分支整棵子树**不建件、不占位、不渲染、不响应事件**。
//! **不新写第二个求值器**——复用  的单一求值出口。
//!
//! 五个演示分区（对应计划）：
//! 1. **三分支互斥**：`Case` + 两个 `When` + `Else` 随 `mode` 切换，恰一支可见。
//! 2. **无 Else · 全不命中即全隐**：只写 `When`，都不满足时两块都不显示。
//! 3. **Repeater 行作用域**：委托模板里的 `Case / When / Else` 按**每行** `done` 字段独立显隐
//!    （行字段能整条解出 ⇒ 按行烘成字面，见 `repeater::bake_hidden_expression`）。
//! 4. **嵌套容器内 Case/When/Else**：分支落在一个 `VLayout`（含子树）与一个 `Label` 之间，验证级联整棵子树。
//! 5. **短路与失败容错**：条件 `show && (100 / denom >= 0)` —— `show=false` 时 `&&` **短路**、
//!    除法式子根本不参与（不炸）；`show=true, denom=0` 时除法**失败** ⇒ 去重诊断 + 该件的
//!    `hidden` **保持原值不翻面**（定案 A 的属性级冻结，故可能出现「命中支仍可见」），
//!    **绝不整块消失、绝不 panic**。
//!
//! 已知边界：`hidden` 加在 `Badge` 根上有自有语义（`is_hidden_component` 不走常规显隐截断）；
//! List/Tree/Table 的**虚拟化行**行作用域条件属 Phase 2，本页只覆盖 Repeater（Phase 1）。
//!
//! 根为 `VLayout`（非 `Window`）：进入本页为原地替换，「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口。UI 见 `assets/ui/ac/conditional_branch.ui`。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// Repeater 行作用域演示数据项：`done` 为 `"true"` / `"false"` 文本，委托模板里的
/// `When { condition: {{done}} }` / `Else` 折叠出的 `hidden` 表达式按**当前行**的 `done` 求值。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct CondRow {
    #[key]
    pub id: u64,
    pub name: String,
    /// 完成标志（文本 "true"/"false"），驱动该行两分支标签的互斥显隐
    pub done: String,
}

impl CondRow {
    pub fn new(id: u64, name: &str, done: bool) -> CondRow {
        CondRow { id, name: name.to_string(), done: done.to_string() }
    }
}

/// 条件分支组件演示视图模型。
#[view("ui/ac/conditional_branch.ui")]
pub struct ConditionalBranchDemo {
    /// ① 三分支互斥的模式值：0=模式A / 1=模式B / 其余=兜底 else
    pub mode: i32,
    /// ② 分数：驱动「无 else 全不命中」（>90 优秀 / >60 及格 / 其余两块都隐）
    pub score: i32,
    /// ④ 嵌套开关：驱动容器内 `Case / When / Else` 两套子树
    pub nested: bool,
    /// ⑤ 短路守卫位：false 时 `&&` 短路、除法不参与
    pub show: bool,
    /// ⑤ 除数：0 会让命中支的除法失败（演示失败容错）
    pub denom: i32,
    /// ③ Repeater 行作用域数据源
    pub rows: Vec<CondRow>,
    /// 底部状态回显
    pub status: String,
}

/// 初始 3 行演示数据（done 混合，验证各行独立显隐）
fn seed_rows() -> Vec<CondRow> {
    vec![
        CondRow::new(1, "任务 A", true),
        CondRow::new(2, "任务 B", false),
        CondRow::new(3, "任务 C", true),
    ]
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ConditionalBranchDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值。注册流程随后跑一次全量绑定重放完成首帧求值
    async fn on_create(&mut self) {
        debug!("[ConditionalBranchDemo] View created");
        self.mode = 0;
        self.score = 75;
        self.nested = false;
        self.show = false;
        self.denom = 1;
        self.rows = seed_rows();
        self.status = "（初始：模式A / 及格 / 收起 / 未命中）".to_string();
    }

    // ===== ① 三分支互斥 =====

    /// 循环切换 mode（0→1→2→0），演示互斥分支随字段翻转
    #[callback]
    async fn cycle_mode(&mut self) {
        self.mode = (self.mode + 1) % 3;
        self.status = format!("① mode = {} → 可见分支：{}", self.mode, match self.mode {
            0 => "模式 A",
            1 => "模式 B",
            _ => "其它（else）",
        });
    }

    // ===== ② 无 else · 全不命中即全隐 =====

    /// 分数 +10（夹到 0..120，覆盖 >90 / >60 / <=60 三档）
    #[callback]
    async fn more_score(&mut self) {
        self.score = (self.score + 10).clamp(0, 120);
        self.status = format!("② score = {} → {}", self.score, if self.score > 90 { "优秀" } else if self.score > 60 { "及格" } else { "两块都不显示（无 else）" });
    }

    /// 分数 −10
    #[callback]
    async fn less_score(&mut self) {
        self.score = (self.score - 10).clamp(0, 120);
        self.status = format!("② score = {} → {}", self.score, if self.score > 90 { "优秀" } else if self.score > 60 { "及格" } else { "两块都不显示（无 else）" });
    }

    // ===== ③ Repeater 行作用域 =====

    /// 翻转所有行的 done，演示各行按**自身**字段独立重算显隐（行作用域反应式）
    #[callback]
    async fn flip_rows(&mut self) {
        for r in &mut self.rows {
            r.done = if r.done == "true" { "false".to_string() } else { "true".to_string() };
        }
        let done_cnt = self.rows.iter().filter(|r| r.done == "true").count();
        self.status = format!("③ 已翻转各行完成状态：现 {} 行为『已完成』", done_cnt);
    }

    // ===== ④ 嵌套容器内 Case/When/Else =====

    /// 切换 nested，展开块与收起块互斥显隐（其中展开块是一整棵子树）
    #[callback]
    async fn toggle_nested(&mut self) {
        self.nested = !self.nested;
        self.status = format!("④ nested = {} → {}", self.nested, if self.nested { "展开子树" } else { "收起块" });
    }

    // ===== ⑤ 短路与失败容错 =====

    /// 切换 show：false 时 `&&` 短路（除法不参与）
    #[callback]
    async fn toggle_show(&mut self) {
        self.show = !self.show;
        self.status = format!("⑤ show = {} · denom = {}", self.show, self.denom);
    }

    /// denom 置 0：show=true 时命中支的 `100 / denom` 除零失败 ⇒ 该件 `hidden` 保持原值不翻面（页面不消失）
    #[callback]
    async fn zero_denom(&mut self) {
        self.denom = 0;
        self.status = format!("⑤ denom = 0（show={} 时该支条件求值失败 ⇒ 两支 hidden 各保持原值）", self.show);
    }

    /// denom 置 2：恢复有效除法
    #[callback]
    async fn two_denom(&mut self) {
        self.denom = 2;
        self.status = "⑤ denom = 2（除法有效，命中判定回归正常）".to_string();
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    /// 门禁侧钉子：本页必须真的把 `Case`/`When`/`Else` 写进 `.ui`，且五个分区各有落点，
    /// 控制回调齐备；根为 VLayout（原地进入/返回）。
    #[test]
    fn conditional_branch_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/conditional_branch")
            .expect("view 'ac/conditional_branch' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "conditional_branch empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/conditional_branch"));
        // 三种组件标签都在页面里出现
        assert!(ui.contains("Case {"), "missing Case container");
        assert!(ui.contains("When { condition: {{mode == 0}}"), "missing mode==0 When");
        assert!(ui.contains("When { condition: {{mode == 1}}"), "missing mode==1 When");
        assert!(ui.contains("Else {"), "missing Else branch");
        // ② 无 Else 段：两处阈值条件
        assert!(ui.contains("When { condition: {{score > 90}}"), "missing score>90 branch");
        assert!(ui.contains("When { condition: {{score > 60}}"), "missing score>60 branch");
        // ③ Repeater 行作用域
        assert!(ui.contains("model: {{rows}}"), "missing repeater model");
        assert!(ui.contains("When { condition: {{done}}"), "missing row-scope When");
        // ⑤ 短路 / 失败容错表达式
        assert!(ui.contains("{{show && (100 / denom >= 0)}}"), "missing short-circuit condition");
        for h in [
            "cycle_mode", "more_score", "less_score", "flip_rows",
            "toggle_nested", "toggle_show", "zero_denom", "two_denom", "goto_examples_home",
        ] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }
}
