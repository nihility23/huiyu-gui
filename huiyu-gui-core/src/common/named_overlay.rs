//! 类型安全的弹窗 / 菜单句柄与编译期名称校验（advice §29）。
//!
//! 既有过程式 API（`global_api::show_dialog_by_name` / `show_context_menu`）以 `&str`
//! 寻址，业务层不得不硬编码 `"name_dialog"` / `"tree_menu"` 等魔法字符串，名称与 `.ui`
//! 声明失配时只能运行期静默失效。本模块提供：
//!
//! - [`DialogName`] / [`MenuName`]：零开销 `&'static str` 新类型，按语义分型，避免把菜单名
//!   传给弹窗 API（或反之）；
//! - [`show_dialog`] / [`hide_dialog`] / [`toggle_dialog`] / [`popup_menu`]：强类型转发门面；
//! - [`overlay_name_declared`] / [`assert_overlay_name_in_ui`]：`const fn`，在编译期扫描
//!   `.ui` 源串中是否存在 `name: "<...>"`（或 `ui-name: "<...>"`）声明。
//!   配合 `#[overlay_names(ui = "...")]` 宏，名称拼错直接在 `cargo check` 阶段报错。

use super::global_api;

/// 类型安全的 Dialog `name` 句柄（仅可由常量构造，运行期无法从任意字符串伪造）。
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct DialogName(&'static str);

impl DialogName {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

/// 类型安全的 ContextMenu `name` 句柄。
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct MenuName(&'static str);

impl MenuName {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

/// 按 Dialog 的 `name` 显示对话框。
pub fn show_dialog(name: DialogName) {
    global_api::show_dialog_by_name(name.as_str());
}

/// 按 Dialog 的 `name` 隐藏对话框。
pub fn hide_dialog(name: DialogName) {
    global_api::hide_dialog_by_name(name.as_str());
}

/// 按 Dialog 的 `name` 切换对话框显隐。
pub fn toggle_dialog(name: DialogName) {
    global_api::toggle_dialog_by_name(name.as_str());
}

/// 按 ContextMenu 的 `name` 在指定窗口坐标弹出菜单，返回是否命中菜单。
pub fn popup_menu(name: MenuName, x: f32, y: f32) -> bool {
    global_api::show_context_menu(name.as_str(), x, y)
}

const fn skip_ws_back(s: &[u8], mut i: usize) -> usize {
    while i > 0
        && (s[i - 1] == b' ' || s[i - 1] == b'\t' || s[i - 1] == b'\r' || s[i - 1] == b'\n')
    {
        i -= 1;
    }
    i
}

/// 判断 `colon` 之前的键名是否为 `name` 或 `ui-name`（且不被更长标识符前缀粘连）。
const fn is_name_key(s: &[u8], colon: usize) -> bool {
    let mut end = skip_ws_back(s, colon);
    if end == 0 || s[end - 1] != b':' {
        return false;
    }
    end = skip_ws_back(s, end - 1);
    let name_key = end >= 4
        && s[end - 4] == b'n'
        && s[end - 3] == b'a'
        && s[end - 2] == b'm'
        && s[end - 1] == b'e';
    let ui_name_key = end >= 7
        && s[end - 7] == b'u'
        && s[end - 6] == b'i'
        && s[end - 5] == b'-'
        && s[end - 4] == b'n'
        && s[end - 3] == b'a'
        && s[end - 2] == b'm'
        && s[end - 1] == b'e';
    let klen = if ui_name_key { 7 } else if name_key { 4 } else { return false; };
    let kstart = end - klen;
    if kstart > 0 {
        let b = s[kstart - 1];
        let ident = (b >= b'a' && b <= b'z')
            || (b >= b'A' && b <= b'Z')
            || (b >= b'0' && b <= b'9')
            || b == b'_'
            || b == b'-';
        if ident {
            return false;
        }
    }
    true
}

/// 编译期扫描 DSL 源码中是否存在 `name: "<name>"` / `ui-name: "<name>"` 声明。
/// 扫描是 O(名字数 × 源码长度) 的合法长循环（真实 .ui 有数十 KB、多个 overlay 名），
/// 并非死循环，故豁免 `long_running_const_eval`。
#[allow(long_running_const_eval)]
pub const fn overlay_name_declared(ui_src: &'static str, name: &'static str) -> bool {
    let s = ui_src.as_bytes();
    let n = name.as_bytes();
    if n.is_empty() {
        return false;
    }
    let mut i = 0;
    while i + 1 + n.len() < s.len() {
        if s[i] == b'"' {
            let mut ok = true;
            let mut j = 0;
            while j < n.len() {
                if s[i + 1 + j] != n[j] {
                    ok = false;
                    break;
                }
                j += 1;
            }
            if ok && s[i + 1 + n.len()] == b'"' {
                let mut c = i;
                while c > 0
                    && (s[c - 1] == b' ' || s[c - 1] == b'\t' || s[c - 1] == b'\r' || s[c - 1] == b'\n')
                {
                    c -= 1;
                }
                if c > 0 && s[c - 1] == b':' && is_name_key(s, c) {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// 编译期断言：目标名称必须在给定 `.ui` 源码里以 `name:` / `ui-name:` 声明。
/// 未声明时产生 const panic（`cargo check` 即失败），杜绝运行期名称失配。
pub const fn assert_overlay_name_in_ui(ui_src: &'static str, name: &'static str) {
    if !overlay_name_declared(ui_src, name) {
        panic!("overlay name is not declared in UI DSL");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UI: &str = r#"
Window {
    Dialog { name: "name_dialog" }
    ContextMenu { name: "tree_menu" }
    Popup { ui-name: "help_dialog" }
}
"#;

    #[test]
    fn typed_handles_and_const_name_check() {
        const NAME: DialogName = DialogName::new("name_dialog");
        const MENU: MenuName = MenuName::new("tree_menu");
        assert_eq!(NAME.as_str(), "name_dialog");
        assert_eq!(MENU.as_str(), "tree_menu");
        const _: () = assert_overlay_name_in_ui(UI, "name_dialog");
        const _: () = assert_overlay_name_in_ui(UI, "tree_menu");
        const _: () = assert_overlay_name_in_ui(UI, "help_dialog");
        assert!(overlay_name_declared(UI, "name_dialog"));
        assert!(!overlay_name_declared(UI, "missing_dialog"));
        assert!(!overlay_name_declared(UI, ""));
        // 注释 / 普通字符串里碰巧同名、但不是 name: 声明 ⇒ 不误判为已声明。
        assert!(!overlay_name_declared("Label { text: \"tree_menu\" }", "tree_menu"));
    }
}
