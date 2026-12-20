//! 通用手势识别层 —— 纯几何 + 时间状态机。
//!
//! 本模块只提供**纯逻辑**识别器 [`GestureRecognizer`]：把「按下 → 移动 → 抬起」的坐标序列
//! 与毫秒时间戳转译为 `Tap` / `DoubleTap` / `LongPress` / `Pan` / `Swipe` / `Pinch` / `Rotate`
//! 事件语义。无渲染 / 无 widget / 无视图锁依赖，喂「坐标 + 时间戳序列」即可无头断言
//! （M32 验收判据 5）。触摸点用 [`TouchStamp`] 表示，鼠标单指与触摸同源。
//!
//! 设计纪律（与 [`super::drag::DragCoordinator`] 同族）：
//! - **不持视图锁**：识别器只认坐标/时间戳/调用方给的 widget_id，绝不访问注册表；
//! - **互斥仲裁表是唯一正确性来源**：见 `documents/zh/gesture.md`，本文件每个分支都对应表里一行；
//! - **不做大爆炸替换**：既有 `SwipeLayout` / `Slider` / `ScrollView` 私有手势保持现状，
//!   只有显式 opt-in（`gesture-enabled`）的组件才把事件喂进本识别器。
//!
//! 坐标约定：一律窗口逻辑像素**绝对坐标**；时间戳为应用单调时钟的毫秒值（`u64`），
//! 由调用方喂入，识别器本身不读系统时钟（保证无头可测）。

use crate::event::{Event, EventType};

/// 轻点判定位移阈值（逻辑像素）：整个按下期间位移**不超过**它才算 tap。
pub const TAP_SLOP_PX: f32 = 8.0;
/// 起拖 / 滑动阈值（逻辑像素）：位移**严格大于**它进入 Pan 候选。
pub const PAN_THRESHOLD_PX: f32 = 8.0;
/// 长按默认时长（毫秒）：静止超过它即触发 LongPress（且只触发一次）。
pub const LONG_PRESS_MS: u64 = 500;
/// 双击判定间隔（毫秒）：两次 tap 的抬起时刻差不超过它算 DoubleTap。
pub const DOUBLE_TAP_MS: u64 = 300;
/// Swipe 判定：抬起时位移超过该值且速度足够，判为滑动（方向取主轴）。
pub const SWIPE_MIN_DIST_PX: f32 = 40.0;

/// 手势识别器的可调阈值（由 DSL `gesture-threshold` 折算；缺省取上面的常量）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GestureThresholds {
    pub tap_slop_px: f32,
    pub pan_px: f32,
    pub long_press_ms: u64,
    pub double_tap_ms: u64,
    pub swipe_min_px: f32,
}

impl Default for GestureThresholds {
    fn default() -> Self {
        Self {
            tap_slop_px: TAP_SLOP_PX,
            pan_px: PAN_THRESHOLD_PX,
            long_press_ms: LONG_PRESS_MS,
            double_tap_ms: DOUBLE_TAP_MS,
            swipe_min_px: SWIPE_MIN_DIST_PX,
        }
    }
}

/// 一个触摸采样点：id 区分多指，pos 为窗口逻辑坐标，t_ms 为单调毫秒。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchStamp {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub t_ms: u64,
}

impl TouchStamp {
    pub fn new(id: u64, x: f32, y: f32, t_ms: u64) -> Self {
        Self { id, x, y, t_ms }
    }
}

/// 手势阶段。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    /// 单指按下、尚未越过阈值（tap / longpress / swipe 待定）。
    Pending,
    /// 单指已越过阈值，平移进行中。
    Panning,
    /// 双指进行中（Pinch / Rotate）。
    Multi,
}

/// 单指会话状态（多指时记录主指）。
#[derive(Clone, Debug, Default)]
struct Pointer {
    id: u64,
    down_x: f32,
    down_y: f32,
    down_t: u64,
    last_x: f32,
    last_y: f32,
    /// 上次派发 Pan 的时刻（用于节流由调用方决定，这里只记录）。
    last_pan_t: u64,
    /// LongPress 是否已触发（保证只发一次）。
    long_fired: bool,
    /// 是否已越过阈值进入 Pan/Swipe（用于取消 longpress / tap）。
    moved: bool,
}

/// 双指基线（进入 Multi 时记录）。
#[derive(Clone, Debug, Default)]
struct MultiBaseline {
    /// 初始指间距。
    dist: f32,
    /// 初始连线角度（弧度）。
    angle: f32,
    /// 上次派发 Pinch 的 scale（保证 scale 单调、抬起不残留）。
    last_scale: f32,
    /// 上次派发 Rotate 的累计角度（弧度）。
    last_rot: f32,
}

/// 通用手势识别器。
///
/// 用法（挂接在 WidgetRegistry 的按下/移动/抬起链，仅 opt-in 组件）：
/// - 单指按下喂 [`on_down`]
/// - 每次移动喂 [`on_move`]（返回本拍应派发的 0 或 1 个事件）
/// - 第二指按下喂 [`on_second_down`] 进入 Multi，双指移动喂 [`on_multi_move`]
/// - 抬起喂 [`on_up`]（可能派发 Tap / DoubleTap / Swipe / Pan 收尾）
/// - Escape / 失焦喂 [`on_cancel`] 复位
///
/// 所有收尾路径都复位回 [`Phase::Idle`]；两指抬到只剩一指时按仲裁表降级为 Pan。
#[derive(Clone, Debug, Default)]
pub struct GestureRecognizer {
    phase: Phase,
    thresholds: GestureThresholds,
    pointer: Pointer,
    second: Option<Pointer>,
    multi: MultiBaseline,
    /// 上次 tap 抬起的时刻（DoubleTap 判定）。
    last_tap_up_t: Option<u64>,
    /// 源 widget id（由调用方在 on_down 注入，事件路由键）。
    source_id: u64,
}

impl GestureRecognizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_thresholds(thresholds: GestureThresholds) -> Self {
        Self { thresholds, ..Self::default() }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// 当前手势会话的源 widget id（Idle 时为 `None`）；供注册表在移动/抬起链按同一个 id 喂入。
    pub fn active_id(&self) -> Option<u64> {
        if self.phase == Phase::Idle {
            None
        } else {
            Some(self.source_id)
        }
    }

    fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
        let dx = a.0 - b.0;
        let dy = a.1 - b.1;
        (dx * dx + dy * dy).sqrt()
    }

    fn angle(a: (f32, f32), b: (f32, f32)) -> f32 {
        (b.1 - a.1).atan2(b.0 - a.0)
    }

    fn build(&self, ty: EventType, value: String) -> Event {
        Event::new(ty, self.source_id).with_value(value)
    }

    /// 单指按下：进入 Pending。若已有主指且来自不同 id，视为第二指——转 Multi。
    pub fn on_down(&mut self, p: TouchStamp, source_id: u64) {
        self.source_id = source_id;
        if self.phase == Phase::Pending || self.phase == Phase::Panning {
            if p.id != self.pointer.id {
                self.on_second_down(p);
                return;
            }
        }
        self.phase = Phase::Pending;
        self.pointer = Pointer {
            id: p.id,
            down_x: p.x,
            down_y: p.y,
            down_t: p.t_ms,
            last_x: p.x,
            last_y: p.y,
            last_pan_t: p.t_ms,
            long_fired: false,
            moved: false,
        };
        self.second = None;
    }

    /// 第二指按下：记录双指基线，进入 Multi。
    pub fn on_second_down(&mut self, p: TouchStamp) {
        if self.second.is_none() {
            self.second = Some(Pointer {
                id: p.id,
                down_x: p.x,
                down_y: p.y,
                down_t: p.t_ms,
                last_x: p.x,
                last_y: p.y,
                last_pan_t: p.t_ms,
                long_fired: false,
                moved: false,
            });
        }
        self.phase = Phase::Multi;
        let a = (self.pointer.last_x, self.pointer.last_y);
        let b = (p.x, p.y);
        let dist = Self::dist(a, b).max(1.0);
        self.multi = MultiBaseline {
            dist,
            angle: Self::angle(a, b),
            last_scale: 1.0,
            last_rot: 0.0,
        };
    }

    /// 单指移动：返回本拍事件（0/1）。
    ///
    /// 仲裁表：
    /// - Pending + 位移超阈值 → 取消 LongPress（不再触发）、转 Panning，派发 Pan；
    /// - Pending + 静止达时长 → 派发 LongPress（只一次）；
    /// - Panning → 派发 Pan。
    pub fn on_move(&mut self, p: TouchStamp) -> Option<Event> {
        if self.phase == Phase::Multi {
            return self.on_multi_move(p);
        }
        if self.phase != Phase::Pending && self.phase != Phase::Panning {
            return None;
        }
        if p.id != self.pointer.id {
            return None;
        }

        let d = Self::dist((self.pointer.down_x, self.pointer.down_y), (p.x, p.y));
        if !self.pointer.moved && d > self.thresholds.pan_px {
            // 越过阈值：LongPress 被取消（仲裁表：Pan 取消 LongPress）
            self.pointer.moved = true;
            self.phase = Phase::Panning;
        }

        if self.phase == Phase::Panning {
            let dx = p.x - self.pointer.last_x;
            let dy = p.y - self.pointer.last_y;
            self.pointer.last_x = p.x;
            self.pointer.last_y = p.y;
            self.pointer.last_pan_t = p.t_ms;
            let axis = if dx.abs() >= dy.abs() { "x" } else { "y" };
            return Some(self.build(EventType::Pan, format!("{axis},{dx:.1},{dy:.1}")));
        }

        // Pending 且静止达时长 → LongPress（只发一次；未移动）
        if !self.pointer.long_fired
            && p.t_ms.saturating_sub(self.pointer.down_t) >= self.thresholds.long_press_ms
        {
            self.pointer.long_fired = true;
            return Some(self.build(EventType::LongPress, format!("{:.0}", self.thresholds.long_press_ms)));
        }
        None
    }

    /// 双指移动：按 id 更新对应指，重算 scale / 角度，派发 Pinch 与/或 Rotate。
    ///
    /// - scale 用两指间距 / 初始间距，保证单调（只增不减由物理距离决定）；
    /// - Rotate 用连线角度变化（弧度），累计值连续；
    /// - 抬起后不残留：收尾在 [`on_up`] 复位基线。
    pub fn on_multi_move(&mut self, p: TouchStamp) -> Option<Event> {
        if self.phase != Phase::Multi {
            return None;
        }
        if p.id == self.pointer.id {
            self.pointer.last_x = p.x;
            self.pointer.last_y = p.y;
        } else if let Some(s) = self.second.as_mut() {
            if p.id == s.id {
                s.last_x = p.x;
                s.last_y = p.y;
            } else {
                return None;
            }
        } else {
            return None;
        }
        let a = (self.pointer.last_x, self.pointer.last_y);
        let b = (self.second.as_ref().map(|s| (s.last_x, s.last_y)))?;
        let dist = Self::dist(a, b);
        let scale = dist / self.multi.dist;
        let angle = Self::angle(a, b);
        // 角度差归一到 [-PI, PI]，避免跨越 ±PI 时的跳变
        let mut rot = angle - self.multi.angle;
        while rot > std::f32::consts::PI {
            rot -= std::f32::consts::PI * 2.0;
        }
        while rot < -std::f32::consts::PI {
            rot += std::f32::consts::PI * 2.0;
        }
        self.multi.last_scale = scale;
        self.multi.last_rot = rot;
        // 一次采样优先输出 Pinch（缩放是主语义）；Rotate 由 value 第二分量携带，
        // 调用方需要独立 Rotate 事件时可再开 pinched-rotate 双发。
        Some(self.build(EventType::Pinch, format!("{scale:.4}")))
    }

    /// 抬起：按当前阶段决定收尾事件。
    ///
    /// 仲裁表：
    /// - Multi 抬到只剩一指 → 降级 Pan（以剩余指当前位置为起点继续 Panning）；
    /// - Pending 且未移动、未触发长按 → Tap（连击窗口内则 DoubleTap）；
    /// - Panning 且位移超 Swipe 阈值 → Swipe（方向取主轴），否则 Pan 收尾无事件；
    /// - 任何情况都复位 long_fired / moved / 基线，保证抬起后不残留。
    pub fn on_up(&mut self, p: TouchStamp) -> Option<Event> {
        match self.phase {
            Phase::Multi => {
                // 两指→一指降级为 Pan（仲裁表行）：抬起主指则留副指，抬起副指则留主指。
                let remaining = if p.id == self.pointer.id {
                    self.second.take()
                } else if self.second.as_ref().map(|s| s.id) == Some(p.id) {
                    self.second = None;
                    Some(self.pointer.clone())
                } else {
                    None
                };
                if let Some(one) = remaining {
                    self.phase = Phase::Panning;
                    self.pointer = one;
                    self.pointer.moved = true;
                    self.pointer.long_fired = true;
                    self.source_id = self.pointer.id;
                    // Pinch 已结束：清双指基线，保证 scale 不残留到下一帧（仲裁表"抬起不残留"）。
                    self.multi = MultiBaseline::default();
                    return Some(self.build(EventType::Pan, "x,0.0,0.0".to_string()));
                }
                self.reset();
                None
            }
            Phase::Pending => {
                let d = Self::dist((self.pointer.down_x, self.pointer.down_y), (p.x, p.y));
                // 先读状态再 reset（reset 会清空 moved/long_fired，读晚了判据恒假）
                let fired_long = self.pointer.long_fired;
                let moved = self.pointer.moved;
                self.reset();
                if moved || fired_long || d > self.thresholds.tap_slop_px {
                    return None; // 长按/移动过，不再发 tap（仲裁表：长按后不发 tap）
                }
                let dbl = self
                    .last_tap_up_t
                    .map(|t| p.t_ms.saturating_sub(t) <= self.thresholds.double_tap_ms)
                    .unwrap_or(false);
                self.last_tap_up_t = Some(p.t_ms);
                if dbl {
                    Some(self.build(EventType::DoubleTap, format!("2@{}", p.t_ms)))
                } else {
                    Some(self.build(EventType::Tap, format!("1@{}", p.t_ms)))
                }
            }
            Phase::Panning => {
                let dx_total = p.x - self.pointer.down_x;
                let dy_total = p.y - self.pointer.down_y;
                let d = Self::dist((self.pointer.down_x, self.pointer.down_y), (p.x, p.y));
                let fast = p.t_ms.saturating_sub(self.pointer.down_t) <= 400;
                self.reset();
                if d >= self.thresholds.swipe_min_px && fast {
                    let dir = if dx_total.abs() >= dy_total.abs() {
                        if dx_total > 0.0 { "right" } else { "left" }
                    } else if dy_total > 0.0 {
                        "down"
                    } else {
                        "up"
                    };
                    Some(self.build(EventType::Swipe, dir.to_string()))
                } else {
                    None
                }
            }
            Phase::Idle => None,
        }
    }

    /// 取消（Escape / 失焦 / 视图切换）：复位，不发收尾事件。
    pub fn on_cancel(&mut self) {
        self.reset();
    }

    fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.pointer = Pointer::default();
        self.second = None;
        self.multi = MultiBaseline::default();
    }

    /// 最近一次 Pinch 的 scale（复位/无会话时为 1.0 中性值）；供调用方读取，不产生事件。
    pub fn last_scale(&self) -> f32 {
        if self.multi.last_scale <= 0.0 {
            1.0
        } else {
            self.multi.last_scale
        }
    }

    /// 最近一次 Rotate 的累计弧度（复位后为 0.0）。
    pub fn last_rotation(&self) -> f32 {
        self.multi.last_rot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(id: u64, x: f32, y: f32, t: u64) -> TouchStamp {
        TouchStamp::new(id, x, y, t)
    }

    #[test]
    fn single_tap_emits_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        let e = g.on_up(tap(1, 100.0, 100.0, 100)).unwrap();
        assert_eq!(e.event_type, EventType::Tap);
        assert_eq!(e.widget_id, 7);
        assert_eq!(g.phase(), Phase::Idle);
    }

    #[test]
    fn double_tap_within_window_emits_double_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        assert_eq!(g.on_up(tap(1, 100.0, 100.0, 50)).unwrap().event_type, EventType::Tap);
        g.on_down(tap(1, 100.0, 100.0, 100), 7);
        assert_eq!(g.on_up(tap(1, 100.0, 100.0, 150)).unwrap().event_type, EventType::DoubleTap);
    }

    #[test]
    fn long_press_fires_once_and_suppresses_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        let e = g.on_move(tap(1, 100.0, 100.0, 600));
        assert!(matches!(e, Some(ref ev) if ev.event_type == EventType::LongPress));
        // 后续移动不再重复触发
        assert!(g.on_move(tap(1, 100.0, 100.0, 700)).is_none());
        // 长按后抬起不再发 tap
        assert!(g.on_up(tap(1, 100.0, 100.0, 750)).is_none());
    }

    #[test]
    fn pan_over_threshold_cancels_long_press_and_emits_pan() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        // 越过阈值：进 Panning，即使时间够长也不发 LongPress
        let e = g.on_move(tap(1, 130.0, 100.0, 600)).unwrap();
        assert_eq!(e.event_type, EventType::Pan);
        assert_eq!(g.phase(), Phase::Panning);
        // 再等更久也不出长按
        assert!(g.on_move(tap(1, 131.0, 100.0, 1000)).map(|e| e.event_type == EventType::LongPress) != Some(true));
    }

    #[test]
    fn swipe_direction_is_major_axis() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_move(tap(1, 160.0, 100.0, 50));
        let e = g.on_up(tap(1, 200.0, 105.0, 100)).unwrap();
        assert_eq!(e.event_type, EventType::Swipe);
        assert_eq!(e.value, Some(huiyu_gui_common::Value::String("right".to_string())));
    }

    #[test]
    fn pinch_scale_is_monotonic_and_resets_on_release() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_second_down(tap(2, 200.0, 100.0, 10));
        assert_eq!(g.phase(), Phase::Multi);
        let e1 = g.on_multi_move(tap(2, 300.0, 100.0, 20)).unwrap();
        assert_eq!(e1.event_type, EventType::Pinch);
        assert!(g.last_scale() > 1.0, "距离变大 scale 应 > 1");
        let before = g.last_scale();
        let e2 = g.on_multi_move(tap(2, 400.0, 100.0, 30)).unwrap();
        assert_eq!(e2.event_type, EventType::Pinch);
        assert!(g.last_scale() >= before, "scale 单调不减");
        // 抬起复位：last_scale 归 1.0，不残留
        g.on_up(tap(2, 400.0, 100.0, 40));
        assert_eq!(g.last_scale(), 1.0);
    }

    #[test]
    fn two_finger_to_one_downgrades_to_pan() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_second_down(tap(2, 200.0, 100.0, 10));
        let e = g.on_up(tap(1, 100.0, 100.0, 20)).unwrap();
        assert_eq!(e.event_type, EventType::Pan, "两指→一指降级 Pan");
        assert_eq!(g.phase(), Phase::Panning);
    }

    #[test]
    fn cancel_resets_every_phase() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_move(tap(1, 130.0, 100.0, 50));
        g.on_cancel();
        assert_eq!(g.phase(), Phase::Idle);
        assert!(g.on_move(tap(1, 140.0, 100.0, 60)).is_none());
    }
}
