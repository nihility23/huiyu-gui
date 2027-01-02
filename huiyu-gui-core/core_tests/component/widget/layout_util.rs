#[cfg(test)]
mod tests {
    use super::*;

    fn comp(tag: &str) -> Component {
        Component::new(tag.to_string())
    }

    fn num(c: &mut Component, key: &str, v: f32) {
        c.attributes.insert(key.to_string(), AttrValue::Number(v, Some("px".to_string())));
    }

    /// 四边声明的优先级高于简写；只声明简写时四边同值。
    #[test]
    fn padding_prefers_sides_over_shorthand() {
        let mut c = comp("VLayout");
        num(&mut c, "padding-left", 16.0);
        num(&mut c, "padding-right", 4.0);
        assert_eq!(padding(&c), (16.0, 0.0, 4.0, 0.0), "四边声明优先，未声明的边为 0");

        let mut shorthand = comp("VLayout");
        num(&mut shorthand, "padding", 12.0);
        assert_eq!(padding(&shorthand), (12.0, 12.0, 12.0, 12.0));
    }

    /// dp 单位按 96/160 折算，与各容器原 `get_attr_px` 一致。
    #[test]
    fn attr_px_converts_units() {
        let mut c = comp("Label");
        c.attributes.insert("width".to_string(), AttrValue::Number(16.0, Some("dp".to_string())));
        c.attributes.insert("height".to_string(), AttrValue::Weight(1));
        assert_eq!(attr_px(&c, "width"), Some(9.6));
        assert_eq!(attr_px(&c, "height"), None, "Weight 不是像素值");
        assert_eq!(attr_weight(&c, "height"), Some(1.0));
    }

    /// 容器内的 `wrap_content` 必须由内容测量接管（内联文字 Switch 的胶囊盒按文字撑开），
    /// 而「未写该属性」仍落到调用方兜底值——否则所有历史声明的落位几何都会被改写。
    #[test]
    fn size_or_measures_wrap_content_but_keeps_legacy_fallback_when_absent() {
        let mut c = comp("Switch");
        c.attributes.insert("inline-text".to_string(), AttrValue::Bool(true));
        c.attributes.insert("active-text".to_string(), AttrValue::String("完整展示多个内容".to_string()));
        c.attributes.insert("width".to_string(), AttrValue::WrapContent);
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        assert!(size_or(&c, "width", 80.0) > 150.0, "wrap_content 必须按文字撑开, got {}", size_or(&c, "width", 80.0));
        assert!((size_or(&c, "height", 40.0) - 22.0).abs() < 0.5, "盒高应为胶囊高 14+8");

        // 未写该属性：保持调用方兜底，不被内容测量接管（零回归）。
        let bare = comp("Switch");
        assert_eq!(size_or(&bare, "width", 80.0), 80.0);
        // 显式像素优先于一切。
        let mut fixed = comp("Switch");
        num(&mut fixed, "width", 76.0);
        assert_eq!(size_or(&fixed, "width", 80.0), 76.0);
    }

    /// gap 只在可见子件之间插入：hidden 子件不占位也不占 gap。
    #[test]
    fn gap_and_visible_children_skip_hidden() {
        let mut c = comp("VLayout");
        num(&mut c, "space", 10.0);

        let mut a = comp("Label");
        a.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        c.children.push(a);
        c.children.push(comp("Label"));
        c.children.push(comp("Label"));

        assert_eq!(visible_children(&c).len(), 2, "hidden 子件不参与布局");
        assert_eq!(gap_total(10.0, visible_children(&c).len()), 10.0, "两个可见子件 = 1 个 gap");
        assert_eq!(gap_total(10.0, 0), 0.0);
        assert_eq!(gap_total(10.0, 1), 0.0);
    }

    /// 叠放族落位（全宿主共用的单一实现）：
    /// ① hidden 页不入列（StackLayout 的懒渲染靠这条，不建件也不进命中）；
    /// ② 容器级 `h-align`/`v-align` 决定落点、子件自身声明覆盖容器、都没写时贴内容盒左上角
    ///    （缺省档逐位等于改造前）；
    /// ③ `match_parent` 铺满 padding 收缩后的内容盒，显式像素优先于 `natural_height` 兜底。
    #[test]
    fn stack_child_positions_skip_hidden_and_honor_align_and_match_parent() {
        // 未写高度交给宿主闭包：这里按声明的 height 取值，缺省 40。
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);

        let mut stack = comp("StackLayout");
        num(&mut stack, "padding", 10.0);
        stack.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        stack.attributes.insert("v-align".to_string(), AttrValue::String("center".to_string()));

        let mut off = comp("Label");
        off.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        stack.children.push(off);

        let mut page = comp("Label");
        num(&mut page, "width", 200.0);
        num(&mut page, "height", 56.0);
        stack.children.push(page.clone());

        // 内容盒 = (10,10) 起、300×100（320×120 减四边 padding 10）。
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!(placed.len(), 1, "hidden 页不得进入叠放落位");
        assert_eq!(
            (placed[0].0, placed[0].1, placed[0].2, placed[0].3),
            (60.0, 32.0, 200.0, 56.0),
            "容器 center ⇒ x = 10 + (300-200)/2, y = 10 + (100-56)/2"
        );

        // 子件自身声明覆盖容器声明：贴右下。
        let mut pinned = comp("Label");
        num(&mut pinned, "width", 200.0);
        num(&mut pinned, "height", 56.0);
        pinned.attributes.insert("h-align".to_string(), AttrValue::String("right".to_string()));
        pinned.attributes.insert("v-align".to_string(), AttrValue::String("bottom".to_string()));
        stack.children[1] = pinned.clone();
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (110.0, 54.0), "子件 h-align/v-align 覆盖容器：right/bottom 贴内容盒右下");

        // match_parent 铺满内容盒，且不受宿主闭包影响。
        let mut fill = comp("Label");
        fill.attributes.insert("width".to_string(), AttrValue::MatchParent);
        fill.attributes.insert("height".to_string(), AttrValue::MatchParent);
        stack.children[1] = fill;
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1, placed[0].2, placed[0].3), (10.0, 10.0, 300.0, 100.0));

        // 零回归：容器与子件都不写对齐 ⇒ 贴内容盒左上角。
        let mut bare = comp("FrameLayout");
        bare.children.push(pinned);
        let bare = {
            let mut b = bare;
            b.children[0].attributes.remove("h-align");
            b.children[0].attributes.remove("v-align");
            b
        };
        let placed = stack_child_positions(&bare, 8.0, 8.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (8.0, 8.0), "未声明对齐时贴左上（逐位等于改造前的落点）");
    }

    /// 通用尺寸约束（min/max）在自绘容器出口生效：
    /// ① `size_or` 的结果被 min/max 夹取，min > max 按 max 优先，未声明保持原值；
    /// ② `stack_child_positions` 落位尺寸按内容盒基准解百分比约束并夹取。
    #[test]
    fn size_or_and_stack_positions_clamp_to_min_max() {
        let mut c = comp("Label");
        num(&mut c, "width", 100.0);
        num(&mut c, "min-width", 150.0);
        assert_eq!(size_or(&c, "width", 80.0), 150.0, "min-width 应把 100 夹到 150");

        let mut capped = comp("Label");
        num(&mut capped, "width", 300.0);
        num(&mut capped, "max-width", 200.0);
        assert_eq!(size_or(&capped, "width", 80.0), 200.0, "max-width 应把 300 夹到 200");

        let mut conflicted = comp("Label");
        num(&mut conflicted, "width", 100.0);
        num(&mut conflicted, "min-width", 300.0);
        num(&mut conflicted, "max-width", 180.0);
        assert_eq!(size_or(&conflicted, "width", 80.0), 180.0, "min>max 应按 max 优先");

        let bare = comp("Label");
        assert_eq!(size_or(&bare, "width", 80.0), 80.0, "未声明约束不改变兜底值");

        let mut stack = comp("BoxLayout");
        num(&mut stack, "padding", 10.0);
        let mut child = comp("Label");
        num(&mut child, "width", 100.0);
        num(&mut child, "height", 40.0);
        num(&mut child, "max-height", 20.0);
        child.attributes.insert("min-width".to_string(), AttrValue::Number(50.0, Some("%".to_string())));
        stack.children.push(child);
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        // 内容盒 300×100：min-width 50% = 150，max-height 20
        assert_eq!((placed[0].2, placed[0].3), (150.0, 20.0), "叠放族子件尺寸应按内容盒基准夹取");
    }

    /// 约束解析结果与主引擎同源：min>max 的非法组合同样按 max 优先。
    #[test]
    fn resolve_size_constraints_reads_min_max_and_falls_back_on_conflict() {
        let mut c = comp("Label");
        num(&mut c, "min-width", 300.0);
        num(&mut c, "max-width", 180.0);
        num(&mut c, "min-height", 40.0);
        let (min_w, min_h, max_w, max_h) = resolve_size_constraints(&c);
        assert_eq!((min_w, min_h, max_w, max_h), (300.0, 40.0, 180.0, f32::INFINITY));
        let (w, h) = clamp_size(&c, 250.0, 10.0, 0.0, 0.0);
        assert_eq!((w, h), (180.0, 40.0), "非法组合按 max 优先；min-height 生效");
    }

    /// 叠放族负 margin 与主引擎 `locate::calculate_box_layout` 同源：
    /// 用于把选中态 3px 竖条从行内推到侧栏最左缘，正值不参与以免双重位移。
    #[test]
    fn stack_child_positions_applies_negative_margin_shift() {
        let mut stack = comp("FrameLayout");
        num(&mut stack, "padding-left", 10.0);
        let mut bar = comp("BoxLayout");
        num(&mut bar, "width", 3.0);
        num(&mut bar, "height", 19.0);
        num(&mut bar, "margin-left", -10.0);
        num(&mut bar, "margin-top", -3.0);
        stack.children.push(bar);
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);
        let placed = stack_child_positions(&stack, 0.0, 100.0, 200.0, 33.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (0.0, 97.0));
        assert_eq!((placed[0].2, placed[0].3), (3.0, 19.0));
    }
}
