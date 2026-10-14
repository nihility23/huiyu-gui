//! 表单容器控件模块
//! 仿 Element UI Form/FormItem：FormItem 负责渲染标签（含必填星号）与校验错误提示，
//! 并按 label-width / label-position 与布局引擎协作把字段子控件排到内容区；
//! 校验规则（required/min/max/长度/类型/正则/自定义消息）由 FormRule 承载。

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 单个字段的校验规则集合（对应 Element 的 rules 展开后的单条规则）
#[derive(Debug, Clone, Default)]
pub struct FormRule {
    /// 数值最小值（type=number 时按数值比较，否则按长度）
    pub min: Option<f64>,
    /// 数值最大值
    pub max: Option<f64>,
    /// 最小长度（按字符数）
    pub min_length: Option<usize>,
    /// 最大长度（按字符数）
    pub max_length: Option<usize>,
    /// 正则表达式（pattern）
    pub pattern: Option<String>,
    /// 类型校验：number / email / url / phone / date
    pub vtype: Option<String>,
    /// 自定义错误消息
    pub message: Option<String>,
}

/// 常见类型的内置正则
const EMAIL_RE: &str = r"^[\w.+\-]+@[\w\-]+\.[\w.\-]+$";
const URL_RE: &str = r"^(https?|ftp)://[^\s/$.?#].[^\s]*$";
const PHONE_RE: &str = r"^1[3-9]\d{9}$";
const NUMBER_RE: &str = r"^-?\d+(\.\d+)?$";

/// label 位置枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelPosition {
    Left,
    Right,
    Top,
}

impl LabelPosition {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "left" => LabelPosition::Left,
            "top" => LabelPosition::Top,
            _ => LabelPosition::Right,
        }
    }
}

/// 表单项控件：渲染标签 + 必填星号 + 错误提示，并承载该字段的校验规则
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct FormItem {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 标签文本
    pub label: String,
    /// 标签区宽度
    pub label_width: f32,
    /// 标签位置
    pub label_position: LabelPosition,
    /// 字段绑定名（用于 resetFields/validate 语义，可空）
    pub prop: String,
    /// 是否必填
    #[bind(skip)]
    pub required: bool,
    /// 是否显示错误消息
    pub show_message: bool,
    /// 是否隐藏必填星号
    pub hide_required_asterisk: bool,
    /// 校验规则
    pub rules: FormRule,
    /// 当前错误消息（None 表示通过或未校验）
    #[bind(skip)]
    pub error: Option<String>,
    /// 字体大小
    pub font_size: f32,
}

impl FormItem {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            label: String::new(),
            label_width: 80.0,
            label_position: LabelPosition::Right,
            prop: String::new(),
            required: false,
            show_message: true,
            hide_required_asterisk: false,
            rules: FormRule::default(),
            error: None,
            font_size: 14.0,
        }
    }

    /// 依据规则校验给定字段值，返回错误消息（None 表示通过）
    pub fn validate(&self, value: &str) -> Option<String> {
        let empty = value.trim().is_empty();
        let r = &self.rules;

        // 必填
        if self.required && empty {
            return Some(r.message.clone()
                .unwrap_or_else(|| if self.label.is_empty() { "请填写该字段".to_string() } else { format!("请填写{}", self.label) }));
        }
        // 非必填且为空：跳过其余规则
        if empty {
            return None;
        }

        let chars: Vec<char> = value.chars().collect();

        // 类型校验
        if let Some(vt) = r.vtype.as_deref() {
            let (ok, default_msg) = match vt {
                "number" => (regex_match(NUMBER_RE, value), "请输入合法的数字"),
                "email" => (regex_match(EMAIL_RE, value), "请输入合法的邮箱"),
                "url" => (regex_match(URL_RE, value), "请输入合法的链接"),
                "phone" => (regex_match(PHONE_RE, value), "请输入合法的手机号"),
                "date" => (value.len() == 10 && value.chars().nth(4) == Some('-') && value.chars().nth(7) == Some('-'), "请输入合法的日期(YYYY-MM-DD)"),
                _ => (true, ""),
            };
            if !ok {
                return Some(r.message.clone().unwrap_or_else(|| default_msg.to_string()));
            }
        }

        // 正则
        if let Some(pat) = r.pattern.as_deref() {
            if !regex_match(pat, value) {
                return Some(r.message.clone().unwrap_or_else(|| "格式不正确".to_string()));
            }
        }

        // min/max：数值类型（或值可解析为数字）按数值比较，否则按长度
        if r.min.is_some() || r.max.is_some() {
            let is_num = r.vtype.as_deref() == Some("number") || value.trim().parse::<f64>().is_ok();
            if is_num {
                if let Ok(n) = value.trim().parse::<f64>() {
                    if let Some(mn) = r.min {
                        if n < mn {
                            return Some(r.message.clone().unwrap_or_else(|| format!("不能小于 {}", mn)));
                        }
                    }
                    if let Some(mx) = r.max {
                        if n > mx {
                            return Some(r.message.clone().unwrap_or_else(|| format!("不能大于 {}", mx)));
                        }
                    }
                }
            } else {
                let len = chars.len();
                if let Some(mn) = r.min.map(|v| v as usize) {
                    if len < mn {
                        return Some(r.message.clone().unwrap_or_else(|| format!("长度不能少于 {} 个字符", mn)));
                    }
                }
                if let Some(mx) = r.max.map(|v| v as usize) {
                    if len > mx {
                        return Some(r.message.clone().unwrap_or_else(|| format!("长度不能超过 {} 个字符", mx)));
                    }
                }
            }
        }

        // 长度
        if let Some(ml) = r.min_length {
            if chars.len() < ml {
                return Some(r.message.clone().unwrap_or_else(|| format!("长度不能少于 {} 个字符", ml)));
            }
        }
        if let Some(ml) = r.max_length {
            if chars.len() > ml {
                return Some(r.message.clone().unwrap_or_else(|| format!("长度不能超过 {} 个字符", ml)));
            }
        }

        None
    }

    /// 清除错误提示
    pub fn clear_error(&mut self) {
        self.error = None;
    }

    /// 错误文字基线 y（位于字段下方）
    fn error_y(&self) -> f32 {
        let error_h = 20.0;
        (self.y + self.height - error_h + 2.0).max(self.y)
    }

    /// 字段内容区左边缘 x（供错误提示对齐）
    fn content_x(&self) -> f32 {
        match self.label_position {
            LabelPosition::Top => self.x,
            _ => self.x + self.label_width,
        }
    }
}

/// 使用正则判断是否匹配；正则非法时保守返回 true（不误报错误）
fn regex_match(pattern: &str, value: &str) -> bool {
    match regex::Regex::new(pattern) {
        Ok(re) => re.is_match(value),
        Err(_) => true,
    }
}

impl FormItem {
    pub fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let error_h = 20.0;
        // 标签相对字段区垂直居中（字段区高度 ≈ height - error_h）
        let field_band_h = (self.height - error_h).max(self.font_size);
        let label_mid_y = self.y + (field_band_h - self.font_size) / 2.0;

        if !self.label.is_empty() {
            let full_label = if self.required && !self.hide_required_asterisk {
                format!("* {}", self.label)
            } else {
                self.label.clone()
            };

            let (lx, color) = match self.label_position {
                LabelPosition::Top => (self.x, theme.label_text_color),
                LabelPosition::Left => (self.x, theme.label_text_color),
                LabelPosition::Right => {
                    let w = render.get_text_width(&full_label, self.font_size);
                    let lx = self.x + self.label_width - w - 12.0;
                    (lx.max(self.x), theme.label_text_color)
                }
            };

            // 必填星号用红色：先画标签正文（去星号），再单独画星号
            if self.required && !self.hide_required_asterisk {
                let star = Text::new(lx as i32, label_mid_y as i32, "*".to_string())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let star_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(245, 108, 108))));
                render.draw_shape(Shape::Text(ShapeAttr(star, star_attr)));

                let body = Text::new((lx + render.get_text_width("* ", self.font_size)) as i32, label_mid_y as i32, self.label.clone())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let body_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Text(ShapeAttr(body, body_attr)));
            } else {
                let body = Text::new(lx as i32, label_mid_y as i32, self.label.clone())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                let body_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Text(ShapeAttr(body, body_attr)));
            }
        }

        // 错误提示（红字），位于字段下方、内容区左对齐
        if self.show_message {
            if let Some(msg) = &self.error {
                let err_font = 12.0;
                let err_text = Text::new(self.content_x() as i32, self.error_y() as i32, msg.clone())
                    .with_font(Font::new(theme.font_family.clone(), err_font));
                let err_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(245, 108, 108))));
                render.draw_shape(Shape::Text(ShapeAttr(err_text, err_attr)));
            }
        }
    }
}

impl Widget for FormItem {
    fn render(&self, render: &mut dyn Render) {
        FormItem::render(self, render);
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
        // 枚举/含空串与回退语义的字段手动处理，保留原有行为
        match attr_name {
            "label-position" => {
                self.label_position = LabelPosition::from_str(value);
                return;
            }
            "required" => {
                self.required = value.parse::<bool>().unwrap_or(!value.is_empty());
                return;
            }
            "error" => {
                self.error = if value.is_empty() { None } else { Some(value.to_string()) };
                return;
            }
            _ => {}
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}
