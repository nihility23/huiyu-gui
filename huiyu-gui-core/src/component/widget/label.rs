//! 文本标签控件模块
//! 提供静态文本显示组件，支持多种字体样式、对齐方式和预设样式变体

use std::cell::Cell;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::{Widget, parse_color};

/// **渲染侧实测墨迹宽的记忆**（`advice 10.11`）。
///
/// C8 判据 [`Label::text_change_needs_full_render`] 只比「旧足迹 ⊆ 新足迹」，宽度方向
/// 用确定性下界（盒宽 + 2，见 [`Label::clip_box`]），不再依赖实测宽；但注册表的兄弟重叠
/// 守卫要拿 [`Label::text_change_footprint`] 的**上界足迹**（宁可估大不可估小：估小会把
/// 本件的字压到 z-order 更后的兄弟身上）。定宽件的盒宽上界就是估算宽（ASCII 0.75em）
/// 而真实字形常更宽，上界必须吃渲染侧实测值。
///
/// 真实字形宽只有渲染侧知道，而写文本一侧没有渲染上下文（各后端 `font_system` 是实例字段，
/// 全仓无全局渲染句柄）。故由 [`Label::render`] 回填两级缓存：
/// - **整段宽**：完全相同的文本直接取真值；
/// - **单字符宽**：数字时钟/心跳每秒产生新字符串，整段缓存永远命不中，但字符集会收敛。
///   对全部字符均已预热过的短串（含 CJK），按单字符实测宽求和（kerning 只会让整段更窄，
///   不会把总和撑大；另留极小绝对余量与 2px 字形边距），从而让 `心跳 #1 → 心跳 #2`、
///   `10:20:31 → 10:20:32` 也能落在同一块预测足迹里。
///
/// 含未预热字符的新文案仍退回保守上界，宁可多画一帧也不低估。键含字体族、字号、字距、
/// 字重；容量超限整表清空，避免无界增长。
pub(crate) mod text_ink_memo {
    use once_cell::sync::Lazy;
    use std::collections::HashMap;
    use std::sync::Mutex;

    const CAP: usize = 4096;

    #[derive(PartialEq, Eq, Hash)]
    struct Key {
        family: String,
        font_size_bits: u32,
        letter_spacing_bits: u32,
        bold: bool,
    }

    #[derive(Default)]
    struct Entry {
        whole: Option<(String, f32)>,
        chars: HashMap<char, f32>,
    }

    static MEMO: Lazy<Mutex<HashMap<Key, Entry>>> = Lazy::new(|| Mutex::new(HashMap::new()));

    fn key(family: &str, font_size: f32, letter_spacing: f32, bold: bool) -> Key {
        Key {
            family: family.to_string(),
            font_size_bits: font_size.to_bits(),
            letter_spacing_bits: letter_spacing.to_bits(),
            bold,
        }
    }

    fn valid_width(width: f32) -> bool {
        width.is_finite() && width > 0.0
    }

    /// 回填整段文本及其单字符实测宽。
    pub fn put(
        family: &str,
        font_size: f32,
        letter_spacing: f32,
        bold: bool,
        text: &str,
        width: f32,
        char_widths: &[(char, f32)],
    ) {
        let mut m = MEMO.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= CAP && !m.contains_key(&key(family, font_size, letter_spacing, bold)) {
            m.clear();
        }
        let entry = m.entry(key(family, font_size, letter_spacing, bold)).or_default();
        if valid_width(width) {
            entry.whole = Some((text.to_string(), width));
        }
        for &(ch, w) in char_widths {
            if valid_width(w) {
                entry.chars.insert(ch, w);
            }
        }
    }

    /// 只给单测隔离缓存。
    #[cfg(test)]
    pub fn clear() {
        MEMO.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// 取实测宽估计：优先整段真值；否则仅当全部字符均已预热时求和。
    /// 任何未预热字符/控制字符都返回 `None`，由调用方退回保守上界。
    pub fn get(
        family: &str,
        font_size: f32,
        letter_spacing: f32,
        bold: bool,
        text: &str,
    ) -> Option<f32> {
        if text.is_empty() {
            return None;
        }
        let m = MEMO.lock().unwrap_or_else(|e| e.into_inner());
        let entry = m.get(&key(family, font_size, letter_spacing, bold))?;
        if let Some((seen, w)) = &entry.whole {
            if seen == text {
                return Some(*w);
            }
        }
        let mut sum = 0.0f32;
        for ch in text.chars() {
            if ch.is_control() {
                return None;
            }
            sum += entry.chars.get(&ch)?;
        }
        sum += letter_spacing.max(0.0) * text.chars().count().saturating_sub(1) as f32;
        // 单字符 advance 求和通常 ≥ 整段 shaping 宽（kerning 多为负）；留 0.5px 绝对余量
        // 吸收极少数正 kerning，仍远小于 1.0em/字符的悲观上界。
        Some(sum + 0.5)
    }

    /// 部分预热时的宽度**上界**：已预热字符取单字符实测宽，未预热字符按 1.0em 保守计
    /// （与 `Label::pessimistic_line_width_upper` 同口径），正字距逐间隙累加。
    ///
    /// 与 [`get`] 的区别：整段里只要混入一个新字符，[`get`] 就整串放弃、让调用方退回
    /// 「每个字符都按 1.0em」的整串悲观上界，长文本里已知的窄 ASCII 字符被平白放大，
    /// 宁可多走几次全量帧。本函数只对**真正未预热**的字符保守，已测字符仍用真值，结果
    /// 依然是上界（不会低估）。整表无该字体条目 / 含控制字符时返回 `None`。
    pub fn upper_bound_with_partial(
        family: &str,
        font_size: f32,
        letter_spacing: f32,
        bold: bool,
        text: &str,
    ) -> Option<f32> {
        if text.is_empty() {
            return None;
        }
        let m = MEMO.lock().unwrap_or_else(|e| e.into_inner());
        let entry = m.get(&key(family, font_size, letter_spacing, bold))?;
        if let Some((seen, w)) = &entry.whole {
            if seen == text {
                return Some(*w);
            }
        }
        let mut sum = 0.0f32;
        let mut n = 0usize;
        for ch in text.chars() {
            if ch.is_control() {
                return None;
            }
            sum += match entry.chars.get(&ch) {
                Some(&w) => w,
                // 未预热字符：1.0em 为上界（ASCII 也按 1.0em，宁可高估不可低估）。
                None => font_size.max(0.0),
            };
            n += 1;
        }
        sum += letter_spacing.max(0.0) * n.saturating_sub(1) as f32;
        Some(sum + 0.5)
    }
}

/// 水平对齐方式枚举
/// 定义文本的水平对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HAlign {
    /// 左对齐
    Left,
    /// 居中对齐
    Center,
    /// 右对齐
    Right,
}

impl HAlign {
    /// 方位词 → 取值。词表与主引擎 `locate::gravity_pair` 一致（`left`/`center`/`right`，
    /// 大小写与首尾空白不敏感）。
    ///
    /// 不可识别取值返回 `None`（**绝不猜一个方位**），由调用方按自身缺省档兜底——
    /// 这样 `h-align: middle` 这类拼错在文本轴与布局轴上的表现都是「回落缺省」，
    /// 而不是两处各猜一个方向导致盒与字错位。
    pub fn from_keyword(kw: &str) -> Option<Self> {
        match kw.trim().to_ascii_lowercase().as_str() {
            "left" => Some(HAlign::Left),
            "center" => Some(HAlign::Center),
            "right" => Some(HAlign::Right),
            _ => None,
        }
    }
}

/// 垂直对齐方式枚举
/// 定义文本的垂直对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    /// 顶部对齐
    Top,
    /// 垂直居中
    Center,
    /// 底部对齐
    Bottom,
}

impl VAlign {
    /// [`HAlign::from_keyword`] 的垂直轴版本（末侧关键字 `bottom`）。
    pub fn from_keyword(kw: &str) -> Option<Self> {
        match kw.trim().to_ascii_lowercase().as_str() {
            "top" => Some(VAlign::Top),
            "center" => Some(VAlign::Center),
            "bottom" => Some(VAlign::Bottom),
            _ => None,
        }
    }
}

/// 文本方向枚举（M35 · RTL/bidi）。
///
/// **只作用于文本轴**：决定段落起点在左还是在右，并按方向镜像水平对齐。
/// **不改布局引擎主轴**——容器里子件的排列方向仍由 DSL `direction: horizontal|vertical`
/// 决定（那个名字已被「朝向」语义占用，故本属性另名 `text-direction`）。
///
/// 字形级 bidi 重排由 cosmic-text 的 `Shaping::Advanced` 自动完成（其内部
/// `BidiInfo::new(line, None)` 按 Unicode 双向算法检测段落方向），本枚举不重复实现 UBA。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextDirection {
    /// 从左到右（缺省，存量页面零回归）。
    #[default]
    Ltr,
    /// 从右到左（阿拉伯语 / 希伯来语等）。
    Rtl,
}

impl TextDirection {
    /// DSL `text-direction` 取值：兼容 `ltr` / `rtl` 与 `left-to-right` / `right-to-left`。
    /// 不可识别一律落 `Ltr`（不猜方向，回退默认，与 `HAlign::from_keyword` 同口径）。
    pub fn from_keyword(kw: &str) -> Self {
        match kw.trim().to_ascii_lowercase().as_str() {
            "rtl" | "right-to-left" => TextDirection::Rtl,
            _ => TextDirection::Ltr,
        }
    }

    #[inline]
    pub fn is_rtl(self) -> bool {
        matches!(self, TextDirection::Rtl)
    }
}

/// 字体粗细枚举
/// 定义支持的字体权重
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    /// 正常粗细
    Normal,
    /// 粗体
    Bold,
    /// 细体
    Light,
}

/// Label 无显式 background-color 时的底色来源。
///
/// 构建期由框架沿祖先链解析出「最近的可继承纯色祖先」并注入到 Label，
/// 使 Label 不再无脑铺 `theme.surface_color`（浅色主题=白）而在非白底容器上出现白框。
/// 主题兜底用枚举变体标记（而非烘焙具体色值），以便运行时切换主题仍能跟随。
#[derive(Clone, Copy, Debug)]
pub enum BgSource {
    /// 继承自某个祖先的字面纯色（构建期烘焙，与主题无关）
    Explicit(Color),
    /// 动态读取主题 surface 色兜底
    ThemeSurface,
    /// 动态读取主题 background 色兜底
    ThemeBackground,
    /// 动态读取主题「浮层面板」底色兜底（`theme.dialog_bg_color`）。
    ///
    /// `Dialog` / `Drawer` / `FloatLayout` 这类浮层宿主未声明
    /// `background-color` 时，面板本体走的是 `unwrap_or(theme.dialog_bg_color)`；而其内容子件
    /// 拿不到继承源时退回的是 `surface_color`（浅色主题=白）。这两个常量的差值就是屏幕上
    /// 「灰底弹窗里每条 Label 压一块白底」的来源。注入时以本变体播种（枚举而非烘死色值，
    /// 故运行期换主题仍跟得上），与 的口径一致。
    ThemeDialogBg,
}

impl BgSource {
    /// 把兜底来源解析成当前主题下的实际色值（枚举变体标记、运行期换主题仍跟随）。
    pub fn resolve(self) -> Color {
        let theme = crate::theme::get_theme();
        match self {
            BgSource::Explicit(c) => c,
            BgSource::ThemeSurface => theme.surface_color,
            BgSource::ThemeBackground => theme.background_color,
            BgSource::ThemeDialogBg => theme.dialog_bg_color,
        }
    }
}

/// 文本标签结构体
/// 用于显示静态文本的UI组件，支持背景、边框和多行显示
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Label {
    /// 显示的文本内容
    pub text: String,
    /// 文本颜色
    pub color: Color,
    /// 背景颜色（可选，支持纯色与 linear-gradient 渐变）
    pub background_color: Option<ColorStyle>,
    /// 字体大小
    pub font_size: f32,
    /// 字体粗细
    pub font_weight: FontWeight,
    /// 水平对齐方式
    pub h_align: HAlign,
    /// 垂直对齐方式
    pub v_align: VAlign,
    /// 文本方向（M35 · RTL/bidi）：`ltr`（默认）/ `rtl`。仅镜像文本起点与水平对齐；
    /// 字形级 bidi 重排交 cosmic-text 的 `Shaping::Advanced`。DSL `text-direction` 或运行期
    /// `{{}}` 绑定写入。缺省 `Ltr` 保证存量页面零回归。
    #[bind(skip)]
    pub text_direction: TextDirection,
    /// 是否支持多行文本
    pub multiline: bool,
    /// 省略号截断方向：`none`（默认，不截断）/ `start` / `middle` / `end`。
    /// DSL `elide: end` 或运行期绑定写入；渲染经 `text_overflow::wrap_and_elide` 消费。
    pub elide: String,
    /// 最大显示行数：`0`（默认）= 不限；`n > 0` 时最多渲染 `n` 行，超出截断
    /// （配合 `elide` 在末行加省略号）。**渲染侧与布局估算侧同源**（`locate` 按此钳制盒高）。
    pub max_lines: usize,
    /// 多行行高（逻辑像素）。`0.0`（默认）= 自动，取 `font_size + 4.0`；
    /// DSL `line-height: 18px` 或运行期 `{{}}` 绑定可显式指定，用于长描述需要
    /// 更大/更紧行距时调整。**渲染侧与布局估算侧同源**（见 `effective_line_height`
    /// 与 `locate::calculate_content_size_with_width`），否则盒高会与真实渲染行数分叉。
    pub line_height: f32,
    /// 字距（逻辑像素，advice §8）：`0.0`（默认）= 不额外加距；正数拉开、负数收紧。
    /// DSL `letter-spacing: 2px` 或运行期绑定可写。**渲染侧与布局估算侧同源**
    /// （见 `locate::estimate_text_width_sp`），否则 `wrap_content` 盒宽会与实际绘制宽度分叉。
    pub letter_spacing: f32,
    /// 是否根据文本自动调整尺寸（**两轴**）：[`Label::new`] 的存量语义。
    /// 单独一轴随内容时用 [`Self::auto_width`] / [`Self::auto_height`]。
    pub auto_size: bool,
    /// 盒宽是否随文本内容（DSL `width: wrap_content`）：运行期文本变化后按与布局**同源**的
    /// 估算重算 `width`（见 [`Label::remeasure_content`]）。
    ///
    /// 为什么需要这个独立位：DSL 一律经 [`Label::with_size`] 建件（`auto_size = false`），
    /// 「这一轴的盒子是内容撑的还是我声明的」这个信息在工厂里就丢了——不把它带下来，
    /// 控件永远不知道自己能不能改写 `width`。
    #[bind(skip)]
    pub auto_width: bool,
    /// 盒高是否随文本内容（DSL `height: wrap_content`）：多行按「盒宽 → 行数 × 行高」重算。
    /// 单行盒高与文本内容无关（一行墨迹高是常量的 `font_size`），故单行不重算（见
    /// [`Label::remeasure_content`]）。
    #[bind(skip)]
    pub auto_height: bool,
    /// 控件是否可见
    pub visible: bool,
    /// 控件不透明度（0-255）
    pub opacity: u8,
    /// 标签的x坐标位置
    pub x: f32,
    /// 标签的y坐标位置
    pub y: f32,
    /// 标签的宽度
    pub width: f32,
    /// 标签的高度
    pub height: f32,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 鼠标是否悬停在标签上
    pub is_hovered: bool,
    /// 悬停状态的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 悬停状态的文本颜色（可选）
    pub hover_color: Option<String>,
    /// 上一帧背景矩形实际绘制宽度（内部可变）：动态文本变短时用于擦除上一帧更长文字
    /// 残留在更右侧的像素，避免增量重绘后出现重影。仅缓存最近一帧宽度，不单调增长。
    prev_bg_w: Cell<f32>,
    /// 上一帧实际绘制/擦除足迹的高度与左上角（像素整点，与 [`Label::prev_bg_w`] 配对）。
    /// 足迹 = 本件自身盒裁剪矩形（`clip_box` 的 floor/ceil 结果），本帧足迹必须完整包含它，
    /// 增量帧才不会在新裁剪区之外留下旧像素。
    prev_bg_h: Cell<f32>,
    prev_bg_x: Cell<f32>,
    prev_bg_y: Cell<f32>,
    /// 上一帧**文字墨迹**的实际高度（内部可变，含 bold 阴影的 1px 偏移）：与 [`Label::prev_bg_w`]
    /// 配对，构成「上一帧本件到底占了多大一块」的真实记账，供 C8 判定下次文本变化能否走增量
    /// （见 [`Label::text_change_needs_full_render`]）。缺省 0 = 本件尚未渲染过。
    prev_paint_h: Cell<f32>,
    /// 上一帧擦除底色（背景矩形 + 擦除条带）折算后的实际 alpha（含控件 `opacity`）。缺省 0 =
    /// 尚未渲染过；C8 用它判「半透明盖不住旧字形」这一族是否必须走全量帧，免得在判据里
    /// 重算一遍底色三级兜底（那是渲染侧的活儿，算两份必然漂移）。
    prev_bg_alpha: Cell<u8>,
    /// 无显式 background-color 时的继承底色来源（构建期注入，见 [`BgSource`]）。
    /// None 时行为回退为旧语义：铺 theme.surface_color。
    pub inherited_bg: Option<BgSource>,
}

impl Label {
    /// 文本两轴的**控件自有缺省**。
    ///
    /// 水平 `Left`、垂直 `Center`——沿用本控件改造前的既有口径（存量页面零回归）：
    /// 全仓 `.ui` 里有数百处定宽 / `match_parent` 且未声明对齐的 Label（侧栏标题、卡片
    /// 小标题等），把水平缺省改成居中会让它们整体换位，故缺省不动。
    ///
    /// 单点定义——构造函数与 DSL 工厂臂（`widget_trait::create_widget` 的 Label 臂）都读
    /// 这对常量，工厂侧的回落档一律传**空串**把缺省判定完全交回此处，避免
    /// 「缺省方位写两遍、日后漂移」。要改默认居中只需改本常量，不必再动工厂。
    ///
    /// 另注：这与**布局轴**的缺省（子件在容器里落位 left/top）是两套口径——容器对齐决定
    /// 「件放在盒子哪一侧」，不该顺带决定「件内的字怎么排」（见 `layout_util::self_h_align`）。
    pub const DEFAULT_H_ALIGN: HAlign = HAlign::Left;
    /// 见 [`DEFAULT_H_ALIGN`](Self::DEFAULT_H_ALIGN)。
    pub const DEFAULT_V_ALIGN: VAlign = VAlign::Center;

    /// 把主引擎对齐出口算出的**有效值**（已含 `gravity`/`align` 双轴简写与逐级回落）
    /// 折成本控件的两轴取值。
    ///
    /// 未声明或不可识别 ⇒ 本控件自有缺省。词表与判定全在 [`HAlign::from_keyword`] /
    /// [`VAlign::from_keyword`]，工厂侧**不得**再各写一份 `match`（那正是门禁要堵的
    /// 「同一词汇两处实现、迟早分叉」）。
    pub fn resolve_align(h_kw: &str, v_kw: &str) -> (HAlign, VAlign) {
        (
            HAlign::from_keyword(h_kw).unwrap_or(Self::DEFAULT_H_ALIGN),
            VAlign::from_keyword(v_kw).unwrap_or(Self::DEFAULT_V_ALIGN),
        )
    }

    pub fn new(x: f32, y: f32, text: &str) -> Self {
        let width = (text.len() as f32) * 8.0;
        let height = 20.0;

        Self {
            x, y,
            width,
            height,
            text: text.to_string(),
            color: crate::theme::get_theme().label_text_color,
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            h_align: Self::DEFAULT_H_ALIGN,
            v_align: Self::DEFAULT_V_ALIGN,
            text_direction: TextDirection::Ltr,
            multiline: false,
            elide: "none".to_string(),
            max_lines: 0,
            line_height: 0.0,
            letter_spacing: 0.0,
            auto_size: true,
            auto_width: false,
            auto_height: false,
            visible: true,
            opacity: 255,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            is_hovered: false,
            hover_bg_color: None,
            hover_color: None,
            prev_bg_w: Cell::new(0.0),
            prev_bg_h: Cell::new(0.0),
            prev_bg_x: Cell::new(0.0),
            prev_bg_y: Cell::new(0.0),
            prev_paint_h: Cell::new(0.0),
            prev_bg_alpha: Cell::new(0),
            inherited_bg: None,
        }
    }

    pub fn with_size(x: f32, y: f32, width: f32, height: f32, text: &str) -> Self {
        Self {
            x, y, width, height,
            text: text.to_string(),
            color: crate::theme::get_theme().label_text_color,
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            h_align: Self::DEFAULT_H_ALIGN,
            v_align: Self::DEFAULT_V_ALIGN,
            text_direction: TextDirection::Ltr,
            multiline: false,
            elide: "none".to_string(),
            max_lines: 0,
            line_height: 0.0,
            letter_spacing: 0.0,
            auto_size: false,
            auto_width: false,
            auto_height: false,
            visible: true,
            opacity: 255,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            is_hovered: false,
            hover_bg_color: None,
            hover_color: None,
            prev_bg_w: Cell::new(0.0),
            prev_bg_h: Cell::new(0.0),
            prev_bg_x: Cell::new(0.0),
            prev_bg_y: Cell::new(0.0),
            prev_paint_h: Cell::new(0.0),
            prev_bg_alpha: Cell::new(0),
            inherited_bg: None,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        // 盒尺寸跟着文本走（仅限声明了 `wrap_content` 的轴），详见 `remeasure_content`。
        // 旧实现只在 `auto_size`（仅 `Label::new`）时按 `text.len() × 8` 粗估宽度——那是
        // **字节数**×8（一个汉字算 3 字节 ⇒ 24px，高估 3 倍），且 DSL 建出来的件一律不更新。
        self.remeasure_content();
    }

    /// 盒宽是否由内容决定：`auto_size`（两轴，[`Label::new`] 的既有语义）或 `auto_width`
    /// （DSL `width: wrap_content`）。定长/百分比/`match_parent` 的轴归布局所有，控件不得改写。
    #[inline]
    pub fn width_follows_content(&self) -> bool {
        self.auto_size || self.auto_width
    }

    /// 盒高是否由内容决定（见 [`Self::width_follows_content`]）。
    #[inline]
    pub fn height_follows_content(&self) -> bool {
        self.auto_size || self.auto_height
    }

    /// 按当前文本重算「内容驱动」的盒尺寸（`wrap_content` 轴）。
    ///
    /// 口径与布局侧 `locate::calculate_content_size_with_context` 的 Label 臂**同源**
    /// （宽 `estimate_text_width_sp`、多行高 `estimate_text_height`），因此
    /// `set_text` 之后的盒尺寸与「重新跑一遍 `locate()`」逐位相同。
    ///
    /// **为什么必须由控件自己算**：`wrap_content` 的盒尺寸只在构建期 `locate()` 里算一次，
    /// 运行期文本一变，布局层手里的还是建件时那份字面量（绑定文本根本没有字面量，只能落
    /// 100px 兜底），不会为一次 `set_text` 重跑整树布局。不在这里补算，`width` 就永远停在
    /// 建件值——表现为文字变长后越出自身盒（并盖住兄弟）、变短后盒内留一大片空白。
    ///
    /// 边界：**兄弟件的重排仍归框架的布局通道**（`layout_bindings` 触发整树重建）。本函数
    /// 只保证「本件自报的盒子 = 本件内容所需」，不移动任何兄弟（控件拿不到父布局）。
    ///
    /// 只动**声明了内容驱动的那一轴**：定宽/定高的 Label（`with_size`、`width: 200px` 等）
    /// 盒尺寸归布局所有，控件擅自改写会让同一份声明出现两套几何。
    pub fn remeasure_content(&mut self) {
        if self.width_follows_content() {
            self.width = huiyu_gui_ui::tree::locate::estimate_text_width_sp(
                &self.text,
                self.font_size,
                self.letter_spacing,
            );
        }
        // 单行盒高与文本内容无关（一行墨迹高是常量的 `font_size`），只多行需要按新的
        // 文本长度/盒宽重算行数——故这里刻意不含单行分支：那会把 `Label::new` 与
        // `height: wrap_content` 单行的既有盒高改掉，而它们本就没有「内容多少」可言。
        if self.height_follows_content() && self.multiline {
            self.height = huiyu_gui_ui::tree::locate::estimate_text_height(
                &self.text,
                self.font_size,
                self.effective_line_height(),
                self.width,
                self.max_lines,
                true,
            );
        }
    }

    pub fn get_text(&self) -> &str {
        &self.text
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_background(&mut self, color: Color) {
        self.background_color = Some(ColorStyle::Color(color));
    }

    /// 设置背景样式（纯色或渐变）。
    pub fn set_background_style(&mut self, style: ColorStyle) {
        self.background_color = Some(style);
    }

    pub fn clear_background(&mut self) {
        self.background_color = None;
    }

    /// 设置构建期注入的继承底色来源（仅在无显式 background-color 时生效，见 render 三级兜底）。
    pub fn set_inherited_bg(&mut self, src: Option<BgSource>) {
        self.inherited_bg = src;
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
        // 存量语义：`Label::new` 建的单行件盒高随字号（缺省 14 字身 / 20 盒高 = 字身 + 6）。
        // 多行交回 `remeasure_content` 按行数重算（否则这里写下的「一行高」会盖掉它）。
        if self.auto_size && !self.multiline {
            self.height = size + 6.0;
        }
        self.remeasure_content();
    }

    pub fn set_font_weight(&mut self, weight: FontWeight) {
        self.font_weight = weight;
    }

    pub fn set_h_align(&mut self, align: HAlign) {
        self.h_align = align;
    }

    /// 设置文本方向（M35）。`effective_h_align` 会据它把水平对齐折算成绘制起点，
    /// `draw_line` 会据它选择整段 shaping 路径（RTL 下逐字符绘制会破坏 bidi 重排）。
    pub fn set_text_direction(&mut self, dir: TextDirection) {
        self.text_direction = dir;
    }

    /// 把声明的水平对齐按文本方向折算成**实际绘制起点**（M35）。
    ///
    /// RTL 下 `Left` 起点在右、`Right` 起点在左（水平镜像），`Center` 不变；LTR 恒等。
    /// 这是「布局层方向属性与水平起点/对齐镜像」的文本轴落点：`h_align` 表达的是
    /// 「阅读方向上的对齐」（Left=起点侧 / Right=终点侧），方向变了起点侧就要跟着翻。
    /// 返回新枚举值而非原地改 `self.h_align`，使得 LTR/RTL 来回切换幂等、DSL 声明不被改写。
    pub fn effective_h_align(&self) -> HAlign {
        match (self.text_direction, self.h_align) {
            (TextDirection::Rtl, HAlign::Left) => HAlign::Right,
            (TextDirection::Rtl, HAlign::Right) => HAlign::Left,
            (_, align) => align,
        }
    }

    pub fn set_v_align(&mut self, align: VAlign) {
        self.v_align = align;
    }

    pub fn set_multiline(&mut self, multiline: bool) {
        self.multiline = multiline;
        if multiline && self.auto_size {
            let lines: Vec<&str> = self.text.split('\n').collect();
            self.height = (lines.len() as f32) * self.effective_line_height();
        }
        // 行高/行数变了 ⇒ 内容驱动的盒高与盒宽（字距也参与宽）都得跟上同一份重算出口。
        self.remeasure_content();
    }

    /// 设置多行行高（`line-height`）。`0.0` 复位为自动（`font_size + 4.0`）。
    pub fn set_line_height(&mut self, height: f32) {
        self.line_height = if height > 0.0 { height } else { 0.0 };
        // 行高变化直接改多行盒高（`height: wrap_content` 的多行件必须跟着走）。
        self.remeasure_content();
    }

    /// 设置字距（`letter-spacing`，逻辑像素）。
    ///
    /// 非零时渲染改为**逐字符绘制**、每字后追加该间距；同时 `wrap_content` 宽度会按
    /// 「基础字宽 + 间距 × (字符数−1)」参与布局估算（见 `locate::estimate_text_width_sp`），
    /// 保证盒宽与真实绘制一致，不会把末字裁掉。
    pub fn set_letter_spacing(&mut self, spacing: f32) {
        self.letter_spacing = spacing;
        // 字距计入估算宽（`estimate_text_width_sp`）⇒ 内容驱动的盒宽必须重算，否则末字被裁。
        self.remeasure_content();
    }

    /// 一行文本的**实际绘制宽度**：基础字宽 + 字距 × (字符数 − 1)。
    ///
    /// 与 [`Self::draw_line`] 的逐字符推进同源：每个字形后加 `letter_spacing`，
    /// 末字之后不再加（故是 `n−1` 个间隔）。字距为 0 时退化为一次整段测量。
    fn line_width_in(&self, render: &dyn huiyu_gui_graphics::render::Render, line: &str, family: &str, bold: bool) -> f32 {
        let base = render.get_text_width_font(line, self.font_size, family, bold, false);
        if self.letter_spacing.abs() < 0.01 {
            base
        } else {
            base + self.letter_spacing * line.chars().count().saturating_sub(1) as f32
        }
    }

    /// 画一行文本（含字距与 bold 阴影）。
    ///
    /// 字距为 0 时保持原「整段 `Shape::Text`」路径（零回归，且不破坏连字/kerning）；
    /// 非零时逐字符 `Shape::Text`，按实测单字宽推进，中英文混排都能对齐。
    ///
    /// **M35**：RTL 下无条件走整段路径——逐字符 shaping 会把每个字符切成独立段落，
    /// cosmic-text 的 `BidiInfo` 失去段落上下文，连字/方向反转全部失效。RTL 牺牲字距
    /// 换正确的 bidi 成形（字距仍计入 `line_width_in` 的对齐基准，故起点不偏）。
    fn draw_line(
        &self,
        render: &mut dyn huiyu_gui_graphics::render::Render,
        x: f32,
        y: f32,
        line: &str,
        color: Color,
    ) {
        use huiyu_gui_ui::style::font::Font;
        let theme = crate::theme::get_theme();
        let bold = matches!(self.font_weight, FontWeight::Bold);
        let fill = |c: Color| DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c)));

        // RTL 强制整段：bidi 分段需要完整段落上下文，逐字符送 shaping 会丢失方向。
        if self.letter_spacing.abs() < 0.01 || self.text_direction.is_rtl() {
            if bold {
                let shadow = Color::rgba(color.red / 2, color.green / 2, color.blue / 2, self.opacity / 2);
                let t = Text::new((x + 1.0) as i32, (y + 1.0) as i32, line.to_string())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                render.draw_shape(Shape::Text(ShapeAttr(t, fill(shadow))));
            }
            let t = Text::new(x as i32, y as i32, line.to_string())
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            render.draw_shape(Shape::Text(ShapeAttr(t, fill(color))));
            return;
        }

        let shadow = Color::rgba(color.red / 2, color.green / 2, color.blue / 2, self.opacity / 2);
        let mut cx = x;
        for ch in line.chars() {
            let s = ch.to_string();
            if bold {
                let t = Text::new((cx + 1.0) as i32, (y + 1.0) as i32, s.clone())
                    .with_font(Font::new(theme.font_family.clone(), self.font_size));
                render.draw_shape(Shape::Text(ShapeAttr(t, fill(shadow))));
            }
            let t = Text::new(cx as i32, y as i32, s.clone())
                .with_font(Font::new(theme.font_family.clone(), self.font_size));
            render.draw_shape(Shape::Text(ShapeAttr(t, fill(color))));
            cx += render.get_text_width_font(&s, self.font_size, &theme.font_family, bold, false)
                + self.letter_spacing;
        }
    }

    /// 实际生效的多行行高：显式 `line_height > 0` 用之，否则回退 `font_size + 4.0`。
    /// **布局估算侧（`locate::calculate_content_size_with_width`）必须与此完全一致**，
    /// 否则 wrap_content 盒高与渲染行数分叉，多行文字会溢出或留空。
    pub fn effective_line_height(&self) -> f32 {
        if self.line_height > 0.0 { self.line_height } else { self.font_size + 4.0 }
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    // ========== C8（Roadmap M101·G0 取证暴露）：动态文本能否免掉「整帧重画」的判据 ==========

    /// Label 文本增量渲染旋钮句柄（**已固化恒开**，原 `HYGUI_LABEL_TEXT_INCR` 环境变量删除）。
    ///
    /// 用 [`huiyu_gui_common::knob::TriKnob`] 的固定档而不是布尔常量：残影类改动仍需要在**同一进程**
    /// 里来回切档做截图 / 日志对照（Roadmap §6.1 的同页 A/B 口径），常驻单测靠它不依赖环境变量。
    pub(crate) fn label_text_incr_knob() -> &'static huiyu_gui_common::knob::TriKnob {
        static KNOB: huiyu_gui_common::knob::TriKnob =
            huiyu_gui_common::knob::TriKnob::fixed(true);
        &KNOB
    }

    /// 取 `text` 在本件字体条件下的**渲染侧实测宽**（整段优先，已预热的 ASCII 走单字符求和）。
    /// 字体族必须与绘制同源；`None` 表示缓存不足以安全估计。
    fn measured_line_width(&self, text: &str) -> Option<f32> {
        if text.is_empty() {
            return None;
        }
        let family = crate::theme::get_theme().font_family.clone();
        let bold = matches!(self.font_weight, FontWeight::Bold);
        text_ink_memo::get(&family, self.font_size, self.letter_spacing, bold, text)
    }

    /// 单行文本宽度的**保守上界**（逻辑像素）：每字符一律按 1.0em 计，再加正字距。
    ///
    /// ⚠ 这**不是**第二份布局估算（估算是 `locate::estimate_text_width`：CJK 1.0em、其余 0.75em，
    /// 目标是贴近真实）。本函数要的是**界**：判「文字会不会溢出自身盒」时宁可高估——高估只是
    /// 多走一次全量帧（慢一点），低估就是残影（错画面）。故 ASCII 也按 1.0em，且**绝不得**拿去
    /// 参与布局尺寸计算。
    ///
    fn pessimistic_line_width_upper(text: &str, font_size: f32, letter_spacing: f32) -> f32 {
        let n = text.chars().count() as f32;
        n * font_size + letter_spacing.max(0.0) * (n - 1.0).max(0.0)
    }

    /// 预测文本改成 `new_text` 后本件的内容驱动盒尺寸 `(width, height)`。
    /// 与 [`Self::remeasure_content`] 同源口径，但不改动 `self`（判据在写入前询问）。
    fn predicted_content_size(&self, new_text: &str) -> (f32, f32) {
        let mut w = self.width;
        let mut h = self.height;
        if self.width_follows_content() {
            w = huiyu_gui_ui::tree::locate::estimate_text_width_sp(
                new_text,
                self.font_size,
                self.letter_spacing,
            );
        }
        if self.height_follows_content() && self.multiline {
            h = huiyu_gui_ui::tree::locate::estimate_text_height(
                new_text,
                self.font_size,
                self.effective_line_height(),
                w,
                self.max_lines,
                true,
            );
        }
        (w, h)
    }

    /// 预测 `new_text` 渲染时的自身盒裁剪足迹（像素整点 `(x, y, w, h)`，与 [`Self::clip_box`] 同口径）。
    ///
    /// - `width_upper = true`：横向按「实测宽上界」估（`max(预测盒宽, 实测上界 + 2)`），供注册表检查
    ///   是否与 z-order 更后的兄弟相交——宁可估大（多走一次全量）不可估小（漏擦/盖住兄弟）。
    /// - `width_upper = false`：横向取最小可能裁剪宽（= 预测盒宽；实际裁剪宽 `≥` 它），
    ///   供 C8 检查「本帧足迹是否完整包含上一帧足迹」——取小是保守方向（漏包含 ⇒ 全量）。
    ///
    /// 纵向不依赖实测宽，按与 `clip_box` 相同的公式精确计算。
    fn predicted_clip_footprint(
        &self,
        new_text: &str,
        new_w: f32,
        new_h: f32,
        width_upper: bool,
    ) -> Option<(f32, f32, f32, f32)> {
        if new_w <= 0.0 || new_h <= 0.0 {
            return None;
        }
        let clip_w = if !self.width_follows_content() {
            new_w
        } else if self.multiline {
            new_w.max(2.0)
        } else if !width_upper {
            // 内容驱动单行：实际裁剪宽 = max(盒宽, 实测宽) + 2（见 `clip_box`），
            // 其**确定性下界** = 盒宽 + 2（实测宽再多也不会低于盒宽）。
            new_w + 2.0
        } else {
            let measured = if new_text.is_empty() {
                0.0
            } else {
                self.measured_line_width(new_text)
                    .or_else(|| {
                        // 整段含未预热字符时，已预热字符仍用实测宽、只对未预热字符按 1.0em 保守，
                        // 避免长文本里已知的窄 ASCII 字符被整串悲观上界放大成假重叠（误判全量）。
                        let family = crate::theme::get_theme().font_family.clone();
                        let bold = matches!(self.font_weight, FontWeight::Bold);
                        text_ink_memo::upper_bound_with_partial(
                            &family, self.font_size, self.letter_spacing, bold, new_text,
                        )
                    })
                    .unwrap_or_else(|| {
                        Self::pessimistic_line_width_upper(new_text, self.font_size, self.letter_spacing)
                    })
            };
            new_w.max(measured) + 2.0
        };
        let clip_h = if self.multiline {
            new_h
        } else if new_text.contains('\n') {
            new_h.max(new_text.split('\n').count() as f32 * self.effective_line_height())
        } else {
            new_h.max(self.font_size + 2.0)
        };
        let x0 = self.x.floor();
        let y0 = self.y.floor();
        Some((x0, y0, (self.x + clip_w).ceil() - x0, (self.y + clip_h).ceil() - y0))
    }

    /// **C8 判据（框架唯一出口）**：本件文本改成 `new_text` 后，增量帧能否自擦净上一帧像素。
    ///
    /// `true` ⇒ 仍需 `needs_full_render`（整帧 clear + 整树重画）；`false` ⇒ 只标脏本件走增量
    /// （注册表侧还要用 [`Self::text_change_footprint`] 确认新足迹不与 z-order 更后的兄弟相交）。
    ///
    /// 为什么只查「上一帧足迹是否被本帧足迹完整包含」：
    /// - [`Label::render`] 把底色矩形与擦除条带都画在自身盒裁剪矩形（[`Self::clip_box`]）里，
    ///   且覆盖**整块**裁剪足迹（含单行字形下伸的 `font_size + 2` 余量与 `wrap_content`
    ///   宽度的实测余量）。旧足迹 ⊂ 新足迹时，本帧不透明底把旧像素整块盖掉再按新文本重画，
    ///   与「清屏后整树重画」逐像素相同。
    /// - 旧足迹 ⊄ 新足迹（文本变短导致 `wrap_content` 盒/裁剪收缩、多行行数减少导致盒高变矮等）
    ///   ⇒ 新裁剪区之外会残留旧像素，只有整帧 clear 能擦掉，必须全量。
    /// - 新增下缘/宽度余量是否压到兄弟件，不在这里判（控件拿不到兄弟几何），由注册表检查。
    pub fn text_change_needs_full_render(&self, new_text: &str) -> bool {
        // 回退档：一律全量，与改造前逐位同语义。
        if !Self::label_text_incr_knob().get() {
            return true;
        }
        // ① 上一帧没铺过不透明的擦除底 ⇒ 盖不住旧字形（半透明底 + 抗锯齿外缘会逐次叠印）。
        if self.prev_bg_alpha.get() != 255 {
            return true;
        }
        // ② 预测的新几何未布局（宽/高为 0）⇒ 无裁剪足迹可言，保守全量。
        let (new_w, new_h) = self.predicted_content_size(new_text);
        if new_w <= 0.0 || new_h <= 0.0 {
            return true;
        }
        // 单行未截断且含显式换行：渲染器原样折行，纵向足迹按段数扩张（可能大段伸出盒外），
        // 与单行版式语义不一致，保守整帧。
        let constrained = {
            use crate::component::widget::text_overflow::Elide;
            Elide::from_str(&self.elide).is_active() || self.max_lines > 0
        };
        if !self.multiline && !constrained && new_text.contains('\n') {
            return true;
        }
        // ③ 上一帧足迹必须完整落在本帧（最小可能）足迹内，否则旧像素留在新裁剪区之外擦不到。
        let Some(new_min) = self.predicted_clip_footprint(new_text, new_w, new_h, false) else {
            return true;
        };
        let prev_x = self.prev_bg_x.get();
        let prev_y = self.prev_bg_y.get();
        let prev_w = self.prev_bg_w.get();
        let prev_h = self.prev_bg_h.get();
        if prev_w > 0.0 && prev_h > 0.0 {
            const EPS: f32 = 0.5;
            if prev_x < new_min.0 - EPS
                || prev_y < new_min.1 - EPS
                || prev_x + prev_w > new_min.0 + new_min.2 + EPS
                || prev_y + prev_h > new_min.1 + new_min.3 + EPS
            {
                return true;
            }
        }
        false
    }

    /// C8 放行增量后，本帧 `Label::render` 实际会涂到的裁剪足迹（预测，横向取实测上界）。
    /// 注册表据此检查是否与 z-order 更后的兄弟件相交：重叠 ⇒ 增量只重画本件会盖住兄弟，
    /// 必须退回全量帧由整树按声明顺序重新合成。
    pub(crate) fn text_change_footprint(&self, new_text: &str) -> Option<(f32, f32, f32, f32)> {
        let (new_w, new_h) = self.predicted_content_size(new_text);
        self.predicted_clip_footprint(new_text, new_w, new_h, true)
    }
}

impl Label {
    /// **自身盒裁剪矩形**（逻辑像素）：本件所有绘制（底色 / 擦除条带 / 边框 / 字形）
    /// 一律收在这里。`None` = 尚未布局（宽或高 ≤ 0）。
    ///
    /// 为什么必须裁：文本比盒宽时 [`Self::render_singleline`] 把整段原样交给渲染器
    ///（未声明 `elide` 的存量语义），旧实现的底色还取 `max(盒宽, 实测字宽 + 2)`——
    /// 两者都会画到**兄弟件**的像素上。增量帧不重画兄弟件，那一片就被本件的字压住了；
    /// 只有裁在自身盒内，才能保证「本件画的像素都归本件」（也是 C8 判据的前提）。
    ///
    /// 两条放宽，都是为了**不改变既有的盒-字关系**：
    /// - 横向宽取「盒宽 ∪ 实测字宽 + 2」，**仅当盒宽是内容驱动**（`wrap_content`）时生效：
    ///   布局层按 `estimate_text_width`（ASCII 0.75em）估宽，真实字形常更宽，若硬裁到估算宽
    ///   会把 `wrap_content` 的末字切掉。定宽盒（`width: 200px`）仍按声明值裁——那正是
    ///   本件的盒边界。
    /// - 纵向对单行放宽到至少一个字身 + 2（含 `\n` 时按段数 × 行高）：布局臂给
    ///   `height: wrap_content` 单行 Label 的盒高就是一个 `font_size`，而字形盒还带下伸部
    ///   与抗锯齿外缘——那是排版盒与字形盒的存量口径差，不该由裁剪来「修正」（否则 `g/p/y`
    ///   的下半截被切掉）。多行按盒高硬裁：越盒的行就是压到下一个兄弟身上。
    fn clip_box(&self, measured_w: f32) -> Option<(f32, f32, f32, f32)> {
        if self.width <= 0.0 || self.height <= 0.0 {
            return None;
        }
        let w = if self.width_follows_content() {
            if self.multiline {
                self.width.max(2.0)
            } else {
                // 内容驱动单行：实测宽可能大于估算宽（ASCII 0.75em 估算偏窄），两者取大再留 2px
                // 抗锯齿余量。刻意把 +2 提到 max 之外：裁剪足迹的下界因此只由布局估算宽决定
                //（= width + 2），C8 才能对「等长文本变化」给出确定性包含判断。
                self.width.max(measured_w) + 2.0
            }
        } else {
            self.width
        };
        let h = if self.multiline {
            self.height
        } else if self.text.contains('\n') {
            self.height
                .max(self.text.split('\n').count() as f32 * self.effective_line_height())
        } else {
            self.height.max(self.font_size + 2.0)
        };
        // 左/上向下取整、右/下向上取整：与全文件既有的 `as i32` 截断相比不丢小数像素列。
        let x0 = self.x.floor();
        let y0 = self.y.floor();
        Some((x0, y0, (self.x + w).ceil() - x0, (self.y + h).ceil() - y0))
    }

    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        
        if !self.visible {
            tracing::debug!("Label not visible, skipping");
            return;
        }
        
        // 与 `Button::render` 同口径带上 view/window 归属（详见其注释）。
        tracing::debug!("Label::render called: {} x={}, y={}, w={}, h={}, text='{}'", 
                       crate::ui::widget_factory::render_scope_tag(),
                       self.x, self.y, self.width, self.height, self.text);

        let _theme = crate::theme::get_theme();

        let actual_border_width = self.border_width.unwrap_or(0.0);
        let has_border = actual_border_width > 0.0;
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        // 字号 / 字重与真实绘制同族的测量上下文：背景宽度、擦除条带与自身盒裁剪都读它。
        let fam = _theme.font_family.clone();
        let bold = matches!(self.font_weight, FontWeight::Bold);
        // 单行文本的**真实绘制宽度**（多行已按盒宽软换行、逐行必不越盒 ⇒ 不需要）。
        let measured_w = if self.multiline || self.text.is_empty() {
            0.0
        } else {
            let ink = self.line_width_in(&*render, &self.text, &fam, bold);
            // 实测宽落盘：同时记整段与单字符，后者让时钟的「下一秒新字符串」也能安全估计。
            let chars: Vec<(char, f32)> = self.text.chars().map(|ch| {
                let one: String = ch.to_string();
                (ch, render.get_text_width_font(&one, self.font_size, &fam, bold, false))
            }).collect();
            text_ink_memo::put(
                &fam, self.font_size, self.letter_spacing, bold, &self.text, ink, &chars,
            );
            ink
        };
        // 自身盒裁剪（口径见 [`Self::clip_box`]）：后续底色/边框/字形的每一笔都在它里面。
        let clip = self.clip_box(measured_w);
        if let Some((cx, cy, cw, ch)) = clip {
            render.push_clip_f32(cx, cy, cw, ch);
        }

        // 始终绘制背景矩形：增量渲染时旧文字像素需被覆盖，否则文本变化会产生重叠残影。
        // 无显式 background_color 时使用 theme.surface_color（浅色主题为白色），与大多数父容器一致。
        {
            // 三级兜底解析底色来源：显式 background-color > 构建期注入的继承纯色祖先 > 主题 surface。
            // 继承来源为主题变体时动态读取当前主题色（不破坏运行时换肤），为字面色时直接使用烘焙值。
            let resolved_inherited = match self.inherited_bg {
                Some(BgSource::Explicit(c)) => Some(ColorStyle::Color(c)),
                Some(BgSource::ThemeBackground) => Some(ColorStyle::Color(_theme.background_color)),
                Some(BgSource::ThemeSurface) => Some(ColorStyle::Color(_theme.surface_color)),
                // 浮层宿主注入的面板底色来源：动态读主题量，与宿主本体那笔填充同源
                Some(BgSource::ThemeDialogBg) => Some(ColorStyle::Color(_theme.dialog_bg_color)),
                None => None,
            };
            // 底色 ColorStyle：显式 background-color > 继承纯色。显式若为渐变则原样透传
            // （不参与 opacity/悬停增亮的单色算术）。
            let base: Option<ColorStyle> = self.background_color.clone().or(resolved_inherited);
            let bg_style: ColorStyle = if self.is_hovered {
                if let Some(ref hover_bg) = self.hover_bg_color {
                    // hover 显式背景：支持纯色/渐变；按原语义纯色不叠加 opacity。
                    let fb = base.clone().unwrap_or(ColorStyle::Color(_theme.surface_color));
                    crate::ui::gradient_util::resolve_paint(Some(hover_bg), fb.unwrap_or_color(_theme.surface_color))
                } else {
                    match &base {
                        Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(
                            (c.red as f32 * 1.1).min(255.0) as u8,
                            (c.green as f32 * 1.1).min(255.0) as u8,
                            (c.blue as f32 * 1.1).min(255.0) as u8,
                            ((c.alpha as u16 * self.opacity as u16) / 255) as u8,
                        )),
                        Some(cs) => cs.clone(),
                        None => ColorStyle::Color(_theme.surface_color),
                    }
                }
            } else {
                match &base {
                    // 背景 alpha 需同时尊重颜色自带 alpha（如 #rrggbbaa / transparent）与控件 opacity，
                    // 二者相乘。旧实现直接用 opacity 覆盖 alpha，会把 transparent（alpha=0）
                    // 变成不透明黑，导致 background-color: transparent 不生效。
                    Some(ColorStyle::Color(c)) => ColorStyle::Color(Color::rgba(
                        c.red,
                        c.green,
                        c.blue,
                        ((c.alpha as u16 * self.opacity as u16) / 255) as u8,
                    )),
                    Some(cs) => cs.clone(),
                    None => ColorStyle::Color(_theme.surface_color),
                }
            };
            // 擦除条带用代表纯色（渐变取其首色标），与背景色一致方可无缝擦除。
            let bg_color = bg_style.unwrap_or_color(_theme.surface_color);
            // 本帧擦除/底色足迹（像素整点 `(x, y, w, h)`）：已布局时就是 `clip` 自身盒裁剪矩形——
            // 它已含单行纵向 `font_size + 2` 与 `wrap_content` 横向实测余量，底色与擦除条带
            // **必须画满整块足迹**：单行 `height: wrap_content` 的字形墨迹会伸到盒底以下 1~2px，
            // 只按声明盒高铺底会在增量帧擦不净旧字形底缘（残影）；铺满后「旧足迹 ⊂ 新足迹」
            // 即与整帧 clear+重画逐像素一致（C8 判据见 `text_change_needs_full_render`）。
            // 未布局（无从裁剪）时退回旧口径 max(盒宽, 实测字宽 + 2)，逐位零回归。
            let (er_x, er_y, er_w, er_h) = match clip {
                Some((cx, cy, cw, ch)) => (cx, cy, cw, ch),
                None => {
                    let draw_w = if self.text.is_empty() || self.multiline {
                        // 多行 Label：文本已按 self.width 软换行，每行都不超控件宽度，背景宽度直接取控件宽度。
                        self.width
                    } else {
                        // 含字距的真实绘制宽度（否则带 letter-spacing 时背景/擦除条带会短一截）
                        self.width.max(measured_w + 2.0)
                    };
                    let x0 = self.x.floor();
                    let y0 = self.y.floor();
                    (x0, y0, (self.x + draw_w).ceil() - x0, (self.y + self.height).ceil() - y0)
                }
            };
            // 动态文本变短时，上一帧更长文字画在 [本帧右界, 上一帧右界] 的像素不会被本帧背景覆盖 → 残留重影(毛刺)。
            // 两处关键修正：
            //  (1) 背景矩形与擦除条带共用同一整数右边界 bg_right（均由整点足迹算出），避免两矩形之间
            //      因小数截断差 1px 留下一竖线旧字毛刺。
            //  (2) 擦除条带用【本控件自身背景色 bg_color】而非 theme.surface_color：残留像素本就画在本控件
            //      背景之上，同色擦除才无缝；自定义背景与 surface_color 不一致时用 surface_color 会留下色差条。
            let bg_x = er_x as i32;
            let bg_y = er_y as i32;
            let bg_h = er_h as i32;
            let draw_w_i = er_w as i32;
            let bg_right = bg_x + draw_w_i; // 本帧背景覆盖 [bg_x, bg_right)
            let prev_w = self.prev_bg_w.get();
            let prev_h = self.prev_bg_h.get();
            let prev_x = self.prev_bg_x.get();
            let prev_right = (prev_x + prev_w).ceil() as i32;
            // 【冗余铺底消除】父容器本帧刚把整块内容区铺成与本条目底色**同色**的不透明
            // 纯色底，且这条带（含为擦除旧文字准备的 [bg_right, prev_right) 区段）此后
            // 没被任何兄弟染指 → 下面两笔填充写入的颜色与「什么都不画」逐像素相同，
            // 可以整块跳过。实测 raster 相耗时与「整视口铺底遍数」成正比，文本页滚动
            // 时这一遍正好等于又铺了一整个视口，是滚动帧光栅化的主要重复开销。
            // 判据与登记由 scrollview::child_coat_may_skip 逐帧核对：无论是否跳过都要
            // 登记本条带，因为文字仍画在这里——后续与它重叠的兄弟据此不能再省。
            let area_x0 = er_x;
            let area_y0 = er_y;
            let mut area_x1 = bg_right as f32;
            let area_y1 = (er_y + er_h) as f32;
            if prev_w > 0.0 && prev_h > 0.0 && prev_right > bg_right {
                // 只把本帧真正要擦的右侧条带并进来（与下面 strip_rect 的几何同源）。
                // 不能把上一帧的 y 并进来：滚动帧里本件位置已变，上一帧坐标是陈旧值，
                // 并进来会把相邻行的条带算成重叠、白白丢掉 ChildCoat 跳过。
                area_x1 = area_x1.max(prev_right as f32);
            }
            let skip_bg = matches!(&bg_style, ColorStyle::Color(_))
                && crate::component::widget::scrollview::child_coat_may_skip(
                    (area_x0, area_y0, area_x1, area_y1),
                    bg_color,
                );
            if !skip_bg && prev_right > bg_right && prev_h > 0.0 {
                let strip_rect = Rectangle::new(bg_right, bg_y, prev_right - bg_right, bg_h);
                let strip_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(strip_rect, strip_attr)));
            }
            // C8 记账（与上面那笔同源）：把本帧**实际**铺底的整点足迹、底色 alpha 与「还没画字时
            // 的墨迹高（0）」落盘。之所以在此记而不是在 `text_change_needs_full_render` 里现算：
            // 底色走的是「显式 background-color > 继承祖先 > 主题 surface」三级兜底再乘 `opacity`，
            // 判据里重算一份就是第二处实现（迟早与这里漂移）。
            self.prev_bg_w.set(er_w);
            self.prev_bg_h.set(er_h);
            self.prev_bg_x.set(er_x);
            self.prev_bg_y.set(er_y);
            self.prev_bg_alpha.set(bg_color.alpha);
            self.prev_paint_h.set(0.0);
            if !skip_bg {
                let bg_rect = if radius > 0.0 {
                    let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                    Rectangle::new_with_radius(bg_x, bg_y, draw_w_i, bg_h, rounded_radius)
                } else {
                    Rectangle::new(bg_x, bg_y, draw_w_i, bg_h)
                };
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(bg_style));
                render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));
            }
        }

        if has_border {
            // 边框支持纯色与 linear-gradient 渐变（border-color 为 Option<String>）。
            let border_style = crate::ui::gradient_util::resolve_paint(
                self.border_color.as_ref(), Color::rgba(80, 80, 90, 255));

            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let border_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_attr)));
            } else {
                match border_style {
                    ColorStyle::Color(border_color) => {
                        let border_attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

                        let top_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(top_rect, border_attr.clone())));

                        let bottom_rect = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_rect, border_attr.clone())));

                        let left_rect = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(left_rect, border_attr.clone())));

                        let right_rect = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(right_rect, border_attr)));
                    }
                    // 渐变边框：四矩形各自渐变会割裂，改走一次描边（后端按矩形包围盒计算端点）。
                    ColorStyle::Gradient(_) => {
                        let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                        let border_attr = DrawAttr::new()
                            .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_attr)));
                    }
                    ColorStyle::None => {}
                }
            }
        }

        if self.text.is_empty() {
            if clip.is_some() {
                render.pop_clip();
            }
            return;
        }

        let color_with_opacity = if self.is_hovered {
            if let Some(ref hover_c) = self.hover_color {
                parse_color(hover_c).map(|c| Color::rgba(c.red, c.green, c.blue, self.opacity))
                    .unwrap_or_else(|| Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity))
            } else {
                Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity)
            }
        } else {
            Color::rgba(self.color.red, self.color.green, self.color.blue, self.opacity)
        };

        if self.multiline {
            self.render_multiline(render, color_with_opacity);
        } else {
            self.render_singleline(render, color_with_opacity);
        }
        // 与顶部 `push_clip_f32` 严格配对：底色 / 边框 / 字形三段一次收口（含上面那个
        // 空文本早退分支，见那里的 pop）。
        if clip.is_some() {
            render.pop_clip();
        }
    }

    fn render_singleline(&self, render: &mut dyn huiyu_gui_graphics::render::Render, color: Color) {
        use crate::component::widget::text_overflow::{self, Elide};
        let theme = crate::theme::get_theme();

        // 仅当声明了 elide（非 none）或 max-lines>0 时才按控件宽度截断；否则保持既有
        // 「整段单行、允许溢出」语义（含 \n 的原样交给渲染器），零回归。
        let mode = Elide::from_str(&self.elide);
        let constrained = mode.is_active() || self.max_lines > 0;
        let shown = if constrained {
            text_overflow::wrap_and_elide(render, &self.text, self.font_size, self.width.max(1.0), Some(1), mode)
                .into_iter()
                .next()
                .unwrap_or_default()
        } else {
            self.text.clone()
        };

        // 宽度含字距（advice §8）：对齐基准必须用「真实绘制宽度」，否则居中/右对齐会偏。
        let fam = theme.font_family.clone();
        let bold = matches!(self.font_weight, FontWeight::Bold);
        let text_width = self.line_width_in(&*render, &shown, &fam, bold);
        let text_height = self.font_size;

        // M35：RTL 下起点侧镜像（Left↔Right），字体实测宽度与方向无关，故仅换起点公式。
        let text_x = match self.effective_h_align() {
            HAlign::Left => self.x,
            HAlign::Center => self.x + (self.width - text_width) / 2.0,
            HAlign::Right => self.x + self.width - text_width,
        };

        let text_y = match self.v_align {
            VAlign::Top => self.y,
            VAlign::Center => self.y + (self.height - text_height) / 2.0,
            VAlign::Bottom => self.y + self.height - text_height,
        };

        // C8 记账：单行墨迹高度 = 字号（bold 另有一笔 +1px 阴影）；未截断而文本内含 `\n` 时
        // 渲染器会原样折行，按段数 × 行高记（宁可记多，否则 `text_change_needs_full_render`
        // 会低估上一帧足迹、把盒外那几行的残留留在画面上）。
        let ink_h = if !constrained && self.text.contains('\n') {
            self.text.split('\n').count() as f32 * self.effective_line_height()
        } else {
            self.font_size + 1.0
        };
        self.prev_paint_h.set(ink_h);

        self.draw_line(render, text_x, text_y, &shown, color);
    }

    fn render_multiline(&self, render: &mut dyn huiyu_gui_graphics::render::Render, color: Color) {
        use crate::component::widget::text_overflow::{self, Elide};
        let theme = crate::theme::get_theme();

        // 按显式换行符 \n 分段、再逐段按控件宽度做字符级软换行——算法与 `text_overflow::wrap_and_elide`
        // 同源（已下沉为共享实现，六件一致）。：在此叠加 `elide` 省略号与 `max-lines` 行数上限。
        let mode = Elide::from_str(&self.elide);
        let max_lines = if self.max_lines > 0 { Some(self.max_lines) } else { None };
        let lines = text_overflow::wrap_and_elide(render, &self.text, self.font_size, self.width.max(1.0), max_lines, mode);
        let line_height = self.effective_line_height();
        let total_text_height = lines.len() as f32 * line_height;

        // 多行块在其定高盒内**一律贴顶起排**（等价 Top），不跟随 v_align（默认 Center）。
        // 原因：多行 Label 的 `wrap_content` 盒高由布局侧按启发式估算（estimate_text_width）
        // 的行数决定，而渲染侧按真实字体度量逐字软换行，两者行数常有 ±1 行偏差。若仍按
        // Center 在盒内垂直居中，这个偏差会被转化为「首行相对盒顶的位移」——估算偏高时文字
        // 整体下沉、偏低时整体上顶，于是同一列表里各卡片「标题↔描述副标题」的竖向间距忽宽
        // 忽窄（launcher 卡片现象）。段落语义上自上而下生长，贴顶后首行与前一个兄弟的间距
        // 恒等于容器 space，与盒高估准与否无关。单行 Label 仍保留 Center 默认，不受影响。
        let _ = total_text_height; // 贴顶后不再需要按盒高回算起始 y，保留仅供调试参考
        let _ = self.v_align;
        let start_y = self.y;
        // C8 记账：多行墨迹 = 实际渲染行数 × 行高（再 +1px 容抗锯齿）。必须用渲染侧的
        // `lines`、不能用估算侧的行数，否则记的就不是「上一帧真画了多少」。
        self.prev_paint_h.set(lines.len() as f32 * line_height + 1.0);

        let fam = theme.font_family.clone();
        let bold = matches!(self.font_weight, FontWeight::Bold);
        for (i, line) in lines.iter().enumerate() {
            let line_y = start_y + (i as f32) * line_height;
            let line_width = self.line_width_in(&*render, line.as_str(), &fam, bold);

            let text_x = match self.effective_h_align() {
                HAlign::Left => self.x,
                HAlign::Center => self.x + (self.width - line_width) / 2.0,
                HAlign::Right => self.x + self.width - line_width,
            };

            self.draw_line(render, text_x, line_y, line, color);
        }
    }
}

impl Label {
    pub fn title(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(24.0);
        label.set_font_weight(FontWeight::Bold);
        label.set_color(Color::rgba(255, 255, 255, 255));
        label
    }

    pub fn subtitle(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(16.0);
        label.set_color(Color::rgba(200, 200, 200, 255));
        label
    }

    pub fn body(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(14.0);
        label.set_color(Color::rgba(220, 220, 220, 255));
        label
    }

    pub fn hint(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(12.0);
        label.set_color(Color::rgba(150, 150, 160, 255));
        label
    }

    pub fn error(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 100, 100, 255));
        label
    }

    pub fn success(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 250, 100, 255));
        label
    }

    pub fn warning(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 200, 100, 255));
        label
    }

    pub fn highlight(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 150, 250, 255));
        label
    }
}

impl Widget for Label {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        Label::render(self, render);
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
        // `text` 必须先于派生宏的字段直写拦截：宏给 `String` 字段生成的只是
        // `self.text = value.to_string()`，而内容驱动轴（`wrap_content`）的盒尺寸
        // 必须在改文本后重算（见 [`Label::remeasure_content`]）——只有 `set_text` 做这件事。
        // 漏了这一手，DSL `text: {{字段}}` 这条绑定腿就还是「只改文本不改宽度」。
        if attr_name == "text" {
            self.set_text(value);
            return;
        }
        // 先交派生宏按字段类型自动回填（覆盖 text/color/font-size/background-color/border-* 等全部可解析字段），
        // 未识别的再走公共兜底（width/height 经 set_size）。
        if self.set_bound_attr(attr_name, value) {
            // 字形度量类属性一变，内容驱动的盒尺寸就得跟着重算（与 `set_text` 同一出口）。
            // 派生宏是字段直写，不会经过 `set_font_size` / `set_letter_spacing` 这类 setter。
            if matches!(
                attr_name,
                "font-size" | "font_size"
                    | "letter-spacing" | "letter_spacing"
                    | "line-height" | "line_height"
                    | "max-lines" | "max_lines"
                    | "multiline"
            ) {
                self.remeasure_content();
            }
            return;
        }
        // 对齐三属性必须在这里补一手：`h_align`/`v_align` 是自定义枚举，不在 `BindableWidget`
        // 的类型白名单内（见宏里 `_ => continue`），派生宏**不会**为它们生成绑定臂。DSL 静态腿
        // 由工厂臂经 `effective_h_align`/`effective_v_align` 接线，但运行期 `{{}}` 绑定只会走到
        // 本函数——不补这一段，`h-align: "{{align}}"` 就是「登记了却无人读」的静默失效属性。
        // 词表与静态腿严格同源（`gravity_axes` + `*_align::from_keyword`），此处不再各写一份 match。
        match attr_name {
            "h-align" | "h_align" => {
                if let Some(align) = HAlign::from_keyword(value) {
                    self.h_align = align;
                    return;
                }
            }
            "v-align" | "v_align" => {
                if let Some(align) = VAlign::from_keyword(value) {
                    self.v_align = align;
                    return;
                }
            }
            // M35 文本方向：`#[bind(skip)]` 不在派生宏白名单内，运行期 `{{}}` 绑定只走本腿。
            // 不可识别值由 `from_keyword` 回落 Ltr（不猜方向）。
            "text-direction" | "text_direction" => {
                self.text_direction = TextDirection::from_keyword(value);
                return;
            }
            // 双轴简写：只改写被声明到的那一轴，未声明的轴保持原值（与 `gravity_pair` 的
            // 「简写不把另一轴拽回 left/top」语义一致）。不可识别方位词按未声明处理。
            "gravity" | "align" => {
                let (h, v) = huiyu_gui_ui::tree::locate::gravity_axes(value);
                if let Some(kw) = h {
                    if let Some(align) = HAlign::from_keyword(&kw) {
                        self.h_align = align;
                    }
                }
                if let Some(kw) = v {
                    if let Some(align) = VAlign::from_keyword(&kw) {
                        self.v_align = align;
                    }
                }
                return;
            }
            _ => {}
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `line-height` 缺省（0.0）回退 `font_size + 4.0`；显式值优先；复位/负值仍回退自动。
    /// 渲染侧（render_multiline）与布局估算侧（locate 按此同源取值）共用本判据，
    /// 故此断言同时钉住「盒高与渲染行数不分叉」的口径一致性。
    #[test]
    fn effective_line_height_falls_back_to_font_size() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_font_size(14.0);
        assert_eq!(label.effective_line_height(), 18.0, "缺省应为 font_size + 4.0");

        label.set_line_height(24.0);
        assert_eq!(label.effective_line_height(), 24.0, "显式 line-height 应生效");

        // 复位为自动
        label.set_line_height(0.0);
        assert_eq!(label.effective_line_height(), 18.0, "0 应复位为自动");

        // 负值当作未设置（防御异常输入不把行高压成负数）
        label.set_line_height(-5.0);
        assert_eq!(label.effective_line_height(), 18.0, "负值应回落自动");
    }

    /// 运行期 `{{}}` 绑定经 set_attr → BindableWidget 的 f32 分支写入 line_height，
    /// 验证 `line-height` 与 `line_height` 两种写法都能命中字段（与 DSL 静态属性名一致）。
    #[test]
    fn set_attr_binds_line_height_both_spellings() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_font_size(12.0);
        label.set_attr("line-height", "20px");
        assert_eq!(label.line_height, 20.0);
        assert_eq!(label.effective_line_height(), 20.0);

        label.set_attr("line_height", "26");
        assert_eq!(label.effective_line_height(), 26.0, "下划线写法同样命中");
    }

    /// 方位词解析：命中词表、大小写/首尾空白不敏感；**不可识别绝不猜一个方位**（返 None），
    /// 否则同一拼错在文本轴与布局轴会各猜一个方向，导致盒与字错位。
    #[test]
    fn align_keyword_parser_covers_vocab_and_rejects_guessing() {
        assert_eq!(HAlign::from_keyword("left"), Some(HAlign::Left));
        assert_eq!(HAlign::from_keyword(" CENTER "), Some(HAlign::Center));
        assert_eq!(HAlign::from_keyword("Right"), Some(HAlign::Right));
        // 垂直轴末侧关键字是 bottom，不是 right；两轴词表不互通
        assert_eq!(VAlign::from_keyword("bottom"), Some(VAlign::Bottom));
        assert_eq!(VAlign::from_keyword("Top"), Some(VAlign::Top));
        assert_eq!(VAlign::from_keyword("right"), None, "水平词不应被垂直轴吃下");
        // 拼错/缺词一律 None，交调用方按自有缺省兜底
        assert_eq!(HAlign::from_keyword("middle"), None);
        assert_eq!(HAlign::from_keyword(""), None);
    }

    /// 控件内文本的缺省：水平左、垂直居中（构造函数与 DSL 工厂臂同源读这对常量）。
    /// 这是本控件改造前的既有口径——存量 `.ui` 里数百处定宽 / `match_parent` 且未写对齐的
    /// Label 靠它维持原排版；要改缺省只需改 `DEFAULT_H_ALIGN`，工厂与构造函数一并跟。
    /// 布局轴（子件在容器里的落位）缺省同样是 left/top，但与文本轴**各判各的**、不相互继承。
    #[test]
    fn text_align_defaults_to_left_horizontally() {
        let label = Label::new(0.0, 0.0, "hi");
        assert_eq!(label.h_align, HAlign::Left, "水平文本缺省左对齐");
        assert_eq!(label.v_align, VAlign::Center, "垂直文本缺省居中");

        let sized = Label::with_size(0.0, 0.0, 100.0, 40.0, "hi");
        assert_eq!((sized.h_align, sized.v_align), (HAlign::Left, VAlign::Center));

        // 未声明 / 不可识别 ⇒ 回落本控件缺省；显式声明 ⇒ 覆盖缺省
        assert_eq!(
            Label::resolve_align("", ""),
            (HAlign::Left, VAlign::Center),
            "空值（工厂臂的未声明出口）应回落本控件缺省"
        );
        assert_eq!(
            Label::resolve_align("center", "top"),
            (HAlign::Center, VAlign::Top),
            "显式 center/top 应压过缺省"
        );
        assert_eq!(
            Label::resolve_align("middle", "bottom"),
            (HAlign::Left, VAlign::Bottom),
            "水平拼错只回落水平轴，不应连带拽走垂直轴"
        );
    }

    /// 运行期 `{{}}` 绑定腿：`h-align`/`v-align` 不在派生宏的类型白名单内，
    /// 靠 `set_attr` 手工分支命中，故两种写法（连字符/下划线）都必须生效。
    #[test]
    fn set_attr_binds_align_both_spellings() {
        let mut label = Label::new(0.0, 0.0, "x");
        assert_eq!(label.h_align, HAlign::Left, "缺省左对齐");

        label.set_attr("h-align", "center");
        assert_eq!(label.h_align, HAlign::Center, "绑定值 center 应生效");
        label.set_attr("h_align", "right");
        assert_eq!(label.h_align, HAlign::Right, "下划线写法同样命中");
        label.set_attr("v-align", "top");
        assert_eq!(label.v_align, VAlign::Top);
        label.set_attr("v_align", "bottom");
        assert_eq!(label.v_align, VAlign::Bottom);

        // 不可识别取值保持原值，不静默改成某个方位
        label.set_attr("h-align", "middle");
        assert_eq!(label.h_align, HAlign::Right, "拼错的绑定值不应改动已生效的对齐");
    }

    /// `gravity`/`align` 双轴简写只改写被声明到的那一轴——单轴词不得把另一轴拽回缺省。
    #[test]
    fn set_attr_gravity_shorthand_touches_only_declared_axis() {
        let mut label = Label::new(0.0, 0.0, "x");
        label.set_attr("h-align", "center");
        label.set_attr("gravity", "bottom");
        assert_eq!(label.v_align, VAlign::Bottom, "声明到的垂直轴应生效");
        assert_eq!(label.h_align, HAlign::Center, "未声明的水平轴保持原值，不被拽回缺省 left");

        label.set_attr("align", "left");
        assert_eq!(label.h_align, HAlign::Left);
        assert_eq!(label.v_align, VAlign::Bottom, "简写不得回冲另一轴");

        // 双轴词同时落两轴
        label.set_attr("gravity", "right|top");
        assert_eq!((label.h_align, label.v_align), (HAlign::Right, VAlign::Top));
    }

    /// DSL **静态腿**（经 `create_widget` 工厂臂）的缺省实证：未写任何对齐属性的 `Label {}`
    /// 建出来须落到 `Label::DEFAULT_*`（水平 left / 垂直 center）；显式声明与 `gravity`
    /// 简写仍能压过缺省。
    ///
    /// 这条存在的意义是钉住「缺省方位只在 `Label::DEFAULT_*` 定义一次、工厂只传空串回落」：
    /// 工厂臂若哪天又自己写一份缺省档，或 `effective_*_align` 的回落被改动，此处立刻断，
    /// 而不是等截图发现。
    #[test]
    fn factory_applies_widget_default_and_honors_explicit() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (HAlign, VAlign) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            (l.h_align, l.v_align)
        };

        assert_eq!(
            build(r#"Label { text: "标题" width: 200px height: 40px }"#),
            (HAlign::Left, VAlign::Center),
            "未声明对齐应落到本控件缺省"
        );
        assert_eq!(build(r#"Label { text: "标题" h-align: center }"#).0, HAlign::Center, "显式 center 生效");
        assert_eq!(build(r#"Label { text: "标题" v-align: bottom }"#).1, VAlign::Bottom);
        // `gravity` 简写走主引擎同一出口：只覆盖声明到的那一轴
        assert_eq!(build(r#"Label { text: "标题" gravity: right }"#), (HAlign::Right, VAlign::Center));
    }

    // ========== M35 · RTL/bidi 文本层单测 ==========

    /// `TextDirection::from_keyword` 覆盖四档取值 + 大小写/空白不敏感 + 不可识别回落 Ltr。
    #[test]
    fn text_direction_from_keyword() {
        assert_eq!(TextDirection::from_keyword("rtl"), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("  RTL "), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("right-to-left"), TextDirection::Rtl);
        assert_eq!(TextDirection::from_keyword("ltr"), TextDirection::Ltr);
        assert_eq!(TextDirection::from_keyword("left-to-right"), TextDirection::Ltr);
        assert_eq!(TextDirection::from_keyword(""), TextDirection::Ltr, "缺省不猜方向");
        assert_eq!(TextDirection::from_keyword("whatever"), TextDirection::Ltr, "不识别回落 Ltr");
        assert!(TextDirection::Rtl.is_rtl());
        assert!(!TextDirection::Ltr.is_rtl());
    }

    /// 对齐镜像：LTR 恒等；RTL 下 Left↔Right、Center 不变；来回切幂等、不改写 `h_align`。
    #[test]
    fn effective_h_align_mirrors_only_start_end() {
        let mut l = Label::new(0.0, 0.0, "x");
        // LTR 恒等
        assert_eq!(l.effective_h_align(), HAlign::Left);
        l.set_h_align(HAlign::Center);
        assert_eq!(l.effective_h_align(), HAlign::Center);
        l.set_h_align(HAlign::Right);
        assert_eq!(l.effective_h_align(), HAlign::Right);

        // RTL 镜像：Left→Right、Right→Left、Center 保持
        l.set_text_direction(TextDirection::Rtl);
        assert_eq!(l.effective_h_align(), HAlign::Left, "RTL 下声明 Right 应镜像为起点在左");
        l.set_h_align(HAlign::Left);
        assert_eq!(l.effective_h_align(), HAlign::Right, "RTL 下声明 Left 应镜像为起点在右");
        assert_eq!(l.h_align, HAlign::Left, "镜像只改绘制结果，不改写 DSL 声明");
        l.set_h_align(HAlign::Center);
        assert_eq!(l.effective_h_align(), HAlign::Center, "Center 不随方向翻转");

        // 幂等：切回 LTR 后声明值原样生效
        l.set_text_direction(TextDirection::Ltr);
        assert_eq!(l.effective_h_align(), HAlign::Center);
    }

    /// 运期 `{{}}` 绑定腿：`text-direction` 是 `#[bind(skip)]`，靠 `set_attr` 手工分支命中。
    #[test]
    fn set_attr_binds_text_direction_both_spellings() {
        let mut l = Label::new(0.0, 0.0, "x");
        assert_eq!(l.text_direction, TextDirection::Ltr, "缺省 Ltr");
        l.set_attr("text-direction", "rtl");
        assert_eq!(l.text_direction, TextDirection::Rtl);
        l.set_attr("text_direction", "ltr");
        assert_eq!(l.text_direction, TextDirection::Ltr, "下划线写法同样命中");
        l.set_attr("text-direction", "not-a-direction");
        assert_eq!(l.text_direction, TextDirection::Ltr, "不可识别回落 Ltr");
    }

    /// DSL 静态腿：`text-direction` 经 `create_widget` 工厂臂落库；缺省 Ltr 零回归。
    #[test]
    fn factory_reads_text_direction() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> TextDirection {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            l.text_direction
        };
        assert_eq!(
            build(r#"Label { text: "مرحبا" width: 200px height: 40px }"#),
            TextDirection::Ltr,
            "未声明方向应零回归落 Ltr"
        );
        assert_eq!(
            build(r#"Label { text: "مرحبا" text-direction: rtl }"#),
            TextDirection::Rtl,
            "DSL rtl 应落库"
        );
        assert_eq!(
            build(r#"Label { text: "abc" text-direction: right-to-left }"#),
            TextDirection::Rtl,
            "长写法同样接受"
        );
    }

    /// 保守上界的口径：ASCII 也按 1.0em 计（宁可高估不可低估）、正字距加宽、**负字距不得收窄**。
    /// 钉住它是为了防一种很自然的「优化」：哪天有人把这里的 1.0em 换成 `locate::estimate_text_width`
    /// 的 0.75em，判据就从「界」退化成「估算」，低估的那部分文本会变成盒外残影。
    #[test]
    fn pessimistic_width_upper_is_a_bound_not_an_estimate() {
        assert_eq!(Label::pessimistic_line_width_upper("", 14.0, 0.0), 0.0);
        assert_eq!(
            Label::pessimistic_line_width_upper("abcd", 14.0, 0.0),
            56.0,
            "ASCII 按 1.0em 计（0.75em 是估算系数，不得用在这里）"
        );
        assert_eq!(Label::pessimistic_line_width_upper("abcd", 14.0, 2.0), 62.0, "正字距逐间隙累加");
        assert_eq!(
            Label::pessimistic_line_width_upper("abcd", 14.0, -3.0),
            56.0,
            "负字距不得把这块界收窄（收窄 = 可能低估 = 残影）"
        );
        assert_eq!(Label::pessimistic_line_width_upper("中文", 14.0, 0.0), 28.0);
    }

    /// 运行期改文本必须让**声明了 `wrap_content`** 的那一轴跟上内容（与布局同源口径）；
    /// 定宽轴不得被控件改写（那会让同一份声明出现两套几何）。
    ///
    /// 旧实现：`set_text` 只在 `auto_size`（仅 `Label::new`）时按 `text.len() × 8` 估算——
    /// 那是**字节数**×8（一个汉字算 24px，高估 3 倍）；而 DSL 建出来的件（`with_size`，
    /// `auto_size = false`）根本不更新盒宽。
    #[test]
    fn set_text_remeasures_declared_wrap_width() {
        use huiyu_gui_ui::tree::locate::estimate_text_width_sp;

        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "占位");
        // 定宽（DSL 未声明 `width: wrap_content`）⇒ 文本变化不得改写盒宽
        label.set_text("一段更长得多的文本");
        assert_eq!(label.width, 100.0, "定宽 Label 的盒宽归布局所有");

        label.auto_width = true;
        label.set_text("中文");
        assert_eq!(
            label.width,
            estimate_text_width_sp("中文", 14.0, 0.0),
            "wrap_content 宽必须跟上新文本（CJK 按 1em，不是字节数×8）"
        );
        assert_eq!(label.width, 28.0);

        // 字距参与重算（否则末字落在盒外，被自身盒裁剪切掉）
        label.set_letter_spacing(2.0);
        assert_eq!(label.width, 30.0, "基础 28 + 字距 (2 字 − 1) × 2px");
    }

    /// 多行 `height: wrap_content`：文本/盒宽/行高/max-lines 任一变化都要按
    /// 「折行行数 × 行高」重算盒高，且与布局臂同源（同一函数）。
    #[test]
    fn set_text_remeasures_declared_wrap_height_for_multiline() {
        use huiyu_gui_ui::tree::locate::{estimate_multiline_line_count, estimate_text_height};

        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "");
        label.multiline = true;
        label.auto_height = true;

        let text: String = "中".repeat(30); // 100 / 14 = 7 字/行 ⇒ 5 行
        label.set_text(&text);
        let lines = estimate_multiline_line_count(&text, 14.0, 100.0);
        assert!(lines > 1.0, "夹具应真的折成多行（实得 {lines} 行）");
        assert_eq!(
            label.height,
            estimate_text_height(&text, 14.0, 18.0, 100.0, 0, true),
            "多行 wrap_content 高度必须与布局臂同源"
        );
        assert_eq!(label.height, lines * 18.0, "行数 × 行高（字体 14 ⇒ 行高 18）");

        // `max-lines` 截断同源生效：盒高不得高于渲染出的行数
        label.max_lines = 2;
        label.set_text(&text);
        assert_eq!(label.height, 36.0, "max-lines: 2 ⇒ 两行高");

        // 未声明内容驱动的轴不受影响
        label.auto_height = false;
        label.set_text("短");
        assert_eq!(label.height, 36.0, "定高 Label 的多行盒高归布局所有");
    }

    /// 绑定腿（`set_attr("text", …)`）必须与 `set_text` 同一出口：派生宏对 `String` 字段是
    /// **字段直写**，不经过 setter——不在这里拦一手，DSL `text: {{字段}}` 就还是
    /// 「只改文本不改宽度」。字形度量属性同理（宏也不会调 `set_font_size`）。
    #[test]
    fn set_attr_text_routes_through_remeasure() {
        let mut label = Label::with_size(0.0, 0.0, 100.0, 20.0, "");
        label.auto_width = true;
        label.set_attr("text", "中文");
        assert_eq!(label.text, "中文");
        assert_eq!(label.width, 28.0, "绑定腿与 set_text 同一出口（布局同源口径）");

        label.set_attr("font-size", "20");
        assert_eq!(label.width, 40.0, "字号变了，wrap_content 盒宽要跟着变");
    }

    /// DSL 静态腿：`width`/`height: wrap_content` 必须落到 `auto_width` / `auto_height` 上，
    /// 否则控件不知道自己能不能改写盒尺寸（工厂一律走 `with_size`，`auto_size` 恒 false）。
    /// 同时钉住**标志的落位在字形度量属性之后**：建件期的盒尺寸必须逐位等于布局层算的。
    #[test]
    fn factory_marks_declared_wrap_axes() {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (f32, f32, bool, bool) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let lay = (layouts[0].width, layouts[0].height);
            let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Label 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let l = guard.as_any_mut().downcast_mut::<Label>().expect("应为 Label");
            assert_eq!(
                (l.width, l.height),
                lay,
                "建件期的盒尺寸必须原样取布局结果（标志不得先于度量属性到位而触发重算）"
            );
            (l.width, l.height, l.auto_width, l.auto_height)
        };

        assert_eq!(
            build(r#"Label { text: "标题" width: wrap_content height: 20px }"#),
            (14.0 * 2.0, 20.0, true, false),
            "宽度声明 wrap_content ⇒ 只有 auto_width"
        );
        let (_, _, w, h) = build(r#"Label { text: "标题" width: 200px height: wrap_content }"#);
        assert_eq!((w, h), (false, true), "高度声明 wrap_content ⇒ 只有 auto_height");
        let (_, _, w, h) = build(r#"Label { text: "标题" width: 200px height: 40px }"#);
        assert_eq!((w, h), (false, false), "两轴都定长 ⇒ 都归布局所有");
    }

    /// 造一个「已渲染过一帧、不透明底色铺满整块裁剪足迹」的底座（三项记账按 [`Label::render`]
    /// 的真实形态置入：定宽件横向=盒宽，单行纵向放宽到 `max(height, font_size + 2)`）。
    fn painted_label(width: f32, height: f32, font_size: f32, multiline: bool) -> Label {
        let mut label = Label::with_size(0.0, 0.0, width, height, "初始");
        label.multiline = multiline;
        label.set_font_size(font_size);
        let foot_h = if multiline { height } else { height.max(font_size + 2.0) };
        label.prev_bg_w.set(width);
        label.prev_bg_h.set(foot_h);
        label.prev_bg_x.set(0.0);
        label.prev_bg_y.set(0.0);
        label.prev_bg_alpha.set(255);
        label.prev_paint_h.set(font_size + 1.0);
        label
    }

    /// **C8 判据真值表**：旧足迹 ⊆ 新足迹 + 单行未截断换行保守 + 半透明/未渲染/未布局 +
    /// `wrap_content` 伸缩方向 + 旋钮 `=0` 退回旧语义。
    ///
    /// 刻意写成**一个** `#[test]`：判据读的是进程级旋钮 `HYGUI_LABEL_TEXT_INCR`，拆成多个测试
    /// 并行跑会互相切档 ⇒ 随机红；同一函数内顺序切档没有竞争。
    #[test]
    fn text_change_needs_full_render_truth_table() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);

        // 全绿基线：520×44 / 15px 多行定宽、上帧足迹整块在盒内——G0 夹具 `gp_dyn` 那条 `dyn_text` 的形状。
        let ok = painted_label(520.0, 44.0, 15.0, true);
        assert!(!ok.text_change_needs_full_render("10:20:31 心率 72"), "基线：盒内变化应放行增量");

        // ① 未渲染过（alpha 记账仍为 0）与底色半透明都盖不住旧像素。
        let never = painted_label(520.0, 44.0, 15.0, true);
        never.prev_bg_alpha.set(0);
        assert!(never.text_change_needs_full_render("短"), "① 未渲染过 ⇒ 全量");
        let translucent = painted_label(520.0, 44.0, 15.0, true);
        translucent.prev_bg_alpha.set(200);
        assert!(translucent.text_change_needs_full_render("短"), "① 半透明底 ⇒ 全量");
        // ① 的另一面：空文本帧只铺底、没墨迹（记 0），不得被当成「没渲染过」。
        let empty_last = painted_label(520.0, 44.0, 15.0, true);
        empty_last.prev_paint_h.set(0.0);
        assert!(!empty_last.text_change_needs_full_render("回来"), "① 空文本→有文本仍应走增量");

        // ② 未布局。
        let mut unlayout = painted_label(520.0, 44.0, 15.0, true);
        unlayout.width = 0.0;
        assert!(unlayout.text_change_needs_full_render("短"), "② 零宽高 ⇒ 保守全量");

        // ③ 上帧足迹大于本帧裁剪足迹（旧像素落在新裁剪区之外，只有整帧 clear 能擦掉）。
        let over_w = painted_label(520.0, 44.0, 15.0, true);
        over_w.prev_bg_w.set(600.0);
        assert!(over_w.text_change_needs_full_render("短"), "③ 上帧横向足迹更大 ⇒ 全量");
        let over_h = painted_label(520.0, 44.0, 15.0, true);
        over_h.prev_bg_h.set(60.0);
        assert!(over_h.text_change_needs_full_render("短"), "③ 上帧纵向足迹更大 ⇒ 全量");
        let shifted = painted_label(520.0, 44.0, 15.0, true);
        shifted.prev_bg_x.set(30.0);
        assert!(shifted.text_change_needs_full_render("短"), "③ 上帧足迹偏出左界 ⇒ 全量");

        // ④ 定宽单行：裁剪锁在自身盒内 ⇒ 文本再长也不因「可能溢出」退回全量。
        let single = painted_label(200.0, 40.0, 14.0, false);
        assert!(
            !single.text_change_needs_full_render("36 个字符aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            "④ 定宽单行裁在自身盒内 ⇒ 放行"
        );
        // 但单行未截断且含换行仍保守全量（渲染器原样折行，纵向足迹按段数扩张）。
        let newline = painted_label(200.0, 40.0, 14.0, false);
        assert!(newline.text_change_needs_full_render("两\n行"), "④ 单行含换行 ⇒ 全量");
        // 声明了截断（`elide` / `max-lines`）⇒ 渲染侧保证画不进盒外，换行也可放行。
        let mut elided = painted_label(200.0, 40.0, 14.0, false);
        elided.elide = "end".to_string();
        assert!(
            !elided.text_change_needs_full_render("36 个字符aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            "④ elide: end 约束在盒内 ⇒ 放行"
        );
        let mut capped = painted_label(200.0, 40.0, 14.0, false);
        capped.max_lines = 1;
        assert!(!capped.text_change_needs_full_render("两\n行"), "④ max-lines 约束在盒内 ⇒ 放行");

        // ⑤ 多行：定高件文本再多也被裁在盒内 ⇒ 放行；`height: wrap_content` 只允许「不变矮」。
        let many: String = "中".repeat(80);
        let tall = painted_label(300.0, 40.0, 14.0, true);
        assert!(!tall.text_change_needs_full_render(&many), "⑤ 定高多行裁在盒内 ⇒ 放行");
        let mut growable = painted_label(300.0, 72.0, 14.0, true);
        growable.auto_height = true;
        assert!(!growable.text_change_needs_full_render(&many), "⑤ wrap_content 多行等高（4 行）⇒ 放行");
        let few: String = many.chars().take(4).collect();
        assert!(growable.text_change_needs_full_render(&few), "⑤ wrap_content 多行变矮（4→1 行）⇒ 全量");

        // ⑥ 单行 `wrap_content`：本帧足迹下界 = 盒宽 + 2；变长/等长放行、变短全量。
        let cjk_wrap = |prev_text: &str| {
            let mut l = Label::with_size(0.0, 0.0, 20.0, 14.0, prev_text);
            l.set_font_size(14.0);
            l.auto_width = true;
            l.set_text(prev_text);
            let w = l.width;
            l.prev_bg_w.set(w + 2.0);
            l.prev_bg_h.set(16.0);
            l.prev_bg_alpha.set(255);
            l.prev_paint_h.set(15.0);
            l
        };
        let cjk_short = cjk_wrap("中文");
        assert!(
            !cjk_short.text_change_needs_full_render("中文中文"),
            "⑥ 单行 wrap_content 变长 ⇒ 放行增量"
        );
        let cjk_same = cjk_wrap("中文");
        assert!(
            !cjk_same.text_change_needs_full_render("汉字"),
            "⑥ 单行 wrap_content 等长换字 ⇒ 放行增量（足迹下界确定性）"
        );
        let cjk_long = cjk_wrap("中文中文");
        assert!(
            cjk_long.text_change_needs_full_render("中文"),
            "⑥ 单行 wrap_content 变短 ⇒ 全量"
        );
        // 单行 h=font_size（布局臂给 wrap_content 单行的盒高就是一个字身）：字形下伸到 fs+2，
        // 渲染侧底色已铺满 fs+2 足迹 ⇒ 同高足迹放行增量，不会留底缘残影。
        let mut squat = Label::with_size(0.0, 0.0, 20.0, 14.0, "短");
        squat.set_font_size(14.0);
        squat.auto_width = true;
        squat.auto_height = true;
        squat.set_text("短");
        squat.prev_bg_w.set(squat.width + 2.0);
        squat.prev_bg_h.set(16.0);
        squat.prev_bg_alpha.set(255);
        assert!(
            !squat.text_change_needs_full_render("短文本 gyopq"),
            "⑥ 单行 h=fs 变长 ⇒ 放行增量（底色覆盖 fs+2 足迹）"
        );

        // ⑦ `advice 10.11`：实测宽记忆 `text_ink_memo` —— 整段真值、单字符组合、CJK 预热、
        //    未知/控制字符保守拒绝；它驱动 `text_change_footprint`（兄弟重叠守卫的上界足迹）。
        text_ink_memo::clear();
        let fam = crate::theme::get_theme().font_family.clone();
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "abc"), None, "未预热 ⇒ None");
        text_ink_memo::put(
            &fam, 14.0, 0.0, false, "10:20:31", 61.6,
            &[('1', 7.7), ('0', 7.7), ('2', 7.7), ('3', 7.7), (':', 3.8)],
        );
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:31"), Some(61.6), "整段真值优先");
        let combo = text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:32").unwrap();
        assert!((combo - (6.0 * 7.7 + 2.0 * 3.8 + 0.5)).abs() < 1e-3, "单字符组合求和 + 0.5 余量");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:3中"), None, "未预热字符 ⇒ None");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:3\n1"), None, "控制字符 ⇒ None");
        // CJK 已预热单字符同样可组合（`心跳 #1 → 心跳 #2` 这类中文动态文本）。
        text_ink_memo::put(&fam, 14.0, 0.0, false, "中文", 28.0, &[('中', 14.0), ('文', 14.0)]);
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "中文"), Some(28.0));
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "文文"), Some(28.5), "CJK 单字符预热可组合");
        assert_eq!(text_ink_memo::get(&fam, 14.0, 0.0, false, "汉字"), None, "未预热 CJK 字符 ⇒ None");
        // 部分预热上界：已预热字符取实测宽、仅未预热字符按 1.0em；结果仍是真上界，但不会把
        // 长串里已知的窄 ASCII 整串放大成悲观界（避免兄弟重叠误判成全量帧）。
        // 此时 `put("中文", …)` 已把整段槽位覆盖为 "中文"，故 "10:20:31" 走单字符组合求和。
        assert_eq!(
            text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:31"),
            text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:31"),
            "全部字符已预热 ⇒ 与 get 同口径（单字符求和 + 0.5）"
        );
        let part_hit = text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3中")
            .expect("全部字符已预热应给出上界");
        assert!((part_hit - (5.0 * 7.7 + 2.0 * 3.8 + 14.0 + 0.5)).abs() < 1e-3, "已预热字符走实测宽");
        let part_unknown = text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3A")
            .expect("含未预热字符仍给上界");
        assert!(
            (part_unknown - (5.0 * 7.7 + 2.0 * 3.8 + 14.0 + 0.5)).abs() < 1e-3,
            "未预热字符按 1.0em 保守"
        );
        assert!(
            part_unknown < Label::pessimistic_line_width_upper("10:20:3A", 14.0, 0.0),
            "已预热部分不得被整串悲观上界放大"
        );
        assert_eq!(
            text_ink_memo::upper_bound_with_partial(&fam, 14.0, 0.0, false, "10:20:3\n1"),
            None,
            "控制字符 ⇒ 拒绝"
        );
        assert_eq!(
            text_ink_memo::upper_bound_with_partial("no_such_family", 14.0, 0.0, false, "ab"),
            None,
            "无该字体条目 ⇒ None（由调用方退回整串悲观上界）"
        );
        // 上界足迹：实测可用则用实测（更宽时扩上界），否则退回悲观上界（n×fs），宁可估大。
        text_ink_memo::clear();
        let mut wrap_l = Label::with_size(0.0, 0.0, 20.0, 24.0, "10:20:31");
        wrap_l.set_font_size(14.0);
        wrap_l.auto_width = true;
        wrap_l.set_text("10:20:31");
        let est_w = wrap_l.width; // 8 × 0.75em = 84
        let ub_pess = wrap_l.text_change_footprint("10:20:32").unwrap();
        assert_eq!(ub_pess.2, 112.0 + 2.0, "无实测 ⇒ 悲观上界 n×fs + 2");
        text_ink_memo::put(&fam, 14.0, 0.0, false, "10:20:32", 61.6, &[]);
        let ub_measured = wrap_l.text_change_footprint("10:20:32").unwrap();
        assert_eq!(ub_measured.2, est_w.max(61.6) + 2.0, "实测可用 ⇒ 盒宽与实测取大 + 2");
        text_ink_memo::clear();

        // 旋钮回退档：`=0` 时上面所有「放行」都退回全量，与改造前逐位同语义。
        knob.set(false);
        assert!(ok.text_change_needs_full_render("10:20:31 心率 72"), "HYGUI_LABEL_TEXT_INCR=0 必须退回旧语义");
        assert!(elided.text_change_needs_full_render("x"), "=0 时截断态也退回全量");
        knob.set(true);
        assert!(!ok.text_change_needs_full_render("10:20:31 心率 72"), "切回应立即恢复（TriKnob 同进程可来回）");
    }
}

/// **C8 的像素级证据**（有 `tiny-skia` 后端时才跑）：判据说「本件能自擦净」不能只是推理，
/// 必须让「增量帧」与「全量帧」在同一块画布上逐像素对上——这才是残影的直接反证。
#[cfg(all(test, feature = "tiny-skia"))]
mod c8_erase_equivalence_tests {
    use super::*;
    use huiyu_gui_graphics::render::Render;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const CW: usize = 240;
    const CH: usize = 80;

    fn canvas() -> TinySkiaRender {
        let mut render = TinySkiaRender::new(CW as u32, CH as u32);
        render.set_scale_factor(1.0);
        render
    }

    /// 缓冲区为 `0x00RRGGBB` 打包（同 scrollview / collapse 的用例口径）。
    fn grab(render: &mut TinySkiaRender) -> Vec<u32> {
        render.flush_shapes();
        let mut buf = vec![0u32; CW * CH];
        render.render_to_buffer(&mut buf);
        buf
    }

    /// G0 夹具 `dyn_text` 的形状：定宽定盒 + 不透明底色 + 多行。
    fn dyn_label(text: &str, multiline: bool) -> Label {
        let mut label = Label::with_size(4.0, 6.0, 220.0, 64.0, text);
        label.multiline = multiline;
        label.set_font_size(14.0);
        label.set_background(Color::rgb(250, 250, 252));
        label
    }

    /// `advice 10.11`：实测宽必须**由渲染帧自己落盘**（那是判据自热缓存的唯一源头）。
    /// 这条钉住「缓存不是外部喂的」——哪天 `render` 里那行 `text_ink_memo::put` 被删，
    /// 判据就会在真机上悄悄退回「每秒一整帧」，而单测全绿（判据本身没坏）。
    #[test]
    fn render_feeds_text_ink_memo() {
        Label::label_text_incr_knob().set(true);
        super::text_ink_memo::clear();

        let label = dyn_label("10:20:31", false);
        let mut render = canvas();
        render.clear();
        label.render(&mut render);

        let fam = crate::theme::get_theme().font_family.clone();
        let w = super::text_ink_memo::get(&fam, 14.0, 0.0, false, "10:20:31")
            .expect("渲染一帧后该文本的实测宽必须进记忆表");
        assert!(w > 0.0 && w < 200.0, "实测宽应是一段 8 字符文本的合理值，实际 {w}");
        super::text_ink_memo::clear();
    }

    /// 记账本身要真实：`render` 后三项记账必须是本帧的实际值（不是估算值）。
    /// 这条钉住「判据的输入来自真实渲染」——哪天记账被删或被挪到估算分支，立刻红。
    #[test]
    fn render_accounts_the_three_ledgers() {
        Label::label_text_incr_knob().set(true);

        let label = dyn_label("动态文本", true);
        let mut render = canvas();
        render.clear();
        label.render(&mut render);
        assert_eq!(label.prev_bg_alpha.get(), 255, "不透明底色必须被记成 255");
        assert_eq!(label.prev_bg_w.get(), 220.0, "多行的背景宽度恒为盒宽");
        assert_eq!(label.prev_bg_h.get(), 64.0, "多行背景高度 = 盒高");
        assert_eq!(label.prev_bg_x.get(), 4.0, "足迹左界 = floor(x)");
        assert_eq!(label.prev_bg_y.get(), 6.0, "足迹上界 = floor(y)");
        assert!(label.prev_paint_h.get() > 0.0, "画过字就要记下墨迹高度");

        // 空文本：只铺底、无墨迹 ⇒ 记 0，但 alpha 仍 255（判据据此区分「空白一帧」与「没渲染过」）。
        let blank = dyn_label("", true);
        let mut r2 = canvas();
        r2.clear();
        blank.render(&mut r2);
        assert_eq!(blank.prev_bg_alpha.get(), 255, "铺了不透明底就该记 255，不得与未渲染混同");
        assert_eq!(blank.prev_paint_h.get(), 0.0, "空文本没有墨迹，不得凭空记一个高度");
    }

    /// **自身盒裁剪的像素级证据**：盒 60×20、文本远超盒宽且未声明 `elide`。
    /// 旧实现把整段原样交给渲染器（并让底色取 `max(盒宽, 实测字宽+2)`）⇒ 文字直接画到
    /// 盒外、盖住右侧兄弟；本用例要求盒外**一个像素都不变**。
    #[test]
    fn render_clips_painted_pixels_into_own_box() {
        // 定宽件（未声明 wrap_content）：盒边界就是声明值，不得被内容拓宽
        let mut label = Label::with_size(10.0, 10.0, 60.0, 20.0, "WWWWWWWWWWWWWWWWWWWW");
        label.set_font_size(14.0);
        assert!(!label.width_follows_content(), "定宽件：盒宽归布局所有");

        // 空白基准：同一次 clear 后取，不依赖 clear 的具体颜色
        let mut blank_canvas = canvas();
        blank_canvas.clear();
        let blank = grab(&mut blank_canvas);

        let mut render = canvas();
        render.clear();
        label.render(&mut render);
        let pix = grab(&mut render);
        assert_ne!(pix, blank, "盒内一个字都没画出来 ⇒ 本用例失去意义");

        // 盒 = [10,70) × [10,30)（单行纵向放宽到 max(20, 14+2) = 20 ⇒ 底缘仍是 30）
        for y in 0..CH {
            for x in 70..CW {
                assert_eq!(pix[y * CW + x], blank[y * CW + x], "越盒像素被画出：({x},{y})");
            }
        }
        for y in 30..CH {
            for x in 0..CW {
                assert_eq!(pix[y * CW + x], blank[y * CW + x], "越盒像素被画出：({x},{y})");
            }
        }
    }

    /// **回归**：单行 `height == font_size`（DSL `height: wrap_content` 单行的布局口径）下，
    /// 字形墨迹会伸到盒底以下 1~2px。修复后底色铺满 `clip_box` 的 `font_size + 2` 足迹，
    /// 增量帧（长文本→短文本，画布不 clear）必须与全量帧逐像素一致，不得留底缘/右侧残影。
    #[test]
    fn singleline_height_eq_font_size_incremental_equals_full() {
        Label::label_text_incr_knob().set(true);
        let make = |text: &str| {
            let mut label = Label::with_size(4.0, 6.0, 220.0, 14.0, text);
            label.set_font_size(14.0);
            label.set_background(Color::rgb(250, 250, 252));
            label
        };
        let long = "动态文本变化：这段初始文字足够长 gyopq 留下残留";
        let short = "短文本 gyopq";
        let reference = make(short);
        let mut r_full = canvas();
        r_full.clear();
        reference.render(&mut r_full);
        let pix_full = grab(&mut r_full);

        let mut subject = make(long);
        let mut r_incr = canvas();
        r_incr.clear();
        subject.render(&mut r_incr);
        subject.text = short.to_string();
        subject.render(&mut r_incr);
        let pix_incr = grab(&mut r_incr);
        let mut diffs = Vec::new();
        for y in 0..CH {
            for x in 0..CW {
                if pix_incr[y * CW + x] != pix_full[y * CW + x] {
                    diffs.push((x, y, pix_incr[y * CW + x], pix_full[y * CW + x]));
                }
            }
        }
        assert!(
            diffs.is_empty(),
            "单行 h=fs 增量与全量像素不一致 count={} sample={:?}",
            diffs.len(),
            &diffs[..diffs.len().min(20)]
        );
    }

    /// **回归**：单行 `width/height: wrap_content` + CJK 文本变长（`callback_stress` 心跳/计数条的
    /// 形状）必须走增量且与全量帧逐像素一致。修复前 C8 对 wrap_content 恒请整帧（旧 ④/⑤/⑥
    /// 与 +2 余量口径冲突），该形状的动态文本把每帧都打成 full。
    #[test]
    fn wrap_content_cjk_incremental_frame_equals_full_frame() {
        Label::label_text_incr_knob().set(true);
        let make = |text: &str| {
            let mut label = Label::with_size(4.0, 6.0, 20.0, 14.0, text);
            label.set_font_size(14.0);
            label.auto_width = true;
            label.auto_height = true;
            label.set_background(Color::rgb(250, 250, 252));
            label.set_text(text);
            label
        };
        let short = "中文";
        let long = "中文中文";
        let reference = make(long);
        let mut r_full = canvas();
        r_full.clear();
        reference.render(&mut r_full);
        let pix_full = grab(&mut r_full);

        let mut subject = make(short);
        let mut r_incr = canvas();
        r_incr.clear();
        subject.render(&mut r_incr);
        assert!(
            !subject.text_change_needs_full_render(long),
            "单行 wrap_content 变长应放行增量（旧判据恒全量）"
        );
        subject.set_text(long);
        subject.render(&mut r_incr);
        assert_eq!(
            grab(&mut r_incr),
            pix_full,
            "wrap_content CJK 变长增量帧与全量帧不一致 ⇒ 擦除/足迹口径有误"
        );
    }

    /// **核心对照**：同一实例「先画长文本、再改短文本重画且不动画布」= 增量帧只重画本件；
    /// 「清屏后直接画短文本」= 全量帧。两者逐像素相同 ⇒ 放行增量不会留残影。
    #[test]
    fn shorter_text_incremental_frame_equals_full_frame() {
        Label::label_text_incr_knob().set(true);
        let long = "动态文本变化：这段初始文字足够长，用来在右侧留下一条残留";
        let short = "短文本";

        // 全量参照帧（另建实例 ⇒ 三项记账从 0 开始，与真机整帧 clear + 整树重画同构）
        let reference = dyn_label(short, true);
        let mut r_full = canvas();
        r_full.clear();
        reference.render(&mut r_full);
        let pix_full = grab(&mut r_full);

        // 增量帧：同一实例连画两帧，第二帧不 clear 画布
        let mut subject = dyn_label(long, true);
        let mut r_incr = canvas();
        r_incr.clear();
        subject.render(&mut r_incr);
        let pix_long = grab(&mut r_incr);
        assert_ne!(pix_long, pix_full, "长文本与短文本像素相同 ⇒ 一个字都没画出来，本用例失去意义");
        assert!(
            !subject.text_change_needs_full_render(short),
            "C8 判据此刻应放行增量；若仍要求全量，下面的对照就没有意义（夹具几何被改动了？）"
        );

        subject.text = short.to_string();
        subject.render(&mut r_incr);
        assert_eq!(grab(&mut r_incr), pix_full, "增量帧与全量帧不一致 ⇒ 本件自擦除留了残影");
    }
}
