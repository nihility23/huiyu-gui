//! 滑块控件模块
//! 提供滑块/滑动条组件，支持水平/垂直方向、步进值调整、数值显示、
//! 手柄图标切换（正常/悬停/拖拽）以及滑轨样式自定义

use super::common::LayoutDirection;
use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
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

/// 从文件加载图标（先尝试直接路径，再尝试可执行文件所在目录，与 Image 组件一致）
fn load_icon(path: &str) -> Option<DecodedIcon> {
    let result = image::open(path).or_else(|_| {
        let abs_path = std::path::Path::new(path);
        if !abs_path.is_absolute() {
            if let Ok(exe_dir) = std::env::current_exe() {
                if let Some(parent) = exe_dir.parent() {
                    let full_path = parent.join(path);
                    image::open(&full_path)
                } else {
                    Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "no parent dir")))
                }
            } else {
                Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "no exe dir")))
            }
        } else {
            Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "not found")))
        }
    });
    match result {
        Ok(img) => {
            let rgba = img.to_rgba8();
            tracing::debug!("Loaded slider icon '{}': {}x{} pixels", path, rgba.width(), rgba.height());
            Some(DecodedIcon {
                data: Arc::new(rgba.as_raw().clone()),
                width: rgba.width(),
                height: rgba.height(),
            })
        }
        Err(e) => {
            tracing::warn!("Failed to load slider icon '{}': {}", path, e);
            None
        }
    }
}

/// 滑块控件结构体
/// 用于在指定范围内选择数值的交互式滑块组件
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
    pub min_value: f32,
    /// 最大值
    pub max_value: f32,
    /// 当前值
    pub value: f32,
    /// 步进值（每次调整的最小增量）
    pub step: f32,
    /// 是否正在拖拽滑块手柄
    pub is_dragging: bool,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 滑块方向（水平或垂直）
    pub orientation: LayoutDirection,
    /// 是否显示当前数值
    pub show_value: bool,
    /// 是否处于按下状态
    pub is_pressed: bool,
    /// 鼠标是否悬停在控件上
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
    /// 默认图标路径（绘制在手柄上）
    pub icon: Option<String>,
    /// 悬停时切换的图标路径（未设置则用默认图标）
    pub hover_icon: Option<String>,
    /// 拖拽/按下时切换的图标路径（未设置则用默认图标）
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
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min_value, self.max_value);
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

    /// 计算手柄矩形（手柄中心对齐轨道上的当前位置）
    fn calc_handle_rect(&self, handle_pos: f32) -> huiyu_gui_graphics::basic_shape::rectangle::Rectangle {
        let (handle_w, handle_h) = self.calc_handle_size();
        match self.orientation {
            LayoutDirection::Horizontal => {
                let handle_y = self.y + (self.height - handle_h) / 2.0;
                huiyu_gui_graphics::basic_shape::rectangle::Rectangle::new(
                    (handle_pos - handle_w / 2.0) as i32, handle_y as i32, handle_w as i32, handle_h as i32)
            }
            LayoutDirection::Vertical => {
                let handle_x = self.x + (self.width - handle_w) / 2.0;
                huiyu_gui_graphics::basic_shape::rectangle::Rectangle::new(
                    handle_x as i32, (handle_pos - handle_h / 2.0) as i32, handle_w as i32, handle_h as i32)
            }
        }
    }

    fn update_value_from_position(&mut self, mx: f32, my: f32) {
        let percent = match self.orientation {
            LayoutDirection::Horizontal => {
                ((mx - self.x) / self.width).clamp(0.0, 1.0)
            }
            LayoutDirection::Vertical => {
                ((self.y + self.height - my) / self.height).clamp(0.0, 1.0)
            }
        };

        let raw_value = self.min_value + percent * (self.max_value - self.min_value);
        let stepped_value = (raw_value / self.step).round() * self.step;
        self.set_value(stepped_value);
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
        let bg_color = Color::rgba(30, 30, 35, 255);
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

        // 已填充部分（fill-color 优先，其次解析 color 属性，最后默认蓝色）
        let percent = (self.value - self.min_value) / (self.max_value - self.min_value);
        let filled_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                Rectangle::new(self.x as i32, (self.y + self.height/2.0 - thickness/2.0) as i32, (self.width * percent) as i32, thickness as i32)
            }
            LayoutDirection::Vertical => {
                let filled_height = self.height * percent;
                Rectangle::new((self.x + self.width/2.0 - thickness/2.0) as i32, (self.y + self.height - filled_height) as i32, thickness as i32, filled_height as i32)
            }
        };

        let filled_color = self.fill_color
            .or_else(|| self.color.as_ref().and_then(|c| Color::parse(c).ok()))
            .unwrap_or(Color::rgb(100, 150, 250));
        let filled_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(filled_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(filled_rect, filled_draw_attr)));

        // 手柄（自定义颜色优先，否则按交互状态取默认色）
        let handle_pos = match self.orientation {
            LayoutDirection::Horizontal => self.x + self.width * percent,
            LayoutDirection::Vertical => self.y + self.height * (1.0 - percent),
        };

        let handle_rect = self.calc_handle_rect(handle_pos);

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

        let (hx, hy, hw, hh) = (handle_rect.x, handle_rect.y, handle_rect.width, handle_rect.height);
        render.draw_shape(Shape::Rectangle(ShapeAttr(handle_rect, handle_draw_attr)));

        let border_width = 1;
        let border_color = Color::rgb(120, 120, 130);
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let h_top = Rectangle::new(hx, hy, hw, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_top, border_draw_attr.clone())));
        let h_bottom = Rectangle::new(hx, hy + hh - border_width, hw, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_bottom, border_draw_attr.clone())));
        let h_left = Rectangle::new(hx, hy, border_width, hh);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_left, border_draw_attr.clone())));
        let h_right = Rectangle::new(hx + hw - border_width, hy, border_width, hh);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_right, border_draw_attr)));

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

        if self.show_value {
            let value_text = format!("{:.0}", self.value);
            let text_x = match self.orientation {
                LayoutDirection::Horizontal => self.x + self.width + 6.0,
                LayoutDirection::Vertical => self.x + self.width + 6.0,
            };
            // 数值文本垂直居中：Text y 为顶边，按 (h - font_size)/2 计算
            //（原实现 y + height/2 + 4 把文本顶到滑轨下方，视觉上贴底不居中）
            let font_size = 14.0; // 与 Text::new 默认字体 (Font::default size=14) 一致
            let text_y = self.y + (self.height - font_size) / 2.0;

            // 清除文本区域旧内容（文本在控件区域之外，需要单独清除）
            // 背景盒与左侧主背景矩形取相同的纵向范围（含手柄溢出），避免两框上下错位
            let text_bg = Rectangle::new(text_x as i32, bg_y, 30, bg_h);
            let text_bg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(30, 30, 35, 255))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(text_bg, text_bg_draw_attr)));

            let text_color = Color::rgb(220, 220, 220);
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
            "value" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.value = v.clamp(self.min_value, self.max_value);
                }
            }
            "min" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.min_value = v;
                }
            }
            "max" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.max_value = v;
                }
            }
            "color" => {
                self.color = Some(value.to_string());
                // color 作为填充色的低优先级后备（fill-color 优先）
                if self.fill_color.is_none() {
                    if let Ok(c) = Color::parse(value) {
                        self.fill_color = Some(c);
                    }
                }
            }
            "track-color" => {
                if let Ok(c) = Color::parse(value) {
                    self.track_color = Some(c);
                }
            }
            "fill-color" => {
                if let Ok(c) = Color::parse(value) {
                    self.fill_color = Some(c);
                }
            }
            "handle-color" => {
                if let Ok(c) = Color::parse(value) {
                    self.handle_color = Some(c);
                }
            }
            "handle-width" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.handle_width = v;
                }
            }
            "handle-height" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.handle_height = v;
                }
            }
            "track-thickness" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.track_thickness = v;
                }
            }
            "icon" => self.set_icon(value),
            "hover-icon" => self.set_hover_icon(value),
            "active-icon" => self.set_active_icon(value),
            _ => {}
        }
    }
}

impl crate::component::widget::widget_trait::Clickable for Slider {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
