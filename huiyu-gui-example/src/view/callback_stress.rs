//! 回调压力夹具（callback stress）——「回调不阻塞 UI 渲染」的四端统一验收页。
//!
//! 存在理由：这条指标横跨四个平台、又分「等」与「烧」两种病因，光看代码改没改完是无法验收的。
//! 本页把两类病因与两条出路做成六个可点的按钮，并当场显示**回调体自己的墙钟与 CPU 占比**
//! （判据出处见 [`core::common::perf`] 模块头）。
//!
//! ## 「画面有没有被冻住」怎么读（Phase 2 之后口径变过，务必按这里判）
//!
//! 主证据是顶栏那个 **Loading 转环**：它由渲染管线逐帧自转
//! （`WidgetRegistry::tick_loading_widgets` 每帧把自己登记进脏集合），既不取视图模型、
//! 也不排回调队列 —— **它转 = 帧还在按节拍提交**。配合 `HYGUI_PERF=1` 下的
//! `perf|render.incr` 连续、`perf|pump.lag` 的处理耗时仍小，即硬指标达成。
//!
//! 而「帧 #N / 帧间隔」这一组读数**不再**是「画面冻没冻」的证据：帧心跳 `on_tick` 本身也是
//! **本视图**的回调，决策 D4 要求同视图回调全序排队、至多一个在途，所以只要有一个慢回调在跑，
//! 心跳就只能等它结束 —— `worst_gap_ms` 现在量的是「本视图回调链的排队延迟」。
//! 这不是回归（改造前它停住的原因是整条泵被 inline await 占死，四端一起瘫；现在停住的只有
//! 这一个视图，泵、别的视图、别的窗口都活着）。区分两者的办法就是看 Loading 与 `render.skip`。
//!
//! 各按钮的期望（改造前后对照）：
//! - `cb_await`（① 等 300ms）：改造前泵 inline await 整个回调 → 全应用停 300ms；
//!   Phase 2 后泵立刻回到 `recv()`，Loading 照常转。
//! - `cb_burn`（② 忙等 200ms）：不可抢占，四端都掉帧，并应自动留下一条 `perf|callback.slow`
//!   （判据 = 墙钟超阈 **且** 回调体一次都没让出）；它存在的意义就是把 ⑤⑥ 的必要性量出来。
//! - `cb_reentrant`（③ 回调内 `await sync_view_data`）：改造前**永久自锁**（回调持着本视图
//!   `view_ref` 异步锁，再 await 同一把锁即永远 park，需重启进程）；Phase 3 降级为
//!   「转投消息、下帧生效」后应立刻返回。
//! - `cb_counter`（④ 计数 + 变长睡）：同视图两次回调必须**全序且不丢不重**——读数应恒为
//!   `1,2,3,…`，出现重复或跳号即说明并发化过头了（见决策 D4）。
//! - `cb_blocking`（⑤ 忙等改 `task::run_blocking`）：native 把同一段忙等挪进 blocking 线程池
//!   → UI 线程空闲、Loading 不顿；**Web 无处可挪**，原地执行并留一条 warn（物理边界，
//!   [`core::common::task`] 模块头已声明不在此承诺）。
//! - `cb_chunked`（⑥ `task::chunked` 分片）：同样的总活儿切成 50 片、片间让出，
//!   总时长不降反升（web 上让出被浏览器钳到 ≥4ms/片），但每一片之间画面都能插进来 ——
//!   这是 Web 侧对付「在烧」的唯一手段。单片若粗到吃掉一帧，会自己报
//!   `perf|task.chunk.slow`，照它调小每片件数即可。

use std::sync::OnceLock;
use std::time::Duration;

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::perf;
use huiyu_gui::core::common::task;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::core::ui::WidgetFactory;
use huiyu_gui::huiyu_gui_macros::view;

/// `cb_await` 的等待时长（ms）：明显大于一帧（33ms），又不必真去做 IO 才具备可重复性。
const AWAIT_MS: u64 = 300;
/// `cb_burn` 的忙等时长（ms）：与「等」那侧同量级，两条读数才可直接对比。
const BURN_MS: u64 = 200;
/// `order_text` 最多列出的序号个数（再多会撑爆一屏，且判读只需要前几十个）。
const ORDER_MAX: usize = 40;
/// `cb_chunked` 的总件数：**1 件 = 1ms 忙等**，故活儿总量与 ②⑤ 同为 200ms，三者可直接对比。
const CHUNK_TOTAL: usize = 200;
/// `cb_chunked` 每片件数：4 件 ≈ 4ms 一片，明显小于一帧（33ms）——这样「片间让出」才有意义
/// （片本身粗过一帧时，让出点之间已经卡完一帧，读数会退化成 ②）。
const CHUNK_PER: usize = 4;

/// 回调压力夹具视图模型。
///
/// 绑定字段全是 `String`/`usize`：既要能被 DSL `{{}}` 绑定，又要满足 `#[view]` 宏为每个
/// **参与绑定的**字段生成 `parse()`/`to_string()` 臂的要求。唯一放不进的基准时刻改由
/// `#[state]` 字段承载（Phase 4 / 决策 D5：标了该属性的字段被 8 处臂生成器整体跳过，
/// 于是非 `FromStr + Display` 的类型也能留在视图实例上）。
#[view("ui/ac/callback_stress.ui")]
pub struct CallbackStress {
    /// 心跳计数（每次 `on_tick` 回调 +1；慢回调期间会停住 —— 口径见模块头）
    pub ticks: usize,
    /// 上一次 tick 距基准的毫秒数（用于算回调链间隔）
    pub last_tick_ms: usize,
    /// 本视图两次心跳回调之间的间隔（ms）
    pub gap_ms: usize,
    /// 本次会话内的**峰值**回调链间隔（ms）：量的是「本视图排在慢回调后面的延迟」，
    /// 不是全局掉帧（后者看 Loading 与 `perf|render.incr`）
    pub worst_gap_ms: usize,
    /// 顶栏左侧：心跳计数读数
    pub tick_text: String,
    /// 顶栏右侧：回调链间隔 + 峰值读数
    pub gap_text: String,
    /// 结论区：最近一次回调的「墙钟 + CPU 占比 + 分类」
    pub result_text: String,
    /// 结论区下方：本平台能力口径（后台线程是否可用 / CPU 口径）
    pub env_text: String,
    /// 顺序断言区：已完成次数
    pub clicks: usize,
    /// 顺序断言区：`已完成 N 次` 文本
    pub clicks_text: String,
    /// 顺序断言区：完成的序号串（期望恒为 `1,2,3,…`）
    pub order_text: String,
    /// 底部状态条
    pub status_label: String,

    /// 帧间隔的基准时刻（首次 tick 时惰性建立，故第一帧间隔恒为 0，不把启动耗时算进峰值）。
    ///
    /// `#[state]`：`Instant` 既没有可对偶的 DSL 文本，也不满足宏旧要求的
    /// `FromStr + Display`，改造前只能放进 `static OnceLock`（跨视图实例共用一个基准，
    /// 重新进入本页也不会复位，峰值读数会被上一轮的尾巴污染）。标了 `#[state]` 后
    /// 它回到实例字段上且被全部绑定臂跳过。
    #[state]
    pub tick_base: OnceLock<Instant>,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CallbackStress {
    /// 「← 返回首页」：根为 VLayout（非 Window），原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 帧心跳：只读时间、写几个字符串字段，**不做任何系统调用**。
    ///
    /// 这个回调本身就是「回调链有没有被拖住」的探针：改造前 UI 泵被别的回调 inline 占住时
    /// 这里根本不会被调到；改造后它与其它回调同走一条 FIFO，于是它测的是**同视图排队延迟**
    /// （模块头「读数口径」）。画面冻没冻请看向旁边的 Loading 转环。
    #[callback]
    async fn on_tick(&mut self) {
        let now_ms = self.elapsed_ms();
        // 首次 tick 时 last_tick_ms 与基准同时建立，间隔自然为 0。
        self.gap_ms = now_ms.saturating_sub(self.last_tick_ms);
        self.last_tick_ms = now_ms;
        self.ticks += 1;
        if self.gap_ms > self.worst_gap_ms {
            self.worst_gap_ms = self.gap_ms;
        }
        self.tick_text = format!("心跳 #{}", self.ticks);
        self.gap_text = format!(
            "回调链间隔 {}ms · 峰值 {}ms（慢回调期间必涨，非掉帧判据）",
            self.gap_ms, self.worst_gap_ms
        );
        if self.env_text.is_empty() {
            self.env_text = format!(
                "本 target：后台线程可用={} · 线程 CPU 口径={} · 慢回调阈值={}ms（HYGUI_PERF_SLOW_CB 可改）",
                task::supports_background_thread(),
                perf::cpu_scope(),
                perf::slow_callback_us() / 1000
            );
        }
    }

    /// ① 「在等」：回调体里 `await` 一段定时（等价于等 IO / 等锁 / 等 Promise）。
    #[callback]
    async fn cb_await(&mut self) {
        self.status_label = "① 已发起：等 300ms（期间画面应照常刷新）".to_string();
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        task::sleep_ms(AWAIT_MS).await;
        self.result_text = Self::verdict(&format!("① await {AWAIT_MS}ms（在等）"), t0, c0);
        self.status_label = "① 回调已返回；对照上方结论与峰值帧间隔".to_string();
    }

    /// ② 「在烧」：回调体里同步忙等，没有任何 await 让出点——不可抢占。
    ///
    /// 这一条是**故意的反面教材**：它应当被框架的护栏自动点名（`perf|callback.slow`，
    /// 判据「墙钟超阈 + 一次都没让出」见 `common::perf::callback_slow`），
    /// 并且是 ⑤⑥ 两条出路的对照组——同样 200ms 的活儿，写法不同，画面命运不同。
    #[callback]
    async fn cb_burn(&mut self) {
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        let stop = Duration::from_millis(BURN_MS);
        while t0.elapsed() < stop {
            std::hint::spin_loop();
        }
        self.result_text = Self::verdict(&format!("② 忙等 {BURN_MS}ms（在烧）"), t0, c0);
        self.status_label = "② 忙等无法中途让出：四端都掉帧，出路只有 ⑤ 挪线程 / ⑥ 切片让出"
            .to_string();
    }

    /// ③ 重入：回调内 `await` 一个需要**本视图 view_ref 锁**的框架服务。
    ///
    /// 改造前点它会**永久卡死整个应用**（回调正持着这把锁，再 await 同一把异步锁 = 永远 park，
    /// 唯一的恢复手段是重启进程）。Phase 3 把这类入口降级为「转投消息、下帧生效」之后，
    /// 本按钮才允许被点。
    #[callback]
    async fn cb_reentrant(&mut self) {
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        if let Some(view_id) = global_api::get_current_view_id() {
            WidgetFactory::sync_view_data(view_id).await;
        }
        self.result_text = Self::verdict("③ 回调内 await sync_view_data（重入）", t0, c0);
        self.status_label =
            "③ 已返回 = 重入已被降级（改造前此处永远回不来）".to_string();
    }

    /// ④ 顺序/不丢不重：读出序号 → 变长 await → 写回。
    ///
    /// 若同视图的两次回调真被并发执行，睡得短的那次会后写覆盖，序号即出现重复或跳号；
    /// 决策 D4（同视图 FIFO 全序 + 单在途）要求读数恒为 `1,2,3,…`。
    #[callback]
    async fn cb_counter(&mut self) {
        let seq = self.clicks + 1;
        // 变长睡眠制造「先后顺序被打乱」的机会：30/90/150/210ms 循环。
        task::sleep_ms(30 + (seq as u64 % 4) * 60).await;
        self.clicks = seq;
        self.clicks_text = format!("已完成 {} 次", seq);
        self.order_text = if seq <= ORDER_MAX {
            format!("{}{},", self.order_text, seq)
        } else if seq == ORDER_MAX + 1 {
            format!("{}…（已截断，前 {ORDER_MAX} 个足够判读）", self.order_text)
        } else {
            self.order_text.clone()
        };
        self.status_label =
            "④ 顺序断言：序号串应为 1,2,3,… 无重复无跳号".to_string();
    }

    /// ⑤ 出路 A（native）：把与 ② 完全相同的忙等交给 `task::run_blocking`。
    ///
    /// 期望读数按平台分叉，且**这一分叉本身就是本次改造要显式承认的物理边界**：
    /// - 桌面/Android/iOS：活儿落到 blocking 线程池，UI 线程整段空闲 → Loading 不顿、
    ///   泵照常收发消息；`result_text` 里 CPU 占比应明显低于 ②（回调体没在本线程算）。
    /// - Web：`supports_background_thread() == false`，`run_blocking` **原地执行**并留下一条
    ///   warn（表现与 ② 一致）。此时应改用 ⑥，而不是以为换了 API 就不卡。
    ///
    /// 闭包只带一个 `usize` 出来（跨线程的载荷必须 `Send + 'static`），计时/写字段仍在
    /// 回调体里做，这样 `verdict` 的墙钟与 ②⑥ 同口径可比。
    #[callback]
    async fn cb_blocking(&mut self) {
        self.status_label = format!(
            "⑤ 已发起：把 {BURN_MS}ms 忙等交给 run_blocking（后台线程可用={}）",
            task::supports_background_thread()
        );
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        let outcome = task::run_blocking(move || {
            let start = Instant::now();
            let stop = Duration::from_millis(BURN_MS);
            while start.elapsed() < stop {
                std::hint::spin_loop();
            }
            start.elapsed().as_millis() as usize
        })
        .await;
        let actual_ms = match outcome {
            Ok(ms) => ms,
            // 失败也必须显示出来：`run_blocking` 把 panic 折成 Err 正是为了不静默丢结果。
            Err(e) => {
                self.result_text = format!("⑤ run_blocking 后台任务失败：{}", e.message);
                self.status_label = "⑤ 已失败（见上方消息），可按 ⑥ 或重试".to_string();
                return;
            }
        };
        self.result_text = Self::verdict(
            &format!("⑤ run_blocking 忙等 {actual_ms}ms（native 已挪出 UI 线程）"),
            t0,
            c0,
        );
        self.status_label = if task::supports_background_thread() {
            "⑤ 已返回：Loading 若没顿，说明这段 CPU 真的没落在 UI 线程上".to_string()
        } else {
            "⑤ Web 无处可挪，已原地跑完（与 ② 同形）；这条出路在 Web 上请用 ⑥".to_string()
        };
    }

    /// ⑥ 出路 B（四端同形，Web 侧唯一可行）：同样 200ms 的活儿按 [`CHUNK_PER`] 件一片
    /// 推进，片与片之间由 `task::chunked` 让出。
    ///
    /// 与 ②⑤ 的差别要用**两个方向**一起读才成立：
    /// - 墙钟不降反升（每片一次让出；web 上 `setTimeout(0)` 被浏览器钳到 ≥4ms，50 片会额外
    ///   拉长总时长）——这是把「一次性卡死 200ms」换成「分 50 次各让出一次」的必然代价；
    /// - 让出点之间画面能插进来：Loading 不顿、别的视图/窗口照常响应。
    ///
    /// 若单片粗到吃掉一帧，`chunked` 会自己打一条 `perf|task.chunk.slow`（不受 `HYGUI_PERF`
    /// 门控），照它把 `CHUNK_PER` 调小即可 —— 粒度是否合适由实测决定，不靠猜。
    #[callback]
    async fn cb_chunked(&mut self) {
        let pieces = CHUNK_TOTAL.div_ceil(CHUNK_PER.max(1));
        self.status_label = format!(
            "⑥ 已发起：{CHUNK_TOTAL} 件 × 每件 1ms，每片 {CHUNK_PER} 件（{pieces} 片 · {} 次让出）",
            pieces.saturating_sub(1)
        );
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        task::chunked(CHUNK_TOTAL, CHUNK_PER, |_| {
            // 1 件 = 忙等 1ms：与 ②⑤ 的总活儿严格相等。
            let start = Instant::now();
            let stop = Duration::from_millis(1);
            while start.elapsed() < stop {
                std::hint::spin_loop();
            }
        })
        .await;
        self.result_text = Self::verdict(
            &format!("⑥ chunked：{CHUNK_TOTAL} 件分 {pieces} 片（片间让出）"),
            t0,
            c0,
        );
        self.status_label =
            "⑥ 已返回：总时长可比 ② 更长，但每次让出都给了画面一线机会".to_string();
    }

    /// 清零：回调链读数与顺序断言区清干净，`ticks` 继续累计（它是本轮会话的总心跳数）。
    #[callback]
    async fn cb_reset(&mut self) {
        self.worst_gap_ms = 0;
        self.clicks = 0;
        self.clicks_text = "已完成 0 次".to_string();
        self.order_text = String::new();
        self.result_text = "已清零（帧计数继续累计）".to_string();
        self.status_label = "峰值间隔与顺序断言区已清零，可开始下一轮".to_string();
    }

    /// 距基准的毫秒数（首次调用时在**本视图实例**上确立基准，见 [`Self::tick_base`] 字段注释）。
    fn elapsed_ms(&self) -> usize {
        let base = self.tick_base.get_or_init(Instant::now);
        Instant::now().saturating_duration_since(*base).as_millis() as usize
    }

    /// 把一次回调折成一行结论：墙钟、CPU 增量与占比、口径，以及「在等 / 在烧」的分类。
    ///
    /// CPU 取不到（wasm32）时**如实写明不可测**，不假装有数——这正是计划里对 Web 侧
    /// 「同步重活不可达」的那条承诺在读数上的体现。
    fn verdict(label: &str, t0: Instant, c0: Option<u128>) -> String {
        let wall_ms = t0.elapsed().as_millis();
        match c0.and_then(|c0| perf::cpu_us().map(|c1| c1.saturating_sub(c0))) {
            Some(cpu_us) => {
                let cpu_ms = cpu_us as f64 / 1000.0;
                let pct = cpu_us as f64 * 100.0 / (wall_ms.max(1) as f64 * 1000.0);
                let kind = if pct > 50.0 {
                    "在烧 CPU（同步不可抢占，只能移出 UI 线程 / 分片）"
                } else {
                    "在等（不占 CPU，画面本不该跟着停）"
                };
                format!(
                    "{label}：墙钟 {}ms · CPU {cpu_ms:.1}ms（占比 {:.0}% · 口径 {}）→ {kind}",
                    wall_ms, pct, perf::cpu_scope()
                )
            }
            None => format!(
                "{label}：墙钟 {}ms · 本平台测不到线程 CPU 时间（Web 侧同步忙等无法移出，只能分片）",
                wall_ms
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn callback_stress_view_is_registered_and_not_window_root() {
        let v = global_api::create_view("ui/ac/callback_stress")
            .expect("view 'ui/ac/callback_stress' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "callback_stress 内容为空");
        // 非 Window 根：从启动中心原地进入、原地返回。
        assert!(
            !global_api::check_ui_is_window_root("ui/ac/callback_stress"),
            "callback_stress 根应为 VLayout（原地导航）"
        );
    }

    #[test]
    fn fixture_binds_all_callbacks_and_frame_tick() {
        let v = global_api::create_view("ui/ac/callback_stress").expect("未注册");
        let ui = v.get_ui_content();
        // 六个按钮 + 帧心跳 + 清零都在 DSL 里挂上，缺一即夹具不可用。
        // 清单与上方 `cb_*` 方法一一对应：新增出路按钮必须同时进 DSL，否则点不到、也量不了。
        for handler in [
            "cb_await",
            "cb_burn",
            "cb_reentrant",
            "cb_counter",
            "cb_blocking",
            "cb_chunked",
            "cb_reset",
            "on_tick",
        ] {
            assert!(
                ui.contains(&format!("\"{handler}\"")),
                "DSL 未挂载回调 {handler}"
            );
        }
        // 帧节拍读数必须由 FrameAnimation 驱动（否则「画面是否冻结」无从判读）。
        assert!(ui.contains("FrameAnimation"), "缺少 FrameAnimation 帧心跳");
        // 「画面在动」的主证据：Loading 由渲染管线自转，不受同视图回调排队影响（见模块头口径）。
        assert!(ui.contains("Loading"), "缺少 Loading 作为画面未冻结的主证据");
    }

    /// `#[state]` 字段必须对 DSL 绑定臂**完全隐形**（决策 D5 的验收点）。
    ///
    /// 存在理由：本夹具的 `tick_base` 是 `OnceLock<Instant>`，既非 `FromStr` 也非 `Display`。
    /// 若宏仍为它生成臂，视图一编译就挂；反过来若哪天漏标了 `#[state]`，这里也不会报错——
    /// 所以两边都要钉住：绑定臂里查不到它（`None` / 写入无效），而普通绑定字段照常可读写。
    #[test]
    fn state_field_is_invisible_to_binding_arms() {
        use crate::view::callback_stress::CallbackStress;

        let mut model = CallbackStress::new();
        // ① `#[state]` 字段：取不到、也写不动（走的是 match 的 `_ => ` 兜底分支）。
        assert!(
            model.get_field_inner("tick_base").is_none(),
            "#[state] 字段不该有 get 臂"
        );
        model.set_field_inner("tick_base", "123");
        // ② 普通绑定字段仍可双向读写，证明过滤没有把别的字段一起带倒。
        model.set_field_inner("ticks", "7");
        assert_eq!(model.ticks, 7, "普通字段应能被 parse 臂写入");
        assert_eq!(model.get_field_inner("ticks").as_deref(), Some("7"));
    }

    /// DSL 里每个 `{{xxx}}` 绑定都必须对上视图字段名。
    ///
    /// 存在理由：绑定名写错时框架**静不回显**（`apply_attr_bindings` 查不到字段就当普通文本），
    /// 夹具于是少掉一个读数还以为是真的——这正是验收夹具最不该有的失效形态。
    #[test]
    fn every_dsl_binding_names_a_real_field() {
        let v = global_api::create_view("ui/ac/callback_stress").expect("未注册");
        let ui = v.get_ui_content();
        let fields = [
            "tick_text",
            "gap_text",
            "result_text",
            "env_text",
            "clicks_text",
            "order_text",
            "status_label",
        ];
        let bytes: Vec<char> = ui.chars().collect();
        let mut i = 0;
        let mut found = 0usize;
        while i + 1 < bytes.len() {
            if bytes[i] == '{' && bytes[i + 1] == '{' {
                let start = i + 2;
                let mut j = start;
                while j < bytes.len() && bytes[j] != '}' {
                    j += 1;
                }
                let name: String = bytes[start..j].iter().collect();
                assert!(
                    fields.contains(&name.as_str()),
                    "DSL 绑定 {{{{{name}}}}} 不是任何视图字段（写错的绑定会静默失效）"
                );
                found += 1;
                i = j + 2;
            } else {
                i += 1;
            }
        }
        assert!(found >= fields.len(), "夹具应有 {fields:?} 全部 {found} 处绑定");
    }
}
