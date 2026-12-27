//! 按钮控件模块
//! 提供可交互的按钮UI组件，支持多种状态（正常、悬停、按下、禁用）和自定义样式。
//!
//! 增强能力：
//! - **仅图标无文本**：`icon` 属性指向图标资源；当 `text` 为空时按钮居中绘制图标，
//!   `text` 非空时图标与文字作为整体居中并排。图标在构建期解码缓存，避免逐帧解码。
//! - **渐变背景 / 边框**：`background-color`、`border-color` 接受 CSS 风格的
//!   `linear-gradient(...)` 字符串（在 `.ui` 中必须整体加双引号，因词法器把 `,`/`;`
//!   视为分隔符且不识别括号）。字符串统一经共享的 `crate::ui::gradient_util::resolve_paint`
//!   解析为 `ColorStyle`，渐变由 tiny-skia 后端按图形包围盒**原生绘制**（填充与描边均支持，
//!   圆角与方角皆无需逐像素位图）。hover / clicked 态同样支持渐变。
//! - **语义类型**：`type`（`default`/`primary`/`success`/`info`/`warning`/`danger`）配合
//!   `plain`（朴素浅色）/ `round`（胶囊圆角）/ `circle`（圆形）对齐 Element UI 按钮体系；
//!   未指定 `type` 时完全沿用主题配色（对既有 .ui 零回归）。

use std::sync::Arc;

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, Clickable, ClickCallback, parse_color};

/// 按钮语义类型，对应 Element UI 的 `type` 属性。
///
/// - 空串 → [`ButtonType::None`]：**不做任何推导**，配色/圆角完全沿用历史逻辑（既有 .ui 零回归）；
/// - `"default"`：Element 默认按钮（白底 / `#dcdfe6` 描边 / `#606266` 文字，悬停转浅蓝）；
/// - 其余五色与 Element 主题色一致，可与 `plain` / `round` / `circle` 组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    /// 未指定（空串或无法识别的取值）
    None,
    /// 默认（白底灰边）
    Default,
    /// 主要（蓝）
    Primary,
    /// 成功（绿）
    Success,
    /// 信息（灰）
    Info,
    /// 警告（橙）
    Warning,
    /// 危险（红）
    Danger,
}

/// `type` 配色所需的状态。只影响由 `type` 推导出的兜底色：
/// 显式 `background-color` / `color` / `border-color` 与 `:hover`/`:clicked`/`:pressed`/`:active`
/// 伪类色仍始终优先。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BtnTypeState {
    /// 常规态
    Normal,
    /// 悬停态
    Hover,
    /// 按下 / 选中态
    Active,
    /// 禁用态
    Disabled,
}

/// 某状态下的三色（背景 / 边框 / 文字）。
#[derive(Debug, Clone, Copy)]
struct TypeColors {
    bg: Color,
    border: Color,
    text: Color,
}

/// 按钮尺寸规格，对齐 Element UI 的 `size` 属性。
///
/// - [`ButtonSize::None`]：未指定，使用 DSL 显式 height/font-size 或历史默认值（零回归）；
/// - [`ButtonSize::Small`]：32px 高 / 12px 字号 / 14px 图标 / 2px 圆角；
/// - [`ButtonSize::Middle`]：40px 高 / 14px 字号 / 16px 图标 / 4px 圆角（默认）；
/// - [`ButtonSize::Large`]：48px 高 / 16px 字号 / 18px 图标 / 4px 圆角。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    /// 未指定（空串或无法识别的取值）
    None,
    /// 小按钮
    Small,
    /// 中按钮（默认）
    Middle,
    /// 大按钮
    Large,
}

impl ButtonSize {
    /// 从 DSL 字符串解析尺寸：空串或未知取值一律回落 [`ButtonSize::None`]。
    pub fn from_dsl(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "small" => ButtonSize::Small,
            "middle" | "medium" | "default" => ButtonSize::Middle,
            "large" => ButtonSize::Large,
            _ => ButtonSize::None,
        }
    }

    /// 是否未指定尺寸（此时不覆盖任何显式属性）。
    pub fn is_none(&self) -> bool {
        matches!(self, ButtonSize::None)
    }

    /// 该尺寸对应的（height, font_size, icon_size, border_radius）。
    fn specs(&self) -> (f32, f32, f32, f32) {
        match self {
            ButtonSize::Small  => (32.0, 12.0, 14.0, 2.0),
            ButtonSize::Middle => (40.0, 14.0, 16.0, 4.0),
            ButtonSize::Large  => (48.0, 16.0, 18.0, 4.0),
            ButtonSize::None   => (0.0, 0.0, 0.0, 0.0),
        }
    }
}

impl ButtonType {
    /// 从 DSL 字符串解析类型：空串或未知取值一律回落 [`ButtonType::None`]（保持历史外观）。
    pub fn from_dsl(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" => ButtonType::Default,
            "primary" => ButtonType::Primary,
            "success" => ButtonType::Success,
            "info" => ButtonType::Info,
            "warning" => ButtonType::Warning,
            "danger" => ButtonType::Danger,
            _ => ButtonType::None,
        }
    }

    /// 是否未指定类型（此时所有 type 推导整体失效）。
    pub fn is_none(&self) -> bool {
        matches!(self, ButtonType::None)
    }

    /// 固定默认主色（#409EFF）下的三色便捷包装，仅用于单测断言；[`ButtonType::None`] 返回 `None`。
    /// 生产绘制统一走 [`Self::colors_with_primary`] 以跟随当前主题。
    #[cfg(test)]
    fn colors(&self, plain: bool, state: BtnTypeState) -> Option<TypeColors> {
        self.colors_with_primary(plain, state, Color::rgb(64, 158, 255))
    }

    /// 该类型在某状态下的三色；`primary` / `default` 的主色从当前主题取
    /// （M34 换肤）：`type: "primary"` 按钮的常态/悬停/按下/plain 配色随主题联动，
    /// 业务无需为每套皮肤重写 `:hover` / `:pressed` 伪类。
    fn colors_with_primary(&self, plain: bool, state: BtnTypeState, primary: Color) -> Option<TypeColors> {
        let base = match self {
            ButtonType::None => return None,
            // 默认按钮没有语义主色：走 Element 的白底 / 灰边 / 悬停浅蓝体系。
            ButtonType::Default => {
                return Some(match state {
                    BtnTypeState::Normal => TypeColors {
                        bg: Color::rgb(255, 255, 255),
                        border: Color::rgb(220, 223, 230), // #dcdfe6
                        text: Color::rgb(96, 98, 102),     // #606266
                    },
                    BtnTypeState::Hover => TypeColors {
                        bg: Color::rgb(236, 245, 255),     // #ecf5ff
                        border: Color::rgb(198, 226, 255), // #c6e2ff
                        text: primary,
                    },
                    BtnTypeState::Active => TypeColors {
                        bg: Color::rgb(236, 245, 255),
                        border: primary,
                        text: primary,
                    },
                    BtnTypeState::Disabled => TypeColors {
                        bg: Color::rgb(255, 255, 255),
                        border: Color::rgb(235, 238, 245), // #ebeef5
                        text: Color::rgb(192, 196, 204),   // #c0c4cc
                    },
                });
            }
            ButtonType::Primary => primary, // 默认 #409EFF；随主题 primary_color 换肤
            ButtonType::Success => Color::rgb(103, 194, 58), // #67C23A
            ButtonType::Info => Color::rgb(144, 147, 153),   // #909399
            ButtonType::Warning => Color::rgb(230, 162, 60), // #E6A23C
            ButtonType::Danger => Color::rgb(245, 108, 108), // #F56C6C
        };

        // plain 常规态：Element light-9 极浅底 + light-5 边框 + 主色文字；
        // 悬停 / 按下反转为实心（白字），与 Element 一致。
        let plain_bg = match self {
            ButtonType::Primary => lighten(&base, 0.902), // 默认 #ecf5ff；随主题主色联动
            ButtonType::Success => Color::rgb(240, 249, 235), // #f0f9eb
            ButtonType::Info => Color::rgb(244, 244, 245),    // #f4f4f5
            ButtonType::Warning => Color::rgb(253, 246, 236), // #fdf6ec
            ButtonType::Danger => Color::rgb(254, 240, 240),  // #fef0f0
            _ => Color::rgb(255, 255, 255),
        };
        let white = Color::rgb(255, 255, 255);
        let solid = TypeColors { bg: base, border: base, text: white };
        Some(match state {
            BtnTypeState::Normal => {
                if plain {
                    TypeColors { bg: plain_bg, border: lighten(&base, 0.6), text: base }
                } else {
                    solid
                }
            }
            // plain 悬停即实心主色；实心按钮悬停向白提亮 20%（Element light-3）。
            BtnTypeState::Hover => {
                if plain {
                    solid
                } else {
                    let c = lighten(&base, 0.2);
                    TypeColors { bg: c, border: c, text: white }
                }
            }
            // 按下 / 选中：向黑加深 10%（Element active 色）。
            BtnTypeState::Active => {
                let c = darken(&base, 0.1);
                TypeColors { bg: c, border: c, text: white }
            }
            // 禁用：实心向白淡化 50%（Element light-5 + 白字）；plain 保持极浅底，
            // 边框再淡一级（light-8 观感）、文字取淡化后的主色，与实心禁用态可区分。
            BtnTypeState::Disabled => {
                let faded = lighten(&base, 0.5);
                if plain {
                    TypeColors { bg: plain_bg, border: lighten(&base, 0.8), text: faded }
                } else {
                    TypeColors { bg: faded, border: faded, text: white }
                }
            }
        })
    }
}

/// 将颜色按比例向白色提亮，ratio 取值 0.0~1.0
fn lighten(color: &Color, ratio: f32) -> Color {
    let mix = |c: u8| -> u8 {
        let v = c as f32 + (255.0 - c as f32) * ratio;
        v.clamp(0.0, 255.0) as u8
    };
    Color::rgb(mix(color.red), mix(color.green), mix(color.blue))
}

/// 将颜色按比例向黑色压暗，ratio 取值 0.0~1.0
fn darken(color: &Color, ratio: f32) -> Color {
    let mix = |c: u8| -> u8 { (c as f32 * (1.0 - ratio)).clamp(0.0, 255.0) as u8 };
    Color::rgb(mix(color.red), mix(color.green), mix(color.blue))
}

/// 无显式颜色字符串时取 type 推导色，否则回退主题色。
fn color_or(t: Option<TypeColors>, pick: fn(&TypeColors) -> Color, fallback: Color) -> ColorStyle {
    ColorStyle::Color(match t {
        Some(c) => pick(&c),
        None => fallback,
    })
}

/// 显式颜色字符串（纯色/渐变）优先，其次 type 推导色，最后主题色。
fn paint_or(
    explicit: Option<&String>,
    t: Option<TypeColors>,
    pick: fn(&TypeColors) -> Color,
    fallback: Color,
) -> ColorStyle {
    match explicit {
        Some(_) => crate::ui::gradient_util::resolve_paint(explicit, fallback),
        None => color_or(t, pick, fallback),
    }
}

/// 本帧底色是否「一个像素都不写」：`ColorStyle::None`，或 alpha=0 的纯色（`transparent` 即此）。
///
/// 增量帧不替控件清底，「不画」就等于把上一帧的像素原样留在自己矩形里。
/// 半透明底色（0 < alpha < 255）不算：它确实在参与合成，叠上继承底色会改变观感。
fn paints_nothing(style: &ColorStyle) -> bool {
    match style {
        ColorStyle::None => true,
        ColorStyle::Color(c) => c.alpha == 0,
        ColorStyle::Gradient(_) => false,
    }
}

/// 按钮控件结构体
/// 一个可交互的按钮UI元素，支持点击事件处理和多种视觉状态
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Button {
    /// DSL 字符串标识（`id: "xxx"`）：由 `create_widget` 从 `id:` 属性经
    /// `Widget::set_dsl_id` 统一回填，供 `global_api::with_widget_by_id::<Button, _>`
    /// 按字符串 id 命令式命中（与 Tree/List/Canvas 的同名字段同构）。
    /// `#[bind(skip)]`：id 不是可绑定属性，不参与 `{{}}` 绑定重放。
    #[bind(skip)]
    pub id: String,
    /// 按钮的x坐标位置
    pub x: f32,
    /// 按钮的y坐标位置
    pub y: f32,
    /// 按钮的宽度
    pub width: f32,
    /// 按钮的高度
    pub height: f32,
    /// 按钮上显示的文本标签（为空时进入"仅图标"模式）
    #[bind("text")]
    pub label: String,
    /// 文本字体大小
    pub font_size: f32,
    /// 鼠标是否悬停在按钮上
    #[bind(skip)]
    pub is_hovered: bool,
    /// 按钮是否处于按下状态
    #[bind(skip)]
    pub is_pressed: bool,
    /// 按钮是否处于点击锁定（选中）状态：点击后保持高亮，再次点击取消
    #[bind(skip)]
    pub is_clicked: bool,
    /// 按钮是否被禁用（禁用时不可交互）
    #[bind(skip)]
    pub is_disabled: bool,
    /// 按钮是否处于【选中/激活】态（`:active`）：由框架常驻导航层经 `active-group` 单选管理，
    /// 非模型字段、不参与数据绑定。高亮优先级压在 `:hover` 之上（悬停不覆盖当前项高亮）。
    #[bind(skip)]
    pub is_active: bool,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 语义类型（DSL `type`）：`""` / `"default"` / `"primary"` / `"success"` / `"info"` /
    /// `"warning"` / `"danger"`。空串表示不启用类型配色（完全沿用主题，零回归）；
    /// `type` 是 Rust 关键字，故字段名取 `btn_type`。
    #[bind("type")]
    pub btn_type: String,
    /// 朴素（浅色）风格（DSL `plain`）：配合 `type` 使用，常规态为浅色底 + 主色文字，悬停反转为实心。
    #[bind("plain")]
    pub is_plain: bool,
    /// 圆角胶囊（DSL `round`）：圆角取短边一半，忽略 `border-radius`。
    #[bind("round")]
    pub is_round: bool,
    /// 圆形（DSL `circle`）：同 `round`，配合等宽高等尺寸即为正圆，常用于仅图标按钮。
    #[bind("circle")]
    pub is_circle: bool,
    /// 按钮尺寸（DSL `size`）：`""` / `"small"` / `"middle"` / `"large"`。
    /// 空串表示不启用尺寸预设（完全沿用历史默认值，零回归）；
    /// 指定后统一设置 height / font-size / icon 尺寸 / border-radius，
    /// 但 DSL 显式给出的 height / font-size / icon-width / icon-height / border-radius 仍优先覆盖。
    #[bind("size")]
    pub btn_size: String,
    /// 悬停状态的背景颜色（可选）
    #[bind("hover-bg-color")]
    pub hover_bg_color: Option<String>,
    /// 悬停状态的边框颜色（可选）
    #[bind("hover-border-color")]
    pub hover_border_color: Option<String>,
    /// 悬停状态的文本颜色（可选）
    #[bind("hover-text-color")]
    pub hover_text_color: Option<String>,
    /// 点击锁定态（clicked）的背景颜色（可选）
    #[bind("clicked-bg-color")]
    pub clicked_bg_color: Option<String>,
    /// 点击锁定态（clicked）的边框颜色（可选）
    #[bind("clicked-border-color")]
    pub clicked_border_color: Option<String>,
    /// 点击锁定态（clicked）的文本颜色（可选）
    #[bind("clicked-text-color")]
    pub clicked_text_color: Option<String>,
    /// 按下态（pressed）的背景颜色（可选）
    #[bind("pressed-bg-color")]
    pub pressed_bg_color: Option<String>,
    /// 按下态（pressed）的边框颜色（可选）
    #[bind("pressed-border-color")]
    pub pressed_border_color: Option<String>,
    /// 按下态（pressed）的文本颜色（可选）
    #[bind("pressed-text-color")]
    pub pressed_text_color: Option<String>,
    /// 选中态（active）的背景颜色（可选，纯色或渐变字符串）
    #[bind("active-bg-color")]
    pub active_bg_color: Option<String>,
    /// 选中态（active）的边框颜色（可选）
    #[bind("active-border-color")]
    pub active_border_color: Option<String>,
    /// 选中态（active）的文本颜色（可选）
    #[bind("active-text-color")]
    pub active_text_color: Option<String>,
    /// 选中态（active）左侧竖条指示器颜色（可选；`active_bar_width>0` 时生效）
    pub active_bar_color: Option<String>,
    /// 选中态（active）左侧竖条宽度（逻辑像素，0=不画竖条）
    pub active_bar_width: f32,
    /// 互斥选组名（`active-group`）：同组内点击自动单选；None=不参与选组。
    /// 供 `WidgetRegistry` 建组索引与 `set_active_by_key` 可编程设置。
    pub active_group: Option<String>,
    /// 选组内的取值（`active-value`）：`set_active_by_key(group, key)` 按此匹配本按钮。
    pub active_value: Option<String>,
    /// 文本颜色（可选，支持颜色字符串解析）
    #[bind("color")]
    pub text_color: Option<String>,
    /// 背景颜色（可选，纯色或 `linear-gradient(...)` 渐变字符串）
    #[bind("background-color")]
    pub bg_color: Option<String>,
    /// 本件祖先链上的「可继承纯色底色」来源（构建期由 `apply_inherited_bg` 注入，见
    /// [`crate::component::widget::label::BgSource`]）。仅在本帧状态底色解析为「不画」（
    /// `transparent` / 未写）时用作清底色，擦掉上一帧选中底。
    /// 与 [`CheckBox`](crate::component::widget::check_box::CheckBox) / [`Label`](crate::component::widget::label::Label) 同一口径。
    #[bind(skip)]
    pub inherited_bg: Option<crate::component::widget::label::BgSource>,
    /// 图标资源路径（可选，支持"仅有图标、无文本"的按钮）
    /// 走方法型 setter `set_icon`（需解码位图），不参与字段宏绑定。
    #[bind(skip)]
    pub icon: Option<String>,
    /// 图标绘制宽度（逻辑像素，目标尺寸，与源图缩放无关）
    pub icon_width: f32,
    /// 图标绘制高度（逻辑像素）
    pub icon_height: f32,
    /// 内容水平对齐：`"left"` / `"center"`（默认）/ `"right"`，控制「图标+文字」整体在按钮内的水平摆放。
    /// 空串按 `center` 处理，保持历史行为（对未显式指定 `h-align` 的既有按钮零回归）。
    pub h_align: String,
    /// 内容垂直对齐：`"top"` / `"center"`（默认）/ `"bottom"`，控制「图标+文字」整体在按钮内的垂直摆放。
    /// 空串按 `center` 处理：图标/文字仍各自相对按钮高度垂直居中（与历史行为逐像素等价、零回归）。
    pub v_align: String,
    /// 文本省略号方向：`start`/`middle`/`end`；空串=不启用统一省略，宽度不足时沿用
    /// 既有「尾部 `...` 安全截断」（零回归）。启用后走 `text_overflow::wrap_and_elide`（与 Label 同口径）。
    pub elide: String,
    /// 最大显示行数：按钮为单行文本，此字段与其余文本件统一存在；`>0` 时按 `wrap_and_elide` 截断。
    pub max_lines: usize,
    /// 内容左内边距（逻辑像素）：`h-align: "left"` 时作为图标起始 x 相对按钮左缘的留白；
    /// `center` 时作为左侧最小留白参与居中偏移（与 `padding-right` 一起决定可用宽度）。
    pub padding_left: f32,
    /// 内容右内边距（逻辑像素）：`h-align: "right"` 贴右时的留白；`center` 时与 `padding-left` 对称收窄可用宽。
    pub padding_right: f32,
    /// 内容上内边距（逻辑像素）：`v-align: "top"` 时作为内容顶部相对按钮上缘的留白；`center` 时参与垂直可用高。
    pub padding_top: f32,
    /// 内容下内边距（逻辑像素）：`v-align: "bottom"` 贴底时的留白；`center` 时与 `padding-top` 对称收窄可用高。
    pub padding_bottom: f32,
    /// 已解码的图标 RGBA 位图（构建期加载缓存，避免逐帧解码）
    icon_data: Option<Arc<Vec<u8>>>,
    /// 图标源图宽（像素）
    #[bind(skip)]
    icon_img_w: u32,
    /// 图标源图高（像素）
    #[bind(skip)]
    icon_img_h: u32,
    /// 点击事件回调函数（私有）
    click_callback: Option<ClickCallback>,
}

/// 按钮核心功能的实现
impl Button {
    /// 创建一个新的按钮实例
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            label: label.to_string(),
            font_size: 14.0,
            is_hovered: false,
            is_pressed: false,
            is_clicked: false,
            is_disabled: false,
            is_active: false,
            border_width: None,
            border_color: None,
            border_radius: 4.0,
            btn_type: String::new(),
            is_plain: false,
            is_round: false,
            is_circle: false,
            btn_size: String::new(),
            hover_bg_color: None,
            hover_border_color: None,
            hover_text_color: None,
            clicked_bg_color: None,
            clicked_border_color: None,
            clicked_text_color: None,
            pressed_bg_color: None,
            pressed_border_color: None,
            pressed_text_color: None,
            active_bg_color: None,
            active_border_color: None,
            active_text_color: None,
            active_bar_color: None,
            active_bar_width: 0.0,
            active_group: None,
            active_value: None,
            text_color: None,
            bg_color: None,
            inherited_bg: None,
            icon: None,
            icon_width: 18.0,
            icon_height: 18.0,
            h_align: String::new(),
            v_align: String::new(),
            elide: String::new(),
            max_lines: 0,
            padding_left: 0.0,
            padding_right: 0.0,
            padding_top: 0.0,
            padding_bottom: 0.0,
            icon_data: None,
            icon_img_w: 0,
            icon_img_h: 0,
            click_callback: None,
        }
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
    }

    /// 根据 `size` 预设统一设置 height / font-size / icon 尺寸 / border-radius。
    /// 仅在 `btn_size` 非空时生效；[`ButtonSize::None`] 不做任何改动（零回归）。
    /// 调用方（工厂臂）在 apply_size 之后再用显式属性覆盖，保证显式值优先。
    pub fn apply_size(&mut self) {
        let s = ButtonSize::from_dsl(&self.btn_size);
        if s.is_none() {
            return;
        }
        let (h, fs, icon, br) = s.specs();
        self.height = h;
        self.font_size = fs;
        self.icon_width = icon;
        self.icon_height = icon;
        self.border_radius = br;
    }

    /// 设置图标源路径并解码缓存到位图字段。加载失败时清空位图（不绘制图标）。
    pub fn set_icon(&mut self, path: &str) {
        self.icon = Some(path.to_string());
        if let Some(d) = crate::common::asset_image::load_rgba(path) {
            self.icon_img_w = d.width;
            self.icon_img_h = d.height;
            self.icon_data = Some(d.data);
        } else {
            tracing::warn!("Button 图标加载失败: {}", path);
            self.icon_data = None;
            self.icon_img_w = 0;
            self.icon_img_h = 0;
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    /// 翻转点击锁定（选中）态：点击一次进入 `:clicked` 高亮，再次点击退出。
    /// 仅当 `.ui` 为按钮配置了 `:clicked` 样式时才会产生视觉变化。
    pub fn toggle_clicked(&mut self) {
        if !self.is_disabled {
            self.is_clicked = !self.is_clicked;
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    /// 设置构建期注入的继承底色来源（仅供工厂调用，见 `apply_inherited_bg``）。
    pub fn set_inherited_bg(&mut self, src: Option<crate::component::widget::label::BgSource>) {
        self.inherited_bg = src;
    }

    /// 增量重绘前的清底色：仅取「确信的祖先纯色」。
    ///
    /// 增量帧只重画脏件自身、不清底（`Render::save_background` 那套快照仅服务 Overlay），
    /// 于是常态 `background-color: transparent` 的按钮取消选中后，上一帧的选中底色擦不掉——
    /// 表现为「两个标签同时高亮」（状态对、像素陈旧）。与 [`Label`](crate::component::widget::label::Label)
    /// / [`CheckBox`](crate::component::widget::check_box::CheckBox) 同样用构建期沿父链算出的继承底色同色擦除。
    ///
    /// `ThemeSurface` 是「祖先链被渐变/图片打断」的标记位（见 `node_solid_bg`）：此处铺纯色
    /// 会在图片/渐变上挖一块实底，比残留更糟，故选择「不擦」（保持旧行为）。
    fn erase_backdrop(&self) -> Option<Color> {
        use crate::component::widget::label::BgSource;
        match self.inherited_bg {
            // 全透明祖先在本函数之外就该被当「无继承源」（`node_solid_bg` 对 alpha=0 返回 None），
            // 此处再挡一道：即使被直接注入 rgba(0,0,0,0) 也不铺。
            Some(BgSource::Explicit(c)) => (c.alpha > 0).then_some(c),
            Some(BgSource::ThemeBackground) => Some(crate::theme::get_theme().background_color),
            // 浮层宿主（Dialog/Drawer/FloatLayout）播种的面板底色：那是实打实的纯色铺在按钮背面，
            // 与 `ThemeBackground` 同档可用（不同于渐变断链的 `ThemeSurface`）。
            Some(BgSource::ThemeDialogBg) => Some(crate::theme::get_theme().dialog_bg_color),
            Some(BgSource::ThemeSurface) | None => None,
        }
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }

    /// 实际绘制圆角：`round` / `circle` 取短边一半（胶囊/正圆），
    /// 其余按 `border-radius` 且不超过短边一半（与历史公式一致）。
    fn effective_radius(&self) -> f32 {
        let short = self.width.min(self.height);
        if self.is_round || self.is_circle {
            short / 2.0
        } else {
            self.border_radius.min(short / 2.0)
        }
    }
}

impl Button {
    pub fn render(&self, render: &mut dyn Render) {
        use huiyu_gui_graphics::attr::StrokeAttr;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        // 行内带 view/window 归属。以前只有块头
        // `Rendering tree for view N` 带 id，两个不同视图里坐标相同的按钮拼在一起
        // 看就像「重叠」，对自动化点击是真实误点风险。`render_scope_tag()` 在宏实参位，
        // 本 callsite 未启用时不求值、不分配。
        tracing::debug!("Button::render called: {} x={}, y={}, w={}, h={}, label='{}', icon={:?}",
                       crate::ui::widget_factory::render_scope_tag(),
                       self.x, self.y, self.width, self.height, self.label, self.icon);

        let theme = crate::theme::get_theme();

        // ===== 语义类型（type / plain / round / circle）=====
        // 未指定 type 时 `btn_type` 为 None，下列推导全部失效，配色/圆角逐像素沿用历史逻辑。
        let btn_type = ButtonType::from_dsl(&self.btn_type);
        let with_type = !btn_type.is_none();
        let t_normal = btn_type.colors_with_primary(self.is_plain, BtnTypeState::Normal, theme.primary_color);
        let t_hover = btn_type.colors_with_primary(self.is_plain, BtnTypeState::Hover, theme.primary_color);
        let t_active = btn_type.colors_with_primary(self.is_plain, BtnTypeState::Active, theme.primary_color);
        let t_disabled = btn_type.colors_with_primary(self.is_plain, BtnTypeState::Disabled, theme.primary_color);

        // 背景 ColorStyle：按状态优先级选择「自定义字符串或主题兜底」，字符串可为纯色或渐变；
        // 统一经共享的 resolve_paint 解析，渐变由渲染后端按矩形包围盒原生绘制（无需位图）。
        // 优先级：伪类/显式色 > type 推导色 > 主题色。
        //
        // active 档的兜底底色由 `theme.button_bg_normal` 改为 `theme.primary_color`。
        // 原先「只写 `active: true` / `active-group`、整条没写 `:active` 块」的按钮，选中时拿到的是
        // **常态灰底**——与未选中项几乎同色（看不出哪个是当前项），再叠加常态字色就拼出
        // 「浅灰底 + 白字」这种看不清的组合。改成 primary 后三档语义才自洽：
        // `:active { background-color: X }` 画 X；`:active {}` 空块画 transparent（=露祖先底，见）；
        // 完全没有 `:active` 块则按主题强调色提示「这是当前项」（工厂同时给一条 warn!）。
        let bg_style: ColorStyle = if self.is_disabled {
            color_or(t_disabled, |c| c.bg, theme.button_bg_disabled)
        } else if self.is_active {
            // active 压在 pressed/hovered/normal 之上：悬停不覆盖当前项高亮。
            paint_or(self.active_bg_color.as_ref(), t_active, |c| c.bg, theme.primary_color)
        } else if self.is_pressed {
            paint_or(self.pressed_bg_color.as_ref(), t_active, |c| c.bg, theme.button_bg_pressed)
        } else if self.is_clicked && self.clicked_bg_color.is_some() {
            paint_or(self.clicked_bg_color.as_ref(), t_active, |c| c.bg, theme.button_bg_normal)
        } else if self.is_hovered {
            paint_or(self.hover_bg_color.as_ref(), t_hover, |c| c.bg, theme.button_bg_hover)
        } else {
            paint_or(self.bg_color.as_ref(), t_normal, |c| c.bg, theme.button_bg_normal)
        };

        // 底色解析成「不画」时，改用构建期注入的祖先纯色铺满自身矩形。
        // 增量帧不替控件清底，「不画」会把上一帧像素（典型：刚取消的选中底色）原样留在画面；
        // 而全量帧里这块矩形本就是祖先底色铺成——换成同色铺底逐像素不变，两种路径从此一致。
        // 仅限 alpha=0 / None；渐变与半透底色保持原样（合成语义不能改）。
        let bg_style = if paints_nothing(&bg_style) {
            self.erase_backdrop().map(ColorStyle::Color).unwrap_or(bg_style)
        } else {
            bg_style
        };

        // 选中底色**是否来自框架兜底**——文字色要据此联动，见下方 text_color。
        // 判据取「DSL 没写 `:active { background-color }` 且没写 `type`」：这两种情形下 bg 才落到
        // `theme.primary_color`（`paint_or` 的 fallback 支）。type 自带成套配色，不参与该联动。
        let active_bg_is_fallback = self.is_active && !self.is_disabled
            && self.active_bg_color.is_none()
            && t_active.is_none();

        // type 按钮对齐 Element 的 1px 描边（历史按钮缺省 2px，未指定 type 时不变）。
        let actual_border_width = self.border_width.unwrap_or(if with_type { 1.0 } else { 2.0 });
        let radius = self.effective_radius();

        // 边框 ColorStyle：与状态关联，同样支持纯色/渐变。
        let border_style: ColorStyle = if self.border_color.is_some() {
            crate::ui::gradient_util::resolve_paint(self.border_color.as_ref(), theme.button_border_normal)
        } else if self.is_disabled {
            color_or(t_disabled, |c| c.border, theme.button_border_disabled)
        } else if self.is_active {
            // 边框与底色同源兜底：primary 底配灰边会在四角显出一圈「没上色」的灰框，
            // 故未写 `:active { border-color }` 时同样落到 primary（`paint_or` 只在无显式色、无 type
            // 时才用 fallback，与 `active_bg_is_fallback` 同判据）。
            paint_or(self.active_border_color.as_ref(), t_active, |c| c.border, theme.primary_color)
        } else if self.is_pressed {
            paint_or(self.pressed_border_color.as_ref(), t_active, |c| c.border, theme.button_border_pressed)
        } else if self.is_clicked && self.clicked_border_color.is_some() {
            paint_or(self.clicked_border_color.as_ref(), t_active, |c| c.border, theme.button_border_normal)
        } else if self.is_hovered {
            paint_or(self.hover_border_color.as_ref(), t_hover, |c| c.border, theme.button_border_hover)
        } else {
            color_or(t_normal, |c| c.border, theme.button_border_normal)
        };

        if radius > 0.0 {
            // 圆角：合并 fill+stroke 到一次绘制，避免分开绘制产生间隙和角落"十"字；
            // 背景/边框若为渐变，后端按同一圆角矩形包围盒分别计算端点。
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let button_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let mut draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            if actual_border_width > 0.0 {
                draw_attr = draw_attr
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            }
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, draw_attr)));
        } else {
            // 方角：背景用单矩形填充；边框纯色时走四矩形（保持既有像素观感、规避 stroke 截断毛边），
            // 渐变时改走一次描边（四矩形各自渐变会割裂）。
            let button_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(button_rect, bg_attr)));

            if actual_border_width > 0.0 {
                match border_style {
                    ColorStyle::Color(c) => {
                        draw_square_border(render, self.x, self.y, self.width, self.height, actual_border_width, c);
                    }
                    ColorStyle::Gradient(_) => {
                        let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                        let stroke_attr = DrawAttr::new().stroke_attr(
                            StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, stroke_attr)));
                    }
                    ColorStyle::None => {}
                }
            }
        }

        // 选中左侧竖条指示器：active 且配置了宽度时，在按钮矩形左内缘画一条竖条（高=按钮高）。
        if self.is_active && self.active_bar_width > 0.0
            && let Some(ref color_str) = self.active_bar_color
                && let Some(c) = parse_color(color_str) {
                    let bar_w = self.active_bar_width.min(self.width);
                    let bar_rect = Rectangle::new(self.x as i32, self.y as i32, bar_w as i32, self.height as i32);
                    let bar_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bar_rect, bar_attr)));
                }

        // 当前状态对应的 type 文字色（未指定 type 时为 None，整体回退历史取值）。
        let type_text = if self.is_disabled {
            t_disabled.map(|c| c.text)
        } else if self.is_active || self.is_pressed {
            t_active.map(|c| c.text)
        } else if self.is_hovered {
            t_hover.map(|c| c.text)
        } else {
            t_normal.map(|c| c.text)
        };

        // 文字颜色：状态优先级 active > pressed > clicked > hover > normal（禁用固定灰）。
        //
        // 底色兜底与字色兜底**必须联动**。旧写法两档各自不知情：
        // 选中底色吃主题兜底（灰）、字色却回落到常态 `color`（为蓝底写的白）⇒ 灰底白字。
        // 现在只要底色来自兜底 primary，字色就取主题 on-primary；显式 `:active { color }` 仍优先，
        // 而「底色为显式/type 推导」时不改字色链路（含 active+hover 仍沿用 `:hover` 字色，零回归）。
        let text_color = if self.is_disabled {
            type_text.unwrap_or(Color::rgb(120, 120, 130))
        } else if self.is_active && (self.active_text_color.is_some() || active_bg_is_fallback) {
            self.active_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| if active_bg_is_fallback { Some(theme.on_primary_color) } else { None })
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .or(type_text)
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_pressed && self.pressed_text_color.is_some() {
            self.pressed_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .or(type_text)
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_clicked && self.clicked_text_color.is_some() {
            self.clicked_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .or(type_text)
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if self.is_hovered {
            self.hover_text_color.as_ref().and_then(|c| parse_color(c))
                .or_else(|| self.text_color.as_ref().and_then(|c| parse_color(c)))
                .or(type_text)
                .unwrap_or(Color::rgb(255, 255, 255))
        } else if let Some(ref color) = self.text_color {
            parse_color(color).or(type_text).unwrap_or(Color::rgb(255, 255, 255))
        } else {
            type_text.unwrap_or(theme.button_text_color)
        };

        // ===== 内容排布：图标 + 文本（任一或两者），整体水平垂直居中 =====
        // 指定宽度可能小于内容宽度：预留左右内边距后按可用宽裁剪文本，超出以省略号截断，
        // 保证文字不越出按钮边界（宽度自适应 wrap_content 时可用宽 >= 文本宽，不触发截断）。
        let has_icon = self.icon_data.is_some();
        let label_empty = self.label.is_empty();
        let gap = if has_icon && !label_empty { 6.0 } else { 0.0 };
        let icon_w = self.icon_width;
        let icon_h = self.icon_height;
        // 单侧内缩：边框 + 呼吸间距，使文本/图标不贴边、不越过圆角与边框。
        let inner_pad = actual_border_width + 8.0;
        let avail_w = (self.width - inner_pad * 2.0).max(0.0);
        let icon_part = if has_icon { icon_w + gap } else { 0.0 };
        let text_avail = (avail_w - icon_part).max(0.0);
        // 文本按需截断（仅指定宽度不足时生效），并以裁剪后宽度参与居中。
        let (draw_label, text_w) = if label_empty {
            (String::new(), 0.0)
        } else {
            let natural = render.get_text_width(&self.label, self.font_size);
            if natural > text_avail {
                // 声明了 elide（非 none）或 max-lines 时走与 Label 同源的统一省略；
                // 否则保持既有「尾部 `...` 安全截断」（零回归，含 Switch 等共用该 helper 的件）。
                let elide_mode = crate::component::widget::text_overflow::Elide::from_dsl(&self.elide);
                let truncated = if elide_mode.is_active() || self.max_lines > 0 {
                    crate::component::widget::text_overflow::wrap_and_elide(
                        render, &self.label, self.font_size, text_avail, Some(1), elide_mode,
                    )
                    .into_iter()
                    .next()
                    .unwrap_or_default()
                } else {
                    truncate_text_to_width(render, &self.label, self.font_size, text_avail)
                };
                let tw = render.get_text_width(&truncated, self.font_size);
                (truncated, tw)
            } else {
                (self.label.clone(), natural)
            }
        };
        let group_w = icon_part + text_w;
        // 内容水平对齐：默认居中（历史行为）；`left` 从 padding-left 起排；`right` 贴右内缘（留 padding-right）。
        let halign = self.h_align.trim().to_ascii_lowercase();
        let left_edge = actual_border_width.max(self.padding_left);
        let right_edge = actual_border_width.max(self.padding_right);
        let start_x = if halign == "left" {
            self.x + left_edge
        } else if halign == "right" {
            (self.x + self.width - right_edge - group_w).max(self.x)
        } else {
            // center：在左右内缘之间居中（padding-left/right 缺省为 0 时逐像素等价于历史公式）
            let usable_w = (self.width - left_edge - right_edge).max(0.0);
            self.x + left_edge + (usable_w - group_w) / 2.0
        };

        // 内容垂直对齐：默认居中（历史行为：图标/文字各自相对按钮高垂直居中）；
        // `top`/`bottom` 把「图标+文字」整块按 padding-top/bottom 贴顶/贴底摆放。
        let valign = self.v_align.trim().to_ascii_lowercase();
        let top_edge = actual_border_width.max(self.padding_top);
        let bottom_edge = actual_border_width.max(self.padding_bottom);
        // 整块内容高度取图标与字号的较大者。
        let content_h = if has_icon { icon_h.max(self.font_size) } else { self.font_size };
        let usable_h = (self.height - top_edge - bottom_edge).max(0.0);
        let group_y = if valign == "top" {
            self.y + top_edge
        } else if valign == "bottom" {
            (self.y + self.height - bottom_edge - content_h).max(self.y)
        } else {
            self.y + top_edge + (usable_h - content_h) / 2.0
        };
        // 图标与文字在整块内各自垂直居中（center 默认时逐像素等价于历史的各自独立居中）。
        let icon_y = group_y + (content_h - icon_h) / 2.0;
        let text_y = group_y + (content_h - self.font_size) / 2.0;

        // 图标（无文本时独占居中；有文本时置于文字左侧）
        if let Some(ref data) = self.icon_data {
            let ix = start_x;
            render.draw_image(data, self.icon_img_w, self.icon_img_h, ix, icon_y, icon_w, icon_h);
        }

        // 文本
        if !draw_label.is_empty() {
            let text_x = start_x + icon_part;
            let text = Text::new(text_x as i32, text_y as i32, draw_label)
                .with_font(huiyu_gui_ui::style::font::Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
        }
    }
}

/// 将文本按可用宽度裁剪：超出则以省略号（...）截断，保证测量宽度不超过 `max_w`。
/// 采用与居中排布一致的 `get_text_width` 度量，从末尾逐字回退直至放得下。
/// `pub(crate)` 供同样需要「放不下就截断」的组件复用（如 Switch 内联文字），避免各处再抄一份。
pub(crate) fn truncate_text_to_width(render: &dyn Render, text: &str, font_size: f32, max_w: f32) -> String {
    const ELLIPSIS: &str = "...";
    let ellipsis_w = render.get_text_width(ELLIPSIS, font_size);
    // 连省略号都放不下：不显示文本
    if max_w <= ellipsis_w {
        return String::new();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let mut candidate: String = chars.iter().collect();
        candidate.push_str(ELLIPSIS);
        if render.get_text_width(&candidate, font_size) <= max_w {
            return candidate;
        }
    }
    // 至少保证省略号可容纳（入口已确认 max_w > ellipsis_w）
    ELLIPSIS.to_string()
}

/// Button 的运行期态快照载荷。
///
/// 只装 `is_clicked`（点击锁定态 `:clicked`）：它由通用分发链在每次点击时
/// `btn.toggle_clicked()` 翻转（见 `WidgetRegistry::handle_mouse_click`），而字段是
/// `#[bind(skip)]` ⇒ **既无绑定通道也不存于 DSL**，不搬则点一下锁定高亮、随后任何属性
/// 变更引发整树重建就弹回未锁定（工具栏成组开关类按钮必踩）。
///
/// 不认领另外两个伪态：`is_active` 属互斥选组（按 `(group, active-value)` 跨件回注，逐件搬会
/// 让同组成员互相清零）；`is_pressed`/`is_hovered` 是指针瞬态，重建后下一次 Moved/Press 自然刷新。
pub struct ButtonRuntimeState {
    /// 点击锁定态
    pub is_clicked: bool,
}

impl Widget for Button {
    fn render(&self, render: &mut dyn Render) {
        Button::render(self, render);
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

    /// DSL 字符串 `id` 访问器：接入 `global_api::with_widget_by_id::<Button, _>` 通配命中。
    fn dsl_id(&self) -> &str {
        &self.id
    }

    /// DSL 字符串 `id` 写入器：`create_widget` 拿到 `id:` 属性后统一回填。
    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    /// `is_clicked` 无绑定通道（bind(skip) 且不在 `set_attr` 手工分支），故不看 `bound_attrs`。
    fn runtime_state_snapshot(
        &self,
        _bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        if !self.is_clicked {
            return None;
        }
        Some(Box::new(ButtonRuntimeState { is_clicked: true }))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<ButtonRuntimeState>() else { return };
        self.is_clicked = st.is_clicked;
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // icon 是方法型 setter（需解码位图），先于字段宏处理。
        if attr_name == "icon" {
            self.set_icon(value);
            return;
        }
        // 禁用/启用：`is_disabled` 字段名与 DSL 属性名 `disabled`/`enabled` 不一致，
        // 派生宏白名单不覆盖，故显式处理（支持 `disabled: {{field}}` 数据绑定即时置灰）。
        if attr_name == "disabled" {
            self.is_disabled = matches!(value.trim(), "true" | "1" | "on");
            return;
        }
        if attr_name == "enabled" {
            self.set_enabled(!matches!(value.trim(), "false" | "0" | "off"));
            return;
        }
        // size 预设：设置后统一调整 height/font-size/icon/border-radius。
        if attr_name == "size" {
            self.btn_size = value.to_string();
            self.apply_size();
            return;
        }
        // 其余可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl Clickable for Button {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            tracing::debug!("Button '{}' clicked, executing callback", self.label);
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}

// ============================ 边框辅助绘制 ============================
//
// 渐变字符串的解析（is_gradient_str / parse_linear_gradient / resolve_paint）已上移到
// 共享模块 `crate::ui::gradient_util`，供全组件复用；渐变背景/边框的渲染改由
// tiny-skia 后端按包围盒原生支持，不再逐像素生成位图。

/// 无圆角时用四条矩形绘制边框（与既有单色路径一致），避免 stroke 整数截断毛边。
fn draw_square_border(render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, border_width: f32, color: Color) {
    use huiyu_gui_graphics::attr::FillAttr;
    let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    let bw = border_width as i32;

    let top_rect = Rectangle::new(x as i32, y as i32, width as i32, bw);
    render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_draw_attr.clone())));

    let bottom_rect = Rectangle::new(x as i32, (y + height - border_width) as i32, width as i32, bw);
    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_draw_attr.clone())));

    let left_rect = Rectangle::new(x as i32, y as i32, bw, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_draw_attr.clone())));

    let right_rect = Rectangle::new((x + width - border_width) as i32, y as i32, bw, height as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_draw_attr)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证 `h-align`/`v-align` 与四向 `padding-*` 经 `BindableWidget` 宏接线回填，且带 px 的值被 `parse_f32` 剥离。
    /// 这是 home.ui 左导航按钮「图标+文字」对齐与工具条图标按钮四周留白生效的前提。
    #[test]
    fn h_align_and_padding_left_are_bound() {
        let mut b = Button::new(0.0, 0.0, 200.0, 32.0, "示例与教程");
        // 默认零回归：未指定即空串/0.0（render 走居中分支）。
        assert_eq!(b.h_align, "");
        assert_eq!(b.v_align, "");
        assert_eq!(b.padding_left, 0.0);
        assert_eq!(b.padding_right, 0.0);
        assert_eq!(b.padding_top, 0.0);
        assert_eq!(b.padding_bottom, 0.0);
        // DSL kebab 属性名应命中宏生成的 match 分支。
        assert!(b.set_bound_attr("h-align", "left"));
        assert_eq!(b.h_align, "left");
        assert!(b.set_bound_attr("v-align", "top"));
        assert_eq!(b.v_align, "top");
        // padding-* 带 px：parse_f32 应剥离单位为对应数值（与 font-size:13px 同路径）。
        assert!(b.set_bound_attr("padding-left", "10px"));
        assert_eq!(b.padding_left, 10.0);
        assert!(b.set_bound_attr("padding-right", "8px"));
        assert_eq!(b.padding_right, 8.0);
        assert!(b.set_bound_attr("padding-top", "4px"));
        assert_eq!(b.padding_top, 4.0);
        assert!(b.set_bound_attr("padding-bottom", "6px"));
        assert_eq!(b.padding_bottom, 6.0);
    }

    /// 换肤重放经 `set_widget_attr` 下发伪类运行期键（style::PSEUDO_STYLE_PROPS 的第 4 列）。
    /// 未给这些字段加 `#[bind]` 时，切换主题只会重建静态底色，Button 的 `:hover` 色仍停在
    /// 首次建件时的旧皮肤色——实测「切完主题后悬浮进入按钮不整体变色」即此根因。
    #[test]
    fn pseudo_class_style_attrs_replay_at_runtime() {
        use crate::component::widget::widget_trait::Widget;

        let mut b = Button::new(0.0, 0.0, 100.0, 30.0, "进入 →");
        b.set_attr("hover-bg-color", "#2f6fed");
        b.set_attr("hover-border-color", "#2f6fed");
        b.set_attr("hover-text-color", "#ffffff");
        assert_eq!(b.hover_bg_color.as_deref(), Some("#2f6fed"));
        assert_eq!(b.hover_border_color.as_deref(), Some("#2f6fed"));
        assert_eq!(b.hover_text_color.as_deref(), Some("#ffffff"));
        b.set_attr("pressed-bg-color", "#1d56d0");
        assert_eq!(b.pressed_bg_color.as_deref(), Some("#1d56d0"));
    }

    /// DSL **静态腿**（经 `create_widget` 工厂臂）：Button 臂此前从未读过 `h-align`/`v-align`，
    /// 于是静态写法静默无效、而 `{{}}` 绑定却能通（`String` 字段走派生宏白名单）——
    /// 「同一属性一条腿通一条腿断」比两条都断更难查。本测试钉住补上的那条腿。
    ///
    /// 同时钉住**缺省即居中**的判据：未声明时两轴留空串，由 render 的 center 分支兜住
    /// （故既有页面逐像素不变）。顺带验 `gravity`/`align` 双轴简写在本件上等价生效。
    #[test]
    fn dsl_align_attrs_reach_the_button_and_default_to_center() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (String, String) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
            (b.h_align.clone(), b.v_align.clone())
        };

        let (h, v) = build(r#"Button { text: "提交" width: 120px height: 36px }"#);
        assert_eq!(
            (h.as_str(), v.as_str()),
            ("", ""),
            "未声明对齐应留空串，交给 render 的 center 分支（缺省居中的判据）"
        );

        assert_eq!(build(r#"Button { h-align: left }"#).0, "left", "静态 h-align 应落到字段");
        assert_eq!(build(r#"Button { v-align: top }"#).1, "top", "静态 v-align 应落到字段");
        // 双轴简写只覆盖声明到的那一轴，未声明轴保持缺省空串
        let (gh, gv) = build(r#"Button { gravity: right }"#);
        assert_eq!(
            (gh.as_str(), gv.as_str()),
            ("right", ""),
            "gravity 声明水平轴时不应把垂直轴拽成某个方位"
        );
    }

    /// 对齐属性的**渲染实证**（字段写对不等于画对）：缺省整块内容水平垂直居中；
    /// `left`/`right` 关于居中位严格对称——该对称式与边框宽无关，故不依赖
    /// `actual_border_width` 的具体取值，主题换边框也不会误断。
    #[test]
    fn render_centers_content_by_default_and_honors_align() {
        // 无图标 ⇒ group 宽即文字宽；RecordingRender 按 chars*8 度量，"示例" = 16。
        let pos = |h: Option<&str>, v: Option<&str>| -> (i32, i32) {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            if let Some(a) = h {
                b.set_attr("h-align", a);
            }
            if let Some(a) = v {
                b.set_attr("v-align", a);
            }
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元")
        };

        let (cx, cy) = pos(None, None);
        assert_eq!(cx, (200 - 16) / 2, "缺省应水平居中起排，且该值与边框宽无关");

        let (lx, _) = pos(Some("left"), None);
        let (rx, _) = pos(Some("right"), None);
        assert!(lx < cx && cx < rx, "left/center/right 三档应依次右移: {lx} < {cx} < {rx}");
        assert_eq!(lx + rx, 2 * cx, "left 与 right 应关于居中位对称");

        let (_, ty) = pos(None, Some("top"));
        let (_, by) = pos(None, Some("bottom"));
        assert!(ty < cy && cy < by, "垂直三档应依次下移且缺省居中: {ty} < {cy} < {by}");
    }

    /// 静态 padding 腿的**字段实证**：走 `parse_layout → locate → create_widget` 全链，
    /// 覆盖四边声明、CSS 简写回落与下划线别名（三者都由主引擎 `get_padding` 单点负责）。
    #[test]
    fn dsl_padding_attrs_reach_the_button() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let built = |src: &str| -> (f32, f32, f32, f32) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
            (b.padding_left, b.padding_top, b.padding_right, b.padding_bottom)
        };

        assert_eq!(
            built(r#"Button { text: "提" width: 120px height: 36px }"#),
            (0.0, 0.0, 0.0, 0.0),
            "未声明四边必须保持 0——render 的 left_edge 落回边框宽，既有按钮逐像素不变（零回归判据）"
        );
        assert_eq!(built(r#"Button { padding-left: 10px }"#), (10.0, 0.0, 0.0, 0.0), "静态 padding-left 应落到字段");
        assert_eq!(built(r#"Button { padding-bottom: 6 }"#).3, 6.0, "不带单位的值同样应识别");
        assert_eq!(built(r#"Button { padding_left: 8px }"#).0, 8.0, "下划线别名与 kebab 同口径");
        assert_eq!(built(r#"Button { padding: 12px }"#), (12.0, 12.0, 12.0, 12.0), "简写单值四边同值");
        assert_eq!(built(r#"Button { padding: 6px 12px }"#), (12.0, 6.0, 12.0, 6.0), "简写双值 = [垂直, 水平]");
        assert_eq!(built(r#"Button { padding-top: 4px padding: 20px }"#).1, 4.0, "四边声明优先于简写");
    }

    /// padding 的**渲染实证**：内缘取 `max(边框宽, padding)`，故断言一律用「两次 padding 的差值」
    /// —— 边框宽在两次间恒定，差值里自然抵消，结论不依赖主题取多少描边。
    #[test]
    fn dsl_padding_shifts_the_rendered_content() {
        let draw_x = |h: &str, pl: f32, pr: f32| -> i32 {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            b.set_attr("h-align", h);
            b.padding_left = pl;
            b.padding_right = pr;
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元").0
        };
        let draw_y = |v: &str, pt: f32, pb: f32| -> i32 {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            b.set_attr("v-align", v);
            b.padding_top = pt;
            b.padding_bottom = pb;
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元").1
        };

        assert_eq!(draw_x("left", 30.0, 0.0) - draw_x("left", 10.0, 0.0), 20, "贴左时 padding-left 差值应逐像素转化为内容位移");
        assert_eq!(draw_x("right", 0.0, 30.0) - draw_x("right", 0.0, 10.0), -20, "贴右时 padding-right 应把内容往回顶");
        assert_eq!(draw_y("top", 30.0, 0.0) - draw_y("top", 10.0, 0.0), 20, "贴顶时 padding-top 应生效");
        assert_eq!(draw_y("bottom", 0.0, 24.0) - draw_y("bottom", 0.0, 8.0), -16, "贴底时 padding-bottom 应生效");

        // 对称内缩只收窄可用区、不移中心：这是「padding 不会莫名破坏默认居中」的护栏。
        assert_eq!(
            draw_x("center", 20.0, 20.0),
            draw_x("center", 0.0, 0.0),
            "左右等值 padding 不应移动居中位"
        );
        assert_eq!(
            draw_y("center", 12.0, 12.0),
            draw_y("center", 0.0, 0.0),
            "上下等值 padding 不应移动居中位"
        );
    }

    /// `type` / `plain` / `round` / `circle` 经派生宏接线回填；`round`/`circle` 覆盖 `border-radius`
    /// 取短边一半（胶囊/正圆），关闭后恢复按 `border-radius` 取圆角且不超短边一半。
    #[test]
    fn type_plain_round_circle_are_bound_and_drive_radius() {
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "主要按钮");
        // 缺省零回归：不填任何新属性时为空串 / false。
        assert_eq!(b.btn_type, "");
        assert!(!b.is_plain && !b.is_round && !b.is_circle);

        assert!(b.set_bound_attr("type", "primary"));
        assert_eq!(b.btn_type, "primary");
        assert!(b.set_bound_attr("plain", "true"));
        assert!(b.is_plain);
        assert!(b.set_bound_attr("round", "1"));
        assert!(b.is_round);
        assert!(b.set_bound_attr("circle", "true"));
        assert!(b.is_circle);

        b.border_radius = 6.0;
        assert_eq!(b.effective_radius(), 20.0, "round/circle 应取短边一半");
        b.is_circle = false;
        b.is_round = false;
        assert_eq!(b.effective_radius(), 6.0, "关闭后回落到 border-radius");
        b.border_radius = 100.0;
        assert_eq!(b.effective_radius(), 20.0, "border-radius 不得超过短边一半");
    }

    /// 语义色对齐 Element UI：实心 = 主色 + 白字；plain = light-9 浅底 + 主色文字；
    /// plain 悬停反转为实心；未指定 type 时不做任何推导（零回归）。
    #[test]
    fn type_palette_matches_element() {
        let rgb = |c: Color| (c.red, c.green, c.blue);

        let solid = ButtonType::Primary.colors(false, BtnTypeState::Normal).unwrap();
        assert_eq!(rgb(solid.bg), (64, 158, 255));
        assert_eq!(rgb(solid.border), (64, 158, 255));
        assert_eq!(rgb(solid.text), (255, 255, 255));

        let plain = ButtonType::Success.colors(true, BtnTypeState::Normal).unwrap();
        assert_eq!(rgb(plain.bg), (240, 249, 235), "plain 常规态取 Element light-9");
        assert_eq!(rgb(plain.text), (103, 194, 58), "plain 常规态文字为主色");

        let plain_hover = ButtonType::Success.colors(true, BtnTypeState::Hover).unwrap();
        assert_eq!(rgb(plain_hover.bg), (103, 194, 58), "plain 悬停反转为实心");
        assert_eq!(rgb(plain_hover.text), (255, 255, 255));

        // 禁用态：实心淡化为主色 light-5 + 白字；plain 保留极浅底、文字为主色淡化后的颜色。
        let solid_disabled = ButtonType::Primary.colors(false, BtnTypeState::Disabled).unwrap();
        assert_eq!(rgb(solid_disabled.bg), (159, 206, 255));
        assert_eq!(rgb(solid_disabled.text), (255, 255, 255));
        let plain_disabled = ButtonType::Primary.colors(true, BtnTypeState::Disabled).unwrap();
        assert_eq!(rgb(plain_disabled.bg), (236, 245, 255), "plain 禁用保持 Element light-9 底");
        assert_eq!(rgb(plain_disabled.text), (159, 206, 255), "plain 禁用文字为主色淡化后颜色");

        // 未知取值 / 空串均按「未指定」处理，不影响历史外观。
        assert!(ButtonType::from_dsl("").is_none());
        assert!(ButtonType::from_dsl("whatever").is_none());
        assert!(ButtonType::None.colors(false, BtnTypeState::Normal).is_none());
    }

    /// 换肤：`type: "primary"` 与 `type: "default"` 悬停强调色随主题 primary_color 联动。
    #[test]
    fn type_palette_follows_theme_primary() {
        let green = Color::rgb(24, 160, 88);
        let normal = ButtonType::Primary.colors_with_primary(false, BtnTypeState::Normal, green).unwrap();
        assert_eq!((normal.bg.red, normal.bg.green, normal.bg.blue), (24, 160, 88));
        let hover = ButtonType::Primary.colors_with_primary(false, BtnTypeState::Hover, green).unwrap();
        assert!(hover.bg.green > normal.bg.green, "悬停应向白提亮主色");
        let def_hover = ButtonType::Default.colors_with_primary(false, BtnTypeState::Hover, green).unwrap();
        assert_eq!((def_hover.text.red, def_hover.text.green, def_hover.text.blue), (24, 160, 88));
        let plain = ButtonType::Primary.colors_with_primary(true, BtnTypeState::Normal, green).unwrap();
        assert_eq!((plain.text.red, plain.text.green, plain.text.blue), (24, 160, 88));
    }

    /// 记录首个矩形绘制的填充/描边/圆角，用于验证 type 配色与形状真正落到绘制指令上。
    struct RecordingRender {
        fill: Option<ColorStyle>,
        stroke_width: Option<u32>,
        radius_px: Option<i32>,
        /// 首个**文本**图元的填充色（选中态底色与字色必须联动，光看矩形分不出来）
        text_fill: Option<ColorStyle>,
        /// 首个**文本**图元的落点（对齐属性的生效与否最终要看这个坐标，而非字段值）
        text_pos: Option<(i32, i32)>,
        /// 首个矩形的描边色（仅圆角合并绘制路径下会拿到， 验边框与底色同源）
        stroke_color: Option<ColorStyle>,
    }
    impl RecordingRender {
        fn new() -> Self {
            Self { fill: None, stroke_width: None, radius_px: None, text_fill: None, text_pos: None, stroke_color: None }
        }
        fn fill_rgb(&self) -> (u8, u8, u8) {
            match self.fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("首个矩形应为纯色填充"),
            }
        }
        /// 含 alpha 的取色： 要断言「不画」（alpha=0）与「铺实底」（alpha=255）的差别，
        /// 只看 rgb 分不出这两者（`transparent` 解析成 `rgba(0,0,0,0)`）。
        fn fill_rgba(&self) -> (u8, u8, u8, u8) {
            match self.fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue, c.alpha),
                _ => panic!("首个矩形应为纯色填充"),
            }
        }
        /// 文字色（取首个文本图元）。
        fn text_rgb(&self) -> (u8, u8, u8) {
            match self.text_fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("应画过一个纯色填充的文本图元（text 为空时不会有）"),
            }
        }
        /// 描边色（仅 `border_radius > 0` 的合并路径会记到）。
        fn stroke_rgb(&self) -> (u8, u8, u8) {
            match self.stroke_color.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("应记到纯色描边（圆角合并路径）"),
            }
        }
    }
    impl Render for RecordingRender {
        fn draw_shape(&mut self, shape: Shape) {
            // 文本图元：只记首个（按钮只有一行文字），底色矩形另记，互不干扰。
            if let Shape::Text(ShapeAttr(text, attr)) = shape {
                if self.text_pos.is_none() {
                    self.text_pos = Some((text.x, text.y));
                }
                if self.text_fill.is_none()
                    && let Some(f) = attr.fill_attr {
                        self.text_fill = Some(f.color_style);
                    }
                return;
            }
            // 按钮的背景恒为首个矩形，后续（左侧竖条/文字）无需记录。
            if self.fill.is_some() {
                return;
            }
            if let Shape::Rectangle(ShapeAttr(rect, attr)) = shape {
                if let Some(f) = attr.fill_attr {
                    self.fill = Some(f.color_style);
                }
                if let Some(s) = attr.stroke_attr {
                    self.stroke_width = Some(s.line_width);
                    self.stroke_color = Some(s.color_style);
                }
                self.radius_px = rect.radius.map(|r| match r.top_left {
                    huiyu_gui_ui::style::unit::Unit::Px(v) => v,
                    _ => -1,
                });
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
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

    /// 验 type 配色/形状真落到绘制指令：实心主色、plain 浅底、circle 半短边半径，
    /// 且显式 background-color 压过 type 推导。
    #[test]
    fn render_applies_type_colors_and_shapes() {
        let mut solid = Button::new(0.0, 0.0, 120.0, 40.0, "主要按钮");
        solid.btn_type = "primary".to_string();
        solid.border_radius = 4.0;
        let mut r = RecordingRender::new();
        solid.render(&mut r);
        assert_eq!(r.fill_rgb(), (64, 158, 255), "实心主要按钮背景应为 #409EFF");
        assert_eq!(r.stroke_width, Some(1), "type 按钮缺省 1px 描边");
        assert_eq!(r.radius_px, Some(4));

        let mut plain = Button::new(0.0, 0.0, 120.0, 40.0, "成功按钮");
        plain.btn_type = "success".to_string();
        plain.is_plain = true;
        let mut r = RecordingRender::new();
        plain.render(&mut r);
        assert_eq!(r.fill_rgb(), (240, 249, 235), "plain 成功按钮取 Element light-9 底色");

        let mut circle = Button::new(0.0, 0.0, 40.0, 40.0, "");
        circle.btn_type = "danger".to_string();
        circle.is_plain = true;
        circle.is_circle = true;
        let mut r = RecordingRender::new();
        circle.render(&mut r);
        assert_eq!(r.radius_px, Some(20), "circle 取短边一半，忽略 border-radius");

        let mut custom = Button::new(0.0, 0.0, 120.0, 40.0, "自定义");
        custom.btn_type = "primary".to_string();
        custom.bg_color = Some("#123456".to_string());
        let mut r = RecordingRender::new();
        custom.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x12, 0x34, 0x56), "显式 background-color 优先于 type");

        // 未指定 type：保留历史缺省（2px 描边），不触发任何 type 推导。
        let legacy = Button::new(0.0, 0.0, 120.0, 40.0, "普通");
        let mut r = RecordingRender::new();
        legacy.render(&mut r);
        assert_eq!(r.stroke_width, Some(2));

        // 禁用态：主色向白淡化 50%（Element disabled 观感）。
        let mut disabled = Button::new(0.0, 0.0, 120.0, 40.0, "禁用按钮");
        disabled.btn_type = "primary".to_string();
        disabled.is_disabled = true;
        disabled.border_radius = 4.0;
        let mut r = RecordingRender::new();
        disabled.render(&mut r);
        assert_eq!(r.fill_rgb(), (159, 206, 255), "禁用态应取主色 lighten 50%");
    }

    /// `create_widget` 应消费 `type`/`plain`/`round`/`circle` 与 `disabled`；未写 `border-radius` 时
    /// type 按钮缺省 4px 圆角（与 Element 观感一致）。
    #[test]
    fn dsl_type_attrs_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Button { type: "danger" plain: true disabled: true width: 100px height: 32px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.btn_type, "danger");
        assert!(b.is_plain);
        assert!(b.is_disabled, "DSL `disabled: true` 应由工厂臂落到 is_disabled");
        assert!(!b.is_enabled());
        assert_eq!(b.border_radius, 4.0, "type 按钮未写 border-radius 时应缺省 4px");

        // 未写 type 时保持历史方角（border-radius 缺省 0）。
        let comps = parse_layout(r#"Button { text: "普通" width: 80px height: 30px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.btn_type, "");
        assert_eq!(b.border_radius, 0.0);
    }

    /// `:hover` / `:active` 伪类块存在但未声明 `background-color` 时，工厂应默认注入 `transparent`，
    /// 而非让该状态回落主题底色（把自定义/透明底盖成主题白底，此前须手写 `transparent`）。
    /// 显式声明的底色、以及完全没有伪类块的情形均不受影响（零回归）。
    #[test]
    fn pseudo_block_without_bg_defaults_to_transparent() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button").hover_bg_color.clone()
        };

        // hover 块只改文字色、未写背景 → 背景默认透明
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :hover { color: #ffffff } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        assert_eq!(b.hover_bg_color.as_deref(), Some("transparent"), ":hover 未写背景应默认透明");

        // active 块只改文字色、未写背景 → 背景默认透明
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :active { color: #ffffff } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        assert_eq!(b.active_bg_color.as_deref(), Some("transparent"), ":active 未写背景应默认透明");

        // hover 显式写了命名色背景（走 AttrValue::String）→ 不得被透明默认覆盖
        let explicit = build(r#"Button { :hover { background-color: gray } }"#);
        assert_eq!(explicit.as_deref(), Some("gray"), "显式 :hover 背景不得被覆盖为透明");

        // 完全没有 :hover 块 → 保持 None（沿用主题 hover 反馈，零回归）
        let none_block = build(r#"Button { text: "普通" }"#);
        assert_eq!(none_block, None, "无 :hover 块时不应注入透明（保留主题 hover 反馈）");
    }

    /// 门禁：**取消选中后必须擦掉上一帧的选中底色**。
    ///
    /// 病例（ecg-mis 统计分析页 `active-group` 标签条）：常态 `background-color: transparent`，
    /// 增量帧只重画脏件、无人替它清底 ⇒ 切走的那个标签仍留着上一帧的高亮底，看上去「两个标签
    /// 同时亮」。修复口径与 Label/CheckBox 一致：本帧底色解析成「不画」时，用构建期沿父链算出的
    /// 继承纯色铺满自身矩形（全量帧下该矩形本就是祖先色铺成，逐像素不变）。
    #[test]
    fn transparent_bg_erases_previous_frame_with_inherited_backdrop() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.active_bg_color = Some("#409eff".to_string());
        b.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(255, 255, 255))));

        // 选中帧：底色非「不画」，清底逻辑一律不介入
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (64, 158, 255, 255), "选中态底色不得被继承底色覆盖");

        // 取消选中帧（病例现场）：常态 transparent 现按祖先白底铺满，旧高亮被擦除
        b.is_active = false;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (255, 255, 255, 255), "取消选中后须以祖先纯色擦掉上一帧底色");
    }

    /// 零回归：没有可继承的祖先纯色（未走工厂构建路径、或祖先全透明）时保持「不画」，
    /// 不得凭空把按钮铺成主题白底——那会在渐变/图片容器上挖出实块。
    #[test]
    fn transparent_bg_without_inherited_backdrop_stays_unpainted() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba().3, 0, "无继承底色时仍须「不画」");
    }

    /// 继承来源的两臂：`ThemeSurface` 是「祖先链被渐变/图片打断」的标记位，铺纯色比残留更糟 ⇒ 不擦；
    /// `ThemeBackground` 是「无底 Window」的主题兜底播种，此处整页背景本就是该色 ⇒ 照擦。
    #[test]
    fn inherited_backdrop_arms_respect_gradient_and_theme() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.set_inherited_bg(Some(BgSource::ThemeSurface));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba().3, 0, "祖先为渐变/图片时不得铺实底");

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.set_inherited_bg(Some(BgSource::ThemeBackground));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        let theme = crate::theme::get_theme();
        let c = theme.background_color;
        assert_eq!(
            r.fill_rgba(),
            (c.red, c.green, c.blue, c.alpha),
            "无底 Window 下的按钮应按主题背景色擦除"
        );
    }

    /// 半透明底色（0 < alpha < 255）不参与改写：它确实在与下层合成，换成祖先纯色会把
    /// 「半透明玻璃底」变成实底，属于观感回归。
    #[test]
    fn semi_transparent_bg_is_not_rewritten() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "半透");
        b.bg_color = Some("#80808080".to_string());
        b.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(255, 255, 255))));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (0x80, 0x80, 0x80, 0x80), "半透明底色须原样保留");
    }

    /// （/-2）门禁：只写 `active` / `active-group`、整条没写 `:active` 块时，
    /// 选中态不得再兜底成「常态灰底 + 常态白字」（那就是报障截图里的「浅灰底白字、几乎看不清」），
    /// 而应拿到一套自洽的强调色：**primary 底 + primary 边 + on-primary 字**（三者联动、不能各回各档）。
    #[test]
    fn active_without_active_block_falls_back_to_coherent_primary_pair() {
        let theme = crate::theme::get_theme();

        // 病例原样：常态「蓝底白字」的开关按钮，未写任何 `:active`
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "班次");
        b.bg_color = Some("#409eff".to_string());
        b.text_color = Some("#ffffff".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);

        let p = theme.primary_color;
        let o = theme.on_primary_color;
        assert_eq!(r.fill_rgb(), (p.red, p.green, p.blue), "缺 `:active` 块时选中底色应取主题 primary（而非灰）");
        assert_eq!(r.stroke_rgb(), (p.red, p.green, p.blue), "边框与底色同源，否则蓝块外圈露一圈灰边");
        assert_eq!(r.text_rgb(), (o.red, o.green, o.blue), "底色来自兜底 primary 时字色必须联动取 on-primary");
    }

    /// 零回归（的反面）：底色**不是**兜底来的（DSL 显式写了 `:active { background-color }`）
    /// 时不得动字色链路——仍沿用常态 `color`。否则就是擅自改掉作者写好的配色方案。
    #[test]
    fn explicit_active_bg_keeps_normal_text_color() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.text_color = Some("#303133".to_string());
        b.active_bg_color = Some("#1b1e26".to_string());
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x1b, 0x1e, 0x26), "显式 `:active` 底色优先于一切兜底");
        assert_eq!(r.text_rgb(), (0x30, 0x31, 0x33), "底色为显式时不得劫走字色（沿用常态 color）");
    }

    /// 显式 `:active` 的三色均仍优先（改造后仅接管「一个都没写」那一档）。
    #[test]
    fn explicit_active_colors_still_win() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("#ffffff".to_string());
        b.text_color = Some("#606266".to_string());
        b.active_bg_color = Some("#123456".to_string());
        b.active_border_color = Some("#abcdef".to_string());
        b.active_text_color = Some("#f0f0f0".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x12, 0x34, 0x56));
        assert_eq!(r.stroke_rgb(), (0xab, 0xcd, 0xef));
        assert_eq!(r.text_rgb(), (0xf0, 0xf0, 0xf0));
    }

    /// `type` 按钮自带成套配色，不参与本次兜底（零回归）。该用例同时钉住
    /// `active_bg_is_fallback` 的判据含「无 type」——否则会把 on-primary 误压到 plain 按钮的浅底上。
    #[test]
    fn type_button_active_state_is_untouched_by_fallback() {
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "主要");
        b.btn_type = "primary".to_string();
        b.is_plain = true;
        b.text_color = Some("#606266".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        let t = ButtonType::Primary.colors(true, BtnTypeState::Active).unwrap();
        assert_eq!(r.fill_rgb(), (t.bg.red, t.bg.green, t.bg.blue), "type 推导底色优先于兜底 primary");
        // 常态 `color` 压在 type 推导字色之上是改造前就存在的链路（本次不得改动它）；
        // 要钉的是「不会被 on-primary 劫走」。
        assert_eq!(r.text_rgb(), (0x60, 0x62, 0x66), "兜底联动不得介入 type 档");

        // 不写常态 `color` 时，type 推导字色照旧生效（同样不被兜底覆盖）。
        let mut bare = Button::new(0.0, 0.0, 120.0, 40.0, "主要");
        bare.btn_type = "primary".to_string();
        bare.is_plain = true;
        bare.border_radius = 4.0;
        bare.is_active = true;
        let mut r = RecordingRender::new();
        bare.render(&mut r);
        assert_eq!(r.text_rgb(), (t.text.red, t.text.green, t.text.blue), "无显式字色时 type 推导字色仍生效");
    }

    /// 未选中档逐像素不变（兜底只发生在 active 臂）。
    #[test]
    fn normal_state_rendering_is_unchanged() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "班次");
        b.bg_color = Some("#409eff".to_string());
        b.text_color = Some("#ffffff".to_string());
        b.active_bg_color = Some("#123456".to_string());
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x40, 0x9e, 0xff), "常态仍画 DSL 底色");
        assert_eq!(r.text_rgb(), (0xff, 0xff, 0xff), "常态仍画 DSL 字色");
    }

    /// `:hover` 伪类块的底色/边框/文字此前只匹配 `AttrValue::String`，导致 hex 字面量（词法解析为
    /// `AttrValue::Color`）被静默忽略、回落主题色。改用 `pseudo_color`（同时兼容 Color 与 String）后，
    /// `:hover { background-color: #xxxxxx }` 等应正常落到对应字段。
    #[test]
    fn hover_pseudo_colors_accept_hex_literals() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"Button { width: 100px; height: 40px; :hover { background-color: #3a4050; border-color: #6ba1ff; color: #ffffff } }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.hover_bg_color.as_deref(), Some("#3a4050"), ":hover hex 底色应生效");
        assert_eq!(b.hover_border_color.as_deref(), Some("#6ba1ff"), ":hover hex 边框色应生效");
        assert_eq!(b.hover_text_color.as_deref(), Some("#ffffff"), ":hover hex 文字色应生效");
    }

    /// 渲染侧验证：提取到 hex `:hover` 底色后，悬停时应真正绘制为该颜色（而非回落主题色）。
    #[test]
    fn hex_hover_bg_is_painted_on_hover() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :hover { background-color: #3a4050 } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        b.is_hovered = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x3a, 0x40, 0x50), "悬停时应绘制 hex :hover 底色 #3a4050");
    }

    /// 端到端验证真实 designer 资源：`:hover { background-color: #hex }` 现能被工厂提取为 hex 串。
    /// 改造前 hex 被词法解析成 `AttrValue::Color`、而 hover 只认 `AttrValue::String` ⇒ 静默回落主题色。
    #[test]
    fn designer_ui_hex_hover_colors_are_extracted() {
        use huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("huiyu-gui-designer")
            .join("assets")
            .join("ui")
            .join("designer.ui");
        let src = std::fs::read_to_string(&path).expect("应能读取 designer.ui");
        let roots = parse_layout(&src);

        fn collect<'a>(c: &'a Component, out: &mut Vec<&'a Component>) {
            if c.tag == "Button" {
                out.push(c);
            }
            for ch in &c.children {
                collect(ch, out);
            }
        }
        let mut buttons = Vec::new();
        for r in &roots {
            collect(r, &mut buttons);
        }

        let mut checked = 0;
        for b in &buttons {
            if let Some(AttrValue::Color(hex)) = b.hover_attributes.get("background-color") {
                let single = vec![(*b).clone()];
                let layouts = huiyu_gui_ui::tree::locate::locate(&single);
                let ptr = crate::component::widget::widget_trait::create_widget(&single[0], &layouts[0], 1.0)
                    .expect("Button 应创建成功");
                let mut guard = ptr.lock().unwrap();
                let widget = guard.as_any_mut().downcast_mut::<Button>().unwrap();
                assert_eq!(
                    widget.hover_bg_color.as_deref(),
                    Some(hex.as_str()),
                    "designer 里 hex :hover 背景应被提取（改造前被忽略）"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "designer.ui 应至少含一个声明 hex :hover 背景的按钮");
    }

    /// `id:` 经 `create_widget` 统一回填到 `Widget::dsl_id`，使 Button 可被
    /// `WidgetRegistry::with_widget_by_id::<Button, _>` 按字符串 id 命中并命令式改写。
    #[test]
    fn dsl_id_is_backfilled_and_addressable_by_id() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Button { id: "btn_save" text: "保存" width: 80px height: 30px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        assert_eq!(ptr.lock().unwrap().dsl_id(), "btn_save", "create_widget 应回填 id");

        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        reg.insert(7, ptr);
        // 空 id 不误命中（所有未声明 id 的 Button 其 dsl_id 亦为空串）。
        assert!(!reg.with_widget_by_id::<Button, _>("", |_| {}), "空 id 不应命中任何组件");
        assert!(
            reg.with_widget_by_id::<Button, _>("btn_save", |b| b.label = "已保存".into()),
            "带 id 的 Button 应被通配门面命中"
        );
        assert!(reg.with_widget_by_id::<Button, _>("btn_save", |b| {
            assert_eq!(b.label, "已保存", "回调应拿到同一个实例");
        }));
    }

    /// `size` 预设统一设置 height/font-size/icon/border-radius；
    /// 空串/未知取值不改动任何属性（零回归）；显式属性优先覆盖 size 预设。
    #[test]
    fn size_preset_drives_height_font_icon_radius() {
        // ButtonSize::from_str 解析
        assert!(ButtonSize::from_dsl("").is_none());
        assert!(ButtonSize::from_dsl("unknown").is_none());
        assert_eq!(ButtonSize::from_dsl("small"), ButtonSize::Small);
        assert_eq!(ButtonSize::from_dsl("middle"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("medium"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("default"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("large"), ButtonSize::Large);

        // apply_size: small
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "小按钮");
        b.btn_size = "small".to_string();
        b.apply_size();
        assert_eq!(b.height, 32.0);
        assert_eq!(b.font_size, 12.0);
        assert_eq!(b.icon_width, 14.0);
        assert_eq!(b.icon_height, 14.0);
        assert_eq!(b.border_radius, 2.0);

        // apply_size: large
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "大按钮");
        b.btn_size = "large".to_string();
        b.apply_size();
        assert_eq!(b.height, 48.0);
        assert_eq!(b.font_size, 16.0);
        assert_eq!(b.icon_width, 18.0);
        assert_eq!(b.icon_height, 18.0);
        assert_eq!(b.border_radius, 4.0);

        // apply_size: 空串不改动
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "默认");
        b.apply_size();
        assert_eq!(b.height, 40.0, "未指定 size 时 height 不变");
        assert_eq!(b.font_size, 14.0, "未指定 size 时 font_size 不变");

        // set_attr 动态绑定 size
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "动态");
        b.set_attr("size", "small");
        assert_eq!(b.height, 32.0);
        assert_eq!(b.font_size, 12.0);
    }

    /// 整树重建（resize / 热重载 / 属性变更触发的 `build_widgets_for_view_sync`）后，
    /// `active-group` 的选中项必须存活。
    ///
    /// 病例：统计分析页多个子标签（同挂 `active-group: "stattab"`）点第二项——内容切过去了、
    /// 高亮仍停第一项。链路：@click 回调改模型字段 → 属性绑定同步 → `hidden:` 变更走整树重建
    /// 新实例的 `is_active` 重新由 DSL 静态 `active: true` 烘出。`is_active` 是 `#[bind(skip)]`
    /// 字段、不吃绑定重放，只能靠重建前的快照回注。
    #[test]
    fn active_group_selection_survives_full_rebuild() {
        use crate::component::widget::widget_trait::{create_widget, WidgetRegistry};
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // 与 rail 按钮同构：第一项声明 `active: true` 初值，其余只带 group/value
        let keys = ["workload", "critical", "income"];
        let srcs: Vec<String> = keys
            .iter()
            .enumerate()
            .map(|(i, key)| format!(
                r#"Button {{ text: "标签{}" width: 80px height: 30px active-group: "stattab" active-value: "{}"{} }}"#,
                i,
                key,
                if i == 0 { " active: true" } else { "" }
            ))
            .collect();

        // 一次「重建」= clear() + 逐个 create_widget：新实例、id 沿用 component.id（与真实重建一致）
        let rebuild = |ids: &[u64; 3]| -> WidgetRegistry {
            let mut reg = WidgetRegistry::new();
            for (slot, src) in srcs.iter().enumerate() {
                let comps = parse_layout(src);
                let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
                let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Button 应创建成功");
                reg.insert(ids[slot], ptr);
            }
            reg
        };
        let active = |reg: &WidgetRegistry, id: u64| -> bool {
            let w = reg.get(id).expect("按钮应存在");
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<Button>().expect("应为 Button").is_active
        };

        let ids = [11u64, 12, 13];
        let mut reg = rebuild(&ids);
        assert!(active(&reg, 11) && !active(&reg, 12), "DSL 初值：仅第一项 active");

        // 用户点第二项：单选落定（handle_mouse_click 命中带 active-group 的按钮后走的正是这个方法）
        reg.apply_active_radio("stattab", 12);
        assert!(active(&reg, 12) && !active(&reg, 11), "点击后高亮应落到第二项");

        // 回调改模型 → hidden 变更 → 整树重建：先快照、再重建、后回注
        let saved = reg.get_all_active_selections();
        assert_eq!(
            saved,
            vec![("stattab".to_string(), "critical".to_string())],
            "快照应记 (组名, active-value) 而非 widget id——重建后实例全新，只有值能跨过 id 找回"
        );

        let mut reg2 = rebuild(&ids);
        assert!(active(&reg2, 11), "重建后、回注前应退回 DSL 初值（即原缺陷的表现）");
        reg2.restore_active_selections(&saved);
        assert!(active(&reg2, 12) && !active(&reg2, 11), "回注后高亮应回到重建前的第二项");
        assert!(
            reg2.get_dirty_widgets().contains(&12) && reg2.get_dirty_widgets().contains(&11),
            "高亮变更的两个按钮都须标脏重绘"
        );

        // 守卫用例：热重载改了 active-value（新树查不到该 key）时不得把整组清零，须保留 DSL 初值。
        // 裸调 set_active_by_key 正是会清零（它按「是否等于 key」整体设值）。
        let stale = vec![("stattab".to_string(), "gone".to_string())];
        let mut reg3 = rebuild(&ids);
        reg3.restore_active_selections(&stale);
        assert!(
            active(&reg3, 11) && !active(&reg3, 12) && !active(&reg3, 13),
            "新树不含该 key 时整组不得被动过"
        );

        // 未声明 active-value 的 active 项不入快照：没有可按值找回的 key，只能交给 DSL 初值
        let comps = parse_layout(r#"Button { text: "无名" width: 80px height: 30px active: true }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let mut reg4 = WidgetRegistry::new();
        reg4.insert(21, create_widget(&comps[0], &layouts[0], 1.0).unwrap());
        assert!(reg4.get_all_active_selections().is_empty(), "无 active-value 时应交回 DSL 初值");
    }

    /// `is_clicked`（点击锁定态）由通用点击分发链每次点击 `toggle_clicked()` 翻转，
    /// 而字段是 `#[bind(skip)]`、也不在 `set_attr` 手工分支里 ⇒ 既无绑定通道也不存于 DSL。
    /// 工具栏成组开关类按钮必踩：点一下锁定高亮，随后任何属性变更引发整树重建就弹回未锁定。
    #[test]
    fn clicked_flag_survives_snapshot_restore_roundtrip() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        assert!(b.runtime_state_snapshot(&[]).is_none(), "未锁定不交载荷");

        b.toggle_clicked();
        let st = b.runtime_state_snapshot(&[]).expect("锁定态应交出载荷");
        assert!(st.downcast_ref::<ButtonRuntimeState>().unwrap().is_clicked);

        let mut fresh = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        fresh.restore_runtime_state(st);
        assert!(fresh.is_clicked, "重建后锁定高亮应保持");

        // 载荷类型不符（热重载换了 tag）静默忽略，绝不 panic
        let mut other = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        other.restore_runtime_state(Box::new(7usize));
        assert!(!other.is_clicked);
    }
}
