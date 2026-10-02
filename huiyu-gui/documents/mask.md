# Mask 遮罩层

## 概述

遮罩（Mask）是一层覆盖在内容之上的**半透明蒙层（scrim）**，仿 Android 中常见的遮罩/引导层语义。典型用途：

- 模态 / 引导态下把底层界面整体压暗，聚焦用户注意力；
- **聚光灯 / 新手引导**：在蒙层中开一块透明**镂空区**（cutout），让目标区域透出并高亮；
- 点击蒙层关闭（`close-on-click`）。

它实现了 `Widget` trait，可通过 `.ui` 文件的 `Mask` 标签声明，是可直接放入布局树的独立组件（不同于 [Dialog](dialog.md) 内置的遮罩）。绘制时用 `Rectangle` 填充蒙层色，镂空区通过「上下左右四条带」铺满除孔以外的区域，孔内保持透明（透出下方内容）。

::: warning 布局与叠放
本框架为**单渲染通道**、布局容器按顺序排布（无 z 轴重叠层）。因此遮罩默认填充**其自身分配到的布局矩形**：要压暗某个区域，把 `Mask` 作为该区域容器（如 `BoxLayout`）的、铺满 `match_parent` 的子节点即可盖住容器背景。若需覆盖整屏内容，请让 `Mask` 占据覆盖范围（`width/height: match_parent`）并声明在其要压暗的内容**之后**，使其绘制在上方。
:::

## 代码演示

### 半透明压暗蒙层

```qml
BoxLayout {
    width: 320px
    height: 140px
    background-color: #409EFF
    border-radius: 8px
    Mask {
        width: match_parent
        height: match_parent
        color: #00000099     # 半透明黑（含 alpha）
        radius: 8px          # 遮罩自身圆角
    }
}
```

### 聚光灯镂空蒙层

```qml
Mask {
    width: match_parent
    height: match_parent
    color: #000000cc
    close-on-click: true      # 点击蒙层关闭
    @close: "on_mask_close"   # 关闭时派发的回调
    MaskCutout {
        x: 90px
        y: 50px
        width: 140px
        height: 80px
        radius: 6px
        border-color: #ffffff
        border-width: 2px
    }
}
```

`MaskCutout` 的 `x` / `y` 为**相对遮罩左上角**的偏移；镂空矩形内部不填充蒙层色，从而透出下方内容。`radius` 仅用于在镂空四周绘制圆角高亮描边（因渲染层只支持矩形裁剪，镂空本身为直角）。

### 运行时显示 / 隐藏

通过 `{{}}` 绑定 `visible`，或在 Rust 侧经注册表拿到 `Mask` 调用 `show()` / `hide()`：

```rust
mask.set_attr("visible", "false"); // 隐藏（不绘制也不拦截点击）
mask.show();                        // 显示
```

## Mask Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | 遮罩标识 | string | — | 空 |
| color / background-color | 蒙层颜色（含 alpha，`#RRGGBBAA`） | string | 颜色值 | `#0000008C`（rgba(0,0,0,140)） |
| radius | 遮罩自身圆角 | number (px) | — | 0 |
| close-on-click | 点击蒙层是否关闭（隐藏）自身 | bool | true / false | false |
| visible | 是否显示；false 时不绘制也不拦截点击 | bool | true / false | true |

## MaskCutout（子节点，可选，至多一个）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| x / y | 相对遮罩左上角的偏移 | number (px) | 0 |
| width / height | 镂空尺寸 | number (px) | 0 |
| radius | 镂空高亮描边圆角（仅装饰） | number (px) | 0 |
| border-color | 镂空高亮描边颜色 | string | 无（不描边） |
| border-width | 镂空高亮描边宽度 | number (px) | 0 |

## 事件

| 事件 | 触发时机 |
|------|----------|
| `@click` | 点击落在可见遮罩范围内时派发；同时拦截该点击，不再传播到遮罩下方的组件 |
| `@close` | 仅当 `close-on-click: true` 且被点击关闭时，在 `@click` 之后额外派发 |

## Mask API

| 方法 | 说明 |
|------|------|
| `new(x, y, width, height)` | 创建遮罩（默认半透明黑、可见、不点击关闭） |
| `show()` / `hide()` | 显示 / 隐藏 |

::: warning 注意
- 命中拦截优先于普通组件点击：点击被可见遮罩覆盖的区域时，`Mask` 会拦截该点击（底层组件收不到），并在 `close-on-click` 为真时隐藏自身。
- 事件顺序：`Mask` 的点击拦截发生在 Dialog / Popup 等 Overlay 命中之后、普通组件点击之前，因此位于遮罩之上的浮层仍优先响应。
- 镂空区为直角矩形（渲染层仅支持矩形裁剪）；`MaskCutout.radius` 只影响高亮描边的圆角外观。
- 位于 ScrollView 内部的 `Mask` 能正常渲染，但其点击拦截依赖 ScrollView 的内容点击转发，行为可能与顶层 `Mask` 不同。
:::

## 相关组件

- [Dialog 对话框](dialog.md)（内置遮罩 + 模态内容）
- [Popup 弹出面板](popup.md)
- [Surface 曲面](surface.md)
