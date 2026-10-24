# Image 图片

## 概述

图片（Image）组件用于加载并显示图片，支持多种缩放填充模式（`fit`），与 CSS `object-fit` 语义对齐。

## 代码演示

### 基础用法

```qml
Image {
    width: 160px
    height: 120px
    src: "assets/image/a.jpg"
    fit: fill
}
```

### 圆角与边框

```qml
Image {
    src: "assets/image/b.png"
    width: 160px
    height: 120px
    fit: cover
    border-radius: 8px
    border-color: #888888
    background-color: #2a2a30    # 图片未铺满时的底色
}
```

### 填充模式

```qml
Image { src: "assets/image/a.jpg" fit: contain }
Image { src: "assets/image/a.jpg" fit: cover }
Image { src: "assets/image/a.jpg" fit: fit-width }
Image { src: "assets/image/a.jpg" fit: none }   # 原尺寸居中，超出容器部分裁剪
```

## Image Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 图片路径 | string | — | — |
| fit | 缩放填充模式 | string | 见下表 | fill |
| border-radius | 圆角半径 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| background-color | 背景色（留白区域） | string | 颜色值 | — |

### fit 可选值

| 值 | 说明 |
|----|------|
| fill | 拉伸填满（可能变形） |
| contain | 等比缩放，完整显示（留白） |
| cover | 等比缩放，裁剪填满 |
| fit-width | 按宽度适配 |
| fit-height | 按高度适配 |
| scale-down | 在 contain 与原图尺寸之间取较小者 |
| none | 原始尺寸显示，不缩放，居中；超出显示区域的部分裁剪掉 |

## 相关组件

- [Label 文本标签](label.md)
- [Loading 加载中](loading.md)
