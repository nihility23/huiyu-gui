#[cfg(test)]
mod tests {
    use super::*;

    /// 两个矩形 (x,y,w,h) 是否严格不相交（边界接触不算重叠）。
    fn disjoint(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
        a.0 + a.2 <= b.0 + 1e-6
            || b.0 + b.2 <= a.0 + 1e-6
            || a.1 + a.3 <= b.1 + 1e-6
            || b.1 + b.3 <= a.1 + 1e-6
    }

    /// 便捷构造：把若干 `Dock` 包成四边条带锚数组。
    fn edges(docks: &[Dock]) -> Vec<LayerAnchor> {
        docks.iter().map(|d| LayerAnchor::edge(*d)).collect()
    }

    #[test]
    fn content_area_single_left_matches_legacy() {
        // 单条 Left(48) 于 800×600：原点右移 48、宽减 48、高不变 —— 与改造前 content_size+offset 一致。
        let docks = [Dock::Left(48.0)];
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 0.0, 752.0, 600.0));
    }

    #[test]
    fn content_area_left_top_insets_both_axes() {
        // D2 核心：左 + 顶并存，内容在**两轴**同时内缩。
        let docks = [Dock::Left(48.0), Dock::Top(32.0)];
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 32.0, 752.0, 568.0));
    }

    #[test]
    fn content_area_four_edges_accumulates() {
        let docks = [Dock::Left(48.0), Dock::Right(40.0), Dock::Top(32.0), Dock::Bottom(24.0)];
        // dx=ΣLeft=48, dy=ΣTop=32, aw=800-48-40=712, ah=600-32-24=544
        assert_eq!(content_area(&edges(&docks), 800.0, 600.0), (48.0, 32.0, 712.0, 544.0));
    }

    #[test]
    fn single_rail_rect_unchanged_by_resolution() {
        // 单条停靠带时 resolved_rail_rect 应与旧 Dock::rail_rect 完全一致（零回归）。
        for (dock, win) in [
            (Dock::Left(48.0), (800.0f32, 600.0f32)),
            (Dock::Right(48.0), (800.0, 600.0)),
            (Dock::Top(32.0), (800.0, 600.0)),
            (Dock::Bottom(32.0), (800.0, 600.0)),
        ] {
            let all = [dock];
            assert_eq!(
                resolved_rail_rect(&dock, &all, win.0, win.1),
                dock.rail_rect(win.0, win.1),
                "单条 {:?} 落位漂移",
                dock
            );
        }
    }

    #[test]
    fn corner_rail_yields_to_vertical_and_content_is_disjoint() {
        // 左条带 + 顶条带并存：顶带让出左上角（x 从 ΣLeft 起、宽扣左右），
        // 于是 左 rail ⊓ 顶 rail = ∅、二者各自 ⊓ 内容 = ∅，事件双发不会双触发。
        let (w, h) = (800.0f32, 600.0f32);
        let docks = [Dock::Left(48.0), Dock::Top(32.0)];
        let left_rect = resolved_rail_rect(&docks[0], &docks, w, h);
        let top_rect = resolved_rail_rect(&docks[1], &docks, w, h);
        assert_eq!(left_rect, (0.0, 0.0, 48.0, 600.0));
        assert_eq!(top_rect, (48.0, 0.0, 752.0, 32.0));
        assert!(disjoint(left_rect, top_rect), "左/顶条带在角落重叠：{:?} vs {:?}", left_rect, top_rect);

        // 内容矩形 (dx,dy,aw,ah) 与两条 rail 均不相交。
        let (dx, dy, aw, ah) = content_area(&edges(&docks), w, h);
        let content = (dx, dy, aw, ah);
        assert!(disjoint(content, left_rect), "内容与左条带重叠");
        assert!(disjoint(content, top_rect), "内容与顶条带重叠");
    }

    #[test]
    fn content_area_corner_reserves_two_axes() {
        // E1 角落占用：左上角 100×50 使内容原点右移 100、下移 50（过预留整条所触边带）。
        let anchors = [LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 }];
        assert_eq!(content_area(&anchors, 800.0, 600.0), (100.0, 50.0, 700.0, 550.0));
    }

    #[test]
    fn corner_block_yields_to_edge_and_content_is_disjoint() {
        // E1：左条带 + 左上角块并存——角落块内移至左条带之内（x 从 ΣLeft 起），
        // 于是角落块 ⊓ 左 rail = ∅、二者各自 ⊓ 内容 = ∅。
        let (w, h) = (800.0f32, 600.0f32);
        let anchors = [
            LayerAnchor::edge(Dock::Left(48.0)),
            LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 },
        ];
        let left_rect = resolved_rect(&anchors[0], &anchors, w, h);
        let corner_rect = resolved_rect(&anchors[1], &anchors, w, h);
        assert_eq!(left_rect, (0.0, 0.0, 48.0, 600.0));
        // 角落块贴左上并内移：x=ΣLeft=48, y=ΣTop(边带)=0
        assert_eq!(corner_rect, (48.0, 0.0, 100.0, 50.0));
        assert!(disjoint(left_rect, corner_rect), "左条带与角落块重叠：{:?} vs {:?}", left_rect, corner_rect);

        let (dx, dy, aw, ah) = content_area(&anchors, w, h);
        let content = (dx, dy, aw, ah);
        assert!(disjoint(content, left_rect), "内容与左条带重叠");
        assert!(disjoint(content, corner_rect), "内容与角落块重叠");
    }

    // =====  拖拽改停靠位 / 改条带厚度 =====

    #[test]
    fn side_at_picks_nearest_edge() {
        let (w, h) = (800.0f32, 600.0f32);
        assert_eq!(side_at((10.0, 300.0), w, h), DockSide::Left);
        assert_eq!(side_at((790.0, 300.0), w, h), DockSide::Right);
        assert_eq!(side_at((400.0, 8.0), w, h), DockSide::Top);
        assert_eq!(side_at((400.0, 596.0), w, h), DockSide::Bottom);
        // 窗口外（拖出边界）仍归最近边，不因负距离错判
        assert_eq!(side_at((-40.0, 250.0), w, h), DockSide::Left);
        assert_eq!(side_at((900.0, 250.0), w, h), DockSide::Right);
    }

    #[test]
    fn dock_at_uses_given_strip_and_nearest_side() {
        // 与 side_at 同源，仅额外把厚度回填；验证四边各自的 Dock 形态与 strip。
        assert_eq!(dock_at((600.0, 300.0), 800.0, 600.0, 48.0), LayerAnchor::Edge(Dock::Right(48.0)));
        assert_eq!(dock_at((100.0, 560.0), 800.0, 600.0, 120.0), LayerAnchor::Edge(Dock::Bottom(120.0)));
    }

    #[test]
    fn strip_at_measures_from_docked_side_and_clamps() {
        let (w, h) = (800.0f32, 600.0f32);
        let left = LayerAnchor::edge(Dock::Left(48.0));
        // 停靠轴上从所触边量起：释放点 x=180 → 条带宽 180
        assert_eq!(strip_at(&left, (180.0, 300.0), w, h), Some(180.0));
        // 右停靠从右边量：x=650 → 宽 150
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Right(48.0)), (650.0, 300.0), w, h), Some(150.0));
        // 顶/底停靠沿 y 量
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Top(32.0)), (400.0, 200.0), w, h), Some(200.0));
        assert_eq!(strip_at(&LayerAnchor::edge(Dock::Bottom(32.0)), (400.0, 400.0), w, h), Some(200.0));
        // 夹住下限与上限（不超 MIN_STRIP、不吃掉整窗）
        assert_eq!(strip_at(&left, (2.0, 300.0), w, h), Some(MIN_STRIP));
        assert_eq!(strip_at(&left, (5000.0, 300.0), w, h), Some(w - MIN_STRIP));
        // 角落块无条带语义
        let corner = LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 };
        assert_eq!(strip_at(&corner, (200.0, 200.0), w, h), None);
    }

    #[test]
    fn re_anchor_and_set_strip_keep_both_tables_in_sync() {
        // 取专属 ui_name 避免与其它并行用例互干扰（全局表为进程级）。
        let name = "ui/c3-dock-sync";
        set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Left(48.0))));
        // 未构建时 re_anchor 仅改规格（命中→ true）
        assert!(re_anchor(name, LayerAnchor::edge(Dock::Bottom(120.0))));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Bottom(120.0))));
        assert!(specs().iter().any(|(n, a)| n == name && *a == LayerAnchor::edge(Dock::Bottom(120.0))));
        // 构建后两张表都要跟着改
        set_built(PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0, view_id: 900_001, ui_name: name.to_string(), anchor: LayerAnchor::edge(Dock::Bottom(120.0)) });
        assert!(set_strip(name, 200.0));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Bottom(200.0))));
        assert!(
            currents().iter().any(|l| l.ui_name == name && l.anchor == LayerAnchor::edge(Dock::Bottom(200.0))),
            "已构建实例的锚未同步"
        );
        // 未登记的层：两个入口均返回 false（不静默新建）
        assert!(!re_anchor("ui/c3-not-registered", LayerAnchor::edge(Dock::Left(48.0))));
        assert!(!set_strip("ui/c3-not-registered", 64.0));
    }

    #[test]
    fn apply_layer_drag_moves_and_resizes_then_reports_change() {
        let (w, h) = (800.0f32, 600.0f32);
        let name = "ui/c3-apply";
        set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));

        // Move：拖到窗口右侧 → 改靠右停靠，厚度沿用 48
        let move_req = LayerDragRequest { ui_name: name.to_string(), mode: LayerHandleMode::Move, x: 760.0, y: 300.0 };
        assert!(apply_layer_drag(&move_req, w, h));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Right(48.0))));
        // 同一侧再拖 → 未换边，不算变化（避免无谓整树重建）
        assert!(!apply_layer_drag(&move_req, w, h));

        // Resize：停靠轴上 x=700 → 右停靠条带宽 100
        let resize_req = LayerDragRequest { ui_name: name.to_string(), mode: LayerHandleMode::Resize, x: 700.0, y: 300.0 };
        assert!(apply_layer_drag(&resize_req, w, h));
        assert_eq!(anchor_of(name), Some(LayerAnchor::edge(Dock::Right(100.0))));
        // 同位置再拖 → 厚度未变，不算变化
        assert!(!apply_layer_drag(&resize_req, w, h));
        // 角落块不参与 Resize
        let corner_name = "ui/c3-corner";
        set_anchor(corner_name, LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 });
        let corner_req = LayerDragRequest { ui_name: corner_name.to_string(), mode: LayerHandleMode::Resize, x: 300.0, y: 300.0 };
        assert!(!apply_layer_drag(&corner_req, w, h));
        // 未知层 → false
        let ghost = LayerDragRequest { ui_name: "ui/c3-ghost".to_string(), mode: LayerHandleMode::Move, x: 10.0, y: 10.0 };
        assert!(!apply_layer_drag(&ghost, w, h));
    }

    // =====  组 覆盖式（overlay）F1/F2/F3 =====

    #[test]
    fn content_area_ignores_overlay_anchors() {
        // F1：覆盖层不让位——纯覆盖时内容铺满整窗；与贴边锚并存时内缩只由边带贡献。
        let ov = LayerAnchor::overlay(0.0, 0.0, f32::INFINITY, 32.0);
        assert_eq!(content_area(&[ov], 800.0, 600.0), (0.0, 0.0, 800.0, 600.0));
        let anchors = [LayerAnchor::edge(Dock::Left(48.0)), ov];
        assert_eq!(content_area(&anchors, 800.0, 600.0), (48.0, 0.0, 752.0, 600.0));
    }

    #[test]
    fn resolved_rect_overlay_stretches_and_clamps() {
        let (w, h) = (800.0f32, 600.0f32);
        // 固定矩形原样返回（与所有其它锚无关，不参与让角/内移推算）。
        let fixed = LayerAnchor::overlay(120.0, 80.0, 200.0, 60.0);
        assert_eq!(resolved_rect(&fixed, &[], w, h), (120.0, 80.0, 200.0, 60.0));
        // 全宽顶条：w=INFINITY 沿横轴铺满剩余窗口。
        let top = LayerAnchor::overlay(0.0, 0.0, f32::INFINITY, 32.0);
        assert_eq!(resolved_rect(&top, &[], w, h), (0.0, 0.0, 800.0, 32.0));
        // 越界夹住：超出右/下边裁剪到窗口内；负原点钉到 0。
        let over = LayerAnchor::overlay(700.0, 560.0, 300.0, 200.0);
        assert_eq!(resolved_rect(&over, &[], w, h), (700.0, 560.0, 100.0, 40.0));
        let neg = LayerAnchor::overlay(-40.0, -10.0, 100.0, 50.0);
        assert_eq!(resolved_rect(&neg, &[], w, h), (0.0, 0.0, 100.0, 50.0));
    }

    #[test]
    fn overlay_may_overlap_edge_rail_geometry() {
        // F2 验收几何前提：顶部全宽覆盖条与左贴边条带**必然重叠**（旧不相交模型无法表达），
        // 而内容内缩仍只由左条带决定——两形态同屏自洽共存。
        let (w, h) = (800.0f32, 600.0f32);
        let anchors = [LayerAnchor::edge(Dock::Left(48.0)), LayerAnchor::overlay(0.0, 0.0, f32::INFINITY, 32.0)];
        let left = resolved_rect(&anchors[0], &anchors, w, h);
        let top = resolved_rect(&anchors[1], &anchors, w, h);
        assert!(!disjoint(left, top), "顶覆盖条应跨过左贴边条带（打破不相交前提）");
        let (dx, dy, aw, ah) = content_area(&anchors, w, h);
        assert_eq!((dx, dy, aw, ah), (48.0, 0.0, 752.0, 600.0));
    }

    #[test]
    fn strategy_of_maps_anchor_forms() {
        // F2/F3：策略完全由锚声明形态推导，无需额外开关。
        assert_eq!(strategy_of(&LayerAnchor::edge(Dock::Left(48.0))), LayerEventStrategy::DualFire);
        assert_eq!(
            strategy_of(&LayerAnchor::Corner { corner: Corner::TopLeft, w: 100.0, h: 50.0 }),
            LayerEventStrategy::DualFire
        );
        assert_eq!(strategy_of(&LayerAnchor::overlay(0.0, 0.0, 100.0, 50.0)), LayerEventStrategy::Exclusive);
        assert_eq!(
            strategy_of(&LayerAnchor::overlay_pass(0.0, 0.0, 100.0, 50.0, LayerPass::Passthrough)),
            LayerEventStrategy::Ignored
        );
    }

    #[test]
    fn blocking_overlay_hit_picks_topmost_and_skips_passthrough() {
        // 取专属 id/矩形互不重叠，避免与其它并行用例在全局实例表上互干扰。
        let lower = PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0,
            view_id: 918_001,
            ui_name: "ui/f-hit-lower".to_string(),
            anchor: LayerAnchor::overlay(10.0, 10.0, 100.0, 50.0),
        };
        let upper = PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0,
            view_id: 918_002,
            ui_name: "ui/f-hit-upper".to_string(),
            anchor: LayerAnchor::overlay(60.0, 30.0, 150.0, 60.0),
        };
        let decoy = PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0,
            view_id: 918_003,
            ui_name: "ui/f-hit-passthru".to_string(),
            anchor: LayerAnchor::overlay_pass(400.0, 400.0, 100.0, 100.0, LayerPass::Passthrough),
        };
        set_built(lower.clone());
        set_built(upper);
        set_built(decoy);

        // 重叠区：后构建者在上层（与 overlay_hit_test 同向）。
        assert_eq!(blocking_overlay_hit(80.0, 40.0, 800.0, 600.0), Some(918_002));
        // 仅下层矩形内。
        assert_eq!(blocking_overlay_hit(30.0, 20.0, 800.0, 600.0), Some(918_001));
        // 穿透型矩形内：不吃鼠标 → None（F3）。
        assert_eq!(blocking_overlay_hit(450.0, 450.0, 800.0, 600.0), None);
        // 全部矩形外 → None。
        assert_eq!(blocking_overlay_hit(780.0, 580.0, 800.0, 600.0), None);
    }

    #[test]
    fn event_recipient_ids_excludes_passthrough_overlay() {
        let edge_id = 918_101;
        let block_id = 918_102;
        let pass_id = 918_103;
        set_built(PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0, view_id: edge_id, ui_name: "ui/f-recv-edge".to_string(), anchor: LayerAnchor::edge(Dock::Right(40.0)) });
        set_built(PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0, view_id: block_id, ui_name: "ui/f-recv-block".to_string(), anchor: LayerAnchor::overlay(600.0, 0.0, 60.0, 300.0) });
        set_built(PersistentLayer { window: 0, win_w: 800.0, win_h: 600.0,
            view_id: pass_id,
            ui_name: "ui/f-recv-pass".to_string(),
            anchor: LayerAnchor::overlay_pass(600.0, 320.0, 60.0, 100.0, LayerPass::Passthrough),
        });
        let ids = event_recipient_ids();
        // 贴边与拦截覆盖都收得到双发；装饰穿透永不参与。
        assert!(ids.contains(&edge_id), "贴边锚被误剔除");
        assert!(ids.contains(&block_id), "拦截覆盖层被误剔除");
        assert!(!ids.contains(&pass_id), "穿透装饰层不应接收事件");
    }

    // ===== 常驻层门控保留（进程级 + 窗口级） =====

    /// 串行化**碰进程级 `RETENTION` 表**的单测：该表是全局静态，并行改/读会彼此串味。
    /// 窗口级表按 `window_id` 分槽、用例各用独占 id，本身无需串行；但凡是「回落全局」的断言
    /// 都必须持本锁并把全局表钉到已知值，否则同批并跑的 `retention_global_setters_roundtrip`
    /// 把表临时改成 `Only(["ui/x"])` 时，那条断言会隔次失败（典型 flaky）。
    static RETENTION_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 取串行锁；中毒（他用例 panic 留污）也继续跑——全局表最坏是脏值，不靠锁保证正确性。
    fn pin_global_retention() -> std::sync::MutexGuard<'static, ()> {
        RETENTION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn retention_policy_retains_pure() {
        // 纯函数判定，不触全局状态——并行安全。
        let all = RetentionPolicy::All;
        assert!(all.retains("ui/any"));
        assert!(all.retains(""));

        let only = RetentionPolicy::Only(vec!["ui/home".to_string(), "ui/settings".to_string()]);
        assert!(only.retains("ui/home"));
        assert!(only.retains("ui/settings"));
        assert!(!only.retains("ui/other"));
        // 空白名单 = 全部隐藏。
        assert!(!RetentionPolicy::Only(vec![]).retains("ui/home"));

        let except = RetentionPolicy::Except(vec!["ui/login".to_string()]);
        assert!(!except.retains("ui/login"));
        assert!(except.retains("ui/home"));
        // 空黑名单 = 全部显示。
        assert!(RetentionPolicy::Except(vec![]).retains("ui/home"));
    }

    #[test]
    fn retention_global_setters_roundtrip() {
        // 进程级全局：串行在本单测内顺序验证 Only→Except→clear，收尾恢复 All 避免污染其它测试。
        let _pin = pin_global_retention();
        set_retain_only(&["ui/x"]);
        assert!(is_retained_for(None, "ui/x"));
        assert!(!is_retained_for(None, "ui/y"));
        // 未做窗口级登记的窗口⇒ 与 `None` 同口径（改造前语义）。
        assert!(is_retained_for(Some(9_199_001), "ui/x"), "未登记窗口应回落进程级策略");
        assert!(!is_retained_for(Some(9_199_001), "ui/y"));

        set_retain_except(&["ui/x"]); // 覆盖前一条 Only（互斥、后设覆盖先设）
        assert!(!is_retained_for(None, "ui/x"));
        assert!(is_retained_for(None, "ui/y"));

        clear_retention();
        assert!(is_retained_for(None, "ui/x"));
        assert!(is_retained_for(None, "任意界面"));
        // 兜底再清一次，确保离开时为 All。
        clear_retention();
    }

    #[test]
    fn window_retention_overrides_global_only_for_that_window() {
        // 窗口级门控三件事：只影响登记过的那一窗、对全局是「覆盖」而非「求交」、摘除后回落。
        let _pin = pin_global_retention();
        clear_retention(); // 把进程级表钉为 All，下面的「回落」断言才有确定基准

        // 三个 id 为本用例独占（窗口级表按 id 分槽 ⇒ 与并跑用例互不干扰）。
        let (w_hidden, w_only, w_fresh) = (9_100_001u64, 9_100_002u64, 9_100_003u64);

        // ① 整窗关掉：该窗任何页面都不显示 rail，与他窗、与全局 All 并存。
        set_retained_for_window(w_hidden, false);
        assert!(!is_retained_for(Some(w_hidden), "ui/any"), "整窗关闭应压过全局 All");
        assert_eq!(window_retention(w_hidden), Some(RetentionPolicy::Only(vec![])));

        // ② 按页细控：窗口级白名单。
        set_retain_only_for_window(w_only, &["ui/home"]);
        assert!(is_retained_for(Some(w_only), "ui/home"));
        assert!(!is_retained_for(Some(w_only), "ui/other"));

        // ③ 未登记窗口与 `None`：走全局（此刻已钉为 All）。
        assert!(is_retained_for(Some(w_fresh), "ui/anything"));
        assert!(is_retained_for(None, "ui/anything"));
        assert_eq!(window_retention(w_fresh), None, "未登记窗口不应凭空产生策略");

        // ④ 同一张表内后设覆盖先设（窗口级白 → 黑）。
        set_retain_except_for_window(w_only, &["ui/home"]);
        assert!(!is_retained_for(Some(w_only), "ui/home"), "后设的窗口级黑名单应覆盖前一条窗口级白名单");
        assert!(is_retained_for(Some(w_only), "ui/other"));

        // ⑤ 逐窗摘除 ⇒ 回落全局；整表清空 ⇒ 供热重载重置。
        clear_retention_for_window(w_only);
        assert!(is_retained_for(Some(w_only), "ui/home"), "摘除后应回落全局 All");
        clear_all_window_retention();
        assert!(is_retained_for(Some(w_hidden), "ui/home"), "clear_all_window_retention 应摘掉全部窗口级条目");

        // 收尾恢复默认态，避免污染其它测试。
        clear_retention();
    }

    #[test]
    fn retained_view_gate_defaults_true_for_unregistered_view() {
        // 零回归护栏：视图未注册（解析不到 ui_name）时门控恒为「保留」，与引入本特性前一致。
        // 本断言不依赖 RETENTION 取值（未注册即 unwrap_or(true)），与并行改全局的用例互不干扰。
        // 窗口反查对未注册 id 必然落空（全程 `try_*`、不阻塞）⇒ 降级走全局，同样不影响结论。
        use crate::ui::widget_factory::WidgetFactory;
        let unregistered = u64::MAX;
        assert!(WidgetFactory::is_persistent_retained_for_view(None, unregistered));
        assert!(WidgetFactory::is_persistent_retained_for_view(Some(9_300_001), unregistered));
    }

    /// **启动窗**的内容视图必须按**来源 `.ui` 路径**登记 `ui_name`。
    ///
    /// 本用例是消费端门禁：把各平台 `load_ui`（盖印来源名）+ `resumed`（分两轴登记）的口径在此复刻一遍，
    /// 断言「名单里写 `.ui` 路径」与「启动页实际登记的键」落在同一根轴上——改造前登记的是**窗口标题**，
    /// 于是业务写在名单里的 `"ui/login"` 永远命中不到启动页（只能别扭地把标题串也塞进名单）。
    // 测试串行锁：故意跨 await 持有以隔离进程级常驻层全局状态，所有用例按同一顺序获取，不构成死锁
    #[allow(clippy::await_holding_lock)]
    #[tokio::test]
    async fn startup_view_gate_addresses_content_by_source_ui_name() {
        use crate::ui::widget_factory::WidgetFactory;
        use huiyu_gui_ui::tree::locate::locate_multi_window;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // 名单是进程级全局表 ⇒ 持串行锁；窗口 id 另取本用例独占值。
        let _pin = pin_global_retention();
        clear_retention();
        let window = 9_300_101u64;

        // 启动视图：根为 `Window` 且**标题与 `.ui` 文件名完全不同**（正是踩坑的形态）。
        let title = "心电信息管理系统";
        let source = "ui/__test_m56_login";
        let dsl = format!(
            "Window {{ title: \"{title}\"; width: 1280; height: 800; VLayout {{ Label {{ text: \"登录\" }} }} }}"
        );
        let tree = parse_layout(&dsl);
        let mut defs = locate_multi_window(&tree).windows;
        assert_eq!(defs.len(), 1, "单 `Window` 根应产出一条窗口定义");

        // ① 未盖印（拿不到来源名的调用点）⇒ 回落标题，与改造前逐字一致（零回归护栏）。
        assert_eq!(defs[0].view_ui_name(), title);

        // ② 盖印来源名 ⇒ 登记键改用 `.ui` 路径，标题只留在 `view_name`。
        defs[0].ui_name = source.to_string();
        assert_eq!(defs[0].view_ui_name(), source);

        let def = &defs[0];
        let view_id = WidgetFactory::register_view_with_components(
            def.config.title.clone(),
            def.view_ui_name().to_string(),
            def.components.clone(),
            def.layouts.clone(),
        )
        .await;
        assert_eq!(WidgetFactory::view_ui_name(view_id).as_deref(), Some(source));

        // ③ 黑名单写 `.ui` 路径 ⇒ 命中启动页（rail 不显示）。
        WidgetFactory::exclude_persistent_on(&[source]);
        assert!(
            !WidgetFactory::is_persistent_retained_for_view(Some(window), view_id),
            "按 `.ui` 路径排除应命中启动视图"
        );
        WidgetFactory::clear_persistent_retention();

        // ④ 黑名单只写标题 ⇒ 不再命中（标题已不再是寻址键）。
        WidgetFactory::exclude_persistent_on(&[title]);
        assert!(
            WidgetFactory::is_persistent_retained_for_view(Some(window), view_id),
            "标题冒充 `ui_name` 的旧口径应已废止"
        );

        // 收尾：注销视图并复位策略，避免污染同批并跑的其它用例。
        WidgetFactory::clear_persistent_retention();
        WidgetFactory::unregister_view(view_id).await;
        clear_retention();
    }

    /// `.ui` 里的 `persistent-layer` 声明插在进程级名单之前。
    ///
    /// 钉住五件事：
    /// ① 页面自述 `none` 压过「名单里没它 ⇒ 该显示」的进程级策略（改造前只能靠
    /// `exclude_persistent_on` 逐字列名，漏一个就多一条凭空顶栏、内容整体下移一个条带）；
    /// ② 页面自述 `all` 压过把它列进黑名单的进程级策略（页面说了算，是有意的优先级）；
    /// ③ 窗口级显式登记仍压过 DSL（最具体的一层仍是运行期按窗覆盖）；
    /// ④ 声明随解析回报，**删掉那一行**后下一次装载即摘除（否则「改了 .ui 也不生效」）；
    /// ⑤ 缓存命中分支同样回报（同一 `.ui` 再开一个窗时可能只走那条路径）。
    ///
    /// 本用例只往 `DSL_RETENTION` 写 `ui/__test_m59_dialog` 这一个独占键，收尾整表清空：
    /// 除本用例（经 `parse_layout_cached`）外没有谁会往该表写条目。
    #[test]
    fn dsl_persistent_layer_switch_beats_process_list() {
        use crate::ui::parse_cache::parse_layout_cached;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // DSL 表与进程级名单同域串行：任何“回落名单”的断言都需要名单被钉为已知值。
        let _pin = pin_global_retention();
        clear_retention();
        clear_dsl_retention();

        let name = "ui/__test_m59_dialog";
        let window = 9_400_001u64;

        // ① `none`：解析即回报 ⇒ 即使进程级白名单把它列为「要显示」，仍不叠。
        parse_layout_cached(name, "Window { persistent-layer: none; width: 400; height: 300 }");
        assert_eq!(dsl_retention_of(name), Some(false), "DSL 声明应由解析路径自动回报");
        set_retain_only(&[name]);
        assert!(!is_retained_for(None, name), "页面自述 none 应压过进程级白名单");
        assert!(!is_retained_for(Some(window), name), "未做窗口级登记的窗同样听页面的");
        clear_retention();
        assert!(!is_retained_for(None, name), "进程级默认 All 也应被 none 压过");

        // ② `all`：反向压过黑名单。
        parse_layout_cached(name, "Window { persistent-layer: all; width: 400; height: 300 }");
        assert_eq!(dsl_retention_of(name), Some(true));
        set_retain_except(&[name]);
        assert!(is_retained_for(None, name), "页面自述 all 应压过进程级黑名单");
        clear_retention();

        // ③ 窗口级仍是最具体的一层：整窗关掉 ⇒ DSL `all` 也让位；他窗不受影响。
        set_retained_for_window(window, false);
        assert!(!is_retained_for(Some(window), name), "窗口级登记应压过 DSL 声明");
        assert!(is_retained_for(Some(window + 1), name), "未登记的窗不该被他窗策略拖走");
        clear_all_window_retention();

        // ④ 别名 `dialog: true` 等价 none；内容里没有声明时条目必须被摘除，回到运行期门控。
        parse_layout_cached(name, "Window { dialog: true; width: 400; height: 300 }");
        assert_eq!(dsl_retention_of(name), Some(false), "dialog: true 应是 persistent-layer: none 的别名");
        parse_layout_cached(name, "Window { width: 400; height: 300 }");
        assert_eq!(dsl_retention_of(name), None, "删掉 DSL 那一行后应回到运行期门控（零回归口径）");
        assert!(is_retained_for(None, name));

        // ⑤ 同一内容再装一次 ⇒ 只剩缓存命中分支，声明同样要在。
        parse_layout_cached(name, "Window { persistent-layer: none; width: 400; height: 300 }");
        let (_, was_cached) = parse_layout_cached(name, "Window { persistent-layer: none; width: 400; height: 300 }");
        assert!(was_cached, "同内容二次解析应命中缓存");
        assert_eq!(dsl_retention_of(name), Some(false), "命中分支同样要回报声明");

        // 空界面名（手拼裸 DSL、测试内解析）不入库，避免凭空产生一个空键。
        declare_dsl_retention("", &parse_layout("Window { persistent-layer: none }"));
        assert_eq!(dsl_retention_of(""), None, "无界面名时不得写入声明表");

        // 收尾：三张表都恢复默认，别污染同批并跑的其它用例。
        clear_dsl_retention();
        clear_all_window_retention();
        clear_retention();
    }

    /// `rail-visible` 声明的**回报 / 摘除 / 回收**三段口径。
    ///
    /// 钉住四件事：
    /// ① 只有**绑定形态**入表（`{{…}}`、两个别名、反引号模板），字面量按未声明处理——
    /// 「形态写错」必须显式失效，而不是被当成恒真/恒假悄悄改变显隐默认；
    /// ② 入表即置起 [`HAS_RAIL_BINDING`]（接线点靠它做零成本短路），且与静态开关
    /// `persistent-layer` 各写各的表、互不遮蔽（正交共存）；
    /// ③ 删掉那一行 ⇒ 条目摘除，**并且**该页在各窗的运行期覆盖一并回收——绑定是
    /// [`RUNTIME_VISIBILITY`] 的写入者而静态声明从不写它，不做这步就交还不了三层策略：
    /// rail 会永久停在绑定最后一次求出的显隐态（「改了 .ui 也不生效」的老坑换个形态复发）；
    /// ④ 空界面名不入库（同静态声明口径）。
    #[test]
    fn rail_visible_binding_declaration_roundtrip_reclaims_runtime_override() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // 与 DSL 表 / 进程级名单同域 ⇒ 串行 + 起手整表清空（本用例只往独占键 ui/__test_m89_* 写）。
        let _pin = pin_global_retention();
        clear_retention();
        clear_dsl_retention();

        let name = "ui/__test_m89_bind";
        let window = 9_600_001u64;
        let declare = |dsl: &str| declare_dsl_retention(name, &parse_layout(dsl));

        // ① 非绑定形态：字面量 / 双引号静态串 ⇒ 不入表
        declare("Window { rail-visible: true }");
        assert_eq!(rail_visible_expr_of(name), None, "布尔字面量不是绑定，不得进声明表");
        declare("Window { rail-visible: \"rows\" }");
        assert_eq!(rail_visible_expr_of(name), None, "双引号串是静态文本、不是绑定");

        // ①' 绑定形态归一为带 `{{}}` 的原文（纯字段 / 比较式 / 两个别名 / 反引号模板）
        declare("Window { rail-visible: {{rows}} }");
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{rows}}"));
        declare("Window { rail-visible: {{ rows > 0 }} }");
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{rows > 0}}"), "表达式原文不得被预求值或改写");
        declare("Window { rail_visible: {{has_data}} }");
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{has_data}}"), "下划线别名应等价");
        declare("Window { persistent-layer-visible: {{rows}} }");
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{rows}}"), "全称别名应等价");
        declare("Window { rail-visible: `{{flag}}` }");
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{flag}}"), "反引号模板原样入表");
        assert!(has_rail_binding(), "声明入表即应置起接线点的零成本护栏");

        // ② 与静态开关正交：两类声明同一次回报里各写各的表，谁也不盖谁
        declare("Window { persistent-layer: none; rail-visible: {{rows}} }");
        assert_eq!(dsl_retention_of(name), Some(false));
        assert_eq!(rail_visible_expr_of(name).as_deref(), Some("{{rows}}"));

        // ③ 绑定摘除 ⇒ 该页在**各窗**的运行期覆盖同时回收，判定回落登记制策略
        set_runtime_visible(window, name, false);
        set_runtime_visible(window + 1, name, false);
        assert_eq!(runtime_visible_of(window, name), Some(false));
        declare("Window { persistent-layer: none; }");
        assert_eq!(rail_visible_expr_of(name), None, "删掉绑定那一行后条目应摘除");
        assert_eq!(dsl_retention_of(name), Some(false), "同一次回报里静态声明仍应照常写入");
        assert_eq!(runtime_visible_of(window, name), None, "绑定摘除应回收该页在各窗的运行期覆盖");
        assert_eq!(runtime_visible_of(window + 1, name), None, "回收不得只盯着发起登记的那一窗");
        assert!(!is_retained_for(Some(window), name), "回收后回落 DSL none，而不是停在被回收的覆盖值");

        // ④ 无界面名（手拼裸 DSL、测试内解析）不入库，避免凭空产生一个空键
        declare_dsl_retention("", &parse_layout("Window { rail-visible: {{rows}} }"));
        assert_eq!(rail_visible_expr_of(""), None);

        // 收尾：本用例动过的表全部恢复默认，别污染同批并跑的其它用例。
        // （HAS_RAIL_BINDING 只增不减是有意口径，见静态定义处注释，故不在此复位。）
        clear_dsl_retention();
        clear_runtime_visibility_for_window(window);
        clear_runtime_visibility_for_window(window + 1);
        clear_retention();
    }

    /// **运行期按页显隐**覆盖排在四层短路的**最高优先**，
    /// 且可逐条摘除 / 整窗回收回落登记制策略。
    ///
    /// 钉住五件事：
    /// ① 覆盖 `false` 压过窗口级「整窗都显示」（`set_retained_for_window(w, true)`）；
    /// ② 覆盖 `true` 压过界面级 DSL `persistent-layer: none`；
    /// ③ [`clear_runtime_visible`] 摘单条 ⇒ 判定交还给下一层（此处 DSL none 重新生效）；
    /// ④ 覆盖只钉「该窗 × 该页」：他窗、它页一律不受打扰；
    /// ⑤ [`clear_runtime_visibility_for_window`] 整窗回收（destroy_window 同款）⇒ 该窗回落窗口级策略。
    #[test]
    fn runtime_visible_override_beats_all_policy_layers() {
        // 触到进程级名单、窗口级表与 DSL 表 ⇒ 与其余改全局（含 dsl_…_beats_process_list 的
        // 整表清空）的用例串行；pin 必须**第一句**取，否则并发清表会击穿本用例的 DSL 条目。
        let _pin = pin_global_retention();
        clear_retention();

        let window = 9_500_001u64;
        let name = "ui/__test_m87_home";

        // 基线：三层均未登记 ⇒ 默认全显。
        assert!(is_retained_for(Some(window), name));

        // ① 运行期收起：压过窗口级「整窗都显示」。
        set_retained_for_window(window, true);
        set_runtime_visible(window, name, false);
        assert!(!is_retained_for(Some(window), name), "运行期 false 应压过窗口级策略");

        // ② 运行期展开：压过界面级 DSL `none`。
        DSL_RETENTION
            .write()
            .unwrap()
            .insert(name.to_string(), false);
        set_runtime_visible(window, name, true);
        assert!(is_retained_for(Some(window), name), "运行期 true 应压过 DSL 声明");
        assert_eq!(runtime_visible_of(window, name), Some(true));

        // ③ 摘除单条 ⇒ 交还下一层。先摘掉 ① 登记的窗口级 All（它本就一直压着 DSL，短路序
        // 窗口级 ＞ DSL），此时页面自述 DSL `none` 才轮到生效。
        clear_retention_for_window(window);
        clear_runtime_visible(window, name);
        assert_eq!(runtime_visible_of(window, name), None);
        assert!(!is_retained_for(Some(window), name), "摘除后应回落 DSL 声明");
        // DSL 条目使命完成，先摘掉——下面 ④⑤ 的「回落显示」断言不该被页面自述 none 干扰。
        DSL_RETENTION.write().unwrap().remove(name);

        // ④ 只钉「该窗 × 该页」：他窗 / 它页不受打扰。
        set_runtime_visible(window, name, false);
        assert!(is_retained_for(Some(window + 1), name), "他窗不受本窗覆盖牵连");
        assert!(
            is_retained_for(Some(window), "ui/__test_m87_other"),
            "同窗它页不受本页覆盖牵连"
        );

        // ⑤ 整窗回收 ⇒ 回落下一层登记制策略：重登窗口级 All 后回收运行期覆盖，判定应翻回显示。
        set_retained_for_window(window, true);
        clear_runtime_visibility_for_window(window);
        assert!(
            is_retained_for(Some(window), name),
            "整窗回收后应回落窗口级 All（运行期覆盖不留残条）"
        );

        // 收尾：本用例动过的表全部恢复，别污染同批并跑的其它用例。
        DSL_RETENTION.write().unwrap().remove(name);
        clear_retention_for_window(window);
        clear_retention();
    }

    /// `WidgetFactory::set_persistent_visible` 端到端——
    /// 按「窗 × 内容视图」登记覆盖、判定即时翻转、重复同值幂等、摘除后回落默认策略。
    ///
    /// 无头单测里视图拿不到真实窗口尺寸（`relayout_persistent_layers` 会在 0 尺寸处早退），
    /// 故本用例钉的是**门控登记与判定链**；重排 + 全量渲染的落地链与  把手拖拽
    /// 共用同一条 `relayout_persistent_layers` 通路（那边已有真机走查记录）。
    // 测试串行锁：故意跨 await 持有以隔离进程级常驻层全局状态，所有用例按同一顺序获取，不构成死锁
    #[allow(clippy::await_holding_lock)]
    #[tokio::test]
    async fn set_persistent_visible_api_flips_gate_per_window_view() {
        use crate::ui::widget_factory::WidgetFactory;
        use huiyu_gui_ui::tree::locate::locate_multi_window;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let _pin = pin_global_retention();
        clear_retention();
        let window = 9_500_101u64;
        let name = "ui/__test_m87_content";

        let dsl = "Window { width: 800; height: 600; VLayout { Label { text: \"内容\" } } }";
        let tree = parse_layout(dsl);
        let defs = locate_multi_window(&tree).windows;
        assert_eq!(defs.len(), 1);
        let view_id = WidgetFactory::register_view_with_components(
            "m87".to_string(),
            name.to_string(),
            defs[0].components.clone(),
            defs[0].layouts.clone(),
        )
        .await;

        // 基线：未覆盖 ⇒ 显示。
        assert!(WidgetFactory::is_persistent_retained_for_view(Some(window), view_id));

        // 收起：调用成功且判定**即时**翻转（同帧可见，不等下一次导航/resize）。
        assert!(WidgetFactory::set_persistent_visible(Some(window), view_id, false).await);
        assert!(!WidgetFactory::is_persistent_retained_for_view(Some(window), view_id));
        assert_eq!(runtime_visible_of(window, name), Some(false));

        // 重复同值：幂等成功，不报错也不残留额外状态。
        assert!(WidgetFactory::set_persistent_visible(Some(window), view_id, false).await);
        assert_eq!(runtime_visible_of(window, name), Some(false));

        // 展开：判定翻回 true。
        assert!(WidgetFactory::set_persistent_visible(Some(window), view_id, true).await);
        assert!(WidgetFactory::is_persistent_retained_for_view(Some(window), view_id));

        // 摘除覆盖 ⇒ 交还三层策略（此刻进程级为默认 All ⇒ 显示）。
        clear_runtime_visible(window, name);
        assert!(WidgetFactory::is_persistent_retained_for_view(Some(window), view_id));

        // 未注册视图：解析不到 ui_name ⇒ 如实返回 false、不写入任何覆盖。
        assert!(!WidgetFactory::set_persistent_visible(Some(window + 1), u64::MAX, false).await);

        // 收尾。
        WidgetFactory::unregister_view(view_id).await;
        clear_runtime_visibility_for_window(window);
        clear_retention();
    }
}
#[cfg(test)]
mod per_window_tests {
    use super::*;

    #[test]
    fn same_rail_isolated_geometry_events_drag_and_lifecycle() {
        let (a, b) = (94_100_001, 94_100_002);
        let make = |window, view_id, win_w, win_h| PersistentLayer {
            window, view_id, win_w, win_h,
            ui_name: "ui/m40-isolated".into(),
            anchor: LayerAnchor::edge(Dock::Right(48.0)),
        };
        set_built(make(a, 94_200_001, 800.0, 600.0));
        set_built(make(b, 94_200_002, 1200.0, 900.0));
        let before_b = built_for(Some(b))[0].clone();
        assert_eq!(event_recipient_ids_for(Some(a)), vec![94_200_001]);
        assert_eq!(window_of(94_200_002), Some(b));
        assert!(built_for(None).iter().any(|l| l.view_id == 94_200_001));
        assert!(built_for(None).iter().any(|l| l.view_id == 94_200_002));
        update_window_size(a, 640.0, 480.0);
        assert!(re_anchor_for(Some(a), "ui/m40-isolated", LayerAnchor::edge(Dock::Left(80.0))));
        let after_b = built_for(Some(b))[0].clone();
        assert_eq!((after_b.view_id, after_b.window, after_b.win_w, after_b.win_h, after_b.anchor),
                   (before_b.view_id, before_b.window, before_b.win_w, before_b.win_h, before_b.anchor));
        assert_eq!(resolved_rect(&after_b.anchor, &anchors_for(Some(b)), after_b.win_w, after_b.win_h), (1152.0, 0.0, 48.0, 900.0));
        assert_eq!(take_built_ids_for(a), vec![94_200_001]);
        assert!(!is_persistent(94_200_001));
        assert!(is_persistent(94_200_002));
        assert_eq!(take_built_ids_for(b), vec![94_200_002]);
    }

    #[test]
    fn overlay_hit_uses_owner_size_and_never_routes_to_another_window() {
        let (a, b) = (94_100_003, 94_100_004);
        for (window, view_id, win_w) in [(a, 94_200_003, 400.0), (b, 94_200_004, 800.0)] {
            set_built(PersistentLayer { window, view_id, win_w, win_h: 300.0,
                ui_name: "ui/m40-overlay".into(), anchor: LayerAnchor::overlay(10.0, 10.0, 50.0, 50.0) });
        }
        assert_eq!(blocking_overlay_hit_for(Some(a), 20.0, 20.0), Some(94_200_003));
        assert_eq!(blocking_overlay_hit_for(Some(b), 20.0, 20.0), Some(94_200_004));
        assert_eq!(blocking_overlay_hit_for(Some(94_100_005), 20.0, 20.0), None);
        take_built_ids_for(a);
        take_built_ids_for(b);
    }

    struct WindowRail;
    impl crate::event::callback::CallbackHandler for WindowRail {}
    impl crate::ui::view::View for WindowRail {
        fn get_ui_name(&self) -> &str { "ui/__m40_rail" }
        fn get_ui_content(&self) -> &str { r#"VLayout { width: match_parent height: match_parent Button { text: "A" width: 40px height: 32px active-group: "nav" active-value: "m40-a" } Button { text: "B" width: 40px height: 32px active-group: "nav" active-value: "m40-b" } }"# }
    }

    #[tokio::test]
    async fn ensure_builds_independent_ids_highlights_and_tears_down_only_owner() {
        use crate::ui::widget_factory::WidgetFactory;
        let (a,b) = (94_100_006, 94_100_007);
        WidgetFactory::register_view_factory("ui/__m40_rail", || Box::new(WindowRail));
        set_spec("ui/__m40_rail", Dock::Left(48.0));
        set_retained_for_window(a, true);
        set_retained_for_window(b, true);
        register_rail_active_key("ui/__m40_page_a", "m40-a");
        register_rail_active_key("ui/__m40_page_b", "m40-b");
        WidgetFactory::ensure_persistent_layer(Some(a), None, 800, 600).await;
        WidgetFactory::ensure_persistent_layer(Some(b), None, 1200, 900).await;
        WidgetFactory::ensure_persistent_layer(Some(a), None, 800, 600).await;
        let rails_a: Vec<_> = built_for(Some(a)).into_iter().filter(|r| r.ui_name == "ui/__m40_rail").collect();
        let rails_b: Vec<_> = built_for(Some(b)).into_iter().filter(|r| r.ui_name == "ui/__m40_rail").collect();
        assert_eq!((rails_a.len(),rails_b.len()),(1,1));
        let (ra,rb) = (&rails_a[0],&rails_b[0]);
        assert_ne!(ra.view_id,rb.view_id);
        assert_eq!((ra.win_w,ra.win_h,rb.win_w,rb.win_h),(800.0,600.0,1200.0,900.0));
        WidgetFactory::sync_persistent_active_for(Some(a),"ui/__m40_page_a");
        WidgetFactory::sync_persistent_active_for(Some(b),"ui/__m40_page_b");
        let selected = |id| WidgetFactory::get_widget_registry_sync(id).unwrap().lock().unwrap().get_all_active_selections();
        assert!(selected(ra.view_id).iter().any(|(_,key)| key=="m40-a"));
        assert!(selected(rb.view_id).iter().any(|(_,key)| key=="m40-b"));
        WidgetFactory::teardown_persistent_layers_for_window(a).await;
        assert!(WidgetFactory::get_widget_registry_sync(ra.view_id).is_none());
        assert!(is_persistent(rb.view_id));
        assert!(WidgetFactory::get_widget_registry_sync(rb.view_id).is_some());
        WidgetFactory::teardown_persistent_layers_for_window(b).await;
        PERSISTENT_SPEC.write().unwrap().retain(|(name,_)| name!="ui/__m40_rail");
        clear_retention_for_window(a);
        clear_retention_for_window(b);
    }
}
