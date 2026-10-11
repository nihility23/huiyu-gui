//! 遮罩控件模块（Mask / Scrim）
//!
//! 遮罩是一层覆盖在内容之上的**半透明蒙层**（scrim），常见用途：
//! - 模态/引导态下把底层界面整体压暗，聚焦用户注意力；
//! - 「聚光灯 / 新手引导」：在蒙层中开一块透明**镂空区**（cutout），让某个元素透出高亮；
//! - 点击蒙层关闭（`close-on-click`）。
//!
//! 与 [Dialog](super::dialog) 的遮罩不同，Mask 是可直接放入 `.ui` 布局树的独立组件，
//! 声明在其要覆盖的兄弟节点之后即可压在其上方（本框架按声明顺序单通道绘制）。

use crate::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

/// 镂空区（聚光灯孔）：坐标为相对遮罩左上角的偏移。
///
/// 镂空矩形内部**不填充蒙层颜色**（透出下方内容）；受渲染层仅支持矩形裁剪的限制，
/// 镂空本身为直角矩形，`radius` 仅用于在其四周绘制圆角高亮描边（视觉装饰）。
#[derive(Clone, Debug)]
pub struct MaskCutout {
    /// 相对遮罩左边缘的偏移
    pub x: f32,
    /// 相对遮罩上边缘的偏移
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 高亮描边圆角
    pub radius: f32,
    /// 高亮描边颜色（None 不描边）
    pub border_color: Option<ColorStyle>,
    /// 高亮描边宽度
    pub border_width: f32,
}

impl MaskCutout {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height, radius: 0.0, border_color: None, border_width: 0.0 }
    }
}

/// 遮罩控件
pub struct Mask {
    /// UI 声明的 id 名
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 蒙层颜色（含 alpha，默认半透明黑）
    pub color: Color,
    /// 遮罩自身圆角
    pub radius: f32,
    /// 可选镂空区（聚光灯）
    pub cutout: Option<MaskCutout>,
    /// 点击蒙层是否关闭（隐藏）自身
    pub close_on_click: bool,
    /// 显示状态；false 时不绘制也不拦截点击
    pub visible: bool,
}

impl Mask {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            color: Color::rgba(0, 0, 0, 140),
            radius: 0.0,
            cutout: None,
            close_on_click: false,
            visible: true,
        }
    }

    /// 显示遮罩
    pub fn show(&mut self) { self.visible = true; }
    /// 隐藏遮罩
    pub fn hide(&mut self) { self.visible = false; }

    /// 以半透明填充一个矩形（跳过退化尺寸）
    fn fill_rect(&self, render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
        render.draw_shape(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
    }

    /// 带圆角的整体填充（无镂空时使用）
    fn fill_rounded(&self, render: &mut dyn Render) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
        let rect = if self.radius > 0.0 {
            Rectangle::new_with_radius(
                self.x as i32, self.y as i32, self.width as i32, self.height as i32,
                Radius::new_with_same(Unit::Px(self.radius as i32)),
            )
        } else {
            Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32)
        };
        render.draw_shape(Shape::Rectangle(
            huiyu_gui_graphics::shape::ShapeAttr(rect, draw_attr)
        ));
    }
}

impl Widget for Mask {
    fn render(&self, render: &mut dyn Render) {
        if !self.visible || self.width <= 0.0 || self.height <= 0.0 {
            return;
        }

        match &self.cutout {
            // 无镂空：整块（可圆角）填充
            None => self.fill_rounded(render),
            // 有镂空：用「上下左右四条带」铺满除孔以外的区域，孔内保持透明
            Some(c) => {
                let cx = self.x + c.x;
                let cy = self.y + c.y;
                let cw = c.width.max(0.0);
                let ch = c.height.max(0.0);
                let right = cx + cw;
                let bottom = cy + ch;
                let mask_right = self.x + self.width;
                let mask_bottom = self.y + self.height;

                // 上带（整宽）
                self.fill_rect(render, self.x, self.y, self.width, (cy - self.y).max(0.0));
                // 下带（整宽）
                self.fill_rect(render, self.x, bottom, self.width, (mask_bottom - bottom).max(0.0));
                // 左带（仅孔所在行高）
                self.fill_rect(render, self.x, cy, (cx - self.x).max(0.0), ch);
                // 右带（仅孔所在行高）
                self.fill_rect(render, right, cy, (mask_right - right).max(0.0), ch);

                // 镂空高亮描边（可选，圆角仅装饰）
                if let Some(bc_style) = c.border_color.clone() {
                    if c.border_width > 0.0 && cw > 0.0 && ch > 0.0 {
                        let draw_attr = DrawAttr::new()
                            .stroke_attr(StrokeAttr::new()
                                .line_width(c.border_width as u32)
                                .color_style(bc_style));
                        let hole = if c.radius > 0.0 {
                            Rectangle::new_with_radius(
                                cx as i32, cy as i32, cw as i32, ch as i32,
                                Radius::new_with_same(Unit::Px(c.radius as i32)),
                            )
                        } else {
                            Rectangle::new(cx as i32, cy as i32, cw as i32, ch as i32)
                        };
                        render.draw_shape(Shape::Rectangle(
                            huiyu_gui_graphics::shape::ShapeAttr(hole, draw_attr)
                        ));
                    }
                }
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::widget_trait::parse_color;
        match attr_name {
            "id" => self.id = value.to_string(),
            "color" | "background-color" => {
                if let Some(c) = parse_color(value) { self.color = c; }
            }
            "radius" => {
                if let Ok(r) = value.parse::<f32>() { self.radius = r; }
            }
            "visible" => self.visible = value == "true" || value == "1",
            "close-on-click" => self.close_on_click = value == "true" || value == "1",
            _ => {}
        }
    }
}
