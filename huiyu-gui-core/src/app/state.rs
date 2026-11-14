//! M26 · 状态机与隐式动画：DSL 结构标签的构建期数据模型
//!
//! 视图内以三个非可视结构标签声明「视觉状态」与其过渡动画：
//!
//! - `VisualState { name  when  <属性覆盖块> }`——一个命名状态：`when`（可空）为 M25 `{{}}`/裸字段
//!   表达式，运行期经 [`crate::ui::widget_factory::WidgetFactory::eval_binding_expr`] 求值为真则该态激活；
//!   其余属性即「覆盖块」，跃变到该态时逐条下发到宿主自身属性。
//! - `VisualStateTransition { from  to  property  duration  easing }`——声明从 `from` 态到 `to` 态、
//!   针对 `property`（可空 = 全部覆盖属性）的补间过渡；`from`/`to` 支持通配 `"*"`（任意源/目标）。
//! - `ImplicitAnimation { property  duration  easing }`——隐式动画：宿主自身经 `set_widget_attr`
//!   写入 `property` 时自动起补间（App.js 的 behavior 式声明）。
//!
//! 构建期（`WidgetFactory::register_view_with_box`）由 `collect_state_declarations` 从组件树
//! **锁步摘除**这些节点（同步移除 `components` 与 `layout_results`，规避 `build_widgets_recursive`
//! 的位置配对错位），解析为本模块三个定义结构，按**宿主绑定名**（`id:`/`name:`）登记进
//! [`crate::component::widget::widget_trait::WidgetRegistry`]，运行期由 `reconcile_states`（状态跃变）
//! 与 `set_widget_attr`（隐式动画拦截）驱动。
//!
//! 边界（诚实标注，与 Roadmap M26 决策一致）：
//! - **仅宿主自身**：覆盖块只改声明它的容器/视图根自己的属性，不支持命名后代 `target:` 叠加。
//! - **补间覆盖**：数值属性与颜色（`*-color`/`background`）走补间；文本内容为字符串不可插值 ⇒
//!   落「立即赋值」（终值即目标串）。Opacity 全渲染链未接线，本轮不拉通路。
//! - **高频零补间**：Scroll/MouseMove 等高频回调轮次内，过渡与隐式动画一律落立即赋值，不起补间，
//!   避免每帧塞满 `active_tweens` 拖垮帧率（判据复用 `callback_pump::is_high_frequency`）。
//! - 定义随**视图存活**（存于 `WidgetRegistry`，`clear()` 保留声明字段），不另立进程级表。

use std::collections::HashMap;

use crate::component::widget::property_animation::EasingCurve;

/// M26：`collect_state_declarations` 的构建期产物——按**宿主 widget id**（= 声明该结构标签的
/// 父组件 `Component.id`，与 `registry.insert(layout.id)` 的键同源、跨 resize/热重载整树重建保持稳定）
/// 分组收纳三类声明，以及宿主被覆盖属性的**基态字面量**（供状态回退/补间 `from` 取值）。
#[derive(Clone, Debug, Default)]
pub struct CollectedStates {
    /// 宿主 id → 该宿主的命名状态列表（按声明顺序，`reconcile_states` 取首个 `when` 为真者）。
    pub visual_states: HashMap<u64, Vec<VisualStateDef>>,
    /// 宿主 id → 该宿主声明的状态跃变过渡列表。
    pub transitions: HashMap<u64, Vec<StateTransitionDef>>,
    /// 宿主 id → 该宿主声明的隐式动画列表。
    pub implicit: HashMap<u64, Vec<ImplicitAnimDef>>,
    /// 宿主 id → `(属性名 → 基态字面量)`：取自宿主组件自身在 DSL 中对该属性的直接声明值（缺省 ⇒ 不收录）。
    /// 用作补间 `from` 的回落来源（`attr_value_memo` 未命中时）与状态回基态时的目标值。
    pub host_base: HashMap<u64, HashMap<String, String>>,
}

/// 一个命名视觉状态（`VisualState` 标签的构建期产物）。
#[derive(Clone, Debug, PartialEq)]
pub struct VisualStateDef {
    /// 状态名（`name:`，跃变比对与 `VisualStateTransition` 的 `from`/`to` 引用键）。
    pub name: String,
    /// 激活条件原文：`{{...}}` 模板 / 裸字段名 / 布尔字面量。`None` 或求值失败 ⇒ 该态不激活（回落基态）。
    pub when: Option<String>,
    /// 属性覆盖块：`(属性名, 目标值字面量)`，跃变到本态时逐条下发到宿主自身。
    /// 值取 DSL 字面量原文（经 `attr_text` 归一为字符串），数值/颜色端点解析交 `parse_tween_value`。
    pub overrides: Vec<(String, String)>,
}

/// 一条状态跃变过渡（`VisualStateTransition` 标签的构建期产物）。
#[derive(Clone, Debug, PartialEq)]
pub struct StateTransitionDef {
    /// 起始态名；`"*"` 匹配任意源态（含基态 `None`）。
    pub from: String,
    /// 目标态名；`"*"` 匹配任意目标态。
    pub to: String,
    /// 目标属性名；空串 `""` = 匹配该次跃变的**全部**覆盖属性。
    pub property: String,
    /// 补间时长（毫秒）。
    pub duration_ms: u64,
    /// 缓动曲线（缺省 `EaseInOut`）。
    pub easing: EasingCurve,
}

/// 一条隐式动画声明（`ImplicitAnimation` 标签的构建期产物）。
#[derive(Clone, Debug, PartialEq)]
pub struct ImplicitAnimDef {
    /// 目标属性名；空串 `""` = 匹配宿主**任意**经 `set_widget_attr` 写入的可补间属性。
    pub property: String,
    /// 补间时长（毫秒）。
    pub duration_ms: u64,
    /// 缓动曲线（缺省 `EaseInOut`）。
    pub easing: EasingCurve,
}

impl StateTransitionDef {
    /// 匹配一次跃变（旧态 `old`→新态 `new`）中属性 `attr` 是否命中本过渡声明。
    /// `from`/`to` 支持 `"*"` 通配；基态以空串参与匹配（`from: "*"` 或显式空亦匹配基态）。
    /// `property` 空串匹配任意属性。
    pub fn matches(&self, old: Option<&str>, new: Option<&str>, attr: &str) -> bool {
        let from_ok = self.from == "*" || self.from.as_str() == old.unwrap_or("");
        let to_ok = self.to == "*" || self.to.as_str() == new.unwrap_or("");
        let prop_ok = self.property.is_empty() || self.property == attr;
        from_ok && to_ok && prop_ok
    }
}

impl ImplicitAnimDef {
    /// 匹配一次 `set_widget_attr(host, attr, ..)` 写入是否命中本隐式动画声明。
    pub fn matches(&self, attr: &str) -> bool {
        self.property.is_empty() || self.property == attr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_wildcards_match_any() {
        let t = StateTransitionDef {
            from: "*".into(),
            to: "expanded".into(),
            property: "".into(),
            duration_ms: 200,
            easing: EasingCurve::EaseInOut,
        };
        // from "*" 匹配基态（None）与任意具名态。
        assert!(t.matches(None, Some("expanded"), "height"));
        assert!(t.matches(Some("collapsed"), Some("expanded"), "background-color"));
        // to 不符 ⇒ 不匹配。
        assert!(!t.matches(Some("collapsed"), Some("collapsed"), "height"));
    }

    #[test]
    fn transition_explicit_from_matches_base_via_empty() {
        let t = StateTransitionDef {
            from: "".into(),
            to: "expanded".into(),
            property: "height".into(),
            duration_ms: 200,
            easing: EasingCurve::Linear,
        };
        // from "" 显式匹配基态。
        assert!(t.matches(None, Some("expanded"), "height"));
        assert!(!t.matches(None, Some("expanded"), "width"), "property 限定不匹配其它属性");
        assert!(!t.matches(Some("collapsed"), Some("expanded"), "height"));
    }

    #[test]
    fn implicit_matches_property_or_all() {
        let specific = ImplicitAnimDef {
            property: "background-color".into(),
            duration_ms: 150,
            easing: EasingCurve::EaseOut,
        };
        assert!(specific.matches("background-color"));
        assert!(!specific.matches("height"));
        let any = ImplicitAnimDef {
            property: "".into(),
            duration_ms: 150,
            easing: EasingCurve::EaseOut,
        };
        assert!(any.matches("background-color"));
        assert!(any.matches("height"));
    }
}
