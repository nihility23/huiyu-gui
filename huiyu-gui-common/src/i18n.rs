//! # 国际化（i18n）翻译表（M36·N1）
//!
//! 把「按当前语言把源串译成目标串」这一能力收敛到进程级只读缓存，供三处消费：
//! - DSL 表达式函数 `{{tr("确定")}}` / `{{tr_fmt("你好 {0}", name)}}`（`huiyu-gui-ui::tree::interp`）；
//! - 视图 Rust 侧 `global_api::tr("确定")`；
//! - 语言切换后的**全视图绑定重放**（core `global_api::set_locale`，据此让已渲染文本即时更新而不重建视图）。
//!
//! ## 口径：源串即 key（Qt 风格）
//! catalog 把**源语言原文**映射到译文（`"确定" -> "OK"`），因此：
//! - 未登记 / 未命中 ⇒ **原样返回源串本身**（判据「缺失 key 回退源串、绝不出空文本」的落点）；
//! - 无需为源语言单独准备 catalog（不翻译时 `translate` 恒等）。
//!
//! ## 回退链（[`translate`]）
//! 当前 locale 精确命中 → 去区域主语言（`zh-Hans`→`zh`、`en_US`→`en`）→ 全局回退语言 → 源串本身。
//!
//! ## 资源装载与解析不在本层
//! 本模块只持有「已解析好的 (lang → map)」与「当前 / 回退语言」，保持**纯 std、无平台依赖、可无头单测**。
//! 从 `locales/{lang}.toml` 取字节并解析由 core 门面（`global_api::load_locale`）经 `AssetProvider` 完成，
//! 再回灌 [`register_catalog`]——如此 Web/Android 的内嵌资源表与桌面的文件系统走同一入口（见 asset.rs）。

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// 进程级 i18n 状态（catalog 表 + 当前语言 + 回退语言）。
struct I18n {
    /// 语言标签（如 `zh` / `en` / `zh-Hans`）→（源串 → 译文）。
    catalogs: HashMap<String, HashMap<String, String>>,
    /// 当前生效语言。
    current: String,
    /// 显式回退语言（当前语言与其主语言都未命中时最后查一次；空串表示不设）。
    fallback: String,
}

static I18N: OnceLock<RwLock<I18n>> = OnceLock::new();

fn i18n() -> &'static RwLock<I18n> {
    I18N.get_or_init(|| {
        RwLock::new(I18n {
            catalogs: HashMap::new(),
            current: String::new(),
            fallback: String::new(),
        })
    })
}

/// 登记（或整表覆盖）一门语言的 catalog。通常在装配期或 [`super::asset`] 取到字节后调用。
///
/// 同名语言再次调用会**替换**其整张映射（而非追加），便于热重载与测试复位。
pub fn register_catalog(lang: &str, map: HashMap<String, String>) {
    let mut g = i18n().write().expect("i18n lock poisoned");
    g.catalogs.insert(lang.to_string(), map);
}

/// 登记单条映射（追加语义，便于逐条注册与测试构造）。
pub fn register_entry(lang: &str, src: &str, translation: &str) {
    let mut g = i18n().write().expect("i18n lock poisoned");
    g.catalogs
        .entry(lang.to_string())
        .or_default()
        .insert(src.to_string(), translation.to_string());
}

/// 清空全部 catalog（复位；主要供单测隔离状态，跨 crate 一般不必调用）。
pub fn clear_catalogs() {
    let mut g = i18n().write().expect("i18n lock poisoned");
    g.catalogs.clear();
}

/// 设定当前语言（仅改状态；重渲染由 core 门面负责触发，见 `global_api::set_locale`）。
pub fn set_locale(lang: &str) {
    let mut g = i18n().write().expect("i18n lock poisoned");
    g.current = lang.to_string();
}

/// 当前语言标签。
pub fn locale() -> String {
    i18n().read().expect("i18n lock poisoned").current.clone()
}

/// 设定显式回退语言（空串 = 不设）。
pub fn set_fallback(lang: &str) {
    let mut g = i18n().write().expect("i18n lock poisoned");
    g.fallback = lang.to_string();
}

/// 已登记 catalog 的语言标签清单（排序，便于自测与诊断）。
pub fn available_locales() -> Vec<String> {
    let mut v: Vec<String> = i18n().read().expect("i18n lock poisoned").catalogs.keys().cloned().collect();
    v.sort();
    v
}

/// 取语言标签的主语言（去区域）：`zh-Hans`→`zh`、`en_US`→`en`；无分隔符 ⇒ `None`。
fn base_lang(lang: &str) -> Option<String> {
    let idx = lang.find(['-', '_'])?;
    let head = &lang[..idx];
    (!head.is_empty() && head != lang).then(|| head.to_string())
}

/// 按当前语言翻译 `src`；未命中走回退链、最终回退**源串本身**（绝不出空文本）。
///
/// 纯查表、不产生副作用；`src` 为空串时直接返回空串（空串无需查表）。
pub fn translate(src: &str) -> String {
    if src.is_empty() {
        return String::new();
    }
    let g = i18n().read().expect("i18n lock poisoned");
    // 1. 当前 locale 精确命中
    if let Some(t) = g.catalogs.get(&g.current).and_then(|m| m.get(src)) {
        return t.clone();
    }
    // 2. 去区域主语言（如当前是 zh-Hans，再查 zh）
    if let Some(base) = base_lang(&g.current) {
        if let Some(t) = g.catalogs.get(&base).and_then(|m| m.get(src)) {
            return t.clone();
        }
    }
    // 3. 显式回退语言（与当前不同才查，省去重复）
    if !g.fallback.is_empty() && g.fallback != g.current {
        if let Some(t) = g.catalogs.get(&g.fallback).and_then(|m| m.get(src)) {
            return t.clone();
        }
    }
    // 4. 源串本身（Qt 口径：缺译不空、回退原文）
    src.to_string()
}

// ======================== 极简 flat-TOML 解析（catalog 专用） ========================

/// 解析极简 flat-TOML 文本为 `源串 -> 译文` 映射（**无外部依赖**，见偏差登记）。
///
/// 支持的子集：
/// - 一行一条：`key = value`；`key` 可带引号（中文 / 含空格 / 含 `=` 的源串必须引号），也可是裸标识符；
/// - `value` 若以 `"` 起始按引号字符串解析（识别 `\\` `\"` `\n` `\t` 转义），否则取整行剩余裸文本并 `trim`；
/// - `#` 起始行与空行忽略；行尾 `#` **不**作注释处理（源串里可能含 `#`，避免误伤，一期从简）。
///
/// 解析失败（无 `=` 等）的行静默跳过——catalog 装载是尽力而为，坏行不该让整表装载失败。
pub fn parse_catalog(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = parse_pair(trimmed) {
            map.insert(k, v);
        }
    }
    map
}

/// 解析单条 `key = value`（`trimmed` 已去首尾空白、非空非注释）。失败 ⇒ `None`。
fn parse_pair(trimmed: &str) -> Option<(String, String)> {
    let bytes = trimmed.as_bytes();
    let key = if bytes.first() == Some(&b'"') {
        // 引号 key：扫描到闭合引号，返回其后找 `=`
        let (k, rest) = scan_quoted(trimmed, 0)?;
        let rest = rest.trim_start();
        if !rest.starts_with('=') {
            return None;
        }
        (k, rest[1..].trim_start())
    } else {
        // 裸 key：到第一个 `=` 为止
        let eq = trimmed.find('=')?;
        (trimmed[..eq].trim().to_string(), trimmed[eq + 1..].trim_start())
    };
    // 值：引号串或裸文本
    let value = if key.1.starts_with('"') {
        scan_quoted(key.1, 0)?.0
    } else {
        key.1.trim().to_string()
    };
    Some((key.0, value))
}

/// 从 `s[start]`（应为 `"`）扫描一个引号串，返回（内容, 闭合引号之后的剩余切片）。未闭合 ⇒ `None`。
///
/// `pub(crate)`：除本模块 catalog 解析外，`settings` 的 typed flat-TOML 读写器亦复用此原语（M36·N2 偏差登记 2「共用读写器」）。
pub(crate) fn scan_quoted(s: &str, start: usize) -> Option<(String, &str)> {
    let b = s.as_bytes();
    if b.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = start + 1;
    while i < b.len() {
        match b[i] {
            b'"' => return Some((out, &s[i + 1..])),
            b'\\' => {
                // 最小转义：\\ \" \n \t；其余按字面保留反斜杠 + 原字符。
                let next = *b.get(i + 1)?;
                match next {
                    b'\\' => out.push('\\'),
                    b'"' => out.push('"'),
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    _ => {
                        // 未知转义：按字面保留反斜杠 + 其后字符（可能多字节，按 char 消费）。
                        // i 当前指向 `\`，需跳过 `\`（1 字节）+ 该字符的字节长度。
                        out.push('\\');
                        let c = s[i + 1..].chars().next()?;
                        out.push(c);
                        i += 1 + c.len_utf8();
                        continue;
                    }
                }
                i += 2;
            }
            _ => {
                // 逐字符追加（正确处理多字节中文）
                let tail = &s[i..];
                let c = tail.chars().next()?;
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    None // 未闭合
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 复位全局状态并**串行化**访问：i18n 是进程级全局表，lib 测试默认并行跑，多个改动态
    /// 的用例会互相串扰（如一例的清理会清空另一例正在读的 `fallback` / `current`）。
    /// 共用一把静态锁，返回的守卫在整个用例期内持有；用 `into_inner` 容忍某例 panic 后的
    /// 锁毒化，避免级联失败。调用方须 `let _g = reset();` 绑住守卫至用例结束。
    fn reset() -> std::sync::MutexGuard<'static, ()> {
        static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_catalogs();
        set_locale("");
        set_fallback("");
        guard
    }

    #[test]
    fn missing_key_falls_back_to_source() {
        let _g = reset();
        set_locale("en");
        // 完全没有登记任何 catalog：任何源串原样返回、绝不为空
        assert_eq!(translate("确定"), "确定");
    }

    #[test]
    fn exact_locale_hit() {
        let _g = reset();
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        register_catalog("en", m);
        set_locale("en");
        assert_eq!(translate("确定"), "OK");
        // 未登记的源串仍回退源文
        assert_eq!(translate("取消"), "取消");
    }

    #[test]
    fn region_stripped_base_language_hit() {
        let _g = reset();
        let mut m = HashMap::new();
        m.insert("保存".to_string(), "Save".to_string());
        // 只登记了主语言 en，当前 locale 用带区域的 en-US ⇒ 回退主语言命中
        register_catalog("en", m);
        set_locale("en-US");
        assert_eq!(translate("保存"), "Save");
    }

    #[test]
    fn explicit_fallback_locale() {
        let _g = reset();
        let mut zh = HashMap::new();
        zh.insert("打开".to_string(), "打开".to_string());
        let mut en = HashMap::new();
        en.insert("打开".to_string(), "Open".to_string());
        register_catalog("zh", zh);
        register_catalog("en", en);
        // 当前是尚未登记的 fr，回退设为 en
        set_locale("fr");
        set_fallback("en");
        assert_eq!(translate("打开"), "Open");
    }

    #[test]
    fn parse_catalog_handles_quoted_keys_and_escapes() {
        let src = r#"
# 注释行应被忽略
"确定" = "OK"
"greeting" = "hi\tthere"
坏行没有等号
"#;
        let m = parse_catalog(src);
        // 引号 key 与引号 value 正确解出（key 归一为 确定）
        assert_eq!(m.get("确定").map(|s| s.as_str()), Some("OK"));
        // \t 转义还原为制表符
        assert_eq!(m.get("greeting").map(|s| s.as_str()), Some("hi\tthere"));
        // 无等号的坏行被静默跳过、不产生条目
        assert!(!m.iter().any(|(k, _)| k.contains("坏行")));
    }

    #[test]
    fn quoted_key_with_equals_sign_survives() {
        let src = r#""a=b" = "eq-key""#;
        let m = parse_catalog(src);
        assert_eq!(m.get("a=b").map(|s| s.as_str()), Some("eq-key"));
    }
}
