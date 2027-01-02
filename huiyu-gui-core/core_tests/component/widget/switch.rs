#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    // Switch::new(0,0,60,32)：draw_w=40, draw_x=10, draw_h=16, draw_y=8
    fn sample() -> Switch {
        Switch::new(0.0, 0.0, 60.0, 32.0)
    }

    #[test]
    fn label_content_x_on_right_uses_capsule_right_edge() {
        let s = sample();
        // 右：draw_x(10) + draw_w(40) + gap(6) = 56
        assert_eq!(s.label_content_x(20.0, true, 6.0), 56.0);
    }

    #[test]
    fn label_content_x_on_left_anchors_before_capsule() {
        let s = sample();
        // 左：draw_x(10) - gap(6) - total(20) = -16
        assert_eq!(s.label_content_x(20.0, false, 6.0), -16.0);
    }

    #[test]
    fn set_attr_binds_text_and_colors_via_derive() {
        let mut s = sample();
        s.set_attr("active-text", "开");
        s.set_attr("inactive-text", "关");
        s.set_attr("text-color", "#ff0000");
        s.set_attr("inactive-color", "#00ff00");
        assert_eq!(s.active_text.as_deref(), Some("开"));
        assert_eq!(s.inactive_text.as_deref(), Some("关"));
        assert!(s.text_color.is_some(), "text-color 应被派生宏解析");
        assert!(s.inactive_color.is_some(), "inactive-color 应被派生宏解析");
    }

    #[test]
    fn set_attr_routes_image_to_loading_setter() {
        let mut s = sample();
        s.set_attr("active-image", "__missing__.png");
        // 路径被存储（解码失败为 None 无碍），且不走派生宏
        assert_eq!(s.active_image.as_deref(), Some("__missing__.png"));
    }

    #[test]
    fn has_external_label_tracks_text_and_image() {
        let mut s = sample();
        assert!(!s.has_external_label(), "无标签时不应触发全量渲染");
        s.set_attr("active-text", "开");
        assert!(s.has_external_label(), "配置外部文字后应判定为有外部标签");
    }

    /// 内联几何：文字可用宽与完整容纳所需胶囊宽互逆（共用同一套呼吸间距）。
    #[test]
    fn inline_avail_and_needed_width_are_inverse() {
        // 胶囊高 24 → 滑块直径 20；avail = 60 - 20 - 2 - 16 = 22
        assert_eq!(Switch::inline_text_avail(60.0, 20.0), 22.0);
        // 反推：22 宽文字所需胶囊宽恰为 60
        assert_eq!(Switch::inline_needed_width(22.0, 20.0), 60.0);
        // 胶囊被滑块占满时不为负
        assert_eq!(Switch::inline_text_avail(20.0, 20.0), 0.0);
    }

    /// 内联模式：胶囊高取布局盒高（只兜「字号 + 呼吸」下限），不再取 `height / 2`。
    #[test]
    fn inline_capsule_height_uses_box_with_font_floor() {
        let mut s = sample(); // 60x32
        assert_eq!(s.inline_capsule_height(), 32.0);
        s.font_size = 20.0;
        // 盒高 32 仍容得下 20px 字（20 + 8 < 32）
        assert_eq!(s.inline_capsule_height(), 32.0);
        s.font_size = 30.0;
        // 字号过大时抬高到 30 + 8，避免文字压出胶囊
        assert_eq!(s.inline_capsule_height(), 38.0);
    }

    /// 内联文字始终落在滑块对侧：开态贴左内缘，关态右对齐贴右内缘。
    #[test]
    fn inline_text_x_sits_opposite_the_knob() {
        let mut s = sample();
        s.inline_text = true;
        s.checked = true;
        // 开态：100 + INLINE_PAD(8)
        assert_eq!(s.inline_text_x(100.0, 200.0, 50.0), 108.0);
        s.checked = false;
        // 关态：100 + 200 - 8 - 50
        assert_eq!(s.inline_text_x(100.0, 200.0, 50.0), 242.0);
    }

    /// 内联文字画在胶囊内部，不属于「外部标签」——切换时无需强制全量重绘（无残影来源）。
    #[test]
    fn inline_text_is_not_an_external_label() {
        let mut s = sample();
        s.set_attr("active-text", "开");
        s.set_attr("inline-text", "true");
        assert!(!s.has_external_label(), "内联文字不应按外部标签触发全量渲染");
        s.set_attr("inactive-image", "__missing__.png");
        assert!(s.has_external_label(), "图片仍画在胶囊外，须触发全量渲染");
    }

    /// 运行期绑定：`inline-text` / `inline-prompt` 别名与 `font-size` 均由派生宏接住。
    #[test]
    fn set_attr_binds_inline_text_and_font_size() {
        let mut s = sample();
        s.set_attr("inline-text", "true");
        assert!(s.inline_text, "inline-text 应写入字段");
        s.set_attr("inline-text", "false");
        assert!(!s.inline_text, "写 false 应回到外部标签排布");
        s.set_attr("inline-prompt", "true");
        assert!(s.inline_text, "inline-prompt 别名应等价");
        s.set_attr("font-size", "18px");
        assert_eq!(s.font_size, 18.0, "font-size 应可运行期绑定");
    }

    /// `create_widget` 工厂臂应消费 `inline-text` / `font-size`，并按 `width` 形态决定自适应开关。
    #[test]
    fn dsl_inline_text_and_wrap_content_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |dsl: &str| {
            let comps = parse_layout(dsl);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Switch 应创建成功")
        };

        let fixed = build(r#"Switch { width: 160px height: 32px inline-text: true font-size: 16px
            checked: true active-text: "完整展示多个内容" inactive-text: "否" }"#);
        {
            let mut guard = fixed.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Switch>().expect("应为 Switch");
            assert!(s.inline_text, "inline-text 应落到字段");
            assert_eq!(s.font_size, 16.0, "font-size 应被工厂臂读取");
            assert_eq!(s.active_text.as_deref(), Some("完整展示多个内容"));
            assert_eq!(s.inactive_text.as_deref(), Some("否"));
            assert!(!s.auto_width, "写了固定 px 宽应走截断而非撑开");
        }

        let auto = build(r#"Switch { width: wrap_content height: wrap_content inline-prompt: true
            active-text: "完整展示多个内容" }"#);
        let mut guard = auto.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Switch>().expect("应为 Switch");
        assert!(s.inline_text, "inline-prompt 别名应等价落到字段");
        assert!(s.auto_width, "width 写 wrap_content 应启用按实测字宽撑开");
    }
}
