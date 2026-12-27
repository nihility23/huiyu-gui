//! M105 真机腿：独立呈现面（**流层**）的实机取证页。
//!
//! ## 本页要证明的那一件事
//! 高频帧（视频 / 摄像头）从「生产者线程」到屏幕，**不再经过 UI 的光栅通道**：
//! 层自持 ring 纹理、present 时在 swapchain 上直接与 UI 画面合成（实现见
//! `huiyu-gui-render-wgpu/src/stream.rs`，设计论证见 `huiyu-gui/roadmap/RoadmapFinished.md` 的 M105 章）。
//! 无头侧已有 16 条像素级用例钉住合成正确性；本页补的是**运行时接线**这一环——
//! `Application → Window → PresentSurface::stream_hub → StreamHub` 这条取用链在真机上是否
//! 真的通、以及「UI 零脏区时层仍能上屏」在真人眼里是否成立。
//!
//! ## 三条判据（详见 `.ui` 头注）
//! ① 层帧滚动；② 页面文本一字不动（Timer 不写绑定字段 ⇒ UI 无脏区）；
//! ③ 只改 `set_rect` 也能刷一帧 present。开 `HYGUI_PERF=1` 另有
//! `perf|present.surface|...layers=1` 的读数佐证。
//!
//! ## 判据 ② 成立的两条前提（改动本页时别把它们弄丢）
//! 1. 取舞台几何只能走 `global_api::peek_widget_by_id`（只读）。用 `with_widget_by_id` 会
//!    「命中即标脏」，日志随即变成 `perf|render.incr ... dirty=1/12` —— 页面每帧被自己的查询
//!    画脏，独立性当场失效（本项目初版就踩在这里，是靠日志读数才发现的）；
//! 2. 交帧后显式 `Application::request_redraw_dirty()` 唤醒一次（层不会自攒唤醒）。零脏早退
//!    已按 `PresentSurface::stream_has_pending` 给层放行，故这次唤醒在页面完全静止时也能走到
//!    `present()`。
//!
//! 于是本页真正的读数判据是：**`present.surface` 有 `layers=1`、而 `render.incr` 是 `dirty=0/12`**
//! （或干脆没有 incr 行）——UI 没重画任何东西，屏幕上的层帧却在推进。
//!
//! ## 后端门控（不是缺陷，是能力探测）
//! 流层目前只由 wgpu 呈现面实作，其余五后端走 `PresentSurface::stream_hub` 的默认 `None`。
//! 故必须 `cargo run -p huiyu-gui-example --features wgpu -- --hy-start-view=ui/ac/m105_stream_probe`；
//! 不开 `wgpu` 时本页如实报「当前后端不支持流层」，绝不假装成功。

use std::sync::Arc;

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::label::Label;
// 只需 `StreamHandle`：`stream_surface()` 返回的已是 `Arc<dyn StreamSurface>`，
// dyn 对象的方法无需把该 trait 再引入作用域（多引一次反而会报 unused import）。
use huiyu_gui::huiyu_gui_graphics::render::StreamHandle;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 层的稳定 id（同 id 复用同一层，重复点「启动流层」不会叠两层）。
const LAYER_ID: &str = "m105_probe";

/// 舞台控件的 DSL id（与 `.ui` 中 `id: sp_stage` 逐字一致，测试亦据此核对）。
const STAGE_ID: &str = "sp_stage";

/// 合成帧尺寸。刻意选 160×90（宽×4=640 不是 256 的倍数）：顺带走一遍上传的**行宽补齐**分支
/// （`stream.rs` 里借 hub 级 scratch 补零那条路），而不是只测天然对齐的偶数宽。
const FRAME_W: u32 = 160;
const FRAME_H: u32 = 90;

/// 生成第 `phase` 帧：预乘 RGBA8（全不透明），一条随 phase 滚动的白条 + 双色底。
///
/// 纯函数、无 GPU、无窗口 ⇒ 可直接无头单测（见 `synth_frame_*` 三条用例），真机页只负责
/// 把它交给层。滚动条是**位置**变化而非亮度变化，肉眼更容易判断「帧确实在推进、且没撕裂」。
fn synth_frame(phase: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (FRAME_W * FRAME_H * 4) as usize];
    let bar = (phase % FRAME_W) as usize;
    for y in 0..FRAME_H as usize {
        for x in 0..FRAME_W as usize {
            let i = (y * FRAME_W as usize + x) * 4;
            let in_bar = (x >= bar && x < bar + 24) || (bar + 24 > FRAME_W as usize && x < (bar + 24) % FRAME_W as usize);
            // B 随纵向、G 随横向渐变：静态底，便于看出白条在动、也便于看出上下有没有装反。
            buf[i] = 20 + (y * 2) as u8; // B
            buf[i + 1] = 60 + x as u8; // G
            buf[i + 2] = if in_bar { 255 } else { 30 }; // R
            buf[i + 3] = 255; // 预乘且不透明：alpha 恒 255
        }
    }
    buf
}

/// 舞台落位（逻辑像素）。
type Rect = (f32, f32, f32, f32);

/// 读数文本（纯函数）：`None` 如实写 MISS，绝不拿声明值顶替实测值。
fn readout(stage: Option<Rect>, running: bool, pushed: u64, seq: u64, alt: bool) -> String {
    let rect = match stage {
        Some((x, y, w, h)) => format!("舞台落位: x={x} y={y} w={w} h={h}"),
        None => "舞台落位: MISS（未命中 sp_stage，层矩形无从登记）".to_string(),
    };
    let state = if running { "已启动" } else { "未启动" };
    let which = if alt { "紧凑档（内缩 1/4）" } else { "舞台档（铺满 sp_stage）" };
    format!("{state} · 当前矩形: {which}\n{rect}\n本地已交帧: {pushed}\n层内序号 seq: {seq}\n（本页文本不随层帧刷新而改动 = 判据 ②）")
}

/// M105 流层取证视图模型。
#[view("ui/ac/m105_stream_probe.ui")]
pub struct M105StreamProbe {
    /// 读数（`{{readout_text}}`）：**只在按钮回调里改写**，推帧腿绝不碰它——
    /// 否则「UI 每帧都脏」会把本页要证的独立性掩掉。
    pub readout_text: String,
    /// 层句柄（`#[state]`：`Arc<dyn StreamHandle>` 无 DSL 文本可对偶，也不满足绑定臂
    /// 要求的 `FromStr + Display + Clone`）。
    #[state]
    layer: Option<Arc<dyn StreamHandle>>,
    /// 已受理帧数（与层内 `seq` 对照，两者应始终相等）。
    #[state]
    pushed: u64,
    /// 帧相位（驱动滚动条位置）。
    #[state]
    phase: u32,
    /// 当前用哪一档矩形（判据 ③ 的切换位）。
    #[state]
    alt: bool,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M105StreamProbe {
    async fn on_create(&mut self) {
        debug!("[M105Probe] view created");
        self.read_out_now();
    }

    /// 「启动流层」：经呈现面拿 hub → 建层 → 登记矩形 → 立刻交一帧。
    #[callback]
    async fn start_stream(&mut self) {
        self.start_inner(true);
    }

    /// 一次性自动起层（`.ui` 里 800ms 单次 Timer）：窗口一出现就该在滚，
    /// 无人值守取证不必模拟点击。**不改写读数**——那会让首帧多标一次脏区，掩掉判据 ②。
    #[callback]
    async fn auto_start(&mut self) {
        self.start_inner(false);
    }

    /// 起层实现。`report` 决定要不要把结果写回读数文本：自动腿**不写**（写一次就多标一次
    /// UI 脏区，会把本页要证的「UI 静止」掺进水分），手动腿写（用户需要知道为什么没起来）。
    fn start_inner(&mut self, report: bool) {
        if self.layer.is_some() {
            // 已在跑：同 id 复用即可，不重复建层（`acquire_layer` 本身也是幂等的）。
            if report {
                self.read_out_now();
            }
            return;
        }
        let Some(hub) = global_api::get_instance().stream_surface() else {
            if report {
                self.readout_text =
                    "当前后端不支持流层（`stream_surface()` 返 None）。\n请用 `cargo run -p huiyu-gui-example --features wgpu -- --hy-start-view=ui/ac/m105_stream_probe` 启动。".to_string();
            }
            debug!("[M105Probe] stream unsupported by current backend");
            return;
        };
        let Some(layer) = hub.acquire_layer(LAYER_ID, false) else {
            if report {
                self.readout_text = "acquire_layer 失败（层数已达上限，或同 id 以相反的合成次序建过）".to_string();
            }
            return;
        };
        self.apply_rect(&layer);
        layer.push_frame(&synth_frame(self.phase), FRAME_W, FRAME_H);
        self.pushed += 1;
        self.phase = self.phase.wrapping_add(1);
        // 首帧同样要唤醒（自动腿不改读数 ⇒ 页面零脏，不唤醒就连第一帧也上不了屏）。
        global_api::get_instance().request_redraw_dirty();
        debug!("[M105Probe] layer acquired, seq={}", layer.seq());
        self.layer = Some(layer);
        if report {
            self.read_out_now();
        }
    }

    /// 把当前状态刷进读数（按钮回调专用；推帧腿绝不调用）。
    fn read_out_now(&mut self) {
        let mut text = readout(
            self.stage_rect(),
            self.layer.is_some(),
            self.pushed,
            self.layer.as_ref().map_or(0, |l| l.seq()),
            self.alt,
        );
        // S7：附加「输入入队→渲染开始」延迟分位数（需 HYGUI_PERF=1，且鼠标移动过）。
        // 只在按钮回调里读，推帧腿不碰——保持判据 ②「页面其余部分静止」不被破坏。
        let (n, p50, p95, p99, max) = global_api::input_latency_summary();
        if n > 0 {
            text.push_str(&format!(
                "\n[S7 延迟] 样本={n} P50={}us P95={}us P99={}us max={}us（开 HYGUI_PERF=1 采样，移动鼠标产样本）",
                p50, p95, p99, max
            ));
        }
        self.readout_text = text;
    }

    /// 「停止流层」：摘掉句柄 + 从 hub 释放（GPU 资源随 `drop_layer` 归还）。
    #[callback]
    async fn stop_stream(&mut self) {
        if let Some(hub) = global_api::get_instance().stream_surface() {
            hub.drop_layer(LAYER_ID);
        }
        let gone = self.layer.take();
        debug!("[M105Probe] layer dropped (was seq {})", gone.as_ref().map_or(0, |l| l.seq()));
        self.readout_text = readout(self.stage_rect(), false, self.pushed, 0, self.alt);
    }

    /// 「切换矩形」：只改层的显示矩形，**不交新帧**、也不碰任何绑定字段。
    /// 判据 ③：位置应当立即变化（`set_rect` 置脏 → 渲染门放行 → present 被单独唤醒）。
    #[callback]
    async fn toggle_rect(&mut self) {
        self.alt = !self.alt;
        if let Some(layer) = &self.layer {
            self.apply_rect(layer);
            // 仅矩形变化也要唤醒一次：层里的像素没动，但显示位置动了，不提交就是「按了没反应」。
            global_api::get_instance().request_redraw_dirty();
        }
        debug!("[M105Probe] rect toggled alt={}", self.alt);
    }

    /// 「复读读数」：主动刷一次文本（此时页面确实走了一次 UI 重绘，与判据 ② 互为对照）。
    #[callback]
    async fn read_out(&mut self) {
        self.read_out_now();
    }

    /// 33ms 推帧腿：已建层才交帧；未建层时是一次空判返回（不改字段 ⇒ 不标脏）。
    ///
    /// 这里是 M105·P0 交帧契约的**示范**：交帧 + 显式唤醒一次，两步缺一不可。
    /// 少了唤醒 ⇒ 层等到下一次 UI 变动才动（看着像卡死）；只唤醒不看层 ⇒ 零脏早退把 present 吃掉
    /// （渲染门已按 `PresentSurface::stream_has_pending` 放行，故本行的唤醒在页面完全静止时也有效）。
    #[callback]
    async fn on_push(&mut self) {
        let Some(layer) = self.layer.clone() else { return };
        // 矩形每次照抄：同值不置脏（`set_rect` 内部比较），故跟随布局变化而不制造无谓提交。
        self.apply_rect(&layer);
        let accepted = layer.push_frame(&synth_frame(self.phase), FRAME_W, FRAME_H);
        if accepted {
            self.pushed += 1;
            // 仅在**真受理**时唤醒：被拒绝的帧不置脏（见 stream 的 `invalid_frames_are_rejected`），
            // 此时唤醒只会换来一次空转的渲染门判定。
            global_api::get_instance().request_redraw_dirty();
        }
        self.phase = self.phase.wrapping_add(1);
        if self.pushed.is_multiple_of(30) {
            debug!("[M105Probe] pushed={} seq={}", self.pushed, layer.seq());
        }
    }

    /// 舞台 Label 的实际落位（逻辑像素）。未命中返 `None`。
    ///
    /// ⚠ 必须走 **peek**：`global_api::with_widget_by_id` 的契约是「命中即自动标脏宿主 widget」，
    /// 每帧查一次几何就等于每帧把页面画脏一次（实测日志恒 `perf|render.incr ... dirty=1/12`），
    /// 本页要证的「UI 零脏区时层仍能上屏」就会被自己的查询掩掉。`peek_widget_by_id` 只读不标脏。
    fn stage_rect(&self) -> Option<Rect> {
        global_api::peek_widget_by_id::<Label, _, _>(STAGE_ID, |w| (w.x, w.y, w.width, w.height))
    }

    /// 把当前档位换算成层矩形并登记（`alt` = 内缩 1/4，肉眼即可分辨两档）。
    fn apply_rect(&self, layer: &Arc<dyn StreamHandle>) {
        let Some((x, y, w, h)) = self.stage_rect() else { return };
        if self.alt {
            layer.set_rect(x + w * 0.25, y + h * 0.25, w * 0.5, h * 0.5);
        } else {
            layer.set_rect(x, y, w, h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{readout, synth_frame, FRAME_H, FRAME_W};
    use huiyu_gui::core::common::global_api;

    /// 判据门禁：页必须登记、根必须是 `Window`（`--hy-start-view` 硬要求）、四按钮 + 推帧腿齐备。
    #[test]
    fn m105_probe_wires_stream_layer_legs() {
        let v = global_api::create_view("ui/ac/m105_stream_probe").expect("view 'ac/m105_stream_probe' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m105_stream_probe empty content");
        assert!(
            global_api::check_ui_is_window_root("ui/ac/m105_stream_probe"),
            "根必须是 Window（start_view 覆盖要求）"
        );
        assert!(ui.contains("sp_stage"), "missing stage id sp_stage");
        assert!(ui.contains("{{readout_text}}"), "missing display binding {{readout_text}}");
        for cb in ["start_stream", "stop_stream", "toggle_rect", "read_out", "on_push", "auto_start"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 推帧腿必须是重复定时器（单次只交一帧，证不了「UI 静止时层仍在动」）
        assert!(ui.contains("repeat: true"), "frame timer must repeat");
        // 自动起层必须是单次（重复触发会不断重贴首帧、把 phase 推进的读数搅浑）
        assert!(ui.contains("repeat: false"), "auto-start timer must be one-shot");
    }

    /// 帧是预乘不透明：alpha 恒 255，且总字节数与声明尺寸严格相符。
    #[test]
    fn synth_frame_is_premultiplied_opaque() {
        let f = synth_frame(7);
        assert_eq!(f.len(), (FRAME_W * FRAME_H * 4) as usize);
        assert!(f.as_chunks::<4>().0.iter().all(|p| p[3] == 255), "alpha 必须恒 255（不透明）");
        // 预乘域里 rgb ≤ a：不透明即 rgb ≤ 255，逐像素成立（换半透明帧时这条会真起作用）。
        assert!(f.as_chunks::<4>().0.iter().all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]));
    }

    /// 负对照：白条位置必须随 phase 移动——否则「层在滚」的肉眼判据其实是静止底图在骗人。
    #[test]
    fn synth_bar_moves_with_phase() {
        let a = synth_frame(0);
        let b = synth_frame(80);
        let red = |buf: &[u8]| {
            (0..FRAME_W as usize)
                .filter(|&x| buf[(x * 4) + 2] == 255)
                .count()
        };
        // 白条宽度恒 24（只位移、不变宽），否则下面「按列比对」的判据没有意义。
        assert_eq!(red(&a), 24, "phase=0 白条应占 24 列");
        assert_eq!(red(&b), 24, "phase=80 白条应仍占 24 列");
        // 同一列在两帧里必须落在白条的相反侧：这才叫「随相位滚动」，而非两张同一底图。
        assert_eq!(a[2], 255, "phase=0 时列 0 应在白条内");
        assert_eq!(b[2], 30, "phase=80 时列 0 已滚出白条");
        assert_eq!(b[80 * 4 + 2], 255, "phase=80 时列 80 应落在白条起点");
        assert_eq!(a[80 * 4 + 2], 30, "phase=0 时列 80 应在白条之外");
    }

    /// 读数纯函数：未命中舞台必须如实写 MISS，不得静默显示上一档数值。
    #[test]
    fn readout_reports_miss_honestly() {
        let s = readout(None, true, 12, 12, false);
        assert!(s.contains("MISS"), "落位未命中须显示 MISS");
        assert!(s.contains("已启动"), "状态位应进读数");
        let s2 = readout(Some((1.0, 2.0, 640.0, 320.0)), false, 0, 0, true);
        assert!(s2.contains("w=640") && s2.contains("紧凑档"), "实得: {s2}");
    }
}
