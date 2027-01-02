#[cfg(test)]
mod color_token_and_mix_tests {
    use super::*;

    #[test]
    fn parse_color_expands_style_tokens_and_color_mix() {
        let prev = crate::ui::style_sheet::style_tokens();
        let mut tokens = huiyu_gui_ui::tree::style::StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        crate::ui::style_sheet::set_style_tokens(tokens);

        assert_eq!(parse_color("var(--primary)"), Some(Color::rgb(0x40, 0x9E, 0xFF)));
        assert_eq!(parse_color("var(--missing)"), None);
        // color-mix(in srgb, var(--primary) 30%, transparent) ⇒ 主色 + 30% alpha
        let mixed = parse_color("color-mix(in srgb, var(--primary) 30%, transparent)").unwrap();
        assert_eq!((mixed.red, mixed.green, mixed.blue), (0x40, 0x9E, 0xFF));
        assert_eq!(mixed.alpha, 77); // 0.30 * 255 ≈ 76.5
        // 双色等权混合
        let half = parse_color("color-mix(in srgb, #ff0000, #0000ff)").unwrap();
        assert_eq!((half.red, half.green, half.blue, half.alpha), (128, 0, 128, 255));
        // 顶层逗号切分不得被 var()/rgb() 内部逗号干扰
        assert!(parse_color("color-mix(in srgb, rgb(255,0,0) 25%, transparent)").is_some());
        assert_eq!(parse_color("color-mix(in lab, #ff0000, #0000ff)"), None);
        crate::ui::style_sheet::set_style_tokens(prev);
    }
}
