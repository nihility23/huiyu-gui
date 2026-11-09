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

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11、M14 与 P2 的 M10、M12、M13、M16、M17、M18 已交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩真机安装验收=环境阻塞；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（G2 已关闭归档，仅剩 G4 分数缩放的实机回归即可关闭里程碑）
> → **M19 macOS 高分屏渲染性能**（P1；N1 + N4 + N5 + T3①–⑧ 已交付，余 T3⑦ 移动端）
> → **M15 拖拽体系与类 IDEA 交互**（A/B/C 三组 + B1/B2/B3 后续增强已全部交付并归档，仅余实机手感确认）
> → **M9 DSL 可视化设计器**（无损底座、编辑器主线与 F 组已全部交付归档；原搁置的 B1 选中框高亮余项
> 已由 M20·S1 经装饰型 Overlay 关闭——验收范围内代码全部完成，仅余各 GUI 项实机确认与 F6 登记项）
> → **M20 设计区域对标 Qt Creator/Designer**（P0 速赢 T1–T4 与 P1 编辑面核心 S1–S3 已交付归档，
> 余 R1–R4 结构改造与实机确认清单）；
> **M21 编辑器界面对标 IntelliJ IDEA**（P0 速赢 E1–E3 + P1 停靠化 E4 已交付归档 2026-10-31，
> 余 E5 每文件独立编辑态余项（同 `.ui` 双栏各自编辑态、外部重建回灌）与 E6–E11）；
> **M22 自定义组件双通道（类 QML）**（框架能力缺口而非体验细化：新增组件**不改框架一行源码、不往 core 的
> match 里加 case**。A 组 DSL 声明式与 B 组 Rust 源码式两通道及 C1/C3 已交付归档，余 A5/B4 实机走查与 C2 设计器消费面）；
> **M23 事件泵与回调任务模型的实机缺口**（P1；由 2026-11-08 真机 `HYGUI_PERF` 三组对照验收立项，非新需求——
> 登记「图上推断与真机读数不一致」之处；其中 G1「泵轮内联渲染不经 `try_lock`」已被改动实机**证伪并回退**，
> 真实出路另立为 G8「长回调必须移出 UI 线程」框架能力项）；
> **M24 事件冒泡阻断能力（stopPropagation）**（P2；用户诉求 2026-11-08 新需求——现框架冒泡仅由「handler 是否命中」
> 隐式决定，无显式阻断开关/DSL 属性，嵌套交互（可点卡片内嵌按钮、行内嵌开关）无法「处理且不上抛」；
> 配置走 **DSL 属性 + 代码经 `global_api` 门面** 双通道）。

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

**编辑器主线（代码已全部交付，仅剩实机走查）**

> **B1 选中框绘制高亮余项已由 M20·S1 关闭（2026-10-30）**：原「需在重建预览区叠加边框、回归风险高、未盲改」
> 的顾虑，被 M20·S1 的**装饰型 Overlay** 路径规避——`register_overlay`（`DECO_SOURCE_ID`，零面积 bounds
> `is_decorative_overlay_bounds`：永盖兄弟之上、不吞点击/不截 hover/mousedrag）在 `rebuild_design` 末尾随选中态
> 重注册，不改预览渲染主路径；纯函数 `decoration_geometry`/`handle_hit` 进门禁（designer 98 测全绿）。
> 至此 **B1/B2/B3/B5/C3/D1/D2/D3 编辑器主线代码全部交付并归档** →
> [RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)（含无头门禁明细）。

**待实机确认（各 GUI 交互项，依本里程碑自带口径「交用户实机确认」）**

- [~] B1 画布实时预览：命中反查、CST 画布、片段→布局树+真实 id 命中索引、取点接线与
      选中框/8 向把手高亮（经 M20·S1）代码均已交付——**尚需**用户实机走查取点像素级对齐
      （视口尺寸/滚动偏移）、命中与拖拽手感、属性面板/对象树联动回显
- [~] B2 组件树面板 / B3 属性面板 / B5 布局直接操纵 / C3 实时预览运行模式 / D1 载体 /
      D2 工程视图 / D3 最小闭环：代码与无头门禁均已交付归档，交互可用性与手感交实机确认
- [~] F5 运行期内容视图「开独立顶层窗口」：门面与 `ensure_window_root` 已交付，开新窗为桌面 GUI 交互交实机确认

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

**交付序（完成情况）**：编辑器主线 B1→B2→B3→B5→C3→D1→D2→D3 与 F1→F2→F3→F4→F5 **已全部交付并归档**；
里程碑底线 D3 已达成，原搁置的 B1 选中框高亮余项亦经 M20·S1 关闭。**验收范围内代码全部完成**，
仅剩各 GUI 项用户实机确认（见上「待实机确认」）。

> 上述待实机确认项均为设计器 GUI 交互正确性，依本里程碑自带验收口径「交用户实机确认」。驱动它们的无损编辑引擎
> （A1/A2/A3/C1/B4/C2 + B1 命中反查索引 + designer CST 画布 + 选中框装饰 Overlay）已全部就绪并钉死门禁
> （designer 98 测全绿）；未在无法实机验证时盲改 designer 渲染主路径致回归。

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
> **再后续增强 B1 拖出成独立顶层窗（`Tab::detach_page`/`drag_detach_intent`，右键菜单「拆出为独立窗口」为可靠入口，
> 走 `navigate_to_view("ui/detached_editor")` 新建真实顶层窗）/ B3 后半（Table 行拖表头按列分组）/ C2（项目树拖到
> 编辑区四缘分屏，附带 `TabSplitState` 让分屏态随整树重建往返存活的框架修复，门禁
> `split_state_survives_tree_rebuild_roundtrip`）已交付（2026-10-31）并归档** →
> [RoadmapFinished · M15](RoadmapFinished.md#m15--拖拽体系与类-idea-交互p2已交付)；详见各组件文档
> `documents/{tab,tree,table,drag_drop}.md`。
- 不做：OS 拖放首期只进不出（拖出到 OS 登记不做，Web/Android 未接该事件）；拖选区到非文本
  `drop-target` 仍交应用侧 `@drop` 消化；不做跨层吸附。**「拖出为独立浮窗」已改由右键菜单「拆出为独立窗口」
  交付（见上 B1），非以 OS 窗外拖拽手势触发**

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准（无头可验部分）；
B/C 组以设计器与示例工程实机操作可用性为准（交用户确认）；B1 完成即本里程碑核心验收线
（"类 IDEA 标签分屏"对外可用）。

---

## M17 · 应用层能力下沉（P2）——已关闭

> L1–L8 全部交付（L1/L2 于 2026-10-31 随 M9 A1/A2/C1 底座落地同批拆除应用影子），整章归档 →
> [RoadmapFinished · M17](RoadmapFinished.md#m17--应用层能力下沉p2已关闭)；详见下方「已关闭里程碑（指针）」。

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
> **已交付：N1（wgpu A/B 一边倒）+ N4 `render_scale`（mac 默认配置主线）+ T3①–⑧（渐变直填 / 免遮罩裁几何 /
> 文本两趟化 / 行带并行 / 跨带共享遮罩与 Paint 注册表）+ N5 不出窗定案（ABBA 死锁）+ 触摸板滚动卡顿修复 +
> macOS 默认 `hy-par-raster` + `.app` 打包固化进 `cargo hygui mac`**，实测与踩坑记录归档 →
> [RoadmapFinished · M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)。
> **桌面临界数字**：1.0 档首帧 present 125.9ms → 33.3ms（T3④ 后），稳态 17~25ms；T3⑥ 行带并行首帧再 −16%、
> 临界路径 8.3~11.1ms（feature `hy-par-raster`：Windows/Linux 默认关、**macOS 经门面 target 块默认开**，见下）。平台策略已拍板：桌面**恒 tiny-skia 软路径**，
> `wgpu` 保持 opt-in（Cargo feature 无法只切 mac）。

**已交付（2026-11-01：N5 定案 + 滚动卡顿 + mac 默认并行 + T3⑧ + 若干顺手修 + `.app` 固化）** →
[RoadmapFinished · M19 · 后续交付](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)：
**N5 mac 偶发「运行不出窗口」定案**（五轮排查，**最终根因 = macOS 主线程 ↔ UI 渲染线程 ABBA 死锁**：winit mac
`inner_size`/`scale_factor` `dispatch_sync` 回主线程，UI 线程持窗口 Mutex 时调 `get_size`/`resize_surface` 与主线程
`window_event` 争同一锁 → 冻死成空壳窗；修复为 mac 专属缓存几何 `register_main_thread`/`on_main_thread` +
`get_size`/`resize_surface` 走 `last_physical_size`/`scale_factor`，其余平台逐字节不变）+ **触摸板滚动卡顿修复**
（定时器 tick 截断鼠标事件合并器致积压）+ **macOS 默认 `hy-par-raster`**（门面 target 块）+ **T3⑧ 每带固定开销削减**
（跨带 `SharedClipRegistry`/`SharedPaintRegistry`）+ **两条预失单测修复** + **gradlew 可执行位顺手修** +
**桌面隔离构建修复**（`hot_reload.rs::resolve_ui_path` 补 `#[cfg(not(feature = "hot-reload"))]` fallback）+
**`.app` 打包固化进 `cargo hygui mac`**（`bundle_mac_app`，删手工 `bundle_mac_app.sh`、`report_artifacts` 优先提示
`.app`）。开发期请 `open` .app，勿直接跑裸二进制。

**未完成**

- [~] N2 光栅并行化评估 / N3 macOS 提交路径优化：**按 N1 达标降级为登记不做**——GPU 路径下光栅不再在 CPU；
  自研 `PresentSurface` 的收益上限只是「软路径少上传」，改变不了 4× 像素光栅的大头。
  若未来出现 wgpu 不可用环境（软件设备/受限 WebView）再重启 N2
- [ ] T3⑦ 移动端并行 P2：先补 `present_rgba`（Android）/ `replaceRegion`（iOS）分段计时（**需真机**），
      raster 占比 ≥ 60% 才启用；Android 另需 worker 线程 `setpriority` + 线程数压到 2
      —— 本轮按用户指示「只管桌面 mac、不动移动端」不排期（且本机无移动 target / 无 Xcode，插桩亦无法编译验证）

**伴随登记（2026-10-28）· mac 偶发「运行不出窗口」取证对象 — 已于 2026-11-01 定案并修复（见上方 N5 项）**

> 立项时按现场表现列了三个源码嫌疑（① `resumed` 主线程 block_on 锁链死锁、② 窗口已绘但未浮上来 / OS 前台化缺失、
> ③ 仅 wgpu 形态 GPU 初始化 panic 即退）与「现场判定三步」规程。**最终定案**：①③ 现场否定，根因既非首轮以为的
> OS 前台化缺失（`activate_app_front` 只是必要中间修正），也非单实例守卫——而是 **macOS 主线程 ↔ UI 渲染线程
> ABBA 死锁**（`sample` 抓互等栈坐实）。五轮排查全过程、修复与取证规程（`tail`/`present cost` 计数/`sample`/
> `lsappinfo`）已完整归档 → [RoadmapFinished · M19 · 后续交付](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)。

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
「图元数 < 24 或带高 < 96px 或核数 < 2」三条）。feature `hy-par-raster` Windows/Linux 默认关、macOS 默认开（门面 target 块，见上）；`HYGUI_PAR_RASTER=0`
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

**验收**：余 T3⑦ 需真机实测（raster 占比 ≥ 60% 才开）。**N5**（以 `sample` 互等栈定位出 ABBA 死锁根因 +
用户实机确认出窗与滚动顺滑为达标，取证后再动手）、**T3⑧**（各带合计斜率下降）、**mac 默认 `hy-par-raster`**、
**`.app` 打包固化**均已达成并归档；N2/N3 已降级登记不做，不再单独验收。本里程碑仅剩 T3⑦ 移动端，完成后整章关闭。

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

**已交付（P0 速赢 + P1 编辑面核心）** →
[RoadmapFinished · M20](RoadmapFinished.md#m20--设计区域对标-qt-creator--qt-designerp2已交付部分里程碑仍在进行)：
**T1 撤销/重做接进 GUI**（工具条图标钮 + `@globalkeydown` Ctrl+Z/Y + 按态点亮）、
**T2 画布键盘**（Delete/Esc/Tab/Shift+Tab 循环选中，文本框获焦让位）、**T3 右键上下文菜单**
（复制/粘贴/删除/层序/包裹，声明式 `ContextMenu`）、**T4 组件库检索**（`@input` 即时过滤）
与 **S1 选中框 + 8 向把手**（装饰型 Overlay，不动预览渲染主路径）、**S2 框选多选**
（橡皮筋 + 同父兄弟成组 + 「(多选)」占位批量改属性）、**S3 对齐/分布**（六向对齐 + 等距 + 同宽等高，
纯函数几何 + 网格单轴吸附）九项全部交付（2026-10-30，严格按序施工），交付时门禁 designer 94 / core 273 /
ui 64 / common 2 全绿含 canvas diff-free（`d3_full_flow_roundtrip_is_lossless`）与 core 装饰层回归
（`zero_area_overlay_does_not_block_base_layer`）；关键 API 名与取舍点见归档章与 `designer.rs`/`canvas.rs`。

**未完成（P2 编辑面结构与刷新模型，较大，需与 M9 底座协同）**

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

**建议交付序**：R1→R2→R3→R4（结构改造）。

> **R1–R4 本期不动**（属结构改造，用户指令「需确认先按推荐、更深优化放 roadmap 下次进行」）；M21 E1–E11 同样未动。

**待实机确认（已交付项，确认后随下次整理并入归档确清单）**：
Ctrl+Z/Y 与工具条点亮、四键、右键菜单五项、搜索框即时过滤、选中框+8 把手跟手与不漂移、
橡皮筋跟手/框选成组/(多选) 回显/点空白取消、对齐六向与等距结果及顺序布局下的无效回报。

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

**验收**：P0 四条与 S1/S2/S3 以行为可见 + 纯函数单测（对齐计算、palette 过滤、把手命中、几何归一/分组/
批量空转守卫）进 designer 常驻门禁为准——**已全部进门禁并归档**（另含一条钉 DSL↔视图两侧接线的防静默测）；
T/S 项与 R 组属设计器 GUI 交互正确性，依 M9 口径**交用户实机确认**（见上方待确清单）。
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

**已交付（2026-10-31：P0 速赢 E1–E3 全部 + P1 停靠化 E4，E4 待实机确认手感）** →
[RoadmapFinished · M21](RoadmapFinished.md#m21--编辑器界面对标-intellij-ideap2已交付部分里程碑仍在进行)：
**E1 查找/替换条 + E2 文档级撤销/重做 + E3 命令面板**（`workbench.rs` 纯函数 `count_matches`/`find_next_from`/`replace_*`、
`doc_edit_record`/`doc_undo`/`doc_redo` 合批封顶、`CommandItem`/`all_commands`/`filter_commands`/`dispatch_command`，配
`FloatLayout fl_find`/`fl_command` + `on_global_key` 收 `Ctrl+F/Z/Y/K`；门禁 `count_matches_*`/`find_navigation_*`/
`doc_undo_redo_roundtrip_and_time_batching`/`command_filter_matches_name_id_and_empty` 全绿）+ **E4 工具窗停靠化**
（`main.ui` 主体改**嵌套双 Splitter**：外层 horizontal `collapsible` 替固定 240px 左栏、`ratio:0.24` 限 12%~50%，中栏编辑
`Tab` 与底部输出由内层 vertical `collapsible ratio:0.7` 包裹，条带箭头一键折叠/恢复走 M16 ③ `collapsible`；designer 94 测全绿）。

_P1 编辑核心体验（对标 IDEA，尽量走 Overlay/外壳改造，不动 `Code` 主渲染）_

- [~] E5 每文件独立编辑态（去共享 `Code`）：编辑区从「带外共享 `Code`」改为**标签页拥有内容**
      （按文件维护 `{text, cursor, scroll, undo}` 每标签态），切标签不丢滚动/光标、**同文件可分屏**
      （直接接用 M15 `drag_split_intent`——其前提正是「标签拥有内容区」，现为 34px 零高标签带故恒返 `None`）。
      验收 = 切走再切回光标/滚动/撤销栈保留、同一 `.ui` 双栏编辑（与 E2 撤销栈协同）
      **已交付（2026-10-31，待实机确认手感）**：每文档态收归 `DocState`（`workbench.rs`）——按路径寻址的
      `doc_states` 槽持 `{text, lang, cursor_line, cursor_col, scroll_y, undo, redo, undo_last_ms}`；
      `open_file` 改走 `doc_resume`（有槽即用**内存态**、不再重读磁盘 → 未保存编辑不丢，首次才读盘建槽）、
      `on_code_input` 改走 `doc_apply_input`（撤销环落该档槽，E2 的全局单栈三字段退役）、
      `sync_editor_tabs` 加 `tabs_signature` 短路（页集合与分屏形态未变则只改选中索引、不 `set_pages_from_data`
      全量重注 → 保住页内 `Code` 实例的原生光标/滚动）；真被重建时由 `apply_live_doc` 据槽回灌，以
      `live.text != slot.text` 作「页实例已重建、原生位置已丢」的判据，避免用槽内近似值覆盖更准的原生态。
      光标/滚动只在「live 页必属当前文档」的时机 stash（`@input`、查找定位），`open_file` 内严禁 stash
      （`@change` 到达时页已切到新文档，会把新档位置错记进旧档槽）。关标签 / 拆独立窗 / 关闭所有·其他
      同步 `retain`/`clear` 弃槽。门禁新增 3 测：`e5_per_doc_undo_stack_survives_tab_switch`（以 `panic!` 哨兵
      钉死「切回不重读磁盘」+ A 栈耗尽必须返 `None` 不吃 B 历史 + B 栈独立可 undo + A 可 redo）、
      `e5_clamp_cursor_and_slot_lifecycle`、`e5_tabs_signature_tracks_page_set_and_splits`；designer 97 测全绿。
      **2026-11-02 补交 ②**：整树重建（resize 等）保 `Code` 纵向滚动已接通——`widget_trait.rs` 的
      `collect_scroll_offsets` 加 `Code` 分支采集 `scroll_y`、`apply_scroll_offset` 加 `Code` 分支经新增的
      `Code::restore_scroll_offset`（按自身 `max_scroll` 夹取）回灌，Tab 页内 `Code` 由既有 `find_widget_by_id`
      下钻覆盖；core 单测 `restore_scroll_offset_clamps`（界内原样 / 越上界压回 / 负值压回 0）。
      **剩余（如实登记）**：① **同一 `.ui` 双栏各自编辑态未做**——分屏两栏共享同一 `Code` dsl_id 与单份
      `current_code_text`（每档态按**路径**而非**页实例**寻址），副栏编辑仍归属当前模型文档，需 core 侧
      「逐页文本回灌 / 按事件源栏位归属文档」的较大改造（每 Tab 页持独立 `DocState` + 逐页绑定解析），超本期。
- [~] E6 面包屑可导航：静态路径 Label → 可点分段（点目录段弹同级切换打开）+ 尾部成员下拉（当前 `.ui` 组件树/
      当前文件符号，跳行）。验收 = 点分段切文件、点成员跳到对应行
      **已交付（2026-11-02，实机走查后定横排回退方案）**：走查发现「两枚纵向 `List` 塞 30px 行 → 竖排仅显约 1 段」，
      经核框架**无 data 驱动横向排布容器**（布局子项只能是 DSL 静态声明、无数据注入臂：`HLayout`/`BoxLayout` 在
      `locate.rs`/`collect_all_widgets` 只按 DSL `children` 铺设、无 `data:` 接收器）→ 采回退方案：面包屑降为**单枚可点横排
      `Label`**（`{{breadcrumb_text}}`，点它在 全路径/尾三短段折叠 间切换，`on_breadcrumb_click` 无参）、成员改**数据驱动
      `Select`**（`{{member_options}}` + `#[derive(SelectOption)]` 的 `MemberOption`，`@change`→`on_member_change` 跳首次出现行）
      ——两者天然横排、随 30px 行高对齐。纯函数 `breadcrumb_segments`/`code_members` 保留；新增 `render_breadcrumb`
      （折叠留尾 3 加 `… › ` 前缀 / 展开留全 / 空返样例提示）、`member_options_of`（名 → label=value 选项）进 designer 门禁。
      core `Breadcrumb` 组件经核仍为 primitive（无 data 绑定 / 不 emit click），增强需触工厂臂 + 事件系统（违「不盲改渲染
      主路径」），故不取。**门禁** `e6_breadcrumb_segments`/`e6_code_members_extraction`/`e6_render_breadcrumb_collapse`/`e6_member_options_mapping`。
      **剩余（如实登记）**：面包屑分段不再可**逐段点击**打开同级（降为整串折叠切换），同级文件切换仍由项目树承载。
- [~] E7 当前行/选区/括号可视化补齐：以 Overlay 在 `Code` 上画**括号匹配高亮**与**缩进参考线**；并把
      `current-line-color`/`selection-color` 补进工厂臂 + `set_attr` 双路径（现仅 `pub` 字段不可配）。
      验收 = 光标处配对括号同高亮、选区/当前行色可 DSL 配（色解析进 core 单测）
      **已交付（2026-11-02）**：`current-line-color`/`selection-color`/`bracket-match-color` 补进工厂臂 +
      `set_attr` 双路径（色解析进 core 单测）；括号配对高亮纯函数（就近成对扫描）+ `Code` 渲染叠加，core 单测覆盖。
      **实机确认项**：光标处配对括号同高亮、缩进参考线的视觉呈现。

_P2 编辑能力内核与增强（较大，需 core 协同）_

- [~] E8 状态栏行列 + 标签 dirty 标记：`Code` 侧最小暴露**光标位置回报**事件，`on_code_input`/光标变更填状态栏
      `Ln x, Col y`；`OpenFileItem` 加 `dirty`，未保存标签标题前缀 `●`、保存后消。验收 = 光标移动行列实时更新、
      编辑后当前标签现 `●`（`Code` 光标事件属 core 增强，随本项补齐）
      **已交付（2026-11-02，待实机确认手感）**：core 新增 `EventType::CursorChange`（value=`"line:col"` 0 基，
      与 `@input` 解耦）；`editor_code` DSL 接 `@cursorchange: "on_cursor_change"` → designer 纯函数
      `parse_cursor_payload` → 状态栏 `{{status_cursor}}`「行 N · 列 M」（1 基）。dirty 由 `doc_is_dirty`
      （`text != saved_text`）派生，`tab_display` 加 `●` 前缀（📌 外、● 内），`sync_editor_tabs` 把脏态并入
      `tabs_signature` 触发标题重注；`on_code_input` 的 unchanged 守卫防纯光标移动污染撤销栈。门禁
      `e8_dirty_state_and_tab_display_prefix`/`e8_parse_cursor_payload`；core 光标回报事件测。
      **实机走查修复（2026-11-02）**：走查发现 `editor_code` 嵌于 Tab 页 `TabTemplate` 内、只走 `TabControl` 的
      页内转发臂（`handle_key_event`/`handle_char_input`/按下臂），而这些臂原仅冒泡 `@input`/`@select`、**从不发
      `CursorChange`** → 状态栏行列在设计器里根本不刷新。修复＝tab.rs 三臂各补一条按子件 id `cid` 冒泡的
      `CursorChange`（携 `line:col`、`cid!=0` 守卫，与 registry 顶层臂同语义，只追加 `pending_events` push、不碰渲染主路径）；
      同步更新 3 条 M15·C2 页内事件计数门禁测（`inner_code_press_*`/`inner_code_selection_*`/`inner_code_bubbles_input_*`）
      显式钉死新增 CursorChange。core 全绿。
      **实机确认项**：光标落点变化实时刷新行列的端到端手感。
- [~] E9 `Code` 组件能力增强：代码折叠（花括号/块）、Word Wrap 开关、更多语言（json/c/cpp/…）、smart Home
      （首个非空白列）。验收 = 折叠可收放、开关换行不破坏等宽坐标反算（`dnd_geom`）、新增语言有 `tokenize` 单测
      **已交付（2026-11-02，实机走查后补 UI 触发点）**：`CodeLang` 扩 `Json/CCpp`（`tokenize`/`classify_word`
      core 单测覆盖）；smart Home（首个非空白列，再按toggle回原列）core 单测；折叠（花括号块收放）与 Word Wrap
      开关以纯函数落 core 单测，等宽坐标反算 `dnd_geom` 不破。走查发现设计器**无折叠/换行 UI 入口**（内核字段在但
      无人调）→ 补：core 新增 `Code::toggle_fold_at_cursor`（`foldable_regions` 反查包含光标的最内层锚点切换，
      无命中返 `false`，core 单测 `toggle_fold_at_cursor_picks_innermost_and_reports_miss`）；视图菜单补「切换自动换行」
      `toggle_word_wrap`（翻转 `code_word_wrap` → `word-wrap: {{code_word_wrap}}` 声明式绑定重放推达页内 `Code`）与
      「折叠/展开当前行块」`toggle_fold_current`（`with_widget_by_id::<Code>` 命令式，不碰渲染主路径）。
      **实机确认项**：折叠可收放、开关换行不破坏等宽坐标的渲染联动。
- [~] E10 诊断回显 gutter：把编译/DSL 校验错误行以 **gutter 图标 + 波浪线**呈现（复用 F 组构建/问题面板数据源），
      支持跳到首个错误。验收 = 错误行现标记、悬浮显示 message
      **已交付（2026-11-02）**：`Code` 增 `pub diagnostic_lines`，gutter 红点 + 波浪线渲染；`first_diagnostic_line`
      纯函数取最小行，视图菜单「跳到首个问题」`on_jump_first_error` 读 live `Code.diagnostic_lines` 经
      `reveal_cursor` 定位（无标记回显提示）。门禁 `e10_first_diagnostic_line`。
      **剩余（如实登记）**：真实诊断数据源注入（编译器/DSL 校验接线属后续集成，现为空集兜底）；悬浮显示
      message 属 GUI 交互，交实机。
- [~] E11 标签页操作补全：预览标签（斜体单标签复用）/pin 固定/溢出下拉列表/关闭右侧/中键关闭。验收 = 各动作
      可用且与 E5 每标签模型一致
      **已交付（2026-11-02，待实机确认预览/pin 手感）**：`OpenFileItem` 加 `pinned`/`preview`；右键菜单补
      「固定标签/取消固定/关闭右侧」（`on_tab_menu_select` 分发，`indices_to_close_right`/`indices_to_close_others`
      跳过固定标签，与 E5 每标签模型一致）；预览标签由 `click_tree_item` 单击置 `pending_preview`、`open_file`
      消费即复位，纯函数 `preview_reuse_index` 令预览态复用唯一未固定预览槽（不堆叠）、双击提升为永久。门禁
      `e11_close_right_and_others_skip_pinned`/`e11_preview_tab_reuse_single_slot`；`tabs_signature` 并入 pinned 触发 `📌`。
      **剩余（如实登记）**：**中键关闭未做**——Tab `handle_mouse_pressed(mx, my)` 不带鼠标键位参、无法区分中键
      与左键，需 core 鼠标事件签名/分派主路径改造（违「不盲改渲染主路径」），交实机/后续；溢出下拉列表现由
      标签条原生承载，预览标签斜体呈现属 GUI 手感，交实机。

**建议交付序**：E1→E2→E3（速赢，纯应用层）→ E4（用现成 Splitter，低风险先行）→ E5（编辑核心，触文档模型、
风险较高后置）→ E6→E7 → E8→E9→E10→E11。E5 与 E2 需协同（撤销栈随每标签态走）；E8 的光标回报是 E7/E8 的
共同 core 前置，宜一并补。

**边界与不做（本期只登记）**：真正的 LSP 语义补全/跳转定义/重构（需语言服务器，超框架范畴）、多光标手势完整
对齐、VCS 集成 gutter 变更条（待版本控制能力立项）。

**验收**：E1 匹配替换、E2 撤销栈、E3 命令过滤、E5 每文档态（切走再切回撤销栈/文本/光标保留、栈间互不串扰）
为纯函数进 designer 常驻门禁；E4/E5/E6 的拖动与光标手感属 GUI 交互正确性依 M9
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

**设计决策（D1–D6，施工前均已按推荐取值落定，随交付归档）** →
[RoadmapFinished · M22](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分里程碑仍在进行)：
D1 解析期即扫即注 + 应用侧显式注册门面 / D2 主名 `Component` 不引别名 / D3 内置 tag 不可覆盖（内置优先 + warn）/
D4 声明即默认（不引入 `default` 关键字、不动 tokenizer）/ D5 跨文件级联只登记不排期 / D6 `Component { }` 块留 CST
文本层参与 diff-free 往返。取值细节与验收依据见归档章「设计决策落定记录」。

**已交付（A 组 DSL 声明式通道 + B 组 Rust 源码通道 + C1/C3 生态配套）** →
[RoadmapFinished · M22](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分里程碑仍在进行)。关键 API 名与门禁一览
（细节、交付注、实机取证、`gauge_factory` 忽略 layout 缺陷修复均在归档章）：
- **A 组**（`component_registry.rs`）：A0 模板注册表（`register_component_def`/`lookup_component_def`）、
  A1 解析期扫描（`extract_dsl_component_defs`，挂 `builder.rs::parse` + `parse_cache.rs`）、A2 实例化前展开
  （`expand_custom_components`，布局前 ⇒ 布局/事件/绑定/增量/`update_region` 全套零改动）、A3 形参与槽位替换
  （`substitute_attrs`，两级查找形参优先/View 字段兜底）、A4 id 换发（`assign_new_ids`，两次展开 id 不相交）、
  A6 未知标签诊断改造（`warn_unknown_tag_once`）。A 组 12 条无头门禁测全绿。
- **B 组**（`custom_widget.rs`）：B0 标记 trait `CustomWidget: Widget`（零必填方法）、B1 工厂注册表
  （`register_custom_widget`，内置 tag 拒绝覆盖）、B2 工厂收口（`_` 臂先查表）、B3 属性读取对外
  （补 `get_attr_bool/get_attr_url`）、B5 命令式访问走 `with_widget_by_id`（不新增 API）、B6 逐帧自绘钩子
  （`wants_tick`/`tick`，`LoadingTick` 驱动）。B 组 6 条无头门禁测全绿。
- **C1** catalog 第二来源（`CatalogSource`/`entry(tag)`/`custom_entries()`/`total_registered_count()`，动态查询层，
  内置静态口径不动，门禁⑥–⑧）；**C3** 文档 `custom_component.md` + example「自定义组件」页
  （ScoreCard DSL / Gauge / WaterRipple 三活样板实机取证，门禁 2→10 测，含铁律「B 通道工厂必须自设几何」门禁⑩）。

**未完成**

- [ ] A5 递归容器与嵌套使用：A2 是**在组件树上展开、产物是普通内置组件子树**，故 `ScrollView`/`Tab`/`Badge`/`Dialog`
      内容槽里的自定义 tag 天然可出现（展开递归覆盖所有 children）；模板相互引用成环由**深度守卫**（`MAX_EXPAND_DEPTH=64`，
      参照 `include.rs`）截断。门禁已含「Mid→Leaf→内置根」逐层展开与「自引用截断不崩」两条结构测；尚缺 `ScrollView { MyThing {} }`
      可点可滚的**GUI 集成测**（交用户实机确认，依 M9 口径）。
- [~] B4 事件与绑定自动接入（以测试代替改造）：① `{{model.field}}` 绑定重放、② `id:` 回填/`hidden` 收口、
      ③ 自定义组件**自身**在 `.ui` 写 `@click` 的回投与伪类 `:hover`/`:pressed` 重放**均已接通**——应用侧声明
      `is_interactive()` 能力位 + 三个通用钩子 `on_mouse_press`/`on_mouse_release`/`on_mouse_hover`（`widget_trait.rs`
      默认实现，内置组件零副作用试探），伪类色由工厂经 `get_pseudo_color` 自读；example 门禁⑪–⑬钉死 →
      [归档](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分里程碑仍在进行)；
      **剩余 = 整页实机走查**（自定义组件自身 `@click` 端到端命中，依 M9 口径交用户实机确认，走查后关项）。
- [ ] C2 设计器可见可用（**唯一未完成整项**）：工具箱出现自定义组件（读 C1 `custom_entries()`）、画布可拖入并可编辑其
      **形参**（属性面板按 `entry(tag).attrs` 形参表出条目，而非模板内部属性）；`Component { }` 定义块在设计器里以
      「只读定义区」呈现，避免误改破坏 D6 往返。与 M9 B3 / M20 R1 同一消费链，本项只提供数据，不改设计器交互面。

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

## M23 · 事件泵与回调任务模型：实机验证暴露的缺口（P1）

> 触发来源：**实机数据**（2026-11-08，macOS 13.6.7 x86_64 / Release / `HYGUI_PERF=1`）。
> 本节是对「回调不阻塞 UI 渲染」改造（D1 派发即返回 / D3 `try_lock` 让路 / D4 同视图 FIFO 单在途 /
> D6 泵线程契约）的一次真机验收，**不是新需求**——它登记的是「图上推断与真机读数不一致」的部分。
>
> **读数口径须言明**：本机无法合成 OS 输入（无 Quartz、无 cliclick、System Events 报 `-1743`），
> 故夹具起后台线程往 `Application::get_ui_sender()` 投 `UiMessage::InnerEvent(wid, MouseWheelEvent(..))`，
> **只替换了「OS 监听器」一段**，winit 之后的全链（`coalesce_mouse_events` → `handle_inner_event` →
> ScrollView → 回调路由 → 调度器 FIFO → `invoke_callback` → 收尾补投）逐字是产品代码。
> 读数是真实机读数，触发是程序化的。
>
> **对照三组**（目标页 all_components 唯一 `@scroll` = `on_content_scroll`；480 条滚轮 @60Hz × 8s）：
> `callback.slow` ref 0 / 在烧 60ms **96** / 在等 60ms **0**；`render.skip|view_busy` 0 / **0** / **737**；
> `pump.stall` 17 / 45 / 4；在烧组 InnerEvent 轮次 102（**4.7:1 已合并**）、在等组 480（未合并）且
> `pump.lag` p50 = **183us**（回调正持锁 60ms）。基线（零输入 10s）：`pump.lag` 452 / `pump.stall` 51
> （`msg=InnerEvent` 占 **41**）/ `render.skip` 0 / `callback.slow` 0。
>
> **成立的部分**（就此关闭，无需再验）：D1 派发即返回 + `Enqueued` 分支得证（在等组泵轮 p50 183us，
> 若为 `RanInline` 必然 ≥60ms —— 补上了 core 单测对该分支的零覆盖缺口）；两级高频合并成立（4.7:1）；
> `callback.slow` 的 `wall>=16ms && yields==0` 判据精确命中分叉（只在「在烧」那侧报警）。

**未完成**

- [~] G1 **泵轮内联渲染纳入 `try_lock` 让路：前提已证伪，改动已回退**（2026-11-08 实机验证）：
      原推断是「`render_dirty_window` / `UiMessage::RenderRequest` 两臂一次都没调用 `lock_for_render`，
      故 `render.skip` 不覆盖泵轮内联渲染，在烧组恒 0 属覆盖缺口」。做法是在两臂入口各加一道
      `WidgetFactory::view_lock_free(view_id)` 探针门控（只探测视图锁可用性、进入绘制前即释放，
      不把 `view_ref` 叠进既有 `window → widget_registry` 锁序），复跑三组后**推断被推翻**，两点：
      ① **不存在覆盖缺口**：该路径末尾的 `WidgetFactory::on_dirty_update(view_id).await` 内部**已经**走
         `lock_for_render` → `render_skip("view_busy")`，在等组那 737 条正是从这里产出的；而
         `render_tree_for_view_sync` 画的是 **widget 树**（`windows.read → window.lock → widget_registry.lock`），
         与回调持有的 `ViewRef = Arc<AsyncMutex<Box<dyn View>>>` 是**两把不同的锁**，本就不该由视图锁门控。
      ② **在烧组恒 0 是结构性的**：回调被 `debug_assert!(on_ui_thread())` 钉在泵线程，与泵**交替被轮询**
         （`callback_pump.rs::run_view_queue` 注释），`yields==0` 的自旋从不返回执行器 ⇒ 泵得不到轮询 ⇒
         泵重新拿到控制权时锁必然已释放 ⇒ `try_lock` 必然成功。故加了门控也读不到：在烧组 `render.skip`
         **改前 0 / 改后仍 0**。
      **且改动有害**：在等组把整帧交给视图锁门控后，回调 `await` 让出的 60ms 里每帧都被跳过 ——
      `render.incr` **740 → 6**、`present.surface` **254 → 9**、`render.skip` **737 → 1097**，画面实质冻结，
      直接打掉改造核心保证「回调等待多久，画面照旧按节拍更新」，故改动已全部回退（含临时夹具删净，回退后
      Release 重建通过）。差值表（同一夹具、同一注入参数 480 条滚轮 @60Hz×8s，改前 → 改后）：

      | 读数 | ref | 在烧 60ms | 在等 60ms |
      |---|---|---|---|
      | `render.skip` | 0 → 0 | **0 → 0** | **737 → 1097** |
      | `render.incr` | 844 → 733 | 361 → 321 | **740 → 6** |
      | `present.surface` | 249 → 250 | 229 → 226 | **254 → 9** |
      | `callback.slow` | 0 → 0 | 96 → 86 | 0 → 0 |
      | `pump.stall` | 17 → 20 | 45 → 58 | 4 → 4 |
      | `InnerEvent` 泵轮次数 | 479 → 479 | 102 → 72 | 480 → 480 |

      处置：G1 撤销改造主张（泵轮内联的锁序保持原样，widget 树锁与视图模型锁分离即正解），
      其真实出路转入本章末尾的 G8。
- [ ] G2 **`perf.rs` 对 `render.skip` 的文档语义与实测相反**：注释写「本帧沿用上一帧画面」，实测
      `render.skip` 与 `render.incr` 在「在等」组 **1:1 紧邻**（737 vs 740）⇒ 每帧照画，被跳过的只是
      `WidgetFactory::on_dirty_update` 这类依赖视图模型的收尾步骤。验收 = 注释改成实测口径
- [ ] G3 `UiMessage::SyncViewData` **不参与 `coalesce_mouse_events`**（`request_data_sync` 的注释自陈），
      逐帧/逐包投递会在无界通道积压成一串「数据回推 + 绑定重放 + 渲染」。验收 = 给它一个与脏渲染请求
      同型的按 `view_id` 去重折叠，或给出「高频源必须自带节流」的强制门禁
- [ ] G4 **后台解码线程的回流落点**：`component/widget/image.rs` 的 `spawn_background_decode` 起 `std::thread` 解完后投
      `UiMessage::RenderRequest`，而该臂是**泵轮内联的 sync 全量分支**（含 `win.present()`）——
      即后台回流一落地就在泵轮里同步画整帧（注：依 G1 的实测结论，这条路**不该**用视图锁门控，
      问题不在「没让路」而在「全量帧的成本被压进了泵轮」）。基线 41 条 `msg=InnerEvent` stall 与之同型
      （渲染内联在泵轮里，不是回调拖住的）。验收 = 该回流改投脏渲染（增量）路径，或量化其对 `pump.stall` 的贡献
- [ ] G5 `LoadingTick` 由原生 backend **无条件每 33ms** 投递（desktop
      `platform-desktop/src/lib.rs` 定时器线程；`handle_ui_message` 里 `!matches!(LoadingTick|NotificationTick)`
      的保活门只管 Web 发送侧），与是否有动画在跑无关也占泵轮。验收 = 原生侧同样按 `loading_timer_active` 门控，
      或证明空转成本可忽略并登记不做
- [ ] G6 **`UserEvent` 通道整体不经过 UI 泵**，`pump.lag` 对它们零感知：
      `DestroyWindow`/`DragWindow`/`SetWindowIcon`/`HtmlOp`/`HtmlEvent`/`ImePoll`/
      `RepublishWindow`/`StartupWindowsReady`。它们是「主线程持窗口锁」的另一个互斥面，
      却在现有读数里完全不可见。验收 = 给 `user_event` 臂补同型打点（`pump.user_event`）或明确登记为盲区
- [~] G7 mac 呈现线程口径需按配置分别记录：`HYGUI_METAL_XACT` **未置位**（默认）时
      `presentsWithTransaction(false)` ⇒ `requires_main_thread_present()` 为**假**，`present.surface` 里那
      ~20ms 的 `raster_copy`（2160×1440）是**在 UI 线程内联付掉的**，不存在主线程回投；只有置 `1` 才会
      走 `UserEvent::RepublishWindow`。原线程模型图把后者当成了默认路径 —— 属**文档/图口径修正**，非代码缺陷
- [~] G8 **长回调必须移出 UI 线程（框架能力项）**——**G8-A/B/C 三阶段已交付（2026-11-08）**：
      ① 两段式 API（`background_task::Task`：UI 段 → 后台段 → done 段），见 `core/src/app/background_task.rs`；
      ② 处置分级（`perf::check_admission`：GATE/CB_STATS/advice/callback.blocking/throttled），
         `callback.slow` 从读数补成处置（降级/限流/门禁拒绝），见 `core/src/common/perf.rs`；
      ③ 宏生成 handler 名编译期常量（`HANDLER_XXX: &str`，杜绝字符串拼写错误），见 `macros/src/lib.rs`；
      ④ 组件文档 `documents/background_task.md`，写死「长任务禁止在回调体里同步做」边界。
      **真机补测读数**（同夹具、`HYGUI_PERF=1`、经当时的临时探针走框架派发入口触发；探针属验收脚手架，测完已整块删除）：
      UI 段自身墙钟 `cb_task cb=33~60us`（vs `cb_burn` 200ms，约 4000× 改善）；
      `task.done_latency` p50=43~72us（pr=1 档）/ 15.8~17.2ms（串行光栅档，≤1 帧判据边际达标）；
      洪水 480 帧内 `TaskDone` 未被合并器折叠（447/422 条 done 到场）；stale 路径验证通过。
      **余项**：Web 侧地板（wasm 帧率脚本）未测；`sync.data` 收尾成本在本夹具页量不到
      （无 Table 行模型绑定，需换有 `data:` 绑定的页面复测）；上述两项属后续增量验证，不阻塞本条关闭。
      验收判据「有一条能拦住或转走的框架门禁」已达成（admission 门禁 + Task 转走通道 + handler 名常量配对）。

**验收（整体）**：G1 已按实机数据证伪并回退，其诉求由 G8 接手并交付（G8 为本里程碑核心验收线，
「长回调独占 UI 线程」的框架级处置已落地：admission 门禁 + 两段式 Task + handler 名编译期配对 + 文档）；
G2/G7 是事实口径修正，可先行；
G3–G6 各自独立可验收，允许按数据降级为「登记不做」，但降级时须按维护规则 3 留一行原因。

> 源码锚点：泵轮单轮打点与 `InnerEvent`/`RenderRequest` 两臂见 `huiyu-gui-core/src/app/app.rs`
> （`handle_ui_message` / `handle_inner_event` / `render_dirty_window` / `coalesce_mouse_events`）；
> 判据事实源见 `huiyu-gui-core/src/common/perf.rs`（`callback_slow` 的 `yields==0`、`render_skip`、
> `PumpRound::drop` 同时产出 `pump.stall` + `pump.lag`）；让路侧的 7 个 `lock_for_render` 调用点见
> `huiyu-gui-core/src/ui/widget_factory.rs`；调度器合并与 `MAX_QUEUE_PER_VIEW` 见
> `huiyu-gui-core/src/app/callback_pump.rs`；mac 呈现线程门控见 `huiyu-gui-core/src/window/mac_surface.rs`
> （`requires_main_thread_present`）与 `huiyu-gui-core/src/window/window.rs`（`present` 双路径）。

---

## M24 · 事件冒泡阻断能力（stopPropagation，必要组件按需拦截）（P2）

> 触发来源：**用户诉求**（2026-11-08）——「必要的组件加上阻止事件冒泡」。
> 优先级说明（维护规则 3）：属框架事件能力补全，范围有界、无实测数据驱动，暂定 P2；
> 若后续在真实页面暴露嵌套误触（点内层按钮连带触发外层容器 `@click`）严重影响可用性，可升 P1。

**已交付：E1-E4 核心冒泡阻断通道（Option C，真父链冒泡）** → [归档](RoadmapFinished.md#m24--事件冒泡阻断核心通道option-c已交付部分)

> 机制方向经用户锁定为 **Option C**（非早期的宿主单层上抛 Option A 设想）：给主递归嵌套布局容器
> 补「点后代件连带派发容器同型 `@click`」的**真父链冒泡**（`WidgetRegistry::bubble_events`），
> `stop-propagation` 抑制这次上抛。E1（`Event::stop_propagation` 字段 + 冒泡检测消费）、
> E2（DSL `stop-propagation` 属性 + catalog `UNIVERSAL_ATTRS`）、E3（`global_api` set/clear/
> `stop_current_propagation` 双通道门面）、E4（两通道折叠进同一 `stop_propagation_config`、判据唯一）
> 均已交付并通过无头单测（core 631 passed、workspace test 全绿、wasm check Finished）。
> 完整机制、示例与验收依据见 [RoadmapFinished · M24](RoadmapFinished.md#m24--事件冒泡阻断核心通道option-c已交付部分)。

**未完成项（本期继续跟踪）**

- [ ] N1–N4 必要组件范围圈定（默认为「可被交互父件嵌套的叶子交互件」：基础控件 / 列表族行内件 /
      复合容器内部件 / overlay 常驻层）——**待用户确认是否需对特定组件预设备注阻断**。
      当前交付的是**通用通道**：任何落入主表、有父链的件都可声明 `stop-propagation` 或经
      `global_api` 动态阻断；未预设为任何具体组件默认开启（保持零行为变化）。
- [~] ⑤ 嵌套交互实机手感（点内层只触发内层）——无头单测已钉住「阻断后父层同型 handler 不被调用、
      不阻断时照旧冒泡」，并交付 example 演示页 `ac/bubble_stop`（`.ui`：外层卡片 `VLayout @click` +
      三通道内层按钮——① 不阻断冒泡 / ② DSL 静态 `stop-propagation: true` / ③ 运行期 `stop-propagation:
      {{block}}` 由卡片外开关实时切换，计数经 `{{}}` 绑定回灌）；配套无头自测：`bubbling_tests::
      runtime_binding_blocks_via_set_widget_attr`（core）+ `view::bubble_stop` 2 测（example），四门禁全绿
      （core 632、workspace 全过、example 46、wasm Finished）。真机手感待用户确认。

> 源码锚点：冒泡检测核心 `WidgetRegistry::bubble_events` / `is_bubbling_event` /
> `stop_propagation_config` / `widget_parents` 见 `huiyu-gui-core/src/component/widget/widget_trait.rs`；
> 父链登记见 `huiyu-gui-core/src/ui/widget_factory.rs`（`build_widgets_recursive`）与 DSL 解析
> `parse_stop_propagation`；运行期即时阻断标志与消费见同文件 `CURRENT_PROP_STOP` 及
> `huiyu-gui-core/src/app/app.rs`（点击派发前的 `bubble_events` + 派发循环内 `is_current_propagation_stopped` → break）；
> `Event::stop_propagation` 见 `huiyu-gui-core/src/event/event.rs`；DSL 属性登记见 `catalog.rs`（`UNIVERSAL_ATTRS`）；
> 代码通道门面见 `huiyu-gui-core/src/common/global_api.rs`（`set_widget_stop_propagation` /
> `clear_widget_stop_propagation` / `stop_current_propagation`）。

---

## 已关闭里程碑（指针）

> 以下里程碑整体交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)。
> （M15 的代码已全部交付，待用户实机确认手感后随下次整理整章移入本表。）

- **M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）** → [归档](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)：
  A 组多例（D1 多槽化 / D2 多边内缩 / D3 独立高亮）+ B 组角落停靠（E1 `LayerAnchor` / E2 resize 联动）+
  C 组 overlay（F1 命中优先通道 / F2 事件双轨 / F3 拦截-穿透粒度，2026-10-31）全部交付；无头门禁 6 项进常驻
  （core 304 → 310）。完整记录见 [RoadmapFinished · M18](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)。
- **M17 · 应用层能力下沉（应归框架、却写在 designer/example 的代码）（P2）** →
  [归档](RoadmapFinished.md#m17--应用层能力下沉p2已关闭)：L1–L8 全部交付——L3 后台任务投递原语（`common/task.rs`）/
  L4 Windows DPI 清单烘焙 / L5 语言与文件 IO 去重 / L6 SDK-adb 定位链 / L7 `Event::text()` / L8 `nav_context`
  带载荷导航（L3–L8 2026-10-26/27），L1 `.ui` 有损序列化器 → 框架无损 CST 门面、L2 组件元数据 → 框架 catalog
  （`TOOLBOX`/`TEMPLATES` + 门禁⑨–⑫，均并轨 M9 A1/A2/C1，2026-10-31）。`design.rs` 依「原样搬入 core 不可行」
  结论留在应用侧、仅拆除影子实现。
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
