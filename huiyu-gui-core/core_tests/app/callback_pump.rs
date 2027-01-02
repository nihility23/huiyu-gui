/// 取该视图的下一条待执行回调；队列空或已取消则**在同一把锁内**清掉记账。
///
/// 「pop 与清标记原子」是 D4 的关键：若分两步，`submit` 可能在两步之间看到 `inflight` 仍为真
/// 而只入队不起任务，该条事件就永久躺在队列里（没人再来取）——表现为「点一下没反应，第二下
/// 才生效」。
///
/// 只给单测用：丢掉「为什么没取到」与令牌（全局 `STATE` 需平台注入 TaskOps 才有写入）。
#[cfg(test)]
fn take_next_in(st: &mut State, view_id: ViewId) -> Option<PendingCallback> {
    match take_tick_in(st, view_id) {
        Tick::Run(item, _) => Some(item),
        Tick::Cancelled(_) | Tick::Idle => None,
    }
}
/// 调度器队列逻辑单测（D4 全序 + 护栏）。
///
/// 只测**纯逻辑**（`push` / `take_tick_in` / 无槽位时的串行兜底）：全局 `STATE` 只有在平台
/// 注入 [`TaskOps`](crate::platform::TaskOps) 槽之后才会被写入，而 core 单测进程里没有人注入
/// （平台 backend 不在本测试二进制内），故那侧路径留给四端手测与夹具 ④ 号按钮。
#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use async_trait::async_trait;

    /// 空视图：只为造出 `ViewRef`（`Arc<AsyncMutex<Box<dyn View>>>`），不参与任何断言。
    struct NullView;

    #[async_trait]
    impl CallbackHandler for NullView {}

    #[async_trait]
    impl View for NullView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "NullView"
        }
    }

    fn null_view_ref() -> ViewRef {
        Arc::new(tokio::sync::Mutex::new(Box::new(NullView) as Box<dyn View>))
    }

    /// 造一条排队项：`item_index` 当作序号，便于断言顺序与「合并取了哪一个」。
    fn item(handler: &str, event_type: EventType, widget_id: u64, seq: usize) -> PendingCallback {
        item_with_sync(handler, event_type, widget_id, seq, false)
    }

    /// [`item`] 的完整版：带上 `skip_data_sync`（-B 后台任务回投专用维度）。
    fn item_with_sync(
        handler: &str,
        event_type: EventType,
        widget_id: u64,
        seq: usize,
        skip_data_sync: bool,
    ) -> PendingCallback {
        let mut event = Event::new(event_type, widget_id);
        event.item_index = Some(seq);
        PendingCallback {
            handler: handler.to_string(),
            view_ref: null_view_ref(),
            event,
            skip_data_sync,
        }
    }

    /// 队列里当前所有序号（顺序即出队顺序）。
    fn seqs(st: &State, view_id: ViewId) -> Vec<usize> {
        st.queues
            .get(&view_id)
            .map(|q| q.iter().map(|p| p.event.item_index.unwrap()).collect())
            .unwrap_or_default()
    }

    /// 同视图入队必须保持到达顺序——这是「同视图两次回调全序」的队列侧依据。
    #[test]
    fn push_keeps_arrival_order_per_view() {
        let mut st = State::default();
        let vid = 1;
        for i in 0..5 {
            push(&mut st, vid, item("on_click", EventType::Click, 7, i));
        }
        assert_eq!(seqs(&st, vid), vec![0, 1, 2, 3, 4]);

        // 跨视图互不串队（跨视图并行、同视图全序）。
        push(&mut st, vid + 1, item("on_click", EventType::Click, 7, 100));
        assert_eq!(seqs(&st, vid), vec![0, 1, 2, 3, 4]);
        assert_eq!(seqs(&st, vid + 1), vec![100]);
    }

    /// 绝对量语义的高频事件（移动/拖拽/滚动）按「同件同类取最新」合并；滚轮必须逐条保留
    /// （其 value 是增量 delta）。
    #[test]
    fn push_coalesces_pointer_moves_but_not_wheel() {
        let mut st = State::default();
        let vid = 2;
        for i in 0..3 {
            push(&mut st, vid, item("on_move", EventType::MouseMove, 9, i));
        }
        assert_eq!(seqs(&st, vid), vec![2], "MouseMove 应合并为只剩最新一条");

        // 不同类型不合并；不同组件不合并。
        push(&mut st, vid, item("on_drag", EventType::MouseDrag, 9, 10));
        push(&mut st, vid, item("on_move", EventType::MouseMove, 11, 20));
        assert_eq!(seqs(&st, vid), vec![2, 10, 20]);

        // 合并必须保持原位置（否则「按下 -> 移动 -> 抬起」的相对顺序会被打乱）。
        push(&mut st, vid, item("on_click", EventType::Click, 9, 30));
        push(&mut st, vid, item("on_move", EventType::MouseMove, 9, 40));
        assert_eq!(
            seqs(&st, vid),
            vec![40, 10, 20, 30],
            "MouseMove 合并须就地替换，且 Click 仍排在其后"
        );

        for i in 0..3 {
            push(&mut st, vid, item("on_wheel", EventType::Wheel, 9, 100 + i));
        }
        assert_eq!(
            seqs(&st, vid).iter().filter(|s| **s >= 100).count(),
            3,
            "Wheel 携带增量，合并等于丢滚动量"
        );

        // `Scroll` 的 value 是**绝对偏移**（非增量），与 MouseMove 同档：同件同类只留最新一条。
        // 滚动每帧都派发（含渐进/惯性动画落位），不合并就会让回调轮次数与积压事件数同步膨胀。
        // 用另一个视图，避免干扰上面那段「就地替换」的顺序断言。
        for i in 0..3 {
            push(&mut st, vid + 10, item("on_scroll", EventType::Scroll, 9, 200 + i));
        }
        assert_eq!(
            seqs(&st, vid + 10),
            vec![202],
            "Scroll 必须合并取最新偏移（handler 读到的仍是终态）"
        );
    }

    /// 溢出丢最旧：慢回调期间事件不得无界堆积（内存与「越滚越远的滞后」双重护栏）。
    #[test]
    fn push_drops_oldest_beyond_capacity() {
        let mut st = State::default();
        let vid = 3;
        let mut dropped = 0;
        // 用 Click（不合并）灌满：MAX_QUEUE_PER_VIEW 条 + 额外若干条。
        for i in 0..MAX_QUEUE_PER_VIEW + 5 {
            dropped += push(&mut st, vid, item("on_click", EventType::Click, 7, i));
        }
        assert_eq!(dropped, 5, "超出上限的 5 条应被丢弃");
        let got = seqs(&st, vid);
        assert_eq!(got.len(), MAX_QUEUE_PER_VIEW);
        assert_eq!(got.first().copied(), Some(5), "丢的必须是最旧的那批");
        assert_eq!(got.last().copied(), Some(MAX_QUEUE_PER_VIEW + 4));
    }

    /// 队列排空即在同一动作里清掉在途标记，且不留空队列壳。
    #[test]
    fn take_next_clears_inflight_when_queue_drains() {
        let mut st = State::default();
        let vid = 4;
        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        st.inflight.insert(vid);

        assert_eq!(take_next_in(&mut st, vid).unwrap().handler, "a");
        assert!(st.inflight.contains(&vid), "队列非空时在途标记必须保留");
        assert_eq!(take_next_in(&mut st, vid).unwrap().handler, "b");
        assert!(
            take_next_in(&mut st, vid).is_none(),
            "排空后不得返回幽灵条目"
        );
        assert!(!st.inflight.contains(&vid), "排空须原子清掉在途标记");
        assert!(
            !st.queues.contains_key(&vid),
            "空队列要从表里移除，否则视图泄漏"
        );
    }

    /// 未注入 TaskOps（core 单测 / headless）时，`submit` 必须把回调**原样退回**，
    /// 由调用方就地串行执行——既不静默丢任务，也让单测无需真实平台。
    #[test]
    fn submit_returns_item_when_platform_has_no_task_ops() {
        let vid = 5;
        let got = CallbackScheduler::submit(vid, item("on_click", EventType::Click, 7, 0));
        assert!(
            got.is_some(),
            "无平台槽位时 submit 不应吞掉回调（静默丢任务曾是 wasm spawn 的教训）"
        );
        assert_eq!(got.unwrap().handler, "on_click");
        // 兜底路径完全不记账：不得留下队列或 in-flight 残留。
        let st = state();
        assert!(!st.queues.contains_key(&vid) && !st.inflight.contains(&vid));
    }

    /// `forget`（视图注销）必须同时清掉队列、在途标记与探针，否则排队事件会跑一个已死视图，
    /// 而留下的探针会成一个指不到任何任务的 `phase` —— 把后来的停摆快照污染成假线索。
    #[test]
    fn forget_drops_both_queue_and_inflight() {
        let vid = 6;
        {
            let mut st = state();
            push(&mut st, vid, item("a", EventType::Click, 7, 0));
            st.inflight.insert(vid);
            st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "a", 0, None));
        }
        CallbackScheduler::forget(vid);
        let st = state();
        assert!(!st.queues.contains_key(&vid));
        assert!(!st.inflight.contains(&vid));
        assert!(!st.probes.contains_key(&vid), "视图注销要连探针一并回收");
    }

    /// 高频档表与回灌表**必须是同一张表**——两者现在共用一处 `matches!`，漂移在类型上不可能，
    /// 但「有人把它拆成两个列表」是可发生的回退，故用断言钉住。
    ///
    /// 顺带钉住处置分级的边界：点击类必须落在低频档，否则  的限流会丢用户交互
    /// （`perf::CB_THROTTLE_MIN` 文档里那条「低频离散事件永不进 L3」的实际生效处）。
    #[test]
    fn high_frequency_table_is_the_same_ruling_as_data_sync() {
        for et in [
            EventType::Scroll,
            EventType::Wheel,
            EventType::MouseMove,
            EventType::MouseDrag,
            EventType::Input,
            // M32 手势：Pan/Pinch 连续采样归高频、不回灌
            EventType::Pan,
            EventType::Pinch,
        ] {
            assert!(is_high_frequency(et), "{et:?} 属每帧都来的高频档");
            assert!(!needs_data_sync(et), "{et:?} 高频 ⇒ 不得每帧全量回灌行数据");
        }
        for et in [
            EventType::Click,
            EventType::Confirm,
            EventType::Change,
            EventType::Close,
            EventType::KeyDown,
            // M32 手势：Tap/DoubleTap/LongPress/Swipe 离散收尾，落低频档
            EventType::Tap,
            EventType::DoubleTap,
            EventType::LongPress,
            EventType::Swipe,
        ] {
            assert!(!is_high_frequency(et), "{et:?} 是离散交互，限流它 = 静默丢用户操作");
            assert!(needs_data_sync(et), "{et:?} 一次交互一条，回灌得起也该回灌");
        }
    }

    /// M32 验收判据 4：新增的每个手势 EventType 在 `from_str` 有 DSL 名，
    /// 且长/短写法都登记（专防「漏一个 match 臂 ⇒ DSL 写 `@pinch:` 静默不响」）。
    #[test]
    fn gesture_event_types_all_map_from_dsl_names() {
        for (name, expect) in [
            ("tap", EventType::Tap),
            ("doubletap", EventType::DoubleTap),
            ("double-tap", EventType::DoubleTap),
            ("longpress", EventType::LongPress),
            ("long-press", EventType::LongPress),
            ("pan", EventType::Pan),
            ("swipe", EventType::Swipe),
            ("pinch", EventType::Pinch),
            ("rotate", EventType::Rotate),
        ] {
            assert_eq!(
                EventType::from_dsl(name),
                Some(expect),
                "DSL @{name} 必须映射到 {expect:?}"
            );
        }
    }

    /// -B 回投事件的收尾档位：**默认回灌**（结果写回模型后画面自动跟上），
    /// 但发起方用 `SyncMode::Never` 显式说了不算——两条判据是「与」关系（见 [`should_sync_view`]）。
    #[test]
    fn task_done_syncs_by_default_but_honours_explicit_skip() {
        assert!(
            needs_data_sync(EventType::TaskDone),
            "TaskDone 是离散回投、不入高频表 ⇒ 默认必须回灌，否则「后台算完、画面不动」"
        );
        assert!(should_sync_view(false, EventType::TaskDone), "默认档：回灌");
        assert!(!should_sync_view(true, EventType::TaskDone), "显式 skip：不回灌");
        // 高频档位优先：skip=false 也压不过「它是高频」，回灌不会因 G8-B 而回到每帧一次。
        assert!(!should_sync_view(false, EventType::Scroll), "滚动仍不回灌（帧率护栏）");
        // 反方向同理成立：skip=true 对低频事件也生效（发起方是唯一能给离散回投关掉回灌的人，
        // 普通事件派发恒传 false，见 PendingCallback 字段文档）。
        assert!(!should_sync_view(true, EventType::Click), "任一判据说不回灌就不回灌");
        assert!(should_sync_view(false, EventType::Click), "两个判据都同意才回灌");
    }

    /// 每条后台任务结果都必须保留：`TaskDone` **不得**参与高频合并（丢一条 = 丢一次结果交付，
    /// 而 done handler 会因此等到 Stale）。
    #[test]
    fn task_done_is_never_coalesced() {
        let mut st = State::default();
        let vid = 7;
        for i in 0..3 {
            push(&mut st, vid, item_with_sync("on_export_done", EventType::TaskDone, 9, i, true));
        }
        assert_eq!(seqs(&st, vid), vec![0, 1, 2], "回投事件逐条保留，合并等于丢结果");
        assert!(
            st.queues.get(&vid).unwrap().iter().all(|p| p.skip_data_sync),
            "skip 结论必须随队列项一起搬运（它来自发起方的 SyncMode）"
        );
    }

    /// 三档交叉：收尾第 ③ 段的档位必须在「高频 / 空脏集 / 非空脏集」三档上
    /// 各自正确，且 `HYGUI_SYNC_STRICT` 只会把档位**退回全量**。
    ///
    /// 与 [`should_sync_view`] / `take_tick_in` 同款取舍：`run_round` 要真实视图与平台 TaskOps
    /// 槽位，core 单测两者都没有，故只把**决策**折成纯函数直喂参数。「非空脏集时确实只回灌这些
    /// 字段」的执行侧由 `widget_factory::min_replay_tests` 的脏集三态那条 + V2 实机读数兜住。
    #[test]
    fn view_sync_plan_covers_the_three_tiers_and_strict_fallback() {
        let fields = |names: &[&str]| -> Vec<String> { names.iter().map(|s| s.to_string()).collect() };

        // 档 1（高频 ⇒ 不回灌）不归本函数管：`should_sync_view` 说不回灌时根本不会走到决策。
        assert!(!should_sync_view(false, EventType::Scroll), "高频仍由上游短路，本函数无从参与");

        // 档 2（低频 + 参与脏集协议 + 脏集为空）⇒ 跳过整轮。
        assert_eq!(plan_view_sync(Some(vec![]), false), SyncPlan::Skip, "空脏集 ⇒ 整轮回灌跳过");

        // 档 3（低频 + 脏集非空）⇒ 只回灌名单内的字段，且名单**原样搬运**（不得排序/去重/丢项）。
        assert_eq!(
            plan_view_sync(Some(fields(&["rows", "tree_data"])), false),
            SyncPlan::Only(fields(&["rows", "tree_data"])),
            "非空脏集必须折成脏字段名单，且顺序内容都不得改动"
        );

        // 最危险的一档（反向）：读不到脏集 = **「未知」**（未参与协议 / 未挂 view_ref / 锁被
        // 回调持着而让路），绝不能折成 Skip —— 那等于静默丢数据，是判据 6 唯一不可原谅的反例。
        assert_eq!(plan_view_sync(None, false), SyncPlan::Full, "「未知」必须退回全量");

        // 回归保险：strict 下任何读数都作废并退回全量（对照面，用于 V2 实机做等量比对）。
        assert_eq!(plan_view_sync(None, true), SyncPlan::Full);
        assert_eq!(plan_view_sync(Some(vec![]), true), SyncPlan::Full, "strict 连「跳过整轮」也不允许");
        assert_eq!(plan_view_sync(Some(fields(&["rows"])), true), SyncPlan::Full);
    }

    /// **集合自动标脏并档**：指纹 diff 只能给**已参与协议**的视图加脏，永远不能把
    /// 「未参与协议」的视图折成名单过滤——等长就地改看不见，收窄即静默陈旧（advice §19）。
    #[test]
    fn collection_diff_merge_never_introduces_silence() {
        let f = |names: &[&str]| -> Vec<String> { names.iter().map(|s| s.to_string()).collect() };

        // 规则 1：手动参与者 ⇒ 并集（auto 只补漏标，方向恒为多回灌；manual 顺序原样，auto 追加去重）。
        assert_eq!(
            merge_collection_diff(Some(f(&["rows"])), f(&["rows", "dept_options"])),
            Some(f(&["rows", "dept_options"])),
            "手动脏集必须原样在前，diff 增量在后且去重"
        );
        assert_eq!(
            merge_collection_diff(Some(f(&["rows"])), Vec::new()),
            Some(f(&["rows"])),
            "指纹无变时手动语义逐字不变"
        );

        // 规则 2：未参与 ⇒ 恒为「未知」（全量），与 auto 是否为空无关。
        // **绝不能**折成 Some(空)=Skip，也**绝不能**升成 Some(auto)=Only。
        assert_eq!(
            merge_collection_diff(None, Vec::new()),
            None,
            "指纹没变 ≠ 没有变，未参与视图的默认结局必须还是全量"
        );
        assert_eq!(
            merge_collection_diff(None, f(&["history"])),
            None,
            "§19：同一轮里虽有别的表改了长度，未参与视图仍须全量——等长就地改的那几张表不能被 Only 名单跳过"
        );

        // 与档位决策的贯通：未参与视图的读数经 plan_view_sync 必落在 Full。
        assert_eq!(
            plan_view_sync(merge_collection_diff(None, f(&["rows"])), false),
            SyncPlan::Full,
            "自动标脏只给手动参与者节流，未参与视图永远走全量"
        );
    }

    // ==================== 停摆自检与在途兜底 ====================

    use crate::common::time_compat::Instant;

    /// 造一个「已进入 `phase` 达 `held_ms`」的探针（`warned_ago_ms` = 上次告警距今多少毫秒）。
    ///
    /// 全部时刻都以**传入的 `now`** 为基准反推：`Instant` 只能减不能加，而 [`stalled_rows_in`]
    /// 判的就是「相对那个 `now`」的停留与冷却。若探针自己取一次 `Instant::now()`、扫描时再取
    /// 一次，两次采样之差会掺进 `held_ms`，冷却那几条断言就会在机器抖动时偶发翻转。
    fn probe_at(
        now: Instant,
        phase: Phase,
        held_ms: u128,
        handler: &str,
        rounds: u64,
        warned_ago_ms: Option<u128>,
    ) -> Probe {
        let back = |ms: u128| {
            now.checked_sub(std::time::Duration::from_millis(ms as u64))
                .unwrap_or_else(Instant::now)
        };
        Probe {
            phase,
            since: back(held_ms),
            handler: handler.to_string(),
            rounds,
            #[cfg(not(target_arch = "wasm32"))]
            entry_bt: None,
            warned: warned_ago_ms.map(back),
        }
    }

    /// 停摆 = 「停留超阈」**与**「不在告警冷却里」，两个条件缺一不可。
    ///
    /// 阈值不当参数传而是取线上旋钮：否则门禁测的是「自己喂的那个数」，env 一改就测不到真值。
    #[test]
    fn stall_requires_both_threshold_and_cooling_expiry() {
        let th = crate::common::perf::stall_callback_ms();
        assert!(!is_stalled(0, None), "刚进入阶段不算停摆");
        assert!(!is_stalled(th - 1, None), "未达阈值不算停摆");
        assert!(is_stalled(th, None), "达阈值且无历史告警 ⇒ 可告");
        assert!(!is_stalled(th * 4, Some(STALL_REARM_MS - 1)), "冷却期内不得重复刷屏");
        assert!(is_stalled(th * 4, Some(STALL_REARM_MS)), "冷却到期后可再报一次");
    }

    /// 快照只报**真有在途任务**的视图，并按停留时长降序；顺带把「命中即记冷却」钉住。
    #[test]
    fn stalled_rows_report_only_inflight_views_and_carry_the_phase_snapshot() {
        let mut st = State::default();
        let th = crate::common::perf::stall_callback_ms();
        let now = Instant::now();

        // 视图 30：卡在 in-callback 刚达阈值 ⇒ 应上报（带 handler / 积压 / 轮次）。
        st.inflight.insert(30);
        push(&mut st, 30, item("a", EventType::Click, 7, 0));
        push(&mut st, 30, item("b", EventType::Click, 7, 1));
        st.probes.insert(30, probe_at(now, Phase::InCallback, th, "load_rows", 4, None));
        // 视图 31：有探针却**无在途任务**（刚排空、待回收的窗口）⇒ 不得上报。
        st.probes.insert(31, probe_at(now, Phase::InDataSync, th * 2, "heavy", 0, None));
        // 视图 32：在途但只停了一瞬 ⇒ 不上报。
        st.inflight.insert(32);
        st.probes.insert(32, probe_at(now, Phase::WaitViewLock, 0, "on_click", 0, None));
        // 视图 33：在途 + 超阈，但上次告警还在冷却里 ⇒ 不上报（否则每点一次刷一行同质告警）。
        st.inflight.insert(33);
        st.probes.insert(33, probe_at(now, Phase::InCallback, th, "dup", 9, Some(1)));
        // 视图 34：在途 + 停留最久 ⇒ 必须排在第一位（「首个卡住的」就是嫌疑人）。
        st.inflight.insert(34);
        st.probes.insert(34, probe_at(now, Phase::Spawned, th + 500, "never_ran", 0, None));

        let rows = stalled_rows_in(&mut st, now);
        assert_eq!(
            rows.iter().map(|r| r.view_id).collect::<Vec<_>>(),
            vec![34, 30],
            "只报在途且超阈的视图，且停留最久在前"
        );
        let focus = rows.iter().find(|r| r.view_id == 30).unwrap();
        assert_eq!(focus.phase, "in-callback", "phase 串是日志契约，改名等于改契约");
        assert_eq!(focus.handler, "load_rows");
        assert_eq!(focus.queued, 2, "快照要带上「还有多少条没跑」，这才是积压的直接证据");
        assert_eq!(focus.rounds, 4, "轮次用来区分「首轮就没走完」与「跑了很久之后卡住」");

        // 命中即记告警时刻 ⇒ 紧接着再扫一次必须被冷却全部挡掉（不重复刷屏）。
        let again = stalled_rows_in(&mut st, now);
        assert!(
            again.is_empty(),
            "同一次扫描后立刻再扫必须被冷却挡掉，实际仍报：{again:?}"
        );
    }

    /// 日志正文：焦点视图排第一，其余卡住的并列在 `also-stuck`，只有自己不追加该段。
    #[test]
    fn stall_line_puts_the_focus_view_first_and_appends_the_others() {
        let rows = vec![
            StallRow {
                view_id: 40,
                phase: "spawned",
                held_ms: 9_000,
                handler: "never_ran".to_string(),
                queued: 0,
                rounds: 0,
            },
            StallRow {
                view_id: 41,
                phase: "in-callback",
                held_ms: 5_000,
                handler: "load_rows".to_string(),
                queued: 2,
                rounds: 3,
            },
        ];
        let line = stall_line(&rows, 41);
        assert!(
            line.starts_with("view=41;phase=in-callback;held=5000ms;handler=load_rows;queued=2;rounds=3"),
            "用户刚点的那个视图必须排在最前，实际：{line}"
        );
        assert!(
            line.contains(";also-stuck=[view=40;phase=spawned"),
            "其余卡住的视图要并列在后面——这是「跨视图同灭」的唯一线索，事后无法重建，实际：{line}"
        );

        // 焦点视图不在表里（它自己是本次新起任务的视图）⇒ 仍要给一行可 grep 的输出。
        let solo = stall_line(&rows[..1], 99);
        assert!(solo.starts_with("view=99;phase=unknown"), "焦点无探针时降级成占位段，实际：{solo}");
        assert!(solo.contains("also-stuck=[view=40"), "焦点之外仍卡着的必须报出来，实际：{solo}");

        // 只有焦点视图自己 ⇒ 不追加空段（免得日志里出现 `also-stuck=[]` 这种噪声）。
        assert!(!stall_line(&rows[..1], 40).contains("also-stuck"), "单视图停摆不该带 also-stuck");
    }

    /// 任务收尾：在途标记无条件清，探针只在**确实排空**时回收（否则 `probes` 会泄漏）。
    #[test]
    fn finish_task_in_clears_the_mark_and_reclaims_the_probe_only_when_drained() {
        let mut st = State::default();
        let now = Instant::now();
        st.inflight.insert(50);
        st.probes.insert(50, probe_at(now, Phase::InCallback, 0, "a", 1, None));
        push(&mut st, 50, item("a", EventType::Click, 7, 0));

        assert_eq!(finish_task_in(&mut st, 50), 1, "回报的是「还剩多少条没跑」");
        assert!(!st.inflight.contains(&50), "在途标记必须无条件清掉");
        assert!(st.probes.contains_key(&50), "还有积压 ⇒ 探针要留给下一轮");

        take_next_in(&mut st, 50).unwrap();
        assert_eq!(finish_task_in(&mut st, 50), 0);
        assert!(
            !st.probes.contains_key(&50),
            "任务真正结束必须回收探针，这是 `probes` 不随视图数单调增长的唯一保证"
        );
    }

    /// 「认领 → 起任务」必须原子：否则兜底排水会与同一时刻的提交各起一个任务跑同一视图。
    #[test]
    fn claim_backlog_never_hands_the_same_view_to_two_tasks() {
        let mut st = State::default();
        let vid = 60;
        assert!(!claim_backlog(&mut st, vid), "空队列 ⇒ 不认领（否则会起一个空任务把标记悬着）");
        assert!(!st.inflight.contains(&vid));

        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        assert!(claim_backlog(&mut st, vid), "有积压且无在途 ⇒ 认领成功");
        assert!(!claim_backlog(&mut st, vid), "已有在途 ⇒ 第二次认领必须失败（D4 单在途）");

        assert_eq!(undo_claim_in(&mut st, vid), 1, "反认领回报队列剩余条数");
        assert!(!st.inflight.contains(&vid) && !st.probes.contains_key(&vid));
        assert_eq!(
            st.queues.get(&vid).map(|q| q.len()),
            Some(1),
            "条目必须完好留在队列里 ⇒ 丢任务只能发生在「起不来」那一瞬，不能丢事件"
        );
    }

    /// 探针必须跟着在途任务走，且同阶段重复标注不重置停留起点。
    #[test]
    fn probes_follow_the_inflight_task_and_same_phase_does_not_reset_the_clock() {
        let mut st = State::default();
        // 无在途任务 ⇒ 一个字都不写：`invoke_callback` 也会经由串行兜底路径（`run_one`）被调用，
        // 那条路上没人在事后回收，建了探针就是随导航次数无界增长的泄漏。
        note_phase_in(&mut st, 70, Phase::InCallback, Some("orphan"));
        assert!(st.probes.is_empty(), "无在途任务却建探针 = 泄漏");

        st.inflight.insert(70);
        note_phase_in(&mut st, 70, Phase::WaitViewLock, Some("load_rows"));
        let since = st.probes.get(&70).unwrap().since;
        note_phase_in(&mut st, 70, Phase::WaitViewLock, None);
        let p = st.probes.get(&70).unwrap();
        assert_eq!(p.since, since, "同阶段不得重置停留起点，否则「停留多久」永远读不出来");
        assert_eq!(p.handler, "load_rows", "不给 handler 就保留原值");

        std::thread::sleep(std::time::Duration::from_millis(2));
        note_phase_in(&mut st, 70, Phase::InCallback, None);
        let p = st.probes.get(&70).unwrap();
        assert_ne!(p.since, since, "换阶段必须重开计时");
        assert_eq!(p.phase, Phase::InCallback);
        assert_eq!(p.rounds, 0, "轮次只在一轮结束时自增，与阶段标注无关");
    }

    /// b：看门狗「泵整体死」判据——心跳不推进且静止达阈值才判死；推进即存活。
    #[test]
    fn beat_is_stale_only_when_frozen_past_threshold() {
        assert!(beat_is_stale(10, 10, 3_000, 2_500), "心跳静止超阈应判死");
        assert!(!beat_is_stale(10, 10, 1_000, 2_500), "未到阈值不得误报");
        assert!(!beat_is_stale(10, 11, 9_999, 2_500), "心跳推进恒为存活，不误报");
    }

    /// a：泵内探针重查**不依赖 submit**——无任何入队/提交，仅一条在途探针
    /// 停留超阈，也应被重查出来（「用户停点后自检免检」那一格的逻辑内核）。
    #[test]
    fn probe_rescan_reports_held_without_any_submit() {
        let mut st = State::default();
        let th = crate::common::perf::stall_callback_ms();
        let now = Instant::now();
        // 只有一条在途探针，**不** push 任何队列项：模拟「用户已停止点击」。
        st.inflight.insert(80);
        st.probes.insert(80, probe_at(now, Phase::InCallback, th + 1_000, "on_click", 0, None));
        let rows = stalled_rows_in(&mut st, now);
        assert_eq!(rows.len(), 1, "无 submit 也应重查出停摆");
        assert_eq!(rows[0].view_id, 80);
        assert_eq!(rows[0].phase, "in-callback");
        assert!(stalled_rows_in(&mut st, now).is_empty(), "命中即记冷却，重查不得重复刷屏");
    }

    /// 取消在取件点生效——丢弃剩余积压、回收全部记账，且把
    /// 「卡在哪一档」作为读数交出去（日志就是靠它区分「真卡死」与「打断在框架收尾」）。
    #[test]
    fn cancel_drops_backlog_and_clears_all_bookkeeping() {
        let mut st = State::default();
        let vid = 81;
        st.inflight.insert(vid);
        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "a", 2, None));
        // 建令牌并置取消（等价于看门狗 cancel_all 的逐视图效果）。
        cancel_token_in(&mut st, vid).cancel();

        match take_tick_in(&mut st, vid) {
            Tick::Cancelled(info) => {
                assert_eq!(info.phase, "in-callback", "读数必须是「取消前停在哪」，而不是 cancelled 本身");
                assert_eq!(info.handler, "a");
                assert_eq!(info.rounds, 2);
                assert_eq!(info.queued, 2, "两条积压都被丢弃，且要能报出来");
            }
            Tick::Run(..) => panic!("取消后不得再取下一条"),
            Tick::Idle => panic!("已取消必须走 Cancelled 而不是悄悄变成「排空」"),
        }
        assert!(!st.inflight.contains(&vid), "取消须清在途标记");
        assert!(!st.probes.contains_key(&vid), "取消须回收探针（否则就是一个指不到任务的 phase）");
        assert!(!st.queues.contains_key(&vid), "取消须丢弃剩余积压");
        assert!(!st.cancels.contains_key(&vid), "取消令牌一并回收");

        // 幂等：第二遍什么都找不到，也不得 panic（在途取消 + 轮间取消会各调一次）。
        let again = purge_cancelled_in(&mut st, vid);
        assert_eq!(again.queued, 0);
        assert_eq!(again.phase, "unknown", "无探针时降级成占位，不得谎报一个阶段");
    }

    /// 取消时丢弃的积压要留下**可读回执**，字段与 `perf|callback.cancel` 同源；
    /// 幂等的空 purge 不产生回执（否则业务每次补偿都要多读一条空记录）。
    #[test]
    fn purge_records_a_report_matching_the_dropped_backlog() {
        let mut st = State::default();
        let vid = 82;
        st.inflight.insert(vid);
        push(&mut st, vid, item("slow", EventType::Click, 7, 0));
        push(&mut st, vid, item("slow", EventType::Click, 7, 1));
        st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "slow", 3, None));
        cancel_token_in(&mut st, vid).cancel();

        let info = purge_cancelled_in(&mut st, vid);
        assert_eq!(st.reports.len(), 1, "丢掉 2 条积压 ⇒ 必须有一条回执");
        let r = st.reports.front().unwrap();
        assert_eq!(r.view_id, vid);
        assert_eq!(r.queued, info.queued, "回执与日志必须同一个读数（判据 ②）");
        assert_eq!(r.queued, 2);
        assert_eq!(r.handler, "slow");
        assert_eq!(r.phase, "in-callback");
        assert_eq!(r.rounds, 3);

        // 幂等重跑：什么都没丢 ⇒ 不写回执。
        purge_cancelled_in(&mut st, vid);
        assert_eq!(st.reports.len(), 1, "空 purge 不得伪造一条 queued=0 的回执");
    }

    /// 回执队列有上限，溢出**丢最旧并计数**，绝不无界增长。
    #[test]
    fn cancel_reports_stop_at_the_cap_and_count_the_overflow() {
        let mut st = State::default();
        let info = PurgeInfo {
            phase: "in-callback",
            handler: "slow".to_string(),
            rounds: 1,
            held_ms: 100,
            queued: 1,
        };
        for i in 0..CANCEL_REPORT_CAP + 5 {
            record_cancel_in(&mut st, 100 + i as ViewId, &info);
        }
        assert_eq!(st.reports.len(), CANCEL_REPORT_CAP, "回执表不得越过上限");
        assert_eq!(st.reports_dropped, 5, "溢出的 5 条必须计数，不能静默");
        assert_eq!(
            st.reports.front().map(|r| r.view_id),
            Some(100 + 5),
            "丢的必须是最旧的（业务最需要「刚刚那一下丢了什么」）"
        );
    }

    /// 定点取消只打 `phase=in-callback` 且停留最久的那个；一条都没有时才回退全量。
    ///
    /// 反面（全量广播）就是 B1 的钝刀效应：旁边停留更久、但正正常跑绑定重放的视图会被白白清空。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn targeted_cancel_only_hits_the_in_callback_view_and_falls_back_to_all() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (a, b, c) = (9_101, 9_102, 9_103);
        let (ta, tb, tc) = {
            let mut st = state();
            let ta = cancel_token_in(&mut st, a);
            let tb = cancel_token_in(&mut st, b);
            let tc = cancel_token_in(&mut st, c);
            (ta, tb, tc)
        };
        let heads = vec![
            StallRow {
                view_id: a,
                phase: "in-callback",
                held_ms: 5_000,
                handler: "slow".to_string(),
                queued: 3,
                rounds: 1,
            },
            StallRow {
                view_id: b,
                phase: "in-replay",
                held_ms: 9_000,
                handler: "replay".to_string(),
                queued: 1,
                rounds: 2,
            },
        ];
        assert_eq!(cancel_stalled_best_effort(&heads), 1, "只置位一个令牌");
        assert!(ta.is_cancelled(), "真正的停摆者必须被打掉");
        assert!(
            !tb.is_cancelled(),
            "停留更久但不在 in-callback 的视图是无辜的：全量广播会连它一起清空"
        );
        assert!(!tc.is_cancelled(), "不在快照里的视图更不应受影响");

        // 回退：一条 `in-callback` 都没有 ⇒ 卡点在框架侧，只能全量取消。
        // 先把 c 撤出令牌表，否则全量回退必然把它也打掉（那样就测不出「回退＝全部」了）；
        // 且 `STATE` 是进程级的，并行用例可能另有令牌 ⇒ 只断言「不少于 a/b」。
        {
            let mut st = state();
            st.cancels.remove(&c);
        }
        let no_cb = vec![StallRow {
            view_id: b,
            phase: "wait-view-lock",
            held_ms: 9_000,
            handler: "lock".to_string(),
            queued: 1,
            rounds: 0,
        }];
        assert!(
            cancel_stalled_best_effort(&no_cb) >= 2,
            "回退全量：a/b 两个令牌都应被置位"
        );
        assert!(tb.is_cancelled() && ta.is_cancelled());

        // 清理进程级现场，避免影响并行用例。
        let mut st = state();
        st.cancels.remove(&a);
        st.cancels.remove(&b);
    }

    /// 回执队列是**取走式**（drain），读一次即清；重复读只能看到新产生的。
    #[test]
    fn take_cancel_reports_drains_the_queue() {
        // 与  那条共享全局队列的用例互斥（见 [`REPORT_QUEUE_TEST_LOCK`]）。
        let _serial = REPORT_QUEUE_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let vid = 9_201;
        { let _ = take_cancel_reports(); }
        {
            let mut st = state();
            record_cancel_in(
                &mut st,
                vid,
                &PurgeInfo {
                    phase: "in-callback",
                    handler: "slow".to_string(),
                    rounds: 4,
                    held_ms: 7_000,
                    queued: 10,
                },
            );
        }
        let got = take_cancel_reports();
        let mine: Vec<&CancelReport> = got.iter().filter(|r| r.view_id == vid).collect();
        assert_eq!(mine.len(), 1, "回执必须能取到（判据 ③：连点 10 次 ⇒ queued=10）");
        assert_eq!(mine[0].queued, 10);
        assert_eq!(mine[0].held_ms, 7_000);
        assert!(
            !take_cancel_reports().iter().any(|r| r.view_id == vid),
            "取走即清空，重复读不得再看见同一条"
        );
    }

    /// 令牌的两半——「置位早于注册」不丢唤醒（permit 语义），以及「真的能把挂起的
    /// 等待者叫起来」。后者正是旧 `AtomicBool` 做不到的那一半（置位后没人再 poll 它）。
    #[test]
    fn cancel_token_wakes_a_parked_waiter_and_never_loses_the_wakeup() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");

        // ① 先置位、后等待：`Notify` 的 permit 使 `notified()` 立刻就绪。
        let early = Arc::new(CancelToken::new());
        early.cancel();
        rt.block_on(async {
            tokio::time::timeout(std::time::Duration::from_millis(200), early.wait_cancelled())
                .await
                .expect("已置位的令牌必须立即返回，否则「先取消、后跑任务」的那条路就丢了");
        });
        assert!(early.is_cancelled());

        // ② 先挂起、后置位：等待者必须被**唤醒**而不仅仅是「下次 poll 时看到标志」。
        let parked = Arc::new(CancelToken::new());
        let for_task = parked.clone();
        rt.block_on(async {
            let waiter = tokio::spawn(async move { for_task.wait_cancelled().await });
            // 给它一个 poll 窗口进入挂起状态。
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            assert!(!waiter.is_finished(), "未置位前等待者应仍挂起（否则本用例什么都没验证）");
            parked.cancel();
            tokio::time::timeout(std::time::Duration::from_millis(500), waiter)
                .await
                .expect("cancel 必须唤醒挂起的等待者")
                .expect("等待任务不得 panic");
        });
    }

    /// 句柄只在回调体的作用域里存在，且与  的令牌是**同一个 `Arc`**。
    #[test]
    fn cancel_handle_exists_only_inside_the_callback_scope_and_shares_the_token() {
        // 作用域外（泵侧、单测裸调用）恒为 None：它们不是业务代码，不该拿到句柄。
        assert!(current_cancel_handle().is_none(), "回调体之外不得凭空拿到句柄");
        // 判据 2 的第二个入口：后台线程不在任何 task 的 task_local 作用域里。
        let from_thread = std::thread::spawn(current_cancel_handle)
            .join()
            .expect("后台线程不得 panic");
        assert!(from_thread.is_none(), "后台线程必须同样返回 None");

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());
        let handle = rt
            .block_on(CALLBACK_CANCEL.scope((7, token.clone()), async { current_cancel_handle() }))
            .expect("回调体作用域内必须取得到句柄");
        assert_eq!(handle.view_id(), 7, "句柄要自报打断的是哪个视图");
        assert!(!handle.is_cancelled(), "未置位时不得谎报已取消");
        assert!(
            Arc::ptr_eq(&handle.token, &token),
            "必须复用同一条取消链的 Arc，另建令牌就是两条互不相知的取消链"
        );

        // `cancelled()` 与 `wait_cancelled` 同源：置位后立即就绪（句柄是 Clone，可带出作用域等）。
        let cloned = handle.clone();
        rt.block_on(async {
            token.cancel();
            tokio::time::timeout(std::time::Duration::from_millis(200), cloned.cancelled())
                .await
                .expect("置位后 cancelled() 必须立即返回");
        });
        assert!(handle.is_cancelled(), "句柄读到的状态必须与调度器看到的一致");

        // 作用域结束后 task_local 自动清空（task_local 的语义，不靠手工收尾）。
        assert!(current_cancel_handle().is_none(), "作用域结束即失效");
    }

    /// 清理只在令牌置位时执行，且至多一次；`disarm()` 可显式放弃。
    #[test]
    fn cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");

        // ① 正常返回：本轮结果已生效，回滚反而是破坏 ⇒ 一字不执行。
        let token = Arc::new(CancelToken::new());
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((7, token), async move {
            let _scope = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            });
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 0, "未取消时 drop 不得触发清理");

        // ② 已置位：drop 即执行（`select!` 打断本轮 future 时的现场）。
        let token = Arc::new(CancelToken::new());
        token.cancel();
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((8, token), async move {
            let _scope = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            });
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 1, "取消后 drop 必须执行且只执行一次");

        // ③ disarm：已取消也照样不执行（业务已自行安顿好的场景）。
        let token = Arc::new(CancelToken::new());
        token.cancel();
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((9, token), async move {
            if let Some(scope) = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }) {
                scope.disarm();
            }
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 0, "disarm 后不得再执行清理");

        // ④ 作用域外：无从感知取消 ⇒ 返回 None，业务照原路执行。
        assert!(CancelScope::new(|| {}).is_none(), "回调体外只能返回 None");
    }

    /// 超时预算到点 ⇒ 折算成**一次真实取消**，本轮在让出点被丢弃、`CancelScope` 清理执行。
    ///
    /// 用例刻意复刻 [`run_view_queue`] 的竞速形状：`wait_cancelled()` future 在**挂预算之前**就建好
    /// （它当时只会 park 在 `notified()` 上），预算由回调体自己挂。这正是「运行期才决定这一步值
    /// 多少毫秒」的真实形态 —— 如果 `arm_deadline` 不唤醒等待侧，这条用例就会跑满 2s 而不是一路
    /// 到点，判据即失效。
    #[test]
    fn cancel_scope_deadline_voids_the_round_at_the_next_yield_point() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());
        let cleaned = Arc::new(AtomicBool::new(false));
        let completed = Arc::new(AtomicBool::new(false));
        let (t, c, d) = (token.clone(), cleaned.clone(), completed.clone());

        let start = crate::common::time_compat::Instant::now();
        let cancelled_branch_won = rt.block_on(async move {
            let wait = t.wait_cancelled();
            tokio::select! {
                biased;
                _ = wait => true,
                _ = CALLBACK_CANCEL.scope((7, t.clone()), async move {
                    let mut scope = CancelScope::new(move || {
                        c.store(true, Ordering::SeqCst);
                    })
                    .expect("回调体内应登记得到 scope");
                    assert!(scope.arm_deadline(30), "未取消时预算应挂得上");
                    // 远长于预算：本轮正常跑不完，被预算在让出点掐掉
                    crate::common::task::sleep_ms(2_000).await;
                    d.store(true, Ordering::SeqCst);
                }) => false,
            }
        });
        let held = start.elapsed().as_millis();

        assert!(cancelled_branch_won, "预算到点必须折算成一次取消（与看门狗走同一条竞速分支）");
        assert!(!completed.load(Ordering::SeqCst), "本轮 future 应被丢弃，不得跑到末尾");
        assert!(cleaned.load(Ordering::SeqCst), "预算作废即「本轮被取消」⇒ CancelScope 清理必须执行");
        assert!(token.is_cancelled(), "标志位是唯一权威：业务自查 `is_cancelled()` 也要看得到");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "到点后预算须作废，不留残值");
        assert!(held < 1_500, "应在预算 30ms 附近收摊，实得 {held}ms（跑满 2s = 预算根本没生效）");
    }

    ///  的反面与护栏：**没到点就不许咬人**，走完必须撤预算（令牌按视图复用），
    /// 且撤回是**按值** CAS —— 别人（下一轮 / 另一条 scope）挂的那条不许被我摘掉。
    #[test]
    fn cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());

        // ① 挂 5s 预算、只让出 1ms ⇒ 正常走完：不取消、且预算被 Drop 撤干净。
        let for_scope = token.clone();
        rt.block_on(CALLBACK_CANCEL.scope((7, for_scope), async {
            let _budget = CancelScope::deadline(5_000).expect("回调体内应挂得上预算");
            crate::common::task::sleep_ms(1).await;
        }));
        assert!(!token.is_cancelled(), "预算没到点就不得取消本轮");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "漏撤会让同一视图的下一轮被误伤");

        // ② 按值 CAS：值不匹配即说明有人接了手，只能让它去。
        let armed = token.arm_deadline(9_000);
        assert_ne!(armed, 0, "`0` 是「未挂」的编码，挂上后不得仍读作未挂");
        token.disarm_deadline(armed + 1);
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), armed, "不得摘掉别人挂的预算");
        token.disarm_deadline(armed);
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "按自己的值撤才生效");

        // ③ 本轮已作废（令牌已置位）⇒ 再挂预算没有意义，须如实返回 false，不静默接受。
        token.cancel();
        let for_scope = token.clone();
        let armed_after_cancel = rt.block_on(CALLBACK_CANCEL.scope((7, for_scope), async {
            CancelScope::new(|| {}).map(|mut scope| scope.arm_deadline(10))
        }));
        assert_eq!(armed_after_cancel, Some(false), "已取消的轮次不得再接预算");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "接不上就不该留值");
    }

    /// 句柄读回的取消现场按 `view_id` 过滤、同视图取**最近**一条。
    ///
    /// 走纯函数 `latest_report_in`（收 `&State`）而不是全局 `STATE`：后者是全进程共享的，
    /// 并行用例的 `take_cancel_reports` 会把这条现场 drain 走 ⇒ 判据会变成偶发红。
    #[test]
    fn latest_cancel_scene_is_per_view_and_newest_wins() {
        let mut st = State::default();
        assert!(latest_report_in(&st, 5).is_none(), "没取消过就没有现场，不得编一个 `unknown` 出来");

        let scene = |phase: &'static str, handler: &str, rounds: u64, queued: usize| PurgeInfo {
            phase,
            handler: handler.to_string(),
            rounds,
            held_ms: 100,
            queued,
        };
        record_cancel_in(&mut st, 5, &scene("in-callback", "a", 1, 1));
        record_cancel_in(&mut st, 6, &scene("in-data-sync", "b", 7, 2));
        record_cancel_in(&mut st, 5, &scene("in-replay", "c", 4, 9));

        let mine = latest_report_in(&st, 5).expect("本视图应有现场");
        assert_eq!(mine.phase, "in-replay", "同视图多次取消 ⇒ 取最近那条");
        assert_eq!(mine.rounds, 4);
        assert_eq!(mine.queued, 9);
        assert_eq!(
            latest_report_in(&st, 6).map(|report| report.handler),
            Some("b".to_string()),
            "别的视图的现场不得串台（句柄是按 view_id 过滤的）"
        );
        assert!(latest_report_in(&st, 7).is_none(), "没在场的视图仍是 None");
    }

    /// 全局回执队列的**测试串行闸**（只锁测试，不动生产代码）：`STATE` 是进程级的，
    /// `take_cancel_reports` 会 drain 它 ⇒ 与同模块别的用例并发时互相偷数据
    /// （口径同 `common::asset_image` 的 `CACHE_TEST_LOCK`）。
    static REPORT_QUEUE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    ///  的接线侧：句柄读的确实**是**  那条共享队列（合并实现，不另建存储），
    /// 且 peek 不取走、`take_cancel_reports` 取走后句柄侧同步看不到。
    #[test]
    fn cancel_handle_reads_the_scene_back_from_the_shared_report_queue() {
        let _serial = REPORT_QUEUE_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let vid: ViewId = 9_307;
        let _ = take_cancel_reports();
        {
            let mut st = state();
            record_cancel_in(
                &mut st,
                vid,
                &PurgeInfo {
                    phase: "in-callback",
                    handler: "slow".to_string(),
                    rounds: 4,
                    held_ms: 7_000,
                    queued: 10,
                },
            );
        }

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let peek = |rt: &tokio::runtime::Runtime| {
            rt.block_on(CALLBACK_CANCEL.scope((vid, Arc::new(CancelToken::new())), async {
                let handle = current_cancel_handle().expect("回调体内应有句柄");
                (handle.last_phase(), handle.rounds(), handle.last_cancel().map(|r| r.queued))
            }))
        };

        let (phase, rounds, queued) = peek(&rt);
        assert_eq!(phase, Some("in-callback"), "C3 要答的就是「被打断在哪一步」");
        assert_eq!(rounds, Some(4));
        assert_eq!(queued, Some(10));
        assert!(peek(&rt).0.is_some(), "peek **不取走**：同一现场第二次仍读得到");

        let drained = take_cancel_reports();
        assert!(drained.iter().any(|report| report.view_id == vid), "补偿侧仍按同一口径取走");
        assert!(peek(&rt).0.is_none(), "两个消费口共用一份数据：被 drain 走就不该再留一份影子");

        let _ = take_cancel_reports();
    }

    /// 端到端（仅手动）：看门狗能检出「泵心跳静止」并落盘带探针的工件（P0 检测 + P1c）。
    ///
    /// 与单测的区别：这里**真起** `huiyu-cb-watchdog` 线程、真读 env、真写 `%TEMP%` 文件，
    /// 验证的是「停摆发生时机制真的在工作」而不是「纯函数判对了」。
    /// 运行：
    /// cargo test -p huiyu-gui-core --lib -- --ignored --nocapture watchdog_e2e_writes_artifact
    ///
    /// 不测 abort（会杀整个测试进程）与 probe_stall_tick（需真实泵，逻辑已由
    /// `probe_rescan_reports_held_without_any_submit` 覆盖）。
    #[test]
    #[ignore = "起常驻看门狗线程 + sleep，仅手动端到端验证"]
    fn watchdog_e2e_writes_artifact() {
        // 阈值调小到 400ms；必须在看门狗线程首次读 DEADLOCK_MS 之前设。
        // SAFETY: 本测试为 `#[ignore]` 手动单跑（过滤器只命中它），进程内无其它测试并发读写该 env。
        unsafe { std::env::set_var("HYGUI_CB_DEADLOCK_MS", "400") };

        // 模拟「泵卡在回调里」：塞一条在途探针，之后**不再**推进心跳（不调 on_pump_round）。
        {
            let mut st = state();
            st.inflight.insert(9001);
            st.probes.insert(
                9001,
                Probe {
                    phase: Phase::InCallback,
                    since: crate::common::time_compat::Instant::now(),
                    handler: "e2e_deadloop".to_string(),
                    rounds: 0,
                    #[cfg(not(target_arch = "wasm32"))]
                    entry_bt: None,
                    warned: None,
                },
            );
        }

        crate::app::watchdog::ensure_started();
        // 采样 500ms + 阈值 400ms ⇒ 1.5s 内必触发一次。
        std::thread::sleep(std::time::Duration::from_millis(1_500));

        let path = std::env::temp_dir().join(format!("huiyu-cb-deadlock-{}.txt", std::process::id()));
        let body = std::fs::read_to_string(&path).expect("看门狗应已落盘工件");
        assert!(body.contains("huiyu-gui callback deadlock dump"), "工件正文头缺失:\n{body}");
        assert!(body.contains("view=9001"), "工件应含卡住的视图探针:\n{body}");
        assert!(body.contains("handler=e2e_deadloop"), "工件应含 handler 名:\n{body}");
        assert!(body.contains("phase=in-callback"), "工件应含阶段:\n{body}");

        // 清理：移除测试探针并删工件，不污染同进程后续。
        {
            let mut st = state();
            st.inflight.remove(&9001);
            st.probes.remove(&9001);
        }
        let _ = std::fs::remove_file(&path);
    }

    /// P1a：泵若死在「持着调度器锁」的循环里，看门狗 dump 不得阻塞，而是降级成占位文本。
    #[test]
    fn stalled_dump_degrades_when_state_lock_is_held() {
        let guard = state(); // 本线程持锁，模拟「泵死在持锁循环」
        // std::sync::Mutex 的 try_lock 对「已被任何线程（含自己）持着」都返回 Err，
        // 故这里一定走降级分支，而不会阻塞。
        assert_eq!(
            stalled_dump(),
            "state-locked(possible-owner-deadloop)",
            "拿不到 STATE 锁时必须降级，绝不能让看门狗跟着卡死"
        );
        drop(guard);
    }

    /// 看门狗快照与日志/工件读同一份 `probes`，但**不**写 `warned`
    /// （否则一次判死会把泵内重查的告警冷却打掉，让下一次真快回调被静默）。
    ///
    /// 另一处与 `stalled_rows_in` 的区别：这里**不卡阈值**——看门狗判的是「整体已静止」，
    /// 此时任何在途探针都是现场的一部分，漏掉反而丢线索。
    #[test]
    fn stalled_heads_mirror_probes_without_touching_the_warn_cooldown() {
        let vid_a = 96;
        let vid_b = 97;
        {
            let mut st = state();
            st.inflight.insert(vid_a);
            st.inflight.insert(vid_b);
            push(&mut st, vid_a, item("q", EventType::Click, 7, 0));
            let now = Instant::now();
            st.probes.insert(vid_a, probe_at(now, Phase::InCallback, 900, "on_click", 3, None));
            st.probes.insert(vid_b, probe_at(now, Phase::WaitViewLock, 100, "on_load", 1, None));
        }

        let rows = stalled_heads();
        let ours: Vec<_> = rows
            .iter()
            .filter(|r| r.view_id == vid_a || r.view_id == vid_b)
            .collect();
        assert_eq!(ours.len(), 2, "在途视图都必须出现（不分阈值：整体已静止）");
        assert_eq!(ours[0].view_id, vid_a, "停留最久的在前，与 dump 同口径");
        assert_eq!(ours[0].phase, "in-callback", "阶段串是日志契约，钩子拿到的必须同源");
        assert_eq!(ours[0].handler, "on_click");
        assert_eq!(ours[0].queued, 1);
        assert_eq!(ours[0].rounds, 3);

        {
            let st = state();
            assert!(st.probes[&vid_a].warned.is_none(), "读快照不得打掉泵内重查的告警冷却");
            assert!(st.probes[&vid_b].warned.is_none());
        }

        // 收尾：清掉全局 STATE 的残留，避免影响并行用例。
        {
            let mut st = state();
            st.inflight.remove(&vid_a);
            st.inflight.remove(&vid_b);
            st.probes.remove(&vid_a);
            st.probes.remove(&vid_b);
            st.queues.remove(&vid_a);
            st.queues.remove(&vid_b);
        }
    }

    /// 泵尾让出的判据：只看「队列里是否还躺着东西」，常态（无积压）一律不让出。
    #[test]
    fn pump_yield_happens_only_while_a_queue_actually_holds_items() {
        let mut st = State::default();
        let vid = 90;
        assert!(!has_backlog_in(&st), "空表 ⇒ 不让出（这是「常态零成本」的那一半）");

        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        assert!(has_backlog_in(&st), "有积压 ⇒ 泵尾必须给回调任务一个 poll 窗口");

        st.inflight.insert(vid);
        take_next_in(&mut st, vid).unwrap();
        assert!(!has_backlog_in(&st), "正在跑但队列已空 ⇒ 不必让出");

        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        assert!(has_backlog_in(&st), "在途期间新入队的条目同样算积压");
    }

    /// `advice §6.1`：泵尾一次要让**有界的多轮**，不是只让一次。
    ///
    /// 一次 `yield_now` 只换一个 poll 窗口，而同拍齐发的多条定时器回调在视图队列里排成一串，
    /// 于是「这拍跑 1 轮、下拍空 1 轮」交替（台账读数 `1 轮:5682 / 0 轮:189`）。这里钉住判据的
    /// 三个方向：排空即停（常态零成本不变）、有积压就让到配额、配额 0 退回旧行为。
    #[test]
    fn pump_yields_up_to_the_quota_while_the_backlog_drains() {
        assert!(!should_yield(0, false, PUMP_YIELD_ROUNDS), "无积压 ⇒ 一轮都不该让");
        assert!(!should_yield(PUMP_YIELD_ROUNDS, true, PUMP_YIELD_ROUNDS), "到配额 ⇒ 必须停，防自灌积压钉死泵");
        assert!(should_yield(0, true, PUMP_YIELD_ROUNDS), "有积压 ⇒ 至少要能让一轮");

        let mut done = 0;
        while should_yield(done, true, PUMP_YIELD_ROUNDS) {
            done += 1;
        }
        assert_eq!(done, PUMP_YIELD_ROUNDS, "积压不空时应让满配额（旧的「一拍一轮」限额已放开）");
        assert!(!should_yield(0, true, 0), "`HYGUI_CB_YIELD_ROUNDS=0` ⇒ 彻底不让出，env 开关须真的有效");
        const { assert!(PUMP_YIELD_ROUNDS >= 4, "配额小到接近 1 等于没改：同拍齐发的定时器须能在当拍排空"); }
    }

    /// `advice §6.1` 的行为门禁：把「让出」与「回调任务每轮跑掉一条」拼起来看收敛——
    /// 两条积压必须在**同一拍**内被两轮让出跑完，且跑完立刻停止让出（不把泵钉在空转上）。
    #[test]
    fn yielding_drains_a_two_item_backlog_within_one_tick() {
        let mut st = State::default();
        let vid = 91;
        push(&mut st, vid, item("tick_10ms", EventType::Click, 7, 0));
        push(&mut st, vid, item("tick_1000ms", EventType::Click, 7, 1));
        st.inflight.insert(vid);

        let mut rounds = 0;
        while should_yield(rounds, has_backlog_in(&st), PUMP_YIELD_ROUNDS) {
            // 一次 poll 窗口 ≈ 回调任务跑掉队首一条（真实泵里每轮还会 await 绑定重放）。
            assert!(take_next_in(&mut st, vid).is_some(), "第 {rounds} 轮必须取到待执行回调");
            rounds += 1;
        }
        assert_eq!(rounds, 2, "两条积压须在当拍被两轮让出跑完；旧版只让一次 ⇒ 第二条拖到下一拍");
        assert!(!has_backlog_in(&st), "排空后判据须立刻转假，多让的那些轮不得变成空转");
    }

    ///   的**行为**门禁：回调任务中途 panic 也必须把在途标记收掉，且不得丢队列条目。
    ///
    /// 走的是真实 [`InflightGuard::drop`]（不是它的纯内核），因此这一条能同时钉住三件事：
    /// 标记被清、条目原样留在队列、以及 core 单测环境（无 TaskOps 槽位）下「补排水起不来」时
    /// 必须**反认领**，而不是留一个 `inflight` 僵尸 —— 那正是现场「此后点什么都没反应」的形态。
    #[test]
    fn inflight_guard_reclaims_the_mark_even_when_the_task_panics_midway() {
        let vid = 95;
        {
            let mut st = state();
            st.inflight.insert(vid);
            push(&mut st, vid, item("boom", EventType::Click, 7, 0));
            st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "boom", 2, None));
        }
        // 只拦住抛出来的值，不动全局 panic hook（那会与并行跑的其他测试相互干扰）。
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = InflightGuard { view_id: vid };
            panic!("回调体模拟炸锅");
        }));
        assert!(r.is_err());
        {
            let st = state();
            assert!(!st.inflight.contains(&vid), "panic 后在途标记必须被兜底清掉，否则该视图永久只入队");
            assert_eq!(
                st.queues.get(&vid).map(|q| q.len()),
                Some(1),
                "条目必须留在队列里等下一次起任务（兜底只回收标记，不得顺带丢事件）"
            );
            assert!(
                !st.probes.contains_key(&vid),
                "补排水起不来 ⇒ 探针随反认领一并回收，不能留个指不到任务的 phase"
            );
        }
        // 回收后该视图必须能重新被受理：本环境无槽位 ⇒ 走串行兜底，且完全不记账。
        assert!(
            CallbackScheduler::submit(vid, item("next", EventType::Click, 7, 1)).is_some(),
            "标记被兜底回收后，下一次提交必须回到「可起任务」的常态"
        );
        assert_eq!(
            state().queues.get(&vid).map(|q| q.len()),
            Some(1),
            "串行兜底不该往队列里再加东西（剩下的只有 panic 前那一条）"
        );
        // 收尾自清：别把全局 STATE 里的残留留给其他测试。
        CallbackScheduler::forget(vid);
        assert!(!state().queues.contains_key(&vid));
    }

    /// **钩子作用域**的降级分支。
    ///
    /// 钉住三件在真机上看不出来的事：
    /// 1. 钩子内请求本视图服务 ⇒ 判为重入且**记进掩码**（去重：同一服务请求两次仍是一位）；
    /// 2. 钩的是**别的视图**不得牵连本作用域（跨视图并行时必须各判各的）；
    /// 3. 回调分支优先于钩子分支（两层作用域同时成立时只走转投消息那一条，
    ///    否则「消息 + 就地补做」各来一遍，等于把同一轮回灌付两次）。
    #[test]
    fn lifecycle_scope_defers_by_mask_and_yields_to_the_callback_branch() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let vid = 9_900_001u64;

        // 作用域外（泵侧 / 单测裸调用）一律不降级——漏这条就会把正常同步整轮吞掉。
        assert!(!defer_service_if_reentrant(vid, DeferredService::DataSync), "泵侧不得被判为重入");

        let ((), mask) = rt.block_on(scoped_lifecycle(vid, async move {
            assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            assert!(defer_service_if_reentrant(vid, DeferredService::LayoutReplay));
            assert!(
                !defer_service_if_reentrant(vid + 1, DeferredService::AttrReplay),
                "钩子作用域只对本视图生效，别的视图去等自己的锁是合法的"
            );
        }));
        assert_eq!(
            mask,
            DeferredService::DataSync.bit() | DeferredService::LayoutReplay.bit(),
            "同一服务重复请求须去重，未请求过的位不得凭空出现"
        );
        assert!(
            !defer_service_if_reentrant(vid, DeferredService::DataSync),
            "作用域结束必须复位，否则残留会把该视图此后所有同步都吞掉"
        );

        // 回调 + 钩子两层作用域同时成立：走回调那支（转投消息），钩子掩码须保持为空。
        let ((), nested_mask) = rt.block_on(scoped_lifecycle(vid, async {
            let ((), _yields) = scoped(vid, async {
                assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            })
            .await;
        }));
        assert_eq!(nested_mask, 0, "回调分支已把请求转投泵，钩子侧不得再补做一遍");
    }

    /// 外部模态等待租约的串行闸：`has_external_wait` 是进程级的，
    /// 与 `cancel_stalled_best_effort` 的全量回退用例并发会互相干扰。
    #[cfg(not(target_arch = "wasm32"))]
    static EXTERNAL_WAIT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 外部模态等待租约：登记 / 嵌套引用计数 / 析构清零，且只豁免持有者视图。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn external_wait_lease_tracks_nested_guards_and_exempts_only_owner() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let (owner, other) = (9_900_101u64, 9_900_102u64);
        assert!(!has_external_wait());
        rt.block_on(CALLBACK_VIEW.scope(owner, async {
            assert_eq!(current_callback_view(), Some(owner));
            let first = begin_external_wait();
            assert!(has_external_wait() && is_external_waiting(owner));
            assert!(!is_external_waiting(other), "只豁免持有租约的视图");
            let second = begin_external_wait();
            assert!(has_external_wait(), "同一视图嵌套租约仍生效");
            drop(first);
            assert!(is_external_waiting(owner), "内层租约仍在，不得提前豁免失效");
            drop(second);
            assert!(!has_external_wait() && !is_external_waiting(owner), "末层析构即清零");
        }));
    }

    /// 看门狗误报的核心回归：原生目录选择器等待用户超过 18s 期间，
    /// 定点取消不得打断持租约的回调，更不得回退「全量取消」。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn cancel_stalled_best_effort_never_cancels_external_waiter() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let vid: ViewId = 9_900_201;
        let token = cancel_token_in(&mut state(), vid);
        let heads = vec![StallRow {
            view_id: vid,
            phase: "in-callback",
            held_ms: 25_000,
            handler: "on_menu_open".to_string(),
            queued: 0,
            rounds: 2,
        }];
        rt.block_on(CALLBACK_VIEW.scope(vid, async {
            let wait = begin_external_wait();
            assert_eq!(
                cancel_stalled_best_effort(&heads),
                0,
                "模态等待期间不得定点取消，也不得回退全量取消"
            );
            assert!(!token.is_cancelled(), "在途的 pick_folder 回调必须继续活着");
            drop(wait);
            assert_eq!(
                cancel_stalled_best_effort(&heads),
                1,
                "租约撤销后若真的卡住，正常取消链须照常生效"
            );
            assert!(token.is_cancelled());
        }));
    }
}
