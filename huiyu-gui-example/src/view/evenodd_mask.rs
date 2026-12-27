//! 奇偶填充蒙版示例（Even-Odd Fill Mask）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/evenodd_mask`）。整屏画面均在**单个全屏 Canvas**
//! 内用绘图原语生成：一层「模拟工作台」场景（标题 + 彩色数据卡片 + 迷你柱状图），再叠加一层
//! 「压暗 + 聚光灯镂空」蒙版。
//!
//! 蒙版核心即上一轮为 Canvas 补全的**奇偶填充（even-odd fill rule）**能力：
//! [`Canvas::fill_contours`] 把「外框矩形轮廓」与「内部镂空矩形轮廓」作为两条子轮廓合并为单个路径，
//! 以 `even_odd = true` 填充——外框与内轮廓之间判定为奇→填充压暗，内轮廓区域判定为偶→留空，
//! 于是形成一处只透出底层场景的「聚光灯」高亮窗口（Android MaskView / SVG mask 同款效果）。
//!
//! 绘制驱动（View 实例驻留于主注册表，非 update_region 片段）：
//! - 首帧：`on_render`（`present()` 之后回调）整画布重绘一次并投递 `Application::request_redraw` 刷到屏幕；
//! - 交互：底部按钮/画布事件经 `WidgetFactory::update_all_canvases` 命中 `mask_canvas` 重排图元，
//!   该 API 会把本视图登记为需全量渲染，回调结束后框架**自动**的 `render_dirty_window` 即清屏重画，
//!   **无需**再手动 `request_redraw`；框选拖拽走 `update_all_canvases_incremental` + `damage_rects` 增量局部刷新。
//! - 尺寸变化：`on_update` 比对画布宽高，变化时按新尺寸重排并投递一次重绘。
//!   按钮文案与状态文本经 `{{}}` 属性绑定（回调后框架自动 `apply_attr_bindings` 推送）动态更新。
//!
//! 为何坚持全量重绘：底部状态 `Label` 无背景且 `Label::render` 只画字不清底，
//! 增量路径沿用上一帧像素时新旧字形会同位叠印成乱码；`update_all_canvases` 触发的全量重绘每次清屏重画可彻底规避。

use tracing::debug;
use std::cell::Cell;
use huiyu_gui::core::component::widget::canvas::Canvas;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::theme::Color;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui::huiyu_gui_macros::view;

/// 演示页中「模拟数据卡片」的标题（数量与调色板一致，聚光灯目标按索引轮转）
const CARDS: [&str; 6] = ["今日挂号", "在诊医生", "待检报告", "床位占用", "营收统计", "设备状态"];

/// 卡片强调色（与 CARDS 一一对应）
const PALETTE: [(u8, u8, u8); 6] = [
    (64, 158, 255), (103, 194, 58), (230, 162, 60),
    (245, 108, 108), (146, 84, 222), (23, 194, 166),
];

// 鼠标框选的临时状态是纯交互态（坐标元组），既无对应的 DSL 文本可对偶、也不满足 `FromStr + Display`，
// 改造前只能放进无键 thread_local（见本文件历史版本注释）。Phase 4 起 `#[view]` 宏支持字段属性
// `#[state]` 把这类字段从绑定臂里摘出去，于是它们回到了视图实例上：状态随页面实例创建而复位，
// 多实例/重复进入不再串味，也不再依赖「回调固定跑在 UI 线程」这一外部前提。
// 坐标一律为「画布局部坐标」（相对 canvas.x / canvas.y），绘制时再加回画布原点。

/// 从 Canvas 鼠标事件的 `event.value`（框架统一携带的画布局部坐标字符串 "x,y"）解析出坐标。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// 奇偶填充蒙版演示视图模型
#[view("ui/ac/evenodd_mask.ui")]
pub struct EvenOddMask {
    /// 当前聚光灯高亮的卡片索引（对 CARDS 取模）
    pub spot_index: usize,
    /// 蒙版开关：true 显示压暗 + 镂空聚光灯，false 仅显示完整场景
    pub mask_on: bool,
    /// 蒙版切换按钮文案（`{{mask_label}}` 绑定）
    pub mask_label: String,
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 上次绘制时的画布尺寸（用于 on_update 检测 resize 后按新尺寸重排）
    pub painted_w: f32,
    pub painted_h: f32,

    // ===== `#[state]`：纯交互态，不参与任何 DSL 绑定臂（决策 D5）。用 `Cell` 是因为
    // 绘制逻辑要跨 `update_*_canvases` 的闭包读取，而闭包内不能再借用 `self`。=====
    /// 拖拽锚点（按下点）：仅在「按下-拖拽」期间为 Some，抬起清空。
    #[state]
    pub drag_anchor: Cell<Option<(f32, f32)>>,
    /// 当前选区矩形 (x0, y0, x1, y1)（已归一化，局部坐标）：抬起后仍保留以展示最终选框。
    #[state]
    pub select_rect: Cell<Option<(f32, f32, f32, f32)>>,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl EvenOddMask {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：初始化蒙版状态与文案（默认开启蒙版、高亮第 0 张卡片）
    async fn on_create(&mut self) {
        debug!("[EvenOddMask] View created");
        self.mask_on = true;
        self.spot_index = 0;
        self.refresh_text();
    }

    /// 首帧渲染收尾：此时布局已完成、Canvas 已具尺寸，绘制场景 + 蒙版刷上屏幕。
    /// `on_render` 在 `present()` 之后才被调用，故绘制后需 [`Application::request_redraw`] 投递
    /// 一次全量渲染把图元可靠刷到屏幕（该重绘不再回调 `on_render`，无循环）。
    async fn on_render(&mut self) {
        self.repaint();
        global_api::get_instance().request_redraw();
    }

    /// 脏渲染收尾：画布尺寸较上次绘制发生变化时按新尺寸重排场景（resize / 首帧尺寸回填兜底）。
    /// `on_update` 在 `render_dirty_window` 清脏之后才被回调，本次标脏不会触发当帧渲染，
    /// 故重排后同样投递一次全量重绘把新尺寸场景刷上屏幕（尺寸快照已更新，不会再触发，无循环）。
    async fn on_update(&mut self) {
        let (w, h) = self.canvas_wh();
        if w > 2.0 && h > 2.0 && ((w - self.painted_w).abs() > 0.5 || (h - self.painted_h).abs() > 0.5) {
            self.repaint();
            global_api::get_instance().request_redraw();
        }
    }

    /// 「切换高亮目标」：轮转到下一张卡片作为聚光灯镂空位置。
    #[callback]
    async fn next_spotlight(&mut self) {
        self.spot_index = (self.spot_index + 1) % CARDS.len();
        self.refresh_text();
        self.repaint();
    }

    /// 「显示/隐藏蒙版」：切换整屏压暗 + 镂空聚光灯的显隐。
    #[callback]
    async fn toggle_mask(&mut self) {
        self.mask_on = !self.mask_on;
        self.refresh_text();
        self.repaint();
    }

    /// 画布 @mousedown：记录拖拽锚点、初始化零面积选区，开启一次框选（全量重绘确立干净基准帧）。
    /// 框架把「按下点相对画布原点」的局部坐标以 "x,y" 经 event.value 传入，交互语义完全在此实现。
    #[callback]
    async fn on_canvas_down(&mut self, event: &Event) {
        if let Some((px, py)) = parse_xy(event) {
            self.drag_anchor.set(Some((px, py)));
            self.select_rect.set(Some((px, py, px, py)));
            self.status_label = "框选中…（松开鼠标结束）".to_string();
            self.repaint();
        }
    }

    /// 画布 @mousedrag：处于按下态时，用锚点与当前点归一化为选区，仅把「上一帧 ∪ 本帧选区」登记为
    /// 脏区走增量重绘——演示 damage_rects + truncate_shapes：选区外的场景图元被逐图元剔除、不重画。
    #[callback]
    async fn on_canvas_drag(&mut self, event: &Event) {
        if let Some((ax, ay)) = self.drag_anchor.get()
            && let Some((cx, cy)) = parse_xy(event) {
                let new_rect = (ax.min(cx), ay.min(cy), ax.max(cx), ay.max(cy));
                // 脏区带 = 上一帧选区 ∪ 本帧选区，确保擦除旧框与绘制新框都落在裁剪区内
                let band = match self.select_rect.get() {
                    Some((px0, py0, px1, py1)) => (
                        px0.min(new_rect.0), py0.min(new_rect.1),
                        px1.max(new_rect.2), py1.max(new_rect.3),
                    ),
                    None => new_rect,
                };
                self.select_rect.set(Some(new_rect));
                self.repaint_partial(band);
            }
    }

    /// 画布 @mouseup：结束框选，清除锚点、汇报尺寸，并做一次全量重绘兜底——清除增量路径可能在
    /// 脏区带边缘留下的瑕疵，确保最终画面精确（抬起是离散事件，全量重绘代价可接受）。
    #[callback]
    async fn on_canvas_up(&mut self, event: &Event) {
        if let Some((ax, ay)) = self.drag_anchor.get() {
            if let Some((cx, cy)) = parse_xy(event) {
                let rect = (ax.min(cx), ay.min(cy), ax.max(cx), ay.max(cy));
                self.select_rect.set(Some(rect));
                self.status_label = format!("已框选 {:.0}×{:.0} 像素选区", rect.2 - rect.0, rect.3 - rect.1);
            }
            self.drag_anchor.set(None);
            self.repaint();
        }
    }
}

/// 非回调逻辑：绘制、状态同步与画布查找。
impl EvenOddMask {
    /// 读取当前 `mask_canvas` 的实际尺寸（找不到时返回 (0,0)）。
    /// 用只读的 `read_canvas_by_id` 而非 `update_all_canvases`：后者会为遍历到的画布 `mark_dirty`，
    /// 而本方法在每次重绘后的 `on_update` 都会被调用，标脏副作用会导致「鼠标一动就全量重画整块画布」的连锁卡顿。
    fn canvas_wh(&self) -> (f32, f32) {
        // 限定到当前视图的注册表按 id 命中，避免跨全部视图取第一个同名 "mask_canvas"
        // 而读到其它（原地导航后残留）视图里的同名画布尺寸。取不到当前 view 时回退全局作用域。
        let size = match global_api::get_current_view_id() {
            Some(view_id) => global_api::read_canvas_by_id_in_view(
                view_id, "mask_canvas", |canvas| (canvas.width, canvas.height)),
            None => global_api::read_canvas_by_id(
                "mask_canvas", |canvas| (canvas.width, canvas.height)),
        };
        size.unwrap_or((0.0, 0.0))
    }

    /// 依据当前状态重绘蒙版画布。
    /// [`WidgetFactory::update_all_canvases`] 会把命中的画布标脏并把本视图登记为需全量渲染，
    /// 回调结束后框架自动的 `render_dirty_window` 即清空整帧重绘所有组件：画布整幅重画、底部
    /// 状态 `Label` 也重新落字，从根本上避免增量路径下的聚光灯残影与文本叠印（见模块头注释）。
    /// 故此处**无需**再手动 `Application::request_redraw()`。
    fn repaint(&mut self) {
        // `sel` 一并取出：绘制闭包交给全局画布遍历，闭包内不能再借用 `self`，
        // 故 `#[state]` 的选区矩形在这里经 `Cell::get()` 读成值（载荷是 Copy 元组）。
        let (idx, mask, sel) = (self.spot_index, self.mask_on, self.select_rect.get());
        let mut painted = (0.0f32, 0.0f32);
        let f = |canvas: &mut Canvas| {
            if canvas.id == "mask_canvas" {
                // 全量重绘：清空脏子矩形，令 Canvas::render 走整画布路径（不裁剪到子区域）。
                canvas.clear_damage_rects();
                Self::paint(canvas, idx, mask, sel);
                painted = (canvas.width, canvas.height);
            }
        };
        // 限定当前视图分发，避免误画其它视图的同名画布（详见 canvas_wh 同源注释）。
        match global_api::get_current_view_id() {
            Some(view_id) => global_api::update_canvases_in_view(view_id, f),
            None => global_api::update_all_canvases(f),
        };
        self.painted_w = painted.0;
        self.painted_h = painted.1;
    }

    /// 部分重绘（演示 `damage_rects` + `truncate_shapes` 的局部刷新收益）：仅把 `band_local`
    /// （画布局部坐标矩形）登记为脏区，选区外的场景图元被逐图元包围盒剔除、不重画，其余像素沿用
    /// 上一帧。走 [`WidgetFactory::update_all_canvases_incremental`]（增量、不强制全量），回调
    /// 结束后框架自动的 `render_dirty_window` 即按脏区局部提交——**无需**再手动 `request_redraw_dirty()`。
    /// band 须覆盖「上一帧选区 ∪ 本帧选区」并留边距兜住描边与上方尺寸文字。
    fn repaint_partial(&mut self, band_local: (f32, f32, f32, f32)) {
        let (idx, mask, sel) = (self.spot_index, self.mask_on, self.select_rect.get());
        let f = |canvas: &mut Canvas| {
            if canvas.id == "mask_canvas" {
                Self::paint(canvas, idx, mask, sel);
                // 局部坐标 → 绝对裁剪坐标，四周外扩 8px 余量
                let pad = 8.0f32;
                let (bx0, by0, bx1, by1) = band_local;
                canvas.set_damage_rect(
                    canvas.x + bx0 - pad,
                    canvas.y + by0 - pad,
                    (bx1 - bx0) + pad * 2.0,
                    (by1 - by0) + pad * 2.0,
                );
            }
        };
        // 限定当前视图分发（详见 canvas_wh 同源注释）。
        match global_api::get_current_view_id() {
            Some(view_id) => global_api::update_canvases_in_view_incremental(view_id, f),
            None => global_api::update_all_canvases_incremental(f),
        };
    }

    /// 同步按钮文案与状态文本到绑定字段。
    fn refresh_text(&mut self) {
        let idx = self.spot_index % CARDS.len();
        self.mask_label = if self.mask_on { "隐藏蒙版".to_string() } else { "显示蒙版".to_string() };
        self.status_label = if self.mask_on {
            format!("蒙版开 · 聚光灯：{}（目标 {} / {}）", CARDS[idx], idx + 1, CARDS.len())
        } else {
            format!("蒙版关 · 目标：{}", CARDS[idx])
        };
    }

    /// 核心绘制：先画「模拟工作台」场景，再按 `mask_on` 叠加奇偶填充镂空蒙版。
    /// `sel` 是当前选区矩形（画布局部坐标，来自视图的 `#[state] select_rect` 字段）。
    /// 返回本帧聚光灯镂空矩形 `(x, y, w, h)`（绝对逻辑像素）；画布过小无法布局时返回 `None`。
    fn paint(
        canvas: &mut Canvas,
        spot_index: usize,
        mask_on: bool,
        sel: Option<(f32, f32, f32, f32)>,
    ) -> Option<(f32, f32, f32, f32)> {
        canvas.clear_shapes();
        canvas.reset_transform();

        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        if w < 2.0 || h < 2.0 {
            return None;
        }
        let dark = Color::rgb(31, 35, 41);
        let gray = Color::rgb(144, 147, 153);

        // 场景底色由 Canvas 自身的 background-color(#f0f2f5) 填充，无需再画一张整屏矩形（省一次全屏覆盖）。
        // 顶部说明（精简为一行，避免长串 CJK 字形光栅化拖慢每帧渲染）
        canvas.draw_text((x + 24.0) as i32, (y + 36.0) as i32, "模拟工作台 · 奇偶填充聚光灯蒙版".to_string(), 20.0, dark);
        canvas.draw_text(
            (x + 24.0) as i32, (y + 58.0) as i32,
            "外框与镂空轮廓之间为奇→压暗，镂空内为偶→留空".to_string(),
            13.0, gray,
        );

        // 数据卡片网格（3 列 × 2 行），记录每张卡矩形供聚光灯取用
        let pad = 24.0f32;
        let gap = 16.0f32;
        let grid_top = y + 78.0;
        let cols = 3.0f32;
        let rows = 2.0f32;
        let cw = ((w - pad * 2.0) - gap * (cols - 1.0)) / cols;
        let ch = ((h - 78.0 - pad) - gap * (rows - 1.0)) / rows;
        if cw < 1.0 || ch < 1.0 {
            return None;
        }

        let mut rects: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(CARDS.len());
        for i in 0..CARDS.len() {
            let r = (i as f32 / cols).floor();
            let c = i as f32 - r * cols;
            let rx = x + pad + c * (cw + gap);
            let ry = grid_top + r * (ch + gap);
            rects.push((rx, ry, cw, ch));
            let (pr, pg, pb) = PALETTE[i % PALETTE.len()];
            let accent = Color::rgb(pr, pg, pb);
            // 卡片白底（圆角）
            canvas.draw_round_rect(rx as i32, ry as i32, cw as i32, ch as i32, 10.0, Color::rgb(255, 255, 255));
            // 左上彩色圆形图标
            canvas.draw_circle(rx + 30.0, ry + 32.0, 16.0, accent);
            // 标题 + 数值
            canvas.draw_text((rx + 56.0) as i32, (ry + 30.0) as i32, CARDS[i].to_string(), 15.0, dark);
            canvas.draw_text((rx + 56.0) as i32, (ry + 64.0) as i32, format!("{}", (i + 1) * 128), 24.0, accent);
            // 底部装饰条（单根，避免每卡 5 根小柱共 30 个图元抬高每帧重绘成本）
            canvas.draw_rect(
                (rx + 20.0) as i32,
                (ry + ch - 24.0) as i32,
                (cw - 40.0).max(1.0) as i32, 8,
                Color::rgba(pr, pg, pb, 90),
            );
        }

        // 聚光灯镂空区域 = 当前高亮卡片矩形向外扩张一点
        let idx = spot_index % CARDS.len();
        let (hx, hy, hw, hh) = rects[idx];
        let m = 12.0f32;
        let (ox, oy, ow, oh) = (hx - m, hy - m, hw + m * 2.0, hh + m * 2.0);

        if mask_on {
            // 外框轮廓（整屏）+ 内镂空轮廓（聚光灯）→ 奇偶填充：之间压暗、内部留空
            let outer = rect_contour(x, y, w, h);
            let inner = rect_contour(ox, oy, ow, oh);
            canvas.fill_contours(&[&outer, &inner], Color::rgba(17, 24, 39, 168), true);
            // 镂空区描边（透明填充，仅白色描边）突出高亮目标
            canvas.draw_round_rect_with_border(huiyu_gui::core::component::widget::canvas::DrawRoundRectWithBorderArgs { x: ox as i32, y: oy as i32, width: ow as i32, height: oh as i32, radius: 14.0, fill_color: Color::rgba(0, 0, 0, 0), stroke_color: Color::rgb(255, 255, 255), stroke_width: 3.0 });
            // 镂空上方小标注
            canvas.draw_text((ox + 2.0) as i32, (oy - 8.0).max(y + 14.0) as i32, format!("聚光灯：{}", CARDS[idx]), 13.0, Color::rgb(255, 255, 255));
        }

        // ===== 鼠标框选选区（通用 Canvas 鼠标交互演示）=====
        // 选区以「画布局部坐标」由调用方经 `sel` 传入（存于视图的 `#[state] select_rect` 字段），
        // 绘制时加回画布原点 (x, y)；置于蒙版之上确保始终可见。
        if let Some((rx0, ry0, rx1, ry1)) = sel {
            let (sx, sy, sw, sh) = (x + rx0, y + ry0, rx1 - rx0, ry1 - ry0);
            if sw > 1.0 && sh > 1.0 {
                canvas.draw_rect_with_border(huiyu_gui::core::component::widget::canvas::DrawRectWithBorderArgs { x: sx as i32, y: sy as i32, width: sw as i32, height: sh as i32, fill_color: Color::rgba(64, 158, 255, 40), stroke_color: Color::rgb(64, 158, 255), stroke_width: 2.0 });
                canvas.draw_text(
                    sx as i32, (sy - 6.0).max(y + 12.0) as i32,
                    format!("选区 {:.0}×{:.0}", sw, sh), 12.0, Color::rgb(64, 158, 255),
                );
            }
        }

        Some((ox, oy, ow, oh))
    }
}

/// 轴对齐矩形轮廓（4 角点，供 [`Canvas::fill_contours`] 多轮廓奇偶填充使用）。
/// 填充时首尾隐式闭合，故 4 点即可围成一个矩形子轮廓。
fn rect_contour(x: f32, y: f32, w: f32, h: f32) -> Vec<Point> {
    vec![
        Point::new(x as i32, y as i32),
        Point::new((x + w) as i32, y as i32),
        Point::new((x + w) as i32, (y + h) as i32),
        Point::new(x as i32, (y + h) as i32),
    ]
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn evenodd_mask_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/evenodd_mask")
            .expect("view 'ac/evenodd_mask' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "evenodd_mask empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回
        assert!(!global_api::check_ui_is_window_root("ui/ac/evenodd_mask"));
        // 画布与回调齐备
        assert!(ui.contains("mask_canvas"), "missing mask_canvas");
        assert!(ui.contains("next_spotlight"), "missing next_spotlight callback");
        assert!(ui.contains("toggle_mask"), "missing toggle_mask callback");
    }
}
