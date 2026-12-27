//! 设备调试工作台主视图（`ui/main`，crate 内 `assets/ui/main.ui`）。
//!
//! 首期（先行批次）承载 S1 设备发现 + S3 实时 logcat：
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
use huiyu_gui::core::theme::{current_theme_name, get_theme, set_theme_by_name, Color};
use huiyu_gui::core::component::widget::code::{Code, CodeLang};
use huiyu_gui::core::component::widget::textarea::TextArea;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::component::widget::tab::{SplitZone, TabDynamicPage};
use huiyu_gui::core::event::Event;
use huiyu_gui::common::util::file_util;
use huiyu_gui::common::{value, Value};
use huiyu_gui::huiyu_gui_macros::view;

use crate::callbacks::{self, CallbackRow};
use crate::canvas::DesignCanvas;
use crate::device::{self, logcat, pipeline, screenshot, DeviceItem};
use crate::design::{self, DesignPropRow, DesignTreeNode, PaletteItem};
use crate::project::{self, OpenFileItem, ProjectNode};
use crate::runner;
use crate::view::detached_editor::DETACHED_DOC_KEY;

/// 默认卸载/查询包名（示例工程身份，与 Cargo.toml metadata.hygui 一致）。
const DEFAULT_PKG: &str = runner::DEFAULT_PKG;
/// 默认被打包 crate 名（首期 F3 打包目标固定 huiyu-gui-example）。
const DEFAULT_CRATE: &str = runner::DEFAULT_CRATE;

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

///  内置样例文档（虚拟欢迎标签）的展示标题——其模型路径为空串，
/// 与 `doc_states` 的空串键槽同一寻址（不读盘、不落盘，撤销/光标照常可用）。
const SAMPLE_TAB_TITLE: &str = "welcome.rs";

/// 级别文本 → 字符（"all"/空 = 不过滤）。
fn parse_level(text: &str) -> Option<char> {
    let t = text.trim().to_uppercase();
    if t.is_empty() || t == "ALL" {
        None
    } else {
        t.chars().next().filter(|c| matches!(c, 'V' | 'D' | 'I' | 'W' | 'E' | 'F'))
    }
}

// ===== 输出面板三页签（对齐原型 `outTabs` + `#outLog` 页签内 HTML 映射）=====

/// 「编译输出」页签初始占位文本（首次追加时替换）。
const OUT_IDLE: &str = "Huiyu Studio 就绪。";
/// 各页签正文色（原型按行分色，本框架一个 `Label` 一色 → 按页签取主色）。
const OUT_COLOR_ISSUES: &str = "#ff9c9c";
const OUT_COLOR_BUILD: &str = "#3fb950";
const OUT_COLOR_APP: &str = "#79c0ff";

/// 「应用程序输出」页签种子内容（原型 3 行运行期日志）。
const OUT_APP_SEED: &str = "[INFO] 设备监控中心 已启动 · 24 台设备在线\n\
[INFO] .ui 热重载已启用 · 采集周期 5s · 加密通道已开启\n\
[WARN] 终端 D-04 心跳超时，状态切换为 离线";

/// 页签文案：选中态加 `● ` 前缀（`Button.text` 走运行期绑定，无需重建子树）。纯函数，可单测。
fn tab_label(index: usize, cur: usize, name: &str) -> String {
    if index == cur {
        format!("● {name}")
    } else {
        name.to_string()
    }
}

/// 页签底色：选中态强调浅底 / 未选中与面板同色融为一条；两色由当前护眼主题派生。
fn tab_bg<'a>(index: usize, cur: usize, on: &'a str, off: &'a str) -> &'a str {
    if index == cur { on } else { off }
}

/// 双击判定窗口（毫秒）：与浏览器/OS 常用双击间隔一致。
const DOUBLE_CLICK_MS: u64 = 500;

///  编辑器分屏副栏存档项：文档模型路径 + 当时生效的分屏缘。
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

///  命令面板项：`#[key] id` = 稳定动作键（List `@click` 回投即以此名分发，与 UI 展示文本解耦），
/// `name` = 展示文本（含快捷键提示，过滤命中它或 `id`）。
/// 同 [`SplitOpen`]，`FieldAccessor` derive 产 `FieldGettable`，经 list blanket impl 满足
/// `#[view_impl]` 对视图 `Vec<CommandItem>` 字段的 `ListItemData` 约束。
#[derive(Clone, Debug, Default, PartialEq, Eq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct CommandItem {
    /// 动作键（分发依据，如 `mode_designer`/`build`/`find`）
    #[key]
    pub id: String,
    /// 展示文本（如「设计模式（Ctrl+D）」）
    pub name: String,
}

impl CommandItem {
    fn new(id: &str, name: &str) -> CommandItem {
        CommandItem { id: id.to_string(), name: name.to_string() }
    }
}

/// 组件箱行：`#[key] id` = catalog 组件标签（点行插入依据），`name` = 中文显示名。
#[derive(Clone, Debug, Default, PartialEq, Eq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct PaletteRow {
    #[key]
    pub id: String,
    pub name: String,
}

///  成员下拉选项（`{{member_options}}` 绑定 Select.options）：`#[derive(SelectOption)]`
/// 经 `#[label]`/`#[value]` 取显示名与回投值（此处同为成员名）；`FieldAccessor` derive 产
/// `FieldGettable`，满足 `#[view_impl]` 对视图 `Vec<T>` 字段的绑定/回写约束。
#[derive(Clone, Debug, huiyu_gui::huiyu_gui_macros::FieldAccessor, huiyu_gui::huiyu_gui_macros::SelectOption)]
pub struct MemberOption {
    #[label]
    pub label: String,
    #[value]
    pub value: String,
}

///  面包屑显示文本（横排回退方案，纯函数可单测）：分段以 ` › ` 连接。
/// `expanded==false` 且段数 > 3 时只留尾 3 段并加 `… › ` 前缀（IDEA 折叠面包屑同口径）。
/// 空路径（内置样例文档）返固定提示文本。
fn render_breadcrumb(segments: &[(String, String)], expanded: bool) -> String {
    if segments.is_empty() {
        return "welcome.rs（内置样例）".to_string();
    }
    let names: Vec<&str> = segments.iter().map(|(n, _)| n.as_str()).collect();
    let shown = if !expanded && names.len() > 3 {
        format!("… › {}", names[names.len() - 3..].join(" › "))
    } else {
        names.join(" › ")
    };
    format!("{shown}（点切换全路径）")
}

///  成员名 → Select 选项（label=value=成员名）。纯函数，可单测。
fn member_options_of(names: Vec<String>) -> Vec<MemberOption> {
    names.into_iter().map(|n| MemberOption { label: n.clone(), value: n }).collect()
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

/// B3 / ：据 catalog 元数据为选中节点自动生成属性表单行——合并「组件专有 /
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
    // 专有属性名：静态表优先，未登记时取  注册表条目（自定义组件的形参/属性名表）。
    let mut own_names: Vec<String> = Vec::new();
    let mut is_param = false;
    if let Some(attrs) = catalog::find_attrs(main) {
        own_names = attrs.iter().map(|a| a.to_string()).collect();
    } else if let Some(e) = catalog::entry(tag)
        && e.source != catalog::CatalogSource::Builtin {
            own_names = e.attrs.clone();
            is_param = true;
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
            let kind = catalog::attr_kind(main, &c.name);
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

/// `Component {}` 定义块（A 通道模板本体）的**只读**属性行。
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

// =====  纯函数（文档撤销环 + 查找替换匹配计数，进 designer 门禁）=====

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

// =====  每文档独立编辑态（文本 / 光标 / 滚动 / 撤销环随标签走，进 designer 门禁）=====

/// 单个文档的独立编辑态：一个已打开标签对应一份，按绝对路径寻址（[`DocState::path`]）。
///
/// 为什么要它：编辑区曾是「带外共享一个 `Code`」——`open_file` 每次重读磁盘覆盖 `current_code_text`，
/// `sync_editor_tabs` 每次 `set_pages_from_data` 全量重注销毁各页 Code 实例，于是切走再切回
/// 未保存编辑、光标、滚动与该文档的撤销历史统统丢失。本结构把四者收归**文档所有**：
/// 文本/撤销环住这里（内存态即权威源，不再重读磁盘），光标/滚动作为「页实例被重建」时的回灌依据。
///
/// 同 [`SplitOpen`]：`FieldAccessor` derive 产 `FieldGettable`，经 list blanket impl 满足
/// `#[view_impl]` 对视图 `Vec<DocState>` 字段的 `ListItemData` 约束（本字段不绑任何数据组件，纯内部态）。
/// `scroll_y` 为 `f32` → 只 derive `PartialEq`（浮点不宜 `Eq`）。
#[derive(Clone, Debug, Default, PartialEq, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct DocState {
    /// 文档绝对路径（槽键；空串 = 未落盘的内置样例文档）
    #[key]
    pub path: String,
    /// 整文档文本（内存态权威源：未保存编辑在此留存，切回不被磁盘重读覆盖）
    pub text: String,
    ///  最近一次落盘（或首次打开读入）的基准文本：`text != saved_text` 即该文档「脏」
    /// （未保存编辑），驱动标签 `●` 前缀。仅 [`doc_resume`] 首次建槽与保存动作改写。
    pub saved_text: String,
    /// 语言键（rust/ui/toml/plain，与 `CodeLang::key()` 同口径）
    pub lang: String,
    /// 光标行（0 基，与 `Code::cursor_line` 同口径）
    pub cursor_line: usize,
    /// 光标列（0 基、按字符计，与 `Code::cursor_col` 同口径）
    pub cursor_col: usize,
    /// 纵向滚动偏移（与 `Code::scroll_y` 同口径；回灌时由 Code 按自身 `max_scroll` 夹取）
    pub scroll_y: f32,
    /// 该文档独立的编辑前快照栈（E2 环，随标签走、与他档互不串扰）
    pub undo: Vec<String>,
    /// 该文档独立的重做栈
    pub redo: Vec<String>,
    /// 该文档独立的合批时间戳（毫秒）
    pub undo_last_ms: u64,
}

/// 切回某文档时应呈现的编辑态（[`doc_resume`] 的出参）。
#[derive(Clone, Debug, PartialEq)]
struct DocResume {
    /// 要呈现的整文档文本（内存态或首次读盘结果）
    text: String,
    /// 要呈现的语言
    lang: String,
    /// 要回灌的光标 `(行, 列)`
    cursor: (usize, usize),
    /// 要回灌的滚动偏移
    scroll: f32,
    /// 是否首次建槽（true = 文本取自磁盘、尚无历史）
    fresh: bool,
}

/// 取（无槽则按 `lang` 建槽）某文档的编辑态。`lang` 非空时一并刷新（同名文件改扩展名的极端情况以现算为准）。
/// 纯函数，可单测。
fn doc_slot<'a>(states: &'a mut Vec<DocState>, path: &str, lang: &str) -> &'a mut DocState {
    if let Some(i) = states.iter().position(|s| s.path == path) {
        let s = &mut states[i];
        if !lang.is_empty() {
            s.lang = lang.to_string();
        }
        return s;
    }
    states.push(DocState { path: path.to_string(), lang: lang.to_string(), ..Default::default() });
    states.last_mut().expect("刚 push 必有末项")
}

/// 把编辑区现状回写进该文档的槽。`cursor`/`scroll` 传 `None` 表示「未知，不覆盖已存态」
/// （无头测试 / Code 尚未渲染时不破坏上一次记下的位置）。纯函数，可单测。
fn doc_stash(
    states: &mut Vec<DocState>,
    path: &str,
    lang: &str,
    text: &str,
    cursor: Option<(usize, usize)>,
    scroll: Option<f32>,
) {
    let s = doc_slot(states, path, lang);
    s.text = text.to_string();
    if let Some((l, c)) = cursor {
        s.cursor_line = l;
        s.cursor_col = c;
    }
    if let Some(y) = scroll {
        s.scroll_y = y;
    }
}

/// 切回某文档：有槽 → 用槽内**内存态**（磁盘重读被跳过，故未保存编辑不丢）；
/// 无槽 → 首次建槽并以 `disk_text()` 为初文。
/// 磁盘读取经闭包注入，故无头可测（测试里传哨兵闭包即可钉死「切回不重读」）。纯函数。
fn doc_resume(
    states: &mut Vec<DocState>,
    path: &str,
    lang: &str,
    disk_text: impl FnOnce() -> String,
) -> DocResume {
    let resumed = states.iter().find(|s| s.path == path).map(|s| DocResume {
        text: s.text.clone(),
        lang: lang.to_string(),
        cursor: (s.cursor_line, s.cursor_col),
        scroll: s.scroll_y,
        fresh: false,
    });
    if let Some(r) = resumed {
        // 顺带刷新槽内语言（文本/历史保持内存态，磁盘不重读）。
        doc_slot(states, path, lang);
        return r;
    }
    let text = disk_text();
    doc_stash(states, path, lang, &text, None, None);
    // 首次建槽：磁盘/样例初文即落盘基准，此刻非脏（后续编辑才转脏）。
    if let Some(s) = states.iter_mut().find(|s| s.path == path) {
        s.saved_text = text.clone();
    }
    DocResume { text, lang: lang.to_string(), cursor: (0, 0), scroll: 0.0, fresh: true }
}

/// 对某文档记一次键入：按时间合批入**该文档**的撤销环，并把新文本落槽；返回落槽后的文本。纯函数。
fn doc_apply_input(
    states: &mut Vec<DocState>,
    path: &str,
    lang: &str,
    now_ms: u64,
    new_text: &str,
) -> String {
    let s = doc_slot(states, path, lang);
    doc_edit_record(&mut s.undo, &mut s.redo, &mut s.undo_last_ms, now_ms, &s.text, UNDO_BATCH_MS);
    s.text = new_text.to_string();
    s.text.clone()
}

/// 对某文档起一个新撤销组（编程式整文档编辑：单替/全替）：压入编辑前态、清空该档 redo。纯函数。
fn doc_begin_edit(states: &mut Vec<DocState>, path: &str, lang: &str, before: &str) {
    let s = doc_slot(states, path, lang);
    s.undo.push(before.to_string());
    if s.undo.len() > UNDO_LIMIT {
        s.undo.remove(0);
    }
    s.redo.clear();
    s.undo_last_ms = 0;
}

/// 在某文档槽上撤销一步：返回回退后的整文档文本（该档无可撤销返 None，绝不借他档历史）。纯函数。
fn doc_slot_undo(states: &mut Vec<DocState>, path: &str, lang: &str, current: &str) -> Option<String> {
    let s = doc_slot(states, path, lang);
    let prev = doc_undo(&mut s.undo, &mut s.redo, current);
    if prev.is_some() {
        s.undo_last_ms = 0;
    }
    prev
}

/// 在某文档槽上重做一步。纯函数。
fn doc_slot_redo(states: &mut Vec<DocState>, path: &str, lang: &str, current: &str) -> Option<String> {
    let s = doc_slot(states, path, lang);
    let next = doc_redo(&mut s.undo, &mut s.redo, current);
    if next.is_some() {
        s.undo_last_ms = 0;
    }
    next
}

/// 把 `(行, 列)` 夹取到 `text` 的合法范围（行按行数、列按该行字符数），
/// 供页实例重建后回灌光标时防越界（撤销到更短文本后旧光标可能超界）。纯函数，可单测。
fn clamp_cursor(text: &str, line: usize, col: usize) -> (usize, usize) {
    let lines: Vec<&str> = text.split('\n').collect();
    let l = line.min(lines.len() - 1);
    (l, col.min(lines[l].chars().count()))
}

/// 计算 1 基行 `line1` 上 `needle` 的 UTF-8 字节选区 `(start, end, 0 基字符列)`。
/// 用 `split_inclusive('\n')` 累加真实行字节长，兼容 LF 与 CRLF（CRLF 每行 2 字节行尾，
/// 若按 `l.len()+1` 算会逐行少 1 字节、跳到靠后行时偏移退回前一行）。纯函数，可单测。
fn reveal_byte_range(text: &str, line1: usize, needle: Option<&str>) -> Option<(usize, usize, usize)> {
    let line0 = line1.saturating_sub(1);
    let ln = text.lines().nth(line0)?;
    let base: usize = text.split_inclusive('\n').take(line0).map(|l| l.len()).sum();
    let byte = needle.and_then(|n| ln.find(n)).unwrap_or(0);
    let mut b = base + byte;
    while b > 0 && !text.is_char_boundary(b) { b -= 1; }
    let mut e = base + byte + needle.map(|n| n.len()).unwrap_or(0);
    while e < text.len() && !text.is_char_boundary(e) { e += 1; }
    let col_in_line = text[..b].rfind('\n').map(|p| b - p - 1).unwrap_or(b);
    let col0 = text[..col_in_line].chars().count();
    Some((b, e.min(text.len()), col0))
}

///  该文档是否「脏」（有未保存编辑）：槽存在且内存文本与落盘基准不一致。纯函数，可单测。
fn doc_is_dirty(states: &[DocState], path: &str) -> bool {
    states.iter().find(|s| s.path == path).map(|s| s.text != s.saved_text).unwrap_or(false)
}

///  保存成功后把该文档槽的落盘基准刷新为当前内存文本（转非脏）。纯函数，可单测。
fn doc_mark_saved(states: &mut Vec<DocState>, path: &str, lang: &str, saved: &str) {
    let s = doc_slot(states, path, lang);
    s.saved_text = saved.to_string();
}

///  标签标题前缀：脏档加未保存圆点 `● `、固定标签加图钉 `📌 `（图钉在外、圆点在内）。
/// 纯函数，可单测。
fn tab_display(name: &str, dirty: bool, pinned: bool) -> String {
    let mut out = String::new();
    if pinned {
        out.push_str("📌 ");
    }
    if dirty {
        out.push_str("● ");
    }
    out.push_str(name);
    out
}

///  解析 `@cursorchange` 事件载荷 `"line:col"`（均 0 基）为 `(行, 列)`；
/// 无冒号/非数字则返 `None`。纯函数，可单测。
fn parse_cursor_payload(s: &str) -> Option<(usize, usize)> {
    let (l, c) = s.split_once(':')?;
    Some((l.trim().parse::<usize>().ok()?, c.trim().parse::<usize>().ok()?))
}

///  「关闭右侧」应移除的模型索引（升序）：`anchor` 之后所有**未固定**标签。纯函数，可单测。
fn indices_to_close_right(len: usize, anchor: usize, pinned: &[bool]) -> Vec<usize> {
    ((anchor + 1)..len).filter(|&i| !pinned.get(i).copied().unwrap_or(false)).collect()
}

///  「关闭其他」应移除的模型索引（升序）：除 `anchor` 外所有**未固定**标签。纯函数，可单测。
#[cfg(test)]
fn indices_to_close_others(len: usize, anchor: usize, pinned: &[bool]) -> Vec<usize> {
    (0..len).filter(|&i| i != anchor && !pinned.get(i).copied().unwrap_or(false)).collect()
}

///  预览标签复用位：找出可被新预览档**原地替换**的既有预览标签索引——
/// 即「处于预览态、未固定、且路径不同于待开文件」的首个标签。IDEA 语义：单击树短暂打开的
/// 预览标签只占一枚，再单击别的文件即复用替换该枚（不堆叠）。无候选返 `None`。纯函数，可单测。
fn preview_reuse_index(files: &[OpenFileItem], path: &str) -> Option<usize> {
    files.iter().position(|f| f.preview && !f.pinned && f.path != path)
}

///  面包屑分段：把（含 Windows 反斜杠的）文档路径拆成可点分段 `(显示名, 累计全路径)` 序列。
/// 目录段累计路径以原生分隔风格无关（统一 `/`），末段为文件名本身。空路径返空。纯函数，可单测。
fn breadcrumb_segments(path: &str) -> Vec<(String, String)> {
    let norm = path.replace('\\', "/");
    let mut out = Vec::new();
    let mut acc = String::new();
    for (i, seg) in norm.split('/').filter(|s| !s.is_empty()).enumerate() {
        if i > 0 {
            acc.push('/');
        }
        acc.push_str(seg);
        out.push((seg.to_string(), acc.clone()));
    }
    out
}

///  成员下拉：从源码文本粗提取「成员」名（Rust `fn`/`struct`/`enum`/`trait`/`impl`/`mod` 声明后的
/// 标识符，及 `.ui` DSL 顶层 `Type {` 的标签）。启发式、够用即可，不追求 AST 完备。纯函数，可单测。
fn code_members(text: &str) -> Vec<String> {
    const KW: &[&str] = &["fn", "struct", "enum", "trait", "mod", "type"];
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_start();
        // 去可见性/修饰前缀，取首个关键字后的标识符。
        let words: Vec<&str> = line.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
        if let Some(pos) = words.iter().position(|w| KW.contains(w))
            && let Some(name) = words.get(pos + 1) {
                if name.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false) && !out.iter().any(|s| s.as_str() == *name) {
                    out.push(name.to_string());
                }
                continue;
            }
        // `.ui` DSL：形如 `Button {` 的顶层标签。
        if let Some(idx) = line.find('{') {
            let head = line[..idx].trim_end();
            let mut it = head.split_whitespace();
            if let (Some(w), None) = (it.next(), it.next())
                && w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !out.iter().any(|s| s.as_str() == w) {
                    out.push(w.to_string());
                }
        }
    }
    out
}

///  跳转首个诊断：给定错误/警告行号集合（0 基），返回最小者（即首处问题）；空集返 `None`。
/// 纯函数，可单测。
fn first_diagnostic_line(lines: &[usize]) -> Option<usize> {
    lines.iter().copied().min()
}

/// 编辑器标签集合签名：已打开路径序 + 分屏存档 `(路径, 缘)` 序。
/// 签名不变 = 页集合与分屏形态都没变 → [`WorkbenchView::sync_editor_tabs`] 只改选中索引、
/// **不整表重注**（`set_pages_from_data` 会清空各页并销毁页内 `Code` 实例，连带丢文本/光标/滚动）。
/// 纯函数，可单测。
fn tabs_signature(files: &[OpenFileItem], splits: &[SplitOpen]) -> String {
    let mut sig = String::new();
    for f in files {
        sig.push_str(&f.path);
        sig.push('|');
    }
    sig.push('#');
    for sp in splits {
        sig.push_str(&sp.path);
        sig.push_str(&format!("{:?}", sp.zone));
        sig.push(';');
    }
    sig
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

// =====  命令面板（动作清单 + 关键字过滤纯函数，进 designer 门禁）=====

/// 命令面板全量动作清单：每项 `id` 对应 [`WorkbenchView::run_command`] 的一个分发臂，
/// 复用既有回调语义（切模式 / 打开工程 / 保存 / 构建·运行·停止 / 查找）。顺序即面板默认展示序。
/// 动作 `name` 携快捷键提示，与菜单/工具条同等入口保持一致。
fn all_commands() -> Vec<CommandItem> {
    [
        CommandItem::new("mode_editor", "编辑器 · 源码文本面"),
        CommandItem::new("mode_designer", "设计模式（Ctrl+D）· 画布所见即所得"),
        CommandItem::new("mode_wizard", "新建项目向导"),
        CommandItem::new("go_home", "返回首页（Ctrl+H）"),
        CommandItem::new("file_open_project", "打开工程…（原生目录选择器）"),
        CommandItem::new("file_save", "保存（Ctrl+S）· 当前文档写回磁盘"),
        CommandItem::new("build", "构建项目（Ctrl+B）· 打包→安装→启动"),
        CommandItem::new("run", "运行（Ctrl+R）· 安装→启动"),
        CommandItem::new("stop", "停止 · 取消运行中的流水线"),
        CommandItem::new("find", "查找 / 替换（Ctrl+F）"),
        CommandItem::new("extract_i18n", "抽取待译串（i18n）· 扫描工程全部 .ui"),
    ]
    .into_iter()
    .collect()
}

/// 命令面板按关键字过滤：去首尾空白、大小写不敏感，命中展示名**或**动作键；
/// 空关键字 = 全表；保持 [`all_commands`] 原顺序不重排。纯函数，可单测。
fn filter_commands(all: &[CommandItem], query: &str) -> Vec<CommandItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return all.to_vec();
    }
    all.iter()
        .filter(|c| c.name.to_lowercase().contains(&q) || c.id.to_lowercase().contains(&q))
        .cloned()
        .collect()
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
    /// 当前构建套件摘要（`{{kit_text}}`，真实探测 rustc/cargo）
    pub kit_text: String,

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
    ///  状态栏光标行列（`{{status_cursor}}`，随 Code `@cursorchange` 实时更新为「行 N · 列 M」1 基）
    pub status_cursor: String,
    /// 编辑器页当前文档文本（`{{current_code_text}}` 绑定到 Code.text；初始为内置 Rust 样例）
    pub current_code_text: String,
    /// 编辑器页当前文档语言（`{{current_code_lang}}` 绑定到 Code.language：rust/ui/toml/plain）
    pub current_code_lang: String,
    /// 当前打开文档路径（空 = 仅内置样例未打开真实文件；状态栏/标题回显用）
    pub current_file_path: String,
    ///  面包屑横排文本（`{{breadcrumb_text}}`，绑定编辑器顶栏可点 Label）：
    /// 当前路径按分隔符分段以 ` › ` 连接；折叠态只留尾 3 短段并加 `… › ` 前缀，点 Label 切换。
    /// 横排降为文本是因框架无 data 驱动横向排布容器（布局子项仅 DSL 静态声明），走查后定案的回退方案。
    pub breadcrumb_text: String,
    ///  面包屑折叠位（点 Label 在 全路径/尾三短段 间切换；不绑定，纯内部态）。
    pub breadcrumb_expanded: bool,
    ///  成员下拉选项（`{{member_options}}`，绑定面包屑尾端 Select；数据 = 当前文档提取的
    /// 成员名，label=value=成员名，`@change` 跳转其首次出现行）。随活动文档文本刷新。
    pub member_options: Vec<MemberOption>,
    ///  编辑器软换行开关（`word_wrap: {{code_word_wrap}}` 声明式绑定 Code，视图为权威源；
    /// 「视图→切换自动换行」翻转本字段即经绑定重放推达当前页 Code 实例，跨标签统一）。
    pub code_word_wrap: bool,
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

    // ===== 以下为工程视图Include 引用图绑定字段 =====
    /// 当前 `.ui` 文档的 Include 引用关系行（`{{include_refs}}` 绑定到左栏「引用」Tree.data）；
    /// 每行 `#[key] id` = 相关片段绝对路径（点击复用 `click_tree_item` 跳转打开），`name` = 方向化描述文本。
    /// 非 `.ui` 文档 / 未打开文件时为空。
    pub include_refs: Vec<ProjectNode>,
    /// 引用图摘要文本（`{{include_ref_text}}`）：正被 N 处引用 / 引用 M 个片段 的一句话提示。
    pub include_ref_text: String,

    // ===== 编辑工作台细节（对齐原型 `outTabs` 页签切换 / 项目树双击 / toast 通知）=====
    /// 输出面板当前页签：0=问题 1=编译输出 2=应用程序输出（仅视图内部读写）。
    pub out_tab: usize,
    /// 三个页签按钮文案（选中态加 `● ` 前缀 + 诊断计数徽章，`Button.text` 运行期绑定）。
    pub out_tab_issues_text: String,
    pub out_tab_build_text: String,
    pub out_tab_app_text: String,
    /// 三个页签按钮底色（选中态蓝底，未选中与面板同色以融为一条）。
    pub out_tab_issues_bg: String,
    pub out_tab_build_bg: String,
    pub out_tab_app_bg: String,
    /// 输出面板正文色（`{{output_color}}`，随页签切换：诊断/构建/运行各配一色）。
    pub output_color: String,
    /// 页签条右端一句话提示（`{{out_tab_hint}}`）。
    pub out_tab_hint: String,
    /// 「编译输出」页签正文：`push_output` / 流水线日志的真实累加区（切页不丢，保留最近 200 行）。
    pub out_build: String,
    /// 「问题」页签正文（诊断行，数据模拟对齐原型）。
    pub out_issues: String,
    /// 「应用程序输出」页签正文（运行期日志，数据模拟）。
    pub out_app: String,
    /// 「调试」页签正文（本机调试器探测 + 断点列表 + 真实调试命令）。
    pub out_debug: String,
    /// 输出正文滚动锁定：锁定后冻结当前显示内容，新输出继续累加到 `out_build`，
    /// 便于在 IDEA 风格控制台里稳定框选复制（点「滚动锁定」恢复自动跟随）。
    pub console_scroll_lock: bool,
    /// 锁定时冻结的正文快照（解锁即清空）。
    pub out_build_locked: String,
    /// 「滚动锁定」按钮文案与底色（选中态高亮）。
    pub scroll_lock_text: String,
    pub scroll_lock_bg: String,
    /// 第 4 个工具窗页签「调试」的文案与底色。
    pub out_tab_debug_text: String,
    pub out_tab_debug_bg: String,

    /// 双击判定：上次点击的项目树文件路径（框架 `Tree` 无 doubleclick 事件，应用层合成）。
    pub last_click_path: String,
    /// 双击判定：上次点击的毫秒时间戳（同一路径 500ms 内二次点击视为双击）。
    pub last_click_ms: u64,
    /// 标签条右键命中的标签索引（`on_tab_context` 暂存，供 `on_tab_menu_select` 定位关闭目标；
    /// `usize::MAX` = 未命中任何标签）。分屏态下为**主栏条带索引**，经
    /// [`main_strip_model_indices`](Self::main_strip_model_indices) 折算回模型索引后消费。
    pub context_tab_index: usize,

    ///  预览标签置位：`click_tree_item` 单击（非双击）文件时置 `true`，`open_file` 消费后
    /// 复位。为 `true` 时该次打开以预览态入条（复用既有预览标签、不堆叠）；其余打开入口
    /// （命令面板 / 面包屑 / 引用跳转 / 关标签切换等）恒 `false` → 永久标签（零回归）。
    pub pending_preview: bool,

    /// 断点同步指纹（当前文件 + 持久化断点列表）；变化时把红点回注到当前页 Code 实例。
    pub bp_sync_sig: String,

    ///  编辑器分屏副栏存档：(模型路径, 当时生效的分屏缘)。`sync_editor_tabs` 每次全量
    /// 重注页后按其重放 `move_tab_to_split`（切标签 / 整树重建不丢分屏形态）；副栏 × 合回
    /// （经 `@change` 上抛）、关闭标签与「拖到标签条/中区普通打开」均把该路径移出存档。
    pub split_opens: Vec<SplitOpen>,

    // =====  文档级撤销/重做 +  每文档独立编辑态（文本/光标/滚动/撤销环随标签走）=====
    /// 每个已打开文档一份独立编辑态（按 `path` 寻址，见 [`DocState`]）：`current_code_text`/
    /// `current_code_lang` 只是**当前活动文档**的投影，各档历史与位置在此归档。
    pub doc_states: Vec<DocState>,
    /// 上一次同步到 `editor_tabs` 的标签集合签名（见 [`tabs_signature`]）：签名未变则
    /// `sync_editor_tabs` 短路只改选中索引，不整表重注（重注会销毁页内 `Code` 实例、连带丢态）。
    pub editor_tabs_sig: String,

    // =====  查找/替换浮条（FloatLayout，Ctrl+F 唤起 / Esc 收起）=====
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

    // =====  命令面板浮层（FloatLayout，Ctrl+K 唤起 / Esc 收起 / 回车执行首项）=====
    /// 命令面板是否可见（`{{command_visible}}` 绑定 FloatLayout.visible，框架按跃变注册/注销 Overlay）。
    pub command_visible: bool,
    /// 命令过滤关键字（Input `@input` 实时存值；**不绑 value**，避免回调后旧文本推回盖掉刚敲字符）。
    pub command_query: String,
    /// 当前过滤后的动作行（`{{commands}}` 绑定 List.data；点行 `@click` 携 `#[key] id` 分发执行）。
    pub commands: Vec<CommandItem>,
    /// 面板底部计数提示（`{{command_query_hint}}`，随过滤实时反映「共 N 条 / 无匹配」）。
    pub command_query_hint: String,

    // =====  主题驱动语义色（设置对话框可切换 light/gray/dark_gray，整屏跟随）=====
    // DSL 不支持颜色属性引用主题，故主要表面/文字色经这些 String 绑定字段单源换发
    // （先例：`output_color` / `out_tab_*_bg`）。取值由 `refresh_theme_colors` 从全局
    // Theme 映射：背景/表面/表面文字/文字三级（按深浅主题自适应）/强调/次级按钮底。
    /// 整体窗口背景（Theme.background_color）
    pub c_bg: String,
    /// 面板/卡片表面（Theme.surface_color）
    pub c_panel: String,
    /// 次级表面：页签条/输入暂存/浮层（面板色向背景/文字各混合而成）
    pub c_panel2: String,
    /// 三级表面：小按钮底（向文字方向加深/减淡）
    pub c_panel3: String,
    /// 边框/分隔条（Theme.border_color）
    pub c_border: String,
    /// 浮层描边（向背景方向收一点）
    pub c_border2: String,
    /// 主文字（Theme.on_surface_color）
    pub c_text: String,
    /// 次要文字（主文字与背景 62/38 混合）
    pub c_text_muted: String,
    /// 弱化文字（主文字与背景 36/64 混合，hint 级）
    pub c_text_dim: String,
    /// 强调色（Theme.primary_color，标题/状态栏模式/主按钮）
    pub c_accent: String,
    /// 强调色上的文字（Theme.on_primary_color，主按钮前景）
    pub c_on_accent: String,
    /// 设置对话框当前主题回显（`{{theme_text}}`）
    pub theme_text: String,
    /// 护眼色板三态状态色（`{{c_success}}` / `{{c_warn}}` / `{{c_error}}`）
    pub c_success: String,
    pub c_warn: String,
    pub c_error: String,
    /// IDEA 风格按钮层级（由 `theme_colors::current()` 统一派生，5 套护眼主题一致）：
    /// 次级按钮底 / 次级按钮悬停 / 主按钮悬停 / 危险按钮底 / 危险按钮悬停 / 控制台底色。
    pub c_btn: String,
    pub c_btn_hover: String,
    pub c_accent_hover: String,
    pub c_danger: String,
    pub c_danger_hover: String,
    pub c_console: String,
    pub c_tab_on: String,
    pub c_tab_off: String,
    /// 共享文档权威源历史摘要（`{{doc_history_hint}}`）
    pub doc_history_hint: String,

    // ===== 布局代码生成 & UI ↔ Rust 回调关联 =====
    /// 组件箱过滤关键字（Input `@input` 存值，不绑 value 防止回调重放盖输入）
    pub palette_query: String,
    /// 组件箱行（`{{design_palette}}` 绑定左侧 List.data）
    pub design_palette: Vec<PaletteRow>,
    /// 最近一次点选的组件箱行索引（菜单「插入选中组件」复用）
    pub selected_palette_index: usize,
    /// 当前 `.ui` 的事件绑定 ↔ Rust 回调行（`{{callbacks}}` 绑定右侧 Tree.data）
    pub callbacks: Vec<CallbackRow>,
    /// 回调关联摘要（`{{callback_hint}}`）
    pub callback_hint: String,
    /// 生成布局文件时的默认文件名（`assets/ui/untitled.ui`）
    pub layout_name_input: String,
    /// 跨文档跳转后需在帧末（重放/重建落定后）重放几次的定位请求（1 基行号, 高亮串, 剩余次数）。
    #[state]
    pub pending_reveal: Option<(usize, Option<String>, u8)>,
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
    /// 滚动锁定时只更新缓冲、不改写 `output_text`，避免冲掉用户框选。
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
        if !self.console_scroll_lock {
            self.sync_output();
        }
    }

    /// 把当前页签的正文 / 正文色 / 提示投影到 `output_text` 等绑定字段，并刷新页签选中态。
    /// 页签切换与日志追加共用；TextArea 只在文本**确实变化**时重排并贴底，从源头消除
    /// 旧版 ScrollView+Label 每帧整体重测造成的运行界面刷新抖动。
    fn sync_output(&mut self) {
        let (text, color, hint) = match self.out_tab {
            0 => (self.out_issues.clone(), OUT_COLOR_ISSUES, "诊断快照 · 双击 .ui 进设计模式"),
            1 => {
                let hint = if self.console_scroll_lock {
                    "滚动锁定 · 可框选复制"
                } else if runner::has_active_session() || pipeline::is_running() {
                    "运行中 · 自动跟随"
                } else {
                    "cargo / 流水线实时日志"
                };
                let body = if self.console_scroll_lock {
                    self.out_build_locked.clone()
                } else {
                    self.out_build.clone()
                };
                (body, OUT_COLOR_BUILD, hint)
            }
            2 => (self.out_app.clone(), OUT_COLOR_APP, "应用运行期日志（数据模拟）"),
            _ => (self.out_debug.clone(), OUT_COLOR_BUILD, "调试器探测 · 断点 · 启动"),
        };
        if self.output_text != text {
            self.output_text = text;
        }
        if self.output_color != color {
            self.output_color = color.to_string();
        }
        if self.out_tab_hint != hint {
            self.out_tab_hint = hint.to_string();
        }
        self.refresh_out_tabs();
        // 输出文本/页签绑定重放可能重建 Tab 页 Code 实例（调试会话逐帧回投时尤其频繁），
        // 重建后按持久化断点重灌行号槽红点，避免断点仍生效但红点消失。
        self.sync_editor_breakpoints();
    }

    /// 刷新四个页签按钮的文案与底色（选中态加 `● ` 前缀 + 强调底；诊断页带条数徽章）。
    fn refresh_out_tabs(&mut self) {
        let cur = self.out_tab;
        let issues = self.out_issues.lines().count();
        let bps = crate::debugger::list().len();
        self.out_tab_issues_text = tab_label(0, cur, &format!("问题 · {issues}"));
        self.out_tab_build_text = tab_label(1, cur, "编译输出");
        self.out_tab_app_text = tab_label(2, cur, "应用输出");
        self.out_tab_debug_text = tab_label(3, cur, &format!("调试 · {bps}"));
        let (on, off) = (self.c_tab_on.as_str(), self.c_tab_off.as_str());
        self.out_tab_issues_bg = tab_bg(0, cur, on, off).to_string();
        self.out_tab_build_bg = tab_bg(1, cur, on, off).to_string();
        self.out_tab_app_bg = tab_bg(2, cur, on, off).to_string();
        self.out_tab_debug_bg = tab_bg(3, cur, on, off).to_string();
        self.scroll_lock_text = if self.console_scroll_lock { "滚动锁定 ●" } else { "滚动锁定" }.to_string();
        self.scroll_lock_bg = if self.console_scroll_lock { self.c_accent.clone() } else { self.c_btn.clone() };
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

    /// 颜色 → `#rrggbb` 文本（DSL 颜色属性运行期绑定的统一载体格式）。
    fn hex(c: &Color) -> String {
        format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue)
    }

    /// 两色按权重混合（`wa` 为 `a` 的占比），用于从主题基色派生次级表面/文字层级。
    fn mix(a: &Color, b: &Color, wa: f32) -> Color {
        let w = wa.clamp(0.0, 1.0);
        let m = |x: u8, y: u8| (x as f32 * w + y as f32 * (1.0 - w)).round() as u8;
        Color::rgb(m(a.red, b.red), m(a.green, b.green), m(a.blue, b.blue))
    }

    /// 从全局 Theme 重算整屏语义色（`{{c_*}}` 绑定单源）与设置对话框的主题回显。
    /// 启动 `on_create` 与主题切换回调共用；切换后需另发一次全量重绘让容器按新色重建。
    fn refresh_theme_colors(&mut self) {
        let t = get_theme();
        let u = crate::theme_colors::current();
        // 文字层级按主题明暗自适应：深色主题文字要“变暗分级”，浅色主题反之“变亮分级”。
        let dark = crate::theme_colors::is_dark_theme(&t);
        let c_border2 = if dark {
            Self::mix(&t.border_color, &t.background_color, 0.50)
        } else {
            Self::mix(&t.border_color, &t.background_color, 0.30)
        };
        self.c_bg = u.bg.clone();
        self.c_panel = u.panel.clone();
        self.c_panel2 = u.panel2.clone();
        self.c_panel3 = u.panel3.clone();
        self.c_border = u.border.clone();
        self.c_border2 = Self::hex(&c_border2);
        self.c_text = u.text.clone();
        self.c_text_muted = u.muted.clone();
        self.c_text_dim = Self::hex(&Self::mix(&t.on_surface_color, &t.background_color, 0.36));
        self.c_accent = u.accent.clone();
        self.c_on_accent = u.on_accent.clone();
        self.c_btn = u.btn.clone();
        self.c_btn_hover = u.btn_hover.clone();
        self.c_accent_hover = u.accent_hover.clone();
        self.c_danger = u.danger.clone();
        self.c_danger_hover = u.danger_hover.clone();
        self.c_console = u.console.clone();
        self.c_tab_on = u.tab_on.clone();
        self.c_tab_off = u.tab_off.clone();
        let active = current_theme_name();
        let skin = crate::theme_skins::current();
        self.theme_text = if skin == active {
            crate::theme_skins::display_name(skin)
        } else {
            active
        };
        let (ok, warn, err) = crate::theme_skins::status_colors(skin);
        self.c_success = ok.to_string();
        self.c_warn = warn.to_string();
        self.c_error = err.to_string();
    }

    /// 刷新共享文档权威源的历史提示（打开/编辑/保存/撤销重做后调用）。
    fn refresh_doc_history_hint(&mut self) {
        self.doc_history_hint = match crate::docstore::active_path() {
            Some(p) => crate::docstore::history_summary(&p),
            None => "共享文档：未打开".to_string(),
        };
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
        let root = project::get_current_project_root()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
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

    // =====  每文档独立编辑态的视图侧接线（槽 = `doc_states`，按 `current_file_path` 寻址）=====

    /// 当前活动文档的寻址键 `(路径, 语言)`；路径为空 = 未落盘的内置样例文档（自成一份槽，历史照样可用）。
    fn active_doc_key(&self) -> (String, String) {
        (self.current_file_path.clone(), self.current_code_lang.clone())
    }

    /// 读编辑器 live `Code`（页内 `id: "editor_code"`）的 `(文本, 光标行, 光标列, 滚动)`；
    /// 无头测试 / 尚未渲染时返 `None`（`with_widget_by_id` 未命中即安全空转，不 panic）。
    fn live_code_state() -> Option<(String, usize, usize, f32)> {
        let mut out = None;
        global_api::with_widget_by_id::<Code, _>("editor_code", |code| {
            out = Some((code.text.clone(), code.cursor_line, code.cursor_col, code.scroll_y));
        });
        out
    }

    /// 整文档文本的唯一写入口：同时落 `current_code_text`（绑定投影）与**当前文档槽**（内存权威源）。
    /// 任何改文本的路径（键入 / 撤销重做 / 替换 / 设计器写回）都必须经此，否则槽与投影背离，
    /// 切走再切回就会用旧槽文本覆盖刚写入的内容。
    fn sync_active_text(&mut self, text: String) {
        let (path, lang) = self.active_doc_key();
        doc_slot(&mut self.doc_states, &path, &lang).text = text.clone();
        self.current_code_text = text;
    }

    /// 把 live `Code` 的光标/滚动记进当前文档槽（文本走 `sync_active_text` 的既有值）。
    /// **只在「live 页必属当前文档」的时机调用**（如 `@input` 键入回调、查找定位回调）——
    /// 标签已切走后才调会把新页的位置写进旧档槽位，故 `open_file` 内不得调它。
    fn stash_live_cursor(&mut self) {
        let live = Self::live_code_state();
        let (path, lang) = self.active_doc_key();
        let text = self.current_code_text.clone();
        match live {
            Some((_, line, col, scroll)) => {
                doc_stash(&mut self.doc_states, &path, &lang, &text, Some((line, col)), Some(scroll))
            }
            None => doc_stash(&mut self.doc_states, &path, &lang, &text, None, None),
        }
    }

    /// 把当前文档槽的编辑态回灌 live `Code`。
    /// 文本恒同步（相同则 `Code::set_text` 自身为 no-op，不扰光标）；**光标/滚动仅在 live 实例
    /// 文本与槽不一致时**才复位——那个条件是「页实例被重建 / 首次创建、原生位置已丢」的信号；
    /// 页实例还活着（切走再切回的常态）时让它自己的原生光标/滚动胜出，比槽里上次记的近似值更准。
    fn apply_live_doc(&mut self) {
        let path = self.current_file_path.clone();
        let Some(slot) = self.doc_states.iter().find(|s| s.path == path).cloned() else {
            return;
        };
        let Some(live) = Self::live_code_state() else {
            return;
        };
        let rebuilt = live.0 != slot.text;
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.set_text(&slot.text);
            if !rebuilt {
                return;
            }
            let (l, c) = clamp_cursor(&slot.text, slot.cursor_line, slot.cursor_col);
            code.cursor_line = l;
            code.cursor_col = c;
            code.current_line = l;
            // 滚动交组件自身按 `max_scroll` 夹取（高度要渲染期才知，直接写字段会越界画空白）。
            code.scroll_y = slot.scroll_y;
            code.scroll_by(0.0);
        });
    }

    ///  据当前文档路径与文本刷新面包屑横排文本与成员下拉选项（非破坏性，只写投影字段）。
    fn refresh_breadcrumb(&mut self) {
        self.breadcrumb_text = render_breadcrumb(&breadcrumb_segments(&self.current_file_path), self.breadcrumb_expanded);
        self.member_options = member_options_of(code_members(&self.current_code_text));
    }

    ///  把光标/滚动定位到 `needle` 首次出现的行（成员跳转 / 跳首个问题共用）。
    /// 无头（页未渲染）时 `with_widget_by_id` 安全空转。
    fn reveal_first_occurrence(&mut self, needle: &str) {
        if needle.is_empty() {
            return;
        }
        let text = self.current_code_text.clone();
        let Some(l) = text.lines().position(|ln| ln.contains(needle)) else { return };
        let byte = text.lines().nth(l).and_then(|s| s.find(needle)).unwrap_or(0);
        let col = text.lines().nth(l).map(|s| s[..byte].chars().count()).unwrap_or(0);
        self.status_cursor = format!("行 {} · 列 {}", l + 1, col + 1);
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.cursor_line = l;
            code.cursor_col = col;
            code.current_line = l;
            code.reveal_cursor();
        });
    }

    /// 打开一个文件到编辑器：取该文档编辑态（有槽用内存态、首次才读盘）→ 设语言 → 追加到已打开列表
    /// 切到编辑器模式 → 同步标签条 → 把槽内光标/滚动回灌 live `Code`。
    fn open_file(&mut self, path: &str) {
        // 空路径 = 内置样例文档（`welcome.rs` 虚拟标签，on_create 播种）——
        // 不读盘、不落盘，编辑态仍走空串键槽；语言固定 rust（样例即 Rust 源码）。
        let is_sample = path.is_empty();
        // 同文档重复打开（切标签 / 双击第二击）不弹 toast，避免噪声；原型仅在真换文档时提示。
        let changed = self.current_file_path != path;
        // 编辑态归文档所有——已有槽即以其内存态呈现（**不重读磁盘**，未保存编辑不丢），
        // 首次打开才读盘建槽。此处切勿 stash live Code：`@change` 到达时页已切到新文档，
        // live 实例是**新档**的 Code，stash 会把新档的光标/滚动错记进旧档槽。
        let name = if is_sample { SAMPLE_TAB_TITLE.to_string() } else { project::file_name_of(path) };
        let lang = if is_sample { "rust".to_string() } else { CodeLang::from_path(path).key().to_string() };
        let resume = doc_resume(&mut self.doc_states, path, &lang, || {
            if is_sample { CODE_SAMPLE_RUST.to_string() } else {
                crate::docstore::read_or_load(path).unwrap_or_else(|_| file_util::read_text_file(path))
            }
        });
        if !is_sample {
            crate::docstore::set_text(path, resume.text.clone());
        }
        self.refresh_doc_history_hint();
        self.current_code_text = resume.text;
        self.current_code_lang = resume.lang;
        self.current_file_path = path.to_string();
        // 据新文档路径/文本刷新面包屑分段与成员下拉。
        self.refresh_breadcrumb();
        // 换档后光标复位到该档槽位置（1 基显示）。
        {
            let (l, c) = {
                let s = self.doc_states.iter().find(|s| s.path == path);
                (s.map(|s| s.cursor_line).unwrap_or(0), s.map(|s| s.cursor_col).unwrap_or(0))
            };
            self.status_cursor = format!("行 {} · 列 {}", l + 1, c + 1);
        }
        // 入条：预览态（单击）复用既有预览标签原地替换、不堆叠；永久态（非单击）
        // 若命中已存在的预览标签则提升为永久，否则追加。`pending_preview` 消费即复位。
        let as_preview = std::mem::take(&mut self.pending_preview);
        if as_preview {
            if let Some(i) = preview_reuse_index(&self.open_files, path) {
                let old = self.open_files[i].path.clone();
                if old != path {
                    self.doc_states.retain(|s| s.path != old);
                }
                self.open_files[i] = OpenFileItem { preview: true, ..OpenFileItem::new(&name, path) };
            } else if !self.open_files.iter().any(|f| f.path == path) {
                self.open_files.push(OpenFileItem { preview: true, ..OpenFileItem::new(&name, path) });
            }
        } else if let Some(f) = self.open_files.iter_mut().find(|f| f.path == path) {
            f.preview = false; // 预览标签被再次「正式打开」→ 提升为永久
        } else if !self.open_files.iter().any(|f| f.path == path) {
            self.open_files.push(OpenFileItem::new(&name, path));
        }
        // 换文档复位查找定位（命中下标属旧文档，不复位会指向错处/越界）。
        if changed {
            self.find_pos = usize::MAX;
        }
        self.push_output(&format!("已打开：{}", name));
        self.status_label = if is_sample { format!("当前：{}（内置样例，不落盘）", name) } else { format!("已打开 {}", path) };
        if changed {
            global_api::notification("编辑器", &format!("已打开 {}", name), MessageType::Info, 1800);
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
            self.rebuild_callbacks();
        }
        // D2：据 Include 引用图为当前文档刷新「引用关系」行（非 `.ui` 自动清空）。
        self.refresh_include_refs();
        // 同步顶部标签条：据 open_files 重建动态页并高亮当前文档（框架会保证整树重建后不丢）。
        self.sync_editor_tabs();
        // 标签集合变更会使页实例重建（`Code` 原生光标/滚动随之消失）→ 据槽回灌一次。
        self.apply_live_doc();
        // 断点红点按文件持久化：打开/切换文档后同步当前文件断点到行号槽。
        self.bp_sync_sig.clear();
        self.sync_editor_breakpoints();
    }

    /// 把当前文件的持久化断点行同步到编辑器行号槽（1 基 → 0 基）。
    fn sync_editor_breakpoints(&self) {
        let file = self.current_file_path.clone();
        let lines: Vec<usize> = if file.trim().is_empty() {
            Vec::new()
        } else {
            let target = file.replace('\\', "/").to_lowercase();
            crate::debugger::list()
                .into_iter()
                .filter(|bp| bp.file.to_lowercase() == target)
                .map(|bp| bp.line.saturating_sub(1))
                .collect()
        };
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.set_breakpoints(lines.iter().copied());
        });
    }

    /// 把 `open_files` 同步为编辑器容器 Tab（`editor_tabs`）的动态页，并高亮当前文档。
    /// 经 `set_pages_from_data` 命令式注入 → 框架置 `is_data_driven` 位，使整树重建（resize /
    /// 切 `.ui` 文件引发的宽度重排）后标签页与选中索引自动回注、不丢失。
    /// `type_key="code"` 引用 main.ui 里的命名模板 `TabTemplate { name: "code" Code… }`，
    /// 每页自带一个编辑区 Code 实例（空 `vars` 保留 `{{…}}` 占位，文本/语言经绑定穿透回写当前页）。
    /// **标签集合签名未变则短路**——只改选中索引、不重注页。全量重注会清空各页并销毁
    /// 页内 `Code` 实例，使切标签连带丢掉该页的原生文本/光标/滚动（重注后由 [`apply_live_doc`](Self::apply_live_doc)
    /// 依槽态重建，故重注仍安全，但能免则免）。
    fn sync_editor_tabs(&mut self) {
        // 标签集合签名在「路径 + 分屏」之外再叠加**脏态与固定态**——脏/固定跃变
        // 需重注以刷新标题 `●`/`📌` 前缀（普通连续输入只改文本、不改脏态，故仍短路，不扰光标）。
        let mut sig = tabs_signature(&self.open_files, &self.split_opens);
        for f in &self.open_files {
            sig.push_str(if doc_is_dirty(&self.doc_states, &f.path) { "*" } else { "-" });
            sig.push_str(if f.pinned { "P" } else { "-" });
        }
        let sel = self
            .open_files
            .iter()
            .position(|f| f.path == self.current_file_path)
            .unwrap_or(0);
        if sig == self.editor_tabs_sig {
            // 页集合与分屏形态都没变：按主栏条带索引改选中即可（当前文档在副栏时不强改主栏选中）。
            let strip_pick = self
                .main_strip_model_indices()
                .iter()
                .position(|&i| self.open_files.get(i).map(|f| f.path == self.current_file_path).unwrap_or(false));
            global_api::with_tab_by_id("editor_tabs", move |tab| {
                if let Some(i) = strip_pick {
                    let n = tab.get_page_count();
                    if n > 0 {
                        tab.selected_index = i.min(n - 1);
                    }
                }
            });
            return;
        }
        self.editor_tabs_sig = sig;
        // 显示标题（含 `●`/`📌` 前缀）：注入的 pages 标题与分屏重放/选中反查须同口径，
        // 故在闭包外据 open_files 预计算**归属 path → 显示标题**的映射（避免闭包捕获 `&self`）。
        let display_title = |name: &str, path: &str, pinned: bool| -> String {
            tab_display(name, doc_is_dirty(&self.doc_states, path), pinned)
        };
        let pages: Vec<TabDynamicPage> = self
            .open_files
            .iter()
            .map(|f| TabDynamicPage {
                title: display_title(&f.name, &f.path, f.pinned),
                type_key: "code".to_string(),
                vars: Default::default(),
            })
            .collect();
        // 预计算分屏存档的显示标题（按 path 反查 open_files 项），供重放反查主栏索引。
        let split_titles: Vec<(String, _)> = self
            .split_opens
            .iter()
            .map(|so| {
                let title = self
                    .open_files
                    .iter()
                    .find(|f| f.path == so.path)
                    .map(|f| display_title(&f.name, &f.path, f.pinned))
                    .unwrap_or_else(|| project::file_name_of(&so.path));
                (title, so.zone)
            })
            .collect();
        let cur_title = if self.current_file_path.is_empty() {
            None
        } else {
            Some(
                self.open_files
                    .iter()
                    .find(|f| f.path == self.current_file_path)
                    .map(|f| display_title(&f.name, &f.path, f.pinned))
                    .unwrap_or_else(|| project::file_name_of(&self.current_file_path)),
            )
        };
        global_api::with_tab_by_id("editor_tabs", move |tab| {
            tab.set_pages_from_data(pages.clone());
            // 分屏重放：全量重注后按存档 (路径, 缘) 的标题反查主栏索引并入副栏，
            // 使切标签 / 双击树 / 整树重建都不丢分屏形态（门禁：page_index_of_title_supports_split_replay）。
            for (title, zone) in &split_titles {
                if let Some(i) = tab.page_index_of_title(title) {
                    tab.move_tab_to_split(i, *zone);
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

    ///  主栏可见标签对应的模型索引序列（`open_files` 去掉存档在副栏的文档，保序）。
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
    /// 入参为**主栏条带索引**（分屏态下副栏页不在条带），经 `main_strip_model_indices` 折算回模型。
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
        // 标签即文档态的所有者——关标签即弃该档槽（文本/光标/撤销环一并释放，重开按磁盘重建）。
        self.doc_states.retain(|s| s.path != closed_path);
        self.sync_editor_tabs();
        if self.current_file_path == closed_path {
            if self.open_files.is_empty() {
                self.current_file_path = String::new();
                // 经 `sync_active_text` 而非直写投影：同步把空串键槽清空，防残留样例文本回灌覆盖。
                self.sync_active_text(String::new());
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

    ///  「关闭右侧」/「关闭其他」批量关闭：给定待关的**模型索引**集合，按降序逐一从
    /// `open_files` 移除并同步剪除其分屏存档与文档槽，最后同步标签条；若当前文档在其中则切相邻或清空。
    fn close_by_model_indices(&mut self, model_indices: &[usize]) {
        if model_indices.is_empty() {
            self.status_label = "没有可关闭的标签".to_string();
            return;
        }
        // 收集被关路径（供剪除分屏/槽/判定当前档是否被波及），去重降序删除。
        let mut paths: Vec<String> = Vec::new();
        let mut idxs: Vec<usize> = model_indices.to_vec();
        idxs.sort_unstable();
        idxs.dedup();
        for i in idxs.iter().rev() {
            if *i < self.open_files.len() {
                paths.push(self.open_files[*i].path.clone());
                self.open_files.remove(*i);
            }
        }
        for p in &paths {
            self.split_opens.retain(|s| s.path != *p);
            self.doc_states.retain(|s| s.path != *p);
        }
        self.sync_editor_tabs();
        // 当前文档被关：切到末位或清空。
        if paths.iter().any(|p| p.as_str() == self.current_file_path.as_str()) {
            if let Some(next) = self.open_files.last() {
                let p = next.path.clone();
                self.open_file(&p);
            } else {
                self.current_file_path = String::new();
                self.sync_active_text(String::new());
                self.current_code_lang = "plain".to_string();
                self.status_cursor = "行 1 · 列 1".to_string();
                self.refresh_breadcrumb();
            }
        }
        self.status_label = format!("已关闭 {} 个标签", paths.len());
    }

    /// 把指定文档从编辑器标签条**拆出**为一个独立顶层窗口。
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
        // 工作台不再持有该档编辑态（独立窗自成一份，见 `DetachedEditorView`）。
        self.doc_states.retain(|s| s.path != path);
        self.sync_editor_tabs();
        // 若正显示被拆文档：切到相邻（末位）或清空编辑区。
        if self.current_file_path == path {
            if let Some(next) = self.open_files.last() {
                let p = next.path.clone();
                self.open_file(&p);
            } else {
                self.current_file_path = String::new();
                // 经 `sync_active_text` 而非直写投影：同步清空空串键槽，防残留文本回灌覆盖。
                self.sync_active_text(String::new());
                self.current_code_lang = "plain".to_string();
            }
        }
        // 携路径开独立窗（`Window` 根 → 新系统窗）。
        nav_context::set(DETACHED_DOC_KEY, path);
        global_api::get_instance().navigate_to_view("ui/detached_editor");
        self.status_label = format!("已拆出为独立窗口：{}", project::file_name_of(path));
    }

    /// 扫描工程目录并刷新侧栏项目树（`project_root_input` 为空则用当前工作目录）。
    ///
    /// C4：磁盘遍历已移出 UI 线程——本函数只解析有效根、置「扫描中…」态并**提交后台扫描**，
    /// 立即返回（不再阻塞事件循环）。真正的树数据由 `on_frame_tick` 经
    /// [`project::take_scan_result`] 取回后调 `apply_scanned_tree` 回填。
    fn do_open_project(&mut self) {
        let root = self.project_root_input.trim();
        if root.is_empty() {
            self.status_label = "尚未选择工程：请点「打开工程」选择真实项目目录".to_string();
            self.side_hint = "尚未打开工程。\n请通过「文件 › 打开项目」或侧栏「打开工程」选择真实项目文件夹；不会自动打开设计器源码目录。".to_string();
            return;
        }
        if !std::path::Path::new(root).is_dir() {
            self.status_label = format!("工程目录不存在：{}", root);
            return;
        }
        let root = project::canonical_root_str(root);
        self.project_root_input = root.clone();
        // 记录当前工程根与最近工程清单：供返回工作台恢复树、首页「最近项目」回显。
        project::set_current_project_root(&root);
        project::remember_project_root(&root);
        // 提交后台扫描（零阻塞）；结果按代次回投给帧 tick。
        project::submit_project_scan(&root);
        // 消费掉输入暂存，避免「打开工程」按钮退化成重复扫描当前路径而非弹目录选择器。
        self.project_root_input.clear();
        self.status_label = format!("正在扫描工程：{} …", root);
        self.switch_mode(1, "编辑器", "项目");
    }

    /// 把后台扫描取回的项目树回填侧栏（由 `on_frame_tick` 在结果就绪那一帧调用）。
    /// 参数 `nodes` 为 [`project::scan_dir`] 的产物；根路径经 [`project::scanned_root`] 同代次取回。
    fn apply_scanned_tree(&mut self, nodes: Vec<ProjectNode>) {
        let root = project::scanned_root();
        let n = nodes.len();
        self.project_tree = nodes.clone();
        // 主动把扫描结果一次性注入 Splitter 面板内的项目树 Tree widget。
        // 根因：本回填由 `on_frame_tick`（`FrameAnimation @triggered` 回调）触发，其分发路径
        // （app.rs LoadingTick）在回调后只重放 `{{}}` 属性绑定（`apply_attr_bindings`），不含
        // `data:`/`options:` 行数据绑定——Tree 的 `data:{{project_tree}}` 属 options 绑定，不会被
        // 自动推到组件。此前只有下一次点击（点击路径补 `sync_view_data`）才把已填充的模型推进
        // Tree，表现为「点『打开工程』第一次不显、第二次才显」。这里经命令式通道直接下钻注入，
        // 使首点即显（`set_data` 按 key 重建整树并自动标脏宿主 Splitter，见 with_tree_by_id path 3）。
        // 闭包按 `FnMut` 契约不能移走 `nodes`，故在体内 `clone`（一次性注入，成本可忽）。
        global_api::with_tree_by_id("project_tree", |tree| tree.set_data(nodes.clone()));
        self.side_hint = format!(
            "工程根：{}\n共 {} 个顶层条目；点文件打开、点目录展开/折叠。",
            root, n
        );
        self.status_label = format!("已打开工程：{}", root);
        self.push_output(&format!("扫描工程目录 {} → {} 个顶层条目", root, n));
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
            // A 通道 `Component {}` 定义块走**只读**分支（列形参名表与默认值、不回写），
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
        // `.ui` 文本是单一权威源：每次大纲重建同步刷新事件绑定 ↔ Rust 回调关联。
        self.rebuild_callbacks();
    }

    /// 当前工程根：`project_root_input` 暂存优先，否则取全局最近打开的工程根
    /// （`do_open_project` 消费输入后会清空暂存，不能仅依赖视图字段）。
    fn project_root(&self) -> std::path::PathBuf {
        let s = self.project_root_input.trim();
        if !s.is_empty() {
            return std::path::PathBuf::from(s);
        }
        project::get_current_project_root()
            .map(std::path::PathBuf::from)
            .unwrap_or_default()
    }

    /// 刷新左侧组件箱（catalog 权威清单 + 关键字过滤）。
    fn refresh_palette(&mut self) {
        self.design_palette = design::palette_filtered(&self.palette_query)
            .into_iter()
            .map(|p| PaletteRow { id: p.tag, name: p.value })
            .collect();
    }

    /// 从当前 `.ui` 文本解析事件绑定，与工程 Rust 回调实现关联，产出右侧「事件 / 回调」行。
    /// 非 `.ui` 文档清空；Rust 定义按工程根缓存，逐次编辑 `.ui` 只做文本解析。
    fn rebuild_callbacks(&mut self) {
        if !self.is_ui_doc() {
            self.callbacks = Vec::new();
            self.callback_hint = "打开 `.ui` 文件后显示其事件绑定与 Rust 回调实现。".to_string();
            return;
        }
        let root = self.project_root();
        let defs = if root.is_dir() {
            callbacks::cached_rust_defs(&root, false)
        } else {
            Vec::new()
        };
        let bindings = callbacks::parse_ui_bindings(&self.current_code_text);
        let resolved = callbacks::resolve_bindings(&bindings, &defs);
        let total = resolved.len();
        let missing = resolved.iter().filter(|r| r.def.is_none()).count();
        self.callbacks = callbacks::callback_rows(&resolved);
        self.callback_hint = if total == 0 {
            "当前 .ui 无 @event 绑定；在属性表单或代码中写 @click: \"on_xxx\" 即可关联回调。".to_string()
        } else if missing == 0 {
            format!("事件绑定 {total} 处，全部已关联到 Rust 回调实现（点行直达）")
        } else {
            format!("事件绑定 {total} 处，{missing} 处未找到实现（○ 标记，点行定位 .ui 绑定）")
        };
    }

    /// 把编辑器光标/选区定位到当前文档 1 基行 `line1`，可选高亮该行中的 `needle`。
    /// 页内 `Code` 可能尚未渲染（无头测试）→ `with_widget_by_id` 安全空转，视图态仍记录。
    fn reveal_ui_line(&mut self, line1: usize, needle: Option<&str>) {
        let line0 = line1.saturating_sub(1);
        let text = &self.current_code_text;
        let Some((start, end, col0)) = reveal_byte_range(text, line1, needle) else { return };
        // 状态栏显示 1 基列（当前行内字符列 + 1）。
        self.status_cursor = format!("行 {} · 列 {}", line1, col0 + 1);
        // 同步当前文档槽的光标：Tab 页实例重建时 apply_live_doc 会据槽复位光标，
        // 不写槽则跳转后一重建就退回 (0,0)，导致紧接着的 F12 读不到当前行。
        {
            let (path, lang) = self.active_doc_key();
            doc_stash(&mut self.doc_states, &path, &lang, text, Some((line0, col0)), None);
        }
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.reveal_range(start, end);
        });
    }

    /// 打开 Rust 实现文件并把光标/选区高亮到 `fn <name>` 的定义处。
    fn reveal_rust_fn(&mut self, file: &str, line1: usize, name: &str) {
        if file.is_empty() || !std::path::Path::new(file).is_file() {
            self.status_label = format!("回调实现文件不存在：{file}");
            return;
        }
        self.pending_preview = false;
        self.open_file(file);
        self.reveal_ui_line(line1, Some(name));
        self.pending_reveal = Some((line1, Some(name.to_string()), 3));
        self.status_label = format!("已定位回调实现：{} → {} : {line1}", name, project::file_name_of(file));
    }

    /// D2：据当前工程根构建 Include 引用图，为当前 `.ui` 文档填充「引用关系」行与摘要文本。
    /// 入边（正被谁引用）在前、出边（我引用了谁）在后；每行 `id` = 相关片段绝对路径，点击复用
    /// `click_tree_item` 跳转打开。非 `.ui` 文档 / 引用图无相关边时清空。
    fn refresh_include_refs(&mut self) {
        self.include_refs = Vec::new();
        self.include_ref_text = String::new();
        let path = &self.current_file_path;
        if path.is_empty() || !path.to_lowercase().ends_with(".ui") {
            return;
        }
        // HYGUI_PERF 门控：引用图同样在主线程全量读盘（与 scan_dir 同族卡顿候选）。
        let t_graph = huiyu_gui::core::common::perf::enabled()
            .then(std::time::Instant::now);
        let graph = project::include_graph_for(self.project_root_input.trim());
        if let Some(t_graph) = t_graph {
            huiyu_gui::core::common::perf::mark(
                "designer.include_graph",
                t_graph.elapsed().as_micros(),
                &format!("root={}", self.project_root_input.trim()),
            );
        }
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

    // =====  文档级撤销/重做（供菜单与 Ctrl+Z/Y 共用）： 起栈随文档走 =====

    /// 记录一次整文档编程式编辑（单替/全替）为**当前文档**的新撤销组：压入编辑前态并清空该档 redo。
    fn begin_doc_edit(&mut self) {
        let (path, lang) = self.active_doc_key();
        let before = self.current_code_text.clone();
        doc_begin_edit(&mut self.doc_states, &path, &lang, &before);
    }

    /// 应用一份整文档快照：写字段 + 落该档槽 + `.ui` 联动重建大纲 + 回灌 live Code（撤销/重做共用）。
    fn apply_doc_snapshot(&mut self, text: String) {
        crate::docstore::set_text(&self.current_file_path, text.clone());
        self.sync_active_text(text);
        if self.is_ui_doc() {
            self.refresh_outline();
        }
        self.apply_live_doc();
        self.refresh_doc_history_hint();
    }

    /// 撤销一步（只回退**当前文档**的历史，切走的文档各有其栈）。
    fn do_undo(&mut self) {
        let (path, lang) = self.active_doc_key();
        let current = self.current_code_text.clone();
        match doc_slot_undo(&mut self.doc_states, &path, &lang, &current) {
            Some(prev) => {
                self.apply_doc_snapshot(prev);
                self.status_label = "已撤销编辑器修改".to_string();
            }
            None => {
                self.status_label = "没有可撤销的编辑".to_string();
            }
        }
    }

    /// 重做一步（同上，栈随文档走）。
    fn do_redo(&mut self) {
        let (path, lang) = self.active_doc_key();
        let current = self.current_code_text.clone();
        match doc_slot_redo(&mut self.doc_states, &path, &lang, &current) {
            Some(next) => {
                self.apply_doc_snapshot(next);
                self.status_label = "已重做编辑器修改".to_string();
            }
            None => {
                self.status_label = "没有可重做的编辑".to_string();
            }
        }
    }

    // =====  查找/替换（供按钮回调与 Ctrl+F/Esc 共用）=====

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
    /// 定位后顺手把新光标/滚动记进**当前文档**槽（此刻 live 页必属当前文档），
    /// 使页实例被重建后仍能回灌到命中处而非起点。
    fn reveal_current_match(&mut self) {
        if self.find_pos == usize::MAX || self.find_text.is_empty() {
            return;
        }
        let start = self.find_pos;
        // 命中字节长取关键字字节长（大小写不敏感匹配下与原文命中字节等长，见匹配纯函数假设）。
        let end = (start + self.find_text.len()).min(self.current_code_text.len());
        global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
            code.reveal_range(start, end);
        });
        self.stash_live_cursor();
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
        if let Some(s) = found {
            self.find_pos = s;
            let ord = match_ordinal(&self.current_code_text, &self.find_text, s);
            self.find_hit_text = format!("第 {}/{} 处", ord, self.find_total);
            self.reveal_current_match();
            true
        } else {
            self.find_pos = usize::MAX;
            self.find_hit_text = "0 处匹配".to_string();
            false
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
        if let Some(s) = found {
            self.find_pos = s;
            let ord = match_ordinal(&self.current_code_text, &self.find_text, s);
            self.find_hit_text = format!("第 {}/{} 处", ord, self.find_total);
            self.reveal_current_match();
            true
        } else {
            self.find_pos = usize::MAX;
            self.find_hit_text = "0 处匹配".to_string();
            false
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
        let replaced =
            replace_one_at(&self.current_code_text, pos, &self.find_text, &self.replace_text);
        self.sync_active_text(replaced);
        if self.is_ui_doc() {
            self.refresh_outline();
        }
        self.apply_live_doc();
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
        self.sync_active_text(new_text);
        if self.is_ui_doc() {
            self.refresh_outline();
        }
        self.apply_live_doc();
        self.find_pos = usize::MAX;
        self.refresh_find_counts();
        self.status_label = format!("已替换 {} 处", n);
    }

    // =====  命令面板（供按钮/全局快捷键与浮层回调共用）=====

    /// 唤起/收起命令面板：打开时清空关键字并把动作行复位为全表。
    fn set_command_visible(&mut self, vis: bool) {
        self.command_visible = vis;
        if vis {
            self.command_query = String::new();
            self.commands = all_commands();
            self.command_query_hint = format!("共 {} 条命令", self.commands.len());
            self.status_label = "命令面板：输入关键字过滤，回车执行首项，Esc 关闭".to_string();
        } else {
            self.status_label = "已关闭命令面板".to_string();
        }
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WorkbenchView {
    /// 视图创建：拉起设备轮询线程（幂等）+ 初始文案。
    async fn on_create(&mut self) {
        debug!("[Workbench] view created");
        // 断点同步指纹按「尚无当前文件」的稳态初值起跑：首帧 tick 不会在 Tab 页 Code 建件前
        // 空转一次 `with_widget_by_id("editor_code")`（消除启动期假性「按 DSL id 寻址落空」告警）。
        // 打开文件 / 切换断点仍会清空指纹并强制同步，红点行为不变。
        self.bp_sync_sig = format!("{}|{:?}", self.current_file_path, crate::debugger::list());
        // 整屏语义色首帧从全局 Theme 播种（后续切换由设置对话框回调重算+全量重绘）。
        self.refresh_theme_colors();
        // 左侧 Activity Bar 现由框架常驻层（ui/rail）独占渲染，当前项高亮由 sync_persistent_active 维护。
        device::ensure_polling();
        self.adb_status = device::adb_status_text();
        self.log_tag = "HuiyuGui".to_string();
        self.pkg = DEFAULT_PKG.to_string();
        self.crate_pkg = DEFAULT_CRATE.to_string();
        self.orientation = String::new();
        self.kit_text = crate::runner::kit_summary();
        // 运行配置镜像进 runner（调试页真实运行按“沿用工作台设置”取值）。
        runner::set_crate_name(&self.crate_pkg);
        runner::set_app_id(&self.pkg);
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
        self.side_hint = "尚未打开工程。\n请通过「文件 › 打开项目」或侧栏「打开工程」选择真实项目目录；不会自动打开设计器源码。".to_string();
        self.editor_hint = "代码编辑器即将上线（Phase 2 新增 Code 组件：语法高亮 + 行号 + 等宽，支持 .rs/.ui/.toml）。\n当前为占位页。".to_string();
        // 输出面板三页签（对齐原型 outTabs）：默认停在「问题」页（与原型一致），
        // 「编译输出」为真实累加区，其余两页为模拟数据；流水线启动时自动切到编译输出。
        self.out_tab = 1;
        self.out_build = OUT_IDLE.to_string();
        // 0.1.8：问题面板不再用种子模拟数据；打开工程后由「构建 / 运行」触发真实诊断。
        self.out_issues = "✓ 校验通过：等待打开工程（0 错误 · 0 警告）\n点击「构建 / 运行」执行 .ui 结构、catalog、资源清单与 i18n 校验".to_string();
        self.out_app = OUT_APP_SEED.to_string();
        self.out_debug = String::new();
        self.console_scroll_lock = false;
        self.out_build_locked.clear();
        self.refresh_debug_view();
        self.last_click_path = String::new();
        self.last_click_ms = 0;
        self.context_tab_index = usize::MAX;
        self.sync_output();
        // 编辑器初始文档：内置 Rust 样例（未打开真实工程时的演示/占位，Phase 3 打开文件后被替换）。
        self.current_code_text = CODE_SAMPLE_RUST.to_string();
        self.current_code_lang = "rust".to_string();
        self.current_file_path = String::new();
        // 状态栏光标初值（首帧 1 基）。
        self.status_cursor = "行 1 · 列 1".to_string();
        // 样例文档也自成一份槽（键为空串）——首帧即建，使其键入的撤销历史有归属、
        // 不与真实文件的槽串栈（否则开第一个文件时会把样例前态当成该档的历史）。
        self.doc_states.clear();
        self.editor_tabs_sig.clear();
        self.sync_active_text(self.current_code_text.clone());
        // 样例文档也播种成员下拉（路径空 → 面包屑空）。
        self.refresh_breadcrumb();
        // 样例文档自成一份虚拟标签（路径空串 = welcome.rs）——编辑区首帧即有
        // 标签条 + Code 内容，不再是空白编辑器；打开首个真实文件后它留在标签条左侧，
        // 用户主动关掉全部标签后保持空白（那是明确意图，不自动回种）。
        self.open_files.push(OpenFileItem::new(SAMPLE_TAB_TITLE, ""));
        self.sync_editor_tabs();
        // 首帧前把样例槽文本/光标回灌页内 Code（经 registry Splitter→Tab 穿透寻址）。
        self.apply_live_doc();
        // D2 Include 引用图：未打开 `.ui` 文档时空提示。
        self.include_refs = Vec::new();
        self.include_ref_text = "打开 `.ui` 片段后，此处列出其 Include 引用关系（谁引用它 / 它引用谁）。".to_string();
        self.editor_hint = "在左侧「项目」面板打开一个工程目录，点击文件即可在此编辑。".to_string();
        // 设计器（Phase 4）：组件箱播种 + 属性面板初始提示（画布在首次进入设计器模式时播种）。
        // 工具箱不再只读内置静态表——并入 catalog 第二来源（应用侧自定义组件）。
        self.palette = design::palette_items();
        // 组件箱与回调关联面板初值（与左侧 List / 右侧 Tree 同源）。
        self.palette_query = String::new();
        self.selected_palette_index = 0;
        self.refresh_palette();
        self.callbacks = Vec::new();
        self.callback_hint = "打开 `.ui` 文件后自动列出事件绑定与 Rust 回调实现。".to_string();
        self.layout_name_input = "untitled.ui".to_string();
        // 最近项目仅来自用户真实打开/创建过的绝对路径清单，绝不预置设计器源码目录。
        self.recent_projects = project::load_recent_roots()
            .into_iter()
            .map(|root| {
                let name = std::path::Path::new(&root)
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| root.clone());
                OpenFileItem::new(&name, &root)
            })
            .collect();
        // 首页 → 工作台：若经首页「打开/新建/最近项目」原地导航而来，消费待打开工程根，
        // 扫描项目树并切到编辑器模式（左侧即呈现项目树）。无待打开工程时停在默认页。
        if let Some(root) = project::take_pending_project_root() {
            self.project_root_input = root;
            self.do_open_project();
        } else if let Some(root) = project::get_current_project_root() {
            // 从 ②设计/③向导 原地导航回工作台：视图重建，据当前工程根重新扫描恢复项目树。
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
        // C4：取回后台项目树扫描结果（代次就绪那一帧一次性拿），回填侧栏并刷新提示。
        if let Some(nodes) = project::take_scan_result() {
            self.apply_scanned_tree(nodes);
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
        // 本地运行会话（含控制台 HelloWorld）：逐行回投捕获到的 stdout / stderr。
        if let Some(tail) = crate::runner::take_output_tail() {
            self.append_output_block(&tail);
        }
        // 断点红点按指纹同步：Tab 页实例在重放/切页后可能重建，帧级兜底保证红点不丢。
        let bp_sig = format!("{}|{:?}", self.current_file_path, crate::debugger::list());
        if bp_sig != self.bp_sync_sig {
            self.bp_sync_sig = bp_sig;
            self.sync_editor_breakpoints();
        }
        // 内嵌调试会话：LLDB/GDB 的真实输出逐行回投到「调试」面板。
        if let Some(tail) = crate::debugger::take_debug_output() {
            self.out_debug.push_str(&tail);
            self.out_debug.push('\n');
            self.refresh_out_tabs();
            if self.out_tab == 3 {
                self.sync_output();
            }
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
        // 跨文档跳转定位放在帧末重放：帧内的数据回灌 / Tab 页重建会新建 Code 实例
        // （旧实例的光标与滚动随之丢失），此时按已落定的真实视口高度重放 reveal_range，
        // 确保目标行确实滚进可视区且被高亮选中。
        if let Some((line1, needle, left)) = self.pending_reveal.clone() {
            if left <= 1 {
                self.pending_reveal = None;
            } else if let Some(slot) = self.pending_reveal.as_mut() {
                slot.2 = left - 1;
            }
            self.reveal_ui_line(line1, needle.as_deref());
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
        runner::set_app_id(&self.pkg);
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
        // 「打开项目」：弹原生目录选择器，仅使用用户明确选中的真实路径；取消则不动。
        match global_api::pick_folder("选择要打开的项目目录").await {
            Some(root) => {
                self.project_root_input = root;
                self.do_open_project();
                if !project::has_project_marker(std::path::Path::new(&self.project_root_input)) {
                    self.push_output(&format!("提示：{} 下未发现 Cargo.toml 或 .ui 文件", self.project_root_input));
                }
                let msg = self.status_label.clone();
                global_api::notification("工程", &msg, MessageType::Success, 2400);
            }
            None => {
                self.status_label = "已取消打开项目（未选择目录）".to_string();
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
        crate::docstore::set_text(&path, text.clone());
        match crate::docstore::save_path(&path) {
            Ok(_) => {
                // 落盘基准刷新为该档当前内存文本 → 转非脏 → 标签 `●` 前缀消失。
                let lang = self.current_code_lang.clone();
                doc_mark_saved(&mut self.doc_states, &path, &lang, &text);
                self.sync_editor_tabs();
                self.refresh_doc_history_hint();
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
    /// 「全部保存」：经共享 DocStore 一次落盘所有脏文档，并同步刷新各标签脏态。
    #[callback]
    async fn on_menu_save_all(&mut self) {
        match crate::docstore::save_all() {
            Ok(saved) => {
                for p in &saved {
                    let key = p.to_string_lossy().to_string();
                    if let Some(slot) = self.doc_states.iter().find(|s| s.path == key) {
                        let (lang, text) = (slot.lang.clone(), slot.text.clone());
                        doc_mark_saved(&mut self.doc_states, &key, &lang, &text);
                    }
                }
                self.sync_editor_tabs();
                self.refresh_doc_history_hint();
                self.status_label = format!("已全部保存 {} 个脏文档", saved.len());
                self.push_output(&self.status_label.clone());
            }
            Err(e) => {
                self.status_label = format!("全部保存失败：{}", e);
                self.push_output(&self.status_label.clone());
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
    /// 「选项…」：打开设置对话框（Dialog 显隐只认 show/hide_dialog_by_ui_name，
    /// `visible: {{}}` 绑定不会补登 Overlay——先例见 designer.ui 页面设置）。
    /// 打开前重算一次语义色，保证回显与整屏当前主题一致。
    #[callback]
    async fn on_menu_options(&mut self) {
        self.refresh_theme_colors();
        global_api::show_dialog_by_ui_name("ui/main");
    }

    /// 设置对话框「确定」：仅收起 Dialog（主题点击即生效，无草稿态）。
    #[callback]
    async fn settings_ok(&mut self) {
        global_api::hide_dialog_by_ui_name("ui/main");
    }
    /// 设置对话框「取消 / 关闭」：收起 Dialog。
    #[callback]
    async fn settings_no(&mut self) {
        global_api::hide_dialog_by_ui_name("ui/main");
    }

    /// 主题切换共用体：5 套护眼主题（持久化）或历史三主题 → 重算 `{{c_*}}` 语义色 → 全量重绘。
    /// 主题未注册时只回显不动屏（与 example launcher 的 switch_theme 同链路，多一步绑定字段换发）。
    fn do_set_theme(&mut self, name: &str) {
        debug!("[Workbench] switch theme: {}", name);
        let ok = crate::theme_skins::apply(name) || set_theme_by_name(name);
        if ok {
            self.refresh_theme_colors();
            global_api::get_instance().request_redraw();
            self.status_label = format!("已切换主题：{}", self.theme_text);
        } else {
            self.status_label = format!("主题未注册：{name}");
        }
    }

    /// 设置对话框「白色（Light）」：切 light 主题并整屏换发。
    #[callback]
    async fn theme_light(&mut self) {
        self.do_set_theme("light");
    }
    /// 设置对话框「灰色（Gray）」：切 gray 主题并整屏换发。
    #[callback]
    async fn theme_gray(&mut self) {
        self.do_set_theme("gray");
    }
    /// 设置对话框「深灰（Dark Gray）」：切 dark_gray 主题并整屏换发（历史兼容主题）。
    #[callback]
    async fn theme_dark_gray(&mut self) {
        self.do_set_theme("dark_gray");
    }
    // ===== 0.1.8 · 5 套护眼主题（默认暮蓝灰，切换仅替换语义 token，不重建 CST）=====
    #[callback]
    async fn theme_dusk_slate(&mut self) { self.do_set_theme("dusk_slate"); }
    #[callback]
    async fn theme_sage_green(&mut self) { self.do_set_theme("sage_green"); }
    #[callback]
    async fn theme_warm_cream(&mut self) { self.do_set_theme("warm_cream"); }
    #[callback]
    async fn theme_misty_blue(&mut self) { self.do_set_theme("misty_blue"); }
    #[callback]
    async fn theme_light_tea(&mut self) { self.do_set_theme("light_tea"); }
    #[callback]
    async fn on_menu_about(&mut self) {
        self.status_label = "Huiyu Studio · 基于 Huiyu GUI 的跨平台界面设计器".to_string();
    }
    #[callback]
    async fn on_build(&mut self) {
        let Some(root_str) = project::get_current_project_root().filter(|r| !r.trim().is_empty()) else {
            self.status_label = "尚未打开工程：请先「打开项目」选择真实项目路径".to_string();
            self.push_output(&self.status_label.clone());
            global_api::notification("构建", &self.status_label, MessageType::Warning, 2800);
            return;
        };
        let root = std::path::PathBuf::from(root_str);
        let diags = crate::diagnostics::diagnose_project(&root);
        self.out_issues = crate::diagnostics::format_issues(&diags);
        self.sync_output();
        if !crate::diagnostics::can_run(&diags) {
            self.status_label = format!("构建前校验门禁：{} 个阻断错误未清零", diags.errors().count());
            self.set_out_tab(0);
            return;
        }
        if crate::runner::selected_kit() == crate::runner::BuildKit::Android {
            self.start_pipeline(pipeline::Mode::Full);
            return;
        }
        // 桌面构建套件：真实 cargo build，输出回投「编译输出」面板。
        match crate::runner::start_build(&root, &diags) {
            Ok(s) => {
                self.out_build = String::new();
                self.status_label = format!("构建中（{}）：{}", crate::runner::selected_kit().label(), s.command);
                self.push_output(&format!("== 构建 {}（{}）==\n{}",
                    crate::runner::selected_kit().label(),
                    root.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    s.command));
                crate::runner::store_session(s);
                self.set_out_tab(1);
            }
            Err(e) => {
                self.status_label = e.clone();
                self.push_output(&e);
            }
        }
    }
    #[callback]
    async fn on_run(&mut self) {
        let Some(root_str) = project::get_current_project_root().filter(|r| !r.trim().is_empty()) else {
            self.status_label = "尚未打开工程：请先「打开项目」选择真实项目路径".to_string();
            self.push_output(&self.status_label.clone());
            global_api::notification("运行", &self.status_label, MessageType::Warning, 2800);
            return;
        };
        let root = std::path::PathBuf::from(root_str);
        let diags = crate::diagnostics::diagnose_project(&root);
        self.out_issues = crate::diagnostics::format_issues(&diags);
        self.sync_output();
        if !crate::diagnostics::can_run(&diags) {
            self.status_label = format!("运行被校验门禁拦截：{} 个阻断错误", diags.errors().count());
            self.set_out_tab(0);
            global_api::notification("校验门禁", &self.status_label, MessageType::Warning, 2800);
            return;
        }
        let tgt = crate::runner::target();
        if tgt == crate::runner::RunTarget::Android {
            self.status_label = format!("启动 Android 设备流水线：{}", crate::runner::app_id());
            self.start_pipeline(pipeline::Mode::Deploy);
            return;
        }
        match crate::runner::start(tgt, &root, &diags) {
            Ok(s) => {
                self.status_label = format!("已启动 {}：{}", tgt.label(), s.command);
                let crate_label = root.file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(crate::runner::crate_name);
                self.push_output(&format!("== 运行 {}（{}）==\n{}", tgt.label(), crate_label, s.command));
                crate::runner::store_session(s);
                self.set_out_tab(1);
            }
            Err(e) => {
                self.status_label = e.clone();
                self.push_output(&e);
            }
        }
    }
    #[callback]
    async fn on_stop(&mut self) {
        let target_label = crate::runner::session_target().map(|t| t.label()).unwrap_or("本地");
        let stopped_local = crate::runner::stop_session();
        if pipeline::is_running() {
            pipeline::cancel();
            self.status_label = "已请求停止流水线（下个输出/步边界收尾）…".to_string();
            self.push_output("已请求停止流水线");
            global_api::notification("构建", "已请求停止流水线（下个边界收尾）", MessageType::Warning, 2400);
        } else if stopped_local {
            self.status_label = format!("已停止 {} 本地运行会话", target_label);
            let msg = self.status_label.clone();
            self.push_output(&msg);
        } else {
            self.status_label = "当前无运行中的流水线".to_string();
            global_api::notification("构建", "当前无运行中的流水线", MessageType::Warning, 2000);
        }
    }

    /// 重算「调试」页签正文（真实探测 + 当前工程断点 + 真实调试命令），不造假变量/栈帧。
    fn refresh_debug_view(&mut self) {
        self.sync_editor_breakpoints();
        // 调试会话进行中：保留真实 LLDB/GDB 交互输出，不被断点变更时的探测摘要覆盖。
        if crate::debugger::is_session_active() {
            self.refresh_out_tabs();
            if self.out_tab == 3 {
                self.sync_output();
            }
            return;
        }
        let root = project::get_current_project_root()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
        let mut text = String::from("== 本机调试器探测 ==\n");
        text.push_str(&crate::debugger::probe_text());
        text.push_str("\n\n== 断点（Ctrl+F9 切换）==\n");
        let bps = crate::debugger::list_for_project(&root);
        if bps.is_empty() {
            text.push_str("（当前工程暂无断点：打开源码后把光标移到目标行，按 Ctrl+F9）");
        } else {
            for (i, bp) in bps.iter().enumerate() {
                text.push_str(&format!("{}. {}\n", i + 1, bp.display()));
            }
        }
        text.push_str("\n== 调试启动命令 ==\n");
        if let (Some(p), Some(kind)) = (crate::debugger::probe().kind.map(|_| &crate::debugger::probe().program), crate::debugger::probe().kind) {
            let exe = runner::find_debug_exe(&root)
                .unwrap_or_else(|| root.join("target").join("debug").join("app"));
            text.push_str(&crate::debugger::debug_command(p, kind, &bps, &exe));
        } else {
            text.push_str("（未检测到本机调试器，按上方提示安装后即可一键启动）");
        }
        self.out_debug = text;
        self.refresh_out_tabs();
        if self.out_tab == 3 {
            self.sync_output();
        }
    }

    /// 切换输出工具窗到「调试」页签。
    #[callback]
    async fn out_tab_debug(&mut self) {
        self.set_out_tab(3);
        self.refresh_debug_view();
    }

    /// IDEA 风格「滚动锁定」：锁定当前正文以便框选 / Ctrl+C 复制，新输出继续缓冲不冲掉选区。
    #[callback]
    async fn on_toggle_scroll_lock(&mut self) {
        self.console_scroll_lock = !self.console_scroll_lock;
        if self.console_scroll_lock {
            self.out_build_locked = self.out_build.clone();
            self.status_label = "滚动锁定：已冻结当前输出，可框选复制（再点恢复自动跟随）".to_string();
        } else {
            self.out_build_locked.clear();
            self.status_label = "滚动锁定已解除：输出自动跟随最新行".to_string();
        }
        self.sync_output();
    }

    /// 清空当前工具窗正文（编译输出/问题/应用输出分别清空，调试页仅清空显示缓存）。
    #[callback]
    async fn on_clear_console(&mut self) {
        match self.out_tab {
            0 => self.out_issues.clear(),
            2 => self.out_app.clear(),
            3 => self.out_debug.clear(),
            _ => {
                self.out_build.clear();
                self.out_build_locked.clear();
            }
        }
        self.sync_output();
        self.status_label = "已清空当前输出面板".to_string();
    }

    /// 复制控制台里鼠标框选的文本（走 TextArea 选区 + 系统剪贴板）。
    #[callback]
    async fn on_copy_console(&mut self) {
        let sel = global_api::peek_widget_by_id::<TextArea, Option<String>, _>("run_console", |ta| ta.get_selected_text());
        match sel.flatten() {
            Some(text) if !text.is_empty() => {
                huiyu_gui::core::platform::clipboard_put(&text);
                self.status_label = format!("已复制选区 {} 字", text.chars().count());
            }
            _ => {
                self.status_label = "控制台无选区：先在输出区按住鼠标框选（或点「滚动锁定」后 Ctrl+A / Ctrl+C）".to_string();
                global_api::notification("复制", &self.status_label, MessageType::Warning, 2600);
            }
        }
    }

    /// 切换断点公共实现：持久化到 `<exe>/data/breakpoints.txt` 并同步行号槽红点与调试页。
    fn toggle_breakpoint_at(&mut self, line1: usize) {
        let file = self.current_file_path.trim();
        if file.is_empty() {
            self.status_label = "请先在编辑器打开一个真实文件，再点击行号槽或按 Ctrl+F9 切换断点".to_string();
            global_api::notification("断点", &self.status_label, MessageType::Warning, 2400);
            return;
        }
        let set = crate::debugger::toggle(file, line1);
        self.status_label = format!("{} 断点：{} : {}", if set { "已设置" } else { "已移除" }, project::file_name_of(file), line1);
        self.bp_sync_sig.clear();
        self.sync_editor_breakpoints();
        self.refresh_debug_view();
    }

    /// 读走行号槽最近一次点击的断点行（1 基）。`Option<usize>` 可 Copy，故 peek 读取后再清零。
    fn take_breakpoint_gutter_line(&self) -> Option<usize> {
        let line = global_api::peek_widget_by_id::<Code, Option<usize>, _>(
            "editor_code", |c| c.last_breakpoint_line).flatten();
        if line.is_some() {
            global_api::with_widget_by_id::<Code, _>("editor_code", |c| c.last_breakpoint_line = None);
        }
        line
    }

    /// 点击行号槽切换断点（`@breakpoint`，value 为 1 基行号；Code 同时记录 last_breakpoint_line）。
    #[callback]
    async fn on_toggle_breakpoint_line(&mut self) {
        if let Some(line1) = self.take_breakpoint_gutter_line() {
            self.toggle_breakpoint_at(line1);
        } else {
            self.on_toggle_breakpoint().await;
        }
    }

    /// 在当前编辑行切换断点（Ctrl+F9）：路径与行号真实持久化到 `<exe>/data/breakpoints.txt`。
    #[callback]
    async fn on_toggle_breakpoint(&mut self) {
        if let Some(line1) = self.take_breakpoint_gutter_line() {
            self.toggle_breakpoint_at(line1);
            return;
        }
        let file = self.current_file_path.trim();
        if file.is_empty() {
            self.status_label = "请先在编辑器打开一个真实文件，再按 Ctrl+F9 切换断点".to_string();
            global_api::notification("断点", &self.status_label, MessageType::Warning, 2400);
            return;
        }
        let line = global_api::peek_widget_by_id::<Code, usize, _>("editor_code", |c| c.cursor_line)
            .unwrap_or_else(|| {
                self.status_cursor
                    .split('行').nth(1)
                    .and_then(|s| s.split('·').next())
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .unwrap_or(1)
            });
        self.toggle_breakpoint_at(line + 1);
    }

    /// 向运行中的调试会话下发真实调试器命令。
    fn send_debug_cmd(&mut self, cmd: &str) {
        match crate::debugger::send_debug_command(cmd) {
            Ok(()) => {
                self.status_label = format!("已发送调试命令：{}", cmd);
                self.set_out_tab(3);
            }
            Err(e) => {
                self.status_label = e;
                self.set_out_tab(3);
                global_api::notification("调试", &self.status_label, MessageType::Warning, 2400);
            }
        }
    }

    /// 继续运行（F5 语义，发送到 LLDB/GDB stdin）。
    #[callback]
    async fn on_debug_continue(&mut self) { self.send_debug_cmd("continue"); }

    /// 单步越过（LLDB next / GDB next）。
    #[callback]
    async fn on_debug_step_over(&mut self) { self.send_debug_cmd("next"); }

    /// 单步进入（LLDB step / GDB step）。
    #[callback]
    async fn on_debug_step_into(&mut self) { self.send_debug_cmd("step"); }

    /// 停止调试会话。
    #[callback]
    async fn on_debug_stop(&mut self) {
        crate::debugger::stop_session();
        self.set_out_tab(3);
        self.status_label = "调试会话已停止".to_string();
    }

    /// 清空当前工程全部断点。
    #[callback]
    async fn on_clear_breakpoints(&mut self) {
        let Some(root) = project::get_current_project_root() else {
            self.status_label = "尚未打开工程".to_string();
            return;
        };
        crate::debugger::clear_project(std::path::Path::new(&root));
        self.status_label = "已清空当前工程断点".to_string();
        self.refresh_debug_view();
    }

    /// 开始调试（Ctrl+F5）：真实 `cargo build` + 按断点预置 LLDB/GDB，
    /// 在设计器「调试」面板内启动交互调试会话；无本机调试器时给出明确安装指引。
    #[callback]
    async fn on_start_debug(&mut self) {
        let Some(root_str) = project::get_current_project_root().filter(|r| !r.trim().is_empty()) else {
            self.status_label = "尚未打开工程：请先「打开项目」选择真实项目路径".to_string();
            self.push_output(&self.status_label.clone());
            return;
        };
        let root = std::path::PathBuf::from(root_str);
        let diags = crate::diagnostics::diagnose_project(&root);
        self.out_issues = crate::diagnostics::format_issues(&diags);
        if !crate::diagnostics::can_run(&diags) {
            self.status_label = format!("调试被校验门禁拦截：{} 个阻断错误", diags.errors().count());
            self.set_out_tab(0);
            return;
        }
        if crate::debugger::probe().kind.is_none() {
            self.push_output("== 开始调试：本机未检测到调试器 ==");
            self.push_output(&crate::debugger::probe_text());
            self.set_out_tab(3);
            self.refresh_debug_view();
            self.status_label = "未检测到本机 LLDB/GDB：请按「调试」页提示安装".to_string();
            global_api::notification("调试", &self.status_label, MessageType::Warning, 3200);
            return;
        }
        match runner::start_debug_build(&root, &diags) {
            Ok((session, exe)) => {
                self.set_out_tab(1);
                self.push_output(&format!("== 调试构建（dev profile）==\n{}", session.command));
                runner::store_session(session);
                // 构建完成后再拉起调试器（单独线程等待 cargo 子进程退出，不阻塞回调）。
                std::thread::spawn(move || {
                    while runner::has_active_session() {
                        std::thread::sleep(std::time::Duration::from_millis(150));
                    }
                    match crate::debugger::start_session(&root, &exe) {
                        Ok(msg) => tracing::info!("[Debugger] {}", msg),
                        Err(e) => {
                            crate::debugger::append_debug_output(&format!("[Debugger] {}", e));
                            tracing::warn!("[Debugger] {}", e);
                        }
                    }
                });
                self.status_label = "调试构建已启动，完成后将在「调试」面板打开交互会话".to_string();
                self.set_out_tab(3);
                self.refresh_debug_view();
            }
            Err(e) => {
                self.status_label = e.clone();
                self.push_output(&e);
            }
        }
    }

    /// 构建套件选择：真实探测的工具链 + 构建类型，同步运行目标并在状态栏回显。
    fn do_select_kit(&mut self, kit: crate::runner::BuildKit) {
        crate::runner::select_kit(kit);
        self.kit_text = crate::runner::kit_summary();
        self.status_label = format!("构建套件：{}", self.kit_text);
        self.push_output(&format!("== 已选构建套件：{} ==", self.kit_text));
    }
    #[callback]
    async fn kit_desktop_dev(&mut self) { self.do_select_kit(crate::runner::BuildKit::DesktopDev); }
    #[callback]
    async fn kit_desktop_release(&mut self) { self.do_select_kit(crate::runner::BuildKit::DesktopRelease); }
    #[callback]
    async fn kit_android(&mut self) { self.do_select_kit(crate::runner::BuildKit::Android); }
    #[callback]
    async fn kit_info(&mut self) {
        self.kit_text = crate::runner::kit_summary();
        self.status_label = self.kit_text.clone();
        self.push_output(&format!("== 本机工具链探测 ==\n{}", crate::runner::kit_list_text()));
        self.set_out_tab(1);
    }

    /// 构建菜单「运行目标」四项：切换目标后即时回显，运行/构建按目标分流。
    fn do_set_run_target(&mut self, target: crate::runner::RunTarget) {
        crate::runner::set_target(target);
        self.status_label = format!("运行目标：{}", target.label());
    }
    #[callback]
    async fn run_target_desktop(&mut self) { self.do_set_run_target(crate::runner::RunTarget::Desktop); }
    #[callback]
    async fn run_target_android(&mut self) { self.do_set_run_target(crate::runner::RunTarget::Android); }
    #[callback]
    async fn run_target_web(&mut self) { self.do_set_run_target(crate::runner::RunTarget::Web); }
    #[callback]
    async fn run_target_preview(&mut self) { self.do_set_run_target(crate::runner::RunTarget::Preview); }

    /// F3 crate 名 Input `@confirm` 存值（打包目标 crate；镜像给调试页真实运行）。
    #[callback]
    async fn cb_crate_pkg(&mut self, event: &Event) {
        self.crate_pkg = event.text();
        runner::set_crate_name(&self.crate_pkg);
    }

    /// F3 屏幕方向 Input `@confirm` 存值（`--orientation`；镜像给调试页真实运行）。
    #[callback]
    async fn cb_orientation(&mut self, event: &Event) {
        self.orientation = event.text();
        runner::set_orientation(&self.orientation);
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

    /// 侧栏「打开工程」按钮：手填了真实目录则扫该目录，否则弹原生目录选择器；
    /// 不再以当前工作目录（设计器源码）兜底。
    #[callback]
    async fn open_project(&mut self) {
        let typed = self.project_root_input.trim().to_string();
        if typed.is_empty() || !std::path::Path::new(&typed).is_dir() {
            self.on_menu_open().await;
            return;
        }
        self.do_open_project();
        let msg = self.status_label.clone();
        global_api::notification("工程", &msg, MessageType::Success, 2400);
    }

    /// 项目树节点点击：`key` 为节点 `#[key] id`（绝对路径）。文件→打开；目录→Tree 自行展开/折叠。
    ///
    /// 双击语义（对齐原型 `dblclick` 监听 `#srcFiles .file` 且 `.ui` 结尾 → openFile + go('design')）：
    /// 框架 `Tree` 事件集只有 click/select/change/scroll/drop（无 doubleclick，见 catalog 事件矩阵），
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
        // 预览标签：单击（非双击）文件 → 以预览态打开（复用唯一预览槽、不堆叠）；
        // 双击 → 永久态（`open_file` 命中既有预览档则提升为永久）。`pending_preview` 由 open_file 消费即复位。
        self.pending_preview = !doubled;
        self.open_file(&path);
        if doubled && path.to_lowercase().ends_with(".ui") {
            self.enter_designer_with(&path);
        }
    }

    /// 双击 `.ui` 的自然入口：把被双击文件的绝对路径随导航传给设计模式视图，
    /// 让 `DesignerView::on_create` 据真实 `.ui` CST 重建画布（而非空白画布）。
    fn enter_designer_with(&mut self, path: &str) {
        let name = project::file_name_of(path);
        self.push_output(&format!("双击 .ui → 进入设计模式：{name}"));
        self.status_label = format!("已在设计模式中打开 {name}");
        global_api::notification("设计模式", &format!("已在设计模式中打开 {name}"), MessageType::Success, 2600);
        global_api::get_instance().navigate_to_view_in_place_with(
            "ui/designer",
            crate::view::designer::DESIGN_DOC_KEY,
            path,
        );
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
    ///  项目树文件行拖到编辑区容器 Tab 的打开 + **四缘分屏**：`project_tree` 声明 `draggable`、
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
    /// 分屏态下条带只显主栏页，条带索引先经 `main_strip_model_indices` 折算；副栏 × 合回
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
                // 副栏页随全量重注自然消失，存档同步清空。
                self.split_opens.clear();
                // 文档态随标签同生共死——全部关闭即清空所有槽（重开同名文件回磁盘原态）。
                self.doc_states.clear();
                self.sync_editor_tabs();
                self.current_file_path = String::new();
                // 经 `sync_active_text` 落槽（`doc_states` 已清空 → 重建一个空串键的空槽）。
                self.sync_active_text(String::new());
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
                // kept 取自主栏条带，副栏各页均属「其他」→ 一并关闭并清空存档。
                self.split_opens.clear();
                // 只留 kept 那一份文档态，其余标签的文本/光标/撤销历史一并作废。
                self.doc_states.retain(|s| s.path == kept.path);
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
            "关闭右侧" => {
                let Some(mi) = self.main_strip_model_indices().get(idx).copied() else {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                };
                let pinned: Vec<bool> = self.open_files.iter().map(|f| f.pinned).collect();
                let to_close = indices_to_close_right(self.open_files.len(), mi, &pinned);
                self.close_by_model_indices(&to_close);
            }
            "固定标签" => {
                let Some(mi) = self.main_strip_model_indices().get(idx).copied() else {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                };
                if let Some(f) = self.open_files.get_mut(mi) {
                    f.pinned = true;
                }
                self.sync_editor_tabs();
                self.status_label = "已固定标签".to_string();
            }
            "取消固定" => {
                let Some(mi) = self.main_strip_model_indices().get(idx).copied() else {
                    self.status_label = "目标标签已失效".to_string();
                    return;
                };
                if let Some(f) = self.open_files.get_mut(mi) {
                    f.pinned = false;
                }
                self.sync_editor_tabs();
                self.status_label = "已取消固定标签".to_string();
            }
            _ => {}
        }
        self.context_tab_index = usize::MAX;
    }

    /// Code 编辑器 `@input`：把编辑后的全文回写视图字段 `current_code_text`。
    /// 关键——绑定 `text: {{current_code_text}}` 在每次回调后会被重放推回 Code，
    /// 若不回写则以旧值覆盖用户刚敲入的字符；回写后二者一致，`Code::set_text` 对相同文本为 no-op，光标不受扰。
    /// >  残余：编辑区 `Code` 已声明 `draggable` + `drop-target`，选区拖拽（框内移动/跨框复制）
    /// > 走的是同一 `insert_str → @input` 链路，故拖拽结果同样经本回调落进模型，无需额外接线。
    /// 撤销环与文本都落在**当前文档的槽**上（E2 的全局单栈改为每档一份），并顺手记下
    /// 键入后的光标/滚动——此刻 live `Code` 必属当前文档页，故可安全 stash。
    #[callback]
    async fn on_code_input(&mut self, event: &Event) {
        let new_text = event.text();
        let now = Self::now_millis();
        let (path, lang) = self.active_doc_key();
        // 纯光标移动（方向键/Home/End 等）也会随 `handle_key` 返 true 触发 @input，
        // 但携全文未变——此时**不记撤销**（否则空快照污染该档撤销环），仅顺手 stash 光标。
        let unchanged = self.doc_states.iter().find(|s| s.path == path).map(|s| s.text == new_text).unwrap_or(false);
        if !unchanged {
            let synced = doc_apply_input(&mut self.doc_states, &path, &lang, now, &new_text);
            crate::docstore::set_text(&path, synced.clone());
            self.current_code_text = synced;
            // 文本变化后重取成员下拉（面包屑路径分段不受文本影响，无需重算）。
            self.member_options = member_options_of(code_members(&self.current_code_text));
            self.refresh_doc_history_hint();
        }
        self.stash_live_cursor();
        // `.ui` 双向联动：编辑器为权威源，输入即时重建大纲 / 属性表单。
        if self.is_ui_doc() {
            self.refresh_outline();
        }
    }

    ///  Code `@cursorchange`：光标落点变化（移动/编辑/点击定位）实时刷新状态栏行列。
    /// 载荷 `"line:col"`（0 基）→ 显示「行 N · 列 M」（1 基）。与 `@input` 解耦，不入撤销栈。
    #[callback]
    async fn on_cursor_change(&mut self, event: &Event) {
        let payload = event.text();
        if let Some((l, c)) = parse_cursor_payload(&payload) {
            self.status_cursor = format!("行 {} · 列 {}", l + 1, c + 1);
            let (path, lang) = self.active_doc_key();
            doc_stash(&mut self.doc_states, &path, &lang, &self.current_code_text, Some((l, c)), None);
        }
    }

    ///  面包屑横排 Label 点击：在「全路径」与「尾三短段折叠」间切换（IDEA 折叠面包屑同口径）。
    /// 横排降为单枚可点 Label（框架无 data 驱动横向排布容器），分段/打开交互由项目树承载。
    #[callback]
    async fn on_breadcrumb_click(&mut self) {
        self.breadcrumb_expanded = !self.breadcrumb_expanded;
        self.breadcrumb_text = render_breadcrumb(&breadcrumb_segments(&self.current_file_path), self.breadcrumb_expanded);
    }

    ///  成员下拉 `@change`：`event.value` = 选中成员名，把光标/滚动定位到其首次出现行。
    #[callback]
    async fn on_member_change(&mut self, event: &Event) {
        let name = event.text();
        self.reveal_first_occurrence(&name);
        self.status_label = format!("已跳转到成员：{name}");
    }

    ///  切换编辑器软换行：翻转 `code_word_wrap` 字段 → `word_wrap: {{code_word_wrap}}` 声明式
    /// 绑定经回调后重放推达当前页 `Code`（走绑定路、不碰渲染主路径，跨标签统一）。
    #[callback]
    async fn toggle_word_wrap(&mut self) {
        self.code_word_wrap = !self.code_word_wrap;
        self.status_label = if self.code_word_wrap { "已开启自动换行".to_string() } else { "已关闭自动换行".to_string() };
    }

    ///  折叠/展开当前行块：经 `with_widget_by_id::<Code>` 命中当前页实例，调
    /// `toggle_fold_at_cursor`（最内层包含光标的花括号块）。无命中块时状态栏回显提示。
    /// 命令式改 `Code.collapsed` 属既有编辑态字段（与光标/滚动同级），不改渲染主路径。
    #[callback]
    async fn toggle_fold_current(&mut self) {
        let mut folded = false;
        global_api::with_widget_by_id::<Code, _>("editor_code", |code| {
            folded = code.toggle_fold_at_cursor();
        });
        self.status_label = if folded { "已切换当前行块折叠态".to_string() } else { "当前行不在可折叠块内".to_string() };
    }

    ///  跳到首个诊断：读 live `Code` 的 `diagnostic_lines`，取最小行（首处问题）后定位光标。
    /// 当前无外部真实诊断数据源注入（编译器/DSL 校验接线属后续集成），无标记时回显提示。
    #[callback]
    async fn on_jump_first_error(&mut self) {
        let mut diag: Vec<usize> = Vec::new();
        global_api::with_widget_by_id::<Code, _>("editor_code", |code| {
            diag = code.diagnostic_lines.iter().copied().collect();
        });
        match first_diagnostic_line(&diag) {
            Some(line) => {
                self.status_cursor = format!("行 {} · 列 1", line + 1);
                global_api::with_widget_by_id::<Code, _>("editor_code", move |code| {
                    code.cursor_line = line;
                    code.cursor_col = 0;
                    code.current_line = line;
                    code.reveal_cursor();
                });
                self.status_label = format!("已跳到首个问题行：{}", line + 1);
            }
            None => self.status_label = "当前文档无诊断标记".to_string(),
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
            // 设计器写回同样经 `sync_active_text` 落该文档槽（否则切走再切回会被旧槽文本覆盖）。
            self.sync_active_text(canvas.save_text());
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
            // 设计器删除节点经 `sync_active_text` 同落该文档槽，切走再切回不被旧槽覆盖。
            self.sync_active_text(canvas.save_text());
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
            // 拖拽重排的整文档写回同样落该文档槽（内存权威源）。
            self.sync_active_text(canvas.save_text());
            self.status_label = format!("已重排大纲：位置 {} → {}", from, to);
            self.refresh_outline();
        } else {
            self.status_label = format!("重排失败：索引越界({},{})", from, to);
        }
    }

    // ===== 布局代码生成：组件箱插入 / 新建 .ui / 规范化生成并保存 =====

    /// 计算组件插入的父容器 UI 路径与布局标签：
    /// 优先选中的容器；选中 `Window` 时落进其首个布局子件（没有则补一个 `VLayout`）；
    /// 未选中时落进根布局子件或包裹层。
    fn insert_parent_for(&mut self, canvas: &DesignCanvas) -> Option<(String, String)> {
        let sel = self.selected_path.trim();
        let wrapper_tag = canvas.tag_at("");
        if !sel.is_empty() && canvas.node_exists(sel) {
            let tag = canvas.tag_at(sel);
            if tag == "Window" {
                let first = format!("{sel}.0");
                if canvas.node_exists(&first) && canvas.is_container_at(&first) {
                    return Some((first.clone(), canvas.tag_at(&first)));
                }
                let mut c = DesignCanvas::open(&self.current_code_text);
                let v = design::template_text_in_layout_placed("VLayout", "", None);
                if c.insert_child_at(sel, c.child_count_at(sel), &v) {
                    self.sync_active_text(c.save_text());
                    return Some((first, "VLayout".to_string()));
                }
                return None;
            }
            if canvas.is_container_at(sel) {
                return Some((sel.to_string(), tag));
            }
            let parent = DesignCanvas::parent_ui_path(sel);
            return Some((parent.clone(), canvas.tag_at(&parent)));
        }
        if wrapper_tag == "Window" {
            let first = "0".to_string();
            if canvas.node_exists(&first) && canvas.is_container_at(&first) {
                return Some((first.clone(), canvas.tag_at(&first)));
            }
            let mut c = DesignCanvas::open(&self.current_code_text);
            let v = design::template_text_in_layout_placed("VLayout", "", None);
            if c.insert_child_at("", c.child_count_at(""), &v) {
                self.sync_active_text(c.save_text());
                return Some((first, "VLayout".to_string()));
            }
            return None;
        }
        Some((String::new(), wrapper_tag))
    }

    /// 把 catalog 组件模板写入当前 `.ui` 的选中容器，实时生成对应布局代码。
    fn insert_palette_tag(&mut self, tag: &str) {
        if !self.is_ui_doc() {
            self.status_label = "请先打开或新建 `.ui` 布局文件，再插入组件".to_string();
            return;
        }
        let canvas = DesignCanvas::open(&self.current_code_text);
        // 根可能是 `Window`（catalog 不把 Window 计为容器），真正的落点是其布局子件，
        // 由 `insert_parent_for` 统一裁决；此处只校验文档有可解析包裹层。
        if canvas.wrapper_tag().is_none() {
            self.status_label = "插入失败：当前 .ui 无可解析根容器".to_string();
            return;
        }
        let Some((parent_path, parent_tag)) = self.insert_parent_for(&canvas) else {
            self.status_label = "插入失败：无法定位目标容器".to_string();
            return;
        };
        let node_text = design::template_text_in_layout_placed(tag, &parent_tag, None);
        let mut canvas = DesignCanvas::open(&self.current_code_text);
        let at = canvas.child_count_at(&parent_path);
        if canvas.insert_child_at(&parent_path, at, &node_text) {
            self.sync_active_text(canvas.save_text());
            self.selected_path = if parent_path.is_empty() {
                at.to_string()
            } else {
                format!("{parent_path}.{at}")
            };
            self.prop_key.clear();
            self.prop_value.clear();
            self.refresh_outline();
            self.push_output(&format!("设计器：插入组件 {tag} → 容器 {parent_tag}[{parent_path}]"));
            self.status_label = format!("已插入 {tag} 并生成 .ui 布局代码（可点「生成布局代码」校验落盘）");
        } else {
            self.status_label = format!("插入失败：容器 {parent_tag} 不接受该组件");
        }
    }

    /// 按 `Ctrl+Shift+G` / 「生成布局代码」：经框架 CST 规范化当前 `.ui` 文本、跑结构化诊断，
    /// 0 阻断错误才写回 DocStore 并落盘（保证产出的布局文件代码可解析、可运行）。
    fn do_generate_layout_code(&mut self) {
        if !self.is_ui_doc() {
            self.status_label = "当前文档不是 .ui；请先新建或打开布局文件".to_string();
            return;
        }
        let path = self.current_file_path.clone();
        let canonical = huiyu_gui::huiyu_gui_ui::tree::ast::UiDocument::parse(&self.current_code_text).to_styled();
        let diags = huiyu_gui::core::ui::diagnostics::diagnose_ui(&canonical, &path);
        let errs = diags.errors().count();
        let warns = diags.warnings().count();
        if errs > 0 {
            let text = crate::diagnostics::format_issues(&diags);
            self.out_issues = text.clone();
            self.push_output(&format!("布局代码生成中止：{errs} 个阻断错误\n{text}"));
            self.status_label = format!("生成布局代码失败：{errs} 个错误，请先看「问题」页签");
            self.set_out_tab(0);
            return;
        }
        crate::docstore::set_text(&path, canonical.clone());
        match crate::docstore::save_path(&path) {
            Ok(_) => {
                self.sync_active_text(canonical);
                self.refresh_outline();
                self.apply_live_doc();
                self.refresh_doc_history_hint();
                self.push_output(&format!("已生成并保存布局代码：{}（{warns} 警告）", path));
                self.status_label = format!("布局代码已生成并保存：{}（0 错误 · {warns} 警告）", project::file_name_of(&path));
                global_api::notification("布局代码", "已生成并保存 .ui 布局代码", MessageType::Success, 1800);
            }
            Err(e) => {
                self.status_label = format!("布局代码写盘失败：{e}");
            }
        }
    }

    /// 在工程 `<root>/assets/ui/` 下新建标准 `.ui` 布局骨架并立即打开。
    fn do_new_layout_file(&mut self) {
        let root = self.project_root();
        if root.as_os_str().is_empty() || !root.is_dir() {
            self.status_label = "请先通过「选择项目目录」打开真实工程根".to_string();
            return;
        }
        let mut name = self.layout_name_input.trim().to_string();
        if name.is_empty() {
            name = "untitled.ui".to_string();
        }
        name = std::path::Path::new(&name)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled.ui".to_string());
        if !name.to_lowercase().ends_with(".ui") {
            name.push_str(".ui");
        }
        let dir = root.join("assets").join("ui");
        if std::fs::create_dir_all(&dir).is_err() {
            self.status_label = format!("无法创建目录：{}", dir.display());
            return;
        }
        let path = dir.join(&name);
        if path.exists() {
            self.pending_preview = false;
            self.open_file(&path.to_string_lossy());
            self.selected_path = "0".to_string();
            self.refresh_outline();
            self.status_label = format!("文件已存在，直接打开：{}", path.display());
            return;
        }
        let skeleton = "Window {\n    title: \"新窗口\"\n    width: 800px\n    height: 600px\n    background-color: #f5f6f8\n\n    VLayout {\n        width: match_parent\n        height: match_parent\n        space: 8px\n        padding: 12px\n    }\n}\n";
        let canonical = huiyu_gui::huiyu_gui_ui::tree::ast::UiDocument::parse(skeleton).to_styled();
        let path_s = path.to_string_lossy().to_string();
        if let Err(e) = std::fs::write(&path, &canonical) {
            self.status_label = format!("新建 .ui 失败：{e}");
            return;
        }
        crate::docstore::set_text(&path_s, canonical);
        self.pending_preview = false;
        self.open_file(&path_s);
        self.selected_path = "0".to_string();
        self.refresh_outline();
        self.push_output(&format!("已新建 .ui 布局文件：{path_s}"));
        self.status_label = format!("已新建 {}，可从左侧组件箱点选插入组件", name);
    }

    /// 从编辑器当前光标双向定位：`.ui` 的 `@event: "handler"` → Rust 回调实现；
    /// Rust `#[callback] fn` → 工程中绑定该回调的 `.ui` 行（F12 / 「设计 › 转到回调」）。
    fn do_goto_related_symbol(&mut self) {
        // 与 reveal_ui_line 同一寻址口径（with_widget_by_id），并在 live 光标因页重建
        // 尚未恢复时回落到当前文档槽，避免 F12 误读成第 1 行。
        let live = Self::live_code_state().map(|(_, l, c, _)| (l, c));
        let slot = self.doc_states.iter()
            .find(|s| s.path == self.current_file_path)
            .map(|s| (s.cursor_line, s.cursor_col));
        let (line0, col0) = match live {
            Some(pos) if pos != (0, 0) => pos,
            _ => slot.unwrap_or((0, 0)),
        };
        let root = self.project_root();
        if self.is_ui_doc() {
            let handler = callbacks::quoted_handler_at_line(&self.current_code_text, line0)
                .or_else(|| callbacks::symbol_at(&self.current_code_text, line0, col0));
            let Some(handler) = handler.filter(|s| !s.is_empty()) else {
                self.status_label = format!(
                    "第 {} 行没有 @event: \"回调名\"，把光标移到事件绑定行或回调名上再按 F12",
                    line0 + 1
                );
                return;
            };
            let defs = if root.is_dir() { callbacks::cached_rust_defs(&root, false) } else { Vec::new() };
            if let Some(def) = callbacks::index_defs(&defs).get(&handler).cloned() {
                self.reveal_rust_fn(&def.file, def.line, &handler);
            } else {
                self.reveal_ui_line(line0 + 1, Some(&handler));
                self.status_label = format!("未找到回调实现 {handler}；可在 src 中新增 #[callback] async fn {handler}");
            }
            return;
        }
        if !self.current_file_path.to_lowercase().ends_with(".rs") {
            self.status_label = "仅支持从 .ui 事件绑定或 Rust 回调定义按 F12 跳转".to_string();
            return;
        }
        let Some((name, def_line)) = callbacks::rust_fn_near_line(&self.current_code_text, line0) else {
            self.status_label = format!(
                "第 {} 行附近未找到 Rust 函数定义，把光标移到 fn 定义上再按 F12 反查 UI 绑定",
                line0 + 1
            );
            return;
        };
        let mut ui_files = Vec::new();
        crate::diagnostics::collect_ui_files(&root, &mut ui_files);
        for ui in ui_files {
            if let Ok(text) = std::fs::read_to_string(&ui)
                && let Some((line1, _)) = callbacks::ui_lines_for_handler(&text, &name).into_iter().next() {
                    let ui_s = ui.to_string_lossy().to_string();
                    self.pending_preview = false;
                    self.open_file(&ui_s);
                    self.reveal_ui_line(line1, Some(&name));
                    self.pending_reveal = Some((line1, Some(name.clone()), 3));
                    self.status_label = format!("{name}（{} : {def_line}）的 UI 绑定 → {} : {line1}",
                        project::file_name_of(&self.current_file_path), project::file_name_of(&ui_s));
                    return;
                }
        }
        self.status_label = format!("未在工程 .ui 中找到 {} 的事件绑定", name);
    }

    #[callback]
    async fn cb_palette_filter(&mut self, event: &Event) {
        self.palette_query = event.text();
        self.refresh_palette();
    }

    #[callback]
    async fn insert_palette_item(&mut self, key: Value, _item_value: value::ItemValue<PaletteRow>) {
        let Some(tag) = key.as_str().map(|s| s.to_string()) else { return };
        if let Some(index) = self.design_palette.iter().position(|p| p.id == tag) {
            self.selected_palette_index = index;
        }
        self.insert_palette_tag(&tag);
    }

    #[callback]
    async fn insert_selected_palette(&mut self) {
        if let Some(item) = self.design_palette.get(self.selected_palette_index).cloned() {
            self.insert_palette_tag(&item.id);
        }
    }

    #[callback]
    async fn new_layout_file(&mut self) {
        self.do_new_layout_file();
    }

    #[callback]
    async fn generate_layout_code(&mut self) {
        self.do_generate_layout_code();
    }

    #[callback]
    async fn on_right_tab_change(&mut self, _index: usize, _title: String) {
        self.rebuild_callbacks();
    }

    #[callback]
    async fn refresh_callbacks(&mut self) {
        callbacks::clear_def_cache();
        self.rebuild_callbacks();
        self.status_label = format!("已重新扫描 Rust 回调；{}", self.callback_hint);
    }

    /// 「事件 / 回调」树行点击：`key = "{ui_line}|{rust_file}:{rust_line}"`，直达实现或绑定行。
    #[callback]
    async fn goto_callback(&mut self, key: Value, _item_value: value::ItemValue<CallbackRow>) {
        let Some(s) = key.as_str() else {
            self.status_label = "回调行未返回定位键".to_string();
            return;
        };
        self.status_label = format!("定位回调行：{s}");
        let (ui_part, rust_part) = s.split_once('|').unwrap_or((s, ""));
        let ui_line: usize = ui_part.trim().parse().unwrap_or(1);
        let handler = callbacks::quoted_handler_at_line(&self.current_code_text, ui_line.saturating_sub(1));
        if let Some((file, line_s)) = rust_part.rsplit_once(':')
            && let Ok(line) = line_s.parse::<usize>()
                && !file.is_empty() {
                    self.reveal_rust_fn(file, line, handler.as_deref().unwrap_or(""));
                    return;
                }
        self.reveal_ui_line(ui_line, handler.as_deref());
        self.status_label = format!("回调未实现：已定位到 .ui 第 {ui_line} 行绑定{}",
            handler.as_ref().map(|h| format!("（{h}）")).unwrap_or_default());
    }

    #[callback]
    async fn goto_related_symbol(&mut self) {
        self.do_goto_related_symbol();
    }

    // =====  查找替换浮条与全局快捷键回调 =====

    ///  全局快捷键（声明在 `main.ui` 顶层 VLayout）：Ctrl+F 开查找、Ctrl+K 开命令面板、
    /// Esc 关（面板优先，其次查找）、Ctrl+Z/Y 撤销重做（作用于当前 Code 文档）。
    ///
    /// **菜单里写了 `shortcut:` 提示的项都得在这里有分支**：那串提示只是渲染在菜单行尾的
    /// 文本，框架不据它注册按键（与 designer 视图同一口径），故 Ctrl+N/O/S/D/H/Q/B/R 八个
    /// 菜单已承诺的键在此一并接线，动作体直接 `await` 菜单那批回调——不另写一套语义。
    /// 焦点不需让位：框架的 Code/Input 均不处理这类组合键（无原生撤销/换行冲突），
    /// 而它们又都是不改动光标位置的动作。
    /// 其余按键仍忽略，避免打字时频繁命中。
    #[callback]
    async fn on_global_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        match k.as_str() {
            "Ctrl+f" => self.set_find_visible(true),
            "Ctrl+k" => self.set_command_visible(true),
            "Escape" => {
                if self.command_visible {
                    self.set_command_visible(false);
                } else if self.find_visible {
                    self.set_find_visible(false);
                }
            }
            "Ctrl+z" => self.do_undo(),
            "Ctrl+y" => self.do_redo(),
            "Ctrl+n" => self.mode_wizard().await,
            "Ctrl+o" => self.on_menu_open().await,
            "Ctrl+s" => self.on_menu_save().await,
            "Ctrl+h" => self.go_home().await,
            "Ctrl+q" => self.on_menu_exit().await,
            "Ctrl+d" => self.mode_designer().await,
            "Ctrl+b" => self.on_build().await,
            "Ctrl+r" => self.on_run().await,
            // 功能键走框架 `ShortcutKey::F(n).canonical()`，规范名固定大写 F（见 `event/keyboard.rs`），
            // 与字母键的小写口径不同，菜单提示 "Ctrl+F5/Ctrl+F9" 与这里必须逐字一致。
            "Ctrl+F5" => self.on_start_debug().await,
            "Ctrl+F9" => self.on_toggle_breakpoint().await,
            // F12：UI 事件 ↔ Rust 回调双向跳转；Ctrl+Shift+G：规范化生成并保存 .ui 布局代码。
            "F12" => self.goto_related_symbol().await,
            "Ctrl+Shift+g" => self.generate_layout_code().await,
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

    // =====  命令面板浮层回调 =====

    /// 顶栏「搜索命令…」按钮 / Ctrl+K：唤起命令面板（可见时再点=收起，与 Esc 同效）。
    #[callback]
    async fn open_command_palette(&mut self) {
        let vis = !self.command_visible;
        self.set_command_visible(vis);
    }

    /// 唤起/收起命令面板的显式收起入口（浮层「关闭」按钮）。
    #[callback]
    async fn close_command_palette(&mut self) {
        self.set_command_visible(false);
    }

    /// 过滤关键字 Input `@input`：实时按 [`filter_commands`] 重排动作行（不绑 value，避免旧文本推回盖掉刚敲字符）。
    #[callback]
    async fn cb_command_query(&mut self, event: &Event) {
        self.command_query = event.text();
        self.commands = filter_commands(&all_commands(), &self.command_query);
        self.command_query_hint = if self.commands.is_empty() {
            "无匹配命令".to_string()
        } else {
            format!("共 {} 条命令", self.commands.len())
        };
    }

    /// 回车执行「当前过滤结果首项」（无匹配则不动作），与点行等价。
    #[callback]
    async fn run_first_command(&mut self) {
        let id = if let Some(c) = self.commands.first() { c.id.clone() } else {
            self.status_label = "无匹配命令".to_string();
            return;
        };
        self.dispatch_command(&id).await;
    }

    /// 点击某动作行执行：`key` 为 [`CommandItem::id`]（List `@click` 携 `#[key]` 回投）。
    #[callback]
    async fn run_command(&mut self, key: Value, _item_value: value::ItemValue<CommandItem>) {
        let id = key.as_str().unwrap_or("").to_string();
        if id.is_empty() {
            return;
        }
        self.dispatch_command(&id).await;
    }

    /// 命令分发核心：按动作键复用既有回调（切模式 / 打开 / 保存 / 构建·运行·停止 / 查找），
    /// 执行后收起面板。关闭先于执行，保证导航类动作（切视图）收起态不残留。
    async fn dispatch_command(&mut self, id: &str) {
        self.set_command_visible(false);
        match id {
            "mode_editor" => self.mode_editor().await,
            "mode_designer" => self.mode_designer().await,
            "mode_wizard" => self.mode_wizard().await,
            "go_home" => self.go_home().await,
            "file_open_project" => self.on_menu_open().await,
            "file_save" => self.on_menu_save().await,
            "build" => self.on_build().await,
            "run" => self.on_run().await,
            "stop" => self.on_stop().await,
            "find" => self.set_find_visible(true),
            "extract_i18n" => self.do_extract_i18n(),
            _ => self.status_label = format!("未知命令：{id}"),
        }
    }

    /// 扫描当前工程根下全部 `.ui`，抽取**未包 `tr` 的静态待译字面量**，
    /// 去重清单（含出现处）与 `locales/_source.toml` 恒等草稿一并写入「编译输出」页签。
    ///
    /// 工程根取 [`crate::project::get_current_project_root`]（未打开工程回退手填暂存）；
    /// 不做磁盘写入（草稿只呈现、由开发者自行拷贝落盘）——避免设计器动作有意外副作用。
    fn do_extract_i18n(&mut self) {
        let root = crate::project::get_current_project_root()
            .filter(|r| !r.trim().is_empty())
            .unwrap_or_else(|| self.project_root_input.trim().to_string());
        if root.trim().is_empty() {
            self.status_label = "抽取待译串：未打开工程".to_string();
            self.push_output("抽取待译串：未打开工程（请先「打开工程…」）");
            return;
        }
        let list = crate::i18n_extract::extract_from_root(std::path::Path::new(&root));
        self.set_out_tab(1);
        if list.is_empty() {
            self.push_output(&format!("抽取待译串：{root} 下未发现待译文本"));
            self.status_label = "抽取待译串：未发现待译文本".to_string();
            return;
        }
        self.push_output(&format!(
            "== 抽取待译串：{} 条唯一源串（工程根 {root}）==",
            list.len()
        ));
        self.append_output_block(&crate::i18n_extract::render_report(&list));
        self.push_output("-- locales/_source.toml 恒等草稿（右值待替换为译文）--");
        self.append_output_block(&crate::i18n_extract::render_source_draft(&list));
        self.status_label = format!("抽取待译串：{} 条唯一源串", list.len());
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

    #[test]
    fn m43_separator_editor_kind_follows_selected_tag() {
        let item = build_prop_rows("DropdownItem", |_| None);
        let crumb = build_prop_rows("Breadcrumb", |_| None);
        assert!(item.iter().find(|r| r.id == "separator").unwrap().name.starts_with("☑"));
        assert!(crumb.iter().find(|r| r.id == "separator").unwrap().name.starts_with("🔗"));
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
        assert_eq!(tab_bg(2, 2, "#223a55", "#1b1e26"), "#223a55");
        assert_eq!(tab_bg(1, 2, "#223a55", "#1b1e26"), "#1b1e26");
        // 越界索引（如页签 4）不得让任何页亮成选中态
        assert_eq!(tab_bg(0, 4, "#223a55", "#1b1e26"), "#1b1e26");
    }

    /// 运行期输出种子内容必须与原型 `#outLog` 映射行数一致（运行 3）。
    #[test]
    fn out_tab_seeds_have_expected_lines() {
        assert_eq!(OUT_APP_SEED.lines().count(), 3);
    }

    ///  门禁：按时间合批的撤销环入栈，且 undo/redo 逐级回退/前进往返一致。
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

    ///  门禁：命中计数——大小写不敏感、非重叠、空串/无匹配。
    #[test]
    fn count_matches_is_case_insensitive_and_non_overlapping() {
        assert_eq!(count_matches("Hello hello HELLO", "hello"), 3);
        assert_eq!(count_matches("aaa", "aa"), 1);
        assert_eq!(count_matches("abc", ""), 0);
        assert_eq!(count_matches("abc", "z"), 0);
    }

    ///  门禁：前进/后退定位与序号（以 "x foo y foo z" 两处 foo 为例）。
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

    ///  门禁：单替与全替写回正确、计数兼大小写不敏感。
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

    ///  门禁：命令面板过滤——空/纯空白 query 返回全表；命中 `name` 或 `id`（大小写不敏感、含子串）；
    /// 无匹配返回空。钉的是「动作键分发不依赖展示文本」，与 UI 文案解耦。
    #[test]
    fn command_filter_matches_name_id_and_empty() {
        let all = all_commands();
        assert!(!all.is_empty(), "全表应至少含一项动作");
        // 空 / 纯空白 → 全表（trim 后判空）
        assert_eq!(filter_commands(&all, "").len(), all.len());
        assert_eq!(filter_commands(&all, "   ").len(), all.len());
        // 命中展示名子串（中文）
        let build = filter_commands(&all, "构建");
        assert!(build.iter().any(|c| c.id == "build"), "应按展示名命中「构建项目」：{build:?}");
        // 命中动作键（大小写不敏感）
        let by_id = filter_commands(&all, "MODE_DESIGNER");
        assert!(by_id.iter().any(|c| c.id == "mode_designer"), "应按 id 大小写不敏感命中：{by_id:?}");
        // 无匹配 → 空
        assert!(filter_commands(&all, "zzz_不存在_zzz").is_empty());
        // 每项都必须有非空 id（分发依据）与唯一 id（避免键冲突）
        let mut ids: Vec<&str> = all.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.iter().all(|i| !i.is_empty()), "动作键不得为空");
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "动作键应全局唯一");
    }

    ///  门禁：工具箱与属性面板消扣 **catalog 第二来源**——应用侧注册的自定义 tag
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

    ///  门禁：A 通道 `Component {}` 定义块在属性面板**只读呈现**——按文档现场的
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

    ///  门禁：`ui/detached_editor` 视图须已注册且根节点为 `Window`——这是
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

    ///  核心门禁：**切走再切回，该文档的撤销栈完整保留**。
    ///
    /// 钉的是改造前的两处丢态根因——① `open_file` 每次重读磁盘覆盖内存文本；
    /// ② 撤销栈是全局单栈，切标签后 A 的历史被 B 的编辑污染/耗尽。故：
    /// - 切回时磁盘读取闭包以 `panic!` 哨兵代入：一旦实现退回「重读磁盘」立即失败；
    /// - A 撤销耗尽必须返 `None`，绝不借 B 的历史；
    /// - B 的历史与 A 互不干涉，各自逐级回退。
    #[test]
    fn e5_per_doc_undo_stack_survives_tab_switch() {
        let mut states: Vec<DocState> = Vec::new();
        // ① 首次打开 a.rs：无槽 → 读盘建槽（fresh）。
        let ra = doc_resume(&mut states, "a.rs", "rust", || "A0".to_string());
        assert!(ra.fresh, "首次打开应为读盘建槽");
        assert_eq!(ra.text, "A0");
        // ② 在 a 上两次跨批键入（间隔超合批窗）→ 撤销环累积两个编辑前态。
        assert_eq!(doc_apply_input(&mut states, "a.rs", "rust", 1000, "A0x"), "A0x");
        assert_eq!(doc_apply_input(&mut states, "a.rs", "rust", 5000, "A0xy"), "A0xy");
        assert_eq!(doc_slot(&mut states, "a.rs", "rust").undo, vec!["A0".to_string(), "A0x".to_string()]);
        // ③ 记下 a 的光标 / 滚动（对应 live Code 的 stash 时机）。
        doc_stash(&mut states, "a.rs", "rust", "A0xy", Some((1, 4)), Some(120.0));
        // ④ 切到 b.rs 并在其上编辑。
        let rb = doc_resume(&mut states, "b.rs", "rust", || "B0".to_string());
        assert!(rb.fresh && rb.text == "B0");
        doc_apply_input(&mut states, "b.rs", "rust", 6000, "B1");
        // ⑤ 切回 a.rs：磁盘闭包是 panic 哨兵 → 证明走的是内存态（未保存编辑不丢）。
        let back = doc_resume(&mut states, "a.rs", "rust", || panic!("切回已开文档不得重读磁盘"));
        assert!(!back.fresh, "切回已有槽的文档不应是首次建槽");
        assert_eq!(back.text, "A0xy", "切回应保留未保存的内存文本");
        assert_eq!(back.cursor, (1, 4), "切回应保留光标");
        assert_eq!(back.scroll, 120.0, "切回应保留滚动");
        // ⑥ a 的撤销栈完整：逐级回退到原态，再耗尽返 None（不吃 b 的历史）。
        assert_eq!(doc_slot_undo(&mut states, "a.rs", "rust", "A0xy").unwrap(), "A0x");
        assert_eq!(doc_slot_undo(&mut states, "a.rs", "rust", "A0x").unwrap(), "A0");
        assert!(
            doc_slot_undo(&mut states, "a.rs", "rust", "A0").is_none(),
            "a 的历史耗尽必须返 None，不得借他档快照"
        );
        // ⑦ b 的栈独立：仍可撤销自己那一步（未被 a 的操作污染）。
        assert_eq!(doc_slot_undo(&mut states, "b.rs", "rust", "B1").unwrap(), "B0");
        assert!(doc_slot_undo(&mut states, "b.rs", "rust", "B0").is_none());
        // ⑧ a 重做可回补一步。
        assert_eq!(doc_slot_redo(&mut states, "a.rs", "rust", "A0").unwrap(), "A0x");
        // 槽数 = 文档数（无重复建槽）。
        assert_eq!(states.len(), 2, "每文档恰一份槽");
    }

    ///  门禁：光标钳制防越界 + 关标签弃槽后重开按磁盘重建（不带旧历史）。
    #[test]
    fn e5_clamp_cursor_and_slot_lifecycle() {
        // 列按该行字符数夹取、行按总行数夹取。
        assert_eq!(clamp_cursor("abc\nde", 1, 9), (1, 2));
        assert_eq!(clamp_cursor("abc\nde", 9, 9), (1, 2));
        assert_eq!(clamp_cursor("abc", 0, 0), (0, 0));
        // 关标签（`doc_states.retain` 同语义）后重开：读盘、零历史。
        let mut states: Vec<DocState> = Vec::new();
        doc_apply_input(&mut states, "c.rs", "rust", 1000, "dirty");
        states.retain(|s| s.path != "c.rs");
        assert!(states.is_empty(), "关标签即弃槽");
        let re = doc_resume(&mut states, "c.rs", "rust", || "clean".to_string());
        assert!(re.fresh, "重开应重新读盘建槽");
        assert_eq!(re.text, "clean");
        assert_eq!(re.cursor, (0, 0), "弃槽后不留旧光标态");
        assert_eq!(doc_slot(&mut states, "c.rs", "rust").undo.len(), 0, "弃槽后不留旧历史");
    }

    ///  门禁：标签集合签名只随「页集合及其序 / 分屏形态」变化——
    /// 当前选中（`current_file_path`）**不进签名**，故单纯换标签时签名恒定 →
    /// `sync_editor_tabs` 走短路只改选中索引、不重注、不毁页内 `Code` 实例；
    /// 而增删标签、拖拽换页序、改分屏都必须变签名（须走全量重注）。
    #[test]
    fn e5_tabs_signature_tracks_page_set_and_splits() {
        let a = OpenFileItem::new("a.rs", "/p/a.rs");
        let b = OpenFileItem::new("b.rs", "/p/b.rs");
        let files = vec![a.clone(), b.clone()];
        let none: Vec<SplitOpen> = Vec::new();
        assert_eq!(tabs_signature(&files, &none), tabs_signature(&files, &none), "同输入必同签名");
        // 少一个标签 → 签名变。
        assert_ne!(tabs_signature(&files, &none), tabs_signature(std::slice::from_ref(&b), &none), "增删标签必须重注");
        // 页序变化 → 签名变（`set_pages_from_data` 按序建页，页序即页集合的一部分）。
        assert_ne!(tabs_signature(&files, &none), tabs_signature(&[b.clone(), a.clone()], &none), "换页序必须重注");
        // 加分屏存档 → 签名变（副栏页集合变了）。
        let split = vec![SplitOpen { path: "/p/b.rs".to_string(), zone: SplitZone::Right }];
        assert_ne!(tabs_signature(&files, &none), tabs_signature(&files, &split), "分屏形态变化必须重注");
    }

    ///  门禁：设置对话框切换主题时，整屏语义色 `{{c_*}}` 随全局 Theme 单源换发。
    /// 无头直调 `refresh_theme_colors`（不依赖窗口/渲染），钉住 light↔dark_gray 两套语义色
    /// 互异且回显主题名——这是「白色主题整屏跟随」的核心逻辑（GUI 点击链路复用 example 已验证
    /// 的 `set_theme_by_name + request_redraw`，此处只测设计器新增的色映射）。
    #[test]
    fn e9_refresh_theme_colors_follows_active_theme() {
        // 白色主题：浅背景 + 深文字（light 预设 background #f2f3f5 / on_surface #303133，Element Plus）。
        assert!(set_theme_by_name("light"), "light 应已预注册");
        let mut light = WorkbenchView::default();
        light.refresh_theme_colors();
        assert_eq!(light.c_bg, "#f2f3f5", "light 背景色");
        assert_eq!(light.c_text, "#303133", "light 表面文字色");
        assert_eq!(light.theme_text, "light", "回显当前主题名");

        // 深灰主题：深背景 + 浅文字（dark_gray 预设 background #141414 / on_surface #e5eaf3，Element Plus 暗色）。
        assert!(set_theme_by_name("dark_gray"), "dark_gray 应已预注册");
        let mut dark = WorkbenchView::default();
        dark.refresh_theme_colors();
        assert_eq!(dark.c_bg, "#141414", "dark_gray 背景色");
        assert_eq!(dark.c_text, "#e5eaf3", "dark_gray 表面文字色");
        assert_eq!(dark.theme_text, "dark_gray");

        // 两套语义色必须整体翻转（背景/文字互斥），钉住「整屏跟随」而非局部漏换。
        assert_ne!(light.c_bg, dark.c_bg, "切主题背景必须换发");
        assert_ne!(light.c_text, dark.c_text, "切主题文字必须换发");
        assert_ne!(light.c_panel, dark.c_panel, "面板色应随主题派生而变");
    }

    ///  门禁：脏态判定（内存文本 vs 落盘基准）与保存转非脏；标签标题 `●`/`📌` 前缀次序。
    #[test]
    fn e8_dirty_state_and_tab_display_prefix() {
        let mut states: Vec<DocState> = Vec::new();
        // 首次建槽：磁盘初文即落盘基准 → 非脏。
        doc_resume(&mut states, "a.rs", "rust", || "A0".to_string());
        assert!(!doc_is_dirty(&states, "a.rs"), "刚读盘未编辑应非脏");
        // 编辑 → 转脏。
        doc_apply_input(&mut states, "a.rs", "rust", 1000, "A0x");
        assert!(doc_is_dirty(&states, "a.rs"), "编辑后应转脏");
        // 保存：以当前内存文本为基准 → 转非脏。
        doc_mark_saved(&mut states, "a.rs", "rust", "A0x");
        assert!(!doc_is_dirty(&states, "a.rs"), "保存后应非脏");
        // 未知路径恒非脏（无槽）。
        assert!(!doc_is_dirty(&states, "nope.rs"), "无槽路径不判脏");
        // 标题前缀：脏 `● `、固定 `📌 `，图钉在外圆点在内。
        assert_eq!(tab_display("a.rs", false, false), "a.rs");
        assert_eq!(tab_display("a.rs", true, false), "● a.rs");
        assert_eq!(tab_display("a.rs", false, true), "📌 a.rs");
        assert_eq!(tab_display("a.rs", true, true), "📌 ● a.rs");
    }

    ///  门禁：`@cursorchange` 载荷 `"line:col"`（0 基）解析；无冒号/非数字返 None。
    #[test]
    fn e8_parse_cursor_payload() {
        assert_eq!(parse_cursor_payload("0:0"), Some((0, 0)));
        assert_eq!(parse_cursor_payload("12:7"), Some((12, 7)));
        assert_eq!(parse_cursor_payload(" 3 : 4 "), Some((3, 4)));
        assert_eq!(parse_cursor_payload("no_colon"), None);
        assert_eq!(parse_cursor_payload("a:1"), None);
        assert_eq!(parse_cursor_payload("1:b"), None);
    }

    ///  门禁：「关闭右侧 / 关闭其他」索引计算跳过固定标签、升序、锚点自身不入选。
    #[test]
    fn e11_close_right_and_others_skip_pinned() {
        // 5 个标签，索引 2 固定。
        let pinned = [false, false, true, false, false];
        // 以 0 为锚关右侧：1..5 中跳过固定的 2 → [1,3,4]。
        assert_eq!(indices_to_close_right(5, 0, &pinned), vec![1, 3, 4]);
        // 以 3 为锚关右侧：仅 4。
        assert_eq!(indices_to_close_right(5, 3, &pinned), vec![4]);
        // 末位为锚关右侧：空。
        assert!(indices_to_close_right(5, 4, &pinned).is_empty());
        // 以 0 为锚关其他：除 0 外未固定的 1,3,4（跳过固定的 2）。
        assert_eq!(indices_to_close_others(5, 0, &pinned), vec![1, 3, 4]);
        // 无固定时关其他含全部非锚。
        let none = [false; 3];
        assert_eq!(indices_to_close_others(3, 1, &none), vec![0, 2]);
    }

    ///  门禁：面包屑分段——反斜杠归一、末段为文件名、累计全路径逐段拼接、空路径返空。
    #[test]
    fn e6_breadcrumb_segments() {
        let segs = breadcrumb_segments("C:\\proj\\src\\main.rs");
        assert_eq!(segs.len(), 4);
        assert_eq!(segs[0], ("C:".to_string(), "C:".to_string()));
        assert_eq!(segs[1], ("proj".to_string(), "C:/proj".to_string()));
        assert_eq!(segs[3], ("main.rs".to_string(), "C:/proj/src/main.rs".to_string()));
        assert!(breadcrumb_segments("").is_empty());
        assert!(breadcrumb_segments("///").is_empty());
    }

    ///  门禁：成员提取——Rust 关键字后标识符去重、`.ui` 顶层大写标签命中。
    #[test]
    fn e6_code_members_extraction() {
        let rs = "pub fn run() {}\nstruct Foo { }\n    fn helper() {}\nfn run() {}";
        let m = code_members(rs);
        assert!(m.contains(&"run".to_string()), "fn run 应命中：{m:?}");
        assert!(m.contains(&"Foo".to_string()), "struct Foo 应命中：{m:?}");
        assert!(m.contains(&"helper".to_string()), "缩进 fn helper 应命中：{m:?}");
        assert_eq!(m.iter().filter(|x| *x == "run").count(), 1, "重复名应去重");
        // `.ui` DSL：顶层 `Button {` 命中、小写属性行不命中。
        let ui = "Window {\n  Button { text: \"hi\" }\n}\n";
        let mu = code_members(ui);
        assert!(mu.contains(&"Window".to_string()), "Window 标签应命中：{mu:?}");
        assert!(mu.contains(&"Button".to_string()), "Button 标签应命中：{mu:?}");
    }

    ///  门禁：面包屑横排文本——空路径返样例提示、≤3 段不折、>3 段折叠留尾 3、展开态留全。
    #[test]
    fn e6_render_breadcrumb_collapse() {
        // 空分段（内置样例）→ 固定提示。
        assert!(render_breadcrumb(&[], false).contains("内置样例"));
        let s = |n: &str| (n.to_string(), format!("/p/{n}"));
        // 3 段：未折叠也全展示（不 >3）。
        let three = vec![s("a"), s("b"), s("main.rs")];
        let t3 = render_breadcrumb(&three, false);
        assert!(t3.contains("a › b › main.rs"), "3 段应全展示：{t3}");
        assert!(!t3.contains('…'), "≤3 段不加省略前缀：{t3}");
        // 5 段：折叠态只留尾 3（c/d/main.rs）+ `… › ` 前缀，丢弃 a、b。
        let five = vec![s("a"), s("b"), s("c"), s("d"), s("main.rs")];
        let f5 = render_breadcrumb(&five, false);
        assert!(f5.starts_with("… › c › d › main.rs"), "折叠留尾 3：{f5}");
        assert!(!f5.contains("> a") && !f5.contains("a ›"), "折叠丢弃首段：{f5}");
        // 展开态：全 5 段、无省略前缀。
        let e5 = render_breadcrumb(&five, true);
        assert!(e5.contains("a › b › c › d › main.rs"), "展开留全：{e5}");
        assert!(!e5.starts_with('…'), "展开不加省略前缀：{e5}");
    }

    ///  门禁：成员名 → Select 选项（label=value=原名、顺序保持、空输入返空）。
    #[test]
    fn e6_member_options_mapping() {
        let opts = member_options_of(vec!["run".to_string(), "Foo".to_string()]);
        assert_eq!(opts.len(), 2);
        assert_eq!(opts[0].label, "run");
        assert_eq!(opts[0].value, "run");
        assert_eq!(opts[1].label, "Foo");
        assert!(member_options_of(Vec::new()).is_empty());
    }

    ///  门禁：跳首个诊断取最小行号；空集返 None。
    #[test]
    fn e10_first_diagnostic_line() {
        assert_eq!(first_diagnostic_line(&[7, 2, 5]), Some(2));
        assert_eq!(first_diagnostic_line(&[0]), Some(0));
        assert_eq!(first_diagnostic_line(&[]), None);
    }

    ///  门禁：预览标签复用只命中「处于预览态、未固定、且路径不同于待开文件」的首个标签；
    /// 路径相同（重复单击同一文件）返 None（走原地高亮而非替换）。
    #[test]
    fn e11_preview_tab_reuse_single_slot() {
        let mk = |name: &str, path: &str, preview: bool, pinned: bool| OpenFileItem {
            value: name.to_string(),
            name: name.to_string(),
            path: path.to_string(),
            tag: String::new(),
            time: String::new(),
            pinned,
            preview,
        };
        // 一枚永久 + 一枚预览（b.rs）+ 一枚固定的预览态标签（c.rs）。
        let files = vec![
            mk("a.rs", "/p/a.rs", false, false),
            mk("b.rs", "/p/b.rs", true, false),
            mk("c.rs", "/p/c.rs", true, true),
        ];
        // 打开新文件 d.rs：应复用未固定的预览标签 b.rs（索引 1），跳过固定的 c.rs。
        assert_eq!(preview_reuse_index(&files, "/p/d.rs"), Some(1));
        // 再次单击已处于预览标签的 b.rs 本身：路径相同 → 不复用（None）。
        assert_eq!(preview_reuse_index(&files, "/p/b.rs"), None);
        // 无预览标签时返 None。
        let perm = vec![mk("a.rs", "/p/a.rs", false, false)];
        assert_eq!(preview_reuse_index(&perm, "/p/d.rs"), None);
    }

    /// 门禁：工具条 / 输出工具窗所有 `{{c_*}}` 语义色绑定都必须在 WorkbenchView 有同名字段，
    /// 且不得出现遗留的 `disabled: true` 或 `:hover` 与常态同色的假悬停。
    #[test]
    fn main_ui_semantic_color_bindings_all_exist_on_view() {
        let ui = include_str!("../../assets/ui/main.ui");
        let src = include_str!("workbench.rs");
        let mut fields = std::collections::HashSet::new();
        for line in src.lines() {
            if let Some(rest) = line.trim().strip_prefix("pub ")
                && let Some((name, _)) = rest.split_once(':') {
                    fields.insert(name.trim().to_string());
                }
        }
        let mut checked = 0;
        for line in ui.lines().filter(|l| !l.trim_start().starts_with('#')) {
            for chunk in line.split("{{").skip(1) {
            let Some(end) = chunk.find("}}") else { continue };
            let field = chunk[..end].trim();
            if !field.starts_with("c_") {
                continue;
            }
            assert!(fields.contains(field), "main.ui 引用了不存在的视图字段 {{{{{field}}}}}");
            checked += 1;
            }
        }
        assert!(checked >= 40, "语义色绑定过少，got {checked}");
    }

    /// 门禁：主工作台 DSL 的组件箱、布局代码生成与回调关联入口都已在源侧接线。
    #[test]
    fn main_ui_wires_layout_generation_and_callback_navigation() {
        let ui = include_str!("../../assets/ui/main.ui");
        let src = include_str!("workbench.rs");
        for token in [
            "id: \"design_palette\"", "data: {{design_palette}}", "@click: \"insert_palette_item\"",
            "data: {{callbacks}}", "@click: \"goto_callback\"", "@click: \"goto_related_symbol\"",
            "@click: \"new_layout_file\"", "@click: \"generate_layout_code\"",
            "@click: \"refresh_callbacks\"", "@change: \"on_right_tab_change\"",
        ] {
            assert!(ui.contains(token), "main.ui 缺少入口 {token}");
        }
        for cb in [
            "insert_palette_item", "goto_callback", "goto_related_symbol",
            "new_layout_file", "generate_layout_code", "refresh_callbacks", "on_right_tab_change",
        ] {
            assert!(src.contains(&format!("async fn {cb}(")), "WorkbenchView 缺少回调 {cb}");
        }
    }

    /// 门禁：CRLF 源文件的行定位不得因行尾字节长度漂移而落到前一行。
    #[test]
    fn reveal_byte_range_handles_crlf_and_lf() {
        let crlf = "    #[callback]\r\n    async fn on_refresh(&mut self) {\r\n";
        let (s, e, col) = reveal_byte_range(crlf, 2, Some("on_refresh")).unwrap();
        assert_eq!(&crlf[s..e], "on_refresh");
        assert_eq!(col, 13);
        let lf = crlf.replace("\r\n", "\n");
        let (s, e, col) = reveal_byte_range(&lf, 2, Some("on_refresh")).unwrap();
        assert_eq!(&lf[s..e], "on_refresh");
        assert_eq!(col, 13);
    }

    /// 门禁：新建 `.ui` 骨架必须可被框架 CST 规范化且 0 诊断，作为布局代码生成的基线。
    #[test]
    fn generated_layout_skeleton_is_valid_cst_and_lint_clean() {
        let skeleton = "Window {\n    title: \"新窗口\"\n    width: 800px\n    height: 600px\n    background-color: #f5f6f8\n\n    VLayout {\n        width: match_parent\n        height: match_parent\n        space: 8px\n        padding: 12px\n    }\n}\n";
        let canonical = huiyu_gui::huiyu_gui_ui::tree::ast::UiDocument::parse(skeleton).to_styled();
        let diags = huiyu_gui::core::ui::diagnostics::diagnose_ui(&canonical, "untitled.ui");
        assert_eq!(diags.errors().count(), 0, "骨架不得有阻断诊断: {diags:?}");
        let canvas = DesignCanvas::open(&canonical);
        assert_eq!(canvas.top_count(), 1, "骨架应含一个 VLayout 顶层容器");
        assert_eq!(canvas.tag_at("0"), "VLayout");
        assert!(callbacks::parse_ui_bindings(&canonical).is_empty());
    }

    /// 门禁：Gui 脚手架产出的 `.ui` 事件绑定必须能在同工程 Rust 源码中找到 `#[callback]` 实现。
    #[test]
    fn scaffold_gui_project_links_ui_binding_to_rust_callback() {
        let root = std::env::temp_dir().join("huiyu-scaffold-callback-link");
        let _ = std::fs::remove_dir_all(&root);
        crate::scaffold::create_project(&root, "cb_demo", crate::scaffold::ProjectKind::Gui).unwrap();
        let ui = std::fs::read_to_string(root.join("assets/ui/main.ui")).unwrap();
        let bindings = callbacks::parse_ui_bindings(&ui);
        assert!(bindings.iter().any(|b| b.handler == "on_refresh"), "脚手架 .ui 应含 on_refresh 绑定");
        let defs = callbacks::scan_rust_callbacks(&root);
        let resolved = callbacks::resolve_bindings(&bindings, &defs);
        assert!(resolved.iter().all(|r| r.def.is_some()), "全部脚手架绑定都应解析到 #[callback]: {resolved:?}");
        assert!(std::fs::read_to_string(root.join("assets/ui/main.ui")).unwrap().contains("{{status_text}}"));
        let _ = std::fs::remove_dir_all(&root);
    }

}
