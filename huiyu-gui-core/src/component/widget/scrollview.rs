//! ScrollView 滚动容器组件模块
//! 支持将内容模板（单页）垂直排布，当内容高度超过容器时显示垂直滚动条，
//! 并提供滚轮滚动、滑块拖拽、轨道点击跳转等交互。
//! 实现复用了 TabControl 的模板布局 / 内容缓存 / 交互转发机制。

/// `apply_target_local` 的参数包，避免长参数列表。
pub struct ApplyTargetLocalArgs {
    pub cid: u64,
    pub bx: f32,
    pub by: f32,
    pub bw: f32,
    pub bh: f32,
    pub tp: crate::component::widget::behavior_animation::TargetProperty,
    pub new_val: f32,
}

use huiyu_gui_graphics::render::{Render, scroll_blit_band};
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::layout_util;

use crate::component::widget::widget_trait::{Widget, Clickable, WidgetPtr, OverlayEntry, render_child_in_alpha, BakedFingerprint};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// 滚动条独占列宽（像素）。垂直滚动条绘制在该独立列内，不再覆盖内容。
const SCROLLBAR_W: f32 = 10.0;
/// 滚动条列与内容区之间的内边距
const SCROLLBAR_PAD: f32 = 2.0;
/// 横向滚动条厚度（像素）。以叠加方式绘制在视口底部，不预留布局高度（纯垂直页面不受影响）。
const SCROLLBAR_H: f32 = 10.0;
/// 垂直滑块相对轨道高度的最大占比（与 Table 的 `VERTICAL_THUMB_MAX_RATIO` 同口径）。
/// 标准比例 `视口/内容 × 轨道` 在「内容刚过一屏」时让滑块几乎占满轨道，`usable = 轨道 - 滑块`
/// 极小，1:1 拖拽映射下鼠标挪几像素就冲顶/到底——主观即「拖不动、不好使」。封顶到 1/4 后
/// 可拖行程始终充足；内容远超一屏时比例本就低于上限，行为不变。
const SCROLLBAR_THUMB_MAX_RATIO: f32 = 0.25;

/// 网格底纹的点直径（逻辑像素）。取 2px：DPI 1.0 下正好是一个可见的十字交点颗粒，
/// 与原型画布 `radial-gradient(circle,#2a2f3a 1px,transparent 1px)` 的视觉密度一致。
const GRID_DOT_PX: f32 = 2.0;
/// 网格点色缺省值（未声明 `grid-color` 时）：中性浅灰，在深浅底上都呈弱纹理、不抢内容。
const GRID_DEFAULT_COLOR: Color = Color { red: 0x9a, green: 0x9a, blue: 0xa5, alpha: 160 };

// ======================== 滚动渐进曲线 / 惯性(momentum) ========================
// 常量与 ScrollAnim 状态机为 pub(crate)：ScrollView 与 List 等多组件共用同一套
// 滚动动画语义（单一事实源），各组件自持 Cell<ScrollAnim> 状态并驱动推进。

/// 滚动动画状态机模式：空闲（无动画在跑）。
pub(crate) const SCROLL_MODE_IDLE: u8 = 0;
/// 滚动动画状态机模式：追及目标（滚轮逐格渐进 + 松手后惯性滑行）。
pub(crate) const SCROLL_MODE_FOLLOW: u8 = 1;
/// 滚动动画状态机模式：定时缓动（轨道点击 / 程序化跳转，走 ease-out 曲线）。
pub(crate) const SCROLL_MODE_TWEEN: u8 = 2;

/// Follow 模式下 scroll_offset 向 target 指数平滑的时间常数（毫秒）。越小跟得越紧、越大越顺滑。
pub(crate) const SCROLL_FOLLOW_TAU: f32 = 55.0;
/// 惯性速度衰减的时间常数（毫秒）。越大滑得越远（近似 iOS 减速曲线）。
/// Android 收紧到 240：触屏拖动被合成为滚轮喂入的是**真实手指滑速**（桌面滚轮是离散格值），
/// 同样的 τ 在手机上滑行距离≈vel×τ 会远大于桌面观感，用户反馈「惯性太大」。
pub(crate) const SCROLL_FLING_TAU: f32 = if cfg!(target_os = "android") { 240.0 } else { 380.0 };
/// 触发 / 维持惯性滑行的最小速度（像素/毫秒，≈30px/s）。低于此值判定手势已停，收敛到 Idle。
pub(crate) const SCROLL_FLING_MIN_VEL: f32 = 0.03;
/// 输入速度采样的限幅（像素/毫秒），防止极短 dt 或异常增量算出的爆炸速度把内容瞬间甩飞。
/// Android 同步收紧到 2.0：配合更短的 τ 把最大滑行距离从 ~1520px 压到 ~480px，贴近原生列表观感。
pub(crate) const SCROLL_FLING_MAX_VEL: f32 = if cfg!(target_os = "android") { 2.0 } else { 4.0 };
/// offset 与 target 差小于此值（逻辑像素）即吸附收敛。
pub(crate) const SCROLL_SETTLE_EPS: f32 = 0.5;
/// fling 速度采样的最小时间窗口（毫秒）：累计位移满窗口才做一次 EMA 样本。
/// 旧版逐事件采样（单步位移 ÷ 相邻事件间隔，间隔钳到最小 8ms）在高频输入下会碎：
/// 快速滑动（触屏 120Hz move、同帧多格滚轮）时瞬时速度随单次切分粒度随机震荡，
/// 松手瞬间的 fling 初速取的是“最后一样本”，内容/滚动条先猛甩或不动再衰减——
/// 观感即“加速滚动时抖一下”。跨输入突发取窗口均速后采样稳定。
pub(crate) const SCROLL_VEL_SAMPLE_MIN_MS: f32 = 10.0;
/// 离散滚轮格判定阈值（逻辑像素/单事件）：桌面滚轮一格 LineDelta 折算 90px，经消息合并后
/// 为 90 的整数倍——单事件步长达到此值即判定输入源是**离散滚轮**而非触屏/触控板连续小步。
/// 滚轮格不参与惯性速度采样（清速度并重置窗口）：Windows 原生滚轮本就无惯性滑行，而给
/// 滚轮格补惯性会把快轮的窗口均速（可达 3~4px/ms）按桌面 τ=380ms 积分成 1000px+ 的过冲
/// 滑行，观感即「滚轮过于敏感、稍滚几下整页飞走」。
/// 触屏（Android/iOS，及桌面触屏合成的连续滚轮）限流被击穿/掉帧时单步也可能超阈，
/// 在触屏平台上禁用该判定（恒不触发）。
#[cfg(any(target_os = "android", target_os = "ios"))]
pub(crate) const SCROLL_WHEEL_NOTCH_STEP: f32 = f32::MAX;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) const SCROLL_WHEEL_NOTCH_STEP: f32 = 80.0;
/// 跳转缓动时长下限 / 上限（毫秒）与每像素耗时，按距离线性插值后钳制到区间。
const SCROLL_JUMP_MIN_DUR: f32 = 140.0;
const SCROLL_JUMP_MAX_DUR: f32 = 460.0;
const SCROLL_JUMP_MS_PER_PX: f32 = 1.4;

/// 单轴滚动动画状态。全部为 `Copy` 数值，存于 `Cell` 中以兼容 `&self`（探测活跃）与
/// `&mut self`（每帧推进）两条访问路径。纵向 / 横向各持一份，互不干扰。
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ScrollAnim {
    /// 状态机模式（SCROLL_MODE_*）
    pub(crate) mode: u8,
    /// Follow：追及目标偏移；Tween：缓动终点
    pub(crate) target: f32,
    /// Follow：惯性速度（像素/毫秒，带符号；Tween 不使用）
    pub(crate) vel: f32,
    /// Tween：缓动起点
    pub(crate) from: f32,
    /// Tween：起始时刻（毫秒时间戳）
    pub(crate) start_ms: u64,
    /// Tween：缓动时长（毫秒）
    pub(crate) dur_ms: f32,
    /// 上一次输入 / 推进的时刻（毫秒时间戳，用于算 dt 与采样速度）
    pub(crate) last_ms: u64,
    /// 速度采样窗口参考点：上次 EMA 样本时刻的 target 值（窗口起点）
    pub(crate) smp_from: f32,
    /// 速度采样窗口起点时刻（毫秒时间戳）
    pub(crate) smp_ms: u64,
}

impl ScrollAnim {
    /// 空闲态（以当前 offset 为基准，等待首个输入激活）。
    pub(crate) const fn idle() -> Self {
        ScrollAnim { mode: SCROLL_MODE_IDLE, target: 0.0, vel: 0.0, from: 0.0, start_ms: 0, dur_ms: 0.0, last_ms: 0, smp_from: 0.0, smp_ms: 0 }
    }
}

/// 单调毫秒时间戳（跨端走 time_compat，wasm 落到 performance.now/Date.now）。
/// 与既有 `tick_animations` 同源，供滚动动画计算 dt。
pub(crate) fn scroll_now_ms() -> u64 {
    crate::common::time_compat::SystemTime::now()
        .duration_since(crate::common::time_compat::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// [`ScrollAnimator::jump_to`] 的三态结果：宿主要据此区分处理，三者对
/// 「是否改写 offset / 是否需重绘」的结论各不相同（旧的二分 bool 会把「重复定位到
/// 同一目标」误判成立位，把未追及的 offset 硬贴到动画目标上）。
pub(crate) enum ScrollJump {
    /// 立即贴位（渐进曲线关，或目标已在当前 offset 一步之内）：内部已转 Idle，
    /// 宿主应把 offset 写为 `target`，并按“是否真产生了位移”决定是否重绘。
    Settle,
    /// 已转入 / 改向 Follow 追及：宿主不动 offset，交由逐帧 `step` 平滑落位（需重绘）。
    Follow,
    /// 与在跑的追及目标本就是同一位置：空操作，既不重启动画也不请求重绘。
    Noop,
}

/// 可复用单轴滚动动画器：与 ScrollView 内置 ScrollAnim 同一套 FOLLOW 追及 + fling 惯性
/// 语义，供 Tree / Table / TextArea / RichEditor 等「自带滚动条」组件以最小侵入接入
/// 渐进曲线与惯性滑行（List 已内联同构逻辑，保持不动）。
///
/// 与 ScrollView 的差异：offset 由宿主组件在 `step` 返回 Some 时代写裸字段（无网格吸附、
/// 无 @scroll 冒泡等副作用）；这些组件的程序化跳转走 [`ScrollAnimator::jump_to`]
/// （清速的贴位/追及/空操作三分，见 [`ScrollJump`]），不提供 ScrollView 的 TWEEN 定时曲线入口。
/// 全部字段 `Copy`，宿主以 `Cell<ScrollAnimator>` 承载，兼容 `&self` 探测与 `&mut self`
/// 推进两条访问路径。
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScrollAnimator {
    /// 状态机模式（SCROLL_MODE_*）
    mode: u8,
    /// Follow：追及目标偏移（宿主在 feed 返回立即贴位时读取）
    pub(crate) target: f32,
    /// Follow：惯性速度（像素/毫秒，带符号）
    vel: f32,
    /// 上一次输入 / 推进的时刻（毫秒时间戳，用于算 dt 与采样速度）
    last_ms: u64,
    /// 速度采样窗口参考点：上次 EMA 样本时刻的 target 值（窗口起点）
    smp_from: f32,
    /// 速度采样窗口起点时刻（毫秒时间戳）
    smp_ms: u64,
}

impl Default for ScrollAnimator {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollAnimator {
    /// 空闲态（首次 feed 以宿主传入的当前 offset 为基准，无需预置）。
    pub(crate) const fn new() -> Self {
        ScrollAnimator { mode: SCROLL_MODE_IDLE, target: 0.0, vel: 0.0, last_ms: 0, smp_from: 0.0, smp_ms: 0 }
    }

    /// 是否有动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub(crate) const fn is_active(&self) -> bool {
        self.mode != SCROLL_MODE_IDLE
    }

    /// 取消动画（用户 1:1 拖拽滑块 / 跳轨落位 / 瞬时复位时调用，避免动画与拖拽互相拉扯）。
    pub(crate) fn cancel(&mut self) {
        self.mode = SCROLL_MODE_IDLE;
        self.vel = 0.0;
    }

    /// 程序化跳转到**绝对偏移**（供宿主 `scroll_to_*` 系列调用）。目标先钳进 `[0, max]`，
    /// 并清零惯性速度——绝不能改走 [`feed`](ScrollAnimator::feed)：触屏平台上离散滚轮格判定
    /// 阈值（SCROLL_WHEEL_NOTCH_STEP）被置为不可达，一次大跳会被采成 fling 初速、冲过指定位置。
    ///
    /// 判定基准是**宿主当前 offset**（绝对跳转没有累加语义，不必像 `feed` 那样以动画目标为基准）：
    /// 目标落在当前位一步之内即就地收敛，哪怕还有 Follow 在跑——等价于「停在原地」而非继续追旧目标。
    /// 仅当「追及已在跑、且新目标与动画目标同为一步之内」时判为空操作，避免连发同一位置反复重启动画。
    pub(crate) fn jump_to(&mut self, cur: f32, max: f32, target: f32, smooth_enabled: bool) -> ScrollJump {
        let t = target.clamp(0.0, max);
        let now = scroll_now_ms();
        // 渐进曲线关，或目标就在当前 offset 上：瞬时贴位（内部转 Idle、清速）
        if !smooth_enabled || (t - cur).abs() <= SCROLL_SETTLE_EPS {
            self.cancel();
            self.target = t;
            self.smp_from = t;
            self.smp_ms = now;
            self.last_ms = now;
            return ScrollJump::Settle;
        }
        // 同一目标的追及仍在跑（不带惯性）：重复请求，保持原状态、不空转重绘
        if self.mode == SCROLL_MODE_FOLLOW && self.vel == 0.0 && (t - self.target).abs() <= SCROLL_SETTLE_EPS {
            return ScrollJump::Noop;
        }
        self.vel = 0.0;
        self.target = t;
        self.smp_from = t;
        self.smp_ms = now;
        self.last_ms = now;
        self.mode = SCROLL_MODE_FOLLOW;
        ScrollJump::Follow
    }

    /// 采捕一次滚动输入（step 正值 = 增大 offset），更新 Follow 目标与惯性速度。
    /// base 取「上一帧动画目标（仍在动）」或「当前 offset（从静止接续）」；速度按
    /// 窗口采样（见 SCROLL_VEL_SAMPLE_MIN_MS）：累计位移距窗口起点 ≥ 最小窗口时长才
    /// 做一次 EMA，高频输入（快滑）下不再被单事件碎间隔带出震荡初速。返回 true
    /// 表示宿主应立即把 offset 贴到 new_target（渐进关、仅惯性开时）。
    pub(crate) fn feed(&mut self, cur: f32, max: f32, step: f32, smooth_enabled: bool, inertia_enabled: bool) -> bool {
        let now = scroll_now_ms();
        let base = if self.mode == SCROLL_MODE_FOLLOW { self.target } else { cur };
        let new_target = (base + step).clamp(0.0, max);
        // 离散滚轮格（见 SCROLL_WHEEL_NOTCH_STEP）：清惯性并重置采样窗，只靠渐进追及平滑落位。
        if step.abs() >= SCROLL_WHEEL_NOTCH_STEP {
            self.vel = 0.0;
            self.smp_from = new_target;
            self.smp_ms = now;
        } else if inertia_enabled {
            // 进入连续 Follow 时重建采样窗口（以本次 base 为起点）；孤立单格滚轮因窗口
            // 未满不产生样本，天然不会触发误惯性（旧版靠“固定 16ms 典式间隔”估计，此处更准）。
            if self.mode != SCROLL_MODE_FOLLOW {
                self.smp_from = base;
                self.smp_ms = now;
            }
            let elapsed = now.saturating_sub(self.smp_ms) as f32;
            if elapsed >= SCROLL_VEL_SAMPLE_MIN_MS {
                let v_inst = (new_target - self.smp_from) / elapsed;
                // 方向反转时直接替换 EMA：保留旧方向残速会让 fling 先把 target 往
                // 错方向顶一下再折回（变向时“抖一下”的另一来源）。
                self.vel = if v_inst * self.vel < 0.0 {
                    v_inst
                } else {
                    self.vel * 0.45 + v_inst * 0.55
                }
                .clamp(-SCROLL_FLING_MAX_VEL, SCROLL_FLING_MAX_VEL);
                self.smp_from = new_target;
                self.smp_ms = now;
            }
        } else {
            self.vel = 0.0;
        }
        self.target = new_target;
        self.mode = SCROLL_MODE_FOLLOW;
        self.last_ms = now;
        !smooth_enabled
    }

    /// 每帧推进一次。返回 Some(新 offset) 表示本帧有推进（宿主写回并标脏重绘），
    /// None 表示已收敛（内部转 Idle）。先按惯性推 target 再让 offset 追及：
    /// 渐进开=指数平滑，关=直接贴 target（与 ScrollView::step_scroll_anim 纵向分支同构）。
    pub(crate) fn step(&mut self, cur: f32, max: f32, smooth_enabled: bool, inertia_enabled: bool) -> Option<f32> {
        if self.mode == SCROLL_MODE_IDLE {
            return None;
        }
        let now = scroll_now_ms();
        let dt = if now > self.last_ms { (now - self.last_ms) as f32 } else { 1.0 };
        let dt = dt.min(64.0); // 帧被拉长（后台/掉帧）时钳 dt，避免一步跳飞
        self.last_ms = now;

        // 先按惯性速度推进 target（若开惯性）
        let mut moved = false;
        if inertia_enabled && self.vel.abs() > SCROLL_FLING_MIN_VEL {
            let ns = (self.target + self.vel * dt).clamp(0.0, max);
            if (ns - self.target).abs() < 0.01 {
                self.vel = 0.0; // 撞到边界，速度清零（不反弹）
            } else {
                moved = true;
            }
            self.target = ns;
            self.vel *= (-dt / SCROLL_FLING_TAU).exp();
            if self.vel.abs() <= SCROLL_FLING_MIN_VEL {
                self.vel = 0.0;
            }
        }
        // offset 追及 target
        let diff = self.target - cur;
        if !moved && diff.abs() <= SCROLL_SETTLE_EPS {
            // 收敛：吸附到 target 并转 Idle
            let val = self.target;
            self.mode = SCROLL_MODE_IDLE;
            self.vel = 0.0;
            self.target = val;
            return Some(val);
        }
        Some(if smooth_enabled {
            let k = 1.0 - (-dt / SCROLL_FOLLOW_TAU).exp();
            cur + diff * k
        } else {
            self.target
        })
    }
}

/// 条带 blit 滚动复用总开关（**已固化恒开**，原 `HYGUI_SCROLL_BLIT` 环境变量旋钮删除）。
///
/// 开启后滚动只搬运已渲染像素、仅重绘新露出的窄条，避免每格滚轮都把整页内容（文本
/// shaping / 表格 / 图片）重新光栅化。历史上曾因条带边界与平移区未严格互补、分数 DPI
/// 下未对齐物理像素网格而残留旧帧像素（滚动残影），现已修复：
/// - 平移几何（区域与位移取整）由渲染器 `scroll_blit_geometry` 单点上报，与 `blit_scroll`
///   共用同一份取整规则，调用方把条带边界算在物理像素网格上（分数 DPI 同样精确对齐）；
/// - 条带向平移区一侧外扩 1 物理行作重叠保险（`scroll_blit_band`），消除 `物理整数 / sf`
///   乘回 `sf` 的 ±1 ulp 往返导致接缝行欠覆盖残留；
/// - 端到端回归夹具 `scroll_blit_roundtrip_tests` 在 100%/125%/150%/200% 下多帧累积滚动
///   逐字节对照整页重绘。
///
/// 与 A 组固化旋钮同款：用 `TriKnob::fixed` 固定档而不读环境变量，保留进程内 `set()`
/// 供单测/基准同页 A/B（残影类改动需同进程来回切档对照）；产品行为恒走条带 blit 路径。
fn scroll_blit_enabled() -> bool {
    static ENABLED: huiyu_gui_common::knob::TriKnob =
        huiyu_gui_common::knob::TriKnob::fixed(true);
    ENABLED.get()
}

/// 缓存的布局位置信息
struct CachedLayout {
    /// 计算布局时的容器宽度（用于判断是否需要重新计算）
    width: f32,
    /// 计算布局时的容器高度
    height: f32,
    /// 计算布局时的容器原点 x（位置变化也需重算，供命中矩形同步）
    origin_x: f32,
    /// 计算布局时的容器原点 y
    origin_y: f32,
    /// 该次布局是否预留了右侧滚动条独占列（变化时须重算布局）
    scrollbar_reserved: bool,
    /// 每个子组件的 (x, y, width, height, component_id)
    positions: Vec<(f32, f32, f32, f32, u64)>,
}

/// 缓存的子组件信息
#[derive(Clone)]
struct CachedWidget {
    /// 组件在模板中的 id（用于匹配）
    template_id: u64,
    /// 组件 tag
    tag: String,
    /// widget 实例
    widget: WidgetPtr,
    /// @click 回调 handler 名称
    click_handler: Option<String>,
    /// 组件的 ui 绑定名（.ui 中 `id:` 属性），供 PropertyAnimation 解析动画目标
    binding_name: Option<String>,
    /// 缓存的 x 坐标
    x: f32,
    /// 缓存的 y 坐标
    y: f32,
    /// 缓存的宽度
    width: f32,
    /// 缓存的高度
    height: f32,
}

// 嵌套判定线程局部：进入某个 ScrollView 的 `render` 时置位，退出时恢复。
// 用于区分「顶层 ScrollView」（用整页上一帧 front_buffer 平移复用）与
// 「嵌套在祖先 ScrollView 内的 ScrollView」（必须用当前主缓冲区自我平移，
// 否则会被父滚动的像素覆盖而钉在原位）。线程局部在渲染调用栈中自动递归生效。
//
// 【Phase 2 并发化的安全依据（审计结论，勿凭印象改动）】
// 本标志的两个进入点（`ScrollView::render`、`ScrollNestGuard::host_content()` 于 tab.rs）
// 都在**同步** `fn render(&self, ..)` 调用栈内：守卫从创建到 drop 之间只有同步调用
// （子组件 render 也是同步 trait 方法），全链路**没有一个 `.await`**。
// Phase 2 把回调改成「同 UI 线程的并发任务」后，任务只在 `.await` 处交替，
// 而这里根本没有 `.await` 可供插入 → 任何时刻读到的 `IN_SCROLLVIEW` 都来自当前渲染栈，
// 不会看到别的任务留下的残值。故无需改成视图字段或 task_local。
thread_local! {
    static IN_SCROLLVIEW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// RAII 守卫：drop 时恢复 `IN_SCROLLVIEW` 进入前的值，保证 early-return 也安全。
pub(crate) struct ScrollNestGuard(bool);
impl ScrollNestGuard {
    /// 宿主容器（如 TabControl）在铺满内容区底色（会擦除其中嵌套 ScrollView 所在像素）后、
    /// 渲染其内容子组件之前进入本作用域：置位 `IN_SCROLLVIEW`，使嵌套 ScrollView 知晓自身区域
    /// 刚被宿主覆盖重绘，须走完整重绘而非「无变化早退」——否则宿主纯色底会盖掉内容而内容不被
    /// 重画，表现为滚轮/悬停触发宿主增量重绘时内容一闪即失。
    pub(crate) fn host_content() -> Self {
        ScrollNestGuard(IN_SCROLLVIEW.with(|c| c.replace(true)))
    }
}
impl Drop for ScrollNestGuard {
    fn drop(&mut self) {
        IN_SCROLLVIEW.with(|c| c.set(self.0));
    }
}

// 宿主容器（Splitter 等）刚铺满自身面板底色、随后递归渲染子件的标志。
// 与 `IN_SCROLLVIEW` 的区别：后者表示「祖先 ScrollView 正渲染，嵌套者一律禁 blit、
// 走完整重绘」；本标志只禁止子 ScrollView 的「像素复用早退 / 局部重绘」——
// 宿主白底已经擦掉其区域，若早退则只剩纯色底；而仍在滚动（pdy != 0）的子件照常
// 走条带 blit 路径（其 scrolling 区域由渲染器压制冗余底色），保留滚动性能。
thread_local! {
    static HOST_COAT_REPAINT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// RAII 守卫：宿主容器铺完底色、渲染子件前进入，保证 early-return / panic 也能复位。
pub(crate) struct HostCoatRepaintGuard(bool);
impl HostCoatRepaintGuard {
    pub(crate) fn begin() -> Self {
        HostCoatRepaintGuard(HOST_COAT_REPAINT.with(|c| c.replace(true)))
    }
}
impl Drop for HostCoatRepaintGuard {
    fn drop(&mut self) {
        HOST_COAT_REPAINT.with(|c| c.set(self.0));
    }
}

/// 当前是否处于「宿主容器刚铺底、子件不得复用旧像素」的渲染作用域内。
pub(crate) fn host_coat_repainting() -> bool {
    HOST_COAT_REPAINT.with(|c| c.get())
}

/// 本帧「父层刚用不透明纯色铺满内容区」的记账状态（建立见 [`ChildCoatGuard`]）。
struct ChildCoat {
    /// 父层铺底的实际颜色（不透明纯色，含 alpha 一起比对）
    color: huiyu_gui_ui::style::color::Color,
    /// 自铺底以来被兄弟图元染指过的矩形（屏幕逻辑坐标 x0,y0,x1,y1）
    painted: Vec<(f32, f32, f32, f32)>,
}

thread_local! {
    static CHILD_COAT: std::cell::RefCell<Option<ChildCoat>> = const { std::cell::RefCell::new(None) };
}

/// RAII 守卫：ScrollView 在全量重绘路径铺完不透明纯色底后进入，离开时结束记账。
///
/// 只在**全量重绘路径**建立：局部重绘/条带补绘路径依赖子件自铺背景擦除上一帧旧像素
/// （Label 的擦除条带、动态文本变短后的右侧残留都靠它），在那里省掉铺底会直接复现
/// 本容器反复吃亏的残影缺陷。
pub(crate) struct ChildCoatGuard;

impl ChildCoatGuard {
    /// 建立新一层记账。嵌套时外层记账此刻已经作废——内层容器渲染必然染指外层区域，
    /// 把外层那份「画布还等于底色」的断言带回来是错的，故 [`Drop`] 恢复 `None`。
    fn begin(color: huiyu_gui_ui::style::color::Color) -> Self {
        CHILD_COAT.with(|c| {
            *c.borrow_mut() = Some(ChildCoat { color, painted: Vec::new() })
        });
        ChildCoatGuard
    }
}

impl Drop for ChildCoatGuard {
    fn drop(&mut self) {
        CHILD_COAT.with(|c| *c.borrow_mut() = None);
    }
}

/// 子件询问并登记：`rect`（含其自身可能溢出的绘制范围）本帧是否仍完全等于父层底色
/// `color`。返回 true 表示子件可以省掉自身那次**同色**铺底而不改变任何像素。
///
/// 无论返回与否，`rect` 都会被登记为「本帧该子件已在此绘制」——省掉的只是底色填充，
/// 文字仍然要画上去，后续与它重叠的兄弟因此不能再省。这就是「跳过铺底」与「照常
/// 铺底」逐像素等价的全部依据：只有当 rect 内此前只被这层同色底覆盖过时，两种做法
/// 写入的颜色才完全相同。
pub(crate) fn child_coat_may_skip(rect: (f32, f32, f32, f32), color: huiyu_gui_ui::style::color::Color) -> bool {
    CHILD_COAT.with(|slot| match &mut *slot.borrow_mut() {
        None => false,
        Some(coat) => {
            let skip = coat.color == color
                && !coat.painted.iter().any(|p| rects_overlap(p, &rect));
            #[cfg(test)]
            CHILD_COAT_STATS.with(|c| c.set(c.get() + if skip { 1 } else { 1 << 32 }));
            coat.painted.push(rect);
            skip
        }
    })
}

/// 整体作废本帧记账：父层底色之后又画了**真实绘制范围无法确证**的内容（非 Label 的
/// 兄弟、网格底纹、条带补绘等）。保守退回「每个子件自铺背景」，一帧内即可自愈，
/// 不需要任何额外状态跟踪。
pub(crate) fn child_coat_invalidate() {
    CHILD_COAT.with(|slot| *slot.borrow_mut() = None);
}

/// 矩形是否真的有重叠面积（边线相接不算）：与 [`child_coat_may_skip`] 的判据一致。
fn rects_overlap(a: &(f32, f32, f32, f32), b: &(f32, f32, f32, f32)) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// 单测用的铺底消除开关覆写：0=按环境变量，1=强制启用，2=强制禁用。
///
/// 正确性测试必须能在同一进程里只切换这一项做逐像素对照，不能依赖进程级 OnceLock
/// 的环境变量（先到先得、无法回退，用例之间还会互相污染）。
#[cfg(test)]
static CHILD_COAT_TEST_OVERRIDE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

// 单测计数：低 32 位 = 省掉铺底的次数，高 32 位 = 照常铺底的次数。
//
// 用于证明等价性用例不是「两条都没铺底所以当然相等」的空转断言。
//
// ⚠ **必须与 CHILD_COAT 一样是线程局部**：本计数原先是进程级 `AtomicU64`，而 libtest
// 默认并行跑用例 ⇒ 另一个线程上渲染的 ScrollView 会把计数掺进 `child_coat_tests` 正在读的
// 那一段。`different_bg_never_skips` 断的是「`skipped` **精确等于** 0」，被这么一掺就红
// （`cargo test --workspace` 并行档稳定假失败、`--test-threads=1` 即绿）。用例的渲染与读数
// 都在同一线程内同步完成，改线程局部后读数口径不变，只是不再收别人的一笔。
// （此处刻意用普通注释而非 `///`：doc 注释挂到 `thread_local!` 宏调用上是无效属性，会出 unused 警告。）
#[cfg(test)]
thread_local! {
    static CHILD_COAT_STATS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// 单测：读取并清零 [`CHILD_COAT_STATS`]，返回（省掉铺底次数, 照常铺底次数）。
#[cfg(test)]
pub(crate) fn child_coat_take_stats() -> (u64, u64) {
    let v = CHILD_COAT_STATS.with(|c| c.replace(0));
    (v & 0xFFFF_FFFF, v >> 32)
}

/// 子件冗余铺底消除（**已固化恒开**，原 `HYGUI_CHILD_COAT` 环境变量旋钮删除）。
/// 单测通道 [`CHILD_COAT_TEST_OVERRIDE`] 保留：正确性测试必须能在同一进程里逐像素对照两档。
fn child_coat_enabled() -> bool {
    #[cfg(test)]
    {
        match CHILD_COAT_TEST_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed) {
            1 => return true,
            2 => return false,
            _ => {}
        }
    }
    true
}

/// ScrollView 滚动容器组件
/// 将内容模板垂直堆叠，超出容器高度时显示垂直滚动条并支持滚动
/// 属性动画目标：`(component_id, x, y, w, h)`。
type AnimTarget = (u64, f32, f32, f32, f32);
pub struct ScrollView {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 垂直滚动偏移
    pub scroll_offset: f32,
    /// 内容实际总高度（用于判断是否需要滚动条及计算滚动范围）
    pub content_total_height: Cell<f32>,
    /// 仅当垂直滚动条实际可见时才预留右侧滚动条独占列；无滚动条时内容铺满整个视口宽度
    pub scrollbar_column_reserved: Cell<bool>,
    /// 上一帧垂直滚动条是否可见（可见性翻转时强制全量重绘，清掉旧滑块像素）
    last_scrollbar_visible: Cell<bool>,
    /// 是否正在拖拽滚动条滑块
    pub is_thumb_dragging: bool,
    /// 滑块拖拽抓取偏移（鼠标按下处距离滑块顶部的距离）
    pub thumb_drag_grab_offset: f32,

    /// 水平滚动偏移（叠加式横向滚动，仅在内容总宽超出视口时生效；为 0 时行为与纯垂直一致）
    pub scroll_offset_x: f32,
    /// 内容实际总宽度（用于判断是否需要横向滚动条及计算滚动范围）
    pub content_total_width: Cell<f32>,
    /// 是否正在拖拽横向滚动条滑块
    pub is_thumb_dragging_x: bool,
    /// 横向滑块拖拽抓取偏移（鼠标按下处距离滑块左缘的距离）
    pub thumb_drag_grab_offset_x: f32,

    /// 滚轮滚动速度倍率（默认 1.0），由 DSL `scroll-speed` 属性配置。
    /// 作用于本容器自身滚轮滚动量，以及其内部 List/Tree/Table/TextArea/RichEditor 的
    /// 滚轮滚动量（共用同一倍率）；嵌套内层 ScrollView 用其自身倍率（递归时传原始增量）。
    /// 仅影响鼠标滚轮，不影响拖动滚动条滑块（后者恒为内容位置 1:1 映射）。
    pub scroll_speed: f32,

    /// 背景颜色
    pub background_color: Option<ColorStyle>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 边框宽度
    pub border_width: Option<f32>,
    /// 边框圆角
    pub border_radius: f32,
    /// 是否获得焦点
    pub is_focused: bool,

    /// 滚动条"外挂"宿主视口宽度。由 WidgetRegistry 在事件分发/渲染时设为窗口宽度，
    /// 使滚动条绘制/命中统一使用窗口最右边缘（整页最外层统一管理），置 0 时回退到
    /// 组件自身右边缘（兼容嵌套/非最外层场景）。
    pub viewport_width: f32,

    /// 宿主视口（窗口）逻辑高度，与 [`ScrollView::viewport_width`] 同源由 WidgetRegistry 注入。
    /// 目前只服务于内部 Dropdown 的面板贴屏翻转/夹取（Dropdown 的 `panel_rect` 需要窗口
    /// 尺寸，而滚动容器内的 Dropdown 不在顶层 `widgets` 里，注册表摸不到，只能随点击转发一并告知）。
    pub viewport_height: f32,

    /// 本 ScrollView 在 WidgetRegistry 中的组件 id（build 时由 widget_factory 写入）。
    /// set_scroll_offset 据此在偏移变化时向 pending_events 冒泡 @scroll 事件，
    /// 使回调能按 ScrollView 自身的 id 命中。未注册（如纯内部模板件）时为 0，不派发。
    pub self_id: u64,

    /// DSL 中声明的字符串 id（`ScrollView { id: "sv_left" ... }`），由 widget_factory 在
    /// 创建路径从 `component.attributes.get("id")` 读出并写入。供
    /// `WidgetRegistry::with_scrollview_by_id` 按 DSL id 定位本容器、程序化写横向偏移
    /// （分屏对比双 ScrollView 滚动同步等场景）。未指定时为空串，命中匹配跳过。
    pub id: String,

    /// 拖拽候选（Splitter/Slider）缓存。拖拽处理需要每次鼠标移动都找出"正在拖拽的
    /// 组件"，而候选通常只有 0~2 个；缓存后无需遍历全部交互组件逐个 downcast。
    drag_candidates: RefCell<Option<Vec<WidgetPtr>>>,
    /// 局部重绘：仅这些子组件需要重绘（非空时，内容区其余像素沿用上一帧），
    /// 避免点击/光标闪烁等小改动触发整页内容的全量光栅化。
    dirty_children: RefCell<Vec<WidgetPtr>>,

    /// 双缓冲复用状态：上一次渲染完成时的滚动偏移/内容区尺寸（尺寸变化则不可复用）
    last_render_offset: Cell<f32>,
    /// 上一次渲染完成时的横向滚动偏移。横向偏移变化时禁用纵向 blit 条带复用，强制全量重绘。
    last_render_offset_x: Cell<f32>,
    last_render_w: Cell<f32>,
    last_render_h: Cell<f32>,
    /// 当前 DPI 缩放因子（物理像素/逻辑像素），由 render 每帧从渲染器读取。
    /// set_scroll_offset 据此把偏移吸附到物理像素网格：条带 blit 开启时是整数位移与
    /// 子组件按 (y - offset) * scale 精确对齐、消除分数 DPI 滚动接缝（条纹）的前提；
    /// 默认关闭时也能避免文本落在半物理像素上而发虚。
    render_scale: Cell<f32>,

    /// 内容模板（来自 UI 文件中的子组件，会被包装成 VLayout 以复用布局机制）
    content_template: RefCell<Option<Component>>,
    /// 缓存的子组件列表（交互+非交互），避免每帧 create_widget
    cached_widgets: RefCell<Vec<CachedWidget>>,
    /// 按 template_id 索引的缓存 map，加速查找
    cached_widget_map: RefCell<HashMap<u64, WidgetPtr>>,
    /// 内容子树的「继承底色来源」映射（component.id → BgSource）。
    /// ensure_content_widgets 以本 ScrollView 自身 background-color 为种子沿内容模板计算，
    /// 供 create_single_widget 为无显式底色的内部 Label 注入，替代旧「恒铺主题 surface(白)」语义。
    inner_bg_map: RefCell<HashMap<u64, crate::component::widget::label::BgSource>>,
    /// **M106·X1** 内层增量刷新的复用表（`id → (上一轮那个实例, 上轮烘给它的属性集)`）。
    ///
    /// 只在 [`Self::sync_content_children_incremental`] 重建内层账的那一小段里非空：
    /// [`Self::reuse_or_build`] 命中即复用旧实例（只刷矩形 + 按指纹补推烘值），未命中才建新件。
    /// 平时恒为 `None` ⇒ 常规渲染/全量建件路径逐字不变（唯一代价是一次 `RefCell` 读 + 判空）。
    inner_reuse: RefCell<Option<InnerReuseTable>>,
    /// **M106·X1** 复用失败位：任一复用件 `try_lock` 不上即置位，整次增量作废、交调用方回落整树重建
    /// （仓内铁律：UI 线程一律 try_lock，绝不在建件腿里 park）。
    inner_reuse_failed: Cell<bool>,
    /// 缓存的布局位置（避免每帧重新计算）
    cached_layout: RefCell<Option<CachedLayout>>,
    /// 当前 hover 的交互组件缓存。鼠标移动时只对"命中组件"和"上一个 hover 组件"
    /// 加锁处理，避免对全部交互组件逐一 lock() + 多次 downcast（元素多时卡顿主因）。
    hover_widget: RefCell<Option<WidgetPtr>>,
    /// 当前聚焦的输入组件（Input/TextArea）缓存。键盘/IME/光标闪烁/滚动偏移转发等路径
    /// 只为找聚焦组件，原逻辑遍历全部交互组件（O(n) 加锁），用此缓存降到 O(1)。
    focused_child: RefCell<Option<WidgetPtr>>,
    /// 仅含可交互组件的缓存列表（cached_widgets 的交互子集，已缓存矩形）。鼠标移动/点击/
    /// 滚轮的命中检测只遍历它，避免每帧遍历全部 cached_widgets——大列表/表格的每行
    /// Label、容器等非交互组件会拉高数量，造成命中检测 O(n) 开销（元素多时卡顿主因）。
    interactive_widgets: RefCell<Vec<CachedWidget>>,

    /// 强制整页重绘标志：仅当内部子组件发生需要重排的布局变化（如 Collapse 展开/收起）
    /// 时置位，使本帧走全量重绘路径以反映重排后的新布局。下拉 Overlay 不需要（其盖在内容
    /// 之上，内容靠早退保留即可），故 Select 展开不置此标志，避免触发清屏。
    needs_full_redraw: Cell<bool>,

    /// ScrollView 内部（不在 registry 顶层 widgets 中）的 Select 展开/收起时，
    /// 产生的 Overlay 注册/注销请求。由 registry 在派发点击后 drain 并应用到自身。
    pending_overlay: RefCell<Vec<InnerSelectOverlayReq>>,

    /// 内部交互组件（如 Slider 按下）冒泡的语义事件（@change 等）。
    /// 内部组件不在 registry 顶层 widgets 中，无法自行派发事件，
    /// 由 registry 在派发点击后 drain 并合入事件队列。
    pending_events: RefCell<Vec<crate::event::event::Event>>,

    /// 内容区当前命中的 `hover-enabled` MouseArea 的 component_id（仿顶层 widget_trait 的同名状态机）。
    /// 用于派发 @mouseenter / @mouseleave，使 ScrollView 内的 MouseArea 悬停信号与顶层一致。
    mouse_area_hover: Cell<Option<u64>>,

    /// 内容区内部需要每帧驱动的动画子组件（Loading 旋转 / 不确定态 Progress /
    /// Carousel 自动播放 / SpriteAnimation / PropertyAnimation / FrameAnimation）。
    /// 这些组件不在 registry 顶层 widgets 中，registry 的 tick_loading_widgets 遍历不到，
    /// 由 ScrollView 自行持有引用并在每帧推进（见 tick_animations）。
    /// 元素为 (widget, component_id)：component_id 供 FrameAnimation 冒泡 @triggered 事件时
    /// 作为事件源，使回调能按内部组件 id 命中。
    anim_children: RefCell<Vec<(WidgetPtr, u64)>>,

    /// 内部子组件的绑定名（id 属性）→ (component_id, 静态布局矩形) 映射。供 PropertyAnimation
    /// 按 target 名解析其动画目标（目标控件同样位于本 ScrollView 内部，不在顶层 registry）。
    /// 记录 component_id 与基准矩形，便于把每帧插值结果写入 anim_rects 覆盖渲染位置。
    anim_targets: RefCell<HashMap<String, AnimTarget>>,

    /// PropertyAnimation 当前帧覆盖的渲染矩形：component_id → (x, y, w, h)。
    /// render_template_content 默认把子组件复位到静态布局矩形，会覆盖属性动画的位移；
    /// 命中此表时改用覆盖矩形渲染，使内部属性动画的目标控件真正移动。
    anim_rects: RefCell<HashMap<u64, (f32, f32, f32, f32)>>,

    /// 上一次实际绘制的边框视觉签名（焦点态/颜色/宽度/圆角/几何）。脏子组件局部重绘
    /// 与早退路径据此跳过无边框变化的重描，避免动画帧每帧都把边框包围盒登记为脏区。
    border_sig: RefCell<String>,
    /// 上一次实际绘制的滚动条视觉签名（是否显示 + 滑块几何）。据此跳过无变化的整列重刷。
    scrollbar_sig: RefCell<String>,

    /// 内部正在被鼠标拖拽的 Canvas：(template_id, widget 指针)。
    /// 内部 Canvas 不在 registry 顶层 widgets 中，其 mousedown/mousedrag/mouseup 须由本容器
    /// 转发；记录拖拽目标使随后移动转 @mousedrag、抬起转 @mouseup（与顶层 Canvas 交互语义一致）。
    dragging_canvas: RefCell<Option<(u64, WidgetPtr)>>,
    /// 内部 Canvas @mousedrag 上一次实际派发时刻，配合 event_throttle_ms 前缘节流。
    canvas_drag_last_at: RefCell<Option<crate::common::time_compat::Instant>>,

    /// 纵向滚动动画状态（渐进曲线 + 惯性）。由 `advance_scroll_anim` 每帧推进。
    y_anim: Cell<ScrollAnim>,
    /// 横向滚动动画状态（与纵向独立）。
    x_anim: Cell<ScrollAnim>,
    /// 渐进曲线开关（默认开）：滚轮逐格补间 + 轨道点击/程序化跳转的 ease-out 缓动。
    /// 关闭时滚轮/跳转回到旧的即时落位语义（零回归）。由 DSL `scroll-easing="off"` 关闭。
    pub smooth_enabled: bool,
    /// 惯性(momentum)开关（默认开）：连续滚轮/触屏拖动后按末速度做指数衰减滑行。
    /// 由 DSL `scroll-inertia="off"` 关闭。
    pub inertia_enabled: bool,

    /// **网格底纹间距**（逻辑像素，`<= 0` 关闭）：由 DSL `grid-size: 24px` 声明，或运行期
    /// [`ScrollView::set_grid`] 改写。用于设计器类「画布」区域——滚动容器自身是不透明铺底
    /// （无 `background-color` 时铺主题 surface 色），故外部叠放的 Canvas 永远被它盖住；
    /// 网格只能由本容器在自己内容区底色之上自绘（见 `ScrollView::render_grid`）。
    pub grid_size: f32,
    /// 网格点色（缺省用 `GRID_DEFAULT_COLOR`）：由 DSL `grid-color: #2a2f3a` 声明。
    pub grid_color: Option<ColorStyle>,
    /// 点阵位图缓存（尺寸/间距/色/DPI 任一变化即失效），避免每帧重光栅化成百上千个点。
    grid_cache: RefCell<Option<CachedGrid>>,
}

/// 网格点阵的位图缓存：一张预乘 alpha 的 RGBA 位图 + 其校验键。
/// 键含内容区尺寸/间距/点色/DPI，任一不符即重新烘焙（见 [`ScrollView::render_grid`]）。
struct CachedGrid {
    /// 校验键（与当前几何/样式一致才可复用）
    key: String,
    /// 位图宽（物理像素）
    width_px: u32,
    /// 位图高（物理像素）
    height_px: u32,
    /// 预乘 alpha 的 RGBA 数据（`Arc` 共享，免每帧克隆整幅）
    premul_rgba: Arc<Vec<u8>>,
}

/// 生成网格点阵的落点列（容器**局部坐标**，原点 (0,0)、范围 `w×h`）：
/// 在每个 `(i*step, j*step)` 交叉点放一个点，起点 0 处也画（与 CSS `background-size` 铺法一致）。
/// `step <= 0`、尺寸退化或点数异常（防路经零/小数 step 把点数算成爆炸）时返回空。
/// 纯函数、可无头验证，为 [`ScrollView::render_grid`] 的图元生成内核。
fn grid_dots(w: f32, h: f32, step: f32) -> Vec<(f32, f32)> {
    if step <= 0.0 || w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }
    // 上限保护：间距被误设为亚像素值时点数会趋近无穷，直接戒掉（宁可不画网格）。
    if (w / step) * (h / step) > 200_000.0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut y = 0.0f32;
    while y + GRID_DOT_PX <= h + step {
        let mut x = 0.0f32;
        while x + GRID_DOT_PX <= w + step {
            if x + GRID_DOT_PX <= w && y + GRID_DOT_PX <= h {
                out.push((x, y));
            }
            x += step;
        }
        y += step;
    }
    out
}

/// **M106·X1**：宿主内层增量的复用表条目（旧实例 + 上一轮推给它的那批字面属性）。
///
/// 指纹由调用方从**上一轮那棵已烘值的树**现算（口径同 `ViewInfo::baked_fingerprints` 与 X2b 的样式
/// 指纹：新旧两棵树比，而不是在宿主里另存一本账）⇒ 本容器不留跨轮状态，全量档也看不见它。
pub(crate) type InnerReuseTable = HashMap<u64, (WidgetPtr, BakedFingerprint)>;

/// ScrollView 内部 Select 展开/收起产生的 Overlay 动作（冒泡给 registry 处理）
pub enum InnerSelectOverlayReq {
    /// 注册下拉 Overlay（entry 已换算为屏幕坐标）
    Register(OverlayEntry),
    /// 注销指定 source_id 的下拉 Overlay
    Unregister(u64),
}

/// 在模板树中按 id 递归查找组件节点（可变）
fn find_component_mut(node: &mut Component, id: u64) -> Option<&mut Component> {
    if node.id == id {
        return Some(node);
    }
    for child in &mut node.children {
        if let found @ Some(_) = find_component_mut(child, id) {
            return found;
        }
    }
    None
}

impl ScrollView {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            scroll_offset: 0.0,
            content_total_height: Cell::new(0.0),
            scrollbar_column_reserved: Cell::new(false),
            last_scrollbar_visible: Cell::new(false),
            is_thumb_dragging: false,
            thumb_drag_grab_offset: 0.0,
            scroll_offset_x: 0.0,
            content_total_width: Cell::new(0.0),
            is_thumb_dragging_x: false,
            thumb_drag_grab_offset_x: 0.0,
            scroll_speed: 1.0,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
            is_focused: false,
            viewport_width: 0.0,
            viewport_height: 0.0,
            self_id: 0,
            id: String::new(),
            drag_candidates: RefCell::new(None),
            dirty_children: RefCell::new(Vec::new()),
            last_render_offset: Cell::new(0.0),
            last_render_offset_x: Cell::new(0.0),
            last_render_w: Cell::new(0.0),
            last_render_h: Cell::new(0.0),
            render_scale: Cell::new(1.0),
            content_template: RefCell::new(None),
            cached_widgets: RefCell::new(Vec::new()),
            cached_widget_map: RefCell::new(HashMap::new()),
            inner_bg_map: RefCell::new(HashMap::new()),
            inner_reuse: RefCell::new(None),
            inner_reuse_failed: Cell::new(false),
            cached_layout: RefCell::new(None),
            hover_widget: RefCell::new(None),
            focused_child: RefCell::new(None),
            interactive_widgets: RefCell::new(Vec::new()),
            needs_full_redraw: Cell::new(false),
            pending_overlay: RefCell::new(Vec::new()),
            pending_events: RefCell::new(Vec::new()),
            mouse_area_hover: Cell::new(None),
            anim_children: RefCell::new(Vec::new()),
            anim_targets: RefCell::new(HashMap::new()),
            anim_rects: RefCell::new(HashMap::new()),
            border_sig: RefCell::new(String::new()),
            scrollbar_sig: RefCell::new(String::new()),
            dragging_canvas: RefCell::new(None),
            canvas_drag_last_at: RefCell::new(None),
            y_anim: Cell::new(ScrollAnim::idle()),
            x_anim: Cell::new(ScrollAnim::idle()),
            smooth_enabled: true,
            inertia_enabled: true,
            grid_size: 0.0,
            grid_color: None,
            grid_cache: RefCell::new(None),
        }
    }

    /// **内容子树的唯一合成口径**：把 `ScrollView` 的直接子节点包成一个 `VLayout` 模板。
    ///
    /// 建件腿（`widget_trait::create_widget` 的 ScrollView 臂）与 M106·X1 的增量落地腿
    /// （[`sync_content_children_incremental`](Self::sync_content_children_incremental)）都必须经此
    /// 出口，否则两腿会各自 `clone` 一份拼装逻辑：一旦 wrapper 的属性或 tag 改了，增量档送进去的
    /// 模板与全量档建出来的就不是同一棵树 —— 而这条分叉只在「滚动列表 + Repeater」那类页面上屏后才
    /// 看得见，最难查。⚠ `space` 的取值也一并收在这里：`widget_trait::get_attr_float` 会按 `dp`/`pt`/`px`
    /// 折算单位，而 `WidgetFactory::get_attr_float` 不会，两处各取一次就足以让两腿的 `space` 差一个倍率。
    /// ⚠ `Component::new` 每次分配新 id，故该 wrapper **自身**恒不参与内层复用（它无运行期态，重建
    /// 无副作用；行件才是复用要保的对象）。
    pub(crate) fn wrap_content_template(host: &Component) -> Component {
        let space = crate::component::widget::widget_trait::get_attr_float(host, "space").unwrap_or(0.0);
        let mut vlayout = Component::new("VLayout".to_string());
        vlayout.children = host.children.clone();
        if space > 0.0 {
            vlayout.attributes.insert("space".to_string(), AttrValue::Number(space, None));
        }
        vlayout
    }

    /// 设置内容模板
    pub fn set_content_template(&mut self, template: Option<Component>) {
        *self.content_template.borrow_mut() = template;
        self.cached_layout.replace(None);
        // 模板变化时清空缓存，下次渲染重新创建
        self.cached_widgets.borrow_mut().clear();
        self.cached_widget_map.borrow_mut().clear();
        // 子控件将重建，旧的待重绘指针已失效，必须清空
        *self.dirty_children.borrow_mut() = Vec::new();
        // 动画子组件集合同样随模板重建而失效
        *self.anim_children.borrow_mut() = Vec::new();
        *self.anim_targets.borrow_mut() = HashMap::new();
        *self.anim_rects.borrow_mut() = HashMap::new();
    }

    /// advice #60：运行期换肤后，按整棵最新组件树重算的继承底色刷新内容自持子件。
    /// 建件期 `inner_bg_map` 把旧皮肤 `BgSource::Explicit` 注入到无显式底色的 Label/Button 等，
    /// 此前换肤只刷主注册表 ⇒ ScrollView 内表头/留白条残留旧皮肤底色。
    pub(crate) fn refresh_inner_inherited_bg(
        &self,
        bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
    ) {
        *self.inner_bg_map.borrow_mut() = bg_map.clone();
        for c in self.cached_widgets.borrow().iter() {
            crate::component::widget::widget_trait::apply_inherited_bg_for_id(
                &c.widget, &c.tag, c.template_id, bg_map,
            );
        }
    }

    /// **M106·X1 · 宿主内层增量的落地入口**：换新内容子树快照 + 按 `reuse` 复用旧实例重建内层账。
    ///
    /// 这是「Repeater 的行装在 `ScrollView` 里」那一类页面能走增量的前提（分流闸门判据⑧ 当年整类拒掉
    /// 的就是它）：宿主的内容件**不进主注册表**（`build_widgets_recursive` 走到 ScrollView 即止步），
    /// 所以增量档既不能往 `reg` 里塞行件、也不能靠 `apply_widget_rect` 刷它们——那批件的几何归宿主
    /// 自己的 `collect_all_widgets`` 算。本方法把「重建内层账」这件必须做的
    /// 事交回宿主，同时把**建件**省掉：凡 `reuse` 里有同 id 实例就复用（保住 Select 展开态 / Input 光标 /
    /// 图解码缓存 / 动画进度），只为新增件建件，被摘除的行随集合重建自然消失。
    ///
    /// 返回 `false` = 本次未能安全落地（复用件里有锁不上的），**调用方必须**回落整树重建。两条失败口
    /// 的现场不同，故都不能留「半增量态」：
    /// - **试锁预检**（下面那段）失败时三张账一字未动，回落只是白跑一趟；
    /// - 万一中途 `reuse_or_build`` 才失败（预检与建件之间被背景线程插进来抢锁），
    ///   内层账已按复用臂重排过 ⇒ 回落那条路会连宿主实例一起重造，那份旧账随旧宿主一并作废。
    pub fn sync_content_children_incremental(&self, template: Component, reuse: InnerReuseTable) -> bool {
        // **预检必须先于任何改动**：`ensure_content_widgets` 的下游几条腿用的是**阻塞** `lock()`
        // （交互子集筛选 [`Self::widget_is_interactive`]、嵌套 ScrollView / Progress 的动画采集），
        // 带着一个锁不上的件走进去会把 UI 线程 parked —— 那正是仓内「建件腿一律 try_lock」要防的事。
        // 本批次不去把那几条腿改成 try_lock：背景线程短暂持锁时会让那一行静默漏出交互集合，
        // 表现为「点不动」，比多落一回全量更难查。故在此一次性试锁，任一失败原地返回，账面干净。
        if reuse.values().any(|(w, _)| w.try_lock().is_err()) {
            return false;
        }
        *self.content_template.borrow_mut() = Some(template);
        *self.inner_reuse.borrow_mut() = Some(reuse);
        self.inner_reuse_failed.set(false);
        // 清两张集合是为了让 `ensure_content_widgets` 的早退臂失效：它会顺带重算继承底色表、
        // 重建交互/动画/动画目标三张子集，并失效拖拽候选与 hover/焦点缓存（与全量档同源）。
        self.cached_widgets.borrow_mut().clear();
        self.cached_widget_map.borrow_mut().clear();
        self.ensure_content_widgets();
        *self.inner_reuse.borrow_mut() = None;
        if self.inner_reuse_failed.get() {
            return false;
        }
        // 行增删必然改内层几何与内容总高 ⇒ 布局缓存作废 + 本帧走全量光栅：条带 blit 会把旧行像素
        // 留在原地（与 [`set_grid`](Self::set_grid) 那条「增量路径复用上一帧像素」的成因同源）。
        *self.cached_layout.borrow_mut() = None;
        // `anim_rects` 按 component_id 存「动画覆盖矩形」，而 `ensure_content_widgets` 只重建
        // cached_widgets/map/interactive/anim_*，**不碰这张表**（常规路径的模板整体换掉时它已由
        // [`set_content_template`](Self::set_content_template) 清空）。增量档留着旧账 ⇒ 被摘除行腾出的
        // 编号会被下一轮同 id 的新行认领，那一行凭空画在动画终点上。按新账剪一遍即可。
        let alive: std::collections::HashSet<u64> = self.cached_widget_map.borrow().keys().copied().collect();
        self.anim_rects.borrow_mut().retain(|k, _| alive.contains(k));
        self.needs_full_redraw.set(true);
        true
    }

    /// **M106·X1**：内层建件的复用臂 —— 命中复用表就用旧实例（刷矩形 + 按指纹补推烘值），
    /// 未命中才走 `build` 建新件。表为空（所有常规路径）时与改造前逐字等价。
    ///
    /// 为什么不在此记指纹：那会让常规全量建件也为每个内层件分配一份账（本批次只省建件、不给
    /// 非增量路径加成本）——旧指纹由调用方从上一轮那棵已烘值的树现算后随表传进来。
    fn reuse_or_build(
        &self,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        build: impl FnOnce() -> Option<WidgetPtr>,
    ) -> Option<WidgetPtr> {
        use crate::component::widget::widget_trait::{apply_baked_attrs_if_changed, apply_widget_rect};
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let hit = self.inner_reuse.borrow().as_ref().and_then(|m| m.get(&component.id).cloned());
        let Some((w, prev)) = hit else { return build() };
        let Ok(mut g) = w.try_lock() else {
            // 锁不上 ⇒ 不能降级去建新件（那会把旧实例从账上抹掉、它的运行期态随之丢失），
            // 只能置失败位让整次增量作废。仍把旧实例交回去是为了不让 `ensure_content_widgets`
            // 中途拿到 `None` 而把子树跳空——调用方紧接着就回落整树重建，这份账会被整体覆盖。
            // ⚠ 正常情况下走不到这里：进入本方法前那道试锁预检已经把「有件被占着」的批次挡掉了，
            // 留着只兜预检与建件之间被背景线程插队那一线窗口。
            self.inner_reuse_failed.set(true);
            return Some(w);
        };
        apply_widget_rect(
            &mut **g,
            &LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x,
                y,
                width,
                height,
                children: Vec::new(),
            },
        );
        // 烘值只在不等时推（`Image::set_src` 一类方法型 setter 同值重推不幂等，A 阶段偏差 4）。
        apply_baked_attrs_if_changed(&mut **g, component, Some(&prev));
        drop(g);
        // 继承底色在建件期注入 ⇒ 复用件也补一次（行的祖先底色可能被改过，与全量档同口径）。
        let bg_map = self.inner_bg_map.borrow();
        crate::component::widget::widget_trait::apply_inherited_bg(&w, component, &bg_map);
        Some(w)
    }

    /// 内容区宽度：仅当垂直滚动条可见时扣除最右侧滚动条独占列，
    /// 否则铺满整个视口宽度（右侧顶格，不留无滚动条的空白带）。
    fn inner_width(&self) -> f32 {
        if self.scrollbar_column_reserved.get() {
            (self.width - SCROLLBAR_W).max(0.0)
        } else {
            self.width
        }
    }

    /// 检查光标是否在容器范围内（含滚动条列，确保点击滚动条能响应）
    pub fn is_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    /// **运行期设置网格底纹**：`step <= 0` 关闭；`color` 传 `None` = **保留现有点色**（含 DSL 声明值）。
    ///
    /// 与 DSL 声明等价，供设计器一类「工具条开关」在不动 .ui 的前提下即时点亮/关闭画布网格。
    /// 参数确有变化才失效位图缓存并强制整页重绘——网格只在**全量重绘路径**自绘（增量路径复用
    /// 上一帧像素、不重铺底色），故必须靠 `needs_full_redraw`` 把它拉回
    /// 全量路径，否则开关看着「按了没反应」。
    pub fn set_grid(&mut self, step: f32, color: Option<ColorStyle>) {
        let want_color = color.as_ref().map(|c| c.unwrap_or_color(GRID_DEFAULT_COLOR));
        // `color = None` 只改间距、不动点色；旧实现无条件 `grid_color = color` 会把 DSL 声明的
        // `grid-color` 一并抹成缺省灰（与函数自身的「传 None 不重写」注释相反）。
        let color_same = want_color.is_none() || want_color == self.grid_color.as_ref().map(|c| c.unwrap_or_color(GRID_DEFAULT_COLOR));
        if (self.grid_size - step).abs() < 0.01 && color_same {
            return;
        }
        self.grid_size = step;
        if want_color.is_some() {
            self.grid_color = color;
        }
        *self.grid_cache.borrow_mut() = None;
        self.needs_full_redraw.set(true);
    }

    /// **网格底纹自绘**（仅由全量重绘路径在容器底色之后调用一次）。
    ///
    /// 点阵按「内容区尺寸 + 间距 + 点色 + DPI」缓存为一张预乘 alpha 位图，命中即一次贴回，
    /// 免去每帧重建上千个矩形图元；后端不支持离屏光栅化时回退逐点直画（量小，仍可接受）。
    /// 网格锚定容器而非内容（不随 `scroll_offset` 位移），与设计工具画布的定底纹语义一致。
    fn render_grid(&self, render: &mut dyn Render, inner_w: f32) {
        if self.grid_size <= 0.0 || inner_w <= 0.0 || self.height <= 0.0 {
            return;
        }
        let color = self
            .grid_color
            .as_ref()
            .map(|cs| cs.unwrap_or_color(GRID_DEFAULT_COLOR))
            .unwrap_or(GRID_DEFAULT_COLOR);
        let sf = render.get_scale_factor();
        let key = format!(
            "{:.1}x{:.1}|{:.2}|{},{},{}|{sf:.3}",
            inner_w,
            self.height,
            self.grid_size,
            color.red,
            color.green,
            color.blue
        );
        let replay = self
            .grid_cache
            .borrow()
            .as_ref()
            .filter(|c| c.key == key)
            .map(|c| (c.width_px, c.height_px, c.premul_rgba.clone()));
        if let Some((bw, bh, arc)) = replay {
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(arc, bw, bh, self.x, self.y, inner_w, self.height)));
            return;
        }

        // 缓存未命中：在容器**局部坐标**生成点阵图元，交后端离屏烘焙成一张位图复用。
        let dots = grid_dots(inner_w, self.height, self.grid_size);
        if dots.is_empty() {
            return;
        }
        let style = || DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        let local: Vec<Shape> = dots
            .iter()
            .map(|(dx, dy)| {
                let rect = Rectangle::new(*dx as i32 - 1, *dy as i32 - 1, GRID_DOT_PX as i32, GRID_DOT_PX as i32);
                Shape::Rectangle(ShapeAttr(rect, style()))
            })
            .collect();
        if let Some(bmp) = render.rasterize_static_bitmap(&local, inner_w, self.height) {
            let premul = Arc::new(bmp.premul_rgba);
            *self.grid_cache.borrow_mut() = Some(CachedGrid {
                key,
                width_px: bmp.width,
                height_px: bmp.height,
                premul_rgba: Arc::clone(&premul),
            });
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(premul, bmp.width, bmp.height, self.x, self.y, inner_w, self.height)));
            return;
        }
        // 回退：后端无离屏捕获能力时逐点直画（平移到容器屏幕坐标）。
        for shape in local {
            render.draw_shape(shape.translate(self.x, self.y));
        }
    }

    /// 确保内容 widget 已创建（缓存，避免每帧重建）
    pub fn ensure_content_widgets(&self) {
        if !self.cached_widgets.borrow().is_empty() {
            return;
        }
        let template = match self.content_template.borrow().clone() {
            Some(t) => t,
            None => return,
        };
        // 命中检测所用几何必须与绘制时一致：render 走 calc_layout_positions，其根宽度
        // 为 inner_width()（已扣除滚动条独占列）。若这里用 self.width，match_parent 子项
        // 会按整宽计算，文本换行的自然高度随之改变，越靠下的组件 y 偏移累积越大，
        // 导致点击落在错误组件上（点击事件传播错乱）。统一使用 inner_width()。
        // 以本 ScrollView 自身底色为种子沿内容模板计算继承底色，供内部无显式底色 Label 注入
        {
            let seed = self.background_color.as_ref().and_then(|cs| match cs {
                // 渐变视为「非纯色」，不作为子件继承底色种子。
                ColorStyle::Color(c) => Some(crate::component::widget::label::BgSource::Explicit(*c)),
                _ => None,
            });
            let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(std::slice::from_ref(&template), seed, &mut bg_map);
            *self.inner_bg_map.borrow_mut() = bg_map;
        }
        let cached = self.collect_all_widgets(&template, self.x, self.y, self.inner_width(), self.height);
        let mut map = HashMap::new();
        for c in &cached {
            map.insert(c.template_id, c.widget.clone());
        }
        // 交互子集缓存：命中检测只遍历它。可交互判定 = 组件自身能力（Widget::is_interactive，
        // 如 Canvas）OR 旧有 tag 白名单（兼容既有组件，零回归）；新组件只需覆写 is_interactive 即自动纳入。
        let interactive: Vec<CachedWidget> = cached.iter()
            .filter(|c| Self::widget_is_interactive(&c.widget) || self.is_interactive_tag(&c.tag))
            .cloned()
            .collect();
        // 动画子集缓存：抽出 Loading / 不确定态 Progress / Carousel / SpriteAnimation /
        // PropertyAnimation / FrameAnimation / Video / Scene3D，供每帧 tick_animations 驱动（Carousel 自动播放、
        // 精灵逐帧、属性动画位移、帧动画 @triggered 冒泡、视频读取最新帧重绘、3D 自旋转）。
        // 携带 component_id 供帧动画事件源。
        let anim: Vec<(WidgetPtr, u64)> = cached.iter()
            .filter(|c| {
                if c.tag == "Loading" || c.tag == "Carousel" || c.tag == "SpriteAnimation"
                    || c.tag == "PropertyAnimation" || c.tag == "PathAnimation" || c.tag == "FrameAnimation" || c.tag == "Video"
                    || c.tag == "Timer"
                    || c.tag == "SwipeLayout" || c.tag == "BehaviorAnimation"
                    || (cfg!(feature = "3d") && c.tag == "Scene3D") {
                    return true;
                }
                // 嵌套 ScrollView：常驻登记于本容器 anim 集（不受采集瞬间 has_animation 约束）。
                // registry 的 tick 只扫顶层 widgets，内层 SV 的滚动惯性/缓动、内部 Scene3D/Loading
                // 等唯一驱动源是宿主 tick_animations 递归；若按采集瞬间 has_animation 过滤，空闲态
                // 内层不会被登记，则运行期滚轮/触屏/程序 animate_scroll_to 激活后无人推进、动画
                // 卡在第一帧。常驻登记后，是否需保持 LoadingTick 逐帧驱动交由 has_animation 递归判定，
                // 空闲宿主（含无动画嵌套 SV）在 Web 端仍能关闭计时器。
                if c.tag == "ScrollView"
                    && let Ok(w) = c.widget.lock()
                        && let Some(inner) = w.as_any().downcast_ref::<ScrollView>() {
                            inner.ensure_content_widgets();
                            return true;
                        }
                // 嵌套 List/Tree/Table/TextArea/RichEditor：同样常驻登记于本容器 anim 集（与嵌套
                // ScrollView 同构）。其滚动渐进/惯性唯一驱动源是宿主 tick_animations 递归；空闲时
                // 是否需保持 LoadingTick 逐帧驱动交由 has_animation 按 scroll_anim_active 判定。
                if c.tag == "List" || c.tag == "Tree" || c.tag == "Table"
                    || c.tag == "TextArea" || c.tag == "RichEditor" {
                    return true;
                }
                if c.tag == "Progress"
                    && let Ok(w) = c.widget.lock()
                        && let Some(p) = w.as_any().downcast_ref::<crate::component::widget::progress::Progress>() {
                            return p.indeterminate;
                        }
                false
            })
            .map(|c| (c.widget.clone(), c.template_id))
            .collect();
        // 绑定名→(component_id, 静态矩形) 映射：供 PropertyAnimation 按 target 名解析动画目标，
        // 并记录基准矩形以便每帧把插值写入 anim_rects 覆盖渲染位置。
        let mut targets: HashMap<String, (u64, f32, f32, f32, f32)> = HashMap::new();
        for c in &cached {
            if let Some(name) = &c.binding_name {
                targets.insert(name.clone(), (c.template_id, c.x, c.y, c.width, c.height));
            }
        }
        *self.cached_widgets.borrow_mut() = cached;
        *self.cached_widget_map.borrow_mut() = map;
        *self.interactive_widgets.borrow_mut() = interactive;
        *self.anim_children.borrow_mut() = anim;
        *self.anim_targets.borrow_mut() = targets;
        // 子控件集合已重建，拖拽候选缓存需失效
        *self.drag_candidates.borrow_mut() = None;
        *self.dirty_children.borrow_mut() = Vec::new();
        *self.hover_widget.borrow_mut() = None;
        // 内容件缓存重建（如回调尾部的 sync_view_data 增量重注）会把 hover 追踪清零；
        // 必须先给旧 MouseArea 补发 @mouseleave，否则视图级 hovered_index 永远停在最后
        // 悬停的卡片上（「进入 →」按钮与卡片背景卡在悬停态）。
        if let Some(old) = self.mouse_area_hover.take() {
            self.pending_events.borrow_mut().push(
                crate::event::event::Event::new(crate::event::event::EventType::MouseLeave, old));
        }
        *self.focused_child.borrow_mut() = None;
    }

    /// 计算/刷新布局（并更新 content_total_height），尺寸变化时自动重算
    fn prepare_layout(&self) {
        // 先判断是否需要重算，再克隆模板树：滚动时该方法会被反复调用，
        // 若每次都深克隆整棵内容组件树（含全部属性与子节点），会带来显著开销。
        let need_recalc = match &*self.cached_layout.borrow() {
            Some(layout) => {
                (layout.width - self.width).abs() > 1.0
                    || (layout.height - self.height).abs() > 1.0
                    // 容器原点变化（如切页后延迟布局把 ScrollView 移到最终位置）同样
                    // 使 positions/命中矩形整体平移，必须重算，否则点击命中停留在旧位置。
                    || (layout.origin_x - self.x).abs() > 0.5
                    || (layout.origin_y - self.y).abs() > 0.5
                    || layout.scrollbar_reserved != self.scrollbar_column_reserved.get()
            }
            None => true,
        };
        if !need_recalc {
            // 几何未变 → cached_layout 与命中矩形都已与当前几何一致，无需重算/重同步（高频滚动/悬停避免 O(n)）。
            return;
        }
        let template = match self.content_template.borrow().clone() {
            Some(t) => t,
            None => return,
        };
        let extent = |positions: &Vec<(f32, f32, f32, f32, u64)>| -> (f32, f32) {
            // 内容总高度 = 最底部叶子底部 - 容器顶部；
            // 内容总宽度 = 最右侧叶子右缘 - 容器左缘（含水平滚动判断），不含滚动偏移。
            let mut max_bottom = self.y;
            let mut max_right = self.x;
            for &(x, y, w, h, _id) in positions {
                max_bottom = max_bottom.max(y + h);
                max_right = max_right.max(x + w);
            }
            ((max_bottom - self.y).max(0.0), (max_right - self.x).max(0.0))
        };
        // 先按全宽布局：内容未溢出时无需垂直滚动条，内容区铺满视口、右侧顶格。
        self.scrollbar_column_reserved.set(false);
        let mut positions = self.calc_layout_positions(&template);
        let (mut total_h, mut total_w) = extent(&positions);
        // 仅当内容确实纵向溢出、需要垂直滚动条时，才让出右侧滚动条独占列并重排；
        // 若让出后反而放得下（宽度变化引起换行减少等），回退全宽，
        // 保证 scrollbar_reserved 与 scrollbar_geometry().is_some() 严格一致。
        if total_h > self.height && self.height > 0.0 {
            self.scrollbar_column_reserved.set(true);
            let narrowed = self.calc_layout_positions(&template);
            let (nh, nw) = extent(&narrowed);
            if nh > self.height {
                positions = narrowed;
                total_h = nh;
                total_w = nw;
            } else {
                self.scrollbar_column_reserved.set(false);
            }
        }
        self.content_total_height.set(total_h);
        self.content_total_width.set(total_w);
        *self.cached_layout.borrow_mut() = Some(CachedLayout {
            width: self.width,
            height: self.height,
            origin_x: self.x,
            origin_y: self.y,
            scrollbar_reserved: self.scrollbar_column_reserved.get(),
            positions,
        });
        // 布局已刷新：把命中缓存矩形同步到权威 positions，避免与绘制脱节。
        self.sync_hit_geometry();
        // 注：scroll_offset 的收紧在 &mut 方法（handle_scroll/handle_thumb_drag/track_click）中处理
    }

    /// 将交互/缓存子组件的矩形 (x,y,width,height) 同步到权威布局 cached_layout.positions。
    ///
    /// 命中缓存 interactive_widgets/cached_widgets 由 ensure_content_widgets 一次性建立，
    /// 其几何取的是「建立当时」的容器 x/y/inner_width/height；若 ScrollView 的最终布局
    /// 在其之后才确定（切页后延迟布局、窗口 resize），绘制会走重算的 cached_layout 而命中
    /// 仍用旧矩形，表现为点击命中到上一个组件（串一个身位）。此处仅按 template_id 更新
    /// 矩形数值，绝不重建 widget（保留 CheckBox/Select/Input 等内部状态）。
    fn sync_hit_geometry(&self) {
        let layout_guard = self.cached_layout.borrow();
        let positions: &Vec<(f32, f32, f32, f32, u64)> = match &*layout_guard {
            Some(l) => &l.positions,
            None => return,
        };
        // 复用一次性构建的 id->矩形映射，避免对每个缓存项在 positions 中线性查找。
        let mut map: HashMap<u64, (f32, f32, f32, f32)> = HashMap::with_capacity(positions.len());
        for &(x, y, w, h, id) in positions {
            map.insert(id, (x, y, w, h));
        }
        {
            let mut iw = self.interactive_widgets.borrow_mut();
            for c in iw.iter_mut() {
                if let Some(&(x, y, w, h)) = map.get(&c.template_id) {
                    c.x = x;
                    c.y = y;
                    c.width = w;
                    c.height = h;
                }
            }
        }
        let mut cw = self.cached_widgets.borrow_mut();
        for c in cw.iter_mut() {
            if let Some(&(x, y, w, h)) = map.get(&c.template_id) {
                c.x = x;
                c.y = y;
                c.width = w;
                c.height = h;
            }
        }
        // 子组件矩形可能随布局更新，拖拽候选缓存与命中无关但一并失效以防陈旧几何。
        *self.drag_candidates.borrow_mut() = None;
    }

    /// 把动画后的尺寸写回内容模板中 id==cid 组件的指定属性（height/width），供 BehaviorAnimation
    /// 触发真实重排：prepare_layout 会按新属性重算布局，使目标下方兄弟节点补位（如顶栏折叠时
    /// 下方内容上移）。返回是否命中组件并写入（未命中时调用方回退到 anim_rects 覆盖矩形）。
    fn set_template_size_attr(&self, cid: u64, key: &str, val: f32) -> bool {
        let mut tpl = self.content_template.borrow_mut();
        match tpl.as_mut() {
            Some(root) => match find_component_mut(root, cid) {
                Some(c) => {
                    c.attributes.insert(key.to_string(), AttrValue::Number(val, Some("px".to_string())));
                    true
                }
                None => false,
            },
            None => false,
        }
    }

    /// 穿透式解析 source：按 binding 名（DSL `id`）在本容器内容子树读取采集量。
    /// 先查本容器 `anim_targets`（含作为叶子登记的嵌套 ScrollView 自身）；未命中则递归进入
    /// 内容里的每个嵌套 ScrollView 询问其内部子件（内层子件不在本容器扁平集合中）。
    /// 使 BehaviorAnimation 的 source 可跨 ScrollView 嵌套边界解析（同级组件的子孙亦可命中）。
    pub fn read_source_by_binding(
        &self,
        name: &str,
        sp: crate::component::widget::behavior_animation::SourceProperty,
    ) -> Option<f32> {
        use crate::component::widget::behavior_animation::read_source_value;
        // 本容器命中：直接读源控件采集量。
        if let Some((cid, _, _, _, _)) = self.anim_targets.borrow().get(name).cloned()
            && let Some(wp) = self.cached_widget_map.borrow().get(&cid).cloned()
                && let Ok(g) = wp.lock() {
                    return Some(read_source_value(&**g, sp));
                }
        // 穿透：递归内层 ScrollView（先确保其子件集合已构建，再在其作用域内查同名 binding）。
        let inners: Vec<WidgetPtr> = self
            .cached_widgets
            .borrow()
            .iter()
            .filter(|c| c.tag == "ScrollView")
            .map(|c| c.widget.clone())
            .collect();
        for wp in inners {
            if let Ok(g) = wp.lock()
                && let Some(inner) = g.as_any().downcast_ref::<ScrollView>() {
                    inner.ensure_content_widgets();
                    if let Some(v) = inner.read_source_by_binding(name, sp) {
                        return Some(v);
                    }
                }
        }
        None
    }

    /// 穿透式应用 target：按 binding 名把 BehaviorAnimation 的目标属性写回。
    /// 命中本容器则本地写回/覆盖；否则递归进入嵌套 ScrollView，在其自身作用域内应用
    /// （内层负责回写自身模板属性、失效自身布局、覆盖自身 anim_rects），并把该内层
    /// ScrollView 标脏 + 置整容器重绘，使内层重排结果冒泡到宿主绘制。返回是否命中并应用。
    pub fn apply_target_by_binding(
        &self,
        name: &str,
        tp: crate::component::widget::behavior_animation::TargetProperty,
        val: f32,
    ) -> bool {
        // 本容器命中。
        if let Some((cid, bx, by, bw, bh)) = self.anim_targets.borrow().get(name).cloned() {
            self.apply_target_local(ApplyTargetLocalArgs { cid, bx, by, bw, bh, tp, new_val: val });
            return true;
        }
        // 穿透内层 ScrollView。
        let inners: Vec<WidgetPtr> = self
            .cached_widgets
            .borrow()
            .iter()
            .filter(|c| c.tag == "ScrollView")
            .map(|c| c.widget.clone())
            .collect();
        for wp in inners {
            let hit = if let Ok(g) = wp.lock() {
                if let Some(inner) = g.as_any().downcast_ref::<ScrollView>() {
                    inner.ensure_content_widgets();
                    inner.apply_target_by_binding(name, tp.clone(), val)
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                // 内层已在其作用域写回并置内层 needs_full_redraw；宿主标脏该内层子件区域以触发重绘。
                self.mark_child_dirty(&wp);
                self.needs_full_redraw.set(true);
                return true;
            }
        }
        false
    }

    /// 在本容器作用域内把 target 属性写回：Height/Width 走模板属性回写 + 布局失效触发重排
    /// （下方兄弟补位），X/Y/Opacity 走 anim_rects 覆盖矩形（仅改自身渲染矩形）。置整容器重绘。
    fn apply_target_local(&self, args: ApplyTargetLocalArgs) {
    let ApplyTargetLocalArgs { cid, bx, by, bw, bh, tp, new_val } = args;
        use crate::component::widget::behavior_animation::TargetProperty as TP;
        // Height/Width 与任意数值属性（Custom）均走「模板属性回写 + 布局失效重排」：
        // set_template_size_attr 按属性名把数值写回内容模板对应组件的 attribute，重建时工厂读取新值，
        // 从而让 rotation / font-size / border-radius / value 等区间范围值属性同样被联动。
        let reflow_key: Option<String> = match tp {
            TP::Height => Some("height".to_string()),
            TP::Width => Some("width".to_string()),
            TP::Custom(ref name) => Some(name.clone()),
            _ => None,
        };
        let did_reflow = match reflow_key.as_deref() {
            Some(key) => self.set_template_size_attr(cid, key, new_val),
            None => false,
        };
        if did_reflow {
            self.cached_layout.replace(None);
        } else {
            // 未命中模板（无内容模板可回写）或纯渲染属性：退回覆盖矩形，仅改自身渲染矩形。
            let rect = match tp {
                TP::X => (new_val, by, bw, bh),
                TP::Y => (bx, new_val, bw, bh),
                TP::Width => (bx, by, new_val, bh),
                TP::Height => (bx, by, bw, new_val),
                TP::Opacity | TP::Custom(_) => (bx, by, bw, bh),
            };
            self.anim_rects.borrow_mut().insert(cid, rect);
        }
        self.needs_full_redraw.set(true);
    }

    /// 递归收集容器模板中的所有叶子子组件（交互+非交互），缓存避免每帧 create_widget
    fn collect_all_widgets(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<CachedWidget> {
        let mut widgets = Vec::new();

        // 通用显隐位 `hidden: true`：整个子树不创建、不渲染（级联），直接返回空。
        // 宿主布局循环另行跳过 hidden 子项的 offset 推进，以实现不占位。
        if huiyu_gui_ui::tree::locate::is_hidden_component(template) {
            return widgets;
        }

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            // 带背景/边框的容器：先创建自身 widget（绘制底色/边框，落在子组件之下），再递归子组件。
            // 否则 ScrollView 内容里的容器背景不会绘制（卡片背景"透明"），与 GridLayout 同源。
            if self.container_has_visual(template)
                && let Some(w) = self.create_single_widget(template, x, y, width, height) {
                    widgets.push(CachedWidget {
                        template_id: template.id,
                        tag: template.tag.clone(),
                        widget: w,
                        click_handler: None,
                        binding_name: crate::component::widget::widget_trait::component_dsl_id(template),
                        x, y, width, height,
                    });
                }
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_y, child_w, child_h, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, child_x, child_y, child_w, child_h));
            }
        } else if template.tag == "VLayout" {
            // 带背景/边框的容器：先创建自身 widget（绘制底色/边框，落在子组件之下），再递归子组件。
            if self.container_has_visual(template)
                && let Some(w) = self.create_single_widget(template, x, y, width, height) {
                    widgets.push(CachedWidget {
                        template_id: template.id,
                        tag: template.tag.clone(),
                        widget: w,
                        click_handler: None,
                        binding_name: crate::component::widget::widget_trait::component_dsl_id(template),
                        x, y, width, height,
                    });
                }
            // 读取容器内边距，把子项排进 [x+pl, y+pt]、宽 (width-pl-pr) 的内容盒内，
            // 与主布局引擎 locate.rs 语义一致（此前内部布局忽略 padding，页面声明的
            // padding 在滚动容器内失效，内容紧贴左/上边缘）。
            for (cx, cy, cw, ch, child) in
                self.calc_vlayout_child_positions(template, x, y, width, height)
            {
                widgets.extend(self.collect_all_widgets(child, cx, cy, cw, ch));
            }
        } else if template.tag == "GridLayout" {
            // 网格容器：先创建自身（绘制背景/边框），再按列数行优先排列并递归创建子组件（叠于其上）
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler: None,
                    binding_name: crate::component::widget::widget_trait::component_dsl_id(template),
                    x, y, width, height,
                });
            }
            let child_positions = self.calc_grid_child_positions(template, x, y, width, height);
            for (cx, cy, cw, ch, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, cx, cy, cw, ch));
            }
        } else if layout_util::is_stack_family(&template.tag) {
            // 叠放族（FrameLayout 全叠 · StackLayout 只叠当前页）此前在本白名单里**没有分支**
            // ⇒ 一路掉到下面的叶子分支：只建容器自身 widget（背景/虚线边框照画），其页子件**一个都不建**
            // （桌面腿实测「StackLayout 一页都不渲染」的根因；`current` 的折叠语义本身没问题）。
            // 落位口径与主引擎 `locate::calculate_box_layout` 同源，见 [`layout_util::stack_child_positions`]。
            if self.container_has_visual(template)
                && let Some(w) = self.create_single_widget(template, x, y, width, height) {
                    widgets.push(CachedWidget {
                        template_id: template.id,
                        tag: template.tag.clone(),
                        widget: w,
                        click_handler: None,
                        binding_name: crate::component::widget::widget_trait::component_dsl_id(template),
                        x, y, width, height,
                    });
                }
            let child_positions = self.calc_stack_child_positions(template, x, y, width, height);
            for (cx, cy, cw, ch, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, cx, cy, cw, ch));
            }
        } else if template.tag == "Badge" {
            // Badge 包裹子组件（内容 + 右上角标记）：叶子分支的空 children 布局会导致
            // Badge 工厂拿不到子布局、内容不渲染，故此处为其递归构造子布局树再创建
            let layout = self.build_badge_layout(template, x, y, width, height);
            // M106·X1：Badge 走的是 `create_widget` 而不是 `create_single_widget`，故复用臂在此单独接一次
            //（否则内层增量刷新时 Badge 每轮被重造，丢掉它的展开/计数态）。
            if let Some(w) = self.reuse_or_build(template, x, y, width, height, || {
                let w = crate::component::widget::widget_trait::create_widget(template, &layout, 1.0);
                // Badge 内部子 Label 不进 registry，须经 apply_inherited_bg 走 Badge 特例注入继承底色。
                if let Some(w) = &w {
                    let bg_map = self.inner_bg_map.borrow();
                    crate::component::widget::widget_trait::apply_inherited_bg(w, template, &bg_map);
                }
                w
            }) {
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler: None,
                    binding_name: crate::component::widget::widget_trait::component_dsl_id(template),
                    x, y, width, height,
                });
            }
        } else if template.tag == "Form" {
            // Form：本身无 widget（透明容器），纵向堆叠其 FormItem 行；每个 FormItem 生成
            // 自身 widget（渲染标签/必填星号/错误提示）并把字段子控件排到 label 右侧/下方的内容区。
            // 主布局引擎能正确处理，但 ScrollView 内容模板走此内部布局，若不特判则 Form 会落入
            // 叶子分支（create_widget 返回 None）导致整个表单及其子控件被丢弃（表现为表单页空白）。
            let (pl, pt, pr, _pb) = layout_util::padding(template);
            let content_x = x + pl;
            let content_w = (width - pl - pr).max(0.0);
            let space = layout_util::attr_px(template, "space").unwrap_or(0.0);
            // hidden 行不创建、不占位、也不占 gap（与 compute_natural_height 的 Form 分支同口径）。
            let children = layout_util::visible_children(template);
            let mut child_y = y + pt;
            for (placed, child) in children.iter().enumerate() {
                let child = *child;
                // 相邻行之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）。
                if placed > 0 {
                    child_y += space;
                }
                if child.tag == "FormItem" {
                    let (row_h, (fx, fy, fw, fh)) = self.form_item_geom(template, child, content_x, child_y, content_w);
                    if let Some(w) = self.create_single_widget(child, content_x, child_y, content_w, row_h) {
                        // 继承 Form 的 label-width / label-position（未经 propagate_form_attrs）
                        if let Ok(mut fl) = w.lock() {
                            let lw = self.get_attr_px(child, "label-width")
                                .or_else(|| self.get_attr_px(template, "label-width"))
                                .unwrap_or(80.0);
                            fl.set_attr("label-width", &lw.to_string());
                            if let Some(lp) = self.get_attr_str(child, "label-position")
                                .or_else(|| self.get_attr_str(template, "label-position"))
                            {
                                fl.set_attr("label-position", &lp);
                            }
                        }
                        widgets.push(CachedWidget {
                            template_id: child.id,
                            tag: child.tag.clone(),
                            widget: w,
                            click_handler: None,
                            binding_name: crate::component::widget::widget_trait::component_dsl_id(child),
                            x: content_x, y: child_y, width: content_w, height: row_h,
                        });
                    }
                    if let Some(field) = child.children.iter().find(|c| c.tag != "Popup" && c.tag != "Dialog" && !huiyu_gui_ui::tree::locate::is_hidden_component(c)) {
                        widgets.extend(self.collect_all_widgets(field, fx, fy, fw, fh));
                    }
                    child_y += row_h;
                } else {
                    let ch = self.compute_natural_height(child, content_w);
                    widgets.extend(self.collect_all_widgets(child, content_x, child_y, content_w, ch));
                    child_y += ch;
                }
            }
        } else if template.tag == "PathLayout" {
            // 容器自身无渲染（子件沿声明式路径分布、各自建独立 widget）。
            // 与主布局引擎 locate.rs 同源特判，否则落入叶子分支只建空的容器、子件被丢弃（表现为路径区域空白）。
            for (cx, cy, cw, ch, child) in self.calc_path_child_positions(template, x, y, width, height) {
                widgets.extend(self.collect_all_widgets(child, cx, cy, cw, ch));
            }
        } else {
            // 叶子组件：创建并缓存
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                // 嵌套 ScrollView：写入其 component.id，使内层滚动也能冒泡 @scroll
                // （内层不在 registry 顶层，其 @scroll 回调按 component.id 注册，事件源须一致）。
                if template.tag == "ScrollView"
                    && let Ok(mut sw) = w.lock()
                        && let Some(inner) = sw.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                            inner.self_id = template.id;
                        }
                let click_handler = template.attributes.get("@click")
                    .and_then(|v| match v {
                        AttrValue::String(s) => Some(s.clone()),
                        _ => None,
                    });
                let binding_name = crate::component::widget::widget_trait::component_dsl_id(template);
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler,
                    binding_name,
                    x, y, width, height,
                });
            }
        }

        widgets
    }

    /// 为 Badge 递归构造布局子树（ScrollView 内部收集时使用）
    /// 子组件 match_parent 时填满 Badge 区域，否则取 px 尺寸置于区域原点；
    /// Badge 工厂按 (component.children, layout.children) zip 收集内部子组件
    fn build_badge_layout(&self, component: &Component, x: f32, y: f32, width: f32, height: f32) -> huiyu_gui_ui::tree::locate::LayoutResult {
        use huiyu_gui_ui::tree::locate::LayoutResult;
        let mut child_layouts = Vec::new();
        for child in &component.children {
            let cw = if self.is_match_parent(child, "width") {
                width
            } else {
                self.get_attr_px(child, "width").unwrap_or(width)
            };
            let ch = if self.is_match_parent(child, "height") {
                height
            } else {
                self.get_attr_px(child, "height").unwrap_or(height)
            };
            child_layouts.push(self.build_badge_layout(child, x, y, cw, ch));
        }
        LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: child_layouts,
        }
    }

    /// 计算模板中所有叶子组件的布局位置
    fn calc_layout_positions(&self, template: &Component) -> Vec<(f32, f32, f32, f32, u64)> {
        let mut positions = Vec::new();
        self.collect_layout_positions(template, self.x, self.y, self.inner_width(), self.height, &mut positions);
        positions
    }

    /// 递归收集布局位置
    fn collect_layout_positions(&self, template: &Component, x: f32, y: f32, width: f32, height: f32, positions: &mut Vec<(f32, f32, f32, f32, u64)>) {
        // hidden 子树：不采集任何位置（与 collect_all_widgets 同源，保证绘制/命中/extent 口径一致）。
        if huiyu_gui_ui::tree::locate::is_hidden_component(template) {
            return;
        }
        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            // 与 collect_all_widgets 同源：带背景/边框的容器自身矩形先入列（先绘制作底），再子组件。
            if self.container_has_visual(template) {
                positions.push((x, y, width, height, template.id));
            }
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            let mut max_bottom = y;
            for (child_x, child_y, child_w, child_h, child) in &child_positions {
                // extent 口径必须跟随子件**实际落位** y：交叉轴对齐生效后若仍按行顶 `y` 算
                // 下边界，滚动范围会比绘制短一截（`bottom` 对齐的子件被切掉且拖不到）。
                let cb = child_y + *child_h;
                if cb > max_bottom {
                    max_bottom = cb;
                }
                self.collect_layout_positions(child, *child_x, *child_y, *child_w, *child_h, positions);
            }
            // 透明容器尾随 padding-bottom 无人承载：补零高度标记计入 extent（详见 VLayout 分支注释）。
            if !self.container_has_visual(template) {
                let pb = self.get_container_padding(template).3;
                positions.push((x, max_bottom + pb, width, 0.0, template.id));
            }
        } else if template.tag == "VLayout" {
            // 与 collect_all_widgets 同源：带背景/边框的容器自身矩形先入列（先绘制作底），再子组件。
            if self.container_has_visual(template) {
                positions.push((x, y, width, height, template.id));
            }
            // 与 collect_all_widgets 保持同源：padding/space/hidden 同一套口径出同一套几何，
            // 绘制与命中才不会错位。
            let pt = layout_util::padding(template).1;
            let mut max_bottom = y + pt;
            for (cx, cy, cw, ch, child) in
                self.calc_vlayout_child_positions(template, x, y, width, height)
            {
                max_bottom = max_bottom.max(cy + ch);
                self.collect_layout_positions(child, cx, cy, cw, ch, positions);
            }
            // 透明容器（无 background/border）不建自身矩形，最后一个叶子底边之后的
            // padding-bottom 就没有任何条目承载，prepare_layout 聚合的内容 extent 会丢失
            // 尾随 padding（表现为去掉背景色后 padding-bottom 滚动区域变 0）。补一个
            // 零高度标记矩形仅参与 extent 统计：它无对应 widget，绘制按 cached_widget_map
            // id 未命中自然跳过、命中同步同理；有视觉容器禁用此标记——其真实矩形已入列，
            // 同 id 零高度条目会在 sync_hit_geometry 的 HashMap 中覆盖它、压扁命中区。
            if !self.container_has_visual(template) {
                positions.push((x, max_bottom + layout_util::padding(template).3, width, 0.0, template.id));
            }
        } else if template.tag == "GridLayout" {
            // 与 collect_all_widgets 一致：容器自身矩形先入列（背在子组件之下先绘制），再子组件网格位
            positions.push((x, y, width, height, template.id));
            let child_positions = self.calc_grid_child_positions(template, x, y, width, height);
            for (cx, cy, cw, ch, child) in child_positions {
                self.collect_layout_positions(child, cx, cy, cw, ch, positions);
            }
        } else if layout_util::is_stack_family(&template.tag) {
            // 与 collect_all_widgets 同源（命中/extent 半边）：叠放族自身矩形先入列作底，
            // 再按同一套叠放几何递归子件 ⇒ 绘制矩形与命中矩形才不会错格。透明叠放容器（无背景/边框）
            // 不建自身矩形，补零高度标记承载尾随 padding-bottom（同 VLayout 分支的说明）。
            if self.container_has_visual(template) {
                positions.push((x, y, width, height, template.id));
            }
            let mut max_bottom = y;
            for (cx, cy, cw, ch, child) in self.calc_stack_child_positions(template, x, y, width, height) {
                max_bottom = max_bottom.max(cy + ch);
                self.collect_layout_positions(child, cx, cy, cw, ch, positions);
            }
            if !self.container_has_visual(template) {
                let pb = layout_util::padding(template).3;
                positions.push((x, max_bottom + pb, width, 0.0, template.id));
            }
        } else if template.tag == "Form" {
            // 与 collect_all_widgets 同源：Form 透明（本身无 widget），逐 FormItem 行落位，字段子控件排入内容区。
            let (pl, pt, pr, pb) = self.get_container_padding(template);
            let content_x = x + pl;
            let content_w = (width - pl - pr).max(0.0);
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            let n = template.children.len();
            let mut child_y = y + pt;
            for (i, child) in template.children.iter().enumerate() {
                // hidden 子项：不创建、不推进 child_y（不占位）。
                if huiyu_gui_ui::tree::locate::is_hidden_component(child) {
                    continue;
                }
                if child.tag == "FormItem" {
                    let (row_h, (fx, fy, fw, fh)) = self.form_item_geom(template, child, content_x, child_y, content_w);
                    positions.push((content_x, child_y, content_w, row_h, child.id));
                    if let Some(field) = child.children.iter().find(|c| c.tag != "Popup" && c.tag != "Dialog" && !huiyu_gui_ui::tree::locate::is_hidden_component(c)) {
                        self.collect_layout_positions(field, fx, fy, fw, fh, positions);
                    }
                    child_y += row_h + if i + 1 < n { space } else { 0.0 };
                } else {
                    let ch = self.compute_natural_height(child, content_w);
                    self.collect_layout_positions(child, content_x, child_y, content_w, ch, positions);
                    child_y += ch + if i + 1 < n { space } else { 0.0 };
                }
            }
            // Form 恒透明无自身 widget，尾随 padding-bottom 用零高度标记计入 extent（同 VLayout）。
            positions.push((x, child_y + pb, width, 0.0, template.id));
        } else if template.tag == "PathLayout" {
            // 与 collect_all_widgets 同源：子件沿路径分布，绘制与命中用同一套几何。
            for (cx, cy, cw, ch, child) in self.calc_path_child_positions(template, x, y, width, height) {
                self.collect_layout_positions(child, cx, cy, cw, ch, positions);
            }
        } else {
            // 叶子组件
            positions.push((x, y, width, height, template.id));
        }
    }

    /// 创建单个 widget
    fn create_single_widget(&self, component: &Component, x: f32, y: f32, width: f32, height: f32) -> Option<WidgetPtr> {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        // M106·X1：内层增量刷新时先走复用臂（表为空即直落下面的建新件，常规路径零差异）。
        self.reuse_or_build(component, x, y, width, height, || {
            let layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x, y, width, height,
                children: Vec::new(),
            };
            let widget = create_widget(component, &layout, 1.0);
            // 无显式底色的内部 Label 注入继承底色（映射由 ensure_content_widgets 以本容器底色播种算出）
            if let Some(w) = &widget {
                let bg_map = self.inner_bg_map.borrow();
                crate::component::widget::widget_trait::apply_inherited_bg(w, component, &bg_map);
            }
            widget
        })
    }

    /// 通过 component id 在缓存中查找 widget 实例
    /// 用于外部（如数据绑定）查找 ScrollView 内部的 List/Tree/Table 等组件
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        if let Some(widget_ptr) = self.cached_widget_map.borrow().get(&widget_id) {
            return Some(widget_ptr.clone());
        }
        // 缓存为空，先创建再查找
        self.ensure_content_widgets();
        self.cached_widget_map.borrow().get(&widget_id).cloned()
    }

    /// 返回内部所有缓存子组件的 (template_id, widget) 列表。
    /// 供 registry 在重建（resize/reload）前收集内部 Select/RadioGroup 的选项与状态，
    /// 否则内部组件不在顶层 widgets 中，其数据绑定会在重建后丢失。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.ensure_content_widgets();
        self.cached_widget_map.borrow().iter().map(|(id, w)| (*id, w.clone())).collect()
    }

    /// 查找拖拽候选（Splitter / Slider），结果缓存。
    ///
    /// 拖拽处理每次鼠标移动都要确认"是否有组件正在拖拽"，若遍历全部交互组件
    /// 逐个 downcast，在整页内容较多时开销明显；候选通常只有 0~2 个。
    ///
    /// 白名单必须涵盖一切自述拖拽态的组件：Table 被放进 ScrollView（典型如组件示例
    /// 右侧插槽）后，其滚动条拖拽只能经此处候选名单 + handle_content_drag 转发；
    /// 漏登记的表现是“看得见滚动条却拖不动”，因为内部组件不在顶层 widgets 中。
    fn find_drag_candidates(&self) -> Vec<WidgetPtr> {
        if let Some(cached) = self.drag_candidates.borrow().as_ref() {
            return cached.clone();
        }
        // 白名单同样须含 SwipeLayout：其水平跟手拖拽（handle_mouse_drag）与抬起吸附
        // （handle_mouse_release）只能经此处候选名单驱动的 handle_content_drag/释放转发；
        // 漏登记表现为「滑动列表拖不动、松手不回弹」，因内部 SwipeLayout 不在顶层 widgets。
        let candidates: Vec<WidgetPtr> = self.interactive_widgets.borrow().iter()
            .filter(|c| c.tag == "Splitter" || c.tag == "Slider" || c.tag == "Input" || c.tag == "InputNumber" || c.tag == "TextArea" || c.tag == "RichEditor" || c.tag == "Tab" || c.tag == "Table" || c.tag == "Scene3D" || c.tag == "SwipeLayout")
            .map(|c| c.widget.clone())
            .collect();
        *self.drag_candidates.borrow_mut() = Some(candidates.clone());
        candidates
    }

    /// 查询组件自身是否声明为可交互（Widget::is_interactive）。锁获取失败时保守返回 false。
    /// 与 `is_interactive_tag` 互补：前者是组件能力声明（新组件首选），后者是旧有类型白名单。
    fn widget_is_interactive(widget: &WidgetPtr) -> bool {
        widget.lock().map(|w| w.is_interactive()).unwrap_or(false)
    }

    fn is_interactive_tag(&self, tag: &str) -> bool {
        matches!(tag,
            "Splitter" | "Slider" | "Calendar" | "Collapse" |
            "List" | "Tree" | "Table" | "CheckBox" | "Switch" |
            // GridView：与 List 同族的数据组件，需进内层交互集合才收得到按下/悬停/滚轮转发
            "GridView" |
            "RadioGroup" | "Input" | "InputNumber" | "TextArea" | "RichEditor" | "Select" | "Button" | "Badge" | "DatePicker" | "ColorPicker" | "Cascader" | "TreeSelect" | "Tab" | "Tooltip" |
            // Carousel：箭头/指示点点击切换；ScrollView：嵌套滚动容器点击/滚轮转发
            "Carousel" | "ScrollView" |
            // MouseArea：内容区透明覆盖层，需进入交互集合以捕获按下/单击/悬停进入离开
            "MouseArea" |
            // MenuBar：顶级菜单点击展开下拉（Overlay 冒泡）；ToolBar：按钮点击冒泡 @click
            "MenuBar" | "ToolBar" |
            // Dropdown：触发按钮点击展开/收起菜单面板（Overlay 冒泡）
            "Dropdown" |
            // Upload：点击整个上传区域调起原生图片选择器（组件自包含，无需 @click 回调）
            "Upload" |
            // Pagination：页数卡片/跳转子/每页条数 chips 点击冒泡 @change/@sizechange
            "Pagination" |
            // Scene3D（仅 3d 构建存在）：orbit 拖拽旋转按下命中；非 3d 构建不会出现该标签，无副作用
            "Scene3D" |
            // FloatLayout：非模态悬浮窗（浮层组件，Overlay 渲染），命中转发交由 registry 下钻
            "FloatLayout"
        )
    }

    /// F1：查询 comp_id 对应子组件在滚动条带帧是否需要强制重绘重收集：
    /// 直接 Scene3D，或内含 Scene3D 的嵌套 ScrollView。后者若不被重 render，
    /// present 侧 REFRESH 整体替换会丢掉其视口 quad，表现为 3D 画面消失只剩
    /// navy 占位底色；非 3d 构建组件类型不存在，调用点均以 cfg 门控。
    #[cfg(feature = "3d")]
    fn needs_3d_recollect(cached: &HashMap<u64, WidgetPtr>, comp_id: u64) -> bool {
        cached.get(&comp_id).map(|wp| {
            wp.lock()
                .map(|w| {
                    if w.as_any()
                        .downcast_ref::<crate::component::widget::scene3d::Scene3D>()
                        .is_some()
                    {
                        return true;
                    }
                    if let Some(sv) = w.as_any().downcast_ref::<ScrollView>() {
                        return sv.contains_scene3d();
                    }
                    false
                })
                .unwrap_or(false)
        }).unwrap_or(false)
    }

    /// F1：递归查询嵌套 ScrollView 内部子件集是否含 Scene3D（条带旁路判定用）。
    /// 宿主 ensure_content_widgets 已递归构建内层子件集；若仍空（未初始化）
    /// 则回退补建一次，保证旁路判定不因时序缺漏内层视口。
    #[cfg(feature = "3d")]
    pub(crate) fn contains_scene3d(&self) -> bool {
        if self.cached_widgets.borrow().is_empty() && self.content_template.borrow().is_some() {
            self.ensure_content_widgets();
        }
        for c in self.cached_widgets.borrow().iter() {
            if c.tag == "Scene3D" {
                return true;
            }
            if c.tag == "ScrollView" {
                if let Ok(w) = c.widget.lock() {
                    if let Some(inner) = w.as_any().downcast_ref::<ScrollView>() {
                        if inner.contains_scene3d() {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// F1：嵌套 ScrollView 整体滚出视口/被跳过时，为其内部全部 Scene3D 注册 hidden
    /// 清位项（含再层嵌套递归），否则旧姿态 quad 悬窗残留。
    #[cfg(feature = "3d")]
    pub(crate) fn note_hidden_inner_scene3d(&self, window_id: u64) {
        for c in self.cached_widgets.borrow().iter() {
            if c.tag == "Scene3D" {
                if let Ok(w) = c.widget.lock() {
                    if let Some(s3d) = w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>() {
                        s3d.collect_hidden_viewport(window_id);
                    }
                }
            } else if c.tag == "ScrollView" {
                if let Ok(w) = c.widget.lock() {
                    if let Some(inner) = w.as_any().downcast_ref::<ScrollView>() {
                        inner.note_hidden_inner_scene3d(window_id);
                    }
                }
            }
        }
    }

    /// F1：Scene3D 完全滚出视口（绘制循环跳过）时向收集器注册 hidden 零尺寸清位项：
    /// 本帧收集器非空 → present 侧缓存整组刷新，清除旧姿态 quad 的合成残留。
    /// 子件为嵌套 ScrollView 时下沉到其内部 Scene3D 逐个清位。
    #[cfg(feature = "3d")]
    fn note_hidden_scene3d(cached: &HashMap<u64, WidgetPtr>, comp_id: u64, window_id: u64) {
        if let Some(wp) = cached.get(&comp_id) {
            if let Ok(w) = wp.lock() {
                if let Some(s3d) = w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>() {
                    s3d.collect_hidden_viewport(window_id);
                } else if let Some(sv) = w.as_any().downcast_ref::<ScrollView>() {
                    sv.note_hidden_inner_scene3d(window_id);
                }
            }
        }
    }

    // ======================== 滚动条 ========================

    /// 滚动条宿主右边缘 x：viewport_width > 0 **且本容器确实贴到窗口右缘**时取窗口最右边缘
    /// （整页最外层统一管理），否则回退到组件自身右边缘（兼容嵌套/非最外层场景）。
    ///
    /// 「贴到右缘」这一半条件是必须的：registry 会把 viewport_width 告知**每一个**进入脏集
    /// 的 ScrollView（含页面里非最右列、甚至被收起成 0px 宽的容器，如设计器工作台的预览插槽）。
    /// 无条件外挂就会把滚动条独占列画到窗口右缘，用**自身底色**铺出一条不属于本容器的浅色
    /// 竖带，与真正占据那批像素的相邻面板交替重绘 —— 用户看到的「右缘白条一直闪烁」。
    fn scrollbar_base_x(&self) -> f32 {
        if self.viewport_width > 0.0
            && self.width > 0.0
            && (self.x + self.width - self.viewport_width).abs() <= 1.0
        {
            self.viewport_width
        } else {
            self.x + self.width
        }
    }

    /// 判断坐标是否落在"外挂"到窗口最右边缘的滚动条带上
    /// （用于事件路由，使拖拽/点击命中扩展到组件右边界之外的最外层滚动条）。
    pub fn is_in_scrollbar_zone(&self, x: f32, y: f32) -> bool {
        // 先用最廉价的坐标判断早退（鼠标事件高频调用），命中滚动条带后再确认是否存在滚动条
        let bx = self.scrollbar_base_x();
        if !(x >= bx - SCROLLBAR_W && x <= bx && y >= self.y && y <= self.y + self.height) {
            return false;
        }
        // 内容未溢出时没有滚动条，不占用滚动条带
        self.content_total_height.get() > self.height && self.height > 0.0
    }

    /// 命中本容器自身的滚动条带（右侧竖条列 / 底部横条带，且对应滚动条可见）。
    /// 供 WidgetRegistry 在与内容覆盖层 MouseArea 重叠时让位：滚动条是宿主原生控件，
    /// 应始终优先于覆盖在内容区上的透明取点层（设计器画布 `canvas_pick` 即此类）。
    pub fn hit_scrollbar(&self, x: f32, y: f32) -> bool {
        if self.is_in_scrollbar_zone(x, y) {
            return true;
        }
        if self.is_hscrollbar_visible() {
            let bar_top = self.y + self.height - SCROLLBAR_H;
            if y >= bar_top && y <= self.y + self.height
                && x >= self.x && x <= self.x + self.inner_width()
            {
                return true;
            }
        }
        false
    }

    /// 计算滚动条几何信息
    /// 返回 (scrollbar_x, thumb_y, thumb_h, track_h)
    /// 内容未溢出时返回 None
    fn scrollbar_geometry(&self) -> Option<(f32, f32, f32, f32)> {
        let content_h = self.height;
        let total = self.content_total_height.get();
        if total <= content_h || content_h <= 0.0 {
            return None;
        }
        // 滚动条"外挂"到窗口最右边缘（viewport_width>0 时），否则回退组件右边缘。
        // 使用独立列宽，不覆盖内容。
        let scrollbar_x = self.scrollbar_base_x() - SCROLLBAR_W + SCROLLBAR_PAD;
        let _scrollbar_width = SCROLLBAR_W - SCROLLBAR_PAD * 2.0;
        let track_y = self.y + 2.0;
        let track_h = content_h - 4.0;
        // 封顶到轨道 1/4：内容刚过一屏时原始比例会把滑块撑成几乎占满轨道的大长条，
        // usable（轨道-滑块）随之缩到几十像素，1:1 拖拽一点点就冲顶/到底，表现为"拖不动"。
        // 内容远超一屏时原始比例本就低于上限，行为不变；下限 20px 保留可点按尺寸。
        let proportional = (content_h / total * track_h).max(20.0);
        let thumb_h = proportional.min((track_h * SCROLLBAR_THUMB_MAX_RATIO).max(20.0));
        let max_scroll = (total - content_h).max(0.0);
        let thumb_y = track_y + if max_scroll > 0.0 {
            (self.scroll_offset / max_scroll) * (track_h - thumb_h)
        } else {
            0.0
        };
        Some((scrollbar_x, thumb_y, thumb_h, track_h))
    }

    /// 重建（resize/reload）后恢复滚动位置。
    ///
    /// 必须先 prepare_layout()：新建实例的 content_total_height 还没算过（为 0），
    /// 直接走 set_scroll_offset 会被 max_scroll=0 钳成 0，表现为窗口最大化/最小化
    /// 还原后内容弹回顶部。prepare_layout 按新尺寸算出总高后，set_scroll_offset
    /// 再把旧偏移收紧到新范围（窗口变高时可滚范围变小，越界部分自动截掉）。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        if offset <= 0.0 {
            return;
        }
        self.prepare_layout();
        self.set_scroll_offset(offset);
    }

    /// 重建（resize/reload）后恢复横向滚动位置。
    ///
    /// 与纵向同样必须先 prepare_layout()：新建实例的 content_total_width 还是 0，
    /// 直接给偏移会被 max=0 钳回最左侧。窗口变宽时溢出量变小，越界部分自动截掉。
    pub fn restore_scroll_offset_x(&mut self, offset: f32) {
        if offset <= 0.0 {
            return;
        }
        self.prepare_layout();
        self.set_scroll_offset_x(offset);
    }

    /// 把滚动偏移钳制到 [0, max] 并吸附物理像素网格（纯函数，无副作用）。
    /// 供两个 setter 与动画收敛判定共用，保证「画在哪 / 判收敛用什么」是同一套几何。
    fn snap_scroll_value(&self, offset: f32, max_scroll: f32) -> f32 {
        let sf = self.render_scale.get().max(0.01);
        if (sf - sf.round()).abs() < 0.01 {
            // 整数缩放（含常见 sf=1.0）：直接取整到逻辑像素即可（保持原有语义）
            offset.clamp(0.0, max_scroll).round()
        } else {
            // 分数缩放：吸附到物理像素网格，保证 dy*scale 为整数
            let physical = (offset.clamp(0.0, max_scroll) * sf).round();
            physical / sf
        }
    }

    /// 设置滚动偏移：钳制到 [0, max_scroll] 并吸附到物理像素网格。
    /// 仅取整到「逻辑整数」在分数 DPI（scale=1.25/1.5）下仍不够：blit_scroll 平移量
    /// `pdy = (dy * scale) as i32` 会截断，而子组件按 `(y - offset) * scale` 精确绘制，
    /// 两者相差不足 1 物理像素，每滚一次留下一条接缝并逐帧叠加成水平条纹。
    /// 将 offset 吸附到 `offset * scale` 为整数，则 dy*scale 恒为整数，blit 严格对齐内容位移。
    fn set_scroll_offset(&mut self, offset: f32) {
        let max_scroll = (self.content_total_height.get() - self.height).max(0.0);
        let new_offset = self.snap_scroll_value(offset, max_scroll);
        // 滚动状态变化：内部展开的 Select 必须收起。下拉浮层是 Overlay，锚定在屏幕坐标
        // 上，不会随内容一起滚动；若放任展开态，视觉上表现为选项悬浮不动、与滚出视野的
        // 源组件脱节（标准交互约定：滚动即关闭下拉）。
        if (new_offset - self.scroll_offset).abs() >= 1.0 {
            self.collapse_inner_expanded_selects();
        }
        let changed = (new_offset - self.scroll_offset).abs() >= 0.5;
        self.scroll_offset = new_offset;
        // 偏移实际变化时冒泡 @scroll 事件（携带新偏移），供 .ui 的 @scroll 回调感知滚动。
        // self_id 为 0（纯内部模板件、尚未注册）时不派发，避免无事件源的空转。
        if changed && self.self_id != 0 {
            self.pending_events.borrow_mut().push(
                crate::event::event::Event::new(crate::event::event::EventType::Scroll, self.self_id)
                    .with_value(new_offset),
            );
        }
    }

    /// 收起内部所有处于展开状态的浮层类组件（Select / DatePicker / ColorPicker / Cascader /
    /// TreeSelect / Pagination 的每页条数下拉 / **Dropdown**），并注销内部 Tooltip 气泡 Overlay，
    /// 冒泡 Unregister Overlay 请求给 registry。
    /// 由 set_scroll_offset 在偏移实际变化时调用；pending_overlay 由上层点击/滚轮/拖拽
    /// 派发结束后 `take_pending_overlay` 消费。
    fn collapse_inner_expanded_selects(&mut self) {
        // 无内部组件时（interactive_widgets 未构建）无需处理
        let select_ptrs: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "Select" || c.tag == "DatePicker" || c.tag == "ColorPicker" || c.tag == "Cascader" || c.tag == "TreeSelect" || c.tag == "Tooltip" || c.tag == "Pagination" || c.tag == "Dropdown")
                .map(|c| c.widget.clone())
                .collect()
        };
        if select_ptrs.is_empty() {
            return;
        }
        for wp in select_ptrs {
            let mut should_unregister = false;
            // Select/DatePicker 收起会改变自身绘制（下拉箭头方向等），需登记脏子组件；
            // Tooltip 内容层外观恒定（气泡在 Overlay 层），无需登记
            let mut visual_changed = false;
            if let Ok(mut w) = wp.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && select.is_expanded {
                        select.is_expanded = false;
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 DatePicker：滚动时收起日历面板（Overlay 定锚屏幕坐标，不随内容滚动）
                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>()
                    && datepicker.is_expanded {
                        datepicker.is_expanded = false;
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 ColorPicker：滚动时收起调色面板（Overlay 定锚屏幕坐标，不随内容滚动）
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.is_expanded {
                        cp.close_expanded();
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 Cascader：滚动时收起级联面板（Overlay 定锚屏幕坐标，不随内容滚动）
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>()
                    && ca.is_expanded {
                        ca.close_expanded();
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 TreeSelect：滚动时收起下拉树面板（Overlay 定锚屏幕坐标，不随内容滚动）
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_expanded {
                        ts.close_expanded();
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 Dropdown：滚动时收起菜单面板（——Overlay 定锚屏幕坐标、
                // 不随内容滚动，此前这条臂缺失，表现为滚走之后面板仍悬在原处、与触发器脱节，
                // 且点击已滚出的行仍会派发 @command）。
                // `hide()` 顺带清 hover 索引；它置的 `pending_visible_change` 在这里**取走丢弃**：
                // 宿主因滚动收起不是用户主动折叠（口径同 Select/DatePicker 的静默收起），
                // 留着则会在下一次点击时冒成一条迟到的 @visible-change。
                if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>()
                    && dd.is_expanded {
                        dd.hide();
                        dd.take_pending_visible_change();
                        should_unregister = true;
                        visual_changed = true;
                    }
                // 内部 Tooltip：气泡 Overlay 定锚屏幕坐标、不随内容滚动，滚动即注销；
                // 未注册时 registry 侧 unregister 为无操作（不产生重绘标志）
                if let Some(tip) = w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>() {
                    tip.hide();
                    should_unregister = true;
                }
                // 内部 Pagination：每页条数下拉 Overlay 定锚屏幕坐标、不随内容滚动，滚动即收起
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.collapse_size_dropdown() {
                        should_unregister = true;
                        visual_changed = true;
                    }
            }
            if should_unregister {
                let tid = self.template_id_of(&wp);
                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                if visual_changed {
                    self.mark_child_dirty(&wp);
                }
            }
        }
    }

    /// 处理滚动（delta 为已缩放的滚动量，正值向下滚动）；乘以本容器 scroll_speed 倍率后落位。
    /// 开启渐进曲线时不即时落位，而是把增量并入纵向动画目标（由 advance_scroll_anim 逐帧追及/滑行）。
    pub fn handle_scroll(&mut self, delta: f32) {
        self.prepare_layout();
        let step = delta * self.scroll_speed;
        if !self.smooth_enabled && !self.inertia_enabled {
            // 两开关均关：回到旧的即时落位语义（零回归）。
            self.set_scroll_offset(self.scroll_offset + step);
            return;
        }
        self.feed_scroll_input(false, step);
    }

    /// 采捕一次滚动输入（正值=向下/向右），更新本轴 Follow 动画的目标与惯性速度。
    /// `is_x`=false 走纵向、true 走横向。base 取「上一帧动画目标（仍在动）」或「当前 offset（从静止接续）」。
    /// 速度按窗口采样（见 SCROLL_VEL_SAMPLE_MIN_MS）：快滑高频输入下不再被单事件碎间隔
    /// 带出震荡的 fling 初速（旧版观感：加速滑动松手瞬间内容/滚动条“抖一下”）。
    fn feed_scroll_input(&mut self, is_x: bool, step: f32) {
        let now = scroll_now_ms();
        let (max, cur) = if is_x {
            ((self.content_total_width.get() - self.inner_width()).max(0.0), self.scroll_offset_x)
        } else {
            ((self.content_total_height.get() - self.height).max(0.0), self.scroll_offset)
        };
        let mut a = if is_x { self.x_anim.get() } else { self.y_anim.get() };
        let base = if a.mode == SCROLL_MODE_FOLLOW { a.target } else { cur };
        let new_target = (base + step).clamp(0.0, max);
        // 离散滚轮格（见 SCROLL_WHEEL_NOTCH_STEP）：清惯性并重置采样窗，只靠渐进追及平滑落位。
        if step.abs() >= SCROLL_WHEEL_NOTCH_STEP {
            a.vel = 0.0;
            a.smp_from = new_target;
            a.smp_ms = now;
        } else {
            // 进入连续 Follow 时重建采样窗口；孤立单格滚轮窗口未满不产生样本，不误触发惯性。
            if a.mode != SCROLL_MODE_FOLLOW {
                a.smp_from = base;
                a.smp_ms = now;
            }
            let elapsed = now.saturating_sub(a.smp_ms) as f32;
            if elapsed >= SCROLL_VEL_SAMPLE_MIN_MS {
                let v_inst = (new_target - a.smp_from) / elapsed;
                // 方向反转直接替换 EMA：旧方向残速会把 target 先往错方向顶一下再折回。
                a.vel = if v_inst * a.vel < 0.0 {
                    v_inst
                } else {
                    a.vel * 0.45 + v_inst * 0.55
                }
                .clamp(-SCROLL_FLING_MAX_VEL, SCROLL_FLING_MAX_VEL);
                a.smp_from = new_target;
                a.smp_ms = now;
            }
        }
        a.target = new_target;
        a.mode = SCROLL_MODE_FOLLOW;
        a.last_ms = now;
        if is_x {
            self.x_anim.set(a);
            // 渐进关、仅惯性开：offset 直接贴 target（惯性由后续 tick 推 target）。
            if !self.smooth_enabled {
                self.set_scroll_offset_x(new_target);
            }
        } else {
            self.y_anim.set(a);
            if !self.smooth_enabled {
                self.set_scroll_offset(new_target);
            }
        }
    }

    /// 轨道点击 / 程序化跳转：开启渐进曲线则起一段 ease-out 缓动到目标，否则即时落位。
    fn begin_scroll_jump(&mut self, is_x: bool, target: f32) {
        if !self.smooth_enabled {
            if is_x { self.set_scroll_offset_x(target) } else { self.set_scroll_offset(target) }
            return;
        }
        let now = scroll_now_ms();
        let cur = if is_x { self.scroll_offset_x } else { self.scroll_offset };
        let dist = (target - cur).abs();
        let dur = (dist * SCROLL_JUMP_MS_PER_PX).clamp(SCROLL_JUMP_MIN_DUR, SCROLL_JUMP_MAX_DUR);
        let a = ScrollAnim { mode: SCROLL_MODE_TWEEN, target, vel: 0.0, from: cur, start_ms: now, dur_ms: dur, last_ms: now, smp_from: cur, smp_ms: now };
        if is_x { self.x_anim.set(a) } else { self.y_anim.set(a) }
    }

    /// 程序化纵向跳转（带渐进曲线，若开启）：供 View 经 `with_scrollview_by_id` 调用。
    /// 先 prepare_layout 保证 content_total_height 已算，再钳到 [0, max] 缓动过去。
    pub fn animate_scroll_to(&mut self, offset: f32) {
        self.prepare_layout();
        let max = (self.content_total_height.get() - self.height).max(0.0);
        self.begin_scroll_jump(false, offset.clamp(0.0, max));
    }

    /// 程序化横向跳转（带渐进曲线，若开启）。
    pub fn animate_scroll_to_x(&mut self, offset: f32) {
        self.prepare_layout();
        let max = (self.content_total_width.get() - self.inner_width()).max(0.0);
        self.begin_scroll_jump(true, offset.clamp(0.0, max));
    }

    /// 取消本轴滚动动画（用户直接拖拽滑块 / 1:1 落位时调用，避免动画与拖拽互相拉扯）。
    fn cancel_scroll_anim(&mut self, is_x: bool) {
        if is_x {
            self.x_anim.set(ScrollAnim { mode: SCROLL_MODE_IDLE, ..self.x_anim.get() });
        } else {
            self.y_anim.set(ScrollAnim { mode: SCROLL_MODE_IDLE, ..self.y_anim.get() });
        }
    }

    /// 是否有滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().mode != SCROLL_MODE_IDLE || self.x_anim.get().mode != SCROLL_MODE_IDLE
    }

    /// 每帧推进两轴滚动动画（由 registry 在 LoadingTick 内以 `&mut` 调用）。
    /// 返回 true 表示本帧有动画推进（需重绘），false 表示两轴均空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        if !self.scroll_anim_active() {
            return false;
        }
        let now = scroll_now_ms();
        let mut any = false;
        let ay = self.y_anim.get();
        if ay.mode != SCROLL_MODE_IDLE {
            let max = (self.content_total_height.get() - self.height).max(0.0);
            let na = self.step_scroll_anim(ay, max, now, false);
            self.y_anim.set(na);
            any = true;
        }
        let ax = self.x_anim.get();
        if ax.mode != SCROLL_MODE_IDLE {
            let max = (self.content_total_width.get() - self.inner_width()).max(0.0);
            let na = self.step_scroll_anim(ax, max, now, true);
            self.x_anim.set(na);
            any = true;
        }
        any
    }

    /// 推进单轴一帧。Tween 走定时 ease-out；Follow 先按惯性推 target 再让 offset 追及
    /// （渐进开=指数平滑，关=直接贴 target）。set_scroll_offset/_x 内部已做网格吸附与收边。
    fn step_scroll_anim(&mut self, mut a: ScrollAnim, max: f32, now: u64, is_x: bool) -> ScrollAnim {
        let dt = if now > a.last_ms { (now - a.last_ms) as f32 } else { 1.0 };
        let dt = dt.min(64.0); // 帧被拉长（后台/掉帧）时钳 dt，避免一步跳飞
        a.last_ms = now;
        let cur = if is_x { self.scroll_offset_x } else { self.scroll_offset };

        if a.mode == SCROLL_MODE_TWEEN {
            let t = if a.dur_ms <= 0.0 { 1.0 } else { ((now - a.start_ms) as f32 / a.dur_ms).clamp(0.0, 1.0) };
            let e = 1.0 - (1.0 - t).powi(3); // ease-out cubic
            let val = a.from + (a.target - a.from) * e;
            if is_x { self.set_scroll_offset_x(val) } else { self.set_scroll_offset(val) }
            if t >= 1.0 {
                a.mode = SCROLL_MODE_IDLE;
            }
            return a;
        }

        // SCROLL_MODE_FOLLOW：先按惯性速度推进 target（若开惯性）
        let mut moved = false;
        if self.inertia_enabled && a.vel.abs() > SCROLL_FLING_MIN_VEL {
            let ns = (a.target + a.vel * dt).clamp(0.0, max);
            if (ns - a.target).abs() < 0.01 {
                a.vel = 0.0; // 撞到边界，速度清零（不反弹）
            } else {
                moved = true;
            }
            a.target = ns;
            a.vel *= (-dt / SCROLL_FLING_TAU).exp();
            if a.vel.abs() <= SCROLL_FLING_MIN_VEL {
                a.vel = 0.0;
            }
        }
        // offset 追及 target
        let diff = a.target - cur;
        if !moved && diff.abs() <= SCROLL_SETTLE_EPS {
            // 收敛：吸附到 target 整数位并转 Idle
            if is_x { self.set_scroll_offset_x(a.target) } else { self.set_scroll_offset(a.target) }
            a.mode = SCROLL_MODE_IDLE;
            a.vel = 0.0;
            a.target = if is_x { self.scroll_offset_x } else { self.scroll_offset };
            return a;
        }
        if self.smooth_enabled {
            let k = 1.0 - (-dt / SCROLL_FOLLOW_TAU).exp();
            let val = cur + diff * k;
            let max_scroll = if is_x {
                (self.content_total_width.get() - self.inner_width()).max(0.0)
            } else {
                (self.content_total_height.get() - self.height).max(0.0)
            };
            let snapped = self.snap_scroll_value(val, max_scroll);
            // 收敛死结：offset 吸附物理像素网格后，若单帧平滑增量不足半格，snap 会把
            // 每帧增量吃掉 ⇒ offset 原地不动、mode 却仍是 FOLLOW ⇒ has_animation 恒 true
            // （空闲页常驻 30fps）且 offset 永远差几像素到不了 target。此时直接贴位收敛。
            if !moved && (snapped - cur).abs() < 0.01 {
                if is_x { self.set_scroll_offset_x(a.target) } else { self.set_scroll_offset(a.target) }
                a.mode = SCROLL_MODE_IDLE;
                a.vel = 0.0;
                a.target = if is_x { self.scroll_offset_x } else { self.scroll_offset };
                return a;
            }
            if is_x { self.set_scroll_offset_x(val) } else { self.set_scroll_offset(val) }
        } else {
            if is_x { self.set_scroll_offset_x(a.target) } else { self.set_scroll_offset(a.target) }
        }
        a
    }

    /// 处理滚轮，优先转发给内部 List/Tree/Table/TextArea，否则自身滚动
    /// delta 为已由上层缩放好的滚动量
    pub fn handle_content_wheel(&mut self, mx: f32, my: f32, delta: f32) -> bool {
        // 自身纵向滑块正被拖拽：平台触屏合成滚轮与滑块拖拽 1:1 落位会叠加导致「拖滑块 2 倍速」，
        // 故拖拽期间吞弃纵向滚轮增量（触屏必须在容器内部门控，在平台层抑制会让内部 Table/TextArea 滚动失效）。
        if self.is_thumb_dragging {
            return true;
        }
        self.prepare_layout();
        let inner_consumed = self.forward_wheel_to_inner(mx, my, delta);
        if !inner_consumed {
            self.handle_scroll(delta);
        }
        // 内容已相对光标位移，按新偏移重算内部 List/Tree 的行级悬停；否则高亮停在滚动前的
        // 旧行，点击后又亮起选中行 → 两行同时高亮。渐进/惯性动画期间偏移仍逐帧变化，此处
        // 覆盖首帧；动画残差由下一次真实 MouseMove 或点击提交（List 把悬停钉到选中行）校正。
        self.refresh_inner_row_hover(mx, my);
        true
    }

    /// 将滚轮事件转发给光标所在位置的内部可滚动组件
    fn forward_wheel_to_inner(&mut self, mx: f32, my: f32, delta: f32) -> bool {
        // 优化：先用缓存矩形（免锁）定位命中组件，再只对命中组件加锁做 downcast 分发。
        // 关键：c.x/c.y 存储的是内容空间坐标（缓存于 collect_all_widgets，与滚动无关），
        // 而 my 传入的是屏幕 y。必须先把屏幕 y 折算为内容 y（+scroll_offset）才能正确
        // 命中；否则一旦外层 ScrollView 已滚动，光标位置将匹配到错误组件——典型表现
        // 是滚轮无法命中 Tree/List/Table 内部滚动，事件被外层吞掉。
        let adjusted_y = my + self.scroll_offset;
        // 横向滚动：命中内层组件同样需把屏幕 x 折算为内容空间 x（滚轮虽不触发横向滚动，但光标
        // 命中需随已发生的横向偏移对齐）。
        let mx = mx + self.scroll_offset_x;
        let matched: Option<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().find(|c| {
                // interactive_widgets 已按可交互能力预筛（含 Canvas 等能力驱动组件），
                // 此处不再重复 is_interactive_tag 门控，否则能力驱动组件会被排除。
                mx >= c.x && mx <= c.x + c.width
                    && adjusted_y >= c.y && adjusted_y <= c.y + c.height
            }).map(|c| c.widget.clone())
        };
        if let Some(widget_ptr) = matched {
            // 嵌套 ScrollView：把滚轮转发给内层容器，传外层内容空间坐标 adjusted_y（内层再叠加自身偏移）
            if let Ok(mut w) = widget_ptr.lock()
                && let Some(inner) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    inner.viewport_width = 0.0;
                    let scrolled = inner.handle_content_wheel(mx, adjusted_y, delta);
                    // 内层滚动产生的 @scroll / 收起冒泡事件需继续上冒到外层，供 registry drain
                    let inner_events = inner.take_pending_events();
                    if !inner_events.is_empty() {
                        self.pending_events.borrow_mut().extend(inner_events);
                    }
                    // 内层因滚动收起的 Select/Tooltip Overlay 注销请求同样上冒
                    let inner_overlays = inner.take_pending_overlay();
                    if !inner_overlays.is_empty() {
                        self.pending_overlay.borrow_mut().extend(inner_overlays);
                    }
                    // 内层 ScrollView 滚动后，外层须把该内层登记为脏子组件，否则外层命中
                    // 「无变化早退」漏画内层区域（与下方内层 List/Tree/Table 同一处理）。
                    if scrolled {
                        self.mark_child_dirty(&widget_ptr);
                    }
                    return scrolled;
                }
            // 入参 delta 约定「正值=向下滚」，而 List/Tree/Table 的 scroll_by 约定「正值=向上」
            // （TextArea 的 scroll_y 随正值增大），故转发时需取反，否则内部组件滚轮方向相反。
            // 内部 List/Tree/Table/TextArea/RichEditor 的滚轮量共用宿主 ScrollView 的 scroll_speed
            // 倍率（与自身滚动同一语义）；MouseArea @wheel / Scene3D 缩放属语义事件/非滚动，不乘倍率。
            let up_delta = -delta;
            let speed = self.scroll_speed;
            let mut inner_scrolled = false;
            if let Ok(mut w) = widget_ptr.lock() {
                // D2：Scene3D 滚轮缩放——orbit 开启且命中视口矩形时独占本次滚轮
                //（不外泄给宿主 ScrollView 页面滚动，与 Tab 条带溢出独占语义一致）。
                // up_delta 正值=向上滚=拉近，与顶层 wheel 同一惯例。
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_enabled && s3d.orbit_zoom(up_delta) {
                        self.mark_child_dirty(&widget_ptr);
                        return true;
                    }
                }
                // MouseArea 滚轮（QML onWheel）：命中区域即冒泡 @wheel（值 "x,y,delta"，
                // delta 正值=向上，与顶层一致）。不消费滚动，外层仍照常滚动（与顶层互不影响）。
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>()
                    && area.enabled
                        && mx >= area.x && mx <= area.x + area.width
                        && adjusted_y >= area.y && adjusted_y <= area.y + area.height
                    {
                        let tid = self.template_id_of(&widget_ptr);
                        let lx = mx - area.x;
                        let ly = adjusted_y - area.y;
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Wheel, tid)
                                .with_value(format!("{:.1},{:.1},{:.1}", lx, ly, up_delta)),
                        );
                    }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    // 内层 List 滑块正被拖拽（触屏在滑块上合成滚轮）：吞增量但仍独占本次
                    // 滚轮，避免与 1:1 拖拽落位叠加致 2 倍速（与外层 is_thumb_dragging 门控同构）。
                    if !list.is_scrolling() {
                        list.scroll_by(up_delta * speed);
                    }
                    inner_scrolled = true;
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // 内层 GridView：门控与内层 List 同构——滑块拖拽期吞弃合成滚轮增量
                    // 但仍独占本次滚轮，否则触屏在滑块上滑会 1:1 落位与增量叠加成 2 倍速。
                    if !grid.is_scrolling() {
                        grid.scroll_by(up_delta * speed);
                    }
                    inner_scrolled = true;
                } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    // 滑块正被拖拽时吞增量但仍独占本次滚轮（门控与内层 List 同构）
                    if !tree.is_scrolling() {
                        tree.scroll_by(up_delta * speed);
                    }
                    inner_scrolled = true;
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 滑块拖拽时吞增量但仍独占本次滚轮（门控同 List）；否则只在表格**真有
                    // 纵向溢出且真滚动**时消费。旧实现无条件 `inner_scrolled = true`，
                    // 统计页内嵌的小 Table（行少、无溢出）会把整页滚轮吞掉 ⇒ 外层
                    // ScrollView 永不滚动（「统计页滚轮不好使」）。无溢出时返回 false
                    // 让 handle_content_wheel 回退到 `self.handle_scroll(delta)` 滚整页。
                    if table.is_scrollbar_dragging() {
                        inner_scrolled = true;
                    } else {
                        inner_scrolled = table.scroll_y_by(up_delta * speed);
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    // 上界按渲染缓存的 max_scroll 钳制（经 handle_wheel_scroll，只钳下界会文字消失）：
                    // 内容未溢出时返回 false 留给外层页面滚动；真有溢出（或动画待追及）才消费。
                    // 滑块正被拖拽时吞增量但仍独占（门控与内层 List 同构）。
                    if textarea.is_scrollbar_dragging || textarea.handle_wheel_scroll(delta * speed) {
                        inner_scrolled = true;
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    // 同上：旧实现只钳下界无上界，现经 handle_wheel_scroll 用渲染缓存钳双界并汇入动画
                    if rich.is_scrollbar_dragging || rich.handle_wheel_scroll(delta * speed) {
                        inner_scrolled = true;
                    }
                } else if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    // 标签条溢出滚动：光标在标签条带内且标签条已溢出时，滚轮推动标签条（正值=向下=向右）。
                    // 溢出即独占本次滚轮（到边界后也不外泄），否则用户在外层页面上滚标签
                    // 时会连带整页上下滚动；内容区滚轮不在此消费，仍交由外层 ScrollView（与旧行为一致）。
                    // 条带矩形按 tab_position 划分（Top 在顶 / Bottom 在底），统一用 strip_rect 折算命中。
                    let (srx, sry, srw, srh) = tab.strip_rect();
                    if adjusted_y >= sry && adjusted_y <= sry + srh
                        && mx >= srx && mx <= srx + srw && tab.strip_can_hscroll() {
                        tab.strip_scroll_by(delta);
                        inner_scrolled = true;
                    }
                }
            }
            // 内层组件滚动后其自身可视内容已变，但外层 ScrollView 的 scroll_offset 未变，
            // ScrollView::render 会命中「无变化早退」而漏画该子组件 → 表现为内层滚动反应迟钝、
            // 要等下一次无关整页重绘才刷新。必须把它登记为脏子组件，交由局部重绘路径只重绘其自身。
            if inner_scrolled {
                self.mark_child_dirty(&widget_ptr);
                return true;
            }
        }
        false
    }

    /// 滚动后按当前光标重算内部 List/Tree 的行级悬停。
    ///
    /// 滚轮/惯性只移动内容、不产生 MouseMoveEvent，`hovered_index` 会停在滚动前的旧行：
    /// 渲染时光标所在行不着色、旧行反而亮着；紧接着点击再亮起选中行就成了「两行同时高亮」。
    /// 命中口径与 hover 主路径一致（屏幕坐标折算内容空间），仅在行索引真变化时标脏。
    fn refresh_inner_row_hover(&mut self, mx: f32, my: f32) {
        let adjusted_y = my + self.scroll_offset;
        let mx = mx + self.scroll_offset_x;
        let target: Option<(WidgetPtr, String)> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .find(|c| {
                    (c.tag == "List" || c.tag == "GridView" || c.tag == "Tree")
                        && mx >= c.x && mx <= c.x + c.width
                        && adjusted_y >= c.y && adjusted_y <= c.y + c.height
                })
                .map(|c| (c.widget.clone(), c.tag.clone()))
        };
        let (widget_ptr, tag) = match target {
            Some(t) => t,
            None => return,
        };
        let mut changed = false;
        if let Ok(mut w) = widget_ptr.lock() {
            use crate::operation::hoverable::Hoverable;
            // GridView：与 List 同一判据（比单元号而非布尔），漏掉它表现为
            // 「滚完网格后亮着滚动前那一格」。
            if tag == "GridView" {
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    let before = grid.get_hovered_index();
                    grid.handle_mouse_move(mx, adjusted_y);
                    changed = before != grid.get_hovered_index();
                }
            } else if tag == "List" {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let before = list.get_hovered_index();
                    list.handle_mouse_move(mx, adjusted_y);
                    changed = before != list.get_hovered_index();
                }
            } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                let before = tree.get_hovered_row_index();
                tree.handle_mouse_move(mx, adjusted_y);
                changed = before != tree.get_hovered_row_index();
            }
        }
        if changed {
            self.mark_child_dirty(&widget_ptr);
        }
    }

    /// 触控板横向手势（滚轮 delta_x）：转发给光标所在的内部 Table，推动其自带的横向滚动条。
    ///
    /// 与纵向 `forward_wheel_to_inner` 独立：只处理横轴，命中且偏移真变化才返回 true
    /// （调用方标脏重绘），未命中/无溢出时返回 false，不影响同一事件的纵向滚动。
    pub fn forward_wheel_x(&mut self, mx: f32, my: f32, delta_x: f32) -> bool {
        if delta_x.abs() < 0.5 {
            return false;
        }
        self.prepare_layout();
        // 屏幕坐标 → 内容空间（与纵向滚轮/按下/拖拽同一惯例）
        let adjusted_y = my + self.scroll_offset;
        let mx = mx + self.scroll_offset_x;
        let matched: Option<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().find(|c| {
                mx >= c.x && mx <= c.x + c.width
                    && adjusted_y >= c.y && adjusted_y <= c.y + c.height
            }).map(|c| c.widget.clone())
        };
        let widget_ptr = match matched {
            Some(w) => w,
            None => return false,
        };
        if let Ok(mut w) = widget_ptr.lock() {
            // 嵌套 ScrollView：继续下钻到内层容器里的表格
            if let Some(inner) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                inner.viewport_width = 0.0;
                let scrolled = inner.handle_wheel_x(mx, adjusted_y, delta_x);
                if scrolled {
                    self.mark_child_dirty(&widget_ptr);
                }
                return scrolled;
            }
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                // 横向增量正值=向右推，与 scroll_offset_x 增大同向（不需取反）；
                // 滑块正被拖拽时吞增量但仍独占本次横滚（门控与纵向同构，防触屏叠加 2 倍速）
                if !table.is_scrollbar_dragging() && table.scroll_x_by(delta_x) {
                    self.mark_child_dirty(&widget_ptr);
                    return true;
                }
            }
        }
        false
    }

    /// 横向滚轮入口（触屏左右滑动 / 触控板横向手势）：先转发内层 Table/嵌套容器的自带横滚，
    /// 内层未消费则滚动本容器自身的叠加式横向滚动条（与纵向 handle_content_wheel 同构）。
    /// delta_x 沿用下游约定「正值向右推（增大 scroll_offset_x）」。
    /// 自身横向滑块正被拖拽时吞弃滚轮增量（避免拖滑块时触屏合成滚轮叠加造成 2× 滚动）。
    pub fn handle_wheel_x(&mut self, mx: f32, my: f32, delta_x: f32) -> bool {
        if delta_x.abs() < 0.5 {
            return false;
        }
        if self.is_thumb_dragging_x {
            return true;
        }
        self.prepare_layout();
        // 先转发内层（嵌套 ScrollView/Table）
        if self.forward_wheel_x(mx, my, delta_x) {
            return true;
        }
        // 内层未消费：本容器内容超宽时滚动自身
        if !self.is_hscrollbar_visible() {
            return false;
        }
        if !self.smooth_enabled && !self.inertia_enabled {
            self.set_scroll_offset_x(self.scroll_offset_x + delta_x * self.scroll_speed);
            return true;
        }
        self.feed_scroll_input(true, delta_x * self.scroll_speed);
        true
    }

    /// 内部 Table/TextArea/RichEditor 是否正在拖拽其自带滚动条或 resize 手柄：供 registry 在按下后将本 ScrollView
    /// 登记为拖拽目标，使后续移动走快速路径（而非每帧遍历全体组件的慢速路径）。
    ///
    /// 内部 Table 的「单元格文本划选按下」同走这条登记通道（同样需要拖拽目标保持），
    /// 故并列进本判定；宿主只需一个「本轮是否该把移动喂给表格」的是非题。
    pub fn is_inner_scrollbar_dragging(&self) -> bool {
        let candidates: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table" || c.tag == "TextArea" || c.tag == "RichEditor")
                .map(|c| c.widget.clone()).collect()
        };
        candidates.iter().any(|wp| {
            wp.lock().map(|w| {
                if let Some(t) = w.as_any().downcast_ref::<crate::component::widget::table::Table>() {
                    return t.is_scrollbar_dragging() || t.is_text_pressing();
                }
                if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    return ta.is_scrollbar_dragging || ta.is_resizing;
                }
                if let Some(r) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    return r.is_scrollbar_dragging;
                }
                false
            }).unwrap_or(false)
        })
    }

    /// D2：内容中是否有 Scene3D 正处于 orbit 拖拽态：按下后 registry 据此把本 ScrollView
    /// 登记为拖拽目标，后续移动走快速路径转发 handle_content_drag（与内部 Table 滚动条
    /// 同一惯例）。非 3d 构建无 Scene3D 组件，恒为 false。
    pub fn is_inner_orbit_dragging(&self) -> bool {
        #[cfg(feature = "3d")]
        {
            let items: Vec<WidgetPtr> = {
                let cw = self.interactive_widgets.borrow();
                cw.iter().filter(|c| c.tag == "Scene3D").map(|c| c.widget.clone()).collect()
            };
            items.iter().any(|wp| {
                wp.lock().map(|w| {
                    w.as_any()
                        .downcast_ref::<crate::component::widget::scene3d::Scene3D>()
                        .map(|s| s.orbit_dragging)
                        .unwrap_or(false)
                }).unwrap_or(false)
            })
        }
        #[cfg(not(feature = "3d"))]
        {
            false
        }
    }

    /// 内容中是否有 Splitter（含其嵌套层）正处于分隔条拖拽态：按下后 registry 据此把本
    /// ScrollView 登记为拖拽目标，否则内容区里的内层条按下后不跟手（与内部 Slider/Table 同一惯例）。
    pub fn is_inner_splitter_dragging(&self) -> bool {
        let items: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Splitter").map(|c| c.widget.clone()).collect()
        };
        items.iter().any(|wp| {
            wp.lock().map(|w| {
                w.as_any()
                    .downcast_ref::<crate::component::widget::splitter::Splitter>()
                    .is_some_and(|s| s.is_dragging || s.is_inner_bar_dragging())
            }).unwrap_or(false)
        })
    }

    /// 内容中是否有 SwipeLayout 正处于拖拽态：按下后 registry 据此把本 ScrollView
    /// 登记为拖拽目标，后续移动走快速路径转发 handle_content_drag（与内部 Scene3D orbit /
    /// Table 滚动条同一惯例）。未登记的表现是「按下进入 Dragging 后拖拽不跟手」。
    pub fn is_inner_swipe_dragging(&self) -> bool {
        let items: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "SwipeLayout").map(|c| c.widget.clone()).collect()
        };
        items.iter().any(|wp| {
            wp.lock().map(|w| {
                w.as_any()
                    .downcast_ref::<crate::component::widget::swipe_layout::SwipeLayout>()
                    .map(|s| matches!(s.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }))
                    .unwrap_or(false)
            }).unwrap_or(false)
        })
    }

    /// 点击空轨道：滑块中心跳到光标处
    fn handle_track_click(&mut self, my: f32) {
        if let Some((_x, _thumb_y, thumb_h, track_h)) = self.scrollbar_geometry() {
            let content_h = self.height;
            let total = self.content_total_height.get();
            let max_scroll = (total - content_h).max(0.0);
            let track_y = self.y + 2.0;
            let usable = (track_h - thumb_h).max(1.0);
            let ratio = ((my - track_y - thumb_h / 2.0) / usable).clamp(0.0, 1.0);
            self.begin_scroll_jump(false, ratio * max_scroll);
        }
    }

    /// 滑块拖拽：根据鼠标 y 更新滚动偏移
    pub fn handle_thumb_drag(&mut self, my: f32) {
        if !self.is_thumb_dragging {
            return;
        }
        // 拖拽滑块为内容位置 1:1 映射，取消任何进行中的滚轮/惯性/跳转动画，避免互相拉扯。
        self.cancel_scroll_anim(false);
        if let Some((_x, _thumb_y, thumb_h, track_h)) = self.scrollbar_geometry() {
            let content_h = self.height;
            let total = self.content_total_height.get();
            let max_scroll = (total - content_h).max(0.0);
            let track_y = self.y + 2.0;
            let usable = (track_h - thumb_h).max(1.0);
            let ratio = ((my - track_y - self.thumb_drag_grab_offset) / usable).clamp(0.0, 1.0);
            self.set_scroll_offset(ratio * max_scroll);
        }
    }

    // ======================== 横向滚动条（叠加式） ========================

    /// 是否存在横向滚动条（内容总宽超出可视内容区宽度 inner_width）。为 false 时
    /// scroll_offset_x 恒为 0，一切横向逻辑等价于纯垂直现状（零回归）。
    pub fn is_hscrollbar_visible(&self) -> bool {
        self.content_total_width.get() > self.inner_width() && self.width > 0.0
    }

    /// 计算横向滚动条几何：返回 (thumb_x, thumb_w, track_x, track_w)。内容未横向溢出时 None。
    /// 轨道以叠加方式绘制在视口底部，横向跨度为内容区 [self.x, self.x + inner_width]（
    /// 最右侧内留给纵向滚动条独占列，不重叠）。
    fn scrollbar_geometry_x(&self) -> Option<(f32, f32, f32, f32)> {
        let track_w = self.inner_width();
        let total = self.content_total_width.get();
        if total <= track_w || track_w <= 0.0 {
            return None;
        }
        let track_x = self.x;
        let thumb_w = (track_w / total * track_w).max(20.0);
        let max_scroll = (total - track_w).max(0.0);
        let thumb_x = track_x + if max_scroll > 0.0 {
            (self.scroll_offset_x / max_scroll) * (track_w - thumb_w)
        } else {
            0.0
        };
        Some((thumb_x, thumb_w, track_x, track_w))
    }

    /// 设置横向滚动偏移：钳制 [0, max]、吸附物理像素网格、变化时收起内部展开的 Select。
    /// 与纵向 set_scroll_offset 同构；纵向偏移与横向互不影响（两轴独立）。
    fn set_scroll_offset_x(&mut self, offset: f32) {
        let max_scroll = (self.content_total_width.get() - self.inner_width()).max(0.0);
        let new_offset = self.snap_scroll_value(offset, max_scroll);
        if (new_offset - self.scroll_offset_x).abs() >= 1.0 {
            self.collapse_inner_expanded_selects();
        }
        let changed = (new_offset - self.scroll_offset_x).abs() >= 0.5;
        self.scroll_offset_x = new_offset;
        if changed && self.self_id != 0 {
            self.pending_events.borrow_mut().push(
                crate::event::event::Event::new(crate::event::event::EventType::Scroll, self.self_id)
                    .with_value(new_offset),
            );
        }
    }

    /// 点击空轨道：滑块中心跳到光标处（横向）
    fn handle_track_click_x(&mut self, mx: f32) {
        if let Some((_thumb_x, thumb_w, track_x, track_w)) = self.scrollbar_geometry_x() {
            let total = self.content_total_width.get();
            let max_scroll = (total - track_w).max(0.0);
            let usable = (track_w - thumb_w).max(1.0);
            let ratio = ((mx - track_x - thumb_w * 0.5) / usable).clamp(0.0, 1.0);
            self.begin_scroll_jump(true, ratio * max_scroll);
        }
    }

    /// 拖拽横向滑块（mx 为屏幕 x）
    pub fn handle_thumb_drag_x(&mut self, mx: f32) {
        // 拖拽横向滑块为 1:1 映射，取消进行中的横向动画。
        self.cancel_scroll_anim(true);
        if let Some((_thumb_x, thumb_w, track_x, track_w)) = self.scrollbar_geometry_x() {
            let total = self.content_total_width.get();
            let max_scroll = (total - track_w).max(0.0);
            let usable = (track_w - thumb_w).max(1.0);
            let ratio = ((mx - track_x - self.thumb_drag_grab_offset_x) / usable).clamp(0.0, 1.0);
            self.set_scroll_offset_x(ratio * max_scroll);
        }
    }

    // ======================== 交互转发 ========================

    /// 右键菜单命中：收集内容区 bounds 包含点击点（屏幕坐标）的所有组件 template_id
    /// （含 Label 等非交互组件，template_id 即 @contextmenu 注册的组件 id），
    /// 供 registry 派发 ContextMenu 事件；嵌套 ScrollView 递归下钻。
    pub fn collect_context_menu_targets(&self, mx: f32, my: f32) -> Vec<u64> {
        if !self.is_inside(mx, my) {
            return Vec::new();
        }
        // 屏幕坐标 → 内容空间（与 handle_content_click 同惯例：加回滚动偏移）
        let cx = mx + self.scroll_offset_x;
        let cy = my + self.scroll_offset;
        let mut ids: Vec<u64> = Vec::new();
        for c in self.cached_widgets.borrow().iter() {
            if cx >= c.x && cx <= c.x + c.width && cy >= c.y && cy <= c.y + c.height {
                ids.push(c.template_id);
                // 嵌套 ScrollView：继续以屏幕坐标下钻（内层自带 viewport 判断与偏移换算）
                if c.tag == "ScrollView"
                    && let Ok(w) = c.widget.lock()
                        && let Some(inner) = w.as_any().downcast_ref::<ScrollView>() {
                            ids.extend(inner.collect_context_menu_targets(mx, my));
                        }
            }
        }
        ids
    }

    /// 处理内容区域的鼠标点击
    /// 返回 Some(handler_name) 表示点击了带 @click 的组件，None 表示未命中
    /// `render` 用于 Input/TextArea 根据点击位置测量文本宽度以定位光标
    /// `dnd_draggable` 为注册表登记的「可拖拽源 id 集合」（即 `WidgetRegistry::draggable_ids`）：
    ///  文字选区拖拽需要它——内层文本控件按下若落在**已有非空选区**上且自身声明为拖拽源，
    /// 应让位给 DnD 总线（保留选区供拖动搬运），而非原生「按下拖动扩展选区」把选区清掉，
    /// 否则随后的 `drag_begin_at` 读到的已是空选区，拖拽永远起不来（示例页内容整体注入本容器）。
    pub fn handle_content_click(&mut self, mx: f32, my: f32, dnd_draggable: &std::collections::HashSet<u64>, render: &mut dyn Render) -> Option<String> {
        // 诊断日志：记录入口时的屏幕坐标与当前 scroll_offset。后续任何 early-return
        // 都可直接对照该行判断路由层还是命中层出错（项目约定日志用 debug!）。
        tracing::debug!(
            "[SV_CLICK_ENTER] mx={:.1} my={:.1} sv=({:.1},{:.1},{:.1},{:.1}) scroll={:.1} total={:.1} inside={} sbz={}",
            mx, my, self.x, self.y, self.width, self.height,
            self.scroll_offset, self.content_total_height.get(),
            self.is_inside(mx, my), self.is_in_scrollbar_zone(mx, my));
        // 滚动条"外挂"窗口最右边缘：命中滚动条带时无需在内容区内
        if !self.is_inside(mx, my) && !self.is_in_scrollbar_zone(mx, my) {
            return None;
        }

        // 滚动条交互优先（命中整个滚动条独占列，体验更宽松）
        let sb_col_x = self.scrollbar_base_x() - SCROLLBAR_W;
        if mx >= sb_col_x && mx <= sb_col_x + SCROLLBAR_W
            && let Some((_sb_x, thumb_y, thumb_h, _track_h)) = self.scrollbar_geometry() {
                if my >= thumb_y && my <= thumb_y + thumb_h {
                    // 点击滑块 -> 开始拖拽
                    self.is_thumb_dragging = true;
                    self.thumb_drag_grab_offset = my - thumb_y;
                    return Some(String::new());
                } else {
                    // 点击空轨道 -> 滑块中心跳到光标处
                    self.handle_track_click(my);
                    return Some(String::new());
                }
            }

        self.ensure_content_widgets();
        // 命中前刷新布局并把 interactive_widgets 的矩形同步到权威 positions：若 ScrollView
        // 最终布局在缓存建立后才确定（切页后延迟布局/窗口 resize），旧矩形会导致点击命中
        // 到上一个组件（串一个身位）。
        self.prepare_layout();
        let adjusted_y = my + self.scroll_offset;

        // 底部横向滚动条命中（叠加式，仅在内容超宽时出现）：在内容命中之前处理拖拽/轨道点击。
        if self.is_hscrollbar_visible() {
            let bar_top = self.y + self.height - SCROLLBAR_H;
            let track_w = self.inner_width();
            if my >= bar_top && my <= self.y + self.height
                && mx >= self.x && mx <= self.x + track_w
                && let Some((thumb_x, thumb_w, _tx, _tw)) = self.scrollbar_geometry_x() {
                    if mx >= thumb_x && mx <= thumb_x + thumb_w {
                        // 点击横向滑块 -> 开始拖拽
                        self.is_thumb_dragging_x = true;
                        self.thumb_drag_grab_offset_x = mx - thumb_x;
                    } else {
                        // 点击空轨道 -> 滑块中心跳到光标处
                        self.handle_track_click_x(mx);
                    }
                    return Some(String::new());
                }
        }

        // 横向滚动：把屏幕 x 折算为内容空间 x（+scroll_offset_x），与 adjusted_y 同理。
        // 之后以 mx 变量承载「内容空间 x」，使下方所有内部组件命中/转发自动带上横向偏移。
        let mx = mx + self.scroll_offset_x;

        // 优化：先用缓存矩形（免锁）定位命中组件，再只对命中组件加锁做 downcast 分发，
        // 避免对全部交互组件逐一 lock() + 多次 downcast（元素多时点击延迟明显）。
        let matched: Option<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            let hit = |c: &&crate::component::widget::scrollview::CachedWidget| {
                // interactive_widgets 已按可交互能力预筛（含 Canvas 等能力驱动组件），
                // 此处不再重复 is_interactive_tag 门控，否则能力驱动组件会被排除。
                mx >= c.x && mx <= c.x + c.width
                    && adjusted_y >= c.y && adjusted_y <= c.y + c.height
            };
            // 与顶层 widget_trait 同口径：透明 MouseArea 覆盖层命中时**优先于**同矩形内
            // 声明在前的底层 Button/Label（z 序更低）。否则整卡覆盖的 MouseArea 会被
            // 「进入 →」按钮截走点击，而该按钮本身没有 @click → 点击进入无反应。
            cw.iter().rev().find(|c| c.tag == "MouseArea" && hit(c))
                .or_else(|| cw.iter().find(|c| hit(c)))
                .map(|c| c.widget.clone())
        };
        // 诊断日志：未命中任何交互组件时记录鼠标/坐标/交互列表，方便定位 hit-test 错位
        if matched.is_none() && self.is_inside(mx, my) {
            // 额外打印与当前 mx 程度匹配的所有候选交互项范围（限定 x 区间），
            // 就能直接判断：相关组件的 c.y 是否因重建/布局变化而与屏幕实际位置脱节。
            let candidates: Vec<String> = {
                let cw = self.interactive_widgets.borrow();
                cw.iter()
                    .filter(|c| mx >= c.x && mx <= c.x + c.width)
                    .map(|c| format!("{}:y=[{:.1},{:.1}]", c.tag, c.y, c.y + c.height))
                    .collect()
            };
            tracing::debug!("[SV_CLICK_MISS] mx={:.1} my={:.1} adj_y={:.1} scroll={:.1} interactive_n={} x_matched=[{}]",
                mx, my, adjusted_y, self.scroll_offset,
                self.interactive_widgets.borrow().len(), candidates.join(", "));
        }
        if let Some(widget_ptr) = matched
            && let Ok(mut w) = widget_ptr.lock() {
                // Canvas：命中画布矩形 → 派发 @mousedown（画布局部坐标 "x,y"），并登记为拖拽目标，
                // 使随后移动经 handle_content_drag 转 @mousedrag、抬起经 handle_mouse_release 转 @mouseup。
                // 与顶层 Canvas 交互语义一致，令 ScrollView 内的画布同样支持框选/平行尺等自定义交互。
                if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                    let lx = mx - canvas.x;
                    let ly = adjusted_y - canvas.y;
                    let tid = self.template_id_of(&widget_ptr);
                    self.pending_events.borrow_mut().push(
                        crate::event::event::Event::new(crate::event::event::EventType::MouseDown, tid)
                            .with_value(format!("{:.1},{:.1}", lx, ly)),
                    );
                    *self.dragging_canvas.borrow_mut() = Some((tid, widget_ptr.clone()));
                    *self.canvas_drag_last_at.borrow_mut() = None;
                    return Some(String::new());
                }
                // MouseArea：命中区域矩形 → 派发 @mousedown（区域局部坐标），登记为拖拽目标
                //（复用 dragging_canvas 槽位），使随后移动经 handle_content_drag 转 @mousedrag、
                // 抬起经 handle_mouse_release 转 @mouseup + @click。与顶层 MouseArea 语义一致。
                if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                    && let Some((lx, ly)) = area.try_press(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::MouseDown, tid)
                                .with_value(format!("{:.1},{:.1}", lx, ly)),
                        );
                        *self.dragging_canvas.borrow_mut() = Some((tid, widget_ptr.clone()));
                        *self.canvas_drag_last_at.borrow_mut() = None;
                        return Some(String::new());
                    }
                // D2：Scene3D 轨道拖拽——按下命中视口且 orbit 开启即进入拖拽态（内容空间坐标，
                // begin_orbit_drag 内部校验矩形命中）。随后移动/抬起经 find_drag_candidates
                // 候选名单驱动的 handle_content_drag / handle_mouse_release；registry 在本方法
                // 返回后经 is_inner_orbit_dragging 把本 ScrollView 登记为拖拽目标（快速路径）。
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.begin_orbit_drag(mx, adjusted_y) {
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                }
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    use crate::operation::clickable::Clickable;
                    if splitter.handle_mouse_click(mx, adjusted_y) {
                        // ③：条上折叠按钮的几何变化以该子件 template_id 为源发 `@change`
                        if let Some(frac) = splitter.take_collapse_change() {
                            let tid = self.template_id_of(&widget_ptr);
                            if tid != 0 {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(frac),
                                );
                            }
                        }
                        // 按下起拖 / 双击复位都会改面板比例——复位不改拖拽态，只能靠本次标脏
                        // 把条与面板重绘到新位置，否则先于下一次重绘前一直显示旧几何。
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                    // S4：未命中自身条 → 下钻面板子件。嵌套 Splitter 的条由内层起拖、面板内
                    // Button/Input 等叶子各走各的分支；不下钻则内容区里的内层条永远拖不动
                    //（顶层 registry 路径已有同款下钻，此处补齐内容区）。
                    if splitter.hit_content_child(mx, adjusted_y, render) {
                        // 同步输入焦点：面板内 Input/TextArea 的聚焦由 Splitter 自持，而本宿主
                        // 的字符/按键/IME/光标闪烁转发均以 `focused_child` 为准——不把 Splitter
                        // 登记为聚焦目标，面板里的输入框点得亮却永远收不到键入的字符。
                        let focused = splitter.has_focused_input();
                        self.pending_events.borrow_mut().extend(splitter.take_pending_events());
                        if focused {
                            // 全局单一输入源：其余顶层输入子件失焦（target 为 Splitter 自身，跳过）
                            self.clear_other_input_focus(&widget_ptr);
                        }
                        *self.focused_child.borrow_mut() = if focused { Some(widget_ptr.clone()) } else { None };
                        self.mark_child_dirty(&widget_ptr);
                        self.needs_full_redraw.set(true);
                        return Some(String::new());
                    }
                }
                // 命中滑动列表 → 按下开始拖拽 / 收起已展开行（内容空间坐标，
                // 与自身布局位置同基准）。返回 true 表示状态变化需重绘（收起展开行）；返回 false
                // 可能是刚进入拖拽态（跟手交由 handle_content_drag 接管）或点击空白。仅在确需重绘
                // 或已进入拖拽态时消费本次按下，否则放行（点击空白不拦截其它组件）。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                    let need_redraw = swipe.handle_mouse_press(mx, adjusted_y);
                    // 命中动作按钮：取出回调名，冒泡 @click（value=回调名走宿主路由兜底，item=行索引/行文本），
                    // 与 List/Table 子件 @click 同构——内部 SwipeLayout 不在顶层 widgets，只能经此冒泡。
                    if let Some((row_idx, handler)) = swipe.pending_action.take() {
                        let tid = self.template_id_of(&widget_ptr);
                        let data = swipe.item_labels.get(row_idx).cloned().unwrap_or_default();
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                    .with_item(row_idx, data)
                                    .with_value(handler),
                            );
                        }
                    }
                    let dragging = matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. });
                    if need_redraw {
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                    if dragging {
                        return Some(String::new());
                    }
                }
                // Carousel：命中左/右箭头或指示点即切换页；内容在其自身矩形内变化，登记脏子组件即可。
                if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>()
                    && carousel.handle_click(mx, adjusted_y) {
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                // 嵌套 ScrollView：把点击转发给内层滚动容器。传入外层内容空间坐标 adjusted_y
                //（= 屏幕 my + 外层 scroll_offset），内层据此再叠加自身 scroll_offset 命中其子组件，
                // 两层滚动偏移正确复合；并回收内层冒泡的事件/Overlay 请求。
                if let Some(inner_sv) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    inner_sv.viewport_width = 0.0; // 内层滚动条贴自身右缘，不外挂窗口右缘
                    let result = inner_sv.handle_content_click(mx, adjusted_y, dnd_draggable, render);
                    let inner_events = inner_sv.take_pending_events();
                    if !inner_events.is_empty() {
                        self.pending_events.borrow_mut().extend(inner_events);
                    }
                    let inner_overlays = inner_sv.take_pending_overlay();
                    if !inner_overlays.is_empty() {
                        self.pending_overlay.borrow_mut().extend(inner_overlays);
                    }
                    if result.is_some() {
                        self.mark_child_dirty(&widget_ptr);
                        return result;
                    }
                }
                if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                    let picked = calendar.handle_click(mx, adjusted_y);
                    // 点头部 × 清除：清除不算选中（handle_click 返回 None），需另走 pending 通道取空值
                    let cleared = calendar.take_pending_change();
                    if picked.is_some() || cleared.is_some() {
                        // 选中/清除均以组件 id 冒泡 @change（与顶层 Calendar 语义一致）。此前本臂
                        // 只吞下点击不派发任何事件，页内 Calendar 的 @change 一直是断的；
                        // 清除若不补此通道就会出现「画面清空了、绑定与业务侧毫无察觉」。
                        let tid = self.template_id_of(&widget_ptr);
                        if tid != 0 {
                            let val = match picked {
                                Some((cy, cm, cd)) => Some(format!("{}-{}-{}", cy, cm, cd)),
                                None => cleared,
                            };
                            if let Some(v) = val {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(v),
                                );
                            }
                        }
                        return Some(String::new());
                    }
                }
                if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>()
                    && collapse.handle_click(mx, adjusted_y).is_some() {
                        // 展开/收起改变布局：同步模板 expanded、失效缓存布局、强制整页重绘，
                        // 否则仅 mark_child_dirty 无法让邻项重排（下方内容需重排）。
                        self.sync_collapse_expanded(&widget_ptr, &*collapse);
                        self.cached_layout.take();
                        self.needs_full_redraw.set(true);
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                // 内部 Tab：命中表头切换标签页（切换后内容/高度可能变化，失效布局缓存并强制
                // 整页重绘），命中内容区则把点击转发给页面内的交互组件——与顶层 Tab 派发一致。
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    use crate::component::widget::tab::TabStripAction;
                    let old_index = tab.selected_index;
                    let tid = self.template_id_of(&widget_ptr);
                    // 坐标空间对齐（修 Tab 页内开关/复选「点不动」）：嵌套在本滚动容器里的 Tab，
                    // 其页内子件的**实时位置**是 render 期间被摆到的「屏幕」坐标——render 会临时把
                    // 本容器移到 (x-ox, y-oy) 渲染页内容、随后仅把容器自身还原为「内容」坐标（见
                    // render_template_content 里的 set_position/还原），页内子件却留在屏幕坐标上。
                    // 而本处传入的 mx/adjusted_y 是「内容」坐标（屏幕 + 滚动偏移），handle_content_click
                    // 拿子件实时位（屏幕）比对内容坐标会整体差一个滚动量 → 命中不到可见胶囊，
                    // switch.toggle() 永不触发，表现为「Tab 下的开关/复选框点了没反应」；切标签走
                    // handle_mouse_pressed 的 strip_rect(=self.y) 与内容坐标同源，故仍正常。
                    // 修法：转发期把本 Tab 复位到屏幕位置、以屏幕坐标派发，结束后还原内容位置——
                    // 与顶层 Tab（registry 直接以屏幕坐标派发、无外层滚动）完全同构，滚动偏移为 0 时
                    // 本分支等价于原逻辑（零回归）。
                    let (tab_lx, tab_ly) = (tab.x, tab.y);
                    let screen_mx = mx - self.scroll_offset_x;
                    let screen_my = adjusted_y - self.scroll_offset;
                    tab.x = tab_lx - self.scroll_offset_x;
                    tab.y = tab_ly - self.scroll_offset;
                    // advice #50：同步窗口视口，使页内 Select 下拉按整窗判定上下翻转
                    tab.viewport_width = self.viewport_width;
                    tab.viewport_height = self.viewport_height;
                    let action = tab.handle_mouse_pressed(screen_mx, screen_my);
                    let content_handler = match &action {
                        TabStripAction::Ignored => tab.handle_content_click(screen_mx, screen_my),
                        _ => None,
                    };
                    tab.x = tab_lx;
                    tab.y = tab_ly;
                    // 回收页内子件按下冒泡的语义事件（Switch/CheckBox 的 @change、Splitter 条上
                    // 折叠 @change 等）注入本容器 pending_events——registry 随后统一 take（顶层 Tab 直连
                    // 路径在 registry 侧有同款 take_pending_events，本嵌套路径此前缺失 → 事件沉底丢失）。
                    self.pending_events.borrow_mut().extend(tab.take_pending_events());
                    // advice #49：ScrollView 内嵌 Tab 的页内 Select Overlay 请求冒泡至容器，
                    // 与嵌套 ScrollView / 面板 Select 同口径
                    self.pending_overlay.borrow_mut().extend(tab.take_pending_overlay());
                    match action {
                        TabStripAction::Selected(_) => {
                            if tab.selected_index != old_index {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_item(tab.selected_index, tab.get_selected_title().unwrap_or_default()),
                                );
                                self.cached_layout.take();
                                self.needs_full_redraw.set(true);
                            }
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 点击 × 删除：冒泡 @close，失效布局缓存并整页重绘
                        TabStripAction::Closed(idx, title) => {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Close, tid)
                                    .with_item(idx, title),
                            );
                            self.cached_layout.take();
                            self.needs_full_redraw.set(true);
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 点击 + 新增：冒泡 @add
                        TabStripAction::Added(idx, title) => {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Add, tid)
                                    .with_item(idx, title),
                            );
                            self.cached_layout.take();
                            self.needs_full_redraw.set(true);
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 按下标签条溢出滚动条：拖拽态存于 Tab 自身，
                        // 后续移动经 handle_content_drag 驱动（无需外层登记拖拽目标）。
                        TabStripAction::StripThumb => {
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 点击溢出滚动箭头：标签条已按步进滚动，标脏子组件重绘即可（无业务语义事件）
                        TabStripAction::Scrolled => {
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 点击副栏迷你标签条主体——仅切副栏当前页，重绘该子组件
                        TabStripAction::SplitSelected(_) => {
                            self.cached_layout.take();
                            self.needs_full_redraw.set(true);
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        // 内部 Tab 副栏 × 合回主栏——子树重排，失效布局缓存并整页重绘（无额外业务事件）
                        TabStripAction::SplitMerged(_split_index, _new_main) => {
                            self.cached_layout.take();
                            self.needs_full_redraw.set(true);
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        }
                        TabStripAction::Ignored => {
                            if let Some(handler_name) = content_handler {
                                self.mark_child_dirty(&widget_ptr);
                                return Some(handler_name);
                            }
                        }
                    }
                }
                if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    tracing::debug!("[SV_CLICK_CHECKBOX] hit at ({:.1},{:.1}) adj_y={:.1} disabled={} before={}",
                        mx, my, adjusted_y, checkbox.is_disabled, checkbox.checked);
                    checkbox.toggle();
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    use crate::operation::clickable::Clickable;
                    radio.handle_mouse_click(mx, adjusted_y);
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    use crate::operation::clickable::Clickable;
                    if slider.handle_mouse_click(mx, adjusted_y) {
                        // 与顶层 Slider 语义一致：按下定位时派发 @change（冒泡给 registry）
                        let tid = self.template_id_of(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                .with_value(slider.event_value()),
                        );
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                }
                // Pagination（SV 内部）：卡片/chips/跳转框自绘命中，diff 后冒泡 @change/@sizechange；
                // 跳转框占据 focused_child（字符/按键经 handle_char_input/key_event 转发）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    use crate::operation::clickable::Clickable;
                    // 内部件每页条数下拉浮层按屏幕坐标定锚，需把当前滚动偏移告知组件
                    pg.scroll_offset = self.scroll_offset;
                    let before = pg.snapshot();
                    let was_expanded = pg.size_expanded;
                    if pg.handle_mouse_click(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        // 每页条数下拉展开/收起冒泡 Overlay 给 registry（与内部 Select 同路径）
                        if pg.size_dropdown && tid != 0 {
                            if pg.size_expanded && !was_expanded {
                                // Overlay 画在窗口层，故视口取画布逻辑尺寸（= 窗口尺寸）而非本容器矩形：
                                // 面板贴底时自动上翻，不再整块掉出客户区
                                let (vp_w, vp_h) = render.get_logical_size();
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(pg.create_overlay_entry(tid, vp_w, vp_h)));
                            } else if !pg.size_expanded && was_expanded {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            }
                        }
                        let after = pg.snapshot();
                        if after.page_size != before.page_size && tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::SizeChange, tid)
                                    .with_value(after.page_size as f64),
                            );
                        }
                        if after.current != before.current && tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                    .with_value(after.current as f64),
                            );
                        }
                        if pg.is_jumper_focused() {
                            // 内部跳转框聚焦：清除其它输入焦点，同一时刻只有一个输入源
                            self.clear_other_input_focus(&widget_ptr);
                            *self.focused_child.borrow_mut() = Some(widget_ptr.clone());
                        }
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                }
                if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                    switch.toggle();
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    // List 被包进 ScrollView 后走此转发路径。按下仅记录命中项为待提交（不即时
                    // 选中/派发），选中 + @click 延迟到抬起后的 MouseClickEvent 经本容器
                    // commit_pending_list_clicks 提交——触屏滚动不产生该事件 → 不误触。
                    list.handle_mouse_pressed(mx, adjusted_y);
                    return Some(String::new());
                }
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // GridView：按下只登记待提交，选中 + @click 延到抬起后的
                    // MouseClickEvent 经本容器 commit_pending_list_clicks 提交（与内层 List 同口径）。
                    grid.handle_mouse_pressed(mx, adjusted_y);
                    return Some(String::new());
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let info = tree.handle_mouse_pressed(mx, adjusted_y);
                    tracing::debug!("[SV_CLICK_TREE] hit at ({:.1},{:.1}) adj_y={:.1} tree.y={:.1} tree.h={:.1} roots={} clicked={:?}",
                        mx, my, adjusted_y, tree.y, tree.height, tree.root_count(),
                        info.as_ref().map(|i| (i.row_index, i.path.clone(), i.key.clone())));
                    // Tree 被包进 ScrollView 后走此转发路径：与顶层 registry 一致地冒泡
                    // 行级 @click（若声明）与行模板子件 @click（TreeItemLayout 内 Button 等，经 child_handler）。
                    if let Some(click_info) = info.as_ref() {
                        let tid = self.template_id_of(&widget_ptr);
                        let data_str = click_info.key.clone();
                        let cloned_any = tree.get_selected_cloned_any();
                        let mut event = crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                            .with_item(click_info.row_index, data_str.clone());
                        if let Some(any) = cloned_any {
                            event = event.with_item_any(any);
                        }
                        self.pending_events.borrow_mut().push(event);

                        if let Some(ref handler) = click_info.child_handler {
                            let cloned_any2 = tree.get_selected_cloned_any();
                            let mut child_event = crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                .with_item(click_info.row_index, data_str)
                                .with_value(handler.clone())
                                .with_child_handler(handler.clone());
                            if let Some(any) = cloned_any2 {
                                child_event = child_event.with_item_any(any);
                            }
                            self.pending_events.borrow_mut().push(child_event);
                        }
                    }
                    // Tree 为定高+内部滚动组件：展开/收起/勾选只改变其自身矩形内的绘制，
                    // 必须把命中的 Tree 登记为脏子组件，否则 ScrollView 增量渲染会因
                    // dirty_children 为空而早退，导致点击展开没有任何视觉反馈。
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                // 内部 Table：下拉选项点选、滚动条、编辑提交等逻辑全在 handle_mouse_pressed 内完成；
                // 点选后收集 last_committed 冒泡 @change。
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // Table 被包进 ScrollView 后走此转发路径：需与顶层 registry 一致地冒泡
                    // 行级 @click（若声明）与列自定义单元格模板子件 @click（如操作列 Button）。
                    // handle_mouse_pressed 返回的 click_info.child_handler 若丢弃，子件点击将无法路由到视图回调。
                    if let Some(click_info) = table.handle_mouse_pressed(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        let data_str = click_info.key.clone();
                        let cloned_any = table.get_selected_cloned_any();
                        let mut event = crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                            .with_item(click_info.row_index, data_str.clone());
                        if let Some(any) = cloned_any {
                            event = event.with_item_any(any);
                        }
                        self.pending_events.borrow_mut().push(event);

                        if let Some(ref handler) = click_info.child_handler {
                            let cloned_any2 = table.get_selected_cloned_any();
                            let mut child_event = crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                .with_item(click_info.row_index, data_str)
                                .with_value(handler.clone())
                                .with_child_handler(handler.clone());
                            if let Some(any) = cloned_any2 {
                                child_event = child_event.with_item_any(any);
                            }
                            self.pending_events.borrow_mut().push(child_event);
                        }
                    }
                    if let Some((row, field, value)) = table.take_last_committed() {
                        let tid = self.template_id_of(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value),
                        );
                    }
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                // Input：设置焦点并根据点击位置定位光标（内容被包进 ScrollView 后，
                // 事件由 ScrollView 转发，在此处理 focus/光标，否则点击无法聚焦、没有光标）
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && !input.is_disabled {
                        if let Some(dir) = input.step_button_dir(mx, adjusted_y) {
                            // InputNumber：命中步进按钮则增减并冒泡 @input/@change（不抢占文本焦点）
                            let before = input.text.clone();
                            input.apply_step(dir);
                            if input.text != before {
                                let tid = self.template_id_of(&widget_ptr);
                                let v = input.text.clone();
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Input, tid)
                                        .with_value(v.clone()),
                                );
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(v),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                            return Some(String::new());
                        } else if input.is_clear_button_clicked(mx, adjusted_y) {
                            input.clear_text();
                        } else if input.is_password_toggle_clicked(mx, adjusted_y) {
                            input.toggle_password_visible();
                        } else {
                            // 与顶层按下同法——draggable 源且按下落在既有非空选区上时
                            // 让位给 DnD 总线（保留选区供拖动搬运），不启动原生扩展选区清掉它。
                            let tid = self.template_id_of(&widget_ptr);
                            let dnd_take = dnd_draggable.contains(&tid) && input.press_starts_text_drag(mx, adjusted_y);
                            if !dnd_take {
                                input.set_focused(true);
                                input.set_cursor_from_click(mx, render);
                                input.start_drag_selection(render);
                                input.clear_selection();
                                // 同一时刻只应有一个输入控件处于聚焦态
                                self.clear_other_input_focus(&widget_ptr);
                                *self.focused_child.borrow_mut() = Some(widget_ptr.clone());
                            }
                        }
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                // TextArea：设置焦点并开始拖拽选区（readonly 只读框同样可框选/复制，
                // 与 WidgetRegistry 通用链口径一致；readonly 只拦文本修改）
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        textarea.set_focused(true);
                        if textarea.resize_grip_hit(mx, adjusted_y) {
                            textarea.begin_resize(mx, adjusted_y);
                        } else if textarea.scrollbar_thumb_hit(mx, adjusted_y, render) {
                            textarea.begin_scrollbar_drag(adjusted_y, render);
                        } else {
                            // 与顶层按下同法——draggable 源且按下落在既有非空选区上时
                            // 让位给 DnD 总线（保留选区供 drag_begin_at 读取搬运），不启动原生
                            // 扩展选区把选区清掉，否则内层 TextArea 拖选永远起不来。
                            let tid = self.template_id_of(&widget_ptr);
                            let dnd_take = dnd_draggable.contains(&tid) && textarea.press_starts_text_drag(mx, adjusted_y);
                            if !dnd_take {
                                textarea.start_drag_selection(mx, adjusted_y, render);
                            }
                        }
                        self.clear_other_input_focus(&widget_ptr);
                        *self.focused_child.borrow_mut() = Some(widget_ptr.clone());
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                // RichEditor：工具栏命中（图片冒泡 @image / 其余应用样式）；内容区聚焦并拖拽选区
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if let Some(idx) = rich.toolbar_hit(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        if idx == crate::component::widget::rich_text::TB_IMAGE {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Image, tid)
                                    .with_value(rich.pub_name.clone()),
                            );
                        } else {
                            rich.apply_toolbar(idx);
                        }
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                    let was_focused = rich.is_focused;
                    rich.set_focused(true);
                    if rich.scrollbar_thumb_hit(mx, adjusted_y, render) {
                        rich.begin_scrollbar_drag(adjusted_y, render);
                    } else {
                        // 同 TextArea/Input——落在既有选区上的 draggable 源按下让位给 DnD 总线
                        let tid = self.template_id_of(&widget_ptr);
                        let dnd_take = dnd_draggable.contains(&tid) && rich.press_starts_text_drag(mx, adjusted_y);
                        if !dnd_take {
                            rich.start_drag_selection(mx, adjusted_y, render);
                        }
                    }
                    if !was_focused {
                        let tid = self.template_id_of(&widget_ptr);
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Focus, tid),
                            );
                        }
                    }
                    self.clear_other_input_focus(&widget_ptr);
                    *self.focused_child.borrow_mut() = Some(widget_ptr.clone());
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    btn.is_pressed = true;
                    let handler = self.find_click_handler_for_button(btn);
                    self.mark_child_dirty(&widget_ptr);
                    // 内部 Button 的 @click：以 pending event 携带 handler 名（value）与按钮文字
                    // （item_data=label）。回调既能按 handler 名解析，又能经 String 参数读到被点击
                    // 按钮的文本（如总览页按组件名跳转）。返回 Some(String::new()) 抑制外层重复
                    // 派发（外层对空 handler 不再构造事件，改由下方 take_pending_events 收集本事件）。
                    if let Some(h) = handler {
                        let tid = self.template_id_of(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                .with_value(h)
                                .with_item_data(btn.label.clone()),
                        );
                    }
                    return Some(String::new());
                }
                // Link：命中链接文字 → 冒泡 @click（以 template_id 路由到注册的 handler），
                // 与顶层 Link 点击语义一致；handle_click 内部已按 disabled 早退。
                if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>()
                    && link.handle_click(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Click, tid),
                            );
                        }
                        return Some(String::new());
                    }
                // Badge：转发点击到内部子组件（如包裹的 Button），命中时以子组件
                // component.id 冒泡 Click 事件——其 @click handler 已由
                // register_badge_inner_bindings 按该 id 注册到 callback_handlers
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && let Some(child_id) = badge.handle_content_click(mx, adjusted_y) {
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Click, child_id),
                        );
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                // 内部 Select：点击切换展开，下拉 Overlay 由 ScrollView 冒泡给 registry 处理。
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    use crate::operation::clickable::Clickable;
                    select.scroll_offset = self.scroll_offset;
                    if select.handle_mouse_click(mx, adjusted_y) {
                        // 展开 -> 注册下拉 Overlay（已换算为屏幕坐标）；收起/选择 -> 注销。
                        // 注意：此处不置 needs_full_redraw / needs_full_render，下拉是 Overlay
                        // 盖在内容之上，内容靠早退保留即可（否则触发清屏）。
                        let tid = self.template_id_of(&widget_ptr);
                        if select.is_expanded {
                            // Overlay 画在窗口层，故视口取画布逻辑尺寸（= 窗口尺寸）而非本容器矩形：
                            // 下拉贴底时自动上翻，不再整块掉出客户区（与内部 Pagination 同口径）
                            let (vp_w, vp_h) = render.get_logical_size();
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(select.create_overlay_entry(tid, vp_w, vp_h)));
                        } else {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                        }
                        // 多选：选项切换后保持展开，冒泡 @change（Overlay 已在上一步重注册）
                        if let Some(cv) = select.take_pending_change() {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                    .with_value(cv),
                            );
                        }
                        // 主体自身会随展开/收起改变外观（可搜索时变搜索框、箭头翻转、选中项
                        // 文本变化），而下拉只是盖在上面的 Overlay。不标脏子组件的话增量帧
                        // 只画 Overlay、主体停在上一次的画面（展开后仍显示旧选中项/箭头朝下）。
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                }
                // 内部 Dropdown：点击触发器展开/收起菜单面板，Overlay 冒泡给 registry 处理。
                if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                    use crate::operation::clickable::Clickable;
                    dd.scroll_offset = self.scroll_offset;
                    // 内嵌 Dropdown 不在顶层 widgets 里，注册表摸不到，视口只能随本转发注入
                    // （否则面板不参与贴屏翻转/夹取，展开后再没有移动事件把它掰回来）。
                    dd.viewport = (self.viewport_width, self.viewport_height);
                    dd.clamp_panel_scroll();
                    if dd.handle_mouse_click(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        if dd.is_expanded {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(dd.create_overlay_entry(tid)));
                        } else {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                        }
                        // 派发 @command
                        if let Some(cmd) = dd.take_pending_command() {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Command, tid)
                                    .with_value(cmd),
                            );
                        }
                        // 派发 @visible-change
                        if let Some(vis) = dd.take_pending_visible_change() {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::VisibleChange, tid)
                                    .with_value(if vis { "true" } else { "false" }),
                            );
                        }
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                    // split 模式主按钮点击需补派 @click。
                    // `handle_mouse_click` 在主按钮区刻意返回 false（不消费、本意靠冒泡派发），
                    // 但本转发腿只把返回值当「是否吞掉」用 ⇒ 不在此补派就静默无回调。
                    // 判据与 `handle_mouse_click` 内的分支同源（`split_main_hit`）。
                    if dd.split_main_hit(mx, adjusted_y) {
                        let tid = self.template_id_of(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Click, tid),
                        );
                        self.mark_child_dirty(&widget_ptr);
                        return Some(String::new());
                    }
                }
                // 内部 DatePicker：点击输入框弹出/收起日历面板，面板 Overlay 冒泡给 registry 处理。
                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    datepicker.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(&widget_ptr);
                    let action = datepicker.handle_click(mx, adjusted_y, tid);
                    let handled = !matches!(action, crate::component::widget::date_picker::DatePickerClickAction::Ignored);
                    match action {
                        crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(e));
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            // 选中日期时冒泡 @change（与顶层 DatePicker 语义一致）
                            if let Some(date_str) = datepicker.get_selected_date() {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(date_str),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(_) => {
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                            // 点 × 清除：面板本就收起（展开时不给清除入口），无需动 Overlay；
                            // @change 无条件冒泡空值（不能沿用 Close 的有值才发）
                            if tid != 0 {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(""),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                    }
                    if handled {
                        return Some(String::new());
                    }
                }
                // 内部 ColorPicker：点击色块弹出/收起调色面板，面板 Overlay 冒泡给 registry 处理。
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    cp.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(&widget_ptr);
                    let action = cp.handle_click(mx, adjusted_y, tid);
                    let handled = !matches!(action, crate::component::widget::color_picker::CpClickAction::Ignored);
                    match action {
                        crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(e));
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            // 收起时颜色有变化则冒泡 @change（与顶层 ColorPicker 语义一致）
                            if let Some(h) = hex {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(h),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::color_picker::CpClickAction::Keep(_) => {
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::color_picker::CpClickAction::Ignored => {}
                    }
                    if handled {
                        return Some(String::new());
                    }
                }
                // 内部 Cascader：点击输入框弹出/收起级联面板，面板 Overlay 冒泡给 registry 处理。
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    ca.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(&widget_ptr);
                    let action = ca.handle_click(mx, adjusted_y, tid);
                    let handled = !matches!(action, crate::component::widget::cascader::CascaderClickAction::Ignored);
                    match action {
                        crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(e));
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            // 选中叶子收起时冒泡 @change（与顶层 Cascader 语义一致）
                            if let Some(p) = path {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(p),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::cascader::CascaderClickAction::Keep => {
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                    }
                    if handled {
                        return Some(String::new());
                    }
                }
                // 内部 TreeSelect：点击输入框弹出/收起下拉树面板，面板 Overlay 冒泡给 registry 处理。
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    ts.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(&widget_ptr);
                    let action = ts.handle_click(mx, adjusted_y, tid);
                    let handled = !matches!(action, crate::component::widget::tree_select::TreeSelectClickAction::Ignored);
                    match action {
                        crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(e));
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                            // 勾选变化：冒泡 @change（值为选中叶子 value 以 "," 连接）
                            if let Some(cv) = csv {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                        .with_value(cv),
                                );
                            }
                            self.mark_child_dirty(&widget_ptr);
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                    }
                    if handled {
                        return Some(String::new());
                    }
                }
                // 内部 MenuBar：点击顶级菜单展开/收起下拉，下拉 Overlay 冒泡给 registry；
                // 选中的子项通过其 @click handler 冒泡 Click 事件（以 MenuBar 组件 id 为源、
                // value=handler 名，走事件 value 兜底分发）。
                if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    menu_bar.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(&widget_ptr);
                    match menu_bar.handle_click(mx, adjusted_y, tid) {
                        crate::component::widget::menu_bar::MenuBarClickAction::Expand(entry) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(entry));
                        }
                        crate::component::widget::menu_bar::MenuBarClickAction::Collapse(handler) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            if let Some(h) = handler {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                        .with_value(h),
                                );
                            }
                        }
                        crate::component::widget::menu_bar::MenuBarClickAction::Ignored => {}
                    }
                    self.mark_child_dirty(&widget_ptr);
                    return Some(String::new());
                }
                // 内部 ToolBar：点击按钮冒泡 @click（source=组件 id、value=handler 名），并置按下态。
                if let Some(tool_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::tool_bar::ToolBar>()
                    && let Some(idx) = tool_bar.handle_click(mx, adjusted_y) {
                        let handler = tool_bar.button_handler(idx);
                        self.mark_child_dirty(&widget_ptr);
                        if let Some(h) = handler {
                            let tid = self.template_id_of(&widget_ptr);
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                    .with_value(h),
                            );
                        }
                        return Some(String::new());
                    }
                // 内部 Upload：点击上传区域，组件自包含地调起原生图片选择器并载入缩略图；
                // 标脏该子组件使增量渲染刷新其画面（+ 图标 → 缩略图）。
                if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                    use crate::operation::clickable::Clickable;
                    if upload.handle_mouse_click(mx, adjusted_y) {
                        self.mark_child_dirty(&widget_ptr);
                        self.needs_full_redraw.set(true);
                        return Some(String::new());
                    }
                }
                // 通用按下兜底臂：应用侧经 B 通道注册的自定义组件不匹配上面任何
                // 内置 downcast 分支，它在 `.ui` 里写的 `@click` 原先在内容区路径上永无派发机会
                //（内容子件不进主注册表，命中与派发都得由本容器代转；顶层 registry 已补同款分支）。
                // 组件自述已消费（返回 true）→ 标脏该子件并按其 template_id 冒泡 Click（按下即派发，
                // 与 Button 及 registry 基座同语义）。内置组件未覆写 on_mouse_press → no-op，零回归。
                if w.on_mouse_press(mx, adjusted_y) {
                    let tid = self.template_id_of(&widget_ptr);
                    self.mark_child_dirty(&widget_ptr);
                    if tid != 0 {
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Click, tid),
                        );
                    }
                    return Some(String::new());
                }
                // 声明 `@click` 的非内置可点击内容子件（HLayout/Label/Image 等）：
                // 与顶层通用链同口径，按 template_id 冒泡 Click（value=handler 名）。
                let tid = self.template_id_of(&widget_ptr);
                if tid != 0 {
                    let handler = self.cached_widgets.borrow().iter()
                        .find(|cw| cw.template_id == tid)
                        .and_then(|cw| cw.click_handler.clone());
                    if let Some(h) = handler {
                        self.mark_child_dirty(&widget_ptr);
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                                .with_value(h),
                        );
                        return Some(String::new());
                    }
                }
            }
        None
    }

    /// 在 cached_widgets 中查找 Button 的 @click handler（不加锁，使用缓存位置匹配）
    fn find_click_handler_for_button(&self, btn: &crate::component::widget::button::Button) -> Option<String> {
        let (bx, by) = btn.get_position();
        let (bw, bh) = btn.get_size();
        for cw in self.cached_widgets.borrow().iter() {
            if cw.tag != "Button" {
                continue;
            }
            if (cw.x - bx).abs() < 1.0 && (cw.y - by).abs() < 1.0 && (cw.width - bw).abs() < 1.0 && (cw.height - bh).abs() < 1.0 {
                return cw.click_handler.clone();
            }
        }
        None
    }

    /// 处理内容区域的鼠标移动，返回是否有状态变化需要重绘
    /// 包含：拖拽中（Splitter/Slider）直接转发 + 普通 hover 处理
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_inside(mx, my) {
            // 鼠标移出容器：若上一个 hover 是 Tooltip，需注销其气泡 Overlay，
            // 否则气泡会残留悬浮在容器外（离开容器不会再进入下方 hover 逻辑）。
            // 气泡在 Overlay 层，注销即恢复背景快照擦除，无需整页重绘。
            let old_hover = self.hover_widget.borrow().clone();
            if let Some(old) = old_hover.as_ref() {
                let mut was_tip = false;
                // 旧 hover 为自定义组件时的「离开」复位标记（需重绘容器内容区才能抹掉 :hover 高亮）
                let mut inner_reset = false;
                if let Ok(mut w) = old.lock() {
                    if let Some(tip) =
                        w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                    {
                        tip.hide();
                        was_tip = true;
                    }
                    // 移出内容区时内层 Splitter 再也收不到移动事件，条悬停需就地归零
                    // （否则陈旧 `hovered_bar` 既让条停在提亮态、又让光标下钻读出过期形状）。
                    if let Some(splitter) =
                        w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    {
                        splitter.clear_bar_hover();
                    }
                    // 移出容器时旧 hover 若是内置臂都不匹配的组件（B 通道自定义组件），
                    // 需就地喂一次「离开」以复位 `:hover`，否则高亮永久残留在容器外侧。
                    if w.on_mouse_hover(false) {
                        self.mark_child_dirty(old);
                        inner_reset = true;
                    }
                }
                if was_tip {
                    let tid = self.template_id_of(old);
                    if tid != 0 {
                        self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                    }
                    *self.hover_widget.borrow_mut() = None;
                }
                // 鼠标移出容器：内置 Button 的 :hover / :pressed 也须就地复位，
                // 否则「进入 →」等自绘按钮会永久停在悬停实心态（鼠标已移到顶栏）。
                let mut btn_reset = false;
                if let Ok(mut w) = old.lock()
                    && let Some(btn) =
                        w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && (btn.is_hovered || btn.is_pressed)
                {
                    btn.is_hovered = false;
                    btn.is_pressed = false;
                    self.mark_child_dirty(old);
                    btn_reset = true;
                }
                *self.hover_widget.borrow_mut() = None;
                // 鼠标移出容器时同样要给内容区 hover-enabled 的 MouseArea 补发 @mouseleave，
                // 否则卡片悬浮态（上浮 2px / 边框与按钮变色）会永久卡在最后一个卡片上。
                let hover_left = if let Some(old) = self.mouse_area_hover.take() {
                    self.pending_events.borrow_mut().push(
                        crate::event::event::Event::new(crate::event::event::EventType::MouseLeave, old));
                    true
                } else {
                    false
                };
                return was_tip || inner_reset || btn_reset || hover_left;
            }
            let hover_left = if let Some(old) = self.mouse_area_hover.take() {
                self.pending_events.borrow_mut().push(
                    crate::event::event::Event::new(crate::event::event::EventType::MouseLeave, old));
                true
            } else {
                false
            };
            return hover_left;
        }
        // 与点击一致：先用当前几何刷新布局（几何未变时 prepare_layout 会早退，开销可忽略），
        // 确保 hover 命中矩形与绘制位置对齐，避免高亮/命中串到上一个组件。
        self.prepare_layout();

        let adjusted_y = my + self.scroll_offset;
        // 横向滚动：hover 命中同样将屏幕 x 折算为内容空间 x，使内部组件 hover/嵌套转发带上横向偏移。
        let mx = mx + self.scroll_offset_x;
        let mut changed = false;

        // 1. 先检查是否有正在拖拽的组件（Splitter/Slider），拖拽时不做 bounds 检查。
        //    只遍历拖拽候选（数量极少），避免对全部交互组件逐个 downcast。
        let drag_candidates = self.find_drag_candidates();
        for widget_ptr in &drag_candidates {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if (old_ratio - splitter.split_ratio).abs() > 0.001 {
                            changed = true;
                        }
                        continue;
                    }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered {
                            changed = true;
                            self.mark_child_dirty(widget_ptr);
                        }
                        continue;
                    }
            }
        }
        if changed {
            return true;
        }

        // 2. 正常处理 hover
        // 优化：先以缓存矩形（内容空间坐标，随滚动不变，RefCell 一次免锁读取）做命中检测，
        // 只对「当前命中组件」与「上一个 hover 组件」加锁处理，避免对全部交互组件逐一
        // lock() + get_position() + 多次 downcast（元素多时卡顿主因）。
        let matched: Option<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().find(|c| {
                // interactive_widgets 已按可交互能力预筛（含 Canvas 等能力驱动组件），
                // 此处不再重复 is_interactive_tag 门控，否则能力驱动组件会被排除。
                mx >= c.x && mx <= c.x + c.width
                    && adjusted_y >= c.y && adjusted_y <= c.y + c.height
            }).map(|c| c.widget.clone())
        };

        let old_hover = self.hover_widget.borrow().clone();

        // 命中组件与上一个不同：先清除上一个的 hover（按钮/列表/树），只处理 1 个组件
        if let Some(old) = old_hover.as_ref() {
            let same = matched.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, old));
            if !same
                && let Ok(mut w) = old.lock() {
                    if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                        // 移出 Carousel：清除箭头/指示点高亮
                        if carousel.hover_prev || carousel.hover_next || carousel.hover_dot.is_some() {
                            carousel.hover_prev = false;
                            carousel.hover_next = false;
                            carousel.hover_dot = None;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        // 移出 Splitter：条悬停态需归零（② 的光标下钻读该状态，陈旧即误报）
                        if splitter.clear_bar_hover() {
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        if btn.is_hovered {
                            btn.is_hovered = false;
                            btn.is_pressed = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        use crate::operation::hoverable::Hoverable;
                        if list.is_hovered() {
                            list.clear_hover();
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                        // 移出 GridView：不清就会把离开前那一格一直画成悬停色
                        // （`is_hovered` / `clear_hover` 都是本件自带方法，无需 Hoverable 导入）
                        if grid.is_hovered() {
                            grid.clear_hover();
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        use crate::operation::hoverable::Hoverable;
                        if tree.is_hovered() {
                            tree.clear_hover();
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                        // 鼠标移出 Badge：清除其内部子组件（Button/Label）的 hover 态
                        if badge.clear_content_interaction() {
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        // 移出 Input：清除 hover（否则清除按钮 × 常驻不消失）
                        if input.is_hovered {
                            input.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>() {
                        // 移出 Link：清除 hover，恢复基础文字色（否则变色状态残留在离开后的位置）
                        if link.is_hovered {
                            link.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        // 移出 Pagination：清除卡片悬停高亮
                        if pg.clear_hover() {
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        // 移出 ColorPicker：清除色块悬停态
                        if cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        // 移出 Cascader：清除输入框悬停态
                        if ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        // 移出 TreeSelect：清除输入框悬停态
                        if ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        // 移出 Dropdown：清除触发器悬停态（展开中的面板由其自身移出逻辑收起，不在此抢）
                        if dd.is_hovered && !dd.is_expanded {
                            dd.is_hovered = false;
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(tool_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::tool_bar::ToolBar>() {
                        // 移出 ToolBar：清除按钮悬停态
                        if tool_bar.buttons.iter().any(|b| b.is_hovered) {
                            tool_bar.handle_hover(-1.0, -1.0);
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                    } else if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        // 移出 MenuBar：清除顶级菜单悬停态；若此前展开则收起并冒泡注销 Overlay
                        menu_bar.scroll_offset = self.scroll_offset;
                        let tid = self.template_id_of(old);
                        let (base_changed, _panel_changed, action) = menu_bar.handle_mouse_move(-1.0, -1.0, tid);
                        if base_changed {
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                        match action {
                            crate::component::widget::menu_bar::MenuBarHoverAction::Register(entry) => {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(entry));
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::Unregister => {
                                if tid != 0 {
                                    self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                                }
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::None => {}
                        }
                    }
                }
        }

        // 处理当前命中组件的 hover（最多 1 个组件加锁）
        if let Some(m) = matched.as_ref()
            && let Ok(mut w) = m.lock() {
                if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                    // Carousel hover：箭头/指示点高亮，状态变化时登记脏区
                    let before = (carousel.hover_prev, carousel.hover_next, carousel.hover_dot);
                    carousel.handle_mouse_move(mx, adjusted_y);
                    if (carousel.hover_prev, carousel.hover_next, carousel.hover_dot) != before {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(inner) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    // 嵌套 ScrollView hover 转发（传外层内容空间坐标 adjusted_y）
                    inner.viewport_width = 0.0;
                    if inner.handle_content_mouse_move(mx, adjusted_y) {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                    // 内层 Tooltip/Select 冒泡的 Overlay 注册/注销请求继续上冒给 registry
                    let inner_overlays = inner.take_pending_overlay();
                    if !inner_overlays.is_empty() {
                        self.pending_overlay.borrow_mut().extend(inner_overlays);
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    use crate::operation::hoverable::Hoverable;
                    let was_hovered = splitter.is_hovered;
                    splitter.handle_mouse_move(mx, adjusted_y);
                    if was_hovered != splitter.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    use crate::operation::hoverable::Hoverable;
                    let was_hovered = slider.is_hovered;
                    slider.handle_mouse_move(mx, adjusted_y);
                    if was_hovered != slider.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let was_hovered = btn.is_hovered;
                    btn.is_hovered = true;
                    btn.is_pressed = false;
                    if was_hovered != btn.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    use crate::operation::hoverable::Hoverable;
                    // 必须比行级索引而非 is_hovered()：行 A→B 时「是否有悬停」不变，只比布尔
                    // 会漏掉整条行切换；且不登记脏子件时，本容器渲染会命中「无脏子组件早退」，
                    // 悬停高亮永远停在某一帧，表现为光标在此行、亮的却是旧行。
                    let was_index = list.get_hovered_index();
                    list.handle_mouse_move(mx, adjusted_y);
                    if was_index != list.get_hovered_index() {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // 内层 GridView：与上面 List 臂同一教训——比单元号而非布尔
                    // （格 A→B 时「是否有悬停」不变），且必须登记脏子件，否则本容器渲染会
                    // 命中「无脏子组件早退」，高亮永远停在旧格。
                    use crate::operation::hoverable::Hoverable;
                    let was_cell = grid.get_hovered_index();
                    grid.handle_mouse_move(mx, adjusted_y);
                    if was_cell != grid.get_hovered_index() {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    use crate::operation::hoverable::Hoverable;
                    let was_row = tree.get_hovered_row_index();
                    tree.handle_mouse_move(mx, adjusted_y);
                    if was_row != tree.get_hovered_row_index() {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 内部 Table：行悬停高亮 + 下拉(枚举)列选项面板悬停高亮（面板展开时）。
                    // 仅当悬停行/列/下拉项真正变化时才登记脏区重绘，避免每次移动都整表重绘导致卡顿。
                    if table.handle_mouse_move_changed(mx, adjusted_y) {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    // 鼠标进入 Badge：转发 hover 到内部子组件（Button/Label）
                    if badge.handle_content_mouse_move(mx, adjusted_y) {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    // 内部 DatePicker：输入框 hover / 展开面板的单元格 hover
                    datepicker.scroll_offset = self.scroll_offset;
                    let (base_changed, _panel_changed) = datepicker.handle_mouse_move(mx, my);
                    if base_changed {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    // 内部 ColorPicker：色块 hover（面板内交互经 Overlay 命中/拖拽续传路径处理）
                    cp.scroll_offset = self.scroll_offset;
                    let (base_changed, _panel_changed) = cp.handle_mouse_move(mx, my);
                    if base_changed {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    // 内部 Cascader：输入框 hover（面板内交互经 Overlay 命中路径处理）
                    ca.scroll_offset = self.scroll_offset;
                    let (base_changed, _panel_changed) = ca.handle_mouse_move(mx, my);
                    if base_changed {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    // 内部 TreeSelect：输入框 hover（面板内交互经 Overlay 命中路径处理）
                    ts.scroll_offset = self.scroll_offset;
                    let (base_changed, _panel_changed) = ts.handle_mouse_move(mx, my);
                    if base_changed {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                    // 内部 Dropdown 触发器 hover（`trigger: "hover"` 的 150ms 防抖展开也在此驱动，
                    // 展开请求经 pending_overlay 冒泡给 registry 注册）。面板展开后的行 hover 不经此处：
                    // 鼠标落在 Overlay bounds 内时注册表走早退分支，由 widget_trait 里的 Dropdown 臂接手。
                    use crate::operation::hoverable::Hoverable;
                    dd.scroll_offset = self.scroll_offset;
                    dd.viewport = (self.viewport_width, self.viewport_height);
                    dd.clamp_panel_scroll();
                    let tid = self.template_id_of(m);
                    let was_hovered = dd.is_hovered;
                    let was_expanded = dd.is_expanded;
                    dd.handle_mouse_move(mx, adjusted_y);
                    if was_hovered != dd.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                    if !was_expanded && dd.is_expanded {
                        self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(dd.create_overlay_entry(tid)));
                    }
                    if let Some(vis) = dd.take_pending_visible_change() {
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::VisibleChange, tid)
                                .with_value(if vis { "true" } else { "false" }),
                        );
                    }
                } else if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    // 悬停 Input：置 is_hovered，使可清除输入框的 × 按钮显示（否则清除按钮永不出现）
                    let was_hovered = input.is_hovered;
                    input.is_hovered = true;
                    if was_hovered != input.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    // 悬停 Pagination：卡片级命中高亮（组件内纯估算布局命中，与绘制一致）
                    if pg.handle_move(mx, adjusted_y) {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>() {
                    // 悬停 Link：置 is_hovered 使文字变色（handle_hover 内部已按 disabled 早退），
                    // 仅在悬停态真正变化时登记脏区，避免每次移动都重绘。
                    let was_hovered = link.is_hovered;
                    link.handle_hover(mx, adjusted_y);
                    if was_hovered != link.is_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(tool_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::tool_bar::ToolBar>() {
                    // 内部 ToolBar：按钮悬停高亮（内容坐标）。仅在悬停态真正变化时登记脏区，
                    // 否则每次鼠标移动都会让整个 ToolBar 重绘（返回 changed=true 还会使外层
                    // ScrollView 把内层整块区域重绘），是滚动/悬停卡顿的隐患。
                    let old_hovered: u32 = tool_bar.buttons.iter().filter(|b| b.is_hovered).count() as u32;
                    tool_bar.handle_hover(mx, adjusted_y);
                    let new_hovered: u32 = tool_bar.buttons.iter().filter(|b| b.is_hovered).count() as u32;
                    if old_hovered != new_hovered {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                } else if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    // 内部 MenuBar：滑过顶级菜单即展开/切换（handle_mouse_move 以内容 mx + 屏幕 my 计算），
                    // 展开/收起的 Overlay 冒泡给 registry（与点击路径同构）。
                    menu_bar.scroll_offset = self.scroll_offset;
                    let tid = self.template_id_of(m);
                    let (base_changed, _panel_changed, action) = menu_bar.handle_mouse_move(mx, my, tid);
                    if base_changed {
                        changed = true;
                        self.mark_child_dirty(m);
                    }
                    match action {
                        crate::component::widget::menu_bar::MenuBarHoverAction::Register(entry) => {
                            self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(entry));
                        }
                        crate::component::widget::menu_bar::MenuBarHoverAction::Unregister => {
                            if tid != 0 {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            }
                        }
                        crate::component::widget::menu_bar::MenuBarHoverAction::None => {}
                    }
                }
            }

        // 通用悬停兜底：内容区里的 B 通道自定义组件不匹配上面两条内置 downcast 链
        //（清除链 + 命中链），`:hover` 的状态跃变只能由此代转——仅在「命中者与上一个 hover 不同」时
        // 对旧者喂 false、对新者喂 true（与内置臂同口径：跃变才标脏）。
        // 内置组件未覆写 on_mouse_hover → no-op，零回归。
        {
            let same_hover = matched
                .as_ref()
                .is_some_and(|m| old_hover.as_ref().is_some_and(|o| std::sync::Arc::ptr_eq(m, o)));
            if !same_hover {
                if let Some(old) = old_hover.as_ref()
                    && let Ok(mut w) = old.lock()
                        && w.on_mouse_hover(false) {
                            changed = true;
                            self.mark_child_dirty(old);
                        }
                if let Some(m) = matched.as_ref()
                    && let Ok(mut w) = m.lock()
                        && w.on_mouse_hover(true) {
                            changed = true;
                            self.mark_child_dirty(m);
                        }
            }
        }

        // Tooltip：进入目标区注册气泡 Overlay（浮于内容之上、不受 ScrollView 视口裁剪），
        // 离开目标区注销。气泡不再画进内容层（无需整页重绘），统一经 Overlay 快照
        // 合成路径显示/擦除。
        {
            let same_tip = matched
                .as_ref()
                .is_some_and(|m| old_hover.as_ref().is_some_and(|o| std::sync::Arc::ptr_eq(m, o)));
            if !same_tip {
                // 离开旧 Tooltip：注销其气泡 Overlay（未注册时 registry 侧为无操作）
                if let Some(old) = old_hover.as_ref()
                    && let Ok(mut w) = old.lock()
                        && let Some(tip) =
                            w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                        {
                            tip.hide();
                            let tid = self.template_id_of(old);
                            if tid != 0 {
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Unregister(tid));
                            }
                        }
                // 进入新 Tooltip：创建并注册 Overlay 条目
                if let Some(m) = matched.as_ref()
                    && let Ok(mut w) = m.lock()
                        && let Some(tip) =
                            w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                        {
                            // 边界检测窗口尺寸用视口几何，避免默认 800x600 误裁剪。
                            tip.window_width = if self.viewport_width > 0.0 { self.viewport_width } else { self.x + self.width };
                            tip.window_height = self.y + self.height;
                            // 直接以完全不透明态显示（demo 不做起始淡入动画，避免逐帧重注册开销）。
                            tip.fade_in_progress = 1.0;
                            tip.is_fading = false;
                            let tid = self.template_id_of(m);
                            if tid != 0 {
                                // Overlay 用屏幕坐标：注册时把内容坐标临时折算为屏幕坐标
                                // （同 render_template_content 的偏移绘制手法），用完恢复。
                                let (cx, cy) = (tip.x, tip.y);
                                tip.x = cx - self.scroll_offset_x;
                                tip.y = cy - self.scroll_offset;
                                let entry = tip.create_overlay_entry(tid);
                                tip.x = cx;
                                tip.y = cy;
                                self.pending_overlay.borrow_mut().push(InnerSelectOverlayReq::Register(entry));
                            }
                        }
            }
        }

        // MouseArea 悬停进入/离开（与顶层 widget_trait 同口径）：内容区里的 transparent
        // 覆盖层同样支持 `hover-enabled` + @mouseenter/@mouseleave，供卡片悬浮反馈使用。
        {
            let mut now_hover: Option<u64> = None;
            let mut now_local: Option<(f32, f32)> = None;
            {
                let cw = self.interactive_widgets.borrow();
                for c in cw.iter() {
                    if c.tag != "MouseArea"
                        || !(mx >= c.x && mx <= c.x + c.width && adjusted_y >= c.y && adjusted_y <= c.y + c.height) {
                        continue;
                    }
                    if let Ok(mut w) = c.widget.lock()
                        && let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                        && area.hover_active() {
                            if let Some((lx, ly)) = area.try_hover(mx, adjusted_y) {
                                now_hover = Some(c.template_id);
                                now_local = Some((lx, ly));
                            }
                            break;
                        }
                }
            }
            let prev = self.mouse_area_hover.get();
            if prev != now_hover {
                if let Some(old) = prev {
                    self.pending_events.borrow_mut().push(
                        crate::event::event::Event::new(crate::event::event::EventType::MouseLeave, old));
                }
                if let Some(cur) = now_hover {
                    self.pending_events.borrow_mut().push(
                        crate::event::event::Event::new(crate::event::event::EventType::MouseEnter, cur));
                }
                self.mouse_area_hover.set(now_hover);
            }
            if let (Some(cur), Some((lx, ly))) = (now_hover, now_local) {
                self.pending_events.borrow_mut().push(
                    crate::event::event::Event::new(crate::event::event::EventType::MouseMove, cur)
                        .with_value(format!("{:.1},{:.1}", lx, ly)));
            }
        }

        *self.hover_widget.borrow_mut() = matched.clone();
        changed
    }

    /// 处理内容区正在拖拽的 Slider/Splitter（由 registry 的 handle_mouse_drag 转发）。
    ///
    /// 返回 `(是否有组件在拖拽, [(内部组件 template_id, 新值)])`。内部 Slider 拖动时
    /// 实时更新值、登记局部重绘，并把值变化以 (id, value) 冒泡给 registry 用于派发
    /// `@input`（内部组件的 @event handler 以 component.id 注册，template_id 与之相等）。
    /// 与 `handle_content_mouse_move` 不同：拖拽时鼠标可能移出容器 bounds，故不做 is_inside 早退。
    pub fn handle_content_drag(&mut self, mx: f32, my: f32, render: &dyn Render) -> (bool, Vec<(u64, huiyu_gui_common::Value)>) {
        // 内容空间坐标：y 需加回滚动偏移；拖拽中不做 bounds 早退
        let adjusted_y = my + self.scroll_offset;
        // 横向滚动：拖拽路径同样把屏幕 x 折算为内容空间 x（Splitter/Slider/Input/TextArea/RichEditor 均以其内容位置为基准）。
        let mx = mx + self.scroll_offset_x;
        let mut any_dragging = false;
        let mut inputs: Vec<(u64, huiyu_gui_common::Value)> = Vec::new();
        // 内部 Canvas 拖拽：目标已登记 → 派发 @mousedrag（画布局部坐标），按 event_throttle_ms 前缘节流。
        // 拖拽态必须保持（即使本采样点被节流丢弃），直到抬起清除目标。
        let dragging_canvas = self.dragging_canvas.borrow().clone();
        if let Some((tid, widget)) = dragging_canvas {
            any_dragging = true;
            let (ox, oy, throttle) = match widget.lock() {
                Ok(w) => {
                    if let Some(c) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                        (c.x, c.y, c.event_throttle_ms)
                    } else if let Some(a) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>() {
                        (a.x, a.y, a.event_throttle_ms)
                    } else {
                        (0.0, 0.0, 0)
                    }
                }
                Err(_) => (0.0, 0.0, 0),
            };
            let lx = mx - ox;
            let ly = adjusted_y - oy;
            let now = crate::common::time_compat::Instant::now();
            let dispatch = throttle == 0 || match self.canvas_drag_last_at.borrow().as_ref() {
                Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                None => true,
            };
            if dispatch {
                *self.canvas_drag_last_at.borrow_mut() = Some(now);
                self.pending_events.borrow_mut().push(
                    crate::event::event::Event::new(crate::event::event::EventType::MouseDrag, tid)
                        .with_value(format!("{:.1},{:.1}", lx, ly)),
                );
            }
        }
        let drag_candidates = self.find_drag_candidates();
        for widget_ptr in &drag_candidates {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if (old_ratio - splitter.split_ratio).abs() > 0.001 {
                            self.mark_child_dirty(widget_ptr);
                        }
                    } else if let Some((cid, ratio, changed)) = splitter.drag_inner_bar(mx, adjusted_y) {
                        // S4 嵌套条：内层条由按下深钻起拖，拖拽续传需本宿主代喂（条拖拽只改
                        // 比例、无需 Render）。比例变化以**子件 id** 冒泡 @input，与顶层同口径。
                        any_dragging = true;
                        if changed {
                            inputs.push((cid, ratio.into()));
                        }
                        // 面板几何已变：仅标脏子件清不掉旧条轨迹，整块重绘
                        self.mark_child_dirty(widget_ptr);
                        self.needs_full_redraw.set(true);
                    }
                    continue;
                }
                // 跟手拖拽（内容空间坐标，与按下同一惯例）。处于 Dragging 态即保持
                // 拖拽目标存活（any_dragging=true），否则方向未锁定时 registry 会因本帧无拖拽而清除
                // dragging_widget_id，后续移动再也路由不到内部 SwipeLayout（永远无法锁定水平方向）。
                // 方向锁定后 handle_mouse_drag 返回 true → 跟手偏移并标脏局部重绘。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                    if matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }) {
                        any_dragging = true;
                        if swipe.handle_mouse_drag(mx, adjusted_y) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                    continue;
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if slider.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_key = slider.drag_key();
                        slider.handle_mouse_move(mx, adjusted_y);
                        // 值变化才登记重绘并冒泡 @input（区间模式任一柄变化即派发并携带双值）
                        if slider.drag_key() != old_key {
                            let tid = self.template_id_of(widget_ptr);
                            inputs.push((tid, slider.event_value()));
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                    continue;
                }
                // Input：拖拽选区
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging && !input.is_disabled {
                        any_dragging = true;
                        if input.update_drag_selection(mx, render) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                    continue;
                }
                // TextArea：滚动条拖拽 / 拖拽选区
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        any_dragging = true;
                        textarea.update_resize(mx, adjusted_y);
                        // 实时把拖出的尺寸写回内容模板的 width/height 显式属性并整体失效布局缓存，
                        // 令下一帧 prepare_layout 按流式布局重算——TextArea 下方的兄弟组件随其新高度
                        // 实时向下让位（顶开），避免被拖大的 TextArea 直接盖住（用户反馈冻结兄弟位
                        // 置导致遮挡更严重）。update_resize 按「按下初始尺寸+累计位移」算绝对值，故逐帧
                        // 回写模板不会形成反馈漂移；内容总高随之更新，溢出时可正常滚动。
                        let cid = self.template_id_of(widget_ptr);
                        if cid != 0 {
                            self.set_template_size_attr(cid, "width", textarea.width);
                            self.set_template_size_attr(cid, "height", textarea.height);
                            self.cached_layout.replace(None);
                        }
                        self.mark_child_dirty(widget_ptr);
                        self.needs_full_redraw.set(true);
                    } else if textarea.is_scrollbar_dragging {
                        any_dragging = true;
                        textarea.scroll_from_drag(adjusted_y, render);
                        self.mark_child_dirty(widget_ptr);
                    } else if textarea.is_dragging {
                        any_dragging = true;
                        if textarea.update_drag_selection(mx, adjusted_y, render) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                }
                // RichEditor：滚动条拖拽 / 拖拽选区
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_scrollbar_dragging {
                        any_dragging = true;
                        rich.scroll_from_drag(adjusted_y, render);
                        self.mark_child_dirty(widget_ptr);
                    } else if rich.is_dragging {
                        any_dragging = true;
                        if rich.update_drag_selection(mx, adjusted_y, render) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                    continue;
                }
                // Tab：标签条溢出滚动条滑块拖拽（mx/adjusted_y 已折算为内容空间，与按下命中一致）
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.is_strip_dragging() {
                        any_dragging = true;
                        if tab.handle_strip_drag(mx, adjusted_y) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                    continue;
                }
                // Table：自身横/纵向滚动条滑块拖拽，或单元格文本划选跟手。
                // 坐标必须沿用按下同一惯例（内容空间：mx/adjusted_y 均已加回外层偏移），
                // 否则 scrollbar_drag_start_* 与移动量不在同一基准上，拖拽会跳变。
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_scrollbar_dragging() {
                        any_dragging = true;
                        if table.handle_mouse_drag(mx, adjusted_y) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    } else if table.is_text_pressing() {
                        any_dragging = true;
                        if table.handle_text_drag(mx, render) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                }
                // D2：Scene3D 轨道拖拽旋转（内容空间坐标与按下同一惯例；拖拽态必须保持，
                // 姿态有增量才标脏局部重绘→Scene3D.render 重新收集新相机姿态）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_dragging {
                        any_dragging = true;
                        if s3d.orbit_drag(mx, adjusted_y) {
                            self.mark_child_dirty(widget_ptr);
                        }
                    }
                }
            }
        }
        (any_dragging, inputs)
    }

    /// 取出并清空内部组件冒泡的语义事件（供 registry 在派发点击后消费）
    pub fn take_pending_events(&self) -> Vec<crate::event::event::Event> {
        std::mem::take(&mut *self.pending_events.borrow_mut())
    }

    /// 复位本 ScrollView 内所有嵌套 List / GridView 的待提交点击（顶层 registry 每次按下前统一调用）。
    pub fn cancel_pending_list_presses(&mut self) {
        let lists: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "List" || c.tag == "GridView")
                .map(|c| c.widget.clone())
                .collect()
        };
        for wp in lists {
            if let Ok(mut w) = wp.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.cancel_pending_press();
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    grid.cancel_pending_press();
                }
            }
        }
    }

    /// 抬起提交：对本 ScrollView 内仍持有 pending 的 List / GridView 落定选中并生成 @click（含行模板
    /// 子件 @click），返回收集到的事件；命中的子件登记为脏子组件以便增量重绘。由顶层
    /// registry 处理 MouseClickEvent 时委托调用。
    pub fn commit_pending_list_clicks(&mut self) -> Vec<crate::event::event::Event> {
        let mut events = Vec::new();
        let lists: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "List" || c.tag == "GridView")
                .map(|c| c.widget.clone())
                .collect()
        };
        for wp in lists {
            if let Ok(mut w) = wp.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.has_pending_press() {
                        let tid = self.template_id_of(&wp);
                        events.extend(list.build_pending_click_events(tid));
                        self.mark_child_dirty(&wp);
                    }
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // GridView：与内层 List 同一提交泵，事件源 id 取该格的模板 id
                    if grid.has_pending_press() {
                        let tid = self.template_id_of(&wp);
                        events.extend(grid.build_pending_click_events(tid));
                        self.mark_child_dirty(&wp);
                    }
                }
            }
        }
        events
    }

    /// 内容区 Button 的按下态复位（可独立调用，供 `Widget::on_mouse_release` 在
    /// 「TabPage → ScrollView」这类不经 registry 顶层 release 臂的嵌套里复用）。
    ///
    /// `handle_content_click` 命中内嵌按钮时会置 `is_pressed = true`，但这些按钮不在
    /// registry 顶层 `widgets` 里，顶层的 Button 复位臂遍历不到；通用兜底
    /// `on_mouse_release` 对内置 Button 又是 no-op。不清除就会每点一次留下一颗永久
    /// `:pressed` 的按钮——浅色主题下是 `theme.button_bg_pressed` (#d9ecff) 浅蓝底，
    /// 盖掉 DSL 写的 `background-color`（当前项因 `is_active` 优先级更高才看着正常）。
    /// 与此前 Badge / ToolBar 的内部按钮回收同口径：抬起无条件清 pressed 并标脏主体，
    /// 让内嵌按钮在增量帧里重画回常态底色。
    fn clear_inner_button_pressed(&mut self) -> bool {
        let inner_buttons: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Button").map(|c| c.widget.clone()).collect()
        };
        let mut changed = false;
        for wp in inner_buttons {
            if let Ok(mut w) = wp.lock()
                && let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.is_pressed {
                        btn.handle_release();
                        self.mark_child_dirty(&wp);
                        changed = true;
                    }
        }
        changed
    }

    /// 处理鼠标释放（结束滑块拖拽 + 转发到 child Splitter/Slider/Tree/List/Table/Canvas）
    /// `mx, my` 为屏幕坐标，供内部 Canvas 计算抬起时的画布局部坐标。
    pub fn handle_mouse_release(&mut self, mx: f32, my: f32) -> bool {
        let was_dragging = self.is_thumb_dragging;
        self.is_thumb_dragging = false;
        // 横向滑块拖拽同样在释放时复位（与纵向独立）。
        let was_dragging_x = self.is_thumb_dragging_x;
        self.is_thumb_dragging_x = false;

        let mut any_released = was_dragging || was_dragging_x;
        // 内部 Canvas：抬起若正在拖拽 → 派发 @mouseup（画布局部坐标），清除拖拽目标，
        // 结束一次「按下-拖拽-抬起」序列（与顶层 Canvas 语义一致）。
        let dragging_canvas = self.dragging_canvas.borrow().clone();
        if let Some((tid, widget)) = dragging_canvas {
            let adjusted_y = my + self.scroll_offset;
            let mx = mx + self.scroll_offset_x;
            let mut is_mouse_area = false;
            let mut inside = false;
            let (ox, oy) = match widget.lock() {
                Ok(mut w) => {
                    if let Some(a) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                        is_mouse_area = true;
                        inside = a.is_inside(mx, adjusted_y);
                        a.is_pressed = false;
                        (a.x, a.y)
                    } else if let Some(c) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                        (c.x, c.y)
                    } else {
                        (0.0, 0.0)
                    }
                }
                Err(_) => (0.0, 0.0),
            };
            let lx = mx - ox;
            let ly = adjusted_y - oy;
            self.pending_events.borrow_mut().push(
                crate::event::event::Event::new(crate::event::event::EventType::MouseUp, tid)
                    .with_value(format!("{:.1},{:.1}", lx, ly)),
            );
            // MouseArea：抬起点在区域内 → 依 QML onClicked 语义补发 @click
            if is_mouse_area && inside {
                self.pending_events.borrow_mut().push(
                    crate::event::event::Event::new(crate::event::event::EventType::Click, tid)
                        .with_value(format!("{:.1},{:.1}", lx, ly)),
                );
            }
            *self.dragging_canvas.borrow_mut() = None;
            *self.canvas_drag_last_at.borrow_mut() = None;
            any_released = true;
        }
        // 优化：只遍历拖拽候选（Splitter/Slider，通常 0~2 个），避免对全部交互组件加锁遍历
        let candidates = self.find_drag_candidates();
        for widget_ptr in &candidates {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::clickable::Clickable;
                        splitter.handle_mouse_release();
                        // S3：内部 Splitter 抬起同样冒泡 @change（定值），与顶层语义对齐
                        let tid = self.template_id_of(widget_ptr);
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                    .with_value(splitter.split_ratio),
                            );
                        }
                        any_released = true;
                    } else if splitter.is_inner_bar_dragging() {
                        // S4 嵌套条抬起：内层复位拖拽态并以子件 id 冒泡 @change（与拖拽期 @input 对称）
                        splitter.handle_content_mouse_release(mx, my);
                        self.pending_events.borrow_mut().extend(splitter.take_pending_events());
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                }
                // 抬起触发吸附/回弹（其忽略坐标，只看自身拖拽态）。返回 true
                // 表示进入 Snapping 动画，需标脏并交由 tick_animations 逐帧推进回弹/展开。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                    if swipe.handle_mouse_release(mx, my) {
                        any_released = true;
                        self.mark_child_dirty(widget_ptr);
                    }
                    continue;
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_dragging {
                        use crate::operation::clickable::Clickable;
                        slider.handle_mouse_release();
                        any_released = true;
                    }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_dragging {
                        input.end_drag_selection();
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        let (nw, nh) = (textarea.width, textarea.height);
                        textarea.end_resize();
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                        // 持久化拖拽得到的尺寸：写回内容模板的 width/height 显式属性（供窗口刷新/
                        // 重建后仍保持新尺寸），并整体失效布局缓存，令 prepare_layout 按流式布局重算，
                        // 使 TextArea 下方兄弟组件按其新高度正确让位（顶开、不被遮挡）。拖拽期已逐帧
                        // 同样回写+失效，故此处最终失效不会造成松手跳变。
                        let cid = self.template_id_of(widget_ptr);
                        if cid != 0 {
                            self.set_template_size_attr(cid, "width", nw);
                            self.set_template_size_attr(cid, "height", nh);
                            self.cached_layout.replace(None);
                        }
                        self.needs_full_redraw.set(true);
                    }
                    if textarea.is_scrollbar_dragging {
                        textarea.is_scrollbar_dragging = false;
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                    if textarea.is_dragging {
                        textarea.end_drag_selection();
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_scrollbar_dragging {
                        rich.is_scrollbar_dragging = false;
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                    if rich.is_dragging {
                        rich.end_drag_selection();
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                    continue;
                }
                // Tab：结束标签条溢出滚动条滑块拖拽（否则拖拽态永久残留）
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.end_strip_drag() {
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                // D2：Scene3D 轨道拖拽结束（抬起复位拖拽态并标脏，末帧姿态落入收集器）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_dragging {
                        s3d.end_orbit_drag();
                        self.mark_child_dirty(widget_ptr);
                        any_released = true;
                    }
                }
            }
        }

        // 内部滚动组件（Tree/List/GridView/Table）自带小滚动条，其按下会置 is_dragging_scrollbar；
        // 这些组件不在 registry 顶层 widgets 中，顶层 handle_mouse_release 遍历不到，
        // 必须由 ScrollView 转发释放——否则拖拽状态永久残留，影响后续点击/滚动视觉反馈。
        let inner_scrollers: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "Tree" || c.tag == "List" || c.tag == "GridView" || c.tag == "Table")
                .map(|c| c.widget.clone())
                .collect()
        };
        for wp in inner_scrollers {
            if let Ok(mut w) = wp.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        tree.handle_mouse_released();
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
                } else if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.is_scrolling() {
                        list.handle_mouse_released();
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // GridView：不复位就会永久停在「正在拖自身滑块」，此后滚轮增量
                    // 全被上面 wheel 臂的 is_scrolling 门控吞掉，表现为网格再也滚不动。
                    if grid.is_scrolling() {
                        grid.handle_mouse_released();
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 内部 Table 拖完滚动条后若不复位，拖拽态会永久残留（后续点击被当成拖拽）；
                    // 只有真正在拖时才标脏，避免每次抬起都无谓重绘整张表格。
                    // 划选锚点同样抬起即清（选区保留供 Ctrl+C），否则松手后的悬停移动会继续改选区。
                    if table.is_scrollbar_dragging() || table.is_text_pressing() {
                        table.handle_mouse_released();
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
                }
            }
        }

        // Badge 内部子组件（Button）的按下态复位：内部 Button 不在 cached_widgets 中，
        // 只能由 Badge 转发释放；否则点击后按下视觉状态残留
        let badges: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "Badge")
                .map(|c| c.widget.clone())
                .collect()
        };
        for wp in badges {
            if let Ok(mut w) = wp.lock()
                && let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && badge.handle_content_mouse_release() {
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
        }

        // ToolBar 内部按钮按下态复位：点击按钮时 is_pressed 置位，需在释放时清除，
        // 否则按钮常驻高亮（内部 ToolBar 不进 registry 顶层 widgets，须由此转发）。
        let tool_bars: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "ToolBar").map(|c| c.widget.clone()).collect()
        };
        for wp in tool_bars {
            if let Ok(mut w) = wp.lock()
                && let Some(tool_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::tool_bar::ToolBar>()
                    && tool_bar.buttons.iter().any(|b| b.is_pressed) {
                        tool_bar.clear_pressed();
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
        }
        // 内容区 Button 的按下态回收（与 Badge / ToolBar 的内部按钮同口径）。
        any_released |= self.clear_inner_button_pressed();

        // 通用抬起兜底：内容区的 B 通道自定义组件既不属拖拽候选也不是内置类型，
        // 上面各回收段都扫不到它 → `:pressed` 按下态会永久残留。此处按内容空间坐标把「抬起」
        // 喂给全部交互子件（组件自维状态，非按下态自然返回 false）；抬起是低频操作，
        // 本次遍历成本可忽。内置组件未覆写 on_mouse_release → no-op，零回归。
        {
            let cx = mx + self.scroll_offset_x;
            let cy = my + self.scroll_offset;
            let inner_all: Vec<WidgetPtr> = {
                let cw = self.interactive_widgets.borrow();
                cw.iter().map(|c| c.widget.clone()).collect()
            };
            for wp in inner_all {
                if let Ok(mut w) = wp.lock()
                    && w.on_mouse_release(cx, cy) {
                        any_released = true;
                        self.mark_child_dirty(&wp);
                    }
            }
        }
        any_released
    }

    /// 处理内容区域双击：转发给命中的可编辑 Table（进入编辑 / 提交上一编辑）。
    /// 内部 Table 不进 registry 顶层 widgets，顶层 handle_mouse_dbclick 遍历不到，
    /// 必须由 ScrollView 冒泡转发——否则 ScrollView 内的表格双击无法进入编辑态。
    pub fn handle_mouse_dbclick(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_inside(mx, my) {
            return false;
        }
        self.ensure_content_widgets();
        self.prepare_layout();
        // c.x/c.y 为内容空间坐标，屏幕 my 需 +scroll_offset 折算为内容 y 才能命中
        let adjusted_y = my + self.scroll_offset;
        // 横向滚动：屏幕 x 同样折算为内容空间 x，使已横向滚动时仍能命中正确的内部 Table。
        let mx = mx + self.scroll_offset_x;
        let matched: Option<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().find(|c| {
                (c.tag == "Table" || c.tag == "MouseArea")
                    && mx >= c.x && mx <= c.x + c.width
                    && adjusted_y >= c.y && adjusted_y <= c.y + c.height
            }).map(|c| c.widget.clone())
        };
        if let Some(widget_ptr) = matched
            && let Ok(mut w) = widget_ptr.lock() {
                // MouseArea 双击（QML onDoubleClicked）：命中区域 → 冒泡 @doubleclick（局部坐标）
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>()
                    && area.enabled && area.accepts_left_press() {
                        let tid = self.template_id_of(&widget_ptr);
                        let lx = mx - area.x;
                        let ly = adjusted_y - area.y;
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(crate::event::event::EventType::DoubleClick, tid)
                                .with_value(format!("{:.1},{:.1}", lx, ly)),
                        );
                        return true;
                    }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    table.handle_mouse_dbclick(mx, adjusted_y);
                    self.mark_child_dirty(&widget_ptr);
                    self.needs_full_redraw.set(true);
                    return true;
                }
            }
        false
    }

    /// 取出内部 Table 最近一次提交编辑的记录 (table_template_id, row, field, value)，
    /// 供 registry 以对应 Table 的 component.id 发出 @change（与 TabControl 同模式）。
    pub fn take_inner_table_commits(&mut self) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        let tables: Vec<(u64, WidgetPtr)> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table")
                .map(|c| (c.template_id, c.widget.clone()))
                .collect()
        };
        for (tid, wp) in tables {
            if let Ok(mut w) = wp.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && let Some((row, field, value)) = table.take_last_committed() {
                        out.push((tid, row, field, value));
                    }
        }
        out
    }

    /// 失焦提交：对内部处于编辑态的 Table 调用 commit_edit 并收集变更记录。
    /// 点击落在表格外部时由顶层派发器调用（传入屏幕坐标 mx/my，当前实现不依赖坐标），
    /// 确保编辑单元格被提交并发出 @change。
    pub fn commit_inner_table_edits(&mut self, _mx: f32, _my: f32) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        let tables: Vec<(u64, WidgetPtr)> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table")
                .map(|c| (c.template_id, c.widget.clone()))
                .collect()
        };
        for (tid, wp) in tables {
            if let Ok(mut w) = wp.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing() {
                        table.commit_edit();
                        if let Some((row, field, value)) = table.take_last_committed() {
                            out.push((tid, row, field, value));
                        }
                        self.mark_child_dirty(&wp);
                        self.needs_full_redraw.set(true);
                    }
        }
        out
    }

    /// 设置内部缓存子组件的属性并登记局部重绘
    /// 供 registry.set_widget_attr 兜底：{{}} 绑定推送到 ScrollView 内部组件时使用。
    /// 除一级缓存组件外，还穿透 Badge 查找其内部持有的子组件（二级）。
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        self.set_inner_widget_attr_marked(widget_id, attr_name, value, true)
    }

    /// 同 [`Self::set_inner_widget_attr`]，但由调用方指明本次属性值是否**确有变化**：
    /// `mark_dirty == false` 时仍把值下发到子件（防与模型脱节），但不把该子件塞进
    /// `dirty_children` 局部重绘队列。
    ///
    /// 为什么必须这样：布局绑定重放每帧都会把 wrap 文本等非布局绑定整体重推一遍，
    /// 其中大量子件文本并未变化。若无条件 `mark_child_dirty`，这些未变子件会不断
    /// 累积在 `dirty_children` 里；下一次任意子件变化触发局部重绘时，它们会一起被
    /// 重画——多个分散矩形的包围盒轻易越过渲染器整幅 swizzle 阈值，退化成整屏刷新。
    pub fn set_inner_widget_attr_marked(
        &mut self,
        widget_id: u64,
        attr_name: &str,
        value: &str,
        mark_dirty: bool,
    ) -> bool {
        if let Some(widget_ptr) = self.find_widget_by_id(widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
            }
            if mark_dirty {
                self.mark_child_dirty(&widget_ptr);
            }
            return true;
        }
        // Badge 内部子组件不进一级缓存，需经 Badge 转发查找
        let badges: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter()
                .filter(|c| c.tag == "Badge")
                .map(|c| c.widget.clone())
                .collect()
        };
        for wp in badges {
            let hit = if let Ok(mut w) = wp.lock() {
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                    badge.set_child_attr(widget_id, attr_name, value)
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                if mark_dirty {
                    self.mark_child_dirty(&wp);
                }
                return true;
            }
        }
        false
    }

    /// 转发字符输入到内容组件（Input/TextArea 等）
    pub fn handle_char_input(&mut self, c: char) -> bool {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历。
        // 打字是高频连续输入，元素多时 O(n) 遍历会造成输入延迟。
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.insert_char(c);
                        // 冒泡内部 Input 的 @input（携带实时文本），供片段内的搜索框等逐字过滤。
                        // 与内部 Slider/Select 的 @change 冒泡同模式：以组件 template_id 为源。
                        let tid = self.template_id_of(wp);
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Input, tid)
                                    .with_value(input.text.clone()),
                            );
                        }
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.handle_char_input(c);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.on_char(c) {
                        self.mark_child_dirty(wp);
                        self.needs_full_redraw.set(true);
                        return true;
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // Splitter（S1 容器化）：聚焦目标是分隔器本体，字符需经其下钻到面板内
                    // 聚焦的 Input/TextArea；子件冒泡的 @input（携带组件 id）一并回收。
                    if splitter.handle_char_input(c) {
                        let evs = splitter.take_pending_events();
                        self.pending_events.borrow_mut().extend(evs);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                }
            }
        // 内部 Table 编辑态：把字符喂给正在编辑的单元格（Table 编辑不占用 focused_child）
        let tables: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table").map(|c| c.widget.clone()).collect()
        };
        for wp in tables {
            if let Ok(mut w) = wp.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing() && table.handle_edit_char(c) {
                        self.mark_child_dirty(&wp);
                        return true;
                    }
        }
        false
    }

    /// 转发按键事件到内容组件
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> bool {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历。
        // 取指针后立刻克隆并释放 `borrow()`：下方 Pagination 跳转框提交/取消需要写回
        // `focused_child`，若仍持有读借用再 `borrow_mut()` 会触发 RefCell 重入 panic，
        // 直接打死 UI 线程（表现为回车后整个界面卡死不再刷新）。
        let focused = self.focused_child.borrow().clone();
        if let Some(wp) = focused.as_ref()
            && let Ok(mut w) = wp.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        // 回车提交：冒泡 @confirm（event.value=当前文本）。
                        // 单行输入框不插入换行、文本未改变，无需 mark_child_dirty/@input。
                        if key == "Enter" {
                            let tid = self.template_id_of(wp);
                            if tid != 0 {
                                self.pending_events.borrow_mut().push(
                                    crate::event::event::Event::new(crate::event::event::EventType::Confirm, tid)
                                        .with_value(input.text.clone()),
                                );
                            }
                            return true;
                        }
                        // 其余按键（含 Ctrl+A/C/X/V 全选/复制/剪切/粘贴）统一交由组件处理。
                        if input.handle_key(key) {
                            // 删除/剪切/粘贴类按键改变了文本，需同步冒泡 @input（与 handle_char_input 一致）
                            if matches!(key, "Backspace" | "Delete" | "Ctrl+x" | "Ctrl+v") {
                                let tid = self.template_id_of(wp);
                                if tid != 0 {
                                    self.pending_events.borrow_mut().push(
                                        crate::event::event::Event::new(crate::event::event::EventType::Input, tid)
                                            .with_value(input.text.clone()),
                                    );
                                }
                            }
                            self.mark_child_dirty(wp);
                            return true;
                        }
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused
                        && textarea.handle_key(key, mods) { self.mark_child_dirty(wp); return true; }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused
                        && rich.handle_key(key, mods) { self.mark_child_dirty(wp); return true; }
                } else if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    if pg.is_jumper_focused() {
                        let before = pg.current;
                        let changed = match key {
                            "Backspace" => pg.on_backspace(),
                            "Enter" => pg.on_enter(),
                            "Escape" => pg.on_escape(),
                            _ => false,
                        };
                        if changed {
                            self.mark_child_dirty(wp);
                            self.needs_full_redraw.set(true);
                            if pg.current != before {
                                let tid = self.template_id_of(wp);
                                if tid != 0 {
                                    self.pending_events.borrow_mut().push(
                                        crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                                            .with_value(pg.current as f64),
                                    );
                                }
                            }
                            // 提交/取消后跳转框失焦，释放 focused_child 缓存
                            if !pg.is_jumper_focused() {
                                *self.focused_child.borrow_mut() = None;
                            }
                            return true;
                        }
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // Splitter：按键（退格/回车换行/光标移动等）同样经其下钻到聚焦子件，
                    // 与 handle_char_input 的容器转发口径一致。
                    if splitter.handle_key_event(key, mods) {
                        let evs = splitter.take_pending_events();
                        self.pending_events.borrow_mut().extend(evs);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                }
            }
        // 内部 Table 编辑态：Enter 提交 / Esc 取消 / Backspace·Delete 编辑单元格文本
        let tables: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table").map(|c| c.widget.clone()).collect()
        };
        for wp in tables {
            if let Ok(mut w) = wp.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() && table.handle_edit_key(key) {
                        self.mark_child_dirty(&wp);
                        self.needs_full_redraw.set(true);
                        return true;
                    }
                    // （用户需求「table 文本要能鼠标划选并复制」）：内层表格划选后的
                    // Ctrl+C——嵌套表不在顶层 widgets，只能经本转发命中（与编辑态键转发同位）。
                    if !table.is_editing() && key == "Ctrl+c" && table.copy_selected_text() {
                        self.mark_child_dirty(&wp);
                        return true;
                    }
                }
        }
        false
    }

    /// 向内部聚焦的文本输入组件派发 keydown/keyup（冒泡到 pending_events，携带内部 template id）。
    /// 仅生成事件供回调，**不**改变文本内容。返回是否命中聚焦输入组件（供外层收集冒泡事件）。
    pub fn dispatch_key_event(&mut self, ty: crate::event::event::EventType, key: &str) -> bool {
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                let hit = if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    input.is_focused && !input.is_disabled
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    ta.is_focused
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    rich.is_focused
                } else {
                    false
                };
                if hit {
                    let tid = self.template_id_of(wp);
                    if tid != 0 {
                        self.pending_events.borrow_mut().push(
                            crate::event::event::Event::new(ty, tid).with_value(key),
                        );
                    }
                    return true;
                }
            }
        false
    }

    /// 转发 IME 预编辑到内容组件
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.set_ime_preedit(Some(text.to_string()));
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.set_ime_preedit(Some(text.to_string()));
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.set_ime_preedit(Some(text.to_string()));
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // Splitter：预编辑（拼音等组合中间态）经其下钻到聚焦子件
                    if splitter.handle_ime_preedit(text) {
                        self.mark_child_dirty(wp);
                        return true;
                    }
                }
            }
        false
    }

    /// 转发 IME 提交到内容组件
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.commit_ime_text(text);
                        // IME 提交（如中文输入）改变了文本，同步冒泡 @input
                        let tid = self.template_id_of(wp);
                        if tid != 0 {
                            self.pending_events.borrow_mut().push(
                                crate::event::event::Event::new(crate::event::event::EventType::Input, tid)
                                    .with_value(input.text.clone()),
                            );
                        }
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused && !rich.is_readonly {
                        rich.commit_ime_text(text);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // Splitter：IME 提交经其下钻，并回收子件冒泡的 @input（携带组件 id）
                    if splitter.handle_ime_commit(text) {
                        let evs = splitter.take_pending_events();
                        self.pending_events.borrow_mut().extend(evs);
                        self.mark_child_dirty(wp);
                        return true;
                    }
                }
            }
        // 内部 Table 编辑态：把 IME 提交的文本逐字符喂给正在编辑的单元格
        let tables: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Table").map(|c| c.widget.clone()).collect()
        };
        for wp in tables {
            if let Ok(mut w) = wp.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing() {
                        for ch in text.chars() {
                            table.handle_edit_char(ch);
                        }
                        self.mark_child_dirty(&wp);
                        return true;
                    }
        }
        false
    }

    /// 转发异步粘贴结果到内部处于 `paste_pending` 认领态的 Input/TextArea（只查聚焦缓存）
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                // Splitter：面板内输入焦点由其自持，粘贴回投沿链下钻
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let hit = splitter.handle_paste_result(text.clone());
                    let evs = splitter.take_pending_events();
                    if !evs.is_empty() {
                        self.pending_events.borrow_mut().extend(evs);
                    }
                    if hit {
                        self.mark_child_dirty(wp);
                    }
                    return hit;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && input.paste_pending
                        && input.apply_paste_result(text.clone()) {
                            self.mark_child_dirty(wp);
                            return true;
                        }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && textarea.paste_pending
                        && textarea.apply_paste_result(text) {
                            self.mark_child_dirty(wp);
                            return true;
                        }
            }
        false
    }

    /// 转发文件选择结果到内部 `pick_token` 匹配的 Upload 组件；认领成功且选中非空时
    /// 以该 Upload 的模板 id 回带一个 `@change`（value=全路径 CSV）供顶层派发。
    pub fn handle_file_picked(&mut self, token: u64, paths: Vec<String>) -> Vec<crate::event::event::Event> {
        let uploads: Vec<WidgetPtr> = {
            let cw = self.interactive_widgets.borrow();
            cw.iter().filter(|c| c.tag == "Upload").map(|c| c.widget.clone()).collect()
        };
        for wp in uploads {
            let applied = {
                let mut w = match wp.lock() {
                    Ok(w) => w,
                    Err(_) => continue,
                };
                if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                    upload.pick_token == Some(token) && upload.apply_file_picked(token, paths.clone())
                } else {
                    false
                }
            };
            if applied {
                // 缩略图出现会改变内容布局，与点击处同款：标脏子组件 + 全量重绘
                self.mark_child_dirty(&wp);
                self.needs_full_redraw.set(true);
                if paths.is_empty() {
                    return Vec::new();
                }
                let tid = self.template_id_of(&wp);
                return vec![crate::event::event::Event::new(crate::event::event::EventType::Change, tid)
                    .with_value(paths.join(","))];
            }
        }
        Vec::new()
    }

    /// 检查内容组件中是否有聚焦的输入控件
    pub fn has_focused_input(&self) -> bool {
        // 优化：只检查当前聚焦组件缓存（O(1)），避免对全部交互组件加锁遍历
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(w) = wp.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    return input.is_focused;
                } else if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    return textarea.is_focused;
                } else if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    return rich.is_focused;
                } else if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>() {
                    return pg.is_jumper_focused();
                } else if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    // Splitter：面板内输入焦点由其自持（内部再嵌时沿链下钻）
                    return splitter.has_focused_input();
                }
            }
        false
    }

    /// 聚焦内容子组件的软键盘类型（1=单行 2=多行 3=数字 4=密码，0=无），供 registry 写入 ime_mode
    pub fn ime_mode(&self) -> u8 {
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(w) = wp.lock() {
                // Splitter：软键盘类型取面板内聚焦子件的
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    return splitter.ime_mode();
                }
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
        0
    }

    /// 标记某个子组件需要重绘（用于局部重绘：内容区其余像素复用上一帧）
    pub fn mark_child_dirty(&self, child: &WidgetPtr) {
        // 容器类内层件（FrameLayout 卡片/目录行）在 cached_widgets 中还有独立子件
        // （Image/Label/Button），且局部重绘只重画该容器自身矩形：它会把盖住的子件刷成空白
        // （悬浮目录行变灰空条、快速划过侧栏留下大片空白）。凡脏件矩形内嵌有其它缓存件，
        // 退回整容器全量重绘以保证子件一并恢复。
        if self.cached_widget_has_inner_children(child) {
            self.needs_full_redraw.set(true);
        }
        let mut dirty = self.dirty_children.borrow_mut();
        if !dirty.iter().any(|w| std::sync::Arc::ptr_eq(w, child)) {
            dirty.push(std::sync::Arc::clone(child));
        }
    }

    /// 脏件是否为「内含独立缓存子件」的容器（局部重绘会抹掉这些子件）。
    fn cached_widget_has_inner_children(&self, child: &WidgetPtr) -> bool {
        let cws = self.cached_widgets.borrow();
        // cached_widgets 按绘制顺序（父先于子）排列：只把排在脏件之后、且中心落在其
        // 矩形内部的缓存件视为子件，避免把外层容器的中心误判成叶子件的子件。
        let Some((me_idx, me)) = cws.iter().enumerate().find(|(_, c)| std::sync::Arc::ptr_eq(&c.widget, child)) else {
            return false;
        };
        if me.width <= 1.0 || me.height <= 1.0 {
            return false;
        }
        let (mx, my, mw, mh) = (me.x, me.y, me.width, me.height);
        cws.iter().skip(me_idx + 1).any(|c| {
            if c.width <= 0.0 || c.height <= 0.0 {
                return false;
            }
            let px = c.x + c.width * 0.5;
            let py = c.y + c.height * 0.5;
            px > mx + 0.5 && px < mx + mw - 0.5 && py > my + 0.5 && py < my + mh - 0.5
        })
    }

    /// 把内容里的 `target` 登记为局部重绘目标；`target` 不属于本容器时返回 false。
    ///
    /// 内容子件不在 registry 的 `dirty_widgets` 体系内（那里按顶层 widget id 查表），
    /// 故 registry 在「内部 Select 的搜索框文字变了」时只能反过来找宿主容器代标脏，
    /// 否则打字后搜索框永远停在占位符/旧文字上。
    pub fn mark_inner_dirty(&self, target: &WidgetPtr) -> bool {
        let hit = self
            .cached_widgets
            .borrow()
            .iter()
            .any(|c| std::sync::Arc::ptr_eq(&c.widget, target));
        if hit {
            self.mark_child_dirty(target);
        }
        hit
    }

    /// 根据子组件指针找到其在模板中的 id（cached_widgets 中以指针匹配）
    fn template_id_of(&self, widget_ptr: &WidgetPtr) -> u64 {
        let cw = self.cached_widgets.borrow();
        cw.iter()
            .find(|c| std::sync::Arc::ptr_eq(&c.widget, widget_ptr))
            .map(|c| c.template_id)
            .unwrap_or(0)
    }

    /// 把 Collapse 的运行时展开状态同步回模板 `<item expanded>` 属性，
    /// 使下次 prepare_layout 按新状态重算自然高度/布局（下方内容随之重排）。
    fn sync_collapse_expanded(&self, widget_ptr: &WidgetPtr, collapse: &crate::component::widget::collapse::Collapse) {
        let tid = self.template_id_of(widget_ptr);
        if tid == 0 {
            return;
        }
        if let Some(template) = self.content_template.borrow_mut().as_mut()
            && let Some(node) = find_component_mut(template, tid) {
                for (i, item) in node.children.iter_mut().enumerate() {
                    let expanded = collapse.items.get(i).map(|it| it.is_expanded).unwrap_or(false);
                    item.attributes.insert("expanded".to_string(), AttrValue::Bool(expanded));
                }
            }
    }

    /// 取出并清空内部 Select 的 Overlay 注册/注销请求（供 registry 派发后消费）
    pub fn take_pending_overlay(&self) -> Vec<InnerSelectOverlayReq> {
        std::mem::take(&mut *self.pending_overlay.borrow_mut())
    }

    /// 清除除 `target` 之外其它输入控件（Input/TextArea）的焦点，
    /// 保证同一时刻 ScrollView 内只有一个输入控件处于聚焦态。
    pub fn clear_other_input_focus(&self, target: &WidgetPtr) {
        for c in self.interactive_widgets.borrow().iter() {
            if std::sync::Arc::ptr_eq(&c.widget, target) {
                continue;
            }
            if let Ok(mut w) = c.widget.lock() {
                let mut changed = false;
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        if input.is_number { input.normalize_number(); }
                        input.set_focused(false);
                        changed = true;
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        textarea.set_focused(false);
                        changed = true;
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.set_focused(false);
                        changed = true;
                    }
                // Pagination 跳转框：其它输入获焦时释放其聚焦态（全局单一输入源）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.is_jumper_focused() {
                        pg.on_escape();
                        changed = true;
                    }
                // Splitter：面板内输入焦点由其自持，其它输入获焦时需一并释放
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.clear_input_focus() {
                        changed = true;
                    }
                    // 失焦归一化（InputNumber）可能冒泡 @change，一并回收
                    let evs = splitter.take_pending_events();
                    if !evs.is_empty() {
                        self.pending_events.borrow_mut().extend(evs);
                    }
                }
                // 失焦后需重绘该组件（边框/光标变化）
                if changed {
                    drop(w);
                    self.mark_child_dirty(&c.widget);
                }
            }
        }
    }

    /// 清除内容中 Input/TextArea 的焦点和 hover 状态
    pub fn clear_input_focus(&self) -> bool {
        let mut any_changed = false;
        for c in self.interactive_widgets.borrow().iter() {
            if let Ok(mut w) = c.widget.lock() {
                let mut changed = false;
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused { if input.is_number { input.normalize_number(); } input.set_focused(false); changed = true; }
                    if input.is_hovered { input.is_hovered = false; changed = true; }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused { textarea.set_focused(false); changed = true; }
                    if textarea.is_hovered { textarea.is_hovered = false; changed = true; }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused { rich.set_focused(false); changed = true; }
                    if rich.is_hovered { rich.is_hovered = false; changed = true; }
                }
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if select.is_focused { select.is_focused = false; changed = true; }
                    if select.is_hovered { select.is_hovered = false; changed = true; }
                }
                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>()
                    && datepicker.is_hovered { datepicker.is_hovered = false; changed = true; }
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.is_hovered && !cp.is_expanded { cp.is_hovered = false; changed = true; }
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>()
                    && ca.is_hovered && !ca.is_expanded { ca.is_hovered = false; changed = true; }
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_hovered && !ts.is_expanded { ts.is_hovered = false; changed = true; }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && button.is_hovered { button.is_hovered = false; changed = true; }
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    // 跳转框聚焦/卡片悬停高亮随失焦清除（光标竖线需整页重绘擦除）
                    if pg.clear_interaction() {
                        self.needs_full_redraw.set(true);
                        changed = true;
                    }
                }
                // Splitter：面板内 Input/TextArea 的焦点由其自持，需下钻清除
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.clear_input_focus() {
                        changed = true;
                    }
                    // 失焦归一化（InputNumber）可能冒泡 @change，一并回收
                    let evs = splitter.take_pending_events();
                    if !evs.is_empty() {
                        self.pending_events.borrow_mut().extend(evs);
                    }
                }
                // 失焦/失悬停后该组件的边框、光标等视觉需要重绘；ScrollView 增量渲染只重绘
                // dirty_children，因此必须把发生变化的子组件登记为脏，否则旧焦点边框会残留。
                if changed {
                    any_changed = true;
                    drop(w);
                    self.mark_child_dirty(&c.widget);
                }
            }
        }
        // 失焦后聚焦组件缓存失效（下一次点击会重新设置）
        *self.focused_child.borrow_mut() = None;
        any_changed
    }

    /// 转发光标闪烁到内容组件
    pub fn tick_cursor(&self) -> bool {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                let mut changed = false;
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.tick_cursor() {
                        changed = true;
                    }
                } else if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if textarea.tick_cursor() {
                        changed = true;
                    }
                } else if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.tick_cursor() {
                        changed = true;
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // Splitter：光标闪烁下钻到面板内聚焦子件（脏子组件即分隔器本体）
                    if splitter.tick_cursor() {
                        changed = true;
                    }
                }
                if changed {
                    // 登记为脏子组件，使光标闪烁只重绘该输入控件而非整页内容
                    drop(w);
                    self.mark_child_dirty(wp);
                    return true;
                }
            }
        false
    }

    /// 是否含有需要每帧驱动的动画（自身滚动渐进/惯性在跑，或任一动画子件处于活跃态）。
    /// 后者供 registry 判定是否启用 LoadingTick，保证松手后惯性/缓动逐帧得到推进。
    ///
    /// 嵌套 ScrollView 现已常驻登记于 anim_children（保证运行期激活后能被宿主递归驱动），
    /// 故此处对 ScrollView 子件递归取其 liveness、其余动画类型仍按「存在即需驱动」原语义处理，
    /// 使空闲宿主（无活动动画）在 Web 端仍能关闭 LoadingTick 计时器、避免常驻空转。
    pub fn has_animation(&self) -> bool {
        if self.scroll_anim_active() {
            return true;
        }
        for (wp, _) in self.anim_children.borrow().iter() {
            if let Ok(w) = wp.lock() {
                if let Some(inner) = w.as_any().downcast_ref::<ScrollView>() {
                    if inner.has_animation() {
                        return true;
                    }
                } else if let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>() {
                    // 嵌套 List 常驻登记但仅在滚动动画真在跑时才要求驱动（按 liveness，
                    // 不同于 Loading 等「存在即需驱动」），避免含 List 的空闲宿主常驻空转。
                    if list.scroll_anim_active() {
                        return true;
                    }
                } else if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
                    if tree.scroll_anim_active() {
                        return true;
                    }
                } else if let Some(table) = w.as_any().downcast_ref::<crate::component::widget::table::Table>() {
                    if table.scroll_anim_active() {
                        return true;
                    }
                } else if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    if ta.scroll_anim_active() {
                        return true;
                    }
                } else if let Some(re) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>() {
                    if re.scroll_anim_active() {
                        return true;
                    }
                } else if let Some(timer) = w.as_any().downcast_ref::<crate::component::widget::timer::Timer>() {
                    // Timer 非可视且只在到点时发信号：按 liveness 判定（仅 running 才要求宿主
                    // 保持逐帧驱动），停摆的定时器不应让空闲 ScrollView 在 Web 侧常驻 30fps。
                    if timer.is_running() {
                        return true;
                    }
                } else {
                    // Loading/Carousel/Video/PropertyAnimation… 等非嵌套 SV 动画子件：存在即需逐帧驱动。
                    return true;
                }
            }
        }
        false
    }

    /// 驱动内容区内部动画（Loading 旋转 / 不确定态 Progress 滑动）。
    ///
    /// ScrollView 的子组件不在 registry 顶层 widgets 中，registry 的 tick_loading_widgets
    /// 无法触达；需由本方法每帧主动推进，并把发生变化的子组件登记为脏，交由局部重绘
    /// 路径只刷新其自身矩形，避免整页重绘。
    ///
    /// 返回 `(needs_repaint, keep_alive)`（与 `Splitter::tick_animations` 同一口径）：
    /// - `needs_repaint`：本帧确有子件像素变化（Loading 旋转 / Sprite 切帧 / Carousel 轮播 /
    ///   嵌套滚动惯性推进 / 动画驱动的目标控件变化），宿主需把本 ScrollView 标脏后重渲染；
    /// - `keep_alive`：内部仍有在跑的动画需继续被 LoadingTick 驱动（即便本帧无视觉变化，
    ///   典型即 `running: true` 的 FrameAnimation 心跳帧），只保活、**不得标脏整个 ScrollView**。
    ///
    /// 二者必须分离：非可视的 FrameAnimation/Timer 仅靠 `@triggered` 回调去标脏真正变化的目标
    /// 控件；若把其 running/triggered 当作 `needs_repaint`，整个 ScrollView 每帧被标脏重渲染，
    /// 大片 damage 越过渲染器的全幅 swizzle 阈值，退化为整屏刷新。
    pub fn tick_animations(&self) -> (bool, bool) {
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut repaint = false;
        let mut keep = false;
        for (wp, child_id) in self.anim_children.borrow().iter() {
            let child_id = *child_id;
            if let Ok(mut w) = wp.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    // 嵌套 List 滚动渐进/惯性：逐帧推进并登记脏区（offset 变化否则无人推进）。
                    if list.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                // 嵌套 Tree/Table/TextArea/RichEditor 滚动渐进/惯性：与嵌套 List 同一惯例，
                // 逐帧推进并登记脏区（这些组件无其它每帧动画，推进后直接 continue）。
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    if grid.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if ta.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(re) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if re.advance_scroll_anim() {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                    loading.tick();
                    drop(w);
                    self.mark_child_dirty(wp);
                    repaint = true;
                    keep = true;
                    continue;
                }
                // Carousel 自动播放：推进 update()，索引变化时登记脏区
                if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                    if carousel.autoplay {
                        let before = carousel.current_index;
                        carousel.update();
                        if carousel.current_index != before {
                            drop(w);
                            self.mark_child_dirty(wp);
                            repaint = true;
                            keep = true;
                            continue;
                        }
                    }
                    // 即便本次未切换，仍需保持 tick 驱动（keep_alive 保活，不重绘宿主）
                    if carousel.autoplay && carousel.get_item_count() > 1 {
                        keep = true;
                    }
                    continue;
                }
                // SpriteAnimation 逐帧：tick 推进当前帧，变化时登记脏区
                if let Some(sprite) = w.as_any_mut().downcast_mut::<crate::component::widget::sprite_animation::SpriteAnimation>() {
                    if sprite.tick(now_ms) {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    } else if sprite.is_playing() {
                        keep = true;
                    }
                    continue;
                }
                // FrameAnimation：每帧推进并冒泡 @triggered 事件（供 registry 在
                // tick_loading_widgets 后 drain，进而触发 View 的 on_frame_tick 回调）。
                // 与顶层同名臂同款：非可视（render 空实现），绝不置 repaint——视觉副作用全部来自
                // @triggered 回调经绑定/属性更新去标脏真正的目标控件；running 只置 keep 保住节拍。
                if let Some(fa) = w.as_any_mut().downcast_mut::<crate::component::widget::frame_animation::FrameAnimation>() {
                    let triggered = fa.tick();
                    if triggered && fa.on_triggered.is_some() {
                        let frame = fa.current_frame;
                        let event = crate::event::event::Event::new(
                            crate::event::event::EventType::Triggered,
                            child_id,
                        ).with_value(frame as f64);
                        self.pending_events.borrow_mut().push(event);
                    }
                    if fa.is_running() {
                        keep = true;
                    }
                    continue;
                }
                // Timer：到点冒泡 @triggered（value = 累计触发次数）供宿主 drain。
                // 与 FrameAnimation 不同，这里**从不置 repaint/keep**：repaint 会让宿主把整个 ScrollView
                // 登记成脏区逐帧重绘，而定时器不产生任何像素；是否需要继续被驱动已由 has_animation()
                // 按 `is_running()` 的 liveness 判定，无需靠返回值保活。
                if let Some(tm) = w.as_any_mut().downcast_mut::<crate::component::widget::timer::Timer>() {
                    if tm.tick(now_ms) && tm.on_triggered.is_some() {
                        let count = tm.fire_count();
                        let event = crate::event::event::Event::new(
                            crate::event::event::EventType::Triggered,
                            child_id,
                        ).with_value(count as f64);
                        self.pending_events.borrow_mut().push(event);
                    }
                    continue;
                }
                // PropertyAnimation：推进插值，把当前值写入 anim_rects 覆盖目标控件的渲染矩形。
                // render_template_content 默认把子组件复位到静态布局矩形，只 set_position 目标
                // 控件会被覆盖，故必须以 comp_id 为键记录覆盖矩形，并置整页重绘标志。
                if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::property_animation::PropertyAnimation>() {
                    let advanced = pa.tick(now_ms);
                    let running = pa.is_running();
                    // Scene3D 实体变换旁路——不走 anim_rects 覆盖矩形（Scene3D 本体
                    // 几何不变，仅实体字段刷新）；以 needs_full_redraw 带动子树 Scene3D
                    // 重新 render 推新视口 → present 侧 MERGE 合成新姿态。
                    #[cfg(feature = "3d")]
                    if (advanced || running) && pa.property.is_entity3d() {
                        let info = pa.target.clone().map(|target_name| {
                            (
                                target_name,
                                pa.entity.clone(),
                                pa.property.clone(),
                                pa.current_value,
                            )
                        });
                        if let Some((target_name, entity, prop, value)) = info {
                            if let Some((cid, _, _, _, _)) =
                                self.anim_targets.borrow().get(&target_name).cloned()
                            {
                                if let Some(tp) =
                                    self.cached_widget_map.borrow().get(&cid).cloned()
                                {
                                    if let Ok(mut tw) = tp.lock() {
                                        if let Some(s3d) = tw.as_any_mut().downcast_mut::<
                                            crate::component::widget::scene3d::Scene3D,
                                        >() {
                                            s3d.apply_entity3d_transform(
                                                entity.as_deref(),
                                                prop,
                                                value,
                                            );
                                        }
                                    }
                                }
                                self.needs_full_redraw.set(true);
                                repaint = true;
                                keep = true;
                            }
                        }
                        if running {
                            keep = true;
                        }
                        continue;
                    }
                    // 任意数值属性旁路（CustomAttr）：不经 anim_rects——矩形覆盖只服务几何
                    // 四档（X/Y/W/H），而通用属性写的是控件自身状态/外观（典型：scroll-offset
                    // 平滑滚动），视口矩形不变。直接对目标控件 set_attr 写当前帧值（顶层
                    // tick_loading_widgets 的同名臂同款）；needs_full_redraw 把新值渲出来
                    // （ScrollView 的偏移变化判定会自动把该帧升级为 blit/全量路径）。
                    if let crate::component::widget::property_animation::AnimatableProperty::CustomAttr(ref attr_name) = pa.property {
                        if (advanced || running)
                            && let Some(target_name) = pa.target.clone() {
                                let value = pa.current_value;
                                if let Some((cid, ..)) = self.anim_targets.borrow().get(&target_name).cloned()
                                    && let Some(tp) = self.cached_widget_map.borrow().get(&cid).cloned()
                                        && let Ok(mut tw) = tp.lock() {
                                            tw.set_attr(attr_name, &format!("{}", value));
                                        }
                                self.needs_full_redraw.set(true);
                                repaint = true;
                            }
                        if running {
                            keep = true;
                        }
                        continue;
                    }
                    // 在借用 pa 的当前帧值后释放，避免与后续 anim_targets/cached_widget_map 借用冲突
                    let target_info = if advanced || running {
                        pa.target.clone().and_then(|target_name| {
                            let value = pa.current_value;
                            let property = pa.property.clone();
                            self.anim_targets.borrow().get(&target_name).cloned().map(
                                |(cid, bx, by, bw, bh)| {
                                    use crate::component::widget::property_animation::AnimatableProperty as AP;
                                    let rect = match property {
                                        AP::X => (value, by, bw, bh),
                                        AP::Y => (bx, value, bw, bh),
                                        AP::Width => (bx, by, value, bh),
                                        AP::Height => (bx, by, bw, value),
                                        AP::Opacity => (bx, by, bw, bh),
                                        // 上面 3d 旁路已 continue 到不了这里；非 3d 构建时
                                        // 实体变换属性无目标，保持静态矩形 no-op。
                                        _ => (bx, by, bw, bh),
                                    };
                                    (cid, rect)
                                },
                            )
                        })
                    } else {
                        None
                    };
                    if let Some((cid, rect)) = target_info {
                        // 覆盖渲染矩形：render_template_content 命中时用动画位置绘制目标控件
                        self.anim_rects.borrow_mut().insert(cid, rect);
                        // 同步目标控件自身几何，使命中检测与内部绘制也读到动画值
                        if let Some(tp) = self.cached_widget_map.borrow().get(&cid).cloned()
                            && let Ok(mut tw) = tp.lock() {
                                tw.set_position(rect.0, rect.1);
                                tw.set_size(rect.2, rect.3);
                            }
                        self.needs_full_redraw.set(true);
                        repaint = true;
                    }
                    if running {
                        keep = true;
                    }
                    continue;
                }
                // 沿路径位置覆盖矩形驱动
                if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::path_animation::PathAnimation>() {
                    let advanced = pa.tick(now_ms);
                    let running = pa.is_running();
                    let target_info = if advanced || running {
                        pa.target.clone().and_then(|target_name| {
                            let cx = pa.current_x;
                            let cy = pa.current_y;
                            self.anim_targets.borrow().get(&target_name).cloned().map(
                                |(cid, _bx, _by, bw, bh)| {
                                    (cid, (cx, cy, bw, bh))
                                },
                            )
                        })
                    } else {
                        None
                    };
                    if let Some((cid, rect)) = target_info {
                        self.anim_rects.borrow_mut().insert(cid, rect);
                        if let Some(tp) = self.cached_widget_map.borrow().get(&cid).cloned()
                            && let Ok(mut tw) = tp.lock() {
                                tw.set_position(rect.0, rect.1);
                            }
                        self.needs_full_redraw.set(true);
                        repaint = true;
                    }
                    if running {
                        keep = true;
                    }
                    continue;
                }
                // 仅 Snapping 回弹/展开时逐帧推进行偏移（Idle 态 tick 返回 false、
                // is_animating 亦为 false，不标脏、不置 repaint/keep，避免空闲空转重绘）。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                    if swipe.tick(now_ms) {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    } else if swipe.is_animating() {
                        keep = true;
                    }
                    continue;
                }
                // （ScrollView 内部）：帧同步轮询 source 采集量 →
                // 区间映射 + 缓动 → 写 target 属性。source/target 均按 binding 名解析，且可
                // 穿透嵌套 ScrollView（read_source_by_binding / apply_target_by_binding 递归内层），
                // 故同级组件的子孙、乃至跨一层滚动容器内子件都能联动。Height/Width 触发内层重排、
                // X/Y/Opacity 走 anim_rects 覆盖矩形（详见 apply_target_local）。
                if let Some(ba) = w.as_any_mut().downcast_mut::<crate::component::widget::behavior_animation::BehaviorAnimation>() {
                    let src_name = ba.source.clone();
                    let tgt_name = ba.target.clone();
                    let sp = ba.source_property;
                    let tp = ba.target_property.clone();
                    if let (Some(src_name), Some(tgt_name)) = (src_name, tgt_name) {
                        // 读取源控件当前采集量（本容器命中或穿透内层；源锁独立于当前 ba 的 w，不冲突）
                        let src_val_opt: Option<f32> = self.read_source_by_binding(&src_name, sp);
                        if let Some(src_val) = src_val_opt {
                            let new_val = ba.resolve(src_val);
                            if ba.needs_apply(new_val) {
                                ba.last_target_value = new_val;
                                // 应用目标（本容器命中或穿透内层）；命中即已标脏/置整容器重绘
                                if self.apply_target_by_binding(&tgt_name, tp, new_val) {
                                    repaint = true;
                                    keep = true;
                                }
                            }
                        }
                    }
                    continue;
                }
                // Video：读取解码线程产出的最新帧，帧序号变化时登记脏区触发局部重绘。
                // 无新帧时不标脏（仅保持轮询），避免暂停/结束态每帧空转重绘。
                if let Some(video) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                    let info = video.tick();
                    if info.frame_changed {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                if let Some(progress) = w.as_any_mut().downcast_mut::<crate::component::widget::progress::Progress>() {
                    if progress.indeterminate {
                        progress.tick();
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
                // 嵌套 ScrollView：先推进内层自身滚动惯性/缓动，再递归驱动内层内部动画。
                // 内层子件不在本容器扁平集合中，宿主 tick 是唯一驱动源；有推进即
                // 标脏内层 SV 整体 → 宿主脏子件路径以叶子矩形全量重绘内层 → 内层 render
                // 重新收集子件视口（present 侧 REFRESH 才能收到内层 Scene3D 新姿态）。
                if let Some(inner) = w.as_any_mut().downcast_mut::<ScrollView>() {
                    let a1 = inner.advance_scroll_anim();
                    let (a2, k2) = inner.tick_animations();
                    // 内层冒泡的 @triggered/@scroll 事件向上并入本容器，否则嵌套 SV 内的
                    // FrameAnimation/Timer 事件沉底丢失（与点击转发腿的事件冒泡口径一致）。
                    let inner_events = inner.take_pending_events();
                    if !inner_events.is_empty() {
                        self.pending_events.borrow_mut().extend(inner_events);
                        keep = true;
                    }
                    if a1 || a2 {
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    } else if k2 {
                        keep = true;
                    }
                    continue;
                }
                // Scene3D：推进自旋转（仅 3d feature）。2D 层占位底色不变，但 present() 合成 3D 需要从
                // Scene3D.render 重新推入视口收集器，故仍标脏子件让本帧重绘该区域：
                // 重绘 → 推入新旋转角视口 → present 合成，3D 才能持续旋转不闪烁。
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.auto_rotate {
                        s3d.tick();
                        drop(w);
                        self.mark_child_dirty(wp);
                        repaint = true;
                        keep = true;
                    }
                    continue;
                }
            }
        }
        (repaint, keep)
    }

    /// 转发滚动偏移更新到内容组件
    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        // 优化：只处理当前聚焦的输入组件（缓存），避免对全部交互组件加锁遍历。
        // 滚动条拖拽时每帧都会调用此方法，元素多时 O(n) 遍历是滚动卡顿主因之一。
        if let Some(wp) = self.focused_child.borrow().as_ref()
            && let Ok(mut w) = wp.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.update_scroll_offset(render);
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.scroll_y = rich.update_scroll(render);
                    }
            }
    }

    // ========== 模板辅助方法（与 Tab/List/Tree 一致） ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => {
                let unit_str = unit.as_deref();
                Some(match unit_str {
                    Some("hx") => *n,
                    Some("dp") => n * 96.0 / 160.0,
                    Some("pt") => n * 96.0 / 72.0,
                    Some("px") => *n,
                    _ => *n,
                })
            }
            _ => None,
        })
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::MatchParent))
    }

    /// 读取字符串属性（用于 label-position 等枚举型属性）。
    fn get_attr_str(&self, component: &Component, key: &str) -> Option<String> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::String(s) => Some(s.clone()),
            _ => None,
        })
    }

    /// 计算单个 FormItem 的行高与其字段子控件矩形。
    ///
    /// 与主布局 `locate::calculate_form_layout` 语义保持一致：`label-width` /
    /// `label-position` 优先取 FormItem 自身，缺省继承父 Form，再缺省用默认值
    /// （宽 80、位置 right）；字段下方固定预留 20px 错误提示带 + 6px 行内间距。
    /// 返回 `(row_h, (field_x, field_y, field_w, field_h))`。
    fn form_item_geom(&self, parent: &Component, item: &Component, x: f32, y: f32, avail_w: f32)
        -> (f32, (f32, f32, f32, f32)) {
        let lw = self.get_attr_px(item, "label-width")
            .or_else(|| self.get_attr_px(parent, "label-width"))
            .unwrap_or(80.0);
        let label_position = self.get_attr_str(item, "label-position")
            .or_else(|| self.get_attr_str(parent, "label-position"))
            .unwrap_or_else(|| "right".to_string());
        let top = label_position.eq_ignore_ascii_case("top");
        let field = item.children.iter().find(|c| c.tag != "Popup" && c.tag != "Dialog");
        let field_h = field
            .and_then(|f| self.get_attr_px(f, "height"))
            .unwrap_or(34.0)
            .max(28.0);
        let label_h = if top { 26.0 } else { 0.0 };
        let error_h = 20.0;
        let auto_row_h = self.get_attr_px(item, "height").unwrap_or(0.0);
        let row_h = if auto_row_h > 0.0 { auto_row_h } else { label_h + field_h + error_h + 6.0 };
        // 字段宽度：match_parent 用内容区宽度，否则用声明宽度，均缺省回落内容区宽度
        let content_w = if top { avail_w } else { (avail_w - lw).max(0.0) };
        let field_w = field
            .map(|f| if self.is_match_parent(f, "width") { content_w } else { self.get_attr_px(f, "width").unwrap_or(content_w) })
            .unwrap_or(content_w);
        let rect = if top {
            (x, y + label_h, field_w, field_h)
        } else {
            (x + lw, y, field_w, field_h)
        };
        (row_h, rect)
    }

    /// 读取容器自身的内边距 (left, top, right, bottom)：**整帧转调统一出口**
    /// [`layout_util::padding`]（→ `huiyu_gui_ui::tree::locate::get_padding`）。
    ///
    /// 此处曾保留第二份私有实现——四边只认连字符写法
    /// （`padding_left` 等下划线变体读不到，而 `widget_factory` 的属性传播名单里明确有它们），
    /// 简写只认**单个** `AttrValue::Number`（`get_attr_px` 遇 `AttrValue::Values` 直接返回 `None`）。
    /// 于是同一份 .ui 里 `padding: 12px` 在滚动容器内生效，换成 `padding: 24px 12px 12px 12px`
    /// 四值简写或 `padding-*` 四边声明就被静默丢成 0（界面不报错、日志不告警），
    /// 而顶层容器交给 `locate::get_padding` 时这些写法一律生效——「同一属性两套答案」。
    /// 现在两套答案合一：单值数字档逐位等于改造前（`get_attr_px` 与本出口的
    /// `get_attr_as_float` 对 `Number` 的单位换算式逐字相同：hx 原值 / dp×96/160 / pt×96/72 /
    /// 其余原值），新增生效的只有此前恒 0 的那几档（多值简写、下划线变体）。
    /// 唯一的行为差异是负数简写：旧私有实现会把 `padding: -4px` 折成四边 -4，
    /// 统一出口则按 `padding > 0.0` 判定、落回四边 0——与顶层容器同口径，非新增分叉。
    fn get_container_padding(&self, c: &Component) -> (f32, f32, f32, f32) {
        layout_util::padding(c)
    }

    /// 判断容器（VLayout/HLayout/BoxLayout）自身是否具有需要绘制的视觉装饰：背景色或边框。
    /// ScrollView 内部布局默认只为叶子控件建 widget、透明布局容器仅参与排布不建自身 widget。
    /// 但带背景/边框的容器（如启动页卡片）若不建自身 widget，其底色/圆角边框就完全不被绘制
    /// （表现为卡片"背景透明/没显示"）。此处据是否可见决定是否为容器本身落位+建 widget，
    /// 与 GridLayout（本就"先创建自身绘制背景/边框再递归子组件"）保持同源。
    fn container_has_visual(&self, c: &Component) -> bool {
        c.attributes.contains_key("background")
            || c.attributes.contains_key("background-color")
            || c.attributes.contains_key("border")
    }

    fn get_attr_weight(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Weight(n) => Some(*n as f32),
            _ => None,
        })
    }

    /// 计算组件的自然高度（用于滚动容器内未显式指定高度的子组件）
    /// 优先级：显式 px 高度 > wrap_content/自动时的内容自然高度
    /// 递归：VLayout 累加子项高度 + spacing，HLayout/BoxLayout 取子项最大高度
    fn compute_natural_height(&self, c: &Component, width: f32) -> f32 {
        // match_parent 高度由调用方分支处理，这里不介入
        if let Some(h) = self.get_attr_px(c, "height") {
            return h;
        }
        // 注：`wrap_content` 只在下面的叶子分支接管——容器（VLayout/HLayout/Form/Collapse …）
        // 已有更精确的自有自然高算法，不能抢先把它们交给通用内容测量去估。
        match c.tag.as_str() {
            "VLayout" => {
                let (pl, pt, pr, pb) = layout_util::padding(c);
                let inner_w = (width - pl - pr).max(0.0);
                let space = layout_util::attr_px(c, "space").unwrap_or(0.0);
                // hidden 子件不占位也不占 gap，与 calc_vlayout_child_positions 同口径。
                let children = layout_util::visible_children(c);
                let mut total = pt + pb;
                for (i, ch) in children.iter().enumerate() {
                    let cw = if layout_util::is_match_parent(ch, "width") { inner_w }
                        else { layout_util::size_or(ch, "width", inner_w) };
                    total += self.compute_natural_height(ch, cw);
                    if i + 1 < children.len() {
                        total += space;
                    }
                }
                total
            }
            "HLayout" | "BoxLayout" => {
                let (pl, pt, pr, pb) = layout_util::padding(c);
                let inner_w = (width - pl - pr).max(0.0);
                let body = layout_util::visible_children(c).iter()
                    .map(|ch| {
                        let cw = if layout_util::is_match_parent(ch, "width") { inner_w }
                            else { layout_util::size_or(ch, "width", inner_w) };
                        self.compute_natural_height(ch, cw)
                    })
                    .fold(0.0f32, f32::max);
                body + pt + pb
            }
            // 叠放族：子件共占同一区域 ⇒ 自然高度 = 可见子件自然高度的最大值 + 上下 padding，
            // 与主引擎 `locate::calculate_box_layout` 返回的 `max_child_height` 同口径。
            // hidden 子件（StackLayout 的非当前页）不入列 ⇒ 未渲染的页不撑高滚动区。
            "FrameLayout" | "StackLayout" => {
                let (pl, pt, pr, pb) = layout_util::padding(c);
                let inner_w = (width - pl - pr).max(0.0);
                let body = layout_util::visible_children(c).iter()
                    .map(|ch| {
                        let cw = if layout_util::is_match_parent(ch, "width") { inner_w }
                            else { layout_util::size_or(ch, "width", inner_w) };
                        self.compute_natural_height(ch, cw)
                    })
                    .fold(0.0f32, f32::max);
                body + pt + pb
            }
            "Collapse" => {
                // 必须与 Collapse 组件自身的绘制几何同源：面板头固定 `header-height`（默认 40），
                // 展开内容 = 内容行数 × `content-line-height`（默认 22）+ 上下 `content-padding`（默认 16）。
                // 旧实现按 36/64 估算，比组件真实几何小（3 项全收起：108 < 120），本容器就把更矮的
                // 高度写回组件——外边框落在最后一个面板头内部、末条分割线越过框外，视觉上表现为
                // 「全部收起后最后一格比其它格窄」。两侧口径统一后，边框正好压在最末一条分割线上。
                let header_h = self.get_attr_px(c, "header-height").unwrap_or(40.0).max(1.0);
                let line_h = self.get_attr_px(c, "content-line-height").unwrap_or(22.0).max(1.0);
                let padding = self.get_attr_px(c, "content-padding").unwrap_or(16.0).max(0.0);
                let mut total = 0.0f32;
                for item in &c.children {
                    // 单项可用 `height` 覆盖面板头高度（历史用法，保留兼容）
                    total += self.get_attr_px(item, "height").unwrap_or(header_h);
                    let open = match item.attributes.get("expanded") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => s.eq_ignore_ascii_case("true"),
                        _ => false,
                    };
                    if open {
                        // 行数与 Collapse::content_line_count 一致：只按显式换行计，空串按 1 行。
                        let lines = item.attributes.get("content")
                            .or_else(|| item.attributes.get("text"))
                            .and_then(|v| match v {
                                AttrValue::String(s) => Some(s.lines().count().max(1)),
                                _ => None,
                            })
                            .unwrap_or(1) as f32;
                        total += self.get_attr_px(item, "content-height")
                            .unwrap_or(lines * line_h + padding * 2.0);
                    }
                }
                total.max(header_h)
            }
            "TextArea" => {
                // 多行文本：未显式指定高度时按 rows 计算，避免被默认 40px 压成单行
                let rows = self.get_attr_px(c, "rows").unwrap_or(3.0).max(1.0);
                let font_size = self.get_attr_px(c, "font-size").unwrap_or(13.0);
                let line_height = self.get_attr_px(c, "line-height").unwrap_or(1.4);
                rows * font_size * line_height + 16.0 + 2.0
            }
            "Form" => {
                // Form：纵向堆叠其 FormItem（及任意非浮动子项），行间 space，含自身上下 padding。
                let (pl, pt, pr, pb) = layout_util::padding(c);
                let inner_w = (width - pl - pr).max(0.0);
                let space = layout_util::attr_px(c, "space").unwrap_or(0.0);
                // hidden 行不占位也不占 gap，与 calc_vlayout_child_positions 同口径。
                let children = layout_util::visible_children(c);
                let mut total = pt + pb;
                for (i, ch) in children.iter().enumerate() {
                    total += self.compute_natural_height(ch, inner_w);
                    if i + 1 < children.len() {
                        total += space;
                    }
                }
                total
            }
            "FormItem" => {
                // FormItem 行高：与 form_item_geom 同一算法（label 带 + 字段高 + 错误带 + 行内间距）。
                // 此处无需父 Form 的 label-width（不影响高度），仅按 label-position 决定是否加标签带。
                let field = c.children.iter().find(|ch| {
                    ch.tag != "Popup" && ch.tag != "Dialog" && !layout_util::is_hidden(ch)
                });
                let field_h = field
                    .and_then(|f| self.get_attr_px(f, "height"))
                    .unwrap_or(34.0)
                    .max(28.0);
                let label_position = self.get_attr_str(c, "label-position").unwrap_or_else(|| "right".to_string());
                let label_h = if label_position.eq_ignore_ascii_case("top") { 26.0 } else { 0.0 };
                label_h + field_h + 20.0 + 6.0
            }

            "RichEditor" => {
                // 富文本：额外计入工具栏带高度（34px）
                let rows = self.get_attr_px(c, "rows").unwrap_or(3.0).max(1.0);
                let font_size = self.get_attr_px(c, "font-size").unwrap_or(14.0);
                let line_height = self.get_attr_px(c, "line-height").unwrap_or(1.5);
                rows * font_size * line_height + 16.0 + 2.0 + 34.0
            }
            "Repeater" => {
                // Repeater 是 0 尺寸锚点：可视化全在注入父容器的展开项上，母版本身不进布局。
                // 与主布局引擎 `locate::calculate_content_size` 的 `"Repeater" => 0.0` 同一口径——
                // 缺了这一档，锚点会掉进下面的叶子兜底按 40px 计高，把兄弟件整体顶下一截。
                0.0
            }
            _ => {
                // 叶子控件：显式 `height: wrap_content` 与「未写 height」不是一回事——前者必须
                // 按内容测量（与主布局引擎 `get_dimension` 同源），否则内联文字 Switch 这类
                // 组件会被缺省 40 高压扁，胶囊里放不下自己的文字；后者仍沿用历史缺省。
                // 关键：把本叶子在容器内的实际落位宽度 `width` 透传给内容测量——多行 Label
                // （`multiline: true` + `width: match_parent` + `height: wrap_content`）的行数
                // 只能由宽度算出；丢宽度会让它按单行测量、而渲染时 `render_multiline` 按真实宽度
                // 软换行成多行，文字便溢出卡片/重叠下一件（launcher 卡片描述即此场景）。
                layout_util::wrap_size_w(c, "height", width).unwrap_or(40.0)
            }
        }
    }

    /// 计算 GridLayout 中每个子组件的网格位置（行优先，按 columns 换行）
    /// cell 尺寸：(容器宽 - pl - pr - (列数-1)*space) / 列数，(容器高 - pt - pb - (行数-1)*space) / 行数
    fn calc_grid_child_positions<'a>(
        &self,
        layout: &'a Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        let columns = self.get_attr_px(layout, "columns").unwrap_or(1.0).max(1.0) as usize;
        let space = self.get_attr_px(layout, "space").unwrap_or(0.0);
        // 这里曾读单值 `get_attr_px(layout, "padding")` 并两侧对称使用
        // （`width - padding*2`），既拿不到 `padding-*` 单边、也拿不到 1~4 值简写，
        // 且非对称声明会被强行拉成左右等宽。改读统一出口的四值后即与主布局同源。
        // 单值数字档四值相等 ⇒ 逐位等于改造前（零回归）。
        let (pl, pt, pr, pb) = layout_util::padding(layout);
        // hidden 子项不参与网格流（不占位），与主布局 calculate_grid_layout 口径一致。
        let visible: Vec<&'a Component> = layout.children.iter()
            .filter(|c| !huiyu_gui_ui::tree::locate::is_hidden_component(c))
            .collect();
        // Repeater 锚点同样不占格（与主布局 calculate_grid_layout 同源）：`expand_repeaters_in` 把展开项
        // 注入为锚点的**兄弟**，锚点若计入 n 就会白占第一格 —— 整行右移一格、末项掉次行、行数多算把
        // 等分出来的 cell_h 直接腰斩（内容溢出网格、压到下方兄弟卡片上）。
        // 但锚点必须仍拿到一个落位：只有它被建成 widget，`set_repeater_data` 才找得到实例、展开才会发生
        // （给 DSL 写 `hidden: true` 之所以让整块网格空白，正是连实例都没建）。
        let children: Vec<&'a Component> = visible.iter().copied()
            .filter(|c| !huiyu_gui_ui::tree::locate::is_repeater_anchor_component(c))
            .collect();
        let anchors: Vec<&'a Component> = visible.iter().copied()
            .filter(|c| huiyu_gui_ui::tree::locate::is_repeater_anchor_component(c))
            .collect();
        let n = children.len();
        let mut out = Vec::with_capacity(n + anchors.len());
        if n > 0 && columns > 0 {
            let rows = n.div_ceil(columns);
            let avail_w = (width - pl - pr).max(0.0);
            let avail_h = (height - pt - pb).max(0.0);
            let cell_w = ((avail_w - space * (columns - 1) as f32) / columns as f32).max(0.0);
            let cell_h = ((avail_h - space * (rows.saturating_sub(1)) as f32) / rows as f32).max(0.0);
            for (i, child) in children.iter().enumerate() {
                let r = i / columns;
                let c = i % columns;
                let mut cx = x + pl + (c as f32) * (cell_w + space);
                let mut cy = y + pt + (r as f32) * (cell_h + space);
                // 负 margin-left / margin-top：与主布局 `locate::calculate_grid_layout` 同源，
                // 网格子件借负 margin 做「悬浮上浮 2px」这类微位移时平移整棵子树；
                // 正值仍由通用 margin 通道处理，避免双重位移。
                let shift_x = layout_util::attr_px(child, "margin-left").unwrap_or(0.0).min(0.0);
                let shift_y = layout_util::attr_px(child, "margin-top").unwrap_or(0.0).min(0.0);
                cx += shift_x;
                cy += shift_y;
                out.push((cx, cy, cell_w, cell_h, *child));
            }
        }
        // 锚点落位：0 尺寸置于内容区原点（Repeater 的 render 本就是空的，多大都不会画东西），仅用于保活实例。
        for child in anchors {
            out.push((x + pl, y + pt, 0.0, 0.0, child));
        }
        out
    }

    /// 计算叠放族（FrameLayout / StackLayout）中每个子件的落位，返回 `(x, y, width, height, component)`。
    ///
    /// 本容器历史上没有这一支——`collect_all_widgets` / `collect_layout_positions`
    /// 的容器白名单只认 V/H/Box/Grid/Badge/Form/PathLayout，叠放族一路掉进叶子分支，于是
    /// 「容器背景照画、页子件一个都不建」。算式全部转调 [`layout_util::stack_child_positions`]
    /// （与主引擎 `locate::calculate_box_layout` 同源），本处只提供宿主特有的**未写高度**兜底：
    /// 交给 `compute_natural_height`，与 VLayout/HLayout 分支对子件高度的处理保持同一口径。
    fn calc_stack_child_positions<'a>(
        &self,
        layout: &'a Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        layout_util::stack_child_positions(layout, x, y, width, height,
            |child, cw| self.compute_natural_height(child, cw))
    }

    /// 计算 PathLayout 中每个子件沿路径的落位。
    ///
    /// 与 widget 侧 `PathLayout::compute_child_positions` 语义一致：SVG path 坐标视为
    /// 相对本容器左上角的局部坐标，子件中心置于路径采样点上（弧长均匀/间距分布）。
    /// 与 `locate.rs::calculate_path_layout` 同源——二者共同保证「滚动容器内」与「主注册表」
    /// 对同一份 PathLayout 声明分布出相同几何。返回 `(child_x, child_y, child_w, child_h, child)`。
    fn calc_path_child_positions<'a>(
        &self,
        layout: &'a Component,
        x: f32,
        y: f32,
        _width: f32,
        _height: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        use crate::component::widget::path_geom::{
            build_polyline, compute_path_positions, parse_path_attr, DistributeMode, PathSource,
        };

        // 路径来源：path 优先，其次 path-preset；均缺失回退一条水平线（与 create_widget 一致）。
        let path_source = parse_path_attr(layout.attributes.get("path"), layout.attributes.get("path-preset"))
            .unwrap_or_else(|_| PathSource::SvgPath("M 0,0 L 100,0".to_string()));
        let poly = build_polyline(&path_source);

        let distribute = match self.get_attr_str(layout, "distribute").as_deref() {
            Some("spacing") => DistributeMode::Spacing,
            _ => DistributeMode::Uniform,
        };
        let offset = self.get_attr_px(layout, "offset").unwrap_or(0.0);
        let spacing = self.get_attr_px(layout, "spacing").unwrap_or(0.0);

        // 跳过浮层子件（Popup/Dialog 等自带绝对坐标，不参与路径分布）与 hidden 子件，与主布局一致。
        let children: Vec<&Component> = layout.children.iter()
            .filter(|c| !matches!(c.tag.as_str(),
                "Popup" | "ContextMenu" | "Dialog" | "Drawer" | "FileDialog" | "MessageBox" | "ProgressDialog" | "AnimalDialog")
                && !huiyu_gui_ui::tree::locate::is_hidden_component(c))
            .collect();
        let n = children.len();
        if n == 0 {
            return Vec::new();
        }

        let placements = compute_path_positions(&poly, n, offset, distribute, spacing);
        placements.iter().zip(children.iter()).map(|((px, py, _angle), child)| {
            let cw = self.get_attr_px(child, "width").unwrap_or(40.0);
            let ch = self.get_attr_px(child, "height").unwrap_or(40.0);
            // 路径点为子件中心：左上角 = 中心 - 半宽高
            (x + *px - cw / 2.0, y + *py - ch / 2.0, cw, ch, *child)
        }).collect()
    }

    /// 计算 HLayout 中每个子组件的落位，返回 `(x, y, width, height, component)`。
    ///
    /// 主轴（水平）除 `space` 外还消费 `justify-content`，交叉轴（垂直）消费 `gravity`/
    /// `h-align`/`v-align`——此前横向流只做 padding/space/weight，子件恒贴行顶，
    /// 在 ScrollView 内容模板里写 `gravity: center` 属「写了不响」；而同一份声明放在顶层
    /// HLayout 由主引擎 `locate.rs` 却会生效。取值与算式一律走主引擎同一出口
    /// （[`layout_util::v_shift`] / [`layout_util::justify`]），本容器不再自建词表。
    /// 两处的缺省档（`"top"` 与未声明时的 `(0, 0)`）逐字等于改造前行为。
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        let mut positions = Vec::new();
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;

        // HLayout 的 `space: Npx` 代表相邻子项之间的水平间隔；之前完全没参与
        // 总宽度/子项偏移累加，导致视觉上看不到间隔，同时 interactive_widgets 缓存
        // 的矩形 x 区间与真实命中区不匹配——用户滚动后点击看似落在组件 A，
        // 但实际命中区基于旧几何判断为未命中，需要与渲染保持同源。
        let space = self.get_attr_px(layout, "space").unwrap_or(0.0);
        // hidden 子项不参与水平流（不占位），与主布局 calculate_children_layout 口径一致。
        let children: Vec<&'a Component> = layout.children.iter()
            .filter(|c| !huiyu_gui_ui::tree::locate::is_hidden_component(c))
            .collect();
        let n = children.len();
        let total_space = if n > 1 { space * (n - 1) as f32 } else { 0.0 };

        // 应用 HLayout 自身的水平内边距：子项从 item_x+pl 起排，可分配宽度扣除 pl+pr，
        // 与 VLayout/主布局引擎保持一致（此前 padding 在滚动容器内被忽略）。
        let (pl, _pt, pr, _pb) = self.get_container_padding(layout);
        let item_x = item_x + pl;
        let item_w = (item_w - pl - pr).max(0.0);

        for child in &children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                // Repeater 锚点在主轴上不贡献宽度：主布局 `calculate_content_size` 对它恒返 `0.0`，
                // 宿主此前却让它落到 `size_or` 的叶子缺省 80 —— 「Repeater 写在行首」的 chip 行会在
                // 第一个真实 chip 前顶出一截约 80px 的空白（实测首个 chip 距容器左内缘 81px）。
                let w = if huiyu_gui_ui::tree::locate::is_repeater_anchor_component(child) {
                    0.0
                } else {
                    layout_util::size_or(child, "width", 80.0)
                };
                x_offset += w;
            }
        }

        // 剩余可分配宽度需扣除固定项与总间隔，才能给 match_parent/weight 项算出正确宽度
        let remaining_width = (item_w - x_offset - total_space).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // 主轴余量只在「剩余宽度没人分」时才算：有 match_parent 子件时它已被上面平分，
        // 有 weight 子件时由 `justify` 的互斥开关挡下——同一段空间算两次就是双重分配。
        let main_slack = if match_parent_count > 0 { 0.0 } else { remaining_width };
        let (lead, extra_gap) =
            layout_util::justify(layout, main_slack, children.len(), total_weight > 0.0);

        let mut x_offset = lead;
        for (i, child) in children.iter().enumerate() {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else if huiyu_gui_ui::tree::locate::is_repeater_anchor_component(child) {
                // 锚点仍占一个流位（与主布局的 gap 计数保持一致：那边把非浮层非 hidden 的子件全计入
                // `non_floating_count`），但主轴宽度记 0，故它只留一个 `space` 的间距、不再吃掉 80px。
                0.0
            } else {
                layout_util::size_or(child, "width", 80.0)
            };
            let h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                layout_util::size_or(child, "height", item_h)
            };
            // 交叉轴（垂直）对齐：子件声明优先、容器声明兜底、都没写贴行顶。
            let y = item_y + layout_util::v_shift(child, layout, "top", item_h, h);

            positions.push((item_x + x_offset, y, w, h, *child));
            // 下一项需多前进一步 space（最后一项不需要）；`justify-content` 追加的
            // 那段余量与 space 同处累加，第 k 件即 lead + (space + gap)×k。
            x_offset += w + if i + 1 < n { space + extra_gap } else { 0.0 };
        }
        positions
    }

    /// 计算 VLayout 中每个子组件的纵向位置与尺寸，返回 `(x, y, width, height, component)`。
    ///
    /// 与上面 HLayout 同口径：`padding-*` 收缩内容框、`space` 只在相邻可见子件之间插入
    /// （共 n-1 个 gap）、hidden 子件不占位也不占 gap。此前 `collect_all_widgets` 与
    /// `collect_layout_positions` 各手写一份累加逻辑，gap 按**含 hidden** 的子件数算，
    /// 导致 weight 可用高度少算、hidden 之后的兄弟多插一段间距。
    ///
    /// 未声明高度的子件按内容自然高度落位（滚动容器内「不填满」的既有语义），
    /// 与 `compute_natural_height` 同源。
    fn calc_vlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        let (pl, pt, pr, pb) = layout_util::padding(layout);
        let content_w = (width - pl - pr).max(0.0);
        let content_h = (height - pt - pb).max(0.0);
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let children = layout_util::visible_children(layout);

        let mut fixed_height = 0.0f32;
        let mut total_weight = 0.0f32;
        for child in &children {
            if layout_util::is_match_parent(child, "height") {
                // match_parent 高度不占固定空间
            } else if let Some(w) = layout_util::attr_weight(child, "weight") {
                total_weight += w;
            } else {
                // 必须与下面落位分支同源：`compute_natural_height` 对显式 px 高度直接返回该值，
                // 对 `wrap_content` / 未写高度则返回实测自然高。旧实现此处用
                // `attr_px(child,"height").unwrap_or(0.0)`——`wrap_content` 子件（如图标 HLayout、
                // 多行描述 Label）得到 0，未预留其自然高度；而落位按自然高放置，导致
                // weight_available 被超配、弹性占位虚高，把末尾的「进入 →」按钮顶出父框——
                // 这正是「weight=1 应分配剩余空间，却把兄弟挤出容器」的语义缺陷。
                let child_w = if layout_util::is_match_parent(child, "width") {
                    content_w
                } else {
                    layout_util::size_or(child, "width", content_w)
                };
                fixed_height += self.compute_natural_height(child, child_w);
            }
        }
        // weight 只分配「真正剩余」的空间：父高度确定时子件总高恒 ≤ content_h，绝不把末尾兄弟顶出父框。
        let weight_available =
            (content_h - fixed_height - layout_util::gap_total(space, children.len())).max(0.0);

        // 主轴（垂直）分布：余量口径与 HLayout 同理——有 `match_parent` 高度子件时
        // 剩余已被它吃掉、有 `weight` 子件时由 `justify` 的互斥开关挡下，都不再二次分布。
        let has_weight = total_weight > 0.0;
        let mp_height_present = children.iter().any(|c| layout_util::is_match_parent(c, "height"));
        let main_slack = if mp_height_present { 0.0 } else { weight_available };
        let (lead, extra_gap) = layout_util::justify(layout, main_slack, children.len(), has_weight);

        let mut positions = Vec::with_capacity(children.len());
        let mut y_offset = pt + lead;
        for (placed, child) in children.into_iter().enumerate() {
            let child_w = if layout_util::is_match_parent(child, "width") {
                content_w
            } else {
                layout_util::size_or(child, "width", content_w)
            };
            let child_h = if layout_util::is_match_parent(child, "height") {
                content_h
            } else if let Some(weight) = layout_util::attr_weight(child, "weight") {
                if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
            } else {
                self.compute_natural_height(child, child_w)
            };
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的余量与 space 同处累加。
            if placed > 0 {
                y_offset += space + extra_gap;
            }
            // 交叉轴（水平）对齐：此前子件恒贴内容框左缘，容器/子件写 `gravity: center`
            // 或 `h-align: right` 都不响——而同样声明交给主引擎 `locate.rs` 是生效的。
            // 缺省 `"left"` ⇒ 未声明时逐像素不变。
            let x_shift = layout_util::h_shift(child, layout, "left", content_w, child_w);
            positions.push((x + pl + x_shift, y + y_offset, child_w, child_h, child));
            y_offset += child_h;
        }
        positions
    }

    // ========== 渲染辅助方法 ==========

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 未显式配置边框（既无 border-width 也无 border-color）时不绘制任何边框。
        // 此前用 `border_width.unwrap_or(1.0)` 会给所有未设边框的 ScrollView 画上一圈
        // 1px theme.border_color（浅色主题下为 rgb(200,200,200) 灰）的幽灵边框，
        // 表现为滚动区域上下边缘各一条常驻灰色横线（滚动时被 render_decoration 反复重绘，
        // 视觉上像"滚动时出现的线"）。仅当业务确实声明了边框才绘制。
        if self.border_width.is_none() && self.border_color.is_none() {
            return;
        }

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_style = if let Some(ref color) = self.border_color {
            crate::ui::gradient_util::resolve_paint(Some(color), theme.border_color)
        } else if self.is_focused {
            ColorStyle::Color(theme.border_focused_color)
        } else {
            ColorStyle::Color(theme.border_color)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            match border_style {
                // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                ColorStyle::Color(border_color) => {
                    let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
                    let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
                    let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
                    let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
                }
                // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new()
                        .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                }
                ColorStyle::None => {}
            }
        }
    }

    /// 渲染内容模板（使用缓存的布局位置，应用滚动偏移，并在裁剪区内）
    ///
    /// `dirty` 为 Some((top, bottom)) 时，只渲染与该纵向区间相交的子组件，
    /// 用于双缓冲滚动：滚动时只需重绘新露出的窄条，其余像素由上一帧平移复用。
    fn render_template_content(&self, render: &mut dyn Render, dirty: Option<(f32, f32)>) {
        // 条带补绘路径不建立铺底记账，且它只补画窄带：带外的兄弟并未在本帧被重新铺底，
        // 外层若还留着记账必须作废（否则会误以为整块区域仍等于父层底色）。
        if dirty.is_some() {
            child_coat_invalidate();
        }
        self.prepare_layout();

        // 直接借用缓存布局中的 positions 迭代，避免每次滚动克隆整个位置数组
        let layout_guard = self.cached_layout.borrow();
        let positions = match &*layout_guard {
            Some(l) => &l.positions,
            None => return,
        };
        let cached_widget_map = self.cached_widget_map.borrow();
        // 视口范围（逻辑像素）：仅重绘与视口相交的子组件，避免滚动时
        // 对视口外（已滚出）的子组件也执行完整 render（含文本光栅化），提升滚动性能。
        let view_top = self.y;
        let view_bottom = self.y + self.height;
        let inner_w = self.inner_width();
        // 横向视口范围：仅重绘与视口水平相交的子组件（scroll_offset_x=0 时内容本就按 inner_w 裁剪，此判断不改变可见结果）。
        let view_left = self.x;
        let view_right = self.x + inner_w;
        for &(lx, ly, lw, lh, comp_id) in positions {
            // PropertyAnimation 覆盖：命中动画矩形表时用其当前插值位置/尺寸，否则用静态布局矩形。
            // 否则每帧把动画目标复位到布局静态矩形，属性动画的位移会被完全抵消。
            let (x, y, w, h) = match self.anim_rects.borrow().get(&comp_id) {
                Some(r) => *r,
                None => (lx, ly, lw, lh),
            };
            // 子组件经滚动偏移后的实际可见位置
            let sy = y - self.scroll_offset;
            // 完全在视口上方或下方则跳过
            if sy + h < view_top || sy > view_bottom {
                // F1：完全滚出的 Scene3D 仍须每帧注册 hidden 清位项，否则收集器空→KEEP
                // 让旧姿态 quad 悬窗残留。
                #[cfg(feature = "3d")]
                Self::note_hidden_scene3d(&*cached_widget_map, comp_id, render.window_id());
                continue;
            }
            // 横向滚动偏移：实际绘制 x = 内容 x - scroll_offset_x；完全滚出左右视口则跳过。
            let sx = x - self.scroll_offset_x;
            if sx + w < view_left || sx > view_right {
                #[cfg(feature = "3d")]
                Self::note_hidden_scene3d(&*cached_widget_map, comp_id, render.window_id());
                continue;
            }
            // 双缓冲增量重绘：只在与新露出条带相交的子组件上调用 render
            let in_band = if let Some((d_top, d_bottom)) = dirty {
                if sy + h < d_top || sy > d_bottom {
                    // F1：视口内的 Scene3D 与内含 Scene3D 的嵌套 ScrollView 不因条带跳过：
                    // 滚动 blit 像素后若本帧不重新 render 递交新屏幕 rect/clip，合成缓存
                    // KEEP/REFRESH 会丢视口或把 quad 钉在旧位置，与已平移的 2D 背景错位。
                    #[cfg(feature = "3d")]
                    if !Self::needs_3d_recollect(&*cached_widget_map, comp_id) {
                        continue;
                    }
                    #[cfg(not(feature = "3d"))]
                    continue;
                }
                true
            } else {
                false
            };
            if let Some(widget_ptr) = cached_widget_map.get(&comp_id)
                && let Ok(mut widget) = widget_ptr.lock() {
                    // 只有 Label 能精确登记自己的真实绘制范围（背景条带宽度与实测文本宽
                    // 都在它自己手里）；其他子件可能画出布局矩形之外（徽标外溢、阴影、
                    // 图片、嵌套容器整块铺底），后续兄弟因此失去可靠的重叠判据，
                    // 本帧剩余子件一律照常自铺背景。
                    if !widget.as_any().is::<crate::component::widget::label::Label>() {
                        child_coat_invalidate();
                    }
                    let (ww, wh) = widget.get_size();
                    let (wx, wy) = widget.get_position();
                    // TextArea 正在拖拽右下角握把改变自身尺寸时，跳过"尺寸复位"：
                    // 否则本守卫每帧都会把用户刚拖出的新宽高打回 cached_layout 记录的原始
                    // 布局尺寸（拖拽期间 prepare_layout 不重算，positions 的 w/h 恒为旧值），
                    // 表现为"握把拖不动"。位置仍照常复位——resize 不改变组件原点。
                    let resizing_textarea = widget
                        .as_any()
                        .downcast_ref::<crate::component::widget::textarea::TextArea>()
                        .map(|ta| ta.is_resizing)
                        .unwrap_or(false);
                    // 位置/尺寸变化时重置为布局位置（正在 resize 的 TextArea 仅跳过尺寸部分）
                    if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                        || (!resizing_textarea && ((ww - w).abs() > 1.0 || (wh - h).abs() > 1.0)) {
                        widget.set_position(x, y);
                        if !resizing_textarea {
                            widget.set_size(w, h);
                        }
                    }
                    // 嵌套内层 ScrollView：父在「条带重绘」时仅用条带裁剪，若内层只按条带
                    // 重绘，非条带区域会沿用父 blit 的旧像素而复现错位。这里弹出条带裁剪、
                    // 改用父内容区完整裁剪，让内层一次性完整重绘自身（内层内容通常较少）。
                    if in_band && widget.is_scroll_view() {
                        let (d_top, d_bottom) = dirty.unwrap();
                        render.pop_clip();
                        render.push_clip_f32(self.x, self.y, inner_w, self.height);
                        widget.set_position(sx, y - self.scroll_offset);
                        render_child_in_alpha(&**widget, render, comp_id);
                        widget.set_position(x, y);
                        render.pop_clip();
                        // 恢复父条带裁剪，供后续同级子组件继续条带重绘。必须沿用浮点边界：
                        // 条带上下沿是物理整像素反除回逻辑的值，截断成整数会重新引入半覆盖行。
                        render.push_clip_f32(self.x, d_top, inner_w, d_bottom - d_top);
                        continue;
                    }
                    // F1：Scene3D 条带特例（仿嵌套 ScrollView）：条带裁剪下 current_clip 只
                    // 拿到窄条带，合成 scissor 会把 3D 贴成一条；弹出条带裁剪改用内容区
                    // 完整裁剪重绘（2D 层仅铺自身背景色，代价是脏区扩为本组件全矩形）。
                    #[cfg(feature = "3d")]
                    if in_band
                        && widget
                            .as_any()
                            .downcast_ref::<crate::component::widget::scene3d::Scene3D>()
                            .is_some()
                    {
                        let (d_top, d_bottom) = dirty.unwrap();
                        render.pop_clip();
                        render.push_clip_f32(self.x, self.y, inner_w, self.height);
                        widget.set_position(sx, y - self.scroll_offset);
                        render_child_in_alpha(&**widget, render, comp_id);
                        widget.set_position(x, y);
                        render.pop_clip();
                        render.push_clip_f32(self.x, d_top, inner_w, d_bottom - d_top);
                        continue;
                    }
                    // 应用滚动偏移渲染到 (x - scroll_offset_x, y - scroll_offset)，渲染完成后恢复到布局位置
                    widget.set_position(sx, y - self.scroll_offset);
                    render_child_in_alpha(&**widget, render, comp_id);
                    widget.set_position(x, y);
                }
        }
    }

    /// 脏子件增量重绘的裁剪框（屏幕空间）：四周预留描边余量后再夹到 ScrollView 视口。
    ///
    /// 居中描边（如 `border-width: 2px` 的圆角 Button）有半圈落在子件自身矩形之外；
    /// 仅按子件紧包围盒裁剪会把贴视口一侧的半圈截掉，令同一按钮左右/上下边框粗细不一，
    /// 且与全量重绘（按视口裁剪）结果不一致（advice #64）。余量取 4px 逻辑值，覆盖
    /// 常见描边宽度与抗锯齿外扩；夹到视口保证属性动画越界的子件仍不污染相邻组件。
    pub(crate) fn dirty_child_clip_rect(
        child: (f32, f32, f32, f32),
        viewport: (f32, f32, f32, f32),
    ) -> Option<(f32, f32, f32, f32)> {
        const STROKE_PAD: f32 = 4.0;
        let (ox1, oy1, ox2, oy2) = child;
        let (vx, vy, vw, vh) = viewport;
        let clip_left = (ox1 - STROKE_PAD).max(vx);
        let clip_top = (oy1 - STROKE_PAD).max(vy);
        let clip_right = (ox2 + STROKE_PAD).min(vx + vw);
        let clip_bottom = (oy2 + STROKE_PAD).min(vy + vh);
        let clip_w = clip_right - clip_left;
        let clip_h = clip_bottom - clip_top;
        if clip_w <= 0.0 || clip_h <= 0.0 {
            return None;
        }
        Some((clip_left, clip_top, clip_w, clip_h))
    }

    /// 滚动条滑块 / 轨道颜色：取当前皮肤 `var(--scrollbar)` token，随换肤同步。
    /// 无 token 时回落到既有固定灰，保证未注册色板的宿主逐像素不变。
    fn scrollbar_colors() -> (Color, Color) {
        let thumb = crate::ui::style_sheet::style_tokens()
            .get("scrollbar")
            .and_then(|v| crate::ui::builder::parse_color(v))
            .unwrap_or_else(|| Color::rgb(120, 120, 130));
        let track = Color::rgba(thumb.red, thumb.green, thumb.blue, 70);
        (thumb, track)
    }

    /// 渲染滚动条（在"外挂"到窗口最右边缘的独占列内局部清除并重绘，不影响内容）
    fn render_scrollbar(&self, render: &mut dyn Render) {
        // 退化几何（面板被收起成 0px / 尚未参与布局）不画独占列：此时这一列不属于本容器，
        // 铺底色会盖掉真正占据该像素的相邻面板，形成一条无主的竖带。
        if self.width <= 0.0 || self.height <= 0.0 {
            return;
        }
        let sb_col_x = (self.scrollbar_base_x() - SCROLLBAR_W) as i32;
        let sb_col_w = SCROLLBAR_W as u32;

        if let Some((sb_x, thumb_y, thumb_h, _track_h)) = self.scrollbar_geometry() {
            self.last_scrollbar_visible.set(true);
            // 有滚动条：用容器实际底色【不透明】铺满滚动条独占列，再画轨道/滑块。
            // 关键修复：旧实现用 clear_rect 擦除该列，而 clear_rect 填充的是渲染器内建的
            // 近黑底色 rgb(30,30,35)——在浅色主题下会在滚动条位置留下一条与内容脱节的深色
            // "虚影"竖带，滚动时尤为明显。改用容器自身底色（与下方无滚动条分支一致）不透明
            // 覆盖整列：既能完整擦除上一帧旧滑块像素（防拖尾/残影像素累积），又让该列在任何
            // 主题下都与内容区融为一体。
            let theme = crate::theme::get_theme();
            let bg = self.background_color.as_ref().map(|cs| cs.unwrap_or_color(theme.surface_color)).unwrap_or(theme.surface_color);
            let col_fill = Rectangle::new(sb_col_x, self.y as i32, sb_col_w as i32, self.height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(col_fill,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
            let track_y = (self.y + 2.0) as i32;
            let track_h = (self.height - 4.0) as i32;
            let sb_w = (SCROLLBAR_W - SCROLLBAR_PAD * 2.0) as i32;
            let (thumb_color, track_color) = Self::scrollbar_colors();
            let track_rect = Rectangle::new(sb_x as i32, track_y, sb_w, track_h);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color))))));
            // 滑块坐标/尺寸 round 而非截断：与 offset 的取整/吸附节奏一致，快滑时不再
            // 在「截断小数尾巴攒一步再跳」的错峰里拖内容一条。
            let thumb_rect = Rectangle::new(sb_x as i32, thumb_y.round() as i32, sb_w, thumb_h.round() as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(thumb_color))))));
        } else {
            // 内容未溢出：不显示滚动条，也不预留滚动条列（内容已按全宽 inner_width 顶格绘制）。
            // 此处绝不能再铺底色覆盖右缘 10px，否则会把顶格的表格/内容抹成一条空白带。
            // 旧滑块像素由滚动条可见性翻转时的全量重绘统一清掉。
            self.last_scrollbar_visible.set(false);
            let _ = (sb_col_x, sb_col_w);
        }

        // 底部横向滚动条（叠加式，仅在内容超宽时出现）：绘制在内容区底部、纵向滚动条之后，盖于内容之上。
        if let Some((thumb_x, thumb_w, track_x, track_w)) = self.scrollbar_geometry_x() {
            let bar_top = self.y + self.height - SCROLLBAR_H;
            let sb_h = (SCROLLBAR_H - SCROLLBAR_PAD * 2.0) as i32;
            let track_y = (bar_top + SCROLLBAR_PAD) as i32;
            let (thumb_color, track_color) = Self::scrollbar_colors();
            let track_rect = Rectangle::new(track_x as i32, track_y, track_w as i32, sb_h);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color))))));
            let thumb_rect = Rectangle::new(thumb_x.round() as i32, track_y, thumb_w.round() as i32, sb_h);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(thumb_color))))));
        }
    }

    /// 边框的视觉状态签名。仅在焦点态、边框色/宽/圆角或容器几何变化时才会改变。
    fn border_signature(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.x as i32, self.y as i32, self.width as i32, self.height as i32,
            self.is_focused,
            self.border_color.clone().unwrap_or_default(),
            self.border_width.map(|v| v.to_bits()).unwrap_or(0),
            self.border_radius.to_bits(),
        )
    }

    /// 滚动条的视觉状态签名。仅在滚动条"外挂"基线、容器竖向几何、是否显示或滑块几何变化时改变。
    /// 取整与 render_scrollbar 的 round 保持一致（否则亚像素抖动会让签名逐帧变化、无谓重画）。
    fn scrollbar_signature(&self) -> String {
        let geom = self
            .scrollbar_geometry()
            .map(|(x, ty, th, tr)| (x as i32, ty.round() as i32, th.round() as i32, tr as i32));
        let geom_x = self
            .scrollbar_geometry_x()
            .map(|(tx, tw, kx, kw)| (tx.round() as i32, tw.round() as i32, kx as i32, kw as i32));
        format!(
            "{}|{}|{}|{:?}|{:?}|{}",
            self.scrollbar_base_x() as i32,
            self.y as i32,
            self.height as i32,
            geom,
            geom_x,
            crate::ui::style_sheet::style_tokens_version(),
        )
    }

    /// 条件性重绘边框与滚动条（"容器装饰"）。
    ///
    /// `force` 为 true 时无条件重绘：全量重绘/条带平移后内容区被清或搬移，必须补画。
    /// 为 false 时（无变化早退、脏子组件局部重绘）仅在各自签名相较上次绘制发生变化时才重绘——
    /// 这样当只有动画子组件（如 Loading）在自身矩形内刷新、未触及边框/滚动条带时，边框与整条
    /// 滚动条列都不会被无谓重画，脏区缩到动画本身那一小块。
    fn render_decoration(&self, render: &mut dyn Render, force: bool) {
        let bnew = self.border_signature();
        if force || *self.border_sig.borrow() != bnew {
            self.draw_border(render);
            *self.border_sig.borrow_mut() = bnew;
        }
        let snew = self.scrollbar_signature();
        if force || *self.scrollbar_sig.borrow() != snew {
            self.render_scrollbar(render);
            *self.scrollbar_sig.borrow_mut() = snew;
        }
    }
}

// ======================== Widget trait 实现 ========================

impl Widget for ScrollView {
    /// 交出内容区全部子件，供运行期态快照/回注递归下钻（与 `inner_widget_entries` 同源）。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }

    /// 通用抬起出口：TabPage 内联的 ScrollView 不进 registry 顶层 release 臂，
    /// 由 TabControl 的通用兜底调到此处。只回收内容区 Button 的按下态，不复用完整
    /// `handle_mouse_release`——否则会抢在 registry 显式调用之前消费掉滚动条拖拽态，
    /// 令 `dragging_widget_id` 无法复位。
    fn on_mouse_release(&mut self, _x: f32, _y: f32) -> bool {
        self.clear_inner_button_pressed()
    }
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }

    /// 内部件 id 明细：内容子件按模板 `id:` 属性交出（存于 `CachedWidget::binding_name`），
    /// 并逐子件**继续下钻**——内层 ScrollView / 内容区里的 Tab、Splitter 等同样持有
    /// 自己的内部件，于是窗口里任意嵌套层级只要写了 `id:` 都能命中。
    /// 缓存未建立时先惰性构建（同 `find_widget_by_id`），否则首次渲染前寻址会落空。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        self.ensure_content_widgets();
        let cached = self.cached_widgets.borrow();
        let mut entries = Vec::new();
        for c in cached.iter() {
            if let Some(name) = &c.binding_name {
                entries.push((name.clone(), c.widget.clone()));
            }
            if let Ok(w) = c.widget.lock() {
                entries.extend(w.inner_dsl_entries());
            }
        }
        entries
    }

    // =====  A3 拖拽：ScrollView 支持下钻内部子件 + 悬停边缘自动滚动 =====
    fn has_drag_inner(&self) -> bool { true }

    /// 下钻：把屏幕坐标 (x,y) 折算到内容空间（+scroll_offset_x/+scroll_offset），
    /// 遍历缓存子件取命中且面积最小者交出，附带偏移供注册表回折算行级命中。
    fn drag_inner_hit(&self, x: f32, y: f32) -> Option<(u64, WidgetPtr, (f32, f32))> {
        let cx = x + self.scroll_offset_x;
        let cy = y + self.scroll_offset;
        let mut best: Option<(u64, WidgetPtr, f32)> = None;
        for (id, w) in self.inner_widget_entries() {
            if let Ok(ww) = w.lock() {
                let (wx, wy) = ww.get_position();
                let (pw, ph) = ww.get_size();
                if pw <= 0.0 || ph <= 0.0 {
                    continue;
                }
                if cx >= wx && cx <= wx + pw && cy >= wy && cy <= wy + ph {
                    let area = pw * ph;
                    if best.as_ref().map(|(_, _, a)| area < *a).unwrap_or(true) {
                        best = Some((id, w.clone(), area));
                    }
                }
            }
        }
        best.map(|(id, w, _)| (id, w, (self.scroll_offset_x, self.scroll_offset)))
    }

    /// 按 id 取内容子件（供拖拽总线寻址内层声明了 `draggable`/`drop-target` 的组件）。
    /// 折算量与 [`drag_inner_hit`](ScrollView::drag_inner_hit) 同套约定：子件持久位置处于**内容空间**
    /// （含容器原点、不含滚动），故自身空间坐标 = 窗口坐标 + (scroll_offset_x, scroll_offset)。
    /// 缓存未建立时触发一次惰性构建（同 `find_widget_by_id`），否则能力位登记早于首次渲染会取不到。
    ///
    /// 本容器取不到时**逐子件下钻**（页面里再套 ScrollView/Tab/Splitter 等持有内层子件的容器），
    /// 偏移沿祖先链累加：孙件屏幕坐标 = 孙件位置 − 内层容器偏移 − 本容器偏移。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        self.ensure_content_widgets();
        let base = (self.scroll_offset_x, self.scroll_offset);
        let direct = self.cached_widget_map.borrow().get(&id).cloned();
        if let Some(widget) = direct {
            return Some((widget, base));
        }
        let children: Vec<WidgetPtr> = self.cached_widget_map.borrow().values().cloned().collect();
        for child in children {
            if let Ok(cw) = child.lock()
                && let Some((w, (dx, dy))) = cw.dnd_inner_find(id) {
                    return Some((w, (dx + base.0, dy + base.1)));
                }
        }
        None
    }

    /// 悬停本容器上/下/左/右边缘带时步进滚动（即时落位，不走惯性动画）：返回是否发生变化。
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 28.0;
        let step = 30.0;
        let before_y = self.scroll_offset;
        let before_x = self.scroll_offset_x;
        self.cancel_scroll_anim(false);
        self.cancel_scroll_anim(true);
        if y < self.y + edge {
            self.set_scroll_offset(self.scroll_offset - step);
        } else if y > self.y + self.height - edge {
            self.set_scroll_offset(self.scroll_offset + step);
        } else if x < self.x + edge {
            self.set_scroll_offset_x(self.scroll_offset_x - step);
        } else if x > self.x + self.width - edge {
            self.set_scroll_offset_x(self.scroll_offset_x + step);
        } else {
            return false;
        }
        (self.scroll_offset - before_y).abs() > 0.01 || (self.scroll_offset_x - before_x).abs() > 0.01
    }

    /// 下钻内容子件自述的光标形状（内部 Splitter 的条被悬停/拖拽时要 col/row-resize）。
    ///
    /// 子件坐标处于内容空间，`handle_content_mouse_move` 已按同一口径把屏幕坐标折算后
    /// 喂给子件刷新 hover，故此处只读不判。无子件表态→不表态（容器自身无可调轴）。
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        for (_id, widget) in self.inner_widget_entries() {
            if let Ok(w) = widget.lock()
                && let Some(shape) = w.cursor_shape() {
                    return Some(shape);
                }
        }
        None
    }

    /// 网格属性的**运行期 `{{}}` 绑定双路径**（同 ReadMe §11.3「静态 + 运行期两处都接」）：
    /// 让 `grid-size: {{step}}` 与 DSL 字面量同等生效。
    ///
    /// 为何需要它：设计器预览区（`preview_slot`）每次 `update_region` 都会连插槽自身的 widget
    /// 一起重建，而重建发生在回调返回**之后**——所以下发的网格态会被 DSL 播种值盖掉，且应用侧
    /// 无论推迟几帧都驱不净（消息积压时就漏）。改走属性绑定后，框架在重建完成的**同一**消息处理
    /// 里调 `apply_attr_bindings` 把最新值推下来，不存在时序窗口。
    ///
    /// 网格态必须经 [`set_grid`](ScrollView::set_grid) 下发（内含差异判定、位图缓存失效与全量重绘
    /// 请求），不能当普通字段直写；`grid-color` 仍只认 DSL 静态声明（本路径无颜色解析器）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "grid-size" | "grid_size" => {
                let step = crate::ui::attr_parse::parse_f32(value).unwrap_or(0.0);
                self.set_grid(step, None);
            }
            // 可编程滚动偏移（PropertyAnimation 任意数值属性通路的落点，`property:
            // "scroll-offset"` / `"scroll-offset-x"`）：走私有 set_scroll_offset(_x)——
            // 钳制到 [0, max]、物理像素吸附、收起内部展开浮层与 @scroll 冒泡全保留，
            // 程序化滚动与用户滚动同一把尺。动画期间每帧偏移变化都会冒泡一条 @scroll，
            // .ui 的 @scroll 回调若会反向改偏移请注意别和动画互相打架。
            "scroll-offset" | "scroll-offset-y" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_scroll_offset(v);
                }
            }
            "scroll-offset-x" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_scroll_offset_x(v);
                }
            }
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }

    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 记录当前 DPI 缩放因子，供 set_scroll_offset 把偏移吸附到物理像素网格。
        self.render_scale.set(render.get_scale_factor().max(0.01));

        // 先确定本帧垂直滚动条是否可见（决定右侧是否让出独占列），
        // 保证紧随其后的 inner_w 与最终内容布局、滚动条绘制三者同口径。
        self.prepare_layout();
        let sb_visible = self.scrollbar_geometry().is_some();
        // 内容区宽度（仅Vertical滚动条可见时不含最右侧独占列），避免清空/重绘时覆盖不该覆盖的内容
        let inner_w = self.inner_width();

        self.ensure_content_widgets();

        // 嵌套判定：本组件若正处于某祖先 ScrollView 的渲染过程中，则父可能刚清空
        // （全量路径）或正在条带重绘本组件所在区域，此时不能早退、也不能只重绘脏
        // 子组件，必须完整重绘自身。线程局部在 render 期间由外层 ScrollView 置位，
        // 自动支持多层嵌套。
        let _nest_guard = ScrollNestGuard(IN_SCROLLVIEW.with(|c| c.replace(true)));
        let nested = _nest_guard.0;

        let last_off = self.last_render_offset.get();
        let size_ok = (self.last_render_w.get() - inner_w).abs() < 1.0
            && (self.last_render_h.get() - self.height).abs() < 1.0;
        let dy = last_off - self.scroll_offset;
        // 物理像素位移：分数 DPI 下逻辑 dy 可能为小数（如 0.8），是否“发生滚动”
        // 必须以物理位移为准，否则 |dy|<1 会被误判为未滚动而不重绘。
        let pdy = (dy * self.render_scale.get()).round() as i32;
        // 横向偏移变化量：早退/条带 blit/脏子组件局部重绘三种复用路径都只能垂直搬运或
        // 原地复用像素，无法反映横向平移。故只要本帧横向偏移变化（物理位移非 0），就必须
        // 强制走全量重绘。scroll_offset_x=0（纯垂直）时 pdx 恒为 0，零影响。
        let dx = self.last_render_offset_x.get() - self.scroll_offset_x;
        let pdx = (dx * self.render_scale.get()).round() as i32;
        // 整数 DPI 回退门控：早期条带复用只在 scale_factor 为整数（含 1.0/2.0）时启用——分数
        // DPI（1.25/1.5/2.625/2.75/3.5）下 blit 按整物理行搬运，而补绘条带用逻辑整数边界，
        // 边界行只被裁剪遮罩部分覆盖，与平移后的旧像素混合成逐帧移动的行级条纹。现在条带
        // 边界改由渲染器上报的物理几何算出（见下方 geom），任意 DPI 都能精确对齐物理网格；
        // 仅当渲染器不提供该几何（返回 None）时才退回此门控，非整数 DPI 走全量重绘（同旧版）。
        let int_scale = (self.render_scale.get() - self.render_scale.get().round()).abs() < 0.01;
        // 底部叠加式横向滚动条画在内容带之上：若 blit 源区含该带，滚动条像素会被逐帧垂直
        // 搬进内容中部且永不被覆盖（源/目标均裁在区域内），表现为带横向滚动条时纵向滚动残留
        // 一根根幽灵条。故可见时把 blit 区收缩到其上方，该条带每帧全量补绘（见下方 hb 重绘）。
        let hbar_h = if self.is_hscrollbar_visible() { SCROLLBAR_H } else { 0.0 };
        let blit_h = (self.height - hbar_h).max(0.0);
        // 询问渲染器本次滚动 blit 的物理几何 (px, py, pw, ph, pdy)：与 blit_scroll 共用同一套
        // 取整规则，调用方据此把「blit 未写入、必须补绘」的条带边界算在物理像素网格上。
        let geom = render.scroll_blit_geometry(self.x as i32, self.y as i32, inner_w as u32, blit_h as u32, dy);
        // 横向滚动条带的物理行区间 = 完整视口区域与内容区域所占物理行之差
        let geom_full = if hbar_h > 0.0 {
            render.scroll_blit_geometry(self.x as i32, self.y as i32, inner_w as u32, self.height as u32, dy)
        } else {
            None
        };
        // 诊断日志：确认实际 DPI 与滚动几何，判断条纹是否来自 blit 路径（项目约定用 debug!）。
        if pdy != 0 {
            tracing::debug!(
                "[SV_SCROLL] sf={:.3} int_scale={} geom={} dy={:.2} pdy={} scroll={:.2} last={:.2} inner_w={:.1} h={:.1} blit={}",
                self.render_scale.get(), int_scale, geom.is_some(), dy, pdy, self.scroll_offset, last_off,
                inner_w, self.height, scroll_blit_enabled());
        }

        // ============ 无变化早退：偏移未变且无脏子组件时跳过内容重绘 ============
        // 滚动偏移、视口尺寸、脏子组件均未变化时，内容区像素与上一帧一致，无需
        // 清空+全量重绘；只复绘廉价的边框与滚动条（覆盖焦点态等状态驱动视觉）。
        // 前提：上一帧画面仍完整保留（frame_reusable，整幅 clear/resize 后为 false，
        // 必须走全量路径）；嵌套内层不可早退（父可能刚清空其区域，见上）。
        if !nested && !host_coat_repainting() && size_ok && pdy == 0 && pdx == 0
            && self.last_scrollbar_visible.get() == sb_visible
            && self.dirty_children.borrow().is_empty()
            && render.can_reuse_frame()
            && !self.needs_full_redraw.get() {
            self.render_decoration(render, false);
            return;
        }

        // ============ 条带复用：滚动时复用已渲染像素，仅重绘新露出的窄条 ============
        // 判定条件：视口尺寸未变、滚动偏移发生（物理位移非 0）、且位移量小于视口高
        // （位移过大时平移复用收益低于全量重绘，直接走全量路径）。
        // 条带边界落在物理像素网格上（geom 提供），分数 DPI（手机）同样可用；
        // 渲染器未上报几何时退回整数 DPI 门控。条带 blit 已固化恒开（原 HYGUI_SCROLL_BLIT 环境变量删除）。
        // `needs_full_redraw`（主题/网格/内容结构变化等）时必须走全量路径，不能只补绘条带。
        if !nested && !self.needs_full_redraw.get() && scroll_blit_enabled() && size_ok && pdy != 0
            && pdx == 0 && self.last_scrollbar_visible.get() == sb_visible
            && dy.abs() < self.height && (geom.is_some() || int_scale) {
            // 持久画布原地平移：仅顶层 ScrollView 走本路径（`!nested`）。嵌套内层不走 blit——
            // 父级滚动时会把包含内层组件的整块像素一起平移，内层再自我平移会二次搬动父级
            // 已复用的像素，且内层的内容坐标裁剪由父级路径统一处理；故嵌套一律全量重绘。
            // 传入逻辑浮点 dy，由渲染层按 scale_factor 转物理像素。
            let reused = render.blit_scroll(self.x as i32, self.y as i32, inner_w as u32, blit_h as u32, 0.0, dy);
            if reused {
                // 物理行 → 逻辑浮点：边界乘回 scale_factor 后仍是整数，裁剪遮罩按 AA 覆盖时
                // 逐像素全覆盖或全不覆盖，不会留下半覆盖的边界行（条纹根源）。
                let sf = self.render_scale.get().max(0.01);
                let to_logical = |v: i32| v as f32 / sf;
                let bg = self.background_color.as_ref().map(|cs| cs.unwrap_or_color(theme.surface_color)).unwrap_or(theme.surface_color);

                // 新露出的条带 = blit 未写入的物理行区间：blit 只改写「源行仍落在区域内」的目标行，
                // 源行移出区域的行仍是上一帧画面，必须补绘。
                //   pdy<0 内容上移（底部露出）→ [py+ph+pdy, py+ph)；
                //   pdy>0 内容下移（顶部露出）→ [py, py+pdy)。
                // 两端夹紧到 blit 区内：|dy| 接近视口高时位移行数可能超出区域，越界补绘会盖到
                // 容器外的邻居像素（无祖先裁剪时尤其明显）。
                // 补绘条带向平移区一侧外扩 1 物理行作重叠保险（scroll_blit_band 统一实现）：
                // 补绘坐标是物理整数反除回逻辑浮点，乘回 sf 的 ±1 ulp 往返会让接缝行的 AA 遮罩
                // 只覆盖半个像素；重叠 1 行后接缝行必被补绘重画，消除残留旧帧像素的竖直拖影。
                let (band_left, band_top, band_w, band_bottom) = match geom {
                    Some((px, py, pw, ph, p_dy)) => {
                        let (t, b) = scroll_blit_band(py, ph, p_dy);
                        // 第 4 元是条带**底边**（物理行号）不是高度：下方 band_h = band_bottom - band_top
                        // 与 cull 区间 Some((band_top - 1.0, band_bottom + 1.0)) 都按底边口径使用。
                        (to_logical(px), to_logical(t), to_logical(pw), to_logical(b))
                    }
                    // 渲染器未提供物理几何：仅在整数 DPI 下走到这里，整数边界本就对齐网格
                    None => {
                        let bh = dy.abs().ceil();
                        let bt = if dy < 0.0 { self.y + self.height - bh } else { self.y };
                        (self.x, bt, inner_w, bt + bh)
                    }
                };
                let band_h = (band_bottom - band_top).max(0.0);

                // 先设条带裁剪，再补绘容器背景（平移不会覆盖该区域，避免残留上一帧背景色）：
                // 铺底矩形自身若取整到逻辑整数，其边界行同样会欠覆盖，故外扩 1 逻辑像素后用
                // 精确裁剪切齐——条带内每个物理像素都被背景覆盖。
                render.push_clip_f32(band_left, band_top, band_w, band_h);
                let band_bg = Rectangle::new(
                    (band_left - 1.0).floor() as i32,
                    (band_top - 1.0).floor() as i32,
                    (band_w + 2.0).ceil() as i32,
                    (band_h + 2.0).ceil() as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(band_bg,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));

                // 只重绘与新露出条带相交的内容子组件（cull 区间外扩 1 逻辑像素，避免边界处与
                // 条带相交却未落入取整区间的子组件被漏绘，多余部分由裁剪切掉）
                if self.content_template.borrow().is_some() {
                    self.render_template_content(render, Some((band_top - 1.0, band_bottom + 1.0)));
                }
                render.pop_clip();

                // 横向滚动条带被排除在 blit 之外，其内容像素是上一帧的旧画面（可能还含
                // 条带自身），必须随本帧滚动全量补绘；滚动条本体随后由 render_decoration 盖回。
                if hbar_h > 0.0 {
                    // 该带的物理行区间 = 完整视口 blit 区与内容 blit 区所占行之差。
                    // 顶边向内容 blit 区侧外扩 1 物理行作重叠保险（与主条带同款）：该行既被
                    // blit 平移改写、又被 hb 带补绘，保证接缝行必被重画、不残留旧帧混合像素。
                    let (hb_top, hb_bottom) = match (geom, geom_full) {
                        (Some((_, py, _, ph, _)), Some((_, _, _, ph_full, _))) if ph_full > ph => {
                            (to_logical((py + ph - 1).max(py)), to_logical(py + ph_full))
                        }
                        _ => (self.y + self.height - hbar_h, self.y + self.height),
                    };
                    let hb_h = (hb_bottom - hb_top).max(0.0);
                    render.push_clip_f32(band_left, hb_top, band_w, hb_h);
                    let hb_bg = Rectangle::new(
                        (band_left - 1.0).floor() as i32,
                        (hb_top - 1.0).floor() as i32,
                        (band_w + 2.0).ceil() as i32,
                        (hb_h + 2.0).ceil() as i32,
                    );
                    render.draw_shape(Shape::Rectangle(ShapeAttr(hb_bg,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
                    if self.content_template.borrow().is_some() {
                        self.render_template_content(render, Some((hb_top - 1.0, hb_bottom + 1.0)));
                    }
                    render.pop_clip();
                }

                // 条带平移后需补画容器装饰（边框+滚动条），此处强制重绘
                self.render_decoration(render, true);

                // 滚动后子组件位置已变，旧的待重绘标记失效
                self.dirty_children.borrow_mut().clear();
                self.last_render_offset.set(self.scroll_offset);
                return;
            }
        }

        // ============ 局部重绘：仅重绘变化的子组件，其余像素复用 ============
        // 点击按钮/输入框聚焦/光标闪烁等小改动，若走全量路径会重新光栅化整页内容
        // （图片、表格、树等），造成明显卡顿。这里复用上一帧内容区，只重绘脏子组件。
        let dirty_children = self.dirty_children.borrow();
        if !nested && !host_coat_repainting() && size_ok && pdy == 0 && pdx == 0
            && !dirty_children.is_empty()
            && !self.needs_full_redraw.get() {
            // 免 blit：持久画布上滚动偏移未变，无需任何像素搬运；脏子组件会完整
            // 重绘自身矩形（含背景），直接覆盖绘制即可。仅确认上一帧画面仍可复用。
            let reused = render.can_reuse_frame();
            if reused {
                // 本路径靠子件自铺背景擦除旧像素，绝不能让子件省掉铺底；同时这些脏子件
                // 的真实绘制范围（图片/徽标/阴影）无从确证，外层若有铺底记账一律作废。
                child_coat_invalidate();
                let _bg = self.background_color.as_ref().map(|cs| cs.unwrap_or_color(theme.surface_color)).unwrap_or(theme.surface_color);
                let mut touches_decoration = false;
                // 脏子件同样是宿主内层件，各自的 `opacity` 必须与整树帧同值，否则
                // 「整树帧半透明、增量帧不透明」的漂移会在点击/聚焦后被肉眼看见。`dirty_children`
                // 只存指针 ⇒ 在**未持任何件锁**时按 `cached_widget_map` 反查 component.id。
                let inner_entries = self.inner_widget_entries();
                for child in dirty_children.iter() {
                    let cid = inner_entries
                        .iter()
                        .find(|(_, w)| Arc::ptr_eq(w, child))
                        .map(|(id, _)| *id)
                        .unwrap_or(0);
                    if let Ok(mut w) = child.lock() {
                        let (cx, cy) = w.get_position();
                        let (cw, ch) = w.get_size();
                        if cw <= 0.0 || ch <= 0.0 {
                            continue;
                        }
                        // 子组件当前可见位置（已含滚动偏移）
                        let vy = cy - self.scroll_offset;
                        // 超出视口则不重绘
                        if vy + ch < self.y || vy > self.y + self.height {
                            continue;
                        }
                        // 该脏子组件是否覆盖到边框带或滚动条列：若是，本帧必须补画被其
                        // 盖住的容器装饰（否则旧边框残留）。居中动画等不贴边的组件不触发。
                        if !touches_decoration {
                            let bw = self.border_width.unwrap_or(1.0).max(2.0);
                            let right = self.x + self.width;
                            let bottom = self.y + self.height;
                            if cx < self.x + bw || cx + cw > right - bw
                                || vy < self.y + bw || vy + ch > bottom - bw {
                                touches_decoration = true;
                            }
                            let base_x = self.scrollbar_base_x();
                            if !touches_decoration
                                && cx + cw > base_x - SCROLLBAR_W
                                && cx < base_x
                                && vy + ch > self.y
                                && vy < bottom {
                                touches_decoration = true;
                            }
                            // 脏子组件覆盖到底部叠加式横向滚动条带：其重绘会盖掉滚动条
                            // 像素，本帧必须连容器装饰一起补画，否则条带出现缺口残留。
                            if !touches_decoration && self.is_hscrollbar_visible()
                                && cx + cw > self.x && cx < self.x + self.inner_width()
                                && vy + ch > bottom - SCROLLBAR_H && vy < bottom {
                                touches_decoration = true;
                            }
                        }
                        // 子组件自身会在其边界内完整重绘（含背景），故无需额外铺底；
                        // 直接用 clip 限制在其矩形内重绘即可（blit 已保留周边像素）。
                        // 例外：Badge 的标记中心对齐组件右上角、向上/右溢出自身矩形，
                        // 裁剪区需扩展至标记包围盒，否则增量重绘后徽标顶部被裁掉。
                        let mut ox1 = cx;
                        let mut oy1 = vy;
                        let mut ox2 = cx + cw;
                        let mut oy2 = vy + ch;
                        if let Some(badge) = w.as_any().downcast_ref::<crate::component::widget::badge::Badge>()
                            && let Some((bx, by, bw, bh)) = badge.overflow_rect(&*render) {
                                // overflow_rect 是**内容空间**坐标（徽标 `x/y` 恒为布局坐标），
                                // 而这里的裁剪框是**屏幕空间**（`vy = cy - scroll_offset`）。
                                // 直接把内容 y 混进屏幕 y 会让 clip 顶边在滚动后落回组件顶边，
                                // 标记向上溢出的那截不被重绘——表现为滚动后徽标数字上半截停在
                                // 旧值、下半截已是新值。故只取「相对自身矩形的越界量」再扩到
                                // 屏幕矩形上，与两套坐标系无关（横向同理，兼容 scroll_offset_x）。
                                let ext_l = (cx - bx).max(0.0);
                                let ext_t = (cy - by).max(0.0);
                                let ext_r = (bx + bw - (cx + cw)).max(0.0);
                                let ext_b = (by + bh - (cy + ch)).max(0.0);
                                ox1 -= ext_l;
                                oy1 -= ext_t;
                                ox2 += ext_r;
                                oy2 += ext_b;
                            }
                        // Slider 的 show-value 数值文本绘制在自身矩形右侧之外（x+width+6），
                        // 增量重绘若只裁剪自身矩形，数值区域会被 clip 掉、拖动后数字不变。
                        // 扩展裁剪区至数值标签右边界，令其随同滑块一起重绘。
                        if let Some(slider) = w.as_any().downcast_ref::<crate::component::widget::slider::Slider>()
                            && slider.show_value {
                                ox2 = ox2.max(cx + cw + 44.0);
                            }
                        // 增量重绘裁剪框四周须留描边余量再夹到视口：圆角按钮等控件的
                        // border 由 tiny-skia 居中描边，外半圈落在自身矩形之外；若仅按
                        // [ox1,ox2]×[oy1,oy2] 裁剪，贴着视口左侧/顶部/底部的子件会被截掉
                        // 半圈描边（如 border-width: 2px 呈左 1px、其余 2px），与全量重绘
                        // 按视口裁剪的结果不一致（advice #64）。
                        let Some((clip_left, clip_top, clip_w, clip_h)) = Self::dirty_child_clip_rect(
                            (ox1, oy1, ox2, oy2),
                            (self.x, self.y, inner_w, self.height),
                        ) else {
                            continue;
                        };
                        // 应用滚动偏移：将 widget 位置临时设为屏幕坐标再渲染，
                        // 与 render_template_content 保持一致，否则 dirty 子组件
                        // 会画在内容空间坐标上（不随滚动移动）。
                        w.set_position(cx, vy);
                        render.push_clip(clip_left as i32, clip_top as i32, clip_w as u32, clip_h as u32);
                        render_child_in_alpha(&**w, render, cid);
                        render.pop_clip();
                        w.set_position(cx, cy);
                    }
                }
                drop(dirty_children);
                self.dirty_children.borrow_mut().clear();

                self.render_decoration(render, touches_decoration);
                self.last_render_offset.set(self.scroll_offset);
                return;
            }
        }
        drop(dirty_children);
        // 无法局部复用时清空待重绘列表，交由全量重绘统一处理
        self.dirty_children.borrow_mut().clear();

        // ============ 全量重绘路径（首帧 / 尺寸变化 / 无滚动 / 无法复用）============
        // 仅清空内容区，滚动条列在 render_scrollbar 内单独局部清除
        //
        // 【冗余擦除消除】容器底色为**不透明纯色**时，紧随其后的底色填充会把同一矩形
        // 逐像素改写，`clear_rect` 那一遍整视口写入（Retina 2160×1440 下 12MB）纯属白付。
        // 实测依据：滚动帧 raster 相耗时与「整视口铺底遍数」成正比（条带 blit 对照下只画
        // 8% 面积时 raster 3.95ms → 0.52ms），故省掉一遍铺底即省约 1/3 的 raster 耗时。
        // 脏区记账不受影响：填充走 draw_shape 的快速矩形路径，内部按实际写入范围
        // `add_damage_logical` 登记，覆盖范围与被省掉的擦除区一致。
        //
        // ⚠ 分数 DPI 下仍保留擦除：`clear_rect` 的物理取整（`(v*sf) as i32` 截断）与
        // `fill_rect` 的裁剪求交可能差一物理像素列，省掉擦除就会把那列陈旧像素留在画面
        // 上（正是本容器历史上「滚动残影」的那类不可自愈缺陷）。宁多付一遍铺底。
        let bg_style = self.background_color.clone().unwrap_or(ColorStyle::Color(theme.surface_color));
        let sf = self.render_scale.get();
        let int_scale = (sf - sf.round()).abs() < 0.01;
        let bg_covers_clear = match &bg_style {
            ColorStyle::Color(c) => c.alpha == 255,
            // 渐变走独立填充函数，不透明性取决于色标，保守按「仍需擦除」处理
            _ => false,
        };
        if !(int_scale && bg_covers_clear) {
            render.clear_rect(self.x as i32, self.y as i32, inner_w as u32, self.height as u32);
        }
        // 铺底色实际用的不透明纯色（`bg_style` 随后被 DrawAttr 取走，这里先留一份）
        let coat_color = match &bg_style {
            ColorStyle::Color(c) if c.alpha == 255 => Some(*c),
            _ => None,
        };
        // 容器背景（限定内容区）
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, inner_w as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)))));
        // 网格底纹紧跟底色、在内容之下（声明了 `grid-size` 的容器才多这一笔，常规页面零开销）
        self.render_grid(render, inner_w);

        self.draw_border(render);
        *self.border_sig.borrow_mut() = self.border_signature();

        // 渲染内容模板（裁剪 + 滚动偏移），裁剪区限定在内容区，不越界
        if self.content_template.borrow().is_some() {
            // 【子件冗余铺底消除】容器刚把整块内容区铺成不透明纯色，视口内的文本类子件
            // 再各铺一遍同色底就是重复写像素：实测 raster 相耗时与「整视口铺底遍数」
            // 成正比，省掉这一遍可去掉约一半的填充面积（见 child_coat_may_skip 文档）。
            // 记账成立的四条前提全部逐帧核对，任何一条不满足即退回子件自铺：
            //  ① 本次铺底是不透明**纯色**（渐变由色标决定不透明性，不作保证）；
            //  ② DPI 为整数（分数 DPI 下取整边界会让底色与裁剪区差一列，正是残影那类缺陷）；
            //  ③ 没有网格底纹（线画在底色之上，子件省掉铺底就会让网格线从字间透出来）；
            //  ④ 兄弟之间不重叠（由 Label 逐个登记自己的真实绘制范围来保证，见下）。
            // 不能建立时也要作废外层记账：本容器的底色已经染指外层区域。
            let _coat_guard = match coat_color {
                Some(c)
                    if int_scale && self.grid_size <= 0.0 && child_coat_enabled() =>
                {
                    Some(ChildCoatGuard::begin(c))
                }
                _ => {
                    child_coat_invalidate();
                    None
                }
            };
            render.push_clip(self.x as i32, self.y as i32, inner_w as u32, self.height as u32);
            self.render_template_content(render, None);
            render.pop_clip();
        } else {
            // 没有内容模板也要作废：外层若有记账，本容器的底色刚刚已把它盖掉了
            child_coat_invalidate();
        }

        // 绘制滚动条（仅在滚动条独占列内局部更新）
        self.render_scrollbar(render);
        *self.scrollbar_sig.borrow_mut() = self.scrollbar_signature();

        // 记录本次渲染状态，供下一帧双缓冲复用判定
        self.last_render_offset.set(self.scroll_offset);
        self.last_render_offset_x.set(self.scroll_offset_x);
        self.last_render_w.set(inner_w);
        self.last_render_h.set(self.height);
        // 强制整页重绘已消费，复位以便后续无变化的帧可正常早退
        self.needs_full_redraw.set(false);
    }

    fn is_scroll_view(&self) -> bool {
        true
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        if (self.width - width).abs() > 1.0 || (self.height - height).abs() > 1.0 {
            self.width = width;
            self.height = height;
            // 尺寸变化时清除缓存布局，避免使用过时的布局数据
            self.cached_layout.take();
        }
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

// ======================== Clickable trait 实现 ========================

impl Clickable for ScrollView {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== 测试 ========================

#[cfg(test)]
mod scrollbar_attach_tests {
    use super::*;

    fn sv(x: f32, y: f32, w: f32, h: f32, viewport: f32) -> ScrollView {
        let mut s = ScrollView::new(x, y, w, h);
        s.viewport_width = viewport;
        s
    }

    /// 只有真正贴到窗口右缘的容器才允许把滚动条独占列“外挂”到窗口右缘。
    /// 回归场景：设计器工作台的预览插槽（非最右列 / 被收起成 0px）也被 registry 告知
    /// viewport_width，无条件外挂会在窗口右缘铺出一条不属于本容器的浅色竖带并闪烁。
    #[test]
    fn only_edge_touching_scrollview_attaches_to_window_right() {
        // 整页最外层：match_parent 且右缘对齐窗口 → 外挂窗口右缘（原行为不变）
        let page = sv(48.0, 0.0, 1232.0, 800.0, 1280.0);
        assert_eq!(page.scrollbar_base_x(), 1280.0);

        // 非最右列（右侧还有 300px 面板）→ 回退自身右缘，不得侵占窗口右缘像素
        let inner = sv(240.0, 0.0, 500.0, 800.0, 1280.0);
        assert_eq!(inner.scrollbar_base_x(), 740.0);

        // 被收起成 0px 宽的面板 → 同样回退自身右缘（而不是跳到窗口右缘）
        let collapsed = sv(1280.0, 0.0, 0.0, 800.0, 1280.0);
        assert_eq!(collapsed.scrollbar_base_x(), 1280.0);
        let collapsed_left = sv(960.0, 0.0, 0.0, 800.0, 1280.0);
        assert_eq!(collapsed_left.scrollbar_base_x(), 960.0);

        // 未告知视口宽（嵌套内层模板件）→ 始终用自身右缘
        let nested = sv(100.0, 50.0, 200.0, 300.0, 0.0);
        assert_eq!(nested.scrollbar_base_x(), 300.0);
    }

    /// 退化几何的容器不得绘制滚动条独占列（宽或高为 0 时整列跳过）。
    /// 本用例以签名一致性作代理断言：独占列基线落在容器外时，铺色矩形会越出自身矩形。
    #[test]
    fn degenerate_geometry_column_stays_inside_self_rect() {
        let collapsed = sv(960.0, 0.0, 0.0, 800.0, 1280.0);
        let col_x = collapsed.scrollbar_base_x() - SCROLLBAR_W;
        // 修复前：col_x = 1270 落在容器 [960, 960] 之外，画出无主竖带
        assert!(col_x >= collapsed.x - SCROLLBAR_W);
        assert!(col_x <= collapsed.x + collapsed.width);
    }

    /// 网格点阵铺法：起点 (0,0) 也落点（同 CSS `background-size` 平铺），且点不越内容区。
    #[test]
    fn grid_dots_tile_from_origin_and_stay_inside() {
        // 100×50 区域、24 间距：x = 0,24,48,72,96（共 5）× y = 0,24,48（共 3，48+2 恰贴下边界）
        let dots = grid_dots(100.0, 50.0, 24.0);
        assert_eq!(dots.len(), 5 * 3, "{dots:?}");
        assert!(dots.contains(&(0.0, 0.0)), "起点必须落点");
        for (x, y) in &dots {
            assert!(*x + GRID_DOT_PX <= 100.0 && *y + GRID_DOT_PX <= 50.0, "点越出内容区: {x},{y}");
        }
    }

    /// 关闭态与异常参数不得产生图元（`grid-size <= 0` 即未启用网格）。
    #[test]
    fn grid_dots_empty_when_disabled_or_degenerate() {
        assert!(grid_dots(500.0, 500.0, 0.0).is_empty());
        assert!(grid_dots(500.0, 500.0, -8.0).is_empty());
        assert!(grid_dots(0.0, 500.0, 24.0).is_empty());
        assert!(grid_dots(500.0, 1.0, 24.0).is_empty(), "高度装不下一个点则整层不画");
    }

    /// 亚像素间距保护：点数趋近无穷时直接舍弃（宁可不画网格，不可把渲染器打满）。
    #[test]
    fn grid_dots_guard_subpixel_step() {
        assert!(grid_dots(1000.0, 1000.0, 0.01).is_empty());
        // 合理间距下照常出点
        assert!(!grid_dots(1000.0, 1000.0, 24.0).is_empty());
    }
}

#[cfg(test)]
mod scroll_animator_tests {
    use super::*;

    /// 程序化跳转：渐进开时转入 Follow 追及且**不携带惯性初速**（不会滑过目标）。
    #[test]
    fn jump_to_enters_follow_without_fling_velocity() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow), "渐进开 → 交由逐帧 step");
        assert!(a.is_active());
        assert_eq!(a.target, 60.0);
        // 目标不会因残留速度被推过上限
        for _ in 0..400 {
            a.step(0.0, 100.0, true, true);
        }
        assert_eq!(a.target, 60.0, "清速后惯性不得推靶");
    }

    /// 连发同一位置：追及未完成时为空操作，**不得把未落位的 offset 硬贴到目标上**。
    #[test]
    fn jump_to_repeated_target_is_noop_while_following() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow));
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0 + SCROLL_SETTLE_EPS - 0.1, true), ScrollJump::Noop), "重复定位到同一目标");
        assert!(a.is_active(), "追及未完成，动画应保持");
        assert_eq!(a.target, 60.0, "空操作不得改写已在跑的动画目标");
    }

    /// 跳回当前 offset：即使旧追及仍在跑也应就地收敛（语义为「停在这里」而非继续追旧目标）。
    #[test]
    fn jump_to_current_offset_settles_running_follow() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, true), ScrollJump::Follow));
        assert!(matches!(a.jump_to(10.0, 100.0, 10.0, true), ScrollJump::Settle));
        assert!(!a.is_active());
        assert_eq!(a.target, 10.0);
    }

    /// 渐进关→立即落位；目标越界钳进 [0,max]；已在目标上也不启动动画。
    #[test]
    fn jump_to_snaps_when_easing_off_and_clamps_target() {
        let mut a = ScrollAnimator::new();
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, false), ScrollJump::Settle));
        assert_eq!(a.target, 60.0);
        assert!(!a.is_active());
        assert!(matches!(a.jump_to(0.0, 100.0, 60.0, false), ScrollJump::Settle), "已在目标上仍走贴位分支");
        assert!(matches!(a.jump_to(60.0, 100.0, 99999.0, true), ScrollJump::Follow), "越界钳到 max 后因差值够大而转入 Follow");
        assert_eq!(a.target, 100.0);
        assert!(a.is_active());
    }

    /// 内容刚过一屏时滑块不得撑满轨道：标准比例 `视口/内容 × 轨道` 此时逼近 1，
    /// usable（轨道-滑块）缩到几十像素，1:1 拖拽挪一点就冲顶/到底——即"拖不动"。
    /// 钉住封顶到 1/4，且绘制几何、拖拽映射、点击跳页共用同一 `scrollbar_geometry`。
    #[test]
    fn thumb_capped_when_content_barely_overflows() {
        let mut s = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        s.viewport_width = 300.0;
        let content_h = s.height; // 200
        let track_h = content_h - 4.0; // 196
        // 内容只比视口多 20px：原比例 200/220×196≈178（占轨道 91%），封顶后 49
        s.content_total_height.set(content_h + 20.0);
        let (_x, _thumb_y, thumb_h, th) = s.scrollbar_geometry().expect("溢出应画条");
        assert_eq!(th, track_h);
        assert!((thumb_h - track_h * SCROLLBAR_THUMB_MAX_RATIO).abs() < 0.01,
            "刚过一屏封顶到轨道 1/4，实际 {thumb_h}");
        assert!(track_h - thumb_h >= track_h * 0.7, "可拖行程须充足");

        // 内容远超一屏：原比例低于上限，不被封顶截断
        s.content_total_height.set(content_h * 20.0);
        let (_, _, long_thumb, _) = s.scrollbar_geometry().unwrap();
        let proportional = (content_h / (content_h * 20.0) * track_h).max(20.0);
        assert!((long_thumb - proportional).abs() < 0.01, "长内容保留原比例，实际 {long_thumb}");

        // 拖拽映射用同一几何：滑块行程末端正好落在 max_scroll
        s.content_total_height.set(content_h + 20.0);
        let (_, thumb_y, th_h, _) = s.scrollbar_geometry().unwrap();
        let track_y = s.y + 2.0;
        let usable = track_h - th_h;
        s.is_thumb_dragging = true;
        s.thumb_drag_grab_offset = 0.0;
        s.handle_thumb_drag(track_y + usable); // 拖到行程底
        assert!((s.scroll_offset - 20.0).abs() < 0.01, "拖到底=max_scroll(20)，实际 {}", s.scroll_offset);
        // 封顶后 thumb 仍在轨道内、起点与几何一致
        assert!(thumb_y >= track_y && thumb_y + th_h <= track_y + track_h + 0.01);
    }
}

/// **滚动容器内 VLayout 的 padding-* / space / hidden 口径**：与主布局引擎、行模板同一套规则
/// （`layout_util` 单一实现）。
///
/// 回归点：`collect_all_widgets` 的 VLayout 分支曾手写一份累加逻辑——`padding-left/top/...`
/// 被整体忽略、gap 按含 hidden 的子件数算。表现为同一份 .ui 声明在顶层容器里生效、在滚动
/// 容器内静默失效，且隐藏项会在兄弟之间留出一个空 gap。
#[cfg(test)]
mod vlayout_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn label(id: u64, height: f32) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("height".to_string(), px(height));
        c
    }

    #[test]
    fn padding_space_and_hidden_use_the_shared_rules() {
        // 300x200 内容区：VLayout padding 8/12/4/6 + space 10，中间夹一个 hidden 子件。
        let mut hidden = label(8102, 50.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut root = Component::new("VLayout".to_string());
        root.id = 8100;
        root.attributes.insert("space".to_string(), px(10.0));
        root.attributes.insert("padding-left".to_string(), px(8.0));
        root.attributes.insert("padding-top".to_string(), px(12.0));
        root.attributes.insert("padding-right".to_string(), px(4.0));
        root.attributes.insert("padding-bottom".to_string(), px(6.0));
        root.children.push(label(8101, 40.0));
        root.children.push(hidden);
        root.children.push(label(8103, 30.0));

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));

        let first = sv.find_widget_by_id(8101).expect("首个可见 Label 应已建件");
        let (fx, fy) = first.lock().unwrap().get_position();
        let (fw, _fh) = first.lock().unwrap().get_size();
        assert_eq!((fx, fy), (8.0, 12.0), "内容盒起点 = padding-left / padding-top");
        // 本例内容未溢出、无垂直滚动条：内容区铺满 300px，不预留滚动条列：300 - 8 - 4 = 288
        assert_eq!(fw, 300.0 - 8.0 - 4.0, "无滚动条时内容盒宽 = 全宽 - padding-left - padding-right");

        let third = sv.find_widget_by_id(8103).expect("第三个 Label 应已建件");
        let (_, ty) = third.lock().unwrap().get_position();
        assert_eq!(ty, 62.0, "12 + 40 + space(10)：hidden 兄弟既不占位也不占 gap");
        assert!(sv.find_widget_by_id(8102).is_none(), "hidden 子件不应建件");
    }

    /// 仅当垂直滚动条实际可见时才让出右侧 SCROLLBAR_W 独占列；
    /// 无滚动条时内容顶格铺满整个视口宽度，且内容增减切换时两态可来回翻转。
    #[test]
    fn scrollbar_column_reserved_only_when_vertical_scrollbar_visible() {
        fn make_template(rows: usize) -> Component {
            let mut root = Component::new("VLayout".to_string());
            root.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
            root.attributes.insert("height".to_string(), AttrValue::String("wrap_content".to_string()));
            root.attributes.insert("space".to_string(), px(0.0));
            for i in 0..rows {
                let mut c = Component::new("Label".to_string());
                c.attributes.insert("height".to_string(), px(30.0));
                c.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
                c.attributes.insert("text".to_string(), AttrValue::String(format!("row{}", i)));
                root.children.push(c);
            }
            root
        }
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 100.0);
        // 2 行 × 30px = 60px < 100px：无滚动条，铺满 300px
        sv.set_content_template(Some(make_template(2)));
        sv.prepare_layout();
        assert!(!sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0);
        assert_eq!(sv.content_total_height.get(), 60.0);

        // 10 行 × 30px = 300px > 100px：出现垂直滚动条，让出 10px 独占列
        sv.set_content_template(Some(make_template(10)));
        sv.prepare_layout();
        assert!(sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0 - SCROLLBAR_W);
        assert_eq!(sv.content_total_height.get(), 300.0);

        // 缩回 2 行：滚动条消失，恢复顶格铺满
        sv.set_content_template(Some(make_template(2)));
        sv.prepare_layout();
        assert!(!sv.scrollbar_column_reserved.get());
        assert_eq!(sv.inner_width(), 300.0);
    }

    ///  金标·ScrollView：内容模板里的容器级 `gravity` 简写必须生效——竖排里窄子件
    /// 按水平居中落位、横排里矮子件按垂直居中落位。同一份声明写在顶层 VLayout 上由主引擎
    /// `locate.rs` 一直生效，写进滚动容器内却静默无效（子件恒贴内容框左上角）。
    /// 末条为零回归断言：两处都不声明 ⇒ 贴左/贴顶，逐像素等于改造前。
    #[test]
    fn content_template_gravity_shifts_child_cross_axis() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let mut narrow = Component::new("Label".to_string());
        narrow.attributes.insert("width".to_string(), px(100.0));
        narrow.attributes.insert("height".to_string(), px(30.0));

        let mut column = Component::new("VLayout".to_string());
        column.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        column.children.push(narrow.clone());
        let pos = sv.calc_vlayout_child_positions(&column, 0.0, 0.0, 300.0, 200.0);
        assert_eq!(pos[0].0, 100.0, "VLayout gravity: center ⇒ x = (300-100)/2");

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(narrow.clone());
        let pos = sv.calc_hlayout_child_positions(&row, 0.0, 0.0, 300.0, 40.0);
        assert_eq!(pos[0].1, 5.0, "HLayout gravity: center ⇒ y = (40-30)/2");

        let mut bare = Component::new("VLayout".to_string());
        bare.children.push(narrow);
        assert_eq!(sv.calc_vlayout_child_positions(&bare, 0.0, 0.0, 300.0, 200.0)[0].0, 0.0);
    }
}

/// **`padding` 的写法在滚动容器内必须与顶层容器得出同一份 `(l,t,r,b)`**。
///
/// 回归点（业务侧实机取证，`settings.ui` 连改三版零变化）：本容器曾保留第二份私有 padding 读法，
/// 只认单个数字 ⇒ `padding: 24px 12px 12px 12px`（四值简写）与四边 `padding-*` 声明在 ScrollView 内
/// 被**静默丢成 0**（无报错、无告警），而同样的声明放在顶层容器由 `locate::get_padding` 解析却生效。
/// 同一属性两套答案，是本页最难查的一类问题：改数值看不出任何差别。
///
/// 本组用例把「两套答案合一」钉死在两个层面：① 读值层面（九种写法逐档对拍主引擎出口）；
/// ② 落位层面（HLayout / GridLayout 真的按四值内缩）。其中「未声明 ⇒ 恒 (0,0,0,0)」与
/// 「单值数字档 ⇒ 四边等值」两档是**改造前就正确**的部分，保留断言即零回归护栏。
#[cfg(test)]
mod container_padding_parity_tests {
    use super::*;
    use huiyu_gui_ui::tree::locate::get_padding;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 多值简写（tokenizer 把连续值折成 `AttrValue::Values`，见 `tokenizer::multi_value_two_terms`）。
    fn vs(vals: &[f32]) -> AttrValue {
        AttrValue::Values(vals.iter().copied().map(px).collect())
    }

    fn box_with(tag: &str, attrs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new(tag.to_string());
        for (k, v) in attrs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    /// ① 读值对拍：九种写法下，容器私有出口与主引擎 `locate::get_padding` 必须逐档相等。
    #[test]
    fn every_padding_spelling_resolves_identically_to_main_engine() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        type PaddingCase<'a> = (&'a str, Component, (f32, f32, f32, f32));
        let cases: Vec<PaddingCase<'_>> = vec![
            // 未声明：恒零（改造前后一致，零回归锚点）
            ("bare", box_with("HLayout", &[]), (0.0, 0.0, 0.0, 0.0)),
            // 单值数字：四边等值（改造前后唯一读得通的写法）
            ("single", box_with("HLayout", &[("padding", px(12.0))]), (12.0, 12.0, 12.0, 12.0)),
            // 二值：[垂直, 水平]
            ("two", box_with("HLayout", &[("padding", vs(&[10.0, 20.0]))]), (20.0, 10.0, 20.0, 10.0)),
            // 三值：[上, 左右, 下]
            ("three", box_with("HLayout", &[("padding", vs(&[10.0, 20.0, 30.0]))]), (20.0, 10.0, 20.0, 30.0)),
            // 四值：[上, 右, 下, 左]——业务原话里「静默失效」的那一档
            ("four", box_with("HLayout", &[("padding", vs(&[24.0, 12.0, 12.0, 12.0]))]), (12.0, 24.0, 12.0, 12.0)),
            // 单边：只有左
            ("side-left", box_with("HLayout", &[("padding-left", px(30.0))]), (30.0, 0.0, 0.0, 0.0)),
            // 四边各写一遍——业务原话里同样「静默失效」的第二档
            (
                "sides",
                box_with("HLayout", &[
                    ("padding-left", px(8.0)), ("padding-top", px(12.0)),
                    ("padding-right", px(4.0)), ("padding-bottom", px(6.0)),
                ]),
                (8.0, 12.0, 4.0, 6.0),
            ),
            // 下划线变体：`widget_factory` 的属性传播名单明确带着它们
            ("underscore", box_with("HLayout", &[("padding_left", px(9.0))]), (9.0, 0.0, 0.0, 0.0)),
            // 双边同写 ⇒ 单边优先于简写（主引擎既有口径）
            (
                "sides-beat-shorthand",
                box_with("HLayout", &[("padding", vs(&[40.0, 5.0])), ("padding-left", px(1.0))]),
                (1.0, 0.0, 0.0, 0.0),
            ),
        ];
        for (name, c, want) in cases {
            let got = sv.get_container_padding(&c);
            assert_eq!(got, want, "写法「{name}」容器读值应为 {want:?}，实得 {got:?}");
            assert_eq!(
                got,
                get_padding(&c),
                "写法「{name}」在滚动容器内与顶层主引擎必须得出同一份四值（顶层={:?}）",
                get_padding(&c)
            );
        }
    }

    /// ② HLayout 落位：四值简写的左右档真的把子件推进内容盒，上下档按设计不参与横排落位
    /// （横向流只消费 `padding-left/right`，纵向留白由交叉轴对齐/容器高度决定——
    /// 现象 3 的「上下 padding 不生效」属此**既有设计语义**，不是本批修的缺陷）。
    #[test]
    fn hlayout_in_scrollview_consumes_multi_value_padding() {
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let child = box_with("Label", &[("width", px(60.0)), ("height", px(20.0))]);

        // padding: 40px 10px 20px 30px ⇒ top 40 / right 10 / bottom 20 / left 30
        let row = box_with("HLayout", &[("padding", vs(&[40.0, 10.0, 20.0, 30.0]))]);
        let mut with_pad = row.clone();
        with_pad.children.push(child.clone());
        let pos = sv.calc_hlayout_child_positions(&with_pad, 0.0, 0.0, 300.0, 120.0);
        assert_eq!(pos[0].0, 30.0, "子件 x = 容器 x + padding 的左档");
        assert_eq!(pos[0].1, 0.0, "横向流按设计不吃上下档 ⇒ y 仍贴行顶");

        // 非对称声明不得再被拉成左右等宽：可用宽 = 300 - 30 - 10 = 260
        let mut mp = row.clone();
        let mut fill = box_with("Label", &[("width", AttrValue::MatchParent), ("height", px(20.0))]);
        fill.id = 1;
        mp.children.push(fill);
        let pos = sv.calc_hlayout_child_positions(&mp, 0.0, 0.0, 300.0, 120.0);
        assert_eq!(pos[0].0, 30.0);
        assert_eq!(pos[0].2, 260.0, "match_parent 子件宽 = 内容盒宽（已扣非对称左右内边距）");

        // 零回归锚点：单值 12 与四边等值声明同解
        let single = box_with("HLayout", &[("padding", px(12.0))]);
        let mut one = single.clone();
        one.children.push(child);
        assert_eq!(sv.calc_hlayout_child_positions(&one, 0.0, 0.0, 300.0, 120.0)[0].0, 12.0);
    }

    /// ③ GridLayout 落位：单值时代「两侧对称 + 上下同值」的硬假设一并取消，
    /// 二值简写即可分别控制横向与纵向留白。
    #[test]
    fn grid_in_scrollview_consumes_multi_value_padding() {
        let sv = ScrollView::new(0.0, 0.0, 240.0, 100.0);
        let cell = || box_with("Label", &[("width", px(40.0)), ("height", px(20.0))]);

        // padding: 10px 20px ⇒ 上下 10 / 左右 20；两格同处首行（columns=2 ⇒ rows=1）
        // 可用宽 = 240-40=200 ⇒ 单元宽 100；可用高 = 100-20=80 ⇒ 单元高 80（上下档都参与）
        let mut grid = box_with("GridLayout", &[("columns", px(2.0)), ("padding", vs(&[10.0, 20.0]))]);
        grid.children.push(cell());
        grid.children.push(cell());
        let pos = sv.calc_grid_child_positions(&grid, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1, pos[0].2, pos[0].3), (20.0, 10.0, 100.0, 80.0));
        assert_eq!((pos[1].0, pos[1].1), (120.0, 10.0), "第二格横向顺延一格，纵向仍压在首行");

        // 四值非对称：[上 24, 右 12, 下 12, 左 30] ⇒ 起点 (30, 24)，可用宽 240-42=198
        let mut asym = box_with("GridLayout", &[
            ("columns", px(2.0)),
            ("padding", vs(&[24.0, 12.0, 12.0, 30.0])),
        ]);
        asym.children.push(cell());
        let pos = sv.calc_grid_child_positions(&asym, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1), (30.0, 24.0));
        assert_eq!(pos[0].2, (240.0 - 30.0 - 12.0) / 2.0);

        // 零回归锚点：单值 10 与改造前 (width-2*10, height-2*10) 逐位同解
        let mut single = box_with("GridLayout", &[("columns", px(2.0)), ("padding", px(10.0))]);
        single.children.push(cell());
        let pos = sv.calc_grid_child_positions(&single, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1, pos[0].2, pos[0].3), (10.0, 10.0, 110.0, 80.0));
    }

    /// 主布局 `locate::calculate_grid_layout` 支持负 margin 微位移（启动中心卡片悬浮上浮 2px），
    /// ScrollView 自绘网格必须与它同源，否则 `margin-top: -2` 在滚动内容里被静默吃掉。
    #[test]
    fn grid_in_scrollview_applies_negative_margin_shift() {
        let sv = ScrollView::new(0.0, 0.0, 240.0, 100.0);
        let mut grid = box_with("GridLayout", &[("columns", px(2.0))]);
        let hovered = box_with("FrameLayout", &[
            ("margin-top", px(-2.0)),
            ("margin-left", px(-3.0)),
        ]);
        let normal = box_with("FrameLayout", &[]);
        grid.children.push(hovered);
        grid.children.push(normal);
        let pos = sv.calc_grid_child_positions(&grid, 0.0, 0.0, 240.0, 100.0);
        assert_eq!((pos[0].0, pos[0].1), (-3.0, -2.0), "负 margin 直接平移整棵子树");
        assert_eq!((pos[1].0, pos[1].1), (120.0, 0.0), "相邻格落位不受影响");
    }
}

/// **容器内的 `wrap_content` 必须与主布局引擎同源**：自绘容器不复用 `locate()`，历史上
/// 把 `width: wrap_content` 当成「没写宽度」落到魔法缺省 80×40。
///
/// 回归点（实机取证）：All Components 页右栏就是 ScrollView，内联文字 Switch 的胶囊因此
/// 被压成 80×40 —— 「完整展示多个内容」被误当溢出截断、下一个兄弟件叠在胶囊上。
#[cfg(test)]
mod wrap_content_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    #[test]
    fn inline_switch_wrap_content_fits_text_and_siblings_dodge_it() {
        let mut sw = Component::new("Switch".to_string());
        sw.id = 8301;
        sw.attributes.insert("inline-text".to_string(), AttrValue::Bool(true));
        sw.attributes.insert("active-text".to_string(), AttrValue::String("完整展示多个内容".to_string()));
        sw.attributes.insert("inactive-text".to_string(), AttrValue::String("否".to_string()));
        sw.attributes.insert("width".to_string(), AttrValue::WrapContent);
        sw.attributes.insert("height".to_string(), AttrValue::WrapContent);

        let mut sib = Component::new("Label".to_string());
        sib.id = 8302;
        sib.attributes.insert("text".to_string(), AttrValue::String("后".to_string()));
        sib.attributes.insert("width".to_string(), px(40.0));
        sib.attributes.insert("height".to_string(), px(20.0));

        let mut row = Component::new("HLayout".to_string());
        row.id = 8300;
        row.attributes.insert("space".to_string(), px(24.0));
        row.children.push(sw);
        row.children.push(sib);

        let mut sv = ScrollView::new(0.0, 0.0, 600.0, 200.0);
        sv.set_content_template(Some(row));

        let switch = sv.find_widget_by_id(8301).expect("行内 Switch 应已建件");
        let (sx, _sy) = switch.lock().unwrap().get_position();
        let (sw_w, sw_h) = switch.lock().unwrap().get_size();
        assert!(sw_w > 150.0, "wrap_content 胶囊应按文字撑开，实得 {sw_w}");
        assert!((sw_h - 22.0).abs() < 0.5, "盒高应取胶囊高 14+8，实得 {sw_h}");

        let label = sv.find_widget_by_id(8302).expect("兄弟 Label 应已建件");
        let (lx, _ly) = label.lock().unwrap().get_position();
        assert!(lx >= sx + sw_w - 0.5, "兄弟件必须排在胶囊右缘之后，否则两个胶囊叠在一起: lx={lx} right={}", sx + sw_w);
    }
}

/// **叠放族（FrameLayout / StackLayout）在滚动容器内必须展开子件**。
///
/// 回归点（桌面腿实测）：本容器的 `collect_all_widgets` 与 `collect_layout_positions`
/// 各持一份容器 tag 白名单，只认 V/H/Box/Grid/Badge/Form/PathLayout——叠放族一路掉到末尾的叶子
/// 分支，于是**只建容器自身**（背景/虚线边框照画）、页子件一个都不建，`stack_layout` 页表现为
/// 「两个空框、里面全黑」。主注册表路径（`widget_factory::build_widgets_recursive`）有泛型递归臂、
/// 一直是对的，所以无头单测全绿而真机整页不渲染：缺陷只在自绘宿主里复现。
/// 折叠语义（`fold_stack_layouts` 把 `current` 折成非当前页 `hidden`）本身没问题，本用例直接
/// 以折叠后的声明树取证。
#[cfg(test)]
mod stack_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 一页：200×56，可按 `hidden` 标记为「非当前页」（等价于构建期 fold 的产物）。
    fn page(id: u64, hidden: bool) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("width".to_string(), px(200.0));
        c.attributes.insert("height".to_string(), px(56.0));
        if hidden {
            c.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        }
        c
    }

    /// 容器 320×120 内的当前页按自身 `h-align/v-align` 居中落位、非当前页不建件、容器自身照建。
    ///
    /// 对齐刻意写在**页**上而不是容器上：容器自身的 `h-align` 会同时参与父层交叉轴回落
    /// （子件显式 > 容器显式 > 缺省），让容器在自己父级 VLayout 里也居中，绝对坐标要再叠一层
    /// 位移——容器级声明的落位由 `layout_util::tests::stack_child_positions_…` 单独面测。
    #[test]
    fn stack_layout_builds_only_visible_page_centered_in_content_box() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8500;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        // 叠放容器须有可见外观才会建 widget：与 V/H 容器同一 `container_has_visual` 闸口。
        // 无背景无边框时不建件也不丢像素（改造前建出的那个空 Layout 本就什么都不画）。
        stack.attributes.insert("background-color".to_string(), AttrValue::String("#EEEEEE".to_string()));
        stack.children.push(page(8501, true));
        let mut current = page(8502, false);
        current.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        current.attributes.insert("v-align".to_string(), AttrValue::String("center".to_string()));
        stack.children.push(current);
        stack.children.push(page(8503, true));

        let mut column = Component::new("VLayout".to_string());
        column.id = 8510;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(column));

        assert!(sv.find_widget_by_id(8500).is_some(), "有外观的叠放容器自身应建件（背景/边框不倒退）");
        let current = sv.find_widget_by_id(8502).expect("当前页必须建件");
        let (cx, cy) = current.lock().unwrap().get_position();
        let (cw, ch) = current.lock().unwrap().get_size();
        assert_eq!((cw, ch), (200.0, 56.0), "页尺寸取自身声明值");
        assert_eq!((cx, cy), (60.0, 32.0), "200×56 置于 320×120 内容盒居中 ⇒ x=(320-200)/2, y=(120-56)/2");
        assert!(sv.find_widget_by_id(8501).is_none(), "非当前页不得建件（懒渲染）");
        assert!(sv.find_widget_by_id(8503).is_none(), "非当前页不得建件（懒渲染）");
    }

    /// 绘制与命中必须同源：`collect_layout_positions` 采集到的页矩形要与实际建出的 widget 逐位一致。
    /// 改造前这里只有容器那一条 ⇒ 页既看不见也点不动（叠放页里按钮「消失且无热区」）。
    /// 同时钉住缺省档零回归：容器与页都不写 `v-align` ⇒ 页贴内容盒顶。
    #[test]
    fn stack_page_hit_rect_matches_painted_widget_rect() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8520;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        let mut current = page(8521, false);
        current.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        stack.children.push(current);

        // 叠放容器刻意不放在根模板位：ScrollView 把根模板按内容区宽度落位、不看自身声明宽，
        // 直接拿容器当模板会让断言量到 390 而非声明的 320（那是与本缺陷无关的既有口径）。
        let mut column = Component::new("VLayout".to_string());
        column.id = 8529;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        let root = column.clone();
        sv.set_content_template(Some(column));

        let painted = sv
            .calc_layout_positions(&root)
            .into_iter()
            .find(|(_, _, _, _, id)| *id == 8521)
            .expect("当前页必须进入绘制/命中采集");
        let widget = sv.find_widget_by_id(8521).expect("当前页应已建件");
        let (wx, wy) = widget.lock().unwrap().get_position();
        let (ww, wh) = widget.lock().unwrap().get_size();
        assert_eq!((painted.0, painted.1, painted.2, painted.3), (wx, wy, ww, wh), "绘制矩形与命中矩形必须同源");
        // 未写 v-align ⇒ 贴内容盒顶（缺省档零回归）；水平按页自身 center 居中。
        assert_eq!((wx, wy), (60.0, 0.0), "只声明 h-align 时垂直仍贴顶");
    }

    /// `match_parent` 的页必须铺满内容盒（而非落到某个魔法缺省），子件自身 `padding` 要收缩内容盒。
    #[test]
    fn stack_child_match_parent_fills_padded_content_box() {
        let mut stack = Component::new("StackLayout".to_string());
        stack.id = 8530;
        stack.attributes.insert("width".to_string(), px(320.0));
        stack.attributes.insert("height".to_string(), px(120.0));
        stack.attributes.insert("padding".to_string(), px(10.0));
        let mut fill = Component::new("Label".to_string());
        fill.id = 8531;
        fill.attributes.insert("width".to_string(), AttrValue::MatchParent);
        fill.attributes.insert("height".to_string(), AttrValue::MatchParent);
        stack.children.push(fill);

        let mut column = Component::new("VLayout".to_string());
        column.id = 8539;
        column.children.push(stack);

        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(column));
        let w = sv.find_widget_by_id(8531).expect("match_parent 页应已建件");
        let (x, y) = w.lock().unwrap().get_position();
        let (cw, ch) = w.lock().unwrap().get_size();
        assert_eq!((x, y), (10.0, 10.0), "起点由 padding 收缩");
        assert_eq!((cw, ch), (300.0, 100.0), "match_parent 铺满 padding 后的内容盒");
    }
}

/// **M106·X1 · 宿主内层增量的落地入口**（[`ScrollView::sync_content_children_incremental`]）。
///
/// 钉的是宿主自己那一半：行件不进主注册表，所以上层（`build_widgets_incremental_for_view_sync`）
/// 只能把「新内容子树 + 旧实例复用表」递进来；本模块证明这份递接三件事都成立——
/// **survivor 实例不换人**（否则交互态归零）、**烘值能落到旧件上**（否则画面停在旧文案，
/// Roadmap 判据 3 当场红）、**安不安全落地有明确信号**（锁不上必须整次作废、交调用方回落）。
/// 与闸门/接线那一半的端到端等价由 `widget_factory.rs` 的 `repeater_incremental_tests` 钉。
#[cfg(test)]
mod inner_incremental_tests {
    use super::*;
    use crate::component::widget::widget_trait::baked_attrs_of;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const COL: u64 = 9100;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 一行：`Label { id text width height }`。
    fn row(id: u64, text: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c.attributes.insert("width".to_string(), px(300.0));
        c.attributes.insert("height".to_string(), px(40.0));
        c
    }

    /// 内容列（根 VLayout）：`(id, 文案)` 逐行展开。
    fn column(rows: &[(u64, &str)]) -> Component {
        let mut col = Component::new("VLayout".to_string());
        col.id = COL;
        col.attributes.insert("width".to_string(), px(300.0));
        col.attributes.insert("space".to_string(), px(6.0));
        // 容器有可见外观才会建件（`container_has_visual` 闸口），与主递归同口径。
        col.attributes.insert("background-color".to_string(), AttrValue::String("#ffffff".to_string()));
        for (id, text) in rows {
            col.children.push(row(*id, text));
        }
        col
    }

    /// 把当前内层账拉成复用表：旧实例 + **从上一轮那棵树现算的烘值指纹**（调用侧的口径即如此）。
    fn reuse_table(sv: &ScrollView, old: &Component) -> InnerReuseTable {
        let mut out = InnerReuseTable::new();
        for (id, ptr) in sv.inner_widget_entries() {
            let mut stack = vec![old];
            let mut node = None;
            while let Some(cur) = stack.pop() {
                if cur.id == id {
                    node = Some(cur);
                    break;
                }
                stack.extend(cur.children.iter());
            }
            // 旧树上查无此件 ⇒ 空指纹 ⇒ 按「可能变过」重推一轮，宁多推不漏推。
            let fp = node.map(baked_attrs_of).unwrap_or_default();
            out.insert(id, (ptr, fp));
        }
        out
    }

    fn text_of(sv: &ScrollView, id: u64) -> String {
        use crate::component::widget::label::Label;
        let w = sv.find_widget_by_id(id).expect("该行应已建件");
        let g = w.lock().unwrap();
        g.as_any().downcast_ref::<Label>().expect("行件应为 Label").get_text().to_string()
    }

    /// 主靶：尾增一行 ⇒ 前两行实例**不换人**且改了文案的那行真的推到了活件上。
    ///
    /// 这两件事在全量档里是分不开的（重造顺带把新值烘进去），拆成增量后一旦复用臂不推烘值，
    /// 画面就停在旧文案——正是 Roadmap 判据 4 要防的那类静默错画。
    #[test]
    fn sync_reuses_survivor_instances_and_still_pushes_the_new_text() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        let before: InnerReuseTable = sv
            .inner_widget_entries()
            .into_iter()
            .map(|(id, w)| (id, (w, Default::default())))
            .collect();
        assert_eq!(before.len(), 3, "夹具应有容器 + 两行（容器有底色 ⇒ 自身也建件）");

        let reuse = reuse_table(&sv, &old);
        let new = column(&[(COL + 1, "A2"), (COL + 2, "B"), (COL + 3, "C")]);
        assert!(sv.sync_content_children_incremental(new, reuse), "三个件都锁得上 ⇒ 本轮应安全落地");

        let live: std::collections::HashSet<u64> = sv.inner_widget_entries().into_iter().map(|(id, _)| id).collect();
        assert!(live.contains(&(COL + 3)), "新行没建出来 ⇒ 第 3 行不会上屏");
        for id in [COL, COL + 1, COL + 2] {
            let kept = sv.find_widget_by_id(id).expect("survivor 应在内层账里");
            assert!(
                Arc::ptr_eq(&kept, &before[&id].0),
                "survivor {id} 的实例被换掉了 ⇒ 交互态/图缓存归零，增量白做"
            );
        }
        assert_eq!(text_of(&sv, COL + 1), "A2", "复用臂没把新烘值推到旧件上 ⇒ 画面停在旧文案");
        assert_eq!(text_of(&sv, COL + 2), "B", "未改动的行须原样保留");
        // 行插入后旧行要跟着位移：复用臂只刷矩形、不重算布局，落位靠宿主自己的内层布局腿重解。
        let (_, y1) = sv.find_widget_by_id(COL + 1).unwrap().lock().unwrap().get_position();
        let (_, y2) = sv.find_widget_by_id(COL + 2).unwrap().lock().unwrap().get_position();
        assert!(y2 > y1 + 40.0, "两行必须纵向错开，实得 y1={y1} y2={y2}");
    }

    /// 尾删一行 ⇒ 该 id 从内层三张账上一起消失（只从 map 里摘不算数，命中检测走的是交互子集）。
    #[test]
    fn sync_drops_removed_rows_from_every_inner_ledger() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B"), (COL + 3, "C")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        assert_eq!(sv.inner_widget_entries().len(), 4, "夹具应有容器 + 三行");

        let reuse = reuse_table(&sv, &old);
        let new = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        assert!(sv.sync_content_children_incremental(new, reuse));

        let live: std::collections::HashSet<u64> = sv.inner_widget_entries().into_iter().map(|(id, _)| id).collect();
        assert!(!live.contains(&(COL + 3)), "被摘除的行还留在 id 索引表里");
        assert!(!sv.cached_widgets.borrow().iter().any(|c| c.template_id == COL + 3), "绘制集合里还有那一行");
        assert!(
            !sv.interactive_widgets.borrow().iter().any(|c| c.template_id == COL + 3),
            "命中集合里还有那一行 ⇒ 点得到已经不存在的位置"
        );
    }

    /// 护栏：任一复用件被**别的线程**占着 ⇒ 整次作废返 `false`（调用方据此回落整树重建），
    /// 且不能把新烘值已经推到旧件上（否则回落那一帧之前是个半增量态）。
    /// ⚠ 占锁必须放在线程上：宿主下游几条腿用的是阻塞 `lock()`，同线程自持 guard 再进 `sync`
    /// 会当场把自己 park 住——而那正是入口那道试锁预检要挡掉的场景（预检存在的意义就在本例）。
    #[test]
    fn sync_abandons_the_round_when_a_reused_widget_is_locked() {
        let old = column(&[(COL + 1, "A"), (COL + 2, "B")]);
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 300.0);
        sv.set_content_template(Some(old.clone()));
        let reuse = reuse_table(&sv, &old);

        let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
        let (free_tx, free_rx) = std::sync::mpsc::channel::<()>();
        let blocked = sv.find_widget_by_id(COL + 1).expect("行件应在");
        let holder = std::thread::spawn(move || {
            let guard = blocked.lock().unwrap();
            let _ = held_tx.send(());
            let _ = free_rx.recv();
            drop(guard);
        });
        held_rx.recv().expect("背景线程应已占住行件");

        let outcome = sv.sync_content_children_incremental(column(&[(COL + 1, "A2"), (COL + 2, "B")]), reuse);
        assert!(!outcome, "有复用件锁不上时必须返 false，而不是画出一幅半增量的画面");
        assert!(sv.inner_reuse.borrow().is_none(), "复用表没收回 ⇒ 下一轮常规渲染会拿旧账去认件");

        let _ = free_tx.send(());
        holder.join().expect("背景线程应能正常收尾");
        assert_eq!(text_of(&sv, COL + 1), "A", "作废那一趟不能已经把新文案推到旧件上");
        // 回落那条路会连宿主一起重造，故此处只需证明失败不残留：再走一次全量模板 setter 即恢复。
        sv.set_content_template(Some(column(&[(COL + 1, "A2"), (COL + 2, "B")])));
        assert_eq!(text_of(&sv, COL + 1), "A2", "回落（整树重建）那条路必须照常对");
    }
}

/// **ScrollView 内 Select 点击后的主体重绘**：展开/收起/选项都会改变主体外观
/// （可搜索时变搜索框、箭头翻转、选中项文本），而下拉只是盖在上面的 Overlay。
///
/// 回归点：本容器早退前漏了 `mark_child_dirty`，增量帧只画 Overlay，主体停在上一帧
/// （实机表现为点开可搜索 Select 后仍显示旧选中项、箭头朝下，看不到搜索框）。
#[cfg(all(test, feature = "tiny-skia"))]
mod inner_select_click_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    fn sv_with_searchable_select() -> ScrollView {
        let mut select = Component::new("Select".to_string());
        select.id = 7001;
        select.attributes.insert("searchable".to_string(), AttrValue::Bool(true));
        for label in ["A", "B", "C"] {
            let mut opt = Component::new("Option".to_string());
            opt.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            select.children.push(opt);
        }
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(select));
        sv
    }

    /// 点主体：展开 + 冒泡注册下拉 Overlay + 标脏子组件（主体需重画为搜索框）。
    #[test]
    fn click_marks_inner_select_dirty_for_body_repaint() {
        let mut sv = sv_with_searchable_select();
        let inner = sv.find_widget_by_id(7001).expect("内容模板里的 Select 应已建件");
        let (cx, cy) = inner.lock().unwrap().get_position();

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        let dnd = std::collections::HashSet::new();
        let handled = sv.handle_content_click(cx + 8.0, cy + 8.0, &dnd, &mut render);

        assert!(handled.is_some(), "命中内部 Select 应被容器接管");
        assert!(
            inner.lock().unwrap().as_any().downcast_ref::<crate::component::widget::select::Select>().unwrap().is_expanded,
            "点击主体应展开下拉"
        );
        assert!(
            sv.dirty_children.borrow().iter().any(|c| std::sync::Arc::ptr_eq(c, &inner)),
            "展开后必须把内部 Select 标脏，否则增量帧只画 Overlay、主体不重绘"
        );
        assert!(
            matches!(sv.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]),
            "展开需冒泡注册下拉 Overlay"
        );
    }
}

/// **ScrollView 内 Calendar 的 @change 冒泡**：页内日历此前只吞下点击不派发任何事件（选中与
/// 清除都是哑的）。清除尤其需要一个不依赖选中值的显式通道：点 × 后
/// `get_selected_date()` 返回 None，沿用「有值才派发」口径就等于什么都没发。
#[cfg(all(test, feature = "tiny-skia"))]
mod inner_calendar_change_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const CAL_ID: u64 = 7401;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 内容 = 一个开启 clearable 的 2026 年 9 月日历
    fn sv_with_calendar() -> ScrollView {
        let mut cal = Component::new("Calendar".to_string());
        cal.id = CAL_ID;
        cal.attributes.insert("clearable".to_string(), AttrValue::Bool(true));
        cal.attributes.insert("year".to_string(), AttrValue::Number(2026.0, None));
        cal.attributes.insert("month".to_string(), AttrValue::Number(9.0, None));
        cal.attributes.insert("width".to_string(), px(320.0));
        cal.attributes.insert("height".to_string(), px(300.0));

        let mut sv = ScrollView::new(0.0, 0.0, 360.0, 320.0);
        sv.set_content_template(Some(cal));
        sv
    }

    /// 选中与清除都应以子件 id 冒泡 @change，清除那次携空串。
    #[test]
    fn inner_calendar_select_and_clear_both_bubble_change() {
        let mut sv = sv_with_calendar();
        let inner = sv.find_widget_by_id(CAL_ID).expect("内容模板里的 Calendar 应已建件");
        let (cx, cy) = inner.lock().unwrap().get_position();
        let (cw, _ch) = inner.lock().unwrap().get_size();

        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(360, 320);
        let dnd = std::collections::HashSet::new();

        // 第 3 行第 0 列单元格中心（2026-09 为该月内日期，一定能选中一个当月日）
        let cell_w = cw / 7.0;
        let cell_h = (300.0 - 28.0 - 22.0) / 6.0;
        let gx = cx + cell_w * 0.5;
        let gy = cy + 28.0 + 22.0 + cell_h * 3.5;
        assert!(
            sv.handle_content_click(gx, gy, &dnd, &mut render).is_some(),
            "命中内部 Calendar 应被容器接管"
        );
        let evs = sv.take_pending_events();
        let picked = evs
            .iter()
            .find(|e| e.event_type == crate::event::event::EventType::Change && e.widget_id == CAL_ID)
            .expect("页内 Calendar 选中应冒泡 @change");
        assert!(
            picked.value.as_ref().and_then(|v| v.as_str()).map(|s| !s.is_empty()) == Some(true),
            "选中那次应携日期值"
        );
        assert!(inner.lock().unwrap().as_any().downcast_ref::<crate::component::widget::calendar::Calendar>()
            .unwrap().get_selected_date().is_some(), "应已选中一个日期");

        // 头部 × 中心（与 Calendar::clear_rect 同源）
        let clear_x = cx + cw - cell_w - 4.0 - 8.0;
        let clear_y = cy + 14.0;
        assert!(
            sv.handle_content_click(clear_x, clear_y, &dnd, &mut render).is_some(),
            "命中 × 也应被容器接管"
        );
        let evs2 = sv.take_pending_events();
        let cleared = evs2
            .iter()
            .find(|e| e.event_type == crate::event::event::EventType::Change && e.widget_id == CAL_ID)
            .expect("清除应冒泡空值 @change");
        assert_eq!(cleared.value.as_ref().and_then(|v| v.as_str()), Some(""), "清除应携空串");
        assert!(
            inner.lock().unwrap().as_any().downcast_ref::<crate::component::widget::calendar::Calendar>()
                .unwrap().get_selected_date().is_none(),
            "清除后应不再处于选中态"
        );
    }
}

/// **ScrollView 内嵌 Dropdown**：面板行点击的 `@command` 冒泡（第四条派发腿），
/// 以及滚动时面板必须跟着收起（本轮新发现）。
///
/// X11 的病例：`collapse_inner_expanded_selects` 的 tag 白名单里有 Select / DatePicker /
/// ColorPicker / Cascader / TreeSelect / Tooltip / Pagination，**独独没有 Dropdown** ⇒
/// 滚动容器里的菜单面板在内容滚走后仍悬在屏幕原处（Overlay 锚的是屏幕坐标），且点已滚出的
/// 行照样派发 `@command`。其余六件的注释都写着「Overlay 定锚屏幕坐标，不随内容滚动」，
/// Dropdown 是同一条物理事实，不该漏。
#[cfg(all(test, feature = "tiny-skia"))]
mod inner_dropdown_tests {
    use super::*;
    use crate::component::widget::dropdown::Dropdown;
    use crate::event::event::EventType;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const DD_ID: u64 = 7601;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 内容 = 两项 Dropdown（`edit` / `copy`）+ 一根 600px 的空白件（把内容撑出可视区，
    /// 这样「滚动」这一步才有得滚）。
    fn sv_with_dropdown() -> ScrollView {
        let mut dd = Component::new("Dropdown".to_string());
        dd.id = DD_ID;
        dd.attributes.insert("label".to_string(), AttrValue::String("更多".to_string()));
        dd.attributes.insert("width".to_string(), px(120.0));
        dd.attributes.insert("height".to_string(), px(32.0));
        for (label, cmd) in [("编辑", "edit"), ("复制", "copy")] {
            let mut item = Component::new("DropdownItem".to_string());
            item.attributes.insert("label".to_string(), AttrValue::String(label.to_string()));
            item.attributes.insert("command".to_string(), AttrValue::String(cmd.to_string()));
            dd.children.push(item);
        }
        let mut spacer = Component::new("Label".to_string());
        spacer.id = DD_ID + 1;
        spacer.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        spacer.attributes.insert("width".to_string(), px(200.0));
        spacer.attributes.insert("height".to_string(), px(600.0));

        let mut col = Component::new("VLayout".to_string());
        col.id = DD_ID + 2;
        col.children.push(dd);
        col.children.push(spacer);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(col));
        sv
    }

    /// 展开内嵌 Dropdown 并吃掉本轮的冒泡产物（注册请求 + 展开那次的 `@visible-change`），
    /// 返回面板矩形。
    ///
    /// **必须把事件也取走**：本轮的 `@visible-change=true` 若留在 `pending_events` 里，
    /// 下一步的「没有迟到事件」断言就会假红（本轮取证时正是这样红过一次）。
    fn expand(sv: &mut ScrollView, inner: &WidgetPtr, render: &mut dyn Render) -> (f32, f32, f32, f32) {
        let (cx, cy) = inner.lock().unwrap().get_position();
        let dnd = std::collections::HashSet::new();
        assert!(
            sv.handle_content_click(cx + 8.0, cy + 8.0, &dnd, render).is_some(),
            "命中内部 Dropdown 应被容器接管"
        );
        assert!(dd_expanded(inner), "点触发器应展开面板");
        assert!(
            matches!(sv.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]),
            "展开须冒泡注册面板 Overlay"
        );
        let events = sv.take_pending_events();
        assert!(
            events.iter().any(|e| e.event_type == EventType::VisibleChange
                && e.widget_id == DD_ID
                && e.text() == "true"),
            "展开须以模板 id 冒泡 @visible-change=true，实得: {:?}",
            names(&events)
        );
        assert!(
            !events.iter().any(|e| e.event_type == EventType::Command),
            "点触发器不产出 command，实得: {:?}",
            names(&events)
        );
        let guard = inner.lock().unwrap();
        guard.as_any().downcast_ref::<Dropdown>().unwrap().panel_rect()
    }

    /// 现读内嵌 Dropdown 的展开态（断言不留锁，避免与后续 `handle_content_click` 抢锁）
    fn dd_expanded(p: &WidgetPtr) -> bool {
        let g = p.lock().unwrap();
        g.as_any().downcast_ref::<Dropdown>().expect("内容件应是 Dropdown").is_expanded
    }

    /// X6（路由定性）：内嵌件的**面板行**不由容器接手。`handle_content_click` 的内层命中门是
    /// **子件自身矩形**（= 触发器），面板矩形落在其外 ⇒ 转发臂里那段 `take_pending_command()`
    /// 实测不可达，只是防代码漂移的防御臂；面板行的真正通道是注册表 Overlay 命中臂
    /// （`resolve_overlay_source(模板 id)`），端到端判据见
    /// `widget_trait.rs::dropdown_m43_tests::inner_dropdown_in_scrollview_dispatches_command_with_the_template_id`。
    ///
    /// 本用例钉住的是「**不双发**」：容器若也把面板行认下来，同一次选择会既经 Overlay 臂又经
    /// 本臂各派一条 `@command`（业务侧一次点击跑两遍），还会把面板多点收起一次。
    #[test]
    fn panel_row_is_not_claimed_by_the_container() {
        let mut sv = sv_with_dropdown();
        let inner = sv.find_widget_by_id(DD_ID).expect("内容模板里的 Dropdown 应已建件");
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        let (_px, py, _pw, _ph) = expand(&mut sv, &inner, &mut render);

        // 第二行（`copy`）：面板原点 + 上内边距 + 1.5 倍行高
        let (cx, _cy) = inner.lock().unwrap().get_position();
        let row_y = py + Dropdown::PANEL_PAD_Y + Dropdown::ITEM_H * 1.5;
        let dnd = std::collections::HashSet::new();
        assert!(
            sv.handle_content_click(cx + 20.0, row_y, &dnd, &mut render).is_none(),
            "面板行在子件矩形之外，容器不得接手（否则与 Overlay 命中臂双发 @command）"
        );
        assert!(
            !sv.take_pending_events().iter().any(|e| e.event_type == EventType::Command),
            "容器不接手 ⇒ 也不该从本臂冒出 @command"
        );
        assert!(dd_expanded(&inner), "面板行须留给 Overlay 命中臂，容器侧不该把它点收");
    }

    /// X11：滚动即收起内嵌面板，并冒泡注销 Overlay；收起**不得**冒成一条迟到的
    /// `@visible-change`（宿主侧收起不是用户主动折叠，口径同 Select / DatePicker）。
    #[test]
    fn scrolling_collapses_the_inner_dropdown_and_bubbles_unregister() {
        let mut sv = sv_with_dropdown();
        let inner = sv.find_widget_by_id(DD_ID).expect("内容模板里的 Dropdown 应已建件");
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        let _ = expand(&mut sv, &inner, &mut render);

        sv.set_scroll_offset(120.0);

        assert!(!dd_expanded(&inner), "内容滚走后面板必须收起（Overlay 锚屏幕坐标，留着就脱节）");
        assert!(
            matches!(sv.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Unregister(id)] if *id == DD_ID),
            "滚动收起须冒泡注销 Overlay"
        );
        let events = sv.take_pending_events();
        assert!(
            !events.iter().any(|e| e.event_type == EventType::VisibleChange),
            "滚动收起不得冒成迟到的 @visible-change，实得: {:?}",
            names(&events)
        );
        assert!(
            sv.dirty_children.borrow().iter().any(|c| std::sync::Arc::ptr_eq(c, &inner)),
            "收起改变触发器外观（箭头朝向），须把内嵌件标脏"
        );
    }

    fn names(events: &[crate::event::event::Event]) -> Vec<(String, u64)> {
        events.iter().map(|e| (format!("{:?}", e.event_type), e.widget_id)).collect()
    }
}

/// 子件冗余铺底消除（ChildCoat）的等价性与陈旧像素守护测试。
///
/// 三条红线：
/// ① 只切换 ChildCoat 这一个开关，同一页渲染出的呈现缓冲必须**逐像素相同**——
/// 省掉的那一遍铺底不许改变任何颜色；
/// ② 该省的地方必须真的省了（`child_coat_take_stats` 计数），否则 ① 只是
/// 「两边都没省所以当然相等」的空转断言；
/// ③ 把整块画布涂成毒色后逼一次全量重绘，画面里不得残留任何毒色——这一条同时
/// 钉住 Fix A（省掉 clear_rect）与 ChildCoat（依赖父层底色覆盖整块内容区）
/// 的前提：陈旧像素必须被写掉，而不是被「反正会重铺一遍」的假设放过。
/// 用例共用一把锁：开关覆写是进程级 static，并行执行会互相污染。
#[cfg(all(test, feature = "tiny-skia"))]
mod child_coat_tests {
    use super::*;
    use crate::component::widget::label::{BgSource, Label};
    use huiyu_gui_render_tiny_skia::TinySkiaRender;
    use huiyu_gui_ui::style::color::Color;
    use std::sync::atomic::Ordering;

    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    const W: f32 = 320.0;
    const H: f32 = 120.0;
    /// 毒色（呈现缓冲是 0RGB：R 在 16..24 位）
    const POISON: u32 = 0x00FF_0000;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn label(id: u64, text: &str, w: f32, h: f32) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c.attributes.insert("width".to_string(), px(w));
        c.attributes.insert("height".to_string(), px(h));
        c
    }

    /// 文本列表页：12 行互不重叠、文本不溢出控件宽（VLayout 每行独占一段纵向区间）。
    /// 行高 24 × 12 = 288 > 视口 120：内容必须真的可滚，否则 `restore_scroll_offset`
    /// 会被钳回 0，第二帧走「无变化早退」，用例就成了空转。
    fn text_list(sv: &mut ScrollView) {
        let mut root = Component::new("VLayout".to_string());
        root.id = 91000;
        for i in 0..12 {
            root.children.push(label(91001 + i, &format!("第 {i} 行 文本"), 300.0, 24.0));
        }
        sv.set_content_template(Some(root));
    }

    /// 卡片页：容器铺 A 色、Label 显式 B 色（父层底色与子件底色不同色，不许省）。
    fn card_list(sv: &mut ScrollView) {
        sv.background_color = Some(ColorStyle::Color(Color::rgb(240, 245, 250)));
        text_list(sv);
        for i in 0..12 {
            let w = sv.find_widget_by_id(91001 + i).expect("行内 Label 应已建件");
            let mut guard = w.lock().unwrap();
            if let Some(lab) = guard.as_any_mut().downcast_mut::<Label>() {
                lab.set_background(Color::rgb(255, 255, 255));
            }
        }
    }

    /// 继承底色页：容器铺 A 色，Label 由框架注入 `BgSource::Explicit(A)`（同色，应省）。
    fn inherited_list(sv: &mut ScrollView) {
        sv.background_color = Some(ColorStyle::Color(Color::rgb(240, 245, 250)));
        text_list(sv);
        for i in 0..12 {
            let w = sv.find_widget_by_id(91001 + i).expect("行内 Label 应已建件");
            let mut guard = w.lock().unwrap();
            if let Some(lab) = guard.as_any_mut().downcast_mut::<Label>() {
                lab.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(240, 245, 250))));
            }
        }
    }

    /// 越盒文本页：SV 直接子级是 HLayout 摊平出来的两个 Label，A 的盒宽只有 60 却装了
    /// 一句放不下的长文本。修复 Label 自身盒裁剪**之前**，A 的底色与字形会横穿到 B 的
    /// 地盘上，B 与 A 的铺底条带相交，必须照常自铺才不会透出 A 的字；现在 `Label::render`
    /// 全程 `push_clip` 且 `draw_w` 收在自身盒内，A 的记账带宽不再越出 60，两个条带
    /// 互不相交——B 省掉铺底是**合法**的（见下方用例说明）。
    fn overflow_overlap(sv: &mut ScrollView) {
        let mut row = Component::new("HLayout".to_string());
        row.id = 91100;
        row.children.push(label(91101, "很长的一行文字用来溢出自己的布局矩形范围", 60.0, 24.0));
        row.children.push(label(91102, "后", 200.0, 24.0));
        sv.set_content_template(Some(row));
    }

    /// 按 `setup` 造页、依次滚到 `offsets` 并整帧渲染，返回最后的呈现缓冲。
    /// `switch` = [`CHILD_COAT_TEST_OVERRIDE`]：1 强制开、2 强制关。
    /// `force_full`：每帧前置 `needs_full_redraw`，排除默认的条带 blit 复用路径
    /// （ChildCoat 记账只在全量重绘路径建立，统计口径需要它）。
    fn page_buf(setup: fn(&mut ScrollView), scale: f32, offsets: &[f32], switch: u8, force_full: bool) -> Vec<u32> {
        CHILD_COAT_TEST_OVERRIDE.store(switch, Ordering::Relaxed);
        let mut sv = ScrollView::new(0.0, 0.0, W, H);
        setup(&mut sv);
        let (pw, ph) = ((W * scale) as usize, (H * scale) as usize);
        let mut render = TinySkiaRender::new(pw as u32, ph as u32);
        render.set_scale_factor(scale);
        let mut buf = vec![0u32; pw * ph];
        for o in offsets {
            sv.restore_scroll_offset(*o);
            if force_full {
                sv.needs_full_redraw.set(true);
            }
            sv.render(&mut render);
            render.flush_shapes();
            render.render_to_buffer(&mut buf);
        }
        CHILD_COAT_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        buf
    }

    /// 关掉/打开 ChildCoat 渲染同一页，断言逐像素相同；`min_skip` / `min_paint`
    /// 规定这一页**至少**要省掉几遍、至少要照常铺几遍——没有这两个下界，逐像素相同
    /// 可能只是「两边都没省」的空转。
    ///
    /// 两轮校验：① 默认路径（第 2 帧起走条带 blit 复用，不建立铺底记账）逐像素相同；
    /// ② 全量重绘路径（逐步强制 `needs_full_redraw`）再比像素并统计省掉/照常铺底的遍数。
    fn assert_identical(
        setup: fn(&mut ScrollView),
        scale: f32,
        offsets: &[f32],
        min_skip: u64,
        min_paint: u64,
    ) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // ① 默认路径：整数 DPI 后续帧走条带 blit，条带补绘会作废铺底记账（不计入统计）。
        let reference = page_buf(setup, scale, offsets, 2, false);
        let got = page_buf(setup, scale, offsets, 1, false);
        assert_eq!(got, reference, "省掉子件同色铺底不得改变任何像素（默认条带复用路径）");
        // ② 全量重绘路径：每一帧都建立 ChildCoat 记账，统计遍历数并再次校验逐像素相同。
        let reference_full = page_buf(setup, scale, offsets, 2, true);
        child_coat_take_stats();
        let got_full = page_buf(setup, scale, offsets, 1, true);
        let (skipped, painted) = child_coat_take_stats();
        assert_eq!(got_full, reference_full, "省掉子件同色铺底不得改变任何像素（全量重绘路径）");
        assert!(skipped >= min_skip, "省掉的遍数不达预期：skipped={skipped} painted={painted}");
        assert!(painted >= min_paint, "该照常铺的被省了：skipped={skipped} painted={painted}");
        if min_skip == 0 {
            assert_eq!(skipped, 0, "本页不满足铺底消除前提，一遍都不许省（painted={painted}）");
        }
    }

    /// 文本列表（同色 + 不重叠）：必须省，且省完画面不变。整数 DPI 与分数 DPI 都跑：
    /// 分数 DPI 下容器根本不建立记账（`int_scale` 前提），画面同样不许变。
    #[test]
    fn text_list_skip_is_pixel_identical() {
        // 12 行 × 4 帧：视口内约 5 行，省掉的遍数应达十几遍量级
        let offs = [0.0, 12.0, 30.0, 55.0];
        assert_identical(text_list, 2.0, &offs, 15, 0);
        // 分数 DPI：容器压根不建立记账，`child_coat_may_skip` 走的是「无记账」分支
        // （不计入 painted 数），这里只断言 skipped 恒为 0 且画面不变。
        assert_identical(text_list, 1.25, &offs, 0, 0);
    }

    /// 框架注入的继承底色（DSL 里最常见的命中形态）：同色 → 应省。
    #[test]
    fn inherited_bg_skip_is_pixel_identical() {
        let offs = [0.0, 20.0, 48.0];
        assert_identical(inherited_list, 2.0, &offs, 10, 0);
    }

    /// 子件底色与父层不同（卡片/面板）：一律不许省，画面不许变。
    #[test]
    fn different_bg_never_skips() {
        let offs = [0.0, 20.0, 48.0];
        assert_identical(card_list, 2.0, &offs, 0, 10);
    }

    /// 越盒字形不得污染兄弟条带：A 装不下自己盒宽的长文本，但绘制已被 `Label::clip_box`
    /// 裁在自身盒内，于是 A 的铺底记账带宽不再伸进 B 的地盘，B 的冗余铺底可以合法省掉。
    ///
    /// 逐像素对照（开/关 ChildCoat 两路）必须仍然相等；`min_paint = 0` 是本次修复后的
    /// 新语义，反过来成为「A 的绘制不侵入兄弟条带」的守卫——哪天裁剪失效、`draw_w` 又
    /// 按未裁剪的实测字宽记账，painted 会立刻回升到 ≥ 1 使本用例失败。
    #[test]
    fn overflowing_text_no_longer_bleeds_into_sibling_band() {
        assert_identical(overflow_overlap, 2.0, &[0.0], 1, 0);
    }

    /// 陈旧像素守护：把整块画布涂成毒色后逼一次全量重绘，结果里不得残留毒色。
    /// 覆盖 Fix A（整数 DPI + 不透明纯色时省掉 clear_rect）与 ChildCoat 共同的前提。
    fn assert_no_stale_poison(setup: fn(&mut ScrollView), scale: f32) {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        CHILD_COAT_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let mut sv = ScrollView::new(0.0, 0.0, W, H);
        setup(&mut sv);
        let (pw, ph) = ((W * scale) as usize, (H * scale) as usize);
        let mut render = TinySkiaRender::new(pw as u32, ph as u32);
        render.set_scale_factor(scale);
        let mut buf = vec![0u32; pw * ph];
        // 正常出一帧
        sv.restore_scroll_offset(0.0);
        sv.render(&mut render);
        render.flush_shapes();
        render.render_to_buffer(&mut buf);
        // 涂毒：整块画布填成纯红（模拟「上一帧的陈旧像素」）。用 clear() 而非 clear_rect：
        // clear 会顺带置 frame_reusable=false，下一帧 blit_scroll 不可复用 ⇒ 落回全量重绘路径。
        render.set_clear_color(255, 0, 0, 255);
        render.clear();
        // 偏移变化触发重绘；上一帧不可复用使条带 blit 路径被绕开，走整页重绘
        sv.restore_scroll_offset(30.0);
        sv.render(&mut render);
        render.flush_shapes();
        render.render_to_buffer(&mut buf);
        CHILD_COAT_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        let left = buf.iter().filter(|&&p| p == POISON).count();
        assert_eq!(left, 0, "{scale} 倍缩放全量重绘后残留 {left} 个毒色像素（陈旧像素未被覆盖）");
    }

    #[test]
    fn full_redraw_leaves_no_stale_pixels() {
        // 2.0：省掉 clear_rect + 子件省掉铺底，两层消除同时生效
        assert_no_stale_poison(text_list, 2.0);
        // 1.25：分数 DPI 保留 clear_rect，且容器不建立铺底记账
        assert_no_stale_poison(text_list, 1.25);
    }
}

/// **滚动帧成本离线探针**（`#[ignore]`，只在本机显式跑，不参与常规回归）。
///
/// 用途：滚动回归修复后继续优化前，先定量回答「剩余时间花在哪一段」——
/// ① 内容重绘（默认路径每格滚轮都把视口内全部子组件重新记录+光栅化）、
/// ② raster（图层 → pixmap）、③ copy（pixmap → 呈现缓冲）三段各自的中位耗时，
/// 以及 ④ 无变化帧的早退参照。尺寸取 mac Retina 当量：逻辑 1080×720、
/// scale 2.0 → 物理 2160×1440（与 tiny_skia_render.rs 的 copy 相探针同口径）。
///
/// 运行（条带 blit 已固化恒开，原 `HYGUI_SCROLL_BLIT` 环境变量通道已删除；文本位图缓存已在预热轮打满，
/// 读数属稳态；对照整页重绘需临时把 `scroll_blit_enabled()` 的固定档 `set(false)`）：
/// ```text
/// cargo test --release -p huiyu-gui-core --features tiny-skia -- \
/// --ignored --nocapture scroll_frame_perf_probe
/// ```
#[cfg(all(test, feature = "tiny-skia"))]
mod scroll_frame_perf_probe {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    /// 逻辑视口尺寸与 Retina 缩放（物理 2160×1440）
    const LW: f32 = 1080.0;
    const LH: f32 = 720.0;
    const SCALE: f32 = 2.0;
    const PW: usize = 2160;
    const PH: usize = 1440;
    /// 内容行数与行高：400 行 × 44px，视口内约 16 行
    const ROWS: usize = 400;
    const ROW_H: f32 = 44.0;
    /// 每轮滚动量（≈ 触摸板两帧合并后的位移）
    const STEP: f32 = 30.0;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 文本密集内容：每行一条中英混排 Label（覆盖「滚动帧要重画视口内全部子件」的代价）
    fn text_heavy_sv() -> ScrollView {
        let mut root = Component::new("VLayout".to_string());
        root.id = 90000;
        for i in 0..ROWS {
            let mut lab = Component::new("Label".to_string());
            lab.id = 90001 + i as u64;
            lab.attributes.insert("height".to_string(), px(ROW_H));
            lab.attributes.insert(
                "text".to_string(),
                AttrValue::String(format!("第 {i:>3} 行 · 中英混排 Sample Line 混合文本")),
            );
            root.children.push(lab);
        }
        let mut sv = ScrollView::new(0.0, 0.0, LW, LH);
        sv.set_content_template(Some(root));
        sv
    }

    fn median(mut xs: Vec<f64>) -> f64 {
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        xs[xs.len() / 2]
    }

    #[test]
    #[ignore]
    fn scroll_frame_cost_breakdown() {
        let mut sv = text_heavy_sv();
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(SCALE);
        let mut buf = vec![0u32; PW * PH];
        let max_scroll = (ROWS as f32 * ROW_H) - LH;

        // 首帧：建件 + 布局 + 整页记录/光栅化 + copy（参照量，非稳态）
        let t = std::time::Instant::now();
        sv.render(&mut render);
        render.flush_shapes();
        render.render_to_buffer(&mut buf);
        let first = t.elapsed().as_secs_f64() * 1e3;

        // 预热：来回两轮把文本位图缓存打满（滚动帧的稳态成本才可比）
        let mut off = 0.0f32;
        for _ in 0..2 {
            while off < max_scroll {
                off = (off + STEP).min(max_scroll);
                sv.restore_scroll_offset(off);
                sv.render(&mut render);
                render.flush_shapes();
                render.render_to_buffer(&mut buf);
            }
            while off > 0.0 {
                off = (off - STEP).max(0.0);
                sv.restore_scroll_offset(off);
                sv.render(&mut render);
                render.flush_shapes();
                render.render_to_buffer(&mut buf);
            }
        }

        // 稳态滚动帧：分三相计时
        let mut draw = Vec::new();
        let mut raster = Vec::new();
        let mut copy = Vec::new();
        let mut idle = Vec::new();
        for k in 0..24 {
            off = ((k as f32 + 1.0) * STEP).min(max_scroll);
            sv.restore_scroll_offset(off);
            let t0 = std::time::Instant::now();
            sv.render(&mut render);
            let t1 = std::time::Instant::now();
            render.flush_shapes();
            let t2 = std::time::Instant::now();
            render.render_to_buffer(&mut buf);
            let t3 = std::time::Instant::now();
            draw.push(t1.duration_since(t0).as_secs_f64() * 1e3);
            raster.push(t2.duration_since(t1).as_secs_f64() * 1e3);
            copy.push(t3.duration_since(t2).as_secs_f64() * 1e3);

            // 同偏移再走一次：应命中「无变化早退」，给出空转帧参照
            let e0 = std::time::Instant::now();
            sv.render(&mut render);
            render.flush_shapes();
            render.render_to_buffer(&mut buf);
            idle.push(e0.elapsed().as_secs_f64() * 1e3);
        }

        let (m_draw, m_raster, m_copy, m_idle) = (
            median(draw),
            median(raster),
            median(copy),
            median(idle),
        );
        println!(
            "=== 滚动帧三相探针 @{PW}x{PH}（scale {SCALE}）scroll_blit={} ===",
            scroll_blit_enabled()
        );
        println!("首帧整页            = {first:>7.2} ms");
        println!("滚动帧 内容记录     = {m_draw:>7.2} ms   ← ScrollView::render（视口内子件重画）");
        println!("滚动帧 raster→pixmap = {m_raster:>7.2} ms");
        println!("滚动帧 copy→缓冲     = {m_copy:>7.2} ms   ← 脏区超 60% 即整幅 swizzle");
        println!("滚动帧 合计          = {:>7.2} ms", m_draw + m_raster + m_copy);
        println!("无变化帧（早退参照） = {m_idle:>7.2} ms");
    }

    /// **冷缓存对照**：全新渲染器 + 全新容器，一路下滚**从未进过视口**的行（文本位图
    /// 缓存逐行冷启动）。这才是用户首次通读长页时的真实形态——稳态读数（上条用例）
    /// 把 shaping 成本摊没了，会低估滚动中的单帧开销。
    #[test]
    #[ignore]
    fn scroll_frame_cost_cold_content() {
        let mut sv = text_heavy_sv();
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(SCALE);
        let mut buf = vec![0u32; PW * PH];

        // 仅出首帧（offset=0），随后每步都在画新行
        sv.render(&mut render);
        render.flush_shapes();
        render.render_to_buffer(&mut buf);

        let mut draw = Vec::new();
        let mut raster = Vec::new();
        let mut copy = Vec::new();
        for k in 0..24 {
            let off = (k as f32 + 1.0) * STEP;
            sv.restore_scroll_offset(off);
            let t0 = std::time::Instant::now();
            sv.render(&mut render);
            let t1 = std::time::Instant::now();
            render.flush_shapes();
            let t2 = std::time::Instant::now();
            render.render_to_buffer(&mut buf);
            let t3 = std::time::Instant::now();
            draw.push(t1.duration_since(t0).as_secs_f64() * 1e3);
            raster.push(t2.duration_since(t1).as_secs_f64() * 1e3);
            copy.push(t3.duration_since(t2).as_secs_f64() * 1e3);
        }
        let (m_draw, m_raster, m_copy) = (median(draw), median(raster), median(copy));
        println!(
            "=== 冷内容滚动帧探针 @{PW}x{PH}（每帧都是新行）scroll_blit={} ===",
            scroll_blit_enabled()
        );
        println!("内容记录     = {m_draw:>7.2} ms   ← 含新行 shaping");
        println!("raster→pixmap = {m_raster:>7.2} ms");
        println!("copy→缓冲     = {m_copy:>7.2} ms");
        println!("合计          = {:>7.2} ms", m_draw + m_raster + m_copy);
    }
}

/// **滚动容器内 Badge 标记溢出区的增量重绘**：标记中心对齐组件右上角，向上/右各溢出
/// 半个标记尺寸；增量帧的裁剪区必须一并覆盖这半截。
///
/// 回归点：`Badge::overflow_rect` 返回的是**内容空间**坐标（`x/y` 恒为布局坐标），而局部
/// 重绘的裁剪框是**屏幕空间**（`vy = cy - scroll_offset`）。旧实现直接把两者求并集，滚动后
/// `min(vy, by) == vy`，clip 顶边回落到组件顶边 → 标记向上溢出的那截不被重绘。实机表现即
/// 「只有与内容交汇的那半截数字变了，红框里（按钮上方）那半截还是旧值」。
///
/// 未滚动（offset=0）时两套坐标系重合，故只有滚动后才会复现——这里用「先滚 30px 再改主题色
/// 只把 Badge 标脏」精确走到该路径。
#[cfg(all(test, feature = "tiny-skia"))]
mod badge_mark_overflow_repaint_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;
    use huiyu_gui_ui::tree::tokenizer::Component;

    const W: usize = 300;
    const H: usize = 300;
    const BADGE_ID: u64 = 7201;
    /// 徽标在内容空间的布局 y（= 上方占位 Label 的高度）
    const BADGE_LAYOUT_Y: f32 = 300.0;
    /// 滚动偏移：让徽标屏幕顶边落在 270，标记向上溢出的那半截留在 261..270
    const OFFSET: f32 = 30.0;

    fn px(size: f32) -> AttrValue {
        AttrValue::Number(size, Some("px".to_string()))
    }

    /// 内容 = 300px 占位 + 一个 primary 徽标（总高 336，可滚 36px）
    fn sv_with_badge_below_spacer() -> ScrollView {
        let mut spacer = Component::new("Label".to_string());
        spacer.id = 7200;
        spacer.attributes.insert("height".to_string(), px(BADGE_LAYOUT_Y));

        let mut badge = Component::new("Badge".to_string());
        badge.id = BADGE_ID;
        badge.attributes.insert("width".to_string(), px(96.0));
        badge.attributes.insert("height".to_string(), px(36.0));
        badge.attributes.insert("value".to_string(), AttrValue::String("1".to_string()));
        badge.attributes.insert("type".to_string(), AttrValue::String("primary".to_string()));

        let mut root = Component::new("VLayout".to_string());
        root.id = 7199;
        root.children.push(spacer);
        root.children.push(badge);

        let mut sv = ScrollView::new(0.0, 0.0, W as f32, H as f32);
        sv.set_content_template(Some(root));
        sv
    }

    fn render_frame(sv: &ScrollView, render: &mut TinySkiaRender, buf: &mut [u32]) {
        sv.render(render);
        render.render_to_buffer(buf);
    }

    /// 缓冲区为 0x00RRGGBB 打包（见 render_to_buffer 里 RGBA8 → 0RGB 的重排）
    fn channels(v: u32) -> (u32, u32, u32) {
        ((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff)
    }

    /// #409EFF：B 通道显著领先
    fn is_mark_blue(v: u32) -> bool {
        let (r, g, b) = channels(v);
        b > g + 40 && b > r + 40
    }

    /// #67C23A：G 通道显著领先（与蓝色、白色文字都区分得开）
    fn is_mark_green(v: u32) -> bool {
        let (r, g, b) = channels(v);
        g > b + 40 && g > r + 40
    }

    fn row_has(buf: &[u32], row: usize, pred: fn(u32) -> bool) -> bool {
        buf[row * W..(row + 1) * W].iter().any(|&v| pred(v))
    }

    #[test]
    fn scrolled_badge_repaints_mark_overflow_on_incremental_frame() {
        let mut sv = sv_with_badge_below_spacer();
        let mut render = TinySkiaRender::new(W as u32, H as u32);
        let mut buf = vec![0u32; W * H];
        render_frame(&sv, &mut render, &mut buf);

        sv.restore_scroll_offset(OFFSET);
        render_frame(&sv, &mut render, &mut buf);

        let badge = sv.find_widget_by_id(BADGE_ID).expect("内容模板里的 Badge 应已建件");
        let (bx, by) = badge.lock().unwrap().get_position();
        assert!(bx.abs() < 0.5, "徽标 x 应在内容原点，实际 {bx}");
        assert!((by - BADGE_LAYOUT_Y).abs() < 0.5, "徽标布局 y 应为 {BADGE_LAYOUT_Y}，实际 {by}");
        let comp_top = (by - OFFSET).round() as usize;
        assert_eq!(comp_top, 270, "徽标屏幕顶边应为 270（布局 y − 滚动偏移）");

        // 上一帧里「还在组件矩形之上」的标记行 = 向上溢出的那半截
        let overflow_rows: Vec<usize> = (0..comp_top).filter(|&r| row_has(&buf, r, is_mark_blue)).collect();
        assert!(!overflow_rows.is_empty(), "标记应向上溢出组件矩形，否则本测试取样区间为空");
        assert!(row_has(&buf, comp_top + 5, is_mark_blue), "组件矩形内应已画出标记作对照");

        // 只改主题色 + 标脏：本帧走局部重绘，不重绘其它区域
        badge.lock().unwrap().set_attr("type", "success");
        sv.mark_child_dirty(&badge);
        render_frame(&sv, &mut render, &mut buf);

        assert!(row_has(&buf, comp_top + 5, is_mark_green), "组件矩形内的标记应已重绘为 success 色");
        for r in &overflow_rows {
            assert!(
                row_has(&buf, *r, is_mark_green),
                "第 {r} 行（组件矩形之上的标记溢出区）也必须随脏子组件重绘；\
                 旧实现把 clip 顶边落回组件顶边，这半截会停在上一帧的 primary 蓝"
            );
        }
    }
}

/// 绑定重放每帧重推未变值时的脏子件去重回归：`set_inner_widget_attr_marked(..., false)`
/// 必须下发值但不登记局部重绘，否则未变子件不断累积，下一次任意局部重绘会把它们一起
/// 重画，分散矩形的包围盒越过渲染器整幅 swizzle 阈值退化成全屏刷新。
#[cfg(all(test, feature = "tiny-skia"))]
mod inner_attr_dirty_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    #[test]
    fn unchanged_inner_attr_does_not_mark_child_dirty() {
        let mut label = Component::new("Label".to_string());
        label.id = 8101;
        label.attributes.insert("text".to_string(), AttrValue::String("旧".to_string()));
        let mut root = Component::new("VLayout".to_string());
        root.id = 8100;
        root.children.push(label);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));
        let inner = sv.find_widget_by_id(8101).expect("内容模板里的 Label 应已建件");

        // 未变化（调用方告知 mark_dirty=false）：值照常下发，但不入脏队列
        assert!(sv.set_inner_widget_attr_marked(8101, "text", "新", false));
        assert!(sv.dirty_children.borrow().is_empty(), "未变化的属性推送不得登记脏子件");
        {
            let w = inner.lock().unwrap();
            let lb = w.as_any().downcast_ref::<crate::component::widget::label::Label>().unwrap();
            assert_eq!(lb.text, "新", "值仍必须下发（防与模型脱节）");
        }

        // 确有变化：必须登记脏子件
        assert!(sv.set_inner_widget_attr_marked(8101, "text", "新2", true));
        assert!(sv.dirty_children.borrow().iter().any(|c| std::sync::Arc::ptr_eq(c, &inner)));
        assert!(!sv.needs_full_redraw.get(), "叶子件标脏不应退回整容器全量重绘");
    }

    /// 容器内层件（FrameLayout 目录行/卡片）标脏时，局部重绘只画容器自身会把独立缓存的子件
    /// （Image/Label/Button）擦成空白；必须退回整容器全量重绘。
    #[test]
    fn dirty_container_with_inner_children_forces_full_redraw() {
        let mut row = Component::new("FrameLayout".to_string());
        row.id = 8200;
        row.attributes.insert("width".to_string(), AttrValue::Number(180.0, Some("px".into())));
        row.attributes.insert("height".to_string(), AttrValue::Number(33.0, Some("px".into())));
        row.attributes.insert("background-color".to_string(), AttrValue::String("#f8fafd".into()));
        let mut txt = Component::new("Label".to_string());
        txt.id = 8201;
        txt.attributes.insert("text".to_string(), AttrValue::String("总览 Overview".into()));
        txt.attributes.insert("width".to_string(), AttrValue::Number(120.0, Some("px".into())));
        txt.attributes.insert("height".to_string(), AttrValue::Number(20.0, Some("px".into())));
        row.children.push(txt);

        let mut root = Component::new("VLayout".to_string());
        root.id = 8199;
        root.children.push(row);
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));
        let row_w = sv.find_widget_by_id(8200).expect("FrameLayout 应已建件");
        let label_w = sv.find_widget_by_id(8201).expect("内层 Label 应已建件");

        // 叶子件标脏不触发全量；容器件标脏必须触发全量以保住内层图标与文字。
        sv.mark_child_dirty(&label_w);
        assert!(!sv.needs_full_redraw.get(), "叶子件局部重绘不应触发全量");
        sv.mark_child_dirty(&row_w);
        assert!(sv.needs_full_redraw.get(), "含独立子件的容器标脏必须退回全量重绘");
    }
}

/// **ScrollView 条带 blit 端到端回归**：在 100%/125%/150%/200% DPI 下多帧累积滚动
/// （含上下往返），逐帧检查视口内每个内容行中心像素仍是它应有的行底色——覆盖条带
/// 物理几何（`scroll_blit_geometry` → `scroll_blit_band`）、底边/高度换算、外扩 1 行
/// 重叠保险与裁剪边界。条带底边算错/欠覆盖时新露出区域会残留旧帧像素，行底色立即对不上。
///
/// 注：不与「全量重绘」逐字节比对——Label 的整数逻辑矩形在分数 DPI 下对亚像素偏移
/// 取整不同，属既有绘制量化差异，不是残影；残影的判据是「应露出的内容是否画对」。
/// 渲染器级 blit 原语另有 `scroll_blit_roundtrip_tests` 夹具。
#[cfg(all(test, feature = "tiny-skia"))]
mod scroll_blit_roundtrip_scrollview_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const SW: f32 = 240.0;
    const SH: f32 = 120.0;
    const ROW_H: f32 = 24.0;
    const ROWS: u64 = 12;
    /// 滚动目标（逻辑像素）：含上下往返，位移均 < 视口高，持续命中条带 blit 路径（1.25 下为 .2/.4/.6/.8 分数偏移）
    const TARGETS: [f32; 10] = [7.0, 19.0, 31.0, 44.0, 26.0, 58.0, 73.0, 52.0, 85.0, 99.0];
    /// 采样列（逻辑 x）：落在内容区与行宽（220）内部
    const SAMPLE_X: f32 = 100.0;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    /// 12 行互不相同的纯色（避开容器底色），有残影/错行立刻可辨
    fn row_color(i: u64) -> Color {
        Color::rgb(
            (40 + (i * 17) % 200) as u8,
            (50 + (i * 31) % 190) as u8,
            (60 + (i * 47) % 180) as u8,
        )
    }

    fn packed(c: Color) -> u32 {
        ((c.red as u32) << 16) | ((c.green as u32) << 8) | c.blue as u32
    }

    fn page() -> ScrollView {
        let mut root = Component::new("VLayout".to_string());
        root.id = 93000;
        for i in 0..ROWS {
            let mut c = Component::new("Label".to_string());
            c.id = 93001 + i;
            c.attributes.insert("width".to_string(), px(220.0));
            c.attributes.insert("height".to_string(), px(ROW_H));
            root.children.push(c);
        }
        let mut sv = ScrollView::new(0.0, 0.0, SW, SH);
        sv.background_color = Some(ColorStyle::Color(Color::rgb(245, 247, 250)));
        sv.set_content_template(Some(root));
        for i in 0..ROWS {
            let w = sv.find_widget_by_id(93001 + i).expect("行内 Label 应已建件");
            let mut g = w.lock().unwrap();
            if let Some(lab) = g.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                lab.set_background(row_color(i));
            }
        }
        sv
    }

    /// 校验本帧视口内每个可见行的内部像素（离行边界 ≥2 物理行）都等于该行底色。
    fn assert_rows_visible(buf: &[u32], scale: f32, offset: f32, tag: &str) {
        let pw = (SW * scale) as usize;
        let ph = (SH * scale) as usize;
        let sx = (SAMPLE_X * scale) as usize;
        let margin = (scale * 2.0).ceil() as i32;
        let mut checked = 0usize;
        for i in 0..ROWS as i32 {
            let y0 = (i as f32 * ROW_H - offset) * scale;
            let y1 = ((i as f32 + 1.0) * ROW_H - offset) * scale;
            let top = y0.ceil() as i32 + margin;
            let bottom = y1.floor() as i32 - margin;
            let top = top.max(0);
            let bottom = bottom.min(ph as i32 - 1);
            if top > bottom {
                continue;
            }
            let want = packed(row_color(i as u64));
            for y in top..=bottom {
                let got = buf[y as usize * pw + sx];
                assert_eq!(
                    got, want,
                    "{tag}: scale={scale} offset={offset} 第 {i} 行 y={y} 像素 0x{got:06x} ≠ 行底色 0x{want:06x}\
                     （条带欠覆盖 / 残留旧帧像素）"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "{tag}: 本帧没有可采样的行内部像素，用例失效");
    }

    #[test]
    fn strip_blit_leaves_no_stale_pixels_across_dpi() {
        for scale in [1.0f32, 1.25, 1.5, 2.0] {
            let mut sv = page();
            let (pw, ph) = ((SW * scale) as usize, (SH * scale) as usize);
            let mut render = TinySkiaRender::new(pw as u32, ph as u32);
            render.set_scale_factor(scale);
            let mut buf = vec![0u32; pw * ph];
            // 首帧在 offset=0 渲染：让 ScrollView 记录 render_scale，后续偏移按物理网格吸附
            sv.render(&mut render);
            render.flush_shapes();
            render.render_to_buffer(&mut buf);
            assert_rows_visible(&buf, scale, sv.scroll_offset, "首帧");
            for t in TARGETS {
                sv.restore_scroll_offset(t);
                sv.render(&mut render);
                render.flush_shapes();
                render.render_to_buffer(&mut buf);
                assert_rows_visible(&buf, scale, sv.scroll_offset, &format!("scroll→{t}"));
            }
        }
    }
}

/// **ScrollView 内嵌 Button 的按下态回收**：`handle_content_click` 会把命中按钮置
/// `is_pressed = true`，但内嵌按钮不在 registry 顶层 widgets 中，顶层 release 的
/// Button 复位臂够不到；若不在此清除，每次点击都留下一颗永久 `:pressed` 的按钮
/// （浅色主题下呈 #d9ecff 浅蓝底，盖掉 DSL 声明的 `background-color`）。
#[cfg(all(test, feature = "tiny-skia"))]
mod inner_button_release_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    const BTN_ID: u64 = 9521;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn sv_with_button() -> ScrollView {
        let mut btn = Component::new("Button".to_string());
        btn.id = BTN_ID;
        btn.attributes.insert("text".to_string(), AttrValue::String("年".to_string()));
        btn.attributes.insert("width".to_string(), px(60.0));
        btn.attributes.insert("height".to_string(), px(30.0));
        btn.attributes.insert("background-color".to_string(), AttrValue::String("#0e2b4e".to_string()));
        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(btn));
        sv
    }

    #[test]
    fn release_clears_pressed_state_of_inner_button() {
        let mut sv = sv_with_button();
        let inner = sv.find_widget_by_id(BTN_ID).expect("内容模板里的 Button 应已建件");
        let (cx, cy) = inner.lock().unwrap().get_position();
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        let dnd = std::collections::HashSet::new();

        assert!(
            sv.handle_content_click(cx + 8.0, cy + 8.0, &dnd, &mut render).is_some(),
            "命中内部 Button 应由 ScrollView 接管"
        );
        assert!(
            inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_pressed,
            "按下应置 pressed（本用例的前置事实）"
        );

        assert!(
            sv.handle_mouse_release(cx + 8.0, cy + 8.0),
            "复位按下态后应向上报告需要重绘"
        );
        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_pressed,
            "抬起必须清除 pressed，否则 :pressed 底色永久残留"
        );
        assert!(
            sv.dirty_children.borrow().iter().any(|c| Arc::ptr_eq(c, &inner)),
            "复位后须标脏内嵌按钮，增量帧才能画回 DSL 声明的底色"
        );
    }

    /// TabPage 内联时 registry 的显式 release 臂够不到 ScrollView，只能经
    /// TabControl 通用兜底调 `Widget::on_mouse_release`；这条路径也必须回收 pressed。
    #[test]
    fn on_mouse_release_also_clears_pressed_for_tab_nesting() {
        let mut sv = sv_with_button();
        let inner = sv.find_widget_by_id(BTN_ID).expect("内容模板里的 Button 应已建件");
        let (cx, cy) = inner.lock().unwrap().get_position();
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        let dnd = std::collections::HashSet::new();
        assert!(sv.handle_content_click(cx + 8.0, cy + 8.0, &dnd, &mut render).is_some());
        assert!(inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_pressed);

        assert!(sv.on_mouse_release(cx + 8.0, cy + 8.0));
        assert!(
            !inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_pressed,
            "Tab 嵌套路径也必须清 pressed，否则浅蓝底残留"
        );
    }

    /// 鼠标从卡片按钮直接移到顶栏（越过 ScrollView 边界）时，必须复位内层 Button 的
    /// `:hover`，否则「进入 →」按钮会永久停在实心主色悬停态。
    #[test]
    fn moving_out_of_scrollview_clears_inner_button_hover() {
        let mut sv = sv_with_button();
        let inner = sv.find_widget_by_id(BTN_ID).expect("内容模板里的 Button 应已建件");
        let (cx, cy) = inner.lock().unwrap().get_position();
        assert!(sv.handle_content_mouse_move(cx + 8.0, cy + 8.0));
        assert!(inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_hovered,
            "移入按钮应置 hover（前置事实）");

        assert!(sv.handle_content_mouse_move(-10.0, 20.0),
            "移出容器须回报状态变化以便重绘");
        assert!(!inner.lock().unwrap().as_any().downcast_ref::<Button>().unwrap().is_hovered,
            "移出 ScrollView 后内层 Button 的 :hover 必须清除");
    }
}

// ======================== 滚轮透传回归 ========================

/// **内层 Table 无溢出时滚轮必须透传给外层 ScrollView**：统计页根 ScrollView 内嵌大量
/// 小 Table（列多但行少、数据区高度被 weight 限死），光标落在这些 Table 上时滚轮被
/// `forward_wheel_to_inner` 无条件吞掉（旧实现 `inner_scrolled = true` 恒置），外层
/// 整页滚动条纹丝不动——表现为「统计页鼠标滚轮不好使」，而病例管理页 Table 直接挂
/// 在顶层、滚轮由 registry 直接推表，故正常。钉住：命中无溢出内层 Table 时外层
/// `handle_content_wheel` 必须真的推进自身 scroll_offset；Table 真有溢出时仍独占滚轮。
#[cfg(test)]
mod inner_wheel_bubble_tests {
    use super::*;
    use crate::component::widget::table::{FixedColumn, Table};
    use std::sync::Arc;

    fn outer_with_table(table: Table, tw: f32, th: f32) -> (ScrollView, WidgetPtr) {
        let mut sv = ScrollView::new(0.0, 0.0, 400.0, 200.0);
        // 关掉渐进/惯性：本测试只验事件透传与偏移落位，不验动画曲线
        sv.smooth_enabled = false;
        sv.inertia_enabled = false;
        // 无内容模板 → prepare_layout 早退，手注命中缓存不会被重建
        sv.content_total_height.set(1000.0); // 外层真有溢出可滚
        let ptr: WidgetPtr = Arc::new(std::sync::Mutex::new(Box::new(table)));
        let cw = CachedWidget {
            template_id: 1,
            tag: "Table".to_string(),
            widget: ptr.clone(),
            click_handler: None,
            binding_name: None,
            x: 0.0,
            y: 0.0,
            width: tw,
            height: th,
        };
        *sv.interactive_widgets.borrow_mut() = vec![cw];
        (sv, ptr)
    }

    fn small_table() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 100.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("v", "V", 120.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["a".to_string(), "b".to_string()]); // 2 行 < 可视 80px ⇒ 无溢出
        t
    }

    #[test]
    fn wheel_over_non_overflowing_inner_table_scrolls_outer() {
        let (mut sv, _ptr) = outer_with_table(small_table(), 400.0, 100.0);
        let before = sv.scroll_offset;
        // 光标落在 Table 矩形内，delta 正值=向下滚（handle_content_wheel 约定）
        sv.handle_content_wheel(200.0, 50.0, 120.0);
        assert!(
            sv.scroll_offset > before + 0.5,
            "内层 Table 无溢出时滚轮应透传外层：before={before} after={}",
            sv.scroll_offset
        );
    }

    /// 反向用例：内层 Table 真有溢出时滚轮仍须被它独占，外层整页不能跟着动。
    #[test]
    fn wheel_over_overflowing_inner_table_stays_inner() {
        let mut t = Table::new(0.0, 0.0, 400.0, 100.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("v", "V", 120.0, false, FixedColumn::None, vec![]);
        t.set_data((0..20).map(|i| format!("r{i}")).collect::<Vec<_>>()); // 20 行 ≫ 可视高
        let (mut sv, ptr) = outer_with_table(t, 400.0, 100.0);
        let outer_before = sv.scroll_offset;
        sv.handle_content_wheel(200.0, 50.0, 120.0);
        assert!(
            (sv.scroll_offset - outer_before).abs() < 0.5,
            "内层 Table 真溢出时应独占滚轮，外层不得滚动：after={}",
            sv.scroll_offset
        );
        let offset = ptr.lock().unwrap().as_any().downcast_ref::<Table>().unwrap().scroll_offset_y;
        assert!(offset > 0.5, "内层 Table 自身应滚动：offset={offset}");
    }

    /// 内容区 `hover-enabled` MouseArea 需与顶层 widget_trait 同口径派发
    /// @mouseenter / @mouseleave，供启动中心卡片整卡悬浮反馈使用。
    #[test]
    fn inner_mouse_area_dispatches_mouse_enter_and_leave() {
        let mut area = Component::new("MouseArea".to_string());
        area.id = 8401;
        area.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        area.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        area.attributes.insert("hover-enabled".to_string(), AttrValue::Bool(true));
        let mut root = Component::new("VLayout".to_string());
        root.id = 8400;
        root.children.push(area);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root.clone()));
        assert!(sv.is_interactive_tag("MouseArea"));
        // 生产路径在首帧 render 时已建好内容缓存；单测直接触发一次确保几何就位。
        sv.ensure_content_widgets();

        sv.handle_content_mouse_move(40.0, 20.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseEnter && e.widget_id == 8401),
            "进入 MouseArea 应派发 MouseEnter: {events:?}");

        sv.handle_content_mouse_move(40.0, 20.0);
        assert!(!sv.take_pending_events().iter().any(|e| e.event_type == crate::event::event::EventType::MouseEnter),
            "同一区域内移动不得重复派发 MouseEnter");

        sv.handle_content_mouse_move(250.0, 150.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "离开 MouseArea 应派发 MouseLeave: {events:?}");

        // 再进入 MouseArea 后直接移出 ScrollView 容器：早退分支也必须补发 MouseLeave，
        // 否则悬浮态（启动页卡片上浮/变色）会卡在最后悬停的卡片上。
        sv.handle_content_mouse_move(40.0, 20.0);
        let _ = sv.take_pending_events();
        sv.handle_content_mouse_move(-10.0, 20.0);
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "移出 ScrollView 容器应补发 MouseLeave: {events:?}");

        // 内容件缓存重建（回调尾部 sync_view_data 增量重注会走同一条 ensure_content_widgets）
        // 清零 hover 追踪时，也必须给旧 MouseArea 补发 @mouseleave，否则 hovered_index 卡死。
        sv.set_content_template(Some(root.clone()));
        sv.ensure_content_widgets();
        assert!(sv.take_pending_events().is_empty(), "重建前无悬停不应凭空产生事件");
        sv.handle_content_mouse_move(40.0, 20.0);
        let _ = sv.take_pending_events();
        sv.set_content_template(Some(root.clone()));
        sv.ensure_content_widgets();
        let events = sv.take_pending_events();
        assert!(events.iter().any(|e| e.event_type == crate::event::event::EventType::MouseLeave && e.widget_id == 8401),
            "重建内容缓存应补发 MouseLeave: {events:?}");
    }

    /// 仅用于点击命中单测的空渲染器。
    struct NoopRender;
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 整卡覆盖的透明 MouseArea 声明在「进入 →」Button 之后（z 序更高）：
    /// 落在两者重叠区的按下必须命中 MouseArea，不得被 Button 截走。
    #[test]
    fn inner_mouse_area_takes_press_over_declared_earlier_button() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 8501;
        btn.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        btn.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        btn.attributes.insert("@click".to_string(), AttrValue::String("on_button".into()));
        let mut area = Component::new("MouseArea".to_string());
        area.id = 8502;
        area.attributes.insert("width".to_string(), AttrValue::Number(100.0, Some("px".into())));
        area.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".into())));
        area.attributes.insert("@click".to_string(), AttrValue::String("on_card".into()));
        let mut root = Component::new("FrameLayout".to_string());
        root.id = 8500;
        root.children.push(btn);
        root.children.push(area);

        let mut sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        sv.set_content_template(Some(root));
        sv.ensure_content_widgets();
        let dnd = std::collections::HashSet::new();
        sv.handle_content_click(40.0, 20.0, &dnd, &mut NoopRender);
        let drag = sv.dragging_canvas.borrow().clone().expect("应命中 MouseArea 并登记为抬起目标");
        assert_eq!(drag.0, 8502, "MouseArea 应优先于同矩形的 Button 命中");
    }
}

#[cfg(test)]
mod scrollbar_theme_tests {
    use super::*;

    /// 滚动条滑块/轨道随 `var(--scrollbar)` token 变色，签名也随 token 版本变化以触发重绘。
    #[test]
    fn scrollbar_colors_follow_style_tokens() {
        let _serial = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::set_style_tokens(
            [("scrollbar".into(), "#a9c4f2".into())].into_iter().collect(),
        );
        let (thumb, track) = ScrollView::scrollbar_colors();
        assert_eq!((thumb.red, thumb.green, thumb.blue), (0xa9, 0xc4, 0xf2));
        assert_eq!((track.red, track.green, track.blue), (0xa9, 0xc4, 0xf2));
        let sv = ScrollView::new(0.0, 0.0, 300.0, 200.0);
        let sig_blue = sv.scrollbar_signature();

        crate::ui::style_sheet::set_style_tokens(
            [("scrollbar".into(), "#bba9ee".into())].into_iter().collect(),
        );
        let (thumb2, _) = ScrollView::scrollbar_colors();
        assert_eq!((thumb2.red, thumb2.green, thumb2.blue), (0xbb, 0xa9, 0xee));
        assert_ne!(sv.scrollbar_signature(), sig_blue, "换肤后须重绘滚动条装饰");
        crate::ui::style_sheet::set_style_tokens(saved);
    }

    /// advice #64：贴视口左侧的脏子件在增量重绘时不得截掉外描边的左半圈，
    /// 同时仍须夹在视口内，避免属性动画越界污染相邻组件。
    #[test]
    fn dirty_child_clip_rect_keeps_stroke_room_and_clamps_to_viewport() {
        let viewport = (100.0, 50.0, 300.0, 200.0);
        // 子件左缘紧贴内容视口左边（如 Params 页「+ 添加参数」）：
        // 左半圈被视口裁掉不可避免，但上下与右侧须各有 4px 描边余量。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (100.0, 120.0, 163.0, 146.0),
            viewport,
        ).expect("可见子件须有裁剪框");
        assert_eq!((x, y, w, h), (100.0, 116.0, 67.0, 34.0));

        // 居中子件四周均留 4px 余量，左右/上下对称。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (150.0, 100.0, 210.0, 130.0),
            viewport,
        ).expect("可见子件须有裁剪框");
        assert_eq!((x, y, w, h), (146.0, 96.0, 68.0, 38.0));

        // 属性动画把子件移出视口左侧：裁剪框仍夹在视口内，不越界。
        let (x, y, w, h) = ScrollView::dirty_child_clip_rect(
            (20.0, 100.0, 120.0, 130.0),
            viewport,
        ).expect("部分相交须有裁剪框");
        assert_eq!((x, y, w, h), (100.0, 96.0, 24.0, 38.0));

        // 完全在视口外：无裁剪框。
        assert!(ScrollView::dirty_child_clip_rect((10.0, 10.0, 50.0, 40.0), viewport).is_none());
    }
}
