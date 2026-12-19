//! 下拉树选择器组件（TreeSelect）
//! 提供触发框按钮 + 弹出式「可勾选树」面板（Overlay 层自绘）：
//! - 点击触发框展开/收起面板；面板内以缩进 + 复选框 + 展开箭头绘制一棵树
//! - 勾选叶子即时切换选中集；点击父节点整子树全选/全不选；点击箭头切换该父节点展开态
//! - 每次勾选变化都保持面板展开并派发 @change（值为选中叶子 value 以 "," 连接）
//! - 点击面板外 / 再次点击触发框收起
//! - 可清除（clearable，恒开启）：hover 触发框且已有选中时右侧 ⌄ 变 ✕，
//!   点击一键清空全部勾选并以**空串**派发 @change（应用侧按「未筛选」口径处理）
//!
//! 数据经 `data: {{...}}` 绑定注入（与 Cascader/Tree 同构：TreeItemData 递归，
//! label=display_value / value=key），复用 [`crate::component::widget::tree::TreeItemData`]。
//!
//! 实现整体镜像 [`super::cascader::Cascader`]：同样的 overlay 自绘 + `Arc<Mutex<Visual>>`
//! 共享视觉态 + ClickAction 枚举驱动 registry / ScrollView 的 Overlay 注册与事件派发。

use std::collections::HashSet;
use std::sync::atomic::{AtomicI32, Ordering};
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

/// 树节点数据（label 显示文本 / value 提交值 / children 子节点，递归级联）
#[derive(Clone, Debug, Default)]
pub struct TreeSelectNode {
    /// 显示文本
    pub label: String,
    /// 节点值（@change 按 value 连接）
    pub value: String,
    /// 子节点列表（为空表示叶子节点，可勾选）
    pub children: Vec<TreeSelectNode>,
}

impl TreeSelectNode {
    pub fn new(label: &str, value: &str) -> Self {
        Self { label: label.to_string(), value: value.to_string(), children: Vec::new() }
    }

    pub fn with_children(mut self, children: Vec<TreeSelectNode>) -> Self {
        self.children = children;
        self
    }

    /// 是否为叶子节点
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

/// 面板扁平可见行（按 expanded 深度优先展开后的结果行）
#[derive(Clone, Debug, Default)]
pub struct TreeSelectRow {
    /// 缩进层级（根为 0）
    pub depth: usize,
    /// 显示文本
    pub label: String,
    /// 节点值
    pub value: String,
    /// 是否含子节点（决定是否画展开箭头）
    pub has_children: bool,
    /// 当前是否展开（仅对含子节点有意义）
    pub expanded: bool,
    /// 是否勾选（父节点为「全部后代叶子选中」）
    pub checked: bool,
    /// 半选（父节点部分后代叶子选中）
    pub indeterminate: bool,
}

/// 与 Overlay render_fn 共享的面板视觉状态（勾选/展开变化仅需 overlay_dirty 重绘，无需重注册）
#[derive(Clone, Default)]
pub struct TreeSelectVisual {
    /// 当前扁平可见行
    pub rows: Vec<TreeSelectRow>,
    /// 悬停行索引
    pub hover: Option<usize>,
}

/// TreeSelect 点击处理结果（供 registry / ScrollView 决定 Overlay 注册与事件派发）
pub enum TreeSelectClickAction {
    /// 未命中组件，无需处理
    Ignored,
    /// 面板刚展开（或展开/收起行数变化需以新 bounds 重注册），需注册 Overlay
    Open(Option<OverlayEntry>),
    /// 面板保持展开：Some(csv) 表示勾选变化需派发 @change（值为选中叶子 value 以 "," 连接）；
    /// None 表示仅视觉变化（调用方标记 overlay_dirty 重绘面板即可）
    Change(Option<String>),
    /// 面板已收起，需注销 Overlay + 全量重绘（不派发事件）
    Close,
}

/// 下拉树选择器组件
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct TreeSelect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 根节点数据
    pub nodes: Vec<TreeSelectNode>,
    /// 占位文本（未选择时显示）
    pub placeholder: String,
    /// 可搜索（DSL `searchable: true` / `filterable: true`）：展开时触发框变为搜索输入框，
    /// 按 label 过滤树行。口径与 [`super::select::Select`] 的 filterable 同源：
    /// 键入/退格/IME 提交在 registry 侧截获（见 `expanded_searchable_tree_selects`）。
    #[bind("searchable", "filterable")]
    pub is_searchable: bool,
    /// 搜索文本（展开且可搜索时生效；收起即清空）
    #[bind(skip)]
    pub search_text: String,
    /// 搜索光标（字符计，非字节）
    #[bind(skip)]
    pub search_cursor: usize,
    /// DSL value 属性指定的初始选中集（"," 连接的叶子 value；数据未绑定时挂起）
    #[bind(skip)]
    pending_value: Option<String>,
    /// 已勾选叶子 value 集合
    #[bind(skip)]
    checked: HashSet<String>,
    /// 展开的父节点 value 集合
    #[bind(skip)]
    expanded: HashSet<String>,
    /// 面板扁平可见行（hit-test 用，随 checked/expanded/nodes 重建）
    #[bind(skip)]
    cur_rows: Vec<TreeSelectRow>,
    /// 是否展开面板（命名对齐 Cascader）
    #[bind(skip)]
    pub is_expanded: bool,
    /// 触发框 hover 状态
    #[bind(skip)]
    pub is_hovered: bool,
    /// 清除按钮（✕）hover 状态：hover 触发框且已有选中时，右侧箭头换成清除按钮，
    /// 鼠标再落进按钮热区才点亮。与 `is_hovered` 分开记，宿主只需在图标切换时重绘。
    #[bind(skip)]
    pub is_clear_hovered: bool,
    /// 所在 ScrollView 的滚动偏移（由 ScrollView 在点击/移动时写入）。Overlay 以屏幕坐标
    /// 渲染/命中，面板 y 需减去该偏移；顶层 TreeSelect 该值为 0。
    #[bind(skip)]
    pub scroll_offset: f32,
    /// 与 overlay render_fn 共享的视觉状态
    visual: Arc<Mutex<TreeSelectVisual>>,
    /// 面板内部纵向滚动偏移（像素，内容超过 MAX_PANEL_ROWS 时启用）
    #[bind(skip)]
    panel_scroll: f32,
    /// panel_scroll 的共享原子镜像（存储值 = 偏移×100），供 Overlay render_fn 每帧读取，
    /// 滚动时无需重注册 Overlay（镜像 Select::dropdown_scroll_shared）
    panel_scroll_shared: Arc<AtomicI32>,
    /// 边框圆角
    pub border_radius: f32,
}

impl TreeSelect {
    /// 单行高度
    const ROW_H: f32 = 28.0;
    /// 面板内边距
    const PAD: f32 = 8.0;
    /// 每级缩进宽度
    const INDENT: f32 = 16.0;
    /// 展开箭头区域宽度
    const ARROW_W: f32 = 16.0;
    /// 复选框区域宽度（框 + 右侧留白）
    const CHECK_W: f32 = 22.0;
    /// 触发框与面板的间距
    const GAP: f32 = 4.0;
    /// 清除按钮热区宽度（贴触发框右端，与下拉箭头同位互斥显示）
    const CLEAR_ZONE_W: f32 = 20.0;
    /// 面板最小宽度
    const MIN_PANEL_W: f32 = 240.0;
    /// 面板最大可见行数：超过则固定面板高度并启用内部纵向滚动（镜像 Select::MAX_DROPDOWN_ROWS）
    const MAX_PANEL_ROWS: usize = 10;

    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            nodes: Vec::new(),
            placeholder: "请选择".to_string(),
            is_searchable: false,
            search_text: String::new(),
            search_cursor: 0,
            pending_value: None,
            checked: HashSet::new(),
            expanded: HashSet::new(),
            cur_rows: Vec::new(),
            is_expanded: false,
            is_hovered: false,
            is_clear_hovered: false,
            scroll_offset: 0.0,
            visual: Arc::new(Mutex::new(TreeSelectVisual::default())),
            panel_scroll: 0.0,
            panel_scroll_shared: Arc::new(AtomicI32::new(0)),
            border_radius: 4.0,
        }
    }

    /// 设置树数据：默认展开全部含子节点的父级；应用挂起的 DSL value 初始选中集
    pub fn set_nodes(&mut self, nodes: Vec<TreeSelectNode>) {
        self.nodes = nodes;
        // 默认展开全部父节点（诊断树层级浅，全展开更直观）
        self.expanded.clear();
        fn expand_all(list: &[TreeSelectNode], out: &mut HashSet<String>) {
            for n in list {
                if !n.children.is_empty() {
                    out.insert(n.value.clone());
                    expand_all(&n.children, out);
                }
            }
        }
        expand_all(&self.nodes, &mut self.expanded);
        // 裁剪已勾选集合到新数据中仍存在的叶子
        let valid = self.leaf_value_set();
        self.checked.retain(|v| valid.contains(v));
        // 数据到达后应用挂起的 DSL value 初始选中集
        if let Some(p) = self.pending_value.take() {
            self.set_value_csv(&p);
            return;
        }
        self.rebuild_rows();
        self.sync_visual();
    }

    /// 恢复已勾选叶子集合（resize 重建后状态回注用）
    pub fn set_checked_values(&mut self, values: Vec<String>) {
        let csv = values.join(",");
        self.set_value_csv(&csv);
    }

    /// 收集所有叶子 value 集合
    fn leaf_value_set(&self) -> HashSet<String> {
        let mut set = HashSet::new();
        fn walk(list: &[TreeSelectNode], out: &mut HashSet<String>) {
            for n in list {
                if n.children.is_empty() {
                    out.insert(n.value.clone());
                } else {
                    walk(&n.children, out);
                }
            }
        }
        walk(&self.nodes, &mut set);
        set
    }

    /// 某节点后代叶子 value 列表（按树序）
    fn descendant_leaves(&self, value: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(node) = Self::find_node(&self.nodes, value) {
            Self::collect_leaves(node, &mut out);
        }
        out
    }

    fn collect_leaves(node: &TreeSelectNode, out: &mut Vec<String>) {
        if node.children.is_empty() {
            out.push(node.value.clone());
        } else {
            for c in &node.children {
                Self::collect_leaves(c, out);
            }
        }
    }

    fn find_node<'a>(list: &'a [TreeSelectNode], value: &str) -> Option<&'a TreeSelectNode> {
        for n in list {
            if n.value == value {
                return Some(n);
            }
            if let Some(f) = Self::find_node(&n.children, value) {
                return Some(f);
            }
        }
        None
    }

    /// 按树序收集已勾选叶子 value（"," 连接，@change 值）
    pub fn value_csv(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        fn walk(list: &[TreeSelectNode], checked: &HashSet<String>, out: &mut Vec<String>) {
            for n in list {
                if n.children.is_empty() {
                    if checked.contains(&n.value) {
                        out.push(n.value.clone());
                    }
                } else {
                    walk(&n.children, checked, out);
                }
            }
        }
        walk(&self.nodes, &self.checked, &mut out);
        out.join(",")
    }

    /// 按树序收集已勾选叶子 label（触发框显示，"、" 连接）
    pub fn display_text(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        fn walk(list: &[TreeSelectNode], checked: &HashSet<String>, out: &mut Vec<String>) {
            for n in list {
                if n.children.is_empty() {
                    if checked.contains(&n.value) {
                        out.push(n.label.clone());
                    }
                } else {
                    walk(&n.children, checked, out);
                }
            }
        }
        walk(&self.nodes, &self.checked, &mut out);
        out.join("、")
    }

    /// 按 value 集合（"," 连接）设置勾选，非叶子/不存在的 value 忽略
    pub fn set_value_csv(&mut self, csv: &str) {
        let valid = self.leaf_value_set();
        self.checked.clear();
        for seg in csv.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if valid.contains(seg) {
                self.checked.insert(seg.to_string());
            }
        }
        self.rebuild_rows();
        self.sync_visual();
    }

    /// 计算某节点子树的 (叶子总数, 已勾选数)
    fn subtree_stats(&self, node: &TreeSelectNode) -> (usize, usize) {
        if node.children.is_empty() {
            return (1, if self.checked.contains(&node.value) { 1 } else { 0 });
        }
        let mut total = 0;
        let mut ch = 0;
        for c in &node.children {
            let (t, k) = self.subtree_stats(c);
            total += t;
            ch += k;
        }
        (total, ch)
    }

    /// 按 nodes + expanded + checked 深度优先扁平化可见行。
    ///
    /// 搜索态（`is_searchable` 且 `search_text` 非空）按 label 过滤：
    /// - 自身命中 ⇒ 整棵子树全部显示（子孙强制展开）；
    /// - 自身未命中但有命中后代 ⇒ 作为路径节点显示并强制展开，子孙继续按规则判；
    /// - 既不自身命中也无命中后代 ⇒ 整枝隐藏。
    /// 搜索态下的展开是**纯显示态**，不改 `self.expanded`（清空搜索即恢复）。
    fn rebuild_rows(&mut self) {
        let filter = self.search_filter();
        let mut rows: Vec<TreeSelectRow> = Vec::new();
        for node in &self.nodes {
            self.flatten(node, 0, filter.as_deref(), &mut rows);
        }
        self.cur_rows = rows;
        // 行数变化后重算可滚动上限，把当前偏移夹回合法区间
        self.clamp_panel_scroll();
    }

    /// 当前生效的搜索过滤词（小写化；非搜索态或空词返回 None = 不过滤）
    fn search_filter(&self) -> Option<String> {
        if self.is_searchable && !self.search_text.is_empty() {
            Some(self.search_text.to_lowercase())
        } else {
            None
        }
    }

    /// 子树中是否存在 label 命中 `q` 的节点（含自身）
    fn subtree_has_match(list: &[TreeSelectNode], q: &str) -> bool {
        list.iter().any(|n| {
            n.label.to_lowercase().contains(q) || Self::subtree_has_match(&n.children, q)
        })
    }

    fn flatten(
        &self,
        node: &TreeSelectNode,
        depth: usize,
        filter: Option<&str>,
        rows: &mut Vec<TreeSelectRow>,
    ) {
        let has_children = !node.children.is_empty();
        // 搜索态可见性：自身命中或后代命中才显示
        if let Some(q) = filter {
            if !node.label.to_lowercase().contains(q)
                && !Self::subtree_has_match(&node.children, q)
            {
                return;
            }
        }
        let expanded = has_children && match filter {
            // 搜索态：可见父级一律展开（自身命中看整子树 / 仅后代命中看路径）
            Some(_) => true,
            None => self.expanded.contains(&node.value),
        };
        let (total, ch) = self.subtree_stats(node);
        rows.push(TreeSelectRow {
            depth,
            label: node.label.clone(),
            value: node.value.clone(),
            has_children,
            expanded,
            checked: total > 0 && ch == total,
            indeterminate: ch > 0 && ch < total,
        });
        if expanded {
            // 自身命中 ⇒ 子孙整棵全显（filter 传 None）；仅路径命中 ⇒ 子孙继续按过滤规则判
            let child_filter = match filter {
                Some(q) if node.label.to_lowercase().contains(q) => None,
                other => other,
            };
            for c in &node.children {
                self.flatten(c, depth + 1, child_filter, rows);
            }
        }
    }

    /// 同步共享视觉状态（供 overlay render_fn 读取）
    fn sync_visual(&self) {
        if let Ok(mut vis) = self.visual.lock() {
            vis.rows = self.cur_rows.clone();
        }
    }

    /// 面板几何（内容空间）
    fn panel_geom(&self) -> (f32, f32) {
        (self.x, self.y + self.height + Self::GAP)
    }

    // ===== 清除按钮（hover 且已有选中时出现在下拉箭头位置）=====

    /// 是否有已勾选叶子（决定触发框右侧显示 ✕ 还是 ⌄）
    pub fn has_selection(&self) -> bool {
        !self.checked.is_empty()
    }

    /// 清除按钮热区（内容坐标 x 范围）：触发框右端与箭头同位的一段。
    fn clear_zone(&self) -> (f32, f32) {
        (self.x + self.width - Self::CLEAR_ZONE_W - 2.0, self.x + self.width - 2.0)
    }

    /// 鼠标此刻是否落在清除热区（几何 + 语义闸门：非搜索态、已有选中）。
    /// 显示条件（是否画 ✕）另算：`is_hovered &&` 本函数——按钮只在 hover 时可见，
    /// 但**命中不依赖 hover**（点击路径可能未经 move，hover 态没来得及置上）。
    /// `mx/my` 为**内容空间**坐标（与组件 x/y 同系；屏幕坐标需先加回 scroll_offset）。
    fn clear_zone_hit(&self, mx: f32, my: f32) -> bool {
        if self.is_searching() || !self.has_selection() {
            return false;
        }
        let (z0, z1) = self.clear_zone();
        mx >= z0 && mx <= z1 && my >= self.y && my <= self.y + self.height
    }

    /// 一键清空全部勾选（不清展开态与搜索态）。返回是否有变化。
    /// 点击路径（handle_click 命中 ✕）会以空 csv 派发 @change；应用侧主动清选可用本方法。
    pub fn clear_selection(&mut self) -> bool {
        if self.checked.is_empty() {
            return false;
        }
        self.checked.clear();
        self.rebuild_rows();
        self.sync_visual();
        true
    }

    /// 面板宽度（不小于 MIN_PANEL_W）
    fn panel_w(&self) -> f32 {
        self.width.max(Self::MIN_PANEL_W)
    }

    /// 面板行内容区可视高度：完整行区高与 MAX_PANEL_ROWS 上限取小（超出即启用内部滚动）
    fn panel_view_h(&self) -> f32 {
        let cap = (Self::MAX_PANEL_ROWS as f32) * Self::ROW_H;
        ((self.cur_rows.len() as f32) * Self::ROW_H).min(cap)
    }

    /// 面板实际高度（可视行区 + 上下内边距）——Overlay bounds / 命中裁剪用
    fn panel_h(&self) -> f32 {
        self.panel_view_h() + Self::PAD * 2.0
    }

    /// 最大可滚动偏移（完整行区高 - 可视行区高）
    fn panel_scroll_max(&self) -> f32 {
        ((self.cur_rows.len() as f32) * Self::ROW_H - self.panel_view_h()).max(0.0)
    }

    /// 把 panel_scroll 夹到 [0, max] 并同步共享原子（供 render_fn 读取）
    fn clamp_panel_scroll(&mut self) {
        let max = self.panel_scroll_max();
        self.panel_scroll = self.panel_scroll.clamp(0.0, max);
        self.panel_scroll_shared.store((self.panel_scroll * 100.0) as i32, Ordering::Relaxed);
    }

    /// 滚动面板：`delta>0` 向下（查看更靠后的行）。返回是否发生位移。
    pub fn scroll_panel_by(&mut self, delta: f32) -> bool {
        let max = self.panel_scroll_max();
        if max <= 0.0 {
            if self.panel_scroll != 0.0 {
                self.panel_scroll = 0.0;
                self.panel_scroll_shared.store(0, Ordering::Relaxed);
            }
            return false;
        }
        let before = self.panel_scroll;
        self.panel_scroll = (self.panel_scroll + delta).clamp(0.0, max);
        self.panel_scroll_shared.store((self.panel_scroll * 100.0) as i32, Ordering::Relaxed);
        (self.panel_scroll - before).abs() > 0.01
    }

    /// 重置面板滚动到顶部（展开时调用）
    fn reset_panel_scroll(&mut self) {
        self.panel_scroll = 0.0;
        self.panel_scroll_shared.store(0, Ordering::Relaxed);
    }

    // ===== 搜索输入（registry 键盘/IME 截获后调用；展开且 searchable 才生效）=====

    /// 在光标处插入一个字符并刷新过滤
    pub fn insert_search_char(&mut self, c: char) {
        let byte_idx = self.search_text.char_indices()
            .nth(self.search_cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.search_text.len());
        self.search_text.insert(byte_idx, c);
        self.search_cursor += 1;
        self.rebuild_rows();
        self.sync_visual();
    }

    /// 在光标处插入一段文本（IME 提交）并刷新过滤
    pub fn insert_search_str(&mut self, text: &str) {
        let byte_idx = self.search_text.char_indices()
            .nth(self.search_cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.search_text.len());
        self.search_text.insert_str(byte_idx, text);
        self.search_cursor += text.chars().count();
        self.rebuild_rows();
        self.sync_visual();
    }

    /// 删除光标前一个字符（Backspace）。返回是否真的删了（供事件层判断要不要刷新/回报）。
    pub fn delete_search_char_before_cursor(&mut self) -> bool {
        if self.search_cursor == 0 {
            return false;
        }
        self.search_cursor -= 1;
        let byte_idx = self.search_text.char_indices()
            .nth(self.search_cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.search_text.len());
        self.search_text.remove(byte_idx);
        self.rebuild_rows();
        self.sync_visual();
        true
    }

    /// 移动搜索光标（`dx` 为 -1/1）。返回是否移动。
    pub fn move_search_cursor(&mut self, dx: i32) -> bool {
        let len = self.search_text.chars().count() as i32;
        let next = (self.search_cursor as i32 + dx).clamp(0, len);
        if next == self.search_cursor as i32 {
            return false;
        }
        self.search_cursor = next as usize;
        true
    }

    /// 清空搜索文本与光标并刷新过滤（收起面板时调用，口径与 Select 的 reset_filter_state 一致）
    pub fn reset_search_state(&mut self) {
        if self.search_text.is_empty() && self.search_cursor == 0 {
            return;
        }
        self.search_text.clear();
        self.search_cursor = 0;
        self.rebuild_rows();
        self.sync_visual();
    }

    /// 是否处于「展开且可搜索」的键入截获态（registry 键盘/IME 路由判据）
    pub fn is_searching(&self) -> bool {
        self.is_expanded && self.is_searchable
    }

    /// 当前面板可见行数（搜索过滤后的行数；测试与调试用）
    pub fn visible_row_count(&self) -> usize {
        self.cur_rows.len()
    }

    /// 滚轮处理：面板展开且光标落在其可视区时，滚动面板自身并返回 true（消费事件），
    /// 阻止滚轮穿透到父级 ScrollView（否则面板屏幕快照与宿主随父滚动错位）。
    /// `sx/sy` 为屏幕坐标；`delta` 为正=向上滚（查看更靠前的行）。
    pub fn handle_mouse_wheel(&mut self, sx: f32, sy: f32, delta: f32) -> bool {
        if !self.is_expanded {
            return false;
        }
        // 屏幕坐标 → 内容坐标（内部 TreeSelect 需加回父滚动偏移）
        let cy = sy + self.scroll_offset;
        let (px, py) = self.panel_geom();
        let pw = self.panel_w();
        let vh = self.panel_h();
        if sx >= px && sx <= px + pw && cy >= py && cy <= py + vh {
            return self.scroll_panel_by(-delta);
        }
        false
    }

    /// 处理点击，返回 Overlay 动作与事件信息。
    ///
    /// 注意：`mx/my` 为内容空间坐标（与组件 x/y 同坐标系）；
    /// Overlay 命中路径传入的是屏幕坐标，调用方需先加回 scroll_offset。
    /// `source_id` 为组件在 registry 中的 id（展开时用于创建 Overlay 条目）。
    pub fn handle_click(&mut self, mx: f32, my: f32, source_id: u64) -> TreeSelectClickAction {
        // 点击触发框：清除按钮命中 → 清空勾选并派发空 @change（不展开面板——
        // 清除的语义是「恢复未筛」，不是「打开再挑」）；否则切换展开/收起
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            if self.clear_zone_hit(mx, my) {
                let changed = self.clear_selection();
                self.is_clear_hovered = false;
                return if changed {
                    TreeSelectClickAction::Change(Some(String::new()))
                } else {
                    TreeSelectClickAction::Ignored
                };
            }
            if self.is_expanded {
                self.is_expanded = false;
                self.reset_search_state();
                return TreeSelectClickAction::Close;
            }
            self.is_expanded = true;
            self.rebuild_rows();
            self.reset_panel_scroll();
            self.sync_visual();
            return TreeSelectClickAction::Open(Some(self.create_overlay_entry(source_id)));
        }

        if !self.is_expanded {
            return TreeSelectClickAction::Ignored;
        }

        // 面板几何（内容空间）
        let (panel_x, panel_y) = self.panel_geom();
        let panel_w = self.panel_w();
        let panel_h = self.panel_h();
        let in_panel = mx >= panel_x && mx <= panel_x + panel_w
            && my >= panel_y && my <= panel_y + panel_h;
        if !in_panel {
            // 点击面板外：收起（不派发事件）
            self.is_expanded = false;
            self.reset_search_state();
            return TreeSelectClickAction::Close;
        }

        // 命中面板行（行坐标按 panel_scroll 折算：滚动后屏幕行对应内容行索引右移）
        let scroll = self.panel_scroll;
        let row_f = ((my - panel_y - Self::PAD + scroll) / Self::ROW_H).floor();
        if row_f < 0.0 {
            return TreeSelectClickAction::Change(None);
        }
        let row_idx = row_f as usize;
        if row_idx >= self.cur_rows.len() {
            return TreeSelectClickAction::Change(None);
        }

        // 行内水平命中：展开箭头区 / 复选框·标签区
        let row = &self.cur_rows[row_idx];
        let row_y = panel_y + Self::PAD + (row_idx as f32) * Self::ROW_H - scroll;
        let indent_x = panel_x + Self::PAD + (row.depth as f32) * Self::INDENT;
        let arrow_hit = row.has_children
            && mx >= indent_x && mx <= indent_x + Self::ARROW_W
            && my >= row_y && my <= row_y + Self::ROW_H;

        if arrow_hit {
            // 切换展开/收起
            if self.expanded.contains(&row.value) {
                self.expanded.remove(&row.value);
            } else {
                self.expanded.insert(row.value.clone());
            }
            self.rebuild_rows();
            self.sync_visual();
            self.is_expanded = true;
            // 行数变化 → 面板高度变化，需以新 bounds 重注册 Overlay
            return TreeSelectClickAction::Open(Some(self.create_overlay_entry(source_id)));
        }

        // 复选框 / 标签区 → 切换勾选（叶子单切、父节点整子树全切/全不切）
        let leaves = self.descendant_leaves(&row.value);
        let all_checked = !leaves.is_empty()
            && leaves.iter().all(|v| self.checked.contains(v));
        if all_checked {
            for v in &leaves {
                self.checked.remove(v);
            }
        } else {
            for v in &leaves {
                self.checked.insert(v.clone());
            }
        }
        self.rebuild_rows();
        self.sync_visual();
        TreeSelectClickAction::Change(Some(self.value_csv()))
    }

    /// 处理鼠标移动（`mx/my` 为屏幕坐标），返回 (触发框状态变化, 面板重绘需求)
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) -> (bool, bool) {
        let screen_y = self.y - self.scroll_offset;
        let was_hovered = self.is_hovered;
        self.is_hovered = mx >= self.x && mx <= self.x + self.width
            && my >= screen_y && my <= screen_y + self.height;

        // 清除按钮 hover：图标 ⌄ ↔ ✕ 切换属触发框视觉变化，折进第一个返回值让宿主重绘。
        // clear_zone_hit 吃内容坐标，鼠标事件是屏幕坐标，先加回父滚动偏移
        let clear_now = self.is_hovered && self.clear_zone_hit(mx, my + self.scroll_offset);
        let mut clear_changed = false;
        if clear_now != self.is_clear_hovered {
            self.is_clear_hovered = clear_now;
            clear_changed = true;
        }
        let base_changed = was_hovered != self.is_hovered || clear_changed;

        let mut panel_changed = false;
        if self.is_expanded {
            let old_hover = match self.visual.lock() {
                Ok(g) => g.hover,
                Err(_) => None,
            };
            let mut new_hover: Option<usize> = None;
            let panel_x = self.x;
            let panel_y = screen_y + self.height + Self::GAP;
            let panel_w = self.panel_w();
            let panel_h = self.panel_h();
            let scroll = self.panel_scroll;
            if mx >= panel_x && mx <= panel_x + panel_w
                && my >= panel_y && my <= panel_y + panel_h {
                let row_f = ((my - panel_y - Self::PAD + scroll) / Self::ROW_H).floor();
                if row_f >= 0.0 {
                    let r = row_f as usize;
                    if r < self.cur_rows.len() {
                        new_hover = Some(r);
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
        (base_changed, panel_changed)
    }

    /// 清除悬停态（鼠标移出组件区域时由 registry / ScrollView 调用）
    pub fn clear_hover(&mut self) -> bool {
        let mut changed = false;
        if self.is_hovered {
            self.is_hovered = false;
            changed = true;
        }
        if self.is_clear_hovered {
            self.is_clear_hovered = false;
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

    /// 收起面板（外部点击/滚动时由 registry / ScrollView 调用），不派发事件。
    /// 收起即清空搜索（展开时触发框是搜索输入框，残留文本会在下次展开时闪现旧词）。
    pub fn close_expanded(&mut self) {
        if self.is_expanded {
            self.is_expanded = false;
            self.reset_search_state();
        }
    }

    /// 创建面板 Overlay 条目（展开时调用），source_id 为组件在 registry 中的 id。
    /// bounds 覆盖触发框与面板；勾选变化不改 bounds（仅重绘），展开/收起行数变化时以新 bounds 重注册。
    pub fn create_overlay_entry(&self, source_id: u64) -> OverlayEntry {
        let screen_y = self.y - self.scroll_offset;
        let panel_x = self.x;
        let panel_y = screen_y + self.height + Self::GAP;
        let panel_w = self.panel_w();
        let panel_h = self.panel_h();

        // bounds 覆盖触发框与面板，保证两者区域内的点击都由 Overlay 接管
        let bounds = (panel_x, screen_y, panel_w.max(self.width), self.height + Self::GAP + panel_h);

        // 渲染所需状态：行数据/悬停通过共享视觉态动态读取（勾选变化无需重注册）；
        // 滚动偏移经共享原子每帧读取（滚动无需重注册，仅需 overlay-dirty 重绘）
        let visual = Arc::clone(&self.visual);
        let scroll_shared = Arc::clone(&self.panel_scroll_shared);

        let render_fn: crate::component::widget::widget_trait::OverlayRenderFn =
            Box::new(move |render: &mut dyn Render| {
                let vis = match visual.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => TreeSelectVisual::default(),
                };
                // 每帧从共享原子读取滚动偏移（存储值=偏移×100），夹到 [0, 完整行区高-可视行区高]
                let content_h = (vis.rows.len() as f32) * Self::ROW_H;
                let view_h = (panel_h - Self::PAD * 2.0).max(0.0);
                let scroll_max = (content_h - view_h).max(0.0);
                let scroll = (scroll_shared.load(Ordering::Relaxed) as f32 / 100.0).clamp(0.0, scroll_max);
                TreeSelect::render_panel(render, panel_x, panel_y, panel_w, panel_h, scroll, &vis);
            });

        let (sx, sw, sh) = (self.x, self.width, self.height);
        let click_fn: crate::component::widget::widget_trait::OverlayClickFn =
            Box::new(move |mx: f32, my: f32| -> bool {
                let in_trigger = mx >= sx && mx <= sx + sw && my >= screen_y && my <= screen_y + sh;
                let in_panel = mx >= panel_x && mx <= panel_x + panel_w
                    && my >= panel_y && my <= panel_y + panel_h;
                in_trigger || in_panel
            });

        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }

    /// 渲染可勾选树面板（Overlay 层，坐标为屏幕坐标）
    /// `panel_h` 为钳制后的可视高度；`scroll` 为当前内部滚动偏移（行区随其上移）
    fn render_panel(
        render: &mut dyn Render,
        panel_x: f32,
        panel_y: f32,
        panel_w: f32,
        panel_h: f32,
        scroll: f32,
        vis: &TreeSelectVisual,
    ) {
        let theme = crate::theme::get_theme();

        // 面板背景 + 边框
        let panel_rect = Rectangle::new_with_radius(
            panel_x as i32, panel_y as i32, panel_w as i32, panel_h as i32,
            Radius::new_with_same(Unit::Px(6)),
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect,
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_dropdown_bg)))
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color))))));

        let font = Font::new(theme.font_family.clone(), 12.0);
        let hover_bg = Color::rgb(245, 246, 248);
        let check_color = Color::rgb(22, 119, 255);
        let box_border = Color::rgb(180, 182, 188);
        let text_color = theme.on_surface_color;

        // 行内容可视窗口（面板背景内部去掉上下内边距）：裁剪绘制，行随 scroll 上移，
        // 超出窗口部分不绘制 → 配合滚动条与滚轮实现内部纵向滚动
        let view_y = panel_y + Self::PAD;
        let view_h = (panel_h - Self::PAD * 2.0).max(0.0);
        render.push_clip(panel_x as i32, view_y as i32, panel_w as u32, view_h as u32);

        for (idx, row) in vis.rows.iter().enumerate() {
            let row_y = panel_y + Self::PAD + (idx as f32) * Self::ROW_H - scroll;
            // 跳过完全不在可视窗口内的行（上下各留一行余量，减少无谓绘制）
            if row_y + Self::ROW_H < view_y || row_y > view_y + view_h {
                continue;
            }

            // 悬停行高亮
            if vis.hover == Some(idx) {
                let bg = Rectangle::new_with_radius(
                    (panel_x + 4.0) as i32, row_y as i32,
                    (panel_w - 8.0) as i32, Self::ROW_H as i32,
                    Radius::new_with_same(Unit::Px(4)),
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(bg,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(hover_bg))))));
            }

            let indent_x = panel_x + Self::PAD + (row.depth as f32) * Self::INDENT;

            // 展开箭头（仅含子节点的行绘制）
            let mut content_x = indent_x;
            if row.has_children {
                let arrow_txt = if row.expanded { "▾" } else { "▸" };
                let arrow = Text::new(
                    indent_x as i32,
                    (row_y + (Self::ROW_H - 12.0) / 2.0) as i32,
                    arrow_txt.to_string(),
                ).with_font(font.clone());
                render.draw_shape(Shape::Text(ShapeAttr(arrow,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(120, 120, 120)))))));
            }
            // 无条件预留箭头列宽：叶子虽无箭头也占位，否则叶子复选框会与父复选框同列对齐、
            // 逐层缩进被「吞掉」（因 INDENT == ARROW_W，深度偏移恰被抵消）
            content_x += Self::ARROW_W;

            // 复选框（方框 + 勾选/半选标记）
            let box_size = 14.0;
            let box_x = content_x;
            let box_y = row_y + (Self::ROW_H - box_size) / 2.0;
            let box_rect = Rectangle::new_with_radius(
                box_x as i32, box_y as i32, box_size as i32, box_size as i32,
                Radius::new_with_same(Unit::Px(3)),
            );
            if row.checked || row.indeterminate {
                render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(check_color))))));
                // 标记（对号 / 半选横线）：按字形实测宽度在 14×14 方框内水平+垂直居中，
                // 避免固定左上偏移导致（尤其窄横线）视觉偏左偏上
                let mark = if row.checked { "✓" } else { "–" };
                let mw = render.get_text_width(mark, 12.0);
                let mk_x = box_x + (box_size - mw) / 2.0;
                let mk_y = box_y + (box_size - 12.0) / 2.0;
                let mk = Text::new(
                    mk_x.max(box_x) as i32,
                    mk_y as i32,
                    mark.to_string(),
                ).with_font(font.clone());
                render.draw_shape(Shape::Text(ShapeAttr(mk,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255)))))));
            } else {
                render.draw_shape(Shape::Rectangle(ShapeAttr(box_rect,
                    DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(box_border))))));
            }

            // 标签文本（超宽截断省略号）
            let label_x = box_x + Self::CHECK_W;
            let reserve = label_x - panel_x;
            let mut text = row.label.clone();
            let max_w = panel_w - reserve - 12.0;
            if max_w > 10.0 && render.get_text_width(&text, 12.0) > max_w {
                while text.chars().count() > 1 && render.get_text_width(&format!("{}…", text), 12.0) > max_w {
                    text.pop();
                }
                text.push('…');
            }
            let tshape = Text::new(
                label_x as i32,
                (row_y + (Self::ROW_H - 12.0) / 2.0) as i32,
                text,
            ).with_font(font.clone());
            render.draw_shape(Shape::Text(ShapeAttr(tshape,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
        }
        render.pop_clip();

        // 滚动条：仅当内容超过可视高度时绘制（提示可滚动，与 Select/List 浅色滚动条一致）
        let content_h = (vis.rows.len() as f32) * Self::ROW_H;
        if content_h > view_h && view_h > 0.0 {
            let scroll_max = content_h - view_h;
            let sb_w = 6.0;
            let sb_x = panel_x + panel_w - sb_w - 3.0;
            let thumb_h = (view_h * (view_h / content_h)).max(16.0);
            let thumb_y = view_y + (scroll / scroll_max) * (view_h - thumb_h);
            let thumb = Rectangle::new_with_radius(
                sb_x as i32, thumb_y as i32, sb_w as i32, thumb_h as i32,
                Radius::new_with_same(Unit::Px(3)),
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(thumb,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color))))));
        }
    }
}

impl Clickable for TreeSelect {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Widget for TreeSelect {
    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 触发框（可勾选树面板由 Overlay 层绘制，保证悬浮于兄弟节点之上）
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

        // 显示文本：展开且可搜索 → 触发框变为搜索输入框（文本/占位符 + 光标线，口径同
        // Select::render_filter_input——展开即聚焦，光标无条件画）；否则显示已选摘要 / 占位符
        let searching = self.is_searching();
        let (text, text_color) = if searching && !self.search_text.is_empty() {
            (self.search_text.clone(), theme.on_surface_color)
        } else if searching {
            ("搜索...".to_string(), Color::rgb(150, 150, 150))
        } else {
            let display = self.display_text();
            if display.is_empty() {
                (self.placeholder.clone(), Color::rgb(150, 150, 150))
            } else {
                (display, theme.on_surface_color)
            }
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

        // 搜索光标线：search_cursor 前的字符实测宽度定位；空文本落在输入区起点
        if searching {
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let before: String = self.search_text.chars().take(self.search_cursor).collect();
            let cursor_x = self.x + 10.0 + if before.is_empty() {
                0.0
            } else {
                render.get_text_width(&before, 12.0)
            };
            let cursor_line = Line {
                p1: Point::new(cursor_x as i32, (self.y + 4.0) as i32),
                p2: Point::new(cursor_x as i32, (self.y + self.height - 4.0) as i32),
                width: 1.0,
                color: theme.input_cursor_color,
            };
            let cursor_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.input_cursor_color)));
            render.draw_shape(Shape::Line(ShapeAttr(cursor_line, cursor_draw_attr)));
        }

        // 右侧图标：hover 且已有选中（非搜索态）→ 清除按钮 ✕（热区悬停加深），否则画几何 chevron。
        // 下拉箭头刻意用线段而非 `⌄` 字形：U+2304 在 12px 正文字体下墨迹既窄（实测宽约 5px）
        // 又偏 em-box 下沿（实测中心比框心低约 4px），无法靠偏移同时修正宽度与垂直居中。
        // 几何 chevron 的包围盒中心恒为 (cx, cy)，与 Select 的箭头口径一致。
        let show_clear = self.is_hovered && !self.is_searching() && self.has_selection();
        if show_clear {
            let c = if self.is_clear_hovered {
                Color::rgb(96, 98, 102)
            } else {
                Color::rgb(170, 172, 178)
            };
            let clear = Text::new(
                (self.x + self.width - 20.0) as i32,
                (self.y + (self.height - 12.0) / 2.0) as i32,
                "✕".to_string(),
            ).with_font(font);
            render.draw_shape(Shape::Text(ShapeAttr(clear,
                DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
        } else {
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let (cx, cy) = (self.x + self.width - 16.0, self.y + self.height / 2.0);
            let color = Color::rgb(150, 150, 150);
            let [left, tip, right] = chevron_points(cx, cy, self.is_expanded);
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
        // value 需按选中集合解析、且与数据到达顺序相关（可能挂起），手动处理
        if attr_name == "value" {
            if self.nodes.is_empty() {
                // 数据绑定尚未到达：挂起，set_nodes 后应用
                self.pending_value = Some(value.to_string());
            } else {
                self.set_value_csv(value);
            }
            return;
        }
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

/// 下拉 chevron 的几何顶点 `[左端, 尖端, 右端]`（屏幕坐标，i32）。
///
/// TreeSelect / Cascader 共用；中心 `(cx, cy)` 即触发框右端图标的中心——包围盒严格
/// 关于 cy 对称（上沿 `cy - HALF_H`、尖端 `cy + HALF_H`），不会再像 `⌄` 字形那样
/// 偏 em-box 下沿。`up=false` 画向下的 V，`up=true` 画向上的 Λ（展开态）。
const CHEVRON_HALF_W: f32 = 5.0;
const CHEVRON_HALF_H: f32 = 3.0;

pub(crate) fn chevron_points(cx: f32, cy: f32, up: bool) -> [(i32, i32); 3] {
    let (tip_y, end_y) = if up {
        (cy - CHEVRON_HALF_H, cy + CHEVRON_HALF_H)
    } else {
        (cy + CHEVRON_HALF_H, cy - CHEVRON_HALF_H)
    };
    [
        ((cx - CHEVRON_HALF_W) as i32, end_y as i32),
        (cx as i32, tip_y as i32),
        ((cx + CHEVRON_HALF_W) as i32, end_y as i32),
    ]
}

#[cfg(test)]
mod searchable_tests {
    use super::*;

    /// 清除按钮（✕）：hover 且已有选中时出现在下拉箭头位置，点击清空并以空串派发 @change。
    #[test]
    fn clear_zone_click_empties_selection_and_reports_change() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.set_nodes(flat_sample());
        ts.set_value_csv("心内科,呼吸科");
        assert!(ts.has_selection());
        // 命中清除热区（触发框右端；handle_click 吃内容坐标）
        let (z0, z1) = ts.clear_zone();
        let mx = (z0 + z1) / 2.0;
        match ts.handle_click(mx, 16.0, 1) {
            TreeSelectClickAction::Change(Some(v)) => assert_eq!(v, "", "清除应以空串派发 @change"),
            TreeSelectClickAction::Change(None) => panic!("清除不应命中 None 分支"),
            TreeSelectClickAction::Open(_) | TreeSelectClickAction::Close | TreeSelectClickAction::Ignored => {
                panic!("清除热区点击不应落入其他动作分支")
            }
        }
        assert!(!ts.has_selection());
        assert_eq!(ts.display_text(), "");
        // 再点同一位置（无选中）：清除区失效，回到「切换展开」语义
        match ts.handle_click(mx, 16.0, 1) {
            TreeSelectClickAction::Open(_) => {}
            TreeSelectClickAction::Change(_) | TreeSelectClickAction::Close | TreeSelectClickAction::Ignored => {
                panic!("无选中时同一点应展开面板")
            }
        }
    }

    /// 清除区只在「有选中」时接管：热区命中判定随选中态翻转；搜索态不显示/不命中。
    #[test]
    fn clear_zone_gating() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.set_value_csv("心内科");
        ts.is_hovered = true;
        let (z0, z1) = ts.clear_zone();
        let mx = (z0 + z1) / 2.0;
        assert!(ts.clear_zone_hit(mx, 16.0), "有选中 + hover ⇒ 热区命中");
        ts.checked.clear();
        assert!(!ts.clear_zone_hit(mx, 16.0), "无选中 ⇒ 热区不接管");
        ts.set_value_csv("心内科");
        ts.is_expanded = true; // 搜索态：触发框变成搜索输入框，✕ 让位
        ts.insert_search_char('心');
        assert!(!ts.clear_zone_hit(mx, 16.0), "搜索态 ⇒ 热区不接管");
    }

    /// clear_selection 供应用侧直接清选：有勾选返回 true 并清空，空时返回 false。
    #[test]
    fn clear_selection_is_idempotent() {
        let mut ts = TreeSelect::new(0.0, 0.0, 150.0, 32.0);
        ts.set_nodes(nested_sample());
        ts.set_value_csv("心内科");
        assert!(ts.clear_selection());
        assert!(!ts.clear_selection());
        // 清除不动展开态：父节点保持展开
        assert!(ts.expanded.contains("内科系统"));
    }

    fn flat_sample() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("全部科室", "全部科室"),
            TreeSelectNode::new("呼吸科", "呼吸科"),
            TreeSelectNode::new("心内科", "心内科"),
            TreeSelectNode::new("心外科", "心外科"),
            TreeSelectNode::new("急诊科", "急诊科"),
        ]
    }

    /// 两级树：父节点「内科系统」下挂心内科/呼吸科
    fn nested_sample() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("内科系统", "内科系统")
                .with_children(vec![
                    TreeSelectNode::new("心内科", "心内科"),
                    TreeSelectNode::new("呼吸科", "呼吸科"),
                ]),
            TreeSelectNode::new("急诊科", "急诊科"),
        ]
    }

    #[test]
    fn search_filters_rows_by_label_substring() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        assert_eq!(ts.cur_rows.len(), 5);
        ts.insert_search_char('心');
        let labels: Vec<&str> = ts.cur_rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["心内科", "心外科"]);
        // 退格恢复全量
        assert!(ts.delete_search_char_before_cursor());
        assert_eq!(ts.cur_rows.len(), 5);
    }

    #[test]
    fn parent_match_shows_whole_subtree_and_forces_expand() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        // 默认全展开：内科系统 + 心内科 + 呼吸科 + 急诊科 = 4 行
        assert_eq!(ts.cur_rows.len(), 4);
        // 收起父节点后：内科系统(收起) + 急诊科 = 2 行
        ts.expanded.remove("内科系统");
        ts.rebuild_rows();
        assert_eq!(ts.cur_rows.len(), 2);
        // 搜索「内」：父命中 ⇒ 整子树强制展开显示（内科系统 + 心内科 + 呼吸科），急诊科隐藏
        ts.insert_search_char('内');
        assert_eq!(ts.cur_rows.len(), 3, "父节点命中应整子树显示");
        assert!(ts.cur_rows[0].expanded);
    }

    #[test]
    fn ancestor_shown_as_path_when_only_descendant_matches() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        ts.insert_search_char('呼');
        let labels: Vec<&str> = ts.cur_rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, vec!["内科系统", "呼吸科"], "祖先作路径显示");
        assert!(ts.cur_rows[0].expanded);
    }

    #[test]
    fn no_match_hides_everything() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.insert_search_char('z');
        assert!(ts.cur_rows.is_empty());
    }

    #[test]
    fn close_expanded_clears_search_text() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.is_expanded = true;
        ts.insert_search_char('呼');
        assert_eq!(ts.cur_rows.len(), 1);
        ts.close_expanded();
        assert!(ts.search_text.is_empty());
        assert_eq!(ts.search_cursor, 0);
        assert_eq!(ts.cur_rows.len(), 5);
    }

    #[test]
    fn search_does_not_mutate_expanded_state() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(nested_sample());
        ts.expanded.remove("内科系统");
        ts.insert_search_char('呼');
        // 搜索态：内科系统作路径强制展开 + 呼吸科，急诊科隐藏
        assert_eq!(ts.cur_rows.len(), 2);
        ts.reset_search_state();
        assert!(!ts.expanded.contains("内科系统"), "搜索展开是纯显示态");
        assert_eq!(ts.cur_rows.len(), 2, "清空搜索恢复原展开态（内科系统收起）");
        assert!(!ts.cur_rows[0].expanded);
    }

    #[test]
    fn dsl_searchable_attr_maps_to_is_searchable() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.set_attr("searchable", "true");
        assert!(ts.is_searchable, "searchable 属性应映射到 is_searchable");
        ts.set_attr("filterable", "true");
        assert!(ts.is_searchable, "filterable 为等价别名");
        // 非搜索态下 is_searching 恒 false
        ts.is_expanded = true;
        assert!(ts.is_searching());
    }

    #[test]
    fn cursor_movement_and_ime_insert() {
        let mut ts = TreeSelect::new(0.0, 0.0, 140.0, 32.0);
        ts.is_searchable = true;
        ts.set_nodes(flat_sample());
        ts.insert_search_str("呼吸");
        assert_eq!(ts.search_text, "呼吸");
        assert_eq!(ts.search_cursor, 2);
        assert!(ts.move_search_cursor(-1));
        ts.insert_search_char('科');
        assert_eq!(ts.search_text, "呼科吸");
        assert_eq!(ts.search_cursor, 2);
        // 「呼科吸」无命中科室
        assert!(ts.cur_rows.is_empty());
    }

    /// 下拉 chevron 必须关于 cy 严格居中、宽度固定 10px、展开时翻向上。
    /// 这条钉住「⌄ 字形偏 em-box 下沿且窄」的回归——几何化后不再依赖字形墨迹。
    #[test]
    fn chevron_is_centered_and_fixed_width() {
        let (cx, cy) = (100.0_f32, 16.0_f32);
        let [left, tip, right] = super::chevron_points(cx, cy, false);
        // 上沿两端同高、关于 cx 对称、宽 10px
        assert_eq!(left.1, right.1);
        assert_eq!(right.0 - left.0, 10);
        assert_eq!((left.0 + right.0) / 2, cx as i32);
        // V 形包围盒关于 cy 对称：end_y = cy-3, tip = cy+3 → 中点 = cy
        assert_eq!(left.1, (cy - super::CHEVRON_HALF_H) as i32);
        assert_eq!(tip.1, (cy + super::CHEVRON_HALF_H) as i32);
        assert_eq!((left.1 + tip.1) / 2, cy as i32);

        // 展开态翻向上：tip 在 cy-3、两端在 cy+3
        let [ul, utip, ur] = super::chevron_points(cx, cy, true);
        assert_eq!(utip.1, (cy - super::CHEVRON_HALF_H) as i32);
        assert_eq!(ul.1, (cy + super::CHEVRON_HALF_H) as i32);
        assert_eq!(ul.1, ur.1);
    }
}
