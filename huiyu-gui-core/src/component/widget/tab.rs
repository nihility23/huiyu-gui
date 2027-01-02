//! Tab 选项卡组件模块
//! 支持多标签页切换，通过 UI 文件定义标签页，支持子组件布局
/// `render_tab_item` 的参数包，避免长参数列表。
struct RenderTabItemArgs<'a> {
    render: &'a mut dyn Render,
    comp: &'a Component,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &'a str,
    vars: &'a HashMap<String, String>,
    selected: bool,
}

pub struct RenderTemplateContentArgs<'a> {
    pub render: &'a mut dyn Render,
    pub pane: TabPane,
    pub template: &'a Component,
    pub content_x: f32,
    pub content_y: f32,
    pub content_w: f32,
    pub content_h: f32,
}

pub struct RenderChildComponentArgs<'a> {
    pub render: &'a mut dyn Render,
    pub pane: TabPane,
    pub component: &'a Component,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight};
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::{Widget, Clickable, WidgetPtr, DndAuto, render_child_in_alpha,
    row_text_width, row_label_text_x, row_button_text_x};
use crate::operation::hoverable::Hoverable;
use std::cell::RefCell;
use std::collections::HashMap;

/// 页内 ScrollView 下钻点击所需的空 Render（advice #40）。
/// `TabControl::handle_content_click` 无 render 上下文，而 `ScrollView::handle_content_click`
/// 仅在嵌套 Splitter / ScrollView 拖拽臂上用到 render，本空实现满足签名且不绘制任何形状。
struct TabNoopRender;
impl Render for TabNoopRender {
    fn draw_shape(&mut self, _: Shape) {}
    fn draw_image(&mut self, _: &[u8], _: u32, _: u32, _: f32, _: f32, _: f32, _: f32) {}
    fn resize(&mut self, _: u32, _: u32) {}
    fn set_scale_factor(&mut self, _: f32) {}
    fn clear(&mut self) {}
    fn clear_rect(&mut self, _: i32, _: i32, _: u32, _: u32) {}
    fn flush_shapes(&mut self) {}
    fn get_text_width(&self, text: &str, _: f32) -> f32 { text.chars().count() as f32 * 12.0 }
    fn render_to_buffer(&mut self, _: &mut [u32]) {}
    fn push_clip(&mut self, _: i32, _: i32, _: u32, _: u32) {}
    fn pop_clip(&mut self) {}
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
    fn save_background(&mut self) {}
    fn restore_background(&mut self) {}
    fn has_saved_background(&self) -> bool { false }
    fn clear_saved_background(&mut self) {}
    fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
}

// ========== 标签条（卡片式）几何常量 ==========
/// 卡片与标签条交叉轴远侧边距（浮动药丸效果；近分界线侧仅让 1px 贴基线）
const TAB_INSET_Y: f32 = 6.0;
/// 相邻卡片之间的主轴间隙
const TAB_GAP: f32 = 4.0;
/// closable 时每个标签主轴末侧 × 关闭按钮区长度
const TAB_CLOSE_W: f32 = 20.0;
/// addable 时末尾 + 添加按钮主轴长度
const TAB_ADD_W: f32 = 30.0;
/// 标签文字字号
const TAB_FONT: f32 = 13.0;
/// 标签条溢出时叠加的滚动条带厚度（贴分界线细带，不占布局）
const TAB_STRIP_SB_H: f32 = 4.0;
/// 竖向标签栏（Left/Right）每个标签项的主轴（垂直）固有高度
const TAB_ITEM_H: f32 = 34.0;
/// 标签条溢出时两端「滚动箭头」按钮的主轴长度（叠加浮动于条带首/末缘，替代旧滚动条）
const TAB_SCROLL_ARROW_W: f32 = 22.0;
///  页签最小主轴宽（`tab-padding` / `tab-item-width` 折算的下限，再窄就点不着也放不下字）
const TAB_ITEM_MIN_WIDTH: f32 = 40.0;

///  脚本感知的字符宽度判定（全角 ≈ 1.0em、半角 ≈ 0.55em 的分界）。
/// 覆盖 CJK 统一表意及扩展、CJK 标点、假名、谚文、兼容表意与全角形式——
/// 改造前按 UTF-8 **字节数** ×9 估算，汉字 3 字节 ⇒ 每字 27px，而 13 号字实测约 13px，页签宽出一倍。
fn is_fullwidth_char(c: char) -> bool {
    let u = c as u32;
    matches!(u,
        0x3000..=0x303F   // CJK 符号与标点
        | 0x3040..=0x309F // 平假名
        | 0x30A0..=0x30FF // 片假名
        | 0x3400..=0x4DBF // CJK 扩展 A
        | 0x4E00..=0x9FFF // CJK 统一表意文字
        | 0xAC00..=0xD7AF // 谚文音节
        | 0xF900..=0xFAFF // CJK 兼容表意文字
        | 0xFF00..=0xFFEF // 全角形式与全角标点
    )
}

///  按「脚本感知的字符宽」估算文本主轴宽（无 render 上下文的页签宽口径）。
/// 全角（CJK / 假名 / 谚文 / 全角标点）按 ≈ 1.0em、半角按 ≈ 0.55em。
pub fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .map(|c| if is_fullwidth_char(c) { font_size } else { font_size * 0.55 })
        .sum()
}

///  标签条溢出形态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabOverflow {
    /// 溢出时两端出现 `<` `>` 滚动箭头 + 溢出滚动（缺省，存量零回归）
    Scroll,
    /// 溢出时**不出箭头**：各页签主轴宽被压回视口内（等分主轴扣 gap）、标题自动按 `…` 截断。
    /// 「宁可缩略也不要 `<` `>`」的声明处。仅横向（Top/Bottom）生效；竖向标签条回落 `Scroll`
    /// （页签主轴是固定行高，压行高会让文字掉出卡片）。
    Ellipsis,
}

// ==========  分屏（副栏）几何常量 ==========
/// 分屏两栏之间可拖拽分隔条厚度（px）
const SPLIT_BAR_PX: f32 = 6.0;
/// 分屏副栏自有迷你标签条高度（px，仅显示副栏页标题与合回 ×）
const SPLIT_STRIP_H: f32 = 26.0;
/// 副栏标签项固定主轴长度（无模板时的估算宽）
const SPLIT_TAB_W: f32 = 96.0;
/// 副栏标签 ×（合回）区宽度
const SPLIT_CLOSE_W: f32 = 18.0;
/// 分屏副栏最小主轴占比（避免拖到 0 致内容不可见 / 主栏消失）
const SPLIT_RATIO_MIN: f32 = 0.12;
/// 分屏副栏最大主轴占比
const SPLIT_RATIO_MAX: f32 = 0.88;

/// 开口边编号：0=上 1=右 2=下 3=左（顺时针）。
#[derive(Clone, Copy)]
struct OpenSide(u8);

/// 构造未选中卡片的「开口」边框折线：绕矩形三边 + 闭合侧两角圆弧，**跳过开口边**。
/// 开口边交由分隔线承担，避免居中描边在基线下方/侧方再画一条错位的边框。
/// - `open_side=0`（上开口，Right 竖条）：从右上开口端点绕右→下→左回左上；
/// - `open_side=1`（右开口，Left 竖条）：从右下绕下→左→上回右上；
/// - `open_side=2`（下开口，Top 横条）：从左下绕左→上→右回右下；
/// - `open_side=3`（左开口，Bottom 横条）：从左上绕上→右→下回左下。
fn open_border_points(rect: (f32, f32, f32, f32), r: f32, open: OpenSide) -> Vec<Point> {
    let (x, y, w, h) = rect;
    let (x2, y2) = (x + w, y + h);
    let r = r
        .min((w * 0.5).max(0.0))
        .min((h * 0.5).max(0.0));
    let mut pts: Vec<Point> = Vec::new();
    let push_pt = |pts: &mut Vec<Point>, px: f32, py: f32| pts.push(Point::new(px.round() as i32, py.round() as i32));
    let arc = |pts: &mut Vec<Point>, ccx: f32, ccy: f32, a0: f32, a1: f32| {
        let steps = 5i32;
        for s in 1..=steps {
            let a = a0 + (a1 - a0) * (s as f32 / steps as f32);
            pts.push(Point::new((ccx + r * a.cos()).round() as i32, (ccy + r * a.sin()).round() as i32));
        }
    };
    let frac_pi_2 = std::f32::consts::FRAC_PI_2;
    let pi = std::f32::consts::PI;
    // 各角圆弧的正确扫掠区间（屏幕坐标 y 向下，角度 a 对应点 (cx+r·cos a, cy+r·sin a)）：
    // 左上 TL: center(x+r,y+r) [pi → 3pi/2]；右上 TR: center(x2-r,y+r) [3pi/2 → 2pi]；
    // 右下 BR: center(x2-r,y2-r) [0 → pi/2]；左下 BL: center(x+r,y2-r) [pi/2 → pi]。
    match open.0 {
        // 上开口：右竖边（下→上）→ 右下弧 → 底边 → 左下弧 → 左竖边（下→上）
        0 => {
            push_pt(&mut pts, x2, y2);
            push_pt(&mut pts, x2, y2 - r);
            arc(&mut pts, x2 - r, y2 - r, 0.0, frac_pi_2);
            push_pt(&mut pts, x + r, y2);
            arc(&mut pts, x + r, y2 - r, frac_pi_2, pi);
            push_pt(&mut pts, x, y);
        }
        // 右开口：底边（右→左）→ 左下弧 → 左竖边 → 左上弧 → 顶边（左→右）
        1 => {
            push_pt(&mut pts, x2, y2);
            push_pt(&mut pts, x + r, y2);
            arc(&mut pts, x + r, y2 - r, frac_pi_2, pi);
            push_pt(&mut pts, x, y + r);
            arc(&mut pts, x + r, y + r, pi, pi + frac_pi_2);
            push_pt(&mut pts, x2, y);
        }
        // 下开口：左竖边（下→上）→ 左上弧 → 顶边 → 右上弧 → 右竖边（上→下）
        2 => {
            push_pt(&mut pts, x, y2);
            push_pt(&mut pts, x, y + r);
            arc(&mut pts, x + r, y + r, pi, pi + frac_pi_2);
            push_pt(&mut pts, x2 - r, y);
            arc(&mut pts, x2 - r, y + r, pi + frac_pi_2, 2.0 * pi);
            push_pt(&mut pts, x2, y2);
        }
        // 左开口：顶边（左→右）→ 右上弧 → 右竖边 → 右下弧 → 底边（右→左）
        _ => {
            push_pt(&mut pts, x, y);
            push_pt(&mut pts, x2 - r, y);
            arc(&mut pts, x2 - r, y + r, pi + frac_pi_2, 2.0 * pi);
            push_pt(&mut pts, x2, y2 - r);
            arc(&mut pts, x2 - r, y2 - r, 0.0, frac_pi_2);
            push_pt(&mut pts, x, y2);
        }
    }
    pts
}

/// 按「开口边」构造圆角组合：开口边两角不倒角（平贴分隔线），闭合侧两角倒圆 r。
/// 参数序：(左上, 右上, 左下, 右下)。
fn edge_radius(radius: i32, open: OpenSide) -> Radius {
    let r = Unit::Px(radius);
    let z = Unit::Px(0);
    match open.0 {
        0 => Radius::new(z, z, r, r),         // 上开口：仅底部两角
        1 => Radius::new(z, r, z, r),         // 右开口：仅左侧两角
        2 => Radius::new(r, r, z, z),         // 下开口：仅顶部两角（Top 历史行为）
        _ => Radius::new(r, z, r, z),         // 左开口：仅右侧两角
    }
}

/// T4：data 驱动动态页的一条数据记录：标题 + `type` 键（选命名模板）+ 字段变量（实例化模板内 `{{field}}`）。
/// 供 `TabControl::set_pages_from_data` 批量重建标签页。
/// `Clone`：整树重建前抓取动态页数据、重建后原样回注（见 `data_pages_snapshot`）需要克隆。
#[derive(Clone)]
pub struct TabDynamicPage {
    /// 标签页标题
    pub title: String,
    /// 引用命名内容模板池中的键（对应 `TabTemplate` 的 name/type）
    pub type_key: String,
    /// 模板实例化变量：`{{field}}` → 对应值（作用于文本/颜色/URL 等字符串型属性）
    pub vars: HashMap<String, String>,
}

/// 分屏运行期态快照（供整树重建往返）。
/// 页集合以 [`TabDynamicPage`] 为唯一权威源、副栏页经标题反查主栏重放，故此处只需记录
/// 副栏**页标题序列**（保副栏序）+ 方向/选中/比例。`data_pages_snapshot` 抓出、
/// `restore_data_pages` 在 `set_pages_from_data` 后按标题重放 [`move_tab_to_split`](TabControl::move_tab_to_split)。
#[derive(Clone)]
pub struct TabSplitState {
    /// 副栏页标题（按副栏顺序）；为空即未分屏。
    pub titles: Vec<String>,
    /// 分栏方向：`true`=左右（副栏占右），`false`=上下（副栏占下）。几何仅据此判定，不区分 Left/Right。
    pub vertical: bool,
    /// 副栏当前选中页索引。
    pub selected: usize,
    /// 分隔条比例（副栏占主轴的比例）。
    pub ratio: f32,
}

/// 把文本中的 `{{field}}` 占位按 vars 就地替换（未命中的占位原样保留）。
fn substitute_vars(text: &str, vars: &HashMap<String, String>) -> String {
    if vars.is_empty() || !text.contains("{{") {
        return text.to_string();
    }
    let mut result = text.to_string();
    for (k, v) in vars {
        result = result.replace(&format!("{{{{{}}}}}", k), v);
    }
    result
}

/// T4：递归实例化模板子树——对每个节点的字符串型属性（String/Interpolation/Template/Color/Url）
/// 执行 `{{field}}` 替换，返回结构不变、文本已填充数据的新子树。
fn instantiate_template(comp: &Component, vars: &HashMap<String, String>) -> Component {
    let mut out = comp.clone();
    if !vars.is_empty() {
        for v in out.attributes.values_mut() {
            match v {
                AttrValue::String(s)
                | AttrValue::Interpolation(s)
                | AttrValue::Template(s)
                | AttrValue::Color(s)
                | AttrValue::Url(s) => {
                    *s = substitute_vars(s, vars);
                }
                _ => {}
            }
        }
    }
    out.children = out.children.iter().map(|c| instantiate_template(c, vars)).collect();
    out
}

/// 标签条点击命中结果
#[derive(Debug, Clone)]
pub enum TabStripAction {
    /// 未命中标签条（应转发内容区点击）
    Ignored,
    /// 点中标签主体（携带索引，选中态可能变化）
    Selected(usize),
    /// 点击 × 关闭了某标签（索引 + 原标题）
    Closed(usize, String),
    /// 点击 + 新增了标签（新索引 + 标题）
    Added(usize, String),
    /// 按中标签条溢出滚动条滑块（进入拖拽，无业务语义事件）
    StripThumb,
    /// 点击标签条首/末滚动箭头，按主轴方向步进滚动（无业务语义事件，仅需重绘）
    Scrolled,
    /// 点击分屏副栏迷你标签条主体（切副栏当前页，无业务语义事件）
    SplitSelected(usize),
    /// 点击副栏迷你标签条 ×（该页合回主栏，携副栏索引与新主栏索引）
    SplitMerged(usize, usize),
}

/// 标签条视觉风格
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStyle {
    /// 圆角卡片 / 浏览器标签风格（默认）
    Card,
    /// 无边框下划线风格：纯文字标签 + 选中项底部主色下划线 + 标签条底部分隔线
    Line,
}

/// T2/T3：标签栏相对内容区的摆放方位
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabPosition {
    /// 标签栏在内容区上方（默认，水平条带）
    Top,
    /// 标签栏在内容区下方（水平条带）
    Bottom,
    /// 标签栏在内容区左侧（竖向堆叠）
    Left,
    /// 标签栏在内容区右侧（竖向堆叠）
    Right,
}

impl TabPosition {
    /// 是否为竖向标签栏（左/右）：标签卡片竖向堆叠、溢出改竖滚。
    pub fn is_vertical(&self) -> bool {
        matches!(self, TabPosition::Left | TabPosition::Right)
    }
}

/// 缓存的布局位置信息
struct CachedLayout {
    /// 计算布局时的 Tab 宽度（用于判断是否需要重新计算）
    tab_width: f32,
    /// 计算布局时的内容区高度
    content_h: f32,
    ///  计算布局时的内容区宽度（分屏改比例时需重算）
    content_w: f32,
    /// 计算布局时 Tab 的 y 坐标（内容位置以此为基准烘焙）。
    /// 当外层 ScrollView 滚动改变 self.y 时，据此算出位移量整体平移内容，
    /// 使标签页内容随外层滚动条一起移动（否则内容会钉在构建时的旧位置）。
    built_y: f32,
    /// 每个子组件的 (x, y, width, height, component_id)
    positions: Vec<(f32, f32, f32, f32, u64)>,
}

/// 缓存的子组件信息
struct CachedWidget {
    /// 组件在模板中的 id（用于匹配）
    template_id: u64,
    /// 组件 tag
    tag: String,
    /// widget 实例
    widget: WidgetPtr,
    /// @click 回调 handler 名称
    click_handler: Option<String>,
    /// 模板上声明的 DSL `id:` 字符串（无则空串）。
    /// 页内子件不进主注册表，按 id 寻址只能靠宿主自持这份明细（见 [`Widget::inner_dsl_entries`]）；
    /// 直接取模板属性而非 `Widget::dsl_id()`，故任何 tag 写了 `id:` 即可命中。
    dsl_id: String,
    /// 缓存的 x 坐标
    x: f32,
    /// 缓存的 y 坐标
    y: f32,
    /// 缓存的宽度
    width: f32,
    /// 缓存的高度
    height: f32,
}

/// 单个标签页定义
pub struct TabPage {
    /// 标签页标题
    pub title: String,
    /// 标签页内容模板（来自 UI 文件中的子组件）
    pub content_template: Option<Component>,
    /// T4：命名内容模板池中的引用键（页以 `type` 键选模板，内容构建/渲染时从池惰性解析填充）。
    /// 与 `content_template` 互斥优先：`content_template` 为内联内容，`template_key` 为引用命名模板。
    pub template_key: Option<String>,
    /// 标签页宽度（按标题文本自动计算：脚本感知估算；可被逐枚 `width` / 等宽策略覆写）
    pub width: f32,
    ///  该页是否声明过**逐枚** `width`（DSL `TabPage { width: 96 }` 或 `set_page_width`）。
    /// 声明过的页在 [`TabControl::refresh_page_widths`] 里保留声明值，ellipsis 溢出压缩仍会作用其上。
    pub custom_width: bool,
    /// 该页是否禁用：页签灰显、悬停不高亮、点击不切换（`select_page` 程序化切换不受限）
    pub disabled: bool,
    /// 该页是否被模型绑定隐藏：不渲染页签、不参与点击；选中项因隐藏而失效时自动钳制到可见页。
    /// 与 `disabled` 的区别：`disabled` 仍显示且可程序化选中，`hidden` 从标签条彻底消失。
    pub hidden: bool,
    /// 页的业务键值（DSL `value` / `active-value`），供 `Tab` 的 `active-value` 与
    /// `select_page_by_value` 定位，避免依赖易变的页序下标。
    pub value: String,
    /// 逐页 header 模板变量（DSL `TabPage { data-method: "GET" }` 或 `TabDynamicPage.vars`）。
    /// 在 `TabItemLayout` 实例化时替换 `{{field}}` / `$field`（如方法徽标、状态色），
    /// 使同一份标签头模板可渲染每页不同的复合内容（advice §23）。
    pub header_vars: HashMap<String, String>,
    /// 已创建的内容 widget 列表（用于交互，非容器模板的直接子组件）
    pub content_widgets: Vec<WidgetPtr>,
    /// content_widgets 中每个 widget 对应的 template_id（component.id）
    content_widget_ids: Vec<u64>,
    /// content_widgets 中每个 widget 对应的 DSL `id:`（无 id 的为空串，按索引与 content_widgets 对齐），
    /// 供页内子件按 id 寻址（同 [`CachedWidget::dsl_id`] 的用途）。
    content_dsl_ids: Vec<String>,
    /// 所有叶子组件的缓存（交互+非交互），避免每帧 create_widget
    cached_widgets: Vec<CachedWidget>,
    /// 按 template_id 索引的缓存 map，加速查找
    cached_widget_map: HashMap<u64, WidgetPtr>,
    /// 缓存的布局位置（避免每帧重新计算）
    cached_layout: Option<CachedLayout>,
}

/// 渲染内容时使用的信息（避免持有 RefCell borrow）
#[allow(clippy::large_enum_variant)] // 页签缓存枚举布局稳定
enum ContentInfo {
    // Widgets 载荷带上 `content_widget_ids`（按索引对齐，缺位给 0 = 恒等），
    // 渲染腿要能按 component.id 取每个页内子件自身的 `opacity`。
    Widgets(Vec<(u64, WidgetPtr)>),
    Template(Component),
    Title(String),
}

impl TabPage {
    pub fn new(title: &str) -> Self {
        // 改造前 `20.0 + title.len() as f32 * 9.0` 按 UTF-8 **字节**数估算——
        // 汉字 3 字节 ⇒ 每字 27px，而 13 号字实测约 13px，中文页签恒宽出一倍、
        // 8 枚就顶出溢出箭头。改按脚本感知估算（全角 1.0em / 半角 0.55em），下限 28px 保可点。
        let width = (20.0 + estimate_text_width(title, TAB_FONT)).max(28.0);
        Self {
            title: title.to_string(),
            content_template: None,
            template_key: None,
            width,
            custom_width: false,
            disabled: false,
            hidden: false,
            value: String::new(),
            header_vars: HashMap::new(),
            content_widgets: Vec::new(),
            content_widget_ids: Vec::new(),
            content_dsl_ids: Vec::new(),
            cached_widgets: Vec::new(),
            cached_widget_map: HashMap::new(),
            cached_layout: None,
        }
    }
}

///  分屏落点方位：把标签拖到内容区某一侧即请求向该方向分栏（`Center`＝落在中间，不分屏）。
/// 结构上以「嵌套 Tab 表达分栏」（DSL 无原生 Dock）：被拖页移入副栏 `TabControl::split_pages`，
/// 内容区据 [`TabControl::split_vertical`] 与 [`TabControl::split_ratio`] 分左右/上下两块。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitZone {
    /// 内容区左缘：与主栏左右分栏（副栏在左）。
    Left,
    /// 内容区右缘：与主栏左右分栏（副栏在右）。
    Right,
    /// 内容区上缘：与主栏上下分栏（副栏在上）。
    Top,
    /// 内容区下缘：与主栏上下分栏（副栏在下）。
    Bottom,
    /// 内容区中部：不分屏（仅切换当前页）。
    Center,
}

///  分屏栏位：内容区在分屏态下被划为两块——`Main`（主栏页所在）与 `Split`（副栏页所在）。
/// 交互路由、内容构建与渲染均按栏位取各自矩形与页集合，未分屏时只有 `Main`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabPane {
    /// 主栏（历史唯一路径，几何与行为与未分屏逐字一致）。
    Main,
    /// 分屏副栏。
    Split,
}

/// Tab 选项卡组件
pub struct TabControl {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    /// DSL 声明的字符串标识（`id: xxx`），供 WidgetFactory::with_tab_by_id 命令式定位实例
    pub id: String,

    /// 标签页列表（使用 RefCell 以便在 render(&self) 中创建缓存 widget）
    pages: RefCell<Vec<TabPage>>,
    /// 当前选中的标签页索引
    pub selected_index: usize,
    /// 声明式 `current: {{field}}` 最近一次下发的索引（advice #52）。
    /// 同一帧内 `pages` 与 `current` 绑定下发顺序不固定；页集合重注会重置 selected_index，
    /// 故记住绑定目标，在页集合变化后重放，确保 `current` 始终高于 `pages` 的旧选中态。
    pub bound_current: Option<usize>,
    /// 标签栏高度
    pub tab_height: f32,
    /// 标签条**主轴长度**（横向=Top/Bottom 沿 x 的长、竖向=Left/Right 沿 y 的长）。
    /// 与 [`tab_height`](Self::tab_height)（交叉轴厚度）对称：后者管条带多厚，前者管条带多长。
    /// `None`（缺省）= 取 Tab 组件自身主轴尺寸（`width`/`height`），全量存量 UI 零回归；
    /// `Some(px)` 时标签条收窄/缩短到该长度，内容区（[`content_rect`](Self::content_rect)）不受影响、仍占全宽。
    /// px 与 % 均可（% 在构建期按 Tab 自身主轴尺寸换算），见 `create_widget` 的 `tab-width` 消费臂。
    pub tab_width: Option<f32>,
    ///  页签内边距（DSL `tab-padding`，页签宽 = 文字宽 + 2×该值，下限 `TAB_ITEM_MIN_WIDTH`）。
    /// 改造前是死字段（`16.0` 全仓零消费点、DSL 写了不报错也不生效），本批接通；
    /// `None`（未声明）时沿用缺省算式 `20 + estimate_text_width`（存量零回归）。
    pub tab_padding: Option<f32>,
    ///  整条等宽页签（DSL `tab-item-width`）。`Some(px)` 时所有页签主轴宽统一取该值，
    /// 配合 `elide` 即得「窄页签省略号」，无需新渲染代码；`None` 时按标题/内边距策略逐枚折算。
    pub tab_item_width: Option<f32>,
    ///  溢出形态（`scroll` 缺省 / `ellipsis` 缩略），见 [`TabOverflow`]。
    pub tab_overflow: TabOverflow,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 当前悬停的标签索引
    pub hovered_tab: Option<usize>,
    /// 当前悬停的关闭按钮(×)所属标签索引
    pub hovered_close: Option<usize>,
    /// 添加按钮(+)是否悬停
    pub hovered_add: bool,
    /// 标签条溢出滚动「首箭头」是否悬停
    pub hovered_scroll_prev: bool,
    /// 标签条溢出滚动「末箭头」是否悬停
    pub hovered_scroll_next: bool,
    /// 溢出滚动「首箭头」图标（横向=左 / 竖向=上），可经属性 `scroll-arrow-prev` 配置
    pub scroll_arrow_prev: String,
    /// 溢出滚动「末箭头」图标（横向=右 / 竖向=下），可经属性 `scroll-arrow-next` 配置
    pub scroll_arrow_next: String,
    /// 是否可关闭（每个标签显示 × 删除按钮，默认 false）
    pub closable: bool,
    /// 是否可添加（末尾显示 + 按钮，默认 false）
    pub addable: bool,
    /// 是否允许点击切换页（默认 true）。`false` 时点击主栏/副栏页签主体均不再切换
    /// （×/＋/滚动箭头不受影响），仅程序化 [`TabControl::select_page`] / [`TabControl::select_split_page`]
    /// 仍可切换——受控切换语义（配合 `@change` 做离开守卫回锁）。
    pub switchable: bool,
    /// 标签条视觉风格（Card 卡片 / Line 无边框下划线），默认 Card
    pub tab_style: TabStyle,
    /// T2/T3：标签栏摆放方位（Top 默认 / Bottom / Left / Right）。
    /// 内容区与标签条的划分、命中坐标折算均依此计算（见 `content_rect`/`strip_rect`）。
    pub tab_position: TabPosition,
    /// T1：标签项自定义模板子树（`Tab { TabItemLayout {…} }` 采集而来）。
    /// 为 Some 时每个标签的**外观**由该模板子树即时渲染（可组合图标/文字/角标），
    /// 标签宽度按模板声明尺寸折算；为 None 时维持"仅标题文字"的现状。
    pub item_template: Option<Component>,
    /// 标签条左/上侧附加操作插槽（`Tab { TabLeading {…} }`，advice §24）。
    /// 占用条带主轴固定长度，不参与标签滚动/裁剪；可含 Button / Label / Image 等。
    pub leading_slot: Option<Component>,
    /// 标签条右/下侧附加操作插槽（`Tab { TabTrailing {…} }`，advice §24）。
    pub trailing_slot: Option<Component>,
    /// T4：命名内容模板池（`Tab { TabTemplate { name/type: "k" } {…} }` 采集而来）。
    /// 页以 `type` 键引用池内模板作为内容；`set_pages_from_data` 据数据项实例化占位后批量建页。
    /// 池与页解耦，采集顺序无关（引用在内容构建/渲染时惰性解析）。
    pub templates: RefCell<HashMap<String, Component>>,
    /// 是否按下
    is_pressed: bool,

    /// 背景颜色
    pub background_color: Option<ColorStyle>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 边框宽度
    pub border_width: Option<f32>,
    /// 标签条背景色（DSL `tab-bg-color`）：Card=头部条带底色、Line=条带底色。
    /// 未声明时 Card 用主题 background、Line 沿用旧档（background-color → surface），存量零回归。
    pub tab_bg_color: Option<String>,
    /// 标签常规文本色（DSL `tab-text-color`）：未选中且未禁用页签的文字色。
    /// 未声明时沿用主题档（悬停实色 / 常规半透明 on_surface），存量零回归。
    pub tab_text_color: Option<String>,
    /// 选中标签文本色（DSL `tab-text-active-color`）：选中页签的文字色。
    /// 未声明时用主题主色（与选中强调条/下划线同源），存量零回归。
    pub tab_text_active_color: Option<String>,
    /// 页签字号（DSL `tab-font-size`）：缺省 `TAB_FONT`，同时作用于宽度估算与文字绘制。
    pub tab_font_size: f32,
    /// 选中页签加粗（DSL `tab-active-font-weight: "bold"`）：缺省 false（零回归）。
    pub tab_active_font_weight: bool,
    /// 页签间距（DSL `tab-item-spacing`）：缺省 `TAB_GAP`，同时作用于布局与命中。
    pub tab_item_spacing: f32,
    /// 选中页签底色（DSL `tab-active-bg-color`）：可选，用于白底行内标签的选中/按压高亮。
    pub tab_active_bg_color: Option<String>,
    /// 选中指示线位置（DSL `tab-indicator-position: "top" | "bottom"`）：默认 bottom（存量零回归）。
    /// `top` 时横向条带把 2px 主色线画在条带顶缘（对齐原型 `.req-tab.active::before`）。
    pub tab_indicator_top: bool,
    /// 页签间竖分隔线（DSL `tab-item-divider: true`）：默认 false（存量零回归）；
    /// Line 风格下在每个页签右缘画 1px `border_color`（对齐原型 `.req-tab` 的 `border-right`）。
    pub tab_item_divider: bool,
    /// 条带主轴起始内边距（DSL `padding-left` / `tab-strip-padding-left`）：默认 0（存量零回归）。
    /// advice #61：同时作用于页签排布起点、选中指示条起点、条带裁剪与点击命中（统一走
    /// `strip_content_main_start`），使首个页签可与上方表单控件左缘对齐。
    pub strip_padding_left: f32,
    /// 选中页签按下底色（DSL `tab-active-pressed-bg-color`）：可选，按压时覆盖 `tab-active-bg-color`。
    pub tab_active_pressed_bg_color: Option<String>,
    /// 当前按下的页签索引（供按压底色与 `:active` 语义使用）；未按下为 None。
    pub pressed_tab: Option<usize>,
    /// 当前选中的业务键值（DSL `active-value`）：建帧时据 `TabPage.value` 选中对应页。
    pub active_value: String,
    /// 边框圆角
    pub border_radius: f32,
    /// 内容区域滚动偏移
    pub scroll_offset: f32,
    /// 标签条横向滚动偏移（px，>0 表示左侧有该宽度量的标签被滚出视口）。
    /// 仅当标签条总宽超出 Tab 宽度时可增大；命中/绘制均按此偏移折算。
    pub strip_scroll: f32,
    /// 标签条溢出滚动条滑块是否正在拖拽
    is_strip_dragging: bool,
    /// 滚动条滑块拖拽按下点相对滑块左缘的偏移（px）
    strip_drag_grab_x: f32,
    /// 内容 widget 构建时相对「栏位内容矩形内缩 8px」的 y 偏移（按 content_widgets 索引对齐，两栏各一份）。
    /// 渲染时直接求 `pane_content_rect().y + 8 + rel_y - pane_scroll` 并**持久化到 widget 几何**，
    /// 使宿主作用域/命中链/拖选链与画面严格同坐标（不再临时平移后复原造成光标错位）。
    content_rel_y: RefCell<[Vec<f32>; 2]>,
    /// 内容实际高度（用于判断是否需要滚动条）
    pub content_total_height: f32,
    /// 页面模板子树的「继承底色来源」映射（component.id → BgSource）。
    /// 以 TabControl 自身 background-color 为种子沿当前页模板计算，供内部无显式底色 Label 注入。
    inner_bg_map: RefCell<HashMap<u64, crate::component::widget::label::BgSource>>,

    ///  分屏副栏页（空＝未分屏，内容区逐字走原单组渲染路径，零回归）。
    split_pages: RefCell<Vec<TabPage>>,
    ///  分屏方向：`true`＝左右分栏，`false`＝上下分栏。
    pub split_vertical: bool,
    ///  副栏主轴占比（0..1，主:副 = (1-ratio):ratio）。
    pub split_ratio: f32,
    ///  副栏当前选中页索引。
    pub split_selected: usize,
    ///  副栏内容区垂直滚动偏移（与主栏 `scroll_offset` 独立）。
    split_scroll: f32,
    ///  分屏分隔条是否正在拖拽（指针跟随的「自理拖拽」，不进 DnD 总线）。
    split_dragging: bool,
    ///  分屏分隔条是否被悬停（高亮反馈）。
    split_bar_hover: bool,
    ///  拖拽悬停期间登记的**分屏预览意图**（四缘高亮）；`None` = 无。
    drag_preview_zone: Option<SplitZone>,
    ///  后续增强：本次拖拽的**起拖源是否在副栏迷你标签条**。
    /// 命中副栏页标题起拖时置真——落点解析据此在「副栏页序 / 副栏合回主栏」与主栏语义间分流。
    /// 每次 [`hit_drag_item`](TabControl::hit_drag_item) 起拖评估时重算，无需显式复位。
    drag_from_split: std::cell::Cell<bool>,

    /// 标签页是否由 `set_pages_from_data` 以数据驱动（动态页）。
    /// 整树重建（resize / 布局绑定变化）会用 DSL 重新构建 Tab：静态 DSL 页随树自然重建，
    /// 但命令式注入的动态页 DSL 里没有、重建后即丢失。据此位标记，`build_widgets_for_view_sync`
    /// 在重建前抓取动态页数据、重建后原样回注，使「编辑器标签条」这类动态可关闭标签不随重建消失。
    pub is_data_driven: bool,
    /// 最近一次 `set_pages_from_data` 的输入数据（回注源）；仅 `is_data_driven` 为真时有意义。
    last_data_pages: Vec<TabDynamicPage>,

    /// 页内 Splitter 等内容子件冒泡的语义事件（@input/@change），供 registry 取出后派发。
    /// 页内子件不进主注册表、其事件源 id 只有 Tab 侧知道（template_id / content_widget_ids），
    /// 故由 Tab 造事件并按同款链路上抛（与 ScrollView / Dialog 的 pending_events 一致）。
    pending_events: Vec<crate::event::event::Event>,

    /// advice #44：页内 Select 展开/收起时冒泡的 Overlay 注册/注销请求（同 ScrollView 口径）。
    /// 页内 Select 不在主注册表，必须借 Tab 把 OverlayEntry 递给 registry，
    /// 否则下拉面板既画不出也接不到后续选项点击。
    pending_overlay: Vec<crate::component::widget::scrollview::InnerSelectOverlayReq>,
    /// Overlay 面板贴底上翻所需的窗口逻辑视口（由 registry 在按下时同步，同 ScrollView）。
    pub viewport_width: f32,
    pub viewport_height: f32,

    /// 页签标题省略号方向：`start`/`middle`/`end`；空串=不截断（标题按原宽度绘制）。
    /// 与 Label/Button/Table/List 同口径，统一走 `text_overflow::wrap_and_elide`。
    pub elide: String,
    /// 页签标题最大行数：页签为单行文本，此项与其余文本件统一存在；`>0` 时按宽度截断。
    pub max_lines: usize,
}

impl TabControl {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            id: String::new(),
            pages: RefCell::new(Vec::new()),
            selected_index: 0,
            bound_current: None,
            tab_height: 36.0,
            tab_width: None,
            tab_padding: None,
            tab_item_width: None,
            tab_overflow: TabOverflow::Scroll,
            is_focused: false,
            hovered_tab: None,
            hovered_close: None,
            hovered_add: false,
            hovered_scroll_prev: false,
            hovered_scroll_next: false,
            scroll_arrow_prev: "<".to_string(),
            scroll_arrow_next: ">".to_string(),
            closable: false,
            addable: false,
            switchable: true,
            tab_style: TabStyle::Card,
            tab_position: TabPosition::Top,
            item_template: None,
            leading_slot: None,
            trailing_slot: None,
            templates: RefCell::new(HashMap::new()),
            is_pressed: false,
            background_color: None,
            border_color: None,
            border_width: None,
            tab_bg_color: None,
            tab_text_color: None,
            tab_text_active_color: None,
            tab_font_size: TAB_FONT,
            tab_active_font_weight: false,
            tab_item_spacing: TAB_GAP,
            tab_active_bg_color: None,
            tab_indicator_top: false,
            tab_item_divider: false,
            strip_padding_left: 0.0,
            tab_active_pressed_bg_color: None,
            pressed_tab: None,
            active_value: String::new(),
            border_radius: 0.0,
            scroll_offset: 0.0,
            strip_scroll: 0.0,
            is_strip_dragging: false,
            strip_drag_grab_x: 0.0,
            content_rel_y: RefCell::new([Vec::new(), Vec::new()]),
            content_total_height: 0.0,
            inner_bg_map: RefCell::new(HashMap::new()),
            split_pages: RefCell::new(Vec::new()),
            split_vertical: true,
            split_ratio: 0.5,
            split_selected: 0,
            split_scroll: 0.0,
            split_dragging: false,
            split_bar_hover: false,
            drag_preview_zone: None,
            drag_from_split: std::cell::Cell::new(false),
            is_data_driven: false,
            last_data_pages: Vec::new(),
            pending_events: Vec::new(),
            pending_overlay: Vec::new(),
            viewport_width: 0.0,
            viewport_height: 0.0,
            elide: String::new(),
            max_lines: 0,
        }
    }

    /// 按声明的 `elide`/`max-lines` 折算页签标题的显示文本。
    /// 未声明（elide 为空且 max_lines==0）时原样返回（零回归）；否则以 `avail_w` 为可用宽度、
    /// TAB_FONT 为字号走 `wrap_and_elide`（页签单行，行数钳到 1）。
    ///  横向 `ellipsis` 模式下未声明省略号时**强制**尾省略——页签被压缩到贴字以下，
    /// 不强制截断就会原样画到框外字压字（`render_tab_item` 的 Label 分支不做裁剪）。
    fn display_title(&self, render: &dyn Render, title: &str, avail_w: f32) -> String {
        use crate::component::widget::text_overflow::{self, Elide};
        let mut mode = Elide::from_dsl(&self.elide);
        if !mode.is_active()
            && self.max_lines == 0
            && self.tab_overflow == TabOverflow::Ellipsis
            && !self.is_vertical()
        {
            mode = Elide::End;
        }
        if !mode.is_active() && self.max_lines == 0 {
            return title.to_string();
        }
        text_overflow::wrap_and_elide(render, title, self.font_size(), avail_w.max(1.0), Some(1), mode)
            .into_iter()
            .next()
            .unwrap_or_else(|| title.to_string())
    }

    // ======================== ：页签宽策略 ========================

    /// 单页固有主轴宽（横向）：按当前声明折算——
    /// `tab-item-width`（整条等宽）> `tab-padding`（文字宽 + 2×pad，下限 [`TAB_ITEM_MIN_WIDTH`]）
    /// > 缺省算式（`20 + estimate_text_width`）。
    fn page_width_for(&self, title: &str) -> f32 {
        if let Some(w) = self.tab_item_width {
            return w.max(TAB_ITEM_MIN_WIDTH);
        }
        if let Some(pad) = self.tab_padding {
            return (estimate_text_width(title, self.font_size()) + pad * 2.0).max(TAB_ITEM_MIN_WIDTH);
        }
        (20.0 + estimate_text_width(title, self.font_size())).max(28.0)
    }

    ///  按当前声明重算各页主轴宽（横向）。声明过逐枚 `width` 的页保留声明值；
    /// `ellipsis` 模式再把全部页签（含声明宽）压回视口内：等分 `strip_main_extent` 扣 gap 的份额。
    /// `TabItemLayout` 模板路径不受本方法影响（模板宽度另有 [`Self::set_item_template`] 口径）。
    pub fn refresh_page_widths(&mut self) {
        if self.item_template.is_some() {
            return;
        }
        let mut pages = self.pages.borrow_mut();
        for p in pages.iter_mut() {
            if !p.custom_width {
                p.width = self.page_width_for(&p.title);
            }
        }
        // ellipsis 只对横向生效（竖向页签主轴是固定行高，压行高会让文字掉出卡片）
        if self.tab_overflow == TabOverflow::Ellipsis && !self.is_vertical() && !pages.is_empty() {
            let n = pages.len() as f32;
            // 页签总长 = Σ宽 + n×TAB_GAP ≤ strip_main_extent 才不出箭头，故单页份额 = (extent − n×gap)/n
            let cap = ((self.strip_main_extent() - self.item_spacing() * n) / n).max(1.0);
            for p in pages.iter_mut() {
                p.width = p.width.min(cap);
            }
        }
    }

    ///  逐枚页签宽（DSL `TabPage { width: 96 }` / 命令式同款）。声明页在
    /// [`Self::refresh_page_widths`] 里不被策略覆写（ellipsis 溢出压缩除外）。
    pub fn set_page_width(&mut self, index: usize, width: f32) {
        if let Some(p) = self.pages.borrow_mut().get_mut(index) {
            p.width = width.max(TAB_ITEM_MIN_WIDTH);
            p.custom_width = true;
        }
    }

    /// 添加标签页
    pub fn add_page(&mut self, title: &str) -> usize {
        // 按当前页签宽策略折算（新页跟既有页同一口径，`tab-item-width` 等宽声明对新页同样生效）
        let mut page = TabPage::new(title);
        page.width = self.page_width_for(title);
        let pages = self.pages.get_mut();
        let index = pages.len();
        pages.push(page);
        index
    }

    /// 添加带模板的标签页
    pub fn add_page_with_template(&mut self, title: &str, template: Component) -> usize {
        let mut page = TabPage::new(title);
        page.width = self.page_width_for(title);
        page.content_template = Some(template);
        let pages = self.pages.get_mut();
        let index = pages.len();
        pages.push(page);
        index
    }

    // ========== T4：命名内容模板池 + type 键 + data 驱动动态页 ==========

    /// 注册一个命名内容模板到模板池（键为 DSL `TabTemplate` 的 name/type）。
    /// 供 TabPage 以 `type` 键引用，或 `set_pages_from_data` 据数据实例化。
    pub fn register_template(&mut self, name: &str, template: Component) {
        self.templates.borrow_mut().insert(name.to_string(), template);
    }

    /// 新增一个以命名模板为内容的标签页：记录 `type` 键，内容在构建/渲染时从池惰性解析（见 `resolve_page_template`）。
    pub fn add_page_with_type(&mut self, title: &str, type_key: &str) -> usize {
        let mut page = TabPage::new(title);
        page.width = self.page_width_for(title);
        page.template_key = Some(type_key.to_string());
        let pages = self.pages.get_mut();
        let index = pages.len();
        pages.push(page);
        index
    }

    /// 命令式设置某页禁用态：页签灰显、点击不切换（程序化 `select_page` 不受限）。
    /// DSL 构建期的 `disabled` 属性走同一路径（`create_widget` 的 TabPage/TabItem 分支）。
    pub fn set_page_disabled(&mut self, index: usize, disabled: bool) {
        if let Some(page) = self.pages.borrow_mut().get_mut(index) {
            page.disabled = disabled;
        }
    }

    /// 查询某页是否禁用（索引越界返回 `false`）。
    pub fn is_page_disabled(&self, index: usize) -> bool {
        self.pages.borrow().get(index).map(|p| p.disabled).unwrap_or(false)
    }

    /// 解析某页的内容模板子树：优先内联 `content_template`，否则按 `template_key` 从命名池取（T4）。
    /// 借用 self.templates（与 self.pages 为不同 RefCell），可在持有 pages 只读借用时安全调用。
    fn resolve_page_template(&self, page: &TabPage) -> Option<Component> {
        if let Some(t) = &page.content_template {
            return Some(t.clone());
        }
        if let Some(k) = &page.template_key {
            return self.templates.borrow().get(k).cloned();
        }
        None
    }

    /// T4：以数据列表重建标签页（data 驱动动态页）。
    /// 每项据 `type_key` 从命名模板池取模板并用 `vars` 实例化其中的 `{{field}}` 占位作为该页内容；
    /// 池内暂无对应键时退化为仅记录引用（后续注册同名模板后仍可惰性解析）。会清空既有页与选中/滚动/悬停态。
    /// 分屏副栏同步复位——页集合以输入数据为唯一权威源，保留旧副栏页会使同名页
    /// 双栏重复；应用侧的分屏形态应存模型并经 [`move_tab_to_split`](Self::move_tab_to_split) 重放。
    pub fn set_pages_from_data(&mut self, items: Vec<TabDynamicPage>) {
        // 记录输入数据并置动态位：供整树重建前 `data_pages_snapshot` 抓取、重建后回注。
        self.last_data_pages = items.clone();
        self.is_data_driven = true;
        let new_pages: Vec<TabPage> = {
            let templates = self.templates.borrow();
            items
                .iter()
                .map(|it| {
                    let mut page = TabPage::new(&it.title);
                    // 动态页 vars 同时驱动内容模板与逐页 header 模板（advice §23）。
                    page.header_vars = it.vars.clone();
                    match templates.get(&it.type_key) {
                        Some(tpl) => page.content_template = Some(instantiate_template(tpl, &it.vars)),
                        None => page.template_key = Some(it.type_key.clone()),
                    }
                    page
                })
                .collect()
        };
        *self.pages.borrow_mut() = new_pages;
        // advice #33：动态页按逐页 header_vars 折算模板宽度（与静态页 apply_item_template 同口径）；
        // 若缺此步，首屏 `pages: {{…}}` 注入的动态页会沿用默认窄宽，方法徽标与标题互相压字。
        if let Some(tpl) = self.item_template.clone() {
            let mut pages = self.pages.borrow_mut();
            for page in pages.iter_mut() {
                page.width = self.estimate_item_width_with_vars(&tpl, &page.title, &page.header_vars);
            }
        } else {
            // 动态页同样吃当前页签宽策略（等宽 / padding / ellipsis 压缩），与静态 DSL 页同口径
            self.refresh_page_widths();
        }
        // 副栏随全量重注清空（详见函数注释），分屏参数一并复位到未分屏态。
        self.split_pages.borrow_mut().clear();
        self.split_selected = 0;
        self.split_ratio = 0.5;
        // advice #52：页集合重注后重放 `current` 绑定目标（若已下发）
        let n = self.pages.borrow().len();
        self.selected_index = self.bound_current.unwrap_or(0).min(n.saturating_sub(1));
        self.strip_scroll = 0.0;
        self.hovered_tab = None;
        self.hovered_close = None;
        self.hovered_add = false;
    }

    /// 抓取当前动态页数据、选中索引与分屏态（仅 `is_data_driven` 为真时返回 `Some`）。
    /// 供 [`crate::ui::widget_factory`] 整树重建前保存、重建后经 `restore_data_pages` 回注，
    /// 使命令式注入的标签页与分屏形态不随 `widget_registry.clear()` 丢失。静态 DSL 页返回 `None`（不干预）。
    /// 分屏态一并快照——否则重建后 `restore_data_pages` 会走 `set_pages_from_data` 清空副栏
    /// 却不重放分屏，使设计器分屏被抹平回主栏（真机回归）。
    pub fn data_pages_snapshot(&self) -> Option<(Vec<TabDynamicPage>, usize, TabSplitState)> {
        if !self.is_data_driven {
            return None;
        }
        let split = TabSplitState {
            titles: self.split_page_titles(),
            vertical: self.split_vertical,
            selected: self.split_selected,
            ratio: self.split_ratio,
        };
        Some((self.last_data_pages.clone(), self.selected_index, split))
    }

    /// 回注动态页数据、恢复选中索引与分屏态（整树重建后调用）。`set_pages_from_data` 会把选中/副栏重置，
    /// 故先全量重注再按快照副栏标题重放 `move_tab_to_split`，最后钳制主/副选中索引与比例。
    pub fn restore_data_pages(&mut self, items: Vec<TabDynamicPage>, selected: usize, split: TabSplitState) {
        self.set_pages_from_data(items);
        // 重放分屏：按副栏标题在主栏反查索引并移入副栏（标题已不存在则自然跳过）。
        for title in &split.titles {
            if let Some(i) = self.page_index_of_title(title) {
                let zone = if split.vertical { SplitZone::Right } else { SplitZone::Bottom };
                self.move_tab_to_split(i, zone);
            }
        }
        if self.has_split() {
            let sn = self.split_pages.borrow().len();
            self.split_selected = if sn == 0 { 0 } else { split.selected.min(sn - 1) };
            self.split_ratio = split.ratio;
        }
        let n = self.pages.borrow().len();
        // advice #52：声明式 `current` 优先于页集合快照的旧选中态
        self.selected_index = self.bound_current.unwrap_or(selected).min(n.saturating_sub(1));
    }

    // ========== T1：标签项自定义模板（嵌入 DSL） ==========

    /// 采集标签项自定义模板并重算各页宽度（模板文字含 `{{title}}` / `{{field}}` 时按各页标题与逐页变量折算）。
    /// 由 `create_widget` 的 Tab 分支在收集到 `TabItemLayout` 子节点后调用。
    pub fn set_item_template(&mut self, template: Component) {
        self.apply_item_template(template);
    }

    /// 读取指定页的逐页 header 变量快照（advice #33）：静态 `TabPage { data-* }`、
    /// 命令式 `set_tab_item_vars` 与声明式 `pages: {{field}}` 三条通道同口径。
    pub fn page_header_vars(&self, index: usize) -> Option<HashMap<String, String>> {
        self.pages.borrow().get(index).map(|p| p.header_vars.clone())
    }

    /// 设置逐页 header 模板变量并重算该页宽度（advice §23）。
    /// 业务可写 `tab.set_tab_item_vars(i, [("method".into(), "GET".into())].into())`
    /// 让方法徽标等复合 header 随页数据切换；静态 DSL 页可用 `TabPage { data-method: "GET" }`。
    pub fn set_tab_item_vars(&mut self, index: usize, vars: HashMap<String, String>) {
        let width = {
            let mut pages = self.pages.borrow_mut();
            let Some(page) = pages.get_mut(index) else { return; };
            page.header_vars = vars;
            self.item_template.as_ref()
                .map(|t| self.estimate_item_width_with_vars(t, &page.title, &page.header_vars))
        };
        if let Some(w) = width {
            if let Some(page) = self.pages.borrow_mut().get_mut(index) {
                page.width = w;
            }
        }
    }

    /// advice #33：更新静态 `TabPage { data-*={{field}} }` 的单个逐页 header 变量并重算页宽，
    /// 供 `apply_attr_bindings` 声明式回灌计数 pill 等逐页条件模板。
    pub fn set_page_header_var(&mut self, index: usize, key: &str, value: String) {
        let width = {
            let mut pages = self.pages.borrow_mut();
            let Some(page) = pages.get_mut(index) else { return; };
            page.header_vars.insert(key.to_string(), value);
            self.item_template.as_ref()
                .map(|t| self.estimate_item_width_with_vars(t, &page.title, &page.header_vars))
        };
        if let Some(w) = width {
            if let Some(page) = self.pages.borrow_mut().get_mut(index) {
                page.width = w;
            }
        }
    }

    /// 应用标签项模板并按逐页 header 变量重算全部页宽。
    fn apply_item_template(&mut self, template: Component) {
        // 先只读收集各页宽度，避免边借边改
        let widths: Vec<f32> = {
            let pages = self.pages.borrow();
            pages.iter().map(|p| self.estimate_item_width_with_vars(&template, &p.title, &p.header_vars)).collect()
        };
        {
            let mut pages = self.pages.borrow_mut();
            for (i, w) in widths.into_iter().enumerate() {
                if let Some(p) = pages.get_mut(i) {
                    p.width = w;
                }
            }
        }
        self.item_template = Some(template);
    }

    /// 模板整体宽度估算：内容节点宽度 + 左右内边距（16px），下限 40px。
    fn estimate_item_width_with_vars(
        &self, comp: &Component, title: &str, vars: &HashMap<String, String>,
    ) -> f32 {
        (self.estimate_node_width_with_vars(comp, title, vars) + 16.0).max(40.0)
    }

    /// T3：竖向标签项主轴（垂直）固有高度：内容节点高度 + 上下内边距（12px），下限 32px。
    fn estimate_item_height(&self, comp: &Component) -> f32 {
        (self.estimate_node_height(comp) + 12.0).max(32.0)
    }

    /// 递归估算一个模板节点的固有高度（竖向标签栏主轴折算，不依赖 render 上下文）。
    fn estimate_node_height(&self, comp: &Component) -> f32 {
        match comp.tag.as_str() {
            "VLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let sum: f32 = comp.children.iter().map(|c| self.estimate_node_height(c)).sum();
                sum + space * comp.children.len().saturating_sub(1) as f32
            }
            "HLayout" | "BoxLayout" => comp
                .children
                .iter()
                .map(|c| self.estimate_node_height(c))
                .fold(0.0f32, f32::max),
            "Label" | "Text" => self.get_attr_px(comp, "font-size").unwrap_or(self.font_size()),
            _ => self.get_attr_px(comp, "height").unwrap_or(self.font_size()),
        }
    }

    /// 递归估算一个模板节点的固有宽度（不依赖 render 上下文，供命中测试前的宽度折算）。
    ///  Label/Text 分支**优先取节点自己声明的 `width`**（改造前只有 `_ =>` 兜底分支
    /// 读 width，模板里写死宽度的页签被 0.62 系数算窄 ⇒ 4 字以上中文标题必字压字）；
    /// 文字估算系数按脚本分开（全角 1.0em / 半角 0.55em，改造前的 0.62 是按拉丁文标定的）。
    #[allow(dead_code)] // 无逐页变量的纯函数口径，单测用于钉住默认宽度估算
    fn estimate_node_width(&self, comp: &Component, title: &str) -> f32 {
        self.estimate_node_width_with_vars(comp, title, &HashMap::new())
    }

    fn estimate_node_width_with_vars(
        &self, comp: &Component, title: &str, vars: &HashMap<String, String>,
    ) -> f32 {
        // advice #33：逐页条件表达式命中 hidden/visible 的节点不占宽、不留间距。
        if self.item_node_hidden(comp, title, vars) {
            return 0.0;
        }
        match comp.tag.as_str() {
            "HLayout" | "BoxLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let visible: Vec<&Component> = comp.children.iter()
                    .filter(|c| !self.item_node_hidden(c, title, vars)).collect();
                let sum: f32 = visible.iter()
                    .map(|c| self.estimate_node_width_with_vars(c, title, vars)).sum();
                sum + space * visible.len().saturating_sub(1) as f32
            }
            "VLayout" => comp
                .children
                .iter()
                .filter(|c| !self.item_node_hidden(c, title, vars))
                .map(|c| self.estimate_node_width_with_vars(c, title, vars))
                .fold(0.0f32, f32::max),
            "Label" | "Text" => {
                if let Some(w) = self.get_attr_px(comp, "width") {
                    return w;
                }
                let text = self.resolve_item_text_with_vars(comp, title, vars);
                let fs = self.get_attr_px(comp, "font-size").unwrap_or(self.font_size());
                estimate_text_width(&text, fs)
            }
            _ => {
                if let Some(w) = self.get_attr_px(comp, "width") {
                    w
                } else {
                    estimate_text_width(title, self.font_size())
                }
            }
        }
    }

    /// 解析模板 Label 文本：`{{title}}`/`${title}`/`{title}` 替换为该页标题或逐页 header_vars；空文本回退标题。
    fn resolve_item_text_with_vars(
        &self, comp: &Component, title: &str, vars: &HashMap<String, String>,
    ) -> String {
        let raw = match comp.attributes.get("text") {
            // 整值插值 `text: {{title}}` / `text: {{method}}` 的词法形态是 Interpolation(字段名)，
            // 直接查页标题与该页 header_vars（估算宽度与实例化渲染必须同口径）。
            Some(AttrValue::Interpolation(name)) => {
                let key = name.trim();
                return if key == "title" {
                    title.to_string()
                } else {
                    key.strip_prefix("row.").and_then(|k| vars.get(k))
                        .or_else(|| vars.get(key))
                        .cloned()
                        .unwrap_or_else(|| title.to_string())
                };
            }
            Some(AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Template(s)
            | AttrValue::Expression(s)) => s.clone(),
            // 未声明 text 属性时回退页标题（兼容旧模板）；显式 `text: ""` 是装饰性节点
            // （dirty 圆点/指示线），必须保持空文本，不得回退标题，否则会重绘一份标题压字（advice #39）。
            None => return title.to_string(),
            _ => return String::new(),
        };
        self.resolve_item_vars(&raw, title, vars)
    }

    /// 把 header 模板里的 `{{title}}` / `{{field}}` / `${field}` / `$row.field` 逐项替换为
    /// 当前页标题与该页 `header_vars`；未命中的占位原样保留（避免误清空）。
    fn resolve_item_vars(&self, raw: &str, title: &str, vars: &HashMap<String, String>) -> String {
        let bytes = raw.as_bytes();
        let mut out = String::with_capacity(raw.len());
        let mut i = 0usize;
        while i < bytes.len() {
            // {{...}} 双花括号形态
            if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'{' {
                if let Some(rel) = raw[i + 2..].find("}}") {
                    let key = raw[i + 2..i + 2 + rel].trim();
                    let val = if key == "title" {
                        Some(title)
                    } else {
                        key.strip_prefix("row.").and_then(|k| vars.get(k))
                            .or_else(|| vars.get(key))
                            .map(String::as_str)
                    };
                    match val {
                        Some(v) => out.push_str(v),
                        None => out.push_str(&raw[i..i + 2 + rel + 2]),
                    }
                    i += 2 + rel + 2;
                    continue;
                }
            }
            // ${...} 形态
            if i + 1 < bytes.len() && bytes[i] == b'$' && bytes[i + 1] == b'{' {
                if let Some(rel) = raw[i + 2..].find('}') {
                    let key = raw[i + 2..i + 2 + rel].trim();
                    let val = if key == "title" { Some(title) } else { vars.get(key).map(String::as_str) };
                    match val {
                        Some(v) => out.push_str(v),
                        None => out.push_str(&raw[i..i + 2 + rel + 1]),
                    }
                    i += 2 + rel + 1;
                    continue;
                }
            }
            // $field / $row.field 形态（标识符紧接 $）
            if bytes[i] == b'$' && i + 1 < bytes.len()
                && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_')
            {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_' || bytes[end] == b'.')
                {
                    end += 1;
                }
                let key = &raw[start..end];
                let val = if key == "title" {
                    Some(title)
                } else {
                    key.strip_prefix("row.").and_then(|k| vars.get(k))
                        .or_else(|| vars.get(key))
                        .map(String::as_str)
                };
                match val {
                    Some(v) => out.push_str(v),
                    None => out.push_str(&raw[i..end]),
                }
                i = end;
                continue;
            }
            let ch = raw[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
        out
    }

    /// 读取 header 模板节点上的字符串型属性（支持 String / Color / Interpolation / Template / Number / Bool）。
    fn item_attr_str(&self, comp: &Component, key: &str) -> Option<String> {
        match comp.attributes.get(key)? {
            AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Interpolation(s)
            | AttrValue::Template(s) | AttrValue::Expression(s) => Some(s.clone()),
            AttrValue::Number(n, _) => Some(format!("{}", n)),
            AttrValue::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }

    /// advice #33：按逐页 `header_vars` 求值 `TabItemLayout` 模板节点上的条件属性
    /// （`hidden: {{dirty == 0}}` / `visible: {{count > 0}}` / `hidden: "true"`）。
    /// 复用 `interp` 的唯一表达式求值器；任何求值失败出一次定向诊断并按「不隐藏」保守处理。
    fn item_node_hidden(&self, comp: &Component, title: &str, vars: &HashMap<String, String>) -> bool {
        use huiyu_gui_ui::tree::interp;
        let lookup = |name: &str| -> Option<String> {
            if name == "title" {
                Some(title.to_string())
            } else {
                // 逐页 header_vars 是稀疏字典：未声明的计数/布尔变量在条件求值中按 0 处理
                // （`count == 0` / `dirty == 0` 天然隐藏），避免无变量的页签误报「未知字段」诊断。
                Some(
                    name.strip_prefix("row.").and_then(|k| vars.get(k))
                        .or_else(|| vars.get(name))
                        .cloned()
                        .unwrap_or_else(|| "0".to_string()),
                )
            }
        };
        let eval_cond = |raw: &str, is_expr: bool| -> Option<bool> {
            let src = if is_expr || raw.contains("{{") {
                let wrapped = if raw.contains("{{") {
                    raw.to_string()
                } else {
                    format!("{{{{{}}}}}", raw)
                };
                let (out, diag) = interp::render_template(&wrapped, &lookup);
                if let Some(d) = diag {
                    interp::warn_diag_once(&wrapped, &d);
                    return None;
                }
                out
            } else {
                raw.to_string()
            };
            Some(interp::truth_of_text(&src))
        };
        if let Some(v) = comp.attributes.get("hidden") {
            let (raw, is_expr) = match v {
                AttrValue::Bool(b) => (b.to_string(), false),
                AttrValue::Expression(s) => (s.clone(), true),
                _ => (self.item_attr_str(comp, "hidden").unwrap_or_default(), false),
            };
            if eval_cond(&raw, is_expr).unwrap_or(false) {
                return true;
            }
        }
        if let Some(v) = comp.attributes.get("visible") {
            let (raw, is_expr) = match v {
                AttrValue::Bool(b) => (b.to_string(), false),
                AttrValue::Expression(s) => (s.clone(), true),
                _ => (self.item_attr_str(comp, "visible").unwrap_or_default(), false),
            };
            if !eval_cond(&raw, is_expr).unwrap_or(true) {
                return true;
            }
        }
        false
    }

    /// 按当前页变量实例化整棵 header 模板子树（含子件文本、颜色、尺寸与标识属性），
    /// 使 `TabItemLayout` 可组合「方法徽标 + 标题 + 关闭 × + 指示线」等逐页复合内容。
    fn instantiate_item_template(
        &self, template: &Component, title: &str, vars: &HashMap<String, String>,
    ) -> Component {
        let mut out = template.clone();
        for map in [
            &mut out.attributes,
            &mut out.hover_attributes,
            &mut out.clicked_attributes,
            &mut out.pressed_attributes,
            &mut out.active_attributes,
        ] {
            for v in map.values_mut() {
                match v {
                    // 整值插值 `{{method}}` 的词法形态是 Interpolation("method")，
                    // 直接按页变量查表并落成字面值（不查则保留交视图绑定兜底）。
                    AttrValue::Interpolation(name) => {
                        let key = name.trim();
                        let val = if key == "title" {
                            Some(title)
                        } else {
                            key.strip_prefix("row.").and_then(|k| vars.get(k))
                                .or_else(|| vars.get(key))
                                .map(String::as_str)
                        };
                        if let Some(val) = val {
                            *v = AttrValue::String(val.to_string());
                        }
                    }
                    AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Template(s)
                    | AttrValue::Expression(s) => {
                        let r = self.resolve_item_vars(s, title, vars);
                        // advice #33：`text` / `color` 等属性里含复合表达式时（如 `{{count + 1}}`），
                        // 纯字段扫描留下的未解析 `{{...}}` 交 `interp` 唯一求值器补齐；
                        // 仍失败则保留 `resolve_item_vars` 的原值（未知字段原样保留，不出空洞）。
                        let r = if s.contains("{{") && r.contains("{{") {
                            let lookup = |k: &str| -> Option<String> {
                                if k == "title" {
                                    Some(title.to_string())
                                } else {
                                    k.strip_prefix("row.").and_then(|x| vars.get(x))
                                        .or_else(|| vars.get(k)).cloned()
                                }
                            };
                            let (out, diag) = huiyu_gui_ui::tree::interp::render_template(s, &lookup);
                            if diag.is_none() { out } else { r }
                        } else {
                            r
                        };
                        if r != *s { *s = r; }
                    }
                    _ => {}
                }
            }
        }
        out.children = out.children.iter()
            .map(|c| self.instantiate_item_template(c, title, vars))
            .collect();
        out
    }

    /// 按某页变量实例化 header 模板并即时渲染（advice §23 唯一渲染入口）。
    fn render_tab_item_for_page(
        &self,
        render: &mut dyn Render,
        template: &Component,
        x: f32, y: f32, w: f32, h: f32,
        title: &str,
        vars: &HashMap<String, String>,
        selected: bool,
    ) {
        let inst = self.instantiate_item_template(template, title, vars);
        self.render_tab_item(RenderTabItemArgs { render, comp: &inst, x, y, w, h, title, vars, selected });
    }

    /// 即时渲染标签项模板子树于给定矩形区。`selected` 驱动未显式配色文字的主色/常规色切换，
    /// 实现选中/未选中两态。未知 tag 回退到 `render_child_component`（可渲染 Image/Badge 等）。
    fn render_tab_item(&self, args: RenderTabItemArgs<'_>) {
    let RenderTabItemArgs { render, comp, x, y, w, h, title, vars, selected } = args;
        // advice #33：逐页 hidden/visible 条件表达式命中即整棵子树跳过（含间距）。
        if self.item_node_hidden(comp, title, vars) {
            return;
        }
        let theme = crate::theme::get_theme();
        match comp.tag.as_str() {
            "HLayout" | "BoxLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let visible: Vec<&Component> = comp.children.iter()
                    .filter(|c| !self.item_node_hidden(c, title, vars)).collect();
                let mut cx = x;
                for (i, c) in visible.iter().enumerate() {
                    let cw = self.estimate_node_width_with_vars(c, title, vars);
                    self.render_tab_item(RenderTabItemArgs { render, comp: c, x: cx, y, w: cw, h, title, vars, selected });
                    if i + 1 < visible.len() {
                        cx += cw + space;
                    }
                }
            }
            "VLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let visible: Vec<&Component> = comp.children.iter()
                    .filter(|c| !self.item_node_hidden(c, title, vars)).collect();
                let n = visible.len();
                let mut cy = y;
                for (i, c) in visible.iter().enumerate() {
                    let ch = self.get_attr_px(c, "height").unwrap_or(h / n.max(1) as f32);
                    self.render_tab_item(RenderTabItemArgs { render, comp: c, x, y: cy, w, h: ch, title, vars, selected });
                    if i + 1 < n {
                        cy += ch + space;
                    }
                }
            }
            "Label" | "Text" => {
                let text = self.resolve_item_text_with_vars(comp, title, vars);
                let fs = self.get_attr_px(comp, "font-size").unwrap_or(self.font_size());
                // advice #39：Label 节点自身声明的 height / v-align / border-radius 必须生效，
                // 否则 dirty 圆点、计数 pill 的背景会被拉成整条页签高度（38px 竖条）并压字。
                let has_h = comp.attributes.contains_key("height");
                let node_h = if has_h { self.get_attr_px(comp, "height").unwrap_or(h) } else { h };
                let v_align = self.item_attr_str(comp, "v-align").unwrap_or_default();
                let ny = if has_h {
                    match v_align.as_str() {
                        "top" => y,
                        "bottom" => y + h - node_h,
                        _ => y + (h - node_h) * 0.5,
                    }
                } else {
                    y
                };
                // 方法徽标等需要底色与 var(--token) / color-mix：统一走 parse_color（advice §23）。
                if let Some(bg_raw) = self.item_attr_str(comp, "background-color")
                    && let Some(bg) = crate::component::widget::widget_trait::parse_color(&bg_raw) {
                        let r = self.get_attr_px(comp, "border-radius").unwrap_or(0.0)
                            .min(w.min(node_h) * 0.5).max(0.0).floor() as i32;
                        let radius = Radius::new(Unit::Px(r), Unit::Px(r), Unit::Px(r), Unit::Px(r));
                        let rect = Rectangle::new_with_radius(
                            x as i32, ny as i32, w as i32, node_h as i32, radius);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
                    }
                let explicit = self.item_attr_str(comp, "color")
                    .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));
                let color = match explicit {
                    Some(col) => col,
                    None => {
                        if selected {
                            theme.primary_color
                        } else {
                            Color::rgba(
                                theme.on_surface_color.red,
                                theme.on_surface_color.green,
                                theme.on_surface_color.blue,
                                200,
                            )
                        }
                    }
                };
                // 显式空文本的装饰性节点（dirty 圆点）不绘制任何文字。
                if !text.is_empty() {
                    let tw = render.get_text_width(&text, fs);
                    let h_align = self.item_attr_str(comp, "h-align").unwrap_or_default();
                    let tx = match h_align.as_str() {
                        "left" | "start" => x,
                        "right" | "end" => x + w - tw,
                        _ => x + (w - tw) * 0.5,
                    };
                    let ty = ny + (node_h - fs) * 0.5;
                    let t = Text::new(tx as i32, ty as i32, text).with_font(Font::new(theme.font_family.clone(), fs));
                    // 标签项模板里的 Label 不建 widget（本函数直绘），故按 DSL 声明值就地压栈；
                    // 容器分支自身不落笔、子件由本函数递归各自压栈 ⇒ 不存在双重变暗。
                    // `_ =>` 回退臂不在此压（`render_child_component` 自己按 id 压），否则系数被平方。
                    render.push_alpha(huiyu_gui_ui::tree::locate::component_alpha(comp));
                    render.draw_shape(Shape::Text(ShapeAttr(
                        t,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color))),
                    )));
                    render.pop_alpha();
                }
            }
            // 标签项模板仅用于主标签条头部，缓存归属主栏
            _ => self.render_child_component(RenderChildComponentArgs { render, pane: TabPane::Main, component: comp, x, y, width: w, height: h }),
        }
    }

    /// 页签字号（DSL `tab-font-size`，缺省 `TAB_FONT`）。
    #[inline]
    pub fn font_size(&self) -> f32 {
        self.tab_font_size
    }

    /// 页签间距（DSL `tab-item-spacing`，缺省 `TAB_GAP`）。
    #[inline]
    pub fn item_spacing(&self) -> f32 {
        self.tab_item_spacing
    }

    /// 选择标签页（隐藏页不可选中）。
    pub fn select_page(&mut self, index: usize) {
        let pages = self.pages.borrow();
        if pages.get(index).map(|p| p.hidden).unwrap_or(true) {
            return;
        }
        drop(pages);
        if index != self.selected_index {
            self.selected_index = index;
            // 横向滚出视口的标签被程序化选中时，滚动标签条使其可见
            self.ensure_strip_visible(index);
        }
    }

    /// 是否存在指定业务键值的可见页。
    pub fn pages_contain_value(&self, value: &str) -> bool {
        self.pages.borrow().iter().any(|p| p.value == value && !p.hidden)
    }

    /// 按业务键值（`TabPage.value` / `active-value`）选中页；命中可见页返回 true。
    pub fn select_page_by_value(&mut self, value: &str) -> bool {
        if value.is_empty() {
            return false;
        }
        let index = self.pages.borrow().iter().position(|p| p.value == value && !p.hidden);
        match index {
            Some(i) => {
                self.select_page(i);
                true
            }
            None => false,
        }
    }

    /// 当前选中页的业务键值（`TabPage.value`）。
    pub fn active_value(&self) -> Option<String> {
        self.pages.borrow().get(self.selected_index)
            .filter(|p| !p.value.is_empty())
            .map(|p| p.value.clone())
    }

    /// 设置某页的隐藏态并钳制选中索引：隐藏页不可见、不可点选，选中项被隐藏时
    /// 就近落到仍可见的页（先向前、再向后）；全隐藏时选中索引归 0 但不渲染页签。
    pub fn set_page_hidden(&mut self, index: usize, hidden: bool) -> bool {
        let changed_flag = {
            let mut pages = self.pages.borrow_mut();
            let Some(page) = pages.get_mut(index) else { return false };
            if page.hidden == hidden {
                return false;
            }
            page.hidden = hidden;
            true
        };
        if changed_flag {
            self.clamp_selected_locked();
            self.refresh_page_widths();
        }
        true
    }

    /// 按索引取可变页定义（DSL 构建期写入 `value` 等属性用）。
    pub fn page_mut(&self, index: usize) -> Option<std::cell::RefMut<'_, TabPage>> {
        let pages = self.pages.borrow_mut();
        if index >= pages.len() {
            return None;
        }
        Some(std::cell::RefMut::map(pages, |p| &mut p[index]))
    }

    /// 建件完成后统一钳制：若当前选中页为隐藏页，就近落到可见页。
    pub fn clamp_selection(&mut self) {
        self.clamp_selected_locked();
    }

    /// 把选中索引钳制到一个可见页（先向前、再向后查找），返回是否发生变更。
    fn clamp_selected_locked(&mut self) -> bool {
        let pages = self.pages.borrow();
        if pages.get(self.selected_index).map(|p| !p.hidden).unwrap_or(false) {
            return false;
        }
        let next = (0..self.selected_index).rev()
            .chain(self.selected_index..pages.len())
            .find(|&i| !pages[i].hidden);
        drop(pages);
        if let Some(i) = next {
            self.selected_index = i;
        }
        true
    }

    /// 获取标签页数量
    pub fn get_page_count(&self) -> usize {
        self.pages.borrow().len()
    }

    /// 获取当前选中标签标题
    pub fn get_selected_title(&self) -> Option<String> {
        self.pages.borrow().get(self.selected_index).map(|p| p.title.clone())
    }

    /// 是否竖向标签栏（Left/Right）。
    #[inline]
    pub fn is_vertical(&self) -> bool {
        self.tab_position.is_vertical()
    }

    /// 关闭按钮 × 是否排在主轴末侧（横向 Top/Bottom）：此时 × 让出 `TAB_CLOSE_W` 主轴长度。
    /// 竖向（Left/Right）时 × 改排交叉轴末侧（与标题同行），不再占主轴长度。
    #[inline]
    fn close_on_main_axis(&self) -> bool {
        self.closable && !self.is_vertical()
    }

    /// 竖向标签(Left/Right)且 closable 时，关闭按钮 × 的交叉轴(x)区间 `[x0, x1]`：贴卡片
    /// 交叉轴外缘（与渲染未选中卡片几何一致），宽 `TAB_CLOSE_W`。非竖向 / 不可关闭返回 `None`。
    /// 供渲染与命中测试共用，保证 × 的绘制位置与点击区域严格对齐。
    fn vertical_close_x(&self) -> Option<(f32, f32)> {
        if !self.closable || !self.is_vertical() {
            return None;
        }
        let (sx, _, sw, _) = self.strip_rect();
        let high_edge = match self.tab_position {
            // 卡片贴分界线一侧的外缘：Left 右缘≈sx+sw；Right 条带居右、外缘留 TAB_INSET_Y 浮动间隙
            TabPosition::Left => sx + sw - 1.0,
            TabPosition::Right => sx + sw - TAB_INSET_Y,
            _ => return None,
        };
        Some((high_edge - TAB_CLOSE_W, high_edge))
    }

    /// 运行时切换标签栏方位（配合按 id 门面 `with_tab_by_id` 使用）。
    /// 内容区矩形随方位改变原点/尺寸，故清空各页内容缓存令下次渲染按新 `content_rect` 重建；
    /// 并复位内容与标签条滚动偏移、清除悬停态。调用方若同时改了 `tab_height`（竖向需更大厚度），
    /// 一并在此失效后于下一帧生效。
    pub fn set_tab_position(&mut self, pos: TabPosition) {
        self.tab_position = pos;
        {
            let mut pages = self.pages.borrow_mut();
            for p in pages.iter_mut() {
                p.content_widgets.clear();
                p.content_widget_ids.clear();
                p.content_dsl_ids.clear();
                p.cached_widgets.clear();
                p.cached_widget_map.clear();
                p.cached_layout = None;
            }
        }
        self.scroll_offset = 0.0;
        self.strip_scroll = 0.0;
        self.hovered_tab = None;
        self.hovered_close = None;
    }

    /// T2/T3：内容区矩形 (x, y, w, h)。标签栏占据 `tab_height` 作为交叉轴厚度（Top/Bottom 为高，
    /// Left/Right 为宽），内容区取剩余部分。Top 分支与历史 `self.y+tab_height` 完全等价，零回归。
    pub fn content_rect(&self) -> (f32, f32, f32, f32) {
        let t = self.tab_height;
        match self.tab_position {
            TabPosition::Top => (self.x, self.y + t, self.width, (self.height - t).max(0.0)),
            TabPosition::Bottom => (self.x, self.y, self.width, (self.height - t).max(0.0)),
            TabPosition::Left => (self.x + t, self.y, (self.width - t).max(0.0), self.height),
            TabPosition::Right => (self.x, self.y, (self.width - t).max(0.0), self.height),
        }
    }

    // ==========  标签拖拽分屏底座（可无头验证的数据/几何层；视觉双块渲染交真机验收） ==========

    /// 内容区矩形内的分屏落点意图：靠四边各 25% 判 [`SplitZone::Left`] / [`SplitZone::Right`] /
    /// [`SplitZone::Top`] / [`SplitZone::Bottom`]，中间区域判 [`SplitZone::Center`]（不分屏）；
    /// 落在内容区外返回 `None`。角落按主轴（左/右）优先。纯几何，无头单测钉死。
    pub fn drag_split_intent(&self, x: f32, y: f32) -> Option<SplitZone> {
        let (cx, cy, cw, ch) = self.content_rect();
        if cw <= 0.0 || ch <= 0.0 {
            return None;
        }
        if x < cx || x > cx + cw || y < cy || y > cy + ch {
            return None;
        }
        let fx = (x - cx) / cw;
        let fy = (y - cy) / ch;
        if fx < 0.25 {
            return Some(SplitZone::Left);
        }
        if fx > 0.75 {
            return Some(SplitZone::Right);
        }
        if fy < 0.25 {
            return Some(SplitZone::Top);
        }
        if fy > 0.75 {
            return Some(SplitZone::Bottom);
        }
        Some(SplitZone::Center)
    }

    /// 是否处于分屏态（副栏非空）。
    pub fn has_split(&self) -> bool {
        !self.split_pages.borrow().is_empty()
    }

    /// 把主栏第 `index` 页移入分屏副栏，`zone` 决定分栏方向（`Center`／主栏仅剩一页／越界均拒绝）。
    /// 「拖标签到内容区某缘分屏」的应用侧回写原语——框架不自动改树，交 `@drop` 回调调用。
    pub fn move_tab_to_split(&mut self, index: usize, zone: SplitZone) -> bool {
        if zone == SplitZone::Center {
            return false;
        }
        if self.pages.borrow().len() <= 1 || index >= self.pages.borrow().len() {
            return false;
        }
        self.split_vertical = matches!(zone, SplitZone::Left | SplitZone::Right);
        let page = self.pages.borrow_mut().remove(index);
        self.split_pages.borrow_mut().insert(0, page);
        self.split_selected = 0;
        let count = self.pages.borrow().len();
        if count > 0 && self.selected_index >= count {
            self.selected_index = count - 1;
        }
        self.strip_scroll = self.strip_scroll.min(self.strip_max_scroll());
        true
    }

    /// 把副栏第 `split_index` 页合回主栏末尾（往返不丢数据），返回新主栏索引；副栏空后自动复位分屏参数。
    pub fn move_split_tab_back(&mut self, split_index: usize) -> Option<usize> {
        let page = {
            let mut sp = self.split_pages.borrow_mut();
            if split_index >= sp.len() {
                return None;
            }
            sp.remove(split_index)
        };
        let new_idx = {
            let mut p = self.pages.borrow_mut();
            p.push(page);
            p.len() - 1
        };
        if self.split_pages.borrow().is_empty() {
            self.split_selected = 0;
            self.split_ratio = 0.5;
        }
        Some(new_idx)
    }

    /// 取消整个分屏：副栏全部页按序合回主栏。
    pub fn unsplit_all(&mut self) {
        let drained: Vec<TabPage> = self.split_pages.borrow_mut().drain(..).collect();
        if !drained.is_empty() {
            self.pages.borrow_mut().extend(drained);
        }
        self.split_selected = 0;
        self.split_ratio = 0.5;
    }

    /// 便捷回写：给定源页索引与落点坐标，求 [`Self::drag_split_intent`] 并 [`Self::move_tab_to_split`]。
    /// 供应用侧 `@drop` 一行完成分屏（落在 `Center` 或主栏不足两页时不动、返回 false）。
    pub fn handle_split_drop(&mut self, src_index: usize, x: f32, y: f32) -> bool {
        match self.drag_split_intent(x, y) {
            Some(zone) => self.move_tab_to_split(src_index, zone),
            None => false,
        }
    }

    /// 副栏页标题（渲染/调试/单测用）。
    pub fn split_page_titles(&self) -> Vec<String> {
        self.split_pages.borrow().iter().map(|p| p.title.clone()).collect()
    }

    ///  按标题在主栏页集合中反查页索引（精确匹配，未命中返 `None`）。
    /// 供应用侧模型驱动重建（如 `set_pages_from_data` 全量重注后按存档标题重放
    /// [`move_tab_to_split`](Self::move_tab_to_split)）；副栏页不在主栏集合，自然不命中。
    pub fn page_index_of_title(&self, title: &str) -> Option<usize> {
        self.pages.borrow().iter().position(|p| p.title == title)
    }

    // ==========  后续增强：标签页拆出为独立顶层窗（拖出成窗的数据/几何底座） ==========

    /// 把主栏第 `index` 页**拆出**（从页集合移除），回返该页的 [`TabDynamicPage`]
    /// 数据（标题 + 模板键 + 变量）供应用侧在新顶层窗中重新宿主。越界返 `None`。
    /// 与 [`move_tab_to_split`](Self::move_tab_to_split) 的区别在于：后者仅在**同一 Tab 内**把页移到副栏，
    /// 本方法则是把页**交还应用**（框架不自动建窗，拖出后由应用侧 `@drop`/菜单回调据此开新窗）。
    /// 拆出后同步钳制 `selected_index` 与标签条滚动，与关标签同构。
    pub fn detach_page(&mut self, index: usize) -> Option<TabDynamicPage> {
        let page = {
            let mut pages = self.pages.borrow_mut();
            if index >= pages.len() {
                return None;
            }
            pages.remove(index)
        };
        let data = TabDynamicPage {
            title: page.title.clone(),
            type_key: page.template_key.clone().unwrap_or_default(),
            vars: Default::default(),
        };
        let count = self.pages.borrow().len();
        if count > 0 && self.selected_index >= count {
            self.selected_index = count - 1;
        }
        self.strip_scroll = self.strip_scroll.min(self.strip_max_scroll());
        Some(data)
    }

    /// 拆出意图——释放点 `(x,y)` 落在**内容区矩形之外**即为真（与
    /// [`drag_split_intent`](Self::drag_split_intent) 互补：后者只对内容区**内**的四缘给出分屏方位）。
    /// 供应用侧 `@drop` 区分「向内分屏」与「向外拆出为独立窗」。纯几何，无头单测钉死。
    /// 注：框架 DnD 为窗口内语义，指针拖出 OS 窗外的释放不会回投本 Tab `@drop`；本谓词面向
    /// 「落点在标签条/内容区外的窗口空白区」这类仍可回投的拆出意图。
    pub fn drag_detach_intent(&self, x: f32, y: f32) -> bool {
        let (cx, cy, cw, ch) = self.content_rect();
        if cw <= 0.0 || ch <= 0.0 {
            return false;
        }
        x < cx || x > cx + cw || y < cy || y > cy + ch
    }
    
    // ==========  分屏栏位几何（主/副两块 + 可拖分隔条） ==========
    
    /// 指定栏位的**整块**矩形（副栏含顶部迷你标签条）。
    ///
    /// 未分屏：`Main` 返回与 [`content_rect`](Self::content_rect) 逐字一致的整体矩形（零回归），
    /// `Split` 返回空矩形。已分屏：按 [`split_vertical`](TabControl::split_vertical)（`true`＝左右）与
    /// [`split_ratio`](TabControl::split_ratio) 把内容区切成两块，中间扣除 `SPLIT_BAR_PX` 分隔条。
    pub fn pane_rect(&self, pane: TabPane) -> (f32, f32, f32, f32) {
        let (cx, cy, cw, ch) = self.content_rect();
        if !self.has_split() {
            return match pane {
                TabPane::Main => (cx, cy, cw, ch),
                TabPane::Split => (cx, cy, 0.0, 0.0),
            };
        }
        match pane {
            TabPane::Main => self.main_pane_rect(cx, cy, cw, ch),
            TabPane::Split => self.split_pane_rect(cx, cy, cw, ch),
        }
    }

    /// 指定栏位的**内容**矩形：主栏=主块（未分屏即整个内容区）；副栏=副块扣除迷你标签条。
    pub fn pane_content_rect(&self, pane: TabPane) -> (f32, f32, f32, f32) {
        let (cx, cy, cw, ch) = self.content_rect();
        if !self.has_split() {
            return match pane {
                TabPane::Main => (cx, cy, cw, ch),
                TabPane::Split => (cx, cy, 0.0, 0.0),
            };
        }
        match pane {
            TabPane::Main => self.main_pane_rect(cx, cy, cw, ch),
            TabPane::Split => self.split_content_rect(),
        }
    }

    /// 点 (x,y) 属于哪个栏位的内容区（`None`=标签条 / 分隔条 / 两块之外）。
    /// 副栏优先判定（与主块不交叠），未分屏时只会命中主栏。
    pub fn pane_at_content(&self, x: f32, y: f32) -> Option<TabPane> {
        if self.has_split() {
            let (sx, sy, sw, sh) = self.split_content_rect();
            if sw > 0.0 && sh > 0.0 && x >= sx && x <= sx + sw && y >= sy && y <= sy + sh {
                return Some(TabPane::Split);
            }
        }
        let (mx, my, mw, mh) = self.pane_content_rect(TabPane::Main);
        if x >= mx && x <= mx + mw && y >= my && y <= my + mh {
            return Some(TabPane::Main);
        }
        None
    }
    
    /// 主块矩形（已分屏）：副栏占主轴前 (1-ratio) 部分，并让出分隔条一半厚度。
    fn main_pane_rect(&self, cx: f32, cy: f32, cw: f32, ch: f32) -> (f32, f32, f32, f32) {
        let half = SPLIT_BAR_PX * 0.5;
        if self.split_vertical {
            let w = (cw * (1.0 - self.split_ratio) - half).max(0.0);
            (cx, cy, w, ch)
        } else {
            let h = (ch * (1.0 - self.split_ratio) - half).max(0.0);
            (cx, cy, cw, h)
        }
    }
    
    /// 副块矩形（已分屏）：从分隔条另一侧起占到末端，顶部让出 [`SPLIT_STRIP_H`] 迷你标签条。
    fn split_pane_rect(&self, cx: f32, cy: f32, cw: f32, ch: f32) -> (f32, f32, f32, f32) {
        let half = SPLIT_BAR_PX * 0.5;
        if self.split_vertical {
            let x = cx + cw * (1.0 - self.split_ratio) + half;
            let w = (cx + cw - x).max(0.0);
            (x, cy, w, ch)
        } else {
            let y = cy + ch * (1.0 - self.split_ratio) + half;
            let h = (cy + ch - y).max(0.0);
            (cx, y, cw, h)
        }
    }
    
    /// 分屏分隔条矩形（未分屏返回 `None`）：拖它改 [`split_ratio`](TabControl::split_ratio)。
    pub fn split_bar_rect(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.has_split() {
            return None;
        }
        let (cx, cy, cw, ch) = self.content_rect();
        if self.split_vertical {
            let x = cx + cw * (1.0 - self.split_ratio) - SPLIT_BAR_PX * 0.5;
            Some((x, cy, SPLIT_BAR_PX, ch))
        } else {
            let y = cy + ch * (1.0 - self.split_ratio) - SPLIT_BAR_PX * 0.5;
            Some((cx, y, cw, SPLIT_BAR_PX))
        }
    }
    
    /// 副栏迷你标签条矩形（副块顶部 `SPLIT_STRIP_H` 高的一带）。
    pub fn split_strip_rect(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.has_split() {
            return None;
        }
        let (cx, cy, cw, ch) = self.content_rect();
        let (sx, sy, sw, _) = self.split_pane_rect(cx, cy, cw, ch);
        Some((sx, sy, sw, SPLIT_STRIP_H))
    }
    
    /// 副栏内容区矩形（副块扣除迷你标签条）。
    pub fn split_content_rect(&self) -> (f32, f32, f32, f32) {
        let (cx, cy, cw, ch) = self.content_rect();
        let (sx, sy, sw, sh) = self.split_pane_rect(cx, cy, cw, ch);
        (sx, sy + SPLIT_STRIP_H, sw, (sh - SPLIT_STRIP_H).max(0.0))
    }

    /// 副栏迷你标签条单页槽位：返回 `(标题区 x, 标题区宽, × 区 x, × 区宽)`。
    /// 槽位定宽 [`SPLIT_TAB_W`]`+`[`SPLIT_CLOSE_W`]，超出副块宽度的页不绘制也不响应。
    fn split_strip_slot(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (sx, _, sw, _) = self.split_strip_rect()?;
        let slot = SPLIT_TAB_W + SPLIT_CLOSE_W;
        if slot <= 0.0 {
            return None;
        }
        let visible = (sw / slot).max(0.0) as usize;
        if index >= visible {
            return None;
        }
        let x = sx + index as f32 * slot;
        Some((x, SPLIT_TAB_W, x + SPLIT_TAB_W, SPLIT_CLOSE_W))
    }

    /// 命中副栏迷你标签条：返回 `(页索引, 是否点中 ×)`。× 恒为「合回主栏」把手（与 `closable` 无关）。
    pub fn hit_split_strip(&self, x: f32, y: f32) -> Option<(usize, bool)> {
        let (sx, sy, sw, sh) = self.split_strip_rect()?;
        if x < sx || x > sx + sw || y < sy || y > sy + sh {
            return None;
        }
        let slot = SPLIT_TAB_W + SPLIT_CLOSE_W;
        if slot <= 0.0 {
            return None;
        }
        let index = ((x - sx) / slot).floor() as usize;
        if index >= self.split_pages.borrow().len() {
            return None;
        }
        let (tx, tw, _, _) = self.split_strip_slot(index)?;
        if x > tx + tw + SPLIT_CLOSE_W {
            return None;
        }
        Some((index, x >= tx + tw))
    }
    
    /// 该栏位的页集合仓库（主栏 `pages` / 副栏 `split_pages`）。
    fn pane_pages(&self, pane: TabPane) -> &RefCell<Vec<TabPage>> {
        match pane {
            TabPane::Main => &self.pages,
            TabPane::Split => &self.split_pages,
        }
    }
    
    /// 该栏位的当前选中页索引。
    fn pane_index(&self, pane: TabPane) -> usize {
        match pane {
            TabPane::Main => self.selected_index,
            TabPane::Split => self.split_selected,
        }
    }
    
    /// 该栏位内容区的垂直滚动偏移。
    fn pane_scroll(&self, pane: TabPane) -> f32 {
        match pane {
            TabPane::Main => self.scroll_offset,
            TabPane::Split => self.split_scroll,
        }
    }
    
    /// 设置该栏位的滚动偏移。
    fn set_pane_scroll(&mut self, pane: TabPane, v: f32) {
        match pane {
            TabPane::Main => self.scroll_offset = v,
            TabPane::Split => self.split_scroll = v,
        }
    }

    
    /// 光标 (x,y) 属于哪个栏位：分隔条与副栏以外均归主栏（未分屏恒为主栏）。
    pub fn pane_at(&self, x: f32, y: f32) -> TabPane {
        if !self.has_split() {
            return TabPane::Main;
        }
        let (sx, sy, sw, sh) = self.pane_rect(TabPane::Split);
        if x >= sx && x <= sx + sw && y >= sy && y <= sy + sh {
            TabPane::Split
        } else {
            TabPane::Main
        }
    }

    /// 选中副栏第 `index` 页（返是否变化，需重绘）。
    pub fn select_split_page(&mut self, index: usize) -> bool {
        if index >= self.split_pages.borrow().len() || self.split_selected == index {
            return false;
        }
        self.split_selected = index;
        self.split_scroll = 0.0;
        true
    }

    /// 副栏第 `index` 页合回主栏末尾并选中（迷你标签条 × 把手），返回 `(副栏索引, 新主栏索引)`。
    pub fn merge_split_back(&mut self, index: usize) -> Option<(usize, usize)> {
        let new_idx = self.move_split_tab_back(index)?;
        if self.split_selected >= self.split_pages.borrow().len() {
            self.split_selected = 0;
        }
        self.selected_index = new_idx;
        self.ensure_strip_visible(new_idx);
        Some((index, new_idx))
    }

    /// 分隔条按下：进入分屏比例拖拽（指针跟随的「自理拖拽」，与标签条滚动滑块同类，不进 DnD 总线）。
    /// 命中带向四周各扩 2px，便于抓取 `SPLIT_BAR_PX` 细分隔条。
    pub fn begin_split_bar_drag(&mut self, x: f32, y: f32) -> bool {
        let Some((bx, by, bw, bh)) = self.split_bar_rect() else {
            return false;
        };
        let pad = 2.0;
        if x < bx - pad || x > bx + bw + pad || y < by - pad || y > by + bh + pad {
            return false;
        }
        self.split_dragging = true;
        true
    }

    /// 分隔条是否正在拖拽（供 registry 后续移动走拖拽快通道）。
    pub fn is_split_bar_dragging(&self) -> bool {
        self.split_dragging
    }

    /// 分隔条拖拽跟随：按光标在内容区中的占比改 `split_ratio`，返是否变化（需重排重绘）。
    pub fn handle_split_bar_drag(&mut self, x: f32, y: f32) -> bool {
        if !self.split_dragging {
            return false;
        }
        let (cx, cy, cw, ch) = self.content_rect();
        if cw <= 0.0 || ch <= 0.0 {
            return false;
        }
        let ratio = if self.split_vertical {
            (cx + cw - x) / cw
        } else {
            (cy + ch - y) / ch
        };
        self.set_split_ratio(ratio)
    }

    /// 抬起：结束分隔条拖拽，返是否曾处于拖拽（需收尾重绘）。
    pub fn end_split_drag(&mut self) -> bool {
        let was = self.split_dragging;
        self.split_dragging = false;
        was
    }

    /// 更新分隔条悬停态（拖拽中恒亮），返是否变化（需重绘）。
    pub fn update_split_bar_hover(&mut self, x: f32, y: f32) -> bool {
        let hit = if self.split_dragging {
            true
        } else {
            match self.split_bar_rect() {
                Some((bx, by, bw, bh)) => {
                    let pad = 2.0;
                    x >= bx - pad && x <= bx + bw + pad && y >= by - pad && y <= by + bh + pad
                }
                None => false,
            }
        };
        if self.split_bar_hover != hit {
            self.split_bar_hover = hit;
            return true;
        }
        false
    }

    /// 拖拽悬停期间登记**分屏预览意图**（四缘高亮）；返是否变化（需重绘）。
    pub fn set_split_preview(&mut self, zone: Option<SplitZone>) -> bool {
        if self.drag_preview_zone == zone {
            return false;
        }
        self.drag_preview_zone = zone;
        true
    }

    /// 当前分屏预览意图（渲染读路，无预览为 `None`）。
    pub fn split_preview(&self) -> Option<SplitZone> {
        self.drag_preview_zone
    }
    
    /// 按占比设置分屏比例（夹到 `SPLIT_RATIO_MIN`=..`SPLIT_RATIO_MAX`），返回是否变化（需重排重绘）。
    pub fn set_split_ratio(&mut self, ratio: f32) -> bool {
        let clamped = ratio.clamp(SPLIT_RATIO_MIN, SPLIT_RATIO_MAX);
        if (self.split_ratio - clamped).abs() < 0.001 {
            return false;
        }
        self.split_ratio = clamped;
        // 两块尺寸变化：各栏已构建的子件需按新矩形重排（清除布局缓存令其重建）。
        self.invalidate_pane_layout(TabPane::Main);
        self.invalidate_pane_layout(TabPane::Split);
        true
    }
    
    /// 使某栏已缓存的内容子件失效（尺寸变了需重建）：下次 `ensure_pane_widgets` 会按新矩形重建。
    fn invalidate_pane_layout(&mut self, pane: TabPane) {
        let mut pages = self.pane_pages(pane).borrow_mut();
        for p in pages.iter_mut() {
            p.cached_widgets.clear();
            p.cached_widget_map.clear();
            p.content_widgets.clear();
            p.content_widget_ids.clear();
            p.content_dsl_ids.clear();
            p.cached_layout = None;
        }
    }
    
    /// 把主栏第 `src` 页移到插入位 `insert`（0..=len，与标签头拖拽插入线语义一致）。
    /// 插入位按「移除前」给出，内部自行换算；同位或越界返回 `None`。
    /// 成功时返回搬移后的**新索引**（供框架自动接管回写 `Reordered{from,to}`）。
    pub fn reorder_page(&mut self, src: usize, insert: usize) -> Option<usize> {
        let mut pages = self.pages.borrow_mut();
        if src >= pages.len() {
            return None;
        }
        let insert = insert.min(pages.len());
        let to = if insert > src { insert - 1 } else { insert };
        if to == src {
            return None;
        }
        let page = pages.remove(src);
        pages.insert(to, page);
        drop(pages);
        // 选中项跟着被拖页走（IDEA 语义：拖哪个页就选中哪个），其余索引同步位移。
        if self.selected_index == src {
            self.selected_index = to;
        } else if src < self.selected_index && self.selected_index <= to {
            self.selected_index -= 1;
        } else if to < self.selected_index && self.selected_index <= src {
            self.selected_index += 1;
        }
        self.hovered_tab = None;
        self.hovered_close = None;
        Some(to)
    }
    
    /// 把副栏第 `src` 页在副栏内重排（副栏多页时的同源拖拽），返回新索引。
    /// 与 [`Self::move_tab_to_split`] 同类，属应用侧 `@drop` 可用的回写原语。
    pub fn reorder_split_page(&mut self, src: usize, insert: usize) -> Option<usize> {
        let mut pages = self.split_pages.borrow_mut();
        if src >= pages.len() {
            return None;
        }
        let insert = insert.min(pages.len());
        let to = if insert > src { insert - 1 } else { insert };
        if to == src {
            return None;
        }
        let page = pages.remove(src);
        pages.insert(to, page);
        drop(pages);
        if self.split_selected == src {
            self.split_selected = to;
        }
        Some(to)
    }
    

    /// T2/T3：标签条矩形 (x, y, w, h)。交叉轴厚度取 `tab_height`，主轴长度取
    /// `strip_main_extent`（即 `tab_width` 生效处，并已扣除 `leading`/`trailing` 插槽长度）——
    /// 声明 `tab-width` 后条带沿主轴收窄/缩短，起点恒贴组件起始缘（Top/Left 贴左上、Bottom/Right 贴对侧），
    /// 内容区矩形不受影响。未声明插槽时与历史逐字等价（零回归）。
    pub fn strip_rect(&self) -> (f32, f32, f32, f32) {
        let t = self.tab_height;
        let m = self.strip_main_extent();
        let lead = self.leading_extent();
        match self.tab_position {
            TabPosition::Top => (self.x + lead, self.y, m, t),
            TabPosition::Bottom => (self.x + lead, self.y + self.height - t, m, t),
            TabPosition::Left => (self.x, self.y + lead, t, m),
            TabPosition::Right => (self.x + self.width - t, self.y + lead, t, m),
        }
    }

    /// 标签条完整矩形（含 `leading` / `trailing` 插槽），供条带底色、分界线与插槽绘制使用。
    pub fn strip_full_rect(&self) -> (f32, f32, f32, f32) {
        let t = self.tab_height;
        let full = self.strip_full_main_extent();
        match self.tab_position {
            TabPosition::Top => (self.x, self.y, full, t),
            TabPosition::Bottom => (self.x, self.y + self.height - t, full, t),
            TabPosition::Left => (self.x, self.y, t, full),
            TabPosition::Right => (self.x + self.width - t, self.y, t, full),
        }
    }

    /// 设置左/上侧附加操作插槽（advice §24）。
    pub fn set_leading_slot(&mut self, slot: Component) {
        self.leading_slot = Some(slot);
    }

    /// 设置右/下侧附加操作插槽（advice §24）。
    pub fn set_trailing_slot(&mut self, slot: Component) {
        self.trailing_slot = Some(slot);
    }

    /// 插槽沿标签条主轴占用的长度：优先取插槽根节点显式 `width`/`height`，
    /// 否则按首个子件显式尺寸 + 8px 内缩折算，兜底 32px。
    fn slot_main_extent(&self, slot: &Option<Component>) -> f32 {
        let Some(comp) = slot else { return 0.0; };
        if huiyu_gui_ui::tree::locate::is_hidden_component(comp) {
            return 0.0;
        }
        let attr = if self.is_vertical() { "height" } else { "width" };
        if let Some(v) = self.get_attr_px(comp, attr) {
            return v.max(0.0);
        }
        if let Some(child) = comp.children.first()
            && let Some(v) = self.get_attr_px(child, attr) {
                return (v + 8.0).max(0.0);
            }
        32.0
    }

    #[inline]
    fn leading_extent(&self) -> f32 {
        self.slot_main_extent(&self.leading_slot)
    }

    #[inline]
    fn trailing_extent(&self) -> f32 {
        self.slot_main_extent(&self.trailing_slot)
    }

    /// leading / trailing 插槽的屏幕矩形（与绘制/命中严格同源）。
    pub fn slot_rect(&self, trailing: bool) -> Option<(f32, f32, f32, f32)> {
        let ext = if trailing { self.trailing_extent() } else { self.leading_extent() };
        if ext <= 0.0 {
            return None;
        }
        let (fx, fy, fw, fh) = self.strip_full_rect();
        Some(if self.is_vertical() {
            let y = if trailing { fy + fh - ext } else { fy };
            (fx, y, fw, ext)
        } else {
            let x = if trailing { fx + fw - ext } else { fx };
            (x, fy, ext, fh)
        })
    }

    /// 绘制左右附加插槽（与主标签条同帧绘制，位于滚动裁剪区之外）。
    fn render_slots(&self, render: &mut dyn Render) {
        for (slot, trailing) in [(&self.leading_slot, false), (&self.trailing_slot, true)] {
            let Some(comp) = slot else { continue; };
            let Some((rx, ry, rw, rh)) = self.slot_rect(trailing) else { continue; };
            // 插槽容器本身是逻辑包裹（如 TabTrailing），只绘制其子节点；
            // 若根节点本身是可绘控件（Button/Label/Image），则直接绘制根节点。
            if matches!(comp.tag.as_str(), "TabLeading" | "TabTrailing") {
                let children = &comp.children;
                let vertical = self.is_vertical();
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let attr = if vertical { "height" } else { "width" };
                let mut pos = if vertical { ry } else { rx };
                for (i, child) in children.iter().enumerate() {
                    let main = self.get_attr_px(child, attr).unwrap_or(if vertical { rh } else { rw });
                    let (cx, cy, cw, ch) = if vertical {
                        (rx, pos, rw, main)
                    } else {
                        (pos, ry, main, rh)
                    };
                    self.render_child_component(RenderChildComponentArgs {
                        render, pane: TabPane::Main, component: child, x: cx, y: cy, width: cw, height: ch,
                    });
                    if i + 1 < children.len() {
                        pos += main + space;
                    }
                }
            } else {
                self.render_child_component(RenderChildComponentArgs {
                    render, pane: TabPane::Main, component: comp, x: rx, y: ry, width: rw, height: rh,
                });
            }
        }
    }

    /// 命中插槽内的 `@click` 子件并返回其 handler 名（供 WidgetRegistry 派发 Click 事件）。
    pub fn slot_click_handler_at(&self, x: f32, y: f32) -> Option<String> {
        for (slot, trailing) in [(&self.leading_slot, false), (&self.trailing_slot, true)] {
            let Some(comp) = slot else { continue; };
            let Some((rx, ry, rw, rh)) = self.slot_rect(trailing) else { continue; };
            if x < rx || x > rx + rw || y < ry || y > ry + rh {
                continue;
            }
            if matches!(comp.tag.as_str(), "TabLeading" | "TabTrailing") {
                let vertical = self.is_vertical();
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let attr = if vertical { "height" } else { "width" };
                let mut pos = if vertical { ry } else { rx };
                for (i, child) in comp.children.iter().enumerate() {
                    let main = self.get_attr_px(child, attr).unwrap_or(if vertical { rh } else { rw });
                    let (cx, cy, cw, ch) = if vertical { (rx, pos, rw, main) } else { (pos, ry, main, rh) };
                    if x >= cx && x <= cx + cw && y >= cy && y <= cy + ch {
                        return self.slot_node_click_handler(child);
                    }
                    if i + 1 < comp.children.len() {
                        pos += main + space;
                    }
                }
            } else {
                return self.slot_node_click_handler(comp);
            }
        }
        None
    }

    fn slot_node_click_handler(&self, comp: &Component) -> Option<String> {
        if let Some(h) = comp.attributes.get("@click").and_then(|v| v.keyword()) {
            return Some(h);
        }
        comp.children.iter().find_map(|c| self.slot_node_click_handler(c))
    }

    /// 计算第 i 个标签卡片在主轴上的起止界（与渲染几何一致）。返回 (start, end)。
    /// 横向(Top/Bottom)closable 时 × 排在主轴末侧、占 `TAB_CLOSE_W`，故命中槽位需一并计入该长度
    /// （与渲染/偏移推进/`ensure_strip_visible` 的 `main_extent + TAB_CLOSE_W` 一致）；
    /// 竖向(Left/Right)× 改占交叉轴，不占主轴，槽位仅 `page_main_extent`。
    fn slot_bounds(&self, page: &TabPage, main_offset: f32) -> (f32, f32) {
        let slot_len = self.page_main_extent(page) + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 };
        let start = main_offset + self.item_spacing() * 0.5;
        (start, start + slot_len)
    }

    /// 单个标签页主轴向固有长度：水平=按标题/模板估算的宽度；垂直=模板固有高（缺省固定项高）。
    fn page_main_extent(&self, page: &TabPage) -> f32 {
        if self.is_vertical() {
            if let Some(it) = &self.item_template {
                self.estimate_item_height(it)
            } else {
                TAB_ITEM_H
            }
        } else {
            page.width
        }
    }

    /// 标签卡片主轴总长（不含 + 按钮）：所有卡片槽位 + 间隙。
    fn strip_pages_width(&self) -> f32 {
        let pages = self.pages.borrow();
        pages
            .iter()
            .map(|p| self.page_main_extent(p) + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 } + self.item_spacing())
            .sum()
    }

    /// 溢出时 + 按钮是否钉在条带主轴末端：addable 且「卡片总长 + 按钮长」超出可视主轴长（即会出现滚动条）。
    /// 钉住后按钮不再随标签条滚动滚出视口，标签可视区相应让出按钮长度（同 Table 锁定列语义）。
    fn strip_add_pinned(&self) -> bool {
        self.addable && self.strip_pages_width() + TAB_ADD_W > self.strip_main_extent()
    }

    /// 标签条主轴可视长度基准（未扣除两端滚动箭头占位，仅按 + 钉住扣减）：
    /// 作为「是否溢出/是否显示箭头」的判定基准，与 `strip_arrows_shown` 无循环依赖。
    fn strip_viewport_main_raw(&self) -> f32 {
        // advice #61：条带首端内边距与滚动箭头同口径让出可视主轴长，
        // 保证右端裁剪/溢出判定与 strip_content_main_start 起点一致。
        let base = if self.strip_add_pinned() {
            (self.strip_main_extent() - TAB_ADD_W - self.item_spacing()).max(0.0)
        } else {
            self.strip_main_extent()
        };
        (base - self.strip_padding_left).max(0.0)
    }

    /// 标签条主轴可视长度（裁剪/滚动实际用）：在 `strip_viewport_main_raw` 基础上再扣除
    /// 两端溢出滚动箭头占据的固定宽度（箭头不再悬浮覆盖标签，而是与标签同层排布、各让出一端）。
    fn strip_viewport_main(&self) -> f32 {
        (self.strip_viewport_main_raw() - self.strip_arrows_reserved_main()).max(0.0)
    }

    /// 标签条完整主轴 extent（含 `leading` / `trailing` 插槽）：`tab_width` 声明时取其值，
    /// 否则按方位回退 Tab 的宽（横向）/高（竖向）——未声明插槽时与改造前逐字等价。
    #[inline]
    fn strip_full_main_extent(&self) -> f32 {
        if let Some(w) = self.tab_width {
            return w;
        }
        if self.is_vertical() {
            self.height
        } else {
            self.width
        }
    }

    /// 标签页可用主轴 extent：完整 extent 扣除左右插槽，页签滚动/裁剪/命中全以此为基准。
    #[inline]
    fn strip_main_extent(&self) -> f32 {
        (self.strip_full_main_extent() - self.leading_extent() - self.trailing_extent()).max(0.0)
    }

    /// 标签条主轴是否为水平方向（Top/Bottom）：滚动、溢出滚动条、命中折算均按此轴向。
    #[inline]
    pub(crate) fn strip_main_axis_is_x(&self) -> bool {
        !self.is_vertical()
    }

    /// 标签条可视区宽度（水平方位兼容口，= strip_viewport_main）。
    fn strip_viewport_width(&self) -> f32 {
        self.strip_viewport_main()
    }

    /// 标签条内容总 extent 末端（主轴方向，含未钉住的 + 按钮）：以让出首箭头占位后的
    /// 内容起始缘 `strip_content_main_start` 为基准，用于主轴越界判定。
    fn strip_right_edge(&self) -> f32 {
        let mut x = self.strip_content_main_start() + self.strip_pages_width();
        if self.addable && !self.strip_add_pinned() {
            x += TAB_ADD_W;
        }
        x
    }

    /// 标签条内容起始（主轴方向坐标：水平=条带左缘 x，垂直=条带上缘 y）。
    #[inline]
    fn strip_main_start(&self) -> f32 {
        let (sx, sy, _, _) = self.strip_rect();
        if self.is_vertical() {
            sy
        } else {
            sx
        }
    }

    /// 标签条可滚动的最大偏移（主轴）：卡片总长超出可视区的部分。
    fn strip_max_scroll(&self) -> f32 {
        (self.strip_pages_width() - self.strip_viewport_main()).max(0.0)
    }

    /// 标签条是否处于溢出可滚动状态（主轴）：供宿主滚轮派发判定——溢出时条带内滚轮归标签条，
    /// 不再穿透给外层 ScrollView。
    pub fn strip_can_hscroll(&self) -> bool {
        self.strip_max_scroll() > 0.0
    }

    /// 溢出滚动两端「首/末箭头」按钮是否显示：仅标签总长按主轴溢出（未扣箭头占位的
    /// 原始可视区 `strip_viewport_main_raw` 口径）时出现，避免与占位扣减互为因果导致抖动。
    #[inline]
    fn strip_arrows_shown(&self) -> bool {
        self.strip_pages_width() > self.strip_viewport_main_raw()
    }

    /// 溢出滚动两端箭头占据的主轴总长度（显示时=两端宽之和，隐藏时=0）。
    #[inline]
    fn strip_arrows_reserved_main(&self) -> f32 {
        if self.strip_arrows_shown() { TAB_SCROLL_ARROW_W * 2.0 } else { 0.0 }
    }

    /// 标签可视区主轴起始坐标：在条带起始缘基础上让出首箭头占位宽度（若箭头显示）。
    /// 卡片绘制起点、裁剪区起点、命中折算均以此为准，使标签不再滚入箭头下方。
    #[inline]
    fn strip_content_main_start(&self) -> f32 {
        self.strip_main_start()
            + self.strip_padding_left
            + if self.strip_arrows_shown() { TAB_SCROLL_ARROW_W } else { 0.0 }
    }

    /// 溢出滚动箭头的命中/绘制几何。返回 `Some((prev_main0, prev_main1, next_main0, next_main1, cross0, cross1))`：
    /// `_main` 为条带主轴坐标（横向=x / 竖向=y），`cross` 为交叉轴（条带厚度方向）区间。
    /// 首箭头占住条带主轴起始缘的固定宽度（不再悬浮覆盖标签，标签可视区已让开此宽度）；
    /// 末箭头占住末侧缘，且当 + 按钮钉于末缘时自动让开其长度避免重叠。
    /// 无溢出（未显示箭头）返回 `None`。供渲染与命中测试共用，保证绘制位置与点击区域严格对齐。
    fn strip_scroll_arrow_rects(&self) -> Option<(f32, f32, f32, f32, f32, f32)> {
        if !self.strip_arrows_shown() {
            return None;
        }
        let (sx, sy, sw, sh) = self.strip_rect();
        let (cross0, cross1) = if self.is_vertical() { (sx, sx + sw) } else { (sy, sy + sh) };
        let main_start = self.strip_main_start();
        let main_end = main_start + self.strip_main_extent();
        let prev = (main_start, main_start + TAB_SCROLL_ARROW_W);
        // 末缘若被钉住的 + 按钮占用，末箭头改贴其内侧
        let next_hi = if self.strip_add_pinned() { main_end - TAB_ADD_W } else { main_end };
        let next = ((next_hi - TAB_SCROLL_ARROW_W).max(prev.1), next_hi);
        Some((prev.0, prev.1, next.0, next.1, cross0, cross1))
    }

    /// 点击两端滚动箭头：沿主轴步进滚动一档（forward=true 露出更尾部标签）。
    /// 步长为可视主轴长的 60%（不足则整体跨度兜底），钳制后返回偏移是否变化。
    pub fn strip_scroll_step(&mut self, forward: bool) -> bool {
        let span = self.strip_viewport_main();
        if span <= 0.0 {
            return false;
        }
        let step = (span * 0.6).max(TAB_SCROLL_ARROW_W * 2.0);
        let delta = if forward { step } else { -step };
        self.strip_scroll_by(delta)
    }

    /// 按偏移量推动标签条（正值=沿主轴向前露出更多尾部标签），钳制后返回是否发生变化。
    pub fn strip_scroll_by(&mut self, delta: f32) -> bool {
        let before = self.strip_scroll;
        self.strip_scroll = (self.strip_scroll + delta).clamp(0.0, self.strip_max_scroll());
        (self.strip_scroll - before).abs() > 0.01
    }

    /// 重建（resize/reload）后恢复标签条主轴位置：按新尺寸下的溢出量钳制。
    /// 否则窗口最大化/还原一次，刚滚到可见的尾部标签（及钉住的 + 按钮前的视口）会弹回第一个标签。
    pub fn restore_strip_scroll(&mut self, offset: f32) {
        if offset <= 0.0 {
            return;
        }
        self.strip_scroll = offset.clamp(0.0, self.strip_max_scroll());
    }

    /// 标签条带内滚轮（winit 约定：正值=向上/向右）。触控板横向增量优先，
    /// 否则用纵向滚轮映射横向：下滚=右移。返回是否发生变化（调用方据此标脏重绘）。
    pub fn handle_strip_wheel(&mut self, delta_x: f32, delta_y: f32) -> bool {
        let amount = if self.strip_main_axis_is_x() {
            if delta_x.abs() >= delta_y.abs() { delta_x } else { -delta_y }
        } else {
            // 竖向标签栏：纵向增量优先，下滚=露出下方更多标签；触控板横滚映射同轴
            if delta_y.abs() >= delta_x.abs() { delta_y } else { delta_x }
        };
        self.strip_scroll_by(amount)
    }

    /// 标签条与内容区的分界线主轴坐标：水平方位为分界 y（Top=条带下缘 / Bottom=条带上缘），
    /// 垂直方位为分界 x（Left=条带右缘 / Right=条带左缘）。
    fn strip_divider_coord(&self) -> f32 {
        let (sx, sy, sw, sh) = self.strip_rect();
        match self.tab_position {
            TabPosition::Top => sy + sh,
            TabPosition::Bottom => sy,
            TabPosition::Left => sx + sw,
            TabPosition::Right => sx,
        }
    }

    /// 溢出滚动条轨道 (start, cross_coord, track_len)：主轴叠加于条带内、贴分界线一行（不占布局），
    /// 交叉轴坐标为滚动带近旁（内缩一条带宽）；轨道只跨可视区（+ 钉住时让出按钮区），与标签裁剪区一致。
    fn strip_sb_track(&self) -> (f32, f32, f32) {
        let vw = self.strip_viewport_main();
        let divider = self.strip_divider_coord();
        // 滚动带贴分界线内侧：向条带内部让开卡片贴线区（水平=基线上 1px 起；竖向=分界线外 8px 起），
        // 避免完全压住卡片边缘、抢占卡片选中点击
        let toward_strip = |edge: f32| -> f32 {
            if self.strip_main_axis_is_x() {
                match self.tab_position {
                    // 水平：track 为滚动带 y（带顶缘）
                    TabPosition::Top => edge - TAB_STRIP_SB_H - 1.0,
                    _ => edge + 1.0,
                }
            } else {
                match self.tab_position {
                    // 垂直：track 为滚动带 x（带左缘）
                    TabPosition::Right => edge - TAB_STRIP_SB_H - 8.0,
                    _ => edge + 1.0,
                }
            }
        };
        (
            self.strip_main_start() + 2.0,
            toward_strip(divider),
            (vw - 4.0).max(0.0),
        )
    }

    /// 溢出滚动条滑块几何 (start, len)（主轴）；无溢出时返回 None。
    /// 滑块长 = 可视区占比，轨道长恒为可视主轴长（strip_max_scroll 已含溢出量）。
    fn strip_sb_thumb(&self) -> Option<(f32, f32)> {
        let max = self.strip_max_scroll();
        if max <= 0.0 || self.strip_main_extent() <= 0.0 {
            return None;
        }
        let (track_start, _, track_len) = self.strip_sb_track();
        let vw = self.strip_viewport_main();
        let tl = (vw / (vw + max) * track_len).max(24.0).min(track_len);
        let ts = track_start + if track_len > tl { (self.strip_scroll / max) * (track_len - tl) } else { 0.0 };
        Some((ts, tl))
    }

    /// 主轴屏幕坐标映射为标签条滚动偏移：以该点为滑块抓取点，滑块起始缘跟随指针。
    fn strip_scroll_to_main_pos(&mut self, main: f32) {
        let max = self.strip_max_scroll();
        if max <= 0.0 {
            self.strip_scroll = 0.0;
            return;
        }
        let (track_start, _, track_len) = self.strip_sb_track();
        if let Some((_, tl)) = self.strip_sb_thumb() {
            let span = (track_len - tl).max(1.0);
            let ratio = ((main - track_start - self.strip_drag_grab_x) / span).clamp(0.0, 1.0);
            self.strip_scroll = ratio * max;
        }
    }

    /// 溢出滚动条滑块是否正在拖拽（供宿主派发拖拽/抬起路径判定）。
    /// 分屏分隔条拖拽与它同目，任一处于拖拽中都需要走拖拽快通道。
    pub fn is_strip_dragging(&self) -> bool {
        self.is_strip_dragging || self.split_dragging
    }

    /// 滚动条滑块拖拽（registry/ScrollView 拖拽路径转发）：返回偏移是否变化。
    /// 分屏分隔条拖拽走同一条通道（按下时都已登记拖拽目标）。
    pub fn handle_strip_drag(&mut self, mx: f32, my: f32) -> bool {
        if self.split_dragging {
            return self.handle_split_bar_drag(mx, my);
        }
        if !self.is_strip_dragging {
            return false;
        }
        let before = self.strip_scroll;
        let main = if self.strip_main_axis_is_x() { mx } else { my };
        self.strip_scroll_to_main_pos(main);
        (self.strip_scroll - before).abs() > 0.01
    }

    /// 结束滚动条滑块拖拽（鼠标抬起），返回此前是否正在拖拽。
    /// 同时收尾分屏分隔条拖拽（两者共用同一条拖拽快通道与同一个抬起点）。
    pub fn end_strip_drag(&mut self) -> bool {
        let was = self.is_strip_dragging;
        self.is_strip_dragging = false;
        let split = self.end_split_drag();
        was || split
    }

    /// 绘制标签条溢出滚动的两端「首/末箭头」按钮（替代旧滚动条，占据条带主轴首/末缘固定宽度，
    /// 标签可视区已让开此宽度而非被其覆盖，Card/Line 风格共用）：
    /// 仅标签总长按主轴溢出时出现。图标取 `scroll_arrow_prev`/`scroll_arrow_next`（可经属性配置，竖向语义为上/下），
    /// 缺省为纯文字 `<`/`>`：无底色、无描边，直接绘于条带背景之上，悬停转主色。
    /// 几何与命中测试共用 `strip_scroll_arrow_rects`，绘制位置与点击区域严格对齐。
    fn render_strip_scroll_arrows(&self, render: &mut dyn Render) {
        let (p0, p1, n0, n1, c0, c1) = match self.strip_scroll_arrow_rects() {
            Some(r) => r,
            None => return,
        };
        let theme = crate::theme::get_theme();
        let vertical = self.is_vertical();
        let gs = 14.0_f32;
        let draw_one = |render: &mut dyn Render, main_lo: f32, main_hi: f32, glyph: &str, hovered: bool| {
            // 横向：主轴=x、交叉轴=y；竖向：主轴=y、交叉轴=x
            let (rx, ry, rw, rh) = if vertical {
                (c0, main_lo, c1 - c0, main_hi - main_lo)
            } else {
                (main_lo, c0, main_hi - main_lo, c1 - c0)
            };
            // 纯文字箭头：不绘底色、不绘描边，仅保留命中区几何用于居中对齐
            let gc = if hovered {
                theme.primary_color
            } else {
                Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 140)
            };
            let gx = rx + rw * 0.5 - gs * 0.5;
            let gy = ry + rh * 0.5 - gs * 0.5;
            let t = Text::new(gx as i32, gy as i32, glyph.to_string())
                .with_font(Font::new(theme.font_family.clone(), gs));
            render.draw_shape(Shape::Text(ShapeAttr(t,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(gc))))));
        };
        draw_one(render, p0, p1, &self.scroll_arrow_prev, self.hovered_scroll_prev);
        draw_one(render, n0, n1, &self.scroll_arrow_next, self.hovered_scroll_next);
    }

    /// 绘制 + 按钮（addable）于指定左边界：Card 风格带底色 + 描边卡片，Line 风格仅纯文字。
    /// 未溢出时由流内（最后一张标签之后）调用；溢出钉住时在标签条裁剪区之外调用，
    /// 使其不被滚出的卡片遮盖、也不随标签条滚动。
    fn render_add_button(&self, render: &mut dyn Render, x_left: f32, card: bool, card_y: f32, card_h: f32) {
        let theme = crate::theme::get_theme();
        if card {
            let radius = ((card_h * 0.5).min(5.0)) as i32;
            let unsel_radius = Radius::new(Unit::Px(radius), Unit::Px(radius), Unit::Px(0), Unit::Px(0));
            let add_fill = if self.hovered_add { theme.surface_color } else { theme.background_color };
            let add_border = if self.hovered_add { theme.primary_color } else { theme.border_color };
            let fill_rect = Rectangle::new_with_radius(x_left as i32, card_y as i32, TAB_ADD_W as i32, card_h as i32, unsel_radius);
            render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(add_fill))))));
            let stroke_rect = Rectangle::new_with_radius(x_left as i32, card_y as i32, TAB_ADD_W as i32, card_h as i32, unsel_radius);
            render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect,
                DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(add_border))))));
        }
        let acol = if self.hovered_add {
            theme.primary_color
        } else {
            Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
        };
        let gs = 16.0_f32;
        let gx = x_left + TAB_ADD_W * 0.5 - gs * 0.5;
        let (_, sy, _, sh) = self.strip_rect();
        let gy = sy + (sh - gs) / 2.0;
        let pt = Text::new(gx as i32, gy as i32, "+".to_string())
            .with_font(Font::new(theme.font_family.clone(), gs));
        render.draw_shape(Shape::Text(ShapeAttr(pt,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(acol))))));
    }

    /// T3：竖向标签栏的 + 按钮：卡片为交叉轴满厚、主轴 TAB_ADD_W 高的药丸，绘制于主轴位置 y_top。
    fn render_add_button_v(&self, render: &mut dyn Render, y_top: f32, card: bool, cross_lo: f32, cross_len: f32) {
        let theme = crate::theme::get_theme();
        if card {
            let radius = ((cross_len * 0.5).min(5.0)) as i32;
            let r = Radius::new(Unit::Px(radius), Unit::Px(radius), Unit::Px(radius), Unit::Px(radius));
            let add_fill = if self.hovered_add { theme.surface_color } else { theme.background_color };
            let add_border = if self.hovered_add { theme.primary_color } else { theme.border_color };
            let fill_rect = Rectangle::new_with_radius(cross_lo as i32, y_top as i32, cross_len as i32, TAB_ADD_W as i32, r);
            render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(add_fill))))));
            let stroke_rect = Rectangle::new_with_radius(cross_lo as i32, y_top as i32, cross_len as i32, TAB_ADD_W as i32, r);
            render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect,
                DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(add_border))))));
        }
        let acol = if self.hovered_add {
            theme.primary_color
        } else {
            Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
        };
        let gs = 16.0_f32;
        let gx = cross_lo + (cross_len - gs) * 0.5;
        let gy = y_top + TAB_ADD_W * 0.5 - gs * 0.5;
        let pt = Text::new(gx as i32, gy as i32, "+".to_string())
            .with_font(Font::new(theme.font_family.clone(), gs));
        render.draw_shape(Shape::Text(ShapeAttr(pt,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(acol))))));
    }

    /// 确保第 index 个标签卡片在标签条视口内（不足则最小滚动量对齐主轴起止缘）。
    fn ensure_strip_visible(&mut self, index: usize) {
        let max = self.strip_max_scroll();
        if max <= 0.0 {
            self.strip_scroll = 0.0;
            return;
        }
        let (left, right) = 'find: {
            let pages = self.pages.borrow();
            let mut acc = 0.0f32; // 相对条带主轴起始的内容空间偏移
            for (i, page) in pages.iter().enumerate() {
                if page.hidden { continue; }
                let slot_len = self.page_main_extent(page) + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 };
                if i == index {
                    break 'find (acc, acc + slot_len);
                }
                acc += slot_len + self.item_spacing();
            }
            // index 越界兜底：滚到条尾
            break 'find (acc, acc);
        };
        if left < self.strip_scroll {
            self.strip_scroll = left.clamp(0.0, max);
        } else if right > self.strip_scroll + self.strip_viewport_main() {
            self.strip_scroll = (right - self.strip_viewport_main()).clamp(0.0, max);
        }
    }

    /// 处理标签条点击：命中标签主体则选中；命中 × 则删除该页；命中 + 则追加新页。
    /// 滚动后主轴屏幕坐标需加回 strip_scroll 折算为标签条内容空间主轴坐标再命中。
    /// 已分屏时，副栏迷你标签条与分隔条位于内容区内、优先于主标签条判定。
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> TabStripAction {
        if self.has_split() {
            // 拖分隔条改分栏比例：与标签条溢出滑块同类（自理拖拽），按下后由拖拽快通道驱动
            if self.begin_split_bar_drag(mx, my) {
                return TabStripAction::StripThumb;
            }
            if let Some((index, is_close)) = self.hit_split_strip(mx, my) {
                if is_close {
                    return match self.merge_split_back(index) {
                        Some((split_index, new_main)) => TabStripAction::SplitMerged(split_index, new_main),
                        None => TabStripAction::Ignored,
                    };
                }
                // 锁定守卫：switchable=false 或该页 disabled 时，点击副栏页签不切换（× 合回不受影响）
                let disabled = self.split_pages.borrow().get(index).map(|p| p.disabled).unwrap_or(false);
                if self.switchable && !disabled
                    && self.select_split_page(index) {
                        return TabStripAction::SplitSelected(index);
                    }
                return TabStripAction::Ignored;
            }
        }
        // 命中区以 strip_rect 为准：四方位条带位置不同，越界即转发内容区点击。
        let (srx, sry, srw, srh) = self.strip_rect();
        if mx < srx || mx > srx + srw || my < sry || my > sry + srh {
            return TabStripAction::Ignored;
        }
        let vertical = self.is_vertical();
        let main_screen = if vertical { my } else { mx };
        // 溢出时 + 按钮钉在条带主轴末缘：按屏幕坐标直接命中，优先于滚动条与标签卡片
        let strip_end = if vertical { sry + srh } else { srx + srw };
        if self.strip_add_pinned() && main_screen >= strip_end - TAB_ADD_W {
            let (idx, title) = self.append_page();
            return TabStripAction::Added(idx, title);
        }
        // 溢出滚动两端「首/末箭头」（替代旧滚动条，按屏幕坐标直接命中，不随标签滚动折算）：
        // 优先于标签卡片命中，点击即沿主轴步进滚动一档。
        if let Some((p0, p1, n0, n1, c0, c1)) = self.strip_scroll_arrow_rects() {
            let cross = if vertical { mx } else { my };
            if cross >= c0 && cross <= c1 {
                if main_screen >= p0 && main_screen <= p1 {
                    self.strip_scroll_step(false);
                    return TabStripAction::Scrolled;
                }
                if main_screen >= n0 && main_screen <= n1 {
                    self.strip_scroll_step(true);
                    return TabStripAction::Scrolled;
                }
            }
        }
        let main = main_screen + self.strip_scroll;
        if main > self.strip_right_edge() {
            return TabStripAction::Ignored;
        }

        enum Hit { Sel(usize), Close(usize), Add, None }
        let mut hit = Hit::None;
        {
            let pages = self.pages.borrow();
            let mut main_offset = self.strip_content_main_start();
            for (i, page) in pages.iter().enumerate() {
                if page.hidden { continue; }
                let (card_left, card_right) = self.slot_bounds(page, main_offset);
                if main >= card_left && main <= card_right {
                    // 竖向：× 在交叉轴(x)末侧，按 mx 命中；横向：× 在主轴末侧，按 main 命中
                    let on_close = if vertical {
                        matches!(self.vertical_close_x(), Some((cx0, cx1)) if mx >= cx0 && mx <= cx1)
                    } else {
                        self.closable && main >= card_left + self.page_main_extent(page)
                    };
                    hit = if on_close { Hit::Close(i) } else { Hit::Sel(i) };
                    break;
                }
                main_offset += self.page_main_extent(page) + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 } + self.item_spacing();
            }
            if let Hit::None = hit
                && self.addable && main >= main_offset && main <= main_offset + TAB_ADD_W {
                    hit = Hit::Add;
                }
        }

        match hit {
            Hit::Sel(i) => {
                // 锁定守卫：switchable=false 或该页 disabled 时，点击页签主体不切换
                //（返回 Ignored 走内容区兑底，点在标签条上时 pane_at_content 为 None，无副作用）
                let disabled = self.pages.borrow().get(i).map(|p| p.disabled).unwrap_or(false);
                if !self.switchable || disabled {
                    return TabStripAction::Ignored;
                }
                self.select_page(i);
                self.is_pressed = true;
                self.pressed_tab = Some(i);
                TabStripAction::Selected(i)
            }
            Hit::Close(i) => match self.remove_page_at(i) {
                Some(title) => TabStripAction::Closed(i, title),
                None => TabStripAction::Ignored,
            },
            Hit::Add => {
                let (idx, title) = self.append_page();
                TabStripAction::Added(idx, title)
            }
            Hit::None => TabStripAction::Ignored,
        }
    }

    /// 只读命中：给定坐标（与 [`Self::handle_mouse_pressed`] 同一坐标空间）返回标签条内
    /// 被命中的标签索引。落在条带外 / 空白 / 滚动箭头 / + 按钮区一律返回 `None`。
    /// 复用 `handle_mouse_pressed` 的槽位几何（`strip_rect` 边界 + `strip_scroll` 折算 + `slot_bounds`
    /// 逐页比对），但**不选中 / 不删除 / 不滚动**——供宿主 `@contextmenu` 反查被右键的标签。
    pub fn strip_index_at(&self, mx: f32, my: f32) -> Option<usize> {
        let (srx, sry, srw, srh) = self.strip_rect();
        if mx < srx || mx > srx + srw || my < sry || my > sry + srh {
            return None;
        }
        let vertical = self.is_vertical();
        let main_screen = if vertical { my } else { mx };
        let main = main_screen + self.strip_scroll;
        if main > self.strip_right_edge() {
            return None;
        }
        let pages = self.pages.borrow();
        let mut main_offset = self.strip_content_main_start();
        for (i, page) in pages.iter().enumerate() {
            if page.hidden { continue; }
            let (card_left, card_right) = self.slot_bounds(page, main_offset);
            if main >= card_left && main <= card_right {
                return Some(i);
            }
            main_offset += self.page_main_extent(page)
                + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 }
                + self.item_spacing();
        }
        None
    }

    /// 指定页签标题在窗口逻辑坐标下的原位编辑矩形 `(x, y, w, h)`。
    ///
    /// 与 `render` 的条带槽位及 `render_tab_item` 的 HLayout/VLayout 几何同源：
    /// `TabItemLayout` 中声明 `inline-edit: "true"` 的 Label 决定编辑框左缘，右缘延伸到
    /// 页签内容区右缘（给输入留足宽度，且不覆盖关闭 ×）；无模板时整块标题槽位可编辑。
    pub fn inline_edit_rect_for_index(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let pages = self.pages.borrow();
        if index >= pages.len() || pages[index].hidden {
            return None;
        }
        let (sx, sy, sw, sh) = self.strip_rect();
        let vertical = self.is_vertical();
        let mut main_offset = self.strip_content_main_start() - self.strip_scroll;
        for (i, page) in pages.iter().enumerate() {
            if page.hidden {
                continue;
            }
            let main_extent = self.page_main_extent(page);
            let slot_len = main_extent + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 };
            let main_pos = main_offset + self.item_spacing() * 0.5;
            if i == index {
                let (item_x, item_y, item_w, item_h) = if vertical {
                    (sx + 6.0, main_pos, (sw - 12.0).max(0.0), main_extent)
                } else {
                    (main_pos, sy, main_extent, sh)
                };
                let (tx, ty, _th) = match &self.item_template {
                    Some(it) => {
                        let inst = self.instantiate_item_template(it, &page.title, &page.header_vars);
                        self.find_inline_edit_pos(&inst, &page.title, &page.header_vars, item_x, item_y, item_w, item_h)?
                    }
                    None => (item_x, item_y, item_h),
                };
                return if vertical {
                    Some((sx, ty, sw, (item_y + item_h - ty).max(1.0)))
                } else {
                    Some((tx, sy, (item_x + item_w - tx).max(1.0), sh))
                };
            }
            main_offset += slot_len + self.item_spacing();
        }
        None
    }

    fn find_inline_edit_pos(
        &self,
        comp: &Component,
        title: &str,
        vars: &HashMap<String, String>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Option<(f32, f32, f32)> {
        if self.item_node_hidden(comp, title, vars) {
            return None;
        }
        match comp.tag.as_str() {
            "HLayout" | "BoxLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let visible: Vec<&Component> = comp.children.iter()
                    .filter(|c| !self.item_node_hidden(c, title, vars)).collect();
                let mut cx = x;
                for (i, c) in visible.iter().enumerate() {
                    let cw = self.estimate_node_width_with_vars(c, title, vars);
                    if let Some(found) = self.find_inline_edit_pos(c, title, vars, cx, y, cw, h) {
                        return Some(found);
                    }
                    if i + 1 < visible.len() {
                        cx += cw + space;
                    }
                }
                None
            }
            "VLayout" => {
                let space = self.get_attr_px(comp, "space").unwrap_or(0.0);
                let visible: Vec<&Component> = comp.children.iter()
                    .filter(|c| !self.item_node_hidden(c, title, vars)).collect();
                let n = visible.len();
                let mut cy = y;
                for (i, c) in visible.iter().enumerate() {
                    let ch = self.get_attr_px(c, "height").unwrap_or(h / n.max(1) as f32);
                    if let Some(found) = self.find_inline_edit_pos(c, title, vars, x, cy, w, ch) {
                        return Some(found);
                    }
                    if i + 1 < n {
                        cy += ch + space;
                    }
                }
                None
            }
            _ if crate::component::widget::tree::Tree::is_inline_edit_target(comp) => {
                let has_h = comp.attributes.contains_key("height");
                let node_h = if has_h { self.get_attr_px(comp, "height").unwrap_or(h) } else { h };
                let v_align = self.item_attr_str(comp, "v-align").unwrap_or_default();
                let ny = if has_h {
                    match v_align.as_str() {
                        "top" => y,
                        "bottom" => y + h - node_h,
                        _ => y + (h - node_h) * 0.5,
                    }
                } else {
                    y
                };
                Some((x, ny, node_h))
            }
            _ => None,
        }
    }

    /// 删除指定索引标签页，返回其原标题；同步收缩选中索引。同时失效悬停态。
    fn remove_page_at(&mut self, index: usize) -> Option<String> {
        let title = {
            let mut pages = self.pages.borrow_mut();
            if index >= pages.len() {
                return None;
            }
            pages.remove(index).title
        };
        let count = self.pages.borrow().len();
        if count == 0 {
            self.selected_index = 0;
        } else if index < self.selected_index {
            self.selected_index -= 1;
        } else if self.selected_index >= count {
            self.selected_index = count - 1;
        }
        self.hovered_tab = None;
        self.hovered_close = None;
        // 标签变少后可能不再溢出：回收超出可滚范围的偏移，避免视口空白
        self.strip_scroll = self.strip_scroll.min(self.strip_max_scroll());
        Some(title)
    }

    /// 追加一个默认标题的新标签页并选中，返回 (新索引, 标题)。
    fn append_page(&mut self) -> (usize, String) {
        let (idx, title) = {
            let mut pages = self.pages.borrow_mut();
            let title = format!("标签 {}", pages.len() + 1);
            pages.push(TabPage::new(&title));
            (pages.len() - 1, title)
        };
        self.selected_index = idx;
        self.hovered_tab = Some(idx);
        // 新增标签滚入视口
        self.ensure_strip_visible(idx);
        (idx, title)
    }

    /// 更新标签条悬停态（主体 / × / + / 滚动箭头），供固有方法与 Hoverable 共用。
    /// 主轴屏幕坐标加回 strip_scroll 折算为标签条内容空间主轴坐标，与点击命中一致。
    fn update_strip_hover(&mut self, mx: f32, my: f32) {
        let mut h_tab = None;
        let mut h_close = None;
        let mut h_add = false;
        let mut h_prev = false;
        let mut h_next = false;
        let (srx, sry, srw, srh) = self.strip_rect();
        if my >= sry && my <= sry + srh
            && mx >= srx && mx <= srx + srw {
            let vertical = self.is_vertical();
            let main_screen = if vertical { my } else { mx };
            let strip_end = if vertical { sry + srh } else { srx + srw };
            // 溢出滚动两端箭头（替代旧滚动条）按屏幕坐标命中，优先于 + 与标签，且不进内容空间折算
            let on_arrow = match self.strip_scroll_arrow_rects() {
                Some((p0, p1, n0, n1, c0, c1)) => {
                    let cross = if vertical { mx } else { my };
                    if cross >= c0 && cross <= c1 {
                        if main_screen >= p0 && main_screen <= p1 {
                            h_prev = true;
                            true
                        } else if main_screen >= n0 && main_screen <= n1 {
                            h_next = true;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                }
                None => false,
            };
            // 钉住的 + 按钮（溢出时）按屏幕坐标命中，不进内容空间折算
            let pinned_add = !on_arrow && self.strip_add_pinned() && main_screen >= strip_end - TAB_ADD_W;
            let sx = main_screen + self.strip_scroll;
            if on_arrow {
                // 命中滚动箭头：不悬停任何标签 / + 按钮
            } else if pinned_add {
                h_add = true;
            } else if sx <= self.strip_right_edge() {
                let pages = self.pages.borrow();
                let mut main_offset = self.strip_content_main_start();
                for (i, page) in pages.iter().enumerate() {
                    if page.hidden { continue; }
                    let (card_left, card_right) = self.slot_bounds(page, main_offset);
                    if sx >= card_left && sx <= card_right {
                        // 竖向：× 在交叉轴(x)末侧，按 mx 命中；横向：× 在主轴末侧，按 sx(main) 命中
                        let on_close = if vertical {
                            matches!(self.vertical_close_x(), Some((cx0, cx1)) if mx >= cx0 && mx <= cx1)
                        } else {
                            self.closable && sx >= card_left + self.page_main_extent(page)
                        };
                        if on_close {
                            h_close = Some(i);
                        } else if !page.disabled {
                            // 禁用页不给主体悬停态（避免可点暗示；× 悬停不受影响）
                            h_tab = Some(i);
                        }
                        break;
                    }
                    main_offset += self.page_main_extent(page) + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 } + self.item_spacing();
                }
                if h_tab.is_none() && h_close.is_none()
                    && self.addable && sx >= main_offset && sx <= main_offset + TAB_ADD_W {
                        h_add = true;
                    }
            }
        }
        self.hovered_tab = h_tab;
        self.hovered_close = h_close;
        self.hovered_add = h_add;
        self.hovered_scroll_prev = h_prev;
        self.hovered_scroll_next = h_next;
    }

    pub fn handle_mouse_release(&mut self, x: f32, y: f32) -> bool {
        let was_pressed = self.is_pressed;
        self.is_pressed = false;
        self.pressed_tab = None;

        let mut any_released = false;

        if self.selected_index < self.pages.borrow().len() {
            let interactive = self.find_interactive_entries();
            use crate::operation::clickable::Clickable;
            for (cid, widget_ptr) in &interactive {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        if splitter.is_dragging {
                            splitter.handle_mouse_release();
                            // 抬起定值——与顶层 Splitter 臂同语义，以子件 id 冒泡 @change
                            if *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Change, *cid)
                                    .with_value(splitter.split_ratio));
                            }
                            any_released = true;
                        }
                        // 面板内深层子件（Button 按下态 / 嵌套条拖拽态）同样需抬起清理，
                        // 其冒泡事件（含嵌套层 @change）一并回收上抛。
                        splitter.handle_content_mouse_release(x, y);
                        let bubbled = splitter.take_pending_events();
                        if !bubbled.is_empty() {
                            self.pending_events.extend(bubbled);
                            any_released = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                        && slider.is_dragging {
                            slider.handle_mouse_release();
                            any_released = true;
                        }
                    // 页内 Code 结束滚动条拖拽 / 结束原生拖动扩展选区；非空选区以子件 id 冒泡 @select
                    //（与 registry 顶层 Code 抬起臂同语义；事件经 pending_events 由顶层统一回收）。
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        if code.end_scrollbar_drag() {
                            any_released = true;
                        }
                        if code.is_dragging {
                            if let Some(selected_text) = code.end_drag_selection()
                                && *cid != 0 {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Select, *cid)
                                        .with_value(selected_text));
                                }
                            any_released = true;
                        }
                    }
                    // 通用抬起兜底：页内的 B 通道自定义组件不属上面任何内置类型，
                    // 不扫一遍它的 `:pressed` 会永久残留。内置组件未覆写 on_mouse_release → no-op。
                    if w.on_mouse_release(x, y) {
                        any_released = true;
                    }
                }
            }
        }

        was_pressed || any_released
    }

    /// 转发字符输入到内容组件（Input/TextArea 等）
    pub fn handle_char_input(&mut self, c: char) -> bool {
        // advice #40：页内 ScrollView 自持的子件（Repeater 展开的 KV 输入框）优先走它的焦点链。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(mut sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_char_input(c) {
                        self.pending_events.extend(scroll.take_pending_events());
                        return true;
                    }
        }
        let interactive = self.find_interactive_entries();
        for (cid, widget_ptr) in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly {
                        input.insert_char(c);
                        // advice #40：页内 Input 逐字输入须以子件 id 冒泡 @input，
                        // 否则 View 模型收不到编辑值、下一次同步会把已键入内容刷回旧值。
                        if *cid != 0 {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Input, *cid)
                                .with_value(input.text.clone()));
                        }
                        return true;
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        if *cid != 0 {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Input, *cid)
                                .with_value(textarea.text.clone()));
                        }
                        return true;
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.handle_char_input(c);
                        return true;
                    }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing()
                        && table.handle_edit_char(c) {
                            return true;
                        }
                // 页内 Code 逐字符输入——以子件 id 为源冒泡 @input（携实时全文，
                // 与顶层 Code 字符臂同口径；页内件不在主注册表，顶层以 Tab id 发的事件命中不了 DSL 声明在子件上的 handler）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && code.is_focused && !code.readonly {
                        code.insert_char(c);
                        if *cid != 0 {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Input, *cid)
                                .with_value(code.text.clone()));
                            // 页内 Code 逐字符输入后光标右移，随全文之外再回报落点冒泡 @cursorchange
                            //（与 registry 顶层 Code 字符臂同语义——顶层臂只覆盖直接持有的 Code，Tab 桥需自发）。
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::CursorChange, *cid)
                                .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                        }
                        return true;
                    }
            }
        }
        false
    }

    /// 转发按键事件到内容组件
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> bool {
        // advice #40：页内 ScrollView 自持输入件的退格/删除/回车/方向键同样经它下钻。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(mut sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_key_event(key, mods) {
                        self.pending_events.extend(scroll.take_pending_events());
                        return true;
                    }
        }
        let interactive = self.find_interactive_entries();
        for (cid, widget_ptr) in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly {
                        // 含 Ctrl+A/C/X/V 全选/复制/剪切/粘贴，统一交由组件处理。
                        if input.handle_key(key) {
                            if *cid != 0 {
                                if key == "Enter" {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Confirm, *cid)
                                        .with_value(input.text.clone()));
                                } else if matches!(key, "Backspace" | "Delete" | "Ctrl+x" | "Ctrl+v") {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Input, *cid)
                                        .with_value(input.text.clone()));
                                }
                            }
                            return true;
                        }
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused
                        && textarea.handle_key(key, mods) {
                            if *cid != 0 && matches!(key, "Backspace" | "Delete" | "Ctrl+x" | "Ctrl+v") {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Input, *cid)
                                    .with_value(textarea.text.clone()));
                            }
                            return true;
                        }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused
                        && rich.handle_key(key, mods) { return true; }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing()
                        && table.handle_edit_key(key) {
                            return true;
                        }
                // 页内 Code 命名按键（退格/删除/回车/Tab/方向键/Ctrl 系）——
                // 同字符臂以子件 id 冒泡 @input；可打印字符另走 handle_char_input。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && code.is_focused
                        && code.handle_key(key) {
                            if *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Input, *cid)
                                    .with_value(code.text.clone()));
                                // 页内 Code 命名按键（方向键/Home/End/退格/回车等）后光标位移，
                                // 随全文之外再回报落点冒泡 @cursorchange（与 registry 顶层 Code 按键臂同语义）。
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::CursorChange, *cid)
                                    .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                            }
                            return true;
                        }
            }
        }
        false
    }

    /// 转发 IME 预编辑到内容组件
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        input.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        textarea.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.set_ime_preedit(Some(text.to_string()));
                        return true;
                    }
            }
        }
        false
    }

    /// 转发 IME 提交到内容组件
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly {
                        input.commit_ime_text(text);
                        return true;
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        return true;
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused && !rich.is_readonly {
                        rich.commit_ime_text(text);
                        return true;
                    }
            }
        }
        false
    }

    /// 转发异步粘贴结果到内容组件中处于 `paste_pending` 认领态的 Input/TextArea
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && input.paste_pending
                        && input.apply_paste_result(text.clone()) {
                            return true;
                        }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && textarea.paste_pending
                        && textarea.apply_paste_result(text.clone()) {
                            return true;
                        }
            }
        }
        false
    }

    /// 转发文件选择结果到内容组件中 `pick_token` 匹配的 Upload 组件；认领成功且
    /// 选中非空时以该 Upload 的模板 id 回带一个 `@change`（value=全路径 CSV）供顶层派发。
    pub fn handle_file_picked(&mut self, token: u64, paths: Vec<String>) -> Vec<crate::event::event::Event> {
        use crate::component::widget::upload::UploadComponent;
        use crate::event::event::{Event, EventType};
        let mut pages = self.pages.borrow_mut();
        if self.selected_index >= pages.len() {
            return Vec::new();
        }
        let page = &mut pages[self.selected_index];
        // 容器模板缓存件（带 template_id）
        for c in &mut page.cached_widgets {
            if let Ok(mut w) = c.widget.lock()
                && let Some(upload) = w.as_any_mut().downcast_mut::<UploadComponent>()
                    && upload.pick_token == Some(token) && upload.apply_file_picked(token, paths.clone()) {
                        if paths.is_empty() {
                            return Vec::new();
                        }
                        return vec![Event::new(EventType::Change, c.template_id).with_value(paths.join(","))];
                    }
        }
        // 非容器模板内容件（按索引对应 content_widget_ids）
        for (i, id) in page.content_widget_ids.iter().enumerate() {
            if let Some(wp) = page.content_widgets.get(i)
                && let Ok(mut w) = wp.lock()
                    && let Some(upload) = w.as_any_mut().downcast_mut::<UploadComponent>()
                        && upload.pick_token == Some(token) && upload.apply_file_picked(token, paths.clone()) {
                            if paths.is_empty() {
                                return Vec::new();
                            }
                            return vec![Event::new(EventType::Change, *id).with_value(paths.join(","))];
                        }
        }
        Vec::new()
    }

    /// 同一 Tab 页内只允许一个输入件持有焦点（advice #40、#59）。
    /// 与 `ScrollView::clear_other_input_focus` / `Splitter::clear_focus_except` 同语义。
    fn clear_focused_editors_except(&self, except: &WidgetPtr) {
        use crate::component::widget::{code::Code, input::Input, rich_text::RichEditor, textarea::TextArea};
        for (_, wp) in self.find_interactive_entries() {
            if std::sync::Arc::ptr_eq(&wp, except) {
                continue;
            }
            if let Ok(mut w) = wp.lock() {
                let any = w.as_any_mut();
                if let Some(input) = any.downcast_mut::<Input>() {
                    input.set_focused(false);
                } else if let Some(ta) = any.downcast_mut::<TextArea>() {
                    ta.set_focused(false);
                } else if let Some(rich) = any.downcast_mut::<RichEditor>() {
                    rich.set_focused(false);
                } else if let Some(code) = any.downcast_mut::<Code>() {
                    code.set_focused(false);
                }
            }
        }
        // advice #59：页内 ScrollView 自持的 Repeater 输入件同属「同一 Tab 页」，
        // 点击另一输入件时也必须释放其焦点，否则两个光标同时常亮。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.clear_other_input_focus(except);
                }
        }
    }

    /// 检查内容组件中是否有聚焦的输入控件
    pub fn has_focused_input(&self) -> bool {
        // advice #40：页内 ScrollView 持有 Repeater 展开的输入件，焦点在其内部时本 Tab 亦为聚焦宿主。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.has_focused_input() {
                        return true;
                    }
        }
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        return true;
                    }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        return true;
                    }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        return true;
                    }
                if let Some(code) = w.as_any().downcast_ref::<crate::component::widget::code::Code>()
                    && code.is_focused && !code.readonly {
                        return true;
                    }
            }
        }
        false
    }

    /// 聚焦内容组件的软键盘类型（1=单行 2=多行 3=数字 4=密码，0=无），供 registry 写入 ime_mode
    pub fn ime_mode(&self) -> u8 {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                let m = crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
                if m != 0 {
                    return m;
                }
            }
        }
        0
    }

    /// 清除所有页面中 Input/TextArea 的焦点和 hover 状态
    /// 当外部组件（如 Select）获得焦点时调用
    pub fn clear_input_focus(&mut self) -> bool {
        let mut any_changed = false;
        // advice #59：页内 ScrollView 自持的 Repeater 输入件不在 Tab 的 cached/content 表里，
        // 此前失焦只清 Tab 直属输入 ⇒ 点击 URL / 空白区 / 切换标签后页内光标残影不消失。
        // 下钻到页内 ScrollView（它自己会把发生跃变的子件 mark_child_dirty 以擦除旧光标像素）。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(mut sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.clear_input_focus() {
                        any_changed = true;
                    }
                    self.pending_events.extend(scroll.take_pending_events());
                }
        }
        let pages = self.pages.borrow();
        for page in pages.iter() {
            for c in &page.cached_widgets {
                if let Ok(mut w) = c.widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    // 页内 Code 失焦——清焦点态（编辑回写已逐键走 @input，失焦不再补发；
                    // 与 registry 顶层 Code 失焦臂同语义，但页内件不单独发 @blur——顶层 blur 链只认主注册表 id）。
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                        && code.is_focused { code.set_focused(false); any_changed = true; }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered { button.is_hovered = false; any_changed = true; }
                }
            }
            for widget_ptr in &page.content_widgets {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                        && code.is_focused { code.set_focused(false); any_changed = true; }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered { button.is_hovered = false; any_changed = true; }
                }
            }
            for widget_ptr in page.cached_widget_map.values() {
                if let Ok(mut w) = widget_ptr.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused { input.set_focused(false); any_changed = true; }
                        if input.is_hovered { input.is_hovered = false; any_changed = true; }
                    }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_focused { textarea.set_focused(false); any_changed = true; }
                        if textarea.is_hovered { textarea.is_hovered = false; any_changed = true; }
                    }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        if rich.is_focused { rich.set_focused(false); any_changed = true; }
                        if rich.is_hovered { rich.is_hovered = false; any_changed = true; }
                    }
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                        && code.is_focused { code.set_focused(false); any_changed = true; }
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        if select.is_focused { select.is_focused = false; any_changed = true; }
                        if select.is_hovered { select.is_hovered = false; any_changed = true; }
                    }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered { button.is_hovered = false; any_changed = true; }
                }
            }
        }
        any_changed
    }

    /// 转发光标闪烁到内容组件
    /// 帧同步驱动光标闪烁，返回是否有光标变化
    pub fn tick_cursor(&self) -> bool {
        let mut any_changed = false;
        // advice #59：`has_focused_input()` 已下钻页内 ScrollView，故 LoadingTick 会持续调本函数；
        // 若此处不下钻，ScrollView 内的 Repeater 输入件 `tick_cursor` 永不执行 ⇒ 光标常亮不闪烁。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.tick_cursor() {
                        any_changed = true;
                    }
        }
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    && input.tick_cursor() {
                        any_changed = true;
                    }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                    && textarea.tick_cursor() {
                        any_changed = true;
                    }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.tick_cursor() {
                        any_changed = true;
                    }
            }
        }
        any_changed
    }

    /// 转发滚动偏移更新到内容组件
    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        let interactive = self.find_interactive_widgets();
        for widget_ptr in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        input.update_scroll_offset(render);
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.scroll_y = rich.update_scroll(render);
                    }
            }
        }
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.update_strip_hover(mx, my);
        // 分隔条悬停态（悬停/拖拽中提亮），变化重绘由调用方按 dirty 标记推进
        self.update_split_bar_hover(mx, my);
    }

    /// 确保主栏当前选中页的内容 widget 已创建（历史入口，等价 `ensure_pane_widgets(Main)`）。
    pub fn ensure_content_widgets(&self) {
        self.ensure_pane_widgets(TabPane::Main);
    }

    ///  确保某栏位当前选中页的内容 widget 已创建：几何以**该栏位**内容矩形为准
    /// （未分屏时主栏矩形与 `content_rect` 逐字一致，零回归）。
    pub fn ensure_pane_widgets(&self, pane: TabPane) {
        let index = self.pane_index(pane);

        let pages = self.pane_pages(pane).borrow();
        if index >= pages.len() {
            return;
        }

        // 先检查是否已有 widgets
        if !pages[index].content_widgets.is_empty() {
            return;
        }

        // 检查容器模板的 cached_widgets 是否已创建
        let has_cached = !pages[index].cached_widgets.is_empty();

        // 克隆模板以避免借用冲突（T4：内联 content_template 优先，否则按 template_key 从命名池解析）
        let template = match self.resolve_page_template(&pages[index]) {
            Some(t) => t,
            None => return,
        };
        drop(pages); // 释放 borrow 再 borrow_mut

        // 对于 Layout/VLayout/HLayout 容器模板，不创建 content_widgets，
        // 让渲染走 render_template_content 分支（递归渲染所有子组件）
        let container = matches!(template.tag.as_str(), "Layout" | "VLayout" | "HLayout" | "BoxLayout");
        if container && has_cached {
            return;
        }
        self.build_page_widgets(pane, index, &template);
    }

    ///  按某栏位的内容矩形为指定页构建子件：容器模板走 `cached_widgets`（递归采一切叶子），
    /// 其余走 `content_widgets`。构建前先刷新继承底色映射（覆盖整棵模板子树，两条分支均可按 id 命中）。
    fn build_page_widgets(&self, pane: TabPane, page_idx: usize, template: &Component) {
        let (cx, content_y, cw, content_h) = self.pane_content_rect(pane);
        self.refresh_inner_bg_map(template);
        if matches!(template.tag.as_str(), "Layout" | "VLayout" | "HLayout" | "BoxLayout") {
            let cached = self.collect_all_widgets(template, cx + 8.0, content_y + 8.0, cw - 16.0, content_h - 16.0);
            let mut map = HashMap::new();
            for c in &cached {
                map.insert(c.template_id, c.widget.clone());
            }
            let mut pages = self.pane_pages(pane).borrow_mut();
            if let Some(page) = pages.get_mut(page_idx) {
                page.cached_widget_map = map;
                page.cached_widgets = cached;
            }
        } else {
            let widget_pairs = self.create_widgets_from_template(template, cx + 8.0, content_y + 8.0, cw - 16.0, content_h - 16.0);
            let (mut widgets, mut ids, mut dsl_ids) = (Vec::new(), Vec::new(), Vec::new());
            for (w, id, dsl) in widget_pairs {
                widgets.push(w);
                ids.push(id);
                dsl_ids.push(dsl);
            }
            // 记录各子件相对「当前栏位内容矩形内缩 8px 后」的 y 偏移：
            // 渲染期据此锚定当前 pane_content_rect，无累积、与命中链同坐标。
            let rel: Vec<f32> = widgets.iter()
                .map(|w| w.lock().map(|g| g.get_position().1 - (content_y + 8.0)).unwrap_or(0.0))
                .collect();
            {
                let mut pages = self.pane_pages(pane).borrow_mut();
                if let Some(page) = pages.get_mut(page_idx) {
                    page.content_widgets = widgets;
                    page.content_widget_ids = ids;
                    page.content_dsl_ids = dsl_ids;
                }
            }
            let slot = match pane { TabPane::Main => 0, TabPane::Split => 1 };
            self.content_rel_y.borrow_mut()[slot] = rel;
        }
    }

    /// 从模板创建 widget 列表，返回 (WidgetPtr, template_id, DSL id) 元组
    fn create_widgets_from_template(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<(WidgetPtr, u64, String)> {
        // hidden 子树：不创建任何 widget（级联）。
        if huiyu_gui_ui::tree::locate::is_hidden_component(template) {
            return Vec::new();
        }
        
        

        let mut widgets = Vec::new();

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_y, child_w, child_h, child) in child_positions {
                if let Some(w) = self.create_single_widget(child, child_x, child_y, child_w, child_h) {
                    widgets.push((w, child.id, crate::component::widget::widget_trait::component_dsl_id(child).unwrap_or_default()));
                }
            }
        } else if template.tag == "VLayout" {
            for (child_x, child_y, child_w, child_h, child) in
                self.calc_vlayout_child_positions(template, x, y, width, height)
            {
                if let Some(w) = self.create_single_widget(child, child_x, child_y, child_w, child_h) {
                    widgets.push((w, child.id, crate::component::widget::widget_trait::component_dsl_id(child).unwrap_or_default()));
                }
            }
        } else if layout_util::is_stack_family(&template.tag) {
            // 同族扩散面：叠放族（FrameLayout/StackLayout）此前不在本页模板白名单里
            // ⇒ 掉进下面的叶子分支，只建容器自身（背景照画）、页子件一个都不建。
            // 容器自身继续建出（改造前它就在），再按主引擎 `locate::calculate_box_layout`
            // 的同一套叠放几何递归子件；未写高度的子件铺满内容盒。
            let mut out = Vec::new();
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                out.push((w, template.id, crate::component::widget::widget_trait::component_dsl_id(template).unwrap_or_default()));
            }
            let kids = layout_util::stack_child_positions(template, x, y, width, height,
                |kid, _cw| layout_util::size_or(kid, "height", height));
            for (child_x, child_y, child_w, child_h, child) in kids {
                out.extend(self.create_widgets_from_template(child, child_x, child_y, child_w, child_h));
            }
            return out;
        } else {
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                widgets.push((w, template.id, crate::component::widget::widget_trait::component_dsl_id(template).unwrap_or_default()));
            }
        }

        widgets
    }

    /// 创建单个 widget
    fn create_single_widget(&self, component: &Component, x: f32, y: f32, width: f32, height: f32) -> Option<WidgetPtr> {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        let widget = create_widget(component, &layout, 1.0);
        // 无显式底色的内部 Label 注入继承底色（映射由 refresh_inner_bg_map 以本容器底色播种算出）
        if let Some(w) = &widget {
            let bg_map = self.inner_bg_map.borrow();
            crate::component::widget::widget_trait::apply_inherited_bg(w, component, &bg_map);
        }
        widget
    }

    /// 以 TabControl 自身底色为种子，沿页面模板子树计算「继承底色来源」映射，
    /// 供 create_single_widget 为内部无显式底色的 Label 注入，替代旧「恒铺主题 surface(白)」语义。
    /// 在每次顶层构建页面前调用一次（映射覆盖整棵模板子树，递归创建的叶子均可按 id 命中）。
    fn refresh_inner_bg_map(&self, template: &Component) {
        let seed = self.background_color.as_ref().and_then(|cs| match cs {
            // 渐变视为「非纯色」，不作为子件继承底色种子（避免把渐变铺给子件）。
            ColorStyle::Color(c) => Some(crate::component::widget::label::BgSource::Explicit(*c)),
            _ => None,
        });
        let mut bg_map = HashMap::new();
        crate::component::widget::widget_trait::compute_inherited_bg_map(std::slice::from_ref(template), seed, &mut bg_map);
        *self.inner_bg_map.borrow_mut() = bg_map;
    }

    /// advice #60：运行期换肤后，按整棵最新组件树重算的继承底色刷新页内自持子件。
    /// 此前 `inner_bg_map` 与内件的 `inherited_bg` 只在建页时烘一次（旧皮肤 `BgSource::Explicit`），
    /// 换肤重放只扫主注册表 ⇒ 页内 14px 留白 / `.skin-kv-head` 等旧底色块永久残留。
    pub(crate) fn refresh_inner_inherited_bg(
        &self,
        bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
    ) {
        *self.inner_bg_map.borrow_mut() = bg_map.clone();
        // 主栏 + 分屏副栏两页集合都要刷；容器模板走 cached_widgets（带 tag 快照），
        // 非容器模板走 content_widgets（按具体类型注入），避免任一路径残留旧皮肤底色。
        for pane in [TabPane::Main, TabPane::Split] {
            let pages = self.pane_pages(pane).borrow();
            for page in pages.iter() {
                for c in &page.cached_widgets {
                    crate::component::widget::widget_trait::apply_inherited_bg_for_id(
                        &c.widget, &c.tag, c.template_id, bg_map,
                    );
                }
                for (i, w) in page.content_widgets.iter().enumerate() {
                    let id = page.content_widget_ids.get(i).copied().unwrap_or(0);
                    crate::component::widget::widget_trait::apply_inherited_bg_for_widget(w, id, bg_map);
                }
            }
        }
    }

    /// 递归收集容器模板中的所有叶子子组件（交互+非交互），缓存避免每帧 create_widget
    fn collect_all_widgets(&self, template: &Component, x: f32, y: f32, width: f32, height: f32) -> Vec<CachedWidget> {
        // hidden 子树：不收集任何 widget（级联），与 collect_layout_positions 口径一致。
        if huiyu_gui_ui::tree::locate::is_hidden_component(template) {
            return Vec::new();
        }
        let mut widgets = Vec::new();

        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_y, child_w, child_h, child) in child_positions {
                widgets.extend(self.collect_all_widgets(child, child_x, child_y, child_w, child_h));
            }
        } else if template.tag == "VLayout" {
            for (child_x, child_y, child_w, child_h, child) in
                self.calc_vlayout_child_positions(template, x, y, width, height)
            {
                widgets.extend(self.collect_all_widgets(child, child_x, child_y, child_w, child_h));
            }
        } else if layout_util::is_stack_family(&template.tag) {
            // 同族扩散面：与 create_widgets_from_template 的叠放臂同源——
            // 容器自身建出（背景/边框），子件按 `locate::calculate_box_layout` 的叠放几何递归收集，
            // hidden 的非当前页由 `stack_child_positions` 就地过滤（不建件、不进命中）。
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler: None,
                    dsl_id: crate::component::widget::widget_trait::component_dsl_id(template).unwrap_or_default(),
                    x, y, width, height,
                });
            }
            let kids = layout_util::stack_child_positions(template, x, y, width, height,
                |kid, _cw| layout_util::size_or(kid, "height", height));
            for (child_x, child_y, child_w, child_h, child) in kids {
                widgets.extend(self.collect_all_widgets(child, child_x, child_y, child_w, child_h));
            }
        } else {
            // 叶子组件：创建并缓存
            if let Some(w) = self.create_single_widget(template, x, y, width, height) {
                let click_handler = template.attributes.get("@click")
                    .and_then(|v| match v {
                        AttrValue::String(s) => Some(s.clone()),
                        _ => None,
                    });
                widgets.push(CachedWidget {
                    template_id: template.id,
                    tag: template.tag.clone(),
                    widget: w,
                    click_handler,
                    dsl_id: crate::component::widget::widget_trait::component_dsl_id(template).unwrap_or_default(),
                    x, y, width, height,
                });
            }
        }

        widgets
    }

    /// 从某栏当前选中页的 cached_widget_map 中查找匹配的 widget 实例（O(1) 查找）
    fn find_cached_widget(&self, pane: TabPane, component: &Component) -> Option<WidgetPtr> {
        let pages = self.pane_pages(pane).borrow();
        let index = self.pane_index(pane);
        if index >= pages.len() {
            return None;
        }
        pages[index].cached_widget_map.get(&component.id).cloned()
    }

    /// 通过 component id 在所有页面（主栏 + 分屏副栏）的缓存中查找 widget 实例
    /// 用于外部（如 WidgetRegistry）通过 widget_id 查找 TabControl 内部的 List/Tree 等组件
    /// 如果缓存为空，会先创建所有页面的缓存 widget
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        // 先尝试查找
        if let Some(w) = self.search_cached_widget(widget_id) {
            return Some(w);
        }
    
        // 缓存为空，确保所有页面的 widget 都被创建后再查找
        self.ensure_all_pages_widgets();
        self.search_cached_widget(widget_id)
    }
    
    ///  在主/副两栏所有页的 `cached_widget_map` 与 `content_widget_ids` 中按 id 取子件指针。
    ///  改「当前页优先」：同模板多页实例化（`TabTemplate` + 动态页）使不同页的子件共享
    /// 同一 `template_id`，命令寻址/绑定重放应先命中可见页，而非页序首位的隐藏页。
    /// 遍历序：主栏当前页 → 副栏当前页 → 其余各页。
    fn search_cached_widget(&self, widget_id: u64) -> Option<WidgetPtr> {
        for pane in [TabPane::Main, TabPane::Split] {
            if let Some(w) = self.search_page_widget(pane, self.pane_index(pane), widget_id) {
                return Some(w);
            }
        }
        for pane in [TabPane::Main, TabPane::Split] {
            let (len, cur) = {
                let pages = self.pane_pages(pane).borrow();
                (pages.len(), self.pane_index(pane))
            };
            for i in 0..len {
                if i == cur {
                    continue;
                }
                if let Some(w) = self.search_page_widget(pane, i, widget_id) {
                    return Some(w);
                }
            }
        }
        None
    }

    ///  从指定栏位指定页的缓存/内容件集合中按 `template_id` 取指针。
    ///
    /// 扁平表不含宿主**自持**的内层件（TabPage 内联 `ScrollView` 的内容子件等由 SV 自己
    /// 持有、不进 `cached_widget_map`），故扁平查失败后再沿 `child_widget_entries` 逐根件
    /// 递归下钻（advice §66 建议 1）。判据：宿主链上任意层级写 `id:` 的子件都必须能按 id 命中。
    fn search_page_widget(&self, pane: TabPane, page_idx: usize, widget_id: u64) -> Option<WidgetPtr> {
        let roots: Vec<WidgetPtr> = {
            let pages = self.pane_pages(pane).borrow();
            let page = pages.get(page_idx)?;
            if let Some(widget_ptr) = page.cached_widget_map.get(&widget_id) {
                return Some(widget_ptr.clone());
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if *id == widget_id
                    && let Some(widget_ptr) = page.content_widgets.get(i) {
                        return Some(widget_ptr.clone());
                    }
            }
            page.cached_widget_map
                .values()
                .cloned()
                .chain(page.content_widgets.iter().cloned())
                .collect()
        };
        // 释放 RefCell borrow 后再下钻（下钻会 lock 子件、可能重入其他容器的缓存）。
        for root in roots {
            if let Some(hit) = Self::search_host_inner_by_numeric_id(&root, widget_id, 0) {
                return Some(hit);
            }
        }
        None
    }

    /// 沿宿主自持子件递归按 `u64` id 命中（advice §66 建议 1）。
    ///
    /// 只走 `child_widget_entries`（宿主对子件集合的自述），不碰 `host_content_children`——
    /// 后者的滚动门控是坐标正确性保护（见 [`Widget::host_content_children`] 处的注释），
    /// 而这里只需要「有哪些件」，与滚动无关。
    fn search_host_inner_by_numeric_id(host: &WidgetPtr, widget_id: u64, depth: usize) -> Option<WidgetPtr> {
        // 深度上限防自引用环（正常宿主链远不到 8 层；不加会在他处误配父子时死循环）。
        if depth > 8 {
            return None;
        }
        let kids = match host.lock() {
            Ok(w) => w.child_widget_entries(),
            Err(_) => return None,
        };
        for (cid, child) in kids {
            if cid == widget_id {
                return Some(child);
            }
            if let Some(hit) = Self::search_host_inner_by_numeric_id(&child, widget_id, depth + 1) {
                return Some(hit);
            }
        }
        None
    }

    /// 页内子件的**命令寻址遍历序**：主栏当前页 → 副栏当前页 → 其余各页。
    /// 同模板多页实例化（`TabTemplate` + 动态页）使不同页的子件共享同一 `template_id`
    /// 与同一 DSL `id`，寻址应先命中**可见页**而非页序首位的隐藏页。
    fn page_search_order(&self) -> Vec<(TabPane, usize)> {
        let mut order: Vec<(TabPane, usize)> = [TabPane::Main, TabPane::Split]
            .iter()
            .map(|p| (*p, self.pane_index(*p)))
            .collect();
        for pane in [TabPane::Main, TabPane::Split] {
            let (len, cur) = {
                let pages = self.pane_pages(pane).borrow();
                (pages.len(), self.pane_index(pane))
            };
            for i in 0..len {
                if i != cur {
                    order.push((pane, i));
                }
            }
        }
        order
    }

    ///  按 DSL `id:` 取页内子件指针（供 `WidgetRegistry::with_widget_by_id` 穿透）。
    /// 同模板多页共享同一 id，故按 `page_search_order`` 遍历（当前页优先）；
    /// 缓存未建时先触发全页构建。命中后类型筛选由调用方（泛型下转）完成。
    pub fn find_widget_by_dsl_id(&self, dsl_id: &str) -> Option<WidgetPtr> {
        if dsl_id.is_empty() {
            return None;
        }
        self.ensure_all_pages_widgets();
        for (pane, page_idx) in self.page_search_order() {
            if let Some(w) = self.search_page_dsl(pane, page_idx, dsl_id) {
                return Some(w);
            }
        }
        None
    }

    ///  某栏某页内按 DSL `id:` 取叶子子件（cached 与 content 两条持有路径都查）。
    /// 两条路径都比对**建件时旁挂的 id 明细**（[`CachedWidget::dsl_id`] / [`TabPage::content_dsl_ids`]），
    /// 不再依赖组件是否覆写 [`Widget::dsl_id`]——任何 tag 写了 `id:` 即可命中。
    ///
    /// 扁平查失败后沿宿主 `inner_dsl_entries`（框架内「宿主自持子件」的唯一统一出口，
    /// 自身逐层递归）再查一遍：TabPage 内联 `ScrollView` 的孙子件只写 `id:`、不进页持件表
    /// （advice §66 建议 1）。
    fn search_page_dsl(&self, pane: TabPane, page_idx: usize, dsl_id: &str) -> Option<WidgetPtr> {
        self.search_page_dsl_flat(pane, page_idx, dsl_id)
            .or_else(|| self.search_page_dsl_inner(pane, page_idx, dsl_id))
    }

    /// 页内扁平按 DSL `id:` 查（页持件表两条持有路径）。
    fn search_page_dsl_flat(&self, pane: TabPane, page_idx: usize, dsl_id: &str) -> Option<WidgetPtr> {
        let pages = self.pane_pages(pane).borrow();
        let page = pages.get(page_idx)?;
        for c in &page.cached_widgets {
            if c.dsl_id == dsl_id {
                return Some(c.widget.clone());
            }
        }
        for (i, dsl) in page.content_dsl_ids.iter().enumerate() {
            if dsl == dsl_id
                && let Some(w) = page.content_widgets.get(i) {
                    return Some(w.clone());
                }
        }
        None
    }

    /// 页内沿宿主内层件按 DSL `id:` 查（覆盖内联 ScrollView / Splitter 等自持子件）。
    fn search_page_dsl_inner(&self, pane: TabPane, page_idx: usize, dsl_id: &str) -> Option<WidgetPtr> {
        let roots: Vec<WidgetPtr> = {
            let pages = self.pane_pages(pane).borrow();
            let page = pages.get(page_idx)?;
            page.cached_widget_map
                .values()
                .cloned()
                .chain(page.content_widgets.iter().cloned())
                .collect()
        };
        for root in roots {
            let entries = match root.lock() {
                Ok(w) => w.inner_dsl_entries(),
                Err(_) => continue,
            };
            for (name, w) in entries {
                if name == dsl_id {
                    return Some(w);
                }
            }
        }
        None
    }

    ///  按子件 u64 id 穿透设属性（绑定重放 `set_widget_attr` 兜底穿透用，与
    /// ScrollView/Dialog 的 `set_inner_widget_attr` 同款）；多页同 id 经当前页优先命中可见页。
    pub fn set_inner_widget_attr(&mut self, id: u64, attr: &str, value: &str) -> bool {
        if let Some(w) = self.find_widget_by_id(id)
            && let Ok(mut widget) = w.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **widget, attr, value);
                return true;
            }
        false
    }

    ///  页内是否有 Code 正在原生拖动扩展选区**或拖拽滚动条滑块**。按下时 registry 据此
    /// 把本 Tab 登记为拖拽目标（后续移动经快速路径转发），抬起时据此清除目标。
    pub fn is_inner_code_dragging(&self) -> bool {
        self.find_interactive_widgets().iter().any(|wp| {
            wp.lock().ok()
                .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::code::Code>()
                    .map(|c| c.is_dragging || c.is_scrollbar_dragging))
                .unwrap_or(false)
        })
    }

    ///  滚轮命中页内 Code——滚其自身纵向滚动（比整页 `scroll_offset` 更局部）；
    /// 返回是否已消费（未命中 Code 时返回 false，调用方回退整页滚动）。按点所属栏取页与滚动折算。
    pub fn handle_content_wheel(&mut self, x: f32, y: f32, delta: f32) -> bool {
        let Some(pane) = self.pane_at_content(x, y) else {
            return false;
        };
        let adjusted_y = y + self.pane_scroll(pane);
        let mut consumed = false;
        for (_cid, w) in self.pane_page_entries(pane) {
            if let Ok(mut widget) = w.lock()
                && let Some(code) = widget.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    let (wx, wy) = code.get_position();
                    let (ww, wh) = code.get_size();
                    if x >= wx && x <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh {
                        // 滑块正被拖拽时吞弃合成滚轮增量（门控同 Tree/TextArea），防 2 倍速
                        if !code.is_scrollbar_dragging {
                            code.scroll_by(delta);
                        }
                        consumed = true;
                    }
                }
        }
        consumed
    }

    /// 当前选中页内是否仍有逐帧动画在跑（供 registry 的 `has_animation_widgets`
    /// 判定是否保持 LoadingTick 节拍）。
    ///
    /// 与 `tick_animations()` 严格对应：只认页内 ScrollView 的动画状态。
    /// 页内 ScrollView 不在主注册表（由本 Tab 持有），若此处不下钻，registry 的
    /// `has_animation_widgets()` 只扫顶层 ⇒ app 直接跳过 LoadingTick ⇒
    /// 下面 `tick_animations()` 即使写了也永远不会被调用（滚轮增量写入动画 target 后
    /// offset 停在 0 的第三层根因）。
    pub fn has_animation(&self) -> bool {
        for pane in [TabPane::Main, TabPane::Split] {
            for (_cid, w) in self.pane_page_entries(pane) {
                if let Ok(w) = w.lock()
                    && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                        && scroll.has_animation() {
                            return true;
                        }
            }
        }
        false
    }

    /// 逐帧推进**当前选中页**内 ScrollView 的滚动渐进/惯性动画。
    ///
    /// 页内 ScrollView 不在主注册表（由本 Tab 持有），registry 的 `tick_loading_widgets`
    /// 只扫顶层 sv ⇒ 滚轮/触摸把增量并入动画 target 后无人推进，offset 永远停在 0
    /// （统计页「拖滚动条有效但滚轮无效」的第二层根因：拖动走即时落位、不依赖动画）。
    /// 返回 true 表示本帧确有偏移推进，需重绘宿主 Tab。
    pub fn tick_animations(&self) -> bool {
        let mut advanced = false;
        for pane in [TabPane::Main, TabPane::Split] {
            for (_cid, w) in self.pane_page_entries(pane) {
                if let Ok(mut w) = w.lock()
                    && let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                        && scroll.advance_scroll_anim() {
                            advanced = true;
                        }
            }
        }
        advanced
    }

    /// 确保所有页面的缓存 widget 都已创建
    /// 暴露所有页面（主栏 + 分屏副栏）内的子组件（缓存与直接创建的），供跨重建滚动偏移递归下钻收集/恢复。
    /// 若缓存尚未创建，先触发全页构建。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.ensure_all_pages_widgets();
        let mut out = Vec::new();
        for pane in [TabPane::Main, TabPane::Split] {
            let pages = self.pane_pages(pane).borrow();
            for page in pages.iter() {
                for c in &page.cached_widgets {
                    out.push((c.template_id, c.widget.clone()));
                }
                for (i, id) in page.content_widget_ids.iter().enumerate() {
                    if let Some(w) = page.content_widgets.get(i) {
                        out.push((*id, w.clone()));
                    }
                }
            }
        }
        out
    }
    
    ///  逐页构建**两栏**所有页的内容子件（副栏未分屏时页集为空，自然跳过）。
    fn ensure_all_pages_widgets(&self) {
        for pane in [TabPane::Main, TabPane::Split] {
            let page_count = self.pane_pages(pane).borrow().len();
            for page_idx in 0..page_count {
                let needs_create = {
                    let pages = self.pane_pages(pane).borrow();
                    match pages.get(page_idx) {
                        Some(p) => p.cached_widgets.is_empty() && p.content_widgets.is_empty(),
                        None => false,
                    }
                };
                if !needs_create {
                    continue;
                }
                let template = {
                    let pages = self.pane_pages(pane).borrow();
                    pages.get(page_idx).and_then(|p| self.resolve_page_template(p))
                };
                if let Some(template) = template {
                    self.build_page_widgets(pane, page_idx, &template);
                }
            }
        }
    }

    /// 从 cached_widgets 和 content_widgets 中查找所有可交互 widget（用于事件处理）
    /// 覆盖两栏（主栏 + 分屏副栏）当前选中页：内层组件的焦点/光标/悬停清理等与栏位无关，
    /// 一次返回全部即可使副栏内容的按键/IME/光标转发与主栏同路。
    fn find_interactive_widgets(&self) -> Vec<WidgetPtr> {
        let mut result = self.pane_interactive(TabPane::Main);
        result.extend(self.pane_interactive(TabPane::Split));
        result
    }

    ///  某栏位当前选中页的可交互 widget（容器模板走 cached_widgets，非容器走 content_widgets）。
    fn pane_interactive(&self, pane: TabPane) -> Vec<WidgetPtr> {
        let pages = self.pane_pages(pane).borrow();
        let index = self.pane_index(pane);
        if index >= pages.len() {
            return Vec::new();
        }
        let page = &pages[index];

        // From cached_widgets (container templates)
        let mut result: Vec<WidgetPtr> = page.cached_widgets.iter()
            .filter(|c| self.pane_entry_interactive(&c.tag, &c.widget))
            .map(|c| c.widget.clone())
            .collect();

        // From content_widgets (non-container templates) - include all, callers filter by type
        result.extend(page.content_widgets.iter().cloned());

        result
    }

    ///  同 [`pane_interactive`](Self::pane_interactive)，但**同时交出事件源 id**
    /// （cached 走 `template_id`、content 走 `content_widget_ids`，无 id 者给 0 = 不造事件）。
    /// 页内 Splitter 的 `@input`/`@change` 必须以子件 component.id 为源，registry 才能命中
    /// DSL 在该子件上声明的回调（与顶层 Splitter 臂同口径）。
    fn pane_interactive_entries(&self, pane: TabPane) -> Vec<(u64, WidgetPtr)> {
        let pages = self.pane_pages(pane).borrow();
        let index = self.pane_index(pane);
        let Some(page) = pages.get(index) else {
            return Vec::new();
        };
        let mut result: Vec<(u64, WidgetPtr)> = page.cached_widgets.iter()
            .filter(|c| self.pane_entry_interactive(&c.tag, &c.widget))
            .map(|c| (c.template_id, c.widget.clone()))
            .collect();
        for (i, w) in page.content_widgets.iter().enumerate() {
            let id = page.content_widget_ids.get(i).copied().unwrap_or(0);
            result.push((id, w.clone()));
        }
        result
    }

    ///  跨两栏选中页的可交互子件 `(id, 指针)`（镜像 [`find_interactive_widgets`](Self::find_interactive_widgets)）。
    fn find_interactive_entries(&self) -> Vec<(u64, WidgetPtr)> {
        let mut result = self.pane_interactive_entries(TabPane::Main);
        result.extend(self.pane_interactive_entries(TabPane::Split));
        result
    }

    /// 页内自持子件的 ScrollView 指针（advice #40）。
    /// `ScrollView` 不在 `is_interactive_tag` 白名单（避免其大盒先于兄弟按钮抢命中），
    /// 但其内部经 Repeater 展开的 Input/CheckBox/Button 由 ScrollView 自持并自绘，
    /// 必须经本入口把按下/字符/按键/焦点下钻到它。
    fn page_scrollviews(&self) -> Vec<WidgetPtr> {
        let mut out = Vec::new();
        for pane in [TabPane::Main, TabPane::Split] {
            for (_, wp) in self.pane_page_entries(pane) {
                if wp.lock().map(|w| w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>().is_some()).unwrap_or(false) {
                    out.push(wp);
                }
            }
        }
        out
    }

    ///  取出并清空页内子件冒泡的语义事件（供 registry 在 Tab 的按下/抬起/移动/拖拽
    /// 各派发点 `events.extend(tab.take_pending_events())` 回收，与 ScrollView 同款）。
    pub fn take_pending_events(&mut self) -> Vec<crate::event::event::Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// 取出并清空页内 Select 冒泡的 Overlay 注册/注销请求（advice #44）。
    pub fn take_pending_overlay(&mut self) -> Vec<crate::component::widget::scrollview::InnerSelectOverlayReq> {
        std::mem::take(&mut self.pending_overlay)
    }

    ///  某栏位当前选中页的**全部**叶子子件 `(template_id, 指针)`（交互+非交互），
    /// 供拖拽下钻命中与副栏命中分发使用。
    fn pane_page_entries(&self, pane: TabPane) -> Vec<(u64, WidgetPtr)> {
        let pages = self.pane_pages(pane).borrow();
        let index = self.pane_index(pane);
        let Some(page) = pages.get(index) else {
            return Vec::new();
        };
        let mut entries: Vec<(u64, WidgetPtr)> = Vec::new();
        for c in &page.cached_widgets {
            entries.push((c.template_id, c.widget.clone()));
        }
        for (i, w) in page.content_widgets.iter().enumerate() {
            if let Some(&id) = page.content_widget_ids.get(i) {
                entries.push((id, w.clone()));
            }
        }
        entries
    }

    fn is_interactive_tag(&self, tag: &str) -> bool {
        matches!(tag,
            "Splitter" | "Slider" | "Calendar" | "Collapse" |
            "List" | "Tree" | "Table" | "CheckBox" | "Switch" |
            "RadioGroup" | "Input" | "TextArea" | "RichEditor" | "Select" | "Button" |
            // Code 进页（编辑区容器化）后需入围交互集合，否则不在白名单内
            // 的容器模板叶子件既收不到按下/字符/按键转发，也进不了拖选快速路。
            "Code"
        )
    }

    ///  交互集合入围判定：标签白名单（内置组件）之外的组件一律改看**能力位**。
    ///
    /// 应用侧经 B 通道注册的自定义组件不在 `is_interactive_tag` 名单内（该名单只列内置 tag），
    /// 于是它在自己页内既进不了命中集合、也收不到转发的事件。改为「tag 白名单 或 自述可交互」，
    /// 与 ScrollView 的内容集合口径（`widget_is_interactive() || is_interactive_tag()`）对齐：
    /// 自定义组件只需覆写 `is_interactive() = true` 即自动入围，无需往本名单里登记 tag。
    /// 内置组件早已在名单内，能力位读取属冗余判定，行为不变（零回归）。
    fn pane_entry_interactive(&self, tag: &str, widget: &WidgetPtr) -> bool {
        self.is_interactive_tag(tag)
            || widget.lock().map(|w| w.is_interactive()).unwrap_or(false)
    }

    /// 右键菜单命中：收集当前页内容区 bounds 包含点击点（屏幕坐标）的组件 template_id
    /// （含 Label 等非交互组件），供 registry 派发 ContextMenu 事件。按点所属栏位取页与滚动偏移。
    pub fn collect_context_menu_targets(&self, mx: f32, my: f32) -> Vec<u64> {
        let Some(pane) = self.pane_at_content(mx, my) else {
            return Vec::new();
        };
        let adjusted_y = my + self.pane_scroll(pane);
        let pages = self.pane_pages(pane).borrow();
        let Some(page) = pages.get(self.pane_index(pane)) else {
            return Vec::new();
        };
        page.cached_widgets.iter()
            .filter(|c| mx >= c.x && mx <= c.x + c.width && adjusted_y >= c.y && adjusted_y <= c.y + c.height)
            .map(|c| c.template_id)
            .collect()
    }

    /// 处理内容区域的鼠标点击
    /// 返回 Some(handler_name) 表示点击了带 @click 的组件，None 表示未命中
    pub fn handle_content_click(&mut self, mx: f32, my: f32) -> Option<String> {
        // 按点所属栏位取内容矩形/滚动偏移，使分屏副栏内容与主栏走同一条交互链路。
        let pane = self.pane_at_content(mx, my)?;
        self.ensure_pane_widgets(pane);

        {
            let pages = self.pane_pages(pane).borrow();
            if self.pane_index(pane) >= pages.len() {
                return None;
            }
        }

        let adjusted_y = my + self.pane_scroll(pane);

        // advice #40：页内 ScrollView 自持 Repeater 展开的输入行（KV 参数/请求头/环境变量），
        // ScrollView 刻意不在交互白名单（避免其大盒抢兄弟按钮命中），故在常规循环前独立下钻
        // 其完整按下/聚焦/滚动条链路；缺了本段时表格内输入框既不聚焦也收不到字符。
        for sv_ptr in self.page_scrollviews() {
            if let Ok(mut sv) = sv_ptr.lock()
                && let Some(scroll) = sv.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    let mut noop = TabNoopRender;
                    let handler = scroll.handle_content_click(
                        mx, adjusted_y, &std::collections::HashSet::new(), &mut noop);
                    self.pending_events.extend(scroll.take_pending_events());
                    if handler.is_some() {
                        return handler;
                    }
                }
        }

        // 统一使用该栏选中页的可交互 widget `(事件源 id, 指针)`（含 content_widgets 和 cached_widgets）
        let interactive = self.pane_interactive_entries(pane);
        for (cid, widget_ptr) in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::clickable::Clickable;
                        let hit_bar = splitter.handle_mouse_click(mx, adjusted_y);
                        // ③：页内条上的折叠按钮→即时 `@change`（源 id = 该子件 id，与抬起定值同口径）
                        if let Some(frac) = splitter.take_collapse_change()
                            && *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Change, *cid)
                                    .with_value(frac));
                            }
                        // 回收条上折叠按钮等按下时自立的 @change（与抬起/移动路径同款）
                        let bubbled = splitter.take_pending_events();
                        if !bubbled.is_empty() {
                            self.pending_events.extend(bubbled);
                        }
                        if hit_bar {
                            return Some(String::new()); // Splitter 点击无 handler
                        }
                    }
                    if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                        let picked = calendar.handle_click(mx, adjusted_y);
                        // 点头部 × 清除：清除不算选中（handle_click 返回 None），另走 pending 通道取空值
                        let cleared = calendar.take_pending_change();
                        if picked.is_some() || cleared.is_some() {
                            // 选中/清除均以页内子件 id 冒泡 @change（与 registry 顶层 Calendar 臂同语义）。
                            // 此前本臂只吞下点击不派发任何事件，页内 Calendar 的 @change 一直是断的。
                            if *cid != 0 {
                                let val = match picked {
                                    Some((cy, cm, cd)) => Some(format!("{}-{}-{}", cy, cm, cd)),
                                    None => cleared,
                                };
                                if let Some(v) = val {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Change, *cid)
                                        .with_value(v));
                                }
                            }
                            return Some(String::new());
                        }
                    }
                    if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>()
                        && collapse.handle_click(mx, adjusted_y).is_some() {
                            return Some(String::new());
                        }
                    if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                        // 与顶层 CheckBox 臂同语义：禁用项不切换；切换成功则按子件 id 冒泡 @change
                        //（值=新勾选态）。此前只 toggle 不发事件，嵌在滚动容器里、走本转发的页内
                        // 复选框 @change 断链（顶层未滚动时走宿主作用域由通用链代发，故看似只在嵌套时丢）。
                        if !checkbox.is_disabled {
                            let old = checkbox.checked;
                            checkbox.toggle();
                            if *cid != 0 && old != checkbox.checked {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Change, *cid).with_value(checkbox.checked));
                            }
                        }
                        return Some(String::new());
                    }
                    if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                        use crate::operation::clickable::Clickable;
                        radio.handle_mouse_click(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::clickable::Clickable;
                        if slider.handle_mouse_click(mx, adjusted_y) {
                            return Some(String::new());
                        }
                    }
                    if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                        // 与顶层 Switch 臂同语义：切换后按子件 id 冒泡 @change（值=新开关态）。
                        let old = switch.checked;
                        switch.toggle();
                        if *cid != 0 && old != switch.checked {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Change, *cid).with_value(switch.checked));
                        }
                        return Some(String::new());
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        list.handle_mouse_pressed(mx, adjusted_y);
                        return Some(String::new());
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        // 与 WidgetRegistry 顶层 Tree 臂 / Splitter::hit_content_child 同口径：
                        // 按下返回的行 key 必须冒泡为带 item_data 的 Click，否则宿主容器（如
                        // Splitter → Tab 里的设计器「事件 / 回调」树）只高亮选中行、@click 静默失效。
                        if let Some(click_info) = tree.handle_mouse_pressed(mx, adjusted_y) {
                            let data_str = click_info.key.clone();
                            let cloned_any = tree.get_selected_cloned_any();
                            let mut event = crate::event::event::Event::new(
                                crate::event::event::EventType::Click, *cid)
                                .with_item(click_info.row_index, data_str.clone());
                            if let Some(any) = cloned_any {
                                event = event.with_item_any(any);
                            }
                            self.pending_events.push(event);
                            if let Some(ref handler) = click_info.child_handler {
                                let cloned_any2 = tree.get_selected_cloned_any();
                                let mut child_event = crate::event::event::Event::new(
                                    crate::event::event::EventType::Click, *cid)
                                    .with_item(click_info.row_index, data_str)
                                    .with_value(handler.clone())
                                    .with_child_handler(handler.clone());
                                if let Some(any) = cloned_any2 {
                                    child_event = child_event.with_item_any(any);
                                }
                                self.pending_events.push(child_event);
                            }
                        }
                        return Some(String::new());
                    }
                    // 页内 Select 按下（advice #44）：此前本臂缺失，Tab 页内下拉（如请求方法选择）
                    // 落到通用 on_mouse_press 兜底返回 false，既不展开也不注册 Overlay。
                    // 与 widget_trait.rs 顶层 Select 臂同口径：展开/收起冒泡 Overlay 请求，
                    // 选中项变化按子件 id 冒泡 @change。
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        use crate::operation::clickable::Clickable;
                        let was_expanded = select.is_expanded;
                        let old_index = select.selected_index;
                        select.handle_mouse_click(mx, adjusted_y);
                        if *cid != 0 {
                            let vp_w = if self.viewport_width > 0.0 { self.viewport_width } else { self.x + self.width };
                            let vp_h = if self.viewport_height > 0.0 { self.viewport_height } else { self.y + self.height };
                            if was_expanded && !select.is_expanded {
                                self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(*cid));
                                if select.selected_index != old_index {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Change, *cid)
                                        .with_value(select.get_selected_value().unwrap_or("")));
                                }
                            } else if !was_expanded && select.is_expanded {
                                self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Register(
                                    select.create_overlay_entry(*cid, vp_w, vp_h)));
                            }
                            if let Some(cv) = select.take_pending_change() {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Change, *cid).with_value(cv));
                                if select.is_expanded {
                                    self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Register(
                                        select.create_overlay_entry(*cid, vp_w, vp_h)));
                                }
                            }
                        }
                        return Some(String::new());
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        btn.is_pressed = true;
                        let handler = self.find_click_handler_for_button(btn);
                        return Some(handler.unwrap_or_default());
                    }
                    // 页内 Input 按下——与顶层/ScrollView 同语义：聚焦、定位光标并起选区拖动。
                    // advice #40：此前本臂缺失，Splitter→Tab→ScrollView 里的参数/表头输入框
                    // 既抓不到焦点也收不到字符，表现为「参数不能编辑」。
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                        && !input.is_disabled {
                            if let Some(dir) = input.step_button_dir(mx, adjusted_y) {
                                let before = input.text.clone();
                                input.apply_step(dir);
                                if input.text != before {
                                    let v = input.text.clone();
                                    if *cid != 0 {
                                        self.pending_events.push(crate::event::event::Event::new(
                                            crate::event::event::EventType::Input, *cid)
                                            .with_value(v.clone()));
                                        self.pending_events.push(crate::event::event::Event::new(
                                            crate::event::event::EventType::Change, *cid)
                                            .with_value(v));
                                    }
                                }
                                return Some(String::new());
                            } else if input.is_clear_button_clicked(mx, adjusted_y) {
                                input.clear_text();
                                if *cid != 0 {
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Clear, *cid));
                                    self.pending_events.push(crate::event::event::Event::new(
                                        crate::event::event::EventType::Input, *cid)
                                        .with_value(input.text.clone()));
                                }
                                return Some(String::new());
                            } else if input.is_password_toggle_clicked(mx, adjusted_y) {
                                input.toggle_password_visible();
                                return Some(String::new());
                            } else {
                                input.set_focused(true);
                                input.set_cursor_from_click_cached(mx);
                                input.start_drag_selection_cached();
                                input.clear_selection();
                                let ptr = widget_ptr.clone();
                                drop(w);
                                self.clear_focused_editors_except(&ptr);
                                return Some(String::new());
                            }
                        }
                    // 页内 TextArea 按下：聚焦并起拖选（同顶层/ScrollView 臂）
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        textarea.set_focused(true);
                        let ptr = widget_ptr.clone();
                        drop(w);
                        self.clear_focused_editors_except(&ptr);
                        return Some(String::new());
                    }
                    // 页内 Code 按下——聚焦 + 缓存几何落光标并起原生拖动扩展选区
                    //（与 registry 顶层 Code 臂同语义；Tab 桥无 render 上下文，走无 render 缓存版）。
                    // 滚动条滑块优先：命中则起拖滑块（后续移动经 handle_content_mouse_move 拖拽臂续传）。
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        if code.scrollbar_thumb_hit(mx, adjusted_y) {
                            code.begin_scrollbar_drag(adjusted_y);
                        } else if let Some(line1) = code.toggle_breakpoint_at_cached(mx, adjusted_y) {
                            // 行号槽点击：切换断点并冒泡 @breakpoint（不移动光标、不起拖选）。
                            if *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::BreakpointToggle, *cid)
                                    .with_value(line1.to_string()));
                            }
                        } else {
                            code.start_drag_selection_cached(mx, adjusted_y);
                            // 点击定位后回报光标落点冒泡 @cursorchange（与 registry 顶层 Code 按下臂同语义）。
                            if *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::CursorChange, *cid)
                                    .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                            }
                        }
                        return Some(String::new());
                    }
                    // 通用按下兜底臂：页内的 B 通道自定义组件不匹配上面任何内置分支，
                    // 它在 `.ui` 里写的 `@click` 原先收不到派发（与 registry 基座/ScrollView 内容区同缺口）。
                    // 组件自述已消费（返回 true）→ 以其子件 id 冒泡 Click（按下即派发，与 Button 同语义），
                    // 返回值给空串即可——事件已由 pending_events 承载，registry 随后统一回收。
                    if w.on_mouse_press(mx, adjusted_y) {
                        if *cid != 0 {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Click, *cid));
                        }
                        return Some(String::new());
                    }
                    // 声明 `@click` 的非内置可点击页内子件（HLayout/Label/Image 等）：
                    // 与顶层通用链、ScrollView 内容区同口径，按 child id 冒泡 Click。
                    if *cid != 0
                        && let Some(h) = self.find_click_handler_for_cid(*cid) {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Click, *cid).with_value(h));
                            return Some(String::new());
                        }
                }
            }
        }
        None
    }

    /// 在 cached_widgets 中查找 Button 的 @click handler（不加锁，使用缓存位置匹配）
    /// 处理内容区域双击：转发给命中的可编辑 Table（进入编辑/提交上一编辑）
    pub fn handle_content_dbclick(&mut self, mx: f32, my: f32) -> bool {
        let Some(pane) = self.pane_at_content(mx, my) else {
            return false;
        };
        self.ensure_pane_widgets(pane);
        {
            let pages = self.pane_pages(pane).borrow();
            if self.pane_index(pane) >= pages.len() {
                return false;
            }
        }
        let adjusted_y = my + self.pane_scroll(pane);
        let interactive = self.pane_interactive_entries(pane);
        for (cid, widget_ptr) in &interactive {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && mx >= table.x && mx <= table.x + table.width && adjusted_y >= table.y && adjusted_y <= table.y + table.height {
                        table.handle_mouse_dbclick(mx, adjusted_y);
                        return true;
                    }
                // 页内 Code 双击选词（legacy 命中链；宿主作用域另由通用链处理）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && mx >= code.x && mx <= code.x + code.width && adjusted_y >= code.y && adjusted_y <= code.y + code.height
                    && let Some(sel) = code.select_word_at_cached(mx, adjusted_y) {
                        if *cid != 0 {
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::CursorChange, *cid)
                                .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                            self.pending_events.push(crate::event::event::Event::new(
                                crate::event::event::EventType::Select, *cid)
                                .with_value(sel));
                        }
                        return true;
                    }
            }
        }
        false
    }

    /// 取出各页内部 Table 最近一次提交编辑的记录 (table_component_id, row, field, value)，
    /// 供事件派发器以对应 Table 的 component.id 发出 @change。
    pub fn take_inner_table_commits(&mut self) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        for pane in [TabPane::Main, TabPane::Split] {
        let mut pages = self.pane_pages(pane).borrow_mut();
        for page in pages.iter_mut() {
            for c in &mut page.cached_widgets {
                if let Ok(mut w) = c.widget.lock()
                    && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                        && let Some((row, field, value)) = table.take_last_committed() {
                            out.push((c.template_id, row, field, value));
                        }
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if let Some(w) = page.content_widgets.get(i)
                    && let Ok(mut ww) = w.lock()
                        && let Some(table) = ww.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                            && let Some((row, field, value)) = table.take_last_committed() {
                                out.push((*id, row, field, value));
                            }
            }
        }
        }
        out
    }

    /// 失焦提交：对各页（主栏 + 分屏副栏）内部处于编辑态的 Table 调用 commit_edit 并收集变更记录。
    /// 点击落在表格外部时由顶层派发器调用，确保编辑单元格被提交并发出 @change。
    pub fn commit_inner_table_edits(&mut self, _mx: f32, _my: f32) -> Vec<(u64, usize, String, String)> {
        let mut out = Vec::new();
        for pane in [TabPane::Main, TabPane::Split] {
        let mut pages = self.pane_pages(pane).borrow_mut();
        for page in pages.iter_mut() {
            for c in &mut page.cached_widgets {
                if let Ok(mut w) = c.widget.lock()
                    && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                        && table.is_editing() {
                            table.commit_edit();
                            if let Some((row, field, value)) = table.take_last_committed() {
                                out.push((c.template_id, row, field, value));
                            }
                        }
            }
            for (i, id) in page.content_widget_ids.iter().enumerate() {
                if let Some(w) = page.content_widgets.get(i)
                    && let Ok(mut ww) = w.lock()
                        && let Some(table) = ww.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                            && table.is_editing() {
                                table.commit_edit();
                                if let Some((row, field, value)) = table.take_last_committed() {
                                    out.push((*id, row, field, value));
                                }
                            }
            }
        }
        }
        out
    }

    /// 在主/副两栏当前选中页的 `cached_widgets` 中按 template_id 取 `@click` handler
    /// （供页内非内置可点击件 HLayout/Label/Image 的通用兜底派发）。
    fn find_click_handler_for_cid(&self, cid: u64) -> Option<String> {
        for pane in [TabPane::Main, TabPane::Split] {
            let pages = self.pane_pages(pane).borrow();
            let Some(page) = pages.get(self.pane_index(pane)) else {
                continue;
            };
            if let Some(cw) = page.cached_widgets.iter().find(|cw| cw.template_id == cid)
                && let Some(h) = cw.click_handler.clone() {
                    return Some(h);
                }
        }
        None
    }

    ///  在主/副两栏当前选中页的 `cached_widgets` 中按几何匹配 Button，取其 `@click` handler。
    fn find_click_handler_for_button(&self, btn: &crate::component::widget::button::Button) -> Option<String> {
        let (bx, by) = btn.get_position();
        let (bw, bh) = btn.get_size();
        for pane in [TabPane::Main, TabPane::Split] {
            let pages = self.pane_pages(pane).borrow();
            let Some(page) = pages.get(self.pane_index(pane)) else {
                continue;
            };
            for cw in &page.cached_widgets {
                if cw.tag != "Button" {
                    continue;
                }
                // 使用缓存的位置匹配，避免加锁死锁
                if (cw.x - bx).abs() < 1.0 && (cw.y - by).abs() < 1.0 && (cw.width - bw).abs() < 1.0 && (cw.height - bh).abs() < 1.0 {
                    return cw.click_handler.clone();
                }
            }
        }
        None
    }

    /// 将两栏页内 Splitter 的悬停态归零。指针不在其矩形内时它收不到任何移动事件，
    /// 陈旧的 `hovered_bar` 会让条停在提亮态、并让 `cursor_shape` 下钻读出过期形状。返回是否有变化。
    fn clear_page_splitter_hover(&mut self) -> bool {
        let mut changed = false;
        for pane in [TabPane::Main, TabPane::Split] {
            for (_cid, w) in self.pane_interactive_entries(pane) {
                if let Ok(mut widget) = w.lock()
                    && let Some(splitter) =
                        widget.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    {
                        changed |= splitter.clear_bar_hover();
                    }
            }
        }
        changed
    }

    /// 处理内容区域的鼠标移动，返回是否有状态变化需要重绘
    /// 两栏选中页的子件一并探测，各自按**本栏**滚动偏移折算 y（否则副栏内容的
    /// 拖拽跟随/悬停态会因坐标错位而失效）。
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let in_pane = self.pane_at_content(mx, my).is_some();
        let mut changed = false;

        // (事件源 id, 子件指针, 该子件所属栏位的 y 折算量)
        let mut targets: Vec<(u64, WidgetPtr, f32)> = Vec::new();
        for pane in [TabPane::Main, TabPane::Split] {
            let offset = self.pane_scroll(pane);
            for (cid, w) in self.pane_interactive_entries(pane) {
                targets.push((cid, w, offset));
            }
        }

        // 1. 先检查是否有正在拖拽的组件（Splitter/Slider），拖拽时不做 bounds 检查
        for (cid, widget_ptr, offset) in &targets {
            let adjusted_y = my + offset;
            if let Ok(mut w) = widget_ptr.lock() {
                // Splitter 拖拽中：直接转发鼠标移动，不做 bounds 检查
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if (old_ratio - splitter.split_ratio).abs() > 0.001 {
                            changed = true;
                            // 拖动实时 @input（与顶层 Splitter 拖拽臂同语义，源 id 用子件 id）
                            if *cid != 0 {
                                self.pending_events.push(crate::event::event::Event::new(
                                    crate::event::event::EventType::Input, *cid)
                                    .with_value(splitter.split_ratio));
                            }
                        }
                        // 嵌套层 / 面板内子件冒泡的事件一并上抛
                        let bubbled = splitter.take_pending_events();
                        if !bubbled.is_empty() {
                            self.pending_events.extend(bubbled);
                        }
                        continue;
                    }
                // Slider 拖拽中：直接转发鼠标移动
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_dragging {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered || slider.is_dragging {
                            changed = true;
                        }
                        continue;
                    }
                // Code 拖选中——拖动扩展选区 / 滚动条滑块拖拽（无 render，缓存几何反算），拖拽态不做 bounds 检查
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.is_scrollbar_dragging {
                        code.scroll_from_drag(adjusted_y);
                        changed = true;
                        continue;
                    }
                    if code.is_dragging {
                        if code.update_drag_selection_cached(mx, adjusted_y) {
                            changed = true;
                        }
                        continue;
                    }
                }
            }
        }
        if changed {
            // 本帧已产生拖拽实时事件，需让调用方取走（返回 true 标脏并后接 take_pending_events）
            return true;
        }

        // 2. 非拖拽状态：点需落在某一栏内容区内（标签条 / 分隔条上不处理内容 hover）
        if !in_pane {
            // 指针出内容区（标签条 / 分屏分隔条 / Tab 外）时，页内条的悬停需归零
            return self.clear_page_splitter_hover();
        }

        // 3. 正常处理 hover
        for (_cid, widget_ptr, offset) in &targets {
            let adjusted_y = my + offset;
            if let Ok(mut w) = widget_ptr.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let in_bounds = mx >= wx && mx <= wx + ww && adjusted_y >= wy && adjusted_y <= wy + wh;
                if in_bounds {
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = splitter.is_hovered;
                        splitter.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != splitter.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                        let old_hovered = calendar.hovered_cell;
                        calendar.handle_mouse_move(mx, adjusted_y);
                        if old_hovered != calendar.hovered_cell {
                            changed = true;
                        }
                    }
                    if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                        let old_hovered = collapse.hovered_header;
                        collapse.handle_mouse_move(mx, adjusted_y);
                        if old_hovered != collapse.hovered_header {
                            changed = true;
                        }
                    }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = slider.is_hovered;
                        slider.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != slider.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = true;
                        btn.is_pressed = false; // 鼠标移动时重置按下状态
                        if was_hovered != btn.is_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = list.is_hovered();
                        list.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != list.is_hovered() {
                            changed = true;
                        }
                    }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = tree.is_hovered();
                        tree.handle_mouse_move(mx, adjusted_y);
                        if was_hovered != tree.is_hovered() {
                            changed = true;
                        }
                    }
                    // 通用悬停出口（命中侧）：页内 B 通道自定义组件的 `:hover` 跃变。
                    if w.on_mouse_hover(true) {
                        changed = true;
                    }
                } else {
                    // 鼠标不在该组件上，取消 hover 和 pressed
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                        && splitter.clear_bar_hover() {
                            changed = true;
                        }
                    if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                        let was_hovered = btn.is_hovered;
                        btn.is_hovered = false;
                        btn.is_pressed = false;
                        if was_hovered {
                            changed = true;
                        }
                    }
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>()
                        && list.is_hovered() {
                            list.clear_hover();
                            changed = true;
                        }
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>()
                        && tree.is_hovered() {
                            tree.clear_hover();
                            changed = true;
                        }
                    // 通用悬停出口（离开侧）：复位自定义组件的 `:hover`，否则高亮常驻。
                    if w.on_mouse_hover(false) {
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// 处理鼠标滚轮滚动：按光标所在栏位滚该栏内容（无光标坐标时滚主栏，保持历史行为）。
    pub fn handle_scroll(&mut self, delta: f32) {
        self.handle_pane_scroll(TabPane::Main, delta);
    }

    ///  滚动指定栏位的内容（主/副栏各自持有滚动偏移）。
    pub fn handle_pane_scroll(&mut self, pane: TabPane, delta: f32) {
        let content_h = self.pane_content_rect(pane).3;
        let max_scroll = (self.content_total_height - content_h).max(0.0);
        let next = (self.pane_scroll(pane) + delta).clamp(0.0, max_scroll);
        self.set_pane_scroll(pane, next);
    }

    ///  滚轮：先判定光标落在哪一栏，再滚该栏（不在内容区时不滚）。
    pub fn handle_scroll_at(&mut self, x: f32, y: f32, delta: f32) -> bool {
        let Some(pane) = self.pane_at_content(x, y) else {
            return false;
        };
        let before = self.pane_scroll(pane);
        self.handle_pane_scroll(pane, delta);
        (self.pane_scroll(pane) - before).abs() > 0.001
    }

    /// 获取选中标签页的克隆数据（用于事件回调）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        if self.selected_index < self.pages.borrow().len() {
            Some(Box::new(self.selected_index))
        } else {
            None
        }
    }

    // ========== 模板辅助方法（与 List/Tree 一致） ==========

    // 三个属性读取器统一委托 layout_util：单位换算/权重/match_parent 判定与其它
    // 自绘容器同源。
    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        layout_util::attr_px(component, key)
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        layout_util::is_match_parent(component, key)
    }

    fn get_attr_weight(&self, component: &Component, key: &str) -> Option<f32> {
        layout_util::attr_weight(component, key)
    }

    /// 计算 HLayout 中每个子组件的位置与尺寸，返回 `(x, y, width, height, component)`。
    ///
    /// 主轴（水平）：`padding-*` 收缩可用宽，`space` 只插在相邻可见子件之间，
    /// `justify-content` 分布在没人分的余量上；交叉轴（垂直）：子件比栏位矮时按
    /// `v-align`/`gravity` 五级回落落位（[`layout_util::v_shift`]），
    /// 缺省档 `"top"` ⇒ 未声明时 `y` 恒等于传入的 `item_y`，与改造前逐位一致。
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        // (x, y, width, height, component)
        let mut positions = Vec::new();
        // 与 List/Tree 行模板同口径：`padding-*` 收缩可用宽，`space` 只插在相邻可见子件之间。
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let (padding_left, _padding_top, padding_right, _padding_bottom) = layout_util::padding(layout);
        // hidden 子项不参与水平流（不占位、也不占 gap）。
        let children = layout_util::visible_children(layout);
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;
        let mut fixed_total = 0.0f32;

        for child in &children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                fixed_total += layout_util::size_or(child, "width", 80.0);
            }
        }

        // 间距按「可见子件共 n-1 个 gap」一次预留：逐个子件累加会把弹性子件
        // 两侧的 gap 也当成弹性空间分出去，行内容比容器宽出一截。
        let gap_total = layout_util::gap_total(space, children.len());
        let remaining_width =
            (item_w - padding_left - padding_right - fixed_total - gap_total).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // `justify-content`：与 List/Tree/Table 同口径——剩余宽度没人分时才算余量。
        let main_slack = if match_parent_count > 0 { 0.0 } else { remaining_width };
        let (lead, extra_gap) =
            layout_util::justify(layout, main_slack, children.len(), total_weight > 0.0);

        let mut x_offset = padding_left + lead;
        for (placed, child) in children.iter().enumerate() {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(child, "width", 80.0)
            };
            let h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                layout_util::size_or(child, "height", item_h)
            };

            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的那段余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                x_offset += space + extra_gap;
            }
            let y = item_y + layout_util::v_shift(child, layout, "top", item_h, h);
            positions.push((item_x + x_offset, y, w, h, *child));
            x_offset += w;
        }
        positions
    }

    /// 计算 VLayout 中每个子组件的纵向位置与尺寸，返回 `(x, y, width, height, component)`。
    ///
    /// 与 [`Self::calc_hlayout_child_positions`] 同口径：`padding-*` 收缩内容框（起点从
    /// `padding-top` 起、宽高扣内边距），`space` 只在相邻可见子件之间插入（共 n-1 个 gap），
    /// hidden 子件既不到位置也不占 gap。此前三处 VLayout 分支各自手写一份累加逻辑，
    /// padding 全被忽略、gap 还按含 hidden 的子件数算，容易三处漂移，现统一收在这里。
    fn calc_vlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, f32, &'a Component)> {
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let (padding_left, padding_top, padding_right, padding_bottom) = layout_util::padding(layout);
        let inner_w = (item_w - padding_left - padding_right).max(0.0);
        let inner_h = (item_h - padding_top - padding_bottom).max(0.0);

        // hidden 子项不参与纵向流（不占位、也不占 gap）。
        let children = layout_util::visible_children(layout);
        let mut total_weight = 0.0f32;
        let mut fixed_height = 0.0f32;
        for child in &children {
            if self.is_match_parent(child, "height") {
                // match_parent 高度不参与权重/固定高度累加
            } else if let Some(w) = self.get_attr_weight(child, "weight") {
                total_weight += w;
            } else {
                fixed_height += layout_util::size_or(child, "height", 0.0);
            }
        }

        let gap_total = layout_util::gap_total(space, children.len());
        let weight_available = (inner_h - fixed_height - gap_total).max(0.0);

        // 主轴（垂直）分布：`justify-content` 只在余量没人分时才生效——有 `weight`
        // 子件时 `weight_available` 已被它们吃满（`justify` 内部的互斥开关兜住），有
        // `match_parent` 高度子件时它按既有行为独占整框，再分布等于双重分配。
        let has_weight = total_weight > 0.0;
        let mp_height_present = children.iter().any(|c| self.is_match_parent(c, "height"));
        let main_slack = if mp_height_present { 0.0 } else { weight_available };
        let (lead, extra_gap) = layout_util::justify(layout, main_slack, children.len(), has_weight);

        let mut positions = Vec::new();
        let mut y_offset = padding_top + lead;
        for (placed, child) in children.iter().enumerate() {
            let h = if self.is_match_parent(child, "height") {
                inner_h
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { weight_available * weight / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(child, "height", inner_h)
            };
            let w = if self.is_match_parent(child, "width") {
                inner_w
            } else {
                layout_util::size_or(child, "width", inner_w)
            };

            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的那段余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                y_offset += space + extra_gap;
            }
            // 交叉轴（水平）落位：子件窄于内容框时按五级回落摆位，缺省档 `"left"` ⇒
            // 未声明时恒等于 `item_x + padding_left`（改造前所有子件都贴左），逐位不变。
            let x = item_x + padding_left + layout_util::h_shift(child, layout, "left", inner_w, w);
            positions.push((x, item_y + y_offset, w, h, *child));
            y_offset += h;
        }
        positions
    }

    // ========== 渲染辅助方法 ==========

    /// 渲染标签页内容模板（使用缓存的布局位置，避免每帧重新计算）
    /// 布局缓存按**栏位**的内容矩形重算（分屏拖动分隔条会改变宽/高）。
    fn render_template_content(&self, args: RenderTemplateContentArgs<'_>) {
    let RenderTemplateContentArgs { render, pane, template, content_x, content_y, content_w, content_h } = args;
        let index = self.pane_index(pane);
        // 检查是否可以使用缓存的布局
        let need_recalc = {
            let pages = self.pane_pages(pane).borrow();
            let Some(page) = pages.get(index) else {
                return;
            };
            match &page.cached_layout {
                Some(layout) => {
                    (layout.tab_width - self.width).abs() > 1.0
                        || (layout.content_h - content_h).abs() > 1.0
                        || (layout.content_w - content_w).abs() > 1.0
                }
                None => true,
            }
        };

        if need_recalc {
            // 重新计算布局并缓存
            let positions = self.calc_layout_positions(template, content_x, content_y, content_w, content_h);
            let mut pages = self.pane_pages(pane).borrow_mut();
            if let Some(page) = pages.get_mut(index) {
                page.cached_layout = Some(CachedLayout {
                    tab_width: self.width,
                    content_h,
                    content_w,
                    built_y: self.y,
                    positions,
                });
            }
        }

        // 使用缓存的布局位置渲染
        let pages = self.pane_pages(pane).borrow();
        let Some(page) = pages.get(index) else {
            return;
        };
        if let Some(ref layout) = page.cached_layout {
            // 外层 ScrollView 滚动会改变 self.y：按与构建时的位移量整体平移内容，
            // 使标签页内容随外层滚动条一起移动（宽度/高度未变时不重算布局，仅平移）。
            let dy = self.y - layout.built_y;
            for &(x, y, w, h, comp_id) in &layout.positions {
                let y = y + dy;
                // 通过 comp_id 查找缓存 widget
                if let Some(widget_ptr) = page.cached_widget_map.get(&comp_id) {
                    if let Ok(mut widget) = widget_ptr.lock() {
                        let (ww, wh) = widget.get_size();
                        let (wx, wy) = widget.get_position();
                        if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                            || (ww - w).abs() > 1.0 || (wh - h).abs() > 1.0 {
                            widget.set_position(x, y);
                            widget.set_size(w, h);
                        }
                        // 页模板子件不进主注册表，各自的 `opacity` 在此独立生效
                        render_child_in_alpha(&**widget, render, comp_id);
                    }
                } else {
                    // 没有缓存 widget，使用 render_child_component 回退
                    // 需要从模板中找到对应 component
                    if let Some(comp) = self.find_component_by_id(template, comp_id) {
                        drop(pages);
                        self.render_child_component(RenderChildComponentArgs { render, pane, component: comp, x, y, width: w, height: h });
                        return;
                    }
                }
            }
        }
    }

    /// 计算模板中所有叶子组件的布局位置（以传入的**栏位内容矩形**为基准）
    fn calc_layout_positions(&self, template: &Component, content_x: f32, content_y: f32, content_w: f32, content_h: f32) -> Vec<(f32, f32, f32, f32, u64)> {
        let mut positions = Vec::new();
        self.collect_layout_positions(template, content_x + 8.0, content_y + 8.0, (content_w - 16.0).max(0.0), (content_h - 16.0).max(0.0), &mut positions);
        positions
    }

    /// 递归收集布局位置
    fn collect_layout_positions(&self, template: &Component, x: f32, y: f32, width: f32, height: f32, positions: &mut Vec<(f32, f32, f32, f32, u64)>) {
        // hidden 子树：不采集任何位置（与 collect_all_widgets 同源）。
        if huiyu_gui_ui::tree::locate::is_hidden_component(template) {
            return;
        }
        if template.tag == "HLayout" || template.tag == "BoxLayout" {
            let child_positions = self.calc_hlayout_child_positions(template, x, y, width, height);
            for (child_x, child_y, child_w, child_h, child) in child_positions {
                self.collect_layout_positions(child, child_x, child_y, child_w, child_h, positions);
            }
        } else if template.tag == "VLayout" {
            for (child_x, child_y, child_w, child_h, child) in
                self.calc_vlayout_child_positions(template, x, y, width, height)
            {
                self.collect_layout_positions(child, child_x, child_y, child_w, child_h, positions);
            }
        } else {
            // 叶子组件
            positions.push((x, y, width, height, template.id));
        }
    }

    /// 根据 id 在模板树中查找组件
    fn find_component_by_id<'a>(&self, template: &'a Component, id: u64) -> Option<&'a Component> {
        if template.id == id {
            return Some(template);
        }
        for child in &template.children {
            if let Some(found) = self.find_component_by_id(child, id) {
                return Some(found);
            }
        }
        None
    }

    /// 渲染子组件：优先使用 cached_widgets 中的缓存实例，否则创建临时实例
    fn render_child_component(&self, args: RenderChildComponentArgs<'_>) {
    let RenderChildComponentArgs { render, pane, component, x, y, width, height } = args;
        // hidden 组件：不渲染。本函数对 Label/Button 走 render_label_at/render_button_at 直绘路径，
        // 它们绕过 create_widget 的 hidden 收口，故此处显式截断。
        if huiyu_gui_ui::tree::locate::is_hidden_component(component) {
            return;
        }
        // 先尝试从 cached_widgets 中查找缓存实例（保留交互状态，避免 create_widget）
        if let Some(widget_ptr) = self.find_cached_widget(pane, component)
            && let Ok(mut w) = widget_ptr.lock() {
                // 始终更新位置和尺寸（Tab 移动或内容变化时位置可能改变）
                let (ww, wh) = w.get_size();
                let (wx, wy) = w.get_position();
                if (wx - x).abs() > 0.5 || (wy - y).abs() > 0.5
                    || (ww - width).abs() > 1.0 || (wh - height).abs() > 1.0 {
                    w.set_position(x, y);
                    w.set_size(width, height);
                }
                // 缓存实例经 create_widget 建出 ⇒ 全局唯一真源里已有它的 seed
                render_child_in_alpha(&**w, render, component.id);
                return;
            }

        // 先尝试用已知组件类型手动渲染
        match component.tag.as_str() {
            "Label" | "Text" => {
                // 直绘腿不建 widget（也就没有运行期写入可覆盖）⇒ 按 DSL 声明值压栈
                render.push_alpha(huiyu_gui_ui::tree::locate::component_alpha(component));
                self.render_label_at(render, component, x, y, width, height);
                render.pop_alpha();
                return;
            }
            "Button" => {
                render.push_alpha(huiyu_gui_ui::tree::locate::component_alpha(component));
                self.render_button_at(render, component, x, y, width, height);
                render.pop_alpha();
                return;
            }
            _ => {}
        }

        // 其他组件使用 create_widget 创建临时实例并渲染
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;
        let layout = LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x, y, width, height,
            children: Vec::new(),
        };
        if let Some(widget_ptr) = create_widget(component, &layout, 1.0)
            && let Ok(w) = widget_ptr.lock() {
                render_child_in_alpha(&**w, render, component.id);
            }
    }

    fn render_label_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_item_text_color);

        // 文字对齐取自主引擎同一出口（[`layout_util::self_h_align`]）：此前裸读
        // `h-align` 字面量，页模板里写 `gravity` 简写属「写了不响」；缺省 `"left"` 与
        // `row_label_text_x` 未声明档等值 ⇒ 既有页面零变化。
        let h_align = layout_util::self_h_align(component, "left");

        let text_width = row_text_width(render, &raw_text, font_size);
        let text_x = row_label_text_x(text_width, x, width, Some(h_align.as_str()));

        let text_y = y + (height - font_size) / 2.0;

        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) {
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_bg_normal);

        let text_color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_button_text_normal);

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本：默认水平居中；`h-align: left/right`（或 `gravity` 简写）贴内缘。
        // 缺省传 `"center"` 与旧「未声明即居中」档等值。
        let h_align = layout_util::self_h_align(component, "center");
        let text_width = row_text_width(render, &raw_text, font_size);
        let text_x = row_button_text_x(text_width, x, width, Some(h_align.as_str()));
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, raw_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    /// 渲染无边框下划线风格标签条：纯文字标签 + 选中项底部主色下划线 + 标签条底部分隔线。
    /// 布局几何与卡片风格完全一致（slot_bounds），故命中测试无需区分风格。
    /// 渲染无边框下划线风格标签条：纯文字标签 + 选中项贴分界线侧主色强调条 + 标签条分区分隔线。
    /// T2/T3：主轴/交叉轴泛化，支持 Top/Bottom（横向）与 Left/Right（竖向）四方位。
    /// 布局几何与卡片风格完全一致（slot_bounds/page_main_extent），故命中测试无需区分风格。
    fn render_line_strip(&self, render: &mut dyn Render, pages: &[TabPage]) {
        let theme = crate::theme::get_theme();
        // 底色与分界线覆盖含插槽的完整条带；页签绘制/裁剪仍走 strip_rect() 的页区。
        let (sx, sy, sw, sh) = self.strip_full_rect();
        let vertical = self.is_vertical();
        // 内容/标签条分界线：横向=y（Top 条带下缘 / Bottom 条带上缘），竖向=x（Left 右缘 / Right 左缘）。
        let divider = self.strip_divider_coord();

        // 标签条区域与内容区同底色（无边框、无独立色带），仅靠分区分隔线区分
        // （`tab-bg-color` 显式覆盖；未声明沿用旧档 background-color → surface）
        let strip_bg_color = match self.tab_bg_color.as_ref()
            .and_then(|c| crate::component::widget::widget_trait::parse_color(c)) {
            Some(c) => c,
            None => match &self.background_color {
                Some(ColorStyle::Color(c)) => *c,
                _ => theme.surface_color,
            },
        };
        let strip_bg = Rectangle::new(sx as i32, sy as i32, sw as i32, sh as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(strip_bg,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip_bg_color))))));

        // 分区分隔线（沿边界整幅贯通：横条横线 / 竖条竖线，浅色 border）
        let divider_line = match self.tab_position {
            TabPosition::Top | TabPosition::Bottom => Rectangle::new(sx as i32, (divider - 1.0) as i32, sw as i32, 1),
            TabPosition::Left => Rectangle::new((divider - 1.0) as i32, sy as i32, 1, sh as i32),
            TabPosition::Right => Rectangle::new(divider as i32, sy as i32, 1, sh as i32),
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(divider_line,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));

        // 标签：主轴滚动后起点前移 strip_scroll；裁剪到标签条视口带，滚出边缘的被截断。
        // 视口起始已让出首箭头占位宽度（若箭头显示），标签不再滚入箭头下方、与其重叠。
        let content_main_start = self.strip_content_main_start();
        let mut main_offset = content_main_start - self.strip_scroll;
        let viewport_main = self.strip_viewport_main().max(0.0);
        if vertical {
            render.push_clip(sx as i32, content_main_start as i32, sw as u32, viewport_main as u32);
        } else {
            render.push_clip(content_main_start as i32, sy as i32, viewport_main as u32, sh as u32);
        }
        for (i, page) in pages.iter().enumerate() {
            if page.hidden { continue; }
            let is_selected = i == self.selected_index;
            let is_hovered = self.hovered_tab == Some(i);
            let close_hover = self.hovered_close == Some(i);
            let main_extent = self.page_main_extent(page);
            let slot_len = main_extent + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 };
            let main_pos = main_offset + self.item_spacing() * 0.5;

            // 选中/按压底色（DSL `tab-active-bg-color` / `tab-active-pressed-bg-color`）：
            // 仅当选中有显式底色时画一枚轻量矩形，未声明则零绘制（存量零回归）。
            let active_bg = self.tab_active_bg_color.as_ref()
                .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                .or_else(|| if self.tab_active_pressed_bg_color.is_some() {
                    Some(strip_bg_color)
                } else { None });
            if is_selected {
                let pressed_bg = self.tab_active_pressed_bg_color.as_ref()
                    .and_then(|c| crate::component::widget::widget_trait::parse_color(c));
                if let Some(bg) = if self.pressed_tab == Some(i) { pressed_bg.or(active_bg) } else { active_bg } {
                    let rect = if vertical {
                        Rectangle::new(sx as i32, main_pos as i32, sw as i32, main_extent as i32)
                    } else {
                        Rectangle::new(main_pos as i32, sy as i32, main_extent as i32, sh as i32)
                    };
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg))))));
                }
            }
            // 文字色：选中主色 / 禁用弱化灰 / 悬停实色 / 其余半透明常规色
            // （`tab-text-active-color` 覆盖选中色，`tab-text-color` 覆盖常规/悬停色）
            let text_color = if is_selected {
                self.tab_text_active_color.as_ref()
                    .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                    .unwrap_or(theme.primary_color)
            } else if page.disabled {
                Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 110)
            } else {
                self.tab_text_color.as_ref()
                    .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                    .unwrap_or(if is_hovered {
                        theme.on_surface_color
                    } else {
                        Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
                    })
            };

            // advice #43：页签右缘 1px 竖分隔线（先于指示线绘制，使强调条压过交叉点）
            if self.tab_item_divider {
                let dx = main_pos + slot_len - 0.5;
                let drect = if vertical {
                    Rectangle::new(sx as i32, dx as i32, sw as i32, 1)
                } else {
                    Rectangle::new(dx as i32, sy as i32, 1, sh as i32)
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(drect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
            }

            if vertical {
                // 交叉轴=条带厚 sw（水平居中），主轴=main_extent（垂直堆叠）
                if let Some(it) = &self.item_template {
                    let pad = 6.0;
                    self.render_tab_item_for_page(render, it, sx + pad, main_pos, (sw - pad * 2.0).max(0.0), main_extent, &page.title, &page.header_vars, is_selected);
                } else {
                    // 竖向：× 占交叉轴(x)末侧，标题在剩余宽度 [sx, 关闭区左缘] 内水平居中
                    let title_right = self.vertical_close_x().map(|(a, _)| a).unwrap_or(sx + sw);
                    let shown = self.display_title(&*render, &page.title, title_right - sx);
                    let tw = render.get_text_width(&shown, self.font_size());
                    let tx = sx + (title_right - sx - tw) * 0.5;
                    let ty = main_pos + (main_extent - self.font_size()) * 0.5;
                    let mut font = Font::new(theme.font_family.clone(), self.font_size());
                    if is_selected && self.tab_active_font_weight { font.weight = FontWeight::Bold; }
                    let text = Text::new(tx as i32, ty as i32, shown)
                        .with_font(font);
                    render.draw_shape(Shape::Text(ShapeAttr(text,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                }
                // 选中项主色竖条（贴分界线靠条带一侧：Left 在分界线左 2px；Right 在其右 2px）
                if is_selected {
                    let bar_x = if self.tab_indicator_top {
                        match self.tab_position {
                            TabPosition::Left => sx,
                            _ => sx + sw - 2.0,
                        }
                    } else {
                        match self.tab_position {
                            TabPosition::Left => divider - 2.0,
                            _ => divider,
                        }
                    };
                    let bar = Rectangle::new(bar_x as i32, main_pos as i32, 2, main_extent as i32);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bar,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
                }
                // 关闭按钮 ×：竖向贴交叉轴(x)末侧、主轴居中（与标题同行）
                if self.closable {
                    let xcol = if close_hover {
                        theme.primary_color
                    } else {
                        Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170)
                    };
                    let gs = 14.0_f32;
                    let (cx0, cx1) = self.vertical_close_x().unwrap_or((sx, sx + sw));
                    let gx = (cx0 + cx1) * 0.5 - gs * 0.5;
                    let gy = main_pos + main_extent * 0.5 - gs * 0.5;
                    let xt = Text::new(gx as i32, gy as i32, "×".to_string())
                        .with_font(Font::new(theme.font_family.clone(), gs));
                    render.draw_shape(Shape::Text(ShapeAttr(xt,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
                }
            } else {
                // 纯文字标题（无卡片底 / 无边框）：实测字宽水平居中，垂直以标签条高度居中
                // T1：若声明了标签项模板，则改由模板子树渲染该标签外观（含选中态配色）。
                if let Some(it) = &self.item_template {
                    self.render_tab_item_for_page(render, it, main_pos, sy, main_extent, sh, &page.title, &page.header_vars, is_selected);
                } else {
                    let shown = self.display_title(&*render, &page.title, main_extent);
                    let tw = render.get_text_width(&shown, self.font_size());
                    let tx = main_pos + (main_extent - tw) * 0.5;
                    let text_y = sy + (sh - self.font_size()) / 2.0;
                    let mut font = Font::new(theme.font_family.clone(), self.font_size());
                    if is_selected && self.tab_active_font_weight { font.weight = FontWeight::Bold; }
                    let text = Text::new(tx as i32, text_y as i32, shown)
                        .with_font(font);
                    render.draw_shape(Shape::Text(ShapeAttr(text,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                }
                // 选中项主色下划线（覆盖分隔线形成强调条）：贴分界线靠条带一侧
                // （Top 画在分界线上 2px；Bottom 上下镜像，画在分界线（=sy）下 2px）
                if is_selected {
                    let bar_x = main_pos;
                    let bar_y = if self.tab_indicator_top {
                        sy
                    } else if self.tab_position == TabPosition::Bottom {
                        divider
                    } else {
                        divider - 2.0
                    };
                    let bar = Rectangle::new(bar_x as i32, bar_y as i32, main_extent as i32, 2);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bar,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color))))));
                }
                // 关闭按钮 ×
                if self.closable {
                    let close_cx = main_pos + main_extent + TAB_CLOSE_W * 0.5;
                    let xcol = if close_hover {
                        theme.primary_color
                    } else {
                        Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170)
                    };
                    let gs = 14.0_f32;
                    let gx = close_cx - gs * 0.5;
                    let gy = sy + (sh - gs) / 2.0;
                    let xt = Text::new(gx as i32, gy as i32, "×".to_string())
                        .with_font(Font::new(theme.font_family.clone(), gs));
                    render.draw_shape(Shape::Text(ShapeAttr(xt,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
                }
            }

            main_offset += slot_len + self.item_spacing();
        }

        // 添加按钮 +（纯文字，无边框）：未溢出时留在流内，溢出时改由裁剪外钉住绘制
        if self.addable && !self.strip_add_pinned() {
            let add_main = main_offset + self.item_spacing() * 0.5;
            if vertical {
                self.render_add_button_v(render, add_main, false, sx, sw);
            } else {
                self.render_add_button(render, add_main, false, 0.0, 0.0);
            }
        }
        render.pop_clip();
        // 溢出钉在条带主轴末缘的 + 按钮（在裁剪区之外，不被标签滚动影响）
        if self.strip_add_pinned() {
            let pinned_main = if vertical { sy + sh - TAB_ADD_W } else { sx + sw - TAB_ADD_W };
            if vertical {
                self.render_add_button_v(render, pinned_main, false, sx, sw);
            } else {
                self.render_add_button(render, pinned_main, false, 0.0, 0.0);
            }
        }
        // 溢出滚动两端箭头（叠加条带首/末缘，无溢出不绘制）
        self.render_strip_scroll_arrows(render);
    }
}


// ======================== Widget trait 实现 ========================

// ========================  A3 拖拽（DnD）：标签头 reorder + 内容下钻 ========================

impl TabControl {
    /// 命中标签条内某标签**主体**（排除 ×/+）：返回 `(索引, 屏幕主轴起点, 屏幕主轴终点)`。
    /// 与 `handle_mouse_pressed` 一致的几何：主轴屏幕坐标加回 `strip_scroll` 折算到内容空间。
    fn drag_strip_tab(&self, x: f32, y: f32) -> Option<(usize, f32, f32)> {
        let (srx, sry, srw, srh) = self.strip_rect();
        if x < srx || x > srx + srw || y < sry || y > sry + srh {
            return None;
        }
        let vertical = self.is_vertical();
        let main_screen = if vertical { y } else { x };
        let cross = if vertical { x } else { y };
        // 竖向 × 在交叉轴末侧：越过关闭区不算标签主体
        if vertical
            && let Some((cx0, _)) = self.vertical_close_x()
                && cross >= cx0 {
                    return None;
                }
        let main = main_screen + self.strip_scroll;
        if main > self.strip_right_edge() {
            return None;
        }
        let pages = self.pages.borrow();
        let mut main_offset = self.strip_content_main_start();
        for (i, page) in pages.iter().enumerate() {
            if page.hidden { continue; }
            let (card_left, card_right) = self.slot_bounds(page, main_offset);
            // 横向：× 占主轴末侧，越过标题区不算主体
            let on_close = !vertical && self.closable && main >= card_left + self.page_main_extent(page);
            if main >= card_left && main <= card_right && !on_close {
                return Some((i, card_left - self.strip_scroll, card_right - self.strip_scroll));
            }
            main_offset += self.page_main_extent(page)
                + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 }
                + self.item_spacing();
        }
        None
    }

    /// 标签 reorder 落点：(x,y) 在标签条内时，按主轴坐标与各卡片中点比较返回插入索引 `0..=count`。
    fn drag_strip_drop_index(&self, x: f32, y: f32) -> Option<usize> {
        let (srx, sry, srw, srh) = self.strip_rect();
        if x < srx || x > srx + srw || y < sry || y > sry + srh {
            return None;
        }
        let vertical = self.is_vertical();
        let main = (if vertical { y } else { x }) + self.strip_scroll;
        let pages = self.pages.borrow();
        let mut main_offset = self.strip_content_main_start();
        for (i, page) in pages.iter().enumerate() {
            if page.hidden { continue; }
            let (card_left, card_right) = self.slot_bounds(page, main_offset);
            let mid = (card_left + card_right) * 0.5;
            if main < mid {
                return Some(i);
            }
            main_offset += self.page_main_extent(page)
                + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 }
                + self.item_spacing();
        }
        Some(pages.len())
    }

    /// 第 `index` 插入位对应的插入线矩形（屏幕坐标）：横向条带=宽 2 竖线，竖向条带=高 2 横线。
    fn drag_strip_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (srx, sry, srw, srh) = self.strip_rect();
        if srw <= 0.0 || srh <= 0.0 {
            return None;
        }
        let vertical = self.is_vertical();
        let pages = self.pages.borrow();
        let mut main_offset = self.strip_content_main_start();
        let mut last_right = main_offset;
        let mut bound: Option<f32> = None;
        for (i, page) in pages.iter().enumerate() {
            if page.hidden { continue; }
            let (card_left, card_right) = self.slot_bounds(page, main_offset);
            if i == index {
                bound = Some(card_left);
                break;
            }
            last_right = card_right;
            main_offset += self.page_main_extent(page)
                + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 }
                + self.item_spacing();
        }
        let bound = bound.unwrap_or(last_right);
        let screen_main = bound - self.strip_scroll;
        if vertical {
            Some((srx, screen_main - 1.0, srw, 2.0))
        } else {
            Some((screen_main - 1.0, sry, 2.0, srh))
        }
    }

    ///  后续增强：副栏迷你标签条内的**插入位**——(x,y) 落在副栏标签条时，按各槽中点
    /// 返回页序插入索引 `0..=split_pages.len()`；落在条带外返回 `None`。槽定宽
    /// [`SPLIT_TAB_W`]`+`[`SPLIT_CLOSE_W]，与 [`split_strip_slot`](TabControl::split_strip_slot) 几何一致。
    fn split_strip_drop_index(&self, x: f32, y: f32) -> Option<usize> {
        let (sx, sy, sw, sh) = self.split_strip_rect()?;
        if x < sx || x > sx + sw || y < sy || y > sy + sh {
            return None;
        }
        let slot = SPLIT_TAB_W + SPLIT_CLOSE_W;
        if slot <= 0.0 {
            return None;
        }
        let n = self.split_pages.borrow().len();
        let rel = x - sx;
        for i in 0..n {
            let mid = i as f32 * slot + slot * 0.5;
            if rel < mid {
                return Some(i);
            }
        }
        Some(n)
    }

    ///  后续增强：副栏迷你标签条第 `index` 插入位对应的**竖向插入线**（屏幕坐标，宽 2）。
    fn split_strip_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let (sx, sy, sw, sh) = self.split_strip_rect()?;
        if sw <= 0.0 || sh <= 0.0 {
            return None;
        }
        let slot = SPLIT_TAB_W + SPLIT_CLOSE_W;
        let line_x = sx + index as f32 * slot;
        Some((line_x - 1.0, sy, 2.0, sh))
    }
}

///  分屏双块渲染助手（非 Widget trait 成员，属 TabControl 固有方法）
impl TabControl {
    ///  渲染某栏选中页内容：按**该栏**内容矩形裁剪，三分支（子件 / 容器模板 / 标题兜底）+ 该栏滚动条。
    /// 底色由 `render`（主栏）/`render_split_block`（副栏）先行铺满，此处不重复铺底。
    fn render_pane_content(&self, render: &mut dyn Render, pane: TabPane) {
        let theme = crate::theme::get_theme();
        let (px, py, pw, ph) = self.pane_content_rect(pane);
        if pw <= 0.0 || ph <= 0.0 {
            return;
        }
        let info = {
            let pages = self.pane_pages(pane).borrow();
            match pages.get(self.pane_index(pane)) {
                Some(page) if !page.content_widgets.is_empty() => {
                    // 与 `content_widget_ids` 按索引配对带出 id（缺位给 0 = 恒等）
                    let paired = page
                        .content_widgets
                        .iter()
                        .enumerate()
                        .map(|(i, w)| (page.content_widget_ids.get(i).copied().unwrap_or(0), w.clone()))
                        .collect();
                    Some(ContentInfo::Widgets(paired))
                }
                Some(page) => match self.resolve_page_template(page) {
                    // T4：内联 content_template 优先，否则按 template_key 从命名模板池解析
                    Some(template) => Some(ContentInfo::Template(template)),
                    None => Some(ContentInfo::Title(page.title.clone())),
                },
                None => None,
            }
        };
        let Some(info) = info else {
            return;
        };

        // 上文已用纯色铺满该块（擦除了其中嵌套 ScrollView 上一帧的内容像素）。
        // 进入子组件渲染前置位宿主重绘守卫：使嵌套 ScrollView 知晓自身区域刚被覆盖重绘，
        // 强制走完整重绘而非命中「无变化早退」（其自身 scroll_offset/尺寸/脏子件本帧并未变化，
        // 若早退则只复绘边框不重画内容，导致宿主纯色底盖住内容 → 内容消失）。
        let _host_repaint = crate::component::widget::scrollview::ScrollNestGuard::host_content();

        let scroll = self.pane_scroll(pane);
        render.push_clip(px as i32, py as i32, pw as u32, ph as u32);
        match info {
            ContentInfo::Widgets(widgets) => {
                // 外层布局/ScrollView 滚动会改变 self.y：按构建期保存的相对 y 直接求真实几何，
                // 并**持久化到 widget 位置**（渲染后不再复原）。旧实现先临时平移再复原，
                // 导致宿主作用域命中链与通用链仍用构建期旧坐标，页内 Code 点击/双击整行错位。
                let slot = match pane { TabPane::Main => 0, TabPane::Split => 1 };
                let rel = self.content_rel_y.borrow()[slot].clone();
                for (idx, (cid, widget_ptr)) in widgets.iter().enumerate() {
                    if let Ok(mut w) = widget_ptr.lock() {
                        // 非容器页模板（如设计器编辑区 Code 单件）内容须随栏位矩形 resize：
                        // 每帧按当前栏位内容矩形铺满，内缩口径与 build_page_widgets 的 +8/-16 一致。
                        let target_w = (pw - 16.0).max(0.0);
                        let target_h = (ph - 16.0).max(0.0);
                        let (bw, bh) = w.get_size();
                        if (bw - target_w).abs() > 0.5 || (bh - target_h).abs() > 0.5 {
                            w.set_size(target_w, target_h);
                        }
                        let (wx, _) = w.get_position();
                        let target_y = py + 8.0 + rel.get(idx).copied().unwrap_or(0.0) - scroll;
                        if (wx - (px + 8.0)).abs() > 0.5 || (w.get_position().1 - target_y).abs() > 0.5 {
                            w.set_position(px + 8.0, target_y);
                        }
                        render_child_in_alpha(&**w, render, *cid);
                    }
                }
            }
            ContentInfo::Template(template) => {
                self.render_template_content(RenderTemplateContentArgs { render, pane, template: &template, content_x: px, content_y: py, content_w: pw, content_h: ph });
            }
            ContentInfo::Title(title) => {
                let content_text = Text::new((px + 16.0) as i32, (py + 16.0) as i32, title)
                    .with_font(Font::new(theme.font_family.clone(), 14.0));
                render.draw_shape(Shape::Text(ShapeAttr(content_text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color))))));
            }
        }
        render.pop_clip();

        // 该栏内容实际高度超出可见高度时绘制滚动条
        if self.content_total_height > ph {
            let scrollbar_width = 6.0;
            let scrollbar_x = px + pw - scrollbar_width - 2.0;
            let scrollbar_track_h = ph - 4.0;
            let scrollbar_thumb_h = (ph / self.content_total_height * scrollbar_track_h).max(20.0);
            let max_scroll = self.content_total_height - ph;
            let scrollbar_thumb_y = py + 2.0 + (scroll / max_scroll * (scrollbar_track_h - scrollbar_thumb_h));

            let track_rect = Rectangle::new(scrollbar_x as i32, (py + 2.0) as i32, scrollbar_width as i32, scrollbar_track_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 80)))))));

            let thumb_rect = Rectangle::new(scrollbar_x as i32, scrollbar_thumb_y as i32, scrollbar_width as i32, scrollbar_thumb_h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 130)))))));
        }
    }

    ///  渲染分屏副块：副块底色 + 迷你标签条（标题 / 选中态 / × 合回把手）+ 内容 + 可拖分隔条。
    fn render_split_block(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let (cx, cy, cw, ch) = self.content_rect();
        let (bx, by, bw, bh) = self.split_pane_rect(cx, cy, cw, ch);
        if bw <= 0.0 || bh <= 0.0 {
            return;
        }
        self.ensure_pane_widgets(TabPane::Split);

        // 副块底色：与主块同源（显式 background-color 优先），保证分屏后两块均被擦净重绘
        let content_style = if let Some(ref bg) = self.background_color {
            bg.clone()
        } else {
            ColorStyle::Color(theme.surface_color)
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(bx as i32, by as i32, bw as i32, bh as i32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(content_style)))));

        // 副栏迷你标签条：带底色以与内容区分，页定宽排布，超出可见槽位的不绘也不响应
        let (ssx, ssy, ssw, ssh) = match self.split_strip_rect() {
            Some(r) => r,
            None => return,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(ssx as i32, ssy as i32, ssw as i32, ssh as i32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.background_color))))));
        {
            let pages = self.split_pages.borrow();
            for (i, page) in pages.iter().enumerate() {
                if page.hidden { continue; }
                let Some((tx, tw, close_x, close_w)) = self.split_strip_slot(i) else {
                    break;
                };
                let selected = i == self.split_selected;
                if selected {
                    render.draw_shape(Shape::Rectangle(ShapeAttr(
                        Rectangle::new(tx as i32, ssy as i32, (tw + close_w) as i32, ssh as i32),
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.surface_color))))));
                }
                let text_color = if selected {
                    theme.primary_color
                } else {
                    Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
                };
                let measured = render.get_text_width(&page.title, self.font_size());
                let gx = (tx + (tw - measured) * 0.5).max(tx);
                let gy = ssy + (ssh - self.font_size()) * 0.5;
                render.draw_shape(Shape::Text(ShapeAttr(
                    Text::new(gx as i32, gy as i32, page.title.clone())
                        .with_font(Font::new(theme.font_family.clone(), self.font_size())),
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                // × 合回把手（与 closable 无关，恒为“合回主栏”）
                let xcol = Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170);
                let gs = 14.0_f32;
                render.draw_shape(Shape::Text(ShapeAttr(
                    Text::new((close_x + close_w * 0.5 - gs * 0.5) as i32, (ssy + (ssh - gs) * 0.5) as i32, "×".to_string())
                        .with_font(Font::new(theme.font_family.clone(), gs)),
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
            }
        }

        // 副栏内容（裁剪到副块内容矩形，即副块扣除迷你标签条）
        self.render_pane_content(render, TabPane::Split);

        // 分隔条：悬停 / 拖拽中提亮主色，常态走边框色（不硬编码底色）
        if let Some((bar_x, bar_y, bar_w, bar_h)) = self.split_bar_rect() {
            let col = if self.split_bar_hover || self.split_dragging {
                theme.primary_color
            } else {
                theme.border_color
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(
                Rectangle::new(bar_x as i32, bar_y as i32, bar_w as i32, bar_h as i32),
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(col))))));
        }
    }

    ///  拖拽悬停的分屏预览：四缘 25% 带以主色半透填充 + 描边（颜色一律取自 theme）。
    fn render_split_preview(&self, render: &mut dyn Render, zone: SplitZone) {
        let theme = crate::theme::get_theme();
        let (cx, cy, cw, ch) = self.content_rect();
        if cw <= 0.0 || ch <= 0.0 {
            return;
        }
        let band = 0.25;
        let (rx, ry, rw, rh) = match zone {
            SplitZone::Left => (cx, cy, cw * band, ch),
            SplitZone::Right => (cx + cw * (1.0 - band), cy, cw * band, ch),
            SplitZone::Top => (cx, cy, cw, ch * band),
            SplitZone::Bottom => (cx, cy + ch * (1.0 - band), cw, ch * band),
            SplitZone::Center => (cx, cy, cw, ch),
        };
        let base = theme.primary_color;
        let fill = Color::rgba(base.red, base.green, base.blue, 45);
        let stroke = Color::rgba(base.red, base.green, base.blue, 200);
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(rx as i32, ry as i32, rw as i32, rh as i32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill))))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(rx as i32, ry as i32, rw as i32, rh as i32),
            DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(stroke))))));
    }
}

/// TabControl 的运行期态快照载荷。
///
/// 取代旧的 `get_all_stacked_selections`/`restore_stacked_selections` 手写对（那对只扫顶层
/// `widgets`，嵌在 Splitter 面板 / ScrollView 里的静态 DSL Tab 抓不到 → 选中页必丢）。
/// 数据驱动 Tab 的选中索引另由 `data_pages_snapshot` 一路搬运，两者同值幂等，不冲突。
pub struct TabRuntimeState {
    /// 主栏当前选中页下标
    pub selected: usize,
    /// 副栏（分屏）当前选中页下标
    pub split_selected: usize,
    /// 当前选中页的业务键值；隐藏页变化导致下标漂移时按值优先恢复
    pub active_value: String,
}

impl Widget for TabControl {
    /// 交出各页内子件，供运行期态递归下钻。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }

    // ===== ：页内子件临时主表化（接入  宿主作用域，第三个宿主）=====
    // 旧链路 handle_content_click 的 downcast 白名单没有 Select/DatePicker 等弹层组件
    // （点击直接穿透），Button 也不走 apply_active_radio（active 高亮不切）。覆写三个
    // 钩子后，注册表在事件派发期把当前页子件换入主表，通用链（含全部弹层臂与
    // active-group 单选）零分叉地服务页内子件——与 Dialog/Drawer 内容区同一机制。
    // 前提与限制：子件坐标是内容空间（窗口绝对 − 纵向滚动），作用域换入后通用链
    // 直接以窗口坐标做矩形命中。故页处于滚动态（pane_scroll != 0）时交空表退回
    // 旧链路（行为与改动前完全一致）；分屏副栏同样暂不入作用域。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        if self.pane_scroll(TabPane::Main) != 0.0 {
            return Vec::new();
        }
        self.ensure_pane_widgets(TabPane::Main);
        self.pane_page_entries(TabPane::Main)
    }
    fn host_content_hit(&self, x: f32, y: f32) -> bool {
        if self.pane_scroll(TabPane::Main) != 0.0 {
            return false;
        }
        self.pane_page_entries(TabPane::Main).iter().any(|(_, w)| {
            w.lock().map(|c| {
                let (wx, wy) = c.get_position();
                let (ww, wh) = c.get_size();
                ww > 0.0 && wh > 0.0 && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh
            }).unwrap_or(false)
        })
    }

    /// 滚轮/悬停派发的宿主命中：光标落在 Tab 内容面板内即进作用域，让页内子件
    /// （ScrollView/Table/List 等）收到滚轮。
    ///
    /// 此前只覆写了 `host_content_children` / `host_content_hit`（按下用 content=true），
    /// 漏了本钩子（滚轮/悬停用 content=false，走默认 false）⇒ 统计页 TabPage 内整页
    /// ScrollView 永远进不了宿主作用域：滚轮只被 TabControl 自己收到，而
    /// `TabControl::handle_content_wheel` 只转发页内 Code，页内 ScrollView 收不到 ⇒
    /// 「统计页鼠标滚轮不好使，但拖动滚动条有效」（拖动走 content=true 的按下链）。
    /// 与 `host_content_children` 同口径：页已滚动态（pane_scroll != 0）交 false 退回旧链路，
    /// 避免与 Tab 自带滚动双路径；分屏副栏页内子件暂不入作用域，保持一致。
    fn host_panel_contains(&self, x: f32, y: f32) -> bool {
        if self.pane_scroll(TabPane::Main) != 0.0 {
            return false;
        }
        self.pane_at_content(x, y) == Some(TabPane::Main)
    }

    /// 按数值 id 取页内子件必须走**当前可见页优先**的 `find_widget_by_id`。
    /// 默认的 `child_widget_entries` 线性查按页序命中第 0 页，同模板多页（`TabTemplate` + 动态页）
    /// 各页子件共享同一 component id ⇒ 抽屉/页签切走后数据仍被推进隐藏页，可见页空白。
    fn inner_widget_by_numeric_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.find_widget_by_id(widget_id)
    }

    fn runtime_state_snapshot(
        &self,
        _bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        Some(Box::new(TabRuntimeState {
            selected: self.selected_index,
            split_selected: self.split_selected,
            active_value: self.active_value().unwrap_or_default(),
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<TabRuntimeState>() else { return };
        // 有业务键值时优先按值恢复（隐藏页变化会让下标漂移），否则回退旧下标口径；
        // `select_page` 自带隐藏/越界保护，且不派发回调——与旧回注路径同口径。
        if st.active_value.is_empty() || !self.select_page_by_value(&st.active_value) {
            self.select_page(st.selected);
        }
        if st.split_selected < self.split_pages.borrow().len() {
            self.split_selected = st.split_selected;
        }
    }
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }

    /// 页内子件 id 明细：主/副两栏所有页按 `page_search_order`（当前页优先）逐页交出
    /// 建件时旁挂的 DSL `id:`（`CachedWidget::dsl_id` / `TabPage::content_dsl_ids`），
    /// 并逐子件**继续下钻**——页内再套 ScrollView/Splitter 等容器时其内部件同样可命中。
    /// 缓存未建时先触发全页构建（否则切页前寻址会落空）。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        self.ensure_all_pages_widgets();
        // 先取指针并释放 RefCell borrow，再逐个下钻（下钻可能重入其他容器的缓存）。
        let mut named: Vec<(String, WidgetPtr)> = Vec::new();
        let mut all: Vec<WidgetPtr> = Vec::new();
        for (pane, page_idx) in self.page_search_order() {
            let pages = self.pane_pages(pane).borrow();
            let Some(page) = pages.get(page_idx) else { continue };
            for c in &page.cached_widgets {
                if !c.dsl_id.is_empty() {
                    named.push((c.dsl_id.clone(), c.widget.clone()));
                }
                all.push(c.widget.clone());
            }
            for (i, w) in page.content_widgets.iter().enumerate() {
                if let Some(dsl) = page.content_dsl_ids.get(i)
                    && !dsl.is_empty() {
                        named.push((dsl.clone(), w.clone()));
                    }
                all.push(w.clone());
            }
        }
        for w in all {
            if let Ok(cw) = w.lock() {
                named.extend(cw.inner_dsl_entries());
            }
        }
        named
    }

    // =====  A3 拖拽行级能力：标签头 reorder 源/落点 + 当前页内容下钻 =====
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        // 后续增强：副栏迷你标签条页标题起拖 = 副栏页序重排 / 拖回主栏合回。
        // × 区（合回把手）不算起拖源，留给点击路径；命中后记住本次源在副栏。
        if let Some((idx, false)) = self.hit_split_strip(x, y) {
            self.drag_from_split.set(true);
            let (_sx, sy, _sw, sh) = self.split_strip_rect()?;
            let title = self.split_pages.borrow().get(idx).map(|p| p.title.clone())?;
            let (tx, tw, _, _) = self.split_strip_slot(idx)?;
            return Some((idx, title, (tx, sy, tw, sh)));
        }
        self.drag_from_split.set(false);
        let (idx, m0, m1) = self.drag_strip_tab(x, y)?;
        let (srx, sry, srw, srh) = self.strip_rect();
        let title = self.pages.borrow().get(idx).map(|p| p.title.clone())?;
        let rect = if self.is_vertical() {
            (srx, m0, srw, m1 - m0)
        } else {
            (m0, sry, m1 - m0, srh)
        };
        Some((idx, title, rect))
    }
    fn drag_item_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        // 标签头 reorder：以页索引作为负载（供 `@drop` 回调自行搬移）；副栏源取副栏页集。
        if self.drag_from_split.get() {
            return self.split_pages.borrow().get(index).map(|_| Box::new(index) as Box<dyn std::any::Any + Send + Sync>);
        }
        self.pages.borrow().get(index).map(|_| Box::new(index) as Box<dyn std::any::Any + Send + Sync>)
    }
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if self.drag_from_split.get() {
            return self.split_strip_drop_index(x, y);
        }
        self.drag_strip_drop_index(x, y)
    }
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        if self.drag_from_split.get() {
            return self.split_strip_insert_rect(index);
        }
        self.drag_strip_insert_rect(index)
    }
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        // 仅当光标在标签条内且溢出时，沿主轴向两端边缘步进。
        let (srx, sry, srw, srh) = self.strip_rect();
        if x < srx || x > srx + srw || y < sry || y > sry + srh {
            return false;
        }
        if self.strip_max_scroll() <= 0.0 {
            return false;
        }
        let edge = 24.0;
        let vertical = self.is_vertical();
        let (main, lo, hi) = if vertical { (y, sry, sry + srh) } else { (x, srx, srx + srw) };
        if main < lo + edge {
            self.strip_scroll_by(-TAB_SCROLL_ARROW_W)
        } else if main > hi - edge {
            self.strip_scroll_by(TAB_SCROLL_ARROW_W)
        } else {
            false
        }
    }
    fn has_drag_inner(&self) -> bool { true }
    fn drag_inner_hit(&self, x: f32, y: f32) -> Option<(u64, WidgetPtr, (f32, f32))> {
        // 先按坐标定栏（主/副），再把该栏的滚动偏移折算回内容空间取面积最小命中者。
        let pane = self.pane_at_content(x, y)?;
        self.ensure_pane_widgets(pane);
        let offset = self.pane_scroll(pane);
        let cy = y + offset;
        let entries = self.pane_page_entries(pane);
        let mut best: Option<(u64, WidgetPtr, f32)> = None;
        for (id, w) in entries {
            if let Ok(ww) = w.lock() {
                let (wx, wy) = ww.get_position();
                let (pw, ph) = ww.get_size();
                if pw <= 0.0 || ph <= 0.0 {
                    continue;
                }
                if x >= wx && x <= wx + pw && cy >= wy && cy <= wy + ph {
                    let area = pw * ph;
                    if best.as_ref().map(|(_, _, a)| area < *a).unwrap_or(true) {
                        best = Some((id, w.clone(), area));
                    }
                }
            }
        }
        best.map(|(id, w, _)| (id, w, (0.0, offset)))
    }

    /// 按 id 取页面内容子件（主栏 + 分屏副栏逐页缓存），供拖拽总线寻址内层声明了
    /// `draggable`/`drop-target` 的组件。折算量沿用 [`drag_inner_hit`](TabControl::drag_inner_hit)：
    /// `dx=0`、`dy=` 该子件所属栏位的纵向滚动偏移（两栏页集不相交，按归属取对应栏偏移）。
    ///
    /// 页内直接子件取不到时**逐子件下钻**（页里再套 ScrollView/Tab/Splitter 等持有内层子件的
    /// 容器），偏移沿祖先链累加；非当前选中页无屏幕几何意义，按主栏偏移兼底。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        for pane in [TabPane::Main, TabPane::Split] {
            if let Some((_, w)) = self.pane_page_entries(pane).into_iter().find(|(iid, _)| *iid == id) {
                return Some((w, (0.0, self.pane_scroll(pane))));
            }
        }
        let base = self.pane_scroll(TabPane::Main);
        for (_, child) in self.inner_widget_entries() {
            if let Ok(cw) = child.lock()
                && let Some((w, (dx, dy))) = cw.dnd_inner_find(id) {
                    return Some((w, (dx, dy + base)));
                }
        }
        // 非当前选中页的子件（`find_widget_by_id` 会逐页取到）：仅供能力位/回写按 id 寻址，
        // 不参与屏幕命中（`drag_inner_hit` 只认当前页）。
        self.find_widget_by_id(id).map(|widget| (widget, (0.0, base)))
    }

    // =====  框架自动接管：拖标签头即同源重排 / 拖到内容区四缘即分屏（零 DSL）=====
    fn dnd_self_target_default(&self) -> bool {
        true
    }

    fn owns_drag_drop_zone(&self, x: f32, y: f32) -> bool {
        // 被拖项为本 Tab 自己持有时（拖标签头），整块矩形内的落点归自己：
        // 避免内层 List/Table 在拖标签时抢出插入线，并使四缘分屏意图稳定生效；
        // 光标在本 Tab 外则不声称，跨组件拖放仍交应用侧 `@drop` 回调。
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    fn dnd_set_preview(&mut self, x: f32, y: f32) -> bool {
        // 副栏页拖拽：落点语义是「条带内重排 / 拖回主栏」，与四缘分屏预览无关，不亮四缘。
        if self.drag_from_split.get() {
            return self.set_split_preview(None);
        }
        // 四缘预览（中间区不算分屏意图，不亮任何一块）
        let zone = match self.drag_split_intent(x, y) {
            Some(SplitZone::Center) | None => None,
            Some(z) => Some(z),
        };
        self.set_split_preview(zone)
    }

    fn dnd_clear_preview(&mut self) -> bool {
        self.set_split_preview(None)
    }

    fn dnd_auto_drop(&mut self, src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        let Some(src) = src_index else {
            return DndAuto::Ignored;
        };
        // 后续增强：起拖源在副栏迷你标签条 → 只走副栏语义（不碰主栏重排/四缘分屏）。
        if self.drag_from_split.get() {
            // a) 落点仍在副栏标签条 → 副栏页序重排
            if let Some(insert) = self.split_strip_drop_index(x, y) {
                return match self.reorder_split_page(src, insert) {
                    Some(to) => DndAuto::Reordered { from: src, to },
                    None => DndAuto::Ignored,
                };
            }
            // b) 落点在主栏标签条任意页上 → 该页合回主栏末尾并选中（拖回，IDEA「detach 收回」手感）
            if self.drag_strip_tab(x, y).is_some()
                && self.merge_split_back(src).is_some() {
                    self.split_scroll = 0.0;
                    return DndAuto::Restructured;
                }
            return DndAuto::Ignored;
        }
        // 1) 标签条内：同源重排（插入线语义与 `drop_index_at` 一致）
        if let Some(insert) = self.drag_strip_drop_index(x, y) {
            return match self.reorder_page(src, insert) {
                Some(to) => DndAuto::Reordered { from: src, to },
                None => DndAuto::Ignored,
            };
        }
        // 2) 内容区四缘：分屏（主栏仅一页 / 落在中间区则不介入）
        if let Some(zone) = self.drag_split_intent(x, y)
            && zone != SplitZone::Center && self.move_tab_to_split(src, zone) {
                self.split_scroll = 0.0;
                return DndAuto::Restructured;
            }
        DndAuto::Ignored
    }

    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        if self.pages.borrow().is_empty() {
            return;
        }

        // 确保当前选中页的 widget 已创建（缓存，避免每帧重建）
        self.ensure_content_widgets();

        // 内容区/标签条矩形（按 tab_position 上下/左右划分；未分屏时主栏矩形与 content_rect 逐字一致）
        // 头部底色、分界线与插槽覆盖完整条带；页签卡片与滚动裁剪走 strip_rect() 的页区。
        let (cx, cy, cw, ch) = self.pane_content_rect(TabPane::Main);
        let (sx, sy, sw, sh) = self.strip_full_rect();

        // 内容区域背景
        let content_style = if let Some(ref bg) = self.background_color {
            bg.clone()
        } else {
            ColorStyle::Color(theme.surface_color)
        };
        let content_bg = Rectangle::new(cx as i32, cy as i32, cw as i32, ch as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(content_bg,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(content_style)))));

        // 标签栏：closable/addable 可选；风格由 tab_style 决定（Card 卡片 / Line 无边框下划线）
        let pages = self.pages.borrow();
        if self.tab_style == TabStyle::Line {
            self.render_line_strip(render, pages.as_slice());
        } else {
            // 头部底色：与内容区 surface 区分的 background 色（`tab-bg-color` 显式覆盖）
            let header_fill = self.tab_bg_color.as_ref()
                .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                .unwrap_or(theme.background_color);
            let header_rect = Rectangle::new(sx as i32, sy as i32, sw as i32, sh as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_fill))))));

            // 四方位泛化卡片几何：主轴=标签排布方向（水平=x / 垂直=y），
            // 交叉轴=条带厚度方向（tab_height）。开口边恒朝内容区（Top 下开/Bottom 上开/
            // Left 右开/Right 左开），圆角在闭合侧两角；divider=条带与内容区的分界线坐标。
            let vertical = self.is_vertical();
            let divider = self.strip_divider_coord();
            let open_side = match self.tab_position {
                TabPosition::Top => OpenSide(2),
                TabPosition::Bottom => OpenSide(3),
                TabPosition::Left => OpenSide(1),
                TabPosition::Right => OpenSide(0),
            };
            // 交叉轴：远侧让 TAB_INSET_Y（浮动效果），近分界线侧仅让 1px 贴基线
            let far_coord = match self.tab_position {
                TabPosition::Top => sy,
                TabPosition::Bottom => sy + sh,
                TabPosition::Left => sx,
                TabPosition::Right => sx + sw,
            };
            // 交叉轴厚度 = tab_height（Top/Bottom 沿竖轴、Left/Right 沿横轴）。
            // 贴分界线一侧：选中卡片齐平 divider、未选中留 1px 间隙；远侧内缩 TAB_INSET_Y（浮动药丸）。
            // 与旧的单侧（Top）卡片几何等价：card_h = tab_height - TAB_INSET_Y - 1，
            // sel_card_h = tab_height - TAB_INSET_Y（比未选中厚 1px，底边正好落在分界线上不超出）。
            let cross_thick = self.tab_height;
            // 内容位于更高坐标一侧（Top 内容在下方 / Left 内容在右方）：divider 在高坐标端，
            // 卡片从低坐标条带边缘 far_coord 起、向内缩 TAB_INSET_Y，末端贴 divider。
            let content_high = matches!(self.tab_position, TabPosition::Top | TabPosition::Left);
            let len_unsel = (cross_thick - TAB_INSET_Y - 1.0).max(1.0);
            let len_sel = (cross_thick - TAB_INSET_Y).max(1.0);
            let (cross_lo_unsel, cross_len_unsel, cross_lo_sel, cross_len_sel) = if content_high {
                (far_coord + TAB_INSET_Y, len_unsel, far_coord + TAB_INSET_Y, len_sel)
            } else {
                // 内容位于更低坐标一侧（Bottom / Right）：divider 在低坐标端，卡片自 divider 起向内延伸
                (divider + 1.0, len_unsel, divider, len_sel)
            };
            let radius = ((cross_len_unsel * 0.5).min(5.0)) as i32;
            let sel_radius = edge_radius(radius, open_side);
            let unsel_radius = sel_radius;
            let content_solid = match &self.background_color {
                Some(ColorStyle::Color(c)) => *c,
                _ => theme.surface_color,
            };
            // 加号按钮卡片几何（与未选中卡片一致）：横向用 card_y/card_h 定厚；竖向走 render_add_button_v
            let (_card_x, card_y, card_h) = if vertical { (cross_lo_unsel, 0.0, 0.0) } else { (0.0, cross_lo_unsel, cross_len_unsel) };

            // 分界线：与外框同色的灰线，沿内容区贴条带一侧边缘整幅贯通（横条横线/竖条竖线）。
            // 需在标签绘制之前画——选中标签靠自身实心填充+开口侧抹线，与内容区无缝相接。
            {
                let bw = self.border_width.unwrap_or(1.0).max(1.0) as i32;
                let divider_rect = match self.tab_position {
                    TabPosition::Top => Rectangle::new(sx as i32, (divider - bw as f32) as i32, sw as i32, bw),
                    TabPosition::Bottom => Rectangle::new(sx as i32, sy as i32, sw as i32, bw),
                    TabPosition::Left => Rectangle::new(divider as i32, sy as i32, bw, sh as i32),
                    TabPosition::Right => Rectangle::new((divider - bw as f32) as i32, sy as i32, bw, sh as i32),
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(divider_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
            }

            // 卡片起点随标签条滚动内移；裁剪只跨可视区（+ 钉住/两端箭头各让出占位），滚出边缘的卡片被截断。
            // 竖向：交叉轴宽=条带厚 sw，可视主轴高=viewport；横向：可视主轴宽=viewport，交叉轴高=sh。
            let content_main_start = self.strip_content_main_start();
            if vertical {
                render.push_clip(sx as i32, content_main_start as i32, sw as u32, self.strip_viewport_main().max(0.0) as u32);
            } else {
                render.push_clip(content_main_start as i32, sy as i32, self.strip_viewport_width().max(0.0) as u32, sh as u32);
            }
            let mut main_offset = content_main_start - self.strip_scroll;

            for (i, page) in pages.iter().enumerate() {
                if page.hidden { continue; }
                let is_selected = i == self.selected_index;
                let is_hovered = self.hovered_tab == Some(i);
                let close_hover = self.hovered_close == Some(i);
                let main_extent = self.page_main_extent(page);
                let slot_len = main_extent + if self.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 };
                let main_pos = main_offset + self.item_spacing() * 0.5;
                let (mx0, my0, mw, mh) = if vertical {
                    (cross_lo_sel, main_pos, cross_len_sel, slot_len)
                } else {
                    (main_pos, cross_lo_sel, slot_len, cross_len_sel)
                };

                // 选中：内容底色实心 + 开口侧平贴分界线、向内容区相接；未选中：与头部同底的描边药丸卡片
                let (fill_color, cur_radius, un_sel) = if is_selected {
                    (content_solid, sel_radius, false)
                } else {
                    let fc = if is_hovered {
                        Color::rgba(theme.surface_color.red, theme.surface_color.green, theme.surface_color.blue, 150)
                    } else {
                        theme.background_color
                    };
                    (fc, unsel_radius, true)
                };
                let (ux0, uy0, uw, uh) = if un_sel {
                    if vertical { (cross_lo_unsel, main_pos, cross_len_unsel, slot_len) } else { (main_pos, cross_lo_unsel, slot_len, cross_len_unsel) }
                } else {
                    (mx0, my0, mw, mh)
                };
                let fill_rect = Rectangle::new_with_radius(ux0 as i32, uy0 as i32, uw as i32, uh as i32, cur_radius);
                render.draw_shape(Shape::Rectangle(ShapeAttr(fill_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill_color))))));

                // 卡片描边：统一灰色细边框。选中项不再用主色加粗，而是靠
                // 「开口侧抹线 + 蓝色文字 + 与内容同色实心」与未选中项区分（对齐参考样式）。
                let border_col = theme.border_color;
                let stroke_w = 1;
                if is_selected {
                    let stroke_rect = Rectangle::new_with_radius(ux0 as i32, uy0 as i32, uw as i32, uh as i32, cur_radius);
                    render.draw_shape(Shape::Rectangle(ShapeAttr(stroke_rect,
                        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(stroke_w).color_style(ColorStyle::Color(border_col))))));
                } else {
                    // 未选中：只画三边（开口侧交给分界线），避免重复且错位的贴线描边。
                    // 贴线侧统一留 1px 间隙（卡片外缘在 divider∓1），与分界线描边不重叠。
                    // Top/Bottom 开口边在交叉轴(y)，故收缩高度；Left/Right 开口边在交叉轴(x)，须收缩宽度。
                    let card_rect = match self.tab_position {
                        TabPosition::Top => (ux0, uy0, uw, divider - 1.0 - uy0),
                        TabPosition::Bottom => (ux0, divider + 1.0, uw, uy0 + uh - divider - 1.0),
                        TabPosition::Left => (ux0, uy0, divider - 1.0 - ux0, uh),
                        TabPosition::Right => (divider + 1.0, uy0, ux0 + uw - divider - 1.0, uh),
                    };
                    let pts = open_border_points(card_rect, radius as f32, open_side);
                    render.draw_shape(Shape::Polyline(ShapeAttr(Polyline::from_points(pts),
                        DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(stroke_w).color_style(ColorStyle::Color(border_col))))));
                }

                // 选中标签：抹去开口侧描边与分界线，形成“开口”与内容区无缝相接
                if is_selected {
                    let erase = match self.tab_position {
                        TabPosition::Top => Rectangle::new((mx0 + 1.0) as i32, (divider - 1.0) as i32, (slot_len - 2.0) as i32, 3),
                        TabPosition::Bottom => Rectangle::new((mx0 + 1.0) as i32, sy as i32, (slot_len - 2.0) as i32, 3),
                        // 竖向：卡片外缘在 divider±1，1px 宽抹线带跨越分界线描边
                        TabPosition::Left => Rectangle::new((divider - 1.0) as i32, (my0 + 1.0) as i32, 1, (slot_len - 2.0) as i32),
                        TabPosition::Right => Rectangle::new((divider - 1.0) as i32, (my0 + 1.0) as i32, 1, (slot_len - 2.0) as i32),
                    };
                    render.draw_shape(Shape::Rectangle(ShapeAttr(erase,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(content_solid))))));
                }

                // 标题（在文字区内主轴向+交叉轴居中）
                // 主轴：用渲染器实测字宽，避免按字节数估算导致的偏移；
                // 交叉轴：以卡片实际厚度居中（选中/未选中卡片厚度不同），文字顶边坐标据此推算。
                // T1：若声明了标签项模板，则改由模板子树渲染该标签外观（含选中态配色）。
                let (ta_x, ta_y, ta_w, ta_h) = if vertical {
                    // 竖向：× 在交叉轴(x)末侧，标题在 [cross_lo_sel, 关闭区左缘] 内居中、占满主轴高度
                    let title_right = self.vertical_close_x().map(|(a, _)| a).unwrap_or(cross_lo_sel + cross_len_sel);
                    (cross_lo_sel, main_pos, (title_right - cross_lo_sel).max(0.0), main_extent)
                } else {
                    (main_pos, cross_lo_sel, main_extent, uh)
                };
                if let Some(it) = &self.item_template {
                    self.render_tab_item_for_page(render, it, ta_x, ta_y, ta_w, ta_h, &page.title, &page.header_vars, is_selected);
                } else {
                let shown = self.display_title(&*render, &page.title, ta_w);
                let text_y = ta_y + (ta_h - self.font_size()) / 2.0;
                let tw = render.get_text_width(&shown, self.font_size());
                let tx = ta_x + (ta_w - tw) * 0.5;
                // 文字色：选中主色 / 禁用弱化灰 / 悬停实色 / 其余半透明常规色
                // （`tab-text-active-color` 覆盖选中色，`tab-text-color` 覆盖常规/悬停色）
                let text_color = if is_selected {
                    self.tab_text_active_color.as_ref()
                        .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                        .unwrap_or(theme.primary_color)
                } else if page.disabled {
                    Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 110)
                } else {
                    self.tab_text_color.as_ref()
                        .and_then(|c| crate::component::widget::widget_trait::parse_color(c))
                        .unwrap_or(if is_hovered {
                            theme.on_surface_color
                        } else {
                            Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 200)
                        })
                };
                let text = Text::new(tx as i32, text_y as i32, shown)
                    .with_font(Font::new(theme.font_family.clone(), self.font_size()));
                render.draw_shape(Shape::Text(ShapeAttr(text,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                }

                // 关闭按钮 ×：横向=标题主轴末侧(右缘)；竖向=交叉轴(x)末侧、与标题同行
                if self.closable {
                    let xcol = if close_hover {
                        theme.primary_color
                    } else {
                        Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 170)
                    };
                    let gs = 14.0_f32;
                    let (gx, gy) = if vertical {
                        // 竖向：× 贴交叉轴(x)末侧、主轴居中（与标题同行）
                        let (cx0, cx1) = self.vertical_close_x().unwrap_or((cross_lo_sel, cross_lo_sel + cross_len_sel));
                        ((cx0 + cx1) * 0.5 - gs * 0.5, main_pos + main_extent * 0.5 - gs * 0.5)
                    } else {
                        (main_pos + main_extent + TAB_CLOSE_W * 0.5 - gs * 0.5, cross_lo_sel + (cross_len_sel - gs) * 0.5)
                    };
                    let xt = Text::new(gx as i32, gy as i32, "×".to_string())
                        .with_font(Font::new(theme.font_family.clone(), gs));
                    render.draw_shape(Shape::Text(ShapeAttr(xt,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(xcol))))));
                }

                main_offset += slot_len + self.item_spacing();
            }

            // 添加按钮 +：未溢出时留在流内（紧跟最后一张标签），溢出时改由裁剪外钉住绘制
            let add_flow_main = main_offset;
            let (ax_h, ay_h) = (add_flow_main, card_y);
            let pinned_main = if vertical { sy + sh - TAB_ADD_W } else { sx + sw - TAB_ADD_W };
            if self.addable && !self.strip_add_pinned() {
                if vertical {
                    self.render_add_button_v(render, add_flow_main, true, cross_lo_unsel, cross_len_unsel);
                } else {
                    self.render_add_button(render, ax_h, true, ay_h, card_h);
                }
            }
            render.pop_clip();
            // 溢出钉在条带主轴末缘的 + 按钮（在裁剪区之外，不被标签滚动影响）
            if self.strip_add_pinned() {
                if vertical {
                    self.render_add_button_v(render, pinned_main, true, cross_lo_unsel, cross_len_unsel);
                } else {
                    self.render_add_button(render, pinned_main, true, card_y, card_h);
                }
            }
            // 溢出滚动两端箭头（叠加条带首/末缘，无溢出不绘制）
            self.render_strip_scroll_arrows(render);
        }
        // leading / trailing 附加插槽（advice §24）：位于滚动裁剪区之外，随条带同帧绘制。
        self.render_slots(render);

        // 外边框：Card 与 Line 风格均不绘制整体外框，使标签条更简洁（仅保留头部基线分隔线 + 卡片描边）。

        // 主栏内容渲染逐栏化（未分屏时主栏矩形 = 整个内容区，行为与历史逐字一致）
        drop(pages); // 释放 borrow，允许 render_pane_content 中 borrow_mut
        self.render_pane_content(render, TabPane::Main);

        // 分屏副块（底色 + 迷你标签条 + 内容 + 分隔条）
        if self.has_split() {
            self.render_split_block(render);
        }

        // 拖标签期间的四缘分屏预览高亮
        if let Some(zone) = self.drag_preview_zone {
            self.render_split_preview(render, zone);
        }
    }

    /// 分屏分隔条悬停/拖拽时按分屏方向请求调整光标（左右分栏=竖直条=col-resize）。
    ///
    /// 自身未表态时再下钻两栏页内可交互子件：页内 Splitter 的条 hover 已由
    /// `handle_content_mouse_move` 刷新，拖拽中的内层同样靠自身状态自述。
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        use crate::operation::cursor::CursorShape;
        if self.split_bar_hover || self.split_dragging {
            return Some(if self.split_vertical {
                CursorShape::ColResize
            } else {
                CursorShape::RowResize
            });
        }
        for (_cid, widget) in self.find_interactive_entries() {
            if let Ok(w) = widget.lock()
                && let Some(shape) = w.cursor_shape() {
                    return Some(shape);
                }
        }
        None
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        if (self.width - width).abs() > 1.0 || (self.height - height).abs() > 1.0 {
            self.width = width;
            self.height = height;
            // 尺寸变化时清除缓存布局，避免使用过时的布局数据
            let mut pages = self.pages.borrow_mut();
            for page in pages.iter_mut() {
                page.cached_layout = None;
            }
            drop(pages);
            // ellipsis 模式下页签压缩份额随条带主轴长变化，resize 后重算
            self.refresh_page_widths();
        }
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "tab-style" => {
                self.tab_style = if value == "line" || value == "underline" { TabStyle::Line } else { TabStyle::Card };
            }
            // advice #42：选中指示线支持贴在条带顶缘（对齐原型 .req-tab.active::before）
            "tab-indicator-position" => {
                self.tab_indicator_top = value.trim() == "top";
            }
            // advice #43：Line 风格页签右缘竖分隔线（对齐原型 .req-tab border-right）
            "tab-item-divider" => {
                self.tab_item_divider = matches!(value.trim(), "true" | "1" | "yes");
            }
            // advice #61：条带左内边距（与上方表单控件左缘对齐）
            "padding-left" | "tab-strip-padding-left" => {
                self.strip_padding_left = crate::ui::attr_parse::parse_f32(value).unwrap_or(0.0).max(0.0);
                self.refresh_page_widths();
            }
            "tab-position" => {
                self.tab_position = match value {
                    "bottom" => TabPosition::Bottom,
                    "left" => TabPosition::Left,
                    "right" => TabPosition::Right,
                    _ => TabPosition::Top,
                };
            }
            "scroll-arrow-prev" | "scroll-arrow-left" => {
                self.scroll_arrow_prev = value.to_string();
            }
            "scroll-arrow-next" | "scroll-arrow-right" => {
                self.scroll_arrow_next = value.to_string();
            }
            "current" | "current-index" | "currentIndex" | "index" => {
                if let Ok(idx) = value.trim().parse::<usize>() {
                    self.bound_current = Some(idx);
                    if idx < self.get_page_count() {
                        self.select_page(idx);
                    }
                }
            }
            "width" => {
                if let Ok(w) = value.parse::<f32>() {
                    let (_, h) = self.get_size();
                    self.set_size(w, h);
                }
            }
            "height" => {
                if let Ok(h) = value.parse::<f32>() {
                    let (w, _) = self.get_size();
                    self.set_size(w, h);
                }
            }
            // 页签标题省略号/行数（Tab 未用 BindableWidget 派生，手动补消费臂）。
            "elide" => {
                self.elide = value.to_string();
            }
            "max-lines" | "maxLines" => {
                if let Ok(n) = value.trim().parse::<usize>() {
                    self.max_lines = n;
                }
            }
            // 页签内边距接通（改造前是死字段：DSL 写了不报错也不生效）
            "tab-padding" => {
                self.tab_padding = crate::ui::attr_parse::parse_f32(value);
                self.refresh_page_widths();
            }
            // 整条等宽页签
            "tab-item-width" => {
                self.tab_item_width = crate::ui::attr_parse::parse_f32(value);
                self.refresh_page_widths();
            }
            // 溢出形态（"ellipsis" 缩略，其余回落滚动）
            "tab-overflow" => {
                self.tab_overflow = if value == "ellipsis" { TabOverflow::Ellipsis } else { TabOverflow::Scroll };
                self.refresh_page_widths();
            }
            _ => { let _ = value; }
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

// ======================== Clickable trait 实现 ========================

impl Clickable for TabControl {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== Hoverable trait 实现 ========================

impl Hoverable for TabControl {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.update_strip_hover(mx, my);
        // 分屏分隔条悬停态
        self.update_split_bar_hover(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.hovered_tab.is_some()
    }
}

// ========================  分屏底座单测（无头几何 / 数据往返） ========================







// ==================== advice §23：TabItemLayout 逐页复合 header 模板 ====================


// ==================== advice §24：Tab leading / trailing 插槽 ====================

#[cfg(test)]
include!("../../../core_tests/component/widget/tab.rs");
