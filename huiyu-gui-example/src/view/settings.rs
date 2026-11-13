//! 应用设置持久化示例（M36·N2 实机页）
//!
//! 演示「写一小撮偏好 → 落盘 → 重启读回」，以及**跨平台口径如实显示**：桌面跨会话持久，
//! Web/Android/iOS **内存降级**（本轮不加 `StorageOps` 槽，见 settings 文档偏差登记 3）。
//!
//! ## 三类持久位
//! 1. **计数（`I64`）**：「计数 +1」累加并 [`settings_flush`] 落盘；重启后 `on_create` 经
//!    [`settings_init`] 读回既有文件，画面显示上次累计值 —— 桌面「kill 中途仍可解析」由
//!    common 侧「先写 `.tmp` 再 `rename`」原子替换保证。
//! 2. **文本（`String`）**：输入框经 `text: {{note_input}}` **双向绑定**回写字段，「保存文本」把
//!    其存进 `note` 键并落盘；重启读回。typed flat-TOML 读写共享 [`common::i18n`] 的引号扫描原语。
//! 3. **持久性诊断**：[`settings_persistent`] 如实报本端是否跨会话持久，非桌面显示「不跨会话持久」。
//!
//! ## 为何用 `flush` 而非节流
//! 演示要「点一下、重启就在」，故每次改动直接 [`settings_flush`] 强制落盘。真实高频写场景应改用
//! common 侧 [`settings::maybe_flush`] 的节流位（距上次 ≥ 阈值才落盘），本门面未暴露该入口。
//!
//! 根为 `VLayout`（非 `Window`）：原地进入、「← 返回首页」走 `navigate_to_view_in_place("ui/ac/launcher")`。
//! UI 见 `assets/ui/ac/settings.ui`。原子写 / 节流 / typed round-trip 的行为在 common `settings` 直测覆盖，
//! 本页只做「实机接线 + 展示逻辑」，纯展示格式化函数拆到文件末尾以便无头单测（不触碰磁盘 / 全局态）。

use tracing::debug;
use huiyu_gui::common::Value;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 本演示使用的 `app_id`：决定配置目录名（`<config_dir>/settings.toml`）。
const APP_ID: &str = "huiyu-example";

/// 计数在 settings 里的键。
const KEY_COUNTER: &str = "counter";
/// 文本在 settings 里的键。
const KEY_NOTE: &str = "note";

/// 设置持久化演示视图模型。
#[view("ui/ac/settings.ui")]
pub struct SettingsDemo {
    /// 计数展示行（`{{counter_text}}`）。
    pub counter_text: String,
    /// 已存文本展示行（`{{note_display}}`）。
    pub note_display: String,
    /// 输入框双向绑定字段（`text: {{note_input}}`）；「保存文本」写入它。
    pub note_input: String,
    /// 持久性口径行（`{{persisted_text}}`）：桌面跨会话持久 / 其它端内存降级。
    pub persisted_text: String,
    /// 当前已存键清单（`{{status_text}}`，供诊断）。
    pub status_text: String,
    /// 命令行应用可读参数（`{{argv_text}}`）：桌面 `argv::pre_parse` 写入，非桌面恒空。
    pub argv_text: String,
}

/// 计数展示行（纯函数，便于无头断言）：`None` ⇒ 尚未累加。
fn counter_line(c: Option<i64>) -> String {
    match c {
        Some(n) => format!("计数 = {n}（重启后仍在）"),
        None => "计数 = 0（尚未累加）".to_string(),
    }
}

/// 已存文本展示行（纯函数）：缺省 / 空串 ⇒ 尚未保存。
fn note_line(n: Option<&str>) -> String {
    match n {
        Some(s) if !s.is_empty() => format!("已存文本：{s}"),
        _ => "已存文本：（尚未保存）".to_string(),
    }
}

/// 持久性口径行（纯函数）：据本端后端如实措辞，不含糊。
fn persisted_line(persistent: bool) -> String {
    if persistent {
        "后端：桌面 · 跨会话持久".to_string()
    } else {
        "后端：本端 · 不跨会话持久（内存降级）".to_string()
    }
}

/// 命令行参数展示行（纯函数）：空表 ⇒ 「无」（非桌面入口未调 `pre_parse` 时的真实态）。
fn argv_line(args: &[String]) -> String {
    if args.is_empty() {
        "（无）".to_string()
    } else {
        args.join(" · ")
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl SettingsDemo {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：初始化存储（桌面按 `APP_ID` 定位并尝试读回既有文件），再刷新展示。
    async fn on_create(&mut self) {
        debug!("[SettingsDemo] View created, app_id={APP_ID}");
        global_api::settings_init(APP_ID);
        self.refresh();
    }

    /// 计数 +1：读旧值（缺省 0）→ 写回 `I64` → 强制落盘 → 刷新。
    #[callback]
    async fn incr(&mut self) {
        let cur = global_api::settings_get(KEY_COUNTER).and_then(|v| v.as_i64()).unwrap_or(0);
        global_api::settings_set(KEY_COUNTER, Value::I64(cur + 1));
        global_api::settings_flush();
        self.refresh();
    }

    /// 计数清零：写 `I64(0)` → 落盘 → 刷新。
    #[callback]
    async fn reset_count(&mut self) {
        global_api::settings_set(KEY_COUNTER, Value::I64(0));
        global_api::settings_flush();
        self.refresh();
    }

    /// 保存文本：把输入框（`note_input`）存进 `note` 键 → 落盘 → 刷新。
    #[callback]
    async fn save_note(&mut self) {
        global_api::settings_set(KEY_NOTE, Value::String(self.note_input.clone()));
        global_api::settings_flush();
        self.refresh();
    }

    /// 清除文本：删除 `note` 键 → 落盘 → 刷新，并清空输入框。
    #[callback]
    async fn clear_note(&mut self) {
        global_api::settings_remove(KEY_NOTE);
        global_api::settings_flush();
        self.note_input.clear();
        self.refresh();
    }

    /// 刷新全部展示行（读全局 settings 派生；纯格式化逻辑见文件头的自由函数）。
    fn refresh(&mut self) {
        let c = global_api::settings_get(KEY_COUNTER).and_then(|v| v.as_i64());
        self.counter_text = counter_line(c);
        let note = global_api::settings_get(KEY_NOTE).and_then(|v| v.as_str().map(|s| s.to_string()));
        self.note_display = note_line(note.as_deref());
        self.persisted_text = persisted_line(global_api::settings_persistent());
        self.status_text = format!("已存键：{}", global_api::settings_keys().join(", "));
        self.argv_text = argv_line(&global_api::app_args());
    }
}

#[cfg(test)]
mod tests {
    use super::{argv_line, counter_line, note_line, persisted_line};
    use huiyu_gui::core::common::global_api;

    /// 门禁：本页须真的把「双向绑定输入 + 计数/文本/持久性展示 + 各回调」写进 `.ui`（不退化成纯静态文本）。
    #[test]
    fn settings_view_is_registered_and_wires_bindings() {
        let v = global_api::create_view("ui/ac/settings").expect("view 'ac/settings' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "settings empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/settings"), "根应为 VLayout");
        // 双向绑定输入框（text 绑定回写模型字段）
        assert!(ui.contains("text: {{note_input}}"), "missing two-way input binding");
        // 展示行绑定
        for b in ["{{counter_text}}", "{{note_display}}", "{{persisted_text}}", "{{status_text}}", "{{argv_text}}"] {
            assert!(ui.contains(b), "missing display binding {b}");
        }
        // 回调齐备
        for h in ["incr", "reset_count", "save_note", "clear_note", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// 展示格式化纯函数的口径（不依赖磁盘 / 全局 settings）：覆盖缺省、有值、空串、持久/降级四态。
    #[test]
    fn display_lines_format_honestly() {
        assert_eq!(counter_line(None), "计数 = 0（尚未累加）");
        assert_eq!(counter_line(Some(7)), "计数 = 7（重启后仍在）");

        assert_eq!(note_line(None), "已存文本：（尚未保存）");
        assert_eq!(note_line(Some("")), "已存文本：（尚未保存）", "空串视同未保存");
        assert_eq!(note_line(Some("hi")), "已存文本：hi");

        assert!(persisted_line(true).contains("跨会话持久"));
        assert!(persisted_line(false).contains("内存降级"), "非桌面须如实显示降级");

        assert_eq!(argv_line(&[]), "（无）", "空表如实显示无（非桌面入口未调 pre_parse）");
        assert_eq!(argv_line(&["a".into(), "b".into()]), "a · b");
    }
}
