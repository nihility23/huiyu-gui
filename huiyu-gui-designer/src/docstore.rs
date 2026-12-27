//! 单一文档权威源 DocStore（0.1.8 · 阶段 0/1）。
//!
//! 以 `.ui` 绝对路径为唯一键，统一内容、脏态、Undo/Redo 与保存；Design/Split/Code 三模式
//! 与画布、属性检查器共享同一份文本，杜绝 `ui/main` 与 `ui/designer` 各自持副本的断点。
//!
//! `SHARED` 为进程级共享实例：工作台 `DocState` 负责逐标签的光标/滚动与键入合批，
//! 文本、脏基线与共享撤销历史统一经 [`read_or_load`] / [`set_text`] / [`save_path`] 流经本模块，
//! 设计视图 `save_canvas` 与代码视图因此看到同一份内容。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{MutexGuard, OnceLock};

const MAX_HISTORY: usize = 200;

#[derive(Debug, Clone)]
struct DocEntry {
    text: String,
    saved: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl DocEntry {
    fn new(text: String) -> Self {
        Self { saved: text.clone(), text, undo: Vec::new(), redo: Vec::new() }
    }
    fn dirty(&self) -> bool {
        self.text != self.saved
    }
}

#[derive(Debug, Default)]
pub struct DocStore {
    docs: HashMap<PathBuf, DocEntry>,
    active: Option<PathBuf>,
}

impl DocStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// 打开（或复用已打开的）`.ui` 文档并置为活动文档。
    pub fn open(&mut self, path: impl AsRef<Path>) -> std::io::Result<String> {
        let path = normalize(path.as_ref());
        if let Some(entry) = self.docs.get(&path) {
            self.active = Some(path);
            return Ok(entry.text.clone());
        }
        let text = std::fs::read_to_string(&path)?;
        self.docs.insert(path.clone(), DocEntry::new(text.clone()));
        self.active = Some(path);
        Ok(text)
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.active.as_deref()
    }

    /// 读取共享内存文本（供 Multi-view / 属性检查器直接取同一份权威内容）。
    #[allow(dead_code)]
    pub fn text(&self, path: &Path) -> Option<&str> {
        self.docs.get(&normalize(path)).map(|e| e.text.as_str())
    }

    /// 当前活动文档的共享内存文本。
    #[allow(dead_code)]
    pub fn active_text(&self) -> Option<&str> {
        self.active.as_deref().and_then(|p| self.text(p))
    }

    /// 应用一次编辑（推入 Undo 栈、清空 Redo；内容未变则不产生历史项）。
    pub fn apply_edit(&mut self, path: &Path, new_text: String) -> bool {
        let Some(entry) = self.docs.get_mut(&normalize(path)) else { return false };
        if entry.text == new_text {
            return false;
        }
        entry.undo.push(std::mem::replace(&mut entry.text, new_text));
        if entry.undo.len() > MAX_HISTORY {
            entry.undo.remove(0);
        }
        entry.redo.clear();
        true
    }

    /// 共享文档级撤销（供后续 Split/Design 视图直接回退；工作台当前用带键入合批的 `DocState` 历史栈）。
    #[allow(dead_code)]
    pub fn undo(&mut self, path: &Path) -> Option<String> {
        let entry = self.docs.get_mut(&normalize(path))?;
        let prev = entry.undo.pop()?;
        entry.redo.push(std::mem::replace(&mut entry.text, prev.clone()));
        Some(prev)
    }

    /// 共享文档级重做（同 [`Self::undo`] 的适用口径）。
    #[allow(dead_code)]
    pub fn redo(&mut self, path: &Path) -> Option<String> {
        let entry = self.docs.get_mut(&normalize(path))?;
        let next = entry.redo.pop()?;
        entry.undo.push(std::mem::replace(&mut entry.text, next.clone()));
        Some(next)
    }

    pub fn can_undo(&self, path: &Path) -> bool {
        self.docs.get(&normalize(path)).is_some_and(|e| !e.undo.is_empty())
    }

    pub fn can_redo(&self, path: &Path) -> bool {
        self.docs.get(&normalize(path)).is_some_and(|e| !e.redo.is_empty())
    }

    pub fn is_dirty(&self, path: &Path) -> bool {
        self.docs.get(&normalize(path)).is_some_and(|e| e.dirty())
    }

    pub fn dirty_paths(&self) -> Vec<PathBuf> {
        self.docs.iter().filter(|(_, e)| e.dirty()).map(|(p, _)| p.clone()).collect()
    }

    /// 保存指定文档到磁盘，成功则更新基线（脏态清零，Undo 栈保留）。
    pub fn save(&mut self, path: &Path) -> std::io::Result<()> {
        let key = normalize(path);
        let Some(entry) = self.docs.get(&key) else { return Ok(()) };
        if let Some(parent) = key.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&key, &entry.text)?;
        if let Some(entry) = self.docs.get_mut(&key) {
            entry.saved = entry.text.clone();
        }
        Ok(())
    }

    /// 保存全部脏文档，返回已落盘的路径列表。
    pub fn save_all(&mut self) -> std::io::Result<Vec<PathBuf>> {
        let dirty = self.dirty_paths();
        for p in &dirty {
            self.save(p)?;
        }
        Ok(dirty)
    }
}

// ===== 进程级共享实例：跨 Design / Split / Code 视图的单一文本权威源 =====

static SHARED: OnceLock<std::sync::Mutex<DocStore>> = OnceLock::new();

fn shared() -> MutexGuard<'static, DocStore> {
    SHARED
        .get_or_init(|| std::sync::Mutex::new(DocStore::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// 取共享文档文本：已打开直接返回内存态（不重读磁盘，未保存编辑不丢）；
/// 首次打开则从磁盘载入并登记为基线，作为活动文档。
pub fn read_or_load(path: impl AsRef<Path>) -> std::io::Result<String> {
    shared().open(path)
}

/// 把最新文本写入共享权威源（不落盘；磁盘写入统一走 [`save_path`]）。
pub fn set_text(path: impl AsRef<Path>, text: String) -> bool {
    let path = path.as_ref();
    let mut g = shared();
    if g.docs.contains_key(&normalize(path)) {
        return g.apply_edit(path, text);
    }
    let base = std::fs::read_to_string(path).unwrap_or_default();
    let key = normalize(path);
    g.docs.insert(key.clone(), DocEntry::new(base));
    g.active = Some(key);
    g.apply_edit(path, text)
}

/// 活动文档路径（供状态栏/历史提示展示）。
pub fn active_path() -> Option<PathBuf> {
    shared().active_path().map(Path::to_path_buf)
}

/// 共享文档是否可撤销/重做。
pub fn can_undo(path: &Path) -> bool {
    shared().can_undo(path)
}
pub fn can_redo(path: &Path) -> bool {
    shared().can_redo(path)
}

/// 共享文档历史摘要（菜单/设置对话框的状态提示）。
pub fn history_summary(path: &Path) -> String {
    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| path.display().to_string());
    let dirty = if shared().is_dirty(path) { " · 未保存" } else { "" };
    format!("{}：可撤销 {} / 可重做 {}{}", name, can_undo(path) as u8, can_redo(path) as u8, dirty)
}

/// 将共享文档落盘并刷新脏基线（单一保存出口）。
pub fn save_path(path: impl AsRef<Path>) -> std::io::Result<()> {
    shared().save(path.as_ref())
}

/// 保存全部脏文档，返回已落盘路径（供「全部保存」刷新各标签脏态）。
pub fn save_all() -> std::io::Result<Vec<PathBuf>> {
    shared().save_all()
}

/// 规范化路径键（消除 `.`/`..`，保证同一文件的不同写法映射到同一文档）。
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::ParentDir => { out.pop(); }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("huiyu-docstore-test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(name);
        std::fs::write(&p, "Window {}\n").unwrap();
        p
    }

    #[test]
    fn edit_undo_redo_save_uses_single_source() {
        let p = temp_file("a.ui");
        let mut store = DocStore::new();
        assert_eq!(store.open(&p).unwrap(), "Window {}\n");
        assert!(!store.is_dirty(&p));
        store.apply_edit(&p, "Window { text: \"hi\" }\n".into());
        assert!(store.is_dirty(&p));
        assert_eq!(store.active_text(), Some("Window { text: \"hi\" }\n"));
        assert_eq!(store.undo(&p).as_deref(), Some("Window {}\n"));
        assert!(!store.is_dirty(&p));
        assert_eq!(store.redo(&p).as_deref(), Some("Window { text: \"hi\" }\n"));
        store.save(&p).unwrap();
        assert!(!store.is_dirty(&p));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "Window { text: \"hi\" }\n");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn distinct_paths_are_isolated() {
        let a = temp_file("a2.ui");
        let b = temp_file("b2.ui");
        let mut store = DocStore::new();
        store.open(&a).unwrap();
        store.open(&b).unwrap();
        store.apply_edit(&a, "A".into());
        assert!(store.is_dirty(&a));
        assert!(!store.is_dirty(&b));
        assert_eq!(store.save_all().unwrap().len(), 1);
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
    }

    #[test]
    fn shared_store_syncs_text_and_save_across_views() {
        let p = temp_file("shared.ui");
        assert_eq!(read_or_load(&p).unwrap(), "Window {}\n");
        assert_eq!(active_path().as_deref(), Some(p.as_path()));
        assert!(set_text(&p, "Window { text: \"shared\" }\n".into()));
        assert_eq!(read_or_load(&p).unwrap(), "Window { text: \"shared\" }\n");
        assert!(can_undo(&p));
        assert!(!can_redo(&p));
        assert!(history_summary(&p).contains("shared.ui"));
        save_path(&p).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "Window { text: \"shared\" }\n");
        let _ = std::fs::remove_file(&p);
    }
}
