# Carousel 轮播图

## 概述

轮播图（Carousel）以走马灯形式在多个内容项之间切换，支持左右箭头手动切换、底部指示点跳转、页码显示与自动播放。它实现了 `Widget` trait，可在 `.ui` 文件中通过 `Carousel` 标签声明，子项使用 `CarouselItem` 描述每一页的内容——既可为**纯文本**，也可为**图片**（配 `image`/`src` 时铺满轮播区域，文本作为叠加标题）。

## 代码演示

### 基础轮播

```qml
Carousel {
    width: 400px
    height: 240px
    CarouselItem { content: "第一张幻灯片" }
    CarouselItem { content: "第二张幻灯片" }
    CarouselItem { content: "第三张幻灯片" }
}
```

### 自动播放

`autoplay: true` 开启自动轮播，`interval` 设置每页停留毫秒数（默认 3000）。

```qml
Carousel {
    width: 400px
    height: 240px
    autoplay: true
    interval: 2000
    CarouselItem { text: "Banner A" }
    CarouselItem { text: "Banner B" }
}
```

### 图片轮播

`CarouselItem` 配上 `image`（或 `src`）即成为图片幻灯片：图片以 **Cover** 方式铺满轮播区域（等比放大并裁剪溢出），`text` 作为叠加在左下角的标题，页码显示在右下角。路径解析与 `Image` 控件一致（引用串写 `assets/...`，如 `assets/image/a.jpg`；运行期由 `FsAssetProvider` 依次按工作目录、exe 各级祖先、各成员 crate 内 `assets/` 解析——资源已随应用 crate 归档在 `<crate>/assets/`）。

```qml
Carousel {
    width: 420px
    height: 220px
    autoplay: true
    interval: 2000
    CarouselItem { text: "风景 A" image: "assets/image/a.jpg" }
    CarouselItem { text: "图标 B" image: "assets/image/b.png" }
    CarouselItem { text: "鹦鹉" image: "assets/image/yingwu.png" }
}
```

## Carousel Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| autoplay | 是否自动轮播 | boolean | true / false | false |
| interval | 自动轮播间隔（毫秒） | number | — | 3000 |

### CarouselItem Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| content | 该页显示的内容文本（`text` 的别名） | string | — | `""` |
| text | 同 `content`；图片幻灯片时作为叠加标题 | string | — | `""` |
| image | 图片路径；设置后该页为图片幻灯片（Cover 铺满） | string | — | 无 |
| src | 同 `image` | string | — | 无 |

## Carousel API

| 方法 | 说明 |
|------|------|
| `add_item(content)` | 追加一个纯文本轮播项 |
| `add_image_item(content, src)` | 追加一个图片轮播项（加载失败时退化为文本项） |
| `set_autoplay(enabled)` | 开关自动播放 |
| `set_autoplay_interval(ms)` | 设置轮播间隔 |
| `next()` / `prev()` | 切换到下一页 / 上一页（循环） |
| `go_to(index)` | 跳转到指定页 |
| `update()` | 依据间隔推进自动播放（每帧调用） |
| `handle_click(mx, my)` | 处理箭头/指示点点击，返回是否切换 |
| `get_current_item()` / `get_item_count()` | 获取当前项 / 总项数 |

## Carousel Events

Carousel 不派发 DSL 事件；切换通过点击箭头/指示点或自动播放内部处理。

::: warning 注意
- 文本幻灯片每页内容为**纯文本**（居中显示）并叠加页码 `n/总数`；图片幻灯片以 Cover 铺满轮播区域，标题叠加在左下、页码在右下。
- 图片在组件构建时一次性解码为 RGBA 并共享持有；路径不存在时自动退化为文本幻灯片并打印警告。
- 指示点仅在项数大于 1 时显示；箭头始终显示，点击循环切换。
- 自动播放依赖 `update()` 被周期性调用（渲染循环内驱动）。
:::

## 相关组件

- [Image 图片](image.md)
- [ScrollView 滚动容器](scrollview.md)
