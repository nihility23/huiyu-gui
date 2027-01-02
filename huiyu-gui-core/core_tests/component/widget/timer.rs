#[cfg(test)]
mod tests {
    use super::*;

    /// 固定频率：首个 tick 只建锚点，满一个周期后触发一次并推进锚点。
    #[test]
    fn interval_fires_per_period() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_interval(1000);
        t.start();
        // now 取一个 epoch 量级的值，贴近真实运行
        let base = 1_700_000_000_000u64;
        assert!(!t.tick(base), "启动帧不应立即触发");
        assert_eq!(t.next_due(), base + 1000);
        assert!(!t.tick(base + 999));
        assert!(t.tick(base + 1000));
        assert_eq!(t.fire_count(), 1);
        assert!(t.tick(base + 2000));
        assert_eq!(t.fire_count(), 2);
    }

    /// 落后超过一个周期（挂起/后台节流）时重锚到 now+interval，不补发积压。
    #[test]
    fn interval_does_not_emit_backlog() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_interval(1000);
        t.start();
        let base = 1_700_000_000_000u64;
        t.tick(base);
        // 一次性跨过 10 个周期：只补发本次到点的那一次，其后锚点回到 now+interval
        assert!(t.tick(base + 10_000));
        assert_eq!(t.fire_count(), 1);
        assert_eq!(t.next_due(), base + 11_000);
    }

    /// `repeat: false` 触发一次后自动停止。
    #[test]
    fn single_shot_stops() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_interval(500);
        t.repeat = false;
        t.start();
        let base = 1_700_000_000_000u64;
        t.tick(base);
        assert!(t.tick(base + 500));
        assert!(!t.is_running());
        assert!(!t.tick(base + 1000));
        assert_eq!(t.fire_count(), 1);
    }

    /// 表达式规范化：5 字段补秒、`?` 换 `*`、单 token 宏与 6 字段原样透传。
    #[test]
    fn normalize_cron_forms() {
        assert_eq!(Timer::normalize_cron("*/5 * * * *"), "0 */5 * * * *");
        assert_eq!(Timer::normalize_cron("0 30 9 ? * 2"), "0 30 9 * * 2");
        assert_eq!(Timer::normalize_cron("0 30 9 1,15 * *"), "0 30 9 1,15 * *");
        assert_eq!(Timer::normalize_cron("@hourly"), "@hourly");
        assert_eq!(Timer::normalize_cron("0 0 1 1 * 2030"), "0 0 1 1 * 2030");
    }

    /// 6 字段（秒级）表达式可解析，且下一次命中严格晚于给定时刻、落在 5 秒网格上。
    #[test]
    fn cron_six_field() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_cron("*/5 * * * * *");
        assert!(t.cron_error().is_none(), "cron 解析失败: {:?}", t.cron_error());
        t.set_timezone_offset(Some(0)); // UTC：让网格与 epoch 毫秒对齐，便于断言
        let base: u64 = 1_700_000_000_000; // 不是 5 秒整点
        let next = t.next_cron_ms(base).expect("应能求出下一次命中");
        assert!(next > base && next - base <= 5000, "next={next} base={base}");
        assert_eq!(next % 5000, 0);
    }

    /// 标准 5 字段 crontab 经规范化后可解析（本库原生要求 6/7 字段）。
    #[test]
    fn cron_five_field_normalized() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_cron("*/2 * * * *");
        assert!(t.cron_error().is_none(), "cron 解析失败: {:?}", t.cron_error());
        t.set_timezone_offset(Some(480)); // 东八区
        let next = t.next_cron_ms(1_700_000_000_000);
        assert!(next.is_some());
    }

    /// Quartz 风格的 `?` 占位（Spring/QingTao 常见写法）不应导致解析失败。
    #[test]
    fn cron_accepts_question_mark() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_cron("0 30 9 ? * 2");
        assert!(t.cron_error().is_none(), "cron 解析失败: {:?}", t.cron_error());
    }

    /// 非法表达式：记录错误、且不退回 interval 模式（永不触发）。
    #[test]
    fn invalid_cron_never_fires() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_interval(100);
        t.set_cron("not a cron");
        assert!(t.cron_error().is_some());
        t.start();
        let base = 1_700_000_000_000u64;
        for i in 0..5 {
            assert!(!t.tick(base + i * 1000));
        }
        assert_eq!(t.fire_count(), 0);
        assert!(t.is_running(), "非法表达式不应自行停止");
    }

    /// cron 模式下 interval 不参与触发：未到命中点时即便过了多个 interval 也不发信号。
    #[test]
    fn cron_mode_ignores_interval() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_interval(10);
        t.set_cron("0 0 * * * *"); // 每小时整点
        t.set_timezone_offset(Some(0));
        t.start();
        let base: u64 = 1_700_000_000_500; // 距下个整点 > 10ms
        assert!(!t.tick(base));
        let due = t.next_due();
        assert!(due > base && due.is_multiple_of(3_600_000), "due={due}");
        assert!(!t.tick(due - 1));
        assert!(t.tick(due));
        assert_eq!(t.fire_count(), 1);
    }

    /// 未指定 `timezone-offset` 时走设备本地时区：不得 panic，且仍能求出下一次。
    #[test]
    fn local_timezone_path_is_available() {
        let mut t = Timer::new(0.0, 0.0, 0.0, 0.0);
        t.set_cron("*/10 * * * * *");
        assert!(t.timezone_offset_minutes.is_none());
        assert!(t.next_cron_ms(1_700_000_000_000).is_some());
    }

    /// 整树重建后旧锚点/触发计数原地接续：新实例不再以 `now + interval` 重新建锚，
    /// 刷新节拍不因全量更新被打乱。
    #[test]
    fn runtime_state_keeps_anchor_across_rebuild() {
        let base = 1_700_000_000_000u64;
        let mut old = Timer::new(0.0, 0.0, 0.0, 0.0);
        old.interval_ms = 1000;
        old.running = true;
        old.tick(base); // 建锚：next_due = base + 1000
        old.tick(base + 1000); // 触发一次，锚点推进到 base + 2000
        assert_eq!(old.fire_count(), 1);
        let state = Widget::runtime_state_snapshot(&old, &[]).expect("已锚定的定时器应出快照");

        // 模拟重建后的全新实例（DSL 声明 running: true / interval: 1000）。
        let mut fresh = Timer::new(0.0, 0.0, 0.0, 0.0);
        fresh.set_interval(1000);
        fresh.start();
        Widget::restore_runtime_state(&mut fresh, state);
        assert_eq!(fresh.fire_count(), 1);
        assert_eq!(fresh.next_due(), base + 2000, "旧锚点应原样接续");
        assert!(!fresh.tick(base + 1999));
        assert!(fresh.tick(base + 2000), "在新实例上仍按旧锚点准时触发");
    }

    /// 未锚定的新定时器无运行期态可搬。
    #[test]
    fn runtime_state_is_none_for_unanchored_timer() {
        let t = Timer::new(0.0, 0.0, 0.0, 0.0);
        assert!(Widget::runtime_state_snapshot(&t, &[]).is_none());
    }

    /// `interval` 用 `{{}}` 绑定：旧锚点按旧周期算出，不得盖掉绑定重放后的新配置。
    #[test]
    fn runtime_state_drops_anchor_when_interval_is_bound() {
        let base = 1_700_000_000_000u64;
        let mut old = Timer::new(0.0, 0.0, 0.0, 0.0);
        old.interval_ms = 1000;
        old.running = true;
        old.tick(base);
        let state = Widget::runtime_state_snapshot(&old, &["interval".to_string()])
            .expect("仍应搬运 fire_count");

        let mut fresh = Timer::new(0.0, 0.0, 0.0, 0.0);
        fresh.set_interval(500);
        fresh.start();
        Widget::restore_runtime_state(&mut fresh, state);
        assert_eq!(fresh.next_due(), 0, "旧锚点不适用于新周期，应等下一 tick 重锚");
        assert!(!fresh.tick(base));
        assert_eq!(fresh.next_due(), base + 500, "按新周期建锚");
    }
}
