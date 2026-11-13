//! 重复器 Repeater（类 QML Repeater）
//!
//! 一个**非可视化容器**：绑定视图 `Vec` 字段（`model: {{items}}` 或 `data: {{items}}`），
//! 按数据项数量把「委托模板」（Repeater 的直接子节点）克隆若干份、`{{字段}}`/`{{index}}`
//! 烘成字面值后**注入父布局容器的 children**，使展开项成为父布局的直接成员、原生参与
//! locate 布局与事件派发。
//!
//! 本控件自身不绘制任何内容（`render` 为 no-op），也**不**把委托子节点建成 widget——
//! 委托模板仅作为「克隆母版」保留在 [Repeater::delegate_templates] 与 Repeater 组件节点的
//! children 中；真正的展开项由 [`crate::ui::widget_factory::WidgetFactory`] 在数据到达后
//! 克隆、烘值、注入父容器并重排。故 Repeater 归类为**叶子控件**（locate 不下探其子节点布局）。
//!
//! [`crate::ui::widget_factory::WidgetFactory`]: crate::ui::widget_factory::WidgetFactory

use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

use crate::component::widget::list::ListItemData;
use crate::component::widget::widget_trait::Widget;

/// 重复器控件。
///
/// 持有委托模板快照与最近一次同步的数据项。数据项仅用于命令式反查（`repeater_item_field`
/// 之外的自检/调试）与长度门控；展开时实际烘值用的是 [`WidgetFactory::sync_view_data`] 现场
/// 从模型读到的最新数据，二者内容一致。
///
/// [`WidgetFactory::sync_view_data`]: crate::ui::widget_factory::WidgetFactory::sync_view_data
pub struct Repeater {
    /// DSL 字符串 id（`id: "xxx"`）。
    pub id: String,
    /// 自身矩形（0 尺寸锚点，供 locate/工厂按位对齐；可视化全在注入到父容器的兄弟节点上）。
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 委托模板（Repeater 直接子节点快照，保留原始 `{{字段}}` 未烘值形态）。
    pub delegate_templates: Vec<Component>,
    /// 数据源绑定的视图字段名（`model`/`data` 二者之一，取到哪个记哪个）。
    pub model_field: Option<String>,
    /// 最近一次同步的数据项（长度门控 + 反查用）。
    pub items: Vec<Box<dyn ListItemData>>,
}

impl Repeater {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x,
            y,
            width,
            height,
            delegate_templates: Vec::new(),
            model_field: None,
            items: Vec::new(),
        }
    }

    /// 快照委托模板（Repeater 的直接子节点整体作为母版）。
    pub fn set_delegate_templates(&mut self, templates: Vec<Component>) {
        self.delegate_templates = templates;
    }

    /// 设置数据项，返回**项数是否发生变化**（仿 List `set_data` 的长度门控：同长度不视为变更）。
    pub fn set_items(&mut self, items: Vec<Box<dyn ListItemData>>) -> bool {
        let changed = items.len() != self.items.len();
        self.items = items;
        changed
    }

    /// 展开数量 = 当前数据项数。
    pub fn rendered_count(&self) -> usize {
        self.items.len()
    }

    /// 取第 `index` 项的指定字段值（供命令式反查当前项数据）。
    pub fn item_field(&self, index: usize, field: &str) -> Option<String> {
        self.items.get(index).and_then(|item| item.get_value(field))
    }
}

impl Widget for Repeater {
    // 自身不可视：可视化全在注入到父容器的展开项上。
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

// ============================ 模板烘值 / 字段收集（供 WidgetFactory 展开复用）============================

/// 收集委托模板子树里引用到的全部 `{{字段名}}`（不含 `index`），去重后按字典序返回。
///
/// 用于展开时的「变更签名」：项数与这些字段的逐项值全部未变，即重烘产物必然与上次一致，
/// 可安全跳过整树重建（避免每次点击驱动的 `sync_view_data` 都对稳定 Repeater 反复重排）。
pub fn collect_template_fields(nodes: &[Component]) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for node in nodes {
        gather_fields_node(node, &mut set);
    }
    set.into_iter().collect()
}

/// 读 Repeater 节点 `model`/`data` 绑定的视图/外层项字段名（`AttrValue::Interpolation`）。
///
/// 顶层 Repeater 的该字段绑视图 `Vec` 字段；嵌套时内层 Repeater 的该字段绑「外层当前项」的
/// `Vec` 子字段（经 [`ListItemData::get_field_items`] 就地取子列表）。取首个非空命中者。
///
/// [`ListItemData::get_field_items`]: crate::component::widget::list::ListItemData::get_field_items
pub fn repeater_model_field(node: &Component) -> Option<String> {
    for key in ["model", "data"] {
        if let Some(AttrValue::Interpolation(name)) = node.attributes.get(key) {
            let n = name.trim();
            if !n.is_empty() {
                return Some(n.to_string());
            }
        }
    }
    None
}

fn gather_fields_node(node: &Component, out: &mut std::collections::BTreeSet<String>) {
    for map in [
        &node.attributes,
        &node.hover_attributes,
        &node.clicked_attributes,
        &node.pressed_attributes,
        &node.active_attributes,
    ] {
        for (k, v) in map {
            match v {
                AttrValue::Interpolation(name) => {
                    let n = name.trim();
                    if !n.is_empty() && n != "index" {
                        out.insert(n.to_string());
                    }
                }
                AttrValue::Template(t) | AttrValue::String(t) => {
                    gather_fields_text(t, out);
                }
                // 条件分支折叠出的 `hidden: {{表达式}}`：其引用的行字段（如 `done`）必须计入变更签名——
                // 否则该行字段翻转时 `already_built` 快路径会跳过重烘、把显隐停在旧值。与 `bake_attr_value`
                // 的烘值口径严格一致：仅认 `hidden` 键上的表达式（其余键的表达式既不烘、也就不必watch）。
                AttrValue::Expression(e) if k == "hidden" => {
                    if let Some(names) = huiyu_gui_ui::tree::interp::field_names(e) {
                        for n in names {
                            if n != "index" {
                                out.insert(n);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    for child in &node.children {
        // 嵌套的内层 Repeater：其委托子节点属于内层项作用域，字段名不应计入外层签名；
        // 但内层 `model` 绑定的字段（读自外层当前项的子列表）会影响展开结果，需计入以供
        // 签名递归展开（见 `WidgetFactory::repeater_signature`）。
        if child.tag == "Repeater" {
            if let Some(f) = repeater_model_field(child) {
                if f != "index" {
                    out.insert(f);
                }
            }
            continue;
        }
        gather_fields_node(child, out);
    }
}

/// 委托模板子树里是否含更内层的 `Repeater`（任意深度）。
///
/// 用于顶层展开的快路径门控：`already_built` 仅在**无嵌套**时启用（含内层 Repeater 时强制重建，
/// 保证内层数据变化不被陈旧签名漏判）。
pub fn has_nested_repeater(nodes: &[Component]) -> bool {
    nodes.iter().any(|n| n.tag == "Repeater" || has_nested_repeater(&n.children))
}

/// 从一段含 `{{token}}` 的文本里抽出字段名（忽略 `index`）。
fn gather_fields_text(text: &str, out: &mut std::collections::BTreeSet<String>) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            if let Some(rel) = text[i + 2..].find("}}") {
                let key = text[i + 2..i + 2 + rel].trim();
                if !key.is_empty() && key != "index" {
                    out.insert(key.to_string());
                }
                i = i + 2 + rel + 2;
                continue;
            }
        }
        let ch = text[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
}

/// 就地把节点及其全部后代的 `{{字段}}`/`{{index}}` 用当前项数据烘成字面值。
///
/// 处理三种承载形态：
/// - [`AttrValue::Interpolation`]：整值即一个绑定。命中 `index` → 索引；命中项字段 → 字段值，
///   转成 [`AttrValue::String`]（此后不再是绑定，避免被视图级属性绑定二次消费而清空）；
///   两者皆未命中则**原样保留** `Interpolation`，交视图字段绑定兜底（与自定义组件一致）。
/// - [`AttrValue::Template`]：反引号模板，逐 `{{token}}` 文本替换；全部命中后无残留标记则转
///   [`AttrValue::String`]，否则保留 `Template`（残留标记继续交视图绑定）。
/// - [`AttrValue::String`]：双引号字面串，就地替换能命中的 `{{token}}`，未命中者保留原文。
///
/// `Repeater` 自身节点（含 `model`/`data` 绑定）不进入本函数——调用方只对委托克隆体烘值。
pub fn bake_component(node: &mut Component, item: &dyn ListItemData, index: usize) {
    // 遇内层 Repeater 止步：其 `model` 绑定与委托子树属于内层项作用域，须交给内层展开用
    // 内层项数据烘值，外层烘值不得下探、也不得把内层 `model: {{rows}}` 误当外层字段烘成字面值。
    // （单层 Repeater 的委托树内无 Repeater 子节点，本早退不触发，行为不变。）
    if node.tag == "Repeater" {
        return;
    }
    let maps = [
        &mut node.attributes,
        &mut node.hover_attributes,
        &mut node.clicked_attributes,
        &mut node.pressed_attributes,
        &mut node.active_attributes,
    ];
    for map in maps {
        for (k, v) in map.iter_mut() {
            bake_attr_value(k, v, item, index);
        }
    }
    for child in &mut node.children {
        bake_component(child, item, index);
    }
}

/// 解析单个 `{{token}}`：`index` → 序号字符串；否则取项字段值；皆无 → `None`。
fn resolve_token(token: &str, item: &dyn ListItemData, index: usize) -> Option<String> {
    let key = token.trim();
    if key.is_empty() {
        return None;
    }
    if key == "index" {
        return Some(index.to_string());
    }
    item.get_value(key)
}

fn bake_attr_value(key: &str, v: &mut AttrValue, item: &dyn ListItemData, index: usize) {
    match v {
        AttrValue::Interpolation(name) => {
            // 命中 index 或项字段则烘成字面串；未命中保留绑定形态交视图兜底。
            if let Some(val) = resolve_token(name, item, index) {
                *v = AttrValue::String(val);
            }
        }
        // 条件分支指令折叠出的 `hidden: {{表达式}}`（见 `WidgetFactory::transform_conditional_branches`）：
        // 引用的字段全部能按当前行数据 / `index` 解出 ⇒ 就地按行求值烘成字面串（`"true"`/`"false"` 等），
        // 此后不再是绑定，交 `is_hidden_component` 的 `attr_bool` 直接消费；有任一字段解不出（如条件绑
        // 视图字段）⇒ 原样保留 `Expression`，交视图级布局绑定兜底（与 `Interpolation` 未命中同口径）。
        // **仅作用于 `hidden`**：不改动其余属性上 `Expression` 的既有（视图绑定）行为，保持最小侵入。
        AttrValue::Expression(e) if key == "hidden" => {
            let baked = bake_hidden_expression(e.as_str(), item, index);
            if let Some(s) = baked {
                *v = AttrValue::String(s);
            }
        }
        AttrValue::Template(t) => {
            if t.contains("{{") {
                let replaced = bake_text(t, item, index);
                *v = if replaced.contains("{{") {
                    AttrValue::Template(replaced)
                } else {
                    AttrValue::String(replaced)
                };
            }
        }
        AttrValue::String(s) => {
            if s.contains("{{") {
                *s = bake_text(s, item, index);
            }
        }
        _ => {}
    }
}

/// 尝试把一行作用域内的 `hidden` 复合表达式按当前项数据求值烘成字面文本。
///
/// 成功 ⇒ `Some(文本)`；表达式解析失败、或引用了本行数据解不出的字段 ⇒ `None`（调用侧保留
/// `Expression` 交视图绑定兜底）。**必须整条可解才烘**：只解析出部分字段就烘，会把未命中的
/// 视图字段当空值混进行作用域结果，产出一个错误的显隐值。求值口径与视图级完全同源（同一个
/// `interp::eval`），此处只是把字段闭包换成「按行取值的 `resolve_token`」。
fn bake_hidden_expression(expr: &str, item: &dyn ListItemData, index: usize) -> Option<String> {
    let ast = huiyu_gui_ui::tree::interp::ast_of(expr).ok()?;
    let mut fields = Vec::new();
    huiyu_gui_ui::tree::interp::fields_of(&ast, &mut fields);
    // 所有引用字段必须能在本行解出（`index` 或项字段），否则整体不烘。
    if !fields.iter().all(|f| resolve_token(f, item, index).is_some()) {
        return None;
    }
    let get = |name: &str| -> Option<String> { resolve_token(name, item, index) };
    huiyu_gui_ui::tree::interp::eval(&ast, &get)
        .ok()
        .map(|val| val.to_string())
}

/// 文本内逐 `{{token}}` 替换：命中 index/项字段者内联，未命中者原样保留标记。
fn bake_text(text: &str, item: &dyn ListItemData, index: usize) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'{' {
            match text[i + 2..].find("}}") {
                Some(rel) => {
                    let key = &text[i + 2..i + 2 + rel];
                    match resolve_token(key, item, index) {
                        Some(val) => out.push_str(&val),
                        // 未命中：保留原始 {{key}} 片段，交视图字段绑定兜底。
                        None => out.push_str(&text[i..i + 2 + rel + 2]),
                    }
                    i = i + 2 + rel + 2;
                    continue;
                }
                None => {
                    out.push('{');
                    i += 1;
                }
            }
        } else {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// 一个最小的 FieldGettable 数据项：字段名 → 字符串值。
    #[derive(Clone)]
    struct MapItem {
        fields: HashMap<String, String>,
    }
    impl crate::component::widget::list::FieldGettable for MapItem {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            self.fields.get(name).map(|s| huiyu_gui_common::Value::String(s.clone()))
        }
    }
    fn item(pairs: &[(&str, &str)]) -> MapItem {
        let mut fields = HashMap::new();
        for (k, v) in pairs {
            fields.insert(k.to_string(), v.to_string());
        }
        MapItem { fields }
    }
    fn node(tag: &str) -> Component {
        Component {
            id: 999,
            tag: tag.to_string(),
            attributes: HashMap::new(),
            hover_attributes: HashMap::new(),
            clicked_attributes: HashMap::new(),
            pressed_attributes: HashMap::new(),
            active_attributes: HashMap::new(),
            children: Vec::new(),
        }
    }

    #[test]
    fn collect_template_fields_excludes_index() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        let fields = collect_template_fields(&[label]);
        assert_eq!(fields, vec!["name".to_string()]);
    }

    #[test]
    fn bake_interpolation_resolves_item_field_and_index() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 3);
        // 命中项字段 → 烘成字面 String
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "张三"));
    }

    #[test]
    fn bake_keeps_unmatched_interpolation_for_view_binding() {
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Interpolation("viewlevel".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 0);
        // 未命中项字段 → 保留 Interpolation，交视图绑定兜底
        assert!(matches!(label.attributes.get("text"), Some(AttrValue::Interpolation(s)) if s == "viewlevel"));
    }

    #[test]
    fn bake_mixed_string_and_template() {
        let mut label = node("Label");
        label.attributes.insert(
            "text".into(),
            AttrValue::String("序号 {{index}} · {{name}}".into()),
        );
        let it = item(&[("name", "李四")]);
        bake_component(&mut label, &it, 7);
        assert!(
            matches!(label.attributes.get("text"), Some(AttrValue::String(s)) if s == "序号 7 · 李四")
        );
    }

    #[test]
    fn bake_recurses_into_children() {
        let mut root = node("VLayout");
        let mut child = node("Label");
        child
            .attributes
            .insert("text".into(), AttrValue::Interpolation("name".into()));
        root.children.push(child);
        let it = item(&[("name", "王五")]);
        bake_component(&mut root, &it, 1);
        assert!(matches!(
            root.children[0].attributes.get("text"),
            Some(AttrValue::String(s)) if s == "王五"
        ));
    }

    #[test]
    fn bake_stops_at_nested_repeater() {
        // 外层烘值不得下探内层 Repeater：内层 model 绑定与委托子树保持未烘。
        let mut inner_label = node("Label");
        inner_label.attributes.insert("text".into(), AttrValue::Interpolation("rowsname".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.attributes.insert("model".into(), AttrValue::Interpolation("rows".into()));
        inner_rep.children.push(inner_label);
        let mut root = node("VLayout");
        root.attributes.insert("x".into(), AttrValue::Interpolation("name".into()));
        root.children.push(inner_rep);
        let it = item(&[("name", "外层"), ("rowsname", "不应被烘")]);
        bake_component(&mut root, &it, 0);
        // 外层自身属性正常烘值。
        assert!(matches!(root.attributes.get("x"), Some(AttrValue::String(s)) if s == "外层"));
        // 内层 Repeater 的 model 与委托 Label 均未被外层烘值触碰。
        assert!(matches!(root.children[0].attributes.get("model"), Some(AttrValue::Interpolation(f)) if f == "rows"));
        assert!(matches!(
            root.children[0].children[0].attributes.get("text"),
            Some(AttrValue::Interpolation(s)) if s == "rowsname"
        ));
    }

    #[test]
    fn repeater_model_field_reads_model_then_data() {
        let mut rep = node("Repeater");
        assert_eq!(repeater_model_field(&rep), None);
        rep.attributes.insert("data".into(), AttrValue::Interpolation("rows".into()));
        assert_eq!(repeater_model_field(&rep).as_deref(), Some("rows"));
        rep.attributes.insert("model".into(), AttrValue::Interpolation("items".into()));
        // model 优先于 data。
        assert_eq!(repeater_model_field(&rep).as_deref(), Some("items"));
    }

    #[test]
    fn has_nested_repeater_detects_depth_any() {
        let mut deep = node("Label");
        deep.attributes.insert("text".into(), AttrValue::Interpolation("n".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.children.push(deep);
        let mut mid = node("VLayout");
        mid.children.push(inner_rep);
        assert!(has_nested_repeater(&[mid]));
        let plain = node("Label");
        assert!(!has_nested_repeater(&[plain]));
    }

    #[test]
    fn collect_template_fields_counts_inner_model_not_inner_delegate() {
        // 外层模板含内层 Repeater：应收集内层 model 字段名（rows），但**不**收集内层委托字段（rowsname）。
        let mut inner_label = node("Label");
        inner_label.attributes.insert("text".into(), AttrValue::Interpolation("rowsname".into()));
        let mut inner_rep = node("Repeater");
        inner_rep.attributes.insert("model".into(), AttrValue::Interpolation("rows".into()));
        inner_rep.children.push(inner_label);
        let mut title = node("Label");
        title.attributes.insert("text".into(), AttrValue::Interpolation("title".into()));
        let mut row = node("VLayout");
        row.children.push(title);
        row.children.push(inner_rep);
        let fields = collect_template_fields(&[row]);
        assert!(fields.contains(&"title".to_string()), "外层字段应收集");
        assert!(fields.contains(&"rows".to_string()), "内层 model 字段应收集");
        assert!(!fields.contains(&"rowsname".to_string()), "内层委托字段不应计入外层");
    }

    // ========== 条件分支折叠出的 `hidden: {{表达式}}` 按行烘值（Phase 1 行作用域） ==========

    #[test]
    fn bake_folds_row_scoped_hidden_expression_to_literal() {
        // 折叠产物 `hidden: !(done)`：引用行字段 `done`，全部可解 ⇒ 按行求值烘成字面串。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done)".into()));
        let done_true = item(&[("done", "true")]);
        bake_component(&mut label, &done_true, 0);
        // done=true ⇒ !(true)=false ⇒ 可见（字面串 "false"）。
        assert!(matches!(label.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));

        let mut label2 = node("Label");
        label2
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done)".into()));
        let done_false = item(&[("done", "false")]);
        bake_component(&mut label2, &done_false, 0);
        // done=false ⇒ !(false)=true ⇒ 隐藏（字面串 "true"）。
        assert!(matches!(label2.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn bake_resolves_mutually_exclusive_branches_per_row() {
        // 一条 if/else 链折叠后：if 支 hidden=`!(a == 1)`、else 支 hidden=`(a == 1)`。
        // 同一行数据下两支必一真一假（互斥），逐行独立。
        let mut if_branch = node("Label");
        if_branch
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(a == 1)".into()));
        let mut else_branch = node("Label");
        else_branch
            .attributes
            .insert("hidden".into(), AttrValue::Expression("(a == 1)".into()));

        let a1 = item(&[("a", "1")]);
        bake_component(&mut if_branch, &a1, 0);
        bake_component(&mut else_branch, &a1, 0);
        // a==1 ⇒ if 可见(false)、else 隐藏(true)。
        assert!(matches!(if_branch.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));
        assert!(matches!(else_branch.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn bake_keeps_view_scoped_hidden_expression_as_binding() {
        // 条件引用了行数据解不出的字段（视图字段）⇒ 不烘，保留 `Expression` 交视图级布局绑定兜底。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(show_all)".into()));
        let it = item(&[("name", "张三")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(
            label.attributes.get("hidden"),
            Some(AttrValue::Expression(e)) if e == "!(show_all)"
        ));
    }

    #[test]
    fn bake_only_touches_hidden_key_expression() {
        // 非 `hidden` 键上的表达式保持既有行为（不烘、留给视图绑定），确保最小侵入零回归。
        let mut label = node("Label");
        label
            .attributes
            .insert("text".into(), AttrValue::Expression("name + 1".into()));
        let it = item(&[("name", "5")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(
            label.attributes.get("text"),
            Some(AttrValue::Expression(e)) if e == "name + 1"
        ));
    }

    #[test]
    fn bake_supports_index_in_hidden_expression() {
        // `index` 在表达式里同样按行解出（首行隐藏、其余可见）。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(index == 0)".into()));
        let it = item(&[("name", "x")]);
        bake_component(&mut label, &it, 0);
        assert!(matches!(label.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "false"));

        let mut label2 = node("Label");
        label2
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(index == 0)".into()));
        bake_component(&mut label2, &it, 3);
        assert!(matches!(label2.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"));
    }

    #[test]
    fn collect_template_fields_counts_hidden_expression_row_fields() {
        // 变更签名必须计入 `hidden` 表达式引用的行字段，否则该行字段翻转时快路径会跳过重烘。
        let mut label = node("Label");
        label
            .attributes
            .insert("hidden".into(), AttrValue::Expression("!(done) || (count > 0)".into()));
        // 非 hidden 键上的表达式不计入（与烘值口径一致）。
        label
            .attributes
            .insert("text".into(), AttrValue::Expression("notwatched + 1".into()));
        let fields = collect_template_fields(&[label]);
        assert!(fields.contains(&"done".to_string()), "hidden 表达式行字段应计入签名");
        assert!(fields.contains(&"count".to_string()), "hidden 表达式行字段应计入签名");
        assert!(!fields.contains(&"notwatched".to_string()), "非 hidden 表达式不应计入");
    }
}

