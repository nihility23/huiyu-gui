//!  声明式 Action 注册表（进程级）。
//!
//! 视图内以结构标签 `Action { id/text/shortcut/on-trigger }` 声明一段可复用动作，
//! 构建期（`WidgetFactory::register_view_with_box`）由 `collect_action_definitions` 从组件树
//! **摘除**这些节点并登记进本模块的进程级表；`Button`/`MenuItem`/`ToolButton` 以 `action:`
//! 引用同一 id，折叠成同一 `@click` handler（+ 菜单 `shortcut:` 提示），实现「三处引用同一
//! id ⇒ 触发同一 handler + 同一快捷键」（roadmap 判据 3）。
//!
//! 边界（诚实标注）：
//! - `Action` **非可视件**——无工厂臂、无布局 tag，走 `Menu`/`MenuItem` 那类 reserved-tag 通道；
//!   对 roadmap「五处同步 ⇒ ①②全适用」作偏差登记。
//! - 定义随**进程**存续（与其承载的 `GLOBAL_SHORTCUTS` 同生命周期），**不随视图销毁自动反注册**：
//!   同一 `ui_name` 多开窗口 / 重导航时按名删除会误删仍存活的共享定义。`unregister_actions_of_view`
//!   仅供测试/显式清理，未接入销毁链。

use std::collections::HashMap;
use std::sync::Mutex;

use once_cell::sync::Lazy;

/// 一段声明式动作定义（`Action` 标签的构建期产物）。
#[derive(Clone, Debug, PartialEq)]
pub struct ActionDef {
    /// 动作 id（引用键，`action: "<id>"`）。
    pub id: String,
    /// 动作文本（供 Button/MenuItem 文本缺省回落）。
    pub text: String,
    /// 快捷键原文（如 `"Ctrl+S"`）；`None` 表示无快捷键。
    pub shortcut: Option<String>,
    /// 触发回调 handler 名（`on-trigger` 值），即三消费折叠后的 `@click` 目标。
    pub handler: String,
    /// 归属视图（`ui_name`），供显式反注册/测试清理。
    pub owner: String,
}

/// 进程级 action 注册表：`id -> ActionDef`。
static ACTION_REGISTRY: Lazy<Mutex<HashMap<String, ActionDef>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 登记一个 Action 定义。**重复 id ⇒ 保留先者**（roadmap 判据，不 panic）。
/// 完全相同的重复定义（同一视图重复建件/孤儿视图预跑）静默幂等返回 `false`；
/// 仅当内容不同时 `warn` 诊断，避免正常重建刷屏。
/// 返回 `true` 表示本次登记生效（新 id）；`false` 表示撞名、保留既有定义。
pub fn register_action(def: ActionDef) -> bool {
    let mut map = ACTION_REGISTRY.lock().unwrap();
    if let Some(existing) = map.get(&def.id) {
        if *existing == def {
            return false;
        }
        tracing::warn!(
            "Action id '{}' 重复登记：保留先者 (handler={:?})、忽略后来者 (handler={:?})",
            def.id,
            existing.handler,
            def.handler,
        );
        return false;
    }
    map.insert(def.id.clone(), def);
    true
}

/// 按 id 取定义（clone 返回，不持锁跨调用点）。
pub fn get_action(id: &str) -> Option<ActionDef> {
    ACTION_REGISTRY.lock().unwrap().get(id).cloned()
}

/// 按归属 `owner`（`ui_name`）反注册其全部 Action 定义。
/// ⚠ 如模块头所述：本函数**不接入视图销毁链**（避免同 ui_name 多窗/重导航误删），仅供测试
/// 与显式清理。已登记的 `GLOBAL_SHORTCUTS` 组合键不在此回收（该表本就不随视图销毁清理）。
pub fn unregister_actions_of_view(owner: &str) {
    let mut map = ACTION_REGISTRY.lock().unwrap();
    map.retain(|_, d| d.owner != owner);
}

/// 把 DSL 里的快捷键文本（如 `"Ctrl+S"`、`"ctrl+shift+d"`、`"Alt+F4"`、`"Ctrl+Enter"`）
/// 归一成框架 combo 口径：前缀固定顺序 `Ctrl+` `Shift+` `Alt+`、基础键字母小写、命名键/功能键
/// 保持首字母大写（`Enter`/`F4`），与运行期 `app.rs::combo_key_label` 产出的组合编码严格一致，
/// 使声明式 Action 的 `register_global_shortcut` 能被 `dispatch_global_key` 命中同一条分支。
///
/// 修饰键别名：`ctrl`/`control`/`cmd`/`command`/`meta`/`super`/`win`→Ctrl，
/// `shift`→Shift，`alt`/`option`/`opt`→Alt。分隔符支持 `+`/`-`/空格。
/// 边界：不处理裸减号作键（`Ctrl+-` 里的 `-` 会被当分隔符吞掉）——超出  最小集。
pub fn normalize_shortcut(s: &str) -> String {
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    let mut base: Option<String> = None;
    for tok in s.split(['+', '-', ' ']).map(|t| t.trim()).filter(|t| !t.is_empty()) {
        let lower = tok.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" | "cmd" | "command" | "meta" | "super" | "win" => ctrl = true,
            "shift" => shift = true,
            "alt" | "option" | "opt" => alt = true,
            _ => {
                let single = tok.chars().count() == 1;
                let func_num = lower.strip_prefix('f').filter(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()));
                base = Some(if single {
                    // 单字符基础键：小写（与 combo_key_label 对可打印字符的产出一致）。
                    lower.clone()
                } else if let Some(rest) = func_num {
                    // 功能键 Fn → F<n>。
                    format!("F{}", rest)
                } else {
                    canonical_named_key(&lower).unwrap_or_else(|| capitalize(&lower))
                });
            }
        }
    }
    let b = base.unwrap_or_default();
    let mut out = String::new();
    if ctrl {
        out.push_str("Ctrl+");
    }
    if shift {
        out.push_str("Shift+");
    }
    if alt {
        out.push_str("Alt+");
    }
    out.push_str(&b);
    out
}

/// 命名键规范化：与 `app.rs::named_key_to_name` 的产出串逐字对齐（方向键等复合名须整体匹配）。
fn canonical_named_key(lower: &str) -> Option<String> {
    let canon = match lower {
        "enter" | "return" => "Enter",
        "tab" => "Tab",
        "escape" | "esc" => "Escape",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "space" => " ",
        "home" => "Home",
        "end" => "End",
        "left" | "arrowleft" => "ArrowLeft",
        "right" | "arrowright" => "ArrowRight",
        "up" | "arrowup" => "ArrowUp",
        "down" | "arrowdown" => "ArrowDown",
        _ => return None,
    };
    Some(canon.to_string())
}

/// 首字母大写、其余小写（未知命名键的兜底规范化，如 `"pageup"`→`"Pageup"`）。
fn capitalize(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + ch.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_shortcut_matches_combo_key_label() {
        // 单字母小写 + 前缀固定顺序 Ctrl/Shift/Alt。
        assert_eq!(normalize_shortcut("Ctrl+S"), "Ctrl+s");
        assert_eq!(normalize_shortcut("ctrl+s"), "Ctrl+s");
        assert_eq!(normalize_shortcut("Shift+Ctrl+D"), "Ctrl+Shift+d");
        assert_eq!(normalize_shortcut("Alt F4"), "Alt+F4");
        assert_eq!(normalize_shortcut("Control+F12"), "Ctrl+F12");
        // 命名键与运行期对齐。
        assert_eq!(normalize_shortcut("Ctrl+Enter"), "Ctrl+Enter");
        assert_eq!(normalize_shortcut("Ctrl+ArrowLeft"), "Ctrl+ArrowLeft");
        // cmd/meta 兜底映射到 Ctrl。
        assert_eq!(normalize_shortcut("Cmd+K"), "Ctrl+k");
    }

    #[test]
    fn register_and_get_roundtrip_keeps_first_on_dup() {
        // 用**唯一 id**（进程级表、并行测试共享）规避跨测试串扰，不做大范围 clear（否则会抹掉
        // `widget_factory` 侧并发登记的条目）。
        let id = "__k3_roundtrip_action__";
        let first = ActionDef {
            id: id.into(),
            text: "保存".into(),
            shortcut: Some("Ctrl+S".into()),
            handler: "on_save".into(),
            owner: "view_a".into(),
        };
        assert!(register_action(first.clone()), "首次登记应生效");
        assert_eq!(get_action(id), Some(first.clone()));
        // 重复 id ⇒ 保留先者（handler 仍是 on_save），返回 false。
        let later = ActionDef {
            handler: "on_other".into(),
            ..first.clone()
        };
        assert!(!register_action(later), "重复 id 应被忽略");
        assert_eq!(get_action(id).unwrap().handler, "on_save");
        // 完全相同的重复登记（同一定义重跑构建期 pass）静默幂等。
        assert!(!register_action(first), "相同定义重复登记应幂等返回 false");
    }

    #[test]
    fn unregister_actions_of_view_removes_only_that_owner() {
        register_action(ActionDef {
            id: "__k3_owner_a1__".into(),
            text: "A".into(),
            shortcut: None,
            handler: "ha".into(),
            owner: "owner_a".into(),
        });
        register_action(ActionDef {
            id: "__k3_owner_b1__".into(),
            text: "B".into(),
            shortcut: None,
            handler: "hb".into(),
            owner: "owner_b".into(),
        });
        unregister_actions_of_view("owner_a");
        assert!(get_action("__k3_owner_a1__").is_none());
        assert!(get_action("__k3_owner_b1__").is_some());
    }
}
