# 通用属性（所有组件适用）

> 本文是框架通用属性的**权威清单**，并收录历轮新增属性与定案用法；每条都有可直接抄改的 `.ui` 片段。
> 源码定义见 [`huiyu-gui-core/src/catalog.rs`](../../../huiyu-gui-core/src/catalog.rs) 的 `UNIVERSAL_ATTRS`（49 项）。
>
> **布局属性已单独成页** → [layout.md](layout.md)（尺寸、间距、对齐、主轴分配、换行、流内偏移、浮层定位）。
> 通用属性**对任意组件均可书写**，由布局引擎 / 样式解析 / 构建期指令统一消费；同名属性若组件自身也声明（如 `Button.text`、`List.color`），**组件专有口径优先**。登记了却没人读的值「写了不报错也完全不生效」（catalog 门禁 ⑭）。
>
> 事件属性（`@...`）不属于本文的属性表，合法事件全集见 [ReadMe §6.1](../../../ReadMe.md)。

## 新增属性速查（历轮闭环汇总）

| 属性 / 写法 | 归属 | 要点 | 详细 |
|-------------|------|------|------|
| `letter-spacing` | 通用白名单 | 字距；当前消费点在 `Label`，渲染宽与 `wrap_content` 同源 | [文字](#文字) |
| `src` 写 `.svg` | `Image` / `Icon` | SVG 直出（resvg），`Button.icon` / `Input.prefix-icon` 同样支持 | [图片专有](#图片与图标专有属性) |
| `tint` | `Image` / `Icon` | 一张源图换任意色，保留逐像素 alpha，可绑定 | [图片专有](#图片与图标专有属性) |
| `rotate` | `Image` / `Icon` | 静态旋转（度）；CPU 光栅化，只改视觉、不动布局盒与命中区 | [图片专有](#图片与图标专有属性) |
| `fit` | `Image` / `Icon` | 填充模式；`Icon` 缺省 `contain` | [图片专有](#图片与图标专有属性) |
| `box-shadow` | 容器族 + `Image` / `Icon` | 阴影可直接写在 Image 上；blur 越大台阶越粗，建议 ≤ 18px | [颜色与背景](#颜色与背景) |
| `:hover { ... }` | 伪类（非属性） | Input 的色值**必须加引号**；Button 两种都行 | [伪类 hover](#伪类-hover色值口径按组件分裂) |
| `x` / `y`（流内） | 布局 | 相对落点偏移，不占流位；与浮层绝对坐标不是一回事 | [layout.md](layout.md#5-流内-xy相对落点偏移不占流位) |
| `h-align` / `v-align` / `justify-content` | 布局 | 两轴读不同属性：VLayout 垂直居中只能 `justify-content` | [layout.md](layout.md#3-两轴对齐交叉轴与主轴读不同属性) |
| `if` / `else-if` / `else` | 通用白名单 | 条件渲染，构建期折叠为各分支 `hidden` | [显隐与状态](#显隐与状态) |
| `border-style` | **已摘除** | 全仓零消费点的死登记，写了无效，不要使用 | 本节下方说明 |

> `border-style` 已从 `UNIVERSAL_ATTRS` 与属性面板摘除；`linear-gradient` 须整体加引号；
> 渐变祖先会中断 `Label` 的继承底色——这三条都在下面对应小节展开了。

---

## 标识与构建期属性

| 属性 | 说明 | 类型 | 消费点 |
|------|------|------|--------|
| `id` | DSL 字符串标识，供 `global_api::with_widget_by_id` 等命令式定位 | string | 注册表 |
| `name` | 组件命名（层级 / 自动化定位） | string | 注册表 |
| `action` | 声明式动作引用键（值为 action id） | string | `widget_factory::apply_actions_rec` |
| `stop-propagation` | 冒泡阻断：`true` / `all` 或事件名列表 | boolean / string | build 阶段折叠进注册表 |
| `layer-dock` / `layer-strip` | 常驻层把手 / 条带把手，值为目标层 `ui_name` | string | 注册表，不下发组件 |

条件分支已改为组件形式（`Case` / `When` / `Else`），不再占用通用属性键；详见
[条件分支组件 conditional_branch](conditional_branch.md)：

```text
Case {
    When { condition: {{locked}} Icon { src: "assets/image/icons/lock.svg" tint: #9A9AA6 width: 16px height: 16px } }
    When { condition: {{streak >= 7}} Label { text: "连击 7 天" width: wrap_content height: 20px color: #FF7A29 } }
    Else { Label { text: {{today_tip}} width: wrap_content height: 20px color: #9A9AA6 } }
}
```

## 显隐与状态

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `visible` | 是否可见（保留实例，仅切换显示） | boolean | true |
| `hidden` | 不渲染、不占位、不建件、不交互，且**级联**整棵子树；与 `visible` 区别见 [container.md](container.md) | boolean | false |
| `enabled` / `disabled` | 是否启用交互（互为反向） | boolean | true / false |
| `opacity` | 渲染层透明度：`≤1` 按分数、`0..255` 按字节、`"50%"` 百分比；**父链逐级相乘**，宿主内层件各自独立；`0` 仍占位、仍可点 | number / string | 1 |

```text
# 级联：父 0.5 × 子 0.5 ⇒ 更淡；父不写则子 0.5 与直接写 0.5 同值
VLayout { opacity: 0.5 width: match_parent height: wrap_content
    Label { text: "再淡一点" opacity: 0.5 width: wrap_content height: 24px } }

# 悬停变化不能用 :hover { opacity }（登记边界）——用 VisualState 覆盖 + Transition 补间
Button { text: {{btn_text}} width: 120px height: 40px
         VisualState { name: "dim" when: {{finished}} opacity: 0.35 }
         VisualStateTransition { property: "opacity" duration: 400 easing: "ease-in-out" }
         @click: "start_lesson" }

# opacity: 0 只是看不见，仍占位、仍可点；要彻底拿掉用 hidden: true
```

## 颜色与背景

| 属性 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| `background` / `background-color` | 背景色 / 渐变（**渐变值须整体加双引号**） | string | `#rrggbb` / `#rrggbbaa` / 颜色关键字 / `"linear-gradient(...)"` | 主题色 |
| `color` | 前景 / 文字颜色（也吃渐变串） | string | 颜色值 / 渐变 | 主题色 |
| `box-shadow` | 阴影，多层圆角矩形叠加逼近高斯；`px` 可省，颜色支持 `#rrggbb` / `rgba(...)`；容器族与 `Image` / `Icon` 均已登记 | string | `"x y [blur] [spread] [颜色]"` | 无阴影 |

**渐变语法**：`linear-gradient(dir, colorA [pos], colorB [pos], …)`。方向支持 `to right/left/bottom/top`、四角（`to bottom right`，词序可换）与 `Ndeg`（`0deg` 指正上、顺时针），缺省 `to bottom`；色标可带 `0.0~1.0` 位置，至少两个。

**颜色格式**：普通颜色属性认 `#rrggbb` / `#rrggbbaa` / 英文色名 / `transparent`，没有 `rgba()` 函数（想带透明通道就用 8 位 hex）。`box-shadow` 的颜色段另走阴影解析器，可写 `rgba(...)`。

```text
# 渐变值必须整体加引号：词法器按 , ; 切分、不识括号
Label { text: "英语" color: #ffffff
        background-color: "linear-gradient(135deg, #5B8FF9, #8B7BE8)"
        width: 160px height: 48px border-radius: 12px }

# 卡片投影：blur ≤ 18px（6 层 × 3px 台阶不可辨）+ 低 alpha
VLayout { width: 420px height: wrap_content background-color: #ffffff border-radius: 22px
          box-shadow: 0px 6px 18px #5a2c051f }
```

### 两条硬约束

1. **渐变祖先会中断 `Label` 的继承底色**：祖先是渐变时，构建期给 `Label` 播种的继承底色回落为**主题白**，于是白字压白底。写不写 `transparent` 都一样——只要中间任何一层祖先是渐变就断。
   处理：色块头改**实底**（层次靠字色分级 + `Icon { tint }`）；必须渐变时把渐变串**直接写在文字件自己身上**；渐变容器内子件给实底色（与卡首色标同色），绝不写 `transparent`。

```text
# ✅ 头区实底，子 Label 吃继承色
VLayout { background-color: #FF7A29 border-radius: 22px padding: 22px
          Label { text: "翙羽学习" color: #ffffff width: match_parent h-align: center } }

# ❌ 头区给渐变 ⇒ 每条 Label 自铺白底，白字压白底
VLayout { background-color: "linear-gradient(135deg, #FF9A4D, #FF7A29)"
          Label { text: "翙羽学习" color: #ffffff } }
```

2. **`box-shadow` 的 blur 与台阶粗细线性相关**：软渲无模糊原语，用同心圆角矩形逐层填充。层数 = `blur ≤ 0.5` → 1 层，否则 `round(blur/2)` 钳在 **2..6**；相邻层间距 = `blur / 层数`。`blur: 40px` 封顶 6 层 × 6.7px/层，肉眼可见一圈圈阶梯；`18px` 则 6 层 × 3px 不可辨。
   要柔光请**降 alpha、加 offset**，不要升 blur；大半径柔光叠两层小 blur（外层 alpha 更低）比单层大 blur 平滑。

```text
# ❌ blur 40px：台阶明显，像一圈粗边
VLayout { box-shadow: 0px 16px 40px #3d3d7a33 }

# ✅ 两层小 blur 叠加，范围更大但没有台阶
VLayout { box-shadow: 0px 4px 10px #5a2c0514 }   # 内层定形
VLayout { box-shadow: 0px 10px 16px #5a2c0510 }  # 外层柔化（外套同圆角容器）
```

## 文字

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `font-size` / `font-family` / `font-weight` | 字号 / 字体族 / 字重（thin / light / normal / medium / bold） | number / string | 主题值 |
| `line-height` | 行高，**像素值**；不写 = `font-size + 4` | number | — |
| `letter-spacing` | 字距（像素），当前消费点在 `Label`：渲染逐字符推进、`wrap_content` 宽同步计入，居中 / 右对齐不偏；其它组件登记了但不改字形 | number (px) | 0 |
| `elide` | 超宽省略号方向：start / middle / end / none（Label / Text / Button / Tab / Table / List 消费） | string | none |
| `max-lines` | 最大行数，`0` = 不限；`>0` 时末行按 `elide` 加 `…` | number | 0 |

```text
# font-weight / line-height 跨组件生效；line-height 是像素值
Label { text: "本周学习报告" font-size: 22px font-weight: bold line-height: 30px
        width: match_parent height: 30px color: #303133 }

# letter-spacing：字距影响真实绘制宽，居中不偏
Label { text: "本周学习报告" letter-spacing: 2px font-size: 18px align: center
        width: wrap_content height: 26px color: #303133 }

# 多行长文本 + 行距；超宽省略
Label { text: {{teacher_comment}} multiline: true line-height: 22px
        width: 200px height: 44px elide: end max-lines: 2 color: #67c23a }
```

> `align` / `gravity` 是 `h-align + v-align` 的复合简写（只管交叉轴与内容对齐）；
> 容器**主轴**居中必须用 `justify-content`，详见 [layout.md 第 3 节](layout.md#3-两轴对齐交叉轴与主轴读不同属性)。

## 边框

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `border` | 边框简写（宽度 + 线型 + 颜色），如 `"1px solid #888888"` | string | — |
| `border-width` | 边框宽度 | number (px) | — |
| `border-color` | 边框颜色，支持纯色或渐变（渐变须加引号） | string | — |
| `border-radius` | 圆角半径；建件期按单值四角同圆，未暴露四角独立声明 | number (px) | 0 |

```text
VLayout { width: 200px height: 80px border: "1px solid #e8e2d8"
          border-color: #FF7A29 border-radius: 12px padding: 12px }
```

## 焦点与无障碍

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `focusable` | 逐件退出 / 进入 Tab 焦点链（消费点 `collect_focus_walk`） | boolean | 依组件 |
| `tab-index` | 覆盖树序的焦点次序（同上） | number | ≥ 0 |
| `accessible-name` / `accessible-role` | 无障碍名称 / 角色（消费点 `build_a11y_nodes`） | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | boolean | false |

```text
Button { text: "提交" focusable: true tab-index: 1 accessible-name: "提交答案" @click: "submit" }
```

## 图片与图标专有属性

> 以下不在 `UNIVERSAL_ATTRS` 里，是 `Image` / `Icon` 的专有登记（见 `catalog.rs` 的 `pair("Image", …)` / `pair("Icon", …)`）。
> `Icon` 是独立组件，构造 `Image` 实例，**缺省 `fit: contain`**，与 `Image` 共用解码 / 换色 / 缩放缓存。

| 属性 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `src` | 图片路径，支持 PNG / JPG 等位图与 **`.svg`**（后缀或文件头嗅探，SVG 等比放大到最长边 ≥ 96px 后出图）；`Button.icon` / `Input.prefix-icon` 同一入口 | string | — |
| `fit` | 填充模式：`contain` / `cover` / `fill` 等，详见 [image.md](image.md#fit-可选值)；`Icon` 缺省 `contain` | string | 依组件 |
| `tint` | 换色：保留每像素 alpha、把 RGB 整体替换；`none` / 空串撤换色；可绑定 `{{字段}}` 随状态变 | color | 无 |
| `rotate` | 静态旋转角度（度，写 `15` 或 `15deg` 均可）；CPU 光栅化、最近邻插值，**不动布局盒与命中区**；非法值保留旧角度 | number / string | 0 |
| `box-shadow` | 阴影，口径同上文；可直接写在 `Image` / `Icon` 上，不必再外套圆角容器 | string | 无阴影 |

```text
# 一张源图 + tint 换色，三种状态不换 src
Image { src: "assets/image/icons/star.png" tint: #FF7A29 width: 24px height: 24px fit: contain }
Image { src: "assets/image/icons/star.png" tint: {{star_color}} width: 24px height: 24px fit: contain }

# SVG 直出 + 阴影 + 旋转（多色 SVG 不写 tint 即保留原色）
Icon { src: "assets/image/icons/book.svg" tint: {{theme_color}} width: 46px height: 46px
       background-color: #FFE4CC border-radius: 12px box-shadow: 0px 4px 10px #1f293733
       rotate: 15 }

# 单色图标位：Icon 缺省 fit: contain
Icon { src: "assets/image/icons/star.svg" tint: #ffffff width: 20px height: 20px }
```

> `rotate` 只改视觉，缩放请用 `width` / `height`；动态旋转走 `PropertyAnimation` / `BehaviorAnimation`。
> 圆形 / 异形图标若要求阴影轮廓贴合，仍可外套圆角容器（观感取舍，不是属性失效）。

## 伪类 hover：色值口径按组件分裂

`:hover` 是伪类块，不是属性表成员。同一个色值写法在不同组件上后果不同：

- **Input（含 InputNumber）**：只匹配 `AttrValue::String`，裸 `#hex` 会被词法器 token 成 `Color` 并被**静默丢弃**。伪类里**只登记 `background-color` / `border-color` 两项**，写 `color` / `font-size` 等不生效。
- **Button 等**：走 `pseudo_color()`，`Color` 与 `String` **都吃**，属性集更宽；项目统一不加引号，与静态声明保持一致。

```text
# ✅ Input：伪类里的色值必须加双引号
Input { placeholder: "student" text: {{username}} height: 40px
        border-width: 1px border-color: #e8e2d8 border-radius: 10px
        :hover { border-color: "#FFB37A" } }

# ❌ 不加引号 ⇒ token 成 Color，Input 静默忽略
Input { border-color: #e8e2d8 :hover { border-color: #FFB37A } }

# Button：两种写法都行
Button { text: "登 录" background-color: #FF7A29 border-width: 0
         :hover { background-color: #ff8b4d } @click: "do_login" }
```

## 布局属性（已拆出）

`width/height`、`x/y`、`margin/padding`、`space/gap/line-spacing`、`weight`、`align/gravity/h-align/v-align`、`justify-content`、`flex-wrap`、`position`、`offset-x/offset-y`、`draggable/drop-target` 等布局属性的语义、两轴口径与示例，统一见 **[layout.md](layout.md)**。

> 旧文档「布局补充」一节的 `padding-*` / `flex-wrap` / `line-spacing` / `box-shadow`：
> 前三项在 [layout.md](layout.md)，`box-shadow` 在本页 [颜色与背景](#颜色与背景)。
> 差别只在**登记位置**（泛化通道 vs 具体 tag 属性表），两者对所有组件都可用。

## 枚举属性：统一解析与规范词表

带封闭取值域的属性（`direction`、`fit`、`text-direction`、`elide`、`h-align`、`v-align` 等）走框架统一的「字符串 → 语义枚举」解析层，源码在 `huiyu-gui-ui/src/tree/attr_enum.rs`：

- **词法取值口径唯一**：`AttrValue::keyword()` 决定哪些词法变体当作字符串读（`String/Color/Url/Interpolation/Expression/Template`），core 的 `get_attr_string` 与布局层的 `get_attr_as_string` 都复用它，不再各存一份 match。
- **语义解析唯一**：`KeywordEnum` trait + `parse_enum::<E>()` / `get_attr_enum::<E>()` 统一做「归一化（trim / 小写 / `_`↔`-`）→ 别名收敛 → 解析」，**未知值去重告警 + 回落默认**，通过统一降级出口（`degrade_warn`，`attr-value` 域）输出，不再静默失效。
- **规范词表单一真源**：`attr_enum::enum_values(name)`（catalog 门面 `catalog::enum_values` 转发）给出封闭词表，设计器属性面板的下拉选项与运行期校验共用它。

规范词表与兼容别名：

| 属性 | 规范值（下拉选项） | 兼容别名 |
| --- | --- | --- |
| `direction` / `orientation` | `vertical` / `horizontal` | `v` / `h` |
| `fit` | `contain` / `cover` / `fill` / `fit-width` / `fit-height` / `scale-down` / `none` | `FitWidth` 等驼峰写法 |
| `text-direction` | `ltr` / `rtl` | `left-to-right` / `right-to-left` |
| `elide` | `start` / `middle` / `end` | — |
| `h-align` | `left` / `center` / `right` | — |
| `v-align` | `top` / `center` / `bottom` | — |

> **写错会告警**：如 `direction: diagonal` 会在首次出现时输出一条 `attr-value` 降级告警，随后按组件默认回落（容器方向按 tag 兜底：`Layout/VLayout` 纵向、`HLayout` 横向）。同名不同义的开放属性（`type`/`mode`/`size` 等）**不在此列**——它们的词表由各自控件定义，catalog 不假造。

## 常用事件（`@` 前缀）

事件不属于属性表，写法为 `@事件名: "回调名"`（或绑定表达式）。常见项：`@click`、`@input`、`@change`、`@confirm`、`@mouseenter`、`@mouseleave`、`@mousedown`、`@mouseup`、`@keydown`、`@keyup`、`@focus`、`@blur`、`@dragstart`、`@drop`。合法事件全集见 [ReadMe §6.1](../../../ReadMe.md)；各组件的推荐事件表见对应组件文档末尾的 `XXX Events` 章节。
