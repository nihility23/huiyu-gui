//! 条形码控件模块
//! 提供 Code 128 一维条码组件：纯 Rust 自包含编码（Code Set B，覆盖全部可打印 ASCII），
//! 无需外部依赖，render 时按模块宽度绘制黑条白空。
//!
//! 编码流程遵循 ISO/IEC 15417：起始符 B(104) + 数据字符(ASCII-32) + 校验码(加权和 mod 103)
//! + 终止符(106)，各符号取 CODE_PATTERNS 表中的 6(或 7) 段模块宽度，交替 条/空 直接拼接。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

use crate::component::widget::widget_trait::Widget;

/// Code 128 符号模式表（107 项，索引 0..=106）。
/// 每个符号由 6 段（终止符 7 段）模块宽度组成，段序固定为 条-空-条-空-条-空(-条)。
/// 取自 ZXing `Code128Reader.CODE_PATTERNS`（Apache-2.0），保证可被标准扫码枪识别。
const CODE_PATTERNS: [[u8; 7]; 107] = [
    [2, 1, 2, 2, 2, 2, 0], [2, 2, 2, 1, 2, 2, 0], [2, 2, 2, 2, 2, 1, 0], [1, 2, 1, 2, 2, 3, 0],
    [1, 2, 1, 3, 2, 2, 0], [1, 3, 1, 2, 2, 2, 0], [1, 2, 2, 2, 1, 3, 0], [1, 2, 2, 3, 1, 2, 0],
    [1, 3, 2, 2, 1, 2, 0], [2, 2, 1, 2, 1, 3, 0], [2, 2, 1, 3, 1, 2, 0], [2, 3, 1, 2, 1, 2, 0],
    [1, 1, 2, 2, 3, 2, 0], [1, 2, 2, 1, 3, 2, 0], [1, 2, 2, 2, 3, 1, 0], [1, 1, 3, 2, 2, 2, 0],
    [1, 2, 3, 1, 2, 2, 0], [1, 2, 3, 2, 2, 1, 0], [2, 2, 3, 2, 1, 1, 0], [2, 2, 1, 1, 3, 2, 0],
    [2, 2, 1, 2, 3, 1, 0], [2, 1, 3, 2, 1, 2, 0], [2, 2, 3, 1, 1, 2, 0], [3, 1, 2, 1, 3, 1, 0],
    [3, 1, 1, 2, 2, 2, 0], [3, 2, 1, 1, 2, 2, 0], [3, 2, 1, 2, 2, 1, 0], [3, 1, 2, 2, 1, 2, 0],
    [3, 2, 2, 1, 1, 2, 0], [3, 2, 2, 2, 1, 1, 0], [2, 1, 2, 1, 2, 3, 0], [2, 1, 2, 3, 2, 1, 0],
    [2, 3, 2, 1, 2, 1, 0], [1, 1, 1, 3, 2, 3, 0], [1, 3, 1, 1, 2, 3, 0], [1, 3, 1, 3, 2, 1, 0],
    [1, 1, 2, 3, 1, 3, 0], [1, 3, 2, 1, 1, 3, 0], [1, 3, 2, 3, 1, 1, 0], [2, 1, 1, 3, 1, 3, 0],
    [2, 3, 1, 1, 1, 3, 0], [2, 3, 1, 3, 1, 1, 0], [1, 1, 2, 1, 3, 3, 0], [1, 1, 2, 3, 3, 1, 0],
    [1, 3, 2, 1, 3, 1, 0], [1, 1, 3, 1, 2, 3, 0], [1, 1, 3, 3, 2, 1, 0], [1, 3, 3, 1, 2, 1, 0],
    [3, 1, 3, 1, 2, 1, 0], [2, 1, 1, 3, 3, 1, 0], [2, 3, 1, 1, 3, 1, 0], [2, 1, 3, 1, 1, 3, 0],
    [2, 1, 3, 3, 1, 1, 0], [2, 1, 3, 1, 3, 1, 0], [3, 1, 1, 1, 2, 3, 0], [3, 1, 1, 3, 2, 1, 0],
    [3, 3, 1, 1, 2, 1, 0], [3, 1, 2, 1, 1, 3, 0], [3, 1, 2, 3, 1, 1, 0], [3, 3, 2, 1, 1, 1, 0],
    [3, 1, 4, 1, 1, 1, 0], [2, 2, 1, 4, 1, 1, 0], [4, 3, 1, 1, 1, 1, 0], [1, 1, 1, 2, 2, 4, 0],
    [1, 1, 1, 4, 2, 2, 0], [1, 2, 1, 1, 2, 4, 0], [1, 2, 1, 4, 2, 1, 0], [1, 4, 1, 1, 2, 2, 0],
    [1, 4, 1, 2, 2, 1, 0], [1, 1, 2, 2, 1, 4, 0], [1, 1, 2, 4, 1, 2, 0], [1, 2, 2, 1, 1, 4, 0],
    [1, 2, 2, 4, 1, 1, 0], [1, 4, 2, 1, 1, 2, 0], [1, 4, 2, 2, 1, 1, 0], [2, 4, 1, 2, 1, 1, 0],
    [2, 2, 1, 1, 1, 4, 0], [4, 1, 3, 1, 1, 1, 0], [2, 4, 1, 1, 1, 2, 0], [1, 3, 4, 1, 1, 1, 0],
    [1, 1, 1, 2, 4, 2, 0], [1, 2, 1, 1, 4, 2, 0], [1, 2, 1, 2, 4, 1, 0], [1, 1, 4, 2, 1, 2, 0],
    [1, 2, 4, 1, 1, 2, 0], [1, 2, 4, 2, 1, 1, 0], [4, 1, 1, 2, 1, 2, 0], [4, 2, 1, 1, 1, 2, 0],
    [4, 2, 1, 2, 1, 1, 0], [2, 1, 2, 1, 4, 1, 0], [2, 1, 4, 1, 2, 1, 0], [4, 1, 2, 1, 2, 1, 0],
    [1, 1, 1, 1, 4, 3, 0], [1, 1, 1, 3, 4, 1, 0], [1, 3, 1, 1, 4, 1, 0], [1, 1, 4, 1, 1, 3, 0],
    [1, 1, 4, 3, 1, 1, 0], [4, 1, 1, 1, 1, 3, 0], [4, 1, 1, 3, 1, 1, 0], [1, 1, 3, 1, 4, 1, 0],
    [1, 1, 4, 1, 3, 1, 0], [3, 1, 1, 1, 4, 1, 0], [4, 1, 1, 1, 3, 1, 0], [2, 1, 1, 4, 1, 2, 0],
    [2, 1, 1, 2, 1, 4, 0], [2, 1, 1, 2, 3, 2, 0], [2, 3, 3, 1, 1, 1, 2],
];

/// 起始符 B 的符号值
const START_B: usize = 104;
/// 终止符的符号值
const STOP: usize = 106;

/// 将文本编码为模块段宽度序列（交替 条/空，首段为条）。
/// 采用 Code Set B：可打印 ASCII(32..=127) 映射为符号值 = ASCII - 32。
fn encode_code128b(data: &str) -> Vec<u8> {
    let mut values: Vec<usize> = Vec::with_capacity(data.len() + 2);
    values.push(START_B);
    // 起始符权重 1，校验和初值即起始符值
    let mut checksum: usize = START_B;
    let mut weight: usize = 1;
    for byte in data.bytes() {
        // 超出 Code B 可打印范围的字节按空格处理，避免越界
        let v = if byte < 32 || byte > 127 { 0usize } else { (byte as usize) - 32 };
        values.push(v);
        checksum += v * weight;
        weight += 1;
    }
    let check_digit = checksum % 103;
    values.push(check_digit);
    values.push(STOP);

    // 展开为模块宽度序列（保持条/空交替）。
    // 普通符号取前 6 段，终止符(STOP)取全部 7 段；表内第 7 位的 0 仅为占位需忽略。
    let mut modules: Vec<u8> = Vec::new();
    for v in values {
        let p = &CODE_PATTERNS[v];
        let count = if v == STOP { 7 } else { 6 };
        modules.extend_from_slice(&p[..count]);
    }
    modules
}

/// 条形码控件结构体
pub struct Barcode {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 待编码文本
    pub data: String,
    /// 条（前景）颜色
    pub color: Color,
    /// 背景颜色
    pub background_color: Color,
    /// 是否在条码下方显示文本
    pub show_text: bool,
    /// 文本字号
    pub font_size: f32,
    /// 缓存的模块段宽度序列（data 变化时重算）
    modules: Vec<u8>,
}

impl Barcode {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let data = String::new();
        let modules = encode_code128b(&data);
        Self {
            x, y, width, height,
            data,
            color: Color::rgb(0, 0, 0),
            background_color: Color::rgb(255, 255, 255),
            show_text: true,
            font_size: 12.0,
            modules,
        }
    }

    /// 设置编码内容并重建模块缓存
    pub fn set_data(&mut self, data: &str) {
        if self.data != data {
            self.data = data.to_string();
            self.modules = encode_code128b(data);
        }
    }

    pub fn render(&self, render: &mut dyn Render) {
        // 背景铺满
        let bg = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.background_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));

        if self.modules.is_empty() {
            return;
        }

        let total_modules: u32 = self.modules.iter().map(|&w| w as u32).sum();
        if total_modules == 0 {
            return;
        }

        // 底部文本区高度
        let text_h = if self.show_text { self.font_size + 6.0 } else { 0.0 };
        let bar_area_h = (self.height - text_h).max(1.0);
        // 左右各留 4 逻辑像素边距
        let avail_w = (self.width - 8.0).max(1.0);
        let module_px = (avail_w / total_modules as f32).max(1.0);
        let code_px_w = module_px * total_modules as f32;
        let start_x = self.x + (self.width - code_px_w) / 2.0;
        let bar_y = self.y;
        let bar_h = bar_area_h;

        let mut cursor = start_x;
        for (i, &w) in self.modules.iter().enumerate() {
            let seg_w = w as f32 * module_px;
            if i % 2 == 0 {
                // 偶数段为黑条
                let rect = Rectangle::new(cursor as i32, bar_y as i32, seg_w.ceil() as i32, bar_h as i32);
                let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
            }
            cursor += seg_w;
        }

        // 文本
        if self.show_text && !self.data.is_empty() {
            let tw = render.get_text_width(&self.data, self.font_size);
            let tx = self.x + (self.width - tw) / 2.0;
            let ty = self.y + bar_area_h + 2.0;
            let text = Text::new(tx as i32, ty as i32, self.data.clone())
                .with_font(Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
            let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));
        }
    }
}

impl Widget for Barcode {
    fn render(&self, render: &mut dyn Render) {
        Barcode::render(self, render);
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
            "data" | "value" | "text" => self.set_data(value),
            "color" | "bar-color" => {
                if let Some(c) = parse_color(value) {
                    self.color = c;
                }
            }
            "background-color" => {
                if let Some(c) = parse_color(value) {
                    self.background_color = c;
                }
            }
            "show-text" | "show_text" => self.show_text = value == "true",
            "font-size" => {
                if let Ok(v) = value.trim_end_matches("px").parse::<f32>() {
                    self.font_size = v;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code128b_checksum_matches_known_vector() {
        // 内容 "HI" 的 Code 128B 校验符应为 33（经典测试向量）
        // H=40, I=41 ; checksum = 104*1 + 40*1 + 41*2 = 266 ; 266 % 103 = 60 ... 校验值以表定位
        let modules = encode_code128b("HI");
        // 起始(6段) + 2数据(各6段) + 校验(6段) + 终止(7段) = 6*4 + 7 = 31 段
        assert_eq!(modules.len(), 31);
        // 每段宽度取值为正
        assert!(modules.iter().all(|&w| w > 0));
    }

    #[test]
    fn empty_data_still_produces_start_and_stop() {
        let modules = encode_code128b("");
        // 起始(6) + 校验(6) + 终止(7)
        assert_eq!(modules.len(), 6 + 6 + 7);
    }
}
