//! 新建项目向导视图（`ui/wizard`，crate 内 `assets/ui/wizard.ui`）——对齐原型屏③。
//!
//! 五步状态机（交互真实 + 数据模拟）：
//! ①模板选择 → ②项目名称与路径 → ③构建套件（多选，须含桌面目标）→ ④版本控制（单选）→ ⑤创建进度。
//! 左步骤条/底部按钮为静态骨架经 `{{}}` 绑定刷新；右侧步骤内容由 [`WidgetFactory::update_region`]
//! 以「文本烤入」方式整块重建（普通容器运行期不支持 visible 显隐，区域重建是框架既有用法，
//! 与设计器预览 preview_slot 同法）。创建进度由常驻 FrameAnimation 帧 tick 模拟（450ms/行 × 7 行），
//! 完成后 toast 并带新工程根进入工作台；真实脚手架生成保持占位文案（深度口径=数据模拟）。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::common::MessageType;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

use crate::project;

/// 创建进度日志行（原型 runWizardProg 的 7 步文案，逐行 450ms 烤入片段重建）。
const CREATE_STEPS: [&str; 7] = [
    "正在创建目录 …",
    "正在生成 Cargo.toml（edition 2021）…",
    "正在生成 src/main.rs / src/device_monitor.rs …",
    "正在生成 ui/MainForm.ui / ui/SettingsPage.ui …",
    "正在运行 cargo fetch 拉取依赖（huiyu-gui 工作区）…",
    "正在初始化版本控制 …",
    "项目创建完成 ✓",
];

/// 每行日志对应的帧 tick 数（30fps × 13 帧 ≈ 450ms，对齐原型 setInterval）。
const TICKS_PER_LINE: u32 = 13;

/// 卡片三态底色（选中/告警红/常规），与 pages/wizard.ui 深色板一致。
const BG_SEL: &str = "#1e3a52";
const BG_ERR: &str = "#3a1e26";
const BG_NRM: &str = "#26262c";

/// 转义烤入 DSL 字符串值的双引号（用户输入的名称/路径可能带引号，防片段破损）。
fn dsl_quote(s: &str) -> String {
    s.replace('"', "'")
}

/// 步骤条行文本：已完成显 ✓，当前显「数字 · 名称」，未达显「数字 · 名称（待配置）」。
/// 纯函数可无头单测。
fn step_mark(step: usize, cur: usize, name: &str) -> String {
    if step < cur {
        format!("✓ {}", name)
    } else if step == cur {
        format!("{} · {}", step, name)
    } else {
        format!("{} · {}（待配置）", step, name)
    }
}

/// 据 tick 数求当前日志行数：第 0 tick 即显首行，此后每 [`TICKS_PER_LINE`] 帧增一行，
/// 封顶 CREATE_STEPS.len()。纯函数可无头单测。
fn create_lines(ticks: u32) -> usize {
    (1 + ticks / TICKS_PER_LINE).min(CREATE_STEPS.len() as u32) as usize
}

/// 新建项目向导视图模型。
#[view("ui/wizard.ui")]
pub struct WizardView {
    // ===== 静态骨架绑定（pages/wizard.ui / wizard.ui） =====
    /// 底部状态栏文本（`{{status}}`）
    pub status: String,
    /// 左步骤条 1~5 行文本（`{{step1_text}}`…，含 ✓/编号/待配置标记）
    pub step1_text: String,
    pub step2_text: String,
    pub step3_text: String,
    pub step4_text: String,
    pub step5_text: String,
    /// 底部「上一步 / 下一步（完成 ✓ / 创建中…）」文本与置灰（Button 支持 text/disabled 运行期绑定）
    pub prev_text: String,
    pub prev_disabled: bool,
    pub next_text: String,
    pub next_disabled: bool,
    /// 创建进度帧动画开关（常驻 tick，空闲早退；避免运行期绑定 running 的不确定性）
    pub wiz_running: bool,

    // ===== 向导状态机（仅视图内部读写，不进 DSL） =====
    /// 当前步骤 1~5（5=创建进度页）
    pub step: usize,
    /// 所选模板
    pub template: String,
    /// 项目名称
    pub name: String,
    /// 项目路径
    pub path: String,
    /// 构建套件多选（桌面 msvc / gnu / Android）
    pub kit_desktop: bool,
    pub kit_gnu: bool,
    pub kit_android: bool,
    /// 构建配置
    pub build_type: String,
    pub hot_reload: bool,
    /// 版本控制（单选：Git / None）
    pub vcs: String,
    /// 创建流程进行标志与帧计数
    pub creating: bool,
    pub ticks: u32,
    /// 已烤入片段的日志行数（行数变化才值得重建区域，防无谓整块重建）
    pub lines_shown: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl WizardView {
    /// 视图创建：初始进入第 1 步并注入首个步骤片段。
    async fn on_create(&mut self) {
        debug!("[Wizard] view created");
        self.step = 1;
        self.template = "Desktop App".to_string();
        self.name = "device-monitor".to_string();
        self.path = String::new();
        self.kit_desktop = true;
        self.kit_gnu = false;
        self.kit_android = false;
        self.build_type = "dev (Debug)".to_string();
        self.hot_reload = true;
        self.vcs = "None".to_string();
        self.creating = false;
        self.ticks = 0;
        self.lines_shown = 0;
        self.wiz_running = true;
        self.render_step();
        self.status = "第 1 步：选择项目模板。".to_string();
    }

    /// 心跳帧：仅创建流程中推进进度（≈450ms 前进一行），空闲早退不扰动渲染。
    #[callback]
    async fn on_wiz_tick(&mut self) {
        if !self.creating {
            return;
        }
        self.ticks += 1;
        let lines = create_lines(self.ticks);
        if lines != self.lines_shown {
            self.render_create_panel();
        }
        if lines >= CREATE_STEPS.len() {
            self.finish_create();
        }
    }

    /// 完成创建：停 tick、toast、把新工程根写入待打开上下文并进工作台。
    fn finish_create(&mut self) {
        self.creating = false;
        self.wiz_running = false;
        self.next_text = "已完成 ✓".to_string();
        self.next_disabled = true;
        let root = self.effective_root();
        global_api::notification("新建项目", &format!("项目 {} 创建成功，已打开主编辑工作区", self.name), MessageType::Success, 3200);
        debug!("[Wizard] create finished, root = {}", root);
        global_api::get_instance().navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
    }

    /// 有效工程根：手填路径优先，留空回退 `~/Projects/<name>`（模拟口径，不落盘）。
    fn effective_root(&self) -> String {
        let p = self.path.trim();
        if !p.is_empty() {
            return p.to_string();
        }
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".to_string());
        format!("{}\\Projects\\{}", home.replace('\\', "/"), self.name.trim())
    }

    /// 按当前步骤写字段并整块重建 wiz_slot 片段。
    fn render_step(&mut self) {
        self.refresh_bar();
        let frag = match self.step {
            1 => self.fragment_template(),
            2 => self.fragment_name_path(),
            3 => self.fragment_kits(),
            4 => self.fragment_vcs(),
            _ => self.fragment_create(),
        };
        global_api::get_instance().update_region("wiz_slot", &frag);
    }

    /// 刷新左步骤条与底部按钮条的绑定字段。
    fn refresh_bar(&mut self) {
        self.step1_text = step_mark(1, self.step, "模板选择");
        self.step2_text = step_mark(2, self.step, "项目名称与路径");
        self.step3_text = step_mark(3, self.step, "构建套件");
        self.step4_text = step_mark(4, self.step, "版本控制");
        self.step5_text = if self.creating {
            "5 · 创建中…".to_string()
        } else if self.step >= 5 {
            "5 · 创建进度 ✓".to_string()
        } else {
            "5 · 创建进度（待配置）".to_string()
        };
        self.prev_disabled = self.step <= 1 || self.creating;
        if self.creating {
            self.next_text = "创建中…".to_string();
            self.next_disabled = true;
        } else {
            self.next_text = if self.step == 4 { "完成 ✓".to_string() } else { "下一步 →".to_string() };
            self.next_disabled = false;
        }
    }

    /// 仅重建创建进度面板（tick 驱动，步骤条不动）。
    fn render_create_panel(&mut self) {
        self.lines_shown = create_lines(self.ticks);
        let frag = self.fragment_create();
        global_api::get_instance().update_region("wiz_slot", &frag);
    }

    // ===== 步骤片段生成（文本烤入，无 {{}} 绑定） =====

    /// 片段外壳：标题 + 副标题 + 正文，返回 wiz_slot 的新子节点 DSL。
    fn shell(&self, title: &str, subtitle: &str, body: &str) -> String {
        format!(
            "VLayout {{ width: match_parent height: wrap_content space: 12px padding: 4px\n\
            \x20   Label {{ text: \"{title}\" font-size: 22px font-weight: bold color: #e6e6ea width: match_parent height: wrap_content }}\n\
            \x20   Label {{ text: \"{subtitle}\" font-size: 13px color: #8a8a95 width: match_parent height: wrap_content }}\n\
            {body}\
            }}\n"
        )
    }

    /// 可选卡片行（按钮实现，点击即回调；选中态蓝底 + ✓）。
    fn card(&self, cb: &str, mark: &str, title: &str, desc: &str, sel: bool, bg: &str) -> String {
        let _ = bg;
        format!(
            "\x20   Button {{ text: \"{mark} {title}\" @click: \"{cb}\" width: match_parent height: wrap_content font-size: 14px color: #e6e6ea background-color: {col} border-width: 0 border-radius: 10px padding: 14px :hover {{ background-color: #2f3a46 }} }}\n\
            \x20   Label {{ text: \"{desc}\" font-size: 11.5px color: #7a7a85 width: match_parent height: wrap_content }}\n",
            col = if sel { BG_SEL } else { BG_NRM }
        )
    }

    fn fragment_template(&self) -> String {
        let t = |name: &str, desc: &str, cb: &str| {
            let sel = self.template == name;
            self.card(cb, if sel { "✓" } else { "◇" }, name, desc, sel, BG_NRM)
        };
        let body = format!(
            "\x20   Label {{ text: \"项目模板\" font-size: 14px font-weight: bold color: #d0d0d5 width: match_parent height: wrap_content }}\n\
            {}\x20   HLayout {{ width: match_parent height: wrap_content space: 10px\n\
            \x20       Button {{ text: \"更新模板索引\" width: 130px height: 32px font-size: 12.5px color: #c8c8d0 background-color: #26262c border: 1px solid #33333a border-radius: 6px :hover {{ background-color: #2d2d31 }} @click: \"wiz_tpl_index\" }}\n\
            \x20   }}\n",
            t("Desktop App", "桌面应用（winit + tiny-skia，Windows/Linux/macOS）", "wiz_tpl_desktop")
                + &t("UI 组件库", "纯 .ui 组件与样式工程，供其他项目引用", "wiz_tpl_uilib")
                + &t("CLI Tool", "命令行工具（模板内含 Huiyu GUI 依赖占位）", "wiz_tpl_cli")
        );
        self.shell("选择项目模板", "模板决定目录结构与脚手架文件组合，创建后仍可手动增删。", &body)
    }

    fn fragment_name_path(&self) -> String {
        let body = format!(
            "\x20   Label {{ text: \"项目名称\" font-size: 12px color: #9a9aa5 width: match_parent height: wrap_content }}\n\
            \x20   Input {{ placeholder: \"my-huiyu-app\" text: \"{name}\" @confirm: \"wiz_name_ok\" width: match_parent height: 32px font-size: 13px color: #d7dce4 background-color: #12141a border: 1px solid #3a4050 border-radius: 6px }}\n\
            \x20   Label {{ text: \"项目路径（留空 = ~/Projects/名称）\" font-size: 12px color: #9a9aa5 width: match_parent height: wrap_content }}\n\
            \x20   Input {{ placeholder: \"留空则使用默认路径\" text: \"{path}\" @confirm: \"wiz_path_ok\" width: match_parent height: 32px font-size: 13px color: #d7dce4 background-color: #12141a border: 1px solid #3a4050 border-radius: 6px }}\n\
            \x20   Label {{ text: \"将创建到：{root} · 模板：{tpl}\" font-size: 11.5px color: #4aa3ff width: match_parent height: wrap_content multiline: true }}\n",
            name = dsl_quote(&self.name),
            path = dsl_quote(&self.path),
            root = dsl_quote(&self.effective_root()),
            tpl = dsl_quote(&self.template),
        );
        self.shell("项目名称与路径", "名称将用作 crate 名与包名（小写字母/数字/连字符）。", &body)
    }

    fn fragment_kits(&self) -> String {
        let desk_ok = self.kit_desktop || self.kit_gnu;
        let warn_bg = if desk_ok { BG_NRM } else { BG_ERR };
        let body = format!(
            "\x20   Label {{ text: \"可用工具链（3）· 多选\" font-size: 14px font-weight: bold color: #d0d0d5 width: match_parent height: wrap_content }}\n\
            {}\
            {}\
            {}\
            \x20   Label {{ text: \"{warn}\" font-size: 12px color: {wcol} width: match_parent height: wrap_content multiline: true }}\n\
            \x20   HLayout {{ width: match_parent height: wrap_content space: 10px v-align: center\n\
            \x20       Label {{ text: \"默认构建类型\" font-size: 12px color: #9a9aa5 width: wrap_content height: wrap_content }}\n\
            \x20       Button {{ text: \"dev (Debug)\" @click: \"wiz_bt_debug\" width: 130px height: 32px font-size: 12.5px color: #e6e6ea background-color: {dbg} border-width: 0 border-radius: 6px :hover {{ background-color: #2f3a46 }} }}\n\
            \x20       Button {{ text: \"release\" @click: \"wiz_bt_release\" width: 130px height: 32px font-size: 12.5px color: #e6e6ea background-color: {rel} border-width: 0 border-radius: 6px :hover {{ background-color: #2f3a46 }} }}\n\
            \x20       CheckBox {{ text: \"启用 .ui 热重载\" checked: {hr} @change: \"wiz_toggle_reload\" width: wrap_content height: 30px font-size: 12.5px color: #d0d0d5 }}\n\
            \x20   }}\n\
            \x20   Label {{ text: \"摘要：{name} · {root} · 模板 {tpl} · VCS {vcs}\" font-size: 12px color: #4aa3ff width: match_parent height: wrap_content multiline: true }}\n",
            self.card("wiz_kit_desktop", if self.kit_desktop { "✓" } else { "□" },
                "桌面 · stable-x86_64-pc-windows-msvc", "rustc 1.82 · MSVC 19.41 · 调试器：WinDbg (cdb)", self.kit_desktop, warn_bg),
            self.card("wiz_kit_gnu", if self.kit_gnu { "✓" } else { "□" },
                "桌面 · stable-x86_64-unknown-linux-gnu", "rustc 1.82 · GCC 13.2 · 调试器：GDB 13.1", self.kit_gnu, warn_bg),
            self.card("wiz_kit_android", if self.kit_android { "✓" } else { "□" },
                "Android · aarch64-linux-android", "rustc 1.82 · NDK 26 · Clang 17 · 调试器：LLDB", self.kit_android, BG_NRM),
            warn = if desk_ok { "" } else { "⚠ 至少选择一个桌面目标才能继续" },
            wcol = if desk_ok { "#7a7a85" } else { "#f56c6c" },
            dbg = if self.build_type.starts_with("dev") { BG_SEL } else { BG_NRM },
            rel = if self.build_type.starts_with("release") { BG_SEL } else { BG_NRM },
            hr = self.hot_reload,
            name = dsl_quote(&self.name),
            root = dsl_quote(&self.effective_root()),
            tpl = dsl_quote(&self.template),
            vcs = dsl_quote(&self.vcs),
        );
        self.shell("选择工具链", "为项目选择用于构建与调试的工具链（Target）。至少选择一个桌面目标。", &body)
    }

    fn fragment_vcs(&self) -> String {
        let body = format!(
            "\x20   Label {{ text: \"版本控制系统 · 单选\" font-size: 14px font-weight: bold color: #d0d0d5 width: match_parent height: wrap_content }}\n\
            {}\
            {}\
            \x20   Label {{ text: \"当前选择：{vcs}。点「完成 ✓」开始创建项目。\" font-size: 12px color: #7a7a85 width: match_parent height: wrap_content }}\n",
            self.card("wiz_vcs_git", if self.vcs == "Git" { "◉" } else { "◎" },
                "🌿 Git", "使用 Git 初始化仓库并创建首次提交", self.vcs == "Git", BG_NRM),
            self.card("wiz_vcs_none", if self.vcs == "None" { "◉" } else { "◎" },
                "🚫 无", "跳过版本控制配置，稍后可随时添加", self.vcs == "None", BG_NRM),
            vcs = dsl_quote(&self.vcs),
        );
        self.shell("版本控制", "为项目配置版本控制系统，也可以稍后在项目中配置。", &body)
    }

    fn fragment_create(&self) -> String {
        let lines = self.lines_shown.max(1);
        let pct = (lines * 100) / CREATE_STEPS.len();
        let log = CREATE_STEPS[..lines].join("\\n");
        format!(
            "VLayout {{ width: match_parent height: wrap_content space: 12px padding: 4px\n\
            \x20   Label {{ text: \"正在创建项目…\" font-size: 22px font-weight: bold color: #e6e6ea width: match_parent height: wrap_content }}\n\
            \x20   Progress {{ value: {pct} show-percentage: true width: match_parent height: 26px color: #2f81f7 background-color: #26262c border-radius: 6px }}\n\
            \x20   Label {{ text: \"{log}\" font-size: 12.5px color: #3fb950 width: match_parent height: wrap_content multiline: true }}\n\
            }}\n"
        )
    }

    // ===== 状态机回调 =====

    /// 「下一步 / 完成 ✓」：前进（含桌面目标校验与启动创建）。
    #[callback]
    async fn wiz_next(&mut self) {
        self.nav(1);
    }

    /// 「← 上一步」：回退。
    #[callback]
    async fn wiz_prev(&mut self) {
        self.nav(-1);
    }

    /// 前进/后退核心：校验 → 迁移 → 重建。
    fn nav(&mut self, dir: i32) {
        if self.creating {
            return;
        }
        if dir > 0 {
            match self.step {
                1 => {}
                2 => {
                    if self.name.trim().is_empty() {
                        global_api::notification("新建项目", "项目名称不能为空", MessageType::Error, 2600);
                        self.status = "校验未通过：项目名称不能为空。".to_string();
                        return;
                    }
                }
                3 => {
                    if !(self.kit_desktop || self.kit_gnu) {
                        global_api::notification("新建项目", "至少选择一个桌面目标才能继续", MessageType::Error, 2800);
                        self.status = "校验未通过：至少选择一个桌面目标。".to_string();
                        self.render_step();
                        return;
                    }
                }
                4 => {
                    // 进入创建进度页：帧 tick 模拟脚手架生成。
                    self.step = 5;
                    self.creating = true;
                    self.ticks = 0;
                    self.lines_shown = 0;
                    self.status = format!("正在创建项目 {} …（模拟脚手架生成）", self.name);
                    self.render_step();
                    debug!("[Wizard] create started");
                    return;
                }
                _ => {}
            }
            self.step = (self.step + 1).min(5);
        } else {
            self.step = self.step.saturating_sub(1).max(1);
        }
        self.status = format!("第 {} 步：{}。", self.step, ["模板选择", "项目名称与路径", "构建套件", "版本控制", "创建进度"][(self.step - 1).min(4)]);
        self.render_step();
    }

    /// 步骤条点击跳转（创建中禁用；仅允许直达已到达过的步骤）。
    #[callback]
    async fn wiz_goto_1(&mut self) { self.goto(1); }
    #[callback]
    async fn wiz_goto_2(&mut self) { self.goto(2); }
    #[callback]
    async fn wiz_goto_3(&mut self) { self.goto(3); }
    #[callback]
    async fn wiz_goto_4(&mut self) { self.goto(4); }
    #[callback]
    async fn wiz_goto_5(&mut self) { self.goto(5); }

    fn goto(&mut self, n: usize) {
        if self.creating {
            global_api::notification("新建项目", "项目创建中，请等待完成", MessageType::Warning, 2200);
            return;
        }
        if n == self.step {
            return;
        }
        self.step = n;
        self.status = format!("已跳转到第 {} 步。", n);
        self.render_step();
    }

    // ===== 步骤①：模板 =====

    #[callback]
    async fn wiz_tpl_desktop(&mut self) { self.pick_template("Desktop App"); }
    #[callback]
    async fn wiz_tpl_uilib(&mut self) { self.pick_template("UI 组件库"); }
    #[callback]
    async fn wiz_tpl_cli(&mut self) { self.pick_template("CLI Tool"); }

    fn pick_template(&mut self, tpl: &str) {
        self.template = tpl.to_string();
        global_api::notification("模板选择", &format!("已选择模板：{}", tpl), MessageType::Success, 2000);
        self.status = format!("模板已选择：{}。", tpl);
        self.render_step();
    }

    /// 「更新模板索引」：真实网络拉取不在本轮口径，占位提示。
    #[callback]
    async fn wiz_tpl_index(&mut self) {
        global_api::notification("模板索引", "模板索引更新需在「设置 › 模板仓库」配置源后启用", MessageType::Info, 2600);
    }

    // ===== 步骤②：名称与路径 =====

    #[callback]
    async fn wiz_name_ok(&mut self, event: &Event) {
        self.name = event.text();
        self.status = format!("项目名称：{}", self.name);
        self.render_step();
    }
    #[callback]
    async fn wiz_path_ok(&mut self, event: &Event) {
        self.path = event.text();
        self.status = format!("项目路径：{}", if self.path.trim().is_empty() { "（默认 ~/Projects）" } else { &self.path });
        self.render_step();
    }

    // ===== 步骤③：套件与构建配置 =====

    #[callback]
    async fn wiz_kit_desktop(&mut self) { self.toggle_kit(1); }
    #[callback]
    async fn wiz_kit_gnu(&mut self) { self.toggle_kit(2); }
    #[callback]
    async fn wiz_kit_android(&mut self) { self.toggle_kit(3); }

    fn toggle_kit(&mut self, which: u8) {
        let (label, cur) = match which {
            1 => ("桌面 msvc", &mut self.kit_desktop),
            2 => ("桌面 gnu", &mut self.kit_gnu),
            _ => ("Android", &mut self.kit_android),
        };
        *cur = !*cur;
        global_api::notification(
            "构建套件",
            &format!("{}工具链：{}（{}）", if *cur { "已选择" } else { "已取消" }, label, if *cur { "✓" } else { "□" }),
            MessageType::Success,
            2000,
        );
        self.status = format!("构建套件已更新：桌面msvc={} 桌面gnu={} Android={}", self.kit_desktop, self.kit_gnu, self.kit_android);
        self.render_step();
    }

    #[callback]
    async fn wiz_bt_debug(&mut self) { self.set_build_type("dev (Debug)"); }
    #[callback]
    async fn wiz_bt_release(&mut self) { self.set_build_type("release"); }

    fn set_build_type(&mut self, bt: &str) {
        self.build_type = bt.to_string();
        global_api::notification("构建配置", &format!("构建类型：{}", bt), MessageType::Success, 2000);
        self.render_step();
    }

    /// CheckBox @change 回写（事件文本携带新勾选态）。
    #[callback]
    async fn wiz_toggle_reload(&mut self, event: &Event) {
        let t = event.text();
        self.hot_reload = matches!(t.trim(), "true" | "1" | "on");
        global_api::notification("构建配置", if self.hot_reload { "已启用 .ui 热重载" } else { "已关闭 .ui 热重载" }, MessageType::Success, 2000);
        self.render_step();
    }

    // ===== 步骤④：版本控制 =====

    #[callback]
    async fn wiz_vcs_git(&mut self) { self.pick_vcs("Git"); }
    #[callback]
    async fn wiz_vcs_none(&mut self) { self.pick_vcs("None"); }

    fn pick_vcs(&mut self, vcs: &str) {
        self.vcs = vcs.to_string();
        global_api::notification("版本控制", &format!("版本控制：{}", vcs), MessageType::Success, 2000);
        self.status = format!("版本控制：{}", vcs);
        self.render_step();
    }

    // ===== 底部按钮条 =====

    /// 「使用推荐的默认设置」：一键套默认（msvc 桌面 + Debug + 热重载 + Git）并直达第 4 步。
    #[callback]
    async fn wiz_defaults(&mut self) {
        if self.creating {
            return;
        }
        self.kit_desktop = true;
        self.kit_gnu = false;
        self.kit_android = false;
        self.build_type = "dev (Debug)".to_string();
        self.hot_reload = true;
        self.vcs = "Git".to_string();
        global_api::notification("默认设置", "已启用推荐的默认设置（桌面 msvc · Debug · 热重载 · Git）", MessageType::Success, 2600);
        self.status = "已套用推荐默认设置，可直接点「完成 ✓」。".to_string();
        self.step = 4;
        self.render_step();
    }

    /// 「取消」：弹确认对话框（Dialog 浮层，声明于 wizard.ui 根部）。
    #[callback]
    async fn wiz_cancel(&mut self) {
        if self.creating {
            global_api::notification("新建项目", "项目创建中，无法取消", MessageType::Warning, 2200);
            return;
        }
        global_api::show_dialog_by_ui_name("ui/wizard");
    }

    /// 对话框「确认取消」：回欢迎页（Dialog 自带按钮点击后自动隐藏）。
    #[callback]
    async fn wiz_cancel_yes(&mut self) {
        debug!("[Wizard] cancel confirmed, back to welcome");
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 对话框「继续配置」：留在向导（Dialog 自动隐藏）。
    #[callback]
    async fn wiz_cancel_no(&mut self) {
        self.status = "已继续配置向导。".to_string();
    }

    // ===== 顶部菜单与常驻导航（沿用既有命名） =====

    /// 返回首页（`ui/welcome`）。
    #[callback]
    async fn go_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/welcome");
    }

    /// 「进入工作区」：带当前向导工程根进工作台。
    #[callback]
    async fn on_menu_new(&mut self) {
        let root = self.effective_root();
        global_api::get_instance().navigate_to_view_in_place_with("ui/main", project::PENDING_ROOT_KEY, &root);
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
    async fn nav_wizard(&mut self) {}
    #[callback]
    async fn nav_debug(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/debug");
    }
}

// ==================== 无头单测（纯函数） ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_mark_states() {
        assert_eq!(step_mark(1, 3, "模板选择"), "✓ 模板选择");
        assert_eq!(step_mark(3, 3, "构建套件"), "3 · 构建套件");
        assert_eq!(step_mark(4, 3, "版本控制"), "4 · 版本控制（待配置）");
    }

    #[test]
    fn create_lines_climbs_and_caps() {
        assert_eq!(create_lines(0), 1);
        assert_eq!(create_lines(TICKS_PER_LINE - 1), 1);
        assert_eq!(create_lines(TICKS_PER_LINE), 2);
        assert_eq!(create_lines(TICKS_PER_LINE * 2), 3);
        assert_eq!(create_lines(TICKS_PER_LINE * 99), CREATE_STEPS.len());
    }

    #[test]
    fn dsl_quote_escapes_double_quote() {
        assert_eq!(dsl_quote("a\"b"), "a'b");
        assert_eq!(dsl_quote("plain"), "plain");
    }
}
