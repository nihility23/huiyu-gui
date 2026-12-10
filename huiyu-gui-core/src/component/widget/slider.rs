//! 滑块控件模块
//! 提供滑块/滑动条组件，支持水平/垂直方向、步进值调整、数值显示、
//! 手柄图标切换（正常/悬停/拖拽）以及滑轨样式自定义

use super::common::LayoutDirection;
use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_common::Value;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use std::sync::Arc;

/// 解码后的图标数据（设置属性时解码缓存，渲染时直接使用）
struct DecodedIcon {
    /// RGBA 像素数据
    data: Arc<Vec<u8>>,
    /// 图标宽度（像素）
    width: u32,
    /// 图标高度（像素）
    height: u32,
}

/// 从资源加载图标（统一经 AssetProvider + image 解码，与 Image 组件一致）
fn load_icon(path: &str) -> Option<DecodedIcon> {
    let d = crate::common::asset_image::load_rgba(path)?;
    tracing::debug!("Loaded slider icon '{}': {}x{} pixels", path, d.width, d.height);
    Some(DecodedIcon {
        data: d.data,
        width: d.width,
        height: d.height,
    })
}

/// 滑块控件结构体
/// 用于在指定范围内选择数值的交互式滑块组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Slider {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 最小值
    #[bind("min")]
    pub min_value: f32,
    /// 最大值
    #[bind("max")]
    pub max_value: f32,
    /// 当前值（需按 min/max 夹取，不参与字段宏，由 set_attr 手动处理）
    #[bind(skip)]
    pub value: f32,
    /// 步进值（每次调整的最小增量）
    pub step: f32,
    /// 是否正在拖拽滑块手柄
    #[bind(skip)]
    pub is_dragging: bool,
    /// 是否获得焦点
    #[bind(skip)]
    pub is_focused: bool,
    /// 滑块方向（水平或垂直）
    pub orientation: LayoutDirection,
    /// 是否显示当前数值
    pub show_value: bool,
    /// 是否处于按下状态
    #[bind(skip)]
    pub is_pressed: bool,
    /// 鼠标是否悬停在控件上
    #[bind(skip)]
    pub is_hovered: bool,
    /// 填充颜色（可选，支持颜色字符串解析；作为 fill_color 的低优先级后备）
    pub color: Option<String>,
    /// 滑轨颜色（未填充部分轨道）
    pub track_color: Option<Color>,
    /// 填充颜色（已填充部分轨道）
    pub fill_color: Option<Color>,
    /// 手柄颜色
    pub handle_color: Option<Color>,
    /// 手柄宽度（0 表示自动：水平方向默认 10px）
    pub handle_width: f32,
    /// 手柄高度（0 表示自动：取控件高度一半，最小 8px）
    pub handle_height: f32,
    /// 滑轨厚度（0 表示默认 3px）
    pub track_thickness: f32,
    /// 是否为区间（双柄）模式：true 时同时拖拽 value（下界柄）与 end_value（上界柄）
    pub range: bool,
    /// 区间模式的上界值（需按 min/max 且不小于 value 夹取，不参与字段宏，由 set_attr 手动处理）
    #[bind(skip)]
    pub end_value: f32,
    /// 区间模式下当前拖拽的手柄：0=下界(value)，1=上界(end_value)
    #[bind(skip)]
    dragging_handle: usize,
    /// 手柄形状："rect"/"square"（矩形，默认）或 "circle"/"round"（圆形）
    pub handle_shape: String,
    /// 是否在轨道上按 step 绘制分段刻度
    pub show_marks: bool,
    /// 区间选中段（两柄之间）的独立颜色（未设置则回退 fill_color/color/默认蓝）
    pub range_color: Option<Color>,
    /// 背景色：增量重绘时用于擦除滑块区域与数值文字的旧像素。
    /// 未设置则回退主题 surface_color（浅色主题白、深色主题深），避免露出渲染器内建的近黑底色。
    pub background_color: Option<Color>,
    /// 默认图标路径（绘制在手柄上）
    #[bind(skip)]
    pub icon: Option<String>,
    /// 悬停时切换的图标路径（未设置则用默认图标）
    #[bind(skip)]
    pub hover_icon: Option<String>,
    /// 拖拽/按下时切换的图标路径（未设置则用默认图标）
    #[bind(skip)]
    pub active_icon: Option<String>,
    /// 解码后的图标缓存：[默认, 悬停, 激活]
    decoded_icons: [Option<DecodedIcon>; 3],
}

impl Slider {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            min_value: 0.0,
            max_value: 100.0,
            value: 50.0,
            step: 1.0,
            is_dragging: false,
            is_focused: false,
            orientation: LayoutDirection::Horizontal,
            show_value: true,
            is_pressed: false,
            is_hovered: false,
            color: None,
            track_color: None,
            fill_color: None,
            handle_color: None,
            handle_width: 0.0,
            handle_height: 0.0,
            track_thickness: 0.0,
            range: false,
            end_value: 100.0,
            dragging_handle: 0,
            handle_shape: "rect".to_string(),
            show_marks: false,
            range_color: None,
            background_color: None,
            icon: None,
            hover_icon: None,
            active_icon: None,
            decoded_icons: [None, None, None],
        }
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
        self.value = self.value.clamp(min, max);
        self.end_value = self.end_value.clamp(min, max);
        if self.end_value < self.value {
            self.end_value = self.value;
        }
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min_value, self.max_value);
        // 区间模式：下界不得越过上界
        if self.range && self.value > self.end_value {
            self.value = self.end_value;
        }
    }

    /// 设置区间上界值（夹取到 [value, max]）
    pub fn set_end_value(&mut self, value: f32) {
        self.end_value = value.clamp(self.min_value, self.max_value).max(self.value);
    }

    /// 开启/关闭区间（双柄）模式；开启时若上界尚未有效设定，默认拉到 max
    pub fn set_range_mode(&mut self, on: bool) {
        self.range = on;
        if on && self.end_value < self.value {
            self.end_value = self.max_value;
        }
    }

    pub fn set_step(&mut self, step: f32) {
        self.step = step;
    }

    pub fn set_orientation(&mut self, orientation: LayoutDirection) {
        self.orientation = orientation;
    }

    /// 设置默认图标并加载解码
    pub fn set_icon(&mut self, path: &str) {
        self.icon = Some(path.to_string());
        self.decoded_icons[0] = load_icon(path);
    }

    /// 设置悬停时切换的图标并加载解码
    pub fn set_hover_icon(&mut self, path: &str) {
        self.hover_icon = Some(path.to_string());
        self.decoded_icons[1] = load_icon(path);
    }

    /// 设置拖拽/按下时切换的图标并加载解码
    pub fn set_active_icon(&mut self, path: &str) {
        self.active_icon = Some(path.to_string());
        self.decoded_icons[2] = load_icon(path);
    }

    /// 根据当前交互状态获取应显示的图标（拖拽 > 悬停 > 默认）
    fn current_icon(&self) -> Option<&DecodedIcon> {
        if (self.is_dragging || self.is_pressed) && self.decoded_icons[2].is_some() {
            self.decoded_icons[2].as_ref()
        } else if self.is_hovered && self.decoded_icons[1].is_some() {
            self.decoded_icons[1].as_ref()
        } else {
            self.decoded_icons[0].as_ref()
        }
    }

    /// 计算手柄实际尺寸（考虑 handle-width/handle-height 自定义，0 表示自动）
    fn calc_handle_size(&self) -> (f32, f32) {
        match self.orientation {
            LayoutDirection::Horizontal => {
                let h = if self.handle_height > 0.0 { self.handle_height } else { (self.height * 0.5).max(8.0) };
                let w = if self.handle_width > 0.0 { self.handle_width } else { 10.0 };
                (w, h)
            }
            LayoutDirection::Vertical => {
                let w = if self.handle_width > 0.0 { self.handle_width } else { (self.width * 0.5).max(8.0) };
                let h = if self.handle_height > 0.0 { self.handle_height } else { 10.0 };
                (w, h)
            }
        }
    }

    /// 计算手柄矩形（手柄中心对齐轨道上的当前位置；圆形手柄附加圆角半径）
    fn calc_handle_rect(&self, handle_pos: f32) -> huiyu_gui_graphics::basic_shape::rectangle::Rectangle {
        let (handle_w, handle_h) = self.calc_handle_size();
        let circle = self.handle_is_circle();
        let radius = handle_w.min(handle_h) as i32 / 2;
        let (x, y) = match self.orientation {
            LayoutDirection::Horizontal => {
                let handle_y = self.y + (self.height - handle_h) / 2.0;
                ((handle_pos - handle_w / 2.0) as i32, handle_y as i32)
            }
            LayoutDirection::Vertical => {
                let handle_x = self.x + (self.width - handle_w) / 2.0;
                (handle_x as i32, (handle_pos - handle_h / 2.0) as i32)
            }
        };
        let (w, h) = (handle_w as i32, handle_h as i32);
        if circle {
            huiyu_gui_graphics::basic_shape::rectangle::Rectangle::new_with_radius(
                x, y, w, h, Radius::new_with_same(Unit::Px(radius)))
        } else {
            huiyu_gui_graphics::basic_shape::rectangle::Rectangle::new(x, y, w, h)
        }
    }

    /// 位置 (mx,my) 折算为目标值（按 step 对齐；不处理区间上下界关系）
    fn target_value_from_position(&self, mx: f32, my: f32) -> f32 {
        let percent = match self.orientation {
            LayoutDirection::Horizontal => {
                ((mx - self.x) / self.width).clamp(0.0, 1.0)
            }
            LayoutDirection::Vertical => {
                ((self.y + self.height - my) / self.height).clamp(0.0, 1.0)
            }
        };

        let raw_value = self.min_value + percent * (self.max_value - self.min_value);
        if self.step > 0.0 {
            (raw_value / self.step).round() * self.step
        } else {
            raw_value
        }
    }

    fn update_value_from_position(&mut self, mx: f32, my: f32) {
        let target = self.target_value_from_position(mx, my);
        if self.range && self.dragging_handle == 1 {
            self.set_end_value(target);
        } else {
            self.set_value(target);
        }
    }

    /// 区间模式下按下时选择距离更近的手柄作为拖拽目标（0=下界，1=上界）
    fn pick_nearest_handle(&mut self, mx: f32, my: f32) {
        let target = self.target_value_from_position(mx, my);
        let d_value = (target - self.value).abs();
        let d_end = (target - self.end_value).abs();
        self.dragging_handle = if d_end < d_value { 1 } else { 0 };
    }

    /// 值 → 手柄中心在主轴上的像素坐标
    fn value_to_pos(&self, v: f32) -> f32 {
        let percent = ((v - self.min_value) / (self.max_value - self.min_value)).clamp(0.0, 1.0);
        match self.orientation {
            LayoutDirection::Horizontal => self.x + self.width * percent,
            LayoutDirection::Vertical => self.y + self.height * (1.0 - percent),
        }
    }

    /// 事件载荷：单值模式为 `F32(value)`；区间模式为 `Array([value, end_value])`
    pub fn event_value(&self) -> Value {
        if self.range {
            Value::Array(vec![Value::F32(self.value), Value::F32(self.end_value)])
        } else {
            Value::F32(self.value)
        }
    }

    /// 拖拽前后变化比较键：单值比较 value；区间比较 (value, end_value)。
    /// 单值模式第二元素取固定哨兵（NEG_INFINITY 自等，避免 NAN != NAN 恒真导致空转动）
    pub fn drag_key(&self) -> (f32, f32) {
        if self.range { (self.value, self.end_value) } else { (self.value, f32::NEG_INFINITY) }
    }

    /// 手柄是否为圆形（circle/round 视为圆形，其余为矩形）
    fn handle_is_circle(&self) -> bool {
        matches!(self.handle_shape.trim().to_lowercase().as_str(), "circle" | "round")
    }

    fn is_point_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width &&
        my >= self.y && my <= self.y + self.height
    }
}

impl Clickable for Slider {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_point_inside(mx, my) {
            self.is_focused = true;
            self.is_dragging = true;
            self.is_pressed = true;
            if self.range {
                self.pick_nearest_handle(mx, my);
            }
            self.update_value_from_position(mx, my);
            return true;
        }
        self.is_focused = false;
        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

impl Hoverable for Slider {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_value_from_position(mx, my);
        }
        self.is_hovered = self.is_point_inside(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Slider {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::image_data::ImageData;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color_style::ColorStyle;

        // 滑轨厚度（0 表示默认 3px）
        let thickness = if self.track_thickness > 0.0 { self.track_thickness } else { 3.0 };
        // 手柄实际尺寸（自定义或自动）
        let (handle_w, handle_h) = self.calc_handle_size();

        // 先用背景色填充 Slider 区域及手柄溢出区域，清除旧内容（避免增量渲染时残影）
        // 手柄中心对齐滑块位置，轨道两端各溢出手柄半宽；手柄高于控件时上下也会溢出
        let overflow_x = handle_w / 2.0 + 2.0;
        let overflow_y = ((handle_h - self.height) / 2.0).max(0.0) + 2.0;
        let bg_x = (self.x - overflow_x).max(0.0) as i32;
        let bg_y = (self.y - overflow_y).max(0.0) as i32;
        let bg_w = (self.width + overflow_x * 2.0) as i32;
        let bg_h = (self.height + overflow_y * 2.0) as i32;
        // 擦除色优先取组件自身 background-color，未设置时回退主题 surface_color；不再硬编码
        // 渲染器内建近黑色 rgb(30,30,35)——那会在浅色主题下把滑块擦成一块突兀的深色方块。
        let (surface_color, on_surface_color) = {
            let theme = crate::theme::get_theme();
            (theme.surface_color, theme.on_surface_color)
        };
        let bg_color = self.background_color.unwrap_or(surface_color);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(bg_x, bg_y, bg_w, bg_h), bg_draw_attr)));

        // 滑轨（未填充部分）
        let track_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                Rectangle::new(self.x as i32, (self.y + self.height/2.0 - thickness/2.0) as i32, self.width as i32, thickness as i32)
            }
            LayoutDirection::Vertical => {
                Rectangle::new((self.x + self.width/2.0 - thickness/2.0) as i32, self.y as i32, thickness as i32, self.height as i32)
            }
        };

        let track_color = self.track_color.unwrap_or(Color::rgb(60, 60, 65));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, draw_attr)));

        // 分段刻度（show-marks）：按 step 在轨道上绘制刻度线，绘于填充与手柄之下作为背景
        if self.show_marks && self.step > 0.0 && (self.max_value - self.min_value) / self.step <= 40.0 {
            let tick_color = Color::rgb(120, 120, 130);
            let tick_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tick_color)));
            let mut v = self.min_value;
            while v <= self.max_value + 1e-6 {
                let p = self.value_to_pos(v);
                let tick = match self.orientation {
                    LayoutDirection::Horizontal => Rectangle::new(
                        (p - 1.0) as i32,
                        (self.y + self.height / 2.0 - (thickness / 2.0 + 3.0)) as i32,
                        2, (thickness + 6.0) as i32),
                    LayoutDirection::Vertical => Rectangle::new(
                        (self.x + self.width / 2.0 - (thickness / 2.0 + 3.0)) as i32,
                        (p - 1.0) as i32,
                        (thickness + 6.0) as i32, 2),
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(tick, tick_attr.clone())));
                v += self.step;
            }
        }

        // 已填充段：
        //  - 单值：轨道起点到 value 手柄之间
        //  - 区间：两手柄之间（range-color 优先，其次 fill-color/color，最后默认蓝）
        let start_pos = if self.range {
            self.value_to_pos(self.value)
        } else {
            match self.orientation {
                LayoutDirection::Horizontal => self.x,
                LayoutDirection::Vertical => self.y + self.height,
            }
        };
        let end_pos = self.value_to_pos(if self.range { self.end_value } else { self.value });
        let (f_lo, f_hi) = if start_pos <= end_pos { (start_pos, end_pos) } else { (end_pos, start_pos) };

        let filled_color = if self.range {
            self.range_color.or(self.fill_color)
                .or_else(|| self.color.as_ref().and_then(|c| Color::parse(c).ok()))
                .unwrap_or(Color::rgb(100, 150, 250))
        } else {
            self.fill_color
                .or_else(|| self.color.as_ref().and_then(|c| Color::parse(c).ok()))
                .unwrap_or(Color::rgb(100, 150, 250))
        };
        let filled_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(filled_color)));
        let filled_len = (f_hi - f_lo).max(0.0) as i32;
        let filled_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                Rectangle::new(f_lo as i32, (self.y + self.height / 2.0 - thickness / 2.0) as i32, filled_len, thickness as i32)
            }
            LayoutDirection::Vertical => {
                Rectangle::new((self.x + self.width / 2.0 - thickness / 2.0) as i32, f_lo as i32, thickness as i32, filled_len)
            }
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(filled_rect, filled_draw_attr)));

        // 手柄（自定义颜色优先，否则按交互状态取默认色）；区间模式绘制两个手柄
        let handle_color = self.handle_color.unwrap_or_else(|| {
            if self.is_focused || self.is_dragging {
                Color::rgb(150, 200, 255)
            } else if self.is_hovered {
                Color::rgb(120, 120, 130)
            } else {
                Color::rgb(100, 100, 110)
            }
        });
        let handle_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(handle_color)));
        let border_color = Color::rgb(120, 120, 130);
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let is_circle = self.handle_is_circle();
        let mut handle_positions = vec![self.value_to_pos(self.value)];
        if self.range {
            handle_positions.push(self.value_to_pos(self.end_value));
        }

        for pos in handle_positions {
            let handle_rect = self.calc_handle_rect(pos);
            let (hx, hy, hw, hh) = (handle_rect.x, handle_rect.y, handle_rect.width, handle_rect.height);
            render.draw_shape(Shape::Rectangle(ShapeAttr(handle_rect, handle_draw_attr.clone())));

            // 矩形手柄四边描边；圆形手柄跳过描边（外观更干净）
            if !is_circle {
                let bw = 1;
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(hx, hy, hw, bw), border_draw_attr.clone())));
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(hx, hy + hh - bw, hw, bw), border_draw_attr.clone())));
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(hx, hy, bw, hh), border_draw_attr.clone())));
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(hx + hw - bw, hy, bw, hh), border_draw_attr.clone())));
            }

            // 手柄图标（等比缩放居中绘制在手柄内，按状态切换：拖拽 > 悬停 > 默认）
            if let Some(icon) = self.current_icon() {
                let scale = (hw as f32 / icon.width as f32).min(hh as f32 / icon.height as f32);
                let dw = icon.width as f32 * scale;
                let dh = icon.height as f32 * scale;
                let dx = hx as f32 + (hw as f32 - dw) / 2.0;
                let dy = hy as f32 + (hh as f32 - dh) / 2.0;
                let img_data = ImageData::new(icon.data.clone(), icon.width, icon.height, dx, dy, dw, dh);
                render.draw_shape(Shape::Image(img_data));
            }
        }

        if self.show_value {
            let value_text = if self.range {
                format!("{:.0},{:.0}", self.value, self.end_value)
            } else {
                format!("{:.0}", self.value)
            };
            let text_x = self.x + self.width + 6.0;
            // 数值文本垂直居中：Text y 为顶边，按 (h - font_size)/2 计算
            let font_size = 14.0; // 与 Text::new 默认字体 (Font::default size=14) 一致
            let text_y = self.y + (self.height - font_size) / 2.0;

            // 数值在控件宽度之外，需单独清除旧字；但只清文字实际所在的一条窄带（上下各留 2px），
            // 不再画与滑块等高的整块背景盒——那会在浅色主题下形成深色方块，且 3 位数值变宽时会
            // 贴/叠到相邻滑块，表现为「值超过 100 后布局错乱」。擦除色与主背景盒同源。
            let text_w = (value_text.chars().count() as f32 * font_size * 0.65 + 8.0).max(30.0) as i32;
            let band_pad = 2.0;
            let text_bg = Rectangle::new(
                text_x as i32,
                (text_y - band_pad).max(0.0) as i32,
                text_w,
                (font_size + band_pad * 2.0) as i32,
            );
            let text_bg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(text_bg, text_bg_draw_attr)));

            // 数值文字色随主题前景色（浅色主题深字、深色主题浅字），不再固定近白而在新底色上不可读。
            let text_color = on_surface_color;
            let text = Text::new(text_x as i32, text_y as i32, value_text);
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
    }
}

impl Widget for Slider {
    fn render(&self, render: &mut dyn Render) {
        Slider::render(self, render);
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            // value 需按 min/max 夹取（宏只做裸赋值不夹取）。
            "value" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.value = v.clamp(self.min_value, self.max_value);
                }
                return;
            }
            // end-value 为区间上界，需夹取到 [value, max]，同 value 走手动处理。
            "end-value" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_end_value(v);
                }
                return;
            }
            // range 开启/关闭区间模式：走 setter，保证上界初值联动（与静态路径同口径）。
            "range" => {
                let on = matches!(value.trim().to_lowercase().as_str(), "true" | "1" | "yes" | "on");
                self.set_range_mode(on);
                return;
            }
            // color 作为填充色的低优先级后备（fill-color 优先），需附带副作用。
            "color" => {
                self.color = Some(value.to_string());
                if self.fill_color.is_none() {
                    if let Ok(c) = Color::parse(value) {
                        self.fill_color = Some(c);
                    }
                }
                return;
            }
            // icon 系列走方法型 setter（需解码），不走字段宏。
            "icon" => { self.set_icon(value); return; }
            "hover-icon" => { self.set_hover_icon(value); return; }
            "active-icon" => { self.set_active_icon(value); return; }
            // orientation 是 LayoutDirection 枚举，派生宏不支持枚举类型（会跳过），
            // 故在动态绑定/数据驱动路径（set_attr）手动解析，与 create_widget 静态字面量
            // 路径保持同一口径，满足「双路径铁律」——否则 `orientation: vertical` 仅静态生效、
            // 无法 `orientation: {{var}}` 绑定或运行时切换，滑块恒为水平。
            "orientation" | "direction" => {
                match value.trim().to_lowercase().as_str() {
                    "vertical" | "v" => self.set_orientation(LayoutDirection::Vertical),
                    _ => self.set_orientation(LayoutDirection::Horizontal),
                }
                return;
            }
            _ => {}
        }
        // 其余可解析字段（min/max/track-color/fill-color/handle-color/handle-* 等）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl crate::component::widget::widget_trait::Clickable for Slider {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    /// orientation 经派生宏被跳过（枚举类型不解析），须由 set_attr 动态绑定路径手动解析；
    /// 本测试锁定「双路径铁律」：`set_attr("orientation", ...)` 能真的切换方向，
    /// 而非恒为水平（仅 create_widget 静态字面量路径生效）。
    #[test]
    fn set_attr_orientation_binds_vertical_and_horizontal() {
        let mut s = Slider::new(0.0, 0.0, 40.0, 160.0);
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "默认应为水平");

        s.set_attr("orientation", "vertical");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "vertical 应切到竖直");

        s.set_attr("orientation", "V");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "大写 V 别名亦应识别为竖直");

        s.set_attr("orientation", "horizontal");
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "horizontal 应切回水平");

        // direction 作为别名同样走同一分支；非法值兜底为水平。
        s.set_attr("direction", "vertical");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "direction 别名应生效");
        s.set_attr("orientation", "diagonal");
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "未知值应兜底为水平");
    }

    /// 区间模式：开启后事件载荷为 Array([下界, 上界])，且上界初值拉到 max
    #[test]
    fn range_mode_event_value_is_array_of_bounds() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("range", "true");
        assert!(s.range, "range=true 应进入区间模式");
        assert_eq!(s.end_value, s.max_value, "开启区间时上界应默认拉到 max");

        match s.event_value() {
            Value::Array(v) => {
                assert_eq!(v.len(), 2, "区间事件载荷应含两个值");
                assert_eq!(v[0].as_f32(), Some(s.value));
                assert_eq!(v[1].as_f32(), Some(s.end_value));
            }
            _ => panic!("区间模式事件载荷应为 Array"),
        }
    }

    /// 单值模式事件载荷仍是标量 F32（不回归）
    #[test]
    fn single_mode_event_value_is_scalar() {
        let s = Slider::new(0.0, 0.0, 200.0, 20.0);
        assert!(!s.range);
        match s.event_value() {
            Value::F32(v) => assert_eq!(v, s.value),
            _ => panic!("单值模式事件载荷应为 F32"),
        }
    }

    /// end-value 需夹取到 [value, max]，且不得越过下界
    #[test]
    fn set_attr_end_value_clamps_between_value_and_max() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("min", "0");
        s.set_attr("max", "100");
        s.set_attr("value", "40");
        s.set_attr("range", "true");
        s.set_attr("end-value", "999");
        assert_eq!(s.end_value, 100.0, "上界超过 max 应夹到 max");
        s.set_attr("end-value", "10");
        assert_eq!(s.end_value, 40.0, "上界低于下界应回夹到 value");
    }

    /// handle-shape / show-marks / range-color 走派生宏绑定（kebab-case）
    #[test]
    fn style_attrs_are_bindable() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("handle-shape", "circle");
        assert!(s.handle_is_circle(), "circle 应识别为圆形手柄");
        s.set_attr("handle-shape", "rect");
        assert!(!s.handle_is_circle(), "rect 应为矩形手柄");

        s.set_attr("show-marks", "true");
        assert!(s.show_marks, "show-marks 布尔应绑定生效");

        s.set_attr("range-color", "#ff0000");
        assert_eq!(s.range_color, Some(Color::rgb(255, 0, 0)), "range-color 应解析为红色");
    }

    /// 区间模式拖拽比较键：仅下界或上界变化都应视为改变，且单值模式不因子哨兵恒变
    #[test]
    fn drag_key_detects_bound_change_only() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        let before = s.drag_key();
        s.set_value(s.value);
        assert_eq!(s.drag_key(), before, "单值模式重复设同值不应判定为变化");

        s.set_attr("range", "true");
        s.set_end_value(70.0);
        let before_r = s.drag_key();
        s.set_end_value(80.0);
        assert_ne!(s.drag_key(), before_r, "区间上界变化应判定为变化");
    }
}
