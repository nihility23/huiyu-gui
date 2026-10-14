//! 二维码控件模块
//! 提供 QR Code 二维码组件：使用 `qrcode` crate 完成标准编码（Reed-Solomon 纠错、
//! 掩码、格式/版本信息），本模块只负责把布尔模块矩阵按控件尺寸居中、等比缩放绘制，
//! 并保留静区（quiet zone）边距以保证可扫描。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

use crate::component::widget::widget_trait::Widget;

/// 二维码控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct QrCode {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 待编码内容（走方法型 setter `set_data`，需重新编码，不参与字段宏）
    #[bind(skip)]
    pub data: String,
    /// 前景（深色模块）颜色
    #[bind("foreground-color")]
    pub color: Color,
    /// 背景颜色
    pub background_color: Color,
    /// 纠错等级：L / M / Q / H
    pub ec_level: qrcode::EcLevel,
    /// 静区宽度（模块数），标准要求 >= 4
    #[bind("margin")]
    pub quiet_zone: u32,
    /// 缓存的模块矩阵（true=深色），data 或等级变化时重算
    matrix: Vec<Vec<bool>>,
    /// 矩阵边长（不含静区）
    #[bind(skip)]
    size: usize,
}

impl QrCode {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            data: String::new(),
            color: Color::rgb(0, 0, 0),
            background_color: Color::rgb(255, 255, 255),
            ec_level: qrcode::EcLevel::M,
            quiet_zone: 4,
            matrix: Vec::new(),
            size: 0,
        }
    }

    /// 重新执行编码，刷新模块矩阵缓存
    fn rebuild(&mut self) {
        if self.data.is_empty() {
            self.matrix = Vec::new();
            self.size = 0;
            return;
        }
        match qrcode::QrCode::with_error_correction_level(self.data.as_bytes(), self.ec_level) {
            Ok(code) => {
                let w = code.width();
                // to_colors 返回行优先扁平 Vec<Color>，长度 w*w；非 Light 即深色模块
                let colors = code.to_colors();
                let mut m: Vec<Vec<bool>> = Vec::with_capacity(w);
                for r in 0..w {
                    let mut row = Vec::with_capacity(w);
                    for c in 0..w {
                        row.push(colors[r * w + c] != qrcode::Color::Light);
                    }
                    m.push(row);
                }
                self.matrix = m;
                self.size = w;
            }
            Err(_) => {
                // 内容过长等编码失败：清空，仅绘制背景
                self.matrix = Vec::new();
                self.size = 0;
            }
        }
    }

    /// 设置编码内容并重建
    pub fn set_data(&mut self, data: &str) {
        if self.data != data {
            self.data = data.to_string();
            self.rebuild();
        }
    }

    /// 设置纠错等级并重建
    pub fn set_ec_level(&mut self, level: qrcode::EcLevel) {
        self.ec_level = level;
        self.rebuild();
    }

    pub fn render(&self, render: &mut dyn Render) {
        // 背景铺满控件区域
        let bg = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.background_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));

        if self.size == 0 {
            return;
        }

        // 含静区的总模块数
        let total = self.size as f32 + 2.0 * self.quiet_zone as f32;
        // 等比缩放，取整避免模块间缝隙
        let cell = ((self.width.min(self.height)) / total).floor().max(1.0);
        let qr_px = cell * total;
        let origin_x = self.x + (self.width - qr_px) / 2.0;
        let origin_y = self.y + (self.height - qr_px) / 2.0;
        // 深色模块左上角偏移（跳过静区）
        let pad = cell * self.quiet_zone as f32;
        let base_x = origin_x + pad;
        let base_y = origin_y + pad;

        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
        for (r, row) in self.matrix.iter().enumerate() {
            for (c, &dark) in row.iter().enumerate() {
                if dark {
                    let mx = base_x + c as f32 * cell;
                    let my = base_y + r as f32 * cell;
                    let rect = Rectangle::new(mx as i32, my as i32, cell.ceil() as i32, cell.ceil() as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr.clone())));
                }
            }
        }
    }
}

impl Widget for QrCode {
    fn render(&self, render: &mut dyn Render) {
        QrCode::render(self, render);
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
        // data/value/text 与 level/ec-level 走方法型 setter（需重新编码），不走字段宏。
        match attr_name {
            "data" | "value" | "text" => {
                self.set_data(value);
                return;
            }
            "level" | "ec-level" => {
                let lvl = match value.to_uppercase().as_str() {
                    "L" => qrcode::EcLevel::L,
                    "Q" => qrcode::EcLevel::Q,
                    "H" => qrcode::EcLevel::H,
                    _ => qrcode::EcLevel::M,
                };
                self.set_ec_level(lvl);
                return;
            }
            _ => {}
        }
        // 其余可解析字段（color/foreground-color/background-color/quiet-zone/margin）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_url_to_square_matrix() {
        let mut qr = QrCode::new(0.0, 0.0, 200.0, 200.0);
        qr.set_data("https://gitee.com/nihility123/huiyu-gui");
        assert!(qr.size > 0);
        assert_eq!(qr.matrix.len(), qr.size);
        assert!(qr.matrix.iter().all(|row| row.len() == qr.size));
    }

    #[test]
    fn empty_data_has_no_matrix() {
        let qr = QrCode::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(qr.size, 0);
        assert!(qr.matrix.is_empty());
    }
}
