/// **日历选择器的清除能力（`clearable`）**：opt-in、只在收起态且有值时给入口，
/// 命中判定不看悬停（触屏也要能清），清除只清值不动浏览年月，
/// 且必须走新的 `Clear` 动作码而非沿用 `Close` 的「有选中值才派发 @change」口径。
#[cfg(test)]
mod tests {
    use super::*;

    const DP_X: f32 = 10.0;
    const DP_Y: f32 = 40.0;
    const DP_W: f32 = 200.0;
    const DP_H: f32 = 36.0;
    /// × 的几何中心（与 `clear_rect` 同源：右缘内缩 8、边长 16、垂直居中）
    const CLEAR_CX: f32 = DP_X + DP_W - 16.0 - 8.0 + 8.0;
    const CLEAR_CY: f32 = DP_Y + (DP_H - 16.0) / 2.0 + 8.0;

    /// 已选中 2026-09-29 的单选选择器
    fn picker() -> DatePicker {
        let mut dp = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        dp.year = 2026;
        dp.month = 9;
        dp.selected_day = Some(29);
        dp.view_year = 2026;
        dp.view_month = 9;
        dp.display_text = "2026-09-29".to_string();
        dp
    }

    /// 默认关闭：点 × 位置应仍走「展开面板」的原路径，老项目零行为变化。
    #[test]
    fn clearable_off_keeps_legacy_expand_on_click() {
        let mut dp = picker();
        assert!(!dp.clearable, "clearable 应为 opt-in");
        assert!(!dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));
        let action = dp.handle_click(CLEAR_CX, CLEAR_CY, 1);
        assert!(matches!(action, DatePickerClickAction::Open(_)), "未开启清除时该点应仍展开面板");
        assert_eq!(dp.selected_day, Some(29), "不应误清");
    }

    /// 有值才有清除入口；面板展开时也不给（输入框区域的点击专心用于收起面板）。
    #[test]
    fn clear_entry_requires_value_and_collapsed_panel() {
        let mut dp = picker();
        dp.clearable = true;
        assert!(dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));

        dp.clear();
        assert!(!dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY), "空值时不应有清除入口");

        let mut dp2 = picker();
        dp2.clearable = true;
        dp2.is_expanded = true;
        assert!(!dp2.is_clear_button_clicked(CLEAR_CX, CLEAR_CY), "展开态不应有清除入口");
    }

    /// 命中区与绘制区同源：矩形两对角点命中，左移到日期文本区不命中。
    #[test]
    fn clear_hit_matches_draw_rect() {
        let mut dp = picker();
        dp.clearable = true;
        // clear_rect = [186,202] × [50,66]（右缘内缩 8、边长 16、在 36px 框内垂直居中）
        assert!(dp.is_clear_button_clicked(DP_X + DP_W - 24.0, DP_Y + 10.0), "左上角应命中");
        assert!(dp.is_clear_button_clicked(DP_X + DP_W - 8.0, DP_Y + 26.0), "右下角应命中");
        assert!(!dp.is_clear_button_clicked(DP_X + DP_W - 40.0, CLEAR_CY), "日期文本区不应命中");
    }

    /// `Clear` 动作码：单选清干净且不动浏览年月；范围模式连起止一并清。
    #[test]
    fn clear_action_empties_value_but_keeps_viewed_month() {
        let mut dp = picker();
        dp.clearable = true;
        dp.view_year = 2031;
        dp.view_month = 3;
        let action = dp.handle_click(CLEAR_CX, CLEAR_CY, 7);
        assert!(matches!(action, DatePickerClickAction::Clear), "命中 × 应返回 Clear而非展开/收起");
        assert_eq!(dp.selected_day, None);
        assert!(dp.display_text.is_empty());
        assert!(!dp.is_expanded, "清除不应顺带展开面板");
        assert_eq!((dp.view_year, dp.view_month), (2031, 3), "清除只清值，不动浏览年月");

        let mut rp = picker();
        rp.range = true;
        rp.clearable = true;
        rp.selected_day = None;
        rp.range_start = Some((2026, 9, 1));
        rp.range_end = Some((2026, 9, 9));
        rp.display_text = "2026-09-01 ~ 2026-09-09".to_string();
        assert!(rp.has_value());
        rp.clear();
        assert!(rp.range_start.is_none() && rp.range_end.is_none(), "范围模式应起止一并清空");
        assert!(!rp.has_value());
    }

    /// 只点了开始日期的半成品状态也算有值：否则既没清除入口、又只能展开面板才能重置。
    #[test]
    fn half_range_start_alone_is_clearable() {
        let mut dp = picker();
        dp.range = true;
        dp.clearable = true;
        dp.selected_day = None;
        dp.display_text.clear();
        dp.range_start = Some((2026, 9, 1));
        assert!(dp.has_value());
        assert!(dp.is_clear_button_clicked(CLEAR_CX, CLEAR_CY));
    }

    /// DSL 静态写法经工厂臂落字段，`{{}}` 绑定与设计器实时编辑走 `Widget::set_attr`，两通道同口径。
    #[test]
    fn dsl_clearable_reaches_field_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"DatePicker { clearable: true width: 200px height: 36px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        assert!(
            ptr.lock().unwrap().as_any().downcast_ref::<DatePicker>().unwrap().clearable,
            "`clearable: true` 应经工厂臂落字段"
        );

        // 未写 clearable 的老项目仍应保持关闭
        let plain = parse_layout(r#"DatePicker { width: 200px height: 36px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        assert!(!pptr.lock().unwrap().as_any().downcast_ref::<DatePicker>().unwrap().clearable);

        // 运行期通道：派生宏按 bool 字段自动映射，无需手写分支
        let mut guard = pptr.lock().unwrap();
        guard.set_attr("clearable", "true");
        assert!(guard.as_any().downcast_ref::<DatePicker>().unwrap().clearable, "set_attr 应能开启清除能力");
        guard.set_attr("clearable", "false");
        assert!(!guard.as_any().downcast_ref::<DatePicker>().unwrap().clearable);
    }

    ///  顺手核销：右侧图标两属性此前只有字段与渲染、工厂臂没读 ⇒ `.ui` 里的静态写法全不生效。
    /// 静态（工厂）与运行期（绑定宏 `set_attr`）两条通道都要能把值送到字段上。
    #[test]
    fn dsl_icon_and_icon_size_reach_field_via_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"DatePicker { icon: "assets/image/date.png" icon-size: 20px width: 200px height: 36px }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        let guard = ptr.lock().unwrap();
        let dp = guard.as_any().downcast_ref::<DatePicker>().unwrap();
        assert_eq!(dp.icon, "assets/image/date.png", "`icon: \"…\"` 应经工厂臂落字段");
        assert_eq!(dp.icon_size, 20.0, "`icon-size: 20px` 应经工厂臂落字段（单位折算后）");
        drop(guard);

        // 未写图标时保持内置 emoji 与默认边长（老项目零行为变化）
        let plain = parse_layout(r#"DatePicker { width: 200px height: 36px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("DatePicker 应创建成功");
        let pguard = pptr.lock().unwrap();
        let pdf = pguard.as_any().downcast_ref::<DatePicker>().unwrap();
        assert!(pdf.icon.is_empty(), "未写 icon 应为空串（画内置 📅）");
        assert_eq!(pdf.icon_size, 14.0, "未写 icon-size 应仍用默认 14");
    }

    /// 选中值是整族最干净的硬缺口（`year`/`month`/`selected_day`/`display_text`
    /// 全为 `#[bind(skip)]`，而工厂只按字面读静态 `year`/`month`/`day`）—— 选完日期后
    /// 任何属性变更引发整树重建，输入框就会清空、浏览月弹回今天。
    #[test]
    fn selected_date_survives_snapshot_restore_roundtrip() {
        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        assert!(fresh.runtime_state_snapshot(&[]).is_none(), "未选值 = DSL 初值，不交载荷");

        let dp = picker();
        let st = dp.runtime_state_snapshot(&[]).expect("已选值应交出载荷");
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.selected_day, Some(29));
        assert_eq!((fresh.year, fresh.month), (2026, 9));
        assert_eq!((fresh.view_year, fresh.view_month), (2026, 9), "浏览月不得弹回今天");
        assert_eq!(fresh.display_text, "2026-09-29");
    }

    /// 范围模式的起止与右面板浏览位一起搬：两处都是绑定宏不认的元组/独立字段，同样无通道。
    #[test]
    fn range_endpoints_and_second_panel_view_are_carried() {
        let mut dp = picker();
        dp.range = true;
        dp.selected_day = None;
        dp.range_start = Some((2026, 9, 1));
        dp.range_end = Some((2026, 9, 9));
        dp.view2_year = 2026;
        dp.view2_month = 10;
        dp.display_text = "2026-09-01 ~ 2026-09-09".to_string();
        let st = dp.runtime_state_snapshot(&[]).expect("有起止值应交出载荷");

        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        fresh.range = true;
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.range_start, Some((2026, 9, 1)));
        assert_eq!(fresh.range_end, Some((2026, 9, 9)));
        assert_eq!((fresh.view2_year, fresh.view2_month), (2026, 10));
    }

    /// `is_expanded` 故意不回注：面板是 Overlay，旧面板矩形与单元格命中信息
    /// 已随旧实例销毁，只把标志置上会画出一个「看得见但点不动」的面板。
    #[test]
    fn expanded_flag_is_deliberately_not_restored() {
        let mut dp = picker();
        dp.is_expanded = true;
        let st = dp.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = DatePicker::new(DP_X, DP_Y, DP_W, DP_H);
        fresh.restore_runtime_state(st);
        assert!(!fresh.is_expanded, "重建后应回到收起态");
        assert_eq!(fresh.display_text, "2026-09-29", "而选中值照常复位");
    }
}
