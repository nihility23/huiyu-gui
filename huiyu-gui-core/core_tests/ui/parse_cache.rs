#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cache_hit() {
        let content = r#"Window { title: "Test" width: 800px height: 600px }"#;
        let (c1, was_cached1) = parse_layout_cached("test", content);
        assert!(!was_cached1);

        let (c2, was_cached2) = parse_layout_cached("test", content);
        assert!(was_cached2);
        assert_eq!(c1.len(), c2.len());
    }

    #[test]
    fn test_parse_cache_invalidation() {
        let content = r#"Window { title: "Test" }"#;
        parse_layout_cached("test_inv", content);

        invalidate_cache("test_inv");

        let (_, was_cached) = parse_layout_cached("test_inv", content);
        assert!(!was_cached);
    }

    #[test]
    fn test_diff_unchanged() {
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Test" }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Test" }"#
        );
        let diff = diff_components(&old, &new);
        assert!(!diff.iter().any(|d| d.has_changes()));
    }

    #[test]
    fn test_diff_attribute_changed() {
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "Old" }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { title: "New" }"#
        );
        let diff = diff_components(&old, &new);
        assert!(diff.iter().any(|d| d.has_changes()));
    }

    #[test]
    fn test_incremental_update_threshold() {
        // 构造一个大部分未变化的场景
        let old = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { VLayout { Button { text: "A" } Button { text: "B" } Button { text: "C" } } }"#
        );
        let new = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"Window { VLayout { Button { text: "A" } Button { text: "B Changed" } Button { text: "C" } } }"#
        );
        let diff = diff_components(&old, &new);
        let update = compute_incremental_update(&old, &new, &diff);
        assert!(!update.full_rebuild);
        assert!(!update.rebuild_ids.is_empty());
    }

    /// 深度优先找第一个指定 tag 的节点（`Window` 根会把业务容器压在下层）。
    fn find_tag<'a>(nodes: &'a [Component], tag: &str) -> Option<&'a Component> {
        nodes.iter().find(|n| n.tag == tag).or_else(|| {
            nodes.iter().find_map(|n| find_tag(&n.children, tag))
        })
    }

    /// 深度优先收集所有指定 tag 的节点。
    fn collect_tag<'a>(nodes: &'a [Component], tag: &str, out: &mut Vec<&'a Component>) {
        for n in nodes {
            if n.tag == tag {
                out.push(n);
            }
            collect_tag(&n.children, tag, out);
        }
    }

    /// 回归护栏：Form 级 `label-width` 必须在**解析缓存这一层**就下沉到 `FormItem`，
    /// 因为平台建窗 / 原地导航 / 热重载 / 常驻层都是「从这里拿树、各自 locate」——
    /// 只在 `register_view` 两个入口补 pass 会让真正存活的那份视图拿到未下沉的树，
    /// 表现为 Form 子项标签宽度悄悄回落 locate 的默认 80（现场：桌面腿  第三轮）。
    #[test]
    fn form_label_width_propagates_before_any_locate() {
        let content = r#"Window { width: 800px; height: 600px;
            Form { label-width: 160px; label-position: right;
                FormItem { label: "名称" Input { name: "a" } }
                FormItem { label: "备注" label-width: 40px Input { name: "b" } }
            }
        }"#;
        let (components, _) = parse_layout_cached("ui/__test_form_propagate", content);

        // ① 树上的下沉：无显式声明的子项继承 Form 值；已显式声明的不得被覆盖
        let form = find_tag(&components, "Form").expect("Window 内的 Form 应存在");
        let mut items: Vec<&Component> = Vec::new();
        collect_tag(&form.children, "FormItem", &mut items);
        assert_eq!(items.len(), 2, "两个 FormItem 都应保留");
        let lw = |c: &Component| c.attributes.get("label-width").cloned();
        assert!(lw(items[0]).is_some(), "Form 级 label-width 应下沉到未声明的子项");
        assert!(matches!(lw(items[1]), Some(AttrValue::Number(v, _)) if (v - 40.0).abs() < 1e-6),
            "子项显式声明的 label-width 必须优先（or_insert 不得改写既有值）");
        // `label-position` 同样下沉
        assert!(items[0].attributes.contains_key("label-position"));

        // ② locate 的几何真的读到下沉值（这一步证明 pass 早于 locate 才有意义）
        let results = huiyu_gui_ui::tree::locate::locate(&components);
        let mut flat: Vec<&huiyu_gui_ui::tree::locate::LayoutResult> = Vec::new();
        fn flatten<'a>(
            rs: &'a [huiyu_gui_ui::tree::locate::LayoutResult],
            out: &mut Vec<&'a huiyu_gui_ui::tree::locate::LayoutResult>,
        ) {
            for r in rs {
                out.push(r);
                flatten(&r.children, out);
            }
        }
        flatten(&results, &mut flat);
        let items: Vec<&huiyu_gui_ui::tree::locate::LayoutResult> =
            flat.iter().copied().filter(|r| r.name == "FormItem").collect();
        assert_eq!(items.len(), 2, "两个 FormItem 都应被定位");
        let offset = |it: &huiyu_gui_ui::tree::locate::LayoutResult| {
            it.children.first().expect("FormItem 内应定位出字段组件").x - it.x
        };
        assert_eq!(offset(items[0]), 160.0,
            "继承 Form 的字段应右移下沉的 160px（改造前此处读到默认 80）");
        assert_eq!(offset(items[1]), 40.0,
            "子项显式 label-width 应优先于 Form 下沉值");
    }

    /// 同一 `.ui` 第二次装载（缓存命中分支）也必须带着下沉结果——原地导航/热重载走的正是命中路径。
    #[test]
    fn form_label_width_propagation_survives_cache_hit() {
        let content = r#"Window { Form { label-width: 120px; FormItem { label: "A" Input {} } } }"#;
        let (_, miss) = parse_layout_cached("ui/__test_form_propagate_hit", content);
        assert!(!miss, "首次装载应为未命中");
        let (components, hit) = parse_layout_cached("ui/__test_form_propagate_hit", content);
        assert!(hit, "第二次装载应命中缓存");
        let form = find_tag(&components, "Form").expect("Form 应存在");
        assert!(form.children.iter().any(|i| i.tag == "FormItem" && i.attributes.contains_key("label-width")),
            "缓存命中的树同样应已下沉（命中分支拿到的是已下沉的缓存树）");
    }

    /// 容器私有 `Style` 在缓存命中分支同样生效，且不泄漏到其他视图。
    #[test]
    fn private_style_survives_parse_cache_hit_without_leaking() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        crate::ui::style_sheet::clear_all();
        clear_cache();
        let content = r##"VLayout { Style { selector: "Button" background-color: "#777777" } Button {} }"##;
        let (first, miss) = parse_layout_cached("ui/__test_private_style_hit", content);
        assert!(!miss);
        let bg = |nodes: &[Component]| {
            find_tag(nodes, "Button")
                .and_then(|b| b.attributes.get("background-color"))
                .map(huiyu_gui_ui::tree::style::attr_value_repr)
        };
        assert_eq!(bg(&first).as_deref(), Some("#777777"));

        let (cached, hit) = parse_layout_cached("ui/__test_private_style_hit", content);
        assert!(hit);
        assert_eq!(bg(&cached).as_deref(), Some("#777777"), "缓存命中应重放私有规则");

        let (other, _) = parse_layout_cached("ui/__test_private_style_other", r#"VLayout { Button {} }"#);
        assert_eq!(bg(&other), None, "私有规则不得泄漏到其他视图");
        crate::ui::style_sheet::clear_all();
        clear_cache();
    }
}
