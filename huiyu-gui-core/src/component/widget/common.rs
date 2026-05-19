#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LayoutDirection {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimationType {
    None,
    FadeIn,
    FadeOut,
    ScaleIn,
    ScaleOut,
    SlideDown,
    SlideUp,
    Bounce,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageType {
    Info,
    Warning,
    Error,
    Success,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alignment {
    Start,
    Center,
    End,
    Stretch,
}

#[cfg(feature = "tiny-skia")]
pub mod render {
    use tiny_skia::Pixmap;
    use std::sync::Arc;
    use fontdue::Font;

    /// 渲染文本到 Pixmap
    pub fn render_text(
        font: &Option<Arc<Font>>,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        font_size: f32,
        color: tiny_skia::Color,
    ) {
        if let Some(font) = font {
            let mut cursor_x = x;
            for c in text.chars() {
                let (metrics, bitmap) = font.rasterize(c, font_size);
                let char_x = cursor_x + metrics.xmin as f32;
                let char_y = y - metrics.ymin as f32 - metrics.height as f32;

                for (pix_idx, &alpha_val) in bitmap.iter().enumerate() {
                    if alpha_val == 0 {
                        continue;
                    }

                    let px = char_x as i32 + (pix_idx % metrics.width) as i32;
                    let py = char_y as i32 + (pix_idx / metrics.width) as i32;

                    if px >= 0 && px < pixmap.width() as i32 && py >= 0 && py < pixmap.height() as i32 {
                        let data_idx = (py as usize * pixmap.width() as usize + px as usize) * 4;
                        let alpha = alpha_val as f32 / 255.0;

                        let r = color.red() as f32 * alpha + pixmap.data()[data_idx] as f32 * (1.0 - alpha);
                        let g = color.green() as f32 * alpha + pixmap.data()[data_idx + 1] as f32 * (1.0 - alpha);
                        let b = color.blue() as f32 * alpha + pixmap.data()[data_idx + 2] as f32 * (1.0 - alpha);
                        let a = color.alpha() as f32 * alpha + pixmap.data()[data_idx + 3] as f32 * (1.0 - alpha);

                        pixmap.data_mut()[data_idx] = r as u8;
                        pixmap.data_mut()[data_idx + 1] = g as u8;
                        pixmap.data_mut()[data_idx + 2] = b as u8;
                        pixmap.data_mut()[data_idx + 3] = a as u8;
                    }
                }
                cursor_x += metrics.advance_width;
            }
        } else {
            let char_width = font_size * 0.6;
            let mut paint = tiny_skia::Paint::default();
            paint.set_color(color);

            for (i, _c) in text.chars().enumerate() {
                let char_x = x + (i as f32) * char_width;
                let char_rect = tiny_skia::Rect::from_xywh(char_x, y - font_size / 2.0, char_width - 1.0, font_size).unwrap();
                pixmap.fill_rect(char_rect, &paint, tiny_skia::Transform::identity(), None);
            }
        }
    }

    /// 计算文本的宽度
    pub fn get_text_width(font: &Option<Arc<Font>>, text: &str, font_size: f32) -> f32 {
        if let Some(font) = font {
            let mut width = 0.0;
            for c in text.chars() {
                let (metrics, _) = font.rasterize(c, font_size);
                width += metrics.advance_width;
            }
            width
        } else {
            (text.len() as f32) * font_size * 0.6
        }
    }
}
