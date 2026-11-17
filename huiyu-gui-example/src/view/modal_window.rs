//! M67·H27（advice §31）窗级模态实机页 —— **父视图**侧。
//!
//! 根为 `VLayout`（非 `Window`）：从启动中心原地进入，故父窗就是启动中心那个窗；本页发起的
//! 模态子窗挡的正是它。UI 见 `assets/ui/ac/modal_window.ui`，子窗三页见 `view/modal_child.rs`。
//!
//! ## 本页覆盖的五种声明形态
//! 1. **DSL 声明**：`navigate_to_view("ui/ac/modal_child")`，目标根写 `modal: true`；
//! 2. **API 当前窗为父**：[`global_api::open_modal_view`]，与 DSL 等价；
//! 3. **owner 未命中**：目标根写 `owner: "ui/ac/ghost_not_exist"` ⇒ 告警一次并回落发起窗口；
//! 4. **普通窗对照**：目标根不写 modal ⇒ 模态期间它必须照常可交互（只挡父窗，非应用级模态）；
//! 5. **API 压过 DSL**：拿④那个没写 modal 的窗走 `open_modal_view` ⇒ 照样建立归属。
//!
//! ## 取证口径（与 `documents/ui_automation.md` 一致，不夸大）
//! - **拦截段只能由真实输入验证**：进程内注入（`trigger_widget_event*`）走 `dispatch_event`，
//!   绕过 `Application::handle_inner_event` 这个拦截漏斗 ⇒ 它验得了归属与回抛，验不了拦截。
//!   故「父窗计数 +1」在模态期间应**计数不变且无 `[ModalWindow] parent incr` 日志**，
//!   关掉子窗后再点应恢复；同一时刻对照窗的计数按钮应照常生效（证明输入通道本身没坏）。
//! - **坐标读数**：`on_rects` 经 [`global_api::with_widget_by_id`] 直读各按钮的 `x/y/w/h`
//!   （控件自身字段，与鼠标命中同一坐标系），写进日志前缀 `[ModalWindow] rect`，
//!   供外部脚本 `ClientToScreen` 换算后做真实点击。
//! - **结果回抛**：`on_modal_result` 是固定 handler 名，载荷 `event.text()` = 结果串、
//!   `event.item_data` = 子视图 `ui_name`；✕ 关窗时结果串为空。
//!
//! 纯格式化逻辑拆成文件级自由函数，便于无头单测（不触碰全局态）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::button::Button;
use huiyu_gui::core::component::widget::timer::Timer;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 本页按钮的 DSL id（`on_rects` 逐个读落位；顺序即日志顺序）。
const BUTTON_IDS: [&str; 10] = [
    "mw_home",
    "mw_open_dsl",
    "mw_open_api",
    "mw_open_ghost",
    "mw_open_plain",
    "mw_plain_modal",
    "mw_parent_incr",
    "mw_refresh",
    "mw_rects",
    "mw_reset",
];

/// 父窗计数展示行（纯函数）。
fn clicks_line(n: usize) -> String {
    format!("父窗计数 = {n}（模态期间点它应不变）")
}

/// 结果展示行（纯函数）：`n` 为累计收到次数，`value` 为最近一次结果串。
fn result_line(n: usize, value: &str) -> String {
    if n == 0 {
        "最近结果串：（尚未收到）".to_string()
    } else if value.is_empty() {
        format!("最近结果串：「」（空串 = ✕ / 只关窗路径）· 累计 {n} 次")
    } else {
        format!("最近结果串：「{value}」· 累计 {n} 次")
    }
}

/// 结果来源展示行（纯函数）：`item_data` 缺失时如实显示「未带子视图名」。
fn child_line(child: Option<&str>) -> String {
    match child {
        Some(c) if !c.is_empty() => format!("结果来自：{c}"),
        _ => "结果来自：（未带子视图名）".to_string(),
    }
}

/// 窗级模态演示父视图模型。
#[view("ui/ac/modal_window.ui")]
pub struct ModalWindow {
    /// 父窗计数展示行（`{{clicks_text}}`）。
    pub clicks_text: String,
    /// 最近结果串展示行（`{{result_text}}`）。
    pub result_text: String,
    /// 结果来源展示行（`{{child_text}}`）。
    pub child_text: String,
    /// 归属条数 / 窗口清单诊断行（`{{state_text}}`）。
    pub state_text: String,
    /// 按钮落位读数行（`{{rects_text}}`）。
    pub rects_text: String,
    /// 父窗计数按钮的累计点击次数 —— **拦截判据**：模态期间不应增长。
    pub parent_clicks: usize,
    /// 累计收到的结果回抛次数。
    pub results: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ModalWindow {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：初始化展示行。
    async fn on_create(&mut self) {
        debug!("[ModalWindow] view created");
        self.clicks_text = clicks_line(self.parent_clicks);
        self.result_text = result_line(self.results, "");
        self.child_text = child_line(None);
        self.rects_text = "按钮落位：（点「读按钮坐标」）".to_string();
        self.refresh_state();
    }

    /// ① DSL 声明：目标根写 `modal: true`，走普通导航即建立归属。
    #[callback]
    async fn on_open_dsl(&mut self) {
        debug!("[ModalWindow] open by DSL decl: ui/ac/modal_child");
        global_api::get_instance().navigate_to_view("ui/ac/modal_child");
        self.arm_refresh();
    }

    /// ② API 当前窗为父：父窗身份在**发起那一刻**定格（等新窗建好焦点已转移）。
    #[callback]
    async fn on_open_api(&mut self) {
        debug!("[ModalWindow] open by API: ui/ac/modal_child");
        global_api::open_modal_view("ui/ac/modal_child");
        self.arm_refresh();
    }

    /// ③ owner 指名不存在的视图：应告警一次并回落发起窗口（模态仍成立）。
    #[callback]
    async fn on_open_ghost(&mut self) {
        debug!("[ModalWindow] open with ghost owner: ui/ac/modal_child_wait");
        global_api::get_instance().navigate_to_view("ui/ac/modal_child_wait");
        self.arm_refresh();
    }

    /// ④ 普通窗对照：DSL 没写 modal ⇒ 不建立归属，模态期间它照常可交互。
    #[callback]
    async fn on_open_plain(&mut self) {
        debug!("[ModalWindow] open plain window: ui/ac/modal_plain");
        global_api::get_instance().navigate_to_view("ui/ac/modal_plain");
        self.arm_refresh();
    }

    /// ⑤ API 压过 DSL：同一个没写 modal 的窗改走 `open_modal_view` ⇒ 应建立归属。
    #[callback]
    async fn on_plain_modal(&mut self) {
        debug!("[ModalWindow] open plain window AS MODAL by API: ui/ac/modal_plain");
        global_api::open_modal_view("ui/ac/modal_plain");
        self.arm_refresh();
    }

    /// 父窗计数 +1：**拦截判据**。模态期间本回调不应被跑到（日志无此行、计数不变）。
    #[callback]
    async fn on_parent_incr(&mut self) {
        self.parent_clicks += 1;
        debug!("[ModalWindow] parent incr -> {}", self.parent_clicks);
        self.clicks_text = clicks_line(self.parent_clicks);
    }

    /// 刷新诊断读数：归属条数 + 窗口清单 + 当前视图/窗口。
    #[callback]
    async fn on_refresh(&mut self) {
        self.refresh_state();
        self.clicks_text = clicks_line(self.parent_clicks);
    }

    /// 读本页各按钮的实际落位并写日志（供外部自动化换算屏幕坐标做真实点击），
    /// 同时刷一次归属读数：本回调也是 [`arm_refresh`] 重新武装后的落点。
    #[callback]
    async fn on_rects(&mut self) {
        self.dump_rects();
        self.refresh_state();
    }

    /// 清零结果计数与展示（父窗计数不清零：它要跨模态前后对照）。
    #[callback]
    async fn on_reset(&mut self) {
        self.results = 0;
        self.result_text = result_line(0, "");
        self.child_text = child_line(None);
        debug!("[ModalWindow] result readout reset");
    }

    /// 模态结果回抛（固定 handler 名，由框架按名直投，不吃视图重建）。
    ///
    /// 载荷：`event.text()` = 结果串（✕ / 只关窗为 `""`）、`event.item_data` = 子视图 `ui_name`。
    #[callback]
    async fn on_modal_result(&mut self, event: &Event) {
        let value = event.text();
        let child = event.item_data.clone();
        self.results += 1;
        debug!(
            "[ModalWindow] modal result #{} value='{}' child={:?} widget_id={}",
            self.results, value, child, event.widget_id
        );
        self.result_text = result_line(self.results, &value);
        self.child_text = child_line(child.as_deref());
        self.refresh_state();
        // 收到结果后顺手重读一次落位：父窗在模态期间可能 resize 过，外部取证脚本需要新坐标。
        self.dump_rects();
    }

    /// 逐个读按钮落位并写日志（前缀 `[ModalWindow] rect`）+ 刷新页面读数行。
    fn dump_rects(&mut self) {
        let mut lines = Vec::new();
        for id in BUTTON_IDS {
            let mut got = None;
            let hit = global_api::with_widget_by_id::<Button, _>(id, |b| {
                got = Some((b.x, b.y, b.width, b.height));
            });
            match (hit, got) {
                (true, Some((x, y, w, h))) => {
                    debug!("[ModalWindow] rect id={id} x={x} y={y} w={w} h={h}");
                    lines.push(format!("{id}=({x},{y},{w},{h})"));
                }
                _ => {
                    debug!("[ModalWindow] rect id={id} MISS");
                    lines.push(format!("{id}=MISS"));
                }
            }
        }
        self.rects_text = format!("按钮落位：{}", lines.join(" · "));
    }

    /// 开窗后重新武装本页的**单次** dump 定时器（`mw_dump`，interval 900 / repeat: false）。
    ///
    /// 为何不在开窗回调里立即刷新：实测归属建立发生在 `navigate_to_view` / `open_modal_view`
    /// **返回之后**（新窗视图注册阶段，晚几毫秒），开窗当下读到的条数仍是 0。
    /// 定时器到点后 `on_rects` 会同时重读按钮落位与归属读数，页面与日志都拿到真值；
    /// 模态期间父窗只是**收不到输入**，渲染与定时器节拍照常走，所以这条路径不会被拦截影响。
    fn arm_refresh(&self) {
        let hit = global_api::with_widget_by_id::<Timer, _>("mw_dump", |t| t.start());
        debug!("[ModalWindow] re-arm dump timer -> {hit}");
    }

    /// 诊断行：归属条数 / 全部窗口 id / 当前视图与窗口（如实读全局态，不猜）。
    fn refresh_state(&mut self) {
        self.state_text = format!(
            "模态归属条数 = {} · 窗口 = {:?} · 当前视图 = {:?} · 当前窗口 = {:?}",
            global_api::modal_active_count(),
            global_api::get_all_window_ids(),
            global_api::get_current_view_id(),
            global_api::get_current_window_id(),
        );
        debug!("[ModalWindow] state {}", self.state_text);
        // 另落一条纯 ASCII 诊断行：取证脚本必须 ASCII-only（PS 5.1 把无 BOM 文件当 ANSI 读），
        // 匹配不了上面那行中文；本行只供脚本/人工对账归属条数与窗口清单。
        debug!(
            "[ModalWindow] modal_active_count={} windows={:?}",
            global_api::modal_active_count(),
            global_api::get_all_window_ids()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{child_line, clicks_line, result_line};
    use huiyu_gui::core::common::global_api;

    /// 门禁：父页须真的把五种入口 + 拦截判据按钮 + 结果 handler 接进 `.ui`（不退化成静态文本）。
    #[test]
    fn modal_window_view_is_registered_and_wires_all_entries() {
        let v = global_api::create_view("ui/ac/modal_window")
            .expect("view 'ac/modal_window' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "modal_window empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/modal_window"), "父页根应为 VLayout（原地进入，父窗＝启动中心窗）");
        for h in [
            "on_open_dsl", "on_open_api", "on_open_ghost", "on_open_plain", "on_plain_modal",
            "on_parent_incr", "on_refresh", "on_rects", "on_reset", "goto_examples_home",
        ] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        for b in ["{{clicks_text}}", "{{result_text}}", "{{child_text}}", "{{state_text}}", "{{rects_text}}"] {
            assert!(ui.contains(b), "missing display binding {b}");
        }
        // 单次定时自动 dump 按钮落位：外部取证脚本拿坐标的唯一入口（不得退化成重复定时器）
        assert!(ui.contains("repeat: false"), "auto-dump timer must be one-shot");
        assert!(ui.contains("@triggered: \"on_rects\""), "auto-dump must call on_rects");
        // 结果 handler 名固定，页面侧不必在 DSL 里声明（框架按名直投），但模型必须实现它：
        // 这里以「父页存在」为前提，真正的派发门禁在 core 的 window::modal 单测里。
    }

    /// 展示格式化纯函数口径：空串结果必须如实显示为「✕ / 只关窗路径」，不含糊成「无结果」。
    #[test]
    fn display_lines_format_honestly() {
        assert!(clicks_line(0).contains("父窗计数 = 0"));
        assert!(clicks_line(3).contains("父窗计数 = 3"));

        assert!(result_line(0, "").contains("尚未收到"));
        assert!(result_line(1, "").contains("空串"), "✕ 路径须如实标注");
        assert!(result_line(2, "saved:42").contains("saved:42"));
        assert!(result_line(2, "saved:42").contains("累计 2 次"));

        assert_eq!(child_line(Some("ui/ac/modal_child")), "结果来自：ui/ac/modal_child");
        assert!(child_line(None).contains("未带子视图名"));
        assert!(child_line(Some("")).contains("未带子视图名"));
    }
}