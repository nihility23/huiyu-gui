//! 项目文件系统浏览（Phase 3）：用 `std::fs` 递归扫描选定目录，产出可在 Tree 组件
//! 渲染的 [`ProjectNode`] 树。语言推断与文本读取已归框架（`CodeLang::from_path` /
//! `common::util::file_util::read_text_file`），本模块不再自造。
//!
//! 桌面运行期有 `FsAssetProvider`，进程可直接读磁盘，无需资源内嵌。为避免 `target/`
//! `.git/` 等巨型目录拖垮 UI，扫描时跳过这些目录、限制递归深度与单目录条目数。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use huiyu_gui::core::app::nav_context;

/// 跨视图传值已归框架导航上下文袋（`huiyu_gui::core::app::nav_context`， L8）：
/// 存储与锁在框架侧，本模块只提供本工程两个语义键的薄封装（键名带 `designer.` 前缀避免撞名）。
///
/// - `PENDING_ROOT_KEY`：首页 → 工作台的一次性待打开工程根（消费式 `take`）。首页经
///   `Application::navigate_to_view_in_place_with("ui/main", PENDING_ROOT_KEY, root)` 写入并导航，
///   工作台 `on_create` 经 [`take_pending_project_root`] 取回即清。
/// - `CURRENT_ROOT_KEY`：当前已打开工程根（持久式 `get`）。工作台 `do_open_project` 打开后置备，
///   从 ②设计/③向导 原地导航回工作台时 `on_create` 据此重扫项目树，避免返回后项目树丢失。
pub const PENDING_ROOT_KEY: &str = "designer.pending_project_root";
const CURRENT_ROOT_KEY: &str = "designer.current_project_root";

/// 工作台取出并清空待打开的工程根（取后即消费，避免下次进入工作台重复打开）。
pub fn take_pending_project_root() -> Option<String> {
    nav_context::take(PENDING_ROOT_KEY)
}

/// 记录当前已打开的工程根（工作台成功打开工程时调用）。
pub fn set_current_project_root(path: &str) {
    nav_context::set(CURRENT_ROOT_KEY, path);
}

/// 读取当前工程根克隆（不清除）——供工作台重建时恢复项目树。
pub fn get_current_project_root() -> Option<String> {
    nav_context::get(CURRENT_ROOT_KEY)
}

/// 最近真实打开过的工程根持久化文件（`<exe>/data/recent_projects.txt`），与 `skin.txt` 同目录。
fn recent_projects_file() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("recent_projects.txt")
}

/// 读回最近工程根（自动剔除已不存在目录并去重，最多 8 条）。
pub fn load_recent_roots() -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(recent_projects_file()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let p = canonical_root_str(line.trim());
        if p.is_empty() || out.iter().any(|x| x == &p) {
            continue;
        }
        if Path::new(&p).is_dir() {
            out.push(p);
            if out.len() >= 8 {
                break;
            }
        }
    }
    out
}

/// 规范化工程根为不带 Windows `\\?\` 长路径前缀的绝对路径（避免同一目录被记成两条最近项目）。
pub fn canonical_root_str(path: &str) -> String {
    let s = std::path::Path::new(path)
        .canonicalize()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.to_string());
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

/// 打开/创建工程后记录真实工程根（最近者置顶）。
pub fn remember_project_root(root: &str) {
    let p = canonical_root_str(root.trim());
    if p.is_empty() || !Path::new(&p).is_dir() {
        return;
    }
    let mut roots = vec![p.to_string()];
    for old in load_recent_roots() {
        if old != p && roots.len() < 8 {
            roots.push(old);
        }
    }
    let file = recent_projects_file();
    if let Some(parent) = file.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        tracing::warn!("[Project] 创建最近工程目录失败（{}）：{}", parent.display(), e);
        return;
    }
    if let Err(e) = std::fs::write(&file, roots.join("\n")) {
        tracing::warn!("[Project] 写入最近工程清单失败（{}）：{}", file.display(), e);
    }
}

/// 新建向导上次使用的父目录持久化文件（`<exe>/data/last_wizard_parent.txt`）。
fn wizard_parent_file() -> PathBuf {
    recent_projects_file().with_file_name("last_wizard_parent.txt")
}

/// 读回上次新建项目父目录；首次使用且本机有 E: 盘时默认 `E:/huiyu`，否则 `~/Projects`。
pub fn load_wizard_parent() -> String {
    if let Ok(text) = std::fs::read_to_string(wizard_parent_file()) {
        let p = text.trim();
        if !p.is_empty() {
            return p.to_string();
        }
    }
    if Path::new("E:/").is_dir() {
        return "E:/huiyu".to_string();
    }
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    format!("{}/Projects", home.replace('\\', "/"))
}

/// 记住本次新建项目使用的父目录。
pub fn save_wizard_parent(parent: &str) {
    let p = parent.trim();
    if p.is_empty() {
        return;
    }
    let file = wizard_parent_file();
    if let Some(dir) = file.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        tracing::warn!("[Project] 创建向导偏好目录失败（{}）：{}", dir.display(), e);
        return;
    }
    let _ = std::fs::write(&file, p);
}

/// 判断目录是否像一个真实 Huiyu/Rust 工程（含 `Cargo.toml` 或 `.ui` 文件）。
/// 仅作友好提醒，不阻断打开任意目录。
pub fn has_project_marker(root: &Path) -> bool {
    if root.join("Cargo.toml").is_file() {
        return true;
    }
    for sub in ["assets/ui", "ui", "res/ui"] {
        let dir = root.join(sub);
        if let Ok(entries) = std::fs::read_dir(dir)
            && entries.flatten().any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("ui"))
        {
            return true;
        }
    }
    false
}

/// Tree 组件的行节点数据（`#[derive(FieldAccessor)]` 生成 `FieldGettable`，经 tree.rs 的
/// blanket `impl<T: FieldGettable> TreeItemData for T` 自动获得树节点能力）。
/// 约定：`key()` 取名为 `id`（或 `key`）的字段、`display_value()` 取名为 `name` 的字段——
/// 故 `#[key] id` 存绝对路径（点击回调回传，用于打开文件），`name` 存纯显示文本（不含图标）。
/// `icon` 存图片资源路径，由 Tree 的 `node_icon_path`（读 `icon` 字段）在行首绘制 PNG 图标。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct ProjectNode {
    #[key]
    pub id: String,
    pub name: String,
    /// 行首图标资源路径（现有 PNG，如 `assets/image/folder.png`）；空则 Tree 不绘图标。
    pub icon: String,
    pub children: Vec<ProjectNode>,
}

/// 需要跳过的目录名（版本库/构建产物/依赖缓存等，扫描代价大且非用户工程内容）。
const SKIP_DIRS: &[&str] = &[
    "target", ".git", ".idea", ".vscode", "node_modules", "dist", "build",
    "__pycache__", ".cargo", "out", ".next",
];

/// 递归深度上限与单目录条目上限，双约束防止极端目录把侧栏卡死。
const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 200;

/// 扫描目录生成节点树（目录在前、文件在后，各按名称排序）。
pub fn scan_dir(dir: &Path, depth: usize) -> Vec<ProjectNode> {
    let mut nodes = Vec::new();
    if depth > MAX_DEPTH {
        return nodes;
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return nodes,
    };
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        let name = match p.file_name().map(|n| n.to_string_lossy().to_string()) {
            Some(n) => n,
            None => continue,
        };
        // 用 DirEntry::file_type 判目录：Windows 上它直接取 readdir 已返回的条目类型，
        // 不再对每个条目补一次 path().is_dir() 的 stat 系统调用（叠 Defender 实时扫描时，
        // 冷启动整树逐条目 stat 正是「第一次打开项目树加载慢」的主因）。异常回退到 is_dir。
        let is_dir = entry
            .file_type()
            .map(|ft| ft.is_dir())
            .unwrap_or_else(|_| p.is_dir());
        if is_dir {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            dirs.push((name, p));
        } else {
            files.push((name, p));
        }
    }
    dirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

    for (name, p) in dirs.into_iter().take(MAX_ENTRIES) {
        let children = scan_dir(&p, depth + 1);
        nodes.push(ProjectNode {
            id: p.to_string_lossy().to_string(),
            name,
            icon: "assets/image/folder.png".to_string(),
            children,
        });
    }
    for (name, p) in files.into_iter().take(MAX_ENTRIES) {
        nodes.push(ProjectNode {
            id: p.to_string_lossy().to_string(),
            icon: file_icon(&p).to_string(),
            name,
            children: Vec::new(),
        });
    }
    nodes
}

/// 按文件扩展名选现有 PNG 图标：代码/配置/标记类用 `code.png`，其余用 `document.png`。
fn file_icon(path: &Path) -> &'static str {
    const CODE_EXTS: &[&str] = &[
        "rs", "toml", "md", "json", "html", "htm", "css", "js", "ts", "jsx", "tsx",
        "py", "c", "h", "cpp", "hpp", "java", "kt", "go", "swift", "xml", "yaml", "yml", "ini", "sh", "ps1",
    ];
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if CODE_EXTS.contains(&ext.as_str()) {
        "assets/image/code.png"
    } else {
        "assets/image/document.png"
    }
}

// ==================== 项目树后台扫描（C4：scan_dir 移出 UI 线程） ====================
//
// 存在理由：[`scan_dir`] 的同步递归 `fs::read_dir` 曾在 UI 线程直接跑——大工程根下
// 每个条目还要付一次 `is_dir()` stat（Windows 上叠 Defender 实时扫描，单次可达 0.1ms+），
// 实测打开 workspace 根**三分钟未完成一次扫描**，整个窗口无响应（基线日志中完成打点始终缺失）。
// 改为「提交 → 后台线程跑 → 按代次回投 → 帧 tick 取回」：与 `logcat::snapshot`、
// `screenshot::take_pending`、`task::spawn` 同一仓内既有回投模式，框架不代管重绘。
//
// 代次（generation）语义：每次提交令 `GEN` +1 并作为在途槽键；提交新扫描即作废旧结果
// （连点「打开工程」只落最后一次），视图重建后的新实例凭同一 `GEN` 仍能取回在途结果。

/// 最近一次提交的扫描代次（`submit_project_scan` 自增；0 = 从未提交）。
static SCAN_GEN: AtomicU64 = AtomicU64::new(0);

/// 在途扫描槽：`(代次, 完成标志, 结果)`。后台线程完成后**仅当代次仍是自己那次提交**才写
/// 标志与结果（新提交覆盖槽后旧线程作废，不会把过期树喂给新代次）；
/// [`take_scan_result`] 取走即清空，天然一次性消费。
static SCAN_INFLIGHT: Mutex<Option<(u64, Arc<AtomicBool>, Vec<ProjectNode>)>> = Mutex::new(None);

/// 最近一次提交扫描的**有效工程根**（供 tick 回填时组装提示文案，与结果同代次）。
static SCAN_ROOT: Mutex<String> = Mutex::new(String::new());

/// 提交一次工程根后台扫描：起线程跑 [`scan_dir`]，结果按代次回投给帧 tick。
///
/// 立即返回（零阻塞）；同一时刻至多一条在途扫描，新提交会覆盖旧槽——旧线程仍会跑完，
/// 但其代次已不被 [`take_scan_result`] 认可，天然作废。HYGUI_PERF 门控下 `designer.scan_dir`
/// 打点随扫描在后台线程输出（耗时即真实磁盘遍历时长）。
pub fn submit_project_scan(root: &str) {
    let gid = SCAN_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let done = Arc::new(AtomicBool::new(false));
    let root = root.to_string();
    *SCAN_ROOT.lock().unwrap_or_else(|p| p.into_inner()) = root.clone();
    {
        let mut slot = SCAN_INFLIGHT.lock().unwrap_or_else(|p| p.into_inner());
        *slot = Some((gid, done.clone(), Vec::new()));
    }
    std::thread::spawn(move || {
        let t_scan = huiyu_gui::core::common::perf::enabled()
            .then(std::time::Instant::now);
        let nodes = scan_dir(Path::new(&root), 0);
        let n = nodes.len();
        if let Some(t_scan) = t_scan {
            huiyu_gui::core::common::perf::mark(
                "designer.scan_dir",
                t_scan.elapsed().as_micros(),
                &format!("top_entries={},root={}", n, root),
            );
        }
        if let Ok(mut slot) = SCAN_INFLIGHT.lock() {
            // 代次守卫：提交过更新扫描则本次结果作废（新槽的完成标志恒 false、由其线程自行置位）。
            if slot.as_ref().map(|(g, _, _)| *g == gid) == Some(true)
                && let Some((_, flag, result)) = slot.as_mut() {
                    *result = nodes;
                    flag.store(true, Ordering::SeqCst);
                }
        }
    });
}

/// 帧 tick 取回：在途扫描已完成且代次仍是最新时取走结果（一次性），否则 `None`。
///
/// 每帧成本：一次原子读 + 至多一次锁——未完成即早退，符合本仓 tick「脏才写字段」惯例。
pub fn take_scan_result() -> Option<Vec<ProjectNode>> {
    let gid = SCAN_GEN.load(Ordering::SeqCst);
    if gid == 0 {
        return None;
    }
    let slot = SCAN_INFLIGHT.lock().unwrap_or_else(|p| p.into_inner());
    let finished = slot.as_ref().map(|(g, flag, _)| *g == gid && flag.load(Ordering::SeqCst));
    drop(slot);
    if finished != Some(true) {
        return None;
    }
    let taken = SCAN_INFLIGHT.lock().unwrap_or_else(|p| p.into_inner()).take();
    taken.filter(|(g, _, _)| *g == gid).map(|(_, _, v)| v)
}

/// 最近一次提交扫描的有效工程根（与 [`take_scan_result`] 回填的结果同代次）。
pub fn scanned_root() -> String {
    SCAN_ROOT.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// 打开文档列表项（编辑器页顶部「已打开编辑器」List 的数据）。
/// List 显示走 `display_value()` → 约定读取 `value` 字段（见 list.rs），故文件名放 `value`；
/// `path` 存绝对路径，点击回传 index 后据此重新载入文件内容到 Code。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct OpenFileItem {
    pub value: String,
    /// 显示名（与 `value` 镜像）：模板 `$name` 字段回退不统一，显式提供保证各 List 行稳定渲染。
    pub name: String,
    pub path: String,
    /// 类型徽标芯片文本（首页最近项目行：「Rust」/「.ui」；编辑器已打开列表不用）。
    pub tag: String,
    /// 最近打开时间描述（首页最近项目行：「今天 10:24」等；空则不显）。
    pub time: String,
    ///  标签是否固定（pin）：固定标签不被「关闭其他/右侧」与预览式自动关闭波及，
    /// 标题前缀 `📌 `。默认 false。
    pub pinned: bool,
    ///  标签是否为「预览态」（双击树短暂打开、再点其他文件即被复用替换）：
    /// 标题以斜体语义呈现（此处仅内部标记）。默认 false。
    pub preview: bool,
}
impl OpenFileItem {
    pub fn new(name: &str, path: &str) -> OpenFileItem {
        OpenFileItem { value: name.to_string(), name: name.to_string(), path: path.to_string(), ..Default::default() }
    }
    /// 带类型芯片与时间文本的构造（首页最近项目专用）。
    pub fn with_meta(name: &str, path: &str, tag: &str, time: &str) -> OpenFileItem {
        OpenFileItem {
            value: name.to_string(),
            name: name.to_string(),
            path: path.to_string(),
            tag: tag.to_string(),
            time: time.to_string(),
            ..Default::default()
        }
    }
}

/// 从路径取文件名（末段），无路径分隔时返回原串。
pub fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

// ====================  Include 引用图 ====================
//
// 工程视图「多文件浏览」已由 [`scan_dir`] 提供；本节补 `Include { src: "..." }` **引用图**：
// 对一个工程根下所有 `.ui` 文件，解析其 Include 出边，据此回答两问——
//   ① 当前片段「正被 N 处引用」（入边，防误改公共片段）；
//   ② 当前片段「引用了哪些片段」（出边，供被引片段跳转打开）。
// 解析与路径归一均为**纯文本/纯字符串逻辑**，可完整无头单测（[`IncludeGraph::from_files`] 注入
// (路径,内容) 对，无需真实磁盘）；`src` 相对**引用方文件所在目录**解析，与框架
// `huiyu_gui_ui::tree::include` 展开语义一致。

/// 路径分隔统一为 `/`（Windows 反斜杠转换；斜杠在 Windows 文件 API 同样可用）。
pub fn norm_path_sep(path: &str) -> String {
    path.replace('\\', "/")
}

/// 反向：把统一斜杠路径转回当前平台原生分隔符（引用图内部以 `/` 存键，回填 Tree 行
/// / 文件 API 时需转回原生风格，与 [`scan_dir`] 的 `to_string_lossy` 项目树路径保持一致）。
pub fn to_native_path(path: &str) -> String {
    if std::path::MAIN_SEPARATOR == '/' {
        return path.to_string();
    }
    path.replace('/', "\\")
}

/// 以引用方文件路径 `includer` 所在目录为基准解析 Include `src`，归一 `.`/`..`/重复 `/`，
/// 返回统一斜杠路径。与框架展开「相对当前 .ui 文件所在目录」同义。
pub fn normalize_include_path(includer: &str, src: &str) -> String {
    let includer_n = norm_path_sep(includer);
    let src_n = norm_path_sep(src);
    let mut segs: Vec<&str> = Vec::new();
    for comp in includer_n.split('/') {
        if comp == "." || comp.is_empty() {
            continue;
        }
        if comp == ".." {
            segs.pop();
        } else {
            segs.push(comp);
        }
    }
    if segs.len() > 1 {
        segs.pop(); // 去末段文件名，留引用方所在目录
    }
    for comp in src_n.split('/') {
        match comp {
            "." | "" => {}
            ".." => {
                segs.pop();
            }
            c => segs.push(c),
        }
    }
    segs.join("/")
}

/// 从单个 `Include { ... }` 块体解析被引路径：支持 `src|file|path : "x"` 与简写 `"x"`。
///
/// 允许 slot 实参（`key: value`、逗号、`#` 注释、`{ ... }` 子树）与 `src` 混排，
/// 与框架 `huiyu_gui_ui::tree::include` 的展开口径一致。
fn parse_include_block_src(body: &str) -> Option<String> {
    let b = body.trim();
    // 简写：整块体即被引路径
    if b.len() >= 2 && b.starts_with('"') && b.ends_with('"') {
        return extract_quoted(b);
    }
    let chars: Vec<char> = b.chars().collect();
    let n = chars.len();
    let is_key_char = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let mut i = 0usize;
    while i < n {
        let key_start = i;
        while i < n && is_key_char(chars[i]) {
            i += 1;
        }
        let key: String = chars[key_start..i].iter().collect();
        while i < n && chars[i].is_whitespace() {
            i += 1;
        }
        if i < n && chars[i] == ':' {
            i += 1;
            while i < n && chars[i].is_whitespace() {
                i += 1;
            }
            if matches!(key.as_str(), "src" | "file" | "path") {
                let rest: String = chars[i..].iter().collect();
                if let Some(src) = extract_quoted(&rest) {
                    return Some(src);
                }
            }
            // 跳过该值（引号串 / 花括号块 / 裸字面量），继续找下一个键
            if i < n && (chars[i] == '"' || chars[i] == '\'') {
                let quote = chars[i];
                i += 1;
                while i < n && chars[i] != quote {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            } else if i < n && chars[i] == '{' {
                if let Some(end) = find_matching_brace(&chars, i) {
                    i = end + 1;
                } else {
                    break;
                }
            } else {
                while i < n && !chars[i].is_whitespace() && chars[i] != ',' {
                    i += 1;
                }
            }
        } else {
            while i < n && !chars[i].is_whitespace() && chars[i] != ',' {
                i += 1;
            }
        }
        while i < n && (chars[i].is_whitespace() || chars[i] == ',') {
            i += 1;
        }
    }
    None
}

/// 取以 `"` 开头串的首个双引号包裹内容；非引号开头返回 `None`。
fn extract_quoted(s: &str) -> Option<String> {
    let s = s.trim_start();
    if !s.starts_with('"') {
        return None;
    }
    let after = &s[1..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

/// 从 `open` 处的 `{` 起找配平右花括号，跳过字符串/反引号模板串与 `#` 注释。
fn find_matching_brace(chars: &[char], open: usize) -> Option<usize> {
    let n = chars.len();
    let mut depth = 0usize;
    let mut i = open;
    while i < n {
        match chars[i] {
            '"' | '`' => {
                let quote = chars[i];
                i += 1;
                while i < n && chars[i] != quote {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            }
            '#' if (i == 0 || chars[i - 1].is_whitespace()) => {
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
            }
            '{' => {
                depth += 1;
                i += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// 扫描一段 `.ui` 文本，按序返回所有 `Include` 块的 `src` 原文（未解析路径）。
///
/// 手写轻量扫描（无正则）：定位 `Include` 标识符（两侧非标识符字符）→ 跳过空白至 `{` →
/// 花括号配平截取块体（跳过字符串/反引号模板串与 `#` 注释）→ 解析 src。
/// 与框架展开一样支持 slot 实参及 `{ ... }` 内容槽，且跳过整块避免误扫 slot 内的 Include。
pub fn scan_include_srcs(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    let word: Vec<char> = "Include".chars().collect();
    let wl = word.len();
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let mut i = 0usize;
    while i + wl <= n {
        if chars[i..i + wl] == word[..]
            && (i == 0 || !is_ident(chars[i - 1]))
            && (i + wl >= n || !is_ident(chars[i + wl]))
        {
            let mut j = i + wl;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            if j < n && chars[j] == '{'
                && let Some(end) = find_matching_brace(&chars, j) {
                    let body: String = chars[j + 1..end].iter().collect();
                    if let Some(src) = parse_include_block_src(&body) {
                        out.push(src);
                    }
                    i = end + 1;
                    continue;
                }
            i += wl;
            continue;
        }
        i += 1;
    }
    out
}

/// 扫描 `TabPage`/`TabItem` 的 `src` / `view` 视图内联路径（与框架 `expand_tab_page_views` 同口径）。
pub fn scan_tab_page_view_srcs(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = content.chars().collect();
    let n = chars.len();
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    for word in ["TabPage", "TabItem"] {
        let w: Vec<char> = word.chars().collect();
        let wl = w.len();
        let mut i = 0usize;
        while i + wl <= n {
            if chars[i..i + wl] == w[..]
                && (i == 0 || !is_ident(chars[i - 1]))
                && (i + wl >= n || !is_ident(chars[i + wl]))
            {
                let mut j = i + wl;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < n && chars[j] == '{'
                    && let Some(end) = find_matching_brace(&chars, j) {
                        let body: String = chars[j + 1..end].iter().collect();
                        if let Some(src) = parse_tab_view_src(&body) {
                            out.push(src);
                        }
                        i = end + 1;
                        continue;
                    }
                i += wl;
                continue;
            }
            i += 1;
        }
    }
    out
}

/// 从 `TabPage`/`TabItem` 块体取 `src` / `view` 的引号串。
fn parse_tab_view_src(body: &str) -> Option<String> {
    let chars: Vec<char> = body.chars().collect();
    let n = chars.len();
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    for key in ["src", "view"] {
        let k: Vec<char> = key.chars().collect();
        let kl = k.len();
        for i in 0..n.saturating_sub(kl) {
            if chars[i..i + kl] == k[..]
                && (i == 0 || !is_ident(chars[i - 1]))
            {
                let mut j = i + kl;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < n && chars[j] == ':' {
                    j += 1;
                    while j < n && chars[j].is_whitespace() {
                        j += 1;
                    }
                    if j < n && (chars[j] == '"' || chars[j] == '`') {
                        let quote = chars[j];
                        j += 1;
                        let mut val = String::new();
                        while j < n && chars[j] != quote {
                            if chars[j] == '\\' && j + 1 < n {
                                j += 1;
                            }
                            val.push(chars[j]);
                            j += 1;
                        }
                        return Some(val);
                    }
                }
            }
        }
    }
    None
}

/// 一个工程根的 Include 引用图：`by_includer` 记录每个文件指向的已存在目标（出边，含重复）。
/// 出边仅保留**指向图内真实文件**的边（指向缺失/非 `.ui` 的 src 忽略，容错坏引用）。
#[derive(Clone, Debug, Default)]
pub struct IncludeGraph {
    by_includer: std::collections::HashMap<String, Vec<String>>,
}

impl IncludeGraph {
    /// 由 (路径, 内容) 对构建引用图（纯逻辑，无 fs 依赖，供无头单测与 fs 扫描共用）。
    pub fn from_files(files: &[(String, String)]) -> IncludeGraph {
        let known: std::collections::HashSet<String> = files
            .iter()
            .map(|(p, _)| norm_path_sep(p))
            .collect();
        let mut by_includer = std::collections::HashMap::new();
        for (p, content) in files {
            let np = norm_path_sep(p);
            let mut outs = Vec::new();
            let mut srcs = scan_include_srcs(content);
            srcs.extend(scan_tab_page_view_srcs(content));
            for src in srcs {
                let mut candidates = Vec::new();
                let trimmed = src.strip_prefix("ui/").or_else(|| src.strip_prefix("assets/ui/"));
                for raw in [Some(src.as_str()), trimmed].into_iter().flatten() {
                    if raw.ends_with(".ui") {
                        candidates.push(raw.to_string());
                    } else {
                        candidates.push(format!("{raw}.ui"));
                    }
                }
                // 同一 src 只取首个命中的候选，避免 `ui/xxx` 与 `xxx` 双算；
                // 重复 src 仍保留重复出边（与既有 IncludeGraph 语义一致）。
                for cand in candidates {
                    let resolved = normalize_include_path(&np, &cand);
                    if resolved != np && known.contains(&resolved) {
                        outs.push(resolved);
                        break;
                    }
                }
            }
            by_includer.insert(np, outs);
        }
        IncludeGraph { by_includer }
    }

    /// 出边：`path` 引用（Include）的图内片段（去重、字典序）。
    pub fn outgoing(&self, path: &str) -> Vec<String> {
        let mut v = self
            .by_includer
            .get(&norm_path_sep(path))
            .cloned()
            .unwrap_or_default();
        v.sort();
        v.dedup();
        v
    }

    /// 入边：直接 Include `path` 的文件（「正被 N 处引用」；去重、字典序）。
    pub fn incoming(&self, path: &str) -> Vec<String> {
        let t = norm_path_sep(path);
        let mut v: Vec<String> = self
            .by_includer
            .iter()
            .filter(|(_, outs)| outs.iter().any(|o| *o == t))
            .map(|(inc, _)| inc.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// 入边出现总次数（同一文件多次 Include 计多处；供「正被 N 处引用」的「处」口径）。
    #[cfg(test)]
    pub fn incoming_count(&self, path: &str) -> usize {
        let t = norm_path_sep(path);
        self.by_includer
            .values()
            .map(|outs| outs.iter().filter(|o| **o == t).count())
            .sum()
    }
}

/// 递归收集 `dir` 下所有 `.ui` 文件绝对路径（复用 [`SKIP_DIRS`] 与深度/条目上限，避免巨型目录）。
/// `pub(crate)`： 待译串抽取（`i18n_extract`）复用同一份工程遍历口径，避免第二套扫描器漂移。
pub(crate) fn collect_ui_files(dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > MAX_DEPTH {
        return;
    }
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    let mut count = 0usize;
    for entry in rd.flatten() {
        let p = entry.path();
        let name = match p.file_name().map(|n| n.to_string_lossy().to_string()) {
            Some(n) => n,
            None => continue,
        };
        if p.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            collect_ui_files(&p, depth + 1, out);
        } else if name.to_lowercase().ends_with(".ui") {
            out.push(p.to_string_lossy().to_string());
            count += 1;
            if count >= MAX_ENTRIES {
                return;
            }
        }
    }
}

/// 从磁盘扫描 `root` 下全部 `.ui` 文件并构建引用图（fs 侧；纯逻辑在 [`IncludeGraph::from_files`]）。
pub fn build_include_graph(root: &Path) -> IncludeGraph {
    let mut paths = Vec::new();
    collect_ui_files(root, 0, &mut paths);
    let files: Vec<(String, String)> = paths
        .into_iter()
        .map(|p| {
            let content = huiyu_gui::common::util::file_util::read_text_file(&p);
            (p, content)
        })
        .collect();
    IncludeGraph::from_files(&files)
}

/// 引用图缓存（工程根 → 图）：同一工程根内多次打开 `.ui` 复用，避免每次开文件重扫全树。
/// 与设计器其余后台态一致，存模块级 static 而非视图字段（免 `#[view]` 宏对字段的 trait 约束）。
static INCLUDE_GRAPH_CACHE: std::sync::Mutex<Option<(String, IncludeGraph)>> =
    std::sync::Mutex::new(None);

/// 取当前工程根的引用图（根变化则重扫并更新缓存）。工程根为空回退当前工作目录。
pub fn include_graph_for(root: &str) -> IncludeGraph {
    let eff_root = if root.trim().is_empty() {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string())
    } else {
        root.trim().to_string()
    };
    let mut guard = match INCLUDE_GRAPH_CACHE.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let need_rebuild = match guard.as_ref() {
        Some((r, _)) => *r != eff_root,
        None => true,
    };
    if need_rebuild {
        let g = build_include_graph(Path::new(&eff_root));
        *guard = Some((eff_root, g));
    }
    guard.as_ref().map(|(_, g)| g.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_parses_all_include_spellings() {
        let content = "HLayout {\n    Include { src: \"pages/a.ui\" }\n    Include { file: \"b.ui\" }\n    Include { \"c.ui\" }\n    Include { path: \"sub/d.ui\" }\n}\n";
        let got = scan_include_srcs(content);
        assert_eq!(got, vec!["pages/a.ui", "b.ui", "c.ui", "sub/d.ui"]);
    }

    #[test]
    fn scan_handles_non_ascii_content() {
        // 含中文（多字节）的 .ui 不得因字节/字符索引错位而 panic；仍能正确提取 src。
        let content = "VLayout {\n    Label { text: \"确定提交\" }\n    Include { src: \"页面/表单.ui\" }\n}";
        assert_eq!(scan_include_srcs(content), vec!["页面/表单.ui"]);
    }

    #[test]
    fn scan_ignores_non_include_identifiers() {
        // MyInclude / Includex 不应命中；注释里的 Include 也不该命中真块（此处仅在标识符边界判定）。
        let content = "MyInclude { src: \"x\" } Includex { src: \"y\" } Include { src: \"ok.ui\" }";
        assert_eq!(scan_include_srcs(content), vec!["ok.ui"]);
    }

    #[test]
    fn scan_parses_include_with_slots() {
        // 具名 slot / 内容槽 / src 后置 / 匿名 slot 混排，均只提取真正的 Include 出边。
        let content = r#"
HLayout {
    Include {
        active: "critical"
        content: { Label { text: "含 } 与 \"引号\"" } }
        src: "shell.ui"
    }
    Include { src: "tabs.ui", active: "critical" } {
        Include { src: "must_not_be_double_counted.ui" }
    }
}
"#;
        // 匿名 slot 内的 Include 以宿主目录解析，属于宿主的真实出边，应被计入。
        assert_eq!(
            scan_include_srcs(content),
            vec!["shell.ui", "tabs.ui", "must_not_be_double_counted.ui"]
        );
    }

    #[test]
    fn normalize_resolves_relative_to_includer_dir() {
        // 引用方 proj/ui/main.ui，src 相对其目录 proj/ui。
        assert_eq!(normalize_include_path("proj/ui/main.ui", "pages/d.ui"), "proj/ui/pages/d.ui");
        // 上跳一层回到 proj 再进 shared。
        assert_eq!(normalize_include_path("proj/ui/pages/d.ui", "../shared/s.ui"), "proj/ui/shared/s.ui");
        assert_eq!(normalize_include_path("proj/ui/a.ui", "../root.ui"), "proj/root.ui");
    }

    #[test]
    fn graph_incoming_outgoing_and_counts() {
        // pages/d.ui 被 main.ui 与 other.ui Include（2 处）；main.ui 出边 d.ui。
        let files = vec![
            ("p/root/main.ui".to_string(), "HLayout { Include { src: \"pages/d.ui\" } }".to_string()),
            ("p/root/other.ui".to_string(), "VLayout { Include { src: \"pages/d.ui\" } Include { src: \"pages/d.ui\" } }".to_string()),
            ("p/root/pages/d.ui".to_string(), "Label { text: \"d\" }".to_string()),
        ];
        let g = IncludeGraph::from_files(&files);
        // main.ui 出边 → d.ui（去重单条）。
        assert_eq!(g.outgoing("p/root/main.ui"), vec!["p/root/pages/d.ui"]);
        // d.ui 入边 → main.ui / other.ui（字典序去重）。
        assert_eq!(
            g.incoming("p/root/pages/d.ui"),
            vec!["p/root/main.ui", "p/root/other.ui"]
        );
        // 「处」= 出现次数：other.ui 引 2 次 + main.ui 引 1 次 = 3。
        assert_eq!(g.incoming_count("p/root/pages/d.ui"), 3);
    }

    #[test]
    fn graph_drops_edges_to_missing_targets() {
        // main.ui 引 nope.ui（不在图内）→ 出边空；nobody 不受影响。
        let files = vec![
            ("p/main.ui".to_string(), "Include { src: \"nope.ui\" }".to_string()),
        ];
        let g = IncludeGraph::from_files(&files);
        assert!(g.outgoing("p/main.ui").is_empty());
        assert_eq!(g.incoming_count("p/nope.ui"), 0);
    }

    #[test]
    fn graph_no_self_edge() {
        // 自引（异常）不产生自边，避免入边把自己算进去。
        let files = vec![
            ("p/a.ui".to_string(), "Include { src: \"a.ui\" }".to_string()),
        ];
        let g = IncludeGraph::from_files(&files);
        assert!(g.incoming("p/a.ui").is_empty());
    }

    /// C4 后台扫描回投契约：`submit_project_scan` 零阻塞返回、结果异步经 `take_scan_result` 一次性取回。
    /// 本测试是进程级 SCAN_* 静态的唯一消费者（其余单测不触碰），故并行安全。
    #[test]
    fn background_scan_submits_then_delivers_once() {
        use std::time::{Duration, Instant};
        // 造一个含两个子目录 + 一文件的小树（跳过 target/.git 等巨型目录，扫描必然很快）。
        let base = std::env::temp_dir().join(format!("hygui_scan_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base); // 清理上次可能残留，确保条目数确定
        let _ = std::fs::create_dir_all(base.join("sub_a"));
        let _ = std::fs::create_dir_all(base.join("sub_b"));
        let _ = std::fs::write(base.join("a.txt"), b"x");

        submit_project_scan(&base.to_string_lossy());
        // 提交后立即返回，不应是同步结果（此时多半在途）；轮询至多 2s 等回投。
        let start = Instant::now();
        let nodes = loop {
            if let Some(n) = take_scan_result() {
                break n;
            }
            assert!(start.elapsed() <= Duration::from_secs(2), "后台扫描未在 2s 内回投结果");
            std::thread::sleep(Duration::from_millis(5));
        };
        // 目录在前、文件在后：应见 sub_a / sub_b / a.txt 三项。
        assert_eq!(nodes.len(), 3, "顶层条目数应为 3：{:?}", nodes.iter().map(|n| &n.name).collect::<Vec<_>>());
        // 一次性消费：再取应为 None。
        assert!(take_scan_result().is_none(), "结果应被一次性取走");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn tab_page_view_srcs_feed_include_graph() {
        let content = r#"Tab {
    TabPage { title: "用户" value: "user" src: "ui/user_manage" }
    TabPage { title: "系统" value: "sys" view: "ui/settings.ui" }
}"#;
        assert_eq!(
            scan_tab_page_view_srcs(content),
            vec!["ui/user_manage", "ui/settings.ui"]
        );
        let files = vec![
            ("assets/ui/shell.ui".to_string(), content.to_string()),
            ("assets/ui/user_manage.ui".to_string(), "VLayout {}".to_string()),
            ("assets/ui/settings.ui".to_string(), "VLayout {}".to_string()),
        ];
        let graph = IncludeGraph::from_files(&files);
        assert_eq!(
            graph.outgoing("assets/ui/shell.ui"),
            vec!["assets/ui/settings.ui", "assets/ui/user_manage.ui"]
        );
    }
}

