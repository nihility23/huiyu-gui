# QrCode 二维码

## 概述

二维码（QrCode）把一段文本编码为二维码并绘制到组件区域。支持纠错等级、留白区（quiet zone）与前景 / 背景配色。可在 `.ui` 文件中直接以标签声明。

## 代码演示

### 基础用法

```qml
QrCode {
    width: 160px
    height: 160px
    data: "https://example.com"
}
```

### 自定义纠错等级与配色

```qml
QrCode {
    width: 200px
    height: 200px
    data: {{qr_text}}          # 支持 {{}} 绑定，字段变化自动重编码
    level: "H"                 # L / M / Q / H
    quiet-zone: 4              # 四周留白模块数
    color: #1a1a1a             # 前景（码点）色
    background-color: #ffffff  # 背景色
}
```

## QrCode Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| data | 编码内容（缺失时依次回退 `value` / `text`） | string | — | `""` |
| level | 纠错等级（别名 `ec-level`） | string | L / M / Q / H | `M` |
| quiet-zone | 四周留白模块数（别名 `margin` / `quiet_zone`） | number | — | `4` |
| color | 前景（码点）颜色（别名 `foreground-color`） | string | 颜色值 | 黑色 `#000000` |
| background-color | 背景颜色 | string | 颜色值 | 白色 `#ffffff` |

> `data` 在构造流程中**最后设置**，以保证按最终的 `level` 与配色进行编码。

## QrCode Events

QrCode 不派发 DSL 事件；内容更新通过 `{{}}` 绑定或运行期 `set_widget_attr(widget_id, "data", "...")` 触发重编码与重绘。

::: warning 注意
- 编码内容长度需与所选纠错等级匹配；内容过长编码失败（或 `data` 为空）时，仅绘制背景而不显示二维码。
- 二维码在组件内按 `min(width, height)` 等比缩放并居中，四周保留 `quiet-zone` 静区以保证可扫描。
- `color` / `background-color` 建议使用对比度足够的深浅组合，保证可扫描性。
:::

## 相关组件

- [Barcode 条形码](barcode.md)
- [Image 图片](image.md)
