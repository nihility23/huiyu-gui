//! M101 · CPU 链路归因插桩与运行期旋钮。
//!
//! 为什么不在本 crate 直接用 `huiyu-gui-core` 的 `perf`：本 crate 是 core 的**下游**依赖，
//! 反向依赖会成环。故这里复刻 core `common::perf` 的**同一种日志格式**
//! （`perf|<节点>|<耗时us>|<附加指标>` 单行、`HYGUI_PERF` 门控、wasm32 恒关），
//! 采样脚本无需为两条链路各写一套解析。
//!
//! 旋钮一律做成三态（未决 / 强制开 / 强制关）而非 `OnceLock<bool>`：M101 的验收口径是
//! **「同页开关 A/B」**（Roadmap §6.5），一次进程内必须能来回切两档。若用 `OnceLock`，
//! before/after 只能落在两个进程里，构建热度、CPU 调频、字体库加载进度都不同，读数不可比。

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// 三态运行期旋钮。`0` = 未决（首次读时按环境变量定档），`1` = 强制开，`2` = 强制关。
pub struct TriKnob {
    state: AtomicU64,
    env: &'static str,
    /// 环境变量缺省时的档位。改变像素或帧时语义的新路（C1/C2）默认**关**，
    /// 纯防无界增长、逐位等价的外提（C4/C5）默认**开**。
    default: bool,
}

impl TriKnob {
    /// 由环境变量名建旋钮，缺省档 = **关**（新优化的保守默认）。
    pub const fn new(env: &'static str) -> Self {
        TriKnob { state: AtomicU64::new(0), env, default: false }
    }

    /// 由环境变量名建旋钮并指定缺省档。
    pub const fn with_default(env: &'static str, default: bool) -> Self {
        TriKnob { state: AtomicU64::new(0), env, default }
    }

    /// 读取当前档位：未决时按环境变量定档（显式设置优先于环境变量）。
    pub fn get(&self) -> bool {
        match self.state.load(Ordering::Relaxed) {
            1 => return true,
            2 => return false,
            _ => {}
        }
        let on = match std::env::var(self.env) {
            Ok(v) => !matches!(v.trim(), "0" | "false" | "off" | "no" | ""),
            Err(_) => self.default,
        };
        self.set(on);
        on
    }

    /// 强制设档（供 A/B 基准与单测同进程切换；对 wasm 也安全，只是没人调用）。
    pub fn set(&self, on: bool) {
        self.state.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    }
}

/// **C1** 带级图元裁剪：每条带只画包围盒落在带内的图元。默认关（保守：先取读数再定默认档）。
pub static K_BAND_CULL: TriKnob = TriKnob::new("HYGUI_BAND_CULL");
/// **C2** 假全量拆多矩形：脏区并集包围盒越过 60% 但真实并集面积很小时，逐矩形提交。默认关。
pub static K_DAMAGE_SPLIT: TriKnob = TriKnob::new("HYGUI_DAMAGE_SPLIT");
/// **C4** 文本位图缓存容量闸：超限淘汰以防无界增长。默认开（不改像素，只防内存膨胀）。
pub static K_TEXT_CACHE_CAP: TriKnob = TriKnob::with_default("HYGUI_TEXT_CACHE_CAP", true);
/// **C4** 文本 shaping/布局缓存：按样式 + 宽度复用字形布局，动态文本只重排变化行。
/// 逐位等价（布局结果只省 `set_text` + `shape_until_scroll`），默认开。
pub static K_TEXT_SHAPE_CACHE: TriKnob = TriKnob::with_default("HYGUI_TEXT_SHAPE_CACHE", true);
/// **C5** 文本 blit 的裁剪判定外提：把逐像素 `clip` 比较换成行/列区间。默认开（逐位等价）。
pub static K_BLIT_CLIP_HOIST: TriKnob = TriKnob::with_default("HYGUI_BLIT_CLIP_HOIST", true);
/// **C2′** 浮层背景快照局部化：只保存/恢复 overlay 覆盖区域的像素，而不是整幅 clone +
/// 整幅回写 + `full_damage`。同页 A/B 实测 p50 −80.4%、逐位一致 OK 后默认开；
/// `HYGUI_OVERLAY_PARTIAL_BG=0` 或旋钮强制关可一键回到整幅路径。
pub static K_OVERLAY_PARTIAL_BG: TriKnob = TriKnob::with_default("HYGUI_OVERLAY_PARTIAL_BG", true);

/// 基准/单测在进程内强制开插桩。
///
/// 为什么不用 `std::env::set_var("HYGUI_PERF","1")`：多线程下改进程环境是数据竞争之源，
/// edition 2024 起该调用直接要求 `unsafe`。而 A/B 夹具必须在**同一进程**里切档
/// （见文件头注释），所以给一个显式的原子旁路。
static FORCE: AtomicBool = AtomicBool::new(false);

/// 打开/关闭进程内插桩（等价于设了 `HYGUI_PERF`，且优先级更高）。
pub fn force_perf(on: bool) {
    FORCE.store(on, Ordering::Relaxed);
}

/// 后端总插桩开关（`HYGUI_PERF=1` 或 [`force_perf`]）。与 core 的 `perf::enabled()` 同名同义。
pub fn perf_enabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if FORCE.load(Ordering::Relaxed) {
            return true;
        }
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            std::env::var("HYGUI_PERF").map(|v| !matches!(v.trim(), "0" | "false" | "off" | "no")).unwrap_or(false)
        })
    }
}

/// 与 core `perf::mark` 同格式的打点（不受 `HYGUI_PERF` 门控时由调用方自行判断）。
pub fn mark(node: &str, elapsed_us: u128, extra: &str) {
    tracing::info!("perf|{}|{}|{}", node, elapsed_us, extra);
}

// —— 后端内累计的 burden 计数器（Roadmap §6.2 判据②：与后端无关的工作量指标）——

/// 本帧各带**实际派发绘制**的图元次数合计（C1：裁剪开则显著下降）。
pub static BAND_DRAWN: AtomicU64 = AtomicU64::new(0);
/// 本帧各带**候选**图元次数合计 = 图元数 × 带数（未裁剪时的 BAND_DRAWN）。
/// 被裁剪跳过的次数由 `BAND_TOTAL − BAND_DRAWN` 得出，不单设计数器（避免两处真相）。
pub static BAND_TOTAL: AtomicU64 = AtomicU64::new(0);
/// 文本位图缓存命中次数（C0：成功路径也要打命中日志，M19 教训）。
pub static TEXT_HIT: AtomicU64 = AtomicU64::new(0);
/// 文本位图缓存未命中次数。
pub static TEXT_MISS: AtomicU64 = AtomicU64::new(0);
/// 文本缓存因容量闸被淘汰的条目数（C4）。
pub static TEXT_EVICT: AtomicU64 = AtomicU64::new(0);
/// 文本 shaping/布局缓存命中 / 未命中（C4 两级缓存的第一级）。
pub static SHAPE_HIT: AtomicU64 = AtomicU64::new(0);
pub static SHAPE_MISS: AtomicU64 = AtomicU64::new(0);
/// 本帧 swizzle 写入的像素数（C2/C6：局部提交应显著小于全幅）。
pub static SWIZZLE_PX: AtomicU64 = AtomicU64::new(0);
/// **C5** 走「裁剪区间外提」的文本 blit 次数（成功路径也要有读数，M19 教训）。
pub static BLIT_HOIST_FRAMES: AtomicU64 = AtomicU64::new(0);
/// **C2** 本帧登记的脏区矩形总数（拆分前后不变，用来核对「矩形数 → 提交矩形数」的收敛）。
pub static DAMAGE_TOTAL_RECTS: AtomicU64 = AtomicU64::new(0);
/// 本帧提交决策计数：`[整幅次数, 多矩形次数, 跳过次数]`。
pub static DAMAGE_FULL: AtomicU64 = AtomicU64::new(0);
pub static DAMAGE_RECTS: AtomicU64 = AtomicU64::new(0);
pub static DAMAGE_SKIP: AtomicU64 = AtomicU64::new(0);

/// 取走并清零一个计数器。
///
/// 生产路径不用它（帧边界改由 [`begin_frame`] 归零，读数直接表示「本帧」），
/// 留给单测在断言完一组计数后清场。
pub fn take(counter: &AtomicU64) -> u64 {
    counter.swap(0, Ordering::Relaxed)
}

/// 累加一个 burden 计数（内部自判 `HYGUI_PERF`）。
///
/// 门控放在这里而非各调用点，是为了让「未开插桩」与「开了但从不调 `take`」两种情形
/// 都不会让计数器跨帧无界增长 —— 那样的读数与上一帧无关，比没有读数更误导。
#[inline]
pub fn bump(counter: &AtomicU64) {
    if perf_enabled() {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

/// [`bump`] 的批量版（行带裁剪按「本带绘制次数」一次加 n）。
#[inline]
pub fn bump_by(counter: &AtomicU64, n: u64) {
    if perf_enabled() && n > 0 {
        counter.fetch_add(n, Ordering::Relaxed);
    }
}

/// 只读快照（不吞掉）。
pub fn peek(counter: &AtomicU64) -> u64 {
    counter.load(Ordering::Relaxed)
}

/// 清零全部 burden 计数器。
pub fn reset_all() {
    for c in [
        &BAND_DRAWN,
        &BAND_TOTAL,
        &TEXT_HIT,
        &TEXT_MISS,
        &TEXT_EVICT,
        &SHAPE_HIT,
        &SHAPE_MISS,
        &SWIZZLE_PX,
        &BLIT_HOIST_FRAMES,
        &DAMAGE_TOTAL_RECTS,
        &DAMAGE_FULL,
        &DAMAGE_RECTS,
        &DAMAGE_SKIP,
    ] {
        c.store(0, Ordering::Relaxed);
    }
}

/// 帧首归零：让所有 burden 读数天然表示「本帧」而非「自进程启动累计」。
///
/// 由各呈现路径入口调用（`render_to_buffer` / `render_to_rgba` / `present_rgba`）。
/// 未开 `HYGUI_PERF` 时是空操作 —— 那时 `bump` 本就不累加，清零也无意义。
pub fn begin_frame() {
    // 帧代际无条件递增：C4 的代际 LRU 需要它来识别「上一帧/本帧都在用」的条目，
    // 不能挂在 HYGUI_PERF 门控下（关插桩时容量闸仍须工作）。
    FRAME_ID.fetch_add(1, Ordering::Relaxed);
    if perf_enabled() {
        reset_all();
    }
}

/// 当前帧代际（由 [`begin_frame`] 递增）。C4 代际 LRU 用它判定「最近两帧用过」。
pub fn frame_id() -> u64 {
    FRAME_ID.load(Ordering::Relaxed)
}

static FRAME_ID: AtomicU64 = AtomicU64::new(0);

/// 一帧的 burden 读数（Roadmap §6.2 判据②：与后端无关的工作量指标）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Burden {
    /// 各带实际派发绘制的图元次数合计。
    pub band_drawn: u64,
    /// 各带候选图元次数合计（= 图元数 × 带数）。
    pub band_total: u64,
    /// 文本位图缓存命中 / 未命中 / 因容量闸淘汰。
    pub text_hit: u64,
    pub text_miss: u64,
    pub text_evict: u64,
    /// shaping/布局缓存命中 / 未命中。
    pub shape_hit: u64,
    pub shape_miss: u64,
    /// 本帧 swizzle（或等价的像素侧重排）写入的像素数。
    pub swizzle_px: u64,
    /// 走「裁剪区间外提」的文本 blit 次数。
    pub blit_hoist: u64,
    /// 本帧登记的脏区矩形总数。
    pub damage_rects_in: u64,
    /// 提交决策：整幅 / 多矩形 / 跳过。
    pub damage_full: u64,
    pub damage_rects: u64,
    pub damage_skip: u64,
}

impl Burden {
    /// 读取当前帧的 burden 快照。
    pub fn snapshot() -> Burden {
        Burden {
            band_drawn: peek(&BAND_DRAWN),
            band_total: peek(&BAND_TOTAL),
            text_hit: peek(&TEXT_HIT),
            text_miss: peek(&TEXT_MISS),
            text_evict: peek(&TEXT_EVICT),
            shape_hit: peek(&SHAPE_HIT),
            shape_miss: peek(&SHAPE_MISS),
            swizzle_px: peek(&SWIZZLE_PX),
            blit_hoist: peek(&BLIT_HOIST_FRAMES),
            damage_rects_in: peek(&DAMAGE_TOTAL_RECTS),
            damage_full: peek(&DAMAGE_FULL),
            damage_rects: peek(&DAMAGE_RECTS),
            damage_skip: peek(&DAMAGE_SKIP),
        }
    }

    /// 带级裁剪率 `drawn/total`（C1 判据；无带数据时返回 1.0 表示「未裁剪」）。
    pub fn band_ratio(&self) -> f64 {
        if self.band_total == 0 {
            1.0
        } else {
            self.band_drawn as f64 / self.band_total as f64
        }
    }

    /// shaping/布局缓存命中率（无访问时记 0）。
    pub fn shape_hit_ratio(&self) -> f64 {
        let seen = self.shape_hit + self.shape_miss;
        if seen == 0 { 0.0 } else { self.shape_hit as f64 / seen as f64 }
    }

    /// 文本缓存命中率 `hit/(hit+miss)`（无访问时记 0，避免把「没有文本」读成「全命中」）。
    pub fn text_hit_ratio(&self) -> f64 {
        let seen = self.text_hit + self.text_miss;
        if seen == 0 {
            0.0
        } else {
            self.text_hit as f64 / seen as f64
        }
    }
}
