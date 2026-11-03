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

按钮可禁用（`set_enabled(false)`），禁用时不响应点击与悬停。运行期也可通过 `set_widget_attr` 动态修改文字与配色（绑定 `{{}}` 重放即走此路径）。

```rust
// 关闭交互
button.set_enabled(false);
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
| icon | 图标资源路径 | string(url) | 如 `"assets/image/tool-fill.png"` | — |
| icon-width | 图标绘制宽度 | number (px) | — | 18 |
| icon-height | 图标绘制高度 | number (px) | — | 18 |
| font-size | 文字字号 | number (px) | — | 14 |
| id | DSL 字符串标识，供 `global_api::with_widget_by_id::<Button, _>` 等门面命令式定位 | string | — | — |
| width / height | 按钮尺寸 | number (px) | — | — |
| background-color | 背景色，支持纯色或渐变（**渐变值须加引号**） | string | 颜色值 / `"linear-gradient(...)"` | 主题色 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| border | 边框（宽 / 线型 / 色） | string | `"1px solid #888888"` | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色，支持纯色或渐变（**渐变值须加引号**） | string | 颜色值 / `"linear-gradient(...)"` | — |
| border-radius | 圆角半径 | number (px) | — | 0 |
| visible | 是否可见 | boolean | true / false | true |
| :hover 块 | 悬停态样式块，支持 `background-color` / `border-color` / `color` | — | 颜色值 / 渐变 | 主题色 |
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

## 相关组件

- [Switch 开关](switch.md)
- [Checkbox 多选框](checkbox.md)
- [Dialog 对话框](dialog.md)
