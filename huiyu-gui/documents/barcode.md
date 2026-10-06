# Barcode 条形码

## 概述

条形码（Barcode）把一段文本编码为 **Code 128（Code Set B）** 一维条码并绘制到组件区域——纯 Rust 自包含编码，覆盖全部可打印 ASCII（32–127）。支持是否显示码文、码文字号与前景 / 背景配色。可在 `.ui` 文件中直接以标签声明。

## 代码演示

### 基础用法

```qml
Barcode {
    width: 240px
    height: 80px
    data: "123456789012"
}
```

### 自定义配色与码文显示

```qml
Barcode {
    width: 300px
    height: 100px
    data: {{barcode_text}}     # 支持 {{}} 绑定
    show-text: true            # 是否在条码下方显示原文
    font-size: 14              # 码文字号
    color: #000000             # 条（前景）色
    background-color: #ffffff  # 背景色
}
```

## Barcode Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 编码内容（缺失时依次回退 `value` / `text`） | string | — | `""` |
| show-text | 是否在条码下方显示原文（别名 `show_text`） | boolean | true / false | `true` |
| font-size | 码文字号 | number (px) | — | `12` |
| color | 条（前景）颜色（别名 `bar-color`） | string | 颜色值 | 黑色 `#000000` |
| background-color | 背景颜色 | string | 颜色值 | 白色 `#ffffff` |

## Barcode Events

Barcode 不派发 DSL 事件；内容更新通过 `{{}}` 绑定或运行期 `set_widget_attr(widget_id, "data", "...")` 触发重编码与重绘。

::: warning 注意
- 采用 Code 128 Code Set B，仅覆盖可打印 ASCII（32–127）；超出范围的字节会被替换为空格后再编码，不保证还原原字符。
- 条码整体在组件内水平居中、左右各留 4px 边距，按模块数自适应缩放；`width` 需随内容长度留足空间，否则模块宽度过小难以扫描。
:::

## 相关组件

- [QrCode 二维码](qr_code.md)
- [Image 图片](image.md)
