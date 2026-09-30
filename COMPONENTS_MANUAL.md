# Huiyu GUI 组件使用手册

> 本文档基于仓库内置示例 `assets/zoo.ui` 与 `huiyu-gui-example/src/view/zoo.rs` 编写，
> 覆盖框架当前已实现的组件、布局、数据绑定与事件回调的使用方式。

---

## 1. 框架简介

Huiyu GUI 采用 **QML 风格的 `.ui` 声明式文件** 描述界面结构，配合 Rust 侧的视图模型
（View Model）承载数据与业务逻辑。核心特点：

- 界面用 `.ui` 文本文件描述（类似 QML），按组件层级嵌套。
- 业务逻辑用 Rust `struct` 编写，通过过程宏 `#[view("xxx.ui")]` 与 `#[callback]` 与 UI 关联。
- 支持 **数据绑定**（`{{字段}}` 模型绑定、`$name`/`$index` 列表模板变量）。
- 支持 **事件绑定**（`@click`/`@change` 等指向 Rust 异步回调）。
- 增量渲染 + 持久画布 + 滚动像素复用，性能优先。

---

## 2. 快速开始

### 2.1 程序入口 (`main.rs`)

```rust
use huiyu_gui_core::app::app::Application;

fn main() {
    tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).init();
    let app = Application::new();
    app.set_start_view("zoo");   // 与 #[view("zoo.ui")] 的视图名对应
    app.run();
}
```

### 2.2 视图模型 (`zoo.rs`)

```rust
#[view("zoo.ui")]                 // 加载 assets/zoo.ui
pub struct ZooModel {
    pub options: Vec<ZooOption>,  // 可被 {{options}} 绑定
    pub data: Vec<ZooData>,       // 可被 {{data}} 绑定
    // ... 其它字段
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    // 视图创建时初始化数据
    async fn on_create(&mut self) { /* 填充 options / data / ... */ }

    // UI 中 @click: "on_button_click" 对应的回调
    #[callback]
    async fn on_button_click(&mut self) {
        info!("[Zoo] Button clicked!");
    }
}
```

- `#[view("zoo.ui")]`：声明该结构体与 `assets/zoo.ui` 关联。
- `#[view_impl]` + `async fn on_create`：视图创建后自动调用一次，用于初始化数据。
- `#[callback]`：标注的异步方法可被 UI 的 `@事件` 绑定引用（按方法名匹配）。

---

## 3. UI 文件基础语法

`.ui` 文件是一个组件树，根通常是 `Window`。每级缩进表示一个组件的子节点。

```qml
Window {
    title: "标题"
    width: 1000px
    height: 800px

    HLayout {                 # 注释以 # 开头
        width: match_parent
        Button { text: "OK" @click: "on_ok" }
    }
}
```

### 3.1 尺寸与单位

| 写法            | 含义                                  |
|-----------------|---------------------------------------|
| `100px` / `100` | 固定像素（单位 `px` 可省略）          |
| `match_parent`  | 填满父容器（横向或纵向）              |
| `wrap_content`  | 按内容自适应（布局容器常用）          |
| `0` + `weight`  | 配合 `weight` 在布局中按比例分配剩余空间 |

### 3.2 通用属性

以下属性绝大多数组件都支持（由 `Widget` trait 统一解析）：

| 属性             | 说明                                               |
|------------------|----------------------------------------------------|
| `width` / `height` | 尺寸，支持 `px` / `match_parent` / `wrap_content` |
| `margin`         | 外边距（像素）                                     |
| `padding`        | 内边距（像素，容器类生效）                         |
| `space`         | 布局容器内子组件间距（像素）                       |
| `weight`        | 布局中子组件的相对权重（占用剩余空间的比例）       |
| `background-color` / `background` | 背景颜色（`#rrggbb` / `#aarrggbb`） |
| `color`          | 前景/文字颜色                                      |
| `font-size`      | 字号（像素）                                       |
| `border`         | 边框：`"1px solid #888888"` 形式                   |
| `border-color`   | 边框颜色（单独设置）                               |
| `border-radius`  | 圆角半径（像素）                                   |
| `h-align` / `v-align` | 对齐：`start` / `center` / `end` / `stretch`  |
| `visible`        | 是否可见：`true` / `false`                         |

---

## 4. 布局系统

### 4.1 Window（根容器）

```qml
Window {
    title: "Huiyu GUI Zoo - All Components"
    width: 1000px
    height: 800px
    # ... 子组件（布局/基础组件/弹窗浮层）
}
```

- 整个应用的顶层容器，可包含布局、组件，以及 **浮层类组件**（`Popup` / `Dialog` 放在 `Window` 下、不随 ScrollView 滚动）。

### 4.2 HLayout / VLayout（线性布局）

```qml
HLayout {                 # 水平排列
    width: match_parent
    height: wrap_content
    space: 8px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout`：子组件从左到右排列。
- `VLayout`：子组件从上到下排列。
- `space`：子组件之间的间距。
- `weight`：用于在兄弟组件中按比例分配剩余空间（如 `weight: 1` 占满剩余宽度）。

### 4.3 ScrollView（滚动容器）

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 8px
    background-color: #1e1e23
    # ... 所有需要滚动的内容
}
```

- 内容超出可视区域时自动出现 **右侧滚动条**（外挂于窗口最右边缘）。
- 内部组件随 `scroll_offset` 滚动；嵌套 ScrollView 也支持。
- 常用属性：`space`（子组件间距）、`background-color`（内容区背景）。

---

## 5. 数据绑定

### 5.1 模型字段绑定 `{{field}}`

视图模型中的 `pub` 字段可直接绑定到组件属性：

```qml
Select { options: {{options}} }          # 绑定 Vec<ZooOption>
List   { data: {{data}} }                # 绑定 Vec<ZooData>
Slider { icon: {{slider_icon}} }         # 绑定 String 字段
```

当 Rust 侧修改该字段并触发视图更新时，绑定值会自动推送到组件。

### 5.2 列表/模板变量 `$name` / `$index`

列表、树、表格等数据源组件，在子模板里用 `$字段名` 引用当前项的字段，`$index` 为序号：

```qml
List {
    width: match_parent
    height: 260px
    data: {{data}}
    ListItemLayout {
        HLayout {
            Label { text: $index }       # 行号
            Label { text: $name }        # 当前项的 name 字段
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

### 5.3 数据模型宏

```rust
// 选择器选项：需要 #[label] 与 #[value]
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label]  pub label: String,
    #[value]  pub value: String,
}

// 列表/表格数据项：字段通过 FieldAccessor 暴露给模板
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

// 树节点：用 #[key] 标记唯一键
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,
    pub name: String,
    pub children: Vec<ZooTreeData>,
}
```

---

## 6. 事件与回调

### 6.1 事件绑定语法

```qml
Button { @click: "on_button_click" }
Input  { @change: "on_input_change" }
Slider { @change: "on_slider_change" }
```

- `@click` / `@change` 等方法名对应 Rust 侧 `#[callback] async fn` 方法。

### 6.2 回调签名

回调方法可带 0 个或多个参数（参数顺序与组件约定一致）：

```rust
// 无参回调（Button / Switch / CheckBox / Notification 按钮等）
#[callback]
async fn on_button_click(&mut self) { /* ... */ }

// 带 Event 的回调（Input / Slider / Select / CheckBox 等 @change）
#[callback]
async fn on_input_change(&mut self, _event: &Event) { /* ... */ }

// 列表项点击：index + 当前项值
#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}

// 树节点点击：key + 当前节点值
#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### 6.3 在回调中读取事件数据

`Event` 提供 `value` 与 `widget_id`：

```rust
#[callback]
async fn on_dynamic_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    let widget_id = event.widget_id;   // 触发事件的组件 ID
    // ...
}
```

### 6.4 运行时更新组件属性（`set_widget_attr`）

在回调里可动态修改任意组件的属性并触发增量重绘：

```rust
let registry = view_registry.lock().await;
if let Some(view_info) = registry.get_by_ui_name("zoo.ui") {
    let widget_registry = view_info.get_widget_registry();
    drop(registry);
    if let Ok(mut reg) = widget_registry.lock() {
        reg.set_widget_attr(widget_id, "icon", "assets/b.png");
        reg.set_widget_attr(widget_id, "fill-color", "#4caf7d");
        reg.set_widget_attr(widget_id, "track-thickness", "8");
    }
}
```

> 示例见 `zoo.ui` 中的动态滑块：滑动时按数值区间切换图标与配色。

---

## 7. 组件详解

### 7.1 Button（按钮）

```qml
Button {
    text: "Button"
    width: 100px
    height: 36px
    @click: "on_button_click"
}
```

| 属性             | 说明                       |
|------------------|----------------------------|
| `text`           | 按钮文字                   |
| `background-color` | 背景色（含 `hover-background-color` 悬停态） |
| `border-color`   | 边框色                     |

- 事件：`@click`。

### 7.2 Label（文本标签）

```qml
Label {
    text: "Label Label"
    font-size: 14px
    color: #e0e0e0
    width: 120px
    height: 36px
    h-align: center
    v-align: center
}
```

| 属性       | 说明                          |
|------------|-------------------------------|
| `text`     | 文本内容                      |
| `font-size`| 字号                          |
| `color`    | 文字颜色                      |
| `h-align` / `v-align` | 内容在标签内的对齐    |

### 7.3 Input（单行输入框）

```qml
Input {
    width: 200px
    height: 36px
    font-size: 14px
    placeholder: "Input placeholder"
    @change: "on_input_change"
}
```

| 属性          | 说明                  |
|---------------|-----------------------|
| `placeholder` | 占位提示文本          |
| `font-size`   | 字号                  |

- 事件：`@change`（值变化时触发，回调可接收 `&Event`）。

### 7.4 TextArea（多行输入框）

```qml
TextArea {
    width: 200px
    rows: 3
    font-size: 14px
    placeholder: "TextArea placeholder"
}
```

| 属性          | 说明                  |
|---------------|-----------------------|
| `rows`        | 显示行数              |
| `placeholder` | 占位提示文本          |

### 7.5 CheckBox（复选框）

```qml
CheckBox { text: "CheckBox" width: 120px height: 36px @change: "on_checkbox_change" }
```

| 属性   | 说明        |
|--------|-------------|
| `text` | 右侧文字    |

- 事件：`@change`。

### 7.6 Switch（开关）

```qml
Switch { width: 60px height: 36px @change: "on_switch_change" }
```

- 事件：`@change`（切换时触发）。

### 7.7 RadioGroup / Radio（单选组）

```qml
RadioGroup {
    width: 200px
    height: 36px
    spacing: 20px
    Radio { label: "Option A" value: 1 }
    Radio { label: "Option B" value: 2 }
}
```

| 组件        | 属性        | 说明                  |
|-------------|-------------|-----------------------|
| `RadioGroup`| `spacing`   | 选项之间的间距        |
| `Radio`     | `label`     | 显示文字              |
| `Radio`     | `value`     | 选项值                |

- 选中变化通过 `RadioGroup` 的 `@change` 回调处理。

### 7.8 Slider（滑块）

```qml
Slider {
    width: 200px
    height: 40px
    min: 0
    max: 100
    value: 50
    show-value: true
    @change: "on_slider_change"
}
```

```qml
# 动态滑块：属性可由 {{字段}} 绑定，@change 时切换主题
Slider {
    min: 0
    max: 100
    value: 70
    show-value: true
    icon: {{slider_icon}}
    track-color: {{slider_track_color}}
    fill-color: {{slider_fill_color}}
    handle-color: {{slider_handle_color}}
    handle-width: 24
    handle-height: 24
    track-thickness: 5
    @change: "on_dynamic_slider_change"
}
```

| 属性             | 说明                                |
|------------------|-------------------------------------|
| `min` / `max`    | 取值范围                            |
| `value`          | 当前值                              |
| `show-value`     | 是否显示当前数值                    |
| `icon`           | 滑块图标（图片路径）                |
| `hover-icon` / `active-icon` | 悬停/按下图标            |
| `track-color` / `fill-color` / `handle-color` | 滑轨/填充/手柄颜色 |
| `track-thickness`| 滑轨厚度                            |
| `handle-width` / `handle-height` | 手柄尺寸               |

- 事件：`@change`（回调中 `event.value.as_f32()` 取当前值）。

### 7.9 Progress（进度条）

```qml
Progress {
    width: 200px
    height: 20px
    value: 60
    min: 0
    max: 100
    show-percentage: true
}
```

| 属性             | 说明                  |
|------------------|-----------------------|
| `value`/`min`/`max` | 当前值与范围       |
| `show-percentage` | 是否显示百分比文字    |

### 7.10 Loading（加载指示器）

```qml
Loading {
    width: 60px
    height: 50px
    size: medium
    show-text: false
}
```

| 属性        | 说明                  |
|-------------|-----------------------|
| `size`      | 尺寸：`small`/`medium`/`large` |
| `show-text` | 是否显示加载文字      |

### 7.11 Select（下拉选择器）

```qml
Select {
    width: 180px
    height: 36px
    font-size: 14px
    options: {{options}}        # 绑定 Vec<SelectOption>
    @change: "on_select_change"
}
```

| 属性       | 说明                              |
|------------|-----------------------------------|
| `options`  | 选项集合（`#[derive(SelectOption)]` 的 `Vec`） |
| `font-size`| 字号                              |

- 事件：`@change`。

### 7.12 Divider（分割线）

```qml
Divider { width: match_parent height: 20px orientation: horizontal style: solid }
Divider { width: 200px height: 20px orientation: vertical style: dashed }
```

| 属性           | 说明                                  |
|----------------|---------------------------------------|
| `orientation`  | `horizontal`（横） / `vertical`（竖） |
| `style`        | `solid` / `dashed`                    |

### 7.13 Image（图片）

```qml
Image { width: 160px height: 120px src: "assets/a.jpg" fit: fill }
```

| `fit` 取值     | 说明                              |
|----------------|-----------------------------------|
| `fill`         | 拉伸填满                          |
| `contain`      | 等比缩放，完整显示（留白）        |
| `cover`        | 等比缩放，裁剪填满                |
| `fit-width`    | 按宽度适配                        |
| `fit-height`   | 按高度适配                        |
| `scale-down`   | 在 `contain` 与原图之间取较小      |

### 7.14 Collapse / CollapseItem（折叠面板）

```qml
Collapse {
    width: match_parent
    mode: accordion              # accordion：同时只展开一个；multiple：可多个
    CollapseItem {
        title: "Panel 1 - Introduction"
        content: "This is the content of panel 1."
        expanded: true
    }
    CollapseItem { title: "Panel 2 - Features" content: "..." }
}
```

| 组件           | 属性       | 说明                  |
|----------------|------------|-----------------------|
| `Collapse`     | `mode`     | `accordion` / `multiple` |
| `CollapseItem` | `title`    | 面板标题              |
| `CollapseItem` | `content`  | 面板内容（文本）      |
| `CollapseItem` | `expanded` | 是否默认展开          |

### 7.15 List / ListItemLayout（列表）

```qml
List {
    width: match_parent
    height: 260px
    data: {{data}}               # 绑定 Vec<ZooData>
    ListItemLayout {
        HLayout {
            height: 40px
            Label { text: $index }
            Label { text: $name weight: 1 }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

| 组件           | 属性    | 说明                              |
|----------------|---------|-----------------------------------|
| `List`         | `data`  | 数据集合（模板中可用 `$字段` 与 `$index`） |
| `ListItemLayout` | —     | 列表项模板容器                    |

- 事件：模板内组件（如 `Button`）可绑定 `@click`，回调签名为 `(index: usize, item_value: ItemValue<T>)`。

### 7.16 Tree（树形组件）

```qml
Tree {
    width: match_parent
    height: 220px
    checkable: true
    data: {{tree_data}}          # 绑定带 children 的树节点结构
    @click: "click_tree_item"
}
```

| 属性        | 说明                                  |
|-------------|---------------------------------------|
| `checkable` | 是否显示复选框                        |
| `data`      | 树数据（含 `children` 字段，`#[key]` 标记节点 ID） |

- 事件：`@click`，回调签名为 `(key: Value, item_value: ItemValue<T>)`。

### 7.17 Notification（通知）

通过 Rust API 弹出（浮层，固定在窗口角，不随 ScrollView 滚动）：

```rust
#[callback]
async fn notify_info(&mut self) {
    huiyu_gui_core::app::app::Application::notification(
        "Info",                                   // 标题
        "This is an info notification",           // 内容
        huiyu_gui_core::component::widget::common::MessageType::Info, // 类型
        3000,                                      // 显示时长（毫秒）
    );
}
```

| `MessageType` | 说明     |
|---------------|----------|
| `Info`        | 信息     |
| `Warning`     | 警告     |
| `Error`       | 错误     |
| `Success`     | 成功     |

### 7.18 Splitter（分隔条）

```qml
Splitter {
    width: match_parent
    height: 160px
    split-ratio: 0.5
    orientation: horizontal
}
```

| 属性           | 说明                                  |
|----------------|---------------------------------------|
| `orientation`  | `horizontal` / `vertical`             |
| `split-ratio`  | 初始分隔比例（0.0~1.0）               |

### 7.19 Calendar（日历）

```qml
Calendar { width: 300px height: 280px }
```

### 7.20 Table / Column（表格）

```qml
Table {
    width: match_parent
    height: 240px
    Column { field: "name"  title: "Name" width: 150 }
    Column { field: "age"   title: "Age"  width: 80 }
    Column { field: "city"  title: "City" width: 200 }
    data: {{table_data}}      # 绑定 Vec<ZooTableData>
}
```

| 组件     | 属性      | 说明                                |
|----------|-----------|-------------------------------------|
| `Table`  | `data`    | 行数据（`#[derive(FieldAccessor)]` 的 `Vec`） |
| `Column` | `field`   | 对应数据字段名（与模板 `$字段` 同机制） |
| `Column` | `title`   | 列标题                              |
| `Column` | `width`   | 列宽（像素）                        |

### 7.21 Dialog（对话框）

```qml
Dialog {
    x: 300
    y: 200
    width: 360
    height: 240
    title: "Dialog Title"
    content: "This is a modal dialog with all components demo."
    modal: true
    visible: false              # 默认隐藏，由按钮触发显示
}
```

```rust
#[callback]
async fn show_dialog(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
}
```

| 属性      | 说明                                  |
|-----------|---------------------------------------|
| `title`   | 标题                                  |
| `content` | 内容                                  |
| `modal`   | 是否模态（阻塞式）                    |
| `visible` | 是否可见（默认 `false`，按需显示）    |

### 7.22 Popup（弹出面板）

```qml
Popup {
    x: 300
    y: 200
    width: 280
    height: 160
    content: "This is a popup panel. Click outside to close."
    shadow: true
    close-on-click-outside: true
    visible: false
}
```

```rust
#[callback]
async fn show_popup(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::show_popup_by_ui_name(&self.ui_name);
}
```

| 属性                    | 说明                          |
|-------------------------|-------------------------------|
| `x` / `y`               | 弹出位置（相对窗口）          |
| `content`               | 内容文本                      |
| `shadow`                | 是否显示阴影                  |
| `close-on-click-outside` | 点击外部是否关闭             |
| `visible`               | 是否可见（默认 `false`）      |

> `Popup` / `Dialog` 放在 `Window` 下（而非 ScrollView 内），属于 **Overlay 浮层**，不随滚动偏移。

### 7.23 Badge（徽标）

参照 Element UI Badge 实现：`Badge` 是**包裹型组件**——把内容（`Label` / `Button` / `Image` 等任意子组件）写在 `Badge { }` 内部，徽标标记自动叠加显示在内容的**右上角**。

```qml
# 基础用法：包裹静态内容，显示数字
Badge {
    width: 60px
    height: 36px
    value: "3"                      # 徽标内容（字符串或数字）
    Label {
        text: "Inbox"
        width: match_parent
        height: match_parent
        h-align: center
        v-align: center
    }
}

# 溢出计数：value 为数字且超过 max 时显示 "{max}+"
Badge {
    width: 76px
    height: 36px
    value: "128"
    max: 99                         # 显示为 "99+"
    Label { text: "Messages" ... }
}

# 小圆点模式：不显示内容，只标记一个红点
Badge {
    is-dot: true
    Label { text: "Todo" ... }
}

# 主题类型 + 动态绑定：value 跟随模型字段
Badge {
    value: {{badge_count}}          # 支持 {{}} 绑定，字段变化自动更新
    type: primary                   # primary/success/warning/info/danger（默认 danger 红）
    Button {
        text: "Click +1"
        width: match_parent
        height: match_parent
        @click: "on_badge_click"    # 内部 Button 可交互，点击事件经 Badge 转发
    }
}
```

```rust
#[derive(Clone)]
pub struct ZooModel {
    pub badge_count: String,        // 绑定到 Badge.value
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    #[callback]
    async fn on_badge_click(&mut self) {
        let count: i64 = self.badge_count.parse().unwrap_or(0);
        self.badge_count = (count + 1).to_string();  // 绑定自动同步到徽标
    }
}
```

| 属性               | 默认值   | 说明                                             |
|--------------------|----------|--------------------------------------------------|
| `value`            | `""`     | 徽标显示内容（字符串/数字），为空且不 `is-dot` 时不显示标记 |
| `max`              | `99`     | 最大值；`value` 为数字且超过 `max` 时显示 `{max}+` |
| `is-dot`           | `false`  | 以小圆点形式显示徽标（忽略 `value`）              |
| `hidden`           | `false`  | 是否隐藏徽标标记（内容仍正常显示）                |
| `type`             | -        | 主题色：`primary` / `success` / `warning` / `info` / `danger`，未指定时为 `danger` 红色 |
| `show-zero`        | `true`   | `value` 为数字 `0` 时是否显示                     |
| `color`            | -        | 自定义徽标背景色（如 `#ff5500`，覆盖 `type`）     |
| `font-size`        | `12`     | 徽标文字字号                                      |
| `background-color` | -        | 徽标背景填充色（增量重绘时清除自身区域残影）      |

**事件**：无自身事件；包裹的子组件（如 `Button`）的 `@click` 等事件由 Badge 内部转发链路正常触发，以子组件为单位派发回调。

**实现要点**：
- Badge 的子组件不进入全局 `WidgetRegistry`，由 Badge 内部持有并渲染（先画内容、后画标记），保证徽标始终叠加在内容之上。
- 标记中心对齐内容右上角、各溢出半个尺寸（Element 风格）；`Badge` 与相邻组件建议保留 ≥ 40px 间距，避免标记与兄弟组件重叠。
- `hidden: true` 或 `value` 为空时仅渲染内容，视觉上等同普通容器。

### 7.24 Link（文字链接）

仿 Element UI Link：文字形式的超链接，悬停自动变色。

```qml
Link {
    text: "查看更多"
    width: 90px
    height: 32px
    type: "primary"        # default/primary/success/info/danger/warning
    underline: true        # 是否显示下划线（默认 true）
    disabled: false        # 禁用置灰、不可点击
    @click: "on_link_click"
}
```

| 属性 | 说明 |
|------|------|
| `text` | 链接文字 |
| `type` | 语义主题色：`default` / `primary` / `success` / `info` / `danger` / `warning` |
| `underline` | 是否显示下划线（默认 `true`） |
| `disabled` | 是否禁用（置灰、不可点击、无下划线） |
| `icon` | 文字前的图标字形 |
| `href` | 跳转地址（仅数据记录，由业务在回调中处理） |
| `color` | 显式文字颜色（覆盖 `type`） |
| `font-size` | 字号 |

- 事件：`@click`（禁用状态不触发）。

### 7.25 Form / FormItem（表单）

仿 Element UI Form：`Form` 容器负责标签宽度/位置/行内排列布局，`FormItem` 渲染单个字段的标签、必填星号与校验错误，并包裹一个输入控件。

```qml
Form {
    width: 400px
    height: wrap_content
    label-width: 90px          # 标签区宽度（下发给所有 FormItem）
    label-position: right      # left / right / top

    FormItem {
        label: "名称"
        prop: "name"
        required: true
        Input { width: match_parent height: 36px placeholder: "请输入名称" }
    }
    FormItem {
        label: "邮箱"
        prop: "email"
        type: "email"          # 类型校验：number/email/url/phone/date
        Input { width: match_parent height: 36px }
    }
    FormItem {
        label: "年龄"
        prop: "age"
        type: "number"
        min: 0
        max: 150
        message: "年龄需在 0~150 之间"
        Input { width: match_parent height: 36px }
    }
    HLayout {
        space: 12px
        Button { text: "提交" @click: "on_submit" }
        Button { text: "重置" @click: "on_reset" }
    }
}
```

```rust
#[callback]
async fn on_submit(&mut self) {
    let ok = huiyu_gui_core::ui::widget_factory::WidgetFactory::validate_form_by_ui_name(&self.ui_name);
    debug!("[form] validate = {}", ok);
}
#[callback]
async fn on_reset(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::reset_form_fields_by_ui_name(&self.ui_name);
}
```

| 层级 | 属性 | 说明 |
|------|------|------|
| `Form` | `label-width` | 标签区宽度（默认 80），下发给 FormItem |
| `Form` | `label-position` | `left` / `right` / `top`（默认 right），下发 |
| `Form` | `inline` | 表单项横向排列 |
| `Form` | `show-message` / `hide-required-asterisk` | 错误提示 / 必填星号开关，下发 |
| `FormItem` | `label` / `prop` | 标签文本 / 字段绑定名 |
| `FormItem` | `required` | 必填（空值报错） |
| `FormItem` | `type` | 类型校验：`number`/`email`/`url`/`phone`/`date` |
| `FormItem` | `pattern` | 正则校验 |
| `FormItem` | `min` / `max` | 数值或长度范围 |
| `FormItem` | `min-length` / `max-length` | 字符长度范围 |
| `FormItem` | `message` | 自定义错误消息 |

- 自动校验：字段失焦（`@blur`）/ 值改变（`@change`）时按规则校验并在字段下方显示红字错误，并在对应 `FormItem` 上派发 `@validate` 事件（`event.value` 是否通过、`event.item_data` 为 prop、`event.old_value` 为错误消息）。
- 命令式 API（`WidgetFactory::*_by_ui_name`）：`validate_form_by_ui_name`（整体校验，返回是否全通过）、`reset_form_fields_by_ui_name`（还原初始值并清除错误）、`clear_form_validate_by_ui_name`（仅清除错误提示）。
- 支持字段控件：`Input` / `TextArea` / `Select` / `CheckBox` / `Switch`。

---

## 8. 典型模式小结

1. **滚动长页面**：将 `ScrollView` 直接置于 `Window` 下并 `match_parent`，把所有内容塞进去，滚动条统一在最右边缘。
2. **列表/表格数据**：Rust 侧用 `Vec<T>` + `#[derive(FieldAccessor)]` 准备数据，UI 里 `data: {{字段}}`，模板中用 `$字段` / `$index`。
3. **选择器选项**：用 `Vec<Option>` + `#[derive(SelectOption)]`（`#[label]`/`#[value]`），`options: {{字段}}`。
4. **动态改样式**：在 `@change` 回调里用 `set_widget_attr(widget_id, "属性", 值)` 实时改组件外观。
5. **弹窗/通知**：`Dialog`/`Popup` 默认 `visible: false`，按钮回调里 `show_dialog_by_ui_name` / `show_popup_by_ui_name` 触发；通知用 `Application::notification(...)`。
