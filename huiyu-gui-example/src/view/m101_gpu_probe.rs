//! M101 · **G0 取证夹具** —— GPU 光栅链路的「三合一」压力页（Roadmap M101 §6 第 1 条要求的第二页）。
//!
//! ## 这一页存在的唯一理由
//! G0 的分相插桩（`huiyu-gui-render-wgpu/src/gpu_perf.rs`，2026-12-08 落码）已经能把
//! `perf|gpu.raster|…` 与 `perf|gpu.copy|…` 打出来，但**没有一页能同时制造出它俩要测的三种代价**：
//! 仓内既有的 `m93_perf_probe` 只有虚拟化滚动（测的是 `render.incr` 与 `walked`，一条 `gpu.*` 字段也
//! 牵不到），`m105_stream_probe` 证的是**绕过** UI 光栅通道的流层（日志里本就不该出 `gpu.raster`）
//! ⇒ G0 取不到读数 ⇒ §5 的门禁「G0 未出读数前 G1~G6 一律不排期」解不开。本页补的就是这个夹具。
//!
//! ## 五段采样（`PHASE_NAMES`，顺序即语义；每段只开该开的腿，好让分相行能归因到具体那条腿）
//! | # | 段名（ASCII，供脚本 grep） | 开的腿 | 这段在量什么 |
//! |---|---|---|---|
//! | 1 | `dyn_text` | 每 tick 改一次绑定文本（含中文） | `shape_calls` / `glyph_new` / `atlas_upload_bytes`（G2·G3 的对象） |
//! | 2 | `video_frame` | 每 tick 向曲面交一帧（未预乘入口） | `tex_created` / `tex_upload_bytes` / `draws_image`（G5·G6 的对象） |
//! | 3 | `overlay_toggle` | 每 2 tick 翻浮层 `visible` | `gpu.copy` 的 `kind=save_bg` / `restore_bg` + `pass_count`（G4 的对象） |
//! | 4 | `all_three` | 三腿同开 | 真实混合页的压力档（G1 合批与 G4 局部化的验收面） |
//! | 5 | `idle` | 全关 | **负对照**：本段窗内不该新增任何 `gpu.raster` 行 |
//!
//! ## 三条纪律（改动本页时别弄丢，否则读数自己骗自己）
//! 1. **tick 里只写该段该写的绑定字段**。多写一个字段 = 多标一次脏区 = 把被测代价掺进自己的代价；
//!    读数 `readout_text` 因此只在**段边界**与按钮回调里改，末尾第 5 段整段不写任何绑定字段。
//! 2. **不查几何**。本页不需要控件落位（帧尺寸是常量），故一次 `with_widget_by_id` 都不用——它是
//!    「命中即标脏」的入口（`m105_stream_probe` 的 `.ui` 头注记过这个坑，真踩过一次）。
//! 3. **每 tick 交一个新建的 `Arc<Vec<u8>>`**，不要自持固定几块缓冲轮转。第一轮真机读数（2026-12-09）
//!    就是这么写的（3 槽环），结果 40 帧只换来 `tex_created=3`、`tex_upload_bytes=1658880`（=3×552960）
//!    ——`wgpu_render::ImageKey` 的第一位是 **`Arc` 指针**，命中还要求 `src.strong_count() > 0`；页面一直
//!    攥着那三个 `Arc`，渲染侧就判「同一张活着的图」而**整帧跳过上传**。缓存判定本身是对的（内容确实
//!    没变），但它把本页要量的「每帧上传」掩成了零。真实解码器每帧给新 buffer，故本腿照它做：像素每帧
//!    不同（白条随帧号滚动）⇒ 指针与内容都不给任何短路留余地。
//!
//! ## 取数命令（页内不做任何系统调用，读数是纯页侧计数）
//! ```text
//! HYGUI_PERF=1 cargo run -p huiyu-gui-example --features wgpu -- --hy-start-view=ui/ac/m101_gpu_probe
//! ```
//! ⚠ 不开 `wgpu` 时本页照跑，但日志里没有 `gpu.*` 两行（走的是 tiny-skia 软渲）——页内读数第 4 行
//! 用 `stream_layer_capacity()` 作**代理判据**写明当前是不是 wgpu 呈现面（该口仅 wgpu 返回非 0）。
//! ⚠ 口径限制照旧（M101 §6 第 5 条）：本文件的「tick」是 Timer 触发次数，**不是帧数、更不是帧率**。

use std::sync::Arc;

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 每段采样的 tick 数：40 × 33ms ≈ 1.3s，够脚本把分位数算稳，五段连跑约 7s。
const TICKS_PER_PHASE: usize = 40;
/// 浮层腿的翻转间隔（2 tick 一次 ⇒ 一段 40 tick 内恰好 20 次开 + 20 次关）。
const OVERLAY_EVERY: usize = 2;
/// 合成帧尺寸。行宽 `480×4 = 1920B` **不是** 256 的倍数 ⇒ 顺带测到上传的行宽补齐分支
/// （与 `m105_stream_probe` 刻意选 160 宽同一个理由），而非只测天然对齐的偶数宽。
const FRAME_W: u32 = 480;
const FRAME_H: u32 = 270;

/// 五段的 ASCII 段名：日志前缀与脚本 grep 全靠它，**不得含中文**。
const PHASE_NAMES: [&str; 5] = ["dyn_text", "video_frame", "overlay_toggle", "all_three", "idle"];

/// 一段开了哪几条腿（`dyn_text` / `video` / `overlay`）。
///
/// 这张表是本文件唯一允许出现「按段号挑腿」的地方：改 [`PHASE_NAMES`] 必须同步改它，
/// 二者一起被 `phase_table_opens_one_leg_then_all_then_none` 钉住。
/// 第 5 段全关是**有意**的负对照——它不测性能，只回答「前四段的行是不是真由这些腿产生的」。
fn phase_legs(phase: usize) -> (bool, bool, bool) {
    match phase {
        0 => (true, false, false),
        1 => (false, true, false),
        2 => (false, false, true),
        3 => (true, true, true),
        _ => (false, false, false),
    }
}

/// 合成第 `slot` 槽的一帧：不透明 RGBA8（与真实视频帧同形），一条随槽位平移的白条 + 双色底。
///
/// 纯函数、无 GPU、无窗口 ⇒ 可无头单测。白条是**位置**变化而非亮度变化，肉眼一眼能判「画面在动」；
/// alpha 恒 255 而入口走 `set_surface_frame`（**未预乘**），于是渲染侧仍要过一遍 CPU 预乘 + 上传——
/// 那正是 G5① / G6 尚未做的部分。
fn synth_frame(slot: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (FRAME_W * FRAME_H * 4) as usize];
    let bar = (slot * 60) % FRAME_W;
    for y in 0..FRAME_H as usize {
        for x in 0..FRAME_W as usize {
            let i = (y * FRAME_W as usize + x) * 4;
            let in_bar = x >= bar as usize && x < (bar as usize + 48).min(FRAME_W as usize);
            // B 随纵向线性铺到 20..=254。【勿改回 `20 + (y * 2) as u8`】：270 行里的 y=127
            // 会算出 254，与 20 相加溢出 u8 ⇒ debug 档（单测）当场 panic。
            buf[i] = (20 + (y as u32 * 234 / FRAME_H)) as u8; // B 随纵向：能看出上下没装反
            buf[i + 1] = (x % 256) as u8; // G 随横向
            buf[i + 2] = if in_bar { 255 } else { 30 }; // R 画白条
            buf[i + 3] = 255; // 不透明
        }
    }
    buf
}

/// 一帧交出去后渲染侧**应当**上传的字节数：`write_image_pixels` 按 `bytes_per_row` 补齐到 256
/// 的倍数再乘行数（见 `wgpu_render.rs` 的 `add_tex_upload(need)` 处）。
///
/// 脚本直接拿日志里的 `tex_upload_bytes` 除以本数就是「真上传了几帧」，不必手算——`FRAME_W` 一改
/// 手算就作废，故这条由 `tex_upload_accounts_for_row_padding` 钉住（480×270 ⇒ 2048×270 = 552960）。
fn tex_upload_bytes_per_frame() -> u64 {
    (FRAME_W * 4).next_multiple_of(256) as u64 * FRAME_H as u64
}

/// 动态文本腿的内容（纯函数）：每 tick 一个新串，且**含中文**——纯 ASCII 会让 shaping 只碰拉丁字形，
/// 与真实中文界面的 atlas 命中率不是一个数。
fn dyn_line(tick: usize, ms: u128) -> String {
    format!("tick={tick} Δ={ms}ms · 动态中文文本 {tick} 期采样中")
}

/// 段结论行（纯函数）：ASCII 段名 + 页侧自记的三个计数，与日志里的分相行按段名对账。
fn phase_line(name: &str, ticks: usize, wall_ms: usize, pushed: usize, texts: usize, flips: usize) -> String {
    format!(
        "name={name} ticks={ticks} wall={wall_ms}ms frames_pushed={pushed} text_updates={texts} overlay_flips={flips}"
    )
}

/// M101 G0 压力页视图模型。
///
/// 绑定字段只有三个（两个 `String` + 一个 `bool`，都是 `#[view]` 宏认得的叶子类型）；采样用的
/// 时刻与计数一律走 `#[state]`——标了它即被全部绑定臂跳过，于是写它**不会标脏**，第 5 段才可能真静。
#[view("ui/ac/m101_gpu_probe.ui")]
pub struct M101GpuProbe {
    /// 动态文本（`{{dyn_text}}`）——第 1、4 段每 tick 改写。
    pub dyn_text: String,
    /// 读数（`{{readout_text}}`）——只在段边界与按钮回调里改。
    pub readout_text: String,
    /// 浮层显隐（`visible: {{ov_shown}}`）——第 3、4 段每 `OVERLAY_EVERY` tick 翻一次。
    pub ov_shown: bool,

    /// 建件以来的总 tick（`#[state]`：写它不标脏）。
    #[state]
    tick: usize,
    /// 当前段号（`>= PHASE_NAMES.len()` = 跑完）。
    #[state]
    phase: usize,
    /// 当前段剩余 tick（0 = 未在采样）。
    #[state]
    left: usize,
    /// 起钟基准（首 tick 惰性建立，不把启动耗时算进第一段）。
    #[state]
    base: Option<Instant>,
    /// 当前段起钟（段末折算墙钟）。
    #[state]
    phase_start: Option<Instant>,
    /// 已结束段的结论行。
    #[state]
    phase_lines: Vec<String>,
    /// 已交帧数（与日志里 `tex_upload_bytes / tex_upload_bytes_per_frame()` 对账）。
    #[state]
    pushed: usize,
    /// 已改写动态文本次数。
    #[state]
    text_updates: usize,
    /// 已翻浮层次数。
    #[state]
    flips: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M101GpuProbe {
    async fn on_create(&mut self) {
        // 不预建帧缓冲：视频腿每 tick 现交一个新 `Arc`（理由见文件头纪律 3）。
        // ⚠ `stream_layer_capacity()` 在本时刻**必然**返回 0：呈现面是在建窗时才创建的（第一轮日志
        // 实测：建件 03:22:11.351、wgpu instance 03:22:11.431）——以它判「是不是 wgpu」要等到 `refresh()`
        // （最早在 900ms 后的 `auto_start`）才成立，故本行不再打这个数。
        debug!(
            "[M101Probe] view created frame={}x{} raw={}B upload={}B/帧 (bpr 补齐到 256)",
            FRAME_W,
            FRAME_H,
            FRAME_W * FRAME_H * 4,
            tex_upload_bytes_per_frame()
        );
    }

    /// 一次性自动开跑（`.ui` 里 900ms 单次 Timer）：无人值守取证不必模拟点击。
    #[callback]
    async fn auto_start(&mut self) {
        self.begin(true);
    }

    /// 「开始五段采样」按钮。
    #[callback]
    async fn start_sweep(&mut self) {
        self.begin(false);
    }

    /// 开跑实现。正在采样（`left > 0`）则**直接忽略**——重入会把段计数打乱，
    /// 「每段 40 tick」这个口径就废了；跑完后再点则可重跑（上一轮的结论行作废）。
    /// `announce` = 自动腿：还要把 wgpu 代理判据写进读数（用户不在场，得有一条能事后判读的证据）。
    fn begin(&mut self, announce: bool) {
        if self.left > 0 {
            debug!("[M101Probe] sweep already running phase={} left={}", self.phase, self.left);
            return;
        }
        self.phase_lines.clear();
        self.phase = 0;
        self.left = TICKS_PER_PHASE;
        self.phase_start = None;
        self.base.get_or_insert_with(Instant::now);
        self.pushed = 0;
        self.text_updates = 0;
        self.flips = 0;
        debug!("[M101Probe] sweep begin ticks_per_phase={TICKS_PER_PHASE} phases={}", PHASE_NAMES.len());
        if announce {
            self.refresh();
        }
    }

    /// tick 心跳：只在采样窗内按当前段改写该改的绑定字段；空闲时**只加一个 `#[state]` 计数**。
    #[callback]
    async fn on_tick(&mut self) {
        self.tick += 1;
        if self.left == 0 {
            return;
        }
        if self.phase >= PHASE_NAMES.len() {
            self.finish();
            return;
        }
        let started = self.phase_start.is_none();
        let ms = self.base.map(|t| t.elapsed().as_millis()).unwrap_or(0);
        self.phase_start.get_or_insert_with(Instant::now);
        // 段首/段尾这两行是脚本切窗的唯一边界，必须逐字 ASCII 且成对。
        if started {
            debug!("[M101Probe] phaseBegin name={} ticks={TICKS_PER_PHASE}", PHASE_NAMES[self.phase]);
        }

        let (dyn_on, vid_on, ov_on) = phase_legs(self.phase);
        if dyn_on {
            // 只写 dyn_text 这一个绑定字段：gp_out 绑的 readout_text 一动不动。
            self.dyn_text = dyn_line(self.tick, ms);
            self.text_updates += 1;
        }
        if vid_on {
            // 未预乘入口：渲染侧要过 CPU 预乘 + write_texture（G5①/G6 的对象）。
            // 每 tick 一个新 `Arc` + 新一帧像素（白条随 `pushed` 平移），不给 `ImageKey` 留命中机会。
            // 交不出去（曲面未命中）只记一行日志、**不提前 return**：本 tick 仍要计入采样窗，
            // 否则 MISS 会把这一段吊成永不结束。
            if global_api::set_surface_frame("gp_video", Arc::new(synth_frame(self.pushed as u32)), FRAME_W, FRAME_H) {
                self.pushed += 1;
            } else {
                debug!("[M101Probe] surface MISS：未命中 gp_video ⇒ 视频帧腿空转");
            }
        }
        if ov_on && self.tick.is_multiple_of(OVERLAY_EVERY) {
            self.ov_shown = !self.ov_shown;
            self.flips += 1;
        }

        self.left -= 1;
        if self.left == 0 {
            self.close_phase(ms);
        }
    }

    /// 收一段：算墙钟、写日志、推进段号；末段结束交给 [`finish`]。
    fn close_phase(&mut self, ms: u128) {
        let name = PHASE_NAMES[self.phase];
        let wall = self.phase_start.map(|t| t.elapsed().as_millis() as usize).unwrap_or(0);
        let line = phase_line(name, TICKS_PER_PHASE, wall, self.pushed, self.text_updates, self.flips);
        debug!("[M101Probe] phaseEnd {line} at={ms}ms");
        self.phase_lines.push(line);
        self.phase_start = None;
        self.phase += 1;
        if self.phase >= PHASE_NAMES.len() {
            self.finish();
        } else {
            // 下一段从零开始计数：段结论行里的三个计数是**本段**增量，不是累计。
            self.pushed = 0;
            self.text_updates = 0;
            self.flips = 0;
            self.left = TICKS_PER_PHASE;
        }
    }

    /// 跑完/停掉：关掉采样窗（`left = 0` ⇒ 后续 tick 全部空转），并把五段结论一次性折进读数。
    fn finish(&mut self) {
        self.left = 0;
        self.phase = PHASE_NAMES.len();
        debug!("[M101Probe] sweep end phases={}", self.phase_lines.len());
        self.refresh();
    }

    /// 「立即停」按钮：中途掐表，也把已跑完的段留下（未跑完的那段不补行，免得读数假完整）。
    #[callback]
    async fn stop_sweep(&mut self) {
        debug!("[M101Probe] stopped by button at tick={} phase={}", self.tick, self.phase);
        self.left = 0;
        self.refresh();
    }

    /// 「手动翻浮层」按钮：不经采样也能单验一次 `gpu.copy`（开一帧、关一帧）。
    #[callback]
    async fn toggle_overlay(&mut self) {
        self.ov_shown = !self.ov_shown;
        debug!("[M101Probe] overlay toggled by button -> {}", self.ov_shown);
    }

    /// 浮层内「关闭」按钮。
    #[callback]
    async fn close_overlay(&mut self) {
        self.ov_shown = false;
        debug!("[M101Probe] overlay closed by its own button");
    }

    /// 「复读读数」按钮。
    #[callback]
    async fn read_out(&mut self) {
        self.refresh();
    }

    /// 把当前状态折进 `{{readout_text}}`（**只在段边界与按钮回调里调用**，理由见文件头纪律 1）。
    fn refresh(&mut self) {
        let cap = global_api::stream_layer_capacity();
        let mut s = String::new();
        s.push_str(&format!(
            "tick={} · 段={}/{} · 每帧应上传={}B\n",
            self.tick,
            self.phase.min(PHASE_NAMES.len()),
            PHASE_NAMES.len(),
            tex_upload_bytes_per_frame()
        ));
        s.push_str(&format!("本段计数：帧={} 文本={} 浮层翻转={}\n", self.pushed, self.text_updates, self.flips));
        for l in &self.phase_lines {
            s.push_str(l);
            s.push('\n');
        }
        s.push_str(&format!(
            "wgpu 代理判据：stream_layer_capacity()={cap} ⇒ {}",
            if cap > 0 { "当前是 wgpu 呈现面，日志里应有 gpu.raster / gpu.copy" } else { "非 wgpu 呈现面 ⇒ 日志只有 render.incr / present.surface（若本页刚建件就读、呈现面未起窗也会是 0）" }
        ));
        self.readout_text = s;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        dyn_line, phase_legs, phase_line, synth_frame, tex_upload_bytes_per_frame, FRAME_H, FRAME_W, OVERLAY_EVERY,
        PHASE_NAMES, TICKS_PER_PHASE,
    };
    use huiyu_gui::core::common::global_api;

    /// 门禁：页已登记、根是 `Window`（`--hy-start-view` 硬要求）、三条腿的挂点与两个 Timer 齐备。
    #[test]
    fn m101_probe_wires_all_legs() {
        let v = global_api::create_view("ui/ac/m101_gpu_probe").expect("view 'ac/m101_gpu_probe' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m101_gpu_probe empty content");
        assert!(global_api::check_ui_is_window_root("ui/ac/m101_gpu_probe"), "根必须是 Window（start_view 覆盖要求）");
        // 三条腿各自的锚点：曲面 id、动态文本绑定、浮层 visible 绑定。
        assert!(ui.contains("gp_video"), "missing surface id gp_video");
        assert!(ui.contains("{{dyn_text}}"), "missing display binding {{dyn_text}}");
        assert!(ui.contains("{{ov_shown}}"), "missing overlay binding {{ov_shown}}");
        assert!(ui.contains("gp_float"), "missing float layout name gp_float");
        assert!(ui.contains("{{readout_text}}"), "missing display binding {{readout_text}}");
        for cb in ["on_tick", "auto_start", "start_sweep", "stop_sweep", "toggle_overlay", "close_overlay", "read_out"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 采样心跳必须重复；自动开跑必须单次（重复开跑会把段计数搅浑）。
        assert!(ui.contains("repeat: true"), "tick timer must repeat");
        assert!(ui.contains("repeat: false"), "auto-start timer must be one-shot");
    }

    /// 真相表：①②③ 段各只开一腿、④ 全开、⑤ 全关（负对照）；段名一律 ASCII 供脚本 grep。
    #[test]
    fn phase_table_opens_one_leg_then_all_then_none() {
        assert_eq!(PHASE_NAMES.len(), 5);
        assert_eq!(phase_legs(0), (true, false, false), "第 1 段只能开动态文本腿");
        assert_eq!(phase_legs(1), (false, true, false), "第 2 段只能开视频帧腿");
        assert_eq!(phase_legs(2), (false, false, true), "第 3 段只能开浮层腿");
        assert_eq!(phase_legs(3), (true, true, true), "第 4 段三腿全开");
        assert_eq!(phase_legs(4), (false, false, false), "第 5 段必须全关（负对照）");
        assert_eq!(phase_legs(9), (false, false, false), "越界段号按全关处理，不得 panic");
        for n in PHASE_NAMES {
            assert!(n.is_ascii() && !n.is_empty(), "段名须 ASCII：{n:?}");
        }
    }

    /// 帧：字节数与声明尺寸严格相符、alpha 恒 255（不透明）、行宽刻意不 256 对齐（测补齐分支）。
    #[test]
    fn synth_frame_is_opaque_and_deliberately_unaligned() {
        let f = synth_frame(0);
        assert_eq!(f.len(), (FRAME_W * FRAME_H * 4) as usize);
        assert!(f.as_chunks::<4>().0.iter().all(|p| p[3] == 255), "alpha 必须恒 255");
        assert_ne!((FRAME_W * 4) % 256, 0, "行宽必须不是 256 的倍数，否则测不到补齐分支");
        const { assert!(TICKS_PER_PHASE > OVERLAY_EVERY, "每段 tick 数须大于翻转间隔，否则浮层腿翻不满一轮"); }
    }

    /// 上传口径：`write_image_pixels` 把行宽补齐到 256 的倍数，故一帧的上传量大于原始字节数。
    /// 本数就是脚本把 `tex_upload_bytes` 折算成「真上传了几帧」的除数（第一轮实测 1658880/552960=3）。
    #[test]
    fn tex_upload_accounts_for_row_padding() {
        let raw = (FRAME_W * FRAME_H * 4) as u64;
        let up = tex_upload_bytes_per_frame();
        assert_eq!(up, 552_960, "480×270 的行宽补齐后应为 2048B/行");
        assert!(up > raw, "未对齐的宽必须让补齐后的上传量严格大于原始像素量（{up} > {raw}）");
        assert_eq!(up % FRAME_H as u64, 0, "应是整行宽×整行数");
    }

    /// 逐帧像素必不同（白条随帧号平移）⇒ `ImageKey` 之外也不给「同内容去重」留余地。
    #[test]
    fn fresh_frames_differ_in_pixels() {
        let a = synth_frame(0);
        let b = synth_frame(1);
        let c = synth_frame(2);
        assert_ne!(a, b);
        assert_ne!(b, c);
        // 逐行第 0 列：帧 0 的白条恰从第 0 列起（在条内），帧 1/2 已把白条推到 60/120 列（第 0 列在条外）。
        assert_eq!(a[2], 255, "帧 0 白条应起于第 0 列");
        assert_eq!(b[2], 30, "帧 1 时列 0 已滚出白条");
        assert_eq!(b[(60usize * 4) + 2], 255, "帧 1 白条应起于第 60 列");
        assert_eq!(c[(120usize * 4) + 2], 255, "帧 2 白条应起于第 120 列");
    }

    /// 结论行与动态文本行：段名逐字进日志（脚本据此切窗），动态串必须含中文（shaping 走 CJK 字形）。
    #[test]
    fn lines_carry_ascii_tag_and_cjk_body() {
        let l = phase_line("dyn_text", 40, 1330, 0, 40, 0);
        assert!(l.contains("name=dyn_text") && l.contains("ticks=40") && l.contains("text_updates=40"));
        let d = dyn_line(7, 1234);
        assert!(d.contains("tick=7") && d.contains("Δ=1234ms"));
        assert!(!d.is_ascii(), "动态文本须含中文，否则测不到 CJK shaping：{d}");
    }
}
