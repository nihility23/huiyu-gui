/// 清空注册表（仅供单测隔离使用；生产链路不调用）。
#[cfg(test)]
pub fn clear_component_defs() {
    COMPONENT_REGISTRY.write().unwrap().clear();
}
#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 收集一棵布局树里出现的全部节点名（tag）。
    fn collect_layout_names(results: &[huiyu_gui_ui::tree::locate::LayoutResult], out: &mut Vec<String>) {
        for r in results {
            out.push(r.name.clone());
            collect_layout_names(&r.children, out);
        }
    }

    /// 门禁①：注册表命中——解析期扫到顶层 Component 后，按名可查回模板与形参默认值。
    #[test]
    fn registry_hit_after_extract() {
        let mut top = parse_layout(
            r#"Component { name: "M22HitScore"; text: "总分"; max-score: 100 }"#,
        );
        extract_dsl_component_defs(&mut top);

        let def = lookup_component_def("M22HitScore").expect("顶层 Component 应被注册命中");
        assert_eq!(def.name, "M22HitScore");
        assert!(matches!(def.params.get("text"), Some(AttrValue::String(s)) if s == "总分"));
        assert!(matches!(def.params.get("max-score"), Some(AttrValue::Number(n, _)) if (*n - 100.0).abs() < 1e-6));
        // name 元键不进形参表
        assert!(!def.params.contains_key("name"));
    }

    /// 门禁②：Component 块不进入 locate 布局——提取后只剩 Window，布局树里没有名为 Component 的节点。
    #[test]
    fn component_block_excluded_from_layout() {
        let mut top = parse_layout(r#"Component { name: "M22NoLayout"; Label { text: "hi" } }"#);
        let mut win = parse_layout(r#"Window { title: "T"; Label { text: "body" } }"#);
        top.append(&mut win);
        extract_dsl_component_defs(&mut top);

        // 顶层定义已被摘除，只剩 Window。
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].tag, "Window");

        let layouts = huiyu_gui_ui::tree::locate::locate(&top);
        let mut names = Vec::new();
        collect_layout_names(&layouts, &mut names);
        assert!(
            !names.iter().any(|n| n == "Component"),
            "Component 定义块不应进入布局，实际节点名: {:?}",
            names
        );
    }

    /// 门禁③：嵌套在容器内的定义按未知标签处理——不注册、且仍留在树里（交下游工厂消化），并触发告警分支。
    #[test]
    fn nested_definition_treated_as_unknown_tag() {
        let mut top = parse_layout(
            r#"VLayout { Component { name: "M22Nested"; Label { text: "x" } } }"#,
        );
        extract_dsl_component_defs(&mut top);

        // 嵌套定义不进注册表。
        assert!(lookup_component_def("M22Nested").is_none(), "嵌套 Component 不应被注册");

        // 仍留在 VLayout 的 children 里（后续由工厂 `_` 分支按未知标签处理）。
        let vlayout = &top[0];
        assert_eq!(vlayout.tag, "VLayout");
        assert!(
            vlayout.children.iter().any(|c| c.tag == "Component"),
            "嵌套 Component 块应保留在树中而非被静默删除"
        );
    }

    /// 门禁④：同名重复注册覆盖 + 返回 overridden=true。
    #[test]
    fn duplicate_registration_overrides() {
        let mk = |text: &str| ComponentDef {
            name: "M22Dup".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([("text".to_string(), AttrValue::String(text.to_string()))]),
        };
        // 首次注册：不应报告覆盖。
        assert!(!register_component_def(mk("第一次")), "首次注册不应是覆盖");
        let first = lookup_component_def("M22Dup").unwrap();
        assert!(matches!(first.params.get("text"), Some(AttrValue::String(s)) if s == "第一次"));

        // 二次同名注册：应报告覆盖且新值生效。
        assert!(register_component_def(mk("第二次")), "同名重复注册应报告覆盖");
        let second = lookup_component_def("M22Dup").unwrap();
        assert!(matches!(second.params.get("text"), Some(AttrValue::String(s)) if s == "第二次"));
    }

    /// 门禁⑤（D3）：内置 tag 名不可覆盖——`name` 命中内置组件时忽略自定义定义，不注册。
    #[test]
    fn builtin_tag_cannot_be_overridden() {
        let mut top = parse_layout(r#"Component { name: "Button"; text: "劫持" }"#);
        extract_dsl_component_defs(&mut top);
        assert!(lookup_component_def("Button").is_none(), "内置 tag 名不应被注册为自定义模板");
        // 定义块仍被摘出顶层，避免鬼影节点进布局。
        assert!(top.iter().all(|c| c.tag != "Component"));
    }

    // ---------- A2/A3/A4 展开相关辅助与用例 ----------

    /// 先提取注册顶层定义（不展开），断言命中。返回时注册表已持有该模板。
    fn register_def(ui: &str, name: &str) {
        let mut top = parse_layout(ui);
        extract_dsl_component_defs(&mut top);
        assert!(lookup_component_def(name).is_some(), "注册失败: {}", name);
    }

    /// 解析一段使用处 DSL，走与主链路同口径的 extract+expand，返回展开后的顶层树。
    fn expand_usage(ui: &str) -> Vec<Component> {
        let mut top = parse_layout(ui);
        extract_dsl_component_defs(&mut top);
        expand_custom_components(&mut top);
        top
    }

    /// 递归收集一棵树里所有组件 id。
    fn collect_ids(components: &[Component], out: &mut Vec<u64>) {
        for c in components {
            out.push(c.id);
            collect_ids(&c.children, out);
        }
    }

    /// 在子节点中按 tag 找第一个。
    fn find_child<'a>(comp: &'a Component, tag: &str) -> Option<&'a Component> {
        if comp.tag == tag {
            return Some(comp);
        }
        for ch in &comp.children {
            if let Some(f) = find_child(ch, tag) {
                return Some(f);
            }
        }
        None
    }

    /// 门禁⑥（A2）：单根模板展开为定义体子树；形参实参覆盖与默认值均生效。
    #[test]
    fn expand_single_root_and_params() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        // 使用处传形参 → 覆盖默认。
        let out = expand_usage(r#"M22ExCard { title: "心电图" }"#);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].tag, "Label", "单根模板应直接内联为定义体根");
        assert!(
            matches!(out[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "心电图"),
            "使用处形参应覆盖默认值"
        );

        // 使用处不传 → 用声明即默认。
        let d = expand_usage(r#"M22ExCard {}"#);
        assert!(
            matches!(d[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "默认"),
            "未传形参应用默认值"
        );
    }

    /// 门禁⑦（A2/A4）：使用处非形参属性（id/width）透传到实例根，供 widget 注册/布局定位。
    #[test]
    fn expand_passthrough_layout_attrs() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        let out = expand_usage(r#"M22ExCard { title: "T"; id: "card1"; width: 200px }"#);
        assert_eq!(out[0].tag, "Label");
        assert!(
            matches!(out[0].attributes.get("id"), Some(AttrValue::String(s)) if s == "card1"),
            "id 应透传到实例根"
        );
        assert!(
            matches!(out[0].attributes.get("width"), Some(AttrValue::Number(n, _)) if (*n - 200.0).abs() < 1e-6),
            "width 应透传到实例根"
        );
    }

    /// 门禁⑧（A3）：形参收到运行期绑定（`{{field}}`）时保留为 Interpolation；非形参 `{{slot}}` 原样留。
    #[test]
    fn expand_runtime_binding_preserved() {
        register_def(
            r#"Component { name: "M22ExBind"; title: "d"; Label { text: {{title}} } }"#,
            "M22ExBind",
        );
        // 形参实参本身是个运行期绑定→展开后仍为 Interpolation，交 View 字段驱动。
        let out = expand_usage(r#"M22ExBind { title: {{username}} }"#);
        assert_eq!(out[0].tag, "Label");
        assert!(
            matches!(out[0].attributes.get("text"), Some(AttrValue::Interpolation(f)) if f == "username"),
            "形参收到运行期绑定时应保留为 Interpolation"
        );
    }

    /// 门禁⑨（A2）：多根定义包一层 VLayout；模板内非形参 `{{score}}` 原样保留交运行期。
    #[test]
    fn expand_multi_root_wraps_vlayout() {
        register_def(
            r#"Component { name: "M22ExMix"; title: "d"; Label { text: {{title}} } Badge { value: {{score}} } }"#,
            "M22ExMix",
        );
        let out = expand_usage(r#"M22ExMix { title: "甲" }"#);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].tag, "VLayout", "多根定义应被包裹为单层 VLayout");
        assert_eq!(out[0].children.len(), 2);
        let label = find_child(&out[0], "Label").expect("应含 Label");
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "甲"));
        let badge = find_child(&out[0], "Badge").expect("应含 Badge");
        assert!(
            matches!(badge.attributes.get("value"), Some(AttrValue::Interpolation(f)) if f == "score"),
            "非形参 {{score}} 应原样保留为运行期绑定"
        );
    }

    /// 门禁⑩（A2）：模板单根本身又是自定义 tag 时能继续解析（复合）。
    #[test]
    fn expand_nested_custom_composition() {
        register_def(r#"Component { name: "M22ExLeaf"; Label { text: "leaf" } }"#, "M22ExLeaf");
        register_def(r#"Component { name: "M22ExMid"; M22ExLeaf {} }"#, "M22ExMid");
        let out = expand_usage(r#"M22ExMid {}"#);
        assert_eq!(out[0].tag, "Label", "Mid → Leaf → Label 应逐层展开至内置根");
        assert!(matches!(out[0].attributes.get("text"), Some(AttrValue::String(s)) if s == "leaf"));
    }

    /// 门禁⑪（A4）：同一模板两次展开的实例树 id 集合不相交。
    #[test]
    fn expand_two_instances_disjoint_ids() {
        register_def(
            r#"Component { name: "M22ExCard"; title: "默认"; Label { text: {{title}} } }"#,
            "M22ExCard",
        );
        let a = expand_usage(r#"M22ExCard { title: "1" }"#);
        let b = expand_usage(r#"M22ExCard { title: "2" }"#);
        let mut ia = Vec::new();
        collect_ids(&a, &mut ia);
        let mut ib = Vec::new();
        collect_ids(&b, &mut ib);
        assert!(!ia.is_empty() && !ib.is_empty());
        assert!(
            ia.iter().all(|x| !ib.contains(x)),
            "两次展开的实例 id 必须不相交，实际 a={:?} b={:?}",
            ia,
            ib
        );
    }

    /// 门禁⑫（A2 循环防护）：模板直接引用自身时，深度守卫应截断、不栈溢出。
    #[test]
    fn expand_self_reference_cycle_guard() {
        register_def(r#"Component { name: "M22ExSelf"; M22ExSelf {} }"#, "M22ExSelf");
        // 不崩即证明深度守卫生效（递归被截断）。
        let out = expand_usage(r#"M22ExSelf {}"#);
        assert_eq!(out.len(), 1, "自引用展开应被深度守卫截断而非无限增长");
    }

    /// 门禁⑬（A3 回调形参）：模板内 `@event` 属性同样参与形参替换——handler 名可由
    /// 使用处实参注入（对标 QML `onXxx` 赋值），多实例各接各的 View 回调。
    #[test]
    fn expand_callback_param_substitution() {
        register_def(
            r#"Component { name: "M22ExCb"; onTap: ""; Button { @click: {{onTap}} } }"#,
            "M22ExCb",
        );
        // 使用处传 handler 名 → @click 字面替换为字符串（绑定采集按普通 handler 注册）。
        let out = expand_usage(r#"M22ExCb { onTap: "score_up" }"#);
        assert_eq!(out[0].tag, "Button");
        assert!(
            matches!(out[0].attributes.get("@click"), Some(AttrValue::String(h)) if h == "score_up"),
            "回调形参的 handler 名应被替换进 @click"
        );
        // 未传 → 落默认空串（空 handler 名命不中任何 #[callback] 方法，等效未接线）。
        let d = expand_usage(r#"M22ExCb {}"#);
        assert!(
            matches!(d[0].attributes.get("@click"), Some(AttrValue::String(h)) if h.is_empty()),
            "回调形参未传实参时应落声明即默认"
        );
    }

    /// 门禁⑭（A3 透传）：使用处写的 `@event` 属非形参属性，与 id/width 一同透传到实例根
    /// （组件整体级 `@click: "handler"` 与直接写在根元素上等效）。
    #[test]
    fn expand_usage_event_passthrough_to_root() {
        register_def(
            r#"Component { name: "M22ExEvt"; Button { text: "inner" } }"#,
            "M22ExEvt",
        );
        let out = expand_usage(r#"M22ExEvt { id: "card9"; @click: "on_card" }"#);
        assert_eq!(out[0].tag, "Button");
        assert!(
            matches!(out[0].attributes.get("@click"), Some(AttrValue::String(h)) if h == "on_card"),
            "使用处 @click 应透传到实例根"
        );
        assert!(
            matches!(out[0].attributes.get("id"), Some(AttrValue::String(s)) if s == "card9"),
            "id 应与 @event 一并透传"
        );
    }
}
