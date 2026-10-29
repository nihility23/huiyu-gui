//! 分隔器控件模块
//! 提供可拖拽的分隔条，用于分隔两个可视区域

use crate::component::widget::widget_trait::Widget;
use crate::component::widget::widget_trait::WidgetPtr;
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
pub struct SplitterChild {
    /// 子组件实例
    pub widget: WidgetPtr,
    /// 子组件 component.id（事件源 id，供 callback_handlers / 数据绑定按 id 命中）
    pub id: u64,
    /// 组件标签（供 downcast 分发）
    pub tag: String,
    /// `@click` 处理器名（内部 Button 点击时以事件 value 冒泡）
    pub click_handler: Option<String>,
    /// 所属面板索引（0=左/上，1=右/下）
    pub panel: usize,
    /// 固定高度（Some=按 px 占位；None=按 weight 参与剩余分配）
    pub h_fixed: Option<f32>,
    /// 权重（h_fixed 为 None 时生效，<=0 视为 1）
    pub weight: f32,
}

/// 分隔方向
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SplitDirection {
    /// 水平分隔（左右布局，分隔条垂直，可左右拖拽）
    Horizontal,
    /// 垂直分隔（上下布局，分隔条水平，可上下拖拽）
    Vertical,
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
    /// 当前聚焦的文本子件（Input/TextArea 打字/按键转发目标）
    #[bind(skip)]
    focused_child: Option<WidgetPtr>,
    /// 子件冒泡的语义事件（@click/@change/@input，供 registry 取出后派发）
    #[bind(skip)]
    pending_events: Vec<Event>,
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
    /// S2：当前正在拖拽的分隔条索引（`is_dragging` 为真时有效）。
    #[bind(skip)]
    pub dragging_bar: Option<usize>,
    /// S2：当前悬停的分隔条索引（供逐条高亮）。
    #[bind(skip)]
    pub hovered_bar: Option<usize>,
    /// S2：双击检测——上次按下命中的条索引与时刻。
    #[bind(skip)]
    last_bar_press: Option<(usize, crate::common::time_compat::Instant)>,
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
            focused_child: None,
            pending_events: Vec::new(),
            panel_count: 2,
            boundaries: vec![0.5],
            default_boundaries: vec![0.5],
            panel_min_px: vec![0.0, 0.0],
            dragging_bar: None,
            hovered_bar: None,
            last_bar_press: None,
        }
    }

    pub fn set_direction(&mut self, direction: SplitDirection) {
        self.direction = direction;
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

    /// 计算第 `i` 条允许的比例区间 `[lo, hi]`：受相邻条不交叉 + 相邻面板 min px
    /// + （二面板且单条时）全局 min/max ratio 共同约束。
    fn bar_bounds(&self, i: usize) -> (f32, f32) {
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
        if n == 2 && bars == 1 {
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

    /// 兼容旧接口：第一条分隔条矩形。
    #[allow(dead_code)]
    fn bar_rect(&self) -> (f32, f32, f32, f32) { self.bar_rect_at(0) }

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

    /// 兼容旧接口：是否命中任一分隔条。
    #[allow(dead_code)]
    fn is_on_bar(&self, mx: f32, my: f32) -> bool { self.hit_bar(mx, my).is_some() }

    /// 拖拽续传：把当前拖拽条跟到鼠标主轴投影（按 `bar_bounds` 夹取）。
    fn update_ratio_from_position(&mut self, mx: f32, my: f32) {
        let i = match self.dragging_bar { Some(i) => i, None => return };
        if i >= self.boundaries.len() { return; }
        let frac = self.axis_frac_at(mx, my);
        let v = self.clamp_bar_frac(i, frac);
        self.boundaries[i] = v;
        self.split_ratio = v;
        self.relayout();
    }

    // ==================== S1 容器化：子件构建 / 重排 / 下钻 / 冒泡 ====================

    /// 由 DSL 子节点构建面板子件（S2 支持 N 个面板）。
    ///
    /// - 存在 `SplitterPanel` 子标签：按出现顺序映射到面板 0/1/…，其子件为该面板内容；
    /// - 否则隐式：每个直接子件各占一个面板（子件为布局容器则展开其子入同一面板）。
    /// 每面板可带 `min-width`（水平）/`min-height`（垂直）px 下限。面板内子件按竖排
    /// 堆叠（固定高 + 权重/填充分剩余），宽度铺满面板。
    pub fn build_children(&mut self, kids: &[Component]) {
        self.children.clear();
        // (面板索引, 该面板承载子件, 主轴最小 px)
        let mut plan: Vec<(usize, Vec<Component>, f32)> = Vec::new();
        let has_panel = kids.iter().any(|k| k.tag == "SplitterPanel");
        if has_panel {
            let mut pi = 0usize;
            for k in kids.iter() {
                if k.tag == "SplitterPanel" {
                    plan.push((pi, k.children.clone(), Self::read_panel_min(k, self.direction)));
                    pi += 1;
                }
            }
        } else {
            for (i, k) in kids.iter().enumerate() {
                let hosted = if Self::is_layout_container(&k.tag) {
                    k.children.clone()
                } else {
                    vec![k.clone()]
                };
                plan.push((i, hosted, Self::read_panel_min(k, self.direction)));
            }
        }
        self.panel_count = plan.len().max(2);
        self.panel_min_px = vec![0.0; self.panel_count];
        for &(pi, _, mp) in plan.iter() {
            if pi < self.panel_count {
                self.panel_min_px[pi] = mp;
            }
        }
        self.init_boundaries();
        for (panel, hosted, _) in plan {
            for c in hosted.iter() {
                self.create_and_push(c, panel);
            }
        }
        self.relayout();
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
    }

    /// 读取 SplitterPanel/子件的 `min-width`（水平）或 `min-height`（垂直）作为主轴最小尺寸。
    fn read_panel_min(c: &Component, dir: SplitDirection) -> f32 {
        let key = match dir {
            SplitDirection::Horizontal => "min-width",
            SplitDirection::Vertical => "min-height",
        };
        Self::attr_px(c, key).unwrap_or(0.0)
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
            let h_fixed = Self::attr_px(c, "height");
            let weight = Self::attr_weight(c, "weight").unwrap_or(1.0);
            self.children.push(SplitterChild {
                widget,
                id: c.id,
                tag: c.tag.clone(),
                click_handler,
                panel,
                h_fixed,
                weight,
            });
        }
    }

    /// 按当前面板矩形重排所有子件（构建 / 拖拽比例变化 / 尺寸变化后调用）。
    /// 固定高子件先占位，剩余高度按权重在弹性子件间分配；宽度铺满面板。
    pub fn relayout(&mut self) {
        if self.children.is_empty() {
            return;
        }
        for panel in 0..self.panel_count.max(1) {
            let (px, py, pw, ph) = self.panel_rect(panel);
            let idxs: Vec<usize> = self.children.iter().enumerate()
                .filter(|(_, ch)| ch.panel == panel)
                .map(|(i, _)| i)
                .collect();
            if idxs.is_empty() {
                continue;
            }
            let mut fixed_total = 0.0f32;
            let mut weight_total = 0.0f32;
            for &i in &idxs {
                let ch = &self.children[i];
                match ch.h_fixed {
                    Some(h) => fixed_total += h,
                    None => weight_total += ch.weight.max(0.0),
                }
            }
            let remaining = (ph - fixed_total).max(0.0);
            let mut cur_y = py;
            for &i in &idxs {
                let (h, advance_fixed) = {
                    let ch = &self.children[i];
                    match ch.h_fixed {
                        Some(h) => (h, true),
                        None => {
                            if weight_total > 0.0 {
                                (remaining * ch.weight.max(0.0) / weight_total, false)
                            } else {
                                (0.0, true)
                            }
                        }
                    }
                };
                if let Ok(mut w) = self.children[i].widget.lock() {
                    w.set_position(px, cur_y);
                    w.set_size(pw.max(0.0), h.max(0.0));
                }
                let _ = advance_fixed;
                cur_y += h;
            }
        }
    }

    /// 取出并清空子件冒泡的语义事件。
    pub fn take_pending_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// 按 component id 在子件中查找 widget（供数据绑定/属性下钻）。
    pub fn find_widget_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.children.iter().find(|c| c.id == widget_id).map(|c| c.widget.clone())
    }

    /// 返回所有子件的 (id, widget)（供 registry 重建时收集数据绑定）。
    pub fn inner_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        self.children.iter().map(|c| (c.id, c.widget.clone())).collect()
    }

    /// 下钻设置子件属性（`{{}}` 绑定推送到 Splitter 内部组件时经 registry 兜底调用）。
    pub fn set_inner_widget_attr(&mut self, widget_id: u64, attr_name: &str, value: &str) -> bool {
        if let Some(c) = self.children.iter().find(|c| c.id == widget_id) {
            if let Ok(mut w) = c.widget.lock() {
                w.set_attr(attr_name, value);
            }
            return true;
        }
        false
    }

    /// 子件是否容纳（有一个以上面板子件）——供 registry 判定是否需下钻。
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }

    // ---- 属性读取辅助（镜像 dialog.rs）----

    fn is_layout_container(tag: &str) -> bool {
        matches!(tag, "VLayout" | "HLayout" | "Box" | "BoxLayout")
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
}

impl Splitter {
    // ---- S1 交互下钻（镜像 Dialog 的内容子件分发）----

    /// 命中并分发子件点击。返回 true 表示命中某子件（无论是否产生交互）。
    /// 调用方应先判定未命中分隔条，再下钻到这里。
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
                        .downcast_ref::<crate::component::widget::textarea::TextArea>().is_some();
                if is_input {
                    drop(w);
                    self.clear_focus_except(Some(&wp));
                }
            }
        }
        if let Ok(mut w) = wp.lock() {
            // Input：聚焦并按点击位置定位光标
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if !input.is_disabled {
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
            }
            // TextArea：聚焦并开始拖拽选区
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if !ta.is_readonly {
                    ta.set_focused(true);
                    ta.start_drag_selection(mx, my, render);
                    self.focused_child = Some(wp.clone());
                    return true;
                }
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
            if let Some(sl) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                if sl.handle_mouse_click(mx, my) {
                    self.pending_events.push(Event::new(EventType::Change, cid).with_value(sl.value));
                    return true;
                }
            }
            // Label / Image 等：命中但不产生交互（吞掉点击）
            return true;
        }
        false
    }

    /// 抬起：复位所有子件按下/拖拽态（Button 高亮 / Input 选区拖拽 / Slider 拖拽）。
    pub fn handle_content_mouse_release(&mut self) {
        for c in self.children.iter() {
            if let Ok(mut w) = c.widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    btn.is_pressed = false;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        input.end_drag_selection();
                    }
                }
                if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if ta.is_dragging {
                        ta.end_drag_selection();
                    }
                }
            }
        }
    }

    /// 拖拽续传：把拖拽喂给处于拖拽态的子件（Slider 手柄 / Input 选区 / TextArea 滚条）。
    /// 返回是否有需重绘的变化。
    pub fn handle_content_drag(&mut self, mx: f32, my: f32, render: &mut dyn Render) -> bool {
        let mut changed = false;
        for c in self.children.iter() {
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
                    if input.is_dragging && !input.is_disabled {
                        if input.update_drag_selection(mx, render) {
                            changed = true;
                        }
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
                }
            }
        }
        changed
    }

    /// 悬停转发（回写给子件的 hover 态）。返回是否需重绘。
    /// 当前版本不下钻子件悬停（镜像 Dialog：子件靠按下态反馈），保留签名供后续接入。
    pub fn handle_content_mouse_move(&mut self, _mx: f32, _my: f32) -> bool {
        false
    }

    /// 清除除 `keep` 外所有子件的输入焦点。
    fn clear_focus_except(&mut self, keep: Option<&WidgetPtr>) {
        for c in self.children.iter() {
            if let Some(k) = keep {
                if std::sync::Arc::ptr_eq(k, &c.widget) {
                    continue;
                }
            }
            if let Ok(mut w) = c.widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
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
                    ta.set_focused(false);
                }
            }
        }
        if keep.is_none() {
            self.focused_child = None;
        }
    }

    /// 当前聚焦子件是否文本输入（供 registry 判定是否有输入焦点）。
    pub fn has_focused_input(&self) -> bool {
        match self.focused_child.as_ref() {
            Some(wp) => match wp.lock() {
                Ok(w) => w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    .map(|i| i.is_focused).unwrap_or(false)
                    || w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                        .map(|t| t.is_focused).unwrap_or(false),
                Err(_) => false,
            },
            None => false,
        }
    }

    /// 聚焦子件的软键盘类型，供 registry 写入 ime_mode。
    pub fn ime_mode(&self) -> u8 {
        if let Some(wp) = self.focused_child.as_ref() {
            if let Ok(w) = wp.lock() {
                return crate::component::widget::widget_trait::ime_mode_of_widget(&**w);
            }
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused { return input.tick_cursor(); }
            }
            if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused { return ta.tick_cursor(); }
            }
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.insert_char(ch);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused && !ta.is_readonly {
                    if ch == '\n' || ch == '\r' { ta.insert_newline(); } else { ta.insert_char(ch); }
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(ta.text.clone()));
                    }
                    return true;
                }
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
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused {
                    return ta.handle_key(key, mods);
                }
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused { input.set_ime_preedit(Some(text.to_string())); return true; }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused { ta.set_ime_preedit(Some(text.to_string())); return true; }
            }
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
            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                if input.is_focused && !input.is_readonly && !input.is_disabled {
                    input.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(input.text.clone()));
                    }
                    return true;
                }
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                if ta.is_focused && !ta.is_readonly {
                    ta.commit_ime_text(text);
                    if cid != 0 {
                        self.pending_events.push(Event::new(EventType::Input, cid).with_value(ta.text.clone()));
                    }
                    return true;
                }
            }
        }
        false
    }
}

impl Clickable for Splitter {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if let Some(i) = self.hit_bar(mx, my) {
            // S2：双击复位——同一条在 350ms 内连续按下→回写默认比例，不拖拽（消费事件）
            let now = crate::common::time_compat::Instant::now();
            if let Some((j, when)) = self.last_bar_press {
                if j == i && now.duration_since(when).as_millis() < 350 {
                    if i < self.boundaries.len() && i < self.default_boundaries.len() {
                        self.boundaries[i] = self.default_boundaries[i];
                        self.split_ratio = self.boundaries[i];
                    }
                    self.last_bar_press = None;
                    self.is_dragging = false;
                    self.dragging_bar = None;
                    self.relayout();
                    return true; // 双击消费，不起拖
                }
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
        self.is_dragging
    }
}

impl Hoverable for Splitter {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_ratio_from_position(mx, my);
        }
        self.hovered_bar = self.hit_bar(mx, my);
        self.is_hovered = self.hovered_bar.is_some();
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Splitter {
    /// 完整渲染：绘制全部面板 + 全部分隔条 + 指示点 + 子件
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

        // 逐条绘制分隔条（拖拽中的条呈 primary、悬停条提亮）
        for i in 0..self.boundaries.len() {
            self.render_bar_at(i, render, theme);
        }

        // 绘制子件（S1 容器化）：子件已含绝对坐标，在面板与分隔条之上自绘。
        for c in self.children.iter() {
            if let Ok(w) = c.widget.lock() {
                w.render(render);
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
}

impl Widget for Splitter {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        // 始终完整重绘：面板背景覆盖整个组件矩形，天然清除分隔条旧位置。
        // 曾尝试"新旧条之间增量清除"优化，但清除矩形宽高经 i32 截断后比
        // 实际覆盖范围少约 1px，拖拽时旧条边缘残留 1px 轨迹线；且组件仅
        // 数个矩形，全量重绘开销可忽略，故移除该优化。
        self.render_full(render, &theme);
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

    /// M15·C0：按 id 取面板子件，供拖拽总线寻址 Splitter 面板内声明了
    /// `draggable`/`drop-target` 的组件。面板子件由 `relayout` 直接安置在**窗口坐标**
    /// （无滚动），故折算量恒为 `(0,0)`；面板内再套 ScrollView/Tab 时沿祖先链累加其偏移。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(child) = self.children.iter().find(|c| c.id == id) {
            return Some((child.widget.clone(), (0.0, 0.0)));
        }
        for child in self.children.iter() {
            if let Ok(cw) = child.widget.lock() {
                if let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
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
                // 主轴方向变化后面板矩形需按新轴长重排（boundaries 为比例故仍有效）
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
mod tests {
    use super::*;

    fn new_splitter() -> Splitter {
        Splitter::new(0.0, 0.0, 600.0, 400.0)
    }

    #[test]
    fn set_attr_ratio_clamps_to_range() {
        let mut s = new_splitter(); // min=0.1 max=0.9
        s.set_attr("ratio", "0.3");
        assert!((s.split_ratio - 0.3).abs() < 1e-5, "ratio 应写入 0.3，实得 {}", s.split_ratio);
        // 越界向上钳到 max-ratio
        s.set_attr("ratio", "1.5");
        assert!((s.split_ratio - 0.9).abs() < 1e-5);
        // 越界向下钳到 min-ratio
        s.set_attr("ratio", "0.0");
        assert!((s.split_ratio - 0.1).abs() < 1e-5);
    }

    #[test]
    fn set_attr_min_max_reclamps_current_ratio() {
        let mut s = new_splitter();
        s.set_attr("ratio", "0.2");
        assert!((s.split_ratio - 0.2).abs() < 1e-5);
        // 抬高下限到 0.4，当前 0.2 应被重新夹到 0.4
        s.set_attr("min-ratio", "0.4");
        assert!((s.min_ratio - 0.4).abs() < 1e-5);
        assert!((s.split_ratio - 0.4).abs() < 1e-5, "抬低下限后比例应重夹，实得 {}", s.split_ratio);
        // 压低上限到 0.3 与下限 0.4 冲突：维持 min<=max 不变式，max 被抬回不低于 min（=0.4）
        s.set_attr("max-ratio", "0.3");
        assert!((s.max_ratio - 0.4).abs() < 1e-5, "max-ratio 不得低于 min-ratio，实得 {}", s.max_ratio);
    }

    #[test]
    fn set_attr_direction_parses_enum() {
        let mut s = new_splitter();
        assert_eq!(s.direction, SplitDirection::Horizontal);
        s.set_attr("direction", "vertical");
        assert_eq!(s.direction, SplitDirection::Vertical);
        s.set_attr("direction", "h");
        assert_eq!(s.direction, SplitDirection::Horizontal);
    }

    #[test]
    fn set_attr_bar_thickness_via_derive() {
        let mut s = new_splitter();
        s.set_attr("bar-thickness", "8");
        assert!((s.bar_thickness - 8.0).abs() < 1e-5, "bar-thickness 应经派生宏写入，实得 {}", s.bar_thickness);
    }

    #[test]
    fn set_attr_bar_color_overrides_via_derive() {
        let mut s = new_splitter();
        assert!(s.bar_color.is_none(), "默认应为 None（走主题派生）");
        s.set_attr("bar-color", "#ff0000");
        let c = s.bar_color.expect("bar-color 应经派生宏写入");
        assert_eq!((c.red, c.green, c.blue), (255, 0, 0));
    }

    #[test]
    fn set_attr_background_color_overrides_via_derive() {
        let mut s = new_splitter();
        assert!(s.background_color.is_none(), "默认应为 None（走主题派生）");
        s.set_attr("background-color", "#102030");
        let bg = s.background_color.expect("background-color 应经派生宏写入");
        let c = bg.solid_color().expect("应解为纯色");
        assert_eq!((c.red, c.green, c.blue), (16, 32, 48));
    }

    // ==================== S1 容器化 ====================

    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// M15·C0：面板子件按 component id 可被拖拽总线寻址（不在主注册表顶层 map），
    /// 且子件落在窗口坐标、折算量恒为 `(0,0)`；未知 id 不命中。
    #[test]
    fn dnd_inner_find_addresses_panel_children_by_id() {
        let mut s = new_splitter();
        s.build_children(&[comp("List", 201), comp("Label", 202)]);
        let (widget, (dx, dy)) = s.dnd_inner_find(202).expect("面板子件应按 id 寻址");
        assert_eq!((dx, dy), (0.0, 0.0), "Splitter 无滚动，折算量应为 0");
        assert!(std::sync::Arc::ptr_eq(
            &widget,
            &s.find_widget_by_id(202).expect("同一子件应按两种途径取到")
        ));
        assert!(s.dnd_inner_find(999).is_none());
    }

    #[test]
    fn build_children_maps_two_implicit_panels_and_relayouts() {
        let mut s = new_splitter(); // 600x400, ratio 0.5, bar 4
        let left = comp("Label", 101);
        let right = comp("Label", 102);
        s.build_children(&[left, right]);
        assert_eq!(s.children.len(), 2, "隐式前两子各占一个面板");
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert!(s.find_widget_by_id(101).is_some());
        assert!(s.find_widget_by_id(102).is_some());
        // 左面板子件位置/宽度应贴合 first_panel_rect
        let (px, py, pw, _) = s.first_panel_rect();
        let w = s.find_widget_by_id(101).unwrap();
        let g = w.lock().unwrap();
        let (wx, wy) = g.get_position();
        let (ww, _) = g.get_size();
        assert!((wx - px).abs() < 0.5 && (wy - py).abs() < 0.5, "子件应铺到面板左上角");
        assert!((ww - pw).abs() < 0.5, "子件宽应铺满面板");
    }

    #[test]
    fn build_children_splitter_panel_tags_map_children_to_panels() {
        let mut s = new_splitter();
        let mut p0 = comp("SplitterPanel", 900);
        p0.children.push(comp("Label", 301));
        let mut p1 = comp("SplitterPanel", 901);
        p1.children.push(comp("Label", 302));
        p1.children.push(comp("Label", 303));
        s.build_children(&[p0, p1]);
        assert_eq!(s.children.len(), 3, "面板内多子件展开全部归同一面板");
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert_eq!(s.children[2].panel, 1);
    }

    #[test]
    fn inner_widget_attr_drillthrough_and_ratio_relayout() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 201), comp("Label", 202)]);
        assert!(s.set_inner_widget_attr(201, "text", "hello"), "已登记子件 id 应穿透命中");
        assert!(!s.set_inner_widget_attr(999, "text", "x"), "未知 id 不应命中");
        // 比例变化后右面板子件随面板矩形重排
        let before = s.find_widget_by_id(202).unwrap().lock().unwrap().get_position().0;
        s.set_attr("ratio", "0.7");
        let after = s.find_widget_by_id(202).unwrap().lock().unwrap().get_position().0;
        assert!(after > before, "比例增大后右面板子件应右移: {} -> {}", before, after);
    }

    // ==================== S2 多面板 / 多条 ====================

    #[test]
    fn build_children_three_implicit_panels_uniform_boundaries() {
        let mut s = new_splitter(); // 600x400
        s.build_children(&[comp("Label", 401), comp("Label", 402), comp("Label", 403)]);
        assert_eq!(s.panel_count, 3, "隐式三子件→三面板");
        assert_eq!(s.boundaries.len(), 2, "三面板两条分隔条");
        // 均分：1/3, 2/3
        assert!((s.boundaries[0] - 1.0 / 3.0).abs() < 1e-4, "首条应均分 {}", s.boundaries[0]);
        assert!((s.boundaries[1] - 2.0 / 3.0).abs() < 1e-4, "末条应均分 {}", s.boundaries[1]);
        assert_eq!(s.default_boundaries, s.boundaries, "默认快照与初始边界一致");
        // 三面板矩形互不重叠且依次递增
        let r0 = s.panel_rect(0); let r1 = s.panel_rect(1); let r2 = s.panel_rect(2);
        assert!(r0.0 < r1.0 && r1.0 < r2.0, "面板应按主轴依次排布");
        assert!(r2.0 + r2.2 <= 600.5, "末面板不超出组件右边界");
        // 每个子件各归一个面板
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert_eq!(s.children[2].panel, 2);
    }

    #[test]
    fn multi_bar_drag_independent_and_clamped_between_neighbors() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 501), comp("Label", 502), comp("Label", 503)]);
        // 拖第 0 条往很右（超过第 1 条）→ 应被邻条卡住不交叉
        use crate::operation::hoverable::Hoverable;
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        s.handle_mouse_move(590.0, 200.0); // 试图把第 0 条拉到最右
        assert!(s.boundaries[0] < s.boundaries[1], "第 0 条不得越过第 1 条: {:?}", s.boundaries);
        let bar1_after = s.boundaries[1];
        assert!((bar1_after - 2.0 / 3.0).abs() < 1e-4, "拖第 0 条不应连带移动第 1 条");
        // 拖第 1 条往很左（低于第 0 条）→ 应被第 0 条卡住
        s.dragging_bar = Some(1);
        s.handle_mouse_move(5.0, 200.0);
        assert!(s.boundaries[1] > s.boundaries[0], "第 1 条不得越过第 0 条: {:?}", s.boundaries);
    }

    #[test]
    fn double_click_bar_resets_to_default() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 601), comp("Label", 602), comp("Label", 603)]);
        // 先把第 0 条拖到明显偏离默认位置（不走双击：手动置位）
        let def0 = s.default_boundaries[0];
        s.boundaries[0] = def0 + 0.15;
        s.split_ratio = s.boundaries[0];
        // 命中第 0 条中心坐标
        let (bx, by, bw, _) = s.bar_rect_at(0);
        let cx = bx + bw / 2.0;
        let cy = by + s.height / 2.0;
        // 第一次按下：起拖
        assert!(s.handle_mouse_click(cx, cy));
        assert!(s.is_dragging);
        // 抬起后立即再按同一位置（未超 350ms）→ 双击复位
        s.handle_mouse_release();
        assert!(s.handle_mouse_click(cx, cy));
        assert!((s.boundaries[0] - def0).abs() < 1e-4, "双击应把第 0 条复位到默认 {}: 实得 {}", def0, s.boundaries[0]);
        assert!(!s.is_dragging, "双击消费后不应处于拖拽态");
    }

    #[test]
    fn panel_min_px_clamps_single_bar_two_panel() {
        // 二面板：给左面板设 min-width=300px（总宽 600），第 0 条不得拉到低于 300px
        let mut s = new_splitter();
        let mut left = comp("Label", 701);
        left.attributes.insert("min-width".to_string(), AttrValue::Number(300.0, Some("px".to_string())));
        s.build_children(&[left, comp("Label", 702)]);
        assert!((s.panel_min_px[0] - 300.0).abs() < 1e-4, "应读到面板 min-width=300");
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        use crate::operation::hoverable::Hoverable;
        s.handle_mouse_move(50.0, 200.0); // 试图拉到 50px
        // min_ratio=0.1(60px) 与 min-width=300px 取更严者 → 不低于 300px 对应比例
        assert!(s.boundaries[0] * 600.0 >= 299.5, "左面板不得小于 min-width 300px: 实得 {}px", s.boundaries[0] * 600.0);
    }
}
