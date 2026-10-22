//! M10·档4：BehaviorAnimation 行为联动动画
//! BehaviorAnimation 声明式地把「驱动源控件」的某个采集量（滚动偏移 / 拖动位移 / 值）
//! 经区间映射 + 缓动曲线，驱动「目标控件」的某个属性（高度/宽度/位置/透明度）。
//!
//! 典型场景：ScrollView 滚动偏移驱动顶栏高度折叠。
//!
//! 与 PropertyAnimation/PathAnimation 一样是非可视组件，但它是**每帧轮询**驱动：
//! 帧同步时读取源控件当前值 → 映射 → 应用到目标控件（仅当值变化才标脏，避免全量重绘）。
//!
//! UI 文件示例：
//! ```ui
//! BehaviorAnimation {
//!     source: "main_scroll"          // 驱动源控件 id
//!     source-property: "scroll-y"    // 采集量：scroll-y / scroll-x / value / x / y / width / height / rotation
//!     source-range: 0..200           // 映射输入区间（"a..b" 或 "a,b"）
//!     target: "header"               // 被驱动控件 id
//!     target-property: "height"      // 输出属性：x/y/width/height/opacity，或**任意数值属性名**
//!                                    //   （rotation/value/font-size/border-radius 等，经 Widget::set_attr 写回）
//!     target-range: 48..120          // 映射输出区间
//!     curve: "linear"                // 缓动修正（EasingCurve，默认 linear）
//! }
//! ```

use crate::component::widget::widget_trait::Widget;
use crate::component::widget::property_animation::EasingCurve;

/// 采集源属性（读取驱动控件的某个当前量）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceProperty {
    /// ScrollView 纵向滚动偏移
    ScrollY,
    /// ScrollView 横向滚动偏移
    ScrollX,
    /// Slider / Progress 等控件的 value
    Value,
    /// 控件自身 x 位置
    PositionX,
    /// 控件自身 y 位置
    PositionY,
    /// 控件当前宽度（几何采集量）
    Width,
    /// 控件当前高度（几何采集量）
    Height,
    /// 控件旋转角度（度，采集量）
    Rotation,
}

impl SourceProperty {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "scroll-y" | "scrolly" | "scroll_offset" | "scroll-offset" => Some(SourceProperty::ScrollY),
            "scroll-x" | "scrollx" => Some(SourceProperty::ScrollX),
            "value" => Some(SourceProperty::Value),
            "x" | "position-x" => Some(SourceProperty::PositionX),
            "y" | "position-y" => Some(SourceProperty::PositionY),
            "width" => Some(SourceProperty::Width),
            "height" => Some(SourceProperty::Height),
            "rotation" | "rotate" => Some(SourceProperty::Rotation),
            _ => None,
        }
    }
}

/// 目标输出属性（写入被驱动控件的某个属性）
///
/// 除内置的几何/透明度属性外，`Custom` 承载**任意数值属性名**（如 `rotation`、`value`、
/// `font-size`、`border-radius` 等），写回时经 [`crate::component::widget::widget_trait::Widget::set_attr`]
/// 按名分发到目标组件自身的属性层，使 BehaviorAnimation 可联动「所有区间范围值属性」。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetProperty {
    X,
    Y,
    Width,
    Height,
    Opacity,
    /// 任意数值属性：按 DSL 属性名写回目标控件（Widget::set_attr / 模板属性回写）。
    Custom(String),
}

impl TargetProperty {
    pub fn from_str(s: &str) -> Option<Self> {
        let raw = s.trim();
        if raw.is_empty() {
            return None;
        }
        match raw.to_lowercase().as_str() {
            "x" => Some(TargetProperty::X),
            "y" => Some(TargetProperty::Y),
            "width" => Some(TargetProperty::Width),
            "height" => Some(TargetProperty::Height),
            "opacity" | "alpha" => Some(TargetProperty::Opacity),
            // 其余一律视为任意数值属性名（保留原样大小写与 kebab-case，交由组件 set_attr 精确匹配）
            _ => Some(TargetProperty::Custom(raw.to_string())),
        }
    }

    /// 是否为需保留「模板属性回写 + 重排」的几何属性（Width/Height）。
    pub fn is_geometry_reflow(&self) -> bool {
        matches!(self, TargetProperty::Width | TargetProperty::Height)
    }
}

/// 行为联动动画组件（非可视）
pub struct BehaviorAnimation {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 驱动源控件的 ui_name / binding
    pub source: Option<String>,
    /// 采集量
    pub source_property: SourceProperty,
    /// 映射输入区间 [lo, hi]
    pub source_range: (f32, f32),

    /// 被驱动控件的 ui_name / binding
    pub target: Option<String>,
    /// 输出属性
    pub target_property: TargetProperty,
    /// 映射输出区间 [lo, hi]
    pub target_range: (f32, f32),

    /// 缓动曲线（默认线性）
    pub curve: EasingCurve,

    /// 上一次应用的目标值（用于变化检测，避免无谓标脏）
    pub last_target_value: f32,
}

impl BehaviorAnimation {
    pub fn new() -> Self {
        Self {
            x: 0.0, y: 0.0, width: 0.0, height: 0.0,
            source: None,
            source_property: SourceProperty::ScrollY,
            source_range: (0.0, 1.0),
            target: None,
            target_property: TargetProperty::Height,
            target_range: (0.0, 1.0),
            curve: EasingCurve::Linear,
            last_target_value: f32::NAN,
        }
    }

    /// 解析源区间字符串："a..b" 或 "a,b" → (a, b)
    pub fn parse_range(s: &str) -> Option<(f32, f32)> {
        let (a, b) = if let Some(idx) = s.find("..") {
            (&s[..idx], &s[idx + 2..])
        } else if let Some(idx) = s.find(',') {
            (&s[..idx], &s[idx + 1..])
        } else {
            return None;
        };
        let lo: f32 = a.trim().parse().ok()?;
        let hi: f32 = b.trim().parse().ok()?;
        Some((lo, hi))
    }

    /// 核心映射：给定采集到的源值，缓动后返回目标属性值。
    /// `target_value = t0 + curve((v - s0) / (s1 - s0)) * (t1 - t0)`，输入先钳制到 [0,1]。
    pub fn resolve(&self, source_val: f32) -> f32 {
        let (s0, s1) = self.source_range;
        let span = s1 - s0;
        let t = if span.abs() > f32::EPSILON {
            ((source_val - s0) / span).clamp(0.0, 1.0)
        } else {
            if source_val >= s1 { 1.0 } else { 0.0 }
        };
        let eased = self.curve.apply(t);
        let (t0, t1) = self.target_range;
        t0 + (t1 - t0) * eased
    }

    /// 与上次应用值比较，判断是否需要刷新目标（含首次 NAN）。
    pub fn needs_apply(&self, new_val: f32) -> bool {
        self.last_target_value.is_nan() || (new_val - self.last_target_value).abs() > 0.01
    }
}

impl Default for BehaviorAnimation {
    fn default() -> Self {
        Self::new()
    }
}

/// 从驱动控件读取指定采集量的当前值。无法识别时回退到几何位置。
pub fn read_source_value(widget: &dyn Widget, prop: SourceProperty) -> f32 {
    match prop {
        SourceProperty::ScrollY => {
            if let Some(sv) = widget.as_any()
                .downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                return sv.scroll_offset;
            }
            widget.get_position().1
        }
        SourceProperty::ScrollX => {
            if let Some(sv) = widget.as_any()
                .downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                return sv.scroll_offset_x;
            }
            widget.get_position().0
        }
        SourceProperty::Value => {
            if let Some(sl) = widget.as_any()
                .downcast_ref::<crate::component::widget::slider::Slider>() {
                return sl.value;
            }
            if let Some(pg) = widget.as_any()
                .downcast_ref::<crate::component::widget::progress::Progress>() {
                return pg.value;
            }
            0.0
        }
        SourceProperty::PositionX => widget.get_position().0,
        SourceProperty::PositionY => widget.get_position().1,
        SourceProperty::Width => widget.get_size().0,
        SourceProperty::Height => widget.get_size().1,
        SourceProperty::Rotation => widget.get_rotation(),
    }
}

impl Widget for BehaviorAnimation {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // 非可视组件，不渲染任何内容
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_range_double_dot() {
        assert_eq!(BehaviorAnimation::parse_range("0..200"), Some((0.0, 200.0)));
    }

    #[test]
    fn parse_range_comma() {
        assert_eq!(BehaviorAnimation::parse_range("48, 120"), Some((48.0, 120.0)));
    }

    #[test]
    fn parse_range_invalid() {
        assert_eq!(BehaviorAnimation::parse_range("abc"), None);
    }

    #[test]
    fn resolve_linear_midpoint() {
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 200.0);
        ba.target_range = (48.0, 120.0);
        ba.curve = EasingCurve::Linear;
        // 源 100 → t=0.5 → 48 + 0.5*72 = 84
        assert!((ba.resolve(100.0) - 84.0).abs() < 0.01);
    }

    #[test]
    fn resolve_clamps_below_and_above() {
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 100.0);
        ba.target_range = (10.0, 20.0);
        ba.curve = EasingCurve::Linear;
        assert!((ba.resolve(-50.0) - 10.0).abs() < 0.01); // 钳制下界
        assert!((ba.resolve(500.0) - 20.0).abs() < 0.01); // 钳制上界
    }

    #[test]
    fn resolve_reversed_target_range() {
        // 源增大 → 目标减小（折叠反向）
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 100.0);
        ba.target_range = (120.0, 48.0);
        ba.curve = EasingCurve::Linear;
        assert!((ba.resolve(50.0) - 84.0).abs() < 0.01);
    }

    #[test]
    fn source_property_parses_geometry_and_rotation() {
        // 源端扩充：几何与旋转采集量可被解析
        assert_eq!(SourceProperty::from_str("width"), Some(SourceProperty::Width));
        assert_eq!(SourceProperty::from_str("height"), Some(SourceProperty::Height));
        assert_eq!(SourceProperty::from_str("rotation"), Some(SourceProperty::Rotation));
        assert_eq!(SourceProperty::from_str("rotate"), Some(SourceProperty::Rotation));
        // 未知源采集量仍拒绝（无通用 getter，无法读取任意字段）
        assert_eq!(SourceProperty::from_str("border-radius"), None);
    }

    #[test]
    fn target_property_falls_back_to_custom_name() {
        // 目标端全泛化：内置几何/透明度精确命中，其余任意数值属性名归入 Custom
        assert_eq!(TargetProperty::from_str("width"), Some(TargetProperty::Width));
        assert_eq!(TargetProperty::from_str("opacity"), Some(TargetProperty::Opacity));
        assert_eq!(TargetProperty::from_str("alpha"), Some(TargetProperty::Opacity));
        assert_eq!(
            TargetProperty::from_str("rotation"),
            Some(TargetProperty::Custom("rotation".to_string()))
        );
        assert_eq!(
            TargetProperty::from_str("font-size"),
            Some(TargetProperty::Custom("font-size".to_string()))
        );
        // 空串不产生 Custom
        assert_eq!(TargetProperty::from_str("  "), None);
    }
}
