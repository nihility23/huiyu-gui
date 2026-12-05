# 拖拽与放置 dragDrop

## 概述

框架内置一套**应用内拖拽（DnD）子系统**：事件族、协调器、注册表总线与行级落点协议都在 `huiyu-gui-core`，
组件只需声明一行属性即可参与。语义对齐 IntelliJ IDEA 的常见操作（标签拖拽分屏、列表/表格行拖拽换序）。

- **起拖**：在声明了 `draggable` 的组件项上按下并移动超过 `4px` 阈值才起拖（不足阈值仍是普通点选）。
- **取消**：拖动中按 Escape 或移出窗口 → 收尾为 `@dragend`，不改数据、不派发 `@drop`。
- **视觉**：光标处挂被拖项的幽灵影像；行级落点画插入指示线；光标贴近可滚容器的上/下（左/右）缘时自动滚动。

> **架构与扩展口径**（四层分层、钩子族全表、不变式、接入新组件的四步）见 ReadMe §6.11.9「DnD 地基」。

## 能力属性（DSL）

| 属性 | 作用 | 类型 | 默认 |
|------|------|------|------|
| draggable | 声明该组件的项可被拖起（同时登记为拖拽源） | bool | false |
| drop-target | 声明该组件可接收放置（跨组件拖放的落点） | bool | false |
| layer-dock | 把本组件当作**常驻层换边把手**（值为该层的 ui 名） | string | — |
| layer-strip | 把本组件当作**常驻层厚度把手**（值为该层的 ui 名） | string | — |

两个布尔属性**两处都接**（静态字面量与运行期 `{{field}}` 绑定同效），且是注册表级能力位，不下发给组件自身。
`layer-dock` / `layer-strip` 同理双路径，见下文《可停靠面板把手》小节。

对 **Tab / List / Tree / Table** 这类「拖起自身项即可放回自身」的同源组件，只需写 `draggable: true`：
组件声明自身为**默认落点**，无需再写 `drop-target`，也无需写任何 `@drop` 回写代码。

::: tip 写在容器里的子件同样生效
`draggable` / `drop-target` 可以写在 `ScrollView` / `Tab` / `Splitter` / `Dialog` / `Drawer` / `FloatLayout` / `Badge`
的**内部子件**上：工厂建树时沿 `children` 递归登记能力位（`WidgetFactory::register_dnd_caps_tree`），
拖拽命中则按组件 id 下钻寻址（`WidgetRegistry::dnd_widget`），**不要求是可拖位的顶层**。被包在 `TabPage` /
滚动容器里的一行 `List`、一个 `ScrollView` 落点，与写在顶层完全等价。
:::

## 跟随光标的拖拽影像

起拖越阈值后，被拖项会以**缩略图**贴在光标右下 12px 处随指针移动，右/下缘放不下时自动翻到光标左上，
绝不逸出窗口；行级落点同时画一条插入指示线。**这一影像由框架兜底提供，组件侧不需要写任何预览代码**：

| 源形态 | 影像内容 |
|--------|----------|
| 行级源（List / Tree / Table / Tab 的项） | 起拖瞬间回读**那一行的真实像素**随光标 blit |
| 非行级源（`draggable` 的 Image / Box / 自定义组件、常驻层把手、设计器画布控件） | 回读**整个源矩形**的真实像素 |
| 回读不到像素的场合 | 回落「半透明底 + 主色左条 + 行文本」的合成卡片 |

- **所见即所得**：快照取自当前已呈现的那一帧，所以被 `ScrollView` 裁掉的半行、圆角、图标、选中底色
  全都原样跟着走；卡片形态只给一个近似块。
- **快照优先的场合**：桌面默认渲染后端（`tiny-skia`，CPU 软渲）具备零拷贝只读回读能力，故默认拿到的是真快照。
  GPU 直出的后端（`wgpu` / Web）没有 CPU 侧像素图，为一张缩略图去做同步 readback 不值得 ⇒ 自动退成卡片形态。
  离屏/无渲染器的场合（单测、无头）同样退成卡片。
- **性能**：影像挂在 Overlay 层，每帧只按影像矩形做局部背景快照与恢复（不是整帧重绘），代价与一块小浮层相当。
  松手/取消时该层随即撤销，画面按既有「浮层移除」路径恢复干净底图。
- **不吃输入**：影像层对命中判定完全透明——光标恒压在自己身上，若它参与 Overlay 拦截，本次拖拽的
  `mousedrag` 会立刻断流、落点高亮与 `@drop` 全部失效。

## 事件族

| DSL | 派发对象 | 携带字段 |
|------|----------|----------|
| `@dragstart` | 拖拽**源**组件 | `item_index`=源项索引、`item_data`=源项显示文本 |
| `@dragover` | 命中的**落点**组件 | `item_index`=插入位（行级落点才有） |
| `@drop` | 命中的**落点**组件 | `item_index`=插入位、`source_index`=被拖项原索引、`item_data_any`=源项完整数据 |
| `@dragend` | 拖拽**源**组件 | 未命中落点或取消时的收尾（与 `@drop` 互斥） |

::: tip `item_index` 与 `source_index` 的分工
拖拽事件里 `item_index` 恒表示**落点插入位**，`source_index` 才是**被拖项原来的索引**。
重排后索引会位移，应用侧要按「移除前插入位」口径换算：`to = if insert > from { insert - 1 } else { insert }`
（框架的自动重排即用此式，越界或 `to == from` 视为不换序）。
:::

## 框架自动接管（零 DSL 交互）

拖动过程中，若「实际处理放置的组件」与「拖拽源」是**同一个组件**，总线先问该组件自己要不要就地处理，
处理结果直接落到视图内；`@drop` 回调照旧派发，应用可继续监听或做附加动作。

- **Tab**：主标签条内拖动 = 页序重排；拖到内容区四缘（各 25%，左/右=竖分栏、上/下=横分栏）= 拆到副栏；
  拖到中间区或主栏只剩一页则不介入。**副栏迷你标签条**上的页同样起拖：落副栏条内 = 副栏页序重排，拖回主栏条 = 该页合回主栏。详见 [标签页 tab](tab.md#标签拖拽排序与分屏框架自动接管)。
- **List**：整行拖拽换序。**Table**：整行拖拽换序（行区）；**拖列头 = 可滚组内改列序**（锁定列不参与， 前半）；
  **行拖到表头 = 按该列分组**（带行插入可折叠，再拖同列表头解除）。
  **Tree**：根层拖拽换序；**嵌套节点跨父级搬运**（落点三分区 Before/Into/After + 防成环校验， 一期）。
  根层源默认不进 Into 档（根列表与 `Vec<T>` 模型一一对应）；写 `drop-into: true` 后根层源落在行中间也改为放入该节点内部。
  详见各组件文档。
- **跨组件拖放**（源与落点不是同一组件，如把 List 行拖到别的 `drop-target`）不会被自动接管，
  落点语义全权交应用侧 `@drop` 回调——框架不知道目标组件该怎么消化这枚数据。

### 模型回写

同源重排完成后，框架把「同一步移动」写回视图模型：`WidgetFactory::reorder_view_bound_items` 按组件 id 找到
`data: {{field}}` 绑定的字段名，调用视图的 `reorder_field_items(field, from, to)`，并顺手刷新 resize 用的行数据缓存
（否则窗口尺寸一变、整树重建就会把顺序拽回去）。

::: warning 回写的边界
- `#[view]` 宏只为 **`Vec<T>` 字段**生成回写臂：单值字段、Select 的 `options` 字段都拿不到回写，
  框架只改视图内顺序，下一次数据同步会覆盖回来。
- 组件自身声明的「不接管」条件优先：Table 排序激活时、Tree 过滤生效时都不改数据，仅发 `@drop`。
- **结构级变化（`DndAuto::Restructured`）不回写模型**：Tab 拆/合副栏、Table 列序变更与按列分组、Tree 嵌套跨父级搬运
  （含 `drop-into` 开启后的根层 Into）只改组件内部结构并重绘，**不入** `reorder_view_bound_items` 的行模型回写队；要落库请在 `@drop` 里按
  `source_index`（起拖源）/ `item_index`（落点）/ `item_data_any`（源完整数据）自行同步应用侧模型。
:::

## 文字选区拖拽（TextArea / RichEditor / Input / Code）

文本控件把「当前选中的文字」也当作一枚可拖项：给 `TextArea` / `RichEditor` / `Input` / `Code` 同时声明
`draggable: true` 与 `drop-target: true`，即可零 `@drop` 代码得到类 IDE 的文字拖拽，无需任何脚本：

- **同源移动**：选中一段文字 → 拖到**本框内**别处松手 = 把这段文字搬到落点光标处（删除原选区、按位移校正插入位）。
- **跨控件复制**：选中一段文字 → 拖到**另一个**声明了 `drop-target` 的文本框松手 = 在其光标处**复制插入**（源框内容不变）。
- **让位规则**：只有按下落在**已有非空选区**内才起拖；落在选区外的按下仍走原生「拖动扩展选区」，两套拖动自动让位、互不打架。
  该判定在**顶层按下**与**宿主内容点击**（写在 `ScrollView` 等容器内的子件走 `handle_content_click`）两条路径都已织入，
  故被示例页那样注入滚动容器的文本框同样支持选区拖拽。
- **只读保护**：`readonly` 的文本框既不被移动也不接受复制插入。
- **落地后补发 `@input`**：文字拖拽一改内容文本，总线就在 `@drop` 之后按控件当前全文补发 `@input`（钩子
  `Widget::dnd_text_snapshot`，非文本控件默认不参与），因而逐键输入与拖拽改文回写模型的是**同一条链路**，
  无需为拖拽另写一份 `@drop` 回写代码。

::: warning 光标反算不依赖渲染
文字坐标 ↔ 光标索引换算需要实时字宽测量，而拖拽总线钩子只有 `(x, y)`。四个控件均在**渲染期**缓存像素布局
（`TextArea` 缓存逐可视行的前缀累计字宽 `cached_layout`，`RichEditor` 缓存 `build_layout` 的逐边界屏幕坐标
`dnd_positions`，`Input` 缓存单行逐字符前缀宽 `dnd_char_x`，`Code` 因等宽字体只缓存三个标量
`dnd_geom = (char_w, content_x, line_height)`），交互期据此在无 `render` 上下文时反算插入光标与选区包围盒。
故拖拽命中依赖该控件**至少渲染过一帧**。
:::

::: tip 多行文本控件的坐标口径
`Input` 是单行（只反算列）、`Code` 是 `(行, 列)` 二维且同源移动需按三分支位移校正（同行选区 / 跨行尾行 / 落点在选区下方）；
两者的 `readonly` 保护与 `TextArea` / `RichEditor` 完全一致。
:::

- 详见 [多行文本 textarea](textarea.md) / [富文本 richtext](richtext.md) / [输入框 input](input.md) / [代码编辑器 code](code.md)。

## OS 跨应用文件拖放（桌面）

从资源管理器把文件拖进窗口、落在声明 `drop-target: true` 的组件区域松手 → 派发 `@drop`：

| 字段 | 内容 |
|------|------|
| `item_data` | 全部文件绝对路径，**换行拼接**的文本 |
| `item_data_any` | `Vec<String>` 快照（推荐 downcast 取这个） |
| `value` | 落点坐标 `"x,y"` |

平台侧把 winit 的一批 `DroppedFile` 事件缓冲合并，一次拖入多个文件只会得到一个 `@drop`。winit 的 `Drop` 只发路径、
**无批次结束标志**，所以平台侧收到路径后立刻 `request_redraw`，用一个必然到来的窗口事件充当批次终点（否则整批路径会
悬挂到下一次拖放才被派发）；落点也不取缓存的鼠标位置（拖放期间收不到 `CursorMoved`），而是在本批首个路径到达时
实时取当前光标。光标处没有声明 `drop-target` 的组件则整批丢弃。

::: tip 范围
- **只进不出**：首期只做 Drop 目标；把内容拖出到 OS（写剪贴板/拖文件出去）不做，平台差异大。
- **仅桌面平台**已接 OS 拖放；Web / Android 平台暂未派发该事件。
:::

## 跨组件拖放范式

跨组件拖放（源≠落点）一律不被框架自动接管，落点语义全权交应用侧 `@drop`。标准写法三行：
**源** `draggable: true` → **落点** `drop-target: true` + `@drop: "回调名"` → 回调里把 `event.item_data_any`
**downcast 回源项的原结构体**（A3 行级协议下源组件会交出完整数据克隆）；拿不到时回退用 `event.source_index`
索引模型。两者都不可得（例如 OS 文件正好拖进了这个应用内落点）则静默忽略，保持原有点击路径不变。

两个已接好的实例（均在 `huiyu-gui-designer`）：

| 编号 | 场景 | 源 → 落点 | 回调干什么 |
|------|------|----------|------------|
| **C1** | 组件箱拖进画布 | `pages/designer.ui` 的控件库 `List` → `preview_slot`（`ScrollView`） | `on_palette_drop` downcast `PaletteItem` 取 tag → `canvas.add_node(template_text(tag))` 重建预览 |
| **C2** | 项目树文件拖到标签条打开 | `main.ui` 的 `project_tree`（`Tree`）→ `editor_tabs`（`Tab`） | `on_project_drop` downcast `ProjectNode`（`id` 即绝对路径）→ 文件开新标签、目录只回显 |

::: warning 同源拖拽与跨组件拖放可共存
`List { draggable: true @click: "add_design_node" }` 仍是「点一下追加节点」，未越起拖阈值的按下不会被当拖拽；
接线时不需要为点击路径加任何防抖判断。
:::

::: tip C2 已交付：拖到编辑区四缘 = 分屏打开（2026-10-31）
该形态需落点 Tab **拥有内容区**。设计器编辑区容器化后，`editor_tabs` 不再是零高标签带，
`drag_split_intent` 命中四缘分屏真实生效。**附带框架修复**：分屏态此前不随整树重建存活
（`data_pages_snapshot`/`restore_data_pages` 只往返 pages+selected、`set_pages_from_data` 清空 `split_pages`），
现新增 `TabSplitState` 随快照携带、回注时按副栏标题重放 `move_tab_to_split`（详见 [标签页 tab](tab.md#拆出为独立窗口与分屏态持久化m15b1--c2)）。
:::

## 拖出为独立顶层窗口（2026-10-31）

把一个标签页拆到一个**真实系统顶层窗口**（IDEA 同款 Move Tab to New Window）。框架只提供几何/数据原语，
开新窗由应用侧接线：

- `Tab::detach_page(index)` 把主栏某页移出并回吐其 `TabDynamicPage` 数据；`Tab::drag_detach_intent(x, y)` 判定落点是否在内容区外。
- 设计器接线为**标签右键菜单「拆出为独立窗口」**：`detach_page` 取回数据 → 经 `nav_context` 携文档路径 →
  `navigate_to_view("ui/detached_editor")`（`Window` 根 → 桌面多窗下 `CreateWindowForView` 新建一个真实顶层窗，与 F5 独立预览同源）。

::: warning 为何不是「拖出窗外」手势
框架 DnD 是**窗口内**语义（OS 拖放首期只进不出）：指针拖出 OS 窗外的释放点**不会回投 Tab `@drop`**，
故「拖到窗口外」手势无法可靠触发拆出。因此本能力以**右键菜单**为可靠入口，`drag_detach_intent` 仅留给仍可回投的落点带复用。
拆出的独立窗自成一份文档态，与工作台共享视图态解耦（本期不做跨窗双向同步）。
:::

## 可停靠面板把手（layer-dock / layer-strip）

常驻导航层（`Window` 根下的 `layer-*` 节点，如设计器左侧 rail）支持把手属性，把「拖标题换停靠位 / 拖缘改宽度」
交给框架，**面板视图侧零回调代码**：

| 属性 | 值 | 拖它做什么 | 释放后 |
|------|-----|------------|--------|
| `layer-dock` | 该层的 **ui 名** | 拖到窗口另一侧松手 → 该层**换边停靠**（Qt Creator 拖标题风格） | 重新锚位 + 整窗重排 |
| `layer-strip` | 该层的 **ui 名** | 沿停靠轴拖动 → 改条带**厚度**（下限 24px） | 改规格 + 内容区随之内缩 |

```qml
VLayout {
    width: match_parent          # 厚度由停靠规格决定，不写死像素
    Label { text: "停靠" layer-dock: "ui/rail" }   # 把手自带可拖位，不必再写 draggable
    # ... 导航按钮们 ...
    Label { text: "宽度" layer-strip: "ui/rail" }
}
```

要点：

- 把手**自带可拖位**，无需 `draggable`；未越拖拽阈值的按下仍是普通点击（不影响同一面板上的按钮）。
- 面板**厚度唯一权威源是停靠规格**（如 `Dock::Left(48.0)`）与拖拽结果，所以 `.ui` 根宽应写 `match_parent`；
  规格不变时观感与写死像素的旧版逐字一致。
- **朝向约束**：竖排 `VLayout` 条带只在 `Left ⇄ Right` 之间保持观感；拖到 `Top` / `Bottom` 需配套横排朝向的
  `.ui`（`HLayout` + `height: match_parent`）。框架侧四边停靠均已接通。
- 当前只改锚位与厚度，**不做跨层吸附 / 嵌套停靠**。

## 相关组件

- [标签页 tab](tab.md) — 标签排序与四缘分屏
- [列表 list](list.md) / [表格 table](table.md) / [树 tree](tree.md) — 行拖拽重排、Table 拖列头改列序、Tree 嵌套跨父级搬运
- [多行文本 textarea](textarea.md) / [富文本 richtext](richtext.md) / [输入框 input](input.md) / [代码编辑器 code](code.md) — 文字选区同源移动与跨控件复制
- [滚动容器 scrollview](scrollview.md) / [容器 container](container.md) — 常驻层与把手（`layer-dock`/`layer-strip`）
- [分栏 splitter](splitter.md) — 指针跟随的「自理拖拽」，与 DnD 源-落点语义解耦
- [鼠标交互层 mouseArea](mouse_area.md) — `@mousedrag` 自绘拖拽（不经本子系统）
