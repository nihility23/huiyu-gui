//! M67·H27（advice §31）窗级模态实机页 —— **子窗**三页。
//!
//! 三页根都是 `Window`（⇒ `navigate_to_view` 会真新开顶层窗），差别只在模态声明：
//! - [`ModalChild`]（`ui/ac/modal_child`）：`modal: true`，不写 owner ⇒ 父窗取发起导航的窗口。
//!   两条回抛路径都在此页：「确定」自报 `saved:42`、「取消」只关窗（与标题栏 ✕ 汇流，结果串为空）。
//! - [`ModalChildWait`]（`ui/ac/modal_child_wait`）：`modal: true` + `owner: "ui/ac/ghost_not_exist"`
//!   ⇒ 反查落空，应**告警一次并回落发起窗口**（不是静默不模态）。只放「确定」一个出口，
//!   ✕ 路径与「模态期间 resize 父窗不丢结果」都由外部脚本驱动本页取证。
//! - [`ModalPlain`]（`ui/ac/modal_plain`）：**不写** modal 的普通独立窗，双重用途：
//!   ④ 普通打开时作「只挡父窗」的对照组（模态期间它必须照常可交互）；
//!   ⑤ 被 `open_modal_view` 打开时验证 **API 意图压过 DSL**。
//!   它的「自报结果」按钮把 [`global_api::close_modal_view_with_result`] 的**返回值**显示出来：
//!   非模态子窗调用应返 `false` 且**不关窗**（不会误关普通窗口）。
//!
//! 父视图侧见 `view/modal_window.rs`；口径与边界见 `documents/application.md` §3.1。

use tracing::debug;
use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::button::Button;
use huiyu_gui::huiyu_gui_macros::view;

/// 把一组按钮的实际落位写进日志（前缀 `[<tag>] rect`），供外部自动化脚本换算屏幕坐标。
///
/// 为何需要它：取证脚本必须 ASCII-only（Windows PowerShell 5.1 把无 BOM 文件当 ANSI 读），
/// 无法拿中文按钮文案去匹配渲染日志；改由页面自己按 DSL `id` 直读控件几何并落日志，
/// 脚本只认 `id=` 这个 ASCII 键。读数取自控件自身字段，与鼠标命中同一坐标系。
fn dump_button_rects(tag: &str, ids: &[&str]) {
    for id in ids {
        let mut got = None;
        let hit = global_api::with_widget_by_id::<Button, _>(id, |b| {
            got = Some((b.x, b.y, b.width, b.height));
        });
        match (hit, got) {
            (true, Some((x, y, w, h))) => debug!("[{tag}] rect id={id} x={x} y={y} w={w} h={h}"),
            _ => debug!("[{tag}] rect id={id} MISS"),
        }
    }
}

/// 子窗计数展示行（纯函数）。
fn child_clicks_line(n: usize) -> String {
    format!("子窗计数 = {n}（子窗自己不被挡）")
}

/// 对照窗计数展示行（纯函数）。
fn plain_clicks_line(n: usize) -> String {
    format!("对照计数 = {n}（模态期间本窗应照常可点）")
}

/// 「自报结果」返回值展示行（纯函数）：如实区分「不是模态子窗」与「已自报并关窗」。
fn fake_result_line(hit: bool) -> String {
    if hit {
        "close_modal_view_with_result → true（我是模态子窗，已写结果并关窗）".to_string()
    } else {
        "close_modal_view_with_result → false（我不是模态子窗，未关窗）".to_string()
    }
}

// ==================== ① DSL 声明的模态子窗 ====================

/// DSL `modal: true` 的模态子窗。
#[view("ui/ac/modal_child.ui")]
pub struct ModalChild {
    /// 子窗计数展示行（`{{child_clicks_text}}`）。
    pub child_clicks_text: String,
    /// 子窗自身计数 —— 证明拦截只命中父窗、子窗照常可交互。
    pub child_clicks: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ModalChild {
    async fn on_create(&mut self) {
        debug!("[ModalChild] view created");
        self.child_clicks_text = child_clicks_line(self.child_clicks);
    }

    /// 子窗计数 +1：模态期间本回调**应当**照常跑到（子窗不在拦截范围内）。
    #[callback]
    async fn on_child_incr(&mut self) {
        self.child_clicks += 1;
        debug!("[ModalChild] child incr -> {}", self.child_clicks);
        self.child_clicks_text = child_clicks_line(self.child_clicks);
    }

    /// 「确定」：自报结果并关窗（先定窗再写结果，定不到窗就整个放弃）。
    #[callback]
    async fn on_ok(&mut self) {
        let hit = global_api::close_modal_view_with_result("saved:42");
        debug!("[ModalChild] close_modal_view_with_result('saved:42') -> {hit}");
    }

    /// 「取消」：只关窗不带结果 —— 与点标题栏 ✕ 汇流于 `CloseRequested`，父视图收到空串。
    #[callback]
    async fn on_cancel(&mut self) {
        debug!("[ModalChild] cancel: close window without result");
        Application::close_current_window();
    }

    /// 单次定时触发：dump 本窗按钮落位（只读几何，不驱动任何业务回调）。
    #[callback]
    async fn on_rects(&mut self) {
        dump_button_rects("ModalChild", &["mc_incr", "mc_ok", "mc_cancel"]);
    }
}

// ==================== ③ owner 未命中的模态子窗 ====================

/// `modal: true` + `owner` 指名不存在视图的模态子窗（诊断支）。
#[view("ui/ac/modal_child_wait.ui")]
pub struct ModalChildWait;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ModalChildWait {
    async fn on_create(&mut self) {
        debug!("[ModalChildWait] view created (owner 应告警一次并回落发起窗口)");
    }

    /// 「确定」：自报 `wait:7` 并关窗。父窗在模态期间 resize 过也应收到（按名直投不吃重建）。
    #[callback]
    async fn on_ok(&mut self) {
        let hit = global_api::close_modal_view_with_result("wait:7");
        debug!("[ModalChildWait] close_modal_view_with_result('wait:7') -> {hit}");
    }

    /// 单次定时触发：dump 本窗按钮落位。
    #[callback]
    async fn on_rects(&mut self) {
        dump_button_rects("ModalChildWait", &["mw_wait_ok"]);
    }
}

// ==================== ④⑤ 未声明模态的普通独立窗 ====================

/// DSL 未写 modal 的普通独立窗（对照组 / API 优先验证载体）。
#[view("ui/ac/modal_plain.ui")]
pub struct ModalPlain {
    /// 对照计数展示行（`{{plain_clicks_text}}`）。
    pub plain_clicks_text: String,
    /// 「自报结果」返回值展示行（`{{fake_text}}`）。
    pub fake_text: String,
    /// 对照窗自身计数。
    pub plain_clicks: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl ModalPlain {
    async fn on_create(&mut self) {
        debug!("[ModalPlain] view created");
        self.plain_clicks_text = plain_clicks_line(self.plain_clicks);
        self.fake_text = "自报结果返回值：（尚未调用）".to_string();
    }

    /// 对照计数 +1：别的窗模态期间本回调**应当**照常跑到（只挡父窗，不是应用级模态）。
    #[callback]
    async fn on_plain_incr(&mut self) {
        self.plain_clicks += 1;
        debug!("[ModalPlain] plain incr -> {}", self.plain_clicks);
        self.plain_clicks_text = plain_clicks_line(self.plain_clicks);
    }

    /// 「自报结果」：把返回值如实显示出来。非模态子窗应返 false 且不关窗。
    #[callback]
    async fn on_fake_result(&mut self) {
        let hit = global_api::close_modal_view_with_result("plain:1");
        debug!("[ModalPlain] close_modal_view_with_result('plain:1') -> {hit}");
        self.fake_text = fake_result_line(hit);
    }

    /// 单次定时触发：dump 本窗按钮落位。
    #[callback]
    async fn on_rects(&mut self) {
        dump_button_rects("ModalPlain", &["mp_incr", "mp_fake"]);
    }
}

#[cfg(test)]
mod tests {
    use super::{child_clicks_line, fake_result_line, plain_clicks_line};
    use huiyu_gui::core::common::global_api;

    /// 门禁：三个子窗都必须是 `Window` 根（否则导航变成原地替换，模态声明会被忽略并告警）。
    #[test]
    fn modal_children_are_window_root_and_declare_as_expected() {
        for name in ["ui/ac/modal_child", "ui/ac/modal_child_wait", "ui/ac/modal_plain"] {
            let v = global_api::create_view(name).unwrap_or_else(|| panic!("view '{name}' not registered"));
            let ui = v.get_ui_content();
            assert!(!ui.trim().is_empty(), "{name} empty content");
            assert!(global_api::check_ui_is_window_root(name), "{name} 根必须是 Window");
            assert!(ui.contains("persistent-layer: none"), "{name} 弹层窗不应叠常驻导航条");
            assert!(ui.contains("repeat: false"), "{name} 需单次定时自动 dump 按钮落位供外部取证");
            assert!(ui.contains("on_rects"), "{name} 缺少落位 dump 回调");
        }

        let dsl_view = global_api::create_view("ui/ac/modal_child").unwrap();
        let dsl = dsl_view.get_ui_content();
        assert!(dsl.contains("modal: true"), "DSL 形态必须写 modal: true");
        assert!(dsl.contains("on_ok") && dsl.contains("on_cancel"), "两条回抛路径的出口都要在");
        assert!(dsl.contains("on_child_incr"), "子窗自身交互判据缺失");

        let wait_view = global_api::create_view("ui/ac/modal_child_wait").unwrap();
        let wait = wait_view.get_ui_content();
        assert!(wait.contains("modal: true"), "owner 诊断页仍须声明模态");
        assert!(wait.contains("owner: \"ui/ac/ghost_not_exist\""), "owner 必须指向不存在的视图");
        assert!(wait.contains("on_ok"), "缺少自报结果出口");

        let plain_view = global_api::create_view("ui/ac/modal_plain").unwrap();
        let plain = plain_view.get_ui_content();
        assert!(!plain.contains("modal: true"), "对照窗不得声明模态（否则验不了 API 优先与只挡父窗）");
        assert!(plain.contains("on_plain_incr") && plain.contains("on_fake_result"), "对照窗两个判据按钮都要在");
    }

    /// 展示格式化纯函数口径：返回值必须如实区分 true/false，不含糊。
    #[test]
    fn display_lines_format_honestly() {
        assert!(child_clicks_line(2).contains("子窗计数 = 2"));
        assert!(plain_clicks_line(5).contains("对照计数 = 5"));
        assert!(fake_result_line(true).contains("true"));
        assert!(fake_result_line(false).contains("false"));
        assert!(fake_result_line(false).contains("未关窗"), "非模态子窗调用不得误关窗");
    }
}