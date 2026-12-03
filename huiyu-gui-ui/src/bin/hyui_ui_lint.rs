//! `hyui-ui-lint`（§29 建议 2）：目录级 `.ui` 结构体检工具，供 CI 一行调用。
//!
//! 对给定目录（可多个，缺省为当前目录）递归收集全部 `*.ui` 文件，逐个执行与
//! `#[view]` / `check_ui!` 完全同口径的校验：`@include` 展开 + 花括号配平 +
//! `{{…}}` 插值闭合（`validate_layout_structure`，走运行期同一个 logos 词法器）。
//!
//! 任何文件校验失败即打印「文件 + 行号 + 成因」并以非 0 退出码结束；全部通过退出 0。
//!
//! 用法：
//! ```text
//! cargo run -p huiyu-gui-ui --bin hyui-ui-lint -- assets/       # 单目录
//! cargo run -p huiyu-gui-ui --bin hyui-ui-lint -- assets/ ../app/assets/
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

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
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if matches!(name, "target" | "node_modules" | ".git") {
                    continue;
                }
            }
            collect_ui_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("ui") {
            out.push(path);
        }
    }
}

fn check_one(path: &Path) -> Result<(), String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("读取失败: {}", e))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut deps = Vec::new();
    let expanded = huiyu_gui_ui::tree::include::expand_includes_with_deps(&content, base_dir, &mut deps)
        .map_err(|e| format!("@include 展开失败: {}", e))?;
    huiyu_gui_ui::tree::tokenizer::validate_layout_structure(&expanded)
        .map_err(|e| format!("结构校验失败: {}", e))
}

fn main() -> ExitCode {
    let roots: Vec<String> = std::env::args().skip(1).collect();
    let roots: Vec<PathBuf> = if roots.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        roots.iter().map(PathBuf::from).collect()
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
    for f in &files {
        match check_one(f) {
            Ok(()) => {}
            Err(e) => {
                failed += 1;
                eprintln!("[FAIL] {}: {}", f.display(), e);
            }
        }
    }

    eprintln!(
        "[hyui-ui-lint] 共 {} 个 .ui 文件，{} 个失败",
        files.len(),
        failed
    );
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
