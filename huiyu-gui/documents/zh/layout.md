# 布局属性（layout）

> 本文从 [通用属性](universal_attributes.md) 拆出，集中讲**布局引擎消费的属性**：尺寸、间距、对齐、主轴分配、换行、偏移与浮层落点。
> [container.md](container.md) 讲**容器种类与容器自身属性**，两者配合读；本文的每条规则都附可直接抄改的 `.ui` 片段。
>
> 权威源：`huiyu-gui-ui/src/tree/locate.rs`（布局求解）、`huiyu-gui-core/src/catalog.rs`（属性登记）。
> 通用属性（颜色 / 字体 / 显隐 / 焦点 / 事件等）仍在 [universal_attributes.md](universal_attributes.md)。

## 速查表

| 属性 | 作用 | 主要适用 | 默认 |
|------|------|----------|------|
| `width` / `height` | 尺寸：`px` / `50%` / `match_parent` / `wrap_content` | 全部 | — |
| `min-width` / `min-height`、`max-width` / `max-height` | 尺寸上下限 | 全部 | 0 / — |
| `x` / `y` | 流内子件＝**相对落点偏移**；浮层 `position: custom`＝**绝对坐标** | 流内子件 / 浮层 | 0 |
| `margin` / `margin-left/top/right/bottom` | 外边距（1~4 值简写）与单边外边距 | 全部 | 0 |
| `padding`、`padding-left/top/right/bottom` | 内边距；写任一边则整体简写失效 | 容器 | 0 |
| `space` / `gap` | 相邻子件间距；行距另见 `line-spacing` | 布局容器 | 0 |
| `direction` | 顺序流方向：`vertical`/`v` ↔ `horizontal`/`h`（大小写、`_`↔`-` 不敏感） | `Layout`（亦可覆盖 V/HLayout） | vertical |
| `line-spacing` | 行（`VLayout` 为列）间距，未写回落 `space` / `gap` | 布局容器 | 回落 space/gap |
| `weight` | 按剩余空间分配权重；与主轴 `justify-content` 互斥 | `HLayout` / `VLayout` 子件 | — |
| `h-align` / `v-align` | **交叉轴**落位与内容对齐 | 布局容器 / 自绘容器 | left / top |
| `align` / `gravity` | `h-align` + `v-align` 复合简写 | 全部 | 不声明 |
| `justify-content` | **主轴**剩余空间分配 | `HLayout` / `VLayout` | start |
| `flex-wrap` | 主轴放不下时折行 | `HLayout` / `VLayout` | false |
| `position` | 浮层落点：`top/left/right/bottom/center/custom` | 浮层组件 | center |
| `offset-x` / `offset-y` | 浮层原点平移（可负，只平移不改尺寸） | Badge / 浮层 | 0 |
| `draggable` / `drop-target` | 拖拽源 / 放置目标 | 全部 | false |

---

## 0. Layout：一个容器，两个方向

`Layout` 是顺序流容器的通用形态：同一个 tag 靠 `direction` 决定子件沿主轴排布的方向，
**缺省 `vertical`**（等价 `VLayout`），写 `horizontal` 则等价 `HLayout`。
`VLayout` / `HLayout` 照常工作、零改动；它们也接受 `direction` 显式覆盖（写了按属性走，没写按 tag 走）。

```ui
Layout { width: match_parent height: wrap_content direction: horizontal space: 8px
    Label { text: "左" }
    Label { text: "右" }
}
```

**方向判定的唯一权威**在 `huiyu-gui-ui/src/tree/locate.rs` 的 `flow_is_vertical(component)`：
`direction` 属性优先（值域 `vertical`/`v` ⇒ 纵向，`horizontal`/`h` ⇒ 横向，大小写与 `_`/`-` 归一），
无属性或无法识别时按 tag 兜底（`VLayout` / `Layout` 纵向，`HLayout` 横向）。
布局引擎里所有「主轴累加 / 交叉轴对齐 / 换行 / `wrap_content` 估算」都走它，**不要再散写 `tag == "VLayout"`**——
否则会出现「盒尺寸按横向估、摆位按纵向排」的分叉。底层 widget 的 `LayoutType` 也读同一属性，两处口径一致。

### 运行期切换方向

方向是**布局属性**：只在构建期被引擎读取，运行期改 widget 字段不会生效。两条腿都走
「写回 Component 树 → 让位重排 → 整树重建」这一闭环，下一帧即按新方向排布：

```rust
// ① 命令式：按 DSL id 切换（async，内部走 apply_layout_attr 闭环）
global_api::set_layout_direction("main_layout", "horizontal").await;

// ② 数据绑定：随数据自动变向（direction 在 is_layout_attr 通道内）
// Layout { direction: {{is_landscape ? "horizontal" : "vertical"}} ... }
```

命令式门面 `global_api::set_layout_direction(id, dir)` 内部走 `WidgetFactory::apply_layout_attr`
（`direction` 归一为 `AttrValue::String`，非法值拒绝写入）；
绑定式走 `is_layout_attr` → `parse_layout_value`（字符串原样烘回组件树）。两者共用同一份
`locate::flow_is_vertical` 判据，不存在「命令式切了、绑定读到旧值」的双份词表。

> 语义边界：`direction` 只作用于顺序流容器（`Layout`/`VLayout`/`HLayout`），
> `GridLayout`/`BoxLayout`/`FrameLayout` 等叠放或自有排布容器忽略它；
> 与 `text-direction`（文本 RTL）、`Slider`/`Splitter`/`Tooltip` 各自的 `direction` 是不同组件的不同语义，互不干扰。

---

## 1. 尺寸与单位

`width` / `height` 支持像素、百分比、`match_parent`（撑满容器）和 `wrap_content`（按内容算）；
上下限用 `min-*` / `max-*`。写成数字时按 px 处理。

```text
VLayout { width: 320px height: wrap_content padding: 16px
    Label { text: "标题" width: match_parent height: 24px font-size: 18px }
    Image { src: "assets/image/icons/star.svg" width: 48px height: 48px
            min-width: 32px max-width: 64px fit: contain } }
```

## 2. 间距：margin / padding / space / line-spacing

- `margin` 是子件**自己**与外界的间隔，`padding` 是容器**内壁**的间隔；
- `space`（同义 `gap`）是相邻子件的间隔，`line-spacing` 是**行与行**的间隔，未写时回落到 `space`；
- `padding` 写 1~4 值简写；一旦写了任一 `padding-*`，整体 `padding` 不再生效。

```text
VLayout { width: match_parent height: wrap_content
          padding: 20px 16px space: 12px line-spacing: 8px
    Label { text: "第一行" width: match_parent height: 24px margin-bottom: 4px }
    Label { text: "第二行" width: match_parent height: 24px } }
```

## 3. 两轴对齐：交叉轴与主轴读**不同**属性

这是最常踩的坑：`v-align` 在 `VLayout` 上**不是**垂直居中，写了不报错也不生效；反过来 `h-align` 也管不了 `VLayout` 的垂直位置。

| 容器 | 交叉轴读 | 主轴读 |
|------|----------|--------|
| `VLayout` | 水平 ← `h-align` | 垂直 ← **`justify-content`** |
| `HLayout` | 垂直 ← `v-align` | 水平 ← **`justify-content`** |

`align` / `gravity` 是 `h-align + v-align` 的复合简写，只负责**交叉轴**（及叶子件的内容对齐），不能替代主轴的 `justify-content`。

```text
# ✅ 双向居中（根容器 VLayout）：交叉轴 h-align + 主轴 justify-content
VLayout { width: match_parent height: match_parent h-align: center justify-content: center
    VLayout { width: 420px height: wrap_content padding: 22px
              Label { text: "登录" width: match_parent height: 28px } } }

# ❌ v-align 在 VLayout 上不生效，卡片仍贴顶
VLayout { width: match_parent height: match_parent h-align: center v-align: center
    VLayout { width: 420px height: wrap_content } }

# HLayout 反过来：交叉轴 v-align，主轴仍是 justify-content
HLayout { width: match_parent height: 64px v-align: center justify-content: center
          Label { text: "水平居中靠 justify-content" } }
```

**三条边界**：主轴上有 `weight` 时整段 `justify-content` 跳过（余量已被权重吃掉）；`slack` 为负钳 0；
`wrap_content` 容器可用空间≈已用空间时各模式自动退化成 `start`。

## 4. 主轴分配：weight 与 justify-content 互斥

`weight` 按剩余空间比例分配，写在**子件**上；`justify-content` 写在**容器**上。两者不要同时指望：有 `weight` 的主轴上 `justify-content` 被跳过。

```text
HLayout { width: match_parent height: 56px space: 12px v-align: center
    Image { src: "assets/image/icons/book.svg" tint: #5B8FF9 width: 40px height: 40px }
    Label { text: {{title}} width: 0 weight: 1 height: 24px elide: end }
    Button { text: "去完成" width: 84px height: 32px @click: "go_task" } }
```

`justify-content` 可选 `start / end / center / space-between / space-around / space-evenly`；
写在叠放 / 网格容器里按「不识别即不生效」处理，不报错也不猜。

## 5. 流内 x/y：相对落点偏移（不占流位）

流式 `VLayout` / `HLayout` 的子件写 `x` / `y`，是在布局算出的落点上**再平移**本件与整棵子树；
主轴游标不推进，兄弟仍按原顺序紧排。适合角标往里收几像素、装饰轻微错位。

```text
HLayout { width: match_parent height: 48px space: 8px v-align: center
    Icon { src: "assets/image/icons/star.svg" tint: #FF7A29 width: 20px height: 20px
           x: -4px y: 2px }              # 只平移本件，后面的 Label 仍紧排
    Label { text: "收藏" width: wrap_content height: 24px } }
```

> **不是 CSS `position: absolute`**：要任意绝对坐标走第 7 节的浮层 `position: custom`。
> `Badge` 另有流内专属的 `offset-x` / `offset-y`（可负、向内收，`corner` 定位角）。

```text
Badge { width: 44px height: 40px value: "3" type: error offset-x: 8px offset-y: 8px
        Icon { src: "assets/image/icons/gift.svg" tint: #FF7A29
               width: match_parent height: match_parent } }
```

## 6. 叠放容器：FrameLayout / StackLayout

叠放族让子件**共占同一区域**，落点三级回落：子件显式 `h-align/v-align` > 子件简写 `align` > 容器声明 > 左/上。
**没有像素 offset**，要像素级微调请出图合并或用第 5 节的流内偏移。

```text
FrameLayout { width: match_parent height: 120px
    Image { src: "assets/image/pet/hero_bg.png" width: match_parent height: match_parent fit: cover }
    Label { text: "第 3 关" h-align: center v-align: bottom
            width: match_parent height: 28px color: #ffffff } }
```

`StackLayout` 只渲染当前页，非当前页靠 `hidden` 级联懒渲染（不占位、不占 gap）。

## 7. 浮层定位：position + x/y + offset

`Popup / Dialog / SpeedDial` 等浮层不参与流：
`position` 可用 `top / left / right / bottom / center`，`position: custom` 配合 `x/y` 才是**屏幕绝对坐标**；
`offset-x / offset-y` 在落点基础上再平移原点（可为负，只平移不改尺寸）。非法词会告警并回落居中。

```text
# 任意绝对坐标
Dialog { position: custom x: 60px y: 90px width: 240px height: 140px
    Label { text: "任意绝对坐标" width: match_parent height: wrap_content } }

# 单轴落点 + 偏移
Popup { position: right offset-x: -30px offset-y: 40px
         content: "右上角再往左下挪" }
```

> 浮层默认落点的唯一权威是 `huiyu-gui-ui/src/tree/locate.rs` 的 `is_floating_component` 白名单 +
> `compute_floating_pos` + `floating_offset`。ContextMenu（光标锚点）、SpeedDial（右下 FAB）、
> Notification（边角 toast）属**锚定位**，不要改成居中，否则点击命中会错位。

## 8. 换行：flex-wrap

主轴放不下时折行。未写 / 子件 < 2 / 主轴无界 / 子件含 `weight` 或 `match_parent` 时退回单行。

```text
HLayout { width: 320px height: wrap_content flex-wrap: true space: 8px line-spacing: 6px
    Label { text: "语文" width: 88px height: 28px }
    Label { text: "数学" width: 88px height: 28px }
    Label { text: "英语" width: 88px height: 28px } }
```

## 9. 常见坑速查

| 现象 | 原因 | 处理 |
|------|------|------|
| VLayout 里 `v-align: center` 没反应 | `v-align` 只管交叉轴（水平） | 主轴改 `justify-content: center` |
| 设了 `justify-content` 仍不居中 | 子件有 `weight`，或容器 `wrap_content` 余量为 0 | 去掉 weight / 给容器确定尺寸 |
| `padding` 写了不生效 | 同一件上写了 `padding-*` 单边 | 只留一种写法 |
| 流内 `x/y` 没把兄弟挤开 | 流内偏移本就不占流位 | 要占位改 `margin` / `space` |
| 叠放容器里 `x/y` 无效 | 叠放族无像素 offset | 用 `align` 关键字或出图合并 |
| 浮层写在流里却按绝对坐标跑 | `position: custom` 只在浮层生效 | 普通容器用流内偏移 |

## 相关文档

- [通用属性](universal_attributes.md) — 颜色 / 字体 / 显隐 / 新增属性与 `:hover` 口径
- [容器 container](container.md) — 各容器的属性全集与「自绘容器统一布局口径」
- [悬浮窗 floatLayout](float_layout.md) — 可拖拽悬浮工具面板（非静态装饰容器）
- [图片 image](image.md) — `fit` / SVG / `tint` / `rotate` 等图片专有属性
