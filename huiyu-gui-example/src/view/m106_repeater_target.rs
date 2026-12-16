//! M106·X3 判据 3 的有效靶页视图（Roadmap M106 · X3）
//!
//! ## 为什么还要再造一页
//!
//! M106·C/D 落地时仅有的两处演示页（`ui/ac/repeater`、`ui/ac/m106_stack_layout_pages`
//! 的内页）当年都**把行装在 `ScrollView` 里** ⇒ 恒被分流闸门判据⑧ 拒（注入件不进主注册表）
//! ⇒ 两档跑下来都走全量回落。于是「同 exe 强开/强关逐帧像素全等」只证明了
//! **回落等价**（strict 与非 strict 都走同一条全量路），**没有**证明
//! **增量 == 全量**——而这正是 Roadmap 判据 3 要的那条证据。
//! （M106·X1 起**单层** `ScrollView` 已由判据⑧ 放行：`ui/ac/repeater` 那类页面现在真走增量，
//! 宿主轮次的等价性由 `widget_factory.rs` 的常驻测钉住。本页的定位不变——行容器是**裸
//! `VLayout`**（不是宿主），仍是「无宿主形态」逐帧像素 A/B 的取证载体，见下。）
//!
//! 本页就是把 `admitted=true` 且带 `perf|repeater.incremental` 行的那一档采出来的载体：
//! 行容器是**裸 `VLayout`**（不是宿主），委托模板只让 `text` / `color` 吃行绑定，
//! `padding` / `space` / `weight` 全写死常量，模板内不写 `:hover`，单 Repeater 无嵌套。
//! 逐条对齐见 `.ui` 头部注释；本文件用 `mod tests` 把这几条形态约束**钉成常驻测**，
//! 避免日后有人顺手往模板里加一行 `padding: {{pad}}` 就把重建开销掺进本页的 A/B 读数。
//!
//! ## 四个动作各自钉哪条腿
//!
//! | 按钮 | 模型侧变化 | 期望命中的增量腿 |
//! |------|-----------|------------------|
//! | 追加一项 | `rows.push`（只在尾） | created=1、survivor 全复用（leg 3） |
//! | 移除末项 | `rows.pop`（只在尾） | removed=1（leg 1） |
//! | 改全部文本 | 行数与 `id` 不变，只改 `mark`/`tint` | created=0、removed=0、survivor 逐件复烘（leg 2，`apply_baked_attrs_if_changed`） |
//! | 重置为 3 项 | 回到初值（项数与字段同值） | `already_built` 快路径整次跳过 |
//!
//! 「改全部文本」是四条里最有信息量的一条：结构一字不动、只有烘值变 ⇒ 像素必须跟着变，
//! 而增量行必须报 `created=0 removed=0`。这一条一旦像素不变，就是 survivor 复烘腿断了。
//!
//! 进入方式：`--hy-start-view=ui/ac/m106_repeater_target`（`Window` 根，首帧直落，不进启动中心）。
//! 工装：`target/e106_ab.ps1 -StartView ui/ac/m106_repeater_target -Arm default|strict`
//! + `target/e106_diff.ps1`（同 exe、两进程，每进程只读一次环境变量）。

use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// 靶页数据项：`id` 是稳定标识（`#[key]`），`name` / `mark` / `tint` 三条分别喂给
/// 委托模板的 `{{name}}`（值轴）与 `{{mark}}` + `{{tint}}`（`text` 值轴 + `color` 非几何属性轴）。
///
/// **不要**在这里加样式面字段的对应属性（如 `padding: {{pad}}`、`opacity: {{alpha}}`）——M106·X2b 之后
/// 这类行绑定不再被闸门拒（原判据⑤b 已撤销），但变化发生的那一行会被 `reconcile_style_churn`
/// 整行原地重造 ⇒ 本页作为「survivor 复烘腿」靶子就掺进了重建开销，A/B 读数不再只反映那条腿的差值。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct TargetRow {
    #[key]
    pub id: u64,
    pub name: String,
    pub mark: String,
    pub tint: String,
}

impl TargetRow {
    fn new(id: u64) -> TargetRow {
        TargetRow {
            id,
            name: format!("第 {id} 行 · 模型字段 name"),
            mark: format!("mark={id}"),
            tint: "#303133".to_string(),
        }
    }
}

/// 初始三行的 `id` 表：`reset_rows` 回到这里，用于演示「项数与模板引用字段同值 ⇒ 整次跳过重建」。
const SEED_IDS: [u64; 3] = [1, 2, 3];

/// M106·X3 靶页视图模型。
#[view("ui/ac/m106_repeater_target.ui")]
pub struct M106RepeaterTarget {
    /// Repeater `model: {{rows}}` 的数据源。只在尾部增删（判据③ 要求 index 对齐）。
    pub rows: Vec<TargetRow>,
    /// 页顶说明读数（`{{hint}}`）：`on_init` 播种一次，之后由回调改写。
    pub hint: String,
    /// 底部反查回显（`{{status}}`）：每次动作写一条人可读的判据说明。
    pub status: String,
    /// 当前行数（`` `行数 {{row_count}}` `` 绑定）：与 `rows.len()` 同步，肉眼分档用。
    pub row_count: usize,
    /// 「改全部文本」的档号计数器。`#[state]`：纯交互态、无 DSL 文本可对偶
    /// （决策 D5：该字段不进绑定臂，避开 `i32` 的 `parse`/`to_string` 无意义往返）。
    #[state]
    pub epoch: i32,
}

/// `on_init`（advice §5.2 的同步钩子）：在视图挂窗前把首屏数据与读数播种好，
/// 这样一进页就能拿到 3 行的稳定基线帧——A/B 差分需要两臂的**首帧**也逐像素可比。
impl M106RepeaterTarget {
    fn on_init(&mut self) {
        self.rows = SEED_IDS.iter().copied().map(TargetRow::new).collect();
        self.row_count = self.rows.len();
        self.hint = "行容器是裸 VLayout（非宿主）⇒ 不被闸门⑧ 拒；模板只让 text/color 吃行绑定 ⇒ 样式面零 churn。\
                      预期日志出现 perf|repeater.incremental；若只有 perf|repeater.full，说明本页被拒，需回查形态。"
            .to_string();
        self.status = "（尚未操作）".to_string();
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M106RepeaterTarget {
    async fn on_create(&mut self) {
        debug!("[M106·X3] target view created, rows={}", self.row_count);
    }

    /// 追加一项：只在尾部 push ⇒ 闸门判据③ 的 `index_aligned` 成立，
    /// 增量入口走 created 腿（leg 3），前 N 行原节点复用。
    #[callback]
    async fn append_row(&mut self) {
        let next_id = self.rows.len() as u64 + 1;
        self.rows.push(TargetRow::new(next_id));
        self.row_count = self.rows.len();
        self.status = format!("已追加：现共 {} 行（尾增 ⇒ 期望 created=1、survivor 全复用）", self.row_count);
        debug!("[M106·X3] append_row -> {} rows", self.row_count);
    }

    /// 移除末项：只在尾部截断 ⇒ removed 腿（leg 1），其余行 id 与交互态保留。
    #[callback]
    async fn remove_last(&mut self) {
        if self.rows.pop().is_some() {
            self.row_count = self.rows.len();
            self.status = format!("已移除末项：现共 {} 行（尾删 ⇒ 期望 removed=1、survivor 不动）", self.row_count);
        } else {
            self.status = "数据已为空（空 model 不是本页的取证档）".to_string();
        }
        debug!("[M106·X3] remove_last -> {} rows", self.row_count);
    }

    /// 重置为初值 3 行：项数与模板引用字段全部同值 ⇒ `already_built` 快路径整次跳过，
    /// 两档都应**没有任何** repeater.* 建件行。
    #[callback]
    async fn reset_rows(&mut self) {
        self.rows = SEED_IDS.iter().copied().map(TargetRow::new).collect();
        self.row_count = self.rows.len();
        self.status = format!("已重置为 {} 行（同值 ⇒ 期望整次跳过重建）", self.row_count);
        debug!("[M106·X3] reset_rows -> {} rows", self.row_count);
    }

    /// 改全部文本：**只改字段值，不改行数、不改 id**——本页最关键的一条判据。
    /// 结构零变化 ⇒ 增量入口应报 `created=0 removed=0`，全部行走 survivor 复烘腿（leg 2），
    /// 而像素必须随之改变（`mark` 文本 + `tint` 颜色两处）。
    #[callback]
    async fn shuffle_text(&mut self) {
        self.epoch += 1;
        let epoch = self.epoch;
        for (i, row) in self.rows.iter_mut().enumerate() {
            row.mark = format!("改档 {epoch} · 行 {i}");
            row.tint = if i % 2 == 0 { "#E6A23C".to_string() } else { "#409EFF".to_string() };
        }
        self.status = format!("已改全部行文本（第 {epoch} 档）：结构不变 ⇒ 期望 created=0 removed=0、像素必变");
        debug!("[M106·X3] shuffle_text epoch={epoch} rows={}", self.row_count);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

    /// 内层宿主名单：逐条对齐 `WidgetFactory::inner_host_tag` 的 11 个 tag。判据⑧ 自 M106·X1
    /// 起对**单层 ScrollView** 放行（走 C 的 2c 宿主轮次落地），其余宿主与多层链照旧拦；
    /// 本页仍要求祖先链零宿主——它钉的是「无宿主形态」的 survivor 复烘腿。
    /// 该函数是 `pub(crate)`，本测试只能在自己这侧复述名单——一旦 core 侧名单增删，
    /// `widget_factory.rs` 的闸门常驻测会先动，这里跟着补即可（漏补的后果是本页形态
    /// 悄悄落进宿主的名单、取证读数偏离本页定位）。
    const INNER_HOST_TAGS: [&str; 11] = [
        "ScrollView",
        "Badge",
        "Dialog",
        "Drawer",
        "FloatLayout",
        "Splitter",
        "MenuBar",
        "ToolBar",
        "SpeedDial",
        "Dropdown",
        "Tab",
    ];

    /// 布局族里由**样式面**承担的那一批（M106·X2b 起不再被闸门拒，而是按行重造）：
    /// = `WidgetFactory::is_layout_attr` 的 23 个键**去掉**四条纯几何轴（`width`/`height`/`x`/`y`，
    /// 它们经 `apply_widget_rect` 无条件落件）与一条可见性轴（`hidden`，归 `reconcile_visibility`）。
    /// 逐字对齐 `widget_factory.rs` 的 `is_style_axis_attr`；该函数是 `pub(crate)`，故在此复述。
    /// ⚠ 早先本表误登 `offset_x` / `offset_y` / `layout_align` 三条——它们**不在** `is_layout_attr` 内
    /// （走各自控件的属性通道，行绑定本来就推得动，既不该拒也不进样式指纹），X2b 结清时一并剔除。
    const STYLE_AXIS_ATTRS: [&str; 18] = [
        "weight",
        "min_width",
        "min_height",
        "max_width",
        "max_height",
        "padding",
        "padding_left",
        "padding_right",
        "padding_top",
        "padding_bottom",
        "margin",
        "margin_left",
        "margin_right",
        "margin_top",
        "margin_bottom",
        "space",
        "gap",
        "opacity",
    ];

    /// 该属性值是否仍是**绑定形态**——逐字对齐 `WidgetFactory::attr_value_is_binding`：
    /// `Interpolation`/`Expression` 恒为绑定；`Template`/`String` 只在残留 `{{` 时算；
    /// `Border`/`Values` 自身不是绑定但内层可以藏着绑定。
    fn is_binding(value: &AttrValue) -> bool {
        match value {
            AttrValue::Interpolation(_) | AttrValue::Expression(_) => true,
            AttrValue::Template(s) | AttrValue::String(s) => s.contains("{{"),
            AttrValue::Border(a, b, c) => is_binding(a) || is_binding(b) || is_binding(c),
            AttrValue::Values(vs) => vs.iter().any(is_binding),
            _ => false,
        }
    }

    /// 属性名归一：闸门侧统一按 `to_lowercase().replace('-', "_")` 比对（`padding-left` ≡ `padding_left`）。
    fn norm_attr(name: &str) -> String {
        name.to_lowercase().replace('-', "_")
    }

    /// 深度优先收集所有 `Repeater` 节点，回报「祖先 tag 链 + 委托模板子树」。
    /// 委托模板即 Repeater 的直接子节点（注入时逐个克隆）。
    fn collect_repeaters(nodes: &[Component], ancestors: &mut Vec<String>, out: &mut Vec<(Vec<String>, Vec<Component>)>) {
        for node in nodes {
            if node.tag == "Repeater" {
                out.push((ancestors.clone(), node.children.clone()));
            }
            ancestors.push(node.tag.clone());
            collect_repeaters(&node.children, ancestors, out);
            ancestors.pop();
        }
    }

    /// 前序摊平子树（含根）。
    fn flatten(nodes: &[Component], out: &mut Vec<Component>) {
        for node in nodes {
            out.push(node.clone());
            flatten(&node.children, out);
        }
    }

    /// 注册与根形态门禁：`--hy-start-view` 硬要求根为 `Window`，四个回调与三个行字段绑定都得在。
    #[test]
    fn m106_target_page_is_registered_with_window_root() {
        let v = global_api::create_view("ui/ac/m106_repeater_target")
            .expect("view 'ui/ac/m106_repeater_target' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "靶页内容不能为空");
        assert!(
            global_api::check_ui_is_window_root("ui/ac/m106_repeater_target"),
            "根必须是 Window（--hy-start-view 直落的硬要求）"
        );
        assert!(ui.contains("Repeater {"), "missing Repeater tag");
        assert!(ui.contains("model: {{rows}}"), "missing model binding");
        for bind in ["{{name}}", "{{mark}}", "{{tint}}", "{{hint}}", "{{status}}", "{{row_count}}"] {
            assert!(ui.contains(bind), "missing row/page binding {bind}");
        }
        for cb in ["append_row", "remove_last", "reset_rows", "shuffle_text"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
    }

    /// 本页的核心常驻测：把「闸门应放行 + 收益面纯净」的**形态约束**钉成断言。
    /// ①②⑧ 那几条任一被破坏，页面就会静默退回全量档——而像素仍然画得对，肉眼看不出，
    /// 只有 `perf|repeater.incremental` 行会凭空消失；样式面那几条自 M106·X2b 撤销⑤b/⑤c 后不再决定
    /// 放行（被破坏时页面照走增量，只是把变化的那一行整行重造）⇒ 它守的是收益读数不被稀释。
    /// 两类都得靠测而不是靠眼睛守。
    #[test]
    fn m106_target_page_shape_clears_the_incremental_gate() {
        let view = global_api::create_view("ui/ac/m106_repeater_target").expect("view not registered");
        let ui = view.get_ui_content();
        let tree = parse_layout(&ui);

        // ① 全页恰有一个 Repeater：多于一个时闸门按「顶层 Repeater 变化数」判，本轮只放行一个。
        let mut repeaters = Vec::new();
        collect_repeaters(&tree, &mut Vec::new(), &mut repeaters);
        assert_eq!(repeaters.len(), 1, "① 靶页必须恰有一个 Repeater，实得 {}", repeaters.len());
        let (ancestors, template) = repeaters.remove(0);

        // ⑧ 祖先链上不得有任何内层宿主：单层 ScrollView 会改走 2c 宿主轮次、其余宿主恒被闸门拒，
        // 两类都会让本页偏离「无宿主形态」的取证定位（宿主轮次的等价性另有 core 常驻测钉住）。
        for host in INNER_HOST_TAGS {
            assert!(
                !ancestors.iter().any(|tag| tag == host),
                "⑧ Repeater 的祖先链含宿主 {host}（链 = {:?}）⇒ 偏离本页无宿主定位，靶页失效",
                ancestors
            );
        }

        // ② 委托模板内不得再嵌 Repeater：嵌套时增量要同时维护内外两层账，本轮明确不放行。
        let mut nested = Vec::new();
        collect_repeaters(&template, &mut Vec::new(), &mut nested);
        assert!(nested.is_empty(), "② 委托模板内嵌了 Repeater ⇒ 恒被闸门拒");

        // 样式面守门（原⑤b/⑤c，M106·X2b 起已撤销 ⇒ 这几条不再决定放行，只守收益面）：
        //   模板子树（注入件的全部祖先与后代）里的样式轴属性 / 四张伪类表若带行绑定，
        //   闸门照样放行，但 `reconcile_style_churn` 会把发生变化的那一行整行原地重造——
        //   本页要钉的是 survivor 复烘腿的净差值，掺进重建开销就读不出来了。
        //   （`hidden` 不在本表：它走可见性重切腿 `reconcile_visibility`，那是 X2a 的靶子。）
        let mut nodes = Vec::new();
        flatten(&template, &mut nodes);
        assert!(nodes.len() >= 4, "模板子树过小（{} 件），疑委托结构被改坏", nodes.len());
        for node in &nodes {
            for (key, value) in &node.attributes {
                let k = norm_attr(key);
                if STYLE_AXIS_ATTRS.contains(&k.as_str()) {
                    assert!(
                        !is_binding(value),
                        "模板节点 {tag} 的样式轴属性 {key} 带了行绑定 ⇒ 该行每轮整行重造，survivor 腿被掺入重建开销",
                        tag = node.tag
                    );
                }
            }
            for (pseudo, map) in [
                (":hover", &node.hover_attributes),
                (":clicked", &node.clicked_attributes),
                (":pressed", &node.pressed_attributes),
                (":active", &node.active_attributes),
            ] {
                for (key, value) in map {
                    assert!(
                        !is_binding(value),
                        "模板节点 {tag} 的伪类块 {pseudo} 属性 {key} 带了行绑定 ⇒ 伪类表全计入样式指纹，该行整行重造",
                        tag = node.tag
                    );
                }
            }
        }

        // 反证护栏：本页确实留了「值轴 + 非几何属性轴」两条绑定，否则 survivor 复烘腿没靶子。
        let bound_axes = nodes
            .iter()
            .flat_map(|n| n.attributes.iter())
            .filter(|(k, v)| is_binding(v) && matches!(norm_attr(k).as_str(), "text" | "color"))
            .count();
        assert!(
            bound_axes >= 4,
            "模板里 text/color 的行绑定少于 4 处（实得 {bound_axes}）⇒ survivor 复烘腿失去靶子"
        );
    }

    /// 模型侧基线：`on_init` 播种 3 行且 `row_count` 同步——两臂首帧可比的前提。
    #[test]
    fn on_init_seeds_three_rows_and_keeps_count_in_sync() {
        let v = super::M106RepeaterTarget::new();
        assert_eq!(v.rows.len(), 3, "首屏须播种 3 行");
        assert_eq!(v.row_count, v.rows.len(), "row_count 必须与 rows.len() 同步");
        assert!(v.hint.contains("perf|repeater.incremental"), "hint 须写明期望读数，实得: {:?}", v.hint);
        // 初值 tint 全同色：`shuffle_text` 之后再分奇偶上色，两档像素差只由该回调引入。
        assert!(v.rows.iter().all(|r| r.tint == "#303133"), "初值 tint 须一致");
    }
}
