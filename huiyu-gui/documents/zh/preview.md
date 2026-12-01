# Preview 文档预览

## 概述

Preview 组件把 `src` 指向的文档（`pdf` / `word` / `excel` / `markdown`）**渲染成真实的视觉页面位图**，画进组件自己占据的矩形——与 [Image](image.md) / [Video](video.md) **完全同源的软件渲染模型**：后台线程把文档栅格化成一张 RGBA 位图，UI 线程经 `render.draw_shape(Shape::Image)` 落进软件帧缓冲，**不依赖任何平台原生视图**。

它实现了 `Widget` trait，可通过 `.ui` 文件的 `Preview` 标签声明，在布局里占据一个矩形，内置**分页导航**（滚轮 / 工具栏 ‹ › / 键盘 PageUp·PageDown·Home·End）。

本组件**本体无条件编译**（任何平台、任何 feature 组合下 DSL 都照常解析、布局都照常参与），差异全部收在 `preview_backend`：

- **未开启 `preview` feature，或运行在非桌面平台（Web / Android / iOS）**：后端为 `preview_backend_stub`，`render_page` 恒返回 `None`，Preview 退化为**占位色块 + 一行提示**，零回归；
- **桌面（Windows / macOS / Linux）且开启 `preview` feature**：按 `src` 扩展名（或显式 `type`）分派到对应纯 Rust 后端，渲染真实页面。

::: tip 为什么是「软件渲染」而非原生视图
与 [Html](html.md) 用系统 WebView 叠加原生层不同，Preview 把每一页栅格成位图后**画进框架自己的画布**，因此它天然参与软件裁剪、圆角、遮罩、随 ScrollView 平移，不存在「恒在最上层、无法被遮挡」的叠加层限制。代价是所有排版/渲染都在 CPU 侧完成，保真度取决于各后端。
:::

## 代码演示

### 在 UI 中声明预览

```qml
# 预览一个 PDF（真实渲染仅在桌面 + preview feature 下可用）
Preview {
    id: "doc"
    src: "assets/docs/demo.pdf"
    width: match_parent
    height: 0
    weight: 1
    show-toolbar: true
    @change: "on_page_change"   # fn on_page_change(&mut self, event: &Event)  翻页派发，值 = 当前页
    @load: "on_doc_load"        # fn on_doc_load(&mut self, event: &Event)     首次取到页面后冲刷一次
}

# 绑定驱动换源：回调改 doc_src 字段即可触发重新渲染
Preview {
    src: {{doc_src}}
    fit: contain
    width: match_parent
    height: 360px
}

# 扩展名无法据以判类型时，用 type 显式覆盖
Preview {
    src: "assets/files/report"   # 无扩展名
    type: "word"                 # 强制走 Word(docboss) 后端
    width: match_parent
    height: 360px
}
```

### 运行时按字段驱动

`src` 支持 `{{}}` 绑定：宿主视图把绑定的模型字段改成新的文档路径，框架经 `set_attr("src")` 回推 → `set_src` 探测类型、清空当前页、在下一次 `render` 起后台线程渲染。也可用 `type` 字段显式覆盖后端分派。

完整可运行示例见 `huiyu-gui-example` 的 `ac/preview`（启动中心「Preview 文档预览」卡片，含内置 Markdown 示例与「选择文件…」打开本地任意文档）。

## Preview Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 文档源：内置资源相对路径（`assets/docs/x.pdf`）或本地绝对路径。支持 `{{}}` 绑定；空串 = 未指定（不渲染） | string | — | 空 |
| type | 显式覆盖后端分派（`src` 扩展名不可靠时用）。大小写不敏感；未知串保持按扩展名探测的结果 | string | `pdf` / `word`(`doc`/`docx`) / `excel`(`xls`/`xlsx`/`xlsm`) / `markdown`(`md`) | 按 `src` 扩展名探测 |
| fit | 页面位图在矩形内的缩放方式 | string | `contain` / `cover` / `fill` / `fit-width` / `fit-height` / `none` | `contain` |
| page | 初始 / 当前页（**0 基**，钳制到 `[0, 总页-1]`）。支持 `{{}}` 绑定；翻页后组件会回写并经 `@change` 回报 | number | ≥ 0 | 0 |
| show-toolbar | 是否在底部显示分页工具栏（高 28 逻辑像素，`‹ 当前页 / 总页 ›`，点左/右三分之一翻页） | bool | true / false | false |
| background-color | 占位底色：文档为空 / 加载中 / 加载失败 / 未开 feature 时露出此色 | color | 颜色值 | `#eef1f6` |

几何 `width` / `height` / `weight` 等与其它组件一致。渲染按**物理像素**（窗口 `scale_factor` 折算）出图，避免位图上采样发虚。

### 事件（`@事件名: "回调方法"`）

| 事件 | 触发时机 | 回调参数（`event.value`） |
|------|------|------|
| `@change` | 每次成功翻页（滚轮 / 工具栏 / 键盘）后派发 | 当前页码（**0 基**字符串） |
| `@load` | 某个源**首次**取到页面后冲刷一次（换 `src` 复位，翻页不重复） | 当前页码字符串 |

```qml
Preview {
    src: {{doc_src}}
    show-toolbar: true
    @change: "on_page_change"   # fn on_page_change(&mut self, event: &Event)
    @load: "on_doc_load"        # fn on_doc_load(&mut self, event: &Event)
}
```

> ⚠ `@load` 为 **best-effort**：只有 `RenderRequest` 能唤醒 UI 重绘，而后台渲染完成后投递的那次重绘即可让 `render` 拾取页面并置 `pending_load`；`@load` 事件本身随**下一次任一交互**（滚轮 / 点击 / 按键）冲刷。此语义与 Video 对齐——首屏到位后回报一次，不做纯后台推送。

## 分页与交互

Preview 内置三种翻页方式，命中判定用组件的绝对矩形：

- **滚轮**：光标落在预览矩形内上下滚动 → 上滚上一页、下滚下一页；到顶/到底钳制不越界。
- **工具栏**（`show-toolbar: true`）：底部一条 `‹ 当前页 / 总页 ›`，点左三分之一上一页、右三分之一下一页。
- **键盘**（组件获得焦点后）：`PageUp` / `PageLeft` 上一页，`PageDown` / `PageRight` 下一页，`Home` 首页，`End` 末页，`↑` / `←` 上页，`↓` / `→` 下页。

每次翻页 `total_pages` 由后端在首次取页时回报（PDF/Word 为精确页数，Markdown 按显示高度虚拟分页）。页内容惰性渲染：只栅格化当前可见页，不一次性渲染整本，故打开很长文档时内存可控。

## 渲染与缓存模型

- **后台线程**：`ensure_page_ready` 命中全局页缓存即回填；未命中且（桌面 + `PREVIEW_ENABLED`）则起后台线程 `render_page`，完成后写入缓存并投递 `RenderRequest` 唤醒重绘。
- **全局页缓存**：以 `(路径, 类型码, 页码, 目标宽, 目标高)` 为键，按**字节预算**（约 64MB）FIFO 淘汰，避免无界增长。
- **in-flight 去重 + 失败护栏**：同一键进程内只起一个后台任务；渲染失败的键记入 `FAILED`，不会逐帧重复起线程。

## 后端与各平台支持矩阵

| 平台 | 后端 | 是否真渲染 | 说明 |
|------|------|:------:|------|
| 桌面（Windows / macOS / Linux） | 见下类型表 | ✅ | 开启 `preview`（或其子开关 `preview-pdf` / `preview-office` / `preview-markdown`）后生效 |
| Web（wasm32） | stub | ❌ | 无后台线程 + 桩后端，`render_page` 恒 `None` → 占位色块 + 提示 |
| Android / iOS | stub | ❌ | 非桌面 target 不引入重型排版/字体依赖，退化为占位 |

未开启对应子 feature 时，该类型的后端不参与编译，Preview 对该类型退化为占位（其余已开启类型不受影响）。

| 文档类型 | 扩展名 | 桌面后端 | 保真度 | 子 feature |
|------|------|------|------|------|
| PDF | `.pdf` | zpdf（CPU tiny-skia 渲染） | 像素级 | `preview-pdf` |
| Word | `.doc` / `.docx` | docboss（core read → layout → render_page 出 RGBA） | 较高，复杂排版可能偏差 | `preview-office` |
| Excel | `.xls` / `.xlsx` / `.xlsm` | betteroffice-xlsx（raster） | 表格还原 | `preview-office` |
| Markdown | `.md` / `.markdown` | pulldown-cmark 解析 + 自绘分页 | 完整 | `preview-markdown` |

> 全部后端为**纯 Rust、无 C/FFI**，栅格走 tiny-skia，与本项目软件渲染栈同源；不依赖任何平台原生视图。

## 相关组件

- [Image 图片](image.md)
- [Video 视频](video.md)
- [RichText 富文本](richtext.md)
- [Html 网页](html.md)
- [Canvas 画布](canvas.md)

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
