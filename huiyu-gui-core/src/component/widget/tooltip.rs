//! 工具提示控件模块
//! 提供悬浮提示组件，支持12个方向定位和 Overlay 层渲染

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight};
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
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
    pub fn from_dsl(s: &str) -> Self {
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

/// 角落变体（top-left / right-bottom 等）箭头沿气泡边线的落点偏移
const ARROW_CORNER: f32 = 16.0;

/// 字重字符串解析（DSL `font-weight`：normal / bold / medium / light / thin）。
/// 与 CheckBox 的口径一致：无法识别的取值回落 Normal，数字写法只认 `>=600` 为粗体。
pub fn parse_font_weight(s: &str) -> FontWeight {
    match s.trim().to_lowercase().as_str() {
        "bold" => FontWeight::Bold,
        "thin" => FontWeight::Thin,
        "light" => FontWeight::Light,
        "medium" => FontWeight::Medium,
        "600" | "700" | "800" | "900" => FontWeight::Bold,
        _ => FontWeight::Normal,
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
    /// 箭头大小（顶点伸出气泡边缘的长度，同时是底边的一半）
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
    /// 箭头颜色：`None` 表示跟随 `bg_color`（只写 `bg-color` 时箭头与气泡同色，不必再配一遍）
    pub arrow_color: Option<Color>,
    /// 边框线宽（DSL `border-width`，0 = 不描边）
    pub border_width: f32,
    /// 气泡圆角半径（DSL `border-radius`）
    pub border_radius: f32,
    /// 是否绘制指向箭头（DSL `show-arrow: false` 关闭，关闭后位置也不再为箭头预留空间）
    pub show_arrow: bool,
    /// 字体大小
    pub font_size: f32,
    /// 文字字体族（DSL `font-family`）
    pub font_family: String,
    /// 文字字重（DSL `font-weight`）
    pub font_weight: FontWeight,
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
            arrow_color: None,
            border_width: 1.0,
            border_radius: 6.0,
            show_arrow: true,
            font_size: 12.0,
            font_family: "Microsoft YaHei".to_string(),
            font_weight: FontWeight::Normal,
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

    /// 单字符估算宽度：CJK 全角≈1em，ASCII≈0.58em。
    /// 旧实现用 `str::len()`（字节数）估算，UTF-8 下一个中文占 3 字节，会把宽度放大到
    /// 实际 2~3 倍；而 0.55 的 ASCII 系数又低估英文宽度，长英文文本会探出气泡右缘。
    fn char_width(c: char, fs: f32) -> f32 {
        if (c as u32) > 0x2E7F { fs } else { fs * 0.58 }
    }

    /// 按字符估算文本像素宽度（CJK 感知）
    fn measure_text(text: &str, fs: f32) -> f32 {
        text.chars().map(|c| Self::char_width(c, fs)).sum()
    }

    /// 行高：字号 + 2px 行间距（沿用旧的气泡高度口径）
    fn line_height(&self) -> f32 {
        self.font_size + 2.0
    }

    /// 箭头在定位上实际占用的长度：`show-arrow: false` 时归零，
    /// 关闭箭头后气泡会自动贴回 `gap` 处，不会留下一段空洞。
    fn arrow_len(&self) -> f32 {
        if self.show_arrow { self.arrow_size } else { 0.0 }
    }

    /// 文本折行：先按 `\n` 分段，再按 `max-width` 逐字累加切分。
    /// 折行必须在组件侧完成：渲染层的文本位图缓存只有一行高，把整段长文本交给
    /// 单个 `Text` 只会画出首行（旧实现算出了行数却从不真正换行）。
    fn wrap_lines(&self) -> Vec<String> {
        let fs = self.font_size;
        let max_w = if self.max_width > 0.0 { self.max_width } else { f32::MAX };
        let mut lines: Vec<String> = Vec::new();
        for segment in self.text.split('\n') {
            if segment.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut current = String::new();
            let mut cur_w = 0.0;
            for c in segment.chars() {
                let cw = Self::char_width(c, fs);
                if !current.is_empty() && cur_w + cw > max_w {
                    lines.push(std::mem::take(&mut current));
                    cur_w = 0.0;
                }
                cur_w += cw;
                current.push(c);
            }
            if !current.is_empty() {
                lines.push(current);
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }

    /// 估算提示框尺寸（宽度受 `max-width` 约束，高度按实际行数）
    fn get_tooltip_size(&self) -> (f32, f32) {
        let lines = self.wrap_lines();
        let content_w = lines.iter()
            .map(|l| Self::measure_text(l, self.font_size))
            .fold(0.0_f32, f32::max);
        let content_h = lines.len() as f32 * self.line_height();
        (content_w + self.padding_h * 2.0, content_h + self.padding_v * 2.0)
    }

    /// 根据方向计算提示框位置，带边界检测自动翻转
    fn get_position(&self) -> (f32, f32) {
        let (tw, th) = self.get_tooltip_size();
        let arrow = self.arrow_len();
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

    /// 生成一份可 move 进 Overlay 闭包的「几何 + 样式」快照。
    /// 此前 `Widget::render` 与 Overlay 闭包各抄了一遍定位/箭头/绘制算法，任一处
    /// 改动都会让两条路径分叉；现在都只算一次并由 `render_bubble` 单点绘制。
    pub fn plan(&self) -> BubblePlan {
        let (tw, th) = self.get_tooltip_size();
        let (tx, ty) = self.get_position();
        BubblePlan {
            x: tx,
            y: ty,
            w: tw,
            h: th,
            lines: self.wrap_lines(),
            direction: self.direction,
            target: (self.x, self.y, self.target_width, self.target_height),
            bg: self.bg_color,
            border: self.border_color,
            text: self.text_color,
            arrow: self.arrow_color.unwrap_or(self.bg_color),
            border_width: self.border_width,
            radius: self.border_radius,
            arrow_size: self.arrow_size,
            show_arrow: self.show_arrow,
            padding_h: self.padding_h,
            padding_v: self.padding_v,
            font_size: self.font_size,
            line_height: self.line_height(),
            font_family: self.font_family.clone(),
            font_weight: self.font_weight,
        }
    }

    /// 创建 Overlay 条目（用于在 Overlay 层渲染）
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let plan = self.plan();
        let bounds = plan.overlay_bounds();
        let alpha = (self.get_opacity() * 255.0) as u8;

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| render_bubble(render, &plan, alpha));
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |_x, _y| {
                // Tooltip 不拦截点击
                false
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }
}

impl Default for Tooltip {
    fn default() -> Self {
        Self::new()
    }
}

/// 气泡绘制快照：几何 + 样式 + 已拆好的文本行（可 `Clone` 迚进 Overlay 闭包）
#[derive(Clone)]
pub struct BubblePlan {
    /// 气泡左上角 X
    pub x: f32,
    /// 气泡左上角 Y
    pub y: f32,
    /// 气泡宽
    pub w: f32,
    /// 气泡高
    pub h: f32,
    /// 折行后的文本行
    pub lines: Vec<String>,
    /// 弹出方向
    pub direction: TooltipDirection,
    /// 目标锚点区 `(x, y, width, height)`
    pub target: (f32, f32, f32, f32),
    pub bg: Color,
    pub border: Color,
    pub text: Color,
    /// 箭头填充色（未单独配置时等于 `bg`）
    pub arrow: Color,
    pub border_width: f32,
    pub radius: f32,
    pub arrow_size: f32,
    pub show_arrow: bool,
    pub padding_h: f32,
    pub padding_v: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub font_family: String,
    pub font_weight: FontWeight,
}

/// 箭头几何：三个顶点 + 两条需要描边的斜边（底边落在气泡填充区内，不描）
struct ArrowShape {
    tri: [(f32, f32); 3],
    sides: [((f32, f32), (f32, f32)); 2],
}

impl BubblePlan {
    /// 箭头沿气泡边线的锚点：夹到圆角之外，避免箭头咬掉圆角导致接缝错位
    fn clamp_anchor(&self, v: f32, vertical: bool) -> f32 {
        let pad = self.radius + self.arrow_size * 0.5;
        let (lo, hi) = if vertical {
            (self.y + pad, self.y + self.h - pad)
        } else {
            (self.x + pad, self.x + self.w - pad)
        };
        if hi <= lo {
            if vertical { self.y + self.h / 2.0 } else { self.x + self.w / 2.0 }
        } else {
            v.max(lo).min(hi)
        }
    }

    /// 计算箭头几何：底边贴在气泡**填充区**边界（内缩一个线宽以盖住该段边框），
    /// 顶点**朝目标**伸出 `arrow_size`。
    /// 旧实现把顶点画在气泡边上、底边凸向外侧，箭头整体倒置，看起来像气泡被咬了
    /// 一块而不是指向目标；且角落变体落点硬编码在气泡自算的 16px，与目标无关。
    fn arrow_shape(&self) -> Option<ArrowShape> {
        if !self.show_arrow || self.arrow_size <= 0.0 {
            return None;
        }
        let a = self.arrow_size;
        // 底边内缩量：有边框时贴到填充区边界，无边框时不内缩
        let inset = if self.border_width > 0.0 { self.border_width } else { 0.0 };
        let (tx, ty, tw, th) = self.target;
        let cx = tx + tw / 2.0;
        let cy = ty + th / 2.0;
        let tr = tx + tw;
        let tb = ty + th;
        let br = self.x + self.w;
        let bb = self.y + self.h;

        match self.direction {
            TooltipDirection::Top | TooltipDirection::TopLeft | TooltipDirection::TopRight => {
                // 气泡在目标上方：箭头在底边，顶点朝下指向目标
                let raw = match self.direction {
                    TooltipDirection::TopLeft => tx + ARROW_CORNER,
                    TooltipDirection::TopRight => tr - ARROW_CORNER,
                    _ => cx,
                };
                let ax = self.clamp_anchor(raw, false);
                let base_y = bb - inset;
                let tip = (ax, bb + a);
                Some(ArrowShape {
                    tri: [(ax - a, base_y), tip, (ax + a, base_y)],
                    sides: [((ax - a, base_y), tip), (tip, (ax + a, base_y))],
                })
            }
            TooltipDirection::Bottom | TooltipDirection::BottomLeft | TooltipDirection::BottomRight => {
                // 气泡在目标下方：箭头在顶边，顶点朝上指向目标
                let raw = match self.direction {
                    TooltipDirection::BottomLeft => tx + ARROW_CORNER,
                    TooltipDirection::BottomRight => tr - ARROW_CORNER,
                    _ => cx,
                };
                let ax = self.clamp_anchor(raw, false);
                let base_y = self.y + inset;
                let tip = (ax, self.y - a);
                Some(ArrowShape {
                    tri: [(ax - a, base_y), tip, (ax + a, base_y)],
                    sides: [((ax - a, base_y), tip), (tip, (ax + a, base_y))],
                })
            }
            TooltipDirection::Left | TooltipDirection::LeftTop | TooltipDirection::LeftBottom => {
                // 气泡在目标左侧：箭头在右边，顶点朝右指向目标
                let raw = match self.direction {
                    TooltipDirection::LeftTop => ty + ARROW_CORNER,
                    TooltipDirection::LeftBottom => tb - ARROW_CORNER,
                    _ => cy,
                };
                let ay = self.clamp_anchor(raw, true);
                let base_x = br - inset;
                let tip = (br + a, ay);
                Some(ArrowShape {
                    tri: [(base_x, ay - a), tip, (base_x, ay + a)],
                    sides: [((base_x, ay - a), tip), (tip, (base_x, ay + a))],
                })
            }
            TooltipDirection::Right | TooltipDirection::RightTop | TooltipDirection::RightBottom => {
                // 气泡在目标右侧：箭头在左边，顶点朝左指向目标
                let raw = match self.direction {
                    TooltipDirection::RightTop => ty + ARROW_CORNER,
                    TooltipDirection::RightBottom => tb - ARROW_CORNER,
                    _ => cy,
                };
                let ay = self.clamp_anchor(raw, true);
                let base_x = self.x + inset;
                let tip = (self.x - a, ay);
                Some(ArrowShape {
                    tri: [(base_x, ay - a), tip, (base_x, ay + a)],
                    sides: [((base_x, ay - a), tip), (tip, (base_x, ay + a))],
                })
            }
        }
    }

    /// Overlay 需要刷新的外接矩形：气泡 ∪ 箭头（不再包含 `gap` 那段空白）
    pub fn overlay_bounds(&self) -> (f32, f32, f32, f32) {
        let a = if self.show_arrow { self.arrow_size } else { 0.0 };
        let (mut x0, mut y0, mut x1, mut y1) = (self.x, self.y, self.x + self.w, self.y + self.h);
        match self.direction {
            TooltipDirection::Top | TooltipDirection::TopLeft | TooltipDirection::TopRight => y1 += a,
            TooltipDirection::Bottom | TooltipDirection::BottomLeft | TooltipDirection::BottomRight => y0 -= a,
            TooltipDirection::Left | TooltipDirection::LeftTop | TooltipDirection::LeftBottom => x1 += a,
            TooltipDirection::Right | TooltipDirection::RightTop | TooltipDirection::RightBottom => x0 -= a,
        }
        (x0, y0, x1 - x0, y1 - y0)
    }
}

/// 叠加淡入透明度
fn fade(c: Color, alpha: u8) -> Color {
    Color::rgba(c.red, c.green, c.blue, alpha)
}

/// 气泡（背景 + 边框 + 箭头 + 多行文本）的唯一绘制实现
fn render_bubble(render: &mut dyn Render, p: &BubblePlan, alpha: u8) {
    let bw = if p.border_width > 0.0 { p.border_width } else { 0.0 };
    let bg = fade(p.bg, alpha);
    let bc = fade(p.border, alpha);

    // 主体：外层铺边框色 + 内层铺底色（与 CheckBox 同款，避开 stroke 的整数截断毛边）
    if bw > 0.0 {
        if p.radius > 0.0 {
            let outer = Rectangle::new_with_radius(p.x as i32, p.y as i32, p.w as i32, p.h as i32,
                Radius::new_with_same(Unit::Px(p.radius as i32)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(outer,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            let inner_w = (p.w - bw * 2.0).max(0.0);
            let inner_h = (p.h - bw * 2.0).max(0.0);
            if inner_w > 0.0 && inner_h > 0.0 {
                let inner_r = (p.radius - bw).max(0.0);
                let inner = Rectangle::new_with_radius((p.x + bw) as i32, (p.y + bw) as i32,
                    inner_w as i32, inner_h as i32, Radius::new_with_same(Unit::Px(inner_r as i32)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(inner,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
            }
        } else {
            let outer = Rectangle::new(p.x as i32, p.y as i32, p.w as i32, p.h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(outer,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
            let inner_w = (p.w - bw * 2.0).max(0.0);
            let inner_h = (p.h - bw * 2.0).max(0.0);
            if inner_w > 0.0 && inner_h > 0.0 {
                let inner = Rectangle::new((p.x + bw) as i32, (p.y + bw) as i32, inner_w as i32, inner_h as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(inner,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
            }
        }
    } else if p.radius > 0.0 {
        let body = Rectangle::new_with_radius(p.x as i32, p.y as i32, p.w as i32, p.h as i32,
            Radius::new_with_same(Unit::Px(p.radius as i32)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(body,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
    } else {
        let body = Rectangle::new(p.x as i32, p.y as i32, p.w as i32, p.h as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(body,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
    }

    // 箭头：先用填充三角盖住底边那一段边框（消除接缝），再描两条斜边
    if let Some(shape) = p.arrow_shape() {
        let ac = fade(p.arrow, alpha);
        let tri = Triangle {
            p1: Point::new(shape.tri[0].0 as i32, shape.tri[0].1 as i32),
            p2: Point::new(shape.tri[1].0 as i32, shape.tri[1].1 as i32),
            p3: Point::new(shape.tri[2].0 as i32, shape.tri[2].1 as i32),
        };
        render.draw_shape(Shape::Triangle(ShapeAttr(tri,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(ac))))));
        if bw > 0.0 {
            let stroke = DrawAttr::new().stroke_attr(StrokeAttr::new()
                .line_width((bw as u32).max(1))
                .color_style(ColorStyle::Color(bc)));
            for (start, end) in &shape.sides {
                let l = Line {
                    p1: Point::new(start.0 as i32, start.1 as i32),
                    p2: Point::new(end.0 as i32, end.1 as i32),
                    width: bw,
                    color: p.border,
                };
                render.draw_shape(Shape::Line(ShapeAttr(l, stroke.clone())));
            }
        }
    }

    // 文本：逐行绘制（渲染层单个 Text 只有一行高，长文本必须先折行）
    let tc = fade(p.text, alpha);
    let content_w = (p.w - p.padding_h * 2.0).max(0.0);
    let block_h = p.lines.len() as f32 * p.line_height;
    // 整块文本在气泡内垂直居中（单行时与旧口径等价）
    let top = p.y + (p.h - block_h) / 2.0;
    for (i, line) in p.lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let lw = render.get_text_width(line, p.font_size).min(content_w).max(0.0);
        let lx = p.x + p.padding_h + (content_w - lw) / 2.0;
        let ly = top + i as f32 * p.line_height + (p.line_height - p.font_size) / 2.0;
        let font = Font {
            family: p.font_family.clone(),
            size: p.font_size,
            weight: p.font_weight,
            ..Default::default()
        };
        let t = Text::new(lx as i32, ly as i32, line.clone()).with_font(font);
        render.draw_shape(Shape::Text(ShapeAttr(t,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tc))))));
    }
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
                    .with_font(Font::new(self.font_family.clone(), tfs));
                render.draw_shape(Shape::Text(ShapeAttr(
                    text_shape,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))),
                )));
            }
        }

        if !self.is_visible {
            return;
        }

        let alpha = (self.get_opacity() * 255.0) as u8;
        render_bubble(render, &self.plan(), alpha);
    }

    /// DSL 静态属性走 `create_widget` 工厂臂，而 `{{}}` 绑定与设计器实时改属性走这里。
    /// trait 默认实现只识别 width/height，不 override 会让其余属性被静默丢弃
    /// （设计器里 `Tooltip { text: {{undo_text}} }` 的绑定此前就一直是无效的）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::tooltip::TooltipDirection as D;
        let v = value.trim();
        match attr_name {
            "text" => self.text = value.to_string(),
            "direction" => self.direction = D::from_dsl(value),
            "delay" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.delay_ms = f.max(0.0) as u64; }
            }
            "gap" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.gap = f.max(0.0); }
            }
            "max-width" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.max_width = f.max(1.0); }
            }
            "font-size" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.font_size = f.max(1.0); }
            }
            "font-family" => self.font_family = value.to_string(),
            "font-weight" => self.font_weight = parse_font_weight(value),
            "bg-color" => {
                if let Some(c) = crate::ui::builder::parse_color(v) { self.bg_color = c; }
            }
            "border-color" => {
                if let Some(c) = crate::ui::builder::parse_color(v) { self.border_color = c; }
            }
            "text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(v) { self.text_color = c; }
            }
            // 空串表示恢复“跟随气泡底色”
            "arrow-color" => {
                self.arrow_color = if v.is_empty() { None } else { crate::ui::builder::parse_color(v) };
            }
            "border-width" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.border_width = f.max(0.0); }
            }
            "border-radius" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.border_radius = f.max(0.0); }
            }
            "arrow-size" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.arrow_size = f.max(0.0); }
            }
            "show-arrow" => self.show_arrow = crate::ui::attr_parse::parse_bool(v),
            "padding-h" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.padding_h = f.max(0.0); }
            }
            "padding-v" => {
                if let Some(f) = crate::ui::attr_parse::parse_f32(v) { self.padding_v = f.max(0.0); }
            }
            "background-color" => self.target_bg_color = crate::ui::builder::parse_color(v),
            "target-text" => self.target_text = value.to_string(),
            "target-text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(v) { self.target_text_color = c; }
            }
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::shape::Shape;

    /// 记录全部绘制图元，用于断言箭头朝向/颜色/折行真正落到了绘制指令上
    struct Recorder {
        shapes: Vec<Shape>,
    }
    type TrianglePts = ((i32, i32), (i32, i32), (i32, i32));
    type RectFill = (i32, i32, i32, i32, (u8, u8, u8));
    impl Recorder {
        fn new() -> Self {
            Self { shapes: Vec::new() }
        }
        fn triangles(&self) -> Vec<TrianglePts> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Triangle(ShapeAttr(t, _)) => Some(((t.p1.x, t.p1.y), (t.p2.x, t.p2.y), (t.p3.x, t.p3.y))),
                _ => None,
            }).collect()
        }
        fn stroke_lines(&self) -> usize {
            self.shapes.iter().filter(|s| matches!(s, Shape::Line(_))).count()
        }
        fn rect_fills(&self) -> Vec<RectFill> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Rectangle(ShapeAttr(r, attr)) => match &attr.fill_attr {
                    Some(f) => match &f.color_style {
                        ColorStyle::Color(c) => Some((r.x, r.y, r.width, r.height, (c.red, c.green, c.blue))),
                        _ => None,
                    },
                    None => None,
                },
                _ => None,
            }).collect()
        }
        fn texts(&self) -> Vec<(String, String, FontWeight)> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Text(ShapeAttr(t, _)) => Some((t.content.clone(), t.font.family.clone(), t.font.weight)),
                _ => None,
            }).collect()
        }
    }
    impl Render for Recorder {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes.push(shape);
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
            text.chars().count() as f32 * font_size * 0.58
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    /// 目标锚点区固定在 (100,100)-(160,120)，与 tooltip.ui 里的演示尺寸同量级
    fn fixture(text: &str, direction: TooltipDirection) -> Tooltip {
        let mut t = Tooltip::new();
        t.text = text.to_string();
        t.direction = direction;
        t.x = 100.0;
        t.y = 100.0;
        t.target_width = 60.0;
        t.target_height = 20.0;
        t.is_visible = true;
        t.fade_in_progress = 1.0;
        t
    }

    /// 箭头顶点必须朝目标伸出（旧实现顶点贴着气泡边缘、底边凸向外，整体倒置）
    #[test]
    fn arrow_apex_points_at_the_target() {
        let t = fixture("上方弹出的提示", TooltipDirection::Top);
        let p = t.plan();
        let s = p.arrow_shape().expect("默认应绘制箭头");
        // 顶点（第二个点）要比底边两点更靠目标一侧：目标在气泡下方 → 顶点 y 更大
        assert!(s.tri[1].1 > s.tri[0].1, "箭头顶点应朝目标伸出，不得倒置");
        // 顶点落在目标上边缘 - gap 处（而不是贴着气泡边）
        assert!((s.tri[1].1 - (t.y - t.gap)).abs() < 1.0, "顶点应指向目标而非停在气泡边缘");
        // 底边内缩一个线宽，正好盖住气泡底边那段边框（消除接缝）
        assert!((s.tri[0].1 - (p.y + p.h - p.border_width)).abs() < 1.0);
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        assert_eq!(r.stroke_lines(), 2, "箭头应补 2 条描边斜边");

        // 左右向同样不得倒置：Left 时气泡在目标左侧，箭头在右边、顶点朝右
        let t2 = fixture("左侧弹出的提示", TooltipDirection::Left);
        let p2 = t2.plan();
        let s2 = p2.arrow_shape().unwrap();
        assert!(s2.tri[1].0 > s2.tri[0].0, "Left 方向的箭头顶点应朝右指向目标");
    }

    /// 角落变体的箭头落点应跟着目标走，并被夹到圆角之外
    #[test]
    fn corner_arrow_follows_target_and_avoids_rounded_corner() {
        let t = fixture("右上角对齐弹出", TooltipDirection::TopRight);
        let p = t.plan();
        let s = p.arrow_shape().unwrap();
        let target_right = t.x + t.target_width;
        assert!((s.tri[1].0 - (target_right - ARROW_CORNER)).abs() < 1.0,
            "角落箭头应落在目标右边缘内侧 16px，而非气泡自算的位置");

        // 圆角很大时（pad = 30 + 3 > 16）落点被夹到圆角外，不会咬掉圆角
        let mut big = fixture("右上角对齐弹出", TooltipDirection::TopRight);
        big.border_radius = 30.0;
        let bp = big.plan();
        let bs = bp.arrow_shape().unwrap();
        let hi = bp.x + bp.w - bp.radius - bp.arrow_size * 0.5;
        assert!((bs.tri[1].0 - hi).abs() < 1.0, "落点应被夹住以免压到圆角");
    }

    /// arrow-color 缺省跟随气泡底色，显式配置后生效
    #[test]
    fn arrow_color_follows_bg_unless_configured() {
        let mut t = fixture("提示", TooltipDirection::Right);
        t.bg_color = Color::rgb(10, 20, 30);
        assert_eq!(t.plan().arrow, Color::rgb(10, 20, 30), "未写 arrow-color 时箭头应跟随底色");
        t.arrow_color = Some(Color::rgb(200, 0, 0));
        assert_eq!(t.plan().arrow, Color::rgb(200, 0, 0));
    }

    /// 关闭箭头后既不画图元，也不在定位上预留那 6px
    #[test]
    fn hiding_arrow_reclaims_its_reserved_space() {
        let mut t = fixture("提示", TooltipDirection::Top);
        let with = t.plan();
        t.show_arrow = false;
        let without = t.plan();
        assert!((without.y - (with.y + t.arrow_size)).abs() < 1.0, "关闭箭头后气泡应贴回 gap 处");
        let mut r = Recorder::new();
        render_bubble(&mut r, &without, 255);
        assert!(r.triangles().is_empty(), "show-arrow: false 不应画出三角形");
        assert_eq!(r.stroke_lines(), 0);
    }

    /// 长文本必须真正折行并逐行绘制（渲染层单个 Text 只有一行高）
    #[test]
    fn long_text_is_wrapped_and_drawn_line_by_line() {
        let mut t = fixture(&"A".repeat(80), TooltipDirection::Top);
        t.max_width = 100.0;
        let p = t.plan();
        assert!(p.lines.len() >= 5, "超宽文本应折行，实际 {} 行", p.lines.len());
        for line in &p.lines {
            assert!(Tooltip::measure_text(line, t.font_size) <= 100.0 + 1e-3, "折行不得超出 max-width");
        }
        assert!(p.h > t.font_size * 2.0, "气泡高度应随行数增长");
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        assert_eq!(r.texts().len(), p.lines.len(), "每行都要单独画一次");
    }

    /// `\n` 应作为硬换行保留
    #[test]
    fn newline_makes_a_hard_break() {
        let t = fixture("第一行\n第二行", TooltipDirection::Top);
        let p = t.plan();
        assert_eq!(p.lines, vec!["第一行".to_string(), "第二行".to_string()]);
    }

    /// 边框用「外层铺边框色 + 内层铺底色」而非 stroke，避免整数截断毛边
    #[test]
    fn bubble_body_uses_layered_rects_for_border() {
        let t = fixture("提示", TooltipDirection::Bottom);
        let p = t.plan();
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        let fills = r.rect_fills();
        assert_eq!(fills.len(), 2, "应为外层边框色 + 内层底色");
        assert_eq!(fills[0].4, (t.border_color.red, t.border_color.green, t.border_color.blue));
        assert_eq!(fills[1].4, (t.bg_color.red, t.bg_color.green, t.bg_color.blue));
        assert_eq!(fills[1].0, (p.x + p.border_width) as i32, "内层应内缩一个线宽");
        assert_eq!(fills[0].4, (90, 90, 105), "缺省边框色");
    }

    /// `border-width: 0` 时应只铺一层底色，不再多铺一层边框色
    #[test]
    fn zero_border_width_draws_single_fill() {
        let mut t = fixture("提示", TooltipDirection::Top);
        t.border_width = 0.0;
        let mut r = Recorder::new();
        render_bubble(&mut r, &t.plan(), 255);
        assert_eq!(r.rect_fills().len(), 1);
    }

    /// Overlay 刷新区应紧贴气泡 + 箭头，不再把 gap 那段空白也算进去
    #[test]
    fn overlay_bounds_cover_arrow_but_not_gap() {
        let t = fixture("提示", TooltipDirection::Top);
        let p = t.plan();
        let (bx, by, bw, bh) = p.overlay_bounds();
        assert_eq!((bx, by), (p.x, p.y));
        assert_eq!(bw, p.w);
        assert!((bh - (p.h + p.arrow_size)).abs() < 1e-3);
        assert!(bh < p.h + p.arrow_size + t.gap, "不应包含 gap 空白");
    }

    /// DSL 样式属性必须由工厂臂消费（此前颜色/字体全部写死，一个都读不到）
    #[test]
    fn dsl_style_attrs_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::locate::locate;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Tooltip {
            text: "样式提示" direction: bottom bg-color: #2b6cb0 border-color: #90cdf4
            border-width: 2px text-color: #e6fffa arrow-color: #f56565 border-radius: 10px
            arrow-size: 9px show-arrow: false font-family: "SimSun" font-weight: bold
            padding-h: 14px padding-v: 8px max-width: 160px gap: 12 delay: 200
            width: 80px height: 24px
        }"#;
        let comps = parse_layout(src);
        let layouts = locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Tooltip 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let tip = guard.as_any_mut().downcast_mut::<Tooltip>().expect("应为 Tooltip");
        assert_eq!(tip.bg_color, Color::rgb(0x2b, 0x6c, 0xb0));
        assert_eq!(tip.border_color, Color::rgb(0x90, 0xcd, 0xf4));
        assert_eq!(tip.text_color, Color::rgb(0xe6, 0xff, 0xfa));
        assert_eq!(tip.arrow_color, Some(Color::rgb(0xf5, 0x65, 0x65)));
        assert_eq!(tip.border_width, 2.0);
        assert_eq!(tip.border_radius, 10.0);
        assert_eq!(tip.arrow_size, 9.0);
        assert!(!tip.show_arrow, "DSL `show-arrow: false` 应关掉箭头");
        assert_eq!(tip.font_family, "SimSun");
        assert_eq!(tip.font_weight, FontWeight::Bold);
        assert_eq!(tip.padding_h, 14.0);
        assert_eq!(tip.padding_v, 8.0);
        assert_eq!(tip.max_width, 160.0);
        assert_eq!(tip.gap, 12.0);
        assert_eq!(tip.delay_ms, 200);
        assert_eq!(tip.direction, TooltipDirection::Bottom);
    }

    /// `{{}}` 绑定与设计器实时改属性走 `set_attr`：trait 默认实现只认 width/height，
    /// 不 override 会让设计器里 `Tooltip { text: {{undo_text}} }` 静默失效。
    #[test]
    fn set_attr_applies_bindings_and_keeps_common_attrs() {
        let mut t = Tooltip::new();
        t.set_attr("text", "绑定后的提示");
        t.set_attr("direction", "right-top");
        t.set_attr("bg-color", "#ff0000");
        t.set_attr("font-weight", "bold");
        t.set_attr("show-arrow", "false");
        t.set_attr("border-radius", "12px");
        t.set_attr("width", "120px");
        assert_eq!(t.text, "绑定后的提示");
        assert_eq!(t.direction, TooltipDirection::RightTop);
        assert_eq!(t.bg_color, Color::rgb(255, 0, 0));
        assert_eq!(t.font_weight, FontWeight::Bold);
        assert!(!t.show_arrow);
        assert_eq!(t.border_radius, 12.0);
        assert_eq!(t.target_width, 120.0, "width 应仍由公共属性路径落到目标区宽度");

        // arrow-color 传空串 → 恢复跟随底色
        t.set_attr("arrow-color", "");
        assert_eq!(t.arrow_color, None);
    }
}
