//! 分页组件模块
//! 提供翻页交互的分页控件，包含页数卡片（省略号样式 1,2,...,N）、总条数、
//! 首页/尾页/上一页/下一页按钮、每页条数内联选择、页码跳转输入框，
//! 除页数卡片外各部分均可通过属性配置显隐

/// `render_size_panel` 的参数包，避免长参数列表。
/// `draw_outlined_rect` 的参数包，避免长参数列表。
pub struct DrawOutlinedRectArgs<'a> {
    pub render: &'a mut dyn Render,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub radius: f32,
    pub fill: Color,
    pub border: Color,
}

pub struct RenderSizePanelArgs<'a> {
    pub render: &'a mut dyn Render,
    pub px: f32,
    pub py: f32,
    pub pw: f32,
    pub ph: f32,
    pub pad: f32,
    pub ih: f32,
    pub options: &'a [usize],
    pub current: usize,
}

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::widget_trait::{OverlayEntry, Widget};
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;

/// 分页元素类型（命中区标识）
#[derive(Clone, Debug, PartialEq)]
pub enum PgCell {
    /// 总条数文本（纯展示）
    Total,
    /// 首页按钮
    First,
    /// 上一页按钮
    Prev,
    /// 向前省略号（点击 +5 页）
    EllipsisPrev,
    /// 页数卡片（页码从 1 开始）
    Page(usize),
    /// 向后省略号（点击 -5 页）
    EllipsisNext,
    /// 下一页按钮
    Next,
    /// 尾页按钮
    Last,
    /// 每页条数选项 chip
    SizeOption(usize),
    /// 跳转输入框
    JumperBox,
    /// 跳转确认按钮 "Go"
    JumpGo,
}

/// 单个可交互元素（布局矩形 + 显示文本 + 状态）
pub struct PgElement {
    pub kind: PgCell,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    /// 是否处于选中态（当前页卡片 / 当前条数 chip）
    pub active: bool,
    /// 是否禁用（边界页码 / 越界省略号）
    pub disabled: bool,
    /// 文本是否为纯展示（Total：无边框无交互）
    pub plain: bool,
}

/// 卡片尺寸与间距常量（布局与渲染共用，保证命中区一致）
const CARD_W: f32 = 32.0;
const CARD_H: f32 = 28.0;
const GAP: f32 = 6.0;
const FONT: f32 = 12.0;

/// 分页控件的运行期配色（皮肤 token 优先，未注册 token 时回落到主题 / Element UI 默认色）。
///
/// 分页是框架自绘组件，不参与 DSL `Style` 规则重放；直接从
/// [`crate::ui::style_sheet::style_tokens`] 取 token，换来换肤时不重拉行数据、
/// 不重建 widget 也能随皮肤即时变色。边框 / 常规文字 / 禁用文字属中性色，
/// 三套皮肤一致，保持原值避免整页边框被染成主色。
struct PgColors {
    primary: Color,
    primary_border: Color,
    primary_light: Color,
    on_primary: Color,
    surface: Color,
    border: Color,
    text: Color,
    disabled: Color,
}

fn token_color(name: &str, fallback: Color) -> Color {
    crate::ui::style_sheet::style_tokens()
        .get(name)
        .and_then(|v| Color::parse(v.trim()).ok())
        .unwrap_or(fallback)
}

impl PgColors {
    fn resolve() -> Self {
        let theme = crate::theme::get_theme();
        let primary = token_color("primary", theme.primary_color);
        let surface = token_color("surface", Color::rgb(255, 255, 255));
        Self {
            primary_border: token_color("primary-border", primary),
            primary_light: token_color("primary-light", surface),
            primary,
            on_primary: token_color("on-primary", theme.on_primary_color),
            surface,
            border: Color::rgb(220, 221, 230),
            text: Color::rgb(96, 98, 102),
            disabled: Color::rgb(192, 196, 204),
        }
    }
}

/// 每页条数下拉浮层的行高与内边距（面板几何/渲染/命中三处共用）
const SIZE_ITEM_H: f32 = 28.0;
const SIZE_PAD: f32 = 4.0;
/// 面板与触发按钮的间距：下挂与上翻取同一值，两个方向看起来是对称的
const SIZE_GAP: f32 = 2.0;

/// 浮层视口可用性判定：`(右缘, 下缘)`；任一 ≤0 视为「宿主还没告诉我尺寸」
///
/// 窗口尚未收到过 resize 事件（`window_width/height` 还是 0）、或测试探针的 render 直接返回
/// `(0, 0)` 时，都不能拿这个 0 去夹取面板 —— 否则面板会被「夹」到坐标原点盖住整条分页栏。
/// 尺寸未知时退回旧口径（锚按钮下沿、不夹取），保证零回归。
fn overlay_viewport(width: f32, height: f32) -> Option<(f32, f32)> {
    if width > 0.0 && height > 0.0 {
        Some((width, height))
    } else {
        None
    }
}

/// 页码区槽位数（含首尾页与省略号占位）的生效区间
/// 少于 5 时两个省略号无法对称铺开（1 … x … N 最少需要 5 个槽位）
const MIN_SLOTS: usize = 5;
const MAX_SLOTS: usize = 21;

/// 文本宽度估算（与 locate.rs estimate_text_width 约定一致：CJK 1.0em、ASCII 0.6em）
/// 因 handle_mouse_move 无 render 参数，命中布局必须与渲染一样使用纯估算
fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .map(|c| if (c as u32) > 0x2E80 { 1.0 } else { 0.6 })
        .sum::<f32>() * font_size
}

/// 把 content 坐标的矩形换算为像素对齐的整数矩形（渲染专用）。
///
/// 布局阶段 `elements()` 为了与点击/悬停命中共用同一份纯估算结果，允许产生小数与
/// 小数宽高；渲染时若直接 `as i32` 截断，左边界向内缩、右边界也因此少 1px，相邻卡片
/// 时而相接时而留缝。这里左右/上下边界各自四舍五入，保证边框落在整像素上、卡片首尾相接。
fn pixel_rect(x: f32, y: f32, w: f32, h: f32) -> (i32, i32, i32, i32) {
    let x0 = x.round();
    let y0 = y.round();
    let x1 = (x + w).round();
    let y1 = (y + h).round();
    (
        x0 as i32,
        y0 as i32,
        (x1 - x0).max(1.0) as i32,
        (y1 - y0).max(1.0) as i32,
    )
}

/// 画一个「实心边框 + 内缩 1px 填底色」的圆角矩形，代替 `stroke_attr` 描边。
///
/// 1 逻辑像素的描边是**居中**施加在路径上的：路径边界落在整像素时，线宽会平均跨到
/// 相邻两个像素，各覆盖 50%，呈现为一圈 2 像素宽的浅灰软边——小尺寸卡片上尤其显得
/// 「发糊」。改成先铺边框色再内缩 1px 填底色后，边框恒占 1 个整像素，边界锐利。
/// `fill` 与 `border` 同色时（选中态）内层填充与边框同色，等效实心。
fn draw_outlined_rect(args: DrawOutlinedRectArgs<'_>) {
    let DrawOutlinedRectArgs { render, x, y, w, h, radius, fill, border } = args;
    let outer = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(
        Rectangle::new_with_radius(x, y, w, h, Radius::new_with_same(Unit::Px(radius as i32))),
        outer,
    )));
    // 宽/高不足 3px 时内缩框会突出外框，只保留实心边框色块
    if w < 3 || h < 3 {
        return;
    }
    let iw = w - 2;
    let ih = h - 2;
    let inner = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(
        Rectangle::new_with_radius(
            x + 1, y + 1, iw, ih,
            Radius::new_with_same(Unit::Px(((radius - 1.0).max(0.0)) as i32)),
        ),
        inner,
    )));
}

/// push 一个文本按钮式元素（宽度按文本估算 + 左右内边距 16px）
fn push_btn(els: &mut Vec<PgElement>, x: &mut f32, cy: f32, kind: PgCell, text: String, active: bool, disabled: bool) {
    let w = estimate_text_width(&text, FONT) + 16.0;
    els.push(PgElement { kind, x: *x, y: cy, w, h: CARD_H, text, active, disabled, plain: false });
    *x += w + GAP;
}

/// push 一个固定宽度卡片式元素
fn push_card(els: &mut Vec<PgElement>, x: &mut f32, cy: f32, kind: PgCell, text: String, active: bool, disabled: bool) {
    els.push(PgElement { kind, x: *x, y: cy, w: CARD_W, h: CARD_H, text, active, disabled, plain: false });
    *x += CARD_W + GAP;
}

/// 分页状态快照（调用方用于 diff 判定派发 Change/SizeChange 事件）
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PgSnapshot {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
}

/// 分页控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Pagination {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 总条数
    #[bind(skip)]
    pub total: usize,
    /// 每页条数
    #[bind(skip)]
    pub page_size: usize,
    /// 当前页码（1-based）
    #[bind(skip)]
    pub current: usize,
    /// 页码区最多展示的槽位数（含首尾页与省略号，生效值取 `[5, 21]` 内奇数，默认 7）
    #[bind(skip)]
    pub pager_count: usize,
    /// 每页条数可选项
    pub page_size_options: Vec<usize>,
    /// 是否显示总条数
    pub show_total: bool,
    /// 是否显示首页按钮
    pub show_first: bool,
    /// 是否显示尾页按钮
    pub show_last: bool,
    /// 是否显示上一页按钮
    pub show_prev: bool,
    /// 是否显示下一页按钮
    pub show_next: bool,
    /// 是否显示跳转输入框
    pub show_jumper: bool,
    /// 控件自身区域的底色（`background-color`）。
    ///
    /// `None`（默认）= 沿用主题 `theme.background_color`，与历史行为一致；
    /// `Some(color)` = 用 DSL 显式声明的底色铺满自身矩形。存在的意义：
    /// `render()` 必须先用不透明底色覆盖自身区域以清除增量渲染残影，而主题背景色
    /// （浅灰）在白色卡片里会露出一条与卡片不齐的底色带；业务侧需要用
    /// `background-color: #ffffff` 把这块底色对齐到卡片色。
    /// 静态样式属性，不参与 `{{}}` 标量绑定与整树重建快照。
    #[bind(skip)]
    pub background_color: Option<Color>,
    /// 控件内部元素的水平对齐（`h-align`）：`"right"` 把整条分页推到自身右缘，
    /// 其余值（含缺省）保持历史左对齐。用于「外层用 weight:1 占位、分页贴卡片右缘」
    /// 的布局——只靠外层 `h-align` 对齐的是 Pagination 的**矩形**，控件内部多余的宽度
    /// 仍会空在右侧，视觉上分页没贴边。`#[bind(skip)]`：静态样式属性，不参与 `{{}}` 重放。
    #[bind(skip)]
    pub h_align: String,
    /// 是否显示每页条数选择
    #[bind("show-size-changer", "show-size")]
    pub show_size: bool,
    /// 每页条数选择器呈现形式：true=下拉浮层（点触发按钮弹层覆盖兄弟节点），false=内联 chips
    #[bind(skip)]
    pub size_dropdown: bool,
    /// 每页条数下拉是否处于展开态（仅 size_dropdown=true 时有意义）
    #[bind(skip)]
    pub size_expanded: bool,
    /// ScrollView 内部件时内容坐标→屏幕坐标的滚动偏移（顶层为 0），用于下拉浮层定锚
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 本次展开落定的面板矩形（**屏幕坐标** `x, y, w, h`），`None` = 未展开或尚未定锚
    ///
    /// Overlay 的绘制/命中闭包在**注册那一刻**捕获几何 ⇒ 上下翻转与夹取必须在那时算定并钉住：
    /// 事后再按 `elements()` 现算，触发按钮的排版已随展开态变过（active 宽度/箭头字形），
    /// 绘制与命中就会拿到两份矩形，表现为「看得见却点不中」。收起时清空。
    #[bind(skip)]
    size_panel_placed: Option<(f32, f32, f32, f32)>,
    /// 悬停命中的元素索引（handle_move 时刷新）
    #[bind(skip)]
    hover_idx: Option<usize>,
    /// 跳转输入框是否聚焦
    #[bind(skip)]
    pub jumper_focused: bool,
    /// 跳转输入框缓存文本
    #[bind(skip)]
    pub jumper_text: String,
    /// 上次派发事件时的状态快照
    last_snapshot: PgSnapshot,
}

impl Pagination {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let h = if height > 1.0 { height } else { CARD_H + 8.0 };
        Self {
            x, y, width, height: h,
            total: 100,
            page_size: 10,
            current: 1,
            pager_count: 7,
            page_size_options: vec![10, 20, 50, 100],
            show_total: true,
            show_first: true,
            show_last: true,
            show_prev: false,
            show_next: false,
            show_jumper: true,
            background_color: None,
            h_align: String::new(),
            show_size: true,
            size_dropdown: true,
            size_expanded: false,
            scroll_offset: 0.0,
            size_panel_placed: None,
            hover_idx: None,
            jumper_focused: false,
            jumper_text: String::new(),
            last_snapshot: PgSnapshot { current: 1, page_size: 10, total: 100 },
        }
    }

    /// 校正 `page_size` 与 `page_size_options` 的一致性：当前页大小必须落在档位里。
    ///
    /// `page-size` / `page-size-options` 是两个独立属性，DSL 注入无序（HashMap），故两个分支
    /// 解析后都要调用本方法。原先二者互不校验，允许 `page-size: 10` + `"20,30,50"` 静默矛盾：
    /// 首屏按 10 条显示，下拉里却选不到 10，用户切档后回不去。
    /// debug 构建发 warn 提示业务侧修正 DSL；release 构建直接把 page_size 并入档位并重排，
    /// 保证初始值永远可选（功能一致，只是开发期多一条日志）。
    fn reconcile_page_size_options(&mut self) {
        if self.page_size == 0 || self.page_size_options.contains(&self.page_size) {
            return;
        }
        #[cfg(debug_assertions)]
        tracing::warn!(
            "Pagination: page-size={} 不在 page-size-options={:?} 中，已自动并入档位（请修正 DSL）",
            self.page_size, self.page_size_options
        );
        self.page_size_options.push(self.page_size);
        self.page_size_options.sort_unstable();
        self.page_size_options.dedup();
    }

    /// 总页数（至少 1 页）
    ///
    /// `total == 0` 与 `page_size == 0` 同档兜底为 1 页。旧实现只兜了后一支，
    /// 空结果时 `(0 + ps - 1) / ps` 返回 0，与函数自己的文档承诺不符，且直接送 `clamp_current`
    /// 进 `1.clamp(1, 0)` 即 panic（`min > max`）。
    ///
    /// 触发面不止于点击：`total` / `page-size` / `current` 三支 [`Widget::set_attr`] 都会调 `clamp_current`，
    /// 而那正是 `{{}}` 绑定回灌的入口 ⇒ 「筛选无结果后把 `Vec::len()` 写进 `total`」这一最常见的空态
    /// 会当场打死 UI 线程、并把 `view_ref` 等锁污染成 `PoisonError`：进程没退、窗口还能拖，但整屏不再重绘
    /// 也不再响应任何点击（这种「不崩屏的冻结」比直接退出更难排查）。空态不配 panic，从这里兜住。
    pub fn page_count(&self) -> usize {
        if self.page_size == 0 || self.total == 0 {
            return 1;
        }
        self.total.div_ceil(self.page_size)
    }

    /// 夹取当前页到 [1, page_count]
    ///
    /// `.max(1)` 是第二道防御：即使日后 `page_count()` 的语义再变（例如给空态开出「0 页」表达），
    /// 这里也绝不会把 panic 递到 UI 线程上。
    fn clamp_current(&mut self) {
        let max = self.page_count().max(1);
        self.current = self.current.clamp(1, max);
    }

    /// 生成分页元素序列（确定性纯估算布局，从左到右依次排列，垂直居中）
    ///
    /// 渲染、点击命中、悬停命中三处共用此函数，保证命中区与绘制完全一致
    pub fn elements(&self) -> Vec<PgElement> {
        // 页码槽位按 `pager-count` 生成；控件宽度不够时按 2 递减回收空间：
        // 页数卡片越过右边界后既不在自身清底矩形内、又会被相邻改动带着留残影，
        // 与其画出界不如按可用宽度少显几页。
        let mut slots = self.effective_slot_count();
        let mut els = loop {
            let els = self.layout_elements(slots);
            let right = els.last().map(|e| e.x + e.w).unwrap_or(0.0);
            if slots <= MIN_SLOTS || self.width <= 1.0 || right <= self.x + self.width {
                break els;
            }
            slots -= 2;
        };
        // `h-align: right`：把排版后的整条元素平移到控件右缘（左右各留 2px）。
        // 渲染、点击、悬停、每页条数下拉定锚都经 elements()，平移一次四处同步；
        // 内容本来就超宽时 shift 为负，夹到 0 保持左对齐（不越出自身矩形）。
        if self.h_align.trim().eq_ignore_ascii_case("right") {
            let right = els.last().map(|e| e.x + e.w).unwrap_or(self.x + 2.0);
            let shift = (self.x + self.width - 2.0 - right).max(0.0);
            for e in &mut els {
                e.x += shift;
            }
        }
        els
    }

    /// 页码区期望的槽位数（含首尾页与省略号占位）
    ///
    /// `pager-count` 夹取到 `[5, 21]` 后取奇数：省略号左右对称补位，偶数会多出一个半页位。
    pub fn effective_slot_count(&self) -> usize {
        let n = self.pager_count.clamp(MIN_SLOTS, MAX_SLOTS);
        if n.is_multiple_of(2) { n + 1 } else { n }
    }

    /// 按指定页码槽位数排版一版元素（`elements` 的宽度收缩循环会多次调用）
    fn layout_elements(&self, page_slots: usize) -> Vec<PgElement> {
        let count = self.page_count();
        let cur = self.current;
        let cy = self.y + (self.height - CARD_H) / 2.0;
        let mut els: Vec<PgElement> = Vec::new();
        let mut x = self.x + 2.0;

        // ---- 总条数 ----
        if self.show_total {
            let text = format!("共 {} 条", self.total);
            let w = estimate_text_width(&text, FONT);
            els.push(PgElement { kind: PgCell::Total, x, y: cy, w, h: CARD_H, text, active: false, disabled: false, plain: true });
            x += w + GAP + 4.0;
        }

        // ---- 首页 / 上一页 ----
        if self.show_first {
            push_btn(&mut els, &mut x, cy, PgCell::First, "首页".to_string(), false, cur <= 1);
        }
        if self.show_prev {
            push_card(&mut els, &mut x, cy, PgCell::Prev, "<".to_string(), false, cur <= 1);
        }

        // ---- 页数卡片序列（省略号样式） ----
        // 槽位数上限 n 由 pager-count 决定（默认 7），n 个槽位含首尾页与省略号占位：
        //   总页数 <= n      → 全部显示
        //   当前页靠左       → 1..=(n-2) 后置省略号 末页
        //   当前页靠右       → 1 前置省略号 (末页-n+3)..=末页
        //   当前页居中       → 1 前置省略号 当前页邻域(n-4 个) 后置省略号 末页
        // 三种省略号布局都恰好占满 n 个槽位，卡片总数不随当前页漂移。
        let n = page_slots.max(MIN_SLOTS);
        let mut cells: Vec<PgCell> = Vec::new();
        if count <= n {
            cells.extend((1..=count).map(PgCell::Page));
        } else if cur <= n - 2 {
            // 靠左：首段连续页已能容纳当前页，只需尾部省略号
            cells.extend((1..=n - 2).map(PgCell::Page));
            cells.push(PgCell::EllipsisNext);
            cells.push(PgCell::Page(count));
        } else if cur >= count - (n - 3) {
            // 靠右：尾段连续页已能容纳当前页，只需前置省略号
            cells.push(PgCell::Page(1));
            cells.push(PgCell::EllipsisPrev);
            cells.extend((count - (n - 3)..=count).map(PgCell::Page));
        } else {
            // 居中：两侧省略号，中间段 n-4 个连续页，尽量以当前页居中并夹取到 [2, count-1]
            let inner = n - 4;
            let start = cur.saturating_sub(inner / 2).max(2).min(count - inner - 1);
            cells.push(PgCell::Page(1));
            cells.push(PgCell::EllipsisPrev);
            cells.extend((start..=start + inner - 1).map(PgCell::Page));
            cells.push(PgCell::EllipsisNext);
            cells.push(PgCell::Page(count));
        }

        for cell in cells {
            match cell {
                PgCell::EllipsisPrev => {
                    let disabled = cur + 5 > count;
                    push_card(&mut els, &mut x, cy, PgCell::EllipsisPrev, "...".to_string(), false, disabled);
                }
                PgCell::EllipsisNext => {
                    let disabled = cur.saturating_sub(5) < 1;
                    push_card(&mut els, &mut x, cy, PgCell::EllipsisNext, "...".to_string(), false, disabled);
                }
                PgCell::Page(p) => {
                    push_card(&mut els, &mut x, cy, PgCell::Page(p), p.to_string(), p == cur, false);
                }
                _ => {}
            }
        }

        // ---- 下一页 / 尾页 ----
        if self.show_next {
            push_card(&mut els, &mut x, cy, PgCell::Next, ">".to_string(), false, cur >= count);
        }
        if self.show_last {
            push_btn(&mut els, &mut x, cy, PgCell::Last, "尾页".to_string(), false, cur >= count);
        }

        // ---- 每页条数选择：下拉触发按钮 / 内联 chips ----
        if self.show_size && !self.page_size_options.is_empty() {
            x += 4.0;
            if self.size_dropdown {
                // 折叠态：仅显示当前 "N条/页 ▾" 单按钮，点击弹出浮层列表
                let text = format!("{}条/页 ▾", self.page_size);
                let w = estimate_text_width(&text, FONT) + 14.0;
                let active = self.size_expanded;
                els.push(PgElement { kind: PgCell::SizeOption(self.page_size), x, y: cy, w, h: CARD_H, text, active, disabled: false, plain: false });
                x += w + 4.0;
            } else {
                // 内联 chips：每个可选项平铺一排，点击直接切换
                for s in self.page_size_options.clone() {
                    let text = format!("{}条/页", s);
                    let w = estimate_text_width(&text, FONT) + 14.0;
                    let active = s == self.page_size;
                    els.push(PgElement { kind: PgCell::SizeOption(s), x, y: cy, w, h: CARD_H, text, active, disabled: false, plain: false });
                    x += w + 4.0;
                }
            }
        }

        // ---- 跳转输入框 + Go ----
        if self.show_jumper {
            x += 4.0;
            let label = "跳转至".to_string();
            let lw = estimate_text_width(&label, FONT);
            els.push(PgElement { kind: PgCell::Total, x, y: cy, w: lw, h: CARD_H, text: label, active: false, disabled: false, plain: true });
            x += lw + 4.0;
            let box_w = 44.0;
            els.push(PgElement { kind: PgCell::JumperBox, x, y: cy, w: box_w, h: CARD_H, text: String::new(), active: false, disabled: false, plain: false });
            x += box_w + 4.0;
            push_btn(&mut els, &mut x, cy, PgCell::JumpGo, "Go".to_string(), false, false);
        }

        els
    }

    /// 命中检测：返回鼠标坐标命中的元素索引
    fn hit_test(&self, els: &[PgElement], mx: f32, my: f32) -> Option<usize> {
        els.iter().position(|e| {
            !e.plain && mx >= e.x && mx <= e.x + e.w && my >= e.y && my <= e.y + e.h
        })
    }

    /// 应用点击：根据命中元素修改分页状态，返回是否发生了状态变化
    pub fn apply_click(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_point_inside(mx, my) {
            self.jumper_focused = false;
            self.hover_idx = None;
            return false;
        }
        let els = self.elements();
        let hit = self.hit_test(&els, mx, my);
        self.hover_idx = hit;

        // 记录交互前状态用于判断是否变化
        let before = (self.current, self.page_size);

        if let Some(i) = hit {
            match els[i].kind.clone() {
                PgCell::Page(p) => self.current = p,
                PgCell::First => self.current = 1,
                PgCell::Last => self.current = self.page_count(),
                PgCell::Prev => self.current = self.current.saturating_sub(1).max(1),
                PgCell::Next => {
                    let c = self.page_count();
                    self.current = (self.current + 1).min(c);
                }
                PgCell::EllipsisPrev => {
                    let c = self.page_count();
                    self.current = (self.current + 5).min(c);
                }
                PgCell::EllipsisNext => self.current = self.current.saturating_sub(5).max(1),
                PgCell::SizeOption(s) => {
                    if self.size_dropdown {
                        // 下拉模式：点击触发按钮切换展开（调用方据 size_expanded 变化注册/注销 Overlay）
                        self.size_expanded = !self.size_expanded;
                        if !self.size_expanded {
                            // 收起即弃掉本次定锚，下次展开按当时的视口重算
                            self.size_panel_placed = None;
                        }
                        return true;
                    } else if s != self.page_size && s > 0 {
                        self.page_size = s;
                        self.clamp_current();
                    }
                }
                PgCell::JumperBox => {
                    self.jumper_focused = true;
                    // 重新聚焦从空白开始：失焦会保留上次输入（见 clear_interaction），
                    // 不清理会让新敲的数字接在旧值后面
                    self.jumper_text.clear();
                    return true; // 聚焦本身就是状态变化（需要重绘光标）
                }
                PgCell::JumpGo => {
                    if let Ok(p) = self.jumper_text.parse::<usize>() {
                        let c = self.page_count();
                        if (1..=c).contains(&p) {
                            self.current = p;
                        }
                    }
                    self.jumper_focused = false;
                    self.jumper_text.clear();
                }
                PgCell::Total => {}
            }
        }

        self.clamp_current();
        let changed = before != (self.current, self.page_size);
        // 命中索引变化也需要重绘（悬停高亮）
        changed || hit.is_some()
    }

    /// 处理鼠标移动：更新悬停高亮，返回悬停状态是否变化（变化则需重绘）
    pub fn handle_move(&mut self, mx: f32, my: f32) -> bool {
        let new_hover = if self.is_point_inside(mx, my) {
            let els = self.elements();
            self.hit_test(&els, mx, my)
        } else {
            None
        };
        let changed = new_hover != self.hover_idx;
        self.hover_idx = new_hover;
        changed
    }

    /// 输入字符（仅跳转输入框聚焦时生效，只接受数字，最长 5 位）
    pub fn on_char(&mut self, ch: char) -> bool {
        if self.jumper_focused && ch.is_ascii_digit() && self.jumper_text.len() < 5 {
            self.jumper_text.push(ch);
            return true;
        }
        false
    }

    /// 退格键（跳转输入框聚焦时删除末位字符）
    pub fn on_backspace(&mut self) -> bool {
        if self.jumper_focused && self.jumper_text.pop().is_some() {
            return true;
        }
        false
    }

    /// 回车键（提交跳转）。
    ///
    /// 聚焦时恒返回 true：即便页码未变（输入当前页或非法数字），聚焦态与输入缓存也已清空，
    /// 宿主必须据此重绘并释放 focused_child，否则界面会停在“仍聚焦、仍有文字”的旧画面上。
    pub fn on_enter(&mut self) -> bool {
        if !self.jumper_focused {
            return false;
        }
        if let Ok(p) = self.jumper_text.parse::<usize>() {
            let c = self.page_count();
            if (1..=c).contains(&p) {
                self.current = p;
            }
        }
        self.jumper_focused = false;
        self.jumper_text.clear();
        true
    }

    /// 取消跳转输入聚焦（Esc 或焦点转移）
    pub fn on_escape(&mut self) -> bool {
        if self.jumper_focused {
            self.jumper_focused = false;
            self.jumper_text.clear();
            return true;
        }
        false
    }

    /// 清除悬停高亮（鼠标离开组件或弹层遮挡时调用），返回是否变化
    pub fn clear_hover(&mut self) -> bool {
        if self.hover_idx.is_some() {
            self.hover_idx = None;
            return true;
        }
        false
    }

    /// 清除全部交互态（聚焦/悬停），返回是否变化
    ///
    /// **不清 `jumper_text`**：失焦保留输入与 Input 失焦保留文本同口径。更关键的是，宿主
    /// 在派发点击前会先统一失焦（`clear_base_layer_focus_and_hover`），若这里把缓存清掉，
    /// 点「Go」时输入已丢失、永远解析为空 —— 表现为 Go 点了没任何反应。
    /// 文本的清理只交给提交（Go / Enter）与取消（Esc）两处。
    pub fn clear_interaction(&mut self) -> bool {
        let mut changed = false;
        if self.hover_idx.take().is_some() {
            changed = true;
        }
        if std::mem::take(&mut self.jumper_focused) {
            changed = true;
        }
        changed
    }

    /// 当前状态快照
    pub fn snapshot(&self) -> PgSnapshot {
        PgSnapshot { current: self.current, page_size: self.page_size, total: self.total }
    }

    /// 调用方派发事件后确认快照已同步
    pub fn commit_snapshot(&mut self) {
        self.last_snapshot = self.snapshot();
    }

    /// 快照是否相对上次派发发生了变化（页码或每页条数）
    pub fn snapshot_diff(&self) -> Option<PgSnapshot> {
        let now = self.snapshot();
        if now != self.last_snapshot {
            Some(now)
        } else {
            None
        }
    }

    pub fn is_jumper_focused(&self) -> bool {
        self.jumper_focused
    }

    /// 每页条数下拉当前是否处于展开态（且下拉模式启用）——供 registry 点外收起/Overlay 命中判定
    pub fn is_size_expanded(&self) -> bool {
        self.size_dropdown && self.show_size && !self.page_size_options.is_empty() && self.size_expanded
    }

    /// 收起每页条数下拉，返回是否发生变化
    pub fn collapse_size_dropdown(&mut self) -> bool {
        if self.size_expanded {
            self.size_expanded = false;
            // 定锚与展开态同生命周期：不留旧矩形，否则下次展开会复用一份已过期的屏幕坐标
            self.size_panel_placed = None;
            true
        } else {
            false
        }
    }

    /// 触发按钮矩形（content 坐标）：从 elements() 里取 SizeOption，命中/几何口径一致
    fn size_toggle_rect(&self) -> Option<(f32, f32, f32, f32)> {
        self.elements()
            .iter()
            .find(|e| matches!(e.kind, PgCell::SizeOption(_)))
            .map(|e| (e.x, e.y, e.w, e.h))
    }

    /// 按给定视口算定面板几何（**屏幕坐标**）：`(x, y, w, h, item_h)`
    ///
    /// 旧实现恒把面板锚在触发按钮**下沿**，既不看窗口下缘也不看父容器。
    /// 而「表格 + 分页条」的标配排版里分页条就贴在客户区底部 ⇒ 面板（4 项 ≈ 120px）整块掉到屏外，
    /// 点开只见按钮变箭头、选项一条也看不见，等于这个入口是坏的。
    ///
    /// 现在：下方放不下而上方放得下 → 翻到按钮上沿之上；上下都不够（窗口被压得很矮）→
    /// 夹取进视口（宁可盖住按钮也要让选项可见可点）；x 同理按视口右缘夹取，避免窄窗裁掉选项文字。
    fn size_panel_rect_in(&self, viewport: Option<(f32, f32)>) -> (f32, f32, f32, f32, f32) {
        let (tx, ty, tw, th) = self.size_toggle_rect().unwrap_or((self.x, self.y, 96.0, CARD_H));
        let screen_ty = ty - self.scroll_offset;
        let n = self.page_size_options.len().max(1) as f32;
        let panel_w = tw.max(96.0);
        let panel_h = SIZE_PAD * 2.0 + n * SIZE_ITEM_H;
        let mut panel_x = tx;
        let mut panel_y = screen_ty + th + SIZE_GAP;

        if let Some((vr, vb)) = viewport {
            let above = screen_ty - SIZE_GAP - panel_h;
            // 下方不足且上方更宽 → 上翻；上方也放不下时先留在下方，再由下面的夹取统一收边
            if panel_y + panel_h > vb && above >= 0.0 {
                panel_y = above;
            }
            if panel_y + panel_h > vb {
                panel_y = (vb - panel_h).max(0.0);
            }
            if panel_x + panel_w > vr {
                panel_x = (vr - panel_w).max(0.0);
            }
        }
        (panel_x, panel_y, panel_w, panel_h, SIZE_ITEM_H)
    }

    /// 下拉列表面板几何（**屏幕坐标**）：(x, y, w, h, item_h)
    ///
    /// 面板定锚在触发按钮正下方；内部件按 scroll_offset 把 content 坐标折算成屏幕坐标，
    /// 与 Select/DatePicker 的 Overlay 定锚口径一致（面板不随内容滚动）。
    ///
    /// 展开中（已定锚）直接返回注册时算好的那份：翻转只在注册那一刻算一次，之后
    /// 绘制/命中/脏区三处复用同一矩形（见 `Pagination::size_panel_placed`）。
    pub fn size_panel_geom(&self) -> (f32, f32, f32, f32, f32) {
        if let Some((px, py, pw, ph)) = self.size_panel_placed {
            return (px, py, pw, ph, SIZE_ITEM_H);
        }
        self.size_panel_rect_in(None)
    }

    /// 命中下拉面板中的某个条数值（屏幕坐标），越界或未落在面板返回 None
    fn size_item_at(&self, mx: f32, my: f32) -> Option<usize> {
        let (px, py, pw, ph, ih) = self.size_panel_geom();
        if mx < px || mx > px + pw || my < py || my > py + ph {
            return None;
        }
        let rel = my - py - SIZE_PAD;
        if rel < 0.0 {
            return None;
        }
        let idx = (rel / ih) as usize;
        self.page_size_options.get(idx).copied()
    }

    /// 处理下拉浮层内的点击（屏幕坐标）：命中条选项则切换 page_size 并夹取当前页，随后收起。
    /// 调用方以 snapshot diff 判定是否派发 @sizechange/@change。
    pub fn handle_overlay_click(&mut self, mx: f32, my: f32) {
        if let Some(s) = self.size_item_at(mx, my)
            && s != self.page_size && s > 0 {
                self.page_size = s;
                self.clamp_current();
            }
        self.collapse_size_dropdown();
    }

    /// 创建每页条数下拉浮层的 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id
    ///
    /// `win_w`/`win_h` 是浮层所在视口的逻辑宽高（传 0 = 未知），据此做上下翻转与右/下缘夹取，
    /// 并把算定的矩形钉进 `Pagination::size_panel_placed`，使面板后续的绘制与命中沿用同一份
    /// 几何。
    pub fn create_overlay_entry(&mut self, source_id: u64, win_w: f32, win_h: f32) -> OverlayEntry {
        let (px, py, pw, ph, ih) = self.size_panel_rect_in(overlay_viewport(win_w, win_h));
        self.size_panel_placed = Some((px, py, pw, ph));
        let pad = SIZE_PAD;
        // 渲染所需状态快照（面板内容确定，无动态 hover，避免重注册）
        let options = self.page_size_options.clone();
        let current = self.page_size;
        let bounds = (px, py, pw, ph);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                Pagination::render_size_panel(RenderSizePanelArgs { render, px, py, pw, ph, pad, ih, options: &options, current });
            });
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                mx >= px && mx <= px + pw && my >= py && my <= py + ph
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染每页条数下拉面板（Overlay 层，屏幕坐标）：圆角背景 + 边框 + 逐行选项，当前项高亮
    fn render_size_panel(args: RenderSizePanelArgs<'_>) {
    let RenderSizePanelArgs { render, px, py, pw, ph, pad, ih, options, current } = args;
        let theme = crate::theme::get_theme();
        let pc = PgColors::resolve();

        // 面板底板 + 边框（取整对齐像素，边框恒占 1 个整像素，与触发按钮同一种画法）
        let (bx, by, bw, bh) = pixel_rect(px, py, pw, ph);
        draw_outlined_rect(DrawOutlinedRectArgs { render, x: bx, y: by, w: bw, h: bh, radius: 4.0, fill: pc.surface, border: pc.border });

        // 逐行选项
        let mut ry = by as f32 + pad;
        for &s in options {
            let active = s == current;
            let (bg, fg) = if active {
                (pc.primary, pc.on_primary)
            } else {
                (pc.surface, pc.text)
            };
            if active {
                let (rx, ry0, rw, rh) = pixel_rect(bx as f32 + 2.0, ry, (bw as f32 - 4.0).max(1.0), ih);
                let rdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(rx, ry0, rw, rh), rdraw)));
            }
            let label = format!("{}条/页", s);
            // 同上：真实字宽居中，不用估算（估算偏差会让选项文字偏离面板中线）
            let tw = render.get_text_width(&label, FONT);
            let tx = (bx as f32 + (bw as f32 - tw) / 2.0).round() as i32;
            let ty = (ry + (ih - FONT) / 2.0).round() as i32;
            let text = Text::new(tx, ty, label)
                .with_font(Font::new(theme.font_family.clone(), FONT));
            let tdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
            render.draw_shape(Shape::Text(ShapeAttr(text, tdraw)));
            ry += ih;
        }
    }

    fn is_point_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }
}

impl Clickable for Pagination {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        self.apply_click(mx, my)
    }

    fn handle_mouse_release(&mut self) {}

    fn is_pressed(&self) -> bool {
        false
    }
}

impl Hoverable for Pagination {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.handle_move(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.hover_idx.is_some()
    }
}

impl Pagination {
    pub fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let pc = PgColors::resolve();

        // 先用不透明背景填充自身区域，清除旧内容（避免增量渲染残影）
        // 矩形取整对齐像素：宽度/坐标可能是小数，直接截断会在右/下缘留下 1px 未清除的旧像素
        let (bx, by, bw, bh) = pixel_rect(self.x, self.y, self.width, self.height);
        let bg_color = self.background_color.unwrap_or(theme.background_color);
        let bg_draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(bx, by, bw, bh),
            bg_draw,
        )));

        let els = self.elements();
        for (i, e) in els.iter().enumerate() {
            let hovered = self.hover_idx == Some(i);

            // 纯展示文本（总条数 / 跳转至 标签）
            if e.plain {
                let text = Text::new(e.x.round() as i32, (e.y + (e.h - FONT) / 2.0).round() as i32, e.text.clone())
                    .with_font(Font::new(theme.font_family.clone(), FONT));
                let draw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pc.text)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw)));
                continue;
            }

            let is_box = matches!(e.kind, PgCell::JumperBox);
            let jumper_active = is_box && self.jumper_focused;
            // 跳转输入框显示实时缓存文本，其余元素显示布局阶段确定的文本
            let mut display_text = if is_box { self.jumper_text.clone() } else { e.text.clone() };
            // 每页条数折叠按钮的文字尾部 ▾ 是排版/断言用的占位符，不交给字体绘制
            // （U+25BE 在 web 字体下缺字成方框）；改为在按钮右缘画几何箭头。
            let show_size_arrow = matches!(e.kind, PgCell::SizeOption(_)) && self.size_dropdown;
            if show_size_arrow
                && let Some(stripped) = display_text.strip_suffix(" ▾") {
                    display_text = stripped.to_string();
                }

            // 状态色：禁用 > 选中 > 悬停/聚焦 > 常规；强调色全部来自皮肤 token，
            // 换肤后无需重建分页 widget 即随皮肤变色。
            let (border_color, tcolor, fill) = if e.disabled {
                (pc.border, pc.disabled, pc.surface)
            } else if e.active {
                (pc.primary, pc.on_primary, pc.primary)
            } else if hovered || jumper_active {
                (pc.primary_border, pc.primary, pc.primary_light)
            } else {
                (pc.border, pc.text, pc.surface)
            };

            let (x, y, w, h) = pixel_rect(e.x, e.y, e.w, e.h);
            draw_outlined_rect(DrawOutlinedRectArgs { render, x, y, w, h, radius: 4.0, fill, border: border_color });

            // 卡片文本水平/垂直居中：宽度用渲染器的真实字宽测量（`estimate_text_width` 按
            // CJK 1.0em / ASCII 0.6em 粗估，与真实字宽可差好几像素，直接拿它居中会让文字
            // 偏离卡片中心、贴着某侧边框，视觉上发“糊”）。命中区仍用估算，二者不互相影响。
            if !display_text.is_empty() || jumper_active {
                let tw = render.get_text_width(&display_text, FONT);
                let tx = (e.x + ((e.w - tw) / 2.0).max(2.0)).round() as i32;
                let ty = (e.y + (e.h - FONT) / 2.0).round() as i32;
                let text = Text::new(tx, ty, display_text)
                    .with_font(Font::new(theme.font_family.clone(), FONT));
                let tdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tcolor)));
                render.draw_shape(Shape::Text(ShapeAttr(text, tdraw)));

                if show_size_arrow {
                    crate::common::icon_draw::draw_chevron(crate::common::icon_draw::DrawChevronArgs { render, cx: e.x + e.w - 12.0, cy: e.y + e.h / 2.0, half_w: 3.0, half_h: 3.0, w: 1.6, color: tcolor, dir: if self.size_expanded { b'u' } else { b'd' } });
                }

                // 聚焦光标（输入文本后绘制竖线）
                if jumper_active {
                    let cx = (e.x + ((e.w + tw) / 2.0).round() + 1.0).round() as i32;
                    let cursor = Rectangle::new(cx, (e.y + 6.0).round() as i32, 1, (e.h - 12.0).round() as i32);
                    let cdraw = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(pc.primary)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cursor, cdraw)));
                }
            }
        }
    }
}

/// （真机走查发现）：Pagination 的运行期态快照载荷。
///
/// 三个值都是「业务命令式写进去、DSL 与模型里都没有」的态：总条数取后端 `total_size`、
/// 页码与每页条数取业务自己的分页状态。不搬则整树重建（resize / 动态建窗的二次构建）后
/// 新实例回到 DSL 初值，表现为「表格有行但分页条只剩第 1 页 / 总条数不对」。
///
/// 逐项 `Option`：已写 `{{}}` 绑定的那一项归模型所有，不认领（否则回注会用旧值盖掉绑定重放的新值）。
pub struct PaginationRuntimeState {
    /// 总条数（DSL `total`）
    pub total: Option<usize>,
    /// 每页条数（DSL `page-size`）
    pub page_size: Option<usize>,
    /// 当前页码（DSL `current`）
    pub current: Option<usize>,
}

impl Widget for Pagination {
    fn render(&self, render: &mut dyn Render) {
        Pagination::render(self, render);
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

    // =====  运行期态自述：命令式分页态跨整树重建存活 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let unbound = |name: &str| !bound_attrs.iter().any(|a| a == name);
        // 三项都是裸 `usize`（`#[bind(skip)]`，DSL 初值也烘在里面），不像 Table 的 `sort_column`
        // 那样自带 `Option` 可 `.filter`：未绑定即认领当前值。回注到同一份 DSL 的新实例时，
        // 「从未被命令式写过」的件搬的就是它自己的初值，幂等无害。
        let state = PaginationRuntimeState {
            total: unbound("total").then_some(self.total),
            page_size: unbound("page-size").then_some(self.page_size),
            current: unbound("current").then_some(self.current),
        };
        if state.total.is_none() && state.page_size.is_none() && state.current.is_none() {
            return None;
        }
        Some(Box::new(state))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<PaginationRuntimeState>() else { return };
        // 先总数与每页条数、再页码：`clamp_current` 要拿得到最终页数才能把越界页码夹对
        //（只搬页码不搬总数时，第 2 页会被 DSL 初值算出的页数夹回第 1 页）。
        if let Some(v) = st.total {
            self.total = v;
        }
        if let Some(v) = st.page_size
            && v > 0 {
                self.page_size = v;
            }
        if let Some(v) = st.current {
            self.current = v;
        }
        self.clamp_current();
        // 回注不是用户交互：同步事件 diff 基准，不让重建后的第一次点击拿 DSL 初值当「变更前」
        // 而多派一次 @change/@sizechange（与 [`Pagination::commit_snapshot`] 的语义一致）。
        self.commit_snapshot();
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // total/page-size/current 变更后需夹取当前页；page-size-options 需逗号解析——均手动处理
        match attr_name {
            "total" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.total = v;
                    self.clamp_current();
                }
                return;
            }
            "page-size" => {
                if let Ok(v) = value.parse::<usize>()
                    && v > 0 {
                        self.page_size = v;
                        self.clamp_current();
                        self.reconcile_page_size_options();
                    }
                return;
            }
            "current" => {
                if let Ok(v) = value.parse::<usize>() {
                    self.current = v;
                    self.clamp_current();
                }
                return;
            }
            "pager-count" | "max-buttons" => {
                // 页码区槽位数：存原值，夹取与奇偶取整交给 effective_slot_count
                if let Ok(v) = value.parse::<usize>() {
                    self.pager_count = v;
                }
                return;
            }
            "page-size-options" => {
                // 逗号分隔，如 "10,20,50,100"
                let opts: Vec<usize> = value.split(',')
                    .filter_map(|s| s.trim().parse::<usize>().ok())
                    .filter(|s| *s > 0)
                    .collect();
                if !opts.is_empty() {
                    self.page_size_options = opts;
                    self.reconcile_page_size_options();
                }
                return;
            }
            "size-mode" | "page-size-mode" | "size-dropdown" => {
                // 每页条数选择器形式：dropdown/select=下拉浮层（默认），chips/inline=内联 chips
                match value.trim().to_lowercase().as_str() {
                    "chips" | "inline" | "buttons" | "false" => self.size_dropdown = false,
                    _ => self.size_dropdown = true,
                }
                self.size_expanded = false;
                return;
            }
            "background-color" => {
                // 自身区域底色：解析失败保持原值，不静默塌成黑色（与其余组件的色值口径一致）
                if let Ok(color) = Color::parse(value.trim()) {
                    self.background_color = Some(color);
                }
                return;
            }
            "h-align" | "h_align" => {
                // 只认 right；left/空/拼写错误都回落历史左对齐（与 Button/Label 的容错口径一致）。
                self.h_align = if value.trim().eq_ignore_ascii_case("right") { "right".to_string() } else { String::new() };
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

impl crate::component::widget::widget_trait::Clickable for Pagination {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(test)]
include!("../../../core_tests/component/widget/pagination.rs");
