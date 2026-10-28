//! 项目文件系统浏览（Phase 3）：用 `std::fs` 递归扫描选定目录，产出可在 Tree 组件
//! 渲染的 [`ProjectNode`] 树。语言推断与文本读取已归框架（`CodeLang::from_path` /
//! `common::util::file_util::read_text_file`），本模块不再自造。
//!
//! 桌面运行期有 `FsAssetProvider`，进程可直接读磁盘，无需资源内嵌。为避免 `target/`
//! `.git/` 等巨型目录拖垮 UI，扫描时跳过这些目录、限制递归深度与单目录条目数。

use std::path::{Path, PathBuf};
use huiyu_gui::core::app::nav_context;

/// 跨视图传值已归框架导航上下文袋（`huiyu_gui::core::app::nav_context`，M17 L8）：
/// 存储与锁在框架侧，本模块只提供本工程两个语义键的薄封装（键名带 `designer.` 前缀避免撞名）。
///
/// - `PENDING_ROOT_KEY`：首页 → 工作台的一次性待打开工程根（消费式 `take`）。首页经
///   `Application::navigate_to_view_in_place_with("ui/main", PENDING_ROOT_KEY, root)` 写入并导航，
///   工作台 `on_create` 经 [`take_pending_project_root`] 取回即清。
/// - `CURRENT_ROOT_KEY`：当前已打开工程根（持久式 `get`）。工作台 `do_open_project` 打开后置备，
///   从 ②设计/③向导/④调试 原地导航回工作台时 `on_create` 据此重扫项目树，避免返回后项目树丢失。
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
        if p.is_dir() {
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

