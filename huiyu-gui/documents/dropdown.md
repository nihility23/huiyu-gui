# Dropdown 下拉菜单

## 概述

下拉菜单（Dropdown）由**触发按钮** + **浮层菜单面板**组成。点击（或悬停）触发按钮后，菜单面板以按需 Overlay 浮层方式弹出；点击菜单项后派发 `@command` 事件并携带该项的 `command` 标识值，面板自动收起（可配置 `hide-on-click: false` 保持展开）。

与 [Select](select.md) 的区别：Select 是**选择器**（选中后回显到主体），Dropdown 是**命令菜单**（点击后派发 action，不回显）。与 [ContextMenu](context_menu.md) 的区别：ContextMenu 绑定在右键（`@contextmenu`）上、定位到光标处；Dropdown 绑定在按钮上、定位到按钮下方。

## 代码演示

### 基础用法

```qml
Dropdown {
    label: "操作菜单"
    name: "file_menu"
    DropdownItem { label: "新建"; command: "new" }
    DropdownItem { label: "打开"; command: "open" }
    DropdownItem { label: "保存"; command: "save" }
    @command: "on_dropdown_command"
}
```

```rust
#[callback]
async fn on_dropdown_command(&mut self, event: &Event) {
    let cmd = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[demo] Dropdown command: {}", cmd);
}
```

### 分割按钮模式

`split: true` 将触发按钮分为左侧**主按钮区域**与右侧**箭头区域**：主按钮点击派发 `@click`（不展开菜单），箭头点击展开菜单。

```qml
Dropdown {
    label: "提交"
    split: true
    @click: "on_main_click"
    DropdownItem { label: "直接提交"; command: "submit" }
    DropdownItem { label: "保存草稿"; command: "draft" }
    @command: "on_dropdown_command"
}
```

### 悬停触发

`trigger: "hover"` 切换为鼠标悬停展开（150ms 防抖），移出触发按钮且移出菜单面板后 150ms 自动收起。展开中鼠标在面板内移动不会意外收起；鼠标**移出面板矩形**时高亮行立即归零，不会黏在最后一项上。

```qml
Dropdown {
    label: "更多操作"
    trigger: "hover"
    DropdownItem { label: "编辑"; command: "edit" }
    DropdownItem { label: "删除"; command: "delete"; disabled: true }
    DropdownItem { separator: true }
    DropdownItem { label: "详情"; command: "detail" }
    @command: "on_dropdown_command"
}
```

### 禁用态

整体禁用：`disabled: true`，触发按钮灰显，点击/悬停均不展开。

菜单项逐项禁用：`DropdownItem { disabled: true }`，该项灰显、hover 不高亮、点击不派发 `@command`。

### 长列表限高与滚动

面板一次最多显示 **8 行**（`Dropdown::MAX_DROPDOWN_ROWS`，分割线按自身行高计入），超出即自动限高并启用面板内滚动：

- 光标落在展开的面板上时**滚轮只滚面板**，不会带走被遮在背后的列表 / 页面；
- 面板右侧画一条滚动条提示剩余内容；
- 绘制与命中读同一个滚动偏移，滚到任何位置都能点中画出来的那一行；
- 每次重新展开都回到顶部（上次的滚动位置不跨次沿用）。

```qml
Dropdown {
    label: "国家/地区"
    name: "dd_long"
    width: 160px
    height: 36px
    DropdownItem { label: "中国"; command: "cn" }
    DropdownItem { label: "日本"; command: "jp" }
    # …十余项时面板仍只占 8 行高，其余靠滚轮查看
    @command: "on_dropdown_command"
}
```

### 弹出方位

`placement` 控制面板相对触发按钮的弹出方向：

| 值 | 说明 |
|----|------|
| `bottom`（默认） | 正下方 |
| `bottom-start` | 左下对齐 |
| `bottom-end` | 右下对齐 |
| `top` | 正上方 |
| `top-start` | 左上对齐 |
| `top-end` | 右上对齐 |

**贴屏检测**：面板超出窗口边界时自动处理，纵向首选方位放不下时翻到触发器另一侧，两侧都放不下就夹进可视区；横向右缘越界则左移、左缘越界则右移，四边各留 4px（`Dropdown::VIEWPORT_MARGIN`）。窗口尺寸由注册表在鼠标链上自动注入，无需声明。

## Dropdown Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name | 组件名，供按名 show / hide / toggle | string | — | 空 |
| label | 触发按钮文本 | string | — | 空 |
| icon | 触发按钮图标字形（emoji / unicode 符号） | string | — | 无 |
| trigger | 触发方式 | string | `click` / `hover` | `click` |
| placement | 弹出方位 | string | `bottom` / `bottom-start` / `bottom-end` / `top` / `top-start` / `top-end` | `bottom` |
| size | 尺寸预设 | string | `large` / `default` / `small` | `default` |
| split | 是否为分割按钮模式（左侧主按钮 + 右侧箭头） | boolean | true / false | false |
| hide-on-click | 点击菜单项后是否自动收起面板 | boolean | true / false | true |
| disabled | 整体禁用 | boolean | true / false | false |

## DropdownItem 子项

子节点标签 `DropdownItem`（亦兼容 `Dropdown-Item`），为**数据项**而非真实 Widget（仿 MenuBar 菜单项，由浮层自绘）：

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| label / text | 文本标签 | string | 空 |
| command | 点击后派发的命令标识（经 `@command` 事件的 `event.value` 携带） | string | 空（回退为 `label`） |
| icon | 图标字形 | string | 无 |
| enabled / disabled | 是否可用（false 置灰、悬停不高亮、点击不派发） | boolean | true |
| separator | 是否为分割线：该节点**只画一条横线**，不产出可点菜单项（写了 `label` 也不会落成空白可点行、不会派发空 `command`） | boolean | false |
| divided | 兼容 Element-Plus 写法：在**本项之前**插入一条分割线，本项照常产出、照常可点 | boolean | false |

## Dropdown Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @command | 点击菜单项（该项 `enabled` 为 true） | `event.value` = 该项 `command` 值 |
| @click | 分割按钮模式下点击主按钮区域（`split: true`） | 无 value |
| @visible-change | 面板展开或收起 | `event.value` = `"true"` / `"false"` |

::: warning 注意
- `hide-on-click: true`（默认）时，点击菜单项后面板立即收起；设为 `false` 可保持展开，连续点击多项。
- `disabled: true` 的菜单项不派发 `@command`，hover 不高亮。
- 分割按钮模式下，主按钮区域点击派发 `@click`（不展开菜单），箭头区域点击展开菜单。
- 菜单项（含分割线）多于 8 行时面板自动限高，此时光标落在面板上滚动滚轮只滚面板，不会影响背后内容。
- `separator: true` 与 `divided: true` 语义不同：前者该节点本身就是一条分割线，后者是在本项之前额外插一条线。
:::

## 运行时方法（命令式 API）

经 `WidgetRegistry` 向下转型为 `Dropdown` 后可调用：

| 方法 | 说明 |
|------|------|
| `set_items(Vec<ContextMenuItem>)` | 整体替换菜单项 |
| `add_item(ContextMenuItem)` | 追加一个菜单项（`ContextMenuItem::leaf("新建")` 造叶子项，其 `shortcut` 字段一期兼作 `command` 值） |
| `add_separator()` | 追加一条分割线 |
| `item_count() -> usize` | 菜单项数量（含分割线） |
| `show()` / `hide()` / `toggle()` | 控制面板展开 / 收起 / 切换（展开会回到列表顶部） |
| `is_expanded() -> bool` | 查询当前展开态 |
| `scroll_panel_by(delta) -> bool` | 面板内滚动（`delta > 0` 向后看），返回是否发生位移 |
| `panel_scroll_max() -> f32` | 最大可滚动偏移（内容未超 8 行时为 `0`） |

## 全局 API（global_api）

| 方法 | 说明 |
|------|------|
| `show_dropdown(name)` | 按 `name` 展开下拉菜单面板 |
| `hide_dropdown(name)` | 按 `name` 收起下拉菜单面板 |
| `toggle_dropdown(name)` | 按 `name` 切换下拉菜单显隐 |

::: tip 优先用声明式
常规「随状态显隐」请写 `is_expanded: {{字段}}` 绑定，框架在绑定重放中自动同步。按名命令式 API 供无法用模型字段表达的临时触发场景使用。
:::

## ScrollView 内嵌

Dropdown 可嵌入 [ScrollView](scrollview.md) 内部使用，行为与 [Select 内嵌](select.md) 一致：

- 点击触发按钮正常展开 Overlay 面板（面板以**屏幕坐标**渲染，不随内容滚动）；
- **滚动即收起面板**并注销其 Overlay（口径同 Select / DatePicker / Cascader / TreeSelect / Pagination
  的每页条数下拉）：浮层锚的是屏幕坐标，若放任展开态，内容滚走后面板会悬在原处与触发器脱节，
  且点已滚出的行仍会派发 `@command`。这次收起属宿主侧行为，**不派发** `@visible-change`；
- 内嵌件的 `@command` / `@visible-change` 由 ScrollView 冒泡上抛，事件携带的是**模板 id**
  （DSL 里该 `DropdownItem` 所属 `Dropdown` 的 `id`），不是运行期组件实例 id。

## 相关组件

- [Select 选择器](select.md)
- [ContextMenu 右键菜单](context_menu.md)
- [SpeedDial 悬浮按钮](speed_dial.md)
- [MenuBar 菜单栏](menu_bar.md)
- [Button 按钮](button.md)
