//! 按钮控件模块
//! 提供可交互的按钮UI组件，支持多种状态（正常、悬停、按下、禁用）和自定义样式。
//!
//! 增强能力：
//! - **仅图标无文本**：`icon` 属性指向图标资源；当 `text` 为空时按钮居中绘制图标，
//!   `text` 非空时图标与文字作为整体居中并排。图标在构建期解码缓存，避免逐帧解码。
//! - **渐变背景 / 边框**：`background-color`、`border-color` 接受 CSS 风格的
//!   `linear-gradient(...)` 字符串（在 `.ui` 中必须整体加双引号，因词法器把 `,`/`;`
//!   视为分隔符且不识别括号）。字符串统一经共享的 `crate::ui::gradient_util::resolve_paint`
//!   解析为 `ColorStyle`，渐变由 tiny-skia 后端按图形包围盒**原生绘制**（填充与描边均支持，
//!   圆角与方角皆无需逐像素位图）。hover / clicked 态同样支持渐变。

use std::sync::Arc;

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, Clickable, ClickCallback, parse_color};

/// 按钮控件结构体
/// 一个可交互的按钮UI元素，支持点击事件处理和多种视觉状态
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Button {
    /// DSL 字符串标识（`id: "xxx"`）：由 `create_widget` 从 `id:` 属性经
    /// `Widget::set_dsl_id` 统一回填，供 `global_api::with_widget_by_id::<Button, _>`
    /// 按字符串 id 命令式命中（与 Tree/List/Canvas 的同名字段同构）。
    /// `#[bind(skip)]`：id 不是可绑定属性，不参与 `{{}}` 绑定重放。
    #[bind(skip)]
    pub id: String,
    /// 按钮的x坐标位置
    pub x: f32,
    /// 按钮的y坐标位置
    pub y: f32,
    /// 按钮的宽度
    pub width: f32,
    /// 按钮的高度
    pub height: f32,
    /// 按钮上显示的文本标签（为空时进入"仅图标"模式）
    #[bind("text")]
    pub label: String,
    /// 文本字体大小
    pub font_size: f32,
    /// 鼠标是否悬停在按钮上
    #[bind(skip)]
    pub is_hovered: bool,
    /// 按钮是否处于按下状态
    #[bind(skip)]
    pub is_pressed: bool,
    /// 按钮是否处于点击锁定（选中）状态：点击后保持高亮，再次点击取消
    #[bind(skip)]
    pub is_clicked: bool,
    /// 按钮是否被禁用（禁用时不可交互）
    #[bind(skip)]
    pub is_disabled: bool,
    /// 按钮是否处于【选中/激活】态（`:active`）：由框架常驻导航层经 `active-group` 单选管理，
    /// 非模型字段、不参与数据绑定。高亮优先级压在 `:hover` 之上（悬停不覆盖当前项高亮）。
    #[bind(skip)]
    pub is_active: bool,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 悬停状态的边框颜色（可选）
    pub hover_border_color: Option<String>,
    /// 悬停状态的文本颜色（可选）
    pub hover_text_color: Option<String>,
    /// 点击锁定态（:clicked）的背景颜色（可选）
    pub clicked_bg_color: Option<String>,
    /// 点击锁定态（:clicked）的边框颜色（可选）
    pub clicked_border_color: Option<String>,
    /// 点击锁定态（:clicked）的文本颜色（可选）
    pub clicked_text_color: Option<String>,
    /// 按下态（:pressed）的背景颜色（可选）
    pub pressed_bg_color: Option<String>,
    /// 按下态（:pressed）的边框颜色（可选）
    pub pressed_border_color: Option<String>,
    /// 按下态（:pressed）的文本颜色（可选）
    pub pressed_text_color: Option<String>,
    /// 选中态（:active）的背景颜色（可选，纯色或渐变字符串）
    pub active_bg_color: Option<String>,
    /// 选中态（:active）的边框颜色（可选）
    pub active_border_color: Option<String>,
    /// 选中态（:active）的文本颜色（可选）
    pub active_text_color: Option<String>,
    /// 选中态（:active）左侧竖条指示器颜色（可选；`active_bar_width>0` 时生效）
    pub active_bar_color: Option<String>,
    /// 选中态（:active）左侧竖条宽度（逻辑像素，0=不画竖条）
    pub active_bar_width: f32,
    /// 互斥选组名（`active-group`）：同组内点击自动单选；None=不参与选组。
    /// 供 `WidgetRegistry` 建组索引与 `set_active_by_key` 可编程设置。
    pub active_group: Option<String>,
    /// 选组内的取值（`active-value`）：`set_active_by_key(group, key)` 按此匹配本按钮。
    pub active_value: Option<String>,
    /// 文本颜色（可选，支持颜色字符串解析）
    #[bind("color")]
    pub text_color: Option<String>,
    /// 背景颜色（可选，纯色或 `linear-gradient(...)` 渐变字符串）
    #[bind("background-color")]
    pub bg_color: Option<String>,
    /// 图标资源路径（可选，支持"仅有图标、无文本"的按钮）
    /// 走方法型 setter `set_icon`（需解码位图），不参与字段宏绑定。
    #[bind(skip)]
    pub icon: Option<String>,
    /// 图标绘制宽度（逻辑像素，目标尺寸，与源图缩放无关）
    pub icon_width: f32,
    /// 图标绘制高度（逻辑像素）
    pub icon_height: f32,
    /// 内容水平对齐：`"left"` / `"center"`（默认）/ `"right"`，控制「图标+文字」整体在按钮内的水平摆放。
    /// 空串按 `center` 处理，保持历史行为（对未显式指定 `h-align` 的既有按钮零回归）。
    pub h_align: String,
    /// 内容垂直对齐：`"top"` / `"center"`（默认）/ `"bottom"`，控制「图标+文字」整体在按钮内的垂直摆放。
    /// 空串按 `center` 处理：图标/文字仍各自相对按钮高度垂直居中（与历史行为逐像素等价、零回归）。
    pub v_align: String,
    /// 内容左内边距（逻辑像素）：`h-align: "left"` 时作为图标起始 x 相对按钮左缘的留白；
    /// `center` 时作为左侧最小留白参与居中偏移（与 `padding-right` 一起决定可用宽度）。
    pub padding_left: f32,
    /// 内容右内边距（逻辑像素）：`h-align: "right"` 贴右时的留白；`center` 时与 `padding-left` 对称收窄可用宽。
    pub padding_right: f32,
    /// 内容上内边距（逻辑像素）：`v-align: "top"` 时作为内容顶部相对按钮上缘的留白；`center` 时参与垂直可用高。
    pub padding_top: f32,
    /// 内容下内边距（逻辑像素）：`v-align: "bottom"` 贴底时的留白；`center` 时与 `padding-top` 对称收窄可用高。
    pub padding_bottom: f32,
    /// 已解码的图标 RGBA 位图（构建期加载缓存，避免逐帧解码）
    icon_data: Option<Arc<Vec<u8>>>,
    /// 图标源图宽（像素）
    #[bind(skip)]
    icon_img_w: u32,
    /// 图标源图高（像素）
    #[bind(skip)]
    icon_img_h: u32,
    /// 点击事件回调函数（私有）
    click_callback: Option<ClickCallback>,
}

/// 按钮核心功能的实现
impl Button {
    /// 创建一个新的按钮实例
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            label: label.to_string(),
            font_size: 14.0,
            is_hovered: false,
            is_pressed: false,
            is_clicked: false,
            is_disabled: false,
            is_active: false,
            border_width: None,
            border_color: None,
            border_radius: 4.0,
            hover_bg_color: None,
            hover_border_color: None,
            hover_text_color: None,
            clicked_bg_color: None,
            clicked_border_color: None,
            clicked_text_color: None,
            pressed_bg_color: None,
            pressed_border_color: None,
            pressed_text_color: None,
            active_bg_color: None,
            active_border_color: None,
            active_text_color: None,
            active_bar_color: None,
            active_bar_width: 0.0,
            active_group: None,
            active_value: None,
            text_color: None,
            bg_color: None,
            icon: None,
            icon_width: 18.0,
            icon_height: 18.0,
            h_align: String::new(),
            v_align: String::new(),
            padding_left: 0.0,
            padding_right: 0.0,
            padding_top: 0.0,
            padding_bottom: 0.0,
            icon_data: None,
            icon_img_w: 0,
            icon_img_h: 0,
            click_callback: None,
        }
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    /// 设置图标源路径并解码缓存到位图字段。加载失败时清空位图（不绘制图标）。
    pub fn set_icon(&mut self, path: &str) {
        self.icon = Some(path.to_string());
        match crate::common::asset_image::load_rgba(path) {
            Some(d) => {
                self.icon_img_w = d.width;
                self.icon_img_h = d.height;
                self.icon_data = Some(d.data);
            }
            None => {
                tracing::warn!("Button 图标加载失败: {}", path);
                self.icon_data = None;
                self.icon_img_w = 0;
                self.icon_img_h = 0;
            }
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    /// 翻转点击锁定（选中）态：点击一次进入 `:clicked` 高亮，再次点击退出。
    /// 仅当 `.ui` 为按钮配置了 `:clicked` 样式时才会产生视觉变化。
    pub fn toggle_clicked(&mut self) {
        if !self.is_disabled {
            self.is_clicked = !self.is_clicked;
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }
}

impl Button {
    pub fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        tracing::debug!("Button::render called: x={}, y={}, w={}, h={}, label='{}', icon={:?}",
                       self.x, self.y, self.width, self.height, self.label, self.icon);

        let theme = crate::theme::get_theme();

        // 背景 ColorStyle：按状态优先级选择「自定义字符串或主题兜底」，字符串可为纯色或渐变；
        // 统一经共享的 resolve_paint 解析，渐变由渲染后端按矩形包围盒原生绘制（无需位图）。
        let bg_style: ColorStyle = if self.is_disabled {
            ColorStyle::Color(theme.button_bg_disabled)
        } else if self.is_active {
            // active 压在 pressed/hovered/normal 之上：悬停不覆盖当前项高亮。
            crate::ui::gradient_util::resolve_paint(self.active_bg_color.as_ref(), theme.button_bg_normal)
        } else if self.is_pressed {
            crate::ui::gradient_util::resolve_paint(self.pressed_bg_color.as_ref(), theme.button_bg_pressed)
        } else if self.is_clicked && self.clicked_bg_color.is_some() {
            crate::ui::gradient_util::resolve_paint(self.clicked_bg_color.as_ref(), theme.button_bg_normal)
        } else if self.is_hovered {
            crate::ui::gradient_util::resolve_paint(self.hover_bg_color.as_ref(), theme.button_bg_hover)
        } else {
            crate::ui::gradient_util::resolve_paint(self.bg_color.as_ref(), theme.button_bg_normal)
        };

        let actual_border_width = self.border_width.unwrap_or(2.0);
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        // 边框 ColorStyle：与状态关联，同样支持纯色/渐变。
        let border_style: ColorStyle = if self.border_color.is_some() {
            crate::ui::gradient_util::resolve_paint(self.border_color.as_ref(), theme.button_border_normal)
        } else if self.is_disabled {
            ColorStyle::Color(theme.button_border_disabled)
        } else if self.is_active {
            crate::ui::gradient_util::resolve_paint(self.active_border_color.as_ref(), theme.button_border_normal)
        } else if self.is_pressed {
            crate::ui::gradient_util::resolve_paint(self.pressed_border_color.as_ref(), theme.button_border_pressed)
        } else if self.is_clicked && self.clicked_border_color.is_some() {
            crate::ui::gradient_util::resolve_paint(self.clicked_border_color.as_ref(), theme.button_border_normal)
        } else if self.is_hovered {
            crate::ui::gradient_util::resolve_paint(self.hover_border_color.as_ref(), theme.button_border_hover)
        } else {
            ColorStyle::Color(theme.button_border_normal)
        };

        if radius > 0.0 {
            // 圆角：合并 fill+stroke 到一次绘制，避免分开绘制产生间隙和角落"十"字；
            // 背景/边框若为渐变，后端按同一圆角矩形包围盒分别计算端点。
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let button_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let mut draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            if actual_border_width > 0.0 {
                draw_attr = draw_attr
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            }
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));
        } else {
            // 方角：背景用单矩形填充；边框纯色时走四矩形（保持既有像素观感、规避 stroke 截断毛边），
            // 渐变时改走一次描边（四矩形各自渐变会割裂）。
            let button_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, bg_attr)));

            if actual_border_width > 0.0 {
                match border_style {
                    ColorStyle::Color(c) => {
                        draw_square_border(render, self.x, self.y, self.width, self.height, actual_border_width, c);
                    }
                    ColorStyle::Gradient(_) => {
                        let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                        let stroke_attr = DrawAttr::new().stroke_attr(
                            StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, stroke_attr)));
                    }
                    ColorStyle::None => {}
                }
            }
        }

        // 选中左侧竖条指示器：active 且配置了宽度时，在按钮矩形左内缘画一条竖条（高=按钮高）。
        if self.is_active && self.active_bar_width > 0.0 {
            if let Some(ref color_str) = self.active_bar_color {
                if let Some(c) = parse_color(color_str) {
                    let bar_w = self.active_bar_width.min(self.width);
                    let bar_rect = Rectangle::new(self.x as i32, self.y as i32, bar_w as i32, self.height as i32);
                    let bar_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bar_rect, bar_attr)));
                }
            }
        }

        // 文字颜色：状态优先级 active > pressed > clicked > hover > normal（禁用固定灰）。
        let text_color = if self.is_disabled {
            Color::rgb(120, 120, 130)
        } else if self.is_active && self.active_text_color.is_some() {
            self.active_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_pressed && self.pressed_text_color.is_some() {
            self.pressed_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_clicked && self.clicked_text_color.is_some() {
            self.clicked_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_hovered {
            self.hover_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if let Some(ref color) = self.text_color {
            parse_color(color).unwrap_or(Color::rgb(255, 255, 255))
        } else {
            theme.button_text_color
        };

        // ===== 内容排布：图标 + 文本（任一或两者），整体水平垂直居中 =====
        // 指定宽度可能小于内容宽度：预留左右内边距后按可用宽裁剪文本，超出以省略号截断，
        // 保证文字不越出按钮边界（宽度自适应 wrap_content 时可用宽 >= 文本宽，不触发截断）。
        let has_icon = self.icon_data.is_some();
        let label_empty = self.label.is_empty();
        let gap = if has_icon && !label_empty { 6.0 } else { 0.0 };
        let icon_w = self.icon_width;
        let icon_h = self.icon_height;
        // 单侧内缩：边框 + 呼吸间距，使文本/图标不贴边、不越过圆角与边框。
        let inner_pad = actual_border_width + 8.0;
        let avail_w = (self.width - inner_pad * 2.0).max(0.0);
        let icon_part = if has_icon { icon_w + gap } else { 0.0 };
        let text_avail = (avail_w - icon_part).max(0.0);
        // 文本按需截断（仅指定宽度不足时生效），并以裁剪后宽度参与居中。
        let (draw_label, text_w) = if label_empty {
            (String::new(), 0.0)
        } else {
            let natural = render.get_text_width(&self.label, self.font_size);
            if natural > text_avail {
                let truncated = truncate_text_to_width(render, &self.label, self.font_size, text_avail);
                let tw = render.get_text_width(&truncated, self.font_size);
                (truncated, tw)
            } else {
                (self.label.clone(), natural)
            }
        };
        let group_w = icon_part + text_w;
        // 内容水平对齐：默认居中（历史行为）；`left` 从 padding-left 起排；`right` 贴右内缘（留 padding-right）。
        let halign = self.h_align.trim().to_ascii_lowercase();
        let left_edge = actual_border_width.max(self.padding_left);
        let right_edge = actual_border_width.max(self.padding_right);
        let start_x = if halign == "left" {
            self.x + left_edge
        } else if halign == "right" {
            (self.x + self.width - right_edge - group_w).max(self.x)
        } else {
            // center：在左右内缘之间居中（padding-left/right 缺省为 0 时逐像素等价于历史公式）
            let usable_w = (self.width - left_edge - right_edge).max(0.0);
            self.x + left_edge + (usable_w - group_w) / 2.0
        };

        // 内容垂直对齐：默认居中（历史行为：图标/文字各自相对按钮高垂直居中）；
        // `top`/`bottom` 把「图标+文字」整块按 padding-top/bottom 贴顶/贴底摆放。
        let valign = self.v_align.trim().to_ascii_lowercase();
        let top_edge = actual_border_width.max(self.padding_top);
        let bottom_edge = actual_border_width.max(self.padding_bottom);
        // 整块内容高度取图标与字号的较大者。
        let content_h = if has_icon { icon_h.max(self.font_size) } else { self.font_size };
        let usable_h = (self.height - top_edge - bottom_edge).max(0.0);
        let group_y = if valign == "top" {
            self.y + top_edge
        } else if valign == "bottom" {
            (self.y + self.height - bottom_edge - content_h).max(self.y)
        } else {
            self.y + top_edge + (usable_h - content_h) / 2.0
        };
        // 图标与文字在整块内各自垂直居中（center 默认时逐像素等价于历史的各自独立居中）。
        let icon_y = group_y + (content_h - icon_h) / 2.0;
        let text_y = group_y + (content_h - self.font_size) / 2.0;

        // 图标（无文本时独占居中；有文本时置于文字左侧）
        if let Some(ref data) = self.icon_data {
            let ix = start_x;
            render.draw_image(data, self.icon_img_w, self.icon_img_h, ix, icon_y, icon_w, icon_h);
        }

        // 文本
        if !draw_label.is_empty() {
            let text_x = start_x + icon_part;
            let text = Text::new(text_x as i32, text_y as i32, draw_label)
                .with_font(huiyu_gui_ui::style::font::Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }
    }
}

/// 将文本按可用宽度裁剪：超出则以省略号（...）截断，保证测量宽度不超过 `max_w`。
/// 采用与居中排布一致的 `get_text_width` 度量，从末尾逐字回退直至放得下。
fn truncate_text_to_width(render: &dyn Render, text: &str, font_size: f32, max_w: f32) -> String {
    const ELLIPSIS: &str = "...";
    let ellipsis_w = render.get_text_width(ELLIPSIS, font_size);
    // 连省略号都放不下：不显示文本
    if max_w <= ellipsis_w {
        return String::new();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let mut candidate: String = chars.iter().collect();
        candidate.push_str(ELLIPSIS);
        if render.get_text_width(&candidate, font_size) <= max_w {
            return candidate;
        }
    }
    // 至少保证省略号可容纳（入口已确认 max_w > ellipsis_w）
    ELLIPSIS.to_string()
}

impl Widget for Button {
    fn render(&self, render: &mut dyn Render) {
        Button::render(self, render);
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

    /// DSL 字符串 `id` 访问器：接入 `global_api::with_widget_by_id::<Button, _>` 通配命中。
    fn dsl_id(&self) -> &str {
        &self.id
    }

    /// DSL 字符串 `id` 写入器：`create_widget` 拿到 `id:` 属性后统一回填。
    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // icon 是方法型 setter（需解码位图），先于字段宏处理。
        if attr_name == "icon" {
            self.set_icon(value);
            return;
        }
        // 禁用/启用：`is_disabled` 字段名与 DSL 属性名 `disabled`/`enabled` 不一致，
        // 派生宏白名单不覆盖，故显式处理（支持 `disabled: {{field}}` 数据绑定即时置灰）。
        if attr_name == "disabled" {
            self.is_disabled = matches!(value.trim(), "true" | "1" | "on");
            return;
        }
        if attr_name == "enabled" {
            self.set_enabled(!matches!(value.trim(), "false" | "0" | "off"));
            return;
        }
        // 其余可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl Clickable for Button {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            tracing::debug!("Button '{}' clicked, executing callback", self.label);
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}

// ============================ 边框辅助绘制 ============================
//
// 渐变字符串的解析（is_gradient_str / parse_linear_gradient / resolve_paint）已上移到
// 共享模块 `crate::ui::gradient_util`，供全组件复用；渐变背景/边框的渲染改由
// tiny-skia 后端按包围盒原生支持，不再逐像素生成位图。

/// 无圆角时用四条矩形绘制边框（与既有单色路径一致），避免 stroke 整数截断毛边。
fn draw_square_border(render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, border_width: f32, color: Color) {
    use huiyu_gui_graphics::attr::FillAttr;
    let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    let bw = border_width as i32;

    let top_rect = Rectangle::new(x as i32, y as i32, width as i32, bw);
    render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));

    let bottom_rect = Rectangle::new(x as i32, (y + height - border_width) as i32, width as i32, bw);
    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));

    let left_rect = Rectangle::new(x as i32, y as i32, bw, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));

    let right_rect = Rectangle::new((x + width - border_width) as i32, y as i32, bw, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证 `h-align`/`v-align` 与四向 `padding-*` 经 `BindableWidget` 宏接线回填，且带 px 的值被 `parse_f32` 剥离。
    /// 这是 home.ui 左导航按钮「图标+文字」对齐与工具条图标按钮四周留白生效的前提。
    #[test]
    fn h_align_and_padding_left_are_bound() {
        let mut b = Button::new(0.0, 0.0, 200.0, 32.0, "示例与教程");
        // 默认零回归：未指定即空串/0.0（render 走居中分支）。
        assert_eq!(b.h_align, "");
        assert_eq!(b.v_align, "");
        assert_eq!(b.padding_left, 0.0);
        assert_eq!(b.padding_right, 0.0);
        assert_eq!(b.padding_top, 0.0);
        assert_eq!(b.padding_bottom, 0.0);
        // DSL kebab 属性名应命中宏生成的 match 分支。
        assert!(b.set_bound_attr("h-align", "left"));
        assert_eq!(b.h_align, "left");
        assert!(b.set_bound_attr("v-align", "top"));
        assert_eq!(b.v_align, "top");
        // padding-* 带 px：parse_f32 应剥离单位为对应数值（与 font-size:13px 同路径）。
        assert!(b.set_bound_attr("padding-left", "10px"));
        assert_eq!(b.padding_left, 10.0);
        assert!(b.set_bound_attr("padding-right", "8px"));
        assert_eq!(b.padding_right, 8.0);
        assert!(b.set_bound_attr("padding-top", "4px"));
        assert_eq!(b.padding_top, 4.0);
        assert!(b.set_bound_attr("padding-bottom", "6px"));
        assert_eq!(b.padding_bottom, 6.0);
    }

    /// `id:` 经 `create_widget` 统一回填到 `Widget::dsl_id`，使 Button 可被
    /// `WidgetRegistry::with_widget_by_id::<Button, _>` 按字符串 id 命中并命令式改写。
    #[test]
    fn dsl_id_is_backfilled_and_addressable_by_id() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Button { id: "btn_save" text: "保存" width: 80px height: 30px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        assert_eq!(ptr.lock().unwrap().dsl_id(), "btn_save", "create_widget 应回填 id");

        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        reg.insert(7, ptr);
        // 空 id 不误命中（所有未声明 id 的 Button 其 dsl_id 亦为空串）。
        assert!(!reg.with_widget_by_id::<Button, _>("", |_| {}), "空 id 不应命中任何组件");
        assert!(
            reg.with_widget_by_id::<Button, _>("btn_save", |b| b.label = "已保存".into()),
            "带 id 的 Button 应被通配门面命中"
        );
        assert!(reg.with_widget_by_id::<Button, _>("btn_save", |b| {
            assert_eq!(b.label, "已保存", "回调应拿到同一个实例");
        }));
    }
}
