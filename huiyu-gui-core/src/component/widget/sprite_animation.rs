//! 精灵图动画控件模块
//! 提供逐帧动画播放组件，支持精灵图（sprite sheet）和逐帧图片序列

use std::sync::Arc;

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::degrade::{degrade_warn, DegradeDomain};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 由网格参数与帧号求当前帧在精灵图内的源矩形 `(sx, sy, sw, sh)`。
///
/// 纯函数，便于单测锁定 `(col = idx % columns, row = idx / columns)` 的切格口径；
/// 越界帧按行列取模回落首帧一侧，绝不 panic。宽高除不尽时丢弃余下像素（与 Image 的
/// 整数裁剪口径一致）。
fn grid_frame_rect(img_w: u32, img_h: u32, columns: u32, rows: u32, frame: u32) -> Option<(u32, u32, u32, u32)> {
    let columns = columns.max(1);
    let rows = rows.max(1);
    let fw = img_w / columns;
    let fh = img_h / rows;
    if fw == 0 || fh == 0 {
        return None;
    }
    let idx = frame as usize;
    let col = (idx % columns as usize) as u32;
    let row = ((idx / columns as usize) % rows as usize) as u32;
    Some((col * fw, row * fh, fw, fh))
}

/// 从解码 RGBA 中裁出源矩形，并在 CPU 侧直接完成镜像翻转，返回独立子图像素。
///
/// 为什么在 CPU 侧翻转而不是走渲染层 `translate/scale` 状态栈：本框架的 `Shape::Image`
/// 没有源矩形字段，翻转若放到后端需改 tiny-skia / vello / wgpu 三套实现；在裁剪循环里
/// 反查源坐标既等价（以子图自身为轴的镜像）又零语义风险，且缓冲区只有一帧大小。
fn crop_and_flip_rgba(
    data: &[u8],
    img_w: u32,
    img_h: u32,
    rect: (u32, u32, u32, u32),
    flip_horizontal: bool,
    flip_vertical: bool,
) -> Option<Vec<u8>> {
    let (sx, sy, sw, sh) = rect;
    if sw == 0 || sh == 0 || sx.checked_add(sw)? > img_w || sy.checked_add(sh)? > img_h {
        return None;
    }
    if data.len() < (img_w as usize) * (img_h as usize) * 4 {
        return None;
    }
    let mut out = vec![0u8; (sw as usize) * (sh as usize) * 4];
    for y in 0..sh {
        let src_y = sy + if flip_vertical { sh - 1 - y } else { y };
        for x in 0..sw {
            let src_x = sx + if flip_horizontal { sw - 1 - x } else { x };
            let src_i = ((src_y as usize) * (img_w as usize) + src_x as usize) * 4;
            let dst_i = ((y as usize) * (sw as usize) + x as usize) * 4;
            out[dst_i..dst_i + 4].copy_from_slice(&data[src_i..src_i + 4]);
        }
    }
    Some(out)
}

/// 精灵图动画播放状态
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SpriteAnimationState {
    /// 停止（回到第一帧）
    Stopped,
    /// 播放中
    Playing,
    /// 暂停
    Paused,
}

/// 精灵图动画控件
/// 支持精灵图模式（单张图片按网格切割）和逐帧图片序列模式
pub struct SpriteAnimation {
    /// 控件 x 坐标
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 控件宽度
    pub width: f32,
    /// 控件高度
    pub height: f32,

    // ---- 精灵图模式参数 ----
    /// 精灵图路径
    pub sprite_sheet: Option<String>,
    /// 精灵图水平帧数
    pub frame_columns: u32,
    /// 精灵图垂直帧数
    pub frame_rows: u32,
    /// 精灵图总帧数（默认 = columns * rows）
    pub total_frames: u32,

    // ---- 逐帧图片序列模式 ----
    /// 逐帧图片路径列表
    pub frame_paths: Vec<String>,

    // ---- 播放参数 ----
    /// 帧率（FPS），默认 12
    pub fps: u32,
    /// 是否循环播放，默认 true
    pub loop_play: bool,
    /// 是否自动播放，默认 true
    pub auto_play: bool,
    /// 是否水平翻转
    pub flip_horizontal: bool,
    /// 是否垂直翻转
    pub flip_vertical: bool,

    // ---- 运行时状态 ----
    /// 当前帧索引（从 0 开始）
    pub current_frame: u32,
    /// 播放状态
    pub state: SpriteAnimationState,
    /// 上次帧切换的时间戳（毫秒）
    last_frame_time: u64,
    /// 每帧间隔（毫秒），由 fps 计算
    frame_interval_ms: u64,
    /// 背景颜色
    pub background_color: Option<ColorStyle>,
}

impl SpriteAnimation {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            sprite_sheet: None,
            frame_columns: 1,
            frame_rows: 1,
            total_frames: 1,
            frame_paths: Vec::new(),
            fps: 12,
            loop_play: true,
            auto_play: true,
            flip_horizontal: false,
            flip_vertical: false,
            current_frame: 0,
            state: SpriteAnimationState::Stopped,
            last_frame_time: 0,
            frame_interval_ms: 83, // 1000/12
            background_color: None,
        }
    }

    /// 设置精灵图模式
    pub fn set_sprite_sheet(&mut self, path: &str, columns: u32, rows: u32, total_frames: u32) {
        self.sprite_sheet = Some(path.to_string());
        self.frame_columns = columns.max(1);
        self.frame_rows = rows.max(1);
        self.total_frames = total_frames.max(1).min(self.frame_columns * self.frame_rows);
        // 路径/帧数变更后归一化帧游标，避免停留在越界帧上渲染不出图。
        if self.current_frame >= self.total_frames {
            self.current_frame = 0;
        }
    }

    /// 添加逐帧图片
    pub fn add_frame_path(&mut self, path: &str) {
        self.frame_paths.push(path.to_string());
        self.total_frames = self.frame_paths.len() as u32;
        if self.current_frame >= self.total_frames {
            self.current_frame = 0;
        }
    }

    /// 设置帧率
    pub fn set_fps(&mut self, fps: u32) {
        self.fps = fps.max(1);
        self.frame_interval_ms = 1000u64 / self.fps as u64;
    }

    /// 开始播放
    pub fn play(&mut self) {
        self.state = SpriteAnimationState::Playing;
        self.last_frame_time = 0;
    }

    /// 暂停播放
    pub fn pause(&mut self) {
        if self.state == SpriteAnimationState::Playing {
            self.state = SpriteAnimationState::Paused;
        }
    }

    /// 恢复播放
    pub fn resume(&mut self) {
        if self.state == SpriteAnimationState::Paused {
            self.state = SpriteAnimationState::Playing;
        }
    }

    /// 停止播放（回到第一帧）
    pub fn stop(&mut self) {
        self.state = SpriteAnimationState::Stopped;
        self.current_frame = 0;
    }

    /// 跳转到指定帧
    pub fn goto_frame(&mut self, frame: u32) {
        self.current_frame = frame.min(self.total_frames.saturating_sub(1));
    }

    /// 推进动画帧，由定时器调用
    /// `now_ms` 为当前时间（毫秒）
    /// 返回 true 表示帧发生了变化
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if self.state != SpriteAnimationState::Playing {
            return false;
        }

        if self.last_frame_time == 0 {
            self.last_frame_time = now_ms;
            return false;
        }

        if now_ms - self.last_frame_time >= self.frame_interval_ms {
            self.last_frame_time = now_ms;
            let next = self.current_frame + 1;
            if next >= self.total_frames {
                if self.loop_play {
                    self.current_frame = 0;
                } else {
                    self.state = SpriteAnimationState::Stopped;
                    return false;
                }
            } else {
                self.current_frame = next;
            }
            return true;
        }

        false
    }

    /// 是否正在播放
    pub fn is_playing(&self) -> bool {
        self.state == SpriteAnimationState::Playing
    }
}

impl SpriteAnimation {
    /// 解析当前帧的图像源与源矩形。
    ///
    /// 优先级与 `sprite_animation.md` 一致：`frame-paths` 非空 ⇒ 取该列表的当前帧
    /// （越界回落 `sprite-sheet`）；否则按 `columns × rows` 在精灵图上切格。
    /// 解码统一走 `asset_image::load_rgba`，与 `Image` 共用同一份缓存与热替换口径。
    fn frame_source(&self) -> Option<(crate::common::asset_image::DecodedRgba, (u32, u32, u32, u32))> {
        let idx = self.current_frame as usize;
        let (path, from_grid) = if !self.frame_paths.is_empty() && idx < self.frame_paths.len() {
            (self.frame_paths[idx].as_str(), false)
        } else {
            (self.sprite_sheet.as_deref()?, true)
        };
        let decoded = crate::common::asset_image::load_rgba(path)?;
        let rect = if from_grid {
            grid_frame_rect(decoded.width, decoded.height, self.frame_columns, self.frame_rows, self.current_frame)?
        } else {
            (0, 0, decoded.width, decoded.height)
        };
        Some((decoded, rect))
    }

    pub fn render(&self, render: &mut dyn Render) {
        // 背景
        let bg_style = self.background_color.clone().unwrap_or(ColorStyle::Color(Color::rgba(30, 30, 35, 0)));
        let draw_bg = match &bg_style {
            ColorStyle::Color(c) => c.alpha > 0,
            ColorStyle::Gradient(_) => true,
            ColorStyle::None => false,
        };
        if draw_bg {
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));
        }

        if self.total_frames == 0 {
            let placeholder_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let placeholder_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(placeholder_rect, placeholder_attr)));

            let text = Text::new(
                (self.x + 4.0) as i32,
                (self.y + (self.height - 11.0) / 2.0) as i32,
                "No frames".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 11.0));
            let text_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(140, 140, 150))));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));
            return;
        }

        // 绘制当前帧：优先真实位图（源矩形裁剪 + 镜像），缺帧源/解码失败才退化占位。
        // 缺图口径与 Image 对齐：固定占位底色、一次性诊断，不再输出 F{frame} 调试文本。
        let frame_image = self.frame_source().and_then(|(decoded, rect)| {
            let (_, _, sw, sh) = rect;
            let pixels = crop_and_flip_rgba(
                &decoded.data, decoded.width, decoded.height, rect,
                self.flip_horizontal, self.flip_vertical,
            )?;
            Some(ImageData::new(
                Arc::new(pixels), sw, sh,
                self.x, self.y, self.width, self.height,
            ))
        });

        if let Some(image) = frame_image {
            render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
            render.draw_shape(Shape::Image(image));
            render.pop_clip();
        } else {
            degrade_warn(
                DegradeDomain::AttrValue,
                "SpriteAnimation.frame_source",
                "未配置可解码的 frame-paths / sprite-sheet，当前帧渲染为占位色块",
                "设置 frame-paths 或 sprite-sheet + frame-columns/frame-rows，并确认资源路径可解码",
            );
            let frame_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let frame_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 50))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(frame_rect, frame_attr)));
        }
    }
}

impl Widget for SpriteAnimation {
    fn render(&self, render: &mut dyn Render) {
        SpriteAnimation::render(self, render);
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
}

#[cfg(test)]
include!("../../../core_tests/component/widget/sprite_animation.rs");
