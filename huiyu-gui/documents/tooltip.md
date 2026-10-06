# Tooltip 文字提示

## 概述

文字提示（Tooltip）在目标区域旁弹出简短说明文本，带指向箭头，通过 **Overlay 层**渲染并可覆盖兄弟组件。支持 12 个方向定位、显示延迟、淡入动画和窗口边界自动修正。可在 `.ui` 文件中通过 `Tooltip` 标签声明。

## 代码演示

### 基础用法

```qml
Tooltip {
    text: "这是一个按钮的提示"
    direction: top
    delay: 500
}
```

### 指定方向与间距

```qml
Tooltip {
    text: "右下角提示"
    direction: bottom-right
    gap: 10
    font-size: 13
    max-width: 200
}
```

## Tooltip Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 提示文本 | string | — | `""` |
| direction | 相对目标的弹出方向 | string | top / top-left(tl) / top-right(tr) / bottom(b) / bottom-left(bl) / bottom-right(br) / left(l) / left-top(lt) / left-bottom(lb) / right(r) / right-top(rt) / right-bottom(rb) | top |
| delay | 显示延迟（毫秒） | number | — | 500 |
| gap | 提示框与目标的间距（px） | number | — | 8 |
| max-width | 文本最大宽度（超出换行） | number (px) | — | 300 |
| font-size | 文字字号 | number (px) | — | 12 |
| background-color | 可见目标框背景色（设置后把悬停锚点区域画出来，否则不可见） | string | 颜色值 | — |
| target-text | 目标框内显示文本（提示用户在哪里悬停） | string | — | — |
| target-text-color | 目标框文字颜色 | string | 颜色值 | — |

## Tooltip API

| 方法 | 说明 | 返回 |
|------|------|------|
| `show_at(x, y, w, h, text)` | 在指定目标区域旁显示提示（触发淡入） | — |
| `hide()` | 隐藏并重置淡入状态 | — |
| `update()` | 推进淡入动画（每帧调用） | — |
| `get_opacity()` | 当前淡入透明度（0~1） | `f32` |
| `create_overlay_entry(source_id)` | 生成 Overlay 渲染条目 | `OverlayEntry` |
| `registry.show_tooltip(widget_id)` | 由回调按 ID 触发显示 | — |

::: warning 注意
- Tooltip 的 `x/y/width/height` 表示**目标区域**（锚点），提示框实际位置依 `direction` 环绕该区域计算。
- 淡入按帧递增 `0.1`，约 10 帧到全不透明；隐藏后立即复位。
- 超出窗口边界时会自动向内修正位置。
- 文本宽度按字符数估算并受 `max-width` 限制，超出换行；背景/边框/文字/箭头颜色取自内置深色配色，当前 DSL 不解析颜色属性。
- Tooltip 的 Overlay `click_fn` 恒返回 `false`，即不拦截鼠标点击；Overlay 层对悬停与点击均穿透，不影响下方组件交互。
- 在 ScrollView 内声明时，悬停目标区即注册气泡 Overlay（**不受视口裁剪**，可浮出容器边缘）；离开目标区/移出容器时自动注销，内容滚动时也会强制注销。
:::

## 相关组件

- [Popup 弹出面板](popup.md)
