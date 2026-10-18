//! 属性动画模块
//! PropertyAnimation 提供对 Widget 属性的平滑动画过渡。
//! 支持从 `from` 值到 `to` 值的动画，可指定持续时间（duration）和缓动曲线（easing）。
//!
//! 与 FrameAnimation 类似，PropertyAnimation 是非可视组件，由渲染管线帧同步驱动。
//!
//! UI 文件示例：
//! ```ui
//! PropertyAnimation {
//!     target: "myButton"
//!     property: "x"
//!     from: 0
//!     to: 200
//!     duration: 500
//!     easing: "ease-in-out"
//!     running: true
//!     @finished: "on_anim_finished"
//! }
//! ```

use crate::component::widget::widget_trait::Widget;

/// 缓动曲线类型
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EasingCurve {
    /// 线性（匀速）
    Linear,
    /// 缓入（先慢后快）
    EaseIn,
    /// 缓出（先快后慢）
    EaseOut,
    /// 缓入缓出（先慢-中快-后慢）
    EaseInOut,
    /// 弹性缓出
    OutBounce,
    /// 弹性缓入缓出
    InOutCubic,
}

impl EasingCurve {
    /// 应用缓动函数，输入 t ∈ [0, 1]，输出 ∈ [0, 1]
    pub fn apply(&self, t: f32) -> f32 {
        match self {
            EasingCurve::Linear => t,
            EasingCurve::EaseIn => t * t,
            EasingCurve::EaseOut => t * (2.0 - t),
            EasingCurve::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    -1.0 + (4.0 - 2.0 * t) * t
                }
            }
            EasingCurve::OutBounce => {
                if t < 1.0 / 2.75 {
                    7.5625 * t * t
                } else if t < 2.0 / 2.75 {
                    let t = t - 1.5 / 2.75;
                    7.5625 * t * t + 0.75
                } else if t < 2.5 / 2.75 {
                    let t = t - 2.25 / 2.75;
                    7.5625 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / 2.75;
                    7.5625 * t * t + 0.984375
                }
            }
            EasingCurve::InOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    let t2 = -2.0 * t + 2.0;
                    1.0 - t2 * t2 * t2 / 2.0
                }
            }
        }
    }

    /// 从字符串解析缓动曲线类型
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "linear" => Some(EasingCurve::Linear),
            "ease-in" | "easein" => Some(EasingCurve::EaseIn),
            "ease-out" | "easeout" => Some(EasingCurve::EaseOut),
            "ease-in-out" | "easeinout" => Some(EasingCurve::EaseInOut),
            "out-bounce" | "outbounce" => Some(EasingCurve::OutBounce),
            "in-out-cubic" | "inoutcubic" => Some(EasingCurve::InOutCubic),
            _ => None,
        }
    }
}

/// 可动画化的属性名称
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimatableProperty {
    /// x 坐标
    X,
    /// y 坐标
    Y,
    /// 宽度
    Width,
    /// 高度
    Height,
    /// 透明度 (0.0 ~ 1.0)
    Opacity,
    /// M8·E1：3D 实体世界坐标 X（需配合 `target: "<Scene3D id>"` + `entity: "<name>"`）
    PositionX,
    /// M8·E1：3D 实体世界坐标 Y
    PositionY,
    /// M8·E1：3D 实体世界坐标 Z
    PositionZ,
    /// M8·E1：3D 实体均匀缩放（写入 `EntityDesc::scale`）
    Scale,
    /// M8·E1：3D 实体固定欧拉转角（度，写入 `EntityDesc::rotation_offset`，与 auto-rotate 叠加）
    Rotate,
    /// M10：PathAnimation 沿路径的 x 坐标
    PathPositionX,
    /// M10：PathAnimation 沿路径的 y 坐标
    PathPositionY,
    /// M10：PathAnimation 沿路径的切线角度（度）
    PathRotation,
}

impl AnimatableProperty {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "x" => Some(AnimatableProperty::X),
            "y" => Some(AnimatableProperty::Y),
            "width" | "w" => Some(AnimatableProperty::Width),
            "height" | "h" => Some(AnimatableProperty::Height),
            "opacity" | "alpha" => Some(AnimatableProperty::Opacity),
            // M8·E1：Scene3D 实体变换（别名包含大小写不敏感 + 常见写法）
            "position-x" | "position_x" | "px" => Some(AnimatableProperty::PositionX),
            "position-y" | "position_y" | "py" => Some(AnimatableProperty::PositionY),
            "position-z" | "position_z" | "pz" => Some(AnimatableProperty::PositionZ),
            "scale" => Some(AnimatableProperty::Scale),
            "rotate" | "rotation" | "rotation-offset" | "rotation_offset" => Some(AnimatableProperty::Rotate),
            // M10：路径动画内部属性（由 PathAnimation 组件直接设置，不通过 DSL 字符串解析）
            "path-x" => Some(AnimatableProperty::PathPositionX),
            "path-y" => Some(AnimatableProperty::PathPositionY),
            "path-rotation" => Some(AnimatableProperty::PathRotation),
            _ => None,
        }
    }

    /// M8·E1：判定当前属性是否为 Scene3D 实体变换属性。
    /// 路由侧顶层 `tick_loading_widgets` 与 ScrollView `tick_animations` 共用，
    /// 命中时不走 set_position/set_size/anim_rects 而是直接写入实体字段。
    pub fn is_entity3d(&self) -> bool {
        matches!(
            self,
            AnimatableProperty::PositionX
                | AnimatableProperty::PositionY
                | AnimatableProperty::PositionZ
                | AnimatableProperty::Scale
                | AnimatableProperty::Rotate
        )
    }
}

/// 属性动画播放状态
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimationPlayState {
    /// 停止
    Stopped,
    /// 播放中
    Running,
    /// 暂停
    Paused,
    /// 已完成
    Finished,
}

/// 属性动画组件
///
/// 非可视组件，对目标 Widget 的指定属性进行平滑动画过渡。
/// 由渲染管线帧同步驱动。
pub struct PropertyAnimation {
    /// 控件 x 坐标（非可视）
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 控件宽度
    pub width: f32,
    /// 控件高度
    pub height: f32,

    // ---- 动画目标 ----
    /// 目标控件的 ui_name
    pub target: Option<String>,
    /// 要动画化的属性
    pub property: AnimatableProperty,
    /// M8·E1：Scene3D 内目标实体名（`entity: "ball"`），仅当 `property.is_entity3d()`
    /// 时生效；为 None 或空串时路由侧回退为隐式实体 index 0。
    pub entity: Option<String>,

    // ---- 动画参数 ----
    /// 起始值
    pub from: f32,
    /// 结束值
    pub to: f32,
    /// 持续时间（毫秒）
    pub duration_ms: u64,
    /// 缓动曲线
    pub easing: EasingCurve,
    /// 是否循环播放
    pub looping: bool,
    /// 是否反向（to → from）
    pub reverse: bool,
    /// 是否自动开始
    pub auto_start: bool,

    // ---- 运行时状态 ----
    /// 播放状态
    pub state: AnimationPlayState,
    /// 动画开始时间戳（毫秒）
    start_time: u64,
    /// 暂停时已消耗的时间（毫秒）
    elapsed_before_pause: u64,
    /// 当前插值 [0.0, 1.0]
    pub progress: f32,
    /// 当前属性值
    pub current_value: f32,

    // ---- 回调 ----
    /// 动画完成回调名称
    pub on_finished: Option<String>,
}

impl PropertyAnimation {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            target: None,
            property: AnimatableProperty::X,
            entity: None,
            from: 0.0,
            to: 100.0,
            duration_ms: 300,
            easing: EasingCurve::Linear,
            looping: false,
            reverse: false,
            auto_start: false,
            state: AnimationPlayState::Stopped,
            start_time: 0,
            elapsed_before_pause: 0,
            progress: 0.0,
            current_value: 0.0,
            on_finished: None,
        }
    }

    /// 开始播放动画
    pub fn start(&mut self) {
        self.state = AnimationPlayState::Running;
        self.start_time = 0;
        self.elapsed_before_pause = 0;
        self.progress = 0.0;
        let (from, _to) = if self.reverse { (self.to, self.from) } else { (self.from, self.to) };
        self.current_value = from;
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
            self.start_time = 0; // 重置计时，elapsed_before_pause 保留已消耗时间
        }
    }

    /// 停止动画（回到起始状态）
    pub fn stop(&mut self) {
        self.state = AnimationPlayState::Stopped;
        self.progress = 0.0;
        self.current_value = if self.reverse { self.to } else { self.from };
    }

    /// 帧同步驱动，由 tick_loading_widgets 每帧调用
    /// `now_ms` 为当前时间（毫秒）
    /// 返回 true 表示属性值发生了变化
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
        let (from, to) = if self.reverse { (self.to, self.from) } else { (self.from, self.to) };
        let new_value = from + (to - from) * eased_progress;

        let changed = (new_value - self.current_value).abs() > 0.001;
        self.current_value = new_value;
        self.progress = raw_progress;

        if raw_progress >= 1.0 {
            if self.looping {
                // 循环：重置
                self.start_time = now_ms;
                self.elapsed_before_pause = 0;
                self.progress = 0.0;
            } else {
                self.state = AnimationPlayState::Finished;
                self.current_value = to;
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

    /// 将当前值应用到目标 Widget
    pub fn apply_to_widget(&self, widget: &mut Box<dyn Widget>) {
        match self.property {
            AnimatableProperty::X => {
                let (_, y) = widget.get_position();
                widget.set_position(self.current_value, y);
            }
            AnimatableProperty::Y => {
                let (x, _) = widget.get_position();
                widget.set_position(x, self.current_value);
            }
            AnimatableProperty::Width => {
                let (_, h) = widget.get_size();
                widget.set_size(self.current_value, h);
            }
            AnimatableProperty::Height => {
                let (w, _) = widget.get_size();
                widget.set_size(w, self.current_value);
            }
            AnimatableProperty::Opacity => {
                // TODO: Widget trait 暂不支持 opacity，预留
            }
            // M8·E1：Scene3D 实体变换由路由侧（widget_trait.rs / scrollview.rs）
            // 直接写实体字段，不经过本方法（目标不是 Box<dyn Widget> 的几何 API）。
            _ => {}
        }
    }
}

impl Widget for PropertyAnimation {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // PropertyAnimation 是非可视组件，不渲染任何内容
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

/// M8·E1：AnimatableProperty 新增 3D 变体的 from_str / is_entity3d 行为测试。
#[cfg(test)]
mod e1_tests {
    use super::AnimatableProperty as AP;

    #[test]
    fn legacy_2d_names_still_parse() {
        // 回归：X/Y/W/H/Opacity 保留旧名不变。
        assert_eq!(AP::from_str("x"), Some(AP::X));
        assert_eq!(AP::from_str("y"), Some(AP::Y));
        assert_eq!(AP::from_str("width"), Some(AP::Width));
        assert_eq!(AP::from_str("w"), Some(AP::Width));
        assert_eq!(AP::from_str("height"), Some(AP::Height));
        assert_eq!(AP::from_str("h"), Some(AP::Height));
        assert_eq!(AP::from_str("opacity"), Some(AP::Opacity));
        assert_eq!(AP::from_str("alpha"), Some(AP::Opacity));
    }

    #[test]
    fn new_3d_names_parse() {
        // 3D 实体变换属性名，支持 -/_ 分隔与简写 px/py/pz。
        assert_eq!(AP::from_str("position-x"), Some(AP::PositionX));
        assert_eq!(AP::from_str("position_x"), Some(AP::PositionX));
        assert_eq!(AP::from_str("px"), Some(AP::PositionX));
        assert_eq!(AP::from_str("position-y"), Some(AP::PositionY));
        assert_eq!(AP::from_str("py"), Some(AP::PositionY));
        assert_eq!(AP::from_str("position-z"), Some(AP::PositionZ));
        assert_eq!(AP::from_str("pz"), Some(AP::PositionZ));
        assert_eq!(AP::from_str("scale"), Some(AP::Scale));
        assert_eq!(AP::from_str("rotate"), Some(AP::Rotate));
        assert_eq!(AP::from_str("rotation"), Some(AP::Rotate));
        assert_eq!(AP::from_str("rotation-offset"), Some(AP::Rotate));
        assert_eq!(AP::from_str("rotation_offset"), Some(AP::Rotate));
        // 大小写不敏感
        assert_eq!(AP::from_str("Position-Y"), Some(AP::PositionY));
        assert_eq!(AP::from_str("SCALE"), Some(AP::Scale));
    }

    #[test]
    fn unknown_name_returns_none() {
        assert_eq!(AP::from_str(""), None);
        assert_eq!(AP::from_str("bogus"), None);
        assert_eq!(AP::from_str("position"), None, "未带轴后缀 → 拒绝");
    }

    #[test]
    fn is_entity3d_partitions_correctly() {
        assert!(!AP::X.is_entity3d());
        assert!(!AP::Y.is_entity3d());
        assert!(!AP::Width.is_entity3d());
        assert!(!AP::Height.is_entity3d());
        assert!(!AP::Opacity.is_entity3d());
        assert!(AP::PositionX.is_entity3d());
        assert!(AP::PositionY.is_entity3d());
        assert!(AP::PositionZ.is_entity3d());
        assert!(AP::Scale.is_entity3d());
        assert!(AP::Rotate.is_entity3d());
    }
}
