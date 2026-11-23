//! advice §59 / §62 框架侧验收页（五处同步的 ⑤，可目视对照）
//!
//! 这一页的用途是**验收**而不是「再讲一遍语法」：把 §59 与 §62 新增的每个属性 / 方法都接到屏幕上，
//! 肉眼看到行为、状态行看到读数。分两段：
//!
//! - **§59（Tree 搜索接入面）**
//!   - ① `filter-text: {{tree_kw}}`：关键词走属性绑定（与 List 同名，非空即自动开 `searchable`）；
//!   - ② `search-match-key: false`：左树 key 不参与匹配，右树留默认（存量口径）做对照；
//!   - ③ `visible_row_count()`：状态行直接报可见行数，业务不必自己重抄一份匹配判据；
//!   - ④ `event.view_id`：回调里用 `with_tree_by_id_in_view(view_id, …)` 精确寻址（兜底才退回全局）；
//!   - ⑤ Input 的 × 只派发 `@clear`、不发 `@input` ⇒ 页面把 `@clear` 也接到同一回调。
//! - **§62（Table 单元格 / 浮层多行）**
//!   - ①②③ 三张同数据表：不写 / `max-lines: 3` / `max-lines: 2`，外加运行期改 `max-lines`、`elide` 的按钮；
//!   - ④⑤⑥⑦ 被截断的格悬停即出浮层（浮层几何按内容算、按行排、落不下就翻到格上并钳进可视区）。
//!
//! 回调里凡是「按 id 找组件」都先试 `*_by_id_in_view(event.view_id, …)`、`None` 才退回全局版，
//! 因为 `event.view_id` 只由派发入口回填——单测/手工造事件时恒为 `None`，退回分支必须活着。
//!
//! UI 见 `assets/ui/ac/verify_59_62.ui`。

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::component::widget::table::Table;
use huiyu_gui::core::component::widget::tree::Tree;
use huiyu_gui::core::component::widget::widget_trait::Widget;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// §59 验收树节点：`#[key] id` 就是参与匹配的那把 key，`name` 是 `display_value`。
/// 敲纯数字关键词时，「key 参与 / 不参与」两档的差异就落在这一页上。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct VerifyTreeNode {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<VerifyTreeNode>,
}

/// §62 验收表格行：`note` 里带硬换行（`\n`），`detail` 是超长单行（悬停浮层全显）。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct VerifyCellRow {
    pub name: String,
    pub note: String,
    pub detail: String,
}

/// 左树：`search-match-key: false`（key 不参与）。
const TREE_KEY_OFF: &str = "v59_tree_off";
/// 右树：默认口径（key 参与）。
const TREE_KEY_ON: &str = "v59_tree_on";
/// §62 运行期改 `max-lines` / `elide` 的目标表（DSL 初始 `max-lines: 2`）。
const TABLE_RUNTIME: &str = "v62_table_runtime";

/// 两棵树共用的种子数据：名字里有「张」，key 里有「9」——两条判据各自能单独命中。
fn seed_tree() -> Vec<VerifyTreeNode> {
    fn leaf(id: u64, name: &str) -> VerifyTreeNode {
        VerifyTreeNode { id, name: name.to_string(), children: Vec::new() }
    }
    vec![
        VerifyTreeNode {
            id: 1,
            name: "用户中心".to_string(),
            children: vec![leaf(11, "张三"), leaf(12, "李四"), leaf(91, "王五")],
        },
        VerifyTreeNode {
            id: 2,
            name: "订单中心".to_string(),
            children: vec![leaf(21, "张敏"), leaf(22, "赵六")],
        },
    ]
}

/// 三张表共用的种子数据：每行 `note` 都是三段（两硬换行），第三段足够长以便被列宽截断。
fn seed_cells() -> Vec<VerifyCellRow> {
    vec![
        VerifyCellRow {
            name: "张三".to_string(),
            note: "第一段：门诊 8:00-12:00\n第二段：复诊提醒 14:00\n第三段：这一段刻意写得足够长，用来验证 max-lines 砍到第 2 行时末行会补省略号".to_string(),
            detail: "这是一条没有硬换行的超长明细，用来验证单元格末尾省略号与悬停浮层全显（浮层宽不超过表宽）".to_string(),
        },
        VerifyCellRow {
            name: "李四".to_string(),
            note: "第一段：住院 3 天\n第二段：出院带药\n第三段：随访电话已排期，家属联系人待补".to_string(),
            detail: "2026-11-20 入院 / 2026-11-23 出院；主诉胸痛，心电图 ST 段抬高，建议复查".to_string(),
        },
        VerifyCellRow {
            name: "王五".to_string(),
            note: "第一段：体检复查\n第二段：血脂偏高\n第三段：建议三个月后复查并控制饮食".to_string(),
            detail: "无既往史；本次为年度体检复查，血常规、肝肾功能待出".to_string(),
        },
    ]
}

/// 关键词显示用（空串写成「（空）」，免得状态行出现两个引号贴在一起）。
fn kw_label(kw: &str) -> String {
    if kw.is_empty() { "（空）".to_string() } else { format!("「{kw}」") }
}

/// 读一棵 Tree 的过滤读数：`(是否命中, 可见行数, 关键词, key 是否参与匹配)`。
///
/// `view_id` 有值时走 `with_tree_by_id_in_view`（advice §59 ④ 的精确寻址），`None`（单测/手工造事件）
/// 才退回「遍历所有视图、首中即返」的旧入口。
fn read_tree(view_id: Option<u64>, id: &str) -> (bool, usize, String, bool) {
    let mut rows = 0usize;
    let mut kw = String::new();
    let mut match_key = true;
    let hit = match view_id {
        Some(vid) => global_api::with_tree_by_id_in_view(vid, id, |t: &mut Tree| {
            rows = t.visible_row_count();
            kw = t.search_keyword().to_string();
            match_key = t.search_match_key;
        }),
        None => global_api::with_tree_by_id(id, |t: &mut Tree| {
            rows = t.visible_row_count();
            kw = t.search_keyword().to_string();
            match_key = t.search_match_key;
        }),
    };
    (hit, rows, kw, match_key)
}

/// 给一棵 Tree 下关键词（命令式入口，§59 ① 的第二条通道）。
fn set_tree_keyword(view_id: Option<u64>, id: &str, kw: &str) -> bool {
    match view_id {
        Some(vid) => global_api::with_tree_by_id_in_view(vid, id, |t: &mut Tree| t.set_search_keyword(kw)),
        None => global_api::with_tree_by_id(id, |t: &mut Tree| t.set_search_keyword(kw)),
    }
}

/// 读目标表的 `(是否命中, max_lines, row_height, elide)`。
fn read_table(view_id: Option<u64>, id: &str) -> (bool, usize, f32, String) {
    let mut max_lines = 0usize;
    let mut row_height = 0.0f32;
    let mut elide = String::new();
    let hit = match view_id {
        Some(vid) => global_api::with_widget_by_id_in_view::<Table, _>(vid, id, |t: &mut Table| {
            max_lines = t.max_lines;
            row_height = t.row_height;
            elide = t.elide.clone();
        }),
        None => global_api::with_widget_by_id::<Table, _>(id, |t: &mut Table| {
            max_lines = t.max_lines;
            row_height = t.row_height;
            elide = t.elide.clone();
        }),
    };
    (hit, max_lines, row_height, elide)
}

/// 验收页视图模型：字段名与 `.ui` 里的 `{{}}` 一一对应。
#[view("ui/ac/verify_59_62.ui")]
pub struct VerifyDemo {
    /// `filter-text: {{tree_kw}}` 的绑定源（§59 ① 的属性通道）
    pub tree_kw: String,
    /// 两棵树共用的绑定数据
    pub tree_data: Vec<VerifyTreeNode>,
    /// 左树读数（key 不参与）
    pub tree_off_status: String,
    /// 右树读数（key 参与）
    pub tree_on_status: String,
    /// 汇总读数（含寻址方式：view_id 精确 / 全局首中即返）
    pub tree_status: String,
    /// 三张表共用的绑定数据
    pub cell_data: Vec<VerifyCellRow>,
    /// 目标表的运行期读数
    pub table_status: String,
    /// 首帧读数只补一次（`on_render` 每帧都会来）
    status_booted: bool,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl VerifyDemo {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：铺数据 + 给状态行一句诚实的初始提示（此刻子树还没建，`with_*_by_id` 必然未命中）。
    async fn on_create(&mut self) {
        self.tree_data = seed_tree();
        self.cell_data = seed_cells();
        self.tree_kw.clear();
        self.status_booted = false;
        let initial = "首帧读数待补（组件树刚建好时按 id 还找不到件，首帧渲染后自动补一次）".to_string();
        self.tree_off_status = initial.clone();
        self.tree_on_status = initial.clone();
        self.tree_status = initial;
        self.table_status = "首帧读数待补".to_string();
    }

    /// 首帧渲染后补一次读数：与 `all_components::overview_booted` 同一口径
    /// （一次性开关 + 主动请求一帧重绘，让新状态行落到屏幕上）。
    async fn on_render(&mut self) {
        if self.status_booted {
            return;
        }
        self.status_booted = true;
        self.refresh_tree_status(None);
        self.refresh_table_status(None, "初始读数");
        global_api::get_instance().request_redraw();
    }

    /// 搜索框 `@input`：逐键把文本同时下发到两棵树。
    #[callback]
    async fn on_kw_input(&mut self, event: &Event) {
        let kw = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        self.apply_keyword(&kw, event.view_id);
    }

    /// 搜索框 `@clear`：点 × **只**派发 `@clear`、不发 `@input`（§59 ⑤ 的坑），
    /// 所以这里必须与 `@input` 接到同一动作，否则树会停在过滤态。
    #[callback]
    async fn on_kw_clear(&mut self, event: &Event) {
        self.apply_keyword("", event.view_id);
    }

    /// 快捷关键词：名字判据（两棵树都命中 4 行）。
    #[callback]
    async fn on_kw_zhang(&mut self, event: &Event) {
        self.apply_keyword("张", event.view_id);
    }

    /// 快捷关键词：纯数字（左树 0 行、右树命中 id=91 —— §59 ② 的现场）。
    #[callback]
    async fn on_kw_nine(&mut self, event: &Event) {
        self.apply_keyword("9", event.view_id);
    }

    /// 清空关键词（退回全量）。
    #[callback]
    async fn on_kw_clear_btn(&mut self, event: &Event) {
        self.apply_keyword("", event.view_id);
    }

    /// 只读一次两个 `visible_row_count()`（不改关键词）。
    #[callback]
    async fn on_read_counts(&mut self, event: &Event) {
        self.refresh_tree_status(event.view_id);
    }

    /// `set_max_lines(1)`：只剩首行。
    #[callback]
    async fn on_tbl_lines_1(&mut self, event: &Event) {
        self.apply_max_lines(1, event.view_id);
    }

    /// `set_max_lines(3)`：三段全画（行高会被抬到 50.8px）。
    #[callback]
    async fn on_tbl_lines_3(&mut self, event: &Event) {
        self.apply_max_lines(3, event.view_id);
    }

    /// `set_max_lines(0)`：关掉多行，回到「一格一行」（行高**不**回落，与手改 row-height 同义）。
    #[callback]
    async fn on_tbl_lines_0(&mut self, event: &Event) {
        self.apply_max_lines(0, event.view_id);
    }

    /// `set_attr("max-lines", "2")`：验证运行期属性回填这条通道（binding / 设计器实时编辑同一条）。
    #[callback]
    async fn on_tbl_attr_two(&mut self, event: &Event) {
        let hit = self.set_table_attr(event.view_id, "max-lines", "2");
        self.refresh_table_status(event.view_id, &format!("set_attr(max-lines, 2) → {}", if hit { "命中" } else { "未命中" }));
    }

    /// `set_attr("elide", "start")`：省略号方向换成头部（§62 的 `elide` 运行期臂）。
    #[callback]
    async fn on_tbl_elide_start(&mut self, event: &Event) {
        let hit = self.set_table_attr(event.view_id, "elide", "start");
        self.refresh_table_status(event.view_id, &format!("set_attr(elide, start) → {}", if hit { "命中" } else { "未命中" }));
    }

    /// `set_attr("elide", "end")`：换回默认尾部省略。
    #[callback]
    async fn on_tbl_elide_end(&mut self, event: &Event) {
        let hit = self.set_table_attr(event.view_id, "elide", "end");
        self.refresh_table_status(event.view_id, &format!("set_attr(elide, end) → {}", if hit { "命中" } else { "未命中" }));
    }

    /// 只读一次 `max_lines` / `row_height` / `elide`。
    #[callback]
    async fn on_read_table(&mut self, event: &Event) {
        self.refresh_table_status(event.view_id, "读数");
    }
}

impl VerifyDemo {
    /// 把关键词同时写进模型字段（`filter-text: {{tree_kw}}` 的绑定源）与两棵树（命令式入口）。
    ///
    /// 两条入口在这里收敛成同一状态：绑定那条验证「.ui 里的属性真能落地」，命令式那条保证
    /// 回调里**立刻**能读到 `visible_row_count()`（绑定要等下一帧重放才生效）。
    fn apply_keyword(&mut self, kw: &str, view_id: Option<u64>) {
        self.tree_kw = kw.to_string();
        let off = set_tree_keyword(view_id, TREE_KEY_OFF, kw);
        let on = set_tree_keyword(view_id, TREE_KEY_ON, kw);
        debug_assert!(off && on, "两棵验收树都应存在：off={off} on={on}");
        self.refresh_tree_status(view_id);
    }

    /// 应用一次 `max_lines` 并回显读数。
    fn apply_max_lines(&mut self, n: usize, view_id: Option<u64>) {
        let hit = match view_id {
            Some(vid) => global_api::with_widget_by_id_in_view::<Table, _>(vid, TABLE_RUNTIME, |t: &mut Table| {
                t.set_max_lines(n)
            }),
            None => global_api::with_widget_by_id::<Table, _>(TABLE_RUNTIME, |t: &mut Table| t.set_max_lines(n)),
        };
        let action = format!("set_max_lines({n}) → {}", if hit { "命中" } else { "未命中" });
        self.refresh_table_status(view_id, &action);
    }

    /// 经 `Widget::set_attr` 改一个属性（运行期属性回填通道），返回是否命中目标表。
    fn set_table_attr(&mut self, view_id: Option<u64>, attr: &str, value: &str) -> bool {
        match view_id {
            Some(vid) => global_api::with_widget_by_id_in_view::<Table, _>(vid, TABLE_RUNTIME, |t: &mut Table| {
                t.set_attr(attr, value)
            }),
            None => global_api::with_widget_by_id::<Table, _>(TABLE_RUNTIME, |t: &mut Table| t.set_attr(attr, value)),
        }
    }

    /// 刷新两棵树的状态行：可见行数取 `visible_row_count()`，判据开关取 `search_match_key` 字段。
    fn refresh_tree_status(&mut self, view_id: Option<u64>) {
        let (off_hit, off_rows, off_kw, off_match) = read_tree(view_id, TREE_KEY_OFF);
        let (on_hit, on_rows, _on_kw, on_match) = read_tree(view_id, TREE_KEY_ON);
        let via = if view_id.is_some() {
            "with_tree_by_id_in_view（view_id 精确）"
        } else {
            "with_tree_by_id（全局首中即返）"
        };
        self.tree_off_status = if off_hit {
            format!("search-match-key={off_match} · 关键词{} ⇒ 可见 {off_rows} 行", kw_label(&off_kw))
        } else {
            format!("未命中 Tree id={TREE_KEY_OFF}")
        };
        self.tree_on_status = if on_hit {
            format!("search-match-key={on_match} · 关键词{} ⇒ 可见 {on_rows} 行", kw_label(&off_kw))
        } else {
            format!("未命中 Tree id={TREE_KEY_ON}")
        };
        self.tree_status = if off_hit && on_hit {
            format!(
                "可见行读数（寻址：{via}）：A(key 不参与) {off_rows} 行 / B(key 参与) {on_rows} 行；关键词{} 由 filter-text 绑定下发，两棵树的 searchable 均已因关键词非空自动打开",
                kw_label(&off_kw)
            )
        } else {
            format!("读数失败：未命中验收树（{via}）")
        };
    }

    /// 刷新目标表的读数行（`action` 是这次动作的自述，直接拼在读数前面）。
    fn refresh_table_status(&mut self, view_id: Option<u64>, action: &str) {
        let (hit, max_lines, row_height, elide) = read_table(view_id, TABLE_RUNTIME);
        self.table_status = if hit {
            let lower = if max_lines > 0 {
                format!("，max-lines 要求的下界 {:.1}px", max_lines as f32 * 13.0 * 1.2 + 4.0)
            } else {
                "；max_lines=0 时不再要求，行高按既有值保留（只向上抬、不回落）".to_string()
            };
            format!(
                "{action} ⇒ max_lines={max_lines}、row_height={row_height:.1}px、elide={}{lower}",
                if elide.is_empty() { "（默认）".to_string() } else { elide }
            )
        } else {
            format!("{action} ⇒ 未命中 Table id={TABLE_RUNTIME}")
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_page_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/verify_59_62").expect("view 'ac/verify_59_62' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "verify_59_62 empty content");
        // 根为 VLayout（原地进入/返回），不是独立窗口。
        assert!(!global_api::check_ui_is_window_root("ui/ac/verify_59_62"), "根应为 VLayout");

        // §59：绑定关键词 + 判据开关（两档对照）+ 读数回调 + 首页回调。
        assert!(ui.contains("filter-text: {{tree_kw}}"), "缺少 filter-text 绑定");
        assert!(ui.contains("search-match-key: false"), "缺少 search-match-key 开关");
        assert!(ui.contains("id: \"v59_tree_off\"") && ui.contains("id: \"v59_tree_on\""), "缺少两棵对照树");
        for cb in ["on_kw_input", "on_kw_clear", "on_read_counts", "goto_examples_home"] {
            assert!(ui.contains(cb), "缺少回调 {cb}");
        }

        // §62：三档 max-lines（未声明 / 3 / 2）+ 运行期改 max-lines 与 elide。
        assert!(ui.contains("max-lines: 3") && ui.contains("max-lines: 2"), "缺少 max-lines 声明");
        for cb in ["on_tbl_lines_0", "on_tbl_lines_3", "on_tbl_attr_two", "on_tbl_elide_start", "on_read_table"] {
            assert!(ui.contains(cb), "缺少回调 {cb}");
        }
        // 固定 id 存在，回调才打得中。
        assert!(ui.contains(&format!("id: \"{TABLE_RUNTIME}\"")), "缺少运行期目标表 id");
    }

    /// 种子数据要真的能把两条判据分开：名字里有「张」、key 里有「9」，互不交叉。
    #[test]
    fn seed_tree_discriminates_name_and_key_hits() {
        fn walk(nodes: &[VerifyTreeNode], needle: &str, name_hit: bool) -> usize {
            nodes
                .iter()
                .map(|n| {
                    let hit = if name_hit {
                        n.name.contains(needle)
                    } else {
                        n.id.to_string().contains(needle)
                    };
                    hit as usize + walk(&n.children, needle, name_hit)
                })
                .sum()
        }
        let t = seed_tree();
        assert_eq!(walk(&t, "9", true), 0, "名字里不该有 9（否则判据分不开）");
        assert_eq!(walk(&t, "9", false), 1, "key 里应恰有一个 9（id=91）");
        assert_eq!(walk(&t, "张", true), 2, "名字应命中两个节点");
        assert_eq!(walk(&t, "张", false), 0, "key 是数字，不该命中「张」");
    }

    /// 三行备注都至少两段（含硬换行），否则 §62 的多行演示就退化成单行了。
    #[test]
    fn seed_cells_are_multiline() {
        let rows = seed_cells();
        assert_eq!(rows.len(), 3);
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.note.matches('\n').count(), 2, "第 {i} 行备注应为三段（两个硬换行）");
            assert!(!r.detail.contains('\n'), "第 {i} 行明细应保持单行（用于验证浮层全显）");
        }
    }

    /// 模型类型必须真被 `FieldAccessor` 注册进绑定转换表——`data: {{tree_data}}` /
    /// `data: {{cell_data}}` 回填走的正是这两条（`try_any_to_tree_item` /
    /// `try_any_to_table_items`），没注册就会“页面上清一色空行”。
    #[test]
    fn model_types_reach_binding_registries() {
        use huiyu_gui::core::component::widget::table::try_any_to_table_items;
        use huiyu_gui::core::component::widget::tree::try_any_to_tree_item;

        // Tree：单节点转换后 children 可递归。
        let mut roots = seed_tree();
        let item = try_any_to_tree_item(Box::new(roots.remove(0))).expect("VerifyTreeNode 应已注册为树节点类型");
        assert_eq!(item.key(), "1", "#[key] id 应作为节点 key");
        assert_eq!(item.display_value(), "用户中心", "name 应作为显示文本");
        let kids = item.children();
        assert_eq!(kids.len(), 3, "children: Vec<Self> 应被递归提取");
        assert_eq!(kids[0].key(), "11");
        assert_eq!(kids[0].get_value("name").as_deref(), Some("张三"));

        // Table：行数据数组装箱后能按列名取值（含硬换行原样到达）。
        let rows: Vec<Box<dyn std::any::Any + Send + Sync>> = seed_cells()
            .into_iter()
            .map(|r| Box::new(r) as Box<dyn std::any::Any + Send + Sync>)
            .collect();
        let items = try_any_to_table_items(Box::new(rows)).expect("三行种子数据应全部到达表格");
        assert_eq!(items[0].get_value("name").as_deref(), Some("张三"));
        assert!(items[0].get_value("note").unwrap_or_default().contains('\n'), "多行文本应原样到达单元格");
    }

    /// 关键词显示口径：空串写成「（空）」，非空带引号。
    #[test]
    fn kw_label_is_honest() {
        assert_eq!(kw_label(""), "（空）");
        assert_eq!(kw_label("张"), "「张」");
    }

    /// 端到端：页面 DSL 喂真实管线（parse_layout → locate → create_widget），
    /// 逐个钉住 §59 与 §62 的新属性真的落到了字段上，而不是只写在 `.ui` 里没人读。
    ///
    /// `filter-text: {{tree_kw}}` 与 `data: {{tree_data}}` 是插值，建控件时刻还是空值
    /// （运行期由绑定回填）——所以这里补一步 `set_attr("filter-text", …)`，与
    /// `apply_attr_bindings` 走的是同一条通道。
    #[test]
    fn page_dsl_reaches_tree_and_table_fields() {
        use huiyu_gui::core::component::widget::widget_trait::create_widget;
        use huiyu_gui::huiyu_gui_ui::tree::locate::{locate, LayoutResult};
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, Component};

        let v = global_api::create_view("ui/ac/verify_59_62").expect("view not registered");
        let dsl = format!("Window {{ width: 1200 height: 900 {} }}", v.get_ui_content());
        let comps = parse_layout(&dsl);
        let layouts = locate(&comps);

        fn collect<'a>(
            nodes: &'a [Component],
            lays: &'a [LayoutResult],
            tag: &str,
            out: &mut Vec<(&'a Component, &'a LayoutResult)>,
        ) {
            for (n, l) in nodes.iter().zip(lays.iter()) {
                if n.tag == tag {
                    out.push((n, l));
                }
                collect(&n.children, &l.children, tag, out);
            }
        }

        let mut trees = Vec::new();
        collect(&comps, &layouts, "Tree", &mut trees);
        assert_eq!(trees.len(), 2, "页面应有两棵对照树");

        // 建件后直接取字段快照（`filter-text` / `data` 是插值，此刻还没回填）。
        let snap_tree = |node: &Component, l: &LayoutResult| -> (String, bool, bool, bool) {
            let ptr = create_widget(node, l, 1.0).expect("Tree 应被工厂创建");
            let mut guard = ptr.lock().unwrap();
            let t = guard.as_mut().as_any_mut().downcast_mut::<Tree>().expect("应可 downcast 回 Tree");
            (t.id.clone(), t.search_match_key, t.searchable, t.default_expand_all)
        };

        let mut off = None;
        let mut on = None;
        for (node, l) in &trees {
            let snap = snap_tree(node, l);
            if snap.0 == TREE_KEY_OFF {
                off = Some(snap);
            } else if snap.0 == TREE_KEY_ON {
                on = Some(snap);
            }
        }
        let off = off.expect("缺少左树");
        let on = on.expect("缺少右树");

        // §59 ②：静态开关按声明落到字段；filter-text 是插值 ⇒ 建件时还没有关键词、searchable 仍 false。
        assert!(!off.1, "左树应声明 search-match-key: false");
        assert!(on.1, "右树应保持默认（key 参与匹配）");
        assert!(!off.2 && !on.2, "空关键词不应提前打开 searchable");
        assert!(off.3 && on.3, "两棵树都应 default-expand-all");

        // §62：三张表的 max-lines 三档 + 行高只向上抬。
        let mut tables = Vec::new();
        collect(&comps, &layouts, "Table", &mut tables);
        assert_eq!(tables.len(), 3, "页面应有三张对照表");

        let snap_table = |node: &Component, l: &LayoutResult| -> (String, usize, f32, String) {
            let ptr = create_widget(node, l, 1.0).expect("Table 应被工厂创建");
            let mut guard = ptr.lock().unwrap();
            let t = guard.as_mut().as_any_mut().downcast_mut::<Table>().expect("应可 downcast 回 Table");
            (t.id.clone(), t.max_lines, t.row_height, t.elide.clone())
        };
        let mut by_id = std::collections::HashMap::new();
        for (node, l) in &tables {
            let (id, max_lines, row_height, elide) = snap_table(node, l);
            by_id.insert(id, (max_lines, row_height, elide));
        }
        let plain = by_id.get("v62_table_plain").expect("缺少未声明档对照表");
        let full = by_id.get("v62_table_full").expect("缺少 max-lines: 3 对照表");
        let runtime = by_id.get(TABLE_RUNTIME).expect("缺少运行期目标表");
        assert_eq!(plain.0, 0, "未声明 max-lines 应为 0（单行档）");
        assert_eq!(full.0, 3, "max-lines: 3 应落到字段");
        assert_eq!(runtime.0, 2, "max-lines: 2 应落到字段");
        assert!(full.1 >= 3.0 * 13.0 * 1.2 + 4.0 - 0.01, "max-lines: 3 应把行高抬到 {}, got {}", 3.0 * 13.0 * 1.2 + 4.0, full.1);
    }

    /// 端到端（续）：建好的 Tree 在绑定回填关键词后，`visible_row_count()` 与
    /// `search_match_key` 两档真的分得开；Table 的 `set_max_lines` / `set_attr` 也真的生效。
    #[test]
    fn bound_keyword_and_runtime_setters_work_on_live_widgets() {
        use huiyu_gui::core::component::widget::widget_trait::create_widget;
        use huiyu_gui::huiyu_gui_ui::tree::locate::{locate, LayoutResult};
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

        let v = global_api::create_view("ui/ac/verify_59_62").expect("view not registered");
        let dsl = format!("Window {{ width: 1200 height: 900 {} }}", v.get_ui_content());
        let comps = parse_layout(&dsl);
        let layouts = locate(&comps);

        fn collect<'a>(
            nodes: &'a [Component],
            lays: &'a [LayoutResult],
            tag: &str,
            out: &mut Vec<(&'a Component, &'a LayoutResult)>,
        ) {
            for (n, l) in nodes.iter().zip(lays.iter()) {
                if n.tag == tag {
                    out.push((n, l));
                }
                collect(&n.children, &l.children, tag, out);
            }
        }

        let mut trees = Vec::new();
        collect(&comps, &layouts, "Tree", &mut trees);

        // (tree, 建件时字段快照) —— 两棵树的读数在同一个闭包里取，避免各拷一份。
        let mut off_ptr = None;
        let mut on_ptr = None;
        for (node, l) in &trees {
            let id = match node.attributes.get("id") {
                Some(AttrValue::String(s)) => s.clone(),
                _ => String::new(),
            };
            let ptr = create_widget(node, l, 1.0).expect("Tree 应被工厂创建");
            if id == TREE_KEY_OFF {
                off_ptr = Some(ptr);
            } else if id == TREE_KEY_ON {
                on_ptr = Some(ptr);
            }
        }
        let off_ptr = off_ptr.expect("缺少左树");
        let on_ptr = on_ptr.expect("缺少右树");

        // 数据首次到达（真机上这一步由 `data: {{tree_data}}` 绑定回填触发）。
        {
            let mut g = off_ptr.lock().unwrap();
            let t = g.as_any_mut().downcast_mut::<Tree>().unwrap();
            t.set_data(seed_tree());
            assert_eq!(t.visible_row_count(), 7, "default-expand-all ⇒ 2 根 + 5 叶");
        }
        {
            let mut g = on_ptr.lock().unwrap();
            let t = g.as_any_mut().downcast_mut::<Tree>().unwrap();
            t.set_data(seed_tree());
            assert_eq!(t.visible_row_count(), 7);
        }

        // §59 ①：关键词走 set_attr("filter-text")——与绑定回填同一条通道；
        // 关键词非空 ⇒ searchable 自动打开（不写 searchable 也不出现「打字不动」）。
        let apply = |ptr: &std::sync::Arc<std::sync::Mutex<Box<dyn Widget>>>, kw: &str| {
            let mut g = ptr.lock().unwrap();
            g.set_attr("filter-text", kw);
            let t = g.as_any_mut().downcast_mut::<Tree>().unwrap();
            (t.visible_row_count(), t.searchable)
        };

        // §59 ②：纯数字「9」——左树（key 不参与）0 行，右树命中 id=91，加祖先共 2 行。
        let (off_rows, off_searchable) = apply(&off_ptr, "9");
        let (on_rows, on_searchable) = apply(&on_ptr, "9");
        assert!(off_searchable && on_searchable, "关键词非空应自动打开 searchable");
        assert_eq!(off_rows, 0, "search-match-key: false 时 key 不该参与匹配");
        assert_eq!(on_rows, 2, "key 参与匹配时应命中 id=91 及其祖先");

        // 名字判据：「张」两棵树都该命中 4 行（各自祖先 + 两个张姓叶）。
        assert_eq!(apply(&off_ptr, "张").0, 4);
        assert_eq!(apply(&on_ptr, "张").0, 4);

        // 清空关键词必须回到全量（不是白屏）。
        assert_eq!(apply(&off_ptr, "").0, 7);
        assert_eq!(apply(&on_ptr, "").0, 7);

        // §62：运行期 set_max_lines / set_attr 落到同一张表上。
        let mut tables = Vec::new();
        collect(&comps, &layouts, "Table", &mut tables);
        let target = tables
            .iter()
            .find(|(n, _)| matches!(n.attributes.get("id"), Some(AttrValue::String(s)) if s == TABLE_RUNTIME))
            .expect("缺少运行期目标表");
        let ptr = create_widget(target.0, target.1, 1.0).expect("Table 应被工厂创建");
        let mut g = ptr.lock().unwrap();
        let t = g.as_any_mut().downcast_mut::<Table>().unwrap();
        assert_eq!(t.max_lines, 2, "DSL 初始 max-lines: 2");
        t.set_max_lines(3);
        assert_eq!(t.max_lines, 3);
        assert!(t.row_height >= 3.0 * 13.0 * 1.2 + 4.0 - 0.01, "set_max_lines(3) 应把行高抬起来，got {}", t.row_height);
        t.set_max_lines(0);
        assert_eq!(t.max_lines, 0);
        t.set_attr("max-lines", "2");
        assert_eq!(t.max_lines, 2, "set_attr 与 set_max_lines 应落到同一字段");
        t.set_attr("elide", "start");
        assert_eq!(t.elide, "start");
    }
}
