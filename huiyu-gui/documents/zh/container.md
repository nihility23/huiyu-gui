# Container 布局容器

## 概述

布局容器用于组织页面上组件的排列方式。Huiyu GUI 提供 `Window`（根容器）、`Layout` / `HLayout` / `VLayout`（线性流式，`Layout` 方向可切换）、`BoxLayout` / `FrameLayout`（叠放）、`StackLayout`（叠放、仅渲染当前页）、`GridLayout`（网格）七类容器，配合 [ScrollView 滚动容器](scrollview.md) 构建完整页面。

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
| | `centered` | 把窗口**居中**摆放于**工作区**（已扣任务栏，非整屏）。建窗后读**外框**尺寸（`outer_size()`）+ 光标所在显示器的工作区，用 `set_outer_position` 校正一次（仍 `with_visible(false)` 时施加 ⇒ 无落位闪烁）；非 Windows / 取不到工作区则回落该显示器整屏矩形近似（不扣任务栏）。与 `x`/`y` 同时声明时 **`centered` 优先**（建窗前的显式坐标被建窗后的校正覆盖）。 |
| | `maximized` | 建窗即最大化（等价旧布尔 `maximized: true`）。 |
| | `fullscreen` | 建窗即全屏（等价旧布尔 `fullscreen: true`，走 Borderless 独占显示模式）。 |
| | `minimized` | 建窗后立即最小化（可见后再补一次 `set_minimized`）。 |

> 零回归：两属性均为**新增**，缺省 `normal` 时不改变既有行为。旧的独立布尔 `always-on-top` / `maximized` / `fullscreen` 仍照常生效——`window-level: normal` 时层级由 `always-on-top` 布尔兜底，`display-mode: normal` 时 `maximized`/`fullscreen` 走布尔 OR，两者不冲突。
>
> 平台边界：`window-level` / `display-mode` 依赖 winit 的多窗口与层级能力。**桌面 / iOS** 完整支持；**Android** 为单窗口 Activity，`window-level` 与 `centered`/`minimized` 无系统语义、静默降级（`fullscreen` 仍可映射全屏 Activity）；**Web** 由浏览器控制窗口，全部为 no-op（不报错）。当前 winit 0.30.13 的 `WindowLevel` 仅 `AlwaysOnBottom / Normal / AlwaysOnTop` 三档，**无 `floating` 及自定义数值档**，写 `floating` 等未支持值会告警回退 `normal`。

#### 铺屏底色（`background-color`）

`Window` 的 `background-color` 决定**渲染器铺底色**（clear color），即「本帧没有被任何组件背景盖住的像素」填什么颜色：根容器 `match_parent` 但未画底的透明 padding 环、`wrap_content` 根未铺满窗口的剩余区、最大化/拖拽 resize 动画期新暴露的条带，都归它管。

```qml
Window {
    title: "登录"
    width: 400px
    height: 300px
    background-color: #1e5eb8     # 裸写或加引号均可；3 位缩写由词法展开（#1e5 → #11ee55）
}
```

取值口径（与全仓唯一的色值实现 `ui::builder::parse_color` 一致）：

| 写法 | 结果 |
|------|------|
| `#rrggbb` / `#rrggbbaa` | 按该色铺底 |
| 内置英文色名（`red` / `blue` / `gray` / `transparent` …，大小写不敏感） | 按该色铺底 |
| **未写** | 回落当前主题的 `background_color`（旧行为，逐位不变） |
| 写错、或给了 `rgb(...)` / `linear-gradient(...)` | 去重 `warn` 一条 + 回落主题底色 |

> ⚠ 三条边界，别按 CSS 直觉猜：
> - **clear color 只能是纯色**：渐变在组件底色里可用，在这里不可 —— 铺底是一次数值填充，没有着色器路径。
>   写了渐变不会崩，但会被告警并回落主题色（同一句只刷一条，与图片路径告警同口径）。
> - **写在最外层容器上仍然优先**：本属性只是「没被盖住时的底」，若铺满整窗（`match_parent`）的最外层
>   `BoxLayout` / `VLayout` 自己声明了 `background-color`，屏幕上看到的是容器色而不是这里。
>   即既有事实「整幅底色也可以画在最外层容器上」继续成立，本属性只是补上「不铺满时不再露黑」的另一半。
> - **alpha 只对 `transparent: true` 的窗有意义**：非透明窗由 OS 按不透明合成，`#1e5eb800` 与 `#1e5eb8` 视觉上等价。

> 生命周期：这条属性在**建窗装配期**解析一次（`WindowAttr::from_window_config`），运行期每帧只做一次数值分支，
> 不重复解析字符串。因此它和 `borderless` / `window-level` 一样属「建窗期生效」—— `navigate_to_view_in_place`
> 复用旧窗换内容 ⇒ 底色不变；要换底色须以 `Window` 根视图另开新窗。
> 与之相对，**没写**这条属性的窗口每次全量绘制都重取主题色，运行时切主题（light/dark/rose）照旧跟随；
> 写了的窗口不跟随主题 —— 这正是「钉死整幅底色（登录页 / 引导页 / 全屏大图）」的本意。

> 🧪 常驻门禁：`window::window::tests` 的 `dsl_window_background_color_reaches_clear_color`（两种引号形态 +
> 下划线别名都流到 clear color）、`absent_background_color_keeps_theme_fallback`（未声明不得凭空产生底色）、
> `clear_color_parsing_edges`（空串 / 色名 / 8 位十六进制 / 渐变 / 非法值，并校验告警去重集合只登记非法值）。

#### 常驻层开关（`persistent-layer`）

常驻导航层（Rail）一旦登记，**默认叠加面是「所有窗口 × 所有界面」**：本 `.ui` 只要作为内容界面装载，
就会凭空长出那条顶栏、内容沿停靠轴整体内缩一个条带高度。对话框类页面不想要它，过去只能往应用侧的
进程级黑名单逐字列名（漏一个名字没有任何告警）——本属性把这句话交回**页面自己说**。

```qml
Window {
    title: "新建心电记录"
    persistent-layer: none      # 本页作为内容界面时不叠任何常驻层（对话框窗不再长出顶栏）
    width: 520px
    height: 400px
}
```

| 取值 | 含义 |
|------|------|
| `none`（同义：`off` / `false`） | 本界面**不叠**常驻层，内容按整窗定位、铺满、不让位 |
| `all`（同义：`on` / `true`） | 本界面**强制叠加**，压过应用侧名单里对它的排除 |
| `auto` / `default` / **未写** | 未声明 ⇒ 完全走运行期门控，行为与改造前逐位一致（零回归口径） |
| `dialog: true` | `persistent-layer: none` 的**别名**；只表达「不叠常驻层」，**不**改系统边框 / 置底 / 模态行为（要窗级模态请写 `modal: true`，见下节） |

优先级四层短路（由 `ui::persistent_layer::is_retained_for` 按序判定，前一层命中即返回； 起为四层）：

1. **运行期按页显隐**（`global_api::set_persistent_visible(window, view_id, visible).await`，
   以及下一节的 DSL 绑定 `rail-visible`）——唯一「即时见效」的一层，压过下面三层；
2. **窗口级**（运行期按 window_id 显式登记，`set_persistent_retained_for_window` 等）——最具体，压过下面两层；
3. **界面级 DSL 声明**（本节，`persistent-layer`）——压过进程级名单，是有意的：「本页面不要顶栏」是页面的自述，
   比应用侧逐字维护一份黑名单更具体；
4. **进程级名单**（`retain_persistent_on` / `exclude_persistent_on`，默认「全部叠加」）。

> ⚠ 三条边界：
> - **只在「本 `.ui` 作为内容界面」时参与判定**。写在 rail 自己的 `.ui`（如 `assets/ui/rail.ui`）里不会让
>   rail 消失——那条 `.ui` 是常驻层本体，门控查的是内容界面的名字。
> - **同一 `.ui` 多个 `Window` 根**时取**最后一条显式声明**；没写开关的根不会抹掉已写的声明。整份内容里一条
>   显式声明都没有 ⇒ 摘除旧条目，于是「删掉 `persistent-layer` 那一行 + 热重载」能回到默认回落链。
> - **声明随解析回报，不是随建窗回报**：登记点在 `ui::parse_cache::parse_layout_cached`（解析与缓存命中两条分支
>   都回报），故四端零平台改动、`navigate_to_view` 每次新建的对话框窗自动生效；代价是键是内容 `.ui` 名，
>   而不是 window_id（口径对照见
>   [Application · 2.2 页面自述常驻层开关](application.md)）。

> 业务侧迁移：`.ui` 里写了本行后，应用装配期的 `exclude_persistent_on(&["ui/apply_case", …])` 名单项即可删除
> （名单仍在，只是不再是唯一出口）。名单本身仍是**进程级、按 `.ui` 名逐字匹配**（不带 `.ui` 后缀），
> 多一个少一个都不报错。

> 🧪 常驻门禁：`huiyu-gui-ui` 的 `tree::locate::tests::window_config_parses_persistent_layer_switch`
> （三态 + 别名 + 非法值回落 + 不扰动其它窗口属性）；`huiyu-gui-core` 的
> `ui::persistent_layer::tests::dsl_persistent_layer_switch_beats_process_list`
> （DSL 压过进程级白/黑名单、窗口级仍压过 DSL、删掉那一行即摘除、缓存命中分支同样回报、空界面名不入库）。

#### 常驻层显隐绑定（`rail-visible`）

上一节那个开关是**静态**的：一次声明、建窗期定死。可「有没有数据才显示那条导航 / 表格有行才让出顶栏」
这类判据只在**运行期**才知道——过去只能在回调里手写
[`set_persistent_visible`](application.md)，每个页面各写一遍取反逻辑，
且判据散落在 Rust 侧。本属性把同一个显隐口交给 `.ui` 用**绑定**表达，值来自模型：

```qml
Window {
    title: "心电列表"
    width: 1280
    height: 800
    rail-visible: {{table_items}}        # 有行才叠常驻层（行 Vec 按「行数有无」取）
    # 等价写法：rail-visible: {{table_items > 0}}
    # 也可以绑一个标量字段：rail-visible: {{has_data}}
}
```

| 属性名 | 类型 | 说明 |
|--------|------|------|
| `rail-visible` | **绑定** | 只接受 `{{表达式}}` / 反引号模板；写布尔字面量或双引号串 ⇒ 去重 `warn` 后按**未声明**处理 |
| `rail_visible` / `persistent-layer-visible` / `persistent_layer_visible` | 同上 | 三个别名，与框架既有的「连字符/下划线双写」口径一致 |

生效链（**共用同一条落地通路**，不是第五层门控）：

1. 声明随解析回报进 `DSL_RAIL_BINDING`（与 `persistent-layer` 同一次回报、同一批边界）；
2. **每次导航 / resize 的内缩重排**与**每轮回调收尾**各重求值一次；
3. 只有**值翻转**才落成运行期显隐覆盖并走「内缩重排 + 全量重绘」；同值一律幂等返回，不做重复重建；
4. 判定读的是上面四层短路的**第 1 层**（`RUNTIME_VISIBILITY`），因此手动收起与绑定驱动可以并存（最后写者胜）。

真值判据与表达式内 `truth` 同源（布尔原值 ⇒ 数值 `!= 0` ⇒ 文本 `true`/`false` ⇒ 其余非空为真），
其中「可转数 ⇒ 按数值」这一档正是让 `{{rows}}` 在**空表**时判假的依据 —— 少了它，行数 `"0"` 会因
「非空文本为真」而凭空显示一条常驻层。

> ⚠ 四条边界，勿凭手感猜：
> - **`Vec` 字段在这里能用，别处仍不能**。派生宏的 `get_field` 对 `Vec<T>` 恒回 `None`（表达式只产
>   标量文本，见 [绑定表达式 §8](binding_expression.md)）；本属性额外走一条 `View::collection_row_count`
>   旁路（宏生成的 `__hyui_collection_len`）按**行数**取值。**这条旁路目前只服务于常驻层显隐**，
>   `text: {{rows}}` 这类普通属性绑定仍按「`Vec` 不可绑」处理，不要外推。
> - **求值失败 ⇒ 冻结门控**（比绑定重放严一档）：语法错、或引用了既不可读为标量、也不在集合名单里
>   的字段名 ⇒ 保持上一轮显隐态并去重告警，**绝不**按空串把 rail 收掉。字段名写错的代价不该是
>   「界面莫名其妙少了一条导航」。
> - **删掉那一行 + 热重载能交还三层策略**：绑定条目摘除时，该页在各窗的运行期覆盖一并回收
>   （静态声明从不写那张表，不做这步 rail 会永久停在最后一次求出的显隐态）。
> - 只在「本 `.ui` 作为内容界面」时参与判定；同 `.ui` 多个 `Window` 根取**最后一条显式声明**（与开关同口径）。

> 🧪 常驻门禁：`huiyu-gui-ui` 的 `tree::locate::tests::window_config_parses_rail_visible_binding`
> （归一形态 + 别名 + 非法值 + 与开关正交）、`tree::interp::tests::truth_of_text_shares_the_expression_gradation`
> （真值分级）；`huiyu-gui-core` 的 `ui::persistent_layer::tests::rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`
> （回报 / 摘除 / 回收）、`ui::widget_factory::rail_visible_tests`（翻转驱动、两种写法同判、失败冻结、未声明零参与）。

#### 窗级模态（`modal` / `owner`）

`Window` 根现在支持**窗级模态**：本视图被新开成一个顶层窗口时，**发起窗口（父窗）的输入被拦截**
（鼠标 / 键盘 / 滚轮 / IME 全吞，画面照旧渲染、不灰显），直到本窗关闭；其它独立顶层窗不受影响。

```qml
Window {
    title: "新建心电记录"
    width: 520px
    height: 400px
    modal: true                 # 本窗存活期间挡住父窗输入
    # owner: "ui/ecg_list"      # 可选：指名父视图（按 ui_name 反查它当前所在的窗）
    persistent-layer: none      # 弹层窗不叠常驻导航条（与模态正交，两件事各写各的）
}
```

| 属性 | 类型 | 默认 | 说明 |
|------|------|------|------|
| `modal` | boolean | `false` | 只读**根** `Window` 上的声明（嵌套片段里的 `Window` 不算）；写 `modal: "true"` 字符串不生效 |
| `owner` | string | 未写 | 父视图 `ui_name`；未写 / 纯空白 / 反查不到 ⇒ 回落**发起导航那一刻**的活跃窗口（反查不到会告警） |

等价的命令式入口是 `global_api::open_modal_view(ui_name)`（两者共存时 **API 优先**）；子窗用
`global_api::close_modal_view_with_result(value)` 自报结果并关窗，父视图的 `on_modal_result` 收到
`event.text()` = 结果串、`event.item_data` = 子视图 `ui_name`。直接 ✕ 关窗同样回抛（结果串为空）。

> ⚠ **只在真新开窗口时成立**：原地导航（`navigate_to_view_in_place`）、Android 单窗口、Web 新标签页
> 都没有父窗可挡 ⇒ 声明被忽略并按 `ui_name` 去重告警一次。这些场景请用页内
> [`Dialog { modal: true }`](dialog.md)（两者的选型对照见该文档「模态的两个层级」）。
> 拦截在**框架输入链**层面，不做系统级 `EnableWindow` / GTK modal hint，父窗标题栏的系统按钮不受限。
> 完整口径、载荷表与门禁测试名见 [Application §3.1 窗级模态](application.md)。

### Layout / HLayout / VLayout（线性布局）

`Layout` 是可用 `direction` 切换方向的线性容器（`vertical` 缺省等价 `VLayout`，`horizontal` 等价 `HLayout`），
运行期可用 `global_api::set_layout_direction(id, dir)` 或 `direction: {{expr}}` 绑定动态变向；
`HLayout` / `VLayout` 方向固定、零改动。三者共用同一套方向判据与布局规则，详见 [layout.md §0](layout.md#0-layout一个容器两个方向)。

```qml
HLayout {                 # 水平排列；VLayout 为垂直排列；Layout 由 direction 决定
    width: match_parent
    height: wrap_content
    space: 8px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout`：子组件从左到右排列；`VLayout`：从上到下排列。
- `space`：子组件之间的间距（参与布局偏移计算）。
- `weight`：在兄弟组件中按比例分配剩余空间（`N / ΣN`，横竖两轴同口径）。横排的惯用写法是
  `width: 0` + `weight: N`，该组合自 起与纵轴的 `height: 0` + `weight: N` **逐位同式**：
  三栏写 `weight: 25 / 50 / 25` 即领到行宽的 25% / 50% / 25%。改造前横轴算式不乘子件自身的
  `weight`（只除以 `ΣN`），于是同样一份声明每栏只得行宽的 1%，既不等宽也不成比例。
  **未写** `weight` 属性的 `width: 0` 子件照旧走改造前的均分算式（零回归护栏），但那等价于
  「声明了一个 0 宽」，要么补 `weight`、要么给一个真实宽度。
- `justify-content`：**主轴**剩余空间的分配方式（`space` 只管相邻间距，不管两端留白）。取值
  `start` / `end` / `center` / `space-between` / `space-around` / `space-evenly`（缺省 `start`
  = 历史行为）。横向时按左→右、纵向时按上→下平移整棵子树。

```qml
VLayout {
    width: 200px
    height: 400px
    justify-content: "space-between"   # 连字符取值裸写亦可；`|` 组合值（如 gravity）裸写也生效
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
> - **自绘容器同样消费**：`Tab` 页模板、`Dialog` / `Drawer` / `FloatLayout` 内容区、
>   `Splitter` 面板内容、`List` / `Tree` / `Table` 行模板、`ScrollView` 内容模板都已接到
>   `locate.rs` 的同一出口上，算式与顶层容器逐位一致。仍**不消费**的只有三处，全部列在下文
>   「不适用清单」里：`Table` 的列单元格模板、`ScrollView` 内的 `GridLayout` / `PathLayout` 档、
>   `Splitter` **面板自身**的比例分配。

#### 换行 flex-wrap

`HLayout` / `VLayout` 默认**单行**（横向一行、纵向一列），子件排不下也照旧溢出。写 `flex-wrap: true` 后，
主轴放不下的子件**另起一行**（`VLayout` 里视觉上是「另起一列」）。行内相邻两件的缝仍由 `space` 管，
行与行之间的缝由 `line-spacing` 管（未写则回落 `space`/`gap`，两者都没写即 0）。

```qml
HLayout {
    width: 400px
    height: wrap_content     # 交叉轴 wrap_content ⇒ 盒高按行数展开（见下）
    flex-wrap: true
    space: 10px              # 行内两件之间的缝
    # line-spacing: 20px     # 行与行之间的缝；不写即沿用 space
    Label { width: 100px height: 40px }   # 第 1 行 (0,0)
    Label { width: 100px height: 40px }   #       (110,0)
    Label { width: 100px height: 40px }   #       (220,0)
    Label { width: 100px height: 40px }   # 第 2 行 (0,50)
    Label { width: 100px height: 40px }   #       (110,50)
}
```

400 宽放三枚 100 + 两条 10 缝 = 320，第四枚（330+100 > 400）放不下 ⇒ 折行；第二行 y = 行高 40 + 行间 `space` 10 = 50，
容器 `wrap_content` 高 = 40 + 10 + 40 = **90**。这把尺子与 `locate.rs` 的金标
`flex_wrap_rows_line_offsets_and_wrap_content_height_agree` 是**同一道算题**。

- **换行与尺寸估算同源**（本条立项的根因）：`flex-wrap` 一旦生效，摆放循环与 `wrap_content` 尺寸估算
  必须共用同一份分行算式（`flow_wrap_plan`），否则「盒高按 2 行算、内容按 3 行排」—— 盒子矮于内容、
  多出的行溢出压住下一个兄弟件。故容器的**交叉轴** `wrap_content` 尺寸随行数（`VLayout` 随列数）自动展开。
- **`justify-content` 逐行生效**（CSS 语义）：每行用**自己的**余量分布，件序从该行 0 起算，不是整容器统一。
- **单项超宽不拆**：一行只有一件时无论多宽都整件留下（CSS `min-content` 口径），不会被切成碎片。

四条情形下 `flex-wrap` **静默退回单行**（写了不报错、也不换行），必须留意：
1. 没写 `flex-wrap: true`（缺省 ⇒ 与改造前逐位一致）；
2. 占流位的可见子件不足 2 件；
3. 容器**主轴**无界（横排的 `width` / 竖排的 `height` 写成 `wrap_content` 或未写 ⇒ 没有「放不下」的参照系）；
4. 任一子件在任一轴把尺寸交给了 `weight` 或 `match_parent`（v1 不做「每行二次权重池」，整容器判互斥）。

> 换行只由 `HLayout` / `VLayout` 的流式分支消费；写在 `BoxLayout`（叠放无主轴）/ `GridLayout`（等分单元）
> 上不识别、不生效。`flex-wrap` / `line-spacing` 由 `locate.rs` 泛化消费，与 `justify-content` 同批**不进**
> catalog `ATTRS` / `UNIVERSAL_ATTRS`（依 G3 先例：门禁③只扫工厂、门禁⑭白名单不含它也不红）。

> 🧪 数字由 `locate.rs` 的五条常驻金标钉住：`flex_wrap_rows_line_offsets_and_wrap_content_height_agree`
> （行数 + 每行 y + `wrap_content` 高联合断言）、`flex_wrap_degrades_to_single_row_on_every_conflict`
> （四条退化各一档）、`flex_wrap_line_spacing_is_independent_and_justify_is_per_line`（`line-spacing` 独立、
> 逐行分布）、`flex_wrap_in_vlayout_flows_into_columns`（纵向流分列、`wrap_content` 宽随列数展开）、
> `flow_wrap_plan_keeps_oversized_item_on_its_own_line`（超宽件不拆）。

### gravity / align（双轴对齐简写）

`gravity` 与 `align` 同义（推荐 `gravity`），一行同时定 `h-align` + `v-align`，不引入第三套对齐语义。

| 写法 | 等价于 | 说明 |
|------|--------|------|
| `gravity: center` | `h-align: center` + `v-align: center` | 双轴都定 |
| `gravity: bottom` | 仅 `v-align: bottom` | **只定垂直轴**，水平轴继续回落容器默认（不会把另一轴拽回 left） |
| `gravity: center_horizontal` | 仅 `h-align: center` | 连字符写法 `center-horizontal` 同等有效 |
| `gravity: "left\|bottom"` 或裸写 `gravity: left\|bottom` | `h-align: left` + `v-align: bottom` | 已放开裸写：`\|` 组合值**裸写与加引号都生效**（裸写由词法器 `PipeIdent` 整体识别，与引号版同形态）。裸写时 `\|` 两侧**不得留空格**，要带空格请用引号版（见下文「常见问题」） |

回落优先级（逐轴独立判定）：**子件显式 `h-align`/`v-align` > 子件 `gravity` > 容器显式 `h-align`/`v-align` > 容器 `gravity` > `left` / `top`**。
词汇表为 `left` / `right` / `top` / `bottom` / `center` / `center_horizontal` / `center_vertical`，
不可识别的词按「该轴未声明」逐级回落，不猜方位。

同一套回落链与词表对**自绘容器**同样成立：`List` / `Tree` / `Table` 的行模板、`Tab` 页模板、
`Dialog` / `Drawer` / `FloatLayout` 内容区、`Splitter` 面板内容、`ScrollView` 内容模板都调 `locate.rs`
的同一个取值口与算式，容器侧不保留第二份方位词表。只有交叉轴语义本就不存在的三处例外，见下文「不适用清单」。

> 🧪 **现场验证**：示例中心 → 「组件示例库」（全部组件 `ac/all_components`）→「分布与对齐 justify/gravity」分类，对应片段
> `huiyu-gui-example/assets/ui/ac/ac_layout_justify.ui`。上半区把 `justify-content` 六档排在**同一把尺子**上
> （每行容器 400px + 三枚 100px 子件、无 `space` ⇒ 余量恒 100px，与 `locate.rs` 的无头金标同一道算题），
> 实机相邻间距读数 `100 / 100 / 100 / 150 / 133.333 / 125`、前置余量 `0 / 100 / 50 / 0 / 16.667 / 25`；
> 下半区六个 200×40 的 `BoxLayout` 宿主逐个演示简写取值形态与逐轴回落链。读数脚本
> `scripts/m29_g1c_log.ps1`（取 `Label::render` 的布局盒，小数精确）与 `scripts/m29_g1c_census.ps1`
> （像素普查，负责日志里根本没有的宿主绝对框；两脚本均为历史脚本，当前仓未含）。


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

### StackLayout（叠放，仅渲染当前页 · ）

`StackLayout` 与 `BoxLayout` 同为叠放容器（子件共占同一区域、按 `h-align` / `v-align` 落位），但用 `current` 指定**当前页下标**，**只布局并只渲染该页**：非当前页不建控件、不占布局空间、不进渲染（懒渲染）。这正是它与 `BoxLayout`（全部子件都参与布局与绘制）和 `Tab`（自带标签条装饰）的区别——需要「多页叠放、切换只显一页、无标签条、非当前页不耗渲染」时用 `StackLayout`。

```qml
StackLayout {
    width: match_parent
    height: 200px
    current: {{page}}          # 绑定：只显示下标为 page 的那一页
    h-align: center
    v-align: center

    Label { text: "第 0 页" }        # page=0 时唯一可见
    Label { text: "第 1 页" }        # page=1 时唯一可见
    Label { text: "第 2 页" }        # page=2 时唯一可见
}
```

`current` 两档语义：
- **绑定档** `current: {{page}}`（或 `{{...}}` 表达式）：`page` 字段变化时自动只切到目标页，走与 `hidden` / `if` 分支同一反应式通道（构建期把非当前页折叠成 `hidden: {{(page) != 下标}}`）。
- **静态档** `current: 1`（数字字面量，或缺省 = 0）：固定显示该页，非当前页在首次建件时即截断、无绑定开销。

浮层子件（`Popup` / `Dialog` / `Drawer` 等）不受 `current` 约束：它们本就以 overlay 呈现、不占叠放位，始终照常显示。

> ⚠ **切走的页会重建**（与懒渲染语义一致）：非当前页不建控件，`current` 切过去时才创建、切走时销毁。因此页内 `TextField` 的输入态、`ScrollView` 滚动位置等**瞬时状态在切走时丢失**。需要保留这些状态，要么把状态托管到 View 模型字段（切回时由绑定重填），要么改用全量保留实例的方案（`BoxLayout` + `hidden` 自行控制、或 `Tab`）。
>
> 🧪 布局侧「折叠后非当前页不进布局」由 `locate.rs` 常驻金标 `stack_layout_routes_to_box_with_hidden_pages` 钉住（`StackLayout` 路由到 `calculate_box_layout`，`hidden` 页塌为零尺寸空占位）；折叠正确性与「非当前页不建控件」由 `widget_factory.rs` 的 `stack_layout_tests` 模块钉住——其中 `judged_lazy_render_only_current_page_builds_widget` 走 fold→登记→解析→substitute→`is_hidden_component`→重建 的端到端链路，断言重建后 registry 只含当前页控件（懒渲染判据5）。

#### 运行时切页契约（advice §6.1）

绑定档 `current: {{page}}` 是**反应式通路**，不是「首次建件时一次性求值」：`fold_stack_layouts` 在折叠阶段把每页写成 `hidden: AttrValue::Expression("(page) != 下标")`，该表达式经 `wrap_expr_binding` 补成 `{{(page) != 下标}}` 后登记进 `layout_bindings`——与 `width` / `height` / `text` 等其它布局绑定走**同一条通道**。此后每轮 `#[state] page` 变化都会触发 `apply_layout_bindings` 重解这一批 hidden、`substitute_layout_attrs` 把 `"true"` / `"false"` 字符串经 `parse_layout_value` 烘成 `AttrValue::String` 写回组件树，`is_hidden_component` 随即在重建腿截断非当前页。整段过程**不需要**重建 StackLayout 本体、**不需要**手工调 set_attr；业务侧只写一次 `current: {{page}}`，改状态即切页。

对照另一档：常量 `current: 1` 走 `fold_stack_layouts` 的 `constant` 分支——非当前页**直接** `hidden: AttrValue::Bool(true)` 写死、无 Expression、不进 `layout_bindings`。运行期改 `page` 字段完全不参与切页（这是刻意契约，避免常量分支被误接进反应通道引入隐形开销）。

关于「切走的页会重建」的更细颗粒度（本页上方 ⚠ 段的展开）：

| 状态类型 | 切走时 | 恢复手段 |
|---------|--------|---------|
| `TextField` / `Input` 光标位与选区 | 丢（widget 从 registry 摘掉、重建时新件） | 把文本 `text: {{field}}` 绑回视图模型；焦点/选区无框架层保留 |
| `ScrollView` 滚动偏移 | 丢 | `on_show` 里 `scroll_to` 复原，或走 M41 视图级 restore hook |
| `Canvas` / `Surface` 缓冲 | 丢（`on_update` 重跑一遍） | 视图模型里存图元数据、重画即可 |
| 动画进度（`PropertyAnimation`） | 丢（重建即 reset） | 动画状态外置到模型字段 |
| 视频 / 摄像头帧缓冲 | 丢且**代价高**（解码器重建） | 把流层宿主放在 StackLayout **外面**，或用 `Repeater` 保 id 稳定，让懒渲染截断不到它 |

**判据要点**：视频、录音可视化、WebGL 一类的**有状态重资源**不适合放进 StackLayout 的页内——不是切不过去，是切走再切回来会重建整条管线（对 GPU 纹理池、解码线程都是浪费）。这类件应作**兄弟**放在 StackLayout 之外（配合 `hidden: {{page != k}}` 自行控制显隐），或改造 StackLayout 的父层用 Repeater 保持 id 稳定。

> 🧪 **运行时切页契约的常驻金标**：`widget_factory.rs` 的 `stack_layout_runtime_switch_tests` 模块四条：
> - `runtime_switch_flips_target_page_only`：绑定档 `current: {{page}}` 折叠后 `page=0/1/2` 三档分别只让目标页通过截断；
> - `constant_current_does_not_respond_to_state_change`：常量 `current: 1` 折叠后无绑定，改状态字段 visible 集合恒为 `[1]`（负向锁定，防误把常量塞进 binding_base 分支）；
> - `nested_bound_stacks_fold_independently`：外层 `{{a}}` + 内层 `{{b}}` 两层独立折叠，各自 hidden 表达式只含自己的绑定基名；
> - `switching_page_rebuilds_only_target_widget`：`page=2` 时真实递归建件，registry 里只出现第 2 页的 id、前两条 id 缺席——正是本页 ⚠ 段「切走的页会重建」的技术依据。
>
> 演示页见 `huiyu-gui-example` 的 `ui/ac/m106_stack_layout_pages`（三档布局 + `Input` 输入态丢失肉眼对照）。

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

#### 跨格 / 流向 / 响应式列数 / 单元格内对齐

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
| `0` + `weight` | 配合 `weight` 按比例分配剩余空间（横竖两轴同一套 `N / ΣN`） |

#### 百分比只求解一次

`width: 50%` 这类百分比声明在**流式 / 叠放容器**（`HLayout` / `VLayout` / `BoxLayout`）里过去会被乘两遍：
父级摆放循环先按父可用宽把 `50%` 解成槽位像素（800 ⇒ 400），子件自绘阶段又拿这块槽位当基准再解一次
`50%`（400 ⇒ 200）—— 父给的是半栏的位置，控件只画四分之一栏宽，右半边凭空留白。

现在父级摆放时经 `LayoutContext::slot_resolved` 告知「下发的 `parent_width/height` 就是本件应占的尺寸」，
百分比档直接取槽位，与像素声明一样是**单次求解**：

| 声明（父宽 800 / 行高 200） | 改造前 | 现在 |
|------|--------|------|
| `HLayout{ width: match_parent }` + `Label{ width: 50% height: 25% }` | 200 × 12.5 | **400 × 50** |
| `BoxLayout{ width: match_parent }` + `Label{ width: 25% }` | 100 | **200** |
| 定长 / `wrap_content` / `match_parent` / `weight` 声明 | 原口径 | **逐位不变** |

只有摆放循环与 `calculate_box_layout` 两处会置真该标志，其余入口（root / `Window` / `Form` /
`GridLayout` / `PathLayout` / `List` 行模板等）保持旧路径，不受本条影响。

> 🧪 金标：`locate.rs` 的 `percent_slot_is_resolved_once`（流式 + 叠放两档），与既有的
> `percent_dimension_resolves_against_parent`（顶层百分比按父内容区折算）合起来钉住「只解一次、但基准仍是父」。

#### `wrap_content` 遇到绑定文本

`Label { text: {{name}} width: wrap_content }` 与 `Button { text: {{action}} width: wrap_content }`
这类写法**从 起按解析后字符串真测**：绑定表达式被登记进 `layout_bindings`（与 `hidden` /
`width` 绑定同一条通道），运行期每轮回调后 `apply_layout_bindings` 把终值经 `parse_layout_value`
强制烘成 [`AttrValue::String`] 写回组件树，locate 随即走 `estimate_text_width` 量出真实字符宽。
判据（`WidgetFactory::is_wrap_bound_text_candidate`）是**极窄三条同时成立**：

| 维度 | 进本通道的写法 | 不进（仍走旧的常量兜底） |
|------|----------------|--------------------------|
| 属性名 | `text` | 其余全部（`title` 只在 `parse_layout_value` 侧被同样强制 String，登记口暂不扩） |
| 标签 | `Label` / `Button` | `Input` / `Select` / `Tab` 等（locate 测量臂对它们本就不走 `estimate_text_width`，接入也白接） |
| 该轴声明 | `width: wrap_content` | 定长 / 百分比 / `match_parent` / `weight`（不依赖内容测量） |

文本值形态（`parse_layout_value` 对 `text`/`title` 一律 `AttrValue::String`）：

| 运行期终值 | 烘成 | 说明 |
|-----------|------|------|
| `"张三"` / `"提交"` / `"Hello world"` | `AttrValue::String` | 走 `estimate_text_width` 真测 |
| `"123"` / `"0"` / `"3.14"` | `AttrValue::String`（**不是** Number） | 数字串按文本处理，避免落错测量臂 |
| `"true"` / `"false"` | `AttrValue::String`（**不是** Bool） | 布尔串按文本处理，与 `substitute_layout_attrs` 语义一致 |
| 空串 / 空白 | `AttrValue::String` | `estimate_text_width` 折出 0 附近，与「字面 text 为空」同口径 |

仍未接的两条边界（`warn_bound_wrap_once` 只对这一档告警）：

- 非 `Label` / `Button`（例如 `Input { text: {{v}} width: wrap_content }`），locate 侧本就不真测；
- `Label` / `Button` 但**该轴不是 `wrap_content`**（写死宽度、百分比、`match_parent`、`weight`）。

想拿到确定宽度也可以三选一：给该控件写死 `width` / `max-width`；由父容器用 `weight` 或百分比分配；
把文本长度信息也放进绑定并由业务侧换算。

> ⚠ 两条代价须如实登记：
> ① 首帧 locate 时 `text` 仍是未解析 `Interpolation` / `Expression` ⇒ 初值仍兜底（与 `hidden` / `width`
> 绑定同节奏），首轮 `sync_view_data` 或任一回调后重排才量准；不是本批引入的退化，是「布局绑定通道」
> 共同的时序。
> ② 命中判据的每个 `text` 变化都会触发 `apply_layout_bindings` 的**整树重排 + 重建**（原只 `set_widget_attr`）。
> 门控集合极窄（三条同时成立），业务原本显式定宽 / `weight` 的卡头不受波及；对同一屏大量 `wrap_content` 绑定
> Label 的极端场景应改用定宽或 `max-width` 兜住，避免每轮回调重排一整棵子树。

> 🧪 金标：
> - 判据（predicate，无头）：`widget_factory.rs` 的 `wrap_bound_text_candidate_tests` 模子 8 条 ——
>   三档候选形态（Interpolation / Expression / Template）+ 四档非候选零回归（字面 text、定宽、非 Label·Button tag、
>   非 text attr）+ `parse_layout_value_text_stays_string`（`"123"` 保 String、`width:"120"` 保 Number）。
> - 值一旦进树即真测：`locate.rs` 的 `substitute_text_bakes_string_and_measures`（`AttrValue::String` 长串下
>   `calculate_content_size_with_context` 随字符数增长且 > 100 兜底）。
> - 兜底数值不变（零回归）：`locate.rs` 的 `bound_text_wrap_content_falls_back_and_is_recognized`
>   仍钉住「非候选集合的绑定形态落 100/80 常量兜底 + `is_bound_text_declared` 认出绑定形态、字面量与无 `text` 不点名」。

#### `wrap_content` 容器内含 `match_parent` / `weight` 子件

「父靠子撑开、子又靠父满铺」是循环定义，必须选一边。框架选的是**测量让位、落位照铺**：

- **测量子件给父盒贡献多少**时，该轴上的 `match_parent` / `weight` 退化为子件**自己的内容尺寸**
  （与 CSS 固有宽度把百分比当 `auto` 同向），父盒由内容定高/定宽；
- **落位**时，`match_parent` 子件仍按父盒的最终尺寸铺满（父盒已由内容定下），语义不变；
- 其余取值（定长 / 百分比 / 缺省）一律按**真实可用宽高**上下文求解——`width: 50%` 按父实际可用宽
  折算，而不是按一个写死的基准折。

| 写法 | 结果 |
|------|------|
| `HLayout{ height: wrap_content }` + `Label{ height: match_parent }` | 行盒高 = 行内子件的内容高（最大值，另贴 50px 下限）；Label 落位铺满该行盒。**不会**再把同列后续行顶出窗口 |
| `HLayout{ height: 100px }` + `Label{ height: match_parent }` | 定高容器照旧铺满 ⇒ Label 高 100（零回归） |
| `HLayout{ width: wrap_content }` + `Label{ width: 50% }` | 按父真实可用宽折；若同时写了 `flex-wrap: true`，整个换行档会被 `flow_wrap_conflicts` 判为互斥退回单行 |
| 子件 `weight: N` 在 `wrap_content` 父里 | 该轴按内容尺寸参与测量（权重池需要一个有界父盒才成立），另打告警提示 |

这种组合会打一条**进程级去重** `warn`（同一种「子件 + 轴」只报一次）：「这一轴已按子件内容尺寸
参与测量」——不是错误，但通常意味着声明写拧了，建议子件改定长或容器改定长。

> 🧪 金标：`huiyu-gui-ui/src/tree/locate.rs` 的 `wrap_content_box_is_not_blown_up_by_match_parent_child`
> （金标症状 520x430 详情窗：测量值不随可用高漂移 + 落位后整列仍在窗内）与
> `wrap_content_measurement_uses_real_available_context`（定高容器铺满不变 + 百分比按真实上下文折算）。

### opacity（通用透明度 · ）

`opacity` **不是任何控件的字段**，而是**渲染层的作用域**：声明值被折算成一个 0..255 的系数，
写进进程级唯一真源（`widget_trait.rs` 的 `ALPHA_OWN` 表，键 = DSL 节点 id），后端在 `draw_shape`
里把它**烘焙进图元色标**。控件对象上不存在 `alpha` 字段，`set_attr("opacity", …)` 对任何组件都是
空操作 —— 这是刻意的设计：若控件侧再接一遍，就会与渲染层的系数**相乘两次**（双暗）。

```qml
VLayout {
    width: 320px height: 200px background: #2b2b30

    Label { text: "父级半透 ⇒ 整棵子树一同变淡" opacity: 0.5 }
    Dialog {
        opacity: 30%                     # 浮层整体淡，其内容区与 Overlay 同系数
        Button { text: "我还可以更淡" opacity: 0.4 }   # 内层件独立生效，与宿主相乘
    }
}
```

#### 取值形态（换算尺唯一出口 `locate::normalize_alpha`）

| 写法 | 系数 | 说明 |
|------|------|------|
| `opacity: 0.5` | 128 | `≤ 1` 按分数理解（CSS 口径） |
| `opacity: 1` / 不写 | 255 | 不透明 = 默认态，**不登记进表**（表长只与「真正透明的件数」同阶） |
| `opacity: 0` | 0 | 完全透明：**仍占布局、仍可交互**（与 `hidden` 的根本区别，类比 CSS `opacity:0` 而非 `display:none`） |
| `opacity: 128` | 128 | `> 1` 按 `0..255` 字节写法 |
| `opacity: 50%` / `opacity: "50%"` | 128 | 裸写由词法收成带 `%` 单位的数值、引号形态落字符串，两条路径同尺 |
| `opacity: "0.35"` | 89 | 字符串分数同样认（四舍五入） |
| `opacity: 300` | 255 | 越界钳位到不透明，不循环取模 |
| `opacity: -1` | 0 | 负数钳到全透明 |
| `opacity: {{app.dim}}` / 反引号模板 / 表达式 | 见下 | 绑定终值经 `substitute_layout_attrs` 烘回组件树后再折算 |
| `opacity: "abc"`（静态声明） | 255 | **不可解析 = 等价于没写**，与缺失同值 |

静态声明与运行期写入对「不可解析」的处理**刻意不同**：前者折成 255（写错了就当没写，与缺失同值），
后者（`{{}}` 绑定重放 / 内层穿透写入 / 补间帧）**保持现值不变** —— 表达式的瞬时坏值不该把已经生效的透明度抹掉。

#### 级联与覆盖面（全量）

- **级联**：父链逐级相乘（`blend_alpha`，`255` 双向恒等短路），与 CSS `opacity` 同口径。父 `0.8` × 子 `0.5` ⇒ 子生效系数 `0.4`。
- **顶层件**：主渲染递归按树压弹，本件的声明值压栈后，它的自绘与整棵子树都落在该作用域内。
- **宿主内层件独立生效**：`ScrollView` 内容 / `Tab` 页 / `Splitter` 面板 / `Dialog` / `Drawer` /
  `FloatLayout` 内容区 / `Badge` 包裹件这些**不进主注册表**的子件，由宿主经统一入口
  `render_child_in_alpha(child, render, child_id)` 逐件压弹 —— 每个内层件吃**自己的**声明值，
  再与宿主已压入的系数相乘。因此「宿主淡 + 页内某件单独更淡」同时成立，不存在「只有顶层能隐」的半截语义。
- **Overlay**（弹框 / 抽屉 / 下拉 / 菜单）在整树递归之外单独成帧，故按 `source_id` 现算生效值补上作用域，
  保证「宿主淡 ⇒ 浮层整块一起淡」，且与主帧不漂移。
- **增量帧与整帧同值**：脏渲染路径拿不到渲染栈，改为按父链现算（`widget_alpha_effective`），
  读数与整树渲染逐位相等 —— 否则鼠标划过之后透明度会跳变。

#### 运行期怎么驱动

四条腿写的都是同一张表，因此效果完全同口径，不存在第二套换算：

| 途径 | DSL 写法 | 落点 |
|------|----------|------|
| 静态声明 | `opacity: 0.5` | 建件点 `create_widget` seed（所有件的唯一创建口，含宿主内层件） |
| `{{}}` 绑定 | `opacity: {{app.dim}}` | `set_widget_attr` / 穿透口的 `opacity` 拦截臂；`opacity` 已在 `is_layout_attr` 表内，终值会烘回组件树 |
| VisualState 覆盖 / 过渡 / 隐式动画 | `VisualState { name: "dim" opacity: 0.3 }` + `VisualStateTransition` | V2 过渡走补间、V3 立即赋值、V4 隐式动画，三条都已接（`reconcile_states` → 上面那两个写入口） |
| 动画件 | `PropertyAnimation { property: "opacity" }`、`BehaviorAnimation { target-property: "opacity" }` | `prop_changes` 的 `AnimatableProperty::Opacity` 臂（两条动画腿在此归一） |

> 📌 上表的标签一律**按主名逐字写**（PascalCase）。框架**没有** camelCase / kebab 的标签别名归一
> （`visualState`、`propertyAnimation` 之类不识别，已定档「不做」），只有
> [`catalog::ALIASES`] 里那十几条组件主名的显式别名。属性名才是做大小写与 kebab/snake 归一的（`opacity` 原样即可）。

> ⚠ 透明度变化一律触发**整帧重绘**（`needs_full_render`），而不是只标脏。原因：增量帧只重画该件、
> 既不 `clear` 也不重画父背景，淡出时上一帧的不透明像素会留在屏幕上与新的半透明叠加 —— 实测表现
> 是「淡不下去」。同值重放（绑定每轮回调都重推一遍）仍按 `attr_value_memo` 去重，不会逐帧全屏重合成。

> 🧪 金标（三批，常驻）：
> - 换算尺 —— `huiyu-gui-ui/src/tree/locate.rs` 的 `opacity_value_forms_share_one_ruler`、
>   `unparsable_opacity_degrades_to_opaque_not_transparent`、
>   `bound_opacity_defers_until_substituted_into_the_tree`；
> - 渲染层作用域 —— `huiyu-gui-graphics/src/render.rs` 的 `nested_push_multiplies_against_the_parent_chain`、
>   `zero_sticks_down_the_chain_and_reset_bounds_the_scope`；
> - 运行期四条腿 —— `huiyu-gui-core/src/component/widget/widget_trait.rs` 的
>   `static_write_lands_on_global_table_and_forces_full_frame`、
>   `inner_widget_opacity_penetrates_without_touching_the_host`、
>   `tween_leg_writes_alpha_on_both_main_and_inner_targets`、
>   `dirty_path_and_render_stack_agree_on_the_coefficient`。

> 🧪 **现场验证**：示例中心 → 「通用透明度 opacity →」（`huiyu-gui-example/assets/ui/ac/opacity.ui`
> + `huiyu-gui-example/src/view/opacity.rs`）六个分区把上面每张表都摆在同一页上：① 一把换算尺的八种
> 写法同底色排开（深浅按系数排列即尺正确）；② 父 `0.8` × 子 `0.5` 与「父不写 × 子 `0.5`」并排；
> ③ `opacity: {{dim}}` 由 Slider 驱动、目标落在 ScrollView 内容子树里（⇒ 走穿透口，宿主不动）；
> ④ `VisualState` 覆盖 + `VisualStateTransition` 400ms 补间（宿主刻意放在 ScrollView **之外**，
> 与 ③ 互为「顶层件 vs 内层件」的肉眼对照）；⑤ `Tab` 页 / `Badge` 包裹件 / `Splitter` 面板三处内层件；
> ⑥ `opacity: 0` 的按钮连点计数 vs `hidden: true` 的不占位。页测 `g_page_actually_parses_with_every_opacity_attr`
> 不是查字符串，而是把整页喂给框架自己的 `parse_layout`，钉住「18 处真实生效的声明」与三种值形态
> （带 `%` 单位的 Number / Interpolation / String）各就各位。

#### 已知边界（如实登记）

- **伪类块里的 `opacity` 不生效**：`:hover` / `:pressed` / `:active` 没有通用的运行期下发口 ——
  那三张表是各控件在自绘时**按自己认识的字段**直接读模板（`pseudo_color` 一类，主要是颜色），
  不认识 `opacity`。要「悬停淡出」请改走 `VisualState` 的覆盖块（有通用下发链），或在
  `@mouseenter` / `@mouseleave` 回调里写一个模型字段、配合 `opacity: {{app.hover_dim}}` 绑定。
- **宿主自持的动画件那条腿未接**：写在 `ScrollView` 内容子树**里面**的 `PropertyAnimation` /
  `BehaviorAnimation`，其 tick 由宿主自己的 `tick_animations` 承担（`scrollview.rs` 的
  `AP::Opacity` / `TP::Opacity` 分支只维护覆盖矩形），本批没有把值写进全局表。顶层（注册表驱动）
  的 PropertyAnimation / BehaviorAnimation 已经生效。
- **不做**：`opacity` 不参与命中测试与焦点判定（透明件仍可点、可聚焦，与 `hidden` 不同）；
  也没有「按不透明度决定是否绘制」的优化短路。
- **未做属性系统联动**：`opacity` 不进组件字段，故 `get_attr("opacity")` 一类的读取口拿不到值；
  要读生效系数请调 `widget_alpha_own(id)` / `WidgetRegistry::widget_alpha_effective(id)`。

#### 实现位置

- 唯一真源与四条腿：`huiyu-gui-core/src/component/widget/widget_trait.rs`
  （`ALPHA_OWN` / `set_widget_alpha_own` / `widget_alpha_own` / `render_child_in_alpha` /
  `widget_alpha_effective`，以及 `create_widget` 的 seed 点与三处 `opacity` 拦截臂）
- 渲染层：`huiyu-gui-graphics/src/render.rs`（`Render::push_alpha` / `pop_alpha` / `current_alpha`、
  `AlphaStack`、`blend_alpha`、`with_alpha`、`Shape::with_alpha`、`ImageData::with_alpha`）
- 后端烘焙：`huiyu-gui-render-tiny-skia` / `huiyu-gui-render-vello-cpu` / `huiyu-gui-render-wgpu`
  的 `draw_shape` 与图像绘制入口
- 解析与换算：`huiyu-gui-ui/src/tree/locate.rs`（`component_alpha` / `alpha_from_text` / `normalize_alpha`）
- 主递归压弹：`huiyu-gui-core/src/ui/widget_factory.rs`（`render_widgets_recursive`）

## Container Attributes（通用）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| width / height | 尺寸 | — | px / match_parent / wrap_content | — |
| space | 子组件间距（`HLayout` / `VLayout` / `GridLayout`；`BoxLayout` 不消费；模板容器同样消费，见下节「统一布局口径」） | number (px) | — | 0 |
| columns / cols | `GridLayout` 列数 | number | — | 0（= 子件数，单行） |
| rows | `GridLayout` 行数 | number | — | 0（按列数反推） |
| column-width / col-width | `GridLayout` 固定列宽 | number (px) | — | 0（等分容器宽） |
| row-height | `GridLayout` 固定行高 | number (px) | — | 0（等分容器高） |
| flow | `GridLayout` 填充方向（详见上文「跨格 / 流向 / 响应式列数」） | string | row / column | row |
| auto-fit | `GridLayout` 列数由宽度反推，**优先级高于 `columns`**；须与 `min-cell-width` 同写，否则视同未声明 | bool | true / false | false |
| min-cell-width | 配合 `auto-fit` 的每格最小宽度（参与列数公式的分母） | number (px) | — | 0 |
| col-span / row-span | **子件**在 `GridLayout` 中横向 / 纵向合并的格数，跨距含其间的 `space` | number | ≥ 1 | 1 |
| margin | 外边距 | number (px) | — | 0 |
| padding | 内边距（1~4 值简写；写了任一边 `padding-*` 则整体不生效）。数字档的 1~4 值在**自绘容器内**同样生效（与顶层容器共用一个出口，见下节） | number (px) | 1 / 2 / 3 / 4 个值 | 0 |
| padding-left / padding-top / padding-right / padding-bottom | 单边内边距（优先于 `padding` 简写） | number (px) | — | 0 |
| hidden | 通用显隐位：不渲染、不占布局空间、不建控件、不参与交互，**级联**整棵子树 | bool | true / false | false |
| opacity | 通用透明度（详见上文「opacity」）：渲染层系数，**级联**整棵子树，宿主内层件各自独立生效；与 `hidden` 不同，`0` 仍占布局、仍可交互 | number / string | `0..1` 分数 / `0..255` / `"50%"` / `{{...}}` | 1（不透明） |
| background / background-color | 背景色 | string | 颜色值 | — |
| border | 边框 | string | `"1px solid #888888"` | — |
| border-radius | 圆角半径 | number (px) | — | — |
| box-shadow | 阴影（多层圆角矩形叠加的软阴影，绘于背景之下，只余外偏移/模糊晕环可见） | string | `"偏移X 偏移Y [模糊] [扩散] [颜色]"`，数值可省 `px` 后缀，颜色支持 `#rrggbb` / `rgba(...)` 等；缺省半透黑 | —（无阴影） |
| h-align / v-align | 子组件对齐：`BoxLayout` / `FrameLayout` 为叠放定位，`HLayout` / `VLayout` 为交叉轴对齐，`GridLayout` 为**单元格内**对齐（容器声明作整格缺省、子件覆盖）；9 类自绘容器的模板与内容区同样按交叉轴消费（不适用面见下文清单） | string | h：left / center / right；v：top / center / bottom | h: left，v: top |
| gravity / align | `h-align` + `v-align` 的双轴复合简写（二者同义），逐轴独立回落，详见上文「gravity / align」 | string | left / right / top / bottom / center / center_horizontal / center_vertical，组合值 `a\|b`（裸写或加引号均可） | 不声明（等价于逐轴回落） |
| justify-content | **主轴**剩余空间分配，`HLayout` / `VLayout` 与自绘容器的流式内容都消费；与 `weight` 互斥，容器 `wrap_content` 或存在 `match_parent` 子件时自动退化 | string | start / end / center / space-between / space-around / space-evenly | start |
| flex-wrap | `HLayout` / `VLayout` 主轴放不下时是否折行；缺省单行，四条退化（未写 / 件数<2 / 主轴无界 / 子件含 weight 或 match_parent）静默退回单行 | bool | true / false | false |
| line-spacing | 行（`VLayout` 为列）与行之间的间距；未写回落 `space` / `gap`，两者都无则 0（`space` 只管行内相邻件，二者各管一件事） | number (px) | — | 回落 space/gap |
| current | `StackLayout` 当前页下标：只布局并只渲染该页，非当前页不建控件、不占位、不进渲染。可绑 `{{field}}`（反应式切页）或写数字字面量（静态）；浮层子件不受其约束 | number / `{{...}}` | ≥ 0 整数 | 0 |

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
| `Case / When / Else` | 组件式条件分支，解析期折叠为 hidden | Component-form conditional branches, desugared into hidden at parse time | expression | — |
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

## 自绘容器的统一布局口径

`Table` / `ScrollView` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `FloatLayout` / `Splitter` 这 9 个容器的子件由**容器自己**建件与落位（不经过主布局引擎），但它们读的是同一份 `.ui` 声明，必须与顶层容器给出同样的几何。为此它们共用一套实现（`huiyu-gui-core/src/component/widget/layout_util.rs`），六条规则与主布局引擎（`huiyu-gui-ui/src/tree/locate.rs`）同源；后两条（对齐、分布）由 接入。

### 六条规则

| 规则 | 说明 |
|------|------|
| 内边距 | `padding-left/top/right/bottom` 优先；**四边都为 0 时**才回落 `padding` 简写（1~4 值，如 `padding: 10px 20px`）。只要写了任一边，简写整体不再参与。该读法**只有一个出口**（`layout_util::padding` → `locate::get_padding`），容器侧不得再写第二份 —— 自绘容器内曾各留一套、导致同一份声明两套答案，见 |
| 间距 | `space` 只插在**相邻可见**子件之间：gap 总数 = `space × (可见子件数 − 1)`，首个之前、末个之后都不留 |
| 隐藏 | `hidden: true` 的子件**不建件、不占位、不占 gap**，且级联——隐藏一个容器即整棵子树跳过 |
| 权重 | `weight: N` 吃「可用尺寸 − 固定尺寸合计 − gap 总数」后的余量，按 `N / ΣN` 分配（主引擎 `HLayout` 主轴的 `width: 0 + weight: N` 自 起同此口径，两轴不再分叉） |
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

> 🧪 **现场验证**：示例中心 → 「布局口径对比 →」（`huiyu-gui-example/assets/ui/ac/layout_parity.ui`）把同一份 `ParityPane` 声明实例化到 Tab 页模板、Dialog 内容区、Drawer 内容区、Splitter 面板四处；`scripts/verify_layout_parity.ps1`（历史脚本，当前仓未含）会自动构建、进入该页并截三张图（Tab+Splitter / Drawer / Dialog）到 `target/layout-parity-shots/`，逐张核对 A/B 行间距 12px、左右留白 16 / 4、绿色 `weight` 行贴到 8px 下边距。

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
> `ScrollView` 更严格——`padding` 写在**标签本身**连回落都没有（组件无该属性、子件被包的合成 `VLayout` 也不继承），
> 必须写进里面那层容器子件，详见「常见问题」。

### 不适用清单

以下三处**没有**交叉轴余量或主轴可分布，写 `gravity` / `h-align` / `v-align` / `justify-content` 不生效。
这是刻意登记的**不适用**，不是待修缺陷——列在这里而不是让它静默躺着。

| 位置 | 为什么不适用 | 想要同样效果请这么写 |
|------|--------------|----------------------|
| `Table` 的**列单元格模板**（给某列配的自定义模板） | 该路径按列宽逐格横向排布，宿主只交出子件切片、没有承载容器级声明的节点；垂直方向恒居中（`cy = y + (行高 − 子件高)/2`），水平方向排完即满、无余量可分布 | 要整行对齐请改走行模板 `TableRowLayout`（那条流有交叉轴语义）；列单元格模板只渲染 `Label` / `Text` / `Button` / `Image` 四类直接子件，套 `HLayout` 不会生效 |
| `Splitter` 的**面板自身**分配（`panel_rect`） | 主轴按 `ratio` 与 `min-width`/`min-height` 下限切分、切完即满，交叉轴恒为满幅——两处都没有余量可分布 | 面板比例走分隔条与 `ratio`；要对齐请放到面板**内容**上 |
| `ScrollView` 内容模板里的 `GridLayout` / `PathLayout` 档 | `GridLayout` 把子件拉伸铺满单元格（等分结果无余量），与主引擎 `GridLayout` 的**单元格内**对齐本就不是同一档能力；`PathLayout` 的子件沿路径绝对落位，没有交叉轴概念 | 网格内对齐目前只在顶层 `GridLayout` 生效；需要自由摆位用 `x` / `y` 或 `BoxLayout` |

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
- **`ScrollView` 里写 `padding: 24px 12px 12px 12px` 或四边 `padding-*`，整块纹丝不动**（已解）：同一条声明在顶层容器生效、搬进滚动容器就被静默丢成 0，不报错也不告警。病例是 `ScrollView::get_container_padding` 里那第二份私有读法——四边只认连字符写法、简写只认单个数字，而 tokenizer 把 `padding: 8px 12px` 存成 `AttrValue::Values`，`get_attr_px` 见到它就返回 `None`。同类分叉另有两处：`Table` 单元格标签的左右内边距（旧实现只认单个数字，其余一律落回缺省 10）、`Popup` 工厂臂（旧只匹配 `AttrValue::String`，于是 catalog 明确登记了的 `padding` 怎么写都不响）。现三处一律转调统一出口 `layout_util::padding`（→ `locate::get_padding`）。金标 `every_padding_spelling_resolves_identically_to_main_engine`（九种写法逐个与主引擎对拍）、`hlayout_in_scrollview_consumes_multi_value_padding`、`grid_in_scrollview_consumes_multi_value_padding`、`tag_hpad_reads_every_padding_spelling_like_the_main_engine`、`popup_padding_accepts_number_and_shorthand`。**三条边界**：① 横向流（`Table` / `List` / `Tree` 行模板、`ScrollView` 的 `HLayout` 档）只吃左右、不吃上下，是既有设计语义而非本次缺陷（见上一条）；② `padding: -4px` 这类负数简写统一出口按 `> 0` 采信 ⇒ 落回 0（旧私有读法会折成四边负值），这是本批**唯一**的行为差异，需收缩请用 `margin`；③ `Popup` 只有一枚 `f32`（内容左上角偏移、横竖共用），故只取横向档 ⇒ 非对称声明的纵向差异受字段形状限制仍未生效，已登记为余项。
- **`ScrollView` 标签自己身上的 `padding` 完全不生效（含单值）——未解，已登记余项**：上面那条讲的是**滚动容器内的模板容器**，与本条是两件事。`ScrollView` 组件没有 padding 字段、`catalog` 的 `ScrollView` 行也**未登记** `padding`（只有 `background-color` / `border-*` / `grid-*` / `scroll-*` / `space`），工厂臂一个字都不读；而且它的直接子件会被自动包成一枚合成 `VLayout`，那一层只带 `space`、**不继承 `padding`** ⇒ 写在 `ScrollView { … }` 上的内边距没有任何落点，写单值也一样。要留白请把 `padding` 写在 ScrollView **里面那层容器子件**上（见上条与「该写在哪」口诀）。补齐它需要先定字段形状（内容盒内缩 vs 仅首层模板内缩）并让合成模板继承，本批未做。
- **`hidden` 之后仍能按 id 命中**：不会。隐藏子树不建件，`find_widget_by_id` / DSL `id:` 命中都拿不到它；需要「保留实例只改可见性」请用 `visible` 绑定，`hidden` 面向的是「这一块这次不要」。
- **想按条件让一组兄弟互斥显示**：不用逐个手写 `hidden: {{...}}`——把分支写进 `Case { When { condition: {{...}} ... } Else { ... } }`，框架解析期把它脱糖成各分支的 `hidden` 表达式、复用上面这条隐藏子树口径（级联整棵子树不建件、不占位）。详见 [条件分支组件 conditionalBranch](conditional_branch.md)。注意 `Badge` 根上的 `hidden` 有自有语义。
- **`ScrollView` 内容宽度比容器窄**：内容宽 = 容器宽 − 10px 滚动条独占列，`width: match_parent` 的子件贴到的是内容区右缘而非滚动条上。
- **`weight` 在滚动容器里的余量从哪来**：`ScrollView` 内容的**根容器**按视口高度参与分配，根上的 `weight` 子件能撑满可视区；再往里的嵌套容器拿到的是按内容算出的自然高度，其 `weight` 只能在自然高度内分余量（结果通常接近不生效）。想做「页脚贴底」这类布局，把 `weight` 写在根容器层。
- **`justify-content` 写了没反应**：按顺序排查四种情形 —— ① 写在了「不适用清单」那三处（`Table` 列单元格模板、`Splitter` 面板自身分配、`ScrollView` 内的 `GridLayout` / `PathLayout`）；② 写在了 `BoxLayout` / `GridLayout` 上（无主轴）；③ 容器是 `wrap_content`（余量本就是 0）；④ 主轴方向还有 `weight` 子件、或有 `match_parent` 子件（两者都算「余量已有人分」，互斥）。自绘容器的模板与内容区自 起**已消费**该属性，不再属于排查项。
- **`gravity` 写在自绘容器上仍不动**：先确认交叉轴**真有余量**。`Tab` 页模板 `VLayout`、`Dialog` / `Splitter` 隐式竖排里**未写 `width`** 的子件默认铺满内容框，`(可用宽 − 子件宽) = 0` ⇒ 任何取值都恒返位移 0。想要摆位就给子件写上一个比内容框窄的 `width`。
- **`gravity: left|bottom` 写了不响**（已解）：词法器新增 `PipeIdent` 规则将裸写 `ident|ident` 整体取最长匹配、吞成一个 Ident ⇒ 与引号版产出同一 `AttrValue::String`、`gravity` / `justify` 消费口零改动即生效。**唯一仍会静默失效的形态**是 `|` 两侧留了空格（如 `left | bottom`）——空格属分隔符、会打断整体匹配，`left` 与 `bottom` 退化成不生效多值。要么裸写不留空格 `left|bottom`，要么用引号版 `gravity: "left | bottom"`（引号内可含空格，`gravity_pair` 同时按 `|` 与空格切）。该等价性由常驻测试 `composite_gravity_value_bare_form_takes_effect` 钉住。
- **`wrap_content` 容器把后面的行顶出窗口**（已解）：过去父盒测量不拿真实可用宽高、而是随手写死 800×600，于是一个 `height: match_parent` 的子件就能把行盒顶到 600 高。现按上节「测量让位、落位照铺」处理并附去重告警；若你确实要「行高铺满窗」，把容器 `height` 写成定长或 `match_parent`。
- **横排三栏写了 `weight: 25 / 50 / 25` 却排出来不等宽、也不成比例**（已解）：`HLayout` 里
  `width: 0` + `weight: N` 这条主轴占位在改造前用的是「余量 ÷ ΣN」而非「余量 × N ÷ ΣN」（纵轴早就带乘数），
  两轴语义分叉 ⇒ 三栏各领行宽 1%。现两轴同式，`25/50/25` 得 `200/400/200`（父宽 800）。金标
  `flow_main_axis_weight_is_proportional`。**仍留一档未改**：只写 `width: 0` 而**不写** `weight` 属性的
  子件照旧按均分算式走（`locate_component` 的加权回收条件是 `has_weight && is_width_zero`，没有 `weight`
  就不接手），结果通常接近 0 宽 —— 这是刻意保留的零回归护栏，写法本身请补上 `weight`。
- **`width: 50%` 的子件右边空出半栏**（已解）：百分比在流式 / 叠放容器的子件身上被求解了两遍
  （父先把 `50%` 折成槽位、子件自绘又拿槽位当基准折一次），控件只画四分之一栏宽却占半栏位。现经
  `LayoutContext::slot_resolved` 单次求解，与像素声明同构。金标 `percent_slot_is_resolved_once`。
- **绑定文本的 `Label` / `Button` 写 `width: wrap_content`，宽度不随文本变**（短期档）：布局层拿不到
  运行期模型值，该轴恒按常量兜底（Label 100 / Button 80），改造前后几何一致。现在会补一条进程级去重的
  点名 `warn`（`:` 前缀，键为「标签名 + `id`/`name` + 轴」）。要确定宽度请给子件写死 `width`/`max-width`，
  或由父容器按 `weight` / 百分比分配；**完整解未做**（需要「绑定值下发到布局期」的架构通道）。
- **`flex-wrap` 写了没反应**：按顺序排查四种情形（都会静默退回单行、不报错）—— ① 没写 `flex-wrap: true`（缺省就是单行）；② 占流位的可见子件不足 2 件；③ 容器**主轴**方向无界（横排的 `width` / 竖排的 `height` 写成 `wrap_content` 或没写 ⇒ 没有「放不下」的参照系）；④ 任一子件在任一轴用了 `weight` 或 `match_parent`（v1 整容器判互斥，不做每行二次权重池）。另：`flex-wrap` 只对 `HLayout` / `VLayout` 生效，写在 `BoxLayout` / `GridLayout` 上完全不识别。
- **子件累计高度（或宽度）超出容器，过去只能靠截图发现**（已解，`advice §4.5`）：`HLayout` / `VLayout`
  定长那一轴上，子件累计主轴长度超出容器可用长度时，框架**既不裁剪也不报错**（裁不裁属应用侧
  `ScrollView` / 容器职责），于是页面只表现出「最后一格被截了」。现在摆放循环收尾会按控件标识输出一条
  `warn`：容器 `标签(id)`、溢出像素、**首个整件掉到框外的子件**、以及「主轴带 `weight` 时定长件已挤占
  权重件份额（权重件按 0 剩余空间求解）」的提示。六道降噪闸门 —— ① 只认 `HLayout` / `VLayout`；
  ② 容器该轴必须**有界**（`wrap_content` / 未写该轴时容器自己随内容长大，不存在超出）；
  ③ `flex-wrap` 生效时不报（溢出已由分行消化，而游标照旧累加到「单行排完」的长度，少了这道闸门正常
  换行的页面会被误判）；  ④ 可用主轴 < `96px`（`MIN_OVERFLOW_AXIS`）不报（拆分器折叠 / 隐藏面板首帧 /
  窗口尺寸未落定的瞬态布局里容器会拿到 30px / 78px 一类极小值，而子件仍按稳态尺寸累加）；
  ⑤ 溢出量 ≤ `max(1px, 该轴 2%)` 不报（`wrap_content` 子件的文字估宽误差、末件
  `space` 累计都落在这一档）；⑥ 去重键 = 「容器标签名 + `id`/`name` + 轴」，同一站点进程内只报一次
  （**不含**解析期计数器 `Component::id`，否则表无界增长、每帧刷屏）。常驻单测
  `flow_overflow_names_the_container_that_overflows` 等 7 条。
- **`col-span` / `auto-fit` / `flow` 写了没反应**：这三组只由 `GridLayout` 的布局分支消费，按顺序排查 —— ① 父容器不是 `GridLayout`（写在 `HLayout` / `VLayout` / `BoxLayout` 上完全不识别，不报错）；② `auto-fit: true` 但没写 `min-cell-width`（或写成 `0px`）⇒ 整个 `auto-fit` 视同未声明，列数仍取 `columns`；③ 容器宽未定（`wrap_content` 或未写）⇒ 反推退化成单列，看起来像「`auto-fit` 没生效」；④ 显式写了 `rows` ⇒ 它仍是硬规定，`col-span` 装不下时照旧往下溢出（与旧行为一致，不是缺陷）。另：跨格件的尺寸是「格数 × 单元格 + (格数−1) × `space`」，若 `column-width` / `row-height` 给了固定值，跨距按固定值累加而非等分结果。

### 实现位置

- 公共口径：`huiyu-gui-core/src/component/widget/layout_util.rs`（`attr_px` / `attr_weight` / `is_match_parent` / `is_hidden` / `padding` / `visible_children` / `visible_slice` / `gap_total` / `size_or`）
- 主引擎同源：`huiyu-gui-ui/src/tree/locate.rs`（`get_padding` / `is_hidden_component`）
- 对齐与分布的**唯一出口**：`huiyu-gui-ui/src/tree/locate.rs`（`gravity_pair` / `effective_h_align` / `effective_v_align` / `child_h_align` / `child_v_align` / `h_align_shift` / `v_align_shift` / `justify_mode` / `justify_lead_gap` / `translate_result`），词汇表源为 `huiyu-gui-ui/src/style/gravity.rs` 的 `Gravity` 枚举
- 换行：`huiyu-gui-ui/src/tree/locate.rs`（`flex_wrap_enabled` / `line_spacing` / `flow_wrap_plan` / `flow_wrap_active` / `flow_children` / `flow_line_uses`）—— 摆放（`calculate_children_layout`）与 `wrap_content` 尺寸估算（`content_size_with_context`）**共用同一份 `flow_wrap_plan`**，两条路径分行必一致，否则盒高与内容分叉即溢出
- 主轴溢出可观测性（`advice §4.5`）：`huiyu-gui-ui/src/tree/locate.rs` 的 `flow_overflow_over_main`（阈值判据，纯函数）、`note_flow_straggler`（点名首个整件出界的子件）、`warn_flow_overflow_once` + `FLOW_OVERFLOW_WARNED`（去重表，键口径同 `warn_wrap_pool_once`）。调用点只有 `calculate_children_layout` 摆放循环收尾**一处**，**只诊断、不改任何几何量**：框架不替页面裁剪内容，要滚动请改用 `ScrollView`
- `wrap_content` 子件贡献测量：`huiyu-gui-ui/src/tree/locate.rs` 的 `wrap_child_extent`（唯一取数入口，内含 `warn_wrap_pool_once` 去重告警）——容器臂四处子件测量均走它，**不得**再往里面传写死的可用尺寸
- 百分比单次求解：`LayoutContext::slot_resolved`（只在流式摆放循环与 `calculate_box_layout` 置真）+ `is_percent_declared` + `calculate_position_and_size` 的槽位分支；其余入口一律 `false` ⇒ 逐位不变
- 主轴 `weight` 比例化：`flow_child_size` 的 `width` → `Some(AttrValue::Number)` 零值分支（读 `child.attributes.get("weight")` 决定是否乘 `w / ΣN`），与纵轴 `height` 同名分支同式
- 绑定文本兜底告警（短期档）：`is_bound_text_declared` + `warn_bound_wrap_once` + `BOUND_WRAP_WARNED`（去重键同 `warn_wrap_pool_once`，不含解析期计数器 `Component::id`）
- padding 读点收口：`scrollview.rs` 的 `get_container_padding`（:5960）与 `calc_grid_child_positions`（:6143）、`table.rs` 的 `cell_tag_hpad`（:2614）、`widget_trait.rs` 的 `Popup` 工厂臂（:18211）—— 四处一律转调 `layout_util::padding`，**不得再写第二份** `attributes.get("padding")`。新增自绘容器要读内边距请调同一个出口，纵向差异需要多值字段时（如 `Popup.padding`）先扩字段再吃四值
- 自绘容器侧的调用面：`layout_util.rs` 的 `h_shift` / `v_shift` / `self_h_align` / `justify` —— 四者只是**参数形态适配的薄转发**，不解析属性值。新增容器要对齐或分布请调这里，**不要**再写一份 `attributes.get("h-align")`
- 已接入：`List` / `Tree` / `Table` 行模板、`Tab` 页模板、`ScrollView` 的 `HLayout` / `VLayout` 内容模板、`Dialog` / `Drawer` / `FloatLayout` 内容区（含隐式竖排的宿主节点）、`Splitter` 面板内容流。每类各有一条「容器 `gravity` 生效」金标钉住（`row_gravity_shorthand_shifts_child_cross_axis`、`page_template_gravity_shifts_child_cross_axis`、`host_gravity_shifts_implicit_flow_children`、`host_and_container_gravity_shift_content_children`、`content_template_gravity_shifts_child_cross_axis` 等）；主轴分布另以两条金标钉住「与主引擎同一道算题」与「与 `weight` 互斥」两条边界（`List` 行模板 `row_justify_content_distributes_main_axis_slack`、`Drawer` 隐式竖排 `host_justify_content_distributes_implicit_flow_slack`）。不适用清单的覆盖面由 `catalog.rs` 的门禁⑭ `every_universal_attr_has_a_consumption_point` 反向追踪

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
- [条件分支组件 conditionalBranch](conditional_branch.md)（`Case` / `When` / `Else` 脱糖到 `hidden` 的组件式条件分支）

## 数据行中的 StackLayout（2026-12-09）

ListItemLayout、TreeItemLayout、TableRowLayout 及 Table 单元格模板可包含 StackLayout。current 先按当前行绑定解析，再交主布局引擎展开，绘制与子件命中共用几何；全树阶段不提前折掉行模板。宿主内部件的 height 等布局属性变更会在释放件锁后回流父布局并恢复运行期态。
