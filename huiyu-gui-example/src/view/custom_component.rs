//! 自定义组件示例（M22 · A/B 双通道同屏对比）。
//!
//! 演示 QML 式「无需在工厂 match 臂逐个 case」的两条自定义组件通道：
//!
//! 1. **A 通道 · DSL 声明式**：`custom_component.ui` 顶层的 `Component { name: "ScoreCard" ... }`
//!    块在解析期被 [`extract_dsl_component_defs`] 提取注册（定义块本身不进布局），使用处
//!    `ScoreCard { ... }` 在布局前被 [`expand_custom_components`] 展开为内置组件子树克隆——
//!    布局/事件/绑定/增量渲染全套机制零改动识别它。形参 `title/score/accent` 声明即默认；
//!    使用处 `score: {{score}}` 是运行期绑定实参，**整值插值**透传回 Interpolation 交 View
//!    字段驱动（混合反引号模板串内的运行期实参是已登记边界，见文档「限制」节）。
//!
//! 2. **B 通道 · 源码实现式**：[`GaugeWidget`] 直接实现 [`Widget`] 必填面 + [`CustomWidget`]
//!    标记 trait；工厂 [`gauge_factory`] 用 B3 辅助自读静态属性（`value/max/color`）。注册走
//!    [`register_custom_widget`] + [`describe_custom_widget`]（属性元数据供 catalog 第二来源），
//!    时机在 `lib.rs::configure()`（应用装配期、启动页解析前，一次注册全局可达）。
//!    运行期 `value: {{score}}` 绑定重放到 [`Widget::set_attr`]——这就是 B4 的「绑定重放」核实项。
//!
//! 3. **B4①/B4③ · 组件自身的鼠标协议**：[`GaugeWidget`] 另覆写 [`Widget::is_interactive`]
//!    能力位与 [`Widget::on_mouse_press`]/[`Widget::on_mouse_release`]/[`Widget::on_mouse_hover`]
//!    三个通用钩子，于是它在 `.ui` 里**自己**写的 `@click` 能回投到 View 回调、`:hover`/`:pressed`
//!    伪类色也能经 [`get_pseudo_color`] 自读取到（页面上第四列把它放进 `ScrollView`，
//!    验证命中/派发由容器代转的那条路——A5）。
//!
//! 数据源共用：两通道第一行都绑模型字段 `score`，按钮 ±10 同时驱动 A/B 刷新。

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::widget_trait::{widget_common_attr, Widget};
use huiyu_gui::core::theme::{get_theme, Color};
use huiyu_gui::core::ui::builder::parse_color;
use huiyu_gui::core::ui::custom_widget::{
    describe_custom_widget, get_attr_color, get_attr_float, get_attr_string, get_pseudo_color,
    register_custom_widget, CustomWidget,
};
use huiyu_gui::huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui::huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui::huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui::huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui::huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui::huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui::huiyu_gui_graphics::render::Render;
use huiyu_gui::huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui::huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui::huiyu_gui_ui::style::font::Font;
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component;
use huiyu_gui::huiyu_gui_macros::view;

/// 自定义组件演示视图模型（字段全 String，`#[view]` 宏支持基元/String）。
#[view("ui/ac/custom_component.ui")]
pub struct CustomComponentDemo {
    /// 演示分数（0..100）：A 通道 ScoreCard 的 `score` 形参实参、B 通道 Gauge 的
    /// `value` 与水波纹的 `progress` 共同绑定这一个字段。
    pub score: String,
    /// 自定义组件**自身** `@click` 的回投计数（B4①）：点任意一个 Gauge（含第四列滚动容器内的）
    /// 都经 View 回调 `gauge_clicked` 累加——证明应用侧组件的点击事件真能路由到声明处的 handler。
    pub gauge_clicks: String,
    /// 水波纹外形（"circle" / "square"）：验证**非数值属性**的运行期绑定重放。
    pub shape: String,
    /// 水波纹角速度（弧度/秒，"0" = 静止）：验证动画开关也能经 set_attr 下发。
    pub speed: String,
}

/// 把 "37" / "37px" 之类的绑定回投值解析为数值。
fn parse_number(s: &str) -> f32 {
    s.trim().trim_end_matches("px").trim().parse().unwrap_or(0.0)
}

/// 解析 `#rgb` / `#rrggbb` 十六进制色（B 通道不依赖内部解析器，自给自足）。
fn parse_hex_color(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    let hex = |c: u8| match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    };
    let bytes = s.as_bytes();
    if bytes.len() == 3 {
        Some(Color::rgb(
            hex(bytes[0]) * 17,
            hex(bytes[1]) * 17,
            hex(bytes[2]) * 17,
        ))
    } else if bytes.len() == 6 {
        Some(Color::rgb(
            hex(bytes[0]) * 16 + hex(bytes[1]),
            hex(bytes[2]) * 16 + hex(bytes[3]),
            hex(bytes[4]) * 16 + hex(bytes[5]),
        ))
    } else {
        None
    }
}

/// B 通道示例组件：水平仪表盘条（轨道 + 按 value/max 比例的填充条 + 数值文本）。
///
/// 覆写 [`Widget`] 必填 7 方法 + `set_attr`/`dsl_id`，再补 B4①/B4③ 的鼠标能力位与三钩子
///（`is_interactive` + `on_mouse_press`/`on_mouse_release`/`on_mouse_hover`）——
/// 仍不依赖任何内部私有基建，证明「应用侧 Rust 组件最小实现集」成立（M22·B0 口径）。
pub struct GaugeWidget {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    value: f32,
    max: f32,
    bar_color: Color,
    /// `:hover` 伪类的悬停条色（工厂经 `get_pseudo_color` 自读；未声明则回退常态色）。
    hover_color: Option<Color>,
    /// `:pressed` 伪类的按下条色（同上，优先级压在 `:hover` 之上，与内置 Button 同口径）。
    pressed_color: Option<Color>,
    /// 悬停/按下态由三个通用钩子自行维护（框架只喂跃变、不代管状态）。
    hovered: bool,
    pressed: bool,
    dsl: String,
}

impl Default for GaugeWidget {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            value: 0.0,
            max: 100.0,
            bar_color: Color::rgb(64, 158, 255),
            hover_color: None,
            pressed_color: None,
            hovered: false,
            pressed: false,
            dsl: String::new(),
        }
    }
}

impl Widget for GaugeWidget {
    fn render(&self, render: &mut dyn Render) {
        let mid_y = self.y + self.height / 2.0;

        // 1. 轨道底（浅灰整宽）
        let track = Rectangle::new(self.x as i32, (mid_y - 8.0) as i32, self.width as i32, 16);
        let track_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(
            Color::rgb(228, 231, 237),
        )));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track, track_attr)));

        // 2. 填充条：宽度按 value/max 比例（clamp 0..1）；条色按「按下 > 悬停 > 常态」择优，
        //    与内置 Button 伪类取色的优先级同口径（B4③ 的取证点）
        let ratio = if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let fill_w = (self.width * ratio) as i32;
        let bar = self
            .pressed_color
            .clone()
            .filter(|_| self.pressed)
            .or_else(|| self.hover_color.clone().filter(|_| self.hovered))
            .unwrap_or_else(|| self.bar_color.clone());
        if fill_w > 0 {
            let fill = Rectangle::new(self.x as i32, (mid_y - 8.0) as i32, fill_w, 16);
            let fill_attr =
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bar)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(fill, fill_attr)));
        }

        // 3. 数值文本（组件自绘，字体沿用框架惯例 Microsoft YaHei）；尾附状态标记，
        //    让实机截图能直接看出悬停/按下态是否真的跃变到了本组件
        let mut label = format!("Gauge(Rust)  {:.0} / {:.0}", self.value, self.max);
        if self.pressed {
            label.push_str("  [pressed]");
        } else if self.hovered {
            label.push_str("  [hover]");
        }
        let text = Text::new((self.x + 2.0) as i32, (mid_y - 30.0) as i32, label)
            .with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
        let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(
            Color::rgb(31, 35, 41),
        )));
        render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));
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

    /// 运行期 `{{}}` 绑定重放入口：框架按属性名把模型当前值回投到这里（B4·绑定重放核实项）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "value" => self.value = parse_number(value),
            "max" => self.max = parse_number(value),
            "color" => {
                if let Some(c) = parse_hex_color(value) {
                    self.bar_color = c;
                }
            }
            // 未识别属性回落到公共 width/height 几何兜底。
            _ => widget_common_attr(self, attr_name, value),
        }
    }

    fn dsl_id(&self) -> &str {
        &self.dsl
    }

    fn set_dsl_id(&mut self, id: &str) {
        self.dsl = id.to_string();
    }

    /// B4① 能力位：声明本组件参与注册表的**通用鼠标协议**（按下派发 `@click`、
    /// 抬起复位、移动喂悬停跃变），无需 core 认识本类型。
    fn is_interactive(&self) -> bool {
        true
    }

    /// 按下即**恒消费**（返回 `true`）：注册表据此标脏本组件并以本组件 id 派发 `@click`，
    /// 与内置 Button 同语义（按下即派发，不等抬起）。矩形命中判定由注册表（容器内则由容器
    /// 折算后代转）完成，故本钩子只置态。
    fn on_mouse_press(&mut self, _x: f32, _y: f32) -> bool {
        self.pressed = true;
        true
    }

    /// 抬起复位 `:pressed` 态：仅当确实曾按下才返回 `true`，避免无关释放引发重绘。
    fn on_mouse_release(&mut self, _x: f32, _y: f32) -> bool {
        std::mem::replace(&mut self.pressed, false)
    }

    /// 悬停跃变（`:hover` 取色来源）：注册表每轮移动都告知「光标当前是否落在本组件矩形内」，
    /// 只有状态真正变化才返回 `true` 触发重绘。
    fn on_mouse_hover(&mut self, hovered: bool) -> bool {
        let prev = std::mem::replace(&mut self.hovered, hovered);
        prev != hovered
    }
}

/// 标记 trait：声明为 M22·B 通道自定义组件（零必填方法，与 Widget 叠加）。
impl CustomWidget for GaugeWidget {}

/// B 通道工厂：自读静态属性初值（B3 辅助），运行期绑定属性由 `set_attr` 重放补齐。
///
/// **几何必须由工厂自己从 `layout` 应用**：`create_widget` 外壳不设几何，内置臂在各自
/// 构造函数里吃 `layout`，B 通道工厂同理必须自己 `set_position/set_size`，否则组件
/// 会留在 (0,0) 零尺寸（ReadMe §11.3 铁律）。
fn gauge_factory(component: &Component, layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    let mut gauge = GaugeWidget::default();
    gauge.x = layout.x;
    gauge.y = layout.y;
    gauge.width = layout.width;
    gauge.height = layout.height;
    gauge.value = get_attr_float(component, "value").unwrap_or(0.0);
    gauge.max = get_attr_float(component, "max").unwrap_or(100.0);
    if let Some(c) = get_attr_color(component, "color") {
        gauge.bar_color = c;
    }
    // B4③ 伪类色同样由工厂自读（框架不做通用兜底）：键名沿用内置惯例 `background-color`，
    // 并兼容在伪类块里直接写 `color` 的写法；两处都没声明则留 None、渲染时回退常态条色。
    gauge.hover_color = get_pseudo_color(component, "hover", "background-color")
        .or_else(|| get_pseudo_color(component, "hover", "color"));
    gauge.pressed_color = get_pseudo_color(component, "pressed", "background-color")
        .or_else(|| get_pseudo_color(component, "pressed", "color"));
    Some(Box::new(gauge))
}

/// 填充圆（本地极简绘制助手：B 通道组件不依赖 core 内部私有绘制函数）。
fn fill_circle(render: &mut dyn Render, cx: f32, cy: f32, r: f32, color: Color) {
    render.draw_shape(Shape::Circle(ShapeAttr(
        Circle::new(cx, cy, r),
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color))),
    )));
}

/// 填充直角矩形。
fn fill_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, color: Color) {
    render.draw_shape(Shape::Rectangle(ShapeAttr(
        Rectangle::new(x as i32, y as i32, w as i32, h as i32),
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color))),
    )));
}

/// 水波纹组件的静态属性清单（供 catalog 第二来源 C1 与设计器属性面板消费）。
///
/// 前九项对齐设计器参考面板的九栏：进度 / 形状 / 水波的密度 / 背景颜色 / 水的高度 /
/// 边框宽度 / 字体颜色 / 边框颜色 / 未填充颜色；后四项是微调与文本覆写。
pub const WATER_RIPPLE_ATTRS: &[&str] = &[
    "progress",        // 进度 0..100：决定水位（水面基准线在轮廓内的相对高度）
    "shape",           // 外形："circle"（默认）/ "square"
    "wave-density",    // 水波的密度：一波跨度内包含的完整周期数
    "background-color",// 背景颜色 = 水体颜色（参考面板的青色）
    "water-height",    // 水的高度 = 波峰振幅（px）
    "border-width",    // 边框宽度（px）
    "font-color",      // 字体颜色（参考面板的白色）
    "border-color",    // 边框颜色（参考面板的绿色）
    "unfilled-color",  // 未填充颜色 = 水面之上露出的底色（参考面板的淡紫）
    "font-size",       // 0 = 按内径自适应
    "wave-speed",      // 波动角速度（弧度/秒，0 = 静止）
    "wave-phase",      // 初相位（弧度）
    "text",            // 覆写中心文本；缺省显示 "{progress}%"
];

/// 外形档位：圆形 / 方形。
///
/// 方形档刻意做**直角**：圆角方需要路径裁剪，而 [`Render`] 只提供矩形裁剪；
/// 圆形的水面则靠 [`WaveClip`] 的逐列解析求交贴合轮廓（见 [`wave_band_points`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveShape {
    Circle,
    Square,
}

/// 水面可填充区轮廓：以解析式给出「任一 x 处的轮廓顶/底」，供逐列求交。
enum WaveClip {
    Circle { cx: f32, cy: f32, r: f32 },
    Rect { x: f32, y: f32, w: f32, h: f32 },
}

impl WaveClip {
    fn left(&self) -> f32 {
        match *self {
            WaveClip::Circle { cx, r, .. } => cx - r,
            WaveClip::Rect { x, .. } => x,
        }
    }
    fn right(&self) -> f32 {
        match *self {
            WaveClip::Circle { cx, r, .. } => cx + r,
            WaveClip::Rect { x, w, .. } => x + w,
        }
    }
    fn top(&self) -> f32 {
        match *self {
            WaveClip::Circle { cy, r, .. } => cy - r,
            WaveClip::Rect { y, .. } => y,
        }
    }
    fn bottom(&self) -> f32 {
        match *self {
            WaveClip::Circle { cy, r, .. } => cy + r,
            WaveClip::Rect { y, h, .. } => y + h,
        }
    }
    /// 轮廓在 `x` 处的上沿（圆按弦高解析求得，方形恒为顶边）。
    fn top_at(&self, x: f32) -> f32 {
        match *self {
            WaveClip::Circle { cx, cy, r } => {
                let d = (x - cx).clamp(-r, r);
                cy - (r * r - d * d).max(0.0).sqrt()
            }
            WaveClip::Rect { y, .. } => y,
        }
    }
    /// 轮廓在 `x` 处的下沿。
    fn bottom_at(&self, x: f32) -> f32 {
        match *self {
            WaveClip::Circle { cx, cy, r } => {
                let d = (x - cx).clamp(-r, r);
                cy + (r * r - d * d).max(0.0).sqrt()
            }
            WaveClip::Rect { y, h, .. } => y + h,
        }
    }
}

/// 颜色属性读取双兜底：[`get_attr_color`] 只认已归一的 `AttrValue::Color`，而运行期绑定
/// 重放（[`Widget::set_attr`]）与命名色写法只给得出字符串，故再经全仓库唯一实现
/// [`parse_color`] 兜一道（工厂侧与 set_attr 侧同一口径，铁律见 ReadMe §11.3）。
fn attr_color(component: &Component, name: &str) -> Option<Color> {
    get_attr_color(component, name)
        .or_else(|| get_attr_string(component, name).and_then(|s| parse_color(&s)))
}

/// 逐采样列解析求交，产出「上沿 = 波面（被轮廓顶夹住）、下沿 = 轮廓底」的带状多边形顶点。
///
/// 为何不走裁剪：`Render` 只有矩形裁剪，圆形容器里的水面用矩形裁剪会溢出到四角；
/// 逐列 `top = clamp(波面 y, 轮廓顶, 轮廓底)` 等效路径裁剪，且正走顶边、反走底边折返
/// 成一条不自交的闭合带，填充规则无需奇偶即可得到正确水体。
fn wave_band_points(clip: &WaveClip, level: f32, phase: f32, amp: f32, density: f32) -> Vec<Point> {
    let left = clip.left();
    let right = clip.right();
    let span = (right - left).max(1.0);
    let steps = (span as usize).clamp(8, 180);
    // 水面基准线：按 progress 把轮廓高度线性切成「已填充 / 未填充」两段。
    let base = clip.bottom() - (clip.bottom() - clip.top()) * level.clamp(0.0, 1.0);
    let mut band: Vec<Point> = Vec::with_capacity((steps + 1) * 2);
    let mut bottoms: Vec<Point> = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let x = left + span * i as f32 / steps as f32;
        let theta = phase + std::f32::consts::TAU * density * (x - left) / span;
        let surface = base + amp * theta.sin();
        let top = surface.clamp(clip.top_at(x), clip.bottom_at(x));
        let px = x.round() as i32;
        band.push(Point::new(px, top.round() as i32));
        bottoms.push(Point::new(px, clip.bottom_at(x).round() as i32));
    }
    band.extend(bottoms.into_iter().rev());
    band
}

/// 画一层水体（半透明的后层波与实色的主水体共用本函数，靠 phase/amp 差值做出交错层次）。
fn draw_wave(render: &mut dyn Render, clip: &WaveClip, level: f32, phase: f32, amp: f32, density: f32, color: Color) {
    let points = wave_band_points(clip, level, phase, amp, density);
    if points.len() < 6 {
        return;
    }
    render.draw_shape(Shape::Polygon(ShapeAttr(
        Polygon { points, even_odd: false },
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color))),
    )));
}

/// B 通道示例组件二：**水波纹进度球**（圆形/方形 + 双层流动波 + 中心百分比）。
///
/// 与 [`GaugeWidget`] 同为「只覆写 `Widget` 必填面」的最小实现，另多覆写两项：
/// - [`Widget::wants_tick`] + [`Widget::tick`]：向框架申领 ~30fps 逐帧节拍（M22·B 通道新增钩子），
///   `tick` 返回 `true` 即被自动标脏重绘——水波纹的流动因此完全不碰 core 任何 match 臂；
/// - 13 个属性的**双路径**：构建期工厂自读初值 + 运行期 `set_attr` 绑定重放，两处都接。
pub struct WaterRippleWidget {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    /// 进度 0..100 → 水位
    progress: f32,
    shape: WaveShape,
    /// 水波的密度：一波跨度内的完整周期数
    wave_density: f32,
    /// 背景颜色（水体色）
    water_color: Color,
    /// 水的高度（波峰振幅 px）
    wave_amplitude: f32,
    border_width: f32,
    font_color: Color,
    border_color: Color,
    unfilled_color: Color,
    /// 0 = 按内径自适应
    font_size: f32,
    /// 波动角速度（弧度/秒）；0 = 静止
    wave_speed: f32,
    /// 当前相位（弧度，`tick` 递进、渲染取用）
    phase: f32,
    /// 上一帧时间戳（毫秒）；0 = 尚未取得基准
    last_ms: u64,
    /// 中心文本覆写；None = 显示 `{progress}%`
    text: Option<String>,
    dsl: String,
}

impl Default for WaterRippleWidget {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            progress: 0.0,
            shape: WaveShape::Circle,
            wave_density: 2.0,
            // 默认色即参考面板红框那几档：青水 / 淡紫未填充 / 绿边框 / 白字
            water_color: Color::rgb(165, 242, 243),
            wave_amplitude: 8.0,
            border_width: 6.0,
            font_color: Color::rgb(255, 255, 255),
            border_color: Color::rgb(0, 224, 90),
            unfilled_color: Color::rgb(170, 160, 245),
            font_size: 0.0,
            wave_speed: 1.6,
            phase: 0.0,
            last_ms: 0,
            text: None,
            dsl: String::new(),
        }
    }
}

impl Widget for WaterRippleWidget {
    fn render(&self, render: &mut dyn Render) {
        if self.width < 2.0 || self.height < 2.0 {
            return;
        }
        // 球体取正方形内切：以短边为直径、在自身矩形内居中（宽高不等时不拉伸变形）。
        let side = self.width.min(self.height);
        let cx = self.x + self.width / 2.0;
        let cy = self.y + self.height / 2.0;
        let outer = side / 2.0;
        let bw = self.border_width.clamp(0.0, (outer - 2.0).max(0.0));
        let inner = (outer - bw).max(1.0);

        // 1. 外圈整块铺边框色（边框宽度 = 外圈与内圈的半径差，故不必描边）
        match self.shape {
            WaveShape::Circle => fill_circle(render, cx, cy, outer, self.border_color),
            WaveShape::Square => fill_rect(render, cx - outer, cy - outer, outer * 2.0, outer * 2.0, self.border_color),
        }

        // 2. 内圈铺未填充色（水面之上露出的那截底色）
        let clip = match self.shape {
            WaveShape::Circle => {
                fill_circle(render, cx, cy, inner, self.unfilled_color);
                WaveClip::Circle { cx, cy, r: inner }
            }
            WaveShape::Square => {
                fill_rect(render, cx - inner, cy - inner, inner * 2.0, inner * 2.0, self.unfilled_color);
                WaveClip::Rect { x: cx - inner, y: cy - inner, w: inner * 2.0, h: inner * 2.0 }
            }
        };

        // 3. 后层波：半透明 + 相位错开半周期 + 振幅略小 + 水位略高 → 与主水体交错出层次
        let level = (self.progress / 100.0).clamp(0.0, 1.0);
        let ghost = Color {
            red: self.water_color.red,
            green: self.water_color.green,
            blue: self.water_color.blue,
            alpha: (self.water_color.alpha as u16 * 45 / 100) as u8,
        };
        draw_wave(render, &clip, level + (1.0 - level) * 0.06, self.phase + std::f32::consts::PI, self.wave_amplitude * 0.8, self.wave_density, ghost);

        // 4. 主水体（背景颜色）
        draw_wave(render, &clip, level, self.phase, self.wave_amplitude, self.wave_density, self.water_color);

        // 5. 中心文本：Text 的 x/y 是**左上角**，故按实测字宽/字号回退半个尺寸再居中（同 Label 范式）
        let label = self.text.clone().unwrap_or_else(|| format!("{:.0}%", self.progress));
        let fs = if self.font_size > 0.0 { self.font_size } else { inner * 0.42 };
        let tw = render.get_text_width(&label, fs);
        let text = Text::new((cx - tw / 2.0) as i32, (cy - fs / 2.0) as i32, label)
            .with_font(Font::new(get_theme().font_family.clone(), fs));
        render.draw_shape(Shape::Text(ShapeAttr(
            text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.font_color))),
        )));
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

    /// 运行期 `{{}}` 绑定重放：kebab-case 与 camelCase 两种写法都收（与内置组件属性名容忍度一致）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "progress" => self.progress = parse_number(value).clamp(0.0, 100.0),
            "shape" => {
                let v = value.trim().to_ascii_lowercase();
                self.shape = if matches!(v.as_str(), "square" | "rect" | "rectangle" | "方形") {
                    WaveShape::Square
                } else {
                    WaveShape::Circle
                };
            }
            "wave-density" | "waveDensity" | "density" => self.wave_density = parse_number(value).clamp(0.25, 8.0),
            // 背景颜色 = 水体色（命名色与 #rgb/#rrggbb 都接受）
            "background-color" | "backgroundColor" | "water-color" | "waterColor" => {
                if let Some(c) = parse_color(value) {
                    self.water_color = c;
                }
            }
            "water-height" | "waterHeight" | "wave-amplitude" | "waveAmplitude" => {
                self.wave_amplitude = parse_number(value).clamp(0.0, 40.0)
            }
            "border-width" | "borderWidth" => self.border_width = parse_number(value).clamp(0.0, 40.0),
            "font-color" | "fontColor" => {
                if let Some(c) = parse_color(value) {
                    self.font_color = c;
                }
            }
            "border-color" | "borderColor" => {
                if let Some(c) = parse_color(value) {
                    self.border_color = c;
                }
            }
            "unfilled-color" | "unfilledColor" => {
                if let Some(c) = parse_color(value) {
                    self.unfilled_color = c;
                }
            }
            "font-size" | "fontSize" => self.font_size = parse_number(value).max(0.0),
            "wave-speed" | "waveSpeed" => self.wave_speed = parse_number(value).clamp(-6.0, 6.0),
            "wave-phase" | "wavePhase" => self.phase = parse_number(value).rem_euclid(std::f32::consts::TAU),
            "text" => self.text = if value.trim().is_empty() { None } else { Some(value.to_string()) },
            // 未识别属性回落公共几何兜底（与 Gauge 同一处理）。
            _ => widget_common_attr(self, attr_name, value),
        }
    }

    /// 申领逐帧节拍：只有确实要动（角速度非 0）时才入注册表的 ticking 集合，
    /// 静止页面不留空转开销。注意本方法在**组件入表时被问一次**，
    /// 运行期把速度从 0 改回非 0 不会重新入表——故工厂侧默认速度取非 0。
    fn wants_tick(&self) -> bool {
        self.wave_speed.abs() > f32::EPSILON
    }

    /// 按真实时间差推进相位（与 `LoadingTick` 的 ~30fps 疏密无关，掉帧不失真）。
    fn tick(&mut self, now_ms: u64) -> bool {
        if self.wave_speed.abs() <= f32::EPSILON {
            return false;
        }
        let prev = std::mem::replace(&mut self.last_ms, now_ms);
        if prev == 0 {
            // 首帧只记基准，不动相位（避免用 epoch 时间差算出一个巨大的 dt）。
            return true;
        }
        let dt = now_ms.saturating_sub(prev) as f32 / 1000.0;
        self.phase = (self.phase + dt * self.wave_speed).rem_euclid(std::f32::consts::TAU);
        true
    }

    fn dsl_id(&self) -> &str {
        &self.dsl
    }

    fn set_dsl_id(&mut self, id: &str) {
        self.dsl = id.to_string();
    }
}

/// 标记 trait：声明为 M22·B 通道自定义组件。
impl CustomWidget for WaterRippleWidget {}

/// B 通道工厂：构建期自读 13 个静态属性初值（运行期绑定属性由 `set_attr` 重放补齐）。
fn water_ripple_factory(
    component: &Component,
    layout: &LayoutResult,
    _dpi: f32,
) -> Option<Box<dyn CustomWidget>> {
    let mut ripple = WaterRippleWidget::default();
    ripple.x = layout.x;
    ripple.y = layout.y;
    ripple.width = layout.width;
    ripple.height = layout.height;
    ripple.progress = get_attr_float(component, "progress").unwrap_or(0.0).clamp(0.0, 100.0);
    if let Some(s) = get_attr_string(component, "shape") {
        let v = s.trim().to_ascii_lowercase();
        ripple.shape = if matches!(v.as_str(), "square" | "rect" | "rectangle" | "方形") {
            WaveShape::Square
        } else {
            WaveShape::Circle
        };
    }
    ripple.wave_density = get_attr_float(component, "wave-density").unwrap_or(2.0).clamp(0.25, 8.0);
    if let Some(c) = attr_color(component, "background-color") {
        ripple.water_color = c;
    }
    ripple.wave_amplitude = get_attr_float(component, "water-height").unwrap_or(8.0).clamp(0.0, 40.0);
    ripple.border_width = get_attr_float(component, "border-width").unwrap_or(6.0).clamp(0.0, 40.0);
    if let Some(c) = attr_color(component, "font-color") {
        ripple.font_color = c;
    }
    if let Some(c) = attr_color(component, "border-color") {
        ripple.border_color = c;
    }
    if let Some(c) = attr_color(component, "unfilled-color") {
        ripple.unfilled_color = c;
    }
    ripple.font_size = get_attr_float(component, "font-size").unwrap_or(0.0).max(0.0);
    ripple.wave_speed = get_attr_float(component, "wave-speed").unwrap_or(1.6).clamp(-6.0, 6.0);
    ripple.phase = get_attr_float(component, "wave-phase").unwrap_or(0.0).rem_euclid(std::f32::consts::TAU);
    ripple.text = get_attr_string(component, "text").filter(|s| !s.trim().is_empty());
    Some(Box::new(ripple))
}

/// 注册 B 通道自定义组件（在 `lib.rs::configure()` 应用装配期调用一次即可）。
///
/// [`describe_custom_widget`] 声明属性元数据，使其经 catalog 第二来源（C1）进入设计器目录。
pub fn register() {
    describe_custom_widget("Gauge", &["value", "max", "color"]);
    register_custom_widget("Gauge", gauge_factory);

    describe_custom_widget("WaterRipple", WATER_RIPPLE_ATTRS);
    register_custom_widget("WaterRipple", water_ripple_factory);
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CustomComponentDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：初始化演示分数与水波纹外形/速度。
    ///
    /// 速度初值必须非 0：`Widget::wants_tick` 只在组件入表时被问一次，静态写 0 会使本实例
    /// 不进 ticking 集合，运行期再把 `speed` 改回非 0 也无法复活驱动（框架既定语义、已记文档）。
    async fn on_create(&mut self) {
        self.score = "72".to_string();
        self.shape = "circle".to_string();
        self.speed = "1.6".to_string();
        self.gauge_clicks = "0".to_string();
    }

    /// Gauge **自身**在 `.ui` 里声明的 `@click` 回投（B4①）：页面上任意一个 Gauge（含第四列
    /// `ScrollView` 内容区内的）被按下都会经注册表通用出口走到这里累加——证明应用侧组件的
    /// 点击事件真能路由到声明处的 handler，而不必依赖 core 的 downcast 臂。
    #[callback]
    async fn gauge_clicked(&mut self) {
        self.gauge_clicks = format!("{}", parse_number(&self.gauge_clicks) + 1.0);
    }

    /// score +10（clamp 0..100）。
    #[callback]
    async fn score_up(&mut self) {
        self.score = clamped(self.score_num() + 10.0);
    }

    /// score −10（clamp 0..100）。
    #[callback]
    async fn score_down(&mut self) {
        self.score = clamped(self.score_num() - 10.0);
    }

    /// score 重置为 72。
    #[callback]
    async fn score_reset(&mut self) {
        self.score = "72".to_string();
    }

    /// 圆形 ⇄ 方形：验证**非数值属性**的运行期绑定重放（同一条链把值送到 set_attr）。
    #[callback]
    async fn toggle_shape(&mut self) {
        self.shape = if self.shape.trim().eq_ignore_ascii_case("square") {
            "circle".to_string()
        } else {
            "square".to_string()
        };
    }

    /// 波动开/关：验证「动画开关」也能经 set_attr 下发（组件留在 ticking 集合内，tick 自行短接）。
    #[callback]
    async fn toggle_wave(&mut self) {
        self.speed = if parse_number(&self.speed).abs() > f32::EPSILON {
            "0".to_string()
        } else {
            "1.6".to_string()
        };
    }
}

impl CustomComponentDemo {
    fn score_num(&self) -> f32 {
        parse_number(&self.score)
    }
}

/// clamp 0..100 → 整数字符串。
fn clamped(v: f32) -> String {
    format!("{}", v.clamp(0.0, 100.0) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui::core::catalog::{entry, CatalogSource};
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::core::ui::is_registered_custom_widget;
    use huiyu_gui::huiyu_gui_ui::tree::locate::locate;
    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 门禁①：视图注册可用，DSL 同时含 A 通道定义块/使用处与 B 通道 tag、回调齐备。
    #[test]
    fn custom_component_page_has_both_channels() {
        let v = global_api::create_view("ui/ac/custom_component")
            .expect("view 'ac/custom_component' not registered");
        let ui = v.get_ui_content();
        // A 通道：顶层 Component 定义 + ScoreCard 使用处 + 运行期绑定实参透传写法
        assert!(ui.contains("Component {"), "missing A-channel Component block");
        assert!(ui.contains("name: \"ScoreCard\""), "missing ScoreCard definition");
        assert!(ui.contains("score: {{score}}"), "missing runtime-binding argument");
        // B 通道：Gauge tag 两实例（一绑定一静态）
        assert!(ui.contains("Gauge {"), "missing B-channel Gauge usage");
        assert!(ui.contains("value: {{score}}"), "missing Gauge value binding");
        // B 通道第二例：水波纹（一个走绑定、一个全静态）+ 九项参考属性齐备
        assert!(ui.contains("WaterRipple {"), "missing B-channel WaterRipple usage");
        assert!(ui.contains("progress: {{score}}"), "missing WaterRipple progress binding");
        for a in [
            "wave-density", "background-color", "water-height", "border-width", "font-color",
            "border-color", "unfilled-color", "shape: {{shape}}", "wave-speed: {{speed}}",
        ] {
            assert!(ui.contains(a), "missing WaterRipple attr {a}");
        }
        // 回调齐备
        for h in ["score_up", "score_down", "score_reset", "goto_examples_home", "toggle_shape", "toggle_wave"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        // 根为 VLayout（原地导航约定）
        assert!(!global_api::check_ui_is_window_root("ui/ac/custom_component"));
    }

    /// 门禁②：B 通道注册后工厂表与 catalog 第二来源均可见（describe 元数据生效）。
    #[test]
    fn gauge_registers_into_factory_and_catalog() {
        register();
        assert!(is_registered_custom_widget("Gauge"), "Gauge 工厂应注册命中");
        let e = entry("Gauge").expect("Gauge 应进 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::CustomWidget);
        assert!(e.attrs.contains(&"value".to_string()) && e.attrs.contains(&"max".to_string()));
    }

    /// 门禁③：WaterRipple 同样进工厂表与 catalog，且参考面板那九项属性对外可见。
    #[test]
    fn water_ripple_registers_into_factory_and_catalog() {
        register();
        assert!(is_registered_custom_widget("WaterRipple"), "WaterRipple 工厂应注册命中");
        let e = entry("WaterRipple").expect("WaterRipple 应进 catalog 第二来源");
        assert_eq!(e.source, CatalogSource::CustomWidget);
        for a in [
            "progress",
            "shape",
            "wave-density",
            "background-color",
            "water-height",
            "border-width",
            "font-color",
            "border-color",
            "unfilled-color",
        ] {
            assert!(e.attrs.contains(&a.to_string()), "catalog 属性表应含 '{a}'（参考面板九栏）");
        }
    }

    /// 门禁④（双路径之①）：工厂经 get_attr_* 自读静态初值（框架不做兜底）。
    #[test]
    fn water_ripple_factory_self_reads_static_attrs() {
        register();
        let comps = parse_layout(
            r#"WaterRipple { id: "wr1"; progress: 45; shape: "square"; wave-density: 3;
               background-color: #FF0000; water-height: 12px; border-width: 7px;
               border-color: "green"; font-color: "white"; unfilled-color: #AAA0F5; text: "hi" }"#,
        );
        assert!(!comps.is_empty(), "DSL 应能解析 WaterRipple 节点");
        let layouts = locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("WaterRipple 应被 B 通道工厂命中创建");
        let w = ptr.lock().unwrap();
        let ripple = w
            .as_any()
            .downcast_ref::<WaterRippleWidget>()
            .expect("应可 downcast 回实现类型");
        assert_eq!(w.dsl_id(), "wr1", "外壳应统一回填 DSL id");
        assert_eq!(ripple.progress, 45.0);
        assert_eq!(ripple.shape, WaveShape::Square, "shape 静态属性应由工厂自读");
        assert_eq!(ripple.wave_density, 3.0);
        assert_eq!(ripple.water_color, Color::rgb(255, 0, 0));
        assert_eq!(ripple.wave_amplitude, 12.0, "water-height 应作为波峰振幅读入");
        assert_eq!(ripple.border_width, 7.0);
        // 命名色与 #rrggbb 两轨都能吃到（attr_color 双兜底：#FF0000 走 Color、"green" 走 String→parse_color）
        assert_eq!(ripple.border_color, Color::rgb(0, 255, 0));
        assert_eq!(ripple.font_color, Color::rgb(255, 255, 255));
        assert_eq!(ripple.unfilled_color, Color::rgb(170, 160, 245));
        assert_eq!(ripple.text.as_deref(), Some("hi"));
    }

    /// 门禁⑤（双路径之② / B4 绑定重放）：`set_attr` 能重放数值/枚举/颜色三类属性。
    #[test]
    fn water_ripple_set_attr_replays_runtime_bindings() {
        let mut w = WaterRippleWidget::default();
        w.set_attr("progress", "{{score}}"); // 非法值 → clamp 到 0，不应崩
        assert_eq!(w.progress, 0.0);
        w.set_attr("progress", "150");
        assert_eq!(w.progress, 100.0, "progress 应 clamp 到 0..100");
        w.set_attr("shape", "square");
        assert_eq!(w.shape, WaveShape::Square, "非数值属性也应经 set_attr 重放");
        w.set_attr("shape", "circle");
        assert_eq!(w.shape, WaveShape::Circle);
        w.set_attr("background-color", "#00E05A");
        assert_eq!(w.water_color, Color::rgb(0, 224, 90));
        w.set_attr("font-color", "white");
        assert_eq!(w.font_color, Color::rgb(255, 255, 255), "命名色应经 parse_color 兜底命中");
        // kebab 与 camel 双写法同效
        w.set_attr("borderWidth", "9px");
        assert_eq!(w.border_width, 9.0);
        // 未识别属性不报错（回落 widget_common_attr）
        w.set_attr("width", "120px");
        assert_eq!(w.get_size().0, 120.0);
    }

    /// 门禁⑥（B 通道逐帧驱动钩子的应用侧语义）：速度递相位、首帧只记基准、速度 0 短接。
    #[test]
    fn water_ripple_tick_drives_wave_phase() {
        let mut w = WaterRippleWidget::default();
        assert!(w.wants_tick(), "默认角速度非 0 应申领逐帧驱动");
        assert!(w.tick(1_000), "首帧返回 true（仅建立基准）");
        assert_eq!(w.phase, 0.0, "首帧不应拿 epoch 时间差算出巨大 dt");
        assert!(w.tick(1_500), "后续帧状态已变 → true（注册表据此自动标脏重绘）");
        assert!((w.phase - 0.8).abs() < 1e-4, "dt=0.5s × ω=1.6 → phase 应为 0.8，实获 {}", w.phase);
        // 波动开关：经 set_attr 下发速度 0 后 tick 短接，不再报变化（组件仍在 ticking 集合里）
        w.set_attr("wave-speed", "0");
        assert!(!w.tick(2_000), "静止时 tick 应返回 false（零标脏开销）");
        let before = w.phase;
        w.set_attr("wave-speed", "1.6");
        assert!(w.tick(2_500), "重新开启后恢复驱动");
        assert!(w.phase > before, "相位应继续前推");
    }

    /// 门禁⑦：相位溢出归一（长时间运行不因累加而失控）。
    #[test]
    fn water_ripple_phase_stays_wrapped() {
        let mut w = WaterRippleWidget::default();
        w.set_attr("wave-speed", "6");
        w.tick(10_000);
        for i in 1..2_000 {
            w.tick(10_000 + i * 60_000); // 每次跳 1 分钟
        }
        assert!(
            w.phase >= 0.0 && w.phase < std::f32::consts::TAU,
            "phase 应始终落在 [0, TAU) 内，实获 {}",
            w.phase
        );
    }

    /// 门禁⑧：水面采样带的解析求交——顶点必须全部落在轮廓之内（圆形不溢出到四角）。
    #[test]
    fn wave_band_points_stay_inside_circle_contour() {
        let cx = 100.0;
        let cy = 100.0;
        let r = 40.0;
        let clip = WaveClip::Circle { cx, cy, r };
        let pts = wave_band_points(&clip, 0.5, 0.7, 12.0, 3.0);
        assert!(pts.len() >= 6, "应至少给出一对折返顶点");
        for p in &pts {
            let dx = p.x as f32 - cx;
            let dy = p.y as f32 - cy;
            // 1px 余量容忍取整误差：顶点均在圆内 ⇒ 填充带不会溢到矩形四角
            assert!(dx.hypot(dy) <= r + 1.5, "顶点 ({},{}) 跑出圆轮廓", p.x, p.y);
        }
        // 方形档轮廓顶/底恒为顶边/底边
        let rect = WaveClip::Rect { x: 10.0, y: 20.0, w: 60.0, h: 80.0 };
        assert_eq!(rect.top_at(40.0), 20.0);
        assert_eq!(rect.bottom_at(40.0), 100.0);
        assert_eq!(rect.left(), 10.0);
        assert_eq!(rect.right(), 70.0);
    }

    /// 门禁⑨：默认色对齐参考面板红框那几档（青水/绿框/白字/淡紫未填充）。
    #[test]
    fn water_ripple_defaults_match_reference_palette() {
        let w = WaterRippleWidget::default();
        assert_eq!(w.water_color, Color::rgb(165, 242, 243), "背景颜色=青（水体）");
        assert_eq!(w.border_color, Color::rgb(0, 224, 90), "边框颜色=绿");
        assert_eq!(w.font_color, Color::rgb(255, 255, 255), "字体颜色=白");
        assert_eq!(w.unfilled_color, Color::rgb(170, 160, 245), "未填充颜色=淡紫");
        assert_eq!(w.shape, WaveShape::Circle, "默认形状=圆形");
    }

    /// 门禁⑩（工厂几何铁律）：B 通道工厂必须自己从 `layout` 应用位置/尺寸。
    ///
    /// 框架侧 `create_widget` 外壳只收口 `hidden` 与 `set_dsl_id`、不设几何；内置臂在各自
    /// 构造函数里吃 layout。若 B 通道工厂忽略 layout，组件会停在 (0,0) 零尺寸——实机上
    /// 表现为「组件在槽位里看不见」（Gauge 曾犯此错，故与 WaterRipple 一同上锁）。
    #[test]
    fn b_channel_factories_must_apply_layout_geometry() {
        register();
        for (dsl, tag) in [
            (r#"Gauge { width: 200px; height: 84px; value: 30 }"#, "Gauge"),
            (r#"WaterRipple { width: 150px; height: 150px; progress: 60 }"#, "WaterRipple"),
        ] {
            let comps = parse_layout(dsl);
            assert!(!comps.is_empty(), "{tag} DSL 应可解析");
            let layouts = locate(&comps);
            let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .unwrap_or_else(|| panic!("{tag} 应被 B 通道工厂命中创建"));
            let w = ptr.lock().unwrap();
            let (gw, gh) = w.get_size();
            assert!(
                gw > 1.0 && gh > 1.0,
                "{tag} 工厂应把 layout 尺寸写进控件（实获 {gw}x{gh}），否则组件不可见"
            );
            assert!(
                (gw - layouts[0].width).abs() < 1.0 && (gh - layouts[0].height).abs() < 1.0,
                "{tag} 尺寸应取自 layout（期望 {}x{}，实获 {gw}x{gh}）",
                layouts[0].width,
                layouts[0].height
            );
        }
    }

    /// 门禁⑪（B4①/B4③ 的应用侧声明）：自定义组件自身在 `.ui` 里写了 `@click` 与伪类块，
    /// 且 A5 把同类组件放进了 `ScrollView`。
    #[test]
    fn custom_widget_usages_declare_mouse_protocol_in_ui() {
        let v = global_api::create_view("ui/ac/custom_component")
            .expect("view 'ac/custom_component' not registered");
        let ui = v.get_ui_content();
        // B4①：Gauge 自身的 @click 回投到 gauge_clicked
        assert!(ui.contains("@click: \"gauge_clicked\""), "Gauge 实例应自身声明 @click");
        assert!(ui.contains("gauge_clicks"), "页面应有点击计数展示字段");
        // B4③：`:hover` / `:pressed` 伪类块同样写在组件自身花括号里
        assert!(ui.contains("{ :hover {") || ui.contains(":hover { background-color"), "Gauge 应声明 :hover 伪类");
        assert!(ui.contains(":pressed { background-color"), "Gauge 应声明 :pressed 伪类");
        // A5：滚动容器内的 Gauge
        assert!(ui.contains("ScrollView {"), "应有第四列 ScrollView");
        let sv_at = ui.find("ScrollView {").unwrap();
        assert!(ui[sv_at..].contains("Gauge {"), "ScrollView 内容区应含自定义组件");
    }

    /// 门禁⑫（B4③ 取色侧）：伪类色由工厂经 `get_pseudo_color` 自读（框架不兜底）。
    #[test]
    fn gauge_factory_self_reads_pseudo_colors() {
        register();
        let comps = parse_layout(
            r#"Gauge { id: "g1"; width: 200px; height: 84px; value: 30; color: #67C23A;
               :hover { background-color: #85ce61 } :pressed { background-color: "orange" } }"#,
        );
        assert!(!comps.is_empty(), "含伪类块的 Gauge DSL 应可解析");
        let layouts = locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Gauge 应被 B 通道工厂命中创建");
        let w = ptr.lock().unwrap();
        let gauge = w
            .as_any()
            .downcast_ref::<GaugeWidget>()
            .expect("应可 downcast 回 GaugeWidget");
        assert_eq!(w.dsl_id(), "g1", "外壳应统一回填 DSL id");
        assert_eq!(gauge.bar_color, Color::rgb(103, 194, 58), "常态色取静态 color");
        assert_eq!(
            gauge.hover_color,
            Some(Color::rgb(133, 206, 97)),
            ":hover 的 #rrggbb 应被工厂自读"
        );
        assert_eq!(
            gauge.pressed_color,
            Some(Color::rgb(255, 165, 0)),
            ":pressed 的命名色也应经 parse_color 兜底命中"
        );
        // 未声明伪类时应回退 None（渲染时落常态色，不应误读静态 color）
        let plain = parse_layout(r#"Gauge { width: 100px; height: 40px; value: 10 }"#);
        let plain_layouts = locate(&plain);
        let plain_ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("无伪类声明的 Gauge 也应创建成功");
        let pw = plain_ptr.lock().unwrap();
        let pg = pw.as_any().downcast_ref::<GaugeWidget>().unwrap();
        assert!(pg.hover_color.is_none() && pg.pressed_color.is_none(), "无声明时不应凭空有伪类色");
    }

    /// 门禁⑬（B4① 能力位与三钩子的应用侧语义）：按下恒消费、抬起仅曾按下才报变化、
    /// 悬停只在跃变时报变化（避免无谓重绘）。
    #[test]
    fn gauge_mouse_hooks_transition_states() {
        let mut gauge = GaugeWidget::default();
        assert!(gauge.is_interactive(), "Gauge 应申领通用鼠标协议能力位");
        assert!(gauge.on_mouse_press(1.0, 1.0), "按下应恒消费（→ 框架据此派发 @click）");
        assert!(gauge.pressed, "按下应置 :pressed 态");
        assert!(gauge.on_mouse_release(1.0, 1.0), "曾按下 → 抬起返回 true（标脏重绘）");
        assert!(!gauge.pressed, "抬起应复位 :pressed 态");
        assert!(!gauge.on_mouse_release(1.0, 1.0), "重复抬起无可复位 → 返回 false（零开销）");

        assert!(gauge.on_mouse_hover(true), "进入悬停 → 跃变报 true");
        assert!(gauge.hovered, "悬停态应置位");
        assert!(!gauge.on_mouse_hover(true), "悬停未变 → 不应重报");
        assert!(gauge.on_mouse_hover(false), "离开悬停 → 跃变报 true");
        assert!(!gauge.on_mouse_hover(false), "已离开再离开 → 无变化");
    }
}
