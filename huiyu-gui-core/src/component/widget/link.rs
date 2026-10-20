//! 文字链接控件模块
//! 提供可点击的文字超链接组件，仿 Element UI Link，支持多种语义类型、
//! 下划线开关、禁用状态与悬停变色

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, Clickable, ClickCallback, parse_color};

/// 链接语义类型，对应 Element UI 的 type 属性
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkType {
    /// 默认（正文色，悬停变主色蓝）
    Default,
    /// 主要（蓝）
    Primary,
    /// 成功（绿）
    Success,
    /// 提示（灰）
    Info,
    /// 危险（红）
    Danger,
    /// 警告（橙）
    Warning,
}

impl LinkType {
    /// 从字符串解析类型，未知值回落到 Default
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "primary" => LinkType::Primary,
            "success" => LinkType::Success,
            "info" => LinkType::Info,
            "danger" => LinkType::Danger,
            "warning" => LinkType::Warning,
            _ => LinkType::Default,
        }
    }

    /// 该类型的基础（未悬停）颜色，取自 Element UI 主题色
    pub fn base_color(&self) -> Color {
        match self {
            LinkType::Default => Color::rgb(48, 49, 51),   // #303133
            LinkType::Primary => Color::rgb(64, 158, 255), // #409EFF
            LinkType::Success => Color::rgb(103, 194, 58), // #67C23A
            LinkType::Info => Color::rgb(144, 147, 153),   // #909399
            LinkType::Danger => Color::rgb(245, 108, 108), // #F56C6C
            LinkType::Warning => Color::rgb(230, 162, 60), // #E6A23C
        }
    }

    /// 悬停时的颜色：Default 变主色蓝，其余向白色提亮（对应 Element 的 light-3）
    pub fn hover_color(&self) -> Color {
        match self {
            LinkType::Default => Color::rgb(64, 158, 255), // #409EFF
            other => lighten(&other.base_color(), 0.3),
        }
    }
}

/// 将颜色按比例向白色提亮，ratio 取值 0.0~1.0
fn lighten(color: &Color, ratio: f32) -> Color {
    let mix = |c: u8| -> u8 {
        let v = c as f32 + (255.0 - c as f32) * ratio;
        v.min(255.0).max(0.0) as u8
    };
    Color::rgb(mix(color.red), mix(color.green), mix(color.blue))
}

/// 文字链接控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Link {
    /// 链接的x坐标位置
    pub x: f32,
    /// 链接的y坐标位置
    pub y: f32,
    /// 链接的宽度
    pub width: f32,
    /// 链接的高度
    pub height: f32,
    /// 链接显示的文本
    pub text: String,
    /// 文本字体大小
    pub font_size: f32,
    /// 语义类型
    pub link_type: LinkType,
    /// 是否显示下划线（默认 true）
    pub underline: bool,
    /// 是否被禁用
    #[bind("disabled")]
    pub is_disabled: bool,
    /// 鼠标是否悬停
    #[bind(skip)]
    pub is_hovered: bool,
    /// 点击跳转的链接地址（可选）：非空时点击自动经平台能力槽打开——
    /// 桌面调起默认浏览器，Web 按 `target` 同页跳转/开新标签，Android/iOS 无操作；
    /// 同时仍派发 @click 供业务叠加处理
    pub href: Option<String>,
    /// 跳转方式（可选，仿 HTML target）：`_blank` 新标签页（仅 Web 有意义），
    /// 空/`_self` 当前页跳转；桌面由默认浏览器自行呈现，移动端忽略
    pub target: Option<String>,
    /// 前置图标（可选，作为文本前的字形/短字符绘制）
    pub icon: Option<String>,
    /// 显式文本颜色覆盖（可选，优先级高于类型色）
    #[bind("color")]
    pub text_color: Option<String>,
    /// 点击事件回调（私有）
    click_callback: Option<ClickCallback>,
}

impl Link {
    /// 创建一个新的文字链接实例
    pub fn new(x: f32, y: f32, width: f32, height: f32, text: &str) -> Self {
        Self {
            x, y, width, height,
            text: text.to_string(),
            font_size: 14.0,
            link_type: LinkType::Default,
            underline: true,
            is_disabled: false,
            is_hovered: false,
            href: None,
            target: None,
            icon: None,
            text_color: None,
            click_callback: None,
        }
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled
            && mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let hit = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        // 命中且配置了 href：自动经平台能力槽跳转（桌面默认浏览器 / Web 按 target /
        // Android・iOS no-op）。放在命中判定位而非 Clickable::on_click：顶层 registry、
        // ScrollView/Tab 内冒泡等全部点击路径都汇聚到本方法，单一收口不重不漏。
        if hit {
            if let Some(href) = self.href.as_deref() {
                crate::platform::open_url(href, self.target.as_deref().unwrap_or(""));
            }
        }
        hit
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
        if self.is_disabled {
            self.is_hovered = false;
        }
    }

    /// 计算当前应使用的文本颜色
    fn current_color(&self) -> Color {
        if self.is_disabled {
            return Color::rgb(192, 196, 204); // #c0c4cc
        }
        if let Some(ref c) = self.text_color {
            if let Some(parsed) = parse_color(c) {
                if self.is_hovered {
                    return lighten(&parsed, 0.3);
                }
                return parsed;
            }
        }
        if self.is_hovered {
            self.link_type.hover_color()
        } else {
            self.link_type.base_color()
        }
    }
}

impl Link {
    pub fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let color = self.current_color();

        // 图标（若为短字形则绘制在文本前，并预留间距）
        let mut content = String::new();
        let mut icon_width = 0.0f32;
        if let Some(ref icon) = self.icon {
            if !icon.is_empty() {
                content.push_str(icon);
                content.push(' ');
                icon_width = render.get_text_width(icon, self.font_size) + 4.0;
            }
        }
        content.push_str(&self.text);

        let full_w = render.get_text_width(&content, self.font_size);
        // 左对齐绘制文本
        let text_x = self.x;
        let text_y = self.y + (self.height - self.font_size) / 2.0;

        let text = Text::new(text_x as i32, text_y as i32, content)
            .with_font(huiyu_gui_ui::style::font::Font::new(theme.font_family.clone(), self.font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

        // 下划线：underline 为 true 时常显；禁用时不显示
        if self.underline && !self.is_disabled {
            let text_w = {
                let w = render.get_text_width(&self.text, self.font_size);
                if icon_width > 0.0 { full_w } else { w }
            };
            let base_y = text_y + self.font_size + 1.0;
            let rect = Rectangle::new(text_x as i32, base_y as i32, text_w.max(0.0) as i32, 1);
            let line_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, line_attr)));
        }
    }
}

impl Widget for Link {
    fn render(&self, render: &mut dyn Render) {
        Link::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    /// 声明为可交互组件：使 Link 在 ScrollView / Tab 等容器内也被纳入命中集合，
    /// 从而接收悬停（变色）与点击（@click）转发。顶层路径本就遍历全部 widget 处理其
    /// hover/click，此能力声明专为容器内场景补齐，与 Button 等既有可交互叶子组件一致。
    fn is_interactive(&self) -> bool {
        true
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // type 为枚举需字符串映射，不走字段宏。
        if attr_name == "type" {
            self.link_type = LinkType::from_str(value);
            return;
        }
        // 其余可解析字段（text/color/font-size/underline/disabled 等）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl Clickable for Link {
    fn on_click(&mut self) {
        if self.is_disabled {
            return;
        }
        if let Some(callback) = &mut self.click_callback {
            tracing::debug!("Link '{}' clicked", self.text);
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}
