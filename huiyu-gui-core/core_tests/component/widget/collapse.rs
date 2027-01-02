#[cfg(test)]
mod tests {
    use super::*;

    /// 三个等长内容面板、头高 40（默认）的样本：all-collapsed 总高 = 3 × 40 = 120。
    fn sample(mode: CollapseMode) -> Collapse {
        let mut c = Collapse::new(0.0, 0.0, 300.0, 120.0);
        c.set_mode(mode);
        c.items = vec![
            CollapseItem::new("P1", "line1"),
            CollapseItem::new("P2", "line2"),
            CollapseItem::new("P3", "line3"),
        ];
        c
    }

    fn expanded_count(c: &Collapse) -> usize {
        c.items.iter().filter(|i| i.is_expanded).count()
    }

    /// `total_height` 必须与布局侧估算（locate / ScrollView 自然高度）算出同一个值：
    /// 头高 × 项数 + 展开内容（行数 × 行高 + 上下内边距）。两者口径一旦分叉，
    /// 外边框就会落在最后一个面板头内部（末条分割线跑到框外）。
    #[test]
    fn total_height_matches_header_plus_expanded_content() {
        let mut c = sample(CollapseMode::Multiple);
        assert_eq!(c.total_height(), 120.0, "全收起 = 3 × 40");
        c.items[0].is_expanded = true;
        // 1 行内容：22 × 1 + 16 × 2 = 54
        assert_eq!(c.total_height(), 174.0);
        c.items[1].is_expanded = true;
        assert_eq!(c.total_height(), 228.0);
    }

    /// 多开模式：多个面板可同时展开。
    #[test]
    fn multiple_mode_allows_several_panels_expanded() {
        let mut c = sample(CollapseMode::Multiple);
        c.toggle(0);
        c.toggle(1);
        assert_eq!(expanded_count(&c), 2);
        c.toggle(0);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[1].is_expanded);
    }

    /// 手风琴模式：展开任一面板都会先收起其它面板；再点已展开项则整体收起（不会自动跳到别人）。
    #[test]
    fn accordion_mode_keeps_at_most_one_panel_expanded() {
        let mut c = sample(CollapseMode::Accordion);
        c.toggle(1);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[1].is_expanded);
        c.toggle(2);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[2].is_expanded, "新点击项展开，旧项收起");
        assert!(!c.items[1].is_expanded);
        c.toggle(2);
        assert_eq!(expanded_count(&c), 0, "点击已展开项 → 全部收起");
    }

    /// 从多开切到手风琴：立即收敛为最多一个展开（保留声明顺序上的第一个展开项）。
    #[test]
    fn switching_to_accordion_collapses_extra_panels() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        assert_eq!(expanded_count(&c), 3);
        c.set_attr("mode", "accordion");
        assert_eq!(c.mode, CollapseMode::Accordion);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[0].is_expanded);
        // 切回多开：既有状态不再被强行收敛
        c.set_attr("mode", "multiple");
        c.expand_all();
        assert_eq!(expanded_count(&c), 3);
    }

    /// `mode` 由 `{{}}` 绑定运行时下发（`mode: {{collapseMode}}`），大小写/空白均容忍。
    #[test]
    fn set_attr_routes_mode_and_content_geometry() {
        let mut c = sample(CollapseMode::Multiple);
        c.set_attr("mode", " ACCORDION ");
        assert_eq!(c.mode, CollapseMode::Accordion);
        c.set_attr("mode", "single");
        assert_eq!(c.mode, CollapseMode::Accordion);
        c.set_attr("header-height", "50px");
        assert_eq!(c.header_height, 50.0);
        c.set_attr("content-line-height", "24");
        assert_eq!(c.content_line_height, 24.0);
        c.set_attr("content-padding", "8");
        assert_eq!(c.content_padding, 8.0);
        assert_eq!(c.total_height(), 3.0 * 50.0, "几何改动即时反映到总高");
        // 未识别属性回落到公共几何兜底
        c.set_attr("width", "320");
        assert_eq!(c.width, 320.0);
    }

    #[test]
    fn geometry_setters_never_collapse_to_zero() {
        let mut c = sample(CollapseMode::Multiple);
        c.set_header_height(0.0);
        assert_eq!(c.header_height, 1.0);
        c.set_content_line_height(0.0);
        assert_eq!(c.content_line_height, 1.0);
        c.set_content_padding(-8.0);
        assert_eq!(c.content_padding, 0.0);
    }

    /// 面板头命中按「头高 + 展开内容」累加，和渲染同源：全收起时三格等分。
    #[test]
    fn hit_test_header_follows_collapsed_layout() {
        let c = sample(CollapseMode::Multiple);
        assert_eq!(c.hit_test_header(100.0, 10.0), Some(0));
        assert_eq!(c.hit_test_header(100.0, 50.0), Some(1));
        assert_eq!(c.hit_test_header(100.0, 100.0), Some(2));
        assert_eq!(c.hit_test_header(100.0, 130.0), None, "超出总高不命中");
    }

    /// 11 处配色必须两条通道同口径：DSL 静态写法经 `create_widget` 工厂臂落字段，
    /// `{{}}` 绑定与设计器实时编辑走 `Widget::set_attr`。少接一处就会出现
    /// 「常态能换色、鼠标一移上去跳回内置深色常量」，浅色主题面板尤其刺眼。
    #[test]
    fn dsl_color_attrs_reach_fields_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Collapse {
            mode: accordion
            background-color: #ffffff
            header-color: #f0f0f0
            header-text-color: #303030
            header-hover-color: #00ff00
            header-hover-text-color: #0000ff
            header-disabled-color: #ff00ff
            header-disabled-text-color: #808080
            content-color: #eeeeee
            text-color: #606060
            border-color: #d0d0d0
            arrow-color: #a0a0a0
            CollapseItem { title: "T1" content: "c1" disabled: true }
        }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Collapse 应创建成功");

        {
            let guard = ptr.lock().unwrap();
            let c = guard.as_any().downcast_ref::<Collapse>().expect("应为 Collapse");
            assert_eq!(c.mode, CollapseMode::Accordion);
            assert_eq!(c.bg_color, Color::rgb(255, 255, 255));
            assert_eq!(c.header_bg_color, Color::rgb(240, 240, 240));
            assert_eq!(c.header_text_color, Color::rgb(48, 48, 48));
            assert_eq!(c.header_hover_bg_color, Color::rgb(0, 255, 0));
            assert_eq!(c.header_hover_text_color, Color::rgb(0, 0, 255));
            assert_eq!(c.header_disabled_bg_color, Color::rgb(255, 0, 255));
            assert_eq!(c.header_disabled_text_color, Color::rgb(128, 128, 128));
            assert_eq!(c.content_bg_color, Color::rgb(238, 238, 238));
            assert_eq!(c.content_text_color, Color::rgb(96, 96, 96));
            assert_eq!(c.border_color, Color::rgb(208, 208, 208));
            assert_eq!(c.arrow_color, Color::rgb(160, 160, 160));
            assert_eq!(c.items.len(), 1);
            assert!(c.items[0].disabled, "子节点 disabled 应透传");
        }

        // 运行期下发（绑定 / 实时编辑）与工厂臂同一份字段，两态色不可漏。
        let mut guard = ptr.lock().unwrap();
        guard.set_attr("header-hover-color", "#ffcc00");
        guard.set_attr("header-hover-text-color", "#112233");
        guard.set_attr("header-disabled-color", "#001122");
        guard.set_attr("header-disabled-text-color", "#334455");
        let c = guard.as_any().downcast_ref::<Collapse>().unwrap();
        assert_eq!(c.header_hover_bg_color, Color::rgb(255, 204, 0));
        assert_eq!(c.header_hover_text_color, Color::rgb(17, 34, 51));
        assert_eq!(c.header_disabled_bg_color, Color::rgb(0, 17, 34));
        assert_eq!(c.header_disabled_text_color, Color::rgb(51, 68, 85));
    }

    /// 展开态没有任何 `{{}}` 通道（`items` 是 `Vec<CollapseItem>`，绑定宏的
    /// 类型白名单不认），整树重建必须由运行期态钩子搬运，否则点开的面板会被
    /// 任何一次属性变更（改标题、resize）全部收回。
    #[test]
    fn expanded_state_survives_snapshot_restore_roundtrip() {
        let mut c = sample(CollapseMode::Multiple);
        assert!(c.runtime_state_snapshot(&[]).is_none(), "全收起 = DSL 初值，不交载荷");
        c.toggle(0);
        c.toggle(2);
        let st = c.runtime_state_snapshot(&[]).expect("有展开项应交出载荷");
        let mut fresh = sample(CollapseMode::Multiple);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 2);
        assert!(fresh.items[0].is_expanded && fresh.items[2].is_expanded);
        assert!(!fresh.items[1].is_expanded, "未展开项不应被顺带拉开");
    }

    /// 面板数变化（热重载增删面板）时取交集钳制，多余项直接丢弃不越界。
    #[test]
    fn restore_truncates_to_new_panel_count() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        let st = c.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = sample(CollapseMode::Multiple);
        fresh.items.truncate(1);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 1, "只搬到新面板数为止");
        assert!(fresh.items[0].is_expanded);
    }

    /// 旧快照取自多开模式、重建后 DSL 改成手风琴：回注须收敛为最多一项，
    /// 否则整组面板会同时拉开，与 `set_mode` 的口径分叉。
    #[test]
    fn restore_converges_multi_payload_into_accordion() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        let st = c.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = sample(CollapseMode::Accordion);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 1);
        assert!(fresh.items[0].is_expanded, "保留声明顺序上的第一项");
    }
}
