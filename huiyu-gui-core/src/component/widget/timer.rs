//! Timer 定时器组件（非可视 · 两种触发模式）
//!
//! Timer 不绘制任何像素，只按**固定频率**或 **crontab 表达式**在到点时发一个
//! `@triggered` 信号，由 View 的回调去做真正的状态更新。它复用框架既有的
//! `LoadingTick` 帧驱动（约 33ms/次），与 `frame_animation::FrameAnimation` 同构：
//! 不需要平台定时器、不额外起线程/异步任务，因此桌面 / Web(wasm) / Android / iOS
//! 四端行为完全一致（这也意味着触发精度受帧间隔限制，约 ±1 帧）。
//!
//! 表达式解析走跨平台的纯 Rust [`cron`] crate（依赖 chrono，零 C/FFI），
//! 时间基准走 [`crate::common::time_compat`]（wasm 下由 `web-time` 提供），
//! 时区换算只用 chrono 的**纯时区查表**（不调用系统时钟），避免 wasm 上
//! `Local::now()` 一类的直接 panic 路径。
//!
//! UI 文件示例（固定频率，每 1 秒一次）：
//! ```ui
//! Timer {
//!     id: "tick1s"
//!     interval: 1000
//!     running: true
//!     @triggered: "on_timer_tick"
//! }
//! ```
//!
//! UI 文件示例（crontab，每 5 秒一次；标准 5 字段 crontab 与 6/7 字段均接受）：
//! ```ui
//! Timer {
//!     id: "cron5s"
//!     cron: "*/5 * * * * *"
//!     timezone-offset: 480
//!     @triggered: "on_cron_fire"
//! }
//! ```

use crate::component::widget::widget_trait::Widget;
use chrono::{DateTime, FixedOffset, Local, TimeZone, Utc};
use std::str::FromStr;

/// crontab 语义下的最小时间粒度（秒）。cron 模式的下一次命中至少比当前晚 1 秒，
/// 帧驱动（33ms）快于该粒度时不会产生同秒重复触发。
const CRON_MIN_STEP_MS: u64 = 1000;

/// 定时器组件（非可视）
///
/// 两种模式二选一，**声明了 `cron` 即以 cron 模式为准**（`interval` 被忽略）：
/// - 固定频率：`interval`（毫秒），按「锚点 + n×interval」推进，与帧间隔无关、不累积漂移；
///   若因窗口挂起/后台节流落后超过一个周期，则直接重锚到 `now + interval`，**不补发积压**。
/// - crontab：`cron` 表达式，逐次向 [`cron::Schedule`] 求「严格晚于上次命中」的下一次。
///
/// `running` 时会被登记进注册表的动画集合，从而保证 `LoadingTick` 持续驱动；
/// 触发时**绝不把自己标脏**（非可视组件没有像素可画，标脏会让空脏集合早退短路失效、
/// 把 UI 线程钉在满负荷重绘），视觉副作用全部来自 `@triggered` 回调去改真正可见控件。
pub struct Timer {
    /// 控件 x 坐标（非可视，仅为满足 Widget trait）
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 控件宽度
    pub width: f32,
    /// 控件高度
    pub height: f32,

    /// 是否正在运行（`running: false` 时 tick 直接返回、不发事件）
    pub running: bool,
    /// 固定频率模式的周期（毫秒），最小 1ms
    pub interval_ms: u64,
    /// crontab 模式表达式的原文（非空即进入 cron 模式）
    pub cron: Option<String>,
    /// 是否重复触发；`false` 时触发一次后自动置 `running = false`
    pub repeat: bool,
    /// cron 模式的时区偏移（分钟，东正西负）；`None` = 用设备本地时区，`Some(0)` = UTC
    pub timezone_offset_minutes: Option<i32>,
    /// 累计触发次数（作为 `@triggered` 事件的 value 下发，可直接绑给 Label 显示）
    pub fire_count: u64,
    /// 触发回调名称（对应 @triggered 处理器）
    pub on_triggered: Option<String>,

    /// 解析后的 cron 表达式（`cron_active && schedule.is_none()` 表示表达式非法）
    schedule: Option<cron::Schedule>,
    /// 解析失败原因（构建期告警用；非法表达式不退回 interval，而是永不触发）
    cron_error: Option<String>,
    /// 是否处于 cron 模式（由 [`Timer::set_cron`] 置位）
    cron_active: bool,
    /// 下一次触发的 unix 毫秒时间戳
    next_due_ms: u64,
    /// `next_due_ms` 是否已由本次运行定位过（`start()` 后为 false，首个 tick 建立锚点）
    anchored: bool,
}

impl Timer {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            running: false,
            interval_ms: 1000,
            cron: None,
            repeat: true,
            timezone_offset_minutes: None,
            fire_count: 0,
            on_triggered: None,
            schedule: None,
            cron_error: None,
            cron_active: false,
            next_due_ms: 0,
            anchored: false,
        }
    }

    // ---- 属性写入 ----

    /// 设置固定频率周期（毫秒）。小于 1 按 1 处理；运行中修改会在下个 tick 重新锚定。
    pub fn set_interval(&mut self, interval_ms: u64) {
        self.interval_ms = interval_ms.max(1);
        self.anchored = false;
    }

    /// 设置 crontab 表达式；非空即切换到 cron 模式（`interval` 不再参与触发）。
    ///
    /// 表达式经 `Self::normalize_cron` 规范化后交给 `cron::Schedule` 解析；解析失败
    /// 只记录错误并让定时器**永不触发**（不静默退回 interval 模式，避免"配置写错却按
    /// 另一种频率跑起来"这种更难排查的表现），调用方应检查 [`Timer::cron_error`]。
    pub fn set_cron(&mut self, expr: &str) {
        let expr = expr.trim();
        if expr.is_empty() {
            self.cron = None;
            self.cron_active = false;
            self.schedule = None;
            self.cron_error = None;
            self.anchored = false;
            return;
        }
        let normalized = Self::normalize_cron(expr);
        match cron::Schedule::from_str(&normalized) {
            Ok(sch) => {
                self.schedule = Some(sch);
                self.cron_error = None;
            }
            Err(e) => {
                self.schedule = None;
                self.cron_error = Some(format!("{e} (原始: {expr}, 规范化后: {normalized})"));
            }
        }
        self.cron = Some(expr.to_string());
        self.cron_active = true;
        self.anchored = false;
    }

    /// 设置时区偏移（分钟，东正西负）；`None` 表示使用设备本地时区。仅影响 cron 模式。
    pub fn set_timezone_offset(&mut self, minutes: Option<i32>) {
        self.timezone_offset_minutes = minutes;
        // cron 的命中点与时区绑定，改偏移需重新定位下一次
        self.anchored = false;
    }

    // ---- 运行控制 ----

    /// 启动定时器（从下一个周期/命中点开始，不会立即补发一次）
    pub fn start(&mut self) {
        self.running = true;
        self.anchored = false;
    }

    /// 停止定时器（保留 `fire_count`，重新 `start()` 后继续累加）
    pub fn stop(&mut self) {
        self.running = false;
        self.anchored = false;
    }

    /// 复位累计次数并丢弃当前锚点
    pub fn reset(&mut self) {
        self.fire_count = 0;
        self.next_due_ms = 0;
        self.anchored = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// 是否处于 cron 模式（声明过非空 `cron` 表达式）
    pub fn is_cron_mode(&self) -> bool {
        self.cron_active
    }

    /// 累计触发次数
    pub fn fire_count(&self) -> u64 {
        self.fire_count
    }

    /// cron 表达式的解析错误（`None` = 无错误 / 未使用 cron 模式）
    pub fn cron_error(&self) -> Option<&str> {
        self.cron_error.as_deref()
    }

    /// 下一次触发的 unix 毫秒（未锚定时为 0，主要供调试与自检）
    pub fn next_due(&self) -> u64 {
        if self.anchored {
            self.next_due_ms
        } else {
            0
        }
    }

    // ---- 帧驱动 ----

    /// 由 `LoadingTick` 每帧调用；返回 `true` 表示本次到点并已发出触发信号。
    ///
    /// 未到点 / 未运行 / 表达式非法时返回 `false`。首个 tick 只建立锚点，因此
    /// `running: true` 的定时器第一次触发发生在 `interval` 之后（cron 则是下一个命中点）。
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if !self.running {
            return false;
        }
        // 声明了 cron 却解析不出 Schedule：永不触发（见 set_cron 的取舍说明）
        if self.cron_active && self.schedule.is_none() {
            return false;
        }

        if !self.anchored {
            self.advance_to_next(now_ms);
            return false;
        }

        if now_ms < self.next_due_ms {
            return false;
        }

        self.fire_count += 1;
        if !self.repeat {
            // 单次定时器：触发即停，不再保持 LoadingTick 节拍
            self.running = false;
            self.anchored = false;
            return true;
        }
        self.advance_to_next(now_ms);
        true
    }

    /// 定位下一次触发时刻。
    ///
    /// - cron：向表达式求「严格晚于 `now_ms`」的下一个命中点；求不出（表达式无后续命中）
    ///   时保持未锚定，下个 tick 再试，绝不因此退化为 interval。
    /// - interval：已锚定则在旧锚点上累加（不随帧抖动漂移）；一旦落后（挂起/节流跨过
    ///   若干周期）就重锚到 `now + interval`，跳过积压次数。
    fn advance_to_next(&mut self, now_ms: u64) {
        if self.cron_active {
            if let Some(next) = self.next_cron_ms(now_ms) {
                self.next_due_ms = next;
                self.anchored = true;
            } else {
                self.anchored = false;
            }
            return;
        }
        let interval = self.interval_ms.max(1);
        let mut next = if self.anchored {
            self.next_due_ms.saturating_add(interval)
        } else {
            interval
        };
        if next <= now_ms {
            next = now_ms.saturating_add(interval);
        }
        self.next_due_ms = next;
        self.anchored = true;
    }

    /// 求 cron 表达式严格晚于 `from_ms` 的下一次命中（unix 毫秒）。
    fn next_cron_ms(&self, from_ms: u64) -> Option<u64> {
        let schedule = self.schedule.as_ref()?;
        let from = Self::epoch_to_zoned(from_ms, self.timezone_offset_minutes)?;
        let next = schedule.after(&from).next()?;
        let ms = next.timestamp_millis();
        if ms < 0 {
            return None;
        }
        // 防御：某些时区/表达式组合下 `after` 可能返回同一秒内的点，
        // 统一抬到至少晚一帧粒度，避免同刻反复触发。
        let ms = ms as u64;
        Some(if ms <= from_ms { from_ms.saturating_add(CRON_MIN_STEP_MS) } else { ms })
    }

    /// unix 毫秒 → 带时区的 `DateTime<FixedOffset>`。
    ///
    /// 全程只做「给定时刻 → 时区偏移」的查表换算，不调用任何系统时钟：
    /// `timezone_offset_minutes` 给定时用固定偏移（四端结果确定、Web 上零风险），
    /// 未给定时取本地时区对该时刻的偏移（chrono 的 `wasmbind` 分支在浏览器里查 JS 时区）。
    fn epoch_to_zoned(ms: u64, offset_minutes: Option<i32>) -> Option<DateTime<FixedOffset>> {
        let utc = Utc.timestamp_millis_opt(ms as i64).single()?;
        Some(match offset_minutes {
            Some(minutes) => utc.with_timezone(&FixedOffset::east_opt(minutes * 60)?),
            None => utc.with_timezone(&Local).fixed_offset(),
        })
    }

    /// 规范化 crontab 表达式，兼容两类常见写法：
    ///
    /// - **标准 5 字段** crontab（`分 时 日 月 周`）→ 前补秒字段 `0`，补成本库要求的 6 字段；
    /// - **Quartz/Spring 风格** 的 `?`（"该字段不指定"）→ 替换成本库认识的 `*`。
    ///
    /// `@hourly`/`@daily` 等单 token 宏与 6/7 字段写法原样透传。
    fn normalize_cron(expr: &str) -> String {
        let mut parts: Vec<String> = expr.split_whitespace().map(|p| p.replace('?', "*")).collect();
        if parts.len() == 5 {
            parts.insert(0, "0".to_string());
        }
        parts.join(" ")
    }
}

/// 定时器运行期态快照（整树重建搬运）：锚点、触发计数与运行开关。
///
/// 整树重建会造全新 Timer：不搬则 `anchored`/`next_due_ms` 归零、`fire_count` 清零，
/// 下个 tick 重新以 `now + interval` 建锚，刷新节拍被重建打乱（全量更新时 UI 节拍“跳一下”）。
struct TimerRuntimeState {
    /// `None` = DSL 用 `{{}}` 绑定声明，归模型所有（不认领）。
    running: Option<bool>,
    repeat: Option<bool>,
    fire_count: u64,
    /// 旧锚点是否仍适用（周期/表达式/运行开关被绑定时不搬，以绑定重放后的配置为准）。
    keep_anchor: bool,
    next_due_ms: u64,
    anchored: bool,
}

impl Widget for Timer {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // Timer 是非可视组件，不渲染任何内容
    }

    /// 运行期 `{{}}` 绑定回填。
    ///
    /// 与 `frame_animation::FrameAnimation` 同样的缘由：构建期由 `create_widget` 直接读
    /// 字面量（见 widget_trait 的 `"Timer"` 分支），而 `running: {{flag}}` 这类形态在建树时
    /// 拿不到布尔值，只能靠本路径在绑定回放时置位；未覆写 `set_attr` 前默认的只处理
    /// width/height，会让绑定静默失效（定时器永不启动）。
    /// `@triggered` 处理函数名在建树时烤入，不支持运行期改写。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "running" => {
                let on = crate::ui::attr_parse::parse_bool(value);
                if on != self.running {
                    self.running = on;
                    // 置位/清零都丢弃旧锚点：启动后从下一个周期开始，不补发停止期间的次数
                    self.anchored = false;
                }
                return;
            }
            "interval" => {
                if let Some(ms) = crate::ui::attr_parse::parse_i64(value) {
                    self.set_interval(ms.max(1) as u64);
                }
                return;
            }
            "repeat" => {
                self.repeat = crate::ui::attr_parse::parse_bool(value);
                return;
            }
            "cron" => {
                self.set_cron(value);
                return;
            }
            "timezone-offset" => {
                self.set_timezone_offset(crate::ui::attr_parse::parse_i64(value).map(|v| v as i32));
                return;
            }
            _ => {}
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    // ===== 运行期态自述：整树重建后定时节拍原地接续 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // 未锚定且从未触发过 = 与全新实例等价，下个 tick 自然重新建锚，无需搬运。
        if !self.anchored && self.fire_count == 0 {
            return None;
        }
        let bound = |name: &str| bound_attrs.iter().any(|a| a == name);
        // 周期/表达式/运行态在 DSL 里是 `{{}}` 绑定时归模型所有：新锚点以绑定重放后的配置为准，
        // 不拿旧锚（旧 interval/cron 算出来的 next_due）。
        let keep_anchor = !bound("interval") && !bound("cron") && !bound("running");
        Some(Box::new(TimerRuntimeState {
            running: (!bound("running")).then_some(self.running),
            repeat: (!bound("repeat")).then_some(self.repeat),
            fire_count: self.fire_count,
            keep_anchor,
            next_due_ms: self.next_due_ms,
            anchored: self.anchored,
        }))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<TimerRuntimeState>() else { return };
        if let Some(running) = st.running {
            self.running = running;
        }
        if let Some(repeat) = st.repeat {
            self.repeat = repeat;
        }
        self.fire_count = st.fire_count;
        if st.keep_anchor {
            self.next_due_ms = st.next_due_ms;
            self.anchored = st.anchored;
        }
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/timer.rs");
