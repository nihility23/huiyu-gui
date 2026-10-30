//! 调试模式视图（`ui/debug`，crate 内 `assets/ui/debug.ui`）——对齐原型屏④，调试会话模拟器。
//!
//! 交互真实 + 数据模拟：继续(▶)/停止(■)/单步跳过/进入/跳出/重启、栈帧切换、断点启/禁、
//! 监视表达式增删、断点条件应用均为页内真实状态机；进程/断点命中/变量值皆为模拟数据。
//! 继续→约 1.8s（≈54 帧 @30fps）后命中断点由常驻 FrameAnimation 帧 tick 驱动（回调内早退）。
//! 左栈帧/断点、中代码/日志、右监视/局部变量六个区域经 `update_region` 整块重建（文本烤入），
//! 与向导 wiz_slot 同法——普通容器运行期不支持 visible 显隐，区域重建是框架既有用法。
//! 真实调试后端（rust-gdb/cdb 附加、DAP 协议）接入留待后续阶段。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 调用栈帧：(帧号, 函数名, 源文件, 行号)。原型 STACK 常量同构。
const FRAMES: [(&str, &str, &str, usize); 6] = [
    ("0", "DeviceMonitor::on_refresh", "src/device_monitor.rs", 9),
    ("1", "DeviceModel::refresh", "src/device_model.rs", 88),
    ("2", "hui::Application::exec", "hui/src/application.rs", 1834),
    ("3", "HuiBinding::update", "hui/src/binding.rs", 402),
    ("4", "SettingsPage::save", "ui/SettingsPage.ui", 58),
    ("5", "main", "src/main.rs", 112),
];

/// 断点列表初始值：(文件, 行, 启用)。点击行切换启/禁（原型 BPS 同构）。
const BP_SEED: [(&str, usize, bool); 4] = [
    ("src/device_monitor.rs", 9, true),
    ("src/device_model.rs", 88, true),
    ("ui/SettingsPage.ui", 58, true),
    ("src/main.rs", 112, true),
];

/// 会话状态编码（`#[view]` 宏字段需 Default+Display+FromStr，故以 usize 承载，不用 enum）。
pub const S_IDLE: usize = 0;
pub const S_RUNNING: usize = 1;
pub const S_PAUSED: usize = 2;
pub const S_STOPPED: usize = 3;

/// 变量行编解码：`name|value|kind`（同上原因以 `Vec<String>` 承载，渲染前拆列）。
fn split_row(s: &str) -> (&str, &str, &str) {
    let mut it = s.split('|');
    (
        it.next().unwrap_or(""),
        it.next().unwrap_or(""),
        it.next().unwrap_or(""),
    )
}

fn make_row(name: &str, value: &str, kind: &str) -> String {
    format!("{}|{}|{}", name, value, kind)
}

/// 按名称刷新行值（保留原类型列）；名称不存在则不动。返回是否命中（可无头单测）。
fn set_row_value(rows: &mut Vec<String>, name: &str, value: &str) -> bool {
    let mut hit = false;
    for r in rows.iter_mut() {
        let (n, _, k) = split_row(r);
        if n == name {
            *r = make_row(name, value, k);
            hit = true;
        }
    }
    hit
}

/// 挂起源码（device_monitor.rs，14 行，断点在第 9 行 emit_changed）。原型 DBG_SRC 同款。
const SRC_RS: [&str; 14] = [
    "impl DeviceMonitor {",
    "    /// 刷新设备状态（断点位于 emit 行）",
    "    pub fn on_refresh(&mut self) {",
    "        let index = self.index;",
    "        if index < 0 {",
    "            return;",
    "        }",
    "        self.state.emit_changed(index, self.state);",
    "        for i in 0..self.count() {",
    "            self.cache[i] = self.sample(i);",
    "        }",
    "        hui::invoke(\"refreshView\");",
    "    }",
    "}",
];

/// 非 Rust 帧源码（.ui 帧显 SettingsPage，其余帧显 main.rs 片段）。
const SRC_UI: [&str; 7] = [
    "<!-- ui/SettingsPage.ui -->",
    "<ui version=\"1.0\" engine=\"Huiyu-UI 2.15\">",
    "  <object class=\"ColumnLayout\" name=\"SettingsPage\">",
    "    <object class=\"ComboBox\" name=\"logLevel\" items=\"信息,警告,调试,错误\"/>",
    "    <method name=\"save\">device_model.commit()</method>",
    "  </object>",
    "</ui>",
];

const SRC_MAIN: [&str; 8] = [
    "mod device_monitor;",
    "",
    "fn main() {",
    "    tracing::init();",
    "    let app = hui::Application::new();",
    "    app.load(\"ui/MainForm.ui\");",
    "    app.exec();  // 断点帧回溯入口",
    "}",
];

/// 会话已结束时的提示（单步/继续早退并弹重启确认）。
const STOPPED_HINT: &str = "会话已结束或尚未启动，请先开始调试";

/// 烤入 DSL 字符串的转义：换行→\\n、双引号→单引号、反斜杠→斜杠（防片段破损）。
fn dsl_escape(s: &str) -> String {
    s.replace('\\', "/").replace('"', "'").replace('\n', "\\n")
}

/// 日志裁剪：仅保留最近 `keep` 条（面板定高，防无限膨胀）。纯函数可无头单测。
fn trim_log(lines: &mut Vec<String>, keep: usize) {
    if lines.len() > keep {
        let cut = lines.len() - keep;
        lines.drain(..cut);
    }
}

/// 帧号 → (源码行数组, 是否 .ui)。帧 0 恒为挂起帧 device_monitor.rs。
fn frame_source(frame: usize) -> (&'static [&'static str], bool) {
    match frame {
        0 => (&SRC_RS, false),
        4 => (&SRC_UI, true),
        _ => (&SRC_MAIN, false),
    }
}

// ===== 区域片段生成（纯函数：不碰 global_api，可无头交给 DSL 解析器自检）=====
// 硬约束：产物是**烤好后的静态文本**，不得出现字面 `{{` / `}}`——那是 DSL 的插值 token，
// 落在标识符位置会让 tokenizer::expect_ident 直接 panic；panic 发生在 huiyu-ui-loop 线程内
// 会静默打死整条事件/渲染循环（窗口留着但不响应 = 用户看到的「卡住」）。
// 因此花括号转义只允许出现在 `format!` 参数里；`push_str`/`to_string` 的普通字面量必须单反括号。

/// 变量行（编码串拆列后烤入）：名称 + 值 + 类型 +（监视区才有）删除按钮。
fn var_row(idx: usize, raw: &str, removable: bool) -> String {
    let (name, value, kind) = split_row(raw);
    let vcol = match kind {
        "String" => "#e6a23c",
        "bool" | "DeviceState" => "#3fb950",
        _ => "#79c0ff",
    };
    let mut s = format!(
        "\x20   HLayout {{ width: match_parent height: 26px space: 8px v-align: center\n\
        \x20       Label {{ text: \"{}\" font-size: 12px color: #c8c8d0 width: 90px height: wrap_content }}\n\
        \x20       Label {{ text: \"{}\" font-size: 12px color: {} width: 0 height: wrap_content weight: 1 }}\n\
        \x20       Label {{ text: \"{}\" font-size: 10.5px color: #5c6472 width: wrap_content height: wrap_content }}\n",
        dsl_escape(name), dsl_escape(value), vcol, dsl_escape(kind)
    );
    if removable {
        s.push_str(&format!(
            "\x20       Button {{ text: \"✕\" @click: \"dbg_watch_del_{}\" width: 22px height: 22px font-size: 11px color: #8a8a95 background-color: transparent border-width: 0 :hover {{ background-color: #3a2a2e }} }}\n",
            idx
        ));
    }
    // 关闭 HLayout：本行是普通字面量而非 format! 参数，花括号不得双写。
    s.push_str("\x20   }\n");
    s
}

/// 调用栈区片段（`current` 行高亮 + 可点切换帧）。
fn stack_fragment(frame: usize) -> String {
    let mut body = String::new();
    for (i, f) in FRAMES.iter().enumerate() {
        let cur = i == frame;
        let txt = format!("{} {} · {}:{}", if cur { "▶" } else { "  " }, f.1, f.2, f.3);
        body.push_str(&format!(
            "\x20   Button {{ text: \"{}\" @click: \"dbg_frame_{}\" width: match_parent height: 30px font-size: 11.5px color: {} background-color: {} border-width: 0 border-radius: 4px :hover {{ background-color: #2d2d31 }} }}\n",
            dsl_escape(&txt), i,
            if cur { "#4aa3ff" } else { "#c8c8d0" },
            if cur { BG_SEL } else { "transparent" },
        ));
    }
    format!("VLayout {{ width: match_parent height: wrap_content space: 2px\n{body}}}\n")
}

/// 断点区片段（🔴/⚪ 表征启/禁，点行切换）。
fn bp_fragment(bp_enabled: &[bool]) -> String {
    let mut body = String::new();
    for (i, b) in BP_SEED.iter().enumerate() {
        let on = bp_enabled.get(i).copied().unwrap_or(true);
        let txt = format!("{} {} 行 {}", if on { "🔴" } else { "⚪" }, b.0, b.1);
        body.push_str(&format!(
            "\x20   Button {{ text: \"{}\" @click: \"dbg_bp_{}\" width: match_parent height: 30px font-size: 11.5px color: {} background-color: transparent border-width: 0 border-radius: 4px :hover {{ background-color: #2d2d31 }} }}\n",
            dsl_escape(&txt), i,
            if on { "#c8c8d0" } else { "#6a6a75" },
        ));
    }
    format!("VLayout {{ width: match_parent height: wrap_content space: 2px\n{body}}}\n")
}

/// 挂起源码片段：逐行 Label，高亮行蓝底（等价原型 .ln.hl）。
fn code_fragment(frame: usize, hl_line: usize) -> String {
    let (src, _is_ui) = frame_source(frame);
    let mut body = String::new();
    for (i, line) in src.iter().enumerate() {
        let ln = i + 1;
        let hl = ln == hl_line;
        let shown = if line.is_empty() { " ".to_string() } else { (*line).to_string() };
        body.push_str(&format!(
            "\x20   HLayout {{ width: match_parent height: 24px space: 10px padding-left: 10px v-align: center background-color: {}\n\
            \x20       Label {{ text: \"{}\" font-size: 12px color: #4a5060 width: 34px height: wrap_content }}\n\
            \x20       Label {{ text: \"{}\" font-size: 12.5px color: {} width: 0 height: wrap_content weight: 1 }}\n\
            \x20   }}\n",
            if hl { BG_HL } else { "transparent" }, ln, dsl_escape(&shown),
            if hl { "#eaf2ff" } else { "#b6c2cf" },
        ));
    }
    let title = FRAMES[frame.min(FRAMES.len() - 1)].2;
    format!(
        "VLayout {{ width: match_parent height: wrap_content space: 0 padding-top: 6px padding-bottom: 6px\n\
        \x20   Label {{ text: \"{} · ■ 第 {} 行挂起\" font-size: 11.5px color: #3fb950 width: match_parent height: wrap_content padding: 6px }}\n\
        {body}}}\n",
        dsl_escape(title), hl_line
    )
}

/// 日志区片段（多条拼成一个 multiline Label）。
fn log_fragment(logs: &[String]) -> String {
    let joined = dsl_escape(&logs.join("\n"));
    format!(
        "VLayout {{ width: match_parent height: wrap_content space: 0 padding: 10px\n\
        \x20   Label {{ text: \"{}\" font-size: 11.5px color: #9a9aa5 width: match_parent height: wrap_content multiline: true }}\n\
        }}\n",
        joined
    )
}

/// 监视表达式区片段（空列表走占位 Label，仍是静态文本）。
fn watch_fragment(watches: &[String]) -> String {
    let mut body = String::new();
    for (i, w) in watches.iter().enumerate() {
        body.push_str(&var_row(i, w, true));
    }
    if body.is_empty() {
        // 非 format! 字面量：花括号必须单反，否则 `{{` 被当成 InterpolationStart。
        body = "\x20   Label { text: \"监视列表为空\" font-size: 12px color: #7a7a85 width: match_parent height: wrap_content }\n".to_string();
    }
    format!(
        "VLayout {{ width: match_parent height: wrap_content space: 2px padding-top: 4px\n{body}\
        \x20   Label {{ text: \"仅支持当前作用域内的变量与成员\" font-size: 10.5px color: #5c6472 width: match_parent height: wrap_content }}\n}}\n"
    )
}

/// 局部变量区片段。
fn locals_fragment(locals: &[String]) -> String {
    let mut body = String::new();
    for (i, w) in locals.iter().enumerate() {
        body.push_str(&var_row(i + 100, w, false));
    }
    format!("VLayout {{ width: match_parent height: wrap_content space: 2px padding-top: 4px\n{body}}}\n")
}

/// 调试视图模型。字段分两类：`{{}}` 绑定字段（静态骨架刷新）与会话状态机内部字段。
#[view("ui/debug.ui")]
pub struct DebugView {
    // ===== 静态骨架绑定（debug.ui / pages/debug.ui） =====
    /// 底部状态栏 / 工具条状态文本（`{{status_label}}`）
    pub status_label: String,
    /// 工具条当前帧函数名（`{{dbg_frame_fn}}`）
    pub dbg_frame_fn: String,
    /// 工具条当前帧位置（`{{dbg_frame_loc}}`）
    pub dbg_frame_loc: String,
    /// 断点条件区命中计数文本（`{{dbg_hit_text}}`）
    pub dbg_hit_text: String,
    /// 会话心跳帧开关（常驻 tick，非 Running 态回调内早退）
    pub dbg_running: bool,

    // ===== 会话状态机（仅视图内部读写，不进 DSL） =====
    /// 当前会话状态（见 [`S_IDLE`] 等常量）
    pub session: usize,
    /// 当前挂起帧（栈帧切换）
    pub frame: usize,
    /// 代码高亮行（1 起）
    pub hl_line: usize,
    /// 断点启用位图（与 BP_SEED 对齐）
    pub bp_enabled: Vec<bool>,
    /// 监视表达式列表（编码行 `name|value|kind`，含种子 5 条 + 用户添加）
    pub watches: Vec<String>,
    /// 局部变量列表（编码行，值随命中/单步刷新）
    pub locals: Vec<String>,
    /// 会话日志（时间戳 + 文本）
    pub logs: Vec<String>,
    /// 日志条数（递增序号，驱动伪时间戳）
    pub log_seq: u32,
    /// Running 态已推进的帧数（模拟 1.8s ≈ 54 帧）
    pub ticks: u32,
    /// 断点命中总次数
    pub hits: usize,
    /// 模拟变量 index
    pub index: i32,
    /// 模拟变量 self.load
    pub load: String,
    /// 递增伪随机种子（无外部依赖，值随操作变化即可）
    pub seed: u32,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl DebugView {
    /// 视图创建：初始化会话数据并渲染六个区域。
    async fn on_create(&mut self) {
        debug!("[Debug] view created");
        self.session = S_IDLE;
        self.frame = 0;
        self.hl_line = 9;
        self.bp_enabled = BP_SEED.iter().map(|(_, _, on)| *on).collect();
        self.watches = vec![
            make_row("cache[3]", "0.912", "f64"),
            make_row("self.label", "主控网关 A-01", "String"),
            make_row("self.state", "Running", "DeviceState"),
            make_row("index", "12", "i32"),
            make_row("self.count", "24", "usize"),
        ];
        self.locals = vec![
            make_row("self", "0x7ffe5c2a41d0", "&mut DeviceMonitor"),
            make_row("index", "12", "i32"),
            make_row("self.online", "true", "bool"),
            make_row("self.label", "主控网关 A-01", "String"),
            make_row("self.load", "0.862", "f64"),
            make_row("self.state", "DeviceState::Running", "DeviceState"),
        ];
        self.index = 12;
        self.load = "0.862".into();
        self.logs = vec![
            "10:24:01  Compiling hui v2.15.0".into(),
            "10:24:03  Compiling device-monitor v0.1.0 (~/Projects/device-monitor)".into(),
            "10:24:04  Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.8s · 0 错误，2 警告".into(),
            "10:24:04  warning: src/device_monitor.rs:9 隐式数值转换 i32 → f64".into(),
            "10:24:05  warning: ui/SettingsPage.ui:58 绑定循环依赖".into(),
        ];
        self.ticks = 0;
        self.hits = 12;
        self.seed = 7;
        self.log_seq = 6;
        self.dbg_running = true;
        self.sync_bar();
        self.render_all();
        self.status_label = "调试已停止 · 点 ▶ 启动会话（模拟附加进程 24817）".to_string();
    }

    /// 心跳帧：仅 Running 态推进「等待命中」计时（≈1.8s 后暂停并刷新变量）。
    #[callback]
    async fn on_dbg_tick(&mut self) {
        if self.session != S_RUNNING {
            return;
        }
        self.ticks += 1;
        if self.ticks >= 54 {
            self.on_breakpoint_hit();
        }
    }

    // ===== 区域渲染（update_region 整块重建，文本烤入） =====

    /// 同步工具条当前帧标签与命中计数。
    fn sync_bar(&mut self) {
        let f = &FRAMES[self.frame.min(FRAMES.len() - 1)];
        self.dbg_frame_fn = format!("{} · {}", f.1, f.2);
        self.dbg_frame_loc = format!("行 {}: 命中 {} 次", self.hl_line, self.hits);
        self.dbg_hit_text = format!("命中次数：{} / 不限 · 条件：index >= 10", self.hits);
    }

    /// 重建全部六个区域。
    fn render_all(&mut self) {
        self.render_stack();
        self.render_bps();
        self.render_code();
        self.render_log();
        self.render_watch();
        self.render_locals();
    }

    fn render_stack(&mut self) {
        global_api::get_instance().update_region("dbg_stack_slot", &stack_fragment(self.frame));
    }

    fn render_bps(&mut self) {
        global_api::get_instance().update_region("dbg_bp_slot", &bp_fragment(&self.bp_enabled));
    }

    /// 挂起源码：逐行 Label，高亮行蓝底（等价原型 .ln.hl）。
    fn render_code(&mut self) {
        global_api::get_instance().update_region("dbg_code_slot", &code_fragment(self.frame, self.hl_line));
    }

    fn render_log(&mut self) {
        global_api::get_instance().update_region("dbg_log_slot", &log_fragment(&self.logs));
    }

    fn render_watch(&mut self) {
        global_api::get_instance().update_region("dbg_watch_slot", &watch_fragment(&self.watches));
    }

    fn render_locals(&mut self) {
        global_api::get_instance().update_region("dbg_locals_slot", &locals_fragment(&self.locals));
    }

    // ===== 会话推进 =====

    /// 命中断点：Running → Paused，刷新模拟变量/日志/代码并重建区域。
    fn on_breakpoint_hit(&mut self) {
        self.session = S_PAUSED;
        self.ticks = 0;
        self.hits += 1;
        self.index = (5 + (self.bump_seed() % 26)) as i32;
        self.load = format!("0.{:03}", 500 + self.bump_seed() % 500);
        self.refresh_var_values();
        self.push_log(format!("在 src/device_monitor.rs:9 命中断点（第 {} 次）", self.hits));
        self.push_log("启动调试：rust-gdb 13.1 · 已附加进程 24817".to_string());
        self.status_label = format!("🐞 已暂停 · src/device_monitor.rs:{} · pid 24817", self.hl_line);
        self.sync_bar();
        self.render_code();
        self.render_log();
        self.render_watch();
        self.render_locals();
        global_api::notification("调试", &format!("命中断点 src/device_monitor.rs:9，变量已刷新（第 {} 次）", self.hits), MessageType::Success, 2400);
    }

    /// 命中/单步后把模拟变量值写回编码行（index / self.load / cache[3]）。
    fn refresh_var_values(&mut self) {
        let idx = self.index.to_string();
        let cache = format!("0.{:03}", 300 + self.bump_seed() % 700);
        set_row_value(&mut self.watches, "index", &idx);
        set_row_value(&mut self.watches, "cache[3]", &cache);
        set_row_value(&mut self.locals, "index", &idx);
        set_row_value(&mut self.locals, "self.load", &self.load);
    }

    /// 追加带时间戳日志并裁剪。
    fn push_log(&mut self, msg: String) {
        self.log_seq += 1;
        self.logs.push(format!("{}  {}", fake_clock(self.log_seq as u64), msg));
        trim_log(&mut self.logs, 40);
    }

    /// 递增伪随机种子（模拟数据只需“会变”）。
    fn bump_seed(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        (self.seed >> 8) % 1000
    }

    // ===== 工具条回调 =====

    /// ▶ 继续/启动：Idle/Paused → Running（帧 tick 约 1.8s 后命中）。
    #[callback]
    async fn on_run(&mut self) {
        if self.session == S_RUNNING {
            global_api::notification("调试", "调试会话已在运行中", MessageType::Warning, 2000);
            return;
        }
        if self.session == S_STOPPED {
            global_api::notification("调试", STOPPED_HINT, MessageType::Warning, 2200);
            global_api::show_dialog_by_ui_name("ui/debug");
            return;
        }
        self.session = S_RUNNING;
        self.ticks = 0;
        self.push_log("▶ 已继续执行，等待下一次断点命中…".to_string());
        self.status_label = "🐞 运行中 pid 24817 · rust-gdb 13.1".to_string();
        self.render_log();
        global_api::notification("调试", "已继续执行，等待下一次断点命中…", MessageType::Success, 2200);
    }

    /// ■ 停止：会话结束，需重启确认才能继续。
    #[callback]
    async fn on_stop(&mut self) {
        if self.session == S_STOPPED {
            global_api::notification("调试", "会话已处于停止状态", MessageType::Info, 1800);
            return;
        }
        self.session = S_STOPPED;
        self.ticks = 0;
        self.push_log("⏹ 调试会话已停止（进程 24817 已分离）".to_string());
        self.status_label = "⏹ 已停止 · 调试会话已结束".to_string();
        self.render_log();
        global_api::notification("调试", "调试会话已停止（进程 24817 已分离）", MessageType::Error, 2400);
    }

    /// ⟳ 重启：运行中直接重附加提示；已结束弹确认框。
    #[callback]
    async fn on_restart(&mut self) {
        if self.session == S_STOPPED {
            global_api::show_dialog_by_ui_name("ui/debug");
            return;
        }
        self.session = S_PAUSED;
        self.frame = 0;
        self.hl_line = 9;
        self.hits = 0;
        self.push_log("⟳ 调试会话已重启，进程 24817 重新附加".to_string());
        self.status_label = "🐞 已暂停 · src/device_monitor.rs:9（会话重启）".to_string();
        self.sync_bar();
        self.render_all();
        global_api::notification("调试", "调试会话已重启，进程 24817 重新附加", MessageType::Success, 2200);
    }

    #[callback]
    async fn on_step_over(&mut self) { self.step("跳过", 1); }
    #[callback]
    async fn on_step_in(&mut self) { self.step("进入", 1); }
    #[callback]
    async fn on_step_out(&mut self) { self.step("跳出", -1); }

    /// 单步核心：仅 Paused 可步；index+1、load 变化、高亮行移动、局部/监视刷新。
    fn step(&mut self, kind: &str, dir: i32) {
        match self.session {
            S_STOPPED => {
                global_api::notification("调试", STOPPED_HINT, MessageType::Warning, 2200);
                global_api::show_dialog_by_ui_name("ui/debug");
                return;
            }
            S_IDLE => {
                global_api::notification("调试", "会话尚未启动，点 ▶ 开始调试", MessageType::Warning, 2200);
                return;
            }
            S_RUNNING => {
                global_api::notification("调试", "程序运行中，等待断点命中后再单步", MessageType::Info, 2000);
                return;
            }
            _ => {}
        }
        let max = frame_source(self.frame).0.len();
        self.index = (self.index + 1).min(28);
        self.hl_line = (self.hl_line as i32 + dir).clamp(1, max as i32) as usize;
        self.load = format!("0.{:03}", 500 + self.bump_seed() % 500);
        self.refresh_var_values();
        self.status_label = format!("⏸ 单步{} · 行 {}", kind, self.hl_line);
        self.sync_bar();
        self.render_code();
        self.render_watch();
        self.render_locals();
        global_api::notification("调试", &format!("单步{} → 行 {}，index={}", kind, self.hl_line, self.index), MessageType::Info, 1800);
    }

    // ===== 栈帧切换（dbg_frame_0..5） =====

    #[callback] async fn dbg_frame_0(&mut self) { self.pick_frame(0); }
    #[callback] async fn dbg_frame_1(&mut self) { self.pick_frame(1); }
    #[callback] async fn dbg_frame_2(&mut self) { self.pick_frame(2); }
    #[callback] async fn dbg_frame_3(&mut self) { self.pick_frame(3); }
    #[callback] async fn dbg_frame_4(&mut self) { self.pick_frame(4); }
    #[callback] async fn dbg_frame_5(&mut self) { self.pick_frame(5); }

    fn pick_frame(&mut self, i: usize) {
        if self.session == S_IDLE || self.session == S_STOPPED {
            global_api::notification("调试", STOPPED_HINT, MessageType::Warning, 2000);
            return;
        }
        self.frame = i.min(FRAMES.len() - 1);
        let f = &FRAMES[self.frame];
        self.hl_line = if self.frame == 0 { self.hl_line.clamp(1, SRC_RS.len()) } else { f.3.min(frame_source(self.frame).0.len().max(1)) };
        self.sync_bar();
        self.render_stack();
        self.render_code();
        global_api::notification("调试", &format!("已切换到帧 {}：{}（{}:{}）", f.0, f.1, f.2, f.3), MessageType::Info, 2200);
    }

    // ===== 断点启/禁（dbg_bp_0..3） =====

    #[callback] async fn dbg_bp_0(&mut self) { self.toggle_bp(0); }
    #[callback] async fn dbg_bp_1(&mut self) { self.toggle_bp(1); }
    #[callback] async fn dbg_bp_2(&mut self) { self.toggle_bp(2); }
    #[callback] async fn dbg_bp_3(&mut self) { self.toggle_bp(3); }

    fn toggle_bp(&mut self, i: usize) {
        if i >= self.bp_enabled.len() {
            return;
        }
        self.bp_enabled[i] = !self.bp_enabled[i];
        let b = &BP_SEED[i];
        let on = self.bp_enabled[i];
        self.render_bps();
        global_api::notification("断点", &format!("断点已{}：{}:{}", if on { "启用" } else { "禁用" }, b.0, b.1), if on { MessageType::Success } else { MessageType::Warning }, 2000);
    }

    // ===== 监视表达式 =====

    /// Input 回车提交（@confirm 事件文本携带输入内容）。
    #[callback]
    async fn dbg_watch_add(&mut self, event: &Event) { self.add_watch(event.text()); }

    fn add_watch(&mut self, expr: String) {
        let expr = expr.trim().to_string();
        if expr.is_empty() {
            global_api::notification("监视", "请输入表达式后回车", MessageType::Warning, 1800);
            return;
        }
        if self.watches.iter().any(|w| split_row(w).0 == expr) {
            global_api::notification("监视", &format!("表达式 {} 已在监视列表中", expr), MessageType::Info, 2000);
            return;
        }
        let v = format!("0.{:03}", self.bump_seed() % 1000);
        self.watches.push(make_row(&expr, &v, "auto"));
        self.render_watch();
        global_api::notification("监视", &format!("已添加监视表达式：{}", expr), MessageType::Success, 2000);
    }

    #[callback] async fn dbg_watch_del_0(&mut self) { self.del_watch(0); }
    #[callback] async fn dbg_watch_del_1(&mut self) { self.del_watch(1); }
    #[callback] async fn dbg_watch_del_2(&mut self) { self.del_watch(2); }
    #[callback] async fn dbg_watch_del_3(&mut self) { self.del_watch(3); }
    #[callback] async fn dbg_watch_del_4(&mut self) { self.del_watch(4); }
    #[callback] async fn dbg_watch_del_5(&mut self) { self.del_watch(5); }
    #[callback] async fn dbg_watch_del_6(&mut self) { self.del_watch(6); }
    #[callback] async fn dbg_watch_del_7(&mut self) { self.del_watch(7); }
    #[callback] async fn dbg_watch_del_8(&mut self) { self.del_watch(8); }
    #[callback] async fn dbg_watch_del_9(&mut self) { self.del_watch(9); }

    fn del_watch(&mut self, i: usize) {
        if i < self.watches.len() {
            let raw = self.watches.remove(i);
            let (name, _, _) = split_row(&raw);
            self.render_watch();
            global_api::notification("监视", &format!("已移除监视：{}", name), MessageType::Info, 1800);
        }
    }

    /// 断点条件：真实回调（数据模拟，固定回显）。
    #[callback]
    async fn dbg_cond_apply(&mut self) {
        global_api::notification("断点条件", "断点条件已更新为 index >= 10", MessageType::Success, 2000);
    }

    // ===== 重启对话框 =====

    #[callback]
    async fn dbg_restart_yes(&mut self) {
        self.session = S_RUNNING;
        self.ticks = 0;
        self.hits = 0;
        self.frame = 0;
        self.hl_line = 9;
        self.push_log("⟳ 会话重启：重新附加进程 24817…".to_string());
        self.status_label = "🐞 运行中 pid 24817 · rust-gdb 13.1（重启）".to_string();
        self.sync_bar();
        self.render_all();
        global_api::notification("调试", "调试会话已重启，等待命中…", MessageType::Success, 2200);
    }

    #[callback]
    async fn dbg_restart_no(&mut self) {
        self.status_label = "已取消重启，保持会话结束状态".to_string();
    }

    // ===== 导航（沿用既有命名） =====

    /// 原地切回工作台（`ui/main`）。
    #[callback]
    async fn back_to_workbench(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }

    /// 原地返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    #[callback]
    async fn nav_welcome(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }
    #[callback]
    async fn nav_edit(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/main");
    }
    #[callback]
    async fn nav_designer(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/designer");
    }
    #[callback]
    async fn nav_wizard(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/wizard");
    }
    #[callback]
    async fn nav_debug(&mut self) {}
}

/// 卡片/行高亮底色（与深色板一致）。
const BG_SEL: &str = "#1e3a52";
const BG_HL: &str = "#0c3a5e";

/// 伪时间戳：由递增计数派生的模拟时钟（10:24:00 起步，逐条过秒）。
fn fake_clock(seq: u64) -> String {
    let t = 10 * 3600 + 24 * 60 + seq;
    format!("{:02}:{:02}:{:02}", (t / 3600) % 24, (t % 3600) / 60, t % 60)
}

// ==================== 无头单测（纯函数） ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsl_escape_breaks_nothing() {
        assert_eq!(dsl_escape("a\"b\\c"), "a'b/c");
        assert_eq!(dsl_escape("l1\nl2"), "l1\\nl2");
        assert!(!dsl_escape("<tag attr=\"v\"/>").contains('"'));
    }

    #[test]
    fn trim_log_keeps_recent() {
        let mut v: Vec<String> = (0..50).map(|i| i.to_string()).collect();
        trim_log(&mut v, 40);
        assert_eq!(v.len(), 40);
        assert_eq!(v[0], "10");
        trim_log(&mut v, 40);
        assert_eq!(v.len(), 40);
    }

    #[test]
    fn frame_source_mapping() {
        assert_eq!(frame_source(0).0.len(), SRC_RS.len());
        assert!(frame_source(4).1);
        assert!(!frame_source(5).1);
        assert_eq!(frame_source(99).0.len(), SRC_MAIN.len());
    }

    #[test]
    fn row_codec_roundtrip_and_value_update() {
        let raw = make_row("index", "12", "i32");
        assert_eq!(split_row(&raw), ("index", "12", "i32"));
        let mut rows = vec![raw, make_row("self.load", "0.862", "f64")];
        assert!(set_row_value(&mut rows, "index", "17"));
        assert_eq!(split_row(&rows[0]), ("index", "17", "i32"));
        // 未知名称不新增、不改其他行
        assert!(!set_row_value(&mut rows, "nope", "1"));
        assert_eq!(split_row(&rows[1]), ("self.load", "0.862", "f64"));
    }

    /// **卡死回归**：六个区域片段走的是运行期 `update_region` → `parse_layout` 同一条解析路径。
    /// 历史缺陷：`push_str("\x20   }}\n")` 是普通字面量不走 `format!` 转义，字面 `}}` 被词法器
    /// 读成 InterpolationEnd → `expect_ident` panic → huiyu-ui-loop 线程死亡 → 整窗冻结。
    /// 故同时守两条：① 产物不得含字面 `{{`/`}}`；② 必须能被真解析器解出非空组件树。
    #[test]
    fn dbg_fragments_are_parseable_dsl() {
        let bps: Vec<bool> = BP_SEED.iter().map(|(_, _, on)| *on).collect();
        let seed_watches = vec![
            make_row("cache[3]", "0.912", "f64"),
            make_row("self.label", "主控网关 A-01", "String"),
            make_row("self.state", "DeviceState::Running", "DeviceState"),
            make_row("self", "0x7ffe5c2a41d0", "&mut DeviceMonitor"),
        ];
        let cases: Vec<(&str, String)> = vec![
            ("stack", stack_fragment(0)),
            ("stack_last", stack_fragment(FRAMES.len() - 1)),
            ("bp", bp_fragment(&bps)),
            ("code_rs", code_fragment(0, 9)),
            ("code_ui", code_fragment(4, 1)),
            ("log", log_fragment(&["a:1  warn".into(), "b 2 中文".into()])),
            ("watch", watch_fragment(&seed_watches)),
            // 空监视列表：走占位 Label 分支（同样的历史隐患）
            ("watch_empty", watch_fragment(&[])),
            ("locals", locals_fragment(&seed_watches)),
            ("locals_empty", locals_fragment(&[])),
        ];
        for (name, frag) in cases {
            assert!(!frag.contains("{{"), "{name}: 片段含字面 {{{{");
            assert!(!frag.contains("}}"), "{name}: 片段含字面 }}}}）会被读成 InterpolationEnd");
            let tree = huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout(&frag);
            assert!(!tree.is_empty(), "{name}: 片段解析为空树");
        }
    }
}
