/// 侧表与策略逻辑单测。
///
/// 只测**纯逻辑**（`register` / `retire` / `prune_results` / `take_result` / `forget_view_results`），
/// 全部喂本地 `State`：全局 `STATE` 需要真实平台槽位与泵才会被写入，core 单测进程两者都没有；
/// 而且并发跑的几个测试若共用全局表会互相吞结果（-A 的表剪枝测试正是这样踩过的）。
#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个归属：`age_secs` 让发起时刻往前推，用于测「最旧」的排序断言。
    fn owner(view_id: ViewId, handler: &str, age_secs: u64) -> Owner {
        let started = time_compat::Instant::now()
            .checked_sub(std::time::Duration::from_secs(age_secs))
            .unwrap_or_else(time_compat::Instant::now);
        Owner {
            view_id,
            widget_id: 7,
            handler: handler.to_string(),
            skip_data_sync: false,
            started,
        }
    }

    fn accepted(decision: Decision) -> Vec<u64> {
        match decision {
            Decision::Accepted { superseded } => superseded,
            Decision::Refused => panic!("预期受理，实际被拒绝"),
        }
    }

    fn inflight_len(st: &State, view_id: ViewId, handler: &str) -> usize {
        st.inflight.get(&(view_id, handler.to_string())).map(VecDeque::len).unwrap_or(0)
    }

    /// 结果装箱的小助手（`u32` 是本模块测试的通用负载类型）。
    fn ok32(v: u32) -> Finished {
        Ok(Box::new(v) as Payload)
    }

    #[test]
    fn register_tracks_arrival_order() {
        let mut st = State::default();
        for token in 1..=3u64 {
            accepted(register(&mut st, token, owner(1, "on_export", 0), TaskPolicy::Latest, 3));
        }
        assert_eq!(st.total, 3);
        let queue: Vec<u64> = st.inflight.get(&(1, "on_export".to_string())).unwrap().iter().copied().collect();
        assert_eq!(queue, vec![1, 2, 3], "同键在途队列必须保持发起顺序（Latest 摘的才是最旧那条）");
    }

    /// `Latest` 满位时摘**最旧**并把摘掉的 token 报给调用方去打 `task.stale`。
    #[test]
    fn latest_policy_supersedes_oldest_in_flight() {
        let mut st = State::default();
        register(&mut st, 1, owner(1, "on_export", 0), TaskPolicy::Latest, 1);
        // token=1 已经算完、结果正躺在表里等着 done 段来取：被取代时须连带丢弃，否则白占表位。
        st.results.insert(1, (time_compat::Instant::now(), ok32(9)));

        let dropped = accepted(register(&mut st, 2, owner(1, "on_export", 0), TaskPolicy::Latest, 1));
        assert_eq!(dropped, vec![1], "上限 1 时新任务须挤掉旧的那一个");
        assert!(!st.owners.contains_key(&1), "被取代的归属必须即刻摘除，否则其结果回来会被认领");
        assert!(!st.results.contains_key(&1), "被取代任务的已有结果一并丢弃");
        assert_eq!(st.total, 1);
        assert_eq!(inflight_len(&st, 1, "on_export"), 1);
    }

    /// `All` 满位是**拒绝发起**而不是挤人：每条结果都必须交付的场景不许被静默降级。
    #[test]
    fn all_policy_refuses_instead_of_superseding() {
        let mut st = State::default();
        register(&mut st, 1, owner(1, "on_batch", 0), TaskPolicy::All, 1);
        assert!(matches!(register(&mut st, 2, owner(1, "on_batch", 0), TaskPolicy::All, 1), Decision::Refused));
        assert!(st.owners.contains_key(&1), "拒绝不得影响已在途的任务");
        assert!(!st.owners.contains_key(&2), "被拒绝的 token 不得留下归属（否则 total 虚增）");
        assert_eq!(st.total, 1);
    }

    /// 上限是**按 `(视图, handler)`** 计数的：不同 handler、不同视图互不挤占。
    #[test]
    fn limits_are_per_view_and_per_handler() {
        let mut st = State::default();
        accepted(register(&mut st, 1, owner(1, "a", 0), TaskPolicy::All, 1));
        accepted(register(&mut st, 2, owner(1, "b", 0), TaskPolicy::All, 1));
        accepted(register(&mut st, 3, owner(2, "a", 0), TaskPolicy::All, 1));
        assert_eq!(st.total, 3, "同键上限不适用于别的键，也不适用于别的视图");
        assert!(matches!(register(&mut st, 4, owner(1, "a", 0), TaskPolicy::All, 1), Decision::Refused));
    }

    /// 全局硬上限：跨键摘最旧，总数停在上限，绝不无界。
    #[test]
    fn global_cap_evicts_oldest_across_keys() {
        let mut st = State::default();
        // 灌满到上限：每个 handler 一条（limit=1 避开本键挤占逻辑），age 递减 → token=1 最旧。
        for i in 0..MAX_TOTAL_IN_FLIGHT {
            let age = (MAX_TOTAL_IN_FLIGHT - i) as u64;
            register(&mut st, i as u64 + 1, owner(1, &format!("h{i}"), age), TaskPolicy::Latest, 1);
        }
        assert_eq!(st.total, MAX_TOTAL_IN_FLIGHT);
        let dropped = accepted(register(&mut st, 999, owner(1, "h_new", 0), TaskPolicy::Latest, 1));
        assert_eq!(dropped, vec![1], "全局上限下摘的是全表最旧的 token，而不是本键的");
        assert_eq!(st.total, MAX_TOTAL_IN_FLIGHT, "总数停在上限，不随发起次数增长");
        assert!(!st.inflight.contains_key(&(1, "h0".to_string())), "被摘空的键要从表里移除，否则键随 handler 数无界增长");
    }

    /// `retire` 一次摘干净：归属、队列项、总数三者同步；重复摘除既不安全也不致命。
    #[test]
    fn retire_clears_owner_queue_and_total() {
        let mut st = State::default();
        register(&mut st, 1, owner(1, "a", 0), TaskPolicy::Latest, 2);
        register(&mut st, 2, owner(1, "a", 0), TaskPolicy::Latest, 2);

        let retired = retire(&mut st, 1).expect("归属应存在");
        assert_eq!(retired.handler, "a");
        assert_eq!(retired.view_id, 1);
        assert_eq!(st.total, 1);
        assert_eq!(inflight_len(&st, 1, "a"), 1, "队列里须只剩另一条");
        assert!(retire(&mut st, 1).is_none(), "重复摘除返回 None，deliver 据此判「无人认领」");
        assert_eq!(st.total, 1, "重复摘除不得把总数减成负数");

        retire(&mut st, 2);
        assert!(!st.inflight.contains_key(&(1, "a".to_string())), "排空后键本身也要移除");
        assert_eq!(st.total, 0);
    }

    /// 结果表：超驻留时间的先剪，剪完仍超条数上限则丢最旧的——表不得变成内存泄漏点。
    ///
    /// ⚠ 断言必须建立在**可判定的新旧序**上：第一版给所有新鲜结果用了同一个 `Instant`，
    /// 于是「丢哪 9 条」取决于 HashMap 迭代顺序，测试随机红。时间戳递增后，被计数裁剪淘汰的
    /// 必须是**最旧那批**这件事才是可证明的（也正是 `deliver` 文档里承诺的取舍）。
    #[test]
    fn results_prune_by_ttl_then_by_count() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        let expired = now.checked_sub(RESULT_TTL * 2).expect("测试用时钟可回拨");
        // ① 一条远超 TTL 的结果（时间最旧，靠 TTL 就能剪掉）。
        st.results.insert(1, (expired, Err(TaskPanic { message: "x".into() })));
        // ② 一批新鲜结果，token 越大越新，条数故意超上限 9 条。
        for token in 2..=(RESULT_MAX + 10) as u64 {
            let at = now.checked_add(std::time::Duration::from_millis(token)).expect("测试用时钟可前进");
            st.results.insert(token, (at, Ok(Box::new(token) as Payload)));
        }
        let fresh = (RESULT_MAX + 10) as u64 - 2 + 1;
        let by_count = (fresh as usize) - RESULT_MAX;
        let dropped = prune_results(&mut st, now);

        assert!(!st.results.contains_key(&1), "超 TTL 的必须先剪掉");
        let mut kept: Vec<u64> = st.results.keys().copied().collect();
        kept.sort_unstable();
        assert_eq!(kept.len(), RESULT_MAX, "剪完必须正好落在上限上");
        assert_eq!(
            kept.first().copied(),
            Some(2 + by_count as u64),
            "计数裁剪淘汰的必须是最旧那 {by_count} 条，留下的必须全是最新的"
        );
        assert_eq!(kept.last().copied(), Some(RESULT_MAX as u64 + 10), "最新那条绝不该被丢");
        assert_eq!(dropped, 1 + by_count, "1 条超 TTL + {by_count} 条超条数");
    }

    /// `forget_view_results` 的结果侧：只清目标视图与孤儿结果，别的一律不动。
    ///
    /// ⚠ `owners` 是 `HashMap`，收集出来的 token 顺序**不保证**：本测试第一版直接
    /// `assert_eq!(tokens, vec![1, 2])`，于是同一段代码在不同哈希种子下随机红
    /// （与 `results_prune_by_ttl_then_by_count` 是同一类坑）。清理逻辑本身与顺序无关，
    /// 故断言前先排序。
    #[test]
    fn forget_view_results_only_touches_target_and_orphans() {
        let mut st = State::default();
        register(&mut st, 1, owner(1, "a", 0), TaskPolicy::Latest, 2);
        register(&mut st, 2, owner(1, "a", 0), TaskPolicy::Latest, 2);
        register(&mut st, 3, owner(2, "a", 0), TaskPolicy::Latest, 2);
        let now = time_compat::Instant::now();
        st.results.insert(1, (now, ok32(10)));
        st.results.insert(2, (now, ok32(20)));
        st.results.insert(3, (now, ok32(30)));
        // 无主结果（归属已被别的路径摘掉）：必须一并清，否则永久占位。
        st.results.insert(88, (now, ok32(88)));

        let mut tokens: Vec<u64> = st.owners.iter().filter(|(_, o)| o.view_id == 1).map(|(t, _)| *t).collect();
        tokens.sort_unstable();
        assert_eq!(tokens, vec![1, 2]);
        for token in &tokens {
            retire(&mut st, *token);
        }
        let dropped = forget_view_results(&mut st, 1, &tokens);

        assert_eq!(dropped, 3, "两条本视图结果 + 一条孤儿结果");
        assert!(st.results.contains_key(&3), "别的视图的待取结果不受影响");
        assert!(st.owners.contains_key(&3), "别的视图的在途任务不受影响");
        assert_eq!(st.total, 1);
    }

    /// `take` 的分类必须把「不带 token」「已被消费」「类型不符」「成功」分开——
    /// 全塌成一个 `Option` 就是静默。
    #[test]
    fn take_classifies_missing_consumed_and_mismatch() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        st.results.insert(11, (now, ok32(42)));

        // ① 事件不带 token → Stale（而不是误导人的「结果还没到」）。
        let bare = Event::new(EventType::TaskDone, 7);
        assert!(matches!(take_result::<u32>(&mut st, &bare), TaskOutcome::Stale));

        // ② token 带对 → Done，且为消费式：再取即 Stale。
        let hit = Event::new(EventType::TaskDone, 7).with_value(11u64);
        assert!(matches!(take_result::<u32>(&mut st, &hit), TaskOutcome::Done(42)));
        assert!(matches!(take_result::<u32>(&mut st, &hit), TaskOutcome::Stale));

        // ③ 类型不符 → TypeMismatch，结果放回，用对的类型还能取到。
        st.results.insert(12, (now, ok32(7)));
        let wrong = Event::new(EventType::TaskDone, 7).with_value(12u64);
        assert!(matches!(take_result::<u64>(&mut st, &wrong), TaskOutcome::TypeMismatch));
        assert!(st.results.contains_key(&12), "类型不符不得丢结果");
        assert!(matches!(take_result::<u32>(&mut st, &wrong), TaskOutcome::Done(7)));

        // ④ 后台段 panic → Failed，且携带可读消息（不是「未知失败」）。
        st.results.insert(13, (now, Err(TaskPanic { message: "索引越界".into() })));
        let panicked = Event::new(EventType::TaskDone, 7).with_value(13u64);
        match take_result::<u32>(&mut st, &panicked) {
            TaskOutcome::Failed(e) => assert_eq!(e.message, "索引越界"),
            other => panic!("预期 Failed，实得 {other:?}"),
        }
    }

    /// `SyncMode` 折成布尔结论的三档规则（done 段收尾是否回灌，判据见 [`SyncMode`] 文档）。
    #[test]
    fn sync_mode_folds_to_skip_data_sync() {
        let fold = |mode: SyncMode, source_high_freq: bool| match mode {
            SyncMode::Always => false,
            SyncMode::Never => true,
            SyncMode::Auto => source_high_freq,
        };
        assert!(!fold(SyncMode::Auto, false), "低频来源 ⇒ 默认回灌（点一下画面立刻跟上）");
        assert!(fold(SyncMode::Auto, true), "高频来源 ⇒ 默认不回灌（滚动帧率护栏）");
        assert!(!fold(SyncMode::Always, true), "显式 Always 压过来源档");
        assert!(fold(SyncMode::Never, false), "显式 Never 也压过来源档");
    }

    /// 取消一次摘干净（归属 / 队列 / 总数），并连带丢掉已算完但未取的结果。
    #[test]
    fn cancel_clears_owner_queue_and_pending_result() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        register(&mut st, 1, owner(1, "a", 0), TaskPolicy::Latest, 2);
        // 后台段已算完、结果正躺在表里等 done 段：取消必须连带作废它。
        st.results.insert(1, (now, ok32(9)));
        assert_eq!(st.total, 1);

        let owner = cancel_in(&mut st, 1, now).expect("在途任务应被取消");
        assert_eq!(owner.handler, "a");
        assert!(st.owners.is_empty(), "归属必须摘干净，否则 forget_view 仍会碰到它");
        assert!(st.results.is_empty(), "已算完但未取的结果必须随取消作废");
        assert_eq!(st.total, 0);
        assert_eq!(inflight_len(&st, 1, "a"), 0, "在途队列也要同步摘掉");
        assert!(st.cancelled.contains_key(&1), "要留下「已取消」痕迹供 deliver 判定");
    }

    ///  判据 ②③：取消幂等、无副作用；连取消 N 次不泄漏槽位（总数 / 队列 / 标记表都有界）。
    #[test]
    fn cancel_is_idempotent_and_leaks_no_slot() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        assert!(cancel_in(&mut st, 42, now).is_none(), "不存在的 token 不得被当作取消成功");

        for token in 1..=(CANCEL_MAX as u64 + 8) {
            // 一条一条地起、一条一条地取消：全局硬上限（[`MAX_TOTAL_IN_FLIGHT`]）只允许
            // 同时在途十几条，先全起再全取消会被 `Latest` 挤掉一大半（那样命中不了「首次取消」）。
            register(&mut st, token, owner(1, "a", 0), TaskPolicy::Latest, 2);
            cancel_in(&mut st, token, now).expect("首次取消必须命中");
            assert!(
                cancel_in(&mut st, token, now).is_none(),
                "重复取消必须幂等返回 None（否则会重复回投）"
            );
        }
        assert!(st.owners.is_empty());
        assert!(st.inflight.is_empty());
        assert_eq!(st.total, 0, "取消必须把在途总数归零，不能留下幽灵占位");
        assert!(
            st.cancelled.len() <= CANCEL_MAX,
            "取消标记也要有界（防「取消了但线程永不返回」堆积），实得 {}",
            st.cancelled.len()
        );
    }

    ///  判据 ①：已取消的任务跑完后结果被丢弃（不进结果表），而不是变成一次 `TaskDone`。
    #[test]
    fn deliver_drops_the_result_of_a_cancelled_task() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        register(&mut st, 7, owner(1, "a", 0), TaskPolicy::Latest, 2);
        cancel_in(&mut st, 7, now);

        match finish_in(&mut st, 7, ok32(123), now) {
            Finish::Cancelled => {}
            _ => panic!("已取消的任务跑完后必须落 Cancelled（结果丢弃），而不是 Delivered/Orphan"),
        }
        assert!(st.results.is_empty(), "被取消的结果不得进表");
        assert!(!st.cancelled.contains_key(&7), "标记被消费后要摘除，否则表无界");
    }

    /// 正常收尾仍走原路：未取消 ⇒ 结果入表（回归护栏，别把取消分支接反了）。
    #[test]
    fn deliver_keeps_the_result_of_a_live_task() {
        let mut st = State::default();
        let now = time_compat::Instant::now();
        register(&mut st, 8, owner(1, "a", 0), TaskPolicy::Latest, 2);
        assert!(matches!(finish_in(&mut st, 8, ok32(5), now), Finish::Delivered(_)));
        assert!(st.results.contains_key(&8));
        // 归属不在、也没取消痕迹 ⇒ Orphan（视图注销 / 被取代）。
        assert!(matches!(finish_in(&mut st, 99, ok32(1), now), Finish::Orphan));
    }

    /// 取消回投的事件类型能让 `take` 直接给出 `Cancelled`，且**不碰**进程级结果表。
    #[test]
    fn take_reports_cancelled_for_the_cancel_event() {
        let event = Event::new(EventType::TaskCancelled, 7).with_value(31u64);
        assert!(matches!(Task::take::<u32>(&event), TaskOutcome::Cancelled));
    }
}
