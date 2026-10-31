# Huiyu GUI Roadmap

> 本文件是**进行中**路线图的唯一维护处；[ReadMe §12](../../ReadMe.md#12-roadmap) 仅留摘要链接。
> 已完成基线与已交付/已关闭里程碑全部归档于 **[RoadmapFinished.md](RoadmapFinished.md)**（本文件对应位置只留指针）。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。
>
> **整理口径（2026-10-29）**：本文件只保留三类条目——`[ ]` 未做、`[~]` 部分交付/环境阻塞/降级不做，
> 以及「待实机确认」。已交付子项的细节一律移入 RoadmapFinished，此处只留一行指针与关键 API 名，
> 便于溯源又不重复维护两份事实。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11、M14 与 P2 的 M10、M12、M13、M16、M18 已交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩真机安装验收=环境阻塞；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（G2 已关闭归档，仅剩 G4 分数缩放的实机回归即可关闭里程碑）
> → **M19 macOS 高分屏渲染性能**（P1；N1 + N4 + T3①–⑥ 已交付，余 N5 现场取证 / T3⑦ 移动端 / T3⑧ 每带开销）
> → **M15 拖拽体系与类 IDEA 交互**（A/B/C 三组 + B1/B2/B3 后续增强已全部交付并归档，仅余实机手感确认）
> → **M17 应用层能力下沉**（L3–L8 已交付，余 L1/L2 并轨 M9 A1/A2/C1）
> → **M9 DSL 可视化设计器**（全新绿地大项，周期最长，排最后）；
> **M20 设计区域对标 Qt Creator/Designer**（M9 画布编辑面的体验细化，按用户诉求 2026-10-30 立项，
> 只消费 M9 已交付底座、不重复立项，可与其并行推进）；
> **M21 编辑器界面对标 IntelliJ IDEA**（工作台代码编辑面：共享 Code + 标签条 + 左栏/底栏 + 面包屑的体验细化，
> 按用户诉求 2026-10-30 立项，消费 M15 拖拽分屏 / M16 Splitter 底座、不改其对外契约，可与 M20 并行）；
> **M22 自定义组件双通道（类 QML）**（框架能力缺口而非体验细化：现新增一个可被 DSL 使用的组件**必须**进
> `create_widget_inner` 加 match 臂，应用侧无注册入口。按用户诉求 2026-10-30 立项，对标 QML 两种自定义类型
> （声明式 `component.qml` / C++ `QML_ELEMENT`），走「注册表 + 解析期扫描」取代「改框架源码加 case」）。

---

## M6 · 平台扩展（P2）

> 触发来源：用户诉求（2026-10）。**Android 真嵌 WebView 全链路已交付**（JNI 直嵌 + 白屏根因修复 +
> 桌面 Html 回归三条硬证据）→ [RoadmapFinished · M6](RoadmapFinished.md#m6--平台扩展p2已交付部分)。

- [ ] iOS 真机可交付：`huiyu-gui-platform-ios` 在既有两段式打包基础上补齐真机运行与交互事件接通；
      验收 = 真机安装运行 + 鼠标/触摸联动
- [~] Android 真机安装验收 = **环境阻塞**（非代码缺口）：本机无 `x86_64-linux-android` 编译目标、
      无 `cargo-ndk`、Android SDK 下无 `ndk/` 目录，唯一 AVD 是 x86_64/google_apis_playstore →
      既出不了包也装不上；aarch64-linux-android 编译已验证（2026-10-24）。
      解除后即按 example 打包脚本走一次安装验收，验完即可关闭本节。

---

## M8 · Scene3D 3D 渲染能力完善（P2，进行中）

> 触发来源：用户诉求（2026-10）。第一至十二档交付、实机补修与实机取证记录已归档 →
> [RoadmapFinished · M8 已交付部分](RoadmapFinished.md#m8--scene3d-已交付部分第一至十二档--实机补修里程碑仍在进行)。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

**未完成**

- [~] G4 分数缩放：折算单源化 + headless 验收（第十一档）与实机 200% 取证（第十二档）均已归档
      （`rect=[248,235,320,240]` → 物理 640x480、scissor=(496,470,640,480) 精确，被 clip 视口
      1790+4=1794 ≤ 1795 无越界）。
      **剩余 = 真机项**：Windows 125%/150% 分数缩放（需用户侧改系统显示缩放后复跑
      `Scene3D 视口 #N 合成` 日志，核对 `scale=` 与 scissor 折算是否仍精确）与 Android/iOS 高分屏
- [ ] E3 glTF 骨架动画——**明确不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

**验收**：各子项以行为可见 + 单测/headless 回读 + 三配置 check 全绿为准；G4 实机回归完成 + E3 明确不做后
关闭里程碑（关闭时本章整节移入 RoadmapFinished，此处留指针）。

---

## M9 · DSL 可视化设计器（WYSIWYG .ui 编辑器）（P2）

> 触发来源：用户诉求（2026-10），由原 M5「`.ui` 可视化设计器」单项升格为大项；
> 后又经用户诉求（2026-10-25）新增 **F 设备调试工作台**先行批次（所见即所得之外，补类 HBuilder
> 设备列表的真机调试/打包能力），F 组不依赖无损 AST，与 A–C 组解耦可先行。
> 目标：桌面设计器应用，对 `.ui` 文件**开得了、看得见、改得动、存得回**——所见即所得生成/维护
> QML 风格 DSL，产物保持人写风格、可直接进工程编译。两条核心约束贯穿全部子项：
> ① **往返无损**：打开→保存不劣化文件（注释、属性顺序、格式风格保留），设计器不产生"机器味"文件；
> ② **元数据驱动**：工具箱与属性面板从组件体系自身派生，组件/属性/事件扩充时设计器**零手工同步**
> （一致性由测试钉住，与本项目「文档基于源码核实」同一哲学）。

**已交付（无头可验部分全部进常驻门禁）** →
[RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)：
A1 无损 CST（`tree/ast.rs`，ac/*.ui 约 66 文件 diff-free 门禁）、A2 catalog（71 组件 / 549 属性 + 5 项一致性门禁）、
A3 示例模板索引（`tree/index.rs`）、B1 引擎层命中反查（`tree/hitmap.rs`，8 测：含 `build_hitmap_from_fragment` 片段→布局树+真实 `Component.id`↔CST 路径登记）+ designer CST 画布装配
（`canvas.rs`，9 测：含 `pick_geometry` 取点内核）、B4 命令模式 undo/redo（`tree/edit.rs`，6 测）、C1 规范化写回器（`ast.rs::to_styled`），
C2 ViewModel 骨架生成（`tree/scaffold.rs`，4 测）、F1 设备自动发现、F2 实时 logcat 流、
**F3 一键打包→安装→启动流水线**（`device/pipeline.rs`，5 测）、**F4 设备截屏预览**（`device/screenshot.rs`，1 测）、
**F5 运行期内容视图门面**（core `register_content_view`/`ContentView` + designer `ensure_window_root`，core 3 测 + designer 2 测）——
F3/F4 另以 AVD 真机取证（install→launch→screencap），F5「开独立顶层窗口」为桌面 GUI 交互交用户实机确认；
**B2/B3/B5/C3/D1/D2/D3 编辑器主线亦已全部交付（2026-10-30）**——组件树面板（`move_child`+容器规则校验）、
属性面板（`build_prop_rows`/`apply_prop` 读 catalog 派生）、布局直操（`resize_by`/`move_by`）、实时预览运行模式
（`toggle_run_mode`）、载体口径、工程视图（`IncludeGraph` 引用图）、D3 最小闭环往返无损均进常驻门禁
（designer 全量 44 测绿）→ 细节见 [RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)。

**未完成（编辑器主线：设计器 GUI 交互正确性）**

> **B2/B3/B5/C3/D1/D2/D3 已全部交付（2026-10-30）并归档** →
> [RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)（含无头门禁明细）。
> 编辑器主线仅剩 **B1 选中框绘制高亮**（回归风险高，待实机走查后补做）与各 GUI 交互项的**用户实机确认**
> （命中/拖拽手感/交互态试穿）。

- [~] B1 画布实时预览（剩余部分）：引擎层命中反查、CST 画布、**片段→布局树+真实 id 命中索引门面**
      （`build_hitmap_from_fragment`）与 designer 取点接线均已交付——`MouseArea` 覆盖层 `@click` 局部坐标
      → `pick_path_at` 反查选中→刷新属性面板/对象树、`@mousemove` 悬停回报 tag+id；**仍待**选中框绘制高亮
      （需在重建预览区叠加边框，回归风险高，未盲改）；取点像素级对齐（视口尺寸/滚动偏移）交实机确认
      （B2 组件树面板 / B3 属性面板 / B5 布局直接操纵 / C3 实时预览运行模式 / D1 载体 /
      D2 工程视图 / D3 最小闭环 已交付归档，见上方指针与 RoadmapFinished）

**未完成（F 设备调试工作台余项，仅剩 F6）**

> 载体即 D1 约定的 workspace 成员 `huiyu-gui-designer`（纯桌面 bin，`app_main!` 入口，UI 全部自家 DSL：
> `huiyu-gui-designer/assets/ui/main.ui` + `view/workbench.rs`）。所有 adb 行为以 OPPO 真机 + AVD 实战
> 验证过的路径为准。首期打包目标固定 `huiyu-gui-example`。
>
> **F3 一键打包→安装→启动 / F4 截屏预览 / F5 独立窗口预览已全部交付（2026-10-30）并归档** →
> [RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)（含 AVD 真机取证与无头门禁明细）。

- [ ] F6 后续登记不展开：多工程切换、iOS 设备 tab（非 Mac 无 idevice 工具链，仅留位）、
      日志逐行级别染色（需每行 Label 碎片化渲染，待虚拟列表配套）、热重载监视路径修正
      （dev 下 hot_reload 以 cwd 相对路径监视 `designer/main.ui` 命不中，当前仅警告不影响功能）

**E 边界与后续（只登记不展开）**

- 主题 `Theme {}` 块编辑、动画时间轴（PropertyAnimation 曲线）、Scene3D 视口内 3D 编辑、
  设计器 Web 版、多窗口/多页工程向导——均标注后续，待 D3 闭环后另立批次评估。
- **设计区域（画布编辑面）对标 Qt Creator/Designer 的体验优化** 已单列为 **M20**（选中框/8 向把手、
  对齐分布、类型化属性面板、增量刷新、右键/键盘/撤销重做接线等），见下方 M20 章。

**建议交付序（未完成部分）**：编辑器主线 B3→B2→B5→C3→D1→D2→D3 与 F3→F4→F5 **已全部交付并归档**；
里程碑底线 D3 已达成。编辑器主线仅剩 B1 选中框高亮 + 各 GUI 项用户实机确认。

> 上述未完成项均为设计器 GUI 交互正确性，依本里程碑自带验收口径「交用户实机确认」。驱动它们的无损编辑引擎
> （A1/A2/A3/C1/B4/C2 + B1 命中反查索引 + designer CST 画布）已全部就绪并钉死门禁；不在无法实机验证时
> 盲改 designer 渲染主路径致回归。

**验收**：A 组以 diff-free 往返与一致性单测为准（无头可验）；B/C 组以设计器实机操作可用性为准
（交用户确认）；D3 全流程通过即里程碑最低验收线；F 组以真机（OPPO 无线 + AVD）双目标实操
可用性为准，F1/F2 单测进常驻门禁。E 组与 F6 不计入本期验收。

---

## M15 · 拖拽体系与类 IDEA 交互（P2）

> 触发来源：用户诉求（2026-10-26）——优化拖拽等交互，对齐 IntelliJ IDEA 的拖拽能力
> （标签页拖出分屏、项目树/列表行拖拽重排、组件箱拖入画布等）。
> **A/B/C 三组全部交付（2026-10-29，含原「本期仅登记」的 C3）** →
> [RoadmapFinished · M15](RoadmapFinished.md#m15--拖拽体系与类-idea-交互p2已交付)；
> **后续增强 B1副栏起拖 / B2 Tree 嵌套跨父级搬运 / B3 Table 拖列头改列序已交付（2026-10-30）**；
> **再后续增强 B1 拖出成独立顶层窗 / B3 后半 Table 行拖表头按列分组 / C2 项目树拖到编辑区四缘分屏
> （含分屏态随整树重建往返存活的框架修复）已交付（2026-10-31）**；
> 分层与钩子族全表见 ReadMe §6.11.9，用户指南见 `documents/drag_drop.md`。
> 与 M16 关系：Splitter 属指针跟随的「自理拖拽」，不是 DnD（源-落点）语义，二者解耦。

**待实机确认（交互类，确认后整章归档）**

- [~] 标签页：主条内拖动换页序 / 拖到内容区四缘拆副栏（左·右竖分、上·下横分）/ 副栏迷你标签条× 合回
      / 副栏页起拖换副栏页序与拖回主栏（B1 后续增强）
- [~] List/Tree/Table 行重排（插入线跟随、近缘自动滚动、松手回写模型且 resize 后序不弹回）
      / Tree 嵌套跨父级搬运（三分区 + 防成环，不回写）/ Table 拖列头改列序（可滚组内，不回写）
- [~] OS 文件拖入（`@drop` 携 `Vec<String>`）、四控件文字选区拖拽（同源移动 / 跨框复制 / Input 密文保护）
- [~] 设计器侧：组件箱拖入画布、项目树拖到编辑区标签条、rail 把手换边与改条带厚度

**已登记不做 / 未做**

> **B1 后续增强（副栏迷你标签条页起拖：`reorder_split_page`/`merge_split_back`）/ B2 一期（Tree 嵌套跨父级搬运
> `move_node` 三分区 + 防成环，不回写）/ B3 前半（Table 拖列头改列序，锁定列不参与，不回写）已交付
> （2026-10-30）并归档** → [RoadmapFinished · M15](RoadmapFinished.md#m15--拖拽体系与类-idea-交互p2已交付)；
> 详见各组件文档 `documents/{tab,tree,table}.md`。

- [x] 拖出标签页浮为独立顶层窗（B1 后续增强，2026-10-31 交付）：框架侧新增 `Tab::detach_page`（移出主栏页并
      回吐 `TabDynamicPage` 数据）+ `Tab::drag_detach_intent`（落点在内容区外=拆出，与 `drag_split_intent` 互补）
      两原语；设计器侧接线为标签右键菜单「拆出为独立窗口」→ `nav_context` 携文档路径 + `navigate_to_view("ui/detached_editor")`
      （`Window` 根 → 桌面多窗下 `CreateWindowForView` 新建真实系统顶层窗，与 F5 独立预览同源）。真机验证：拆出后
      出现第二顶层窗「Huiyu-gui-designer · 独立编辑窗口」，面包屑/语言芯片/行号/语法高亮/状态栏齐备。
      **触发口径说明**：框架 DnD 是**窗口内**语义（OS 拖放首期只进不出），指针拖出 OS 窗外的释放不回投 Tab `@drop`，
      故「拖到窗口外」手势不可靠触发——改以右键菜单为可靠入口（IDEA 同款 Move Tab to New Window），`drag_detach_intent`
      供仍可回投的落点带复用。独立窗自成一份文档态，与工作台共享 `current_code_text` 解耦（本期不做跨窗双向同步）。
- [x] Table 行拖到表头 = 按列分组（B3 后半，2026-10-31 交付）：见 `documents/{table,drag_drop}.md`。
- [x] 项目树「拖到编辑区四缘 = 分屏打开」（C2，2026-10-31 交付）：编辑区容器化后落点 Tab 拥有内容区，
      `drag_split_intent` 命中四缘分屏生效。**附带框架真 bug 修复**：分屏态此前不随整树重建存活
      （`data_pages_snapshot`/`restore_data_pages` 只往返 pages+selected、`set_pages_from_data` 清空 `split_pages`，
      故 `open_file→switch_mode`/resize/最大化触发的重建会把分屏抹平回主栏）——新增 `TabSplitState`
      （titles/vertical/selected/ratio）随快照携带、回注时按副栏标题重放 `move_tab_to_split`。真机验证分屏渲染 + 门禁
      `split_state_survives_tree_rebuild_roundtrip` 通过。
- 不做：OS 拖放首期只进不出（拖出到 OS 登记不做，Web/Android 未接该事件）；拖选区到非文本
  `drop-target` 仍交应用侧 `@drop` 消化；不做跨层吸附。**「拖出为独立浮窗」已改由右键菜单「拆出为独立窗口」
  交付（见上 B1），非以 OS 窗外拖拽手势触发**

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准（无头可验部分）；
B/C 组以设计器与示例工程实机操作可用性为准（交用户确认）；B1 完成即本里程碑核心验收线
（"类 IDEA 标签分屏"对外可用）。

---

## M17 · 应用层能力下沉（应归框架、却写在 designer/example 的代码）（P2）

> 触发来源：用户诉求（2026-10-26）——盘点「本该由框架（core/ui/graphics/common/build）实现、
> 却在应用工程里手写」的代码，登记下沉项。**L3–L8 已交付**（后台任务投递原语 / DPI 清单烘焙 /
> 语言与文件 IO 去重 / SDK-adb 定位链 / `Event::text()` / `nav_context` 带载荷导航）→
> [RoadmapFinished · M17](RoadmapFinished.md#m17--应用层能力下沉p2已交付部分)（含四屏重构与 L1/L2 的关系）。
> **L1/L2 已于 2026-10-31 随 M9 A1/A2/C1 底座落地同批拆除应用影子**（见下方两条对勾与交付注）。
> 判据（越界线）：能力与具体业务（设备调试、设计器交互编排）无关、任何宿主 app 都需要；
> 或框架已有权威源而应用侧只是复制/影子实现（双份维护必漂移）。
> **边界**：adb 子命令封装、`logcat` 行解析、设备轮询业务逻辑、画布增删改的交互编排等**属应用域**，
> 不下沉；本里程碑只收其中越界的通用件。L1/L2 与 **M9 A1/A2/C1** 是同一目标的两侧——M9 是「框架该长出」，
> L1/L2 是「应用已抢先手搓了影子实现、待框架落地后拆除」，合并推进不重复立项。

- [x] L1 `.ui` 有损序列化器 → 框架无损 AST + 序列化器（并轨 M9 A1/C1，2026-10-31 交付）：
      `huiyu-gui-designer/src/design.rs` 自造了一整套「结构树 ↔ `.ui` 文本」双向逻辑——
      `Prop`/`DesignNode` AST、`ser_props`/`ser_node`/`serialize_fragment` 序列化、
      `node_at_mut`/`flatten_tree`/`describe` 路径定位与展平。tokenizer/parser/AST 的权威家在
      `huiyu-gui-ui/src/tree/`，而应用侧序列化器写死单根 `VLayout` + 固定 4 空格缩进、
      不保留注释/属性顺序/源码位置（与 M9 A1「往返无损」硬目标冲突），本质是与未来框架 C1 序列化器
      **并行运转的第二套**——双份维护、必然漂移，且当前无法对真实 `.ui` 做 diff-free 往返。
      验收 = 框架侧 A1/C1 落地后 designer 删除本地 AST/序列化器改调框架门面；canvas 往返 diff-free
      测试进框架门禁
      **交付注**：`design.rs` 已删净有损影子（`Prop`/`DesignNode` AST、`ser_props`/`ser_node`/`serialize_fragment`、
      `node_at_mut`/`flatten_tree`/`describe`/`default_canvas`，均经 grep 核无外部调用者）；拖入模板改由框架 CST
      渲染（`UiNode::set_attr_raw` + `to_styled`，见 `design.rs::template_text_in_layout`），不再有第二套序列化器。
      canvas 往返 diff-free 由框架常驻门禁 `huiyu-gui-ui::tree::ast::tests::diff_free_ac_corpus_all` + `edit` 往返测覆盖；
      designer 侧新增 `container_template_seeds_children_and_roundtrips`（模板 `to_styled` 写回幂等）钉住门面接线。
- [x] L2 组件元数据目录（属性表/默认模板/事件）→ 框架 catalog（并轨 M9 A2，2026-10-31 交付）：
      `design.rs` 的 `PALETTE`（9 条手写清单）+ `make_template`（逐 tag 硬编码默认属性，如 Button 的
      `width:120px`/`background-color:#0a7fd4`）复制了框架 `create_widget` 工厂臂才拥有的「组件能有哪些
      属性、默认值几何、发什么事件」知识。框架组件/属性增减时应用清单不随之同步 → 工具箱与真实能力脱节。
      应由框架 catalog（M9 A2，源=`create_widget` 臂 + `EventType::from_str`，声明宏集中登记 + 一致性单测）
      派生工具箱、默认模板与属性面板选项，落实「零手工同步」。
      验收 = designer 工具箱/模板/属性面板全部读 catalog，仓内不再有手写 `PALETTE`/`make_template`；
      catalog 与工厂臂一致性单测常驻门禁
      **交付注**：catalog 新增 `TOOLBOX`（tag→中文显示名，按类别排列）与 `TEMPLATES`（tag→默认属性 +
      示例子件，`TemplateSpec`/`TemplateChild`）两张权威表 + 门面 `toolbox()`/`template()`；designer 手写
      `PALETTE`/`make_template` 已删，`palette_items` 从 `catalog::toolbox` 派生、模板默认属性经 `catalog::template`
      取。属性面板 `build_prop_rows` 早先已读 catalog。新增常驻门禁⑨–⑫（工具箱项均可构造主名 / 均有可见模板 /
      模板表 tag 均登记 / 显示名含 tag 本体），core catalog 门禁由 8 项增至 12 项（全量 304 测绿）。

**建议交付序**：L1/L2 随 M9 A1/A2/C1 主体落地时顺带拆除应用影子实现（不单列排期）。
`design.rs` 依此**留在应用侧**（曾核实「原样搬入 core」不可行：`#[derive(FieldAccessor)]` 展开体引用
`::huiyu_gui::` 门面全路径，在 core 内部无该作用域必编译失败，且该有损序列化器本应被 A1/C1 **替换**而非移植）。

**验收**：L1/L2 以「应用侧删除越界实现 + 框架侧对应门面落地 + 原功能回归全绿」为准，
复用 M9 的 diff-free 与 catalog 一致性门禁。

---

## M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）——已关闭

> A 组（多例 D1/D2/D3）+ B 组（角落停靠 E1/E2）+ C 组（overlay F1 命中优先通道 / F2 事件双轨 /
> F3 拦截-穿透粒度）**全部交付**——C 组于 2026-10-31 交付，打破贯穿布局/事件的「矩形不相交」前提；
> 无头门禁 6 项进常驻（core 304 → 310 测绿），实机可用性按 Roadmap 口径交用户确认。完整记录归档于
> [RoadmapFinished · M18](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)；使用文档见
> ReadMe §3.8（已按双轨口径改写）。

---

## M19 · macOS 高分屏渲染性能（P1）

> 触发来源：用户诉求 + 实测数据（2026-10-27）——release 版 example 在 macOS 运行**卡**，Windows 不卡。
> **已交付：N1（wgpu A/B 一边倒）+ N4 `render_scale`（mac 默认配置主线）+ T3①–⑥（渐变直填 / 免遮罩裁几何 /
> 文本两趟化 / 行带并行）**，实测与踩坑记录归档 →
> [RoadmapFinished · M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)。
> **桌面临界数字**：1.0 档首帧 present 125.9ms → 33.3ms（T3④ 后），稳态 17~25ms；T3⑥ 行带并行首帧再 −16%、
> 临界路径 8.3~11.1ms（feature `hy-par-raster` 默认关）。平台策略已拍板：桌面**恒 tiny-skia 软路径**，
> `wgpu` 保持 opt-in（Cargo feature 无法只切 mac）。

**未完成**

- [~] N2 光栅并行化评估 / N3 macOS 提交路径优化：**按 N1 达标降级为登记不做**——GPU 路径下光栅不再在 CPU；
  自研 `PresentSurface` 的收益上限只是「软路径少上传」，改变不了 4× 像素光栅的大头。
  若未来出现 wgpu 不可用环境（软件设备/受限 WebView）再重启 N2
- [ ] N5 按下方「现场判定三步」完成一次现场取证（需用户侧复现窗口），据栈定位归因并登记修复项
- [ ] T3⑦ 移动端并行 P2：先补 `present_rgba`（Android）/ `replaceRegion`（iOS）分段计时（**需真机**），
      raster 占比 ≥ 60% 才启用；Android 另需 worker 线程 `setpriority` + 线程数压到 2
- [ ] T3⑧ 削减每带固定开销（T3⑥ 的后续项）：各带合计随带数上升（2 带 19.1 → 4 带 28.6ms），
      主因是每带一套 `ClipMaskCache`（同一裁剪形状在 N 条带各建一次遮罩）与 `paint_for` 重建。
      候选：遮罩按「裁剪窗 ∩ 带行范围」预建后只读共享、渐变 LUT 提到带外共享
- [ ] 已登记缺口（两条，均为**预先失败**、与并行改动无关）：①`huiyu-gui-render-tiny-skia` 的
      `text_style_tests::italic_request_survives_font_db_without_italic_face` 读
      `<crate>/../assets/fonts/msyh.ttc`（实际字体在 `huiyu-gui-example/assets/fonts/`）；
      ②`huiyu-gui-core` 的 `audio_host::tests::decode_oceans_aac_full_length` 读
      `oceans.mp4`（位于 `huiyu-gui-example/assets/video/`）。两者都需改成按 crate 定位资源
- [ ] 顺手修：`huiyu-gui-build/src/main.rs` 的 `if rel == "gradlew"`（`rel: &&str`）在 unix 下
      `cargo check --all-targets` 编译不过（Windows 因 `#[cfg(unix)]` 未暴露），需改 `*rel`

**伴随登记（2026-10-28）· mac 偶发「运行不出窗口」（进程存活，N5 的取证对象）**

触发来源 = 用户诉求（终端 `cargo run --release` 软路径，**经常**出现、进程一直活着但屏幕无窗；
自动化连跑 5/5 未复现）。三个源码嫌疑（按现场表现三分）：

1. **`resumed` 主线程 block_on 链死锁**（嫌疑最大，与「进程活着没窗口」吻合）：主线程在事件循环回调内连续
   block_on（`load_ui` 注册视图 → 逐窗 `register_view_with_components*` → `build_view_content_with_persistent_inset`
   → `windows` 写锁插入表），若 UI 循环线程某条消息处理中持全局注册表锁并 await 一个只有主线程 `user_event`
   才能兑现的回投（proxy 事件在 resumed 返回前无法派发），即成环——窗口创建与 `set_visible(true)` 都排在链后，
   永不出窗；
2. **窗口已绘制但未浮上来**：`set_visible(true)` 已执行、present 已提交，但 OS 层窗口未成为前台可见
   （winit 0.30.13 已有 activateIgnoringOtherApps，理论不该，需现场排除）；
3. **（仅 wgpu 形态）GPU 初始化 panic 即退**：`window_parts.rs` 四处 `expect`（adapter/device/format）时序在
   `create_window` 之后、`set_visible(true)` 之前，失败即「进程秒退 + 屏幕零痕迹」——用户现场为「进程活着」，
   本条与该现象不符，仅在建 wgpu 版时留意。

**现场判定三步**（下次不出窗口时执行，日志尾线即分诊器）：
① `tail -30` 运行日志——停在 `=== Creating window ===`/`Calculating layout` 之前 → 嫌疑 1；
出现 `present cost` 却无窗 → 嫌疑 2；
② `P=$(pgrep -f huiyu-gui-example); sample $P 3 -mayDie > /tmp/hy_stuck.txt`——主线程栈若停在
`block_on`/`futex_wait`（tokio 锁等待）即坐实嫌疑 1 并给出持锁环；
③ cmd+tab / Dock 确认窗口是否其实存在（区分嫌疑 2）。
取证后再定修复方案（候选：注册/构建链挪出主线程回调、或锁序审计 + 超时告警），先取证不动手。

**T3⑦ 的实施依据：跨平台行带并行方案（2026-10-28 登记，桌面 P1 已按此交付）**

**事实：除 Web 默认（GPU）外，四端光栅都是「tiny-skia 单线程、整窗一次跑完」。**

| 平台 | 默认光栅后端 | `render_scale` 上采样 | 并行可行性 | 已知数据 |
|---|---|---|---|---|
| 桌面 mac/win/linux | tiny-skia CPU（平台策略已拍板恒软路径） | ✅ `render_to_buffer` 已上采样 | ✅ 直接可用 | **已实测**：1.0 档 raster 占 present 75~85% |
| 桌面 `--features wgpu` | `WgpuRender` GPU | ❌ 回退缩小呈现面 | ❌ 光栅在 GPU，无意义 | — |
| Android | tiny-skia CPU + `AndroidSurface`（`present_rgba` 零拷贝） | ❌ 未接（不走 `render_to_buffer`） | ✅ | 待实测；无 copy 段 ⇒ raster 占比更高 |
| iOS | tiny-skia CPU + `MetalSurface`（`render_to_buffer` + 整幅 `replaceRegion`） | ✅ 同上采样路径 | ✅ | 待实测；整幅 `replaceRegion` 是固定税 |
| Web（默认） | `WgpuRender`（WebGPU） | — | ❌ | — |
| Web（soft 回退） | tiny-skia CPU + `WebCanvasSurface`（零拷贝） | ❌ 未接 | ⚠️ 需 `SharedArrayBuffer`（COOP/COEP） | 多数宿主拿不到 |

⚠ **并行后瓶颈会转移，必须与「零拷贝呈现面」配套**：0.5 档实测 present 42.1ms 里 raster 只占 10~12ms，
`submit`（CA 事务提交）23ms 才是大头 ⇒ **0.5 档并行几乎无收益**，只在 1.0 档（raster 占 85%）成立；
移动端走 `present_rgba` 零拷贝、无此税，收益比率天然更好。

**架构：只能按「行带」并行，不能按图元并行。**
- 按图元并行会破坏 z-order（重叠图元必须串行合成）。
- 正确做法：把脏区 bbox 的 **y 范围切成 N 个连续带**，每带独立 pixmap（`w × band_h`）+ 独立坐标平移，
  **带内严格按原绘制顺序重放全部图元**；带与带像素不相交 ⇒ 语义与串行完全等价；收尾 N 个带 memcpy
  回主 pixmap 对应行段。
- **切带必须负载均衡，不能等分**：等分会把重图元全挤进一个带。光栅前用「图元包围盒面积 × 类型权重」
  算一张**行负担直方图**，在累计和上切 N 段——既保证 y 连续（像素不重叠），又均衡负载。带数取
  `核数 × 2~3`，带高对齐 32/64 行的倍数。（落地时简化为按核数均分 + 三道门控，见归档 T3⑥。）

**必须改动的耦合点（成本的真实来源）**

| 耦合点 | 现状 | 需要做的 |
|---|---|---|
| `ClipMaskCache` | mask 与 pixmap 同尺寸（全屏 2MB+） | 每带一套 `w × band_h` mask 缓存，`clear_mask_region` 记账随带 |
| 文本 blit | 直接 `pixmap.data_mut()` 手写混合 | 目标改带 pixmap；shaping 与字形栅格**留在单线程预生成**，并行只做 blit（**两趟法**） |
| 图元坐标 | 绝对坐标 | `draw_*` 入口注入 `y_off = -band_y`，越界由 tiny-skia 按带尺寸自动裁 |
| `save_background` / `restore_background` | 全幅 clone / 回拷 | 保持串行，不参与并行 |
| `blit_scroll` | 已默认关闭（拖影） | 不用管 |

> **两趟法是成败关键**：cosmic-text shaping + swash 栅格是**有锁的共享状态**，让 N 个线程直接进去抢锁，
> 收益会被锁竞争吃光甚至变负。顺序必须是「单线程 shaping → 字形位图入缓存 → 再并行 blit」（T3⑤ 已交付）。

**门控（不做门控反而会掉帧）**：脏区面积 < 0.5M px 或图元数 < 12 → 走单线程原路径，零回归（落地取
「图元数 < 24 或带高 < 96px 或核数 < 2」三条）。feature `hy-par-raster` 默认关；`HYGUI_PAR_RASTER=0`
一键回退（A/B 用）、`HYGUI_PAR_RASTER_BANDS=<n>` 覆盖带数；默认带数取 `available_parallelism()`（逻辑核，上限 8）
——实测超订反而更好（4 带临界路径 8.3ms < 3 带 10.5ms < 2 带 11.5ms）。

**平台差异处理**

| 平台 | 额外要做 |
|---|---|
| 桌面 | 无（直接收益，已交付 T3⑥） |
| Android | worker 线程 `setpriority`（ART/JIT 与后台线程会被降权，不设则小核上跑不动）；**默认线程数压到 2** 避免大核全开触发热节流；只在 `render_scale ≥ 1.0` 的大帧启用 |
| iOS | 无特殊；但优先级低于并行——先解决整幅 `replaceRegion` 的固定税更划算 |
| Web-soft | 需 `wasm-bindgen-rayon` + `SharedArrayBuffer` + COOP/COEP 响应头，多数宿主不满足 ⇒ **默认不做，仅留 feature 门** |
| wgpu 路径 | 不做（光栅在 GPU） |

**阶段**：P0（巨兽定位 / 文本两趟化 / 零拷贝呈现面）与 P1（桌面行带并行）已交付；**剩 P2（Android/iOS）= T3⑦**，
P3（Web-soft）仅登记不排期。**顺序结论（已被数据三次证实）**：先 P0 单点、再并行——每完成一个 P0 单点，
并行的账面收益就再薄一层；「0.5 档 `render_scale` + P0 单点」的组合收益远大于并行。

**验收**：N5 以现场主线程栈定位出根因为准（取证后再定修复方案，不先动手）；T3⑦ 需真机实测
（raster 占比 ≥ 60% 才开）；T3⑧ 以「各带合计随带数上升」的斜率下降为准（不比墙钟，避免机型差异）。
N2/N3 已降级登记不做，不再单独验收。

> 源码锚点：`present cost` 计时、呈现表面选择（`create_window_parts`/`SoftbufferSurface`）与 `render_scale`
> 封顶见 `huiyu-gui-core/src/window/window.rs`；软渲光栅 + 脏区拷贝 + 行带并行见
> `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`（`render_to_buffer`/`warm_text_snapshot`/`band_y0`）；
> softbuffer 后端差异见 `~/.cargo/.../softbuffer-0.4.8/src/backends/{cg.rs, win32.rs}`；桌面建窗装配见
> `huiyu-gui-platform-desktop/src/handler.rs`（`render_scale: 1.0` 两处硬编码）。

---

## M20 · 设计区域对标 Qt Creator / Qt Designer 的体验优化（P2）

> 触发来源：用户诉求（2026-10-30）——「总感觉目前的设计区域不太合理」，要求对标 Qt Creator/Qt Designer 的
> 表单编辑器（widget 编辑面）列一份**可验收**的体验优化计划。本章**只聚焦设计器中间的「画布编辑面」及其
> 选中/直接操纵/属性交互**。无损引擎（A1）、catalog（A2）、序列化（C1）、命中反查（B1）、命令栈（B4）
> 等底座均已在 M9 交付，本章是其**消费方**，不重复立项、不改这些底座的对外契约。

**现状 vs Qt Designer/Creator**（源码为准，2026-10-30 核实）

| 能力维度 | Qt Designer / Creator 表单编辑器 | huiyu 设计区域现状 | 结论 |
|---|---|---|---|
| 选中可视化 | 点击即画**选中框 + 8 向操纵柄**；框选 marquee 多选；Tab 循环选下一件 | 仅状态栏文字回报 tag/path，**无任何选中框/把手**（B1 高亮此前因回归风险被显式搁置） | 缺 |
| 直接改尺寸 | 8 个把手任意边/角拖动 | 仅**右下角 1 个**把手改 w/h（`on_canvas_press` 的 `near_corner`） | 缺 |
| 对齐/分布工具 | 左/中/右对齐、等距、同宽同高、adjust layout | 无 | 缺 |
| 布局容器承载 | 应用 H/V/Grid/Form 布局、spacer、margin 可视化 | 顺序布局子件「拖动=重排」，无 spacer/margin 可视化，自由摆放仅对 FloatLayout 生效 | 部分 |
| 属性编辑器 | 按类别/名称分组，**类型化编辑器**（枚举下拉、颜色选择器、字体对话框、int spinbox、bool 勾选） | 右侧固定 13 行 `Input` 文本框，颜色/字号/边框一律手打字符串 | 缺 |
| 画布右键 & 键盘 | 右键(提升/降级/tab 序/删除)、Delete、Ctrl+Z/Y、Ctrl+C/V/D | **画布无右键**；`main.ui` 的 `ContextMenu` 只服务 editor_tabs；`undo_edit`/`redo_edit` 有回调但**未接任何按钮/快捷键 = GUI 不可达**；无键盘删除 | 缺 |
| 设计期/预览期 | 设计期控件不响应交互，Form>Preview 才活；增量重绘 | 编辑即 `rebuild_design` **全量**重序列化+重排+重绘；`run_mode` 才禁覆盖层放行交互 | 缺增量 |
| 信号/槽可视化 | 专用编辑模式在表单上画连接线 | 仅「信号与槽」FloatLayout 表单下拉候选 | 部分 |
| 组件库检索 | 可搜索/分组/收藏 | `搜索控件` Input **无 `@change`/`@input` 绑定 = 空转** | 缺 |

**优化项（按「性价比 + 回归风险」分三档，每条均可验收）**

_P0 低风险速赢（先消解「不合理」的直观感受）_

- [x] T1 撤销/重做接进 GUI：把已有 `undo_edit`/`redo_edit` 回调挂到工具条按钮（`↶`/`↷` 图标）与
      `Ctrl+Z`/`Ctrl+Y`（走框架全局快捷键 `register_global_shortcut`/`@globalkeydown`）。
      验收 = 编辑后按 Ctrl+Z 回退、Ctrl+Y 前进，工具条按钮同步可点，状态栏回报。
      **已交付（2026-10-30）**：工具条头两格为 `undo.png`/`redo.png` 图标按钮 + 透明 `Tooltip` 气泡；点亮态不造新机制
      ——底色 `{{undo_bg}}`/`{{redo_bg}}` 与气泡文案 `{{undo_text}}`/`{{redo_text}}` 由 `rebuild_design` 按
      `canvas.can_undo()/can_redo()` 统一同步（无历史=压暗 +「暂无可撤销的操作」）。键盘入口与 T2 合用根容器
      `@globalkeydown: "on_designer_key"`（声明在 `assets/ui/designer.ui` 的视图根，故只命中设计器视图）。菜单「画布」同项。
      门禁 `history_button_states_reflect_stack`。
- [x] T2 画布键盘操作：`Delete` 删选中（复用 `delete_selected`）、`Esc` 取消选中、`Tab`/`Shift+Tab` 在
      命中表内循环选中下一/上一件。验收 = 四键行为正确、不触碰无损引擎。
      **已交付（2026-10-30）**：`on_designer_key` 按框架 `combo_key_label` 口径分派（前缀 Ctrl+Shift+Alt+、字母小写），
      文本框获焦时四键让位（`text_input_focused` 守卫，否则删字/抢 Tab）；循环选中落在纯函数 `cycle_select`
      （到端回绕、从首/末件起步）+ `collect_tree_ids`（对象树深度优先、跳过空 id）。门禁
      `cycle_wraps_and_numbers_from_one`/`cycle_select_wraps_and_starts_from_edges`/`collect_tree_ids_is_depth_first_and_skips_empty_id`。
- [x] T3 画布右键上下文菜单：在 `canvas_pick` 命中点弹 `ContextMenu`（复制/粘贴/删除/上移下移层序/
      「在布局中包裹」）。验收 = 菜单项各接真实 `canvas` 操作且可撤销。
      **已交付（2026-10-30）**：`canvas_pick` 挂 `@contextmenu: "on_canvas_context"`（`accepted-buttons: "left"` 只约束
      按下/点击信号，右键恒经 `@contextmenu` 派发），先按 B1 内核取点选中（点空白则清选中，使「粘贴到此处」落到画布根），
      再 `show_context_menu("canvas_ctx", wx, wy)` 弹声明式菜单（`assets/ui/designer.ui`）；`@select` 按 label 分发到与
      工具条/键盘**同一批** `do_copy`/`do_paste`/`do_delete_selected`/`do_nudge`/`do_wrap` 动作体（不分叉语义、不新增纯函数）。
      运行预览态不抢右键菜单。粘贴走 `canvas.paste_after`、剪贴板为视图内 `clipboard: String`（**跨视图/跨系统剪贴板本期不做**）。
- [x] T4 组件库检索生效：`搜索控件` Input 接 `@input` 按关键字过滤 `{{palette}}`（大小写不敏感、子串匹配）。
      验收 = 输入即时筛掉不匹配项、清空复原（过滤纯函数进 designer 门禁）。
      **已交付（2026-10-30）**：过滤纯函数 `palette_matching`（显示名或标签命中、保持源表序）；事件文本**只存进
      `palette_query` 不绑回 `value`**——绑了会在每次回调后把旧文本推回输入框、盖掉用户刚敲的字符并把光标顶到末尾。
      只改 `self.palette`（List.data），不碰 `design::PALETTE` 源表、不入撤销栈。门禁 `palette_filter_matches_label_and_tag_and_keeps_source_order`。

_P1 选中可视化与直接操纵（对标 Designer 编辑面核心，走 Overlay 层规避回归）_

- [x] S1 选中框 + 8 向把手：把选中节点边框与四角四边中点把手经 **Overlay 层**（`register_overlay`，
      与 Tooltip/Dialog 同机制）绘制在 `preview_slot` 之上，`selected_path`/`rebuild` 变更时重注册——
      **不改预览渲染主路径**（正是此前搁置 B1 高亮的回归痛点所在）。把手命中优先于主体拖动：
      将 `on_canvas_press` 的 `near_corner` 判定从「右下角 1 点」扩为「8 个把手矩形」，`on_canvas_drag`
      按把手方向改对应 x/y/w/h。验收 = 点选任意组件出现边框与 8 把手、拖把手从正确边缩放、点空白取消、
      缩放走 B4 可撤销且 rebuild 后把手位置不漂移。
      **已交付（2026-10-30）**：装饰型 Overlay（`bounds=(-1,-1,0,0)` → core `is_decorative_overlay_bounds`：永远盖在
      兄弟节点之上、但**不吞点击也不截 hover/mousedrag**），条目 `DECO_SOURCE_ID = u64::MAX-1` 按 id 去重故表里恒一条。
      两个关键口径：① **每次都重注册而非 `mark_overlay_dirty`**——`overlay_changed` 走 app.rs「恢复背景 + 渲染脏件 +
      快照 + 叠 Overlay」的完整合成分支，而只置 `overlay_dirty` 会排在「基础层脏」之前的轻量分支里同帧跳过刚改的预览件
      （实机表现为「拖完组件预览不更新」）；② 几何一律取**缩放后**片段（`node_bounds`/`pick_geometry_at`），纯函数
      `decoration_geometry` 负责叠上覆盖层窗口原点 + 预览插槽滚动偏移并按视口裁剪（Overlay 画的是窗口坐标）。
      把手命中由纯函数 `handle_hit` 撑住（角优先于边）；非主选只画框不画把手（拖把手只服务单件，批量拖拽未立项）；
      运行预览态/未选中返回空表即注销。门禁 `handle_hit_covers_eight_directions_and_prefers_corners`/
      `decoration_geometry_maps_scroll_and_clips_viewport` + core `decorative_overlay_tests::zero_area_overlay_does_not_block_base_layer`。
- [x] S2 框选与多选（marquee）：编辑态在 `canvas_pick` 空白处按下拖出橡皮筋，释放时选中矩形相交的
      **同父兄弟**，属性面板对多件同字段显示「(多选)」占位、编辑即批量 `set_attr`。验收 = 框选 ≥2 件、
      批量改属性一次生效可撤销（与顺序布局重排语义冲突，故限定「同父兄弟」范围内多选）。
      **已交付（2026-10-30）**：空白处识别靠 `hit_select` 只在命中**已登记 widget id** 时才返 Some（只命中未登记包裹层 = None）；
      橡皮筋为第二个装饰型 Overlay（`MARQUEE_SOURCE_ID`，宽或高 <1px 即注销——松手擦掉橡皮筋就靠这一次）。
      成组纯函数 `marquee_select`（入参 = 「父路径→直接子件渲染矩形」分组表，由 `sibling_groups` 按**前序**展开，
      平局偏容器整体）+ `norm_rect`；展开与同父闸门另落在 `marquee_paths`/`same_parent`。选中集为「主选 + 同父 `selected_extra`」，
      `selection_set()` 两道过滤（同父 + 仍存在）使「单选把多选组带散」不必在每个入口各清一遍。多件同字段分歧时面板显
      「(多选)」占位，编辑走 `set_attr_many`（**同值不入栈**的空转守卫是硬要求）。本期修掉一处真实缺陷：原先
      `on_canvas_drag` 开头的「选中存在性」守卫会挡死「未选中时从空白起橡皮筋」这一最常见用法，已将 marquee 分支
      提到该守卫之前并自带 return。批量改属性受 B4 限制= **N 条 SetAttr、Ctrl+Z 需按 N 下**（复合命令未立项，已登记顺延）。
      门禁 `marquee_geometry_normalizes_and_groups_by_parent`/`set_attr_many_batches_only_changed_nodes`（canvas）+
      `multi_display_collapses_divergent_values`/`marquee_paths_expand_and_same_parent_gates_group`（视图）。
- [x] S3 对齐/分布工具：选中 ≥2 件时工具条出现左/水平居中/右、等距、同宽同高按钮，把 x/y/w/h 收敛到
      共同基准（受 `grid_on` 吸附）。验收 = 每种对齐结果可预期，坐标计算为纯函数进单测门禁。
      **已交付（2026-10-30）**：纯几何全在 canvas 侧——`AlignKind`{Left/HCenter/Right/Top/VCenter/Bottom} +
      `Axis`{Horizontal/Vertical} + `bounding_box`/`snap_place`/`align_rects`/`distribute_rects`/`unify_size_rects`，
      写回走批量 `set_rect_many(items, with_pos)`（按 `attr_px` **数值**比对，已在基准线的件零入栈）。四个取舍：
      ① 对齐基准取**整组包围盒**（结果与点选顺序无关，可预期性优先），而同宽/同高基准取**主选件**（界面看得见尺子是谁）；
      ② 等距分布两端件**钉死不吸**（否则整组平移/末件脱离原终点），先按空间位置排序、输出与入参下标同序；
      ③ 只吸**被改动的那个轴**，另一轴逐字不动（网格不应把对齐过的 y 也拖动）；
      ④ `apply_geometry` 三闸门：不足两件／`need_free` 但受顺序布局管理（如实回报、**不碰文档**）／算完全没变。
      入口共两个：工具条一排六钮（左/水平居中/右/横向等距/等宽/等高，靠 `enabled: {{align_enabled}}` 置灰，
      沿用 T1 的按态同步口径；框架 Button `is_disabled` 自绘禁用态且不派发）与菜单「对齐」十项全量（菜单项无禁用态，
      由 `apply_geometry` 兜住）。垂直向四动作未进工具条：横向空间不够（已登记顺延）。门禁 `align_rects_uses_bbox_and_snaps_only_the_moved_axis`/
      `distribute_rects_equalizes_gaps_without_touching_extremes`/`unify_size_rects_uses_primary_and_keeps_positions`/
      `set_rect_many_batches_geometry_counting_only_changed`（canvas）+ `s3_align_actions_are_wired_on_both_dsl_and_view_side`（视图，
      钉住十个动作在 DSL 与视图两侧都接得上，漏一侧只会运行期刷 `Unhandled callback`、编译不响）。

_P2 编辑面结构与刷新模型（较大，需与 M9 底座协同）_

- [ ] R1 属性面板类型化 + 分组：右侧从固定 13 行文本框改为**读 catalog（A2）派生**的分组表单，按属性类型
      选编辑器：枚举→下拉、颜色→`ColorPicker`、bool→`Switch`、数值(带单位)→数字框、字体→字体选择，
      与「零手工同步」哲学一致（组件/属性增减面板自动跟随）。验收 = 面板项由 catalog 生成、新增组件属性
      无需改 designer 代码即出现在面板（一致性测试钉住）
- [ ] R2 增量刷新取代全量 rebuild：`on_canvas_drag`/属性编辑期间**只叠一层几何预览矩形/重排受影响子树**，
      松手/失焦才整树重建，消除拖动逐帧全量重序列化+重排的卡顿与输入框失焦。验收 = 拖动帧内不做
      `update_region` 全量重建（以日志/计时取证），松手后与全量结果一致
- [ ] R3 布局容器可视承载：容器编辑态显示 content rect/margin 边界与 **spacer** 落点（对标 Designer 布局编辑），
      「拖到容器内某位置」在顺序布局下映射为**插入位序**而非仅末尾追加。验收 = 容器编辑态画出内边距框、
      spacer 可插入并序列化回 DSL（`space`/占位件）
- [ ] R4 设计期/预览期语义澄清：把 `run_mode` 的「编辑态拦截 / 运行态放行」做成工具条显式开关并配气泡说明
      （按钮已图标化），设计期选中/把手与运行期真实交互态互斥清晰。验收 = 两态切换可辨、互不串扰

**建议交付序**：T1→T2→T3→T4（速赢）→ S1→S2→S3（编辑面核心）→ R1→R2→R3→R4（结构改造）。
S1 是关键且风险可控的一环：务必用 Overlay 绘制、复用 B1 命中反查，不动预览渲染路径。

> 进度（2026-10-30）：**T1–T4 + S1–S3 已全部交付**（严格按上述序施工，每步复跑全量门禁）。
> 常驻门禁现**designer 94 / core 273 / ui 64 / common 2 全绿**，含 canvas diff-free
> （`d3_full_flow_roundtrip_is_lossless`）与 core 装饰层回归（`zero_area_overlay_does_not_block_base_layer`）；
> designer crate 自身零告警（仅剩与本工作无关的 `render-tiny-skia::record_bucket is never used`）。
> **R1–R4 本期不动**（属结构改造，用户指令「需确认先按推荐、更深优化放 roadmap 下次进行」）；M21 E1–E11 同样未动。

**本期顺延（下次施工；均为施工时现身的取舍点，非新需求）**：
- **B4 复合命令**（一次撤销吃掉整批）：S2 批量改属性与 S3 批量落位现各写 N 条 `SetAttr`，Ctrl+Z 需按 N 下
  （已在状态栏如实回报件数）；空转守卫（同值不入栈）已把「按 N 下」压到「按实际改动件数下」，不致默默吃掉整组。
- **跨视图/跨系统剪贴板**：T3 的 `clipboard` 是视图内 `String`，切视图即失效；接系统剪贴板需平台层能力下沉。
- **多选批量拖拽**：把手只随主选（多选下画 8×N 个把手会让人误以为能一把拖齐），整体拖动未实现。
- **对齐工具条窄窗排布**：垂直向四动作（顶/垂直居中/底/纵向等距）只进菜单「对齐」——工具条那一排六钮已
  接近宽度上限，窗口过窄时会挤压（现靠 `min-width: 1020px` 兜住）。
- **R1–R4 全组**（属性面板类型化 / 增量刷新 / 布局容器可视承载 / 设计期预览期语义）与 **M21 E1–E11**。

**边界与不做（本期只登记）**：主题块编辑、动画时间轴、Scene3D 视口内 3D 编辑、信号/槽「表单上画连线」的
可视化编辑模式（现 FloatLayout 表单已够 MVP）——均待 R 组完成后另立批次，与 M9「E 边界」一致。

**验收**：P0 四条与 S3 以行为可见 + 纯函数单测（对齐计算、palette 过滤）进 designer 常驻门禁为准——
**已全部进门禁**（T1 按态、T2 循环选中、T4 过滤、S1 把手命中与坐标换算、S2 几何归一/分组/批量空转守卫、
S3 六种对齐+等距+同宽高与批量落位，另含一条钉 DSL↔视图两侧接线的防静默测）；
T1/T2/T3/T4 + S1/S2/S3 与 R 组属设计器 GUI 交互正确性，依 M9 口径**交用户实机确认**（待确清单：
Ctrl+Z/Y 与工具条点亮、四键、右键菜单五项、搜索框即时过滤、选中框+8 把手跟手与不漂移、
橡皮筋跟手/框选成组/(多选) 回显/点空白取消、对齐六向与等距结果及顺序布局下的无效回报）。
全程不得破坏 D3 往返无损底线（每条改动复跑 `huiyu-gui-designer` 全量测试 + canvas diff-free 门禁）。

> 源码锚点：画布编辑面结构见 `huiyu-gui-designer/assets/ui/pages/designer.ui` 中列（工具条 + `preview_slot`
> ScrollView + `canvas_pick` MouseArea 覆盖层）；交互内核见 `src/view/designer.rs` 的 `on_canvas_pick/hover/`
> `press/drag/release`、`pick_path_at`、`node_bounds`/`canvas_viewport`、`rebuild_design`、`reorder_target`；
> 选中框/把手 overlay 复用 core `register_overlay`（`widget_trait.rs` overlay 注册路径，与底层 Tooltip hover
> 改造同源）；undo/redo 与命令栈见 `huiyu-gui-ui/src/tree/edit.rs`（`canvas.undo/redo`）。

---

## M21 · 编辑器界面对标 IntelliJ IDEA 的体验优化（P2）

> 触发来源：用户诉求（2026-10-30）——「编辑器界面感觉也不太合理」，要求对标 IntelliJ IDEA 的代码编辑器
> （编辑器 + 标签 + 工具窗 + 面包屑/状态栏外壳）列一份**可验收**的体验优化计划。本章**只聚焦工作台
> `ui/main` 中部「代码编辑面」及其文档模型 / 停靠 / 导航 / 状态反馈**。语法高亮底座（`Code` 组件）、
> 无损引擎（M9 A1/C1）、拖拽分屏（M15）、分隔条（M16 Splitter）均已交付，本章是其**消费方**，不重复立项、
> 不改这些底座的对外契约。与 M20 互补：M20 管「画布所见即所得编辑面」，M21 管「源码文本编辑面」。

**现状 vs IntelliJ IDEA**（源码为准，2026-10-30 核实）

| 能力维度 | IntelliJ IDEA 编辑器 | huiyu 编辑器界面现状 | 结论 |
|---|---|---|---|
| 多文件编辑模型 | 每标签**独立编辑器实例**（各自光标/滚动/撤销栈/折叠态），同文件可分屏 | **单个共享 `Code`** 绑 `{{current_code_text}}`，`editor_tabs` 只是 34px 切换条；切标签即换全文、**无每标签光标/滚动/撤销态**，同文件不可分屏 | 缺 |
| 查找/替换 | `Ctrl+F/R` 工具条、正则、大小写、全词、范围、替换全部 | `Code` **无任何查找/替换** | 缺 |
| 编辑撤销 | 无限 undo/redo 栈、按操作粒度 | `Code` **无 undo/redo 栈**（键入/粘贴不可 `Ctrl+Z`）；`main.ui` 的 `on_menu_undo/redo` 只服务画布、不服务代码文本 | 缺 |
| 代码折叠 | 花括号/块折叠、折叠树、自动折叠 import | 无 | 缺 |
| 当前行/括号/选区 | 括号匹配高亮、缩进参考线、选区色可配 | 仅当前行高亮（色**硬编码**）；无括号匹配/参考线；`current-line-color`/`selection-color` 是 `pub` 字段但工厂臂与 `set_attr` **都不读**（DSL 写了被忽略） | 部分 |
| 语法语言覆盖 | 数十种 | 仅 `rust/ui/toml/plain`，其余**静默退化 plain** | 缺 |
| 导航 | 可点面包屑分段 + 成员下拉、Go to Symbol、命令面板（`Ctrl+Shift+A`） | 面包屑=**静态路径 Label**；「搜索命令… Ctrl+K」=**静态装饰 Label 不响应**；无 goto symbol/命令面板 | 缺 |
| 工具窗停靠 | 左/右/底 dockable tool window，条带折叠、拖动改尺寸、悬浮出窗 | 左栏固定 240px `VLayout` 纵向堆叠（工程树+大纲+属性+引用）、底栏固定 240px；**未用 Splitter** 调尺寸/折叠（M16 已具备未接入） | 缺 |
| 标签页操作 | 预览标签、pin、**修改圆点**、溢出下拉、关闭右侧、中键关 | 仅右键「关闭当前/其他/所有」；**无 dirty 标记**、无预览态、无溢出列表 | 部分 |
| 状态栏 | `Ln x, Col y`、选中数、编码/换行可切、分支 | 静态 Label（模式/路径/UTF-8/语言/就绪），**无行列、无切换** | 部分 |

**优化项（按「性价比 + 回归风险」分三档，每条均可验收）**

_P0 低风险速赢（纯 designer 应用层，先消解「不合理」的直观感受）_

- [ ] E1 编辑区查找/替换条：在 `Code` 上方浮一条 `Ctrl+F` 唤起/`Esc` 收起的查找替换栏（查找/替换输入 +
      上一个/下一个/替换/全部替换 + 命中计数），靠读改 `current_code_text` 与文本定位实现，**不进 `Code` 内部**
      （唤起走 `@globalkeydown`，因 `Code` 无 `@keydown`）。验收 = 逐个跳转命中、替换写回 `current_code_text`
      （匹配/替换计数为纯函数进 designer 门禁）
- [ ] E2 编辑区文档级撤销/重做：为 `current_code_text` 建 undo/redo 环（粒度=一次连续输入批/粘贴/查找替换），
      接 `main.ui` 已有的 `on_menu_undo`/`on_menu_redo` 与 `Ctrl+Z`/`Ctrl+Y`，与画布 undo 栈互不串。
      验收 = 代码文本逐级回退/重做（栈逻辑为纯函数进 designer 门禁）
- [ ] E3 命令面板落地：把静态「搜索命令…」Label 改为可唤起浮层（`Ctrl+K`），列动作（切模式/打开文件/
      触发构建·保存等既有回调）按关键字过滤、回车执行。验收 = 键入即时过滤、回车触发选中项（过滤纯函数进门禁）

_P1 编辑核心体验（对标 IDEA，尽量走 Overlay/外壳改造，不动 `Code` 主渲染）_

- [ ] E4 工具窗停靠化：左栏（工程/大纲/属性/引用）与底栏（输出）用 **M16 Splitter** 包裹可拖拽改尺寸，
      并以 rail 条带做面板切换/折叠，替代固定 240px 堆叠。验收 = 分隔条拖动改尺寸、条带一键折叠再展开恢复
      （折叠态不入重建快照为 M16 已登记边界）
- [ ] E5 每文件独立编辑态（去共享 `Code`）：编辑区从「带外共享 `Code`」改为**标签页拥有内容**
      （按文件维护 `{text, cursor, scroll, undo}` 每标签态），切标签不丢滚动/光标、**同文件可分屏**
      （直接接用 M15 `drag_split_intent`——其前提正是「标签拥有内容区」，现为 34px 零高标签带故恒返 `None`）。
      验收 = 切走再切回光标/滚动/撤销栈保留、同一 `.ui` 双栏编辑（与 E2 撤销栈协同）
- [ ] E6 面包屑可导航：静态路径 Label → 可点分段（点目录段弹同级切换打开）+ 尾部成员下拉（当前 `.ui` 组件树/
      当前文件符号，跳行）。验收 = 点分段切文件、点成员跳到对应行
- [ ] E7 当前行/选区/括号可视化补齐：以 Overlay 在 `Code` 上画**括号匹配高亮**与**缩进参考线**；并把
      `current-line-color`/`selection-color` 补进工厂臂 + `set_attr` 双路径（现仅 `pub` 字段不可配）。
      验收 = 光标处配对括号同高亮、选区/当前行色可 DSL 配（色解析进 core 单测）

_P2 编辑能力内核与增强（较大，需 core 协同）_

- [ ] E8 状态栏行列 + 标签 dirty 标记：`Code` 侧最小暴露**光标位置回报**事件，`on_code_input`/光标变更填状态栏
      `Ln x, Col y`；`OpenFileItem` 加 `dirty`，未保存标签标题前缀 `●`、保存后消。验收 = 光标移动行列实时更新、
      编辑后当前标签现 `●`（`Code` 光标事件属 core 增强，随本项补齐）
- [ ] E9 `Code` 组件能力增强：代码折叠（花括号/块）、Word Wrap 开关、更多语言（json/c/cpp/…）、smart Home
      （首个非空白列）。验收 = 折叠可收放、开关换行不破坏等宽坐标反算（`dnd_geom`）、新增语言有 `tokenize` 单测
- [ ] E10 诊断回显 gutter：把编译/DSL 校验错误行以 **gutter 图标 + 波浪线**呈现（复用 F 组构建/问题面板数据源），
      支持跳到首个错误。验收 = 错误行现标记、悬浮显示 message
- [ ] E11 标签页操作补全：预览标签（斜体单标签复用）/pin 固定/溢出下拉列表/关闭右侧/中键关闭。验收 = 各动作
      可用且与 E5 每标签模型一致

**建议交付序**：E1→E2→E3（速赢，纯应用层）→ E4（用现成 Splitter，低风险先行）→ E5（编辑核心，触文档模型、
风险较高后置）→ E6→E7 → E8→E9→E10→E11。E5 与 E2 需协同（撤销栈随每标签态走）；E8 的光标回报是 E7/E8 的
共同 core 前置，宜一并补。

**边界与不做（本期只登记）**：真正的 LSP 语义补全/跳转定义/重构（需语言服务器，超框架范畴）、多光标手势完整
对齐、VCS 集成 gutter 变更条（待版本控制能力立项）。

**验收**：E1 匹配替换、E2 撤销栈、E3 命令过滤为纯函数进 designer 常驻门禁；E4/E5/E6 属 GUI 交互正确性依 M9
口径「交用户实机确认」；E7/E9 的色解析与 `tokenize` 进 core 单测门禁。全程不破 M15 已交付拖拽分屏与 D3 往返
无损底线（编辑写回仍走 `@input → current_code_text` 唯一链路，每条改动复跑 `huiyu-gui-designer` 全量测试）。

> 源码锚点：编辑器外壳见 `huiyu-gui-designer/assets/ui/main.ui` 中列（面包屑 + `editor_tabs` 34px 标签条 +
> 带外共享 `Code` + 底部固定输出面板）；文档/标签模型见 `src/view/workbench.rs`（`open_file`/`sync_editor_tabs`/
> `close_tab_at`/`current_code_text`/`OpenFileItem`）；`Code` 能力与缺口见 `huiyu-gui-core/src/component/widget/code.rs`
> 与 `documents/code.md`（仅 4 语言、无 undo/fold/find、`current-line-color`/`selection-color` 不可 DSL 配、无
> `@keydown`）；停靠改造复用 M16 Splitter、分屏复用 M15 `drag_split_intent`（其「标签拥有内容区」前提正是 E5）。

---

## M22 · 自定义组件双通道（类 QML：DSL 声明式 + Rust 源码式，自动接入零改框架源码）（P1）

> 触发来源：用户诉求（2026-10-30）——「参考 QML 两种自定义组件方式，做到自动接入，无需在 core 里 case 加进去」。
> 立项性质与 M20/M21 不同：那两项是**体验细化**，本项是**框架能力缺口**——今天应用侧想新增一个能在 `.ui`
> 里写的标签，唯一路径是改 `huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `create_widget_inner`
> 补一条 match 臂（71 个内置组件全这么来），应用工程**没有任何注册入口**。目标口径一句话：
> **新增一个组件，不改框架一行源码、不往 core 的 match 里加 case。**

**QML 双通道 ↔ huiyu 落点**（对标关系即本章 A/B 两组划分依据）

| QML 机制 | huiyu 对应通道 | 主要缺口 |
|---|---|---|
| 声明式：目录里放一个 `MyThing.qml`，其它文件按文件名当类型用；`property` 即对外属性 | **A 组**：`.ui` 里 `Component { name: "MyThing" ... }` 定义「组件模板」，解析期扫描注册，使用处直接写 `MyThing { ... }` | 无模板注册表、无 `{{}}` 形参槽、工厂遇未知 tag 静默 `None` |
| 命令式：C++ 类 `QML_ELEMENT` + `Q_PROPERTY`，注册后按名实例化 | **B 组**：实现框架 trait + 应用侧 `register_custom_widget("MyThing", factory)`，工厂在 `_` 分支查表实例化 | 无工厂注册表；`Widget` trait 方法面极大、缺「最小实现集」与默认实现 |

**现状与既有先例**（源码为准，2026-10-30 核实）

- 工厂硬编码：`create_widget_inner`（`widget_trait.rs`）以 `match tag` 平铺 71 臂，末臂
  `_ => { tracing::debug!("Unknown widget type: {}, skipping", tag); None }`——未知标签**静默跳过**，
  既不报错也无从扩展；每个内置组件的静态属性都在自己臂里用 `get_attr_string/float/bool/color` 显式读一遍
  （「静态属性只有 `create_widget` 一条应用链路」是已登记的框架事实，见 ReadMe §11.3）。
- **解析期提取的先例（本计划直接复用其形态）**：`Theme { ... }` 块已由 `theme::extract_dsl_themes`
  在解析后、布局前扫描注册并从树里摘除，接入点只有两处且都已在链路上——
  `ui/builder.rs::parse`（`L38`）与 `ui/parse_cache.rs::parse_layout_cached`（`L57`）；
  `register_view`/`register_view_from_box` 走的正是后者。主题侧的「注册与应用分离」API 形状
  （`register_theme` 注册 / `set_theme_by_name` 应用，`theme.rs::L475/L495`）即本里程碑注册 API 的模板。
- 文本级内联先例：`Include` 由 `huiyu-gui-ui/src/tree/include.rs` 在**解析前**做字符串内联展开（递归 +
  循环引用防护），可作「跨文件级联加载」的实现范式。
- 递归宿主各自独立创建子件：`ScrollView::collect_all_widgets`、`TabControl::create_widgets_from_template`、
  `Badge`/`Dialog` 工厂内部 `build_content_children`——它们**全部汇流到同一个 `create_widget`**，
  故「工厂收口点查注册表」一处落地即天然覆盖嵌套场景（无需逐容器开白名单，与
  「能力驱动而非组件白名单」的既有约定一致）。
- 绑定与事件链已 trait 化：运行期 `{{}}` 绑定经 `WidgetRegistry::set_widget_attr` → `Widget::set_attr`，
  `@event` 按 `component.id` 记进 `callback_handlers`（`widget_factory.rs` 通用属性循环）——
  自定义组件**只要实现 `set_attr` 并如实携带 `component.id`** 即自动接入，无需新增绑定协议。
- catalog 派生源冲突：`core/src/catalog.rs::factory_arm_tags` 用「读 `create_widget` 源码文本抽 match 臂」
  派生组件目录（M9 A2，71 组件 / 549 属性 + 一致性门禁）。自定义组件不来自 match 臂 → 必须给 catalog
  补**第二来源（注册表）**，否则设计器工具箱/属性面板（M9 B3、M20 R1）对自定义组件永久失明。

**待确认设计决策（施工前落定，均已给推荐取值，先按推荐做 MVP，被否再改）**

- [ ] D1 注册时机：推荐「**解析期即扫即注**」（与 `Theme` 同点、同形态），使用处**不区分定义先后文件顺序**——
      同文件内 `Component` 定义出现在使用之后也生效（因为先扫完整份再建 widget）。是否额外提供
      应用侧显式 `register_custom_component(...)`（Rust 里注册一段 DSL 模板）？推荐：**要**（跨文件复用与
      组件库发布需要它，且 A 组模板注册表与 B 组工厂注册表可共用一张表）。
- [ ] D2 定义标签名与命名冲突：`Component` 与 `tokenizer.rs` 的 `pub struct Component` 概念同名，纯文档层面歧义；
      是否同时接受别名 `Widget { }` / `Define { }`？推荐：**主名 `Component`，不引别名**（别名会让 catalog
      与无损 AST 的标签集合出现同义项）。
- [ ] D3 内置 tag 可否被覆盖：推荐**不可覆盖**（同名注册时内置优先 + 解析期 warn，避免应用把一个页面
      的 Button 全局换掉的灾难性意外）；如需换肤应走主题（`Theme`）而非劫持标签。
- [ ] D4 形参默认值写法：推荐**声明即默认**——`Component { name:"Score"; text:"总分"; max-score: 100; ... }`
      里顶层属性既是形参名又携带默认值，实例化时未传该属性则沿用默认（不引入 `default` 关键字、不动 tokenizer）。
- [ ] D5 跨文件级联：一期只做「当前文件 + 应用侧显式注册」，二期再做「未知自定义 tag → 磁盘级联加载」
      （照 `include.rs` 范式）。是否把级联列入本期？推荐：**只登记不排期**（一期已能覆盖自研复用；级联
      涉及搜索基准目录、热重载与缓存失效，成本独立）。
- [ ] D6 设计器往返无损：`.ui` 里的 `Component { }` 定义块**必须仍留在 CST 文本层参与 diff-free 往返**
      （M9 A1/D3 底线），提取只发生在 `Vec<Component>`（解析产物）这一侧——施工时不得为了「不进布局」
      而去动 tokenizer/ast。验收含此条。

**A 组 · DSL 声明式通道（`Component` 根标签，对标 QML 的 `.qml` 文件）**

- [x] A0 组件模板注册表（新模块，`huiyu-gui-core/src/ui/component_registry.rs`）：
      `register_component_def(ComponentDef) -> bool`（返回是否覆盖）+ `lookup_component_def(name)` +
      `is_registered_custom(name)` + `list_component_defs()`；`ComponentDef{ name, template, params }`，
      进程级 `RwLock<HashMap<..>>`，与 `THEME_REGISTRY` 同构。**已交付（2026-10-30，最小骨架）**。
- [x] A1 解析期扫描：`extract_dsl_component_defs(&mut Vec<Component>)`（形态对齐 `extract_dsl_themes`），
      已挂 `builder.rs::parse` 与 `parse_cache.rs::parse_layout_cached` 两处 `extract_dsl_themes` 之后各一行；
      把顶层 `Component { name: "X" ... }` 注册并从布局树摘除。D3 内置 tag 命中即忽略 + warn（内置优先）；
      嵌套定义一期不注册、保留在树中交下游按未知标签处理 + warn。core 5 测进常驻门禁
      （命中/不进布局/嵌套不注册/同名覆盖/内置不可覆盖）。**已交付（2026-10-30）**。
      *（实例化展开与形参替换归 A2/A3、诊断改造归 A6——现已随 A2/A3/A4/A6 接入；使用处 `X{...}` 已可实例化。）*
- [x] A2 实例化前的模板展开：`expand_custom_components(&mut Vec<Component>)`（`component_registry.rs`），在 `locate()`
      **之前**递归展开命中注册表的自定义 tag——按 `Include` 语义把模板子树**克隆内联**到使用点（单根直接内联、
      多根包一层 `VLayout`、空体丢弃 + warn），形参实参与默认值合成后写进子树 `{{slot}}` 引用。同挂 `builder.rs::parse`
      与 `parse_cache.rs` 两处 `extract_dsl_component_defs` 之后，并接入 `widget_factory.rs::update_region` 片段重建路径
      （与主链路同口径先提取再展开）。放在布局前 ⇒ 布局/事件/绑定/增量渲染/`update_region` 全套既有机制
      **零改动**即识别自定义组件。**已交付（2026-10-30）**。
- [x] A3 形参与槽位替换（`{{}}` 传参）：`instantiate` 合成形参表（默认值为底、使用处对已声明形参键覆盖）后，
      `substitute_attrs` 对模板内 `AttrValue::Interpolation("title")` 命中形参表者做**字面替换**、未命中者**原样保留**
      交运行期 View 字段绑定（两级查找，形参优先、View 字段兜底）；`Template`（反引号）内含 `{{形参}}` 逐 token
      文本替换、残留 `{{运行期字段}}` 保留；形参实参本身是运行期绑定（`X{ title: {{user}} }`）时透传为 `Interpolation`。
      使用处非形参属性（id/width/height/@event 等）透传到实例根。纯函数，进 core 单测门禁。**已交付（2026-10-30）**。
- [x] A4 展开的 id 与命名空间安全：`tokenizer::Component::assign_new_ids()` 走进程级 `AtomicU64` 对实例全子树换发新 id，
      在 `instantiate` 末尾（递归展开之后）统一调用，**禁止**复用模板定义里的 id；单测钉「两次展开 id 集合不相交」。**已交付（2026-10-30）**。
- [ ] A5 递归容器与嵌套使用：A2 是**在组件树上展开、产物是普通内置组件子树**，故 `ScrollView`/`Tab`/`Badge`/`Dialog`
      内容槽里的自定义 tag 天然可出现（展开递归覆盖所有 children）；模板相互引用成环由**深度守卫**（`MAX_EXPAND_DEPTH=64`，
      参照 `include.rs`）截断（未上 `visited` 集——深度守卫已足以杜绝栈溢出，如后续要求严格去环再补）。
      门禁已含「Mid→Leaf→内置根」逐层展开与「自引用截断不崩」两条结构测；尚缺 `ScrollView { MyThing {} }` 可点可滚的
      **GUI 集成测**（交用户实机确认，依 M9 口径）。
- [x] A6 未知标签诊断改造：`create_widget_inner` 的 `_` 分支由「静默 debug」升级为「`warn_unknown_tag_once(tag)`（进程级
      去重集，同 tag 只首告一次）+ 保留 debug」，`Component` 为 A1 保留字跳过免重复告警。（B 组工厂注册表未落地，
      `_` 分支的「先查 B1 表命中则实例化」留待 B2；本期先兑现「写错组件名不再页面空白无处可查」。）**已交付（2026-10-30）**。

**B 组 · 源码实现通道（trait + 工厂注册，对标 `QML_ELEMENT`）**

- [x] B0 实现侧入口：`ui/custom_widget.rs` 的 `pub trait CustomWidget: Widget {}`（**标记 trait，零必填方法**；
      实测 `Widget` 必填面仅 7 方法：`render/set_position/set_size/get_position/get_size/as_any/as_any_mut`，
      其余能力位全有默认实现）；不新造第二套 widget 抽象。门面经 `huiyu_gui::core::ui::{CustomWidget,
      CustomWidgetFactory, register_custom_widget, …}` 一处取齐（facade 直透 core，无需额外接线）。
      工具链 rustc 1.98 已支持 trait upcasting，`Box<dyn CustomWidget> → Box<dyn Widget>` 原生 coercion。**已交付（2026-10-30）**。
- [x] B1 工厂注册表：`type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>;`
      注册入口 `register_custom_widget("Gauge", gauge_factory) -> bool`（同名重复=覆盖+warn）；**内置 tag/别名
      拒绝覆盖**（D3，复用 `component_registry::is_builtin_tag` 权威源）；与 A 组同名模板共存时 warn「展开阶段
      A 优先」。查表读锁即取即放（`fn` 指针 `Copy`），不跨工厂调用持锁。**已交付（2026-10-30）**。
- [x] B2 工厂收口：`create_widget_inner` 的 `_` 分支先查 B1 表，命中则工厂实例化并包成与内置臂同一
      `WidgetPtr` 形态；工厂返回 `None` 记 debug 不记 warn（已注册≠未知）。外壳 `create_widget` 既有的
      `set_dsl_id` 回填与 `is_hidden_component` 统一收口对 B 通道免费生效（两条无头测钉死）；
      A6 未知告警退位为「两通道均未命中」才触发。**已交付（2026-10-30）**。
- [x] B3 属性读取对外：实际落地为**扩展而非迁移**——`ui/builder.rs` 已有 `pub` 的
      `get_attr_string/float/color/color_style`（全仓库唯一实现），本期补齐 `pub get_attr_bool/get_attr_url`，
      并经 `custom_widget.rs` 门面 `pub use` 全集一处取齐；widget_trait 工厂内私有版不动（语义一致、免大 diff）。
      「自定义组件静态属性由实现者自读、框架不做通用兜底」的铁律已写进门面文档头注。
      （`attr_to_text` 仍为 `#[cfg(feature="3d")]` 私有版，非门禁必需，登记待后续按需下沉。）**已交付（2026-10-30）**。
- [~] B4 事件与绑定自动接入验证（**以测试代替改造**）：
      ② `id:` 回填/`hidden` 收口已有无头测钉死（=`with_widget_by_id` 可按 dsl_id 通配命中的前提，B5 口径）；
      ① `{{model.field}}` 绑定重放**已实机取证**（示例页 `WaterRipple` 的数值 `progress: {{score}}`、枚举 `shape: {{shape}}`、
      颜色三类属性均由 View 字段驱动生效；`score` 变化 → 水位升降、`shape` 切换 → 圆形↔方形，逐帧截图比对吻合）；
      由**内置组件** `@click` 触发的重放通路同样已验（控制条 −10/+10/重置/形状/波动 五键）；
      **余下唯一待核实项**：自定义组件**自身**在 `.ui` 里写 `@click` 能否回投 `Clickable`（基座命中链无面向应用侧类型的通用分支）；
      ③ 伪类 `:hover`/`:pressed`/`:active` 重放通路对非内置组件是否同样有效**待核实**（若内置专属则登记为缺口）。
- [x] B5 命令式访问门面：**决定不新增 API**，统一走既有 `with_widget_by_id`（按其 dsl_id 匹配机制，
      B2 外壳回填已证明接入；端到端命中随 B4① 一并在实机验收时确认）。
- [x] B6 逐帧自绘驱动钩子：`Widget::wants_tick()` + `Widget::tick(now_ms) -> bool`（**默认实现为「不进表 / 不动作」**，
      内置组件零改动）。`WidgetRegistry` 维护 `tickable_ids` 快路径（入表时问一次 `wants_tick`），由既有的
      `UiMessage::LoadingTick`（~30fps）逐帧驱动，`tick` 返回 `true` 即标脏走 `render_dirty_window`；Web 平台空闲保活
      标志 `timer_active` 已并入 `has_tickable_widgets` 判定。三条易踩语义（已写进 `custom_component.md`）：
      ① `wants_tick` 只在组件入表时被问一次（静止初值须取非 0，运行期 0→非 0 不复活）；② 节拍由 `LoadingTick` 承载，
      不自建定时器；③ `now_ms` 为真实毫秒，须**按时间差算增量**（掉帧不失真）。core 门禁 1 测
      （`b_channel_tick_hook_is_driven_by_registry`）+ 活样板 `WaterRippleWidget` 实机流动取证。**已交付（2026-10-30）**。

**C 组 · 生态配套（不做则功能可用但体系脱节）**

- [x] C1 catalog 第二来源：实际落地为**动态查询层而非静态表合并**——运行时注册无法进 `&'static` 常量表，
      故 `catalog.rs` 新增 `CatalogSource{Builtin,DslTemplate,CustomWidget}` / `CatalogEntry` / `entry(tag)`
      （别名归一→静态表→A 模板（属性=形参表排序）→B 工厂（属性取自新增的 `describe_custom_widget` 声明，
      未声明为空但仍收录））/ `custom_entries()`（A∪B 排序、同名只出 A 一条）/ `total_registered_count()`；
      `registered_count()`/`registered_tags()` 保持**内置静态口径不动**——既有门禁①–⑤（含设计器 catalog 一致性）
      零改动不破，新增门禁⑥–⑧（A 命中/B 声明命中+未声明兜底/双通道同名 A 优先不双列）。与展开阶段
      语义一致：内置 > A 模板 > B 工厂。**已交付（2026-10-30）**。
- [ ] C2 设计器可见可用：工具箱出现自定义组件（读 C1）、画布可拖入并可编辑其**形参**（属性面板按形参表出条目，
      而不是模板内部属性）；`Component { }` 定义块在设计器里以「只读定义区」呈现，避免误改破坏 D6 往返。
      与 M9 B3 / M20 R1 同一消费链，本项只提供数据，不改设计器交互面。
- [x] C3 文档与示例：已交付（2026-10-30）——新增 `huiyu-gui/documents/custom_component.md`（两通道全量：
      DSL 形参/默认值/两级查找与绑定透传（含混合模板串边界）/伪类形参/透传/多根包裹/嵌套复合与深度守卫/
      id 换发契约；Rust `Widget` 必填 7 方法 + `set_attr` 绑定重放 + 逐帧自绘 `wants_tick`/`tick` + 工厂签名/注册时机/门面导入；冲突规则与
      A6 告警；catalog 第二来源消费），`SUMMARY.md` 总览分组挂链；example 新增「自定义组件」页
      （`assets/ui/ac/custom_component.ui` 顶层 `Component{ScoreCard}` + 双实例（一个 `score: {{score}}`
      运行期绑定实参透传、一个全默认）+ `Gauge{}` 双实例（`src/view/custom_component.rs` 的 GaugeWidget
      手写 Widget+CustomWidget，工厂在 `lib.rs::configure()` 注册，`value: {{score}}` 验证 B4 绑定重放），
      launcher 行 3 加卡片入口；门禁 2 测（双通道 DSL 齐备/工厂+catalog 可见）。
      **二期扩充（2026-10-30）**：同页再加 B 通道**第二个**活样板 `WaterRippleWidget`（水波纹进度球，九属性对齐用户
      参考红框：`progress`/`shape`/`wave-density`/`background-color`/`water-height`/`border-width`/`font-color`/
      `border-color`/`unfilled-color`；圆形+方形两档、双层相位差流动波、中心百分比），并配控制条五键（−10/+10/重置/形状/波动）
      驱动运行期绑定重放；页面示例数由 2 升 3，**门禁由 2 测扩到 10 测**。
      ⚠️ 期间查实并修复一处真实缺陷：`gauge_factory` 忽略入参 `layout` → `GaugeWidget` 停在 (0,0) 零尺寸（实机只在窗口
      左上角画出文字）。**铁律**：`create_widget` 外壳**不设几何**（只收口 `hidden` 与 `set_dsl_id`），内置臂在各自构造函数
      里吃 `layout`，**B 通道工厂必须自己 `set_position/set_size`**——已新增门禁⑩
      `b_channel_factories_must_apply_layout_geometry` 同时钉 Gauge 与 WaterRipple 两工厂，文档三处（`custom_component.md` /
      `ReadMe.md §11.4` / `ReadMe-en.md §8.4`）同口径写明「几何不在免费项内」。
      实机渲染验收（验收①口径，含 B4 交互项）**已通过**，见下方进度注。

**建议交付序**：A0 → A1 → A2 → A4 → A3 → A6（DSL 通道闭环，含最小可用形参）→ A5 →
B1 → B2 → B0 → B3 → B4（源码通道）→ C1 → C2 → C3；D1–D6 决策先行确认（尤其 D3/D6 影响施工面）。
> 进度（2026-10-30）：**A 组 DSL 声明式通道已闭环**（A0–A4 + A6 交付，12 条无头门禁测全绿），写 `MyThing{...}` 已可渲染；
> A5 仅剩 GUI 集成项待实机确认。**B 组源码通道已闭环**（B0–B3 + B5 + B6 交付，6 条无头门禁测全绿：注册命中实例化/
> id 回填/hidden 收口/内置拒绝覆盖/同名覆盖/双通道不串扰/逐帧驱动钩子；B4 仅余「组件自身 `@click` 回投」与伪类核实两项）。
> 下一步进 **C 组** ~~（C1 catalog 第二来源…）~~ C1 已交付 → **C2 设计器可见**（工具箱读 `custom_entries()`、
> 属性面板按 `entry().attrs` 出形参条目）或 C3 文档示例，或以 example 一页「自定义组件」同屏对比
> A/B 双通道做实机验收（验收①口径，含 B4 三项核实）。
> 进度（2026-10-30 续）：**C1、C3 均已交付**——catalog 第二来源（动态查询层 + describe 属性附表 + 门禁⑥–⑧）、
> 文档 `custom_component.md` + example「自定义组件」页（ScoreCard DSL 模板 / Gauge Rust 工厂同屏，启动中心
> 行 3 入口；无头测 core 271 + designer 76 + example 18 全绿）。
> 进度（2026-10-30 再续 · **实机验收① 已通过**）：同页补齐 B 通道第二个活样板 `WaterRippleWidget`（水波纹进度球·
> 九属性对齐用户参考红框·圆形/方形两档·随 `LoadingTick` 逐帧流动），实机取证结论：
> ① 球体在位且与参考图一致（绿环 + 青水 72% + 淡紫未填充 + 白字）；② `score` +10 → 水位上升（区域差异 9478 px）；
> ③ 形状切换 → 圆↔方生效（非数值属性运行期绑定重放可用）；④ **波动关闭后强制一次全量重绘，球体区域像素级 0 差异**
> ——即全量与增量两条渲染路径**均正常绘制 B 通道组件**（推翻此前「B 通道组件在全量重绘帧消失」的误判，
> 根因是取证脚本点击坐标落在 launcher 空白、所摄帧并非本页）；⑤ 开启时跨帧差异 5826/5969 px（水在动）。
> 同时修复 example 侧真实缺陷 `gauge_factory` 忽略 `layout`（Gauge 零尺寸）并上门禁⑩钉死两工厂几何。
> **余下**：C2 设计器消费面（唯一未完成整项）+ B4①「自定义组件**自身**写 `@click`」与 B4③ 伪类重放两项待核实。

**边界与本期不做（只登记）**：跨文件磁盘级联加载（D5 二期）、组件库以 crate 形式发布与版本化、
自定义组件的 `signal`/方法级对外 API（QML 的 `function`/`signal` 语义；本框架对外契约靠 `id` +
`with_widget_by_id` 覆盖 MVP）、设计器里**可视化编辑** `Component` 模板本体（只读）、属性继承与
`required property` 强制校验、组件别名与命名空间前缀（`QML_ELEMENT` 的 URI import 语义）。

**验收**：
① 零改框架源码硬证据——在 `huiyu-gui-example` 里新增一个 DSL `Component` 模板与一个 Rust 自定义 widget
   （`.ui` 写 `MyGauge { ... }` + 一次 `register_custom_widget`），**不改 `widget_trait.rs` 任何 match 臂**
   即可渲染、点击、随窗口 resize 正确重排、被 `{{}}` 绑定回推；
   **已实机取证（2026-10-30）**——同页新增第三个示例 `WaterRipple`（仅加工厂注册、零改 match 臂）：渲染/重排/
   形状与几何切换均正常，绑定回推（数值+枚举两类属性）与逐帧流动均实机吻合；唯一未覆盖的是「自定义组件**自身**
   写 `@click`」的回投（现由内置按钮代为触发）；
② 无头单测进 core 常驻门禁——模板注册表命中、形参两级查找（形参优先/View 字段兜底）、默认值兜底、
   两次展开 id 不相交、循环定义不死循环、`Component` 块不进入布局、未知 tag 触发 warn 而非静默；
③ 回归底线——71 个内置组件的 example 走查页全绿、`catalog` 一致性门禁通过、设计器
   `ac/*.ui` diff-free 往返门禁通过（含带 `Component { }` 定义块的样本）；
④ GUI 交互可用性（画布拖入、属性面板编辑形参）依 M9 口径「交用户实机确认」。

> 源码锚点：工厂收口与 `_` 臂见 `huiyu-gui-core/src/component/widget/widget_trait.rs`
> （`create_widget`/`create_widget_inner`，约 `L11217`–`L14659`）；解析期提取两处链路挂点见
> `huiyu-gui-core/src/ui/builder.rs::parse`（`L36`–`L39`）与 `huiyu-gui-core/src/ui/parse_cache.rs::parse_layout_cached`
> （`L53`–`L57`）；注册/应用分离的 API 形态模板见 `huiyu-gui-core/src/theme.rs`（`register_theme`/`set_theme_by_name`/
> `extract_dsl_themes`，`L475`/`L495`/`L576`）；文本级内联与循环防护范式见 `huiyu-gui-ui/src/tree/include.rs`；
> 能力位与 `set_attr` 兜底见 `widget_trait.rs` 的 `pub trait Widget`（`L281`–`L483`）与 `widget_common_attr`（`L520`）；
> catalog 抽臂派生见 `huiyu-gui-core/src/catalog.rs::factory_arm_tags`（`L310`）；宿主侧独立创建链见
> `scrollview.rs::collect_all_widgets`、`tab.rs::create_widgets_from_template`（两处均调同一 `create_widget`）。

---

## 已关闭里程碑（指针）

> 以下里程碑整体交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)。
> （M15 的代码已全部交付，待用户实机确认手感后随下次整理整章移入本表。）

- **M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）** → [归档](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)：
  A 组多例（D1 多槽化 / D2 多边内缩 / D3 独立高亮）+ B 组角落停靠（E1 `LayerAnchor` / E2 resize 联动）+
  C 组 overlay（F1 命中优先通道 / F2 事件双轨 / F3 拦截-穿透粒度，2026-10-31）全部交付；无头门禁 6 项进常驻
  （core 304 → 310）。完整记录见 [RoadmapFinished · M18](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)。
- **M16 · Splitter 容器化与多面板分隔（P2）** →
  [归档](RoadmapFinished.md#m16--splitter-容器化与多面板分隔p2已关闭)：S1 容器化 + S2 多条分隔条 N 面板 +
  S3 事件与数据绑定 + S4 方向增强（由嵌套承载）+ S5 样式主题化 + S6 重建态快照下钻，及后项 ①②③（Tab 页内冒泡 /
  悬停光标形状 / 面板折叠按钮 `collapsible`）全部交付；实机手感经用户确认（2026-10-30）。折叠态不进重建快照为已登记边界。
- **M12 · Web 字体外置与呈现层遗留成本（P2）** →
  [归档](RoadmapFinished.md#m12--web-字体外置与呈现层遗留成本p2已关闭)：W1 宿主预取表取完即释放 +
  进程内 memo（Edge + CDP 实测：`init` 后宿主表为空、强制 GC 后 JS 堆 64.4 → 45.1MB（回收 19.3MB ≈ 字体本体）、
  双窗口无 memo-miss 告警 = 取数次数恒为 1）、W2 传输层压缩（同一批产物首屏 26.98MB → brotli 14.26MB，
  -49.4%，curl 与浏览器双侧吻合）、W3 空清单诊断前置到渲染之前（首条 error 即字体缺失且写进 DOM）、
  W4 `present_rgba` 默认实现一次性告警（桌面反证关闭）、W5 clip 遮罩 3 槽 LRU + 三条呈现路径统一
  命中率上报（真实页面 701/709 = 98.9%，3 槽足够）。
  **仅剩一项非阻塞缺口（需用户侧前台浏览器）**：探针页的逐帧节奏与长任务分布——自动化页面恒
  `visibilityState=hidden`（rAF 实质冻结），帧类数据不可信。
- **M14 · 麦克风直播能力与网络详情（P1）** → [归档](RoadmapFinished.md#m14--麦克风直播能力与网络详情p1已关闭)：
  A 组（软静音/增益、推送式 PCM sink、块时间戳）、B 组（`open_with` 参数化、切设备、权限预查）、
  C 组（网卡详情/2s 快照/计费与省流量）、D 组（TCP 探测/DNS/变化监听/PCM 格式工具）全部交付；
  E 组（改 IP 网关 DNS、Wi-Fi 扫描、流量统计、桌面 AEC、视频编码推流）按登记不做。
- **M13 · USB 设备接入（P2）** → [归档](RoadmapFinished.md#m13--usb-设备接入p2已关闭)：
  U1 门面与能力槽 + U2 桌面 nusb 后端简单落地（枚举 / 句柄 / bulk+interrupt 读写 / 2s 轮询热插拔）；
  Web / Android / iOS 按登记不做（WebUSB 手势授权、UsbManager JNI、iOS 无通用主机 API）。
- **M11 · Tab 组件增强（P1）** → [归档](RoadmapFinished.md#m11--tab-组件增强p1已关闭)：T1 标签项自定义模板
  + T2/T3 `tab-position` 四方位 + T4 `TabTemplate`/`type`/data 驱动动态页 + T5 关闭按钮 × 缺陷修复，全部交付。
- **M10 · 路径与滑动交互组件（P2）** → [归档](RoadmapFinished.md#m10--路径与滑动交互组件p2已关闭)：
  PathAnimation / PathLayout / SwipeLayout / BehaviorAnimation 四组件 + `path_geom.rs` 共用基座全部交付。
- **M7 · Html/WebView 组件完善（P2）** → [归档](RoadmapFinished.md#m7--htmlwebview-组件完善p2已关闭)：
  #1–#12/#14 完成（仅 #13 Android 真嵌转入 M6）。
- **M5 · 生态（P3）** → [归档](RoadmapFinished.md#m5--生态p3已关闭)：文档站点化 + Chart 三轮扩充完成
  （设计器升格为 M9；图表扩充转常设入口）。

---

## 维护规则

1. **完成项/已关闭里程碑移入 [RoadmapFinished.md](RoadmapFinished.md)** 并附一行依据，本文件对应位置
   只留指针；实现细节回写各组件文档（`huiyu-gui/documents/`）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因；
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7/M10/M11/M12/M13/M14），便于溯源不断链；
   进行中里程碑的已完成部分同样归档（如 M8 已交付档、M9 已交付档、M15 全量交付档、M16 已关闭档），本文件只留未完成项
   （**真机待验项一律留在本文件**，用「待实机确认」小节或 `[~]` 标注）；
5. **状态标记口径**：`[ ]` 未做 · `[x]` 已交付（应尽快归档）· `[~]` 部分交付 / 环境阻塞 / 降级不做；
6. 本文件与 RoadmapFinished 之间的双向指针使用标题锚点（`文件#小节锚点`），改名标题时须同步修正反向链接。
