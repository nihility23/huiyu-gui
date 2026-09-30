# Link 文字链接

## 概述

文字链接（Link）是一组文字形式的超链接操作，用于引导用户跳转或触发动作。相比按钮，它更轻量、更适合嵌入文本流中。支持多种语义类型、下划线开关、禁用状态，以及悬停自动变色。

## 代码演示

### 基础用法

`text` 定义链接文字，`@click` 绑定点击回调。

```qml
Link {
    text: "查看更多"
    width: 90px
    height: 32px
    @click: "on_link_click"
}
```

```rust
#[callback]
async fn on_link_click(&mut self) {
    info!("[link] 链接被点击");
}
```

### 语义类型

`type` 属性设置链接的主题色，悬停时自动向亮色过渡（`default` 悬停变主色蓝）。

```qml
Link { text: "默认"   type: "default" }
Link { text: "主要"   type: "primary" }
Link { text: "成功"   type: "success" }
Link { text: "信息"   type: "info" }
Link { text: "危险"   type: "danger" }
Link { text: "警告"   type: "warning" }
```

### 下划线与禁用

`underline: false` 隐藏下划线；`disabled: true` 置灰且不可点击。

```qml
Link {
    text: "无下划线"
    underline: false
    type: "primary"
}
Link {
    text: "已禁用"
    disabled: true
}
```

### 图标与自定义颜色

`icon` 在文字前绘制一个图标字形；`color` 显式覆盖文字颜色（优先级高于 `type`）。

```qml
Link {
    text: "编辑"
    icon: "✎"
    type: "primary"
}
Link {
    text: "自定义色"
    color: "#ff5500"
}
```

## Link Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 链接文字 | string | — | — |
| type | 语义主题色 | string | default / primary / success / info / danger / warning | default |
| underline | 是否显示下划线 | boolean | true / false | true |
| disabled | 是否禁用（置灰、不可点击） | boolean | true / false | false |
| icon | 文字前的图标字形 | string | — | — |
| href | 跳转地址（仅作数据记录，由业务在回调中处理） | string | — | — |
| color | 显式文字颜色，覆盖 `type` | string | 颜色值 | — |
| font-size | 文字字号 | number (px) | — | 14 |
| width / height | 点击命中区域尺寸 | number (px) | — | — |

运行期可通过 `set_widget_attr` 动态修改：`text` / `type` / `underline` / `disabled` / `color` / `href` / `font-size`。

## Link Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @click | 链接点击时触发（禁用状态不触发） | 可无参，或接收 `&Event`（含 `widget_id`） |

## 相关组件

- [Button 按钮](button.md)
- [Label 文本标签](label.md)
