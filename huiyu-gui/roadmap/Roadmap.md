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

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11、M14 与 P2 的 M10、M12、M13、M16 已交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩真机安装验收=环境阻塞；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（G2 已关闭归档，仅剩 G4 分数缩放的实机回归即可关闭里程碑）
> → **M19 macOS 高分屏渲染性能**（P1；N1 + N4 + T3①–⑥ 已交付，余 N5 现场取证 / T3⑦ 移动端 / T3⑧ 每带开销）
> → **M15 拖拽体系与类 IDEA 交互**（A/B/C 三组 + B1/B2/B3 后续增强已全部交付，余实机手感确认 → 确认后整章归档）
> → **M17 应用层能力下沉**（L3–L8 已交付，余 L1/L2 并轨 M9 A1/A2/C1）
> → **M18 常驻导航层扩展**（A/B 组已交付，余 C 组 overlay F1–F3）
> → **M9 DSL 可视化设计器**（全新绿地大项，周期最长，排最后）。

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
F3/F4 另以 AVD 真机取证（install→launch→screencap），F5「开独立顶层窗口」为桌面 GUI 交互交用户实机确认。

**未完成（编辑器主线：设计器 GUI 交互正确性）**

> **B2/B3/B5/C3/D1/D2/D3 已全部交付（2026-10-30）**；无头可验内核（容器重排/属性表单派生/尺寸位置直操/
> Include 引用图/D3 往返无损）均进常驻门禁（designer 全量 44 测绿）。余下仅 **B1 选中框绘制高亮**（回归风险高
> 待实机走查）与各 GUI 交互项的**用户实机确认**（命中/拖拽手感/交互态试穿）。

- [~] B1 画布实时预览（剩余部分）：引擎层命中反查、CST 画布、**片段→布局树+真实 id 命中索引门面**
      （`build_hitmap_from_fragment`）与 designer 取点接线均已交付——`MouseArea` 覆盖层 `@click` 局部坐标
      → `pick_path_at` 反查选中→刷新属性面板/对象树、`@mousemove` 悬停回报 tag+id；**仍待**选中框绘制高亮
      （需在重建预览区叠加边框，回归风险高，未盲改）；取点像素级对齐（视口尺寸/滚动偏移）交实机确认
- [x] B2 组件树面板（2026-10-30 交付）：`canvas.rs` `move_child`（走 B4 MoveChild 可撤销）+ 包裹层
      容器规则校验（`is_wrapper_container` 读 A2 `catalog::is_container`，非法落点拒动）；designer 视图
      `pages/designer.ui` 与工作台 `main.ui` 大纲 Tree 均声明 `draggable` + `@drop`（`on_tree_reorder`/
      `on_outline_reorder`），点行 `@click` 选中↔画布取点反查双向联动。**无头门禁** = `move_child_reorders_and_undo_restores`
      / `move_child_out_of_bounds_returns_false` / `wrapper_is_container`（画布 3 测）；拖拽/联动为桌面 GUI 交用户实机确认
- [x] B3 属性面板（2026-10-30 交付）：按 A2 `catalog` 元数据（组件专有 + 框架通用去重）为选中节点自动
      派生类型化表单行（`build_prop_rows` + `guess_kind` 前缀标记颜色/长度/枚举/布尔/文本），点行预填当前值，
      编辑「属性值」后 `apply_prop` 实时写回 CST（`set_attr`）+ 刷新大纲/预览。**无头门禁** =
      `build_prop_rows_marks_kinds_and_orders_by_section` / `build_prop_rows_handles_unknown_and_alias`（工作台 2 测）
- [x] B5 布局直接操纵（2026-10-30 交付）：`canvas.rs` `resize_by`/`move_by`（均走 B4 SetAttr 可撤销）+
      `is_layout_managed`/`parent_tag` 区分顺序布局（改尺寸）与自由定位（改位置）；designer 视图 `MouseArea`
      接 `@mousedown`/`@mousedrag`/`@mouseup`（起手选中 + 阈值 2px 连续增量直操），选中态回报布局模式提示。
      **无头门禁** = `parse_px_literal`/`resize_by_modifies_and_undo_restores`/`move_by_positions_free_child`/
      `layout_managed_detection`（画布 4 测）；直操仅设计器视图（工作台无画布 MouseArea），拖拽手感交实机确认
- [x] C3 实时预览运行模式（2026-10-30 交付）：`toggle_run_mode` 翻转画布覆盖层 `canvas_pick` 的 `enabled`
      ——编辑态拦截取点/拖拽，运行态依 `MouseArea` `enabled=false` 不抢占按下的框架语义放行事件给 `preview_slot`
      真实控件，实现同进程「编辑即重解析重绘 + 交互态试穿」；工具条按钮 `{{run_btn_text}}` 切换。跨进程
      `cargo` 重烤全链路为后续增强。交互态试穿为桌面 GUI 交实机确认（已 build + 冒烟无 panic 取证）
- [x] D1 设计器载体（2026-10-30 口径确认）：workspace 成员 `huiyu-gui-designer` 为**纯桌面 bin**
      （`app_main!` 入口 → `desktop_main()`），无 `[features]`、单向依赖 `huiyu-gui`（走 default 桌面 feature +
      tiny-skia 软渲），结构上不进门面 6 平台发布 feature 矩阵；全仓无 `publish=` 门控。发布口径已写入
      `huiyu-gui-designer/Cargo.toml` 注释块；桌面默认 feature 构建即为该载体门禁
- [x] D2 工程视图（2026-10-30 交付）：多文件浏览由 `project::scan_dir` 提供；`Include` 引用图新增于
      `project.rs`——`scan_include_srcs`（纯 char 扫描，支持 `src|file|path:"x"` 与简写 `"x"`，UTF-8 安全）+
      `normalize_include_path`（相对**引用方所在目录**解析，与框架 `tree::include` 展开同义）+
      `IncludeGraph`（`incoming`「正被 N 处引用」/`outgoing`「引用了哪些片段」/`incoming_count`，仅保留指向图内
      真实文件的边、去自环）+ `include_graph_for`（按工程根缓存）。工作台 `refresh_include_refs` 据当前 `.ui`
      填左栏「引用关系 (Include)」Tree（`main.ui`），点行复用 `click_tree_item` 跳转打开。**无头门禁** =
      project 7 测（含非 ASCII 安全 + 入/出边/计数/坏引用/自环）
- [x] D3 最小闭环验收（**里程碑底线**，2026-10-30 交付）：`canvas.rs` `d3_full_flow_roundtrip_is_lossless`
      在真实页 `button.ui` + `form.ui` 上无头走通「打开 → 改属性(B3) → 改尺寸(B5 直操等价) → 撤销全部编辑精确
      还原首次规范化文本 → 保存文本重开-重保存字节幂等 diff-free」主干（往返无损底线契约钉死为常驻门禁）；
      保存落盘由工作台 `on_menu_save`（`std::fs::write`）与 designer `save_canvas` 承担。GUI 逐步点击/示例重烤
      运行看变化为桌面实机走查项（已冒烟启动无 panic）。**验收门禁** = designer 全量 44 测绿

**未完成（F 设备调试工作台余项）**

> 载体即 D1 约定的 workspace 成员 `huiyu-gui-designer`（纯桌面 bin，`app_main!` 入口，UI 全部自家 DSL：
> `huiyu-gui-designer/assets/ui/main.ui` + `view/workbench.rs`）。所有 adb 行为以 OPPO 真机 + AVD 实战
> 验证过的路径为准。首期打包目标固定 `huiyu-gui-example`。

- [x] F3 一键打包→安装→启动（S2，2026-10-30 交付）：`device/pipeline.rs` 流水线状态机
      Idle→Build→Install→Launch（任一步可取消，异常经 Failed/Cancelled 收尾）+ 后台线程编排，
      子进程跑 `cargo run -p huiyu-gui-build --bin cargo-hygui -- android <crate> [--orientation o]`
      （与 `.cargo/config.toml` 的 `hygui-android` 别名同源），逐行 stdout 经帧 tick 回投「编译输出」面板、
      `✗` 高亮错误行；产物 mtime 严格晚于流水线起点（`artifact_fresh` 防旧包误装）；
      `INSTALL_FAILED_UPDATE_INCOMPATIBLE` 自动卸载重装；`crate_name`（构建/产物目录）与 `app_id`
      （applicationId，卸载/monkey 拉起）分离、面板可改。接线 `workbench.rs` 的 `on_build`/`on_run`/`on_stop`
      + `main.ui` 底部工具条。**无头门禁** = pipeline 5 测（阶段往返/新鲜度/安装分类/错误行/双壳目录取新 apk）；
      **真机取证** = AVD `huiyu_avd` 上 `install -r`→`monkey` 拉起→`dumpsys` 见 `topResumedActivity` 为本 app
- [x] F4 截屏预览（S4，2026-10-30 交付）：`device/screenshot.rs` 后台线程 `adb exec-out screencap -p`→
      PNG 校验→落**唯一命名**临时 PNG（穿透框架 `Image` 以路径为键的全局解码缓存，与 F3 唯一性同理）→
      帧 tick 取回写 `{{screenshot_path}}` 绑定 `Image.src`（`fit: contain` 等比缩显）；手动「截屏」+ ≥1s 节流
      「轮询」开关，接 `workbench.rs` `on_shot_refresh`/`on_toggle_shot_poll` + `main.ui` 底部截屏列。
      **无头门禁** = `take_pending` 消费式往返 1 测；**真机取证** = AVD `exec-out screencap` 产有效 PNG
      （sig `PNG` 校验通过、画面为示例应用「示例中心」渲染）
- [x] F5 项目浏览与只读预览「打开为独立顶层窗口」（设计器起点切片，2026-10-30 交付）：
      **core 零回归门面** = `WidgetFactory::register_content_view` + `ContentView`（`View`/`CallbackHandler`
      全默认空实现的运行期内容视图）+ `CONTENT_VIEWS` 侧表，`create_view` 在编译期工厂未命中时回查此表，
      `check_ui_is_window_root` 随之自动识别 `Window` 根；`global_api::register_content_view` 对外转发。
      **designer 侧** = `on_open_preview` 取当前 `.ui` 编辑器实时文本，`ensure_window_root` 规整为 `Window` 根
      （非 Window 则包裹），以自增唯一名登记后 `navigate_to_view` 据此**新开独立顶层窗口**只读呈现；
      `main.ui` 预览面板头部加「独立窗口」按钮。首期不含属性写回/保存/撤销/代码生成（B/C 组范畴）。
      **无头门禁** = core `content_view_tests` 3 测（回查构造/Window 根识别/未注册返 None）+
      designer `ensure_window_root`/`first_effective_line` 2 测；开新窗为桌面 GUI 交互，按本里程碑口径
      「交用户实机确认」，已做 designer 冒烟启动无 panic 取证
- [ ] F6 后续登记不展开：多工程切换、iOS 设备 tab（非 Mac 无 idevice 工具链，仅留位）、
      日志逐行级别染色（需每行 Label 碎片化渲染，待虚拟列表配套）、热重载监视路径修正
      （dev 下 hot_reload 以 cwd 相对路径监视 `designer/main.ui` 命不中，当前仅警告不影响功能）

**E 边界与后续（只登记不展开）**

- 主题 `Theme {}` 块编辑、动画时间轴（PropertyAnimation 曲线）、Scene3D 视口内 3D 编辑、
  设计器 Web 版、多窗口/多页工程向导——均标注后续，待 D3 闭环后另立批次评估。

**建议交付序（未完成部分）**：B3→B2→B5→C3→D1→D2→D3 **已全部交付（2026-10-30）**；里程碑底线 D3 已达成。
编辑器主线仅剩 B1 选中框高亮 + 各 GUI 项用户实机确认。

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

- [x] 副栏迷你标签条页起拖（B1 后续增强，2026-10-30 交付）：副栏页标题拖 = 副栏页序重排（`reorder_split_page`），
      拖回主栏标签条 = 该页合回主栏（`merge_split_back`）；仅重绘不回写模型。详见 `documents/tab.md`。
- [x] Tree 嵌套节点拖入另一节点改父子（B2 一期，2026-10-30 交付）：非根节点拖放按落点三分区
      Before/Into/After 跨父级搬运（`move_node`），含防成环校验与同父级路径校正；结构变化 `Restructured`
      **不回写嵌套模型**，持久化交应用侧 `@drop`。详见 `documents/tree.md`。（根源仍沿用行插入根重排 + 回写不变）
- [x] Table 拖列头改列序（B3 前半，2026-10-30 交付）：表头列拖动 = 可滚组（`FixedColumn::None`）内改列序，
      锁定列不参与，行数据不动；`Restructured` 不回写模型。详见 `documents/table.md`。
- [ ] 拖出窗口浮为独立顶层窗（B1 后续增强）
- [ ] Table 行拖到表头 = 按列分组（B3 后半，本期不展开）
- [ ] 项目树「拖到内容区四缘 = 分屏打开」（C2 登记）：需落点 Tab **拥有内容区**——工作台 `editor_tabs`
      只是 34px 标签带（编辑区为带外共享 `Code`），`drag_split_intent` 在零高内容区恒返 `None`；
      该形态已在示例页 `ac/tab` 用内容型 Tab 完整实装，编辑区容器化（归 M16 S1 同型下钻）后可直接接用
- 不做：OS 拖放首期只进不出（拖出到 OS 登记不做，Web/Android 未接该事件）；拖选区到非文本
  `drop-target` 仍交应用侧 `@drop` 消化；不做跨层/跨窗口吸附与拖出为独立浮窗

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准（无头可验部分）；
B/C 组以设计器与示例工程实机操作可用性为准（交用户确认）；B1 完成即本里程碑核心验收线
（"类 IDEA 标签分屏"对外可用）。

---

## M17 · 应用层能力下沉（应归框架、却写在 designer/example 的代码）（P2）

> 触发来源：用户诉求（2026-10-26）——盘点「本该由框架（core/ui/graphics/common/build）实现、
> 却在应用工程里手写」的代码，登记下沉项。**L3–L8 已交付**（后台任务投递原语 / DPI 清单烘焙 /
> 语言与文件 IO 去重 / SDK-adb 定位链 / `Event::text()` / `nav_context` 带载荷导航）→
> [RoadmapFinished · M17](RoadmapFinished.md#m17--应用层能力下沉p2已交付部分)（含四屏重构与 L1/L2 的关系）。
> 判据（越界线）：能力与具体业务（设备调试、设计器交互编排）无关、任何宿主 app 都需要；
> 或框架已有权威源而应用侧只是复制/影子实现（双份维护必漂移）。
> **边界**：adb 子命令封装、`logcat` 行解析、设备轮询业务逻辑、画布增删改的交互编排等**属应用域**，
> 不下沉；本里程碑只收其中越界的通用件。L1/L2 与 **M9 A1/A2/C1** 是同一目标的两侧——M9 是「框架该长出」，
> L1/L2 是「应用已抢先手搓了影子实现、待框架落地后拆除」，合并推进不重复立项。

- [ ] L1 `.ui` 有损序列化器 → 框架无损 AST + 序列化器（并轨 M9 A1/C1）：
      `huiyu-gui-designer/src/design.rs` 自造了一整套「结构树 ↔ `.ui` 文本」双向逻辑——
      `Prop`/`DesignNode` AST、`ser_props`/`ser_node`/`serialize_fragment` 序列化、
      `node_at_mut`/`flatten_tree`/`describe` 路径定位与展平。tokenizer/parser/AST 的权威家在
      `huiyu-gui-ui/src/tree/`，而应用侧序列化器写死单根 `VLayout` + 固定 4 空格缩进、
      不保留注释/属性顺序/源码位置（与 M9 A1「往返无损」硬目标冲突），本质是与未来框架 C1 序列化器
      **并行运转的第二套**——双份维护、必然漂移，且当前无法对真实 `.ui` 做 diff-free 往返。
      验收 = 框架侧 A1/C1 落地后 designer 删除本地 AST/序列化器改调框架门面；canvas 往返 diff-free
      测试进框架门禁
- [ ] L2 组件元数据目录（属性表/默认模板/事件）→ 框架 catalog（并轨 M9 A2）：
      `design.rs` 的 `PALETTE`（9 条手写清单）+ `make_template`（逐 tag 硬编码默认属性，如 Button 的
      `width:120px`/`background-color:#0a7fd4`）复制了框架 `create_widget` 工厂臂才拥有的「组件能有哪些
      属性、默认值几何、发什么事件」知识。框架组件/属性增减时应用清单不随之同步 → 工具箱与真实能力脱节。
      应由框架 catalog（M9 A2，源=`create_widget` 臂 + `EventType::from_str`，声明宏集中登记 + 一致性单测）
      派生工具箱、默认模板与属性面板选项，落实「零手工同步」。
      验收 = designer 工具箱/模板/属性面板全部读 catalog，仓内不再有手写 `PALETTE`/`make_template`；
      catalog 与工厂臂一致性单测常驻门禁

**建议交付序**：L1/L2 随 M9 A1/A2/C1 主体落地时顺带拆除应用影子实现（不单列排期）。
`design.rs` 依此**留在应用侧**（曾核实「原样搬入 core」不可行：`#[derive(FieldAccessor)]` 展开体引用
`::huiyu_gui::` 门面全路径，在 core 内部无该作用域必编译失败，且该有损序列化器本应被 A1/C1 **替换**而非移植）。

**验收**：L1/L2 以「应用侧删除越界实现 + 框架侧对应门面落地 + 原功能回归全绿」为准，
复用 M9 的 diff-free 与 catalog 一致性门禁。

---

## M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）

> 触发来源：用户诉求（2026-10-27）——在 §3.8 常驻导航层（PersistentLayer / Rail）现有能力基础上，
> 追加三项扩展：**① 多条边同时挂常驻层（多例）② 自由定位 / 角落停靠 ③ 半透明覆盖内容式停靠（overlay）**。
> **A 组（多例 D1/D2/D3）+ B 组（角落停靠 E1/E2）已全部交付** →
> [RoadmapFinished · M18](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分)；
> 余下 **C 组 overlay（F1–F3）**——它要打破贯穿布局/事件的「矩形不相交」前提，故放最后。
>
> **立项时现状缺口（仍是 C 组的施工依据，源码为准）**（`persistent_layer.rs` + `widget_factory.rs` + `app.rs`）：
> ① **全局单例**：`PERSISTENT_SPEC`/`PERSISTENT` 原为进程级单槽，`set_spec` 再调即覆盖——已由 D1 多槽化解决；
> ② **仅四边贴靠**：`Dock` 只有单轴条带，无自由坐标 / 角落 / 二维 extent——已由 E1 `LayerAnchor` 补角落，
> 内部自由矩形仍缺（归 C 组）；
> ③ **强制矩形不相交**：事件路由靠「内容 ≥ dock、常驻 < dock、两层在停靠轴严格不相交」做**绝对坐标双发**、
> 免坐标换算（`inset_layouts` + `app.rs` 双发）——这与「半透明覆盖内容」的诉求**天然冲突**，覆盖态必须改走
> overlay 命中优先通道，不能沿用双发（**C 组要解决的核心**）；
> ④ **高亮映射单播**：`rail_active_key(ui_name)` 是「内容视图 → 单个高亮 key」的全局唯一映射——已由 D3
> 「registry 成员资格守卫」达成按 rail 归属语义，不再污染其它 rail。

**C 覆盖式（overlay）常驻层（打破不相交前提）**

- [ ] F1 overlay 通道接入：覆盖式常驻层**不再**要求与内容矩形不相交，改复用框架既有浮层 z-order 与命中优先
      （`register_overlay` / Overlay 绘制层，见 ReadMe §2.3、§4 浮层与 FloatLayout/Dialog 路径）——
      rail 在上层命中，事件优先派发 rail、被覆盖内容不重复触发；渲染在内容之后叠加（沿用
      `render_persistent_tree_sync` 但走 overlay 绘制序）。
      验收 = 半透明覆盖条带下，点击条带区只触发 rail、点击裸露内容区正常；无双触发/无穿透误命
- [ ] F2 事件模型双轨：把「不相交双发」（贴边让位型）与「overlay 命中优先」（覆盖型）两条路径在同一多例常驻层
      中共存——每个实例按声明（贴边 vs 覆盖）选择去冲突策略；`app.rs` 事件派发按实例策略分派。
      验收 = 同屏并存「左贴边让位 rail（双发）+ 顶部半透明覆盖条（overlay）」交互互不串扰，各自事件语义正确
- [ ] F3 命中/穿透粒度：覆盖层是否吃鼠标（`is_interactive` 门禁、镂空聚光灯可点穿）按需登记，与 §2.3 Mask/scrim
      语义对齐。验收 = 覆盖层可配「拦截 / 仅装饰穿透」两态并生效

**边界与明确不做（本期只登记）**

- 常驻层「运行时拖动 rail 改厚度/换边」已由 **M15 C3**（`layer-dock` / `layer-strip` 把手）交付，不再列为待办。
- 多例上限量、跨窗口常驻层共享（多 `window_id` 各一套）不在本期范围。

**建议交付序**：F1 → F2 → F3（覆盖式最难：先打通 overlay 单实例通道，再做双轨事件分派，最后做穿透粒度）。

**验收**：C 组以「贴边让位 + 半透明覆盖」同屏并存、事件无双触发/无穿透误命的实机交互可用性为准
（交用户确认）。全部完成后回写 ReadMe §3.8「现状与边界」（届时「仅四边 / 单例 / 不相交」三条限制需相应改写）。

> 源码锚点：规格/实例静态与几何派生见 `huiyu-gui-core/src/ui/persistent_layer.rs`；构建/同步/叠加/幂等早退见
> `huiyu-gui-core/src/ui/widget_factory.rs` 的 `ensure_persistent_layer`/`sync_persistent_active`/
> `render_persistent_tree_sync`/`is_persistent`；内容内缩落位与事件双发见 `huiyu-gui-core/src/app/app.rs`
> （`inset_layouts`/`place_rail_layouts` 调用点、`rail_id` 双发、`handle_window_resize`）；overlay 命中优先范式参照
> `documents/float_layout.md`、`documents/mask.md` 与 `widget_factory.rs` overlay 注册路径；活样板
> `huiyu-gui-designer/{assets/ui/rail.ui, src/view/rail.rs}`、装配点 `huiyu-gui-designer/src/main.rs::configure`。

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

## 已关闭里程碑（指针）

> 以下里程碑整体交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)。
> （M15 的代码已全部交付，待用户实机确认手感后随下次整理整章移入本表。）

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
