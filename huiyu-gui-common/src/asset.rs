//! # 资源提供者抽象（AssetProvider）
//!
//! 把「按路径取字节」这一平台强相关动作收敛到统一 trait 之后，使上层
//! （字体加载、图片解码、`.ui` 片段读取等）与具体平台解耦：
//! - 桌面：[`FsAssetProvider`] 从文件系统读取（相对工作目录，失败回退可执行文件目录），
//!   与改造前行为完全一致，作为默认实现。
//! - Web / Android：[`EmbeddedAssetProvider`] 从编译期内嵌的字节表读取
//!   （启动早期经 [`set_provider`] 注入，替换默认实现）。
//!
//! 另有 [`register_dynamic_asset`] 维护的**动态资源表**（虚拟路径 → 字节）：
//! Web/Android 文件选择器拿不到真实路径，选中文件的字节注册进此表后以
//! `picked://...` 虚拟路径返回，[`FsAssetProvider`] 与 [`EmbeddedAssetProvider`]
//! 的 `load` 都优先查该表，使框架内按路径读取的链路（图片解码/缩略图等）三端不变。
//!
//! 上层一律通过 [`global_provider`] 取当前生效的提供者，不直接依赖具体实现，
//! 因此新增平台只需实现本 trait 并在入口 `set_provider`，无需改动组件代码。

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use std::sync::Arc;

/// 动态资源表：虚拟路径（`picked://...`）→ 选中文件的原始字节。
///
/// 由文件选择器实现（Web File System Access / Android SAF）在选中后写入，
/// 各 [`AssetProvider`] 实现读取时**优先命中此表**，未命中再走自身存储。
/// 用 `OnceLock<RwLock<..>>` 而非静态直存，与既有 PROVIDER 槽的初始化时序约定一致。
static DYNAMIC_ASSETS: OnceLock<RwLock<HashMap<String, Vec<u8>>>> = OnceLock::new();

fn dynamic_assets() -> &'static RwLock<HashMap<String, Vec<u8>>> {
    DYNAMIC_ASSETS.get_or_init(|| RwLock::new(HashMap::new()))
}

/// 注册一份动态字节资源，返回归一化后的虚拟路径键。
///
/// `path` 中的 `\` 会统一替换为 `/`（与 [`EmbeddedAssetProvider::normalize`] 同规则）。
pub fn register_dynamic_asset(path: &str, bytes: Vec<u8>) -> String {
    let key = path.replace('\\', "/");
    dynamic_assets()
        .write()
        .expect("dynamic asset lock poisoned")
        .insert(key.clone(), bytes);
    key
}

/// 查动态资源表；不存在返回 `None`。
pub fn dynamic_asset(path: &str) -> Option<Vec<u8>> {
    let t = dynamic_assets().read().expect("dynamic asset lock poisoned");
    t.get(&path.replace('\\', "/"))
        .or_else(|| t.get(path))
        .cloned()
}

/// 统一的资源加载抽象：把「路径 → 原始字节」屏蔽平台差异。
///
/// 约定：`path` 为框架内使用的资源标识（如 `assets/xxx.png`、绝对路径等），
/// 由各实现自行解释。返回的字节为未解码的原始内容，交由上层（`image`/字体等）解析。
pub trait AssetProvider: Send + Sync {
    /// 读取资源原始字节；不存在或读取失败返回 `Err(描述)`。
    fn load(&self, path: &str) -> Result<Vec<u8>, String>;

    /// 资源是否存在。默认以 `load().is_ok()` 兜底，实现可覆盖为更廉价的探测。
    fn exists(&self, path: &str) -> bool {
        self.load(path).is_ok()
    }
}

/// 取当前可执行文件所在目录（用于相对路径回退查找）。
fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()))
}

/// 文件系统资源提供者（桌面默认实现）。
///
/// 查找顺序：
/// 1. 原样打开 `path`（相对当前工作目录，或绝对路径）；
/// 2. 若 `path` 为相对路径且第 1 步失败，依次以「可执行文件所在目录及其各级祖先」为基目录
///    拼接查找。这样双击产物（CWD=exe 目录）、IDE 运行（CWD=模块目录）等场景下，即使
///    `assets/` 未随产物分发，也能从 `target/debug` 逐级上溯到仓根的 `assets/` 命中，
///    根治「工作目录不对 → 资源全 miss → 每帧重试读盘导致卡顿」。
/// 3. 若仍失败且为相对路径，回退到「工作区各成员 crate 的资源根」（其下有 `assets/` 目录，
///    见 [`crate_asset_roots`]）逐个拼接查找。适配资源随 crate 归档（`<crate>/assets/...`）
///    而引用串仍为 `assets/...` 的布局约定。
pub struct FsAssetProvider;

/// 工作区内各「成员 crate 的资源根」（其下存在 `assets/` 目录）的惰性发现结果。
///
/// 布局约定变更后，示例/应用把 `assets/`（image/fonts/video）归档进自己的 crate 目录
/// （如 `huiyu-gui-example/assets/`），而非 workspace 根。但 DSL/代码里的引用串仍沿用
/// `assets/...` 约定不变——桌面运行期据此回退：在「可执行文件各级祖先」中找到第一个含
/// 带 `assets/` 子目录的成员目录的那一层（即 workspace 根），把这些兄弟 crate 目录登记为
/// 候选资源根，`load`/`exists` 在原样路径、exe 直接拼接均 miss 后逐个探测。
///
/// 用 `OnceLock` 缓存：目录发现只做一次，之后每帧资源读取不再扫盘（延续本模块「根治资源
/// 全 miss → 每帧重试读盘卡顿」的初衷）。找不到任何候选时返回空表，行为回退为原样未命中。
///
/// 对外可见：供上层（如核心层热重载 `.ui` 路径探路）复用同一套 crate 资源根回退约定。
pub fn crate_asset_roots() -> &'static [PathBuf] {
    static ROOTS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    ROOTS.get_or_init(discover_crate_asset_roots).as_slice()
}

/// 常见的「成员 crate 分组目录」名：这些目录本身没有 `assets/`，其下一级的成员 crate 才带。
/// 只向下探一层且只认白名单目录，避免误入 `target/` 等巨型树（那正是本惰性发现要根治的卡顿）。
const CRATE_GROUP_DIRS: &[&str] = &["crates", "members", "libs", "lib", "workspace"];

/// 是否有跳过的噪音目录名（隐藏目录 / 构建产物 / 依赖树）。
fn is_asset_noise_dir(name: &str) -> bool {
    name.starts_with('.') || name == "target" || name == "node_modules"
}

/// 扫描 `base` 一层，收集其下带 `assets/` 的成员 crate 目录；返回本层是否命中过资源根。
///
/// 两种受支持的布局（见 [`crate_asset_roots`]）：
/// 1. workspace 根的直接子目录即成员 crate：`<root>/<member>/assets/`（历史口径）；
/// 2. 成员 crate 再收进一层分组目录：`<root>/crates/<member>/assets/`（本项目布局）。
/// 分组目录用 [`CRATE_GROUP_DIRS`] 白名单识别，且只探一层，保持「一次惰性发现、之后不再扫盘」。
fn collect_asset_roots_at(base: &Path, roots: &mut Vec<PathBuf>) -> bool {
    let Ok(rd) = std::fs::read_dir(base) else { return false };
    let mut found = false;
    for entry in rd.flatten() {
        let sub = entry.path();
        let name = match sub.file_name().and_then(|s| s.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if is_asset_noise_dir(&name) || !sub.is_dir() {
            continue;
        }
        // 布局 1：直接子目录自带 assets/
        if sub.join("assets").is_dir() {
            roots.push(sub);
            found = true;
            continue;
        }
        // 布局 2：分组目录下一级的成员 crate 自带 assets/
        if CRATE_GROUP_DIRS.contains(&name.as_str()) {
            if let Ok(inner) = std::fs::read_dir(&sub) {
                for member in inner.flatten() {
                    let member = member.path();
                    let Some(mn) = member.file_name().and_then(|s| s.to_str()) else { continue };
                    if is_asset_noise_dir(mn) || !member.is_dir() {
                        continue;
                    }
                    if member.join("assets").is_dir() {
                        roots.push(member);
                        found = true;
                    }
                }
            }
        }
    }
    found
}

/// 从可执行文件目录逐级上溯，收集「最近的、其下有带 `assets/` 的成员目录」的那一层的这些成员目录。
fn discover_crate_asset_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let Some(exe) = exe_dir() else { return roots };
    for base in exe.ancestors() {
        // 最近的含成员 crate 资源根的祖先即 workspace 根；更上层无意义，停止上溯。
        if collect_asset_roots_at(base, &mut roots) {
            break;
        }
    }
    roots
}

impl FsAssetProvider {
    fn read_bytes(file: &Path) -> Option<Vec<u8>> {
        let mut f = std::fs::File::open(file).ok()?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).ok()?;
        Some(buf)
    }

    /// 以「exe 目录及其各级祖先」为基目录依次拼接相对 `path` 查找，命中第一个即返回。
    fn search_from_exe_dir(p: &Path) -> Option<Vec<u8>> {
        let dir = exe_dir()?;
        for base in dir.ancestors() {
            if let Some(bytes) = Self::read_bytes(&base.join(p)) {
                return Some(bytes);
            }
        }
        None
    }

    /// 在工作区各成员 crate 的资源根（见 [`crate_asset_roots`]）下依次拼接相对 `path` 查找，
    /// 命中第一个即返回。用于资源已归档进 crate（`<crate>/assets/...`）而引用串仍为 `assets/...` 的场景。
    fn search_from_crate_roots(p: &Path) -> Option<Vec<u8>> {
        for root in crate_asset_roots() {
            if let Some(bytes) = Self::read_bytes(&root.join(p)) {
                return Some(bytes);
            }
        }
        None
    }
}

impl AssetProvider for FsAssetProvider {
    fn load(&self, path: &str) -> Result<Vec<u8>, String> {
        // 0) 动态资源表优先（文件选择器注册的虚拟路径）
        if let Some(bytes) = dynamic_asset(path) {
            return Ok(bytes);
        }
        // 1) 原样路径（工作目录相对 / 绝对）
        let p = Path::new(path);
        if let Some(bytes) = Self::read_bytes(p) {
            return Ok(bytes);
        }
        // 2) 相对路径：从可执行文件目录逐级上溯查找
        if !p.is_absolute() {
            if let Some(bytes) = Self::search_from_exe_dir(p) {
                return Ok(bytes);
            }
            // 3) 相对路径：回退到工作区各成员 crate 的资源根（资源已归档进 crate/assets 的场景）
            if let Some(bytes) = Self::search_from_crate_roots(p) {
                return Ok(bytes);
            }
        }
        Err(format!("asset not found: {}", path))
    }

    fn exists(&self, path: &str) -> bool {
        if dynamic_asset(path).is_some() {
            return true;
        }
        let p = Path::new(path);
        if p.exists() {
            return true;
        }
        if !p.is_absolute() {
            if exe_dir().is_some_and(|dir| dir.ancestors().any(|base| base.join(p).exists())) {
                return true;
            }
            if crate_asset_roots().iter().any(|root| root.join(p).exists()) {
                return true;
            }
        }
        false
    }
}

/// 内嵌资源提供者（Web / Android）。
///
/// 资源在编译期以 `include_bytes!` 等方式内嵌，键为归一化（`/` 分隔）的资源路径，
/// 值为静态字节切片。启动时构造并经 [`set_provider`] 注册。
pub struct EmbeddedAssetProvider {
    entries: HashMap<String, &'static [u8]>,
}

impl EmbeddedAssetProvider {
    pub fn new(entries: HashMap<String, &'static [u8]>) -> Self {
        Self { entries }
    }

    fn normalize(path: &str) -> String {
        path.replace('\\', "/")
    }
}

impl AssetProvider for EmbeddedAssetProvider {
    fn load(&self, path: &str) -> Result<Vec<u8>, String> {
        // 动态资源表优先（选择器选中的文件字节不在编译期内嵌集中）
        if let Some(bytes) = dynamic_asset(path) {
            return Ok(bytes);
        }
        let key = Self::normalize(path);
        self.entries
            .get(&key)
            .or_else(|| self.entries.get(path))
            .map(|b| b.to_vec())
            .ok_or_else(|| format!("embedded asset not found: {}", path))
    }

    fn exists(&self, path: &str) -> bool {
        if dynamic_asset(path).is_some() {
            return true;
        }
        let key = Self::normalize(path);
        self.entries.contains_key(&key) || self.entries.contains_key(path)
    }
}

/// 全局资源提供者槽位。未显式设置时惰性回退到 [`FsAssetProvider`]（桌面行为）。
static PROVIDER: RwLock<Option<Arc<dyn AssetProvider>>> = RwLock::new(None);

/// 设置全局资源提供者。应在启动早期、首次加载任何资源之前调用（Web/Android 入口）。
pub fn set_provider(provider: Arc<dyn AssetProvider>) {
    *PROVIDER.write().expect("asset provider lock poisoned") = Some(provider);
}

/// 取当前生效的全局资源提供者。
pub fn global_provider() -> Arc<dyn AssetProvider> {
    {
        let r = PROVIDER.read().expect("asset provider lock poisoned");
        if let Some(p) = r.as_ref() {
            return Arc::clone(p);
        }
    }
    let mut w = PROVIDER.write().expect("asset provider lock poisoned");
    if w.is_none() {
        *w = Some(Arc::new(FsAssetProvider));
    }
    Arc::clone(w.as_ref().expect("provider just initialized"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "hygui-asset-roots-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn crate_roots_cover_direct_members() {
        // 历史布局：<root>/<member>/assets —— 原口径必须保持。
        let root = temp_dir("direct");
        std::fs::create_dir_all(root.join("member_a/assets")).unwrap();
        std::fs::create_dir_all(root.join("member_b/assets")).unwrap();
        let mut got = Vec::new();
        assert!(collect_asset_roots_at(&root, &mut got));
        assert_eq!(got.len(), 2);
        assert!(got.iter().any(|p| p.ends_with("member_a")));
        assert!(got.iter().any(|p| p.ends_with("member_b")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn crate_roots_cover_nested_group_members() {
        // 本项目布局：<root>/crates/<member>/assets —— 10.8 的修复点。
        let root = temp_dir("nested");
        std::fs::create_dir_all(root.join("crates/huiyu-meetting-gui/assets")).unwrap();
        std::fs::create_dir_all(root.join("crates/huiyu-gui-core/assets")).unwrap();
        let mut got = Vec::new();
        assert!(collect_asset_roots_at(&root, &mut got));
        assert_eq!(got.len(), 2);
        assert!(got.iter().any(|p| p.ends_with("huiyu-meetting-gui")));
        assert!(got.iter().any(|p| p.ends_with("huiyu-gui-core")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn crate_roots_ignore_noise_dirs() {
        // 分组目录只探一层，且跳过 target / node_modules / 隐藏目录。
        let root = temp_dir("noise");
        std::fs::create_dir_all(root.join("target/crates/fake/assets")).unwrap();
        std::fs::create_dir_all(root.join(".hidden/assets")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/pkg/assets")).unwrap();
        let mut got = Vec::new();
        assert!(!collect_asset_roots_at(&root, &mut got));
        assert!(got.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
