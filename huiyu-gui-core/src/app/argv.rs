//! 命令行 argv 预解析 + 进程级应用可读参数表
//!
//! 桌面入口（`app_main!` 展开的 `desktop_main`）在 `Application::new()` **之前**调用
//! `pre_parse`，把 `std::env::args()` 归成两张进程级表，供应用与框架各自读取：
//!
//! - **框架保留位** `framework_args`：以 `FRAMEWORK_PREFIX`（`--hy-`）起头的实参。目前只有
//!   `FRAMEWORK_START_VIEW`（`--hy-start-view=<ui_name>`）被赋予语义，其余一期仅识别、
//!   预留（为后续 `--hy-theme` / `--hy-locale` 等留出命名空间，避免与应用参数撞名）；
//! - **应用可读表** `app_args`：其余实参（不含 `argv[0]` 程序名），**保序**呈现给应用自解析。
//!
//! ## `--` 分隔（POSIX 约定）
//! 首个独立的 `--` 之后的一切**原样透传**进应用可读表（**即便形如 `--hy-*` 也按字面归应用**，框架不再解释）；
//! `--` 本身作分隔符**不入表**。`argv[0]`（程序名）恒被跳过。
//!
//! ## 跨平台口径（写死、不留「应该支持」）
//! `pre_parse` 只在**桌面**入口被调用；Web/Android/iOS 的入口**不调**本模块（`std::env::args()` 在 wasm
//! 不适用、移动端实参语义另议）⇒ 那些 target 上 `app_args` / `framework_args` 恒为**空表**（从未写入）。
//! 文档见 app-args 文档「不适用」条。本模块逻辑本身平台中立、纯 std、可无头单测。

use std::sync::{OnceLock, RwLock};

/// 框架侧保留参数前缀（含 `-` 与尾随 `-`）：`--hy-theme` 等归框架预留位。
pub const FRAMEWORK_PREFIX: &str = "--hy-";

/// 启动视图覆盖参数名：`--hy-start-view=<ui_name>`。
///
/// 存在的理由：无人值守回放 / CI 门禁需要「首帧就落某个夹具页」，而编译期 `start_view`
/// 是应用写死的。靠人手点击导航在 CI 里不可复现，靠应用自己改 start_view 又会污染发布产物。
/// 因此把它收进框架预留位：应用不改一行即可被外部指定起点（Web 侧早就有的 `?view=` 同一语义，
/// 此处是桌面侧的对称能力）。
pub const FRAMEWORK_START_VIEW: &str = "--hy-start-view";

/// 进程级 argv 归置结果。
#[derive(Default)]
struct Parsed {
    /// 应用可读表（保序、不含 `argv[0]`、不含 `--` 分隔符本身）。
    app: Vec<String>,
    /// 框架保留位（`--hy-*` 起头者）。
    framework: Vec<String>,
}

static PARSED: OnceLock<RwLock<Parsed>> = OnceLock::new();

fn parsed() -> &'static RwLock<Parsed> {
    PARSED.get_or_init(|| RwLock::new(Parsed::default()))
}

/// 把实参序列归成 `(应用可读表, 框架保留位)`。**纯函数、无副作用**，供 [`pre_parse`] 与单测共用。
///
/// 输入约定：与 `std::env::args()` 同形（首元素为程序名，恒被跳过）。规则见模块头。
fn classify(args: impl IntoIterator<Item = String>) -> (Vec<String>, Vec<String>) {
    let mut app = Vec::new();
    let mut framework = Vec::new();
    let mut it = args.into_iter();
    let _program = it.next(); // argv[0]：程序名，跳过
    let mut passthrough = false;
    for a in it {
        if passthrough {
            // `--` 之后：原样透传给应用，形如 `--hy-*` 也按字面归应用。
            app.push(a);
            continue;
        }
        if a == "--" {
            passthrough = true; // 分隔符本身不入任一表
            continue;
        }
        if a.starts_with(FRAMEWORK_PREFIX) {
            framework.push(a);
        } else {
            app.push(a);
        }
    }
    (app, framework)
}

/// 预解析并写入进程级表（**覆盖**既有内容，幂等可重入）。桌面入口在 `Application::new()` 前调一次。
pub fn pre_parse<I: IntoIterator<Item = String>>(args: I) {
    let (app, framework) = classify(args);
    let mut g = parsed().write().expect("argv lock poisoned");
    g.app = app;
    g.framework = framework;
}

/// 应用可读参数表（保序；非桌面未调 [`pre_parse`] ⇒ 空表）。转发到进程级存储的快照。
pub fn app_args() -> Vec<String> {
    parsed().read().expect("argv lock poisoned").app.clone()
}

/// 框架保留位清单（`--hy-*`）；一期仅识别不赋义，供诊断 / 后续框架参数消费。
pub fn framework_args() -> Vec<String> {
    parsed().read().expect("argv lock poisoned").framework.clone()
}

/// 该实参是否为框架保留形（`--hy-*` 起头，且**未**位于 `--` 之后）。供分类与文档口径复用。
pub fn is_framework_shape(arg: &str) -> bool {
    arg.starts_with(FRAMEWORK_PREFIX)
}

/// 启动视图覆盖（[`FRAMEWORK_START_VIEW`]）：解析 `--hy-start-view=<ui_name>`，未给或少给
/// 返回 `None`（调用方回落到编译期声明的 `start_view`）。
///
/// 只认 `=` 形态：`argv` 是按**单项**分类的，若允许 `--hy-start-view ui/x` 两段式，
/// 视图名就会落进应用可读表而参数本身落进框架表，同一个意图被拆成两半——那种歧义
/// 最终一定会在某个宿主里踩到。
pub fn start_view_override() -> Option<String> {
    framework_args().into_iter().find_map(|arg| {
        arg.strip_prefix(FRAMEWORK_START_VIEW)
            .and_then(|rest| rest.strip_prefix('='))
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    })
}

#[cfg(test)]
include!("../../core_tests/app/argv.rs");
