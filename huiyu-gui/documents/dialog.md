# Dialog 对话框

## 概述

对话框（Dialog）是在保留当前视图的情况下打开一个模态窗口，常用于确认、提示或表单录入。Dialog 属于 Overlay 浮层，放在 `Window` 下（而非 ScrollView 内），不随滚动偏移。

## 代码演示

### 基础用法

声明时默认隐藏（`visible: false`），由按钮回调触发显示。

```qml
Window {
    # ... 页面内容
    Dialog {
        x: 300
        y: 200
        width: 360
        height: 240
        title: "Dialog Title"
        content: "This is a modal dialog with all components demo."
        modal: true
        visible: false
    }
}
```

```rust
#[callback]
async fn show_dialog(&mut self) {
    huiyu_gui_core::common::global_api::show_dialog_by_ui_name(&self.ui_name);
}
```

::: tip 提示
上述 `show_dialog_by_ui_name` 按当前视图的 `.ui` 文件定位其中声明的 Dialog。若视图中声明了多个 Dialog，配合 `visible` 属性的运行期更新（`set_widget_attr(widget_id, "visible", "true")`）控制具体弹窗。
:::

## 按名称打开 / 关闭

给 `Dialog` 写 `name:` 后，可用**按名**的开关 API 精确控制某个对话框（区别于会忽略名称、只命中第一个 Dialog 的 `*_by_ui_name`）。这与 `Popup` / `FloatLayout` / `SpeedDial` 的按名口径一致：

```qml
Dialog {
    name: "user_editor"
    title: "新增用户"
    # ...
}
```

```rust
// 打开：注册 Overlay 并显示同名 Dialog
huiyu_gui_core::common::global_api::show_dialog_by_name("user_editor");
// 关闭：注销 Overlay 并隐藏
huiyu_gui_core::common::global_api::hide_dialog_by_name("user_editor");
// 切换：当前可见则隐藏，反之显示
huiyu_gui_core::common::global_api::toggle_dialog_by_name("user_editor");
```

| 全局 API | 作用 |
|----------|------|
| `show_dialog_by_name(name)` | 打开 `name` 匹配的 Dialog |
| `hide_dialog_by_name(name)` | 关闭 `name` 匹配的 Dialog |
| `toggle_dialog_by_name(name)` | 切换 `name` 匹配的 Dialog 显隐 |

底层链路：`WidgetRegistry::find_dialog_id_by_name(name)` 逐个比对 `Dialog.name` 命中 widget id，再转 `show_dialog` / `hide_dialog` / `toggle_dialog`（后者读 `is_visible` 决定方向）。门禁测试：`create_widget_reads_dialog_name`、`find_dialog_by_name_show_hide_toggle`（widget_trait.rs）。

## Dialog Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗位置（相对窗口） | number (px) | — | — |
| width / height | 弹窗尺寸 | number (px) | — | — |
| name | 组件名称标识（供按名显隐，见下文「按名称打开 / 关闭」） | string | — | "" |
| title | 标题栏文字 | string | — | — |
| content | 内容文本 | string | — | — |
| modal | 是否模态（阻塞底层交互） | boolean | true / false | true |
| visible | 是否可见 | boolean | true / false | false |
| show-buttons | 是否显示内置「确定/取消」按钮；`false` 时内容区铺满（做成全自定义） | boolean | true / false | true |
| closable | 是否显示并启用右上角 × 关闭按钮；`false` 时隐藏（遮罩 / 内置按钮关闭不受影响） | boolean | true / false | true |
| mask-closable | 点击遮罩（对话框外部）是否关闭；`false` 时只能走 × / 内置按钮关闭 | boolean | true / false | true |

## Dialog Events

`Dialog` 在关闭时**同时**派发一个通用 `@click`（携带结果字符串）和一个语义化事件 `@confirm` / `@cancel` / `@close`（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @confirm | 点击**确认**按钮关闭时 | 无 value |
| @cancel | 点击**取消**按钮关闭时 | 无 value |
| @close | 点击**关闭(X)按钮**或点击模态蒙版关闭时 | 无 value |
| @click | 上述任一关闭动作都会**额外**派发 | `event.value` = `"confirm"` / `"cancel"` / `"close"` |

```qml
Dialog {
    title: "提示"
    content: "确认删除？"
    visible: {{show}}
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    @close:   "on_dialog_close"
}
```

```rust
// 语义化事件：分别在确认 / 取消 / 关闭时触发，无需判断 value
#[callback]
async fn on_dialog_confirm(&mut self) {
    info!("用户点击确认");
    // ... 执行确认逻辑，并关闭弹窗
}

#[callback]
async fn on_dialog_cancel(&mut self) {
    info!("用户点击取消");
}

#[callback]
async fn on_dialog_close(&mut self) {
    info!("用户关闭弹窗");
}
```

::: tip
- `@confirm` / `@cancel` / `@close` 三者互斥，一次关闭只会触发其中之一；它们与 `@click` **同时**派发，可按需选用（用 `@click` + `value` 一个回调处理，或用三个语义化回调分别处理）。
- 关闭后如使用 `visible` 双向绑定，需在回调里把绑定的 `show` 字段置为 `false` 以同步模型状态。
:::

## 关闭路径锁定（closable / mask-closable）

Dialog 有三条用户关闭途径：右上角 ×、内置「确定/取消」按钮、点遮罩（模态/非模态都点外关）。两个开关分别锁住「×」与「点遮罩」，便于做强制确认类弹窗：

```qml
Dialog {
    title: "操作确认"
    closable: false       # 隐藏并禁用右上角 ×（禁用时 × 区域放行给标题栏拖拽）
    mask-closable: false  # 点遮罩不再关闭（吞掉点击，保持显示）
    show-buttons: true    # 只留「确定/取消」按钮这条关闭途径
    @confirm: "on_force_confirm"
}
```

- `closable: false` 只隐藏 ×：内置按钮与点遮罩仍可关闭；配合 `show-buttons: false` + `mask-closable: false` 可做成**只能由程序关闭**的弹窗（显隐走 `visible` 绑定 / `set_widget_attr`）。
- `mask-closable: false` 不影响 × 与内置按钮：模态与非模态的点外关闭统一由它管（命名对齐 Drawer 的 `close-on-click-modal`，`modal` 本身是渲染语义不做关闭开关）。
- 门禁测试：`default_close_paths_work`、`closable_false_blocks_close_button_click`、`mask_closable_false_blocks_outside_click_but_x_still_closes`（dialog.rs）。

## 自定义内容（对话框内放表单）

除纯文本 `content` 外，`Dialog` 支持在 DSL 中声明**子组件**作为可交互内容区（如对话框内嵌表单）。子组件由 Dialog 内部布局并持有，在 Overlay 层内随面板渲染，点击 / 键盘 / 输入法事件从主注册表下钻转发进 Dialog 内容子件。

### 用法

在 `Dialog { }` 内声明一个容器（单子容器直接采用，多个子节点隐式按竖向堆叠排布），容器内放交互子件：

```qml
Dialog {
    title: "新增用户"
    width: 40%
    height: 46%
    modal: true
    visible: {{dlg_visible}}
    show-buttons: true
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "姓名：" }
        Input    { placeholder: "请输入姓名" text: {{dlg_name}} }
        CheckBox { text: "启用" checked: {{dlg_enabled}} }
        Button   { text: "内部提交" @click: "on_dlg_inner_submit" }
    }
}
```

```rust
// 内容子件的 {{}} 双向绑定会回写到模型；内部 Button 的 @click 走事件 value 冒泡命中本回调
#[callback]
async fn on_dlg_inner_submit(&mut self) {
    info!("提交 name={:?} enabled={}", self.dlg_name, self.dlg_enabled);
}
```

### 支持的内容子组件（v1）

- 交互型：`Input`、`TextArea`、`Button`、`CheckBox`、`Switch`、`Radio`、`Slider`
- 展示型：`Label`、`Image`
- 容器型：`VLayout`、`HLayout`、`Box`（复用竖 / 横堆叠布局）

### 事件与数据绑定

| 内容子件 | 事件 | 派发方式 |
|----------|------|----------|
| Button | `@click` | 以 DSL 声明的 handler 名作为事件 `value` 冒泡，命中对应回调 |
| CheckBox / Switch / Radio / Slider | `@change` | 按子件 `component.id` 注册回调 |
| Input / TextArea | `@input` | 按子件 `component.id` 注册回调 |
| `{{}}` 绑定 | text / checked 等 | 与主注册表内组件一致：模型→视图经 `set_widget_attr` 下钻写入；视图→模型经输入绑定回写 |

::: warning v1 限制
- Dialog 内**不支持**再嵌套自绘 Overlay 组件（`Select` / `DatePicker` / `ColorPicker` / `Cascader` / `TreeSelect` / `ContextMenu` 等），存在 overlay-on-overlay 的坐标 / 层级风险，后续版本再议。
- 内容子件不进入主 `WidgetRegistry`，故依赖全局遍历的编排（如表单校验 `register_form_item`）对其静默不生效。
- 窗口 resize 触发整树重建后，内容子件的运行期交互态（焦点、临时输入等）会重置。
:::

## 内容子件按 id 寻址

对话框内容子组件不进主注册表，但**只要写了 `id:`，就能被 `global_api::with_widget_by_id`
命中** —— 内容子在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。内容不在脏区体系内，
命中后走整帧重绘；`build_content_children` 重建内容后旧 `id` 立即失效。

## 模态焦点域（M33·K2）

Dialog 打开时，键盘焦点被**封闭**在其作用域内：`Tab`/`Shift-Tab` 只在弹窗内可聚焦件循环、出不去；
关闭（含 `Esc`）后焦点**归还**给打开前的焦点件。嵌套弹窗由模态栈逐层各压各弹。内容子件（不在主注册表）
的可聚焦 id 经 `Widget::focusable_inner_ids` 钩子纳入作用域。见 [键盘焦点导航 focus_navigation](focus_navigation.md)。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Popup 弹出面板](popup.md)
- [Notification 通知](notification.md)
- [Button 按钮](button.md)
