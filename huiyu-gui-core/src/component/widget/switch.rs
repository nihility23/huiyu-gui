//! 开关控件模块
//! 提供胶囊形开关组件，选中使用主题色、未选中置灰，带圆形滑块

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
    /// 标签文字颜色（未设置则用内置中性灰）
    pub text_color: Option<Color>,
    /// 开态标签文字（显示在开关右侧）
    pub active_text: Option<String>,
    /// 关态标签文字（显示在开关左侧）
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

    /// 是否配置了两侧外部标签（文字或图片）。
    /// 外部标签绘于胶囊 bounds 之外且随开/关切换内容，增量重绘无法清除旧标签像素，
    /// 故点击切换时据此决定是否强制一次全量渲染以杜绝残影。
    pub fn has_external_label(&self) -> bool {
        self.active_text.is_some()
            || self.inactive_text.is_some()
            || self.active_image.is_some()
            || self.inactive_image.is_some()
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

    /// 绘制当前态一侧的外部标签（图片 + 文字，图片在左、文字在右）。
    /// 内容为空则直接返回；开态显示 active-* 于右侧，关态显示 inactive-* 于左侧。
    fn render_label(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        const GAP: f32 = 6.0;   // 胶囊与标签间距
        const INNER: f32 = 4.0; // 图片与文字间距
        let font_size = 14.0;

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
        let draw_w = self.draw_width();
        let draw_h = self.draw_height();
        let draw_x = self.draw_x();
        let draw_y = self.draw_y();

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
        } else {
            if self.is_hovered {
                Color::rgb(120, 120, 128) // 未选中 hover 稍亮灰
            } else {
                // 未选中：优先用配置的 inactive_color，否则内置灰
                self.inactive_color.unwrap_or(Color::rgb(90, 90, 96))
            }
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
        let knob_padding = 2.0;
        let knob_diameter = draw_h - knob_padding * 2.0;
        let knob_x = if self.checked {
            draw_x + draw_w - knob_diameter - knob_padding
        } else {
            draw_x + knob_padding
        };
        let knob_y = draw_y + knob_padding;
        let knob_radius = Radius::new_with_same(Unit::Px((knob_diameter / 2.0) as i32));
        let knob_rect = Rectangle::new_with_radius(
            knob_x as i32, knob_y as i32,
            knob_diameter as i32, knob_diameter as i32,
            knob_radius,
        );
        let knob_color = Color::rgb(255, 255, 255);
        let knob_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(knob_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_rect, knob_draw_attr)));

        // 绘制两侧外部标签（随当前态只显示一侧：开态右、关态左）
        self.render_label(render);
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
        // checked/color/inactive-color/text-color/active-text/inactive-text 等可解析字段交由派生宏统一绑定。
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
        assert!(s.has_external_label(), "配置文字后应判定为有外部标签");
    }
}
