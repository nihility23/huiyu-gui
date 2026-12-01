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

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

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
