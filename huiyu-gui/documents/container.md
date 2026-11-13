# Container 布局容器

## 概述

布局容器用于组织页面上组件的排列方式。Huiyu GUI 提供 `Window`（根容器）、`HLayout` / `VLayout`（线性流式）、`BoxLayout` / `FrameLayout`（叠放）、`GridLayout`（网格）五类容器，配合 [ScrollView 滚动容器](scrollview.md) 构建完整页面。

## 代码演示

### Window（根容器）

整个应用的顶层容器，可包含布局、组件以及浮层类组件（`Popup` / `Dialog` 放在 `Window` 下、不随滚动偏移）。

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px
    # ... 子组件
}
```

#### 无边框窗口（`borderless`）

在 Window 根声明 `borderless: true`（别名 `frameless`，等价 `decorations: false`），**建窗时**移除系统标题栏与边框装饰。无边框后窗口的移动与关闭需自绘标题栏并经 API 自理：

```qml
Window {
    title: "无边框窗口"
    borderless: true            # 别名 frameless；等价 decorations: false
    width: 720px
    height: 460px

    BoxLayout {                 # 自绘标题条：内容层 + 拖动捕获层叠放
        width: match_parent
        height: 48px
        HLayout {
            width: match_parent height: match_parent
            Label { text: "按住此条可拖动" width: 0 weight: 1 }
            Button { text: "✕" @click: "on_close_click" }
        }
        MouseArea {             # 只盖标题条左侧，避开 ✕ 按钮
            width: 420px height: 48px
            @mousedown: "on_titlebar_mousedown"
        }
    }
}
```

```rust
#[callback] async fn on_close_click(&mut self) {
    Application::close_current_window();  // 主线程销毁窗口；末窗则退出应用
}
#[callback] async fn on_titlebar_mousedown(&mut self, _event: &Event) {
    Application::drag_current_window();   // 系统级拖动（Windows/macOS/X11 有效）
}
```

窗口操作 API（`Application` 关联函数，任意线程可调、内部回投 winit 主线程执行）：

| API | 说明 |
|------|------|
| `close_window(window_id)` | 关闭指定 ID 窗口；桌面端在主线程走与点击系统关闭按钮一致的销毁流程 |
| `close_current_window() -> bool` | 关闭当前活跃窗口（优先焦点窗，无焦点回退首窗） |
| `drag_window(window_id)` | 对指定窗口发起系统级拖动，需处于鼠标按下上下文 |
| `drag_current_window() -> bool` | 拖动当前活跃窗口，配合无边框自绘标题栏的 `@mousedown` |
| `set_window_icon(window_id, path)` | 运行时替换指定窗口的标题栏 / 任务栏图标（`path` 为资源路径，空/加载失败则清除回默认） |
| `set_current_window_icon(path) -> bool` | 替换当前活跃窗口的图标 |
| `set_default_window_icon(path)` | 设置**全局默认图标**（一般在 `configure` 调一次）：此后建窗时凡 DSL 未声明 `icon` 的窗口都沿用它；已声明 `icon` 的窗口以自身为准 |
| `get_default_window_icon() -> String` | 读取当前全局默认图标路径；空串表示未设置（经 `global_api` 调用） |

> 💡 图标也可**声明式**指定：`Window { icon: "资源路径" }`，建窗时即应用（Windows 下替换任务栏默认图标）。`icon` 经 `asset_image::load_rgba` 解码为 RGBA8，支持 PNG/JPG 等；路径为空或解码失败则保留系统默认图标，不影响建窗。运行时替换仅在桌面端生效（Web/Android 无系统任务栏图标概念，静默忽略）。


> ⚠ 无边框属系统窗口装饰，**仅建窗时生效**：须经 `navigate_to_view` 以 Window 根视图另开新窗；原地导航（`navigate_to_view_in_place`）复用旧窗口，边框配置不会应用。可运行演示见示例应用 `ac/borderless_window`（启动中心「无边框窗口」卡片）。**Android 单窗口**：`Window` 根导航也走原地替换（不建新窗），且 Android 本身无系统窗口装饰概念，`borderless` 不适用（界面恒为全屏 Activity）。

#### 窗口层级与显示形式（`window-level` / `display-mode`）

两个属性都描述**建窗期**的窗口形态（与 `borderless` 一样只在窗口创建那一刻应用；原地导航复用旧窗口不生效）。取值大小写、下划线/连字符均可（内部归一为小写 kebab），非法值仅告警并回退 `normal`，不会中断建窗。

```qml
Window {
    title: "置顶居中小窗"
    width: 480px
    height: 320px
    window-level: always-on-top    # 层级：normal / always-on-top / always-on-bottom
    display-mode: centered         # 显示形式：normal / centered / maximized / fullscreen / minimized
}
```

| 属性 | 取值 | 说明 |
|------|------|------|
| `window-level` | `normal`（默认） | 普通层级，随焦点正常压抬。 |
| | `always-on-top` | 始终置顶（等价旧布尔 `always-on-top: true`）。 |
| | `always-on-bottom` | 始终置底。 |
| `display-mode` | `normal`（默认） | 常规窗口，位置由 `x`/`y` 决定（未写则系统默认摆放）。 |
| | `centered` | 按主显示器可用区尺寸把窗口**居中**摆放（建窗前算好物理偏移施加，winit 0.30.13 无运行期 `set_position`）。 |
| | `maximized` | 建窗即最大化（等价旧布尔 `maximized: true`）。 |
| | `fullscreen` | 建窗即全屏（等价旧布尔 `fullscreen: true`，走 Borderless 独占显示模式）。 |
| | `minimized` | 建窗后立即最小化（可见后再补一次 `set_minimized`）。 |

> 零回归：两属性均为**新增**，缺省 `normal` 时不改变既有行为。旧的独立布尔 `always-on-top` / `maximized` / `fullscreen` 仍照常生效——`window-level: normal` 时层级由 `always-on-top` 布尔兜底，`display-mode: normal` 时 `maximized`/`fullscreen` 走布尔 OR，两者不冲突。
>
> 平台边界：`window-level` / `display-mode` 依赖 winit 的多窗口与层级能力。**桌面 / iOS** 完整支持；**Android** 为单窗口 Activity，`window-level` 与 `centered`/`minimized` 无系统语义、静默降级（`fullscreen` 仍可映射全屏 Activity）；**Web** 由浏览器控制窗口，全部为 no-op（不报错）。当前 winit 0.30.13 的 `WindowLevel` 仅 `AlwaysOnBottom / Normal / AlwaysOnTop` 三档，**无 `floating` 及自定义数值档**，写 `floating` 等未支持值会告警回退 `normal`。

### HLayout / VLayout（线性布局）

```qml
HLayout {                 # 水平排列；VLayout 为垂直排列
    width: match_parent
    height: wrap_content
    space: 8px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout`：子组件从左到右排列；`VLayout`：从上到下排列。
- `space`：子组件之间的间距（参与布局偏移计算）。
- `weight`：在兄弟组件中按比例分配剩余空间。
- `justify-content`：**主轴**剩余空间的分配方式（`space` 只管相邻间距，不管两端留白）。取值
  `start` / `end` / `center` / `space-between` / `space-around` / `space-evenly`（缺省 `start`
  = 历史行为）。横向时按左→右、纵向时按上→下平移整棵子树。

```qml
VLayout {
    width: 200px
    height: 400px
    justify-content: "space-between"   # 连字符取值裸写亦可；只有含 `|` 的组合值必须加引号
    Label { text: "置顶" width: 200px height: 100px }
    Label { text: "居中" width: 200px height: 100px }
    Label { text: "置底" width: 200px height: 100px }
}
```

> ⚠ 三条边界，勿凭手感猜：
> - **与 `weight` 互斥**：主轴方向存在 `weight` 子件时，余量已被权重吃满，`justify-content` 不再分布。
>   两者是同一块空间的两种用法，不要混写。
> - **容器必须是定尺的**：`wrap_content` 容器里可用≈已用、余量为 0，任何取值都退化回 `start`。
>   内容溢出容器（余量为负）时钳 0，不会把子件往回推成重叠。
> - **自绘容器同样消费**（M29·G1b）：`Tab` 页模板、`Dialog` / `Drawer` / `FloatLayout` 内容区、
>   `Splitter` 面板内容、`List` / `Tree` / `Table` 行模板、`ScrollView` 内容模板都已接到
>   `locate.rs` 的同一出口上，算式与顶层容器逐位一致。仍**不消费**的只有三处，全部列在下文
>   「不适用清单」里：`Table` 的列单元格模板、`ScrollView` 内的 `GridLayout` / `PathLayout` 档、
>   `Splitter` **面板自身**的比例分配。

### gravity / align（双轴对齐简写）

`gravity` 与 `align` 同义（推荐 `gravity`），一行同时定 `h-align` + `v-align`，不引入第三套对齐语义。

| 写法 | 等价于 | 说明 |
|------|--------|------|
| `gravity: center` | `h-align: center` + `v-align: center` | 双轴都定 |
| `gravity: bottom` | 仅 `v-align: bottom` | **只定垂直轴**，水平轴继续回落容器默认（不会把另一轴拽回 left） |
| `gravity: center_horizontal` | 仅 `h-align: center` | 连字符写法 `center-horizontal` 同等有效 |
| `gravity: "left\|bottom"` | `h-align: left` + `v-align: bottom` | `\|` 不在词法器的标识符字符集内，**组合值必须加引号**——裸写不报错但**静默不生效**（见下文「常见问题」） |

回落优先级（逐轴独立判定）：**子件显式 `h-align`/`v-align` > 子件 `gravity` > 容器显式 `h-align`/`v-align` > 容器 `gravity` > `left` / `top`**。
词汇表为 `left` / `right` / `top` / `bottom` / `center` / `center_horizontal` / `center_vertical`，
不可识别的词按「该轴未声明」逐级回落，不猜方位。

同一套回落链与词表对**自绘容器**同样成立（M29·G1b）：`List` / `Tree` / `Table` 的行模板、`Tab` 页模板、
`Dialog` / `Drawer` / `FloatLayout` 内容区、`Splitter` 面板内容、`ScrollView` 内容模板都调 `locate.rs`
的同一个取值口与算式，容器侧不保留第二份方位词表。只有交叉轴语义本就不存在的三处例外，见下文「不适用清单」。

> 🧪 **现场验证**：示例中心 → 「分布与对齐简写」卡片（或品牌栏「分布与对齐 →」按钮）对应
> `huiyu-gui-example/assets/ui/ac/layout_justify.ui`。上半区把 `justify-content` 六档排在**同一把尺子**上
> （每行容器 400px + 三枚 100px 子件、无 `space` ⇒ 余量恒 100px，与 `locate.rs` 的无头金标同一道算题），
> 实机相邻间距读数 `100 / 100 / 100 / 150 / 133.333 / 125`、前置余量 `0 / 100 / 50 / 0 / 16.667 / 25`；
> 下半区六个 200×40 的 `BoxLayout` 宿主逐个演示简写取值形态与逐轴回落链。读数脚本
> `scripts/m29_g1c_log.ps1`（取 `Label::render` 的布局盒，小数精确）与 `scripts/m29_g1c_census.ps1`
> （像素普查，负责日志里根本没有的宿主绝对框）。


### BoxLayout（堆叠布局）

`BoxLayout` 是**叠放**容器，不是线性流式布局：所有非浮层子件占据同一块可用区域，各自按 `h-align` / `v-align` 定位（容器级值作为默认，子件自身声明可覆盖；也可用 `gravity` 一行合写两轴），按 `.ui` 声明顺序绘制，**后声明者覆盖在上层**。它**不消费** `space` / `weight` / `justify-content`，也不按行/列推进。

```qml
BoxLayout {
    width: match_parent
    height: 200px
    h-align: center          # 容器级默认；子件可各自覆盖
    v-align: center

    Image { src: "assets/image/b.png" width: 120px height: 90px }
    Label { text: "居中叠放" font-size: 16px }   # 绘制在 Image 之上
}
```

### FrameLayout（叠放，等价 BoxLayout）

`FrameLayout` 与 `BoxLayout` 同义（源码中直接委托 box 布局）：子件全部叠放在容器内，按 `h-align` / `v-align` 对齐（默认左上角），后声明者在上层。保留该标签只为兼容旧 `.ui`，新页面建议直接用 `BoxLayout`。

### GridLayout（网格布局）

按**行优先**把非浮层子件填进等宽等高单元格；单元格尺寸缺省时由容器尺寸等分：

```qml
GridLayout {
    width: match_parent
    height: 240px
    columns: 3          # 别名 cols；不写且未给 rows 时 = 子件数（即单行）
    space: 8px          # 别名 gap / spacing
    # column-width / col-width、row-height 可固定单元格尺寸（缺省按容器等分）

    Button { text: "1" }
    Button { text: "2" }
    Button { text: "3" }
    Button { text: "4" }
}
```

- 单元格宽 = `(可用宽 - space×(列数-1)) / 列数`，高同理；`column-width` / `row-height` > 0 时改用固定值。
- 只给 `rows` 时列数 = `ceil(子件数 / rows)`；两属性同给时 `columns` 决定列数、`rows` 直接生效（超出 `rows` 的子件继续往下排）。
- 浮层子件（`Popup` / `Dialog` 等）**不参与网格**，走自身 `x` / `y` 定位。

#### 跨格 / 流向 / 响应式列数 / 单元格内对齐（M29·G3）

四项能力都只在 `GridLayout` 上生效，写在别的容器上按「不识别即不生效」处理（不报错）。

```qml
GridLayout {
    width: 320px
    height: 220px
    columns: 3          # 单元格 100 × 66.67（space 10 计入）
    space: 10px
    # flow: column      # 列优先：一列自上而下装满才进下一列
    # auto-fit: true    # 列数改由宽度反推，优先级高于 columns
    # min-cell-width: 100px

    Label { text: "横幅" col-span: 2 }        # 宽 = 2×100 + 1×10 = 210
    Label { text: "常规" }
    Label { text: "竖块" row-span: 2 }        # 高 = 2×66.67 + 1×10 = 143.33
    Label { text: "格内居中" h-align: center v-align: center }
}
```

| 写法 | 位置 | 语义 |
|------|------|------|
| `col-span` / `row-span` | 子件 | 横向 / 纵向合并的格数，跨距含其间的 `space`；取值夹在 `[1, 轨道数]`，`col-span: 99` 在三列网格上就是「占满整行」 |
| `flow` | 容器 | `row`（缺省）/ `column`。`column` 只改**填充方向**（先纵向装满一列），不改行列推导；无跨格件时两种方向占用的格子集合相同，写了 `col-span` / `row-span` 后落位会随方向改变 |
| `auto-fit` + `min-cell-width` | 容器 | 列数 = `floor((可用宽 + space) / (min-cell-width + space))`，**优先级高于 `columns`**；空轨道塌缩到子件数，格宽随之变宽 |
| `h-align` / `v-align` / `gravity` | 子件 + 容器 | 单元格**内**对齐。容器声明作整格缺省、子件覆盖，未声明即左上角；与 `BoxLayout` 用同一套回落链和同一个对齐词表 |

排布是**密集 first-fit**（与 CSS Grid 的 `dense` 同口径）：跨格件放不下时顺延到下一个能容纳的位置，它空出来的洞会被后续件回填。

`auto-fit` 的三条退化都必须留意（都是实测行为，不是理论）：`min-cell-width` 未写或为 0 ⇒ 整个 `auto-fit` 视同未声明（退回 `columns`）；容器宽未定（`wrap_content` 或未写）⇒ 单列；`auto-fit: false` ⇒ 只看 `min-cell-width` 不参与反推。三种情形都不会出现除零。

> 🧪 以上数字由 `locate.rs` 的五条常驻金标钉住：`grid_equal_cell_placement_is_pinned_as_g3_baseline`（未启用新属性时的旧行为逐位不变）、`grid_col_span_merges_cells_by_two_tracks_plus_one_space`、`grid_flow_column_fills_one_lane_before_the_next`、`grid_auto_fit_derives_column_count_without_zero_division`、`grid_cell_alignment_shares_the_box_fallback_and_defaults_to_top_left`。

### 尺寸与单位

| 写法 | 含义 |
|------|------|
| `100px` / `100` | 固定像素（单位 `px` 可省略） |
| `match_parent` | 填满父容器（横向或纵向） |
| `wrap_content` | 按内容自适应（布局容器常用） |
| `0` + `weight` | 配合 `weight` 按比例分配剩余空间 |

## Container Attributes（通用）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| width / height | 尺寸 | — | px / match_parent / wrap_content | — |
| space | 子组件间距（`HLayout` / `VLayout` / `GridLayout`；`BoxLayout` 不消费；模板容器同样消费，见下节「统一布局口径」） | number (px) | — | 0 |
| columns / cols | `GridLayout` 列数 | number | — | 0（= 子件数，单行） |
| rows | `GridLayout` 行数 | number | — | 0（按列数反推） |
| column-width / col-width | `GridLayout` 固定列宽 | number (px) | — | 0（等分容器宽） |
| row-height | `GridLayout` 固定行高 | number (px) | — | 0（等分容器高） |
| flow | `GridLayout` 填充方向（M29·G3，详见上文「跨格 / 流向 / 响应式列数」） | string | row / column | row |
| auto-fit | `GridLayout` 列数由宽度反推，**优先级高于 `columns`**（M29·G3）；须与 `min-cell-width` 同写，否则视同未声明 | bool | true / false | false |
| min-cell-width | 配合 `auto-fit` 的每格最小宽度（参与列数公式的分母） | number (px) | — | 0 |
| col-span / row-span | **子件**在 `GridLayout` 中横向 / 纵向合并的格数，跨距含其间的 `space`（M29·G3） | number | ≥ 1 | 1 |
| margin | 外边距 | number (px) | — | 0 |
| padding | 内边距（1~4 值简写；写了任一边 `padding-*` 则整体不生效） | number (px) | 1 / 2 / 3 / 4 个值 | 0 |
| padding-left / padding-top / padding-right / padding-bottom | 单边内边距（优先于 `padding` 简写） | number (px) | — | 0 |
| hidden | 通用显隐位：不渲染、不占布局空间、不建控件、不参与交互，**级联**整棵子树 | bool | true / false | false |
| background / background-color | 背景色 | string | 颜色值 | — |
| border | 边框 | string | `"1px solid #888888"` | — |
| border-radius | 圆角半径 | number (px) | — | — |
| box-shadow | 阴影（多层圆角矩形叠加的软阴影，绘于背景之下，只余外偏移/模糊晕环可见） | string | `"偏移X 偏移Y [模糊] [扩散] [颜色]"`，数值可省 `px` 后缀，颜色支持 `#rrggbb` / `rgba(...)` 等；缺省半透黑 | —（无阴影） |
| h-align / v-align | 子组件对齐：`BoxLayout` / `FrameLayout` 为叠放定位，`HLayout` / `VLayout` 为交叉轴对齐，`GridLayout` 为**单元格内**对齐（容器声明作整格缺省、子件覆盖）；9 类自绘容器的模板与内容区同样按交叉轴消费（M29·G1b，不适用面见下文清单） | string | h：left / center / right；v：top / center / bottom | h: left，v: top |
| gravity / align | `h-align` + `v-align` 的双轴复合简写（二者同义），逐轴独立回落，详见上文「gravity / align」 | string | left / right / top / bottom / center / center_horizontal / center_vertical，组合值用 `"a\|b"` | 不声明（等价于逐轴回落） |
| justify-content | **主轴**剩余空间分配，`HLayout` / `VLayout` 与自绘容器的流式内容都消费（M29·G1b）；与 `weight` 互斥，容器 `wrap_content` 或存在 `match_parent` 子件时自动退化 | string | start / end / center / space-between / space-around / space-evenly | start |

## 自绘容器的统一布局口径

`Table` / `ScrollView` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `FloatLayout` / `Splitter` 这 9 个容器的子件由**容器自己**建件与落位（不经过主布局引擎），但它们读的是同一份 `.ui` 声明，必须与顶层容器给出同样的几何。为此它们共用一套实现（`huiyu-gui-core/src/component/widget/layout_util.rs`），六条规则与主布局引擎（`huiyu-gui-ui/src/tree/locate.rs`）同源；后两条（对齐、分布）由 M29·G1b 接入。

### 六条规则

| 规则 | 说明 |
|------|------|
| 内边距 | `padding-left/top/right/bottom` 优先；**四边都为 0 时**才回落 `padding` 简写（1~4 值，如 `padding: 10px 20px`）。只要写了任一边，简写整体不再参与 |
| 间距 | `space` 只插在**相邻可见**子件之间：gap 总数 = `space × (可见子件数 − 1)`，首个之前、末个之后都不留 |
| 隐藏 | `hidden: true` 的子件**不建件、不占位、不占 gap**，且级联——隐藏一个容器即整棵子树跳过 |
| 权重 | `weight: N` 吃「可用尺寸 − 固定尺寸合计 − gap 总数」后的余量，按 `N / ΣN` 分配 |
| 对齐 | **交叉轴**按五级回落摆子件：子件显式 `h-align`/`v-align` > 子件 `gravity` > 容器显式 > 容器 `gravity` > 贴左/贴顶。竖排流管水平落点、横排流管垂直落点；子件不比可用尺寸窄（高）时恒不移 |
| 分布 | **主轴**消费 `justify-content` 六档，与 `weight` 互斥；容器侧有 `match_parent` 子件时余量已被它吃掉，同样不再二次分布。未声明 / `start` ⇒ `(0, 0)`，落位逐位不变 |

两条分配公式（竖向 / 横向同构）：

```text
内容框宽 = 容器宽 − padding-left − padding-right
内容框高 = 容器高 − padding-top  − padding-bottom
可分配   = 内容框(宽|高) − Σ固定(宽|高) − gap 总数
weight 子件 = 可分配 × weight / Σweight
match_parent 子件（横向）= 可分配 / match_parent 子件数
```

- 固定尺寸只算**显式声明**的 `width` / `height`；`weight` 子件、`match_parent` 子件都不计入固定合计。
- `weight` 只认 `weight:` 键，与 `width` / `height` 的取值无关；`width: 0 weight: 1`（横）/ `height: 0 weight: 1`（竖）都是「把尺寸让给权重」的惯用写法。

### 示例：同一份声明在各容器内几何一致

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 12px
    padding-left: 16px
    padding-top: 12px
    padding-right: 4px
    padding-bottom: 8px

    Label { text: "标题" width: match_parent height: 24px }        # y = 12
    Label { text: "第二行" width: match_parent height: 20px }      # y = 12 + 24 + 12 = 48
    BoxLayout { width: match_parent weight: 1 }                    # 吃剩余高
    Label { text: "备用行" width: match_parent height: 20px hidden: true }   # 不建件、不占位、不占 gap
}
```

这段放进 `Tab` 的页面模板、`Dialog` / `Drawer` / `FloatLayout` 的内容区、`Splitter` 的面板，或 `ScrollView` 的内容模板，子件的 x / y / 宽高结果一致（`ScrollView` 的内容宽另扣滚动条，见下表）。

> 🧪 **现场验证**：示例中心 → 「布局口径对比 →」（`huiyu-gui-example/assets/ui/ac/layout_parity.ui`）把同一份 `ParityPane` 声明实例化到 Tab 页模板、Dialog 内容区、Drawer 内容区、Splitter 面板四处；`scripts/verify_layout_parity.ps1` 会自动构建、进入该页并截三张图（Tab+Splitter / Drawer / Dialog）到 `target/layout-parity-shots/`，逐张核对 A/B 行间距 12px、左右留白 16 / 4、绿色 `weight` 行贴到 8px 下边距。

### 各容器的落点

| 容器 | 属性读在哪一层 | 生效的属性 | 说明 |
|------|----------------|-----------|------|
| `Table` | 行模板 `HLayout` | `space`、`padding-left/right`、`weight`、`hidden`、`justify-content`、`gravity` / `v-align` | 行内只做**水平**排布，`padding-top/bottom` 不参与（行高由 `row-height` 决定，行模板声明 `height` 时以模板为准）；比行高矮的单元格按交叉轴回落摆位，**绘制与命中同口径** |
| `Table`（列模板） | 单元格内 | `hidden`、子件 `width` / `weight` | 单元格左右内边距固定 8px；子件间距取**首个可见子件**的 `space`（缺省 6px），列模板本身没有容器节点可读 `space` ⇒ 交叉轴/主轴都**不适用**（见下清单） |
| `ScrollView` | 内容模板的 `VLayout` / `Form` | `space`、`padding-*`（四边）、`weight`、`hidden`；`VLayout` 档另加 `justify-content`、`gravity` / `h-align` | 内容宽 = 容器宽 − 10px 滚动条独占列；未声明高的子件按内容自然高度落位。`Form` 只有垂直流、字段横向位置由 `label-width` 定，无交叉轴语义 |
| `ScrollView` | 内容模板的 `HLayout` / `BoxLayout` | `space`、`padding-left/right`、`weight`、`hidden`；`HLayout` 档另加 `justify-content`、`gravity` / `v-align` | 同上，高度方向由子件自身或自然高度决定；`BoxLayout` 是叠放容器、无主轴，不消费 `space` / `justify-content` |
| `List` | 行模板 `HLayout`（可嵌套 `HLayout` / `VLayout` / `BoxLayout`） | `space`、`padding-left/right`、`weight`、`hidden`、`justify-content`、`gravity` / `v-align` | 未声明宽的子件按文本/子件估算；行内交叉轴对齐五级回落，简写 `gravity` 与逐轴 `v-align` 等价 |
| `Tree` | 行模板 `HLayout` | `space`、`padding-left/right`、`weight`、`hidden`、`justify-content`、`gravity` / `v-align` | 缩进列按 `indent-width × depth` 另计，其余同 `List` |
| `Tab` | 页模板 `VLayout` | `space`、`padding-*`（四边）、`weight`、`hidden`、`justify-content`、`gravity` / `h-align` | 未声明高的子件**填满**页内容区（此时交叉轴无余量可移，写 `gravity` 也不动） |
| `Tab` | 页模板 `HLayout` | `space`、`padding-left/right`、`weight`、`hidden`、`justify-content`、`gravity` / `v-align` | 未声明高的子件填满页内容区 |
| `Dialog` / `Drawer` / `FloatLayout` | 内容区 | 单子容器 → 容器自身 `space` / `padding-*` / 两轴对齐分布；多子 → 隐式竖排，容器级声明取**宿主节点** | 内容区本身**不带**内边距；隐式竖排 `space` 固定 8px，未声明高按 32px 兜底 |
| `Splitter` | 面板内容 | 单子容器 → 容器自身 `space` / `padding-*` / 两轴对齐分布；多子 → 隐式竖排，容器级声明取 `SplitterPanel`（隐式面板取该子件自身） | 隐式竖排 `space` 固定 0；`hidden` 的容器/子件不建件。**面板自身**尺寸由分隔条比例与 `min-width` / `min-height` 决定，那一段**不适用**对齐/分布 |

> 💡 判断「该写在哪」的口诀：属性写在**容器节点**上才生效。`padding-*` / `space` 写在 `VLayout`、`HLayout`、`BoxLayout`、`Form` 这类节点上，不是写在 `Dialog` / `Splitter` / `Tab` 自身。
> 例外是 `Dialog` / `Drawer` / `FloatLayout` / `Splitter` 的**多子隐式竖排**：那条流本身就是个容器，`gravity` / `justify-content`
> 写在宿主节点（`Dialog { … }` / `SplitterPanel { … }`）上即生效，`padding-*` / `space` 仍请外包一层 `VLayout`。

### 不适用清单（M29·G1b）

以下三处**没有**交叉轴余量或主轴可分布，写 `gravity` / `h-align` / `v-align` / `justify-content` 不生效。
这是刻意登记的**不适用**，不是待修缺陷——列在这里而不是让它静默躺着。

| 位置 | 为什么不适用 | 想要同样效果请这么写 |
|------|--------------|----------------------|
| `Table` 的**列单元格模板**（给某列配的自定义模板） | 该路径按列宽逐格横向排布，宿主只交出子件切片、没有承载容器级声明的节点；垂直方向恒居中（`cy = y + (行高 − 子件高)/2`），水平方向排完即满、无余量可分布 | 要整行对齐请改走行模板 `TableRowLayout`（那条流有交叉轴语义）；列单元格模板只渲染 `Label` / `Text` / `Button` / `Image` 四类直接子件，套 `HLayout` 不会生效 |
| `Splitter` 的**面板自身**分配（`panel_rect`） | 主轴按 `ratio` 与 `min-width`/`min-height` 下限切分、切完即满，交叉轴恒为满幅——两处都没有余量可分布 | 面板比例走分隔条与 `ratio`；要对齐请放到面板**内容**上 |
| `ScrollView` 内容模板里的 `GridLayout` / `PathLayout` 档 | `GridLayout` 把子件拉伸铺满单元格（等分结果无余量），与主引擎 `GridLayout` 的**单元格内**对齐（M29·G3）本就不是同一档能力；`PathLayout` 的子件沿路径绝对落位，没有交叉轴概念 | 网格内对齐目前只在顶层 `GridLayout` 生效；需要自由摆位用 `x` / `y` 或 `BoxLayout` |

### 常见问题

- **内容区没有留白**：`Dialog` / `Drawer` / `FloatLayout` 多子、`Splitter` 多子时走的是隐式竖排，没有容器节点承载 `padding`。要留白请外包一层 `VLayout` 并声明 `padding-*`：
  ```qml
  Dialog {
      VLayout { width: match_parent height: match_parent padding: 16px space: 8px
          Label { text: "内容" }
      }
  }
  ```
- **子件在对话框/面板里挤成 32px**：隐式竖排里未声明 `height` 的子件按 32px 兜底（只有单个子件时铺满）。显式写 `height` 或用 `weight: 1`。
- **`padding` 与 `padding-left` 混用不叠加**：只要写了任一边 `padding-*`，`padding` 简写整体被忽略（不是逐边合并）。需要四边同值时只写 `padding`，需要单边差异时四个边都写全。
- **行模板里的 `padding-top/bottom` 不生效**：`Table` / `List` / `Tree` 的行内只做水平流，垂直方向靠行高与子件自身的 `height` / `v-align`。
- **`hidden` 之后仍能按 id 命中**：不会。隐藏子树不建件，`find_widget_by_id` / DSL `id:` 命中都拿不到它；需要「保留实例只改可见性」请用 `visible` 绑定，`hidden` 面向的是「这一块这次不要」。
- **想按条件让一组兄弟互斥显示**：不用逐个手写 `hidden: {{...}}`——给连续兄弟标注 `if` / `else-if` / `else`，框架建窗时把它折叠成各分支的 `hidden` 表达式、复用上面这条隐藏子树口径（级联整棵子树不建件、不占位）。详见 [条件分支指令 conditionalBranch](conditional_branch.md)。注意 `Badge` 根上的 v-if 不生效（`hidden` 对 Badge 有自有语义）。
- **`ScrollView` 内容宽度比容器窄**：内容宽 = 容器宽 − 10px 滚动条独占列，`width: match_parent` 的子件贴到的是内容区右缘而非滚动条上。
- **`weight` 在滚动容器里的余量从哪来**：`ScrollView` 内容的**根容器**按视口高度参与分配，根上的 `weight` 子件能撑满可视区；再往里的嵌套容器拿到的是按内容算出的自然高度，其 `weight` 只能在自然高度内分余量（结果通常接近不生效）。想做「页脚贴底」这类布局，把 `weight` 写在根容器层。
- **`justify-content` 写了没反应**：按顺序排查四种情形 —— ① 写在了「不适用清单」那三处（`Table` 列单元格模板、`Splitter` 面板自身分配、`ScrollView` 内的 `GridLayout` / `PathLayout`）；② 写在了 `BoxLayout` / `GridLayout` 上（无主轴）；③ 容器是 `wrap_content`（余量本就是 0）；④ 主轴方向还有 `weight` 子件、或有 `match_parent` 子件（两者都算「余量已有人分」，互斥）。自绘容器的模板与内容区自 M29·G1b 起**已消费**该属性，不再属于排查项。
- **`gravity` 写在自绘容器上仍不动**：先确认交叉轴**真有余量**。`Tab` 页模板 `VLayout`、`Dialog` / `Splitter` 隐式竖排里**未写 `width`** 的子件默认铺满内容框，`(可用宽 − 子件宽) = 0` ⇒ 任何取值都恒返位移 0。想要摆位就给子件写上一个比内容框窄的 `width`。
- **`gravity: left|bottom` 写了不响**：`|` 不在词法器的标识符字符集内，裸写组合值走的是「未识别字符」分支。该分支自 M25·A5 起**不再 panic**（旧行为会在 GUI 里打死 UI 线程），改为跳过该片段 + 去重告警 ⇒ `left` 与 `bottom` 退化成多值，落到 `gravity` 的取值口即「该轴未声明」逐级回落 —— **静默失效，比报错更难查**。组合值必须整体加引号 —— `gravity: "left|bottom"`。单个方位词、以及 `center_horizontal` 这类连字符写法都可裸写。放开裸写是 M29·G7，未放开前此约束由常驻测试 `composite_gravity_value_requires_quotes` 钉住。演示页 `huiyu-gui-example/assets/ui/ac/layout_justify.ui` 刻意**不写**裸版本（那会是个误导示范）。
- **`col-span` / `auto-fit` / `flow` 写了没反应**：这三组（M29·G3）只由 `GridLayout` 的布局分支消费，按顺序排查 —— ① 父容器不是 `GridLayout`（写在 `HLayout` / `VLayout` / `BoxLayout` 上完全不识别，不报错）；② `auto-fit: true` 但没写 `min-cell-width`（或写成 `0px`）⇒ 整个 `auto-fit` 视同未声明，列数仍取 `columns`；③ 容器宽未定（`wrap_content` 或未写）⇒ 反推退化成单列，看起来像「`auto-fit` 没生效」；④ 显式写了 `rows` ⇒ 它仍是硬规定，`col-span` 装不下时照旧往下溢出（与旧行为一致，不是缺陷）。另：跨格件的尺寸是「格数 × 单元格 + (格数−1) × `space`」，若 `column-width` / `row-height` 给了固定值，跨距按固定值累加而非等分结果。

### 实现位置

- 公共口径：`huiyu-gui-core/src/component/widget/layout_util.rs`（`attr_px` / `attr_weight` / `is_match_parent` / `is_hidden` / `padding` / `visible_children` / `visible_slice` / `gap_total` / `size_or`）
- 主引擎同源：`huiyu-gui-ui/src/tree/locate.rs`（`get_padding` / `is_hidden_component`）
- 对齐与分布的**唯一出口**：`huiyu-gui-ui/src/tree/locate.rs`（`gravity_pair` / `effective_h_align` / `effective_v_align` / `child_h_align` / `child_v_align` / `h_align_shift` / `v_align_shift` / `justify_mode` / `justify_lead_gap` / `translate_result`），词汇表源为 `huiyu-gui-ui/src/style/gravity.rs` 的 `Gravity` 枚举
- 自绘容器侧的调用面：`layout_util.rs` 的 `h_shift` / `v_shift` / `self_h_align` / `justify` —— 四者只是**参数形态适配的薄转发**，不解析属性值。新增容器要对齐或分布请调这里，**不要**再写一份 `attributes.get("h-align")`
- 已接入（M29·G1b）：`List` / `Tree` / `Table` 行模板、`Tab` 页模板、`ScrollView` 的 `HLayout` / `VLayout` 内容模板、`Dialog` / `Drawer` / `FloatLayout` 内容区（含隐式竖排的宿主节点）、`Splitter` 面板内容流。每类各有一条「容器 `gravity` 生效」金标钉住（`row_gravity_shorthand_shifts_child_cross_axis`、`page_template_gravity_shifts_child_cross_axis`、`host_gravity_shifts_implicit_flow_children`、`host_and_container_gravity_shift_content_children`、`content_template_gravity_shifts_child_cross_axis` 等）；主轴分布另以两条金标钉住「与主引擎同一道算题」与「与 `weight` 互斥」两条边界（`List` 行模板 `row_justify_content_distributes_main_axis_slack`、`Drawer` 隐式竖排 `host_justify_content_distributes_implicit_flow_slack`）。不适用清单的覆盖面由 `catalog.rs` 的门禁⑭ `every_universal_attr_has_a_consumption_point` 反向追踪

## 相关组件

- [ScrollView 滚动容器](scrollview.md)
- [Table 表格](table.md)
- [List 列表](list.md)
- [Tree 树形](tree.md)
- [Tab 标签页](tab.md)
- [Dialog 对话框](dialog.md)
- [Drawer 抽屉](drawer.md)
- [FloatLayout 悬浮窗](float_layout.md)
- [Splitter 分隔器](splitter.md)
- [PathLayout 路径布局](path_layout.md)
- [Divider 分割线](divider.md)
- [条件分支指令 conditionalBranch](conditional_branch.md)（`if` / `else-if` / `else` 折叠到 `hidden` 的兄弟互斥显隐）
