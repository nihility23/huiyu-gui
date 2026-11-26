# 通用属性（所有组件适用）

> 本文是框架通用属性的**权威清单**。源码定义见 [`huiyu-gui-core/src/catalog.rs`](../../huiyu-gui-core/src/catalog.rs) 的 `UNIVERSAL_ATTRS`（48 项）；「布局补充」一节列出布局引擎同样泛化消费、但未列入该常量的常用属性。
>
> 通用属性**对任意组件均可书写**，由布局引擎 / 样式解析 / 构建期指令统一消费，不依赖逐组件工厂臂。同名属性若某组件自身也声明（如 `Button.text`、`List.color`），**组件专有口径优先**。所有属性写入后都要确认有真实消费点——登记了却没人读的值「写了不报错也完全不生效」（见 catalog 门禁 ⑭）。
>
> 事件属性（`@...`）不属于本文的属性表，合法事件全集见 [ReadMe §6.1](../../ReadMe.md)。

## 尺寸、位置与间距

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `id` | DSL 字符串标识，供 `global_api::with_widget_by_id` 等门面命令式定位 | string | — | — |
| `name` | 组件命名（用于层级/自动化定位） | string | — | — |
| `x` / `y` | 绝对坐标（Box / 绝对布局中生效；浮层可由 `position` 覆盖自动计算） | number (px) | — | 0 |
| `width` / `height` | 尺寸，支持 `px` / `50%` / `match_parent` / `wrap_content`（详见 [§4.1](../../ReadMe.md)） | number / string | 见说明 | — |
| `weight` | 布局中按剩余空间分配的相对权重；与 `justify-content` 互斥 | number | > 0 | — |
| `min-width` / `min-height` | 最小尺寸 | number (px) | — | 0 |
| `max-width` / `max-height` | 最大尺寸 | number (px) | — | — |
| `margin` | 外边距 | number (px) | 1~4 值简写 | 0 |
| `padding` | 内边距（容器类生效；写了任一边 `padding-*` 则整体不生效） | number (px) | 1~4 值简写 | 0 |
| `space` | 布局容器内相邻子组件间距（行间距另见 `line-spacing`） | number (px) | — | 0 |
| `gap` | `space` 的同义写法（部分容器/流式内容消费） | number (px) | — | 0 |

## 显隐、状态与构建期指令

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `visible` | 是否可见（保留实例，仅切换显示） | boolean | true / false | true |
| `hidden` | 通用显隐位：不渲染、不占布局空间、不建控件、不参与交互，且**级联**整棵子树；与 `visible` 的区别见 [container.md](container.md) | boolean | true / false | false |
| `enabled` | 是否启用交互 | boolean | true / false | true |
| `disabled` | `enabled` 的反向写法 | boolean | true / false | false |
| `opacity` | 渲染层透明度：≤1 按分数、`0..255` 按字节、`"50%"` 百分比；**级联**整棵子树，宿主内层件各自独立生效；`0` 仍占位、仍可点。详见 [container.md](container.md) 的 opacity 节 | number / string | `0..1` / `0..255` / `"50%"` | 1 |
| `if` / `else-if` / `else` | 连续兄弟互斥显隐的语法糖，构建期折叠为各分支 `hidden` 表达式，不建工厂臂 | expression | 布尔表达式 | — |

## 颜色、字体与边框

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `background` / `background-color` | 背景色 / 渐变（渐变值须加引号） | string | `#rrggbb` / `#rrggbbaa` / 颜色关键字 / `"linear-gradient(...)"` | 主题色 |
| `color` | 前景 / 文字颜色 | string | 颜色值 / 渐变 | 主题色 |
| `font-size` | 字号 | number (px) | — | 主题值 |
| `font-family` | 字体族 | string | — | 主题值 |
| `font-weight` | 字重 | string | thin / light / normal / medium / bold | normal |
| `line-height` | 行高 | number | — | — |
| `border` | 边框简写（宽度 + 线型 + 颜色） | string | `"1px solid #888888"` | — |
| `border-width` | 边框宽度 | number (px) | — | — |
| `border-color` | 边框颜色，支持纯色或渐变（渐变值须加引号） | string | 颜色值 / 渐变 | — |
| `border-radius` | 圆角半径 | number (px) | — | 0 |
| `box-shadow` | 阴影（多层圆角矩形叠加；数值可省 `px`，颜色支持 `#rrggbb` / `rgba(...)`） | string | `"偏移X 偏移Y [模糊] [扩散] [颜色]"` | 无阴影 |

## 对齐、分布与拖拽

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `align` / `gravity` | `h-align` + `v-align` 的双轴复合简写（二者同义）；逐轴回落链「子件显式 > 子件简写 > 容器显式 > 容器简写 > left/top」。组合值裸写 `left\|bottom` 与引号版等价 | string | left / right / top / bottom / center / center_horizontal / center_vertical / 组合值 | 不声明 |
| `h-align` / `v-align` | 交叉轴落位与内容对齐（9 类自绘容器同样消费，不适用面见 [container.md](container.md)）；**没有** `start` / `end` / `stretch` 档 | string | h: left / center / right；v: top / center / bottom | h: left，v: top |
| `justify-content` | **主轴**剩余空间分配；与 `weight` 互斥，容器 `wrap_content` 或有 `match_parent` 子件时自动退化 | string | start / end / center / space-between / space-around / space-evenly | start |
| `flex-wrap` | 主轴放不下时是否折行；未写 / 件数<2 / 主轴无界 / 子件含 weight 或 match_parent 时退回单行 | boolean | true / false | false |
| `line-spacing` | 行（`VLayout` 为列）与行之间的间距；未写回落 `space` / `gap` | number (px) | — | 回落 space/gap |
| `draggable` | 是否允许拖拽 | boolean | true / false | false |
| `drop-target` | 是否作为放置目标 | boolean | true / false | false |

## 文本溢出

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `elide` | 超宽时省略号方向（Label / Text / Button / Tab / Table / List 消费） | string | start / middle / end / none | none |
| `max-lines` | 最大行数，`0` = 不限；`>0` 时末行按 `elide` 加 `…` | number | ≥ 0 | 0 |

## 焦点、无障碍与构建期指令

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `focusable` | 逐件退出 / 进入 Tab 焦点链（消费点 `collect_focus_walk`） | boolean | true / false | 依组件 |
| `tab-index` | 覆盖树序的焦点次序（消费点 `collect_focus_walk`） | number | ≥ 0 | — |
| `accessible-name` | 无障碍名称（消费点 `build_a11y_nodes`） | string | — | — |
| `accessible-role` | 无障碍角色 | string | — | — |
| `accessible-hidden` | 从无障碍树中隐藏 | boolean | true / false | false |
| `action` | 声明式动作引用键（消费点 `widget_factory::apply_actions_rec`，值为 action id） | string | — | — |
| `stop-propagation` | 冒泡阻断（构建期折叠进注册表，值为 `true` / `all` 或事件名列表） | boolean / string | true / all / 事件名列表 | — |
| `layer-dock` | 常驻层把手：值为目标层 `ui_name`，由注册表消费、不下发组件 | string | 层名 | — |
| `layer-strip` | 常驻层条带把手（同上） | string | 层名 | — |

## 布局补充（泛化消费但未列入 `UNIVERSAL_ATTRS`）

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `padding-left` / `padding-top` / `padding-right` / `padding-bottom` | 单边内边距，优先于 `padding` 简写（口径见 [container.md](container.md)） | number (px) | 0 |
| `flex-wrap` | 见上表（部分 tag 的属性表单独登记，语义一致） | boolean | false |
| `line-spacing` | 见上表（部分 tag 的属性表单独登记，语义一致） | number (px) | 回落 space/gap |
| `box-shadow` | 见上表（部分 tag 的属性表单独登记，语义一致） | string | 无阴影 |

> 上述补充项与 `UNIVERSAL_ATTRS` 的差别只在**登记位置**：前者由具体 tag 的属性表 + 布局引擎消费，后者由泛化通道消费；两者对所有组件都可用。

## 常用事件（`@` 前缀）

事件不属于属性表，写法为 `@事件名: "回调名"`（或绑定表达式）。常见项：`@click`、`@input`、`@change`、`@confirm`、`@mouseenter`、`@mouseleave`、`@mousedown`、`@mouseup`、`@keydown`、`@keyup`、`@focus`、`@blur`、`@dragstart`、`@drop`。合法事件全集见 [ReadMe §6.1](../../ReadMe.md)；各组件的推荐事件表见对应组件文档末尾的 `XXX Events` 章节。
