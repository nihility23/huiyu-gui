//! # 资源提供者抽象（AssetProvider）
//!
//! 把「按路径取字节」这一平台强相关动作收敛到统一 trait 之后，使上层
//! （字体加载、图片解码、`.ui` 片段读取等）与具体平台解耦：
//! - 桌面：[`FsAssetProvider`] 从文件系统读取（相对工作目录，失败回退可执行文件目录），
//!   与改造前行为完全一致，作为默认实现。
//! - Web / Android：[`EmbeddedAssetProvider`] 从编译期内嵌的字节表读取
//!   （启动早期经 [`set_provider`] 注入，替换默认实现）。
//!
//! 上层一律通过 [`global_provider`] 取当前生效的提供者，不直接依赖具体实现，
//! 因此新增平台只需实现本 trait 并在入口 `set_provider`，无需改动组件代码。

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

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
/// 查找顺序与改造前各组件保持一致：
/// 1. 原样打开 `path`（相对当前工作目录，或绝对路径）；
/// 2. 若 `path` 为相对路径且第 1 步失败，回退到「可执行文件所在目录 / path」。
pub struct FsAssetProvider;

impl FsAssetProvider {
    fn read_bytes(file: &Path) -> Option<Vec<u8>> {
        let mut f = std::fs::File::open(file).ok()?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).ok()?;
        Some(buf)
    }
}

impl AssetProvider for FsAssetProvider {
    fn load(&self, path: &str) -> Result<Vec<u8>, String> {
        // 1) 原样路径（工作目录相对 / 绝对）
        if let Some(bytes) = Self::read_bytes(Path::new(path)) {
            return Ok(bytes);
        }
        // 2) 相对路径回退到可执行文件目录
        let p = Path::new(path);
        if !p.is_absolute() {
            if let Some(dir) = exe_dir() {
                if let Some(bytes) = Self::read_bytes(&dir.join(p)) {
                    return Ok(bytes);
                }
            }
        }
        Err(format!("asset not found: {}", path))
    }

    fn exists(&self, path: &str) -> bool {
        if Path::new(path).exists() {
            return true;
        }
        let p = Path::new(path);
        !p.is_absolute() && exe_dir().map(|d| d.join(p).exists()).unwrap_or(false)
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
        let key = Self::normalize(path);
        self.entries
            .get(&key)
            .or_else(|| self.entries.get(path))
            .map(|b| b.to_vec())
            .ok_or_else(|| format!("embedded asset not found: {}", path))
    }

    fn exists(&self, path: &str) -> bool {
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
