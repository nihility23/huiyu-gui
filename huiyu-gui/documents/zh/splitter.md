# Splitter 分隔器

## 概述

分隔器（Splitter）是一个**可容纳子组件的多面板容器**：提供一到多条可拖拽的分隔条，把区域一分为 N，用户拖动分隔条实时改变相邻面板的尺寸。面板内可放任意子组件（List/TextArea/Button/Input 等），内部交互（点击/打字/勾选/滑拖）与 `{{}}` 数据绑定全部正常，子件事件经容器冒泡派发。支持水平（左右分栏，分隔条垂直）与垂直（上下分栏，分隔条水平）两种方向，可限制拖拽比例范围、逐面板设 px 最小尺寸，支持**双击分隔条复位默认比例**，并可开启 `collapsible` 在每条上给出**面板折叠按钮**（IDEA 工具窗风格：点一下收起、再点恢复）。悬停分隔条时窗口光标自动切成 `col-resize`/`row-resize`（悬停折叠按钮时为 `pointer`）。拖拽时采用全量重绘，面板背景天然覆盖分隔条旧位置，避免残留轨迹。可在 `.ui` 文件中通过 `Splitter` 标签声明。

## 代码演示

### 左右分栏（隐式双面板：前两个子件各占一侧）

```qml
Splitter {
    width: 600px
    height: 400px
    direction: horizontal
    ratio: 0.3
    bar-thickness: 4
    min-ratio: 0.1
    max-ratio: 0.9

    List {
        width: match_parent
        height: match_parent
        data: {{items}}
        @select: "on_item_select"
    }

    TextArea {
        width: match_parent
        height: match_parent
        text: {{content}}
        @input: "on_content_input"
    }
}
```

### 显式面板标签（每面板可放多个子件，竖排堆叠）

```qml
Splitter {
    width: match_parent
    height: 400px
    ratio: {{split_ratio}}

    SplitterPanel {
        Label { text: "目录" height: 24px }
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }

    SplitterPanel {
        Input { placeholder: "搜索" height: 32px }
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

面板内子件按竖排堆叠布局：带 `height: Npx` 的子件先占定高，其余子件按 `weight`（默认 1）分配剩余高度；宽度铺满面板。拖动分隔条时子件随面板矩形实时重排。

### 多面板横分（S2：N 个 `SplitterPanel` = N−1 条分隔条，逐面板 px 下限）

声明式子件序列即可拼任意面板数，**无需嵌套**：每多一个 `SplitterPanel` 就多一条分隔条。每条可独立拖拽，相邻条互不交叉；`min-width`（水平方向）为该面板的 px 硬下限，与比例约束取更严者；双击任一条复位到默认比例。

```qml
Splitter {
    width: match_parent
    height: 420px
    direction: horizontal

    SplitterPanel { min-width: 120px
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }
    SplitterPanel { min-width: 160px
        List { width: match_parent; height: match_parent data: {{items}} }
    }
    SplitterPanel {
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

> 无 `SplitterPanel` 标签时，**每个直接子件各占一个面板**（两子件即经典左右分栏；布局容器 `VLayout`/`HLayout`/`Box` 会被展开、其子入同一面板）。面板数 ≥2 才生成分隔条；初始边界按均分（2.5→[0.5]、3→[1/3,2/3]），若声明了 `ratio` 则首条取该值。

### 嵌套（S4：单控件只做单向，混排靠嵌套表达）

一个 `Splitter` **只承载一个方向**（不提供「同时横竖」模式）：L 形 / T 形 / 宫格一律由**嵌套**表达——面板里再放一个 `Splitter` 即可，层数不限。内层件的几何由外层 `relayout` **级联**驱动：外层比例一变，内层按新矩形重新分配自己的面板，内层子件随之重排，不会停在宿主占位矩形上。

```qml
Splitter {                        # 外层：左右
    width: match_parent
    height: 360px
    direction: horizontal
    SplitterPanel {
        Splitter {                # 中层：上下
            direction: vertical
            SplitterPanel {
                Label { text: "A 区" width: match_parent height: 26px padding: 8px }
            }
            SplitterPanel {
                Splitter {        # 里层：左右
                    direction: horizontal
                    SplitterPanel { Label { text: "B 区" width: match_parent height: 26px padding: 8px } }
                    SplitterPanel { Label { text: "C 区" width: match_parent height: 26px padding: 8px } }
                }
            }
        }
    }
    SplitterPanel {
        Label { text: "D 区" width: match_parent height: 26px padding: 8px }
    }
}
```

三层各有一条分隔条，**各拖各的**：

- 拖外层竖条 → 只改「A/B/C 区」与「D 区」的分界；内层边界不动，只是按新宽度重新铺满；
- 拖中层横条 → 只改「A 区」与「B/C 区」；拖里层竖条 → 只改「B 区」与「C 区」；
- **双击**任一条 → 只复位**那一层**的该条（各层各自持有 `default_boundaries`）。

事件也按层归属：内层条拖动 / 抬起时，`@input` / `@change` 以**内层 Splitter 的 component id** 冒泡（不是外层 id），并随外层子件链逐层 `take_pending_events` 上抛，应用侧无需为嵌套额外接线。悬停高亮同样下钻——鼠标压在内层条上时提亮的是内层那条。

> 可运行演示：示例应用「分割与分栏」页（`ac/divider`）底部的「S4 三层嵌套」段落。

### 上下分栏

```qml
Splitter {
    width: 600px
    height: 400px
    direction: vertical
    ratio: 0.5
}
```

### 面板折叠（：`collapsible` 在每条上给出收起/恢复按钮）

```qml
Splitter {
    width: match_parent
    height: 420px
    direction: horizontal
    collapsible: true           # 每条上两个箭头按钮，分别收起左右两侧面板

    SplitterPanel { min-width: 200px
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }
    SplitterPanel {
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

- **按钮位置**：沿分隔条长度方向分置两点（1/4 与 3/4 处），分别对应「收起靠起点一侧」与「收起靠终点一侧」；箭头朝向被收起的那一侧。命中区与绘制同源，且**先于分隔条判定**——点箭头不会误起拖。
- **收起行程**：把该面板压到它**自己的** `min-width`/`min-height`（未声明则贴容器边缘、面板宽度归零），**不受** `min-ratio`/`max-ratio` 拦阻（那对约束只管拖拽行程）。
- **恢复**：再点同一按钮回到折叠前的比例快照；无快照时回落到该条的默认边界。从另一侧按钮收起时沿用更早的快照，不丢原始位置。
- **与其它交互的关系**：把已折叠的条**拖走** = 主动展开（折叠标志自动清除）；**双击**该条复位到默认布局时折叠态与快照一并清除。
- 嵌套/内嵌同样可用：内层 Splitter 的折叠按钮由内层消费，`@change` 按**内层的 component id** 沿链冒泡。

## Splitter Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| direction | 分隔方向 | string | horizontal（左右）/ vertical（上下） | horizontal |
| ratio | 分隔条位置比例（0~1） | number | — | 0.5 |
| bar-thickness | 分隔条厚度（px） | number | — | 4 |
| min-ratio | 左/上侧最小比例 | number | — | 0.1 |
| max-ratio | 右/下侧最大比例（左/上侧上限） | number | — | 0.9 |
| background-color | 面板底色覆写；未设时走主题 `surface_color` | color/gradient | — | 主题派生 |
| bar-color | 分隔条色覆写；未设时走主题 `border_color` | color | — | 主题派生 |
| collapsible | 是否在每条分隔条上提供面板折叠按钮 | bool | true / false | false |

> `direction`/`ratio`/`bar-thickness`/`min-ratio`/`max-ratio`/`background-color`/`bar-color`/`collapsible` 均支持 `{{field}}` 数据绑定，
> View 侧可程序化回写（如复位比例、切换主题色）。`ratio` 绑定写入会自动夹取到 `[min-ratio, max-ratio]`；
> 修改 `min-ratio`/`max-ratio` 时若与当前区间冲突会保持 `min ≤ max` 不变式并重新夹取当前比例。

`SplitterPanel` 子标签支持 `min-width`（水平主轴）与 `min-height`（垂直主轴）作为面板 px 硬下限，与比例约束取更严者。两个方向的值**都会留档**：运行期用 `set_attr("direction", ...)` 改方向时，主轴下限会自动改取另一项（`min-width ↔ min-height`），无需重建。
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

## Splitter API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_direction(dir)` | 设置方向（`SplitDirection`） | — |
| `set_split_ratio(ratio)` | 设置首条分隔比例（自动 clamp 到 `[min_ratio, max_ratio]`） | — |
| `set_boundaries(&[f32])` | 批量回注全部分隔条比例（S2，逐条夹取） | — |
| `collapse_rect(i, side)` | 第 `i` 条上某侧折叠按钮的矩形（命中与绘制同源） | `(f32, f32, f32, f32)` |
| `collapsed_side(i)` | 第 `i` 条当前的折叠侧（`None`=未折叠） | `Option<CollapseSide>` |
| `toggle_collapse(i, side)` | 程序化折叠/展开该条某侧面板（同时登记待发 `@change`） | `bool`（是否发生几何变化） |
| `first_panel_rect()` | 左/上面板矩形 `(x, y, w, h)`（等价 `panel_rect(0)`） | `(f32, f32, f32, f32)` |
| `second_panel_rect()` | 右/下面板矩形 `(x, y, w, h)`（等价 `panel_rect(1)`） | `(f32, f32, f32, f32)` |
| `panel_rect(j)` | 第 `j` 个面板矩形（S2，0 ≤ j < 面板数） | `(f32, f32, f32, f32)` |

## Splitter Events

| 事件 | 触发时机 | 载荷（value） |
|------|----------|----------------|
| `@input` | 拖动分隔条**过程中**比例实时变化时（Element 语义，值未变不派发） | 当前比例 `f32` |
| `@change` | 松开分隔条**定值**时（拖拽结束的一次提交） | 最终比例 `f32` |
| `@change` | **点击折叠按钮**收起/恢复面板时即时提交（无 `@input`，不经拖拽） | 折叠后（或恢复后）的比例 `f32` |

```qml
Splitter {
    width: match_parent
    height: 400px
    direction: horizontal
    ratio: {{split_ratio}}   // 数据绑定：View 字段可程序化回写
    @input: "on_split_input"  // 拖动过程实时回调
    @change: "on_split_change" // 松手定值回调
}
```

> **按下不再派发 `@change`**：拖拽语义统一为「拖动实时 `@input` + 抬起定值 `@change`」，
> 与 Slider 的 `@input`/`@change` 分工对齐（Slider 保留按下定位 `@change`，Splitter 改为抬起提交）。
> ScrollView 内嵌的 Splitter 走同一语义（`@input` 经内容拖拽冒泡、抬起冒泡 `@change`）。

::: warning 注意
- 分隔方向语义：`horizontal` = 左右布局（分隔条为竖线，可左右拖）；`vertical` = 上下布局（分隔条为横线，可上下拖）。
- **容器化（S1）**：子件由 Splitter 内部持有，**不进主控件注册表**（同 Dialog/ScrollView 范式）——其 `{{}}` 绑定、`@event` 回调、List/Tree/Table 数据注入、软键盘/IME 路由均经容器穿透下钻；子件 hover 高亮暂不转发（同 Dialog）。
- **多面板与多条（S2）**：一个 Splitter 可含 N 个面板、N−1 条分隔条（N≥2）。声明 N 个 `SplitterPanel`，或隐式令每个直接子件各占一面板。每条独立拖拽、受相邻条不交叉约束；逐面板 `min-width`（水平）/`min-height`（垂直）设 px 硬下限；**双击**任一分隔条复位其默认比例。
- **重建不丢态**：窗口 resize 整树重建时，**全部**分隔条比例（边界向量）会在重建前快照、重建后回注；快照**递归覆盖嵌套层**（内层 Splitter 有自己的 id 与序）以及 ScrollView / Tab 内的 Splitter。面板子件（含嵌套孙件）中的 ScrollView / List / Tree / Table 的**滚动位置**与 Tree 展开/选中态同样纳入快照——它们不在主注册表里，但采集与回注都会逐层下钻。子件的绑定字段值经模型重放恢复（未绑定字段的路径输入等运行态不保留，同 Dialog）。**例外**：快照只存比例、**不存折叠态**（见下条）。
- **光标形状**：悬停分隔条时窗口光标按主轴表态——水平布局（竖条）为 `col-resize`、垂直布局（横条）为 `row-resize`，拖拽中持续保持，离开后自动回 `default`；悬停折叠按钮时为 `pointer`。该形状由组件自述（`Widget::cursor_shape`）、注册表汇总去重后交窗口应用，**容器会下钻子件**：Splitter 嵌套、Tab 页内、ScrollView 内容区的条都能由宿主正确表态。指针离开宿主矩形时子件悬停态会**就地归零**，不会停在提亮态或误报光标。
- 悬停时分隔条变亮、拖拽时呈主题色，分隔条中部有三个指示点。
- **折叠态的重建边界**：`collapsible` 的折叠侧与「折叠前快照」只存在于运行实例，**不进重建快照**（快照只存边界比例）。因此视图重建（如窗口 resize 触发的整树重建）后：几何仍停在折叠位，但箭头方向与「点一下恢复到折叠前」的能力会丢失——此时点按钮会按默认边界回落（或重新收起），而不是原路展开。需跨重建保留折叠态请用 `ratio`/`collapsible` 的数据绑定由 View 侧字段驱动。
- **嵌套/内嵌的已知边界**：面板内再嵌 Splitter 已完整支持（重排级联、各层各拖各复位、内层 `@input`·`@change` 以内层 id 冒泡、内层折叠按钮同样以内层 id 上抛 `@change`、悬停下钻与光标表态、比例与面板子件滚动态纳入重建快照）。`Tab` 页内与 `ScrollView` 内容区的 Splitter 也已补齐事件冒泡：拖动实时 `@input`、抬起定值 `@change`、折叠即时 `@change` 均按该 Splitter 的 component id 上抛。
- **样式主题化（S5）**：面板底色与分隔条色不再硬编码——未显式设置时分别走主题 `surface_color` / `border_color` 派生（悬停/指示点由条色朝白混色派生，拖拽态呈 `primary_color`）；可用 `background-color` / `bar-color` 覆写，`background-color` 支持渐变。
- 有效比例被夹在 `[min_ratio, max_ratio]` 区间内（仅对二面板首条生效），且始终保证 `min_ratio ≤ max_ratio`；多面板时逐条受相邻条与面板 `min-width`/`min-height` 约束。**折叠不走这条约束**：收起只受该面板自己的 px 下限拦阻。
:::

## 面板子件按 id 寻址

每个面板均为独立建件，其子组件不进主注册表，但**只要写了 `id:`，就能被
`global_api::with_widget_by_id` 命中** —— 面板在构建时把模板的 `id:` 记进
`Widget::inner_dsl_entries` 明细交出（不要求子件覆写 `Widget::dsl_id`），嵌套容器
（如面板内的 Tab 页 / ScrollView 内容）逐层递归覆盖。面板内容不在脏区体系内，
命中后走整帧重绘。

## id 的生命周期与失效条件

面板子件 id 遵循「**拖拽/折叠不失效、重建子件才失效**」的口径（门禁
`with_widget_by_id_forgets_panel_child_after_splitter_rebuild`）：

- **拖动分隔条 / 折叠 / resize 不失效**：这些只改几何（比例、面板尺寸），不重建子件，id 一直可命中。
- **重建子件（`build_children`）后失效**：该入口开头清空 `children` / `containers` / `panel_roots`，
  旧面板全部 id 立即失效，随后按新模板重建、新 id 开始可命中。整树重建（视图导航、resize 触发
  rebuild）走 DSL 构建路径时同样经 `build_children` 重建——此时同 id 仍可命中，但指向新实例
  （旧实例的运行时状态不保留）。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
