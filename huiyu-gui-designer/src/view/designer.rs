//! 设计模式视图（`ui/designer`，crate 内 `assets/ui/designer.ui`）——对齐原型屏②。
//!
//! 承载可视化画布编辑：左控件库点击追加节点、中画布实时预览（`update_region("preview_slot")` 运行期局部重建）、
//! 右对象树选中 + 属性编辑。画布状态（`design_nodes`）为视图内部态，逻辑复用 [`crate::design`] 纯函数。
//! 由工作台经 `navigate_to_view_in_place("ui/designer")` 原地进入；「返回工作区 / 首页」再原地切回。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::component::widget::mouse_area::MouseArea;
use huiyu_gui::core::event::Event;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_macros::view;

use crate::canvas::{DesignCanvas, Snap};
use crate::design::{self, DesignTreeNode, PaletteItem};

/// 从 MouseArea `@click`/`@mousemove` 的 `"x,y"` 局部坐标字符串解析出坐标（区域左上角为原点）。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.text();
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

// ===== 原型 page-design 工具条/对话框的纯逻辑件（可无头验证）=====

/// 画布缩放界与步进（对齐原型 `setZoom`：`Math.min(200, Math.max(50, zoom+d))`）。
const ZOOM_MIN: usize = 50;
const ZOOM_MAX: usize = 200;
const ZOOM_STEP: i32 = 10;

/// 开关按钮点亮/未点亮底色（与工作台输出页签同一套色板）。
const SWITCH_BG_ON: &str = "#223a55";
const SWITCH_BG_OFF: &str = "#1e1e1e";

/// 页面预设（原型 openPageSettings 的画布选选项）。
const PAGE_PRESETS: [&str; 4] = [
    "桌面 1280 × 800",
    "桌面 1920 × 1080",
    "平板 1024 × 768",
    "手机 390 × 844",
];

/// 信号候选：展示名 与 对应的 DSL 事件属性名（选中后真实写回画布节点）。
const SIGNAL_LABELS: [&str; 3] = [
    "activated(int index) → @click",
    "textChanged(String) → @change",
    "highlighted(int index) → @select",
];
const SIGNAL_ATTRS: [&str; 3] = ["@click", "@change", "@select"];

/// 接收者候选（说明性档位，随连接文本回报；真正确认的对象是本视图持有的画布节点）。
const RECEIVERS: [&str; 3] = ["SettingsPage（本视图）", "mainWindow（宿主窗口）", "DeviceModel（Rust 侧）"];

/// 槽候选：均为 DesignerView 的真实回调，连接后在「运行预览」下可真的触发。
const SLOTS: [&str; 3] = ["refresh_preview", "save_canvas", "clear_canvas"];

/// 对齐辅助线的命中阈值（文档单位 px，同原型帮助表「吸附阈值 6px」）：
/// 拖拽落位距某条兄弟边线/中线以内即贴线，超出则回退网格取整。
const GUIDE_TOL: f32 = 6.0;

/// 画布网格间距（文档单位 px）：底纹点阵与拖动吸附共用同一间距。
/// 原型工具条文案写「网格 8px」而其 `.canvas` 实画 `background-size: 24px`（二者本身就不一致），
/// 此处以**视觉规格 24px 为准**，文案与吸附都按 24px（所见即所吸，避免「看得到格、吸不上」）。
const GRID_PX: f32 = 24.0;

/// 开关按钮与菜单项的显示名（间距变了文案同步变，不留「8px」误述）。
const GRID_NAME: &str = "网格 24px";
/// 对齐辅助线开关名。
const GUIDE_NAME: &str = "对齐辅助线";

/// 「页面设置」草稿区说明（如实交代三项改动的真实作用域）。
const PS_HINT: &str = "草稿态：点「确定」才应用到画布，取消/关闭即丢弃。\n缩放只重写给入预览的片段 px，保存 .ui 仍是文档原尺寸；网格为画布 24px 底纹并联动拖拽吸附，辅助线按 6px 阈值贴合兄弟边线/中线。";

/// 「信号与槽」浮层说明。
const SF_HINT: &str = "「确定」把所选事件属性写回画布选中节点（走 B4，可撤销）并重建预览；\n候选按通用事件列出，写入组件不支持的事件时仅作为 DSL 文本保留，预览不响应。";

/// 缩放步进：按 `delta` 增减并夹在 50~200。
fn zoom_next(current: usize, delta: i32) -> usize {
    ((current as i32 + delta).clamp(ZOOM_MIN as i32, ZOOM_MAX as i32)) as usize
}

/// 缩放标签文本（`100%`）。
fn zoom_label(zoom: usize) -> String {
    format!("{zoom}%")
}

/// 工具条开关文案：点亮用 `●`、未点亮用空框（同原型 `◻/╫` 语义）。
fn toggle_text(on: bool, name: &str) -> String {
    format!("{} {}", if on { "●" } else { "◻" }, name)
}

/// 开关底色。
fn switch_bg(on: bool) -> &'static str {
    if on { SWITCH_BG_ON } else { SWITCH_BG_OFF }
}

/// 对话框内勾选项文案（页面设置的网格/辅助线）。
fn check_text(on: bool, name: &str) -> String {
    format!("[{}] {}", if on { "✓" } else { " " }, name)
}

/// 循环选项按钮文案：`当前项（i/n）`，提示可点击切换。
fn cycle_label(items: &[&str], index: usize) -> String {
    let n = items.len().max(1);
    let i = index % n;
    format!("{}（{}/{n}）", items[i], i + 1)
}

/// 循环下一项索引。
fn cycle_next(index: usize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (index + 1) % len
}

/// 组装**画布吸附配置**（B5 直操的「吸引」）：网格开 → 绝对落位取整到 [`GRID_PX`] 整数倍；
/// 辅助线开 → 先试图贴合兄弟件边线/中线（[`GUIDE_TOL`] 阈值内）。
/// 两者都关 = 逐像素自由拖动。`guides` 为除选中件外的顶层兄弟渲染矩形 `(x, y, w, h)`（文档单位）。
fn build_snap(grid_on: bool, guide_on: bool, guides: &[(f32, f32, f32, f32)]) -> Snap {
    let mut snap = Snap {
        grid: if grid_on { GRID_PX } else { 0.0 },
        tol: if guide_on { GUIDE_TOL } else { 0.0 },
        ..Snap::default()
    };
    if guide_on {
        for (x, y, w, h) in guides {
            // 位置候选：左/右/水平中线；上/下/垂直中线
            snap.pos_x.push(*x);
            snap.pos_x.push(x + w);
            snap.pos_x.push(x + w / 2.0);
            snap.pos_y.push(*y);
            snap.pos_y.push(y + h);
            snap.pos_y.push(y + h / 2.0);
            // 尺寸候选：兄弟件宽高（改尺寸时吸到同一尺寸）
            snap.size_w.push(*w);
            snap.size_h.push(*h);
        }
    }
    snap
}

/// 从 `activated(int index) → @click` 形式的候选名里取信号方法名（供 toast 回显，同原型文案）。
fn signal_signature(label: &str) -> &str {
    label.split('（').next().unwrap_or(label).split('(').next().unwrap_or(label).trim()
}

/// 设计模式视图模型（画布编辑）。
#[view("ui/designer.ui")]
pub struct DesignerView {
    /// 组件箱条目（`{{palette}}` 绑定到左 List.data）
    pub palette: Vec<PaletteItem>,
    /// 对象树行（`{{design_tree}}` 绑定到右 Tree.data；由 design_nodes 展平）
    pub design_tree: Vec<DesignTreeNode>,
    /// 选中节点属性清单文本（`{{prop_desc}}`）
    pub prop_desc: String,
    /// 属性面板初始/占位提示（`{{prop_hint}}`）
    pub prop_hint: String,
    /// 预览插槽占位提示（`{{designer_hint}}`，画布未注入预览时展示）
    pub designer_hint: String,
    /// 底部状态栏文本（`{{status}}`）
    pub status: String,
    /// 一次性初始化帧开关（`{{init_running}}`）：构建完成后注入预览即停帧。
    pub init_running: bool,
    /// 画布网格间距（`{{grid_step}}` 绑定到预览插槽 ScrollView 的 `grid-size`）：
    /// `GRID_PX`=显示、`0`=关闭。走**属性绑定**而非运行期 `set_grid` 直调，因为预览重建
    /// 会连插槽自身一起按 DSL 重建，任何「回调里下令、稍后补发」的做法都赶不上重建发生的时刻
    /// （实机现象：关闭网格后一添加/一拖动点阵又回来）；绑定则由框架在重建的同一次消息处理内重推。
    pub grid_step: f32,

    // ===== 内部状态（不直接绑定展示）=====
    /// 画布（M9·B1 以 A1 无损 CST 为单一权威源，叠 B4 undo/redo + B1 命中反查）。
    pub canvas: DesignCanvas,
    /// 当前选中节点路径（空=未选中；如 "0"/"0.2"）。
    pub selected_path: String,
    /// ===== 属性检查器「直接可编辑」表单：每个常见属性一行，选中节点时按 `attr_value` 回填，
    /// 编辑后 `@change`（失焦）/`@confirm`（回车）即时 `set_attr` 写回（走 B4 可撤销）。
    /// 文本类（text/placeholder）显示时去引号、写回时补引号；其余按 DSL 字面量原样往返。
    /// 每个都是 `String`：`#[view]` 宏要求绑定字段 `Display + FromStr + Clone`。
    pub pe_text: String,
    pub pe_placeholder: String,
    pub pe_width: String,
    pub pe_height: String,
    pub pe_x: String,
    pub pe_y: String,
    pub pe_color: String,
    pub pe_bg: String,
    pub pe_font_size: String,
    pub pe_font_weight: String,
    pub pe_border_radius: String,
    pub pe_border: String,
    pub pe_opacity: String,
    /// **B5 直接操纵**：拖拽起点（MouseArea 局部坐标）；按下时记录，拖拽全程以此为原点算**累计**位移
    /// （不逐帧推进——逐帧推进叠加绝对值吸附会让小步拖动永远攒不到半格，表现为拖不动）。
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    /// **B5 直接操纵**：按下时取一次的基准几何（文档单位，已除缩放倍率）——
    /// 优先取节点自身的 px 属性值，非数值（`match_parent`/缺省）时回退其渲染几何。
    /// 拆为四个 `f32` 而非元组：`#[view]` 宏会给每个字段生成绑定代码（需 `Display + FromStr`）。
    pub drag_base_x: f32,
    pub drag_base_y: f32,
    pub drag_base_w: f32,
    pub drag_base_h: f32,
    /// **B5 直接操纵**：是否处于「按下-拖拽-抬起」序列中（@mousedown 起、@mouseup 止）。
    pub drag_active: bool,
    /// **B5 直接操纵**：拖拽模式（按下时判定）——`"resize"`=拖右下角色改尺寸、`"move"`=拖主体重排
    /// （顺序布局下的「移动位置」=换兄弟次序）、`"free"`=FloatLayout 自由改位、`""`=空闲。
    /// 由 `on_canvas_press` 依据命中点是否靠近右下角色设定，`on_canvas_drag` 据此分支。
    pub drag_mode: String,
    /// **C3 实时预览运行模式**：`true`=运行态（取点覆盖层失效，预览控件可真实交互/试悬停点击态）；
    /// `false`=编辑态（覆盖层拦截鼠标，供 B1 取点选中与 B5 拖拽直操）。
    pub run_mode: bool,
    /// 运行预览按钮文案（`{{run_btn_text}}`，随模式切换，作为图标按钮的悬停气泡文本）。
    pub run_btn_text: String,
    /// 运行预览按钮图标路径（`{{run_icon}}`，随模式切 run.png↔stop.png）：图标化后按钮本体无文字，
    /// 运行/退出态靠图标区分（底色恒为绿 #17a673）。
    pub run_icon: String,

    // ===== 画布视图态：缩放 + 网格/辅助线开关（原型 page-design 工具条）=====
    /// 预览缩放百分比（50~200）：只重写给入 `preview_slot` 的片段 px，**不回写文档/CST**。
    pub zoom: usize,
    /// 缩放标签（`{{zoom_text}}`）
    pub zoom_text: String,
    /// 网格 24px 开关（视图态：点亮与页面设置联动）
    pub grid_on: bool,
    pub grid_text: String,
    pub grid_bg: String,
    /// 对齐辅助线开关（原型：拖动控件时生效）
    pub guide_on: bool,
    pub guide_text: String,
    pub guide_bg: String,
    /// 当前画布预设（`{{page_size_text}}`徽章文本 + 索引）
    pub page_size_text: String,
    pub page_preset: usize,

    // ===== 页面设置对话框草稿态（点「确定」才落到上面的视图态）=====
    pub ps_preset: usize,
    pub ps_preset_text: String,
    pub ps_zoom: usize,
    pub ps_zoom_text: String,
    pub ps_grid_on: bool,
    pub ps_grid_text: String,
    pub ps_guide_on: bool,
    pub ps_guide_text: String,
    pub ps_hint: String,

    // ===== 信号与槽浮层草稿态 =====
    pub sf_signal: usize,
    pub sf_signal_text: String,
    pub sf_receiver: usize,
    pub sf_receiver_text: String,
    pub sf_slot: usize,
    pub sf_slot_text: String,
    pub sf_target_text: String,
    pub sf_hint: String,
}

impl DesignerView {
    /// 画布 `.ui` 落盘路径：优先 crate 内目录，回退 `target/canvas.ui`。
    fn canvas_ui_path() -> std::path::PathBuf {
        let primary = std::path::Path::new("huiyu-gui-designer/assets/ui/canvas.ui");
        if primary.parent().map(|p| p.exists()).unwrap_or(false) {
            primary.to_path_buf()
        } else {
            std::path::Path::new("target/canvas.ui").to_path_buf()
        }
    }

    /// 重建设计器派生态：展平对象树 + 刷新选中节点属性描述 + 注入预览插槽片段。
    fn rebuild_design(&mut self) {
        self.design_tree = self.canvas.flatten();
        if self.selected_path.is_empty() {
            self.prop_desc = "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性。".to_string();
        } else if !self.canvas.node_exists(&self.selected_path) {
            self.selected_path = String::new();
            self.prop_desc = "（选中节点已失效，请重新选择）".to_string();
        } else {
            self.prop_desc = format!("{}\n—— {}", self.canvas.describe(&self.selected_path), self.layout_mode_hint(&self.selected_path));
        }
        // 同步「直接可编辑」表单：把选中节点的当前属性值回填到各输入框（未选中则清空）。
        self.sync_prop_editor();
        let fragment = self.canvas.preview_fragment_at(self.zoom);
        global_api::get_instance().update_region("preview_slot", &fragment);
        // 不必在此重发网格态：插槽重建后，框架会在处理该重建消息的同一轮里重推 `{{}}` 属性绑定
        // （含 `grid-size: {{grid_step}}`），开关态随新 widget 一起落地，无时序窗口。
    }

    /// 把网格开关写进视图态（`{{grid_step}}`），由框架的属性绑定下发到画布容器并触发重绘。
    ///
    /// 网格只能由 ScrollView 自绘：插槽底色不透明，在外面叠一层画布会被它整块盖住，
    /// 叠在上面则把点画到组件身上（且覆盖层会抢占取点）。点色沿用 DSL 声明值（绑定只推间距）。
    fn apply_canvas_grid(&mut self) {
        self.grid_step = if self.grid_on { GRID_PX } else { 0.0 };
    }

    /// **辅助线候选**：除 `skip`（当前选中路径）所在顶层子件外，其余顶层兄弟的渲染矩形
    /// `(x, y, w, h)`。几何取自**缩放后**的片段，故需除掉倍率才是文档单位。无布局时返回空表。
    fn sibling_guides(&self, vp: (f32, f32), skip: &str) -> Vec<(f32, f32, f32, f32)> {
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        let factor = self.zoom_factor();
        let skip_idx: Option<usize> = skip.split('.').next().and_then(|s| s.parse::<usize>().ok());
        match layouts.first() {
            Some(wrapper) => wrapper
                .children
                .iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != skip_idx)
                .map(|(_, c)| (c.x / factor, c.y / factor, c.width / factor, c.height / factor))
                .collect(),
            None => Vec::new(),
        }
    }

    /// 缩放倍率（`zoom/100`）；异常值（0）回退为 1.0，供拖拽增量反算。
    fn zoom_factor(&self) -> f32 {
        let f = self.zoom as f32 / 100.0;
        if f <= 0.0 {
            1.0
        } else {
            f
        }
    }

    /// **B1 取点内核**：把覆盖层（`MouseArea`）局部坐标平移进片段布局坐标系（加回竖直滚动偏移），
    /// 借画布真实 id 命中索引反查被点组件的 CST UI 路径。预览视口尺寸取 `canvas_pick` 覆盖层实际大小。
    ///
    /// 依赖 preview_slot 未滚动时 MouseArea 与片段根左上角对齐（实机可再校准）；取不到尺寸时回退默认值。
    fn pick_path_at(&self, lx: f32, ly: f32) -> Option<String> {
        let mut vp = (720.0f32, 480.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            vp = (ma.width.max(1.0), ma.height.max(1.0));
        });
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| {
            scroll_y = sv.scroll_offset;
        });
        let (layouts, map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        self.canvas.hit_select(&map, &layouts, lx, ly + scroll_y)
    }

    /// 预览视口实际尺寸（取 `canvas_pick` 覆盖层大小；取不到时回退默认值）。
    fn canvas_viewport(&self) -> (f32, f32) {
        let mut vp = (720.0f32, 480.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            vp = (ma.width.max(1.0), ma.height.max(1.0));
        });
        vp
    }

    /// **B5 直操基准**：在当前预览布局树中按 ui 路径定位节点，返回其渲染几何 `(x, y, width, height)`。
    /// `layouts[0]` 为包裹层，其子对应顶层 ui 段；路径失效则回退到最近可达节点。
    /// 几何取自**缩放后**的片段（与画布像素一致），故用作直操失败时的兜底基准时需除掉缩放倍率。
    fn node_bounds(&self, ui_path: &str, vp: (f32, f32)) -> (f32, f32, f32, f32) {
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        let mut cur = match layouts.first() {
            Some(l) => l,
            None => return (0.0, 0.0, 0.0, 0.0),
        };
        for seg in ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()) {
            match cur.children.get(seg) {
                Some(c) => cur = c,
                None => break,
            }
        }
        (cur.x, cur.y, cur.width, cur.height)
    }

    /// **B5 布局模式提示**：根据父容器类型与是否受布局管理生成直操语义文本。
    fn layout_mode_hint(&self, ui_path: &str) -> String {
        let parent = self.canvas.parent_tag(ui_path);
        if self.canvas.is_layout_managed(ui_path) {
            format!("受序布局管理(父:{}) · 拖主体=改序(移动)，拖右下角=改尺寸", parent)
        } else {
            format!("自由定位(父:{}) · 拖动=改位置，边缘拖=改尺寸", parent)
        }
    }

    /// 状态栏吸附模式后缀（随网格/辅助线开关）。
    fn snap_note(&self) -> &'static str {
        match (self.grid_on, self.guide_on) {
            (true, true) => " · 6px 贴线 + 24px 网格",
            (true, false) => " · 24px 网格吸附",
            (false, true) => " · 6px 贴线吸附",
            (false, false) => "",
        }
    }

    /// **顺序布局拖拽重排**：给定选中 `ui_path` 与光标局部坐标 `(cursor_x, cursor_y)`，按**主轴方向**
    /// （`vertical`=父为 VLayout；否则 HLayout）计算应落到的兄弟下标。返回 `(目标下标, 父 ui 路径, 当前下标)`，
    /// 其中目标下标是**移除自身后**列表里的插入下标（与 [`Editor::move_child`](crate::canvas) 的 `to` 语义一致）。
    /// 取不到布局几何返回 `None`。
    fn reorder_target(&self, ui_path: &str, cursor_x: f32, cursor_y: f32, vertical: bool) -> Option<(usize, String, usize)> {
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
        let vp = self.canvas_viewport();
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        let parent_ui = DesignCanvas::parent_ui_path(ui_path);
        let cur_idx = DesignCanvas::index_in_parent(ui_path);
        // 沿父路径下钻到父节点（layouts[0]=包裹层；parent_ui 为空即停留在包裹层）。
        let mut node = layouts.first()?;
        for seg in parent_ui.split('.').filter_map(|s| s.parse::<usize>().ok()) {
            node = node.children.get(seg)?;
        }
        // 光标主轴坐标（缩放后片段坐标系 = 屏幕坐标 + 竖直滚动偏移，与几何同源，不再除缩放倍率）。
        let cursor_main = if vertical { cursor_y + scroll_y } else { cursor_x };
        // 中心在光标之前的兄弟（排除自身）数量 = 移除自身后的插入下标。
        let mut target = 0usize;
        for (i, c) in node.children.iter().enumerate() {
            if i == cur_idx {
                continue;
            }
            let center = if vertical { c.y + c.height / 2.0 } else { c.x + c.width / 2.0 };
            if center < cursor_main {
                target += 1;
            }
        }
        Some((target, parent_ui, cur_idx))
    }

    /// 应用缩放：只重写给入 `preview_slot` 的片段 px 并重建预览，**不回写文档/CST**（同原型 `setZoom`）。
    fn apply_zoom(&mut self, zoom: usize) {
        if zoom == self.zoom {
            return;
        }
        self.zoom = zoom;
        self.zoom_text = zoom_label(zoom);
        self.rebuild_design();
    }

    /// 把当前视图态灌入「页面设置」草稿（打开对话框时调用；点「确定」才落地，取消即丢弃）。
    fn ps_sync_draft(&mut self) {
        self.ps_preset = self.page_preset;
        self.ps_preset_text = cycle_label(&PAGE_PRESETS, self.ps_preset);
        self.ps_zoom = self.zoom;
        self.ps_zoom_text = zoom_label(self.ps_zoom);
        self.ps_grid_on = self.grid_on;
        self.ps_grid_text = check_text(self.ps_grid_on, "显示网格 24px");
        self.ps_guide_on = self.guide_on;
        self.ps_guide_text = check_text(self.ps_guide_on, "显示对齐辅助线（6px 贴线）");
        self.ps_hint = PS_HINT.to_string();
    }

    /// 把当前选中节点与三档选项灌入「信号与槽」草稿。
    fn sf_sync_draft(&mut self) {
        self.sf_signal_text = cycle_label(&SIGNAL_LABELS, self.sf_signal);
        self.sf_receiver_text = cycle_label(&RECEIVERS, self.sf_receiver);
        self.sf_slot_text = cycle_label(&SLOTS, self.sf_slot);
        self.sf_target_text = if self.has_target() {
            format!("发送者：{}（路径 {}）", self.canvas.tag_at(&self.selected_path), self.selected_path)
        } else {
            "发送者：（未选中组件）\n请先在画布点选，或在右侧对象树选中一个组件。".to_string()
        };
        self.sf_hint = SF_HINT.to_string();
    }

    /// 是否存在有效的画布选中节点（信号连接的发送者前提）。
    fn has_target(&self) -> bool {
        !self.selected_path.is_empty() && self.canvas.node_exists(&self.selected_path)
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DesignerView {
    /// 视图创建：播种组件箱 + **空白画布**（不播种任何默认组件）+ 初始文案（预览注入延后到首帧 tick）。
    async fn on_create(&mut self) {
        debug!("[Designer] view created");
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        self.palette = design::PALETTE
            .iter()
            .map(|(label, tag)| PaletteItem::new(label, tag))
            .collect();
        self.prop_hint = "直接修改下方属性值，失焦或回车即自动写回（可撤销）。清空不生效（防误删）；尺寸带 px（如 120px），颜色 #rrggbb，文本无需加引号。".to_string();
        self.designer_hint = "画布预览加载中…".to_string();
        self.canvas = DesignCanvas::default();
        self.design_tree = self.canvas.flatten();
        self.prop_desc = "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性。".to_string();
        self.status = "设计模式：编辑画布，实时预览在中间区域。".to_string();
        self.run_mode = false;
        self.run_btn_text = "运行预览".to_string();
        self.run_icon = "assets/image/run.png".to_string();
        // 工具条视图态：默认 100% / 网格与辅助线均点亮（同原型 `gridOn=true`，拖动「吸引」默认可用）。
        self.zoom = 100;
        self.zoom_text = zoom_label(self.zoom);
        self.grid_on = true;
        self.grid_text = toggle_text(self.grid_on, GRID_NAME);
        self.grid_bg = switch_bg(self.grid_on).to_string();
        // 播种网格间距的视图态初值（首帧建树时 `apply_attr_bindings` 即按它下发）。
        self.grid_step = GRID_PX;
        self.guide_on = true;
        self.guide_text = toggle_text(self.guide_on, GUIDE_NAME);
        self.guide_bg = switch_bg(self.guide_on).to_string();
        self.page_preset = 0;
        self.page_size_text = PAGE_PRESETS[0].to_string();
        // 两个浮层的草稿字段先播种一遍，避免首次打开前绑定到空文本。
        self.ps_sync_draft();
        self.sf_sync_draft();
        self.init_running = true;
    }

    /// 首帧 tick：视图与 preview_slot 已构建，注入初始预览后停帧。
    ///
    /// 必须带 `#[callback]`：`@triggered` 由 DSL 里的名字经宏生成的分发表调用，
    /// 未标注的普通方法不入库（表现为运行期每帧 `Unhandled callback: on_init_tick`）。
    #[callback]
    async fn on_init_tick(&mut self) {
        if self.init_running {
            self.rebuild_design();
            self.init_running = false;
        }
    }

    /// 原地切回工作台（`ui/main`）。
    #[callback]
    async fn back_to_workbench(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }

    /// 原地返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 关闭当前窗口。
    #[callback]
    async fn on_menu_exit(&mut self) {
        let wid = huiyu_gui::core::app::app::Application::get_current_window_id().unwrap_or(0);
        huiyu_gui::core::app::app::Application::close_window(wid);
    }

    /// M15·C1 组件箱拖入画布：把被拖组件放进**落点光标所在的布局**（仅拖拽入口，点击不再加节点）。
    ///
    /// 载荷优先取 `item_data_any`——A3 行级协议下 List 会把被拖行的原结构体克隆交给总线
    /// （此处即 [`PaletteItem`]）；拿不到时回退用 `source_index` 索引 `self.palette`。
    /// 两者都不可得（如 OS 文件拖入落在此区）则静默忽略。
    ///
    /// 落位父由 [`Self::drop_container_at`] 按释放点空间反查：拖到某容器内部即进该容器、空白处进画布根；
    /// 插入前按目标布局类型自适应子件尺寸（见 [`design::template_text_in_layout`]），一次插入即贴合布局。
    #[callback]
    async fn on_palette_drop(&mut self, event: &Event) {
        let from_item = event
            .item_data_any
            .as_ref()
            .and_then(|any| any.downcast_ref::<PaletteItem>())
            .map(|p| p.tag.clone());
        let tag = match from_item {
            Some(tag) => tag,
            None => match event.source_index.and_then(|i| self.palette.get(i)) {
                Some(p) => p.tag.clone(),
                None => return,
            },
        };
        if tag.is_empty() {
            return;
        }
        let target = self.drop_container_at(event);
        let parent_tag = if target.is_empty() {
            self.canvas.wrapper_tag().unwrap_or_default()
        } else {
            self.canvas.tag_at(&target)
        };
        self.canvas.add_child_to(&target, &design::template_text_in_layout(&tag, &parent_tag));
        self.status = if target.is_empty() {
            format!("已拖入组件：{}", tag)
        } else {
            format!("已拖入 {} 内：{}", self.canvas.tag_at(&target), tag)
        };
        self.rebuild_design();
    }

    /// 解析 `@drop` 释放点（窗口坐标 `"x,y"`）→ 平移进 `canvas_pick` 覆盖层局部坐标 → `pick_path_at`
    /// 命中其下组件 → 沿父链向上取**最近的容器**作为落位父（拖进某布局内部即归它、空白处回退画布根空串）。
    fn drop_container_at(&self, event: &Event) -> String {
        let (wx, wy) = match parse_xy(event) {
            Some(p) => p,
            None => return String::new(),
        };
        let mut pos = (0.0f32, 0.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| pos = (ma.x, ma.y));
        let mut cur = self.pick_path_at(wx - pos.0, wy - pos.1);
        loop {
            match &cur {
                // 命中容器（画布根空串亦为容器）即落位父。
                Some(p) if self.canvas.is_container_at(p) => return p.clone(),
                // 命中叶子：升到父级继续找容器；父链到顶则落画布根。
                Some(p) => {
                    let parent = DesignCanvas::parent_ui_path(p);
                    if &parent == p {
                        return String::new();
                    }
                    cur = Some(parent);
                }
                // 未命中任何组件：落画布根。
                None => return String::new(),
            }
        }
    }

    /// 清空画布。
    #[callback]
    async fn clear_canvas(&mut self) {
        self.canvas = DesignCanvas::with_seed("");
        self.selected_path = String::new();
        self.status = "已清空画布".to_string();
        self.rebuild_design();
    }

    /// 手动刷新预览。
    #[callback]
    async fn refresh_preview(&mut self) {
        self.rebuild_design();
        self.status = "已刷新预览".to_string();
    }

    /// 撤销上一步编辑（B4 命令栈）。
    #[callback]
    async fn undo_edit(&mut self) {
        if self.canvas.undo() {
            self.selected_path = String::new();
            self.rebuild_design();
            self.status = "已撤销".to_string();
        } else {
            self.status = "没有可撤销的操作".to_string();
        }
    }

    /// 重做（B4 命令栈）。
    #[callback]
    async fn redo_edit(&mut self) {
        if self.canvas.redo() {
            self.selected_path = String::new();
            self.rebuild_design();
            self.status = "已重做".to_string();
        } else {
            self.status = "没有可重做的操作".to_string();
        }
    }

    /// 保存画布：序列化片段回写磁盘 canvas.ui。
    #[callback]
    async fn save_canvas(&mut self) {
        let fragment = self.canvas.save_text();
        let path = Self::canvas_ui_path();
        match std::fs::write(&path, fragment) {
            Ok(_) => {
                let s = path.to_string_lossy().to_string();
                self.status = format!("已保存到 {}", s);
            }
            Err(e) => {
                self.status = format!("保存失败：{}", e);
            }
        }
    }

    /// 对象树节点点击：选中后展示其属性清单。
    #[callback]
    async fn select_design_node(&mut self, key: Value, _item_value: value::ItemValue<DesignTreeNode>) {
        self.selected_path = key.as_str().unwrap_or("").to_string();
        self.rebuild_design();
        if !self.selected_path.is_empty() && self.canvas.node_exists(&self.selected_path) {
            self.status = format!(
                "已选中：{} · {}",
                self.canvas.tag_at(&self.selected_path),
                self.layout_mode_hint(&self.selected_path)
            );
        }
    }

    /// **B1 画布点击选中**：命中预览区某组件即选中，刷新属性面板/对象树并回报状态。
    /// 坐标取覆盖层 `MouseArea` `@click` 的局部 `"x,y"`（区域左上角为原点）。
    #[callback]
    async fn on_canvas_pick(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        match self.pick_path_at(lx, ly) {
            Some(path) => {
                let tag = self.canvas.tag_at(&path);
                let hint = self.layout_mode_hint(&path);
                self.selected_path = path.clone();
                self.rebuild_design();
                self.status = format!("已选中：{}（路径 {}） · {}", tag, path, hint);
            }
            None => {
                self.status = "点击处未命中可编辑组件".to_string();
            }
        }
    }

    /// **B1 悬停显示 tag+id**：随光标移动回报命中组件标签与路径（`MouseArea` `event-throttle` 限流）。
    #[callback]
    async fn on_canvas_hover(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        if let Some(path) = self.pick_path_at(lx, ly) {
            self.status = format!("悬停：{}（路径 {}）", self.canvas.tag_at(&path), path);
        }
    }

    /// **B5 直操起手**（`MouseArea` `@mousedown`）：按下即取点选中光标下组件，并记录拖拽起点。
    /// 选中后若布局模式变化则重建预览以刷新属性面板，状态栏回报布局语义。
    #[callback]
    async fn on_canvas_press(&mut self, event: &Event) {
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        self.drag_start_x = lx;
        self.drag_start_y = ly;
        self.drag_active = true;
        // 按下即选中命中组件（随后拖拽直接操作该组件；与 @click 选中互不冲突）。
        self.drag_mode = String::new();
        if let Some(picked) = self.pick_path_at(lx, ly) {
            // 若命中的是当前选中节点的**祖先**（容器内纯文本子件未登记进命中表、只能命中其容器），
            // 或退化命中根包裹层（picked 为空），都不让选中跳走——保持当前子件为拖拽目标，
            // 使「嵌套子件拖拽重排」可被触发。
            let prefix = format!("{picked}.");
            let keep = !self.selected_path.is_empty()
                && (picked.is_empty() || self.selected_path == picked || self.selected_path.starts_with(&prefix));
            let path = if keep { self.selected_path.clone() } else { picked };
            if path != self.selected_path {
                self.selected_path = path.clone();
                self.rebuild_design();
            }
            self.status = format!("已选中：{} · {}", self.canvas.tag_at(&path), self.layout_mode_hint(&path));
            // 判定拖拽模式：靠近右下角色把手=改尺寸；否则主体=重排（顺序布局）/自由改位（FloatLayout）。
            // 几何比较统一在片段坐标系：片段坐标 = 屏幕坐标 + 竖直滚动偏移（不再除缩放倍率）。
            let mut scroll_y = 0.0f32;
            global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
            let vp = self.canvas_viewport();
            let (nx, ny, nw, nh) = self.node_bounds(&path, vp);
            let corner = 20.0 * self.zoom_factor();
            let near_corner = lx >= nx + nw - corner && (ly + scroll_y) >= ny + nh - corner;
            self.drag_mode = if self.canvas.is_layout_managed(&path) {
                if near_corner { "resize".to_string() } else { "move".to_string() }
            } else {
                "free".to_string()
            };
        }
        // 取一次拖动基准（整段拖动期间不变）：吸附下必须拿「起点值 + 累计位移」才能累出位移，
        // 若拿「当前已写回值 + 逐帧增量」，每帧都会被吸回原格（实机验证：拖 37px 宽度一毫未动）。
        let (bx, by, bw, bh) = self.current_drag_base();
        self.drag_base_x = bx;
        self.drag_base_y = by;
        self.drag_base_w = bw;
        self.drag_base_h = bh;
    }

    /// 当前选中节点的拖动基准几何 `(x, y, width, height)`（文档单位）：
    /// 属性上有 px 字面量则用属性值，否则回退其渲染几何（除掉缩放倍率）。
    fn current_drag_base(&self) -> (f32, f32, f32, f32) {
        if self.selected_path.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let vp = self.canvas_viewport();
        let factor = self.zoom_factor();
        let (bx, by, bw, bh) = self.node_bounds(&self.selected_path, vp);
        (
            self.canvas.attr_px(&self.selected_path, "x").unwrap_or(bx / factor),
            self.canvas.attr_px(&self.selected_path, "y").unwrap_or(by / factor),
            self.canvas.attr_px(&self.selected_path, "width").unwrap_or(bw / factor),
            self.canvas.attr_px(&self.selected_path, "height").unwrap_or(bh / factor),
        )
    }

    /// **B5 拖拽直操**（`MouseArea` `@mousedrag`）：对当前选中组件按增量 `dx/dy` 实时操纵。
    /// - 受序布局子件：`dx→width`、`dy→height`（改尺寸；改序请转大纲拖放）；
    /// - 自由定位（FloatLayout 子件）：`dx→x`、`dy→y`（改位置）。
    /// 微小抖动（<2px）忽略；每次应用后把起点推进到当前点，实现连续增量。
    #[callback]
    async fn on_canvas_drag(&mut self, event: &Event) {
        if !self.drag_active || self.selected_path.is_empty() {
            return;
        }
        if !self.canvas.node_exists(&self.selected_path) {
            self.drag_active = false;
            return;
        }
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        // 注意：此处**不**推进 drag_start——增量始终自按下点累计，与固定基准相加后才吸附。
        let factor = self.zoom_factor();
        let dx = (lx - self.drag_start_x) / factor;
        let dy = (ly - self.drag_start_y) / factor;
        if dx.abs() < 2.0 && dy.abs() < 2.0 {
            return;
        }
        // 基准取自按下时的 `drag_base_*`（已除缩放倍率），位移按其累计后吸附归整。
        match self.drag_mode.as_str() {
            // 主体拖动（顺序布局）：按光标主轴位置在兄弟间重排——即「移动位置」。
            "move" => {
                let vertical = self.canvas.parent_tag(&self.selected_path) != "HLayout";
                if let Some((target, parent_ui, cur)) = self.reorder_target(&self.selected_path, lx, ly, vertical) {
                    if target != cur {
                        self.canvas.move_child_at(&parent_ui, cur, target);
                        self.selected_path = if parent_ui.is_empty() {
                            format!("{target}")
                        } else {
                            format!("{parent_ui}.{target}")
                        };
                        self.status = format!("已移动：第 {} 位 → 第 {} 位", cur + 1, target + 1);
                    } else {
                        self.status = "移动中…（未跨过兄弟）".to_string();
                    }
                }
            }
            // 右下角色把手：改尺寸（顺序布局下 x/y 由布局算法决定，设之无效）。
            "resize" => {
                let vp = self.canvas_viewport();
                let guides = if self.guide_on { self.sibling_guides(vp, &self.selected_path) } else { Vec::new() };
                self.canvas.set_snap(build_snap(self.grid_on, self.guide_on, &guides));
                let (bw, bh) = (self.drag_base_w, self.drag_base_h);
                let w = self.canvas.resize_from(&self.selected_path, "width", bw, dx).unwrap_or(0);
                let h = self.canvas.resize_from(&self.selected_path, "height", bh, dy).unwrap_or(0);
                self.status = format!("改尺寸：{} × {}px{}", w, h, self.snap_note());
            }
            // FloatLayout 自由定位：拖动改 x/y。
            "free" => {
                let vp = self.canvas_viewport();
                let guides = if self.guide_on { self.sibling_guides(vp, &self.selected_path) } else { Vec::new() };
                self.canvas.set_snap(build_snap(self.grid_on, self.guide_on, &guides));
                let (bx, by) = (self.drag_base_x, self.drag_base_y);
                let (x, y) = self.canvas.move_from(&self.selected_path, (bx, by), dx, dy).unwrap_or((0, 0));
                self.status = format!("改位置：({}, {})px{}", x, y, self.snap_note());
            }
            _ => {}
        }
        self.rebuild_design();
    }

    /// **B5 直操收尾**（`MouseArea` `@mouseup`）：退出拖拽态，状态栏定格当前几何。
    #[callback]
    async fn on_canvas_release(&mut self, _event: &Event) {
        if self.drag_active {
            self.drag_active = false;
            self.drag_mode = String::new();
            if !self.selected_path.is_empty() && self.canvas.node_exists(&self.selected_path) {
                let vp = self.canvas_viewport();
                let factor = self.zoom_factor();
                let (_nx, _ny, nw, nh) = self.node_bounds(&self.selected_path, vp);
                self.status = format!(
                    "操纵完成：{} {}×{}px · {}",
                    self.canvas.tag_at(&self.selected_path),
                    (nw / factor) as u32,
                    (nh / factor) as u32,
                    self.layout_mode_hint(&self.selected_path)
                );
            }
        }
    }

    /// 读取选中节点某属性的当前值，供表单输入框回显。文本类去外层引号展示；其余按原字面量。
    fn pe_val(&self, key: &str, string_prop: bool) -> String {
        if self.selected_path.is_empty() {
            return String::new();
        }
        let raw = self.canvas.attr_value(&self.selected_path, key).unwrap_or_default();
        let t = raw.trim();
        if string_prop {
            t.trim_matches('"').to_string()
        } else {
            t.to_string()
        }
    }

    /// 把选中节点的常见属性回填到表单各字段（未选中则全置空）。由 `rebuild_design` 统一调用。
    fn sync_prop_editor(&mut self) {
        self.pe_text = self.pe_val("text", true);
        self.pe_placeholder = self.pe_val("placeholder", true);
        self.pe_width = self.pe_val("width", false);
        self.pe_height = self.pe_val("height", false);
        self.pe_x = self.pe_val("x", false);
        self.pe_y = self.pe_val("y", false);
        self.pe_color = self.pe_val("color", false);
        self.pe_bg = self.pe_val("background-color", false);
        self.pe_font_size = self.pe_val("font-size", false);
        self.pe_font_weight = self.pe_val("font-weight", false);
        self.pe_border_radius = self.pe_val("border-radius", false);
        self.pe_border = self.pe_val("border", false);
        self.pe_opacity = self.pe_val("opacity", false);
    }

    /// 把某输入框编辑后的文本写回选中节点的 `key` 属性：
    /// - **空值一律视为「不改动」并跳过**：数值类留空本就非法；文本类留空则多因在输入框里
    ///   按删除键清空、随后失焦（`@change`）误把组件文本抹掉——统一跳过可避免这种误删。
    /// - 文本类：去内部引号后包一层 `".."`（保证 DSL 合法）；
    /// - 与当前值相同则跳过（`@change`+`@confirm` 双触发不会重复入撤销栈）。
    fn commit_prop(&mut self, key: &str, raw: &str, string_prop: bool) {
        if self.selected_path.is_empty() || !self.canvas.node_exists(&self.selected_path) {
            return;
        }
        if raw.trim().is_empty() {
            return;
        }
        let value = if string_prop {
            format!("\"{}\"", raw.replace('"', ""))
        } else {
            raw.trim().to_string()
        };
        if self.canvas.attr_value(&self.selected_path, key).as_deref().map(str::trim) == Some(value.as_str()) {
            return;
        }
        if self.canvas.set_attr(&self.selected_path, key, &value) {
            self.rebuild_design();
            self.status = format!("已设置 {} = {}", key, value);
        }
    }

    // ===== 属性检查器：每个常见属性一个 `@change`/`@confirm` 回调（失焦或回车即写回）=====
    #[callback]
    async fn pe_text_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("text", &v, true);
    }
    #[callback]
    async fn pe_placeholder_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("placeholder", &v, true);
    }
    #[callback]
    async fn pe_width_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("width", &v, false);
    }
    #[callback]
    async fn pe_height_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("height", &v, false);
    }
    #[callback]
    async fn pe_x_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("x", &v, false);
    }
    #[callback]
    async fn pe_y_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("y", &v, false);
    }
    #[callback]
    async fn pe_color_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("color", &v, false);
    }
    #[callback]
    async fn pe_bg_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("background-color", &v, false);
    }
    #[callback]
    async fn pe_font_size_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("font-size", &v, false);
    }
    #[callback]
    async fn pe_font_weight_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("font-weight", &v, false);
    }
    #[callback]
    async fn pe_border_radius_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("border-radius", &v, false);
    }
    #[callback]
    async fn pe_border_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("border", &v, false);
    }
    #[callback]
    async fn pe_opacity_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("opacity", &v, false);
    }

    /// 删除选中节点（从其父列表移除），重建预览/对象树。
    #[callback]
    async fn delete_selected(&mut self) {
        if self.selected_path.is_empty() {
            self.status = "先在右侧对象树选中一个节点".to_string();
            return;
        }
        let removed = self.canvas.remove_node(&self.selected_path);
        if removed {
            self.status = "已删除选中节点".to_string();
            self.selected_path = String::new();
            self.rebuild_design();
        } else {
            self.status = "删除失败：目标索引越界".to_string();
        }
    }

    /// **B2 拖拽重排**：对象树 Tree 行拖放后同步画布 AST 顺序。
    ///
    /// 事件 `source_index` = 被拖行的顶层索引（for 平铺 design_tree 即 root index）；
    /// `item_index` = 插入目标行索引。校验包裹层为容器后调 `canvas.move_child(from, to)`，
    /// 然后重建派生态（展平对象树 + 刷新预览）。非容器拒绝并提示。
    #[callback]
    async fn on_tree_reorder(&mut self, event: &Event) {
        let Some(from) = event.source_index else { return };
        let to = event.item_index.unwrap_or(from);
        if from == to {
            return;
        }
        // B2 容器规则校验：包裹层必须为容器才允许重排
        if !self.canvas.is_wrapper_container() {
            self.status = "重排失败：包裹层非容器，不允许拖拽重排".to_string();
            return;
        }
        if self.canvas.move_child(from, to) {
            self.status = format!("已重排：位置 {} → {}", from, to);
            self.rebuild_design();
        } else {
            self.status = format!("重排失败：索引越界({},{})", from, to);
        }
    }

    /// **C3 实时预览运行模式**（工具条按钮）：切换编辑态⇄运行态。
    /// 运行态下把取点覆盖层 `canvas_pick` 的 `enabled` 置 false（其 `try_press`/`try_hover` 对
    /// 禁用态返回 None），使鼠标事件不再被覆盖层抢占而落入 `preview_slot` 内的真实控件——
    /// 即可实时试穿悬停/按下/点击等交互态（同进程、已注入预览的重解重绘）。再点退出回编辑态。
    #[callback]
    async fn toggle_run_mode(&mut self) {
        self.run_mode = !self.run_mode;
        let intercept = !self.run_mode; // 编辑态才让覆盖层拦截鼠标
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            ma.enabled = intercept;
        });
        if self.run_mode {
            self.drag_active = false;
            self.run_btn_text = "退出预览".to_string();
            self.run_icon = "assets/image/stop.png".to_string();
            self.status = "运行预览：控件可交互（悬停/按下/点击态试穿）。再点退出。".to_string();
        } else {
            self.run_btn_text = "运行预览".to_string();
            self.run_icon = "assets/image/run.png".to_string();
            self.status = "编辑模式：画布取点/拖拽直操已恢复。".to_string();
        }
    }

    // ===== 原型工具条：画布缩放（50% ~ 200%，步进 10%）=====

    /// `＋` 放大：越过上界即原地不动并回报（同原型 `setZoom` 的夹界）。
    #[callback]
    async fn zoom_in(&mut self) {
        let next = zoom_next(self.zoom, ZOOM_STEP);
        if next == self.zoom {
            self.status = format!("已达最大缩放 {}，画布不再放大", zoom_label(ZOOM_MAX));
            return;
        }
        self.apply_zoom(next);
        self.status = format!("画布缩放：{}（仅预览，落盘尺寸不变）", self.zoom_text);
    }

    /// `−` 缩小。
    #[callback]
    async fn zoom_out(&mut self) {
        let next = zoom_next(self.zoom, -ZOOM_STEP);
        if next == self.zoom {
            self.status = format!("已达最小缩放 {}，画布不再缩小", zoom_label(ZOOM_MIN));
            return;
        }
        self.apply_zoom(next);
        self.status = format!("画布缩放：{}（仅预览，落盘尺寸不变）", self.zoom_text);
    }

    /// 重置缩放为 100%（菜单项；对应原型 `↺ 重置`）。
    #[callback]
    async fn zoom_reset(&mut self) {
        self.apply_zoom(100);
        self.status = "画布缩放已重置为 100%".to_string();
        global_api::notification("画布缩放", "缩放已重置为 100%", MessageType::Success, 1800);
    }

    // ===== 原型工具条：网格 / 对齐辅助线 =====

    /// 网格开关：真的把 `preview_slot` 的 24px 点阵底纹点亮/关闭，并联动拖拽吸附与「页面设置」草稿。
    #[callback]
    async fn toggle_grid(&mut self) {
        self.grid_on = !self.grid_on;
        self.grid_text = toggle_text(self.grid_on, GRID_NAME);
        self.grid_bg = switch_bg(self.grid_on).to_string();
        self.apply_canvas_grid();
        let state = if self.grid_on { "已开启" } else { "已关闭" };
        let snap = if self.grid_on { "，拖动/改尺寸吸到 24px 网格" } else { "，拖动不再按网格吸附" };
        self.status = format!("{GRID_NAME} {state}{snap}");
        global_api::notification(
            "画布网格",
            &format!("{GRID_NAME} {state}{snap}"),
            if self.grid_on { MessageType::Success } else { MessageType::Info },
            1800,
        );
    }

    /// 对齐辅助线开关：开启后拖动/改尺寸先按 6px 阈值贴合兄弟件边线与中线，否则回到纯网格吸附。
    ///
    /// 如实回报：本项只实现**吸附行为**，未在画布上画出十字参考线（那需要一个能跟随拖动实时重画的
    /// 覆盖层，会抢占 `canvas_pick` 取点）；状态栏会回报实际吸附到的值。
    #[callback]
    async fn toggle_guide(&mut self) {
        self.guide_on = !self.guide_on;
        self.guide_text = toggle_text(self.guide_on, GUIDE_NAME);
        self.guide_bg = switch_bg(self.guide_on).to_string();
        let (state, act) = if self.guide_on {
            ("已开启", "拖动/改尺寸先按 6px 阈值贴兄弟边线与中线")
        } else {
            ("已关闭", if self.grid_on { "仍按 24px 网格吸附" } else { "拖动逐像素自由" })
        };
        self.status = format!("{GUIDE_NAME} {state}（{act}）");
        global_api::notification(
            "对齐辅助线",
            &format!("{GUIDE_NAME}{state}，{act}"),
            if self.guide_on { MessageType::Success } else { MessageType::Info },
            2000,
        );
    }

    // ===== 页面设置（原型 openPageSettings：草稿态 Dialog，确定才落地）=====

    /// 打开「页面设置」：先把当前视图态灌入草稿，再弹模态框（本视图唯一 Dialog）。
    #[callback]
    async fn open_page_settings(&mut self) {
        self.ps_sync_draft();
        global_api::show_dialog_by_ui_name("ui/designer");
        self.status = "页面设置：已按当前画布状态载入草稿。".to_string();
    }

    /// 草稿：循环切换画布预设。
    #[callback]
    async fn ps_cycle_preset(&mut self) {
        self.ps_preset = cycle_next(self.ps_preset, PAGE_PRESETS.len());
        self.ps_preset_text = cycle_label(&PAGE_PRESETS, self.ps_preset);
    }

    /// 草稿：放大缩放。
    #[callback]
    async fn ps_zoom_in(&mut self) {
        let next = zoom_next(self.ps_zoom, ZOOM_STEP);
        if next == self.ps_zoom {
            self.ps_hint = format!("草稿缩放已达上限 {}（点「确定」才会应用到画布）", zoom_label(ZOOM_MAX));
            return;
        }
        self.ps_zoom = next;
        self.ps_zoom_text = zoom_label(next);
    }

    /// 草稿：缩小缩放。
    #[callback]
    async fn ps_zoom_out(&mut self) {
        let next = zoom_next(self.ps_zoom, -ZOOM_STEP);
        if next == self.ps_zoom {
            self.ps_hint = format!("草稿缩放已达下限 {}（点「确定」才会应用到画布）", zoom_label(ZOOM_MIN));
            return;
        }
        self.ps_zoom = next;
        self.ps_zoom_text = zoom_label(next);
    }

    /// 草稿：切换网格勾选。
    #[callback]
    async fn ps_toggle_grid(&mut self) {
        self.ps_grid_on = !self.ps_grid_on;
        self.ps_grid_text = check_text(self.ps_grid_on, "显示网格 24px");
    }

    /// 草稿：切换辅助线勾选。
    #[callback]
    async fn ps_toggle_guide(&mut self) {
        self.ps_guide_on = !self.ps_guide_on;
        self.ps_guide_text = check_text(self.ps_guide_on, "显示对齐辅助线（6px 贴线）");
    }

    /// 确定：草稿落地为视图态（缩放变化时重建预览），Dialog 自身已收起。
    #[callback]
    async fn page_settings_ok(&mut self) {
        self.page_preset = self.ps_preset;
        self.page_size_text = PAGE_PRESETS[self.page_preset % PAGE_PRESETS.len()].to_string();
        self.grid_on = self.ps_grid_on;
        self.grid_text = toggle_text(self.grid_on, GRID_NAME);
        self.grid_bg = switch_bg(self.grid_on).to_string();
        self.guide_on = self.ps_guide_on;
        self.guide_text = toggle_text(self.guide_on, GUIDE_NAME);
        self.guide_bg = switch_bg(self.guide_on).to_string();
        // 网格开关直接落地下发（下面的 apply_zoom 只在缩放真变时才重建预览）。
        self.apply_canvas_grid();
        self.apply_zoom(self.ps_zoom);
        self.status = format!(
            "页面设置已应用：{} · {} · 网格{} · 辅助线{}",
            self.page_size_text,
            self.zoom_text,
            if self.grid_on { "开" } else { "关" },
            if self.guide_on { "开" } else { "关" }
        );
        global_api::notification("页面设置", "页面设置已保存", MessageType::Success, 2000);
    }

    /// 取消/关闭：丢弃草稿，视图态保持原状。
    #[callback]
    async fn page_settings_no(&mut self) {
        self.status = "已取消页面设置，画布保持原状（草稿已丢弃）".to_string();
        global_api::notification("页面设置", "已取消，未改动画布", MessageType::Info, 1600);
    }

    // ===== 信号与槽（原型 openSignalsDialog：FloatLayout 浮层，按 name 显隐）=====

    /// 打开「信号与槽」：刷新草稿（含当前选中节点作为发送者）后显式浮层。
    #[callback]
    async fn open_signals(&mut self) {
        self.sf_sync_draft();
        global_api::show_float_layout_by_name("fl_signals");
        if self.has_target() {
            self.status = format!("待连接：{} → 选定槽（点选项按钮循环切换）", self.selected_path);
        } else {
            self.status = "信号与槽：未选中发送者，先在画布点选一个组件。".to_string();
            global_api::notification("信号与槽", "未选中组件：先在画布点选一个组件再确定连接", MessageType::Warning, 2400);
        }
    }

    /// 草稿：循环切换信号（决定写回的事件属性）。
    #[callback]
    async fn sf_cycle_signal(&mut self) {
        self.sf_signal = cycle_next(self.sf_signal, SIGNAL_LABELS.len());
        self.sf_signal_text = cycle_label(&SIGNAL_LABELS, self.sf_signal);
    }

    /// 草稿：循环切换接收者。
    #[callback]
    async fn sf_cycle_receiver(&mut self) {
        self.sf_receiver = cycle_next(self.sf_receiver, RECEIVERS.len());
        self.sf_receiver_text = cycle_label(&RECEIVERS, self.sf_receiver);
    }

    /// 草稿：循环切换槽（本视图真实回调名）。
    #[callback]
    async fn sf_cycle_slot(&mut self) {
        self.sf_slot = cycle_next(self.sf_slot, SLOTS.len());
        self.sf_slot_text = cycle_label(&SLOTS, self.sf_slot);
    }

    /// 确定连接：把 `@事件 → "槽名"` 真实写回画布选中节点（走 B4 可撤销）并重建预览。
    #[callback]
    async fn signals_ok(&mut self) {
        if !self.has_target() {
            self.status = "信号连接未创建：未选中发送者组件".to_string();
            global_api::notification("信号与槽", "先在画布选中一个组件再建立信号连接", MessageType::Warning, 2400);
            return;
        }
        let attr = SIGNAL_ATTRS[self.sf_signal % SIGNAL_ATTRS.len()];
        let slot = SLOTS[self.sf_slot % SLOTS.len()];
        let sig = signal_signature(SIGNAL_LABELS[self.sf_signal % SIGNAL_LABELS.len()]).to_string();
        let tag = self.canvas.tag_at(&self.selected_path);
        let receiver = RECEIVERS[self.sf_receiver % RECEIVERS.len()].to_string();
        if !self.canvas.set_attr(&self.selected_path, attr, &format!("\"{slot}\"")) {
            self.status = "信号连接失败：选中节点已失效".to_string();
            global_api::notification("信号与槽", "写入失败：选中节点已失效", MessageType::Error, 2200);
            return;
        }
        self.rebuild_design();
        global_api::hide_float_layout_by_name("fl_signals");
        self.status = format!("已连接 {tag}.{attr} → {slot}()（接收者：{}，可撤销）", receiver);
        global_api::notification(
            "信号与槽",
            &format!("信号连接已创建：{sig} → {slot}()"),
            MessageType::Success,
            2400,
        );
    }

    /// 取消：仅收起浮层，不改画布。
    #[callback]
    async fn signals_no(&mut self) {
        global_api::hide_float_layout_by_name("fl_signals");
        self.status = "已取消信号连接编辑（画布未改动）".to_string();
        global_api::notification("信号与槽", "已取消，画布未改动", MessageType::Info, 1600);
    }
}

// ==================== 无头单测（工具条/对话框纯逻辑） ====================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::snap_to_grid;

    #[test]
    fn zoom_clamped_to_prototype_bounds() {
        // 步进 10，上界 200 / 下界 50 越界夹住不动（同原型 setZoom）。
        assert_eq!(zoom_next(100, ZOOM_STEP), 110);
        assert_eq!(zoom_next(100, -ZOOM_STEP), 90);
        assert_eq!(zoom_next(190, ZOOM_STEP), 200);
        assert_eq!(zoom_next(200, ZOOM_STEP), 200);
        assert_eq!(zoom_next(60, -ZOOM_STEP), 50);
        assert_eq!(zoom_next(50, -ZOOM_STEP), 50);
        assert_eq!(zoom_next(20, ZOOM_STEP), 50);
        assert_eq!(zoom_label(zoom_next(200, ZOOM_STEP)), "200%");
    }

    #[test]
    fn toggle_and_switch_label_formatting() {
        assert_eq!(toggle_text(true, GRID_NAME), "● 网格 24px");
        assert_eq!(toggle_text(false, GUIDE_NAME), "◻ 对齐辅助线");
        assert_eq!(switch_bg(true), SWITCH_BG_ON);
        assert_eq!(switch_bg(false), SWITCH_BG_OFF);
        assert_eq!(check_text(true, "显示网格 24px"), "[✓] 显示网格 24px");
        assert_eq!(check_text(false, "显示网格 24px"), "[ ] 显示网格 24px");
    }

    /// 吸附配置组装：两个开关各自的语义与缺省（两者都关 = 逐像素自由）。
    #[test]
    fn build_snap_reflects_two_toggles() {
        let guides = [(100.0f32, 50.0, 240.0, 40.0)];
        // 都开：网格 24 + 阈值 6 + 候选线齐备（左边 100 / 右边 340 / 中线 220；宽 240 / 高 40）
        let both = build_snap(true, true, &guides);
        assert_eq!(both.grid, GRID_PX);
        assert_eq!(both.tol, GUIDE_TOL);
        assert!(both.pos_x.contains(&100.0) && both.pos_x.contains(&340.0) && both.pos_x.contains(&220.0));
        assert!(both.pos_y.contains(&50.0) && both.pos_y.contains(&90.0) && both.pos_y.contains(&70.0));
        assert!(both.size_w.contains(&240.0) && both.size_h.contains(&40.0));
        // 只开网格：不收集任何候选线（否则无主题的旧配置会默默改变拖动手感）
        let grid_only = build_snap(true, false, &guides);
        assert_eq!(grid_only.grid, GRID_PX);
        assert_eq!(grid_only.tol, 0.0);
        assert!(grid_only.pos_x.is_empty() && grid_only.size_w.is_empty());
        // 都关：全零 = 不吸附
        let off = build_snap(false, false, &guides);
        assert_eq!((off.grid, off.tol), (0.0, 0.0));
        assert!(off.pos_x.is_empty() && off.pos_y.is_empty() && off.size_w.is_empty() && off.size_h.is_empty());
    }

    #[test]
    fn cycle_wraps_and_numbers_from_one() {
        assert_eq!(cycle_next(0, 3), 1);
        assert_eq!(cycle_next(2, 3), 0);
        assert_eq!(cycle_next(5, 0), 0);
        assert_eq!(cycle_label(&PAGE_PRESETS, 0), "桌面 1280 × 800（1/4）");
        assert_eq!(cycle_label(&PAGE_PRESETS, 4), "桌面 1280 × 800（1/4）");
        assert_eq!(cycle_label(&SLOTS, 2), "clear_canvas（3/3）");
    }

    #[test]
    fn signal_signature_keeps_method_name() {
        // 只取方法名（原型 toast 文案形如 `activated → onXxx()`）
        assert_eq!(signal_signature(SIGNAL_LABELS[0]), "activated");
        assert_eq!(signal_signature(SIGNAL_LABELS[1]), "textChanged");
        assert_eq!(signal_signature(SIGNAL_LABELS[2]), "highlighted");
        // 写回 DSL 的事件属性与候选序一一对应
        assert_eq!(SIGNAL_ATTRS[0], "@click");
        assert_eq!(SIGNAL_ATTRS.len(), SIGNAL_LABELS.len());
    }

    #[test]
    fn snap_grid_step_matches_canvas_dots() {
        // 吸附步长必须等于画布点阵间距（.ui 里声明的 `grid-size`），否则「看得见格、吸不上」。
        assert_eq!(GRID_PX, 24.0);
        // 辅助线阈值小于半格，保证两条候选线不会越过网格抢走中心位
        assert!(GUIDE_TOL > 0.0 && GUIDE_TOL * 2.0 < GRID_PX);
        // 绝对落位吸附内核（canvas::snap_to_grid）就近取格，正负对称、关闭时原值放行
        assert_eq!(snap_to_grid(37.0, GRID_PX), 48.0);
        assert_eq!(snap_to_grid(30.0, GRID_PX), 24.0);
        assert_eq!(snap_to_grid(44.0, GRID_PX), 48.0);
        assert_eq!(snap_to_grid(37.0, 0.0), 37.0);
    }
}
