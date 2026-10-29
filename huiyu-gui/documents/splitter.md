# Splitter 分隔器

## 概述

分隔器（Splitter）是一个**可容纳子组件的多面板容器**：提供一到多条可拖拽的分隔条，把区域一分为 N，用户拖动分隔条实时改变相邻面板的尺寸。面板内可放任意子组件（List/TextArea/Button/Input 等），内部交互（点击/打字/勾选/滑拖）与 `{{}}` 数据绑定全部正常，子件事件经容器冒泡派发。支持水平（左右分栏，分隔条垂直）与垂直（上下分栏，分隔条水平）两种方向，可限制拖拽比例范围、逐面板设 px 最小尺寸，并支持**双击分隔条复位默认比例**。拖拽时采用全量重绘，面板背景天然覆盖分隔条旧位置，避免残留轨迹。可在 `.ui` 文件中通过 `Splitter` 标签声明。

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

> `direction`/`ratio`/`bar-thickness`/`min-ratio`/`max-ratio`/`background-color`/`bar-color` 均支持 `{{field}}` 数据绑定，
> View 侧可程序化回写（如复位比例、切换主题色）。`ratio` 绑定写入会自动夹取到 `[min-ratio, max-ratio]`；
> 修改 `min-ratio`/`max-ratio` 时若与当前区间冲突会保持 `min ≤ max` 不变式并重新夹取当前比例。

`SplitterPanel` 子标签支持 `min-width`（水平主轴）与 `min-height`（垂直主轴）作为面板 px 硬下限，与比例约束取更严者。两个方向的值**都会留档**：运行期用 `set_attr("direction", ...)` 改方向时，主轴下限会自动改取另一项（`min-width ↔ min-height`），无需重建。

## Splitter API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_direction(dir)` | 设置方向（`SplitDirection`） | — |
| `set_split_ratio(ratio)` | 设置首条分隔比例（自动 clamp 到 `[min_ratio, max_ratio]`） | — |
| `set_boundaries(&[f32])` | 批量回注全部分隔条比例（S2，逐条夹取） | — |
| `first_panel_rect()` | 左/上面板矩形 `(x, y, w, h)`（等价 `panel_rect(0)`） | `(f32, f32, f32, f32)` |
| `second_panel_rect()` | 右/下面板矩形 `(x, y, w, h)`（等价 `panel_rect(1)`） | `(f32, f32, f32, f32)` |
| `panel_rect(j)` | 第 `j` 个面板矩形（S2，0 ≤ j < 面板数） | `(f32, f32, f32, f32)` |

## Splitter Events

| 事件 | 触发时机 | 载荷（value） |
|------|----------|----------------|
| `@input` | 拖动分隔条**过程中**比例实时变化时（Element 语义，值未变不派发） | 当前比例 `f32` |
| `@change` | 松开分隔条**定值**时（拖拽结束的一次提交） | 最终比例 `f32` |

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
- **重建不丢态**：窗口 resize 整树重建时，**全部**分隔条比例（边界向量）会在重建前快照、重建后回注；快照**递归覆盖嵌套层**（内层 Splitter 有自己的 id 与序）以及 ScrollView / Tab 内的 Splitter。面板子件（含嵌套孙件）中的 ScrollView / List / Tree / Table 的**滚动位置**与 Tree 展开/选中态同样纳入快照——它们不在主注册表里，但采集与回注都会逐层下钻。子件的绑定字段值经模型重放恢复（未绑定字段的路径输入等运行态不保留，同 Dialog）。
- 悬停时分隔条变亮、拖拽时呈主题色，分隔条中部有三个指示点。
- **嵌套/内嵌的已知边界**：面板内再嵌 Splitter 已完整支持（重排级联、各层各拖各复位、内层 `@input`·`@change` 以内层 id 冒泡、悬停下钻、比例与面板子件滚动态纳入重建快照）。仍在登记的两项：① `Tab` 页内的 Splitter 拖拽可正常进行，但**不派发** `@input`/`@change`（`Tab` 尚未做该事件冒泡）；② 悬停时分隔条不能切换成 `col-resize`/`row-resize` 光标（需平台光标 API），目前靠条色提亮与指示点表达可拖。
- **样式主题化（S5）**：面板底色与分隔条色不再硬编码——未显式设置时分别走主题 `surface_color` / `border_color` 派生（悬停/指示点由条色朝白混色派生，拖拽态呈 `primary_color`）；可用 `background-color` / `bar-color` 覆写，`background-color` 支持渐变。
- 有效比例始终被夹在 `[min_ratio, max_ratio]` 区间内（仅对二面板首条生效），且始终保证 `min_ratio ≤ max_ratio`；多面板时逐条受相邻条与面板 `min-width`/`min-height` 约束。
:::

## 相关组件

- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
