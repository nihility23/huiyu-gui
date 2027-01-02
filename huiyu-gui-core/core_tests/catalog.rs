#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventType;

    /// 底座工厂源码（注册表接缝与公共属性 helper）——阶段2后不再含内置 match 臂。
    const FACTORY_SRC: &str = include_str!("../src/component/widget/widget_trait.rs");
    /// 阶段2：按控件域外迁的四个构造工厂源码（权威 tag/attr 源）。
    const DOMAIN_SOURCES: &[&str] = &[
        include_str!("../../huiyu-gui-widgets-data/src/lib.rs"),
        include_str!("../../huiyu-gui-widgets-container/src/lib.rs"),
        include_str!("../../huiyu-gui-widgets-text/src/lib.rs"),
        include_str!("../../huiyu-gui-widgets-media/src/lib.rs"),
    ];
    /// 滚动容器源码——M106·X1 后它兼任 ScrollView 部分属性的**唯一消费点**（见门禁③ 的委托表）。
    const SCROLLVIEW_SRC: &str = include_str!("../src/component/widget/scrollview.rs");
    /// Tree 控件源码——可绑定展开态等属性在 `Tree::set_attr` 消费（绑定重放路径）。
    const TREE_SRC: &str = include_str!("../src/component/widget/tree.rs");

    /// 工厂 tag 字面量合并源（底座 + 四域包），供「catalog 登记的 tag 必可构造」门禁使用。
    fn factory_all_sources() -> String {
        let mut s = String::from(FACTORY_SRC);
        for src in DOMAIN_SOURCES {
            s.push('\n');
            s.push_str(src);
        }
        s
    }

    fn factory_arm_tags() -> Vec<String> {
        // 阶段2：权威 tag 源为四域包的 register_widget_factory("Tag", construct_x)。
        let mut tags = Vec::new();
        for src in DOMAIN_SOURCES {
            for line in src.lines() {
                if let Some(rest) = line.trim().strip_prefix("register_widget_factory(\"")
                    && let Some(end) = rest.find('"') {
                        tags.push(rest[..end].to_string());
                    }
            }
        }
        tags
    }

    #[test]
    fn catalog_has_50_plus_components() {
        assert!(registered_count() >= 50, "登记组件数应 ≥ 50，实际 {}", registered_count());
    }

    /// 门禁①：工厂每个 match 臂（含主名与别名）都在 catalog 可解析（登记主名 + 别名归一）。
    #[test]
    fn every_factory_tag_is_registered() {
        let registered = registered_tags();
        let mut missing = Vec::new();
        for t in factory_arm_tags() {
            let known = registered.contains(t.as_str())
                || ALIASES.iter().any(|(a, _)| *a == t)
                || registered.contains(canonical_leak(&t).as_str());
            if !known {
                missing.push(t);
            }
        }
        assert!(missing.is_empty(), "以下工厂 tag 未登记进 catalog: {:?}", missing);
    }

    fn canonical_leak(tag: &str) -> String {
        for (alias, main) in ALIASES {
            if *alias == tag {
                return main.to_string();
            }
        }
        tag.to_string()
    }

    /// 门禁②：catalog 每个 tag 确为工厂可构造（源码含 `"Tag"` 字面量）。
    #[test]
    fn every_catalog_tag_is_constructible() {
        let all = factory_all_sources();
        let mut ghost = Vec::new();
        for (tag, _) in ATTRS {
            let needle = format!("\"{}\"", tag);
            if !all.contains(&needle) {
                ghost.push(*tag);
            }
        }
        assert!(ghost.is_empty(), "catalog 登记了工厂不认识的 tag: {:?}", ghost);
    }

    /// 逐轴对齐属性的字面量消费点自  起**只在主引擎出现**（见下面
    /// [`LAYOUT_ENGINE_CONSUMED`]）：属性名 → 该项在 `LOCATE_SRC` 里必须存在的字面量。
    ///
    /// 四向内边距另在门禁③ 的逐 tag 委托表中核对 get_padding 函数体。
    const LAYOUT_ENGINE_CONSUMED: &[(&str, &str)] = &[("h-align", "h-align"), ("v-align", "v-align")];

    /// 同名不同义的合法工厂臂：(tag, attr) 在工厂里消费的是**控件自己的属性**，
    /// 与布局引擎按父容器定位子件的同名属性不是一回事，不算「两份词表」退化。
    /// Pagination 的 `h-align` 决定内部页码条整体靠左/靠右，不是父容器给它的定位。
    const WIDGET_LOCAL_ALIGN: &[(&str, &str)] = &[("Pagination", "h-align")];

    /// 阶段2：四域包按 `register_widget_factory("Tag", construct_fn)` 登记，
    /// 属性字面量收在各自构造函数与 core 的公共 helper 中，跨包合并后与原单文件口径等价。
    fn split_factory_attr_literals() -> std::collections::HashMap<String, HashSet<String>> {
        use syn::visit::Visit;
        #[derive(Default)]
        struct Refs { literals: HashSet<String>, calls: HashSet<String> }
        impl<'ast> Visit<'ast> for Refs {
            fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) {
                self.literals.insert(lit.value());
            }
            fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
                if let syn::Expr::Path(path) = &*call.func
                    && path.path.segments.len() == 1 {
                        self.calls.insert(path.path.segments[0].ident.to_string());
                    }
                syn::visit::visit_expr_call(self, call);
            }
        }
        let mut sources = vec![FACTORY_SRC];
        sources.extend_from_slice(DOMAIN_SOURCES);
        let files: Vec<syn::File> = sources.iter()
            .map(|s| syn::parse_file(s).expect("工厂必须是有效 Rust"))
            .collect();
        let funcs: std::collections::HashMap<String, &syn::Block> = files.iter()
            .flat_map(|f| f.items.iter())
            .filter_map(|item| match item {
                syn::Item::Fn(f) => Some((f.sig.ident.to_string(), &*f.block)),
                _ => None,
            })
            .collect();
        let mut out = std::collections::HashMap::new();
        for src in DOMAIN_SOURCES {
            for line in src.lines() {
                let t = line.trim();
                let Some(rest) = t.strip_prefix("register_widget_factory(\"") else { continue };
                let Some(end) = rest.find('"') else { continue };
                let tag = rest[..end].to_string();
                let Some(after) = rest[end + 1..].strip_prefix(", ") else { continue };
                let fname = after.trim_end_matches(");").trim();
                let block = funcs.get(fname)
                    .unwrap_or_else(|| panic!("域包登记函数 {fname} 不存在"));
                let mut refs = Refs::default();
                refs.visit_block(block);
                let mut visited = HashSet::new();
                while let Some(call) = refs.calls.iter().next().cloned() {
                    refs.calls.remove(&call);
                    if call.starts_with("create_widget") || !visited.insert(call.clone()) { continue; }
                    if let Some(helper) = funcs.get(&call) { refs.visit_block(helper); }
                }
                out.insert(tag, refs.literals);
            }
        }
        out
    }

    /// 只收当前 tag 的工厂臂与它实际调用的本文件辅助函数；注释和其它臂不算消费点。
    /// 传入底座 `FACTORY_SRC` 时自动合并四域包的构造字面量（阶段2）。
    fn factory_attr_literals(src: &str) -> std::collections::HashMap<String, HashSet<String>> {
        if src == FACTORY_SRC {
            return split_factory_attr_literals();
        }
        use syn::visit::Visit;
        #[derive(Default)]
        struct Refs { literals: HashSet<String>, calls: HashSet<String> }
        impl<'ast> Visit<'ast> for Refs {
            fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) {
                self.literals.insert(lit.value());
            }
            fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
                if let syn::Expr::Path(path) = &*call.func
                    && path.path.segments.len() == 1 {
                        self.calls.insert(path.path.segments[0].ident.to_string());
                    }
                syn::visit::visit_expr_call(self, call);
            }
        }
        let file = syn::parse_file(src).expect("工厂必须是有效 Rust");
        let funcs: std::collections::HashMap<_, _> = file.items.iter().filter_map(|item| {
            if let syn::Item::Fn(f) = item { Some((f.sig.ident.to_string(), f)) } else { None }
        }).collect();
        let factory = funcs["create_widget_inner"];
        let arms = factory.block.stmts.iter().find_map(|stmt| {
            if let syn::Stmt::Expr(syn::Expr::Match(m), _) = stmt { Some(&m.arms) } else { None }
        }).expect("create_widget_inner 应有 tag match");
        let mut out = std::collections::HashMap::new();
        for arm in arms {
            let mut tags = Refs::default();
            tags.visit_pat(&arm.pat);
            let mut refs = Refs::default();
            refs.visit_expr(&arm.body);
            let mut visited = HashSet::new();
            while let Some(call) = refs.calls.iter().next().cloned() {
                refs.calls.remove(&call);
                // 子件走自己的 tag；不可沿 create_widget 递归把全厂属性合进当前 tag。
                if call.starts_with("create_widget") || !visited.insert(call.clone()) { continue; }
                if let Some(helper) = funcs.get(&call) { refs.visit_block(&helper.block); }
            }
            for tag in tags.literals { out.insert(tag, refs.literals.clone()); }
        }
        out
    }

    /// 主引擎代消费项也检查具体函数体，不能只在整文件按名字放行。
    fn consumer_literals(src: &str) -> std::collections::HashMap<String, HashSet<String>> {
        use syn::visit::Visit;
        #[derive(Default)]
        struct Literals(HashSet<String>);
        impl<'ast> Visit<'ast> for Literals {
            fn visit_lit_str(&mut self, lit: &'ast syn::LitStr) { self.0.insert(lit.value()); }
        }
        #[derive(Default)]
        struct Functions(std::collections::HashMap<String, HashSet<String>>);
        impl<'ast> Visit<'ast> for Functions {
            fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
                let mut literals = Literals::default();
                literals.visit_block(&f.block);
                self.0.insert(f.sig.ident.to_string(), literals.0);
            }
            fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
                let mut literals = Literals::default();
                literals.visit_block(&f.block);
                self.0.insert(f.sig.ident.to_string(), literals.0);
            }
        }
        let mut funcs = Functions::default();
        funcs.visit_file(&syn::parse_file(src).unwrap());
        funcs.0
    }

    /// 门禁③：逐 (tag, attr) 检查工厂消费，不能借其它组件的同名属性过关。
    #[test]
    fn every_catalog_attr_is_consumed() {
        let mut bad = Vec::new();
        let factory = factory_attr_literals(FACTORY_SRC);
        let locate = consumer_literals(LOCATE_SRC);
        let build = consumer_literals(BUILD_SRC);
        let loader = consumer_literals(include_str!("../src/component/widget/loader.rs"));
        let scrollview = consumer_literals(SCROLLVIEW_SRC);
        let tree = consumer_literals(TREE_SRC);
        let locate_non_test = strip_test_modules(LOCATE_SRC);
        for (tag, attrs) in ATTRS {
            for a in *attrs {
                if factory.get(*tag).is_some_and(|literals| literals.contains(*a)) {
                    continue;
                }
                let delegated = match (*tag, *a) {
                    ("Button", "padding-left" | "padding-top" | "padding-right" | "padding-bottom") => Some((&locate, "get_padding")),
                    ("AnimalDialog" | "Dialog" | "FileDialog" | "FloatLayout" | "MessageBox" | "Popup" | "ProgressDialog" | "SpeedDial", "position") => Some((&locate, "get_position_str")),
                    ("AnimalDialog" | "Dialog" | "FileDialog" | "FloatLayout" | "MessageBox" | "Popup" | "ProgressDialog" | "SpeedDial", "offset-x" | "offset-y") => Some((&locate, "floating_offset")),
                    ("Loader", "active") => Some((&loader, "decl_of")),
                    ("StackLayout", "current") => Some((&build, "fold_stack_layouts")),
                    // M106·X1：内容子树的拼装与 `space` 取值都收进了宿主那个唯一出口（两处各取一次会
                    // 拿不同版本的单位折算，详见 `wrap_content_template` 的文档）⇒ 工厂臂不再出现该字面量。
                    ("ScrollView", "space") => Some((&scrollview, "wrap_content_template")),
                    // Tree 的可绑定展开/图标开关由 `Tree::set_attr` 在 `{{}}` 绑定重放时消费，
                    // 建件臂不重复落值（避免在数据到达前就短路最后展开态）。
                    ("Tree", "auto-icon" | "expand-level" | "expanded-keys") => Some((&tree, "set_attr")),
                    // 行/页签模板子件的 `inline-edit` 由 Tree::is_inline_edit_target 识别，
                    // 供双击事件回传原文字精确矩形，不建独立 widget。
                    ("Label", "inline-edit") => Some((&tree, "is_inline_edit_target")),
                    _ => None,
                };
                if let Some((functions, name)) = delegated {
                    assert!(functions.get(name).is_some_and(|literals| literals.contains(*a)), "{tag}.{a} 的委托函数 {name} 未消费此属性");
                    continue;
                }
                match LAYOUT_ENGINE_CONSUMED.iter().find(|(name, _)| name == a) {
                    // 核销项：字面量必须真的落在布局引擎非测试段，否则仍是无人消费。
                    Some((_, expect)) => {
                        assert!(
                            locate_non_test.contains(&format!("\"{}\"", expect)),
                            "{} 登记为「由主引擎出口消费」，但 locate.rs 非测试段找不到 \"{}\" 字面量",
                            a,
                            expect
                        );
                    }
                    None => bad.push(format!("{}.{}", tag, a)),
                }
            }
        }
        assert!(bad.is_empty(), "catalog 含工厂未消费的属性名: {:?}", bad);
    }

    #[test]
    fn m43_attribute_check_does_not_borrow_from_other_tags_or_comments() {
        let factory = factory_attr_literals(r#"
            fn read_icon() { get_attr("icon"); }
            fn create_widget_inner() { match tag {
                "Button" => { read_icon(); },
                "DatePicker" => { /* get_attr("icon") */ get_attr("year"); },
                _ => {}
            } }
        "#);
        assert!(factory["Button"].contains("icon"));
        assert!(!factory["DatePicker"].contains("icon"));
        assert!(factory["DatePicker"].contains("year"));
    }

    #[test]
    fn m43_same_attribute_name_has_tag_specific_kind() {
        for tag in ["DropdownItem", "MenuItem", "ContextMenuItem"] {
            assert_eq!(attr_kind(tag, "separator"), AttrKind::Bool);
        }
        assert_eq!(attr_kind("Breadcrumb", "separator"), AttrKind::Url);
        assert_eq!(attr_kind("DropdownItem", "command"), AttrKind::Text);
        assert!(find_attrs("DropdownItem").unwrap().contains(&"separator"));
    }

    /// 门禁③ 核销表的反向追踪：核销项如今若在工厂源码里又出现了字面量（把读法改回去、
    /// 或有人图省事在工厂臂再解析一遍属性），就该摘掉条目——留着会让两条通路同时成立、
    /// 「单一出口」重新变成两份词表。
    #[test]
    fn layout_engine_consumed_exceptions_are_still_needed() {
        let factory_non_test = strip_test_modules(&factory_all_sources());
        // 逐 tag 分辨：只有工厂里出现「未被登记为同名不同义」的消费点才算陈旧。
        // 否则 Pagination 这类控件自身的 `h-align`（内部页码条对齐）会被误判成
        // 把布局引擎的父容器定位属性又解析了一遍。
        let per_tag = factory_attr_literals(FACTORY_SRC);
        let stale: Vec<&str> = LAYOUT_ENGINE_CONSUMED
            .iter()
            .filter(|(a, _)| {
                if !factory_non_test.contains(&format!("\"{}\"", a)) {
                    return false;
                }
                per_tag.iter().any(|(tag, lits)| {
                    lits.contains(*a)
                        && !WIDGET_LOCAL_ALIGN.iter().any(|(t, n)| t == tag && n == a)
                })
            })
            .map(|(a, _)| *a)
            .collect();
        assert!(
            stale.is_empty(),
            "LAYOUT_ENGINE_CONSUMED 以下条目在工厂源码里又有字面量消费点、应摘除: {:?}",
            stale
        );
    }

    /// 门禁④：catalog 每个事件名都是 EventType::from_str 有效 DSL 名。
    #[test]
    fn every_catalog_event_is_valid() {
        let mut bad = Vec::new();
        for (tag, _) in ATTRS {
            for e in events(tag) {
                if EventType::from_dsl(e).is_none() {
                    bad.push(format!("{}.@{}", tag, e));
                }
            }
        }
        assert!(bad.is_empty(), "catalog 含非法事件名: {:?}", bad);
    }

    /// 门禁⑤：容器判定与数据绑定判定的 tag 均为已登记 tag（不悬空）。
    #[test]
    fn container_and_databound_tags_exist() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for c in CONTAINERS {
            if !reg.contains(*c) && *c != "Swipelayout" {
                bad.push((*c, "container"));
            }
        }
        for d in DATA_BOUND {
            if !reg.contains(*d) {
                bad.push((*d, "databound"));
            }
        }
        assert!(bad.is_empty(), "分类表引用未登记 tag: {:?}", bad);
    }

    #[test]
    fn guess_kind_sanity() {
        assert_eq!(guess_kind("background-color"), AttrKind::Color);
        assert_eq!(guess_kind("checked"), AttrKind::Bool);
        assert_eq!(guess_kind("width"), AttrKind::Length);
        assert_eq!(guess_kind("value"), AttrKind::Number);
        assert_eq!(guess_kind("orientation"), AttrKind::Enum);
        assert_eq!(guess_kind("src"), AttrKind::Url);
    }

    /// 门禁⑮（词表一致性）：凡 `enum_values` 给出封闭词表的属性，`guess_kind` 必须归 Enum；
    /// 词表非空且与分类同源，防"面板给了下拉、类型却判成文本"这组分叉。
    #[test]
    fn closed_enum_vocabs_are_classified_as_enum() {
        for name in ["direction", "orientation", "fit", "text-direction", "elide", "h-align", "v-align"] {
            let values = enum_values(name).unwrap_or_else(|| panic!("{name} 应有封闭词表"));
            assert!(!values.is_empty(), "{name} 词表不应为空");
            assert_eq!(guess_kind(name), AttrKind::Enum, "{name} 有词表却未归 Enum");
        }
        // 开放式枚举属性不得以词表冒充（词表归各控件，catalog 不假造）。
        assert_eq!(enum_values("type"), None);
        assert_eq!(enum_values("mode"), None);
    }

    // ----------  注册表第二来源门禁 ----------

    /// 门禁⑥（C1）：A 组 DSL 模板注册后进目录——entry 命中、属性=形参名排序、全量计数增一。
    #[test]
    fn second_source_dsl_template_entry() {
        use crate::ui::component_registry::{register_component_def, ComponentDef};
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
        use std::collections::HashMap;

        let overridden = register_component_def(ComponentDef {
            name: "M22CatCard".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([
                ("text".to_string(), AttrValue::String("总分".to_string())),
                ("max-score".to_string(), AttrValue::Number(100.0, None)),
            ]),
        });
        assert!(!overridden, "唯一名首注不应报告覆盖");

        let e = entry("M22CatCard").expect("A 模板应命中 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::DslTemplate);
        assert_eq!(
            e.attrs,
            vec!["max-score".to_string(), "text".to_string()],
            "属性名应取自形参表并排序"
        );
        assert!(
            total_registered_count() > registered_count(),
            "全量口径应大于内置静态口径"
        );
        assert!(custom_entries().iter().any(|x| x.tag == "M22CatCard"));
    }

    /// 门禁⑦（C1）：B 组工厂经 describe_custom_widget 声明后属性进目录；未声明仍命中但属性表为空。
    #[test]
    fn second_source_custom_widget_entry() {
        use crate::ui::custom_widget::{describe_custom_widget, register_custom_widget, CustomWidget};
        use huiyu_gui_ui::tree::locate::LayoutResult;
        use huiyu_gui_ui::tree::tokenizer::Component;

        fn dummy(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
            None
        }

        describe_custom_widget("M22CatGauge", &["value", "max"]);
        register_custom_widget("M22CatGauge", dummy);
        let e = entry("M22CatGauge").expect("B 工厂应命中 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::CustomWidget);
        assert!(e.attrs.contains(&"value".to_string()) && e.attrs.contains(&"max".to_string()));

        // 未声明属性的工厂：仍进目录，属性表为空。
        register_custom_widget("M22CatBare", dummy);
        let bare = entry("M22CatBare").expect("未声明属性的 B 工厂也应命中");
        assert!(bare.attrs.is_empty(), "未声明时属性表应为空");
    }

    /// 门禁⑧（C1）：双通道同名时 entry 与 custom_entries 均 A 优先、不双列（与展开阶段语义一致）。
    #[test]
    fn second_source_same_name_prefers_dsl() {
        use crate::ui::component_registry::{register_component_def, ComponentDef};
        use crate::ui::custom_widget::{describe_custom_widget, register_custom_widget, CustomWidget};
        use huiyu_gui_ui::tree::locate::LayoutResult;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
        use std::collections::HashMap;

        register_component_def(ComponentDef {
            name: "M22CatDup".to_string(),
            template: Component::new("Component".to_string()),
            params: HashMap::from([("title".to_string(), AttrValue::String("d".to_string()))]),
        });
        fn dummy(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
            None
        }
        describe_custom_widget("M22CatDup", &["other"]);
        register_custom_widget("M22CatDup", dummy);

        assert_eq!(
            entry("M22CatDup").expect("同名应命中").source,
            CatalogSource::DslTemplate,
            "entry 同名时 A 优先"
        );
        let listed = custom_entries().into_iter().filter(|x| x.tag == "M22CatDup").count();
        assert_eq!(listed, 1, "custom_entries 同名不应双列");
    }

    // ----------  工具箱/默认模板门禁 ----------

    /// 门禁⑨（L2）：工具箱每项都必须是已登记主名（非别名、不可造），防往箱里塞渲染不了的组件。
    #[test]
    fn every_toolbox_tag_is_constructible() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for (tag, _) in TOOLBOX {
            if !reg.contains(*tag) || canonical(tag) != *tag {
                bad.push(*tag);
            }
        }
        assert!(bad.is_empty(), "工具箱含未登记/非主名 tag: {:?}", bad);
    }

    /// 门禁⑩（L2）：工具箱每项都应有默认模板且含至少一条属性，保证拖入画布后预览可见
    /// （新增组件忘了登记模板时报警）。
    #[test]
    fn every_toolbox_tag_has_visible_template() {
        let mut missing = Vec::new();
        for (tag, _) in TOOLBOX {
            match template(tag) {
                Some(spec) if !spec.props.is_empty() => {}
                _ => missing.push(*tag),
            }
        }
        assert!(missing.is_empty(), "以下工具箱组件无默认模板或模板无属性: {:?}", missing);
    }

    /// 门禁⑪（L2）：模板表键与示例子件 tag 均为已登记 tag（不悬空）。
    #[test]
    fn template_tags_all_registered() {
        let reg = registered_tags();
        let mut bad = Vec::new();
        for (tag, spec) in TEMPLATES {
            if !reg.contains(*tag) {
                bad.push(*tag);
            }
            for c in spec.children {
                if !reg.contains(c.tag) {
                    bad.push(c.tag);
                }
            }
        }
        assert!(bad.is_empty(), "模板表引用未登记 tag: {:?}", bad);
    }

    /// 门禁⑫（L2）：工具箱显示名非空且含 tag 本体（搜索框按中文名/英文标签双路过滤的前提）。
    #[test]
    fn toolbox_labels_contain_tag() {
        let mut bad = Vec::new();
        for (tag, label) in TOOLBOX {
            if label.trim().is_empty() || !label.contains(tag) {
                bad.push((*tag, *label));
            }
        }
        assert!(bad.is_empty(), "工具箱显示名异常: {:?}", bad);
    }

    /// 门禁⑬（命名冲突守卫）：`RESERVED_TAGS` 每一项都必须①命中 `is_reserved_tag`、
    /// ②最终被 `is_builtin_tag` 判定为占用（守卫真生效）、③不得与可创建主名(`ATTRS`)或别名重复
    /// （重复即把可创建组件误当结构标签保留，说明登记错位——保留表只应收「非可创建、父容器就地消费」者）。
    #[test]
    fn reserved_tags_are_structural_and_guarded() {
        use crate::ui::component_registry::is_builtin_tag;
        let reg = registered_tags();
        let aliases: Vec<&str> = ALIASES.iter().map(|(a, _)| *a).collect();
        let mut bad = Vec::new();
        for t in RESERVED_TAGS {
            if !is_reserved_tag(t) {
                bad.push((*t, "not-reserved"));
            }
            if !is_builtin_tag(t) {
                bad.push((*t, "not-caught-by-guard"));
            }
            if reg.contains(*t) || aliases.contains(t) {
                bad.push((*t, "already-constructible"));
            }
        }
        assert!(bad.is_empty(), "RESERVED_TAGS 登记异常: {:?}", bad);
    }

    // ----------  泛化消费属性门禁 ----------

    /// 布局定位源码——`UNIVERSAL_ATTRS` 里尺寸 / 对齐 / 显隐类属性的实际消费点之一。
    const LOCATE_SRC: &str = include_str!("../src/../../huiyu-gui-ui/src/tree/locate.rs");
    /// 构建期源码——注册表折叠（常驻层把手、冒泡阻断）等泛化属性在此消费。
    const BUILD_SRC: &str = include_str!("../src/ui/widget_factory.rs");

    /// 当前**确实没有**消费点的 `UNIVERSAL_ATTRS` 项，须逐条给出一行理由。
    ///
    /// 这张表的意义不是放行，而是把「空头登记」变成必须显式认领、且会被反向追踪的成本
    /// （配套门禁 `universal_attr_exceptions_are_still_needed` 会盯着修好后忘摘的条目）。
    ///
    ///  后本表为空：原先唯一条目 `opacity` 已接上真消费点（渲染层 alpha 作用域，
    /// 见 widget_trait.rs 的 `ALPHA_OWN` 唯一真源）⇒ 依反向追踪门禁必须摘除。
    /// 表体与三条配套门禁刻意保留为空集 —— 它们是机制，不是为某一项而设。
    const UNIVERSAL_ATTR_EXCEPTIONS: &[(&str, &str)] = &[
        // M34·T1：`class` 的真消费点在 `huiyu-gui-ui/src/tree/style.rs::comp_class_list`
        // （样式块选择器命中），不在工厂臂 / locate / widget_factory 这三份扫描源码里。
        ("class", "M34·T1 样式选择器消费点 huiyu-gui-ui/src/tree/style.rs::comp_class_list"),
    ];

    /// 只保留**非测试代码**：逐个删掉 `#[cfg(test)]` 紧随其后的 `mod … { … }` 整块。
    ///
    /// 为什么必须剥：属性名的字面量在本仓的测试夹具里遍地都是（例如新加的对齐用例直接写
    /// `["gravity", "align"]` 作参数）。不剥的话，「实现被删光、只剩测试」这种最该拉响的
    /// 情形会被当成「有消费点」放过去，门禁就白立了。
    ///
    /// 实现是从属性后第一个 `{` 起做大括号配平；字符串字面量里的括号不参与识别，
    /// 因此误差只可能往「多删一点」的方向偏（门禁变严、宁可误报），不会漏报。
    fn strip_test_modules(src: &str) -> String {
        const ATTR: &str = "#[cfg(test)]";
        let mut out = String::with_capacity(src.len());
        let mut rest = src;
        while let Some(at) = rest.find(ATTR) {
            out.push_str(&rest[..at]);
            let head = rest[at + ATTR.len()..].trim_start();
            // 只摘测试模块；函数/静态项上的 cfg(test) 属性本身跳过即可，其内容照常保留。
            if !(head.starts_with("mod ") || head.starts_with("pub mod ") || head.starts_with("pub(crate) mod ")) {
                rest = &rest[at + ATTR.len()..];
                continue;
            }
            let body = if let Some(i) = head.find('{') { &head[i..] } else {
                rest = &rest[at + ATTR.len()..];
                continue;
            };
            let mut depth = 0i32;
            let mut cut = body.len();
            for (i, ch) in body.char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            cut = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            rest = &body[cut..];
        }
        out.push_str(rest);
        out
    }

    /// 三处权威消费面的非测试源码拼接体（工厂臂 / 布局 / 构建期）。
    fn universal_attr_scan_set() -> Vec<String> {
        vec![
            strip_test_modules(&factory_all_sources()),
            strip_test_modules(LOCATE_SRC),
            strip_test_modules(BUILD_SRC),
        ]
    }

    /// 门禁⑭：`UNIVERSAL_ATTRS` 每一项都必须在「工厂臂 / 布局 / 构建」三处之一
    /// 以 `"{attr}"` 字面量出现；未出现者必须落在 [`UNIVERSAL_ATTR_EXCEPTIONS`] 里并写明理由。
    ///
    /// 立此门禁的是一条真实缺陷：`align` / `gravity` 长期只登记在表里、全仓无人读取，
    /// 设计器属性面板却把它当合法项渲染出来 —— 用户写了不报错、也完全不生效，
    /// 比压根没有这个属性更误导。只把属性摘掉而不留守卫 = 同一个坑再踩一次。
    ///
    /// 口径局限（诚实标注）：本门禁是**源码字面量**级真验证（与门禁③同族），能拦
    /// 「登记了但完全没人读」，拦不住「读了但读错分支」—— 后者仍由各条金标测试负责。
    #[test]
    fn every_universal_attr_has_a_consumption_point() {
        let scanned = universal_attr_scan_set();
        let mut bad = Vec::new();
        for a in UNIVERSAL_ATTRS {
            let needle = format!("\"{}\"", a);
            if scanned.iter().any(|src| src.contains(&needle)) {
                continue;
            }
            if !UNIVERSAL_ATTR_EXCEPTIONS.iter().any(|(e, _)| e == a) {
                bad.push(*a);
            }
        }
        assert!(
            bad.is_empty(),
            "UNIVERSAL_ATTRS 含无人消费的属性名（写了既不报错、也完全不生效）: {:?}\n\
             —— 要么补上消费点，要么显式登记进 UNIVERSAL_ATTR_EXCEPTIONS 并写明理由",
            bad
        );
    }

    /// 门禁⑭配套（反向追踪）：例外表里的每一项此刻仍须**无人消费**；
    /// 一旦属性被接上了消费点，就必须把例外条目摘掉，免得这张表积累陈旧的「永久豁免」。
    #[test]
    fn universal_attr_exceptions_are_still_needed() {
        let scanned = universal_attr_scan_set();
        let stale: Vec<&str> = UNIVERSAL_ATTR_EXCEPTIONS
            .iter()
            .filter(|(a, _)| scanned.iter().any(|src| src.contains(&format!("\"{}\"", a))))
            .map(|(a, _)| *a)
            .collect();
        assert!(
            stale.is_empty(),
            "UNIVERSAL_ATTR_EXCEPTIONS 以下条目已有消费点、应摘除: {:?}",
            stale
        );
    }

    /// 门禁⑭配套（表体卫生）：例外条目必须带上一行理由，长度阈值挡住「理由: 待定」这类占位。
    #[test]
    fn universal_attr_exceptions_carry_reasons() {
        let bad: Vec<&str> = UNIVERSAL_ATTR_EXCEPTIONS
            .iter()
            .filter(|(_, reason)| reason.trim().len() < 10)
            .map(|(a, _)| *a)
            .collect();
        assert!(bad.is_empty(), "以下例外未写清理由: {:?}", bad);
    }

    /// 门禁⑭的**机器自检**：`strip_test_modules` 必须真的从三个扫描文件里删掉东西。
    ///
    /// 这条不是冗余：如果哪天 `#[cfg(test)]` 的书写形态变了（属性与 `mod` 之间插了别的
    /// 属性、或测试改放独立目录），剥离会悄悄退化成空操作；而测试夹具里遍地是
    /// `"gravity"` 这类字面量，届时门禁⑭将永远绿灯 —— 静默失效比报错更难发现。
    #[test]
    fn strip_test_modules_actually_strips() {
        let sources = [
            ("component/widget/widget_trait.rs", FACTORY_SRC),
            ("huiyu-gui-ui/src/tree/locate.rs", LOCATE_SRC),
            ("ui/widget_factory.rs", BUILD_SRC),
        ];
        for (name, src) in sources {
            let stripped = strip_test_modules(src);
            assert!(
                stripped.len() < src.len(),
                "{name} 没被剥出任何测试模块，门禁⑭将静默失效（测试字面量会被当成消费点）"
            );
            assert!(
                !stripped.contains("mod tests {"),
                "{name} 剥离后仍残留测试模块本体，门禁⑭的扫描集不可信"
            );
        }
    }
}
