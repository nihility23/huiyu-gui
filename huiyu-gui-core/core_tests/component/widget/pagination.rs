#[cfg(test)]
mod tests {
    use super::*;

    /// page-size 不在档位里时自动并入并重排：覆盖 DSL 两种注入顺序（HashMap 无序）。
    /// 回归场景：page-size: 10 + page-size-options: "20,30,50" 曾静默矛盾，切档后选不回 10。
    #[test]
    fn page_size_outside_options_is_reconciled_both_orders() {
        // 顺序一：先 options 后 page-size
        let mut a = Pagination::new(0.0, 0.0, 400.0, 40.0);
        a.set_attr("page-size-options", "20,30,50");
        a.set_attr("page-size", "10");
        assert_eq!(a.page_size_options, vec![10, 20, 30, 50]);
        assert!(a.page_size_options.contains(&a.page_size));

        // 顺序二：先 page-size 后 options（默认档位含 10，先写 7 会触发一次并入）
        let mut b = Pagination::new(0.0, 0.0, 400.0, 40.0);
        b.set_attr("page-size", "7");
        b.set_attr("page-size-options", "20,30,50");
        assert_eq!(b.page_size_options, vec![7, 20, 30, 50]);
        assert!(b.page_size_options.contains(&b.page_size));

        // 已在档位内则不变、不重复
        let mut c = Pagination::new(0.0, 0.0, 400.0, 40.0);
        c.set_attr("page-size", "20");
        c.set_attr("page-size-options", "20,30,50");
        assert_eq!(c.page_size_options, vec![20, 30, 50]);
    }

    /// 默认为下拉形式，且初始收起
    #[test]
    fn default_is_dropdown_and_collapsed() {
        let pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        assert!(pg.size_dropdown);
        assert!(!pg.size_expanded);
        assert!(!pg.is_size_expanded());
    }

    /// 背景色默认回落主题（None），显式设置后按色值解析；非法值不塌成黑色
    #[test]
    fn background_color_defaults_to_theme_and_parses_dsl_value() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        assert!(pg.background_color.is_none(), "默认应回落主题背景色");

        pg.set_attr("background-color", "#ffffff");
        assert_eq!(pg.background_color, Some(Color::rgb(255, 255, 255)));

        pg.set_attr("background-color", "#102030");
        assert_eq!(pg.background_color, Some(Color::rgb(0x10, 0x20, 0x30)));

        // 带 alpha 的 8 位 HEX 也要吃下
        pg.set_attr("background-color", "#ffffff80");
        assert_eq!(pg.background_color, Some(Color::rgba(255, 255, 255, 0x80)));

        // 非法值保持原值，不能塌成 Color::default()（黑）
        let before = pg.background_color;
        pg.set_attr("background-color", "not-a-color");
        assert_eq!(pg.background_color, before, "非法色值应保持原值");
    }

    /// `h-align: right` 把整条分页推到控件右缘，空出的宽度留在左侧；
    /// 命中/绘制/下拉定锚共用的 elements() 是唯一几何源，故只需平移一次。
    #[test]
    fn h_align_right_packs_elements_against_right_edge() {
        let mut pg = Pagination::new(10.0, 20.0, 380.0, 36.0);
        pg.total = 20;
        pg.page_size = 20;
        pg.show_total = false;
        pg.show_first = false;
        pg.show_last = false;
        pg.show_prev = true;
        pg.show_next = true;
        pg.show_size = true;
        pg.size_dropdown = true;
        pg.page_size_options = vec![20, 30, 50];
        pg.set_attr("h-align", "right");
        let els = pg.elements();
        assert!(els.len() > 1);
        let right = els.last().map(|e| e.x + e.w).unwrap_or(0.0);
        assert!((right - (pg.x + pg.width - 2.0)).abs() < 0.01,
            "右对齐后末元素右缘 {} 应贴控件右缘 {}", right, pg.x + pg.width - 2.0);
        assert!(els[0].x > pg.x + 2.0 + 50.0, "空白应留在左侧，而非右侧");

        // 大小写/空白容错；拼错或空串一律回落历史左对齐
        pg.set_attr("h-align", " RIGHT ");
        let still_right = pg.elements().last().map(|e| e.x + e.w).unwrap_or(0.0);
        assert!((still_right - (pg.x + pg.width - 2.0)).abs() < 0.01);
        pg.set_attr("h-align", "rihgt");
        assert!(pg.elements()[0].x <= pg.x + 2.01);
        pg.set_attr("h-align", "");
        assert!(pg.elements()[0].x <= pg.x + 2.01);
    }

    /// set_attr size-mode 在下拉/内联 chips 间切换
    #[test]
    fn set_attr_size_mode_toggles_dropdown_and_chips() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        pg.set_attr("size-mode", "chips");
        assert!(!pg.size_dropdown);
        pg.set_attr("size-mode", "dropdown");
        assert!(pg.size_dropdown);
        pg.set_attr("page-size-mode", "inline");
        assert!(!pg.size_dropdown);
    }

    /// 下拉模式 elements() 仅产出一个触发按钮（文本含 ▾），chips 模式产出全部可选项
    #[test]
    fn elements_dropdown_single_trigger_vs_chips_all_options() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 20;
        pg.size_dropdown = true;
        let els_dd = pg.elements();
        let dd: Vec<&PgElement> = els_dd.iter().filter(|e| matches!(e.kind, PgCell::SizeOption(_))).collect();
        assert_eq!(dd.len(), 1);
        assert!(dd[0].text.contains('▾'));
        assert!(dd[0].text.starts_with("20"));

        pg.size_dropdown = false;
        let els_chips = pg.elements();
        let chips: Vec<&PgElement> = els_chips.iter().filter(|e| matches!(e.kind, PgCell::SizeOption(_))).collect();
        assert_eq!(chips.len(), 3);
    }

    /// 点击触发按钮切换展开态；下拉展开时 is_size_expanded 为真
    #[test]
    fn click_trigger_toggles_expanded() {
        // 足够宽，确保各元素（含每页条数触发按钮）都落在控件 bounds 内
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.size_dropdown = true;
        let (tx, ty, tw, th) = pg.size_toggle_rect().expect("dropdown mode should expose a size trigger");
        let (cx, cy) = (tx + tw / 2.0, ty + th / 2.0);
        assert!(pg.apply_click(cx, cy));
        assert!(pg.size_expanded);
        assert!(pg.is_size_expanded());
        assert!(pg.collapse_size_dropdown());
        assert!(!pg.size_expanded);
    }

    /// 下拉面板内命中某个条选项：切换 page_size 并收起
    #[test]
    fn overlay_click_selects_size_and_collapses() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 10;
        pg.size_dropdown = true;
        pg.size_expanded = true;
        let (_px, py, _pw, _ph, ih) = pg.size_panel_geom();
        // 第二行（20 条/页）中心：py + SIZE_PAD + ih*1.5
        let my = py + SIZE_PAD + ih * 1.5;
        let mx = _px + 4.0;
        pg.handle_overlay_click(mx, my);
        assert_eq!(pg.page_size, 20);
        assert!(!pg.size_expanded);
    }

    /// 分页条贴在客户区底部时，面板不再整块向下掉出窗口 —— 翻到按钮上方
    #[test]
    fn size_panel_flips_above_trigger_when_no_room_below() {
        let mut pg = Pagination::new(0.0, 560.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50, 100];
        pg.size_dropdown = true;
        let (tx, ty, tw, th) = pg.size_toggle_rect().expect("dropdown mode should expose a size trigger");
        let (px, py, pw, ph, _ih) = pg.size_panel_rect_in(Some((1400.0, 600.0)));

        // 旧口径（永远下挂）在本场景里会把面板顶边推到 600 以下 ⇒ 整块在屏外
        assert!(ty + th + SIZE_GAP + ph > 600.0, "该场景下方确实放不下（这才是翻转的前提）");
        assert!(py + ph <= 600.0, "翻转后面板下缘不得越过视口下缘");
        assert!(py + ph <= ty, "面板应整体落在按钮上沿之上");
        assert_eq!((px, pw), (tx, tw.max(96.0)), "上翻只动 y，x 与面板宽度不变");
    }

    /// 窗口被压得比面板还矮（上下都放不下）时，宁可盖住按钮也要把面板夹进视口
    #[test]
    fn size_panel_clamped_into_viewport_when_both_sides_tight() {
        let mut pg = Pagination::new(0.0, 60.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        let (_tx, ty, _tw, _th) = pg.size_toggle_rect().expect("dropdown mode should expose a size trigger");
        let (_px, py, _pw, ph, _ih) = pg.size_panel_rect_in(Some((1400.0, 100.0)));

        assert!(ty - SIZE_GAP - ph < 0.0, "上翻会顶出视口上缘，本场景上下都不够");
        assert_eq!(py + ph, 100.0, "应贴视口下缘夹取，而不是留在按钮下方越界");
        assert!(py >= 0.0, "夹取不得把面板顶边送到负坐标（面板比视口还高时贴顶）");
    }

    /// 靠右停靠的分页条不再把选项文字裁到窗口外（x 按视口右缘夹取）
    #[test]
    fn size_panel_clamps_x_into_viewport_right_edge() {
        let mut pg = Pagination::new(1200.0, 100.0, 300.0, 40.0);
        pg.page_size_options = vec![10, 20];
        let (px, _py, pw, _ph, _ih) = pg.size_panel_rect_in(Some((1300.0, 800.0)));
        assert_eq!(px + pw, 1300.0, "面板右缘应贴齐视口右缘");
        assert!(px >= 0.0);

        // 同样场景下若没有视口（宽 0 = 未知），x 保持不夹取
        let (raw_x, _, _, _, _) = pg.size_panel_rect_in(None);
        assert!(raw_x > px, "未知视口时不得做夹取");
    }

    /// 翻转结果在**注册那一刻**钉住 —— 面板的 bounds、绘制与命中必须共用同一份几何，
    /// 否则「看得见却点不中」（Overlay 闭包捕获的是注册时的矩形）。
    #[test]
    fn overlay_entry_pins_flipped_geometry_for_hit_testing() {
        let mut pg = Pagination::new(0.0, 560.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50, 100];
        pg.page_size = 10;
        pg.size_dropdown = true;
        pg.size_expanded = true;

        let entry = pg.create_overlay_entry(7, 1400.0, 600.0);
        let (px, py, pw, ph, ih) = pg.size_panel_geom();
        assert_eq!(entry.bounds, (px, py, pw, ph), "Overlay bounds 应与钉住的面板矩形一致");
        assert!(py + ph <= 600.0, "已翻转进视口");

        // 点第二项（20 条/页）：用注册时的屏幕坐标，必须命中并生效
        pg.handle_overlay_click(px + 4.0, py + SIZE_PAD + ih * 1.5);
        assert_eq!(pg.page_size, 20, "翻转后面板内选项仍可命中（命中与绘制同源）");
        assert!(pg.size_panel_placed.is_none(), "收起应清掉定锚，下次展开按当时视口重算");
    }

    /// 尺寸未知（窗口尚未 resize、探针返回 `(0, 0)`）时退回旧口径，不得夹到原点盖住分页栏
    #[test]
    fn unknown_viewport_keeps_legacy_anchor() {
        let mut pg = Pagination::new(0.0, 560.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50, 100];
        pg.size_dropdown = true;
        let (gx, gy, gw, gh, _ih) = pg.size_panel_geom();

        let entry = pg.create_overlay_entry(1, 0.0, 0.0);
        assert_eq!(entry.bounds, (gx, gy, gw, gh), "视口未知时应保持「锚按钮下沿、不夹取」");
        assert_eq!(pg.size_panel_placed, Some((gx, gy, gw, gh)));

        // 只有已知尺寸才能触发翻转（与上方同一场景对比）
        let flipped = pg.create_overlay_entry(1, 1400.0, 600.0);
        assert!(flipped.bounds.1 < gy, "已知视口时应翻到按钮上方");
    }

    /// chips 模式点击某个 chip 直接切换 page_size（不展开下拉）
    #[test]
    fn chips_click_switches_page_size_directly() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.page_size_options = vec![10, 20, 50];
        pg.page_size = 10;
        pg.size_dropdown = false;
        let chip = pg.elements().into_iter()
            .find(|e| e.kind == PgCell::SizeOption(50))
            .expect("chips mode should expose SizeOption(50)");
        let (cx, cy) = (chip.x + chip.w / 2.0, chip.y + chip.h / 2.0);
        pg.apply_click(cx, cy);
        assert_eq!(pg.page_size, 50);
        assert!(!pg.size_expanded);
    }

    /// 点击跳转框聚焦后输入数字回车：跳页、清空输入、失焦
    #[test]
    fn jumper_click_type_enter_jumps() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 30;
        pg.page_size = 10;
        pg.current = 1;
        let jump = pg.elements().into_iter()
            .find(|e| e.kind == PgCell::JumperBox)
            .expect("jumper mode should expose JumperBox");
        let (cx, cy) = (jump.x + jump.w / 2.0, jump.y + jump.h / 2.0);
        assert!(pg.apply_click(cx, cy));
        assert!(pg.is_jumper_focused());
        assert!(pg.on_char('3'));
        assert_eq!(pg.jumper_text, "3");
        assert!(pg.on_enter());
        assert_eq!(pg.current, 3);
        assert!(pg.jumper_text.is_empty());
        assert!(!pg.is_jumper_focused());
    }

    /// 回车提交后即便页码未变也必须返回 true：宿主需依此重绘并释放聚焦缓存，
    /// 否则界面会停在「仍聚焦、仍有文字」的旧画面（曾因此表现为回车后整窗卡死）。
    #[test]
    fn jumper_enter_same_page_still_reports_change() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 30;
        pg.page_size = 10;
        pg.current = 2;
        pg.jumper_focused = true;
        pg.jumper_text = "2".to_string();
        assert!(pg.on_enter());
        assert_eq!(pg.current, 2);
        assert!(pg.jumper_text.is_empty());
        assert!(!pg.is_jumper_focused());
        // 未聚焦时回车无事可做
        assert!(!pg.on_enter());
    }

    /// 越界页码不跳页，但输入缓存与聚焦态同样清空
    #[test]
    fn jumper_enter_out_of_range_clears_input() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 30;
        pg.page_size = 10;
        pg.current = 1;
        pg.jumper_focused = true;
        pg.jumper_text = "99".to_string();
        assert!(pg.on_enter());
        assert_eq!(pg.current, 1);
        assert!(pg.jumper_text.is_empty());
        assert!(!pg.is_jumper_focused());
    }

    /// 失焦必须保留输入：宿主派发点击前会统一失焦，否则点 Go 时输入已丢、永远解析为空
    #[test]
    fn blur_keeps_jumper_text_so_go_can_commit() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 30;
        pg.page_size = 10;
        pg.current = 1;
        pg.jumper_focused = true;
        pg.jumper_text = "3".to_string();
        assert!(pg.clear_interaction());
        assert!(!pg.is_jumper_focused());
        assert_eq!(pg.jumper_text, "3");

        let go = pg.elements().into_iter()
            .find(|e| e.kind == PgCell::JumpGo)
            .expect("jumper mode should expose JumpGo");
        let (gx, gy) = (go.x + go.w / 2.0, go.y + go.h / 2.0);
        assert!(pg.apply_click(gx, gy));
        assert_eq!(pg.current, 3);
        assert!(pg.jumper_text.is_empty());
        assert!(!pg.is_jumper_focused());
    }

    /// 重新聚焦跳转框从空白开始，不接着上次遗留的数字追加
    #[test]
    fn refocus_jumper_box_starts_empty() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.jumper_text = "12".to_string();
        let jump = pg.elements().into_iter()
            .find(|e| e.kind == PgCell::JumperBox)
            .expect("jumper mode should expose JumperBox");
        let (cx, cy) = (jump.x + jump.w / 2.0, jump.y + jump.h / 2.0);
        assert!(pg.apply_click(cx, cy));
        assert!(pg.is_jumper_focused());
        assert!(pg.jumper_text.is_empty());
    }

    /// 槽位数：默认 7，偶数向上取奇数，超范围夹取到 [5, 21]
    #[test]
    fn pager_count_normalizes_to_odd_in_range() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        assert_eq!(pg.effective_slot_count(), 7);
        pg.pager_count = 9;
        assert_eq!(pg.effective_slot_count(), 9);
        pg.pager_count = 8;
        assert_eq!(pg.effective_slot_count(), 9);
        pg.pager_count = 3;
        assert_eq!(pg.effective_slot_count(), 5);
        pg.pager_count = 99;
        assert_eq!(pg.effective_slot_count(), 21);
        // DSL 与 set_widget_attr 共用 set_attr 入口
        pg.set_attr("pager-count", "11");
        assert_eq!(pg.effective_slot_count(), 11);
    }

    /// 居中时「页码卡片 + 省略号」恰好占满 pager-count 个槽位，首尾页恒显
    #[test]
    fn pager_count_fills_slots_with_ellipsis() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 1000;
        pg.page_size = 10; // 100 页
        pg.current = 50;
        for n in [5usize, 7, 9, 11, 21] {
            pg.pager_count = n;
            let els = pg.elements();
            let slots = els.iter().filter(|e| matches!(e.kind,
                PgCell::Page(_) | PgCell::EllipsisPrev | PgCell::EllipsisNext)).count();
            assert_eq!(slots, n, "pager-count={} 时槽位数应为 {}", n, n);
            assert!(els.iter().any(|e| e.kind == PgCell::Page(1)), "首页恒显");
            assert!(els.iter().any(|e| e.kind == PgCell::Page(100)), "尾页恒显");
            assert!(els.iter().any(|e| e.kind == PgCell::Page(50)), "当前页必须在列");
        }
    }

    /// 靠边界时只出现一个省略号，另一侧连续页铺满槽位
    #[test]
    fn pager_count_edges_show_single_ellipsis() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 1000;
        pg.page_size = 10;
        pg.pager_count = 7;

        pg.current = 2; // 靠左：尾部省略
        let pages: Vec<usize> = pg.elements().iter()
            .filter_map(|e| match &e.kind { PgCell::Page(p) => Some(*p), _ => None })
            .collect();
        assert_eq!(pages, vec![1, 2, 3, 4, 5, 100]);

        pg.current = 99; // 靠右：前置省略
        let pages: Vec<usize> = pg.elements().iter()
            .filter_map(|e| match &e.kind { PgCell::Page(p) => Some(*p), _ => None })
            .collect();
        assert_eq!(pages, vec![1, 96, 97, 98, 99, 100]);
    }

    /// 控件宽度不足时自动收缩槽位，不把页码卡片画到右边界外
    #[test]
    fn narrow_width_shrinks_page_slots() {
        let mut pg = Pagination::new(0.0, 0.0, 200.0, 40.0);
        pg.total = 1000;
        pg.page_size = 10;
        pg.pager_count = 21;
        pg.current = 50;
        pg.show_total = false;
        pg.show_first = false;
        pg.show_last = false;
        pg.show_jumper = false;
        pg.show_size = false;
        let els = pg.elements();
        let right = els.last().map(|e| e.x + e.w).unwrap_or(0.0);
        assert!(right <= pg.x + pg.width + 0.01,
            "元素右边界 {} 不应越过控件右边界 {}", right, pg.x + pg.width);
        let slots = els.iter().filter(|e| matches!(e.kind,
            PgCell::Page(_) | PgCell::EllipsisPrev | PgCell::EllipsisNext)).count();
        assert!(slots < 21, "窄宽度下应收缩槽位，实际 {}", slots);
    }

    /// 文档 `documents/zh/pagination.md` 里 pager-count 的两张对照表就是这些序列，
    /// 排版算法一改就会先在这里失败，避免文档与实际行为脱钩。
    #[test]
    fn doc_examples_pager_count_sequences() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 1000;
        pg.page_size = 10; // 100 页
        pg.current = 50;
        let render = |pg: &Pagination| -> String {
            pg.elements().iter().filter_map(|e| match &e.kind {
                PgCell::Page(p) => Some(p.to_string()),
                PgCell::EllipsisPrev | PgCell::EllipsisNext => Some("…".to_string()),
                _ => None,
            }).collect::<Vec<_>>().join(" ")
        };

        // 同数据、不同槽位数：卡片总数随之变化，当前页位置不变
        pg.pager_count = 5;
        assert_eq!(render(&pg), "1 … 50 … 100");
        pg.pager_count = 7;
        assert_eq!(render(&pg), "1 … 49 50 51 … 100");
        pg.pager_count = 9;
        assert_eq!(render(&pg), "1 … 48 49 50 51 52 … 100");
        pg.pager_count = 11;
        assert_eq!(render(&pg), "1 … 47 48 49 50 51 52 53 … 100");

        // 三种形态：靠左 / 靠右（pager-count = 7）
        pg.pager_count = 7;
        pg.current = 1;
        assert_eq!(render(&pg), "1 2 3 4 5 … 100");
        pg.current = 99;
        assert_eq!(render(&pg), "1 … 96 97 98 99 100");

        // 页数不够槽位数：全部平铺，不出现省略号
        pg.total = 80;
        pg.current = 3;
        pg.pager_count = 9;
        assert_eq!(render(&pg), "1 2 3 4 5 6 7 8");
    }

    // ---- ：`total == 0` 不得 panic，空态必须落在「1 页」上 ----

    /// `set_attr("total", "0")` 正是 `{{}}` 绑定回灌的入口：改造前这一步会走进
    /// `1.clamp(1, 0)`（`min > max`）当场 panic，打死 UI 线程并把 `view_ref` 等锁污染成
    /// `PoisonError`，表现为「进程还活着、窗口还能拖，但整屏冻结、点击全无」。
    /// 而「筛选无结果 / 未读全部读完」是最常见的正常态，不是错误态。
    #[test]
    fn total_zero_via_binding_attr_does_not_panic() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.set_attr("total", "120");
        pg.set_attr("current", "7");
        assert_eq!(pg.page_count(), 12);

        pg.set_attr("total", "0"); // ← 旧实现在这一行 panic
        assert_eq!(pg.page_count(), 1, "文档承诺「至少 1 页」，空数据也得有一页");
        assert_eq!(pg.current, 1, "越界的当前页须被夹回 1，而不是停在第 7 页");

        // 另外两支同样走 clamp_current：`page-size` 的 0 非法被忽略，`current` 的 0 被夹回 1
        pg.set_attr("page-size", "0");
        assert_eq!(pg.page_size, 10, "page-size 0 非法，应保留原值（否则算页数等于除零）");
        pg.set_attr("current", "0");
        assert_eq!(pg.current, 1);
    }

    /// 第二道防御（`.max(1)`）：`page_size == 0` 这种「非绑定路径写进去的畸形态」
    /// 也不得让 `clamp_current` 拿到 `max < min`。
    #[test]
    fn page_size_zero_also_yields_one_page() {
        let mut pg = Pagination::new(0.0, 0.0, 400.0, 40.0);
        pg.page_size = 0;
        pg.total = 500;
        assert_eq!(pg.page_count(), 1);
        pg.current = 9;
        pg.clamp_current();
        assert_eq!(pg.current, 1, "拿不到有效页数时只能回退到唯一一页，不得 panic");
    }

    /// 空态的分页条要「像个单页」：有一张页码卡「1」，且总条数照实显示 0。
    /// 框架在 `page_count()` 里兜住后，业务侧不必再把 `Vec::len()` 钳成 `max(1)`——
    /// 钳位会让页面文案变成假数据「共 1 条」（ 表格里那 9 处绕过的根因）。
    #[test]
    fn empty_total_lays_out_as_single_page_with_real_count() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.set_attr("total", "0");
        let els = pg.elements();
        assert!(
            els.iter().any(|e| e.kind == PgCell::Page(1)),
            "空数据也应画出一张第 1 页的页码卡，而不是空白一条"
        );
        assert!(
            els.iter().any(|e| e.text == "共 0 条"),
            "总条数须保持真实的 0，不得被钳成 1"
        );
        pg.set_attr("current", "99");
        assert_eq!(pg.current, 1, "回灌来一个越界页码时夹回唯一一页");
    }

    /// （真机走查发现）：业务命令式写的分页三值必须跨整树重建存活。
    ///
    /// 真机现场：消息中心窗 `on_create` 灌了 total=20 / page-size=15 / current=1，随后动态建窗
    /// 又跑一次 `build_widgets_for_view_sync`（二次整树重建）⇒ 新实例回到 DSL 初值，
    /// 表现为「表格有行、分页条却只剩第 1 页 / 总条数不对」。本门禁钉住快照→回注全链。
    #[test]
    fn imperative_paging_state_survives_rebuild() {
        let mut old = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        old.total = 20;
        old.page_size = 15;
        old.current = 2;
        old.commit_snapshot(); // 业务写完、宿主已按旧值派发过一轮

        let st = old.runtime_state_snapshot(&[]).expect("三项均无绑定，应全数认领");
        let mut fresh = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        assert_eq!((fresh.total, fresh.page_size, fresh.current), (100, 10, 1), "新实例确实是 DSL 初值");
        assert_eq!(fresh.page_count(), 10);

        fresh.restore_runtime_state(st);
        assert_eq!((fresh.total, fresh.page_size, fresh.current), (20, 15, 2));
        assert_eq!(fresh.page_count(), 2, "总数与每页条数一起搬，页数才算得对");
        assert!(
            fresh.snapshot_diff().is_none(),
            "回注不是用户交互，不得留下待派发的 diff（否则重建后首次点击会多派一次 @change）"
        );
    }

    /// 已写 `{{}}` 绑定的那一项归模型所有，不得认领进快照 —— 否则回注会用
    /// 重建前的旧值盖掉绑定重放刚推下来的新值。逐项判据，不是「有一项绑定就整件放弃」。
    #[test]
    fn bound_paging_attrs_are_left_to_the_model() {
        let mut pg = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        pg.total = 20;
        pg.page_size = 15;
        pg.current = 2;

        let all_bound = vec!["total".to_string(), "page-size".to_string(), "current".to_string()];
        assert!(pg.runtime_state_snapshot(&all_bound).is_none(), "三项全绑定 ⇒ 整件无运行期态可搬");

        // 只绑 total：另两项仍是命令式态，必须照搬
        let st = pg
            .runtime_state_snapshot(&["total".to_string()])
            .expect("仍有未绑定项，应交载荷")
            .downcast::<PaginationRuntimeState>()
            .expect("载荷类型应为 PaginationRuntimeState");
        assert!(st.total.is_none(), "total 已绑定，不认领");
        assert_eq!(st.page_size, Some(15));
        assert_eq!(st.current, Some(2));

        // 回注到一件 total 已由绑定重放写成 999 的新实例：total 不被旧值覆盖
        let mut fresh = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        fresh.total = 999;
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.total, 999, "模型刚推下来的值优先");
        assert_eq!((fresh.page_size, fresh.current), (15, 2));
    }

    /// 搬来的页码必须按**搬来的总数**夹取，且 total=0 的空态不得 panic
    ///（与  的 `page_count()` 兜底同口径：至少 1 页）。
    #[test]
    fn restored_current_is_clamped_to_restored_total() {
        let mut old = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        // 畸形态：末页被删空后业务留下越界页码（直写字段、未经 set_attr 夹取）
        old.total = 0;
        old.current = 7;
        let st = old.runtime_state_snapshot(&[]).expect("无绑定，应交载荷");

        let mut fresh = Pagination::new(0.0, 0.0, 1400.0, 40.0);
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.total, 0);
        assert_eq!(fresh.page_count(), 1, "空数据也得有一页");
        assert_eq!(fresh.current, 1, "越界页码按搬来的总数夹回 1，而不是停在第 7 页");
        assert!(fresh.snapshot_diff().is_none());
    }

    /// 分页强调色从运行期 token 表读取，换肤后立即生效；未注册 token 时回落到默认蓝。
    #[test]
    fn pagination_colors_follow_skin_tokens() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved = crate::ui::style_sheet::style_tokens();
        let base = PgColors::resolve();
        assert_eq!(base.primary, crate::theme::get_theme().primary_color, "无 token 时回落主题主色");

        let mut tokens = std::collections::HashMap::new();
        tokens.insert("primary".into(), "#18A058".into());
        tokens.insert("primary-border".into(), "#73cba0".into());
        tokens.insert("primary-light".into(), "#e8f7ef".into());
        tokens.insert("on-primary".into(), "#ffffff".into());
        tokens.insert("surface".into(), "#ffffff".into());
        crate::ui::style_sheet::set_style_tokens(tokens);
        let green = PgColors::resolve();
        assert_eq!(green.primary, Color::rgb(24, 160, 88));
        assert_eq!(green.primary_border, Color::rgb(115, 203, 160));
        assert_eq!(green.primary_light, Color::rgb(232, 247, 239));
        assert_eq!(green.border, base.border, "中性边框不随主色漂移");
        assert_eq!(green.text, base.text, "中性文字不随主色漂移");

        crate::ui::style_sheet::set_style_tokens(saved);
    }
}