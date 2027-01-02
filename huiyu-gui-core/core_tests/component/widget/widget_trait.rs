/// 钉住上面两条 survivor 原语的等价性。三件事分开钉：
///
/// 1. **指纹口径**（过滤规则、单位折算、排序稳定性）—— 它是增量路径「值没变就跳过」的判据本身；
/// 2. **几何等价**（`apply_widget_rect` 与建件臂直传 `layout.*` 同值）—— 直接对照工厂产物；
/// 3. **属性等价**（同份 DSL 重推不改字段 / 改了值能真的落件）—— 对五种常用 tag 跑字段探针。
///
/// 用例集刻意取应用侧 Repeater 模板实际用到的那组 tag（HLayout/VLayout/Label/Button/Image/MouseArea），
/// 而不是随手抽几个冷门控件——本批次的目标就是让那条链路能走增量。
#[cfg(test)]
mod baked_survivor_update_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::image::Image;
    use crate::component::widget::label::Label;
    use crate::component::widget::layout::Layout;
    use crate::component::widget::mouse_area::MouseArea;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 手工拼一个只操 `attributes` 表的节点：要精确造出 `Values` / `Border` / 各单位形态，
    /// 光靠 DSL 文本造不齐全（`border` 会被解析成三元组、`grid-cell` 需要 GridView 注入流程）。
    fn node(tag: &str, pairs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new(tag.to_string());
        for (k, v) in pairs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    /// DSL 文本 → （首件、其解算矩形、建好的控件），三个返回值同属一次建件，供下面各用例复用。
    fn build(dsl: &str) -> (Component, LayoutResult, WidgetPtr) {
        let mut comps = parse_layout(dsl);
        let mut layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出控件");
        (comps.remove(0), layouts.remove(0), ptr)
    }

    /// 跳 tag 字段探针：能 downcast 成哪个就取哪组字段。字段均为 `pub`，无需额外测试钩子。
    /// 探不到任何已知类型即响——那说明工厂把 tag 建成了预期外的件，用例本身就得红。
    fn probe(widget: &dyn Widget) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(l) = widget.as_any().downcast_ref::<Label>() {
            out.extend([
                format!("label.text={}", l.text),
                format!("label.font_size={}", l.font_size),
                format!("label.color={:?}", l.color),
                format!("label.background={:?}", l.background_color),
                format!("label.multiline={}", l.multiline),
                format!("label.line_height={}", l.line_height),
                format!("label.letter_spacing={}", l.letter_spacing),
                format!("label.elide={}", l.elide),
                format!("label.max_lines={}", l.max_lines),
                format!("label.h_align={:?}", l.h_align),
                format!("label.v_align={:?}", l.v_align),
                format!("label.border_width={:?}", l.border_width),
                format!("label.border_color={:?}", l.border_color),
                format!("label.border_radius={}", l.border_radius),
                // wrap_content 派生位：属布局族，不经属性通道 ⇒ 在此记下以便观察它不被抹掉。
                format!("label.auto_width={}", l.auto_width),
                format!("label.auto_height={}", l.auto_height),
            ]);
        }
        if let Some(b) = widget.as_any().downcast_ref::<Button>() {
            out.extend([
                format!("button.label={}", b.label),
                format!("button.font_size={}", b.font_size),
                format!("button.text_color={:?}", b.text_color),
                format!("button.bg_color={:?}", b.bg_color),
                format!("button.btn_type={}", b.btn_type),
                format!("button.is_disabled={}", b.is_disabled),
                format!("button.is_active={}", b.is_active),
                format!("button.border_radius={}", b.border_radius),
                format!("button.h_align={}", b.h_align),
                format!("button.v_align={}", b.v_align),
            ]);
        }
        // Image 的 `src` 不进探针也不进用例 DSL：`set_src` 同值重推会清解码缓存（非幂等），
        // 那正是本批次要防的事，靠指纹闸门拦（见 [`apply_baked_attrs_if_changed`] 注释）。
        if let Some(i) = widget.as_any().downcast_ref::<Image>() {
            out.extend([
                format!("image.fit={:?}", i.fit),
                format!("image.tint={:?}", i.tint),
                format!("image.rotate={}", i.rotate),
                format!("image.border_radius={}", i.border_radius),
                format!("image.border_color={:?}", i.border_color),
            ]);
        }
        if let Some(m) = widget.as_any().downcast_ref::<MouseArea>() {
            out.extend([
                format!("mouse.enabled={}", m.enabled),
                format!("mouse.hover_enabled={}", m.hover_enabled),
                format!("mouse.accepted_buttons={}", m.accepted_buttons),
                format!("mouse.throttle={}", m.event_throttle_ms),
            ]);
        }
        if let Some(l) = widget.as_any().downcast_ref::<Layout>() {
            out.extend([
                format!("layout.background={:?}", l.background),
                format!("layout.border_width={:?}", l.border_width),
                format!("layout.border_color={:?}", l.border_color),
                format!("layout.border_radius={:?}", l.border_radius),
                format!("layout.box_shadow={:?}", l.box_shadow),
            ]);
        }
        assert!(!out.is_empty(), "探针未覆盖该控件类型，用例的 tag 预期与实际不符");
        out
    }

    /// 指纹只收录「能经 `set_attr` 重推」的字面值：布局族、`@事件`、`id`、GridView 旁路标记、
    /// 以及绑定/复合形态一律不得出现。漏一条就是「把字段名当值写进控件」或「同一属性写两次」。
    #[test]
    fn fingerprint_keeps_only_replayable_literals() {
        let c = node(
            "Label",
            &[
                ("id", AttrValue::String("lbl".into())),
                ("width", AttrValue::WrapContent),
                ("height", AttrValue::Number(30.0, Some("px".into()))),
                ("x", AttrValue::Number(10.0, Some("px".into()))),
                ("weight", AttrValue::Weight(1)),
                (
                    "padding",
                    AttrValue::Values(vec![AttrValue::Number(4.0, None), AttrValue::Number(8.0, None)]),
                ),
                ("opacity", AttrValue::Number(0.5, None)),
                ("hidden", AttrValue::Bool(true)),
                ("@click", AttrValue::String("open".into())),
                ("grid-cell", AttrValue::String("1,2,3,4".into())),
                ("grid-item", AttrValue::Number(7.0, None)),
                (
                    "border",
                    AttrValue::Border(
                        Box::new(AttrValue::Number(1.0, None)),
                        Box::new(AttrValue::String("solid".into())),
                        Box::new(AttrValue::Color("#00ff00".into())),
                    ),
                ),
                // 未烘净值的绑定形态：必须保留给绑定重放，不得被烘成文本。
                ("text", AttrValue::Interpolation("name".into())),
                ("background-color", AttrValue::Expression("a > b".into())),
                ("font-size", AttrValue::Template("{{fs}}".into())),
                // 以下四条才是应入选的。
                ("multiline", AttrValue::Bool(true)),
                ("elide", AttrValue::String("end".into())),
                ("line-height", AttrValue::Number(20.0, Some("px".into()))),
                ("color", AttrValue::Color("#ff0000".into())),
            ],
        );
        assert_eq!(
            baked_attrs_of(&c),
            vec![
                ("color".to_string(), "#ff0000".to_string()),
                ("elide".to_string(), "end".to_string()),
                ("line-height".to_string(), "20".to_string()),
                ("multiline".to_string(), "true".to_string()),
            ],
            "指纹必须只含可重推的字面属性，且按名升序"
        );
    }

    /// 单位口径：序列化后的文本经运行期 `parse_f32` 解回来，必须与建件侧 `get_attr_float` 逐位相等。
    /// 这条不变式是「重推不改变量值」的数值腿：少折算一个 `dp`，重推就把未折算的大值写进控件。
    #[test]
    fn baked_number_text_matches_buildtime_reader() {
        let cases = [
            (16.0, None),
            (20.0, Some("px")),
            (8.0, Some("hx")),
            (160.0, Some("dp")),
            (72.0, Some("pt")),
            (70.0, Some("%")),
            (-5.5, None),
        ];
        for (v, unit) in cases {
            let key = "font-size";
            let c = node("Label", &[(key, AttrValue::Number(v, unit.map(str::to_string)))]);
            let text = baked_attr_text(&c.attributes[key]).unwrap_or_else(|| panic!("{v:?} {unit:?} 应能折成文本"));
            let runtime = crate::ui::attr_parse::parse_f32(&text);
            let build = get_attr_float(&c, key);
            assert_eq!(runtime, build, "数值 {v:?}{unit:?} 两条口读回来的值必须一致（文本={text:?}）");
        }
        // `dp`/`pt` 确实被折成了裸像素（而不仅仅是能解）：160dp ≡ 96px、96pt ≡ 128px。
        let dp = node("Label", &[("font-size", AttrValue::Number(160.0, Some("dp".into())))]);
        assert_eq!(get_attr_float(&dp, "font-size"), Some(96.0));
        assert_eq!(baked_attr_text(&dp.attributes["font-size"]).as_deref(), Some("96"));
        let pt = node("Label", &[("font-size", AttrValue::Number(96.0, Some("pt".into())))]);
        assert_eq!(baked_attr_text(&pt.attributes["font-size"]).as_deref(), Some("128"));
    }

    /// 来源是 `HashMap`，指纹必须与插入序无关且自身升序——否则「值未变」会被误判成「变了」。
    #[test]
    fn fingerprint_is_sorted_and_order_independent() {
        let pairs: &[(&str, AttrValue)] = &[
            ("text", AttrValue::String("甲".into())),
            ("font-size", AttrValue::Number(14.0, None)),
            ("multiline", AttrValue::Bool(true)),
            ("elide", AttrValue::String("end".into())),
            ("color", AttrValue::Color("#112233".into())),
            ("letter-spacing", AttrValue::Number(1.5, None)),
            ("max-lines", AttrValue::Number(2.0, None)),
        ];
        let forward = node("Label", pairs);
        let reversed: Vec<(&str, AttrValue)> = pairs.iter().rev().cloned().collect();
        let backward = node("Label", &reversed);

        let fp = baked_attrs_of(&forward);
        assert!(fp.windows(2).all(|w| w[0].0 <= w[1].0), "指纹必须按属性名升序：{fp:?}");
        assert_eq!(fp, baked_attrs_of(&backward), "插入序不得影响指纹内容");
        assert_eq!(fp.len(), pairs.len(), "七条字面属性应全部入选");
    }

    /// 几何轴：工厂产出的控件矩形已等于解算值（证实各 tag 臂都是直传 `layout.*`），
    /// `apply_widget_rect` 刷同一矩形是空操作，刷另一个矩形则真的能动件。
    #[test]
    fn apply_widget_rect_tracks_layout_and_moves_the_widget() {
        for dsl in [
            r#"Label { text: "甲" width: 120px height: 30px }"#,
            r#"Button { text: "提" width: 100px height: 34px }"#,
            r#"Image { fit: "cover" width: 64px height: 64px }"#,
            r#"MouseArea { width: 200px height: 100px }"#,
            r#"HLayout { width: 300px height: 120px }"#,
        ] {
            let (comp, layout, ptr) = build(dsl);
            let read = || {
                let g = ptr.lock().unwrap();
                let w: &dyn Widget = &**g;
                (w.get_position(), w.get_size())
            };

            let (pos, size) = read();
            assert_eq!(pos, (layout.x, layout.y), "{}：建件期位置即解算值", comp.tag);
            assert_eq!(size, (layout.width, layout.height), "{}：建件期尺寸即解算值", comp.tag);

            // 同矩形再刷一次必须逐位不变（增量帧里 survivor 每轮都会被刷）。
            {
                let mut g = ptr.lock().unwrap();
                apply_widget_rect(&mut **g, &layout);
            }
            assert_eq!(read(), (pos, size), "{}：刷同一矩形不得改动控件", comp.tag);

            // 换新矩形要真的动得了（内置件都支持就地刷几何，无需重建）。
            let moved = LayoutResult {
                id: layout.id,
                name: layout.name.clone(),
                x: 40.0,
                y: 60.0,
                width: 210.0,
                height: 90.0,
                children: Vec::new(),
            };
            {
                let mut g = ptr.lock().unwrap();
                apply_widget_rect(&mut **g, &moved);
            }
            assert_eq!(read(), ((40.0, 60.0), (210.0, 90.0)), "{}：就地刷新矩形应生效", comp.tag);
        }
    }

    /// 核心等价用例：同一份 DSL 一次成型的控件，再经两条原语刷一遍，字段必须逐条不变。
    ///
    /// 这正是增量路径对 survivor 做的事：件是上轮建的、本轮属性值未变 ⇒ 刷下去应当完全无操作。
    /// 出现差异即说明「建件臂」与「`set_attr` 臂」对同一属性写的不是同一个表示（或建件臂有
    /// 独有副作用），该类模板就不能走增量。
    ///
    /// 用例集**不含** [`elide_and_max_lines_are_build_leg_gaps`] 钉住的那两条（`elide` /
    /// `max-lines`）：它们是已登记的「建件腿根本不读、运行期腿却读」存量缺口，不属于 survivor
    /// 原语的回归面。两边同时钉才能既不放走新差异、也不把旧缺口当成本批次引入的问题。
    #[test]
    fn repushing_the_same_dsl_changes_no_field() {
        // Image 不写 `src`（同值重推会清解码缓存，见 [`apply_baked_attrs_if_changed`] 注释）；
        // Button 不写 `size`（`apply_size()` 是建件臂独有的副作用，会反改 height/font-size）。
        let cases = [
            r#"Label { text: "心电" font-size: 18px color: #ff0000 background-color: #102030 multiline: true line-height: 26px letter-spacing: 1.5px h-align: center }"#,
            r#"Button { text: "提交" font-size: 14px type: "primary" disabled: false h-align: left }"#,
            r#"Image { fit: "cover" rotate: 30 border-radius: 6px }"#,
            r#"MouseArea { enabled: false hover-enabled: true accepted-buttons: "left|right" event-throttle: 16 }"#,
            r#"HLayout { background-color: #0a1428 border-color: #304050 border-width: 2px border-radius: 8px }"#,
            r#"VLayout { background-color: #202020 border-radius: 4px }"#,
        ];
        for dsl in cases {
            let (comp, layout, ptr) = build(dsl);
            let before = {
                let g = ptr.lock().unwrap();
                probe(&**g)
            };
            {
                let mut g = ptr.lock().unwrap();
                let w: &mut dyn Widget = &mut **g;
                apply_widget_rect(w, &layout);
                apply_baked_attrs(w, &comp);
            }
            let after = {
                let g = ptr.lock().unwrap();
                probe(&**g)
            };
            assert_eq!(before, after, "同一份 DSL 重推后字段必须逐条相同：\n{dsl}");
        }
    }

    /// 反方向：烘值变了（行数据换了一行）时必须真的落到控件上——否则增量路径只是「不重建但也不更新」。
    #[test]
    fn changed_baked_values_reach_the_widget() {
        // Label：文本走 `set_text`、字号/多行走派生宏，三条都是 Repeater 模板里最常见的烘值。
        let (_, _, ptr) = build(r#"Label { text: "旧" font-size: 14px }"#);
        let fresh = node(
            "Label",
            &[
                ("text", AttrValue::String("新".into())),
                ("font-size", AttrValue::Number(20.0, Some("px".into()))),
                ("multiline", AttrValue::Bool(true)),
                ("width", AttrValue::Number(200.0, None)),
            ],
        );
        let before = {
            let g = ptr.lock().unwrap();
            probe(&**g)
        };
        let fp = {
            let mut g = ptr.lock().unwrap();
            apply_baked_attrs(&mut **g, &fresh)
        };
        let after = {
            let g = ptr.lock().unwrap();
            probe(&**g)
        };
        assert_ne!(before, after, "新烘值必须真的改变控件字段");
        assert_eq!(
            fp,
            vec![
                ("font-size".to_string(), "20".to_string()),
                ("multiline".to_string(), "true".to_string()),
                ("text".to_string(), "新".to_string()),
            ],
            "`width` 属布局族，不得出现在属性指纹里（它归 locate/rect 管）"
        );
        let g = ptr.lock().unwrap();
        let l = g.as_any().downcast_ref::<Label>().unwrap();
        assert_eq!(l.text, "新");
        assert_eq!(l.font_size, 20.0, "px 后缀应被剥掉");
        assert!(l.multiline);

        // Button：DSL `text` 经 `#[bind("text")]` 别名落到 `label` 字段。
        let (_, _, btn) = build(r#"Button { text: "提交" }"#);
        let new_btn = node(
            "Button",
            &[("text", AttrValue::String("取消".into())), ("disabled", AttrValue::Bool(true))],
        );
        {
            let mut g = btn.lock().unwrap();
            apply_baked_attrs(&mut **g, &new_btn);
        }
        let g = btn.lock().unwrap();
        let b = g.as_any().downcast_ref::<Button>().unwrap();
        assert_eq!(b.label, "取消", "重推应经别名改到 label 字段");
        assert!(b.is_disabled);

        // Image：`fit` 是枚举 setter、不在派生宏白名单里，单独钉一条。
        let (_, _, img) = build(r#"Image { fit: "cover" }"#);
        let new_img = node("Image", &[("fit", AttrValue::String("none".into()))]);
        {
            let mut g = img.lock().unwrap();
            apply_baked_attrs(&mut **g, &new_img);
        }
        let g = img.lock().unwrap();
        assert_eq!(
            g.as_any().downcast_ref::<Image>().unwrap().fit,
            crate::component::widget::image::ImageFit::None
        );
    }

    /// 指纹闸门：同一节点重复取指纹 ⇒ 判定「未变」、不动控件；值一跳 ⇒ 判定「变了」。
    /// 增量路径的零开销（稳定行一个字段都不碰）全靠这一条。
    #[test]
    fn fingerprint_gate_skips_unchanged_and_fires_on_change() {
        let (_, layout, ptr) = build(r#"Label { text: "甲" font-size: 14px }"#);
        let same = parse_layout(r#"Label { text: "甲" font-size: 14px }"#).remove(0);
        let other = parse_layout(r#"Label { text: "乙" font-size: 14px }"#).remove(0);

        let mut prev = {
            let mut g = ptr.lock().unwrap();
            let w: &mut dyn Widget = &mut **g;
            apply_widget_rect(w, &layout);
            apply_baked_attrs(w, &same)
        };
        assert!(!prev.is_empty());

        {
            let mut g = ptr.lock().unwrap();
            let w: &mut dyn Widget = &mut **g;
            let (changed, next) = apply_baked_attrs_if_changed(w, &same, Some(&prev));
            assert!(!changed, "同值重推必须被判为未变");
            prev = next;
            let (changed, next) = apply_baked_attrs_if_changed(w, &other, Some(&prev));
            assert!(changed, "文本变了必须被判为已变");
            prev = next;
            assert_eq!(w.as_any().downcast_ref::<Label>().unwrap().text, "乙");
        }
        assert_eq!(prev, baked_attrs_of(&other));
        assert_ne!(prev, baked_attrs_of(&same));
    }

    /// **已登记的通道不对称（tripwire）**：`elide` / `max-lines` 在 Label 上只有运行期腿有人读。
    ///
    /// 取证：本文件全篇（含 `create_widget_inner` 的各 tag 臂）对字面量 `"elide"` /
    /// `"max-lines"` / `"max_lines"` **零引用** ⇒ 静态 `Label { elide: "end" max-lines: 2 }` 建出来
    /// 两字段仍是缺省；而 `Label` 覆写的 `set_attr` 走派生宏，这两条都能写入。于是同一属性
    /// 「绑定腿通、静态腿断」——整树重建把值打回缺省、绑定重放又把值写回来，画面在两条路径间分叉。
    ///
    /// 为什么用「断言差异存在」而不是「断言值相等」来钉：本批次是零行为变更的重构，顺手补
    /// 建件腿属于改行为。这条 tripwire 的价值在于：**谁把建件腿接通了，本用例就红**，
    /// 提醒同时去收 Roadmap M106·D 闸门条件 5 里「含 elide/max-lines 的模板不增量」那一条——
    /// 否则闸门会白拦，而没人知道它已经多余。
    #[test]
    fn elide_and_max_lines_are_build_leg_gaps() {
        let (comp, layout, ptr) = build(r#"Label { text: "长文本" elide: "end" max-lines: 2 }"#);
        {
            let g = ptr.lock().unwrap();
            let l = g.as_any().downcast_ref::<Label>().unwrap();
            assert_eq!(l.elide, "none", "建件腿不读 elide ⇒ 停在缺省（本条即缺口本身）");
            assert_eq!(l.max_lines, 0, "建件腿不读 max-lines ⇒ 停在缺省（0 = 不限行）");
        }
        // 但它们在可重推指纹里：一旦走增量，survivor 会拿到这两个值，与整树重建结果不同。
        let fp = baked_attrs_of(&comp);
        assert_eq!(
            fp,
            vec![
                ("elide".to_string(), "end".to_string()),
                ("max-lines".to_string(), "2".to_string()),
                ("text".to_string(), "长文本".to_string()),
            ],
            "指纹本身应收录它们（不收录就是把属性弄丢了）"
        );
        {
            let mut g = ptr.lock().unwrap();
            apply_widget_rect(&mut **g, &layout);
            apply_baked_attrs(&mut **g, &comp);
        }
        let g = ptr.lock().unwrap();
        let l = g.as_any().downcast_ref::<Label>().unwrap();
        assert_eq!((l.elide.as_str(), l.max_lines), ("end", 2), "重推确实会改字段 ⇒ 增量前必须先收建件腿");
    }

    /// 只有几何/显隐属性的节点（典型即纯布局壳）指纹为空——它根本不需走属性通道。
    /// 顺带钉住 `Layout.padding` / `Button.padding-*` 这类「控件字段但被归为布局族」的属性也不在表内
    /// （已登记的口径缺口，增量批次须拦）。
    #[test]
    fn geometry_and_padding_family_are_out_of_the_fingerprint() {
        let shell = node(
            "HLayout",
            &[
                ("width", AttrValue::MatchParent),
                ("height", AttrValue::WrapContent),
                ("weight", AttrValue::Weight(1)),
                ("space", AttrValue::Number(8.0, None)),
                ("padding", AttrValue::Values(vec![AttrValue::Number(4.0, None)])),
                ("padding-left", AttrValue::Number(12.0, None)),
                ("margin", AttrValue::Number(6.0, None)),
                ("hidden", AttrValue::Bool(false)),
                ("opacity", AttrValue::Number(1.0, None)),
            ],
        );
        assert!(baked_attrs_of(&shell).is_empty(), "纯布局壳不应产生任何属性下发");

        let btn = node("Button", &[("padding-left", AttrValue::Number(10.0, None)), ("text", AttrValue::String("提".into()))]);
        assert_eq!(baked_attrs_of(&btn), vec![("text".to_string(), "提".to_string())], "Button 的 padding-left 被布局族吃掉（已知缺口）");
    }
}
/// 行模板文本水平对齐规则单测：按实测字宽（而非 UTF-8 字节数）摆位。
#[cfg(test)]
mod row_template_text_tests {
    use super::{row_button_text_x, row_label_text_x};

    /// "查看" 实测约 28px（2×14）；旧的字节估算会算成 6×14×0.6 = 50.4px，居中偏左近 12px。
    #[test]
    fn label_text_x_centers_and_right_aligns_by_measured_width() {
        // 60px 槽内 28px 文字 → 左留白 16，两侧对称
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("center")), 16.0);
        // 大小写/空白不敏感
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some(" Center ")), 16.0);
        // right：贴右内缘留 5px
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("right")), 27.0);
        // 未声明 / left：左内缩 10px（保持旧行为）
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, None), 10.0);
        assert_eq!(row_label_text_x(28.0, 0.0, 60.0, Some("left")), 10.0);
        // 文字比槽宽时 right 不越到槽左侧外
        assert_eq!(row_label_text_x(80.0, 0.0, 60.0, Some("right")), 0.0);
    }

    /// 按钮默认居中；显式 `h-align` 才贴内缘（旧实现完全忽略该属性）。
    #[test]
    fn button_text_x_defaults_to_center_and_honors_h_align() {
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, None), 16.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("center")), 16.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("left")), 8.0);
        assert_eq!(row_button_text_x(28.0, 0.0, 60.0, Some("right")), 24.0);
        assert_eq!(row_button_text_x(80.0, 0.0, 60.0, Some("right")), 0.0);
    }
}
/// 浮层 `visible` 绑定的状态跃变语义单测（见 [`WidgetRegistry::set_widget_attr`] 的 visible 分支）。
#[cfg(test)]
mod overlay_visible_binding_tests {
    use super::*;
    use crate::component::widget::speed_dial::SpeedDial;

    /// 构造仅含一个 SpeedDial（id=7、默认隐藏）的注册表
    fn registry_with_dial() -> WidgetRegistry {
        let mut reg = WidgetRegistry::new();
        let sd = SpeedDial::new(100.0, 100.0, 56.0);
        reg.insert(7, Arc::new(Mutex::new(Box::new(sd) as Box<dyn Widget>)));
        reg
    }

    /// 浮层 `visible: {{字段}}` 绑定重放：**只在状态跃变时**注册/注销常驻 Overlay。
    /// 绑定重发生在每次事件回调后整体跑一遍，同值重放若仍触碰 Overlay 并置
    /// needs_full_render，就会把每一帧退化成整屏重合成——这正是本用例守住的底线。
    #[test]
    fn visible_binding_acts_only_on_transition() {
        let mut reg = registry_with_dial();

        // 隐藏 → 目标仍隐藏：无 Overlay、无全量渲染请求
        reg.set_widget_attr(7, "visible", "false");
        assert!(!reg.has_overlay());
        assert!(!reg.needs_full_render);

        // 跃变为显示：注册 Overlay 并置 overlay_changed（浮层显隐走半增量合成分支绘制，
        // 与 show_dialog/show_popup/show_float_layout 同口径——刻意不请求整屏全量渲染）。
        reg.set_widget_attr(7, "visible", "true");
        assert!(reg.has_overlay());
        assert!(reg.overlay_changed, "显示跃变应登记 Overlay 变化以触发合成绘制");

        // 同值重复重放：Overlay 仍在，但不再触发任何变化标志
        reg.overlay_changed = false;
        reg.overlay_removed = false;
        reg.needs_full_render = false;
        reg.set_widget_attr(7, "visible", "true");
        assert!(reg.has_overlay());
        assert!(!reg.overlay_changed, "同值重放不应重新登记 Overlay");
        assert!(!reg.needs_full_render, "同值重放不应请求全量渲染");

        // 跃变为隐藏：注销 Overlay
        reg.set_widget_attr(7, "visible", "false");
        assert!(!reg.has_overlay());
    }
}
/// ** 装饰型 Overlay** 语义单测：零面积 bounds 的条目只负责绘制，不得冒充弹层
/// 去吞基础层的 hover/拖拽（设计器选中框即靠此常驻在画布之上）；有面积的普通 Overlay 行为零回归。
#[cfg(test)]
mod decorative_overlay_tests {
    use super::*;

    /// 构造一条只画不拦的装饰条目（render/click 均为空体，等价于设计器的选中框）。
    fn entry(bounds: (f32, f32, f32, f32)) -> OverlayEntry {
        OverlayEntry {
            source_id: 9001,
            render_fn: Box::new(|_| {}),
            click_fn: Box::new(|_x, _y| false),
            bounds,
        }
    }

    #[test]
    fn zero_area_overlay_does_not_block_base_layer() {
        let mut reg = WidgetRegistry::new();
        reg.register_overlay(entry((-1.0, -1.0, 0.0, 0.0)));
        assert!(reg.has_overlay(), "装饰条目仍是 Overlay（会被 render_overlays 画出）");
        assert!(!reg.has_blocking_overlay(), "零面积 Overlay 不应短路基础层 hover/drag");

        // 有面积的 Overlay 照旧算遮挡（零回归保证）
        reg.register_overlay(entry((10.0, 10.0, 120.0, 40.0)));
        assert!(reg.has_blocking_overlay());
    }

    /// `perf|render.ovl_*` 插桩的 `ovl=` 列就取本出口：条目数要随注册/重注册/注销真的变。
    /// 钉住它是因为「有/无」两态不够用——一帧里的浮层条目数才是 `render_overlays` 的主要成本变量。
    #[test]
    fn overlay_count_tracks_register_and_unregister() {
        let mut reg = WidgetRegistry::new();
        assert_eq!(reg.overlay_count(), 0);
        reg.register_overlay(entry((10.0, 10.0, 120.0, 40.0)));
        assert_eq!(reg.overlay_count(), 1);
        // 同 source_id 重注册（下拉过滤、切换选中项）是**替换**而非叠加：计数不得单调增长。
        reg.register_overlay(entry((10.0, 10.0, 120.0, 60.0)));
        assert_eq!(reg.overlay_count(), 1, "同源重注册应替换旧条目（否则 `ovl=` 会假涨）");
        reg.unregister_overlay(9001);
        assert_eq!(reg.overlay_count(), 0, "注销后计数归零");
    }

    /// 整树重建不得抹掉不依附 widget 实例的装饰型 Overlay：
    /// 设计器 `rebuild_design()` 先同步注册选中框、再投递异步 `update_region`，
    /// 后者的布局绑定重排会触发 `WidgetRegistry::clear()`；若 clear 清掉装饰条目，
    /// 选中框永远没有上屏机会（0.1.8 实测复现）。
    #[test]
    fn clear_keeps_decorative_overlays_and_drops_normal_ones() {
        let mut reg = WidgetRegistry::new();
        reg.register_overlay(entry((-1.0, -1.0, 0.0, 0.0)));
        reg.register_overlay(OverlayEntry {
            source_id: 9002,
            render_fn: Box::new(|_| {}),
            click_fn: Box::new(|_, _| false),
            bounds: (10.0, 10.0, 120.0, 40.0),
        });
        reg.overlay_changed = false;
        reg.clear();
        assert_eq!(reg.overlay_count(), 1, "clear 后只保留装饰条目");
        assert!(reg.has_overlay());
        assert!(!reg.has_blocking_overlay());
        assert_eq!(reg.overlay_entries[0].source_id, 9001);
        assert!(reg.overlay_just_changed(), "保留装饰条目须标变化以触发下一帧合成");
    }
}
/// **片段/ScrollView 内 Select 的搜索链路**：展开后键盘字符必须写进它自己的
/// `filter_text` 并重算 `filtered_indices`，同时把宿主容器标脏（内部件不在顶层
/// `dirty_widgets` 体系里）。
///
/// 回归点：容器缓存的内部件不在注册表 `widgets` 中，只在展开时经
/// `overlay_inner_sources` 登记指针；旧实现只扫顶层 → 展开后打字毫无反应、
/// 下拉不过滤（示例页的 Select 全在 `content_slot` 的 ScrollView 里，必现）。
#[cfg(test)]
mod inner_select_filter_tests {
    use super::*;
    use crate::component::widget::scrollview::ScrollView;
    use crate::component::widget::select::Select;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    /// 装配：ScrollView(id=2, 300x200) 的内容模板是一个 `searchable` 的 Select
    ///（component.id=6001，选项 Apple/Banana/Cherry），并把它按「展开态」登记进
    /// `overlay_inner_sources`（与点击展开后的状态同构）。
    fn registry_with_expanded_inner_select() -> (WidgetRegistry, WidgetPtr) {
        let mut select = Component::new("Select".to_string());
        select.id = 6001;
        select.attributes.insert("searchable".to_string(), AttrValue::Bool(true));
        for (label, value) in [("Apple", "a"), ("Banana", "b"), ("Cherry", "c")] {
            let mut opt = Component::new("Option".to_string());
            opt.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            opt.attributes.insert("value".to_string(), AttrValue::String(value.to_string()));
            select.children.push(opt);
        }

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(select));
        let mut reg = WidgetRegistry::new();
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        // 内部件由 ensure_content_widgets 惰性建出，按模板 id 取指针
        let inner = {
            let host = reg.get(2).expect("宿主 ScrollView 应在顶层 map");
            let w = host.lock().unwrap();
            let sv = w.as_any().downcast_ref::<ScrollView>().expect("顶层件应为 ScrollView");
            sv.find_widget_by_id(6001).expect("内容模板里的 Select 应已建件")
        };
        {
            let mut w = inner.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<Select>().expect("内部件应为 Select");
            assert!(s.is_filterable, "searchable: true 应映射为 is_filterable");
            s.is_expanded = true;
        }
        reg.overlay_inner_sources.insert(6001, Arc::clone(&inner));
        (reg, inner)
    }

    fn filter_state(inner: &WidgetPtr) -> (String, Vec<usize>) {
        let w = inner.lock().unwrap();
        let s = w.as_any().downcast_ref::<Select>().unwrap();
        (s.filter_text.clone(), s.filtered_indices.clone())
    }

    /// 字符输入：过滤生效 + 宿主容器被标脏 + 登记下拉重注册 + 派发 @input。
    #[test]
    fn char_input_filters_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();

        let events = reg.handle_char_input('b');

        let (text, filtered) = filter_state(&inner);
        assert_eq!(text, "b", "字符应写进内部 Select 的搜索框");
        assert_eq!(filtered, vec![1], "过滤后应只剩 Banana");
        assert!(reg.dirty_widgets.contains(&2), "内部件不可直接标脏，须反查宿主 ScrollView");
        assert!(reg.pending_overlay_reregister.contains(&6001), "过滤结果变了，下拉需重注册");
        assert_eq!(
            events.iter().filter(|e| e.event_type == crate::event::EventType::Input).count(),
            1,
            "应派发一次 @input（值为过滤串）"
        );
    }

    /// 过滤串变化后下拉能以内部源快照重注册；Escape 收起后注销并清掉源映射
    ///（否则下次展开前的命中会拿到已失效的指针）。
    #[test]
    fn key_event_collapses_and_releases_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mods = crate::event::KeyMods::default();

        reg.handle_char_input('a');
        reg.handle_char_input('n');
        assert_eq!(filter_state(&inner).0, "an", "连续字符应累积");
        assert_eq!(filter_state(&inner).1, vec![1]);

        // 内部 Select 不在顶层 widgets，旧实现此处根本建不出下拉
        reg.process_overlay_reregister();
        assert!(reg.has_overlay(), "内部 Select 的过滤结果变化后应能重注册下拉");

        reg.handle_key_event("Escape", mods);
        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded,
            "Escape 应收起下拉"
        );
        reg.process_overlay_reregister();
        assert!(!reg.has_overlay(), "收起后下拉 Overlay 应被注销");
        assert!(!reg.overlay_inner_sources.contains_key(&6001), "收起后应清掉内部源映射");
    }

    /// 点下拉面板外收起：与 Escape 同口径 —— 注销 Overlay、清掉内部源映射、标脏宿主
    /// 并请求整帧重绘（否则主体会停在搜索框/旧选中项上）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn click_outside_collapses_and_releases_inner_select() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);

        // 远离 Select 主体与下拉面板的空白处
        reg.handle_mouse_click(2999.0, 2999.0, &mut render);

        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded,
            "点面板外应收起下拉"
        );
        assert!(!reg.overlay_inner_sources.contains_key(&6001), "收起后应清掉内部源映射");
        assert!(reg.needs_full_render, "内部 Select 收起后需整帧重绘以刷新主体");
        assert!(reg.dirty_widgets.contains(&2), "内部件不可直接标脏，须反查宿主 ScrollView");
    }

    /// Backspace 在过滤串非空时逐字回退，回退到空则重新显示全部选项。
    #[test]
    fn backspace_rewidens_inner_filter() {
        let (mut reg, inner) = registry_with_expanded_inner_select();
        let mods = crate::event::KeyMods::default();

        reg.handle_char_input('c');
        assert_eq!(filter_state(&inner).1, vec![2]);

        reg.handle_key_event("Backspace", mods);
        let (text, filtered) = filter_state(&inner);
        assert_eq!(text, "", "退格应清空过滤串");
        assert_eq!(filtered, vec![0, 1, 2], "空过滤串应恢复全部选项");
    }
}
/// 通配版 `with_widget_by_id` 单测：覆写了 `Widget::set_dsl_id` 的组件按 DSL `id:` 被泛型
/// 门面命中并标脏，空 id / 类型不符则不命中。主表路径自方案 C 起已不再依赖覆写（改为
/// `dsl_index` 索引，见同模块 `dsl_index_*` 两条），这组用例保留覆盖「带 `id` 字段」的写法
#[cfg(test)]
mod with_widget_by_id_tests {
    use super::*;
    use crate::component::widget::speed_dial::SpeedDial;

    #[test]
    fn generic_hit_by_dsl_id() {
        let mut reg = WidgetRegistry::new();
        // 模拟 create_widget 统一回填 DSL `id:` 属性
        let mut boxed: Box<dyn Widget> = Box::new(SpeedDial::new(100.0, 100.0, 56.0));
        boxed.set_dsl_id("fab_main");
        reg.insert(7, Arc::new(Mutex::new(boxed)));

        let mut seen = None;
        let hit = reg.with_widget_by_id::<SpeedDial, _>("fab_main", |d| {
            seen = Some(d.dsl_id().to_string());
        });
        assert!(hit, "按 dsl_id 应命中");
        assert_eq!(seen.as_deref(), Some("fab_main"));
        assert!(reg.dirty_widgets.contains(&7), "命中后应标脏宿主 widget");
    }

    #[test]
    fn generic_miss_on_empty_id_or_wrong_id() {
        let mut reg = WidgetRegistry::new();
        let boxed: Box<dyn Widget> = Box::new(SpeedDial::new(0.0, 0.0, 40.0));
        reg.insert(9, Arc::new(Mutex::new(boxed)));
        // 空 id 直接不命中（避免误命中未设 id 的组件）
        assert!(!reg.with_widget_by_id::<SpeedDial, _>("", |_| {}));
        // 组件 dsl_id 为空，任何非空 id 均不命中
        assert!(!reg.with_widget_by_id::<SpeedDial, _>("nope", |_| {}));
    }

    ///  装配：Tab(id=1, 600x400) + 单页内联模板直接是叶子 Code(component.id=4242、
    /// `id: "editor_code"`)。走 `add_page_with_template` + 惰性 `build_page_widgets` 真实建件链
    /// （非测试侧手工注入），镜像工厂对 `Tab { TabPage { Code } }` 的产物。
    fn registry_with_page_code() -> WidgetRegistry {
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
        let mut code = Component::new("Code".to_string());
        code.id = 4242;
        code.attributes.insert("id".to_string(), AttrValue::String("editor_code".to_string()));
        code.attributes.insert("text".to_string(), AttrValue::String("fn a() {}".to_string()));
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", code);
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));
        reg
    }

    ///  绑定重放穿透：`set_widget_attr` 的目标 id 不在主注册表（页内子件）时，
    /// 须兜底穿透 Tab → 页内 Code 写属性，并请求整帧重绘（页内件不在脏区体系内）。
    #[test]
    fn set_widget_attr_penetrates_tab_page_child() {
        use crate::component::widget::code::Code;
        let mut reg = registry_with_page_code();

        reg.set_widget_attr(4242, "text", "fn b() {}");

        let hit = reg.with_widget_by_id::<Code, _>("editor_code", |_| {});
        assert!(hit, "页内 Code 应按 dsl_id 可寻址（前置装配生效）");
        // 直接回读子件文本，确认写入确实抵达页内 Code 而非静默丢弃
        let ptr = {
            let tab_ptr = reg.get(1).expect("宿主 Tab 应在顶层 map");
            let w = tab_ptr.lock().unwrap();
            let tab = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>().unwrap();
            tab.find_widget_by_id(4242).expect("应按子件 id 下钻命中")
        };
        {
            let w = ptr.lock().unwrap();
            let c = w.as_any().downcast_ref::<Code>().expect("页内子件应为 Code");
            assert_eq!(c.text, "fn b() {}", "穿透写入应落到页内 Code 的 text");
        }
        assert!(reg.needs_full_render, "页内件改动应请求整帧重绘");
        assert!(reg.dirty_widgets.contains(&1), "宿主 Tab 应被标脏");
    }

    ///  绑定重放穿透（顶层 Badge）：Badge 的内容子件不进主注册表，且**不在** ScrollView 内时
    /// 历史上无任何穿透路径（`Badge::set_child_attr` 唯一旧调用点在 ScrollView 的二跳里），
    /// 导致内层 `{{}}`/表达式绑定只登记不下发。本钉住「按子件 id 下发能真的落到内层 Label」。
    #[test]
    fn set_widget_attr_penetrates_top_level_badge_child() {
        use crate::component::widget::badge::Badge;
        use crate::component::widget::label::Label;

        let inner: WidgetPtr = Arc::new(Mutex::new(Box::new(Label::new(16.0, 26.0, "窄面板")) as Box<dyn Widget>));
        let mut badge = Badge::new(10.0, 20.0, 96.0, 34.0);
        badge.value = "2".to_string();
        badge.set_children(vec![(8181, inner.clone())], vec![]);
        let mut reg = WidgetRegistry::new();
        reg.insert(77, Arc::new(Mutex::new(Box::new(badge) as Box<dyn Widget>)));

        reg.set_widget_attr(8181, "text", "宽面板");

        {
            let w = inner.lock().unwrap();
            let l = w.as_any().downcast_ref::<Label>().expect("内层子件应为 Label");
            assert_eq!(l.text, "宽面板", "穿透写入应落到顶层 Badge 的内层 Label");
        }
        assert!(reg.dirty_widgets.contains(&77), "宿主 Badge 应被标脏（其 render 连内容一起画）");
        assert!(reg.needs_full_render, "内层文本变更应请求整帧重绘防残影");

        // 零回归：未知 id 仍不得误命中（不得把宿主自身当内容子件改写）
        reg.set_widget_attr(9999, "text", "x");
        {
            let host_ptr = reg.get(77).unwrap();
            let host = host_ptr.lock().unwrap();
            let b = host.as_any().downcast_ref::<Badge>().unwrap();
            assert_eq!(b.content_count(), 1, "未命中不应改变内容子件数量");
        }
    }

    ///  命令寻址第三路径：主注册表与插槽 ScrollView 内部都未命中时，
    /// `with_widget_by_id` 应下钻 Tab 页子件执行回调并 `mark_dirty_full` 宿主
    /// （保住设计器 `with_widget_by_id::<Code>("editor_code")` 的查找跳转链）。
    #[test]
    fn with_widget_by_id_hits_tab_page_child() {
        use crate::component::widget::code::Code;
        let mut reg = registry_with_page_code();

        let hit = reg.with_widget_by_id::<Code, _>("editor_code", |c| {
            c.cursor_to(5);
        });
        assert!(hit, "第三路径应按 dsl_id 命中 Tab 页内 Code");
        assert!(reg.dirty_widgets.contains(&1), "命中后应标脏宿主 Tab");
        assert!(reg.needs_full_render, "页内件不在脏区体系，命中后应请求全量渲染");

        // 未登记的 dsl_id 仍不命中（零回归：不得误命中页内件）
        assert!(!reg.with_widget_by_id::<Code, _>("absent_id", |_| {}));
    }

    /// 方案 C：id 索引让「能否按 id 寻址」与组件类型解耦——Label 未覆写 `Widget::dsl_id`
    /// （默认恒为空串，原遍历路径永远命中不了），仅靠构建期登记的 dsl_id → widget_id
    /// 即可被通配门面命中。
    #[test]
    fn dsl_index_addresses_widget_without_id_field() {
        use crate::component::widget::label::Label;
        let mut reg = WidgetRegistry::new();
        reg.insert(41, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "标题")) as Box<dyn Widget>)));
        reg.register_dsl_id("lbl_title", 41);

        assert_eq!(reg.resolve_dsl_id("lbl_title").map(|(id, _)| id), Some(41));
        let mut text = String::new();
        assert!(reg.with_widget_by_id::<Label, _>("lbl_title", |l| text = l.text.clone()));
        assert_eq!(text, "标题", "索引路径应把回调送到同一个 Label 实例");
        assert!(reg.dirty_widgets.contains(&41), "命中后应标脏该 widget");
    }

    /// `resolve_dsl_widget_id` 必须与 [`WidgetRegistry::with_widget_by_id`]
    /// 共用同一套寻址口径——主表件与三类宿主内部件都要能拿到**事件派发用的数值 id**。
    ///
    /// 这条断言的意义不在「能不能找到」，而在**找到的那个数就是回调路由表里的键**：页内/内容区
    /// 件的数值 id 由模板节点的 `Component::id` 决定（宿主据此登记 `DialogChild::id` /
    /// `CachedWidget` 键），注入出口若换算错了一位，回调会静默不跑（路由查不到），比报错更难查。
    #[test]
    fn resolve_dsl_widget_id_covers_main_table_and_inner_hosts() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(format!("{dsl} 文本")));
            c
        };

        let mut reg = WidgetRegistry::new();
        // ① 主表件：Label 无 `id` 字段、也未覆写 `dsl_id`，只有构建期登记的索引能命中。
        reg.insert(41, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "标题")) as Box<dyn Widget>)));
        reg.register_dsl_id("lbl_title", 41);
        assert_eq!(reg.resolve_dsl_widget_id("lbl_title"), Some(41), "主表件应回索引里那份数值 id");

        // ③ ScrollView 内容子件：数值 id = 模板节点的 component id（@click 路由登记的正是它）。
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(mk_label(5150, "slot_label")));
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("slot_label"), Some(5150), "插槽内容件应按下钻命中数值 id");

        // ③ Tab 页内件。
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5152, "page_label"));
        reg.insert(4, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("page_label"), Some(5152), "页内件应能寻到数值 id");

        // ③ Dialog 内容子件（容器级声明写在宿主节点上，同  口径）。
        let mut host = Component::new("Dialog".to_string());
        host.children = vec![mk_label(5160, "dlg_ok")];
        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        dlg.build_content_children(&host, 0.0, 0.0, 400.0, 300.0);
        reg.insert(5, Arc::new(Mutex::new(Box::new(dlg) as Box<dyn Widget>)));
        assert_eq!(reg.resolve_dsl_widget_id("dlg_ok"), Some(5160), "对话框内件应能寻到数值 id");

        // 落空口径：空串与不存在的 id 都回 None（不得 panic、不得误命中未写 id 的件）。
        assert_eq!(reg.resolve_dsl_widget_id(""), None, "空 id 不解析");
        assert_eq!(reg.resolve_dsl_widget_id("absent_id"), None, "未登记的 id 应落空");
    }

    /// 方案 C 的索引生命周期：同名保留先登记者；组件销毁/整表清空时索引同步剔除，
    /// 避免残留条目指向已销毁组件（旧 `WidgetPtr` 被 Arc 挂着 = 幽灵控件）。
    #[test]
    fn dsl_index_follows_widget_lifecycle() {
        use crate::component::widget::label::Label;
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "a")) as Box<dyn Widget>)));
        reg.insert(2, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "b")) as Box<dyn Widget>)));
        reg.register_dsl_id("dup", 1);
        reg.register_dsl_id("dup", 2); // 同名：先登记者优先
        assert_eq!(reg.resolve_dsl_id("dup").map(|(id, _)| id), Some(1));
        reg.register_dsl_id("", 2); // 空 id 不登记
        assert!(reg.resolve_dsl_id("").is_none(), "空 id 不解析");

        // 局部子树重建：drop_widgets 一并剔除索引
        reg.drop_widgets(&[2]);
        assert!(reg.resolve_dsl_id("dup").is_some(), "先登记者 1 仍在");
        reg.drop_widgets(&[1]);
        assert!(reg.resolve_dsl_id("dup").is_none());

        // 整树清空
        reg.insert(3, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "c")) as Box<dyn Widget>)));
        reg.register_dsl_id("gone", 3);
        reg.clear();
        assert!(reg.resolve_dsl_id("gone").is_none());
    }

    /// 宿主内部件（任意 tag）：ScrollView 内容里的 Label 既无 `id` 字段、也未覆写
    /// `Widget::dsl_id`，仍应按模板 `id:` 被命中——它是容器旁挂的明细（
    /// `Widget::inner_dsl_entries`）交出来的，与组件类型无关。
    /// ScrollView 内容在脏区体系内，命中后标脏宿主即可，不需整帧重绘。
    #[test]
    fn with_widget_by_id_hits_scrollview_content_child() {
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5150;
        label.attributes.insert("id".to_string(), AttrValue::String("slot_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("槽内标题".to_string()));

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(label));
        let mut reg = WidgetRegistry::new();
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("slot_label", |l| text = l.text.clone()),
            "ScrollView 内容子件应按 id 命中"
        );
        assert_eq!(text, "槽内标题", "回调应送到内容里的同一个 Label 实例");
        assert!(reg.dirty_widgets.contains(&2), "命中后应标脏宿主 ScrollView");
        assert!(!reg.needs_full_render, "内容在脏区体系内，无需整帧重绘");
    }

    /// 宿主内部件（任意 tag）：Tab 页里的 Label 同理可命中。页内寻址不再要求组件自己
    /// 覆写 `Widget::dsl_id`（那正是此前“只有 15 类能下钻”的根因），改由 Tab 旁挂明细。
    /// 页内件不在脏区体系内，命中后须整帧重绘。
    #[test]
    fn with_widget_by_id_hits_tab_page_label() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5152;
        label.attributes.insert("id".to_string(), AttrValue::String("page_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("页内标题".to_string()));
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", label);
        let mut reg = WidgetRegistry::new();
        reg.insert(4, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_label", |l| text = l.text.clone()),
            "Tab 页内 Label 应按 id 命中"
        );
        assert_eq!(text, "页内标题");
        assert!(reg.dirty_widgets.contains(&4), "命中后应标脏宿主 Tab");
        assert!(reg.needs_full_render, "页内件不在脏区体系，命中后应请求全量渲染");
    }

    /// 宿主内部件（任意 tag）：Splitter 面板里的 Label 同理可命中；面板内件不在脏区
    /// 体系内 → 整帧重绘。
    #[test]
    fn with_widget_by_id_hits_splitter_panel_child() {
        use crate::component::widget::label::Label;
        use crate::component::widget::splitter::Splitter;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut label = Component::new("Label".to_string());
        label.id = 5151;
        label.attributes.insert("id".to_string(), AttrValue::String("panel_label".to_string()));
        label.attributes.insert("text".to_string(), AttrValue::String("面板标题".to_string()));
        let mut other = Component::new("Label".to_string());
        other.id = 5153;

        let mut sp = Splitter::new(0.0, 0.0, 600.0, 400.0);
        sp.build_children(&[label, other]);
        let mut reg = WidgetRegistry::new();
        reg.insert(3, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_label", |l| text = l.text.clone()),
            "Splitter 面板子件应按 id 命中"
        );
        assert_eq!(text, "面板标题");
        assert!(reg.dirty_widgets.contains(&3), "命中后应标脏宿主 Splitter");
        assert!(reg.needs_full_render, "面板内件不在脏区体系，命中后应请求全量渲染");
    }

    /// Badge 的内容子件也要能按 DSL `id:` 寻址。
    ///
    /// 病例：常驻导航栏用 `Badge(user_badge)` 包 `Label(user_label)`，登录后想命令式把静态
    /// 「用户名 ▾」换成真名，`with_widget_by_id::<Label>("user_label")` 恒回 `false` ⇒ 顶栏永远
    /// 显示 `.ui` 里的占位文案。Badge 的子件由工厂在 `collect_badge_children` 里创建、**不进主
    /// 注册表**，故与 ScrollView 内容 / Tab 页 / Splitter 面板同走「宿主自述明细」这条第三路径。
    /// 本测从 DSL 文本一路走到 `create_widget`，同时钉住建件侧的 id 旁挂（不只是 setter 生效）。
    #[test]
    fn with_widget_by_id_hits_badge_content_child() {
        use crate::component::widget::badge::Badge;
        use crate::component::widget::label::Label;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"Badge { id: "user_badge" value: "3" width: 120px height: 34px
                   Label { id: "user_label" text: "用户名" }
               }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Badge");
        let mut reg = WidgetRegistry::new();
        reg.insert(11, ptr);
        // 镜像构建期 `build_widgets_recursive` 的登记（Badge 没有 `id: String` 字段、未覆写
        // `dsl_id`，主表那两条旧路径本来就够不到它）。
        reg.register_dsl_id("user_badge", 11);

        // 宿主本身照旧可命中（旧口径不回归）
        assert!(
            reg.peek_widget_by_id::<Badge, _, _>("user_badge", |_| ()).is_some(),
            "Badge 自身应按 id 命中"
        );

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("user_label", |l| text = l.text.clone()),
            "Badge 内容子件应按 DSL id 命中"
        );
        assert_eq!(text, "用户名", "回调应送到内容里的同一个 Label 实例");
        // 内容子件不在脏区体系内（Badge 自己画它）⇒ 须整帧重绘，且标脏的是宿主
        assert!(reg.needs_full_render, "Badge 子件改动应请求整帧重绘");
        assert!(reg.dirty_widgets.contains(&11), "命中后应标脏宿主 Badge");

        // 生命周期：整树重建后未再声明的 id 必须失效（明细随宿主内容一起换新，不指向已丢弃的子件）
        let comps2 = parse_layout(r#"Badge { value: "9" width: 120px height: 34px Label { text: "暂无" } }"#);
        let layouts2 = huiyu_gui_ui::tree::locate::locate(&comps2);
        let rebuilt = create_widget(&comps2[0], &layouts2[0], 1.0).expect("重建应建出 Badge");
        reg.insert(11, rebuilt);
        assert!(
            !reg.with_widget_by_id::<Label, _>("user_label", |_| panic!("重建后旧 id 不应再命中")),
            "宿主重建后旧 id 应失效"
        );
        assert!(
            !reg.with_widget_by_id::<Label, _>("absent_label", |_| {}),
            "未声明的 id 不得误命中内容子件"
        );
    }

    /// 脏集合里的 Badge 必须折算成整帧：覆盖层标记在增量帧没有可用的透明/单色补底。
    ///
    /// 真机现场：徽标计数变化后在蓝色顶栏与选中灰底按钮上留下一块白框。增量帧只重画
    /// 脏件本身，铺单一底色擦旧足迹必然与父容器/兄弟件不同色 ⇒ 由渲染入口把本判据并入
    /// `needs_full_render`，走 `clear()` + 按声明顺序重合成。
    #[test]
    fn dirty_badge_forces_full_render() {
        use crate::component::widget::badge::Badge;
        let mut reg = WidgetRegistry::new();
        reg.insert(
            1,
            Arc::new(Mutex::new(Box::new(Badge::new(0.0, 0.0, 88.0, 40.0)) as Box<dyn Widget>)),
        );
        assert!(!reg.dirty_badge_needs_full_render(), "无脏件时零成本短路");
        reg.dirty_widgets.insert(9);
        assert!(!reg.dirty_badge_needs_full_render(), "脏的非徽标件不牵连整帧");
        reg.dirty_widgets.insert(1);
        assert!(reg.dirty_badge_needs_full_render(), "徽标进脏集合必须请求整帧");
        reg.clear_dirty();
        assert!(!reg.dirty_badge_needs_full_render(), "清脏后不得持续整帧");
    }

    /// 生命周期：宿主重建内容后旧 id 必须失效。Dialog 每次 `build_content_children` 都会
    /// 先清空 `content_children`，明细随之剔除——不会把已销毁的内部件留在寻址表里。
    #[test]
    fn with_widget_by_id_forgets_inner_child_after_host_rebuild() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::label::Label;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };
        // 内容构建取**宿主节点**（隐式竖排的容器级声明只写在宿主上）
        let mk_host = |kids: Vec<Component>| {
            let mut c = Component::new("Dialog".to_string());
            c.children = kids;
            c
        };

        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        dlg.build_content_children(&mk_host(vec![mk_label(5160, "dlg_a", "第一次")]), 0.0, 0.0, 400.0, 300.0);
        let mut reg = WidgetRegistry::new();
        reg.insert(5, Arc::new(Mutex::new(Box::new(dlg) as Box<dyn Widget>)));

        assert!(
            reg.with_widget_by_id::<Label, _>("dlg_a", |_| {}),
            "重建前内容子件应按 id 命中"
        );

        // 宿主重建内容（旧子件被 drop）：替换为新 id 的子件
        if let Some(ptr) = reg.widgets.get(&5).cloned()
            && let Ok(mut w) = ptr.lock()
                && let Some(d) = w.as_any_mut().downcast_mut::<Dialog>() {
                    d.build_content_children(&mk_host(vec![mk_label(5161, "dlg_b", "第二次")]), 0.0, 0.0, 400.0, 300.0);
                }

        assert!(
            !reg.with_widget_by_id::<Label, _>("dlg_a", |_| panic!("旧 id 不应再命中")),
            "重建后旧 id 应失效（明细随宿主内容一起清空）"
        );
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("dlg_b", |l| text = l.text.clone()),
            "重建后的新 id 应可命中"
        );
        assert_eq!(text, "第二次");
    }

    /// 工厂臂须消费 Dropdown 的 `show-trigger:`：DSL 写 `show-trigger: false` 时
    /// `create_widget` 必须把它落到 `Dropdown::show_trigger`，否则触发器（主题底色+箭头）
    /// 会照画，把「隐形菜单宿主」的布局打回原样；未声明时保持默认 `true` 零回归。
    #[test]
    fn create_widget_reads_dropdown_show_trigger() {
        use crate::component::widget::dropdown::Dropdown;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Dropdown { label: "" show-trigger: false width: 300px height: 38px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let w = ptr.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dropdown>().expect("应建出 Dropdown");
        assert!(!d.show_trigger, "DSL show-trigger: false 应落到 Dropdown.show_trigger");

        let comps2 = parse_layout(r#"Dropdown { label: "操作" width: 300px height: 38px }"#);
        let layouts2 = huiyu_gui_ui::tree::locate::locate(&comps2);
        let ptr2 = crate::component::widget::widget_trait::create_widget(&comps2[0], &layouts2[0], 1.0).unwrap();
        let w2 = ptr2.lock().unwrap();
        assert!(w2.as_any().downcast_ref::<Dropdown>().unwrap().show_trigger, "未声明时默认仍绘制触发器");
    }

    /// 工厂臂应消费 Dialog 的 `name:`：DSL 写 `name: "xxx"` 后 `create_widget` 把它落到
    /// `Dialog::name`（按名显隐的前提）。同时验证无 `name` 时保持空串（零回归）。
    #[test]
    fn create_widget_reads_dialog_name() {
        use crate::component::widget::dialog::Dialog;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Dialog { name: "confirm_dlg" title: "提示" width: 400px height: 300px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let w = ptr.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().expect("应建出 Dialog");
        assert_eq!(d.name, "confirm_dlg", "DSL name 应落到 Dialog.name");
        assert_eq!(d.title, "提示");

        // 未写 name 时为空串：不影响既有按 ui_name/按第一个的寻址口径
        let comps2 = parse_layout(r#"Dialog { title: "无名字" width: 400px height: 300px }"#);
        let layouts2 = huiyu_gui_ui::tree::locate::locate(&comps2);
        let ptr2 = crate::component::widget::widget_trait::create_widget(&comps2[0], &layouts2[0], 1.0).unwrap();
        let w2 = ptr2.lock().unwrap();
        assert_eq!(w2.as_any().downcast_ref::<Dialog>().unwrap().name, "", "未写 name 应为空串");
    }

    /// 工厂臂须**落到位**地消费  那批内置按钮属性（catalog 已登记，门禁②③ 只保证
    /// 「源码里有这个字面量」；这条钉的是「DSL 写下去真能改到 `Dialog` 字段」）。
    /// 同时钉住未声明时的缺省：12 处 `show-buttons: true` 的页面必须逐字等于改造前。
    #[test]
    fn factory_leg_reads_the_dialog_button_channel() {
        use crate::component::widget::dialog::Dialog;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            // 外层用 r##""##：色值本身带 `#`，r#""# 会在 `"#F56C6C` 处提前终结
            r##"Dialog { title: "删除确认" width: 400px height: 300px confirm-text: "删除" cancel-text: "关闭" button-width: 96px button-font-size: 13px confirm-color: "#F56C6C" }"##,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let w = ptr.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().expect("应建出 Dialog");
        assert_eq!(d.confirm_text, "删除", "confirm-text 应落到 Dialog.confirm_text");
        assert_eq!(d.cancel_text, "关闭");
        assert_eq!(d.button_width, Some(96.0));
        assert_eq!(d.button_font_size, Some(13.0));
        assert_eq!(d.confirm_color.as_deref(), Some("#F56C6C"));
        assert!(d.cancel_color.is_none(), "未声明的那颗仍走主题，不能被缺省覆盖成自定义色");

        // 零回归：一个都不写 ⇒ 文案/宽度/字号逐字等于改造前
        let comps2 = parse_layout(r#"Dialog { title: "提示" width: 400px height: 300px }"#);
        let layouts2 = huiyu_gui_ui::tree::locate::locate(&comps2);
        let ptr2 = crate::component::widget::widget_trait::create_widget(&comps2[0], &layouts2[0], 1.0).unwrap();
        let w2 = ptr2.lock().unwrap();
        let d2 = w2.as_any().downcast_ref::<Dialog>().unwrap();
        assert_eq!(d2.confirm_text, "确定");
        assert_eq!(d2.cancel_text, "取消");
        assert_eq!(d2.button_width, None);
        assert_eq!(d2.button_font_size, None);
    }

    /// 五处同步的第五处（同族口径）：演示页 `all_components.ui` 里那颗
    /// `show-buttons: true` 的对话框必须能被工厂解析出同一份自定义值——
    /// 文档、演示页、工厂任一处漂移即红，「框架支持但演示页看不到」不算交付。
    #[test]
    fn example_dialog_page_configures_builtin_buttons_through_the_factory() {
        use crate::component::widget::dialog::Dialog;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../huiyu-gui-example/assets/ui/ac/all_components.ui"
        );
        // 只构建 core 时示例目录可以缺席（裁剪打包场景），不必因此红。
        let Ok(src) = std::fs::read_to_string(path) else { return };
        // 演示页根是 VLayout，Dialog 是孙节点：`parse_layout` 只返回根列表，须自己下钻
        fn find_dialog(
            nodes: &[huiyu_gui_ui::tree::tokenizer::Component],
        ) -> Option<&huiyu_gui_ui::tree::tokenizer::Component> {
            for n in nodes {
                if n.tag == "Dialog" && n.attributes.contains_key("confirm-text") {
                    return Some(n);
                }
                if let Some(hit) = find_dialog(&n.children) {
                    return Some(hit);
                }
            }
            None
        }
        let comps = parse_layout(&src);
        let hit = find_dialog(&comps).expect("演示页应有一颗演示 confirm-text 的对话框");
        // `locate` 的入参口径是 `&Vec<Component>`（历史签名，本批不动它），故先把节点搬进 owned 向量
        let single = vec![hit.clone()];
        let layout = huiyu_gui_ui::tree::locate::locate(&single).remove(0);
        let ptr = crate::component::widget::widget_trait::create_widget(hit, &layout, 1.0).expect("应建出 Dialog");
        let w = ptr.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().unwrap();
        assert_eq!(d.confirm_text, "保存", "演示页写下的文案必须真的落进组件");
        assert_eq!(d.cancel_text, "关闭");
        assert_eq!(d.button_width, Some(88.0));
        assert_eq!(d.confirm_color.as_deref(), Some("#409eff"));
    }

    /// 按名定位 Dialog 后 show/hide/toggle 只作用于同名实例：验证 `find_dialog_id_by_name`
    /// + registry 的 show_dialog/hide_dialog/toggle_dialog 协同（按名开关的核心链路）。
    #[test]
    fn find_dialog_by_name_show_hide_toggle() {
        use crate::component::widget::dialog::Dialog;

        let mut da = Dialog::new(0.0, 0.0, 400.0, 300.0, "A");
        da.name = "dlg_a".to_string();
        let mut db = Dialog::new(0.0, 0.0, 400.0, 300.0, "B");
        db.name = "dlg_b".to_string();

        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(da) as Box<dyn Widget>)));
        reg.insert(2, Arc::new(Mutex::new(Box::new(db) as Box<dyn Widget>)));

        let visible = |reg: &WidgetRegistry, id: u64| {
            reg.widgets.get(&id).unwrap().lock().unwrap()
                .as_any().downcast_ref::<Dialog>().unwrap().is_visible
        };

        // 按名命中：dlg_b → id 2（而非第一个 dlg_a）
        assert_eq!(reg.find_dialog_id_by_name("dlg_b"), Some(2), "应按 name 命中对应实例");
        assert_eq!(reg.find_dialog_id_by_name("missing"), None, "不存在的 name 应返回 None");

        // 只显示 dlg_b：A 保持隐藏
        reg.show_dialog(2);
        assert!(!visible(&reg, 1), "未指定的 dlg_a 不应被打开");
        assert!(visible(&reg, 2), "dlg_b 应已显示");

        // toggle：可见 → 隐藏
        reg.toggle_dialog(2);
        assert!(!visible(&reg, 2), "toggle 后 dlg_b 应隐藏");
        // 再 toggle：隐藏 → 显示
        reg.toggle_dialog(2);
        assert!(visible(&reg, 2), "再次 toggle 后 dlg_b 应显示");

        // hide：显式关闭
        reg.hide_dialog(2);
        assert!(!visible(&reg, 2), "hide_dialog 后 dlg_b 应隐藏");
    }

    /// 整树重建会 `clear()` 注册表并按 DSL 重建树，而 Dialog 的「此刻是否开着 +
    /// 拖拽后坐标」是**纯运行期态、不在 DSL 里** ⇒ 必须经浮层宿主统一钩子
    /// （`runtime_state_snapshot` 采集 → `apply_runtime_states` 回注 + 重注册 Overlay），否则正显示的弹框会
    /// **不经任何关闭路径**从画面上消失（既不派发 `@close`、不写 `close_reason`，业务侧一行日志都看不到）。
    /// 本测钉住四条口径：
    /// ① 抓取**不按 name 过滤**（无名实例同样存活，这是与旧 SpeedDial 手写对的差异点）；
    /// ② 回注要把运行期的显隐**与坐标**双双矫正回来，并**重注册 Overlay**（只改 `is_visible` 而条目不在，
    /// 依然画不出来——本案的业务表现正是「条目随注册表一起没了」）；
    /// ③ 反方向同样成立：DSL 声明 `visible: true` 但运行期已被业务关掉的，回注后必须仍是关的，
    /// 否则已关的弹框会在下一次 resize / 最大化 / 热重载后复活；
    /// ④ 幂等：同一份态重复回注不改变结果（一次交互可能连撞多轮重建）。
    #[test]
    fn dialog_states_survive_full_tree_rebuild() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::widget_trait::OverlayHostState;

        // DSL 建件器：dsl_visible / x 即「重建输入树里声明的那份值」，运行期改动在此之外
        let mk = |name: &str, dsl_visible: bool, x: f32| -> Box<dyn Widget> {
            let mut d = Dialog::new(x, 120.0, 720.0, 680.0, name);
            d.name = name.to_string();
            d.is_visible = dsl_visible;
            Box::new(d) as Box<dyn Widget>
        };
        let vis_of = |reg: &WidgetRegistry, id: u64| -> (bool, f32) {
            let w = reg.widgets.get(&id).unwrap().lock().unwrap();
            let d = w.as_any().downcast_ref::<Dialog>().unwrap();
            (d.is_visible, d.x)
        };
        let has_overlay = |reg: &WidgetRegistry, id: u64| -> bool {
            reg.overlay_entries.iter().any(|e| e.source_id == id)
        };
        let empty_bound: HashMap<u64, Vec<String>> = HashMap::new();

        // ===== 重建前：1 号运行期打开并拖离 DSL 位，3 号无名也打开，2 号把 DSL 声明可见的关掉 =====
        let mut before = WidgetRegistry::new();
        before.insert(1, Arc::new(Mutex::new(mk("collect_dialog", false, 120.0))));
        before.insert(2, Arc::new(Mutex::new(mk("send_dialog", true, 300.0))));
        before.insert(3, Arc::new(Mutex::new(mk("", false, 80.0))));
        before.show_dialog(1);
        before.show_dialog(3);
        {
            let mut w = before.widgets.get(&1).unwrap().lock().unwrap();
            if let Some(d) = w.as_any_mut().downcast_mut::<Dialog>() {
                d.x = 512.0; // 标题栏拖拽后的运行期位置
                d.user_dragged = true;
            }
        }
        before.hide_dialog(2);

        let captured = before.collect_runtime_states(&empty_bound);
        assert_eq!(captured.len(), 3, "三个 Dialog 实例都要被抓出：不按 name 过滤，无名实例不能漏");
        let host_of = |entries: &[(u64, RuntimeState)], id: u64| -> Option<OverlayHostState> {
            entries.iter().find(|(wid, _)| *wid == id).and_then(|(_, st)| st.downcast_ref::<OverlayHostState>().copied())
        };
        let h1 = host_of(&captured, 1).expect("Dialog 1 应自述浮层宿主态");
        assert!(h1.is_visible && (h1.x - 512.0).abs() < 0.01, "运行期开着的框须带**拖拽后**的坐标，而非 DSL 声明位");
        assert_eq!(h1.kind, "Dialog");
        let h2 = host_of(&captured, 2).expect("Dialog 2 应自述浮层宿主态");
        assert!(!h2.is_visible, "运行期已关的框须记为不可见：反方向也要回注");

        // ===== 重建：全新注册表 + 全新实例（一律落回 DSL 初值，Overlay 自然也不在）=====
        let mut after = WidgetRegistry::new();
        after.insert(1, Arc::new(Mutex::new(mk("collect_dialog", false, 120.0))));
        after.insert(2, Arc::new(Mutex::new(mk("send_dialog", true, 300.0))));
        after.insert(3, Arc::new(Mutex::new(mk("", false, 80.0))));
        assert_eq!(vis_of(&after, 1), (false, 120.0), "前置：新实例应停在 DSL 初态");
        assert!(!has_overlay(&after, 1), "前置：新实例按 DSL 建出时不该有浮层条目");

        after.apply_runtime_states(captured);

        assert_eq!(vis_of(&after, 1), (true, 512.0), "正显示的弹框必须带着运行期位置回来");
        assert!(has_overlay(&after, 1), "回注必须重注册 Overlay，否则条目不在仍画不出来");
        assert!(vis_of(&after, 3).0, "无名 Dialog 同样要跨重建存活");
        assert!(has_overlay(&after, 3), "无名实例的 Overlay 也要回来");
        assert!(!vis_of(&after, 2).0, "DSL 声明可见但运行期已关的，回注后必须仍是关的");
        assert!(!has_overlay(&after, 2), "已关实例不得留下浮层条目，否则下次重建后复活");

        // ===== 幂等：连撞多轮重建不得改变结果 =====
        let count = {
            let again = after.collect_runtime_states(&empty_bound);
            let n = again.len();
            after.apply_runtime_states(again);
            n
        };
        assert_eq!(count, 3, "回注后再抓取条数不变");
        assert_eq!(vis_of(&after, 1), (true, 512.0), "重复回注须幂等");
        assert!(has_overlay(&after, 1), "幂等回注不应把 Overlay 弄丢");
    }

    /// 弹框缺省居中：未拖拽的旧坐标不得经整树重建回注覆盖新布局算出的居中坐标；
    /// 用户真拖过的才回注旧坐标（保住拖拽结果）。
    #[test]
    fn dialog_restore_position_only_when_user_dragged() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::widget_trait::OverlayHostState;

        let mut before = WidgetRegistry::new();
        let mut d = Dialog::new(760.0, 400.0, 400.0, 280.0, "center_dialog");
        d.is_visible = true;
        before.insert(1, Arc::new(Mutex::new(Box::new(d) as Box<dyn Widget>)));
        let captured = before.collect_runtime_states(&HashMap::new());

        // 重建后的新实例按正确窗口尺寸居中到 (568, 308.5)，但没有用户拖拽标记
        let mut after = WidgetRegistry::new();
        let mut fresh = Dialog::new(568.0, 308.5, 400.0, 280.0, "center_dialog");
        fresh.is_visible = false;
        after.insert(1, Arc::new(Mutex::new(Box::new(fresh) as Box<dyn Widget>)));
        after.apply_runtime_states(captured);
        {
            let w = after.widgets.get(&1).unwrap().lock().unwrap();
            let d = w.as_any().downcast_ref::<Dialog>().unwrap();
            assert_eq!((d.x, d.y), (568.0, 308.5), "未拖拽的弹框须保留新布局居中坐标");
            assert!(d.is_visible, "显隐仍须回注");
        }

        // 显式带 dragged=true 的旧坐标仍应还原（保住用户拖拽）
        let mut after2 = WidgetRegistry::new();
        let mut fresh2 = Dialog::new(568.0, 308.5, 400.0, 280.0, "center_dialog");
        fresh2.is_visible = false;
        after2.insert(1, Arc::new(Mutex::new(Box::new(fresh2) as Box<dyn Widget>)));
        after2.apply_runtime_states(vec![(1, Box::new(OverlayHostState {
            kind: "Dialog", is_visible: true, x: 512.0, y: 222.0, dragged: true,
        }) as RuntimeState)]);
        let w = after2.widgets.get(&1).unwrap().lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().unwrap();
        assert_eq!((d.x, d.y), (512.0, 222.0), "用户拖过的弹框须保住拖拽位");
    }

    /// `{{visible}}` 绑定已声明（bound_attrs 含 `visible`）时，
    /// 浮层宿主**不认领**显隐进快照——显隐归模型所有，回注前的绑定重放会矫正；快照再回写
    /// 会拿重建前的旧值盖掉模型刚推下来的新值（同款判据）。无名/未绑定的宿主照常认领。
    #[test]
    fn overlay_host_skips_snapshot_when_visible_bound() {
        use crate::component::widget::dialog::Dialog;

        let mut reg = WidgetRegistry::new();
        let mut d = Dialog::new(100.0, 100.0, 400.0, 300.0, "bound_dialog");
        d.is_visible = true;
        reg.insert(9, Arc::new(Mutex::new(Box::new(d) as Box<dyn Widget>)));

        let no_bound = reg.collect_runtime_states(&HashMap::new());
        assert!(no_bound.iter().any(|(id, _)| *id == 9), "未绑定时宿主应认领快照");

        let mut bound: HashMap<u64, Vec<String>> = HashMap::new();
        bound.insert(9, vec!["visible".to_string()]);
        let with_bound = reg.collect_runtime_states(&bound);
        assert!(!with_bound.iter().any(|(id, _)| *id == 9), "visible 已绑定的宿主不得认领快照");
    }

    /// `{{visible}}` 绑定重放（`set_widget_attr`）对 Dialog 必须是
    /// **真口径**——true 时注册 Overlay（此前只认 FloatLayout/SpeedDial，Dialog 写了既不注册
    /// 也不注销），false 时注销；重放同值（状态未跃变）不得重复动作。
    #[test]
    fn dialog_visible_binding_registers_overlay() {
        use crate::component::widget::dialog::Dialog;

        let mut reg = WidgetRegistry::new();
        reg.insert(7, Arc::new(Mutex::new(Box::new(Dialog::new(10.0, 20.0, 400.0, 300.0, "d")) as Box<dyn Widget>)));
        let has_overlay = |reg: &WidgetRegistry| reg.overlay_entries.iter().any(|e| e.source_id == 7);
        let vis_of = |reg: &WidgetRegistry| -> bool {
            let w = reg.widgets.get(&7).unwrap().lock().unwrap();
            w.as_any().downcast_ref::<Dialog>().unwrap().is_visible
        };

        assert!(!vis_of(&reg) && !has_overlay(&reg), "前置：DSL 初态关闭、无条目");
        reg.set_widget_attr(7, "visible", "true");
        assert!(vis_of(&reg), "visible=true 应置 Dialog 可见");
        assert!(has_overlay(&reg), "visible=true 必须注册 Overlay（假口径钉子）");

        // 绑定重放会整体重放一遍：同值不跃变，不得重复 show
        reg.set_widget_attr(7, "visible", "true");
        assert_eq!(reg.overlay_entries.iter().filter(|e| e.source_id == 7).count(), 1, "同值重放不得重复注册");

        reg.set_widget_attr(7, "visible", "false");
        assert!(!vis_of(&reg), "visible=false 应置 Dialog 隐藏");
        assert!(!has_overlay(&reg), "visible=false 必须注销 Overlay");
    }

    /// 生命周期·切页：Tab 的明细覆盖**全部页**（[`TabControl::page_search_order`]），
    /// 故切页并不会让「旧页的 id」失效——两页都会建件且都可寻址。真正变化的是
    /// **同 id 多页时的命中优先级**：切到哪页就命中哪页的实例。本测用两页共享同一
    /// `id: "tpl_label"` 钉住这一口径（切页前命中页 A、切页后命中页 B）。
    #[test]
    fn with_widget_by_id_follows_active_tab_page() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String("tpl_label".to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5170, "页A正文"));
        tab.add_page_with_template("B", mk_label(5171, "页B正文"));
        // 第三页用不冲突的 id，用来验证「非当前页也可寻址」这条契约
        let mut c = Component::new("Label".to_string());
        c.id = 5172;
        c.attributes
            .insert("id".to_string(), AttrValue::String("page_c_only".to_string()));
        c.attributes
            .insert("text".to_string(), AttrValue::String("页C正文".to_string()));
        tab.add_page_with_template("C", c);
        let mut reg = WidgetRegistry::new();
        reg.insert(6, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        // 默认选中页 0：同 id 先命中页 A 的实例
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("tpl_label", |l| text = l.text.clone()),
            "切页前应能按 id 命中当前页 A 的子件"
        );
        assert_eq!(text, "页A正文", "同 id 多页时应优先命中可见页（页 A）");
        assert!(
            reg.with_widget_by_id::<Label, _>("page_c_only", |_| {}),
            "非当前页（页 C）的子件也应可寻址"
        );

        // 切到页 B
        if let Some(ptr) = reg.widgets.get(&6).cloned()
            && let Ok(mut w) = ptr.lock()
                && let Some(t) = w.as_any_mut().downcast_mut::<TabControl>() {
                    t.select_page(1);
                }

        // 切页后：同一 id 改为命中页 B 的实例（旧页 A 实例不再被选中）
        let mut text_after = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("tpl_label", |l| text_after = l.text.clone()),
            "切页后应能按 id 命中新当前页 B 的子件"
        );
        assert_eq!(text_after, "页B正文", "切页后同 id 应改命中新可见页（页 B）");

        // 关键：切页**不会**销毁其它页的子件，故页 C 的唯一 id 依然命中
        let mut text_c = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_c_only", |l| text_c = l.text.clone()),
            "切页后被切走的页 C 仍可寻址（明细覆盖全部页）"
        );
        assert_eq!(text_c, "页C正文");
        assert!(reg.needs_full_render, "页内件命中后应请求整帧重绘");
    }

    /// 生命周期·销毁：真正让页内 id 失效的是**页被移除**（`detach_page` 把 `TabPage`
    /// 连同其 `content_dsl_ids` 明细一起 drop），而非切页。移除后旧 id 不再命中，
    /// 其余页的 id 不受影响。
    #[test]
    fn with_widget_by_id_forgets_page_children_after_page_detached() {
        use crate::component::widget::label::Label;
        use crate::component::widget::tab::TabControl;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", mk_label(5172, "page_a", "页A正文"));
        tab.add_page_with_template("B", mk_label(5173, "page_b", "页B正文"));
        let mut reg = WidgetRegistry::new();
        reg.insert(7, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        assert!(reg.with_widget_by_id::<Label, _>("page_a", |_| {}), "移除前页 A 子件应命中");
        assert!(reg.with_widget_by_id::<Label, _>("page_b", |_| {}), "移除前页 B 子件应命中");

        // 移除页 A（拆出为独立窗的数据入口）：页对象 drop，明细随之删除
        if let Some(ptr) = reg.widgets.get(&7).cloned()
            && let Ok(mut w) = ptr.lock()
                && let Some(t) = w.as_any_mut().downcast_mut::<TabControl>() {
                    t.detach_page(0);
                }

        assert!(
            !reg.with_widget_by_id::<Label, _>("page_a", |_| panic!("已移除页的 id 不应再命中")),
            "页被移除后旧 id 应失效"
        );
        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("page_b", |l| text = l.text.clone()),
            "其余页的 id 不应受移除影响"
        );
        assert_eq!(text, "页B正文");
    }

    /// 生命周期·换内容：ScrollView 换内容模板（`set_content_template`）会清空子件缓存，
    /// 明细随之清空——旧 id 失效、新 id 命中。内容在脏区体系内，命中后只需标脏宿主。
    #[test]
    fn with_widget_by_id_forgets_content_child_after_scrollview_rebuild() {
        use crate::component::widget::label::Label;
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(mk_label(5174, "content_old", "旧内容")));
        let mut reg = WidgetRegistry::new();
        reg.insert(8, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("content_old", |l| text = l.text.clone()),
            "换内容前旧 id 应命中"
        );
        assert_eq!(text, "旧内容");

        // 换内容模板：cached_widgets 被清空，旧明细一并失效
        if let Some(ptr) = reg.widgets.get(&8).cloned()
            && let Ok(mut w) = ptr.lock()
                && let Some(s) = w.as_any_mut().downcast_mut::<ScrollView>() {
                    s.set_content_template(Some(mk_label(5175, "content_new", "新内容")));
                }

        assert!(
            !reg.with_widget_by_id::<Label, _>("content_old", |_| panic!("旧内容 id 不应再命中")),
            "换内容后旧 id 应失效"
        );
        let mut text_new = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("content_new", |l| text_new = l.text.clone()),
            "换内容后新 id 应可命中"
        );
        assert_eq!(text_new, "新内容");
        assert!(!reg.needs_full_render, "内容在脏区体系内，无需整帧重绘");
    }

    /// 生命周期·重建面板：Splitter 重建子件（`build_children`）会先清空
    /// `children`/`containers`，明细随之清空——旧 id 失效、新 id 命中。
    #[test]
    fn with_widget_by_id_forgets_panel_child_after_splitter_rebuild() {
        use crate::component::widget::label::Label;
        use crate::component::widget::splitter::Splitter;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mk_label = |cid: u64, dsl: &str, text: &str| {
            let mut c = Component::new("Label".to_string());
            c.id = cid;
            c.attributes.insert("id".to_string(), AttrValue::String(dsl.to_string()));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        };

        let mut sp = Splitter::new(0.0, 0.0, 600.0, 400.0);
        sp.build_children(&[mk_label(5176, "panel_old", "旧面板")]);
        let mut reg = WidgetRegistry::new();
        reg.insert(9, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        let mut text = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_old", |l| text = l.text.clone()),
            "重建前旧 id 应命中"
        );
        assert_eq!(text, "旧面板");

        // 重建面板（旧子件被 drop）
        if let Some(ptr) = reg.widgets.get(&9).cloned()
            && let Ok(mut w) = ptr.lock()
                && let Some(s) = w.as_any_mut().downcast_mut::<Splitter>() {
                    s.build_children(&[mk_label(5177, "panel_new", "新面板")]);
                }

        assert!(
            !reg.with_widget_by_id::<Label, _>("panel_old", |_| panic!("旧面板 id 不应再命中")),
            "重建后旧 id 应失效"
        );
        let mut text_new = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("panel_new", |l| text_new = l.text.clone()),
            "重建后新 id 应可命中"
        );
        assert_eq!(text_new, "新面板");
    }
}
///  A2 拖拽总线集成单测：验证 `WidgetRegistry` 驱动 `DragCoordinator` 的跨组件落点命中
/// 与事件路由（DragStart/End → 源，DragOver/Drop → 落点），以及无 draggable 源时的零回归。
#[cfg(test)]
mod dnd_bus_tests {
    use super::*;
    use crate::component::widget::label::Label;

    /// 在注册表中放置一个可控矩形的 Label（供拖拽源/落点命中）。
    fn place(reg: &mut WidgetRegistry, id: u64, x: f32, y: f32, w: f32, h: f32) {
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(x, y, ""));
        boxed.set_size(w, h);
        reg.insert(id, Arc::new(Mutex::new(boxed)));
    }

    #[test]
    fn cross_target_drag_dispatches_over_and_drop_to_target() {
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0); // 源矩形
        place(&mut reg, 2, 200.0, 0.0, 80.0, 80.0); // 落点矩形
        reg.set_drag_caps(1, true, false); // id1 可拖拽源
        reg.set_drag_caps(2, false, true); // id2 放置落点

        // 按下源中心 → 进入待拖
        reg.drag_begin_at(25.0, 25.0);
        assert_eq!(reg.drag_source(), Some(1));
        // 阈值内微动不起拖
        assert!(reg.drag_move_events(27.0, 25.0).is_empty());
        // 越阈值移到落点上方 → DragStart（路由到源）
        let evs = reg.drag_move_events(230.0, 20.0);
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        assert_eq!(evs[0].widget_id, 1);
        // 继续在落点上移动 → DragOver 路由到落点 id2
        let evs = reg.drag_move_events(240.0, 30.0);
        assert_eq!(evs[0].event_type, EventType::DragOver);
        assert_eq!(evs[0].widget_id, 2);
        // 落点上释放 → Drop 路由到落点 id2
        let evs = reg.drag_release_events(240.0, 30.0);
        assert_eq!(evs[0].event_type, EventType::Drop);
        assert_eq!(evs[0].widget_id, 2);
        assert_eq!(reg.drag_source(), None);
    }

    #[test]
    fn drag_release_off_target_emits_dragend_to_source() {
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0);
        reg.set_drag_caps(1, true, false);
        reg.drag_begin_at(25.0, 25.0);
        let evs = reg.drag_move_events(300.0, 300.0);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        // 空白处释放 → DragEnd 路由到源 id1
        let evs = reg.drag_release_events(300.0, 300.0);
        assert_eq!(evs[0].event_type, EventType::DragEnd);
        assert_eq!(evs[0].widget_id, 1);
    }

    #[test]
    fn no_draggable_source_keeps_bus_idle() {
        // 零回归保证：未声明 draggable 的组件，按下不进入拖拽，后续移动不产生任何 DnD 事件
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 5, 0.0, 0.0, 50.0, 50.0);
        reg.drag_begin_at(25.0, 25.0);
        assert!(reg.drag_move_events(300.0, 300.0).is_empty());
        assert!(reg.drag_release_events(300.0, 300.0).is_empty());
    }

    #[test]
    fn runtime_draggable_attr_flips_cap() {
        // A3 运行期双路径：draggable/drop-target 经 set_widget_attr 拦截写入能力位，无需组件识别该属性
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0);
        place(&mut reg, 2, 200.0, 0.0, 80.0, 80.0);
        reg.set_widget_attr(1, "draggable", "true");
        reg.set_widget_attr(2, "drop-target", "true");
        reg.drag_begin_at(25.0, 25.0);
        assert_eq!(reg.drag_source(), Some(1));
        let evs = reg.drag_move_events(240.0, 40.0);
        assert_eq!(evs[0].event_type, EventType::DragStart);
        assert_eq!(reg.drag_target(), Some(2));
    }

    /// A3 行级协议端到端：List 既是行级拖拽源（DragStart 携源行索引）又是行级落点
    /// （DragOver/Drop 携插入索引，覆盖为落点位置）。
    #[test]
    fn list_row_drag_carries_source_and_target_item_index() {
        use crate::component::widget::list::List;
        let mut reg = WidgetRegistry::new();
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec![
            "A".to_string(),
            "B".to_string(),
            "C".to_string(),
            "D".to_string(),
        ]);
        list.item_height = 25.0;
        let id = 10u64;
        reg.insert(id, Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)));
        reg.set_drag_caps(id, true, true); // 既是源又是落点

        // 按下第二行中心（y=37 → 行1）
        reg.drag_begin_at(50.0, 37.0);
        assert_eq!(reg.drag_source(), Some(id));
        // 越阈值移到行2（y=62）→ DragStart，widget_id=源，item_index=源行 1
        let evs = reg.drag_move_events(50.0, 62.0);
        let start = evs.iter().find(|e| e.event_type == EventType::DragStart).expect("dragstart");
        assert_eq!(start.widget_id, id);
        assert_eq!(start.item_index, Some(1));
        // 继续同点移动 → Active，DragOver 路由到落点，item_index 覆盖为插入位 2
        let evs = reg.drag_move_events(50.0, 62.0);
        let over = evs.iter().find(|e| e.event_type == EventType::DragOver).expect("dragover");
        assert_eq!(over.widget_id, id);
        assert_eq!(over.item_index, Some(2));
        // 行2 处释放 → Drop 路由到落点，插入位 2
        let evs = reg.drag_release_events(50.0, 62.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, id);
        assert_eq!(drop.item_index, Some(2));
        assert_eq!(reg.drag_source(), None);
    }

    /// 行级几何直接校验：drop_index_at 夹到 0..=count，drag_insert_rect 与绘制几何一致，
    /// drag_edge_scroll 仅下边缘（内容溢出时）步进。
    #[test]
    fn list_insert_geometry_and_edge_scroll() {
        use crate::component::widget::list::List;
        let mut list = List::new(0.0, 100.0, 100.0, 100.0);
        list.item_height = 25.0;
        list.set_item_count(8); // 总高 200 > 100 → 溢出，可向下自动滚动

        // 插入位 2 的指示线 y = 100 + 2*25 - 1 = 149
        let (_x, y, w, h) = list.drag_insert_rect(2).expect("insert rect");
        assert_eq!(y, 149.0);
        assert_eq!(w, 100.0);
        assert_eq!(h, 2.0);
        // 命中 (50, 162.5) → 相对行 2.5 → floor 2
        assert_eq!(list.drop_index_at(50.0, 162.5), Some(2));
        // 越出 List 矩形（上/下）→ 非落点，返回 None
        assert_eq!(list.drop_index_at(50.0, 50.0), None);
        assert_eq!(list.drop_index_at(50.0, 999.0), None);
        // 下边缘（y=199）→ 步进 item_height
        assert!(list.drag_edge_scroll(50.0, 199.0));
        assert_eq!(list.scroll_offset, 25.0);
        // 上边缘（y=101）→ 向上步进回到顶部
        assert!(list.drag_edge_scroll(50.0, 101.0));
        assert_eq!(list.scroll_offset, 0.0);
        // 已在顶部再按上边缘 → 不再滚（返回 false）
        assert!(!list.drag_edge_scroll(50.0, 101.0));
        assert_eq!(list.scroll_offset, 0.0);
    }

    ///  场景镜像（设计器组件箱 → 画布预览落点）的行数据载体：
    /// 走 `FieldGettable` blanket impl 进 `List.data`，与 designer 侧 `PaletteItem` 同形。
    #[derive(Clone)]
    struct PaletteLike {
        value: String,
        tag: String,
    }

    impl crate::component::widget::list::FieldGettable for PaletteLike {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "value" => Some(huiyu_gui_common::Value::String(self.value.clone())),
                "tag" => Some(huiyu_gui_common::Value::String(self.tag.clone())),
                _ => None,
            }
        }
    }

    ///  端到端：List 行（源，仅 `draggable`）拖到**另一个**声明 `drop-target` 的组件
    /// （如 `preview_slot`）→ `Drop` 路由到落点、携源行索引与**可 downcast 回原结构体**的载荷；
    /// 因源≠落点，框架不自动接管（不入模型回写队、不触发文字插入），全权交应用侧 `@drop`。
    #[test]
    fn list_row_to_foreign_target_carries_struct_payload_without_takeover() {
        use crate::component::widget::list::List;
        let mut reg = WidgetRegistry::new();
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec![
            PaletteLike { value: "按钮 Button".to_string(), tag: "Button".to_string() },
            PaletteLike { value: "标签 Label".to_string(), tag: "Label".to_string() },
        ]);
        list.item_height = 25.0;
        reg.insert(10, Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)));
        reg.set_drag_caps(10, true, false); // 源：只声明 draggable（与设计器组件箱一致）
        place(&mut reg, 20, 300.0, 0.0, 160.0, 200.0); // 外部落点（如 preview_slot）
        reg.set_drag_caps(20, false, true);

        reg.drag_begin_at(50.0, 37.0); // 行 1「标签 Label」
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(320.0, 40.0);
        let evs = reg.drag_release_events(320.0, 40.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        // 路由到落点，而非源
        assert_eq!(drop.widget_id, 20);
        assert_eq!(drop.source_index, Some(1));
        assert_eq!(drop.item_data.as_deref(), Some("标签 Label"));
        let payload = drop
            .item_data_any
            .as_ref()
            .and_then(|a| a.downcast_ref::<PaletteLike>())
            .expect("载荷可 downcast 回行结构体");
        assert_eq!(payload.tag, "Label");
        // 未同源接管：无模型回写队；落点非文本组件也不会被插入文字
        assert!(reg.take_dnd_reorder().is_none());
        // 源 List 自身数据不受影响（跨组件放置是「复制」语义，是否删源由应用侧决定）
        let src = reg.get(10).unwrap();
        let guard = src.lock().unwrap();
        let texts = (0..2)
            .map(|i| guard.hit_drag_item(50.0, 12.5 + i as f32 * 25.0).map(|(_, t, _)| t))
            .collect::<Vec<_>>();
        assert_eq!(texts, vec![Some("按钮 Button".to_string()), Some("标签 Label".to_string())]);
    }

    // =====  常驻层把手：拖它排出「改停靠位 / 改条带厚度」请求，并由框架落地改表 =====

    /// 拖 rail 上的把手（仅声明 `layer-dock`，不再写 `draggable`）到窗口另一侧松手：
    /// 总线排出带释放点的 [`LayerDragRequest`]，app 侧入口 [`super::persistent_layer::apply_layer_drag`]
    /// 据该点就近定边→ 该常驻层换到右边停靠（厚度沿用现值）。
    #[test]
    fn layer_handle_drag_queues_move_request_and_reanchors_layer() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-move";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));

        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0); // rail 条带上的把手
        reg.set_layer_handle(1, name, LayerHandleMode::Move);

        // 登记把手自带可拖位：无需再重复声明 draggable
        reg.drag_begin_at(10.0, 100.0);
        assert_eq!(reg.drag_source(), Some(1));
        // 阈值内微动不起拖，也就排不出改锚请求
        assert!(reg.drag_move_events(12.0, 102.0).is_empty());
        let _ = reg.drag_move_events(700.0, 300.0); // 越阈值 → Active
        assert!(reg.take_dnd_layer().is_none(), "拖拽中不应提前排出请求");

        let _ = reg.drag_release_events(700.0, 300.0);
        let req = reg.take_dnd_layer().expect("把手拖放收尾应排出请求");
        assert_eq!(req.ui_name, name);
        assert_eq!(req.mode, LayerHandleMode::Move);
        assert_eq!((req.x, req.y), (700.0, 300.0));

        // 落地：改全局停靠表（app 层拿到真窗口尺寸后干同样的事）
        assert!(pl::apply_layer_drag(&req, 800.0, 600.0));
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Right(48.0))));
    }

    /// 在把手上按下未起拖（普通点击）→ 不排出请求：rail 按钮的 @click 导航语义不被拖拽吃掉。
    #[test]
    fn plain_click_on_handle_queues_nothing() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-click";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0);
        reg.set_layer_handle(1, name, LayerHandleMode::Move);

        reg.drag_begin_at(10.0, 100.0);
        let _ = reg.drag_move_events(12.0, 102.0); // 未越阈值
        let _ = reg.drag_release_events(12.0, 102.0);
        assert!(reg.take_dnd_layer().is_none());
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Left(48.0))));
    }

    /// 运行期双路径（ReadMe §11.3）：`layer-strip` 经 `set_widget_attr` 拦截也能登记把手，
    /// 拖它松手排出 Resize 语义 → 只改条带厚度、不换停靠边。
    #[test]
    fn runtime_layer_strip_attr_registers_resize_handle_and_resizes_layer() {
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};
        let name = "ui/c3-handle-strip";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        let mut reg = WidgetRegistry::new();
        place(&mut reg, 1, 0.0, 0.0, 48.0, 600.0);
        reg.set_widget_attr(1, "layer-strip", name); // 运行期绑定路径

        reg.drag_begin_at(10.0, 100.0);
        assert_eq!(reg.drag_source(), Some(1));
        let _ = reg.drag_move_events(120.0, 100.0);
        let _ = reg.drag_release_events(120.0, 100.0);
        let req = reg.take_dnd_layer().expect("strip 把手应排出 Resize 请求");
        assert_eq!(req.mode, LayerHandleMode::Resize);

        assert!(pl::apply_layer_drag(&req, 800.0, 600.0));
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Left(120.0))), "只该改厚度不该换边");
    }
}
///  拖拽幽灵（跟随光标的缩略图）的总线级行为校验。
///
/// 拖拽影像曾被四道闸同时卡死，任一道回退都会退化成「什么都不知道」的静默失败，故逐条钉住：
/// ① 非行级 `draggable` 源也必须建出影像（框架兜底，不要求组件各自实现预览）；
/// ② 激活后才注册保留 Overlay 条目——它是渲染门走向 `render_overlays` 的唯一凭据（普通列表行
///    拖拽时画面上并无浮层，不注册则那条路径一次都不会执行）；
/// ③ 每次移动都要置 Overlay 脏/变更，否则该帧被早退守卫整帧吞掉；
/// ④ 该条目对输入完全透明（`click_fn` 恒 false、不算阻断浮层），否则光标压在幽灵自己身上会把
///    mousedrag 截走，落点高亮与 `@drop` 一起失效；
/// ⑤ 松手/取消必撤层，否则影像永驻画面。
#[cfg(test)]
mod drag_ghost_tests {
    use super::*;
    use crate::component::widget::label::Label;

    fn place(reg: &mut WidgetRegistry, id: u64, x: f32, y: f32, w: f32, h: f32) {
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(x, y, ""));
        boxed.set_size(w, h);
        reg.insert(id, Arc::new(Mutex::new(boxed)));
    }

    /// 装一个 800x600 窗口里的可拖 Label（非行级源，走框架兜底那条路）。
    fn registry_draggable_label() -> WidgetRegistry {
        let mut reg = WidgetRegistry::new();
        reg.set_window_size(800.0, 600.0);
        place(&mut reg, 1, 0.0, 0.0, 50.0, 50.0);
        reg.set_drag_caps(1, true, false);
        reg
    }

    fn ghost_entry(reg: &WidgetRegistry) -> Option<&OverlayEntry> {
        reg.overlay_entries.iter().find(|e| is_drag_ghost_overlay(e.source_id))
    }

    /// ① + ②：起拖（Pending）不建层，越过阈值才建——Pending 期什么都不画，占着 Overlay 分支只会白丢增量渲染。
    #[test]
    fn non_row_source_gets_ghost_and_overlay_only_after_activation() {
        let mut reg = registry_draggable_label();
        reg.drag_begin_at(25.0, 25.0);
        assert!(reg.drag_ghost.is_some(), "非行级 draggable 源起拖也应建影像（框架兜底，勿再置 None）");
        assert!(ghost_entry(&reg).is_none(), "未越过阈值不该注册拖拽层");

        let _ = reg.drag_move_events(60.0, 25.0);
        let entry = ghost_entry(&reg).expect("激活后应注册拖拽层以借 Overlay 渲染门");
        assert!(!is_decorative_overlay_bounds(entry.bounds), "拖拽层必须有真实面积，否则拿不到背景快照、擦不掉上一格影像");
        assert!(!(entry.click_fn)(25.0, 25.0), "拖拽层的命中判定须恒 false（它只是影像，不吃输入）");
    }

    /// ④：拖拽层不得被算作阻断浮层——唯一调用点在 app 侧鼠标移动路径，为真即本次拖拽断流。
    #[test]
    fn ghost_layer_never_blocks_input() {
        let mut reg = registry_draggable_label();
        reg.drag_begin_at(25.0, 25.0);
        let _ = reg.drag_move_events(60.0, 25.0);
        assert!(ghost_entry(&reg).is_some(), "前置条件：拖拽层已注册");
        assert!(!reg.has_blocking_overlay(), "拖拽层不得被判成阻断浮层");
    }

    /// ③：光标每动一格都要让本帧重画拖拽层，且影像跟到新高亮位置。
    #[test]
    fn ghost_follows_cursor_and_marks_overlay_dirty() {
        let mut reg = registry_draggable_label();
        reg.drag_begin_at(25.0, 25.0);
        let _ = reg.drag_move_events(60.0, 25.0);
        // 模拟上一帧已被渲染消费（两个脏标记都被清掉）
        reg.overlay_changed = false;
        reg.overlay_dirty = false;

        let _ = reg.drag_move_events(120.0, 90.0);
        assert!(reg.overlay_changed || reg.overlay_dirty, "移动后必须置 Overlay 变更/脏，否则该帧被早退守卫整帧吞掉");
        assert_eq!(reg.drag_ghost.as_ref().expect("幽灵应在").cursor, (120.0, 90.0));
    }

    /// ⑤：松手与取消都撤层（取消路径后续没有 release 来兜底）。
    #[test]
    fn ghost_layer_removed_on_release_and_cancel() {
        let mut reg = registry_draggable_label();
        reg.drag_begin_at(25.0, 25.0);
        let _ = reg.drag_move_events(60.0, 25.0);
        let _ = reg.drag_release_events(60.0, 25.0);
        assert!(ghost_entry(&reg).is_none(), "松手后拖拽层必须撤掉");
        assert!(reg.drag_ghost.is_none(), "松手后影像应清空");

        reg.drag_begin_at(25.0, 25.0);
        let _ = reg.drag_move_events(60.0, 25.0);
        assert!(ghost_entry(&reg).is_some(), "前置条件：二次起拖已激活");
        let _ = reg.drag_cancel_events();
        assert!(ghost_entry(&reg).is_none(), "取消后拖拽层必须撤掉（影像否则会永驻画面）");
    }

    /// 影像落位必须夹进窗口：旧的 `window_width_clamp` 恒返回 `f32::MAX/2.0`，右边界从未真正生效。
    #[test]
    fn ghost_rect_is_clamped_into_window() {
        let ghost = DragGhost { w: 200.0, h: 30.0, label: String::new(), cursor: (790.0, 585.0), snapshot: None };
        let (x, y, w, h) = ghost.rect(800.0, 600.0);
        assert!(x >= 0.0 && y >= 0.0 && x + w <= 800.0 && y + h <= 600.0, "贴右/下缘时应翻到光标左上，got ({x},{y},{w},{h})");
        // 窗口尺寸未知（0）时不夹取，只保证非负——不得因此把影像算成负尺寸。
        let (ux, uy, uw, uh) = ghost.rect(0.0, 0.0);
        assert!(uw > 0.0 && uh > 0.0 && ux >= 0.0 && uy >= 0.0);
    }
}
///  容器**内层子件**在拖拽总线里可寻址单测。
///
/// 示例页整段内容注入 `content_slot` ScrollView，其内层 List/Tree/Tab 不在主注册表顶层 map，
/// 历史上声明的 `draggable`/`drop-target` 既登记不上、也按 id 取不到（起不了拖、收不到落）。
/// 这里以「ScrollView 内容 = 一个 List」镜像该结构，锁住内层起拖、同源接管、外部落点派发
/// 与滚动偏移折算（含嵌套容器偏移累加）。
#[cfg(test)]
mod dnd_inner_tests {
    use super::*;
    use crate::component::widget::list::List;
    use crate::component::widget::scrollview::ScrollView;
    use huiyu_gui_ui::tree::tokenizer::Component as Cmp;

    /// 宿主 ScrollView 的注册表 id
    const SV: u64 = 1;
    /// 内层 List 的 component id（不在顶层 map，靠 `dnd_inner_find` 下钻取得）
    const INNER: u64 = 2;

    /// 装入「ScrollView(10,20,200x300) + 内容模板直接是 List(id=INNER)」的注册表。
    ///
    /// 内容模板取叶子 List（不走 VLayout 自然高度推算），其位置即容器原点 (10,20)、
    /// 尺寸为 (inner_width=190, 300)，故无需渲染也有确定几何；行高在寻址后补写。
    fn registry_inner_list() -> WidgetRegistry {
        let mut scroll = ScrollView::new(10.0, 20.0, 200.0, 300.0);
        let mut list = Cmp::new("List".to_string());
        list.id = INNER;
        scroll.set_content_template(Some(list));
        let mut reg = WidgetRegistry::new();
        reg.insert(SV, Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)));
        let ptr = reg
            .get_any(INNER)
            .expect("内层 List 应按 component id 寻址到")
            .0;
        {
            let mut w = ptr.lock().unwrap();
            let inner = w
                .as_any_mut()
                .downcast_mut::<List>()
                .expect("内层子件应为 List");
            inner.set_data(vec![
                "A".to_string(),
                "B".to_string(),
                "C".to_string(),
                "D".to_string(),
            ]);
            inner.item_height = 25.0;
        }
        reg
    }

    /// 逐行读回行文本（走公开行级协议，坐标为组件自身空间）。
    fn inner_rows(reg: &WidgetRegistry, top: f32) -> Vec<String> {
        let ptr = reg.get_any(INNER).expect("内层 List 应可寻址").0;
        let w = ptr.lock().unwrap();
        (0..4)
            .map(|i| {
                w.hit_drag_item(15.0, top + (i as f32 + 0.5) * 25.0)
                    .map(|(_, text, _)| text)
                    .unwrap_or_default()
            })
            .collect()
    }

    /// 内层 id 能被按 id 解析，且顶层/未知名各自折算量与未命中语义正确。
    #[test]
    fn inner_id_resolves_through_host_with_offset() {
        let reg = registry_inner_list();
        let (ptr, (dx, dy)) = reg.get_any(INNER).expect("内层子件应可寻址");
        assert_eq!((dx, dy), (0.0, 0.0), "未滚动时折算量应为 0");
        let (x, y) = ptr.lock().unwrap().get_position();
        assert_eq!((x, y), (10.0, 20.0), "内层叶子应落在容器原点");
        // 顶层组件折算量恒为 0；未注册 id 不命中（不得误命中内层）
        assert_eq!(reg.get_any(SV).unwrap().1, (0.0, 0.0));
        assert!(reg.get_any(999).is_none());
    }

    /// 端到端：内层 List 只声明 `draggable` 即得行级源 + 自身落点（同源默认落点位由
    /// `dnd_self_target_default` 补上），拖行换序由框架自动接管并入队模型回写。
    #[test]
    fn inner_list_source_takeover_reorders_and_queues_writeback() {
        let mut reg = registry_inner_list();
        reg.set_drag_caps(INNER, true, false); // 仅声明 draggable（镜像示例页写法）

        // 行 1（B）中心：内容空间 y=57.5（List 顶 20 + 1.5*25），未滚动即窗口同坐标
        reg.drag_begin_at(15.0, 57.5);
        assert_eq!(reg.drag_source(), Some(INNER), "起拖源应为内层 List 的 id");
        let evs = reg.drag_move_events(15.0, 112.5);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.widget_id, INNER);
        assert_eq!(start.item_index, Some(1));
        // 同点再动 → Active，DragOver 路由到内层落点并携插入位 3
        let evs = reg.drag_move_events(15.0, 112.5);
        let over = evs
            .iter()
            .find(|e| e.event_type == EventType::DragOver)
            .expect("dragover");
        assert_eq!(over.widget_id, INNER);
        assert_eq!(over.item_index, Some(3));

        let evs = reg.drag_release_events(15.0, 112.5);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, INNER);
        assert_eq!(drop.item_index, Some(3));
        assert_eq!(drop.source_index, Some(1));
        // 组件内已换新序，且重排结果入队供 app 层回写 View 模型
        assert_eq!(inner_rows(&reg, 20.0), vec!["A", "C", "B", "D"]);
        assert_eq!(reg.take_dnd_reorder(), Some((INNER, 1, 2)));
    }

    /// 偏移折算：宿主滚动 30px 后，同一行的窗口坐标上移 30px，起拖仍应命中该行
    /// （内层子件自身空间坐标 = 窗口坐标 + 滚动偏移，与 `drag_inner_hit` 同约定）。
    #[test]
    fn inner_hit_folds_host_scroll_offset() {
        let mut reg = registry_inner_list();
        {
            let sv = reg.get(SV).expect("宿主应在顶层 map");
            let mut w = sv.lock().unwrap();
            let scroll = w
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("宿主应为 ScrollView");
            scroll.scroll_offset = 30.0;
        }
        // 折算量随宿主滚动变化（几何/命中都经它回算）
        assert_eq!(reg.get_any(INNER).unwrap().1, (0.0, 30.0));
        reg.set_drag_caps(INNER, true, false);

        // 行 1 中心原为 57.5，滚动 30 后屏幕坐标 27.5
        reg.drag_begin_at(15.0, 27.5);
        assert_eq!(reg.drag_source(), Some(INNER));
        let evs = reg.drag_move_events(15.0, 27.5 + 6.0);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.item_index, Some(1), "屏幕坐标应按滚动偏移折算回内容空间");
    }

    /// 跨组件拖放到内层：源为顶层另一 List，落点是内层 List（只声明 `drop-target`）→
    /// `Drop` 路由到内层 id、携插入位；源≠落点故框架不接管（不入回写队、不改任何数据）。
    #[test]
    fn foreign_source_drops_on_inner_target_without_takeover() {
        let mut reg = registry_inner_list();
        let mut src = List::new(300.0, 0.0, 100.0, 100.0);
        src.set_data(vec!["X".to_string(), "Y".to_string(), "Z".to_string()]);
        src.item_height = 25.0;
        reg.insert(10, Arc::new(Mutex::new(Box::new(src) as Box<dyn Widget>)));
        reg.set_drag_caps(10, true, false);
        reg.set_drag_caps(INNER, false, true); // 内层只作落点

        reg.drag_begin_at(350.0, 37.0); // 源行 1「Y」
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(15.0, 57.5);
        let evs = reg.drag_release_events(15.0, 57.5);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, INNER, "应路由到内层落点 id");
        assert_eq!(drop.item_index, Some(1));
        assert_eq!(drop.source_index, Some(1));
        // 不接管：两侧数据都保持原样，也不入模型回写队
        assert!(reg.take_dnd_reorder().is_none());
        assert_eq!(inner_rows(&reg, 20.0), vec!["A", "B", "C", "D"]);
    }

    /// 嵌套容器（ScrollView 里再套 ScrollView）：偏移沿祖先链**累加**，孙件屏幕矩形
    /// = 孙件位置 − 内层偏移 − 外层偏移，起拖坐标按累加量折算。
    #[test]
    fn nested_container_offsets_accumulate() {
        const INNER_SV: u64 = 3;
        // 外层内容模板 = 内层 ScrollView(id=3)，内层内容 = List(id=INNER)
        let mut inner_sv = Cmp::new("ScrollView".to_string());
        inner_sv.id = INNER_SV;
        let mut list = Cmp::new("List".to_string());
        list.id = INNER;
        inner_sv.children.push(list);
        let mut scroll = ScrollView::new(10.0, 20.0, 200.0, 300.0);
        scroll.set_content_template(Some(inner_sv));

        let mut reg = WidgetRegistry::new();
        reg.insert(SV, Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)));
        let ptr = reg
            .get_any(INNER)
            .expect("嵌套两层仍应按 id 寻址到孙件")
            .0;
        {
            let mut w = ptr.lock().unwrap();
            let inner = w.as_any_mut().downcast_mut::<List>().expect("孙件应为 List");
            inner.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()]);
            inner.item_height = 25.0;
        }
        // 外层滚 100、内层滚 30 → 累加 130
        for (host_id, offset) in [(SV, 100.0), (INNER_SV, 30.0)] {
            let w = reg
                .get_any(host_id)
                .unwrap_or_else(|| panic!("容器 {host_id} 应可寻址"))
                .0;
            let mut g = w.lock().unwrap();
            let scroll = g
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("容器应为 ScrollView");
            scroll.scroll_offset = offset;
        }
        assert_eq!(reg.get_any(INNER).unwrap().1, (0.0, 130.0), "祖先链偏移应累加");

        reg.set_drag_caps(INNER, true, false);
        // 行 1 中心内容坐标 57.5 → 屏幕 57.5 - 130 = -72.5
        reg.drag_begin_at(15.0, -72.5);
        assert_eq!(reg.drag_source(), Some(INNER));
        let evs = reg.drag_move_events(15.0, -66.0);
        let start = evs
            .iter()
            .find(|e| e.event_type == EventType::DragStart)
            .expect("dragstart");
        assert_eq!(start.item_index, Some(1));
    }
}
///  框架自动接管同源行重排单测：List/Table/Tree 只声明 `draggable` 即得拖动换序，
/// 重排结果另存供 app 层回写 View 模型；无效放置（拖回自己槽位）与排序/过滤态不接管。
#[cfg(test)]
mod dnd_takeover_tests {
    use super::*;
    use crate::component::widget::list::List;
    use crate::component::widget::table::Table;
    use crate::component::widget::tree::{AnyTreeItemData, Tree, TreeItemData};

    /// 装入注册表并只登记**可拖拽源**位：同源默认落点位应由 `dnd_self_target_default` 自动补上。
    fn register(reg: &mut WidgetRegistry, id: u64, widget: Box<dyn Widget>) -> WidgetPtr {
        let ptr: WidgetPtr = Arc::new(Mutex::new(widget));
        reg.insert(id, ptr.clone());
        reg.set_drag_caps(id, true, false);
        ptr
    }

    /// 逐行读回行文本（走公开的行级协议 `hit_drag_item`，不依赖组件内部字段可见性）。
    fn row_texts(w: &dyn Widget, top: f32, row_h: f32, count: usize) -> Vec<String> {
        (0..count)
            .map(|i| {
                w.hit_drag_item(50.0, top + (i as f32 + 0.5) * row_h)
                    .map(|(_, text, _)| text)
                    .unwrap_or_default()
            })
            .collect()
    }

    fn list4() -> List {
        let mut list = List::new(0.0, 0.0, 100.0, 100.0);
        list.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()]);
        list.item_height = 25.0;
        list
    }

    /// 端到端：行 1（B）拖到行 3 上释放 → 组件内换序、Drop 仍派发、重排结果入队供回写模型。
    #[test]
    fn list_drag_reorders_and_queues_model_writeback() {
        let mut reg = WidgetRegistry::new();
        let ptr = register(&mut reg, 10, Box::new(list4()));

        // 行 1 中心 y=37 起拖；行 3 区域 y=87 释放（插入位 3 → 移除后新索引 2）
        reg.drag_begin_at(50.0, 37.0);
        assert_eq!(reg.drag_source(), Some(10));
        let _ = reg.drag_move_events(50.0, 87.0);
        let evs = reg.drag_release_events(50.0, 87.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop 仍应派发");
        assert_eq!(drop.widget_id, 10);
        assert_eq!(drop.item_index, Some(3));
        assert_eq!(drop.source_index, Some(1));

        assert_eq!(row_texts(&**ptr.lock().unwrap(), 0.0, 25.0, 4), vec!["A", "C", "B", "D"]);
        assert_eq!(reg.take_dnd_reorder(), Some((10, 1, 2)));
        assert_eq!(reg.take_dnd_reorder(), None, "回写需求取走即清，不得残留到下次拖拽");
    }

    /// 拖回自己槽位（插入位紧邻自身）不算重排：数据不动、不入队，Drop 事件照旧派发供应用侧处理。
    #[test]
    fn list_drag_back_to_own_slot_is_noop() {
        let mut reg = WidgetRegistry::new();
        let ptr = register(&mut reg, 11, Box::new(list4()));

        reg.drag_begin_at(50.0, 37.0);
        let _ = reg.drag_move_events(50.0, 62.0);
        let evs = reg.drag_release_events(50.0, 62.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop));

        assert_eq!(row_texts(&**ptr.lock().unwrap(), 0.0, 25.0, 4), vec!["A", "B", "C", "D"]);
        assert!(reg.take_dnd_reorder().is_none());
    }

    /// 零 DSL 能力位回归：`set_drag_caps(id, true, false)` 里的 `false` 只代表「DSL 未写 `drop-target`」，
    /// 同源重排类组件的自身落点位不得被回收——该位曾被 `set_drop_target(id, false)` 抹掉，
    /// 使「只写 `draggable: true`」的 List 既无拖拽预览也得不到落点（整个 B1/B2 零 DSL 能力失效）。
    #[test]
    fn undeclared_drop_target_keeps_self_target_bit() {
        let mut reg = WidgetRegistry::new();
        register(&mut reg, 13, Box::new(list4()));

        reg.drag_begin_at(50.0, 12.0);
        // 首次越阈只发 DragStart，继续移动才发 DragOver（协调器阶段语义）。
        let _ = reg.drag_move_events(50.0, 20.0);
        let evs = reg.drag_move_events(50.0, 62.0);
        let over = evs
            .iter()
            .find(|e| e.event_type == EventType::DragOver)
            .expect("自身落点应命中 DragOver");
        assert_eq!(over.widget_id, 13);
        assert_eq!(over.item_index, Some(2), "DragOver 携插入行索引");
    }

    ///  OS 文件拖放的注册表派发链（无头可验部分）：命中声明的放置落点即发 `@drop`，
    /// 携换行拼接的路径文本与 `Vec<String>` 快照（供回调 downcast）；光标处无落点则不发事件。
    #[test]
    fn os_file_drop_routes_to_declared_target() {
        let mut reg = WidgetRegistry::new();
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(list4())));
        reg.insert(14, ptr.clone());
        reg.set_drop_target(14, true);

        let evs = reg.handle_file_drop(50.0, 37.0, vec!["a.txt".to_string(), "b.txt".to_string()]);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("命中落点应发 @drop");
        assert_eq!(drop.widget_id, 14);
        assert_eq!(drop.item_data.as_deref(), Some("a.txt\nb.txt"));
        let files = drop
            .item_data_any
            .as_ref()
            .and_then(|a| a.downcast_ref::<Vec<String>>())
            .expect("路径列表应以 Vec<String> 快照携带");
        assert_eq!(files, &vec!["a.txt".to_string(), "b.txt".to_string()]);

        // 坐标未命中任何声明的落点：外部拖放无应用内源，不发 DragEnd 也不发 Drop
        assert!(reg.handle_file_drop(500.0, 500.0, vec!["c.txt".to_string()]).is_empty());
    }

    /// 选中项随被拖行位移，高亮不跟丢。
    #[test]
    fn list_reorder_moves_selection() {
        let mut list = list4();
        list.set_selected_index(1);
        let mut w: Box<dyn Widget> = Box::new(list);
        // 行 1 拖到末尾（插入位 4 → 新索引 3）：y=100 压在 List 下缘，`drop_index_at` 取到 item_count
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 100.0), DndAuto::Reordered { from: 1, to: 3 });
        let list = w.as_any().downcast_ref::<List>().unwrap();
        assert_eq!(list.get_selected_index(), Some(3));
        assert_eq!(list.get_item_display_value(3).as_deref(), Some("B"));
    }

    /// Table：行重排接管；排序激活时行序由排序列决定，不接管（交应用侧 `@drop`）。
    #[test]
    fn table_row_reorder_takes_over_and_respects_selection() {
        let mut table = Table::new(0.0, 0.0, 200.0, 120.0);
        table.header_height = 20.0;
        table.row_height = 25.0;
        table.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        table.selected_row = Some(1);
        let mut w: Box<dyn Widget> = Box::new(table);

        // 行 1（B）拖到表尾（插入位 3 → 新索引 2）
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 100.0), DndAuto::Reordered { from: 1, to: 2 });
        let texts = row_texts(&*w, 20.0, 25.0, 3);
        assert_eq!(texts, vec!["A", "C", "B"]);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.selected_row, Some(2), "选中行应跟到新的行位置");
    }

    /// Tree：只接管根层重排（模型 `Vec<T>` 与根列表一一对应），嵌套层放下不接管。
    #[test]
    fn tree_root_reorder_takes_over_and_nested_declines() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_row_height(25.0);
        tree.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        tree.restore_selected_path(&Some(vec![0]));
        let mut w: Box<dyn Widget> = Box::new(tree);

        // 根 0（行 0）拖到根 2 上（插入行 2 → 根层插入位 2 → 新索引 1）
        assert_eq!(w.dnd_auto_drop(Some(0), 50.0, 62.0), DndAuto::Reordered { from: 0, to: 1 });
        assert_eq!(row_texts(&*w, 0.0, 25.0, 3), vec!["B", "A", "C"]);
        let tree = w.as_any_mut().downcast_mut::<Tree>().unwrap();
        assert_eq!(tree.get_selected_path(), Some(&[1usize][..]), "选中路径首级索引随重排位移");
    }

    ///  Tree 嵌套行（非根层）现由框架就地搬运：拖 A1 到 B 中部（Into）→ 子树移入 B 下。
    /// 子树不是绑定行模型，故为 Restructured（仅重绘、不入模型回写队）。
    #[test]
    fn tree_nested_row_moves_into_target() {
        let mut tree = Tree::new(0.0, 0.0, 200.0, 120.0);
        tree.set_row_height(25.0);
        let child: Box<dyn TreeItemData> = Box::new("A1".to_string());
        let root_a = AnyTreeItemData::new_with_children(Box::new("A".to_string()), vec![child]);
        let roots: Vec<Box<dyn TreeItemData>> =
            vec![Box::new(root_a) as Box<dyn TreeItemData>, Box::new("B".to_string())];
        tree.set_data_from_items(roots);
        tree.expand_all();
        let mut w: Box<dyn Widget> = Box::new(tree);

        // 可见行：A=0、A1=1、B=2；源为行 1（路径 [0,0]）拖到行 2（B）中部 → Into。
        assert_eq!(w.dnd_auto_drop(Some(1), 50.0, 62.0), DndAuto::Restructured);
        // 搬运后 B 展开含 A1：可见行序 A / B / A1。
        assert_eq!(row_texts(&*w, 0.0, 25.0, 3), vec!["A", "B", "A1"]);
    }

    /// 移动映射本身：上下两向的中间区间整体位移，区间外不变。
    #[test]
    fn dnd_mapped_index_covers_both_directions() {
        // 下行：旧 1 → 新 3，中间 2、3 前移一格
        assert_eq!(dnd_mapped_index(1, 1, 3), 3);
        assert_eq!(dnd_mapped_index(2, 1, 3), 1);
        assert_eq!(dnd_mapped_index(3, 1, 3), 2);
        assert_eq!(dnd_mapped_index(0, 1, 3), 0);
        // 上行：旧 3 → 新 1，中间 1、2 后移一格
        assert_eq!(dnd_mapped_index(3, 3, 1), 1);
        assert_eq!(dnd_mapped_index(1, 3, 1), 2);
        assert_eq!(dnd_mapped_index(2, 3, 1), 3);
        assert_eq!(dnd_mapped_index(4, 3, 1), 4);
    }
}
///  焦点链收集与推进的**纯函数**单测（无头，覆盖判据「键盘可达性」的遍历骨架）。
/// 链顺序、tab-index 覆盖、不可聚焦/各状态过滤、`is_built` 过滤、hidden 子树截断，
/// 以及 `advance_focus` 前进/后退/环绕/脱链回退、文本件放行 Tab 的谓词。
#[cfg(test)]
mod focus_chain_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
    use std::collections::HashSet;

    /// 建一个带固定 id 的组件（id 直接给定，绕开原子计数器，便于断言链顺序）。
    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 给组件加布尔属性。
    fn battr(c: &mut Component, k: &str, v: bool) {
        c.attributes.insert(k.to_string(), AttrValue::Bool(v));
    }

    /// 给组件加 `tab-index`（数字属性）。
    fn tabindex(c: &mut Component, n: f32) {
        c.attributes.insert("tab-index".to_string(), AttrValue::Number(n, None));
    }

    /// 全部 id 都视为「已建件」。
    fn all_built() -> impl Fn(u64) -> bool {
        |_| true
    }

    #[test]
    fn mixed_container_collects_focusable_in_tree_order() {
        // 混合容器：4 可聚焦(Button/Input/CheckBox/Select) + 若干非白件(Label/Divider/Image/VLayout)，含嵌套。
        let mut root = comp("VLayout", 1);
        root.children.push(comp("Label", 2));
        root.children.push(comp("Button", 3));
        let mut grp = comp("VLayout", 4);
        grp.children.push(comp("Input", 5));
        grp.children.push(comp("Divider", 6));
        grp.children.push(comp("CheckBox", 7));
        root.children.push(grp);
        root.children.push(comp("Image", 8));
        root.children.push(comp("Select", 9));

        let chain = collect_focus_chain(std::slice::from_ref(&root), &all_built());
        // 前序遍历命中可聚焦件（root VLayout/Label/Divider/Image 均非白名单）：
        // 3(Button) → 5(Input) → 7(CheckBox) → 9(Select)
        assert_eq!(chain, vec![3, 5, 7, 9]);
    }

    #[test]
    fn tab_index_positive_groups_sort_first_ascending() {
        let a = comp("Button", 10);
        let b = comp("Button", 11);
        let mut c = comp("Button", 12);
        tabindex(&mut c, 2.0);
        let mut d = comp("Button", 13);
        tabindex(&mut d, 1.0);
        let comps = vec![a, b, c, d];
        let chain = collect_focus_chain(&comps, &all_built());
        // tab-index>0 组优先升序：13(1) → 12(2)；其余按树序：10 → 11
        assert_eq!(chain, vec![13, 12, 10, 11]);
    }

    #[test]
    fn non_whitelist_and_optout_and_states_are_excluded() {
        let mut hidden = comp("Button", 20);
        battr(&mut hidden, "hidden", true);
        let mut notvis = comp("Button", 21);
        battr(&mut notvis, "visible", false);
        let mut disabled = comp("Button", 22);
        battr(&mut disabled, "disabled", true);
        let mut unenabled = comp("Button", 23);
        battr(&mut unenabled, "enabled", false);
        let mut optout = comp("Button", 24);
        battr(&mut optout, "focusable", false);
        let good = comp("Button", 25);
        let label = comp("Label", 26); // 非白名单
        let comps = vec![hidden, notvis, disabled, unenabled, optout, good, label];
        let chain = collect_focus_chain(&comps, &all_built());
        assert_eq!(chain, vec![25]);
    }

    #[test]
    fn unbuilt_ids_are_skipped() {
        let a = comp("Button", 30);
        let b = comp("Button", 31);
        let built: HashSet<u64> = [30].into_iter().collect();
        let chain = collect_focus_chain(&[a, b], &|id| built.contains(&id));
        assert_eq!(chain, vec![30]);
    }

    #[test]
    fn hidden_prunes_whole_subtree() {
        let mut parent = comp("Button", 40);
        battr(&mut parent, "hidden", true);
        // 子件即使可聚焦、未 hidden，也随父整棵子树被截断（hidden 命中即 continue，不再下钻）。
        parent.children.push(comp("Input", 41));
        let sibling = comp("Select", 42);
        let comps = vec![parent, sibling];
        let chain = collect_focus_chain(&comps, &all_built());
        // 40 hidden → 连 41 一起不入链；42 正常
        assert_eq!(chain, vec![42]);
    }

    #[test]
    fn advance_focus_forward_backward_wrap_and_off_chain() {
        let chain = [100u64, 200, 300];
        // 前进
        assert_eq!(WidgetRegistry::advance_focus(&chain, None, true), Some(100));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(100), true), Some(200));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(300), true), Some(100));
        // 后退
        assert_eq!(WidgetRegistry::advance_focus(&chain, None, false), Some(300));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(100), false), Some(300));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(300), false), Some(200));
        // 当前 id 不在链上（已销毁/被过滤）⇒ forward 取链首、backward 取链尾
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(999), true), Some(100));
        assert_eq!(WidgetRegistry::advance_focus(&chain, Some(999), false), Some(300));
        // 空链
        assert_eq!(WidgetRegistry::advance_focus(&[], Some(1), true), None);
    }

    #[test]
    fn text_editor_predicate_gates_tab_release() {
        let mut reg = WidgetRegistry::new();
        let comps = vec![comp("Code", 50), comp("Button", 51), comp("TextArea", 52), comp("Input", 53)];
        reg.set_focus_source(&comps);

        reg.focused_id = Some(50); // Code → 合法吃 Tab 缩进
        assert!(reg.focused_is_text_editor(), "Code 聚焦应放行 Tab");
        reg.focused_id = Some(52); // TextArea → 放行
        assert!(reg.focused_is_text_editor(), "TextArea 聚焦应放行 Tab");
        reg.focused_id = Some(53); // Input 单行→ 不缩进、不放行
        assert!(!reg.focused_is_text_editor(), "Input 不应放行 Tab");
        reg.focused_id = Some(51); // Button
        assert!(!reg.focused_is_text_editor());
        reg.focused_id = None;
        assert!(!reg.focused_is_text_editor());
    }

    #[test]
    fn tab_navigation_advances_and_wraps_over_built_widgets() {
        let mut reg = WidgetRegistry::new();
        // 两个 Button 实建件（is_built 才能通过），id 与 focus_source 对齐。
        let b0 = Button::new(0.0, 0.0, 80.0, 30.0, "A");
        let b1 = Button::new(0.0, 40.0, 80.0, 30.0, "B");
        reg.insert(100, Arc::new(Mutex::new(Box::new(b0) as Box<dyn Widget>)));
        reg.insert(101, Arc::new(Mutex::new(Box::new(b1) as Box<dyn Widget>)));
        reg.set_focus_source(&[comp("Button", 100), comp("Button", 101)]);
        let mods = crate::event::KeyMods::default();

        // 首个 Tab：无焦点 → 取链首 100（Button 间移动无 blur/change）。
        let evs = reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(100), "首次 Tab 应聚焦链首");
        assert!(evs.is_empty(), "Button 间移动不应产生 blur/change");

        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(101));

        // 环绕：101 → 100
        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(100));

        // Shift+Tab 反向：100 → 环绕到 101
        let shift = crate::event::KeyMods { shift: true, ..Default::default() };
        reg.handle_key_event("Tab", shift);
        assert_eq!(reg.focused_widget_id(), Some(101), "Shift+Tab 应反向");
    }

    /// 表驱动过滤口径：逐行「标签 + 属性 → 是否入链」，钉住 focusable 白名单与
    /// hidden / visible / enabled / disabled / focusable:false 五类跳过条件。
    #[test]
    fn focus_chain_filter_table() {
        let cases: Vec<(&str, Component, bool)> = vec![
            ("Button 默认可聚焦", comp("Button", 1), true),
            ("Input 可聚焦", comp("Input", 1), true),
            ("CheckBox 可聚焦", comp("CheckBox", 1), true),
            ("Link 可聚焦", comp("Link", 1), true),
            ("Switch 可聚焦", comp("Switch", 1), true),
            ("Label 非白名单", comp("Label", 1), false),
            ("MenuItem 非白名单", comp("MenuItem", 1), false),
            (
                "hidden 跳过",
                {
                    let mut c = comp("Input", 1);
                    battr(&mut c, "hidden", true);
                    c
                },
                false,
            ),
            (
                "visible:false 跳过",
                {
                    let mut c = comp("Button", 1);
                    battr(&mut c, "visible", false);
                    c
                },
                false,
            ),
            (
                "enabled:false 跳过",
                {
                    let mut c = comp("Button", 1);
                    battr(&mut c, "enabled", false);
                    c
                },
                false,
            ),
            (
                "disabled:true 跳过",
                {
                    let mut c = comp("Button", 1);
                    battr(&mut c, "disabled", true);
                    c
                },
                false,
            ),
            (
                "focusable:false 退出",
                {
                    let mut c = comp("Button", 1);
                    battr(&mut c, "focusable", false);
                    c
                },
                false,
            ),
        ];
        for (name, c, expected_in) in cases {
            let chain = collect_focus_chain(&[c], &all_built());
            assert_eq!(!chain.is_empty(), expected_in, "用例『{name}』入链判定不符");
        }
    }

    /// 脚本化按键序列（无头回归）：混合页树（tab-index 优先、focusable:false、disabled、hidden 子树）
    /// 上按 Tab / Shift-Tab 走完整条链并环绕；Enter 对聚焦 Button 合成 `@click`。
    #[test]
    fn scripted_tab_and_enter_over_mixed_page_tree() {
        let mut root = comp("VLayout", 1);
        // tab-index>0 组：11(1) 应排在 10(2) 前，且整体排在所有普通件之前。
        let mut b2 = comp("Button", 10);
        tabindex(&mut b2, 2.0);
        let mut b1 = comp("Button", 11);
        tabindex(&mut b1, 1.0);
        root.children.push(b2);
        root.children.push(b1);
        root.children.push(comp("Input", 12));
        root.children.push(comp("CheckBox", 13));
        // 退出链与状态过滤：15 focusable:false、16 enabled:false、19 hidden（连子件 20 整棵截断）。
        let mut optout = comp("Button", 15);
        battr(&mut optout, "focusable", false);
        root.children.push(optout);
        let mut disabled = comp("Button", 16);
        battr(&mut disabled, "enabled", false);
        root.children.push(disabled);
        root.children.push(comp("Link", 17));
        root.children.push(comp("Switch", 18));
        let mut hidden_group = comp("VLayout", 19);
        battr(&mut hidden_group, "hidden", true);
        hidden_group.children.push(comp("Input", 20));
        root.children.push(hidden_group);
        let comps = vec![root];

        // 预期链：tab-index 升序组 [11, 10] + 树序普通件 [12, 13, 17, 18]。
        let expected = vec![11u64, 10, 12, 13, 17, 18];
        let mut reg = WidgetRegistry::new();
        for &id in &expected {
            let b = Button::new(0.0, 0.0, 80.0, 30.0, "B");
            reg.insert(id, Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>)));
        }
        reg.set_focus_source(&comps);
        assert_eq!(
            reg.current_focus_chain(),
            expected,
            "Tab 链顺序应由 tab-index + 树序 + 过滤规则决定"
        );

        let mods = crate::event::KeyMods::default();
        let mut visited = Vec::new();
        for _ in 0..expected.len() {
            reg.handle_key_event("Tab", mods);
            visited.push(reg.focused_widget_id().expect("链非空时 Tab 后必有焦点"));
        }
        assert_eq!(
            visited, expected,
            "Tab 序列应逐件走完整链并跳过退出/禁用/隐藏件"
        );
        // 多按一次 Tab：环绕回链首。
        reg.handle_key_event("Tab", mods);
        assert_eq!(reg.focused_widget_id(), Some(11), "链尾再 Tab 应环绕链首");

        // Shift-Tab 反向：11 → 环绕到 18，再 → 17。
        let shift = crate::event::KeyMods { shift: true, ..Default::default() };
        reg.handle_key_event("Tab", shift);
        assert_eq!(reg.focused_widget_id(), Some(18), "Shift-Tab 应反向环绕到链尾");
        reg.handle_key_event("Tab", shift);
        assert_eq!(reg.focused_widget_id(), Some(17));

        // Enter 激活：Tab 回链首 11(Button) 后按 Enter 应合成一条 Click 事件（id = 当前焦点）。
        reg.handle_key_event("Tab", mods); // 17 → 18
        reg.handle_key_event("Tab", mods); // 18 → 环绕回 11
        assert_eq!(reg.focused_widget_id(), Some(11));
        let evs = reg.handle_key_event("Enter", mods);
        assert_eq!(evs.len(), 1, "Enter 激活 Button 应合成一条事件: {evs:?}");
        assert_eq!(evs[0].event_type, crate::event::EventType::Click);
        assert_eq!(evs[0].widget_id, 11);
    }
}
///  模态焦点域单测（无头）：`modal_stack` push/pop + opener 捕获/归还（含嵌套两层 LIFO）、
/// `sync_modal_frames` 按可见性 reconcile、`effective_focus_chain` 封闭、`focusable_inner_ids` 钩子。
#[cfg(test)]
mod focus_modal_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::dialog::Dialog;
    use huiyu_gui_ui::tree::tokenizer::Component;

    /// 建一个带固定 id 的组件。
    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 把一个 Button 作为实建件插入注册表（供 opener 归还时 `contains_key` 判定存活）。
    fn add_button(reg: &mut WidgetRegistry, id: u64) {
        let b = Button::new(0.0, 0.0, 80.0, 30.0, "B");
        reg.insert(id, Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>)));
    }

    /// 把一个（可见）Dialog 作为模态宿主插入主注册表。
    fn add_visible_dialog(reg: &mut WidgetRegistry, id: u64) {
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.show();
        reg.insert(id, Arc::new(Mutex::new(Box::new(d) as Box<dyn Widget>)));
    }

    #[test]
    fn push_captures_opener_and_pop_restores_it() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7); // opener 件
        reg.focused_id = Some(7);

        reg.push_modal_frame_with_scope(900, vec![700, 701]);
        assert_eq!(reg.modal_stack.len(), 1);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(7), "push 应捕获打开前焦点");
        assert_eq!(reg.modal_stack[0].scope_ids, vec![700, 701]);

        // 模拟 Tab 到浮层内件后再归还。
        reg.focused_id = Some(700);
        assert!(reg.pop_modal_and_restore(), "pop 应报告发生了归还");
        assert_eq!(reg.modal_stack.len(), 0);
        assert_eq!(reg.focused_id, Some(7), "关闭应归还 opener");
    }

    #[test]
    fn pop_without_alive_opener_clears_focus() {
        let mut reg = WidgetRegistry::new();
        reg.focused_id = Some(999); // 999 未建件
        reg.push_modal_frame_with_scope(900, vec![700]);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(999));
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, None, "opener 件已销毁 ⇒ 焦点置 None");
    }

    #[test]
    fn nested_two_level_lifo_restore_order() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7); // 最外层 opener
        add_button(&mut reg, 700); // 外层内件（内层 opener）
        reg.focused_id = Some(7);
        reg.push_modal_frame_with_scope(900, vec![700, 701]); // 外层 Dialog
        reg.focused_id = Some(700); // Tab 进外层内件
        reg.push_modal_frame_with_scope(901, vec![800]); // 内层 Dialog，opener=700
        assert_eq!(reg.modal_stack.len(), 2);
        assert_eq!(reg.modal_stack[1].opener_focus, Some(700));

        // 关内层 ⇒ 归还到外层内件 700；关外层 ⇒ 归还到 7。LIFO。
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, Some(700), "内层关闭应归还到外层内件");
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_id, Some(7), "外层关闭应归还到 opener");
        assert!(reg.modal_stack.is_empty());
    }

    #[test]
    fn sync_modal_frames_opens_and_closes_by_visibility() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 7);
        add_visible_dialog(&mut reg, 900);
        reg.focused_id = Some(7);

        // 首次协调：检测到可见 Dialog ⇒ 压帧、捕获 opener=7。
        reg.sync_modal_frames();
        assert_eq!(reg.modal_stack.len(), 1, "可见 Dialog 应压入一帧");
        assert_eq!(reg.modal_stack[0].source_id, 900);
        assert_eq!(reg.modal_stack[0].opener_focus, Some(7));

        // 幂等：重复协调不重复压栈。
        reg.sync_modal_frames();
        assert_eq!(reg.modal_stack.len(), 1, "已入栈者不应重复压入");

        // Dialog 隐藏 ⇒ 协调弹帧并归还 opener。
        {
            let w = reg.widgets.get(&900).cloned().unwrap();
            let mut g = w.lock().unwrap();
            if let Some(d) = g.as_any_mut().downcast_mut::<Dialog>() {
                d.hide();
            }
        }
        reg.focused_id = Some(123); // 模拟焦点已在浮层内件
        reg.sync_modal_frames();
        assert!(reg.modal_stack.is_empty(), "隐藏后协调应弹帧");
        assert_eq!(reg.focused_id, Some(7), "关闭协调应归还 opener");
    }

    #[test]
    fn effective_chain_closes_to_scope_and_falls_back_for_inner_only() {
        let mut reg = WidgetRegistry::new();
        add_button(&mut reg, 10);
        add_button(&mut reg, 11);
        reg.set_focus_source(&[comp("Button", 10), comp("Button", 11)]);

        // 栈顶作用域含主链中的 11 ⇒ 封闭为主链 ∩ scope = [11]。
        reg.push_modal_frame_with_scope(900, vec![11]);
        assert_eq!(reg.effective_focus_chain(), vec![11]);

        // 栈顶作用域全为浮层内部件（不在主注册表 ⇒ 主链过滤后为空）⇒ 退化用 scope 原序。
        reg.pop_modal_and_restore();
        reg.push_modal_frame_with_scope(901, vec![900, 901]);
        assert_eq!(reg.effective_focus_chain(), vec![900, 901]);

        // 空栈 ⇒ 取全链。
        reg.pop_modal_and_restore();
        assert_eq!(reg.effective_focus_chain(), vec![10, 11]);
    }

    #[test]
    fn dialog_focusable_inner_ids_returns_whitelist_children() {
        // Dialog 内容区 Input(501)+Label(502)+Button(503) ⇒ 钩子交出可聚焦件 [501,503]（Label 非白名单）。
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(comp("Input", 501));
        host.children.push(comp("Label", 502));
        host.children.push(comp("Button", 503));
        d.build_content_children(&host, 0.0, 0.0, 400.0, 300.0);

        let boxed: Box<dyn Widget> = Box::new(d);
        let ids = boxed.focusable_inner_ids();
        assert_eq!(ids, vec![501, 503], "应只交出命中可聚焦白名单的内容子件");
    }

    /// 脚本化移焦（无头回归）：模态帧在场时 `focus_next/focus_prev` 被封闭在栈顶作用域内往返环绕；
    /// 嵌套第二层时移焦只在内层循环，弹栈后归还内层打开前的焦点、继续外层循环，全关后恢复全链。
    #[test]
    fn scripted_focus_next_is_trapped_in_modal_scope_and_restores_on_pop() {
        let mut reg = WidgetRegistry::new();
        // 主页面两件 + 外层弹窗两件 + 内层弹窗两件，均为主表实建件。
        for id in [10u64, 11, 20, 21, 30, 31] {
            add_button(&mut reg, id);
        }
        reg.set_focus_source(&[
            comp("Button", 10),
            comp("Button", 11),
            comp("Button", 20),
            comp("Button", 21),
            comp("Button", 30),
            comp("Button", 31),
        ]);
        reg.focused_id = Some(10); // 打开外层前的焦点

        // 打开外层（scope=[20,21]）：opener=10。
        reg.push_modal_frame_with_scope(900, vec![20, 21]);
        let mut seq = Vec::new();
        for _ in 0..3 {
            reg.focus_next();
            seq.push(reg.focused_widget_id().expect("模态内必有焦点"));
        }
        assert_eq!(
            seq,
            vec![20, 21, 20],
            "外层模态：Tab 应只在外层作用域内环绕，出不去主页面"
        );
        reg.focus_prev();
        assert_eq!(reg.focused_widget_id(), Some(21), "Shift-Tab 应在模态作用域内反向");

        // 打开内层（scope=[30,31]）：opener=21。
        reg.push_modal_frame_with_scope(901, vec![30, 31]);
        reg.focus_next();
        assert_eq!(reg.focused_widget_id(), Some(30));
        reg.focus_next();
        assert_eq!(reg.focused_widget_id(), Some(31));
        reg.focus_next();
        assert_eq!(reg.focused_widget_id(), Some(30), "内层模态：Tab 只在内层作用域内循环");

        // 关内层：归还内层 opener(21)，再 Tab 回到外层循环。
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_widget_id(), Some(21), "关内层应归还外层内焦点");
        reg.focus_next();
        assert_eq!(
            reg.focused_widget_id(),
            Some(20),
            "归还后 Tab 继续封闭在外层作用域"
        );

        // 关外层：归还最外层 opener(10)，再 Tab 恢复全链（10 → 11）。
        assert!(reg.pop_modal_and_restore());
        assert_eq!(reg.focused_widget_id(), Some(10), "关外层应归还打开前焦点");
        reg.focus_next();
        assert_eq!(reg.focused_widget_id(), Some(11), "模态栈清空后恢复全链遍历");
    }
}
///  无障碍树遍历单测（无头）：结构/默认 role 映射/role 覆盖/name 回退优先级/
/// `accessible-hidden` 整节点连同子树剔除/disabled・hidden 仍进树仅带状态位。
#[cfg(test)]
mod a11y_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::Component;

    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }
    fn sattr(c: &mut Component, k: &str, v: &str) {
        c.attributes.insert(k.to_string(), AttrValue::String(v.to_string()));
    }
    fn battr(c: &mut Component, k: &str, v: bool) {
        c.attributes.insert(k.to_string(), AttrValue::Bool(v));
    }

    #[test]
    fn default_roles_and_tree_structure() {
        let mut root = comp("VLayout", 1);
        let mut btn = comp("Button", 2);
        sattr(&mut btn, "text", "保存");
        let mut inner = comp("VLayout", 3);
        inner.children.push(comp("Input", 4));
        inner.children.push(comp("Label", 5));
        root.children.push(btn);
        root.children.push(inner);

        let tree = build_a11y_nodes(&[root]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].role, "generic"); // VLayout
        assert_eq!(tree[0].children.len(), 2);
        let b = &tree[0].children[0];
        assert_eq!(b.role, "button");
        assert_eq!(b.name.as_deref(), Some("保存")); // 回退 text
        let inner_node = &tree[0].children[1];
        assert_eq!(inner_node.role, "generic");
        assert_eq!(inner_node.children[0].role, "textbox"); // Input
        assert_eq!(inner_node.children[1].role, "text"); // Label
    }

    #[test]
    fn role_override_and_name_priority() {
        let mut c = comp("VBox", 10);
        sattr(&mut c, "accessible-role", "region");
        sattr(&mut c, "accessible-name", "自定义名");
        sattr(&mut c, "text", "应被忽略");
        let tree = build_a11y_nodes(&[c]);
        assert_eq!(tree[0].role, "region");
        assert_eq!(tree[0].name.as_deref(), Some("自定义名"));
    }

    #[test]
    fn name_fallback_order_label_then_title() {
        // 无 text、有 label ⇒ label（label 优先于 title）。
        let mut c = comp("Custom", 11);
        sattr(&mut c, "label", "标签名");
        sattr(&mut c, "title", "标题名");
        let tree = build_a11y_nodes(&[c]);
        assert_eq!(tree[0].name.as_deref(), Some("标签名"));
        // 仅有 title ⇒ title。
        let mut d = comp("Custom", 12);
        sattr(&mut d, "title", "仅标题");
        let t2 = build_a11y_nodes(&[d]);
        assert_eq!(t2[0].name.as_deref(), Some("仅标题"));
        // 都无 ⇒ None。
        let e = comp("Custom", 13);
        assert_eq!(build_a11y_nodes(&[e])[0].name, None);
    }

    #[test]
    fn accessible_hidden_prunes_node_and_subtree() {
        let mut hidden = comp("VLayout", 20);
        battr(&mut hidden, "accessible-hidden", true);
        hidden.children.push(comp("Button", 21));
        let mut btnsib = comp("Button", 22);
        battr(&mut btnsib, "accessible-hidden", false); // 显式 false ⇒ 保留
        let tree = build_a11y_nodes(&[hidden, btnsib]);
        // 20 连同子树 21 被剔除；22 保留。
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].role, "button");
        assert!(!tree[0].hidden_from_a11y);
    }

    #[test]
    fn disabled_and_hidden_keep_state_bits_but_stay_in_tree() {
        let mut dis = comp("Button", 30);
        battr(&mut dis, "disabled", true);
        let mut hid = comp("Button", 31);
        battr(&mut hid, "hidden", true);
        let mut notvis = comp("Button", 32);
        battr(&mut notvis, "visible", false);
        let tree = build_a11y_nodes(&[dis, hid, notvis]);
        assert_eq!(tree.len(), 3, "disabled/hidden 件仍进树（仅带状态位）");
        assert!(!tree[0].enabled, "disabled ⇒ enabled=false");
        assert!(tree[0].visible);
        assert!(!tree[1].visible, "hidden ⇒ visible=false");
        assert!(tree[1].enabled);
        assert!(!tree[2].visible, "visible:false ⇒ visible=false");
    }

    #[test]
    fn default_a11y_role_table() {
        assert_eq!(default_a11y_role("Button"), "button");
        assert_eq!(default_a11y_role("Input"), "textbox");
        assert_eq!(default_a11y_role("TextArea"), "textbox");
        assert_eq!(default_a11y_role("Label"), "text");
        assert_eq!(default_a11y_role("CheckBox"), "checkbox");
        assert_eq!(default_a11y_role("List"), "list");
        assert_eq!(default_a11y_role("Table"), "table");
        assert_eq!(default_a11y_role("Tree"), "tree");
        assert_eq!(default_a11y_role("Divider"), "generic");
    }

    /// 注册表层无障碍投影（无头回归）：`WidgetRegistry::query_accessibility_tree` 与源树快照同口径
    /// （`accessible-hidden` 子树剔除、role/name 覆盖、disabled 状态位）。
    #[test]
    fn registry_query_accessibility_tree_projects_focus_source() {
        let mut root = comp("VLayout", 1);
        let mut btn = comp("Button", 2);
        sattr(&mut btn, "text", "保存");
        sattr(&mut btn, "accessible-name", "提交按钮");
        battr(&mut btn, "disabled", true);
        let mut hidden = comp("Label", 3);
        sattr(&mut hidden, "text", "对辅助技术隐藏");
        battr(&mut hidden, "accessible-hidden", true);
        hidden.children.push(comp("Button", 4));
        let mut input = comp("Input", 5);
        sattr(&mut input, "placeholder", "输入框");
        root.children.push(btn);
        root.children.push(hidden);
        root.children.push(input);

        let mut reg = WidgetRegistry::new();
        reg.set_focus_source(&[root]);
        let tree = reg.query_accessibility_tree();
        // 根(1) 保留两子件：Button(2) 与 Input(5)；hidden 子树(3/4) 整棵剔除。
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].role, "generic");
        assert_eq!(tree[0].children.len(), 2, "accessible-hidden 子树不得进树");
        let b = &tree[0].children[0];
        assert_eq!(b.role, "button");
        assert_eq!(b.name.as_deref(), Some("提交按钮"));
        assert!(!b.enabled, "disabled ⇒ enabled=false 且仍进树");
        let i = &tree[0].children[1];
        assert_eq!(i.role, "textbox");
        assert_eq!(i.name.as_deref(), None, "placeholder 不在 name 回退链（仅 text/label/title）");
    }
}
/// – 浮层宿主内容子件作用域（HostScope）无头门禁。
///
/// 钉住的是「抽屉/对话框内容区支持所有组件」这一整组语义：子件在派发期间被临时主表化，
/// 于是那条 35+ 组件的通用分发链原样就能服务它们——可点（Button）、可展开可落值（Select 的
/// 下拉真的进 Overlay 层并能注销）、可滚（List，且不外泄到背后被遮住的基础层滚动件）、可打字
/// （Input 经焦点指针定位宿主）；关闭宿主不留孤儿浮层；派发结束主表逐字复原。
#[cfg(test)]
mod host_scope_content_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::dialog::{Dialog, DialogChild};
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::grid_view::GridView;
    use crate::component::widget::input::Input;
    use crate::component::widget::list::List;
    use crate::component::widget::select::Select;
    use crate::event::EventType;

    const WIN_W: f32 = 800.0;
    const WIN_H: f32 = 600.0;
    const PANEL_W: f32 = 300.0;

    /// 建指针（与工厂产物同型：`Arc<Mutex<Box<dyn Widget>>>`）
    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    /// 现读子件状态：子件指针与临时主表里是同一份 `Arc`，故作用域内的改动在这里可直接回读
    fn read<T: 'static, R>(p: &WidgetPtr, f: impl FnOnce(&T) -> R) -> R {
        let g = p.lock().unwrap();
        f(g.as_any().downcast_ref::<T>().expect("内容子件类型不符"))
    }

    /// 手工挂一个 Drawer 内容子件（口径同 `create_and_push`：`base_*` 记相对面板原点的偏移，
    /// 子件自身 x/y 由 `position_children` 还原成窗口绝对坐标——这正是 HostScope 的前提）
    #[allow(clippy::too_many_arguments)] // 测试夹具：与 create_and_push 同参数口径
    fn push_child(d: &mut Drawer, widget: WidgetPtr, id: u64, tag: &str, x: f32, y: f32, w: f32, h: f32) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: x - d.x,
            base_y: y - d.y,
            w,
            h,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 同 `push_child`，Dialog 侧
    #[allow(clippy::too_many_arguments)] // 测试夹具：与 Dialog 内容子件构造同参数口径
    fn push_dialog_child(d: &mut Dialog, widget: WidgetPtr, id: u64, tag: &str, x: f32, y: f32, w: f32, h: f32) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: x - d.x,
            base_y: y - d.y,
            w,
            h,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 装配一个左贴边、全高的可见抽屉并按 registry 口径注册其 Overlay（bounds 取全窗 ⇒ 模态）
    fn mount_drawer(reg: &mut WidgetRegistry, id: u64, d: Drawer) {
        reg.window_width = WIN_W;
        reg.window_height = WIN_H;
        reg.insert(id, ptr(d));
        reg.show_drawer(id);
    }

    /// 同 `mount_drawer`，Dialog 侧
    fn mount_dialog(reg: &mut WidgetRegistry, id: u64, d: Dialog) {
        reg.window_width = WIN_W;
        reg.window_height = WIN_H;
        reg.insert(id, ptr(d));
        reg.show_dialog(id);
    }

    fn has_entry(reg: &WidgetRegistry, source_id: u64) -> bool {
        reg.overlay_entries.iter().any(|e| e.source_id == source_id)
    }

    /// 可见但**未注册 Overlay** 的抽屉（模拟 `visible: {{字段}}` 绑定直接置可见的旁路）
    fn visible_base_list(reg: &mut WidgetRegistry, id: u64) -> WidgetPtr {
        let l = list_at(10.0, 280.0, 280.0, 140.0);
        let p = ptr(l);
        reg.insert(id, p.clone());
        p
    }

    /// 可即时落位的 List：关掉渐进与惯性，本用例断言的是「谁被滚走」，不是动画曲线
    fn list_at(x: f32, y: f32, w: f32, h: f32) -> List {
        let mut l = List::new(x, y, w, h);
        l.smooth_enabled = false;
        l.inertia_enabled = false;
        // item_height 默认 50 ⇒ 内容 1000px > 视口，可滚范围 900（足够吃掉一格 -30）
        l.set_item_count(20);
        l
    }

    fn input_at(x: f32, y: f32, w: f32, h: f32) -> Input {
        let mut i = Input::new();
        i.x = x;
        i.y = y;
        i.width = w;
        i.height = h;
        i
    }

    fn select_child() -> WidgetPtr {
        let mut s = Select::new(20.0, 160.0, 200.0, 36.0);
        s.add_option("苹果", "apple");
        s.add_option("香蕉", "banana");
        ptr(s)
    }

    /// 事件摘要（断言失败时给出可比对的清单，而不是整棵 Debug 树）
    fn brief(events: &[Event]) -> Vec<(EventType, u64)> {
        events.iter().map(|e| (e.event_type, e.widget_id)).collect()
    }

    ///  按下门面：抽屉里的 Button（旧白名单之外的组件同样受益）由通用链以**子件 id** 派发
    /// `@click`，背后基础层件不被带动，且派发结束主表复原。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn drawer_child_button_click_goes_through_generic_chain() {
        let mut reg = WidgetRegistry::new();
        let base = ptr(Button::new(500.0, 100.0, 120.0, 40.0, "背后"));
        reg.insert(10, base.clone());

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let btn = ptr(Button::new(20.0, 120.0, 120.0, 40.0, "保存"));
        push_child(&mut d, btn.clone(), 21, "Button", 20.0, 120.0, 120.0, 40.0);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(80.0, 140.0, &mut render);

        assert!(
            events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == 21),
            "抽屉里的 Button 应由通用链以子件 id 派发 @click，实得: {:?}",
            brief(&events)
        );
        assert!(read::<Button, _>(&btn, |b| b.is_pressed), "按下态须落到抽屉里的按钮");
        assert!(!read::<Button, _>(&base, |b| b.is_pressed), "背后的基础层按钮不得被带动");
        assert!(reg.host_scope.is_none(), "派发结束必须退出作用域");
        assert_eq!(reg.widgets.len(), 2, "换表必须成对：主表回到抽屉与背后按钮这两件");
        assert!(!reg.widgets.contains_key(&21), "子件不得残留在真实主表里");
    }

    ///  子件的下拉浮层：展开时经通用链注册进 Overlay 层，作用域结束后迁入内层源映射；
    /// 点选项走 Overlay 命中链落值 + 收起 + 注销，并以子件 id 派发 `@change`。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn drawer_child_select_opens_panel_commits_and_releases() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(read::<Select, _>(&sel, |s| s.is_expanded), "抽屉里的 Select 应能展开");
        assert!(has_entry(&reg, 22), "展开的下拉应注册进 Overlay 层");
        assert!(reg.overlay_inner_sources.contains_key(&22), "作用域结束后子件下拉须迁入内层源映射");
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Close && e.widget_id == 20),
            "点内容子件不得关闭抽屉，实得: {:?}",
            brief(&events)
        );

        // 选项行在子件矩形之外 ⇒ 本轮不入作用域，由 Overlay 命中链接手（与 ScrollView 内部件同构）
        let (list_y, item_h) = read::<Select, _>(&sel, |s| (s.y + s.wrap_content_height(), s.dropdown_item_height()));
        let events = reg.handle_mouse_click(sx + 40.0, list_y + item_h + 2.0, &mut render);
        assert_eq!(
            read::<Select, _>(&sel, |s| s.get_selected_value().unwrap_or("").to_string()),
            "banana",
            "第二个选项应真的落值"
        );
        assert!(!read::<Select, _>(&sel, |s| s.is_expanded), "单选命中后下拉应收起");
        assert!(!has_entry(&reg, 22), "收起后须注销下拉 Overlay");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "收起后须清掉内层源映射");
        assert!(
            events.iter().any(|e| e.event_type == EventType::Change
                && e.widget_id == 22
                && e.text() == "banana"),
            "@change 应以子件 id 携带新值，实得: {:?}",
            brief(&events)
        );
        let drawer_ptr = reg.get(20).unwrap();
        assert!(read::<Drawer, _>(&drawer_ptr, |dr| dr.is_visible), "选完一项不该顺手关掉抽屉");
    }

    ///  滚轮门面：光标落在抽屉面板内时只滚子件，绝不带走被遮在背后的基础层列表；
    /// 子件的脏态折算成宿主 Overlay 重绘（子件 id 不在真实主表，脏集合里留着也画不出来）。
    #[test]
    fn wheel_inside_drawer_scrolls_only_child_list() {
        let mut reg = WidgetRegistry::new();
        let base_list = visible_base_list(&mut reg, 10);

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let child_list = ptr(list_at(20.0, 300.0, 260.0, 100.0));
        push_child(&mut d, child_list.clone(), 23, "List", 20.0, 300.0, 260.0, 100.0);
        mount_drawer(&mut reg, 20, d);

        // 同一个点同时落在基础层列表与抽屉内列表之上——旧行为是两者一起滚（等于抽屉背后被偷滚）
        let _ = reg.handle_mouse_wheel(60.0, 340.0, 0.0, -30.0);

        assert_eq!(read::<List, _>(&child_list, |l| l.scroll_offset), 30.0, "抽屉里的列表应被滚走");
        assert_eq!(read::<List, _>(&base_list, |l| l.scroll_offset), 0.0, "被遮在背后的基础层列表不得被带动");
        assert!(reg.overlay_dirty, "子件脏态须折算为宿主 Overlay 重绘");
        assert!(!reg.dirty_widgets.contains(&23), "子件 id 不该残留在真实主表的脏集合里");
    }

    ///  打字门面：焦点指针回填到抽屉里的 Input 后，字符经 `focused_host_id` 进作用域，
    /// 以子件 id 派发 `@input`，背后的输入框吃不到这次打字。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn typing_goes_into_drawer_child_input() {
        let mut reg = WidgetRegistry::new();
        let base_input = ptr(input_at(500.0, 100.0, 160.0, 32.0));
        reg.insert(11, base_input.clone());

        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let input = ptr(input_at(20.0, 200.0, 160.0, 32.0));
        push_child(&mut d, input.clone(), 24, "Input", 20.0, 200.0, 160.0, 32.0);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(80.0, 220.0, &mut render);
        assert!(read::<Input, _>(&input, |i| i.is_focused), "点抽屉里的输入框应真的聚焦");
        assert_eq!(reg.focused_id, Some(24), "作用域结束后焦点指针须回填到子件（否则后续打字无从定位宿主）");

        let events = reg.handle_char_input('a');
        assert_eq!(read::<Input, _>(&input, |i| i.text.clone()), "a", "字符应落进抽屉里的输入框");
        assert!(
            events.iter().any(|e| e.event_type == EventType::Input
                && e.widget_id == 24
                && e.text() == "a"),
            "应派发 @input（携实时文本），实得: {:?}",
            brief(&events)
        );
        assert_eq!(read::<Input, _>(&base_input, |i| i.text.clone()), "", "背后输入框不得吃到这次打字");
    }

    ///  关闭入口清理：`hide_drawer` 注销宿主的同时必须收掉其子件留下的下拉与内层源映射。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn hide_drawer_purges_child_dropdown() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(has_entry(&reg, 22), "前置装配：下拉应已展开");

        reg.hide_drawer(20);
        assert!(!has_entry(&reg, 20), "抽屉自身的 Overlay 应注销");
        assert!(!has_entry(&reg, 22), "关闭抽屉须连带注销其子件留下的下拉");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "关闭抽屉须清掉内层源映射");
    }

    ///  孤儿浮层自愈：`visible: {{字段}}` 绑定直接置不可见时既不经 `show_drawer` 也不经
    /// `hide_drawer`，上一次展开的子件下拉就成了孤儿（挂在 Overlay 层永久吃点击）。
    /// 改在每次按下入口按可见性回收，不依赖任何单一关闭入口。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn binding_style_close_is_self_healed_on_next_press() {
        let mut reg = WidgetRegistry::new();
        let sel = select_child();
        let (sx, sy, sw, sh) = read::<Select, _>(&sel, |s| (s.x, s.y, s.width, s.height));
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, sel.clone(), 22, "Select", sx, sy, sw, sh);
        mount_drawer(&mut reg, 20, d);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(sx + 40.0, sy + 12.0, &mut render);
        assert!(has_entry(&reg, 22), "前置装配：下拉应已展开");

        // 绕过 show/hide 入口：等价于绑定重放把 `is_visible` 直接写 false
        let host = reg.get(20).unwrap();
        host.lock().unwrap().as_any_mut().downcast_mut::<Drawer>().unwrap().hide();

        // 下一次按下（落在遮罩区）即回收孤儿浮层
        reg.handle_mouse_click(600.0, 400.0, &mut render);
        assert!(!has_entry(&reg, 22), "宿主已不可见时其子件的下拉须被自愈回收");
        assert!(!reg.overlay_inner_sources.contains_key(&22), "回收须一并清掉内层源映射");
    }

    /// Dialog 与 Drawer 共用同一套钩子与分发链（本次一并升级），抽屉侧的能力在对话框侧同样成立。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn dialog_child_button_click_goes_through_generic_chain() {
        let mut reg = WidgetRegistry::new();
        let base = ptr(Button::new(60.0, 60.0, 120.0, 40.0, "背后"));
        reg.insert(10, base.clone());

        let mut dlg = Dialog::new(200.0, 150.0, 400.0, 300.0, "提示");
        let btn = ptr(Button::new(240.0, 250.0, 120.0, 40.0, "确定"));
        push_dialog_child(&mut dlg, btn.clone(), 31, "Button", 240.0, 250.0, 120.0, 40.0);
        mount_dialog(&mut reg, 30, dlg);

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(300.0, 270.0, &mut render);

        assert!(
            events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == 31),
            "对话框里的 Button 应由通用链以子件 id 派发 @click，实得: {:?}",
            brief(&events)
        );
        assert!(read::<Button, _>(&btn, |b| b.is_pressed), "按下态须落到对话框里的按钮");
        assert!(!read::<Button, _>(&base, |b| b.is_pressed), "背后的基础层按钮不得被带动");
        assert!(reg.host_scope.is_none(), "派发结束必须退出作用域");
        assert!(!reg.widgets.contains_key(&31), "子件不得残留在真实主表里");
    }

    /// 声明 `@click` 的布局容器（HLayout/Layout）作为 Dialog 内容子件时，
    /// 进入宿主作用域后由通用链按 DSL 源树补派 Click（携带 handler 名）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn dialog_child_layout_with_click_handler_dispatches_click() {
        use crate::component::widget::layout::{Layout, LayoutType};
        let mut reg = WidgetRegistry::new();
        let mut dlg = Dialog::new(200.0, 150.0, 400.0, 300.0, "新建连接");
        let row = ptr(Layout::new(LayoutType::HLayout, 220.0, 250.0, 160.0, 36.0));
        push_dialog_child(&mut dlg, row.clone(), 31, "HLayout", 220.0, 250.0, 160.0, 36.0);
        mount_dialog(&mut reg, 30, dlg);

        let mut root = Component::new("Dialog".to_string());
        root.id = 30;
        let mut row_comp = Component::new("HLayout".to_string());
        row_comp.id = 31;
        row_comp.attributes.insert("@click".to_string(), AttrValue::String("on_pick_sqlite".to_string()));
        root.children.push(row_comp);
        reg.set_focus_source(&[root]);

        assert_eq!(reg.scope_host_at(300.0, 270.0, true), Some(30));
        assert_eq!(reg.find_click_handler_in_source(31).as_deref(), Some("on_pick_sqlite"));
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(300.0, 270.0, &mut render);
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.widget_id == 31
                && matches!(&e.value, Some(huiyu_gui_common::Value::String(s)) if s == "on_pick_sqlite")),
            "Dialog 内容子件 HLayout 的 @click 应由通用链派发，实得: {:?}",
            brief(&events)
        );
    }

    /// （+ 4）：Dialog 内容子件里的 List 抬起提交不再走主表旁路。
    /// 旧写法 `commit_pending_list_clicks` 只遍历 `self.widgets` 顶层 + ScrollView，浮层里的子件
    /// 从不被提交泵看到 ⇒ 按下写了 `pending_press`、抬起无 @click；本条钉住修复后的形态。
    /// 直接对子件跑 `handle_mouse_pressed`——不绕 `handle_mouse_click`（那会把 host_scope 换入换出、
    /// 派发完已自动退出，本测要钉的是「提交时机早已出作用域后泵还能不能扫到」这一形状）。
    #[test]
    fn dialog_child_list_click_commits_on_release() {
        let mut reg = WidgetRegistry::new();
        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "候选");
        let child = ptr(list_at(20.0, 100.0, 260.0, 100.0));
        push_dialog_child(&mut dlg, child.clone(), 41, "List", 20.0, 100.0, 260.0, 100.0);
        mount_dialog(&mut reg, 40, dlg);

        // row 0 中心 (150, 125)：相对 self.y=100 得 25，pitch=50 ⇒ index floor(25/50)=0。
        {
            let mut w = child.lock().unwrap();
            w.as_any_mut().downcast_mut::<List>().unwrap().handle_mouse_pressed(150.0, 125.0);
        }
        assert!(read::<List, _>(&child, |l| l.has_pending_press()), "前置：按下应写入 pending");

        let events = reg.commit_pending_list_clicks();
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.widget_id == 41
                && e.item_index == Some(0)),
            "Dialog 内容子件里的 List 应被抬起提交泵扫到并以子件 id 派发 @click（携源数据下标），实得: {:?}",
            brief(&events)
        );
        assert!(reg.overlay_dirty, "子件选中变化须折算为宿主 Overlay 重绘（子件 id 不在主表，不能走 dirty_widgets）");
        assert!(!reg.widgets.contains_key(&41), "子件 id 不在真实主表——修复前正是这条形状让泵完全看不见它");
    }

    /// Drawer 里的 GridView 同样走新通道——件种与宿主各换一个，钉住新分支不是 List 专用。
    #[test]
    fn drawer_child_gridview_click_commits_on_release() {
        let mut reg = WidgetRegistry::new();
        let mut grid = GridView::new(20.0, 200.0, 260.0, 100.0);
        grid.columns = 2;
        grid.set_item_count(6);
        let child = ptr(grid);
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        push_child(&mut d, child.clone(), 42, "GridView", 20.0, 200.0, 260.0, 100.0);
        mount_drawer(&mut reg, 20, d);

        // 取 cell 1 的中心（row 0, col 1）⇒ 命中回 index 1，与源下标一致。
        let (cx, cy, cw, ch) = {
            let g = child.lock().unwrap();
            g.as_any().downcast_ref::<GridView>().unwrap().cell_rect(1)
        };
        {
            let mut g = child.lock().unwrap();
            g.as_any_mut().downcast_mut::<GridView>().unwrap().handle_mouse_pressed(cx + cw * 0.5, cy + ch * 0.5);
        }
        assert!(read::<GridView, _>(&child, |g| g.has_pending_press()), "前置：GridView 按下应写入 pending");

        let events = reg.commit_pending_list_clicks();
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.widget_id == 42
                && e.item_index == Some(1)),
            "Drawer 里的 GridView 应被抬起提交泵扫到，实得: {:?}",
            brief(&events)
        );
        assert!(reg.overlay_dirty, "子件脏态折算为宿主 Overlay 重绘");
    }

    ///   同批落地：复位泵也要覆盖浮层子件，上一轮残留在 Dialog 里的 pending 必须
    /// 被下一次按下入口清掉；否则该件一旦因旁路（`dnd_widget` 反查、关框后重建）主表化，
    /// 就会提交一次过期点击。本测钉住这条回归。
    #[test]
    fn reset_all_list_pending_clears_host_children_stale_pending() {
        let mut reg = WidgetRegistry::new();
        let mut dlg = Dialog::new(0.0, 0.0, 400.0, 300.0, "候选");
        let list_child = ptr(list_at(20.0, 100.0, 260.0, 100.0));
        push_dialog_child(&mut dlg, list_child.clone(), 41, "List", 20.0, 100.0, 260.0, 100.0);
        mount_dialog(&mut reg, 40, dlg);

        {
            let mut w = list_child.lock().unwrap();
            w.as_any_mut().downcast_mut::<List>().unwrap().handle_mouse_pressed(150.0, 125.0);
        }
        assert!(read::<List, _>(&list_child, |l| l.has_pending_press()), "前置：写入 pending");

        reg.reset_all_list_pending();
        assert!(
            !read::<List, _>(&list_child, |l| l.has_pending_press()),
            "复位泵须清掉浮层里 List 的陈旧 pending"
        );

        let events = reg.commit_pending_list_clicks();
        assert!(events.is_empty(), "复位后提交泵不应产任何事件，实得: {:?}", brief(&events));
        assert!(!reg.overlay_dirty, "无提交 ⇒ 不改像素，`overlay_dirty` 不得被这次触发");
    }

    ///  契约钉桩：本泵的覆盖判据**只按 [`Widget::host_content_children`] 钩子走**，不按
    /// 宿主类型硬编码。用一个自定义探针件（不属于 Dialog / Drawer / Tab 中任何一家）验证——
    /// 只要它覆写了钩子，其子件里的 List 就照样被泵扫到；这也证明 FloatLayout 若日后接入钩子
    /// 即自动受益，无需再改 core。
    #[test]
    fn pump_traverses_host_hook_not_hardcoded_widget_type() {
        use std::any::Any;
        struct HostProbe {
            children: Vec<(u64, WidgetPtr)>,
        }
        impl Widget for HostProbe {
            fn render(&self, _render: &mut dyn Render) {}
            fn set_position(&mut self, _x: f32, _y: f32) {}
            fn set_size(&mut self, _width: f32, _height: f32) {}
            fn get_position(&self) -> (f32, f32) {
                (0.0, 0.0)
            }
            fn get_size(&self) -> (f32, f32) {
                (400.0, 300.0)
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }
            fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
                self.children.clone()
            }
        }

        let mut reg = WidgetRegistry::new();
        let child = ptr(list_at(50.0, 100.0, 260.0, 100.0));
        let mut probe = HostProbe { children: Vec::new() };
        probe.children.push((51, child.clone()));
        reg.insert(50, Arc::new(Mutex::new(Box::new(probe) as Box<dyn Widget>)));

        {
            let mut w = child.lock().unwrap();
            w.as_any_mut().downcast_mut::<List>().unwrap().handle_mouse_pressed(180.0, 125.0);
        }

        let events = reg.commit_pending_list_clicks();
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.widget_id == 51
                && e.item_index == Some(0)),
            "泵应沿 host_content_children 钩子下钻，而非按 Dialog/Drawer/Tab 类型硬编码，实得: {:?}",
            brief(&events)
        );
    }

    /// 常驻容器宿主（如 TabControl）的内容子件在宿主作用域内被标脏后，`end_host_scope`
    /// 必须把脏标折算到宿主本身，让基础层当帧重绘。
    ///
    /// 回归背景：统计页 TabPage 内 ScrollView 拖滚动条走 `scope_host_at` 兜底命中宿主，
    /// 拖动改了 scroll_offset 并 `dirty_widgets.insert(child_id)`；旧 `end_host_scope` 一律
    /// 把子件脏标移除转 `overlay_dirty`，而基础层渲染早退门只读 `dirty_widgets` ⇒ 整帧
    /// 不重绘，真机症状「滚动条拖了、offset 变了、内容逐像素不动」。修法按宿主类型分流：
    /// 模态浮层宿主维持 overlay_dirty，常驻容器宿主额外标脏宿主自身。
    #[test]
    fn host_scope_dirty_folds_to_resident_host_not_dropped() {
        use std::any::Any;
        struct ResidentHostProbe {
            children: Vec<(u64, WidgetPtr)>,
        }
        impl Widget for ResidentHostProbe {
            fn render(&self, _render: &mut dyn Render) {}
            fn set_position(&mut self, _x: f32, _y: f32) {}
            fn set_size(&mut self, _width: f32, _height: f32) {}
            fn get_position(&self) -> (f32, f32) { (0.0, 0.0) }
            fn get_size(&self) -> (f32, f32) { (400.0, 300.0) }
            fn as_any(&self) -> &dyn Any { self }
            fn as_any_mut(&mut self) -> &mut dyn Any { self }
            fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> { self.children.clone() }
        }

        let mut reg = WidgetRegistry::new();
        let child: WidgetPtr = Arc::new(Mutex::new(Box::new(
            crate::component::widget::label::Label::new(0.0, 0.0, "x")) as Box<dyn Widget>));
        let host = ResidentHostProbe { children: vec![(51, child)] };
        reg.insert(50, Arc::new(Mutex::new(Box::new(host) as Box<dyn Widget>)));

        assert!(reg.begin_host_scope(50), "常驻宿主应能进入作用域");
        assert!(reg.widgets.contains_key(&51), "子件应被临时换入主表");
        reg.mark_dirty(51); // 模拟拖滚动条标脏宿主内容子件
        reg.end_host_scope();

        assert!(!reg.widgets.contains_key(&51), "退出作用域后子件应移出主表");
        assert!(reg.get_dirty_widgets().contains(&50),
            "常驻容器宿主内容子件的脏标必须折算到宿主，否则基础层渲染早退、内容不重绘");
        assert!(!reg.get_dirty_widgets().contains(&51), "子件 id 不在真实主表，不得留在脏集空转");
    }

    /// §86 第1项反向用例：浮层内容子件声明 `draggable` 后应参与拖拽坐标命中，
    /// 隐藏宿主后不再命中（修复前 `hit_draggable` 只查主表，必红）。
    #[test]
    fn drawer_child_draggable_participates_in_hit_test() {
        let mut reg = WidgetRegistry::new();
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let child_list = ptr(list_at(20.0, 300.0, 260.0, 100.0));
        push_child(&mut d, child_list, 23, "List", 20.0, 300.0, 260.0, 100.0);
        d.content_dnd_caps.push((23, true, true));
        mount_drawer(&mut reg, 20, d);

        // 子件在窗口 (20,300)-(280,400)，中心 (150,350) 应命中它。
        assert_eq!(reg.hit_draggable(150.0, 350.0), Some(23),
            "抽屉内容子件声明 draggable 后必须能被拖拽总线命中");
        assert_eq!(reg.hit_drop_target(150.0, 350.0), Some(23),
            "抽屉内容子件声明 drop-target 后必须能被落点命中");

        // 面板外坐标不命中。
        assert_ne!(reg.hit_draggable(400.0, 350.0), Some(23));

        // 隐藏宿主后内容子件退出命中。
        reg.hide_drawer(20);
        assert_ne!(reg.hit_draggable(150.0, 350.0), Some(23),
            "抽屉隐藏后其内容子件不得参与拖拽命中");
    }

    /// §86 第2项反向用例：焦点落在抽屉内容子件时，`@keydown` 经 `focused_host_id`
    /// 进入宿主作用域派发到该子件；焦点在主表件时不误入。
    #[test]
    fn keydown_routes_to_focused_host_child() {
        let mut reg = WidgetRegistry::new();
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let child = ptr(input_at(20.0, 100.0, 200.0, 30.0));
        push_child(&mut d, child.clone(), 23, "Input", 20.0, 100.0, 200.0, 30.0);
        mount_drawer(&mut reg, 20, d);
        reg.focused_id = Some(23);

        // 焦点在内容子件 ⇒ focused_host_id 命中抽屉；派发不 panic 且作用域正确。
        assert_eq!(reg.focused_host_id(), Some(20));
        let events = reg.dispatch_key_down("A");
        let _ = events; // 键盘事件是否产生由 Input 自身决定，关键是作用域进入不误派给主表。

        // 焦点挪到主表件 ⇒ 不入作用域。
        let base = ptr(input_at(400.0, 100.0, 100.0, 30.0));
        reg.insert(10, base);
        reg.focused_id = Some(10);
        assert_eq!(reg.focused_host_id(), None);
    }

    /// §86 第3项反向用例：表单字段位于抽屉内容子件时，深读写仍能取值并校验。
    #[test]
    fn form_field_inside_drawer_is_reachable_by_deep_lookup() {
        let mut reg = WidgetRegistry::new();
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        let child = ptr(input_at(20.0, 100.0, 200.0, 30.0));
        push_child(&mut d, child.clone(), 23, "Input", 20.0, 100.0, 200.0, 30.0);
        mount_drawer(&mut reg, 20, d);

        // 直接写值到子件，深读应经 child_widget_entries 递归取到。
        if let Ok(mut w) = child.lock()
            && let Some(i) = w.as_any_mut().downcast_mut::<Input>() { i.set_text("抽屉里的值"); }
        assert_eq!(reg.read_field_value_deep(23).as_deref(), Some("抽屉里的值"),
            "抽屉内容子件的字段值必须能被深读写定位");
    }

    /// §86 第4项反向用例：浮层内容子件的运行期态应被整树快照采集并回注。
    #[test]
    fn drawer_child_runtime_state_is_collected() {
        let mut reg = WidgetRegistry::new();
        let mut d = Drawer::new(0.0, 0.0, PANEL_W, WIN_H, "抽屉");
        // 用带文本的输入框：Input 的 runtime_state_snapshot 会认领非空 text。
        let child = ptr(input_at(20.0, 100.0, 200.0, 30.0));
        if let Ok(mut w) = child.lock()
            && let Some(i) = w.as_any_mut().downcast_mut::<Input>() { i.set_text("草稿"); }
        push_child(&mut d, child, 23, "Input", 20.0, 100.0, 200.0, 30.0);
        mount_drawer(&mut reg, 20, d);

        let bound = std::collections::HashMap::new();
        let states = reg.collect_runtime_states(&bound);
        assert!(states.iter().any(|(id, _)| *id == 23),
            "抽屉内容子件的运行期态必须被 collect_runtime_states 递归采集，实得: {:?}",
            states.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    }
}
/// 运行期态自述钩子的**通用递归**（采集 / 深度回注 / bound_attrs 下发）回归。
///
/// 这里刻意不借任何真实容器，而是用一个自定义探针件：要守的恰恰是「新增容器只要覆写
/// `child_widget_entries` 就自动被覆盖」这条契约——旧的手写快照对各自维护一份容器白名单，
/// 换成真实容器来测等于把白名单又写了一遍，测不到契约本身。
#[cfg(test)]
mod runtime_state_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// 探针件：自报一个整数态，并留下采集时收到的 `bound_attrs` 条数（验证上下文真的传到件里）。
    struct StateProbe {
        value: usize,
        seen_bound_count: AtomicUsize,
        children: Vec<(u64, WidgetPtr)>,
    }

    impl StateProbe {
        fn new(value: usize) -> Self {
            Self { value, seen_bound_count: AtomicUsize::new(usize::MAX), children: Vec::new() }
        }
    }

    impl Widget for StateProbe {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
            self.children.clone()
        }
        fn runtime_state_snapshot(&self, bound_attrs: &[String]) -> Option<RuntimeState> {
            self.seen_bound_count.store(bound_attrs.len(), Ordering::SeqCst);
            Some(Box::new(self.value) as RuntimeState)
        }
        fn restore_runtime_state(&mut self, state: RuntimeState) {
            if let Ok(v) = state.downcast::<usize>() {
                self.value = *v;
            }
        }
    }

    fn probe(value: usize) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(StateProbe::new(value)) as Box<dyn Widget>))
    }

    /// 子件**不进主注册表**（容器自持）时也必须被抓到、并且按各自的 `bound_attrs` 下发。
    /// 这是旧 `get_all_stacked_selections` 的头号缺陷：它只扫顶层 `widgets`。
    #[test]
    fn collect_recurses_into_host_owned_children_and_passes_bound_attrs() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        let mut bound: HashMap<u64, Vec<String>> = HashMap::new();
        bound.insert(21, vec!["value".to_string()]);
        let states = reg.collect_runtime_states(&bound);

        assert_eq!(states.len(), 2, "容器自身与宿主自持子件都该被抓到（旧口径只余顶层一件）");
        let ids: Vec<u64> = states.iter().map(|(id, _)| *id).collect();
        assert!(ids.contains(&20) && ids.contains(&21), "应按 (id, 载荷) 交出，实得 {ids:?}");
        // 上下文按 id 各取各的：顶层无声明=0 条，子件声明了 1 条
        let seen_top = |id: u64| {
            let w = reg.get(id).unwrap();
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<StateProbe>().unwrap().seen_bound_count.load(Ordering::SeqCst)
        };
        assert_eq!(seen_top(20), 0, "顶层件未声明绑定 ⇒ 收到空清单");
        let seen_child = {
            let cw = child.lock().unwrap();
            cw.as_any().downcast_ref::<StateProbe>().unwrap().seen_bound_count.load(Ordering::SeqCst)
        };
        assert_eq!(seen_child, 1, "bound_attrs 须按子件 id 下发");
    }

    /// 回注必须能沿同一条递归放回宿主自持的子件，并标脏让增量路径也重绘。
    #[test]
    fn apply_reaches_nested_child_and_marks_dirty() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        reg.apply_runtime_states(vec![(21, Box::new(99usize) as RuntimeState)]);

        assert_eq!(
            child.lock().unwrap().as_any().downcast_ref::<StateProbe>().unwrap().value,
            99,
            "嵌套件顶层 map 里没有，回注须沿 child_widget_entries 深度寻址"
        );
        assert!(reg.dirty_widgets.contains(&21), "回注后须标脏，否则增量渲染不重绘该件");
    }

    /// 两件容错：件在新树里不存在（被删/换 tag）与载荷类型不符都只能静默忽略，
    /// 绝不 panic、也不得把新实例的态改成别的组件搬来的值。
    #[test]
    fn apply_ignores_unknown_id_and_foreign_payload() {
        let mut reg = WidgetRegistry::new();
        let child = probe(7);
        let mut parent = StateProbe::new(3);
        parent.children.push((21, child.clone()));
        reg.insert(20, Arc::new(Mutex::new(Box::new(parent) as Box<dyn Widget>)));

        reg.apply_runtime_states(vec![
            (999, Box::new(1usize) as RuntimeState),
            (20, Box::new(String::from("不属于本件")) as RuntimeState),
        ]);

        let top = reg.get(20).unwrap();
        let g = top.lock().unwrap();
        let p = g.as_any().downcast_ref::<StateProbe>().unwrap();
        assert_eq!(p.value, 3, "载荷类型不符时不得改动本件");
        assert_eq!(child.lock().unwrap().as_any().downcast_ref::<StateProbe>().unwrap().value, 7);
    }
}
/// 门禁：「有选中语义却没写 `:active` 块」这条告警的**判据与去重**。
///
/// 不捕获日志（调用点在 `create_widget_inner`，每次整树重建都跑，为一条 warn! 引一套日志劫持不划算），
/// 而是直接喂 DSL 建树后的 `Component`：本告警历史上最难核的正是「伪类块落在 `active_attributes`
/// 而非 `attributes`」这条取值口，判据测住了，后面的 `tracing::warn!` 只是一行输出。
#[cfg(test)]
mod missing_active_block_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn comp(src: &str) -> Component {
        parse_layout(src).into_iter().next().expect("应解析出一个组件")
    }

    #[test]
    fn lacks_active_block_matches_dsl_declaration() {
        // 只写选中语义、整条没写 `:active` ⇒ 应当告警
        assert!(lacks_active_block(&comp(r#"Button { active: true }"#)), "`active: true` 无 `:active` 块");
        assert!(
            lacks_active_block(&comp(r#"Button { active-group: "g" active-value: "v" }"#)),
            "`active-group` 无 `:active` 块"
        );
        // 写了 `:active` 块就不再是「吃兜底」，哪怕只写了字色
        assert!(
            !lacks_active_block(&comp(r#"Button { active-group: "g" :active { background-color: #409eff } }"#)),
            "显式 `:active` 底色 ⇒ 不报"
        );
        assert!(
            !lacks_active_block(&comp(r#"Button { active-group: "g" :active { color: #ffffff } }"#)),
            "`:active` 只写 color 也算声明过 ⇒ 不报"
        );
        // 无选中语义的普通按钮与本告警无关
        assert!(!lacks_active_block(&comp(r#"Button { text: "普通" }"#)), "无选中语义 ⇒ 不报");
        assert!(
            !lacks_active_block(&comp(r#"Button { background-color: #409eff :hover { color: #ffffff } }"#)),
            "只写 `:hover` 不算声明选中态 ⇒ 不报"
        );
    }

    #[test]
    fn warn_is_emitted_once_per_dsl_position() {
        assert!(should_warn_missing_active("班次|nav|workload"), "首次应当输出");
        assert!(!should_warn_missing_active("班次|nav|workload"), "同一位置重复建树不得刷屏");
        assert!(should_warn_missing_active("班次|nav|critical"), "不同 active-value 视为不同位置");
        assert!(should_warn_missing_active("类型|nav|workload"), "同组不同按钮视为不同位置");
    }
}
/// 门禁：**集合/选项回灌必须穿透到浮层与页内的子件**。
///
/// 缺陷原貌：登记侧一直是全的（`register_dialog_inner_bindings` 会把子件的 `data:` / `options:`
/// 落进 `options_bindings`），断点在**回灌出口只认主注册表 + 一份手写的容器白名单**，而各处清单
/// 互不一致：List/Tree/Table/Cascader/TreeSelect 只认 Tab/ScrollView/Splitter（⇒ 抽屉里的 `List`
/// 永远收不到行数据），Select options 一支反而只认浮层（⇒ Tab 页里的 `Select` 永远收不到选项）。
/// 标量 `{{}}` 走的是另一条（`set_widget_attr` 早已按宿主 `set_inner_widget_attr` 穿透），故表现为
/// 「同一子件上标量生效、集合静默失效」，看上去像 `data:` 写错了字段名。
/// 现统一到 [`WidgetRegistry::locate_inner_widget`] 这一条数值 id 寻址，本模子逐条钉住历史缺口。
///
/// 刻意不经 DSL/工厂建树：要守的是**注册表的寻址口径**，手工挂子件（口径同
/// `host_scope_content_tests`）比把布局引擎引进来更贴近被测点。
#[cfg(test)]
mod inner_data_host_tests {
    use super::*;
    use crate::component::widget::dialog::{Dialog, DialogChild};
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::label::Label;
    use crate::component::widget::list::{ListItemData, List};
    use crate::component::widget::repeater::Repeater;
    use crate::component::widget::select::{Select, SelectOption};
    use crate::component::widget::tab::TabControl;

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    fn read<T: 'static, R>(p: &WidgetPtr, f: impl FnOnce(&T) -> R) -> R {
        let g = p.lock().unwrap();
        f(g.as_any().downcast_ref::<T>().expect("内部子件类型不符"))
    }

    /// 手工挂一个抽屉内容子件（口径同 `Drawer` 建件路径；本测试只关心 id 寻址，不关心几何）
    fn push_drawer_child(d: &mut Drawer, widget: WidgetPtr, id: u64, tag: &str) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 260.0,
            h: 200.0,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    /// 同 `push_drawer_child`，对话框侧
    fn push_dialog_child(d: &mut Dialog, widget: WidgetPtr, id: u64, tag: &str) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 320.0,
            h: 160.0,
            tag: tag.to_string(),
            click_handler: None,
        });
    }

    fn rows(n: usize) -> Vec<Box<dyn ListItemData>> {
        (0..n).map(|i| Box::new(format!("第 {i} 行")) as Box<dyn ListItemData>).collect()
    }

    /// `Repeater` 走 `Arc` 切片入参（不逐行 `clone_box`），测试侧对应造一份。
    fn arc_rows(n: usize) -> Vec<std::sync::Arc<dyn ListItemData>> {
        (0..n).map(|i| std::sync::Arc::new(format!("第 {i} 行")) as std::sync::Arc<dyn ListItemData>).collect()
    }

    /// 主缺口：抽屉里的 `List` 必须能经 `set_list_data_any` 拿到行数据（改造前只有
    /// Tab/ScrollView/Splitter 三种宿主能穿，浮层静默失效）。
    #[test]
    fn drawer_inner_list_receives_collection_data() {
        let mut reg = WidgetRegistry::new();
        let list = ptr(List::new(20.0, 120.0, 260.0, 200.0));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_drawer_child(&mut d, list.clone(), 21, "List");
        reg.insert(20, ptr(d));

        assert!(
            reg.set_list_data_any(21, rows(3)),
            "抽屉里的 List 应收到行数据（改造前的白名单不认 Dialog/Drawer/FloatLayout）"
        );
        assert_eq!(read::<List, _>(&list, |l| l.item_count), 3, "行数据须真的落到那个 List 上");
        assert!(reg.needs_full_render, "内部子件不在脏区体系内，命中后必须整帧重绘才画得出来");
    }

    /// 互补缺口：Tab 页里的 `Select` 必须能收到 options（`set_select_options` 那支白名单独缺 Tab）。
    #[test]
    fn tab_page_select_receives_options() {
        let mut reg = WidgetRegistry::new();
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let mut tmpl = Component::new("Select".to_string());
        tmpl.id = 2;
        tab.add_page_with_template("A", tmpl);
        reg.insert(1, ptr(tab));

        let options = vec![SelectOption::new("苹果", "apple"), SelectOption::new("香蕉", "banana")];
        assert!(reg.set_select_options(2, options), "页内 Select 的 options 绑定应能回灌");

        let host = reg.get(1).expect("Tab 宿主应在主注册表");
        let guard = host.lock().unwrap();
        let tabc = guard.as_any().downcast_ref::<TabControl>().expect("id=1 应为 TabControl");
        let sel = tabc.find_widget_by_id(2).expect("页内件应按 component id 命中");
        assert_eq!(read::<Select, _>(&sel, |s| s.options.len()), 2, "选项须落到页内那个 Select 上");
    }

    /// 同模板多页共享 component id 时，回灌必须命中**当前可见页**——这是 TabControl 覆写
    /// [`Widget::inner_widget_by_numeric_id`] 的唯一理由（默认线性查会命中页序首位的隐藏页）。
    #[test]
    fn tab_current_page_wins_for_shared_template_id() {
        let mut reg = WidgetRegistry::new();
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let mut tmpl = Component::new("Select".to_string());
        tmpl.id = 2;
        tab.add_page_with_template("A", tmpl.clone());
        tab.add_page_with_template("B", tmpl);
        tab.select_page(1);
        reg.insert(1, ptr(tab));

        assert!(reg.set_select_options(2, vec![SelectOption::new("甲", "a")]), "可见页应先被命中");

        let host = reg.get(1).unwrap();
        let guard = host.lock().unwrap();
        let tabc = guard.as_any().downcast_ref::<TabControl>().unwrap();
        // `inner_widget_entries` 按页序交出 ⇒ 第 0 页（隐藏）在前、第 1 页（可见）在后
        let counts: Vec<usize> = tabc
            .inner_widget_entries()
            .iter()
            .filter(|(id, _)| *id == 2)
            .map(|(_, w)| read::<Select, _>(w, |s| s.options.len()))
            .collect();
        assert_eq!(counts.len(), 2, "同模板两页应各有一份 id=2 的实例，实得 {counts:?}");
        assert_eq!(counts, vec![0, 1], "新选项只应落到可见页那一份，隐藏页不得被顶包");
    }

    /// 契约：新增容器**只覆写 `child_widget_entries`** 就自动被回灌覆盖（无需再登记宿主类型）。
    /// 探针件挂在抽屉里 ⇒ 宿主自述那一趟查不到（它只交直接子件），靠全递归兜底命中。
    #[test]
    fn nested_host_owned_child_receives_collection_data() {
        let mut reg = WidgetRegistry::new();
        let list = ptr(List::new(0.0, 0.0, 260.0, 200.0));
        let mut wrapper = InnerProbe::new();
        wrapper.children.push((21, list.clone()));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_drawer_child(&mut d, ptr(wrapper), 22, "InnerProbe");
        reg.insert(20, ptr(d));

        assert!(reg.set_list_data_any(21, rows(2)), "嵌在「宿主的宿主」里的 List 同样要可达（靠 find_widget_deep 兜底）");
        assert_eq!(read::<List, _>(&list, |l| l.item_count), 2, "行数据须落到探针件里的那个 List 上");
    }

    /// `Repeater` 与 List 同属 `data:` 族（旧实现只查顶层），且**类型不符不得当成成功**：
    /// 同一 id 命中了别的组件时返回 false，让上层绑定统计如实反映「没推下去」。
    #[test]
    fn dialog_repeater_receives_data_and_type_mismatch_is_false() {
        let mut reg = WidgetRegistry::new();
        let repeater = ptr(Repeater::new(0.0, 0.0, 320.0, 160.0));
        let label = ptr(Label::new(0.0, 0.0, "占位"));
        let mut dlg = Dialog::new(200.0, 150.0, 400.0, 300.0, "提示");
        push_dialog_child(&mut dlg, repeater.clone(), 31, "Repeater");
        push_dialog_child(&mut dlg, label.clone(), 32, "Label");
        reg.insert(30, ptr(dlg));

        assert!(reg.set_repeater_data(31, &arc_rows(4)), "对话框里的 Repeater 也应收到条目");
        assert_eq!(read::<Repeater, _>(&repeater, |r| r.items.len()), 4, "条目须落到那个 Repeater 上");

        reg.needs_full_render = false;
        assert!(!reg.set_list_data_any(32, rows(2)), "命中的是 Label 而非 List ⇒ 必须报未成功");
        assert!(!reg.needs_full_render, "未命中时不得顺手标脏整帧重绘（会让每帧都退化成整屏重合成）");
    }

    /// 自定义容器替身：只覆写 `child_widget_entries`，不借任何真实容器，以免把宿主白名单重写一遍。
    struct InnerProbe {
        children: Vec<(u64, WidgetPtr)>,
    }

    impl InnerProbe {
        fn new() -> Self {
            Self { children: Vec::new() }
        }
    }

    impl Widget for InnerProbe {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
            self.children.clone()
        }
    }
}
/// 回归护栏：**宿主内部件**（不进主注册表）上的补间与 V4 隐式动画。
///
/// 桌面腿实测暴露的失效链是「主表 miss ⇒ tick 丢弃在途补间」+「隐式动画门只认主表」，
/// 与宿主类型无关；各宿主的穿透臂已由  既有单测覆盖，故本模块只借 `Drawer`
/// 一个宿主挂内部件，专钉**补间链**。
#[cfg(test)]
mod inner_tween_gap_a_tests {
    use super::*;
    use crate::app::state::ImplicitAnimDef;
    use crate::component::widget::dialog::DialogChild;
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::label::Label;
    use crate::component::widget::property_animation::EasingCurve;

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    /// 挂一个抽屉内容子件（口径同 `Drawer` 建件路径；本模块只关心 id 寻址，不关心几何）。
    fn push_child(d: &mut Drawer, widget: WidgetPtr, id: u64) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 260.0,
            h: 100.0,
            tag: "Label".to_string(),
            click_handler: None,
        });
    }

    /// 造一个「抽屉宿主 20 进主表 + 内容 Label 21 只由抽屉持有」的注册表。
    fn host_with_inner() -> (WidgetRegistry, WidgetPtr) {
        let mut reg = WidgetRegistry::new();
        let label = ptr(Label::new(0.0, 0.0, "内部件"));
        label.lock().unwrap().set_size(260.0, 100.0);
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_child(&mut d, label.clone(), 21);
        reg.insert(20, ptr(d));
        assert!(
            !reg.widgets.contains_key(&21),
            "前提：id=21 必须是「不进主注册表」的内部件，否则本组用例测不到缺口"
        );
        (reg, label)
    }

    /// 0.1.16 回归：嵌套宿主内的 `{{}}` 绑定属性必须可达（Splitter → Drawer → Label）。
    /// 修复前 `Splitter::set_inner_widget_attr` 只递归 Splitter/TabControl，
    /// Splitter 面板内二级宿主（Drawer/ScrollView/Dialog/FloatLayout 等）里的行模板子件
    /// 收不到 `background-color` / `color` / `text` 下发，换肤与绑定更新停在首帧初值。
    #[test]
    fn nested_host_inner_attr_reaches_deep_label() {
        use crate::component::widget::splitter::{ContainerWidget, Splitter};

        let (mut reg, label) = host_with_inner();
        let drawer = reg.widgets.remove(&20).expect("抽屉宿主应先在主表");
        let mut splitter = Splitter::new(0.0, 0.0, 800.0, 600.0);
        splitter.containers.push(ContainerWidget {
            widget: drawer,
            id: 20,
            dsl_id: String::new(),
            tag: "Drawer".into(),
            panel: 0,
        });
        reg.insert(10, ptr(splitter));

        reg.set_widget_attr(21, "text", "更新后");
        let got = label.lock().unwrap();
        assert_eq!(
            got.as_any().downcast_ref::<Label>().unwrap().text,
            "更新后",
            "Splitter 二级宿主内 Label 的 text 绑定必须送达"
        );
    }

    fn height_of(p: &WidgetPtr) -> f32 {
        let g = p.lock().unwrap();
        g.as_any()
            .downcast_ref::<Label>()
            .expect("内部件应为 Label")
            .get_size()
            .1
    }

    /// V2 主缺口：目标件不在主表时，在途补间必须**活过 tick** 并把终值写进那个内部件。
    /// 修复前本处只查主表 ⇒ 第一帧 tick 就把补间整条 `remove` 丢弃，件上尺寸恒停在起值。
    /// 取 `duration = 0` 让首帧直接完成，读数与真实时钟解耦。
    #[test]
    fn inner_widget_tween_survives_tick_and_lands_final_value() {
        let (mut reg, label) = host_with_inner();
        let (from, to) = reg
            .tween_endpoints("100px", "200px", "height")
            .expect("height 两端点应可插值");
        reg.push_tween(21, "height", from, to, 0, EasingCurve::Linear);
        assert_eq!(reg.active_tweens.len(), 1);

        let (has_anim, _) = reg.tick_loading_widgets();

        assert_eq!(height_of(&label), 200.0, "补间终值须经穿透出口落到内部件上");
        assert!(has_anim, "推进过补间就要回报 has_anim，否则保活节拍会提前停");
        assert!(reg.active_tweens.is_empty(), "duration=0 ⇒ 首帧即完成并移除");
        assert_eq!(
            reg.attr_value_memo
                .get(&21)
                .and_then(|m| m.get("height"))
                .map(|s| s.as_str()),
            Some("200"),
            "终值必须固化进 memo：否则下一轮绑定重放会把像素打回旧值"
        );
    }

    /// V4 主缺口：`collect_states_walk` 是全树递归 ⇒ 内部件同样会登记 `ImplicitAnimation`
    /// 与基态字面量，但隐式动画门此前只认主表 ⇒ 声明「登记了却永不起补」，值被立即写走。
    #[test]
    fn implicit_animation_gate_accepts_inner_widget() {
        let (mut reg, label) = host_with_inner();
        reg.implicit_anims.insert(
            21,
            vec![ImplicitAnimDef {
                property: String::new(),
                duration_ms: 400,
                easing: EasingCurve::Linear,
            }],
        );
        reg.state_base_values.insert(
            21,
            HashMap::from([("height".to_string(), "100px".to_string())]),
        );

        reg.set_widget_attr(21, "height", "200px");

        assert_eq!(reg.active_tweens.len(), 1, "内部件宿主上的隐式动画应起一条补间");
        assert_eq!(reg.active_tweens[0].target, 21);
        assert_eq!(reg.active_tweens[0].attr, "height");
        assert_eq!(height_of(&label), 100.0, "起补即**不立即写**，逐帧由 tick 推进");
    }

    /// 反向门：id 既不在主表、也不是任何宿主持有的内部件（件已随子树重建消失）⇒ 不得留下
    /// 悬空补间、也不得 panic。这条同时钉住「寻址门」的存在 —— 少它就得为每次穿透 miss
    /// 付一趟全递归。
    #[test]
    fn implicit_animation_ignores_vanished_target() {
        let (mut reg, _label) = host_with_inner();
        reg.implicit_anims.insert(
            999,
            vec![ImplicitAnimDef {
                property: String::new(),
                duration_ms: 400,
                easing: EasingCurve::Linear,
            }],
        );
        reg.state_base_values.insert(
            999,
            HashMap::from([("height".to_string(), "100px".to_string())]),
        );

        reg.set_widget_attr(999, "height", "200px");

        assert!(
            reg.active_tweens.is_empty(),
            "既不存在也非内部件的 id 不得起补（否则补间会永远挂在表里空转节拍）"
        );
    }

    /// 未声明隐式动画时，立即赋值仍要照旧经穿透落到内部件上：新增的门只接管「有声明」的那批，
    /// 不得把 V3 既有语义吞掉。
    #[test]
    fn inner_widget_immediate_write_still_lands() {
        let (mut reg, label) = host_with_inner();
        reg.set_widget_attr(21, "height", "150px");
        assert!(reg.active_tweens.is_empty(), "无隐式声明 ⇒ 不起补");
        assert_eq!(
            height_of(&label),
            150.0,
            "V3 立即赋值链不得被新增的隐式门截断"
        );
    }

    /// 补间自增殖回归：tick 若误走 `set_widget_attr`，其开头的 V4 门会在「补间写回」上再起
    /// 一条补间 ⇒ 每帧新增一条。本例给同一个件同时挂着隐式声明，跑两帧，表里必须恒为 1 条。
    #[test]
    fn inner_tween_does_not_self_replicate_across_frames() {
        let (mut reg, label) = host_with_inner();
        reg.implicit_anims.insert(
            21,
            vec![ImplicitAnimDef {
                property: String::new(),
                duration_ms: 400,
                easing: EasingCurve::Linear,
            }],
        );
        let (from, to) = reg
            .tween_endpoints("100px", "200px", "height")
            .expect("height 两端点应可插值");
        reg.push_tween(21, "height", from, to, 100_000, EasingCurve::Linear);

        reg.tick_loading_widgets();
        assert_eq!(reg.active_tweens.len(), 1, "第 1 帧后仍应只有一条在途补间");
        reg.tick_loading_widgets();
        assert_eq!(
            reg.active_tweens.len(),
            1,
            "第 2 帧后仍须是 1 条（若 tick 走 set_widget_attr，这里会涨成 2、3、…）"
        );
        assert!(
            (height_of(&label) - 100.0).abs() < 1.0,
            "duration 极大 ⇒ 两帧后仍应在起值附近，不得被跳到终值"
        );
    }
}
///  `opacity` 运行期腿回归（唯一真源 `ALPHA_OWN` + 三条写入腿 + 两条读取腿）。
///
/// **id 段刻意取 780_001+ 并逐用例再分段**：`ALPHA_OWN` 是进程级全局表，而单测默认多线程并行，
/// `clear()` 也刻意不复位它（复位会让并存的多个 registry 互相抹数据）。独占 id 段 = 用例之间
/// 天然互不干扰，无需引入全局锁或串行属性（那会把「并行安全」本身变成测不出来的东西）。
///
/// 与已交付的两批金标分工：`locate.rs::alpha_value_tests` 钉**换算尺**（值形态→系数），
/// `graphics/render.rs::alpha_stack_tests` 钉**渲染层作用域**（父链乘算/配对/泄漏）；本模块只钉
/// 「运行期那三条腿有没有把值写进那张表、以及写了之后脏约定对不对」。
#[cfg(test)]
mod opacity_runtime_legs_tests {
    use super::*;
    use crate::component::widget::dialog::DialogChild;
    use crate::component::widget::drawer::Drawer;
    use crate::component::widget::label::Label;
    use crate::component::widget::property_animation::EasingCurve;
    use huiyu_gui_graphics::render::{blend_alpha, AlphaStack};
    use huiyu_gui_graphics::shape::Shape;

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    fn memo(reg: &WidgetRegistry, id: u64) -> Option<String> {
        reg.attr_value_memo.get(&id).and_then(|m| m.get("opacity")).cloned()
    }

    /// 挂一个抽屉内容子件（形态同 `inner_tween_gap_a_tests`：内层件**不进**主注册表）。
    fn push_drawer_child(d: &mut Drawer, widget: WidgetPtr, id: u64) {
        d.content_children.push(DialogChild {
            widget,
            id,
            dsl_id: String::new(),
            base_x: 0.0,
            base_y: 0.0,
            w: 260.0,
            h: 100.0,
            tag: "Label".to_string(),
            click_handler: None,
        });
    }

    /// 「抽屉宿主进主表 + 内容 Label 只由抽屉持有」；返回 (注册表, 宿主 id, 内层件 id)。
    fn host_with_inner(host: u64, inner: u64) -> (WidgetRegistry, WidgetPtr) {
        let mut reg = WidgetRegistry::new();
        let label = ptr(Label::new(0.0, 0.0, "内部件"));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 600.0, "消息");
        push_drawer_child(&mut d, label.clone(), inner);
        reg.insert(host, ptr(d));
        assert!(
            !reg.widgets.contains_key(&inner),
            "前提：内层件必须不进主注册表，否则本组用例测不到「内层件独立生效」这条覆盖面"
        );
        (reg, label)
    }

    fn layout_for(id: u64) -> LayoutResult {
        LayoutResult {
            id,
            name: "Label".to_string(),
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 40.0,
            children: Vec::new(),
        }
    }

    /// 表的行为契约：只存非 255 ⇒ 写 255 是**撤销登记**而不是占位，表长与「真正透明的件数」同阶。
    /// 不这样约定，整树重建 + 动画收尾会把每个见过的件永久留在表里（读着 255、白占内存）。
    #[test]
    fn alpha_own_table_round_trips_and_unregisters_on_opaque() {
        let id = 780_001_u64;
        assert_eq!(widget_alpha_own(id), 255, "未登记 = 不透明（缺省即默认态）");

        set_widget_alpha_own(id, 128);
        assert_eq!(widget_alpha_own(id), 128);
        assert!(ALPHA_OWN.read().unwrap().contains_key(&id));

        set_widget_alpha_own(id, 255);
        assert_eq!(widget_alpha_own(id), 255);
        assert!(
            !ALPHA_OWN.read().unwrap().contains_key(&id),
            "写 255 必须 remove：留着条目就是随重建累积的死数据"
        );
    }

    /// 读取腿之一：脏渲染路径拿不到渲染栈 ⇒ 按 `widget_parents`（父链）现算累积值。
    /// 这里钉三点：跨「未声明层」仍然相乘、链头就是自身值、登记成环时靠限深兜住不失控。
    #[test]
    fn effective_alpha_multiplies_the_registered_parent_chain() {
        let (root, mid, leaf) = (780_010_u64, 780_011, 780_012);
        let mut reg = WidgetRegistry::new();
        reg.set_parent(mid, root);
        reg.set_parent(leaf, mid);
        set_widget_alpha_own(root, 204);
        set_widget_alpha_own(mid, 255); // 中间层没写 opacity ⇒ 不该影响结果
        set_widget_alpha_own(leaf, 128);

        assert_eq!(reg.widget_alpha_effective(root), 204, "链头 = 自身值");
        assert_eq!(
            reg.widget_alpha_effective(mid),
            204,
            "自身 255 的中间层必须恒等透传父级系数（否则嵌套一层就把透明度丢了）"
        );
        assert_eq!(
            reg.widget_alpha_effective(leaf),
            blend_alpha(128, 204),
            "父链逐级相乘（CSS opacity 级联口径）"
        );
        assert_eq!(reg.widget_alpha_effective(leaf), 102, "读数钉死：128×204 ⇒ 102");

        // 环：`set_parent` 只挡自环，两节点互为父辈仍会登记成功 ⇒ 靠 256 限深兜住。
        // 本断言的价值是「调用返回了」这件事本身（无界循环会挂死测试线程）。
        let (a, b) = (780_013_u64, 780_014);
        reg.set_parent(a, b);
        reg.set_parent(b, a);
        set_widget_alpha_own(a, 128);
        set_widget_alpha_own(b, 128);
        assert!(
            reg.widget_alpha_effective(a) <= 128,
            "成环时必须由限深保护退出并给出一个合法系数，绝不 panic / 死循环"
        );
    }

    /// 写入腿 (a) 静态声明 / 绑定重放（`set_widget_attr` 主表臂）。
    /// 两个关键语义：**不碰控件**（opacity 不是任何控件的字段，碰了就与渲染层系数相乘 ⇒ 双暗）、
    /// 以及**整帧而非标脏**（增量帧只重画该件、擦不掉它上一帧的不透明像素，淡出会「淡不下去」）。
    #[test]
    fn static_write_lands_on_global_table_and_forces_full_frame() {
        let id = 780_020_u64;
        let mut reg = WidgetRegistry::new();
        let label = ptr(Label::new(0.0, 0.0, "原文"));
        reg.insert(id, label.clone());
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();

        reg.set_widget_attr(id, "opacity", "0.5");

        assert_eq!(widget_alpha_own(id), 128);
        assert!(
            reg.needs_full_render,
            "透明度变淡必须整帧：render_dirty_window 的增量分支不 clear、也不重画父背景"
        );
        assert!(reg.dirty_widgets.contains(&id));
        assert_eq!(memo(&reg, id).as_deref(), Some("0.5"), "终值要固化进 memo 供重放比对");
        assert_eq!(
            label.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().text,
            "原文",
            "opacity 不得下发给控件（否则渲染层系数 × 控件系数 = 双暗）"
        );

        reg.needs_full_render = false;
        reg.set_widget_attr(id, "opacity", "0.5");
        assert!(
            !reg.needs_full_render,
            "同值重放不得再置整帧：绑定每轮回调都会重放，否则编辑器视图逐帧全屏重合成"
        );
    }

    /// 运行期口径与静态口径**刻意不同**：静态声明把不可解析折成 255（等价于没写），
    /// 运行期写入把不可解析当作「保持现值」——表达式的瞬时坏值不该抹掉已生效的透明度。
    #[test]
    fn unparsable_runtime_value_keeps_current_alpha() {
        let id = 780_030_u64;
        let mut reg = WidgetRegistry::new();
        reg.insert(id, ptr(Label::new(0.0, 0.0, "x")));
        reg.set_widget_attr(id, "opacity", "0.5");
        assert_eq!(widget_alpha_own(id), 128);

        reg.needs_full_render = false;
        reg.set_widget_attr(id, "opacity", "abc");

        assert_eq!(
            widget_alpha_own(id),
            128,
            "不可解析 ⇒ 保持现值，绝不折成不透明（与 component_alpha 的兜底相反且刻意）"
        );
        assert!(!reg.needs_full_render, "值没变就什么都不该动");
    }

    /// 写入腿 (b) 宿主内层件。用户拍板的覆盖面是「全量覆盖（含内层件独立生效）」⇒
    /// 内层件自己的 `opacity` 必须落表，且**不得顺手把宿主也改透明**。
    /// 第二半钉住「拦截点必须在 `inner_memo_key` 之前」：未命中时若先写 memo，绑定重放同值会
    /// 被永久判为「未变」而不再下发（件随子树重建消失再回来时就不再透明）。
    #[test]
    fn inner_widget_opacity_penetrates_without_touching_the_host() {
        let (host, inner, vanished) = (780_040_u64, 780_041, 780_042);
        let (mut reg, _label) = host_with_inner(host, inner);
        reg.needs_full_render = false;

        reg.set_widget_attr(inner, "opacity", "0.25");

        assert_eq!(widget_alpha_own(inner), 64, "内层件的 opacity 必须独立落全局表");
        assert_eq!(widget_alpha_own(host), 255, "宿主不该被连带透明（级联由渲染栈负责）");
        assert!(
            reg.needs_full_render,
            "内层件不在脏区体系内，增量帧画不出来 ⇒ 必须整帧"
        );

        assert!(
            !reg.set_inner_attr_penetrating(vanished, "opacity", "0.5"),
            "既不在主表也不是任何宿主的内部件 ⇒ 报未命中"
        );
        assert_eq!(widget_alpha_own(vanished), 255);
        assert!(
            memo(&reg, vanished).is_none(),
            "未命中绝不能污染 memo：污染后同值重放会被判「未变」而永不再下发"
        );
    }

    /// 写入腿 (c) 补间 tick。主表腿自己拦截，内层件腿复用 (b) 的穿透出口 ⇒ 两条路都要真的落值。
    /// 取 `duration = 0` 让首帧即完成，读数与真实时钟解耦。
    #[test]
    fn tween_leg_writes_alpha_on_both_main_and_inner_targets() {
        let (id, host, inner) = (780_050_u64, 780_051, 780_052);
        let mut reg = WidgetRegistry::new();
        reg.insert(id, ptr(Label::new(0.0, 0.0, "淡出")));

        let (one, zero) = reg
            .tween_endpoints("1", "0", "opacity")
            .expect("opacity 是 Number 族，两端点应可插值");
        reg.push_tween(id, "opacity", one, zero, 0, EasingCurve::Linear);
        let (has_anim, _) = reg.tick_loading_widgets();

        assert_eq!(
            widget_alpha_own(id),
            0,
            "淡出终值必须写进表：旧实现只动插值器、像素恒停在起值"
        );
        assert_eq!(memo(&reg, id).as_deref(), Some("0"));
        assert!(has_anim, "推进过补间就要回报 has_anim，否则保活节拍提前停");
        assert!(reg.needs_full_render);
        assert!(reg.active_tweens.is_empty(), "duration=0 ⇒ 首帧即完成并移除");

        let (mut reg2, _label) = host_with_inner(host, inner);
        let (one2, half) = reg2
            .tween_endpoints("1", "0.5", "opacity")
            .expect("opacity 应可插值");
        reg2.push_tween(inner, "opacity", one2, half, 0, EasingCurve::Linear);
        reg2.tick_loading_widgets();
        assert_eq!(
            widget_alpha_own(inner),
            128,
            "主表 miss 不等于目标件消失：内层件补间须走穿透出口继续推进"
        );
        assert_eq!(widget_alpha_own(host), 255, "补间只该动内层件自己");
    }

    /// seed 唯一落点：`create_widget` 是**所有**件的唯一创建口（顶层件与各宿主内层件都从这里过），
    /// 故整树重建天然把运行期写入覆盖回 DSL 值 —— 与 X/Y 动画「重建后回落 DSL」同规格。
    #[test]
    fn seed_at_create_widget_overwrites_runtime_write_with_dsl_value() {
        let (top, kid) = (780_060_u64, 780_061);
        let mut comp = Component::new("Label".to_string());
        comp.id = top;
        comp.attributes
            .insert("opacity".to_string(), AttrValue::Number(0.5, None));
        let mut child = Component::new("Label".to_string());
        child.id = kid;
        child.attributes
            .insert("opacity".to_string(), AttrValue::Number(0.25, None));

        set_widget_alpha_own(top, 20); // 模拟运行期（动画/伪类）先写过一次
        set_widget_alpha_own(kid, 20);

        create_widget(&comp, &layout_for(top), 1.0);
        create_widget(&child, &layout_for(kid), 1.0);

        assert_eq!(widget_alpha_own(top), 128, "建件即按 DSL 声明 seed，覆盖运行期写入");
        assert_eq!(widget_alpha_own(kid), 64);

        // 未声明 opacity 的件：seed 写 255 ⇒ 撤销登记，不留残留条目。
        let plain = 780_062_u64;
        let mut p = Component::new("Label".to_string());
        p.id = plain;
        set_widget_alpha_own(plain, 100);
        create_widget(&p, &layout_for(plain), 1.0);
        assert_eq!(widget_alpha_own(plain), 255, "重建后未声明者必须回不透明");
        assert!(!ALPHA_OWN.read().unwrap().contains_key(&plain));

        assert_eq!(widget_alpha_own(top), 128, "一个件的重建不得波及其他件");
    }

    /// 记录「件在 render 里看到的生效系数」的空渲染器：按真实后端口径持有 [`AlphaStack`]，
    /// 于是这里量到的是后端 `draw_shape` 即将烘焙的那个值。
    /// 用 `Arc<Mutex<…>>` 而非 `Cell`——[`Render`] 要求 `Send + Sync`。
    struct AlphaProbe {
        stack: AlphaStack,
        seen: Arc<Mutex<Vec<u8>>>,
    }

    impl AlphaProbe {
        fn new(seen: Arc<Mutex<Vec<u8>>>) -> Self {
            Self { stack: AlphaStack::default(), seen }
        }
        fn last(&self) -> Option<u8> {
            self.seen.lock().unwrap().last().copied()
        }
    }

    impl Render for AlphaProbe {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn push_alpha(&mut self, alpha: u8) {
            self.stack.push(alpha);
        }
        fn pop_alpha(&mut self) {
            self.stack.pop();
        }
        fn current_alpha(&self) -> u8 {
            self.stack.top()
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    /// 把自己「看到的系数」记进日志的替身件（不画像素，只报读数）。
    struct AlphaTarget {
        seen: Arc<Mutex<Vec<u8>>>,
    }

    impl Widget for AlphaTarget {
        fn render(&self, render: &mut dyn Render) {
            self.seen.lock().unwrap().push(render.current_alpha());
        }
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    }

    /// 两条读取腿必须给出同一个系数：主递归按「父链已在栈上、本件压自身值」，脏路径按
    /// `widget_alpha_effective` 现算父链。二者一旦分叉，鼠标划过之后透明度就会跳变
    /// （增量帧与整帧不一致是  判据 6 的残影同族）。
    #[test]
    fn dirty_path_and_render_stack_agree_on_the_coefficient() {
        let (parent, child) = (780_070_u64, 780_071);
        set_widget_alpha_own(parent, 204);
        set_widget_alpha_own(child, 128);

        // —— 增量腿：registry 只有 id，靠父链现算 ——
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut reg = WidgetRegistry::new();
        reg.insert(child, ptr(AlphaTarget { seen: log.clone() }));
        reg.set_parent(child, parent);
        reg.dirty_widgets.insert(child);
        let mut probe = AlphaProbe::new(log.clone());
        reg.render_dirty_widgets(&mut probe);
        let dirty = probe.last().expect("增量腿应画一笔");

        // —— 整帧腿：主递归已压父链，本件只压自身值 ——
        let log2 = Arc::new(Mutex::new(Vec::new()));
        let widget = ptr(AlphaTarget { seen: log2.clone() });
        let mut probe2 = AlphaProbe::new(log2.clone());
        probe2.push_alpha(widget_alpha_own(parent));
        render_child_in_alpha(&**widget.lock().unwrap(), &mut probe2, child);
        let full = probe2.last().expect("整帧腿应画一笔");

        // 父级作用域在此弹出 = 主递归里父件那一轮迭代收尾；弹出后必须归零，否则系数会漏进下一帧。
        probe2.pop_alpha();

        assert_eq!(dirty, full, "两条腿系数必须一致");
        assert_eq!(dirty, 102, "读数钉死：父 204 × 子 128 ⇒ 102");
        assert_eq!(probe2.stack.depth(), 0, "push/pop 必须配平，否则系数会漏进下一帧");
    }

    /// [`render_child_in_alpha`] 的恒等短路：未写 opacity 的存量件连一次栈操作都不该多付。
    #[test]
    fn render_child_in_alpha_skips_the_stack_for_opaque_widgets() {
        let id = 780_080_u64;
        let log = Arc::new(Mutex::new(Vec::new()));
        let widget = ptr(AlphaTarget { seen: log.clone() });
        let mut probe = AlphaProbe::new(log.clone());

        render_child_in_alpha(&**widget.lock().unwrap(), &mut probe, id);
        assert_eq!(probe.last(), Some(255));
        assert_eq!(probe.stack.depth(), 0, "255 直转不压栈（存量页面零开销）");

        set_widget_alpha_own(id, 128);
        let mut probe = AlphaProbe::new(log.clone());
        render_child_in_alpha(&**widget.lock().unwrap(), &mut probe, id);
        assert_eq!(probe.last(), Some(128));
        assert_eq!(probe.stack.depth(), 0, "压栈也必须已配平");
    }
}
///  Dropdown 余项回归（X2 面板滚动 / X3 分割线定名 / X4 触发器图标 / X9 鼠标移动接线）。
///
/// 与 `dropdown.rs` 里的几何/绘制单测分工：本模块只钉**注册表接线**——工厂解析、
/// 鼠标移动/滚轮在真实派发链上的效果（组件自己单测够不到 `WidgetRegistry`）。
#[cfg(test)]
mod dropdown_m43_tests {
    use super::*;
    use crate::component::widget::context_menu::ContextMenuItem;
    use crate::component::widget::dropdown::Dropdown;
    use crate::component::widget::list::List;
    use crate::event::EventType;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    fn read<T: 'static, R>(p: &WidgetPtr, f: impl FnOnce(&T) -> R) -> R {
        let g = p.lock().unwrap();
        f(g.as_any().downcast_ref::<T>().expect("组件类型不符"))
    }

    /// 建一个 `n` 项的 Dropdown（使用独立 `command` 字段）
    fn dropdown_at(x: f32, y: f32, n: usize) -> Dropdown {
        let mut dd = Dropdown::new(x, y, 120.0, 32.0);
        dd.set_items((0..n).map(|i| ContextMenuItem::leaf(format!("item{}", i))).collect());
        dd
    }

    /// X3 + X4：从 `.ui` 文本一路走到工厂臂。
    ///
    /// 病例：文档与演示页一律写 `DropdownItem { separator: true }`，工厂却只读 `divided`
    /// ⇒ 分割线节点落成**空 label 的可点菜单项**，点它还会以空 command 派发 `@command`。
    #[test]
    fn factory_treats_separator_as_pure_divider() {
        let comps = parse_layout(
            r#"Dropdown { name: "actions" label: "更多" icon: "★" width: 120px height: 36px
                  DropdownItem { label: "编辑"; command: "edit" }
                  DropdownItem { separator: true }
                  DropdownItem { label: "删除"; command: "del"; disabled: true }
              }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Dropdown");
        let dd_ref = p.lock().unwrap();
        let dd = dd_ref.as_any().downcast_ref::<Dropdown>().unwrap();

        // X4：触发器 icon 与 DropdownItem 的 icon 同口径（都是字符串字面量）
        assert_eq!(dd.icon.as_deref(), Some("★"), "icon: \"★\" 应落到触发器图标");
        assert_eq!(dd.name, "actions", "按名门面必须能命中 DSL name");
        // X3：2 个菜单项 + 1 条分割线，且分割线节点不得再产出可点项
        assert_eq!(dd.items.len(), 3, "应为「编辑 / 分割线 / 删除」三项");
        assert!(dd.items[1].separator, "中间项须是分割线");
        assert_eq!(
            dd.items.iter().filter(|i| !i.separator && i.label.is_empty()).count(),
            0,
            "不得出现空 label 的可点项（旧实现以空 command 派发 @command）"
        );
        assert!(!dd.items[2].enabled, "disabled: true 须落到菜单项");
        assert_eq!(dd.items[0].command.as_deref(), Some("edit"));
        assert!(dd.items[0].shortcut.is_none(), "command 不得占用快捷键提示");
    }

    /// X3 兼容口径：Element-Plus 式 `divided: true` 仍在**该项之前**插分割线、菜单项照常产出。
    #[test]
    fn factory_keeps_divided_as_divider_before_item() {
        let comps = parse_layout(
            r#"Dropdown { label: "更多" width: 120px height: 36px
                  DropdownItem { label: "甲"; command: "a" }
                  DropdownItem { label: "乙"; command: "b"; divided: true }
              }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Dropdown");
        let dd_ref = p.lock().unwrap();
        let dd = dd_ref.as_any().downcast_ref::<Dropdown>().unwrap();
        assert_eq!(dd.items.len(), 3, "divided 的项前该多出一条分割线");
        assert_eq!(dd.items[0].label, "甲");
        assert!(dd.items[1].separator);
        assert_eq!(dd.items[2].label, "乙");
    }

    /// Preview 工厂臂：从 `.ui` 文本建出 `Preview`，`src`/`type`/`page`/`show-toolbar` 落到字段；
    /// 显式 `type` 应覆盖按扩展名的探测（`.pdf` 探为 Pdf，但 `type: "word"` 应判 Word）。
    /// 与 feature 无关（setter 只存路 + 纯字符串类型探测），桩/真后端下均成立。
    #[test]
    fn factory_builds_preview_with_src_type_page() {
        use crate::component::widget::preview::Preview;
        use crate::component::widget::preview_backend::PreviewKind;
        let comps = parse_layout(
            r#"Preview { src: "assets/docs/demo.pdf" type: "word" page: 2 show-toolbar: true width: 300px height: 200px }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Preview");
        let g = p.lock().unwrap();
        let pv = g.as_any().downcast_ref::<Preview>().expect("组件类型不符");
        assert_eq!(pv.src.as_deref(), Some("assets/docs/demo.pdf"), "src 应落到字段");
        assert_eq!(pv.page, 2, "page 应落到字段");
        assert!(pv.show_toolbar, "show-toolbar 应落到字段");
        assert_eq!(pv.kind, PreviewKind::Word, "显式 type 应覆盖扩展名探测");
    }

    /// X9：展开后鼠标在面板里移动须刷新高亮行并标脏 Overlay 层。
    ///
    /// 病例：`grep "dropdown::Dropdown"` 在鼠标移动的两条路径（Overlay 早退分支与基础层通用
    /// 循环）上都找不到臂 ⇒ 面板项恒不高亮、`is_hovered` 恒 false、`trigger: "hover"` 永不展开。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn mouse_move_highlights_panel_row() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let dd = ptr(dropdown_at(100.0, 100.0, 4));
        reg.insert(1, dd.clone());

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(160.0, 116.0, &mut render);
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "点触发器应展开");
        assert!(reg.overlay_entries.iter().any(|e| e.source_id == 1), "展开须注册 Overlay");

        let (px, py, _pw, _ph) = read::<Dropdown, _>(&dd, |d| d.panel_rect());
        reg.overlay_dirty = false;
        let _ = reg.handle_mouse_move(px + 10.0, py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H + 2.0);
        assert_eq!(read::<Dropdown, _>(&dd, |d| d.hovered_index_snapshot()), 1, "第 2 行该被悬停高亮");
        assert!(reg.overlay_dirty, "悬停行变化须标脏 Overlay 层重绘");

        // 移出面板：高亮行归零（面板保持展开，收起由点击/防抖负责）
        let _ = reg.handle_mouse_move(700.0, 560.0);
        assert_eq!(read::<Dropdown, _>(&dd, |d| d.hovered_index_snapshot()), -1, "移出面板须取消高亮");
    }

    /// X9：`trigger: "hover"` 的 150ms 防抖现在真的会被驱动（移动路径接入后才能到期展开）。
    #[test]
    fn hover_trigger_expands_after_debounce() {
        use std::time::Duration;
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let mut dd = dropdown_at(100.0, 100.0, 3);
        dd.trigger_mode = "hover".to_string();
        let dd = ptr(dd);
        reg.insert(1, dd.clone());

        // 第一次进入触发器：只起防抖，不立刻展开
        let _ = reg.handle_mouse_move(160.0, 116.0);
        assert!(!read::<Dropdown, _>(&dd, |d| d.is_expanded), "防抖期内不该展开");
        assert!(read::<Dropdown, _>(&dd, |d| d.is_hovered), "触发器 hover 态须被接线");

        std::thread::sleep(Duration::from_millis(170));
        let events = reg.handle_mouse_move(160.0, 116.0);
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "超过 150ms 后须展开");
        assert!(reg.overlay_entries.iter().any(|e| e.source_id == 1), "hover 展开也须注册 Overlay");
        assert!(
            events.iter().any(|e| e.event_type == EventType::VisibleChange && e.widget_id == 1),
            "展开须派发 @visible-change"
        );
    }

    /// BUG-003 回归：报告「点『文件』只高亮、无子菜单；点『编辑』正常」。
    /// 根因不是 DSL/子菜单解析（已由 menu_bar::tests 证明三项都在），而是注册表
    /// **hover 先展开 → 点击同一项走 Overlay 命中路径 → `handle_click` 判「再点同项收起」**，
    /// 于是用户搬动鼠标到「文件」的那一拍 hover 开了，紧接着的点击又把它关了，
    /// 停在仅 hover 高亮、面板消失态。此测试钉住「hover 展开后同项点击不应被当收起」。
    #[test]
    fn menubar_hover_then_click_same_keeps_open() {
        use crate::component::widget::menu_bar::{MenuBar, MenuItem};
        let mut mb = MenuBar::new(10.0, 10.0, 400.0);
        mb.add_menu(MenuItem::new("文件").with_submenu(vec![MenuItem::new("新建"), MenuItem::new("退出")]));
        mb.add_menu(MenuItem::new("编辑").with_submenu(vec![MenuItem::new("复制"), MenuItem::new("粘贴")]));
        let mbp = ptr(mb);
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(7, mbp.clone());

        // hover 落在「文件」列 → 展开并注册 Overlay（模拟用户把鼠标移过去）
        let _ = reg.handle_mouse_move(20.0, 25.0);
        assert!(read::<MenuBar, _>(&mbp, |m| m.is_open()), "hover 应已展开「文件」");
        assert!(reg.overlay_entries.iter().any(|e| e.source_id == 7), "hover 展开须注册 Overlay");

        // 用户点击同一项「文件」：期望仍展开（不因 hover 已开而误判成「再点收起」）
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let _ = reg.handle_mouse_click(20.0, 25.0, &mut render);
        assert!(read::<MenuBar, _>(&mbp, |m| m.is_open()), "hover 后的同项点击须保持展开");
        assert!(reg.overlay_entries.iter().any(|e| e.source_id == 7), "同项点击须保留 Overlay");

        // 已由点击确认过，再点同一项才按切换语义收起（防止把菜单变成永远关不掉）
        let _ = reg.handle_mouse_click(20.0, 25.0, &mut render);
        assert!(!read::<MenuBar, _>(&mbp, |m| m.is_open()), "确认后的再次同项点击应收起");
        assert!(!reg.overlay_entries.iter().any(|e| e.source_id == 7), "收起须注销 Overlay");
    }

    /// X2：光标落在展开的面板上时滚轮只滚面板，不外泄给背后的列表。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn wheel_over_panel_scrolls_dropdown_only() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let bg = ptr(List::new(60.0, 120.0, 300.0, 200.0));
        reg.insert(9, bg.clone());
        let dd = ptr(dropdown_at(100.0, 60.0, 12));
        reg.insert(1, dd.clone());

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(160.0, 76.0, &mut render);
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "前置装配：面板应已展开");

        let (px, py, _pw, ph) = read::<Dropdown, _>(&dd, |d| d.panel_rect());
        assert!((ph - d_visible(&dd)).abs() < 0.01, "面板高须是钳制后的可见高");
        reg.overlay_dirty = false;
        let _ = reg.handle_mouse_wheel(px + 10.0, py + ph - 10.0, 0.0, -30.0);

        assert!(read::<Dropdown, _>(&dd, |d| d.panel_scroll_value()) > 0.0, "面板应被滚走");
        assert!(reg.overlay_dirty, "面板滚动须折算为 Overlay 重绘");
        assert_eq!(read::<List, _>(&bg, |l| l.scroll_offset), 0.0, "被遮在背后的列表不得被带动");

        // 面板滚到底后越过上限；光标移出面板后滚轮交还给背后列表
        let _ = reg.handle_mouse_wheel(px + 10.0, py + ph - 10.0, 0.0, -9999.0);
        let max = read::<Dropdown, _>(&dd, |d| d.panel_scroll_max());
        assert!((read::<Dropdown, _>(&dd, |d| d.panel_scroll_value()) - max).abs() < 0.01, "偏移须夹在上限");
    }

    /// 演示页与工厂同口径（五处同步的第五处）：`huiyu-gui-example/assets/ui/ac/dropdown_content.ui`
    /// 里「12 项长列表」须真落成 12 项并进入限高滚动，整页不得有 `separator: true` 造出的
    /// 空 label 可点项。文档、演示页、工厂三者只要有一处漂移，这条就会红。
    #[test]
    fn example_dropdown_page_matches_factory_semantics() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../huiyu-gui-example/assets/ui/ac/dropdown_content.ui"
        );
        // 只构建 core 时示例目录可以缺席（裁剪打包场景），不必因此红。
        let Ok(src) = std::fs::read_to_string(path) else { return };
        let comps = parse_layout(&src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);

        // Dropdown 全嵌在 HLayout 里 ⇒ 必须递归配对 (组件, 布局)，只扫顶层会一件都漏掉
        fn walk(
            comps: &[huiyu_gui_ui::tree::tokenizer::Component],
            lays: &[huiyu_gui_ui::tree::locate::LayoutResult],
            out: &mut Vec<(huiyu_gui_ui::tree::tokenizer::Component, huiyu_gui_ui::tree::locate::LayoutResult)>,
        ) {
            for (c, l) in comps.iter().zip(lays.iter()) {
                out.push((c.clone(), l.clone()));
                walk(&c.children, &l.children, out);
            }
        }
        let mut nodes = Vec::new();
        walk(&comps, &layouts, &mut nodes);

        let mut panels = 0usize;
        let mut empty_label_items = 0usize;
        let mut long_count = 0usize;
        let mut long_visible_rows = 0usize;
        for (c, l) in &nodes {
            if !c.tag.eq_ignore_ascii_case("Dropdown") {
                continue;
            }
            let ptr = create_widget(c, l, 1.0).expect("演示页 Dropdown 应能建出来");
            let guard = ptr.lock().unwrap();
            let dd = guard.as_any().downcast_ref::<Dropdown>().unwrap();
            panels += 1;
            // X3：分割线节点不得落成可点的空 label 项
            empty_label_items += dd
                .items
                .iter()
                .filter(|i| !i.separator && i.label.trim().is_empty())
                .count();
            if dd.item_count() > Dropdown::MAX_DROPDOWN_ROWS {
                long_count = dd.item_count();
                assert!(dd.panel_needs_scroll(), "长列表面板应进入可滚动状态");
                // 可见行高 = 前 8 行 + 上下内边距（绘制与命中同口径的那条基线）
                long_visible_rows =
                    ((dd.panel_visible_height() - Dropdown::PANEL_PAD_Y * 2.0)
                        / Dropdown::ITEM_H) as usize;
            }
        }

        assert!(panels >= 8, "演示页应有 ≥8 个 Dropdown，实得 {panels}（DSL 写坏就会漏件）");
        assert_eq!(empty_label_items, 0, "不得出现空 label 的可点项（旧实装的分割线病例）");
        assert_eq!(long_count, 12, "长列表例应有 12 项");
        assert_eq!(long_visible_rows, Dropdown::MAX_DROPDOWN_ROWS, "12 项的面板应只占 8 行高");
    }

    /// X6 · 主路径（Overlay 命中臂）：面板行点击必须以**本件 id** 派发 `@command`，
    /// 携工厂映射后的 command 值（不是 label），并顺带收起面板、注销 Overlay、派发
    /// `@visible-change=false`。
    ///
    /// 立项以来这条链只有实现、没有任何注册层断言（组件侧单测钉到 `pending_command`
    /// **写入**侧为止），故本用例把「DSL 写 `command:` → 工厂 → 注册表派发 → 事件」整段钉住，
    /// 中间任何一环改名或漏接 `take_pending_command()` 都会红。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn command_events_travel_the_overlay_chain_with_the_factory_mapped_value() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let dd = dropdown_from_dsl();
        reg.insert(31, dd.clone());

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        // 第一击：触发器中心 ⇒ 展开并注册 Overlay，此轮**不得**伪造 @command
        let events = reg.handle_mouse_click(160.0, 116.0, &mut render);
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "点触发器应展开");
        assert!(has_overlay(&reg, 31), "展开须注册 Overlay");
        assert!(
            events.iter().any(|e| e.event_type == EventType::VisibleChange
                && e.widget_id == 31
                && e.text() == "true"),
            "展开须派发 @visible-change=true，实得: {:?}",
            brief(&events)
        );
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Command),
            "点触发器不产出菜单项 command，实得: {:?}",
            brief(&events)
        );

        // 第二击：面板第 2 行（`copy`）⇒ 由 Overlay 命中臂接手
        let (px, py, _pw, _ph) = read::<Dropdown, _>(&dd, |d| d.panel_rect());
        let row_y = py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H * 1.5;
        let events = reg.handle_mouse_click(px + 10.0, row_y, &mut render);
        let command = events
            .iter()
            .find(|e| e.event_type == EventType::Command)
            .unwrap_or_else(|| panic!("面板行点击必须派发 @command，实得: {:?}", brief(&events)));
        assert_eq!(command.widget_id, 31, "@command 须以 Dropdown 自身 id 派发");
        assert_eq!(command.text(), "copy", "携的是 command 标识值，不是 label「复制」");
        assert!(!read::<Dropdown, _>(&dd, |d| d.is_expanded), "hide_on_click 默认档：选完即收起");
        assert!(!has_overlay(&reg, 31), "收起须注销 Overlay");
        assert!(
            events.iter().any(|e| e.event_type == EventType::VisibleChange && e.text() == "false"),
            "收起须派发 @visible-change=false，实得: {:?}",
            brief(&events)
        );
    }

    /// X6 · 兜底臂：面板已展开但 Overlay 条目没认领这个点（resize / 重建后 bounds 落后一帧、
    /// 孤儿浮层自愈前等场景，真机上正是「点得中画面却收不到事件」的那一档）⇒
    /// 「有展开的 Dropdown」这条早退分支仍须派发 `@command`，不许静默吞掉。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn command_still_dispatches_when_the_overlay_entry_does_not_claim_the_point() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let dd = dropdown_from_dsl();
        reg.insert(32, dd.clone());

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let _ = reg.handle_mouse_click(160.0, 116.0, &mut render);
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "前置装配：面板应已展开");
        // 模拟条目落后：Overlay 已不在，但 Dropdown 仍处于展开态
        reg.unregister_overlay(32);
        assert!(!has_overlay(&reg, 32), "前置装配：Overlay 须已摘掉");

        let (px, py, _pw, _ph) = read::<Dropdown, _>(&dd, |d| d.panel_rect());
        let events = reg.handle_mouse_click(px + 10.0, py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H * 0.5, &mut render);
        assert!(
            events.iter().any(|e| e.event_type == EventType::Command
                && e.widget_id == 32
                && e.text() == "edit"),
            "Overlay 未认领时兜底臂须照常派发 @command，实得: {:?}",
            brief(&events)
        );
        assert!(!read::<Dropdown, _>(&dd, |d| d.is_expanded), "兜底臂同样要收起面板（不能只发事件）");
    }

    /// X6 · 面板路径的反向判据：分割线与禁用项**不得**产出 `@command`（一期口径由
    /// `Dropdown::handle_mouse_click` 定为「消费点击但不派发、面板保持展开」）。
    /// 注册层之所以要再钉一遍：派发点在注册表里取的是 `take_pending_command()`，
    /// 组件侧改成「先清空再返回」之类的写法时，只有这一层能发现事件丢了或多出来。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn separator_and_disabled_rows_never_produce_a_command() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let dd = dropdown_ptr_from_dsl(
            r#"Dropdown { label: "更多" width: 120px height: 32px
                  DropdownItem { label: "编辑"; command: "edit" }
                  DropdownItem { separator: true }
                  DropdownItem { label: "删除"; command: "del"; disabled: true }
              }"#,
        );
        reg.insert(33, dd.clone());

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let _ = reg.handle_mouse_click(160.0, 116.0, &mut render);
        let (px, py, _pw, _ph) = read::<Dropdown, _>(&dd, |d| d.panel_rect());

        // 第二行是分割线（高 SEP_H）、第三行是禁用项
        let sep_y = py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H + Dropdown::SEP_H * 0.5;
        let events = reg.handle_mouse_click(px + 10.0, sep_y, &mut render);
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Command),
            "点分割线不得派发 @command，实得: {:?}",
            brief(&events)
        );
        assert!(read::<Dropdown, _>(&dd, |d| d.is_expanded), "分割线只消费点击，不收起面板");

        let disabled_y = sep_y + Dropdown::SEP_H * 0.5 + Dropdown::ITEM_H * 0.5;
        let events = reg.handle_mouse_click(px + 10.0, disabled_y, &mut render);
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Command),
            "点禁用项不得派发 @command（旧值也不许残留到下一轮），实得: {:?}",
            brief(&events)
        );
    }

    /// X6 · 内嵌件腿（业务页最常见形态：整页内容都装在 ScrollView 里）：内嵌 Dropdown 的面板行
    /// 点击须以**模板 id** 派发 `@command`，且只派**一次**。
    ///
    /// 为什么必须在注册表这一层测：内嵌件不在顶层 `widgets`，注册表只能经 Overlay 命中臂用
    /// `overlay_inner_sources` 反查到它；而容器自身的 `handle_content_click` 命中门是
    /// **子件矩形**（= 触发器），面板行落在其外 ⇒ 只有这条真端到端能同时证明「不漏发」与
    /// 「不双发」（组件侧单测与 `scrollview.rs` 的内嵌件用例都钉不到这一整段）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn inner_dropdown_in_scrollview_dispatches_command_with_the_template_id() {
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        const SV_ID: u64 = 34;
        const DD_TID: u64 = 7734;

        let mut dd = Component::new("Dropdown".to_string());
        dd.id = DD_TID;
        dd.attributes.insert("label".to_string(), AttrValue::String("更多".to_string()));
        dd.attributes.insert("width".to_string(), AttrValue::Number(120.0, Some("px".to_string())));
        dd.attributes.insert("height".to_string(), AttrValue::Number(32.0, Some("px".to_string())));
        for (label, cmd) in [("编辑", "edit"), ("复制", "copy")] {
            let mut item = Component::new("DropdownItem".to_string());
            item.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            item.attributes.insert("command".to_string(), AttrValue::String(cmd.to_string()));
            dd.children.push(item);
        }
        let mut col = Component::new("VLayout".to_string());
        col.id = DD_TID + 1;
        col.children.push(dd);

        // 容器原点取 (0,0)：与 `scrollview.rs` 的内嵌件夹具同口径，使「顶层矩形门」与
        // 「内层布局落位」在此重合——本用例钉的是路由，不是容器的落位算法。
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(col));
        let sv = ptr(sv);

        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(SV_ID, sv.clone());

        // 内嵌件由宿主惰性建件 ⇒ 只能按模板 id 反查指针（真实业务侧也是这条反查路）
        let inner = {
            let w = sv.lock().unwrap();
            let scroll = w.as_any().downcast_ref::<ScrollView>().expect("顶层件应是 ScrollView");
            scroll.find_widget_by_id(DD_TID).expect("内容模板里的 Dropdown 应已建件")
        };
        let (ix, iy) = read::<Dropdown, _>(&inner, |d| (d.x, d.y));

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(ix + 8.0, iy + 8.0, &mut render);
        assert!(read::<Dropdown, _>(&inner, |d| d.is_expanded), "点内嵌件的触发器应展开");
        assert!(has_overlay(&reg, DD_TID), "内嵌件展开须以模板 id 注册 Overlay");
        assert!(
            events.iter().any(|e| e.event_type == EventType::VisibleChange
                && e.widget_id == DD_TID
                && e.text() == "true"),
            "@visible-change 须以模板 id 冒泡（宿主不认组件实例 id），实得: {:?}",
            brief(&events)
        );

        let (px, py, _pw, _ph) = read::<Dropdown, _>(&inner, |d| d.panel_rect());
        let row_y = py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H * 1.5;
        let events = reg.handle_mouse_click(px + 10.0, row_y, &mut render);
        let command = events
            .iter()
            .find(|e| e.event_type == EventType::Command)
            .unwrap_or_else(|| panic!("内嵌件面板行必须经 Overlay 命中臂派发 @command，实得: {:?}", brief(&events)));
        assert_eq!(command.widget_id, DD_TID, "@command 须以模板 id 派发");
        assert_eq!(command.text(), "copy", "携工厂映射后的 command 值，不是 label「复制」");
        assert_eq!(
            events.iter().filter(|e| e.event_type == EventType::Command).count(),
            1,
            "容器臂与 Overlay 命中臂不得各发一次（一次点击跑两遍业务），实得: {:?}",
            brief(&events)
        );
        assert!(!read::<Dropdown, _>(&inner, |d| d.is_expanded), "hide_on_click 默认档：选完即收起");
        assert!(!has_overlay(&reg, DD_TID), "收起须注销 Overlay");
        assert!(!reg.overlay_inner_sources.contains_key(&DD_TID), "收起须清掉内层源映射");
    }

    /// 0.1.8 · F3：FloatLayout 内嵌 Dropdown/Select 等自绘 Overlay 子件经宿主作用域走通用链。
    /// 此前 FloatLayout 未覆写 `host_content_*` 三钩子，子件点击被 downcast 白名单吞掉，
    /// 弹框内下拉完全无法展开（designer `main.ui` 注释所记限制）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn inner_dropdown_in_float_layout_expands_and_dispatches_command() {
        use crate::component::widget::float_layout::FloatLayout;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        const FL_ID: u64 = 88;
        const DD_TID: u64 = 8801;

        let mut dd = Component::new("Dropdown".to_string());
        dd.id = DD_TID;
        dd.attributes.insert("label".to_string(), AttrValue::String("更多".to_string()));
        dd.attributes.insert("width".to_string(), AttrValue::Number(120.0, Some("px".to_string())));
        dd.attributes.insert("height".to_string(), AttrValue::Number(32.0, Some("px".to_string())));
        for (label, cmd) in [("编辑", "edit"), ("复制", "copy")] {
            let mut item = Component::new("DropdownItem".to_string());
            item.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            item.attributes.insert("command".to_string(), AttrValue::String(cmd.to_string()));
            dd.children.push(item);
        }
        let mut col = Component::new("VLayout".to_string());
        col.id = DD_TID + 1;
        col.children.push(dd);
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(col);

        let mut fl = FloatLayout::new(0.0, 0.0, 300.0, 200.0);
        fl.show();
        fl.build_content_children(&host, 0.0, 0.0, 300.0, 200.0);
        let fl = ptr(fl);
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(FL_ID, fl.clone());
        let entry = fl
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<FloatLayout>()
            .expect("顶层应是 FloatLayout")
            .create_overlay_entry(FL_ID, 800.0, 600.0);
        reg.register_overlay(entry);

        let inner = fl
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<FloatLayout>()
            .expect("顶层应是 FloatLayout")
            .find_widget_by_id(DD_TID)
            .expect("内容模板里的 Dropdown 应已建件");
        let (ix, iy) = read::<crate::component::widget::dropdown::Dropdown, _>(&inner, |d| (d.x, d.y));
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(ix + 8.0, iy + 8.0, &mut render);
        assert!(read::<crate::component::widget::dropdown::Dropdown, _>(&inner, |d| d.is_expanded), "点内嵌触发器应展开");
        assert!(has_overlay(&reg, DD_TID), "内嵌件展开须以模板 id 注册 Overlay，实得: {:?}", brief(&events));

        let (px, py, _pw, _ph) = read::<crate::component::widget::dropdown::Dropdown, _>(&inner, |d| d.panel_rect());
        let row_y = py + crate::component::widget::dropdown::Dropdown::PANEL_PAD_Y
            + crate::component::widget::dropdown::Dropdown::ITEM_H * 1.5;
        let events = reg.handle_mouse_click(px + 10.0, row_y, &mut render);
        let command = events
            .iter()
            .find(|e| e.event_type == EventType::Command)
            .unwrap_or_else(|| panic!("浮层内嵌件面板行必须经 Overlay 命中臂派发 @command，实得: {:?}", brief(&events)));
        assert_eq!(command.widget_id, DD_TID, "@command 须以模板 id 派发");
        assert_eq!(command.text(), "copy", "携工厂映射后的 command 值");
        assert_eq!(events.iter().filter(|e| e.event_type == EventType::Command).count(), 1, "不得双发");
        assert!(!read::<crate::component::widget::dropdown::Dropdown, _>(&inner, |d| d.is_expanded), "选完即收起");
        assert!(!has_overlay(&reg, DD_TID), "收起须注销 Overlay");
    }

    /// 内联编辑条（FloatLayout 内 Input）在点击浮层外部时应失焦并上抛带最新文本的 `@blur`/`@change`；
    /// 点击编辑条自身则保持焦点，避免先提交再重聚焦打断编辑。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn float_layout_input_blurs_and_emits_value_on_outside_press() {
        use crate::component::widget::float_layout::FloatLayout;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        const FL_ID: u64 = 91;
        const INPUT_ID: u64 = 9101;

        let mut inp = Component::new("Input".to_string());
        inp.id = INPUT_ID;
        inp.attributes.insert("value".to_string(), AttrValue::String("旧名称".to_string()));
        inp.attributes.insert("width".to_string(), AttrValue::Number(150.0, Some("px".to_string())));
        inp.attributes.insert("height".to_string(), AttrValue::Number(30.0, Some("px".to_string())));
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(inp);

        let mut fl = FloatLayout::new(0.0, 0.0, 180.0, 40.0);
        fl.show();
        fl.build_content_children(&host, 0.0, 0.0, 180.0, 40.0);
        fl.focus_declared_input();
        assert!(fl.host_content_hit(5.0, 5.0), "测试按下点应落在编辑条内容子件内");
        let fl = ptr(fl);
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(FL_ID, fl.clone());
        let entry = fl
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<FloatLayout>()
            .expect("顶层应是 FloatLayout")
            .create_overlay_entry(FL_ID, 800.0, 600.0);
        reg.register_overlay(entry);

        let inner = fl
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<FloatLayout>()
            .expect("顶层应是 FloatLayout")
            .find_widget_by_id(INPUT_ID)
            .expect("编辑条内 Input 应已建件");
        // 模拟用户已输入新文本（@input 已回灌业务侧，此处直接改控件文本）
        {
            let mut g = inner.lock().unwrap();
            if let Some(i) = g.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                i.text = "新名称".to_string();
            }
        }
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        // 点编辑条自身：不派发 @blur，焦点保持
        let inside = reg.handle_mouse_click(5.0, 5.0, &mut render);
        assert!(inside.iter().all(|e| e.event_type != EventType::Blur),
            "点编辑条自身不得失焦: {:?}", brief(&inside));
        assert!(read::<crate::component::widget::input::Input, _>(&inner, |i| i.is_focused),
            "编辑条内点击应保持焦点");

        // 点别处：失焦并上抛带最新文本的 @blur 与 @change
        let outside = reg.handle_mouse_click(500.0, 400.0, &mut render);
        let blur = outside
            .iter()
            .find(|e| e.event_type == EventType::Blur && e.widget_id == INPUT_ID)
            .unwrap_or_else(|| panic!("点外部须派发 @blur，实得: {:?}", brief(&outside)));
        assert_eq!(blur.text(), "新名称", "@blur 应携带当前编辑文本");
        assert!(outside.iter().any(|e| e.event_type == EventType::Change && e.widget_id == INPUT_ID),
            "文本相对聚焦时已变，须补发 @change");
        assert!(!read::<crate::component::widget::input::Input, _>(&inner, |i| i.is_focused),
            "失焦后 Input 不应再持焦");
    }

    /// **平滑滚动**（渐进/惯性）帧里收起的内部浮层，其 Unregister 必须在 tick 里被消费。
    ///
    /// 病例：滚轮「即时落位」那条腿（`handle_mouse_wheel_inner`）会当场 take 并注销 Overlay；
    /// 但 smooth 档下滚轮只喂动画目标，offset 到后续 tick 才推进——`set_scroll_offset` 因滚动
    /// 收起内部 Dropdown 时把 Unregister 推进 pending，而 tick 路径**不取** ⇒ 面板逻辑上已收起、
    /// Overlay 却仍留在注册表里继续绘制（真机表现：滚走后面板悬在旧屏幕位置、与触发器脱节，
    /// 且点击被它吃掉，直到下一次点击/移动才顺带清掉）。
    #[cfg(feature = "tiny-skia")]
    #[test]
    fn smooth_scroll_frame_applies_the_collapsed_inner_overlay_unregister() {
        use crate::component::widget::scrollview::ScrollView;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        const SV_ID: u64 = 35;
        const DD_TID: u64 = 7735;

        // 内容：Dropdown 在顶部，其后一段 400px 高件把内容总高撑过视口（否则滚不动）
        let mut dd = Component::new("Dropdown".to_string());
        dd.id = DD_TID;
        dd.attributes.insert("label".to_string(), AttrValue::String("更多".to_string()));
        dd.attributes.insert("width".to_string(), AttrValue::Number(120.0, Some("px".to_string())));
        dd.attributes.insert("height".to_string(), AttrValue::Number(32.0, Some("px".to_string())));
        for (label, cmd) in [("编辑", "edit"), ("复制", "copy")] {
            let mut item = Component::new("DropdownItem".to_string());
            item.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            item.attributes.insert("command".to_string(), AttrValue::String(cmd.to_string()));
            dd.children.push(item);
        }
        let mut spacer = Component::new("Label".to_string());
        spacer.attributes.insert("text".to_string(), AttrValue::String("spacer".to_string()));
        spacer.attributes.insert("width".to_string(), AttrValue::Number(200.0, Some("px".to_string())));
        spacer.attributes.insert("height".to_string(), AttrValue::Number(400.0, Some("px".to_string())));

        let mut col = Component::new("VLayout".to_string());
        col.id = DD_TID + 1;
        col.children.push(dd);
        col.children.push(spacer);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        // 前置装配：走渐进档（滚轮只喂目标，offset 由 tick 追及）——这正是缺口 F 的那条腿
        sv.smooth_enabled = true;
        sv.set_content_template(Some(col));
        let sv = ptr(sv);

        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(SV_ID, sv.clone());

        let inner = {
            let w = sv.lock().unwrap();
            let scroll = w.as_any().downcast_ref::<ScrollView>().expect("顶层件应是 ScrollView");
            scroll.find_widget_by_id(DD_TID).expect("内容模板里的 Dropdown 应已建件")
        };
        let (ix, iy) = read::<Dropdown, _>(&inner, |d| (d.x, d.y));

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let _ = reg.handle_mouse_click(ix + 8.0, iy + 8.0, &mut render);
        assert!(read::<Dropdown, _>(&inner, |d| d.is_expanded), "前置装配：面板应已展开");
        assert!(has_overlay(&reg, DD_TID), "前置装配：展开须注册 Overlay");

        // 在触发器上滚一格：smooth 档下本帧 offset 不变 ⇒ 此刻 pending 里什么都没有，
        // 滚轮腿的 take 拿不到东西；真实的收起发生在随后的 tick 追及帧里。
        let _ = reg.handle_mouse_wheel(ix + 8.0, iy + 8.0, 0.0, -40.0);

        // 推进若干帧（ease-out 追及），让 set_scroll_offset 真的落位并触发收起
        for _ in 0..40 {
            let _ = reg.tick_loading_widgets();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }

        assert!(!read::<Dropdown, _>(&inner, |d| d.is_expanded), "滚动后内部 Dropdown 须已收起");
        assert!(
            !has_overlay(&reg, DD_TID),
            "tick 帧里冒泡的 Unregister 必须被消费（否则旧面板悬在屏幕上继续吃点击）"
        );
        assert!(!reg.overlay_inner_sources.contains_key(&DD_TID), "注销须一并清掉内层源映射");
    }

    /// 工厂口径的指针版：DSL 文本 → `create_widget`（与 `factory_treats_separator_as_pure_divider`
    /// 同一条路），返回的 `WidgetPtr` 直接进注册表。
    ///
    /// 落位单独摆一次：本文件的用例按静态坐标点算点击位置，不依赖 `locate()` 给独立件的默认原点。
    fn dropdown_ptr_from_dsl(dsl: &str) -> WidgetPtr {
        let comps = parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Dropdown");
        {
            let mut guard = ptr.lock().unwrap();
            assert!(
                guard.as_any().downcast_ref::<Dropdown>().is_some(),
                "工厂应产出 Dropdown"
            );
            guard.set_position(100.0, 100.0);
        }
        ptr
    }

    /// 两条主用例共用的两件（`edit` / `copy`）：command 走工厂臂解析，因此这三条测钉的正是
    /// 「工厂 → 注册表」这一段，而不是手工构造的 command 字段。
    fn dropdown_from_dsl() -> WidgetPtr {
        dropdown_ptr_from_dsl(
            r#"Dropdown { label: "更多" width: 120px height: 32px
                  DropdownItem { label: "编辑"; command: "edit" }
                  DropdownItem { label: "复制"; command: "copy" }
              }"#,
        )
    }

    fn has_overlay(reg: &WidgetRegistry, source_id: u64) -> bool {
        reg.overlay_entries.iter().any(|e| e.source_id == source_id)
    }

    /// 事件摘要（与 `host_scope_content_tests` 同口径：失败时给可比对清单而非整棵 Debug 树）
    fn brief(events: &[Event]) -> Vec<(String, u64, String)> {
        events
            .iter()
            .map(|e| (format!("{:?}", e.event_type), e.widget_id, e.text().to_string()))
            .collect()
    }

    fn d_visible(dd: &WidgetPtr) -> f32 {
        read::<Dropdown, _>(dd, |d| d.panel_visible_height())
    }
}
/// **`Popup` 的 `padding` 必须读得到数字档**（ 同类收口）。
///
/// 回归点：工厂臂此前只匹配 `AttrValue::String`，而 tokenizer 把 `padding: 20px` 存成
/// `AttrValue::Number`、把 `padding: 8px 16px` 存成 `AttrValue::Values` ⇒ catalog 给 Popup
/// 登记的 `padding` 属性在 .ui 里**怎么写都不响**（组件恒用缺省 12，界面只差 8 逻辑像素、
/// 没人会当成 bug 去查）。现在数字档走统一出口，字符串档原样保留。
/// 首条断言是零回归护栏：什么都没写时仍取缺省 12，既有页面逐像素不变。
#[cfg(test)]
mod popup_padding_tests {
    use super::*;
    use crate::component::widget::popup::Popup;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// DSL 文本 → 工厂臂 → 组件字段（与 `dropdown_ptr_from_dsl` 同一条路）。
    fn popup_padding(dsl: &str) -> f32 {
        let comps = parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Popup");
        let guard = p.lock().unwrap();
        guard.as_any().downcast_ref::<Popup>().expect("组件类型不符").padding
    }

    #[test]
    fn popup_padding_accepts_number_and_shorthand() {
        assert_eq!(popup_padding(r#"Popup { content: "甲" }"#), 12.0, "未声明沿用缺省 12（零回归）");
        assert_eq!(popup_padding(r#"Popup { content: "甲" padding: 20px }"#), 20.0, "单值数字必须落进组件");
        assert_eq!(popup_padding(r#"Popup { content: "甲" padding: 8px 16px }"#), 16.0, "二值简写取横向档");
        assert_eq!(popup_padding(r#"Popup { content: "甲" padding-left: 6px }"#), 6.0, "单边声明同样生效");
        assert_eq!(popup_padding(r#"Popup { content: "甲" padding: 0px }"#), 0.0, "显式 0 不得退回缺省");
    }
}
/// **Table 的 `selected-row` 两条腿都要接通**。
///
/// 病例：`Table` 从未覆写 `Widget::set_attr`，`.ui` 里写 `selected-row: {{row}}` 会被默认实现
/// （只认 `width`/`height`）静默吞掉，而工厂臂也压根不读这个属性 ⇒ 业务只能自己在行上铺一张
/// 选中条。本模块钉住「构建期属性」与「运行期绑定回填」两条通道，外加演示页同口径（第五处同步）。
#[cfg(test)]
mod table_selected_row_tests {
    use super::*;
    use crate::component::widget::table::Table;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// DSL 文本 → 工厂臂 → 组件字段。
    fn selected_of(dsl: &str) -> Option<usize> {
        let comps = parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Table");
        let guard = p.lock().unwrap();
        guard.as_any().downcast_ref::<Table>().expect("组件类型不符").selected_row
    }

    const COLS: &str = r#"Column { field: "name" title: "姓名" width: 120px }"#;

    #[test]
    fn factory_leg_reads_the_attribute_in_every_spelling() {
        assert_eq!(selected_of(&format!("Table {{ width: 400px height: 200px {COLS} }}")), None, "未声明保持无选中（零回归）");
        assert_eq!(selected_of(&format!("Table {{ width: 400px height: 200px selected-row: 1 {COLS} }}")), Some(1));
        // `0` 是合法行号，不得被当成「没写」
        assert_eq!(selected_of(&format!("Table {{ width: 400px height: 200px selected-row: 0 {COLS} }}")), Some(0));
        // 字符串档与显式清空档
        assert_eq!(selected_of(&format!(r#"Table {{ width: 400px height: 200px selected-row: "2" {COLS} }}"#)), Some(2));
        assert_eq!(selected_of(&format!(r#"Table {{ width: 400px height: 200px selected-row: 3 {COLS} }}"#)), Some(3), "声明值越界也要留住意图");
        assert_eq!(
            selected_of(&format!(r#"Table {{ width: 400px height: 200px selected-row: "none" {COLS} }}"#)),
            None,
            "none 是显式无选中"
        );
    }

    /// 运行期绑定腿：`{{}}` 重放经 `Widget::set_attr` 落到字段，且不得吃掉公共几何兜底。
    #[test]
    fn binding_leg_routes_through_set_attr() {
        let comps = parse_layout(&format!("Table {{ width: 400px height: 200px {COLS} }}"));
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let p = create_widget(&comps[0], &layouts[0], 1.0).expect("应建出 Table");
        let read = || p.lock().unwrap().as_any().downcast_ref::<Table>().unwrap().selected_row;
        let push = |name: &str, value: &str| {
            let mut g = p.lock().unwrap();
            let w: &mut dyn Widget = &mut **g;
            w.set_attr(name, value);
        };

        push("selected-row", "2");
        assert_eq!(read(), Some(2), "绑定下发应写入选中行");

        push("selected-row", "");
        assert_eq!(read(), None, "空值＝模型当前无行，须清掉选中");

        push("selected-row", "abc");
        assert_eq!(read(), None, "认不出的值不得改动状态");
        push("selected-row", "1");
        assert_eq!(read(), Some(1));

        // 覆写不得遮蔽通用几何属性
        push("height", "330");
        let h = {
            let g = p.lock().unwrap();
            let w: &dyn Widget = &**g;
            w.get_size().1
        };
        assert_eq!(h, 330.0, "width/height 仍走 widget_common_attr");
    }

    /// 五处同步的第五处：演示页 `table.ui` 里的 `selected-row` 必须能被工厂解析出同一个值，
    /// 文档、演示页、工厂三者只要有一处漂移，这条就会红。
    #[test]
    fn example_table_page_selects_a_row_through_the_factory() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../huiyu-gui-example/assets/ui/ac/table.ui"
        );
        // 只构建 core 时示例目录可以缺席（裁剪打包场景），不必因此红。
        let Ok(src) = std::fs::read_to_string(path) else { return };
        let comps = parse_layout(&src);

        fn walk(comps: &[Component], out: &mut Vec<Component>) {
            for c in comps {
                out.push(c.clone());
                walk(&c.children, out);
            }
        }
        let mut nodes = Vec::new();
        walk(&comps, &mut nodes);
        let declared: Vec<&Component> = nodes
            .iter()
            .filter(|c| c.tag == "Table" && c.attributes.contains_key("selected-row"))
            .collect();
        assert!(!declared.is_empty(), "演示页应有一个演示 selected-row 的表格");
        for c in declared {
            let single = vec![c.clone()];
            let layout = huiyu_gui_ui::tree::locate::locate(&single).remove(0);
            let p = create_widget(c, &layout, 1.0).expect("应建出 Table");
            let guard = p.lock().unwrap();
            let t = guard.as_any().downcast_ref::<Table>().unwrap();
            assert!(t.selected_row.is_some(), "演示页写下的 selected-row 必须真的落进组件");
        }
    }
}
/// `Input` 主体点击事件：`@click` 每次点击都触发，不依赖焦点状态。
#[cfg(test)]
mod input_click_tests {
    use super::*;
    use crate::component::widget::input::Input;

    fn input_registry(input: Input) -> (WidgetRegistry, u64) {
        let mut reg = WidgetRegistry::new();
        reg.insert(7, Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)));
        (reg, 7)
    }

    fn input_at(x: f32, y: f32, width: f32, height: f32) -> Input {
        let mut input = Input::new();
        input.x = x;
        input.y = y;
        input.width = width;
        input.height = height;
        input
    }

    #[cfg(feature = "tiny-skia")]
    #[test]
    fn body_click_fires_every_time_regardless_of_focus_reset() {
        let (mut reg, id) = input_registry(input_at(10.0, 10.0, 300.0, 36.0));
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        let first = reg.handle_mouse_click(30.0, 20.0, &mut render);
        assert_eq!(first.iter().filter(|e| e.event_type == EventType::Click && e.widget_id == id).count(), 1);

        // 通用点击入口会先清焦点；无论 Focus 是否随之重发，Click 都必须稳定触发。
        let second = reg.handle_mouse_click(30.0, 20.0, &mut render);
        assert_eq!(second.iter().filter(|e| e.event_type == EventType::Click && e.widget_id == id).count(), 1);
    }

    #[cfg(feature = "tiny-skia")]
    #[test]
    fn readonly_body_still_clicks_but_disabled_does_not() {
        let mut readonly = input_at(10.0, 10.0, 300.0, 36.0);
        readonly.is_readonly = true;
        let (mut reg, id) = input_registry(readonly);
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        let events = reg.handle_mouse_click(30.0, 20.0, &mut render);
        assert!(events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == id));

        let mut disabled = input_at(10.0, 10.0, 300.0, 36.0);
        disabled.is_disabled = true;
        let (mut reg, id) = input_registry(disabled);
        let events = reg.handle_mouse_click(30.0, 20.0, &mut render);
        assert!(!events.iter().any(|e| e.widget_id == id), "禁用输入框不应派发点击/聚焦事件");
    }
}
/// ** IME 提交回声抑制**（切换输入法时重复输入）：桌面/安卓在 IME 切换瞬间会把
/// 同一串提交文本经两条通道各送一次（桌面 `Ime::Commit` + 提交串 WM_CHAR 挂确认键
/// pending keydown 变同串 `Key::Character`；安卓旧 IME commitText + 系统 finishComposingText
/// 补提交）。编辑链入口按「逐字相同且其间无非空合成串」去重 Commit、按「逐字命中刚提交串
/// 且非 ASCII」吞字符回声。本组测试钉住五条口径：①双 Commit 只落一份；②组字后再提交放行；
/// ③字符回声逐字吞掉；④非回声字符立即清护栏正常落文；⑤ASCII 提交不登记字符回声
/// （切英文后接打的首字母永不误吞）。
#[cfg(test)]
mod ime_echo_guard_tests {
    use super::*;
    use crate::component::widget::input::Input;

    fn focused_input_registry() -> (WidgetRegistry, u64) {
        let mut reg = WidgetRegistry::new();
        let mut i = Input::new();
        i.x = 10.0;
        i.y = 10.0;
        i.width = 300.0;
        i.height = 36.0;
        i.is_focused = true;
        reg.insert(7, Arc::new(Mutex::new(Box::new(i) as Box<dyn Widget>)));
        (reg, 7)
    }

    fn input_text(reg: &WidgetRegistry, id: u64) -> String {
        let w = reg.widgets.get(&id).unwrap().lock().unwrap();
        w.as_any().downcast_ref::<Input>().unwrap().text.clone()
    }

    /// ① 双 Commit 只落一份；② 组字（非空 Preedit）之后的同文提交是合法新输入、放行。
    #[test]
    fn duplicate_commit_suppressed_and_composition_breaks_guard() {
        let (mut reg, id) = focused_input_registry();

        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好");

        // 切换输入法时的回声：同文再投、其间没有合成串 ⇒ 抑制
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好", "同文双提交必须只落一份");

        // 合法路径：重新组字（拼音 "hao" → 非空 Preedit）再提交同文 ⇒ 放行
        reg.handle_ime_preedit(Some("hao".to_string()));
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好你好", "组字之后的提交是合法新输入");

        // 合成结束（Preedit None / 空串）不能自证清白：仍按「无组字」判回声
        reg.handle_ime_preedit(None);
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好你好", "空 Preedit 不解除回声判据");
    }

    /// ③ 提交串经字符通道回声（数字选词的单字结果挂确认键 pending keydown）被逐字吞掉；
    /// ④ 非回声字符立即清护栏、正常落文；⑤ ASCII 提交不登记回声护栏。
    #[test]
    fn char_echo_suppressed_and_mismatch_clears_guard() {
        let (mut reg, id) = focused_input_registry();

        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好");

        // 回声：logical_key = Character("你") → 字符链再写一遍 ⇒ 吞
        reg.handle_char_input('你');
        assert_eq!(input_text(&reg, id), "你好", "回声字符不得落文");
        // 回声第二字
        reg.handle_char_input('好');
        assert_eq!(input_text(&reg, id), "你好", "回声消费完毕后护栏自动清空");

        // 正常打字不受影响
        reg.handle_char_input('x');
        assert_eq!(input_text(&reg, id), "你好x", "护栏清空后正常字符照常落文");

        // 不匹配的非回声字符：清护栏并正常落文
        reg.handle_ime_commit("世界");
        assert_eq!(input_text(&reg, id), "你好x世界", "新提交照常落文");
        reg.handle_char_input('天');
        assert_eq!(input_text(&reg, id), "你好x世界天", "非回声字符照常落文且清护栏");
        reg.handle_char_input('界');
        assert_eq!(input_text(&reg, id), "你好x世界天界", "护栏已清，同字照常落文");

        // ⑤ ASCII 提交不登记护栏：切英文后接打的首字母永不误吞
        reg.handle_ime_commit("nihao");
        reg.handle_char_input('n');
        assert_eq!(input_text(&reg, id), "你好x世界天界nihaon", "ASCII 提交不得吞后续 ASCII 打字");
    }

    /// ⑥ 焦点迁移（`set_widget_focused_state` / 点击聚焦派发 Focus）⇒ 护栏整组复位：
    /// A 宿主提交的回声护栏不得越过焦点切换去吞 B 宿主的合法同文输入。
    #[test]
    fn focus_change_resets_ime_echo_guard() {
        let (mut reg, id_a) = focused_input_registry();
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id_a), "你好");

        // 焦点迁移到第二个输入框（先落 A 的焦点态，再点亮 B —— 模拟点击聚焦语义）
        let mut b = Input::new();
        b.x = 10.0;
        b.y = 60.0;
        b.width = 300.0;
        b.height = 36.0;
        reg.insert(8, Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>)));
        {
            let mut w = reg.widgets.get(&id_a).unwrap().lock().unwrap();
            w.as_any_mut().downcast_mut::<Input>().unwrap().is_focused = false;
        }
        reg.set_widget_focused_state(8, true);

        // 新宿主直投同文（不经合成）：放行。若焦点迁移没清护栏，这里会被误吞。
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, 8), "你好", "焦点迁移必须清掉同文提交基线");
        assert_eq!(input_text(&reg, id_a), "你好", "旧宿主文本不受影响");
    }

    /// ⑦ 非空合成串开始 ⇒ 字符回声残余清空：此后同宿主的直投字符照常落文。
    #[test]
    fn composition_start_clears_char_echo_pending() {
        let (mut reg, id) = focused_input_registry();
        reg.handle_ime_commit("你好");
        assert_eq!(input_text(&reg, id), "你好");

        // 组字开始（回声必在下一击键之前抵达，残余护栏此时已无可能命中）
        reg.handle_ime_preedit(Some("hao".to_string()));
        reg.handle_char_input('你');
        assert_eq!(input_text(&reg, id), "你好你", "组字开始后直投字符不得被旧回声残余吞掉");
    }
}
/// advice §66 门禁：`Tab { TabPage { ScrollView { … } } }` 的内层三通道。
///
/// 症状形态来自本仓 `statistics.ui` 运营监控页（唯一「TabPage 直接挂 ScrollView」的页面）：
/// 页内 12 个数据件 `{{}}` 全空、15 颗粒度按钮点「月」后「日」仍亮、换页后回落到 DSL 种子。
/// 三条同源，卡点都在「页持件表只登记 SV 本体一个件」—— 扁平查找够不到 SV 自持的孙子件。
#[cfg(test)]
mod tab_scrollview_inner_channel_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::label::Label;
    use crate::component::widget::tab::TabControl;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn mk_label(cid: u64, dsl: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = cid;
        c.attributes.insert("id".to_string(), AttrValue::String(dsl.into()));
        c.attributes.insert("text".to_string(), AttrValue::String("初值".into()));
        c
    }

    fn mk_radio(cid: u64, dsl: &str, value: &str) -> Component {
        let mut c = Component::new("Button".to_string());
        c.id = cid;
        c.attributes.insert("id".to_string(), AttrValue::String(dsl.into()));
        c.attributes.insert("text".to_string(), AttrValue::String(value.into()));
        c.attributes.insert("active-group".to_string(), AttrValue::String("ops_granularity".into()));
        c.attributes.insert("active-value".to_string(), AttrValue::String(value.into()));
        c
    }

    /// 复刻运营监控页形态：`Tab { TabPage { ScrollView { Label, Button×2 } } }`。
    /// 页模板是**单个 ScrollView** ⇒ 页持件表只有 SV 本体，孙子件全由 SV 自持。
    fn registry_with_sv_page() -> WidgetRegistry {
        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 7100;
        sv.children = vec![
            mk_label(7101, "ops_total"),
            mk_radio(7102, "g_month", "month"),
            mk_radio(7103, "g_day", "day"),
        ];
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("运营监控", sv);
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));
        reg
    }

    fn label_text(reg: &mut WidgetRegistry) -> String {
        let mut out = String::new();
        assert!(
            reg.with_widget_by_id::<Label, _>("ops_total", |l| out = l.text.clone()),
            "页内 SV 孙子件必须可按 DSL id 寻址"
        );
        out
    }

    fn radio_active(reg: &WidgetRegistry, id: u64) -> bool {
        reg.locate_inner_widget(id)
            .and_then(|p| {
                p.lock().ok().map(|w| {
                    w.as_any().downcast_ref::<Button>().map(|b| b.is_active).unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    /// 门禁②（advice §66 建议 5）：`{{}}` 标量重放必须送到 SV 孙子件。
    /// 改前 `set_inner_attr_penetrating` → Tab 臂 → 扁平查找落空、且无任何告警。
    #[test]
    fn scalar_replay_reaches_scrollview_grandchild() {
        let mut reg = registry_with_sv_page();
        assert!(
            reg.set_inner_attr_penetrating(7101, "text", "总数 128"),
            "页内 SV 孙子件的标量重放应命中（改前必落空）"
        );
        assert_eq!(label_text(&mut reg), "总数 128");
    }

    /// 门禁①（advice §66 建议 5）：`active-group` 单选必须覆盖 SV 内层按钮。
    /// 改前遍历只有主注册表顶层 ⇒ 四颗粒度按钮同时亮。
    #[test]
    fn active_group_radio_covers_scrollview_buttons() {
        let mut reg = registry_with_sv_page();
        reg.apply_active_radio("ops_granularity", 7102);
        assert!(radio_active(&reg, 7102), "被点的「月」应高亮");
        assert!(!radio_active(&reg, 7103), "同组「日」应被熄灭（改前两颗同时亮）");
        assert!(reg.needs_full_render, "内层件不在脏区体系，命中后须请求整帧重绘");

        // 换页/重建后命令式选组同样要够得到（此前只有顶层按钮能被 `set_active_by_key` 刷到）
        assert!(reg.set_active_by_key("ops_granularity", "day"), "组内应存在 day 项");
        assert!(radio_active(&reg, 7103) && !radio_active(&reg, 7102), "选组应整体互斥");
    }

    /// 门禁③：数据回灌（`data:` 集合）也必须能下钻到内层件——`with_inner_widget_mut` 走
    /// `locate_inner_widget`，与本条同源；这里顺带钉住 `set_inner_attr_penetrating` 的
    /// 「件不存在 ⇒ false、件存在但送不到 ⇒ warn + false」两条语义不互相污染。
    #[test]
    fn absent_inner_id_still_reports_miss() {
        let mut reg = registry_with_sv_page();
        assert!(
            !reg.set_inner_attr_penetrating(9999, "text", "x"),
            "不存在的 id 必须回 false（不得误报成功）"
        );
    }

    /// 统计页滚轮根因回归：TabPage 内嵌 ScrollView 必须收到滚轮。
    ///
    /// 改前 TabControl 只覆写 `host_content_children`/`host_content_hit`（按下用 content=true），
    /// 漏了 `host_panel_contains`（滚轮/悬停用 content=false，默认 false）⇒ 滚轮不进宿主作用域、
    /// 页内 ScrollView 不在主表 ⇒ 整页滚轮无效（拖动滚动条却正常，因拖动走按下链）。
    /// 钉住：对 Tab 内容区派发 wheel，页内 ScrollView 的 scroll_offset 必须推进。
    #[test]
    fn wheel_reaches_scrollview_inside_tab_page() {
        use crate::component::widget::scrollview::ScrollView;

        let mut reg = registry_with_sv_page();
        // 先建页内件并让 ScrollView 有可滚内容（content_total_height 由布局算，这里无模板尺寸 → 手注）
        let sv_ptr = reg.locate_inner_widget(7100).expect("页内 ScrollView 应可达");
        {
            let mut sv = sv_ptr.lock().unwrap();
            let sv = sv.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            sv.smooth_enabled = false;
            sv.inertia_enabled = false;
            // 清模板：prepare_layout 无模板时早退，手注的 content_total_height 不会被小几何重算覆盖
            sv.set_content_template(None);
            sv.content_total_height.set(1200.0);
            // 页模板无显式尺寸 → 手铺几何，使 is_inside 命中（真机布局会给 match_parent 尺寸）
            sv.set_position(0.0, 40.0);
            sv.set_size(600.0, 360.0);
        }
        let before = sv_ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;

        // Tab 在 (0,0,600,400)，内容面板约从标签条下方起；取面板中部派发 wheel。
        let tab_ptr = reg.get(1).unwrap();
        let (cx, cy, cw, ch) = tab_ptr.lock().unwrap().as_any().downcast_ref::<TabControl>().unwrap().content_rect();
        let wx = cx + cw * 0.5;
        let wy = cy + ch * 0.5;
        let _ = reg.handle_mouse_wheel(wx, wy, 0.0, -60.0);

        let after = sv_ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;
        assert!(
            after > before + 0.5,
            "Tab 内容区滚轮应下钻到页内 ScrollView：before={before} after={after}"
        );
    }

    /// 第三层根因回归：滚轮把增量并入页内 SV 的动画 target，offset 依赖逐帧推进。
    /// `has_animation_widgets()` 若只扫顶层，app 会跳过 LoadingTick ⇒ 上面虽已写入 target
    /// 却永远推不动（真机日志 off_before=0 off_after=0，画面零变化）。
    /// 钉住：动画期间本门为 true，且 `tick_loading_widgets()` 真能把页内 SV 往前推。
    #[test]
    fn loading_tick_stays_alive_for_scrollview_inside_tab_page() {
        use crate::component::widget::scrollview::ScrollView;

        let mut reg = registry_with_sv_page();
        let sv_ptr = reg.locate_inner_widget(7100).expect("页内 ScrollView 应可达");
        {
            let mut sv = sv_ptr.lock().unwrap();
            let sv = sv.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            sv.set_content_template(None);
            sv.content_total_height.set(1200.0);
            sv.set_position(0.0, 40.0);
            sv.set_size(600.0, 360.0);
        }
        assert!(!reg.has_animation_widgets(), "空闲统计页不应保持 LoadingTick 空转");

        let tab_ptr = reg.get(1).unwrap();
        let (cx, cy, cw, ch) = tab_ptr
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<TabControl>()
            .unwrap()
            .content_rect();
        let _ = reg.handle_mouse_wheel(cx + cw * 0.5, cy + ch * 0.5, 0.0, -60.0);

        assert!(
            reg.has_animation_widgets(),
            "滚轮注入动画后 registry 必须保住 LoadingTick 节拍（改前只扫顶层 ⇒ false）"
        );

        let before = sv_ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;
        let mut advanced = false;
        for _ in 0..20 {
            if reg.tick_loading_widgets().0 {
                advanced = true;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        let after = sv_ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;
        assert!(advanced, "LoadingTick 应推进页内 SV 滚动动画");
        assert!(
            after > before + 0.5,
            "页内 SV 偏移应被 LoadingTick 推进：before={before} after={after}"
        );
    }

    /// B 根因回归：ScrollView 内部件的集合/选项回灌「同值不标脏、命中不整帧」。
    ///
    /// 旧实现 `with_inner_widget_mut` 命中即 `needs_full_render = true`：未 opt-in 脏集的视图
    /// 每轮全量回灌都会把 ScrollView 内的 Repeater/Select 重推一遍同值数据 ⇒ 每拍被迫整帧渲染。
    /// 现约定：ScrollView 宿主只标脏宿主（增量），且仅在数据真的变化时才落脏。
    #[test]
    fn scrollview_inner_repeater_and_select_dirty_only_on_change() {
        use crate::component::widget::list::ListItemData;
        use crate::component::widget::repeater::Repeater;
        use crate::component::widget::scrollview::ScrollView;
        use crate::component::widget::select::SelectOption;
        use huiyu_gui_ui::tree::tokenizer::Component;

        let arc_rows = |n: usize| -> Vec<std::sync::Arc<dyn ListItemData>> {
            (0..n)
                .map(|i| std::sync::Arc::new(format!("第 {i} 行")) as std::sync::Arc<dyn ListItemData>)
                .collect()
        };

        let mut rep = Component::new("Repeater".to_string());
        rep.id = 7001;
        let mut sel = Component::new("Select".to_string());
        sel.id = 7003;
        let mut root = Component::new("VLayout".to_string());
        root.children = vec![rep, sel];
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));
        let mut reg = WidgetRegistry::new();
        reg.insert(2, Arc::new(Mutex::new(Box::new(sv) as Box<dyn Widget>)));

        // 首轮变更（0→2 项）：命中且数据真变 ⇒ 标脏 ScrollView 宿主，但不整帧。
        assert!(reg.set_repeater_data(7001, &arc_rows(2)), "ScrollView 内 Repeater 应可达");
        assert!(reg.dirty_widgets.contains(&2), "内部件不可直接标脏，须反查宿主 ScrollView");
        assert!(!reg.needs_full_render, "ScrollView 内容在脏区体系内，不得整帧重绘");
        let rep_ptr = reg.get(2).unwrap().lock().unwrap().as_any().downcast_ref::<ScrollView>()
            .unwrap().find_widget_by_id(7001).expect("应能找到内部 Repeater");
        {
            let g = rep_ptr.lock().unwrap();
            let r = g.as_any().downcast_ref::<Repeater>().expect("内部件应为 Repeater");
            assert_eq!(r.items.len(), 2, "条目须落到内部 Repeater");
        }

        // 同值重灌（项数未变）：命中但不标脏、不整帧。
        reg.clear_dirty();
        assert!(reg.set_repeater_data(7001, &arc_rows(2)), "同值重灌仍应命中");
        assert!(reg.dirty_widgets.is_empty(), "Repeater 数据未变不得标脏");
        assert!(!reg.needs_full_render);

        // Select 选项首轮变化 ⇒ 标脏宿主；同值重灌 ⇒ 命中但不标脏。
        let opts = vec![SelectOption::new("甲", "a"), SelectOption::new("乙", "b")];
        assert!(reg.set_select_options(7003, opts.clone()), "ScrollView 内 Select 应可达");
        assert!(reg.dirty_widgets.contains(&2), "选项真变应标脏宿主 ScrollView");
        assert!(!reg.needs_full_render);
        reg.clear_dirty();
        assert!(reg.set_select_options(7003, opts), "同值选项仍应命中");
        assert!(reg.dirty_widgets.is_empty(), "Select 选项未变不得标脏");
        assert!(!reg.needs_full_render);
    }
}
/// §28：Select 纳入 `get_input_bindings` 的 widget→model 回写白名单。
/// 改前 Select 被 downcast 链漏掉，模型字段（如 `value: {{qtype}}`）永远停在旧值。
#[cfg(test)]
mod select_binding_tests {
    use super::*;
    use crate::component::widget::select::{Select, SelectOption};

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    #[test]
    fn select_selected_value_writes_back_to_bound_field() {
        let mut reg = WidgetRegistry::new();
        let mut sel = Select::new(0.0, 0.0, 120.0, 32.0);
        sel.set_options(vec![
            SelectOption::new("语文", "chinese"),
            SelectOption::new("数学", "math"),
        ]);
        sel.select_by_value("math");
        reg.widgets.insert(9001, ptr(sel));
        let mut rev = std::collections::HashMap::new();
        rev.insert(9001u64, "qtype".to_string());
        reg.set_reverse_bindings(rev);

        let bindings = reg.get_input_bindings();
        assert!(
            bindings.iter().any(|(f, v)| f == "qtype" && v == "math"),
            "Select 选中值应回写到 value: {{{{qtype}}}} 字段，实际={:?}",
            bindings
        );
    }

    #[test]
    fn select_multiple_value_writes_back_comma_joined() {
        let mut reg = WidgetRegistry::new();
        let mut sel = Select::new(0.0, 0.0, 120.0, 32.0);
        sel.set_options(vec![
            SelectOption::new("A", "a"),
            SelectOption::new("B", "b"),
            SelectOption::new("C", "c"),
        ]);
        sel.set_attr("multiple", "true");
        sel.set_attr("value", "a,c");
        reg.widgets.insert(9002, ptr(sel));
        let mut rev = std::collections::HashMap::new();
        rev.insert(9002u64, "tags".to_string());
        reg.set_reverse_bindings(rev);

        let bindings = reg.get_input_bindings();
        assert!(
            bindings.iter().any(|(f, v)| f == "tags" && v == "a,c"),
            "多选 Select 应回写逗号拼接值，实际={:?}",
            bindings
        );
    }

    /// 登记式绑定源缓存的失效闭环：首次取表建缓存后，增量绑定 / 新控件 / 整表替换 / 清空
    /// 都必须让下一次 `get_input_bindings` 看到最新结果，不得返回陈旧快照。
    #[test]
    fn binding_source_cache_invalidates_on_all_mutations() {
        let mut reg = WidgetRegistry::new();
        let mut sel = Select::new(0.0, 0.0, 120.0, 32.0);
        sel.set_options(vec![SelectOption::new("A", "a")]);
        sel.select_by_value("a");
        reg.widgets.insert(9101, ptr(sel));

        let mut rev = std::collections::HashMap::new();
        rev.insert(9101u64, "qtype".to_string());
        reg.set_reverse_bindings(rev);
        let first = reg.get_input_bindings();
        assert!(first.iter().any(|(f, v)| f == "qtype" && v == "a"));

        // extend_reverse_bindings + insert 新增绑定源
        let mut ta = crate::component::widget::textarea::TextArea::new();
        ta.text = "hello".to_string();
        reg.widgets.insert(9102, ptr(ta));
        let mut extra = std::collections::HashMap::new();
        extra.insert(9102u64, "content".to_string());
        reg.extend_reverse_bindings(extra);
        let second = reg.get_input_bindings();
        assert!(second.iter().any(|(f, v)| f == "qtype" && v == "a"));
        assert!(second.iter().any(|(f, v)| f == "content" && v == "hello"));

        // set_reverse_bindings 整表替换
        let mut replaced = std::collections::HashMap::new();
        replaced.insert(9101u64, "subject".to_string());
        reg.set_reverse_bindings(replaced);
        let third = reg.get_input_bindings();
        assert_eq!(third.len(), 1);
        assert!(third.iter().any(|(f, v)| f == "subject" && v == "a"));

        // clear 清空
        reg.clear();
        assert!(reg.get_input_bindings().is_empty());
    }
}
/// C3 通用钩子的注册表层单测：hint 存在 ⇒ `render_dirty_widgets` 夹 clip 并登记脏区；
/// hint 缺席 ⇒ 行为与引入钩子前逐位一致（不 push clip、不登记）。
#[cfg(test)]
mod c3_hook_tests {
    use super::*;

    /// 自述行区间的探针控件：`incremental` 标记为真时返回固定矩形，否则 None。
    struct HintProbe {
        rect: (f32, f32, f32, f32),
        incremental: std::cell::Cell<bool>,
        /// hint 总开关：模拟「本帧走了回退条件（如带 tooltip）」的控件。
        hint_enabled: std::cell::Cell<bool>,
        rendered: std::cell::Cell<bool>,
    }

    impl Widget for HintProbe {
        fn render(&self, _render: &mut dyn Render) {
            self.rendered.set(true);
        }
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) { (0.0, 0.0) }
        fn get_size(&self) -> (f32, f32) { (100.0, 50.0) }
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn set_render_incremental(&mut self, incremental: bool) {
            self.incremental.set(incremental);
        }
        fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> {
            if self.incremental.get() && self.hint_enabled.get() { Some(vec![self.rect]) } else { None }
        }
    }

    /// 记录 clip/damage 调用的 mock 渲染器（其余全 no-op）。
    struct ClipRecordingRender {
        clips: Vec<(f32, f32, f32, f32)>,
        damages: Vec<(f32, f32, f32, f32)>,
    }

    impl ClipRecordingRender {
        fn new() -> Self { ClipRecordingRender { clips: Vec::new(), damages: Vec::new() } }
    }

    impl Render for ClipRecordingRender {
        fn draw_shape(&mut self, _shape: huiyu_gui_graphics::shape::Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
            self.clips.push((x, y, width, height));
        }
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (800.0, 600.0) }
        fn add_damage_hint(&mut self, x: f32, y: f32, w: f32, h: f32) {
            self.damages.push((x, y, w, h));
        }
    }

    fn probe_registry() -> (WidgetRegistry, std::sync::Arc<std::sync::Mutex<Box<dyn Widget>>>) {
        let mut registry = WidgetRegistry::new();
        let probe: std::sync::Arc<std::sync::Mutex<Box<dyn Widget>>> = std::sync::Arc::new(
            std::sync::Mutex::new(Box::new(HintProbe {
                rect: (0.0, 20.0, 400.0, 52.0),
                incremental: std::cell::Cell::new(false),
                hint_enabled: std::cell::Cell::new(true),
                rendered: std::cell::Cell::new(false),
            })),
        );
        registry.widgets.insert(1, probe.clone());
        registry.mark_dirty(1);
        (registry, probe)
    }

    #[test]
    fn registry_pushes_clip_and_damage_when_hint_present() {
        let (registry, probe) = probe_registry();
        let mut render = ClipRecordingRender::new();
        registry.render_dirty_widgets(&mut render);
        assert!(probe.lock().unwrap().as_any().downcast_ref::<HintProbe>().unwrap().rendered.get());
        assert_eq!(render.clips, vec![(0.0, 20.0, 400.0, 52.0)], "hint 矩形应作为兜底裁剪窗压栈");
        assert_eq!(render.damages, vec![(0.0, 20.0, 400.0, 52.0)], "hint 矩形应登记局部脏区");
        // render_dirty_widgets_only 与主路径同口径：同样夹 clip。
        let (registry2, _probe2) = probe_registry();
        let mut render2 = ClipRecordingRender::new();
        registry2.render_dirty_widgets_only(&mut render2);
        assert_eq!(render2.clips, vec![(0.0, 20.0, 400.0, 52.0)]);
    }

    #[test]
    fn registry_keeps_legacy_behavior_when_hint_absent() {
        let (registry, probe) = probe_registry();
        // hint 总开关关闭（模拟控件本帧的回退条件）：回退 None ⇒ 不夹 clip、不登记脏区，仍照常渲染。
        probe.lock().unwrap().as_any().downcast_ref::<HintProbe>().unwrap().hint_enabled.set(false);
        let mut render = ClipRecordingRender::new();
        registry.render_dirty_widgets(&mut render);
        assert!(render.clips.is_empty());
        assert!(render.damages.is_empty());
        assert!(probe.lock().unwrap().as_any().downcast_ref::<HintProbe>().unwrap().rendered.get());
    }

    /// 脏件集合是 HashSet、迭代次序随机；重叠脏件（全窗视频与其上的协作光标）若按随机序渲染，
    /// 覆盖关系会逐帧翻转。sorted_dirty_ids 须给出 id 升序（= 建树声明序 = z-order）的确定次序。
    #[test]
    fn dirty_ids_are_sorted_in_z_order() {
        let mut registry = WidgetRegistry::new();
        // 乱序插入
        for id in [90u64, 12, 55, 3, 77] {
            registry.dirty_widgets.insert(id);
        }
        assert_eq!(
            registry.sorted_dirty_ids(),
            vec![3, 12, 55, 77, 90],
            "脏渲染必须按 id 升序（z-order）确定性进行，不得随 HashSet 迭代序漂移"
        );
    }

    /// 注册表登记的宿主局部脏区应与控件自身 `dirty_region_hint()` 合并消费：
    /// 既压兜底裁剪窗，又逐块登记精确 damage；消费后一次性清空，不泄漏到下一帧。
    #[test]
    fn registry_merges_host_local_region_with_widget_hint() {
        let (registry, probe) = probe_registry();
        probe
            .lock()
            .unwrap()
            .as_any()
            .downcast_ref::<HintProbe>()
            .unwrap()
            .incremental
            .set(true);
        let host_rect = (10.0, 30.0, 60.0, 20.0);
        registry.record_dirty_region(1, host_rect);
        let mut render = ClipRecordingRender::new();
        registry.render_dirty_widgets(&mut render);
        assert_eq!(
            render.damages,
            vec![(0.0, 20.0, 400.0, 52.0), (8.0, 28.0, 64.0, 24.0)],
            "控件 hint 与宿主登记区应逐块提交，外扩 2px 覆盖抗锯齿"
        );
        assert!(registry.take_dirty_region_hint(1).is_none(), "局部脏区应一次性消费");
    }

    /// Splitter 面板内的深层 Label 改字：只标脏宿主 + 登记 Label 布局盒，不请求整帧；
    /// 增量渲染时 clip/damage 被裁到该 Label 附近，不再把全屏钉为 full damage。
    #[test]
    fn splitter_inner_attr_change_uses_local_dirty_region() {
        use crate::component::widget::label::Label;
        use crate::component::widget::splitter::Splitter;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut lbl = Component::new("Label".to_string());
        lbl.id = 9201;
        lbl.attributes.insert("id".to_string(), AttrValue::String("deep_label".to_string()));
        lbl.attributes.insert("text".to_string(), AttrValue::String("初值".to_string()));
        let mut sp = Splitter::new(0.0, 0.0, 600.0, 400.0);
        sp.build_children(&[lbl]);
        let label_ptr = sp.find_widget_by_id(9201).expect("面板内 Label 应可达");
        {
            let mut g = label_ptr.lock().unwrap();
            g.set_position(12.0, 40.0);
            g.set_size(80.0, 24.0);
        }
        let mut reg = WidgetRegistry::new();
        reg.insert(72, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        assert!(reg.set_inner_attr_penetrating(9201, "text", "更新后"));
        assert!(reg.dirty_widgets.contains(&72), "宿主 Splitter 应被标脏");
        assert!(!reg.needs_full_render, "单个内件属性变更不得请求整帧重绘");
        let hint = reg.take_dirty_region_hint(72).expect("应登记内件局部脏区");
        assert_eq!(hint.len(), 1);
        assert_eq!(hint[0], (10.0, 38.0, 84.0, 28.0), "脏区应裁到 Label 盒并外扩 2px");
        let text = match label_ptr.lock() {
            Ok(w) => w.as_any().downcast_ref::<Label>().map(|l| l.text.clone()),
            Err(_) => None,
        };
        assert_eq!(text, Some("更新后".to_string()), "属性应真正落到面板内 Label");
    }
}
/// `advice §4.3` / `§6.3` 前置门禁：DSL **静态** `fit:` / `stream:` 必须到得了建件期。
///
/// 工厂臂是静态字面属性的唯一消费口（`set_attr` 的两条臂只在运行期绑定重放时被触达），
/// 漏读的后果是「写了不报错、也完全不生效」。这几条不起窗，只钉住解析口径：
/// 键名、大小写与空白容错、布尔/字符串两写、非法值不猜。
#[cfg(test)]
mod surface_static_stream_attr_tests {
    use super::*;

    fn surface_with(attrs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new("Surface".to_string());
        for (k, v) in attrs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    #[test]
    fn static_fit_is_read_at_build_time() {
        let c = surface_with(&[("fit", AttrValue::String(" COVER ".into()))]);
        let (fit, stream) = surface_static_stream_attrs(&c);
        assert_eq!(fit.as_deref(), Some(" COVER "), "合法 fit 须原样交给 set_attr 落地");
        assert!(!stream, "只写 fit 不得顺带挂流层");
    }

    #[test]
    fn static_stream_accepts_bool_and_string_forms() {
        let bool_form = surface_with(&[("stream", AttrValue::Bool(true))]);
        assert!(surface_static_stream_attrs(&bool_form).1, "`stream: true`（裸布尔）");
        let str_form = surface_with(&[("stream", AttrValue::String("TRUE".into()))]);
        assert!(surface_static_stream_attrs(&str_form).1, "`stream: \"true\"`（字符串写法）");
        let off = surface_with(&[("stream", AttrValue::String("false".into()))]);
        assert!(!surface_static_stream_attrs(&off).1, "显式 false ⇒ 不挂，与运行期 detach 同口径");
        assert!(!surface_static_stream_attrs(&surface_with(&[])).1, "未写 ⇒ 保持 CPU 双缓冲");
    }

    #[test]
    fn unknown_fit_is_dropped_not_guessed() {
        // 非法值必须落回「不设置」（保持缺省 contain），绝不当成 cover/fill 猜一个。
        let c = surface_with(&[("fit", AttrValue::String("stretch".into()))]);
        assert_eq!(surface_static_stream_attrs(&c).0, None);
    }

    /// A3 门禁：Video 的 `stream` 建件期声明必须兼容布尔与字符串两种写法，
    /// 与 Surface 同口径（get_attr_bool 只认 Bool，字符串写法曾会静默失效）。
    #[test]
    fn video_stream_attr_accepts_bool_and_string_forms() {
        let video_with = |attrs: &[(&str, AttrValue)]| {
            let mut c = Component::new("Video".to_string());
            for (k, v) in attrs {
                c.attributes.insert(k.to_string(), v.clone());
            }
            c
        };
        assert_eq!(video_stream_attr(&video_with(&[("stream", AttrValue::Bool(true))])), Some(true));
        assert_eq!(video_stream_attr(&video_with(&[("stream", AttrValue::String(" TRUE ".into()))])), Some(true));
        assert_eq!(video_stream_attr(&video_with(&[("stream", AttrValue::String("false".into()))])), Some(false));
        assert_eq!(video_stream_attr(&video_with(&[])), None, "未写 ⇒ 保持 CPU 光栅（opt-in）");
    }

    fn ptr<W: Widget + 'static>(w: W) -> WidgetPtr {
        std::sync::Arc::new(std::sync::Mutex::new(Box::new(w) as Box<dyn Widget>))
    }

    /// catalog 声明 Surface 支持 @doubleclick，但双击合成过去只覆盖 MouseArea/Table/Tab/Scroll。
    /// 本用例钉住 Surface 命中矩形派发 DoubleClick（局部坐标）、界外不派发的回归。
    #[test]
    fn surface_dispatches_doubleclick_when_hit() {
        let mut reg = WidgetRegistry::new();
        let surface = crate::component::widget::surface::Surface::new(10.0, 20.0, 100.0, 80.0);
        reg.widgets.insert(900_101, ptr(surface));

        let inside = reg.handle_mouse_dbclick(30.0, 40.0);
        assert_eq!(inside.len(), 1, "命中 Surface 应派发恰好一次双击");
        assert_eq!(inside[0].event_type, EventType::DoubleClick);
        assert_eq!(inside[0].widget_id, 900_101);
        assert_eq!(inside[0].text(), "20.0,20.0", "value 应为相对曲面左上角的局部坐标");

        let outside = reg.handle_mouse_dbclick(500.0, 500.0);
        assert!(outside.is_empty(), "界外命中不得派发双击");
    }
}
/// `advice 10.4`：`@doubleclick` 必须派发到**任意命中件**，而不只是 MouseArea / Table。
///
/// `catalog.rs` 早就把 `doubleclick` 声明给了 Canvas / Surface / Button / Link / SpeedDial /
/// ToolBar，但派发端只有 MouseArea 与 Table 会合成该事件 —— 其余控件写 `@doubleclick`
/// 一直静默不触发（本项目不得不在宫格外层套一层透明 MouseArea 绕开）。
#[cfg(test)]
mod dbclick_dispatch_tests {
    use super::*;
    use crate::component::widget::surface::Surface;
    use crate::event::event::EventType;
    use std::sync::{Arc, Mutex};

    fn surface(id: u64, x: f32, y: f32, w: f32, h: f32) -> (u64, WidgetPtr) {
        let mut s = Surface::new(x, y, w, h);
        s.id = format!("surf{id}");
        let boxed: Box<dyn Widget> = Box::new(s);
        (id, Arc::new(Mutex::new(boxed)))
    }

    #[test]
    fn dbclick_reaches_hit_surface_and_carries_local_coords() {
        let mut reg = WidgetRegistry::new();
        let (id, w) = surface(7, 40.0, 60.0, 512.0, 288.0);
        reg.insert(id, w);

        let evs = reg.handle_mouse_dbclick(50.0, 70.0);
        let hit = evs
            .iter()
            .find(|e| e.event_type == EventType::DoubleClick && e.widget_id == id)
            .expect("命中 Surface 必须派发 @doubleclick（catalog 早已声明支持）");
        assert!(hit.value.is_some(), "应携带画布局部坐标");
    }

    #[test]
    fn dbclick_skips_points_with_no_hit() {
        let mut reg = WidgetRegistry::new();
        let (id, w) = surface(7, 40.0, 60.0, 512.0, 288.0);
        reg.insert(id, w);
        let evs = reg.handle_mouse_dbclick(900.0, 900.0);
        assert!(
            evs.iter().all(|e| e.event_type != EventType::DoubleClick),
            "落点不在任何件内不得凭空派发"
        );
    }

    /// 容器与子件同时命中时只发**最深**那一件：语义等同点击冒泡（子件先收、再由
    /// `bubble_events` 上抛祖先），不会让整层容器各跑一遍回调。
    #[test]
    fn dbclick_targets_deepest_hit_only() {
        let mut reg = WidgetRegistry::new();
        // 全窗容器（父链根，深度 0）
        let (outer, ow) = surface(1, 0.0, 0.0, 800.0, 600.0);
        reg.insert(outer, ow);
        // 容器内的子件（深度 2）
        let (inner, iw) = surface(7, 40.0, 60.0, 512.0, 288.0);
        reg.insert(inner, iw);
        reg.set_parent(inner, 5);
        reg.set_parent(5, outer);

        let evs = reg.handle_mouse_dbclick(50.0, 70.0);
        let targets: Vec<u64> = evs
            .iter()
            .filter(|e| e.event_type == EventType::DoubleClick)
            .map(|e| e.widget_id)
            .collect();
        assert!(targets.contains(&inner), "最深层子件必须收到 @doubleclick");
        assert!(!targets.contains(&outer), "同一拍不得给外层容器再补一条（祖先靠冒泡）");
    }
}
#[cfg(test)]
mod theme_override_tests {
    use super::*;
    use crate::component::widget::animal_dialog::AnimalDialog;
    use crate::component::widget::upload::UploadComponent;
    use crate::component::widget::speed_dial::SpeedDial;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn build(dsl: &str) -> WidgetPtr {
        let comps = parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        create_widget(&comps[0], &layouts[0], 1.0).expect("应建出控件")
    }

    #[test]
    fn animal_dialog_colors_are_overridable_from_dsl() {
        let ptr = build(r#"AnimalDialog {
            bg-color: #010203 border-color: #111213 title-color: #212223
            item-color: #313233 accent-color: #414243
        }"#);
        let g = ptr.lock().unwrap();
        let ad = g.as_any().downcast_ref::<AnimalDialog>().unwrap();
        assert_eq!(ad.bg_color, Color::rgb(1, 2, 3));
        assert_eq!(ad.border_color, Color::rgb(17, 18, 19));
        assert_eq!(ad.title_color, Color::rgb(33, 34, 35));
        assert_eq!(ad.item_color, Color::rgb(49, 50, 51));
        assert_eq!(ad.accent_color, Color::rgb(65, 66, 67));
    }

    #[test]
    fn upload_colors_are_overridable_from_dsl() {
        let ptr = build(r#"Upload {
            bg-color: #0a0b0c bg-hover-color: #1a1b1c border-color: #2a2b2c
            border-active-color: #3a3b3c icon-color: #4a4b4c
            icon-hover-color: #5a5b5c hint-color: #6a6b6c
        }"#);
        let g = ptr.lock().unwrap();
        let up = g.as_any().downcast_ref::<UploadComponent>().unwrap();
        assert_eq!(up.bg_color, Color::rgb(10, 11, 12));
        assert_eq!(up.bg_hover_color, Color::rgb(26, 27, 28));
        assert_eq!(up.border_color, Color::rgb(42, 43, 44));
        assert_eq!(up.border_active_color, Color::rgb(58, 59, 60));
        assert_eq!(up.icon_color, Color::rgb(74, 75, 76));
        assert_eq!(up.icon_hover_color, Color::rgb(90, 91, 92));
        assert_eq!(up.hint_color, Color::rgb(106, 107, 108));
    }

    #[test]
    fn speed_dial_item_colors_are_overridable_from_dsl() {
        let ptr = build(r#"SpeedDial {
            item-bg-color: #0d0e0f item-fg-color: #1d1e1f
            item-disabled-fg-color: #2d2e2f item-hover-bg-color: #3d3e3f
        }"#);
        let g = ptr.lock().unwrap();
        let sd = g.as_any().downcast_ref::<SpeedDial>().unwrap();
        assert_eq!(sd.item_bg, Color::rgb(13, 14, 15));
        assert_eq!(sd.item_fg, Color::rgb(29, 30, 31));
        assert_eq!(sd.item_disabled_fg, Color::rgb(45, 46, 47));
        assert_eq!(sd.item_hover_bg, Color::rgb(61, 62, 63));
    }

    #[test]
    fn palette_defaults_stay_unchanged_without_override() {
        // 未覆写时仍为原内置配色（防止默认观感被改）。
        let ptr = build("AnimalDialog {}");
        let g = ptr.lock().unwrap();
        let ad = g.as_any().downcast_ref::<AnimalDialog>().unwrap();
        assert_eq!(ad.bg_color, Color::rgb(50, 50, 55));
        assert_eq!(ad.accent_color, Color::rgb(100, 150, 250));
    }
}
#[cfg(test)]
mod mouse_session_rebuild_tests {
    use super::*;
    use crate::component::widget::mouse_area::MouseArea;
    use crate::event::event::EventType;
    use huiyu_gui_graphics::{render::Render, shape::Shape};

    struct NoopRender;
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    fn area(id: u64) -> WidgetPtr {
        let mut a = MouseArea::new(10.0, 20.0, 200.0, 100.0);
        a.id = format!("area{id}");
        a.hover_enabled = true;
        Arc::new(Mutex::new(Box::new(a)))
    }

    #[test]
    fn mouse_session_survives_rebuild_and_dispatches_mouseup_without_extra_mouseenter() {
        let mut reg = WidgetRegistry::new();
        let id = 42;
        let ptr = area(id);
        {
            let mut w = ptr.lock().unwrap();
            let a = w.as_any_mut().downcast_mut::<MouseArea>().unwrap();
            a.contains_mouse = true;
            a.is_pressed = true;
            a.is_dragging = true;
        }
        reg.insert(id, ptr);
        reg.dragging_widget_id = Some(id);
        reg.mouse_area_hover = Some(id);
        reg.last_pointer_pos = Some((50.0, 60.0));

        // 模拟整树重建：先抓运行态与会话快照，再 clear() 并造全新实例。
        let bound_attrs = HashMap::new();
        let states = reg.collect_runtime_states(&bound_attrs);
        let session = reg.snapshot_mouse_session();
        reg.clear();
        reg.insert(id, area(id));
        reg.apply_runtime_states(states);
        reg.restore_mouse_session(session);

        assert_eq!(reg.dragging_widget_id, Some(id));
        assert_eq!(reg.mouse_area_hover, Some(id));
        {
            let w = reg.widgets.get(&id).unwrap().lock().unwrap();
            let a = w.as_any().downcast_ref::<MouseArea>().unwrap();
            assert!(a.is_pressed && a.is_dragging && a.contains_mouse);
        }

        // 光标仍停在原区域：不得因重建重发 @mouseenter。
        let moves = reg.handle_mouse_move(50.0, 60.0);
        assert!(
            moves.iter().all(|e| e.event_type != EventType::MouseEnter),
            "重建后光标未移动，不得重复派发 @mouseenter"
        );

        // 松手必须命中拖拽目标、派发 @mouseup 并复位会话。
        let ups = reg.handle_mouse_release(50.0, 60.0, &mut NoopRender);
        assert!(
            ups.iter().any(|e| e.event_type == EventType::MouseUp && e.widget_id == id),
            "重建后松手必须派发 @mouseup"
        );
        assert_eq!(reg.dragging_widget_id, None);
        let w = reg.widgets.get(&id).unwrap().lock().unwrap();
        let a = w.as_any().downcast_ref::<MouseArea>().unwrap();
        assert!(!a.is_pressed && !a.is_dragging);
    }

    /// 回归：ScrollView 自身横/竖滑块按下时，WidgetRegistry 必须把该容器登记为拖拽目标，
    /// 否则「点击轨道能跳、按住滑块拖不动」（`handle_thumb_drag_x` 永不执行）。
    #[test]
    fn scrollview_own_hscrollbar_thumb_drag_registers_drag_target() {
        use crate::component::widget::scrollview::ScrollView;
        let mut reg = WidgetRegistry::new();
        let sv: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(
            ScrollView::new(10.0, 10.0, 200.0, 100.0),
        )));
        let id = 77;
        reg.insert(id, sv.clone());
        // 先建立布局缓存，再声明内容超宽：避免 prepare_layout 把手工 content_total_width 重算为 0。
        {
            let mut w = sv.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            let _ = s.handle_content_click(15.0, 15.0, &Default::default(), &mut NoopRender);
            s.content_total_width.set(400.0);
        }
        let hbar_y = 10.0 + 100.0 - 5.0; // 10px 底部横条中段
        reg.handle_mouse_click(30.0, hbar_y, &mut NoopRender);
        assert_eq!(reg.dragging_widget_id, Some(id), "按下横向滑块必须把 ScrollView 登记为拖拽目标");
        assert!(
            sv.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().is_thumb_dragging_x,
            "按下横向滑块应进入拖拽态"
        );
        reg.handle_mouse_drag(150.0, hbar_y, &mut NoopRender);
        let off = sv.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset_x;
        assert!(off > 0.0, "拖拽横向滑块须跟手改变 scroll_offset_x，实得 {off}");
        reg.handle_mouse_release(150.0, hbar_y, &mut NoopRender);
        assert_eq!(reg.dragging_widget_id, None);
        assert!(!sv.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().is_thumb_dragging_x);
    }

    /// 回归：设计器画布的透明 MouseArea 覆盖层与宿主 ScrollView 底部滚动条带重叠时，
    /// 滚动条带必须先拿到按下，否则「点击轨道能跳、按住滑块拖不动」。
    /// 同时覆盖层在内容区仍应正常取点（不回归）。
    #[test]
    fn scrollbar_band_takes_pointer_over_overlay_mouse_area() {
        use crate::component::widget::scrollview::ScrollView;
        let mut reg = WidgetRegistry::new();
        let sv: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(
            ScrollView::new(10.0, 10.0, 200.0, 100.0),
        )));
        let sv_id = 77;
        reg.insert(sv_id, sv.clone());
        {
            let mut w = sv.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            let _ = s.handle_content_click(15.0, 15.0, &Default::default(), &mut NoopRender);
            s.content_total_width.set(400.0);
        }
        // 模拟 canvas_pick：与 ScrollView 完全同矩形的透明取点层，登记在其后
        let mut overlay = MouseArea::new(10.0, 10.0, 200.0, 100.0);
        overlay.id = "canvas_pick".to_string();
        let overlay: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(overlay)));
        let overlay_id = 78;
        reg.insert(overlay_id, overlay.clone());

        let hbar_y = 10.0 + 100.0 - 5.0;
        let events = reg.handle_mouse_click(30.0, hbar_y, &mut NoopRender);
        assert_eq!(reg.dragging_widget_id, Some(sv_id), "底部滚动条必须优先于覆盖层");
        assert!(
            events.iter().all(|e| e.widget_id != overlay_id),
            "按在滚动条带上不得向覆盖层派发 @mousedown"
        );
        assert!(!overlay.lock().unwrap().as_any().downcast_ref::<MouseArea>().unwrap().is_pressed);
        reg.handle_mouse_drag(150.0, hbar_y, &mut NoopRender);
        let off = sv.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset_x;
        assert!(off > 0.0, "覆盖层存在时横向滑块拖拽仍须生效，实得 {off}");
        reg.handle_mouse_release(150.0, hbar_y, &mut NoopRender);

        // 内容区点击：覆盖层照常收到 @mousedown
        let events = reg.handle_mouse_click(80.0, 50.0, &mut NoopRender);
        assert_eq!(reg.dragging_widget_id, Some(overlay_id), "内容区仍应由覆盖层取点");
        assert!(events.iter().any(|e| e.event_type == EventType::MouseDown && e.widget_id == overlay_id));
        reg.handle_mouse_release(80.0, 50.0, &mut NoopRender);
    }

    #[test]
    fn mouse_session_restore_ignores_ids_absent_from_new_tree() {
        let mut reg = WidgetRegistry::new();
        reg.restore_mouse_session(MouseSessionSnapshot {
            dragging_widget_id: Some(99),
            mouse_area_hover: Some(100),
            last_pointer_pos: Some((1.0, 2.0)),
        });
        assert_eq!(reg.dragging_widget_id, None);
        assert_eq!(reg.mouse_area_hover, None);
        assert_eq!(reg.last_pointer_pos, Some((1.0, 2.0)));
    }

    /// advice §19：`Rectangle` 是真正的图形原语，走与 VLayout 同一条 fill/token 管线，
    /// 因此 `background-color: {{field}}` / `var(--token)` 与 Label 同口径，无需 Label 冒充。
    #[test]
    fn rectangle_widget_supports_background_color_binding() {
        let mut comp = huiyu_gui_ui::tree::tokenizer::Component::new("Rectangle".to_string());
        comp.attributes.insert("background-color".into(),
            huiyu_gui_ui::tree::tokenizer::AttrValue::Interpolation("tab_indicator".into()));
        let lay = huiyu_gui_ui::tree::locate::LayoutResult {
            id: 1, name: "Rectangle".into(), x: 0.0, y: 0.0, width: 100.0, height: 2.0, children: Vec::new(),
        };
        let ptr = create_widget(&comp, &lay, 1.0).expect("Rectangle 应建件");
        {
            let w = ptr.lock().unwrap();
            let l = w.as_any().downcast_ref::<crate::component::widget::layout::Layout>()
                .expect("Rectangle 应复用 Layout 填充管线");
            assert!(l.background.is_none(), "未回灌绑定前不猜色");
        }
        drop(ptr);
        let mut reg = WidgetRegistry::new();
        reg.insert(1, crate::component::widget::widget_trait::create_widget(&comp, &lay, 1.0).unwrap());
        reg.set_widget_attr(1, "background-color", "#409EFF");
        let ptr = reg.get_any(1).map(|(p, _)| p).unwrap();
        let w = ptr.lock().unwrap();
        let l = w.as_any().downcast_ref::<crate::component::widget::layout::Layout>().unwrap();
        assert!(l.background.is_some(), "绑定回灌后背景色应生效");
    }

    /// advice §14：鼠标派生事件统一携带窗口逻辑坐标，业务层不再硬编码布局常量反推菜单位置。
    #[test]
    fn mouse_events_carry_pointer_pos() {
        let mut reg = WidgetRegistry::new();
        let mut btn = crate::component::widget::button::Button::new(10.0, 20.0, 80.0, 30.0, "OK");
        use crate::component::widget::widget_trait::Clickable;
        btn.set_click_callback(Box::new(|| {}));
        reg.insert(77, Arc::new(Mutex::new(Box::new(btn) as Box<dyn Widget>)));
        let clicks = reg.handle_mouse_click(42.0, 33.0, &mut NoopRender);
        assert!(clicks.iter().any(|e| e.event_type == crate::event::event::EventType::Click
            && e.pointer_pos == Some((42.0, 33.0))));
        let menus = reg.handle_context_menu(42.0, 33.0);
        assert!(menus.iter().all(|e| e.pointer_pos == Some((42.0, 33.0))));
        let dbl = reg.handle_mouse_dbclick(42.0, 33.0);
        assert!(dbl.iter().all(|e| e.pointer_pos == Some((42.0, 33.0))));
    }

    /// 右键命中 Tab 条带时应把页签索引放进 ContextMenu 事件，供业务弹出页签操作菜单。
    #[test]
    fn tab_strip_context_menu_carries_item_index() {
        let mut tab = crate::component::widget::tab::TabControl::new(0.0, 0.0, 400.0, 200.0);
        tab.tab_height = 38.0;
        tab.add_page("A");
        tab.add_page("B");
        let mut reg = WidgetRegistry::new();
        reg.insert(9, Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)));

        let menus = reg.handle_context_menu(30.0, 14.0);
        assert!(menus.iter().any(|e| e.event_type == crate::event::event::EventType::ContextMenu
            && e.widget_id == 9 && e.item_index == Some(0)),
            "右键第一个页签应携带 item_index=0");
        let blank = reg.handle_context_menu(395.0, 14.0);
        assert!(blank.iter().all(|e| e.item_index.is_none()),
            "右键页签栏空白/追加区不应误带页签索引");
    }

    /// Splitter 面板内的 Tab 不进主注册表：右键条带仍须派发到内部子件 id 并带页签索引。
    #[test]
    fn splitter_inner_tab_context_menu_carries_item_index() {
        use crate::component::widget::splitter::{Splitter, SplitterChild};
        let mut tab = crate::component::widget::tab::TabControl::new(0.0, 0.0, 400.0, 200.0);
        tab.tab_height = 38.0;
        tab.add_page("A");
        tab.add_page("B");
        let mut sp = Splitter::new(0.0, 0.0, 800.0, 400.0);
        sp.children.push(SplitterChild {
            widget: Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)),
            id: 21,
            dsl_id: "req_tab_strip".into(),
            tag: "Tab".into(),
            click_handler: None,
            panel: 0,
        });
        let mut reg = WidgetRegistry::new();
        reg.insert(3, Arc::new(Mutex::new(Box::new(sp) as Box<dyn Widget>)));

        let menus = reg.handle_context_menu(30.0, 14.0);
        assert!(menus.iter().any(|e| e.event_type == crate::event::event::EventType::ContextMenu
            && e.widget_id == 21 && e.item_index == Some(0)),
            "Splitter 内部 Tab 右键应命中内部子件 id=21 并携带 item_index=0");
    }

    /// advice #45：DSL `auto-icon: false` 须在建件期落到 `Tree.auto_icon`，
    /// 否则数据与 TreeItemLayout 自绘图标重叠成双图标。
    #[test]
    fn tree_auto_icon_false_honored_at_creation() {
        let mut comp = huiyu_gui_ui::tree::tokenizer::Component::new("Tree".to_string());
        comp.attributes.insert("auto-icon".into(),
            huiyu_gui_ui::tree::tokenizer::AttrValue::Bool(false));
        let lay = huiyu_gui_ui::tree::locate::LayoutResult {
            id: 1, name: "Tree".into(), x: 0.0, y: 0.0, width: 200.0, height: 300.0,
            children: Vec::new(),
        };
        let ptr = create_widget_inner(&comp, &lay, 1.0).expect("Tree 应建件");
        let w = ptr.lock().unwrap();
        let tree = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>().unwrap();
        assert!(!tree.auto_icon, "auto-icon: false 不得被默认 true 覆盖");
    }
}
#[cfg(test)]
mod advice_63_tests {
    use super::*;
    use std::any::Any;
    use crate::component::widget::label::{BgSource, Label};
    use crate::component::widget::tab::TabControl;
    use huiyu_gui_ui::tree::locate::LayoutResult;
    use huiyu_gui_ui::tree::style::StyleTokens;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn lay(id: u64, tag: &str) -> LayoutResult {
        LayoutResult {
            id,
            name: tag.to_string(),
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 40.0,
            children: Vec::new(),
        }
    }

    /// advice #63：建树期读 `background-color`、但无 `BindableWidget` 派生/手写臂的控件，
    /// 换肤重放下发 `background-color` 必须真正落到活件字段，不能静默丢弃。
    #[test]
    fn runtime_background_color_reaches_widgets_without_build_only_arm() {
        use crate::component::widget::{
            dialog::Dialog, drawer::Drawer, float_layout::FloatLayout,
            grid_view::GridView, list::List, popup::Popup,
            scrollview::ScrollView, table::Table, tree::Tree,
        };
        let value = "#151b26";
        let expected = crate::ui::gradient_util::parse_color_style(value).unwrap();
        let cases: Vec<(Box<dyn Widget>, &str)> = vec![
            (Box::new(Tree::new(0.0, 0.0, 200.0, 300.0)), "Tree"),
            (Box::new(TabControl::new(0.0, 0.0, 400.0, 300.0)), "Tab"),
            (Box::new(ScrollView::new(0.0, 0.0, 200.0, 300.0)), "ScrollView"),
            (Box::new(List::new(0.0, 0.0, 200.0, 300.0)), "List"),
            (Box::new(Table::new(0.0, 0.0, 200.0, 300.0)), "Table"),
            (Box::new(Dialog::new(0.0, 0.0, 300.0, 200.0, "T")), "Dialog"),
            (Box::new(Drawer::new(0.0, 0.0, 300.0, 200.0, "T")), "Drawer"),
            (Box::new(FloatLayout::new(0.0, 0.0, 300.0, 200.0)), "FloatLayout"),
            (Box::new(Popup::new(0.0, 0.0, 200.0, 100.0)), "Popup"),
            (Box::new(GridView::new(0.0, 0.0, 200.0, 300.0)), "GridView"),
        ];
        for (mut boxed, name) in cases {
            set_widget_attr_with_common(&mut *boxed, "background-color", value);
            let bg = boxed.as_any().downcast_ref::<Tree>().map(|w| w.background_color.clone())
                .or_else(|| boxed.as_any().downcast_ref::<TabControl>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<ScrollView>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<List>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<Table>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<Dialog>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<Drawer>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<FloatLayout>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<Popup>().map(|w| w.background_color.clone()))
                .or_else(|| boxed.as_any().downcast_ref::<GridView>().map(|w| w.background_color.clone()))
                .expect("所有样本都应带 background_color 字段");
            assert_eq!(bg, Some(expected.clone()), "{name} 的运行期 background-color 未生效");
        }
    }

    /// advice #63：宿主可多层嵌套（Tab → ScrollView → Label）。换肤重算整树继承底色时，
    /// 必须沿 `child_widget_entries` 逐层下钻，不能只刷新顶层 Tab/ScrollView 的直接子件，
    /// 否则内层 Label 的 BgSource::Explicit 永久停在旧皮肤（表头残留浅色条）。
    #[test]
    fn nested_host_inherited_bg_refreshes_on_skin_replay() {
        struct NestedHost {
            children: Vec<(u64, WidgetPtr)>,
        }
        impl Widget for NestedHost {
            fn render(&self, _render: &mut dyn Render) {}
            fn set_position(&mut self, _x: f32, _y: f32) {}
            fn set_size(&mut self, _width: f32, _height: f32) {}
            fn get_position(&self) -> (f32, f32) { (0.0, 0.0) }
            fn get_size(&self) -> (f32, f32) { (200.0, 40.0) }
            fn as_any(&self) -> &dyn Any { self }
            fn as_any_mut(&mut self) -> &mut dyn Any { self }
            fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> { self.children.clone() }
        }
        fn ptr(w: impl Widget + 'static) -> WidgetPtr {
            Arc::new(Mutex::new(Box::new(w) as Box<dyn Widget>))
        }

        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        crate::ui::style_sheet::set_style_tokens(StyleTokens::from([("kv-bg".into(), "#f3f7fd".into())]));
        let mut parent = Component::new("HLayout".to_string());
        parent.id = 9101;
        parent.attributes.insert("background-color".into(), AttrValue::String("var(--kv-bg)".into()));
        let mut child = Component::new("Label".to_string());
        child.id = 9102;
        parent.children.push(child.clone());
        let mut root = Component::new("Window".to_string());
        root.id = 9100;
        root.children.push(parent.clone());
        let mut blue = vec![root.clone()];
        crate::ui::style_sheet::apply_to_tree(&mut blue);
        let mut old_map = HashMap::new();
        compute_inherited_bg_map(&blue, None, &mut old_map);

        let label = create_widget_inner(&child, &lay(9102, "Label"), 1.0).unwrap();
        apply_inherited_bg(&label, &child, &old_map);
        assert!(matches!(label.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().inherited_bg,
            Some(BgSource::Explicit(c)) if c.red == 0xf3));

        // 三层嵌套宿主：TabHost → ScrollHost → Label（Label 在 depth=3）
        let inner = ptr(NestedHost { children: vec![(9102, label.clone())] });
        let outer = ptr(NestedHost { children: vec![(9101, inner.clone())] });
        let mut reg = WidgetRegistry::new();
        reg.insert(9103, outer);

        crate::ui::style_sheet::set_style_tokens(StyleTokens::from([("kv-bg".into(), "#161c28".into())]));
        let mut dark = vec![root];
        crate::ui::style_sheet::apply_to_tree(&mut dark);
        refresh_inherited_bg(&reg, &dark);
        assert!(matches!(label.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().inherited_bg,
            Some(BgSource::Explicit(c)) if c.red == 0x16 && c.green == 0x1c && c.blue == 0x28),
            "多层宿主内的 Label 继承底色应同步为暗色板");
        crate::ui::style_sheet::set_style_tokens(StyleTokens::new());
    }

    /// 复用同一 Dialog 时，显式打开必须按「未烘值原始模板」重建内容子件：
    /// 不能拿 `ViewInfo.components` / 上一轮 `content_host` 里已被 Repeater 展开烘入的字面值，
    /// 否则「新增行 → 填值 → 取消 → 编辑行 → 取消 → 新增行」会残留上一轮输入框内容。
    #[test]
    fn show_dialog_rebuilds_from_original_unbaked_template() {
        use crate::component::widget::dialog::Dialog;
        use crate::component::widget::input::Input;
        fn px(v: f32) -> AttrValue { AttrValue::Number(v, Some("px".into())) }

        // 原始 DSL 模板：Input 的 value 仍为 {{value}} 插值
        let mut input = Component::new("Input".to_string());
        input.id = 9202;
        input.attributes.insert("value".to_string(), AttrValue::Interpolation("value".to_string()));
        input.attributes.insert("height".to_string(), px(34.0));
        let mut original = Component::new("Dialog".to_string());
        original.attributes.insert("id".to_string(), AttrValue::String("row_dialog".to_string()));
        original.children.push(input);

        let mut d = Dialog::new(0.0, 0.0, 400.0, 340.0, "行数据");
        let (cx, cy, cw, ch) = d.content_area_rect();
        d.build_content_children(&original, cx, cy, cw, ch);
        d.show();

        // 模拟上一轮 Repeater 展开把 {{value}} 烘成字面值的宿主
        let mut baked = original.clone();
        baked.children[0].attributes.insert("value".to_string(), AttrValue::String("D-001".to_string()));
        d.hide();
        d.build_content_children(&baked, cx, cy, cw, ch);
        d.hide();
        let input_text = |d: &Dialog| -> Option<String> {
            let w = d.find_widget_by_id(9202)?;
            let w = w.lock().unwrap();
            w.as_any().downcast_ref::<Input>().map(|i| i.text.clone())
        };
        assert_eq!(input_text(&d).as_deref(), Some("D-001"), "前提：已烘值宿主带入上一轮输入");

        let mut reg = WidgetRegistry::new();
        reg.set_original_components(std::slice::from_ref(&original));
        reg.register_dsl_id("row_dialog", 9201);
        reg.insert(9201, Arc::new(Mutex::new(Box::new(d) as Box<dyn Widget>)));
        reg.show_dialog(9201);

        let w = reg.get(9201).unwrap();
        let w = w.lock().unwrap();
        let d = w.as_any().downcast_ref::<Dialog>().unwrap();
        assert!(d.is_visible);
        let host_val = match d.content_host.as_ref().unwrap().children[0].attributes.get("value") {
            Some(AttrValue::Interpolation(f)) => f.as_str(),
            other => panic!("应按原始未烘值模板重建，实得 {other:?}"),
        };
        assert_eq!(host_val, "value");
        assert_ne!(input_text(d).as_deref(), Some("D-001"),
            "重建后的 Input 不得残留上一轮烘入的 D-001；插值属性在显式显示后由绑定重放推入当前模型值");
    }

    /// 阶段1接缝：域包经 `register_widget_factory` 注册的构造函数应优先于内建 match 生效，
    /// 并沿用 `create_widget` 的 hidden / dsl_id 通用语义。
    #[test]
    fn registered_widget_factory_intercepts_create_widget() {
        use crate::component::widget::widget_trait::{create_widget, register_widget_factory, widget_factory_for};
        use huiyu_gui_ui::tree::locate::{LayoutResult, locate};
        use huiyu_gui_ui::tree::tokenizer::{Component, parse_layout};

        fn probe_ctor(_component: &Component, layout: &LayoutResult, _dpi: f32) -> Option<WidgetPtr> {
            let btn = crate::component::widget::button::Button::new(layout.x, layout.y, layout.width, layout.height, "seam");
            Some(std::sync::Arc::new(std::sync::Mutex::new(Box::new(btn) as Box<dyn Widget>)))
        }
        register_widget_factory("__SeamProbeTag", probe_ctor);
        assert!(widget_factory_for("__SeamProbeTag").is_some());
        assert!(registered_widget_factory_tags().contains(&"__SeamProbeTag"));

        let comps = parse_layout(r#"__SeamProbeTag { id: "probe" width: 100px height: 40px }"#);
        let layouts = locate(&comps);
        let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("已注册 tag 应由构造函数创建");
        let w = ptr.lock().unwrap();
        assert_eq!(w.dsl_id(), "probe", "通用 dsl_id 回填应对外置构造函数生效");
        assert!(w.as_any().downcast_ref::<crate::component::widget::button::Button>().is_some());
    }
}
