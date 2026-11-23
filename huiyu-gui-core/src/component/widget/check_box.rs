use huiyu_gui_graphics::basic_shape::text::Text;

fn parse_border_color(color: &str) -> huiyu_gui_ui::style::color::Color {
    use huiyu_gui_ui::style::color::Color;
    
    let color = color.trim();
    if color.starts_with('#') {
        let hex = color.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                Color::rgb(r, g, b)
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
                let _a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
                Color::rgb(r, g, b)
            }
            _ => Color::rgb(100, 100, 110),
        }
    } else {
        match color.to_lowercase().as_str() {
            "red" => Color::rgb(255, 0, 0),
            "green" => Color::rgb(0, 255, 0),
            "blue" => Color::rgb(0, 0, 255),
            "white" => Color::rgb(255, 255, 255),
            "black" => Color::rgb(0, 0, 0),
            "gray" => Color::rgb(128, 128, 128),
            _ => Color::rgb(100, 100, 110),
        }
    }
}

/// 复选框尺寸枚举
/// 定义复选框支持的三种预设尺寸
#[derive(Debug, Clone, PartialEq)]
pub enum CheckBoxSize {
    /// 中等尺寸（默认）
    Medium,
    /// 小尺寸
    Small,
    /// 超小尺寸
    Mini,
}

impl Default for CheckBoxSize {
    fn default() -> Self {
        Self::Medium
    }
}

impl CheckBoxSize {
    pub fn box_size(&self) -> f32 {
        match self {
            Self::Medium => 20.0,
            Self::Small => 16.0,
            Self::Mini => 12.0,
        }
    }

    pub fn border_width(&self) -> f32 {
        match self {
            Self::Medium => 1.0,
            Self::Small => 1.0,
            Self::Mini => 0.8,
        }
    }
    
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "small" => Self::Small,
            "mini" => Self::Mini,
            _ => Self::Medium,
        }
    }
}

#[derive(huiyu_gui_macros::BindableWidget)]
pub struct CheckBox {
    #[bind(skip)]
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[bind("text")]
    pub label: String,
    pub checked: bool,
    #[bind(skip)]
    pub is_focused: bool,
    #[bind(skip)]
    pub is_hovered: bool,
    #[bind(skip)]
    pub is_pressed: bool,
    pub font_size: f32,
    pub font_family: String,
    pub font_weight: String,
    pub size: CheckBoxSize,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub border_radius: f32,
    /// 文本颜色（可选，支持颜色字符串解析）
    pub color: Option<String>,
    /// 是否禁用（禁用时不可交互、外观变暗）
    /// 特殊：切为禁用时需连带清除 focus/hover/pressed 态，故不参与字段宏，由 set_attr 手动处理。
    #[bind(skip)]
    pub is_disabled: bool,
    /// 无显式背景色时的继承底色来源（构建期注入，见 [`crate::component::widget::label::BgSource`]）。
    /// 本组件只画小方框与文字、不铺整块背景，而增量重绘不会替控件清底，故重绘前需按
    /// 此色覆盖自身矩形，擦掉上一帧字形（否则文字逐帧叠印，表现为越点越粗）。
    #[bind(skip)]
    pub inherited_bg: Option<crate::component::widget::label::BgSource>,
}

impl CheckBox {
    pub fn new(x: f32, y: f32, label: &str) -> Self {
        Self {
            id: 0,
            x, y,
            width: 14.0,
            height: 14.0,
            label: label.to_string(),
            checked: false,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            font_size: 13.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            color: None,
            is_disabled: false,
            inherited_bg: None,
        }
    }

    pub fn with_size(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            id: 0,
            x, y,
            width, height,
            label: label.to_string(),
            checked: false,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            font_size: 13.0,
            font_family: "微软雅黑".to_string(),
            font_weight: "normal".to_string(),
            size: CheckBoxSize::Medium,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            color: None,
            is_disabled: false,
            inherited_bg: None,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    /// 设置构建期注入的继承底色来源（仅供 render 铺底使用）。
    pub fn set_inherited_bg(&mut self, src: Option<crate::component::widget::label::BgSource>) {
        self.inherited_bg = src;
    }

    /// 重绘前铺底用的颜色：继承纯色祖先 > 主题背景 / 主题面兜底。
    ///
    /// 增量重绘复用上一帧像素、不替控件清底（ScrollView 局部重绘的约定是「子组件自身在
    /// 其边界内完整重绘（含背景）」）。本组件只画小方框与文字，一旦不清底，本帧字形就会
    /// 叠在上一帧字形上：抗锯齿边缘逐次加深，看起来正是「勾选后字变粗、取消勾选也不回退」。
    fn erase_bg_color(&self) -> huiyu_gui_ui::style::color::Color {
        use crate::component::widget::label::BgSource;
        let theme = crate::theme::get_theme();
        match self.inherited_bg {
            Some(BgSource::Explicit(c)) => c,
            Some(BgSource::ThemeBackground) => theme.background_color,
            // 浮层宿主（Dialog/Drawer/FloatLayout）播种的面板底色：擦除色必须跟宿主本体那笔填充同源，
            // 否则弹窗里的 CheckBox 会拿 `surface_color`（白）去擦灰底（advice §54）。
            Some(BgSource::ThemeDialogBg) => theme.dialog_bg_color,
            Some(BgSource::ThemeSurface) | None => theme.surface_color,
        }
    }

    /// 字重解析：文字外观只由 `font-weight` 决定，与 `checked` 完全无关。
    fn resolved_weight(&self) -> huiyu_gui_ui::style::font::FontWeight {
        use huiyu_gui_ui::style::font::FontWeight;
        match self.font_weight.trim().to_lowercase().as_str() {
            "bold" => FontWeight::Bold,
            "thin" => FontWeight::Thin,
            "light" => FontWeight::Light,
            "medium" => FontWeight::Medium,
            _ => FontWeight::Normal,
        }
    }

    #[allow(dead_code)]
    fn contains_point(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height
    }
}

impl crate::component::widget::widget_trait::Widget for CheckBox {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::line::Line;
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        let theme = crate::theme::get_theme();
        // 文字外观只由 font-* / color 属性决定，与 checked 无关（勾选不换字重、不换字色）。
        let weight = self.resolved_weight();

        let bg_color = if self.is_disabled {
            theme.checkbox_bg_disabled
        } else if self.checked {
            theme.primary_color
        } else if self.is_hovered {
            theme.checkbox_hover_bg
        } else {
            theme.checkbox_unchecked_bg
        };

        let box_size = self.size.box_size();
        let default_border_width = self.size.border_width();
        let actual_border_width = self.border_width.unwrap_or(default_border_width);
        let box_x = self.x;
        let box_y = self.y + (self.height - box_size) / 2.0;
        let radius = self.border_radius.min(box_size / 2.0);

        // 先用父级底色覆盖自身可见区域，擦掉上一帧留下的字形与方框：
        // 增量重绘复用上一帧像素、不替控件清底，而本组件为规避"浅色主题下暗色方块"
        // 早已去掉了整块填充，于是每次重绘都把文字再叠一层——勾选/取消勾选（含 hover）
        // 后字越点越粗、颜色越点越深且不可逆。底色取构建期注入的继承纯色祖先，
        // 与父容器同色，擦除无缝、不产生可见色块（渐变/图片背景与 Label 同口径，
        // 退化为主题 surface 兜底）。
        {
            let erase = self.erase_bg_color();
            // 文字可能探出 width（调用方未按文字宽度设宽），铺底也要覆盖到字形右缘，
            // 否则文字变长/变短后尾部会残留。测量用的字体族与字重须与下面实际绘制一致。
            let text_w = if self.label.is_empty() {
                0.0
            } else {
                render.get_text_width_font(
                    &self.label,
                    self.font_size,
                    &self.font_family,
                    matches!(weight, huiyu_gui_ui::style::font::FontWeight::Bold),
                    false,
                )
            };
            let cover_w = self.width.max(box_size + 6.0 + text_w + 2.0);
            let cover_rect = Rectangle::new(
                self.x as i32, self.y as i32,
                cover_w as i32, self.height as i32,
            );
            let cover_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(erase)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(cover_rect, cover_attr)));
        }

        // 边框颜色：禁用时用禁用边框色，选中时与填充色一致，hover 时用主题色，否则用普通边框色
        let border_color = if self.is_disabled {
            theme.checkbox_border_disabled
        } else if self.checked {
            theme.primary_color
        } else if self.is_hovered {
            theme.checkbox_border_hover
        } else {
            theme.checkbox_border_normal
        };

        if actual_border_width > 0.0 {
            // 统一使用外层+内层矩形方案，避免整数截断和 stroke 毛边问题
            if radius > 0.0 {
                // 有圆角：外层圆角矩形（边框色）+ 内层圆角矩形（背景色）
                let outer_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let outer_rect = Rectangle::new_with_radius(
                    box_x as i32, box_y as i32,
                    box_size as i32, box_size as i32,
                    outer_radius,
                );
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_bw = actual_border_width;
                let inner_x = box_x + inner_bw;
                let inner_y = box_y + inner_bw;
                let inner_size = box_size - 2.0 * inner_bw;
                if inner_size > 0.0 {
                    let inner_radius_val = (radius - inner_bw).max(0.0);
                    let inner_radius = Radius::new_with_same(Unit::Px(inner_radius_val as i32));
                    let inner_rect = Rectangle::new_with_radius(
                        inner_x as i32, inner_y as i32,
                        inner_size as i32, inner_size as i32,
                        inner_radius,
                    );
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            } else {
                // 无圆角：外层矩形（边框色）+ 内层矩形（背景色）
                let outer_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
                let outer_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(outer_rect, outer_draw_attr)));

                let inner_x = box_x + actual_border_width;
                let inner_y = box_y + actual_border_width;
                let inner_size = box_size - 2.0 * actual_border_width;
                if inner_size > 0.0 {
                    let inner_rect = Rectangle::new(inner_x as i32, inner_y as i32, inner_size as i32, inner_size as i32);
                    let inner_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(inner_rect, inner_draw_attr)));
                }
            }
        } else {
            // 无边框：直接填充背景
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rounded_rect = Rectangle::new_with_radius(
                    box_x as i32, box_y as i32,
                    box_size as i32, box_size as i32,
                    rounded_radius,
                );
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rounded_rect, draw_attr)));
            } else {
                let box_rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect, draw_attr)));
            }
        }

        if self.checked {
            use huiyu_gui_graphics::attr::StrokeAttr;
            

            let check_color = if self.is_disabled {
                theme.checkbox_text_disabled
            } else {
                theme.checkbox_check_mark_color
            };
            let line_width = box_size * 0.08;

            let padding = box_size * 0.22;
            let check_height = box_size * 0.5;
            let check_width = box_size * 0.25;

            let short_line_start_x = box_x + padding;
            let short_line_start_y = box_y + box_size * 0.55;
            let short_line_end_x = short_line_start_x + check_width;
            let short_line_end_y = short_line_start_y + check_height * 0.4;

            let long_line_end_x = box_x + box_size - padding;
            let long_line_end_y = box_y + padding;

            let short_line = Line {
                p1: Point::new(short_line_start_x as i32, short_line_start_y as i32),
                p2: Point::new(short_line_end_x as i32, short_line_end_y as i32),
                width: line_width,
                color: check_color,
            };
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(line_width as u32).color_style(ColorStyle::Color(check_color)));
            render.draw_shape(Shape::Line(ShapeAttr(short_line, line_draw_attr.clone())));

            let long_line = Line {
                p1: Point::new(short_line_end_x as i32, short_line_end_y as i32),
                p2: Point::new(long_line_end_x as i32, long_line_end_y as i32),
                width: line_width,
                color: check_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(long_line, line_draw_attr)));
        }

        if !self.label.is_empty() {
            use huiyu_gui_ui::style::font::Font;

            let text_x = self.x + box_size + 6.0;
            let font_size = self.font_size;
            let box_center_y = box_y + box_size / 2.0;
            let text_y = box_center_y - font_size / 2.0;
            let text_color = if self.is_disabled {
                theme.checkbox_text_disabled
            } else if let Some(ref c) = self.color {
                parse_border_color(c)
            } else {
                theme.checkbox_text_color
            };

            let font = Font {
                family: self.font_family.clone(),
                size: font_size,
                weight,
                ..Default::default()
            };

            let text = Text::new(text_x as i32, text_y as i32, self.label.clone())
                .with_font(font);
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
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
    
    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // disabled 需附带副作用：切为禁用时清除 focus/hover/pressed，不走字段宏。
        if attr_name == "disabled" {
            let was_disabled = self.is_disabled;
            self.is_disabled = crate::ui::attr_parse::parse_bool(value);
            if self.is_disabled && !was_disabled {
                self.is_focused = false;
                self.is_hovered = false;
                self.is_pressed = false;
            }
            return;
        }
        // 其余可解析字段（text/color/font-size/checked 等）交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl crate::component::widget::widget_trait::Clickable for CheckBox {
    fn on_click(&mut self) {
        self.toggle();
    }
    
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
    }
}

pub struct CheckBoxGroup {
    pub check_boxes: Vec<CheckBox>,
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl CheckBoxGroup {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            check_boxes: Vec::new(),
            x, y,
            spacing: 30.0,
        }
    }

    pub fn add_check_box(&mut self, label: &str) -> usize {
        let index = self.check_boxes.len();
        let cb_y = self.y + index as f32 * self.spacing;
        self.check_boxes.push(CheckBox::new(self.x, cb_y, label));
        index
    }

    pub fn get_checked(&self) -> Vec<bool> {
        self.check_boxes.iter().map(|cb| cb.checked).collect()
    }

    pub fn get_checked_indices(&self) -> Vec<usize> {
        self.check_boxes.iter()
            .enumerate()
            .filter(|(_, cb)| cb.checked)
            .map(|(i, _)| i)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::label::BgSource;
    use crate::component::widget::widget_trait::Widget;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::font::FontWeight;

    fn sample() -> CheckBox {
        CheckBox::with_size(10.0, 20.0, 120.0, 32.0, "选项 A")
    }

    /// 勾选 / 取消勾选只切 checked：文字样式与颜色字段原样保留（外观与勾选态无关）。
    #[test]
    fn toggle_keeps_text_style_untouched() {
        let mut cb = sample();
        cb.font_size = 15.0;
        cb.font_family = "SimSun".to_string();
        cb.font_weight = "medium".to_string();
        cb.color = Some("#1f2329".to_string());

        cb.toggle();
        assert!(cb.checked);
        assert_eq!(cb.font_size, 15.0);
        assert_eq!(cb.font_family, "SimSun");
        assert_eq!(cb.font_weight, "medium");
        assert_eq!(cb.color.as_deref(), Some("#1f2329"));

        cb.toggle();
        assert!(!cb.checked);
        assert_eq!(cb.font_size, 15.0);
        assert_eq!(cb.font_weight, "medium");
        assert_eq!(cb.color.as_deref(), Some("#1f2329"));
    }

    /// 文本样式属性运行期可配（绑定重放走 set_attr），且不触碰勾选态。
    #[test]
    fn set_attr_binds_text_style() {
        let mut cb = sample();
        cb.set_attr("font-weight", "bold");
        cb.set_attr("font-size", "18px");
        cb.set_attr("font-family", "SimSun");
        cb.set_attr("color", "#f56c6c");

        assert_eq!(cb.font_weight, "bold");
        assert_eq!(cb.font_size, 18.0);
        assert_eq!(cb.font_family, "SimSun");
        assert_eq!(cb.color.as_deref(), Some("#f56c6c"));
        assert!(!cb.checked, "改样式不应影响勾选态");
    }

    /// 字重只由 font-weight 决定：勾选 / 取消勾选都不改变它。
    #[test]
    fn resolved_weight_ignores_checked() {
        let mut cb = sample();
        assert_eq!(cb.resolved_weight(), FontWeight::Normal);
        cb.set_attr("font-weight", "bold");
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);
        cb.toggle();
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);
        cb.toggle();
        assert_eq!(cb.resolved_weight(), FontWeight::Bold);

        // 未声明 font-weight 时勾选也不会被改成加粗
        let mut plain = sample();
        plain.toggle();
        assert_eq!(plain.resolved_weight(), FontWeight::Normal);
    }

    /// 铺底色随继承来源变化：未注入时用主题 surface，注入纯色祖先时用该色。
    #[test]
    fn erase_bg_color_follows_inherited_source() {
        let mut cb = sample();
        assert_eq!(cb.erase_bg_color(), crate::theme::get_theme().surface_color);

        cb.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(1, 2, 3))));
        assert_eq!(cb.erase_bg_color(), Color::rgb(1, 2, 3));

        cb.set_inherited_bg(Some(BgSource::ThemeBackground));
        assert_eq!(cb.erase_bg_color(), crate::theme::get_theme().background_color);
    }
}
