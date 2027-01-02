#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// 一个最小的 FieldGettable 数据项：字段名 → 字符串值。
    #[derive(Clone)]
    struct MapItem {
        fields: HashMap<String, String>,
    }
    impl crate::component::widget::list::FieldGettable for MapItem {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            self.fields.get(name).map(|s| huiyu_gui_common::Value::String(s.clone()))
        }
    }
    fn item(pairs: &[(&str, &str)]) -> MapItem {
        let mut fields = HashMap::new();
        for (k, v) in pairs {
            fields.insert(k.to_string(), v.to_string());
        }
        MapItem { fields }
    }
    fn node(tag: &str) -> Component {
        Component {
            id: 999,
            tag: tag.to_string(),
            attributes: HashMap::new(),
            hover_attributes: HashMap::new(),
            clicked_attributes: HashMap::new(),
            pressed_attributes: HashMap::new(),
            active_attributes: HashMap::new(),
            children: Vec::new(),
        }
    }

    #[test]
    fn collect_template_fields_excludes_index() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        let fields = collect_template_fields(&[label]);
        assert_eq!(fields, vec!["name".to_string()]);
    }

    #[test]
    fn bake_interpolation_resolves_item_field_and_index() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 3);
        // 命中项字段 → 烘成字面 String
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "张三"));
    }

    #[test]
    fn bake_keeps_unmatched_interpolation_for_view_binding() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("viewlevel".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 0);
        // 未命中项字段 → 保留 Interpolation，交视图绑定兜底
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::Interpolation(s)) if s == "viewlevel"));
    }

    #[test]
    fn bake_mixed_string_and_template() {
        let mut label = node("Label");
        label.attributes.insert(
            "text".into(),
            AttrValue::String("序号 {{index}} · {{name}}".into()),
        );
        let it = item(&[("name", "李四")]);
        bake_component(&mut label, &it, 7);
        assert!(
            matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "序号 7 · 李四")
        );
    }

    #[test]
    fn bake_expression_bakes_row_fields_and_keeps_view_fields() {
        let mut card = node("BoxLayout");
        card.attributes.insert(
            "margin-top".into(),
            AttrValue::Expression("hovered_index == index ? -2 : 0".into()),
        );
        let it = item(&[("idx", "3")]);
        bake_component(&mut card, &it, 3);
        assert!(
            matches!(card.attributes.get("margin-top"), Some(AttrValue::Expression(s)) if s == "hovered_index == 3 ? -2 : 0"),
            "行变量 index 应烘成字面量、视图字段 hovered_index 保留绑定形态，实得 {:?}",
            card.attributes.get("margin-top")
        );
    }

    #[test]
    fn bake_recurses_into_children() {
        let mut root = node("VLayout");
        let mut child = node("Label");
        child
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        root.children.push(child);
        let it = item(&[("name", "王五")]);
        bake_component(&mut root, &it, 1);
        assert!(matches!(
            root.children[0].attributes.get("text"),
            Some(AttrValue::String(s)) if s == "王五"
        ));
    }

    #[test]
    fn bake_stops_at_nested_repeater() {
        // 外层烘值不得下探内层 Repeater：内层 model 绑定与委托子树保持未烘。
        let mut inner_label = node("Label");
        inner_label.attributes.insert("text".into(), AttrValue::Interpolation("rowsname".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.attributes.insert("model".into(), AttrValue::Interpolation("rows".into()));
        inner_rep.children.push(inner_label);
        let mut root = node("VLayout");
        root.attributes.insert("x".into(), AttrValue::Interpolation("name".into()));
        root.children.push(inner_rep);
        let it = item(&[("name", "外层"), ("rowsname", "不应被烘")]);
        bake_component(&mut root, &it, 0);
        // 外层自身属性正常烘值。
        assert!(matches!(root.attributes.get("x"), Some(AttrValue::String(s)) if s == "外层"));
        // 内层 Repeater 的 model 与委托 Label 均未被外层烘值触碰。
        assert!(matches!(root.children[0].attributes.get("model"), Some(AttrValue::Interpolation(f)) if f == "rows"));
        assert!(matches!(
            root.children[0].children[0].attributes.get("text"),
            Some(AttrValue::Interpolation(s)) if s == "rowsname"
        ));
    }

    #[test]
    fn repeater_model_field_reads_model_then_data() {
        let mut rep = node("Repeater");
        assert_eq!(repeater_model_field(&rep), None);
        rep.attributes.insert("data".into(), AttrValue::Interpolation("rows".into()));
        assert_eq!(repeater_model_field(&rep).as_deref(), Some("rows"));
        rep.attributes.insert("model".into(), AttrValue::Interpolation("items".into()));
        // model 优先于 data。
        assert_eq!(repeater_model_field(&rep).as_deref(), Some("items"));
    }

    #[test]
    fn has_nested_repeater_detects_depth_any() {
        let mut deep = node("Label");
        deep.attributes.insert("text".into(), AttrValue::Interpolation("n".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.children.push(deep);
        let mut mid = node("VLayout");
        mid.children.push(inner_rep);
        assert!(has_nested_repeater(&[mid]));
        let plain = node("Label");
        assert!(!has_nested_repeater(&[plain]));
    }

    #[test]
    fn collect_template_fields_counts_inner_model_not_inner_delegate() {
        // 外层模板含内层 Repeater：应收集内层 model 字段名（rows），但**不**收集内层委托字段（rowsname）。
        let mut inner_label = node("Label");
        inner_label.attributes.insert("text".into(), AttrValue::Interpolation("rowsname".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.attributes.insert("model".into(), AttrValue::Interpolation("rows".into()));
        inner_rep.children.push(inner_label);
        let mut title = node("Label");
        title.attributes.insert("text".into(), AttrValue::Interpolation("title".into()));
        let mut row = node("VLayout");
        row.children.push(title);
        row.children.push(inner_rep);
        let fields = collect_template_fields(&[row]);
        assert!(fields.contains(&"title".to_string()), "外层字段应收集");
        assert!(fields.contains(&"rows".to_string()), "内层 model 字段应收集");
        assert!(!fields.contains(&"rowsname".to_string()), "内层委托字段不应计入外层");
    }

    // ========== 条件分支折叠出的 `hidden: {{表达式}}` 按行烘值（Phase 1 行作用域） ==========

    #[test]
    fn bake_folds_row_scoped_hidden_expression_to_literal() {
        // 折叠产物 `hidden: !(done)`：引用行字段 `done`，全部可解 ⇒ 按行求值烘成字面串。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done)".into()));
        let done_true = item(&[("done", "true")]);
        bake_component(&mut label, &done_true, 0);
        // done=true ⇒ !(true)=false ⇒ 可见（字面串 "false"）。
        assert!(matches!(label.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));

        let mut label2 = node("Label");
        label2
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done)".into()));
        let done_false = item(&[("done", "false")]);
        bake_component(&mut label2, &done_false, 0);
        // done=false ⇒ !(false)=true ⇒ 隐藏（字面串 "true"）。
        assert!(matches!(label2.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn bake_resolves_mutually_exclusive_branches_per_row() {
        // 一条 if/else 链折叠后：if 支 hidden=`!(a == 1)`、else 支 hidden=`(a == 1)`。
        // 同一行数据下两支必一真一假（互斥），逐行独立。
        let mut if_branch = node("Label");
        if_branch
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(a == 1)".into()));
        let mut else_branch = node("Label");
        else_branch
            .attributes
            .insert("hidden".into(), AttrValue::Expression("(a == 1)".into()));

        let a1 = item(&[("a", "1")]);
        bake_component(&mut if_branch, &a1, 0);
        bake_component(&mut else_branch, &a1, 0);
        // a==1 ⇒ if 可见(false)、else 隐藏(true)。
        assert!(matches!(if_branch.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));
        assert!(matches!(else_branch.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn bake_keeps_view_scoped_hidden_expression_as_binding() {
        // 条件引用了行数据解不出的字段（视图字段）⇒ 不烘，保留 `Expression` 交视图级布局绑定兜底。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(show_all)".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(
            label.attributes.get("hidden"),
            Some(AttrValue::Expression(e)) if e == "!(show_all)"
        ));
    }

    #[test]
    fn bake_only_touches_hidden_key_expression() {
        // advice §18：非 `hidden` 键上的表达式也会对本行可解出的字段做局部烘值，
        // 但视图字段（本行解不出）必须原样保留交视图级绑定兜底。
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Expression("name + 1".into()));
        let it = item(&[("name", "5")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(
            label.attributes.get("text"),
            Some(AttrValue::Expression(e)) if e == "5 + 1"
        ));

        let mut label2 = node("Label");
        label2
            .attributes
            .insert("text".into(), AttrValue::Expression("name + view_count".into()));
        bake_component(&mut label2, &it, 0);
        assert!(matches!(
            label2.attributes.get("text"),
            Some(AttrValue::Expression(e)) if e == "5 + view_count"
        ));
    }

    #[test]
    fn bake_supports_index_in_hidden_expression() {
        // `index` 在表达式里同样按行解出（首行隐藏、其余可见）。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(index == 0)".into()));
        let it = item(&[("name", "x")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(label.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));

        let mut label2 = node("Label");
        label2
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(index == 0)".into()));
        bake_component(&mut label2, &it, 3);
        assert!(matches!(label2.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn collect_template_fields_counts_hidden_expression_row_fields() {
        // 变更签名必须计入 `hidden` 表达式引用的行字段，否则该行字段翻转时快路径会跳过重烘。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done) || (count > 0)".into()));
        // advice §18：所有键上的表达式都对行字段做局部烘值，故其行字段同样计入签名，
        // 否则该字段翻转时 `already_built` 快路径会跳过重烘、把颜色/条件停在旧值。
        label
            .attributes
            .insert("text".into(), AttrValue::Expression("watched + 1".into()));
        let fields = collect_template_fields(&[label]);
        assert!(fields.contains(&"done".to_string()), "hidden 表达式行字段应计入签名");
        assert!(fields.contains(&"count".to_string()), "hidden 表达式行字段应计入签名");
        assert!(fields.contains(&"watched".to_string()), "非 hidden 表达式行字段也应计入签名");
    }

    // ========== §20：行内数字型布局绑定烘成类型化值，不能被 String 静默吞掉 ==========

    #[test]
    fn bake_binding_into_width_becomes_number() {
        // width: {{w}} + 行数据 w="24" ⇒ Number(24, None)，布局求解能直接消费。
        let mut box_node = node("VLayout");
        box_node
            .attributes
            .insert("width".into(), AttrValue::Interpolation("w".into()));
        bake_component(&mut box_node, &item(&[("w", "24")]), 0);
        assert!(
            matches!(box_node.attributes.get("width"), Some(AttrValue::Number(v, None)) if (*v - 24.0).abs() < 1e-6),
            "行内宽度应还原为 Number，实际 {:?}",
            box_node.attributes.get("width")
        );
    }

    #[test]
    fn bake_binding_keeps_px_unit_and_supports_keywords() {
        let mut b = node("VLayout");
        b.attributes.insert("height".into(), AttrValue::Interpolation("h".into()));
        bake_component(&mut b, &item(&[("h", "36px")]), 0);
        assert!(
            matches!(b.attributes.get("height"), Some(AttrValue::Number(v, Some(u))) if (*v - 36.0).abs() < 1e-6 && u == "px"),
            "带 px 单位应保留，实际 {:?}",
            b.attributes.get("height")
        );

        let mut m = node("VLayout");
        m.attributes.insert("width".into(), AttrValue::Interpolation("w".into()));
        bake_component(&mut m, &item(&[("w", "match_parent")]), 0);
        assert!(matches!(m.attributes.get("width"), Some(AttrValue::MatchParent)));

        let mut w = node("VLayout");
        w.attributes.insert("height".into(), AttrValue::Interpolation("h".into()));
        bake_component(&mut w, &item(&[("h", "wrap-content")]), 0);
        assert!(matches!(w.attributes.get("height"), Some(AttrValue::WrapContent)));
    }

    #[test]
    fn bake_binding_into_weight_is_weight_variant() {
        // weight 必须还原为 Weight(i32)，否则布局层的 total_weight 统计会漏掉它。
        let mut b = node("VLayout");
        b.attributes.insert("weight".into(), AttrValue::Interpolation("wt".into()));
        bake_component(&mut b, &item(&[("wt", "3")]), 0);
        assert!(matches!(b.attributes.get("weight"), Some(AttrValue::Weight(3))));
    }

    #[test]
    fn bake_binding_into_margin_shorthand_becomes_values() {
        let mut b = node("VLayout");
        b.attributes.insert("margin".into(), AttrValue::Interpolation("m".into()));
        bake_component(&mut b, &item(&[("m", "4px 8px 12px 16px")]), 0);
        match b.attributes.get("margin") {
            Some(AttrValue::Values(vals)) => {
                assert_eq!(vals.len(), 4);
                assert!(matches!(&vals[0], AttrValue::Number(v, Some(u)) if (*v - 4.0).abs() < 1e-6 && u == "px"));
                assert!(matches!(&vals[3], AttrValue::Number(v, Some(u)) if (*v - 16.0).abs() < 1e-6 && u == "px"));
            }
            other => panic!("margin 简写应还原为 Values，实际 {:?}", other),
        }
    }

    #[test]
    fn bake_template_and_quoted_string_into_layout_are_typed_too() {
        // `width: `{{w}}px`` 与 `width: "{{w}}"` 两种承载形态同样要还原。
        let mut t = node("VLayout");
        t.attributes.insert("width".into(), AttrValue::Template("{{w}}px".into()));
        bake_component(&mut t, &item(&[("w", "40")]), 0);
        assert!(
            matches!(t.attributes.get("width"), Some(AttrValue::Number(v, Some(u))) if (*v - 40.0).abs() < 1e-6 && u == "px"),
            "模板烘值应还原，实际 {:?}",
            t.attributes.get("width")
        );

        let mut s = node("VLayout");
        s.attributes.insert("width".into(), AttrValue::String("{{w}}".into()));
        bake_component(&mut s, &item(&[("w", "48")]), 0);
        assert!(
            matches!(s.attributes.get("width"), Some(AttrValue::Number(v, None)) if (*v - 48.0).abs() < 1e-6),
            "双引号串烘值应还原，实际 {:?}",
            s.attributes.get("width")
        );
    }

    #[test]
    fn bake_non_numeric_layout_value_falls_back_to_string() {
        // 行字段给出非数字文本（如错误占位）⇒ 保持 String，不伪造数值、不吞值。
        let mut b = node("VLayout");
        b.attributes.insert("width".into(), AttrValue::Interpolation("w".into()));
        bake_component(&mut b, &item(&[("w", "auto")]), 0);
        assert!(matches!(b.attributes.get("width"), Some(AttrValue::String(s)) if s == "auto"));
    }

    #[test]
    fn bake_text_binding_remains_string() {
        // 非布局属性（text）上的数字串必须保持 String，避免改变文本渲染语义。
        let mut l = node("Label");
        l.attributes.insert("text".into(), AttrValue::Interpolation("n".into()));
        bake_component(&mut l, &item(&[("n", "24")]), 0);
        assert!(matches!(l.attributes.get("text"), Some(AttrValue::String(s)) if s == "24"));
    }

    /// `Case/When` 折叠出的 `hidden` 同时引用行字段（`done`）与视图字段（`show`）时，
    /// 行字段必须就地烘成字面量，视图字段原样保留交视图级布局绑定兜底；
    /// 若把 `done` 原封不动留下，视图级求值必报「未知字段」并冻结该属性。
    /// advice §18：Repeater 模板支持条件/三元表达式（行字段就地烘值），
    /// 业务层无需为每行派生 `checked` / `border_width` 等纯 UI 字段。
    #[test]
    fn bake_ternary_expression_with_row_field_partially() {
        let mut l = node("Label");
        l.attributes.insert(
            "background-color".into(),
            AttrValue::Expression("checked ? \"#409EFF\" : \"transparent\"".into()),
        );
        bake_component(&mut l, &item(&[("checked", "true")]), 0);
        match l.attributes.get("background-color") {
            Some(AttrValue::Expression(e)) => {
                assert!(!e.contains("checked"), "行字段应烘成字面量，实际: {e}");
                assert!(e.contains("#409EFF"), "应保留三元真分支，实际: {e}");
            }
            Some(AttrValue::String(s)) => assert!(s.contains("#409EFF")),
            other => panic!("三元表达式应被局部烘值，实际 {:?}", other),
        }
    }

    #[test]
    fn bake_hidden_expression_partially_when_mixing_row_and_view_fields() {
        let mut l = node("Label");
        l.attributes.insert(
            "hidden".into(),
            AttrValue::Expression("(done) || !(done && show)".into()),
        );
        bake_component(&mut l, &item(&[("done", "true")]), 0);
        match l.attributes.get("hidden") {
            Some(AttrValue::Expression(e)) => {
                assert!(!e.contains("done"), "行字段 done 应烘成字面量，实际: {e}");
                assert!(e.contains("show"), "视图字段 show 应保留交视图绑定，实际: {e}");
            }
            other => panic!("混合作用域 hidden 应保留 Expression 形态，实际 {:?}", other),
        }
    }
}
