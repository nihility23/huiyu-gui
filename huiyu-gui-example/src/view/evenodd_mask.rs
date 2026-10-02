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
//! - 首帧：`on_render`（布局后回调）整画布脏重绘一次并 [`Application::request_redraw_dirty`] 刷到屏幕；
//! - 交互：底部按钮经 [`WidgetFactory::update_all_canvases`] 命中 `mask_canvas`，按变化类型声明脏区后增量重绘
//!   （移动聚光灯仅标新旧镂空矩形；开关蒙版整画布脏）；
//! - 尺寸变化：`on_update` 比对画布宽高，变化时按新尺寸重排场景。
//! 按钮文案与状态文本经 `{{}}` 属性绑定（回调后框架自动 `apply_attr_bindings` 推送）动态更新。

use tracing::debug;
use std::cell::Cell;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::component::widget::canvas::Canvas;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_macros::view;

/// 演示页中「模拟数据卡片」的标题（数量与调色板一致，聚光灯目标按索引轮转）
const CARDS: [&str; 6] = ["今日挂号", "在诊医生", "待检报告", "床位占用", "营收统计", "设备状态"];

/// 卡片强调色（与 CARDS 一一对应）
const PALETTE: [(u8, u8, u8); 6] = [
    (64, 158, 255), (103, 194, 58), (230, 162, 60),
    (245, 108, 108), (146, 84, 222), (23, 194, 166),
];

/// 重绘脏区模式：决定本次 repaint 向 Canvas 声明的脏区范围。
enum RepaintMode {
    /// 整画布脏（首帧 / 开关蒙版 / resize 兜底）：damage_rects 留空，走历史整幅路径。
    Full,
    /// 仅移动聚光灯：新旧镂空矩形（含描边/标注）外扩后并入脏区，其余像素沿用上一帧。
    SpotDelta,
}

// 上一次绘制的聚光灯镂空矩形（绝对逻辑像素），供移动高亮时把旧区域也纳入脏区。
// `None` 表示尚无记录（首帧/resize），此时脏区回退为整画布。
// 以 thread_local 而非视图字段存放：`#[view]` 宏仅支持基元/String/Option<String>/Vec<T: ListItemData>
// 字段，不适配 `Option<(f32,f32,f32,f32)>`；本演示为单实例、回调跑在 UI 线程，thread_local 安好。
thread_local! {
    static LAST_SPOT: Cell<Option<(f32, f32, f32, f32)>> = const { Cell::new(None) };
}

/// 奇偶填充蒙版演示视图模型
#[view("ac/evenodd_mask.ui")]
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
}

#[huiyu_gui_macros::view_impl]
impl EvenOddMask {
    /// 视图创建：初始化蒙版状态与文案（默认开启蒙版、高亮第 0 张卡片）
    async fn on_create(&mut self) {
        debug!("[EvenOddMask] View created");
        self.mask_on = true;
        self.spot_index = 0;
        self.refresh_text();
    }

    /// 首帧渲染收尾：此时布局已完成、Canvas 已具尺寸，绘制场景 + 蒙版并请求一次重绘刷上屏幕。
    async fn on_render(&mut self) {
        self.repaint(RepaintMode::Full);
    }

    /// 脏渲染收尾：画布尺寸较上次绘制发生变化时按新尺寸重排场景（resize / 首帧尺寸回填兜底）。
    async fn on_update(&mut self) {
        let (w, h) = self.canvas_wh();
        if w > 2.0 && h > 2.0 && ((w - self.painted_w).abs() > 0.5 || (h - self.painted_h).abs() > 0.5) {
            self.repaint(RepaintMode::Full);
        }
    }

    /// 「切换高亮目标」：轮转到下一张卡片作为聚光灯镂空位置。
    #[callback]
    async fn next_spotlight(&mut self) {
        self.spot_index = (self.spot_index + 1) % CARDS.len();
        self.refresh_text();
        self.repaint(RepaintMode::SpotDelta);
    }

    /// 「显示/隐藏蒙版」：切换整屏压暗 + 镂空聚光灯的显隐。
    #[callback]
    async fn toggle_mask(&mut self) {
        self.mask_on = !self.mask_on;
        self.refresh_text();
        self.repaint(RepaintMode::Full);
    }

    /// 返回首页（当前窗口内原地替换，不新建窗口）
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[EvenOddMask] back to launcher");
        Application::get_instance().navigate_to_view_in_place("ac/launcher");
    }
}

/// 非回调逻辑：绘制、状态同步与画布查找。
impl EvenOddMask {
    /// 读取当前 `mask_canvas` 的实际尺寸（找不到时返回 (0,0)）。
    fn canvas_wh(&self) -> (f32, f32) {
        let mut wh = (0.0f32, 0.0f32);
        WidgetFactory::update_all_canvases(|canvas| {
            if canvas.id == "mask_canvas" {
                wh = (canvas.width, canvas.height);
            }
        });
        wh
    }

    /// 依据当前状态重绘蒙版画布、向 Canvas 声明本帧脏区，并请求一次增量重绘把图元刷到屏幕。
    /// `mode` 决定脏区范围：`Full` 整画布（首帧/开关蒙版/resize 兜底），
    /// `SpotDelta` 仅覆盖新旧聚光灯矩形（移动高亮目标时的局部变化）。
    fn repaint(&mut self, mode: RepaintMode) {
        let (idx, mask) = (self.spot_index, self.mask_on);
        let old_spot = LAST_SPOT.with(|c| c.get());
        let mut painted = (0.0f32, 0.0f32);
        let mut new_spot = None;
        WidgetFactory::update_all_canvases(|canvas| {
            if canvas.id == "mask_canvas" {
                let spot = Self::paint(canvas, idx, mask);
                painted = (canvas.width, canvas.height);
                // 声明本帧脏区，供 Canvas::render 把裁剪收窄到真正变化的子区域。
                canvas.clear_damage_rects();
                if let RepaintMode::SpotDelta = mode {
                    // 新旧聚光灯矩形（含描边/标注）外扩后并入脏区，其余像素沿用上一帧。
                    // 任一矩形缺失（画布过小早退）时脏区保持空 = 整画布，安全兜底。
                    if let Some(r) = old_spot {
                        let (dx, dy, dw, dh) = expand_spot(r);
                        canvas.add_damage_rect(dx, dy, dw, dh);
                    }
                    if let Some(r) = spot {
                        let (dx, dy, dw, dh) = expand_spot(r);
                        canvas.add_damage_rect(dx, dy, dw, dh);
                    }
                }
                new_spot = spot;
            }
        });
        LAST_SPOT.with(|c| c.set(new_spot));
        self.painted_w = painted.0;
        self.painted_h = painted.1;
        Application::get_instance().request_redraw_dirty();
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
    /// 返回本帧聚光灯镂空矩形 `(x, y, w, h)`（绝对逻辑像素）供脏区声明；
    /// 画布过小无法布局时返回 `None`（调用方据此回退为整画布脏）。
    fn paint(canvas: &mut Canvas, spot_index: usize, mask_on: bool) -> Option<(f32, f32, f32, f32)> {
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
            canvas.draw_round_rect_with_border(
                ox as i32, oy as i32, ow as i32, oh as i32, 14.0,
                Color::rgba(0, 0, 0, 0), Color::rgb(255, 255, 255), 3.0,
            );
            // 镂空上方小标注
            canvas.draw_text((ox + 2.0) as i32, (oy - 8.0).max(y + 14.0) as i32, format!("聚光灯：{}", CARDS[idx]), 13.0, Color::rgb(255, 255, 255));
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

/// 把聚光灯镂空矩形向各方向外扩，得到需重绘的脏子矩形。
/// 白色描边(3px)与圆角在四周，上方标注文字(13px、基线在 oy-8)仅向上延伸，
/// 故顶部余量略大于侧/底，确保增量重绘时新旧区域无残影。
fn expand_spot(spot: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = spot;
    let side = 16.0f32; // 左/右/下余量（容描边与圆角）
    let top = 28.0f32; // 上方余量（容 13px 标注文字）
    (x - side, y - top, w + side * 2.0, h + top + side)
}

#[cfg(test)]
mod tests {
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    #[test]
    fn evenodd_mask_view_is_registered_and_window_root() {
        let v = WidgetFactory::create_view("ac/evenodd_mask")
            .expect("view 'ac/evenodd_mask' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "evenodd_mask empty content");
        // 根为 Window，可经 navigate_to_view_in_place 原地进入
        assert!(WidgetFactory::check_ui_is_window_root("ac/evenodd_mask"));
        // 画布与回调齐备
        assert!(ui.contains("mask_canvas"), "missing mask_canvas");
        assert!(ui.contains("next_spotlight"), "missing next_spotlight callback");
        assert!(ui.contains("toggle_mask"), "missing toggle_mask callback");
    }
}
