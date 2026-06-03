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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionMode {
    None,
    Single,
    Multiple,
}

pub struct List {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pub item_count: usize,
    pub item_height: f32,
    item_layout_template: Option<Component>,

    pub selection_mode: SelectionMode,
    selected_index: Option<usize>,

    pub scroll_offset: f32,
    pub is_focused: bool,
    hovered_index: Option<usize>,
    is_pressed: bool,

    // 滚动条拖动状态
    is_dragging_scrollbar: bool,
    scrollbar_drag_start_y: f32,
    scrollbar_drag_start_offset: f32,

    pub background_color: Option<Color>,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    pub hover_bg_color: Option<String>,
}

impl List {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            item_count: 0,
            item_height: 50.0,
            item_layout_template: None,
            selection_mode: SelectionMode::Single,
            selected_index: None,
            scroll_offset: 0.0,
            is_focused: false,
            hovered_index: None,
            is_pressed: false,
            is_dragging_scrollbar: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset: 0.0,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
        }
    }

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

    fn is_wrap_content(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::WrapContent))
    }

    pub fn set_item_layout_template(&mut self, template: Component) {
        tracing::debug!("List::set_item_layout_template called with tag={}, children={}", template.tag, template.children.len());
        self.item_layout_template = Some(template);
    }

    pub fn set_item_count(&mut self, count: usize) {
        tracing::debug!("List::set_item_count called with count={}", count);
        self.item_count = count;
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    fn resolve_index_var(text: &str, index: usize) -> String {
        text.replace("$index", &index.to_string())
    }

    /// 计算HLayout中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(&self, layout: &'a Component, item_y: f32, item_height: f32) -> Vec<(f32, f32, &'a Component)> {
        // (x, width, component)
        let mut positions = Vec::new();
        let total_width = self.width;
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;

        // 第一遍：统计固定宽度和match_parent数量
        for child in &layout.children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else {
                let w = self.get_attr_px(child, "width").unwrap_or(80.0);
                x_offset += w;
            }
        }

        // match_parent的子组件平分剩余宽度
        let remaining_width = (total_width - x_offset).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // 第二遍：计算每个子组件的位置
        let mut x_offset = 0.0f32;
        for child in &layout.children {
            let (w, h) = if self.is_match_parent(child, "width") {
                (match_parent_width, item_height)
            } else {
                (self.get_attr_px(child, "width").unwrap_or(80.0), item_height)
            };

            let h = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_height)
            };

            tracing::debug!("calc_hlayout_child_positions: child tag={}, x_offset={}, w={}, h={}", 
                child.tag, x_offset, w, h);

            positions.push((self.x + x_offset, w, child));
            x_offset += w;
        }

        tracing::debug!("calc_hlayout_child_positions: total positions={}, self.x={}, self.width={}", 
            positions.len(), self.x, self.width);

        positions
    }

    fn render_hlayout_item(&self, render: &mut dyn Render, layout: &Component, item_y: f32, index: usize) {
        let item_height = self.get_attr_px(layout, "height").unwrap_or(self.item_height);

        tracing::debug!("render_hlayout_item: item_y={}, item_height={}, index={}, children={}", 
            item_y, item_height, index, layout.children.len());

        // 渲染HLayout背景
        let bg_color = layout.attributes.get("background-color")
            .or(layout.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));

        if let Some(color) = bg_color {
            let rect = Rectangle::new(self.x as i32, item_y as i32, self.width as i32, item_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        // 计算子组件位置并渲染
        let child_positions = self.calc_hlayout_child_positions(layout, item_y, item_height);
        for (child_x, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_height)
            };

            let tag = child.tag.as_str();
            match tag {
                "Label" | "Text" => {
                    self.render_label_at(render, child, child_x, item_y, child_width, child_height, index);
                }
                "Button" => {
                    self.render_button_at(render, child, child_x, item_y, child_width, child_height, index);
                }
                _ => {}
            }
        }
    }

    fn render_label_at(&self, render: &mut dyn Render, component: &Component, x: f32, y: f32, width: f32, height: f32, index: usize) {
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = Self::resolve_index_var(&raw_text, index);

        tracing::debug!("render_label_at: raw_text='{}', text='{}', x={}, y={}, width={}, height={}, index={}", 
            raw_text, text, x, y, width, height, index);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(Color::rgb(220, 220, 220));

        let h_align = component.attributes.get("h-align")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                _ => None,
            });

        let text_width = text.len() as f32 * font_size * 0.6;
        let text_x = match h_align.as_deref() {
            Some("center") => x + (width - text_width) / 2.0,
            Some("right") => x + width - text_width - 5.0,
            _ => x + 10.0,
        };

        let text_y = y + (height - font_size) / 2.0;

        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(&self, render: &mut dyn Render, component: &Component, x: f32, y: f32, width: f32, height: f32, index: usize) {
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = Self::resolve_index_var(&raw_text, index);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(Color::rgb(60, 60, 70));

        let text_color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(Color::rgb(220, 220, 220));

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本居中
        let text_width = text.len() as f32 * font_size * 0.6;
        let text_x = x + (width - text_width) / 2.0;
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn draw_item_background(&self, render: &mut dyn Render, y: f32, item_h: f32, is_hovered: bool, is_selected: bool) {
        let bg_color = if is_selected {
            Color::rgba(100, 150, 250, 100)
        } else if is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::component::widget::widget_trait::parse_color(hover_bg)
                    .unwrap_or(Color::rgb(70, 70, 80))
            } else {
                Color::rgb(70, 70, 80)
            }
        } else if let Some(ref bg) = self.background_color {
            *bg
        } else {
            Color::rgb(50, 50, 55)
        };

        tracing::debug!("draw_item_background: y={}, item_h={}, bg_color={:?}", y, item_h, bg_color);

        let radius = self.border_radius.min(self.width.min(item_h) / 2.0);
        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let rect = Rectangle::new_with_radius(self.x as i32, y as i32, self.width as i32, item_h as i32, rounded_radius);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, item_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    fn draw_border(&self, render: &mut dyn Render) {
        use crate::component::widget::widget_trait::parse_color;

        tracing::debug!("List::draw_border: x={}, y={}, width={}, height={}", self.x, self.y, self.width, self.height);

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_color = if let Some(ref color) = self.border_color {
            parse_color(color).unwrap_or(Color::rgb(80, 80, 90))
        } else if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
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

    fn get_max_scroll_offset(&self) -> f32 {
        let count = if self.item_count == 0 && self.item_layout_template.is_some() { 5 } else { self.item_count };
        let total_height = count as f32 * self.item_height;
        if total_height > self.height {
            total_height - self.height
        } else {
            0.0
        }
    }

    pub fn scroll_by(&mut self, delta: f32) {
        let max_offset = self.get_max_scroll_offset();
        self.scroll_offset = (self.scroll_offset - delta).max(0.0).min(max_offset);
    }

    fn scrollbar_rect(&self) -> Option<(f32, f32, f32)> {
        // 返回 (scrollbar_x, scrollbar_y, scrollbar_height)
        let count = if self.item_count == 0 && self.item_layout_template.is_some() { 5 } else { self.item_count };
        let total_height = count as f32 * self.item_height;
        if total_height > self.height && total_height > 0.0 {
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / total_height) * (self.height - scrollbar_height);
            Some((self.x + self.width - 8.0, scrollbar_y, scrollbar_height))
        } else {
            None
        }
    }

    fn is_point_on_scrollbar(&self, mx: f32, my: f32) -> bool {
        if let Some((sx, sy, sh)) = self.scrollbar_rect() {
            mx >= sx && mx <= sx + 6.0 && my >= sy && my <= sy + sh
        } else {
            false
        }
    }

    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) {
        if self.is_point_on_scrollbar(mx, my) {
            self.is_dragging_scrollbar = true;
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset = self.scroll_offset;
        }
    }

    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar = false;
    }

    pub fn is_scrolling(&self) -> bool {
        self.is_dragging_scrollbar
    }

    pub fn handle_mouse_drag(&mut self, my: f32) {
        if self.is_dragging_scrollbar {
            let count = if self.item_count == 0 && self.item_layout_template.is_some() { 5 } else { self.item_count };
            let total_height = count as f32 * self.item_height;
            if total_height > self.height && total_height > 0.0 {
                let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
                let scrollable_range = self.height - scrollbar_height;
                if scrollable_range > 0.0 {
                    let max_offset = total_height - self.height;
                    let delta_pixels = my - self.scrollbar_drag_start_y;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset = (self.scrollbar_drag_start_offset + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }
    }

    fn draw_scrollbar(&self, render: &mut dyn Render) {
        let count = if self.item_count == 0 && self.item_layout_template.is_some() { 5 } else { self.item_count };
        let total_height = count as f32 * self.item_height;
        if total_height > self.height && total_height > 0.0 {
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / total_height) * (self.height - scrollbar_height);
            let rect = Rectangle::new((self.x + self.width - 8.0) as i32, scrollbar_y as i32, 6, scrollbar_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(100, 100, 110, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }
}

impl Widget for List {
    fn render(&self, render: &mut dyn Render) {
        // 兜底：如果item_count为0但有模板，使用测试数据渲染
        let effective_count = if self.item_count == 0 && self.item_layout_template.is_some() {
            tracing::debug!("List item_count=0 but has template, using fallback count=5");
            5
        } else {
            self.item_count
        };

        tracing::debug!("List::render called: item_count={}, effective_count={}, has_template={}, x={}, y={}, width={}, height={}", 
            self.item_count, effective_count, self.item_layout_template.is_some(), self.x, self.y, self.width, self.height);

        if effective_count == 0 && self.item_layout_template.is_none() {
            tracing::debug!("List: no items and no template, skipping render");
            return;
        }

        self.draw_border(render);

        // 裁剪内容区域，防止滚动时渲染超出 List 边界覆盖兄弟节点
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);

        if let Some(ref template) = self.item_layout_template {
            // 从模板获取item_height
            let template_height = self.get_attr_px(template, "height").unwrap_or(self.item_height);
            
            tracing::debug!("List rendering with template: tag={}, template_height={}, item_count={}", 
                template.tag, template_height, self.item_count);

            for i in 0..effective_count {
                let item_y = self.y + (i as f32) * template_height - self.scroll_offset;

                if item_y + template_height < self.y || item_y > self.y + self.height {
                    continue;
                }

                tracing::debug!("List rendering item {}: item_y={}, template_height={}", i, item_y, template_height);

                let is_hovered = self.hovered_index == Some(i);
                let is_selected = self.selected_index == Some(i);
                self.draw_item_background(render, item_y, template_height, is_hovered, is_selected);

                let tag = template.tag.as_str();
                match tag {
                    "HLayout" | "BoxLayout" => {
                        self.render_hlayout_item(render, template, item_y, i);
                    }
                    "VLayout" => {
                        // VLayout: 子组件垂直排列
                        let mut child_y = item_y;
                        for child in &template.children {
                            let child_height = if self.is_match_parent(child, "height") {
                                template_height
                            } else {
                                self.get_attr_px(child, "height").unwrap_or(template_height)
                            };
                            let tag = child.tag.as_str();
                            match tag {
                                "Label" | "Text" => {
                                    self.render_label_at(render, child, self.x, child_y, self.width, child_height, i);
                                }
                                "Button" => {
                                    self.render_button_at(render, child, self.x, child_y, self.width, child_height, i);
                                }
                                _ => {}
                            }
                            child_y += child_height;
                        }
                    }
                    _ => {
                        // 单个组件作为模板
                        match tag {
                            "Label" | "Text" => {
                                self.render_label_at(render, template, self.x, item_y, self.width, template_height, i);
                            }
                            "Button" => {
                                self.render_button_at(render, template, self.x, item_y, self.width, template_height, i);
                            }
                            _ => {}
                        }
                    }
                }
            }
        } else {
            // 无模板时的默认渲染
            for i in 0..effective_count {
                let item_y = self.y + (i as f32) * self.item_height - self.scroll_offset;

                if item_y + self.item_height < self.y || item_y > self.y + self.height {
                    continue;
                }

                let is_hovered = self.hovered_index == Some(i);
                let is_selected = self.selected_index == Some(i);
                self.draw_item_background(render, item_y, self.item_height, is_hovered, is_selected);

                let text_obj = Text::new(
                    (self.x + 10.0) as i32,
                    (item_y + (self.item_height - 14.0) / 2.0) as i32,
                    i.to_string(),
                ).with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
                render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
            }
        }

        self.draw_scrollbar(render);

        // 恢复裁剪区域
        render.pop_clip();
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

impl Clickable for List {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Hoverable for List {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_index = None;
            return;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / self.item_height) as usize;

        if item_index < self.item_count {
            self.hovered_index = Some(item_index);
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }
}
