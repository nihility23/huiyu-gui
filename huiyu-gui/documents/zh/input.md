# Input 输入框

## 概述

输入框（Input）用于通过鼠标或键盘输入内容，是最基础的表单域包装。支持占位提示、前后缀图标、一键清空、密码模式等能力。

## 代码演示

### 基础用法

```qml
Input {
    width: 200px
    height: 36px
    font-size: 14px
    placeholder: "Input placeholder"
    @change: "on_input_change"
}
```

```rust
#[callback]
async fn on_input_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input changed: {}", text);
}
```

### 带图标的前后缀

`prefix-icon` / `suffix-icon` 接受图片资源路径（URL 值）。

```qml
Input {
    width: 240px
    height: 36px
    placeholder: "Search"
    prefix-icon: "assets/image/b.png"
    prefix-icon-width: 16px
    prefix-icon-height: 16px
}
```

### 清空与密码输入

```qml
Input {
    width: 240px
    placeholder: "Password"
    password: true            # 密码框：内容以圆点遮罩
    show-password-icon: true  # 右侧显示「眼睛」切换按钮，点击在明文/圆点间切换
    clearable: true           # 有内容时悬停显示一键清空
    maxlength: 20
}
```

密码模式由三个相互解耦的属性控制：

- `password`：是否为密码框（内容默认以圆点遮罩）。
- `show-password`：**是否以明文呈现**（`true`=直接显示明文，`false`=圆点遮罩）；它同时是用户点击眼睛按钮后的实际切换态的**初始值**。
- `show-password-icon`：**是否在右侧显示「眼睛」切换按钮**。不设则无按钮，密码态由 `show-password` 静态决定。

```qml
# 直接以明文呈现、无切换按钮
Input { placeholder: "Password" password: true show-password: true }
```

### 自定义眼睛图标

`show-password-icon: true` 显示切换按钮时，明文态与密文态的图标可分别用字形（文本 / emoji）自定义；不设置则回退内置的程序化眼睛（密文态自带斜杠）。

```qml
Input {
    placeholder: "Password"
    password: true
    show-password-icon: true
    password-hidden-icon: "👁"   # 密文态（当前遮罩）显示的图标
    password-visible-icon: "🙈"  # 明文态（当前可见）显示的图标
}
```

### 只读与禁用

```qml
Input { value: "Readonly content"  readonly: true }
Input { value: "Disabled content"   disabled: true }
```

### 受控值绑定（双向数据）

`value` 可直接绑定模型字段 `{{text}}`：每次事件派发后框架重放绑定，把最新值刷回输入框；适合搜索框、表单回显等场景。

```qml
Input {
    value: {{keyword}}
    clearable: true
    @input: "on_search"
}
```

```rust
#[callback]
async fn on_search(&mut self, event: &Event) {
    // 实时取当前文本（@input 每键都触发）
    self.keyword = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
}
```

### 绑定回写的三条框架保证（自动，无需应用侧快照）

受控绑定有两条方向：**模型 → 框**（每轮回调收尾重放 `{{}}`，最终落到 `Input::set_attr`）与**框 → 模型**（键入路径上的 `sync_bindings_to_view`）。两条都走「让路版」取锁——渲染每帧用 `try_lock`，回调在途就跳一帧，绝不阻塞画面——因而各有一处需要收口的边界，框架已补齐：

**① 让路的回写必被补做**
「框 → 模型」那一步若因锁被占而让路，旧口径是「等下一次键入自然补上」。可用户**打完字就不再打**时，模型会永久停在旧值，下一轮「模型 → 框」的重放还会把旧值盖回框里。现在让路前取到的全量快照会记入该视图的待补做表，下一次回调拿到视图锁的那一刻**无条件补做一次**，且排在回调体之前（`@input` 因此读到的是用户已经打进框里的值）；回写成功即作废条目，视图 `unregister` 时条目随之回收。没有任何输入改动的页面不受影响——常态路径只多一次原子读。

**② 焦点内正在编辑的框不被重放盖回**
`Input` 内部记一个 `editing` 闩：**聚焦**且**自上一次被接受的文本推入后有过键入 / 删除 / 清空**才为真。绑定重放遇到「焦点内且脏」的框会跳过 `value` 覆盖，光标也不会被弹到末尾；该框**重新获焦**、或某次推入被接受，闩才复位。失焦**不**清闩——闩位还兼着下一条「框内文本归用户所有」的语义。应用侧由此不必再为每个输入框各写一遍「上次同步值」快照。该护栏恒开（原 `HYGUI_INPUT_EDIT_GUARD` 环境变量已固化删除，仅保留进程内旁路）。

**③ 送到与反写各有边界**

- **拒收不算送达**：最小重放用「字段求值快照」跳过同值重推，而快照的语义必须是「这段值确实已被控件接受」。②的护栏会拒收推入——若拒收仍记作已送达，之后模型再改回同值就整条跳过，框内会**永久**停在旧文本（现场形态：同一回调里 `{{status}}` 的 Label 已刷新，而 `{{meeting_id}}` 的 Input 仍是旧值）。现在被拒收的推入**不计送达**：该字段快照立即失效，下一轮重放照常重试。
- **未编辑的框不反写**：`sync_bindings_to_view` 在每次键入 / 松键 / 点击派发前都会跑，若**所有** `Input` 都无条件交出全文，一个从没被点过的陈旧框会把模型反盖回旧值，恰好抵消刚送进去的新值。故只有 `editing` 闩为真（用户真的改过）的框才参与反写；未编辑框里那份文本本就是模型的回显，没有新信息可写。

```rust
// 只读查询当前编辑态（不标脏、不逼出重绘）
let editing = global_api::peek_widget_by_id::<Input, _, _>("nick", |i| i.is_editing());
```

三道逃生阀，命中任一条即照旧覆盖（行为与改动前逐字一致）：

- 不在 `{{}}` 重放作用域内 —— 应用侧显式 `set_widget_attr(id, "value", ..)` 永远强制落框；
- 框未聚焦，或聚焦后尚未改过内容；
- 进程内旁路 `WidgetFactory::set_input_edit_guard(false)`（原 `HYGUI_INPUT_EDIT_GUARD=0` 环境变量已固化删除）。

::: warning 已知取舍
`@input` 回调里「格式化后写回模型」（过滤非法字符、大小写归一、超长截断等）在框**保持聚焦**期间不会落回框内，要等失焦或下一次被接受的推入才生效。需要即时回显请在回调里显式调 `set_widget_attr`（走重放作用域之外，必然落笔）。多行 `TextArea` 的 `text` 同口径，见 [Textarea 文本域](textarea.md)。
:::

## Input Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placeholder | 占位提示文本 | string | — | — |
| value | 输入框初始内容 | string | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| prefix-icon | 前缀图标（图片路径） | url | — | — |
| prefix-icon-width / prefix-icon-height | 前缀图标尺寸 | number (px) | — | — |
| suffix-icon | 后缀图标（图片路径） | url | — | — |
| suffix-icon-width / suffix-icon-height | 后缀图标尺寸 | number (px) | — | — |
| clearable | 是否显示一键清空按钮 | boolean | true / false | false |
| readonly | 是否只读 | boolean | true / false | false |
| disabled | 是否禁用 | boolean | true / false | false |
| password | 是否密码模式（内容以圆点遮罩） | boolean | true / false | false |
| show-password | 是否以明文呈现（初始态；点眼睛按钮可切换） | boolean | true / false | false |
| show-password-icon | 是否显示右侧「眼睛」切换按钮 | boolean | true / false | false |
| password-hidden-icon | 密文态自定义图标字形（文本/emoji），未设回退内置眼睛 | string | — | — |
| password-visible-icon | 明文态自定义图标字形（文本/emoji），未设回退内置眼睛 | string | — | — |
| maxlength / minlength | 内容长度限制 | number | — | — |
| background-color | 输入框背景色 | string | 颜色值 | 主题色 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| placeholder-font-color | 占位符文字颜色 | string | 颜色值 | 主题色 |
| placeholder-font-size | 占位符字号 | number (px) | — | 同 font-size |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| :hover 块 | 悬停态样式（background-color / border-color） | — | 颜色值 | 主题色 |

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

## Input Events

`Input` 实际派发以下 10 种事件（对照源码 `WidgetRegistry` 的事件发射逻辑）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 每次点击输入框**主体区域**时触发；已聚焦时再次点击也会触发。步进、清除、密码显隐等专用子区域不触发 | 无 value；`event.widget_id` 为组件 ID |
| @focus | 点击输入框使其获得焦点，且此前**未**聚焦时 | 无 value；`event.widget_id` 为组件 ID |
| @blur | 输入框失去焦点时（点击到别处、被浮层拦截等） | 无 value |
| @keydown | 聚焦时**任意键按下**都触发（与文本是否改变无关，一次按键只触发一次） | `event.value` = 按键名，含组合键前缀（如 `"a"`/`"Enter"`/`"Ctrl+c"`/`"Shift+ArrowUp"`） |
| @keyup | 聚焦时**任意键松开**触发 | `event.value` = 按键名（与 @keydown 同构的组合编码） |
| @input | 每次文本改变时（键入字符、退格/删除/方向键/Home/End 等编辑键、IME 上屏） | `event.value` = 当前文本 |
| @change | **失去焦点时**，若内容相对聚焦时发生了变化才触发（Element 语义） | `event.value` = 当前文本 |
| @confirm | 聚焦时按下**回车键**（单行提交，不插入换行、不改变文本） | `event.value` = 当前文本 |
| @clear | 点击 `clearable` 清除按钮清空内容时 | 无 value（文本已被清空） |
| @select | 鼠标在输入框内拖选文字并松开、产生选区时 | `event.value` = 被选中的文本 |

```qml
Input {
    placeholder: "Type here"
    clearable: true
    @click: "on_input_click"
    @focus: "on_input_focus"
    @blur:  "on_input_blur"
    @keydown: "on_input_keydown"
    @keyup: "on_input_keyup"
    @input: "on_input_input"
    @change: "on_input_change"
    @confirm: "on_input_confirm"
    @clear: "on_input_clear"
    @select: "on_input_select"
}
```

```rust
// 带 value 的事件（@input / @change）
#[callback]
async fn on_input_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input value = {}", text);
}

// 按键事件（@keydown / @keyup）：value 为按键名，带修饰键时含组合前缀
#[callback]
async fn on_input_keydown(&mut self, event: &Event) {
    let key = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input keydown = {}", key);
    // 快捷键判定：直接匹配组合键名（前缀顺序固定 Ctrl+Shift+Alt+，字母归一为小写）
    match key {
        "Ctrl+a" => info!("[zoo] 全选快捷键"),
        "Ctrl+Shift+k" => info!("[zoo] 三段组合键"),
        "Escape" => info!("[zoo] 关闭"),
        _ => {}
    }
}

// 不带 value 的事件（@click / @focus / @blur / @clear）可省略参数
#[callback]
async fn on_input_focus(&mut self) {
    info!("[zoo] Input focused");
}
```

::: tip @input / @change / @confirm 的分工（与 Element 一致）
- `@input`：每次文本改变都触发，适合实时联动（如搜索建议）。
- `@change`：只在**失焦**且内容相对聚焦时发生变化时触发一次，适合提交/校验。框架在聚焦瞬间快照文本，失焦时与快照比较决定是否派发；聚焦后未改动即失焦不会触发 `@change`。
- `@confirm`：回车即触发（无论文本是否变化），适合搜索框/表单的“回车提交”；不伴随失焦，不会触发 `@change`。
:::

::: tip @keydown / @keyup 与 @input 的分工
- `@keydown`/`@keyup`：原始键盘事件，**任何键**按下/松开都触发（功能键用固定名 `Enter`/`ArrowUp`/`Escape`…，可打印键用字符本身），与文本是否改变无关。适合快捷键、`Escape` 自定义关闭、按键拦截等场景。
- **组合键编码**：按下时携带 Ctrl/Shift/Alt 修饰键，value 按固定顺序拼接前缀 `Ctrl+Shift+Alt+键名`（如 `"Ctrl+c"`、`"Shift+ArrowLeft"`、`"Ctrl+Alt+Delete"`）；字母归一为小写，无修饰键时为纯键名（与旧行为兼容）。@keyup 携带松开瞬间的修饰键快照，编码与 @keydown 同构。
- `@input`：只在文本**实际改变**时触发，适合实时联动（如搜索建议）。
- 一次击键的触发顺序：`@keydown` →（若改变文本）`@input` → `@keyup`。仅监听字符输入用 `@input` 更合适；需要捕获不改变文本的键（方向键、Esc、修饰键组合）则用 `@keydown`。
:::

::: warning 注意
- 回车（@confirm）仅在**非只读、非禁用**且已聚焦时触发；`readonly`/`disabled` 输入框拦截键盘，不会产生 `@confirm`。
- `@keydown`/`@keyup` 只要组件聚焦且**非禁用**即触发（`readonly` 仍会触发，因为它们是原始按键事件，不受只读拦截）。
- `@click` / `@focus` / `@blur` / `@clear` 事件不携带 `value`。
:::

::: tip disabled / readonly 行为
- `disabled: true`：不响应点击，**不会**触发 `@click` / `@focus`。
- `readonly: true`：点击仍会聚焦并触发 `@click` / `@focus`，但键盘输入被拦截，不会产生 `@input` / `@change`。
:::

## 运行时方法（命令式）

| 方法 / 属性 | 说明 |
|------|------|
| `set_text(&str)` | 运行期设置内容（经 `set_widget_attr(id, "value", ..)` 亦可） |
| `select_all()` | 全选当前文本 |
| `insert_char(c)` / `backspace()` / `delete()` | 文本编辑；有非空选区时先删选区 |
| `is_editing()` | 是否「焦点内且用户正在编辑」（只读；口径见上文「绑定回写的三条框架保证」） |
| `is_readonly` / `is_disabled` | 只读仍聚焦并触发 `@click`、但拦截输入；禁用不响应点击、不触发 `@click` / `@focus` |

## 文字选区拖拽（框架自动接管， 残余）

给 `Input` 同时声明 `draggable: true` 与 `drop-target: true`，选中的文字即是一枚可拖项，零 `@drop` 代码：

```qml
Input { value: "选中几个字拖一下试试" draggable: true drop-target: true width: 320px }
Input { placeholder: "把左侧选中的文字拖进来 → 复制插入" draggable: true drop-target: true width: 320px }
```

- **拖到本框内别处** = 就地移动（删原选区→按位移校正落点）；**拖到另一个文本框** = 在落点光标处复制插入（源不变）。
- **让位规则**：只有按下落在**已有非空选区**内才起拖；落在选区外的按下仍走原生「拖动扩展选区」，两套拖动自动让位。
  该判定在顶层按下与宿主内容点击（`ScrollView` 内的子件）两条路径都已织入。
- **只读保护**：`readonly` 的框既不被移动也不接受复制插入；与 `TextArea` / `RichEditor` / `Code` 共用同一套总线钩子，语义逐字一致。
- 移动/复制落地后框架都会**补发 `@input`**（载荷为拖拽后的全文），与逐键输入走同一条链路。该事件是模型同步的
  **唯一入口**：`Input` / `TextArea` 靠它把变更推回视图字段（释放收尾时的 `sync_bindings_to_view` 随后按控件当前
  文本完成「模型→视图」校正）；`Code` **不在** `get_input_bindings` 的反向回写名单里，只能靠这条 `@input` 回调写回。

坐标反算靠**渲染期**缓存的单行逐字符前缀宽（`Input` 是 `TextArea.cached_layout` 的一维版），故拖拽命中依赖该控件至少渲染过一帧。
完整机制见 [拖拽与放置 dragDrop](drag_drop.md)；可运行演示见示例应用 `ac/input` 页底部的双框拖拽段。

## 相关组件

- [Textarea 文本域](textarea.md)
- [代码编辑器 code](code.md)
- [Select 选择器](select.md)
- [Radio 单选框](radio.md)
