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
//! 拖拽/悬停/半径等交互态受 `#[view]` 宏对字段类型的限制，用 thread_local 承载（演示视图单实例、
//! 回调固定跑在 UI 线程，线程局部即可安全共享）。坐标一律为「区域/画布局部坐标」，绘制时再加回画布原点。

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

thread_local! {
    /// 小球中心（局部坐标）。(-1,-1) 表示尚未初始化，首帧绘制时居中。
    static BALL: Cell<(f32, f32)> = const { Cell::new((-1.0, -1.0)) };
    /// 当前半径（滚轮缩放）
    static RADIUS: Cell<f32> = const { Cell::new(BALL_R_DEFAULT) };
    /// 拖拽态：Some=正在拖拽（按下后未抬起）
    static DRAG: Cell<bool> = const { Cell::new(false) };
    /// 按下点相对小球中心的抓取偏移（拖拽时保持，避免小球瞬移到光标处）
    static GRAB: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    /// 悬停态（MouseArea containsMouse，经 @mouseenter/@mouseleave 维护）
    static HOVER: Cell<bool> = const { Cell::new(false) };
}

/// 从事件的 `"x,y"` 局部坐标字符串解析出坐标。
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// MouseArea 交互演示视图模型
#[view("ac/mouse_area.ui")]
pub struct MouseAreaDemo {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 上次绘制时的画布尺寸（on_update 检测 resize 后按新尺寸重排）
    pub painted_w: f32,
    pub painted_h: f32,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl MouseAreaDemo {
    async fn on_create(&mut self) {
        debug!("[MouseAreaDemo] View created");
        self.status_label = "在区域内按下并拖动小球；滚轮缩放；双击复位".to_string();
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
            let (bx, by) = BALL.with(|b| b.get());
            let r = RADIUS.with(|r| r.get());
            let on_ball = bx >= 0.0 && {
                let dx = lx - bx;
                let dy = ly - by;
                (dx * dx + dy * dy) <= (r * r)
            };
            if on_ball {
                GRAB.with(|g| g.set((lx - bx, ly - by)));
            } else {
                GRAB.with(|g| g.set((0.0, 0.0)));
                BALL.with(|b| b.set((lx, ly)));
            }
            DRAG.with(|d| d.set(true));
            self.status_label = format!("● 拖拽中… 小球已到 ({:.0}, {:.0})", lx, ly);
            self.repaint();
        }
    }

    /// @mousedrag：拖拽态下按抓取偏移让小球跟随光标。
    #[callback]
    async fn on_area_drag(&mut self, event: &Event) {
        if DRAG.with(|d| d.get()) {
            if let Some((lx, ly)) = parse_xy(event) {
                let (gx, gy) = GRAB.with(|g| g.get());
                let (nx, ny) = (lx - gx, ly - gy);
                BALL.with(|b| b.set((nx, ny)));
                self.status_label = format!("● 拖拽中… 小球 @ ({:.0}, {:.0})", nx, ny);
                self.repaint();
            }
        }
    }

    /// @mouseup：结束拖拽。
    #[callback]
    async fn on_area_up(&mut self, event: &Event) {
        DRAG.with(|d| d.set(false));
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
    /// **必须同时清 `DRAG` 与 `GRAB`**：桌面 handler 在双击的第二次按下时同帧连投
    /// `MousePressedEvent`（→ @mousedown → `on_area_down` 置 `DRAG=true`、`GRAB=按下点-旧球心`）
    /// 和 `MouseDbClickEvent`（→ @doubleclick 本回调）。若此处只复位小球位置而不清这两个标志，
    /// 按下-释放之间手指的自然抖动即会经快速路径 @mousedrag 用**陈旧 GRAB** 把刚复位居中的小球
    /// 拽到 `光标 - 旧GRAB` 的错误偏移——用户即报告为「双击/拖动/滚轮时小球位置乱动」。清后拖拽链
    /// 被 `on_area_drag` 的 `if DRAG.get()` 短路，位置保持稳定。
    #[callback]
    async fn on_area_double(&mut self, _event: &Event) {
        let (w, h) = self.canvas_wh();
        BALL.with(|b| b.set((w / 2.0, h / 2.0)));
        RADIUS.with(|r| r.set(BALL_R_DEFAULT));
        DRAG.with(|d| d.set(false));
        GRAB.with(|g| g.set((0.0, 0.0)));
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
        let nr = (RADIUS.with(|r| r.get()) + delta * 4.0).clamp(BALL_R_MIN, BALL_R_MAX);
        RADIUS.with(|r| r.set(nr));
        self.status_label = format!("滚轮：小球半径 → {:.0}px", nr);
        self.repaint();
    }

    /// @mouseenter：进入区域，开启悬停高亮。
    #[callback]
    async fn on_area_enter(&mut self, _event: &Event) {
        HOVER.with(|h| h.set(true));
        self.status_label = "→ 鼠标进入区域（containsMouse=true）".to_string();
        self.repaint();
    }

    /// @mouseleave：离开区域，关闭悬停高亮。
    #[callback]
    async fn on_area_leave(&mut self, _event: &Event) {
        HOVER.with(|h| h.set(false));
        self.status_label = "← 鼠标离开区域（containsMouse=false）".to_string();
        self.repaint();
    }

    /// @mousemove：非拖拽时实时回报光标坐标（经 event-throttle 节流，仅更新文本不重绘画布）。
    #[callback]
    async fn on_area_move(&mut self, event: &Event) {
        if !DRAG.with(|d| d.get()) {
            if let Some((lx, ly)) = parse_xy(event) {
                self.status_label = format!("光标悬停 @ ({:.0}, {:.0})", lx, ly);
            }
        }
    }

    /// 返回首页（当前窗口内原地替换，不新建窗口）。
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[MouseAreaDemo] back to launcher");
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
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
        let mut painted = (0.0f32, 0.0f32);
        let f = |canvas: &mut Canvas| {
            if canvas.id == "ma_canvas" {
                canvas.clear_damage_rects();
                Self::paint(canvas);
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
    fn paint(canvas: &mut Canvas) {
        canvas.clear_shapes();
        canvas.reset_transform();

        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        if w < 2.0 || h < 2.0 {
            return;
        }

        // 小球尚未初始化 → 首帧居中
        let mut ball = BALL.with(|b| b.get());
        if ball.0 < 0.0 {
            ball = (w / 2.0, h / 2.0);
            BALL.with(|b| b.set(ball));
        }
        let r = RADIUS.with(|r| r.get());
        let hover = HOVER.with(|hv| hv.get());
        let dragging = DRAG.with(|d| d.get());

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
            canvas.draw_rect_with_border(
                (x + 2.0) as i32, (y + 2.0) as i32, (w - 4.0).max(0.0) as i32, (h - 4.0).max(0.0) as i32,
                Color::rgba(0, 0, 0, 0), Color::rgb(64, 158, 255), 2.0,
            );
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
    fn mouse_area_demo_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/mouse_area")
            .expect("view 'ac/mouse_area' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "mouse_area empty content");
        assert!(global_api::check_ui_is_window_root("ac/mouse_area"));
        // MouseArea 覆盖层 + Canvas 底 + 关键回调齐备
        assert!(ui.contains("MouseArea"), "missing MouseArea tag");
        assert!(ui.contains("ma_canvas"), "missing ma_canvas");
        assert!(ui.contains("on_area_drag"), "missing drag callback");
        assert!(ui.contains("@wheel"), "missing wheel event");
        assert!(ui.contains("hover-enabled"), "missing hover-enabled attr");
    }
}
