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

> **伪类底色默认值**：`:hover` / `:active` 块内**省略 `background-color`** 时，背景默认 `transparent`（不再回落主题的 `button_bg_hover` / `button_bg_normal`），避免悬停 / 选中时把自定义底色盖成主题白底——无需再手写 `background-color: transparent`。显式声明的底色、以及完全没有该伪类块的情形均不受影响。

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
- 只有 `Button` 消费 `:active {}` 与选组语义；`List` / `Tree` 的「选中行」走 `:clicked`，不是本机制。

## 键盘 / 无障碍 / 动作（M33）

- **焦点**：`Button` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、无自带焦点态故由注册表画通用焦点环；
  聚焦时 `Enter` / `Space` 合成一条 `@click`（键盘激活）。逐件 `focusable: false` 可退出遍历，`tab-index` 可调遍历次序。
- **动作**：写 `action: "<id>"` 引用一个 `Action`，文本缺省取 `ActionDef.text`、`@click` 走其 handler（与菜单/工具栏引用同 id ⇒ 同 handler + 同快捷键）。见 [声明式动作 action](action.md)。
- **无障碍**：默认 `role=button`，`name` 回退 `text`；可用 `accessible-name`/`accessible-role` 覆盖、`accessible-hidden: true` 整节点退出无障碍树。见 [无障碍 accessibility](accessibility.md)。

## 相关组件

- [Switch 开关](switch.md)
- [Checkbox 多选框](checkbox.md)
- [Dialog 对话框](dialog.md)
