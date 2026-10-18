//! M10·档1：PathAnimation 路径动画组件
//! PathAnimation 提供沿声明式路径（SVG path 或预设形状）的平滑动画运动。
//! 位置按弧长均速/缓动推进、可选朝向沿切线。
//!
//! 与 PropertyAnimation 类似，PathAnimation 是非可视组件，由渲染管线帧同步驱动
//! （经 `tick_loading_widgets` 每帧调用）。
//!
//! UI 文件示例：
//! ```ui
//! PathAnimation {
//!     target: "ball"
//!     path: "M 0,0 C 50,-80 150,-80 200,0 L 200,100"
//!     duration: 3000
//!     easing: "ease-in-out"
//!     rotate-along: true
//!     repeat: true
//!     auto-start: true
//! }
//! ```

use crate::component::widget::widget_trait::Widget;
use crate::component::widget::property_animation::{EasingCurve, AnimationPlayState, AnimatableProperty};
use crate::component::widget::path_geom::{PathSource, PathPolyline, build_polyline, point_at_length};

/// 路径动画组件
///
/// 非可视组件，驱动目标 Widget 沿声明式路径运动。
/// 由渲染管线帧同步驱动（tick_loading_widgets 每帧调用）。
pub struct PathAnimation {
    /// 控件 x 坐标（非可视）
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 控件宽度
    pub width: f32,
    /// 控件高度
    pub height: f32,

    // ---- 声明属性 ----
    /// 目标控件的 ui_name（复用 PropertyAnimation 的 target 查名机制）
    pub target: Option<String>,
    /// 路径来源
    pub path_source: PathSource,
    /// 持续时间（毫秒）
    pub duration_ms: u64,
    /// 缓动曲线
    pub easing: EasingCurve,
    /// 朝向是否跟随切线
    pub rotate_along: bool,
    /// 是否循环播放
    pub looping: bool,
    /// 是否自动开始
    pub auto_start: bool,
    /// 动画完成回调名称
    pub on_finished: Option<String>,

    // ---- 运行时状态 ----
    /// 播放状态
    pub state: AnimationPlayState,
    /// 动画开始时间戳（毫秒）
    start_time: u64,
    /// 暂停时已消耗的时间（毫秒）
    elapsed_before_pause: u64,
    /// 当前插值 [0.0, 1.0]
    pub progress: f32,
    /// 当前位置 x（路径坐标）
    pub current_x: f32,
    /// 当前位置 y（路径坐标）
    pub current_y: f32,
    /// 当前角度（度，仅 rotate_along 时有意义）
    pub current_angle_deg: f32,

    // ---- 预计算 ----
    /// 路径折线（构造时一次性展开）
    polyline: PathPolyline,
}

impl PathAnimation {
    /// 从路径源创建 PathAnimation
    pub fn new(path_source: PathSource) -> Self {
        let polyline = build_polyline(&path_source);
        let (sx, sy, _a) = point_at_length(&polyline, 0.0);
        Self {
            x: 0.0, y: 0.0, width: 0.0, height: 0.0,
            target: None,
            path_source,
            duration_ms: 3000,
            easing: EasingCurve::Linear,
            rotate_along: false,
            looping: false,
            auto_start: true,
            on_finished: None,
            state: AnimationPlayState::Stopped,
            start_time: 0,
            elapsed_before_pause: 0,
            progress: 0.0,
            current_x: sx,
            current_y: sy,
            current_angle_deg: 0.0,
            polyline,
        }
    }

    /// 开始播放动画
    pub fn start(&mut self) {
        self.state = AnimationPlayState::Running;
        self.start_time = 0;
        self.elapsed_before_pause = 0;
        self.progress = 0.0;
        let (px, py, _angle) = point_at_length(&self.polyline, 0.0);
        self.current_x = px;
        self.current_y = py;
    }

    /// 停止动画（回到起始状态）
    pub fn stop(&mut self) {
        self.state = AnimationPlayState::Stopped;
        self.progress = 0.0;
        let (px, py, _angle) = point_at_length(&self.polyline, 0.0);
        self.current_x = px;
        self.current_y = py;
        self.current_angle_deg = 0.0;
    }

    /// 暂停动画
    pub fn pause(&mut self) {
        if self.state == AnimationPlayState::Running {
            self.state = AnimationPlayState::Paused;
        }
    }

    /// 恢复动画
    pub fn resume(&mut self) {
        if self.state == AnimationPlayState::Paused {
            self.state = AnimationPlayState::Running;
            self.start_time = 0;
        }
    }

    /// 帧同步驱动，由 tick_loading_widgets 每帧调用。
    /// `now_ms` 为当前时间（毫秒）。
    /// 返回 true 表示位置/角度发生了变化。
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if self.state != AnimationPlayState::Running {
            return false;
        }

        if self.start_time == 0 {
            self.start_time = now_ms;
        }

        let elapsed = now_ms - self.start_time + self.elapsed_before_pause;
        let raw_progress = if self.duration_ms > 0 {
            (elapsed as f32 / self.duration_ms as f32).min(1.0)
        } else {
            1.0
        };

        let eased_progress = self.easing.apply(raw_progress);
        let s = eased_progress * self.polyline.total_length;
        let (px, py, angle_rad) = point_at_length(&self.polyline, s);
        let angle_deg = angle_rad.to_degrees();

        let changed = (px - self.current_x).abs() > 0.001
            || (py - self.current_y).abs() > 0.001
            || (angle_deg - self.current_angle_deg).abs() > 0.01;

        self.current_x = px;
        self.current_y = py;
        self.current_angle_deg = angle_deg;
        self.progress = raw_progress;

        if raw_progress >= 1.0 {
            if self.looping {
                self.start_time = now_ms;
                self.elapsed_before_pause = 0;
                self.progress = 0.0;
            } else {
                self.state = AnimationPlayState::Finished;
            }
        }

        changed
    }

    /// 是否正在运行
    pub fn is_running(&self) -> bool {
        self.state == AnimationPlayState::Running
    }

    /// 是否已完成
    pub fn is_finished(&self) -> bool {
        self.state == AnimationPlayState::Finished
    }

    /// 获取当前帧要应用的属性变更列表（供 tick_loading_widgets 收集）
    pub fn current_changes(&self) -> Vec<(AnimatableProperty, f32)> {
        let mut changes = Vec::with_capacity(if self.rotate_along { 3 } else { 2 });
        changes.push((AnimatableProperty::PathPositionX, self.current_x));
        changes.push((AnimatableProperty::PathPositionY, self.current_y));
        if self.rotate_along {
            changes.push((AnimatableProperty::PathRotation, self.current_angle_deg));
        }
        changes
    }
}

impl Widget for PathAnimation {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // PathAnimation 是非可视组件，不渲染任何内容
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
}
