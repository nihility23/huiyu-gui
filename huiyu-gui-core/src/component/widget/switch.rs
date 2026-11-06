//! 开关控件模块
//! 提供胶囊形开关组件，选中使用主题色、未选中置灰，带圆形滑块；
//! 文字标签有两种排布：画在胶囊**两侧外部**（默认，历史行为）或画在胶囊**内部**
//! （`inline-text`，与滑块分居两侧，放不下自动省略号截断）。

/// 内联文字模式：文字与胶囊边缘 / 滑块之间的单侧呼吸间距。
const INLINE_PAD: f32 = 8.0;
/// 滑块与胶囊边缘的间距（与既有绘制口径一致）。
const KNOB_PAD: f32 = 2.0;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use std::sync::Arc;

/// 解码后的标签图片（设置属性时解码缓存，渲染时直接使用）
struct DecodedImage {
    data: Arc<Vec<u8>>,
    width: u32,
    height: u32,
}

/// 从资源加载标签图片（统一经 AssetProvider + image 解码，与 Slider 图标一致）
fn load_image(path: &str) -> Option<DecodedImage> {
    let d = crate::common::asset_image::load_rgba(path)?;
    Some(DecodedImage { data: d.data, width: d.width, height: d.height })
}

#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Switch {
    #[bind(skip)]
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub checked: bool,
    #[bind(skip)]
    pub is_focused: bool,
    #[bind(skip)]
    pub is_hovered: bool,
    /// 选中时的颜色，可通过 color 属性配置
    #[bind("color")]
    pub active_color: Option<Color>,
    /// 未选中（关态）轨道颜色（未设置则用内置灰）
    pub inactive_color: Option<Color>,
    /// 标签文字颜色（未设置则用内置中性灰；内联模式下缺省为白色）
    pub text_color: Option<Color>,
    /// 标签文字字号（外部与内联共用，缺省 14 与历史硬编码一致）
    pub font_size: f32,
    /// 内联文字模式：把 `active-text` / `inactive-text` 画在胶囊**内部**、与滑块分居两侧
    /// （Element 风格 `inline-prompt`）。false = 画在胶囊两侧外部（历史行为）。
    #[bind("inline-prompt")]
    pub inline_text: bool,
    /// 内联模式下是否按文字**实测**宽度自适应撑开胶囊。
    /// DSL 里 `width` 缺省或写 `wrap_content` 才为 true（工厂臂判定，渲染期拿不到属性形态）；
    /// 写了固定 px 则胶囊止于该宽、文字以省略号截断。
    #[bind(skip)]
    pub auto_width: bool,
    /// 开态标签文字（内联模式画在胶囊内，否则画在开关右侧）
    pub active_text: Option<String>,
    /// 关态标签文字（内联模式画在胶囊内，否则画在开关左侧）
    pub inactive_text: Option<String>,
    /// 开态标签图片路径（显示在开关右侧，需解码故不走字段宏）
    #[bind(skip)]
    pub active_image: Option<String>,
    /// 关态标签图片路径（显示在开关左侧，需解码故不走字段宏）
    #[bind(skip)]
    pub inactive_image: Option<String>,
    /// 开态图片解码缓存
    #[bind(skip)]
    decoded_active: Option<DecodedImage>,
    /// 关态图片解码缓存
    #[bind(skip)]
    decoded_inactive: Option<DecodedImage>,
}

impl Switch {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: 0,
            x, y,
            width, height,
            checked: false,
            is_focused: false,
            is_hovered: false,
            active_color: None,
            inactive_color: None,
            text_color: None,
            font_size: 14.0,
            inline_text: false,
            auto_width: false,
            active_text: None,
            inactive_text: None,
            active_image: None,
            inactive_image: None,
            decoded_active: None,
            decoded_inactive: None,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    /// 设置开态标签文字
    pub fn set_active_text(&mut self, text: &str) {
        self.active_text = Some(text.to_string());
    }

    /// 设置关态标签文字
    pub fn set_inactive_text(&mut self, text: &str) {
        self.inactive_text = Some(text.to_string());
    }

    /// 设置开态标签图片并解码缓存
    pub fn set_active_image(&mut self, path: &str) {
        self.active_image = Some(path.to_string());
        self.decoded_active = load_image(path);
    }

    /// 设置关态标签图片并解码缓存
    pub fn set_inactive_image(&mut self, path: &str) {
        self.inactive_image = Some(path.to_string());
        self.decoded_inactive = load_image(path);
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    /// 是否配置了**外部**标签（绘于胶囊 bounds 之外）。
    /// 外部标签随开/关切换内容，增量重绘只刷新 Switch 自身区域、无法清除另一侧的旧标签
    /// 像素（残影），故点击切换时据此决定是否强制一次全量渲染。
    /// 内联模式（`inline_text`）下文字画在胶囊内部，胶囊每帧整块重画，不属外部标签。
    pub fn has_external_label(&self) -> bool {
        if self.active_image.is_some() || self.inactive_image.is_some() {
            return true;
        }
        !self.inline_text && (self.active_text.is_some() || self.inactive_text.is_some())
    }

    /// 实际绘制高度：为布局高度的一半
    fn draw_height(&self) -> f32 {
        (self.height / 2.0).max(12.0)
    }

    /// 实际绘制宽度：为布局宽度的 2/3
    fn draw_width(&self) -> f32 {
        (self.width * 2.0 / 3.0).max(24.0)
    }

    /// 绘制时的水平偏移，使开关在布局区域内水平居中
    fn draw_x(&self) -> f32 {
        self.x + (self.width - self.draw_width()) / 2.0
    }

    /// 绘制时的垂直偏移，使开关在布局区域内垂直居中
    fn draw_y(&self) -> f32 {
        self.y + (self.height - self.draw_height()) / 2.0
    }

    /// 计算外部标签内容盒左起点 x（纯几何，供单测）。
    /// `on_right=true` 贴胶囊右侧起点，否则贴左侧（右边缘对齐胶囊左边减去间距，故减去总宽）。
    fn label_content_x(&self, total_width: f32, on_right: bool, gap: f32) -> f32 {
        let draw_x = self.draw_x();
        let draw_w = self.draw_width();
        if on_right {
            draw_x + draw_w + gap
        } else {
            draw_x - gap - total_width
        }
    }

    /// 内联模式下的胶囊高度：布局盒**即**胶囊（不再取 `height / 2`），
    /// 并兜住一个下限使文字纵向放得下（字号 + 上下呼吸）。固定盒高时垂直居中。
    fn inline_capsule_height(&self) -> f32 {
        self.height.max(self.font_size + INLINE_PAD)
    }

    /// 内联模式下文字可用宽度：胶囊宽减去滑块占位与两侧呼吸间距（纯几何，供单测）。
    /// 滑块总占位 = 直径 + 单侧 `KNOB_PAD`（另一侧贴胶囊边缘）。
    pub(crate) fn inline_text_avail(capsule_w: f32, knob_d: f32) -> f32 {
        (capsule_w - knob_d - KNOB_PAD - INLINE_PAD * 2.0).max(0.0)
    }

    /// 完整显示宽 `text_w` 的文字所需的胶囊宽（与 [`inline_text_avail`] 互逆，供单测与自适应分支）。
    pub(crate) fn inline_needed_width(text_w: f32, knob_d: f32) -> f32 {
        text_w + knob_d + KNOB_PAD + INLINE_PAD * 2.0
    }

    /// 两态内联文字中较长者的实测宽度。
    /// 自适应宽度按**两态最大值**取，使胶囊不随开/关切换而变宽变窄。
    fn inline_text_width(&self, render: &dyn huiyu_gui_graphics::render::Render) -> f32 {
        let active = self
            .active_text
            .as_deref()
            .map(|t| render.get_text_width(t, self.font_size))
            .unwrap_or(0.0);
        let inactive = self
            .inactive_text
            .as_deref()
            .map(|t| render.get_text_width(t, self.font_size))
            .unwrap_or(0.0);
        active.max(inactive)
    }

    /// 内联文字起点 x：开态滑块在右 → 文字左对齐贴左内缘；
    /// 关态滑块在左 → 文字右对齐贴右内缘（文字始终落在滑块对侧）。
    fn inline_text_x(&self, capsule_x: f32, capsule_w: f32, text_w: f32) -> f32 {
        if self.checked {
            capsule_x + INLINE_PAD
        } else {
            capsule_x + capsule_w - INLINE_PAD - text_w
        }
    }

    /// 绘制内联文字（胶囊内部、滑块对侧）：可用宽不足时以省略号截断，绝不越出胶囊。
    fn render_inline_label(
        &self,
        render: &mut dyn huiyu_gui_graphics::render::Render,
        capsule_x: f32,
        capsule_y: f32,
        capsule_w: f32,
        capsule_h: f32,
        knob_d: f32,
    ) {
        let Some(full) = (if self.checked {
            self.active_text.as_deref()
        } else {
            self.inactive_text.as_deref()
        })
        .filter(|t| !t.is_empty()) else {
            return;
        };

        let avail = Self::inline_text_avail(capsule_w, knob_d);
        let natural = render.get_text_width(full, self.font_size);
        let drawn = if natural > avail {
            crate::component::widget::button::truncate_text_to_width(render, full, self.font_size, avail)
        } else {
            full.to_string()
        };
        if drawn.is_empty() {
            return;
        }

        let text_w = render.get_text_width(&drawn, self.font_size);
        let x = self.inline_text_x(capsule_x, capsule_w, text_w);
        let y = capsule_y + (capsule_h - self.font_size) / 2.0;
        // 内联文字压在色块上，缺省用白色（与截图观感一致），`text-color` 可覆写。
        let color = self.text_color.unwrap_or(Color::rgb(255, 255, 255));
        let text_shape = Text::new(x as i32, y as i32, drawn)
            .with_font(Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape, draw_attr)));
    }

    /// 绘制当前态一侧的外部标签（图片 + 文字，图片在左、文字在右）。
    /// 内容为空则直接返回；开态显示 active-* 于右侧，关态显示 inactive-* 于左侧。
    fn render_label(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        const GAP: f32 = 6.0;   // 胶囊与标签间距
        const INNER: f32 = 4.0; // 图片与文字间距
        let font_size = self.font_size;

        let (text, image, on_right) = if self.checked {
            (self.active_text.as_deref(), self.decoded_active.as_ref(), true)
        } else {
            (self.inactive_text.as_deref(), self.decoded_inactive.as_ref(), false)
        };
        if text.is_none() && image.is_none() {
            return;
        }

        let draw_h = self.draw_height();
        let draw_y = self.draw_y();

        // 图片按轨道高度等比缩放（限高不超过轨道）
        let (img_w, img_h) = match image {
            Some(im) if im.height > 0 => {
                let s = (draw_h / im.height as f32).min(1.0);
                (im.width as f32 * s, im.height as f32 * s)
            }
            _ => (0.0, 0.0),
        };
        let text_w = text.map(|t| render.get_text_width(t, font_size)).unwrap_or(0.0);
        let inner = if img_w > 0.0 && text_w > 0.0 { INNER } else { 0.0 };
        let total = img_w + inner + text_w;

        let mut cursor = self.label_content_x(total, on_right, GAP);

        // 图片
        if let Some(im) = image {
            if img_w > 0.0 {
                let iy = draw_y + (draw_h - img_h) / 2.0;
                let img_data = ImageData::new(im.data.clone(), im.width, im.height, cursor, iy, img_w, img_h);
                render.draw_shape(Shape::Image(img_data));
                cursor += img_w + inner;
            }
        }

        // 文字
        if let Some(t) = text {
            let ty = draw_y + (draw_h - font_size) / 2.0;
            let color = self.text_color.unwrap_or(Color::rgb(96, 98, 102));
            let text_shape = Text::new(cursor as i32, ty as i32, t.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        }
    }
}

impl crate::component::widget::widget_trait::Widget for Switch {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        let theme = crate::theme::get_theme();

        // 几何：内联文字模式下「布局盒 = 胶囊」（文字要装得下，不再做 ×2/3、÷2 的缩水）；
        // 否则沿用历史口径——胶囊在布局盒内居中，宽 ×2/3、高 ÷2，两侧留给外部标签。
        let (draw_x, draw_y, draw_w, draw_h, knob_d) = if self.inline_text {
            let h = self.inline_capsule_height();
            let d = (h - KNOB_PAD * 2.0).max(1.0);
            let w = if self.auto_width {
                // 自适应：按两态文字较长者的实测宽度撑开（切换不跳宽），且不窄于声明宽
                self.width.max(Self::inline_needed_width(self.inline_text_width(render), d))
            } else {
                // 固定宽：胶囊止于声明宽，文字放不下则由 render_inline_label 截断
                self.width.max(d + KNOB_PAD + INLINE_PAD * 2.0)
            };
            (self.x, self.y + (self.height - h) / 2.0, w, h, d)
        } else {
            let h = self.draw_height();
            (
                self.draw_x(),
                self.draw_y(),
                self.draw_width(),
                h,
                h - KNOB_PAD * 2.0,
            )
        };

        // 选中颜色：优先使用 active_color，否则使用主题 primary_color
        let active = self.active_color.unwrap_or(theme.primary_color);

        // 胶囊背景色：选中主题色，未选中灰色
        let track_color = if self.checked {
            if self.is_hovered {
                Color::rgba(
                    (active.red as f32 * 1.15).min(255.0) as u8,
                    (active.green as f32 * 1.15).min(255.0) as u8,
                    (active.blue as f32 * 1.15).min(255.0) as u8,
                    255,
                )
            } else {
                active
            }
        } else if self.is_hovered {
            // 未选中 hover：配了关态色就在其基础上提亮（与开态同口径），否则用内置亮灰
            match self.inactive_color {
                Some(c) => Color::rgba(
                    (c.red as f32 * 1.15).min(255.0) as u8,
                    (c.green as f32 * 1.15).min(255.0) as u8,
                    (c.blue as f32 * 1.15).min(255.0) as u8,
                    255,
                ),
                None => Color::rgb(120, 120, 128),
            }
        } else {
            // 未选中：优先用配置的 inactive_color，否则内置灰
            self.inactive_color.unwrap_or(Color::rgb(90, 90, 96))
        };

        // 绘制胶囊轨道（圆角矩形，半径为高度的一半）
        let radius = (draw_h / 2.0) as i32;
        let track_radius = Radius::new_with_same(Unit::Px(radius));
        let track_rect = Rectangle::new_with_radius(
            draw_x as i32, draw_y as i32,
            draw_w as i32, draw_h as i32,
            track_radius,
        );
        let track_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, track_draw_attr)));

        // 绘制圆形滑块
        let knob_padding = KNOB_PAD;
        let knob_x = if self.checked {
            draw_x + draw_w - knob_d - knob_padding
        } else {
            draw_x + knob_padding
        };
        let knob_y = draw_y + knob_padding;
        let knob_radius = Radius::new_with_same(Unit::Px((knob_d / 2.0) as i32));
        let knob_rect = Rectangle::new_with_radius(
            knob_x as i32, knob_y as i32,
            knob_d as i32, knob_d as i32,
            knob_radius,
        );
        let knob_color = Color::rgb(255, 255, 255);
        let knob_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(knob_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_rect, knob_draw_attr)));

        // 当前态一侧的标签：内联模式画在胶囊内部，否则画在胶囊外部（开态右、关态左）
        if self.inline_text {
            self.render_inline_label(render, draw_x, draw_y, draw_w, draw_h, knob_d);
        } else {
            self.render_label(render);
        }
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

    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 图片系列需解码副作用（#[bind(skip)]），手动路由到带加载的 setter。
        match attr_name {
            "active-image" => { self.set_active_image(value); return; }
            "inactive-image" => { self.set_inactive_image(value); return; }
            _ => {}
        }
        // checked/color/inactive-color/text-color/font-size/inline-text/active-text/inactive-text
        // 等可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl crate::component::widget::widget_trait::Clickable for Switch {
    fn on_click(&mut self) {
        self.toggle();
    }

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    // Switch::new(0,0,60,32)：draw_w=40, draw_x=10, draw_h=16, draw_y=8
    fn sample() -> Switch {
        Switch::new(0.0, 0.0, 60.0, 32.0)
    }

    #[test]
    fn label_content_x_on_right_uses_capsule_right_edge() {
        let s = sample();
        // 右：draw_x(10) + draw_w(40) + gap(6) = 56
        assert_eq!(s.label_content_x(20.0, true, 6.0), 56.0);
    }

    #[test]
    fn label_content_x_on_left_anchors_before_capsule() {
        let s = sample();
        // 左：draw_x(10) - gap(6) - total(20) = -16
        assert_eq!(s.label_content_x(20.0, false, 6.0), -16.0);
    }

    #[test]
    fn set_attr_binds_text_and_colors_via_derive() {
        let mut s = sample();
        s.set_attr("active-text", "开");
        s.set_attr("inactive-text", "关");
        s.set_attr("text-color", "#ff0000");
        s.set_attr("inactive-color", "#00ff00");
        assert_eq!(s.active_text.as_deref(), Some("开"));
        assert_eq!(s.inactive_text.as_deref(), Some("关"));
        assert!(s.text_color.is_some(), "text-color 应被派生宏解析");
        assert!(s.inactive_color.is_some(), "inactive-color 应被派生宏解析");
    }

    #[test]
    fn set_attr_routes_image_to_loading_setter() {
        let mut s = sample();
        s.set_attr("active-image", "__missing__.png");
        // 路径被存储（解码失败为 None 无碍），且不走派生宏
        assert_eq!(s.active_image.as_deref(), Some("__missing__.png"));
    }

    #[test]
    fn has_external_label_tracks_text_and_image() {
        let mut s = sample();
        assert!(!s.has_external_label(), "无标签时不应触发全量渲染");
        s.set_attr("active-text", "开");
        assert!(s.has_external_label(), "配置外部文字后应判定为有外部标签");
    }

    /// 内联几何：文字可用宽与完整容纳所需胶囊宽互逆（共用同一套呼吸间距）。
    #[test]
    fn inline_avail_and_needed_width_are_inverse() {
        // 胶囊高 24 → 滑块直径 20；avail = 60 - 20 - 2 - 16 = 22
        assert_eq!(Switch::inline_text_avail(60.0, 20.0), 22.0);
        // 反推：22 宽文字所需胶囊宽恰为 60
        assert_eq!(Switch::inline_needed_width(22.0, 20.0), 60.0);
        // 胶囊被滑块占满时不为负
        assert_eq!(Switch::inline_text_avail(20.0, 20.0), 0.0);
    }

    /// 内联模式：胶囊高取布局盒高（只兜「字号 + 呼吸」下限），不再取 `height / 2`。
    #[test]
    fn inline_capsule_height_uses_box_with_font_floor() {
        let mut s = sample(); // 60x32
        assert_eq!(s.inline_capsule_height(), 32.0);
        s.font_size = 20.0;
        // 盒高 32 仍容得下 20px 字（20 + 8 < 32）
        assert_eq!(s.inline_capsule_height(), 32.0);
        s.font_size = 30.0;
        // 字号过大时抬高到 30 + 8，避免文字压出胶囊
        assert_eq!(s.inline_capsule_height(), 38.0);
    }

    /// 内联文字始终落在滑块对侧：开态贴左内缘，关态右对齐贴右内缘。
    #[test]
    fn inline_text_x_sits_opposite_the_knob() {
        let mut s = sample();
        s.inline_text = true;
        s.checked = true;
        // 开态：100 + INLINE_PAD(8)
        assert_eq!(s.inline_text_x(100.0, 200.0, 50.0), 108.0);
        s.checked = false;
        // 关态：100 + 200 - 8 - 50
        assert_eq!(s.inline_text_x(100.0, 200.0, 50.0), 242.0);
    }

    /// 内联文字画在胶囊内部，不属于「外部标签」——切换时无需强制全量重绘（无残影来源）。
    #[test]
    fn inline_text_is_not_an_external_label() {
        let mut s = sample();
        s.set_attr("active-text", "开");
        s.set_attr("inline-text", "true");
        assert!(!s.has_external_label(), "内联文字不应按外部标签触发全量渲染");
        s.set_attr("inactive-image", "__missing__.png");
        assert!(s.has_external_label(), "图片仍画在胶囊外，须触发全量渲染");
    }

    /// 运行期绑定：`inline-text` / `inline-prompt` 别名与 `font-size` 均由派生宏接住。
    #[test]
    fn set_attr_binds_inline_text_and_font_size() {
        let mut s = sample();
        s.set_attr("inline-text", "true");
        assert!(s.inline_text, "inline-text 应写入字段");
        s.set_attr("inline-text", "false");
        assert!(!s.inline_text, "写 false 应回到外部标签排布");
        s.set_attr("inline-prompt", "true");
        assert!(s.inline_text, "inline-prompt 别名应等价");
        s.set_attr("font-size", "18px");
        assert_eq!(s.font_size, 18.0, "font-size 应可运行期绑定");
    }

    /// `create_widget` 工厂臂应消费 `inline-text` / `font-size`，并按 `width` 形态决定自适应开关。
    #[test]
    fn dsl_inline_text_and_wrap_content_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |dsl: &str| {
            let comps = parse_layout(dsl);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Switch 应创建成功")
        };

        let fixed = build(r#"Switch { width: 160px height: 32px inline-text: true font-size: 16px
            checked: true active-text: "完整展示多个内容" inactive-text: "否" }"#);
        {
            let mut guard = fixed.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Switch>().expect("应为 Switch");
            assert!(s.inline_text, "inline-text 应落到字段");
            assert_eq!(s.font_size, 16.0, "font-size 应被工厂臂读取");
            assert_eq!(s.active_text.as_deref(), Some("完整展示多个内容"));
            assert_eq!(s.inactive_text.as_deref(), Some("否"));
            assert!(!s.auto_width, "写了固定 px 宽应走截断而非撑开");
        }

        let auto = build(r#"Switch { width: wrap_content height: wrap_content inline-prompt: true
            active-text: "完整展示多个内容" }"#);
        let mut guard = auto.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Switch>().expect("应为 Switch");
        assert!(s.inline_text, "inline-prompt 别名应等价落到字段");
        assert!(s.auto_width, "width 写 wrap_content 应启用按实测字宽撑开");
    }
}
