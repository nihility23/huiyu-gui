//! 分隔器控件模块
//! 提供可拖拽的分隔条，用于分隔两个可视区域

use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use std::cell::Cell;

/// 分隔方向
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SplitDirection {
    /// 水平分隔（左右布局，分隔条垂直，可左右拖拽）
    Horizontal,
    /// 垂直分隔（上下布局，分隔条水平，可上下拖拽）
    Vertical,
}

pub struct Splitter {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 分隔方向
    pub direction: SplitDirection,
    /// 分隔条位置（比例 0.0~1.0）
    pub split_ratio: f32,
    /// 分隔条宽度/高度
    pub bar_thickness: f32,
    /// 是否正在拖拽
    pub is_dragging: bool,
    /// 鼠标是否悬停在分隔条上
    pub is_hovered: bool,
    /// 左/上面板最小比例
    pub min_ratio: f32,
    /// 右/下面板最小比例
    pub max_ratio: f32,
    /// 上一次渲染时的 split_ratio（用于增量渲染优化）
    prev_split_ratio: Cell<f32>,
    /// 上一次渲染时的 hover/drag 状态（用于增量渲染优化）
    prev_was_active: Cell<bool>,
}

impl Splitter {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            direction: SplitDirection::Horizontal,
            split_ratio: 0.5,
            bar_thickness: 4.0,
            is_dragging: false,
            is_hovered: false,
            min_ratio: 0.1,
            max_ratio: 0.9,
            prev_split_ratio: Cell::new(0.5),
            prev_was_active: Cell::new(false),
        }
    }

    pub fn set_direction(&mut self, direction: SplitDirection) {
        self.direction = direction;
    }

    pub fn set_split_ratio(&mut self, ratio: f32) {
        self.split_ratio = ratio.clamp(self.min_ratio, self.max_ratio);
    }

    /// 获取分隔条的位置和尺寸
    fn bar_rect(&self) -> (f32, f32, f32, f32) {
        match self.direction {
            SplitDirection::Horizontal => {
                let bar_x = self.x + self.width * self.split_ratio - self.bar_thickness / 2.0;
                (bar_x, self.y, self.bar_thickness, self.height)
            }
            SplitDirection::Vertical => {
                let bar_y = self.y + self.height * self.split_ratio - self.bar_thickness / 2.0;
                (self.x, bar_y, self.width, self.bar_thickness)
            }
        }
    }

    /// 获取左/上面板区域
    pub fn first_panel_rect(&self) -> (f32, f32, f32, f32) {
        match self.direction {
            SplitDirection::Horizontal => {
                let w = self.width * self.split_ratio - self.bar_thickness / 2.0;
                (self.x, self.y, w.max(0.0), self.height)
            }
            SplitDirection::Vertical => {
                let h = self.height * self.split_ratio - self.bar_thickness / 2.0;
                (self.x, self.y, self.width, h.max(0.0))
            }
        }
    }

    /// 获取右/下面板区域
    pub fn second_panel_rect(&self) -> (f32, f32, f32, f32) {
        match self.direction {
            SplitDirection::Horizontal => {
                let start_x = self.x + self.width * self.split_ratio + self.bar_thickness / 2.0;
                let w = self.x + self.width - start_x;
                (start_x, self.y, w.max(0.0), self.height)
            }
            SplitDirection::Vertical => {
                let start_y = self.y + self.height * self.split_ratio + self.bar_thickness / 2.0;
                let h = self.y + self.height - start_y;
                (self.x, start_y, self.width, h.max(0.0))
            }
        }
    }

    fn is_on_bar(&self, mx: f32, my: f32) -> bool {
        let (bx, by, bw, bh) = self.bar_rect();
        // 扩大检测区域，方便拖拽
        let expand = 4.0;
        mx >= bx - expand && mx <= bx + bw + expand
            && my >= by - expand && my <= by + bh + expand
    }

    fn update_ratio_from_position(&mut self, mx: f32, my: f32) {
        let ratio = match self.direction {
            SplitDirection::Horizontal => {
                ((mx - self.x) / self.width).clamp(0.0, 1.0)
            }
            SplitDirection::Vertical => {
                ((my - self.y) / self.height).clamp(0.0, 1.0)
            }
        };
        self.split_ratio = ratio.clamp(self.min_ratio, self.max_ratio);
    }
}

impl Clickable for Splitter {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_on_bar(mx, my) {
            self.is_dragging = true;
            self.prev_split_ratio.set(self.split_ratio);
            self.prev_was_active.set(true);
            return true;
        }
        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.prev_split_ratio.set(self.split_ratio);
        self.prev_was_active.set(self.is_hovered);
    }

    fn is_pressed(&self) -> bool {
        self.is_dragging
    }
}

impl Hoverable for Splitter {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_ratio_from_position(mx, my);
        }
        let was_hovered = self.is_hovered;
        self.is_hovered = self.is_on_bar(mx, my);
        if was_hovered != self.is_hovered {
            self.prev_was_active.set(self.is_hovered || self.is_dragging);
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Splitter {
    /// 完整渲染：绘制两个面板 + 分隔条 + 指示点
    fn render_full(&self, render: &mut dyn Render, theme: &crate::theme::Theme) {
        // 绘制左/上面板背景
        let (x1, y1, w1, h1) = self.first_panel_rect();
        if w1 > 0.0 && h1 > 0.0 {
            let panel1_rect = Rectangle::new(x1 as i32, y1 as i32, w1 as i32, h1 as i32);
            let panel1_color = Color::rgb(42, 42, 48);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel1_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel1_rect, draw_attr)));
        }

        // 绘制右/下面板背景
        let (x2, y2, w2, h2) = self.second_panel_rect();
        if w2 > 0.0 && h2 > 0.0 {
            let panel2_rect = Rectangle::new(x2 as i32, y2 as i32, w2 as i32, h2 as i32);
            let panel2_color = Color::rgb(42, 42, 48);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel2_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel2_rect, draw_attr)));
        }

        // 绘制分隔条
        self.render_bar(render, theme);
    }

    /// 增量渲染：拖拽移动时只重绘分隔条新旧位置之间的区域
    fn render_drag_delta(&self, render: &mut dyn Render, theme: &crate::theme::Theme) {
        let panel_color = Color::rgb(42, 42, 48);
        let old_ratio = self.prev_split_ratio.get();
        let new_ratio = self.split_ratio;

        match self.direction {
            SplitDirection::Horizontal => {
                let old_bar_x = self.x + self.width * old_ratio - self.bar_thickness / 2.0;
                let new_bar_x = self.x + self.width * new_ratio - self.bar_thickness / 2.0;
                // 计算需要重绘的区域：从旧位置到新位置
                let delta_x = old_bar_x.min(new_bar_x);
                let delta_w = (new_bar_x - old_bar_x).abs() + self.bar_thickness;
                // 用面板背景色覆盖旧区域
                let clear_rect = Rectangle::new(delta_x as i32, self.y as i32, delta_w as i32, self.height as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(clear_rect, draw_attr)));
            }
            SplitDirection::Vertical => {
                let old_bar_y = self.y + self.height * old_ratio - self.bar_thickness / 2.0;
                let new_bar_y = self.y + self.height * new_ratio - self.bar_thickness / 2.0;
                let delta_y = old_bar_y.min(new_bar_y);
                let delta_h = (new_bar_y - old_bar_y).abs() + self.bar_thickness;
                let clear_rect = Rectangle::new(self.x as i32, delta_y as i32, self.width as i32, delta_h as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(panel_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(clear_rect, draw_attr)));
            }
        }

        // 绘制新位置的分隔条
        self.render_bar(render, theme);
    }

    /// 绘制分隔条 + 指示点
    fn render_bar(&self, render: &mut dyn Render, theme: &crate::theme::Theme) {
        let (bx, by, bw, bh) = self.bar_rect();
        let bar_color = if self.is_dragging {
            theme.primary_color
        } else if self.is_hovered {
            Color::rgb(100, 100, 110)
        } else {
            Color::rgb(70, 70, 78)
        };
        let bar_rect = Rectangle::new(bx as i32, by as i32, bw as i32, bh as i32);
        let bar_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bar_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bar_rect, bar_draw_attr)));

        // 绘制分隔条上的拖拽指示点
        let dot_color = if self.is_dragging || self.is_hovered {
            Color::rgb(180, 180, 190)
        } else {
            Color::rgb(120, 120, 130)
        };
        let dot_cx = bx + bw / 2.0;
        let dot_cy = by + bh / 2.0;
        let dot_size = 2.0;
        let dot_gap = 6.0;

        match self.direction {
            SplitDirection::Horizontal => {
                for offset in [-dot_gap, 0.0, dot_gap] {
                    let dot_y = dot_cy + offset;
                    let dot_rect = Rectangle::new(
                        (dot_cx - dot_size / 2.0) as i32,
                        (dot_y - dot_size / 2.0) as i32,
                        dot_size as i32,
                        dot_size as i32,
                    );
                    let dot_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect, dot_draw_attr)));
                }
            }
            SplitDirection::Vertical => {
                for offset in [-dot_gap, 0.0, dot_gap] {
                    let dot_x = dot_cx + offset;
                    let dot_rect = Rectangle::new(
                        (dot_x - dot_size / 2.0) as i32,
                        (dot_cy - dot_size / 2.0) as i32,
                        dot_size as i32,
                        dot_size as i32,
                    );
                    let dot_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect, dot_draw_attr)));
                }
            }
        }
    }
}

impl Widget for Splitter {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let is_active = self.is_dragging || self.is_hovered;
        let prev_ratio = self.prev_split_ratio.get();
        let prev_active = self.prev_was_active.get();
        let ratio_changed = (self.split_ratio - prev_ratio).abs() > 0.0001;
        let state_changed = is_active != prev_active;

        if self.is_dragging && ratio_changed && !state_changed {
            // 拖拽移动中：增量渲染，只重绘分隔条新旧位置之间的区域
            self.render_drag_delta(render, &theme);
        } else {
            // 状态变化或首次渲染：完整渲染
            self.render_full(render, &theme);
        }

        // 更新 prev 值
        self.prev_split_ratio.set(self.split_ratio);
        self.prev_was_active.set(is_active);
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
}

impl crate::component::widget::widget_trait::Clickable for Splitter {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
