//! 设计模式视图（`ui/designer`，crate 内 `assets/ui/designer.ui`）——对齐原型屏②。
//!
//! 承载可视化画布编辑：左控件库点击追加节点、中画布实时预览（`update_region("preview_slot")` 运行期局部重建）、
//! 右对象树选中 + 属性编辑。画布状态（`design_nodes`）为视图内部态，逻辑复用 [`crate::design`] 纯函数。
//! 由工作台经 `navigate_to_view_in_place("ui/designer")` 原地进入；「返回工作区 / 首页」再原地切回。

use tracing::debug;
use huiyu_gui::core::app::nav_context;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::component::widget::mouse_area::MouseArea;
use huiyu_gui::core::component::widget::widget_trait::OverlayEntry;
use huiyu_gui::core::event::Event;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_graphics::render::Render;
use huiyu_gui::huiyu_gui_macros::view;

use crate::canvas::{align_rects, distribute_rects, insertion_index, marquee_select, norm_rect, unify_size_rects, ui_path_to_node, AlignKind, Axis, drag_rect, DesignCanvas, MarqueeGroup, Snap};
use crate::design::{self, DesignTreeNode, PaletteItem};
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;

/// 工作台双击 `.ui` → 设计模式时携带文档绝对路径的导航上下文键。
/// 工作台经 `navigate_to_view_in_place_with("ui/designer", DESIGN_DOC_KEY, path)` 写入，
/// 本视图 `on_create` 消费式取出并据此加载画布；缺省回退共享 DocStore 的活动文档。
pub(crate) const DESIGN_DOC_KEY: &str = "__designer_doc_path";

/// 从 MouseArea `@click`/`@mousemove` 的 `"x,y"` 局部坐标字符串解析出坐标（区域左上角为原点）。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.text();
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

// ===== P1-4 拖拽帧单节点增量更新（纯逻辑件，可无头验证）=====

/// 文档 px 按 [`crate::canvas::scale_fragment_px`] 同一取整口径换算为缩放后预览 px
/// （`round`，非零值至少 1px）。
fn preview_px(raw: f32, zoom: usize) -> f32 {
    if zoom == 0 || zoom == 100 {
        return raw.round();
    }
    let factor = zoom as f64 / 100.0;
    let scaled = ((raw as f64) * factor).round().max(if raw > 0.0 { 1.0 } else { 0.0 });
    scaled as f32
}

/// 解析 `"x|y|w|h"` 基准几何（预览 px）；空串/格式错返回 `None`。
fn parse_rect_str(s: &str) -> Option<(f32, f32, f32, f32)> {
    let mut it = s.split('|');
    let x = it.next()?.parse().ok()?;
    let y = it.next()?.parse().ok()?;
    let w = it.next()?.parse().ok()?;
    let h = it.next()?.parse().ok()?;
    Some((x, y, w, h))
}

/// P1-4：计算单帧拖拽的增量 patch 属性清单 `(属性名, 预览 px 目标绝对值)`。
///
/// 以**按下时的预览 widget 绝对几何** `origin` 为基准，叠加「新文档值 - 基准文档值」的缩放增量，
/// 从而避开布局流偏移/缩放倍率等差异（与整篇重建后 locate 的结果一致）。
/// - `"free"`：只改 `x`/`y`（FloatLayout 自由定位）；
/// - `"handle"`：改 `width`/`height`，自由定位件连带 `x`/`y`；
/// - `"resize"`：只改 `width`/`height`（顺序布局子件不写死 x/y）。
fn drag_patch_attrs(
    mode: &str,
    free: bool,
    origin: (f32, f32, f32, f32),
    base_doc: (f32, f32, f32, f32),
    new_doc: (f32, f32, f32, f32),
    zoom: usize,
) -> Vec<(&'static str, f32)> {
    let (ox, oy, ow, oh) = origin;
    let (bx, by, bw, bh) = base_doc;
    let (nx, ny, nw, nh) = new_doc;
    let pos_x = || ("x", ox + preview_px(nx, zoom) - preview_px(bx, zoom));
    let pos_y = || ("y", oy + preview_px(ny, zoom) - preview_px(by, zoom));
    let size_w = || ("width", ow + preview_px(nw, zoom) - preview_px(bw, zoom));
    let size_h = || ("height", oh + preview_px(nh, zoom) - preview_px(bh, zoom));
    match mode {
        "free" => vec![pos_x(), pos_y()],
        "handle" => {
            let mut v = vec![size_w(), size_h()];
            if free {
                v.push(pos_x());
                v.push(pos_y());
            }
            v
        }
        "resize" => vec![size_w(), size_h()],
        _ => Vec::new(),
    }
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

/// ** 「在布局中包裹」的容器模板**：`{child}` 处填入被包节点的原文。
/// 样式沿用组件箱的布局容器口径（浅色实线行底 + 蓝色细边，在深灰画布上一眼能看出多了一层），
/// 高度 `wrap_content` 随子件撑开；包裹后属性面板/对象树都能直接看到这层新容器。
const WRAP_TEMPLATE: &str = "VLayout { width: match_parent height: wrap_content space: 8px padding: 12px background-color: #eef1f6 border: 1px solid #b8c2d0 border-radius: 8px\n    {child}\n}";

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

// =====  历史按钮与键盘循环选中的纯逻辑件（可无头验证，进门禁）=====

/// 撤销/重做按钮底色：有历史=正常深灰（与其余工具条按钮同色，看上去可点），无历史=压暗。
const HISTORY_BG_READY: &str = "#1e1e1e";
const HISTORY_BG_IDLE: &str = "#141416";

/// 历史按钮底色（图标按钮无文字，可用态只能靠底色 + 气泡表达）。
fn history_bg(available: bool) -> &'static str {
    if available {
        HISTORY_BG_READY
    } else {
        HISTORY_BG_IDLE
    }
}

/// 历史按钮气泡文案：可用时给出快捷键，空栈时如实说「暂无」（不留 `撤销` 这种看不出状态的文案）。
fn history_text(available: bool, verb: &str, combo: &str) -> String {
    if available {
        format!("{verb}（{combo}）")
    } else {
        format!("暂无可{verb}的操作")
    }
}

/// ** 键盘循环选中**：在 `rows`（深度优先展平的路径 id）里取 `current` 的下一个/上一个，
/// 首尾成环；未选中（或选中项已失效）时 `Tab` 从首项起、`Shift+Tab` 从末项起。空表返回 `None`。
fn cycle_select(rows: &[String], current: &str, forward: bool) -> Option<String> {
    let n = rows.len();
    if n == 0 {
        return None;
    }
    let next = match rows.iter().position(|r| r == current) {
        Some(i) if forward => (i + 1) % n,
        Some(i) => (i + n - 1) % n,
        None if forward => 0,
        None => n - 1,
    };
    Some(rows[next].clone())
}

/// 深度优先展平对象树的路径 id（含嵌套子件），得到与 Tab 循环一致的线性序。
/// 包裹层占位节点（`id` 为空）不入序，避免循环时停在一个不可编辑的壳上。
fn collect_tree_ids(rows: &[DesignTreeNode]) -> Vec<String> {
    fn walk(node: &DesignTreeNode, out: &mut Vec<String>) {
        if !node.id.is_empty() {
            out.push(node.id.clone());
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    for row in rows {
        walk(row, &mut out);
    }
    out
}

/// ** 控件库过滤**：按关键字（去首尾空白、大小写不敏感）匹配「显示名 **或** 英文标签」，
/// 命中项**保持源表顺序**不重排（拖拽入画走行索引，重排会让 `on_palette_drop` 的
/// `source_index` 回退路径跳位）；空关键字 = 全表。
///
/// ****：源表不再是只读的内置静态 `design::PALETTE`，而是 [`design::palette_items`]
/// =内置表 + catalog 第二来源（应用侧注册的自定义组件），拖入即生成其使用处节点。
fn palette_matching(query: &str) -> Vec<PaletteItem> {
    design::palette_filtered(query)
}

// =====  选中装饰层（选中框 + 8 向把手）的纯逻辑件（可无头验证，进门禁）=====

/// 把手命中半径（**屏幕像素**，不随缩放放大）：把手方块本身按固定像素画在窗口上，命中窗
/// 也必须是固定像素——否则 50% 缩放下把手小到点不中、200% 下又容易误命中相邻边。
const HANDLE_HIT_PX: f32 = 9.0;

/// 把手方块边长（屏幕像素）：1px 深色描边 + 白芯，在深浅两种画布底色上都看得见。
const HANDLE_DRAW_SIZE: f32 = 7.0;

/// 把手拖拽的宽高下限（文档单位 px）：过冲时夹住这个尺寸，不允许把组件拖到消失。
const HANDLE_MIN_PX: f32 = 8.0;

/// 装饰层的 Overlay 源 id：设计器视图自身不是框架 widget，取一个不可能与真实 `Component.id`
/// 相撞的定值。
///
/// ⚠ 必须避开框架保留的 Overlay id：`DRAG_GHOST_OVERLAY_ID = u64::MAX`、
/// `DROP_INDICATOR_OVERLAY_ID = u64::MAX - 1`、`GUIDE_LINES_OVERLAY_ID = u64::MAX - 2`。
/// 早前取 `u64::MAX` 与拖拽幽灵层撞号：拖组件松手时框架 `clear_drag_overlay` 注销
/// `u64::MAX`，连带把选中框装饰层一起抹掉，表现为「选中组件看不到框选框」。
const DECO_SOURCE_ID: u64 = u64::MAX - 1024;

/// 选中框与把手芯的强调色（#4a94ff，与品牌标题同色）/ 把手描边深色（贴画布深灰底）。
const DECO_ACCENT: (u8, u8, u8, u8) = (74, 148, 255, 255);
const DECO_OUTLINE: (u8, u8, u8, u8) = (18, 22, 28, 255);
const DECO_FILL: (u8, u8, u8, u8) = (255, 255, 255, 255);

/// 8 个把手：`(把手, 在矩形内的相对位置)`，**角点排在相邻边中点之前**——小尺寸组件的角把手
/// 与边把手命中窗会重叠，按表序取首个命中即「角优先」（拖角比拖边更符合直觉，也不会让人想在
/// 一个小角上专门拉出一条纯边）。命中与绘制都走这张表，不再各写一份方位常量。
const HANDLES: [(Handle, f32, f32); 8] = [
    (Handle::Nw, 0.0, 0.0),
    (Handle::Ne, 1.0, 0.0),
    (Handle::Sw, 0.0, 1.0),
    (Handle::Se, 1.0, 1.0),
    (Handle::N, 0.5, 0.0),
    (Handle::S, 0.5, 1.0),
    (Handle::W, 0.0, 0.5),
    (Handle::E, 1.0, 0.5),
];

/// 画布把手（8 向）：`Nw`=左上角、`N`=上边中点，余同罗盘方位。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handle {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
}

/// 选中框单个拖拽把手：`(把手类型, x, y)`。
pub type HandleEntry = (Handle, f32, f32);
/// 选中框装饰条目：`(矩形, 把手列表)`。
pub type DecorationEntry = ((f32, f32, f32, f32), Vec<HandleEntry>);
/// 拖放意图：`(源 ui 路径, 目标下标, 目标插入偏移, 目标矩形, 是否移动)`。
pub type DropPlan = (String, usize, Option<(f32, f32)>, (f32, f32, f32, f32), bool);
impl Handle {
    /// 该把手涉及的边 `(left, top, right, bottom)`——拖它时哪几条边跟着走（交给 [`drag_rect`]）。
    fn edges(self) -> (bool, bool, bool, bool) {
        match self {
            Handle::Nw => (true, true, false, false),
            Handle::N => (false, true, false, false),
            Handle::Ne => (false, true, true, false),
            Handle::E => (false, false, true, false),
            Handle::Se => (false, false, true, true),
            Handle::S => (false, false, false, true),
            Handle::Sw => (true, false, false, true),
            Handle::W => (true, false, false, false),
        }
    }

    /// 状态栏显示名。
    fn label(self) -> &'static str {
        match self {
            Handle::Nw => "左上角",
            Handle::N => "上边",
            Handle::Ne => "右上角",
            Handle::E => "右边",
            Handle::Se => "右下角",
            Handle::S => "下边",
            Handle::Sw => "左下角",
            Handle::W => "左边",
        }
    }
}

/// **把手命中**：光标 `(cx, cy)`（与 `rect` 同一坐标系）落在哪个把手的方形命中窗内；未命中 `None`。
/// 按 [`HANDLES`] 表序返回首个命中 → 角把手优先。
fn handle_at(rect: (f32, f32, f32, f32), cx: f32, cy: f32, radius: f32) -> Option<Handle> {
    HANDLES
        .iter()
        .find(|(_, fx, fy)| (cx - (rect.0 + rect.2 * fx)).abs() <= radius && (cy - (rect.1 + rect.3 * fy)).abs() <= radius)
        .map(|(h, _, _)| *h)
}

/// 把手 → `drag_handle` 字段存的表下标（`#[view]` 宏不允许枚举作字段，故用下标往返，见该字段注）。
fn handle_index(handle: Handle) -> i32 {
    HANDLES.iter().position(|(h, _, _)| *h == handle).map(|i| i as i32).unwrap_or(-1)
}

/// `drag_handle` 下标 → 把手；越界或 `-1`（空闲）→ `None`。
fn handle_by_index(index: i32) -> Option<Handle> {
    HANDLES.get(usize::try_from(index).ok()?).map(|(h, _, _)| *h)
}

/// **装饰层几何**：把「缩放后片段坐标系」里的节点矩形换算成**窗口坐标**并裁到画布视口，
/// 产出选中框矩形 + 仍落在视口内的把手中心列表。
///
/// 换算口径与 [`DesignerView::pick_path_at`] 严格一致：片段点 `(fx, fy)` → 窗口点
/// `(origin.0 + fx, origin.1 + fy - scroll_y)`（`canvas_pick` 与片段左上角在未滚动时对齐，
/// 竖直滚动把内容往上推）。框裁到视口：滚出画布的那部分不该画到工具条上；把手只保留中心仍在
/// 视口内的（越界的拖了也看不见，故不画也不命中）。整体滚出视口/零面积 → `None`（注销装饰层）。
fn decoration_geometry(
    node: (f32, f32, f32, f32),
    origin: (f32, f32),
    scroll_y: f32,
    viewport: (f32, f32),
) -> Option<DecorationEntry> {
    if node.2 <= 0.0 || node.3 <= 0.0 {
        return None;
    }
    let (wx, wy, vw, vh) = (origin.0 + node.0, origin.1 + node.1 - scroll_y, node.2, node.3);
    let (vx0, vy0) = origin;
    let (vx1, vy1) = (origin.0 + viewport.0, origin.1 + viewport.1);
    let (left, top) = (wx.max(vx0), wy.max(vy0));
    let (right, bottom) = ((wx + vw).min(vx1), (wy + vh).min(vy1));
    if right - left < 1.0 || bottom - top < 1.0 {
        return None;
    }
    let handles: Vec<(Handle, f32, f32)> = HANDLES
        .iter()
        .map(|(h, fx, fy)| (*h, wx + vw * fx, wy + vh * fy))
        .filter(|(_, cx, cy)| *cx >= vx0 && *cx <= vx1 && *cy >= vy0 && *cy <= vy1)
        .collect();
    Some(((left, top, right - left, bottom - top), handles))
}

/// 在 Overlay 上画一个实心矩形（本能力的唯一绘制原语；宽高至少 1px，否则 1px 边框会被夹成 0）。
fn fill_rect(render: &mut dyn Render, color: (u8, u8, u8, u8), x: f32, y: f32, w: f32, h: f32) {
    use huiyu_gui::huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui::huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui::huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui::huiyu_gui_ui::style::color::Color;
    use huiyu_gui::huiyu_gui_ui::style::color_style::ColorStyle;

    let fill = FillAttr::new().color_style(ColorStyle::Color(Color::rgba(color.0, color.1, color.2, color.3)));
    let rect = Rectangle::new(x as i32, y as i32, w.max(1.0) as i32, h.max(1.0) as i32);
    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, DrawAttr::new().fill_attr(fill))));
}

/// 绘制选中装饰：每个选中节点画一个 4 边 1px 强调色框，只有**列表首项**（主选）带把手。
///
/// 只画不拦：本函数由**装饰型 Overlay**（零面积 bounds）调用，不参与任何命中判定，
/// 选中框盖住的那部分区域依旧能正常点到下面的组件、拖组件（见 core `is_decorative_overlay_bounds`）。
fn draw_selection_decoration(render: &mut dyn Render, entries: &[DecorationEntry]) {
    for (frame, handles) in entries {
        let (x, y, w, h) = *frame;
        fill_rect(render, DECO_ACCENT, x, y, w, 1.0);
        fill_rect(render, DECO_ACCENT, x, y + h - 1.0, w, 1.0);
        fill_rect(render, DECO_ACCENT, x, y, 1.0, h);
        fill_rect(render, DECO_ACCENT, x + w - 1.0, y, 1.0, h);
        let s = HANDLE_DRAW_SIZE;
        for (_, cx, cy) in handles {
            fill_rect(render, DECO_OUTLINE, cx - s / 2.0 - 1.0, cy - s / 2.0 - 1.0, s + 2.0, s + 2.0);
            fill_rect(render, DECO_FILL, cx - s / 2.0, cy - s / 2.0, s, s);
        }
    }
}

// =====  框选（marquee）与多选的纯逻辑件（可无头验证，进门禁）=====

/// 属性面板的「多选不一致」占位符：同名字段在各选中件上取值不一致时显示它（而非某一件的真值，
/// 那会让人误以为这就是全部选中件当前的值）。写回侧 [`DesignerView::commit_prop`] 认得它并跳过，
/// 免得「一失焦就把 (多选) 写进三个组件的 width」。
const MULTI_MARK: &str = "(多选)";

/// 橡皮筋 Overlay 的源 id：与 S1 装饰层同处专用保留区并错开一位（见 [`DECO_SOURCE_ID`] 注，
/// 同样避开框架 `DROP_INDICATOR_OVERLAY_ID = u64::MAX - 1`）。
const MARQUEE_SOURCE_ID: u64 = u64::MAX - 1025;

/// 橡皮筋填充色（与选中框同强调色、alpha 38%，边框四线另用不透明色）。
const MARQUEE_FILL: (u8, u8, u8, u8) = (74, 148, 255, 96);

/// 区分「一次框选」与「原地点击」的最小位移（屏幕像素）：低于它不当框选算，而是按
/// 「点了画布空白」处理（取消选中，即 S1 验收项里的「点空白取消」）。
const MARQUEE_MIN_PX: f32 = 3.0;

/// 去掉点分路径末段得到父路径（`"1.2"→"1"`、`"0"→""`=画布根）；与
/// [`DesignCanvas::parent_ui_path`] 同口径，差别只在返回切片、不额外分配字符串。
fn parent_prefix(ui_path: &str) -> &str {
    match ui_path.rfind('.') {
        Some(i) => &ui_path[..i],
        None => "",
    }
}

/// 两个节点是否处于**同一个父**之下（多选组的准入条件：跨父则重排语义没有确定的兄弟列表）。
fn same_parent(a: &str, b: &str) -> bool {
    parent_prefix(a) == parent_prefix(b)
}

/// 在布局树中按 UI 路径下钻到节点（`layouts[0]` 为包裹层；空路径即包裹层本身）。
/// 路径某段越界/缺失返回 `None`。
fn layout_node<'a>(layouts: &'a [LayoutResult], ui_path: &str) -> Option<&'a LayoutResult> {
    let mut cur = layouts.first()?;
    for seg in ui_path.split('.').filter_map(|s| s.parse::<usize>().ok()) {
        cur = cur.children.get(seg)?;
    }
    Some(cur)
}

/// 把「父路径 + 命中的子下标」展开成 UI 路径列表（父为空串即画布根，下标直接成路径）。
fn marquee_paths(parent: &str, hits: &[usize]) -> Vec<String> {
    hits.iter().map(|i| if parent.is_empty() { format!("{i}") } else { format!("{parent}.{i}") }).collect()
}

/// **多选回显收敛**：各选中件在同一属性上的回显文本全一致 → 用该值；不一致 → 用占位标记
/// （空集合 → 空串）。单选时它就等于那一件的值，故面板只需走这一条路径。
fn multi_display(values: &[String], placeholder: &str) -> String {
    match values.first() {
        None => String::new(),
        Some(first) if values.iter().all(|v| v == first) => first.clone(),
        Some(_) => placeholder.to_string(),
    }
}

/// 绘制橡皮筋：半透明填充 + 四边强调色实线（同 Qt/资源管理器的观感）。
fn draw_marquee(render: &mut dyn Render, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    fill_rect(render, MARQUEE_FILL, x, y, w, h);
    fill_rect(render, DECO_ACCENT, x, y, w, 1.0);
    fill_rect(render, DECO_ACCENT, x, y + h - 1.0, w, 1.0);
    fill_rect(render, DECO_ACCENT, x, y, 1.0, h);
    fill_rect(render, DECO_ACCENT, x + w - 1.0, y, 1.0, h);
}

// =====  对齐/分布的动作文案（纯函数，与状态栏一一对应）=====

/// 对齐方向的用户可见名（状态栏/菜单同一口径，不致于「按了不知道干了什么」）。
fn align_label(kind: AlignKind) -> &'static str {
    match kind {
        AlignKind::Left => "左对齐",
        AlignKind::HCenter => "水平居中",
        AlignKind::Right => "右对齐",
        AlignKind::Top => "顶对齐",
        AlignKind::VCenter => "垂直居中",
        AlignKind::Bottom => "底对齐",
    }
}

/// 分布轴的用户可见名。
fn axis_label(axis: Axis) -> &'static str {
    match axis {
        Axis::Horizontal => "横向",
        Axis::Vertical => "纵向",
    }
}

/// 设计模式视图模型（画布编辑）。
#[view("ui/designer.ui")]
pub struct DesignerView {
    /// 组件箱条目（`{{palette}}` 绑定到左 List.data）
    pub palette: Vec<PaletteItem>,
    /// **** 控件库搜索关键字（当前过滤词，空=全表）；只存词不存备份表，
    /// 过滤结果永远由 [`palette_matching`] 从 `design::PALETTE` 现取，不会与源表不同步。
    pub palette_query: String,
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
    /// 当前设计画布对应的 `.ui` 绝对路径（空=未关联磁盘文件的临时画布）。
    /// 由 `DESIGN_DOC_KEY` 或 DocStore 活动文档在 `on_create` 时确定；
    /// `save_canvas` 与重建后的预览都以此为准，保证所见即所编、所存即原文件。
    pub doc_path: String,
    /// 画布（以 A1 无损 CST 为单一权威源，叠 B4 undo/redo + B1 命中反查）。
    pub canvas: DesignCanvas,
    /// 当前选中节点路径（空=未选中；如 "0"/"0.2"）。
    pub selected_path: String,
    /// ** 节点剪贴板**：存被复制节点的**DSL 原文**（含其整棵子树），粘贴时重新解析插入。
    /// 存原文而非类型化结构：与 B4 的 RemoveNode 快照同一机制，无损且不依赖组件属性表。
    /// 仅本期视图内有效（不跨应用）；跨视图/跨进程剪贴板属更深优化，已登记 roadmap。
    pub clipboard: String,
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
    /// **布局属性**（进布局/容器调排布时直接可改）：子件权重与容器内边距、外边距、子件间距。
    pub pe_weight: String,
    pub pe_padding: String,
    pub pe_margin: String,
    pub pe_space: String,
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
    /// ** 把手下标**：`on_canvas_press` 命中的把手在 [`HANDLES`] 表里的下标，`-1`=没拖把手
    /// （`on_canvas_drag` 的 `"handle"` 分支据此取回把手朝向）。存 `i32` 而非 `Option<Handle>`：
    /// `#[view]` 宏会给每个字段生成 `Some(value.to_string())` 形式的绑定代码，`Option<枚举>` 编译不过
    /// （同 `drag_mode` 用字符串而不用枚举的原因）。
    pub drag_handle: i32,
    /// ** 多选整体拖动基准**：`FloatLayout` 同父多选拖动时记录各件的 `路径|x|y` 行（文档单位），
    /// 由 `on_canvas_press` 填写、`on_canvas_drag` 的 `"group_free"` 分支按同一位移整组平移。
    /// 存文本而非结构化 Map：`#[view]` 宏要求字段 `Display + FromStr + Clone`。
    pub drag_group: String,
    /// **P1-4 增量更新态**：本次拖拽是否走了单节点 patch 帧路径（松手时需补一次整篇重建同步预览树）。
    pub drag_patch_on: bool,
    /// **P1-4 增量更新基准**：按下时预览 widget 的绝对几何 `"x|y|w|h"`（预览 px）；
    /// 空串 = 未取得基准（拖拽帧回退整篇重建）。
    pub drag_origin_rect: String,
    /// ** 多选组**：除主选 `selected_path` 外的其余**同父兄弟**路径（主选不在此列）。
    /// 只由框选建立；任何单选操作都会把它带散，而 [`DesignerView::selection_set`] 又会滤掉
    /// 与主选异父/已失效的残留，故不必在每个选中入口各清一遍（入口仍顺手清的只是少数几个）。
    pub selected_extra: Vec<String>,
    /// ** 橡皮筋**：按下点与当前点（`canvas_pick` 覆盖层局部坐标）+ 是否正在框选。
    /// 拆为四个 `f32` 而非元组：`#[view]` 宏会给每个字段生成绑定代码（需 `Display + FromStr`）。
    pub marquee_x0: f32,
    pub marquee_y0: f32,
    pub marquee_x1: f32,
    pub marquee_y1: f32,
    pub marquee_active: bool,
    /// ** 对齐工具条开关**：选中集 ≥2 件才置 `true`（同 `{{undo_bg}}` 的「按态同步」口径，
    /// 由 [`DesignerView::rebuild_design`] 统一维护）。绑定到各对齐按钮的 `enabled`：置灰态由
    /// 框架 Button 的 `is_disabled` 分支自绘（禁用底色 + 灰字），点了也不派发回调。
    pub align_enabled: bool,
    /// **C3 实时预览运行模式**：`true`=运行态（取点覆盖层失效，预览控件可真实交互/试悬停点击态）；
    /// `false`=编辑态（覆盖层拦截鼠标，供 B1 取点选中与 B5 拖拽直操）。
    pub run_mode: bool,
    /// 取点覆盖层 `canvas_pick` 的启用态（`enabled: {{pick_enabled}}`）：编辑态 true、运行态 false。
    /// 必须走视图绑定而非一次性直接改 widget 字段——切模式写 `{{status}}` 等绑定会触发视图重建，
    /// 直接改动在新实例上被 DSL 默认值（true）盖回，运行态点击画布仍会选中组件。
    pub pick_enabled: bool,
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
    /// **** 撤销按钮气泡文案（`{{undo_text}}`）与底色（`{{undo_bg}}`）：
    /// 图标按钮无文字，可用态由「底色点亮/压暗 + 气泡给出快捷键或暂无提示」两者共同表达，
    /// 由 [`DesignerView::sync_history_buttons`] 在每次重建画布派生态时按 B4 栈状态同步。
    pub undo_text: String,
    pub undo_bg: String,
    /// **** 重做按钮气泡文案（`{{redo_text}}`）与底色（`{{redo_bg}}`），同上。
    pub redo_text: String,
    pub redo_bg: String,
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
    /// 画布 `.ui` 落盘路径：双击/关联了真实 `.ui` 时直接回写该文件（与 DocStore 单一权威源一致）；
    /// 未关联磁盘文件时回退 crate 内目录，再回退 `target/canvas.ui`。
    fn canvas_ui_path(&self) -> std::path::PathBuf {
        let doc = self.doc_path.trim();
        if !doc.is_empty() && doc.to_ascii_lowercase().ends_with(".ui") {
            return std::path::PathBuf::from(doc);
        }
        let primary = std::path::Path::new("huiyu-gui-designer/assets/ui/canvas.ui");
        if primary.parent().map(|p| p.exists()).unwrap_or(false) {
            primary.to_path_buf()
        } else {
            std::path::Path::new("target/canvas.ui").to_path_buf()
        }
    }

    /// 解析本次进入设计模式要加载的 `.ui` 路径：导航上下文优先，其次共享 DocStore 活动文档。
    /// 只接受 `.ui` 文件且必须真实存在，避免把 Rust 源码或失效路径灌进画布 CST。
    fn resolve_doc_path() -> String {
        let candidate = nav_context::take(DESIGN_DOC_KEY)
            .or_else(|| crate::docstore::active_path().map(|p| p.to_string_lossy().to_string()))
            .unwrap_or_default();
        let candidate = candidate.trim().to_string();
        if !candidate.to_ascii_lowercase().ends_with(".ui") {
            return String::new();
        }
        if std::path::Path::new(&candidate).is_file() {
            candidate
        } else {
            String::new()
        }
    }

    /// 重建设计器派生态：展平对象树 + 刷新选中节点属性描述 + 注入预览插槽片段。
    fn rebuild_design(&mut self) {
        // 整篇重建后预览 widget 树已与文档同步，不再有待补的增量 patch 态（P1-4）。
        self.drag_patch_on = false;
        self.design_tree = self.canvas.flatten();
        // ****：选中态一律按 `selection_set()` 的**件数**分三档（它已滤掉异父/失效残留）。
        let picked = self.selection_set();
        // ****：对齐/分布/同尺寸仅对 ≥2 件有意义，不够两件就把工具条那排按钮置灰。
        self.align_enabled = picked.len() >= 2;
        if picked.is_empty() {
            let was_selected = !self.selected_path.is_empty();
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.prop_desc = if was_selected {
                "（选中节点已失效，请重新选择）".to_string()
            } else {
                "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性；空白处拖拽可框选。".to_string()
            };
        } else if picked.len() > 1 {
            let parent = self.canvas.parent_tag(&picked[0]);
            self.prop_desc = format!(
                "已多选 {} 件同父兄弟（父容器：{}）。\n属性值不一致的字段显示「{MULTI_MARK}」；在任一输入框填新值即一步批量写回这 {} 件（整批一步撤销）；FloatLayout 下按住任一成员拖主体可整组平移。",
                picked.len(),
                if parent.is_empty() { "画布根" } else { &parent },
                picked.len()
            );
        } else {
            self.prop_desc = format!("{}\n—— {}", self.canvas.describe(&self.selected_path), self.layout_mode_hint(&self.selected_path));
        }
        // 同步「直接可编辑」表单：把选中节点的当前属性值回填到各输入框（未选中则清空）。
        self.sync_prop_editor();
        // 撤销/重做按钮态随 B4 栈同步：所有改动命令栈的入口都以本函数收尾，故无需各回调各写一遍。
        self.sync_history_buttons();
        let fragment = self.canvas.preview_fragment_at(self.zoom);
        global_api::get_instance().update_region("preview_slot", &fragment);
        // 选中框 + 8 向把手随选中态/几何一起刷新（画布刚重建完，旧装饰层像素已随区域重绘消失）。
        self.sync_selection_decoration();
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

    /// **辅助线候选**：除 `skip`（当前选中路径）外，**与它同父的兄弟**的渲染矩形
    /// `(x, y, w, h)`（文档单位）。几何取自**缩放后**的片段，故需除掉倍率。
    ///
    /// **同父**而非仅顶层：`skip` 在嵌套容器里时下钻到父节点取其直接子件（顶层件的父即包裹层）；
    /// 自由定位（FloatLayout）子件的属性 `x/y` 相对父容器，故候选矩形同样减去父容器渲染位置换算到
    /// 同一坐标系，否则父子件坐标错位会吸到无关位置。无布局/父链断裂返回空表。
    fn sibling_guides(&self, vp: (f32, f32), skip: &str) -> Vec<(f32, f32, f32, f32)> {
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        let factor = self.zoom_factor();
        let parent_ui = DesignCanvas::parent_ui_path(skip);
        let mut node = match layouts.first() {
            Some(l) => l,
            None => return Vec::new(),
        };
        for seg in parent_ui.split('.').filter_map(|s| s.parse::<usize>().ok()) {
            node = match node.children.get(seg) {
                Some(c) => c,
                None => return Vec::new(),
            };
        }
        let skip_idx = DesignCanvas::index_in_parent(skip);
        let free = !self.canvas.is_layout_managed(skip);
        let (ox, oy) = if free { (node.x / factor, node.y / factor) } else { (0.0, 0.0) };
        node.children
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != skip_idx)
            .map(|(_, c)| (c.x / factor - ox, c.y / factor - oy, c.width / factor, c.height / factor))
            .collect()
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

    /// **P2-8 辅助线显示**：拖拽落定后把**命中的辅助线**画到 Overlay 层（松手由
    /// [`Self::on_canvas_release`] 清除）。`guides` 与 [`Self::sibling_guides`] 同源（文档单位），
    /// `snapped` 为本次落定的文档坐标 `(x, y)`：x 命中候选线画竖线、y 命中画横线，未命中即清空。
    /// 文档坐标 → 窗口坐标的换算与 `sibling_guides` 的减父偏移互逆：顺序布局子件
    /// `origin + g*factor`，自由定位子件再加回父容器渲染位置（与吸附同一坐标系）。
    fn sync_guide_lines(&self, guides: &[(f32, f32, f32, f32)], snapped: (f32, f32), vp: (f32, f32)) {
        if !self.guide_on || guides.is_empty() {
            global_api::clear_guide_lines();
            return;
        }
        // 候选线：x 取左/右/水平中线，y 取上/下/垂直中线（与 build_snap 同源）。
        let mut xs: Vec<f32> = Vec::new();
        let mut ys: Vec<f32> = Vec::new();
        for (x, y, w, h) in guides {
            xs.extend_from_slice(&[*x, x + w, x + w / 2.0]);
            ys.extend_from_slice(&[*y, y + h, y + h / 2.0]);
        }
        let tol = GUIDE_TOL;
        let nearest = |cands: &[f32], v: f32| -> Option<f32> {
            cands
                .iter()
                .copied()
                .filter(|g| (g - v).abs() <= tol)
                .min_by(|a, b| {
                    (a - v)
                        .abs()
                        .partial_cmp(&(b - v).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        };
        let hit_x = nearest(&xs, snapped.0);
        let hit_y = nearest(&ys, snapped.1);
        if hit_x.is_none() && hit_y.is_none() {
            global_api::clear_guide_lines();
            return;
        }
        let mut origin = (0.0f32, 0.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| origin = (ma.x, ma.y));
        let factor = self.zoom_factor();
        // 自由定位子件：属性坐标系原点在父容器渲染左上角（顺序布局则与画布局一致，偏移 0）。
        let (px, py) = if !self.canvas.is_layout_managed(&self.selected_path) {
            let parent_ui = DesignCanvas::parent_ui_path(&self.selected_path);
            let (bx, by, _, _) = self.node_bounds(&parent_ui, vp);
            (bx, by)
        } else {
            (0.0, 0.0)
        };
        let mut lines: Vec<(global_api::GuideAxis, f32)> = Vec::new();
        if let Some(g) = hit_x {
            lines.push((global_api::GuideAxis::Vertical, origin.0 + px + g * factor));
        }
        if let Some(g) = hit_y {
            lines.push((global_api::GuideAxis::Horizontal, origin.1 + py + g * factor));
        }
        global_api::set_guide_lines(
            &lines,
            Some((origin.0, origin.1, vp.0, vp.1)),
            global_api::GuideLineStyle::default(),
        );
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

    /// ** 有效选中集**：主选在前、其余同父兄弟在后。两道过滤（与主选**同父** + **仍存在**）
    /// 让「单选把多选组带散」不必在每个选中入口各清一遍：框选建立的组必然同父，主选一旦换到
    /// 别处，残留项就异父而自动出局。主选失效则整集为空（=未选中）。
    fn selection_set(&self) -> Vec<String> {
        if self.selected_path.is_empty() || !self.canvas.node_exists(&self.selected_path) {
            return Vec::new();
        }
        let mut out = vec![self.selected_path.clone()];
        out.extend(
            self.selected_extra
                .iter()
                .filter(|p| **p != self.selected_path && same_parent(p, &self.selected_path) && self.canvas.node_exists(p))
                .cloned(),
        );
        out
    }

    /// ** 装饰层条目**（视图侧装配）：取 `canvas_pick` 覆盖层的窗口位姿 + 预览插槽滚动偏移，
    /// 把选中集里每个节点的**缩放后**渲染矩形交 [`decoration_geometry`] 换算成窗口坐标。
    /// 每个选中件画一个框，**只有主选**（首位）带 8 向把手——把手拖的是单件几何；多选组整体平移
    /// 走「按住任一成员拖主体」（仅 FloatLayout 同父组，见 [`DesignerView::on_canvas_press`] 的 `group_free`）。
    /// 运行预览态（C3）/未选中/整体滚出 → 空表。
    fn selection_decoration(&self) -> Vec<DecorationEntry> {
        if self.run_mode {
            return Vec::new();
        }
        let picked = self.selection_set();
        if picked.is_empty() {
            return Vec::new();
        }
        let mut origin = (0.0f32, 0.0f32);
        let mut viewport = (720.0f32, 480.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            origin = (ma.x, ma.y);
            viewport = (ma.width.max(1.0), ma.height.max(1.0));
        });
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
        picked
            .iter()
            .enumerate()
            .filter_map(|(i, path)| {
                let (frame, handles) = decoration_geometry(self.node_bounds(path, viewport), origin, scroll_y, viewport)?;
                // 非主选：只画框、不画把手（也不参与把手命中）
                Some((frame, if i == 0 { handles } else { Vec::new() }))
            })
            .collect()
    }

    /// 把一条 Overlay 注册/注销进当前视图的 widget 登记表并请求一次重绘
    /// （S1 装饰层与 S2 橡皮筋共用）。`entry=None` 即注销该 `source_id`。
    /// registry 取 `try_lock`：本函数只应在回调链里调（框架此时已释放锁），留一手不去阻塞。
    fn push_overlay(&self, source_id: u64, entry: Option<OverlayEntry>) {
        let Some(view_id) = global_api::get_current_view_id() else { return };
        let Some(registry) = global_api::get_widget_registry_sync(view_id) else { return };
        let Ok(mut reg) = registry.try_lock() else { return };
        match entry {
            Some(entry) => reg.register_overlay(entry),
            None => reg.unregister_overlay(source_id),
        }
        drop(reg);
        // 主动请一次重绘：滚轮以外的路径（如选中态变化而基座组件不脏）也能即时把 Overlay 上屏。
        global_api::request_redraw_dirty_for_view(view_id);
    }

    /// ** 同步装饰层**：把 [`Self::selection_decoration`] 的几何注册成**装饰型 Overlay**
    /// （零面积 bounds，见 core [`huiyu_gui::core::component::widget::widget_trait::is_decorative_overlay_bounds`]：
    /// 永远盖在兄弟节点之上，但不吞点击、不截 hover/mousedrag）。
    ///
    /// 为何每次都用 `register_overlay` 重注册，而不用「共享态 + `mark_overlay_dirty`」那条便宜路：
    /// 重注册置的 `overlay_changed` 走 app.rs 里「恢复背景 + 渲染脏件 + 快照 + 叠 Overlay」的**完整合成**
    /// 分支；而只置 `overlay_dirty` 会走「只恢复背景 + 重画 Overlay」的轻量分支（它排在「基础层脏」之前），
    /// 同帧里刚改过的预览组件会被那一轮跳过，表现为「拖完组件预览不更新」。重注册按 source_id 去重，
    /// 条目表恒为一条。
    fn sync_selection_decoration(&self) {
        let entries = self.selection_decoration();
        let overlay = if entries.is_empty() {
            None
        } else {
            Some(OverlayEntry {
                source_id: DECO_SOURCE_ID,
                render_fn: Box::new(move |render| draw_selection_decoration(render, &entries)),
                click_fn: Box::new(|_x, _y| false),
                // 零面积 = 装饰层（真正要画的内容在 render_fn 里自己取窗口坐标，bounds 不供绘制用）。
                bounds: (-1.0, -1.0, 0.0, 0.0),
            })
        };
        self.push_overlay(DECO_SOURCE_ID, overlay);
    }

    /// ** 同步橡皮筋**：把当前两点框换算到窗口坐标后画成装饰型 Overlay。
    /// 未在框选、或框还没张开（宽高 <1px）→ 注销（松手时正是靠这一次注销把橡皮筋擦掉）。
    fn sync_marquee_overlay(&self) {
        let mut origin = (0.0f32, 0.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| origin = (ma.x, ma.y));
        // 覆盖层局部坐标 = 窗口坐标 - `canvas_pick` 原点，画回窗口上要加回来（与 S1 装饰层同一套换算）。
        let local = norm_rect((self.marquee_x0, self.marquee_y0), (self.marquee_x1, self.marquee_y1));
        let band = (origin.0 + local.0, origin.1 + local.1, local.2, local.3);
        let overlay = if !self.marquee_active || band.2 < 1.0 || band.3 < 1.0 {
            None
        } else {
            Some(OverlayEntry {
                source_id: MARQUEE_SOURCE_ID,
                render_fn: Box::new(move |render| draw_marquee(render, band)),
                click_fn: Box::new(|_x, _y| false),
                bounds: (-1.0, -1.0, 0.0, 0.0),
            })
        };
        self.push_overlay(MARQUEE_SOURCE_ID, overlay);
    }

    /// ** 兄弟分组**：把当前预览布局树按「父容器 → 其**直接**子件渲染矩形 + 父容器自身矩形」
    /// 展开成 [`MarqueeGroup`]（子件下标即路径末段），交 [`marquee_select`] 取组。几何取自**缩放后**
    /// 片段，与橡皮筋同坐标系（橡皮筋另加回滚动偏移）。`layouts[0]` 是包裹层，对应画布根（父路径空串、
    /// 无自身矩形 → container=None）。按**前序**展开：浅层组先入表，[`marquee_select`] 的平局规则据此
    /// 偏向容器整体；每个子件组带上其父容器矩形，好让「橡皮筋整个罩住某容器」时不钻进它的孩子。
    fn sibling_groups(&self) -> Vec<MarqueeGroup> {
        let vp = self.canvas_viewport();
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        fn walk(node: &LayoutResult, path: &str, out: &mut Vec<MarqueeGroup>) {
            if node.children.is_empty() {
                return;
            }
            // 画布根（空路径）无自身矩形；其余容器带上自己的渲染矩形，供取组时判定「是否被整个罩住」。
            let container = if path.is_empty() {
                None
            } else {
                Some((node.x, node.y, node.width, node.height))
            };
            out.push(MarqueeGroup {
                parent: path.to_string(),
                container,
                children: node.children.iter().map(|c| (c.x, c.y, c.width, c.height)).collect(),
            });
            for (i, child) in node.children.iter().enumerate() {
                let child_path = if path.is_empty() { format!("{i}") } else { format!("{path}.{i}") };
                walk(child, &child_path, out);
            }
        }
        let mut out = Vec::new();
        if let Some(root) = layouts.first() {
            walk(root, "", &mut out);
        }
        out
    }

    /// ** 框选落定**（松手）：橡皮筋换算进片段坐标系（加回滚动偏移）→ 取同父组 →
    /// ≥2 件成多选、1 件退单选、一件都没框到则清选中。原地按下（位移不足 [`MARQUEE_MIN_PX`]）
    /// 按「点了空白」处理：取消选中。
    fn finish_marquee(&mut self) {
        self.marquee_active = false;
        self.sync_marquee_overlay();
        let local = norm_rect((self.marquee_x0, self.marquee_y0), (self.marquee_x1, self.marquee_y1));
        if local.2 < MARQUEE_MIN_PX && local.3 < MARQUEE_MIN_PX {
            if !self.selected_path.is_empty() || !self.selected_extra.is_empty() {
                self.selected_path = String::new();
                self.selected_extra.clear();
                self.rebuild_design();
            }
            self.status = "已取消选中（点画布空白处）。".to_string();
            return;
        }
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
        let band = (local.0, local.1 + scroll_y, local.2, local.3);
        if let Some((parent, hits)) = marquee_select(&self.sibling_groups(), band) {
            let paths = marquee_paths(&parent, &hits);
            self.selected_path = paths[0].clone();
            self.selected_extra = paths[1..].to_vec();
            self.rebuild_design();
            if paths.len() > 1 {
                let parent_tag = self.canvas.tag_at(&parent);
                self.status = format!(
                    "已框选 {} 件（同父：{}）· 属性面板填一次即一步批量写回这 {} 件（整批一步撤销）",
                    paths.len(),
                    if parent_tag.is_empty() { "画布根" } else { &parent_tag },
                    paths.len()
                );
            } else {
                self.status = format!("框选命中 1 件：{}（路径 {}）", self.canvas.tag_at(&self.selected_path), self.selected_path);
            }
        } else {
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.rebuild_design();
            self.status = "框选未命中任何组件（橡皮筋要与组件有面积重叠，擦边不算）。".to_string();
        }
    }

    /// ** 选中集几何**（文档单位）：逐件取当前 `x/y/width/height`——属性上有 px 字面量则用之，
    /// 否则回退其渲染几何除掉缩放倍率（与 [`Self::current_drag_base`] 同口径），保证「看到的位置」
    /// 与「写回的位置」是同一套数。`selection_set()` 已保证同父且均存在，首位即主选（对齐时的尺子）。
    fn selection_rects(&self) -> Vec<(String, (f32, f32, f32, f32))> {
        let vp = self.canvas_viewport();
        let factor = self.zoom_factor();
        self.selection_set()
            .into_iter()
            .map(|path| {
                let (bx, by, bw, bh) = self.node_bounds(&path, vp);
                let rect = (
                    self.canvas.attr_px(&path, "x").unwrap_or(bx / factor),
                    self.canvas.attr_px(&path, "y").unwrap_or(by / factor),
                    self.canvas.attr_px(&path, "width").unwrap_or(bw / factor),
                    self.canvas.attr_px(&path, "height").unwrap_or(bh / factor),
                );
                (path, rect)
            })
            .collect()
    }

    /// ** 落位流程**（对齐/分布/同尺寸共用）：`edit` 把选中集矩形算成新矩形，逐件走
    /// [`DesignCanvas::set_rect_many`] 写回（走 B4 可撤销）。三道闸门都在**不碰文档**的前提下如实回报：
    /// ① 不足两件；② `need_free` 但该组受顺序布局管理（写 x/y 对布局器无意义）；③ 算完一个值都没变。
    fn apply_geometry<F>(&mut self, label: &str, with_pos: bool, need_free: bool, edit: F)
    where
        F: FnOnce(&[(f32, f32, f32, f32)]) -> Vec<(f32, f32, f32, f32)>,
    {
        let items = self.selection_rects();
        if items.len() < 2 {
            self.status = format!("{label}需要 ≥2 件同父兄弟（当前只选中 {} 件）：在画布空白处拖出橡皮筋即可框选", items.len());
            return;
        }
        if need_free && self.canvas.is_layout_managed(&items[0].0) {
            self.status = format!("{label}对顺序布局子件无效：它们的位置由布局器决定（把父容器换成 FloatLayout 再用，或改用等宽/等高）");
            return;
        }
        let rects: Vec<(f32, f32, f32, f32)> = items.iter().map(|(_, rect)| *rect).collect();
        let targets: Vec<(String, (f32, f32, f32, f32))> =
            items.into_iter().zip(edit(&rects)).map(|(picked, rect)| (picked.0, rect)).collect();
        let changed = self.canvas.set_rect_many(&targets, with_pos);
        if changed == 0 {
            self.status = format!("{label}：{} 件已在基准线上，未改动任何东西", targets.len());
            return;
        }
        self.rebuild_design();
        self.status = format!(
            "{label}：{} 件已落位（网格{}吸附；整批一步撤销）",
            targets.len(),
            if self.grid_on { "24px" } else { "已关、逐像素" }
        );
    }

    /// ** 对齐**：按整组包围盒把选中集挤到共同边线/中线（只动一个轴，另一个轴逐字不动）。
    fn do_align(&mut self, kind: AlignKind) {
        let label = align_label(kind);
        let grid = self.grid_step;
        self.apply_geometry(label, true, true, move |rects| align_rects(rects, kind, grid));
    }

    /// ** 等距分布**：两端钉死、中间间隙相等（件数 <3 时 [`distribute_rects`] 原样返回）。
    fn do_distribute(&mut self, axis: Axis) {
        let label = format!("{}等距", axis_label(axis));
        let grid = self.grid_step;
        self.apply_geometry(&label, true, true, move |rects| distribute_rects(rects, axis, grid));
    }

    /// ** 同宽/同高**：以**主选件**（`selection_set()` 首位）为尺统一尺寸，位置逐字不动，
    /// 故不受「顺序布局」限制（`need_free=false`）。
    fn do_unify(&mut self, width: bool, height: bool) {
        let label = if width && height {
            "同宽同高"
        } else if width {
            "等宽"
        } else {
            "等高"
        };
        self.apply_geometry(label, false, false, move |rects| unify_size_rects(rects, 0, width, height));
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

    /// **顺序布局拖拽重排**：给定选中 `ui_path` 与光标局部坐标 `(cursor_x, cursor_y)`，按**父容器
    /// 布局类型**（[`insertion_index`]：VLayout 按 y / HLayout 按 x / GridLayout 行主序）计算应落到的
    /// 兄弟下标。返回 `(目标下标, 父 ui 路径, 当前下标)`，其中目标下标是**移除自身后**列表里的插入下标
    /// （与 [`Editor::move_child`](crate::canvas) 的 `to` 语义一致）。取不到布局几何返回 `None`。
    fn reorder_target(&self, ui_path: &str, cursor_x: f32, cursor_y: f32) -> Option<(usize, String, usize)> {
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
        // 光标在片段坐标系（= 屏幕坐标 + 竖直滚动偏移，与布局几何同源，无需除缩放倍率）。
        let cursor = (cursor_x, cursor_y + scroll_y);
        // 排除自身后的兄弟矩形（顺序即子序）→ 落点插入下标（移除自身后的语义）。
        let rects: Vec<(f32, f32, f32, f32)> = node
            .children
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != cur_idx)
            .map(|(_, c)| (c.x, c.y, c.width, c.height))
            .collect();
        let parent_tag = self.canvas.parent_tag(ui_path);
        Some((insertion_index(&parent_tag, &rects, cursor), parent_ui, cur_idx))
    }

    /// **P2-7 跨容器拖放目标**：光标局部坐标 `(lx, ly)` 落在**别的容器**内时，返回
    /// `(目标父 ui 路径, 插入下标, 新父局部坐标(仅 FloatLayout), 指示器局部矩形, 是否 ghost 形态)`。
    /// 落点仍在当前父内、容器是自身/自身子树、或取不到布局几何时返回 `None`（走既有同父重排）。
    ///
    /// 插入下标沿用 [`insertion_index`]（V 按 y / H 按 x / Grid 行主序 / Float 追加）；指示器矩形为
    /// **覆盖层局部坐标**（调用侧加回 `canvas_pick` 原点转窗口坐标后交 `set_drop_indicator`）：
    /// 顺序布局画 2px 插入线（V/横线、H/竖线），FloatLayout 画容器候选框（ghost）。
    fn cross_reorder_target(
        &self,
        ui_path: &str,
        lx: f32,
        ly: f32,
    ) -> Option<DropPlan> {
        let src_parent = DesignCanvas::parent_ui_path(ui_path);
        let dst = self.drop_container_local(lx, ly);
        if dst == src_parent {
            return None;
        }
        // 不能拖进自身子树：按节点路径前缀判（避免 ui 点分串 "1.1" 误配 "1.10"）。
        let from_node = ui_path_to_node(ui_path);
        let dst_node = ui_path_to_node(&dst);
        if dst_node.starts_with(&from_node) {
            return None;
        }
        let parent_tag = if dst.is_empty() {
            self.canvas.wrapper_tag().unwrap_or_default()
        } else {
            self.canvas.tag_at(&dst)
        };
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
        let vp = self.canvas_viewport();
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        // 沿路径下钻到目标容器（dst 为空 → 包裹层 layouts[0]）。
        let mut node = layouts.first()?;
        for seg in dst.split('.').filter_map(|s| s.parse::<usize>().ok()) {
            node = node.children.get(seg)?;
        }
        let cursor = (lx, ly + scroll_y);
        let rects: Vec<(f32, f32, f32, f32)> =
            node.children.iter().map(|c| (c.x, c.y, c.width, c.height)).collect();
        let idx = insertion_index(&parent_tag, &rects, cursor);
        let factor = self.zoom_factor();
        let is_float = parent_tag == "FloatLayout";
        let new_xy = if is_float {
            Some((
                ((cursor.0 - node.x) / factor).max(0.0),
                ((cursor.1 - node.y) / factor).max(0.0),
            ))
        } else {
            None
        };
        let local_rect = if is_float {
            (node.x, node.y, node.width.max(24.0), node.height.max(24.0))
        } else if parent_tag == "HLayout" {
            let x = if rects.is_empty() {
                node.x + 2.0
            } else if idx == 0 {
                rects[0].0
            } else if idx >= rects.len() {
                let r = rects[rects.len() - 1];
                r.0 + r.2
            } else {
                rects[idx].0
            };
            let h = node.height.max(24.0);
            (x - 1.0, node.y, 2.0, h)
        } else {
            let y = if rects.is_empty() {
                node.y + 2.0
            } else if idx == 0 {
                rects[0].1
            } else if idx >= rects.len() {
                let r = rects[rects.len() - 1];
                r.1 + r.3
            } else {
                rects[idx].1
            };
            let w = if rects.is_empty() { 120.0 } else { node.width.max(24.0) };
            (node.x, y - 1.0, w, 2.0)
        };
        Some((dst, idx, new_xy, local_rect, is_float))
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

    /// **** 同步工具条撤销/重做按钮态：底色按「有无历史」点亮/压暗，气泡给出快捷键或暂无提示。
    fn sync_history_buttons(&mut self) {
        let undo = self.canvas.can_undo();
        let redo = self.canvas.can_redo();
        self.undo_bg = history_bg(undo).to_string();
        self.undo_text = history_text(undo, "撤销", "Ctrl+Z");
        self.redo_bg = history_bg(redo).to_string();
        self.redo_text = history_text(redo, "重做", "Ctrl+Y");
    }

    /// 撤销一步（工具条按钮 / 菜单项 / Ctrl+Z 三入口共用）。失败分支也要刷按钮态：
    /// 撤销栈见底的同时重做栈可能刚被填满。
    fn do_undo(&mut self) {
        if self.canvas.undo() {
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.rebuild_design();
            self.status = "已撤销（Ctrl+Y 可重做）".to_string();
        } else {
            self.sync_history_buttons();
            self.status = "没有可撤销的操作".to_string();
        }
    }

    /// 重做一步（三入口共用）。
    fn do_redo(&mut self) {
        if self.canvas.redo() {
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.rebuild_design();
            self.status = "已重做（Ctrl+Z 可退回）".to_string();
        } else {
            self.sync_history_buttons();
            self.status = "没有可重做的操作".to_string();
        }
    }

    /// 删除选中节点（右键菜单 / 菜单项 / Delete 共用）。未选中时如实指路，不静默失败。
    fn do_delete_selected(&mut self) {
        if !self.has_target() {
            self.status = "未选中节点：先在画布点一下组件，或在右侧对象树选中".to_string();
            return;
        }
        let tag = self.canvas.tag_at(&self.selected_path);
        if self.canvas.remove_node(&self.selected_path) {
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.rebuild_design();
            self.status = format!("已删除 {tag}（可 Ctrl+Z 撤销）");
        } else {
            self.status = "删除失败：目标索引越界".to_string();
        }
    }

    /// 取消选中（Escape）：只清选中态，不动画布、不进撤销栈。
    fn do_clear_selection(&mut self) {
        if self.selected_path.is_empty() {
            self.status = "当前没有选中节点".to_string();
            return;
        }
        self.selected_path = String::new();
        self.selected_extra.clear();
        self.rebuild_design();
        self.status = "已取消选中（Esc）".to_string();
    }

    /// **** 键盘循环选中（Tab/Shift+Tab）：沿对象树的深度优先线性序前进/后退，首尾成环。
    fn do_cycle_selection(&mut self, forward: bool) {
        let ids = collect_tree_ids(&self.design_tree);
        match cycle_select(&ids, &self.selected_path, forward) {
            Some(next) => {
                self.selected_path = next;
                self.selected_extra.clear();
                self.rebuild_design();
                let verb = if forward { "Tab" } else { "Shift+Tab" };
                self.status = format!("{verb} 选中：{}（路径 {}）", self.canvas.tag_at(&self.selected_path), self.selected_path);
            }
            None => self.status = "画布为空：先从左侧拖入一个组件".to_string(),
        }
    }

    /// 本视图内是否有聚焦的文本输入（决定 Delete/Esc/Tab 是否要让位给输入框）。
    ///
    /// `@globalkeydown` 的派发**与焦点无关**（框架在当前视图内无条件广播），故删除/循环选中必须自行让位——
    /// 否则用户在属性输入框里按 Tab 想跳格会把画布选中抢走、按 Delete 会误删组件。
    /// 在回调里取 registry 是安全的：框架触发回调前已释放 widget_registry 锁，不存在反序加锁。
    fn text_input_focused(&self) -> bool {
        global_api::get_current_view_id()
            .and_then(global_api::get_widget_registry_sync)
            .and_then(|r| r.lock().ok().map(|g| g.has_focused_input()))
            .unwrap_or(false)
    }

    // =====  右键菜单的动作体（与工具条/键盘共用同一批 do_*，不分叉语义）=====

    /// **复制节点**：把选中节点的 DSL 原文（含子树）存进视图剪贴板。不改动画布、不进撤销栈。
    fn do_copy(&mut self) {
        if !self.has_target() {
            self.status = "未选中节点：先在画布右键处点一下组件".to_string();
            return;
        }
        match self.canvas.node_text(&self.selected_path) {
            Some(text) => {
                let tag = self.canvas.tag_at(&self.selected_path);
                let bytes = text.len();
                self.clipboard = text;
                self.status = format!("已复制 {tag}（原文 {bytes} 字节）：右键别处选「粘贴到此处」");
            }
            None => self.status = "复制失败：选中节点已失效".to_string(),
        }
    }

    /// **粘贴**：把剪贴板原文插到当前选中件**之后**（与「复制节点」同一落点口径）；
    /// 未选中任何件则追加到画布根末尾。粘贴后直接选中新件，便于连着调属性。
    fn do_paste(&mut self) {
        if self.clipboard.is_empty() {
            self.status = "剪贴板为空：先右键一个组件选「复制节点」".to_string();
            return;
        }
        let clip = self.clipboard.clone();
        match self.canvas.paste_after(&self.selected_path, &clip) {
            Some(new_path) => {
                self.selected_path = new_path;
                // 粘贴会插到主选之后（与旧同父），旧多选组的下标全被顶歪 → 作废。
                self.selected_extra.clear();
                self.rebuild_design();
                let tag = self.canvas.tag_at(&self.selected_path);
                self.status = format!("已粘贴为 {tag}（路径 {}，可 Ctrl+Z 撤销）", self.selected_path);
            }
            None => self.status = "粘贴失败：剪贴板文本不可解析为单一节点".to_string(),
        }
    }

    /// **剪切**（Ctrl+X）：先把原文取进剪贴板、再删原件。等价于「复制 + Delete」，但只落
    /// **一条** B4 RemoveNode（剪贴板已在内存里），故 Ctrl+Z 一次就把件放回原位、不用撤两下。
    /// 取路径用克隆而非改写 `selected_path`：删除失败时画布没动，选中态也就该照原样留着。
    fn do_cut(&mut self) {
        if !self.has_target() {
            self.status = "未选中节点：先在画布点一下组件，或按 Ctrl+A 全选顶层件".to_string();
            return;
        }
        let Some(text) = self.canvas.node_text(&self.selected_path) else {
            self.status = "剪切失败：选中节点已失效".to_string();
            return;
        };
        let tag = self.canvas.tag_at(&self.selected_path);
        let path = self.selected_path.clone();
        self.clipboard = text;
        if !self.canvas.remove_node(&path) {
            self.status = "剪切失败：目标索引越界（原件已保留，未改动画布）".to_string();
            return;
        }
        self.selected_path = String::new();
        self.selected_extra.clear();
        self.rebuild_design();
        self.status = format!("已剪切 {tag}：Ctrl+V 粘贴到选中件之后（Ctrl+Z 可放回）");
    }

    /// **复制副本**（Ctrl+D）：就地克隆一份紧跟原件之后，不需经剪贴板中转。
    /// 底层 [`DesignCanvas::duplicate_node`] 走 B4 InsertNode，一次撤销即可抹掉副本。
    fn do_duplicate(&mut self) {
        if !self.has_target() {
            self.status = "未选中节点：先在画布点一下组件".to_string();
            return;
        }
        let tag = self.canvas.tag_at(&self.selected_path);
        let path = self.selected_path.clone();
        match self.canvas.duplicate_node(&path) {
            Some(new_path) => {
                self.selected_path = new_path;
                // 副本插在主选之后，旧多选组的下标全被顶歪 → 作废（与 [`Self::do_paste`] 同口径）。
                self.selected_extra.clear();
                self.rebuild_design();
                self.status = format!("已复制出 {tag} 的副本（路径 {}，Ctrl+Z 可撤销）", self.selected_path);
            }
            None => self.status = "复制副本失败：选中节点已失效".to_string(),
        }
    }

    /// **全选**（Ctrl+A）：把画布根的全部直接子件收进多选组（主取第一件）。
    /// 只选顶层而不是一整棵树：[`Self::selection_set`] 的准入是「同父」，跨层混选会让对齐/分布
    /// 没有确定的兄弟列表；深层件要靠框选（[`Self::finish_marquee`]）在同父内成组。
    fn do_select_all(&mut self) {
        let hits: Vec<usize> = (0..self.canvas.child_count()).collect();
        let paths = marquee_paths("", &hits);
        if paths.is_empty() {
            self.status = "画布为空：先从左侧拖入一个组件".to_string();
            return;
        }
        self.selected_path = paths[0].clone();
        self.selected_extra = paths[1..].to_vec();
        self.rebuild_design();
        self.status = if paths.len() > 1 {
            format!(
                "已全选画布根的 {} 件顶层组件 · 属性面板填一次即一步批量写回这 {} 件（整批一步撤销）",
                paths.len(),
                paths.len()
            )
        } else {
            format!("画布根只有一件，已单选：{}（路径 0）", self.canvas.tag_at(&self.selected_path))
        };
    }

    /// **上/下移一层**（层序即父的子列表次序）：`forward=true` 为下移。两端如实回报。
    fn do_nudge(&mut self, forward: bool) {
        if !self.has_target() {
            self.status = "未选中节点：先右键选中一个组件".to_string();
            return;
        }
        let tag = self.canvas.tag_at(&self.selected_path);
        let dir = if forward { "下" } else { "上" };
        if self.canvas.nudge_node(&self.selected_path, forward) {
            // 层序一变，同父兄弟的下标全挪了位，旧多选组里的路径不再指向原来那几件 → 作废。
            self.selected_extra.clear();
            self.rebuild_design();
            self.status = format!("已将 {tag} {dir}移一层（可 Ctrl+Z 撤销）");
        } else {
            let end = if forward { "最后" } else { "最前" };
            self.status = format!("{tag} 已在父容器的{end}位，无需{dir}移");
        }
    }

    /// **在布局中包裹**：把选中节点原位换成一个容器（内装该节点）。
    ///
    /// 底层 [`DesignCanvas::wrap_node`] 已用复合命令批把「删原件 + 插容器」合成**一步撤销**。
    fn do_wrap(&mut self) {
        if !self.has_target() {
            self.status = "未选中节点：先右键选中一个组件".to_string();
            return;
        }
        let tag = self.canvas.tag_at(&self.selected_path);
        if self.canvas.wrap_node(&self.selected_path, WRAP_TEMPLATE) {
            self.rebuild_design();
            self.status = format!("已将 {tag} 包进 VLayout（可一步撤销）");
        } else {
            self.status = "包裹失败：选中节点已失效".to_string();
        }
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DesignerView {
    /// 视图创建：播种组件箱 + **空白画布**（不播种任何默认组件）+ 初始文案（预览注入延后到首帧 tick）。
    async fn on_create(&mut self) {
        debug!("[Designer] view created");
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        // 初始列表走与过滤**同一条**构造路径（空关键字 = 全表），不留两处口径漂移。
        self.palette_query = String::new();
        self.palette = palette_matching("");
        self.prop_hint = "直接修改下方属性值，失焦或回车即自动写回（可撤销）。清空不生效（防误删）；尺寸带 px（如 120px），颜色 #rrggbb，文本无需加引号。".to_string();
        // 双击项目树 `.ui` → 经 nav_context 携带路径进入；或从工作台「设计」入口进入时
        // 回退 DocStore 活动文档。据此把真实布局 CST 灌进画布，不再总是空白画布。
        self.doc_path = Self::resolve_doc_path();
        if !self.doc_path.is_empty() {
            let name = crate::project::file_name_of(&self.doc_path);
            let text = crate::docstore::read_or_load(&self.doc_path)
                .unwrap_or_else(|_| std::fs::read_to_string(&self.doc_path).unwrap_or_default());
            // 与工作台代码视图共用同一份文本权威源：画布改动切回编辑器即可见。
            crate::docstore::set_text(&self.doc_path, text.clone());
            self.canvas = DesignCanvas::open(&text);
            self.designer_hint = format!("正在设计 {name}");
            self.design_tree = self.canvas.flatten();
            self.status = format!("设计模式：已加载 {}（Ctrl+S 回写该文件）", self.doc_path);
        } else {
            self.designer_hint = "空白画布（双击项目树中的 .ui 文件即可载入布局）".to_string();
            self.canvas = DesignCanvas::default();
            self.design_tree = self.canvas.flatten();
            self.status = "设计模式：编辑画布，实时预览在中间区域。".to_string();
        }
        // 把手态播种为「无把手」（宏给字段的默认值是 0，那会被读成「拖中第一个把手 Nw」）。
        self.drag_handle = -1;
        // 对齐工具条播种为「置灰」（新画布无选中，凑不够两件）。
        self.align_enabled = false;
        self.prop_desc = "（未选中节点）\n点组件箱添加组件，点右侧对象树选中后编辑属性；空白处拖拽可框选。".to_string();
        self.run_mode = false;
        self.pick_enabled = true;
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
        // 撤销/重做按钮播种为「空栈」态（新画布无历史），避免首帧绑定到空底色/空气泡。
        self.undo_bg = history_bg(false).to_string();
        self.undo_text = history_text(false, "撤销", "Ctrl+Z");
        self.redo_bg = history_bg(false).to_string();
        self.redo_text = history_text(false, "重做", "Ctrl+Y");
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

    ///  组件箱拖入画布：把被拖组件放进**落点光标所在的布局**，并按落点在兄弟间**插入到对应位置**。
    ///
    /// 载荷优先取 `item_data_any`——A3 行级协议下 List 会把被拖行的原结构体克隆交给总线
    /// （此处即 [`PaletteItem`]）；拿不到时回退用 `source_index` 索引 `self.palette`。
    /// 两者都不可得（如 OS 文件拖入落在此区）则静默忽略。
    ///
    /// 落位父由 [`Self::drop_container_local`] 按释放点空间反查：拖到某容器内部即进该容器、空白处进画布根；
    /// 插入下标由 [`insertion_index`] 按父容器布局类型（V 按 y / H 按 x / Grid 行主序 / Float 追加）算出，
    /// FloatLayout 落位还按光标相对容器的位置写 `x`/`y`；模板自适应父布局尺寸
    /// （见 [`design::template_text_in_layout_placed`]）。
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
        let (wx, wy) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        let mut origin = (0.0f32, 0.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| origin = (ma.x, ma.y));
        let (lx, ly) = (wx - origin.0, wy - origin.1);
        let mut scroll_y = 0.0f32;
        global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
        let target = self.drop_container_local(lx, ly);
        let parent_tag = if target.is_empty() {
            self.canvas.wrapper_tag().unwrap_or_default()
        } else {
            self.canvas.tag_at(&target)
        };
        let vp = self.canvas_viewport();
        let (layouts, _map) = self.canvas.pick_geometry_at(vp.0 as u32, vp.1 as u32, self.zoom);
        let cursor = (lx, ly + scroll_y);
        let (idx, placed) = match layout_node(&layouts, &target) {
            Some(node) => {
                let rects: Vec<(f32, f32, f32, f32)> =
                    node.children.iter().map(|c| (c.x, c.y, c.width, c.height)).collect();
                let idx = insertion_index(&parent_tag, &rects, cursor);
                let placed = if parent_tag == "FloatLayout" {
                    let factor = self.zoom_factor();
                    Some((
                        ((cursor.0 - node.x) / factor).max(0.0).round() as u32,
                        ((cursor.1 - node.y) / factor).max(0.0).round() as u32,
                    ))
                } else {
                    None
                };
                (idx, placed)
            }
            None => (self.canvas.child_count_at(&target), None),
        };
        let text = design::template_text_in_layout_placed(&tag, &parent_tag, placed);
        if self.canvas.insert_child_at(&target, idx, &text) {
            self.selected_path = if target.is_empty() { format!("{idx}") } else { format!("{target}.{idx}") };
            self.selected_extra.clear();
            self.status = if target.is_empty() {
                format!("已拖入组件：{}（第 {} 位）", tag, idx + 1)
            } else {
                format!("已拖入 {} 内：{}（第 {} 位）", self.canvas.tag_at(&target), tag, idx + 1)
            };
            self.rebuild_design();
        } else {
            self.status = format!("拖入失败：{}（模板不可解析）", tag);
        }
    }

    /// 在**覆盖层局部坐标** `(lx, ly)` 处反查落位容器：`pick_path_at` 命中其下组件 → 沿父链向上取
    /// **最近的容器**作为落位父（拖进某布局内部即归它、空白处回退画布根空串）。
    fn drop_container_local(&self, lx: f32, ly: f32) -> String {
        let mut cur = self.pick_path_at(lx, ly);
        loop {
            match &cur {
                Some(p) if self.canvas.is_container_at(p) => return p.clone(),
                Some(p) => {
                    let parent = DesignCanvas::parent_ui_path(p);
                    if &parent == p {
                        return String::new();
                    }
                    cur = Some(parent);
                }
                None => return String::new(),
            }
        }
    }

    /// 清空画布。
    #[callback]
    async fn clear_canvas(&mut self) {
        if self.canvas.clear_content() {
            self.selected_path = String::new();
            self.selected_extra.clear();
            self.status = "已清空画布（Ctrl+Z 可一步还原）".to_string();
        } else {
            self.status = "画布已为空，无需清空".to_string();
        }
        self.rebuild_design();
    }

    /// 手动刷新预览。
    #[callback]
    async fn refresh_preview(&mut self) {
        self.rebuild_design();
        self.status = "已刷新预览".to_string();
    }

    /// 撤销上一步编辑（B4 命令栈）：工具条按钮与「画布」菜单项入口，实体逻辑在 [`Self::do_undo`]。
    #[callback]
    async fn undo_edit(&mut self) {
        self.do_undo();
    }

    /// 重做（B4 命令栈）。
    #[callback]
    async fn redo_edit(&mut self) {
        self.do_redo();
    }

    /// ** 画布键盘统一入口**（`@globalkeydown` 声明在 `assets/ui/designer.ui` 根容器）：
    /// 三类动作都汇到这里——
    /// * 历史与导航：Ctrl+Z/Y 撤销重做、Ctrl+S 保存、F5 刷新预览、Ctrl+= / Ctrl+- / Ctrl+0 缩放、
    ///   Ctrl+W 回工作台、Ctrl+H 回首页、Ctrl+Q 关窗（后六个是「画布/文件」菜单里已承诺的提示）。
    /// * 结构编辑：Delete 删选中、Ctrl+C/X/V/D 复制剪切粘贴副本、Ctrl+A 全选顶层件。
    /// * 选中循环：Esc 取消选中、Tab/Shift+Tab 沿对象树前进/后退。
    ///
    /// 为何不走 MenuBar 的 `shortcut: "Ctrl+Z"`：那只是渲染在菜单行尾的**提示文本**，不注册按键；
    /// 也不走 `register_global_shortcut`：它把回调写进**所有视图**的分发表，在其他视图按到会刷
    /// `Unhandled callback` 噪声。本视图根容器的 `@globalkeydown` 天然只命中设计器。
    /// 按键编码沿用框架 `combo_key_label` 口径（前缀 Ctrl+Shift+Alt+、字母小写、功能键固定名），
    /// 菜单提示与这些分支的一致性由门禁测试钉住（见 `menu_shortcut_hints_are_all_bound_in_key_handlers`）。
    ///
    /// **会改动选中集/文档的编辑键**都带 `!text_input_focused()` 守卫：框架的全局按键派发与焦点无关，
    /// 不让位就会抢走输入框的换格/删字（典型误删：在属性输入框里按 Delete），也会把用户正要批量
    /// 写回的选中组换掉。保存/缩放/导航不碰选中集，故不受焦点影响（输入框里按 Ctrl+S 也该存得下）。
    #[callback]
    async fn on_designer_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        match k.as_str() {
            "Ctrl+z" => self.do_undo(),
            "Ctrl+y" => self.do_redo(),
            "Delete" if !self.text_input_focused() => self.do_delete_selected(),
            "Escape" if !self.text_input_focused() => self.do_clear_selection(),
            "Tab" if !self.text_input_focused() => self.do_cycle_selection(true),
            "Shift+Tab" if !self.text_input_focused() => self.do_cycle_selection(false),
            "Ctrl+c" if !self.text_input_focused() => self.do_copy(),
            "Ctrl+v" if !self.text_input_focused() => self.do_paste(),
            "Ctrl+x" if !self.text_input_focused() => self.do_cut(),
            "Ctrl+d" if !self.text_input_focused() => self.do_duplicate(),
            "Ctrl+a" if !self.text_input_focused() => self.do_select_all(),
            // 以下六个是「菜单已写提示、按下却没反应」的补接：动作体直接复用菜单那批回调，不分叉语义。
            "Ctrl+s" => self.save_canvas().await,
            "F5" => self.refresh_preview().await,
            // 物理 Ctrl+`=` 与 Ctrl+`+`（需 Shift）在框架里是两种编码，都算放大。
            "Ctrl+=" | "Ctrl+Shift+=" => self.zoom_in().await,
            "Ctrl+-" => self.zoom_out().await,
            "Ctrl+0" => self.zoom_reset().await,
            "Ctrl+w" => self.back_to_workbench().await,
            "Ctrl+h" => self.go_home().await,
            "Ctrl+q" => self.on_menu_exit().await,
            _ => {}
        }
    }

    /// ** 画布右键**：`@contextmenu` 携窗口坐标 `"x,y"`。先把被右击的组件选中（与左键取点走同一
    /// B1 内核：窗口坐标平移进覆盖层局部坐标 → [`Self::pick_path_at`]），再按 name 弹出声明式 ContextMenu。
    /// 点在空白处则清掉选中，让「粘贴到此处」落到画布根、其余项如实回报「未选中」。
    #[callback]
    async fn on_canvas_context(&mut self, event: &Event) {
        let Some((wx, wy)) = parse_xy(event) else {
            self.status = "右键取点失败：事件坐标不可解析".to_string();
            return;
        };
        // 运行预览态下取点覆盖层已禁用（C3：鼠标落入预览真控件），此时不抢右键弹设计器菜单。
        if self.run_mode {
            return;
        }
        let mut pos = (0.0f32, 0.0f32);
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| pos = (ma.x, ma.y));
        match self.pick_path_at(wx - pos.0, wy - pos.1) {
            Some(path) => {
                if path != self.selected_path {
                    self.selected_path = path;
                    self.selected_extra.clear();
                    self.rebuild_design();
                }
            }
            None => {
                if !self.selected_path.is_empty() {
                    self.selected_path = String::new();
                    self.selected_extra.clear();
                    self.rebuild_design();
                }
            }
        }
        global_api::show_context_menu("canvas_ctx", wx, wy);
    }

    /// 右键菜单叶子点击（`@select`）：按 label 分发到与工具条/键盘**同一批** `do_*` 动作体（避免三入口三套语义）。
    ///
    /// label 串两侧必须**逐字一致**：`Event::text()` 不 trim、也不做大小写归一，DSL 里多一个空格
    /// 就静默落到 `_ => {}`（菜单点了什么也不发生、状态栏也不报错），故由门禁测试拦住。
    #[callback]
    async fn on_canvas_ctx_select(&mut self, event: &Event) {
        let label = event.text();
        match label.as_str() {
            // 剪贴板组（与 designer.ui 菜单声明同序）：三项都只取主选件 selected_path。
            "剪切节点" => self.do_cut(),
            "复制节点" => self.do_copy(),
            "粘贴到此处" => self.do_paste(),
            // 编辑组
            "复制副本" => self.do_duplicate(),
            "全选顶层件" => self.do_select_all(),
            "删除节点" => self.do_delete_selected(),
            // 层级组
            "上移一层" => self.do_nudge(false),
            "下移一层" => self.do_nudge(true),
            "在布局中包裹" => self.do_wrap(),
            _ => {}
        }
    }

    /// ** 控件库搜索**：搜索框 `@input`/`@confirm` 实时过滤 `{{palette}}`。
    ///
    /// 事件文本**不绑回输入框**（只存进 `palette_query`）：若绑 `value: {{palette_query}}`，
    /// 框架会在回调后把去空白后的文本推回去，盖掉用户刚敲的空格/字符并把光标顶到末尾。
    /// 过滤只改 `self.palette`（List.data），不碰 catalog 与 `design::PALETTE` 源表，也不进撤销栈。
    #[callback]
    async fn filter_palette(&mut self, event: &Event) {
        self.palette_query = event.text().trim().to_string();
        self.palette = palette_matching(&self.palette_query);
        let hit = self.palette.len();
        // 全表口径含自定义组件（不只看内置静态表），否则提示里的总数与实列表对不上。
        let total = design::palette_items().len();
        self.status = if self.palette_query.is_empty() {
            format!("控件库：未过滤，全部 {total} 项")
        } else if hit == 0 {
            format!("控件库：无匹配「{}」（清空搜索框即回到全表 {total} 项）", self.palette_query)
        } else {
            format!("控件库：匹配「{}」{hit}/{total} 项（拖入画布仍按行取件）", self.palette_query)
        };
    }

    /// ** 对齐/分布工具条入口**：十个动作各一个回调（与 `Self::pe_*_edit` 同样不依赖事件文本，
    /// 顶层 Button 的 `@click` 不携标签）；实体全在第一 `impl` 块的 `do_align`/`do_distribute`/`do_unify`，
    /// 本层只做名字→动作的分发（工具条与菜单两入口才能共一套语义）。
    #[callback]
    async fn align_left(&mut self) {
        self.do_align(AlignKind::Left);
    }
    #[callback]
    async fn align_hcenter(&mut self) {
        self.do_align(AlignKind::HCenter);
    }
    #[callback]
    async fn align_right(&mut self) {
        self.do_align(AlignKind::Right);
    }
    #[callback]
    async fn align_top(&mut self) {
        self.do_align(AlignKind::Top);
    }
    #[callback]
    async fn align_vcenter(&mut self) {
        self.do_align(AlignKind::VCenter);
    }
    #[callback]
    async fn align_bottom(&mut self) {
        self.do_align(AlignKind::Bottom);
    }
    #[callback]
    async fn distribute_horizontal(&mut self) {
        self.do_distribute(Axis::Horizontal);
    }
    #[callback]
    async fn distribute_vertical(&mut self) {
        self.do_distribute(Axis::Vertical);
    }
    #[callback]
    async fn unify_width(&mut self) {
        self.do_unify(true, false);
    }
    #[callback]
    async fn unify_height(&mut self) {
        self.do_unify(false, true);
    }

    /// 保存画布：序列化片段经共享 DocStore 回写磁盘 canvas.ui（代码视图切回即见同一份内容）。
    #[callback]
    async fn save_canvas(&mut self) {
        let fragment = self.canvas.save_text();
        let path = self.canvas_ui_path();
        crate::docstore::set_text(&path, fragment.clone());
        match crate::docstore::save_path(&path) {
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
        self.selected_extra.clear();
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
                self.selected_extra.clear();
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
        // 关掉任何残留批并开启本次拖拽批：整段拖动（多帧多命令）在松手时合并为「一步撤销」。
        self.canvas.end_batch();
        self.canvas.begin_batch();
        self.drag_group.clear();
        self.drag_patch_on = false;
        self.drag_origin_rect.clear();
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        self.drag_start_x = lx;
        self.drag_start_y = ly;
        self.drag_active = true;
        // 按下即选中命中组件（随后拖拽直接操作该组件；与 @click 选中互不冲突）。
        self.drag_mode = String::new();
        self.drag_handle = -1;
        if let Some(picked) = self.pick_path_at(lx, ly) {
            // 命中包裹层根（picked 为空）= 点画布空白处 → 起橡皮筋，不进下面的组件选中分支。
            // 只有命中具体组件（picked 非空）才走选中 + keep 逻辑（祖先容器命中时保持当前子件为拖拽目标）。
            if picked.is_empty() {
                // 空白画布 → 橡皮筋
                self.drag_mode = "marquee".to_string();
                self.marquee_active = true;
                self.marquee_x0 = lx;
                self.marquee_y0 = ly;
                self.marquee_x1 = lx;
                self.marquee_y1 = ly;
            } else {
                // **多选整组平移**：命中属于当前多选组、且为 FloatLayout 自由定位同父组时，
                // 若没点中主选把手，则整组按同一位移平移（一步撤销）；点中主选把手仍走单件把手拖拽。
                let sel_set = self.selection_set();
                let member = sel_set.len() > 1 && sel_set.iter().any(|p| p == &picked);
                if member && !self.canvas.is_layout_managed(&picked) {
                    let mut scroll_y = 0.0f32;
                    global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
                    let vp = self.canvas_viewport();
                    let (nx, ny, nw, nh) = self.node_bounds(&sel_set[0], vp);
                    let hit = handle_at((nx, ny - scroll_y, nw, nh), lx, ly, HANDLE_HIT_PX);
                    if hit.is_none() {
                        self.drag_mode = "group_free".to_string();
                        self.drag_group = self.group_drag_baseline(&sel_set);
                        let (bx, by, bw, bh) = self.current_drag_base();
                        self.drag_base_x = bx;
                        self.drag_base_y = by;
                        self.drag_base_w = bw;
                        self.drag_base_h = bh;
                        self.status =
                            format!("已选中 {} 件（FloatLayout 同父组）· 按住任一成员拖主体=整组平移（一步撤销）", sel_set.len());
                        return;
                    }
                }
                // 命中具体组件 → 选中 + 判定拖拽模式
                // 若命中的是当前选中节点的**祖先**（容器内纯文本子件未登记进命中表、只能命中其容器），
                // 不让选中跳走——保持当前子件为拖拽目标，使「嵌套子件拖拽重排」可被触发。
                let prefix = format!("{picked}.");
                let keep = !self.selected_path.is_empty()
                    && (self.selected_path == picked || self.selected_path.starts_with(&prefix));
                let path = if keep { self.selected_path.clone() } else { picked };
                // 点中具体组件即回到单选，旧多选组作废（多选只由空白处拖橡皮筋建立）。
                self.selected_extra.clear();
                if path != self.selected_path {
                    self.selected_path = path.clone();
                    self.rebuild_design();
                }
                self.status = format!("已选中：{} · {}", self.canvas.tag_at(&path), self.layout_mode_hint(&path));
                // 判定拖拽模式：** 八向把手命中优先**（命中即按把手朝向只改那一条边），其次靠
                // 右下角色=改尺寸（保留旧手感：角把手比旧色窗小，点不中时仍能拖角），否则主体=重排
                // （顺序布局）/自由改位（FloatLayout）。
                // 几何比较统一在片段坐标系：片段坐标 = 屏幕坐标 + 竖直滚动偏移（不再除缩放倍率）。
                let mut scroll_y = 0.0f32;
                global_api::with_scrollview_by_id("preview_slot", |sv| scroll_y = sv.scroll_offset);
                let vp = self.canvas_viewport();
                let (nx, ny, nw, nh) = self.node_bounds(&path, vp);
                // 把手命中在**覆盖层局部坐标系**里做（与光标 `(lx, ly)` 同系）：片段矩形 y 减掉滚动偏移。
                // 命中窗是固定屏幕像素（把手本身也按固定像素画），故不乘缩放倍率。
                let hit = handle_at((nx, ny - scroll_y, nw, nh), lx, ly, HANDLE_HIT_PX);
                self.drag_handle = hit.map(handle_index).unwrap_or(-1);
                let corner = 20.0 * self.zoom_factor();
                let near_corner = lx >= nx + nw - corner && (ly + scroll_y) >= ny + nh - corner;
                self.drag_mode = if hit.is_some() {
                    "handle".to_string()
                } else if self.canvas.is_layout_managed(&path) {
                    if near_corner { "resize".to_string() } else { "move".to_string() }
                } else {
                    "free".to_string()
                };
            }
        } else {
            // pick_path_at 返回 None = 完全在画布外 → 也起橡皮筋
            self.drag_mode = "marquee".to_string();
            self.marquee_active = true;
            self.marquee_x0 = lx;
            self.marquee_y0 = ly;
            self.marquee_x1 = lx;
            self.marquee_y1 = ly;
        }
        // 取一次拖动基准（整段拖动期间不变）：吸附下必须拿「起点值 + 累计位移」才能累出位移，
        // 若拿「当前已写回值 + 逐帧增量」，每帧都会被吸回原格（实机验证：拖 37px 宽度一毫未动）。
        let (bx, by, bw, bh) = self.current_drag_base();
        self.drag_base_x = bx;
        self.drag_base_y = by;
        self.drag_base_w = bw;
        self.drag_base_h = bh;
        // P1-4：抓取预览 widget 的按下基准几何，供拖拽帧增量 patch（取不到则后续帧回退整篇重建）。
        if matches!(self.drag_mode.as_str(), "free" | "handle" | "resize")
            && !self.selected_path.is_empty()
        {
            self.drag_origin_rect = self
                .preview_widget_geometry(&self.selected_path)
                .map(|(x, y, w, h)| format!("{x}|{y}|{w}|{h}"))
                .unwrap_or_default();
        }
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

    /// **多选整体拖动基准**：把选中集逐件记为 `路径|x|y` 行（文档单位；属性无 px 字面量时回退渲染几何
    /// 除缩放倍率，与 [`Self::current_drag_base`] 同口径）。主选在前，供 `group_free` 首行做吸附基准。
    fn group_drag_baseline(&self, paths: &[String]) -> String {
        let vp = self.canvas_viewport();
        let factor = self.zoom_factor();
        paths
            .iter()
            .map(|p| {
                let (bx, by, _, _) = self.node_bounds(p, vp);
                let x = self.canvas.attr_px(p, "x").unwrap_or(bx / factor);
                let y = self.canvas.attr_px(p, "y").unwrap_or(by / factor);
                format!("{p}|{x}|{y}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// P1-4：取某 UI 路径节点对应预览 widget 的当前绝对几何（预览 px）。
    /// 预览树尚未注入 / 该件不在主注册表（如 FloatLayout 子件归浮层持有）返回 `None`。
    fn preview_widget_geometry(&self, ui_path: &str) -> Option<(f32, f32, f32, f32)> {
        let view_id = global_api::get_current_view_id()?;
        let path = ui_path_to_node(ui_path);
        global_api::widget_geometry_at_dsl_path(view_id, "preview_slot", &path)
    }

    /// P1-4：尝试用单节点增量更新（[`global_api::patch_widget_attrs`]）应用本帧拖拽结果。
    ///
    /// 成功返回 `true`（调用方跳过整篇 `update_region` 重建，仅刷新选中装饰层）；以下情形
    /// 返回 `false` 由调用方回退整篇重建：结构性变更（`move`/`group_free`/`marquee`）、按下时
    /// 未抓到预览控件基准几何、widget 不可寻址（不在主注册表）或 patch 拒绝。
    fn try_patch_drag_frame(&mut self) -> bool {
        let mode = self.drag_mode.as_str();
        if !matches!(mode, "free" | "handle" | "resize") {
            return false;
        }
        let Some(origin) = parse_rect_str(&self.drag_origin_rect) else {
            return false;
        };
        let base = (self.drag_base_x, self.drag_base_y, self.drag_base_w, self.drag_base_h);
        let pick = |k: &str, fb: f32| self.canvas.attr_px(&self.selected_path, k).unwrap_or(fb);
        let cur = (
            pick("x", base.0),
            pick("y", base.1),
            pick("width", base.2),
            pick("height", base.3),
        );
        let free = !self.canvas.is_layout_managed(&self.selected_path);
        let attrs = drag_patch_attrs(mode, free, origin, base, cur, self.zoom);
        if attrs.is_empty() {
            return false;
        }
        let Some(view_id) = global_api::get_current_view_id() else {
            return false;
        };
        let path = ui_path_to_node(&self.selected_path);
        let Some(wid) = global_api::widget_id_at_dsl_path(view_id, "preview_slot", &path) else {
            return false;
        };
        let pairs: Vec<(String, String)> = attrs
            .iter()
            .map(|(k, v)| (k.to_string(), format!("{}", v.round() as i64)))
            .collect();
        let refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        if !global_api::patch_widget_attrs(wid, &refs) {
            return false;
        }
        self.drag_patch_on = true;
        true
    }

    /// **B5 拖拽直操**（`MouseArea` `@mousedrag`）：对当前选中组件按增量 `dx/dy` 实时操纵。
    /// - 受序布局子件：`dx→width`、`dy→height`（改尺寸；改序请转大纲拖放）；
    /// - 自由定位（FloatLayout 子件）：`dx→x`、`dy→y`（改位置）。
    /// 微小抖动（<2px）忽略；每次应用后把起点推进到当前点，实现连续增量。
    #[callback]
    async fn on_canvas_drag(&mut self, event: &Event) {
        if !self.drag_active {
            return;
        }
        let (lx, ly) = match parse_xy(event) {
            Some(p) => p,
            None => return,
        };
        // ** 橡皮筋**：框选不依赖选中态（在空白处按下时往往一件都没选中），故它排在
        // 「选中存在性」守卫之前；且只推进当前点并重画 Overlay（文档未动，不跑下面的全量重建）。
        if self.drag_mode == "marquee" {
            self.marquee_x1 = lx;
            self.marquee_y1 = ly;
            let band = norm_rect((self.marquee_x0, self.marquee_y0), (lx, ly));
            self.sync_marquee_overlay();
            self.status = format!("框选中：{} × {}px（松手取同父兄弟）", band.2 as u32, band.3 as u32);
            return;
        }
        if self.selected_path.is_empty() {
            return;
        }
        if !self.canvas.node_exists(&self.selected_path) {
            self.drag_active = false;
            return;
        }
        // 注意：此处**不**推进 drag_start——增量始终自按下点累计，与固定基准相加后才吸附。
        let factor = self.zoom_factor();
        let dx = (lx - self.drag_start_x) / factor;
        let dy = (ly - self.drag_start_y) / factor;
        if dx.abs() < 2.0 && dy.abs() < 2.0 {
            return;
        }
        // 基准取自按下时的 `drag_base_*`（已除缩放倍率），位移按其累计后吸附归整。
        match self.drag_mode.as_str() {
            // 主体拖动（顺序布局）：按光标在父容器布局中的落点算插入下标（V 按 y / H 按 x / Grid 行主序）。
            "move" => {
                // P2-7：落点落在**别的容器**内 → 跨父 reparent（原子复合命令，整段拖拽一步撤销），
                // 同时把目标落点交给框架拖放指示层（Overlay，不吞事件；松手/取消自动清）。
                if let Some((dst, idx, new_xy, local_rect, ghost)) =
                    self.cross_reorder_target(&self.selected_path, lx, ly)
                {
                    let mut origin = (0.0f32, 0.0f32);
                    global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| origin = (ma.x, ma.y));
                    let win_rect = (origin.0 + local_rect.0, origin.1 + local_rect.1, local_rect.2, local_rect.3);
                    global_api::set_drop_indicator(
                        Some(win_rect),
                        global_api::DropIndicatorStyle { ghost, color: None },
                    );
                    if self.canvas.reparent_at(&self.selected_path, &dst, idx, new_xy) {
                        self.selected_extra.clear();
                        self.selected_path = if dst.is_empty() { format!("{idx}") } else { format!("{dst}.{idx}") };
                        let dst_tag = if dst.is_empty() {
                            self.canvas.wrapper_tag().unwrap_or_default()
                        } else {
                            self.canvas.tag_at(&dst)
                        };
                        self.status = format!("已移入 {}（第 {} 位）", dst_tag, idx + 1);
                    } else {
                        self.status = "移动中…（不能移入自身）".to_string();
                    }
                } else if let Some((target, parent_ui, cur)) = self.reorder_target(&self.selected_path, lx, ly) {
                    global_api::clear_drop_indicator();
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
                } else {
                    global_api::clear_drop_indicator();
                }
            }
            // 八向把手：只改该把手涉及的那条边（左/上/右/下），其余边逐字固定；
            // 顺序布局子件（free=false）折算成尺寸变化，只有自由定位件才真改 x/y。
            "handle" => {
                let Some(handle) = handle_by_index(self.drag_handle) else {
                    self.drag_mode = String::new();
                    return;
                };
                if !self.canvas.node_exists(&self.selected_path) {
                    return;
                }
                let vp = self.canvas_viewport();
                let guides = if self.guide_on { self.sibling_guides(vp, &self.selected_path) } else { Vec::new() };
                self.canvas.set_snap(build_snap(self.grid_on, self.guide_on, &guides));
                let free = !self.canvas.is_layout_managed(&self.selected_path);
                let base = (self.drag_base_x, self.drag_base_y, self.drag_base_w, self.drag_base_h);
                let rect = drag_rect(self.canvas.snap(), base, handle.edges(), dx, dy, HANDLE_MIN_PX, free);
                if let Some((x, y, w, h)) = self.canvas.set_rect(&self.selected_path, rect, free) {
                    if free {
                        self.sync_guide_lines(&guides, (x as f32, y as f32), vp);
                    } else {
                        global_api::clear_guide_lines();
                    }
                    self.status = if free {
                        format!("拖{}：({}, {}) {} × {}px{}", handle.label(), x, y, w, h, self.snap_note())
                    } else {
                        format!("拖{}改尺寸：{} × {}px{}", handle.label(), w, h, self.snap_note())
                    };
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
                self.sync_guide_lines(&guides, (x as f32, y as f32), vp);
                self.status = format!("改位置：({}, {})px{}", x, y, self.snap_note());
            }
            // FloatLayout 多选同父组：主选基准 + 累计位移吸附一次，整组按同一位移平移（相对间距不被各自吸附扭曲）。
            "group_free" => {
                let vp = self.canvas_viewport();
                let guides = if self.guide_on { self.sibling_guides(vp, &self.selected_path) } else { Vec::new() };
                self.canvas.set_snap(build_snap(self.grid_on, self.guide_on, &guides));
                let rows: Vec<(String, f32, f32)> = self
                    .drag_group
                    .lines()
                    .filter_map(|line| {
                        let mut parts = line.splitn(3, '|');
                        let p = parts.next()?;
                        let x = parts.next()?.parse::<f32>().ok()?;
                        let y = parts.next()?.parse::<f32>().ok()?;
                        Some((p.to_string(), x, y))
                    })
                    .collect();
                if let Some((_, bx, by)) = rows.first().cloned() {
                    let snap = self.canvas.snap().clone();
                    let sx = snap.align((bx + dx).max(0.0), &snap.pos_x);
                    let sy = snap.align((by + dy).max(0.0), &snap.pos_y);
                    self.sync_guide_lines(&guides, (sx, sy), vp);
                    let (ddx, ddy) = (sx - bx, sy - by);
                    let mut moved = 0usize;
                    for (p, x, y) in &rows {
                        if self.canvas.place_at(p, x + ddx, y + ddy).is_some() {
                            moved += 1;
                        }
                    }
                    self.status = format!(
                        "整组平移：{} 件（Δ {}, {}px，一步撤销）{}",
                        moved,
                        ddx.round() as i32,
                        ddy.round() as i32,
                        self.snap_note()
                    );
                }
            }
            _ => {}
        }
        // P1-4：拖拽帧优先走单节点增量更新（patch_widget_attrs），成功则免整篇文本重解析重建；
        // 结构变化 / 多选组 / 基准缺失或 patch 被拒时回退整篇重建。
        if self.try_patch_drag_frame() {
            self.sync_selection_decoration();
        } else {
            self.rebuild_design();
        }
    }

    /// **B5 直操收尾**（`MouseArea` `@mouseup`）：退出拖拽态，状态栏定格当前几何。
    /// ****：若刚在框选，则改走 [`Self::finish_marquee`] 落定选中集（它自带重建与状态回报）。
    #[callback]
    async fn on_canvas_release(&mut self, _event: &Event) {
        // P2-7：松手收尾——拖放指示层由框架在 DnD 收尾时自动清，这里补清 MouseArea 直拖路径的指示层。
        global_api::clear_drop_indicator();
        // P2-8：松手清除拖拽辅助线（吸附命中时由 `sync_guide_lines` 显示）。
        global_api::clear_guide_lines();
        // 收尾本次拖拽批：整段拖动的命令合并为一条撤销记录（空批/框选批不入栈）。
        self.canvas.end_batch();
        self.drag_group.clear();
        if self.drag_active {
            self.drag_active = false;
            let marquee = self.drag_mode == "marquee";
            self.drag_mode = String::new();
            self.drag_handle = -1;
            if marquee {
                self.finish_marquee();
                return;
            }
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
            // P1-4：本次拖拽走过增量 patch 路径 → 松手补一次整篇重建，使预览组件树与布局同文档收口。
            if self.drag_patch_on {
                self.drag_patch_on = false;
                self.rebuild_design();
            }
        }
    }

    /// ** 装饰层跟随滚动**（`preview_slot` 的 `@scroll`）：选中框与把手定锚在**窗口坐标**上
    /// （Overlay 不随内容滚），故必须按新滚动偏移重算几何再重注册，否则一滚框就飘在别处
    /// （同框架对「滚动即收起 Select 下拉」的处理口径）。
    /// 只重注册装饰 Overlay，**不重建预览**：`rebuild_design` 会把整篇片段重解析一次，
    /// 滚动条不该触发那种成本（渐进/惯性滚动下每帧都会进来）。
    #[callback]
    async fn on_preview_scroll(&mut self, _event: &Event) {
        if self.run_mode {
            return;
        }
        self.sync_selection_decoration();
    }

    /// 读取选中**集**某属性的当前回显值。文本类去外层引号展示；其余按原字面量。
    /// ****：多选时逐件取文本（**没写该属性的件按空串参与比较**，免得「三件只有一件写了」
    /// 却显示成一个看起来像全体的值），交 [`multi_display`] 收敛：全一致给真值、不一致给 [`MULTI_MARK`]。
    fn pe_val(&self, key: &str, string_prop: bool) -> String {
        let texts: Vec<String> = self
            .selection_set()
            .iter()
            .map(|path| self.canvas.attr_value(path, key).unwrap_or_default())
            .map(|raw| {
                let t = raw.trim();
                if string_prop { t.trim_matches('"').to_string() } else { t.to_string() }
            })
            .collect();
        multi_display(&texts, MULTI_MARK)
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
        self.pe_weight = self.pe_val("weight", false);
        self.pe_padding = self.pe_val("padding", false);
        self.pe_margin = self.pe_val("margin", false);
        self.pe_space = self.pe_val("space", false);
    }

    /// 选中集里是否含 A 通道 `Component {}` **定义块**（只读区）。
    ///
    /// 定义块不是可实例化组件：其属性是「形参声明即默认值」，把普通属性表单的值
    /// （`width`/`color` 等）写回去会污染模板本体、让所有使用处跟着变，故一律拒绝。
    fn selection_is_dsl_def(&self) -> bool {
        self.selection_set().iter().any(|p| self.canvas.tag_at(p) == "Component")
    }

    /// 把某输入框编辑后的文本写回选中节点的 `key` 属性：
    /// - **空值一律视为「不改动」并跳过**：数值类留空本就非法；文本类留空则多因在输入框里
    ///   按删除键清空、随后失焦（`@change`）误把组件文本抹掉——统一跳过可避免这种误删。
    /// - **多选占位标记也不写回**（它只是回显，不是用户要填的值）；用户真改了就批量下发整组。
    /// - 文本类：去内部引号后包一层 `".."`（保证 DSL 合法）；
    /// - 与当前值相同的件自动跳过（`@change`+`@confirm` 双触发不会重复入撤销栈）。
    fn commit_prop(&mut self, key: &str, raw: &str, string_prop: bool) {
        let paths = self.selection_set();
        if paths.is_empty() {
            return;
        }
        // 定义块只读——不写回，只给提示（避免把模板本体当普通组件改）。
        if self.selection_is_dsl_def() {
            self.status = "🔒 A 通道组件定义块只读：形参默认值请回文本编辑器修改".to_string();
            return;
        }
        if raw.trim().is_empty() || raw.trim() == MULTI_MARK {
            return;
        }
        let value = if string_prop {
            format!("\"{}\"", raw.replace('"', ""))
        } else {
            raw.trim().to_string()
        };
        // ** 批量写回**：单选时本调用退化为「改那一件」，多选则逐件走 B4（同值件不入栈）。
        let changed = self.canvas.set_attr_many(&paths, key, &value);
        if changed > 0 {
            self.rebuild_design();
            self.status = if changed == 1 {
                format!("已设置 {} = {}", key, value)
            } else {
                format!("已批量设置 {changed} 件 {key} = {value}（整批一步撤销）")
            };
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
    #[callback]
    async fn pe_weight_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("weight", &v, false);
    }
    #[callback]
    async fn pe_padding_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("padding", &v, false);
    }
    #[callback]
    async fn pe_margin_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("margin", &v, false);
    }
    #[callback]
    async fn pe_space_edit(&mut self, e: &Event) {
        let v = e.text();
        self.commit_prop("space", &v, false);
    }

    /// 删除选中节点（从其父列表移除），重建预览/对象树。
    #[callback]
    async fn delete_selected(&mut self) {
        self.do_delete_selected();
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
        self.pick_enabled = intercept;
        global_api::with_widget_by_id::<MouseArea, _>("canvas_pick", |ma| {
            ma.enabled = intercept;
        });
        if self.run_mode {
            self.drag_active = false;
            // 进运行态前收尾任何未结束的拖拽批，丢弃多选拖动基准。
            self.canvas.end_batch();
            self.drag_group.clear();
            self.run_btn_text = "退出预览".to_string();
            self.run_icon = "assets/image/stop.png".to_string();
            self.status = "运行预览：控件可交互（悬停/按下/点击态试穿）。再点退出。".to_string();
        } else {
            self.run_btn_text = "运行预览".to_string();
            self.run_icon = "assets/image/run.png".to_string();
            self.status = "编辑模式：画布取点/拖拽直操已恢复。".to_string();
        }
        // 装饰层与橡皮筋随模式即时收放：进运行态时 [`Self::selection_decoration`] 返回空表→注销，
        // 免得预览交互时头上还挂着编辑态的选中框；进行中的框选也一并丢弃（松手事件在运行态不再派发）。
        self.marquee_active = false;
        self.sync_marquee_overlay();
        self.sync_selection_decoration();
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
    use huiyu_gui::core::component::widget::widget_trait::{
        DRAG_GHOST_OVERLAY_ID, DROP_INDICATOR_OVERLAY_ID, GUIDE_LINES_OVERLAY_ID,
    };

    /// 装饰层 / 橡皮筋 Overlay id 不得与框架保留 id 撞号：
    /// 早前 `DECO_SOURCE_ID = u64::MAX` 与拖拽幽灵层同号，拖组件松手时框架注销
    /// `DRAG_GHOST_OVERLAY_ID` 连带抹掉选中框，画布上看不到任何框选装饰。
    #[test]
    fn deco_overlay_ids_do_not_collide_with_framework_reserved_ids() {
        let reserved = [DRAG_GHOST_OVERLAY_ID, DROP_INDICATOR_OVERLAY_ID, GUIDE_LINES_OVERLAY_ID];
        for id in [DECO_SOURCE_ID, MARQUEE_SOURCE_ID] {
            assert!(!reserved.contains(&id), "designer overlay id {id} collides with framework reserved id");
        }
        assert_ne!(DECO_SOURCE_ID, MARQUEE_SOURCE_ID);
    }

    /// P1-4 门禁：增量 patch 属性清单——自由定位只改 x/y、以按下预览几何为基准叠加缩放增量；
    /// 把手/尺寸只改宽高（自由件把手连带 x/y）；索引路径以外的模式给出空表（回退整篇重建）。
    #[test]
    fn p1_4_drag_patch_attrs_axes_and_scaled_delta() {
        let origin = (116.0, 132.0, 120.0, 40.0);
        let base = (0.0, 0.0, 100.0, 40.0);
        let new = (50.0, 20.0, 140.0, 60.0);
        // 100%：位移直接相加
        let free = drag_patch_attrs("free", true, origin, base, new, 100);
        assert_eq!(free, vec![("x", 166.0), ("y", 152.0)]);
        // 150%：增量按预览缩放口径换算（round）
        let scaled = drag_patch_attrs("free", true, origin, base, new, 150);
        assert_eq!(scaled, vec![("x", 191.0), ("y", 162.0)]);
        // resize（顺序布局子件）：只改宽高，不写 x/y
        let resize = drag_patch_attrs("resize", false, origin, base, new, 100);
        assert_eq!(resize, vec![("width", 160.0), ("height", 60.0)]);
        // handle 自由件：宽高 + x/y 四项；handle 顺序布局件：只宽高
        assert_eq!(drag_patch_attrs("handle", true, origin, base, new, 100).len(), 4);
        assert_eq!(drag_patch_attrs("handle", false, origin, base, new, 100), vec![("width", 160.0), ("height", 60.0)]);
        // 结构性模式（move / marquee / group_free）不产生 patch 属性
        assert!(drag_patch_attrs("move", false, origin, base, new, 100).is_empty());
        assert!(drag_patch_attrs("marquee", false, origin, base, new, 100).is_empty());
    }

    /// P1-4 门禁：基准几何字符串往返与缩放 px 取整边界（非零至少 1px，同 `scale_fragment_px`）。
    #[test]
    fn p1_4_rect_str_and_scaled_px_rules() {
        let r = (12.5f32, 0.0, 120.0, 40.0);
        let s = format!("{}|{}|{}|{}", r.0, r.1, r.2, r.3);
        assert_eq!(parse_rect_str(&s), Some(r));
        assert_eq!(parse_rect_str(""), None);
        assert_eq!(parse_rect_str("1|2|3"), None);
        // 恒等倍率取整原值；非零缩放四舍五入且至少 1px
        assert_eq!(preview_px(37.4, 100), 37.0);
        assert_eq!(preview_px(37.0, 150), 56.0);
        assert_eq!(preview_px(1.0, 50), 1.0);
        assert_eq!(preview_px(0.0, 150), 0.0);
    }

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
        const { assert!(GUIDE_TOL > 0.0 && GUIDE_TOL * 2.0 < GRID_PX); }
        // 绝对落位吸附内核（canvas::snap_to_grid）就近取格，正负对称、关闭时原值放行
        assert_eq!(snap_to_grid(37.0, GRID_PX), 48.0);
        assert_eq!(snap_to_grid(30.0, GRID_PX), 24.0);
        assert_eq!(snap_to_grid(44.0, GRID_PX), 48.0);
        assert_eq!(snap_to_grid(37.0, 0.0), 37.0);
    }

    /// ** 门禁**：撤销/重做按钮的两态（底色点亮/压暗 + 气泡文案）。
    /// 图标按钮无文字，可用态全靠这两路信号表达，错一档就是「看上去能点、点了 no-op」。
    #[test]
    fn history_button_states_reflect_stack() {
        assert_eq!(history_bg(true), HISTORY_BG_READY);
        assert_eq!(history_bg(false), HISTORY_BG_IDLE);
        assert_ne!(history_bg(true), history_bg(false));
        // 有历史：气泡给出快捷键（与 on_designer_key 里匹配的编码一致）
        assert_eq!(history_text(true, "撤销", "Ctrl+Z"), "撤销（Ctrl+Z）");
        assert_eq!(history_text(true, "重做", "Ctrl+Y"), "重做（Ctrl+Y）");
        // 空栈：如实说暂无，不能仍写「撤销」让用户反复点空栈
        assert_eq!(history_text(false, "撤销", "Ctrl+Z"), "暂无可撤销的操作");
        assert_eq!(history_text(false, "重做", "Ctrl+Y"), "暂无可重做的操作");
    }

    /// ** 门禁**：键盘循环选中的成环、起点点位与异常输入。
    #[test]
    fn cycle_select_wraps_and_starts_from_edges() {
        let rows: Vec<String> = ["0", "1", "2"].iter().map(|s| s.to_string()).collect();
        // 正向逐个推，末位回首位
        assert_eq!(cycle_select(&rows, "0", true).as_deref(), Some("1"));
        assert_eq!(cycle_select(&rows, "1", true).as_deref(), Some("2"));
        assert_eq!(cycle_select(&rows, "2", true).as_deref(), Some("0"));
        // 反向逐个退，首位回末位
        assert_eq!(cycle_select(&rows, "1", false).as_deref(), Some("0"));
        assert_eq!(cycle_select(&rows, "0", false).as_deref(), Some("2"));
        // 未选中（空串）：Tab 从首项起、Shift+Tab 从末项起
        assert_eq!(cycle_select(&rows, "", true).as_deref(), Some("0"));
        assert_eq!(cycle_select(&rows, "", false).as_deref(), Some("2"));
        // 选中项已被删除（不在表内）：同样从两端起步，不报错
        assert_eq!(cycle_select(&rows, "7", true).as_deref(), Some("0"));
        // 单元素：正反都停在自身
        assert_eq!(cycle_select(&rows[..1], "0", true).as_deref(), Some("0"));
        assert_eq!(cycle_select(&rows[..1], "0", false).as_deref(), Some("0"));
        // 空画布：无候选
        assert_eq!(cycle_select(&[], "", true), None);
    }

    /// ** 门禁**：循环序 = 对象树的深度优先展平序（嵌套子件要能 Tab 到，与右树可见序一致）。
    #[test]
    fn collect_tree_ids_is_depth_first_and_skips_empty_id() {
        let leaf = |id: &str| DesignTreeNode {
            id: id.to_string(),
            name: id.to_string(),
            children: Vec::new(),
        };
        let branch = DesignTreeNode {
            id: "0".to_string(),
            name: "VLayout".to_string(),
            children: vec![leaf("0.0"), leaf("0.1")],
        };
        // 先序：父件在前、其子件紧跟；空 id 行（无路径的占位壳）跳过但不下断遍历
        let rows = vec![
            DesignTreeNode { id: String::new(), name: "placeholder".to_string(), children: vec![leaf("1")] },
            branch,
            leaf("2"),
        ];
        let ids = collect_tree_ids(&rows);
        assert_eq!(ids, vec!["1".to_string(), "0".to_string(), "0.0".to_string(), "0.1".to_string(), "2".to_string()]);
        // 套上 cycle_select：从顶层容器 Tab 一步应进其第一个子件
        assert_eq!(cycle_select(&ids, "0", true).as_deref(), Some("0.0"));
        // 实际画布：flatten() 从包裹层的**子级**起展平，不产出包裹层自身行
        let canvas = DesignCanvas::with_seed("Label { text: \"a\" }\nButton { text: \"b\" }\n");
        let rows = canvas.flatten();
        let flat = collect_tree_ids(&rows);
        assert!(!flat.iter().any(|id| id.is_empty()), "循环序不应含空 id");
        assert_eq!(flat, vec!["0".to_string(), "1".to_string()], "顶层两件套的循环序即其点分路径");
        assert_eq!(cycle_select(&flat, "1", true).as_deref(), Some("0"), "Tab 跨过末位应回到首位");
        // 嵌套：容器与其子件在同一循环序里（先序），Tab 能逐层走进容器内部
        let nested = DesignCanvas::with_seed("VLayout {\n    Label { text: \"a\" }\n}\n");
        assert_eq!(collect_tree_ids(&nested.flatten()), vec!["0".to_string(), "0.0".to_string()]);
    }

    /// ** 门禁**：控件库过滤——大小写不敏感、中文名/英文标签双路命中、空关键字回全表、
    /// 无匹配给空表（而非默默给全表），且结果**保持源表顺序**（拖拽索引不能跳位）。
    ///
    /// ** 同步口径**：源表不再是内置静态 `design::PALETTE`，而是 [`design::palette_items`]
    ///（= 内置 + catalog 第二来源）。同 crate 的 C2 门禁会往全局注册表播一个自定义组件，
    /// 故本测的期望值一律从「现取的源表」推导、并把内置段单独圈出来断言（否则同进
    /// 一个二进制并行跑的用例之间会互干扰、结果取决于调度顺序）。
    #[test]
    fn palette_filter_matches_label_and_tag_and_keeps_source_order() {
        let source = design::palette_items();
        let total = source.len();
        let builtin = source.iter().filter(|p| !design::is_custom_tag(&p.tag)).count();
        assert!(builtin > 40 && total >= builtin, "控件库应含内置数十项（catalog 派生），got {total}");
        // 空关键字 / 仅空白 = 全表（搜索框清空即恢复）
        assert_eq!(palette_matching("").len(), total);
        assert_eq!(palette_matching("   ").len(), total);
        // 英文标签命中且大小写不敏感：`button` / `BUTTON` 同一结果；
        // 「只命中 Button」这一条只对**内置段**断言（自定义段由应用侧取名，可能含 button）。
        let lower: Vec<String> = palette_matching("button").iter().map(|p| p.tag.clone()).collect();
        let upper: Vec<String> = palette_matching("BUTTON").iter().map(|p| p.tag.clone()).collect();
        assert_eq!(lower, upper, "大小写应不敏感");
        let builtin_button: Vec<String> = lower.iter().filter(|t| !design::is_custom_tag(t.as_str())).cloned().collect();
        assert_eq!(builtin_button, vec!["Button".to_string()], "内置段 button 应只命中 Button：{lower:?}");
        // 中文路同样生效，且**能扫到英文关键字看不到的项**：「按钮」命中的是
        // Button + SpeedDial（后者显示名「悬浮按钮」），而 `button` 只能扫到前者。
        let by_label: Vec<String> = palette_matching("按钮")
            .iter()
            .filter(|p| !design::is_custom_tag(&p.tag))
            .map(|p| p.tag.clone())
            .collect();
        assert_eq!(by_label, vec!["Button".to_string(), "SpeedDial".to_string()], "内置段中文过滤应同时扫出悬浮按钮");
        // 中文词一关键字可扫到整类：「布局」命中全部 *Layout（不依赖标签里含中文）
        let layouts = palette_matching("布局");
        assert!(
            layouts.iter().filter(|p| !design::is_custom_tag(&p.tag)).all(|p| p.tag.ends_with("Layout")),
            "内置布局类不应混入非布局件"
        );
        assert!(layouts.len() >= 6, "布局类至少应有六个，got {}", layouts.len());
        // 无匹配：给空表（不是全表），否则表现为「搜什么都还在」
        assert!(palette_matching("zzz-不存在-的控件").is_empty());
        // 顺序与源表一致（过滤只做减法、不重排）——期望值从同一源表推导，含  追加段
        let kept = palette_matching("L");
        let expected: Vec<String> = source
            .iter()
            .filter(|it| it.value.to_lowercase().contains("l") || it.tag.to_lowercase().contains("l"))
            .map(|it| it.tag.clone())
            .collect();
        let got: Vec<String> = kept.iter().map(|p| p.tag.clone()).collect();
        assert_eq!(got, expected, "过滤应保持 palette_items 原分类顺序（内置在前、自定义在后）");
        // 保留的显示名与标签一一对应（拖入时靠 tag，展示靠 value）
        let item = &palette_matching("Label")[0];
        assert!(item.value.contains("Label") && item.tag == "Label", "{item:?}");
    }

    /// ** 门禁**：8 向把手命中——八方各命中自己的中心、半径外不命中、
    /// 小尺寸组件角/边命中窗重叠时**角优先**、下标往返无损（`drag_handle` 字段靠它取回朝向）。
    #[test]
    fn handle_hit_covers_eight_directions_and_prefers_corners() {
        let rect = (100.0f32, 100.0, 200.0, 100.0); // Nw(100,100) Se(300,200)，中心 (200,150)
        let cases = [
            (Handle::Nw, 100.0, 100.0),
            (Handle::N, 200.0, 100.0),
            (Handle::Ne, 300.0, 100.0),
            (Handle::E, 300.0, 150.0),
            (Handle::Se, 300.0, 200.0),
            (Handle::S, 200.0, 200.0),
            (Handle::Sw, 100.0, 200.0),
            (Handle::W, 100.0, 150.0),
        ];
        for (want, cx, cy) in cases {
            assert_eq!(handle_at(rect, cx, cy, HANDLE_HIT_PX), Some(want), "{want:?} 中心应命中");
            // 刚好在半径上仍算命中（命中窗是个方形，不靠开根号的圆判定）
            assert_eq!(handle_at(rect, cx + HANDLE_HIT_PX, cy, HANDLE_HIT_PX), Some(want));
            // 越出半径即放行给下面的组件（不能出现「离把手很远仍被当成拖把手」）
            assert_eq!(handle_at(rect, cx + HANDLE_HIT_PX + 2.0, cy, HANDLE_HIT_PX), None);
        }
        // 矩形中心（既不在角也不在边中点）→ 未命中，走主体拖动
        assert_eq!(handle_at(rect, 200.0, 150.0, HANDLE_HIT_PX), None);
        // 角优先：8px 小方块上 (2,0) 同时落在 Nw 与 N 的命中窗里 → 取表序在前的角
        assert_eq!(handle_at((0.0, 0.0, 8.0, 8.0), 2.0, 0.0, HANDLE_HIT_PX), Some(Handle::Nw));
        // 下标往返：每个把手都能经 `drag_handle`(i32) 取回（`#[view]` 宏不允许 Option<枚举> 作字段）
        for (want, _, _) in HANDLES {
            assert_eq!(handle_by_index(handle_index(want)), Some(want));
        }
        assert_eq!(handle_by_index(-1), None);
        assert_eq!(handle_by_index(8), None);
        assert_eq!(handle_by_index(i32::MAX), None);
        // 8 个朝向都有状态栏文案且都至少涉及一条边（漏一个就会拖了没反应或显示成空串）
        for (h, _, _) in HANDLES {
            assert!(!h.label().is_empty());
            let e = h.edges();
            assert!(e.0 || e.1 || e.2 || e.3, "{h:?} 必须涉及至少一条边");
        }
    }

    /// ** 门禁**：装饰层几何——片段坐标 → 窗口坐标的平移（含竖直滚动偏移）、框裁到视口、
    /// 滚出视口的把手不再画（也就不命中）、整体滚出/零面积 → `None`。
    #[test]
    fn decoration_geometry_maps_scroll_and_clips_viewport() {
        let node = (10.0f32, 20.0, 100.0, 50.0); // 片段坐标：右下角落在 (110, 70)
        let origin = (200.0f32, 300.0); // canvas_pick 覆盖层的窗口左上角
        let vp = (400.0f32, 300.0); // 视口：x 200..600、y 300..600
        // 未滚动：框 = 片段矩形平移到窗口坐标；8 个把手全落在 (210,320)-(310,370) 内 → 全可见
        let (frame, handles) = decoration_geometry(node, origin, 0.0, vp).expect("未滚动时应产出装饰层");
        assert_eq!(frame, (210.0, 320.0, 100.0, 50.0));
        assert_eq!(handles.len(), HANDLES.len());
        // 下滚 25px：内容上移、框顶被视口裁掉 → 顶边三个把手滚出（不画也不命中），底边留下
        let (frame, handles) = decoration_geometry(node, origin, 25.0, vp).expect("部分可见时应产出装饰层");
        assert_eq!(frame, (210.0, 300.0, 100.0, 45.0));
        assert_eq!(handles.len(), 5, "只剩左/右中点与底部三个：{:?}", handles.iter().map(|h| h.0).collect::<Vec<_>>());
        assert!(!handles.iter().any(|(h, _, _)| matches!(*h, Handle::Nw | Handle::N | Handle::Ne)), "滚出的顶边把手不应参与绘制");
        // 整块滚到视口上方 → None（调用侧据此注销装饰层，不留一个拖不动的空框）
        assert_eq!(decoration_geometry(node, origin, 400.0, vp), None);
        // 零面积（未布局/隐藏件）→ None
        assert_eq!(decoration_geometry((10.0, 20.0, 0.0, 40.0), origin, 0.0, vp), None);
    }

    /// ** 门禁**：多选回显收敛——全一致给真值、任一不同给占位、空集合给空串。
    /// 「有一件没写该属性」算不一致（不能拿剩下那件的值假装成全体），否则用户看不见却已被改。
    #[test]
    fn multi_display_collapses_divergent_values() {
        assert_eq!(multi_display(&[], MULTI_MARK), "");
        assert_eq!(multi_display(&["100px".to_string()], MULTI_MARK), "100px");
        assert_eq!(
            multi_display(&["100px".to_string(), "100px".to_string(), "100px".to_string()], MULTI_MARK),
            "100px",
            "全一致应给真值"
        );
        assert_eq!(multi_display(&["100px".to_string(), String::new()], MULTI_MARK), MULTI_MARK, "有一件没写也算不一致");
        assert_eq!(multi_display(&[String::new(), String::new()], MULTI_MARK), "", "全都没写就是空回显");
    }

    /// ** 门禁**：路径父关系与框选展开——同父判定只看末段之前的前缀（跨层不许成组），
    /// [`marquee_paths`] 展开出的一组路径必须两两同父（[`DesignerView::selection_set`] 的收敛就钉在这条不变量上）。
    #[test]
    fn marquee_paths_expand_and_same_parent_gates_group() {
        assert_eq!(parent_prefix("0"), "");
        assert_eq!(parent_prefix("1.2"), "1");
        assert_eq!(parent_prefix("0.1.2"), "0.1");
        assert!(same_parent("0.1", "0.2"));
        assert!(same_parent("0", "1"), "画布根下的顶层件互为兄弟");
        assert!(same_parent("0.1", "0.10"), "同为 0 的子件，下标位数不影响同父");
        assert!(!same_parent("0", "1.0"), "跨层不成组");
        assert!(!same_parent("0.1.2", "0.2"), "不同容器下的件不成组");

        assert_eq!(marquee_paths("", &[0, 2]), vec!["0".to_string(), "2".to_string()]);
        assert_eq!(marquee_paths("1", &[0, 2]), vec!["1.0".to_string(), "1.2".to_string()]);
        assert_eq!(marquee_paths("0.1", &[3]), vec!["0.1.3".to_string()]);
        let group = marquee_paths("1", &[0, 2, 3]);
        assert!(group.iter().all(|p| same_parent(p, &group[0])), "展开出的一组必须两两同父");
        // **Ctrl+A 全选**用的就是这一条展开（parent 空串 = 画布根）：顶层件两两同父，才能成一组
        let all = marquee_paths("", &[0, 1, 2]);
        assert_eq!(all, vec!["0".to_string(), "1".to_string(), "2".to_string()]);
        assert!(all.iter().all(|p| same_parent(p, "0")), "顶层件应全部算同父（画布根）");
    }

    /// 把菜单里 `shortcut: "Ctrl+S"` 这类**提示文本**归一成 [`DesignerView::on_designer_key`] 匹配的
    /// 按键编码（框架 `combo_key_label` 口径：前缀顺序 Ctrl+Shift+Alt+、基础键字母小写、
    /// 功能键/符号固定名原样）。提示是给人看的，修饰键顺序与大小写都可能写歪
    /// （`Ctrl+Shift+S` 与 `Shift+Ctrl+S` 是同一个键），而按键分支匹配的是框架产出的规范串——
    /// 接线核对靠它把两侧对上。不含 `+` 的单段提示（`F5`/`Delete`）原样返回；
    /// 末段为空（`Ctrl++`，即需 Shift 的加号）时基础键取 `+`。
    fn combo_from_hint(hint: &str) -> String {
        let hint = hint.trim();
        let Some(at) = hint.rfind('+') else {
            return hint.to_string();
        };
        let base = match &hint[at + 1..] {
            "" => "+",
            b => b,
        };
        let mods = hint[..at].to_lowercase();
        let mut out = String::new();
        if mods.contains("ctrl") {
            out.push_str("Ctrl+");
        }
        if mods.contains("shift") {
            out.push_str("Shift+");
        }
        if mods.contains("alt") {
            out.push_str("Alt+");
        }
        // 与框架 `ShortcutKey::canonical()` 对齐：字母键小写、F<n> 功能键固定大写 F。
        // 若把 "Ctrl+F5" 折成 "Ctrl+f5"，门禁会误判「已绑定」，实机却永远接不到该快捷键。
        let canonical_base = if base.starts_with('F')
            && base.len() > 1
            && base[1..].chars().all(|c| c.is_ascii_digit()) {
                base.to_string()
            } else {
                base.to_lowercase()
            };
        out.push_str(&canonical_base);
        out
    }

    /// **门禁**：菜单里承诺过的每个 `shortcut:` 提示都必须在所属视图的按键入口里有分支。
    ///
    /// `MenuItem { shortcut: "Ctrl+S" }` 只是渲染在菜单行尾的**提示文本**，框架不据它注册按键；
    /// 真按键由各视图根容器 `@globalkeydown` 的 match 分支处理。两侧不同步时编译与既有
    /// 测试都不响，只在实机表现为「菜单写着 Ctrl+S，按下去没反应」——本测把这类缺口提前钉住。
    ///
    /// 欢迎页 `welcome.ui` **已纳入**（先前因提示项全指向占位 `on_menu_todo` 而排除；现占位项
    /// 一律 `enabled: false` 并去掉 `shortcut`，仅 5 个真实项保留提示，由 `on_welcome_key` 接键）。
    #[test]
    fn menu_shortcut_hints_are_all_bound_in_key_handlers() {
        // 归一化本身的边界
        assert_eq!(combo_from_hint("Ctrl+S"), "Ctrl+s");
        assert_eq!(combo_from_hint("Shift+Ctrl+S"), "Ctrl+Shift+s", "修饰键按框架口径重排为 Ctrl+Shift+…、不丢弃任何一个");
        assert_eq!(combo_from_hint("Ctrl+Shift+Z"), "Ctrl+Shift+z");
        assert_eq!(combo_from_hint("F5"), "F5", "单段功能键原样返回");
        assert_eq!(combo_from_hint("Ctrl+F5"), "Ctrl+F5", "组合功能键大小写须与 ShortcutKey::canonical() 一致");
        assert_eq!(combo_from_hint("Ctrl++"), "Ctrl++", "末段为空时基础键取加号");
        assert_eq!(combo_from_hint(""), "");

        // (DSL、视图源码、已承诺条数)：条数锁死是为了「新增菜单项忘了接键盘」先在这条上响。
        // designer.ui 那 16 = MenuBar 的 10 项 + 画布右键菜单的 6 项（两者都是行尾提示、都靠本视图接键）。
        // 简约版 welcome.ui 无菜单栏与快捷键提示（0 条），快捷键仍由 on_welcome_key 直接响应。
        let cases: [(&str, &str, usize); 3] = [
            ("designer.ui", include_str!("designer.rs"), 16),
            ("main.ui", include_str!("workbench.rs"), 13),
            ("welcome.ui", include_str!("welcome.rs"), 0),
        ];
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui/");
        for (file, source, promised) in cases {
            let path = dir.to_owned() + file;
            let ui = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读 {path}: {e}"));
            let mut hints: Vec<String> = Vec::new();
            for line in ui.lines().filter(|line| !line.trim_start().starts_with('#')) {
                // 只取 `shortcut: "…"` 引号里那一段（行里后面还有 @click 的引号串，故再切一刀）
                let Some(rest) = line.split("shortcut: \"").nth(1) else { continue };
                let Some(hint) = rest.split('"').next().filter(|s| !s.is_empty()) else { continue };
                hints.push(hint.to_string());
            }
            assert_eq!(hints.len(), promised, "{file} 的快捷键提示条数与预期不符，got {hints:?}");
            let missing: Vec<String> = hints
                .iter()
                .map(|hint| combo_from_hint(hint))
                // 分支形态有三种：`"x" =>`（无守卫）、`"x" if`（带焦点守卫）、`"x" |`（多编码合一支）
                .filter(|combo| {
                    ![
                        " =>",
                        " if",
                        " |",
                    ]
                    .iter()
                    .any(|sfx| source.contains(&format!("\"{combo}\"{sfx}")))
                })
                .collect();
            assert!(missing.is_empty(), "{file} 里承诺的快捷键在视图侧没有对应按键分支：{missing:?}");
        }
    }

    /// **门禁**（简约版）：欢迎页已移除全部占位菜单项与禁用项，只保留真实入口；
    /// 视图侧不得再对用户摆出「点了却像能用」的占位状态文案。
    #[test]
    fn welcome_placeholder_items_are_disabled_and_no_placeholder_wording() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui/");
        let ui = std::fs::read_to_string(dir.to_owned() + "welcome.ui").expect("读 welcome.ui");
        let todo_lines: Vec<&str> = ui
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter(|line| line.contains("@click: \"on_menu_todo\"") || line.contains("enabled: false"))
            .collect();
        assert!(todo_lines.is_empty(), "简约欢迎页不应残留占位或禁用菜单项：{todo_lines:?}");

        let home = std::fs::read_to_string(dir.to_owned() + "pages/home.ui").expect("读 pages/home.ui");
        assert!(!home.contains("后续接入"), "对用户可见的占位话术不应出现在欢迎页导航");
        let source = include_str!("welcome.rs");
        assert!(
            !source.contains("后续接入在线文档"),
            "视图侧不应残留「后续接入在线文档」占位状态文案"
        );
        // 占位回调只写 debug，不再改状态栏（让用户以为操作成功了）。
        let todo_body = source
            .split("async fn on_menu_todo")
            .nth(1)
            .expect("缺 on_menu_todo 兜底回调")
            .split('}')
            .next()
            .unwrap_or("");
        assert!(!todo_body.contains("home_status"), "占位回调不应改用户可见状态栏");
    }

    /// 从 .ui 文本里判断某回调名是否真被挂上了 `@click`（DSL↔视图接线核对用）。
    fn dsl_click_bound(ui_text: &str, handler: &str) -> bool {
        ui_text.contains(&format!("@click: \"{handler}\""))
    }

    /// 抽取 `.ui` 里所有 `ContextMenuItem { label: "…" }` 的标签文本（跳过 `#` 注释行；
    /// 分割线行 `ContextMenuSeparator { }` 无 label、自然不入选）。
    fn dsl_context_menu_labels(ui: &str) -> Vec<String> {
        ui.lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter(|line| line.contains("ContextMenuItem"))
            .filter_map(|line| {
                let rest = line.split("label: \"").nth(1)?;
                let label = rest.split('"').next()?;
                (!label.is_empty()).then(|| label.to_string())
            })
            .collect()
    }

    /// **门禁**：`.ui` 里声明的每个右键菜单项都必须在所属视图的 `@select` 回调里有分发分支。
    ///
    /// 菜单项的 label 是运行期**唯一**的分发凭据（`@select` 声明在菜单级、逐项不能各挂回调，
    /// 事件也只携 `value = label`），DSL 与视图两侧不逐字匹配时编译不响、只在实机表现为
    /// 「菜单里那一项点了没反应」。本测把这类缺口钉住（与快捷键提示那条同口径）。
    ///
    /// 两侧都数一遍：文本侧负责「标签写没写进分发」，CST 侧负责「DSL 结构没垮」——花括号
    /// 一旦失衡，解析器会把整棵菜单子树吞成断掉的树，按行数 label 照样绿、实机却少项。
    #[test]
    fn context_menu_items_are_all_dispatched_in_select_callbacks() {
        // (DSL、视图源码、菜单 name、叶子项数、分割线数)：designer = canvas_ctx，main = editor_tab_menu
        let cases: [(&str, &str, &str, usize, usize); 2] = [
            ("designer.ui", include_str!("designer.rs"), "canvas_ctx", 9, 2),
            ("main.ui", include_str!("workbench.rs"), "editor_tab_menu", 7, 3),
        ];
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui/");
        for (file, source, menu, items, separators) in cases {
            let path = dir.to_owned() + file;
            let ui = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读 {path}: {e}"));
            let labels = dsl_context_menu_labels(&ui);
            assert_eq!(labels.len(), items, "{file} 的 {menu} 菜单项条数与预期不符，got {labels:?}");
            // CST 侧：行数（含分割线）与叶子标签序列都要与文本侧一致。
            let rows = dsl_context_menu_rows(&ui, menu);
            assert_eq!(rows.len(), items + separators, "{file} 的 {menu} 菜单行数与预期不符，got {rows:?}");
            let parsed: Vec<String> = rows.into_iter().filter(|(_, separator)| !separator).map(|(label, _)| label).collect();
            assert_eq!(parsed, labels, "{file} 的 {menu}：CST 解出的标签与文本侧不一致");
            // 分发分支只认 `"标签" =>` 这一种形态（match 臂左侧）；两侧逐字比对、不做 trim。
            let missing: Vec<&String> = labels.iter().filter(|label| !source.contains(&format!("\"{label}\" =>"))).collect();
            assert!(missing.is_empty(), "{file} 声明的菜单项在视图侧没有分发分支：{missing:?}");
        }
    }

    /// 在 CST 里按 `name` 找 ContextMenu 节点（菜单现声明在 Window 根部，仍递归找以防将来挂位）。
    fn dsl_find_context_menu<'a>(node: &'a huiyu_gui::huiyu_gui_ui::tree::ast::UiNode, name: &str) -> Option<&'a huiyu_gui::huiyu_gui_ui::tree::ast::UiNode> {
        let hit = node.tag_name() == "ContextMenu"
            && node.find_attr("name").map(|attr| attr.value_text().trim().trim_matches('"') == name).unwrap_or(false);
        if hit {
            return Some(node);
        }
        node.children().into_iter().find_map(|child| dsl_find_context_menu(child, name))
    }

    /// 以**解析器视角**数菜单行，返回 (标签, 是否分割线)；菜单不存在或进了不认识的子标签直接 panic。
    fn dsl_context_menu_rows(ui: &str, name: &str) -> Vec<(String, bool)> {
        use huiyu_gui::huiyu_gui_ui::tree::ast::UiDocument;
        let doc = UiDocument::parse(ui);
        let menu = doc
            .roots
            .iter()
            .find_map(|root| dsl_find_context_menu(root, name))
            .unwrap_or_else(|| panic!("{name} 菜单在 AST 里找不到（DSL 结构失衡？）"));
        menu.children()
            .into_iter()
            .map(|child| match child.tag_name() {
                "ContextMenuSeparator" => (String::new(), true),
                "ContextMenuItem" => (
                    child.find_attr("label").map(|attr| attr.value_text().trim().trim_matches('"').to_string()).unwrap_or_default(),
                    false,
                ),
                other => panic!("{name} 里出现了框架不认的子标签 {other}"),
            })
            .collect()
    }

    /// ** 门禁**：对齐/分布的十个动作在 **DSL 与视图两侧都接得上**——DSL 里写了
    /// `@click: "名字"` 而视图侧没有同名 `#[callback]` 方法时，编译与既有测试都不会响，
    /// 只在运行期刷 `Unhandled callback`（实机表现为「点了没反应」），故在此钉住两侧一致。
    /// 顺带核对六个工具条按钮都真绑了 `enabled: {{align_enabled}}`（漏绑就是「永远能点」）。
    #[test]
    fn s3_align_actions_are_wired_on_both_dsl_and_view_side() {
        use huiyu_gui::huiyu_gui_ui::tree::ast::UiDocument;
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui/");
        let outer = std::fs::read_to_string(dir.to_owned() + "designer.ui").expect("读 assets/ui/designer.ui");
        let page = std::fs::read_to_string(dir.to_owned() + "pages/designer.ui").expect("读 pages/designer.ui");
        let source = include_str!("designer.rs");

        // 两份 DSL 都应是「单一根节点」的可解析文档（花括号失衡会被解析器吞成断掉的树）。
        assert_eq!(UiDocument::parse(&outer).root_count(), 1, "designer.ui 应为单根 Window");
        assert_eq!(UiDocument::parse(&page).root_count(), 1, "pages/designer.ui 应为单根 HLayout");

        for name in [
            "align_left",
            "align_hcenter",
            "align_right",
            "align_top",
            "align_vcenter",
            "align_bottom",
            "distribute_horizontal",
            "distribute_vertical",
            "unify_width",
            "unify_height",
        ] {
            assert!(
                dsl_click_bound(&outer, name) || dsl_click_bound(&page, name),
                "DSL 里没有 {name} 的 @click 入口（工具条与菜单两处都没挂）"
            );
            assert!(
                source.contains(&format!("async fn {name}(&mut self)")),
                "视图侧缺 {name} 回调：运行期会刷 Unhandled callback"
            );
        }
        // 工具条那一排六个按钮都挂置灰绑定；不够两件时点了也只回报、不碰文档。
        // 只数**非注释行**：说明文字里也会引用这个绑定，整篇计数会把注释算进来（多出的那一次就是注释）。
        let bound = page
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter(|line| line.contains("enabled: {{align_enabled}}"))
            .count();
        assert_eq!(bound, 6, "六个对齐按钮都应绑 align_enabled");
        assert!(source.contains("pub align_enabled: bool,"), "视图字段 align_enabled 漏写");
        assert!(source.contains("self.align_enabled = picked.len() >= 2;"), "置灰态应由选中集件数驱动");
    }
}
