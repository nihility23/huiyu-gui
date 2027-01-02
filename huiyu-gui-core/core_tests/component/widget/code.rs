#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m41_code_rebuild_preserves_editing_and_respects_all_text_aliases() {
        let mut old = Code::new(0.0, 0.0, 300.0, 40.0);
        old.set_text("第一行\n第二行\nthird\nfourth");
        old.cursor_line = 2;
        old.cursor_col = 4;
        old.sel_start = Some((0, 1));
        old.sel_end = Some((2, 4));
        old.collapsed.insert(0);
        old.is_focused = true;
        old.scroll_y = 10.0;
        let mut fresh = Code::new(0.0, 0.0, 300.0, 40.0);
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert_eq!(fresh.text, old.text);
        assert_eq!((fresh.cursor_line, fresh.cursor_col, fresh.current_line), (2, 4, 2));
        assert_eq!((fresh.sel_start, fresh.sel_end), (old.sel_start, old.sel_end));
        assert!(fresh.collapsed.contains(&0) && fresh.is_focused);
        assert_eq!(fresh.scroll_y, 10.0);
        for attr in ["text", "value", "code"] {
            fresh.set_attr(attr, "新");
            fresh.restore_runtime_state(old.runtime_state_snapshot(&[attr.into()]).unwrap());
            assert_eq!(fresh.text, "新");
            assert_eq!((fresh.cursor_line, fresh.cursor_col), (0, 1));
            assert_eq!(fresh.sel_end, Some((0, 1)));
            assert_eq!(fresh.scroll_y, 0.0);
        }
    }

    #[test]
    fn sql_comments_are_tokenized_as_comment() {
        assert_eq!(CodeLang::from_dsl("sql"), CodeLang::Sql);
        assert_eq!(CodeLang::Sql.key(), "sql");

        let toks = tokenize("-- 新建查询", CodeLang::Sql);
        assert_eq!(toks, vec![("-- 新建查询".to_string(), TokenKind::Comment)]);

        let toks = tokenize("  -- 注释;分号不切分", CodeLang::Sql);
        assert_eq!(toks[0].1, TokenKind::Plain);
        assert_eq!(toks[1], ("-- 注释;分号不切分".to_string(), TokenKind::Comment));

        let toks = tokenize("SELECT 1; -- 行内注释", CodeLang::Sql);
        assert!(toks.iter().any(|(t, k)| *k == TokenKind::Comment && t == "-- 行内注释"));
        assert!(toks.iter().any(|(t, k)| *k == TokenKind::Number && t == "1"));

        let toks = tokenize("SELECT 'a--b', 1 /* 块注释 */", CodeLang::Sql);
        assert!(toks.iter().any(|(t, k)| *k == TokenKind::String && t == "'a--b'"));
        assert!(toks.iter().any(|(t, k)| *k == TokenKind::Comment && t == "/* 块注释 */"));
        assert!(toks.iter().any(|(t, k)| t == "SELECT" && *k == TokenKind::Plain));
    }

    #[test]
    fn rust_keywords_and_types_colored() {
        let toks = tokenize("fn main() { let x: u32 = 42; }", CodeLang::Rust);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("fn"), Some(TokenKind::Keyword));
        assert_eq!(find("let"), Some(TokenKind::Keyword));
        assert_eq!(find("u32"), Some(TokenKind::Type));
        assert_eq!(find("42"), Some(TokenKind::Number));
        assert_eq!(find("main"), Some(TokenKind::Func));
    }

    #[test]
    fn comment_and_string_detection() {
        let toks = tokenize("// hello world", CodeLang::Rust);
        assert!(toks.iter().any(|(_, k)| *k == TokenKind::Comment));
        let toks2 = tokenize("let s = \"abc\";", CodeLang::Rust);
        assert!(toks2.iter().any(|(t, k)| *k == TokenKind::String && t.contains("abc")));
    }

    #[test]
    fn ui_property_and_tag() {
        let toks = tokenize("Button { text: \"ok\" width: 100px }", CodeLang::Ui);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("Button"), Some(TokenKind::Type));
        assert_eq!(find("text"), Some(TokenKind::Property));
        assert_eq!(find("width"), Some(TokenKind::Property));
    }

    #[test]
    fn plain_lang_no_highlight() {
        let toks = tokenize("anything 123 // x", CodeLang::Plain);
        assert!(toks.iter().all(|(_, k)| *k == TokenKind::Plain));
    }

    #[test]
    fn from_path_infers_by_extension() {
        assert_eq!(CodeLang::from_path("a/b/main.rs"), CodeLang::Rust);
        assert_eq!(CodeLang::from_path("C:\\proj\\layout.UI"), CodeLang::Ui);
        assert_eq!(CodeLang::from_path("Cargo.toml"), CodeLang::Toml);
        assert_eq!(CodeLang::from_path("README"), CodeLang::Plain);
        // 新增 json/c/cpp 语言由扩展名推断
        assert_eq!(CodeLang::from_path("data.json"), CodeLang::Json);
        assert_eq!(CodeLang::from_path("main.cpp"), CodeLang::CCpp);
        assert_eq!(CodeLang::from_path("util.h"), CodeLang::CCpp);
        // key() 与 DSL language 取值一致
        assert_eq!(CodeLang::from_path("x.rs").key(), "rust");
        assert_eq!(CodeLang::from_path("x.ui").key(), "ui");
        assert_eq!(CodeLang::from_path("x.json").key(), "json");
        assert_eq!(CodeLang::from_path("x.cpp").key(), "cpp");
    }

    // ====================  多语言 tokenize ====================

    #[test]
    fn json_tokenize_keys_values_literals() {
        // 键（字符串后紧跟冒号）= Property；值字符串 = String；true/false/null = Keyword；数字 = Number。
        let toks = tokenize(r#"{ "name": "x", "age": 3, "ok": true }"#, CodeLang::Json);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("\"name\""), Some(TokenKind::Property));
        assert_eq!(find("\"age\""), Some(TokenKind::Property));
        assert_eq!(find("\"x\""), Some(TokenKind::String));
        assert_eq!(find("true"), Some(TokenKind::Keyword));
        assert_eq!(find("3"), Some(TokenKind::Number));
    }

    #[test]
    fn ccpp_tokenize_keyword_type_func() {
        let toks = tokenize("int main() { return 0; }", CodeLang::CCpp);
        let find = |w: &str| toks.iter().find(|(t, _)| t == w).map(|(_, k)| *k);
        assert_eq!(find("int"), Some(TokenKind::Type));
        assert_eq!(find("main"), Some(TokenKind::Func));
        assert_eq!(find("return"), Some(TokenKind::Keyword));
        assert_eq!(find("0"), Some(TokenKind::Number));
        // 行注释（/）识别
        let cs = tokenize("// note", CodeLang::CCpp);
        assert!(cs.iter().any(|(_, k)| *k == TokenKind::Comment));
    }

    #[test]
    fn from_str_aliases_for_new_langs() {
        assert_eq!(CodeLang::from_dsl("json"), CodeLang::Json);
        assert_eq!(CodeLang::from_dsl("cpp"), CodeLang::CCpp);
        assert_eq!(CodeLang::from_dsl("C++"), CodeLang::CCpp);
        assert_eq!(CodeLang::from_dsl("hpp"), CodeLang::CCpp);
        assert_eq!(CodeLang::from_dsl("unknown"), CodeLang::Plain);
    }

    /// advice §85：未知 language 退化 plain 必须可诊断——`is_known_key` 要与 `from_str`
    /// 的别名表**完全同口径**：所有回退到 Plain 的已知值（plain 本身）判已知，真未知值判未知。
    /// 否则要么正确写法误报、要么错误写法漏报，统一诊断出口就失去意义。
    #[test]
    fn is_known_key_matches_from_str_alias_table() {
        for key in [
            "rust", "rs", "ui", "huiyu", "dsl", "toml", "cargo", "json", "c", "cpp", "cc",
            "cxx", "c++", "h", "hpp", "hh", "sql", "plain", "  C++  ", "JSON",
        ] {
            assert!(CodeLang::is_known_key(key), "已知别名 {key:?} 不得误报降级诊断");
        }
        for unknown in ["", "go", "python", "java", "unknown", "rustt", "jsoon"] {
            assert!(!CodeLang::is_known_key(unknown), "未知语言 {unknown:?} 必须被识别以发诊断");
            assert_eq!(CodeLang::from_dsl(unknown), CodeLang::Plain, "未知值语义仍回退 plain（零回归）");
        }
    }

    // ====================  smart Home / 折叠 / 换行 纯函数 ====================

    #[test]
    fn first_non_blank_col_counts_indent() {
        assert_eq!(first_non_blank_col("    x = 1"), 4);
        assert_eq!(first_non_blank_col("\t\ty"), 2);
        assert_eq!(first_non_blank_col("abc"), 0);
        // 整行空白 / 空行 → 0
        assert_eq!(first_non_blank_col("   "), 0);
        assert_eq!(first_non_blank_col(""), 0);
    }

    #[test]
    fn smart_home_moves_to_first_non_blank() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.readonly = false;
        code.text = "    fn a() {}".to_string();
        code.cursor_line = 0;
        code.cursor_col = 10;
        // 第一次 Home → 首个非空白列 4；第二次 → 0；第三次 → 4（循环）。
        assert!(code.move_cursor("Home"));
        assert_eq!(code.cursor_col, 4);
        assert!(code.move_cursor("Home"));
        assert_eq!(code.cursor_col, 0);
        assert!(code.move_cursor("Home"));
        assert_eq!(code.cursor_col, 4);
    }

    #[test]
    fn bracket_pair_matches_same_and_cross_line() {
        // 同行：锚点 '(' 在 (0,0)，配对 ')' 在 (0,2)。
        let bp = bracket_pair("(x)", 0, 0).unwrap();
        assert_eq!(bp, ((0, 0), (0, 2)));
        assert_eq!(match_bracket("(x)", 0, 0), Some((0, 2)));
        // 光标在右括号上：锚点 (0,2) 配对 (0,0)。
        assert_eq!(match_bracket("(x)", 0, 2), Some((0, 0)));
        // 光标紧邻括号右侧（col=1 落在 'x'）→ 回退左一格取 '('。
        assert_eq!(match_bracket("(x)", 0, 1), Some((0, 2)));
        // 跨行配对。
        assert_eq!(match_bracket("(\nx\n)", 0, 0), Some((2, 0)));
        // 不匹配的类型不成对。
        assert_eq!(match_bracket("[a)", 0, 0), None);
        // 光标不在括号上。
        assert_eq!(match_bracket("abc", 0, 1), None);
    }

    #[test]
    fn foldable_regions_only_multiline_blocks() {
        let lines = vec!["fn f() {".to_string(), "  body".to_string(), "}".to_string()];
        assert_eq!(foldable_regions(&lines), vec![(0, 2)]);
        // 单行花括号块不产折叠区（o<li 不成立）。
        let one = vec!["a {} b".to_string()];
        assert!(foldable_regions(&one).is_empty());
        // 字符串内的花括号被跳过。
        let s = vec!["let x = \"{".to_string(), "}\"".to_string()];
        assert!(foldable_regions(&s).is_empty());
    }

    #[test]
    fn visible_line_indices_hides_collapsed_body() {
        use std::collections::HashSet;
        let regions = vec![(0usize, 2usize)];
        let mut collapsed = HashSet::new();
        // 未折叠：全可见。
        assert_eq!(visible_line_indices(3, &collapsed, &regions), vec![0, 1, 2]);
        // 折叠锚点 0：隐藏 1..=2，仅留 0。
        collapsed.insert(0);
        assert_eq!(visible_line_indices(3, &collapsed, &regions), vec![0]);
    }

    #[test]
    fn wrap_row_count_ceil_semantics() {
        assert_eq!(wrap_row_count(10, 3), 4);
        assert_eq!(wrap_row_count(6, 3), 2);
        assert_eq!(wrap_row_count(0, 3), 1);
        // max_cols==0 视为不换行。
        assert_eq!(wrap_row_count(99, 0), 1);
    }

    // ====================  配色 set_attr 运行期路 ====================

    #[test]
    fn set_attr_parses_colors() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.set_attr("current-line-color", "#ff0000");
        assert_eq!(code.current_line_color, Color::rgb(255, 0, 0));
        code.set_attr("selection-color", "#0080ff");
        assert_eq!(code.selection_color, Color::rgb(0, 128, 255));
        // 非法色串保持原值不覆盖。
        let before = code.current_line_color;
        code.set_attr("current-line-color", "not-a-color");
        assert_eq!(code.current_line_color, before);
    }

    #[test]
    fn set_attr_runtime_paint_colors_and_tokens() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.set_attr("background-color", "#181818");
        code.set_attr("color", "#FAFAFA");
        code.set_attr("keyword-color", "#22D3EE");
        assert_eq!(code.bg, Color::rgb(0x18, 0x18, 0x18));
        assert_eq!(code.fg, Color::rgb(0xFA, 0xFA, 0xFA));
        assert_eq!(code.keyword_color, Color::rgb(0x22, 0xD3, 0xEE));

        crate::ui::style_sheet::set_style_tokens(
            [("surface".to_string(), "#FFFFFF".to_string())].into(),
        );
        code.set_attr("background-color", "var(--surface)");
        assert_eq!(code.bg, Color::rgb(0xFF, 0xFF, 0xFF));
        crate::ui::style_sheet::set_style_tokens(
            [("surface".to_string(), "#FFFFFF".to_string()), ("primary-light".to_string(), "#E4F3F5".to_string())].into(),
        );
        code.set_attr("current-line-color", "var(--primary-light)");
        assert_eq!(code.current_line_color, Color::rgb(0xE4, 0xF3, 0xF5));

        // 非法色串保持原值不覆盖。
        code.set_attr("background-color", "not-a-color");
        assert_eq!(code.bg, Color::rgb(0xFF, 0xFF, 0xFF));
    }

    /// 0.1.16 回归：换短文本后旧 scroll_y / cursor_line 必须夹回新范围，否则首行被推出可视区。
    #[test]
    fn set_text_clamps_stale_scroll_and_cursor() {
        let mut code = Code::new(0.0, 0.0, 400.0, 40.0);
        code.set_attr("line-height", "18px");
        code.set_text("1\n2\n3\n4\n5\n6\n7");
        code.scroll_y = code.max_scroll();
        code.cursor_line = 6;
        assert!(code.scroll_y > 0.0);
        code.set_text("SELECT * FROM t LIMIT 200;");
        assert_eq!(code.scroll_y, 0.0, "短文本必须把旧滚动偏移压回 0");
        assert_eq!(code.cursor_line, 0, "光标行不得停留在已不存在的行");
    }

    #[test]
    fn toggle_fold_and_diagnostics_state() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.text = "fn f() {\n  a\n}".to_string();
        // 折叠/展开锚点 0。
        code.toggle_fold(0);
        assert!(code.collapsed.contains(&0));
        code.toggle_fold(0);
        assert!(!code.collapsed.contains(&0));
        // 诊断行集合。
        code.set_diagnostics(&[1, 2]);
        assert!(code.diagnostic_lines.contains(&1));
        assert!(code.diagnostic_lines.contains(&2));
        assert!(!code.diagnostic_lines.contains(&0));
    }

    #[test]
    fn toggle_fold_at_cursor_picks_innermost_and_reports_miss() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        // 外层块 (0,4)，内层块 (1,3)：光标在最内层块内 → 折内层锚点 1。
        code.text = "fn outer() {\n  if c {\n    a\n  }\n}".to_string();
        code.cursor_line = 2;
        assert!(code.toggle_fold_at_cursor());
        assert!(code.collapsed.contains(&1));
        assert!(!code.collapsed.contains(&0));
        // 再按一次 → 展开内层（同锚点切换）。
        assert!(code.toggle_fold_at_cursor());
        assert!(!code.collapsed.contains(&1));
        // 光标移到外层闭括号行：不再被内层块包含 → 命中外层锚点 0。
        code.cursor_line = 4;
        assert!(code.toggle_fold_at_cursor());
        assert!(code.collapsed.contains(&0));
        // 光标不在任何跨行块内 → 返 false（调用方回显提示）。
        code.collapsed.clear();
        code.text = "let x = 1;\nlet y = 2;".to_string();
        code.cursor_line = 1;
        assert!(!code.toggle_fold_at_cursor());
        assert!(code.collapsed.is_empty());
    }

    #[test]
    fn scroll_clamped() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = (0..100).map(|i| format!("line {}", i)).collect::<Vec<_>>().join("\n");
        code.scroll_by(1e9);
        assert_eq!(code.scroll_y, code.max_scroll());
        assert!(code.max_scroll() > 0.0);
        code.scroll_by(-1e9);
        assert_eq!(code.scroll_y, 0.0);
    }

    ///  门禁：整树重建后回注滚动偏移按 `max_scroll` 夹取——越上界压回最大、负值压回 0、
    /// 界内原样落位（供框架滚动快照/回注在 resize/reload 后保住编辑器滚动位置）。
    #[test]
    fn restore_scroll_offset_clamps() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = (0..100).map(|i| format!("line {}", i)).collect::<Vec<_>>().join("\n");
        let max = code.max_scroll();
        code.restore_scroll_offset(50.0);
        assert_eq!(code.scroll_y, 50.0, "界内应原样落位");
        code.restore_scroll_offset(max + 1e6);
        assert_eq!(code.scroll_y, max, "越上界应压回 max_scroll");
        code.restore_scroll_offset(-1.0);
        assert_eq!(code.scroll_y, 0.0, "负值应压回 0");
    }

    /// 可编辑 Code 的辅助构造：非只读、光标置于文末。
    fn editable(text: &str) -> Code {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.readonly = false;
        code.text = text.to_string();
        let lines = code.owned_lines();
        code.cursor_line = lines.len() - 1;
        code.cursor_col = lines[code.cursor_line].chars().count();
        code
    }

    #[test]
    fn double_click_selects_word_and_places_caret_at_word_end() {
        let mut code = editable("pub fn greet(name: &str) -> String {\n    let count = 42;\n}");
        // "greet" 位于第 0 行第 7..12 列；双击中间位置应选中整词且光标落词尾（12）
        let sel = code.select_word_at_pos((0, 9));
        assert_eq!(sel.as_deref(), Some("greet"));
        assert_eq!((code.cursor_line, code.cursor_col), (0, 12));
        assert_eq!(code.sel_start, Some((0, 7)));
        assert_eq!(code.sel_end, Some((0, 12)));
        assert!(!code.is_dragging, "双击应结束拖选态，避免后续鼠标移动改写选区");

        // 带下划线/数字的标识符整体成词
        let sel = code.select_word_at_pos((1, 9));
        assert_eq!(sel.as_deref(), Some("count"));
        assert_eq!((code.cursor_line, code.cursor_col), (1, 13));

        // 点标点只选该字符；点空行/行尾不产生选区
        let sel = code.select_word_at_pos((0, 6));
        assert_eq!(sel.as_deref(), Some(" "));
        let sel = code.select_word_at_pos((0, 0));
        assert_eq!(sel.as_deref(), Some("pub"));
    }

    #[test]
    fn double_click_selects_whole_line_when_enabled() {
        let mut code = editable("-- 新建查询\nSELECT VERSION();\n\nSELECT 1;");
        // DSL 开关默认关：保持双击选词
        assert!(!code.double_click_selects_line);
        code.set_attr("double-click-select-line", "true");
        assert!(code.double_click_selects_line);

        // 双击第 1 行任意位置：整行 `SELECT VERSION();` 选中，光标落行尾
        let sel = code.select_word_at_pos((1, 3));
        assert_eq!(sel.as_deref(), Some("SELECT VERSION();"));
        assert_eq!(code.sel_start, Some((1, 0)));
        assert_eq!(code.sel_end, Some((1, 17)));
        assert_eq!((code.cursor_line, code.cursor_col), (1, 17));
        assert!(!code.is_dragging);

        // 含前导缩进与尾随空格的行同样整行选中
        let mut indented = editable("    SELECT 1;  ");
        indented.double_click_selects_line = true;
        assert_eq!(indented.select_word_at_pos((0, 8)).as_deref(), Some("    SELECT 1;  "));

        // 空行不产生选区
        assert_eq!(code.select_word_at_pos((2, 0)), None);
        assert!(!code.has_nonempty_selection());
    }

    #[test]
    fn insert_and_readonly_guard() {
        let mut code = editable("ab");
        code.insert_char('c');
        assert_eq!(code.text, "abc");
        assert_eq!(code.cursor_col, 3);
        // 只读态拒绝编辑
        let mut ro = Code::new(0.0, 0.0, 400.0, 300.0);
        ro.text = "x".to_string();
        ro.readonly = true;
        ro.cursor_line = 0;
        ro.cursor_col = 1;
        ro.insert_char('y');
        assert_eq!(ro.text, "x");
    }

    #[test]
    fn newline_backspace_and_cursor_move() {
        let mut code = editable("ab");
        code.insert_newline();
        assert_eq!(code.text, "ab\n");
        assert_eq!(code.cursor_line, 1);
        assert_eq!(code.cursor_col, 0);
        // 第二行敲入再退格回到首行末尾
        code.insert_char('c');
        assert!(code.backspace());
        assert_eq!(code.cursor_line, 1);
        assert!(code.backspace()); // 合并回上一行
        assert_eq!(code.text, "ab");
        assert_eq!(code.cursor_line, 0);
        assert_eq!(code.cursor_col, 2);
        // 方向键移动不改变文本
        assert!(code.move_cursor("ArrowLeft"));
        assert_eq!(code.cursor_col, 1);
        assert!(!code.handle_key("F5")); // 未识别按键不处理
    }

    #[test]
    fn delete_forward_merges_next_line() {
        let mut code = Code::new(0.0, 0.0, 400.0, 300.0);
        code.readonly = false;
        code.text = "ab\ncd".to_string();
        code.cursor_line = 0;
        code.cursor_col = 2;
        assert!(code.delete_forward()); // 行末前删 → 并入下一行
        assert_eq!(code.text, "abcd");
    }

    /// 空操作渲染器：仅统计矢量图元绘制次数，供 `Code::render` 走查不 panic。
    struct NoopRender {
        draws: usize,
        rect_colors: Vec<Color>,
        rects: Vec<(f32, f32, f32, f32, Color)>,
        cjk_wide: bool,
    }
    impl NoopRender {
        fn new() -> Self {
            Self { draws: 0, rect_colors: Vec::new(), rects: Vec::new(), cjk_wide: false }
        }
        /// 模拟中文/全角字符为 ASCII 两倍宽的字体测宽。
        fn with_cjk_wide() -> Self {
            Self { cjk_wide: true, ..Self::new() }
        }
    }
    impl Render for NoopRender {
        fn draw_shape(&mut self, shape: Shape) {
            self.draws += 1;
            if let Shape::Rectangle(ShapeAttr(r, attr)) = shape
                && let Some(ColorStyle::Color(c)) = attr.fill_attr.map(|f| f.color_style)
            {
                self.rect_colors.push(c);
                self.rects.push((r.x as f32, r.y as f32, r.width as f32, r.height as f32, c));
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            if self.cjk_wide {
                text.chars().map(|c| if c.is_ascii() { 8.0 } else { 16.0 }).sum()
            } else {
                text.chars().count() as f32 * 8.0
            }
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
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

    /// 回归：空文本的 Code 渲染不得越界 panic（`text.lines()` 对空串返回长度 0）。
    /// 同时验证背景与行号槽仍各绘制一次（`draw_shape` 命中 2 次），内容行循环自然跳过。
    #[test]
    fn render_empty_text_no_panic() {
        let code = Code::new(0.0, 0.0, 200.0, 100.0);
        assert!(code.text.is_empty());
        assert!(code.show_line_numbers);
        let mut render = NoopRender::new();
        code.render(&mut render);
        // 背景矩形 + 行号槽矩形各一次；空内容不进入逐行/token 绘制循环。
        assert_eq!(render.draws, 2, "空文本应仅铺背景与行号槽，无内容行图元");
    }

    /// 多行文本正常绘制：背景 + 行号槽 + 每行至少一个 token 图元，且不 panic。
    #[test]
    fn render_multiline_no_panic() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = "fn a()\nlet b = 1;\n".to_string();
        let mut render = NoopRender::new();
        code.render(&mut render);
        // 至少背景 + 行号槽 + 若干行文字图元。
        assert!(render.draws >= 2);
    }

    /// 选区优先于括号匹配底色：光标停在 `)` 后且整行被选中时，
    /// 不得在选区内叠加半透明绿色括号匹配块，避免选区出现杂色不一致。
    #[test]
    fn bracket_match_yields_to_selection() {
        let mut code = Code::new(0.0, 0.0, 300.0, 60.0);
        code.readonly = false;
        code.is_focused = true;
        code.show_line_numbers = false;
        code.text = "WHERE TABLE_SCHEMA = DATABASE()".to_string();
        code.cursor_line = 0;
        code.cursor_col = code.text.chars().count();
        code.sel_start = Some((0, 0));
        code.sel_end = Some((0, code.text.chars().count()));
        let bracket_color = code.bracket_match_color;
        let sel_color = code.selection_color;

        let mut render = NoopRender::new();
        code.render(&mut render);
        assert!(render.rect_colors.contains(&sel_color), "选区底色应绘制");
        assert!(
            !render.rect_colors.contains(&bracket_color),
            "选区内的括号不得叠加括号匹配底色"
        );

        // 无选区时括号匹配高亮仍正常生效。
        code.clear_selection();
        let mut render = NoopRender::new();
        code.render(&mut render);
        assert_eq!(
            render.rect_colors.iter().filter(|&&c| c == bracket_color).count(),
            2,
            "无选区时一对括号应各画一次匹配底色"
        );
    }

    /// 中文/全角行的整行选区必须覆盖到行尾：选区宽度按真实文本测宽，
    /// 而非 `字符数 * ASCII 等宽字宽`（后者会把含中文的选区提前截断）。
    #[test]
    fn cjk_line_selection_rect_reaches_line_end() {
        let mut code = Code::new(0.0, 0.0, 600.0, 60.0);
        code.show_line_numbers = false;
        code.text = "-- 当前库对象概览（双击左侧表节点可浏览前 200 行）".to_string();
        let len = code.text.chars().count();
        code.sel_start = Some((0, 0));
        code.sel_end = Some((0, len));
        let sel_color = code.selection_color;

        let mut render = NoopRender::with_cjk_wide();
        code.render(&mut render);
        let expected_w = render.get_text_width_style(&code.text, code.font_size, false, false);
        let sel_rect = render
            .rects
            .iter()
            .find(|&&(_, _, w, _, c)| c == sel_color && w > 100.0)
            .expect("应绘制整行选区矩形");
        assert!(
            (sel_rect.2 - expected_w).abs() < 1.0,
            "选区宽度 {:.1} 应等于中文整行实测宽度 {:.1}",
            sel_rect.2,
            expected_w
        );
    }

    // ====================  残余：文字选区与拖拽总线 ====================

    use crate::component::widget::widget_trait::WidgetRegistry;
    use crate::event::EventType;
    use std::sync::{Arc, Mutex};

    /// 构造一个可无 render 反算落点的可编辑 Code：等宽 char_w=8、行高 20、关闭行号槽
    /// （内容区绝对 x = 组件 x）。落点 `(cx,cy)` → 行 `floor((cy-wy+scroll_y)/20)`、列 `round((cx-wx-4)/8)`。
    /// `dnd_geom` 手播，绕过 render 测宽（宽 160 以免与同场景内另一个 Code 的命中区重叠）。
    fn drag_code(text: &str, wx: f32, wy: f32) -> Code {
        let mut code = Code::new(wx, wy, 160.0, 200.0);
        code.readonly = false;
        code.show_line_numbers = false;
        code.line_height = 20.0;
        code.text = text.to_string();
        code.dnd_geom = RefCell::new(Some((8.0, wx, 20.0)));
        code
    }

    /// 原生选区拖动基座：按下定位光标并锁定锚点 → 拖动只推活动端 → 抬起回读选中文字。
    #[test]
    fn native_drag_selection_roundtrip() {
        let mut code = drag_code("abcdef", 0.0, 0.0);
        let mut render = NoopRender::new();
        code.start_drag_selection(20.0, 10.0, &mut render); // 列 2
        assert_eq!(code.sel_start, Some((0, 2)));
        assert_eq!(code.sel_end, Some((0, 2)));
        assert!(code.is_dragging);
        assert!(code.update_drag_selection(36.0, 10.0, &mut render), "活动端应推进并重绘");
        assert!(!code.update_drag_selection(36.0, 10.0, &mut render), "同一落点不重复标脏");
        assert_eq!(code.end_drag_selection().as_deref(), Some("cd"));
        assert!(!code.is_dragging);
        assert_eq!(code.get_selected_text().as_deref(), Some("cd"));
    }

    /// 跨行选区的取文与删除（删除后尾行余下部分并回首行前缀），以及多行插入的回算。
    #[test]
    fn multiline_selection_delete_and_insert() {
        let mut code = drag_code("ab\ncd\nef", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((2, 1));
        assert_eq!(code.get_selected_text().as_deref(), Some("b\ncd\ne"));
        assert!(code.delete_selection());
        assert_eq!(code.text, "af");
        assert_eq!((code.cursor_line, code.cursor_col), (0, 1));
        assert!(!code.has_nonempty_selection(), "删除后选区作废");
        // 光标处插入含换行文本：拆行后末段接回原行余下部分。
        code.cursor_line = 0;
        code.cursor_col = 1;
        code.insert_str("XY\nZ");
        assert_eq!(code.text, "aXY\nZf");
        assert_eq!((code.cursor_line, code.cursor_col), (1, 1));
    }

    /// 命中：仅当按下落在非空选区内才报选区源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut code = drag_code("abcde", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((0, 4)); // "bcd"，选区屏 x 范围 [12, 36]，行带 y∈[0,20]
        let hit = Widget::hit_drag_item(&code, 20.0, 10.0).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        assert_eq!(hit.0, pos_to_index((0, 1)));
        assert!(Widget::hit_drag_item(&code, 4.0, 10.0).is_none(), "区外不报源");
        assert!(Widget::hit_drag_item(&code, 20.0, 100.0).is_none(), "行带外不报源");
        let code2 = drag_code("abcde", 0.0, 0.0);
        assert!(Widget::hit_drag_item(&code2, 20.0, 10.0).is_none(), "无选区不报源");
        assert!(!code.press_starts_text_drag(40.0, 10.0), "选区外按下不让位");
        assert!(code.press_starts_text_drag(20.0, 10.0), "选区内按下让位给总线");
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"（删后 `(行,列)` 位移校正）。
    #[test]
    fn same_widget_move_forward_and_backward() {
        let mut code = drag_code("abcde", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((0, 4));
        assert_eq!(Widget::dnd_auto_drop(&mut code, None, 4.0, 10.0), DndAuto::Restructured);
        assert_eq!(code.text, "bcdae");
        assert!(code.sel_start.is_none() && code.sel_end.is_none(), "移动后应清选区");

        let mut code2 = drag_code("abcde", 0.0, 0.0);
        code2.sel_start = Some((0, 1));
        code2.sel_end = Some((0, 4));
        assert_eq!(Widget::dnd_auto_drop(&mut code2, None, 44.0, 10.0), DndAuto::Restructured);
        assert_eq!(code2.text, "aebcd");
    }

    /// 同源移动（跨行）：选区跨两行拖到下方行，行号前移被合并的行数。
    #[test]
    fn same_widget_move_across_lines() {
        // "ab\ncd\nef"，选区 (0,1)-(1,1) = "b\nc"，拖到第三行行尾（行 2、列 2 = x 20）
        let mut code = drag_code("ab\ncd\nef", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((1, 1));
        assert_eq!(Widget::dnd_auto_drop(&mut code, None, 20.0, 50.0), DndAuto::Restructured);
        // 删后剩 "ad\nef"；落点行 2-1=1、列 2（行 "ef" 末）→ 在此插 "b\nc" 拆为 "efb" 与新行 "c"。
        assert_eq!(code.text, "ad\nefb\nc");
    }

    /// 落点落在选区内部→自我移动无意义，不接管（交应用侧 `@drop`）。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut code = drag_code("abcde", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((0, 4));
        assert_eq!(Widget::dnd_auto_drop(&mut code, None, 20.0, 10.0), DndAuto::Ignored); // 列 2 在 [1,4] 内
        assert_eq!(code.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字（多行目标按行定位）。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut code = drag_code("X\nY", 200.0, 0.0); // 内容区绝对 x = 200
        assert!(Widget::dnd_insert_text(&mut code, "bcd", 212.0, 10.0), "应插入并返回需重绘");
        assert_eq!(code.text, "Xbcd\nY");
        assert!(Widget::dnd_accepts_text(&code));
        assert_eq!(Widget::drop_index_at(&code, 212.0, 30.0).map(index_to_pos), Some((1, 1)));
    }

    /// 只读保护：既不同源移动也不同跨控件插入。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut code = drag_code("abcde", 0.0, 0.0);
        code.readonly = true;
        code.sel_start = Some((0, 1));
        code.sel_end = Some((0, 4));
        assert_eq!(Widget::dnd_auto_drop(&mut code, None, 4.0, 10.0), DndAuto::Ignored);
        assert!(!Widget::dnd_insert_text(&mut code, "zz", 4.0, 10.0));
        assert_eq!(code.text, "abcde");
    }

    /// 边缘自动滚动：悬停下/上缘按一个行高步进，中部不动。
    #[test]
    fn edge_scroll_steps_by_line() {
        let mut code = drag_code(&(0..40).map(|i| format!("l{}", i)).collect::<Vec<_>>().join("\n"), 0.0, 0.0);
        assert!(code.drag_edge_scroll(20.0, 195.0), "下缘应向下滚一行");
        assert_eq!(code.scroll_y, 20.0);
        assert!(!code.drag_edge_scroll(20.0, 100.0), "中部不滚");
        assert!(code.drag_edge_scroll(20.0, 5.0), "上缘应向上滚一行");
        assert_eq!(code.scroll_y, 0.0);
        assert!(!code.drag_edge_scroll(1000.0, 5.0), "框外不滚");
    }

    /// 总线端到端·同源移动：只写 `draggable` 也能拖选区就地搬运；Restructured 不入模型回写队。
    #[test]
    fn bus_same_widget_drag_release_moves() {
        let mut reg = WidgetRegistry::new();
        let mut code = drag_code("abcde", 0.0, 0.0);
        code.sel_start = Some((0, 1));
        code.sel_end = Some((0, 4));
        let ptr: crate::component::widget::widget_trait::WidgetPtr =
            Arc::new(Mutex::new(Box::new(code) as Box<dyn Widget>));
        reg.insert(40, ptr.clone());
        reg.set_drag_caps(40, true, false);

        reg.drag_begin_at(20.0, 10.0); // 落在选区内
        assert_eq!(reg.drag_source(), Some(40));
        let _ = reg.drag_move_events(4.0, 10.0); // 越过阈值→激活
        let evs = reg.drag_release_events(4.0, 10.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop), "同源应发 Drop");
        // 残余：落地后总线按快照补发 `@input`（与逐键输入同一条绑定链路），且排在 Drop 之后。
        let drop_at = evs.iter().position(|e| e.event_type == EventType::Drop).unwrap();
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("同源移动应补发 @input");
        assert!(
            evs.iter().position(|e| e.event_type == EventType::Input).unwrap() > drop_at,
            "@input 须排在 Drop 之后"
        );
        assert_eq!(input.widget_id, 40);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("bcdae"), "@input 携拖拽后全文");

        let after = ptr.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().text.clone();
        assert_eq!(after, "bcdae");
        assert!(reg.take_dnd_reorder().is_none(), "文字移动为 Restructured，不入模型回写队");
    }

    /// 总线端到端·跨控件复制：源 A 选区拖到目标 B（`drop-target`）→ B 插入、A 不变。
    #[test]
    fn bus_cross_widget_drag_release_copies() {
        let mut reg = WidgetRegistry::new();
        let mut a = drag_code("abcde", 0.0, 0.0);
        a.sel_start = Some((0, 1));
        a.sel_end = Some((0, 4));
        let pa: crate::component::widget::widget_trait::WidgetPtr =
            Arc::new(Mutex::new(Box::new(a) as Box<dyn Widget>));
        reg.insert(41, pa.clone());
        reg.set_drag_caps(41, true, false);

        let b = drag_code("X\nY", 200.0, 0.0);
        let pb: crate::component::widget::widget_trait::WidgetPtr =
            Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>));
        reg.insert(42, pb.clone());
        reg.set_drag_caps(42, false, true); // 仅为落点

        reg.drag_begin_at(20.0, 10.0);
        let _ = reg.drag_move_events(212.0, 10.0);
        let evs = reg.drag_release_events(212.0, 10.0); // 落在 B 行 0 列 1
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("跨控件应发 Drop");
        assert_eq!(drop.widget_id, 42);
        // 残余：跨控件复制同样补发 `@input`，且挂**目标**控件 id。
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("跨控件复制应补发 @input");
        assert_eq!(input.widget_id, 42);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("Xbcd\nY"));

        let bt = pb.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().text.clone();
        let at = pa.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().text.clone();
        assert_eq!(bt, "Xbcd\nY", "目标应收到副本");
        assert_eq!(at, "abcde", "源不变（复制）");
    }

    // ====================  外部程序化光标定位（查找跳转）====================

    /// byte_to_pos 纯换算：行/字符列（0 基），越界夹到文内、多行逐字节。
    #[test]
    fn byte_to_pos_maps_line_and_char_col() {
        let text = "ab\ncd\nef"; // a0 b1 \n2 c3 d4 \n5 e6 f7
        assert_eq!(Code::byte_to_pos(text, 0), (0, 0));
        assert_eq!(Code::byte_to_pos(text, 3), (1, 0)); // 第二行行首
        assert_eq!(Code::byte_to_pos(text, 4), (1, 1)); // 第二行首字后
        assert_eq!(Code::byte_to_pos(text, 6), (2, 0));
        assert_eq!(Code::byte_to_pos(text, 999), (2, 2)); // 越界夹到文末
    }

    /// cursor_to 不改文本、只落光标与当前行，并把靠后行滚入可视区。
    #[test]
    fn cursor_to_moves_and_scrolls_without_editing() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.readonly = false;
        code.line_height = 20.0;
        code.text = (0..40).map(|i| format!("l{:02}", i)).collect::<Vec<_>>().join("\n");
        let before = code.text.clone();
        // 定位到第 30 行行首（每行固定 3 字符 + 换行 = 4 字节/行）
        code.cursor_to(30 * 4);
        assert_eq!((code.cursor_line, code.cursor_col), (30, 0));
        assert_eq!(code.current_line, 30);
        assert!(code.scroll_y > 0.0, "靠后行应向上滚动以可见");
        assert_eq!(code.text, before, "不得改文本");
        assert!(!code.has_nonempty_selection(), "cursor_to 应清选区");
    }

    /// reveal_range 选中命中区间且落在首行时不需滚动（scroll_y 保持 0）；起止相同退化为不选中。
    #[test]
    fn reveal_range_selects_match_and_falls_back_to_caret() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.readonly = false;
        code.line_height = 20.0;
        code.text = "hello world hello".to_string();
        // 选中 [12,17) = 末尾的 "hello"
        code.reveal_range(12, 17);
        assert_eq!(code.sel_start, Some((0, 12)));
        assert_eq!(code.sel_end, Some((0, 17)));
        assert_eq!((code.cursor_line, code.cursor_col), (0, 12));
        assert_eq!(code.scroll_y, 0.0, "首行可见无需滚");
        // 起止相同 → 退化为只落光标、不选中
        code.reveal_range(0, 0);
        assert!(!code.has_nonempty_selection(), "空区间不应有选区");
    }

    /// CJK 多字节：byte_to_pos 吸附字符边界、列按字符计，cursor_to 不 panic。
    #[test]
    fn cursor_to_handles_multibyte_boundary() {
        let mut code = Code::new(0.0, 0.0, 200.0, 100.0);
        code.text = "中文\nabc".to_string(); // 中文=6字节, \n=1 → abc 从字节 7 起
        // 落在第二字节（"中"内部）应向前吸附到字符边界 → (0,0)
        code.cursor_to(1);
        assert_eq!((code.cursor_line, code.cursor_col), (0, 0));
        code.cursor_to(7);
        assert_eq!((code.cursor_line, code.cursor_col), (1, 0));
    }

    // ====================  代码提示 / 自动补全 ====================

    #[test]
    fn completion_auto_triggers_on_word_input_and_accepts_with_enter() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Rust);
        code.set_text("fn main() {}\n");
        code.cursor_line = 1;
        code.cursor_col = 0;
        for ch in "stru".chars() {
            code.insert_char(ch);
        }
        assert!(code.is_completion_open(), "输入标识符前缀应自动弹候选");
        let (items, sel) = code.completion_snapshot().unwrap();
        assert_eq!(sel, 0);
        assert_eq!(items.first().map(String::as_str), Some("struct"));
        assert!(code.handle_key("Enter"), "提示展开时 Enter 应接受补全而非换行");
        assert_eq!(code.text, "fn main() {}\nstruct");
        assert!(!code.is_completion_open());
    }

    #[test]
    fn completion_includes_document_identifiers_and_tab_accepts() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Rust);
        code.set_text("pub fn helper() {}\nfn ");
        code.cursor_line = 1;
        code.cursor_col = 3;
        for ch in "he".chars() {
            code.insert_char(ch);
        }
        assert_eq!(code.completion_snapshot().unwrap().0, vec!["helper"]);
        assert!(code.handle_key("Tab"), "提示展开时 Tab 应接受补全而非插缩进");
        assert_eq!(code.text, "pub fn helper() {}\nfn helper");
        assert!(!code.is_completion_open());
    }

    #[test]
    fn completion_ctrl_space_opens_and_escape_or_blur_closes() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Ui);
        code.set_text("VLayout {\n    \n}");
        code.cursor_line = 1;
        code.cursor_col = 4;
        assert!(code.handle_key("Ctrl+Space"), "空前缀也应能手动唤出提示");
        assert!(code.is_completion_open());
        let (items, sel) = code.completion_snapshot().unwrap();
        assert_eq!(sel, 0);
        assert!(items.contains(&"width".to_string()));
        assert!(code.handle_key("ArrowDown"));
        assert_eq!(code.completion_snapshot().unwrap().1, 1);
        assert!(code.handle_key("ArrowUp"));
        assert_eq!(code.completion_snapshot().unwrap().1, 0);
        assert!(code.handle_key("Escape"));
        assert!(!code.is_completion_open());

        assert!(code.handle_key("Ctrl+j"), "Ctrl+J（事件层规范为 Ctrl+j）为 Ctrl+Space 的无冲突备用唤出键");
        assert!(code.is_completion_open());
        assert!(code.handle_key("Escape"));
        assert!(!code.is_completion_open());

        assert!(code.handle_key("Ctrl+Space"));
        code.set_focused(false);
        assert!(!code.is_completion_open(), "失焦应收起提示浮层");
    }

    #[test]
    fn completion_closes_on_non_word_char_and_cursor_move() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Rust);
        code.insert_char('s');
        assert!(code.is_completion_open());
        code.insert_char(' ');
        assert!(!code.is_completion_open(), "空格应收起提示");
        code.insert_char('l');
        assert!(code.is_completion_open());
        assert!(code.move_cursor("ArrowLeft"));
        assert!(!code.is_completion_open(), "光标移动应收起提示");
    }

    #[test]
    fn completion_can_be_disabled_via_dsl_attr() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_attr("code-completion", "false");
        assert!(!code.completion_enabled);
        for ch in "let".chars() {
            code.insert_char(ch);
        }
        assert!(!code.is_completion_open());
        assert!(!code.handle_key("Ctrl+Space"));
    }

    #[test]
    fn completion_survives_runtime_state_rebuild() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Rust);
        code.set_text("fn main() {}");
        code.set_focused(true);
        assert!(code.trigger_completion());
        let (items, selected) = code.completion_snapshot().unwrap();
        let state = code.runtime_state_snapshot(&[]).unwrap();

        let mut fresh = Code::new(0.0, 0.0, 400.0, 200.0);
        fresh.restore_runtime_state(state);
        assert_eq!(fresh.completion_snapshot(), Some((items, selected)),
            "整树重建后已打开的代码提示浮层须保留");
    }

    // ====================  通用提示注入（候选 / 成员 / 悬浮说明）  ====================

    #[test]
    fn injected_completion_items_prioritize_and_dedup_case_insensitively() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Ui);
        code.set_completion_items([
            CodeHintEntry::new("select").with_detail(vec!["SQL keyword".into()]),
            CodeHintEntry::new("devices"),
            CodeHintEntry::new("TEXT"), // 与内置 "text" 大小写不敏感去重
        ]);
        let items = code.completion_candidates("");
        assert_eq!(&items[..2], &["select", "devices"], "注入候选按注入顺序排前");
        assert_eq!(items.iter().filter(|s| s.eq_ignore_ascii_case("text")).count(), 1,
            "大小写不敏感去重，保留先出现者");
        assert_eq!(code.completion_candidates("DE"), vec!["devices"]);
    }

    #[test]
    fn member_scope_dot_triggers_only_member_candidates() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_language(CodeLang::Sql);
        code.set_member_completion_items([(
            "db.devices",
            vec![CodeHintEntry::new("id"), CodeHintEntry::new("name"), CodeHintEntry::new("created_at")],
        )]);
        code.set_text("SELECT db.devices.");
        code.cursor_line = 0;
        code.cursor_col = "SELECT db.devices.".chars().count();
        assert!(code.trigger_completion(), "点号后应唤出成员候选");
        assert_eq!(code.completion_snapshot().unwrap().0, vec!["id", "name", "created_at"]);
        code.insert_char('n');
        assert_eq!(code.completion_snapshot().unwrap().0, vec!["name"]);
        assert!(code.handle_key("Enter"));
        assert_eq!(code.text, "SELECT db.devices.name");
    }

    #[test]
    fn hover_hints_default_off_and_gated_by_dsl_switch() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.set_text("SELECT devices FROM main");
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        code.set_hover_hints([("devices", vec!["id INT", "name TEXT"])]);
        let inside = 24.0 + 4.0 + 10.0 * 8.0; // 落在 "devices" 内
        assert!(!code.hover_hints_active(), "默认关闭悬浮说明");
        assert!(!code.handle_hover(inside, 10.0));
        assert!(!code.is_hover_open());

        code.set_attr("code-hover-hints", "true");
        assert!(code.hover_hints_active());
        assert!(code.handle_hover(inside, 10.0), "命中词应展示悬浮说明");
        assert_eq!(code.hover_snapshot(), Some(("devices".into(), vec!["id INT".into(), "name TEXT".into()])));
        assert_eq!((code.cursor_line, code.cursor_col), (0, 0), "悬浮只读，不移动真实光标");

        // 换到未注入说明的词应收起；再移回重新弹出；移出矩形收起。
        let outside_word = 24.0 + 4.0 + 16.0 * 8.0;
        assert!(code.handle_hover(outside_word, 10.0));
        assert!(!code.is_hover_open());
        assert!(code.handle_hover(inside, 10.0));
        assert!(code.is_hover_open());
        assert!(code.handle_hover(-1.0, -1.0));
        assert!(!code.is_hover_open());

        code.handle_hover(inside, 10.0);
        code.set_attr("code-hover-hints", "false");
        assert!(!code.is_hover_open(), "关闭开关应收起悬浮卡");
    }

    #[test]
    fn completion_open_suppresses_hover() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_attr("code-hover-hints", "true");
        code.set_text("SELECT devices FROM main");
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        code.set_hover_hints([("devices", vec!["id INT"])]);
        let x = 24.0 + 4.0 + 10.0 * 8.0;
        assert!(code.handle_hover(x, 10.0));
        assert!(code.trigger_completion());
        assert!(!code.is_hover_open(), "补全浮层打开时不显示悬浮卡");
        assert!(!code.handle_hover(x, 10.0));
    }

    /// 悬浮说明卡内容溢出：滚轮滚卡片（`hover_wheel_scroll` 消费增量且不收起悬浮卡），
    /// 渲染缓存卡矩形并绘制迷你滚动条，滑块随偏移移动；换词 / 收起后偏移复位。
    #[test]
    fn hover_card_overflow_wheel_scrolls_and_draws_scrollbar() {
        let mut code = Code::new(0.0, 0.0, 420.0, 260.0);
        code.set_attr("code-hover-hints", "true");
        code.set_text("SELECT devices FROM main");
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        let many: Vec<String> = (0..19).map(|i| format!("col_{i:02} INT")).collect();
        code.set_hover_hints([("devices", many)]);
        let inside = 24.0 + 4.0 + 10.0 * 8.0;
        assert!(code.handle_hover(inside, 10.0));
        assert!(code.is_hover_open());

        // 渲染一帧：缓存悬浮卡矩形并绘制迷你滚动条（3px 宽的轨道 + 滑块）。
        let mut render = NoopRender::new();
        code.render(&mut render);
        let (cx, cy, cw, ch) = code.hover_card_rect().expect("渲染后应缓存悬浮卡矩形");
        let bars_before: Vec<f32> = render
            .rects
            .iter()
            .filter(|(x, y, w, h, _)| {
                *w <= 4.0 && *h > 10.0 && *x >= cx && *x + *w <= cx + cw && *y >= cy && *y + *h <= cy + ch
            })
            .map(|(_, y, _, _, _)| *y)
            .collect();
        assert!(bars_before.len() >= 2, "溢出时应绘制滚动条轨道与滑块两个窄矩形");

        // 卡内滚轮：消费增量（含越界钳制），悬浮卡保持打开、内容偏移前进。
        let mx = cx + cw / 2.0;
        let my = cy + ch / 2.0;
        assert!(code.hover_wheel_scroll(mx, my, 19.0), "卡内滚轮应消费增量");
        assert!(code.is_hover_open(), "滚动悬浮卡不得收起悬浮卡");
        assert!(code.hover_wheel_scroll(mx, my, 100000.0), "滚过底部也应消费（防冒泡给编辑器收卡）");

        // 滚动后重绘：滑块 y 应下移（轨道不动）。
        let mut r2 = NoopRender::new();
        code.render(&mut r2);
        let bars_after: Vec<f32> = r2
            .rects
            .iter()
            .filter(|(x, y, w, h, _)| {
                *w <= 4.0 && *h > 10.0 && *x >= cx && *x + *w <= cx + cw && *y >= cy && *y + *h <= cy + ch
            })
            .map(|(_, y, _, _, _)| *y)
            .collect();
        assert_eq!(bars_after.len(), bars_before.len());
        let (thumb_before, track_before) = (bars_before[1], bars_before[0]);
        let (thumb_after, track_after) = (bars_after[1], bars_after[0]);
        assert!((track_before - track_after).abs() < 0.01, "轨道位置应固定");
        assert!(thumb_after > thumb_before, "下滚后滑块应下移");

        // 卡外滚轮不消费（外层滚编辑器并按旧行为收起悬浮卡）。
        assert!(!code.hover_wheel_scroll(cx - 50.0, my, 19.0), "卡外滚轮应交还编辑器");

        // 换词 / 收起后内容偏移复位：再渲染不应再有滚动条。
        assert!(code.handle_hover(24.0 + 4.0 + 16.0 * 8.0, 10.0));
        assert!(!code.is_hover_open());
        assert!(code.handle_hover(inside, 10.0));
        let mut r3 = NoopRender::new();
        code.render(&mut r3);
        assert!(
            !r3.rects.iter().any(|(x, y, w, h, _)| {
                *w <= 4.0 && *h > 10.0 && *y >= cy && *y + *h <= cy + ch
            }),
            "换词复位后仍溢出会重出滚动条，但偏移应从 0 开始（此断言校验复位不 panic 且矩形重新缓存）"
        );
        assert!(code.hover_card_rect().is_some());
    }

    /// 内容不溢出的悬浮卡：卡内滚轮不消费（外层滚编辑器并收起，沿用旧行为）。
    #[test]
    fn hover_card_without_overflow_does_not_consume_wheel() {
        let mut code = Code::new(0.0, 0.0, 420.0, 260.0);
        code.set_attr("code-hover-hints", "true");
        code.set_text("SELECT devices FROM main");
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        code.set_hover_hints([("devices", vec!["id INT", "name TEXT"])]);
        let inside = 24.0 + 4.0 + 10.0 * 8.0;
        assert!(code.handle_hover(inside, 10.0));
        let mut render = NoopRender::new();
        code.render(&mut render);
        let (cx, cy, cw, ch) = code.hover_card_rect().expect("渲染后应缓存悬浮卡矩形");
        assert!(
            !code.hover_wheel_scroll(cx + cw / 2.0, cy + ch / 2.0, 19.0),
            "内容不溢出时卡内滚轮不消费"
        );
        assert!(!code.is_scrollbar_dragging);
        let _ = (cy, ch);
    }

    #[test]
    fn injected_hints_and_hover_survive_runtime_state_rebuild() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.set_attr("code-hover-hints", "true");
        code.set_completion_items([CodeHintEntry::new("devices")]);
        code.set_member_completion_items([("db", vec![CodeHintEntry::new("devices")])]);
        code.set_hover_hints([("devices", vec!["id INT"])]);
        code.set_text("SELECT devices FROM main");
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        assert!(code.handle_hover(24.0 + 4.0 + 10.0 * 8.0, 10.0));
        let state = code.runtime_state_snapshot(&["text".to_string()]).unwrap();

        let mut fresh = Code::new(0.0, 0.0, 400.0, 200.0);
        fresh.restore_runtime_state(state);
        assert_eq!(fresh.completion_candidates("de"), vec!["devices"]);
        assert_eq!(fresh.completion_entries_for(Some("db"), "de").len(), 1);
        assert_eq!(fresh.hover_snapshot(), Some(("devices".into(), vec!["id INT".into()])));
        assert!(fresh.hover_hints_active());
    }

    #[test]
    fn breakpoint_gutter_toggles_line_without_moving_cursor() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.set_text("fn main() {\n    println!(\"hi\");\n}\n");
        code.cursor_line = 1;
        code.cursor_col = 2;
        // 模拟渲染帧捕获的等宽几何：内容起点 x=24、行高 20。
        code.capture_dnd_geom(8.0, 24.0, 20.0);
        assert_eq!(code.toggle_breakpoint_at_cached(12.0, 45.0), Some(3));
        assert!(code.breakpoint_lines.contains(&2));
        assert_eq!(code.last_breakpoint_line, Some(3));
        assert_eq!((code.cursor_line, code.cursor_col), (1, 2), "点击行号槽不应移动光标");
        assert!(!code.toggle_breakpoint_line(2));
        assert!(!code.breakpoint_lines.contains(&2));
        assert_eq!(code.breakpoint_line_at_cached(40.0, 45.0), None, "正文区不应触发断点");
    }

    #[test]
    fn breakpoints_survive_runtime_state_rebuild() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.set_text("a\nb\nc\n");
        code.set_breakpoints([0, 2]);
        let state = code.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = Code::new(0.0, 0.0, 400.0, 200.0);
        fresh.restore_runtime_state(state);
        assert!(fresh.breakpoint_lines.contains(&0) && fresh.breakpoint_lines.contains(&2));
    }

    #[test]
    fn code_undo_redo_restores_text_and_clears_redo_on_new_edit() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_text("SELECT 1;");
        assert!(!code.can_undo() && !code.can_redo());
        code.insert_str("abc");
        assert_eq!(code.text, "abcSELECT 1;");
        assert!(code.can_undo() && !code.can_redo());

        assert!(code.handle_key("Ctrl+z"));
        assert_eq!(code.text, "SELECT 1;");
        assert!(!code.can_undo() && code.can_redo());
        assert!(code.handle_key("Ctrl+Shift+z"));
        assert_eq!(code.text, "abcSELECT 1;");
        assert!(code.can_undo() && !code.can_redo());

        // 撤销后再编辑：重做栈必须清空
        assert!(code.handle_key("Ctrl+z"));
        code.insert_char('X');
        assert_eq!(code.text, "XSELECT 1;");
        assert!(!code.can_redo());
        // 无历史时再按撤销不消费按键
        assert!(code.handle_key("Ctrl+z"));
        assert_eq!(code.text, "SELECT 1;");
        assert!(!code.handle_key("Ctrl+z"));
    }

    #[test]
    fn code_replace_selection_is_one_undo_step() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_text("SELECT VERSION();");
        code.sel_start = Some((0, 7));
        code.sel_end = Some((0, 14));
        assert_eq!(code.get_selected_text().as_deref(), Some("VERSION"));
        code.insert_str("version");
        assert_eq!(code.text, "SELECT version();");
        assert_eq!(code.undo_stack.len(), 1, "替换选区 + 插入应只占一条撤销记录");
        assert!(code.handle_key("Ctrl+z"));
        assert_eq!(code.text, "SELECT VERSION();");
        assert_eq!(code.get_selected_text().as_deref(), Some("VERSION"), "撤销后恢复原选区");
    }

    #[test]
    fn code_toggle_case_switches_selected_case_and_undoable() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_text("select version();");
        code.sel_start = Some((0, 0));
        code.sel_end = Some((0, 6));

        assert!(code.handle_key("Ctrl+Shift+u"));
        assert_eq!(code.text, "SELECT version();");
        assert_eq!(code.get_selected_text().as_deref(), Some("SELECT"), "切换后保留选区便于再次切换");
        assert!(code.handle_key("Ctrl+Shift+u"));
        assert_eq!(code.text, "select version();");
        assert_eq!(code.get_selected_text().as_deref(), Some("select"));
        assert!(code.handle_key("Ctrl+z"));
        assert_eq!(code.text, "SELECT version();");

        // 无选区时切换光标所在单词
        code.clear_selection();
        code.cursor_col = 9;
        assert!(code.handle_key("Ctrl+Shift+u"));
        assert_eq!(code.text, "SELECT VERSION();");
    }

    #[test]
    fn code_undo_history_survives_runtime_state_rebuild() {
        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_text("SELECT 1;");
        code.insert_str("-- ok\n");
        let state = code.runtime_state_snapshot(&["text".into()]).unwrap();
        let mut fresh = Code::new(0.0, 0.0, 400.0, 200.0);
        fresh.readonly = false;
        fresh.restore_runtime_state(state);
        // 绑定文本由视图模型在整树重建后回注（模拟 `text: {{sql_text}}`）。
        fresh.set_text("-- ok\nSELECT 1;");
        assert!(fresh.can_undo(), "回调后整树重建须保住撤销栈");
        assert!(fresh.handle_key("Ctrl+z"));
        assert_eq!(fresh.text, "SELECT 1;");
        assert!(fresh.handle_key("Ctrl+Shift+z"));
        assert_eq!(fresh.text, "-- ok\nSELECT 1;");
    }

    #[test]
    fn code_copy_paste_shortcuts_use_clipboard() {
        struct MemClip(std::sync::Mutex<String>);
        impl crate::platform::ClipboardOps for MemClip {
            fn get_text(&self) -> Option<String> {
                let s = self.0.lock().unwrap().clone();
                (!s.is_empty()).then_some(s)
            }
            fn put_text(&self, text: &str) {
                *self.0.lock().unwrap() = text.to_string();
            }
        }
        crate::platform::set_clipboard_ops(std::sync::Arc::new(MemClip(std::sync::Mutex::new(String::new()))));

        let mut code = Code::new(0.0, 0.0, 400.0, 200.0);
        code.readonly = false;
        code.set_text("SELECT VERSION();");
        code.sel_start = Some((0, 7));
        code.sel_end = Some((0, 14));
        assert!(code.handle_key("Ctrl+c"));
        assert_eq!(crate::platform::clipboard_get().as_deref(), Some("VERSION"));

        code.clear_selection();
        code.cursor_line = 0;
        code.cursor_col = 17;
        assert!(code.handle_key("Ctrl+v"));
        assert_eq!(code.text, "SELECT VERSION();VERSION");
        assert!(code.handle_key("Ctrl+z"));
        assert_eq!(code.text, "SELECT VERSION();");
    }
}
