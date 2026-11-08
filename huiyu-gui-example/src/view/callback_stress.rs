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
//!
//! M23·G8-B 之后追加的五个按钮（**两段式：把长回调移出 UI 线程的框架通道**）：
//! - `cb_task`（⑦ Auto）/ `cb_task_never`（⑧ Never）：同样 200ms 的忙等改走
//!   [`background_task::Task`](huiyu_gui::core::app::background_task::Task) —— UI 段只登记 + 起活儿
//!   并**立即返回**（它的墙钟就在结论里，期望 µs 量级），后台段算，done 段作为普通回调写回。
//!   与 ⑤ 的差别是本期验收点：⑤ 的回调体全程 `await` 在 `run_blocking` 上，本视图被同视图
//!   FIFO 占住；⑦⑧ 期间心跳照跑。`Auto`/`Never` 两档的差 = done 收尾要不要做一次全量回灌。
//! - `cb_task_flood`（⑨ Never）/ `cb_task_flood_auto`（⑩ Auto）：帧心跳每帧发起一条任务、
//!   共 480 帧（本机实测约 15.8s，帧节拍约 30Hz）、`in_flight=1` + `TaskPolicy::Latest`。⑩ 是**故意的证伪组**：
//!   若它明显比 ⑨ 贵，说明 `SyncMode::Auto` 对「每帧一条」仍太贵，默认档得改成 `Never`。
//!   后台段用 `sleep` 而非忙等（480 个 200ms 忙等并发会把机器烧穿，而本期要量的是回投与收尾）。
//! - `cb_task_stale`（⑪）：起 200ms 任务后**立刻**原地返回首页，验视图注销时 `forget` 是否
//!   真把在途归属摘干净。只应看到两条 warn（注销清理 + 结果无人认领），
//!   出现 `Unhandled callback` 或对已注销视图 dispatch 就是挂钩失效。
//!
//! ⚠ done 段（`cb_task_done` / `cb_task_flood_done`）**不在 DSL 里挂载**：回投按发起时记下的
//! handler 名直接构造回调，不查事件路由表。M23·G8-C 交付了宏生成 handler 名编译期常量
//! （`Self::HANDLER_CB_TASK_DONE` 等），Rust 侧 `Task::done()` 已改用常量（拼错即编译失败）。
//!
//! ## **临时**：M23·G8 真机补测的自驱动入口
//!
//! 本机无法合成 OS 输入（无 Quartz/cliclick，System Events 自动化权限被拒），「真人点按钮」
//! 这条路在这台机器上做不到。于是 `g8_probe` 经 `HYGUI_G8_PROBE=<场景>` 环境变量在启动后
//! 带一个导航参数进来（`g8_scene`），本页首帧心跳把它折成**一次真实的框架派发**
//! （`WidgetFactory::dispatch_event`，`Click` + handler 名走 value 兜底路由），口径与手点的差别
//! 见 [`CallbackStress::run_probe_scene`]。场景清单：`await` / `burn` / `blocking` / `chunked` /
//! `task_auto` / `task_never` / `task_triple` / `flood_never` / `flood_auto` / `stale`。
//! 环境变量缺席时这条路径完全不成立——它是验收脚手架，不是产品逻辑，本轮测完即可整块删除。

use std::sync::OnceLock;
use std::time::Duration;

use huiyu_gui::core::app::background_task::{SyncMode, Task, TaskOutcome, TaskPolicy};
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::perf;
use huiyu_gui::core::common::task;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::core::event::{Event, EventType};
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
/// 洪水持续帧数：**480 帧**，与 G8-A 之前的参照读数（479 次泵轮次）同一量级，
/// 两者才可直接对比（补测项 ③）。
///
/// ⚠ **时长不是 8s**：设计原文按 60Hz 估的是 8s，而本机（Retina 软渲）实测帧节拍约 30Hz，
/// 480 帧实际跑了 **15.8s**（真机 `flood_never`：首末 `task.inflight` 间隔）。所以本页控制的是
/// 「发起条数」而不是「秒数」——按条数判读才跨机器可比，按秒数判读会随帧率漂。
const FLOOD_TICKS: usize = 480;
/// 洪水单条后台任务的时长（ms）：12ms 小于一帧（本机实测帧节拍约 30Hz ⇒ 帧间隔约 33ms），
/// 于是绝大多数任务能在下一个发起点之前算完 → 正常交付为主、偶发被取代（真机读数：
/// `flood_never` 交付 447 / 取代 33，`flood_auto` 交付 422 / 取代 58）。
///
/// ⚠ 这里用 `sleep` 而不是忙等，是**刻意的**：洪水要量的是「480 条 done 回投对泵与收尾的压力」
/// （记账、排队、回灌），CPU 能不能挪出去已由 ⑦ 与 ②⑤⑥ 对照证明；480 个 200ms 忙等并发
/// 会把机器烧穿，读数也就失去意义。
///
/// ⚠ 因此 **Web 上 ⑨⑩ 两个按钮不要点**：wasm 没有后台线程 ⇒ 走「就地执行」退化路径，而
/// `std::thread::sleep` 在 wasm32-unknown-unknown 上直接 panic。Web 侧的让出成本由 ⑥ 覆盖，
/// 洪水这一档只在 native 三端测。
const FLOOD_WORK_MS: u64 = 12;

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
    /// 两段式/洪水区读数：本轮洪水的「发起 / 已交付 / 异常 / 剩余」汇总
    pub flood_text: String,
    /// 洪水剩余帧数（`cb_task_flood*` 置位，`on_tick` 每帧递减；0 = 未在洪水）
    pub flood_left: usize,
    /// 洪水已发起的后台任务条数
    pub flood_sent: usize,
    /// 洪水 done 段真正 `take` 到结果的条数
    pub flood_taken: usize,
    /// 洪水 done 段的非 `Done` 分类计数（`Stale`/`Failed`/`TypeMismatch`）
    ///
    /// 期望接近 0：`in_flight=1` 下每帧一条，若后台段快于一帧则正常交付，
    /// 偶发被取代的结果**不会**产生 done 回调（`deliver` 走「无人认领」分支），所以这里
    /// 若持续上涨，说明回投口径有问题，而不是策略在起作用。
    pub flood_abnormal: usize,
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

    /// 两段式 UI 段的发起时刻：done 段用它算「发起 → 结果写回」的总墙钟，与 ②⑤⑥ 的
    /// 回调体墙钟同口径可比（`#[state]`：`Option<Instant>` 同样无 DSL 文本可对偶）。
    #[state]
    pub task_start: Option<Instant>,
    /// 最近一次两段式发起的按钮标签，随 done 段一起打进 `result_text`
    /// （done 段只拿到 `event`，带不出别的上下文，故存在本视图实例上）。
    #[state]
    pub task_origin: String,
    /// 洪水收尾是否走 [`SyncMode::Auto`]（true = ⑩，故意让每条 done 都做一次全量回灌）。
    /// 用布尔而非直接存枚举，是为了让这个 `#[state]` 字段有 `Default`。
    #[state]
    pub flood_sync_auto: bool,
    /// **临时**补测场景名（M23·G8 真机补测用，由 `g8_probe` 经导航上下文 `g8_scene` 带入）。
    ///
    /// ⚠ 这是**验收自驱动，不是产品逻辑**：正常点击进入本页时这里恒为空，本页行为零变化。
    /// 存在理由只有一条——本机无法合成 OS 输入（无 Quartz/cliclick，System Events 自动化权限被拒），
    /// 「真人点按钮」这条路做不到，于是把场景名带进导航上下文、由**首帧心跳**直接调用既有的
    /// `cb_*` 方法。走的是同一批函数、同一个视图实例，读数与手点同口径；唯一的口径差别见
    /// [`Self::run_probe_scene`] 的说明。
    #[state]
    pub probe_scene: String,
    /// 场景是否已驱动过（只在首帧驱动一次，之后心跳恢复为纯心跳/洪水发起点）。
    #[state]
    pub probe_fired: bool,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CallbackStress {
    /// 「← 返回首页」：根为 VLayout（非 Window），原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：**只**把临时探针的场景名从导航上下文里取出来（消费式，取完即空）。
    ///
    /// 本页其余初值都由字段默认值与 DSL 承担，此前并没有 `on_create`；它被加上的唯一理由
    /// 就是接住 [`g8_probe`](crate::g8_probe) 带进来的 `g8_scene`。手工点击进入本页时这里
    /// 读到 `None` ⇒ `probe_scene` 为空串 ⇒ 后续所有探针分支都不成立，行为与改造前逐字一致。
    async fn on_create(&mut self) {
        self.probe_scene = huiyu_gui::core::app::nav_context::take("g8_scene").unwrap_or_default();
        if !self.probe_scene.is_empty() {
            self.status_label = format!("探针场景 {}：首帧心跳里自驱动", self.probe_scene);
        }
    }

    /// 帧心跳：只读时间、写几个字符串字段，**不做任何系统调用**。
    ///
    /// 这个回调本身就是「回调链有没有被拖住」的探针：改造前 UI 泵被别的回调 inline 占住时
    /// 这里根本不会被调到；改造后它与其它回调同走一条 FIFO，于是它测的是**同视图排队延迟**
    /// （模块头「读数口径」）。画面冻没冻请看向旁边的 Loading 转环。
    ///
    /// 第二个职责：`flood_left > 0` 时它兼任**洪水的发起点**（⑨⑩）——每帧一条后台任务，
    /// 这才是「每帧一条、连续几百帧」的可复现形态（人手连点做不到这个节拍，设计原文按 60Hz
    /// 估的 8s 在本机实测约 15.8s，见 [`FLOOD_TICKS`] 的说明）。多出来的成本是
    /// 每帧一次 `Task::start`（µs 量级的登记 + 投递），不改变本回调「不占 CPU」的口径。
    #[callback]
    async fn on_tick(&mut self, event: &Event) {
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
        // **临时**探针自驱动（口径见 [`Self::probe_scene`] 字段注释）：只在首帧做一次，
        // 且导航参数缺席时这个分支永远不成立。放在洪水之前，是为了让 `flood_*` 场景
        // 自己就是那 480 帧的发起点，而不是被上一轮的尾巴挤掉。
        if !self.probe_fired && !self.probe_scene.is_empty() {
            self.probe_fired = true;
            let scene = std::mem::take(&mut self.probe_scene);
            self.run_probe_scene(&scene, event).await;
        }
        if self.flood_left > 0 {
            self.flood_left -= 1;
            self.flood_sent += 1;
            let seq = self.flood_sent;
            let sync = if self.flood_sync_auto { SyncMode::Auto } else { SyncMode::Never };
            Task::of(event)
                .done(Self::HANDLER_CB_TASK_FLOOD_DONE)
                .policy(TaskPolicy::Latest)
                .in_flight(1)
                .sync(sync)
                .start(move || {
                    std::thread::sleep(Duration::from_millis(FLOOD_WORK_MS));
                    seq
                });
            self.flood_text = if self.flood_left == 0 {
                format!("洪水已发起 {seq} 条，等待 done 收尾…")
            } else {
                format!("洪水中：已发起 {seq} · 剩余 {}", self.flood_left)
            };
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
        task::chunked(CHUNK_TOTAL, CHUNK_PER, |range| {
            // 1 件 = 忙等 1ms：与 ②⑤ 的总活儿严格相等。
            //
            // ⚠ 必须**逐件**忙等：`chunked` 的闭包收到的是一段区间（`Range<usize>`），
            // 一次调用代表 `per_chunk` 件。此前按「每次调用 1ms」写，实际只做了
            // `total / per_chunk` = 50ms 的活儿，与 ②⑤ 的 200ms 差 4 倍，三条读数并不齐量
            // （真机 `perf|callback` 的 `cb=91565us / yields=49` 正是这件事暴露的）。
            for _ in range {
                let start = Instant::now();
                let stop = Duration::from_millis(1);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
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
    ///
    /// 洪水计数一并清零，且**先把 `flood_left` 归 0**：洪水一旦装载就会自己跑满 480 帧，
    /// 中途没有任何别的入口能停它，`清零` 就是那个急停。
    #[callback]
    async fn cb_reset(&mut self) {
        self.worst_gap_ms = 0;
        self.clicks = 0;
        self.clicks_text = "已完成 0 次".to_string();
        self.order_text = String::new();
        self.flood_left = 0;
        self.flood_sent = 0;
        self.flood_taken = 0;
        self.flood_abnormal = 0;
        self.flood_text = String::new();
        self.result_text = "已清零（帧计数继续累计）".to_string();
        self.status_label = "峰值间隔与顺序断言区已清零，可开始下一轮".to_string();
    }

    // ==================== ⑦⑧⑨⑩⑪：M23·G8-B 两段式（把长回调移出 UI 线程）====================

    /// ⑦ 两段式（`SyncMode::Auto`）：与 ②⑤⑥ 同样 200ms 的活儿，但不在回调体内 `await`。
    ///
    /// 与 ⑤ 的差别才是本期的验收点：⑤ 的回调体**整个期间都在等 `run_blocking`**，那段里本视图
    /// 被同视图 FIFO 占住（心跳停、后续点击排队、写回也发生在同一段代码）；⑦ 的 UI 段登记完
    /// 就返回，心跳照跑，结果由 done 段（一次普通回调）写回。两者的 `render.incr`、`pump.lag`、
    /// `callback.slow` 可直接对比 —— 这正是补测项 ① 在本机的读法。
    ///
    /// `Auto` 档含义：来源是点击（低频）⇒ done 收尾**做**一次全量行数据回灌。
    #[callback]
    async fn cb_task(&mut self, event: &Event) {
        self.start_task(event, SyncMode::Auto, "⑦ cb_task（两段式 · Auto）");
    }

    /// ⑧ 同 ⑦，但强制 `SyncMode::Never`：done 收尾不回灌，结果只写状态字段、由 `{{}}`
    /// 属性绑定呈现。补测项 ⑦「每条结果是否要付两帧」量的就是 ⑦⑧ 两行的 `render.incr` 次数。
    #[callback]
    async fn cb_task_never(&mut self, event: &Event) {
        self.start_task(event, SyncMode::Never, "⑧ cb_task_never（两段式 · Never）");
    }

    /// ⑨ 洪水（`Never`）：连续 [`FLOOD_TICKS`] 帧、每帧一条后台任务，`in_flight=1` + `Latest`。
    ///
    /// 要读的三项：`task.inflight` 峰值（应贴在上限上，而不是随发起数增长）、`task.stale` 条数、
    /// `pump.lag` / `render.incr` 与参照轮次（479）的对比；另查 `TaskDone` 有没有被合并器折叠
    /// ——一条都不能丢（丢了就是 done 永不到场，见 `callback_pump::task_done_is_never_coalesced`）。
    #[callback]
    async fn cb_task_flood(&mut self, _event: &Event) {
        self.arm_flood(false);
    }

    /// ⑩ 洪水对照（`Auto`）：与 ⑨ 逐字同形，只是每条 done 都回灌一次全量行数据。
    ///
    /// 存在理由是**证伪**：若这个档位下帧率明显低于 ⑨，说明 `SyncMode::Auto` 对「每帧一条的
    /// 任务」仍然太贵，默认档必须改成 `Never` —— 设计方案里给的就是这条判据。
    #[callback]
    async fn cb_task_flood_auto(&mut self, _event: &Event) {
        self.arm_flood(true);
    }

    /// ⑪ 死视图回投（补测项 ⑤）：起一条 200ms 任务后**立刻**原地返回首页。
    ///
    /// 期望读数只有两条 warn：`view=… 注销，清理 N 条在途/待取的任务结果`（证明 `forget` 已
    /// 挂钩）与任务算完后的「结果无人认领，已丢弃」。**不得**出现 `Unhandled callback`，
    /// 也不得对已注销视图 dispatch —— 出现即 `forget` 没挂上，必须修。
    ///
    /// done handler 名 `cb_task_stale_done` **故意不实现成方法**：万一归属没摘干净、回调真被
    /// 投给了某个活视图，`handle_callback` 就会打出 `callback.unhandled`，正好把缺陷暴露出来。
    #[callback]
    async fn cb_task_stale(&mut self, event: &Event) {
        self.task_start = Some(Instant::now());
        let token = Task::of(event)
            // M23·G8-C：done handler 名用宏生成的编译期常量，杜绝字符串拼写错误；
            // 本例故意用字面量——`cb_task_stale_done` 没有对应的 `#[callback]` 方法，
            // 若归属没被 `forget` 摘干净、回调真被投给活视图，`handle_callback` 会打出
            // `callback.unhandled`，正好把缺陷暴露出来。
            .done("cb_task_stale_done")
            .policy(TaskPolicy::Latest)
            .sync(SyncMode::Never)
            .start(|| {
                let start = Instant::now();
                let stop = Duration::from_millis(BURN_MS);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
                start.elapsed().as_millis() as usize
            });
        self.status_label = format!("⑪ token={token} 在途，即将原地返回首页（本页视图将被注销）");
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// done 段（⑦⑧）：一次普通回调，写回 `self` 合法。四类结果四种显示，一律不许静默。
    ///
    /// 这里的 `verdict` 用不上：UI 段的墙钟是 µs 量级，本段则是「结果回来后」的另一段时间，
    /// 两者相加不等于后台工作量，所以直接把三个数分开列出来。
    #[callback]
    async fn cb_task_done(&mut self, event: &Event) {
        let origin = if self.task_origin.is_empty() {
            "两段式 done".to_string()
        } else {
            std::mem::take(&mut self.task_origin)
        };
        // `take()` 顺带把基准清空：一条结果只对应一次发起，留着旧基准会把下一轮的读数串上。
        let roundtrip_ms = self
            .task_start
            .take()
            .map(|at| at.elapsed().as_millis() as usize)
            .unwrap_or(0);
        match Task::take::<usize>(event) {
            TaskOutcome::Done(bg_ms) => {
                self.result_text = format!(
                    "{origin}：后台段 {bg_ms}ms · 发起→done 写回 {roundtrip_ms}ms（差值 = 回投唤醒 + 同视图排队）"
                );
                self.status_label =
                    "⑦⑧ done 已写回：活儿全程本页心跳与 Loading 都不该停".to_string();
            }
            TaskOutcome::Failed(e) => {
                self.result_text = format!("{origin}：后台段 panic → {}", e.message);
                self.status_label = "⑦⑧ 已失败（消息必须显示，不得 `let _ =` 吞掉）".to_string();
            }
            TaskOutcome::Stale => {
                self.result_text = format!("{origin}：本次无有效结果（已被取代 / token 无效）");
                self.status_label = "⑦⑧ Stale：连点时只认最后一次是 TaskPolicy::Latest 的预期".to_string();
            }
            TaskOutcome::TypeMismatch => {
                self.result_text = format!("{origin}：done 端取的类型与发起端不符（框架内部错误）");
                self.status_label = "⑦⑧ TypeMismatch：结果已放回表里，用对类型仍可再取".to_string();
            }
        }
    }

    /// done 段（⑨⑩ 洪水）：只更新计数，**不碰 `result_text`**（那会冲掉同轮其它读数）。
    #[callback]
    async fn cb_task_flood_done(&mut self, event: &Event) {
        match Task::take::<usize>(event) {
            TaskOutcome::Done(seq) => {
                self.flood_taken += 1;
                self.flood_text = format!(
                    "洪水：发起 {} · 已交付 {} · 异常 {} · 最后序号 {seq} · 剩余 {}",
                    self.flood_sent, self.flood_taken, self.flood_abnormal, self.flood_left
                );
            }
            other => {
                self.flood_abnormal += 1;
                self.flood_text = format!(
                    "洪水异常：done 不是 Done（{other:?}）· 发起 {} · 已交付 {} · 剩余 {}",
                    self.flood_sent, self.flood_taken, self.flood_left
                );
            }
        }
    }

    /// 两段式 UI 段的公共实现：**不 await**，返回即已交给后台线程。
    ///
    /// 本函数自己的墙钟 `ui_us` 就是「发起有多轻」的直接读数——期望 µs 量级；若它接近
    /// `BURN_MS`，说明平台没处可挪（web / 无 TaskOps），日志里会同时有一条 warn 说明。
    fn start_task(&mut self, event: &Event, sync: SyncMode, label: &str) {
        let t0 = Instant::now();
        self.task_start = Some(t0);
        self.task_origin = label.to_string();
        let token = Task::of(event)
            .done(Self::HANDLER_CB_TASK_DONE)
            .policy(TaskPolicy::Latest)
            .sync(sync)
            .start(|| {
                // 后台段：只带一个 `usize` 出来，绝不碰 `self`（闭包签名 `FnOnce() -> T` 也拦着）。
                let start = Instant::now();
                let stop = Duration::from_millis(BURN_MS);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
                start.elapsed().as_millis() as usize
            });
        let ui_us = t0.elapsed().as_micros();
        self.result_text = format!(
            "{label} 已发起 token={token}：UI 段自身 {ui_us}us（期望 µs 级，不是 {BURN_MS}ms）· 等 done 写回"
        );
        self.status_label = format!(
            "{label} 在途：这 {BURN_MS}ms 期间心跳与 Loading 照常，就说明 CPU 真没落在 UI 线程上"
        );
    }

    /// 装载洪水：`auto` = true 走 `SyncMode::Auto`（⑩），false 走 `Never`（⑨）。
    /// 计数在此一并清零，所以两次对照跑之间不必额外点「清零」。
    fn arm_flood(&mut self, auto: bool) {
        self.flood_left = FLOOD_TICKS;
        self.flood_sent = 0;
        self.flood_taken = 0;
        self.flood_abnormal = 0;
        self.flood_sync_auto = auto;
        self.flood_text = format!(
            "洪水装载：{} 帧 · 每帧一条 · in_flight=1 · Latest · SyncMode={}",
            FLOOD_TICKS,
            if auto { "Auto" } else { "Never" }
        );
        self.status_label = "洪水期间请勿点别的按钮：读数会混进同一张表".to_string();
    }

    /// 场景名 → 要派发的 handler 序列（纯查表，抽出来是为了让单测能逐个验"名字确有其人"）。
    ///
    /// 空切片 = 未知场景（`run_probe_scene` 据此在屏上留话，不静默）。
    fn probe_scene_handlers(scene: &str) -> &'static [&'static str] {
        match scene {
            "await" => &["cb_await"],
            "burn" => &["cb_burn"],
            "blocking" => &["cb_blocking"],
            "chunked" => &["cb_chunked"],
            "task_auto" => &["cb_task"],
            "task_never" => &["cb_task_never"],
            // 三条连发：`DEFAULT_IN_FLIGHT = 2` + `Latest` ⇒ 第三条必须挤掉第一条，期望正好
            // 一条 `task.stale`、第一条算完后一条「结果无人认领」warn、只有两条 done 到场
            // （补测项 ③ 的静态版：不看洪水也能验挤占口径）。
            "task_triple" => &["cb_task", "cb_task", "cb_task"],
            "flood_never" => &["cb_task_flood"],
            "flood_auto" => &["cb_task_flood_auto"],
            "stale" => &["cb_task_stale"],
            _ => &[],
        }
    }

    /// **临时**探针场景驱动：把场景名折成「派发哪个 handler、派发几次」，经**框架派发入口**投出去。
    ///
    /// 为什么不直接 `self.cb_burn().await`：那样这段慢活儿是挂在 `on_tick` 的回调体里跑的，
    /// `perf|callback` / `perf|callback.slow` 的 `handler=` 维度会全记成 `on_tick`，而且占用的
    /// 是本视图 FIFO 里「心跳」那个名额——与手点的口径就不是一回事了。改走
    /// [`WidgetFactory::dispatch_event`] 才是同一条路：事件形态为 `Click` + `value` 带 handler 名
    /// （框架自己的冒泡兜底路由，`Drawer` 内部 Button 就是这么投的），路由命中后与手点共用同一段
    /// `invoke_callback` 与同一个 FIFO，`handler=` 记名、yields 计数、`needs_data_sync` 档位
    /// （`Click` 属低频 ⇒ 回灌）都与手点逐字一致。
    ///
    /// ⚠ 与手点**仍有**一处差别，读数时必须算进去：探针跳过了组件自己的鼠标按下前置段
    /// （命中测试、按下态/焦点变更）。因此 `callback.*`、`pump.*`、`task.*`、`render.*` 同口径可比，
    /// 而「一次真点击的完整成本」在这里量不到——本机无法合成 OS 输入，这是能做到的最接近形态。
    async fn run_probe_scene(&mut self, scene: &str, event: &Event) {
        let handlers = Self::probe_scene_handlers(scene);
        if handlers.is_empty() {
            // 未知场景**不静默**：把名字留在屏上，日志与画面才对得上。
            self.result_text = format!("未知探针场景 {scene:?}：未派发任何回调");
            return;
        }
        let Some(view_id) = global_api::get_current_view_id() else {
            self.result_text = format!("探针无法派发：取不到当前视图 id（场景 {scene}）");
            return;
        };
        for handler in handlers {
            let synth = Event::new(EventType::Click, event.widget_id).with_value(*handler);
            let hit = WidgetFactory::dispatch_event(view_id, synth).await;
            if !hit {
                // 路由没命中 = 这个 handler 名在本视图压根不存在，比「点了没反应」更该响。
                self.result_text = format!("探针派发 {handler} 未命中路由（场景 {scene}）");
                return;
            }
        }
        self.status_label = format!("探针已派发场景 {scene}（{} 次 Click 兜底路由）", handlers.len());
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
        // 挂载清单：原有 6 个按钮 + 清零 + 两段式 5 个按钮 + 帧心跳，缺一即夹具不可用。
        // 清单与上方 `cb_*` 方法一一对应：新增出路按钮必须同时进 DSL，否则点不到、也量不了。
        //
        // ⚠ **done 段不在本清单里**（`cb_task_done` / `cb_task_flood_done`）：回投走
        // `background_task::dispatch`，按发起时记下的 handler 名直接构造回调，不查事件路由表，
        // 所以它们既不必、也不该出现在 DSL 中（DSL 标注形态属 M23·G8-C）。
        for handler in [
            "cb_await",
            "cb_burn",
            "cb_reentrant",
            "cb_counter",
            "cb_blocking",
            "cb_chunked",
            "cb_reset",
            "cb_task",
            "cb_task_never",
            "cb_task_flood",
            "cb_task_flood_auto",
            "cb_task_stale",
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
            "flood_text",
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

    /// **临时**（随探针一起删）：探针场景表里的 handler 名必须确有其人、且都在 DSL 挂过。
    ///
    /// 存在理由：场景表与派发都是**字符串**形态（`value` 兜底路由不看编译期名字），写错的后果是
    /// 「日志里少一类读数、屏上什么都不显示」——补测最容易踩的正是这种静默缺数。这里把两侧钉住：
    /// 每个已知场景都非空，且它要派的每个 handler 都在上面的挂载清单里（done 段不经本路径，不该出现）。
    #[test]
    fn probe_scenes_only_dispatch_mounted_callbacks() {
        use crate::view::callback_stress::CallbackStress;

        let mounted = [
            "cb_await",
            "cb_burn",
            "cb_blocking",
            "cb_chunked",
            "cb_task",
            "cb_task_never",
            "cb_task_flood",
            "cb_task_flood_auto",
            "cb_task_stale",
        ];
        for scene in [
            "await",
            "burn",
            "blocking",
            "chunked",
            "task_auto",
            "task_never",
            "task_triple",
            "flood_never",
            "flood_auto",
            "stale",
        ] {
            let handlers = CallbackStress::probe_scene_handlers(scene);
            assert!(!handlers.is_empty(), "场景 {scene} 没有映射到任何 handler");
            for handler in handlers {
                assert!(mounted.contains(handler), "场景 {scene} 派发未挂载的 {handler}");
            }
        }
        // 未知场景必须落到空表（`run_probe_scene` 据此在屏上留话，而不是静默什么都不做）。
        assert!(CallbackStress::probe_scene_handlers("no_such_scene").is_empty());
    }
}
