//! 级联选择器组件（Cascader）
//! 提供输入框按钮 + 弹出式多列级联面板（Overlay）：
//! 每一列展示一层选项，点击含 children 的项展开下一列，点击叶子项确认选择并收起
//! 数据通过 children 属性递归级联（与 Tree 数据绑定同构），收起选择叶子时派发 @change（值为路径 value 以 "/" 连接）

use std::sync::{Arc, Mutex};

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::widget::widget_trait::{Clickable, OverlayEntry, Widget};

/// 级联节点数据（label 显示文本 / value 提交值 / children 子级列表，递归级联）
#[derive(Clone, Debug, Default)]
pub struct CascaderNode {
    /// 显示文本
    pub label: String,
    /// 节点值（@change 路径按 value 连接）
    pub value: String,
    /// 子节点列表（为空表示叶子节点，点击即选中）
    pub children: Vec<CascaderNode>,
}

impl CascaderNode {
    pub fn new(label: &str, value: &str) -> Self {
        Self { label: label.to_string(), value: value.to_string(), children: Vec::new() }
    }

    pub fn with_children(mut self, children: Vec<CascaderNode>) -> Self {
        self.children = children;
        self
    }

    /// 是否为叶子节点
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

/// 与 Overlay render_fn 共享的面板视觉状态（选择/悬停变化仅需 overlay_dirty 重绘，无需重注册）
#[derive(Clone, Default)]
pub struct CascVisual {
    /// 当前各列展示的数据（columns[0] 为第一列）
    pub columns: Vec<Vec<CascaderNode>>,
    /// 各列高亮选中项索引（None 表示该列未选）
    pub selected: Vec<Option<usize>>,
    /// 悬停行 (列, 行)
    pub hover: Option<(usize, usize)>,
}

/// Cascader 点击处理结果（供 registry / ScrollView 决定 Overlay 注册与事件派发）
pub enum CascaderClickAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 面板保持展开（共享视觉态已变化，调用方标记 overlay_dirty 重绘即可）
    Keep,
    /// 面板刚展开，需注册 Overlay
    Open(Option<OverlayEntry>),
    /// 面板已收起，需注销 Overlay；Some(path) 表示选中了叶子，需派发 @change（值为路径 value 以 "/" 连接）
    Close(Option<String>),
}

/// 级联选择器组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Cascader {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 根级数据（第一列展示 nodes）
    pub nodes: Vec<CascaderNode>,
    /// 占位文本（未选择时显示）
    pub placeholder: String,
    /// 已确认的选中路径（各层索引，空表示未选择）
    pub confirmed: Vec<usize>,
    /// DSL value 属性指定的初始路径（数据尚未绑定时挂起，set_nodes 后应用）
    #[bind(skip)]
    pending_path: Option<String>,
    /// 是否展开级联面板
    #[bind(skip)]
    pub is_expanded: bool,
    /// 输入框 hover 状态
    #[bind(skip)]
    pub is_hovered: bool,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击/移动时写入）。Overlay 以屏幕坐标
    /// 渲染/命中，面板 y 需减去该偏移；顶层 Cascader 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 面板展开期间的当前选择路径（各列高亮索引，None = 该列未选）
    cur_selected: Vec<Option<usize>>,
    /// 面板展开期间各列展示数据（按 cur_selected 逐级展开）
    cur_columns: Vec<Vec<CascaderNode>>,
    /// 与 overlay render_fn 共享的视觉状态
    visual: Arc<Mutex<CascVisual>>,
    /// 边框圆角
    pub border_radius: f32,
}

impl Cascader {
    /// 单列宽度
    const COL_W: f32 = 140.0;
    /// 单行高度
    const ROW_H: f32 = 32.0;
    /// 面板内边距
    const PAD: f32 = 6.0;
    /// 面板最大行数（超出数据时按数据行数绘制，数据超过该值也按该值截断显示上限）
    const MAX_ROWS: usize = 12;
    /// 输入框与面板的间距
    const GAP: f32 = 4.0;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            nodes: Vec::new(),
            placeholder: "请选择".to_string(),
            confirmed: Vec::new(),
            pending_path: None,
            is_expanded: false,
            is_hovered: false,
            scroll_offset: 0.0,
            cur_selected: Vec::new(),
            cur_columns: Vec::new(),
            visual: Arc::new(Mutex::new(CascVisual::default())),
            border_radius: 4.0,
        }
    }

    /// 设置级联数据（children 递归级联）
    pub fn set_nodes(&mut self, nodes: Vec<CascaderNode>) {
        self.nodes = nodes;
        // 已确认路径按新数据裁剪，避免越界
        self.confirmed.truncate(self.depth().max(1));
        // 数据到达后应用挂起的 DSL value 初始路径
        if let Some(p) = self.pending_path.take() {
            self.set_value_path(&p);
            return;
        }
        self.sync_panel_state();
        self.sync_visual();
    }

    /// 恢复已确认选中路径（resize 重建后状态回注用）
    pub fn set_confirmed(&mut self, path: Vec<usize>) {
        self.confirmed = path;
        self.sync_panel_state();
        self.sync_visual();
    }

    /// 数据树深度（至少 1 列）
    fn depth(&self) -> usize {
        fn walk(list: &[CascaderNode]) -> usize {
            let mut d = 0;
            for n in list {
                d = d.max(1 + walk(&n.children));
            }
            d
        }
        walk(&self.nodes).max(1)
    }

    /// 所有节点中最大的子列表行数（面板统一高度，1..=MAX_ROWS）
    fn max_rows(&self) -> usize {
        fn walk(list: &[CascaderNode], max: &mut usize) {
            *max = (*max).max(list.len());
            for n in list {
                walk(&n.children, max);
            }
        }
        let mut m = 0usize;
        walk(&self.nodes, &mut m);
        m.clamp(1, Self::MAX_ROWS)
    }

    /// 面板总宽度（按数据深度固定，展开期间不随选择变化）
    fn panel_w(&self) -> f32 {
        (self.depth() as f32) * Self::COL_W + Self::PAD * 2.0
    }

    /// 面板总高度（按数据最大行数固定）
    fn panel_h(&self) -> f32 {
        (self.max_rows() as f32) * Self::ROW_H + Self::PAD * 2.0
    }

    /// 按已确认路径 confirmed 重建面板当前列数据与高亮（展开/收起/数据变化时调用）
    fn sync_panel_state(&mut self) {
        let path = self.confirmed.clone();
        self.cur_columns = Vec::new();
        self.cur_selected = Vec::new();
        let mut list: &[CascaderNode] = &self.nodes;
        for idx in path.iter() {
            if *idx >= list.len() {
                break;
            }
            self.cur_columns.push(list.to_vec());
            self.cur_selected.push(Some(*idx));
            list = &list[*idx].children;
        }
        // 最后一列：当前展开层级的完整列表（未选中也算）
        if self.cur_columns.len() < self.depth() {
            self.cur_columns.push(list.to_vec());
            self.cur_selected.push(None);
        }
    }

    /// 同步共享视觉状态（供 overlay render_fn 读取）
    fn sync_visual(&self) {
        if let Ok(mut vis) = self.visual.lock() {
            vis.columns = self.cur_columns.clone();
            vis.selected = self.cur_selected.clone();
        }
    }

    /// 已确认路径的 label 拼接文本（输入框显示，" / " 连接）
    pub fn display_text(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        let mut list: &[CascaderNode] = &self.nodes;
        for idx in &self.confirmed {
            match list.get(*idx) {
                Some(node) => {
                    parts.push(node.label.as_str());
                    list = &node.children;
                }
                None => break,
            }
        }
        parts.join(" / ")
    }

    /// 已确认路径的 value 拼接字符串（@change 事件值，"/" 连接）
    pub fn value_path(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let mut list: &[CascaderNode] = &self.nodes;
        for idx in &self.confirmed {
            match list.get(*idx) {
                Some(node) => {
                    parts.push(node.value.clone());
                    list = &node.children;
                }
                None => break,
            }
        }
        parts.join("/")
    }

    /// 按 value 或 label 路径（如 "zhejiang/hangzhou/xihu"）设置选中，匹配失败则不变更
    pub fn set_value_path(&mut self, path: &str) {
        let segs: Vec<&str> = path.split('/').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        if segs.is_empty() {
            self.confirmed.clear();
            self.sync_panel_state();
            self.sync_visual();
            return;
        }
        let mut result: Vec<usize> = Vec::new();
        let mut list: &[CascaderNode] = &self.nodes;
        for seg in &segs {
            let found = list.iter().position(|n| n.value == *seg || n.label == *seg);
            match found {
                Some(i) => {
                    result.push(i);
                    list = &list[i].children;
                }
                None => return,
            }
        }
        self.confirmed = result;
        self.sync_panel_state();
        self.sync_visual();
    }

    /// 面板几何（内容空间；Overlay 屏幕空间由调用方传 panel_y 换算）
    fn panel_geom(&self) -> (f32, f32) {
        (self.x, self.y + self.height + Self::GAP)
    }

    /// 处理点击，返回 Overlay 动作与事件信息。
    ///
    /// 注意：`mx/my` 为内容空间坐标（与组件 x/y 同坐标系）；
    /// Overlay 命中路径传入的是屏幕坐标，调用方需先加回 scroll_offset。
    /// `source_id` 为组件在 registry 中的 id（展开时用于创建 Overlay 条目）。
    pub fn handle_click(&mut self, mx: f32, my: f32, source_id: u64) -> CascaderClickAction {
        // 点击输入框：切换展开/收起
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            if self.is_expanded {
                self.is_expanded = false;
                self.sync_panel_state();
                self.sync_visual();
                return CascaderClickAction::Close(None);
            }
            self.is_expanded = true;
            self.sync_panel_state();
            self.sync_visual();
            return CascaderClickAction::Open(Some(self.create_overlay_entry(source_id)));
        }

        if !self.is_expanded {
            return CascaderClickAction::Ignored;
        }

        // 面板几何（内容空间）
        let (panel_x, panel_y) = self.panel_geom();
        let in_panel = mx >= panel_x && mx <= panel_x + self.panel_w()
            && my >= panel_y && my <= panel_y + self.panel_h();
        if !in_panel {
            // 点击面板外：收起（未选叶子则恢复已确认路径，不派发事件）
            self.is_expanded = false;
            self.sync_panel_state();
            self.sync_visual();
            return CascaderClickAction::Close(None);
        }

        // 命中面板行
        let col = ((mx - panel_x - Self::PAD) / Self::COL_W).floor();
        let row = ((my - panel_y - Self::PAD) / Self::ROW_H).floor();
        if col < 0.0 || row < 0.0 {
            return CascaderClickAction::Keep;
        }
        let (col, row) = (col as usize, row as usize);
        if col >= self.cur_columns.len() || row >= self.cur_columns[col].len() {
            return CascaderClickAction::Keep;
        }

        let node = self.cur_columns[col][row].clone();
        // 更新当前选择：本列选中，截断后续列
        if self.cur_selected.len() <= col {
            self.cur_selected.resize(col + 1, None);
        }
        self.cur_selected[col] = Some(row);
        self.cur_selected.truncate(col + 1);
        self.cur_columns.truncate(col + 1);

        if node.is_leaf() {
            // 叶子：确认路径、收起并派发 @change
            let path: Vec<usize> = self.cur_selected.iter().filter_map(|s| *s).collect();
            self.confirmed = path;
            self.is_expanded = false;
            self.sync_panel_state();
            self.sync_visual();
            return CascaderClickAction::Close(Some(self.value_path()));
        }

        // 非叶子：展开下一列
        let mut next_cols = self.cur_columns.clone();
        next_cols.push(node.children.clone());
        self.cur_columns = next_cols;
        while self.cur_selected.len() < self.cur_columns.len() {
            self.cur_selected.push(None);
        }
        self.sync_visual();
        CascaderClickAction::Keep
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），返回 (输入框状态变化, 面板重绘需求)
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> (bool, bool) {
        let screen_y = self.y - self.scroll_offset;
        let was_hovered = self.is_hovered;
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= screen_y && my <= screen_y + self.height;

        let mut panel_changed = false;
        if self.is_expanded {
            let old_hover = {
                match self.visual.lock() {
                    Ok(g) => g.hover,
                    Err(_) => None,
                }
            };
            let mut new_hover: Option<(usize, usize)> = None;
            let panel_x = self.x;
            let panel_y = screen_y + self.height + Self::GAP;
            if mx >= panel_x && mx <= panel_x + self.panel_w()
                && my >= panel_y && my <= panel_y + self.panel_h() {
                let col = ((mx - panel_x - Self::PAD) / Self::COL_W).floor();
                let row = ((my - panel_y - Self::PAD) / Self::ROW_H).floor();
                if col >= 0.0 && row >= 0.0 {
                    let (c, r) = (col as usize, row as usize);
                    if c < self.cur_columns.len() && r < self.cur_columns[c].len() {
                        new_hover = Some((c, r));
                    }
                }
            }
            if new_hover != old_hover {
                if let Ok(mut vis) = self.visual.lock() {
                    vis.hover = new_hover;
                }
                panel_changed = true;
            }
        }
        (was_hovered != self.is_hovered, panel_changed)
    }

    /// 清除悬停态（鼠标移出组件区域时由 registry / ScrollView 调用）
    pub fn clear_hover(&mut self) -> bool {
        let mut changed = false;
        if self.is_hovered {
            self.is_hovered = false;
            changed = true;
        }
        if let Ok(mut vis) = self.visual.lock() {
            if vis.hover.is_some() {
                vis.hover = None;
                changed = true;
            }
        }
        changed
    }

    /// 收起面板（外部点击/滚动时由 registry / ScrollView 调用），不派发事件
    pub fn close_expanded(&mut self) {
        if self.is_expanded {
            self.is_expanded = false;
            self.sync_panel_state();
            self.sync_visual();
        }
    }

    /// 创建级联面板 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id。
    /// 面板尺寸按数据形状固定（深度 × 最大行数），展开期间的选择不改变 bounds，无需重注册。
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let screen_y = self.y - self.scroll_offset;
        let panel_x = self.x;
        let panel_y = screen_y + self.height + Self::GAP;
        let panel_w = self.panel_w();
        let panel_h = self.panel_h();

        // bounds 覆盖输入框与面板，保证两者区域内的点击都由 Overlay 接管
        let bounds = (panel_x, screen_y, panel_w.max(self.width), self.height + Self::GAP + panel_h);

        // 渲染所需状态：列数据/选中/悬停全部通过共享视觉态动态读取（选择变化无需重注册）
        let visual = Arc::clone(&self.visual);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                let vis = match visual.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => CascVisual::default(),
                };
                Cascader::render_panel(render, panel_x, panel_y, panel_w, panel_h, &vis);
            });

        let (sx, sw, sh) = (self.x, self.width, self.height);
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                // 输入框区域或面板区域
                let in_swatch = mx >= sx && mx <= sx + sw && my >= screen_y && my <= screen_y + sh;
                let in_panel = mx >= panel_x && mx <= panel_x + panel_w
                    && my >= panel_y && my <= panel_y + panel_h;
                in_swatch || in_panel
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染级联面板（Overlay 层，坐标为屏幕坐标）
    fn render_panel(
        render: &mut dyn Render,
        panel_x: f32,
        panel_y: f32,
        panel_w: f32,
        panel_h: f32,
        vis: &CascVisual,
    ) {
        let theme = crate::theme::get_theme();

        // 面板背景
        let panel_rect = Rectangle::new_with_radius(
            panel_x as i32, panel_y as i32, panel_w as i32, panel_h as i32,
            Radius::new_with_same(Unit::Px(6)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        let font = Font::new(theme.font_family.clone(), 12.0);
        let sel_bg = Color::rgb(230, 244, 255);
        let hover_bg = Color::rgb(245, 246, 248);

        for (col, list) in vis.columns.iter().enumerate() {
            let col_x = panel_x + Self::PAD + (col as f32) * Self::COL_W;

            // 列分隔线（第二列起）
            if col > 0 {
                let sep = Rectangle::new(
                    (col_x - Self::PAD).round() as i32,
                    (panel_y + 4.0) as i32,
                    1,
                    (panel_h - 8.0) as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(sep,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
            }

            for (row, node) in list.iter().enumerate().take(Self::MAX_ROWS) {
                let row_y = panel_y + Self::PAD + (row as f32) * Self::ROW_H;
                let is_selected = vis.selected.get(col).copied().flatten() == Some(row);
                let is_hover = vis.hover == Some((col, row));
                if is_selected || is_hover {
                    let bg = Rectangle::new_with_radius(
                        (col_x + 4.0) as i32, row_y as i32,
                        (Self::COL_W - 8.0) as i32, Self::ROW_H as i32,
                        Radius::new_with_same(Unit::Px(4)),
                    );
                    let fill = if is_selected { sel_bg } else { hover_bg };
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bg,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill))))));
                }

                // 行文本（超宽截断加省略号）
                let mut text = node.label.clone();
                let reserve = if node.is_leaf() { 12.0 } else { 26.0 };
                let max_w = Self::COL_W - 24.0 - reserve + 12.0;
                if render.get_text_width(&text, 12.0) > max_w {
                    while text.chars().count() > 1 && render.get_text_width(&format!("{}…", text), 12.0) > max_w {
                        text.pop();
                    }
                    text.push('…');
                }
                let text_color = if is_selected {
                    Color::rgb(22, 119, 255)
                } else {
                    theme.on_surface_color
                };
                let tshape = Text::new(
                    (col_x + 12.0) as i32,
                    (row_y + (Self::ROW_H - 12.0) / 2.0) as i32,
                    text,
                ).with_font(font.clone());
                render.draw_shape(Shape::Text(ShapeAttr(tshape,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

                // 非叶子行右侧 ">" 箭头
                if !node.is_leaf() {
                    let arrow = Text::new(
                        (col_x + Self::COL_W - 20.0) as i32,
                        (row_y + (Self::ROW_H - 12.0) / 2.0) as i32,
                        ">".to_string(),
                    ).with_font(font.clone());
                    render.draw_shape(Shape::Text(ShapeAttr(arrow,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 150)))))));
                }
            }
        }
    }
}

impl Clickable for Cascader {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for Cascader {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 输入框按钮（级联面板由 Overlay 层绘制，保证悬浮于兄弟节点之上）
        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);
        let border_color = if self.is_expanded {
            theme.input_border_focused
        } else if self.is_hovered {
            theme.input_border_hover
        } else {
            theme.input_border_normal
        };

        let rect = Rectangle::new_with_radius(
            self.x as i32, self.y as i32, self.width as i32, self.height as i32,
            Radius::new_with_same(Unit::Px(radius as i32)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_bg_normal)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color))))));

        // 显示文本（已选路径 / 占位符）
        let display = self.display_text();
        let (text, text_color) = if display.is_empty() {
            (self.placeholder.clone(), Color::rgb(150, 150, 150))
        } else {
            (display, theme.on_surface_color)
        };
        let font = Font::new(theme.font_family.clone(), 12.0);
        let max_w = self.width - 32.0;
        let mut text = text;
        if max_w > 10.0 && render.get_text_width(&text, 12.0) > max_w {
            while text.chars().count() > 1 && render.get_text_width(&format!("{}…", text), 12.0) > max_w {
                text.pop();
            }
            text.push('…');
        }
        let tshape = Text::new(
            (self.x + 10.0) as i32,
            (self.y + (self.height - 12.0) / 2.0) as i32,
            text,
        ).with_font(font.clone());
        render.draw_shape(Shape::Text(ShapeAttr(tshape,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));

        // 右侧下拉箭头：几何 chevron（与 TreeSelect 共用同一几何源），不用 `⌄` 字形——
        // 后者在 12px 正文字体下墨迹窄且偏 em-box 下沿，无法同时满足宽度与垂直居中。
        {
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let (cx, cy) = (self.x + self.width - 16.0, self.y + self.height / 2.0);
            let color = Color::rgb(150, 150, 150);
            let [left, tip, right] = super::tree_select::chevron_points(cx, cy, self.is_expanded);
            let sad = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(color)));
            for (a, b) in [(left, tip), (tip, right)] {
                let line = Line {
                    p1: Point::new(a.0, a.1),
                    p2: Point::new(b.0, b.1),
                    width: 2.0,
                    color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(line, sad.clone())));
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // value 需按路径解析、且与数据到达顺序相关（可能挂起），手动处理
        if attr_name == "value" {
            if self.nodes.is_empty() {
                // 数据绑定尚未到达：挂起，set_nodes 后应用
                self.pending_path = Some(value.to_string());
            } else {
                self.set_value_path(value);
            }
            return;
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}
