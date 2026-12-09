//!  性能对照夹具（Roadmap  判据 1 的「同页对照」腿 +  里  的 padding 现场）。
//!
//! 一页结两件账，对应 `.ui`（`assets/ui/ac/m93_perf_probe.ui`）里的第 ①–④ 段与第 ⑤ 段：
//!
//! 1. **同页不同量级**：100 行 List 作参照，与 10000 行 List / 5000 叶 Tree / 2000 项 GridView
//!    摆在同一窗内，分五段各扫 40 帧，逐段写下「墙钟 + 结构读数」。
//!    ⚠ **改造前的基线从未采过**（`RoadmapFinished.md` 只登记了「对照页未建」）⇒ 本对照只能取
//!    「同页不同量级」这一形态：虚拟化做对了的表现是**两档帧时几乎相等、且 `walked` 与 `total`
//!    脱钩**，而不是「比改造前快多少」。缺的那一半如实登记在  的 `[ ]` 里，不在此粉饰。
//! 2. ** 多值 `padding` 现场**：示例内此前零命中 ⇒ 第 ⑤ 段补三处夹具，期望值写死在 `.ui`
//!    注释里，本页只把 `pd_*` 各件的**实际落位**读出来（判据在脚本 `verify_m93_perf.ps1`）。
//!
//! ## 口径：页面侧不另算一份期望值
//! - 结构读数一律取自 [`List::virtual_stats`] / [`Tree::virtual_stats`] / [`GridView::virtual_stats`]
//!   （新出口）。 的硬约束在**消费侧**同样生效：按 `height / item-height` 自估可视行数
//!   等于抄第二份算式，它不跟 `row-gap` / overscan / D5 代理档同步 ⇒ 本页一处都不这么写。
//! - 帧计数由顶层 [`FrameAnimation`] 驱动，节拍是 `LoadingTick`（≈33ms）**而非 vsync** ⇒ 页侧帧数
//!   只用于「采样窗内实际滚了几帧」，不得引用为真实帧率；真实帧时看 `HYGUI_PERF=1` 下脚本统计的
//!   `perf|render.incr` 分位数。
//! - 内存读数取自脚本 `Get-Process` 的 WorkingSet64：页面侧**不做任何系统调用**。
//! - **未命中一律如实 MISS**（三家任一控件没找到就写 MISS，绝不拿声明值顶替实测值）。
//!
//! ## 五段采样（`SWEEP_PHASES`，顺序即语义，不可打乱）
//! | # | 段名（ASCII，供脚本 grep） | 目标件 | 起跳 offset | 这条在量什么 |
//! |---|--------------------------|--------|-------------|--------------|
//! | 1 | `list_small` | `pp_list_small` | 0 | 100 行参照档的帧时基线 |
//! | 2 | `list_big_top` | `pp_list_big` | 0 | 与 ① 同起点、只差条数 ⇒ 行数是否进代价 |
//! | 3 | `list_big_deep` | `pp_list_big` | 200000 | 深滚段：可视区间算式在数据中段是否仍是常数级 |
//! | 4 | `tree_deep` | `pp_tree` | 90000 | 五千叶全展开 ⇒ 下钻计数是否只走可视行 |
//! | 5 | `grid_deep` | `pp_grid` | 18000 | 二维折叠档的单元遍历上界 |
//!
//! 三家都关了渐进与惯性 ⇒ `scroll_by` 即时落位，每帧 offset 完全由本表决定，读数里不掺动画余量。
//!
//! 进入方式：`--hy-start-view=ui/ac/m93_perf_probe`（框架保留位）首帧直落，不进启动中心
//! ⇒ 不动任何既有人工验收页的结构与脚本写死坐标。纯格式化与建模型逻辑拆成自由函数以便无头单测。

use std::sync::OnceLock;

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::core::component::virtual_view::VirtualStats;
use huiyu_gui::core::component::widget::button::Button;
use huiyu_gui::core::component::widget::frame_animation::FrameAnimation;
use huiyu_gui::core::component::widget::grid_view::GridView;
use huiyu_gui::core::component::widget::label::Label;
use huiyu_gui::core::component::widget::layout::Layout;
use huiyu_gui::core::component::widget::list::List;
use huiyu_gui::core::component::widget::scrollview::ScrollView;
use huiyu_gui::core::component::widget::tree::Tree;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

use super::all_components::{AcListItem, AcTreeData};

/// ① 段参照档的行数（与 ② 段只差条数，其余几何/模板逐字相同）。
const SMALL_ROWS: usize = 100;
/// ②③ 段 List 的行数（Roadmap  判据 1 原文的「万行」）。
const MANY_ROWS: usize = 10_000;
/// ④ 段 Tree 的根数（× [`TREE_LEAVES`] = 5000 叶，加上根本身共 5050 可见行）。
const TREE_ROOTS: usize = 50;
/// ④ 段 Tree 每根的叶子数。
const TREE_LEAVES: usize = 100;
/// ⑤ 段 GridView 的单元数（Roadmap  原文的「2000 项」）。
const GRID_CELLS: usize = 2_000;

/// 每段采样的帧数：40 帧 × ≈33ms ≈ 1.3s，够脚本把 `HYGUI_PERF` 的分位数算稳，
/// 又短到五段连跑不到 10s（人手工点一次也等得起）。
const SWEEP_FRAMES: usize = 40;
/// 每帧推进的像素量（`scroll_by` 的 delta 取负 ⇒ 向下滚）。
///
/// 取 32px 是刻意的：它小于 ①② 两档的行步进 40px ⇒ 每帧的可视区间**大概率**只平移 0 或 1 行，
/// 读数不会因单帧跨多行而掺进「同时进出多行」的重建成本；而 40 帧 × 32 = 1280px 又足以让
/// 100 行参照档（内容 4000px）**全程不撞边界** —— 一旦钳到 `max_offset`，后续帧 offset 不再变、
/// 脏集合空 ⇒ 渲染被跳过，参照档会读出假快。
const SWEEP_STEP: f32 = 32.0;
/// ③④⑤ 三段的起跳 offset（px）：按各家内容总高取中段，均已在 `.ui` 注释里核对过不越界
/// （List 内容 400000、Tree 5050×28=141400、Grid 500 逻辑行×52=26000）。
/// 越界由 `restore_scroll_offset` 自行钳制，钳后的**实际** offset 由 `virtual_stats().offset` 回读，
/// 日志与读数写的都是回读值而非这里的字面值。
const DEEP_OFFSETS: [f32; 3] = [200_000.0, 90_000.0, 18_000.0];

/// 五段的目标件 DSL id（顺序与 [`SWEEP_FRAMES`] 的采样窗一一对应）。
const PHASE_IDS: [&str; 5] = ["pp_list_small", "pp_list_big", "pp_list_big", "pp_tree", "pp_grid"];
/// 五段的 ASCII 段名：日志前缀与脚本 grep 都靠它，**不得含中文**（PS 5.1 按 GBK 解码 .ps1）。
const PHASE_NAMES: [&str; 5] = ["list_small", "list_big_top", "list_big_deep", "tree_deep", "grid_deep"];

/// 一个控件的实际落位读数。
type Rect = (f32, f32, f32, f32);

/// 段号 → 目标件类型：①②③ 三段都是 List（③ 只是把 `pp_list_big` 起跳到深段），④ Tree、⑤ GridView。
/// 这张表是本文件唯一允许出现「按段号挑组件类型」的地方，改 `PHASE_IDS` 必须同步改它。
type WidgetKind = &'static str;
const PHASE_KINDS: [WidgetKind; 5] = ["list", "list", "list", "tree", "grid"];

/// 按段号对目标件施加一次滚动（正值 delta = 向上滚，故向下滚要传负）。
/// 返回是否命中该件——未命中时调用方如实记账，绝不静默跳过（静默会让「五段全绿」的读数失真）。
fn scroll_phase_widget(phase: usize, delta: f32) -> bool {
    let id = PHASE_IDS[phase];
    match PHASE_KINDS[phase] {
        "list" => global_api::with_widget_by_id::<List, _>(id, |w| w.scroll_by(delta)),
        "tree" => global_api::with_widget_by_id::<Tree, _>(id, |w| w.scroll_by(delta)),
        "grid" => global_api::with_widget_by_id::<GridView, _>(id, |w| w.scroll_by(delta)),
        _ => false,
    }
}

/// 按段号把目标件瞬时定位到 `offset`（`restore_scroll_offset` 自带钳制并复位动画）。
fn jump_phase_widget(phase: usize, offset: f32) -> bool {
    let id = PHASE_IDS[phase];
    match PHASE_KINDS[phase] {
        "list" => global_api::with_widget_by_id::<List, _>(id, |w| w.restore_scroll_offset(offset)),
        "tree" => global_api::with_widget_by_id::<Tree, _>(id, |w| w.restore_scroll_offset(offset)),
        "grid" => global_api::with_widget_by_id::<GridView, _>(id, |w| w.restore_scroll_offset(offset)),
        _ => false,
    }
}

/// 读一个控件的虚拟化结构读数（三家同口径的只读出口）。`None` = 未命中该 id 或类型不符。
fn stats_of(phase: usize) -> Option<VirtualStats> {
    let id = PHASE_IDS[phase];
    let mut out = None;
    let hit = match PHASE_KINDS[phase] {
        "list" => global_api::with_widget_by_id::<List, _>(id, |w| out = Some(w.virtual_stats())),
        "tree" => global_api::with_widget_by_id::<Tree, _>(id, |w| out = Some(w.virtual_stats())),
        "grid" => global_api::with_widget_by_id::<GridView, _>(id, |w| out = Some(w.virtual_stats())),
        _ => false,
    };
    // 未命中时闭包根本没跑，`out` 也仍是 None；这里再判一次是把「类型不符」与「没读到」并成一件事
    if hit { out } else { None }
}

/// 读一个 `Label` 的实际落位（未命中返 `None`）。
fn label_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Label, _>(id, |w| r = Some((w.x, w.y, w.width, w.height)));
    r
}

/// 读一个布局容器（`HLayout` / `GridLayout`）的实际落位（未命中返 `None`）。
///
/// 布局容器是**真 Widget**：`create_widget` 的 `VLayout`/`HLayout`/`BoxLayout`/`GridLayout`/
/// `FrameLayout`/`StackLayout` 六臂各建一个 [`Layout`] 并随 `id:` 进注册表（根因
/// 复核已把「容器不进主表」这句原始登记推翻——真失效对象是「宿主**内部**的件」，而那条已由
/// `inner_dsl_entries` 的穿透口修好）。故 `pd_*_box` 优先作为 padding 推进量的**分母**：
/// `child.x - box.x` 恰等于生效的 padding-left，不必再扣宿主边框。
fn layout_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Layout, _>(id, |w| r = Some((w.x, w.y, w.width, w.height)));
    r
}

/// 读一个 `ScrollView` 宿主的实际落位（未命中返 `None`）。
///
/// 它是 `layout_rect` 未命中时的**回退分母**：三处夹具的 `border-width` 同为 1px，宿主矩形与
/// 内容原点之间的这段常量差在跨夹具做差时自然抵消，于是 `dx` 的档间差仍等于 padding 的档间差
/// —— 正是  要的判据（改造前三档全等 = 纹丝不动）。读数里以 `ref=` 标明用的是哪一个。
fn scrollview_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<ScrollView, _>(id, |w| r = Some((w.x, w.y, w.width, w.height)));
    r
}

/// 结构读数行（纯函数）：`None` 如实显示 MISS，绝不拿 `.ui` 里的声明值顶替。
fn stats_line(name: &str, s: Option<VirtualStats>) -> String {
    match s {
        Some(v) => format!(
            "{name}: total={t} walked={w} first={f} offset={o:.0}/{m:.0} extent={e:.0} ratio={r:.4}",
            t = v.total,
            w = v.walked,
            f = v.first,
            o = v.offset,
            m = v.max_offset,
            e = v.extent,
            r = v.walk_ratio(),
        ),
        None => format!("{name}: MISS（未命中该控件）"),
    }
}

/// 落位读数行（纯函数）：`None` 如实显示 MISS。
fn rect_line(id: &str, r: Option<Rect>) -> String {
    match r {
        Some((x, y, w, h)) => format!("{id}: x={x} y={y} w={w} h={h}"),
        None => format!("{id}: MISS（未命中该控件）"),
    }
}

/// padding 推进量行（纯函数）：内容件相对**分母**（夹具容器，或回退到的宿主 ScrollView）的实测位移。
///
/// 这是**实测差值**而非期望值（期望值只写在 `.ui` 的注释里，由脚本对账），所以它不违反
/// 「页面侧不另算一份期望值」的口径。`ref=` 写明分母是哪一个件——`ref=pd_h_box` 时 `dx` 直接等于
/// 生效的 padding-left，`ref=pd_sv_h` 时还含一段恒定的宿主边框量。字样保持 ASCII 以便 PS 5.1 grep；
/// 任一侧没读到就落 `MISS`，绝不拿声明值顶替。
fn pad_delta_line(id: &str, referent: &str, host: Option<Rect>, child: Option<Rect>) -> String {
    match (host, child) {
        (Some((hx, hy, _, _)), Some((cx, cy, cw, ch))) => {
            format!("{id}: dx={} dy={} w={cw} h={ch} ref={referent}", cx - hx, cy - hy)
        }
        _ => format!("{id}: dx=MISS dy=MISS ref={referent}（分母或内容件未命中）"),
    }
}

/// 单段采样结论行（纯函数）：帧数与墙钟并列，`avg` 含回调自身开销 ⇒ 口径写在行内。
fn phase_line(name: &str, frames: usize, wall_ms: usize, stats: Option<VirtualStats>) -> String {
    let avg = if frames == 0 { 0.0 } else { wall_ms as f64 / frames as f64 };
    let walked = stats.map_or(-1isize, |v| v.walked as isize);
    let first = stats.map_or(-1isize, |v| v.first as isize);
    format!("{name}: frames={frames} wall={wall_ms}ms avg={avg:.2}ms/frame walked={walked} first={first}")
}

/// 读数文本的分节（纯函数）：没跑过采样时**不出现**「采样窗」标题，否则截图里像跑过了。
///
/// `since_ms` 是「首帧至今」的墙钟：页侧节拍 = `frames / since`，但它顶多是 LoadingTick 的
/// ≈30 帧/s（`tick_loading_widgets` 的驱动节拍），**不是 vsync 帧率** ⇒ 这句话必须随行写出口径，
/// 否则这条读数会被当成帧率引用（真实帧时看脚本统计的 `perf|render.incr`）。
fn build_readout(model_head: &str, frames: usize, since_ms: usize, stats: &[String], phases: &[String], pads: &[String]) -> String {
    let cadence = if since_ms == 0 { 0.0 } else { frames as f64 * 1000.0 / since_ms as f64 };
    let mut out = String::new();
    out.push_str(model_head);
    out.push_str(&format!(
        "\n帧计数 frames={frames} since={since_ms}ms ⇒ 页侧节拍≈{cadence:.1} 帧/s（LoadingTick 上限≈30，非 vsync）\n"
    ));
    out.push_str("— 结构读数（virtual_stats）—\n");
    for l in stats {
        out.push_str(l);
        out.push('\n');
    }
    if !phases.is_empty() {
        out.push_str("— 采样窗（页侧墙钟，含回调开销）—\n");
        for l in phases {
            out.push_str(l);
            out.push('\n');
        }
    }
    if !pads.is_empty() {
        out.push_str("— H51 padding 夹具落位 —\n");
        for l in pads {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

/// 100 / 10000 行 List 与 2000 项 GridView 的模型（一次建好，之后不再改写 ⇒ 不会被回灌重推）。
fn build_rows(n: usize) -> Vec<AcListItem> {
    (0..n).map(|i| AcListItem::new(&format!("行 {i}"))).collect()
}

/// 50 根 × 100 叶 = 5000 叶的树模型。
///
/// `#[key]` 刻意分成两段区间（叶占 `1..=roots*leaves`、根占其后）：根与叶**共用一棵树**，
/// 撞号会让 Tree 的选中/勾选态在根与叶之间串行——无头门禁 `model_sizes_match_the_roadmap_numbers`
/// 正是为钉住这一点而存在（第一版把根写成 `0..roots`，与 `R0-L0` 的叶号正面撞上）。
fn build_tree(roots: usize, leaves: usize) -> Vec<AcTreeData> {
    let leaf_span = roots * leaves;
    (0..roots)
        .map(|r| {
            let kids = (0..leaves)
                .map(|c| AcTreeData::new((r * leaves + c + 1) as u64, &format!("R{r}-L{c}")))
                .collect();
            AcTreeData::new((leaf_span + r + 1) as u64, &format!("根 {r}")).with_children(kids)
        })
        .collect()
}

/// 对照夹具视图模型。
///
/// 绑定字段只有五个：四个 `Vec<…>` 数据档 + 一个 `String` 读数（`Vec<T>` 由 `#[view]` 宏特殊放行，
/// 非 `Vec` 叶子字段才要求 `Clone + Display + FromStr`）。采样用的时刻与计数一律走 `#[state]`
/// （标了它即被全部绑定臂跳过，于是 `OnceLock<Instant>` / `Option<Instant>` 也能留在实例上）。
#[view("ui/ac/m93_perf_probe.ui")]
pub struct M93PerfProbe {
    /// 读数区文本（`{{perf_text}}`）。
    pub perf_text: String,
    /// ① 段参照档模型（100 行）。
    pub small_rows: Vec<AcListItem>,
    /// ②③ 段万行模型（10000 行）。
    pub many_rows: Vec<AcListItem>,
    /// ④ 段树模型（50 根 × 100 叶）。
    pub tree_rows: Vec<AcTreeData>,
    /// ⑤ 段网格模型（2000 项）。
    pub grid_rows: Vec<AcListItem>,

    /// 帧计数的基准时刻（首帧惰性建立，不把启动耗时算进第一段）。
    #[state]
    pub frame_base: OnceLock<Instant>,
    /// 建件以来的**帧计数**（`#[state]`：每帧写它不会标脏任何绑定字段，采样窗内零额外重绘）。
    #[state]
    pub frames: usize,
    /// 当前采样段（0..=`PHASE_NAMES.len()`；等于长度 = 五段已跑完）。
    #[state]
    pub sweep_phase: usize,
    /// 当前段剩余帧数（0 = 未在采样）。
    #[state]
    pub sweep_left: usize,
    /// 当前段的起钟时刻（`on_tick` 首帧惰性建立，段结束时折算成墙钟）。
    #[state]
    pub phase_start: Option<Instant>,
    /// 已结束段的结论行（收尾时一次性折进 `perf_text`，中途不写绑定字段）。
    #[state]
    pub phase_lines: Vec<String>,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M93PerfProbe {
    async fn on_create(&mut self) {
        debug!("[M93Perf] view created");
        self.small_rows = build_rows(SMALL_ROWS);
        self.many_rows = build_rows(MANY_ROWS);
        self.tree_rows = build_tree(TREE_ROOTS, TREE_LEAVES);
        self.grid_rows = build_rows(GRID_CELLS);
        debug!(
            "[M93Perf] model rows_small={SMALL_ROWS} rows_big={MANY_ROWS} tree={}x{} grid={GRID_CELLS}",
            TREE_ROOTS, TREE_LEAVES
        );
        self.refresh();
    }

    /// 单次定时触发（`.ui` 里 `interval: 900 repeat: false`）：先 dump 三个按钮的落位
    /// （外部脚本定点点击的唯一坐标入口，脚本 ASCII-only 认不得中文文案），再读一次全部读数。
    #[callback]
    async fn on_dump(&mut self) {
        self.dump_buttons();
        self.refresh();
    }

    /// 「复读结构读数」：重跑一遍读数（采样跑完后用它把最终数字留在截图里）。
    #[callback]
    async fn on_read(&mut self) {
        self.refresh();
    }

    /// 「复位滚动位置」：四件都回到 offset 0（`restore_scroll_offset` 同时复位动画，语义是瞬时落位）。
    #[callback]
    async fn reset_offsets(&mut self) {
        for i in 0..PHASE_IDS.len() {
            if i > 1 && PHASE_IDS[i] == PHASE_IDS[i - 1] {
                continue; // ②③ 同件，不重复复位
            }
            let hit = jump_phase_widget(i, 0.0);
            debug!("[M93Perf] reset id={} hit={hit}", PHASE_IDS[i]);
        }
        self.refresh();
    }

    /// 「开始五段滚动采样」：把顶层 `FrameAnimation` 的驱动器点起来并进入第 1 段。
    ///
    /// 已在采样中则**直接忽略**（重入会把段计数打乱，读数就不再是「每段 40 帧」那个口径）。
    #[callback]
    async fn start_sweep(&mut self) {
        if self.sweep_phase > 0 || self.sweep_left > 0 {
            debug!("[M93Perf] sweep already running, phase={} left={}", self.sweep_phase, self.sweep_left);
            return;
        }
        self.phase_lines.clear();
        self.sweep_phase = 0;
        self.sweep_left = SWEEP_FRAMES;
        self.phase_start = None;
        // 驱动器是建件时 `running: false` 的 FrameAnimation：registry 登记 anim_widget_ids 时
        // 刻意无视 running（否则后置启动的驱动器永不 tick），故这里 start() 之后每帧就有 on_tick。
        let hit = global_api::with_widget_by_id::<FrameAnimation, _>("pp_tick", |f| f.start());
        debug!("[M93Perf] sweep begin frames_per_phase={SWEEP_FRAMES} step={SWEEP_STEP} fa_hit={hit}");
        if !hit {
            self.perf_text = "MISS：未命中 pp_tick（FrameAnimation 未建件 ⇒ 采样无法驱动）".to_string();
            self.sweep_left = 0;
        }
    }

    /// 帧心跳：采样窗内对当段目标件施加一次滚动；空闲时**只做帧计数**，一个绑定字段都不写
    /// （写了就会标脏、把被测量的渲染代价改成自己的代价）。
    #[callback]
    async fn on_tick(&mut self) {
        self.frame_base.get_or_init(Instant::now);
        self.frames += 1;
        if self.sweep_left == 0 {
            return;
        }
        let phase = self.sweep_phase;
        if phase >= PHASE_NAMES.len() {
            self.finish_sweep();
            return;
        }
        self.phase_start.get_or_insert_with(Instant::now);

        // 段首锚点：脚本按 phaseBegin/phaseEnd 把 `perf|render.incr` 切成五段做分位数，
        // 所以这两行必须**逐字 ASCII**且成对出现（缺一条即该段的帧时统计无边界可依）。
        if self.sweep_left == SWEEP_FRAMES {
            debug!("[M93Perf] phaseBegin name={} target={}", PHASE_NAMES[phase], PHASE_IDS[phase]);
        }

        // 每段开跑的第一帧：深滚档先瞬时落位到起跳 offset（`DEEP_OFFSETS` 只用于 ③④⑤ 三段，
        // 段号 2/3/4 → 下标 phase-2），随后 40 帧都只叠加 SWEEP_STEP。
        if self.sweep_left == SWEEP_FRAMES && phase >= 2 {
            let hit = jump_phase_widget(phase, DEEP_OFFSETS[phase - 2]);
            debug!("[M93Perf] jump phase={} to={} hit={hit}", PHASE_NAMES[phase], DEEP_OFFSETS[phase - 2]);
        }
        let hit = scroll_phase_widget(phase, -SWEEP_STEP);
        if !hit {
            // 未命中 = 本段测了个空：把这一事实写进结论行（walked 会是 -1），不假装跑完。
            debug!("[M93Perf] scroll MISS phase={}", PHASE_NAMES[phase]);
        }
        self.sweep_left -= 1;
        if self.sweep_left == 0 {
            self.close_phase();
        }
    }

    /// 收一段：算墙钟、取结构读数、写日志，并把段号推进到下一段（下一段首帧再自行起钟）。
    fn close_phase(&mut self) {
        let phase = self.sweep_phase;
        let wall_ms = self
            .phase_start
            .map(|t| t.elapsed().as_millis() as usize)
            .unwrap_or(0);
        let stats = stats_of(phase);
        let line = phase_line(PHASE_NAMES[phase], SWEEP_FRAMES, wall_ms, stats);
        debug!("[M93Perf] phaseEnd {line}");
        debug!("[M93Perf] stats {}", stats_line(PHASE_NAMES[phase], stats));
        self.phase_lines.push(line);
        self.phase_start = None;
        if phase + 1 >= PHASE_NAMES.len() {
            // 末段结束：留 phase = len 作为「跑完但不在跑」的标记，由 finish_sweep 收尾并清零。
            self.sweep_phase = PHASE_NAMES.len();
            self.finish_sweep();
        } else {
            self.sweep_phase = phase + 1;
            self.sweep_left = SWEEP_FRAMES;
        }
    }

    /// 五段跑完：关掉帧驱动器（不留在每帧空转），把结论折进读数并复读一次结构读数。
    fn finish_sweep(&mut self) {
        global_api::with_widget_by_id::<FrameAnimation, _>("pp_tick", |f| f.stop());
        self.sweep_phase = 0;
        self.sweep_left = 0;
        debug!("[M93Perf] sweep end phases={}", self.phase_lines.len());
        self.refresh();
    }

    /// 复读三家结构读数 + ⑤ 段 padding 落位，折成 `{{perf_text}}`。
    fn refresh(&mut self) {
        let mut stats = Vec::new();
        for (i, id) in PHASE_IDS.iter().enumerate() {
            // ②③ 同件（pp_list_big）：只读一次，避免同一件在计数里出现两遍。
            if i > 1 && PHASE_IDS[i - 1] == *id {
                continue;
            }
            let s = stats_of(i);
            let line = stats_line(id, s);
            debug!("[M93Perf] stats {line}");
            stats.push(line);
        }

        let mut pads = Vec::new();
        for (box_id, host_id, children) in [
            ("pd_h_box", "pd_sv_h", ["pd_h_a", "pd_h_b"]),
            ("pd_g_box", "pd_sv_g", ["pd_g_a", "pd_g_b"]),
            ("pd_s_box", "pd_sv_s", ["pd_s_a", "pd_s_b"]),
        ] {
            let bl = layout_rect(box_id);
            let hl = scrollview_rect(host_id);
            debug!("[M93Perf] pad {}", rect_line(box_id, bl));
            debug!("[M93Perf] pad {}", rect_line(host_id, hl));
            // 分母优先取夹具容器（`Layout` 是真 Widget，`child.x - box.x` 即生效的 padding-left）；
            // 容器寻址失败才回退宿主 ScrollView 矩形，此时 `ref=` 会换成宿主 id 如实标明。
            let (referent, denom) = match bl {
                Some(r) => (box_id, Some(r)),
                None => (host_id, hl),
            };
            for cid in children {
                let child = label_rect(cid);
                debug!("[M93Perf] pad {}", rect_line(cid, child));
                let line = pad_delta_line(cid, referent, denom, child);
                debug!("[M93Perf] padDelta {line}");
                pads.push(line);
            }
        }

        let head = format!(
            "性能对照夹具 · 模型 {SMALL_ROWS}/{MANY_ROWS} 行 · {TREE_ROOTS}×{TREE_LEAVES} 叶 Tree · {GRID_CELLS} 项 Grid"
        );
        let since_ms = self.frame_base.get().map(|t| t.elapsed().as_millis() as usize).unwrap_or(0);
        self.perf_text = build_readout(&head, self.frames, since_ms, &stats, &self.phase_lines, &pads);
        debug!("[M93Perf] readout refreshed ({} stat lines, {} pad lines, frames={})", stats.len(), pads.len(), self.frames);
    }

    /// dump 三个按钮的落位：脚本靠这三行决定点击坐标。
    ///
    /// 必须按 `Button` 而非 `Label` 寻址——`with_widget_by_id` 的泛型参数就是 downcast 的目标类型，
    /// 类型不符时闭包根本不执行（返回 `false`），脚本会拿不到任何坐标入口。
    fn dump_buttons(&mut self) {
        for id in ["pp_list_small", "pp_list_big"] {
            global_api::with_widget_by_id::<List, _>(id, |w| debug!("[M93Perf] view id={id} x={} y={} w={} h={}", w.x, w.y, w.width, w.height));
        }
        global_api::with_widget_by_id::<Tree, _>("pp_tree", |w| debug!("[M93Perf] view id=pp_tree x={} y={} w={} h={}", w.x, w.y, w.width, w.height));
        global_api::with_widget_by_id::<GridView, _>("pp_grid", |w| debug!("[M93Perf] view id=pp_grid x={} y={} w={} h={}", w.x, w.y, w.width, w.height));

        for id in ["pp_sweep", "pp_reset", "pp_read"] {
            let mut got = None;
            let hit = global_api::with_widget_by_id::<Button, _>(id, |b| {
                got = Some((b.x, b.y, b.width, b.height));
            });
            match (hit, got) {
                (true, Some((x, y, w, h))) => debug!("[M93Perf] btn id={id} x={x} y={y} w={w} h={h}"),
                _ => debug!("[M93Perf] btn id={id} MISS"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_readout, build_rows, build_tree, pad_delta_line, phase_line, rect_line, stats_line, DEEP_OFFSETS, PHASE_IDS, PHASE_NAMES, SWEEP_FRAMES};
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::core::component::widget::list::List;

    /// 门禁：五段判据必须真的写进 `.ui`，且本页根为 `Window`（`--hy-start-view` 硬要求）。
    #[test]
    fn m93_perf_probe_wires_all_legs() {
        let v = global_api::create_view("ui/ac/m93_perf_probe").expect("view 'ac/m93_perf_probe' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m93_perf_probe empty content");
        assert!(global_api::check_ui_is_window_root("ui/ac/m93_perf_probe"), "根必须是 Window（start_view 覆盖要求）");

        // ①② 量级对照：两档必须只差条数，故两边的模板行高与几何都要逐字对齐
        assert!(ui.contains("id: pp_list_small"), "missing reference list pp_list_small");
        assert!(ui.contains("id: pp_list_big"), "missing 10k list pp_list_big");
        assert_eq!(ui.matches("height: 40px width: match_parent").count(), 2, "①② 两档必须共用同一模板行高");

        // 三家 + 读数 + 驱动器 + 单次 dump 的接线位
        for id in [
            "pp_list_small",
            "pp_list_big",
            "pp_tree",
            "pp_grid",
            "pp_out",
            "pp_tick",
            "pp_dump",
            "pp_sweep",
            "pp_reset",
            "pp_read",
        ] {
            assert!(ui.contains(id), "missing probe id {id}");
        }
        for h in ["on_dump", "on_read", "start_sweep", "reset_offsets", "on_tick"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        // 即时落位档：三家都关渐进/惯性，否则帧时读数里掺着动画追及的余量
        assert_eq!(ui.matches("scroll-easing: \"off\"").count(), 4, "List×2 + Tree + Grid 各一条");
        assert_eq!(ui.matches("scroll-inertia: \"off\"").count(), 4, "与 scroll-easing 成对");
        // 真实布局金标：固定高度兄弟不可把 Grid 的权重空间挤成零。
        use huiyu_gui::huiyu_gui_ui::tree::{tokenizer::{parse_layout, AttrValue, Component}, locate::{locate_start_windows, LayoutResult}};
        fn rect<'a>(components: &'a [Component], layouts: &'a [LayoutResult], id: &str) -> Option<&'a LayoutResult> {
            for (c, l) in components.iter().zip(layouts) {
                if matches!(c.attributes.get("id"), Some(AttrValue::String(s)) if s == id) { return Some(l); }
                if let Some(r) = rect(&c.children, &l.children, id) { return Some(r); }
            }
            None
        }
        let tree = parse_layout(ui);
        let windows = locate_start_windows(&tree);
        let window = &windows.windows[0];
        for id in ["pp_list_small", "pp_list_big", "pp_tree", "pp_grid"] {
            let l = rect(&window.components, &window.layouts, id).unwrap();
            assert!(l.width > 8.0 && l.height > 8.0, "sampling region {id} is not visible: {l:?}");
        }
        // 帧驱动器必须建件即停（空闲不产生重绘），自动 dump 必须是单次定时器
        assert!(ui.contains("FrameAnimation { id: pp_tick running: false @triggered: \"on_tick\" }"), "frame driver must start stopped");
        assert!(ui.contains("repeat: false"), "auto-dump timer must be one-shot");
        assert!(ui.contains("{{perf_text}}"), "missing display binding {{perf_text}}");

        // ⑤ ：三种写法各就各位（四值 / 二值 / 单边压简写），且都落在 ScrollView 之内
        assert!(ui.contains("padding: 24px 12px 12px 12px"), "missing four-value padding fixture");
        assert!(ui.contains("padding: 10px 20px"), "missing two-value grid padding fixture");
        assert!(ui.contains("padding: 40px 5px") && ui.contains("padding-left: 1px"), "missing side-beats-shorthand fixture");
        for id in ["pd_sv_h", "pd_h_box", "pd_h_a", "pd_sv_g", "pd_g_box", "pd_g_a", "pd_sv_s", "pd_s_box", "pd_s_a"] {
            assert!(ui.contains(id), "missing padding fixture id {id}");
        }
        // tag 必须与页面侧 `with_widget_by_id::<T,_>` 的 `T` 逐字对上：泛型参数就是 downcast 目标，
        // 写成别的 tag 会静默 MISS（无头门禁跑得过、真机一条读数都拿不到）。
        assert_eq!(ui.matches("Button { id: pp_").count(), 3, "三枚采样入口必须是 Button");
        assert_eq!(ui.matches("Label { id: pd_").count(), 6, "padding 夹具的内容件必须是 Label");
        assert_eq!(ui.matches("id: pd_sv_").count(), 3, "三处 padding 宿主必须是 ScrollView");
    }

    /// 模型规模必须与 Roadmap 原文逐字对上（万行 / 五千叶 / 2000 项），否则「对照」二字名不副实。
    #[test]
    fn model_sizes_match_the_roadmap_numbers() {
        assert_eq!(build_rows(100).len(), 100);
        assert_eq!(build_rows(10_000).len(), 10_000);
        assert_eq!(build_rows(0).len(), 0, "空档不得兜底出行");
        let tree = build_tree(50, 100);
        assert_eq!(tree.len(), 50, "根数");
        assert!(tree.iter().all(|r| r.children.len() == 100), "每根 100 叶");
        let leaves: usize = tree.iter().map(|r| r.children.len()).sum();
        assert_eq!(leaves, 5_000, "叶总数 = Roadmap 原文的「5000 叶」");
        // key 全局唯一：`#[key]` 撞号会让 Tree 的选中/勾选态串行，读数也就不可信
        let mut keys: Vec<u64> = tree.iter().map(|r| r.id).chain(tree.iter().flat_map(|r| r.children.iter().map(|c| c.id))).collect();
        keys.sort_unstable();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "节点 #[key] 必须全局唯一（含根）");
    }

    /// 段名表、目标件表、类型表三张表必须等长且全 ASCII（脚本要 grep 段名，PS 5.1 读不了
    /// `.ps1` 里的中文），起跳表则按「前两段不深滚」比它们少两项。
    #[test]
    fn phase_tables_are_aligned_and_ascii() {
        use super::PHASE_KINDS;
        assert_eq!(PHASE_IDS.len(), PHASE_NAMES.len());
        assert_eq!(PHASE_KINDS.len(), PHASE_NAMES.len());
        assert_eq!(PHASE_NAMES.len(), DEEP_OFFSETS.len() + 2, "前两段不深滚 ⇒ 起跳表比段表少两项");
        for n in PHASE_NAMES {
            assert!(n.is_ascii() && !n.is_empty(), "段名必须 ASCII 且非空，实得 {n:?}");
        }
        // 类型表必须与件表逐位相容：pp_list_* → list、pp_tree → tree、pp_grid → grid
        for (id, kind) in PHASE_IDS.iter().zip(PHASE_KINDS.iter()) {
            let want = if id.starts_with("pp_list") { "list" } else if *id == "pp_tree" { "tree" } else { "grid" };
            assert_eq!(*kind, want, "段目标 {id} 的类型口径不符");
        }
        // ③ 段与 ② 段同件不同起点（「同页同件不同深度」这条对照的全部根据）
        assert_eq!(PHASE_IDS[1], PHASE_IDS[2], "②③ 段必须是同一个万行 List");
        assert_eq!(SWEEP_FRAMES, 40);
    }

    /// 页侧消费路径的金标：同一几何下 100 行与 10000 行的**遍历上界同阶**，
    /// 而 `total` 差一百倍 ⇒ 「同页不同量级」这条对照的可断言部分在无头侧先钉住。
    ///
    /// 这里刻意走 `virtual_stats()` 而不是自己按 `height / item-height` 估： 硬约束在消费侧
    /// 同样生效，本页若开了第二套算式的头，桌面腿读数就没有资格引用「只走可视行」这句话。
    #[test]
    fn page_side_consumption_keeps_walk_invariant_across_magnitudes() {
        let mut small = List::new(0.0, 0.0, 300.0, 170.0);
        small.item_height = 40.0;
        small.set_item_count(100);
        let mut big = List::new(0.0, 0.0, 300.0, 170.0);
        big.item_height = 40.0;
        big.set_item_count(10_000);

        let s = small.virtual_stats();
        let b = big.virtual_stats();
        assert_eq!((s.total, b.total), (100, 10_000), "两档只差条数");
        assert_eq!(s.walked, b.walked, "同几何同起点 ⇒ 本帧遍历行数与条数无关");
        assert_eq!(s.first, b.first);
        assert!(b.walk_ratio() < 0.001, "万行档的遍历率应远小于千分之一，实得 {}", b.walk_ratio());
        // 深滚档：起跳后两档都必须仍只走常数级行，且第一行下标随 offset 平移
        big.restore_scroll_offset(DEEP_OFFSETS[0]);
        let deep = big.virtual_stats();
        assert!(deep.first > 4_000, "起跳 200000px / 行步进 40px ⇒ 应落在第 5000 行附近，实得 {}", deep.first);
        // 深滚段可以比顶段**多走一行**：区间起点落在行内非整倍处时，顶缘那半行也要占一个槽位
        // （core 侧同款现象见 `list.rs` 的 `ten_thousand_rows_only_walk_the_visible_range`，
        // 顶段 (0,9) 与深段 (99,109) 就是 9/10 之别）。要钉的是「仍是常数级」，不是逐帧等量。
        assert!(deep.walked <= s.walked + 1, "深滚段遍历行数至多多出一行（分数对齐），实得 顶={} 深={}", s.walked, deep.walked);
        assert!(deep.walked <= 8, "视口 170px / 行步进 40px ⇒ 常数级上界 8 行，实得 {}", deep.walked);
        assert!(deep.walked * 200 < b.total, "万行档每帧只走千分之几的行，实得 walked={}", deep.walked);
        assert!(deep.offset < deep.extent, "offset 必须落在内容总高之内（越界由 restore 钳制）");
    }

    /// 读数口径：未命中必须如实 MISS / -1，不得用声明值顶替实测值。
    #[test]
    fn readout_reports_miss_honestly() {
        assert!(stats_line("pp_list_big", None).contains("MISS"));
        assert!(rect_line("pd_h_a", None).contains("MISS"));
        assert!(pad_delta_line("pd_h_a", "pd_h_box", None, Some((0.0, 0.0, 60.0, 26.0))).contains("dx=MISS"));
        assert!(pad_delta_line("pd_h_a", "pd_sv_h", Some((0.0, 0.0, 60.0, 26.0)), None).contains("dx=MISS"));
        // 两侧都命中才出实测差值，且 `ref=` 必须写明分母（脚本按它决定要不要再扣一段边框常量）
        assert_eq!(
            pad_delta_line("pd_h_a", "pd_h_box", Some((10.0, 20.0, 300.0, 100.0)), Some((23.0, 21.0, 60.0, 26.0))),
            "pd_h_a: dx=13 dy=1 w=60 h=26 ref=pd_h_box"
        );
        assert!(pad_delta_line("pd_s_a", "pd_sv_s", Some((10.0, 20.0, 300.0, 100.0)), Some((11.0, 20.0, 60.0, 26.0)))
            .contains("ref=pd_sv_s"));
        // walked = -1 是「这一帧根本没命中目标件」的哨兵值，与「走了 0 行」必须可区分
        let line = phase_line("tree_deep", 40, 1333, None);
        assert!(line.contains("walked=-1") && line.contains("first=-1"), "未命中要落哨兵值，实得 {line}");
        assert!(line.contains("avg=33.33ms"), "均帧耗时随行算出，实得 {line}");
    }

    /// 读数文本的分节：没跑过采样时不得凭空出现「采样窗」标题（否则截图里像跑过了）。
    #[test]
    fn readout_omits_empty_sections() {
        let stats = vec!["pp_tree: MISS（未命中该控件）".to_string()];
        let text = build_readout("head", 0, 0, &stats, &[], &[]);
        assert!(text.contains("head"), "抬头恒在");
        assert!(text.contains("frames=0"), "帧计数行恒在");
        assert!(text.contains("非 vsync"), "节拍口径必须随行写出，否则这条会被当帧率引用");
        assert!(text.contains("pp_tree"), "结构节恒在");
        assert!(!text.contains("采样窗"), "未采样时不得出现采样节");
        assert!(!text.contains("padding 夹具落位"), "未读落位时不得出现 padding 节");

        let full = build_readout("head", 7, 700, &stats, &["x: frames=40".to_string()], &["y: x=1".to_string()]);
        assert!(full.contains("采样窗") && full.contains("padding 夹具落位"), "跑过之后三节齐备");
        assert!(full.contains("节拍≈10.0 帧/s"), "节拍由 frames/since 现算，实得 {full}");
    }
}
