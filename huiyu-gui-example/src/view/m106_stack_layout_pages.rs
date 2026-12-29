//! §6.1 实机演示页：`StackLayout { current: {{page}} }` 的**运行时切页契约**与**切走即重建**代价。
//!
//! 落地自 advice.md §6.1。框架侧本轮**不改生产代码**——`fold_stack_layouts` 早已把
//! 绑定档 `current: {{page}}` 折叠成子件 `hidden: Expression("(page) != j")`，
//! 与 `hidden` / `width` 绑定共用同一条 `apply_layout_bindings` 通道；改状态即切页天然工作。
//! 无头契约由 `widget_factory.rs` 的 `stack_layout_runtime_switch_tests` 4 条常驻金标锁定，
//! 本页负责把这条契约**肉眼化**——三档布局 + 每档一个**未绑定的** `Input`：
//!
//! | 观察点 | 期望 | 反证 |
//! |--------|------|------|
//! | 顶部按钮「画廊 / 演讲者 / 影院」 | 按下后 StackLayout 立即切到对应包，**无需**任何重建或手动 set_attr | 若切不过去 → 折叠臂或 apply 腿被误挪走 |
//! | 每页**未绑定** `Input` 输入一串字符 | **切走再切回来**，字符清空 | 若字符还在 → widget 没被截断（与懒渲染判据 5 冲突，需回查 `is_hidden_component`） |
//! | 同页并列一枚**绑定** `text: {{field}}` 的 `Input` | 切走再切回来，字符**保留** | 若清空 → `apply_attr_bindings` 的 model→widget 回填腿断了 |
//!
//! 两枚 Input 并列才把边界钉死：同一次切页里，widget 态（未绑定）丢、model 态（绑定）留——
//! 证明「切走的页确实被销毁重建」，而「重建后由模型回填」正是让输入态跨切页存活的唯一正道。
//!
//! 进入方式：`--hy-start-view=ui/ac/m106_stack_layout_pages`（首帧直落，不进启动中心）。
//!
//! 顺带演示 §5.2 `#[view]` 的两项新能力：
//! - `#[default = "0"] page: i32`：初值走 `FromStr::from_str("0").unwrap_or_default()`；
//! - `fn on_init(&mut self)`：`new()` 里 `Default::default()` 之后自动调一次，
//!   把「画廊 / 演讲者 / 影院」三档标题写进 `hint` 字段（`#[state]` 绑定至 DSL `{{hint}}`）。

use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 三档布局标题，索引 = `page` 值（0=画廊、1=演讲者、2=影院）。
const PAGE_TITLES: [&str; 3] = ["画廊 · 三列平铺", "演讲者 · 单栏 + 备注", "影院 · 全屏播放器"];

/// `#[view]` 生成的 `impl Default` 会把 `page` 字段的初值走一遍
/// `FromStr::from_str("0").unwrap_or_default()` ⇒ 0；这就是 advice §5.2 的
/// 字段属性 `#[default = "字面量"]` 的落地示范。
#[view("ui/ac/m106_stack_layout_pages.ui")]
pub struct M106StackLayoutPages {
    /// 当前页下标；StackLayout 的 `current: {{page}}` 绑它（不加 `#[state]` 才进 DSL 绑定臂）。
    /// `#[default = "0"]` 定初值：`#[view]` 展开 `impl Default` 时走 `i32::from_str("0").unwrap_or_default()`。
    #[default = "0"]
    pub page: i32,
    /// 顶部读数：由 `on_init` 播种一次，按钮回调里改写。绑定至 `.ui` 的 `{{hint}}`。
    pub hint: String,
    /// 画廊页**绑定** Input 的模型态（`text: {{gallery_text}}`）：切走再回来由 `apply_attr_bindings`
    /// 回填 ⇒ 与同页未绑定 Input 形成「model 态留 / widget 态丢」的对照。`on_init` 播种哨兵值。
    pub gallery_text: String,
    /// 演讲者页绑定 Input 的模型态（`text: {{speaker_text}}`）。
    pub speaker_text: String,
    /// 影院页绑定 Input 的模型态（`text: {{cinema_text}}`）。
    pub cinema_text: String,
}

/// advice §5.2 的另一半：`fn on_init(&mut self)` 同步钩子由 `#[view]` 识别、
/// 在 `new()` 里 `Self::default()` 之后自动调一次。这里用它在视图挂窗前把首屏
/// 读数播种好——业务不再需要把同类初始化散落到 `on_create` 首行或调用点。
impl M106StackLayoutPages {
    fn on_init(&mut self) {
        self.hint = page_hint(self.page);
        // 绑定 Input 的模型态播种哨兵：肉眼一进页就见到「绑定框里有字」，切走再回来它仍在，
        // 与同页未绑定框（切回变空）形成即时对照，无须先手动输入才能看懂判据。
        self.gallery_text = "画廊 · 模型托管（切回仍在）".to_string();
        self.speaker_text = "演讲者 · 模型托管（切回仍在）".to_string();
        self.cinema_text = "影院 · 模型托管（切回仍在）".to_string();
    }
}

/// 生成顶部读数（纯函数，无头单测覆盖）。
fn page_hint(page: i32) -> String {
    let title = PAGE_TITLES
        .get(page as usize)
        .copied()
        .unwrap_or("未定义档位（page 应在 0..3）");
    format!("当前页: {page} · {title}\n（每页两枚 Input 对照：未绑定的切走再回来清空 = widget 态丢；绑定 {{.._text}} 的仍在 = model 态留 = §6.1 判据）")
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M106StackLayoutPages {
    async fn on_create(&mut self) {
        debug!("[M106] view created, page={} hint seeded by on_init", self.page);
        // `hint` 已由 `on_init` 播种；这里只复读一次日志，不再改写。
    }

    /// 「切到 0 页 · 画廊」：只改 `#[state] page`，StackLayout 经 `apply_layout_bindings`
    /// 自动截断非目标页。
    #[callback]
    async fn goto_gallery(&mut self) {
        self.set_page(0);
    }

    /// 「切到 1 页 · 演讲者」。
    #[callback]
    async fn goto_speaker(&mut self) {
        self.set_page(1);
    }

    /// 「切到 2 页 · 影院」。
    #[callback]
    async fn goto_cinema(&mut self) {
        self.set_page(2);
    }

    /// 三按钮共用：改 `page` + 同步 `hint`。StackLayout 侧**不需要**任何额外调用，
    /// 折叠臂已经把 hidden 表达式登记到 `layout_bindings`，改字段即可切页。
    fn set_page(&mut self, next: i32) {
        if self.page == next {
            debug!("[M106] page 未变（{}），仍刷一次 hint 让肉眼见到回调到达", next);
            self.hint = page_hint(next);
            return;
        }
        debug!("[M106] switch page {} → {}（走 fold_stack_layouts 的反应式绑定）", self.page, next);
        self.page = next;
        self.hint = page_hint(next);
    }
}

#[cfg(test)]
mod tests {
    use super::{page_hint, M106StackLayoutPages, PAGE_TITLES};
    use huiyu_gui::core::common::global_api;

    /// 门禁：视图注册、根为 `Window`、StackLayout 绑 `current: {{page}}`、三按钮 + 三页 id 齐备。
    #[test]
    fn m106_wires_stack_layout_runtime_switch() {
        let v = global_api::create_view("ui/ac/m106_stack_layout_pages")
            .expect("view 'ac/m106_stack_layout_pages' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "m106 页面内容不能为空");
        assert!(
            global_api::check_ui_is_window_root("ui/ac/m106_stack_layout_pages"),
            "根必须是 Window（--hy-start-view 硬要求）"
        );
        // 关键判据：StackLayout 的 current 必须走**绑定档**，才吃进 fold 的 binding_base 分支。
        assert!(
            ui.contains("current: {{page}}"),
            "StackLayout 必须绑 `current: {{{{page}}}}`（走反应式折叠臂），不能是常量"
        );
        // 三页 id + 三按钮回调都要接线；缺一个就无法演示三档切换。
        for id in ["slp_stack", "slp_page_gallery", "slp_page_speaker", "slp_page_cinema", "slp_hint"] {
            assert!(ui.contains(id), "missing id {id}");
        }
        for cb in ["goto_gallery", "goto_speaker", "goto_cinema"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        // 演示「切走即重建」的 Input 必须**未绑定** text；若绑了 {{...}} 就掩掉判据。
        for page_marker in ["画廊输入框", "演讲者输入框", "影院输入框"] {
            assert!(ui.contains(page_marker), "missing demo input label {page_marker}");
        }
        // 对照判据：同页须并列一枚**绑定** text 的 Input（widget 态丢 vs model 态留的边界）。
        for bind in ["text: {{gallery_text}}", "text: {{speaker_text}}", "text: {{cinema_text}}"] {
            assert!(ui.contains(bind), "missing bound-input contrast {bind}");
        }
        for bound_id in ["slp_input_gallery_bound", "slp_input_speaker_bound", "slp_input_cinema_bound"] {
            assert!(ui.contains(bound_id), "missing bound input id {bound_id}");
        }
    }

    /// advice §5.2 `#[default = "0"]` 端到端展开：`M106StackLayoutPages::default().page == 0`。
    /// 由 `#[view]` 宏生成的 `impl Default` 走 `i32::from_str("0").unwrap_or_default()`。
    #[test]
    fn default_lit_seeds_page_zero() {
        let v = M106StackLayoutPages::default();
        assert_eq!(v.page, 0, "#[default = \"0\"] 应经 FromStr 折成 i32 0");
    }

    /// advice §5.2 `fn on_init` 端到端展开：`new()` 里 `Default::default()` 之后调 `on_init`
    /// 一次，`hint` 字段应已被播种（含当前页标题）。
    #[test]
    fn on_init_seeds_hint_at_new() {
        let v = M106StackLayoutPages::new();
        assert!(
            v.hint.contains("当前页: 0") && v.hint.contains(PAGE_TITLES[0]),
            "on_init 应把 hint 播种成默认页的读数，实得: {:?}",
            v.hint
        );
    }

    /// advice #32 启动路径门禁：`global_api::create_view` 经 `#[view_impl]` 工厂建实例时
    /// 必须走 `new()`（而非 `default()`），使同步 `on_init()` 钩子至少执行一次。
    #[test]
    fn on_init_runs_through_global_api_create_view() {
        let view = global_api::create_view("ui/ac/m106_stack_layout_pages")
            .expect("view 'ac/m106_stack_layout_pages' not registered");
        let model = view
            .as_any()
            .expect("#[view_impl] 应代生 as_any")
            .downcast_ref::<M106StackLayoutPages>()
            .expect("downcast 应命中具体视图类型");
        assert!(
            model.hint.contains("当前页: 0"),
            "on_init 应经启动路径工厂执行并播种 hint，实得: {:?}",
            model.hint
        );
        assert!(
            model.gallery_text.contains("画廊"),
            "on_init 应播种绑定输入哨兵，实得: {:?}",
            model.gallery_text
        );
    }

    /// 读数纯函数：越界 page 必须**如实**提示「未定义档位」，不得静默显示上一档文本。
    #[test]
    fn page_hint_reports_out_of_range_honestly() {
        let s = page_hint(9);
        assert!(s.contains("未定义档位"), "越界页须如实点名，实得: {s}");
        let s2 = page_hint(2);
        assert!(s2.contains("影院"), "正常档须显示对应标题，实得: {s2}");
    }

    /// 对照判据的模型侧：`on_init` 须把三枚绑定 Input 的 model 态各播种成非空哨兵，
    /// 这样切页回来 `apply_attr_bindings` 才有值回填——「绑定框不空」的判据源头在此。
    #[test]
    fn on_init_seeds_bound_inputs_for_contrast() {
        let v = M106StackLayoutPages::new();
        assert!(v.gallery_text.contains("画廊") && !v.gallery_text.is_empty(), "绑定框 model 态须播种，实得: {:?}", v.gallery_text);
        assert!(v.speaker_text.contains("演讲者"), "实得: {:?}", v.speaker_text);
        assert!(v.cinema_text.contains("影院"), "实得: {:?}", v.cinema_text);
    }
}
