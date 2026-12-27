//! `hyui-ui-lint`（§29 建议 2，0.1.8 升级为结构化多诊断）：目录级 `.ui` 体检工具，供 CI 一行调用。
//!
//! 对给定目录（可多个，缺省为当前目录）递归收集全部 `*.ui` 文件，逐个执行
//! [`huiyu_gui_ui::tree::diagnostics::diagnose_source`]（结构 + CST 层统一诊断），
//! 一次打印**全部** `行:列 [级别][码] 原因（建议）`，而非首错即返；带 catalog 语义的
//! 完整诊断由 `huiyu_gui_core::ui::diagnostics::diagnose_ui` 提供，二者共享 [`Diagnostic`] 契约。
//!
//! 任何文件存在 Error 即打印并以非 0 退出码结束；全部通过退出 0。
//!
//! 用法：
//! ```text
//! cargo run -p huiyu-gui-ui --bin hyui-ui-lint -- assets/       # 单目录
//! cargo run -p huiyu-gui-ui --bin hyui-ui-lint -- assets/ ../app/assets/
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use huiyu_gui_ui::tree::diagnostics::{Diagnostics, diagnose_source};

fn collect_ui_files(root: &Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(root) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[hyui-ui-lint] 无法读取目录 {}: {}", root.display(), e);
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // 跳过构建产物目录
            if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && matches!(name, "target" | "node_modules" | ".git") {
                    continue;
                }
            collect_ui_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("ui") {
            out.push(path);
        }
    }
}

fn check_one(path: &Path) -> Result<Diagnostics, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("读取失败: {}", e))?;
    Ok(diagnose_source(&content).with_file(path.to_string_lossy().to_string()))
}

fn main() -> ExitCode {
    let roots: Vec<String> = std::env::args().skip(1).collect();
    let roots: Vec<PathBuf> = if roots.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        roots.iter().map(|p| PathBuf::from(p)).collect()
    };
    let mut files = Vec::new();
    for root in &roots {
        if root.is_file() {
            files.push(root.clone());
        } else {
            collect_ui_files(root, &mut files);
        }
    }
    files.sort();

    if files.is_empty() {
        eprintln!("[hyui-ui-lint] 未找到任何 .ui 文件（检查目录参数）");
        return ExitCode::FAILURE;
    }

    let mut failed = 0usize;
    let mut total_diags = 0usize;
    for f in &files {
        match check_one(f) {
            Ok(diags) => {
                total_diags += diags.len();
                if diags.has_errors() {
                    failed += 1;
                }
                for d in &diags.items {
                    println!("[{}] {}", if d.is_error() { "FAIL" } else { "WARN" }, d);
                }
            }
            Err(e) => {
                failed += 1;
                eprintln!("[FAIL] {}: {}", f.display(), e);
            }
        }
    }

    eprintln!(
        "[hyui-ui-lint] 共 {} 个 .ui 文件，{} 个失败，{} 条诊断",
        files.len(), failed, total_diags
    );
    if failed > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
