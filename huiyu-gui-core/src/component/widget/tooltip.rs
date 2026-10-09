//! 工具提示控件模块
//! 提供悬浮提示组件，支持12个方向定位和 Overlay 层渲染

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::{Widget, OverlayEntry};

/// 提示框方向枚举
/// 12个方向：4个正方向 + 8个角方向
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TooltipDirection {
    /// 上方居中
    Top,
    /// 上方偏左
    TopLeft,
    /// 上方偏右
    TopRight,
    /// 下方居中
    Bottom,
    /// 下方偏左
    BottomLeft,
    /// 下方偏右
    BottomRight,
    /// 左侧居中
    Left,
    /// 左侧偏上
    LeftTop,
    /// 左侧偏下
    LeftBottom,
    /// 右侧居中
    Right,
    /// 右侧偏上
    RightTop,
    /// 右侧偏下
    RightBottom,
}

impl TooltipDirection {
    /// 从字符串解析方向
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "top" => TooltipDirection::Top,
            "top-left" | "tl" => TooltipDirection::TopLeft,
            "top-right" | "tr" => TooltipDirection::TopRight,
            "bottom" | "b" => TooltipDirection::Bottom,
            "bottom-left" | "bl" => TooltipDirection::BottomLeft,
            "bottom-right" | "br" => TooltipDirection::BottomRight,
            "left" | "l" => TooltipDirection::Left,
            "left-top" | "lt" => TooltipDirection::LeftTop,
            "left-bottom" | "lb" => TooltipDirection::LeftBottom,
            "right" | "r" => TooltipDirection::Right,
            "right-top" | "rt" => TooltipDirection::RightTop,
            "right-bottom" | "rb" => TooltipDirection::RightBottom,
            _ => TooltipDirection::Top,
        }
    }
}

/// 工具提示控件结构体
/// 悬浮提示框，在 Overlay 层渲染，支持12个方向和箭头指示
pub struct Tooltip {
    /// 控件的x坐标位置（目标区域左上角）
    pub x: f32,
    /// 控件的y坐标位置（目标区域左上角）
    pub y: f32,
    /// 目标区域宽度
    pub target_width: f32,
    /// 目标区域高度
    pub target_height: f32,
    /// 提示文本
    pub text: String,
    /// 提示方向
    pub direction: TooltipDirection,
    /// 是否可见
    pub is_visible: bool,
    /// 显示延迟（毫秒）
    pub delay_ms: u64,
    /// 显示计时器
    pub show_timer: Option<crate::common::time_compat::Instant>,
    /// 淡入进度（0.0~1.0）
    pub fade_in_progress: f32,
    /// 是否正在淡入
    pub is_fading: bool,
    /// 提示框与目标的间距
    pub gap: f32,
    /// 箭头大小（高度）
    pub arrow_size: f32,
    /// 内边距（水平）
    pub padding_h: f32,
    /// 内边距（垂直）
    pub padding_v: f32,
    /// 背景颜色
    pub bg_color: Color,
    /// 边框颜色
    pub border_color: Color,
    /// 文字颜色
    pub text_color: Color,
    /// 箭头颜色
    pub arrow_color: Color,
    /// 字体大小
    pub font_size: f32,
    /// 最大宽度
    pub max_width: f32,
    /// 窗口宽度（用于边界检测）
    pub window_width: f32,
    /// 窗口高度（用于边界检测）
    pub window_height: f32,
    /// 目标区域背景色：设置后 Tooltip 会把自身 x/y/width/height 画成一个可见的悬停
    /// 目标框（用于演示/需要显式锚点区的场景）；None 时目标区域保持不可见。
    pub target_bg_color: Option<Color>,
    /// 目标区域内居中显示的文本（配合 target_bg_color 使用，可为空）
    pub target_text: String,
    /// 目标区域文字颜色
    pub target_text_color: Color,
}

impl Tooltip {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            target_width: 0.0,
            target_height: 0.0,
            text: String::new(),
            direction: TooltipDirection::Top,
            is_visible: false,
            delay_ms: 500,
            show_timer: None,
            fade_in_progress: 0.0,
            is_fading: false,
            gap: 8.0,
            arrow_size: 6.0,
            padding_h: 10.0,
            padding_v: 6.0,
            bg_color: Color::rgb(55, 55, 65),
            border_color: Color::rgb(90, 90, 105),
            text_color: Color::rgb(230, 230, 240),
            arrow_color: Color::rgb(55, 55, 65),
            font_size: 12.0,
            max_width: 300.0,
            window_width: 800.0,
            window_height: 600.0,
            target_bg_color: None,
            target_text: String::new(),
            target_text_color: Color::rgb(255, 255, 255),
        }
    }

    /// 在指定目标区域旁显示提示
    pub fn show_at(&mut self, target_x: f32, target_y: f32, target_w: f32, target_h: f32, text: &str) {
        self.x = target_x;
        self.y = target_y;
        self.target_width = target_w;
        self.target_height = target_h;
        self.text = text.to_string();
        self.is_visible = true;
        self.show_timer = Some(crate::common::time_compat::Instant::now());
        self.fade_in_progress = 0.0;
        self.is_fading = true;
    }

    /// 隐藏提示
    pub fn hide(&mut self) {
        self.is_visible = false;
        self.show_timer = None;
        self.is_fading = false;
        self.fade_in_progress = 0.0;
    }

    /// 更新淡入动画
    pub fn update(&mut self) {
        if self.is_fading && self.is_visible {
            self.fade_in_progress += 0.1;
            if self.fade_in_progress >= 1.0 {
                self.fade_in_progress = 1.0;
                self.is_fading = false;
            }
        }
    }

    /// 获取当前透明度
    pub fn get_opacity(&self) -> f32 {
        self.fade_in_progress.min(1.0)
    }

    /// 按字符估算文本像素宽度（CJK 全角字符≈fs，ASCII≈0.55fs）。
    /// 旧实现用 `str::len()`（字节数）估算，UTF-8 下一个中文占 3 字节，
    /// 会把宽度放大到实际 2~3 倍，导致气泡尺寸虚高、居中的文本反而偏到左上角。
    fn measure_text(text: &str, fs: f32) -> f32 {
        text.chars()
            .map(|c| if (c as u32) > 0x2E7F { fs } else { fs * 0.55 })
            .sum()
    }

    /// 估算提示框尺寸
    fn get_tooltip_size(&self) -> (f32, f32) {
        let text_width = Self::measure_text(&self.text, self.font_size);
        let lines = (text_width / self.max_width).ceil() as i32;
        let lines = lines.max(1);
        let height = lines as f32 * (self.font_size + 2.0);
        (text_width.min(self.max_width) + self.padding_h * 2.0, height + self.padding_v * 2.0)
    }

    /// 根据方向计算提示框位置，带边界检测自动翻转
    fn get_position(&self) -> (f32, f32) {
        let (tw, th) = self.get_tooltip_size();
        let arrow = self.arrow_size;
        let gap = self.gap;

        let target_cx = self.x + self.target_width / 2.0;
        let target_cy = self.y + self.target_height / 2.0;
        let target_right = self.x + self.target_width;
        let target_bottom = self.y + self.target_height;

        // 先按指定方向计算
        let (mut tx, mut ty) = match self.direction {
            TooltipDirection::Top => (target_cx - tw / 2.0, self.y - th - gap - arrow),
            TooltipDirection::TopLeft => (self.x, self.y - th - gap - arrow),
            TooltipDirection::TopRight => (target_right - tw, self.y - th - gap - arrow),
            TooltipDirection::Bottom => (target_cx - tw / 2.0, target_bottom + gap + arrow),
            TooltipDirection::BottomLeft => (self.x, target_bottom + gap + arrow),
            TooltipDirection::BottomRight => (target_right - tw, target_bottom + gap + arrow),
            TooltipDirection::Left => (self.x - tw - gap - arrow, target_cy - th / 2.0),
            TooltipDirection::LeftTop => (self.x - tw - gap - arrow, self.y),
            TooltipDirection::LeftBottom => (self.x - tw - gap - arrow, target_bottom - th),
            TooltipDirection::Right => (target_right + gap + arrow, target_cy - th / 2.0),
            TooltipDirection::RightTop => (target_right + gap + arrow, self.y),
            TooltipDirection::RightBottom => (target_right + gap + arrow, target_bottom - th),
        };

        // 边界检测：如果超出窗口，自动调整
        if tx < 0.0 { tx = 4.0; }
        if ty < 0.0 { ty = 4.0; }
        if tx + tw > self.window_width { tx = self.window_width - tw - 4.0; }
        if ty + th > self.window_height { ty = self.window_height - th - 4.0; }

        (tx, ty)
    }

    /// 计算箭头位置和方向
    fn get_arrow_info(&self, tooltip_x: f32, tooltip_y: f32) -> ArrowInfo {
        let (tw, th) = self.get_tooltip_size();
        let _target_cx = self.x + self.target_width / 2.0;
        let _target_cy = self.y + self.target_height / 2.0;

        match self.direction {
            TooltipDirection::Top | TooltipDirection::TopLeft | TooltipDirection::TopRight => {
                // 箭头在底部，指向下方
                let ax = match self.direction {
                    TooltipDirection::TopLeft => tooltip_x + 16.0,
                    TooltipDirection::TopRight => tooltip_x + tw - 16.0,
                    _ => tooltip_x + tw / 2.0,
                };
                ArrowInfo {
                    points: vec![
                        (ax, tooltip_y + th),
                        (ax - self.arrow_size, tooltip_y + th + self.arrow_size),
                        (ax + self.arrow_size, tooltip_y + th + self.arrow_size),
                    ],
                }
            }
            TooltipDirection::Bottom | TooltipDirection::BottomLeft | TooltipDirection::BottomRight => {
                // 箭头在顶部，指向上方
                let ax = match self.direction {
                    TooltipDirection::BottomLeft => tooltip_x + 16.0,
                    TooltipDirection::BottomRight => tooltip_x + tw - 16.0,
                    _ => tooltip_x + tw / 2.0,
                };
                ArrowInfo {
                    points: vec![
                        (ax, tooltip_y),
                        (ax - self.arrow_size, tooltip_y - self.arrow_size),
                        (ax + self.arrow_size, tooltip_y - self.arrow_size),
                    ],
                }
            }
            TooltipDirection::Left | TooltipDirection::LeftTop | TooltipDirection::LeftBottom => {
                // 箭头在右侧，指向右方
                let ay = match self.direction {
                    TooltipDirection::LeftTop => tooltip_y + 16.0,
                    TooltipDirection::LeftBottom => tooltip_y + th - 16.0,
                    _ => tooltip_y + th / 2.0,
                };
                ArrowInfo {
                    points: vec![
                        (tooltip_x + tw, ay),
                        (tooltip_x + tw + self.arrow_size, ay - self.arrow_size),
                        (tooltip_x + tw + self.arrow_size, ay + self.arrow_size),
                    ],
                }
            }
            TooltipDirection::Right | TooltipDirection::RightTop | TooltipDirection::RightBottom => {
                // 箭头在左侧，指向左方
                let ay = match self.direction {
                    TooltipDirection::RightTop => tooltip_y + 16.0,
                    TooltipDirection::RightBottom => tooltip_y + th - 16.0,
                    _ => tooltip_y + th / 2.0,
                };
                ArrowInfo {
                    points: vec![
                        (tooltip_x, ay),
                        (tooltip_x - self.arrow_size, ay - self.arrow_size),
                        (tooltip_x - self.arrow_size, ay + self.arrow_size),
                    ],
                }
            }
        }
    }

    /// 创建 Overlay 条目（用于在 Overlay 层渲染）
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let (tw, th) = self.get_tooltip_size();
        let (tx, ty) = self.get_position();
        let bounds = (tx, ty, tw, th + self.arrow_size + self.gap);

        // 克隆渲染所需数据
        let text = self.text.clone();
        let direction = self.direction;
        let opacity = self.get_opacity();
        let bg_color = self.bg_color;
        let border_color = self.border_color;
        let text_color = self.text_color;
        let arrow_color = self.arrow_color;
        let font_size = self.font_size;
        let padding_h = self.padding_h;
        let padding_v = self.padding_v;
        let arrow_size = self.arrow_size;
        let target_x = self.x;
        let target_y = self.y;
        let target_width = self.target_width;
        let target_height = self.target_height;
        let window_width = self.window_width;
        let window_height = self.window_height;
        let gap = self.gap;
        let max_width = self.max_width;

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let alpha = (opacity * 255.0) as u8;

            // 重新计算位置（因为闭包中无法持有 &self）
            // CJK 感知的文本宽度估算（与 Self::measure_text 保持一致）：
            // 旧实现用 text.len()（UTF-8 字节数，中文≈3字节）会把宽度放大约 3 倍，
            // 导致气泡虚宽、左侧对齐绘制的文本看起来偏到左上而非居中。
            let est_w: f32 = text.chars()
                .map(|c| if (c as u32) > 0x2E7F { font_size } else { font_size * 0.55 })
                .sum();
            let text_width = est_w.min(max_width);
            let lines = (est_w / max_width).ceil() as i32;
            let lines = lines.max(1);
            let tt_h = lines as f32 * (font_size + 2.0);
            let tt_w = text_width + padding_h * 2.0;
            let tt_h = tt_h + padding_v * 2.0;

            let target_cx = target_x + target_width / 2.0;
            let target_cy = target_y + target_height / 2.0;
            let target_right = target_x + target_width;
            let target_bottom = target_y + target_height;

            let (mut tx, mut ty) = match direction {
                TooltipDirection::Top => (target_cx - tt_w / 2.0, target_y - tt_h - gap - arrow_size),
                TooltipDirection::TopLeft => (target_x, target_y - tt_h - gap - arrow_size),
                TooltipDirection::TopRight => (target_right - tt_w, target_y - tt_h - gap - arrow_size),
                TooltipDirection::Bottom => (target_cx - tt_w / 2.0, target_bottom + gap + arrow_size),
                TooltipDirection::BottomLeft => (target_x, target_bottom + gap + arrow_size),
                TooltipDirection::BottomRight => (target_right - tt_w, target_bottom + gap + arrow_size),
                TooltipDirection::Left => (target_x - tt_w - gap - arrow_size, target_cy - tt_h / 2.0),
                TooltipDirection::LeftTop => (target_x - tt_w - gap - arrow_size, target_y),
                TooltipDirection::LeftBottom => (target_x - tt_w - gap - arrow_size, target_bottom - tt_h),
                TooltipDirection::Right => (target_right + gap + arrow_size, target_cy - tt_h / 2.0),
                TooltipDirection::RightTop => (target_right + gap + arrow_size, target_y),
                TooltipDirection::RightBottom => (target_right + gap + arrow_size, target_bottom - tt_h),
            };

            if tx < 0.0 { tx = 4.0; }
            if ty < 0.0 { ty = 4.0; }
            if tx + tt_w > window_width { tx = window_width - tt_w - 4.0; }
            if ty + tt_h > window_height { ty = window_height - tt_h - 4.0; }

            // 绘制背景
            let bg = Color::rgba(bg_color.red, bg_color.green, bg_color.blue, alpha);
            let bg_rect = Rectangle::new(tx as i32, ty as i32, tt_w as i32, tt_h as i32);
            let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

            // 绘制边框
            let bc = Color::rgba(border_color.red, border_color.green, border_color.blue, alpha);
            let bw = 1.0_f32;
            let top_line = Rectangle::new(tx as i32, ty as i32, tt_w as i32, bw as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(top_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            let bottom_line = Rectangle::new(tx as i32, (ty + tt_h - bw) as i32, tt_w as i32, bw as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            let left_line = Rectangle::new(tx as i32, ty as i32, bw as i32, tt_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(left_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            let right_line = Rectangle::new((tx + tt_w - bw) as i32, ty as i32, bw as i32, tt_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(right_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));

            // 绘制箭头（三角形）
            let ac = Color::rgba(arrow_color.red, arrow_color.green, arrow_color.blue, alpha);
            let arrow_points = match direction {
                TooltipDirection::Top | TooltipDirection::TopLeft | TooltipDirection::TopRight => {
                    let ax = match direction {
                        TooltipDirection::TopLeft => tx + 16.0,
                        TooltipDirection::TopRight => tx + tt_w - 16.0,
                        _ => tx + tt_w / 2.0,
                    };
                    vec![
                        (ax, ty + tt_h),
                        (ax - arrow_size, ty + tt_h + arrow_size),
                        (ax + arrow_size, ty + tt_h + arrow_size),
                    ]
                }
                TooltipDirection::Bottom | TooltipDirection::BottomLeft | TooltipDirection::BottomRight => {
                    let ax = match direction {
                        TooltipDirection::BottomLeft => tx + 16.0,
                        TooltipDirection::BottomRight => tx + tt_w - 16.0,
                        _ => tx + tt_w / 2.0,
                    };
                    vec![
                        (ax, ty),
                        (ax - arrow_size, ty - arrow_size),
                        (ax + arrow_size, ty - arrow_size),
                    ]
                }
                TooltipDirection::Left | TooltipDirection::LeftTop | TooltipDirection::LeftBottom => {
                    let ay = match direction {
                        TooltipDirection::LeftTop => ty + 16.0,
                        TooltipDirection::LeftBottom => ty + tt_h - 16.0,
                        _ => ty + tt_h / 2.0,
                    };
                    vec![
                        (tx + tt_w, ay),
                        (tx + tt_w + arrow_size, ay - arrow_size),
                        (tx + tt_w + arrow_size, ay + arrow_size),
                    ]
                }
                TooltipDirection::Right | TooltipDirection::RightTop | TooltipDirection::RightBottom => {
                    let ay = match direction {
                        TooltipDirection::RightTop => ty + 16.0,
                        TooltipDirection::RightBottom => ty + tt_h - 16.0,
                        _ => ty + tt_h / 2.0,
                    };
                    vec![
                        (tx, ay),
                        (tx - arrow_size, ay - arrow_size),
                        (tx - arrow_size, ay + arrow_size),
                    ]
                }
            };

            // 用三角形绘制箭头
            use huiyu_gui_graphics::basic_shape::triangle::Triangle;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let tri = Triangle {
                p1: Point::new(arrow_points[0].0 as i32, arrow_points[0].1 as i32),
                p2: Point::new(arrow_points[1].0 as i32, arrow_points[1].1 as i32),
                p3: Point::new(arrow_points[2].0 as i32, arrow_points[2].1 as i32),
            };
            let arrow_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(ac)));
            render.draw_shape(Shape::Triangle(ShapeAttr(tri, arrow_draw_attr)));

            // 绘制文本
            let tc = Color::rgba(text_color.red, text_color.green, text_color.blue, alpha);
            let text_x = tx + padding_h;
            // Text.y 为文本左上角，气泡内垂直居中应为 顶部 + (高 - 字号)/2
            let text_y = ty + (tt_h - font_size) / 2.0;
            let text_shape = Text::new(text_x as i32, text_y as i32, text.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tc)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        });

        let click_fn: crate::component::widget::widget_trait::OverlayClickFn = Box::new(move |_x, _y| {
            // Tooltip 不拦截点击
            false
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }
}

/// 箭头信息（内部使用）
struct ArrowInfo {
    points: Vec<(f32, f32)>,
}

impl Widget for Tooltip {
    fn render(&self, render: &mut dyn Render) {
        // 可见目标框：把悬停锚点区域画出来（否则目标区不可见，用户不知道在哪里悬停）。
        if let Some(bg) = self.target_bg_color {
            let rect = Rectangle::new(self.x as i32, self.y as i32, self.target_width as i32, self.target_height as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(
                rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))),
            )));
            if !self.target_text.is_empty() {
                let c = self.target_text_color;
                let tfs = self.font_size + 2.0;
                let tw = render.get_text_width(&self.target_text, tfs);
                let tx = self.x + (self.target_width - tw) / 2.0;
                // Text.y 为文本左上角，目标框内垂直居中应为 顶部 + (高 - 字号)/2
                let ty = self.y + (self.target_height - tfs) / 2.0;
                let text_shape = Text::new(tx as i32, ty as i32, self.target_text.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), tfs));
                render.draw_shape(Shape::Text(ShapeAttr(
                    text_shape,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))),
                )));
            }
        }

        if !self.is_visible {
            return;
        }

        let opacity = self.get_opacity();
        let alpha = (opacity * 255.0) as u8;
        let (tw, th) = self.get_tooltip_size();
        let (tx, ty) = self.get_position();

        // 绘制背景
        let bg = Color::rgba(self.bg_color.red, self.bg_color.green, self.bg_color.blue, alpha);
        let bg_rect = Rectangle::new(tx as i32, ty as i32, tw as i32, th as i32);
        let bg_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        // 绘制边框
        let bc = Color::rgba(self.border_color.red, self.border_color.green, self.border_color.blue, alpha);
        let bw = 1.0_f32;
        let top_line = Rectangle::new(tx as i32, ty as i32, tw as i32, bw as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
        let bottom_line = Rectangle::new(tx as i32, (ty + th - bw) as i32, tw as i32, bw as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
        let left_line = Rectangle::new(tx as i32, ty as i32, bw as i32, th as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
        let right_line = Rectangle::new((tx + tw - bw) as i32, ty as i32, bw as i32, th as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right_line, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));

        // 绘制箭头
        let arrow_info = self.get_arrow_info(tx, ty);
        let ac = Color::rgba(self.arrow_color.red, self.arrow_color.green, self.arrow_color.blue, alpha);
        use huiyu_gui_graphics::basic_shape::triangle::Triangle;
        use huiyu_gui_graphics::basic_shape::point::Point;
        let tri = Triangle {
            p1: Point::new(arrow_info.points[0].0 as i32, arrow_info.points[0].1 as i32),
            p2: Point::new(arrow_info.points[1].0 as i32, arrow_info.points[1].1 as i32),
            p3: Point::new(arrow_info.points[2].0 as i32, arrow_info.points[2].1 as i32),
        };
        let arrow_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(ac)));
        render.draw_shape(Shape::Triangle(ShapeAttr(tri, arrow_draw_attr)));

        // 绘制文本（在气泡内水平/垂直居中）
        let tc = Color::rgba(self.text_color.red, self.text_color.green, self.text_color.blue, alpha);
        let text_w = Self::measure_text(&self.text, self.font_size).min(self.max_width);
        let text_x = tx + (tw - text_w) / 2.0;
        // Text.y 为文本左上角，气泡内垂直居中应为 顶部 + (高 - 字号)/2
        let text_y = ty + (th - self.font_size) / 2.0;
        let text_shape = Text::new(text_x as i32, text_y as i32, self.text.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), self.font_size));
        let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tc)));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.target_width = width;
        self.target_height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.target_width, self.target_height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
