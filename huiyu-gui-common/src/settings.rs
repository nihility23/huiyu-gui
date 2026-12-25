//! # 应用设置持久化（Settings）
//!
//! 把「一小撮 key/value 用户偏好」（窗口大小、最近语言、是否首次启动、计数……）收敛到**进程级内存表**，
//! 并在**桌面**平台原子落盘、重启读回。跨平台口径写死（判据「可用 / 降级 / 不适用」）：
//!
//! - **桌面**（Windows / macOS / Linux）：文件后端 —— [`init`] 定路径 + 载入既有文件，[`set`]/[`remove`] 只标脏，
//!   [`maybe_flush`] 按节流落盘、[`flush`] 强制落盘（判据 2「kill 中途仍可解析」由「先写 `.tmp` 再 `rename` 原子替换」保证）；
//! - **Web / Android / iOS**：**内存降级** —— 纯进程内、`load`/`flush` 为 no-op，不跨会话持久
//!   （本轮不加 `StorageOps` 槽，见偏差登记 3；`get`/`set`/`remove` 仍可用作会话内状态）。
//!
//! ## 文件格式：极简 typed flat-TOML（无外部依赖）
//! 一行一条 `"key" = value`；`value` 按形态定型：引号串 ⇒ [`Value::String`]、`true`/`false` ⇒ [`Value::Bool`]、
//! 整数 ⇒ [`Value::I64`]、小数 ⇒ [`Value::F64`]、裸文本 ⇒ 容错回退 [`Value::String`]（便于手改）。读写共享
//! [`i18n::scan_quoted`] 的引号扫描原语（偏差登记 2「共用读写器」）。落盘序列化按 key 字典序，保证同状态同字节。
//!
//! ## 读回的类型归一
//! 会话内 [`get`] 精确返回 [`set`] 进去的 `Value`（内存保真）；**跨会话读回**归一到 `String`/`I64`/`F64`/`Bool`
//! 四型（其它整型宽度并入 `I64`、非有限浮点/数组并入其字符串表示）——与 Roadmap N2 的 `string/i64/f64/bool` 口径一致。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use crate::i18n::scan_quoted;
use crate::value::Value;

/// 是否启用文件后端：桌面 `true`；Web/Android/iOS `false`（内存降级、`load`/`flush` no-op，见模块头）。
///
/// 两个 `#[cfg]` 互为补集（De Morgan），任何 target 恰好命中其一。
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android"), not(target_os = "ios")))]
const FILE_BACKEND: bool = true;
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
const FILE_BACKEND: bool = false;

/// [`maybe_flush`] 的最小落盘间隔（节流阈值）：距上次成功落盘不足此值则跳过，避免高频写盘。
const THROTTLE: Duration = Duration::from_millis(800);

/// 进程级设置存储（内存表 + 落盘目标路径）。`file` 为 `None` 表示尚未 [`init`]/定路径 ⇒ 无处可落。
struct Store {
    map: HashMap<String, Value>,
    file: Option<PathBuf>,
}

static STORE: OnceLock<RwLock<Store>> = OnceLock::new();
/// 内存表是否已改动待落盘（`set`/`remove`/载入后置位，`flush` 成功清位）。
static DIRTY: AtomicBool = AtomicBool::new(false);
/// 上次成功落盘时刻（`maybe_flush` 的节流基准；`None` = 从未落盘 ⇒ 首次脏即可落）。
static LAST_FLUSH: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

fn store() -> &'static RwLock<Store> {
    STORE.get_or_init(|| RwLock::new(Store { map: HashMap::new(), file: None }))
}

fn last_flush() -> &'static Mutex<Option<Instant>> {
    LAST_FLUSH.get_or_init(|| Mutex::new(None))
}

// ======================== 公开 API（进程级全局） ========================

/// 计算平台配置目录（纯 env 推导、**不触碰文件系统**、无副作用）：
/// - Windows：`%APPDATA%\<app_id>`
/// - macOS：`$HOME/Library/Application Support/<app_id>`
/// - Linux：`$XDG_CONFIG_HOME/<app_id>`，缺则 `$HOME/.config/<app_id>`
///
/// 非桌面（Web/Android/iOS）不会走文件 IO，故此函数在其上仅具诊断意义；取不到环境变量时回退相对 `<app_id>`。
pub fn config_dir(app_id: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(a) = std::env::var_os("APPDATA") {
            return PathBuf::from(a).join(app_id);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join("Library/Application Support").join(app_id);
        }
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android"), not(target_os = "ios")))]
    {
        if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(x).join(app_id);
        }
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join(".config").join(app_id);
        }
    }
    // android/ios（FILE_BACKEND=false，不用于 IO）及各平台环境变量缺失时的兜底。
    PathBuf::from(app_id)
}

/// 初始化：按 `app_id` 定落盘路径（`<config_dir>/settings.toml`）并在桌面尝试载入既有文件（[`load`]）。
///
/// 载入失败（文件不存在 / 首启）静默按空表继续，不影响后续 `set`。非桌面仅置路径、`load` 为 no-op。
pub fn init(app_id: &str) {
    let path = config_dir(app_id).join("settings.toml");
    store().write().expect("settings lock poisoned").file = Some(path);
    load();
}

/// 显式覆盖落盘目标文件（供嵌入方定制路径、以及无头测试指向临时目录）。非桌面同样可设，但 [`flush`] 仍为 no-op。
pub fn set_target_file(path: PathBuf) {
    store().write().expect("settings lock poisoned").file = Some(path);
}

/// 当前平台是否启用文件后端（桌面 `true`、Web/Android/iOS 内存降级 `false`）。
///
/// 供门面 / 演示如实显示「本端不跨会话持久」；纯编译期常量、无副作用。
pub fn backend_is_file() -> bool {
    FILE_BACKEND
}

/// 当前落盘目标路径（`None` = 尚未 [`init`]/[`set_target_file`]）。
pub fn target_file() -> Option<PathBuf> {
    store().read().expect("settings lock poisoned").file.clone()
}

/// 从目标文件读回并**合并**进内存表（覆盖同名 key）。非桌面 / 未设路径 / 文件不存在 ⇒ `false`（no-op，非错误）。
pub fn load() -> bool {
    if !FILE_BACKEND {
        return false;
    }
    let path = match store().read().expect("settings lock poisoned").file.clone() {
        Some(p) => p,
        None => return false,
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return false; // 首启无文件：非错，空载继续
    };
    let parsed = parse(&String::from_utf8_lossy(&bytes));
    {
        let mut st = store().write().expect("settings lock poisoned");
        for (k, v) in parsed {
            st.map.insert(k, v);
        }
    }
    DIRTY.store(false, Ordering::SeqCst);
    true
}

/// 读取一个键；内存保真返回当初 [`set`] 进去的 `Value`（会话内不做类型归一）。
pub fn get(key: &str) -> Option<Value> {
    store().read().expect("settings lock poisoned").map.get(key).cloned()
}

/// 写入一个键并标脏。落盘由 [`maybe_flush`]（节流）/ [`flush`]（强制）决定；本函数不触发 IO。
pub fn set(key: &str, value: Value) {
    store().write().expect("settings lock poisoned").map.insert(key.to_string(), value);
    DIRTY.store(true, Ordering::SeqCst);
}

/// 删除一个键；确实删除了才标脏。返回被删值。
pub fn remove(key: &str) -> Option<Value> {
    let removed = store().write().expect("settings lock poisoned").map.remove(key);
    if removed.is_some() {
        DIRTY.store(true, Ordering::SeqCst);
    }
    removed
}

/// 当前是否有待落盘的改动（节流判定的输入位；供门面/测试观测）。
pub fn is_dirty() -> bool {
    DIRTY.load(Ordering::SeqCst)
}

/// 全部键（排序，便于诊断 / 演示遍历）。
pub fn keys() -> Vec<String> {
    let mut v: Vec<String> = store().read().expect("settings lock poisoned").map.keys().cloned().collect();
    v.sort();
    v
}

/// 强制落盘（忽略节流）：原子写目标文件、清脏位、刷新节流基准。非桌面 / 未设路径 ⇒ `false`（no-op）。
pub fn flush() -> bool {
    if !FILE_BACKEND {
        return false;
    }
    let (snapshot, path) = {
        let st = store().read().expect("settings lock poisoned");
        match &st.file {
            Some(p) => (st.map.clone(), p.clone()),
            None => return false, // 未初始化路径：内存态保留，无处可落
        }
    };
    if write_atomic(&path, &serialize(&snapshot)).is_err() {
        return false; // 写盘失败：脏位保留，下次再试
    }
    DIRTY.store(false, Ordering::SeqCst);
    *last_flush().lock().expect("settings last_flush lock poisoned") = Some(Instant::now());
    true
}

/// 节流落盘：距上次成功落盘 ≥ [`THROTTLE`]（或从未落盘）且当前脏才真正 [`flush`]。高频写场景的推荐入口。
pub fn maybe_flush() -> bool {
    flush_if_needed(THROTTLE)
}

/// [`maybe_flush`] 的可注入阈值版（`since` 为最小间隔）：脏且「无基准或距基准 ≥ `since`」才落盘。
///
/// 单测以 `since = Duration::ZERO` 确定性验证「够龄即落」，无需 sleep；[`maybe_flush`] 走真实 [`THROTTLE`]。
pub fn flush_if_needed(since: Duration) -> bool {
    if !FILE_BACKEND || !DIRTY.load(Ordering::SeqCst) {
        return false;
    }
    let gate_ok = match *last_flush().lock().expect("settings last_flush lock poisoned") {
        None => true,
        Some(t) => t.elapsed() >= since,
    };
    if gate_ok {
        flush()
    } else {
        false
    }
}

// ======================== 内部：原子写 + typed 序列化 ========================

/// 原子写：先落 `<file>.tmp` 再 `rename` 覆盖目标（判据 2「kill 中途仍可解析」——旧文件始终是完整快照）。
fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file_name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "settings.toml".to_string());
    let tmp = path.with_file_name(format!("{file_name}.tmp"));
    std::fs::write(&tmp, content)?;
    std::fs::rename(&tmp, path)?; // 原子替换：目标要么旧完整内容、要么新完整内容
    Ok(())
}

/// 序列化整表为 typed flat-TOML（按 key 字典序 ⇒ 同状态同字节，便于断言与 diff）。
pub fn serialize(map: &HashMap<String, Value>) -> String {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let mut out = String::new();
    for k in keys {
        out.push_str(&quote(k));
        out.push_str(" = ");
        out.push_str(&encode_value(&map[k]));
        out.push('\n');
    }
    out
}

/// 解析 typed flat-TOML 文本为表；坏行静默跳过（尽力而为，不让局部损坏阻断整表载入）。
pub fn parse(text: &str) -> HashMap<String, Value> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = parse_typed_pair(trimmed) {
            map.insert(k, v);
        }
    }
    map
}

/// 解析单条 `"key" = value`（引号 key 或裸 key 皆可；`trimmed` 已去首尾空白、非空非注释）。失败 ⇒ `None`。
fn parse_typed_pair(trimmed: &str) -> Option<(String, Value)> {
    let (key, rhs) = if trimmed.starts_with('"') {
        let (k, rest) = scan_quoted(trimmed, 0)?;
        let rest = rest.trim_start();
        if !rest.starts_with('=') {
            return None;
        }
        (k, rest[1..].trim_start())
    } else {
        let eq = trimmed.find('=')?;
        (trimmed[..eq].trim().to_string(), trimmed[eq + 1..].trim_start())
    };
    Some((key, decode_value(rhs.trim())))
}

/// 把 `value` 编码为 flat-TOML 右值字面量（typed）。整数各宽度写裸整数；浮点写含小数点形态；串/字符加引号转义。
fn encode_value(v: &Value) -> String {
    match v {
        Value::Bool(b) => b.to_string(),
        Value::I8(x) => x.to_string(),
        Value::I16(x) => x.to_string(),
        Value::I32(x) => x.to_string(),
        Value::I64(x) => x.to_string(),
        Value::I128(x) => x.to_string(),
        Value::ISize(x) => x.to_string(),
        Value::U8(x) => x.to_string(),
        Value::U16(x) => x.to_string(),
        Value::U32(x) => x.to_string(),
        Value::U64(x) => x.to_string(),
        Value::U128(x) => x.to_string(),
        Value::USize(x) => x.to_string(),
        // `{:?}` 对有限浮点总含小数点（2 ⇒ "2.0"），读回落 F64；inf/nan 读回容错为 String（文档已注明）。
        Value::F32(x) => format!("{x:?}"),
        Value::F64(x) => format!("{x:?}"),
        Value::Char(c) => quote(&c.to_string()),
        Value::String(s) => quote(s),
        // 数组非本期持久化面：写其字符串表示，读回归一为 String（偏差登记 3 同源的最小实现取舍）。
        Value::Array(_) => quote(&v.to_string()),
    }
}

/// 把右值字面量解码为 typed `Value`：引号串 ⇒ String、`true`/`false` ⇒ Bool、整数 ⇒ I64、小数 ⇒ F64、其余 ⇒ 容错 String。
fn decode_value(rhs: &str) -> Value {
    if rhs.starts_with('"')
        && let Some((s, _)) = scan_quoted(rhs, 0) {
            return Value::String(s);
        }
    match rhs {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    if let Ok(i) = rhs.parse::<i64>() {
        return Value::I64(i);
    }
    if let Ok(f) = rhs.parse::<f64>() {
        return Value::F64(f);
    }
    Value::String(rhs.to_string()) // 手改的裸文本容错为字符串（不阻断整表）
}

/// 引号包裹并转义（`\\` `\"` `\n` `\t`），与 [`scan_quoted`] 的转义集严格对应 ⇒ round-trip 无损。
fn quote(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    /// 进程级全局态 ⇒ 各测试串行（Rust 默认并行跑测会互相清扰 STORE/DIRTY/LAST_FLUSH）。
    static SERIAL: Mutex<()> = Mutex::new(());
    static SEQ: AtomicU32 = AtomicU32::new(0);

    /// 复位全局存储；返回一个本用例独占的临时文件路径（`<temp>/huiyu_settings_test_<seq>/settings.toml`）。
    fn reset_and_temp() -> PathBuf {
        store().write().expect("poisoned").map.clear();
        store().write().expect("poisoned").file = None;
        DIRTY.store(false, Ordering::SeqCst);
        *last_flush().lock().expect("poisoned") = None;
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("huiyu_settings_test_{seq}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // 清历史残留，保证断言针对本次写入
        let path = dir.join("settings.toml");
        store().write().expect("poisoned").file = Some(path.clone());
        path
    }

    #[test]
    fn typed_roundtrip_in_memory_and_on_disk() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let path = reset_and_temp();
        set("count", Value::I64(7));
        set("name", Value::String("hui yu".into()));
        set("pi", Value::F64(std::f64::consts::PI));
        set("flag", Value::Bool(true));
        assert!(flush(), "桌面应落盘成功");
        // 会话内 get 保真
        assert_eq!(get("count"), Some(Value::I64(7)));
        assert_eq!(get("flag"), Some(Value::Bool(true)));
        // 清空内存 + 从盘读回：跨会话归一到四型
        store().write().expect("poisoned").map.clear();
        assert!(load(), "既有文件应可载入");
        assert_eq!(get("count"), Some(Value::I64(7)));
        assert_eq!(get("name"), Some(Value::String("hui yu".into())));
        assert_eq!(get("pi"), Some(Value::F64(std::f64::consts::PI)));
        assert_eq!(get("flag"), Some(Value::Bool(true)));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn atomic_write_leaves_no_tmp_and_is_parseable() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let path = reset_and_temp();
        set("k", Value::String("v".into()));
        assert!(flush());
        // rename 已消费 .tmp ⇒ 目标在、临时文件不残留（判据 2 的可观测契约）
        assert!(path.exists(), "目标文件应存在");
        let tmp = path.with_file_name("settings.toml.tmp");
        assert!(!tmp.exists(), "原子替换后不应残留 .tmp");
        // 落盘内容是完整可解析的 typed flat-TOML
        let text = std::fs::read_to_string(&path).expect("read back");
        let parsed = parse(&text);
        assert_eq!(parsed.get("k"), Some(&Value::String("v".into())));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn throttle_bit_gates_maybe_flush() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let path = reset_and_temp();
        set("n", Value::I64(1));
        // 无落盘基准 + 脏 ⇒ since=0 立即落，清脏位
        assert!(flush_if_needed(Duration::ZERO), "够龄（0）且脏应落盘");
        assert!(!is_dirty(), "落盘后脏位应清零");
        // 刚 flush 过（基准=now）⇒ 真实 THROTTLE 内不重复落
        set("n", Value::I64(2));
        assert!(is_dirty(), "set 后应重新标脏");
        assert!(!maybe_flush(), "距上次落盘不足阈值时应跳过（节流位）");
        // since=0 绕过阈值 ⇒ 立即可落，验证脏内容确已落盘
        assert!(flush_if_needed(Duration::ZERO));
        store().write().expect("poisoned").map.clear();
        assert!(load());
        assert_eq!(get("n"), Some(Value::I64(2)), "节流绕过后落盘的应是最新值");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn clean_store_maybe_flush_is_noop() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _path = reset_and_temp();
        // 无改动（非脏）⇒ maybe_flush / flush_if_needed 均不落、返回 false
        assert!(!is_dirty());
        assert!(!maybe_flush());
        assert!(!flush_if_needed(Duration::ZERO), "未脏时即便 since=0 也不应落盘");
    }

    #[test]
    fn quote_escape_roundtrips_special_chars() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let path = reset_and_temp();
        // 含引号、反斜杠、换行、制表、`=`、中文的 key 与 value 应无损往返
        set("a\"b\\c=d".into(), Value::String("行1\n行2\t制表＝等号\"引号\\反斜".into()));
        assert!(flush());
        store().write().expect("poisoned").map.clear();
        assert!(load());
        assert_eq!(
            get("a\"b\\c=d"),
            Some(Value::String("行1\n行2\t制表＝等号\"引号\\反斜".into())),
            "转义 round-trip 应严格无损"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn remove_reports_and_marks_dirty_only_when_hit() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _path = reset_and_temp();
        set("gone", Value::I64(1));
        assert!(flush());
        assert!(!is_dirty());
        assert_eq!(remove("nope"), None);
        assert!(!is_dirty(), "删不存在的键不应标脏");
        assert_eq!(remove("gone"), Some(Value::I64(1)));
        assert!(is_dirty(), "真删掉了才标脏");
        assert!(keys().is_empty());
    }

    #[test]
    fn serialize_is_key_sorted_and_deterministic() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _path = reset_and_temp();
        let mut m: HashMap<String, Value> = HashMap::new();
        m.insert("zeta".into(), Value::I64(1));
        m.insert("alpha".into(), Value::Bool(false));
        let s1 = serialize(&m);
        let s2 = serialize(&m);
        assert_eq!(s1, s2, "同状态序列化应字节一致");
        // alpha 应排在 zeta 前
        let ia = s1.find("alpha").expect("has alpha");
        let iz = s1.find("zeta").expect("has zeta");
        assert!(ia < iz, "key 应字典序输出");
        assert!(s1.contains("\"alpha\" = false"), "Bool 裸写：{s1}");
        assert!(s1.contains("\"zeta\" = 1"), "整数裸写：{s1}");
    }
}
