//! 模态引导实机演示页 —— **主视图**侧。
//!
//! 起窗引导门面已移除；本页只演示标准模态链路：页内按钮调用
//! [`global_api::open_modal_view`] 打开 [`m107_bootstrap_guard`]，子窗关闭后由
//! `on_modal_result` 接收结果串。可直接用 `--hy-start-view=ui/ac/m107_bootstrap_main`
//! 进入本页，再点击按钮。
//!
//! 结果仍分三档：`accepted` / `rejected` / 其它（含 ✕ 关闭的空串）。

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 引导子窗的 ui_name：由页内按钮通过 `open_modal_view` 打开。
pub const M107_GUARD_UI: &str = "ui/ac/m107_bootstrap_guard";

/// 主页的 ui_name。
pub const M107_MAIN_UI: &str = "ui/ac/m107_bootstrap_main";

/// 把结果串归到三档（纯函数）：`accepted` / `rejected` / 其它（含空串）视为取消。
///
/// 空串**必须**归取消而非「未知」——框架 ✕ 关窗与 `close_current_window` 都走空串路径，
/// 语义就是「用户没给结论」；把它当未知会让业务无从判断。
fn bucket_result(value: &str) -> Bucket {
    match value {
        "accepted" => Bucket::Accept,
        "rejected" => Bucket::Reject,
        _ => Bucket::Cancel,
    }
}

/// 结果分档枚举（内部用；单测直接断三档计数各归其位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bucket {
    Accept,
    Reject,
    Cancel,
}

/// 状态读数（纯函数）：累计计数与最新结果一并列出。
fn status_line(results: usize, last: &str, child: Option<&str>, accept: i32, reject: i32, cancel: i32) -> String {
    if results == 0 {
        return "（尚无引导结果）\n点击「打开引导」按钮，通过 open_modal_view 打开模态子窗。"
            .to_string();
    }
    let shown = if last.is_empty() { "「」（✕ / 只关窗）" } else { &format!("「{last}」") };
    let src = match child {
        Some(c) if !c.is_empty() => c.to_string(),
        _ => "（未带子视图名）".to_string(),
    };
    format!(
        "累计 {results} 次 · 最近结果 = {shown} · 来自 = {src}\n分档：同意 = {accept} · 拒绝 = {reject} · 取消/✕ = {cancel}"
    )
}

/// 主视图模型：手动打开模态引导的落位页。
#[view("ui/ac/m107_bootstrap_main.ui")]
pub struct M107BootstrapMain {
    /// 引导结果读数（`{{status_text}}`）。由 `on_init` 播种、`on_modal_result` 改写。
    pub status_text: String,
    /// 累计收到回抛次数（`{{results_text}}` 展示；`#[default]` 无 = 走 `usize::default() == 0`）。
    pub results: usize,
    /// 同意档位计数；`#[default = "0"]` 示范 advice §5.2 字段初值。
    #[default = "0"]
    pub accept_count: i32,
    /// 拒绝档位计数。
    #[default = "0"]
    pub reject_count: i32,
    /// 取消/✕ 档位计数（空串路径归此档）。
    #[default = "0"]
    pub cancel_count: i32,
    /// 最近一次结果串（仅诊断用；页内以 `status_text` 汇总显示）。
    pub last_value: String,
    /// 最近一次子视图 ui_name。
    pub last_child: Option<String>,
}

/// advice §5.2 同步生命周期钩子：`#[view]` 生成的 `new()` 里 `Self::default()` 之后自动调一次。
/// 这里用它把首屏引导语播种好，业务无需在 `on_create` 首行重复写。
impl M107BootstrapMain {
    fn on_init(&mut self) {
        self.status_text = status_line(self.results, &self.last_value, self.last_child.as_deref(), self.accept_count, self.reject_count, self.cancel_count);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M107BootstrapMain {
    async fn on_create(&mut self) {
        debug!(
            "[M107Main] view created; status seeded by on_init, results={} accept={} reject={} cancel={}",
            self.results, self.accept_count, self.reject_count, self.cancel_count
        );
    }

    /// 固定 handler 名：模态子窗关闭时框架按名直投本回调（`event.text()` = 结果串、
    /// `event.item_data` = 子视图 ui_name）；✕ 与 `close_current_window` 都走空串路径。
    #[callback]
    async fn on_modal_result(&mut self, event: &Event) {
        let value = event.text();
        let child = event.item_data.clone();
        self.results += 1;
        self.last_value = value.clone();
        self.last_child = child.clone();
        match bucket_result(&value) {
            Bucket::Accept => self.accept_count += 1,
            Bucket::Reject => self.reject_count += 1,
            Bucket::Cancel => self.cancel_count += 1,
        }
        self.status_text = status_line(self.results, &self.last_value, self.last_child.as_deref(), self.accept_count, self.reject_count, self.cancel_count);
        debug!(
            "[M107Main] modal result #{} value='{}' child={:?} -> accept={} reject={} cancel={}",
            self.results, value, child, self.accept_count, self.reject_count, self.cancel_count
        );
    }

    /// 「打开引导」：走标准 [`global_api::open_modal_view`] 模态链路。
    #[callback]
    async fn retrigger_guard(&mut self) {
        debug!("[M107Main] open guard via open_modal_view");
        global_api::open_modal_view(M107_GUARD_UI);
    }

    /// 「← 返回首页」：本页根为 Window，回启动中心走 `navigate_to_view` 即新开一个窗；
    /// 若要保持单窗，用 `navigate_to_view_in_place`（此处演示前者）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view("ui/ac/launcher");
    }
}

#[cfg(test)]
mod tests {
    use super::{bucket_result, status_line, Bucket, M107BootstrapMain, M107_GUARD_UI, M107_MAIN_UI};
    use huiyu_gui::core::common::global_api;

    /// 门禁：主视图注册、根为 `Window`、`{{status_text}}` / `{{results_text}}` / 三计数绑定齐备、
    /// 三个回调（`on_modal_result` 固定名 / `retrigger_guard` / `goto_examples_home`）都接进 DSL。
    #[test]
    fn m107_main_wires_bootstrap_modal_result_flow() {
        let v = global_api::create_view(M107_MAIN_UI).unwrap_or_else(|| panic!("view '{M107_MAIN_UI}' not registered"));
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m107_bootstrap_main 内容非空");
        assert!(global_api::check_ui_is_window_root(M107_MAIN_UI), "主视图根必须是 Window（--hy-start-view 硬要求）");
        for b in ["{{status_text}}", "{{accept_count}}", "{{reject_count}}", "{{cancel_count}}"] {
            assert!(ui.contains(b), "missing display binding {b}");
        }
        // `{{results}}` 是 usize 字段的直接绑定（Display + FromStr 天然满足 DSL 契约）
        assert!(ui.contains("{{results}}"), "missing display binding {{results}}");
        for cb in ["retrigger_guard", "goto_examples_home"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 固定 handler 名 `on_modal_result` 由框架按名直投，**不必**在 DSL 里挂 `@triggered`；
        // 这里以「模型侧实现了它」为准——真正的派发门禁在 core 的 window::modal 单测里。
        assert!(ui.contains(M107_GUARD_UI) || ui.contains("m107_bootstrap_guard"), "主页应显式点名引导子视图 ui_name，方便肉眼对齐");
    }

    /// 三档分桶纯函数口径：`accepted`/`rejected` 各归其位；**空串与其它字符串一律归取消**——
    /// 不得把 ✕/只关窗路径糊成未知。
    #[test]
    fn bucket_result_maps_three_paths_honestly() {
        assert_eq!(bucket_result("accepted"), Bucket::Accept);
        assert_eq!(bucket_result("rejected"), Bucket::Reject);
        assert_eq!(bucket_result(""), Bucket::Cancel, "✕ / 只关窗路径必须归取消");
        assert_eq!(bucket_result("weird"), Bucket::Cancel, "未知串不得假装是同意或拒绝");
    }

    /// 状态读数纯函数：`results=0` 明示「尚无引导结果」；有结果时同时列出累计、最近串（空串如实标 ✕）
    /// 与三档计数——不能只显最新一次而把分档吞掉。
    #[test]
    fn status_line_reads_all_three_counters() {
        let s0 = status_line(0, "", None, 0, 0, 0);
        assert!(s0.contains("尚无引导结果"), "零态须明示");
        let s1 = status_line(3, "", Some("ui/ac/m107_bootstrap_guard"), 1, 1, 1);
        assert!(s1.contains("「」") && s1.contains("✕"), "空串结果必须如实标 ✕ / 只关窗");
        assert!(s1.contains("同意 = 1") && s1.contains("拒绝 = 1") && s1.contains("取消/✕ = 1"));
        let s2 = status_line(4, "accepted", Some("ui/ac/m107_bootstrap_guard"), 2, 1, 1);
        assert!(s2.contains("「accepted」"), "非空结果串要原样回填");
        assert!(s2.contains("ui/ac/m107_bootstrap_guard"), "带子视图名时须显示");
    }

    /// advice §5.2 `#[default = "0"]` 端到端展开：三计数器 `Default::default()` 后为 0；
    /// `on_init` 已把 `status_text` 播种成零态文案。
    #[test]
    fn default_lit_seeds_zero_and_on_init_seeds_status() {
        let v = M107BootstrapMain::default();
        assert_eq!(v.accept_count, 0, "#[default = \"0\"] i32 应经 FromStr 折成 0");
        assert_eq!(v.reject_count, 0);
        assert_eq!(v.cancel_count, 0);
        let n = M107BootstrapMain::new();
        assert!(n.status_text.contains("尚无引导结果"), "on_init 应播种 status_text，实得: {:?}", n.status_text);
    }
}
