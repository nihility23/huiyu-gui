#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::shape::Shape;

    /// 定宽渲染器：每个字符恒 8.0 逻辑像素（与字号无关），让换行/省略号断言完全确定。
    struct FixedRender;
    impl Render for FixedRender {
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
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// `Elide::from_str` 覆盖四档、大小写不敏感、不识别落 None。
    #[test]
    fn elide_from_str() {
        assert_eq!(Elide::from_dsl("start"), Elide::Start);
        assert_eq!(Elide::from_dsl("  MIDDLE "), Elide::Middle);
        assert_eq!(Elide::from_dsl("End"), Elide::End);
        assert_eq!(Elide::from_dsl("whatever"), Elide::None);
        assert_eq!(Elide::from_dsl(""), Elide::None);
        assert!(!Elide::None.is_active());
        assert!(Elide::End.is_active());
    }

    /// 宽度足以容纳全部内容：原样返回、绝不加省略号（零回归保证）。
    #[test]
    fn no_truncation_when_fits() {
        let r = FixedRender;
        // 每字 8px，max_w=80 → 每行 10 字。"abc"（3 字）单行放得下。
        let lines = wrap_and_elide(&r, "abc", 14.0, 80.0, Some(1), Elide::End);
        assert_eq!(lines, vec!["abc".to_string()], "放得下不得加省略号");
    }

    /// 单行尾部省略：末行按 End 语义加 `…` 且不超宽。
    #[test]
    fn single_line_elide_end() {
        let r = FixedRender;
        // max_w=40 → 容纳 5 字。文本 8 字需截断，留 4 字 + …（4+1=5 字宽=40）。
        let lines = wrap_and_elide(&r, "abcdefgh", 14.0, 40.0, Some(1), Elide::End);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "abcd\u{2026}");
        assert!(r.get_text_width(&lines[0], 14.0) <= 40.0 + 1e-3);
    }

    /// 单行头部省略：Start 语义保尾、前加 `…`。
    #[test]
    fn single_line_elide_start() {
        let r = FixedRender;
        let lines = wrap_and_elide(&r, "abcdefgh", 14.0, 40.0, Some(1), Elide::Start);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "\u{2026}efgh");
    }

    /// 单行中间省略：Middle 语义首尾各留、中间 `…`。
    #[test]
    fn single_line_elide_middle() {
        let r = FixedRender;
        // max_w=40，ellipsis=8，剩 32/2=16 → 头 2 字、尾 2 字。
        let lines = wrap_and_elide(&r, "abcdefgh", 14.0, 40.0, Some(1), Elide::Middle);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "ab\u{2026}gh");
    }

    /// `max-lines` 多行截断 + 省略号：行数被砍时末行按 End 语义标注（内容在下方被裁）。
    #[test]
    fn max_lines_multiline_truncate_end() {
        let r = FixedRender;
        // 16 字 / 每行 5 字 → 4 行；max_lines=2 → 截到 2 行；第 2 行 "fghij" 满 5 字宽=40，
        // 但仍有第 3、4 行内容被裁 → 末行按 End 加省略号。
        let lines = wrap_and_elide(&r, "abcdefghijklmnop", 14.0, 40.0, Some(2), Elide::End);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "abcde");
        assert!(lines[1].ends_with('\u{2026}'), "被裁行应带省略号: {:?}", lines[1]);
    }

    /// `Elide::None` + `max_lines`：只做行数硬截断，不加省略号。
    #[test]
    fn max_lines_without_elide_hard_cuts() {
        let r = FixedRender;
        let lines = wrap_and_elide(&r, "abcdefghijklmnop", 14.0, 40.0, Some(2), Elide::None);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "abcde");
        assert_eq!(lines[1], "fghij");
    }

    /// `max_lines=0` / `None` 均视为不限行数（与组件字段口径一致）。
    #[test]
    fn zero_max_lines_means_unlimited() {
        let r = FixedRender;
        let a = wrap_and_elide(&r, "abcdefghijklmnop", 14.0, 40.0, Some(0), Elide::None);
        let b = wrap_and_elide(&r, "abcdefghijklmnop", 14.0, 40.0, None, Elide::None);
        assert_eq!(a.len(), 4);
        assert_eq!(a, b);
    }

    /// 显式换行 `\n` 保留其分行语义（与 render_multiline 同源），各段独立软换行。
    #[test]
    fn explicit_newline_preserved() {
        let r = FixedRender;
        // "ab" 一行、"cd" 一行：\n 强制断行，两段各不超宽。
        let lines = wrap_and_elide(&r, "ab\ncd", 14.0, 80.0, None, Elide::None);
        assert_eq!(lines, vec!["ab".to_string(), "cd".to_string()]);
    }

    /// M35 · RTL：省略号始终作用于**逻辑串**，方向反转是渲染器（cosmic-text bidi）的职责，
    /// 本模块不感知方向。钉住这一点，防止有人为了「RTL 省略号在左边」而在这里翻字符串——
    /// 逻辑串一旦被翻转，LTR/RTL 都会错（渲染器会再做一次 bidi）。
    #[test]
    fn elide_operates_on_logical_string_direction_agnostic() {
        let r = FixedRender;
        // 逻辑串 "abcdefgh" 的 end 省略：保留逻辑前段、省略号在逻辑末。
        // RTL 段落下渲染器按 bidi 反转，视觉左端即逻辑末——结果自然正确，无需本模块介入。
        let end = wrap_and_elide(&r, "abcdefgh", 14.0, 40.0, Some(1), Elide::End);
        assert_eq!(end[0], "abcd\u{2026}");
        let start = wrap_and_elide(&r, "abcdefgh", 14.0, 40.0, Some(1), Elide::Start);
        assert_eq!(start[0], "\u{2026}efgh");
    }

    /// 中英混排 + CJK 标点：逐字累加宽度使宽字符（全角）自然占位、不误并字（此 mock 定宽，
    /// 主要验证按 `chars()` 计（CodePoint 级）而非字节级，CJK 不被拆断）。
    #[test]
    fn cjk_counts_as_codepoints_not_bytes() {
        let r = FixedRender;
        // 3 个汉字（每字 1 char → 8px），max_w=24 → 每行 3 字；6 字 → 2 行。
        let lines = wrap_and_elide(&r, "你好吗今天好", 14.0, 24.0, None, Elide::None);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "你好吗");
        assert_eq!(lines[1], "今天好");
    }
}
