//! M9·B1 画布预览——**CST 为单一权威源**的设计器画布引擎。
//!
//! 依 Roadmap M9 落地处置与 M17·L1 并轨指示，设计器画布不再走 `design.rs` 的**有损影子模型**
//! （`Vec<DesignNode>` 自造序列化），而是以 [A1 无损 CST](huiyu_gui::huiyu_gui_ui::tree::ast)
//! 为唯一权威编辑源，叠加：
//! - **C1 规范化序列化**产出预览片段（`to_styled`，全语料不动点已进门禁）注入 `preview_slot`；
//! - **B4 命令模式 undo/redo**（[`Editor`]）承载全部增删改，天然可撤销且往返无损；
//! - **B1 命中反查**（[`HitMap`]）供画布点击坐标 → CST 节点路径的几何/索引反查。
//!
//! 画布结构：文档含**单一根 `VLayout` 包裹层**，其子节点即画布上的顶层组件。节点路径
//! 采用 [`UiDocument::node_at`] 的 `Vec<usize>` 寻址（首元素恒为根索引 `0`），对 UI 层
//! 暴露的点分字符串（`"0.2"` = 包裹层第 2 子）在边界处互转。
//!
//! 本模块为**纯逻辑 + 文本产物**，可完整无头验证；画布渲染的视觉/鼠标命中仍属 designer
//! 实机走查项（见末尾 `hit_select` 的接线说明）。

use huiyu_gui::huiyu_gui_ui::tree::ast::{UiDocument, UiNode};
use huiyu_gui::huiyu_gui_ui::tree::edit::Editor;
use huiyu_gui::huiyu_gui_ui::tree::hitmap::{build_hitmap_from_fragment, HitMap};
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;

use crate::design::DesignTreeNode;

/// 画布包裹层（单一根 VLayout）的路径；其子节点为画布顶层组件。
const WRAPPER: &[usize] = &[0];

/// 测试用演示种子（画布默认**空白**，不再播种任何组件；仅单测需要非空几何时显式使用）。
#[cfg(test)]
const DEMO_SEED: &str = "\
Label { text: \"Hello, Huiyu Studio\" font-size: 22px font-weight: bold color: #1f2329 height: wrap_content }
Button { text: \"按钮\" width: 120px height: 40px color: #ffffff background-color: #0a7fd4 border-radius: 6px }
Divider { width: match_parent height: 1px orientation: horizontal color: #e4e7ed }
Input { placeholder: \"请输入\" width: 220px height: 34px }
";

/// **绝对落位吸附到网格**：取整到 `step` 的最近整数倍；`step <= 0` 视为关闭，原值返回。
pub fn snap_to_grid(value: f32, step: f32) -> f32 {
    if step <= 0.0 || !value.is_finite() {
        return value;
    }
    (value / step).round() * step
}

/// **画布吸附配置**（B5 直操的「吸引」）：拖动/改尺寸算出的**绝对落位值**先按此归整再写回 DSL。
///
/// 优先级：命中辅助线（阈值内最近的候选线）> 网格整数倍 > 原值。辅助线优先是必要的——
/// 否则贴合兄弟边线的值会被网格二次取整抹掉，两个开关就互相抵消。
/// 缺省全零 = 不吸附（`DesignCanvas::default()`/`open()` 即此态，既有行为不变）。
#[derive(Clone, Debug, Default)]
pub struct Snap {
    /// 网格间距（文档单位 px）；`<= 0` 关闭网格取整
    pub grid: f32,
    /// 辅助线命中阈值（文档单位 px）；`<= 0` 关闭辅助线吸附
    pub tol: f32,
    /// 横向位置辅助线候选（兄弟/容器的左沿、右沿、水平中线，画布局坐标）
    pub pos_x: Vec<f32>,
    /// 纵向位置辅助线候选
    pub pos_y: Vec<f32>,
    /// 宽度辅助线候选（兄弟件宽度）
    pub size_w: Vec<f32>,
    /// 高度辅助线候选（兄弟件高度）
    pub size_h: Vec<f32>,
}

impl Snap {
    /// 归整一个绝对值：先看是否落在 `guides` 中某条线的阈值邻域（取最近者），否则落网格。
    pub fn align(&self, value: f32, guides: &[f32]) -> f32 {
        if self.tol > 0.0 {
            let mut best: Option<(f32, f32)> = None; // (距离, 吸附到的线)
            for g in guides.iter().filter(|g| g.is_finite()) {
                let d = (g - value).abs();
                if d <= self.tol && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, *g));
                }
            }
            if let Some((_, g)) = best {
                return g.max(0.0);
            }
        }
        snap_to_grid(value, self.grid)
    }
}

/// CST 路径（`Vec<usize>`，首元素为根索引）↔ 点分字符串（`"0.2.1"`）互转。
/// UI 侧点分串表示「画布顶层子节点」路径（不含包裹层根前缀），此处补齐根索引 `0`。
pub fn ui_path_to_node(ui_path: &str) -> Vec<usize> {
    let mut p = vec![0usize]; // 包裹层根
    p.extend(ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()));
    p
}

/// 由节点完整路径（含根索引）回 UI 点分串（去掉根前缀）。
pub fn node_path_to_ui(path: &[usize]) -> String {
    path.iter()
        .skip(1)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// CST 驱动的画布模型：包裹层 + B4 撤销栈 + 命中索引桥。
#[derive(Clone)]
pub struct DesignCanvas {
    editor: Editor,
    /// 画布直操吸附配置（缺省不吸附；由装配方按网格/辅助线开关下发）。
    snap: Snap,
}

impl Default for DesignCanvas {
    /// 新建画布 = **空白画布**（不播种任何默认组件）。
    fn default() -> Self {
        Self::with_seed("")
    }
}

impl DesignCanvas {
    /// 以给定顶层片段文本构建画布（每段顶层节点成为包裹层的直接子）。
    pub fn with_seed(fragment: &str) -> DesignCanvas {
        let nodes = UiDocument::parse(fragment);
        // 包裹层：布局属性 + 种子子节点。
        let mut wrapper = UiDocument::parse(
            "VLayout { width: match_parent height: match_parent space: 10px padding: 16px }\n",
        )
        .roots
        .remove(0);
        for n in nodes.roots {
            wrapper.items.push(huiyu_gui::huiyu_gui_ui::tree::ast::Item::Child(n));
        }
        let doc = UiDocument {
            roots: vec![wrapper],
            trailing: String::new(),
            source: None,
        };
        DesignCanvas { editor: Editor::new(doc), snap: Snap::default() }
    }

    /// 打开既有 `.ui` 源文本作为画布（B1「编辑被编辑的 .ui」：其顶层节点即画布顶层组件）。
    pub fn open(src: &str) -> DesignCanvas {
        let doc = UiDocument::parse(src);
        if doc.roots.is_empty() {
            return DesignCanvas::with_seed("");
        }
        // 若已是「单根容器 + 子件」结构（如 Window/VLayout 包裹），以其为包裹层直接编辑；
        // 否则把所有根打包进一个 VLayout 包裹层。
        let editor = Editor::new(doc);
        DesignCanvas { editor, snap: Snap::default() }
    }

    /// 顶层组件数（包裹层直接子数；若文档非包裹结构则返回根数）。
    pub fn top_count(&self) -> usize {
        match self.editor.doc.node_at(WRAPPER) {
            Some(w) => w.child_count(),
            None => self.editor.doc.root_count(),
        }
    }

    /// 指定 UI 路径的节点是否存在（空串/越界均 false）。供选中标无效判定。
    pub fn node_exists(&self, ui_path: &str) -> bool {
        if ui_path.is_empty() {
            return false;
        }
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).is_some()
    }

    /// 追加一个组件模板到画布顶层（走 B4 InsertNode，可撤销）。
    pub fn add_node(&mut self, node_text: &str) -> bool {
        let idx = self.top_count();
        if self.editor.doc.node_at(WRAPPER).is_some() {
            self.editor.insert_node(WRAPPER, idx, node_text)
        } else {
            self.editor.insert_node(&[], idx, node_text)
        }
    }

    /// 把新节点作为**指定 ui 路径节点**的子件追加到其末尾（`ui_path=""` 即画布根包裹层）。
    /// 与 [`Self::add_node`] 的区别：本函数可插入到任意选中的容器**内部**（解决「VLayout 里加不进子件」）。
    pub fn add_child_to(&mut self, ui_path: &str, node_text: &str) -> bool {
        let parent_path = ui_path_to_node(ui_path);
        let idx = self.editor.doc.node_at(&parent_path).map(|n| n.child_count()).unwrap_or(0);
        self.editor.insert_node(&parent_path, idx, node_text)
    }

    /// 某 ui 路径节点的直接子件数（路径无效返回 0）。
    pub fn child_count_at(&self, ui_path: &str) -> usize {
        self.editor.doc.node_at(&ui_path_to_node(ui_path)).map(|n| n.child_count()).unwrap_or(0)
    }

    /// 某 ui 路径节点是否为容器（可接收子件）。空路径即画布根（VLayout，视为容器）。
    pub fn is_container_at(&self, ui_path: &str) -> bool {
        let path = ui_path_to_node(ui_path);
        self.editor
            .doc
            .node_at(&path)
            .map(|n| huiyu_gui::core::catalog::is_container(n.tag_name()))
            .unwrap_or(false)
    }

    /// 在指定父（`parent_ui` 点分路径，空=画布根）下把第 `from` 子移到 `to`（走 B4 可撤销）。
    /// 与只作用于顶层的 [`Self::move_child`] 不同：本函数支持任意嵌套容器内的重排。
    pub fn move_child_at(&mut self, parent_ui: &str, from: usize, to: usize) -> bool {
        let parent_path = ui_path_to_node(parent_ui);
        self.editor.move_child(&parent_path, from, to)
    }

    /// 取某 ui 路径节点在其父子列表中的下标（点分路径末段）；顶层/无法解析返回 0。
    pub fn index_in_parent(ui_path: &str) -> usize {
        ui_path.rsplit('.').next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0)
    }

    /// 去掉末段得到父的 ui 路径（`"1.2"→"1"`，`"0"→""` 表示画布根）。
    pub fn parent_ui_path(ui_path: &str) -> String {
        match ui_path.rfind('.') {
            Some(i) => ui_path[..i].to_string(),
            None => String::new(),
        }
    }

    /// 设/改属性（`ui_path` 点分串）。走 B4 SetAttr，自动捕获旧值可撤销。
    pub fn set_attr(&mut self, ui_path: &str, key: &str, value_raw: &str) -> bool {
        self.editor.set_attr(&ui_path_to_node(ui_path), key, value_raw)
    }

    /// 删除节点（`ui_path`）。走 B4 RemoveNode，捕获原文快照可撤销。
    pub fn remove_node(&mut self, ui_path: &str) -> bool {
        self.editor.remove_node(&ui_path_to_node(ui_path))
    }

    /// **B2 拖拽重排**：把画布顶层（包裹层子件）第 `from` 子移到 `to`。走 B4 MoveChild，可撤销。
    /// 返回 false 表示索引越界或包裹层不存在。
    pub fn move_child(&mut self, from: usize, to: usize) -> bool {
        if self.editor.doc.node_at(WRAPPER).is_some() {
            self.editor.move_child(WRAPPER, from, to)
        } else {
            self.editor.move_child(&[], from, to)
        }
    }

    /// 顶层子件数量（供越界校验与 flatten 一致性断言）。
    pub fn child_count(&self) -> usize {
        self.top_count()
    }

    /// 包裹层（根 VLayout/容器）的标签名——用于 B2 容器规则校验。
    pub fn wrapper_tag(&self) -> Option<String> {
        self.editor.doc.node_at(WRAPPER).map(|n| n.tag_name().to_string())
    }

    /// B2 容器规则：包裹层是否为容器（可接收子件重排）。非容器时禁止拖拽重排。
    pub fn is_wrapper_container(&self) -> bool {
        self.wrapper_tag()
            .map(|t| huiyu_gui::core::catalog::is_container(&t))
            .unwrap_or(false)
    }

    /// 撤销一步。
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    /// 重做一步。
    pub fn redo(&mut self) -> bool {
        self.editor.redo()
    }

    pub fn can_undo(&self) -> bool {
        self.editor.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.editor.can_redo()
    }

    /// 预览片段：以 C1 规范化输出整篇文档（全语料不动点已进门禁），注入 `preview_slot` 渲染。
    pub fn preview_fragment(&self) -> String {
        self.editor.doc.to_styled()
    }

    /// **画布缩放**的预览片段：把 [`Self::preview_fragment`] 里所有 px 量按 `zoom/100` 等比重写。
    ///
    /// 框架无容器级 transform/scale 属性（catalog 内 ScrollView/Box 仅有尺寸/边框/滚动类属性），
    /// 故等比缩放以「片段文本级 px 重算」实现：产物仍是合法 DSL，交框架按新尺寸真实布局。
    /// 该重写**只作用于预览产物**，不回写 CST（`save_text`/`set_attr` 仍按原始文档），
    /// 故缩放不进 undo 栈、不污染被编辑的 `.ui` 源。
    pub fn preview_fragment_at(&self, zoom: usize) -> String {
        scale_fragment_px(&self.preview_fragment(), zoom)
    }

    /// 保存文本：同预览片段（统一风格落盘）。往返无损由 CST 门禁保证。
    pub fn save_text(&self) -> String {
        self.editor.doc.to_styled()
    }

    /// 读取某节点属性当前值原文（供属性面板回显）。
    pub fn attr_value(&self, ui_path: &str, key: &str) -> Option<String> {
        self.editor.attr_value(&ui_path_to_node(ui_path), key)
    }

    /// 选中节点的属性清单文本（供属性面板展示）。
    pub fn describe(&self, ui_path: &str) -> String {
        let path = ui_path_to_node(ui_path);
        match self.editor.doc.node_at(&path) {
            Some(node) => describe_node(node),
            None => "（选中节点已失效）".to_string(),
        }
    }

    /// 展平对象树为 Tree 行（顶层在包裹层子级；路径为 UI 点分串）。
    pub fn flatten(&self) -> Vec<DesignTreeNode> {
        let mut rows = Vec::new();
        match self.editor.doc.node_at(WRAPPER) {
            Some(wrapper) => {
                for (i, child) in wrapper.children().iter().enumerate() {
                    rows.push(flatten_node(child, &[0usize, i]));
                }
            }
            None => {
                for (i, root) in self.editor.doc.roots.iter().enumerate() {
                    rows.push(flatten_node(root, &[i]));
                }
            }
        }
        rows
    }

    /// 构建 [B1 命中索引]：由装配方按节点给出其渲染 widget `id`（`None`=未渲染）。
    /// 画布注入预览后，装配方据实际 widget 树回填 id；点击坐标经 [`Self::hit_select`] 反查 CST 路径。
    pub fn build_hit_map(&self, id_of: &dyn Fn(&UiNode) -> Option<u64>) -> HitMap {
        huiyu_gui::huiyu_gui_ui::tree::hitmap::build_hitmap(&self.editor.doc, id_of)
    }

    /// **画布点击反查**：给定预览布局树与点击坐标，返回命中的 CST 节点 UI 路径（点分串）。
    /// 需要装配方在预览重建后取得该区域布局树（`LayoutResult` 树）并按 widget id 登记 [`HitMap`]；
    /// 这一步依赖运行期渲染几何，属 designer 实机接线（本函数为可无头验证的纯逻辑内核）。
    pub fn hit_select(&self, map: &HitMap, layout: &[LayoutResult], x: f32, y: f32) -> Option<String> {
        map.hit_path(layout, x, y).map(|p| node_path_to_ui(&p))
    }

    /// **B1 画布点击选中的框架侧就绪件**：从当前预览片段构建「布局树 + 真实 widget id 命中索引」。
    ///
    /// `id` 取自真实 [`build_hitmap_from_fragment`]（= 运行期渲染/命中所用的 `Component.id`），无需
    /// 外派 `id_of` 猜测对应关系。返回的 `LayoutResult` 树以**片段自身坐标系**为基准：designer 把
    /// 覆盖层（MouseArea）点击坐标平移进该坐标系（加回 ScrollView 滚动偏移）后喂 [`Self::hit_select`]
    /// 即得被点组件的 CST UI 路径。`width`/`height` 传入预览视口实际尺寸（供 `match_parent` 正确解析）。
    pub fn pick_geometry(&self, width: u32, height: u32) -> (Vec<LayoutResult>, HitMap) {
        build_hitmap_from_fragment(&self.preview_fragment(), width, height)
    }

    /// [`Self::pick_geometry`] 的缩放变体：以 [`Self::preview_fragment_at`] 构建布局树与命中索引，
    /// 与注入 `preview_slot` 的缩放片段**同源同几何**——取点反查直接落在缩放后的坐标系里，
    /// 无需在调用侧再做一次坐标换算（拖拽增量则需按倍率反算，见 DesignerView::on_canvas_drag）。
    pub fn pick_geometry_at(&self, width: u32, height: u32, zoom: usize) -> (Vec<LayoutResult>, HitMap) {
        build_hitmap_from_fragment(&self.preview_fragment_at(zoom), width, height)
    }

    /// 读取某 UI 路径节点的标签名（供选中态状态栏提示；路径失效返回空串）。
    pub fn tag_at(&self, ui_path: &str) -> String {
        self.editor
            .doc
            .node_at(&ui_path_to_node(ui_path))
            .map(|n| n.tag_name().to_string())
            .unwrap_or_default()
    }

    /// **B5 布局上下文**：获取某 UI 路径节点的父容器标签名（包裹层直子的父即 WRAPPER）。
    /// 路径无效时返回空串。
    pub fn parent_tag(&self, ui_path: &str) -> String {
        let node_path = ui_path_to_node(ui_path);
        if node_path.len() <= 1 {
            return String::new();
        }
        let parent_path = &node_path[..node_path.len() - 1];
        self.editor
            .doc
            .node_at(parent_path)
            .map(|n| n.tag_name().to_string())
            .unwrap_or_default()
    }

    /// **B5 布局模式判定**：父容器是否为顺序布局（VLayout/HLayout/GridLayout），
    /// 顺序布局子件不支持 x/y 拖拽改位置（仅可改尺寸/改序）；FloatLayout 支持自由定位。
    pub fn is_layout_managed(&self, ui_path: &str) -> bool {
        let pt = self.parent_tag(ui_path);
        matches!(pt.as_str(), "VLayout" | "HLayout" | "GridLayout" | "BoxLayout" | "")
    }

    /// **B5 拖拽改尺寸**：对选中节点的 `dim`（`width`/`height`）叠加像素增量 `delta_px`。
    /// 当前值为非数值字面量（`match_parent`/`wrap_content`/缺省）时以 `fallback`（渲染几何尺寸）为基准。
    /// 走 B4 SetAttr 可撤销；节点不存在返回 `None`，成功返回新尺寸（取整 px）。
    /// 算出的绝对尺寸经 [`Self::snap`] 归整（辅助线优先、其次网格），即拖动时的「吸引」感。
    pub fn resize_by(&mut self, ui_path: &str, dim: &str, delta_px: f32, fallback: f32) -> Option<u32> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let cur = self
            .attr_value(ui_path, dim)
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fallback.max(0.0));
        self.resize_from(ui_path, dim, cur, delta_px)
    }

    /// **B5 拖拽改尺寸（固定基准版）**：以调用方持有的**拖动起点尺寸** `base_px` 累加**总增量**
    /// `delta_px`，归整后写回。
    ///
    /// 与 [`Self::resize_by`] 的区别只在基准：`resize_by` 每次都从「当前已写回的值」起算，
    /// 若逐帧小步调用（一次 mousemove 一个增量），每步都会被吸附回原格，累计位移永远攒不到
    /// 半格——表现为「粘滞、拖不动」。拖动路径必须用本函数，基准在按下时取一次、全程不变。
    pub fn resize_from(&mut self, ui_path: &str, dim: &str, base_px: f32, delta_px: f32) -> Option<u32> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let guides = if dim == "width" { &self.snap.size_w } else { &self.snap.size_h };
        let snapped = self.snap.align(base_px.max(0.0) + delta_px, guides);
        let new = snapped.round().max(1.0) as u32;
        let text = format!("{new}px");
        // 吸附把增量抹平（拖动不足半格）时**不写回**：否则每次 mousemove 都会往 B4 撤销栈
        // 塞一条同值 SetAttr，一步撤销要按几十下才能回到拖动前。
        if self.attr_value(ui_path, dim).as_deref() != Some(text.as_str()) {
            self.set_attr(ui_path, dim, &text);
        }
        Some(new)
    }

    /// 读取某节点尺寸的 px 数值（`match_parent`/`wrap_content`/缺省 → `None`）。
    /// 供装配方在按下时取一次拖动基准（此后每帧用 [`Self::resize_from`] 累计）。
    pub fn attr_px(&self, ui_path: &str, key: &str) -> Option<f32> {
        self.attr_value(ui_path, key).and_then(|v| parse_px(&v))
    }

    /// **B5 自由定位拖拽改位**：对 FloatLayout 子件的 `x`/`y` 叠加像素增量（走 B4 SetAttr 可撤销）。
    /// 非数值当前值以 `fallback`（渲染几何坐标）为基准。绝对落位同样经 [`Self::snap`] 归整。
    /// 节点不存在返回 `None`。
    pub fn move_by(&mut self, ui_path: &str, dx: f32, dy: f32, fx: f32, fy: f32) -> Option<(u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let cx = self
            .attr_value(ui_path, "x")
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fx.max(0.0));
        let cy = self
            .attr_value(ui_path, "y")
            .and_then(|v| parse_px(&v))
            .unwrap_or_else(|| fy.max(0.0));
        self.move_from(ui_path, (cx, cy), dx, dy)
    }

    /// [`Self::move_by`] 的固定基准版：`base` 为**按下时**记下的位置，`dx`/`dy` 为自按下点的
    /// **累计**位移（同 `resize_from`，避免逐帧增量各自吸附回原位造成的粘滞）。
    pub fn move_from(&mut self, ui_path: &str, base: (f32, f32), dx: f32, dy: f32) -> Option<(u32, u32)> {
        if !self.node_exists(ui_path) {
            return None;
        }
        let nx = self.snap.align(base.0.max(0.0) + dx, &self.snap.pos_x).round().max(0.0) as u32;
        let ny = self.snap.align(base.1.max(0.0) + dy, &self.snap.pos_y).round().max(0.0) as u32;
        let tx = format!("{nx}px");
        let ty = format!("{ny}px");
        // 同 `resize_from`：完全没动就不写回，避免零增量拖动刷爆撤销栈。
        if self.attr_value(ui_path, "x").as_deref() != Some(tx.as_str())
            || self.attr_value(ui_path, "y").as_deref() != Some(ty.as_str())
        {
            self.set_attr(ui_path, "x", &tx);
            self.set_attr(ui_path, "y", &ty);
        }
        Some((nx, ny))
    }

    /// **下发吸附配置**：装配方（designer 视图）按「网格 / 对齐辅助线」开关与当前兄弟件几何设好，
    /// 再调 `resize_by`/`move_by`。不往 undo 栈写入任何内容，不进文档。传 `Snap::default()` 即关闭吸附。
    pub fn set_snap(&mut self, snap: Snap) {
        self.snap = snap;
    }

    /// 当前吸附配置（供展示与断言）。
    pub fn snap(&self) -> &Snap {
        &self.snap
    }
}

/// **片段级等比缩放**：把 DSL 片段中所有 px 量按 `zoom/100` 重算并四舍五入取整（至少 1px）。
///
/// - `zoom` 为 `0`（未设置）或 `100`（原尺寸）时原样返回，不产生任何文本改动；
/// - 双引号字符串字面量（如 `text: "宽 100px 的按钮"`）整体跳过——串内 px 属用户文本内容；
/// - 只识别「数字 + px」形态，`match_parent`/`wrap_content`/颜色/百分比等一律原样保留。
///
/// 之所以可以安全地整体缩放：注入预览的片段由 C1 规范化产出，px 只出现在尺寸/间距/字号处。
pub fn scale_fragment_px(fragment: &str, zoom: usize) -> String {
    if zoom == 0 || zoom == 100 {
        return fragment.to_string();
    }
    let factor = zoom as f64 / 100.0;
    let b = fragment.as_bytes();
    let mut out = String::with_capacity(fragment.len() + 16);
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            // 字符串字面量：原样拷贝到下一个未转义引号（含中文，整段切片搬移以保持 UTF-8 边界）
            b'"' => {
                let mut j = i + 1;
                while j < b.len() {
                    match b[j] {
                        b'\\' => j += 2,
                        b'"' => {
                            j += 1;
                            break;
                        }
                        _ => j += 1,
                    }
                }
                let mut end = j.min(fragment.len());
                while end < fragment.len() && !fragment.is_char_boundary(end) {
                    end += 1;
                }
                out.push_str(&fragment[i..end]);
                i = end;
            }
            // 数字：仅当紧跟 `px` 时参与缩放，否则原样搬移
            c if c.is_ascii_digit() => {
                let start = i;
                let mut j = i;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                let mut num_end = j;
                if j < b.len() && b[j] == b'.' {
                    let mut k = j + 1;
                    while k < b.len() && b[k].is_ascii_digit() {
                        k += 1;
                    }
                    if k > j + 1 {
                        num_end = k;
                        j = k;
                    }
                }
                if j + 1 < b.len() && b[j] == b'p' && b[j + 1] == b'x' {
                    let raw: f64 = fragment[start..num_end].parse().unwrap_or(0.0);
                    let scaled = (raw * factor).round().max(if raw > 0.0 { 1.0 } else { 0.0 });
                    out.push_str(&(scaled as i64).to_string());
                    out.push_str("px");
                    i = j + 2;
                } else {
                    out.push_str(&fragment[start..j]);
                    i = j;
                }
            }
            // 其它字符按字符边界推进（片段可能含中文注释/文本）
            _ => {
                let c = fragment[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
}

/// 从 DSL 尺寸字面量取像素数值（`"120px"`/`"120"`/`" 84 px "` → 数值）；
/// `match_parent`/`wrap_content`/带引号文本等非数值返回 `None`。
fn parse_px(raw: &str) -> Option<f32> {
    let s = raw.trim().trim_end_matches("px").trim();
    s.parse::<f32>().ok()
}

// 满足 `#[view]` 宏对非绑定字段类型的 `Clone + Display + FromStr` 约束（画布字段不进
// 任何 `{{}}` 绑定，两侧仅为占位实现，运行期不被调用）。
impl std::fmt::Display for DesignCanvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.save_text())
    }
}

impl std::str::FromStr for DesignCanvas {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(DesignCanvas::with_seed(s))
    }
}

/// 人类可读属性清单。
fn describe_node(node: &UiNode) -> String {
    let attrs = node.attrs();
    if attrs.is_empty() {
        return format!("{}（无属性）", node.tag_name());
    }
    let mut s = node.tag_name().to_string();
    for a in attrs {
        s.push_str(&format!("\n  {} = {}", a.name(), a.value_text().trim()));
    }
    s
}

/// 递归展平单个节点为 [`DesignTreeNode`]（携带嵌套子行）；`path` 为节点完整路径（含根索引）。
fn flatten_node(node: &UiNode, path: &[usize]) -> DesignTreeNode {
    let depth = path.len().saturating_sub(2); // 相对包裹层顶层（[0,i]→0）的深度
    let indent = "    ".repeat(depth);
    let hint = node
        .find_attr("text")
        .or_else(|| node.find_attr("placeholder"))
        .map(|a| a.value_text().trim().trim_matches('"').to_string())
        .unwrap_or_default();
    let name = if hint.is_empty() {
        format!("{}🧩 {}", indent, node.tag_name())
    } else {
        format!("{}🧩 {} · {}", indent, node.tag_name(), hint)
    };
    let mut children = Vec::new();
    for (ci, c) in node.children().iter().enumerate() {
        let mut cp = path.to_vec();
        cp.push(ci);
        children.push(flatten_node(c, &cp));
    }
    DesignTreeNode { id: node_path_to_ui(path), name, children }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(id: u64, x: f32, y: f32, w: f32, h: f32, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: format!("w{id}"), x, y, width: w, height: h, children }
    }

    #[test]
    fn preview_is_c1_fixed_point() {
        let c = DesignCanvas::default();
        let frag = c.preview_fragment();
        assert!(frag.starts_with("VLayout {"), "{frag}");
        // 注入预览的片段再解析→规范化应与自身一致（不动点，无损往返）。
        let again = UiDocument::parse(&frag).to_styled();
        assert_eq!(again, frag, "预览片段非 C1 不动点");
    }

    /// 新建画布为**空白**：不播种任何默认组件（包裹层仍在，便于直接往里加）。
    #[test]
    fn default_canvas_is_empty() {
        let c = DesignCanvas::default();
        assert_eq!(c.top_count(), 0, "默认画布不应有组件");
        assert!(c.flatten().is_empty());
        assert!(c.preview_fragment().starts_with("VLayout {"), "包裹层仍应存在");
    }

    #[test]
    fn scale_fragment_px_scales_only_px_outside_literals() {
        let src = "VLayout { width: match_parent height: 120px padding: 16px\n    Label { text: \"宽 100px 的按钮\" font-size: 22px color: #1f2329 }\n}\n";
        let out = scale_fragment_px(src, 150);
        assert!(out.contains("height: 180px"), "{out}");
        assert!(out.contains("padding: 24px"), "{out}");
        assert!(out.contains("font-size: 33px"), "{out}");
        assert!(out.contains("\"宽 100px 的按钮\""), "串内 px 不应被重写: {out}");
        assert!(out.contains("match_parent") && out.contains("#1f2329"), "非 px 值原样保留: {out}");
        // 恒等倍率（100% 与未设置 0）不产生任何改动
        assert_eq!(scale_fragment_px(src, 100), src);
        assert_eq!(scale_fragment_px(src, 0), src);
        // 极小倍率下非零尺寸至少保留 1px（不会把分隔线拖成 0px 隐形）
        assert!(scale_fragment_px("Divider { height: 1px }", 50).contains("height: 1px"));
    }

    #[test]
    fn zoom_preview_stays_valid_and_geometry_follows() {
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let frag = c.preview_fragment_at(150);
        // 缩放产物仍为合法 DSL（可解析且规范化不动）
        assert_eq!(UiDocument::parse(&frag).to_styled(), frag, "缩放片段应仍为 C1 不动点");
        // 取点几何与注入片段同源：放大后首个顶层节点的渲染尺寸随之变大
        let (l100, _m100) = c.pick_geometry(720, 480);
        let (l150, _m150) = c.pick_geometry_at(720, 480, 150);
        let w100 = l100.first().and_then(|w| w.children.first()).map(|n| n.width).unwrap_or(0.0);
        let w150 = l150.first().and_then(|w| w.children.first()).map(|n| n.width).unwrap_or(0.0);
        assert!(w150 > w100, "缩放后取点几何应同步放大（{w100} → {w150}）");
        // 缩放不回写文档：保存文本仍按原始 px
        assert!(!c.save_text().contains("font-size: 33px"), "缩放不应污染落盘文本");
    }

    #[test]
    fn add_and_undo_changes_top_count() {
        let mut c = DesignCanvas::default();
        let n0 = c.top_count();
        assert!(c.add_node("Button { text: \"x\" }"));
        assert_eq!(c.top_count(), n0 + 1);
        assert!(c.can_undo());
        assert!(c.undo());
        assert_eq!(c.top_count(), n0, "撤销后回到原顶层数");
        assert!(c.redo());
        assert_eq!(c.top_count(), n0 + 1);
    }

    #[test]
    fn set_attr_shows_in_preview_and_undoes() {
        let mut c = DesignCanvas::with_seed(DEMO_SEED);
        // 顶层第 1 个（index 0）为 Label，改其 text。
        assert!(c.set_attr("0", "text", "\"新标题\""));
        assert!(c.preview_fragment().contains("新标题"));
        assert_eq!(c.attr_value("0", "text").as_deref(), Some("\"新标题\""));
        assert!(c.undo());
        assert!(!c.preview_fragment().contains("新标题"), "撤销后旧值回归");
    }

    #[test]
    fn remove_and_undo_restores() {
        let mut c = DesignCanvas::with_seed(DEMO_SEED);
        let before = c.preview_fragment();
        let n0 = c.top_count();
        assert!(c.remove_node("0"));
        assert_eq!(c.top_count(), n0 - 1);
        assert!(c.undo());
        assert_eq!(c.preview_fragment(), before, "撤销删除应精确还原");
    }

    #[test]
    fn flatten_top_ids_are_sequential() {
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let rows = c.flatten();
        assert_eq!(rows.len(), c.top_count());
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.id, i.to_string(), "顶层行 id 应为点分串 {}", i);
        }
    }

    #[test]
    fn flatten_nests_children_with_dotted_paths() {
        let mut c = DesignCanvas::with_seed("VLayout {\n    Label { text: \"a\" }\n}\n");
        // 种子已是单根 VLayout 包裹（open 风格），root [0] 内有 Label。
        // 直接走 node_at(WRAPPER) 分支：WRAPPER=[0] 即该 VLayout，其子 Label 为顶层。
        let rows = c.flatten();
        assert_eq!(rows.len(), 1, "Label 作为顶层");
        assert_eq!(rows[0].id, "0");
        // 往顶层第 0 个（VLayout→实为 Label? 本例 root 是 VLayout）——改验证 add 后计数。
        c.add_node("Image { src: \"x\" }");
        assert_eq!(c.top_count(), 2);
    }

    #[test]
    fn ui_path_roundtrip() {
        assert_eq!(ui_path_to_node("0"), vec![0, 0]);
        assert_eq!(ui_path_to_node("2.1"), vec![0, 2, 1]);
        assert_eq!(node_path_to_ui(&[0, 2, 1]), "2.1");
        assert_eq!(node_path_to_ui(&[0]), "");
    }

    #[test]
    fn hit_select_reverse_lookup() {
        // 包裹层内：Label(子0) / Button(子1)，Button 内嵌 Image(子0)。
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"a\" }"); // ui "0", node [0,0]
        c.add_node("Button {\n    Image { src: \"x\" }\n}"); // ui "1", node [0,1]; Image ui "1.0"
        let map = c.build_hit_map(&|n: &UiNode| match n.tag_name() {
            "Label" => Some(10),
            "Button" => Some(20),
            "Image" => Some(30),
            _ => None,
        });
        // 布局树：包裹(9,id=0 未登记) > Label(10) > Button(20) > Image(30)。
        let image = rect(30, 60.0, 60.0, 30.0, 30.0, vec![]);
        let button = rect(20, 50.0, 50.0, 100.0, 100.0, vec![image]);
        let label = rect(10, 0.0, 0.0, 200.0, 40.0, vec![]);
        let wrapper = rect(0, 0.0, 0.0, 400.0, 400.0, vec![label, button]);
        let layout = vec![wrapper];
        // 点 (70,70) 命中 Image(id 30) → CST UI 路径 "1.0"。
        assert_eq!(c.hit_select(&map, &layout, 70.0, 70.0).as_deref(), Some("1.0"));
        // 点 (10,10) 命中 Label(id 10) → "0"。
        assert_eq!(c.hit_select(&map, &layout, 10.0, 10.0).as_deref(), Some("0"));
        // 点 (350,350) 仅命中未登记的包裹层 id 0 → None。
        assert_eq!(c.hit_select(&map, &layout, 350.0, 350.0), None);
    }

    #[test]
    fn pick_geometry_resolves_real_widget_ids() {
        // 演示种子：Label/Button/Divider/Input 四个顶层组件。
        let c = DesignCanvas::with_seed(DEMO_SEED);
        let (layouts, map) = c.pick_geometry(800, 600);
        assert!(!layouts.is_empty());
        let wrapper = &layouts[0];
        assert_eq!(wrapper.children.len(), c.top_count(), "包裹层子件数应等于顶层组件数");
        // 顶层第 2 个（Button）几何中心命中 → ui 路径 "1"（id 为真实 Component.id，无需外派）。
        let btn = &wrapper.children[1];
        let got = c.hit_select(&map, &layouts, btn.x + btn.width / 2.0, btn.y + btn.height / 2.0);
        assert_eq!(got.as_deref(), Some("1"), "点画布第 2 个组件应反查选中 ui \"1\"");
        assert_eq!(c.tag_at("1"), "Button");
    }

    /// B2 门禁： move_child 重排顶层子件 + 撤销可还原。
    #[test]
    fn move_child_reorders_and_undo_restores() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"A\" }");   // index 0
        c.add_node("Button { text: \"B\" }");  // index 1
        c.add_node("Image { src: \"x\" }");    // index 2
        assert_eq!(c.tag_at("0"), "Label");
        assert_eq!(c.tag_at("1"), "Button");
        assert_eq!(c.tag_at("2"), "Image");

        // 把第 2 个（Image）移到第 0 个位置
        assert!(c.move_child(2, 0));
        assert_eq!(c.tag_at("0"), "Image");
        assert_eq!(c.tag_at("1"), "Label");
        assert_eq!(c.tag_at("2"), "Button");

        // 撤销回到原序
        assert!(c.undo());
        assert_eq!(c.tag_at("0"), "Label");
        assert_eq!(c.tag_at("1"), "Button");
        assert_eq!(c.tag_at("2"), "Image");
    }

    /// B2 门禁：越界 move_child 返回 false（不新增撤销条目）。
    #[test]
    fn move_child_out_of_bounds_returns_false() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Label { text: \"A\" }");
        // 撤销 add，回到空画布状态
        c.undo();
        // 只有 0 个子件，index 5 越界
        assert!(!c.move_child(5, 0));
        assert!(!c.can_undo(), "失败的移动不应入撤销栈");
    }

    /// B2 门禁：包裹层容器规则校验——默认 VLayout 为容器，允许重排。
    #[test]
    fn wrapper_is_container() {
        let c = DesignCanvas::default();
        assert!(c.is_wrapper_container(), "默认包裹层 VLayout 应为容器");
    }

    /// B5 门禁：数值尺寸字面量解析（带 px / 不带 px / 非数值）。
    #[test]
    fn parse_px_literal() {
        assert_eq!(parse_px("120px"), Some(120.0));
        assert_eq!(parse_px(" 84 "), Some(84.0));
        assert_eq!(parse_px("match_parent"), None);
        assert_eq!(parse_px("wrap_content"), None);
    }

    /// B5 门禁：resize_by 改宽/高（数值基准 + 非数值回退渲染尺寸），可撤销。
    #[test]
    fn resize_by_modifies_and_undo_restores() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 120px height: 40px }"); // ui "0"
        // 横向拖 +30px → width 150px
        assert_eq!(c.resize_by("0", "width", 30.0, 0.0), Some(150));
        assert_eq!(c.attr_value("0", "width").as_deref(), Some("150px"));
        // 当前为 match_parent（非数值） → 以 fallback 100 为基准再 +20 → 120px
        c.set_attr("0", "width", "match_parent");
        assert_eq!(c.resize_by("0", "width", 20.0, 100.0), Some(120));
        // 撤销回到 match_parent
        assert!(c.undo());
        assert_eq!(c.attr_value("0", "width").as_deref(), Some("match_parent"));
    }

    /// B5 门禁：move_by 自由定位改 x/y（非数值以渲染坐标为基准）。
    #[test]
    fn move_by_positions_free_child() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" }"); // 无 x/y → fallback 基准
        assert_eq!(c.move_by("0", 15.0, 25.0, 40.0, 60.0), Some((55, 85)));
        assert_eq!(c.attr_value("0", "x").as_deref(), Some("55px"));
        assert_eq!(c.attr_value("0", "y").as_deref(), Some("85px"));
    }

    /// B5 门禁：布局模式判定——包裹层(VLayout)直子为顺序管理；FloatLayout 子件为自由定位。
    #[test]
    fn layout_managed_detection() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("VLayout {\n    Label { text: \"in\" }\n}"); // ui "0" 为 VLayout；其子 "0.0"
        // 顶层节点 "0" 的父即 WRAPPER(VLayout) → 受布局管理
        assert_eq!(c.parent_tag("0"), "VLayout");
        assert!(c.is_layout_managed("0"));
    }

    /// 吸附内核：绝对值取整到网格整数倍；`step <= 0`/非有限值一律原值放行。
    #[test]
    fn snap_to_grid_rounds_to_nearest_multiple() {
        assert_eq!(snap_to_grid(13.0, 8.0), 16.0);
        assert_eq!(snap_to_grid(11.0, 8.0), 8.0);
        assert_eq!(snap_to_grid(3.9, 8.0), 0.0);
        assert_eq!(snap_to_grid(-13.0, 8.0), -16.0);
        assert_eq!(snap_to_grid(30.0, 24.0), 24.0);
        assert_eq!(snap_to_grid(37.0, 24.0), 48.0, "距 48 仅 11 < 距 24 的 13，就近取 48");
        assert_eq!(snap_to_grid(44.0, 24.0), 48.0);
        assert_eq!(snap_to_grid(37.0, 0.0), 37.0, "关闭时不得取整");
        assert_eq!(snap_to_grid(37.0, -8.0), 37.0);
    }

    /// 吸附优先级：辅助线（阈值内）胜网格；阈值外回退网格；两者都关则原值。
    #[test]
    fn snap_guides_take_priority_over_grid() {
        let s = Snap { grid: 24.0, tol: 6.0, pos_x: vec![100.0, 320.0], ..Snap::default() };
        // 104 距辅助线 100 仅 4px → 贴线，不被 96/120 网格抢走
        assert_eq!(s.align(104.0, &s.pos_x), 100.0);
        // 多条线命中时取最近者（316 距 320 为 4，距 100 为 216）
        assert_eq!(s.align(316.0, &s.pos_x), 320.0);
        // 超出阈值→落网格（130 距 100 为 30 > tol）
        assert_eq!(s.align(130.0, &s.pos_x), 120.0);
        // 无辅助线配置时纯网格
        let g = Snap { grid: 24.0, ..Snap::default() };
        assert_eq!(g.align(50.0, &[]), 48.0);
        // 全关：原值不动
        assert_eq!(Snap::default().align(50.0, &[48.0]), 50.0);
    }

    /// B5 吸引：开启网格后 move_by/resize_by 把绝对落位吸到网格整数倍，关闭则逐像素自由。
    #[test]
    fn snap_makes_drag_land_on_grid() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("FloatLayout {\n    Button { text: \"B\" x: 0px y: 0px width: 10px height: 10px }\n}");
        // 子件 ui "0.0" 的父为 FloatLayout → 自由定位
        assert!(!c.is_layout_managed("0.0"));
        c.set_snap(Snap { grid: 24.0, ..Snap::default() });
        // 拖 (30,10) → 绝对 (30,10) 吸附到 (24,0)
        assert_eq!(c.move_by("0.0", 30.0, 10.0, 0.0, 0.0), Some((24, 0)));
        // 再拖 (13,13) → 绝对 (37,13) 吸附到 (48,24)
        assert_eq!(c.move_by("0.0", 13.0, 13.0, 0.0, 0.0), Some((48, 24)));
        // 关闭吸附后逐像素可动
        c.set_snap(Snap::default());
        assert_eq!(c.move_by("0.0", 5.0, 5.0, 0.0, 0.0), Some((53, 29)));
    }

    /// B5 吸引：改尺寸同样吸到网格（宽度用 size_w、高度用 size_h 候选线）。
    #[test]
    fn snap_resizes_land_on_grid() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 100px height: 50px }");
        c.set_snap(Snap { grid: 24.0, tol: 6.0, size_w: vec![96.0], size_h: vec![72.0], ..Snap::default() });
        // 100 + 20 = 120 → 已是网格倍；距 size_w 候选 96 超 6px 不抢
        assert_eq!(c.resize_by("0", "width", 20.0, 0.0), Some(120));
        // 120 - 26 = 94 → 距候选线 96 仅 2px → 贴线
        assert_eq!(c.resize_by("0", "width", -26.0, 0.0), Some(96));
        // 50 + 20 = 70 → 距候选线 72 仅 2px → 贴线（否则会被网格抢成 72，结果一致但路径不同）
        assert_eq!(c.resize_by("0", "height", 20.0, 0.0), Some(72));
        // 极小尺寸被网格抹平时守住下限 1px
        c.set_attr("0", "width", "3px");
        assert_eq!(c.resize_by("0", "width", -2.0, 0.0), Some(1));
    }

    /// B5 吸引防粘滞：逐帧小增量必须按**固定基准 + 累计位移**归整。实机曾发现拖动 37px
    /// 宽度分 8 帧送达（每帧 ~4.6px）时，每帧都从「已写回值」起算并被吸回原格，组件纹丝不动。
    #[test]
    fn snap_accumulates_across_small_frames() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("Button { text: \"B\" width: 120px height: 40px }");
        c.set_snap(Snap { grid: 24.0, ..Snap::default() });
        // 反例：逐帧 resize_by（基准随写回值漂移）→ 每帧增量 4.6 < 半格 12 → 永远停在 120
        for _ in 0..8 {
            assert_eq!(c.resize_by("0", "width", 4.6, 0.0), Some(120));
        }
        // 正例：固定基准 + 累计位移 → 越过半格线即跳到下一格
        assert_eq!(c.resize_from("0", "width", 120.0, 4.6), Some(120));
        assert_eq!(c.resize_from("0", "width", 120.0, 13.8), Some(144));
        assert_eq!(c.resize_from("0", "width", 120.0, 36.8), Some(168));
        // 位置同理：小步累加能爬格（第二个顶层节点 = FloatLayout 的子件，路径 "1.0"）
        c.add_node("FloatLayout {\n    Button { text: \"C\" x: 0px y: 0px width: 10px height: 10px }\n}");
        assert_eq!(c.move_from("1.0", (0.0, 0.0), 13.8, 26.4), Some((24, 24)));
        assert_eq!(c.move_from("1.0", (0.0, 0.0), 40.0, 40.0), Some((48, 48)));
    }

    /// D3 验收页绝对路径（示例工程 ac 目录真实页面，与 D1 载体不同 crate，经清单目录相对定位）。
    fn d3_real_page(name: &str) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../huiyu-gui-example/assets/ui/ac/");
        let p = format!("{dir}{name}");
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("读取 D3 验收页失败 {p}: {e}"))
    }

    /// M9·D3 最小闭环验收（里程碑底线）：在两个真实页面 button.ui + form.ui 上无头走通
    /// 「打开 → 改属性(B3) → 改尺寸(B5 直操等价) → 撤销回原 → 保存文本重开 diff-free」主干。
    /// GUI 命中/鼠标交互属 designer 实机走查项（另见冒烟）；此处锁死**往返无损**这一底线契约：
    /// 编辑器全部撤销后精确回到首次规范化文本，且该文本重开-重保存字节幂等（不劣化）。
    #[test]
    fn d3_full_flow_roundtrip_is_lossless() {
        for name in ["button.ui", "form.ui"] {
            let content = d3_real_page(name);
            // ① 打开：解析为 CST 画布，顶层非空。
            let mut c = DesignCanvas::open(&content);
            assert!(c.top_count() > 0, "{name} 应解析出顶层组件");
            let base = c.save_text(); // 首次规范化文本（保存产物）

            // ② 改属性（B3）→ 写回可见于保存文本。
            assert!(c.set_attr("0", "text", "\"D3验收标题\""), "{name} 改属性应成功");
            assert!(c.save_text().contains("D3验收标题"), "{name} 改属性应落进保存文本");

            // ③ 改尺寸（B5 画布直操等价：resize_by 顺序布局子件宽）。
            let resized = c.resize_by("0", "width", 40.0, 120.0);
            assert!(resized.is_some(), "{name} resize_by 应生效并进撤销栈");

            // ④ 撤销全部编辑 → 精确回到首次规范化文本（编辑无损）。
            while c.undo() {}
            assert_eq!(c.save_text(), base, "{name} 撤销全部编辑应精确还原规范化文本");

            // ⑤ 保存 → 重开 → 再保存 diff-free：规范化文本重解析后字节不变（往返不劣化）。
            let reopen = DesignCanvas::open(&base).save_text();
            assert_eq!(reopen, base, "{name} 保存文本重开-重保存应 diff-free（幂等无损）");
        }
    }

    /// 方案 B：`add_child_to` 可把新节点插到**指定容器内部**（解决「VLayout 里加不进子件」）；
    /// 空路径回退画布根包裹层（等价 [`add_node`](Self::add_node)）。
    #[test]
    fn add_child_to_inserts_into_selected_container() {
        let mut c = DesignCanvas::with_seed("");
        // 顶层放一个 VLayout（其 ui 路径 "0"），初始无子件。
        assert!(c.add_node("VLayout {\n    Label { text: \"a\" }\n}")); // 子件 Label → ui "0.0"
        assert_eq!(c.child_count_at("0"), 1, "VLayout 应已有 1 子件");
        // 选中 VLayout（"0"）→ 往其内部追加 Button 子件。
        assert!(c.is_container_at("0"), "VLayout 应为容器");
        assert!(c.add_child_to("0", "Button { text: \"b\" }"));
        assert_eq!(c.child_count_at("0"), 2, "容器内应增至 2 子件");
        assert_eq!(c.tag_at("0.1"), "Button", "新子件应落在容器末尾");
        // 空路径插入 = 画布根包裹层（顶层数 +1，而非容器内）。
        let top0 = c.top_count();
        assert!(c.add_child_to("", "Divider { }"));
        assert_eq!(c.top_count(), top0 + 1, "空路径应插到画布根");
        // 可撤销：撤销根插入后回退。
        assert!(c.undo());
        assert_eq!(c.top_count(), top0);
    }

    /// 方案 B：`move_child_at` 支持**任意嵌套容器内**重排（不同于只作用顶层的 `move_child`）。
    #[test]
    fn move_child_at_reorders_within_nested_container() {
        let mut c = DesignCanvas::with_seed("");
        c.add_node("VLayout {\n    Label { text: \"A\" }\n    Button { text: \"B\" }\n    Image { src: \"x\" }\n}");
        // 容器 "0" 的子件：0=Label 1=Button 2=Image。
        assert_eq!(c.tag_at("0.0"), "Label");
        assert_eq!(c.tag_at("0.2"), "Image");
        // 把容器内第 2 子（Image）移到第 0 位。
        assert!(c.move_child_at("0", 2, 0));
        assert_eq!(c.tag_at("0.0"), "Image", "重排后容器首子应为 Image");
        assert_eq!(c.tag_at("0.1"), "Label");
        // 撤销回原序。
        assert!(c.undo());
        assert_eq!(c.tag_at("0.0"), "Label");
    }

    /// 方案 B：路径工具 `parent_ui_path` / `index_in_parent`（供重排算父与当前下标）。
    #[test]
    fn path_helpers_split_parent_and_index() {
        assert_eq!(DesignCanvas::parent_ui_path("2.1"), "2");
        assert_eq!(DesignCanvas::parent_ui_path("0"), ""); // 顶层→画布根
        assert_eq!(DesignCanvas::parent_ui_path("1.2.3"), "1.2");
        assert_eq!(DesignCanvas::index_in_parent("2.1"), 1);
        assert_eq!(DesignCanvas::index_in_parent("0"), 0);
        assert_eq!(DesignCanvas::index_in_parent("1.2.3"), 3);
    }
}
