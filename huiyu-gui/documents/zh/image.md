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
    background-color: #2a2a30    # 留白区域的底色；不声明时位图就绪后不铺任何底
}
```

### 填充模式

```qml
Image { src: "assets/image/a.jpg" fit: contain }
Image { src: "assets/image/a.jpg" fit: cover }
Image { src: "assets/image/a.jpg" fit: fit-width }
Image { src: "assets/image/a.jpg" fit: none }   # 原尺寸居中，超出容器部分裁剪
```

## Icon 图标

`Icon` 是「单色图标位」的语义标签，与 `Image` **同源渲染**——建件期直接复用同一个 `Image` 实例与整条
解码 / 缩放 / 缓存 / 渲染管线，不强行为图标复制第二套绘制代码。与 `Image` 的差别只在缺省 `fit`：

| 项 | Image | Icon |
|----|-------|------|
| 缺省 `fit` | `fill` | `contain`（`Icon { src, tint }` 开箱即用） |
| 其余属性 | — | 与 `Image` 完全同口径 |

```qml
Icon { src: "assets/image/icons/star.svg" tint: "#FF7A29" width: 20px height: 20px }
Icon { src: "assets/image/add-2.png" tint: "#409EFF" rotate: 90 }
```

支持属性：`src`、`fit`（contain / cover / fill / fit-width / fit-height / scale-down / none，未知值回落 `contain`）、
`tint`、`rotate`（度）、`border-radius`、`background-color`、`border-color`、`box-shadow`；背景铺底、远程图、
缓存与失效出口与 [Image](#image-attributes) 共用同一套（见下文）。SVG 源图直出（resvg）与 `tint` 换色同样适用。

## Image Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 图片路径；写 `http://` 远程 URL 时由框架内置的原生 HTTP 客户端取图（见下文「远程 http 图源」） | string | — | — |
| fit | 缩放填充模式 | string | 见下表 | fill |
| border-radius | 圆角半径 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| background-color | 背景色（留白区域）；**位图已就绪时，未声明即不铺**，见下文「背景铺底的时机」 | string | 颜色值 | — |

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

## 背景铺底的时机

`Image` 只在**必要**时画背景矩形，三态如下：

| 位图状态 | `background-color` | 实际绘制 |
|----------|--------------------|----------|
| 已就绪 | 未声明 | **不铺任何底色**，只画位图（留白处露出父容器背景） |
| 已就绪 | 显式声明 | 先画声明的底色，再画位图（`contain`/`none` 的留白可见该色） |
| 未就绪 / 加载失败 | 任意 | 铺一次**缺省占位底**（深灰），并叠 `Loading...` / `Load failed` 文案 |

改造前是无条件铺一层框架内置深灰：图标类切图（PNG 透明区、切图边缘 1px 透明带）会因此
在容器上显示出一圈灰底，业务侧只能逐个补 `background-color: transparent` 压掉。现在
「未声明」和「声明为透明」在位图就绪后等价，都不再铺底；而**首帧解码未完成前仍然铺占位底**，
所以大图切换时不会闪出父容器背景。

若确实要让底色一直存在（例如相框式描边容器），显式写 `background-color` 即可，不受本改动影响。

门禁测试：`image.rs` 的 `decoded_image_does_not_paint_default_backdrop`（五档形状计数）。

## 远程 http 图源

除本地/内嵌资源路径外，`src` 还支持写一个远程 `http://` URL。框架用自带的极简纯 Rust
HTTP/1.1 GET 客户端（`common::http_fetch`，零依赖）取回字节，再走与本地文件完全相同的
SVG / 位图解码管线；解码结果按 URL 串为键进进程级解码缓存。

能力边界（为保持框架纯 Rust、严禁 C 库而有意收敛）：

- **仅明文 `http://`**。`https://` 因无 TLS 后端（rustls 默认加密后端含 C）会诚实报错为加载
  失败。远程图请用 `http://` 下发，或改内嵌。
- **仅原生端**（桌面 / Android / iOS）。Web(wasm32) 无可用 `std::net`，远程 URL 在该端降级为
  加载失败——Web 端远程图请交宿主页面处理。
- 取流跑在 `Image` 控件的后台解码线程上，慢服务不会阻塞 UI；到位前显示 `Loading...`，取到后自动换。

```qml
Image { src: "http://192.168.1.10:8099/uploads/avatar.png" fit: cover }
```

## 图片缓存与热替换

框架为 `src` 路径维护两张**进程级**缓存，都**只认路径串**，不看 mtime / 文件大小：

| 缓存 | 键 | 预算 | 目的 |
|------|----|------|------|
| 解码缓存 | 源路径 | 64 MB（超预算按 FIFO 淘汰） | 同一张图被多个控件引用 / 整树重建时只真正解码一次 |
| 缩放缓存 | (源路径, 目标物理宽高) | 48 MB（同上） | 跨整树重建复用「重采样 + 预乘」位图，二次进入页面近乎零开销 |

于是有一条必然踩到的约束：**把文件原地覆盖成另一张图，界面仍显示旧图**。大图解码成 RGBA8
可能比文件本身大几十倍（2346×1911 的 PNG：210 KB 文件 → 17.9 MB 位图），所以也别指望
「每次换个临时文件名」绕过去 —— 那样只是把旧图按 RGBA 全额压在缓存里等 FIFO 回收，
而且旧路径永远不可能再被命中。

### 失效出口

```rust
// ① 单张：写完文件后立刻调，路径要和 `src` 里写的**完全同一串**
let removed = global_api::invalidate_image_cache("assets/image/avatar.png");

// ② 整目录：批量导出 / 换资源包（`\` 与 `/` 等价，尾部斜杠可写可不写）
global_api::invalidate_image_cache_prefix("assets/image");

// ③ 全部：一次性动作，皮肤整体切换
global_api::clear_image_cache();
```

| 出口 | 返回 | 备注 |
|------|------|------|
| `invalidate_image_cache(path)` | 摘掉的条目数（解码 0/1 + 该路径各尺寸的缩放条数） | 0 属正常，表示该路径从未成功加载过 |
| `invalidate_image_cache_prefix(dir)` | 同上 | **空前缀是安全空操作**（返回 0 并 `warn`），要清全部请用 ③ |
| `clear_image_cache()` | 同上 | 连带清掉「加载失败只 `warn` 一次」的去重登记 |
| `image_cache_paths()` / `image_cache_bytes()` | 已缓存路径清单 / 解码缓存占用字节 | 诊断用：确认哪张图还留着旧解码结果 |

::: warning 失效只清全局表，不推翻已在屏上的控件
`Image` 自己还有一份 per-widget 的解码/缩放缓存（`set_src` 换源时才清）。所以同名覆盖的完整
姿势是「**先失效、再让 `src` 回推一次**」（重新 `set_src`，或把绑定字段赋一个新值触发下发）：

```rust
global_api::save_bytes(&path, &png).await?;
global_api::invalidate_image_cache(&path);
self.avatar_path = path.clone();          // 绑定回推 ⇒ 屏上真的换新图
```

若该路径此刻**正在后台解码**（`image_is_decoding(&path) == true`），不必再手动触发：解码线程
发现结果被这次失效作废后会自己补一次并唤醒重绘。失效还带一个副作用 —— 世代号递增，任何
「解码途中遭遇失效」的在途结果只回给调用方、不回写缓存，免得把覆盖**之前**读到的字节当成新图。
:::

### 不想被路径缓存管住：按字节喂图

内容每次都不一样的图（二维码、验证码、实时抓帧）本来就不该走路径缓存，请直接喂字节：

```rust
// 命中后自动标脏宿主 widget，返回是否命中（无需再手动 update_region）
global_api::with_widget_by_id::<Image, _>("qr", |img| img.load_from_bytes(png_bytes));
```

`load_from_bytes` 是**正式出口**（不是内部技巧）：它绕开两张全局表、只换本控件的像素，
但在 UI 线程同步解码，故只适合小图；大图请先在自己的后台线程解好字节再下发，或落盘走
`src` + 失效。

门禁测试：`asset_image.rs` 的 `same_path_stays_stale_until_invalidate`、
`invalidate_prefix_clears_only_that_directory`、`decode_cache_evicts_fifo_over_budget`、
`invalidate_resets_failure_dedup`；`image.rs` 的 `scaled_cache_invalidation_targets_by_path`。

## 相关组件

- [Label 文本标签](label.md)
- [Loading 加载中](loading.md)
