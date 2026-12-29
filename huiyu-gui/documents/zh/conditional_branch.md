# 条件分支组件 `Case` / `When` / `Else`

## 概述

`.ui` 里用 `Case` 容器 + `When` / `Else` 分支组件提供条件，即可写出一段**互斥条件分支**——
求值为真的**第一个** `When` 分支照常构建，其余分支整棵子树**不建件、不占位、不渲染、不响应事件**：

```qml
HLayout {
    Case {
        When { condition: {{mode == 0}} Label { text: "模式 A" } }
        When { condition: {{mode == 1}} Label { text: "模式 B" } }
        Else { Label { text: "其它模式" } }
    }
}
```

这是「给分支各算一个 `hidden` 标志」的**组件形式语法**，不是第二套显隐机制。框架在
`parse_layout` 解析期把 `Case` / `When` / `Else` 结构节点**脱糖**：摘掉结构节点、把条件合成
`hidden: {{表达式}}` 写回各分支子节点并平铺回原位（`huiyu_gui_ui::tree::case_when::fold_case_when`）。
命中语义完全交给运行期既有 `hidden` 通道（布局绑定 → `eval_binding_expr` → 重排 →
`is_hidden_component` 级联截断）。因此 **locate / build / render / 事件 / 交互零改动**，
也**不新写第二个求值器**——复用 [表达式绑定 bindingExpression](binding_expression.md) 的单一求值出口。

- 脱糖实现：`huiyu-gui-ui/src/tree/case_when.rs`（`fold_case_when` / `expand_case` / `combine_hidden_attr` / 诊断出口）。
  `combine_hidden_attr` 是「叠加 `hidden`」的唯一口径，core 侧 `WidgetFactory::combine_hidden_text`
  （Repeater 锚点显隐继承）同用它，兼容既有 `Interpolation` / `Template` / 字面 `hidden`。
- 行作用域烘值：`huiyu-gui-core/src/component/widget/repeater.rs`（`bake_hidden_expression`）。
- 求值出口：`huiyu-gui-ui/src/tree/interp.rs`（`eval` / `ast_of` / `fields_of` / `field_names`）。
- 可运行演示：示例应用 `ac/conditional_branch`（五个分区，源码见
  `huiyu-gui-example/src/view/conditional_branch.rs` + `assets/ui/ac/conditional_branch.ui`）。

---

## 1. 组件语法

| 组件 | 属性 | 语义 |
|---|---|---|
| `Case` | 无 | 条件分支容器，不占布局位；按声明顺序消费 `When` / `Else` 分支 |
| `When` | `condition: {{表达式}}` / `condition: {{字段}}` / `condition: true` / `condition: false` | 一条条件分支，可包含**多个子节点或整棵子树** |
| `Else` | 无 | 兜底分支；至多一条且必须位于最后 |

- 条件表达式的语法域、函数白名单、类型收敛、失败口径与 `{{}}` 绑定**完全同一套**（见
  [binding_expression.md](binding_expression.md) §2–§4、§9）；`When.condition` 在 catalog 中按
  `AttrKind::Interp` 归类，写法与 `hidden: {{...}}` 一致。
- `Else` 没有自身条件，脱糖时其可见性等价于「前面所有 `When` 都不命中」。
- 旧语法 `if:` / `else-if:` / `else:` 属性键已**移除**，统一以 `Case` / `When` / `Else` 组件书写。

## 2. 分支规则

1. **顺序求值、首次命中即锁定**：`Case` 内按声明顺序检查 `When.condition`；第一条为真的分支显示，
   其后所有 `When` 与 `Else` 隐藏。
2. **`Else` 必须居链尾**：`Else` 之后再出现 `When` ⇒ 强制永隐 + 诊断；出现第二条 `Else` ⇒
   仅第一条生效，其余永隐 + 诊断。
3. **全不命中且有 `Else`** ⇒ 走 `Else`；**无 `Else` 且全不命中** ⇒ 整条链所有分支都隐藏（正常语义，
   不是失败兜底）。
4. **分支内容可任意**：一个 `When` / `Else` 内可写多个兄弟、嵌套容器甚至另一个 `Case`；
   脱糖时把 `hidden` 叠到分支的**每个直接子节点**上，因此整棵子树级联隐藏。

## 3. 脱糖机制（解析期纯文本合成，运行期不预判）

脱糖发生在 `parse_layout` 构树后立即执行（所有入口——#[view]、解析缓存、动态片段、设计器——
共用同一出口），因此 `locate` 从一开始就拿到平铺后的普通组件树，`layout_results` 天然逐位对齐。
分支 `k` 折叠出的 `hidden` 表达式为：

```
When k（自身条件 Ck）： hidden = (C0) || (C1) || … || (C_{k-1}) || !(Ck)
Else（无自身条件）：     hidden = (C0) || (C1) || … || (C_{n-1})
```

即「前面任一已判定分支命中」或「本分支自身条件不成立」时隐藏自己。本 pass **纯文本合成**、
不预判真假——正因如此解析时**无需拿到模型初值**，命中判定完全交给运行期 `hidden` 通道实时求值。

> 分支子节点自身已有 `hidden` 时，脱糖按「原条件 || 分支条件」合并，不覆盖用户已有的显隐约束。

## 4. 反应式：字段变化如何触发重算

脱糖出的 `hidden: {{表达式}}` 因其属性名 `hidden` 属**布局类属性**（`is_layout_attr`），入登记阶段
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
脱糖后落在委托模板里的 `hidden: {{表达式}}` 上，`bake_attr_value` 对 `key == "hidden"` 的
`Expression` 调 `bake_hidden_expression`：

- 用 `interp::ast_of` + `fields_of` 取表达式引用字段；
- **全部字段**都能被当前行 `item.get_value` 或 `index` 解出 ⇒ 用 `interp::eval` 按行求值 ⇒ 烘成
  `AttrValue::String("true"/"false")`，此后不再是绑定，交 `is_hidden_component` 直接消费；
- 有任一字段解不出（如条件同时引用行字段与视图字段）⇒ **不做整条求值**，但先用
  `bake_expression_partial` 把能在本行解出的字段（及 `index`）就地烘成字面量，视图字段原样
  保留为 `Expression`，交视图级布局绑定兜底（与 `Interpolation` 未命中同口径）。若不烘行字段，
  视图级求值会因「未知字段」报错并冻结该 `hidden` 属性，分支永不随视图字段切换。

`gather_fields_node` 对 `key == "hidden"` 的 `Expression` 用 `interp::field_names` 把行字段计入**变更签名**，
否则该行字段翻转时 `already_built` 快路径会跳过重烘、把显隐停在旧值。求值口径与视图级完全同源
（同一个 `interp::eval`），此处只是把字段闭包换成「按行取值的 `resolve_token`」——**必须整条可解才烘**，
只解析出部分字段就烘会把未命中的视图字段当空值混进行作用域、产出错误显隐值。

## 6. 失败口径（绝不 panic、绝不整块消失）

| 场景 | 行为 |
|---|---|
| 游离 `When` / `Else`（不在 `Case` 内） | `warn` + 透明透传其子节点（不隐藏） |
| `Case` 内出现非 `When`/`Else` 子节点 | `warn` + 按无条件内容透传 |
| `Else` 之后再写 `When` | `warn` + 该支强制永隐 |
| 重复 `Else` | `warn` + 仅第一条生效 |
| `When` 缺少 `condition` 或取值无法识别为表达式 | `warn` + 视为恒不成立（`false`） |
| 条件求值失败（语法错 / 未知字段 / 除零） | `warn_diag_once`（去重）+ 该 `hidden` 属性**保持原值不翻面**（定案 A 的属性级冻结），绝不 panic、绝不隐藏整页 |

### 6.1 构建期诊断必须认得出是哪一段 `.ui`（`advice §4.2`）

上表前五行为构建期脱糖判定，诊断消息一律带**可读标识** `标签名(id: "...")`：`id` 缺失、或它的值是
`Interpolation`/`Expression`（运行期才定名）时退化为只报标签名，不做半吊子插值。刻意**不用**
`Component::id`，口径与容器侧的越界告警（[container §常见问题](container.md)）一致。

「`Else` 之后再写 `When`」与「重复 `Else`」这两行属**只可能是写错**的形态，统一走脱糖期诊断出口
`case_when::report_error`——折叠行为一字不改（仍置 `hidden: true`），只把「说什么 / 说到什么程度」
收到一处：

| 档 | 触发方式 | 行为 |
|---|---|---|
| 默认 | — | 只 `warn`，界面照常建（既有页面里可能已躺着一条无害的后置分支，为诊断把界面打崩不是框架该擅自做的取舍） |
| 严格 | 环境变量 `HYGUI_STRICT_DSL=1` | `warn` 后**构建期 panic**，消息前缀 `[HYGUI_STRICT_DSL]`，CI 可据此把这类写法挡在合入前 |

进程内切换用 `WidgetFactory::set_strict_dsl(true)` 或 `case_when::set_strict_dsl(true)`（委托同一
`TriKnob`、优先级高于环境变量）；单测即据此在无 env 的情况下断言严格档行为。

> 另外三行（游离 `When`/`Else`、`Case` 内非法子节点、条件值无法识别）**不在**严格档升级范围内：
> 前两者是「当普通组件透传」的中性兜底、后者与运行期求值失败同源，都不值得打断构建。

::: warning 后置分支的「永不显示」不看日志就容易漏
这两条非法形态**不会**让整块消失，只让写错的那一支静默永隐——表现与「条件恰好不成立」完全一样。
排查时先看有没有这两条 `warn`；新建/重构页面建议直接开 `HYGUI_STRICT_DSL=1` 跑一遍。
:::

求值失败的口径与 [binding_expression §9「失败保持原值」](binding_expression.md) **完全同源**：条件脱糖产物
走的也是同一条 `hidden` 属性绑定通道，故失败时冻结的是**这一件的 `hidden` 值**（维持上一次成功求值的结果，
首帧失败则维持 `.ui` 里声明的原值），**不额外强制「视为 false 从而翻到别的支」**。由此：

- `&&` 短路（`show=false` 时 `show && (100 / denom >= 0)` 的除法根本不参与）⇒ 正常按条件显隐；
- `show=true` + `denom=0` 使除法失败 ⇒ 两支都停在各自上一次的 `hidden` 值，**可能出现「命中支仍可见」**
  （演示页 ⑤ 分区即此现场，属定案 A 的预期行为，不是缺陷）；
- 唯一「强制永隐」的来源仍是本节表格里的结构错序（`Else` 之后再写 `When`、重复 `Else`），
  那属**构建期脱糖**判定、与运行期求值失败无关。

> **口径变更（2026-11-20 · 桌面侧第四轮拍板）**：本节原写「求值失败 ⇒ 该分支视为不命中（等同条件为假）」，
> 与实现（定案 A 的属性级冻结）相反。经拍板**以实现为准改文档**，不改实现——理由：为条件链单独引入
> 「链级三值口径」会让同一表达式在 `hidden` 通道与条件通道下得出不同结果，破坏「唯一求值出口」的定案。

## 7. 已知边界与不做

- **Badge 根上的 `hidden` 有自有语义**：`is_hidden_component` 对 `Badge` 恒返 false（只藏标记）⇒
  把 `Case` 分支内容设为 `Badge` 根时显隐截断不生效。一期登记为限制，不改 Badge 语义。
- **List / Tree / Table 虚拟化行**：由 widget 内部按数据建行、不在组件树展开 ⇒ 逐行条件求值需改其
  行构建处，独立列为 **Phase 2**（一期只交付视图字段 + Repeater 行作用域）。
- 不做 **v-show**（仅显不隐、`visible` 语义另议）；不做命名空间前缀；不做 `if`/`for` **语句块**
  （那是运行期块级装载，属 `Loader` 语义）；不做条件里的赋值 / 副作用；不做依赖追踪 /
  响应式属性系统（边界不变）。另外 `Include` 模板文本里的 `{{if ...}}` 是**编译期文本占位**，与本节
  运行期条件分支组件正交，保持不变。

> **与 `Loader` 的区别**：本组件是**分支条件脱糖到 `hidden`**（解析期语法糖、复用运行期显隐通道）；
> 后者是**子树运行期装载 / 卸载**（净新增生命周期与泄漏判据）。二者复用同一求值出口
> `eval_binding_expr` 但语义正交，不合并。

## 8. catalog 与设计器无损性

- `catalog.rs` 的 `RESERVED_TAGS` 登记 `"Case"` / `"When"` / `"Else"` 三个结构标签，
  `find_attrs` 的 `STRUCTURAL_ATTRS` 为 `Case`（无属性）、`When`（`condition`）、`Else`（无属性）；
  三者不建工厂臂、不下发给组件。`UNIVERSAL_ATTRS` 中旧的 `if` / `else-if` / `else` 三键已移除。
- **词法器零改动**：`Case` / `When` / `Else` 作为标签名被通用词法吞下，`condition: {{...}}` 走既有
  插值/表达式通道；设计器无损 CST 按原文捕获 ⇒ parse→serialize 仍 diff-free。门禁
  `d3_full_flow_roundtrip_is_lossless` 的取样清单已含 `conditional_branch.ui`。

## 9. 实现位置

- 脱糖与诊断：`huiyu-gui-ui/src/tree/case_when.rs`
  （`fold_case_when` / `expand_case` / `build_hidden` / `apply_hidden` / `component_label` /
  `report_error` / `set_strict_dsl`，旋钮 `STRICT_DSL_KNOB: TriKnob` 模块级 static）。
- 解析期接线：`huiyu-gui-ui/src/tree/tokenizer.rs::parse_layout_unchecked`（构树后立刻调用，
  覆盖所有入口；`parse_layout` / `try_parse_layout` 共用）。
- 行作用域烘值：`huiyu-gui-core/src/component/widget/repeater.rs`
  （`bake_attr_value` 的 `hidden` 表达式臂 + `bake_hidden_expression` + `gather_fields_node` 签名计入）。
- 求值出口：`huiyu-gui-ui/src/tree/interp.rs`（`eval` / `ast_of` / `fields_of` / `field_names`）。
- catalog：`huiyu-gui-core/src/catalog.rs`（`RESERVED_TAGS` + `STRUCTURAL_ATTRS`）。
- 常驻测试：`case_when.rs` 的 11 项脱糖单测 + `widget_factory.rs` 的
  `case_when_integration_tests`（解析期折叠与 `layout_results` 对齐、ScrollView `layout_bindings`
  分流、真实写回与 `is_hidden_component` 截断）+ `repeater.rs` 的 Phase 1 行作用域测 +
  `huiyu-gui-example` 的 `conditional_branch_view_is_registered_and_layout_root` +
  `huiyu-gui-designer` 的 `d3_full_flow_roundtrip_is_lossless`。

---

## 相关

- [表达式绑定 bindingExpression](binding_expression.md)（求值出口、语法域、失败口径、`hidden` 布局通道）
- [容器 container](container.md)（`hidden` 的布局消费与级联截断口径）
- [重复器 repeater](repeater.md)（行作用域 `{{field}}` / `{{index}}` 烘值）
- 根 `ReadMe.md`：§5.2 表达式绑定、§5.2.1 条件分支组件
- 示例：`huiyu-gui-example` 的 `ac/conditional_branch`
