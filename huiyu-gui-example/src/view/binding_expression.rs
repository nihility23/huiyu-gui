//! 表达式绑定示例（M25·A 组实机页，对应 Roadmap V3 的四例）
//!
//! `.ui` 里的 `{{}}` 此前只能整段写一个字段名；本页演示改造后的**表达式**形态（一期语法域定死）：
//!
//! 1. **算术 + 布局通道**：`width: {{panel * ratio}}` / `height: {{panel * ratio * 0.55}}`。
//!    布局类属性被 `locate` 在组件构建**之前**消费，故这类绑定走 `layout_bindings`：
//!    求值 → `parse_layout_value` 归成 `AttrValue::Number(n, None)`（与 `240px` 同一条解析路径，
//!    不新造第二套）→ 重跑 locate → 复用 resize 的整树重建管线重排。
//!    `hidden: {{count == 0}}` 同理（命中即整棵子树不占位、不渲染，`is_hidden_component` 级联）。
//! 2. **三元 + 普通属性通道**：`background-color: {{ok ? "#2ecc71" : "#e74c3c"}}`、
//!    `text: {{ok ? "状态正常…" : "状态异常…"}}`。非布局属性走 `attr_bindings → set_widget_attr`。
//! 3. **模板混排**：`` text: `共 {{total}} 项 · 剩余 {{total - used}} · 已用 {{round(used / total * 100)}}%` ``
//!    ——一句里多个标记，全部经同一条出口 `interp::render_template`（M25·C2 收口，此前有两份重复扫描）。
//! 4. **函数白名单**：`min max abs clamp round floor ceil sgn len upper lower trim fmt`（定长表，
//!    未知名 ⇒ 诊断）。本页用到 `round / min / clamp / len / upper / trim`。
//! 5. **容器内嵌件**：`ScrollView` / `Badge` / `Dialog` 三处的内容子件由宿主内部创建、不进主
//!    注册表，历史上内层 `{{}}` 静默不绑定 ⇒ 四处登记点里的另三处各钉一枚实机钉子（内层表达式
//!    与页面顶层同源同一条下发通道，经宿主的 `set_inner_widget_attr` 穿透）。
//!
//! ## 失败口径（A5：绝不 panic、绝不下传 NaN）
//!
//! 「total = 0」按钮把 `total` 置零，让模板里的 `used / total` 触发**除零**：按**属性级冻结**
//! （定案 A，2026-11-13 拍板），一句里**任一**标记失败 ⇒ **整句**保持上一次文本（三个标记一起旧），
//! 绝不下发带空洞的半旧文本；恢复 `total`（重置）后整句一起跟上。表达式里出现的 `-` 现在按
//! **减法**解释（改造前 `{{w-20}}` 被整体当字段名 ⇒ 静默空值）。语法错 / 未知字段同理：
//! 属性**保持原值**，不会把空串或 NaN 写进布局。解释器层（`interp::render_template`）仍只负责
//! 「纯合成 + 回报诊断」，冻结发生在下发侧 `WidgetFactory::eval_binding_expr`；钉它的常驻门禁是
//! core 侧 `template_eval_failure_freezes_the_whole_attribute`。
//!
//! ## 与收尾三段的关系（M25·B 组）
//!
//! 本页没有 `data:` / `options` 集合绑定 ⇒ 宏生成的脏集恒为空 ⇒ 回调收尾的**整轮数据回灌被跳过**
//! （`SyncPlan::Skip`）；标量侧则按字段快照只重放下游标变化的那几条（`apply_attr_bindings_min`）。
//! 想读账：`HYGUI_PERF=1` 跑起来，日志 `perf|callback` 会分列 `attr=` / `layout=` / `sync=`
//! 与 `replay_calls=` / `replay_skipped=`。
//!
//! 根为 `VLayout`（非 `Window`）：进入本页为原地替换，「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口。UI 见 `assets/ui/ac/binding_expression.ui`。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 表达式绑定演示视图模型。
///
/// 字段类型刻意混用：算术操作数用 `i32` / `f64`（`get_field` 取回的是 `to_string()` 的**纯数字文本**，
/// 故能被表达式数值化）；`keyword` 用 `String` 喂 `len/upper/trim`；`ok` 用 `bool`（其文本
/// `"true"` / `"false"` 由求值侧的真值判定识别，不需要额外转换）。
#[view("ui/ac/binding_expression.ui")]
pub struct BindingExpressionDemo {
    /// 布局表达式的基准宽度（`width: {{panel * ratio}}`），单位 px
    pub panel: i32,
    /// 布局表达式的比例因子（同上第二条操作数），范围 0.2..0.9
    pub ratio: f64,
    /// 总数（模板算术源）；置 0 可触发 `used / total` 的除零诊断
    pub total: i32,
    /// 已用数（模板算术源，与 `total` 共同参与比较与三元判定）
    pub used: i32,
    /// 待办数（驱动 `hidden: {{count == 0}}` 与 `{{count > 3 ? … : …}}`）
    pub count: i32,
    /// 状态位（驱动两处三元：底色与文案）
    pub ok: bool,
    /// 文本源（喂 `len` / `upper` / `trim`）
    pub keyword: String,
}

/// `panel` 的取值区间（与 UI 里 `clamp(panel, 200, 400)` 的展示口径对齐下限）
const PANEL_MIN: i32 = 200;
const PANEL_MAX: i32 = 720;
/// `ratio` 的取值区间与步进（步进 0.05 用 f64 累加，展示侧靠 `round(ratio * 100) / 100` 归整）
const RATIO_MIN: f64 = 0.2;
const RATIO_MAX: f64 = 0.9;
const RATIO_STEP: f64 = 0.05;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl BindingExpressionDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值。注册流程随后会跑一次全量绑定重放完成首帧求值
    async fn on_create(&mut self) {
        debug!("[BindingExpressionDemo] View created");
        self.panel = 560;
        self.ratio = 0.6;
        self.total = 20;
        self.used = 6;
        self.count = 2;
        self.ok = true;
        self.keyword = "huiyu gui".to_string();
    }

    // ===== 布局表达式：panel / ratio =====

    /// 基准宽度 −80px（`width: {{panel * ratio}}` 随之重排，兄弟弹性区被拉伸）
    #[callback]
    async fn less_panel(&mut self) {
        self.panel = (self.panel - 80).clamp(PANEL_MIN, PANEL_MAX);
    }

    /// 基准宽度 +80px
    #[callback]
    async fn more_panel(&mut self) {
        self.panel = (self.panel + 80).clamp(PANEL_MIN, PANEL_MAX);
    }

    /// 比例 −0.05
    #[callback]
    async fn less_ratio(&mut self) {
        self.ratio = (self.ratio - RATIO_STEP).clamp(RATIO_MIN, RATIO_MAX);
    }

    /// 比例 +0.05
    #[callback]
    async fn more_ratio(&mut self) {
        self.ratio = (self.ratio + RATIO_STEP).clamp(RATIO_MIN, RATIO_MAX);
    }

    // ===== 模板算术与比较：total / used =====

    /// 已用 +1（夹到 `total`，让「已全部用完 / 过半 / 不足一半」三档都能走到）
    #[callback]
    async fn more_used(&mut self) {
        self.used = (self.used + 1).clamp(0, self.total.max(0));
    }

    /// 已用 −1
    #[callback]
    async fn less_used(&mut self) {
        self.used = (self.used - 1).max(0);
    }

    /// `total` 置 0：模板里 `used / total` 即除零 ⇒ 一条去重诊断 + **整句**保持原值（定案 A：
    /// 属性级冻结，同串的 `共 {{total}} 项` / `剩余 …` 也一起旧，不会只有失败那个标记是空洞）。
    #[callback]
    async fn zero_total(&mut self) {
        self.total = 0;
        self.used = 0;
        debug!("[BindingExpressionDemo] total = 0，用于触发除零诊断（整句属性应保持原值）");
    }

    // ===== 内嵌件通道：Dialog =====

    /// 弹开本页尾部的 `Dialog`：其内容子件由 Dialog 自身持有（不进主注册表），
    /// 内层那一句反引号模板的表达式登记走 `register_dialog_inner_bindings`，
    /// 与页面上方共用同一字段源 ⇒ 弹开前改字段，弹窗里那应与页面同值。
    #[callback]
    async fn open_dlg(&mut self) {
        global_api::show_dialog_by_ui_name("ui/ac/binding_expression");
    }

    // ===== 三元与状态：ok / count =====

    /// 切换 `ok`：`background-color` 与 `text` 两处三元的分支同时翻转
    #[callback]
    async fn toggle_ok(&mut self) {
        self.ok = !self.ok;
    }

    /// 待办 +1（`count > 0` 时那块待办提示由 `hidden` 表达式恢复占位）
    #[callback]
    async fn more_count(&mut self) {
        self.count += 1;
    }

    /// 清空待办：`count == 0` ⇒ `hidden: {{count == 0}}` 命中，整块从布局里消失
    #[callback]
    async fn clear_count(&mut self) {
        self.count = 0;
    }

    /// 恢复初值
    #[callback]
    async fn reset_all(&mut self) {
        self.panel = 560;
        self.ratio = 0.6;
        self.total = 20;
        self.used = 6;
        self.count = 2;
        self.ok = true;
        self.keyword = "huiyu gui".to_string();
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    /// 门禁侧钉子：本页必须真的把「表达式」写进 `.ui`（而不是退化成纯字段绑定），
    /// 且四处通道各有一处：布局算术 / 普通属性三元 / 模板多标记 / 容器内嵌件（ScrollView + Badge + Dialog）。
    ///
    /// 内嵌件三处是 M25·V3 补的覆盖面：登记点本身无头可测（见 core 侧
    /// `badge_inner_expression_binding_is_collected` / `dialog_inner_expression_binding_is_collected`），
    /// 但「演示页到底有没有内嵌件表达式用例」只能在这里钉——此前判据只能证明 Dialog/Badge
    /// 两处**没有可测对象**（用例数为 0），而不是「测不到」。
    #[test]
    fn binding_expression_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/binding_expression")
            .expect("view 'ac/binding_expression' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "binding_expression empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/binding_expression"));
        // ① 布局类表达式（算术 + 两条操作数都是字段）
        assert!(ui.contains("width: {{panel * ratio}}"), "missing layout expression");
        // ② `hidden` 走布局通道（is_layout_attr 含 hidden）
        assert!(ui.contains("hidden: {{count == 0}}"), "missing hidden expression");
        // ③ 普通属性三元（含 `#` 色值，验证表达式里的字符串字面量完好）
        assert!(
            ui.contains(r##"background-color: {{ok ? "#2ecc71" : "#e74c3c"}}"##),
            "missing ternary color binding"
        );
        // ④ 模板多标记 + 函数白名单 + 除零源
        assert!(ui.contains("{{round(used / total * 100)}}"), "missing template function");
        // ⑤ 容器内嵌件之一：ScrollView（四处登记点里唯一有 layout 分流的那处）
        assert!(ui.contains("{{round(panel / 2)}}"), "missing scrollview inner expression");
        // ⑥ 容器内嵌件之二：Badge 内容子件（不进主注册表，由 `register_badge_inner_bindings` 按子件 id 收）
        assert!(
            ui.contains(r##"text: {{panel > 480 ? "宽面板" : "窄面板"}}"##),
            "missing badge inner expression"
        );
        // ⑦ 容器内嵌件之三：Dialog 内容子件（反引号模板混三个表达式标记，经 set_inner_widget_attr 穿透）
        assert!(
            ui.contains(r##"{{ok ? "状态正常" : "状态异常"}} · {{count > 3 ? "积压偏多" : "尚可"}}"##),
            "missing dialog inner template"
        );
        assert!(ui.contains("Dialog {"), "missing dialog overlay for inner binding case");
        // 控制回调齐备
        for h in [
            "less_panel", "more_panel", "less_ratio", "more_ratio", "more_used", "less_used",
            "zero_total", "toggle_ok", "more_count", "clear_count", "reset_all", "open_dlg",
        ] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }
}
