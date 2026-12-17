# Label 文本标签

## 概述

文本标签（Label）用于显示一段静态或绑定的文本，是最基础的展示组件。

## 代码演示

### 基础用法

```qml
Label {
    text: "Label Label"
    font-size: 14px
    color: #e0e0e0
    width: 120px
    height: 36px
    h-align: center
    v-align: center
}
```

### 对齐方式

`h-align` 支持 `left` / `center` / `right`，`v-align` 支持 `top` / `center` / `bottom`。缺省为**水平 `left`、垂直 `center`**。

> 这套「控件内文本」的缺省与**布局轴**（子件在容器里的落位，见文末通用属性表）是两套口径、互不继承：容器对齐只管「件放在盒子哪一侧」，不顺带决定「件内的字怎么排」。要让文字居中须显式写 `h-align: center`。
> 缺省档位单点定义在 `Label::DEFAULT_H_ALIGN` / `DEFAULT_V_ALIGN`，构造函数与 DSL 工厂同源，改默认只需改这对常量。

```qml
Label { text: "缺省：左贴、垂直居中" }   # 等价 h-align: left  v-align: center
Label { text: "居中"   h-align: center v-align: center }
Label { text: "右对齐" h-align: right }
Label { text: "贴底"   v-align: bottom }
```

### 多行文本与行高

`multiline: true` 时文本按控件宽度**逐字软换行**；配 `height: wrap_content` 让容器按行数自动撑高。
行距由 `line-height` 控制，缺省（不写）= `font-size + 4px`，可显式加大或收紧：

```qml
Label {
    text: "这是一段较长的说明文字，超出一行会按控件宽度自动折行"
    font-size: 11px
    line-height: 18px      # 不写则自动取 11 + 4 = 15px
    width: match_parent
    height: wrap_content   # 高度 = 行数 × 行高
    multiline: true
}
```

::: tip 多行文本始终贴盒顶排布
多行块在其 `wrap_content` 盒内一律**从顶部起排**（不随 `v-align` 垂直居中），使「标题 ↔ 多行描述」的竖向间距恒定，不受布局侧行数估算与真实渲染行数偶尔 ±1 行偏差的影响。`v-align` 仅作用于**单行** Label（在其定高盒内垂直居中）。
:::

> `line-height` 参与渲染与高度估算两处且**同源**：改了行高，`wrap_content` 盒高会同步放大/收缩，容器一并让位。

### 省略号与行数上限（elide / max-lines）

文本超宽时默认**原样单行溢出**（或不设 `multiline` 时不换行）。声明 `elide` 后，文本会在控件宽度内
**截断并补省略号 `…`**；`max-lines` 限制最多显示的行数，超出部分在末行补省略号。二者对
Label / Button / Tab 页签 / Table 单元格 / List 行**通用**（同一套 `wrap_and_elide` 实现、口径一致）。

- `elide`：`start`（`…头部`）/ `middle`（`头…尾`）/ `end`（`尾部…`，最常用）；不写或 `none` = 不省略。
- `max-lines`：整数，`0`（缺省）= 不限行数；`> 0` = 最多显示这么多行，末行按 `elide` 加省略号。

```qml
# 单行末尾省略（配合固定宽，超宽即截断加 …）
Label { text: "一段很长很长会被截断的标题文字" elide: end width: 160px }

# 多段落最多两行，超出在第二行末尾加 …
Label {
    text: "这是一段较长的说明文字，超出两行会在末行按宽度补省略号而不再继续折行显示"
    multiline: true
    elide: end
    max-lines: 2
    width: match_parent
    height: wrap_content
}
```

::: tip 与布局估算同源
`max-lines` 同时作用于**渲染**与 `wrap_content` 高度估算（`locate` 按同一上限截断行数），故盒高与实绘行数一致、不会溢出。单行 `elide` 且声明 `max-width` 时，`wrap_content` 宽会钳到 `max-width`（不再无界撑到整段文本宽），文本在渲染侧按省略号截断。
:::

### 字体回退链（font-family 逗号分隔）

`font-family` 支持**逗号回退链**：按从左到右取**第一个在本机字体库命中的族**，全链未命中才落到系统替身族。
可用于「优先用某图标/emoji 字体、缺则退回普通无衬线」的场景：

```qml
Label { text: "图标 {{icon}} 与中文混排" font-family: "Material Icons, Microsoft YaHei, sans-serif" }
```

emoji / 图标字形靠 cosmic-text 的**逐 codepoint 字体回退**跨 face 切段渲染：各渲染后端（tiny-skia / vello-cpu / wgpu）创建时主动加载平台回退字体族（CJK → 彩色 emoji → 符号/图标，见 `font_util::fallback_font_families`，库内已有同族则跳过），并经自定义 `Fallback` 表接入 `common_fallback`——缺对应字体时不会 panic，有则正常渲染（含彩色 emoji）。框架**不捆绑** emoji/图标字体二进制，依赖各端系统自带字体。

也可在装配阶段（`configure`）注册自定义字体，之后 `font-family` 直接写注册名（支持逗号回退链；同名忽略 ASCII 大小写覆盖；路径经资源提供者解析，支持相对资源根与内嵌资源）：

```rust
use huiyu_gui_core::common::global_api::register_font;

register_font("MyFont", "assets/fonts/msyh.ttc").expect("字体资源应可读");
// 之后 font-family: "MyFont, Microsoft YaHei" 即可命中注册字体
```

`register_font` / `unregister_font` / `registered_fonts` 在 `global_api` 与 `Application` 上均有门面；字体在渲染器创建时装库，故应在创建窗口前注册。

字体资产也支持**压缩存放**（gzip `.gz` / brotli `.br`，纯 Rust 解压，桌面 / Web / Android / iOS 通用）：逻辑路径照常写原字体路径（如 `assets/fonts/msyh.ttc`），加载时依次尝试 `path` → `path.br` → `path.gz`，命中压缩文件即按需解压（解压结果进程级缓存复用，预算 64MB；注册字体的路径与回退字体同理）：

```bash
# brotli（优先命中，压缩率通常更高）
brotli -q 11 -o assets/fonts/msyh.ttc.br assets/fonts/msyh.ttc
# 或 gzip
gzip -9 -c assets/fonts/msyh.ttc > assets/fonts/msyh.ttc.gz
```

Web 打包（`cargo hygui web`）会把 `.br`/`.gz` 压缩字体与普通字体一样外置分发，Android 则一同内嵌；相关 API（`font_storage_variants` / `font_storage_matches` / `clear_font_decompress_cache`）见 `font_util`。

### 文本测量（measure_text，命令式）

需在代码里预估一段文本在 Label 口径下的 `(宽, 高)` 时，调用门面 `global_api::measure_text`：

```rust
use huiyu_gui_core::common::global_api::{measure_text, MeasureStyle};

let style = MeasureStyle { font_size: 14.0, multiline: true, line_height: 0.0, max_lines: 3, ..Default::default() };
let (w, h) = measure_text("一段可能折行的说明文字", &style, 200.0);
```

它**复用布局侧 `content_size_with_context` 的同一估算出口**（与 `wrap_content` 取值逐位一致），
不新写第二套估算。::: warning 口径边界 这是布局侧启发式估算（CJK≈1em、其余≈0.75em），非渲染侧
真实字形 shaping，折行数可能与真机相差 ±1 行；面向 `wrap_content` 调试与自绘预排，不承诺与光栅像素逐位相等。 :::

### 带边框与背景的标签

```qml
Label {
    text: "Badge"
    color: #ffffff
    background-color: #4c8bf5
    border-radius: 4px
    border-width: 1px
    border-color: #6ba1ff
    font-size: 12px
}
```

### 文本内容绑定

`text` 可直接绑定模型字段（`String` 类型），字段更新时自动刷新。

```qml
Label { text: {{title}} }
```

列表 / 表格 / 树的模板内则使用 `$字段` 语法引用当前项，见 [List 列表](list.md)。

## Label Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 文本内容 | string / 绑定 | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| line-height | 多行行高（仅 `multiline` 生效） | number (px) | — | font-size + 4 |
| multiline | 是否按控件宽度软换行 | bool | true / false | false |
| elide | 超宽省略号方向（六件通用） | string | start / middle / end / none | none |
| max-lines | 最多显示行数（`0`=不限；末行按 elide 加省略号） | number | ≥ 0 | 0 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| background-color | 背景色 | string | 颜色值 | 沿父链继承的底色，最终兜底 `theme.surface_color`（**不是透明**，见下） |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | 0 |
| h-align | 文本水平对齐 | string | left / center / right | left |
| v-align | 文本垂直对齐（仅单行生效，见上） | string | top / center / bottom | center |
| :hover 块 | 悬停态样式（background-color / color） | — | 颜色值 | — |

::: warning 增量渲染与背景色（重要）
框架对单组件重绘走**增量路径**（不清屏，直接把脏组件叠画到上一帧像素上）。若 Label 的背景解析成**透明**（显式写 `transparent` / alpha=0），在高频增量帧（如相邻 Canvas 拖拽）里重复叠画会因抗锯齿边缘逐帧累积而产⽣**文字残影/叠印**。因此位于动态区域附近的 Label 应显式设 `background-color`（与父容器同色即可，如 `#ffffff`），使其每帧用整块背景自擦除。文本真正变化时走全量还是增量，由本件**上一帧的真实足迹**回答（判据唯一出口 `Label::text_change_needs_full_render`）：只要新文本要擦 / 要画的像素不越出自身布局盒，就只标脏本件走**增量帧**；仍退回全量的情形是背景解析成透明（上帧底色 alpha<255）、尚未布局或从未渲染、足迹越出盒（单行不截断且过宽 / 多行超盒高）。⇒ 给动态 Label 设不透明底色不仅能防叠印，还能让它吃到增量帧（2026-12-09 前的旧行为是「文本一变就无条件整帧重绘」，现该判据已固化恒开，原 `HYGUI_LABEL_TEXT_INCR` 环境变量已删除）。
:::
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

## 默认底色与继承链

未写 `background-color` 的 Label **并不是透明**，它总是铺一块实色底，按三级兜底取值：

1. 显式 `background-color`（最优先，纯色与渐变都原样透传）；
2. **构建期沿祖先链注入的继承底色**：框架从父链往上找「最近的可继承纯色祖先」并把它播种给这颗 Label；
3. 两级都拿不到 ⇒ `theme.surface_color`（浅色主题=纯白，暗色主题=深灰）。

第 2 级覆盖到的建件路径（四类，一处不落）：

- 主递归（`Window` / `VLayout` / `HLayout` / `Box` 等常规层级），无底 `Window` 以 `theme.background_color` 兜底播种；
- `ScrollView` 内层模板、`Tab` 页模板；
- 三条**浮层宿主**内容链：`Dialog` / `Drawer` / `FloatLayout`（现已补齐）。这三类面板本体的默认底色是
  `theme.dialog_bg_color`（浅色 245，比页面深一档），而 Label 自身的兜底是 `surface_color`（浅色 255）——
  两侧一旦不通气，屏幕上就是「灰底弹窗里每条 Label 压一条白底横条」；现在宿主未声明底色时子件按
  `dialog_bg_color` 播种，声明了就取声明值，**业务无需再逐个写 `background-color: #ffffff`**；
- `Popup` 只有 `content` 文本、不建内容子件，故不参与这条链。

两种**不进继承**的情形（都是有意为之）：

- 祖先底色是**渐变或图片背景** ⇒ 断链并退化到第 3 级：把祖父纯色铺在图片/渐变之上比白框更难看；
- 祖先底色完全透明（`transparent` / alpha=0）⇒ 视为透明容器，继续向上穿透继承，而不是断链。

继承量以**主题枚举变体**而不是烘死的色值传递，因此运行期换主题（`set_theme_by_type`）后这些底色仍然跟着走；
只有祖先写的是字面 `#rrggbb` 时才在构建期烘焙成固定色。同形状的擦除逻辑也适用于 `CheckBox` / `Button` / `Badge`
（它们同样只画局部字形或状态块、不自铺整块背景，需要继承色做同色擦除）。

## 运行时方法（命令式）

| 方法 / 属性 | 说明 |
|------|------|
| `set_widget_attr(id, "text", ..)` | 动态改文本（是否升全量帧由 Label 的自擦除足迹判定，盒内走增量；原 `HYGUI_LABEL_TEXT_INCR` 旋钮已固化恒开并删除环境变量） |
| `set_widget_attr(id, "color"/"background-color", ..)` | 动态改前景 / 背景色 |
| `set_font_size` / `set_color` / `set_background` | 直接持有 `Label` 时的命令式设值 |
| `set_h_align` / `set_v_align` | 运行期改对齐（`HAlign`/`VAlign`） |
| `set_widget_attr(id, "line-height", ..)` / `set_line_height` | 运行期改多行行高（`{{}}` 绑定同样支持 `line-height`/`line_height`） |

## 键盘 / 无障碍

- **无障碍**：`Label` 默认 `role=text`，`name` 回退 `text` 属性；可写 `accessible-name`/`accessible-role` 覆盖。
  纯装饰的标签可写 `accessible-hidden: true` 使其整节点退出无障碍树。`Label` 无键盘语义、不在可聚焦白名单。
  见 [无障碍 accessibility](accessibility.md)。

## 相关组件

- [Textarea 文本域](textarea.md)
- [Image 图片](image.md)
- [Tooltip 文字提示](tooltip.md)
