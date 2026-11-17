//! M66·H26（advice §33）浮层落位实机页：单轴词 / `custom` / `offset` / 非法词告警。
//!
//! 落位的**唯一权威**是 `huiyu-gui-ui/src/tree/locate.rs`
//! （`compute_floating_pos` / `floating_offset` / `is_custom_position` / `warn_floating_position_once`）。
//! 本页**不另算一份坐标**：只做「实机接线 + 把控件自身的实际落位读出来」，
//! 读数经 [`global_api::with_widget_by_id`] 直取 `Popup` / `Dialog` / `SpeedDial` 的 `x/y/w/h`
//! （与鼠标命中、渲染日志同一坐标系），写进日志前缀 `[FloatingPosition] rect`。
//!
//! ## 八个浮层与期望（W/H = 本视图内容区宽高）
//! | id | 声明 | 期望 |
//! |----|------|------|
//! | `fp_top` | `position: top` | x=(W-240)/2, y=0（单轴词：该轴贴边 + 另一轴居中） |
//! | `fp_left` | `position: left` | x=0, y=(H-120)/2 |
//! | `fp_right_off` | `position: right` + offset(-30,40) | x=W-200-30, y=(H-120)/2+40 |
//! | `fp_custom` | `position: custom` + x/y(60,90) | (60,90)，**不被居中** |
//! | `fp_custom_off` | 同上 + offset(25,-15) | (85,75) |
//! | `fp_bad` | `position: "middle-ish"` | 居中 + **一条去重告警**（回落行为与改造前逐字一致） |
//! | `fp_fab` | SpeedDial 未写 position/x/y | 右下角（框架缺省档） |
//! | `fp_fab_off` | SpeedDial + offset(-20,-20) | 右下角再左上移 20/20 |
//!
//! `offset` 只平移原点、不改尺寸；未声明 ⇒ (0,0) ⇒ 逐像素等于改造前。
//! 常驻导航条让出的 50px 由 `build_view_content_with_persistent_inset` 统一内缩，DSL 显式 x/y
//! 是内缩前坐标；本页未被 `retain_persistent_on` 门控 ⇒ 无 rail，内容区即整窗。
//!
//! UI 见 `assets/ui/ac/floating_position.ui`。纯格式化逻辑拆成自由函数以便无头单测。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::button::Button;
use huiyu_gui::core::component::widget::dialog::Dialog;
use huiyu_gui::core::component::widget::popup::Popup;
use huiyu_gui::core::component::widget::speed_dial::SpeedDial;
use huiyu_gui::huiyu_gui_macros::view;

/// 一个浮层的实际落位读数。
type Rect = (f32, f32, f32, f32);

/// 读一个 Popup 的实际落位（未命中返 `None`，如实报 MISS 而不猜坐标）。
fn popup_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Popup, _>(id, |p| r = Some((p.x, p.y, p.width, p.height)));
    r
}

/// 读一个 Dialog 的实际落位。
fn dialog_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Dialog, _>(id, |d| r = Some((d.x, d.y, d.width, d.height)));
    r
}

/// 读一个 SpeedDial 的实际落位。
fn speed_dial_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<SpeedDial, _>(id, |s| r = Some((s.x, s.y, s.width, s.height)));
    r
}

/// 落位读数行（纯函数）：`None` 如实显示 MISS。
fn rect_line(id: &str, r: Option<Rect>) -> String {
    match r {
        Some((x, y, w, h)) => format!("{id}: x={x} y={y} w={w} h={h}"),
        None => format!("{id}: MISS（未命中该控件）"),
    }
}

/// 浮层落位演示视图模型。
#[view("ui/ac/floating_position.ui")]
pub struct FloatingPosition {
    /// 八个浮层的实际落位读数（`{{rects_text}}`）。
    pub rects_text: String,
    /// 内容区尺寸与操作提示（`{{hint_text}}`）。
    pub hint_text: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl FloatingPosition {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    async fn on_create(&mut self) {
        debug!("[FloatingPosition] view created");
        self.rects_text = "落位读数：（点「显示全部浮层」或「读落位」）".to_string();
        self.refresh_hint();
    }

    /// 显示全部浮层：逐个 `show()`（命令式入口，与各组件自身显隐能力一致），随后读一次落位。
    #[callback]
    async fn on_show_all(&mut self) {
        for id in ["fp_top", "fp_left", "fp_right_off"] {
            let hit = global_api::with_widget_by_id::<Popup, _>(id, |p| p.show());
            debug!("[FloatingPosition] show popup {id} -> {hit}");
        }
        for id in ["fp_custom", "fp_custom_off", "fp_bad"] {
            let hit = global_api::with_widget_by_id::<Dialog, _>(id, |d| d.show());
            debug!("[FloatingPosition] show dialog {id} -> {hit}");
        }
        for id in ["fp_fab", "fp_fab_off"] {
            let hit = global_api::with_widget_by_id::<SpeedDial, _>(id, |s| s.show());
            debug!("[FloatingPosition] show speed_dial {id} -> {hit}");
        }
        self.read_rects();
    }

    /// 隐藏全部浮层（复位现场，便于反复走查）。
    #[callback]
    async fn on_hide_all(&mut self) {
        for id in ["fp_top", "fp_left", "fp_right_off"] {
            global_api::with_widget_by_id::<Popup, _>(id, |p| p.hide());
        }
        for id in ["fp_custom", "fp_custom_off", "fp_bad"] {
            global_api::with_widget_by_id::<Dialog, _>(id, |d| d.hide());
        }
        for id in ["fp_fab", "fp_fab_off"] {
            global_api::with_widget_by_id::<SpeedDial, _>(id, |s| s.hide());
        }
        debug!("[FloatingPosition] hide all");
        self.refresh_hint();
    }

    /// 读落位：把八个浮层的实际 x/y/w/h 写进日志与页面。
    #[callback]
    async fn on_read_rects(&mut self) {
        self.read_rects();
    }

    /// 单次定时触发：dump 本页按钮落位（供外部脚本定点点击，脚本 ASCII-only 认不得中文文案）
    /// 再读一次浮层落位。只读几何，不改显隐、不动鼠标/焦点。
    #[callback]
    async fn on_dump(&mut self) {
        for id in ["fp_home", "fp_show", "fp_hide", "fp_read"] {
            let mut got = None;
            let hit = global_api::with_widget_by_id::<Button, _>(id, |b| {
                got = Some((b.x, b.y, b.width, b.height));
            });
            match (hit, got) {
                (true, Some((x, y, w, h))) => debug!("[FloatingPosition] btn id={id} x={x} y={y} w={w} h={h}"),
                _ => debug!("[FloatingPosition] btn id={id} MISS"),
            }
        }
        self.read_rects();
    }

    /// 逐个读落位并写日志（前缀 `[FloatingPosition] rect`，供外部脚本/人工对账）。
    fn read_rects(&mut self) {
        let mut lines = Vec::new();
        for (id, r) in [
            ("fp_top", popup_rect("fp_top")),
            ("fp_left", popup_rect("fp_left")),
            ("fp_right_off", popup_rect("fp_right_off")),
            ("fp_custom", dialog_rect("fp_custom")),
            ("fp_custom_off", dialog_rect("fp_custom_off")),
            ("fp_bad", dialog_rect("fp_bad")),
            ("fp_fab", speed_dial_rect("fp_fab")),
            ("fp_fab_off", speed_dial_rect("fp_fab_off")),
        ] {
            debug!("[FloatingPosition] rect {}", rect_line(id, r));
            lines.push(rect_line(id, r));
        }
        self.rects_text = lines.join("\n");
        self.refresh_hint();
    }

    /// 提示行：如实报本视图内容区尺寸（落位算式的 pw/ph 就是它）。
    fn refresh_hint(&mut self) {
        let size = global_api::get_current_view_id().and_then(global_api::view_window_size);
        self.hint_text = match size {
            Some((w, h)) => format!("内容区 {w}×{h}（落位算式的 pw/ph）"),
            None => "内容区尺寸：（读不到，视图锁被占用）".to_string(),
        };
        debug!("[FloatingPosition] hint {}", self.hint_text);
    }
}

#[cfg(test)]
mod tests {
    use super::rect_line;
    use huiyu_gui::core::common::global_api;

    /// 门禁：本页须真的把四类形态（单轴词 / custom / offset / 非法词）与八个浮层写进 `.ui`。
    #[test]
    fn floating_position_view_wires_all_four_forms() {
        let v = global_api::create_view("ui/ac/floating_position")
            .expect("view 'ac/floating_position' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "floating_position empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/floating_position"), "根应为 VLayout");
        // 单轴词（M66 新增）与 custom 哨兵
        for decl in ["position: top", "position: left", "position: right", "position: custom"] {
            assert!(ui.contains(decl), "missing {decl}");
        }
        // offset 只移原点：正负两向都要有样本
        assert!(ui.contains("offset-x: -30px"), "missing negative offset-x sample");
        assert!(ui.contains("offset-y: 40px"), "missing positive offset-y sample");
        // 非法词样本（应触发去重告警并回落 center）
        assert!(ui.contains("position: \"middle-ish\""), "missing illegal position sample");
        // 八个浮层 id 齐备
        for id in ["fp_top", "fp_left", "fp_right_off", "fp_custom", "fp_custom_off", "fp_bad", "fp_fab", "fp_fab_off"] {
            assert!(ui.contains(id), "missing floating id {id}");
        }
        for h in ["on_show_all", "on_hide_all", "on_read_rects", "goto_examples_home", "on_dump"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        // 单次定时自动 dump（外部脚本拿坐标的唯一入口，不得退化成重复定时器刷日志）
        assert!(ui.contains("repeat: false"), "auto-dump timer must be one-shot");
        for b in ["{{rects_text}}", "{{hint_text}}"] {
            assert!(ui.contains(b), "missing display binding {b}");
        }
    }

    /// 读数行口径：未命中必须如实报 MISS，不得编一个坐标。
    #[test]
    fn rect_line_reports_miss_honestly() {
        assert_eq!(rect_line("fp_top", Some((10.0, 0.0, 240.0, 100.0))), "fp_top: x=10 y=0 w=240 h=100");
        assert!(rect_line("fp_top", None).contains("MISS"));
    }
}