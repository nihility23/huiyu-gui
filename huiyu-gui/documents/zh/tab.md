# Tab 标签页

## 概述

选项卡（Tab）在顶部提供一排标签，点击标签切换下方内容页。每个标签页（TabPage）可携带一个**内容模板**（其子组件即该页内容）。Tab 会把鼠标、键盘、IME 等交互**转发**给当前页内的可交互组件（Input / TextArea / Slider / Splitter / Select / Button 等），并对内容做缓存以避免每帧重建。

## 命名关系：Tab / TabControl / TabPage / TabItem

`Tab` 与 `TabControl` **没有功能区别**——它们是同一个组件的两种标签写法：源码里走**同一个 match 分支**，都构造出同一个 Rust 结构体 `tab::TabControl`。`TabPage` 与 `TabItem` 同理，是“标签页”子节点的两种写法。

| 名称 | 角色 | 关系 |
|------|------|------|
| `Tab` | DSL 标签（**推荐主名**） | 与 `TabControl` 完全等价 |
| `TabControl` | DSL 标签（别名）/ Rust 结构体名 | 与 `Tab` 完全等价；也是内部实现类型的名字 |
| `TabPage` | 页子节点标签（**推荐主名**） | 与 `TabItem` 完全等价 |
| `TabItem` | 页子节点标签（别名） | 与 `TabPage` 完全等价 |

- 构造对照：`create_widget` 中 `"Tab" | "TabControl" => TabControl::new(...)`，`"TabPage" | "TabItem"` 解析为同一页。
- 属性、事件、渲染、交互转发**完全一致**，任选其一书写即可；本手册统一用 `Tab` / `TabPage`。
- 区别只在“为何两个名字”：`Tab` 是简写的主名，`TabControl` 沿用 Rust 结构体名（Qt `QTabWidget` 风格）作为兼容别名。

## 代码演示

### 基础用法

```qml
Tab {
    width: 400px
    height: 300px
    tab-height: 36

    TabPage {
        title: "基本"
        Label { text: "这是基本页" }
    }
    TabPage {
        title: "高级"
        Input { placeholder: "输入内容" }
    }
    TabPage {
        title: "关于"
        Label { text: "版本 1.0" }
    }
}
```

### 带样式的选项卡

```qml
Tab {
    width: 420px
    height: 320px
    background-color: #1e1e23
    border-color: #409EFF
    border-width: 1px
    border-radius: 6px
    TabPage { title: "A" }
    TabPage { title: "B" }
}
```

### 可关闭 / 可添加（卡片式）

标签栏默认为**浏览器标签风格**：未选中标签是一枚四周闭合的圆角药丸卡片（与标签栏同底、仅描边）；**选中标签顶部圆角、底部开口**，以内容区同底色实心向下接入下方内容面板（`primary` 描边/文字），视觉上与内容连成一片。配色随主题自适应。
`closable` 让每个标签右侧显示 **×** 删除按钮，`addable` 在末尾显示 **+** 追加按钮——二者均为**可选开关，默认关闭**。

```qml
Tab {
    width: 460px
    height: 300px
    closable: true      // 每个标签显示 × 关闭按钮
    addable: true       // 末尾显示 + 追加按钮
    @close: "on_tab_close"   // 点击 ×：内置删除该页并回调（item_index=被删索引, item_data=原标题）
    @add: "on_tab_add"       // 点击 +：内置追加“标签 N”并选中后回调（item_index=新索引, item_data=新标题）
    @change: "on_tab_change" // 切换标签（item_index=新选中索引, item_data=标题）
    TabPage { title: "Tab 1" Label { text: "页 1" } }
    TabPage { title: "Tab 2" Label { text: "页 2" } }
    TabPage { title: "Tab 3" Label { text: "页 3" } }
}
```

> 点击 × 会**直接移除**对应标签页（选中索引自动收缩），点击 + 会**直接追加**一个默认标题页；两者随后分别派发 `@close` / `@add` 供应用侧同步数据。

### 无边框下划线风格（tab-style: "line"）

将 `tab-style` 设为 `"line"`（别名 `"underline"`）即切换为**无边框下划线风格**：标签为纯文字、**无卡片边框与外框**；选中项文字为主色并在底部绘制一条主色**下划线条**，标签条底部有一条分隔线。适用于截图那种简洁的行内标签。

```qml
Tab {
    width: 460px
    height: 260px
    tab-height: 40
    tab-style: "line"   // 无边框下划线风格（默认 "card" 为圆角卡片式）
    TabPage { title: "Tab-0" Label { text: "页 0" } }
    TabPage { title: "Tab-1" Label { text: "页 1" } }
    TabPage { title: "Tab-2" Label { text: "页 2" } }
}
```

> 字符串属性值需加引号（`tab-style: "line"`）。下划线风格同样支持 `closable` / `addable`（以纯文字 × / + 呈现）；因无外框，`border-*` 属性在该风格下不作用于标签条。

## 标签条溢出横向滚动

标签卡片总宽（按标题字符数估算，`closable` 时每枚再预留 × 区）超出 `Tab` 宽度时，标签条自动进入溢出态，无需任何开关：

- **叠加式横向滚动条**：在条带底缘叠画一条 4px 细滚动条（不占用布局高度），轨道底为 `theme.on_surface_color` 半透明、滑块取 `theme.list_scrollbar_color`；滑块可拖拽，点击轨道可直接跳到该位置。
- **`+` 按钮钉在右缘**：`addable` 时，溢出后的 `+` 不再排在内容末尾（会被滚出视口），而是固定在条带右缘，不随标签滚动——与 Table 锁定列同一语义；标签可视区相应让出按钮宽度，滚出的卡片不会滑到按钮下方。未溢出时 `+` 仍紧跟最后一张标签。
- **滚轮归属**：光标落在标签条带内（高度 `tab-height`）且已溢出时，滚轮**独占给标签条**做横向推动（下滚=右移，触控板横向增量优先），即使已到左右边界也不穿透；光标在内容区时滚轮仍交回外层 `ScrollView`。
- **自动滚入视口**：点选标签、`add_page` / 点击 `+` 新增标签时，若目标卡片在视口外则以最小滚动量对齐左/右缘；删除标签后滚动偏移会回收至新的可滚范围，避免尾部空白。

## 标签栏方位（tab-position）

`tab-position` 决定标签栏相对内容区的摆放方位，值需加引号，缺省 `"top"`：

| 值 | 布局 | 主轴（标签排布 / 溢出滚动方向） |
|------|------|------|
| `"top"` | 标签栏在上、内容在下（默认） | 水平（横向溢出滚动） |
| `"bottom"` | 标签栏在下、内容在上 | 水平（横向溢出滚动，上下镜像） |
| `"left"` | 标签栏在左、内容在右 | 垂直（竖向堆叠，溢出改竖滚） |
| `"right"` | 标签栏在右、内容在左 | 垂直（竖向堆叠，溢出改竖滚） |

- 方位为 `"left"` / `"right"` 时标签栏为**竖排**：`tab-height` 此时是标签栏的**宽度**（交叉轴厚度），各标签项沿垂直方向堆叠、按各自固有高度排布；标签项总高超出时溢出滚动条叠加在贴分界线一侧纵贯。
- 内容区 / 标签条矩形、命中坐标折算、溢出滚动条、`+` 按钮钉位均依 `tab-position` 自动切换，四种方位与 `card` / `line` 两种风格两两组合均生效。

## 命名内容模板 TabTemplate + type 键 + data 驱动动态页

当多个标签页**内容结构相同、仅数据不同**时，可用命名模板避免逐页重复书写：

- **`TabTemplate`（命名内容模板池）**：在 `Tab` 下声明 `TabTemplate { name: "键" …内容… }`，其内容子树入「模板池」。键可用 `name` / `type` / `key`。
- **`type` 键引用**：`TabPage { title: "订单A" type: "detail" }` 不带内联内容，仅以 `type` 引用池中同名模板；内容在构建 / 渲染时**惰性解析**（模板与页的书写顺序无关）。
- **first-child 包裹修复**：`TabPage`（或 `TabTemplate`）若直接声明**多个**子节点，会自动包裹进一个 `VLayout` 垂直容器整段渲染；旧实现只取首子、其余被丢弃。单个子节点仍直接采用（零回归）。

```qml
Tab {
    width: 460px
    height: 200px
    TabTemplate { name: "detail" VLayout { space: 8px Label { text: "详情页标题" } Label { text: "详情内容" } } }
    TabPage { title: "订单 A" type: "detail" }   // 引用命名模板
    TabPage { title: "订单 B" type: "detail" }
    TabPage { title: "多子页" Label { text: "行1" } Label { text: "行2" } }  // 多子自动包裹
}
```

- **data 驱动动态页**（命令式 API）：`set_pages_from_data(Vec<TabDynamicPage>)` 以数据列表批量重建标签页——每项据 `type_key` 取池中模板、用 `vars` 实例化其中的 `{{field}}` 占位作为该页内容。详见下节 API。

```rust,ignore
tab.register_template("detail", detail_tpl);
tab.set_pages_from_data(vec![
    TabDynamicPage { title: "订单 A".into(), type_key: "detail".into(),
        vars: [("name".to_string(), "张三".to_string())].into_iter().collect() },
]);
```

## 业务键值、隐藏绑定与视图内联

当一组独立设置页要改由单个 `Tab` 承载时，用 `value` + `active-value` + `hidden` + `src` 四项即可完整表达：

```qml
# ui/setting_shell.ui
Tab {
    width: match_parent
    height: match_parent
    tab-style: "line"
    tab-height: 44
    tab-bg-color: "#ffffff"
    tab-text-color: "#606266"
    tab-text-active-color: "#409EFF"
    tab-font-size: 14
    tab-active-font-weight: "bold"
    tab-item-spacing: 8
    active-value: "sys"

    TabPage { title: "用户管理" value: "user" src: "ui/user_manage" }
    TabPage { title: "危急值维护" value: "critical" hidden: {{sub_tabs_locked}} src: "ui/critical_maintain" }
    TabPage { title: "系统设置" value: "sys" src: "ui/settings" }
}
```

- **`active-value`**：建帧时按 `TabPage.value` 选中初始页；运行期 `select_page_by_value("critical")` 按值切换，不受页序变化影响。
- **`hidden`**：`TabPage` 自身的 `hidden` 现已纳入 `layout_bindings`，支持 `{{field}}` / `{{表达式}}`；隐藏页不渲染页签、不占命中槽位，选中项被隐藏时自动就近钳制到可见页，隐藏页不可被点击或程序化选中。
- **`src`（`view` 别名）**：与 `Include` 共用编译期展开器，把目标 `.ui` 文本递归展开后内联为该页内容子树，并移除 `src` 属性；`include_bytes!` 依赖追踪与热重载自动覆盖。路径支持 `ui/xxx` / `xxx.ui` / 相对路径，循环引用有检测。内联页的 `@click` / `{{field}}` 归属**宿主 View**（与 `Include` 同口径）——即用单 View 承载多个 TabPage 的内容与逻辑，而不是在 Tab 内另起独立 View 实例。
- **导航 fragment**：`nav("ui/setting_shell#critical")` 剥出 `#critical`，目标视图建好后按 `TabPage.value` 自动选中对应页，顶层导航条的高亮仍按基名 `ui/setting_shell` 同步。

## Tab Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| tab-height | 标签栏高度（px）；`tab-position` 为 `left`/`right` 时为其**宽度** | number | — | 36 |
| tab-width | 标签条**主轴长度**（px/`%` 在建帧时按 Tab 自身主轴尺寸折算成固定像素，**不随窗口缩放**；不写才 live 取组件主轴尺寸） | number / string | — | 无（取组件主轴尺寸） |
| tab-item-width | **整条等宽页签**宽：所有页签主轴宽统一取该值，配合 `elide` 即得「窄页签省略号」 | number (px) | ≥ 40 | 无（按标题估算） |
| tab-padding | 页签内边距：页签宽 = 标题文字宽 + 2×该值，下限 40 | number (px) | — | 无（按标题估算） |
| tab-overflow | 溢出形态：`scroll` 两端出 `<` `>` 滚动箭头；`ellipsis` 不出箭头，页签等分压回视口、标题自动 `…` 截断（仅横向 `top`/`bottom` 生效，竖向回落 `scroll`） | string | `"scroll"` / `"ellipsis"` | `"scroll"` |
| tab-font-size | 页签字号（同时影响宽度估算与绘制） | number | — | 13 |
| tab-active-font-weight | 选中页签字重（`"bold"` 加粗，其余不加粗） | string | `"bold"` / `"normal"` | `"normal"` |
| tab-item-spacing | 相邻页签间距（同时作用于布局与命中） | number (px) | ≥ 0 | 4 |
| tab-active-bg-color | 选中页签底色（可选，行内标签高亮用） | string | 颜色值 | 无 |
| tab-active-pressed-bg-color | 选中页签按压底色（可选，覆盖 `tab-active-bg-color`） | string | 颜色值 | 无 |
| active-value | 初始选中的业务键值（匹配 `TabPage.value`，见「业务键值与视图内联」） | string | — | 无 |
| tab-style | 标签栏风格（值需加引号） | string | `"card"`（圆角卡片）/ `"line"`（无边框下划线，别名 `"underline"`） | `"card"` |
| tab-position | 标签栏摆放方位（值需加引号） | string | `"top"` / `"bottom"` / `"left"` / `"right"` | `"top"` |
| closable | 每个标签显示 × 删除按钮 | bool | true / false | false |
| addable | 末尾显示 + 追加按钮 | bool | true / false | false |
| switchable | 是否允许点击切换页（`false` 时点击主栏/副栏页签均不切换，仅程序化切换生效） | bool | true / false | true |
| background-color | 内容区背景色（可渐变，值需加引号） | string | 颜色值 | 无 |
| border-width | 边框宽度（px） | number | — | 无 |
| border-color | 边框颜色（可渐变，值需加引号） | string | 颜色值 | 无 |
| border-radius | 内容区边框圆角（px） | number | — | 0 |
| draggable | 开启标签头拖拽（条带内排序 + 内容区四缘分屏，框架自动接管） | bool | true / false | false |
| elide | **页签标题**超宽时的省略号方向（单行，与 Label 同源） | string | start / middle / end / none | none |
| max-lines | 页签标题最多行数（`0`=不限；标题单行，`>0` 时截断、末行按 elide 加 `…`） | number | ≥ 0 | 0 |

### TabPage Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| title | 标签标题（`text` / `label` 为别名） | string | — | `""` |
| width | 该页签的固定宽（逐枚口径，下限 40）；未写走 Tab 级策略（`tab-item-width` / `tab-padding` / 标题估算） | number (px) | ≥ 40 | 无 |
| type | 引用 `TabTemplate` 命名内容模板的键（`template` / `key` 为别名）；无内联子组件时生效 | string | — | 无 |
| value | 该页业务键值（`active-value` 别名亦可），供 `active-value` 与 `select_page_by_value` 定位 | string | — | 无 |
| src | 内联另一个视图的 `.ui` 内容作本页内容（`view` 为别名，`ui/xxx` 或 `xxx.ui` 均可）；编译期展开，详见下节 | string | 相对路径 | — |
| hidden | 隐藏该页：不渲染页签、不参与命中；支持 `{{field}}` / `{{表达式}}` 模型绑定，选中项被隐藏时自动钳制到最近可见页 | bool | true / false | false |
| disabled | 该页禁用：页签灰显、悬停不高亮、点击不切换（`select_page` 程序化切换不受限） | bool | true / false | false |

标签页的**子组件**作为该页内容模板（多个子组件自动包裹进 `VLayout` 整段渲染）；无子组件时，若带 `type` 键则引用命名模板作内容，否则该页仅显示标题占位。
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

## Tab API

| 方法 | 说明 | 返回 |
|------|------|------|
| `add_page(title)` | 追加一个纯标题页 | `usize`（索引） |
| `add_page_with_template(title, template)` | 追加带内容模板的页 | `usize` |
| `select_page(index)` | 选中指定页 | — |
| `get_page_count()` | 页数量 | `usize` |
| `get_selected_title()` | 当前选中标题 | `Option<String>` |
| `handle_mouse_pressed(mx, my)` | 点击标签条：命中主体选中 / × 删除 / + 追加 / 拖动溢出滚动条滑块 | `TabStripAction`（`Selected`/`Closed`/`Added`/`StripThumb`/`Ignored`） |
| `strip_scroll_by(delta)` | 按偏移推动标签条（正值=右移），钳制后返回是否变化 | `bool` |
| `strip_can_hscroll()` | 标签条是否已溢出可横向滚动 | `bool` |
| `set_item_template(template)` | 设置标签项自定义模板（`TabItemLayout`），重算各页宽度 | — |
| `register_template(name, template)` | 向命名内容模板池登记一个 `TabTemplate`（供 `type` 键引用 / data 实例化） | — |
| `add_page_with_type(title, type_key)` | 追加一个引用命名模板（`type` 键）的页，内容构建时惰性解析 | `usize` |
| `set_pages_from_data(items)` | 以 `Vec<TabDynamicPage>` 数据列表批量重建标签页（据 `type_key` 取模板、`vars` 实例化 `{{field}}`），清空既有页与选中/滚动态 | — |
| `detach_page(index)` | 把主栏第 `index` 页**移出**并回吐其 `TabDynamicPage` 数据（选中索引越界自动钳制、滚动偏移回收）——供应用侧据数据「拆出为独立窗口」 | `Option<TabDynamicPage>` |
| `drag_detach_intent(x, y)` | 落点 `(x,y)` 是否在**内容区外**（=拆出意图），与 `drag_split_intent` 互补 | `bool` |
| `data_pages_snapshot()` | 抓取当前数据页 + 选中 + **分屏态**（`TabSplitState`）三元组，供整树重建前存档 | `Option<(Vec<TabDynamicPage>, usize, TabSplitState)>` |
| `restore_data_pages(items, selected, split)` | 回注数据页 + 选中 + 分屏态：`set_pages_from_data` 后按副栏标题重放 `move_tab_to_split`、恢复 `split_selected`/`split_ratio` | — |

## Tab Events

Tab 通过标签条交互派发以下 DSL 事件（`@change` / `@close` / `@add` 回调名注册在 `Tab` 节点上）：

| 事件 | 触发时机 | 携带数据 |
|------|----------|----------|
| `@change` | 点击标签主体切换选中页 | `item_index`=新选中索引，`item_data`=标题 |
| `@close` | `closable` 下点击某标签的 × | `item_index`=被删索引，`item_data`=原标题 |
| `@add` | `addable` 下点击 + （未溢出时末尾、溢出时钉在条带右缘） | `item_index`=新页索引，`item_data`=新标题 |

::: warning 注意
- 页签固有宽按标题文本**脚本感知**估算：全角（CJK / 假名 / 谚文 / 全角标点）≈ 1.0em、半角 ≈ 0.55em，字号 13 ⇒ 一个汉字约 13px、一个字母约 7px，页签宽 = 20 + 文字宽（下限 28）。`closable` 时每枚再右侧预留 × 区宽度；从左到右依次排布。页签宽另有三个声明口子：`tab-item-width`（整条等宽）、`tab-padding`（文字宽 + 2×pad）与 `TabPage` 逐枚 `width`，声明后估算不再参与。
- 页签溢出时缺省两端出现 `<` `>` 滚动箭头（各占 22px）+ 溢出滚动；声明 `tab-overflow: "ellipsis"` 后不出箭头，页签被等分压回条带内、标题自动尾省略（竖向标签条不适用）。
- 仅标签条区域（高度 `tab-height`）响应切页 / 关闭 / 添加点击；页内组件的交互由 Tab 转发。条带底部 4px 为溢出滚动条命中带（含 1px 上容差），其优先级高于标签卡片。
- 点击 × 会真实删除该页、点击 + 会真实追加页（默认标题「标签 N」）；应用可据 `@close`/`@add` 回调同步自身数据模型。
- 内容页组件被缓存复用，切换页不会重建，避免输入焦点/状态丢失。
:::

::: tip 页内 Calendar 的 `@change`
TabPage 内容里的 `Calendar` 与顶层同语义：点单元格选中以 `年-月-日` 派发，开启 `clearable` 后点头部 `×`
清除则以**空串**派发，两者均以**该日历自身的组件 id** 为事件源进 `Tab.pending_events` 并上冒。
此前该分支只吞下点击不派发任何事件，页内日历的 `@change` 一直是断的。
详见 [Calendar 日历](calendar.md)。
:::

## 锁定切换（switchable / disabled）

两种粒度控制「用户能不能切页」，均**不影响程序化切换**（`select_page` / `select_split_page`）——受控切换语义：

```xml
<Tab tab-style: "line" switchable: "false">
    <TabPage title: "首页" />
    <TabPage title: "报表（未开放）" disabled: "true" />
</Tab>
```

- `switchable="false"`（Tab 级）：点击主栏/副栏**任何**页签主体都不切换（返回 `Ignored`）；
  ×/＋/溢出滚动箭头不受影响。
- `disabled="true"`（写在 `TabPage`/`TabItem` 上）：仅该页签灰显、悬停不高亮、点击不切换；
  其余页正常切换，该页的 × 仍可关。
- 命令式 API：`set_page_disabled(index, true)` / `is_page_disabled(index)` 运行期改查禁用态
  （改后需应用侧标脏重绘）；配合 `@change` 可做「未保存禁止离开当前页」的离开守卫——锁定后点击
  不再触发 `@change`，守卫逻辑只需在程序化 `select_page` 前自行判定，无需回锁。
- 锁不住的路径：拖拽排序与分屏由 `draggable` 开关控制（默认关）；`detach_page` 是程序化 API，
  不受任何锁定影响。
- 门禁：`switchable_false_blocks_strip_click` / `disabled_page_blocks_select_others_ok`。

## 标签拖拽排序与分屏（框架自动接管）

只需在 `Tab` 上写一行 `draggable: true`（无需 `drop-target`、无需 `@drop` 回写代码）即得类 IDEA 的标签拖拽：
Tab 声明自身为**同源默认落点**，拖动期间总线将放置动作直接交给 Tab 自己处理。

| 拖法 | 松手结果 | 底座方法 |
|------|----------|----------|
| 在主标签条内左右（竖向为上下）拖动 | 插入竖线跟随光标，松手换页序；选中项跟着被拖页走 | `reorder_page(index, insert)` |
| 拖到内容区四缘（左/右 = 竖分栏，上/下 = 横分栏） | 该缘高亮预览，松手将该页拆到**副栏**（副栏顶部自带迷你标签条） | `drag_split_intent` + `move_tab_to_split` |
| 拖到内容区中间区域（Center）/ 主栏仅剩一页 | 不介入，仅照常派发 `@drop` 交应用侧 | — |
| 在**副栏迷你标签条**内左右拖动 | 插入竖线跟随光标，松手换副栏页序 | `reorder_split_page` |
| 把副栏页拖回**主栏标签条**任意页上 | 该页**合回**主栏末尾并选中（IDEA「detach 收回」手感） | `merge_split_back` |
| 点副栏迷你标签条上该页右侧的 × | 该页按序**合回**主栏末尾并选中（与 `closable` 无关） | `merge_split_back` |

分屏后的两块之间有一条可拖分隔条（拖动改 `split_ratio`，两块内容随之重排重建）；`unsplit_all()` 可一键将副栏全部页合回。

::: warning 注意
- 拖拽期间整块 Tab 矩形内的落点归 Tab 自己（`owns_drag_drop_zone`）：防止页面内容里的 List/Table 在拖标签时抢出插入线。光标离开本 Tab 矩形（如拖往另一个组件）不算同源，整套分屏/排序不介入。
- 自动接管只改 **Tab 内部结构**（页在条带/副栏间移动），不回写 `data`/`set_pages_from_data` 的模型数据；若页集合由应用侧数据驱动，请在 `@drop` 里同步自身模型。**副栏拖回主栏**属结构变化（`Restructured`），仅重绘、不入行模型回写队。
- 起拖阈值 4px：在标签头上按下但移动不足 4px 仍当作普通点选（不丢切页行为）。
- 拖拽源取自主标签条**与副栏迷你标签条**（`hit_drag_item` 先看副栏条、再看主栏条）：副栏页标题起拖 = 副栏页序重排 / 拖回主栏合回；× 区（合回把手）不算起拖源，留给点击路径。
:::

## 拆出为独立窗口与分屏态持久化

### 拆出为独立窗口（B1）

框架只提供**几何与数据原语**，开真实系统顶层窗由应用侧接线（因为「在哪个宿主开新窗」是应用域知识）：

- `detach_page(index)` 把主栏某页移出并回吐其 `TabDynamicPage`（标题 / `type_key` / `vars`），供应用据数据在新窗重建该页内容；选中索引越界自动钳制。
- `drag_detach_intent(x, y)` 判定落点是否**在内容区外**（与 `drag_split_intent` 的四缘命中互补）。

> **触发口径（关键约束）**：框架 DnD 是**窗口内**语义（OS 拖放首期只进不出），指针拖出 OS 窗外的释放点
> **不会回投 Tab `@drop`**，故「拖到窗口外」手势无法可靠触发拆出。设计器改以**标签右键菜单「拆出为独立窗口」**
> 为可靠入口（IDEA 同款 Move Tab to New Window）：`detach_page` 取回数据 → 经 `nav_context` 携文档路径 →
> `navigate_to_view("ui/detached_editor")`，该视图根为 `Window`，桌面多窗下框架走 `CreateWindowForView` 新建一个
> **真实系统顶层窗口**承载它（与 F5 独立窗口预览同源机制）。`drag_detach_intent` 留给仍可回投的落点带复用。

### 分屏态随整树重建往返存活（C2 框架修复）

数据驱动的 Tab（`set_pages_from_data`）在整树重建时会 `get_all_data_tab_pages` 抓取 → `restore_data_tab_pages` 回注。
早期 `data_pages_snapshot`/`restore_data_pages` 只往返 `(pages, selected)`，而 `set_pages_from_data` 会**清空 `split_pages`**——
于是已生效的分屏在 `open_file→switch_mode`/resize/最大化触发重建后被抹平回主栏。现新增 `TabSplitState`
（`titles` / `vertical` / `selected` / `ratio`）随快照携带，`restore_data_pages` 在 `set_pages_from_data` 后按副栏标题
`page_index_of_title` + `move_tab_to_split` 重放分屏，分屏态因此跨重建稳定存活（门禁 `split_state_survives_tree_rebuild_roundtrip`）。

## 页内子件按 id 寻址

各页内容（含 `TabTemplate` 命名模板页与 `data` 驱动的动态页）不进主注册表，但**只要写了
`id:`，就能被 `global_api::with_widget_by_id` 命中** —— 页面建件时把模板的 `id:` 记进
`Widget::inner_dsl_entries` 明细交出（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。
页内件不在脏区体系内，命中后走整帧重绘。

## 页内子件与模型绑定

页内容不进主注册表，但**三档绑定都已接通**——旧文档只写「不进主注册表、可按 id 寻址」，容易被读成
「只是寻址方式不同」，而真正要防的误读是「页内写了 `{{}}` 就会跟着模型动」。完整口径按属性类别分三路：

| 写法 | 登记表 | 生效链路 |
|---|---|---|
| 非布局属性（`text` / `color` / `src` …）的 `{{字段}}`、`{{表达式}}`、`` `模板` `` | `attr_bindings` | 回灌出口 `WidgetRegistry::set_widget_attr` 主表 miss 后按宿主 `set_inner_widget_attr` 穿透 Tab；页内件不在脏区体系 ⇒ 命中后**整帧重绘** |
| 集合数据源 `data:` / `options:` / `model:` | `options_bindings` | `set_list_data_any` → `set_list_data_in_tab_control` 下钻各页（Tab / ScrollView / Splitter 三口均已覆盖） |
| 布局类属性：`width` `height` `x` `y` `weight` `min_*` `max_*` `padding*` `margin*` `space` `gap` **`hidden`**（含条件分支折叠出的 `hidden: 表达式`） | `layout_bindings` | 求值 → 烘回 DSL 组件树 → `locate` → **整树重建**（与主树件同一条路径，故页内件的尺寸/显隐改变会连带重排） |

两条硬约束：

1. **`TabPage` 自身仅 `hidden` 支持模型绑定**：`hidden: {{field}}` / `{{表达式}}` 收进 `layout_bindings`，
   求值烘回字面量后由 Tab 建件臂消费（隐藏页签、跳过命中、钳制选中索引）；`title` / `type` / `value`
   仍按字面量消费，不登记绑定表。程序化显隐亦可走 `set_page_hidden(index, hidden)`。
2. **页内 `{{field}}` 与 `set_pages_from_data` 的 `vars` 实例化是两套语义**：后者在 `instantiate_template`
   阶段就把 `{{…}}` 烘成字面值，那条路径上的模板不再参与模型回灌；同一份模板不要混写两种期望。

另需注意：同一命名模板（`TabTemplate` + `type` 键）被多页复用时，各页实例**共享同一批 `id:`** ⇒
绑定回灌会同时写到所有实例上。需要各页独立数据时用 `data` 驱动页，或给每页的子件写不同 `id:`。

门禁（`widget_factory.rs` 的 `inner_layout_binding_tests`）：`tab_page_layout_attrs_go_to_layout_table`（布局表收、
属性表不收、字段反查表不污染）、`tab_page_conditional_hidden_expression_is_collected`（条件分支的表达式 `hidden`）、
`dialog_inner_layout_attrs_share_the_same_channel`（浮层与 Tab 页同一条通道，不再按宿主分叉）、
`main_tree_layout_binding_is_unchanged`（主树零回归）、`tab_page_inner_widget_receives_scalar_binding`（E2E：绑定重放
的值确实落到页内件上）、`tab_page_layout_binding_substitutes_into_dsl_tree`（E2E 下游：布局表经生产同款
`eval_binding_expr` + `substitute_layout_attrs` 烘回组件树，`hidden` 被真实截断判据读出、尺寸烘成具体数值）。

## id 的生命周期与失效条件

页内 id 遵循「**切页不销毁、移除/换数据才失效**」的口径（门禁
`with_widget_by_id_follows_active_tab_page` / `with_widget_by_id_forgets_page_children_after_page_detached`）：

- **切页（`select_page`）不失效**：所有页（含副栏）都会建件，切页只改选中索引、不清页缓存——
  被切走的页其 id **依然可寻址**。同一 `id:` 出现在多页时，命中优先级跟随
  `page_search_order`（主栏当前页 → 副栏当前页 → 其余各页），即「切到哪页就命中哪页的实例」。
- **页被移除（`detach_page`）后失效**：`detach_page`（「拆出为独立窗口」的入口）把页对象连同
  其明细一起 drop，该页全部 id 立即失效；其余页不受影响。
- **数据页整体替换（`set_pages_from_data`）后失效**：data 驱动页随整树重建回注时整体替换页列表，
  旧页对象 drop，旧 id 不再命中（除非新数据恰好带同 id 的件）。
- **换方位（`set_tab_position`）后失效**：清空页子件与明细缓存后按新方位重建，旧 id 在重建前不可命中。
- **整树重建**：页内件按模板重新建件，id 仍可命中，但指向新实例（旧实例的运行时状态不保留）。

## 键盘 / 无障碍

- **焦点**：`Tab` 在可聚焦白名单内，`Tab`/`Shift-Tab` 可遍历到、由注册表画通用焦点环；逐件 `focusable: false` 可退出遍历。
  页签切换的 `Enter`/方向键等富语义仍由 Tab 自身既有 `handle_key` 承担（本里程碑不接管，零回归）。
- **无障碍**：可写 `accessible-name`/`accessible-role`/`accessible-hidden` 三属性（未入默认 role 表的 tag 默认 `generic`）。
  见 [键盘焦点导航](focus_navigation.md)・[无障碍](accessibility.md)。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Container 容器](container.md)
- [ScrollView 滚动容器](scrollview.md)
- [Input 输入框](input.md)

## 复合页签 header 与标签条插槽（0.1.12）

- **逐页复合 header（`TabItemLayout` / `TabLabelTemplate`）**：在 `Tab` 下写 `TabItemLayout { HLayout { Label { text: "{{method}}" background-color: "var(--primary)" } Label { text: "{{title}}" } } }`，
  每页可在 `TabPage` 上以 `data-method: "GET"` 声明逐页变量（动态页 `TabDynamicPage.vars` 同口径），
  或命令式 `tab.set_tab_item_vars(index, vars)`；模板支持 `{{title}}` / `{{field}}` / `$field` / `$row.field` / `${field}`
  与整值插值，颜色/底色走统一 `parse_color`（含 `var(--token)` / `color-mix`）。配合 `closable: true` 与
  `tab-style: "line"`（选中项 2px 主色指示线），即可在单个页签内组合「方法徽标 + 标题 + 关闭 × + 指示线」。
- **标签条左右插槽（`TabLeading` / `TabTrailing`）**：`Tab { TabTrailing { Button { @click: "on_copy" ... } } }`
  把附加操作挂在标签条右/下侧（或 `TabLeading` 挂在左/上侧）；插槽占用条带主轴固定长度（取插槽自身 `width` /
  `height`，否则按首子件尺寸 + 8px 折算，兜底 32px），页签滚动与溢出箭头自动避让，插槽内 `@click` 正常派发。
  命令式等价入口为 `set_leading_slot(comp)` / `set_trailing_slot(comp)`。
