//! M91 真机腿（advice §45 / §47 / §50）：H46–H50 五条交付的实机读数页。
//!
//! 这五条改动交付时**只有无头金标单测**（`locate.rs` 的 `flow_main_axis_weight_is_proportional`
//! / `percent_slot_is_resolved_once`、`image.rs` 的铺底用例、`widget_factory.rs` 的
//! `unregistered_view_nav_tests`），外部台账三节的「本节维持开放」都写着「真机复拍未跑」。
//! 本页把它们的实机判据一次凑齐，`assets/ui/ac/m91_flow_probe.ui` 是判据的声明处。
//!
//! ## 口径：本页不另算一份期望值
//! 期望值写死在 `.ui` 的注释与取证脚本 `scripts/verify_m91_flow.ps1` 里；本页只做
//! 「实机接线 + 把控件自身的实际落位读出来」。读数经 [`global_api::with_widget_by_id`]
//! 直取 `Label` / `Image` 自己的 `x/y/w/h`（与鼠标命中、渲染日志同一坐标系），
//! 前缀 `[M91Probe] rect`。**未命中一律如实 MISS**，绝不拿声明值顶替实测值。
//!
//! ## 五段判据
//! | 段 | id | 声明 | 实机期望 |
//! |----|----|------|----------|
//! | ① H46 | `fw_col_a/b/c` | `width: 0` + `weight: 25/50/25`，行宽 1000px | 实宽 250/500/250 且 x 首尾相接（改造前每栏只领 1% = 10px） |
//! | ② H47 | `fw_pct_a/b/c` | `width: 25%/50%/25%`，同一行宽 | 实宽仍是 250/500/250（改造前槽位被二次折百分 ⇒ 62.5/250/62.5） |
//! | ③ H49 | `fw_pill_plain` / `fw_pill_bg` | 四角 alpha=0 的胶囊切图，左不写 / 右写 `background-color` | 左枚四角透父白、不再渗出缺省 `rgb(45,45,50)`；右枚四角显声明的色 |
//! | ④ H48 | `fw_bound` | 绑定文本 + `width: wrap_content` | 实宽仍是常量兜底 100px，且日志出一条 `M91·H48` 去重告警 |
//! | ⑤ H50 | `fw_ghost` | 导航到未登记的 `ui/ac/m91_ghost_absent` | 日志出一条 `M91·H50` 点名，界面不变（连点两次只出一条，验进程级去重） |
//!
//! ③⑤ 两段的像素/日志判据分别由脚本的像素探针与日志断言完成，本页只负责把几何与现场读出来。
//!
//! 进入方式：`--hy-start-view=ui/ac/m91_flow_probe`（框架保留位，M72·G5）首帧直落，
//! 不经过启动中心 ⇒ 不影响其它脚本写死的卡片坐标。纯格式化逻辑拆成自由函数以便无头单测。

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::button::Button;
use huiyu_gui::core::component::widget::image::Image;
use huiyu_gui::core::component::widget::label::Label;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 一个控件的实际落位读数。
type Rect = (f32, f32, f32, f32);

/// ④ H48 判据用的绑定文案：**故意长**，与常量兜底 100px 明显不符。
///
/// 只要 `fw_bound` 的实宽与该串长度无关地停在 100，就说明「绑定文本 + wrap_content」仍走
/// 常量兜底那条臂（短期档现状）；改成短串后读数不变，正是这条判据要排除「按文本量宽」的意图。
const BOUND_TEXT: &str = "绑定文本 × wrap_content：这段文字远长于 100px，实宽却应与它无关";

/// 读一个 `Label` 的实际落位（未命中返 `None`）。
fn label_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Label, _>(id, |w| r = Some((w.x, w.y, w.width, w.height)));
    r
}

/// 读一个 `Image` 的实际落位（未命中返 `None`）。
fn image_rect(id: &str) -> Option<Rect> {
    let mut r = None;
    global_api::with_widget_by_id::<Image, _>(id, |w| r = Some((w.x, w.y, w.width, w.height)));
    r
}

/// 落位读数行（纯函数）：`None` 如实显示 MISS。
fn rect_line(id: &str, r: Option<Rect>) -> String {
    match r {
        Some((x, y, w, h)) => format!("{id}: x={x} y={y} w={w} h={h}"),
        None => format!("{id}: MISS（未命中该控件）"),
    }
}

/// M91 真机腿夹具视图模型。
#[view("ui/ac/m91_flow_probe.ui")]
pub struct M91FlowProbe {
    /// 九个被测控件的实际落位读数（`{{readout_text}}`）。
    pub readout_text: String,
    /// ④ 段的绑定文本（`{{bound_text}}`）：布局层拿不到它，故 `wrap_content` 只能落常量兜底。
    pub bound_text: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M91FlowProbe {
    async fn on_create(&mut self) {
        debug!("[M91Probe] view created");
        self.bound_text = BOUND_TEXT.to_string();
        self.read_rects();
    }

    /// 单次定时触发（`.ui` 里 `interval: 900 repeat: false`）：先 dump 两个按钮的落位
    /// （外部脚本定点点击的唯一坐标入口，脚本 ASCII-only 认不得中文文案），再读一次九件控件。
    /// 只读几何，不改显隐、不动鼠标/焦点。
    #[callback]
    async fn on_dump(&mut self) {
        self.dump_buttons();
        self.read_rects();
    }

    /// 「复读取数」：重跑一遍读数（⑤ 段点完未登记视图后用它在截图里留下「界面未变」的证据）。
    #[callback]
    async fn on_read(&mut self) {
        self.read_rects();
    }

    /// ⑤ H50 判据的触发点：导航到一个**两张登记表里都没有**的名字。
    ///
    /// 走 `navigate_to_view_in_place`：`Application::navigate_to_view` 会先调
    /// `check_ui_is_window_root`，而它对未登记名同样要建一次视图，日志里会多一条不相干的
    /// 工厂 miss 噪声；原地版只发一条消息，落到 `WidgetFactory::navigate_to_view` 的
    /// 前置判定上，脚本据此断言 `M91·H50` 恰好一条。
    #[callback]
    async fn goto_ghost_view(&mut self) {
        debug!("[M91Probe] goto ghost view (expect a single M91-H50 warn)");
        global_api::get_instance().navigate_to_view_in_place("ui/ac/m91_ghost_absent");
        // 导航被忽略 ⇒ 本视图仍在，随即复读一次：读数与点之前逐字相同即「界面不变」。
        self.read_rects();
    }

    /// 逐个读落位并写日志（前缀 `[M91Probe] rect`，供脚本与人工对账）。
    fn read_rects(&mut self) {
        let mut lines = Vec::new();
        for (id, r) in [
            ("fw_col_a", label_rect("fw_col_a")),
            ("fw_col_b", label_rect("fw_col_b")),
            ("fw_col_c", label_rect("fw_col_c")),
            ("fw_pct_a", label_rect("fw_pct_a")),
            ("fw_pct_b", label_rect("fw_pct_b")),
            ("fw_pct_c", label_rect("fw_pct_c")),
            ("fw_pill_plain", image_rect("fw_pill_plain")),
            ("fw_pill_bg", image_rect("fw_pill_bg")),
            ("fw_bound", label_rect("fw_bound")),
        ] {
            debug!("[M91Probe] rect {}", rect_line(id, r));
            lines.push(rect_line(id, r));
        }
        self.readout_text = lines.join("\n");
        debug!("[M91Probe] readout dumped ({} lines)", lines.len());
    }

    /// dump 两个按钮的落位：脚本靠这两行决定点击坐标与「按钮未被浮层盖住」的判断。
    fn dump_buttons(&mut self) {
        for id in ["fw_ghost", "fw_read"] {
            let mut got = None;
            let hit = global_api::with_widget_by_id::<Button, _>(id, |b| {
                got = Some((b.x, b.y, b.width, b.height));
            });
            match (hit, got) {
                (true, Some((x, y, w, h))) => debug!("[M91Probe] btn id={id} x={x} y={y} w={w} h={h}"),
                _ => debug!("[M91Probe] btn id={id} MISS"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{rect_line, BOUND_TEXT};
    use huiyu_gui::core::common::global_api;

    /// 门禁：五段判据必须真的写进 `.ui`，且本页根为 `Window`（`--hy-start-view` 硬要求）。
    #[test]
    fn m91_flow_probe_wires_all_five_legs() {
        let v = global_api::create_view("ui/ac/m91_flow_probe").expect("view 'ac/m91_flow_probe' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m91_flow_probe empty content");
        assert!(global_api::check_ui_is_window_root("ui/ac/m91_flow_probe"), "根必须是 Window（start_view 覆盖要求）");

        // ① H46：`width: 0` + 三档权重要齐，且行宽定死 1000px（期望 250/500/250 才有唯一解）
        assert!(ui.contains("width: 1000px"), "row width must be fixed 1000px");
        for decl in ["weight: 25", "weight: 50"] {
            assert!(ui.contains(decl), "missing {decl}");
        }
        // ② H47：百分比两档
        for decl in ["width: 25%", "width: 50%"] {
            assert!(ui.contains(decl), "missing {decl}");
        }
        // ③ H49：两枚切图对照——一枚不写、一枚显式声明 background-color
        assert!(ui.contains("assets/image/m91_pill.png"), "missing pill asset");
        assert!(ui.contains("background-color: #f56c6c"), "missing explicit bg pill variant");
        // ④ H48：绑定文本 + wrap_content
        assert!(ui.contains("{{bound_text}}"), "missing bound text placeholder");
        assert!(ui.contains("width: wrap_content"), "missing wrap_content sample");
        // ⑤ H50：未登记视图名必须与 `goto_ghost_view` 里的实参逐字一致
        assert!(ui.contains("@click: \"goto_ghost_view\""), "missing ghost click wiring");

        for id in [
            "fw_col_a",
            "fw_col_b",
            "fw_col_c",
            "fw_pct_a",
            "fw_pct_b",
            "fw_pct_c",
            "fw_pill_plain",
            "fw_pill_bg",
            "fw_bound",
            "fw_ghost",
            "fw_read",
            "fw_out",
        ] {
            assert!(ui.contains(id), "missing probe id {id}");
        }
        for h in ["on_dump", "on_read", "goto_ghost_view"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        // 自动 dump 必须是单次定时器（外部脚本拿坐标的唯一入口，不得退化成重复刷日志）
        assert!(ui.contains("repeat: false"), "auto-dump timer must be one-shot");
        assert!(ui.contains("{{readout_text}}"), "missing display binding {{readout_text}}");
    }

    /// 读数行口径：未命中必须如实报 MISS，不得用声明值顶替实测值。
    #[test]
    fn rect_line_reports_miss_honestly() {
        assert_eq!(rect_line("fw_col_a", Some((16.0, 47.0, 250.0, 96.0))), "fw_col_a: x=16 y=47 w=250 h=96");
        assert!(rect_line("fw_col_a", None).contains("MISS"));
    }

    /// 绑定文案要够长，否则 ④ 段读不出「常量兜底 vs 按文本量宽」的差别。
    #[test]
    fn bound_text_is_long_enough_to_matter() {
        assert!(BOUND_TEXT.chars().count() > 20, "绑定文案太短则 100px 兜底判据失去区分度");
    }
}
