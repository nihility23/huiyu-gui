

# Switch 开关

## 概述

开关（Switch）用于在两种状态（开 / 关）之间切换，视觉上比复选框更强调"当前状态"。

## 代码演示

### 基础用法

```qml
Switch {
    width: 60px
    height: 36px
    checked: true
    @change: "on_switch_change"
}
```

```rust
#[callback]
async fn on_switch_change(&mut self, event: &Event) {
    info!("[zoo] Switch toggled");
}
```

### 自定义开启色

```qml
Switch {
    width: 60px
    height: 36px
    color: #4caf7d        # 开启态轨道颜色
}
```

### 两侧文字 / 图片标签

开关两侧可挂外部标签：**开态**在右侧显示 `active-*`，**关态**在左侧显示 `inactive-*`（随状态只显示当前一侧，Element UI 风格）。文字与图片可同时给出（图片在左、文字在右），图片按轨道高度等比缩放。

```qml
# 纯文字标签，并自定义文字色与关态轨道色
Switch {
    width: 96px
    height: 32px
    checked: true
    active-text: "开"
    inactive-text: "关"
    text-color: #409eff       # 标签文字颜色
    inactive-color: #f56c6c   # 关态轨道颜色（不写则用内置灰）
    @change: "on_switch_change"
}

# 图片 + 文字混合标签
Switch {
    width: 120px
    height: 32px
    active-image: "assets/image/tool-fill.png"
    active-text: "已就绪"
    inactive-image: "assets/image/folder-fill.png"
    inactive-text: "未就绪"
    @change: "on_switch_change"
}
```

::: warning 残影说明
外部标签绘制在胶囊轨道**之外**，切换时内容会左右移动。带标签的开关在点击切换时会**强制触发一次全量渲染**（清屏 + 重绘父背景），以清除上一状态残留在另一侧的旧标签像素；无标签的开关仍走增量渲染，性能不受影响。
:::

## Switch Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| checked | 初始是否开启 | boolean | true / false | false |
| color | 开启态轨道颜色 | string | 颜色值 | 主题色 |
| inactive-color | 关态轨道颜色 | string | 颜色值 | 内置灰 (rgb 90,90,96) |
| text-color | 标签文字颜色 | string | 颜色值 | 内置灰 (rgb 96,98,102) |
| active-text | 开态标签文字（显示在右侧） | string | — | — |
| inactive-text | 关态标签文字（显示在左侧） | string | — | — |
| active-image | 开态标签图片（显示在右侧，按轨道高缩放） | string | 资源路径 | — |
| inactive-image | 关态标签图片（显示在左侧，按轨道高缩放） | string | 资源路径 | — |
| width / height | 开关尺寸 | number (px) | — | — |


## Switch Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击开关、开/关状态**发生改变**时触发 | `event.value.as_bool()` = 新状态（true/false）；`event.widget_id` |

::: warning 注意
- 仅当切换前后 `checked` 不同才派发 `@change`。Switch 无 `@click` / `@focus` / `@blur`。
- 与 CheckBox 不同：源码中 Switch 的点击处理**未做 disabled 拦截**，若需禁用请自行在回调中判断。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_checked(bool)` | 运行期设置开关态 |
| `toggle()` | 切换开关 |
| `checked`（字段） | 直接读取当前状态 |
| `set_active_text(&str)` / `set_inactive_text(&str)` | 运行期设置两侧标签文字 |
| `set_active_image(&str)` / `set_inactive_image(&str)` | 运行期设置两侧标签图片（内部解码缓存） |
| `set_widget_attr(id, "color", ..)` | 动态改开启态颜色 |
| `set_widget_attr(id, "active-text"/"inactive-text"/"text-color"/"inactive-color", ..)` | 动态改标签文字与颜色 |
| `set_widget_attr(id, "active-image"/"inactive-image", ..)` | 动态改标签图片 |

## 相关组件

- [Checkbox 多选框](checkbox.md)
- [Radio 单选框](radio.md)
