//! Tab 选项卡组件模块
//! 支持多标签页切换，通过 UI 文件定义标签页，支持子组件布局

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::widget_trait::{Widget, Clickable};
use crate::operation::hoverable::Hoverable;

/// 单个标签页定义
pub struct TabPage {
    /// 标签页标题
    pub title: String,
    /// 标签页内容模板（来自 UI 文件中的子组件）
    pub content_template: Option<Component>,
    /// 标签页宽度（根据标题文本自动计算）
    pub width: f32,
}

impl TabPage {
    pub fn new(title: &str) -> Self {
        let width = 20.0 + title.len() as f32 * 9.0; // padding + estimated text width
        Self {
            title: title.to_string(),
            content_template: None,
            width,
        }
    }
}

/// Tab 选项卡组件
pub struct TabControl {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// 标签页列表
    pages: Vec<TabPage>,
    /// 当前选中的标签页索引
    pub selected_index: usize,
    /// 标签栏高度
    pub tab_height: f32,
    /// 标签页内边距
    pub tab_padding: f32,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 当前悬停的标签索引
    pub hovered_tab: Option<usize>,
    /// 是否按下
    is_pressed: bool,

    /// 背景颜色
    pub background_color: Option<Color>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 边框宽度
    pub border_width: Option<f32>,
    /// 边框圆角
    pub border_radius: f32,
}

impl TabControl {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            pages: Vec::new(),
            selected_index: 0,
            tab_height: 36.0,
            tab_padding: 16.0,
            is_focused: false,
            hovered_tab: None,
            is_pressed: false,
            background_color: None,
            border_color: None,
            border_width: None,
            border_radius: 0.0,
        }
    }

    /// 添加标签页
    pub fn add_page(&mut self, title: &str) -> usize {
        let index = self.pages.len();
        self.pages.push(TabPage::new(title));
        index
    }

    /// 添加带模板的标签页
    pub fn add_page_with_template(&mut self, title: &str, template: Component) -> usize {
        let index = self.pages.len();
        let mut page = TabPage::new(title);
        page.content_template = Some(template);
        self.pages.push(page);
        index
    }

    /// 选择标签页
    pub fn select_page(&mut self, index: usize) {
        if index < self.pages.len() && index != self.selected_index {
            self.selected_index = index;
        }
    }

    /// 获取标签页数量
    pub fn get_page_count(&self) -> usize {
        self.pages.len()
    }

    /// 获取当前选中标签标题
    pub fn get_selected_title(&self) -> Option<&str> {
        self.pages.get(self.selected_index).map(|p| p.title.as_str())
    }

    /// 处理鼠标点击，返回被点击的标签页索引
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.tab_height {
            return None;
        }

        let mut x_offset = self.x;
        for (i, page) in self.pages.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + page.width {
                self.select_page(i);
                self.is_pressed = true;
                return Some(i);
            }
            x_offset += page.width;
        }
        None
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_pressed = false;
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.tab_height {
            self.hovered_tab = None;
            return;
        }

        let mut x_offset = self.x;
        for (i, page) in self.pages.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + page.width {
                self.hovered_tab = Some(i);
                return;
            }
            x_offset += page.width;
        }
        self.hovered_tab = None;
    }

    /// 获取选中标签页的克隆数据（用于事件回调）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        if self.selected_index < self.pages.len() {
            Some(Box::new(self.selected_index))
        } else {
            None
        }
    }

    // ========== 模板辅助方法（与 List/Tree 一致） ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => {
                let unit_str = unit.as_deref();
                Some(match unit_str {
                    Some("hx") => *n,
                    Some("dp") => n * 96.0 / 160.0,
                    Some("pt") => n * 96.0 / 72.0,
                    Some("px") => *n,
                    _ => *n,
                })
            }
            _ => None,
        })
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::MatchParent))
    }

    /// 计算 HLayout 中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        // (x, width, height, component)
        let mut positions = Vec::new();
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;

        for child in &layout.children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else {
                let w = self.get_attr_px(child, "width").unwrap_or(80.0);
                x_offset += w;
            }
        }

        let remaining_width = (item_w - x_offset).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        let mut x_offset = 0.0f32;
        for child in &layout.children {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else {
                self.get_attr_px(child, "width").unwrap_or(80.0)
            };
            let h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            positions.push((item_x + x_offset, w, h, child));
            x_offset += w;
        }
        positions
    }

    // ========== 渲染辅助方法 ==========

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        use crate::component::widget::widget_trait::parse_color;
        let theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(theme.border_color)
        } else if self.is_focused {
            theme.border_focused_color
        } else {
            theme.border_color
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
            let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
            let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
            let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
        }
    }

    /// 渲染标签页内容模板
    fn render_template_content(&self, render: &mut dyn Render, template: &Component, content_y: f32, content_h: f32) {
        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, self.x + 8.0, content_y + 8.0, self.width - 16.0, content_h - 16.0);
            for (child_x, child_w, child_h, child) in child_positions {
                self.render_child_component(render, child, child_x, content_y + 8.0, child_w, child_h);
            }
        } else if template.tag == "VLayout" {
            let mut child_y = content_y + 8.0;
            let space = self.get_attr_px(template, "space").unwrap_or(0.0);
            for (i, child) in template.children.iter().enumerate() {
                let child_h = if self.is_match_parent(child, "height") {
                    content_h - 16.0
                } else {
                    self.get_attr_px(child, "height").unwrap_or(content_h - 16.0)
                };
                let child_w = if self.is_match_parent(child, "width") {
                    self.width - 16.0
                } else {
                    self.get_attr_px(child, "width").unwrap_or(self.width - 16.0)
                };
                let child_x = self.x + 8.0;
                self.render_child_component(render, child, child_x, child_y, child_w, child_h);
                child_y += child_h + if i < template.children.len() - 1 { space } else { 0.0 };
            }
        } else {
            // 单个组件作为模板
            self.render_child_component(render, template, self.x + 16.0, content_y + 16.0, self.width - 32.0, content_h - 32.0);
        }
    }

    /// 渲染子组件：先尝试手动渲染已知组件，否则用 create_widget 创建临时实例
    fn render_child_component(&self, render: &mut dyn Render, component: &Component, x: f32, y: f32, width: f32, height: f32) {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        // 先尝试用已知组件类型手动渲染
        match component.tag.as_str() {
            "Label" | "Text" => {
                self.render_label_at(render, component, x, y, width, height);
                return;
            }
            "Button" => {
                self.render_button_at(render, component, x, y, width, height);
                return;
            }
            _ => {}
        }

        // 其他组件使用 create_widget 创建临时实例并渲染
        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        if let Some(widget_ptr) = create_widget(component, &layout, 1.0) {
            if let Ok(mut w) = widget_ptr.lock() {
                w.render(render);
            }
        }
    }

    fn render_label_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_item_text_color);

        let h_align = component.attributes.get("h-align")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                _ => None,
            });

        let text_width = raw_text.len() as f32 * font_size * 0.6;
        let text_x = match h_align.as_deref() {
            Some("center") => x + (width - text_width) / 2.0,
            Some("right") => x + width - text_width - 5.0,
            _ => x + 10.0,
        };

        let text_y = y + (height - font_size) / 2.0;

        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_bg_normal);

        let text_color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_text_normal);

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本居中
        let text_width = raw_text.len() as f32 * font_size * 0.6;
        let text_x = x + (width - text_width) / 2.0;
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }
}

// ======================== Widget trait 实现 ========================

impl Widget for TabControl {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        if self.pages.is_empty() {
            return;
        }

        // 内容区域
        let content_y = self.y + self.tab_height;
        let content_h = self.height - self.tab_height;

        // 内容区域背景
        let content_bg = if let Some(ref bg) = self.background_color {
            *bg
        } else {
            theme.surface_color
        };
        let content_rect = Rectangle::new(self.x as i32, content_y as i32, self.width as i32, content_h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(content_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(content_bg))))));

        // 标签栏背景
        let header_bg = Color::rgb(38, 38, 42);
        let header_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.tab_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_bg))))));

        // 渲染每个标签
        let mut x_offset = self.x;
        for (i, page) in self.pages.iter().enumerate() {
            let is_selected = i == self.selected_index;
            let is_hovered = self.hovered_tab == Some(i);

            // 标签背景
            let tab_color = if is_selected {
                theme.surface_color
            } else if is_hovered {
                Color::rgba(100, 150, 250, 40)
            } else {
                Color::rgb(38, 38, 42)
            };
            let tab_rect = Rectangle::new(x_offset as i32, self.y as i32, page.width as i32, self.tab_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(tab_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tab_color))))));

            // 选中标签底部指示线
            if is_selected {
                let indicator_height = 2.0_f32;
                let indicator_width = page.width * 0.7;
                let indicator_x = x_offset + (page.width - indicator_width) / 2.0;
                let indicator_y = self.y + self.tab_height - indicator_height;
                let indicator_rect = Rectangle::new(indicator_x as i32, indicator_y as i32, indicator_width as i32, indicator_height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(indicator_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
            }

            // 标签文本
            let text_color = if is_selected {
                theme.primary_color
            } else if is_hovered {
                theme.on_surface_color
            } else {
                Color::rgb(160, 160, 170)
            };
            let font_size = 13.0;
            let text_y = self.y + (self.tab_height - font_size) / 2.0;
            let text = Text::new((x_offset + self.tab_padding / 2.0) as i32, text_y as i32, page.title.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            render.draw_shape(Shape::Text(ShapeAttr(text,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

            // 标签分隔线
            if i > 0 {
                let sep_x = x_offset;
                let sep_rect = Rectangle::new(sep_x as i32, (self.y + 8.0) as i32, 1, (self.tab_height - 16.0) as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(sep_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
            }

            x_offset += page.width;
        }

        // 标签栏底部分隔线
        let bottom_line = Rectangle::new(self.x as i32, (self.y + self.tab_height - 1.0) as i32, self.width as i32, 1);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

        // 内容区域边框
        self.draw_border(render);

        // 渲染选中标签页的内容模板
        if self.selected_index < self.pages.len() {
            if let Some(ref template) = self.pages[self.selected_index].content_template {
                self.render_template_content(render, template, content_y, content_h);
            } else {
                // 默认内容：显示标签页标题
                let page = &self.pages[self.selected_index];
                let content_text = Text::new((self.x + 16.0) as i32, (content_y + 16.0) as i32, page.title.clone())
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(content_text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
            }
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

// ======================== Clickable trait 实现 ========================

impl Clickable for TabControl {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== Hoverable trait 实现 ========================

impl Hoverable for TabControl {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        // 内联悬停逻辑（避免与固有方法 handle_mouse_move 递归冲突）
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.tab_height {
            self.hovered_tab = None;
            return;
        }

        let mut x_offset = self.x;
        for (i, page) in self.pages.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + page.width {
                self.hovered_tab = Some(i);
                return;
            }
            x_offset += page.width;
        }
        self.hovered_tab = None;
    }

    fn is_hovered(&self) -> bool {
        self.hovered_tab.is_some()
    }
}
