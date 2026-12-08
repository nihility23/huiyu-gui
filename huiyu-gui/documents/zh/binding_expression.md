# 表达式绑定 `{{expr}}`

## 概述

`.ui` 属性值里的 `{{}}` 不再只能整段写一个字段名，可以写**表达式**：

```qml
Label { text: {{ok ? "状态正常" : "状态异常"}} }
VLayout { width: {{panel * ratio}} }          # 算术驱动布局
Label { text: `共 {{total}} 项 · 剩余 {{total - used}}` }   # 模板混排
VLayout { hidden: {{count == 0}} }             # 比较驱动显隐
```

求值器是**单向纯函数**（表达式 → 值）：无副作用、无赋值、无依赖追踪。实现落在
[`huiyu-gui-ui/src/tree/interp.rs`](../../../huiyu-gui-ui/src/tree/interp.rs)（子词法器 + 递归下降
解析 + 求值 + `render_template`），**零新依赖**（不引 pest/nom：语法封闭，引库的收益抵不过 wasm
体积与四端一致性代价）。

- 唯一下发出口：`WidgetFactory::eval_binding_expr`（`huiyu-gui-core/src/ui/widget_factory.rs`）。
- 可运行演示：示例应用 `ac/binding_expression`（四条通道 + 语法域逐条可见，源码见
  `huiyu-gui-example/src/view/binding_expression.rs`）。
- 语法总览与收尾口径的仓库级说明见根 `ReadMe.md` §5.2、§6.12.4。

---

## 1. 三种绑定形态，同一条求值出口

| DSL 写法 | 词法产物 | 绑定表 expr 列 | 求值与失败口径 |
|---|---|---|---|
| `text: {{name}}`（**纯字段名**） | `AttrValue::Interpolation` | `name` | 直接 `get_field("name")`；缺字段 ⇒ **空串**、**不出诊断**（与历史逐字节一致） |
| `text: {{ok ? "a" : "b"}}`（**表达式**） | `AttrValue::Expression` | `{{ok ? "a" : "b"}}`（入表时包回花括号） | 解析 + 求值；任何失败 ⇒ 去重诊断 + **属性保持原值** |
| `` text: `共 {{total}} 项 · 剩余 {{total - used}}` ``（**模板**） | `AttrValue::Template` | 反引号整段原文 | `render_template` 逐标记求值，静态文本原样保留 |

三条判据：

- **表达式内不得出现 `}` 字符**（`{{` 的匹配规则即 `\{\{[^{}]*\}\}`），语法边界一期写死。
- 主词法器把 `{{...}}` **整段原文**吞下，内部运算符不再交给主词法 ⇒ `* / ( ) ,` 之类写法不会再
  触达历史那条 `Unexpected character in UI file` 的 panic 臂。
- 双引号 / 单引号**字符串字面量内部**的 `{{}}` 是普通文本，不会被识别为标记；不成对的 `{{` 原样
  输出一个 `{`，不越界。

### 1.1 引号即语义：双引号 = 字面量

同一段 `{{field}}`，换个引号就换一条通道，**没有第三种**：

| 写法 | 词法产物 | 结果 |
|---|---|---|
| `text: {{name}}` | `AttrValue::Interpolation` | 登记绑定，随字段刷新 |
| `` text: `共 {{n}} 条` `` | `AttrValue::Template` | 登记模板，逐标记替换 |
| `text: "{{name}}"` | `AttrValue::String` | **字面量**：不登记、不替换，原样画上屏 |

硬约束（写页面必须守）：**会变文案的属性一律用反引号模板或裸 `{{}}`；双引号只用于真正的静态字面量。**

改造前第三种是**全程静默**的——`warn_lex_once` 只管「无法识别的字符」，双引号里的 `{{` 是合法字符串内容，
既不报错也不告警，只把 `{{summary}}` 画到界面上，极易被误判成「这个字段没绑上」。改造后，
`tokenizer::warn_quoted_interp` 在解析属性时给一条**进程级去重** `warn`（`huiyu-gui-ui/src/tree/tokenizer.rs`）：

- 只告警、**不改字面量语义**（把双引号一并接进插值分流会推翻既有页面的静态文本口径，风险远大于收益）；
- 去重键 = 「属性名 + 截断后的内容」⇒ 不同属性、不同内容各自独立，同一写法只报一条；
- **两类合法写法仍会命中本告警，可自行忽略**：① `Table` / `List` / `Tree` / `Repeater` 的**行模板**
  （`{{icon}}`、「第 `{{index}}` 项」这类占位符由组件自己的 `resolve_template*` 按行数据展开，
  见 [table](table.md)、[list](list.md)、[repeater](repeater.md)）；② 有意展示花括号的**说明文字**
  （如演示页里那句 `options: {{cascade_data}}`）；
- 钉住的门禁：`quoted_interpolation_keeps_literal_but_warns_once`（语义不动 + 去重）、
  `proper_binding_forms_do_not_trigger_quoted_interp_warning`（两个正确通道不误报）。

## 2. 语法域（一期定死，不留开放清单）

| 类别 | 支持 |
|---|---|
| 字面量 | 数字（f64，`123` / `1.5`；**不支持**指数与单位后缀）、单双引号字符串、`true` / `false` |
| 标识符 | 视图 `pub` 字段名，词法类 `[A-Za-z_][A-Za-z0-9_]*` |
| 一元 | `-`（取负，仅数值）、`!`（逻辑非，走真值判定） |
| 二元 | `+ - * / %`、比较 `< <= > >= == !=`、逻辑 `&& \|\|`（**短路**） |
| 三元 | `条件 ? 真值支 : 假值支`，可嵌套；括号内可嵌套（`a ? b : (c ? d : e)`） |
| 括号 | `( )` 分组 |
| 函数 | 白名单调用（见 §4） |

优先级为常规顺序：`\|\|` < `&&` < 比较 < `+ -` < `* / %` < 一元 < 三元。

两个容易踩的点：

- `-` 一律按**减法**解释（`{{w-20}}` 是减法，而不是改造前那个「整体当字段名 ⇒ 静默空值」）。
- 表达式内部 `,` 是**实参分隔符**，不继承主词法把 `, ;` 当属性分隔符的 skip 表。

## 3. 类型收敛：字段值恒按「文本」承载

`{{}}` 拿到的字段值**就是** `View::get_field` 的字符串（宏对非 `String` 字段生成
`to_string()`），数值化只在运算符需要时按需尝试 `trim().parse::<f64>()`。由此：

| 字段 | 文本 | 能否参与算术 |
|---|---|---|
| `panel: i32 = 560` | `"560"` | ✅ |
| `ratio: f64 = 0.6` | `"0.6"` | ✅ |
| `ok: bool = true` | `"true"` | ❌ 数值化失败，但✅可作三元/逻辑条件 |
| `width_text: String = "220px"` | `"220px"` | ❌ 出诊断「运算符 `*` 两侧需为数值」 |

> **算术操作数字段请用 `i32` / `f64` 等数值类型**，不要往 `String` 里塞带单位的尺寸。

其余收敛口径：

- `+`：**两侧都可转数** ⇒ 数值加；否则**退化为文本拼接**（`{{"已用" + used}}` ⇒ `"已用6"`）。
- `- * / %` 与 `< <= > >=`：两侧**必须**数值，否则诊断。
- `==` / `!=`：数值优先，否则**文本比较**（`{{name == "abc"}}`、`{{flag == "true"}}` 都成立）。
- 真值判定：布尔原值 ⇒ 数值 `!= 0` ⇒ 文本 `true` / `false`（其它非空文本为真）⇒ 其余为真。
  同一判据也供**以布尔语义消费绑定结果**的出口复用（`interp::truth_of_text` 的
  `rail-visible`）——「数值 0 为假」这一档在那里不是可选项：行数文本 `"0"` 非空，按纯文本判真
  就成了「空表也显示常驻层」。
- 结果按文本下发，数值文本化不带 `.0` 尾巴（`336.0` ⇒ `"336"`），故布局属性能直接拿到纯数字。
- **绝不下传 NaN / inf**：除零、取模零、溢出 ⇒ 诊断（NaN 进布局计算会污染整页，与 Slider
  「勿用 NaN 作哨兵」是同一条教训）。

## 4. 函数白名单（定长表，未知名 ⇒ 诊断）

`min max abs clamp round floor ceil sgn len upper lower trim fmt tr tr_fmt`

| 函数 | 实参个数 | 语义 |
|---|---|---|
| `min` / `max` | ≥ 1（变长） | 取最小 / 最大 |
| `abs` / `round` / `floor` / `ceil` | 1 | 常规取整与绝对值 |
| `sgn` | 1 | 符号；**`sgn(0) = 0`**（IEEE `signum` 对 ±0 返 ±1，与直觉不符 ⇒ 显式归 0） |
| `clamp` | 3 | `clamp(v, lo, hi)`；`lo > hi` ⇒ 诊断 |
| `len` | 1 | **按字符计**（`chars().count()`，中文算 1）；`len("") = 0` |
| `upper` / `lower` / `trim` | 1 | 文本大小写与去空白 |
| `fmt` | 2 | `fmt(v, 小数位)` ⇒ 定小数位文本；位数需在 `0..=20` |
| `tr` | 1 | `tr(源串)` ⇒ 按当前 locale 查译表；未命中**回退源串本身**（Qt 风「源串即 key」，详见 [i18n](i18n.md)） |
| `tr_fmt` | ≥ 2（变长） | `tr_fmt(源串, a, b…)` ⇒ 先译 key，再把译文自带的 `{0}`/`{1}`… 占位符按实参依次填入 |

- 实参个数不符、未知函数名都会出诊断（诊断文本里附上白名单全表）。
- **不做动态注册**。`fmt` 一期不支持花括号占位模板形态（与「表达式内禁 `}`」是同一条约束的两面）。
- ⚠ `tr_fmt` 的 `{0}`/`{1}` 占位符**写在语言包译文里**、不能出现在 `{{…}}` 表达式中（子词法器禁止标记内出现 `}`）：
  DSL 侧只写 `{{tr_fmt("已选中 {0} 项", count)}}` 的 **key**，占位符属于 catalog（见 [i18n](i18n.md)）。

## 5. 两条下发通道：布局属性 vs 普通属性

`{{}}` 表达式的值走哪条通道由**属性名**决定（`WidgetFactory::is_layout_attr`）：

| 通道 | 属性名 | 链路 |
|---|---|---|
| **布局通道** `layout_bindings` | `width` `height` `x` `y` `weight` `min_width` `min_height` `max_width` `max_height` `padding` `padding_left/right/top/bottom` `margin` `margin_left/right/top/bottom` `space` `gap` **`hidden`** | 求值 ⇒ `parse_layout_value` ⇒ 写回组件属性树 ⇒ 重跑 locate ⇒ 复用 resize 的整树重建管线（**保留**滚动位置 / 焦点 / Tab / Tree 展开态） |
| **属性通道** `attr_bindings` | 其余全部 | 求值 ⇒ `set_widget_attr`（有 `attr_value_memo` 同值短路） |

`parse_layout_value` 的识别口径：`match_parent` / `wrap_content` / 带单位数值（`px` `hx` `dp` `pt`
`xh`）/ `weight` 归整型权重；**裸数字按 px 消费**（与写 `240px` 走同一条解析路径，不新造第二套）；
识别不了的一律保留为字符串，交回 locate 的内容尺寸兜底。

> ⚠ **运行期显隐请写 `hidden`**。`hidden` 在布局属性表内，命中即整棵子树**不建件、不占位**；
> `visible` **不在**该表内，运行期只有 `FloatLayout` / `SpeedDial` / `Scene3D` 三类宿主消费它
> ⇒ 普通 `Label` / `Button` 上写 `visible: {{count > 0}}` 不会有可见变化（历史遗留，后来才统一）。

> 💡 **兄弟互斥显隐另有 `if` / `else-if` / `else` 语法糖**：它把一条条件链折叠成各分支的
> `hidden: {{表达式}}`、复用上面这条布局通道，命中语义完全同源（不新写第二个求值器）。
> 见 [条件分支指令 conditionalBranch](conditional_branch.md)。

## 6. 作用域：`{{}}` 与 `$field` 互不污染（一期写死）

| 语法 | 作用域 | 用在哪 |
|---|---|---|
| `{{expr}}` | **视图字段**（`#[view]` 结构体的 `pub` 字段） | 任意组件属性 |
| `$field` / `$index` | 当前**行数据项** | List / Tree / Table / Repeater 的行模板 |

- 表达式里写 `$` / `@` 前缀**不参与求值**：`{{len($items)}}` ⇒ 诊断「未知字段 `$items`（表达式只看
  视图字段；`$field` 行模板作用域不参与）」。二者一期都不向对方的作用域打通。
- 结论：**行内要按行算值，一期只能在 Rust 侧算好放进字段**（或改用整页字段绑定）。这条边界是为了
  避开设计器文档记录的 `$`/`{{}}` 混用坑，而不是能力缺失的托辞。

## 7. 容器内嵌件同样生效（四处登记点）

绑定登记点共四处，`AttrValue::Expression` **四处都接**（漏一处即该类容器内静默无绑定）：

1. `build_widgets_recursive`（主递归，绝大多数组件）；
2. `register_scrollview_inner_bindings`（`ScrollView` 内容由其内部创建、不进主表）；
3. `register_dialog_inner_bindings`（`Dialog` / `Drawer` / `FloatLayout` / `Splitter` / `TabPage` 内容区）；
4. `register_badge_inner_bindings`（`Badge` 内嵌件）。

示例 `ac/binding_expression` 对**三处内嵌件各钉一枚实机钉子**：底部 ScrollView 区（内层 `Label` 的
`text` 与 `color` 都由表达式驱动）、顶部内嵌件通道条（`Badge` 内层 `Label` 的三元 `text` / `color`）、
以及页尾 `Dialog` 里那句反引号模板（混三个表达式标记，经宿主 `set_inner_widget_attr` 穿透）。

**内层三处的通道差异**（写页面时容易踩，故此处定死口径）：

| 登记点 | 布局类属性（`width` / `hidden` / …）的 `{{}}` | 说明 |
|---|---|---|
| `register_scrollview_inner_bindings` | 分流进 `layout_bindings` | 与主递归同口径，条件分支折叠出的 `hidden` 落在 ScrollView 内也能被 locate 消费 |
| `register_dialog_inner_bindings` | **不入表**（无该通道） | 宿主自己排版内容子件 ⇒ 内层写 `width: {{…}}` 不生效，要动态布局请放外层或改用 ScrollView |
| `register_badge_inner_bindings` | 不做分流，按普通属性入 `attr_bindings` | Badge 的 `hidden` 另有自有语义（只隐藏徽标标记），本就没有布局绑定需求 |

三处的登记结果由常驻无头门禁钉住：`badge_inner_expression_binding_is_collected`、
`dialog_inner_expression_binding_is_collected`（`huiyu-gui-core` 的 `inner_container_binding_tests`），
ScrollView 一处由 `tab_inner_binding_tests` 同范式的既有用例与演示页 `contains` 断言共同覆盖。

## 8. 数据源绑定不接受表达式

`options:` / `data:` / `model` 要的是**字段名**（`sync_view_data` 靠它反查行集），而一期表达式只
产出标量文本 ⇒ 这三处**不登记**表达式，但会出**定向诊断**而不是静默丢弃：

```
`data` 需要数据源字段名，表达式一期只产出标量文本，不能当行集用
```

要按条件筛过的行集，请在 Rust 侧准备好字段再 `data: {{filtered}}`。

## 9. 诊断与失败口径（绝不 panic）

| 场景 | 行为 |
|---|---|
| 纯字段名缺失（`{{noSuch}}`） | **空串**（历史口径），不出诊断 |
| 语法错（`{{a +}}`）/ 解析期畸形写法 | 容错臂出诊断，**不 panic**、不阻断整页解析 |
| 未知字段 / 未知函数 / 实参个数不符 | 诊断 + 该属性**保持原值** |
| 除零 / 取模零 / 结果非有限 | 诊断 + 保持原值，**绝不下传 NaN** |
| `clamp` 下界 > 上界 | 诊断 + 保持原值 |
| 模板里某个标记失败 | **整句保持原值**（属性级冻结，见下），只回传**首条**诊断 |
| 同一表达式同一偏移反复失败 | 进程级**去重**，`warn` 只打一条（绑定重放每轮回调都跑，不去重即刷屏） |

> ⚠ **唯一一处把「纯字段缺值」判成失败的例外**：`Window` 根的
> `rail-visible: {{表达式}}` 拿结果不是去显示、而是去折成布尔 ⇒ 空串 = 「隐藏」。字段名写错若沿用
> 空串口径，后果从「显示不出」升级成「界面莫名其妙少了一条导航」，故那条出口对**既不可读为标量字段、
> 也不在集合字段名单里**的引用一律视为失败：保持上一轮显隐态 + 去重告警。口径见
> [Container · 常驻层显隐绑定](container.md)。

模板的诊断偏移会**换算回整串坐标**，便于编辑器与日志定位；`offset` 是字节偏移。

**降级粒度 = 属性级冻结**（一期定案）：解释器层的 `render_template` 只负责**合成**——失败的标记在
返回串里出空串并回报诊断；**下发**侧（`WidgetFactory::eval_binding_expr`）只要拿到诊断就让整个属性
保持原值，**绝不下发带空洞的半旧文本**。宁可整串旧，不给用户看半截，因为带洞文本会直接被读成错数据。
安全性优先于「其余标记照常刷新」的观感。钉住这条粒度的常驻门禁是
`template_eval_failure_freezes_the_whole_attribute`（判据 5 只比两条函数的**终值**、比不出粒度）。

失败一律「保持原值」而不是写空串/0 进布局——这是本能力唯一的失败兜底原则，也是既有页面
（写错字段名时属性不动）行为不变的原因。

## 10. 值怎么上屏：字段级最小回灌

改完模型字段后，回调收尾分三段执行（完整分档表见
[widget_factory.md · §8](widget_factory.md)，仓库级说明见 `ReadMe.md` §6.12.4）：

| 段 | 入口 | 最小化判据 |
|---|---|---|
| ① 标量绑定重放 | `apply_attr_bindings_min` | 按**字段值快照**只推「确实变过」的字段；未变字段其绑定整条跳过 |
| ② 布局重排 | `apply_layout_bindings_gated` | 复用 ① 算出的「有无布局绑定字段变化」作前置门；无变化 ⇒ 连 DSL 树克隆都省 |
| ③ 行数据回灌 | `sync_view_data` / `sync_view_data_for` | 按事件档位 + 视图**脏集**折成 Skip / Only / Full 三档 |

要点与边界：

- 首轮没有快照 ⇒ 全部推一次，因此**最小重放与全量重放的首帧终值严格相等**（判据 5 的主门禁）。
  快照里「键不存在」= 没观测过 ⇒ 必推；「键存在且值为 `None`」= 视图没这个字段 ⇒ 也是有效观测。
- **已知语义差异**：外部代码直接 `set_widget_attr` 覆盖了某个绑定属性后，若绑定字段本身没再变，
  下一轮回调**不会**把它「纠正回」模型值。省下的正是这笔纯浪费的下发；要强制纠正请走
  `request_data_sync` / `update_region`，或让页面经历一次 resize / 热重载的整树重建——全量重放只留在
  这几条入口上（视图注册、建窗注册、`UpdateRegion`、`SyncViewData` 四处 `apply_attr_bindings`，
  外加整树重建内的内联逐条重放）。
- **重放避让「焦点内正在编辑的文本框」**（`advice §7.2`）：三条下发通道（全量 `apply_attr_bindings`、
  回调收尾的 `apply_attr_bindings_min`、整树重建后的属性回灌）都套了同一个 `AttrReplayScope`；
  `Input` / `TextArea` 在该作用域内对「聚焦且自上次被接受的推入后又改过文本」的框跳过 `value` / `text`
  覆盖（光标也不弹到末尾），免得陈旧模型值抹掉用户刚打的字。作用域外一律照旧覆盖——应用侧显式
  `set_widget_attr` 仍是那条要强制归一时的逃生通道；整条护栏可用 `HYGUI_INPUT_EDIT_GUARD=0` 退回旧剖面。
  反方向「框 → 模型」的键入回写若被渲染让路挡掉，快照会记入待补做表、下一轮回调拿到视图锁时
  **无条件补做一次**（`advice §7.1`），不再依赖「等下一次键入」。应用侧口径见
  [Input 输入框](input.md) 的「绑定回写的两条框架保证」。
- `mark_dirty`（配合 ③）是**回灌节流 / 补漏工具，不是响应式属性系统**：漏标只是「这一轮不回灌」，
  多标只是「多回灌一条」，都不构成一致性契约，与 QML 的 property change 通知不等价。
  框架宏视图已对集合类字段做 `(len, 首行键)` 指纹**自动标脏**（赋值即脏），
  本方法退化为可选手段：显式标脏恒与自动脏取并集，且只有显式标脏才能打开
  「无脏字段 ⇒ 整轮跳过」这一档（自动标脏**永不**产生跳过）。
- ③ 的节流入口是**惰性 opt-in** + **指纹自动并档**：宏视图除非曾对**集合类字段**
  （`Vec<T>` 绑定字段）调过 `mark_dirty`，否则 `dirty_fields()` 只接受自动脏集。即：只改
  `self.rows = …` 而不登记，画面**照旧会跟上**（早期版本在这里会静默停在旧行集）；自动脏集要
  升格为按集回灌，前提是**视图内所有数据绑定字段都能被指纹判定**——存在名单外的绑定字段
  （如非 `Vec` 的数据通道字段）时一律退回 `None` ⇒ 全量，正确性优先于节流。
- 高频事件（`Scroll` / `Wheel` / `MouseMove` / `MouseDrag` / `Input`）后**不做**行数据回灌
  （定案，本期未动）；但 ①② 对所有事件一律执行。
- 回调里 `await` 这些服务 = 转投消息、**下帧生效**，不会自锁（`apply_attr_bindings_min` 是第四个
  需要降级的入口）。
- 读数：`HYGUI_PERF=1` 下 `perf|callback` 分列 `attr=` / `layout=` / `sync=` 与
  `replay_calls=` / `replay_skipped=`；`HYGUI_SYNC_STRICT=1` 把 ③ 退回「低频一律全量」（回归对照）。
- 对照开关（取证用，不改终值只改成本）：`HYGUI_REPLAY_STRICT=1` 把 ①② 退回改造前的**全量**剖面
  （与 ③ 的 `HYGUI_SYNC_STRICT` 配对），同一 exe 交叉跑两档即可量化降幅；两档的**首帧与逐轮终值严格相等**
  由门禁 `strict_replay_stage_matches_min_replay_end_state` 钉住。

## 11. 一期不做清单

`a.b` 嵌套路径、`arr[0]` 索引、方法调用、`parent.*` / 按 id 引用、`if` / `for` 语句块、
赋值型双向绑定语法、嵌入 JS / Rhai 等脚本引擎、响应式属性系统与 property change 通知、
`$field` 与 `{{}}` 作用域的统一、设计器侧表达式高亮 / 补全 / 类型检查。

> **本清单两项已被条件分支指令部分覆盖**（见 [conditional_branch.md](conditional_branch.md)）：
> ① 「`$field` 与 `{{}}` 作用域统一」——**Repeater 行模板**里的 `if` / `else-if` / `else` 现可按**当前行字段**
> 求值显隐（Phase 1），但 List / Tree / Table 的**虚拟化行**行作用域仍归 Phase 2、未打通；
> ② 「`if` / `for` 语句块」——兄弟互斥的 `if` / `else-if` / `else` **显隐语法糖**已交付（折叠到 `hidden`），
> 但**运行期块级装载 / 卸载**（QML `Loader` 语义）仍未做。

> 表达式保持「单向、纯函数、只看视图字段」这三条，后续能力（`when:`、`Loader`
> 条件装载、虚拟化条件）**必须复用同一个求值出口**，不得另写第二个求值器。
> 条件分支指令正是这条铁律的落地样本：它复用 `eval_binding_expr` → `interp::eval`，不新增求值器。

## 12. 设计器侧

- 无损 CST 把 `{{...}}` 按 `TokKind::Interp` **整段原文**捕获（内部不再拆 token），故
  `parse → serialize` 对含运算符 / 引号 / 逗号 / `%` 的表达式同样逐字节还原。
  门禁 `d3_full_flow_roundtrip_is_lossless` 的取样清单已含 `binding_expression.ui` 与
  `conditional_branch.ui`（后者的 `if:` / `else-if:` / `else:` 属性键与 `min-width` 同类被逐字节还原）。
- 属性面板对表达式按 `AttrKind::Interp` 渲普通文本框即可，无需新增控件形态。

---

## 相关

- [条件分支指令 conditionalBranch](conditional_branch.md)（`if` / `else-if` / `else` 折叠到 `hidden` 的兄弟互斥显隐）
- [组件工厂 widget_factory](widget_factory.md)（绑定同步门面与收尾分档表）
- [容器 container](container.md)（`hidden` 的布局消费口径）
- 根 `ReadMe.md`：§5.2 表达式绑定、§6.12.4 渲染让路与补投
- 示例：`huiyu-gui-example` 的 `ac/binding_expression`
