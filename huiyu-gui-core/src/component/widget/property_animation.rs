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
    pub fn from_dsl(s: &str) -> Option<Self> {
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
///
/// 具名变体走各自**专用通路**（几何 anim_rects、透明度 per-id 表、Scene3D 实体字段、
/// PathAnimation 内部槽位）；未具名的属性名一律收进 [`AnimatableProperty::CustomAttr`]，
/// 经 `Widget::set_attr` 通用数值通路落值——即 `property:` 接受**任意数值属性名**。
/// 因含堆字段，本枚举不再是 `Copy`，按引用传递处请 `clone()`。
#[derive(Clone, PartialEq, Debug)]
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
    /// 3D 实体世界坐标 X（需配合 `target: "<Scene3D id>"` + `entity: "<name>"`）
    PositionX,
    /// 3D 实体世界坐标 Y
    PositionY,
    /// 3D 实体世界坐标 Z
    PositionZ,
    /// 3D 实体均匀缩放（写入 `EntityDesc::scale`）
    Scale,
    /// 3D 实体固定欧拉转角（度，写入 `EntityDesc::rotation_offset`，与 auto-rotate 叠加）
    Rotate,
    /// PathAnimation 沿路径的 x 坐标
    PathPositionX,
    /// PathAnimation 沿路径的 y 坐标
    PathPositionY,
    /// PathAnimation 沿路径的切线角度（度）
    PathRotation,
    /// **任意数值属性**：按属性名（归一为小写）经 `Widget::set_attr(name, 当前帧值)` 写回
    /// 目标控件。与 BehaviorAnimation 的 Custom 通路同一把尺；目标控件不认识该属性时
    /// 由其 `set_attr` 自然 no-op，不再让整条动画声明被静默丢弃。典型用点：
    /// `property: "scroll-offset-x"`（平滑滚到某列）、`property: "max-lines"` 等。
    CustomAttr(String),
}

impl AnimatableProperty {
    pub fn from_dsl(s: &str) -> Option<Self> {
        let t = s.trim();
        if t.is_empty() {
            return None;
        }
        match t.to_lowercase().as_str() {
            "x" => Some(AnimatableProperty::X),
            "y" => Some(AnimatableProperty::Y),
            "width" | "w" => Some(AnimatableProperty::Width),
            "height" | "h" => Some(AnimatableProperty::Height),
            "opacity" | "alpha" => Some(AnimatableProperty::Opacity),
            // Scene3D 实体变换（别名包含大小写不敏感 + 常见写法）
            "position-x" | "position_x" | "px" => Some(AnimatableProperty::PositionX),
            "position-y" | "position_y" | "py" => Some(AnimatableProperty::PositionY),
            "position-z" | "position_z" | "pz" => Some(AnimatableProperty::PositionZ),
            "scale" => Some(AnimatableProperty::Scale),
            "rotate" | "rotation" | "rotation-offset" | "rotation_offset" => Some(AnimatableProperty::Rotate),
            // 路径动画内部属性（由 PathAnimation 组件直接设置，不通过 DSL 字符串解析）
            "path-x" => Some(AnimatableProperty::PathPositionX),
            "path-y" => Some(AnimatableProperty::PathPositionY),
            "path-rotation" => Some(AnimatableProperty::PathRotation),
            // 其余属性名一律按「任意数值属性」收编（归一为小写）：
            // 经 set_attr 通用通路落值，具名变体保不住的特殊路由（anim_rects 覆盖矩形、
            // 透明度表、Scene3D 实体字段）不参与，控件自身如何消费由其 set_attr 决定。
            _ => Some(AnimatableProperty::CustomAttr(t.to_lowercase())),
        }
    }

    /// 判定当前属性是否为 Scene3D 实体变换属性。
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
    /// Scene3D 内目标实体名（`entity: "ball"`），仅当 `property.is_entity3d()`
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
        match &self.property {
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
                // 改口：透明度**不在这里**落。它不是控件字段，而是渲染层作用域 ⇒
                // 由注册表的 `prop_changes` 消费腿（widget_trait.rs 的 `AnimatableProperty::Opacity`
                // 臂）换算后写全局唯一真源 `set_widget_alpha_own`。本方法只承担几何/路径类目标，
                // 若在此再写一遍会与渲染层 `push_alpha` 相乘 ⇒ 双暗。
            }
            // 任意数值属性：经 Widget::set_attr 按名写回（与 BehaviorAnimation 的 Custom
            // 通路同款）。目标控件不认识该属性时由其 set_attr 自然 no-op。
            AnimatableProperty::CustomAttr(attr_name) => {
                widget.set_attr(attr_name.as_str(), &format!("{}", self.current_value));
            }
            // Scene3D 实体变换由路由侧（widget_trait.rs / scrollview.rs）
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

// ============================= 通用补间值模型（仅供状态过渡 / 隐式动画复用）=============================
//
// 既有 DSL `PropertyAnimation { from/to/... }` 走的是 `f32` 几何/路径/3D 通路（逐字不变），
// 本段新增一个**内部轻量**的值模型，让  的状态过渡（`VisualStateTransition`）与隐式动画
// （`ImplicitAnimation`）能对「任意数值属性」与「颜色属性」共用同一套 `EasingCurve` + 时间轴插值，
// 而不新造可视件、不改公开动画组件语义。执行仍以注册表内的 `active_tweens` 承载（复用 tick 思路）。

/// 补间可承载的值——纯数值 或 RGBA（逐通道，各分量归一 0.0~1.0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TweenValue {
    /// 数值属性（x/y/width/height 及任意可 `set_attr` 的数值）。
    Num(f32),
    /// 颜色属性（`*-color`/`background` 等），逐通道线性插值。
    Rgba([f32; 4]),
}

impl TweenValue {
    /// 在 `self`→`target` 间按缓动后进度 `e`（∈`0,1`）插值。
    /// 双方类型不一致时保守返回 `target`（不 panic；类型由属性名判定，正常路径必同型）。
    pub fn lerp(&self, target: &TweenValue, e: f32) -> TweenValue {
        match (self, target) {
            (TweenValue::Num(a), TweenValue::Num(b)) => TweenValue::Num(a + (b - a) * e),
            (TweenValue::Rgba(a), TweenValue::Rgba(b)) => {
                let mut out = [0.0f32; 4];
                for i in 0..4 {
                    out[i] = a[i] + (b[i] - a[i]) * e;
                }
                TweenValue::Rgba(out)
            }
            _ => *target,
        }
    }

    /// 把插值结果格式化成 `set_attr` 可消费的字符串：数值走 `{}`，颜色走 `#rrggbb`（带透明度时 `#rrggbbaa`）。
    pub fn to_attr_string(&self) -> String {
        match self {
            TweenValue::Num(v) => format!("{}", v),
            TweenValue::Rgba(c) => {
                let ch = |x: f32| (x * 255.0).round().clamp(0.0, 255.0) as u8;
                let (r, g, b, a) = (ch(c[0]), ch(c[1]), ch(c[2]), ch(c[3]));
                if a == 255 {
                    format!("#{:02x}{:02x}{:02x}", r, g, b)
                } else {
                    format!("#{:02x}{:02x}{:02x}{:02x}", r, g, b, a)
                }
            }
        }
    }
}

/// 把 `set_attr` 侧的字符串按属性值类型解析为 `TweenValue`。
///
/// - 颜色（`AttrKind::Color`）走框架唯一颜色口 [`crate::ui::builder::parse_color`]（含 `#rgb`/
///   `#rrggbb`/`#rrggbbaa`/命名色），失败即返回 `None`（调用方落「立即赋值」，不补间）。
/// - 其余尝试按数值解析：**剥离可选单位后缀**（`px`/`hx`/`dp`/`pt`/`%`）后取前导数字
///   （覆盖 DSL 字面量 `400px`、基态回读值等带单位形态）；不可解析者（文本/枚举/布尔）
///   返回 `None` ⇒ 交调用方立即赋值。
pub fn parse_tween_value(attr_kind: crate::catalog::AttrKind, s: &str) -> Option<TweenValue> {
    if matches!(attr_kind, crate::catalog::AttrKind::Color) {
        let c = crate::ui::builder::parse_color(s)?;
        return Some(TweenValue::Rgba([
            c.red as f32 / 255.0,
            c.green as f32 / 255.0,
            c.blue as f32 / 255.0,
            c.alpha as f32 / 255.0,
        ]));
    }
    // 数值：取前导 `[+-]?数字/小数点` 片段，天然剥掉尾部单位字母/`%` 与前置空白。
    let t = s.trim();
    let end = t
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(t.len());
    let num = &t[..end];
    if num.is_empty() {
        return None;
    }
    num.parse::<f32>().ok().map(TweenValue::Num)
}

/// AnimatableProperty 新增 3D 变体的 from_str / is_entity3d 行为测试。
#[cfg(test)]
mod e1_tests {
    use super::AnimatableProperty as AP;

    #[test]
    fn legacy_2d_names_still_parse() {
        // 回归：X/Y/W/H/Opacity 保留旧名不变。
        assert_eq!(AP::from_dsl("x"), Some(AP::X));
        assert_eq!(AP::from_dsl("y"), Some(AP::Y));
        assert_eq!(AP::from_dsl("width"), Some(AP::Width));
        assert_eq!(AP::from_dsl("w"), Some(AP::Width));
        assert_eq!(AP::from_dsl("height"), Some(AP::Height));
        assert_eq!(AP::from_dsl("h"), Some(AP::Height));
        assert_eq!(AP::from_dsl("opacity"), Some(AP::Opacity));
        assert_eq!(AP::from_dsl("alpha"), Some(AP::Opacity));
    }

    #[test]
    fn new_3d_names_parse() {
        // 3D 实体变换属性名，支持 -/_ 分隔与简写 px/py/pz。
        assert_eq!(AP::from_dsl("position-x"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("position_x"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("px"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("position-y"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("py"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("position-z"), Some(AP::PositionZ));
        assert_eq!(AP::from_dsl("pz"), Some(AP::PositionZ));
        assert_eq!(AP::from_dsl("scale"), Some(AP::Scale));
        assert_eq!(AP::from_dsl("rotate"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation-offset"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation_offset"), Some(AP::Rotate));
        // 大小写不敏感
        assert_eq!(AP::from_dsl("Position-Y"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("SCALE"), Some(AP::Scale));
    }

    #[test]
    fn unknown_names_become_custom_attr() {
        // 空串仍拒绝（保持默认 X，不吞掉整条声明却也无从落值）。
        assert_eq!(AP::from_dsl(""), None);
        assert_eq!(AP::from_dsl("   "), None);
        // 未具名属性名一律收编为 CustomAttr（归一为小写），不再整条静默丢弃。
        assert_eq!(AP::from_dsl("bogus"), Some(AP::CustomAttr("bogus".into())));
        assert_eq!(
            AP::from_dsl("Scroll-Offset-X"),
            Some(AP::CustomAttr("scroll-offset-x".into()))
        );
        // 未带轴后缀的 "position" 不再拒绝：按通用属性落 set_attr，
        // Scene3D 不认识即 no-op（ DSL 写错时表现为动画空转而非被吞）。
        assert_eq!(AP::from_dsl("position"), Some(AP::CustomAttr("position".into())));
        assert!(!AP::CustomAttr("stroke-width".into()).is_entity3d());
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

/// `TweenValue` 颜色逐通道插值端点/中值 + `parse_tween_value` 行为测试。
#[cfg(test)]
mod m26_tween_tests {
    use super::*;
    use crate::catalog::AttrKind;

    #[test]
    fn num_lerp_endpoints_and_mid() {
        let a = TweenValue::Num(0.0);
        let b = TweenValue::Num(100.0);
        assert_eq!(a.lerp(&b, 0.0), TweenValue::Num(0.0));
        assert_eq!(a.lerp(&b, 1.0), TweenValue::Num(100.0));
        assert_eq!(a.lerp(&b, 0.5), TweenValue::Num(50.0));
    }

    #[test]
    fn rgba_lerp_is_per_channel() {
        // 黑 → 白，中值应逐通道 = 0.5。
        let black = TweenValue::Rgba([0.0, 0.0, 0.0, 1.0]);
        let white = TweenValue::Rgba([1.0, 1.0, 1.0, 1.0]);
        let mid = black.lerp(&white, 0.5);
        if let TweenValue::Rgba(c) = mid {
            for (i, &ch) in c.iter().enumerate().take(3) {
                assert!((ch - 0.5).abs() < 1e-5, "通道 {} 中值应 0.5，实际 {}", i, ch);
            }
            assert!((c[3] - 1.0).abs() < 1e-5);
        } else {
            panic!("应为 Rgba");
        }
    }

    #[test]
    fn parse_color_and_roundtrip_format() {
        let red = parse_tween_value(AttrKind::Color, "#ff0000").unwrap();
        assert_eq!(red, TweenValue::Rgba([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(red.to_attr_string(), "#ff0000");
        // 命名色也走同一口。
        let blue = parse_tween_value(AttrKind::Color, "blue").unwrap();
        assert_eq!(blue.to_attr_string(), "#0000ff");
    }

    #[test]
    fn parse_number_and_reject_non_numeric() {
        assert_eq!(parse_tween_value(AttrKind::Length, "120"), Some(TweenValue::Num(120.0)));
        assert_eq!(parse_tween_value(AttrKind::Number, "0.5"), Some(TweenValue::Num(0.5)));
        // 带单位后缀（DSL 字面量 / 基态回读常见）⇒ 剥离单位后取数值。
        assert_eq!(parse_tween_value(AttrKind::Length, "400px"), Some(TweenValue::Num(400.0)));
        assert_eq!(parse_tween_value(AttrKind::Percent, "50%"), Some(TweenValue::Num(50.0)));
        // 文本/非数值 ⇒ None（交调用方立即赋值）。
        assert_eq!(parse_tween_value(AttrKind::Text, "hello"), None);
        // 非法颜色串 ⇒ None。
        assert_eq!(parse_tween_value(AttrKind::Color, "not-a-color"), None);
    }

    #[test]
    fn mismatched_kinds_fall_back_to_target() {
        let a = TweenValue::Num(1.0);
        let b = TweenValue::Rgba([0.0, 0.0, 0.0, 1.0]);
        // 类型不一致（异常路径）⇒ 保守取 target、不 panic。
        assert_eq!(a.lerp(&b, 0.3), b);
    }
}
