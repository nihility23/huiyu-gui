//! 折叠面板控件模块
//! 提供可折叠/展开的面板列表组件，类似手风琴效果

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 折叠面板项
#[derive(Clone)]
pub struct CollapseItem {
    /// 面板标题
    pub title: String,
    /// 面板内容文本
    pub content: String,
    /// 是否展开
    pub is_expanded: bool,
    /// 是否禁用（禁用后不可折叠/展开）
    pub disabled: bool,
}

impl CollapseItem {
    pub fn new(title: &str, content: &str) -> Self {
        Self {
            title: title.to_string(),
            content: content.to_string(),
            is_expanded: false,
            disabled: false,
        }
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// 折叠模式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CollapseMode {
    /// 可同时展开多个面板
    Multiple,
    /// 手风琴模式，同时只能展开一个面板
    Accordion,
}

/// 折叠面板控件结构体
/// 提供可折叠/展开的面板列表，支持手风琴模式
pub struct Collapse {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 面板项列表
    pub items: Vec<CollapseItem>,
    /// 折叠模式
    pub mode: CollapseMode,
    /// 面板头部高度
    pub header_height: f32,
    /// 面板内容行高
    pub content_line_height: f32,
    /// 面板内容内边距
    pub content_padding: f32,
    /// 头部背景颜色
    pub header_bg_color: Color,
    /// 头部悬停背景颜色
    pub header_hover_bg_color: Color,
    /// 头部禁用背景颜色
    pub header_disabled_bg_color: Color,
    /// 头部文字颜色
    pub header_text_color: Color,
    /// 头部悬停文字颜色
    pub header_hover_text_color: Color,
    /// 头部禁用文字颜色
    pub header_disabled_text_color: Color,
    /// 内容区域背景颜色
    pub content_bg_color: Color,
    /// 内容区域文字颜色
    pub content_text_color: Color,
    /// 分割线颜色
    pub border_color: Color,
    /// 展开箭头颜色
    pub arrow_color: Color,
    /// 悬停的面板索引
    pub hovered_header: Option<usize>,
    /// 边框圆角半径
    pub border_radius: f32,
}

impl Collapse {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            items: Vec::new(),
            mode: CollapseMode::Multiple,
            header_height: 40.0,
            content_line_height: 22.0,
            content_padding: 16.0,
            header_bg_color: Color::rgb(55, 55, 65),
            header_hover_bg_color: Color::rgb(65, 65, 78),
            header_disabled_bg_color: Color::rgb(45, 45, 52),
            header_text_color: Color::rgb(220, 220, 230),
            header_hover_text_color: Color::rgb(240, 240, 250),
            header_disabled_text_color: Color::rgb(100, 100, 110),
            content_bg_color: Color::rgb(42, 42, 50),
            content_text_color: Color::rgb(180, 180, 195),
            border_color: Color::rgb(70, 70, 82),
            arrow_color: Color::rgb(160, 160, 175),
            hovered_header: None,
            border_radius: 0.0,
        }
    }

    /// 添加面板项
    pub fn add_item(&mut self, title: &str, content: &str) {
        self.items.push(CollapseItem::new(title, content));
    }

    /// 添加面板项（带展开状态）
    pub fn add_item_with_expanded(&mut self, title: &str, content: &str, expanded: bool) {
        self.items.push(CollapseItem::new(title, content).with_expanded(expanded));
    }

    /// 切换指定面板的展开/折叠状态
    pub fn toggle(&mut self, index: usize) {
        if index >= self.items.len() || self.items[index].disabled {
            return;
        }

        if self.mode == CollapseMode::Accordion {
            // 手风琴模式：先折叠所有面板，再展开当前面板
            let should_expand = !self.items[index].is_expanded;
            for item in &mut self.items {
                item.is_expanded = false;
            }
            self.items[index].is_expanded = should_expand;
        } else {
            self.items[index].is_expanded = !self.items[index].is_expanded;
        }
    }

    /// 展开指定面板
    pub fn expand(&mut self, index: usize) {
        if index >= self.items.len() || self.items[index].disabled {
            return;
        }
        if self.mode == CollapseMode::Accordion {
            for item in &mut self.items {
                item.is_expanded = false;
            }
        }
        self.items[index].is_expanded = true;
    }

    /// 折叠指定面板
    pub fn collapse(&mut self, index: usize) {
        if index < self.items.len() {
            self.items[index].is_expanded = false;
        }
    }

    /// 展开所有面板
    pub fn expand_all(&mut self) {
        if self.mode == CollapseMode::Accordion {
            // 手风琴模式下只展开第一个非禁用面板
            if let Some(idx) = self.items.iter().position(|i| !i.disabled) {
                self.expand(idx);
            }
        } else {
            for item in &mut self.items {
                if !item.disabled {
                    item.is_expanded = true;
                }
            }
        }
    }

    /// 折叠所有面板
    pub fn collapse_all(&mut self) {
        for item in &mut self.items {
            item.is_expanded = false;
        }
    }

    /// 计算指定面板内容区域的高度
    fn content_height(&self, item: &CollapseItem) -> f32 {
        if !item.is_expanded {
            return 0.0;
        }
        // 根据内容文本行数计算高度
        let line_count = self.content_line_count(&item.content);
        let text_height = line_count as f32 * self.content_line_height;
        text_height + self.content_padding * 2.0
    }

    /// 估算文本行数
    fn content_line_count(&self, text: &str) -> usize {
        let lines = text.lines().count();
        if lines == 0 { 1 } else { lines }
    }

    /// 计算所有面板的总高度
    pub fn total_height(&self) -> f32 {
        let mut total = 0.0;
        for item in &self.items {
            total += self.header_height;
            total += self.content_height(item);
        }
        total
    }

    /// 检测点击位置对应的面板索引
    /// 返回 Some(index) 表示点击了第 index 个面板的头部
    pub fn hit_test_header(&self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y {
            return None;
        }

        let mut current_y = self.y;
        for (i, item) in self.items.iter().enumerate() {
            let header_top = current_y;
            let header_bottom = current_y + self.header_height;

            if my >= header_top && my < header_bottom {
                return Some(i);
            }

            current_y = header_bottom + self.content_height(item);
        }

        None
    }

    /// 处理鼠标点击，切换面板展开/折叠
    /// 返回被切换的面板索引
    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        let index = self.hit_test_header(mx, my)?;
        self.toggle(index);
        Some(index)
    }

    /// 处理鼠标移动，更新悬停状态
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.hovered_header = self.hit_test_header(mx, my);
    }
}

impl Collapse {
    pub fn render(&self, render: &mut dyn Render) {
        if self.items.is_empty() {
            return;
        }

        // 整体背景
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(38, 38, 46))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let mut current_y = self.y;

        for (i, item) in self.items.iter().enumerate() {
            let is_hovered = self.hovered_header == Some(i);

            // ===== 渲染面板头部 =====
            let header_bg = if item.disabled {
                self.header_disabled_bg_color
            } else if is_hovered {
                self.header_hover_bg_color
            } else {
                self.header_bg_color
            };

            let header_rect = Rectangle::new(
                self.x as i32,
                current_y as i32,
                self.width as i32,
                self.header_height as i32,
            );
            let header_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, header_draw_attr)));

            // 渲染展开/折叠箭头
            let arrow_text = if item.is_expanded { "v" } else { ">" };
            let arrow_color = if item.disabled {
                self.header_disabled_text_color
            } else {
                self.arrow_color
            };
            let arrow_font_size = 12.0;
            let arrow_shape = Text::new(
                (self.x + 12.0) as i32,
                (current_y + (self.header_height - arrow_font_size) / 2.0) as i32,
                arrow_text.to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), arrow_font_size));
            let arrow_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Text(ShapeAttr(arrow_shape, arrow_draw_attr)));

            // 渲染标题文字
            let title_color = if item.disabled {
                self.header_disabled_text_color
            } else if is_hovered {
                self.header_hover_text_color
            } else {
                self.header_text_color
            };
            let title_font_size = 14.0;
            let title_shape = Text::new(
                (self.x + 32.0) as i32,
                (current_y + (self.header_height - title_font_size) / 2.0) as i32,
                item.title.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), title_font_size));
            let title_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color)));
            render.draw_shape(Shape::Text(ShapeAttr(title_shape, title_draw_attr)));

            // 头部分割线
            let line_rect = Rectangle::new(
                self.x as i32,
                (current_y + self.header_height - 1.0) as i32,
                self.width as i32,
                1,
            );
            let line_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(line_rect, line_draw_attr.clone())));

            current_y += self.header_height;

            // ===== 渲染面板内容 =====
            if item.is_expanded {
                let content_h = self.content_height(item);

                // 内容区域背景
                let content_rect = Rectangle::new(
                    self.x as i32,
                    current_y as i32,
                    self.width as i32,
                    content_h as i32,
                );
                let content_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.content_bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(content_rect, content_draw_attr)));

                // 内容文字
                let text_x = self.x + self.content_padding;
                let mut text_y = current_y + self.content_padding;

                for line in item.content.lines() {
                    let line_shape = Text::new(
                        text_x as i32,
                        text_y as i32,
                        line.to_string(),
                    ).with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
                    let text_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.content_text_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(line_shape, text_draw_attr)));
                    text_y += self.content_line_height;
                }

                // 内容底部分割线
                let bottom_line = Rectangle::new(
                    self.x as i32,
                    (current_y + content_h - 1.0) as i32,
                    self.width as i32,
                    1,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, line_draw_attr)));

                current_y += content_h;
            }
        }

        // 外边框
        let border_draw_attr = DrawAttr::new()
            .stroke_attr(huiyu_gui_graphics::attr::StrokeAttr::new()
                .line_width(1)
                .color_style(ColorStyle::Color(self.border_color)));
        let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
    }
}

impl Widget for Collapse {
    fn render(&self, render: &mut dyn Render) {
        Collapse::render(self, render);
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

    /// 声明为可点击组件：注册表基座点击路径以 `as_clickable().is_some()` 作为门禁，
    /// 未实现 Clickable 时 Collapse 的标题点击分支（handle_click → toggle + 派发事件）
    /// 永远不会被执行。返回 Some(self) 方能解锁展开/收起及 @click/@change 回调。
    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }
}

/// Collapse 实现 Clickable 仅为满足 `as_clickable` 门禁所需（点击展开/收起与事件
/// 派发在注册表 handle_mouse_click 的 Collapse 分支内以 handle_click 具体处理）。
/// on_click/set_click_callback 在此不承载逻辑：面板切换依赖点击命中的具体索引，
/// DSL 的 @click/@change 回调由注册表 callback_handlers 按事件类型分发，二者皆无需在此实现。
impl crate::component::widget::widget_trait::Clickable for Collapse {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
