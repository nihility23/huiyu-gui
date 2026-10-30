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
//! 数据源共用：两通道第一行都绑模型字段 `score`，按钮 ±10 同时驱动 A/B 刷新。

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::widget_trait::{widget_common_attr, Widget};
use huiyu_gui::core::theme::Color;
use huiyu_gui::core::ui::custom_widget::{
    describe_custom_widget, get_attr_color, get_attr_float, register_custom_widget, CustomWidget,
};
use huiyu_gui::huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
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
    /// 演示分数（0..100）：A 通道 ScoreCard 的 `score` 形参实参与 B 通道 Gauge 的
    /// `value` 属性共同绑定这一个字段。
    pub score: String,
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
/// 刻意只用 [`Widget`] 必填 7 方法 + `set_attr`/`dsl_id` 覆写实现——不依赖任何内部私有基建，
/// 证明「应用侧 Rust 组件最小实现集」成立（M22·B0 口径）。
pub struct GaugeWidget {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    value: f32,
    max: f32,
    bar_color: Color,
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

        // 2. 填充条：宽度按 value/max 比例（clamp 0..1）
        let ratio = if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let fill_w = (self.width * ratio) as i32;
        if fill_w > 0 {
            let fill = Rectangle::new(self.x as i32, (mid_y - 8.0) as i32, fill_w, 16);
            let fill_attr =
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.bar_color.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(fill, fill_attr)));
        }

        // 3. 数值文本（组件自绘，字体沿用框架惯例 Microsoft YaHei）
        let label = format!("Gauge(Rust)  {:.0} / {:.0}", self.value, self.max);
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
}

/// 标记 trait：声明为 M22·B 通道自定义组件（零必填方法，与 Widget 叠加）。
impl CustomWidget for GaugeWidget {}

/// B 通道工厂：自读静态属性初值（B3 辅助），运行期绑定属性由 `set_attr` 重放补齐。
fn gauge_factory(component: &Component, _layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    let mut gauge = GaugeWidget::default();
    gauge.value = get_attr_float(component, "value").unwrap_or(0.0);
    gauge.max = get_attr_float(component, "max").unwrap_or(100.0);
    if let Some(c) = get_attr_color(component, "color") {
        gauge.bar_color = c;
    }
    Some(Box::new(gauge))
}

/// 注册 B 通道 Gauge 组件（在 `lib.rs::configure()` 应用装配期调用一次即可）。
///
/// [`describe_custom_widget`] 声明属性元数据，使其经 catalog 第二来源（C1）进入设计器目录。
pub fn register() {
    describe_custom_widget("Gauge", &["value", "max", "color"]);
    register_custom_widget("Gauge", gauge_factory);
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CustomComponentDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：初始化演示分数。
    async fn on_create(&mut self) {
        self.score = "72".to_string();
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
    use super::register;
    use huiyu_gui::core::catalog::{entry, CatalogSource};
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::core::ui::is_registered_custom_widget;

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
        // 回调齐备
        for h in ["score_up", "score_down", "score_reset", "goto_examples_home"] {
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
}
