//! 分隔器控件模块
//! 提供可拖拽的分隔条，用于分隔两个可视区域

/// `flow_horizontal` 的参数包，避免长参数列表。
/// `flow_vertical` 的参数包，避免长参数列表。
pub struct FlowVerticalArgs<'a> {
    pub container: &'a Component,
    pub kids: &'a [Component],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub space: f32,
}

pub struct FlowHorizontalArgs<'a> {
    pub container: &'a Component,
    pub kids: &'a [Component],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub space: f32,
}

use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::Widget;
use crate::component::widget::widget_trait::WidgetPtr;
// 面板/容器子件各自的 `opacity` 独立生效（子件不进主注册表，只能按 id 取全局唯一真源）
use crate::component::widget::widget_trait::render_child_in_alpha;
use crate::event::event::{Event, EventType};
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

/// 容器化子件条目（S1）：Splitter 内部持有、不参与主布局引擎，
/// 按所属面板 (0=左/上, 1=右/下) 竖排堆叠。镜像 Dialog 的 `DialogChild`，
/// 仅把「绝对基准坐标」换成「按当前面板矩形重算」，以支持拖拽实时重排。
/// Path A：几何由 `relayout` 从 `panel_roots` 递归流式计算，不再缓存 h_fixed/weight。
pub struct SplitterChild {
    /// 子组件实例
    pub widget: WidgetPtr,
    /// 子组件 component.id（事件源 id，供 callback_handlers / 数据绑定按 id 命中）
    pub id: u64,
    /// 模板上声明的 DSL `id:` 字符串（无则空串）。
    /// 面板子件不进主注册表，按 id 寻址只能靠宿主自持这份明细
    /// （见 [`Widget::inner_dsl_entries`]）；直接取模板属性而非 `Widget::dsl_id()`，
    /// 故任何 tag 写了 `id:` 即可命中。
    pub dsl_id: String,
    /// 组件标签（供 downcast 分发）
    pub tag: String,
    /// `@click` 处理器名（内部 Button 点击时以事件 value 冒泡）
    pub click_handler: Option<String>,
    /// 所属面板索引（0=左/上，1=右/下）
    pub panel: usize,
}

/// Path A 容器条目：布局容器（VLayout/HLayout/Box/BoxLayout）在展平时生成的独立 Widget，
/// 只参与 `render_full` 背景绘制，不进 `self.children`（避免 hit_content_child 抢命中）。
pub struct ContainerWidget {
    /// 容器 Widget 实例（仅用于背景渲染）
    pub widget: WidgetPtr,
    /// 容器 component.id
    pub id: u64,
    /// 模板上声明的 DSL `id:` 字符串（无则空串），供容器本身按 id 命址。
    pub dsl_id: String,
    /// 容器 tag
    pub tag: String,
    /// 所属面板索引
    pub panel: usize,
}

/// 分隔方向
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SplitDirection {
    /// 水平分隔（左右布局，分隔条垂直，可左右拖拽）
    Horizontal,
    /// 垂直分隔（上下布局，分隔条水平，可上下拖拽）
    Vertical,
}

/// 折叠侧：相对某条的两个面板——`Prev` = 条左/上侧面板，`Next` = 条右/下侧面板。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CollapseSide {
    /// 靠主轴起点一侧的面板（水平布局=左，垂直布局=上）
    Prev,
    /// 靠主轴终点一侧的面板（水平布局=右，垂直布局=下）
    Next,
}

#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Splitter {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 分隔方向（枚举类型，派生宏自动跳过，由 set_attr 手工解析）
    pub direction: SplitDirection,
    /// 分隔条位置（比例 0.0~1.0）；需按 min/max 夹取，不走字段宏，由 set_attr 手动处理
    #[bind(skip)]
    pub split_ratio: f32,
    /// 分隔条宽度/高度
    pub bar_thickness: f32,
    /// 是否正在拖拽
    #[bind(skip)]
    pub is_dragging: bool,
    /// 鼠标是否悬停在分隔条上
    #[bind(skip)]
    pub is_hovered: bool,
    /// 左/上面板最小比例
    #[bind(skip)]
    pub min_ratio: f32,
    /// 右/下面板最小比例
    #[bind(skip)]
    pub max_ratio: f32,
    /// 面板底色覆写（DSL `background-color`）；None 时走主题 `surface_color` 派生。
    /// 经 BindableWidget 派生宏自动绑定（支持纯色/渐变）。
    pub background_color: Option<ColorStyle>,
    /// 分隔条颜色覆写（DSL `bar-color`）；None 时走主题 `border_color` 派生。
    pub bar_color: Option<Color>,
    /// 容器化子件（S1）：内部持有，不进主 `WidgetRegistry`，由 Splitter 自行渲染/下钻。
    #[bind(skip)]
    pub children: Vec<SplitterChild>,
    /// Path A：逐面板 DSL 根树（供 relayout 递归流式计算几何）
    #[bind(skip)]
    pub panel_roots: Vec<Vec<Component>>,
    /// Path A·G1b：逐面板**宿主声明**（只含属性表的影子节点）。
    /// 隐式竖排（面板内多子、或单子非布局容器）没有独立容器 DSL 节点可取，
    /// 容器级 `gravity`/`justify-content` 就落在宿主上：有 `SplitterPanel` 时是它自己，
    /// 隐式面板时是那个直接子件自身。缺失时为「无任何声明」的空节点 ⇒ 分布/对齐
    /// 回落到子件声明与缺省档，行为与接入前逐位一致。
    #[bind(skip)]
    pub panel_hosts: Vec<Component>,
    /// Path A：布局容器（只画背景、不参与命中）
    #[bind(skip)]
    pub containers: Vec<ContainerWidget>,
    /// 面板子件中声明了 `draggable` / `drop-target` 的 DnD 能力位 `(id, draggable, drop_target)`。
    /// 汇总嵌套 Splitter 子项，供拖拽总线 `host_dnd_child_caps` 坐标命中（表头拖拽换列序等）。
    #[bind(skip)]
    pub content_dnd_caps: Vec<(u64, bool, bool)>,
    /// 当前聚焦的文本子件（Input/TextArea 打字/按键转发目标）
    #[bind(skip)]
    focused_child: Option<WidgetPtr>,
    /// 子件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    #[bind(skip)]
    pending_events: Vec<Event>,
    /// advice #44：面板内 Select 展开/收起冒泡的 Overlay 注册/注销请求（同 ScrollView/Tab 口径）。
    #[bind(skip)]
    pending_overlay: Vec<crate::component::widget::scrollview::InnerSelectOverlayReq>,
    /// Overlay 贴底上翻所需的窗口逻辑视口（由 registry 在按下时同步）。
    #[bind(skip)]
    pub viewport_width: f32,
    #[bind(skip)]
    pub viewport_height: f32,
    /// S2 多面板：面板总数（>=2 才有分隔条），= 分隔条数 + 1。
    #[bind(skip)]
    pub panel_count: usize,
    /// S2 多面板：几何真源——各分隔条中心在主轴上的比例位置（长度 = panel_count-1），
    /// 沿主轴单调不减。二面板时 `boundaries[0]` 即旧 `split_ratio`。
    #[bind(skip)]
    pub boundaries: Vec<f32>,
    /// S2：双击复位用的默认边界快照（构建时按均分/DSL 比例初始化）。
    #[bind(skip)]
    pub default_boundaries: Vec<f32>,
    /// S2：各面板在主轴方向的最小尺寸（px），长度 = panel_count；与比例双约束取更严者。
    #[bind(skip)]
    pub panel_min_px: Vec<f32>,
    /// S2 补：逐面板登记的**两个方向** px 下限 `(min-width, min-height)`。
    /// 几何只吃其中与当前主轴一致的一项（由 `refresh_panel_min` 投影成 `panel_min_px`），
    /// 故运行期改 `direction` 时能按新主轴重解，而不是沿用构建时那个方向的值。
    #[bind(skip)]
    pub panel_min_decl: Vec<(f32, f32)>,
    /// S2：当前正在拖拽的分隔条索引（`is_dragging` 为真时有效）。
    #[bind(skip)]
    pub dragging_bar: Option<usize>,
    /// S2：当前悬停的分隔条索引（供逐条高亮）。
    #[bind(skip)]
    pub hovered_bar: Option<usize>,
    /// S2：双击检测——上次按下命中的条索引与时刻。
    #[bind(skip)]
    last_bar_press: Option<(usize, crate::common::time_compat::Instant)>,
    ///  面板折叠：是否在各分隔条上提供折叠按钮（DSL `collapsible`，默认关）。
    /// 走派生宏的 bool 绑定（静态字面量另有工厂臂显式读取——双路径铁律）。
    pub collapsible: bool,
    /// ③：逐条记录的折叠侧（`None`=未折叠），长度与 `boundaries` 对齐。
    #[bind(skip)]
    pub collapsed: Vec<Option<CollapseSide>>,
    /// ③：折叠前该条的比例快照，供展开时原样恢复（长度同 `boundaries`）。
    #[bind(skip)]
    collapse_saved: Vec<Option<f32>>,
    /// ③：悬停中的折叠按钮 `(条索引, 折叠侧)`，每轮鼠标移动重算（不靠宿主转发，故不会陈旧）。
    #[bind(skip)]
    hovered_button: Option<(usize, CollapseSide)>,
    /// ③：本轮折叠/展开产生的新比例，待宿主按其持有的 id 发 `@change` 后取走。
    #[bind(skip)]
    collapse_change: Option<f32>,
    /// 增量帧局部脏区：条/折叠按钮悬停态跃变涉及的旧/新条带矩形（绝对逻辑坐标）。
    /// 仅条带提亮时无需重绘全部面板与子件；`dirty_region_hint` 读取并清空本表。
    #[bind(skip)]
    hover_dirty_rects: std::cell::RefCell<Vec<(f32, f32, f32, f32)>>,
    /// 面板内动画子件本帧真实重绘的矩形（绝对逻辑坐标），供宿主局部增量提交。
    #[bind(skip)]
    anim_dirty_rects: std::cell::RefCell<Vec<(f32, f32, f32, f32)>>,
}

impl Splitter {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            direction: SplitDirection::Horizontal,
            split_ratio: 0.5,
            bar_thickness: 4.0,
            is_dragging: false,
            is_hovered: false,
            min_ratio: 0.1,
            max_ratio: 0.9,
            background_color: None,
            bar_color: None,
            children: Vec::new(),
            panel_roots: Vec::new(),
            panel_hosts: Vec::new(),
            containers: Vec::new(),
            content_dnd_caps: Vec::new(),
            focused_child: None,
            pending_events: Vec::new(),
            pending_overlay: Vec::new(),
            viewport_width: 0.0,
            viewport_height: 0.0,
            panel_count: 2,
            boundaries: vec![0.5],
            default_boundaries: vec![0.5],
            panel_min_px: vec![0.0, 0.0],
            panel_min_decl: Vec::new(),
            dragging_bar: None,
            hovered_bar: None,
            last_bar_press: None,
            collapsible: false,
            collapsed: vec![None],
            collapse_saved: vec![None],
            hovered_button: None,
            hover_dirty_rects: std::cell::RefCell::new(Vec::new()),
            anim_dirty_rects: std::cell::RefCell::new(Vec::new()),
            collapse_change: None,
        }
    }

    pub fn set_direction(&mut self, direction: SplitDirection) {
        if self.direction == direction {
            return;
        }
        self.direction = direction;
        // 主轴变了：面板 px 硬下限要从「双方向登记」按新主轴重解（min-width ↔ min-height），
        // 否则运行期切方向后 min-width 会被当成主轴下限继续参与 clamp。
        self.refresh_panel_min();
    }

    pub fn set_split_ratio(&mut self, ratio: f32) {
        if self.boundaries.is_empty() {
            self.split_ratio = ratio;
            return;
        }
        let v = self.clamp_bar_frac(0, ratio);
        self.boundaries[0] = v;
        self.split_ratio = v;
        self.relayout();
    }

    /// S2：回注/设置全部分隔条边界（重建状态保持用）。逐条夹取（保证不交叉、面板不小于 min px），
    /// 快照长度与实际条数不一致时只取交集部分。
    pub fn set_boundaries(&mut self, bs: &[f32]) {
        for (i, &b) in bs.iter().enumerate() {
            if i < self.boundaries.len() {
                let v = self.clamp_bar_frac(i, b);
                self.boundaries[i] = v;
            }
        }
        self.split_ratio = self.boundaries.first().copied().unwrap_or(self.split_ratio);
        self.relayout();
    }

    /// 规范化区间不变式 `lo <= hi`：即使 DSL 经 create_widget 直设 min>max，
    /// 也保证 clamp 不 panic（取两端有序对）。二面板时作为边界的全局比例约束。
    fn effective_bounds(&self) -> (f32, f32) {
        if self.min_ratio <= self.max_ratio {
            (self.min_ratio, self.max_ratio)
        } else {
            (self.max_ratio, self.min_ratio)
        }
    }

    /// 把颜色朝白色混合 `t`（0~1）以派生悬停/指示点等亮态，避免硬编码底色。
    fn lighten(c: Color, t: f32) -> Color {
        let mix = |v: u8| -> u8 { (v as f32 + (255.0 - v as f32) * t).round() as u8 };
        Color::rgba(mix(c.red), mix(c.green), mix(c.blue), c.alpha)
    }

    /// 主轴总长（水平=宽，垂直=高）。
    fn axis_len(&self) -> f32 {
        match self.direction {
            SplitDirection::Horizontal => self.width,
            SplitDirection::Vertical => self.height,
        }
    }

    /// 主轴起点。
    fn axis_start(&self) -> f32 {
        match self.direction {
            SplitDirection::Horizontal => self.x,
            SplitDirection::Vertical => self.y,
        }
    }

    /// 把鼠标坐标投影为主轴比例（0..1）。
    fn axis_frac_at(&self, mx: f32, my: f32) -> f32 {
        match self.direction {
            SplitDirection::Horizontal => ((mx - self.x) / self.width).clamp(0.0, 1.0),
            SplitDirection::Vertical => ((my - self.y) / self.height).clamp(0.0, 1.0),
        }
    }

    /// 计算第 `i` 条允许的比例区间 `[lo, hi]`（拖拽行程口径：含全局 min/max ratio）。
    fn bar_bounds(&self, i: usize) -> (f32, f32) {
        self.bounds_at(i, true)
    }

    /// 第 `i` 条的比例区间：受相邻条不交叉 + 相邻面板 min px
    /// + （二面板且单条时）全局 min/max ratio 共同约束。
    ///   `apply_ratio=false` 时不叠加最后那项——③ 折叠要把面板压到它**自己的** px 下限，
    ///   而 `min-ratio`/`max-ratio` 管的是拖拽行程，不该拦住折叠。
    fn bounds_at(&self, i: usize, apply_ratio: bool) -> (f32, f32) {
        let len = self.axis_len();
        if len <= 0.0 || i >= self.boundaries.len() {
            return (0.0, 1.0);
        }
        let t = self.bar_thickness;
        let bars = self.boundaries.len();
        let n = self.panel_count;
        let prev = if i == 0 { 0.0 } else { self.boundaries[i - 1] };
        let next = if i + 1 < bars { self.boundaries[i + 1] } else { 1.0 };
        let min_i = self.panel_min_px.get(i).copied().unwrap_or(0.0);
        let min_ip1 = self.panel_min_px.get(i + 1).copied().unwrap_or(0.0);
        let pad_lo = if i == 0 { t / 2.0 } else { t };
        let pad_hi = if i + 1 < bars { t } else { t / 2.0 };
        let mut lo = prev + (min_i + pad_lo) / len;
        let mut hi = next - (min_ip1 + pad_hi) / len;
        if n == 2 && bars == 1 && apply_ratio {
            let (mlo, mhi) = self.effective_bounds();
            lo = lo.max(mlo);
            hi = hi.min(mhi);
        }
        if hi < lo { hi = lo; }
        (lo, hi)
    }

    /// 把目标比例夹取到第 `i` 条的允许区间。
    fn clamp_bar_frac(&self, i: usize, frac: f32) -> f32 {
        let (lo, hi) = self.bar_bounds(i);
        frac.clamp(lo, hi)
    }

    /// 第 `i` 条分隔条矩形（按 `boundaries[i]`）。
    fn bar_rect_at(&self, i: usize) -> (f32, f32, f32, f32) {
        let b = self.boundaries.get(i).copied().unwrap_or(self.split_ratio);
        match self.direction {
            SplitDirection::Horizontal => {
                let bar_x = self.x + self.width * b - self.bar_thickness / 2.0;
                (bar_x, self.y, self.bar_thickness, self.height)
            }
            SplitDirection::Vertical => {
                let bar_y = self.y + self.height * b - self.bar_thickness / 2.0;
                (self.x, bar_y, self.width, self.bar_thickness)
            }
        }
    }

    // ====================  面板折叠（条上按钮） ====================

    /// 折叠按钮沿条长度方向的尺寸（px）。
    const BTN_LONG: f32 = 16.0;
    /// 折叠按钮垂直条方向的尺寸（px，盖住条厚并留出可点余量）。
    const BTN_SHORT: f32 = 12.0;

    /// ③：第 `i` 条上 `side` 侧折叠按钮的矩形（沿条长度方向分置 0.25 / 0.75 两点）。
    /// **命中与绘制同源**：调这里即两边同步，不会出现点得到却看不见（或反之）。
    pub fn collapse_rect(&self, i: usize, side: CollapseSide) -> (f32, f32, f32, f32) {
        let (bx, by, bw, bh) = self.bar_rect_at(i);
        let prev = matches!(side, CollapseSide::Prev);
        match self.direction {
            SplitDirection::Horizontal => {
                let cy = by + bh * if prev { 0.25 } else { 0.75 };
                (
                    bx + bw / 2.0 - Self::BTN_SHORT / 2.0,
                    cy - Self::BTN_LONG / 2.0,
                    Self::BTN_SHORT,
                    Self::BTN_LONG,
                )
            }
            SplitDirection::Vertical => {
                let cx = bx + bw * if prev { 0.25 } else { 0.75 };
                (
                    cx - Self::BTN_LONG / 2.0,
                    by + bh / 2.0 - Self::BTN_SHORT / 2.0,
                    Self::BTN_LONG,
                    Self::BTN_SHORT,
                )
            }
        }
    }

    /// 分隔条按下/拖拽命中的局部脏区（含指示点余量与抗锯齿外扩）。
    pub fn bar_hit_region(&self, i: usize) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = self.bar_rect_at(i);
        match self.direction {
            SplitDirection::Horizontal => (x - 1.0, y - 4.0, w + 2.0, h + 8.0),
            SplitDirection::Vertical => (x - 4.0, y - 1.0, w + 8.0, h + 2.0),
        }
    }

    /// 把分隔条（含指示点余量）或折叠按钮的矩形登记为增量脏区。
    /// 只重画旧/新条带即可完整擦除上一帧提亮并画上当前提亮，无需重绘整个 Splitter。
    fn push_hover_rects(&self, bar: Option<usize>, button: Option<(usize, CollapseSide)>) {
        let mut v = self.hover_dirty_rects.borrow_mut();
        if let Some(i) = bar {
            let (x, y, w, h) = self.bar_rect_at(i);
            // 指示点沿条长 ±6px、2px 大小，两端各留 4px；条厚两侧各留 1px 覆盖抗锯齿。
            let (px, py, pw, ph) = match self.direction {
                SplitDirection::Horizontal => (x - 1.0, y - 4.0, w + 2.0, h + 8.0),
                SplitDirection::Vertical => (x - 4.0, y - 1.0, w + 8.0, h + 2.0),
            };
            v.push((px, py, pw, ph));
        }
        if let Some((i, side)) = button {
            let (x, y, w, h) = self.collapse_rect(i, side);
            v.push((x - 1.0, y - 1.0, w + 2.0, h + 2.0));
        }
    }

    /// 面板内动画子件真实重绘时登记其布局盒，供宿主局部增量提交。
    fn push_anim_repaint_rect(&self, w: &dyn Widget) {
        let (x, y) = w.get_position();
        let (rw, rh) = w.get_size();
        if rw > 0.0 && rh > 0.0 {
            self.anim_dirty_rects.borrow_mut().push((x, y, rw, rh));
        }
    }

    /// 递归取走本层及嵌套 Splitter 的动画子件局部脏区。
    pub fn take_anim_dirty_rects(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut out = std::mem::take(&mut *self.anim_dirty_rects.borrow_mut());
        for c in &self.children {
            if let Ok(w) = c.widget.lock()
                && let Some(inner) = w.as_any().downcast_ref::<Splitter>() {
                    out.extend(inner.take_anim_dirty_rects());
                }
        }
        out
    }

    /// 递归取走本层及嵌套 Splitter 的悬停脏区（外层注册表只能看见最外层 Splitter）。
    fn take_hover_dirty_rects(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut out = std::mem::take(&mut *self.hover_dirty_rects.borrow_mut());
        out.extend(self.take_anim_dirty_rects());
        for c in &self.children {
            if let Ok(w) = c.widget.lock()
                && let Some(inner) = w.as_any().downcast_ref::<Splitter>() {
                    out.extend(inner.take_hover_dirty_rects());
                }
        }
        for c in &self.containers {
            if let Ok(w) = c.widget.lock()
                && let Some(inner) = w.as_any().downcast_ref::<Splitter>() {
                    out.extend(inner.take_hover_dirty_rects());
                }
        }
        out
    }

    /// ③：命中的折叠按钮 `(条索引, 折叠侧)`；未开 `collapsible` 时恒不命中。
    fn hit_collapse(&self, mx: f32, my: f32) -> Option<(usize, CollapseSide)> {
        if !self.collapsible {
            return None;
        }
        for i in 0..self.boundaries.len() {
            for side in [CollapseSide::Prev, CollapseSide::Next] {
                let (rx, ry, rw, rh) = self.collapse_rect(i, side);
                if mx >= rx && mx <= rx + rw && my >= ry && my <= ry + rh {
                    return Some((i, side));
                }
            }
        }
        None
    }

    /// ③：折叠到 `side` 时该条应落到的比例——取**不含 ratio 约束**的区间端点，
    /// 即把那一侧面板压到它自己的 `min-width`/`min-height` 下限（未声明则为 0，条贴容器边缘）。
    fn collapse_frac(&self, i: usize, side: CollapseSide) -> f32 {
        let (lo, hi) = self.bounds_at(i, false);
        match side {
            CollapseSide::Prev => lo,
            CollapseSide::Next => hi,
        }
    }

    /// ③：第 `i` 条当前的折叠侧（`None`=未折叠）。
    pub fn collapsed_side(&self, i: usize) -> Option<CollapseSide> {
        self.collapsed.get(i).copied().flatten()
    }

    /// ③：切换第 `i` 条 `side` 侧面板的折叠/展开。
    /// 折叠前记下当前比例快照（从另一侧切过来时沿用更早的快照，不丢原始位置）；
    /// 展开回到快照，无快照（如重建后只回注了边界）时回落到默认边界。
    /// 返回是否发生几何变化；变化同时登记 `collapse_change` 供宿主发 `@change`。
    pub fn toggle_collapse(&mut self, i: usize, side: CollapseSide) -> bool {
        if i >= self.boundaries.len() {
            return false;
        }
        let cur = self.collapsed_side(i);
        let target = if cur == Some(side) {
            // 已折叠该侧 → 展开，回到折叠前的比例（仍按拖拽口径夹取）
            let saved = self
                .collapse_saved
                .get(i)
                .copied()
                .flatten()
                .or_else(|| self.default_boundaries.get(i).copied())
                .unwrap_or(self.boundaries[i]);
            let v = self.clamp_bar_frac(i, saved);
            if let Some(slot) = self.collapsed.get_mut(i) {
                *slot = None;
            }
            if let Some(slot) = self.collapse_saved.get_mut(i) {
                *slot = None;
            }
            v
        } else {
            if cur.is_none()
                && let Some(slot) = self.collapse_saved.get_mut(i) {
                    *slot = Some(self.boundaries[i]);
                }
            let v = self.collapse_frac(i, side);
            if let Some(slot) = self.collapsed.get_mut(i) {
                *slot = Some(side);
            }
            v
        };
        self.boundaries[i] = target;
        self.split_ratio = target;
        self.collapse_change = Some(target);
        self.relayout();
        true
    }

    /// ③：取出并清除本轮折叠/展开产生的新比例。
    /// Splitter 不自持 component.id，事件源 id 由**知道该 id 的宿主**提供（顶层由 registry、
    /// 嵌套/页内/内容区由父宿主用子件 id），与条拖拽的 `@change` 同一口径。
    pub fn take_collapse_change(&mut self) -> Option<f32> {
        self.collapse_change.take()
    }

    /// 第 `j` 个面板的内容矩形（位于相邻两分隔条之间，靠条一侧各收缩半个条宽）。
    pub fn panel_rect(&self, j: usize) -> (f32, f32, f32, f32) {
        let s = self.axis_start();
        let len = self.axis_len();
        let n = self.panel_count.max(1);
        if j >= n {
            return match self.direction {
                SplitDirection::Horizontal => (self.x, self.y, 0.0, self.height),
                SplitDirection::Vertical => (self.x, self.y, self.width, 0.0),
            };
        }
        let lo_frac = if j == 0 { 0.0 } else { self.boundaries.get(j - 1).copied().unwrap_or(0.0) };
        let hi_frac = if j + 1 >= n { 1.0 } else { self.boundaries.get(j).copied().unwrap_or(1.0) };
        let t = self.bar_thickness;
        let mut a = s + len * lo_frac;
        let mut b = s + len * hi_frac;
        if j > 0 { a += t / 2.0; }
        if j + 1 < n { b -= t / 2.0; }
        let span = (b - a).max(0.0);
        match self.direction {
            SplitDirection::Horizontal => (a, self.y, span, self.height),
            SplitDirection::Vertical => (self.x, a, self.width, span),
        }
    }

    /// 左/上面板矩形（等价 `panel_rect(0)`，保留旧名供测试/registry）。
    pub fn first_panel_rect(&self) -> (f32, f32, f32, f32) { self.panel_rect(0) }

    /// 右/下面板矩形（等价 `panel_rect(1)`）。
    pub fn second_panel_rect(&self) -> (f32, f32, f32, f32) { self.panel_rect(1) }

    /// 命中的分隔条索引（扩大 4px 检测域，方便拖拽）。
    fn hit_bar(&self, mx: f32, my: f32) -> Option<usize> {
        let expand = 4.0;
        for i in 0..self.boundaries.len() {
            let (bx, by, bw, bh) = self.bar_rect_at(i);
            if mx >= bx - expand && mx <= bx + bw + expand
                && my >= by - expand && my <= by + bh + expand {
                return Some(i);
            }
        }
        None
    }

    /// 拖拽续传：把当前拖拽条跟到鼠标主轴投影（按 `bar_bounds` 夹取）。
    fn update_ratio_from_position(&mut self, mx: f32, my: f32) {
        let i = match self.dragging_bar { Some(i) => i, None => return };
        if i >= self.boundaries.len() { return; }
        let frac = self.axis_frac_at(mx, my);
        let v = self.clamp_bar_frac(i, frac);
        self.boundaries[i] = v;
        self.split_ratio = v;
        // ③：拖走已折叠的条 = 用户主动展开，折叠标志随之清除（箭头不再指反）
        if self.collapsed_side(i).is_some() {
            if let Some(slot) = self.collapsed.get_mut(i) { *slot = None; }
            if let Some(slot) = self.collapse_saved.get_mut(i) { *slot = None; }
        }
        self.relayout();
    }

    // ==================== S1 容器化：子件构建 / 重排 / 下钻 / 冒泡 ====================

    /// 由 DSL 子节点构建面板子件（S2 支持 N 个面板）。Path A 递归展平嵌套布局：
    ///
    /// - 存在 `SplitterPanel` 子标签：按出现顺序映射到面板 0/1/…，其子件为该面板内容；
    /// - 否则隐式：每个直接子件各占一个面板（保留完整子树结构）。
    ///   每面板可带 `min-width`（水平）/`min-height`（垂直）px 下限。
    ///   布局容器展平到 `self.containers`（画背景）；叶子展平到 `self.children`（命中/交互）。
    ///   `relayout` 每次拖拽/尺寸变化按面板矩形在 DSL 树上递归重跑盒布局。
    pub fn build_children(&mut self, kids: &[Component]) {
        self.children.clear();
        self.containers.clear();
        self.panel_roots.clear();
        self.panel_hosts.clear();
        // (面板索引, 该面板承载子件, 双方向 px 下限 `(min-width, min-height)`, 宿主声明影子节点)
        type PanelPlan = (usize, Vec<Component>, (f32, f32), Component);
        let mut plan: Vec<PanelPlan> = Vec::new();
        let has_panel = kids.iter().any(|k| k.tag == "SplitterPanel");
        if has_panel {
            let mut pi = 0usize;
            for k in kids {
                if k.tag == "SplitterPanel" {
                    plan.push((pi, k.children.clone(), Self::read_panel_min_both(k), Self::host_decl(k)));
                    pi += 1;
                }
            }
        } else {
            for (i, k) in kids.iter().enumerate() {
                // Path A：保留完整子树结构（不再展平 layout container）
                // 隐式面板的宿主就是该子件自己（它同时是面板与内容根）
                plan.push((i, vec![k.clone()], Self::read_panel_min_both(k), Self::host_decl(k)));
            }
        }
        self.panel_count = plan.len().max(2);
        self.panel_min_decl = vec![(0.0, 0.0); self.panel_count];
        for &(pi, _, mp, _) in &plan {
            if pi < self.panel_count {
                self.panel_min_decl[pi] = mp;
            }
        }
        self.init_boundaries();
        self.refresh_panel_min();
        // 存储每面板 DSL 根树，供 relayout 递归流式计算
        self.panel_roots = vec![Vec::new(); self.panel_count];
        self.panel_hosts = vec![Component::new(String::new()); self.panel_count];
        for (panel, hosted, _, host) in plan {
            if panel < self.panel_count {
                self.panel_roots[panel] = hosted.clone();
                self.panel_hosts[panel] = host;
            }
            for c in &hosted {
                self.create_flow(c, panel);
            }
        }
        self.relayout();
    }

    /// 取**容器级声明**做成宿主影子节点：分布/对齐只看属性表、不看子树，
    /// 故只克隆属性，避免把整棵面板子树复制一遍（`panel_roots` 已各存一份）。
    fn host_decl(node: &Component) -> Component {
        let mut c = Component::new(node.tag.clone());
        c.attributes.clone_from(&node.attributes);
        c
    }

    /// 依据面板数（重）初始化分隔条边界：长度不符则按均分重置；一致则保留现值
    /// （以维持 `create_widget` 先 `set_split_ratio` 设定的 DSL 比例）。默认快照同步刷新供双击复位。
    fn init_boundaries(&mut self) {
        let n = self.panel_count;
        let want = n.saturating_sub(1);
        if self.boundaries.len() != want {
            self.boundaries = if want > 0 {
                (1..n).map(|i| i as f32 / n as f32).collect()
            } else {
                Vec::new()
            };
            self.split_ratio = self.boundaries.first().copied().unwrap_or(0.5);
        }
        self.default_boundaries = self.boundaries.clone();
        self.panel_min_px.resize(self.panel_count, 0.0);
        // ③：折叠态与快照按条数对齐（多了丢弃、少了补 None），重建面板数变化时不越界
        self.collapsed.resize(want, None);
        self.collapsed.truncate(want);
        self.collapse_saved.resize(want, None);
        self.collapse_saved.truncate(want);
    }

    /// 读取 SplitterPanel/子件在**两个方向**上的 px 下限 `(min-width, min-height)`。
    /// 两个方向都留档（`panel_min_decl`），供 `refresh_panel_min` 按当前主轴投影。
    fn read_panel_min_both(c: &Component) -> (f32, f32) {
        (
            Self::attr_px(c, "min-width").unwrap_or(0.0),
            Self::attr_px(c, "min-height").unwrap_or(0.0),
        )
    }

    /// 按当前 `direction` 从 `panel_min_decl` 重算主轴 px 下限 `panel_min_px`。
    /// 构建期与运行期改方向都走这里（单一口径）。
    fn refresh_panel_min(&mut self) {
        let horizontal = matches!(self.direction, SplitDirection::Horizontal);
        let mut mins: Vec<f32> = self.panel_min_decl.iter()
            .map(|(w, h)| if horizontal { *w } else { *h })
            .collect();
        mins.resize(self.panel_count, 0.0);
        self.panel_min_px = mins;
    }

    /// 创建单个叶子子件（尺寸由 `relayout` 按面板重算）。
    fn create_and_push(&mut self, c: &Component, panel: usize) {
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;
        // 先给一个占位矩形，稍后 relayout 会按当前面板矩形重定位置/尺寸。
        let layout = LayoutResult {
            id: c.id,
            name: c.tag.clone(),
            x: self.x, y: self.y, width: self.width, height: self.height,
            children: Vec::new(),
        };
        if let Some(widget) = create_widget(c, &layout, 1.0) {
            let click_handler = match c.attributes.get("@click") {
                Some(AttrValue::String(s)) => Some(s.clone()),
                _ => None,
            };
            // §86 第1项同口径：面板子件不进主注册表，需把 DnD 能力位报给拖拽总线，
            // 否则 Table 的 `draggable: true`（表头拖列换序）无法在坐标命中阶段被找到。
            let truthy = |k: &str| match c.attributes.get(k) {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => matches!(s.as_str(), "true" | "1" | "on"),
                _ => false,
            };
            let dr = truthy("draggable");
            let dt = dr || truthy("drop-target");
            if dr || dt {
                self.content_dnd_caps.push((c.id, dr, dt));
            }
            // 嵌套 Splitter 内层子件的 DnD 能力一并向上合并（建内层时已递归完成）。
            if let Ok(inner) = widget.lock() {
                self.content_dnd_caps.extend_from_slice(inner.host_dnd_child_caps());
            }
            self.children.push(SplitterChild {
                widget,
                id: c.id,
                dsl_id: crate::component::widget::widget_trait::component_dsl_id(c).unwrap_or_default(),
                tag: c.tag.clone(),
                click_handler,
                panel,
            });
        }
    }

    /// Path A：递归展平 DSL 子树。容器 → 建 Layout widget 进 self.containers + 递归子件；
    /// 叶子 → create_and_push 进 self.children。布局信息完全由 relayout 在面板矩形上重跑。
    fn create_flow(&mut self, c: &Component, panel: usize) {
        // hidden 子树：不建 widget、不递归——与 Dialog/Drawer/FloatLayout 的 emit_subtree 同口径。
        // 若在此建了却不在 relayout 里落位，hidden 子件会停留在占位矩形（整面板大小）上被画出来。
        if layout_util::is_hidden(c) {
            return;
        }
        if Self::is_layout_container(&c.tag) {
            // 容器：创建 Layout widget（只用于背景绘制）
            use crate::component::widget::widget_trait::create_widget;
            use huiyu_gui_ui::tree::locate::LayoutResult;
            let layout = LayoutResult {
                id: c.id,
                name: c.tag.clone(),
                x: self.x, y: self.y, width: self.width, height: self.height,
                children: Vec::new(),
            };
            if let Some(widget) = create_widget(c, &layout, 1.0) {
                self.containers.push(ContainerWidget {
                    widget,
                    id: c.id,
                    dsl_id: crate::component::widget::widget_trait::component_dsl_id(c).unwrap_or_default(),
                    tag: c.tag.clone(),
                    panel,
                });
            }
            // 递归展平子节点
            for kid in &c.children {
                self.create_flow(kid, panel);
            }
        } else {
            // 叶子：创建实际 widget
            self.create_and_push(c, panel);
        }
    }

    /// 把位移下发到面板子件；嵌套 Splitter 自身的 `set_position` 会继续向下级联。
    /// 与 `relayout` 的绝对坐标安置互补：`relayout` 管面板几何变化，本方法管整体平移
    /// （ScrollView 滚动即此类，只改宿主原点、不改面板尺寸）。
    fn translate_children(&mut self, dx: f32, dy: f32) {
        for c in &self.children {
            if let Ok(mut w) = c.widget.lock() {
                let (cx, cy) = w.get_position();
                w.set_position(cx + dx, cy + dy);
            }
        }
        for ct in &self.containers {
            if let Ok(mut w) = ct.widget.lock() {
                let (cx, cy) = w.get_position();
                w.set_position(cx + dx, cy + dy);
            }
        }
    }

    /// 面板子件（含嵌套层）中是否有分隔条正处于拖拽态。
    /// ScrollView 等内容宿主据此判定「拖拽目标仍是本内容区的 Splitter」，从而持续转发移动。
    pub fn is_inner_bar_dragging(&self) -> bool {
        self.children.iter().any(|c| {
            c.widget.lock().map(|w| {
                w.as_any()
                    .downcast_ref::<Splitter>()
                    .is_some_and(|s| s.is_dragging || s.is_inner_bar_dragging())
            }).unwrap_or(false)
        })
    }

    /// 面板子件（含嵌套层）中是否有组件正处于鼠标拖拽态（TextArea 选区/滚条/resize、
    /// Input 选区、Slider、Tree 滚条、嵌套 Splitter 条等）。
    /// 顶层 `WidgetRegistry` 在 Splitter 按下下钻后据此登记 `dragging_widget_id`，
    /// 使后续鼠标移动走快速路径下钻到 `handle_content_drag`（否则只读日志框能按下却拖不出选区）。
    pub fn has_active_content_drag(&self) -> bool {
        self.children.iter().any(|c| {
            c.widget.lock().map(|w| {
                if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                    ta.is_dragging || ta.is_scrollbar_dragging || ta.is_resizing
                } else if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    input.is_dragging
                } else if let Some(code) = w.as_any().downcast_ref::<crate::component::widget::code::Code>() {
                    code.is_dragging || code.is_scrollbar_dragging
                } else if let Some(sl) = w.as_any().downcast_ref::<crate::component::widget::slider::Slider>() {
                    sl.is_dragging
                } else if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
                    tree.is_scrolling()
                } else if let Some(table) = w.as_any().downcast_ref::<crate::component::widget::table::Table>() {
                    table.is_scrollbar_dragging() || table.is_text_pressing()
                } else if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.is_thumb_dragging || scroll.is_thumb_dragging_x
                } else if let Some(s) = w.as_any().downcast_ref::<Splitter>() {
                    s.is_dragging || s.has_active_content_drag()
                } else {
                    false
                }
            }).unwrap_or(false)
        })
    }

    /// 把拖拽移动喂给处于条拖拽态的直接/嵌套子件，返回
    /// `(拖拽中的子件 id, 新比例, 比例是否变化)`；无子件在拖条时返回 None。
    /// 供 ScrollView 等内容宿主转发（其拖拽入口拿不到 `&mut Render`，而条拖拽只改比例，
    /// 不涉文本测量，故与 `handle_content_drag` 分开）。
    pub fn drag_inner_bar(&mut self, mx: f32, my: f32) -> Option<(u64, f32, bool)> {
        use crate::operation::hoverable::Hoverable;
        for c in &self.children {
            let cid = c.id;
            if let Ok(mut w) = c.widget.lock()
                && let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    if inner.is_dragging {
                        let old = inner.split_ratio;
                        inner.handle_mouse_move(mx, my);
                        let changed = (inner.split_ratio - old).abs() > 1e-4;
                        return Some((cid, inner.split_ratio, changed));
                    }
                    // 更深的嵌套层（S4：横→竖→横三层）继续下钻，事件 id 用真正拖拽者。
                    if let Some((did, ratio, changed)) = inner.drag_inner_bar(mx, my) {
                        return Some((did, ratio, changed));
                    }
                }
        }
        None
    }

    /// Path A：按当前面板矩形递归重跑盒布局（镜像 Dialog emit_subtree/emit_vertical/emit_horizontal）。
    /// 构建 / 拖拽比例变化 / 尺寸变化后调用。
    pub fn relayout(&mut self) {
        if self.children.is_empty() && self.containers.is_empty() {
            return;
        }
        for panel in 0..self.panel_count.max(1) {
            let (px, py, pw, ph) = self.panel_rect(panel);
            let roots = match self.panel_roots.get(panel) {
                Some(r) if !r.is_empty() => r.clone(),
                _ => continue,
            };
            // 单子容器：直接以容器自身语义布局其子（space/padding/对齐/分布）
            // 多子或混合：视为隐式竖排（space=0，铺满面板），容器级声明取宿主影子节点
            let host = self.panel_hosts.get(panel).cloned()
                .unwrap_or_else(|| Component::new(String::new()));
            if roots.len() == 1 && Self::is_layout_container(&roots[0].tag) {
                self.flow_subtree(&roots[0], px, py, pw, ph);
            } else {
                self.flow_vertical(FlowVerticalArgs { container: &host, kids: &roots, x: px, y: py, w: pw, h: ph, space: 0.0 });
            }
        }
    }

    /// 递归展开子树几何：容器 → 计算内区域 + flow_vertical/horizontal；叶子 → apply_leaf_rect。
    fn flow_subtree(&mut self, c: &Component, x: f32, y: f32, w: f32, h: f32) {
        let tag = c.tag.as_str();
        if tag == "VLayout" || tag == "Box" || tag == "BoxLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            // 四边内边距与主布局引擎同源（此前只认 `padding` 简写）。
            let (pl, pt, pr, pb) = layout_util::padding(c);
            // 容器本身铺满当前区域
            self.apply_container_rect(c.id, x, y, w, h);
            self.flow_vertical(FlowVerticalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space });
        } else if tag == "HLayout" {
            let space = Self::attr_px(c, "space").unwrap_or(0.0);
            let (pl, pt, pr, pb) = layout_util::padding(c);
            self.apply_container_rect(c.id, x, y, w, h);
            self.flow_horizontal(FlowHorizontalArgs { container: c, kids: &c.children, x: x + pl, y: y + pt, w: (w - pl - pr).max(0.0), h: (h - pt - pb).max(0.0), space });
        } else if layout_util::is_stack_family(tag) {
            // 同族扩散面：叠放族此前不在本白名单 ⇒ `create_flow` 把它当叶子建进
            // self.children、`flow_subtree` 也只给它一个矩形，页子件**从没被创建**。
            // 容器矩形照旧下发（背景由 containers 一侧绘制），子件按主引擎
            // `locate::calculate_box_layout` 的同一套叠放几何逐个落位；未写高度铺满内容盒。
            self.apply_container_rect(c.id, x, y, w, h);
            let kids = layout_util::stack_child_positions(c, x, y, w, h,
                |kid, _cw| layout_util::size_or(kid, "height", h));
            for (cx, cy, cw, ch, kid) in kids {
                self.flow_subtree(kid, cx, cy, cw, ch);
            }
        } else {
            // 叶子：应用矩形
            self.apply_leaf_rect(c.id, x, y, w, h);
        }
    }

    /// 竖排布局（VLayout 语义）：space + fixed height / weight / match_parent
    ///
    /// 主轴（垂直）消费 `justify-content`、交叉轴（水平）消费 `gravity`/`h-align`，
    /// 口径与 Dialog/Drawer/FloatLayout 的 `emit_vertical` 完全一致：走主引擎同一出口，
    /// 缺省档（未声明 ⇒ `(0, 0)`、贴左）逐位等于改造前——未写宽度的子件本就撑满面板。
    /// 注意**面板本身**的分配（`panel_rect` 按 ratio/px 下限切主轴、交叉轴恒满幅）不在此面内，
    /// 那一段没有余量可分布，属交叉轴/主轴语义的**不适用**项。
    fn flow_vertical(&mut self, args: FlowVerticalArgs<'_>) {
    let FlowVerticalArgs { container, kids, x, y, w, h, space } = args;
        // hidden 子件不占位、也不占 gap（此前既跳过判断也没有，hidden 兄弟会留空洞）。
        let visible = layout_util::visible_slice(kids);
        let n = visible.len();
        let mut total_weight = 0.0f32;
        let mut fixed_height = 0.0f32;
        for kid in &visible {
            if Self::is_match_parent(kid, "height") {
                // match_parent 不参与权重/固定累加
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                total_weight += wt;
            } else {
                fixed_height += layout_util::size_or(kid, "height", 0.0);
            }
        }
        let weight_available = (h - fixed_height - layout_util::gap_total(space, n)).max(0.0);
        // 主轴余量口径：有 match_parent 高度子件时剩余已被它吃掉、有 weight 子件时由
        // `justify` 的互斥开关挡下，都不再二次分布（同主引擎 G1 那条边界）。
        let mp_height_present = visible.iter().any(|k| Self::is_match_parent(k, "height"));
        let main_slack = if mp_height_present { 0.0 } else { weight_available };
        let (lead, extra_gap) = layout_util::justify(container, main_slack, n, total_weight > 0.0);
        let mut child_y = y + lead;
        for (placed, kid) in visible.iter().enumerate() {
            let child_h = if Self::is_match_parent(kid, "height") {
                h
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                if total_weight > 0.0 { weight_available * wt / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(kid, "height", if n == 1 { h } else { 32.0 })
            };
            let child_w = if Self::is_match_parent(kid, "width") { w } else { layout_util::size_or(kid, "width", w) };
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                child_y += space + extra_gap;
            }
            let child_x = x + layout_util::h_shift(kid, container, "left", w, child_w);
            self.flow_subtree(kid, child_x, child_y, child_w, child_h);
            child_y += child_h;
        }
    }

    /// 横排布局（HLayout 语义）：space + fixed width / weight / match_parent
    ///
    /// 主轴（水平）消费 `justify-content`、交叉轴（垂直）消费 `gravity`/`v-align`，
    /// 与 [`Self::flow_vertical`] 对称；未声明时 `(0, 0)` + 贴顶，逐位不变。
    fn flow_horizontal(&mut self, args: FlowHorizontalArgs<'_>) {
    let FlowHorizontalArgs { container, kids, x, y, w, h, space } = args;
        // hidden 子件不占位、也不占 gap。
        let visible = layout_util::visible_slice(kids);
        let n = visible.len();
        let mut fixed_width = 0.0f32;
        let mut total_weight = 0.0f32;
        let mut match_count = 0usize;
        for kid in &visible {
            if Self::is_match_parent(kid, "width") {
                match_count += 1;
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                total_weight += wt;
            } else {
                fixed_width += layout_util::size_or(kid, "width", 80.0);
            }
        }
        let remaining = (w - fixed_width - layout_util::gap_total(space, n)).max(0.0);
        let mp_width_present = visible.iter().any(|k| Self::is_match_parent(k, "width"));
        let main_slack = if mp_width_present { 0.0 } else { remaining };
        let (lead, extra_gap) = layout_util::justify(container, main_slack, n, total_weight > 0.0);
        let mut child_x = x + lead;
        for (placed, kid) in visible.iter().enumerate() {
            let child_w = if Self::is_match_parent(kid, "width") {
                if match_count > 0 { remaining / match_count as f32 } else { 0.0 }
            } else if let Some(wt) = Self::attr_weight(kid, "weight") {
                if total_weight > 0.0 { remaining * wt / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(kid, "width", 80.0)
            };
            let child_h = if Self::is_match_parent(kid, "height") { h } else { layout_util::size_or(kid, "height", h) };
            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）。
            if placed > 0 {
                child_x += space + extra_gap;
            }
            let child_y = y + layout_util::v_shift(kid, container, "top", h, child_h);
            self.flow_subtree(kid, child_x, child_y, child_w, child_h);
            child_x += child_w;
        }
    }

    /// 按 component id 在 self.children 中找到叶子并设置位置/尺寸（含嵌套 Splitter 级联）。
    fn apply_leaf_rect(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32) {
        if let Some(c) = self.children.iter().find(|c| c.id == id)
            && let Ok(mut widget) = c.widget.lock() {
                widget.set_position(x, y);
                widget.set_size(w.max(0.0), h.max(0.0));
                // S4：嵌套 Splitter 级联
                if let Some(inner) = widget.as_any_mut().downcast_mut::<Splitter>() {
                    inner.relayout();
                }
            }
    }

    /// 按 component id 在 self.containers 中找到容器并设置位置/尺寸（容器只画背景）。
    fn apply_container_rect(&mut self, id: u64, x: f32, y: f32, w: f32, h: f32) {
        if let Some(ct) = self.containers.iter().find(|ct| ct.id == id)
            && let Ok(mut widget) = ct.widget.lock() {
                widget.set_position(x, y);
                widget.set_size(w.max(0.0), h.max(0.0));
            }
    }

    /// 取出并清空子件冒泡的语义事件。
    pub fn take_pending_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// 取出并清空面板内 Select 冒泡的 Overlay 请求（advice #44）。
    pub fn take_pending_overlay(&mut self) -> Vec<crate::component::widget::scrollview::InnerSelectOverlayReq> {
        std::mem::take(&mut self.pending_overlay)
    }

    /// 按 component id 在子件树中查找 widget（供数据绑定/属性下钻/重建回注）。
    /// S4：面板内可再嵌 Splitter，孙件归**最内层宿主**所有，故逐层下钻而非只看直接子件——
    /// 否则嵌套 Splitter 内部的 ScrollView/List/Tree 在绑定推送与状态回注时一律寻址不到。
    /// Path A：同时搜索 containers。
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        if let Some(c) = self.children.iter().find(|c| c.id == widget_id) {
            return Some(c.widget.clone());
        }
        if let Some(ct) = self.containers.iter().find(|ct| ct.id == widget_id) {
            return Some(ct.widget.clone());
        }
        // advice #51：同样下钻 TabControl / ScrollView，使面板内 Tab 页 Select 等
        // 自持子件能被 Overlay 命中链从 `overlay_inner_sources` 反查到真实指针。
        let drill = |cw: &dyn crate::component::widget::widget_trait::Widget| -> Option<WidgetPtr> {
            if let Some(inner) = cw.as_any().downcast_ref::<Splitter>() {
                return inner.find_widget_by_id(widget_id);
            }
            if let Some(inner) = cw.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                return inner.find_widget_by_id(widget_id);
            }
            if let Some(inner) = cw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                return inner.find_widget_by_id(widget_id);
            }
            None
        };
        for c in &self.children {
            if let Ok(cw) = c.widget.lock()
                && let Some(found) = drill(cw.as_ref()) {
                    return Some(found);
                }
        }
        for ct in &self.containers {
            if let Ok(cw) = ct.widget.lock()
                && let Some(found) = drill(cw.as_ref()) {
                    return Some(found);
                }
        }
        None
    }

    /// 返回所有子件（含容器）的 (id, widget)（供 registry 重建时收集数据绑定）。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        let mut v: Vec<(u64, WidgetPtr)> = self.children.iter().map(|c| (c.id, c.widget.clone())).collect();
        v.extend(self.containers.iter().map(|ct| (ct.id, ct.widget.clone())));
        v
    }

    /// 下钻设置子件属性（`{{}}` 绑定推送到 Splitter 内部组件时经 registry 兜底调用）。
    /// S4：与 `find_widget_by_id` 同口径递归下钻嵌套 Splitter。Path A：兼搜 containers。
    /// 兼下钻 TabControl 页内容子件（设计器编辑区 `editor_code` 即 Splitter→Tab→页内件
    /// 两层嵌套）——页内件由 Tab 自持、不进主注册表，不经 `tab.set_inner_widget_attr` 绑定推送不可达。
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        if let Some(c) = self.children.iter().find(|c| c.id == widget_id) {
            if let Ok(mut w) = c.widget.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
            }
            return true;
        }
        if let Some(ct) = self.containers.iter().find(|ct| ct.id == widget_id) {
            if let Ok(mut w) = ct.widget.lock() {
                crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
            }
            return true;
        }
        let mut ptrs: Vec<WidgetPtr> = self.children.iter().map(|c| c.widget.clone()).collect();
        ptrs.extend(self.containers.iter().map(|ct| ct.widget.clone()));
        for wp in ptrs {
            if let Ok(mut w) = wp.lock() {
                if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>()
                    && inner.set_inner_widget_attr(widget_id, attr_name, value) {
                        return true;
                    }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.set_inner_widget_attr(widget_id, attr_name, value) {
                        return true;
                    }
            }
        }
        false
    }

    /// 按 DSL 字符串 id 递归查找命中的 TabControl（供 registry `with_tab_by_id` 穿透）。
    /// 嵌套在 SplitterPanel 里的 Tab（如设计器编辑区 `editor_tabs`）不进主注册表，
    /// 主注册表/ScrollView 两路径都搜不到——须按 `find_widget_by_id` 同口径逐层下钻：
    /// children + containers，递归嵌套 Splitter。
    pub fn find_inner_tab(&self, dsl_id: &str) -> Option<WidgetPtr> {
        if dsl_id.is_empty() {
            return None;
        }
        let mut ptrs: Vec<WidgetPtr> = self.children.iter().map(|c| c.widget.clone()).collect();
        ptrs.extend(self.containers.iter().map(|ct| ct.widget.clone()));
        for wp in ptrs {
            if let Ok(w) = wp.lock() {
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && tab.id == dsl_id {
                        return Some(wp.clone());
                    }
                if let Some(inner) = w.as_any().downcast_ref::<Splitter>()
                    && let Some(found) = inner.find_inner_tab(dsl_id) {
                        return Some(found);
                    }
            }
        }
        None
    }

    /// 按 DSL 字符串 id 递归查找任意子件（含 Tab 页内容子件），
    /// 供 registry `with_widget_by_id` 穿透 Splitter 面板（如编辑区页内 `editor_code`）。
    /// 子件自身 dsl_id 命中即返回；Tab 子件经 `find_widget_by_dsl_id` 下钻页内（当前页优先）。
    pub fn find_inner_widget_by_dsl_id(&self, dsl_id: &str) -> Option<WidgetPtr> {
        if dsl_id.is_empty() {
            return None;
        }
        // 先按建件时旁挂的 id 明细直查（不依赖组件是否覆写 Widget::dsl_id）。
        if let Some(c) = self.children.iter().find(|c| c.dsl_id == dsl_id) {
            return Some(c.widget.clone());
        }
        if let Some(ct) = self.containers.iter().find(|ct| ct.dsl_id == dsl_id) {
            return Some(ct.widget.clone());
        }
        let mut ptrs: Vec<WidgetPtr> = self.children.iter().map(|c| c.widget.clone()).collect();
        ptrs.extend(self.containers.iter().map(|ct| ct.widget.clone()));
        for wp in ptrs {
            if let Ok(w) = wp.lock() {
                if w.dsl_id() == dsl_id {
                    return Some(wp.clone());
                }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && let Some(inner) = tab.find_widget_by_dsl_id(dsl_id) {
                        return Some(inner);
                    }
                if let Some(inner_sp) = w.as_any().downcast_ref::<Splitter>()
                    && let Some(found) = inner_sp.find_inner_widget_by_dsl_id(dsl_id) {
                        return Some(found);
                    }
            }
        }
        None
    }

    /// 子件是否容纳（有一个以上面板子件）——供 registry 判定是否需下钻。
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }

    // ---- ：面板内动画逐帧驱动（镜像 ScrollView 的 has_animation/tick_animations 惯例）----
    //
    // Path A 展平后面板子件不进主注册表 widgets / anim_widget_ids，registry 顶层
    // tick_loading_widgets 触达不到——不补本下钻，Splitter 面板内的 FrameAnimation
    // （设计器设备轮询/流水线驱动的 on_frame_tick 唯一来源）将永不推进。

    /// 面板内（含嵌套 Splitter/ScrollView 宿主）是否有需要逐帧驱动的动画子件。
    /// 供 `registry.has_animation_widgets` 下钻判定，语义与 `ScrollView::has_animation` 一致：
    /// Loading/Carousel/FrameAnimation 等「存在即需驱动」，嵌套宿主按其滚动动画活跃态（liveness）判定。
    pub fn has_animation(&self) -> bool {
        use crate::component::widget::frame_animation::FrameAnimation;
        use crate::component::widget::loading::Loading;
        use crate::component::widget::sprite_animation::SpriteAnimation;
        use crate::component::widget::timer::Timer;
        for c in &self.children {
            let Ok(w) = c.widget.lock() else { continue };
            if w.as_any().downcast_ref::<Loading>().is_some()
                || w.as_any().downcast_ref::<SpriteAnimation>().is_some()
                || w.as_any().downcast_ref::<FrameAnimation>().is_some()
            {
                return true;
            }
            // 定时器按 liveness 判定（同 ScrollView 口径）：非可视、只发信号，
            // 停摆的 Timer 不应让面板宿主常驻逐帧驱动。
            if let Some(timer) = w.as_any().downcast_ref::<Timer>()
                && timer.is_running() {
                    return true;
                }
            if let Some(carousel) = w.as_any().downcast_ref::<crate::component::widget::carousel::Carousel>()
                && carousel.autoplay && carousel.get_item_count() > 1 {
                    return true;
                }
            // 嵌套宿主按其 liveness 递归判定（避免空闲宿主常驻空转，同 ScrollView 口径）
            if let Some(inner) = w.as_any().downcast_ref::<Splitter>()
                && inner.has_animation() {
                    return true;
                }
            if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                && scroll.has_animation() {
                    return true;
                }
            if let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>()
                && list.scroll_anim_active() {
                    return true;
                }
            if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                && tree.scroll_anim_active() {
                    return true;
                }
            if let Some(table) = w.as_any().downcast_ref::<crate::component::widget::table::Table>()
                && table.scroll_anim_active() {
                    return true;
                }
            if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                && ta.scroll_anim_active() {
                    return true;
                }
            if let Some(re) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                && re.scroll_anim_active() {
                    return true;
                }
        }
        false
    }

    /// 驱动面板内动画子件逐帧推进；返回 `(needs_repaint, keep_alive)`：
    /// - `needs_repaint`：本帧确有子件**像素变化**（Loading 旋转 / Sprite 切帧 / Carousel 轮播 /
    ///   Tree·List·Table·TextArea·RichEditor 滚动惯性推进），宿主 Splitter 需整帧重绘方能反映；
    /// - `keep_alive`：面板内仍有**在跑的动画**需继续被 LoadingTick 驱动（即便本帧无任何视觉变化，
    ///   典型即 `running: true` 的 FrameAnimation 心跳帧）。
    ///
    /// 二者必须分离：running 但本帧未触发、或未产生视觉差分的 FrameAnimation 只置 `keep_alive`、
    /// **绝不置 `needs_repaint`**——否则设计器编辑区 Splitter 面板内的常驻心跳帧（`running: true`
    /// `@triggered: on_frame_tick`）会让宿主每帧 `mark_dirty_full` → 全屏 present（软高分下≈32ms/帧）
    /// 钉死 UI 线程，体感「打开工程后卡死、项目树点不开」。其 `@triggered` 回调若真改动模型字段，
    /// 会经绑定重放（`set_widget_attr` 内部件穿透）按值差分标脏真正的目标控件，无需本处每帧空刷。
    /// FrameAnimation 的 `@triggered` 事件按子件 component id 冒泡进 `pending_events`
    /// （与 ScrollView 同款，registry `tick_loading_widgets` 取出后走既有 Triggered 派发链，
    /// 经 callback_handlers 命中 View 的 on_frame_tick）。
    pub fn tick_animations(&mut self) -> (bool, bool) {
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut repaint = false;
        let mut keep = false;
        for c in &self.children {
            let cid = c.id;
            let Ok(mut w) = c.widget.lock() else { continue };
            if let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                loading.tick();
                // 加载指示器逐帧自转：每帧都是真实像素变化，需重绘。
                self.push_anim_repaint_rect(&**w);
                repaint = true;
                keep = true;
                continue;
            }
            if let Some(sprite) = w.as_any_mut().downcast_mut::<crate::component::widget::sprite_animation::SpriteAnimation>() {
                if sprite.tick(now_ms) {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                } else if sprite.is_playing() {
                    // 播放中但本帧未切帧：仅保持驱动（keep_alive），不重绘。
                    keep = true;
                }
                continue;
            }
            if let Some(fa) = w.as_any_mut().downcast_mut::<crate::component::widget::frame_animation::FrameAnimation>() {
                let triggered = fa.tick();
                if triggered && fa.on_triggered.is_some() {
                    let event = Event::new(EventType::Triggered, cid).with_value(fa.current_frame as f64);
                    self.pending_events.push(event);
                }
                // FrameAnimation 非可视（render 空实现），其视觉副作用全部来自 @triggered 回调
                // 去 dirty 真正的目标控件；running 只需保持驱动，本帧从不因它重绘宿主 Splitter。
                if fa.is_running() {
                    keep = true;
                }
                continue;
            }
            // Timer：到点冒泡 @triggered（value = 累计触发次数）。与 FrameAnimation 同款非可视，
            // **从不置 repaint**（否则宿主 Splitter 每帧 mark_dirty_full → 全屏 present 钉死 UI 线程）；
            // 是否需继续驱动由 has_animation() 按 is_running() 的 liveness 判定，故也不置 keep。
            if let Some(tm) = w.as_any_mut().downcast_mut::<crate::component::widget::timer::Timer>() {
                if tm.tick(now_ms) && tm.on_triggered.is_some() {
                    let event = Event::new(EventType::Triggered, cid).with_value(tm.fire_count() as f64);
                    self.pending_events.push(event);
                }
                continue;
            }
            if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                if carousel.autoplay && carousel.get_item_count() > 1 {
                    carousel.update();
                    // 轮播切换为真实像素变化，保持重绘 + 驱动（与设计器无关，行为对齐改造前）。
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
            // 嵌套滚动类宿主：先推进自身滚动动画，再递归其内部动画（与顶层驱动路径同语义）
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                let (sub_repaint, sub_keep) = inner.tick_animations();
                repaint |= sub_repaint;
                keep |= sub_keep;
                let bubbled = inner.take_pending_events();
                if !bubbled.is_empty() {
                    // 子件冒泡事件（FrameAnimation @triggered 等）仅需继续派发，不直接重绘本 Splitter。
                    self.pending_events.extend(bubbled);
                    keep = true;
                }
                continue;
            }
            if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                let scrolled = scroll.advance_scroll_anim();
                let (sub_repaint, sub_keep) = scroll.tick_animations();
                if scrolled || sub_repaint {
                    self.push_anim_repaint_rect(&*scroll);
                    repaint = true;
                    keep = true;
                }
                if sub_keep {
                    keep = true;
                }
                let bubbled = scroll.take_pending_events();
                if !bubbled.is_empty() {
                    self.pending_events.extend(bubbled);
                    keep = true;
                }
                continue;
            }
            if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                if list.advance_scroll_anim() {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                if tree.advance_scroll_anim() {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                if table.advance_scroll_anim() {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.advance_scroll_anim() {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
            if let Some(re) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                if re.advance_scroll_anim() {
                    self.push_anim_repaint_rect(&**w);
                    repaint = true;
                    keep = true;
                }
                continue;
            }
        }
        (repaint, keep)
    }

    // ---- 属性读取辅助（镜像 dialog.rs）----

    /// 容器判定：决定 `create_flow` 走「建容器 + 递归子件」还是「建叶子」。
    ///
    /// 叠放族（FrameLayout/StackLayout）必须在列——漏掉时它被当叶子建进
    /// `self.children`，其页子件**从不进入展平**（表现为面板里只有容器底色、内容全空）。
    /// 几何分发在 [`Self::flow_subtree`] 的对应臂，本判定只负责「要不要递归进去」。
    fn is_layout_container(tag: &str) -> bool {
        matches!(tag, "Layout" | "VLayout" | "HLayout" | "Box" | "BoxLayout") || layout_util::is_stack_family(tag)
    }

    fn attr_px(c: &Component, key: &str) -> Option<f32> {
        c.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => Some(match unit.as_deref() {
                Some("dp") => *n * 96.0 / 160.0,
                Some("pt") => *n * 96.0 / 72.0,
                _ => *n,
            }),
            _ => None,
        })
    }

    fn attr_weight(c: &Component, key: &str) -> Option<f32> {
        c.attributes.get(key).and_then(|v| match v {
            AttrValue::Weight(n) => Some(*n as f32),
            _ => None,
        })
    }

    fn is_match_parent(c: &Component, key: &str) -> bool {
        matches!(c.attributes.get(key), Some(AttrValue::MatchParent))
    }
}

impl Splitter {
    // ---- S1 交互下钻（镜像 Dialog 的内容子件分发）----

    /// 命中并分发子件点击。返回 true 表示命中某子件（无论是否产生交互）。
    /// 调用方应先判定未命中分隔条，再下钻到这里。
    /// 双击转发到面板内容子件（Tab 页内 Code/Table、顶层 Code、嵌套 Splitter）。
    /// 与 [`Self::hit_content_child`] 同绝对坐标口径，返回子件冒泡的语义事件，
    /// 由 `WidgetRegistry` 按视图派发，补齐「Splitter → Tab → Code」嵌套双击链。
    /// 命中面板内子件的 `(component.id, WidgetPtr)`（绝对窗口坐标口径，含嵌套 Splitter）。
    /// 面板子件不进主 `WidgetRegistry`，通用双击/上下文反查若只扫主表会落到外层背景容器；
    /// 借本方法按命中子件 id 派发 `@doubleclick` / 回填 Tree 节点上下文。
    pub fn hit_content_child_widget(&self, mx: f32, my: f32) -> Option<(u64, WidgetPtr)> {
        for c in &self.children {
            let Ok(w) = c.widget.lock() else { continue };
            let (wx, wy) = w.get_position();
            let (ww, wh) = w.get_size();
            if mx >= wx && mx <= wx + ww && my >= wy && my <= wy + wh {
                let id = c.id;
                let ptr = c.widget.clone();
                drop(w);
                return Some((id, ptr));
            }
        }
        for c in &self.containers {
            let Ok(w) = c.widget.lock() else { continue };
            let (wx, wy) = w.get_position();
            let (ww, wh) = w.get_size();
            if mx >= wx && mx <= wx + ww && my >= wy && my <= wy + wh {
                if let Some(inner) = w.as_any().downcast_ref::<Splitter>()
                    && let Some(hit) = inner.hit_content_child_widget(mx, my) {
                    return Some(hit);
                }
                let id = c.id;
                let ptr = c.widget.clone();
                drop(w);
                return Some((id, ptr));
            }
        }
        None
    }

    pub fn handle_content_dbclick(&mut self, mx: f32, my: f32) -> Vec<Event> {
        let entries: Vec<(u64, WidgetPtr)> = self.children.iter()
            .map(|c| (c.id, c.widget.clone()))
            .chain(self.containers.iter().map(|c| (c.id, c.widget.clone())))
            .collect();
        for (cid, wp) in entries {
            let hit = wp.lock().map(|w| {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                mx >= wx && mx <= wx + ww && my >= wy && my <= wy + wh
            }).unwrap_or(false);
            if !hit {
                continue;
            }
            if let Ok(mut w) = wp.lock() {
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_content_dbclick(mx, my) {
                        return tab.take_pending_events();
                    }
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && let Some(sel) = code.select_word_at_cached(mx, my) {
                    return vec![
                        Event::new(EventType::CursorChange, cid)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)),
                        Event::new(EventType::Select, cid).with_value(sel),
                    ];
                }
                // Table：与顶层 registry 的通用 @doubleclick 同口径（表头 `-1,col` / 数据 `row,col`），
                // 供业务层双击复制列名/单元格或进入原地编辑；编辑提交以 @change 上抛。
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    let mut evs = Vec::new();
                    table.handle_mouse_dbclick(mx, my);
                    if !table.is_editing()
                        && let Some((row, col)) = table.hit_cell_at(mx, my) {
                            let row_s = row.map(|r| r.to_string()).unwrap_or_else(|| "-1".into());
                            evs.push(Event::new(EventType::DoubleClick, cid)
                                .with_value(format!("{row_s},{col}")));
                        }
                    if let Some((row, field, value)) = table.take_last_committed() {
                        evs.push(Event::new(EventType::Change, cid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                    }
                    return evs;
                }
                if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    let evs = inner.handle_content_dbclick(mx, my);
                    if !evs.is_empty() {
                        return evs;
                    }
                }
            }
        }
        Vec::new()
    }

    pub fn hit_content_child(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        // 先按矩形定位命中索引（免锁），再只对命中者加锁分发
        let hit_idx = self.children.iter().position(|c| {
            if let Ok(w) = c.widget.lock() {
                let (cx, cy) = w.get_position();
                let (cw, ch) = w.get_size();
                mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch
            } else {
                false
            }
        });
        let idx = match hit_idx {
            Some(i) => i,
            None => return false,
        };
        let wp = self.children[idx].widget.clone();
        let handler = self.children[idx].click_handler.clone();
        let cid = self.children[idx].id;
        // 命中前清除其它输入聚焦（同一时刻只有一个输入源）
        {
            if let Ok(w) = wp.lock() {
                let is_input = w.as_any()
                    .downcast_ref::<crate::component::widget::input::Input>().is_some()
                    || w.as_any()
                        .downcast_ref::<crate::component::widget::textarea::TextArea>().is_some()
                    || w.as_any()
                        .downcast_ref::<crate::component::widget::code::Code>().is_some();
                if is_input {
                    drop(w);
                    let _ = self.clear_focus_except(Some(&wp));
                }
            }
        }
        if let Ok(mut w) = wp.lock() {
            // Input：聚焦并按点击位置定位光标
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                && !input.is_disabled {
                    if let Some(dir) = input.step_button_dir(mx, my) {
                        let before = input.text.clone();
                        input.apply_step(dir);
                        if input.text != before {
                            let v = input.text.clone();
                            self.pending_events.push(Event::new(EventType::Input, cid).with_value(v.clone()));
                            self.pending_events.push(Event::new(EventType::Change, cid).with_value(v));
                        }
                    } else if input.is_clear_button_clicked(mx, my) {
                        input.clear_text();
                    } else if input.is_password_toggle_clicked(mx, my) {
                        input.toggle_password_visible();
                    } else {
                        input.set_focused(true);
                        input.set_cursor_from_click(mx, render);
                        input.start_drag_selection(render);
                        input.clear_selection();
                        self.focused_child = Some(wp.clone());
                    }
                    return true;
                }
            // TextArea：聚焦并开始拖拽选区（readonly 只读框同样可选中/复制，与
            // WidgetRegistry 通用链口径一致；readonly 只拦文本修改，不拦框选）。
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    ta.set_focused(true);
                    if ta.resize_grip_hit(mx, my) {
                        ta.begin_resize(mx, my);
                    } else if ta.scrollbar_thumb_hit(mx, my, render) {
                        ta.begin_scrollbar_drag(my, render);
                    } else {
                        ta.start_drag_selection(mx, my, render);
                    }
                    self.focused_child = Some(wp.clone());
                    return true;
                }
            // Button：置按下态并以 @click handler 名冒泡
            if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                btn.is_pressed = true;
                if let Some(h) = handler {
                    self.pending_events.push(
                        Event::new(EventType::Click, cid)
                            .with_value(h)
                            .with_item_data(btn.label.clone()),
                    );
                }
                return true;
            }
            // CheckBox：切换并冒泡 @change（value 用 bool）
            if let Some(cb) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                cb.toggle();
                self.pending_events.push(Event::new(EventType::Change, cid).with_value(cb.checked));
                return true;
            }
            // Switch：切换并冒泡 @change
            if let Some(sw) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                sw.toggle();
                self.pending_events.push(Event::new(EventType::Change, cid).with_value(sw.checked));
                return true;
            }
            // Slider：按下定位并冒泡 @change
            if let Some(sl) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                && sl.handle_mouse_click(mx, my) {
                    self.pending_events.push(Event::new(EventType::Change, cid).with_value(sl.value));
                    return true;
                }
            // Tree：展开/折叠 + 选中，内部 handle_mouse_pressed 已就地切换 expanded 态，
            // 这里仅按子件 id 冒泡 @click（与主注册表顶层 Tree 分支同口径）。
            // 缺此分支时点击会落到末尾 Label 兜底被吞掉，导致 SplitterPanel 内的树「点不开」。
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                if let Some(click_info) = tree.handle_mouse_pressed(mx, my) {
                    let data_str = click_info.key.clone();
                    let cloned_any = tree.get_selected_cloned_any();
                    let mut event = Event::new(EventType::Click, cid)
                        .with_item(click_info.row_index, data_str.clone());
                    if let Some(any) = cloned_any {
                        event = event.with_item_any(any);
                    }
                    self.pending_events.push(event);
                    if let Some(ref handler) = click_info.child_handler {
                        let cloned_any2 = tree.get_selected_cloned_any();
                        let mut child_event = Event::new(EventType::Click, cid)
                            .with_item(click_info.row_index, data_str)
                            .with_value(handler.clone())
                            .with_child_handler(handler.clone());
                        if let Some(any) = cloned_any2 {
                            child_event = child_event.with_item_any(any);
                        }
                        self.pending_events.push(child_event);
                    }
                }
                return true;
            }
            // TabControl：标签条切换/关闭/新增、内容区自理点击，与主注册表顶层 Tab 分支同口径。
            // Splitter 拿不到 registry 的 dragging_widget_id/Overlay 登记，故溢出滚动条拖拽
            // (StripThumb) 仅吞下不续传；其余动作一律冒泡语义事件、命中即返回 true 触发整屏重绘。
            if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                use crate::component::widget::tab::TabStripAction;
                let old_index = tab.selected_index;
                match tab.handle_mouse_pressed(mx, my) {
                    TabStripAction::Selected(_) => {
                        if tab.selected_index != old_index {
                            let title = tab.get_selected_title().unwrap_or_default();
                            self.pending_events.push(
                                Event::new(EventType::Change, cid).with_item(tab.selected_index, title),
                            );
                        }
                    }
                    TabStripAction::Closed(idx, title) => {
                        self.pending_events.push(Event::new(EventType::Close, cid).with_item(idx, title));
                    }
                    TabStripAction::Added(idx, title) => {
                        self.pending_events.push(Event::new(EventType::Add, cid).with_item(idx, title));
                    }
                    TabStripAction::SplitMerged(_split_index, new_main) => {
                        if tab.selected_index != old_index {
                            let title = tab.get_selected_title().unwrap_or_default();
                            self.pending_events.push(
                                Event::new(EventType::Change, cid).with_item(new_main, title),
                            );
                        }
                    }
                    TabStripAction::Ignored => {
                        // 内容区：交页内子件自理（Code 聚焦/拖选等），回收其冒泡事件
                        // advice #50：同步窗口视口，使页内 Select 下拉按整窗判定上下翻转
                        tab.viewport_width = self.viewport_width;
                        tab.viewport_height = self.viewport_height;
                        if let Some(handler_name) = tab.handle_content_click(mx, my)
                            && !handler_name.is_empty() {
                                self.pending_events.push(Event::new(EventType::Click, cid).with_value(handler_name));
                            }
                        let bubbled = tab.take_pending_events();
                        self.pending_events.extend(bubbled);
                        // advice #49：页内 Select 的 Overlay 请求冒泡至面板宿主，
                        // 否则 Tab 页内 Body/Auth 类型下拉虽展开，浮层却不注册、不可见。
                        self.pending_overlay.extend(tab.take_pending_overlay());
                        // 页内 Code/Input 已聚焦时把 Tab 登记为 Splitter 聚焦目标，
                        // 使后续字符/按键/IME 经 Splitter→Tab→Code 链下钻（设计器编辑区即此结构）。
                        if tab.has_focused_input() {
                            let _ = self.clear_focus_except(Some(&wp));
                            self.focused_child = Some(wp.clone());
                        }
                    }
                    // StripThumb / Scrolled / SplitSelected：仅重绘，无业务语义事件
                    _ => {}
                }
                return true;
            }
            // Splitter（S4 嵌套）：按下命中内层条则由内层起拖（拖拽续传/抬起见
            // handle_content_drag / handle_content_mouse_release）；未命中条则继续向更深处下钻，
            // 使内层面板里的 Input/Button 等叶子仍各走各的分支。
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                if !inner.handle_mouse_click(mx, my) {
                    inner.hit_content_child(mx, my, render);
                }
                // ③：内层条上的折叠按钮由内层消费，但事件源 id 只有外层知道
                // 按该子件的 component.id 造 `@change`（与内层拖拽抬起同口径）。
                if let Some(frac) = inner.take_collapse_change() {
                    self.pending_events.push(Event::new(EventType::Change, cid).with_value(frac));
                }
                // S4：内层面板里的输入焦点归内层自持，外层把内层整体登记为聚焦目标，
                // 字符/按键/IME 经 handle_* 沿链下钻——否则内层 TextArea 点得亮却打不进字。
                if inner.has_focused_input() {
                    let _ = self.clear_focus_except(Some(&wp));
                    self.focused_child = Some(wp.clone());
                }
                let bubbled = inner.take_pending_events();
                self.pending_events.extend(bubbled);
                // advice #49：嵌套 Splitter 内层 Tab/Select 的 Overlay 请求继续冒泡
                self.pending_overlay.extend(inner.take_pending_overlay());
                return true;
            }
            // advice #44：面板内 Select 按下——此前本函数无 Select 臂，落到末尾吞掉点击，
            // 导致请求方法/请求体类型/认证类型等下拉恒不展开。与顶层 Select 臂同口径：
            // 展开/收起冒泡 Overlay 请求，选中项变化按子件 id 冒泡 @change。
            if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                use crate::operation::clickable::Clickable;
                let was_expanded = select.is_expanded;
                let old_index = select.selected_index;
                select.handle_mouse_click(mx, my);
                let vp_w = if self.viewport_width > 0.0 { self.viewport_width } else { self.x + self.width };
                let vp_h = if self.viewport_height > 0.0 { self.viewport_height } else { self.y + self.height };
                if was_expanded && !select.is_expanded {
                    self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(cid));
                    if select.selected_index != old_index {
                        self.pending_events.push(Event::new(EventType::Change, cid)
                            .with_value(select.get_selected_value().unwrap_or("")));
                    }
                } else if !was_expanded && select.is_expanded {
                    self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Register(
                        select.create_overlay_entry(cid, vp_w, vp_h)));
                }
                if let Some(cv) = select.take_pending_change() {
                    self.pending_events.push(Event::new(EventType::Change, cid).with_value(cv));
                    if select.is_expanded {
                        self.pending_overlay.push(crate::component::widget::scrollview::InnerSelectOverlayReq::Register(
                            select.create_overlay_entry(cid, vp_w, vp_h)));
                    }
                }
                return true;
            }
            // Code：SplitterPanel 内的 SQL 编辑区——非只读时点击聚焦并定位光标、
            // 登记为 Splitter 聚焦子件，使后续字符/按键/IME 沿 Splitter→Code 链下钻。
            // 缺此分支时点击落到末尾 Label 兜底被吞掉，实机表现为「不能编辑 SQL」。
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                if !code.readonly {
                    code.set_focused(true);
                    code.start_drag_selection(mx, my, render);
                    self.focused_child = Some(wp.clone());
                }
                return true;
            }
            // Table：面板内结果集（列宽拖拽热区、表头排序/选中、滚动条、单元格编辑）。
            // Path A 展平后 Table 不进主 registry，缺此臂时按下落到底部被吞，
            // 列宽拖拽与滚动条拖动均无法起拖。与顶层 registry 的 Table 臂同口径。
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                if table.is_editing() {
                    table.commit_edit();
                }
                if let Some(click_info) = table.handle_mouse_pressed(mx, my) {
                    let data_str = click_info.key.clone();
                    let cloned_any = table.get_selected_cloned_any();
                    let mut event = Event::new(EventType::Click, cid)
                        .with_item(click_info.row_index, data_str.clone());
                    if let Some(any) = cloned_any {
                        event = event.with_item_any(any);
                    }
                    self.pending_events.push(event);
                    if let Some(ref handler) = click_info.child_handler {
                        let cloned_any2 = table.get_selected_cloned_any();
                        let mut child_event = Event::new(EventType::Click, cid)
                            .with_item(click_info.row_index, data_str)
                            .with_value(handler.clone())
                            .with_child_handler(handler.clone());
                        if let Some(any) = cloned_any2 {
                            child_event = child_event.with_item_any(any);
                        }
                        self.pending_events.push(child_event);
                    }
                }
                if let Some((row, field, value)) = table.take_last_committed() {
                    self.pending_events.push(Event::new(EventType::Change, cid)
                        .with_item(row, format!("{}={}", field, value))
                        .with_value(value));
                }
                return true;
            }
            // ScrollView：面板内子件（结果网格 / 检查器列表面板 / DDL 预览等）的滚动条
            // 点击与滑块起拖。Path A 展平后这些 ScrollView 不进主 registry，缺此臂时
            // 按下落到底部吞掉：滚动条既不能点也不能拖，而按下仍把宿主 Splitter 标脏
            // 触发面板底色重铺（兄弟面板早退 ⇒ 白屏）。与顶层 registry 的 ScrollView
            // 臂同口径调用 handle_content_click，并回收冒泡事件/浮层请求。
            if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                if scroll.is_inside(mx, my) || scroll.is_in_scrollbar_zone(mx, my) {
                    let empty_dnd = std::collections::HashSet::new();
                    if let Some(handler_name) = scroll.handle_content_click(mx, my, &empty_dnd, render)
                        && !handler_name.is_empty() {
                            self.pending_events.push(Event::new(EventType::Click, cid).with_value(handler_name));
                        }
                    let bubbled = scroll.take_pending_events();
                    self.pending_events.extend(bubbled);
                    for req in scroll.take_pending_overlay() {
                        self.pending_overlay.push(req);
                    }
                }
                return true;
            }
            // 声明了 `@click` 的其余面板子件（HLayout / Label / Image 等）：
            // 与顶层通用链、Dialog/Drawer 同口径派发 Click，value=handler。
            if let Some(h) = handler {
                self.pending_events.push(Event::new(EventType::Click, cid).with_value(h));
            }
            return true;
        }
        false
    }

    /// S1：滚轮下钻——命中面板子件（含嵌套 Splitter/Tab 页内件/ScrollView）里可滚动者，按各自语义滚动。
    /// 与 `hit_content_child`（按下下钻）同族：Path A 展平后面板子件**不进主 `WidgetRegistry.widgets`**，
    /// registry 顶层 `handle_mouse_wheel` 的 self.widgets 循环触达不到——缺此下钻时，SplitterPanel 内的
    /// Tree（设计器左侧项目树）/Tab 页内 Code（编辑区）滚轮全部失效。子件矩形是绝对窗口坐标
    /// （`relayout` 按面板矩形 `set_position` 落位），故与顶层各分支同坐标系，直接按命中矩形判定。
    /// 返回是否消费本次滚轮（消费后宿主只标脏本 Splitter、走增量重绘，见 registry Splitter 分支；
    /// `Splitter::render`→`render_full` 铺面板背景覆盖整矩形后再重绘子件，滚动不残影）。
    /// delta_y 语义「正值=向上」，与 `Tree/List/Table::scroll_by` 一致；TextArea/Code/Tab/ScrollView
    /// 的滚动入口约定「正值=向下」，故传 `-delta_y`（与顶层各分支同口径）。
    pub fn handle_content_wheel(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> bool {
        for c in &self.children {
            let Ok(mut w) = c.widget.lock() else { continue };
            let (cx, cy) = w.get_position();
            let (cw, ch) = w.get_size();
            // 只处理光标命中的子件矩形（多个面板子件互不重叠，命中即分发后结束）
            if !(x >= cx && x <= cx + cw && y >= cy && y <= cy + ch) {
                continue;
            }
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                // 滑块正被拖拽时吞弃合成滚轮增量（门控同顶层 Tree 分支），防 2 倍速
                if !tree.is_scrolling() {
                    tree.scroll_by(delta_y);
                }
                return true;
            }
            if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                if !list.is_scrolling() {
                    list.scroll_by(delta_y);
                }
                return true;
            }
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                if !table.is_scrollbar_dragging() {
                    table.scroll_by(delta_y);
                    table.scroll_x_by(delta_x);
                }
                return true;
            }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if !ta.is_scrollbar_dragging {
                    ta.handle_wheel_scroll(-delta_y);
                }
                return true;
            }
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                // 悬浮说明卡打开且指针在卡内、内容溢出时优先滚卡片（scroll_by 会收起悬浮卡）。
                if !code.hover_wheel_scroll(x, y, -delta_y) {
                    // 滑块正被拖拽时吞弃合成滚轮增量（门控同 Tree/TextArea），防 2 倍速
                    if !code.is_scrollbar_dragging {
                        code.scroll_by(-delta_y);
                    }
                }
                return true;
            }
            if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                if !rich.is_scrollbar_dragging {
                    rich.handle_wheel_scroll(-delta_y);
                }
                return true;
            }
            if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                // 页内容子件（Code 等）优先，未命中回退整页 scroll_offset（同顶层 Tab 分支）
                if !tab.handle_content_wheel(x, y, -delta_y) {
                    tab.handle_scroll(-delta_y);
                }
                return true;
            }
            if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                // 滑块正被拖动时吞弃合成滚轮增量（门控同顶层 ScrollView 分支），防 2 倍速
                if !scroll.is_thumb_dragging && !scroll.is_thumb_dragging_x {
                    scroll.handle_wheel_x(x, y, delta_x);
                    scroll.handle_content_wheel(x, y, -delta_y);
                }
                return true;
            }
            // S4：嵌套 Splitter——下钻其面板子件（内层自行按更细矩形命中）
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>()
                && inner.handle_content_wheel(x, y, delta_x, delta_y) {
                    return true;
                }
        }
        false
    }

    /// 抬起：复位所有子件按下/拖拽态（Button 高亮 / Input 选区拖拽 / Slider 拖拽 /
    /// Tab 页内件拖拽态）。`x/y` 为抬起点，仅透传给 Tab 的通用抬起兜底钩子。
    /// 返回**真实发生状态变化**的子件布局盒，供宿主登记增量脏区；不再因「has_children() 恒真」
    /// 把每次点击抬起都放大成全幅重绘，也不会漏掉抬起点落在空白处时的按下态复位。
    pub fn handle_content_mouse_release(&mut self, x: f32, y: f32) -> Vec<(f32, f32, f32, f32)> {
        let mut dirty = Vec::new();
        for c in &self.children {
            if let Ok(mut w) = c.widget.lock() {
                let mut changed = false;
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if btn.is_pressed {
                        btn.is_pressed = false;
                        changed = true;
                    }
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_dragging {
                        input.end_drag_selection();
                        changed = true;
                    }
                if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && ta.is_dragging {
                        ta.end_drag_selection();
                        changed = true;
                    }
                // Code：面板内 SQL 编辑区拖选结束——复位拖拽态并冒泡 @select（携带选中文本），
                // 使「运行选中」按钮可直接取用当前选区。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.end_scrollbar_drag() {
                        changed = true;
                    }
                    if code.is_dragging {
                        if let Some(selected_text) = code.end_drag_selection()
                            && c.id != 0 {
                                self.pending_events.push(Event::new(EventType::Select, c.id)
                                    .with_value(selected_text));
                            }
                        changed = true;
                    }
                }
                // Table：列宽/滚动条/文本划选抬起复位，回收单元格编辑提交的 @change
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    let was_dragging = table.is_scrollbar_dragging() || table.is_text_pressing();
                    table.handle_mouse_released();
                    if was_dragging {
                        changed = true;
                    }
                    if let Some((row, field, value)) = table.take_last_committed() {
                        self.pending_events.push(Event::new(EventType::Change, c.id)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                        changed = true;
                    }
                }
                // Tree：滚动条拖拽抬起复位，避免残留 is_dragging_scrollbar 态
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>()
                    && tree.is_scrolling() {
                        tree.handle_mouse_released();
                        changed = true;
                    }
                // ScrollView：竖/横滚动条滑块拖拽抬起复位（与顶层 registry 同口径）
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_mouse_release(x, y) {
                        changed = true;
                    }
                // TabControl：转发抬起到页内件（Code 扩选/滚动条滑块、页内 Splitter 条等），
                // 冒泡事件（@select / 页内 Splitter @change 等）一并回收上抛。
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.handle_mouse_release(x, y);
                    changed = true;
                    let bubbled = tab.take_pending_events();
                    if !bubbled.is_empty() {
                        self.pending_events.extend(bubbled);
                    }
                }
                // S4：嵌套 Splitter——内层条拖拽结束，按「抬起定值」冒泡内层 @change，
                // 并递归复位更深层子件的按下/拖拽态（其冒泡事件一并回收）。
                if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    dirty.extend(inner.handle_content_mouse_release(x, y));
                    if inner.is_dragging {
                        inner.handle_mouse_release();
                        self.pending_events.push(Event::new(EventType::Change, c.id).with_value(inner.split_ratio));
                        changed = true;
                    }
                    let bubbled = inner.take_pending_events();
                    self.pending_events.extend(bubbled);
                }
                if changed {
                    let (cx, cy) = w.get_position();
                    let (cw, ch) = w.get_size();
                    if cw > 0.0 && ch > 0.0 {
                        dirty.push((cx, cy, cw, ch));
                    }
                }
            }
        }
        dirty
    }

    /// 拖拽续传：把拖拽喂给处于拖拽态的子件（Slider 手柄 / Input 选区 / TextArea 滚条）。
    /// 返回是否有需重绘的变化。
    pub fn handle_content_drag(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        let mut changed = false;
        for c in &self.children {
            let wp = c.widget.clone();
            let cid = c.id;
            if let Ok(mut w) = wp.lock() {
                use crate::operation::hoverable::Hoverable;
                if let Some(sl) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    if sl.is_dragging {
                        let old = sl.value;
                        sl.handle_mouse_move(mx, my);
                        if sl.value != old {
                            self.pending_events.push(Event::new(EventType::Input, cid).with_value(sl.value));
                        }
                        changed = true;
                    }
                } else if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging && !input.is_disabled
                        && input.update_drag_selection(mx, render) {
                            changed = true;
                        }
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if ta.is_dragging {
                        if ta.update_drag_selection(mx, my, render) {
                            changed = true;
                        }
                    } else if ta.is_scrollbar_dragging {
                        ta.scroll_from_drag(my, render);
                        changed = true;
                    }
                } else if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.is_scrollbar_dragging {
                        code.scroll_from_drag(my);
                        changed = true;
                    } else if code.is_dragging && !code.readonly
                        && code.update_drag_selection(mx, my, render) {
                            changed = true;
                        }
                } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        tree.handle_mouse_drag(my);
                        changed = true;
                    }
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 列宽拖拽 / 滚动条拖动 / 文本划选续传（与顶层 registry 同口径）
                    if (table.is_scrollbar_dragging() || table.is_text_pressing())
                        && table.handle_mouse_drag(mx, my) {
                        changed = true;
                    }
                } else if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    let old_y = scroll.scroll_offset;
                    let old_x = scroll.scroll_offset_x;
                    if scroll.is_thumb_dragging {
                        scroll.handle_thumb_drag(my);
                    }
                    if scroll.is_thumb_dragging_x {
                        scroll.handle_thumb_drag_x(mx);
                    }
                    if old_y != scroll.scroll_offset || old_x != scroll.scroll_offset_x {
                        changed = true;
                    }
                } else if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    // 页内件拖拽续传（Code 扩选 / Code 滚动条滑块）：Tab 自述页内拖拽态才转发，
                    // 避免把普通移动当成拖拽触发整页 hover 扫描；冒泡事件（@select 等）一并回收。
                    if tab.is_inner_code_dragging() && tab.handle_content_mouse_move(mx, my) {
                        changed = true;
                    }
                    let bubbled = tab.take_pending_events();
                    if !bubbled.is_empty() {
                        self.pending_events.extend(bubbled);
                    }
                }
                // S4：嵌套 Splitter——内层条处于拖拽态时把移动喂给它（内层自行 relayout），
                // 比例有变化即冒泡内层 @input（事件 id 用内层子件 id，与顶层语义一致）。
                // 未拖内层条时须递归下钻内层的面板子件（与 handle_content_wheel/
                // handle_content_mouse_release 的嵌套臂同款）——设计器编辑区是
                // 「外层 Splitter → 内层 Splitter → Tab → Code」三层嵌套，缺此 else 臂时
                // 外层只扫到内层 Splitter 就终止，页内 Code 滚动条拖拽续传永不可达。
                if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    if inner.is_dragging {
                        let old = inner.split_ratio;
                        inner.handle_mouse_move(mx, my);
                        if (inner.split_ratio - old).abs() > 1e-4 {
                            self.pending_events.push(Event::new(EventType::Input, cid).with_value(inner.split_ratio));
                        }
                        changed = true;
                    } else if inner.has_children() && inner.handle_content_drag(mx, my, render) {
                        changed = true;
                    }
                    let bubbled = inner.take_pending_events();
                    if !bubbled.is_empty() {
                        self.pending_events.extend(bubbled);
                    }
                }
            }
        }
        changed
    }

    /// 悬停转发（回写给子件的 hover 态）。返回是否需重绘。
    /// 当前版本不下钻子件悬停（镜像 Dialog：子件靠按下态反馈），保留签名供后续接入；
    /// 嵌套 Splitter 的条悬停例外——否则内层条不会提亮（S4）。
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let mut changed = false;
        for c in &self.children {
            let inside = if let Ok(w) = c.widget.lock() {
                let (cx, cy) = w.get_position();
                let (cw, ch) = w.get_size();
                mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch
            } else {
                false
            };
            if let Ok(mut w) = c.widget.lock()
                && let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    let was = inner.is_hovered;
                    if inside {
                        inner.handle_mouse_move(mx, my);
                    } else {
                        // 指针已离开该内层矩形：它再也收不到移动事件，悬停态必须就地归零——
                        // 否则条会停在提亮态，且 ② 的光标下钻会读出这个过期形状。
                        inner.clear_bar_hover();
                    }
                    if was != inner.is_hovered {
                        changed = true;
                    }
                }
        }
        changed
    }

    /// 悬浮说明下钻：把鼠标移动喂给面板树中「已开 `code-hover-hints` 或当前正显示悬浮卡」的
    /// Code（含嵌套 Splitter），由 Code 自行按坐标换词/收起；返回是否有状态跃变需宿主标脏。
    /// 默认关闭且无悬浮卡时仅做廉价 downcast 遍历、不绘制任何浮层。
    pub fn handle_content_code_hover(&mut self, mx: f32, my: f32) -> bool {
        let mut changed = false;
        let ptrs = self.children.iter().map(|c| c.widget.clone())
            .chain(self.containers.iter().map(|c| c.widget.clone()))
            .collect::<Vec<_>>();
        for ptr in ptrs {
            let Ok(mut w) = ptr.lock() else { continue };
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                if code.is_hover_open() || code.hover_hints_active() {
                    changed |= code.handle_hover(mx, my);
                }
            } else if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                changed |= inner.handle_content_code_hover(mx, my);
            }
        }
        changed
    }

    /// 悬浮提示下钻：把鼠标移动喂给面板树中的 `Table`（含嵌套 Splitter），
    /// 由 Table 自行更新悬停行/列与「超长截断单元格/表头」Tooltip 状态。
    /// 仅状态跃变时返回 true，供宿主标脏重绘；无 Table 时仅做廉价 downcast 遍历。
    pub fn handle_content_table_hover(&mut self, mx: f32, my: f32) -> bool {
        let mut changed = false;
        let ptrs = self.children.iter().map(|c| c.widget.clone())
            .chain(self.containers.iter().map(|c| c.widget.clone()))
            .collect::<Vec<_>>();
        for ptr in ptrs {
            let Ok(mut w) = ptr.lock() else { continue };
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                changed |= table.handle_mouse_move_changed(mx, my);
            } else if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                changed |= inner.handle_content_table_hover(mx, my);
            }
        }
        changed
    }

    /// 浮层遮挡时强制收起面板内所有已打开的悬浮说明卡；返回是否有可见变化。
    pub fn close_content_code_hover(&mut self) -> bool {
        let mut changed = false;
        let ptrs = self.children.iter().map(|c| c.widget.clone())
            .chain(self.containers.iter().map(|c| c.widget.clone()))
            .collect::<Vec<_>>();
        for ptr in ptrs {
            let Ok(mut w) = ptr.lock() else { continue };
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                if code.is_hover_open() {
                    code.close_hover();
                    changed = true;
                }
            } else if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                changed |= inner.close_content_code_hover();
            }
        }
        changed
    }

    /// 指针离开本层矩形时由宿主调用的悬停归零（拖拽中不归零，`hovered_bar` 需留着
    /// 供条色/光标在指针越出条位时继续表态）。沿链下钻嵌套层，返回是否有可见变化。
    pub fn clear_bar_hover(&mut self) -> bool {
        if self.is_dragging {
            return false;
        }
        let before = self.is_hovered;
        let old_bar = self.hovered_bar;
        let old_button = self.hovered_button;
        self.hovered_bar = None;
        self.hovered_button = None;
        let mut changed = false;
        for c in &self.children {
            if let Ok(mut w) = c.widget.lock()
                && let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    changed |= inner.clear_bar_hover();
                }
        }
        self.update_is_hovered();
        if old_bar != self.hovered_bar || old_button != self.hovered_button {
            self.push_hover_rects(old_bar, old_button);
            self.push_hover_rects(self.hovered_bar, self.hovered_button);
        }
        changed || (before != self.is_hovered)
    }

    /// 嵌套分隔器中是否有条处于悬停（计入外层 `is_hovered`，兼顾内外层两条之间的切换）。
    fn nested_bar_hovered(&self) -> bool {
        self.children.iter().any(|c| {
            c.widget
                .lock()
                .ok()
                .and_then(|w| w.as_any().downcast_ref::<Splitter>().map(|s| s.is_hovered))
                .unwrap_or(false)
        })
    }

    /// 嵌套分隔器中是否有条正被拖动（外层据此对外报告按下态）。
    fn nested_dragging(&self) -> bool {
        self.children.iter().any(|c| {
            c.widget
                .lock()
                .ok()
                .and_then(|w| w.as_any().downcast_ref::<Splitter>().map(|s| s.is_dragging))
                .unwrap_or(false)
        })
    }

    fn update_is_hovered(&mut self) {
        self.is_hovered = self.hovered_bar.is_some() || self.nested_bar_hovered();
    }

    /// 清除除 `keep` 外所有子件的输入焦点。返回是否有子件原本处于聚焦态。
    fn clear_focus_except(&mut self, keep: Option<&WidgetPtr>) -> bool {
        let mut had_focus = false;
        for c in &self.children {
            if let Some(k) = keep
                && std::sync::Arc::ptr_eq(k, &c.widget) {
                    continue;
                }
            if let Ok(mut w) = c.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    had_focus |= input.is_focused;
                    if input.is_focused && input.is_number {
                        let before = input.text.clone();
                        input.normalize_number();
                        if input.text != before && c.id != 0 {
                            let v = input.text.clone();
                            self.pending_events.push(Event::new(EventType::Change, c.id).with_value(v));
                        }
                    }
                    input.set_focused(false);
                }
                if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    had_focus |= ta.is_focused;
                    ta.set_focused(false);
                }
                // 页内 Code 的焦点归 Tab 持有，Tab 换页/失焦时需沿链清掉
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    had_focus |= code.is_focused;
                    code.set_focused(false);
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    had_focus |= tab.clear_input_focus();
                }
                // S4：嵌套 Splitter 的孙件焦点归内层持有，需沿链一并清除
                if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                    had_focus |= inner.clear_input_focus();
                }
            }
        }
        if keep.is_none() {
            self.focused_child = None;
        }
        had_focus
    }

    /// 当前聚焦子件是否文本输入（供 registry 判定是否有输入焦点）。
    /// S4：聚焦目标可能是嵌套 Splitter（孙件输入焦点归最内层持有），需沿链下钻。
    pub fn has_focused_input(&self) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        if let Ok(w) = wp.lock() {
            if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                return input.is_focused;
            }
            if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                return ta.is_focused;
            }
            // 设计器编辑区为多层 Splitter → Tab → Code：Tab 页内输入聚焦需能被外层
            // Splitter 识别，否则焦点登记在中间层断掉，后续字符/按键/IME 全链失效。
            if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                && tab.has_focused_input() {
                    return true;
            }
            if let Some(code) = w.as_any().downcast_ref::<crate::component::widget::code::Code>() {
                return code.is_focused && !code.readonly;
            }
            if let Some(inner) = w.as_any().downcast_ref::<Splitter>() {
                return inner.has_focused_input();
            }
        }
        false
    }

    /// 清除面板内输入子件的焦点（供内容宿主/registry 的失焦与「单一输入源」路径调用）。
    /// 返回是否原存在聚焦（供调用方决定是否重绘）。
    pub fn clear_input_focus(&mut self) -> bool {
        let had = self.has_focused_input();
        self.clear_focus_except(None);
        had
    }

    /// 聚焦子件的软键盘类型，供 registry 写入 ime_mode。
    pub fn ime_mode(&self) -> u8 {
        if let Some(wp) = self.focused_child.as_ref()
            && let Ok(w) = wp.lock() {
                if let Some(inner) = w.as_any().downcast_ref::<Splitter>() {
                    return inner.ime_mode();
                }
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
        0
    }

    /// 光标闪烁帧驱动（转发给聚焦文本输入），返回是否有可见变化需重绘。
    pub fn tick_cursor(&mut self) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        if let Ok(mut w) = wp.lock() {
            // S4：聚焦目标为嵌套 Splitter 时沿链下钻（孙件光标由其所属内层驱动）
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                return inner.tick_cursor();
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                && input.is_focused { return input.tick_cursor(); }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused { return ta.tick_cursor(); }
        }
        false
    }

    /// 转发字符输入到聚焦子件。返回是否命中。
    pub fn handle_char_input(&mut self, ch: char) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|c| std::sync::Arc::ptr_eq(&c.widget, &wp)).map(|c| c.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            // S4：聚焦目标为嵌套 Splitter 时把字符整链下钻（内层自持输入框与子件冒泡）
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                let hit = inner.handle_char_input(ch);
                let bubbled = inner.take_pending_events();
                self.pending_events.extend(bubbled);
                return hit;
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.insert_char(ch);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused && !ta.is_readonly {
                    if ch == '\n' || ch == '\r' { ta.insert_newline(); } else { ta.insert_char(ch); }
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(ta.text.clone()));
                    }
                    return true;
                }
            // Tab → 页内 Code 等聚焦输入件（设计器编辑区：Splitter → Tab → Code）
            if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                && tab.handle_char_input(ch) {
                    self.pending_events.extend(tab.take_pending_events());
                    return true;
                }
            // 顶层 Code 子件
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                && code.is_focused && !code.readonly {
                    code.insert_char(ch);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(code.text.clone()));
                        self.pending_events.push(Event::new(EventType::CursorChange, cid)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                    }
                    return true;
                }
        }
        false
    }

    /// 转发按键到聚焦子件。返回是否命中。
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|c| std::sync::Arc::ptr_eq(&c.widget, &wp)).map(|c| c.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            // S4：聚焦目标为嵌套 Splitter 时把按键整链下钻
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                let hit = inner.handle_key_event(key, mods);
                let bubbled = inner.take_pending_events();
                self.pending_events.extend(bubbled);
                return hit;
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    if key == "Enter" {
                        if cid != 0 {
                            self.pending_events.push(Event::new(EventType::Confirm, cid).with_value(input.text.clone()));
                        }
                        return true;
                    }
                    if input.handle_key(key) {
                        if matches!(key, "Backspace" | "Delete" | "Ctrl+x" | "Ctrl+v") && cid != 0 {
                            self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                        }
                        return true;
                    }
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused {
                    return ta.handle_key(key, mods);
                }
            // Tab → 页内 Code 命名按键（含 Ctrl+Space 唤出提示、↑↓/Enter/Tab 选择补全、Esc 收起）
            if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                && tab.handle_key_event(key, mods) {
                    self.pending_events.extend(tab.take_pending_events());
                    return true;
                }
            // 顶层 Code 子件
            if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                && code.is_focused && code.handle_key(key) {
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(code.text.clone()));
                        self.pending_events.push(Event::new(EventType::CursorChange, cid)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                    }
                    return true;
                }
        }
        false
    }

    /// 转发 IME 预编辑。返回是否命中。
    pub fn handle_ime_preedit(&mut self, text: &str) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        if let Ok(mut w) = wp.lock() {
            // S4：聚焦目标为嵌套 Splitter 时把预编辑整链下钻
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                return inner.handle_ime_preedit(text);
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused { input.set_ime_preedit(Some(text.to_string())); return true; }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused { ta.set_ime_preedit(Some(text.to_string())); return true; }
        }
        false
    }

    /// 转发 IME 提交。返回是否命中。
    pub fn handle_ime_commit(&mut self, text: &str) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|c| std::sync::Arc::ptr_eq(&c.widget, &wp)).map(|c| c.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            // S4：聚焦目标为嵌套 Splitter 时把提交整链下钻
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                let hit = inner.handle_ime_commit(text);
                let bubbled = inner.take_pending_events();
                self.pending_events.extend(bubbled);
                return hit;
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused && !ta.is_readonly {
                    ta.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(ta.text.clone()));
                    }
                    return true;
                }
        }
        false
    }

    /// 转发异步粘贴回投结果到聚焦子件（Web 剪贴板读取是 Promise，结果经主循环回到这里）。
    /// S4：聚焦目标为嵌套 Splitter 时把回投整链下钻。返回是否有子件消费（需重绘）。
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        let wp = match self.focused_child.as_ref() {
            Some(w) => w.clone(),
            None => return false,
        };
        let cid = self.children.iter().find(|c| std::sync::Arc::ptr_eq(&c.widget, &wp)).map(|c| c.id).unwrap_or(0);
        if let Ok(mut w) = wp.lock() {
            if let Some(inner) = w.as_any_mut().downcast_mut::<Splitter>() {
                let hit = inner.handle_paste_result(text);
                let bubbled = inner.take_pending_events();
                self.pending_events.extend(bubbled);
                return hit;
            }
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && input.paste_pending {
                    let ok = input.apply_paste_result(text);
                    if ok && cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                    }
                    return ok;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                && ta.is_focused && ta.paste_pending {
                    let ok = ta.apply_paste_result(text);
                    if ok && cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(ta.text.clone()));
                    }
                    return ok;
                }
        }
        false
    }
}

impl Clickable for Splitter {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        // ③：折叠按钮**先于**条命中——按钮就贴在条上，不先判则永远被当成按条起拖。
        // 折叠不进入拖拽态，也不留双击记录（与双击复位互不干扰）。
        if let Some((i, side)) = self.hit_collapse(mx, my) {
            self.toggle_collapse(i, side);
            self.last_bar_press = None;
            self.hovered_button = Some((i, side));
            return true;
        }
        if let Some(i) = self.hit_bar(mx, my) {
            // S2：双击复位——同一条在 350ms 内连续按下→回写默认比例，不拖拽（消费事件）
            let now = crate::common::time_compat::Instant::now();
            if let Some((j, when)) = self.last_bar_press
                && j == i && now.duration_since(when).as_millis() < 350 {
                    if i < self.boundaries.len() && i < self.default_boundaries.len() {
                        self.boundaries[i] = self.default_boundaries[i];
                        self.split_ratio = self.boundaries[i];
                        // ③：复位回到默认布局，折叠态与快照一并清除（否则箭头与几何不一致）
                        if let Some(slot) = self.collapsed.get_mut(i) { *slot = None; }
                        if let Some(slot) = self.collapse_saved.get_mut(i) { *slot = None; }
                    }
                    self.last_bar_press = None;
                    self.is_dragging = false;
                    self.dragging_bar = None;
                    self.relayout();
                    return true; // 双击消费，不起拖
                }
            self.last_bar_press = Some((i, now));
            self.is_dragging = true;
            self.dragging_bar = Some(i);
            self.split_ratio = self.boundaries.get(i).copied().unwrap_or(self.split_ratio);
            return true;
        }
        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.dragging_bar = None;
        // 不擦除 last_bar_press——留给下一次按下做双击判定，抬起不是新按下。
    }

    fn is_pressed(&self) -> bool {
        self.is_dragging || self.nested_dragging()
    }
}

impl Hoverable for Splitter {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let old_bar = self.hovered_bar;
        let old_button = self.hovered_button;
        if self.is_dragging {
            self.update_ratio_from_position(mx, my);
        }
        // ③：折叠按钮悬停态每轮重算（拖拽中不提亮按钮）；条悬停仍照算，两者共存在条上不冲突
        self.hovered_button = if self.is_dragging { None } else { self.hit_collapse(mx, my) };
        self.hovered_bar = self.hit_bar(mx, my);
        // S4：嵌套 Splitter 的条同样提亮——未拖任何条时把悬停下钻给命中的内层，
        // 并把「内层有悬停」计入自身 is_hovered，使 registry 的悬停态变化判定能标脏重绘。
        if !self.is_dragging {
            self.handle_content_mouse_move(mx, my);
        }
        self.update_is_hovered();
        if old_bar != self.hovered_bar || old_button != self.hovered_button {
            self.push_hover_rects(old_bar, old_button);
            self.push_hover_rects(self.hovered_bar, self.hovered_button);
        }
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Splitter {
    /// 完整渲染：绘制全部面板 + 容器背景 + 全部分隔条 + 指示点 + 子件
    fn render_full(&self, render: &mut dyn Render, theme: &crate::theme::Theme) {
        // 面板底色：DSL background-color 覆写优先，否则走主题 surface_color 派生
        let panel_style = self
            .background_color
            .clone()
            .unwrap_or(ColorStyle::Color(theme.surface_color));

        // 逐面板绘制背景（S2 支持 N 个）
        for j in 0..self.panel_count.max(1) {
            let (px, py, pw, ph) = self.panel_rect(j);
            if pw > 0.0 && ph > 0.0 {
                let rect = Rectangle::new(px as i32, py as i32, pw as i32, ph as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(panel_style.clone()));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            }
        }

        // 上面已用纯色铺满全部面板底色（擦掉其中嵌套 ScrollView 上一帧的内容像素）。
        // 在渲染容器与子件期间置位宿主铺底守卫：使兄弟面板内「本帧未滚动」的 ScrollView
        // 不得命中「无变化早退 / 局部重绘」，必须重画内容覆盖白底，避免滚轮/悬停/拖动
        // 某面板滚动条触发 Splitter 增量重绘时把其他面板刷成白屏；而本帧正在滚动的
        // ScrollView 仍走条带 blit 路径（冗余底色由渲染器的滚动压制表处理）。
        let _host_coat = crate::component::widget::scrollview::HostCoatRepaintGuard::begin();

        // Path A：绘制容器背景（在 panel bg 之后、bars 之前），按面板矩形裁剪。
        // 容器（VLayout/HLayout）可能有自身的 background-color，需画在面板之上。
        for panel in 0..self.panel_count.max(1) {
            let cts: Vec<&ContainerWidget> = self.containers.iter().filter(|ct| ct.panel == panel).collect();
            if cts.is_empty() {
                continue;
            }
            let (px, py, pw, ph) = self.panel_rect(panel);
            render.push_clip_f32(px, py, pw, ph);
            for ct in &cts {
                if let Ok(w) = ct.widget.lock() {
                    render_child_in_alpha(&**w, render, ct.id);
                }
            }
            render.pop_clip();
        }

        // 逐条绘制分隔条（拖拽中的条呈 primary、悬停条提亮）
        for i in 0..self.boundaries.len() {
            self.render_bar_at(i, render, theme);
        }

        // 绘制子件（S1 容器化）：子件已含绝对坐标，在面板与分隔条之上自绘。
        // 按面板分组并施加**面板矩形裁剪**：子件常会画越自身矩形（单行 Label 的底色/文本宽度
        // 取 max(控件宽, 实测文本宽)、TextArea 换行缓存滞后等），而分隔条先于子件绘制，溢出
        // 像素会把相邻的条直接盖掉（表现为“分隔条被内容覆盖”）。`panel_rect` 已靠条一侧内缩
        // 半个条厚，裁到它即可保证子件永不侵犯条所在像素；反向把条改画到子件之上则会让条
        // 盖住面板内容，故采用裁剪。
        for panel in 0..self.panel_count.max(1) {
            let idxs: Vec<usize> = self.children.iter().enumerate()
                .filter(|(_, c)| c.panel == panel)
                .map(|(i, _)| i)
                .collect();
            if idxs.is_empty() {
                continue;
            }
            let (px, py, pw, ph) = self.panel_rect(panel);
            render.push_clip_f32(px, py, pw, ph);
            for &i in &idxs {
                if let Ok(w) = self.children[i].widget.lock() {
                    render_child_in_alpha(&**w, render, self.children[i].id);
                }
            }
            render.pop_clip();
        }

        // ③：折叠按钮画在子件**之后**——按钮比条厚宽（横跨两侧，部分落在面板矩形内），
        // 而子件按面板矩形裁剪并在条之后绘制，先画箭头会被面板内容盖住（表现为箭头缺一半）。
        if self.collapsible {
            for i in 0..self.boundaries.len() {
                for side in [CollapseSide::Prev, CollapseSide::Next] {
                    self.render_collapse_button(i, side, render, theme);
                }
            }
        }
    }

    /// 绘制第 `i` 条分隔条 + 指示点（拖拽中条=primary，悬停条提亮）
    fn render_bar_at(&self, i: usize, render: &mut dyn Render, theme: &crate::theme::Theme) {
        let (bx, by, bw, bh) = self.bar_rect_at(i);
        let dragging = self.is_dragging && self.dragging_bar == Some(i);
        let hovered = self.hovered_bar == Some(i);
        // 基础条色：DSL bar-color 覆写优先，否则走主题 border_color 派生
        let base_bar = self.bar_color.unwrap_or(theme.border_color);
        let bar_color = if dragging {
            theme.primary_color
        } else if hovered {
            Self::lighten(base_bar, 0.25)
        } else {
            base_bar
        };
        let bar_rect = Rectangle::new(bx as i32, by as i32, bw as i32, bh as i32);
        let bar_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bar_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bar_rect, bar_draw_attr)));

        // 绘制分隔条上的拖拽指示点（由条色派生亮态，非硬编码）
        let dot_color = if dragging || hovered {
            Self::lighten(base_bar, 0.6)
        } else {
            Self::lighten(base_bar, 0.35)
        };
        let dot_cx = bx + bw / 2.0;
        let dot_cy = by + bh / 2.0;
        let dot_size = 2.0;
        let dot_gap = 6.0;

        match self.direction {
            SplitDirection::Horizontal => {
                for offset in [-dot_gap, 0.0, dot_gap] {
                    let dot_y = dot_cy + offset;
                    let dot_rect = Rectangle::new(
                        (dot_cx - dot_size / 2.0) as i32,
                        (dot_y - dot_size / 2.0) as i32,
                        dot_size as i32,
                        dot_size as i32,
                    );
                    let dot_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect, dot_draw_attr)));
                }
            }
            SplitDirection::Vertical => {
                for offset in [-dot_gap, 0.0, dot_gap] {
                    let dot_x = dot_cx + offset;
                    let dot_rect = Rectangle::new(
                        (dot_x - dot_size / 2.0) as i32,
                        (dot_cy - dot_size / 2.0) as i32,
                        dot_size as i32,
                        dot_size as i32,
                    );
                    let dot_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(dot_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(dot_rect, dot_draw_attr)));
                }
            }
        }
    }

    /// ③：绘制条上的折叠箭头（IDEA 工具窗风：朝被收起面板的一侧指；已折叠时翻向，表达可展开）。
    /// 底色走主题文本色（箭头横跨条与面板底色，走条色在浅面板上对比不足），悬停走 primary。
    fn render_collapse_button(&self, i: usize, side: CollapseSide, render: &mut dyn Render, theme: &crate::theme::Theme) {
        use huiyu_gui_graphics::basic_shape::point::Point;
        use huiyu_gui_graphics::basic_shape::triangle::Triangle;

        let (rx, ry, rw, rh) = self.collapse_rect(i, side);
        let cx = rx + rw / 2.0;
        let cy = ry + rh / 2.0;
        let a = 4.0_f32;
        let collapsed = self.collapsed_side(i) == Some(side);
        // (主轴, 折叠侧, 已折叠) → 三个顶点。未折叠：箭头指向待收起的那侧；已折叠：反向。
        let points: [(f32, f32); 3] = match (self.direction, side, collapsed) {
            (SplitDirection::Horizontal, CollapseSide::Prev, false)
            | (SplitDirection::Horizontal, CollapseSide::Next, true) => {
                [(cx - a, cy), (cx + a, cy - a), (cx + a, cy + a)]
            }
            (SplitDirection::Horizontal, CollapseSide::Prev, true)
            | (SplitDirection::Horizontal, CollapseSide::Next, false) => {
                [(cx + a, cy), (cx - a, cy - a), (cx - a, cy + a)]
            }
            (SplitDirection::Vertical, CollapseSide::Prev, false)
            | (SplitDirection::Vertical, CollapseSide::Next, true) => {
                [(cx, cy - a), (cx - a, cy + a), (cx + a, cy + a)]
            }
            (SplitDirection::Vertical, CollapseSide::Prev, true)
            | (SplitDirection::Vertical, CollapseSide::Next, false) => {
                [(cx, cy + a), (cx - a, cy - a), (cx + a, cy - a)]
            }
        };
        let hovered = self.hovered_button == Some((i, side));
        let color = if hovered { theme.primary_color } else { theme.on_surface_color };
        let tri = Triangle {
            p1: Point::new(points[0].0 as i32, points[0].1 as i32),
            p2: Point::new(points[1].0 as i32, points[1].1 as i32),
            p3: Point::new(points[2].0 as i32, points[2].1 as i32),
        };
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Triangle(ShapeAttr(tri, draw_attr)));
    }
}

/// Splitter 的运行期态快照载荷。
///
/// 只放折叠相关两个字段：`boundaries`（拖定比例）已有 `get_all_splitter_ratios` 在搬运，不重复认领；
/// `collapsed` 是 `#[bind(skip)]`、且 `Splitter::set_attr` 只认 ratio/min-ratio/max-ratio（**无绑定通道**），
/// 不搬则点折叠条后最大化/还原就弹回展开，且已回注的边界会与复位的折叠标志语义错位（箭头指反）。
/// `collapse_saved` 一并搬运，否则重建后展开会回落到默认均分而非折叠前的比例。
pub struct SplitterRuntimeState {
    /// 逐条折叠侧（`None`=未折叠），长度 = 分隔条数
    pub collapsed: Vec<Option<CollapseSide>>,
    /// 折叠前该条的比例快照（长度同 `collapsed`）
    pub collapse_saved: Vec<Option<f32>>,
    /// 当前聚焦内容子件的 widget id（0=无）。整树重建（布局绑定重放/resize）会
    /// 新建 Splitter 实例并把 `focused_child` 置空，而叶子输入件（如 Tab 页内 Code）
    /// 的 `is_focused` 已由各自运行期态回注恢复；若不保存这条指针链，字符/按键/IME
    /// 在 `handle_char_input` 第一步就因 `focused_child=None` 断掉（设计器编辑区
    /// 多层 Splitter → Tab → Code 即此结构）。
    pub focused_child_id: u64,
}

impl Widget for Splitter {
    /// 交出各面板内全部子件，供运行期态快照/回注递归下钻（与 `inner_widget_entries` 同源）。
    /// 折叠态 `collapsed` 需按本件 id 回注，而 Splitter 本身常嵌在 ScrollView/Tab 内，
    /// 不覆写本钩子则嵌套件抓不到也放不回。
    fn child_widget_entries(&self) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        self.inner_widget_entries()
    }

    fn runtime_state_snapshot(
        &self,
        _bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        let focused_child_id = self.focused_child.as_ref()
            .and_then(|fc| self.children.iter().find(|c| std::sync::Arc::ptr_eq(&c.widget, fc)).map(|c| c.id))
            .unwrap_or(0);
        // 未折叠且无聚焦子件时不交载荷：绝大多数 Splitter 无需回注，避免逐帧白标脏。
        if self.collapsed.iter().all(|c| c.is_none()) && focused_child_id == 0 {
            return None;
        }
        Some(Box::new(SplitterRuntimeState {
            collapsed: self.collapsed.clone(),
            collapse_saved: self.collapse_saved.clone(),
            focused_child_id,
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<SplitterRuntimeState>() else { return };
        let want = self.boundaries.len();
        // 取交集长度：面板数变了（热重载增删面板）时只搬到哪里算哪里，不越界写。
        self.collapsed.resize(want, None);
        self.collapsed.truncate(want);
        self.collapse_saved.resize(want, None);
        self.collapse_saved.truncate(want);
        for (i, slot) in self.collapsed.iter_mut().enumerate() {
            *slot = st.collapsed.get(i).copied().flatten();
        }
        for (i, slot) in self.collapse_saved.iter_mut().enumerate() {
            *slot = st.collapse_saved.get(i).copied().flatten();
        }
        // 按稳定的 widget id 把焦点链重新挂到新树对应子件（例如内层 Splitter / Tab）。
        self.focused_child = if st.focused_child_id != 0 {
            self.children.iter()
                .find(|c| c.id == st.focused_child_id)
                .map(|c| c.widget.clone())
        } else {
            None
        };
        self.relayout();
    }
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        // 整树帧 / 拖拽帧 / 无局部提示时：完整重绘全部面板 + 容器 + 分隔条 + 子件，
        // 面板背景覆盖整个组件矩形，天然清除分隔条旧位置。
        // 悬停提亮帧由 `dirty_region_hint` 把增量重绘裁到旧/新条带，不进这条全画路径。
        self.render_full(render, &theme);
    }

    /// C3 局部脏区钩子：仅条/折叠按钮悬停态跃变时自述旧/新条带矩形。
    /// 拖拽会改变面板几何与全部子件位置，返回 `None` 保留完整重绘。
    fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> {
        if self.is_dragging || self.nested_dragging() {
            self.hover_dirty_rects.borrow_mut().clear();
            self.anim_dirty_rects.borrow_mut().clear();
            return None;
        }
        let rects = self.take_hover_dirty_rects();
        if rects.is_empty() { None } else { Some(rects) }
    }

    /// 面板子件 id 明细：按建件时旁挂的 DSL `id:`（[`SplitterChild::dsl_id`] /
    /// [`ContainerWidget::dsl_id`]）逐条交出，并逐子件**继续下钻**——面板内再套 Splitter/
    /// Tab/ScrollView 等容器时其内部件同样可命中。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        let mut named: Vec<(String, WidgetPtr)> = self.children.iter()
            .filter(|c| !c.dsl_id.is_empty())
            .map(|c| (c.dsl_id.clone(), c.widget.clone()))
            .collect();
        named.extend(self.containers.iter()
            .filter(|ct| !ct.dsl_id.is_empty())
            .map(|ct| (ct.dsl_id.clone(), ct.widget.clone())));
        let mut all: Vec<WidgetPtr> = self.children.iter().map(|c| c.widget.clone()).collect();
        all.extend(self.containers.iter().map(|ct| ct.widget.clone()));
        for w in all {
            if let Ok(cw) = w.lock() {
                named.extend(cw.inner_dsl_entries());
            }
        }
        named
    }

    /// 光标形状——悬停/拖拽分隔条时请求主轴调整光标（水平布局=竖直条=col-resize）。
    ///
    /// 形状由已算好的 `hovered_bar`/`dragging_bar` 推导（不重复做命中测试）；再下钻子件，
    /// 使面板内嵌套 Splitter（S4）与面板内 ScrollView 里的条无需注册表感知层级。
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        use crate::operation::cursor::CursorShape;
        // ③：折叠按钮优先——它是可点控件，指在条上也该报手型而非调整光标
        if self.hovered_button.is_some() {
            return Some(CursorShape::Pointer);
        }
        if self.hovered_bar.is_some() || self.dragging_bar.is_some() {
            return Some(match self.direction {
                SplitDirection::Horizontal => CursorShape::ColResize,
                SplitDirection::Vertical => CursorShape::RowResize,
            });
        }
        for c in &self.children {
            if let Ok(w) = c.widget.lock()
                && let Some(shape) = w.cursor_shape() {
                    return Some(shape);
                }
        }
        None
    }

    fn set_position(&mut self, x: f32, y: f32) {
        let dx = x - self.x;
        let dy = y - self.y;
        self.x = x;
        self.y = y;
        // 面板子件（含嵌套 Splitter 的孙件）都按**绝对坐标**自绘，不随宿主平移：
        // ScrollView 渲染时临时 `set_position` 平移内容再复原，只改自身 x/y 会让
        // 面板子件留在滚动前的位置（实机表现为滚动后区域文字/内层条错位）。
        if dx != 0.0 || dy != 0.0 {
            self.translate_children(dx, dy);
        }
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        // 尺寸变化等价于面板矩形变化，按新几何重排子件（含级联嵌套层）。
        self.relayout();
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    /// 按 id 取面板子件，供拖拽总线寻址 Splitter 面板内声明了
    /// `draggable`/`drop-target` 的组件。面板子件由 `relayout` 直接安置在**窗口坐标**
    /// （无滚动），故折算量恒为 `(0,0)`；面板内再套 ScrollView/Tab 时沿祖先链累加其偏移。
    fn host_dnd_child_caps(&self) -> &[(u64, bool, bool)] {
        &self.content_dnd_caps
    }

    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(child) = self.children.iter().find(|c| c.id == id) {
            return Some((child.widget.clone(), (0.0, 0.0)));
        }
        for child in &self.children {
            if let Ok(cw) = child.widget.lock()
                && let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
        }
        None
    }

    /// 运行期属性绑定（`{{field}}` 回写 / `set_attr` 命令式）：
    /// ratio/min-ratio/max-ratio 均需按区间夹取，direction 需解枚，均不走派生宏。
    /// 静态字面量属性仍由 `create_widget` 工厂臂显式读取（双路径铁律）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "ratio" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_split_ratio(v);
                }
                return;
            }
            "min-ratio" | "min_ratio" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    // 维持 min <= max 不变式（clamp 要求下界不高于上界，否则 panic）
                    self.min_ratio = v.clamp(0.0, self.max_ratio);
                    // 下限抬高后经 set_split_ratio 重夹 boundaries[0] 与当前比例
                    let cur = self.split_ratio;
                    self.set_split_ratio(cur);
                }
                return;
            }
            "max-ratio" | "max_ratio" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.max_ratio = v.clamp(self.min_ratio, 1.0);
                    let cur = self.split_ratio;
                    self.set_split_ratio(cur);
                }
                return;
            }
            "direction" => {
                match value.to_lowercase().as_str() {
                    "vertical" | "v" => self.set_direction(SplitDirection::Vertical),
                    "horizontal" | "h" => self.set_direction(SplitDirection::Horizontal),
                    _ => {}
                }
                // 主轴方向变化后面板矩形需按新轴长重排（boundaries 为比例故仍有效）；
                // 面板 px 下限已由 set_direction → refresh_panel_min 按新主轴重解。
                self.relayout();
                return;
            }
            _ => {}
        }
        // 其余可解析字段（bar-thickness 等）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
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
}

impl crate::component::widget::widget_trait::Clickable for Splitter {
    fn on_click(&mut self) {}
    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(test)]
include!("../../../core_tests/component/widget/splitter.rs");
