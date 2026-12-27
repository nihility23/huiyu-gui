//! MouseArea 鼠标交互示例（仿 QML MouseArea）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/mouse_area`）。用一个**不可见的
//! [`MouseArea`](huiyu_gui::core::component::widget::mouse_area::MouseArea) 覆盖层**盖在一张
//! [`Canvas`] 之上（二者同为 `BoxLayout` 子节点、`match_parent` 叠放在同一矩形），MouseArea
//! 专职捕获全部鼠标信号并把「区域左上角局部坐标」经回调上抛，Canvas 只做绘制——正是 QML 里
//! `MouseArea` 叠加在可视内容之上的典型用法。
//!
//! 演示覆盖 MouseArea 的全部信号：
//! - **拖拽**：区域内「按下-拖动-抬起」把小球拖到光标处（`@mousedown`/``@mousedrag`/`@mouseup`）。
//! - **单击**：`@click`（抬起仍在区域内时补发）。
//! - **双击**：`@doubleclick` 把小球复位居中。
//! - **滚轮**：`@wheel` 按增量缩放小球半径。
//! - **悬停**：`hover-enabled` 开启后 `@mouseenter`/`@mouseleave` 切换高亮描边框、`@mousemove` 实时回报光标坐标。
//!
//! 绘制驱动沿用 [`crate::view::evenodd_mask`] 的 Canvas 契约：首帧 `on_render` 绘制并投递一次重绘；
//! 交互回调经 `WidgetFactory::update_all_canvases` 命中 `ma_canvas` 重排图元（该 API 已登记全量渲染，
//! 回调后框架自动 `render_dirty_window`，无需手动 `request_redraw`）；`on_update` 比对画布尺寸在 resize 后重排。
//! 底部状态文本经 `{{status_label}}` 属性绑定动态更新。
//!
//! 拖拽/悬停/半径等交互态用 `#[state]` 字段承载（Phase 4/决策 D5）：这些类型既没有可对偶
//! 的 DSL 文本、也不满足宏旧要求的 `FromStr + Display`，改造前只能退到无键 `thread_local!`。
//! 那带来两个真实缺陷：① 本页可被 `navigate_to_view_in_place` 反复进入，线程局部跨实例残留，
//! 上次的小球位置/半径会「漏」进新一次访问；② 状态与视图实例无关，同页多实例必然串味。
//! 收回字段后每个实例各持一份，进入页面即回到初始态。坐标一律为「区域/画布局部坐标」，
//! 绘制时再加回画布原点。

use tracing::debug;
use std::cell::Cell;
use huiyu_gui::core::component::widget::canvas::Canvas;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::theme::Color;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 小球默认半径（像素）与滚轮缩放上下限
const BALL_R_DEFAULT: f32 = 42.0;
const BALL_R_MIN: f32 = 12.0;
const BALL_R_MAX: f32 = 120.0;

/// 从事件的 `"x,y"` 局部坐标字符串解析出坐标。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// MouseArea 交互演示视图模型
#[view("ui/ac/mouse_area.ui")]
pub struct MouseAreaDemo {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 上次绘制时的画布尺寸（on_update 检测 resize 后按新尺寸重排）
    pub painted_w: f32,
    pub painted_h: f32,

    // ===== 以下均为 `#[state]` 纯交互态：不参与任何 DSL 绑定臂（见宏文档决策 D5）=====
    // 统一用 `Cell`（`Copy` 载荷）而非普通字段：回调里是 `&mut self`，本可直接读写；
    // 但 `repaint` 绘制的闭包交给全局 canvas 遍历、不能再借用 self，故取值走 `get()` 快照。
    /// 小球中心（局部坐标）。`None` = 尚未初始化，由 `repaint`/`paint` 首帧兜底居中
    /// （取代旧 `thread_local` 的 `(-1,-1)` 哨兵，语义更直白）。
    #[state]
    pub ball: Cell<Option<(f32, f32)>>,
    /// 当前半径（滚轮缩放）。`Cell<f32>` 的 `Default` 是 0.0 而非 `BALL_R_DEFAULT`，
    /// 故在 `on_create` 里显式置为默认半径。
    #[state]
    pub radius: Cell<f32>,
    /// 拖拽态：true = 正在拖拽（按下后未抬起）
    #[state]
    pub dragging: Cell<bool>,
    /// 按下点相对小球中心的抓取偏移（拖拽时保持，避免小球瞬移到光标处）
    #[state]
    pub grab: Cell<(f32, f32)>,
    /// 悬停态（MouseArea containsMouse，经 @mouseenter/@mouseleave 维护）
    #[state]
    pub hovering: Cell<bool>,
}

/// 一次重绘所需的交互态快照。
///
/// 存在的理由：`repaint` 里那段绘制闭包会被交给 `global_api::update_*_canvases` 遍历全部画布，
/// 闭包内不能再借用 `self`（与 `&mut self` 冲突），故先把 `#[state]` 字段读成这份 `Copy` 快照。
#[derive(Clone, Copy)]
struct BallSnapshot {
    /// 小球中心，`None` = 未初始化（paint 内按画布尺寸兜底居中）
    ball: Option<(f32, f32)>,
    r: f32,
    hover: bool,
    dragging: bool,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl MouseAreaDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    async fn on_create(&mut self) {
        debug!("[MouseAreaDemo] View created");
        self.status_label = "在区域内按下并拖动小球；滚轮缩放；双击复位".to_string();
        // `#[state]` 字段随实例新建回到各自 `Default`（ball=None、dragging=false、
        // grab=(0,0)、hovering=false），只有半径的默认值不是 `Cell<f32>::default()` 的 0.0，
        // 需显式回到演示用的 [`BALL_R_DEFAULT`]。
        self.radius.set(BALL_R_DEFAULT);
    }

    /// 首帧渲染收尾：布局完成后绘制一次并投递重绘刷上屏。
    async fn on_render(&mut self) {
        self.repaint();
        global_api::get_instance().request_redraw();
    }

    /// 脏渲染收尾：画布尺寸变化时按新尺寸重排并投递一次重绘（resize 兜底）。
    async fn on_update(&mut self) {
        let (w, h) = self.canvas_wh();
        if w > 2.0 && h > 2.0 && ((w - self.painted_w).abs() > 0.5 || (h - self.painted_h).abs() > 0.5) {
            self.repaint();
            global_api::get_instance().request_redraw();
        }
    }

    /// @mousedown：若按在小球上则记录抓取偏移自然拖拽；否则把小球中心移到按下点并从中起拖。
    #[callback]
    async fn on_area_down(&mut self, event: &Event) {
        if let Some((lx, ly)) = parse_xy(event) {
            let ball = self.ball.get();
            let r = self.radius.get();
            // 旧 thread_local 用 (-1,-1) 当「未初始化」哨兵；迁移后 `None` 即该语义，
            // 未初始化时按下点不可能是「球上」，故直接走「移到按下点」分支。
            let on_ball = match ball {
                Some((bx, by)) => {
                    let dx = lx - bx;
                    let dy = ly - by;
                    (dx * dx + dy * dy) <= (r * r)
                }
                None => false,
            };
            if on_ball {
                let (bx, by) = ball.unwrap();
                self.grab.set((lx - bx, ly - by));
            } else {
                self.grab.set((0.0, 0.0));
                self.ball.set(Some((lx, ly)));
            }
            self.dragging.set(true);
            self.status_label = format!("● 拖拽中… 小球已到 ({:.0}, {:.0})", lx, ly);
            self.repaint();
        }
    }

    /// @mousedrag：拖拽态下按抓取偏移让小球跟随光标。
    #[callback]
    async fn on_area_drag(&mut self, event: &Event) {
        if self.dragging.get()
            && let Some((lx, ly)) = parse_xy(event) {
                let (gx, gy) = self.grab.get();
                let (nx, ny) = (lx - gx, ly - gy);
                self.ball.set(Some((nx, ny)));
                self.status_label = format!("● 拖拽中… 小球 @ ({:.0}, {:.0})", nx, ny);
                self.repaint();
            }
    }

    /// @mouseup：结束拖拽。
    #[callback]
    async fn on_area_up(&mut self, event: &Event) {
        self.dragging.set(false);
        if let Some((lx, ly)) = parse_xy(event) {
            self.status_label = format!("已释放 @ ({:.0}, {:.0})", lx, ly);
        } else {
            self.status_label = "已释放".to_string();
        }
        self.repaint();
    }

    /// @click：抬起仍在区域内时补发（拖拽后也会触发，仅更新状态文本示意）。
    #[callback]
    async fn on_area_click(&mut self, event: &Event) {
        if let Some((lx, ly)) = parse_xy(event) {
            self.status_label = format!("单击 @ ({:.0}, {:.0})", lx, ly);
        }
    }

    /// @doubleclick：把小球复位到画布中心并恢复默认半径。
    ///
    /// **必须同时清 `dragging` 与 `grab`**：桌面 handler 在双击的第二次按下时同帧连投
    /// `MousePressedEvent`（→ @mousedown → `on_area_down` 置 `dragging=true`、`grab=按下点-旧球心`）
    /// 和 `MouseDbClickEvent`（→ @doubleclick 本回调）。若此处只复位小球位置而不清这两个标志，
    /// 按下-释放之间手指的自然抖动即会经快速路径 @mousedrag 用**陈旧 grab** 把刚复位居中的小球
    /// 拽到 `光标 - 旧grab` 的错误偏移——用户即报告为「双击/拖动/滚轮时小球位置乱动」。清后拖拽链
    /// 被 `on_area_drag` 的 `if self.dragging.get()` 短路，位置保持稳定。
    #[callback]
    async fn on_area_double(&mut self, _event: &Event) {
        let (w, h) = self.canvas_wh();
        self.ball.set(Some((w / 2.0, h / 2.0)));
        self.radius.set(BALL_R_DEFAULT);
        self.dragging.set(false);
        self.grab.set((0.0, 0.0));
        self.status_label = "双击：小球已复位居中，半径恢复默认".to_string();
        self.repaint();
    }

    /// @wheel：按滚动增量缩放小球半径（delta 正值=向上滚→放大）。
    #[callback]
    async fn on_area_wheel(&mut self, event: &Event) {
        let s = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        let delta = s
            .split(',')
            .nth(2)
            .and_then(|d| d.trim().parse::<f32>().ok())
            .unwrap_or(0.0);
        let nr = (self.radius.get() + delta * 4.0).clamp(BALL_R_MIN, BALL_R_MAX);
        self.radius.set(nr);
        self.status_label = format!("滚轮：小球半径 → {:.0}px", nr);
        self.repaint();
    }

    /// @mouseenter：进入区域，开启悬停高亮。
    #[callback]
    async fn on_area_enter(&mut self, _event: &Event) {
        self.hovering.set(true);
        self.status_label = "→ 鼠标进入区域（containsMouse=true）".to_string();
        self.repaint();
    }

    /// @mouseleave：离开区域，关闭悬停高亮。
    #[callback]
    async fn on_area_leave(&mut self, _event: &Event) {
        self.hovering.set(false);
        self.status_label = "← 鼠标离开区域（containsMouse=false）".to_string();
        self.repaint();
    }

    /// @mousemove：非拖拽时实时回报光标坐标（经 event-throttle 节流，仅更新文本不重绘画布）。
    #[callback]
    async fn on_area_move(&mut self, event: &Event) {
        if !self.dragging.get()
            && let Some((lx, ly)) = parse_xy(event) {
                self.status_label = format!("光标悬停 @ ({:.0}, {:.0})", lx, ly);
            }
    }
}

/// 非回调逻辑：绘制、尺寸探测与画布查找。
impl MouseAreaDemo {
    /// 只读探测 `ma_canvas` 尺寸（限定当前视图，避免读到原地导航后残留的同名画布）。
    fn canvas_wh(&self) -> (f32, f32) {
        let size = match global_api::get_current_view_id() {
            Some(view_id) => {
                global_api::read_canvas_by_id_in_view(view_id, "ma_canvas", |c| (c.width, c.height))
            }
            None => global_api::read_canvas_by_id("ma_canvas", |c| (c.width, c.height)),
        };
        size.unwrap_or((0.0, 0.0))
    }

    /// 依据当前状态重绘演示画布（全量语义，回调后框架自动整帧干净重绘，无需手动 request_redraw）。
    fn repaint(&mut self) {
        // 首帧兜底居中并**写回字段**：`paint` 只拿到只读快照、无法自行持久化，故在此用当前
        // 画布尺寸把 `ball = None` 落成中心点（对应原 thread_local 版本 paint 里的哨兵回写）。
        if self.ball.get().is_none() {
            let (w, h) = self.canvas_wh();
            if w > 2.0 && h > 2.0 {
                self.ball.set(Some((w / 2.0, h / 2.0)));
            }
        }
        let snap = BallSnapshot {
            ball: self.ball.get(),
            r: self.radius.get(),
            hover: self.hovering.get(),
            dragging: self.dragging.get(),
        };
        let mut painted = (0.0f32, 0.0f32);
        let f = |canvas: &mut Canvas| {
            if canvas.id == "ma_canvas" {
                canvas.clear_damage_rects();
                Self::paint(canvas, &snap);
                painted = (canvas.width, canvas.height);
            }
        };
        match global_api::get_current_view_id() {
            Some(view_id) => global_api::update_canvases_in_view(view_id, f),
            None => global_api::update_all_canvases(f),
        };
        self.painted_w = painted.0;
        self.painted_h = painted.1;
    }

    /// 核心绘制：浅色场景 + 网格 + 小球 + 悬停高亮框 + 提示文字。
    ///
    /// 交互态一律经 `snap` 只读传入（理由见 [`BallSnapshot`]）。
    fn paint(canvas: &mut Canvas, snap: &BallSnapshot) {
        canvas.clear_shapes();
        canvas.reset_transform();

        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        if w < 2.0 || h < 2.0 {
            return;
        }

        // 小球尚未初始化 → 本帧按画布尺寸居中（`repaint` 已尽量提前把结果写回字段，
        // 这里再兜一层，使「尺寸刚可用的那一帧」也画在正确位置）。
        let ball = snap.ball.unwrap_or((w / 2.0, h / 2.0));
        let r = snap.r;
        let hover = snap.hover;
        let dragging = snap.dragging;

        let dark = Color::rgb(31, 35, 41);
        let gray = Color::rgb(144, 147, 153);

        // 标题 + 操作提示
        canvas.draw_text((x + 24.0) as i32, (y + 36.0) as i32, "MouseArea · 鼠标交互演示（覆盖层捕获 + Canvas 绘制）".to_string(), 20.0, dark);
        canvas.draw_text(
            (x + 24.0) as i32, (y + 58.0) as i32,
            "拖动小球 · 滚轮缩放 · 双击复位 · 悬停高亮".to_string(),
            13.0, gray,
        );

        // 参考网格（浅色，覆盖整块区域）
        let line = Color::rgb(225, 230, 238);
        let step = 48.0f32;
        let mut gx = x + step;
        while gx < x + w - 1.0 {
            canvas.draw_rect(gx as i32, (y + 72.0) as i32, 1, (h - 72.0).max(0.0) as i32, line);
            gx += step;
        }
        let mut gy = y + 72.0 + step;
        while gy < y + h - 1.0 {
            canvas.draw_rect((x + 1.0) as i32, gy as i32, (w - 2.0).max(0.0) as i32, 1, line);
            gy += step;
        }

        // 悬停高亮：整块区域描边（containsMouse=true 时）
        if hover {
            canvas.draw_rect_with_border(huiyu_gui::core::component::widget::canvas::DrawRectWithBorderArgs { x: (x + 2.0) as i32, y: (y + 2.0) as i32, width: (w - 4.0).max(0.0) as i32, height: (h - 4.0).max(0.0) as i32, fill_color: Color::rgba(0, 0, 0, 0), stroke_color: Color::rgb(64, 158, 255), stroke_width: 2.0 });
        }

        // 小球（先绘制外圈高亮/拖拽强调，再画主体，最后中心点）
        let cx = x + ball.0;
        let cy = y + ball.1;
        let accent = if dragging { Color::rgb(245, 108, 108) } else { Color::rgb(64, 158, 255) };
        // 外圈（半透明光晕）
        canvas.draw_circle(cx, cy, r + 6.0, Color::rgba(64, 158, 255, 40));
        // 主体
        canvas.draw_circle(cx, cy, r, accent);
        // 中心十字标记
        canvas.draw_rect((cx - 6.0) as i32, (cy - 1.0) as i32, 12, 2, Color::rgb(255, 255, 255));
        canvas.draw_rect((cx - 1.0) as i32, (cy - 6.0) as i32, 2, 12, Color::rgb(255, 255, 255));

        // 小球旁标注局部坐标
        canvas.draw_text(
            (cx - r).max(x + 2.0) as i32,
            (cy - r - 8.0).max(y + 14.0) as i32,
            format!("({:.0}, {:.0}) r={:.0}", ball.0, ball.1, r),
            12.0, accent,
        );
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn mouse_area_demo_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/mouse_area")
            .expect("view 'ac/mouse_area' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "mouse_area empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/mouse_area"));
        // MouseArea 覆盖层 + Canvas 底 + 关键回调齐备
        assert!(ui.contains("MouseArea"), "missing MouseArea tag");
        assert!(ui.contains("ma_canvas"), "missing ma_canvas");
        assert!(ui.contains("on_area_drag"), "missing drag callback");
        assert!(ui.contains("@wheel"), "missing wheel event");
        assert!(ui.contains("hover-enabled"), "missing hover-enabled attr");
    }
}
