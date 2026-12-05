# Button 按钮

## 概述

按钮（Button）是最常见的操作交互组件，用于触发一个命令或动作。支持自定义文字、配色、边框圆角，以及悬停（hover）态样式。

## 代码演示

### 基础用法

`text` 属性定义按钮文字，`@click` 绑定点击回调。

```qml
Button {
    text: "Button"
    width: 100px
    height: 36px
    @click: "on_button_click"
}
```

```rust
#[callback]
async fn on_button_click(&mut self) {
    info!("[zoo] Button clicked!");
}
```

### 按钮类型（type）

`type` 对齐 Element UI 的语义色，取值 `default` / `primary` / `success` / `info` / `warning` / `danger`：

| type | 主色 | 说明 |
|------|------|------|
| `default` | — | 白底 / `#dcdfe6` 描边 / `#606266` 文字，悬停转浅蓝 |
| `primary` | `#409EFF` | 主要操作 |
| `success` | `#67C23A` | 成功 / 完成 |
| `info` | `#909399` | 信息 / 中性 |
| `warning` | `#E6A23C` | 警告 |
| `danger` | `#F56C6C` | 危险 / 删除 |

未写 `type`（或写成无法识别的值）时**不启用任何类型配色**，按钮完全沿用主题（对既有 `.ui` 逐像素零回归）。显式 `background-color` / `color` / `border-color` 与 `:hover` / `:clicked` / `:pressed` / `:active` 伪类色**始终优先**于 `type` 推导。

```qml
Button { text: "默认按钮" type: "default" width: 96px height: 40px }
Button { text: "主要按钮" type: "primary" width: 96px height: 40px }
Button { text: "成功按钮" type: "success" width: 96px height: 40px }
Button { text: "信息按钮" type: "info"    width: 96px height: 40px }
Button { text: "警告按钮" type: "warning" width: 96px height: 40px }
Button { text: "危险按钮" type: "danger"  width: 96px height: 40px }
```

尺寸缺省值也随 `type` 调整：未写 `border-radius` 时缺省 4px 圆角、未写 `border-width` 时缺省 1px 描边（对齐 Element 观感）；未写 `type` 时仍是历史缺省（方角 / 2px）。

### 朴素按钮（plain）

`plain: true` 配合 `type` 得到「浅底 + 主色文字 + 浅色描边」的朴素样式（底色为 Element light-9，如 primary → `#ecf5ff`），悬停 / 按下反转为实心主色。

```qml
Button { text: "朴素按钮"  type: "default" plain: true width: 96px height: 40px }
Button { text: "主要按钮"  type: "primary" plain: true width: 96px height: 40px }
Button { text: "危险按钮"  type: "danger"  plain: true width: 96px height: 40px }
```

### 圆角与圆形（round / circle）

- `round: true`：胶囊按钮，圆角直接取短边一半（忽略 `border-radius`）；
- `circle: true`：同上，配合等宽高等尺寸即为正圆，最常用于仅图标按钮。

```qml
Button { text: "主要按钮" type: "primary" round: true width: 96px height: 40px }

Button {
    type: "primary"
    plain: true
    circle: true
    width: 40px
    height: 40px
    icon: "assets/image/tool-fill.png"
    icon-width: 20px
    icon-height: 20px
}
```

### 自定义配色

通过 `background-color`、`color` 等通用样式属性定制外观；`:hover { ... }` 块内声明悬停态样式。

```qml
Button {
    text: "Primary"
    width: 100px
    height: 36px
    background-color: #4c8bf5
    color: #ffffff
    border-radius: 6px
    border: 1px solid #4c8bf5
    :hover {
        background-color: #6ba1ff
        border-color: #6ba1ff
    }
    @click: "on_submit"
}
```

> **伪类底色默认值**：`:hover` / `:active` 块内**省略 `background-color`** 时，背景默认 `transparent`（不再回落主题的 `button_bg_hover`），避免悬停 / 选中时把自定义底色盖成主题白底——无需再手写 `background-color: transparent`。显式声明的底色不受影响；而**完全没有 `:active` 块**时走的是另一档兜底，见下「选中态（:active 伪类）」。

### 选中态（:active 伪类）

与 `:hover` 对称的 `:active` 块声明【当前项选中】态样式（配合 `active: true` / `active-group` 使用，见下「互斥选组」）：

```qml
Button {
    text: "月"
    width: 60px height: 32px
    background-color: #ffffff color: #606266 border-width: 1px border-color: #dcdfe6
    :active { background-color: #409EFF; color: #ffffff; border-color: #409EFF; }
    active-group: "dlperiod" active-value: "month"
}
```

`:active` 块支持 `background-color` / `border-color` / `color`，以及选中指示竖条 `active-bar-color` / `active-bar-width`。
**不支持 `border-width`**（边框粗细只有常态一个值，伪类块里写了会被忽略）。

同一个「选中态」按 DSL 写法分三档取值，三档互斥、都能一眼分辨：

| DSL 写法 | 选中时绘制的底色 | 选中时绘制的字色 |
|------|------|------|
| `:active { background-color: X }` | X（预期行为） | `:active` 里的 `color`，没写则用常态 `color` |
| `:active { }` 空块，或块里只写了 `color` | `transparent` ⇒ **不画自身**，露出祖先底色（增量帧也不会残留，见下「`transparent` 底色与增量重绘」） | `:active` 里的 `color` |
| 完全没有 `:active` 块 | **主题 `primary`**（强调色） | **主题 `on-primary`** |

第三档的底色与字色是**联动**的：底色既然由框架兜底成 primary，字色就取 primary 上的对比色。
改造前这两档各自兜底（底色取主题常态灰、字色沿用为蓝底写的白），拼出「浅灰底 + 白字」几乎看不清，
且框框不会提任何问题。因此：

- 只写 `active: true` / `active-group` 却整条没写 `:active` 块时，**构建期会出一条 `warn!`**
  （同一按钮位置只报一次，整树重建不刷屏），提示选中态将吃主题兜底样式、建议显式声明；
- 写了 `:active` 块（哪怕只写 `color`）就不报；`type` 按钮也不参与该兜底（自带成套配色）；
- 选中边框色与底色同源兜底（primary），避免蓝块外圈露一圈灰边。

### 选中态（:clicked 伪类）

与 `:hover` 对称的 `:clicked` 块声明「点击后锁定的选中态」样式，适合做工具栏高亮、可切换按钮等。点击后按钮保持 `:clicked` 配色，再次点击（`toggle_clicked`）恢复常规态。

```qml
Button {
    text: "平行尺"
    width: 72px
    height: 30px
    background-color: #ffffff
    color: #303133
    border: 0
    border-radius: 6px
    :hover    { background-color: #ecf5ff; }
    :clicked  { background-color: #409eff; color: #ffffff; border-color: #409eff; }
    @click: "tool_ruler"
}
```

`:clicked` 块支持 `background-color` / `border-color` / `color` 三个属性，语义与 `:hover` 一致。

### 按下态（:pressed 伪类）

与 `:hover` / `:clicked` 对称的 `:pressed` 块声明「鼠标按住不放期间」的即时态样式。只在按住那一刻生效、松开立即恢复（不锁定），适合做点击反馈（按下变深）。

```qml
Button {
    text: "提交"
    width: 96px
    height: 32px
    background-color: #409eff
    color: #ffffff
    border-width: 0
    border-radius: 6px
    :hover   { background-color: #66b1ff; }
    :pressed { background-color: #337ecc; }   // 按住时加深，松开即恢复
    @click: "on_submit"
}
```

`:pressed` 块同样支持 `background-color` / `border-color` / `color` 三个属性（含渐变），语义与 `:hover` 一致。状态优先级：禁用 > 按下(:pressed) > 锁定选中(:clicked) > 悬停(:hover) > 常规。若未声明 `:pressed`，按下时回退到主题的 `button_bg_pressed` / `button_border_pressed`。

### 禁用态

按钮可用 DSL `disabled: true` 声明禁用，也可在运行期用 `set_enabled(false)` 关闭交互。禁用后不响应点击、悬停与按下（不派发 `@click`、不进入 `:hover` / `:pressed` 态），配色随 `type` 淡化：

- 实心按钮：主色向白淡化 50%（如 `primary` → `#9FCEFF`）+ 白字；
- `plain` 按钮：保持极浅底，边框再淡一级，文字取淡化后的主色；
- 未指定 `type` 时沿用主题禁用色。

```qml
Button { text: "禁用按钮" type: "primary" disabled: true width: 96px height: 40px }
Button { text: "禁用朴素" type: "primary" plain: true disabled: true width: 96px height: 40px }
Button { text: "禁用成功" type: "success" round: true disabled: true width: 96px height: 40px }
```

```rust
// 运行期开关交互
button.set_enabled(false);
// 或经属性下发（与 DSL 同一路径，支持 `disabled: {{expr}}` 数据绑定）
reg.set_widget_attr(widget_id, "disabled", "true");
// 运行期改文案 / 配色（触发增量重绘）
reg.set_widget_attr(widget_id, "text", "Submitted");
reg.set_widget_attr(widget_id, "background-color", "#4caf7d");
```

### 仅图标 / 图标+文字

`icon` 指定图标资源路径（与 `Image` 的 `src` 同一套约定，如 `"assets/image/tool-fill.png"`）。
- **省略 `text`** → 按钮进入「仅图标」模式，图标在按钮内水平垂直居中；
- **同时给出 `text`** → 图标置于文字左侧，图标+文字作为一个整体居中排布。

`icon-width` / `icon-height` 控制图标的绘制尺寸（逻辑像素，默认 18×18）。图标在构建期一次性解码缓存，不参与逐帧解码。

### 内容对齐（默认居中）

上面两行的「居中」是缺省行为，可显式改写：`h-align` 管水平、`v-align` 管垂直，两轴都默认 `center`，且对齐的是**图标+文字这个整体**（不是只挪文字）。

```qml
Button { text: "左对齐" h-align: "left" width: 160px height: 40px }
Button { text: "靠右下" h-align: "right" v-align: "bottom" width: 160px height: 40px }
Button { text: "居中" width: 160px height: 40px }        // 两轴都不写 = center
Button { text: "整体居中" gravity: "center" width: 160px height: 40px }   // gravity/align 双轴简写等价生效
```

> `gravity`（同义 `align`）是双轴简写：写 `left` / `right` 只改水平轴，写 `top` / `bottom` 只改垂直轴，`center` 同时归中；未声明的那一轴保持缺省 `center`，不会被顺带拽走。
> 静态写法与运行期 `{{}}` 绑定走同一份词表（`huiyu-gui-ui` 的 `effective_h_align` / `effective_v_align` 唯一出口），因此 `h-align: {{state.align}}` 与 `h-align: left` 语义完全一致。

四向留白用 `padding-left` / `padding-right` / `padding-top` / `padding-bottom`，与两轴一一配对；也可写 CSS 风格 `padding` 简写（1~4 值，四边声明优先于简写）。实际内缘取 `max(边框宽, 该值)`：比描边还小的 padding 会被边框吃掉，这是刻意的（内容绝不压边框）。

```qml
Button { text: "菜单项" icon: "assets/image/edit.png" width: match_parent height: 32px
    h-align: left  padding-left: 10px }        // 图标+文字贴左，左侧留 10px
Button { text: "靠右下角" h-align: right v-align: bottom padding-right: 8px padding-bottom: 6px }
```

> ⚠ 一处布局层边界：`FrameLayout` / `GridLayout` / `StackLayout` / `BoxLayout` 这四种父容器在摆放子件时，已把**子件自身的** padding 当作父内缩叠加到坐标上（`VLayout` / `HLayout` 没有这一步）。因此同一份 `Button { padding-left: 10px }` 写在前四类里，盒子已右移 10、内容又内缩 10，合计留白 20。这是父容器的既有口径，与 Button 无关；需要精确留白时改把 padding 写在外层容器上。

```qml
// 纯图标按钮
Button {
    width: 40px
    height: 40px
    icon: "assets/image/tool-fill.png"
    icon-width: 20px
    icon-height: 20px
    background-color: #409EFF
    border-width: 0
    border-radius: 6px
    @click: "on_tool"
}

// 图标 + 文字
Button {
    text: "编辑"
    width: 120px
    height: 40px
    icon: "assets/image/edit-bold2-fill.png"
    background-color: #67c23a
    color: #ffffff
    border-width: 0
    border-radius: 6px
    @click: "on_edit"
}
```

### 渐变背景与边框

`background-color`、`border-color` 除纯色外还支持 CSS 风格的线性渐变 `linear-gradient(...)`。

> ⚠ **渐变值必须整体加双引号**：DSL 词法器把 `,`、`;` 视为属性分隔符且不识别括号，未加引号的 `linear-gradient(...)` 会导致解析失败。加引号后整串作为一个字符串值传入，由 Button 在运行期解析。

- 方向：支持 8 个关键字方向（`to right` / `to left` / `to bottom` / `to top` / `to bottom right` 等）或 CSS 角度（如 `135deg`，`0deg` 指向正上、顺时针增大）；省略方向时默认 `to bottom`。
- 色标：至少 2 个，支持 `#rrggbb` / `#rrggbbaa` / 命名色；每个色标可带位置百分比（如 `#ff0000 30%`），缺省时在渐变轴上均匀分布。
- 圆角：渐变由后端按圆角矩形包围盒原生绘制，圆角与纯色表现一致；无圆角时边框渐变走一次描边，避免分段矩形各自渐变割裂。

```qml
Button {
    text: "横向渐变"
    width: 140px
    height: 44px
    background-color: "linear-gradient(to right, #409eff, #667eea)"
    color: #ffffff
    border-width: 0
    border-radius: 8px
    @click: "on_submit"
}

Button {
    text: "角度渐变"
    width: 140px
    height: 44px
    background-color: "linear-gradient(135deg, #30cfd0 0%, #330867 100%)"
    color: #ffffff
    border-width: 0
    border-radius: 22px
}

// 边框渐变：透明背景 + 渐变描边（方角时走一次描边）
Button {
    text: "渐变边框"
    width: 140px
    height: 44px
    background-color: #ffffff
    color: #303133
    border-width: 2
    border-radius: 0
    border-color: "linear-gradient(to right, #f56c6c, #409eff)"
}
```

> 实现说明：渐变经共享的 `crate::ui::gradient_util::resolve_paint` 解析为 `ColorStyle::Gradient`，由 `huiyu-gui-render-tiny-skia` 后端按图形包围盒**原生绘制**（填充与描边均支持），无需逐像素位图。`:hover` / `:clicked` / `:pressed` 块的 `background-color` / `border-color` 同样支持渐变字符串。

## Button Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 按钮文字（省略时配合 icon 即为仅图标按钮） | string | — | — |
| type | 语义类型（对齐 Element UI）：`default` / `primary` / `success` / `info` / `warning` / `danger`；省略时不启用类型配色 | string | 见上表 | — |
| plain | 朴素（浅色）风格：浅色底 + 主色文字，悬停反转为实心；需配合 `type` 使用 | boolean | true / false | false |
| round | 胶囊圆角：圆角取短边一半（忽略 `border-radius`） | boolean | true / false | false |
| circle | 圆形：同 `round`，配合等宽高等尺寸即为正圆 | boolean | true / false | false |
| disabled | 禁用交互（不派发 `@click`、不响应悬停 / 按下），配色随 `type` 淡化 | boolean | true / false | false |
| icon | 图标资源路径 | string(url) | 如 `"assets/image/tool-fill.png"` | — |
| icon-width | 图标绘制宽度 | number (px) | — | 18 |
| icon-height | 图标绘制高度 | number (px) | — | 18 |
| font-size | 文字字号 | number (px) | — | 14 |
| h-align | **内容（图标+文字整体）**水平对齐；通用属性表里的 `left` 缺省只描述容器交叉轴，不适用于本控件内文本 | string | left / center / right | center |
| v-align | **内容（图标+文字整体）**垂直对齐 | string | top / center / bottom | center |
| padding-left / padding-right | 内容左右内缩：贴左/贴右时的留白，居中时对称收窄可用宽；实际内缘取 `max(边框宽, 该值)` | number (px) | — | 0 |
| padding-top / padding-bottom | 内容上下内缩，口径同上 | number (px) | — | 0 |
| elide | 文字超宽时的省略号方向（与 Label 同源，单行） | string | start / middle / end / none | none |
| max-lines | 文字最多行数（`0`=不限；`>0` 时单行截断、末行按 elide 加 `…`） | number | ≥ 0 | 0 |
| id | DSL 字符串标识，供 `global_api::with_widget_by_id::<Button, _>` 等门面命令式定位 | string | — | — |
| width / height | 按钮尺寸 | number (px) | — | — |
| background-color | 背景色，支持纯色或渐变（**渐变值须加引号**） | string | 颜色值 / `"linear-gradient(...)"` | 主题色 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| border | 边框（宽 / 线型 / 色） | string | `"1px solid #888888"` | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色，支持纯色或渐变（**渐变值须加引号**） | string | 颜色值 / `"linear-gradient(...)"` | — |
| border-radius | 圆角半径 | number (px) | — | 0 |
| visible | 是否可见 | boolean | true / false | true |
| active | 首帧是否置选中态（**只决初值**，运行期由选组单选或框架高亮改写；`is_active` 为 `#[bind(skip)]`，不可 `{{}}` 绑定） | boolean | true / false | false |
| active-group | 互斥选组名：同组内点击自动单选（组内其余清零、被点置一）。不限 rail，**内容页的子标签栏同样适用** | string | — | — |
| active-value | 本按钮在组内的取值：单选落定与高亮 / 重建回注据此找回当前项（未写则该选中项不参与重建回注） | string | — | — |
| :hover 块 | 悬停态样式块，支持 `background-color` / `border-color` / `color`；块内省略 `background-color` 时背景默认 `transparent`（不再回落主题 `button_bg_hover`） | — | 颜色值 / 渐变 | 底色 transparent，其余主题色 |
| :active 块 | 当前项选中 / 激活态样式块（常驻导航层与内容页选组标签栏用），支持 `background-color` / `border-color` / `color` 及 `active-bar-color` / `active-bar-width`；省略 `background-color` 时背景默认 `transparent` | — | 颜色值 / 渐变 | 底色 transparent，其余主题色 |
| :clicked 块 | 点击后锁定的选中态样式块，支持同上三属性 | — | 颜色值 | 同常规态 |
| :pressed 块 | 鼠标按住期间的即时态样式块，支持同上三属性（含渐变），松开即恢复 | — | 颜色值 / 渐变 | 主题按下色 |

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

## Button Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @click | 按钮点击时触发 | 可无参，或接收 `&Event`（含 `widget_id`） |

## 运行时方法（命令式）

除声明式属性外，`Button` 提供以下命令式接口（经 `WidgetRegistry` 拿到 `Box<dyn Widget>` 后向下转型，或通过 `set_widget_attr` 触发）：

| 方法 | 说明 |
|------|------|
| `set_enabled(bool)` / `is_enabled()` | 启用 / 禁用交互，禁用时不派发 `@click`、不响应悬停 |
| `toggle_clicked()` | 手动切换 `:clicked` 锁定选中态（配合外部状态管理） |
| `set_font_size(f32)` | 运行期调整字号 |
| `set_widget_attr(id, "text", ..)` | 动态改文案 |
| `set_widget_attr(id, "background-color"/"color", ..)` | 动态改配色 |

## 按 id 定位（命令式）

`Button` 支持 DSL `id:` 字符串标识：构建期框架会按 `id` 属性在 `WidgetRegistry` 登记 `dsl_id → widget_id` 索引（主表内 O(1) 命中）；按钮位于宿主内部（`ScrollView` 内容 / `Tab` 页 / `Splitter` 面板 / `Dialog`、`Drawer`、`FloatLayout` 内容区）时，由宿主自持的模板 `id:` 明细（`Widget::inner_dsl_entries`）命中，容器实现内部递归下钻。因此可用通用门面 `global_api::with_widget_by_id::<Button, _>` 直接命中实例，无需先拿内部 `widget_id`。

```ui
Button {
    id: "btn_save"
    text: "保存"
    @click: "on_save"
}
```

```rust
use huiyu_gui_core::component::widget::button::Button;

// 命中即执行回调并自动标脏重绘；返回 false 表示未命中（id 拼错，或组件已随视图销毁）。
let ok = global_api::with_widget_by_id::<Button, _>("btn_save", |b| {
    b.label = "已保存".to_string();
});

// 多视图 Include 同一 .ui 时用限定视图变体，规避同名 id 命中非焦点视图。
global_api::with_widget_by_id_in_view::<Button, _>(view_id, "btn_save", |b| {
    b.set_enabled(false);
});
```

要点：

- 未声明 `id:` 的按钮零影响：不登记索引、`dsl_id()` 为空串，而门面遇到空 id 直接返回 `false`，不会误命中。
- 命中只标脏该按钮（`mark_dirty`），由增量渲染刷新，不需要 `request_data_sync`；按钮位于 `ScrollView` 内容里同样走脏区标脏，位于 `Tab` 页 / `Splitter` 面板 / `Dialog`、`Drawer`、`FloatLayout` 内容区时改走整帧重绘（`mark_dirty_full`）。
- `Button` 的 `id: String` 字段只是 `Widget::dsl_id()` 的自述与兼容路径依据：主表命中走构建期索引，宿主内部件（`ScrollView` 内容 / `Tab` 页 / `Splitter` 面板等）的命中改由宿主自持的模板 `id:` 明细承担（`Widget::inner_dsl_entries`），**不再依赖组件字段**——删掉该字段不影响任何位置的按 id 命中。
- `id` 不是可绑定属性（`#[bind(skip)]`），不参与 `{{}}` 绑定重放，也不会被属性绑定改写。
- 同名 `id` 以索引中**先登记者**为准，因此同一视图内的 `id` 应保持唯一。

## 互斥选组与选中态（active-group）

同一 `active-group` 内的按钮点击即单选落定：组内其余 `is_active` 清零、被点者置一并标脏（`WidgetRegistry::apply_active_radio`）。该机制既用于常驻导航层 rail 的当前页高亮，也可直接用在**内容页的子标签栏**上（不必是 rail）。

```ui
HLayout {
    width: match_parent height: 32px
    Button { text: "工作量统计"   active: true active-group: "stattab" active-value: "workload" @click: "on_tab" }
    Button { text: "危急值统计"   active-group: "stattab" active-value: "critical" @click: "on_tab" }
    Button { text: "收入统计"     active-group: "stattab" active-value: "income"   @click: "on_tab" }
}
```

行为与边界：

- **选中态只活在 widget 实例里**：`is_active` 是 `#[bind(skip)]` 字段，不吃 `{{}}` 绑定，所以无法靠「把当前页写进模型再绑定」维持高亮；`active: true` 只给首帧初值。
- **跨整树重建存活**：resize / 热重载，以及点选后回调改了走重建路径的属性（典型如内容切换用的 `hidden:`）都会触发 `build_widgets_for_view_sync`。重建前回注清单按 `(active-group, active-value)` 快照当前项、重建后据此回注（`get_all_active_selections` / `restore_active_selections`），与滚动偏移、Select 选中态同源。
- **回注带成员资格守卫**：热重载若改了 `active-value` 文案，新树查不到该 key 则整组不动、保留 DSL 初值（裸调 `set_active_by_key` 会把整组清零，那比回退初值更糟）。
- **高亮优先级**：渲染侧 **disabled > active > pressed > clicked > hover > normal**，active 压在 hover 之上，悬停不会揭掉当前项。
- **没写 `:active` 块时的兜底**：选中态取主题 `primary` 底 + `on-primary` 字（底与字联动），并在构建期报一条 `warn!` 建议显式声明，详见 [选中态（:active 伪类）](#选中态active-伪类)。
- 只有 `Button` 消费 `:active {}` 与选组语义；`List` / `Tree` 的「选中行」走 `:clicked`，不是本机制。

## `transparent` 底色与增量重绘

增量帧（只有脏件被重画、上一帧像素原地沿用）**不替控件清底**。于是「本帧不往自己矩形上写任何像素」
的按钮会把上一帧的底色留在原地——典型现场：`active-group` 标签条里点了第二项，第一项的**高亮底擦不掉**，
看上去两个标签同时选中（状态是对的，像素是陈旧的）。

底色解析成「不画」有两条来路，都算：

```ui
HLayout {
    background-color: #ffffff height: 32px
    // 来路一：常态显式写 transparent，选中态另有高亮底 → 取消选中后高亮底本该消失
    Button { text: "工作量" background-color: transparent :active { background-color: #e8f1ff } active-group: "stattab" active-value: "workload" }
    // 来路二：伪类块存在但没写背景 → 工厂缺省注入 transparent（见上「自定义配色」）
    Button { text: "危急值" background-color: #409eff :active { color: #ffffff } active-group: "stattab" active-value: "critical" }
}
```

现在这两种情况下，只要本帧底色解析成「不画」，渲染就会改用**构建期沿父链算出的继承底色**铺满自身矩形，
把上一帧残留擦掉（来路一擦掉旧高亮、来路二擦掉旧常态色）：

- 擦除色 = 最近的**不透明纯色**祖先（上例即 `#ffffff`；中间夹的透明容器会继续向上穿透）；
  一层纯色祖先都没有时取主题背景色。**业务侧无需再把常态底色手写成一个父条同色**。
- 全量帧（整屏重绘 / `clear` 后首帧）里这块矩形本就是祖先底色铺成，换成同色铺底**逐像素不变**，
  两条渲染路径自此一致。
- 两个刻意保留的例外：
  - 祖先链被**渐变或图片**打断时不铺实底（宁可保持旧行为，也不要在图片/渐变上挖一块纯色方块）；
  - **半透明**底色（`0 < alpha < 255`）不参与改写——它确实在与下层合成，改成纯色会把玻璃感变成实底。

该继承底色由工厂在建树时注入（`inherited_bg` 字段，`#[bind(skip)]`、DSL 无入口），与
[Label 文本底色](label.md)、[Checkbox 勾选擦除](checkbox.md) 同一套口径。

## 键盘 / 无障碍 / 动作

- **焦点**：`Button` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、无自带焦点态故由注册表画通用焦点环；
  聚焦时 `Enter` / `Space` 合成一条 `@click`（键盘激活）。逐件 `focusable: false` 可退出遍历，`tab-index` 可调遍历次序。
- **动作**：写 `action: "<id>"` 引用一个 `Action`，文本缺省取 `ActionDef.text`、`@click` 走其 handler（与菜单/工具栏引用同 id ⇒ 同 handler + 同快捷键）。见 [声明式动作 action](action.md)。
- **无障碍**：默认 `role=button`，`name` 回退 `text`；可用 `accessible-name`/`accessible-role` 覆盖、`accessible-hidden: true` 整节点退出无障碍树。见 [无障碍 accessibility](accessibility.md)。

## 相关组件

- [Switch 开关](switch.md)
- [Checkbox 多选框](checkbox.md)
- [Dialog 对话框](dialog.md)
