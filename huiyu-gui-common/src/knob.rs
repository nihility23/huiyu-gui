//! 运行期开关（环境变量旋钮）的**统一解析与口径**。
//!
//! 为什么收敛到这一处：历史上各 crate（core / tiny-skia / wgpu / vello-cpu）各自用
//! `OnceLock` + `std::env::var` 手写解析，布尔口径出现四种写法且互不一致——
//! `HYGUI_PERF` 在 tiny-skia 下 `false`/`off` 是「关」，在 core/wgpu 下却是「开」；
//! `HYGUI_SCROLL_BLIT` 用正向白名单、`HYGUI_WIDGET_ROW_DIRTY` 只认 `"0"`。取值行为
//! 随 crate 而变对使用者是纯坑。本模块提供唯一的两套口径，全部开关共用：
//!
//! - **布尔**（[`env_flag`] / [`TriKnob`] / [`perf_enabled`]）：trim 后为
//!   `"0"` / `"false"` / `"off"` / `"no"` / 空串 ⇒ **关**；其余任意非空值 ⇒ **开**；
//!   未设置 ⇒ 由调用方给的缺省档。
//! - **数值**（[`env_parsed`]）：trim 后 `parse` 成功 ⇒ 覆盖值；失败或未设置 ⇒ 缺省。
//!
//! 另有三件公共设施：
//! - [`TriKnob`]：三态旋钮（未决 / 强制开 / 强制关），进程内 `set` 优先于环境变量——
//!   「同页 A/B」验收口径（Roadmap §6.5）要求一次进程内能来回切两档，`OnceLock` 做不到。
//!   优化**转正固化**后用 [`TriKnob::fixed`]（不读环境变量、只受进程内 `set` 影响）；
//! - [`perf_enabled`] / [`force_perf`]：`HYGUI_PERF` 插桩总门的唯一实现（原 core /
//!   tiny-skia / wgpu 三处复刻，wasm 无 env 能力恒关）；
//! - [`env_present`]：判断某变量是否被**显式**设置（不含取值），供「显式设置跳过自适应门」
//!   这类语义使用。
//! - [`diag_group`] / `HYGUI_DIAG`：复合诊断预设——一行打开一组默认关的布尔取证开关
//!   （`perf` / `trace` / `all`），细粒度变量显式设置优先；只收布尔开关，数值阈值仍是独立参数。
//!
//! **2026-12-12 A 组固化批次**：默认已开的性能旋钮（C1 `HYGUI_BAND_CULL`、C2′
//! `HYGUI_OVERLAY_PARTIAL_BG`、C4 文本双缓存、C5 `HYGUI_BLIT_CLIP_HOIST`、C8
//! `HYGUI_LABEL_TEXT_INCR` 等）已删除环境变量读取，产品行为恒开——它们的环境变量通道
//! 自此**不再生效**，同进程 A/B 改走进程内 `set()`（⚑ 旋钮）或单测专用通道；
//! 其后第三阶段 SCROLL_BLIT 缺陷修复转正，`HYGUI_SCROLL_BLIT` 同批固化删除环境变量通道。
//! 详情见 ReadMe 附录 A「已固化」标记行。
//!
//! 复杂格式开关（如 `HYGUI_CALLBACK_GATE` 的门表、已移除的 `HYGUI_TEXT_SUBPIXEL_ORDER` 枚举、
//! `HYGUI_SURFACE=softbuffer` 的字面量匹配）不走布尔口径，由各自模块用 [`env_raw`] 解析，
//! 但取值口径仍以本文档为准并记录在 ReadMe「运行期开关速查」。

/// 读原始环境变量（trim 前）。wasm32 无 env 能力恒 `None`——所有调用方因此天然获得
/// 「wasm 走缺省档」的行为，无需各自 `#[cfg]`。
pub fn env_raw(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var(name).ok()
    }
}

/// 统一布尔口径：`Some(开/关)`；未设置返回 `None`（调用方 `unwrap_or` 缺省档）。
///
/// 关值：`"0"` / `"false"` / `"off"` / `"no"` / 空串（trim 后比较，大小写不敏感）；
/// 其余非空值一律视为开（`1` / `true` / `on` / `yes` 只是惯用写法，不是白名单）。
pub fn env_flag(name: &str) -> Option<bool> {
    env_raw(name).map(|v| !matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "0" | "false" | "off" | "no" | ""
    ))
}

/// 统一数值口径：trim 后 `parse` 成功即覆盖；失败 / 未设置 / wasm ⇒ `None`。
///
/// 值域校验（如 `> 0`）留给调用方——各旋钮的合法域不同，缺省档也各不相同。
pub fn env_parsed<T: std::str::FromStr>(name: &str) -> Option<T> {
    env_raw(name).and_then(|v| v.trim().parse::<T>().ok())
}

/// 某环境变量是否被**显式**设置（不关心取值，空串也算）。
///
/// 用途：「显式设置即改变定档方式」类语义（如 `HYGUI_PAR_RASTER`：未设 = 按页面工作量
/// 自适应；显式设过且非 0 = 跳过工作量模型满带强切，供极限 A/B；`=0` = 恒串行）。
/// wasm 恒 `false`。
pub fn env_present(name: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var(name).is_ok()
    }
}

/// 三态运行期旋钮：未决（首次读时按环境变量定档）/ 强制开 / 强制关。
///
/// 为什么不用 `OnceLock<bool>`：A/B 验收口径要求**同进程**来回切档（`set`），
/// before/after 必须落在同一进程里构建热度、CPU 调频、字体库加载进度才可比。
/// 进程内 `set` 优先于环境变量；未决时按 [`env_flag`] 定档，缺省档由构造给定。
pub struct TriKnob {
    state: AtomicU64,
    env: &'static str,
    /// 环境变量缺省时的档位。判据是「缺省开会不会改变像素」：只减少写入、与全画逐位
    /// 等价的（C1 带级剔除）与纯防无界增长的外提（C4/C5）默认**开**；会改变提交区域、
    /// 因而需要真机读数背书的（C2 假全量拆多矩形）默认**关**。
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

    /// **无环境变量**的固定档旋钮：未决时恒为给定档，只受进程内 [`set`](Self::set) 影响。
    ///
    /// 用途：优化**转正固化**后（不再读环境变量）仍保留同页 A/B 的进程内切档能力——
    /// 测试与基准继续 `set` 来回切，产品行为不再被环境变量改变。
    pub const fn fixed(default: bool) -> Self {
        TriKnob { state: AtomicU64::new(0), env: "", default }
    }

    /// 读取当前档位：未决时按环境变量定档（进程内 `set` 优先于环境变量）。
    pub fn get(&self) -> bool {
        match self.state.load(Ordering::Relaxed) {
            1 => return true,
            2 => return false,
            _ => {}
        }
        // 固定档（`fixed` 构造，env 为空）不碰环境变量：空名 `std::env::var("")` 恒 Err，
        // 直接回落缺省档即可，省一次 env 查询。
        let on = if self.env.is_empty() {
            self.default
        } else {
            env_flag(self.env).unwrap_or(self.default)
        };
        self.set(on);
        on
    }

    /// 强制设档（供 A/B 基准与单测同进程切换；对 wasm 也安全，只是没人调用）。
    pub fn set(&self, on: bool) {
        self.state.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    }
}

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// 进程内强制开插桩的旁路（原 tiny-skia `perf::force_perf`，上移共用）。
///
/// 为什么不用 `std::env::set_var("HYGUI_PERF","1")`：多线程下改进程环境是数据竞争之源，
/// edition 2024 起该调用直接要求 `unsafe`。而 A/B 夹具必须在**同一进程**里切档，
/// 所以给一个显式的原子旁路。
static FORCE: AtomicBool = AtomicBool::new(false);

/// 打开/关闭进程内插桩（等价于设了 `HYGUI_PERF`，且优先级更高）。
pub fn force_perf(on: bool) {
    FORCE.store(on, Ordering::Relaxed);
}

/// `HYGUI_PERF` 插桩总门的**唯一实现**（原 core / tiny-skia / wgpu 三处复刻合一）。
///
/// 口径（统一后的唯一真相）：`FORCE` 旁路优先；否则 [`env_flag`] 判定，未设置 ⇒ 关。
/// 注意与旧 core/wgpu 口径（`!empty && != "0"`）的差异：`false` / `off` / `no` 现在
/// 一律**关**——这是本次口径统一的修正项，不是回归。
/// wasm 无 env 能力 ⇒ 恒关（`FORCE` 旁路不生效：wasm 上没有计时基础设施可插）。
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
        // 细粒度 `HYGUI_PERF` 显式设置优先；未设置时由复合预设 `HYGUI_DIAG` 的 perf 组兜底。
        *ON.get_or_init(|| env_flag("HYGUI_PERF").unwrap_or_else(|| diag_group("perf")))
    }
}

// ==================== HYGUI_DIAG 复合诊断预设 ====================

/// 复合开关 `HYGUI_DIAG` 的分组标志（一次启用一组**默认关闭的布尔取证开关**）。
///
/// 存在理由：取证开关里 `HYGUI_PERF`（性能流水账）与 `HYGUI_CB_TRACE`（回调入口抓栈）是同质的
/// 「开了才有额外日志、默认关、纯布尔」开关，用户为抓一次现场往往两个都要记。合并成一个
/// 逗号分隔的预设档后，一行 `HYGUI_DIAG=perf,trace` 即可，减少认知负担。
///
/// **只收布尔取证开关**：其余诊断变量（`*_MS` / `*_CB` 阈值、`HYGUI_CALLBACK_GATE` 档位、
/// `HYGUI_CB_GATE_EXEMPT` 名单、`HYGUI_CLIP_STATS_EVERY` 间隔等）本质是**参数**而非开关——
/// 各有独立数值、需单独调节，塞进布尔分组会丢掉调节能力，故保留为细粒度变量。
#[derive(Default)]
struct DiagGroups {
    perf: bool,
    trace: bool,
}

/// 纯解析函数（便于单测）：逗号分隔、trim + 转小写；`all` 展开为 perf+trace；
/// `off` / `none` / 空项 / 未知 token 一律忽略（宽容，不 panic）。
fn diag_groups_from(raw: &str) -> DiagGroups {
    let mut g = DiagGroups::default();
    for tok in raw.split(',').map(|s| s.trim().to_ascii_lowercase()) {
        match tok.as_str() {
            "all" => {
                g.perf = true;
                g.trace = true;
            }
            "perf" => g.perf = true,
            "trace" => g.trace = true,
            _ => {}
        }
    }
    g
}

/// 解析进程级 `HYGUI_DIAG`（只读一次，wasm 无 env ⇒ 恒空组）。
fn parse_diag_groups() -> DiagGroups {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = diag_groups_from;
        DiagGroups::default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        env_raw("HYGUI_DIAG")
            .map(|s| diag_groups_from(&s))
            .unwrap_or_default()
    }
}

/// 复合诊断预设 `HYGUI_DIAG` 是否启用了 `group`（`perf` / `trace`）。
///
/// 只应由组内开关在其**细粒度变量未显式设置**时调用（细粒度优先，故老配置零回归）；
/// `HYGUI_DIAG` 未设置或不含该组 ⇒ `false`。
pub fn diag_group(group: &str) -> bool {
    static GROUPS: std::sync::OnceLock<DiagGroups> = std::sync::OnceLock::new();
    let g = GROUPS.get_or_init(parse_diag_groups);
    match group {
        "perf" => g.perf,
        "trace" => g.trace,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tri_knob_in_process_set_beats_env_and_default() {
        // 不依赖进程环境：直接测进程内 set 的三态切换（A/B 语义的核心）。
        let k = TriKnob::new("HYGUI_TEST_KNOB_NO_ENV");
        k.set(true);
        assert!(k.get());
        k.set(false);
        assert!(!k.get());
    }

    #[test]
    fn tri_knob_default_applies_when_undecided() {
        let off = TriKnob::new("HYGUI_TEST_KNOB_NO_ENV_2");
        let on = TriKnob::with_default("HYGUI_TEST_KNOB_NO_ENV_3", true);
        // 测试进程一般未设置这两个变量；若 CI 显式设了，也只影响其中一个方向的断言，
        // 故两旋钮交叉断言「缺省档与 env 定档至少在无 env 时一致」。
        match std::env::var("HYGUI_TEST_KNOB_NO_ENV_2") {
            Err(_) => assert!(!off.get()),
            Ok(_) => { let _ = off.get(); }
        }
        match std::env::var("HYGUI_TEST_KNOB_NO_ENV_3") {
            Err(_) => assert!(on.get()),
            Ok(_) => { let _ = on.get(); }
        }
    }

    #[test]
    fn tri_knob_env_parsing_matches_env_flag() {
        // 有 env 时：TriKnob 未决首读 = env_flag 判定（同口径复用，直接对照）。
        let k = TriKnob::with_default("HYGUI_TEST_KNOB_NO_ENV_4", false);
        let expect = env_flag("HYGUI_TEST_KNOB_NO_ENV_4").unwrap_or(false);
        assert_eq!(k.get(), expect);
    }

    #[test]
    fn env_parsed_basic() {
        // 解析成功 / 失败 / 未设置三态：失败与未设置同回 None。
        assert_eq!(env_parsed::<u64>("HYGUI_TEST_KNOB_NO_ENV_5"), None);
        // 任何未设置的变量 parse 都 None；成功路径依赖外部 env，不在此强测
        // （TriKnob/env_flag 的 env 路径已由上面的对照测试覆盖口径一致性）。
    }

    #[test]
    fn diag_groups_parse() {
        // 复合预设：分组名可组合、大小写不敏感、all 展开、未知/空 token 宽容忽略。
        let g = diag_groups_from("perf");
        assert!(g.perf && !g.trace);
        let g = diag_groups_from("trace");
        assert!(!g.perf && g.trace);
        let g = diag_groups_from(" PERF , trace ");
        assert!(g.perf && g.trace);
        let g = diag_groups_from("all");
        assert!(g.perf && g.trace);
        let g = diag_groups_from("off,none,unknown,");
        assert!(!g.perf && !g.trace);
        let g = diag_groups_from("");
        assert!(!g.perf && !g.trace);
        // perf,all 的混合：all 打开两组。
        let g = diag_groups_from("perf,all");
        assert!(g.perf && g.trace);
    }
}
