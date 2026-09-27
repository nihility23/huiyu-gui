# Badge 徽标

## 概述

徽标（Badge）用于包裹任意内容（图标、文本、按钮等），并在其**右上角**显示一个标记（数字 / 文字 / 小圆点），常见于消息计数、未读提醒等场景。实现参照 Element UI 的 Badge：标记中心对齐内容右上角，向上、向右各溢出半个标记尺寸。

Badge 是一个**容器**：它的子组件由 Badge 内部创建并渲染（不进入全局组件注册表），以此保证"先画内容、后画徽标标记"的层级顺序。

## 代码演示

### 基础用法

`value` 为徽标显示内容，内部包裹一段 `Label` 作为被标注的内容。

```qml
Badge {
    width: 60px
    height: 36px
    value: "3"
    background-color: #1e1e23
    Label {
        text: "Inbox"
        width: match_parent
        height: match_parent
        h-align: center
        v-align: center
    }
}
```

### 最大值溢出

设置 `max` 后，当 `value` 为数字且超过 `max` 时显示 `{max}+`（下例 value=128 > max=99，显示 `99+`）。

```qml
Badge {
    value: "128"
    max: 99
    Label { text: "Messages" }
}
```

### 小圆点

`is-dot: true` 时以 8px 实心圆点显示，忽略 `value` 文本，适合"仅提示有无"的场景。

```qml
Badge {
    is-dot: true
    Label { text: "Todo" }
}
```

### 主题类型

`type` 指定徽标背景色，可选 `primary` / `success` / `warning` / `info` / `danger`（默认 `danger`）。

```qml
Badge {
    value: "5"
    type: success
    Label { text: "Done" }
}
```

### 自定义颜色

`color` 直接指定徽标背景色，覆盖 `type` 主题色。

```qml
Badge {
    value: "New"
    color: #7c3aed
    Label { text: "Feature" }
}
```

### 交互内容 + 动态计数

Badge 可包裹可交互的 `Button`；`value` 支持 `{{}}` 绑定，随模型字段动态更新。内部 `Button` 的 `@click` 经 Badge 转发，以子组件自身 id 派发事件。

```qml
Badge {
    width: 96px
    height: 36px
    value: {{badge_count}}
    type: primary
    background-color: #1e1e23
    Button {
        text: "Click +1"
        width: match_parent
        height: match_parent
        @click: "on_badge_click"
    }
}
```

```rust
#[callback]
async fn on_badge_click(&mut self) {
    // badge_count 为模型字段，绑定推送到 Badge.value
    let count: i64 = self.badge_count.parse().unwrap_or(0);
    self.badge_count = (count + 1).to_string();
}
```

## Badge Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 徽标显示内容 | string | — | `""`（空则不显示标记） |
| max | 最大值，`value` 为数字且超过时显示 `{max}+` | number | — | 99 |
| is-dot | 是否以小圆点显示 | boolean | true / false | false |
| hidden | 是否隐藏标记（内容仍显示） | boolean | true / false | false |
| type | 主题类型 | string | primary / success / warning / info / danger | danger |
| show-zero | `value` 为数字 0 时是否显示 | boolean | true / false | true |
| color | 自定义徽标背景色（覆盖 `type`） | string | 颜色值 | — |
| font-size | 徽标文字字号 | number (px) | — | 12 |
| background-color | 组件背景色（增量重绘时清除残影） | string | 颜色值 | — |

主题色对照：`primary` #409EFF、`success` #67C23A、`warning` #E6A23C、`info` #909399、`danger` #F56C6C。

## Badge Events

Badge 本身不响应点击、不派发事件。交互事件由被包裹的子组件（如 `Button`）通过 Badge 转发，以**子组件自身 id** 派发（如子 `Button` 的 `@click`）。

::: warning 注意
- 标记是否显示遵循：`hidden` 为真 → 不显示；`is-dot` 为真 → 显示圆点；`value` 为空 → 不显示；`show-zero` 为假且 `value` 是数字 0 → 不显示。
- `max` 溢出仅对**可解析为整数**的 `value` 生效；非数字 `value`（如 `"New"`）原样显示。
- 运行时可经 `{{}}` 绑定动态更新的属性为：`value`、`max`、`is-dot`、`hidden`、`show-zero`、`type`；`color`、`font-size`、`background-color` 仅在构造时读取。
- 标记会溢出子组件自身矩形向上、向右各约半个标记尺寸；在 ScrollView 等容器内做局部重绘时，裁剪区已自动扩展至标记包围盒，避免数字顶部被裁。
:::

## 相关组件

- [Label 文本标签](label.md)
- [Button 按钮](button.md)
- [Image 图片](image.md)
- [ScrollView 滚动容器](scrollview.md)
