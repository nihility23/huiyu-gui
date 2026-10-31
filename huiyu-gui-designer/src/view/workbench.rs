//! 设备调试工作台主视图（`ui/main`，crate 内 `assets/ui/main.ui`）。
//!
//! 首期（M9·F 先行批次）承载 S1 设备发现 + S3 实时 logcat：
//! - 设备表 / logcat 缓冲住在 [`crate::device`] 的静态量里，后台任务结果走框架投递队列，
//!   本视图只做「tick 取回 → 写字段 → 框架重绘」（与 example/usb.rs 同法）；
//! - 所有 adb 阻塞调用经框架并发投递原语 [`task::spawn`] 落后台线程，UI 回调零系统调用；
//! - Input 一律用 `@confirm` 把文本存进视图字段，动作按钮读字段执行——
//!   避免在回调里同步跑子进程。

use tracing::debug;
use huiyu_gui::core::app::nav_context;
use huiyu_gui::core::catalog;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::task;
use huiyu_gui::core::component::widget::code::{Code, CodeLang};
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::component::widget::tab::{SplitZone, TabDynamicPage};
use huiyu_gui::core::event::Event;
use huiyu_gui::common::util::file_util;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_macros::view;

use crate::canvas::DesignCanvas;
use crate::device::{self, logcat, pipeline, screenshot, DeviceItem};
use crate::design::{self, DesignPropRow, DesignTreeNode, PaletteItem};
use crate::project::{self, OpenFileItem, ProjectNode};
use crate::view::detached_editor::DETACHED_DOC_KEY;

/// 默认卸载/查询包名（示例工程身份，与 Cargo.toml metadata.hygui 一致）。
const DEFAULT_PKG: &str = "com.huiyu.gui.example";
/// 默认被打包 crate 名（首期 F3 打包目标固定 huiyu-gui-example）。
const DEFAULT_CRATE: &str = "huiyu-gui-example";

/// Phase 2 编辑器页演示用的 Rust 源码样例（覆盖 fn/let/关键字/类型/字符串/注释/数字）。
const CODE_SAMPLE_RUST: &str = r#"//! Huiyu Studio · 代码编辑器演示（Phase 2）
use std::collections::HashMap;

/// 一个简单的 greet 函数，展示关键字 / 类型 / 字符串高亮。
pub fn greet(name: &str) -> String {
    let count = 42;
    let mut map: HashMap<String, u32> = HashMap::new();
    map.insert("answer".to_string(), count);
    if name.is_empty() {
        return String::from("Hello, world");
    }
    // 行注释：数字 3.14 与布尔 true / false 也会着色
    let ok = count > 10 && true;
    format!("Hello, {}! ({} 条)", name, map.len())
}

fn main() {
    let msg = greet("Huiyu");
    println!("{}", msg);
}
"#;

/// 级别文本 → 字符（"all"/空 = 不过滤）。
fn parse_level(text: &str) -> Option<char> {
    let t = text.trim().to_uppercase();
    if t.is_empty() || t == "ALL" {
        None
    } else {
        t.chars().next().filter(|c| matches!(c, 'V' | 'D' | 'I' | 'W' | 'E' | 'F'))
    }
}

// ===== 输出面板四页签（对齐原型 `outTabs` + `#outLog` 页签内 HTML 映射）=====

/// 「编译输出」页签初始占位文本（首次追加时替换）。
const OUT_IDLE: &str = "Huiyu Studio 就绪。";
/// 各页签正文色（原型按行分色，本框架一个 `Label` 一色 → 按页签取主色）。
const OUT_COLOR_ISSUES: &str = "#ff9c9c";
const OUT_COLOR_BUILD: &str = "#3fb950";
const OUT_COLOR_APP: &str = "#79c0ff";
const OUT_COLOR_CONSOLE: &str = "#d2a8ff";
/// 页签选中 / 未选中底色（选中态蓝底，未选中与面板 `#1b1e26` 同色以融为一条）。
const OUT_BG_ON: &str = "#223a55";
const OUT_BG_OFF: &str = "#1b1e26";

/// 「问题」页签种子内容（原型 5 条诊断行：2 错误 / 2 警告 / 1 提示，数据模拟）。
const OUT_ISSUES_SEED: &str = "✗ 错误  ui/DeviceCard.ui   34  'color' 属性未定义，可能缺少 theme 引用\n\
✗ 错误  src/main.rs         87  无法解析符号 'device_model'（candidate: device_model_）\n\
⚠ 警告  ui/ChartView.ui     21  未使用属性 'axisVisible'\n\
⚠ 警告  ui/SettingsPage.ui   9  绑定形成循环依赖：width ↔ implicitWidth\n\
·  提示  src/main.rs         17  建议为 Switch 添加 accessibleName";
/// 「应用程序输出」页签种子内容（原型 3 行运行期日志）。
const OUT_APP_SEED: &str = "[INFO] 设备监控中心 已启动 · 24 台设备在线\n\
[INFO] .ui 热重载已启用 · 采集周期 5s · 加密通道已开启\n\
[WARN] 终端 D-04 心跳超时，状态切换为 离线";
/// 「调试控制台」页签种子内容（原型 rust-gdb 会话回显 4 行）。
const OUT_CONSOLE_SEED: &str = "rust-gdb> break src/device_monitor.rs:9\n\
Breakpoint 1 at 0x55d2a41: file src/device_monitor.rs, line 9.\n\
rust-gdb> continue\n\
Breakpoint 1 hit (第 12 次)";

/// 页签文案：选中态加 `● ` 前缀（`Button.text` 走运行期绑定，无需重建子树）。纯函数，可单测。
fn tab_label(index: usize, cur: usize, name: &str) -> String {
    if index == cur {
        format!("● {name}")
    } else {
        name.to_string()
    }
}

/// 页签底色：选中蓝底 / 未选中融背。纯函数，可单测。
fn tab_bg(index: usize, cur: usize) -> &'static str {
    if index == cur {
        OUT_BG_ON
    } else {
        OUT_BG_OFF
    }
}

/// 双击判定窗口（毫秒）：与浏览器/OS 常用双击间隔一致。
const DOUBLE_CLICK_MS: u64 = 500;

/// M15·C2 编辑器分屏副栏存档项：文档模型路径 + 当时生效的分屏缘。
/// 用具名结构体而非元组：`#[view]` 宏的字段解析器不容泛型内的逗号（`Vec<(A, B)>` 解析断列）；
/// `FieldAccessor` derive 产 `FieldGettable`，经 list/table 的 blanket impl 满足 `#[view_impl]`
/// 对视图 `Vec<T>` 字段的 `ListItemData + TableItemData` 约束（本字段不绑任何数据组件，纯内部态）。
#[derive(Clone, Debug, PartialEq, Eq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct SplitOpen {
    /// 文档绝对路径（与 `open_files[].path` 对齐）
    pub path: String,
    /// 当时命中的分屏缘（重放 `move_tab_to_split` 的方向参数）
    pub zone: SplitZone,
}

/// B3：属性值类型（[`catalog::AttrKind`]）→ 单字符控件标记（供属性面板行前缀，提示录入形态）。
fn kind_label(kind: catalog::AttrKind) -> &'static str {
    use catalog::AttrKind as K;
    match kind {
        K::Color => "🎨", // 颜色（#rrggbb）
        K::Length => "📏", // 长度（带 px/dp 单位）
        K::Percent => "%", // 百分比
        K::Number => "🔢", // 纯数值
        K::Bool => "☑",  // 布尔 true/false
        K::Enum => "🔽", // 枚举（下拉取值域）
        K::Url => "🔗",  // 资源 url(...)
        K::Text | K::Template | K::Interp => "🅰", // 文本/模板/插值
        K::Other => "📝", // 其它（原样文本）
    }
}

/// B3 / M22·C2：据 catalog 元数据为选中节点自动生成属性表单行——合并「组件专有 /
/// 自定义形参」+「框架通用」两个属性集（去重），每项携 [`catalog::guess_kind`] 类型标记
/// 与当前值（`canvas.attr_value`）。
///
/// 专有属性表的**两个来源**（C2 的关键接线）：
/// - 内置 tag → [`catalog::find_attrs`]（静态 `ATTRS` 表）；
/// - 应用侧自定义组件 → [`catalog::entry`] 的注册表条目（B 通道 `describe_custom_widget`
///   登记的属性名表 / A 通道 `Component {}` 定义块提取的形参名表，即 D3「形参经 catalog 暴露」）。
///   设计器不新增任何硬编码 tag 名单——运行期注册了什么就出什么条目。
///
/// 排序：已编辑（有当前值）优先、其内专有/形参、最后通用。空节点/未选中返空。
/// 纯函数（依赖注入 `attr_value`），可无头单测。
fn build_prop_rows(
    tag: &str,
    mut attr_value: impl FnMut(&str) -> Option<String>,
) -> Vec<DesignPropRow> {
    let main = catalog::canonical(tag);
    // 专有属性名：静态表优先，未登记时取 M22 注册表条目（自定义组件的形参/属性名表）。
    let mut own_names: Vec<String> = Vec::new();
    let mut is_param = false;
    if let Some(attrs) = catalog::find_attrs(main) {
        own_names = attrs.iter().map(|a| a.to_string()).collect();
    } else if let Some(e) = catalog::entry(tag) {
        if e.source != catalog::CatalogSource::Builtin {
            own_names = e.attrs.clone();
            is_param = true;
        }
    }
    // 通用集去重（自定义形参常撞 `color`/`text` 这类通用名，同名只保留专有那一条）。
    let uni_names: Vec<String> = catalog::UNIVERSAL_ATTRS
        .iter()
        .map(|a| a.to_string())
        .filter(|n| !own_names.contains(n))
        .collect();

    // 组装行：先算当前值，编辑过的聚类置顶。
    struct Cand {
        name: String,
        /// `own`（内置专有）/ `param`（自定义形参）/ `universal`（框架通用）。
        section: &'static str,
        val: Option<String>,
    }
    let own_section: &'static str = if is_param { "param" } else { "own" };
    let mut cands: Vec<Cand> = Vec::with_capacity(own_names.len() + uni_names.len());
    for name in own_names {
        let val = attr_value(&name);
        cands.push(Cand { name, section: own_section, val });
    }
    for name in uni_names {
        let val = attr_value(&name);
        cands.push(Cand { name, section: "universal", val });
    }
    // 排序：已编辑 > 专有/形参 > 通用；同组内按名字典序。
    cands.sort_by(|a, b| {
        let rank = |c: &Cand| match (&c.val, c.section) {
            (Some(_), _) => 0u8,  // 已编辑
            (None, "universal") => 2, // 通用未设
            (None, _) => 1,       // 专有/形参未设
        };
        rank(a).cmp(&rank(b)).then_with(|| a.name.cmp(&b.name))
    });

    cands
        .into_iter()
        .map(|c| {
            let kind = catalog::guess_kind(&c.name);
            let shown = c.val.unwrap_or_else(|| "—".to_string());
            // 形参行加 🧩 前缀：与内置专有行一眼区分（值域由定义块默认、可留空）。
            let mark = if c.section == "param" { "🧩 " } else { "" };
            DesignPropRow {
                id: c.name.clone(),
                name: format!("{mark}{} {} = {}", kind_label(kind), c.name, shown),
                section: c.section.to_string(),
            }
        })
        .collect()
}

/// M22·C2：`Component {}` 定义块（A 通道模板本体）的**只读**属性行。
///
/// 定义块本身不是可实例化 tag（catalog 里登记的是它提取出的**形参名表**、键为 `name:` 值），
/// 因此不能走 [`build_prop_rows`]；这里按文档现场给出的属性名逐行列出，`section` 恒为
/// `readonly`——面板只呈现不回写，要改形参默认值请回文本编辑器（避免设计器把一个
/// 尚不存活的模板实例当普通组件改属性）。
fn build_readonly_rows(names: &[String], mut attr_value: impl FnMut(&str) -> Option<String>) -> Vec<DesignPropRow> {
    names
        .iter()
        .map(|k| {
            let kind = catalog::guess_kind(k);
            let shown = attr_value(k).unwrap_or_else(|| "—".to_string());
            DesignPropRow {
                id: k.clone(),
                name: format!("🔒 {} {} = {}", kind_label(kind), k, shown),
                section: "readonly".to_string(),
            }
        })
        .collect()
}

// ===== M21·E1/E2 纯函数（文档撤销环 + 查找替换匹配计数，进 designer 门禁）=====

/// 撤销栈深度上限（超出从栈底裁剪，避免无界增长）。
const UNDO_LIMIT: usize = 256;
/// 编辑合批窗口（毫秒）：窗口内连续键入并入同一撤销组，跨窗口起新组。
const UNDO_BATCH_MS: u64 = 600;

/// 把 `old_text`（编辑前整文档态）按时间合批记入撤销环：距上次编辑 < `batch_ms` 视为同批不重复入栈，
/// 否则把 `old_text` 压入 undo 栈并清空 redo 栈（新编辑使既有 redo 失效）。纯函数，可单测。
fn doc_edit_record(
    undo: &mut Vec<String>,
    redo: &mut Vec<String>,
    last_ms: &mut u64,
    now_ms: u64,
    old_text: &str,
    batch_ms: u64,
) {
    let in_batch = now_ms.saturating_sub(*last_ms) < batch_ms;
    if !in_batch {
        undo.push(old_text.to_string());
        if undo.len() > UNDO_LIMIT {
            undo.remove(0);
        }
        redo.clear();
    }
    *last_ms = now_ms;
}

/// 撤销：弹出 undo 栈顶作为回退目标，并把 `current` 压入 redo 栈；无可撤销返回 None。纯函数。
fn doc_undo(undo: &mut Vec<String>, redo: &mut Vec<String>, current: &str) -> Option<String> {
    let prev = undo.pop()?;
    redo.push(current.to_string());
    Some(prev)
}

/// 重做：弹出 redo 栈顶作为前进目标，并把 `current` 压回 undo 栈；无可重做返回 None。纯函数。
fn doc_redo(undo: &mut Vec<String>, redo: &mut Vec<String>, current: &str) -> Option<String> {
    let next = redo.pop()?;
    undo.push(current.to_string());
    Some(next)
}

/// 把字节下标夹取到最近的字符边界（向前），避免非边界切片 panic。纯函数。
fn snap_boundary(text: &str, i: usize) -> usize {
    let mut j = i.min(text.len());
    while j > 0 && !text.is_char_boundary(j) {
        j -= 1;
    }
    j
}

/// 统计 `query` 在 `text` 中的非重叠命中数（大小写不敏感）；空 query 返 0。纯函数，可单测。
fn count_matches(text: &str, query: &str) -> usize {
    if query.is_empty() {
        return 0;
    }
    let tl = text.to_lowercase();
    let q = query.to_lowercase();
    let mut n = 0usize;
    let mut pos = 0usize;
    while let Some(i) = tl[pos..].find(&q) {
        n += 1;
        pos += i + q.len();
    }
    n
}

/// 从 `from`（含）起找 `query` 的下一个命中，返回起始字节下标；无命中返 None。纯函数。
fn find_next_from(text: &str, query: &str, from: usize) -> Option<usize> {
    if query.is_empty() {
        return None;
    }
    let tl = text.to_lowercase();
    let q = query.to_lowercase();
    let start = from.min(tl.len());
    tl[start..].find(&q).map(|i| start + i)
}

/// 找 `before`（不含）之前最后一个命中起始下标；无则 None。`before = usize::MAX` 取全文最后一处。纯函数。
fn find_last_before(text: &str, query: &str, before: usize) -> Option<usize> {
    if query.is_empty() {
        return None;
    }
    let tl = text.to_lowercase();
    let q = query.to_lowercase();
    let mut result: Option<usize> = None;
    let mut pos = 0usize;
    while let Some(i) = tl[pos..].find(&q) {
        let s = pos + i;
        if s >= before {
            break;
        }
        result = Some(s);
        pos = s + q.len();
    }
    result
}

/// `pos` 恰为某命中起始下标时返回其序号（1 基）；否则返 0。纯函数。
fn match_ordinal(text: &str, query: &str, pos: usize) -> usize {
    if query.is_empty() {
        return 0;
    }
    let tl = text.to_lowercase();
    let q = query.to_lowercase();
    let mut n = 0usize;
    let mut p = 0usize;
    while let Some(i) = tl[p..].find(&q) {
        let s = p + i;
        if s >= pos {
            return if s == pos { n + 1 } else { 0 };
        }
        n += 1;
        p = s + q.len();
    }
    0
}

/// 替换 `[start, start+query.len())` 单处为 `replacement`，返回新全文。纯函数。
fn replace_one_at(text: &str, start: usize, query: &str, replacement: &str) -> String {
    let q = query.to_lowercase();
    let s = snap_boundary(text, start);
    let e = snap_boundary(text, s + q.len());
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..s]);
    out.push_str(replacement);
    out.push_str(&text[e..]);
    out
}

/// 替换全部非重叠命中，返回 (新全文, 替换数)；空 query 原样返回 (0)。纯函数。
fn replace_all(text: &str, query: &str, replacement: &str) -> (String, usize) {
    if query.is_empty() {
        return (text.to_string(), 0);
    }
    let tl = text.to_lowercase();
    let q = query.to_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut last = 0usize;
    let mut pos = 0usize;
    let mut n = 0usize;
    while let Some(i) = tl[pos..].find(&q) {
        let s = snap_boundary(text, pos + i);
        let e = snap_boundary(text, s + q.len());
        out.push_str(&text[last..s]);
        out.push_str(replacement);
        last = e;
        pos = (pos + i + q.len()).max(pos + 1);
        n += 1;
    }
    out.push_str(&text[last..]);
    (out, n)
}

/// 设备工作台视图模型
#[view("ui/main.ui")]
pub struct WorkbenchView {
    /// 顶栏 adb 定位状态（`{{adb_status}}`）
    pub adb_status: String,
    /// 设备清单文本（`{{devices_text}}`）
    pub devices_text: String,
    /// 设备台数（`{{count_text}}`）
    pub count_text: String,
    /// 设备行列表（`{{device_list}}` 绑定到设备页 List.data；Phase 6 点击行选中）
    pub device_list: Vec<DeviceItem>,
    /// 无在线可用设备时为 true（`{{device_disabled}}` 绑定到操作按钮 disabled 即时置灰）
    pub device_disabled: bool,
    /// logcat 采集状态（`{{log_status}}`）
    pub log_status: String,
    /// logcat 面板文本（`{{log_text}}`）
    pub log_text: String,
    /// 底部状态条（`{{status_label}}`）
    pub status_label: String,

    // ===== 以下为动作按钮读取的输入暂存（不直接绑定展示） =====
    /// 配对地址 IP:port（无线调试弹窗上的端口，每次打开会变）
    pub pair_addr: String,
    /// 配对码 6 位
    pub pair_code: String,
    /// 连接地址 IP:port 或 mDNS 名
    pub conn_addr: String,
    /// logcat tag 过滤（空 = 全量；默认 HuiyuGui）
    pub log_tag: String,
    /// logcat 关键字过滤
    pub keyword: String,
    /// logcat 级别过滤文本（all/V/D/I/W/E）
    pub level: String,
    /// 卸载目标包名
    pub pkg: String,
    /// F3 被打包 crate 名（构建命令与产物目录用；@confirm 存值）
    pub crate_pkg: String,
    /// F3 打包屏幕方向（`--orientation` 取值；空 = 不锁，沿用壳既有）。@confirm 存值
    pub orientation: String,
    /// F3 流水线阶段状态文本（`{{pipeline_status}}`，帧 tick 据 stage+message 刷新）
    pub pipeline_status: String,
    /// F3 流水线运行态节流：上一帧是否在跑（仅跃变/在跑时重算状态文本）
    pub pipeline_running: bool,
    /// F4 当前截屏临时文件路径（`{{screenshot_path}}` 绑定到设备截屏 Image.src；每次唯一命名）
    pub screenshot_path: String,
    /// F4 截屏提示文本（`{{shot_hint}}`）
    pub shot_hint: String,
    /// F4 轮询按钮文案（`{{shot_poll_text}}`）
    pub shot_poll_text: String,
    /// F4 轮询开关（内部态）
    pub shot_polling: bool,
    /// F4 轮询节流：上次发起截屏的秒级时间戳（≥ 1s 一跳）
    pub shot_last_secs: u64,
    /// adb 路径手填暂存（不绑定展示，Input 自持文本）
    pub adb_override_input: String,
    /// 「暂停/恢复」按钮文案（`{{pause_text}}`）
    pub pause_text: String,
    /// log_status 重算节流：上次采集运行态（仅状态变化时重算文案，Phase 6 空闲早退）
    pub log_status_running: bool,
    /// log_status 重算节流：上次设备序列号
    pub log_status_serial: String,
    /// log_status 重算节流：上次 tag 过滤
    pub log_status_tag: String,

    // ===== 以下为 IDE 外壳（Phase 1）新增绑定字段 =====
    /// 左侧面板标题（随模式切换：项目 / 组件箱 / …）
    pub side_title: String,
    /// 左侧面板提示文本（Phase 3/4 换成项目树 / 组件箱）
    pub side_hint: String,
    /// 编辑器页占位提示（Phase 2/3 换成 Code 组件）
    pub editor_hint: String,
    /// 底部输出面板文本（构建/运行/操作日志汇聚）
    pub output_text: String,
    /// 状态栏当前模式标签
    pub status_mode: String,
    /// 编辑器页当前文档文本（`{{current_code_text}}` 绑定到 Code.text；初始为内置 Rust 样例）
    pub current_code_text: String,
    /// 编辑器页当前文档语言（`{{current_code_lang}}` 绑定到 Code.language：rust/ui/toml/plain）
    pub current_code_lang: String,
    /// 当前打开文档路径（空 = 仅内置样例未打开真实文件；状态栏/标题回显用）
    pub current_file_path: String,
    /// 项目树数据（`{{project_tree}}` 绑定到侧栏 Tree.data；Phase 3 打开工程后填充）
    pub project_tree: Vec<ProjectNode>,
    /// 已打开编辑器列表（`{{open_files}}` 绑定到编辑器页 Tab 条 List.data）
    pub open_files: Vec<OpenFileItem>,
    /// 最近项目列表（`{{recent_projects}}` 绑定到欢迎页 List.data；点击回开对应工程目录）
    pub recent_projects: Vec<OpenFileItem>,
    /// 工程根路径手填暂存（不绑定展示，Input 自持文本，@confirm 存值）
    pub project_root_input: String,

    // ===== 以下为设计器模式（Phase 4）绑定/内部字段 =====
    /// 组件箱条目（`{{palette}}` 绑定到设计器页左 List.data）
    pub palette: Vec<PaletteItem>,
    /// 对象树/大纲行（`{{design_tree}}` 绑定到左栏「大纲」Tree.data；由当前 `.ui` 文本经 CST 展平）
    pub design_tree: Vec<DesignTreeNode>,
    /// 属性面板行（`{{design_props}}` 绑定到左栏「属性」Tree.data；B3 据 catalog 元数据 + 当前节点值自动派生）
    pub design_props: Vec<DesignPropRow>,
    /// 选中节点属性清单文本（`{{prop_desc}}`，供属性面板展示当前属性）
    pub prop_desc: String,
    /// 当前选中节点路径（空=未选中；如 "0"/"0.2"）
    pub selected_path: String,
    /// 属性名暂存（@confirm 存值，「应用属性」读取）
    pub prop_key: String,
    /// 属性值暂存（@confirm 存值，「应用属性」读取）
    pub prop_value: String,

    // ===== 以下为工程视图（M9·D2）Include 引用图绑定字段 =====
    /// 当前 `.ui` 文档的 Include 引用关系行（`{{include_refs}}` 绑定到左栏「引用」Tree.data）；
    /// 每行 `#[key] id` = 相关片段绝对路径（点击复用 `click_tree_item` 跳转打开），`name` = 方向化描述文本。
    /// 非 `.ui` 文档 / 未打开文件时为空。
    pub include_refs: Vec<ProjectNode>,
    /// 引用图摘要文本（`{{include_ref_text}}`）：正被 N 处引用 / 引用 M 个片段 的一句话提示。
    pub include_ref_text: String,

    // ===== 编辑工作台细节（对齐原型 `outTabs` 页签切换 / 项目树双击 / toast 通知）=====
    /// 输出面板当前页签：0=问题 1=编译输出 2=应用程序输出 3=调试控制台（仅视图内部读写）。
    pub out_tab: usize,
    /// 四个页签按钮文案（选中态加 `● ` 前缀 + 诊断计数徽章，`Button.text` 运行期绑定）。
    pub out_tab_issues_text: String,
    pub out_tab_build_text: String,
    pub out_tab_app_text: String,
    pub out_tab_console_text: String,
    /// 四个页签按钮底色（选中态蓝底，未选中与面板同色以融为一条）。
    pub out_tab_issues_bg: String,
    pub out_tab_build_bg: String,
    pub out_tab_app_bg: String,
    pub out_tab_console_bg: String,
    /// 输出面板正文色（`{{output_color}}`，随页签切换：诊断/构建/运行/调试各配一色）。
    pub output_color: String,
    /// 页签条右端一句话提示（`{{out_tab_hint}}`）。
    pub out_tab_hint: String,
    /// 「编译输出」页签正文：`push_output` / 流水线日志的真实累加区（切页不丢，保留最近 200 行）。
    pub out_build: String,
    /// 「问题」页签正文（诊断行，数据模拟对齐原型）。
    pub out_issues: String,
    /// 「应用程序输出」页签正文（运行期日志，数据模拟）。
    pub out_app: String,
    /// 「调试控制台」页签正文（rust-gdb 命令回显，数据模拟）。
    pub out_console: String,
    /// 双击判定：上次点击的项目树文件路径（框架 `Tree` 无 doubleclick 事件，应用层合成）。
    pub last_click_path: String,
    /// 双击判定：上次点击的毫秒时间戳（同一路径 500ms 内二次点击视为双击）。
    pub last_click_ms: u64,
    /// 标签条右键命中的标签索引（`on_tab_context` 暂存，供 `on_tab_menu_select` 定位关闭目标；
    /// `usize::MAX` = 未命中任何标签）。分屏态下为**主栏条带索引**，经
    /// [`main_strip_model_indices`](Self::main_strip_model_indices) 折算回模型索引后消费。
    pub context_tab_index: usize,

    /// M15·C2 编辑器分屏副栏存档：(模型路径, 当时生效的分屏缘)。`sync_editor_tabs` 每次全量
    /// 重注页后按其重放 `move_tab_to_split`（切标签 / 整树重建不丢分屏形态）；副栏 × 合回
    /// （经 `@change` 上抛）、关闭标签与「拖到标签条/中区普通打开」均把该路径移出存档。
    pub split_opens: Vec<SplitOpen>,

    // ===== M21·E2 文档级撤销/重做（编辑器 Code 文本，按输入合批）=====
    /// 编辑前整文档快照栈（栈顶 = 上一次可回退态）。
    pub undo_stack: Vec<String>,
    /// 被撤销的快照栈（供 redo 回补）。
    pub redo_stack: Vec<String>,
    /// 合批时间戳（毫秒）：距上次编辑 < 批窗口并入同一撤销组。
    pub undo_last_ms: u64,

    // ===== M21·E1 查找/替换浮条（FloatLayout，Ctrl+F 唤起 / Esc 收起）=====
    /// 查找浮条是否可见（`{{find_visible}}` 绑定 FloatLayout.visible，框架按跃变注册/注销 Overlay）。
    pub find_visible: bool,
    /// 查找关键字（Input `@input` 实时存值；大小写不敏感匹配）。
    pub find_text: String,
    /// 替换文本（Input `@input` 实时存值）。
    pub replace_text: String,
    /// 命中计数/位置回显（`{{find_hit_text}}` 绑定浮条 Label）。
    pub find_hit_text: String,
    /// 当前命中起始字节下标（usize::MAX = 未定位）。
    pub find_pos: usize,
    /// 命中总数（重新查找/换关键字时刷新）。
    pub find_total: usize,
}

impl WorkbenchView {
    /// 设备表 → 文本三件套（tick 与手动刷新共用）。
    fn refresh_devices_text(&mut self) {
        device::clamp_selected();
        let idx = device::SELECTED.load(std::sync::atomic::Ordering::Relaxed);
        self.devices_text = device::render_devices(idx);
        // Phase 6：同步可点击设备行列表（选中行前缀 ▶）与「无在线设备」置灰位。
        self.device_list = device::device_rows(idx);
        self.device_disabled = !device::has_online_device();
        let n = device::DEVICES.lock().map(|g| g.len()).unwrap_or(0);
        self.count_text = format!("共 {n} 台");
    }

    /// 按当前过滤设置重算 log 文本（改过滤/暂停中强刷共用）。
    /// 同步推进 SENT 节流位：快照与视图一致性由 render_tail 单源保证。
    fn refresh_log_text(&mut self) {
        self.log_text = logcat::render_tail(parse_level(&self.level), &self.keyword);
    }

    /// 向「编译输出」页签追加一行（带简单时间戳，保留最近若干行）。
    /// 关键：写入的是页签专属累加区 `out_build`，当前停在其它页签时不打扰正文（切回即可见）。
    fn push_output(&mut self, line: &str) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() % 86400)
            .unwrap_or(0);
        let (h, m, s) = (stamp / 3600, (stamp % 3600) / 60, stamp % 60);
        self.append_build(&format!("[{:02}:{:02}:{:02}] {}", h, m, s, line));
    }

    /// 向「编译输出」页签追加一段多行文本（无逐行时间戳；F3 构建日志整块回投用）。
    fn append_output_block(&mut self, block: &str) {
        self.append_build(block);
    }

    /// 追加到「编译输出」正文并投影到面板（超 200 行从头部裁剪，避免无限增长）。
    fn append_build(&mut self, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        if self.out_build.trim() == OUT_IDLE {
            self.out_build = text.to_string();
        } else {
            let mut lines: Vec<&str> = self.out_build.lines().collect();
            lines.extend(text.lines());
            let start = lines.len().saturating_sub(200);
            self.out_build = lines[start..].join("\n");
        }
        self.sync_output();
    }

    /// 把当前页签的正文 / 正文色 / 提示投影到 `output_text` 等绑定字段，并刷新页签选中态。
    /// 页签切换与日志追加共用（普通容器不支持运行期 `visible`，故正文单源换发）。
    fn sync_output(&mut self) {
        let (text, color, hint) = match self.out_tab {
            0 => (self.out_issues.clone(), OUT_COLOR_ISSUES, "诊断快照（模拟 rust-analyzer）· 双击项目树 .ui 行可进设计模式"),
            1 => (self.out_build.clone(), OUT_COLOR_BUILD, "cargo / 流水线实时日志（真实）"),
            2 => (self.out_app.clone(), OUT_COLOR_APP, "应用运行期日志（数据模拟）"),
            _ => (self.out_console.clone(), OUT_COLOR_CONSOLE, "rust-gdb 会话回显（数据模拟，配合调试模式）"),
        };
        self.output_text = text;
        self.output_color = color.to_string();
        self.out_tab_hint = hint.to_string();
        self.refresh_out_tabs();
    }

    /// 刷新四个页签按钮的文案与底色（选中态加 `● ` 前缀 + 蓝底；诊断页带条数徽章）。
    fn refresh_out_tabs(&mut self) {
        let cur = self.out_tab;
        let issues = self.out_issues.lines().count();
        self.out_tab_issues_text = tab_label(0, cur, &format!("问题 · {issues}"));
        self.out_tab_build_text = tab_label(1, cur, "编译输出");
        self.out_tab_app_text = tab_label(2, cur, "应用程序输出");
        self.out_tab_console_text = tab_label(3, cur, "调试控制台");
        self.out_tab_issues_bg = tab_bg(0, cur).to_string();
        self.out_tab_build_bg = tab_bg(1, cur).to_string();
        self.out_tab_app_bg = tab_bg(2, cur).to_string();
        self.out_tab_console_bg = tab_bg(3, cur).to_string();
    }

    /// 切换输出面板页签并重投正文。
    fn set_out_tab(&mut self, index: usize) {
        self.out_tab = index;
        self.sync_output();
    }

    /// 当前毫秒时间戳（双击判定用；获取失败返 0，只会退化为“永不成双”）。
    fn now_millis() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    /// 发起一次设备截屏（校验 adb + 在线设备）；成功回投经帧 tick 写 screenshot_path。
    fn capture_shot(&mut self) {
        let Some(adb) = device::adb_path() else {
            self.shot_hint = "未找到 adb，无法截屏".to_string();
            return;
        };
        let Some(dev) = device::selected_device() else {
            self.shot_hint = "未找到在线设备/模拟器".to_string();
            return;
        };
        self.shot_last_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        screenshot::request_capture(adb, dev.serial.clone());
    }

    /// 启动 F3 流水线：校验 adb + 在线设备 → 后台线程跑，日志经帧 tick 回投「编译输出」面板。
    fn start_pipeline(&mut self, mode: pipeline::Mode) {
        if pipeline::is_running() {
            self.status_label = "流水线运行中，请先「停止」或等待完成".to_string();
            return;
        }
        let Some(adb) = device::adb_path() else {
            self.status_label = "未找到 adb，无法打包/安装".to_string();
            self.push_output("流水线未启动：未找到 adb");
            return;
        };
        let Some(dev) = device::selected_device() else {
            self.status_label = "未找到在线设备/模拟器（可先启动 AVD；设备每 2s 自动刷新）".to_string();
            self.push_output("流水线未启动：无在线设备");
            return;
        };
        let root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let (crate_name, app_id, orientation, serial) = (
            self.crate_pkg.trim().to_string(),
            self.pkg.trim().to_string(),
            self.orientation.trim().to_string(),
            dev.serial.clone(),
        );
        if pipeline::start(mode, adb, serial, crate_name, app_id, orientation, root) {
            let mlabel = if mode == pipeline::Mode::Full { "打包→安装→启动" } else { "安装→启动" };
            self.status_label = format!("流水线启动：{mlabel} → {}", dev.display_name());
            // 对齐原型 runBuild：开始构建即清空旧日志并切到「编译输出」页签（流水线也重置了自方缓冲）。
            self.out_build = String::new();
            self.set_out_tab(1);
            self.push_output(&format!("== 流水线启动（{mlabel} → {}）==", dev.display_name()));
            global_api::notification("构建", &format!("流水线已启动：{mlabel} → {}", dev.display_name()), MessageType::Info, 2400);
        }
    }

    /// 命令式切换中心 Tab 到指定页索引，并同步状态栏模式名 / 侧栏标题。
    fn switch_mode(&mut self, index: usize, mode: &str, side_title: &str) {
        global_api::with_tab_by_id("center_tab", |tab| {
            tab.selected_index = index;
        });
        self.status_mode = mode.to_string();
        self.side_title = side_title.to_string();
    }

    /// 当前文档是否为 `.ui` 界面文件（决定左栏「大纲 / 属性」面板是否有内容可呈现）。
    fn is_ui_doc(&self) -> bool {
        self.current_file_path.to_lowercase().ends_with(".ui")
    }

    /// 打开一个文件到编辑器：读文本 → 按扩展名设语言 → 追加到已打开列表 → 切到编辑器模式。
    fn open_file(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        // 同文档重复打开（切标签 / 双击第二击）不弹 toast，避免噪声；原型仅在真换文档时提示。
        let changed = self.current_file_path != path;
        self.current_code_text = file_util::read_text_file(path);
        self.current_code_lang = CodeLang::from_path(path).key().to_string();
        self.current_file_path = path.to_string();
        if !self.open_files.iter().any(|f| f.path == path) {
            self.open_files.push(OpenFileItem::new(&project::file_name_of(path), path));
        }
        self.push_output(&format!("已打开：{}", project::file_name_of(path)));
        self.status_label = format!("已打开 {}", path);
        if changed {
            global_api::notification("编辑器", &format!("已打开 {}", project::file_name_of(path)), MessageType::Info, 1800);
        }
        self.switch_mode(1, "编辑器", "项目");
        // 设计器联动：`.ui` 文档据文本重建大纲 / 属性；非 `.ui` 清空。
        self.selected_path = String::new();
        if self.is_ui_doc() {
            self.refresh_outline();
        } else {
            self.design_tree = Vec::new();
            self.design_props = Vec::new();
            self.prop_desc = "（当前文档非 `.ui`，无大纲 / 属性）".to_string();
        }
        // D2：据 Include 引用图为当前文档刷新「引用关系」行（非 `.ui` 自动清空）。
        self.refresh_include_refs();
        // 同步顶部标签条：据 open_files 重建动态页并高亮当前文档（框架会保证整树重建后不丢）。
        self.sync_editor_tabs();
    }

    /// 把 `open_files` 同步为编辑器容器 Tab（`editor_tabs`）的动态页，并高亮当前文档。
    /// 经 `set_pages_from_data` 命令式注入 → 框架置 `is_data_driven` 位，使整树重建（resize /
    /// 切 `.ui` 文件引发的宽度重排）后标签页与选中索引自动回注、不丢失。
    /// M15·C2：`type_key="code"` 引用 main.ui 里的命名模板 `TabTemplate { name: "code" Code… }`，
    /// 每页自带一个编辑区 Code 实例（空 `vars` 保留 `{{…}}` 占位，文本/语言经绑定穿透回写当前页）。
    fn sync_editor_tabs(&mut self) {
        let pages: Vec<TabDynamicPage> = self
            .open_files
            .iter()
            .map(|f| TabDynamicPage {
                title: f.name.clone(),
                type_key: "code".to_string(),
                vars: Default::default(),
            })
            .collect();
        let sel = self
            .open_files
            .iter()
            .position(|f| f.path == self.current_file_path)
            .unwrap_or(0);
        let splits = self.split_opens.clone();
        let cur_title = if self.current_file_path.is_empty() {
            None
        } else {
            Some(project::file_name_of(&self.current_file_path))
        };
        global_api::with_tab_by_id("editor_tabs", move |tab| {
            tab.set_pages_from_data(pages.clone());
            // M15·C2 分屏重放：全量重注后按存档 (路径, 缘) 的标题反查主栏索引并入副栏，
            // 使切标签 / 双击树 / 整树重建都不丢分屏形态（门禁：page_index_of_title_supports_split_replay）。
            for so in &splits {
                let title = project::file_name_of(&so.path);
                if let Some(i) = tab.page_index_of_title(&title) {
                    tab.move_tab_to_split(i, so.zone);
                }
            }
            // 选中当前文档：分屏移出会使全量序 sel 错位，改按标题在重放后的主栏反查；
            // 当前文档自身在副栏（刚分屏打开）时回退到钳制后的 sel。
            let n = tab.get_page_count();
            tab.selected_index = match cur_title.as_deref().and_then(|t| tab.page_index_of_title(t)) {
                Some(i) => i,
                None => if n == 0 { 0 } else { sel.min(n - 1) },
            };
        });
    }

    /// M15·C2 主栏可见标签对应的模型索引序列（`open_files` 去掉存档在副栏的文档，保序）。
    /// 分屏态下标签条只显主栏页，`@change`/`@close`/右键索引均为主栏条带索引，须先经此折算再动模型；
    /// 未分屏时即恒等映射（零回归）。
    fn main_strip_model_indices(&self) -> Vec<usize> {
        self.open_files
            .iter()
            .enumerate()
            .filter(|(_, f)| !self.split_opens.iter().any(|s| s.path == f.path))
            .map(|(i, _)| i)
            .collect()
    }

    /// 关闭指定索引的标签（同步 `open_files` + 标签条）；若关的是当前文档则切到相邻或清空。
    /// `@close` 与右键菜单「关闭当前」共用：Tab 内置已删被关页，此处据模型 `set_pages_from_data` 重灌以严格一致。
    /// M15·C2：入参为**主栏条带索引**（分屏态下副栏页不在条带），经 `main_strip_model_indices` 折算回模型。
    fn close_tab_at(&mut self, strip_index: usize) {
        let Some(model_index) = self.main_strip_model_indices().get(strip_index).copied() else {
            return;
        };
        if model_index >= self.open_files.len() {
            return;
        }
        let closed_path = self.open_files[model_index].path.clone();
        self.open_files.remove(model_index);
        // 分屏存档同步剪除：否则下次重放按标题会误重排同名页（文档已关，副栏页随全量重注自然消失）。
        self.split_opens.retain(|s| s.path != closed_path);
        self.sync_editor_tabs();
        if self.current_file_path == closed_path {
            if self.open_files.is_empty() {
                self.current_file_path = String::new();
                self.current_code_text = String::new();
                self.current_code_lang = "plain".to_string();
                self.status_label = "已关闭全部标签".to_string();
            } else {
                let ni = model_index.min(self.open_files.len() - 1);
                let path = self.open_files[ni].path.clone();
                self.open_file(&path);
            }
        } else {
            self.status_label = format!("已关闭 {}", project::file_name_of(&closed_path));
        }
    }

    /// M15·B1：把指定文档从编辑器标签条**拆出**为一个独立顶层窗口。
    /// 先从模型 `open_files`/`split_opens` 移除该文档并同步标签条（主/副栏一并剪除）；
    /// 再把其绝对路径经 [`nav_context`]（键 [`DETACHED_DOC_KEY`]）写入后 `navigate_to_view("ui/detached_editor")`——
    /// 该视图根为 `Window`，桌面多窗支持下框架走 `CreateWindowForView` 新建一个真实系统顶层窗承载
    ///（与 F5 独立窗口预览同源机制）。当前窗（`ui/main` 亦 `Window` 根）不受影响。
    ///
    /// 拆出后独立窗自成一份文档态（`DetachedEditorView` 自读文件），与工作台共享 `current_code_text`
    /// 解耦；回写落盘由独立窗自身 `@input` 承担（本期不做跨窗双向同步）。
    fn detach_to_window(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        // 从模型移除（主栏/副栏一并），同步标签条。
        self.open_files.retain(|f| f.path != path);
        self.split_opens.retain(|s| s.path != path);
        self.sync_editor_tabs();
        // 若正显示被拆文档：切到相邻（末位）或清空编辑区。
        if self.current_file_path == path {
            if let Some(next) = self.open_files.last() {
                let p = next.path.clone();
                self.open_file(&p);
            } else {
                self.current_file_path = String::new();
                self.current_code_text = String::new();
                self.current_code_lang = "plain".to_string();
            }
        }
        // 携路径开独立窗（`Window` 根 → 新系统窗）。
        nav_context::set(DETACHED_DOC_KEY, path);
        global_api::get_instance().navigate_to_view("ui/detached_editor");
        self.status_label = format!("已拆出为独立窗口：{}", project::file_name_of(path));
    }

    /// 扫描工程目录并刷新侧栏项目树（`project_root_input` 为空则用当前工作目录）。
    fn do_open_project(&mut self) {
        let root = if self.project_root_input.trim().is_empty() {
            std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| ".".to_string())
        } else {
            self.project_root_input.trim().to_string()
        };
        let nodes = project::scan_dir(std::path::Path::new(&root), 0);
        let n = nodes.len();
        self.project_tree = nodes;
        self.side_hint = format!(
            "工程根：{}\n共 {} 个顶层条目；点文件打开、点目录展开/折叠。",
            root, n
        );
        self.status_label = format!("已打开工程：{}", root);
        self.push_output(&format!("扫描工程目录 {} → {} 个顶层条目", root, n));
        // 记录当前工程根：供从 ②设计/③向导/④调试 原地导航回本工作台时恢复项目树。
        project::set_current_project_root(&root);
        self.switch_mode(1, "编辑器", "项目");
    }

    /// 重建大纲派生态：从当前文档文本即时构建 CST 画布 → 展平「大纲」+ 刷新选中属性描述。
    /// 单一权威源 = `current_code_text`。
    fn refresh_outline(&mut self) {
        let canvas = DesignCanvas::open(&self.current_code_text);
        self.design_tree = canvas.flatten();
        let invalid = self.selected_path.is_empty() || !canvas.node_exists(&self.selected_path);
        if invalid {
            self.selected_path = String::new();
            self.prop_desc = "（未选中节点）\n打开 `.ui` 文件后，点「大纲」选中组件即可编辑其属性。".to_string();
            self.design_props = Vec::new();
        } else {
            let path = self.selected_path.clone();
            let tag = canvas.tag_at(&path);
            // M22·C2：A 通道 `Component {}` 定义块走**只读**分支（列形参名表与默认值、不回写），
            // 其余节点（含自定义组件使用处）走 catalog 双来源分支。
            let is_def_block = tag == "Component" && canvas.attr_value(&path, "name").is_some();
            self.design_props = if is_def_block {
                let names = canvas.attr_names(&path);
                let rows = build_readonly_rows(&names, |k| canvas.attr_value(&path, k));
                let comp_name = canvas.attr_value(&path, "name").unwrap_or_default();
                self.prop_desc = format!(
                    "🔒 只读 · A 通道组件定义块 {}\n{}\n形参声明即默认值；改默认请回文本编辑器。\n\
                     使用处已进工具箱（搜“{}”）。",
                    comp_name,
                    canvas.describe(&path),
                    comp_name.trim_matches('"')
                );
                rows
            } else {
                self.prop_desc = canvas.describe(&path);
                // B3/C2：按 catalog 元数据（tag 专有或自定义形参 + 框架通用）自动派生属性表单行。
                build_prop_rows(&tag, |k| canvas.attr_value(&path, k))
            };
        }
    }

    /// D2：据当前工程根构建 Include 引用图，为当前 `.ui` 文档填充「引用关系」行与摘要文本。
    /// 入边（正被谁引用）在前、出边（我引用了谁）在后；每行 `id` = 相关片段绝对路径，点击复用
    /// [`click_tree_item`] 跳转打开。非 `.ui` 文档 / 引用图无相关边时清空。
    fn refresh_include_refs(&mut self) {
        self.include_refs = Vec::new();
        self.include_ref_text = String::new();
        let path = &self.current_file_path;
        if path.is_empty() || !path.to_lowercase().ends_with(".ui") {
            return;
        }
        let graph = project::include_graph_for(self.project_root_input.trim());
        let norm = project::norm_path_sep(path);
        let incoming = graph.incoming(&norm);
        let outgoing = graph.outgoing(&norm);
        let mut rows = Vec::new();
        for inc in &incoming {
            rows.push(ProjectNode {
                id: project::to_native_path(inc),
                name: format!("↖ 被引用 ← {}", project::file_name_of(inc)),
                icon: "assets/image/document.png".to_string(),
                children: Vec::new(),
            });
        }
        for out in &outgoing {
            rows.push(ProjectNode {
                id: project::to_native_path(out),
                name: format!("↘ 引用 → {}", project::file_name_of(out)),
                icon: "assets/image/document.png".to_string(),
                children: Vec::new(),
            });
        }
        self.include_ref_text = if rows.is_empty() {
            "该片段无 Include 引用关系".to_string()
        } else {
            format!(
                "正被 {} 处引用；引用 {} 个片段（点行跳转打开）",
                incoming.len(),
                outgoing.len()
            )
        };
        self.include_refs = rows;
    }

    // ===== M21·E2 文档级撤销/重做（供菜单与 Ctrl+Z/Y 共用）=====

    /// 记录一次整文档编程式编辑（单替/全替）为新撤销组：压入编辑前态并清空 redo。
    fn begin_doc_edit(&mut self) {
        self.undo_stack.push(self.current_code_text.clone());
        if self.undo_stack.len() > UNDO_LIMIT {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.undo_last_ms = 0;
    }

    /// 应用一份整文档快照：写字段 + `.ui` 联动重建大纲（撤销/重做共用）。
    fn apply_doc_snapshot(&mut self, text: String) {
        self.current_code_text = text;
        if self.is_ui_doc() {
            self.refresh_outline();
        }
    }

    /// 撤销一步。
    fn do_undo(&mut self) {
        match doc_undo(&mut self.undo_stack, &mut self.redo_stack, &self.current_code_text) {
            Some(prev) => {
                self.undo_last_ms = 0;
                self.apply_doc_snapshot(prev);
                self.status_label = "已撤销编辑器修改".to_string();
            }
            None => {
                self.status_label = "没有可撤销的编辑".to_string();
            }
        }
    }

    /// 重做一步。
    fn do_redo(&mut self) {
        match doc_redo(&mut self.undo_stack, &mut self.redo_stack, &self.current_code_text) {
            Some(next) => {
                self.undo_last_ms = 0;
                self.apply_doc_snapshot(next);
                self.status_label = "已重做编辑器修改".to_string();
            }
            None => {
                self.status_label = "没有可重做的编辑".to_string();
            }
        }
    }

    // ===== M21·E1 查找/替换（供按钮回调与 Ctrl+F/Esc 共用）=====

    /// 据当前 `find_text` 重算命中总数并刷新回显文本。
    fn refresh_find_counts(&mut self) {
        self.find_total = count_matches(&self.current_code_text, &self.find_text);
        self.find_hit_text = if self.find_text.is_empty() {
            "输入关键字".to_string()
        } else if self.find_total == 0 {
            "0 处匹配".to_string()
        } else {
            format!("{} 处匹配", self.find_total)
        };
    }

    /// 唤起/收起查找浮条：打开时按当前关键字刷新计数并复位定位。
    fn set_find_visible(&mut self, vis: bool) {
        self.find_visible = vis;
        if vis {
            self.find_pos = usize::MAX;
            self.refresh_find_counts();
            self.status_label = "查找/替换：Ctrl+F 打开，Esc 关闭".to_string();
        } else {
            self.status_label = "已关闭查找/替换".to_string();
        }
    }

    /// 把编辑器 Code 的光标/选区移到当前命中 `[find_pos, find_pos+query_len)` 并滚动可见（补齐视觉跳转）。
    /// 走 `with_widget_by_id::<Code>("editor_code")` 命令式定位，只改视图不改模型文本，
    /// 不破 `@input→current_code_text` 唯一回写链路；Code 尚未渲染/未命中时安全空转。
    /// 选区高亮与当前行高亮不依赖焦点，故查找框持焦时编辑器里仍可见命中的蓝底选中框。
    fn reveal_current_match(&self) {
        if self.find_pos == usize::MAX || self.find_text.is_empty() {
            return;
        }
        let start = self.find_pos;
        // 命中字节长取关键字字节长（大小写不敏感匹配下与原文命中字节等长，见匹配纯函数假设）。
        let end = (start + self.find_text.len()).min(self.current_code_text.len());
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.reveal_range(start, end);
        });
    }

    /// 跳到下一命中（末尾回绕）：更新 find_pos / 回显。返回是否命中。
    fn goto_next_match(&mut self) -> bool {
        if self.find_text.is_empty() {
            self.refresh_find_counts();
            return false;
        }
        let q = self.find_text.to_lowercase();
        let from = if self.find_pos == usize::MAX {
            0
        } else {
            (self.find_pos + q.len()).min(self.current_code_text.len())
        };
        let found = find_next_from(&self.current_code_text, &self.find_text, from)
            .or_else(|| find_next_from(&self.current_code_text, &self.find_text, 0));
        match found {
            Some(s) => {
                self.find_pos = s;
                let ord = match_ordinal(&self.current_code_text, &self.find_text, s);
                self.find_hit_text = format!("第 {}/{} 处", ord, self.find_total);
                self.reveal_current_match();
                true
            }
            None => {
                self.find_pos = usize::MAX;
                self.find_hit_text = "0 处匹配".to_string();
                false
            }
        }
    }

    /// 跳到上一命中（首部回绕到最后一处）。
    fn goto_prev_match(&mut self) -> bool {
        if self.find_text.is_empty() {
            self.refresh_find_counts();
            return false;
        }
        let before = if self.find_pos == usize::MAX { usize::MAX } else { self.find_pos };
        let mut found = find_last_before(&self.current_code_text, &self.find_text, before);
        if found.is_none() {
            found = find_last_before(&self.current_code_text, &self.find_text, usize::MAX);
        }
        match found {
            Some(s) => {
                self.find_pos = s;
                let ord = match_ordinal(&self.current_code_text, &self.find_text, s);
                self.find_hit_text = format!("第 {}/{} 处", ord, self.find_total);
                self.reveal_current_match();
                true
            }
            None => {
                self.find_pos = usize::MAX;
                self.find_hit_text = "0 处匹配".to_string();
                false
            }
        }
    }

    /// 替换当前命中一处（未定位则先定位），随后前进到下一命中。走 `begin_doc_edit` 可撤销。
    fn replace_current_match(&mut self) {
        if self.find_text.is_empty() {
            return;
        }
        if self.find_pos == usize::MAX && !self.goto_next_match() {
            return;
        }
        if self.find_pos == usize::MAX {
            return;
        }
        let pos = self.find_pos;
        self.begin_doc_edit();
        self.current_code_text =
            replace_one_at(&self.current_code_text, pos, &self.find_text, &self.replace_text);
        if self.is_ui_doc() {
            self.refresh_outline();
        }
        self.refresh_find_counts();
        self.goto_next_match();
        self.status_label = "已替换 1 处".to_string();
    }

    /// 全部替换。走 `begin_doc_edit` 可一次撤销整批。
    fn replace_all_matches(&mut self) {
        if self.find_text.is_empty() {
            return;
        }
        let (new_text, n) =
            replace_all(&self.current_code_text, &self.find_text, &self.replace_text);
        if n == 0 {
            self.status_label = "无可替换项".to_string();
            self.refresh_find_counts();
            return;
        }
        self.begin_doc_edit();
        self.current_code_text = new_text;
        if self.is_ui_doc() {
            self.refresh_outline();
        }
        self.find_pos = usize::MAX;
        self.refresh_find_counts();
        self.status_label = format!("已替换 {} 处", n);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WorkbenchView {
    /// 视图创建：拉起设备轮询线程（幂等）+ 初始文案。
    async fn on_create(&mut self) {
        debug!("[Workbench] view created");
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        device::ensure_polling();
        self.adb_status = device::adb_status_text();
        self.log_tag = "HuiyuGui".to_string();
        self.pkg = DEFAULT_PKG.to_string();
        self.crate_pkg = DEFAULT_CRATE.to_string();
        self.orientation = String::new();
        self.pipeline_status = "流水线空闲".to_string();
        // F4 设备截屏：初始空图 + 提示 + 轮询关。
        self.screenshot_path = String::new();
        self.shot_hint = "（未截屏：选中在线设备后点「截屏」）".to_string();
        self.shot_poll_text = "轮询:关".to_string();
        self.shot_polling = false;
        self.shot_last_secs = 0;
        self.log_text = "（未开始采集：选中设备后点「开始采集」）".to_string();
        self.pause_text = "暂停".to_string();
        self.status_label = "欢迎使用设备工作台：设备每 2s 自动刷新；无线调试先在手机开发者选项开启「无线调试」".to_string();
        self.refresh_devices_text();
        // IDE 外壳初始态（Phase 1）：默认停在「欢迎」模式。
        self.status_mode = "欢迎".to_string();
        self.side_title = "工程".to_string();
        self.side_hint = "尚未打开工程。\n「文件 › 打开工程」选择一个 Rust 工作区目录后，此处显示项目树。".to_string();
        self.editor_hint = "代码编辑器即将上线（Phase 2 新增 Code 组件：语法高亮 + 行号 + 等宽，支持 .rs/.ui/.toml）。\n当前为占位页。".to_string();
        // 输出面板四页签（对齐原型 outTabs）：默认停在「问题」页（与原型一致），
        // 「编译输出」为真实累加区，其余三页为模拟数据；流水线启动时自动切到编译输出。
        self.out_tab = 0;
        self.out_build = OUT_IDLE.to_string();
        self.out_issues = OUT_ISSUES_SEED.to_string();
        self.out_app = OUT_APP_SEED.to_string();
        self.out_console = OUT_CONSOLE_SEED.to_string();
        self.last_click_path = String::new();
        self.last_click_ms = 0;
        self.context_tab_index = usize::MAX;
        self.sync_output();
        // 编辑器初始文档：内置 Rust 样例（未打开真实工程时的演示/占位，Phase 3 打开文件后被替换）。
        self.current_code_text = CODE_SAMPLE_RUST.to_string();
        self.current_code_lang = "rust".to_string();
        self.current_file_path = String::new();
        // D2 Include 引用图：未打开 `.ui` 文档时空提示。
        self.include_refs = Vec::new();
        self.include_ref_text = "打开 `.ui` 片段后，此处列出其 Include 引用关系（谁引用它 / 它引用谁）。".to_string();
        self.editor_hint = "在左侧「项目」面板打开一个工程目录，点击文件即可在此编辑。".to_string();
        // 设计器（Phase 4）：组件箱播种 + 属性面板初始提示（画布在首次进入设计器模式时播种）。
        // M22·C2：工具箱不再只读内置静态表——并入 catalog 第二来源（应用侧自定义组件）。
        self.palette = design::palette_items();
        // 欢迎页（Phase 5）：最近项目播种为工作区内真实 crate 目录（相对运行 cwd），点击即扫描打开。
        self.recent_projects = vec![
            OpenFileItem::new("huiyu-gui-designer（界面设计器）", "huiyu-gui-designer"),
            OpenFileItem::new("huiyu-gui-example（组件示例集）", "huiyu-gui-example"),
            OpenFileItem::new("huiyu-gui-core（GUI 框架核心）", "huiyu-gui-core"),
        ];
        // 首页 → 工作台：若经首页「打开/新建/最近项目」原地导航而来，消费待打开工程根，
        // 扫描项目树并切到编辑器模式（左侧即呈现项目树）。无待打开工程时停在默认页。
        if let Some(root) = project::take_pending_project_root() {
            self.project_root_input = root;
            self.do_open_project();
        } else if let Some(root) = project::get_current_project_root() {
            // 从 ②设计/③向导/④调试 原地导航回工作台：视图重建，据当前工程根重新扫描恢复项目树。
            self.project_root_input = root;
            self.do_open_project();
        }
    }

    /// 帧 tick：取回设备表脏标记 / log 新行 / 后台任务结果。
    ///
    /// `#[callback]` 不可省：`FrameAnimation { @triggered: "on_frame_tick" }` 是按名字查宏生成的
    /// 分发表调用的，未标注时运行期每帧只打 `Unhandled callback`（设备轮询/流水线/截屏全挂）。
    #[callback]
    async fn on_frame_tick(&mut self) {
        if device::take_devices_dirty() {
            self.refresh_devices_text();
        }
        if let Some(text) = logcat::snapshot(parse_level(&self.level), &self.keyword) {
            self.log_text = text;
        }
        if let Some(msg) = task::take_result() {
            self.status_label = msg;
        }
        // F3 流水线：新日志行追加到「编译输出」面板；运行态跃变或在跑时刷新阶段状态文本。
        if let Some(tail) = pipeline::snapshot_tail() {
            self.append_output_block(&tail);
        }
        let pl_running = pipeline::is_running();
        // 收尾跃变需在节流位被覆写前捕获（下方会把 `pipeline_running` 同步为当前值）。
        let just_finished = self.pipeline_running && !pl_running;
        if pl_running != self.pipeline_running || pl_running {
            self.pipeline_running = pl_running;
            let text = format!("{}：{}", pipeline::stage().label(), pipeline::message());
            if text != self.pipeline_status {
                self.pipeline_status = text;
            }
        }
        // 流水线收尾跃变（在跑→停）：按结束阶段弹 toast（对齐原型「构建成功：0 错误 · 2 警告」）。
        if just_finished {
            let msg = pipeline::message();
            let (title, kind) = match pipeline::stage() {
                pipeline::Stage::Done => ("构建成功", MessageType::Success),
                pipeline::Stage::Cancelled => ("构建已取消", MessageType::Warning),
                pipeline::Stage::Failed => ("构建失败", MessageType::Error),
                _ => ("流水线结束", MessageType::Info),
            };
            global_api::notification(title, &msg, kind, 3200);
        }
        // F4 截屏：取回后台新写的临时 PNG 路径→写绑定字段刷新 Image；轮询开启时按 ≥1s 节流自动采。
        if let Some(path) = screenshot::take_pending() {
            self.screenshot_path = path;
            self.shot_hint = "已刷新截屏".to_string();
        }
        if self.shot_polling {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            if now > self.shot_last_secs {
                self.capture_shot();
            }
        }
        // 采集状态文案：仅当运行态/序列号/tag 变化时才重算并写字段（Phase 6 空闲早退，
        // 避免每帧 format! 与无条件写字段触发绑定重放/重绘）。
        let running = logcat::is_running();
        let serial = logcat::current_serial();
        if running != self.log_status_running
            || serial != self.log_status_serial
            || self.log_tag != self.log_status_tag
        {
            self.log_status_running = running;
            self.log_status_serial = serial.clone();
            self.log_status_tag = self.log_tag.clone();
            self.log_status = if running {
                format!("采集中 · {serial} · tag={}", if self.log_tag.is_empty() { "全量" } else { &self.log_tag })
            } else {
                "未采集".to_string()
            };
        }
    }

    /// 「立即刷新」：清 adb 探测缓存重走定位链 + 后台立刻轮一次。
    #[callback]
    async fn refresh_devices(&mut self) {
        debug!("[Workbench] refresh_devices");
        self.adb_status = device::adb_status_text();
        task::spawn(|| {
            device::poll_once();
            let n = device::DEVICES.lock().map(|g| g.len()).unwrap_or(0);
            format!("设备刷新完成：共 {n} 台")
        });
    }

    /// adb 路径手填（@confirm 存值，「应用」按钮生效）。
    #[callback]
    async fn cb_adb_path(&mut self, event: &Event) {
        self.adb_override_input = event.text();
    }

    /// 「应用路径」：手填生效（空串=恢复自动探测）并重刷界面。
    #[callback]
    async fn apply_adb_path(&mut self) {
        debug!("[Workbench] apply_adb_path: {:?}", self.adb_override_input);
        device::set_adb_path_override(&self.adb_override_input.clone());
        self.adb_status = device::adb_status_text();
        task::spawn(|| {
            device::poll_once();
            "adb 路径已应用，设备表重探完成".to_string()
        });
    }

    #[callback]
    async fn cb_pair_addr(&mut self, event: &Event) {
        self.pair_addr = event.text();
    }
    #[callback]
    async fn cb_pair_code(&mut self, event: &Event) {
        self.pair_code = event.text();
    }

    /// 「配对」：adb pair（后台）。弹窗端口每次打开会变——失败提示里带这句。
    #[callback]
    async fn do_pair(&mut self) {
        let (addr, code) = (self.pair_addr.clone(), self.pair_code.clone());
        if addr.trim().is_empty() || code.trim().is_empty() {
            self.status_label = "配对需完整：IP:端口 + 配对码（都来自手机「无线调试」弹窗，端口每次打开会变）".to_string();
            return;
        }
        debug!("[Workbench] do_pair {addr} {code}");
        self.status_label = format!("正在配对 {addr} …");
        task::spawn(move || match device::adb_path() {
            None => "配对失败：未找到 adb".to_string(),
            Some(adb) => {
                let out = device::adb::pair(&adb, &addr, &code).unwrap_or_else(|e| e);
                if out.contains("Successfully paired") {
                    format!("配对成功：{addr}（接着用主页面连接端口点「连接」）")
                } else {
                    format!("配对失败（排查：弹窗端口是否当次打开的新值 / 与手机同网段 / 关 AP 隔离）。原文：{}", out.trim())
                }
            }
        });
    }

    #[callback]
    async fn cb_conn_addr(&mut self, event: &Event) {
        self.conn_addr = event.text();
    }

    /// 「连接」：adb connect（后台）。留空则尝试 mDNS 自动发现的句柄名。
    #[callback]
    async fn do_connect(&mut self) {
        let addr = self.conn_addr.clone();
        debug!("[Workbench] do_connect {addr}");
        self.status_label = if addr.trim().is_empty() {
            "正在经 mDNS 自动发现连接（adb connect 无需参数由 daemon 处理，v1 请填 IP:端口）".to_string()
        } else {
            format!("正在连接 {addr} …")
        };
        task::spawn(move || match device::adb_path() {
            None => "连接失败：未找到 adb".to_string(),
            Some(adb) => {
                let out = device::adb::connect(&adb, &addr).unwrap_or_else(|e| e);
                if out.contains("connected") {
                    format!("连接成功：{addr}（已进设备列表）")
                } else {
                    format!("连接失败：{out}（排查：用主页面「手机 IP + 连接端口」，不是配对弹窗的端口）")
                }
            }
        });
    }

    #[callback]
    async fn prev_device(&mut self) {
        device::step_selected(-1);
        self.refresh_devices_text();
    }

    #[callback]
    async fn next_device(&mut self) {
        device::step_selected(1);
        self.refresh_devices_text();
    }

    /// 设备行点击（Phase 6）：按行索引直接选中该设备（取代仅游标 prev/next）。
    #[callback]
    async fn select_device(&mut self, index: usize, _item_value: value::ItemValue<DeviceItem>) {
        device::set_selected(index);
        self.refresh_devices_text();
        self.status_label = format!("已选中第 {} 台设备", index + 1);
    }

    #[callback]
    async fn cb_log_tag(&mut self, event: &Event) {
        self.log_tag = event.text();
    }
    #[callback]
    async fn cb_keyword(&mut self, event: &Event) {
        self.keyword = event.text();
        // 暂停中改过滤也要即时反映（snapshot 在暂停期不产新）。
        self.refresh_log_text();
    }
    #[callback]
    async fn cb_level(&mut self, event: &Event) {
        self.level = event.text();
        self.refresh_log_text();
    }

    /// 「开始采集」：对选中设备起 logcat 流（换设备直接再点一次即迁移）。
    #[callback]
    async fn start_log(&mut self) {
        let Some(dev) = device::selected_device() else {
            self.status_label = "先选中一台在线设备（用「上一台/下一台」移动选中）".to_string();
            return;
        };
        debug!("[Workbench] start_log -> {}", dev.serial);
        if let (Some(adb), Some(serial)) = (device::adb_path(), Some(dev.serial.clone())) {
            logcat::start(adb, serial, self.log_tag.clone());
            self.status_label = format!("开始采集 {} 的 logcat（tag={:?}）", dev.display_name(), self.log_tag.clone());
        } else {
            self.status_label = "未找到 adb，无法采集".to_string();
        }
    }

    /// 「停止采集」：终止流并保留缓冲。
    #[callback]
    async fn stop_log(&mut self) {
        logcat::stop();
        self.status_label = "已停止采集（缓冲保留，可「保存」导出）".to_string();
    }

    /// 「暂停/恢复」按钮：UI 跟随冻结切换（采集继续）。
    #[callback]
    async fn toggle_pause(&mut self) {
        let now_paused = !logcat::is_paused();
        logcat::set_paused(now_paused);
        self.pause_text = if now_paused { "恢复跟随".to_string() } else { "暂停".to_string() };
        self.status_label = if now_paused {
            "已暂停滚动：日志继续入缓冲，恢复时一次追平".to_string()
        } else {
            "已恢复实时跟随".to_string()
        };
    }

    /// 「清空」：缓冲与计数清零。
    #[callback]
    async fn clear_log(&mut self) {
        logcat::clear_buf();
        self.log_text = "（已清空）".to_string();
    }

    /// 「保存」：当前缓冲全文落盘 target/designer_logcat_<秒>.txt。
    #[callback]
    async fn save_log(&mut self) {
        debug!("[Workbench] save_log");
        task::spawn(|| {
            let name = format!(
                "target/designer_logcat_{}.txt",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            match logcat::dump_to_file(&name) {
                Ok(n) => format!("已保存 {n} 行到 {name}"),
                Err(e) => e,
            }
        });
    }

    #[callback]
    async fn cb_pkg(&mut self, event: &Event) {
        self.pkg = event.text();
    }

    /// 「卸载应用」：对选中设备卸载包名（先停再卸，避免常驻进程拦卸载）。
    #[callback]
    async fn uninstall_app(&mut self) {
        let Some(dev) = device::selected_device() else {
            self.status_label = "先选中一台在线设备".to_string();
            return;
        };
        let pkg = self.pkg.clone();
        debug!("[Workbench] uninstall {pkg} from {}", dev.serial);
        self.status_label = format!("正在卸载 {pkg} …");
        task::spawn(move || match device::adb_path() {
            None => "卸载失败：未找到 adb".to_string(),
            Some(adb) => {
                let _ = device::adb::force_stop(&adb, &dev.serial, &pkg);
                let out = device::adb::uninstall(&adb, &dev.serial, &pkg).unwrap_or_else(|e| e);
                if out.contains("Success") {
                    format!("已卸载 {pkg}（{}/{}）", dev.display_name(), dev.kind().label())
                } else {
                    format!("卸载失败：{}", out.trim())
                }
            }
        });
    }

    // ===== IDE 外壳（Phase 1）：模式切换与菜单/工具栏回调 =====

    /// 返回首页（欢迎页）：原地导航回 `ui/welcome`，复用当前窗口不另开新窗。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 活动栏/菜单「欢迎」：切中心 Tab 到第 0 页。
    #[callback]
    async fn mode_welcome(&mut self) {
        self.switch_mode(0, "欢迎", "工程");
    }
    /// 活动栏/菜单「编辑器」：切到第 1 页。
    #[callback]
    async fn mode_editor(&mut self) {
        self.switch_mode(1, "编辑器", "项目");
    }
    /// 活动栏/菜单「设计器」：原地切到设计模式独立视图 `ui/designer`。
    #[callback]
    async fn mode_designer(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/designer");
    }
    /// 活动栏/菜单「设备」：切到第 3 页。
    #[callback]
    async fn mode_device(&mut self) {
        self.switch_mode(3, "设备", "设备");
    }
    /// 活动栏/菜单「新建项目」：原地切到新建项目向导独立视图 `ui/wizard`。
    #[callback]
    async fn mode_wizard(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    /// 活动栏/菜单「调试」：原地切到调试模式独立视图 `ui/debug`。
    #[callback]
    async fn mode_debug(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/debug");
    }

    // ===== IDE 外壳（Phase 5）：欢迎页 —— 最近项目 / 快速入口 =====

    /// 最近项目点击：按 index 取目录路径，设为工程根并扫描打开（切到编辑器模式）。
    #[callback]
    async fn open_recent(&mut self, index: usize, _item_value: value::ItemValue<OpenFileItem>) {
        let path = match self.recent_projects.get(index) {
            Some(p) => p.path.clone(),
            None => return,
        };
        self.project_root_input = path.clone();
        self.push_output(&format!("欢迎页：打开最近项目 {}", path));
        self.do_open_project();
    }

    /// 「组件速览」：在编辑器打开组件示例 `.ui`（语法高亮浏览 Huiyu DSL）。
    #[callback]
    async fn welcome_help_components(&mut self) {
        self.open_file("huiyu-gui-example/assets/ui/ac/all_components.ui");
        self.push_output("欢迎页：打开组件速览 all_components.ui");
    }

    /// 「打开示例工程目录」：扫描 huiyu-gui-example 目录到项目树。
    #[callback]
    async fn welcome_open_example(&mut self) {
        self.project_root_input = "huiyu-gui-example".to_string();
        self.push_output("欢迎页：打开示例工程 huiyu-gui-example");
        self.do_open_project();
    }

    #[callback]
    async fn on_menu_new(&mut self) {
        // 新建工程已落地为独立向导视图（五步状态机），菜单入口直接切过去。
        self.status_label = "新建工程：已进入项目向导".to_string();
        self.push_output("菜单：新建工程 → 项目向导");
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    #[callback]
    async fn on_menu_open(&mut self) {
        // 「打开工程」：弹出原生目录选择器；选中目录作为工程根扫描打开，取消则不动。
        // （侧栏路径框仍可手动覆写路径后点「打开工程」直接扫描当前/指定目录。）
        match global_api::pick_folder("选择要打开的工程目录").await {
            Some(root) => {
                self.project_root_input = root;
                self.do_open_project();
                let msg = self.status_label.clone();
                global_api::notification("工程", &msg, MessageType::Success, 2400);
            }
            None => {
                self.status_label = "已取消打开工程".to_string();
            }
        }
    }
    #[callback]
    async fn on_menu_save(&mut self) {
        if self.current_file_path.is_empty() {
            self.status_label = "没有可保存的文档（请先打开一个文件）".to_string();
            return;
        }
        let path = self.current_file_path.clone();
        let text = self.current_code_text.clone();
        match std::fs::write(&path, text) {
            Ok(_) => {
                self.status_label = format!("已保存 {}", path);
                self.push_output(&format!("已保存到 {}", path));
                global_api::notification("保存", &format!("已保存 {}", project::file_name_of(&path)), MessageType::Success, 2000);
            }
            Err(e) => {
                self.status_label = format!("保存失败：{}", e);
                self.push_output(&format!("保存失败：{}", e));
                global_api::notification("保存", &format!("保存失败：{}", e), MessageType::Error, 3000);
            }
        }
    }
    #[callback]
    async fn on_menu_undo(&mut self) {
        self.do_undo();
    }
    #[callback]
    async fn on_menu_redo(&mut self) {
        self.do_redo();
    }
    #[callback]
    async fn on_menu_options(&mut self) {
        self.status_label = "选项设置（占位）".to_string();
    }
    #[callback]
    async fn on_menu_about(&mut self) {
        self.status_label = "Huiyu Studio · 基于 Huiyu GUI 的跨平台界面设计器".to_string();
    }
    #[callback]
    async fn on_build(&mut self) {
        self.start_pipeline(pipeline::Mode::Full);
    }
    #[callback]
    async fn on_run(&mut self) {
        self.start_pipeline(pipeline::Mode::Deploy);
    }
    #[callback]
    async fn on_stop(&mut self) {
        if pipeline::is_running() {
            pipeline::cancel();
            self.status_label = "已请求停止流水线（下个输出/步边界收尾）…".to_string();
            self.push_output("已请求停止流水线");
            global_api::notification("构建", "已请求停止流水线（下个边界收尾）", MessageType::Warning, 2400);
        } else {
            self.status_label = "当前无运行中的流水线".to_string();
            global_api::notification("构建", "当前无运行中的流水线", MessageType::Warning, 2000);
        }
    }

    /// F3 crate 名 Input `@confirm` 存值（打包目标 crate）。
    #[callback]
    async fn cb_crate_pkg(&mut self, event: &Event) {
        self.crate_pkg = event.text();
    }

    /// F3 屏幕方向 Input `@confirm` 存值（`--orientation`）。
    #[callback]
    async fn cb_orientation(&mut self, event: &Event) {
        self.orientation = event.text();
    }

    /// F4「截屏」：立即抓取选中设备一帧（exec-out screencap → 唯一命名临时 PNG → Image 缩显）。
    #[callback]
    async fn on_shot_refresh(&mut self) {
        self.capture_shot();
    }

    /// F4「轮询」开关：开 = 每秒自动截一帧（近实时预览）；关 = 仅手动刷新。
    #[callback]
    async fn on_toggle_shot_poll(&mut self) {
        self.shot_polling = !self.shot_polling;
        self.shot_poll_text = if self.shot_polling { "轮询:开".to_string() } else { "轮询:关".to_string() };
        if self.shot_polling {
            self.capture_shot();
        }
    }

    /// 退出：关闭当前窗口（复用首页 `WelcomeView::on_menu_exit` 同法）。
    #[callback]
    async fn on_menu_exit(&mut self) {
        let wid = huiyu_gui::core::app::app::Application::get_current_window_id().unwrap_or(0);
        huiyu_gui::core::app::app::Application::close_window(wid);
    }

    // ===== IDE 外壳（Phase 3）：项目树 / 文件打开 / 多标签 =====

    /// 侧栏工程路径框 `@confirm`：存暂存路径（供「打开工程」读取）。
    #[callback]
    async fn cb_project_root(&mut self, event: &Event) {
        self.project_root_input = event.text();
    }

    /// 侧栏「打开工程」按钮：按暂存路径（空=当前目录）扫描目录生成项目树。
    #[callback]
    async fn open_project(&mut self) {
        self.do_open_project();
        // 仅显式按钮路径弹 toast（`on_create` 回工作台时会重建视图重跑扫描，不应噪声提示）。
        let msg = self.status_label.clone();
        global_api::notification("工程", &msg, MessageType::Success, 2400);
    }

    /// 项目树节点点击：`key` 为节点 `#[key] id`（绝对路径）。文件→打开；目录→Tree 自行展开/折叠。
    ///
    /// 双击语义（对齐原型 `dblclick` 监听 `#srcFiles .file` 且 `.ui` 结尾 → openFile + go('design')）：
    /// 框架 [`Tree`] 事件集只有 click/select/change/scroll/drop（无 doubleclick，见 catalog 事件矩阵），
    /// 故在应用层以「同一路径 + 间隔 <500ms」合成双击；命中后先开文档再原地进设计模式。
    #[callback]
    async fn click_tree_item(&mut self, key: Value, _item_value: value::ItemValue<ProjectNode>) {
        let path = key.as_str().unwrap_or("").to_string();
        if path.is_empty() {
            return;
        }
        let is_file = std::path::Path::new(&path).is_file();
        let now = Self::now_millis();
        let doubled = is_file
            && self.last_click_path == path
            && now.saturating_sub(self.last_click_ms) < DOUBLE_CLICK_MS;
        self.last_click_path = path.clone();
        self.last_click_ms = now;
        if !is_file {
            self.status_label = format!("目录：{}（展开/折叠）", project::file_name_of(&path));
            return;
        }
        self.open_file(&path);
        if doubled && path.to_lowercase().ends_with(".ui") {
            self.enter_designer_with(&path);
        }
    }

    /// 双击 `.ui` 的自然入口：带当前文档进设计模式（先回投一条编译输出 + toast，再原地切视图）。
    fn enter_designer_with(&mut self, path: &str) {
        let name = project::file_name_of(path);
        self.push_output(&format!("双击 .ui → 进入设计模式：{name}"));
        self.status_label = format!("已在设计模式中打开 {name}");
        global_api::notification("设计模式", &format!("已在设计模式中打开 {name}"), MessageType::Success, 2600);
        global_api::get_instance().navigate_to_view_in_place("ui/designer");
    }

    // ===== 输出面板页签（对齐原型 outTabs 点击切换正文）=====

    /// 页签「问题」：诊断快照（模拟 rust-analyzer）。
    #[callback]
    async fn out_tab_issues(&mut self) {
        self.set_out_tab(0);
    }
    /// 页签「编译输出」：cargo / 流水线实时日志（真实累加区）。
    #[callback]
    async fn out_tab_build(&mut self) {
        self.set_out_tab(1);
    }
    /// 页签「应用程序输出」：运行期日志（数据模拟）。
    #[callback]
    async fn out_tab_app(&mut self) {
        self.set_out_tab(2);
    }
    /// 页签「调试控制台」：rust-gdb 命令回显（数据模拟）。
    #[callback]
    async fn out_tab_console(&mut self) {
        self.set_out_tab(3);
    }

    /// M15·C2 项目树文件行拖到编辑区容器 Tab 的打开 + **四缘分屏**：`project_tree` 声明 `draggable`、
    /// `editor_tabs` 声明 `drop-target` + `@drop` 即得——源（Tree）≠ 落点（Tab）→ 框架不自动接管，
    /// `Drop` 路由到落点并携被拖行的原结构体快照（[`ProjectNode`]，`id` 即绝对路径）与 `value="x,y"` 落点坐标。
    ///
    /// 语义（编辑区已容器化，`drag_split_intent` 可达，与示例页 `ac/tab.ui` 同法）：
    /// - 落点在内容区四缘各 25% 缘带 → 打开后把该文档标签页拆入副栏（分屏），存档进 `split_opens` 重放；
    /// - 落在标签条 / 内容区中部 → 仅普通打开并切到它（若此前分屏在副栏，同步移出存档合回主栏）。
    /// 目录只回显状态（与点击语义一致，不做「拖目录=展开」）。
    /// > 已知局限：单文档共享视图态下，分屏两栏的 Code 显示同一 `current_code_text`。
    #[callback]
    async fn on_project_drop(&mut self, event: &Event) {
        let Some(node) = event
            .item_data_any
            .as_ref()
            .and_then(|any| any.downcast_ref::<ProjectNode>())
        else {
            self.status_label = "拖放未携带项目节点数据（非项目树行）".to_string();
            return;
        };
        let path = node.id.clone();
        if path.is_empty() {
            return;
        }
        if !std::path::Path::new(&path).is_file() {
            self.status_label = format!("目录不可打开：{}（请拖入文件行）", project::file_name_of(&path));
            return;
        }
        // 总线以 value="x,y" 携带释放坐标（与示例页 on_ac_c2_open 同约定）
        let (x, y) = event
            .value
            .as_ref()
            .and_then(|v| v.as_str())
            .map(|s| {
                let mut it = s.split(',');
                let px = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                let py = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                (px, py)
            })
            .unwrap_or((0.0, 0.0));
        // 四缘意图按当前几何判定（打开页不改内容区矩形）；命中缘则在同步前先写入存档，
        // 由 sync_editor_tabs 统一重放（已开/新开同一条链路，此处不再直接动页）。
        let mut zone: Option<SplitZone> = None;
        global_api::with_tab_by_id("editor_tabs", |tab| {
            zone = tab.drag_split_intent(x, y).filter(|z| *z != SplitZone::Center);
        });
        self.split_opens.retain(|s| s.path != path);
        if let Some(z) = zone {
            self.split_opens.push(SplitOpen { path: path.clone(), zone: z });
        }
        self.push_output(&format!("拖放打开：{}", project::file_name_of(&path)));
        self.open_file(&path);
        self.status_label = match zone {
            Some(z) => format!("分屏打开 {}（副栏 {:?}）", project::file_name_of(&path), z),
            None => format!("新标签打开 {}", project::file_name_of(&path)),
        };
    }

    /// 顶部标签条切换（@change）：按索引反查路径并切到该文档（复用 open_file：去重追加 / 预览宽度 / 同步标签）。
    /// M15·C2：分屏态下条带只显主栏页，条带索引先经 `main_strip_model_indices` 折算；副栏 × 合回
    /// 也由框架以 `@change`（选中落到合回页）上抛——据此把该文档移出分屏存档，重放不再拆它。
    #[callback]
    async fn on_tab_change(&mut self, index: usize, title: String) {
        let path = self
            .main_strip_model_indices()
            .get(index)
            .and_then(|&i| self.open_files.get(i))
            .map(|f| f.path.clone())
            // 合回瞬间条带比存档映射多一页（索引越界）：改按事件携带标题反查。
            .or_else(|| self.open_files.iter().find(|f| f.name == title).map(|f| f.path.clone()));
        if let Some(path) = path {
            self.split_opens.retain(|s| s.path != path);
            self.open_file(&path);
        }
    }

    /// 顶部标签条关闭（@close）：移除对应 `open_files` 项并同步标签条（若关的是当前文档则切相邻或清空）。
    #[callback]
    async fn on_tab_close(&mut self, index: usize, _title: String) {
        self.close_tab_at(index);
    }

    /// 标签条右键（@contextmenu）：解析窗口坐标 `"x,y"` → `strip_index_at` 反查命中标签 → 暂存索引并弹菜单。
    /// 未命中任何标签（空白 / 条带外）则不弹，避免无目标误操作。
    #[callback]
    async fn on_tab_context(&mut self, event: &Event) {
        let coord = event.text();
        let (x, y) = coord
            .split_once(',')
            .map(|(a, b)| {
                (
                    a.trim().parse::<f32>().unwrap_or(0.0),
                    b.trim().parse::<f32>().unwrap_or(0.0),
                )
            })
            .unwrap_or((0.0, 0.0));
        let mut hit: Option<usize> = None;
        global_api::with_tab_by_id("editor_tabs", |tab| {
            hit = tab.strip_index_at(x, y);
        });
        if let Some(i) = hit {
            self.context_tab_index = i;
            global_api::show_context_menu("editor_tab_menu", x, y);
        }
    }

    /// 右键菜单叶子点击（@select）：据 label 分发关闭动作，目标为 `on_tab_context` 暂存的 `context_tab_index`。
    #[callback]
    async fn on_tab_menu_select(&mut self, event: &Event) {
        let label = event.text();
        let idx = self.context_tab_index;
        match label.as_str() {
            "拆出为独立窗口" => {
                // 目标为主栏条带索引：经 `main_strip_model_indices` 折算回模型索引取路径。
                let Some(mi) = self.main_strip_model_indices().get(idx).copied() else {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                };
                if mi >= self.open_files.len() {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                }
                let path = self.open_files[mi].path.clone();
                self.detach_to_window(&path);
            }
            "关闭所有" => {
                let n = self.open_files.len();
                self.open_files.clear();
                // M15·C2：副栏页随全量重注自然消失，存档同步清空。
                self.split_opens.clear();
                self.sync_editor_tabs();
                self.current_file_path = String::new();
                self.current_code_text = String::new();
                self.current_code_lang = "plain".to_string();
                self.status_label = format!("已关闭全部 {n} 个标签");
            }
            "关闭其他" => {
                // 目标为主栏条带索引：先折算回模型索引再取 kept（未分屏时映射恒等，语义不变）。
                let Some(mi) = self.main_strip_model_indices().get(idx).copied() else {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                };
                if mi >= self.open_files.len() {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                }
                let kept = self.open_files[mi].clone();
                self.open_files = vec![kept.clone()];
                // M15·C2：kept 取自主栏条带，副栏各页均属「其他」→ 一并关闭并清空存档。
                self.split_opens.clear();
                self.sync_editor_tabs();
                self.open_file(&kept.path);
                self.status_label = format!("已关闭其他标签，仅保留 {}", kept.name);
            }
            "关闭当前" => {
                if idx >= self.open_files.len() {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                }
                self.close_tab_at(idx);
            }
            _ => {}
        }
        self.context_tab_index = usize::MAX;
    }

    /// Code 编辑器 `@input`：把编辑后的全文回写视图字段 `current_code_text`。
    /// 关键——绑定 `text: {{current_code_text}}` 在每次回调后会被重放推回 Code，
    /// 若不回写则以旧值覆盖用户刚敲入的字符；回写后二者一致，`Code::set_text` 对相同文本为 no-op，光标不受扰。
    /// > M15·B4 残余：编辑区 `Code` 已声明 `draggable` + `drop-target`，选区拖拽（框内移动/跨框复制）
    /// > 走的是同一 `insert_str → @input` 链路，故拖拽结果同样经本回调落进模型，无需额外接线。
    #[callback]
    async fn on_code_input(&mut self, event: &Event) {
        let new_text = event.text();
        // M21·E2：编辑前先把当前整文档态按时间合批记入撤销环（与 current_code_text 为不同字段，可同调用借用）。
        let now = Self::now_millis();
        doc_edit_record(
            &mut self.undo_stack,
            &mut self.redo_stack,
            &mut self.undo_last_ms,
            now,
            &self.current_code_text,
            UNDO_BATCH_MS,
        );
        self.current_code_text = new_text;
        // `.ui` 双向联动：编辑器为权威源，输入即时重建大纲 / 属性表单。
        if self.is_ui_doc() {
            self.refresh_outline();
        }
    }

    // ===== IDE 外壳（Phase 4）：设计器 —— 大纲 / 属性编辑（联动当前 `.ui` 文本）=====

    /// 左栏「刷新」：据当前文档文本重建大纲 / 属性表单。
    #[callback]
    async fn refresh_preview(&mut self) {
        self.refresh_outline();
        self.status_label = "已刷新大纲 / 属性".to_string();
    }

    /// 大纲节点点击：`key` 为节点路径 id，选中后据 catalog 自动派生其属性表单（编辑器为权威源，即时重解析）。
    #[callback]
    async fn select_design_node(&mut self, key: Value, _item_value: value::ItemValue<DesignTreeNode>) {
        self.selected_path = key.as_str().unwrap_or("").to_string();
        self.prop_key = String::new();
        self.prop_value = String::new();
        self.refresh_outline();
    }

    /// B3 属性行点击：`key` 为属性名（[`DesignPropRow::id`]）。点击自动表单某行 → 暂存该属性名，
    /// 并以其当前值预填「属性值」输入框（已设值去 `—` 占位），随即可直接编辑并「应用」实时写回。
    #[callback]
    async fn select_prop_row(&mut self, key: Value, _item_value: value::ItemValue<DesignPropRow>) {
        if self.selected_path.is_empty() {
            self.status_label = "先在上方「大纲」选中一个组件".to_string();
            return;
        }
        let name = key.as_str().unwrap_or("").to_string();
        if name.is_empty() {
            return;
        }
        self.prop_key = name.clone();
        let cur = DesignCanvas::open(&self.current_code_text)
            .attr_value(&self.selected_path, &name)
            .unwrap_or_default();
        self.prop_value = cur.trim().trim_matches('"').to_string();
        self.status_label = format!("已选中属性 {name}，在下方编辑值后点「应用属性」写回");
    }

    /// 属性名 Input `@confirm` 存值（高级手填；点属性行会自动填此名）。
    #[callback]
    async fn cb_prop_key(&mut self, event: &Event) {
        self.prop_key = event.text();
    }
    /// 属性值 Input `@confirm` 存值。
    #[callback]
    async fn cb_prop_value(&mut self, event: &Event) {
        self.prop_value = event.text();
    }

    /// 应用属性：对选中节点设属性 → 回写文档文本（联动编辑器）→ 重建大纲 + 属性表单 + 预览。
    /// 属性名取自「点选自动表单行」存下的 `prop_key`（也兼容手填）；值取自「属性值」输入框。
    #[callback]
    async fn apply_prop(&mut self) {
        if self.selected_path.is_empty() {
            self.status_label = "先在上方「大纲」选中一个节点".to_string();
            return;
        }
        let key = self.prop_key.trim().to_string();
        let value = self.prop_value.clone();
        if key.is_empty() {
            self.status_label = "请点下方自动属性表单的某一行（或手填属性名）".to_string();
            return;
        }
        let mut canvas = DesignCanvas::open(&self.current_code_text);
        if canvas.set_attr(&self.selected_path, &key, &value) {
            self.current_code_text = canvas.save_text();
            self.status_label = format!("已设置 {} = {}", key, value);
            self.push_output(&format!("设计器：节点[{}] 设置 {} = {}", self.selected_path, key, value));
            self.refresh_outline();
        } else {
            self.status_label = "选中节点已失效，请重新选择".to_string();
        }
    }

    /// 删除选中节点 → 回写文档文本 → 重建大纲 + 预览。
    #[callback]
    async fn delete_selected(&mut self) {
        if self.selected_path.is_empty() {
            self.status_label = "先在左侧「大纲」选中一个节点".to_string();
            return;
        }
        let mut canvas = DesignCanvas::open(&self.current_code_text);
        if canvas.remove_node(&self.selected_path) {
            self.current_code_text = canvas.save_text();
            self.status_label = "已删除选中节点".to_string();
            self.push_output(&format!("设计器：删除节点[{}]", self.selected_path));
            self.selected_path = String::new();
            self.refresh_outline();
        } else {
            self.status_label = "删除失败：目标节点不存在".to_string();
        }
    }

    /// **B2 拖拽重排**：大纲 Tree 行拖放后同步回写 AST 文档文本，重建大纲与预览。
    ///
    /// 校验包裹层为容器后调 `canvas.move_child(from, to)`；回写 `current_code_text` + 请求预览注入。
    /// 事件 `source_index` = 被拖行的顶层索引（平铺 design_tree 即 root index）；
    /// `item_index` = 插入目标位。
    #[callback]
    async fn on_outline_reorder(&mut self, event: &Event) {
        let Some(from) = event.source_index else { return };
        let to = event.item_index.unwrap_or(from);
        if from == to {
            return;
        }
        // 先检查当前文档是否为容器包裹
        let mut canvas = DesignCanvas::open(&self.current_code_text);
        if !canvas.is_wrapper_container() {
            self.status_label = "重排失败：包裹层非容器，不允许拖拽重排".to_string();
            return;
        }
        if canvas.move_child(from, to) {
            self.current_code_text = canvas.save_text();
            self.status_label = format!("已重排大纲：位置 {} → {}", from, to);
            self.refresh_outline();
        } else {
            self.status_label = format!("重排失败：索引越界({},{})", from, to);
        }
    }

    // ===== M21·E1/E2 查找替换浮条与全局快捷键回调 =====

    /// M21·E1/E2 全局快捷键（声明在 `main.ui` 顶层 VLayout）：Ctrl+F 开查找、Esc 关、
    /// Ctrl+Z/Y 撤销重做（作用于当前 Code 文档）。其余按键忽略，避免打字时频繁命中。
    #[callback]
    async fn on_global_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        match k.as_str() {
            "Ctrl+f" => self.set_find_visible(true),
            "Escape" => {
                if self.find_visible {
                    self.set_find_visible(false);
                }
            }
            "Ctrl+z" => self.do_undo(),
            "Ctrl+y" => self.do_redo(),
            _ => {}
        }
    }

    /// 查找关键字 Input `@input`：实时存值并刷新命中计数（不绑 text，避免覆盖输入光标）。
    #[callback]
    async fn cb_find_text(&mut self, event: &Event) {
        self.find_text = event.text();
        self.find_pos = usize::MAX;
        self.refresh_find_counts();
    }

    /// 替换文本 Input `@input`：实时存值。
    #[callback]
    async fn cb_replace_text(&mut self, event: &Event) {
        self.replace_text = event.text();
    }

    /// 上一个命中。
    #[callback]
    async fn find_prev(&mut self) {
        if !self.goto_prev_match() {
            self.status_label = "无更多匹配".to_string();
        }
    }

    /// 下一个命中。
    #[callback]
    async fn find_next(&mut self) {
        if !self.goto_next_match() {
            self.status_label = "无更多匹配".to_string();
        }
    }

    /// 替换当前命中一处。
    #[callback]
    async fn find_replace(&mut self) {
        self.replace_current_match();
    }

    /// 全部替换。
    #[callback]
    async fn find_replace_all(&mut self) {
        self.replace_all_matches();
    }

    /// 关闭查找浮条。
    #[callback]
    async fn find_close(&mut self) {
        self.set_find_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B3 门禁：属性表单行按 catalog 派生——类型标记前缀 + 「已编辑 > 专有 > 通用」排序 + 当前值回显。
    #[test]
    fn build_prop_rows_marks_kinds_and_orders_by_section() {
        // 已设 width（Length）与 text（Text）；其余按专有 / 通用分组。
        let rows = build_prop_rows("Button", |k| match k {
            "width" => Some("120px".to_string()),
            "text" => Some("\"按钮\"".to_string()),
            _ => None,
        });
        let find = |k: &str| rows.iter().position(|r| r.id == k);
        // 类型标记正确内嵌于展示名。
        let text_row = rows.iter().find(|r| r.id == "text").expect("text 行存在");
        assert!(text_row.name.contains('\u{1f170}'), "text 应带文本类型标记：{}", text_row.name);
        assert!(text_row.name.contains("\"按钮\""), "应回显带引号原文：{}", text_row.name);
        assert_eq!(text_row.section, "own");
        let width_row = rows.iter().find(|r| r.id == "width").expect("width 行存在");
        assert!(width_row.name.contains('📏'), "width 应带长度类型标记：{}", width_row.name);
        assert!(width_row.name.contains("120px"));
        // 排序：已编辑（text/width）应先于未设专有（icon），未设专有先于未设通用（x）。
        assert!(find("text").unwrap() < find("icon").unwrap(), "已编辑应先于未设专有");
        assert!(find("width").unwrap() < find("icon").unwrap(), "已编辑(width)应先于未设专有");
        assert!(find("icon").unwrap() < find("x").unwrap(), "未设专有应先于未设通用");
        // icon 属 Button 专有；x 属框架通用（Button 专有表无 x）。
        assert_eq!(rows.iter().find(|r| r.id == "icon").unwrap().section, "own");
        assert_eq!(rows.iter().find(|r| r.id == "x").unwrap().section, "universal");
        // 空值行以 `—` 占位。
        assert!(rows.iter().find(|r| r.id == "icon").unwrap().name.ends_with('—'));
    }

    /// B3 门禁：未知 tag 仅得通用集；别名归一到主 tag（Text→Label）后仍有其专有属性。
    #[test]
    fn build_prop_rows_handles_unknown_and_alias() {
        let unknown = build_prop_rows("NoSuchWidget", |_| None);
        assert!(!unknown.is_empty(), "未知 tag 仍应给出通用属性集");
        assert!(unknown.iter().all(|r| r.section == "universal"));
        // Text 为 Label 别名 → 归一后含 Label 专有 text。
        let by_alias = build_prop_rows("Text", |_| None);
        assert!(by_alias.iter().any(|r| r.id == "text" && r.section == "own"));
    }

    /// B3 门禁：各 AttrKind → 控件标记映射。
    #[test]
    fn kind_label_covers_all_kinds() {
        use catalog::AttrKind as K;
        assert_eq!(kind_label(K::Color), "🎨");
        assert_eq!(kind_label(K::Length), "📏");
        assert_eq!(kind_label(K::Number), "🔢");
        assert_eq!(kind_label(K::Bool), "☑");
        assert_eq!(kind_label(K::Enum), "🔽");
        assert_eq!(kind_label(K::Url), "🔗");
        assert_eq!(kind_label(K::Text), "🅰");
        assert_eq!(kind_label(K::Other), "📝");
    }

    /// 输出面板页签：仅选中项带 `● ` 前缀与蓝底，其余项文案原样、底色融背。
    #[test]
    fn out_tab_label_and_bg_track_active_index() {
        assert_eq!(tab_label(1, 1, "编译输出"), "● 编译输出");
        assert_eq!(tab_label(0, 1, "问题 · 5"), "问题 · 5");
        assert_eq!(tab_bg(2, 2), OUT_BG_ON);
        assert_eq!(tab_bg(1, 2), OUT_BG_OFF);
        // 越界索引（如页签 4）不得让任何页亮成选中态
        assert_eq!(tab_bg(0, 4), OUT_BG_OFF);
    }

    /// 页签种子内容必须与原型 `#outLog` 各页映射行数一致（诊断 5 / 运行 3 / 调试 4）。
    #[test]
    fn out_tab_seeds_have_expected_lines() {
        assert_eq!(OUT_ISSUES_SEED.lines().count(), 5);
        assert_eq!(OUT_APP_SEED.lines().count(), 3);
        assert_eq!(OUT_CONSOLE_SEED.lines().count(), 4);
    }

    /// M21·E2 门禁：按时间合批的撤销环入栈，且 undo/redo 逐级回退/前进往返一致。
    #[test]
    fn doc_undo_redo_roundtrip_and_time_batching() {
        let mut undo: Vec<String> = Vec::new();
        let mut redo: Vec<String> = Vec::new();
        let mut last = 0u64;
        // 首次编辑（t=1000）距 0 超窗 → 记录编辑前态 "A"。
        doc_edit_record(&mut undo, &mut redo, &mut last, 1000, "A", UNDO_BATCH_MS);
        assert_eq!(undo, vec!["A".to_string()]);
        // 批窗口内再编辑 → 同批不重复入栈（前态 "AB"，编辑后文档仍记为当前态、待跨批才落快照）。
        doc_edit_record(&mut undo, &mut redo, &mut last, 1200, "AB", UNDO_BATCH_MS);
        assert_eq!(undo.len(), 1);
        // 跨窗口编辑 → 以「编辑前整文档态 AB」起新组入栈（此后文档前进到 "ABCD"）。
        doc_edit_record(&mut undo, &mut redo, &mut last, 5000, "AB", UNDO_BATCH_MS);
        assert_eq!(undo, vec!["A".to_string(), "AB".to_string()]);
        // 当前态 "ABCD"：撤销回 "AB"，redo 收集 "ABCD"。
        assert_eq!(doc_undo(&mut undo, &mut redo, "ABCD").unwrap(), "AB");
        assert_eq!(redo, vec!["ABCD".to_string()]);
        // 再撤销回 "A"。
        assert_eq!(doc_undo(&mut undo, &mut redo, "AB").unwrap(), "A");
        // 重做回 "AB"（压回 undo）。
        assert_eq!(doc_redo(&mut undo, &mut redo, "A").unwrap(), "AB");
        assert_eq!(undo, vec!["A".to_string()]);
        // 新编辑使 redo 失效。
        doc_edit_record(&mut undo, &mut redo, &mut last, 9000, "ABxyz", UNDO_BATCH_MS);
        assert!(redo.is_empty());
    }

    /// M21·E1 门禁：命中计数——大小写不敏感、非重叠、空串/无匹配。
    #[test]
    fn count_matches_is_case_insensitive_and_non_overlapping() {
        assert_eq!(count_matches("Hello hello HELLO", "hello"), 3);
        assert_eq!(count_matches("aaa", "aa"), 1);
        assert_eq!(count_matches("abc", ""), 0);
        assert_eq!(count_matches("abc", "z"), 0);
    }

    /// M21·E1 门禁：前进/后退定位与序号（以 "x foo y foo z" 两处 foo 为例）。
    #[test]
    fn find_navigation_forward_backward_and_ordinal() {
        let text = "x foo y foo z"; // foo 起始字节 2 与 8
        assert_eq!(find_next_from(text, "foo", 0), Some(2));
        assert_eq!(find_next_from(text, "foo", 3), Some(8));
        assert_eq!(find_next_from(text, "foo", 9), None);
        assert_eq!(find_last_before(text, "foo", 8), Some(2));
        assert_eq!(find_last_before(text, "foo", 2), None);
        assert_eq!(find_last_before(text, "foo", usize::MAX), Some(8));
        assert_eq!(match_ordinal(text, "foo", 2), 1);
        assert_eq!(match_ordinal(text, "foo", 8), 2);
        assert_eq!(match_ordinal(text, "foo", 3), 0);
    }

    /// M21·E1 门禁：单替与全替写回正确、计数兼大小写不敏感。
    #[test]
    fn replace_one_and_all_edit_matches() {
        let text = "x foo y foo z";
        assert_eq!(replace_one_at(text, 2, "foo", "BAR"), "x BAR y foo z");
        let (all, n) = replace_all(text, "foo", "Q");
        assert_eq!(all, "x Q y Q z");
        assert_eq!(n, 2);
        // 大小写不敏感：query 小写、原文大小写混排仍逐字节命中。
        let (all2, n2) = replace_all("AaAa", "aa", "b");
        assert_eq!(all2, "bb");
        assert_eq!(n2, 2);
    }

    /// M22·C2 门禁：工具箱与属性面板消扣 **catalog 第二来源**——应用侧注册的自定义 tag
    /// 既进工具箱（拖入即生成使用处节点），也让属性面板按其形参/属性名表出行（`param`）。
    ///
    /// 这条断言钉的是「不往设计器里再写一份硬编码 tag 名单」：只要应用侧走过
    /// [`register_custom_widget`](huiyu_gui::core::ui::custom_widget::register_custom_widget)
    /// （条目可见的判据 = 工厂已登记、拖入后预览才真能构造）+ `describe_custom_widget`
    /// （声明属性名表），条目就自动出现在这两处。
    #[test]
    fn c2_toolbox_and_prop_panel_consume_custom_entries() {
        use huiyu_gui::core::ui::custom_widget::{describe_custom_widget, register_custom_widget, CustomWidget};
        use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component;

        /// 门禁用的空工厂：设计器只关心「这个名字能不能列出来 / 展开成什么文本」，
        /// 不构造真实件（返 `None` 即「未产出控件」，与 B 通道失败分支同语义）。
        fn probe_factory(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
            None
        }

        describe_custom_widget("M22C2Probe", &["value", "max", "color"]);
        register_custom_widget("M22C2Probe", probe_factory);
        let items = design::palette_items();
        let probe_at = items.iter().position(|p| p.tag == "M22C2Probe").expect("自定义组件应进工具箱");
        assert!(items[probe_at].value.contains("自定义 · Rust"), "条目文案应标通道：{}", items[probe_at].value);
        // 内置项仍在前、自定义项在后（顺序不重排——拖拽入画走行索引）
        let btn_at = items.iter().position(|p| p.tag == "Button").unwrap();
        assert!(btn_at < probe_at, "自定义项应排在内置之后");
        // 搜索过滤同样能扫到（大小写不敏感）
        assert!(design::palette_filtered("m22c2probe").iter().any(|p| p.tag == "M22C2Probe"), "过滤应命中自定义项");
        // 拖入即生成**使用处**节点：tag 原样 + 自带尺寸（B 通道工厂自读几何，无尺寸会停在零尺寸看不见）
        let frag = design::template_text_in_layout("M22C2Probe", "VLayout");
        assert!(frag.starts_with("M22C2Probe {"), "拖入应写使用处而非定义块：{frag}");
        assert!(frag.contains("width: match_parent"), "落入 VLayout 应贴合交叉轴：{frag}");
        assert!(frag.contains("height: 60px"), "自带默认定尺：{frag}");
        assert!(!frag.contains("Component"), "不得把使用处写成模板定义块：{frag}");
        assert!(!frag.contains("value:"), "catalog 只给名表、无默认值，不臆造属性字面量：{frag}");
        // 属性面板按注册表给的属性名表出行，并标为形参
        let rows = build_prop_rows("M22C2Probe", |k| (k == "value").then(|| "60".to_string()));
        let value = rows.iter().find(|r| r.id == "value").expect("形参 value 应出行");
        assert_eq!(value.section, "param");
        assert!(value.name.starts_with('🧩'), "形参行应带自定义前缀：{}", value.name);
        assert!(value.name.contains("60"), "应回显当前值：{}", value.name);
        assert!(rows.iter().any(|r| r.id == "max"), "形参表逐项出行");
        assert!(rows.iter().any(|r| r.id == "x" && r.section == "universal"), "通用集仍追加");
        // `color` 既是形参又在通用表里 → 只应出现一次（专有优先，不重复出行）
        assert_eq!(rows.iter().filter(|r| r.id == "color").count(), 1, "同名形参与通用属性应去重");
    }

    /// M22·C2 门禁：A 通道 `Component {}` 定义块在属性面板**只读呈现**——按文档现场的
    /// 形参名逐行列出（`section=readonly`），而非走 catalog 双来源分支。
    #[test]
    fn c2_dsl_definition_block_is_readonly() {
        let dsl = "Component { name: \"M22C2Card\" title: \"总分\" score: 0 accent: #409EFF\n    VLayout { Label { text: \"hi\" } }\n}\n";
        let canvas = DesignCanvas::with_seed(dsl);
        // 定义块在画布里就是一个普通顶层节点（大纲可见）
        assert_eq!(canvas.tag_at("0"), "Component", "定义块应作为顶层节点出现在大纲");
        let names = canvas.attr_names("0");
        assert!(
            names.iter().any(|n| n == "name") && names.iter().any(|n| n == "title"),
            "形参名应可枚举：{names:?}"
        );
        let rows = build_readonly_rows(&names, |k| canvas.attr_value("0", k));
        assert_eq!(rows.len(), names.len(), "逐形参各出一行");
        assert!(rows.iter().all(|r| r.section == "readonly"), "定义块行一律只读");
        let title = rows.iter().find(|r| r.id == "title").unwrap();
        assert!(title.name.starts_with('🔒'), "只读行应带锁标记：{}", title.name);
        assert!(title.name.contains("\"总分\""), "应回显形参默认值：{}", title.name);
        // 路径失效 → 空表（不 panic）
        assert!(canvas.attr_names("9.9").is_empty(), "越界路径应给空表");
    }

    /// M15·B1 门禁：`ui/detached_editor` 视图须已注册且根节点为 `Window`——这是
    /// `navigate_to_view` 在桌面多窗下走 `CreateWindowForView` **新建真实系统顶层窗**的前置判据
    /// （`check_ui_is_window_root` 同时要求工厂命中 + 解析出的首个组件 tag == "Window"）。
    /// 若视图漏注册、或根误写成非 `Window`（会被原地替换而非开新窗），此断言即失败。
    #[test]
    fn b1_detached_editor_is_registered_window_root() {
        assert!(
            global_api::check_ui_is_window_root("ui/detached_editor"),
            "ui/detached_editor 应已注册且为 Window 根（拆出为独立窗的前提）"
        );
    }
}
