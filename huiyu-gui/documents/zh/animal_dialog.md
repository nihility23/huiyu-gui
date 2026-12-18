# AnimalDialog 动物选择对话框

## 概述

动物选择对话框（AnimalDialog）是一个模态对话框组件，供用户从预定义动物列表中选择一项。它继承 Dialog 的遮罩 + 标题栏 + 按钮布局范式：列表项以图标字符、名称、描述三行展示，选中项以半透明蓝色高亮，底部提供 Cancel / OK 两个操作按钮，确认后通过 `AnimalDialogResult::Ok(index)` 返回选中索引。

::: tip DSL 支持
AnimalDialog **是 DSL 组件**，可在 `.ui` 中以 `AnimalDialog` 标签声明（缺省尺寸宽 420、高 360），子项 `AnimalOption` 逐个声明可选项（`name` / `icon` 取首字符 / `description`）。声明后默认隐藏，由命令式 `global_api::show_animal_dialog_by_ui_name` 触发显示。它是一个演示性的专用对话框，业务上通常用 [MessageBox](message_dialog.md) 或 [Select](select.md) 替代。
:::

### DSL 用法

```qml
Window {
    # ... 页面内容
    AnimalDialog {
        title: "Choose a pet"
        AnimalOption { name: "Cat"  icon: "🐱" description: "Friendly and independent" }
        AnimalOption { name: "Dog"  icon: "🐶" description: "Loyal companion" }
    }
}
```

```rust
#[callback]
async fn choose_pet(&mut self) {
    huiyu_gui_core::common::global_api::show_animal_dialog_by_ui_name(&self.ui_name);
}
```

## AnimalDialog DSL Attributes

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| width / height | 弹窗尺寸（≤1 时回退默认） | number (px) | 420 × 360 |
| title | 标题栏文字 | string | `"Select Animal"` |

### AnimalOption（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| name | 动物名称（为空则忽略该项） | string |
| icon | 图标字符（仅取首字符） | string |
| description | 描述文本 | string |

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

## 代码演示

```rust
use huiyu_gui_core::component::widget::animal_dialog::{AnimalDialog, AnimalDialogResult};

let mut dlg = AnimalDialog::new(100.0, 100.0, 360.0, 300.0)
    .with_title("Choose a pet");
dlg.add_animal("Cat", '🐱', "Friendly and independent");
dlg.add_animal("Dog", '🐶', "Loyal companion");

dlg.show();                 // 显示并复位选择状态
dlg.select_animal(1);       // 选中第 2 项
dlg.confirm();              // 确认 → result = Some(Ok(1))，并隐藏

match dlg.result {
    Some(AnimalDialogResult::Ok(idx)) => println!("selected {}", idx),
    Some(AnimalDialogResult::Cancel) => println!("canceled"),
    None => {}
}

dlg.render(render);
```

## AnimalOption 结构

| 字段 | 说明 | 类型 |
|------|------|------|
| `name` | 动物名称 | String |
| `icon` | 图标字符 | char |
| `description` | 描述文本 | String |

`AnimalOption::new(name, icon, description)` 创建实例。

## AnimalDialogResult 枚举

| 变体 | 说明 |
|------|------|
| `Ok(usize)` | 用户确认，携带选中项索引 |
| `Cancel` | 用户取消 |

## AnimalDialog 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `x` / `y` | 对话框左上角坐标 | f32 | 由 `new` 传入 |
| `width` / `height` | 对话框宽高 | f32 | 由 `new` 传入 |
| `is_visible` | 是否可见 | bool | `false` |
| `is_modal` | 是否模态（显示半透明遮罩） | bool | `true` |
| `title` | 标题文本 | String | `"Select Animal"` |
| `animals` | 可选动物列表 | `Vec<AnimalOption>` | `[]` |
| `selected_animal` | 当前选中索引 | `Option<usize>` | `None` |
| `result` | 操作结果 | `Option<AnimalDialogResult>` | `None` |
| `is_focused` | 是否获得焦点 | bool | `false` |

## AnimalDialog API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建对话框 | `AnimalDialog` |
| `with_title(title)` | 设置标题（链式调用） | `AnimalDialog` |
| `add_animal(name, icon, description)` | 追加一个可选项 | — |
| `show()` | 显示并复位 `selected_animal` / `result` | — |
| `hide()` | 隐藏对话框 | — |
| `select_animal(index)` | 选中指定索引（越界忽略） | — |
| `confirm()` | 若有选中项则置 `result = Ok(index)` 并隐藏 | — |
| `cancel()` | 置 `result = Cancel` 并隐藏 | — |
| `render(render)` | 渲染遮罩/主体/边框/标题栏/列表项/按钮 | — |

::: warning 注意
- 仅 `is_visible == true` 时 `render` 才绘制内容。
- 模态遮罩当前固定绘制为 `800×600` 的半透明黑色矩形（`rgba(0,0,0,180)`），并非按实际窗口尺寸自适应。
- 列表项高度固定 `40px`，从标题栏下方 40px 起依次排列；选中项背景为 `rgba(100,150,250,80)`。
- `confirm()` 仅在已有选中项时才写入结果，否则无副作用；按钮点击的事件派发需由外部交互逻辑接入。
- 配色默认为内置深色方案，可用属性覆写：`bg-color`（面板底色）、`border-color`（边框）、`title-color`（标题文字）、`item-color`（选项文字）、`accent-color`（强调色，用于隔行淡底）。未声明的属性保持内置默认值。
:::

## 相关组件

- [Dialog 对话框](dialog.md)
- [MessageDialog 消息框](message_dialog.md)
- [Select 选择器](select.md)
