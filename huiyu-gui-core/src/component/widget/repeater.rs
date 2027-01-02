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
    ///
    /// 存 `Arc` 而非 `Box`：`sync_view_data` 手里已经有一份 `Vec<Arc<dyn ListItemData>>`，
    /// 存 `Box` 就得为每一行 `clone_box` 深拷贝一遍（128 行即每轮 128 次行拷贝），
    /// 而这里只用来取长度与按 index 反查字段。
    pub items: Vec<std::sync::Arc<dyn ListItemData>>,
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
    pub fn set_items(&mut self, items: Vec<std::sync::Arc<dyn ListItemData>>) -> bool {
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
        for (_k, v) in map {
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
                // `{{表达式}}`（含条件分支折叠出的 `hidden`）：其引用的行字段（如 `done`）必须计入变更签名——
                // 否则该行字段翻转时 `already_built` 快路径会跳过重烘、把显隐/颜色停在旧值。与 `bake_attr_value`
                // 的烘值口径严格一致：所有键上的表达式都会对「本行可解出的字段」做局部烘值，故都要 watch。
                AttrValue::Expression(e) => {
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
            if let Some(f) = repeater_model_field(child)
                && f != "index" {
                    out.insert(f);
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
        if bytes[i] == b'{' && bytes[i + 1] == b'{'
            && let Some(rel) = text[i + 2..].find("}}") {
                let key = text[i + 2..i + 2 + rel].trim();
                if !key.is_empty() && key != "index" {
                    out.insert(key.to_string());
                }
                i = i + 2 + rel + 2;
                continue;
            }
        let ch = text[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
}

/// 就地把节点及其全部后代的 `{{字段}}`/`{{index}}` 用当前项数据烘成字面值。
///
/// 处理三种承载形态：
/// - [`AttrValue::Interpolation`]：整值即一个绑定。命中 `index` → 索引；命中项字段 → 字段值，
///   转成字面值（**数字型布局属性还原为 `Number` / `Weight` / `MatchParent` / `WrapContent` /
///   `Values`，其余仍为 `String`**，见 `coerce_baked_layout_value`；此后不再是绑定，
///   避免被视图级属性绑定二次消费而清空）；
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
            // 命中 index 或项字段则烘成字面值；未命中保留绑定形态交视图兜底。
            if let Some(val) = resolve_token(name, item, index) {
                *v = bake_as_literal(key, val);
            }
        }
        // 条件分支组件折叠出的 `hidden: {{表达式}}`（见 `case_when::fold_case_when`）：
        // 引用的字段全部能按当前行数据 / `index` 解出 ⇒ 就地按行求值烘成字面串（`"true"`/`"false"` 等），
        // 此后不再是绑定，交 `is_hidden_component` 的 `attr_bool` 直接消费；有任一字段解不出（如条件绑
        // 视图字段）⇒ 落到下方通用 `Expression` 臂做局部烘值，交视图级布局绑定兜底。
        AttrValue::Expression(e) if key == "hidden" => {
            if let Some(s) = bake_hidden_expression(e.as_str(), item, index) {
                *v = AttrValue::String(s);
            } else {
                // 行字段与视图字段混写（如 `Case` 条件 `{{done && show}}` 折叠出的
                // `(done) || !(done && show)`）：整体求值因视图字段不在行内而失败，
                // 但仍须把行字段就地烘成字面量，否则视图级布局绑定遇到未知行字段会
                // 判诊断并冻结该属性，分支永不随视图字段切换。
                let baked = bake_expression_partial(e, item, index);
                if baked != *e {
                    *v = AttrValue::Expression(baked);
                }
            }
        }
        // 其余属性上的 `{{表达式}}`：默认保持原样交视图级绑定（零回归）；当表达式引用了
        // 本行可解出的字段（`index` 或行数据字段）时做局部烘值——把命中字段烘成字面量，
        // 未命中的视图字段原样保留。于是单份委托模板可写：
        // `{{hovered_index == index ? -2 : 0}}`、`{{checked ? "#409EFF" : "transparent"}}`、
        // `{{done && show_all ? 1 : 0}}`，无需 ViewModel 派生大量纯 UI 字段（advice §18）。
        AttrValue::Expression(e)
            if huiyu_gui_ui::tree::interp::field_names(e)
                .is_some_and(|names| names.iter().any(|n| resolve_token(n, item, index).is_some())) =>
        {
            let baked = bake_expression_partial(e, item, index);
            if baked != *e {
                *v = AttrValue::Expression(baked);
            }
        }
        AttrValue::Template(t) => {
            if t.contains("{{") {
                let replaced = bake_text(t, item, index);
                *v = if replaced.contains("{{") {
                    AttrValue::Template(replaced)
                } else {
                    bake_as_literal(key, replaced)
                };
            }
        }
        AttrValue::String(s) if s.contains("{{") => {
            let replaced = bake_text(s, item, index);
            *v = bake_as_literal(key, replaced);
        }
        _ => {}
    }
}

/// 把行数据烘出的文本落回属性：数字型布局属性要先还原成类型化变体，否则布局求解只认
/// `Number / Weight / MatchParent / WrapContent`、会把 `String` 当未写而静默采用默认值（§20）。
fn bake_as_literal(key: &str, text: String) -> AttrValue {
    if is_typed_layout_attr(key)
        && let Some(typed) = coerce_baked_layout_value(key, &text) {
            return typed;
        }
    AttrValue::String(text)
}

/// 这些属性的值由布局求解器按**类型**消费（`locate.rs flow_child_size` / `get_attr_as_float` /
/// `weight` 分配等），行数据烘成 `String` 会静默失效。`font-size` / `line-height` /
/// `letter-spacing` 等文本度量属性也一并按数字还原，避免同类坑扩散。
fn is_typed_layout_attr(key: &str) -> bool {
    matches!(
        key,
        "width"
            | "height"
            | "min-width"
            | "min-height"
            | "max-width"
            | "max-height"
            | "x"
            | "y"
            | "offset-x"
            | "offset-y"
            | "weight"
            | "space"
            | "gap"
            | "row-gap"
            | "column-gap"
            | "spacing"
            | "margin"
            | "margin-left"
            | "margin-right"
            | "margin-top"
            | "margin-bottom"
            | "padding"
            | "padding-left"
            | "padding-right"
            | "padding-top"
            | "padding-bottom"
            | "border-width"
            | "border-left-width"
            | "border-right-width"
            | "border-top-width"
            | "border-bottom-width"
            | "border-radius"
            | "radius"
            | "font-size"
            | "line-height"
            | "letter-spacing"
    )
}

/// 按目标属性把烘出的文本还原为类型化 `AttrValue`；无法识别则返回 `None`（调用方保持 `String`，
/// 例如行字段给出 `match_parent` 之外的普通文本，或带 `{{}}` 残留未烘净）。
///
/// - `weight` 按整数解析为 [`AttrValue::Weight`]；
/// - `match_parent` / `wrap_content`（含下划线与连字符写法）还原为对应哨兵变体，
///   使行数据也能给出「铺满 / 自适应」这类布局值；
/// - 空白分隔的多个值（`margin: "4px 8px"` 等简写）逐段还原为 [`AttrValue::Values`]；
/// - 单值解析为 [`AttrValue::Number`]，保留 `px` / `dp` / `pt` / `%` 单位。
fn coerce_baked_layout_value(key: &str, text: &str) -> Option<AttrValue> {
    let s = text.trim();
    if s.is_empty() || s.contains("{{") {
        return None;
    }
    if s == "match_parent" || s == "match-parent" {
        return Some(AttrValue::MatchParent);
    }
    if s == "wrap_content" || s == "wrap-content" {
        return Some(AttrValue::WrapContent);
    }
    if key == "weight" {
        return s.parse::<i32>().ok().map(AttrValue::Weight);
    }
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() > 1 {
        let mut values = Vec::with_capacity(parts.len());
        for part in parts {
            values.push(parse_layout_number(part)?);
        }
        return Some(AttrValue::Values(values));
    }
    parse_layout_number(s)
}

/// 纯数字串（可带 `px` / `dp` / `pt` / `%` 后缀）→ `AttrValue::Number`；其它文本返回 `None`。
fn parse_layout_number(s: &str) -> Option<AttrValue> {
    for unit in ["px", "dp", "pt", "%"] {
        if let Some(num) = s.strip_suffix(unit) {
            let v = num.trim().parse::<f32>().ok()?;
            return Some(AttrValue::Number(v, Some(unit.to_string())));
        }
    }
    s.parse::<f32>().ok().map(|v| AttrValue::Number(v, None))
}

/// 尝试把一行作用域内的 `hidden` 复合表达式按当前项数据求值烘成字面文本。
///
/// 成功 ⇒ `Some(文本)`；表达式解析失败、或引用了本行数据解不出的字段 ⇒ `None`（调用侧保留
/// `Expression` 交视图绑定兜底）。**必须整条可解才烘**：只解析出部分字段就烘，会把未命中的
/// 视图字段当空值混进行作用域结果，产出一个错误的显隐值。求值口径与视图级完全同源（同一个
/// `interp::eval`），此处只是把字段闭包换成「按行取值的 `resolve_token`」。
pub(crate) fn bake_hidden_expression(expr: &str, item: &dyn ListItemData, index: usize) -> Option<String> {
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

/// 表达式原文（无 `{{}}` 包裹）内逐标识符局部烘值：命中 `index` / 项字段者替换为字面量，
/// 未命中者（视图级字段）原样保留，引号内文本不动。
fn bake_expression_partial(expr: &str, item: &dyn ListItemData, index: usize) -> String {
    let mut out = String::with_capacity(expr.len());
    let bytes = expr.as_bytes();
    let mut in_str = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            in_str = !in_str;
            out.push('"');
            i += 1;
            continue;
        }
        if !in_str && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &expr[start..i];
            match resolve_token(ident, item, index) {
                Some(val) => out.push_str(&val),
                None => out.push_str(ident),
            }
            continue;
        }
        let ch = expr[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// 文本内逐 `{{token}}` 替换：命中 index/项字段者内联，未命中者原样保留标记。
fn bake_text(text: &str, item: &dyn ListItemData, index: usize) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'{' {
            if let Some(rel) = text[i + 2..].find("}}") {
                let key = &text[i + 2..i + 2 + rel];
                match resolve_token(key, item, index) {
                    Some(val) => out.push_str(&val),
                    // 未命中：保留原始 {{key}} 片段，交视图字段绑定兜底。
                    None => out.push_str(&text[i..i + 2 + rel + 2]),
                }
                i = i + 2 + rel + 2;
                continue;
            } else {
                out.push('{');
                i += 1;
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
include!("../../../core_tests/component/widget/repeater.rs");
