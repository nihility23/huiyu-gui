# 条件分支指令 `if` / `else-if` / `else`

## 概述

`.ui` 里给**连续兄弟组件**标注 `if` / `else-if` / `else`，即可写出一段**互斥条件分支**——
求值为真的**第一个**分支照常构建，其余分支整棵子树**不建件、不占位、不渲染、不响应事件**：

```qml
HLayout {
    Label { if: {{mode == 0}}      text: "模式 A" }
    Label { else-if: {{mode == 1}} text: "模式 B" }
    Label { else: true             text: "其它模式" }
}
```

它是「给兄弟分支各算一个 `hidden` 标志」的**语法糖**，不是第二套显隐机制。框架在建窗注册时
把一条条件链**折叠**成各分支的 `hidden: {{表达式}}`（`WidgetFactory::transform_conditional_branches`），
命中语义完全交给运行期既有 `hidden` 通道（布局绑定 → `eval_binding_expr` → 重排 →
`is_hidden_component` 级联截断）。因此 **locate / build / render / 事件 / 交互零改动**，
也**不新写第二个求值器**——复用 [表达式绑定 bindingExpression](binding_expression.md) 的单一求值出口。

- 折叠实现：`huiyu-gui-core/src/ui/widget_factory.rs`（`transform_conditional_branches` 及私有辅助）。
- 行作用域烘值：`huiyu-gui-core/src/component/widget/repeater.rs`（`bake_hidden_expression`）。
- 求值出口：`huiyu-gui-ui/src/tree/interp.rs`（`eval` / `ast_of` / `fields_of` / `field_names`）。
- 可运行演示：示例应用 `ac/conditional_branch`（五个分区，源码见
  `huiyu-gui-example/src/view/conditional_branch.rs` + `assets/ui/ac/conditional_branch.ui`）。

---

## 1. 指令语法

| 指令 | 值形态 | 语义 |
|---|---|---|
| `if` | `if: {{表达式}}` / `if: {{字段}}` / `if: true` / `if: false` | 链首，带自身条件 |
| `else-if` | `else-if: {{表达式}}` | 追加条件，须排在同链的 `if` 之后 |
| `else` | `else: true` | 兜底分支；**值仅占位、被忽略**（写 `true` 保证走 `name: value` 语法、不触发词法歧义） |

- 条件表达式的语法域、函数白名单、类型收敛、失败口径与 `{{}}` 绑定**完全同一套**（见
  [binding_expression.md](binding_expression.md) §2–§4、§9）；`if:` 面板按 `AttrKind::Bool` 录入。
- `else` 没有自身条件，折叠时其可见性等价于「前面分支全不命中」。

## 2. 分组规则（一条链怎么切出来）

同一父 `children` 列表内，**连续**携带 `if`/`else-if`/`else` 的兄弟构成一条链；中间插入一个
无指令兄弟即**断链**（前后各成独立链）。规则：

1. **链首必须是 `if`**：游程里第一个带指令的件若是 `else-if`/`else`（无 `if` 前导），
   ⇒ `warn` 诊断并**当普通件照常渲染**（不静默隐藏，避免整块消失查不到原因）。
2. **`else` 后至多一条且必须居链尾**：`else` 之后再出现 `if`/`else-if` ⇒ 强制永隐 + 诊断；
   出现第二条 `else` ⇒ 仅第一条生效，其余永隐 + 诊断。
3. **命中即锁定**：首个为真的分支保留，其后分支一律 `hidden=true`（`else` 之后不再参与求值）。
4. **全不命中且有 `else`** ⇒ 走 `else`；**无 `else` 且全不命中** ⇒ 整条链所有分支都隐藏（正常语义，
   不是失败兜底）。

## 3. 折叠机制（构建期纯文本合成，运行期不预判）

折叠发生在 `register_view_with_box` **顶部**（唯一接线点，`build_widgets_recursive` 登记绑定与
`ViewInfo::new` 存源树**之前**）。分支 `k` 折叠出的 `hidden` 表达式为：

```
分支 k（if / else-if，自身条件 Ck）： hidden = (C0) || (C1) || … || (C_{k-1}) || !(Ck)
else（无自身条件）：                   hidden = (C0) || (C1) || … || (C_{n-1})
```

即「前面任一已判定分支命中」或「本分支自身条件不成立」时隐藏自己。本 pass **纯文本合成**、
不预判真假——正因如此建窗时**无需拿到模型初值**，命中判定完全交给运行期 `hidden` 通道实时求值。

折叠后 `vi.components` 不再含 `if/else-if/else`，后续 locate / resize 重排 / `update_region` 各站点
克隆的已是折叠后的树，`hidden` 表达式随模型字段实时重解析，**无需**在别处重复跑本 pass。

> 与显式 `hidden` 并用 ⇒ 条件指令**优先**（覆盖 `hidden`）并 `warn` 一次，建议删除多余的一条。

## 4. 反应式：字段变化如何触发重算

折叠出的 `hidden: {{表达式}}` 因其属性名 `hidden` 属**布局类属性**（`is_layout_attr`），入登记阶段
自然被并入该组件的 `layout_bindings` 条目 ⇒ 走既有的**布局脏字段门**（`apply_layout_bindings_gated`
的 `bound_fields_dirty`）。当条件引用的视图字段变化时，`apply_layout_bindings` 前置门放行 ⇒ 重解析
`hidden` ⇒ 整树重建（复用 resize 管线，保留滚动 / 焦点 / Tab / Tree 展开态）⇒ 命中分支翻转。
值没变 ⇒ 去重缓存 `applied_layout` 短路、不重建。**不新增第三张绑定表**。

## 5. 作用域模型

| 场景 | 条件能看什么 | 支持档 |
|---|---|---|
| **视图字段** | `#[view]` 结构体的 `pub` 字段（同 `{{}}`） | ✅ Phase 1 |
| **Repeater 行模板** | 当前行字段 + `index`（+ 视图字段兜底） | ✅ Phase 1 |
| **List / Tree / Table 虚拟化行** | 这些由 widget 内部按数据建行、不在组件树展开 | ⏳ Phase 2（未交付） |

**Repeater 行作用域**：Repeater 已把注入件的 `{{field}}` / `{{index}}` 逐行烘成字面值（`bake_component`）。
条件链折叠后落在委托模板里的 `hidden: {{表达式}}` 上，`bake_attr_value` 对 `key == "hidden"` 的
`Expression` 调 `bake_hidden_expression`：

- 用 `interp::ast_of` + `fields_of` 取表达式引用字段；
- **全部字段**都能被当前行 `item.get_value` 或 `index` 解出 ⇒ 用 `interp::eval` 按行求值 ⇒ 烘成
  `AttrValue::String("true"/"false")`，此后不再是绑定，交 `is_hidden_component` 直接消费；
- 有任一字段解不出（如条件引用视图字段）⇒ 原样保留 `Expression`，交视图级布局绑定兜底
  （与 `Interpolation` 未命中同口径）。

`gather_fields_node` 对 `key == "hidden"` 的 `Expression` 用 `interp::field_names` 把行字段计入**变更签名**，
否则该行字段翻转时 `already_built` 快路径会跳过重烘、把显隐停在旧值。求值口径与视图级完全同源
（同一个 `interp::eval`），此处只是把字段闭包换成「按行取值的 `resolve_token`」——**必须整条可解才烘**，
只解析出部分字段就烘会把未命中的视图字段当空值混进行作用域、产出错误显隐值。

## 6. 失败口径（绝不 panic、绝不整块消失）

| 场景 | 行为 |
|---|---|
| 孤立 `else-if`/`else`（无前导 `if`） | `warn` + 当普通件正常渲染（不隐藏） |
| `else` 之后再写 `if`/`else-if` | `warn` + 该支强制永隐 |
| 重复 `else` | `warn` + 仅第一条生效 |
| 条件值无法识别为表达式 | `warn` + 视为恒不成立（`false`） |
| 条件求值失败（语法错 / 未知字段 / 除零） | `warn_diag_once`（去重）+ 该 `hidden` 属性**保持原值不翻面**（M25·C2 定案 A 的属性级冻结），绝不 panic、绝不隐藏整页 |

求值失败的口径与 [binding_expression §9「失败保持原值」](binding_expression.md) **完全同源**：条件折叠产物
走的也是同一条 `hidden` 属性绑定通道，故失败时冻结的是**这一件的 `hidden` 值**（维持上一次成功求值的结果，
首帧失败则维持 `.ui` 里声明的原值），**不额外强制「视为 false 从而翻到别的支」**。由此：

- `&&` 短路（`show=false` 时 `show && (100 / denom >= 0)` 的除法根本不参与）⇒ 正常按条件显隐；
- `show=true` + `denom=0` 使除法失败 ⇒ 两支都停在各自上一次的 `hidden` 值，**可能出现「命中支仍可见」**
  （演示页 ⑤ 分区即此现场，属定案 A 的预期行为，不是缺陷）；
- 唯一「强制永隐」的来源仍是本节表格里的结构错序（`else` 之后再写 `if`/`else-if`、重复 `else`），
  那属**构建期折叠**判定、与运行期求值失败无关。

> **口径变更（2026-11-20 · M90 桌面腿第四轮拍板）**：本节原写「求值失败 ⇒ 该分支视为不命中（等同条件为假）」，
> 与实现（M25·C2 定案 A 的属性级冻结）相反。经拍板**以实现为准改文档**，不改实现——理由：为条件链单独引入
> 「链级三值口径」会让同一表达式在 `hidden` 通道与条件通道下得出不同结果，破坏「唯一求值出口」的定案。

## 7. 已知边界与不做

- **Badge 根上不生效**：`is_hidden_component` 对 `Badge` 的 `hidden` 有自有语义（只藏标记、恒返
  false）⇒ v-if 加在 `Badge` 根组件上不生效。一期登记为限制，不改 Badge 语义。
- **List / Tree / Table 虚拟化行**：由 widget 内部按数据建行、不在组件树展开 ⇒ 逐行条件求值需改其
  行构建处，独立列为 **Phase 2**（一期只交付视图字段 + Repeater 行作用域）。
- 不做 **v-show**（仅显不隐、`visible` 语义另议）；不做命名空间前缀；不做 `if`/`for` **语句块**
  （那是运行期块级装载，属 M27 `Loader` 语义）；不做条件里的赋值 / 副作用；不做依赖追踪 /
  响应式属性系统（M25 边界不变）。

> **与 M27 `Loader` 的区别**：本指令是**兄弟互斥分支折叠到 `hidden`**（编译/构建期语法糖、复用运行期
> 显隐通道）；M27 是**子树运行期装载 / 卸载**（净新增生命周期与泄漏判据）。二者复用同一求值出口
> `eval_binding_expr` 但语义正交，不合并。

## 8. catalog 与设计器无损性

- `catalog.rs` 的 `UNIVERSAL_ATTRS` 登记 `"if"` / `"else-if"` / `"else"` 三键，**由条件解析 pass 泛化消费**、
  不建工厂臂、不下发给组件 ⇒ 与 `stop-propagation` / `layer-dock` 同族，满足门禁⑭
  `every_universal_attr_has_a_consumption_point`（pass 即消费点）。`guess_kind` 把 `if` / `else-if` 归 `AttrKind::Bool`。
- **词法器零改动**：`if` / `else-if` / `else` 作为 `name: value` 的属性名被通用词法吞下
  （`else-if` 的连字符与 `min-width` 同类）；设计器无损 CST 按属性键原文捕获 ⇒ parse→serialize
  仍 diff-free。门禁 `d3_full_flow_roundtrip_is_lossless` 的取样清单已含 `conditional_branch.ui`。

## 9. 实现位置

- 折叠 pass：`huiyu-gui-core/src/ui/widget_factory.rs`
  （`transform_conditional_branches` / `transform_conditional_siblings` / `resolve_conditional_run` /
  `build_conditional_hidden` / `apply_branch_hidden` / `conditional_of` / `condition_text`）。
- 唯一接线点：`register_view_with_box` 顶部（`build_widgets_recursive` 与 `ViewInfo::new` 之前）。
- 行作用域烘值：`huiyu-gui-core/src/component/widget/repeater.rs`
  （`bake_attr_value` 的 `hidden` 表达式臂 + `bake_hidden_expression` + `gather_fields_node` 签名计入）。
- 求值出口：`huiyu-gui-ui/src/tree/interp.rs`（`eval` / `ast_of` / `fields_of` / `field_names`）。
- catalog：`huiyu-gui-core/src/catalog.rs`（`UNIVERSAL_ATTRS` + `guess_kind`）。
- 常驻测试：`widget_factory.rs` 的 transform 单测（分组 / 短路 / 容错 / `else` 链 / 幂等 / 行作用域）
  + `repeater.rs` 的 Phase 1 行作用域测 + `huiyu-gui-example` 的 `conditional_branch_view_is_registered_and_layout_root`
  + `huiyu-gui-designer` 的 `d3_full_flow_roundtrip_is_lossless`（含 `conditional_branch.ui`）。

---

## 相关

- [表达式绑定 bindingExpression](binding_expression.md)（求值出口、语法域、失败口径、`hidden` 布局通道）
- [容器 container](container.md)（`hidden` 的布局消费与级联截断口径）
- [重复器 repeater](repeater.md)（行作用域 `{{field}}` / `{{index}}` 烘值）
- 根 `ReadMe.md`：§5.2 表达式绑定、§5.2.1 条件分支指令
- 示例：`huiyu-gui-example` 的 `ac/conditional_branch`
