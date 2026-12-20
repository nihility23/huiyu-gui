//! 键盘组合键的强类型表示。
//!
//! 框架内部（全局快捷键注册表、事件派发预筛、组合键匹配）一律使用 [`Shortcut`]，
//! 不再用 `"Ctrl+s"` 之类的裸字符串做比较。字符串只留在两个边界：
//! - DSL / 配置文件里的 `shortcut: "Ctrl+S"` 文本；
//! - `Event::value` 里下发给 View handler 的按键名（用户代码仍可按字符串 `match`）。
//!
//! [`Shortcut`] 的 [`std::fmt::Display`] 产出**唯一规范编码**：前缀按 `Ctrl+Shift+Alt+`
//! 固定排序、字母小写、命名键首字母大写（如 `Ctrl+Enter`、`Alt+F4`），与运行期
//! `app::app::combo_key` 的产出严格一致；因此「DSL 文本 → 枚举 → 事件字符串」可无损闭环。

use std::fmt;
use std::str::FromStr;

/// 组合键的基础键位（不含 Ctrl/Shift/Alt 修饰键）。
///
/// `Char` 覆盖字母、数字与符号；编辑键 / 方向键 / 功能键都有独立变体，避免靠
/// `"ArrowLeft"` 这种魔法字符串区分。`Named` 是向前兼容兜底：框架未预置的命名键
/// （如 `PageUp`）保留原文，仍可精确匹配，只是没有类型安全。
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShortcutKey {
    /// 可打印字符（规范编码里 ASCII 字母转小写，其余原样）。
    Char(char),
    Enter,
    Tab,
    Escape,
    Backspace,
    Delete,
    Home,
    End,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    /// F1–F24。
    F(u8),
    /// 未预置的命名键；内容是规范名（首字母大写）。
    Named(String),
}

impl ShortcutKey {
    /// 规范键名：用于 [`Shortcut`] 的 `Display` 与 `Event::value`。
    pub fn canonical(&self) -> String {
        match self {
            Self::Char(c) => c.to_ascii_lowercase().to_string(),
            Self::Enter => "Enter".into(),
            Self::Tab => "Tab".into(),
            Self::Escape => "Escape".into(),
            Self::Backspace => "Backspace".into(),
            Self::Delete => "Delete".into(),
            Self::Home => "Home".into(),
            Self::End => "End".into(),
            Self::ArrowLeft => "ArrowLeft".into(),
            Self::ArrowRight => "ArrowRight".into(),
            Self::ArrowUp => "ArrowUp".into(),
            Self::ArrowDown => "ArrowDown".into(),
            Self::F(n) => format!("F{n}"),
            Self::Named(s) => s.clone(),
        }
    }
}

impl fmt::Display for ShortcutKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical())
    }
}

impl From<char> for ShortcutKey {
    fn from(c: char) -> Self {
        Self::Char(c)
    }
}

/// 一条键盘组合键：修饰键 + 基础键。
///
/// 用枚举而非 `String` 的好处：拼写错误（`Ctrl+Shfit+S`）无法构造出合法值；
/// 注册表去重、命中判定都走 `PartialEq`/`Hash`，不再依赖字符串拼接口径一致。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Shortcut {
    /// 无修饰键（裸键名，如 `Enter`、`a`）。
    Key(ShortcutKey),
    Ctrl(ShortcutKey),
    Shift(ShortcutKey),
    Alt(ShortcutKey),
    CtrlShift(ShortcutKey),
    CtrlAlt(ShortcutKey),
    ShiftAlt(ShortcutKey),
    CtrlShiftAlt(ShortcutKey),
}

impl Shortcut {
    /// 由基础键与三个修饰键标志构造。这是平台事件层到枚举的主入口。
    pub fn new(key: ShortcutKey, ctrl: bool, shift: bool, alt: bool) -> Self {
        match (ctrl, shift, alt) {
            (false, false, false) => Self::Key(key),
            (true, false, false) => Self::Ctrl(key),
            (false, true, false) => Self::Shift(key),
            (false, false, true) => Self::Alt(key),
            (true, true, false) => Self::CtrlShift(key),
            (true, false, true) => Self::CtrlAlt(key),
            (false, true, true) => Self::ShiftAlt(key),
            (true, true, true) => Self::CtrlShiftAlt(key),
        }
    }

    /// 基础键（不含修饰键）。
    pub fn key(&self) -> &ShortcutKey {
        match self {
            Self::Key(k)
            | Self::Ctrl(k)
            | Self::Shift(k)
            | Self::Alt(k)
            | Self::CtrlShift(k)
            | Self::CtrlAlt(k)
            | Self::ShiftAlt(k)
            | Self::CtrlShiftAlt(k) => k,
        }
    }

    pub fn ctrl(&self) -> bool {
        matches!(self, Self::Ctrl(_) | Self::CtrlShift(_) | Self::CtrlAlt(_) | Self::CtrlShiftAlt(_))
    }

    pub fn shift(&self) -> bool {
        matches!(self, Self::Shift(_) | Self::CtrlShift(_) | Self::ShiftAlt(_) | Self::CtrlShiftAlt(_))
    }

    pub fn alt(&self) -> bool {
        matches!(self, Self::Alt(_) | Self::CtrlAlt(_) | Self::ShiftAlt(_) | Self::CtrlShiftAlt(_))
    }

    /// 解析 DSL / 配置里的快捷键文本。
    ///
    /// 兼容 `Ctrl`、`Control`、`Cmd`、`Command`、`Meta`、`Super`、`Win` → Ctrl，
    /// `Shift`、`Alt`/`Option`/`Opt`，分隔符支持 `+`、空格与 `-`（`Alt-F4`）。
    /// `Ctrl+-` / `Ctrl++` 这类以符号作基础键的写法也按字面解析。
    pub fn parse(s: &str) -> Result<Self, ShortcutParseError> {
        Self::from_str(s)
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ctrl() {
            f.write_str("Ctrl+")?;
        }
        if self.shift() {
            f.write_str("Shift+")?;
        }
        if self.alt() {
            f.write_str("Alt+")?;
        }
        write!(f, "{}", self.key())
    }
}

impl FromStr for Shortcut {
    type Err = ShortcutParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err(ShortcutParseError::Empty);
        }

        let chars: Vec<char> = trimmed.chars().collect();
        let mut tokens: Vec<String> = Vec::new();
        let mut current = String::new();
        for (i, &c) in chars.iter().enumerate() {
            match c {
                '+' | ' ' | '\t' => {
                    if !current.is_empty() {
                        tokens.push(std::mem::take(&mut current));
                    }
                    // 末位 '+' 是基础键本身："Ctrl++" ⇒ ["Ctrl", "+"]。
                    if c == '+' && i + 1 == chars.len() {
                        tokens.push("+".to_string());
                    }
                }
                '-' => {
                    // '-' 两侧都非空且右侧还有内容时才是分隔符（"Alt-F4"）；
                    // 否则按字面键处理（"Ctrl+-"）。
                    let is_separator = !current.is_empty()
                        && i + 1 < chars.len()
                        && chars[i + 1] != '+'
                        && !chars[i + 1].is_whitespace();
                    if is_separator {
                        tokens.push(std::mem::take(&mut current));
                    } else {
                        current.push(c);
                    }
                }
                _ => current.push(c),
            }
        }
        if !current.is_empty() {
            tokens.push(current);
        }

        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut base: Option<ShortcutKey> = None;
        for tok in tokens {
            let lower = tok.to_ascii_lowercase();
            match lower.as_str() {
                "ctrl" | "control" | "cmd" | "command" | "meta" | "super" | "win" => ctrl = true,
                "shift" => shift = true,
                "alt" | "option" | "opt" => alt = true,
                _ => base = Some(key_from_token(&tok, &lower)),
            }
        }
        let key = base.ok_or(ShortcutParseError::MissingKey)?;
        // F 键超出 1..=24 时用 Named 兜底，保证有损输入也不 panic。
        if matches!(key, ShortcutKey::F(0)) || matches!(key, ShortcutKey::F(n) if n > 24) {
            return Ok(Shortcut::new(ShortcutKey::Named(key.canonical()), ctrl, shift, alt));
        }
        Ok(Shortcut::new(key, ctrl, shift, alt))
    }
}

/// 把单个 token 转成基础键：单字符 → `Char`；`F<n>` → `F`；预置命名键 → 对应变体；
/// 其余 → `Named`（首字母大写，与旧 `normalize_shortcut` 的兜底一致）。
fn key_from_token(tok: &str, lower: &str) -> ShortcutKey {
    // 空格按可打印字符处理（`Event.value` 里就是 " "），与旧 `normalize_shortcut` 一致。
    if lower == "space" {
        return ShortcutKey::Char(' ');
    }
    if tok.chars().count() == 1 {
        return ShortcutKey::Char(lower.chars().next().unwrap_or(' '));
    }
    if let Some(rest) = lower.strip_prefix('f') {
        if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(n) = rest.parse::<u8>() {
                return ShortcutKey::F(n);
            }
        }
    }
    let named = match lower {
        "enter" | "return" => "Enter",
        "tab" => "Tab",
        "escape" | "esc" => "Escape",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "home" => "Home",
        "end" => "End",
        "left" | "arrowleft" => "ArrowLeft",
        "right" | "arrowright" => "ArrowRight",
        "up" | "arrowup" => "ArrowUp",
        "down" | "arrowdown" => "ArrowDown",
        _ => return ShortcutKey::Named(capitalize(lower)),
    };
    match named {
        "Enter" => ShortcutKey::Enter,
        "Tab" => ShortcutKey::Tab,
        "Escape" => ShortcutKey::Escape,
        "Backspace" => ShortcutKey::Backspace,
        "Delete" => ShortcutKey::Delete,
        "Home" => ShortcutKey::Home,
        "End" => ShortcutKey::End,
        "ArrowLeft" => ShortcutKey::ArrowLeft,
        "ArrowRight" => ShortcutKey::ArrowRight,
        "ArrowUp" => ShortcutKey::ArrowUp,
        "ArrowDown" => ShortcutKey::ArrowDown,
        _ => unreachable!(),
    }
}

fn capitalize(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_ascii_uppercase().to_string() + ch.as_str(),
        None => String::new(),
    }
}

/// 快捷键文本解析失败的原因。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutParseError {
    /// 输入为空或全是分隔符。
    Empty,
    /// 只有修饰键、没有基础键（如 `"Ctrl+Shift"`）。
    MissingKey,
}

impl fmt::Display for ShortcutParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("快捷键文本为空"),
            Self::MissingKey => f.write_str("快捷键缺少基础键"),
        }
    }
}

impl std::error::Error for ShortcutParseError {}

// 兼容入口：既有 `&str` / `String` 调用点无需改动即可升级到枚举参数。
// 解析失败（空串）时退化为 Named 空串，不会 panic；注册侧会把它视为未绑定组合。
impl From<&str> for Shortcut {
    fn from(s: &str) -> Self {
        Self::parse(s).unwrap_or_else(|_| Self::Key(ShortcutKey::Named(String::new())))
    }
}

impl From<String> for Shortcut {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

impl From<&String> for Shortcut {
    fn from(s: &String) -> Self {
        Self::from(s.as_str())
    }
}

impl From<ShortcutKey> for Shortcut {
    fn from(key: ShortcutKey) -> Self {
        Self::Key(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_canonical_and_roundtrips() {
        let cases = [
            ("Ctrl+S", "Ctrl+s"),
            ("ctrl+s", "Ctrl+s"),
            ("Shift+Ctrl+D", "Ctrl+Shift+d"),
            ("Alt F4", "Alt+F4"),
            ("Control+F12", "Ctrl+F12"),
            ("Ctrl+Enter", "Ctrl+Enter"),
            ("Ctrl+ArrowLeft", "Ctrl+ArrowLeft"),
            ("Cmd+K", "Ctrl+k"),
            ("Alt-F4", "Alt+F4"),
            ("Ctrl+-", "Ctrl+-"),
            ("Ctrl++", "Ctrl++"),
            ("Ctrl+Shift+Alt+x", "Ctrl+Shift+Alt+x"),
        ];
        for (input, expected) in cases {
            let combo: Shortcut = input.parse().unwrap();
            assert_eq!(combo.to_string(), expected, "输入 {input}");
            assert_eq!(combo.to_string().parse::<Shortcut>().unwrap(), combo, "幂等解析 {input}");
        }
    }

    #[test]
    fn modifiers_and_key_are_typed() {
        let combo = Shortcut::new(ShortcutKey::Char('d'), true, true, false);
        assert_eq!(combo, Shortcut::CtrlShift(ShortcutKey::Char('d')));
        assert!(combo.ctrl());
        assert!(combo.shift());
        assert!(!combo.alt());
        assert_eq!(combo.key(), &ShortcutKey::Char('d'));
        assert_eq!(combo.to_string(), "Ctrl+Shift+d");
    }

    #[test]
    fn special_keys_are_distinct_from_characters() {
        assert_eq!("Enter".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::Enter));
        assert_eq!("F1".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::F(1)));
        assert_ne!("Enter".parse::<Shortcut>().unwrap(), "e".parse::<Shortcut>().unwrap());
        assert_eq!("PageUp".parse::<Shortcut>().unwrap(), Shortcut::Key(ShortcutKey::Named("Pageup".into())));
        assert_eq!("Ctrl+Space".parse::<Shortcut>().unwrap(), Shortcut::Ctrl(ShortcutKey::Char(' ')));
        assert_eq!(Shortcut::Ctrl(ShortcutKey::Char(' ')).to_string(), "Ctrl+ ");
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        assert_eq!("".parse::<Shortcut>(), Err(ShortcutParseError::Empty));
        assert_eq!("Ctrl+Shift".parse::<Shortcut>(), Err(ShortcutParseError::MissingKey));
    }
}
