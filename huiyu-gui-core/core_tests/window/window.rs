#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

    /// 走真词法拿 `Window` 节点的配置（裸写 `#rrggbb` 由词法给出 `AttrValue::Color`、加引号给出
    /// `AttrValue::String`）：只测其一会漏掉「读取口改了、词法形态没对上」这类假绿。
    fn window_cfg(src: &str) -> WindowConfig {
        let comps = parse_layout(src);
        let win = comps.iter().find(|c| c.tag == "Window").expect("应有 Window 节点");
        WindowConfig::from_component(win)
    }

    ///  补口：原地导航要换的铺屏底色**只看根 `Window`**。
    ///
    /// 根非 `Window`（普通内容页）必须返 `None` 而不是 `Some("")` —— 后者会让一个本来没资格
    /// 谈铺屏底色的页面把窗口底色抹回主题兜底，属对既有页面的静默回归。
    #[test]
    fn in_place_window_background_reads_only_root_window() {
        let declared = parse_layout(r#"Window { title: "登录" background-color: #1e5eb8 }"#);
        assert_eq!(in_place_window_background(&declared).as_deref(), Some("#1e5eb8"));

        // 写了 Window 但没写底色 ⇒ 空串（而非 None）：调用方据此回落主题，与从未声明过逐位一致
        let undeclared = parse_layout("Window { title: \"主页\" width: 800px height: 600px }");
        assert_eq!(in_place_window_background(&undeclared).as_deref(), Some(""));

        let page = parse_layout("VLayout { width: match_parent height: match_parent }");
        assert_eq!(in_place_window_background(&page), None, "根非 Window ⇒ 无铺屏底色可说");

        // 嵌套在内容里的 Window 片段不算整窗底色（与 locate_impl 的建窗口径一致）
        let nested = parse_layout("VLayout { Window { background-color: #ff0000 } }");
        assert_eq!(in_place_window_background(&nested), None);

        assert_eq!(in_place_window_background(&[]), None, "空组件树不得 panic");
    }

    /// `Window { modal: true, owner: "ui/xxx" }` 不再静默无效。
    ///
    /// 钉住三件事：① 只认根 `Window`（嵌套片段 / 普通内容页不算）；② `modal` 只认布尔真
    /// （写 `modal: false` 与没写逐位等价，零回归）；③ `owner` 空串归一为 `None`。
    #[test]
    fn window_modal_decl_reads_root_only() {
        let both = parse_layout(r#"Window { title: "确认" modal: true owner: "ui/main" }"#);
        assert_eq!(window_modal_decl(&both), (true, Some("ui/main".to_string())));

        let only_modal = parse_layout("Window { modal: true }");
        assert_eq!(window_modal_decl(&only_modal), (true, None));

        // 没写 / 写 false / 写非布尔 ⇒ 一律非模态（既有顶层窗逐字不变）
        assert_eq!(window_modal_decl(&parse_layout("Window { title: \"主窗\" }")), (false, None));
        assert_eq!(window_modal_decl(&parse_layout("Window { modal: false }")), (false, None));
        assert_eq!(window_modal_decl(&parse_layout(r#"Window { modal: "true" }"#)), (false, None));

        // owner 空串 / 纯空白 ⇒ None（而不是 Some("") 去反查一个空名）
        assert_eq!(window_modal_decl(&parse_layout(r#"Window { modal: true owner: "  " }"#)), (true, None));

        // 根非 Window：页内要模态得用 Dialog，不得把内容页当成模态窗
        assert_eq!(window_modal_decl(&parse_layout("VLayout { modal: true }")), (false, None));
        // 嵌套在内容里的 Window 片段不算整窗声明
        assert_eq!(window_modal_decl(&parse_layout("VLayout { Window { modal: true } }")), (false, None));
        assert_eq!(window_modal_decl(&[]), (false, None), "空组件树不得 panic");
    }

    /// `Window { background-color }` 不再静默无效 —— 声明应流到 clear color。
    #[test]
    fn dsl_window_background_color_reaches_clear_color() {
        for src in [
            r#"Window { title: "登录" width: 400px height: 300px background-color: #1e5eb8 }"#,
            r##"Window { title: "登录" width: 400px height: 300px background-color: "#1e5eb8" }"##,
        ] {
            let cfg = window_cfg(src);
            assert_eq!(cfg.background_color, "#1e5eb8", "两种引号写法都应收下底色");
            assert_eq!(
                WindowAttr::from_window_config(&cfg).clear_color,
                Some((30, 94, 184, 255)),
                "声明的底色应解析成 clear color"
            );
        }
        // 下划线写法同样可读（与 `min_width` / `window_level` 那几支同口径）。词法的 Ident 字符类
        // 不含 `_`，故 `.ui` 文本里的 `background_color` 会被切成两段；这条路主要来自程序化构造的 Component。
        let mut comp = Component::new("Window".to_string());
        comp.attributes.insert("background_color".to_string(), AttrValue::String("red".to_string()));
        let cfg = WindowConfig::from_component(&comp);
        assert_eq!(WindowAttr::from_window_config(&cfg).clear_color, Some((255, 0, 0, 255)));
    }

    /// 没写这条属性时不得凭空产生底色（回落主题，旧行为逐位不变）。
    #[test]
    fn absent_background_color_keeps_theme_fallback() {
        let cfg = window_cfg(r#"Window { title: "主窗" width: 400px height: 300px }"#);
        assert!(cfg.background_color.is_empty(), "未声明时不应带底色");
        assert_eq!(WindowAttr::from_window_config(&cfg).clear_color, None);
        assert_eq!(WindowAttr::new().clear_color, None, "默认构造也不得带底色");
    }

    /// 解析器本体：空/非法/渐变都回落主题，色名与 8 位十六进制（带 alpha）照收。
    #[test]
    fn clear_color_parsing_edges() {
        assert_eq!(parse_window_clear_color(""), None);
        assert_eq!(parse_window_clear_color("   "), None);
        assert_eq!(parse_window_clear_color("#1e5eb8"), Some((30, 94, 184, 255)));
        assert_eq!(parse_window_clear_color("#1e5eb800"), Some((30, 94, 184, 0)));
        assert_eq!(parse_window_clear_color("red"), Some((255, 0, 0, 255)));
        assert_eq!(parse_window_clear_color("transparent"), Some((0, 0, 0, 0)));
        // 渐变不是纯色：clear color 只能给单色 → 回落主题（而不是把整串当色名静默丢掉）
        assert_eq!(parse_window_clear_color("linear-gradient(to right, #ffffff, #000000)"), None);
        assert_eq!(parse_window_clear_color("#zxcvxz"), None);

        // 去重集合只登记非法值：合法值与空串不得进入
        let warned = CLEAR_COLOR_WARNED.lock().unwrap();
        assert!(!warned.contains(""));
        assert!(!warned.contains("#1e5eb8"));
        assert!(warned.contains("#zxcvxz"), "非法声明应登记以便后续去重告警");
    }
}
