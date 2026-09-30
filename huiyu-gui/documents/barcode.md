# Barcode 条形码

## 概述

条形码（Barcode，别名 `BarCode` / `BARCODE`）把一段文本编码为一维条码并绘制到组件区域。支持是否显示码文、码文字号与前景 / 背景配色。可在 `.ui` 文件中直接以标签声明。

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
| data | 编码内容（缺失时回退 `value` / `text`） | string | — | — |
| show-text | 是否显示码文 | boolean | true / false | 组件默认 |
| font-size | 码文字号 | number (px) | — | 组件默认 |
| color | 条（前景）颜色 | string | 颜色值 | 组件默认 |
| background-color | 背景颜色 | string | 颜色值 | 组件默认 |

## Barcode Events

Barcode 不派发 DSL 事件；内容更新通过 `{{}}` 绑定或运行期 `set_widget_attr(widget_id, "data", "...")` 触发重编码与重绘。

::: warning 注意
- 一维码仅能编码有限字符集，内容过长或含不支持字符时编码可能失败。
- `width` 需随内容长度留足空间，否则条码会被压缩到难以扫描。
:::

## 相关组件

- [QrCode 二维码](qr_code.md)
- [Image 图片](image.md)
