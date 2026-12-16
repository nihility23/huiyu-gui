# ScrollView 滚动容器

## 概述

滚动容器（ScrollView）用于承载超出可视区域的内容。内容高度超过视口时，自动在窗口最右边缘显示 **外挂滚动条**；内部组件随 `scroll_offset` 一起滚动，支持嵌套 ScrollView。

## 代码演示

### 基础用法

将 ScrollView 直接置于 `Window` 下并 `match_parent`，把所有需要滚动的内容放入其中。

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px

    ScrollView {
        width: match_parent
        height: match_parent
        space: 8px                       # 内部子组件垂直间距
        background-color: #1e1e23

        Label { text: "Section 1" }
        # ... 大量内容
        Button { text: "Load More" @click: "on_load_more" }
    }
}
```

### 内容组织

- ScrollView 的子组件会被包装为一个内部 `VLayout` 垂直堆叠，`space` 作为它们的垂直间距。
- 浮层类组件（[Dialog](dialog.md) / [Popup](popup.md)）应放在 `Window` 下而非 ScrollView 内，以免随滚动偏移。

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 12px
    HLayout { /* 一行组件 */ }
    Table { /* ... */ }
    List  { /* ... */ }
}
```

## ScrollView Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| width / height | 视口尺寸 | — | px / match_parent | — |
| space | 内部子组件的垂直间距 | number (px) | — | 0 |
| scroll-speed | 单次滚轮增量换算成的滚动像素系数 | number | — | 1 |
| scroll-easing | 渐进（缓动）曲线开关：滚轮逐格补间、轨道点击/程序跳转 ease-out 平滑到位 | string | `on` / `off` | `on` |
| scroll-inertia | 惯性（fling）开关：连续滚动/拖动松手后按末速度指数衰减滑行 | string | `on` / `off` | `on` |
| background-color | 内容区背景色 | string | 颜色值 | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |

::: tip 关闭渐进/惯性
`scroll-easing: "off"` 与 `scroll-inertia: "off"` 可分别或同时关闭；两者都为 `off` 时回到「即时跳转」的旧行为（滚轮/轨道点击/程序滚动一步到位，无任何补间动画），适合对滚动延迟敏感的场景。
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

## 渐进曲线与惯性

ScrollView 默认为滚动加入**渐进缓动**与**惯性滑行**两种手感，均由帧驱动（`LoadingTick`）推进，无需业务代码介入：

| 触发方式 | 行为 | 控制开关 |
|----------|------|----------|
| 滚轮（逐格） | 每段增量先进入目标缓冲，再沿 ease 曲线补间到位 | `scroll-easing` |
| 连续滚动 / 触屏拖动后松手 | 采样末速度做惯性滑行，按指数衰减自然停下 | `scroll-inertia` |
| 点击空白轨道 / 程序化跳转 | 用 ease-out cubic 曲线平滑过渡到目标偏移（时长按距离自适应，钳制 140~460ms） | `scroll-easing` |
| 拖拽滚动条滑块 | 1:1 跟手，进入拖拽即取消进行中的补间/惯性 | 始终即时 |

关键曲线常量（源码 `scrollview.rs`）：`SCROLL_FOLLOW_TAU`（offset 追及目标的指数平滑时间常数）、`SCROLL_FLING_TAU`（惯性速度衰减时间常数）、`SCROLL_JUMP_MS_PER_PX`（跳转时长按像素换算）。程序化调用可用 `animate_scroll_to(offset)` / `animate_scroll_to_x(offset)` 走缓动跳转，`set_scroll_offset` 仍保持即时并做物理像素网格吸附。

```qml
ScrollView {
    width: match_parent
    height: 320px
    scroll-easing: "on"     # 默认即 on，可省略
    scroll-inertia: "on"
    # ... 内容
}
```

### 程序化滚动

给 ScrollView 一个 `id`，在 View 回调里经 `global_api::with_scrollview_by_id` 命中并调
`animate_scroll_to` / `animate_scroll_to_x`：开启渐进时走 ease-out 缓动滑到位，关闭时即时落位。
偏移超出范围会被容器自动钳到 `[0, 最大滚动量]`（故传一个足够大的值即为“滚到底”）。命中后框架
自动标脏宿主并重绘，嵌套在其它 ScrollView 内的子 ScrollView 也会被宿主逐帧驱动动画。

```rust,ignore
// .ui: ScrollView { id: "demo_sv" ... } + Button { @click: "on_scroll_bottom" }
#[callback]
async fn on_scroll_bottom(&mut self) {
    global_api::with_scrollview_by_id("demo_sv", |sv| sv.animate_scroll_to(1e9));
}
```

> 即时定位（不需缓动）仍可直接用 `set_scroll_offset` / `set_scroll_offset_x`，它们不经动画且保留物理像素网格吸附。

## 交互说明

| 操作 | 行为 |
|------|------|
| 滚轮 / 拖动滚动条 | 上下滚动内容，偏移变化时派发 `@scroll` |
| 内容超出视口 | 自动显示右侧外挂滚动条 |
| 内部交互组件（Button/Select 等） | 命中检测会扣除滚动偏移，坐标自动换算 |

## ScrollView Events

ScrollView 自身产生 `@scroll` 事件，并把**内部内容组件**的事件转发出来（对照源码 `WidgetRegistry` / `ScrollView::set_scroll_offset`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @scroll | 滚动偏移**实际变化**时（滚轮、拖滑块、点击轨道、程序滚动均经 `set_scroll_offset(_x)` 发出；内层嵌套 ScrollView 的滚动也会继续上冒） | `event.value` = 新滚动偏移（纵向为 scroll_offset，横向为 scroll_offset_x，同一事件类型不区分轴向） |
| @click | 点击到内容里带 handler 的组件时 | `event.value` = 被点击子组件的 handler 名 |
| @input | 键盘输入转发给内容中的输入组件、且内容发生变化时 | 无 value（内部输入组件自身的 `@input` 则携带其实时文本，以内部组件 id 派发） |

```qml
ScrollView {
    id: "content_slot"
    width: match_parent
    height: match_parent
    @scroll: "on_content_scroll"   # 回调里 event.value 即最新滚动偏移
    # ... 内容
}
```

::: tip
内部组件（Button/Input/Select…）通常直接在自己的节点上写 `@click` / `@change` 即可，事件会正常派发；ScrollView 的这几个事件用于在容器层统一处理内容点击/滚动的少数场景（如滚动时隐藏悬浮元素、依据偏移做滚动阴影）。
:::

::: tip 内容区 Calendar / DatePicker 的 `@change`
内容模板里的 `Calendar` / `DatePicker` 与顶层同语义：选中日期以 `年-月-日`（范围模式为 `开始 ~ 结束`）派发，
开启 `clearable` 后点 `×` 清除则派发一次 **`value` 为空串**的 `@change`——两者均以**该子件自身的组件 id**
为事件源冒泡（`has handler` 不需要写在容器上）。早期本路径只吞下点击不派发任何事件，页内日历的 `@change`
一直是断的；清除若不发显式空值，就会出现「画面清空了、业务侧毫无察觉」。
详见 [Calendar 日历](calendar.md)、[DatePicker 日期选择器](date_picker.md)。
:::

::: warning 注意
- 滚动默认走「条带 blit 复用」：在持久画布上逐行平移已渲染像素、仅补绘新露出的窄条。早期该快路径在分数 DPI 下会残留未被补绘条带覆盖的旧帧像素、累积成竖直拖影（Android 触屏拖动最明显），现已修复并固化恒开（原 `HYGUI_SCROLL_BLIT` 环境变量已删除）：平移几何由渲染器 `scroll_blit_geometry` 按物理像素网格上报，补绘条带向平移区一侧外扩 1 物理行作重叠保险。
- ScrollView 内部的 Select / RadioGroup 等组件的状态（选中项）在视图重建后会保留，其浮层（下拉面板）以 Overlay 渲染，**不随内容滚动**。
- 正因浮层锚在屏幕坐标上，**内容一滚动（偏移变化 ≥1px）就会收起已展开的浮层**并注销其 Overlay：`Select` / `DatePicker` /
  `ColorPicker` / `Cascader` / `TreeSelect` / `Pagination` 的每页条数下拉 / `Dropdown` 一律如此。这类宿主侧收起**不派发**
  `@change` / `@visible-change`（不是用户主动选择，业务不该收到事件）。早期这份清单漏了 `Dropdown`，菜单面板会悬在原处不动、
  点早已滚出视口的行照常派发 `@command`（已修）。
:::

::: tip 内部文本控件的文字选区拖拽
`TextArea` / `Input` / `RichEditor` 子件声明 `draggable: true` + `drop-target: true` 后，在本容器内的按下同样支持
「落在既有非空选区 → 交给拖拽总线搬运，不启动原生扩展选区」的让位判定（`handle_content_click` 经注册表拿到
`draggable_ids` 集合后逐项判定），与写在顶层的行为完全一致。详见 [拖拽与放置 dragDrop](drag_drop.md)。
:::

## 渐进/惯性的实现原理

> 源码位置：`huiyu-gui-core/src/component/widget/scrollview.rs`（动画状态机 `ScrollAnim`、常量、
> `advance_scroll_anim` / `step_scroll_anim`、`tick_animations` 递归驱动、`has_animation`、
> `ensure_content_widgets` 里的 `anim_children` 登记）；`widget_trait.rs` 内的
> `WidgetRegistry::tick_loading_widgets`（顶层帧驱动接入）与 DSL 工厂 ScrollView 创建分支
> （`scroll-easing` / `scroll-inertia` 属性解析）；`global_api::with_scrollview_by_id`（程序化跳转入口）。

### 1. 数据结构：单轴一份 `ScrollAnim`，存于 `Cell`

纵、横两轴各持有一个 `ScrollAnim`（`y_anim` / `x_anim`），互相独立。它是一个全 `Copy` 数值结构，
放进 `Cell<ScrollAnim>` 以兼容两条访问路径：`has_animation`（`&self` 探测是否活跃）与
`advance_scroll_anim`（`&mut self` 每帧推进，因为要写普通字段 `scroll_offset`）。

```rust
struct ScrollAnim {
    mode: u8,      // 状态机：IDLE / FOLLOW / TWEEN
    target: f32,   // Follow 追及目标；Tween 终点
    vel: f32,      // Follow 惯性速度（px/ms，带符号）
    from: f32,     // Tween 起点
    start_ms: u64, // Tween 起始时间戳
    dur_ms: f32,   // Tween 时长
    last_ms: u64,  // 上次输入/推进时刻（算 dt、采样速度）
}
```

### 2. 三态状态机与两种曲线

| 模式 | 触发 | 算法 |
|------|------|------|
| `IDLE` | 静止 | 不推进 |
| `FOLLOW` | 滚轮逐格 / 连续拖动 | 目标 `target` 用输入速度推进并做惯性衰减；`offset` 再向 `target` 指数平滑追及 |
| `TWEEN` | 轨道点击 / 程序 `animate_scroll_to` | 定时 **ease-out cubic**：`e = 1-(1-t)^3`，`t` 为归一化进度 |

**FOLLOW 的关键两步**（`feed_scroll_input` + `step_scroll_anim`）：
- 输入采样：`v_inst = (new_target - base) / dt`，再做 EMA 平滑 `vel = vel*0.45 + v_inst*0.55` 并
  限幅到 `±SCROLL_FLING_MAX_VEL`（防极短 dt / 异常增量算出爆炸速度）。孤立单格滚轮从 Idle 切入按
  典型帧间隔估 dt，避免被当成高速触发误惯性。
- 每帧推进：若开惯性且 `|vel| > SCROLL_FLING_MIN_VEL`，先用 `target += vel*dt` 滑行、再按
  `vel *= (-dt/SCROLL_FLING_TAU).exp()` 指数减速（撞边界则速度清零不反弹）；随后 `offset` 以
  `k = 1-(-dt/SCROLL_FOLLOW_TAU).exp()` 向 `target` 平滑。差值 `< SCROLL_SETTLE_EPS` 即吸附收敛转 Idle。

**TWEEN 时长自适应**（`begin_scroll_jump`）：`dur = 距离 * SCROLL_JUMP_MS_PER_PX`，再钳到
`[SCROLL_JUMP_MIN_DUR, SCROLL_JUMP_MAX_DUR]`——近处短、远处长但有上限。

### 3. 帧驱动接入

`scroll_offset` 是普通 `pub f32` 字段（非 `Cell`），因此推进必须在 `&mut` 上下文完成，由应用帧驱动
`LoadingTick` 内的 `advance_scroll_anim()` 调用（时间戳走 `time_compat::scroll_now_ms()`，跨端统一）：

- **顶层 ScrollView**：`WidgetRegistry::tick_loading_widgets` 遍历顶层 `widgets` 里的 ScrollView，
  先 `advance_scroll_anim()` 推自身、再 `tick_animations()` 推内部动画子件，有推进就标脏重绘，并联动
  Html/Video 叠加层跟随平移。
- **嵌套 ScrollView**（在别的 ScrollView 内容子树里、不在顶层 registry）：唯一驱动源是宿主
  `tick_animations` 的递归分支——对 `anim_children` 里的嵌套 ScrollView 同样 `advance_scroll_anim()`
  递归推进。**注意**：嵌套 ScrollView 会**常驻登记**进宿主 `anim_children`（而非按采集瞬间的
  `has_animation` 过滤），否则空闲态内层未登记、运行期被滚轮/程序激活后无人推进、动画会卡在第一帧；
  是否保持 `LoadingTick` 改由 `has_animation` 递归 liveness 判定，使空闲宿主在 Web 端仍能关闭计时器。

### 4. 与既有链路的融合（零回归）

- 动画每一步仍调用 `set_scroll_offset(_x)` 落位，保留其**物理像素网格吸附**（分数 DPI 防条纹）与
  `@scroll` 事件冒泡。
- 拖动滚动条滑块走 `handle_thumb_drag` 时先 `cancel_scroll_anim()` 置 Idle，与 1:1 拖拽互不拉扯。
- `scroll-easing` 与 `scroll-inertia` **同时关闭**时，`handle_scroll` / `handle_wheel_x` 直接走旧的即时
  `set_scroll_offset` 路径，完全绕过动画。

### 5. 关键常量（`scrollview.rs`，调手感即改这些）

| 常量 | 含义 | 默认值 |
|------|------|--------|
| `SCROLL_FOLLOW_TAU` | offset 追及 target 的指数平滑时间常数(ms)，越大越顺滑 | 55.0 |
| `SCROLL_FLING_TAU` | 惯性速度衰减时间常数(ms)，越大滑得越远 | 380.0（Android 240.0） |
| `SCROLL_FLING_MIN_VEL` | 触发/维持惯性的最小速度(px/ms) | 0.03 |
| `SCROLL_FLING_MAX_VEL` | 输入速度限幅(px/ms)，防爆表 | 4.0（Android 2.0） |
| `SCROLL_SETTLE_EPS` | offset 与 target 收敛阈值(逻辑像素) | 0.5 |
| `SCROLL_JUMP_MS_PER_PX` | 跳转时长按像素换算系数 | 1.4 |
| `SCROLL_JUMP_MIN_DUR` / `MAX_DUR` | 跳转缓动时长下/上限(ms) | 140 / 460 |

> Android 触屏拖动被合成为滚轮喂入的是**真实手指滑速**（桌面滚轮是离散格值），同样的 τ/限幅
> 在手机上惯性滑行距离（≈vel×τ）远大于桌面观感，故 `SCROLL_FLING_TAU` / `SCROLL_FLING_MAX_VEL`
> 两个常量用 `cfg!(target_os = "android")` 平台收紧（最大滑行距离 ~1520px → ~480px，贴近原生
> 列表手感）；桌面/Web 取值不变，零回归。

## 内容子件按 id 寻址

内容区不进主注册表，但**任何 tag（含嵌套多层容器内的子件）只要写了 `id:`，都能被
`global_api::with_widget_by_id` 命中** —— ScrollView 在构建内容时把模板的 `id:` 记进
`Widget::inner_dsl_entries` 明细交出，不要求子件自带 `id` 字段或覆写 `Widget::dsl_id`。
内容在脏区体系内，命中后只需标脏 ScrollView 本身（不一定整帧重绘）。

## id 的生命周期与失效条件

内容区 id 遵循「**滚动不失效、换模板才失效**」的口径（门禁
`with_widget_by_id_forgets_content_child_after_scrollview_rebuild`）：

- **滚动 / 惯性 / resize 不失效**：内容子件持续存活，滚动只改偏移与裁剪、不重建子件，id 一直可命中。
- **换内容模板（`set_content_template`）后失效**：该入口在写入新模板的同时清空子件缓存——
  旧内容的全部 id 立即失效；下一次按需建件后，新模板里的 id 开始可命中。
- **整树重建**：内容按模板重新建件，id 仍可命中，但指向新实例（旧实例的运行时状态不保留）。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Container 布局容器](container.md)
- [List 列表](list.md)
- [Table 表格](table.md)
