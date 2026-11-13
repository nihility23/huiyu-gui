# 无障碍 accessibility（M33·K4，仅数据面）

## 概述

本里程碑交付无障碍的**数据面最小集**：三个可访问性属性 + 一个把视图源组件树投影成
**无障碍树**的查询门面。**只做数据、不接平台原生桥**（UIA / macOS AX / ATK 显式不做，属 roadmap 边界）。

```qml
VLayout {
    Button { text: "提交" }                          // role=button, name 回退取 text「提交」
    Input  { accessible-name: "邮箱地址" }           // role=textbox, name=「邮箱地址」
    Image  { accessible-role: "img"; accessible-name: "公司 Logo" }
    Divider { accessible-hidden: true }              // 装饰件：整节点不进无障碍树
}
```

```rust
// 查询（view_id 为当前视图）
let tree: Vec<A11yNode> = global_api::query_accessibility_tree(view_id);
```

- 节点结构：`huiyu-gui-core/src/component/widget/a11y.rs`（`A11yNode`）。
- 遍历构建：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`build_a11y_nodes` / `default_a11y_role` /
  `WidgetRegistry::query_accessibility_tree`，读本视图源树快照 `focus_source`）。
- 门面：`huiyu-gui-core/src/common/global_api.rs`（`query_accessibility_tree(view_id) -> Vec<A11yNode>`）。
- 可运行演示：示例应用 `ac/focus_accessibility` 的 ④ 分区（把树读数绑定展示）。

---

## 1. 三属性

| 属性 | 值 | 语义 |
|---|---|---|
| `accessible-role` | 文本 | 覆盖节点角色；缺省按 tag 默认映射（§2） |
| `accessible-name` | 文本 | 可访问名称；缺省回退 `text`/`label`/`title`（§3） |
| `accessible-hidden` | 布尔 | `true` ⇒ **该节点连同其整棵子树**不进无障碍树 |

三属性进 `catalog::UNIVERSAL_ATTRS`；`guess_kind`：`accessible-hidden`→`Bool`、`accessible-role`/`accessible-name`→`Text`。
消费点均在 `widget_trait::build_a11y_nodes`（读三者的字面量）⇒ 满足门禁⑭。

## 2. 角色（role）

优先取 `accessible-role`；未写则按标签默认映射（`default_a11y_role`）：

| tag | 默认 role |
|---|---|
| `Button` | `button` |
| `Input` / `TextArea` | `textbox` |
| `Label` | `text` |
| `CheckBox` | `checkbox` |
| `List` | `list` |
| `Table` | `table` |
| `Tree` | `tree` |
| 其余 | `generic` |

> 角色口径刻意与 [键盘焦点导航](focus_navigation.md) 的可聚焦白名单**解耦**：角色描述语义、非可聚焦性。
> 未列入上表者一律 `generic`（不做「凡是件都猜个角色」的泛化）。

## 3. 名称（name）

优先取 `accessible-name`；未写则按 `text` → `label` → `title` 顺序回退第一个存在者；均无 ⇒ `None`。

## 4. 状态位与遍历（`build_a11y_nodes`）

对源组件树**前序遍历**，逐节点：

- `accessible-hidden == true` ⇒ **跳过该节点连同子树**（判据 4）；
- `enabled` = `enabled`（缺省 `true`）且非 `disabled`（缺省 `false`）——**禁用件仍进树**、仅带此状态位；
- `visible` = 非 `is_hidden_component`（框架 `hidden`）且 `visible != false`——**隐藏件仍进树**、带状态位；
- `hidden_from_a11y` **恒 `false`**（命中 `accessible-hidden` 者已被首条剔除，出现在结果里的节点此位必为 `false`；
  字段保留以对齐无障碍 API 语义、供后续桥接层复用）；
- `children` 递归构建、保持源树前序结构。

节点结构：

```rust
pub struct A11yNode {
    pub role: String,
    pub name: Option<String>,
    pub enabled: bool,
    pub visible: bool,
    pub hidden_from_a11y: bool,
    pub children: Vec<A11yNode>,
}
```

## 5. 查询门面

```rust
global_api::query_accessibility_tree(view_id: ViewId) -> Vec<A11yNode>
```

取该视图注册表的源树快照（`WidgetRegistry::focus_source`，即折叠完毕的 `Vec<Component>`）现算，
**纯结构投影**、每次调用反映最新树。视图未注册时返回空 `Vec`。

> 说明：本树从**源组件树**遍历得出，不引入 `Widget` trait 内省、不改各件渲染/命中主链
> （对 roadmap 作诚实偏差登记）。`Action` 结构节点已在更早的构建期被摘除，天然不进本树。

## 6. 已知边界与不做（诚实标注）

- **平台原生无障碍桥（UIA / macOS AX / ATK）显式不做**：本里程碑只产出可访问性树的**只读数据快照**，
  供无头测试断言与后续桥接层消费，**不驱动屏幕阅读器**。
- 实机 VoiceOver / 讲述人取证 `[~]`：开发机为 Windows，无法本机取证，如实登记、不谎称已验。
- 不做：焦点事件向屏幕阅读器的实时播报、`live region` / 关系 id（`labelled-by`、`described-by`）、
  ARIA 状态全量映射（`expanded`/`selected`/`checked` 等）——超出 M33 最小集。

## 7. 实现位置

- 节点结构：`huiyu-gui-core/src/component/widget/a11y.rs`。
- 遍历：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`build_a11y_nodes` / `default_a11y_role` /
  `a11y_attr_text` / `WidgetRegistry::query_accessibility_tree`）。
- 门面：`huiyu-gui-core/src/common/global_api.rs`。
- catalog：`huiyu-gui-core/src/catalog.rs`（`UNIVERSAL_ATTRS` + `guess_kind`）。
- 常驻测试：`widget_trait.rs` 的 `a11y_tests`（结构 / 默认 role 映射 / role 覆盖 / name 回退优先级 /
  `accessible-hidden` 整节点连同子树剔除 / disabled・hidden 仍进树带状态位）。

---

## 相关

- [键盘焦点导航 focus_navigation](focus_navigation.md)（同一源树的键盘可达性）
- [声明式动作 action](action.md)（`Action` 非可视件、不进无障碍树）
- [文本标签 label](label.md) / [按钮 button](button.md) / [表格 table](table.md)（各件的 role/name 语义）
