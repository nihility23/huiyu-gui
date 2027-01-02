#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::label::BgSource;
    use crate::component::widget::widget_trait::Widget;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::font::FontWeight;

    fn sample() -> CheckBox {
        CheckBox::with_size(10.0, 20.0, 120.0, 32.0, "选项 A")
    }

    /// 勾选 / 取消勾选只切 checked：文字样式与颜色字段原样保留（外观与勾选态无关）。
    #[test]
    fn toggle_keeps_text_style_untouched() {
        let mut cb = sample();
        cb.font_size = 15.0;
        cb.font_family = "SimSun".to_string();
        cb.font_weight = "medium".to_string();
        cb.color = Some("#1f2329".to_string());

        cb.toggle();
        assert!(cb.checked);
        assert_eq!(cb.font_size, 15.0);
        assert_eq!(cb.font_family, "SimSun");
        assert_eq!(cb.font_weight, "medium");
        assert_eq!(cb.color.as_deref(), Some("#1f2329"));

        cb.toggle();
        assert!(!cb.checked);
        assert_eq!(cb.font_size, 15.0);
        assert_eq!(cb.font_weight, "medium");
        assert_eq!(cb.color.as_deref(), Some("#1f2329"));
    }

    /// 文本样式属性运行期可配（绑定重放走 set_attr），且不触碰勾选态。
    #[test]
    fn set_attr_binds_text_style() {
        let mut cb = sample();
        cb.set_attr("font-weight", "bold");
        cb.set_attr("font-size", "18px");
        cb.set_attr("font-family", "SimSun");
        cb.set_attr("color", "#f56c6c");

        assert_eq!(cb.font_weight, "bold");
        assert_eq!(cb.font_size, 18.0);
        assert_eq!(cb.font_family, "SimSun");
        assert_eq!(cb.color.as_deref(), Some("#f56c6c"));
        assert!(!cb.checked, "改样式不应影响勾选态");
    }

    /// 字重只由 font-weight 决定：勾选 / 取消勾选都不改变它。
    #[test]
    fn resolved_weight_ignores_checked() {
        let mut cb = sample();
        assert_eq!(cb.resolved_weight(), FontWeight::Normal);
        cb.set_attr("font-weight", "bold");
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);
        cb.toggle();
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);
        cb.toggle();
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);

        // 未声明 font-weight 时勾选也不会被改成加粗
        let mut plain = sample();
        plain.toggle();
        assert_eq!(plain.resolved_weight(), FontWeight::Normal);
    }

    /// 铺底色随继承来源变化：未注入时用主题 surface，注入纯色祖先时用该色。
    #[test]
    fn erase_bg_color_follows_inherited_source() {
        let mut cb = sample();
        assert_eq!(cb.erase_bg_color(), crate::theme::get_theme().surface_color);

        cb.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(1, 2, 3))));
        assert_eq!(cb.erase_bg_color(), Color::rgb(1, 2, 3));

        cb.set_inherited_bg(Some(BgSource::ThemeBackground));
        assert_eq!(cb.erase_bg_color(), crate::theme::get_theme().background_color);
    }
}
