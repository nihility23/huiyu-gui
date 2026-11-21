//! 动态装载器 Loader（M27·L1-L5）
//!
//! 一个**运行期**按需实例化子树的中转容器：
//!
//! ```text
//! Loader {
//!     source: "ui/part/header.ui"     // 片段路径（也可写成 {{pagePath}}，随模型换源）
//!     active: {{show_header}}         // 装载开关（缺省 true）
//!     as: "header"                    // 命名句柄（仅供反查/文档，不是作用域、不是对象池）
//!     on-loaded: "on_header_loaded"   // 装载完成回调（沿用 #[callback]，不新造事件类型）
//!     on-unloaded: "on_header_unloaded"
//! }
//! ```
//!
//! ## 与 `Include` 的分工（两者都保留，不是重复建设）
//!
//! [`huiyu_gui_ui::tree::include`] 是**解析期**的纯文本内联：装载发生在建视图之前，
//! 结果烘进 `.ui` 的解析树，运行期不可再撤、换源、按需。本组件是**运行期**装载：
//! 由 `active` 决定挂不挂、由 `source` 决定挂什么，翻转即增删整棵子树并重排。
//! 一句话：`Include` 解决「同一份片段写在很多页里」，`Loader` 解决「这页现在要不要这块界面」。
//!
//! ## 挂载形态 = 容器式
//!
//! 装载 = 把解析好的片段节点整体写进 Loader **自身**的 `children`；卸载 = `children.clear()`。
//! 于是子树的建件、绑定登记、事件派发全部沿用 [`crate::ui::widget_factory`] 主递归的既有通路
//! （装载后 Loader 就是一个「有子节点的普通件」），不需要任何专用旁路——旁路正是「改一处漏一处」的形态。
//!
//! ## 布局口径（L4 占位）
//!
//! Loader **不在** `locate::is_floating_component` 里 ⇒ 参与父容器的流式排布；
//! 也**不在** `is_hidden_component` 的判定对象里 ⇒ 未装载时按**声明尺寸**正常占位，
//! 装载后由子件填满同一区域。故意不走 `hidden: true` 表达「未装载」：那条口径是
//! 「零尺寸 + 空 children」，兄弟会自动补位，与「留白等它加载」的语义正好相反。
//! locate 侧唯一需要的一处认账是 `locate::calculate_content_size_with_context` 的容器臂
//! 里加 `"Loader"`——否则 Loader 自己写 `height: wrap_content` 时不会随子件估算内容尺寸。
//!
//! ## 异步口径（L3）与同步回落
//!
//! 有任务调度平台的端（桌面 / Android / iOS）把「读片段字节」放到后台段，结果经
//! [`UiMessage::LoaderLoaded`](crate::event::event::UiMessage::LoaderLoaded) 回投 UI 泵，
//! **挂载一律在主线程**；无调度处（Web 单线程、core 无头测试）按
//! [`crate::app::background_task`] 的既有口径就地同步执行一次并留一条 warn——
//! 与两段式共享同一个投递点，只是把「后台跑」换成「当场跑」，行为等价、不会两套语义。
//! 装载期间**绝不**持有 VIEW_REGISTRY 读锁，也不 await 视图锁（锁序见
//! `crate::ui::widget_factory::WidgetFactory::sync_loaders`）。

use std::collections::HashSet;
use std::sync::RwLock;

use once_cell::sync::Lazy;

use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

use crate::component::widget::widget_trait::Widget;

/// DSL 标签名。工厂臂、catalog、布局特判、装载判定**共用这一个常量**，
/// 避免「match 臂写 Loader、别处写 loader」这类大小写漂移。
pub const LOADER_TAG: &str = "Loader";

/// Loader 嵌套装载链的深度上限。
///
/// 正常静态声明远达不到（片段套一两层已经到顶），它只用于兜住「片段互相指回」这种
/// 会无限增树的写法：每一轮装载都会把新的 Loader 摆进树里，下一轮收集时深度 +1，
/// 触顶即告警并拒绝再挂（口径同 `WidgetFactory::expand_repeaters_in` 的 `MAX_DEPTH`）。
pub const MAX_LOADER_DEPTH: usize = 8;

/// 装载器控件自身持有的状态。
///
/// 与 [Repeater](crate::component::widget::repeater::Repeater) 同为**非可视化中转件**：
/// 自身不绘制任何东西（`render` 为 no-op），子树 widget 由工厂按常规建件通路生成。
/// 「挂没挂、挂的哪一份」不记在控件里，而记在
/// [`ViewInfo::loader_settled`](crate::ui::widget_factory::ViewInfo) 上——
/// 控件实例会随整树重建换掉，而装载结论必须跨重建存活（判据 3 的前提）。
pub struct Loader {
    /// DSL 字符串 id（`id: "xxx"`）。
    pub id: String,
    /// 自身矩形：未装载时它就是占位盒（L4），装载后就是子树的活动区域。
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// `as: "header"` 的命名句柄。仅用于按名反查与日志/文档表述，
    /// **不**引入作用域隔离，也**不**是对象池或实例缓存（Roadmap 明确不做）。
    pub alias: Option<String>,
}

impl Loader {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { id: String::new(), x, y, width, height, alias: None }
    }
}

impl Widget for Loader {
    // 自身不可视：内容全在装载进来的子件上。
    fn render(&self, _render: &mut dyn Render) {}

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn dsl_id(&self) -> &str {
        &self.id
    }

    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }
}

// ============================ 装载结论（跨整树重建存活的记账）============================

/// 某个 Loader 当前的装载结论，`ViewInfo::loader_settled` 的值类型。
///
/// 为什么记在 `ViewInfo` 而不是记在 `Loader` 控件里：控件实例会随每一次整树重建
/// （resize / 热重载 / 装载本身触发的重建）被丢弃重造，而「已经挂了哪一份」必须跨重建存活，
/// 否则每重建一次就重新读盘一次、并且 `on-loaded` 会被反复触发。
///
/// 两个变体都带**来源串**，于是三条判据共用同一次比较：
/// - 换源（`source` 绑定值变了）⇒ 与 `Mounted(s)` 不等 ⇒ 重挂；
/// - 同一个坏源反复被回调碰到 ⇒ 命中 `Failed(s)` ⇒ 不再重复读盘、不再刷日志（判据 5）；
/// - 卸载 ⇒ 整条摘除（不是写成某个「已卸载」哨兵），表的大小因此恒等于「活跃 Loader 数」。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoaderSettled {
    /// 已挂载，值 = 挂载来源（归一后的路径原文）。
    Mounted(String),
    /// 装载失败，值 = 失败时的来源。占位盒保留，等下一次来源变化再试。
    Failed(String),
}

// ============================ 声明抽取（供 WidgetFactory 求值 / 装载复用）============================

/// `source` 的两种形态。
#[derive(Debug, Clone, PartialEq)]
pub enum SourceDecl {
    /// 字面路径（`source: "ui/part/header.ui"`）。
    Literal(String),
    /// 绑定表达式（`source: {{pagePath}}`）：文本可直接喂
    /// [`WidgetFactory::eval_binding_expr`](crate::ui::widget_factory::WidgetFactory)，
    /// 求出来的值才是路径。
    Binding(String),
}

/// `active` 的三种形态。
#[derive(Debug, Clone, PartialEq, Default)]
pub enum ActiveDecl {
    /// 没写 `active` ⇒ 默认装载（缺省 true，与「声明了就该在」的直觉一致）。
    #[default]
    Default,
    /// 字面布尔（`active: false`）。
    Literal(bool),
    /// 绑定表达式（`active: {{show}}` / `active: {{count > 0}}`）。
    Binding(String),
}

/// 一个 Loader 节点的声明快照。工厂臂与 `sync_loaders` 共用同一份抽取口径，
/// 于是「DSL 里写了什么」在全仓只有一个解析处（避免属性名在两处各拼一遍而漂移）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LoaderDecl {
    pub source: Option<SourceDecl>,
    pub active: ActiveDecl,
    pub alias: Option<String>,
    pub on_loaded: Option<String>,
    pub on_unloaded: Option<String>,
}

/// 一次树遍历得到的 Loader 节点快照（`sync_loaders` 的求值入参）。
#[derive(Debug, Clone)]
pub struct LoaderNode {
    /// 组件 id（整树重建后经 `build_widgets_for_view_sync` 写回的同一棵树保持不变）。
    pub id: u64,
    pub decl: LoaderDecl,
    /// 祖先 Loader 的来源原文（字面量取路径、绑定取表达式文本，按外层→内层排列）。
    ///
    /// 循环防护靠它：片段 A 里那个 Loader 指回 A 时，本轮收集会让它的 `ancestors`
    /// 含 `"ui/a.ui"`，与它自己的解析源相同 ⇒ 判为自引用、不挂载（A→B→A 会在第三轮被同一条
    /// 规则抓住，因为链里已经攒下了 A）。
    pub ancestors: Vec<String>,
    /// 宿主 DSL 树中的 Loader 嵌套层数（顶层为 0）。
    pub depth: usize,
}

/// `source` 的循环防护标识：字面量用路径、绑定用表达式原文（两者都是稳定串）。
pub fn source_token(decl: &SourceDecl) -> String {
    match decl {
        SourceDecl::Literal(v) => v.clone(),
        SourceDecl::Binding(e) => e.clone(),
    }
}

/// 抽取一个 Loader 节点的全部声明属性。
///
/// 只认 `source` / `active` / `as` / `on-loaded` / `on-unloaded` / `id` 六个键；
/// 其余（`width` / `height` / `padding` 等）由布局与样式泛化通路消费，不在此列。
pub fn decl_of(node: &Component) -> LoaderDecl {
    let mut decl = LoaderDecl::default();
    if let Some(value) = node.attributes.get("source") {
        decl.source = Some(match value {
            // 双引号串里的 `{{}}` 按 DSL 约定**不**做插值，故带花括号的串要当绑定看
            // （与 `Template` 同一意图，写哪种都该生效，否则「引号包起来就静默失效」）。
            AttrValue::String(s) if s.contains("{{") => SourceDecl::Binding(s.clone()),
            AttrValue::String(s) => SourceDecl::Literal(s.clone()),
            AttrValue::Url(s) => SourceDecl::Literal(s.clone()),
            other => binding_text(other).map(SourceDecl::Binding).unwrap_or(SourceDecl::Literal(String::new())),
        });
    }
    if let Some(value) = node.attributes.get("active") {
        decl.active = match value {
            AttrValue::Bool(b) => ActiveDecl::Literal(*b),
            AttrValue::Number(n, _) => ActiveDecl::Literal(*n != 0.0),
            // 未含花括号的字符串按布尔字面量折（`"false"`/`"0"`/`"off"` 为假），
            // 与 List 的 `demo-when-empty` 等既有布尔属性同一套取值口径。
            AttrValue::String(s) if !s.contains("{{") => ActiveDecl::Literal(!matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "" | "0" | "false" | "off" | "no" | "none"
            )),
            // 取不到绑定形态 ⇒ 退回 Default（装载），绝不把「没看懂」判成「别显示」。
            other => binding_text(other).map(ActiveDecl::Binding).unwrap_or(ActiveDecl::Default),
        };
    }
    decl.alias = nonempty(attr_str(node, "as"));
    decl.on_loaded = nonempty(attr_str(node, "on-loaded"));
    decl.on_unloaded = nonempty(attr_str(node, "on-unloaded"));
    decl
}

/// 是否 Loader 节点。
pub fn is_loader(node: &Component) -> bool {
    node.tag == LOADER_TAG
}

/// 树里是否出现过 Loader（**借用式**早退判据，不克隆树）。
///
/// 接线点每轮回调收尾都会跑一次，绝大多数页面没有 Loader ⇒ 必须在这次遍历里就返回，
/// 而不是克隆整棵 DSL 树再判定（那份克隆与已被改造掉的「派发前整表克隆」是同一类白付成本）。
pub fn tree_contains_loader(nodes: &[Component]) -> bool {
    nodes
        .iter()
        .any(|n| n.tag == LOADER_TAG || tree_contains_loader(&n.children))
}

/// 收集全部 Loader 节点（含已装载片段内部的嵌套 Loader）。
pub fn collect_loader_nodes(nodes: &[Component], out: &mut Vec<LoaderNode>) {
    walk_loaders(nodes, &[], 0, out);
}

fn walk_loaders(nodes: &[Component], ancestors: &[String], depth: usize, out: &mut Vec<LoaderNode>) {
    for node in nodes {
        if node.tag != LOADER_TAG {
            walk_loaders(&node.children, ancestors, depth, out);
            continue;
        }
        let decl = decl_of(node);
        out.push(LoaderNode { id: node.id, decl: decl.clone(), ancestors: ancestors.to_vec(), depth });
        // 下探已装载的子树：里面的 Loader 多一层祖先、多一项来源链（循环与深度护栏的依据）。
        let mut next = ancestors.to_vec();
        if let Some(source) = decl.source.as_ref() {
            next.push(source_token(source));
        }
        walk_loaders(&node.children, &next, depth + 1, out);
    }
}

/// 收集当前树里**所有** Loader 的组件 id（记账表的剪枝对照面）。
///
/// 表只按现存 id 保留 ⇒ 热重载把某个 Loader 整条删掉之后，陈旧条目随之摘除，
/// 判据 2「反向销毁不留残账」与判据 5「反复装卸不增长」都由这一条兜住。
pub fn collect_loader_ids(nodes: &[Component], out: &mut HashSet<u64>) {
    for node in nodes {
        if node.tag == LOADER_TAG {
            out.insert(node.id);
        }
        collect_loader_ids(&node.children, out);
    }
}

/// 收集一棵子树（含自身）的全部组件 id。卸载时据此从 `layout_bindings` 摘死 id。
pub fn collect_subtree_ids(nodes: &[Component], out: &mut HashSet<u64>) {
    for node in nodes {
        out.insert(node.id);
        collect_subtree_ids(&node.children, out);
    }
}

// ============================ 片段装载（纯 IO + 解析，可放后台段）============================

/// 按来源路径读取并解析一个 `.ui` 片段，返回**可直接挂进 Loader children** 的节点表。
///
/// 复用 [`crate::ui::parse_cache::parse_layout_cached`] 而不是自己调 `parse_layout`：
/// 它是全仓唯一同时握着「来源 ui 名」与「已解析树」的出口， themes / 自定义组件展开 /
/// Form 属性下沉 三个 pass 都在里面，绕开它就等于给片段另造一套语义（历史反复验证的分叉点）。
///
/// 顺带成立的一条：同一 `source` 第二次装载会命中解析缓存、拿到**同一批 id**，
/// 撞宿主 id 时由 `WidgetFactory` 侧统一换发 ⇒ 判据 3 的「ids 复用」有据可依。
///
/// 归一规则：片段只有一个 `Window` 根时取其**子节点**（装载的是页面片段，不是独立窗口，
/// 把 `Window` 本身挂进树会凭空多一层根容器）；其余形态（裸 `Label`、`VLayout`、多根并列）原样。
pub fn load_fragment(source: &str) -> Result<Vec<Component>, String> {
    let path = source.trim();
    if path.is_empty() {
        return Err("source 为空，无可装载片段".to_string());
    }
    let bytes = huiyu_gui_common::asset::global_provider().load(path)?;
    // 片段文本按 lossy 解码：UTF-8 尾断链不应让整块界面消失，宁可少一个字也要把结构挂上。
    let content = String::from_utf8_lossy(&bytes);
    let (mut nodes, _cached) = crate::ui::parse_cache::parse_layout_cached(path, &content);
    normalize_fragment(&mut nodes);
    if nodes.is_empty() {
        return Err(format!("片段 `{path}` 解析后没有任何可视节点（空文件，或整体被注释/仅含声明块）"));
    }
    Ok(nodes)
}

/// 片段归一（见 [`load_fragment`] 的 `Window` 根规则）。
fn normalize_fragment(nodes: &mut Vec<Component>) {
    if nodes.len() == 1 && nodes[0].tag == "Window" {
        let children = std::mem::take(&mut nodes[0].children);
        *nodes = children;
    }
}

// ============================ 诊断去重 ============================

/// 已告警过的 Loader 异常键（进程级去重）。
static LOADER_WARNED: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 去重告警一条 Loader 诊断。
///
/// 为什么不复用 `interp::warn_diag_once`：那个前缀硬编码为「绑定表达式」且以表达式原文为键，
/// 装载失败（缺文件 / 空片段 / 自引用）会被打上错误的类目，且同一个坏 `source` 每轮回调都求值一次
/// ⇒ 刷屏。口径取自 `widget_trait::warn_unknown_tag_once`（同一条「一次一问」的进程级表）。
pub fn warn_loader_once(key: &str, message: &str) {
    let fresh = LOADER_WARNED
        .write()
        .expect("loader warn lock poisoned")
        .insert(key.to_string());
    if fresh {
        tracing::warn!("{message}");
    }
}

// ============================ 属性取值小工具 ============================

fn nonempty(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// 取字符串型属性（`"..."` 与 `url(...)` 都按原文返回）。
fn attr_str(node: &Component, key: &str) -> Option<String> {
    match node.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Url(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 把属性值折算成可直接喂 `eval_binding_expr` 的**表达式文本**。
///
/// 三种入池形态必须区分清楚，否则绑定会静默失效：
/// - [`AttrValue::Interpolation`]（纯字段名）：`eval_binding_expr` 走「不含 `{{` ⇒ `get_field`」那条分支，
///   所以这里给**裸名**、不要包花括号（包了反而要过一遍模板合成）；
/// - [`AttrValue::Expression`]（M25·A3）：表里存的是**不含花括号**的表达式原文，必须**包回** `{{}}`
///   才会被认成表达式——不包就会被当成字段名去 `get_field`，永远取不到值；
/// - [`AttrValue::Template`]：含 `{{` 才算绑定（反引号模板本就是给运行时替换用的）。
fn binding_text(value: &AttrValue) -> Option<String> {
    match value {
        AttrValue::Interpolation(name) => nonempty(Some(name.clone())),
        AttrValue::Expression(expr) => Some(format!("{{{{{expr}}}}}")),
        AttrValue::Template(text) if text.contains("{{") => Some(text.clone()),
        _ => None,
    }
}

// ============================ 单测（纯逻辑，不需视图/平台槽位）============================

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn node(dsl: &str) -> Component {
        let mut tree = parse_layout(dsl);
        assert_eq!(tree.len(), 1, "测试 DSL 应只有一个根节点");
        tree.remove(0)
    }

    #[test]
    fn decl_reads_every_documented_attribute() {
        let loader = node(
            r#"Loader {
                id: "top"
                source: "ui/part/header.ui"
                active: {{show_header}}
                as: "header"
                on-loaded: "on_header_loaded"
                on-unloaded: "on_header_unloaded"
            }"#,
        );
        let decl = decl_of(&loader);
        assert_eq!(decl.source, Some(SourceDecl::Literal("ui/part/header.ui".to_string())));
        // 纯字段名给裸名（判据见 `binding_text`）。
        assert_eq!(decl.active, ActiveDecl::Binding("show_header".to_string()));
        assert_eq!(decl.alias.as_deref(), Some("header"));
        assert_eq!(decl.on_loaded.as_deref(), Some("on_header_loaded"));
        assert_eq!(decl.on_unloaded.as_deref(), Some("on_header_unloaded"));
    }

    /// M25·A3 的坑必须在这里钉住：`{{}}` 在词法侧分两支流（`tokenizer::interp_attr_value`）——
    /// 纯字段名进 `Interpolation`、含运算符进 `Expression`（存的是**不含花括号**的原文）。
    /// 后者必须**包回** `{{}}` 才会被 `eval_binding_expr` 认成表达式：漏包 ⇒ 被当成字段名去
    /// `get_field` ⇒ 永远取不到 ⇒ 装载判定静默冻结。前者反而**不能**包（包了要多过一遍模板合成）。
    #[test]
    fn expression_source_is_wrapped_back_into_braces() {
        let loader = node(r#"Loader { source: {{ page }} active: {{count > 0}} }"#);
        let decl = decl_of(&loader);
        // 纯字段名：给裸名，走 `get_field`。
        assert_eq!(decl.source, Some(SourceDecl::Binding("page".to_string())));
        // 含运算符：包回花括号，走表达式求值。
        assert_eq!(decl.active, ActiveDecl::Binding("{{count > 0}}".to_string()));

        // 三元拼路径是最常见的动态 source 写法，必须落在 Expression 支流上
        // （词法侧对 `{{}}` 内文做过 trim，故包回后花括号紧贴表达式）。
        let ternary = node(r#"Loader { source: {{ tab == 1 ? "ui/a.ui" : "ui/b.ui" }} }"#);
        assert_eq!(
            decl_of(&ternary).source,
            Some(SourceDecl::Binding(r#"{{tab == 1 ? "ui/a.ui" : "ui/b.ui"}}"#.to_string()))
        );
    }

    #[test]
    fn literal_active_and_defaults() {
        assert_eq!(decl_of(&node(r#"Loader { active: false }"#)).active, ActiveDecl::Literal(false));
        assert_eq!(decl_of(&node(r#"Loader { active: true }"#)).active, ActiveDecl::Literal(true));
        assert_eq!(decl_of(&node(r#"Loader { active: "off" }"#)).active, ActiveDecl::Literal(false));
        // 没写 active ⇒ 默认装载（绝不把「没写」判成「别显示」）。
        assert_eq!(decl_of(&node(r#"Loader { }"#)).active, ActiveDecl::Default);
        // 没写 source ⇒ None（调用侧按「配置不全」告警一次并留占位，不 panic）。
        assert_eq!(decl_of(&node(r#"Loader { }"#)).source, None);
    }

    #[test]
    fn quoted_braces_still_count_as_binding() {
        // 双引号里的 `{{}}` 按 DSL 约定不做插值 ⇒ 必须当绑定看，否则「加引号就静默失效」。
        let decl = decl_of(&node(r#"Loader { source: "{{page}}" }"#));
        assert_eq!(decl.source, Some(SourceDecl::Binding("{{page}}".to_string())));
    }

    #[test]
    fn tree_scan_finds_nested_loaders_with_ancestors() {
        let root = node(
            r#"VLayout {
                Loader {
                    source: "ui/a.ui"
                    Loader { source: "ui/b.ui" }
                }
            }"#,
        );
        assert!(tree_contains_loader(&root.children));
        let mut out = Vec::new();
        collect_loader_nodes(&root.children, &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].depth, 0);
        assert!(out[0].ancestors.is_empty());
        assert_eq!(out[1].depth, 1);
        assert_eq!(out[1].ancestors, vec!["ui/a.ui".to_string()]);

        let mut ids = HashSet::new();
        collect_loader_ids(&root.children, &mut ids);
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&out[0].id) && ids.contains(&out[1].id));
    }

    #[test]
    fn no_loader_short_circuits() {
        let root = node(r#"VLayout { Label { text: "hi" } Button { text: "ok" } }"#);
        assert!(!tree_contains_loader(&root.children));
        let mut out = Vec::new();
        collect_loader_nodes(&root.children, &mut out);
        assert!(out.is_empty());
    }

    /// 缺文件必须回 `Err` 而不 panic（判据 5）；空 source 同样只报错。
    #[test]
    fn missing_fragment_is_an_error_not_a_panic() {
        let err = load_fragment("ui/definitely_absent_loader_fragment.ui").unwrap_err();
        assert!(err.contains("not found") || err.contains("loader"), "错误文本应可定位: {err}");
        assert!(load_fragment("   ").is_err());
    }

    #[test]
    fn subtree_ids_cover_the_whole_branch() {
        let root = node(r#"VLayout { Label { text: "a" } Button { text: "b" } }"#);
        let mut ids = HashSet::new();
        collect_subtree_ids(&root.children, &mut ids);
        assert_eq!(ids.len(), 2, "只收集 children 时应含每个子件自身 id");
        let mut all = HashSet::new();
        collect_subtree_ids(std::slice::from_ref(&root), &mut all);
        assert_eq!(all.len(), 3);
    }
}
