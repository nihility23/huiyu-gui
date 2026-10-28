# Huiyu GUI Roadmap

> 本文件是**进行中**路线图的唯一维护处；[ReadMe §12](../../ReadMe.md#12-roadmap) 仅留摘要链接。
> 已完成基线与已关闭里程碑全部归档于 **[RoadmapFinished.md](RoadmapFinished.md)**（本文件对应位置只留指针）。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11、M14 与 P2 的 M10、M12、M13 已交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩真机安装验收；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（G2 已关闭归档，仅剩 G4 分数缩放的实机回归即可关闭里程碑）
> → **M15 拖拽体系与类 IDEA 交互**（框架级新基座，A 组可先行独立交付，B/C 组价值随 M9 放大）
> → **M16 Splitter 容器化与多面板分隔**（组件级快赢项，与 M15 解耦可穿插先行）
> → **M17 应用层能力下沉**（designer/example 越界手写的通用件回收进框架，L1/L2 并轨 M9）
> → **M9 DSL 可视化设计器**（全新绿地大项，周期最长，排最后）。

---

## M6 · 平台扩展（P2）

> 触发来源：用户诉求（2026-10）

- [ ] iOS 真机可交付：`huiyu-gui-platform-ios` 在既有两段式打包基础上补齐真机运行与交互事件接通；
      验收 = 真机安装运行 + 鼠标/触摸联动
- [~] Android 真嵌 WebView（原 M7#13 转入）：**方案与实现代码已交付**——放弃 wry（其 Android 后端
      要求 AppCompatActivity 且单 Activity 单 WebView，与 NativeActivity + 自绘画布 + 多句柄叠加冲突），
      改为 JNI 直嵌框架自带 `android.webkit.WebView`：Java 桥 `HuiyuWebview`（壳模板 + example 已同步，
      WebView 挂 content 父容器、SurfaceView 挖洞保证恒在画布之上，叠加语义同桌面）；Rust 侧
      `platform-android/webview.rs`（`sys-webview` feature 门控，门面 `webview` 已转发 android、
      example android 已开启）；manifest 补 INTERNET。
      **2026-10-24 修复（白屏根因）**：`with_bridge` 误把 `activity_class`（= `HuiyuActivity` 运行期类）当
      调用目标，而 `upsert` / `setBounds` / `evaluate` 等静态桥方法全部声明在 `HuiyuWebview` 上 →
      每次调用 `NoSuchMethodError`、被 `with_bridge` 吞成一条 warn，WebView 从未创建（现象 = Html
      区域只剩占位底色，观感即白屏）。改为经 Activity 的 `ClassLoader.loadClass` 取桥类：native
      线程 `FindClass` 只认 boot classloader，字符串类名同样取不到应用类，二者都不能用。
      **2026-10-24 桌面 Html 回归已取证**（真实站点 + 事件回投三条硬证据）：启动中心 →「Html 网页嵌入」
      载入 baidu.com 完整渲染（新闻/登录/搜索框均出），日志依次出现
      `@load state=finished`、`@evalresult result="百度一下，你就知道"`（「取回标题」按钮）、
      `@message msg=你好，来自网页 JS 的 IPC 消息`（网页 JS → Rust 回投）。
      **Android 真机安装验收 = 环境阻塞**（非代码缺口）：本机无 `x86_64-linux-android` 编译目标、无
      `cargo-ndk`、Android SDK 下无 `ndk/` 目录，而唯一 AVD 是 x86_64/google_apis_playstore →
      既出不了包也装不上；aarch64-linux-android 编译已验证（2026-10-24）

---

## M8 · Scene3D 3D 渲染能力完善（P2，进行中）

> 触发来源：用户诉求（2026-10）。第一至十二档交付、实机补修与实机取证记录已归档 →
> [RoadmapFinished · M8 已交付部分](RoadmapFinished.md#m8--scene3d-已交付部分第一至十二档--实机补修里程碑仍在进行)。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

**未完成**

- [x] ~~G2 可选 MSAA~~：**已交付 + 后端矩阵实机取证完毕，记录归档**（第十一档交付、第十二档取证）——
      `instance_from_env()` 修正「全仓从不读 `WGPU_BACKEND`、指定后端被静默忽略」的前置缺口；
      Vulkan/DX12 各 59/59、GL 下 Scene3D 因 naga 不支持 depth `textureLoad` 整体不可用（与 MSAA 无关）、
      `HYGUI_DISABLE_MSAA=1` 降级链路实测有效 → **G2 就此关闭**
- [~] G4 分数缩放：**折算单源化 + headless 验收（第十一档）与实机 200% 取证（第十二档）均已归档**
      （`rect=[248,235,320,240]` → 物理 640x480、scissor=(496,470,640,480) 精确，被 clip 视口
      1790+4=1794 ≤ 1795 无越界）。
      **剩余 = 真机项**：Windows 125%/150% 分数缩放（需用户侧改系统显示缩放后复跑
      `Scene3D 视口 #N 合成` 日志，核对 `scale=` 与 scissor 折算是否仍精确）与 Android/iOS 高分屏
- [ ] E3 glTF 骨架动画——**明确不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

**建议交付序**：~~C4~~（已交付 → RoadmapFinished M8 第三档）→ ~~C3~~（已交付 → RoadmapFinished M8 第四档）→ ~~D3~~（已交付 → RoadmapFinished M8 第五档）→ ~~B3~~（已交付 → RoadmapFinished M8 第六档）→ ~~F4~~（已交付 → RoadmapFinished M8 第七档）→ ~~E1~~（已交付 → RoadmapFinished M8 第八档）→ ~~F2~~（已交付 → RoadmapFinished M8 第九档）→ ~~F5~~（已交付 → RoadmapFinished M8 第十档）→ ~~G2 + G4~~（已交付 → 第十一档；实机取证 → 第十二档）→ 其余按需。

**交付进展（2026-10-24）**：G2、G4 的代码/单测/示例/文档已全部交付并归档（第十一档），实机取证也已完成并
归档（第十二档）。回归门禁：`cargo check --workspace --all-targets` 全绿、
`huiyu-gui-render-wgpu --features 3d` 59/59、`huiyu-gui-core --features 3d` 104/104。
**尚待（仅剩真机项）**：G4 的 Windows 125%/150% 分数缩放与 Android/iOS 高分屏实机回归；
该项取证后即可关闭 M8 并归档。

**验收**：各子项以行为可见 + 单测/headless 回读 + 三配置 check 全绿为准；全部完成或明确不做后关闭里程碑
（关闭时本章整节移入 RoadmapFinished，此处留指针）。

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

**A 反解与元数据基座（一切的前提）**

- [ ] A1 `.ui` 无损 AST：现 tokenizer/parser（`huiyu-gui-ui/src/tree/`）只产出丢弃位置的求值树，
      需补**源码区间（行列）、注释附着、属性原始顺序**三类保真信息；Include 展开发生在其后
      （设计器编辑未展开原文，展开树仅用于预览）。
      验收 = `parse → serialize` 对 `huiyu-gui-example/assets/ui/ac/*.ui` 全集字节级 diff-free 回归测试
- [ ] A2 组件元数据注册表（catalog）：逐 tag 登记——可构造性、可容纳子标签集、属性表
      （名称/值类型/枚举域/默认值/单位）、事件表（`@event`）、绑定约定（`{{field}}`/`$field`）。
      权威源 = `create_widget` 工厂臂 + `EventType::from_str`；登记方式=Rust 侧声明宏集中声明 +
      **一致性单测**（catalog 属性与工厂臂 attr_keys 逐项比对，防漂移）。
      验收 = 50+ DSL 组件全量登记、一致性测试进常驻门禁
- [ ] A3 示例模板索引：`huiyu-gui-example/assets/ui/ac/*.ui` 整理为可按组件/场景检索的片段库（页内节级切分 + 标签登记），
      供设计器「插入现成示例」；验收 = 每组件至少一个可直插片段

**B 编辑器核心**

- [ ] B1 画布实时预览：设计器**用本框架渲染被编辑的 `.ui`**（自举 dogfooding，预览即运行时），
      点击命中反查 AST 节点（复用 registry 命中链）、选中框高亮、悬停显示 tag+id
- [ ] B2 组件树面板：Tree 组件展示层级，与画布选中双向联动；拖拽重排且实时校验 A2 容器规则
      （非法落点拒绝并提示）
- [ ] B3 属性面板：按 A2 元数据自动生成表单——字符串/数值(带单位)/颜色(拾色器)/枚举(下拉)/布尔分组渲染，
      `@event` 绑定从视图模型 `#[callback]` 清单下拉选择；编辑实时写回 AST 并刷新画布
- [ ] B4 编辑操作与撤销：插入/删除/复制/粘贴组件，全部操作走**命令模式**作用于 AST，
      统一 undo/redo 栈；验收 = 任意操作序列撤销到任意中间态且往返无损不破
- [ ] B5 布局直接操纵：画布内拖动位置与调整尺寸（Box/绝对布局），`match_parent`/`wrap_content`/
      百分比/`weight` 的可视化切换指示，对齐参考线与间距提示；布局容器（HLayout/VLayout/Grid）
      以预览态呈现子件排布而非真实坐标堆叠

**C 代码生成与往返**

- [ ] C1 `.ui` 序列化器：AST→文本，保留原文件缩进/空行/注释位置，新增节点按项目统一风格落盘；
      验收 = 打开→保存→再打开字节级 diff-free（与 A1 同一测试基线扩展）
- [ ] C2 ViewModel 骨架生成：从 `.ui` 的 `{{field}}`/`$field`/`@event` 反推并生成/更新
      `#[view("x.ui")]` 结构体字段与回调桩（缺失的 `#[callback]` 方法补 `todo!` 骨架），
      与既有模型字段冲突时只提示不覆盖
- [ ] C3 实时预览运行模式：编辑即重解析重绘预览窗（同进程路径先行），支持交互态试穿
      （hover/点击/事件回调断点提示）；跨进程 `cargo` 重烤全链路为后续增强

**D 工程化接入**

- [ ] D1 设计器载体：新 workspace 成员 `huiyu-gui-designer`（仅桌面 feature，复用
      core + platform-desktop + `gpu`），`app_main!` 入口；不进门面发布 feature 矩阵
- [ ] D2 工程视图：assets 目录多文件浏览、`Include` 引用图（被引片段跳转与"正被 N 处引用"提示，
      防止误改公共片段）
- [ ] D3 最小闭环验收（**里程碑底线**）：在 ≥2 个真实页面（建议 `button.ui` + `form.ui`）走通
      「打开→选中→改属性→挪位置→保存→重开 diff-free→示例工程重烤运行看到变化」全流程

**E 边界与后续（只登记不展开）**

- 主题 `Theme {}` 块编辑、动画时间轴（PropertyAnimation 曲线）、Scene3D 视口内 3D 编辑、
  设计器 Web 版、多窗口/多页工程向导——均标注后续，待 D3 闭环后另立批次评估。

**F 设备调试工作台（类 HBuilder 真机调试，先行批次，2026-10-25 启动）**

> 载体即 D1 约定的 workspace 成员 `huiyu-gui-designer`（纯桌面 bin，`app_main!` 入口，
> UI 全部自家 DSL：`huiyu-gui-designer/assets/ui/main.ui` + `view/workbench.rs`）。所有 adb 行为以
> OPPO 真机 + AVD 实战验证过的路径为准。首期打包目标固定 `huiyu-gui-example`。

- [x] F1 设备自动发现（S1，2026-10-25 交付）：adb 定位链 Rust 复刻打包脚本候选顺序
      （手填覆盖 > `ANDROID_HOME`/`ANDROID_SDK_ROOT` > `%LOCALAPPDATA%\Android\Sdk` > 各盘根
      `X:\Android\Sdk`，非 Windows 退 `$HOME/Android/Sdk`）；`adb devices -l` 2s 轮询，USB/
      模拟器/无线 mDNS 三形态统一列表（含离线归组置灰）；无线配对/连接向导（弹窗端口每次
      会变、主页面连接端口分流等实战结论写进错误文案）；游标选台/卸载（先 force-stop 再卸）。
      全部 adb 调用走后台线程 + 帧 tick 回投（ui 零阻塞）。验收 = devices 解析三形态单测绿 +
      真机无线句柄/AVD 同列实时刷新（交用户确认）
- [x] F2 实时 logcat 流（S3，2026-10-25 交付）：独立线程 `adb -s <dev> logcat -v time
      [tag:V *:S]`，代际号控流（换台/重启即杀旧流）；环形缓冲 5000 行、单屏 150 行 + 有新行
      才产快照的节流；tag/级别/关键字三重过滤（缓冲存原文，改过滤即时生效）；暂停 = UI 冻结
      跟随、采集继续，恢复一次追平；进程退出自动重连 ≤3 次并留痕；缓冲保存导出文件。
      验收 = 级别解析/过滤/节流/暂停追平单测绿 + 真机弹键盘日志实时滚动（交用户确认）
- [ ] F3 一键打包→安装→启动（S2）：流水线状态机 Idle→Build→Install→Launch（任一步可取消），
      子进程跑 `cargo hygui android --release [--orientation 下拉]`，stdout 逐行回投「构建输出」
      页签并高亮 Error；产物 mtime 必须晚于流水线起点（防旧包误装，真机踩过的坑）；
      `INSTALL_FAILED_UPDATE_INCOMPATIBLE` 给一键卸载重装；包名设置面板可改。验收 = 选中手机
      点一次完成全流程，拔线/熄屏场景报错可读
- [ ] F4 截屏预览（S4）：`adb exec-out screencap -p` → PNG 解码 → Image 组件等比缩显，
      手动刷新 + 可选 1s 轮询开关。验收 = 画面与手机一致
- [ ] F5 项目浏览与只读预览（设计器起点切片）：左侧 Tree 扫描 `assets/**/*.ui`（工程根可切）；
      选中显示原文 + 组件树解析视图（仅层级/tag/id，用现有求值树，规避无损 AST 依赖）；
      「打开预览」把单 `.ui` 作独立顶层窗口（如需运行时注册任意 .ui 的 core 门面函数，
      属零回归增量）。首期明确不含：属性编辑写回/保存/撤销栈/代码生成（B/C 组范畴）
- [ ] F6 后续登记不展开：多工程切换、iOS 设备 tab（非 Mac 无 idevice 工具链，仅留位）、
      日志逐行级别染色（需每行 Label 碎片化渲染，待虚拟列表配套）、热重载监视路径修正
      （dev 下 hot_reload 以 cwd 相对路径监视 `designer/main.ui` 命不中，当前仅警告不影响功能）

**建议交付序**：F1–F2（已交付）→ F3 → F4/F5；编辑器主线 A1 → A2 → B1 → B3 → C1 → B2 → B4 →
B5 → C2 → C3 → D1–D3（A1/A2 是一切的地基；B1 提前到 C1 之前是为了用「预览正确性」反向校验 A 组；
F 组与 A–C 组无依赖，按用户诉求先行）。

**验收**：A 组以 diff-free 往返与一致性单测为准（无头可验）；B/C 组以设计器实机操作可用性为准
（交用户确认）；D3 全流程通过即里程碑最低验收线；F 组以真机（OPPO 无线 + AVD）双目标实操
可用性为准，F1/F2 单测进常驻门禁。E 组与 F6 不计入本期验收。

---

## M15 · 拖拽体系与类 IDEA 交互（P2）

> 触发来源：用户诉求（2026-10-26）——优化拖拽等交互，对齐 IntelliJ IDEA 的拖拽能力
> （标签页拖出分屏、项目树/列表行拖拽重排、组件箱拖入画布等）。
>
> **现状缺口**（源码为准）：框架**没有内部拖拽（DnD）子系统**——`EventType` 无
> `dragstart/dragover/drop/dragend` 事件族（`event.rs` `from_str` 全集不含拖拽语义）；
> 既有"拖"能力全部是**组件内自理**的局部实现：FloatLayout 拖拽吸边、SwipeLayout 横滑、
> ScrollView 滚动、Canvas `@mousedrag`、Splitter 拖动，彼此不可组合，无统一的拖拽源 /
> 落点命中 / 幽灵影像 / 插入指示线。故必须先建基座（A 组），再组件接入（B 组），
> 最后到 IDE 场景（C 组）。

**A 拖拽基座（一切的前提）**

- [ ] A1 拖拽事件族与语义：`EventType` 新增 `DragStart / DragOver / Drop / DragEnd` 四变体，
      `from_str` 同步映射（DSL `@dragstart/@dragover/@drop/@dragend`，注册与派发链复用
      `callback_handlers`，见 ReadMe §11.5，无需新登记点）；起拖阈值（按下后移动超 ~4px
      才判定为拖，与既有点击判定同源）；Escape / 移出窗口取消拖拽。
      验收 = 事件时序单测（start→over×N→drop 或 dragend 收尾）、慢点/快点不误触发
- [ ] A2 注册表层拖拽总线：`WidgetRegistry` 鼠标移动链识别"拖拽进行中"（扩展既有
      `dragging_widget_id`，避免与 FloatLayout/Splitter 自理拖拽冲突——被识别为 DnD 的
      组件类型显式白名单），每帧命中候选落点组件（含 ScrollView/Tab 内部下钻，复用
      `is_interactive` 能力门禁范式），落点高亮经 Overlay 层绘制幽灵影像；悬停容器边缘
      自动滚动（tick 驱动）。
      验收 = FloatLayout/SwipeLayout/Scrollview/Splitter 既有回归全绿（零回归硬线）+
      跨容器落点命中单测
- [ ] A3 组件接入协议：DSL 声明 `draggable: true` / `drop-target: true`（create_widget 分支
      读取 + `set_attr` 运行期可绑，两处都接——遵循 ReadMe §11.3 双路径铁律）；`Event` 拖拽
      载荷携带源组件 id、`item_index/item_data_any`（行数据）；List/Tree/Table/Tab 首批接入。
      验收 = List→Tree 跨组件拖一行，`@drop` 回调拿到完整行数据（downcast 回原结构体）

**B 组件级拖拽交互（类 IDEA 行为）**

- [ ] B1 Tab 拖拽排序与分屏：拖动 TabBar 标签实时插入位指示、松手重排；拖标签到内容区
      四缘/中心落点即**嵌套 Tab 分栏**（左右/上下 split，IDEA editor split 同款语义，
      结构上是把被拖 TabPage 包进新 Tab 容器——DSL 无原生 Dock，分屏由嵌套 Tab 表达）；
      拖出窗口浮为独立顶层窗（复用 Window 根开窗路径）列为后续增强。
      验收 = 设计器/示例页实测排序+分屏+合回，往返不破坏数据绑定
- [ ] B2 List/Tree/Table 行拖拽：行内重排（插入线）、Tree 节点落入改父子（复用 M9 B2 的
      容器规则校验思路：非法落点拒绝并提示）；Table 行拖到表头=按列分组占位登记不展开
- [ ] B3 OS 跨应用拖放（桌面优先）：接入 winit 窗口级文件拖放事件（DroppedFile 系），
      首期只做**只进不出的 Drop 目标**——文件拖入窗口 → 组件/视图 `@drop` 回调携带路径
      （IDEA "拖文件进编辑器"最小链路）；拖出到 OS 登记不做（平台差异大）
- [ ] B4 文字选区拖拽（登记后续）：TextArea/RichEditor 选区同控件拖动、跨控件复制——
      依赖 A3 且文本控件命中链复杂，本里程碑不排期

**C IDE 场景接入（huiyu-gui-designer，与 M9 协同）**

- [ ] C1 组件箱拖入画布：palette List 行拖到设计器预览落点插入组件（M9 B1 画布命中反查
      AST 后即为落点；在 M9 A/B 组就绪前，可先落「拖到 preview_slot 区域→追加进画布
      节点树」的简化版，走既有 `update_region` 片段注入）
- [ ] C2 项目树文件拖到编辑区：Tree 节点拖到中心 Tab 标签条/四缘 → 打开文件 / 分屏打开
      （依赖 B1 + B3 的落点路由）
- [ ] C3 可停靠面板范式：侧面板/底部输出面板拖缘改尺寸与停靠位（Qt Creator 工具窗风格）
      ——依赖 B1 分屏机制验证成功后再立项，本期仅登记

**建议交付序**：A1 → A2 → A3 → B1 → B2 → B3 → C1 → C2；B4/C3 登记不展开。
A 组与 M9 无依赖可先行独立交付；C 组随 M9 B1 就绪后合流。

**验收**：A 组以事件时序/命中单测 + 既有拖拽组件全量回归门禁为准（无头可验部分）；
B/C 组以设计器与示例工程实机操作可用性为准（交用户确认）；B1 完成即可对外宣称
"类 IDEA 标签分屏"能力，作为本里程碑核心验收线。

---

## M16 · Splitter 容器化与多面板分隔（P2）

> 触发来源：用户诉求（2026-10-26）——优化 Splitter，支持方向与多条可拖拽分隔条等。
>
> **现状缺口**（源码为准，`splitter.rs` + `create_widget` "Splitter" 臂）：
> `direction: horizontal|vertical` **已实现**（非缺口）；真正欠缺的是——
> ① Splitter **不容纳子组件**：`first/second_panel_rect` 无人消费，面板只是硬编码
> `rgb(42,42,48)` 背景矩形，拖拽无法改变真实内容区；
> ② 仅**单条**分隔条、二段面板；约束只有 `min-ratio/max-ratio` 比例，无 px 下限；
> ③ 拖拽过程**不派发事件**：仅按下瞬间在 registry 派发一条 `@change`（值=按下时 ratio），
> 拖动连续变化与抬起定值均无通知；
> ④ 无 `BindableWidget`/`set_attr` 覆写：`ratio` 等属性**不支持 `{{field}}` 数据绑定**，
> View 无法程序化改比例；
> ⑤ 面板/分隔条配色硬编码（违反「禁硬编码底色」惯例），未走主题。
> 既有约束不得破坏：拖拽重绘**必须保持全量重绘**（增量渲染因 `as i32` 截断致残留轨迹，
> 已定案移除）；ScrollView/Tab 内转发链路（`find_drag_candidates` 白名单等四处接线）已通，
> 改造需保持零回归。与 M15 关系：Splitter 属指针跟随的"自理拖拽"，不是 DnD
> （源-落点）语义，二者解耦；M15 A2 扩 `dragging_widget_id` 时须兼容 Splitter 既有白名单。

- [x] S1 容器化（核心前提）：**已交付（2026-10-28）**——`Splitter` 参照 Dialog 内部持有范式
      容器化：新增 `SplitterChild`/`children`/`focused_child`/`pending_events`；DSL 子件经
      `build_children` 构建（`SplitterPanel` 显式标签按序映射面板 0/1，隐式取前两子、布局容器展开），
      `relayout` 按当前面板矩形重排（固定高占位 + 权重分剩余），拖拽/绑定改比例自动重排；
      交互下钻全部接线：按下（命中条优拖拽、否则 `hit_content_child` 分发 Input/TextArea/Button/
      CheckBox/Switch/Radio/Slider）、拖拽快/慢两路子件转发、抬起子件复位、字符/按键/IME 预编辑
      与提交/光标闪烁 tick/软键盘类型/焦点探测均路由到聚焦子件；子件冒泡经 `take_pending_events`
      回收（CheckBox/Switch 用 bool 值防陈旧模型回推）；绑定穿透：`register_dialog_inner_bindings`
      同款登记 Splitter 子件 + `set_widget_attr` 兜底下钻 + `get_input_bindings` 回写 + List/Tree/
      Table 数据注入下钻；重建状态保持：resize 整树重建前快照各 Splitter 比例、重建后回注
      （同 scroll_offsets 范式），子件绑定态经 attr_bindings 重放穿透恢复。
      验收：splitter 9 单测全绿（新增隐式双面板映射/面板标签归属/穿透设属性+比例重排）+
      core 全量 99 通过（仅 `audio_host` AAC 既有失败与本项无关）；示例页真机交互验收 = 交用户确认（交互类）
      > 已知限制（登记）：子件 hover 高亮不转发（镜像 Dialog 行为）；Tab 内容器（CachedWidget）内嵌
      > Splitter 仍无 DSL 事件派发（历史现状，非本次引入）；Splitter 内嵌子件的滚动偏移未纳入重建快照。
- [x] S2 多条分隔条多面板：**已交付（2026-10-28）**——几何模型从「单一 `split_ratio` · 二面板」泛化为
      「`boundaries: Vec<f32>` 边界向量 · N 面板（= 条数+1）」，`split_ratio` 保留为当前拖拽/首条镜像（
      N==2 与旧语义逐字兼容，registry @input/@change 引用点零改动）；新增 `panel_count`/`default_boundaries`/
      `panel_min_px`/`dragging_bar`/`hovered_bar`/`last_bar_press` 字段。`build_children` 支持 N 面板：
      声明 N 个 `SplitterPanel`（或隐式每个直接子件各占一面）→ N−1 条，初始均分、声明 `ratio` 则首条取该值；
      每面板读 `min-width`（水平）/`min-height`（垂直）px 下限。`bar_bounds(i)` 逐条夹取（相邻条不交叉
      + 面板 min px + 二面板全局 min/max ratio 取更严者）；`panel_rect(j)`/`bar_rect_at(i)`/`hit_bar` 按索引取几何，
      `relayout`/`render_full`/`render_bar_at` 遍历全面板与全条（拖拽中条=primary、悬停条提亮）。交互：按下命中条
      记 `dragging_bar` 起拖、同条 350ms 内再按→**双击复位** `default_boundaries[i]`（消费不起拖）；`set_boundaries`
      批量回注；重建快照/回注升级为全边界向量（`get_all_splitter_ratios`→`Vec<(u64,Vec<f32>)>`）。
      验收：splitter **13 单测全绿**（新增三面板均分/两条独立拖拽不交叉/双击复位/min px 夹取）+
      core 全量 103 通过（仅 `audio_host` AAC 既有失败与本项无关）+ example 编译干净（三面板横分示例页）；
      真机逐条拖拽/双击复位/子件交互验收 = 交用户确认（交互类）
      > 面板折叠/展开按钮（IDEA 工具窗风格）登记为后续增强；运行期动态改 `direction` 不重解面板 min px 键
      > （构建时按当时方向已解，属边缘场景）；Splitter 内嵌子件滚动偏移仍未纳入重建快照（同 S1）。
- [x] S3 事件与数据绑定：**已交付（2026-10-28）**——`Splitter` 加 `#[derive(BindableWidget)]` 并覆写
      `set_attr`（`ratio`/`min-ratio`/`max-ratio` 带区间夹取、`direction` 解枚、`bar-thickness` 走派生宏；
      create 臂静态读 + 绑定 `set_attr` **两处都接**，遵循 ReadMe §11.3）；事件语义修正——拖动实时派发
      `@input`（比例变化才发，顶层快/慢两路 + ScrollView 内部路径均覆盖），抬起派发 `@change`（定值），
      按下不再发 `@change`；View 可经 `ratio: {{split_ratio}}` 绑定回写程序化复位。
      **附带硬化**：`set_split_ratio`/`update_ratio_from_position`/`set_attr` 统一走 `effective_bounds`，
      维持 `min_ratio ≤ max_ratio` 不变式，修掉 DSL 误配 min>max 时 `clamp` panic 的潜在崩溃。
      验收：`huiyu-gui-core splitter` 4 单测全绿（夹取/重夹/方向解枚/bar-thickness 绑定）+
      core 全量回归无新失败（仅 `audio_host` AAC 既有失败与本项无关）+ `example --all-targets` 编译干净；
      示例页实拖可用与绑定回写生效= 交用户确认（交互类）
      > 备注：Tab 内容器内嵌 Splitter 历来无 DSL 事件派发（非本次引入，无回归）；如后续需同语义
      > 需给 TabControl 补 pending_events 冒泡，随 S1 一并评估
- [ ] S4 方向增强（双向混合）：单控件双向混排**明确不做**（由嵌套表达）——验证横竖
      Splitter 互相嵌套即可拼 L 形/T 形布局（S1 就绪后属示例级工作，含 ScrollView 内
      嵌套回归）；验收 = 一个示例页呈现三层嵌套四区域布局且各条拖拽互不干扰
- [x] S5 样式主题化：**已交付（2026-10-28）**——去除 `splitter.rs` 硬编码底色：新增 `background_color: Option<ColorStyle>`
      与 `bar_color: Option<Color>` 字段（经 `BindableWidget` 派生宏自动绑定 `background-color`/`bar-color`）；
      render 改为「DSL 覆写优先 + 主题派生兜底」——面板走 `theme.surface_color`、分隔条走 `theme.border_color`，
      悬停/指示点由条色朝白混色派生（`lighten` 助手）、拖拽态仍呈 `theme.primary_color`；
      `create_widget` "Splitter" 臂同步显式读取两属性（双路径铁律）。验收 = splitter 6 单测全绿（新增两条覆写用例）。
      > 未决子项（登记）：悬停光标形状（col-resize/row-resize）依赖平台层光标 API，本项未含，仍作高亮反馈。

**建议交付序**：S1 → S2 → S3 → S4 → S5（S1 是一切的地基：不容器化则多面板/事件值都无意义）。

**验收**：S1–S3 以示例页实拖可用 + 既有 Splitter 在 ScrollView/Tab 内转发回归全绿为准；
S4 以嵌套示例可跑为准；拖拽残留轨迹回归专项确认（任何重绘优化不得回到增量路径）。

---

## M17 · 应用层能力下沉（应归框架、却写在 designer/example 的代码）（P2）

> 触发来源：用户诉求（2026-10-26）——盘点「本该由框架（core/ui/graphics/common/build）实现、
> 却在应用工程里手写」的代码，登记下沉项。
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
- [x] L3 后台任务 → 帧 tick 回投基座 → 框架并发投递原语：
      `device/mod.rs`（`run_in_bg`/`PENDING_MSG`/`take_pending_msg`/`ensure_polling`/
      `DEVICES_DIRTY`+`take_devices_dirty`）与 `device/logcat.rs`（代际号 `GEN`/累计计数 `TOTAL`/
      交付位 `SENT`/`snapshot` 节流）各写一套「后台线程 → 进程级 static 缓存 + 原子脏标记 →
      `FrameAnimation @triggered` → tick 取回写字段 → 框架重绘」的样板；`example/usb.rs` 注释自陈
      「同法」——同一模式已在 ≥2 个应用各自独立复刻。框架有 `FrameAnimation` 与 `update_region`，
      却缺「后台任务结果投递回指定视图字段/槽、内置脏标记与节流」的结构化原语，逼每个 app 手搓
      线程 + static + 代际号 + SENT 节流。
      验收 = 框架提供通用异步任务投递门面（spawn→结果回投视图字段，含无变化早退/节流），
      designer+example 迁移后删除自造 `run_in_bg`/快照节流样板
      > ✅ 已交付（2026-10-26）：新增框架原语 `huiyu-gui-core/src/common/task.rs`
      > （`spawn`→FIFO 队列→`take_result`/`take_all_results`，panic 安全、wasm 下 `spawn` no-op），
      > 经 `huiyu_gui::core::common::task` 可达。designer 删 `run_in_bg`/`PENDING_MSG`/`take_pending_msg`
      > 改调 `task::spawn`/`task::take_result`；example/usb.rs 删 `IO_RESULT`/`IO_DONE`+`thread::spawn`
      > 样板改调同原语。**边界**：设备轮询（`ensure_polling`/`DEVICES_DIRTY`）与 logcat 流（代际/节流）
      > 属域内 adb 高频持续协议，保留在 designer 自管；primitive 不代管重绘（沿用既有帧 tick 排空）。
- [x] L4 Windows DPI 清单烘焙 build 脚本 → 框架构建助手：
      `huiyu-gui-designer/build.rs` 与 `huiyu-gui-example/build.rs` 逐字复制同一段
      「Windows/MSVC 下 `/MANIFEST:EMBED` + `/MANIFESTINPUT` 注入 Per-MonitorV2」逻辑
      （designer 注释自陈「与 example 同源」）。DPI 感知是框架交付基线，不该每个桌面 bin 手抄链接器咒语
      ——漏抄即多屏缩放错乱。应由 `huiyu-gui-build`（或 `app_main!` 构建约定/脚手架模板）统一提供。
      验收 = 两 app crate build.rs 删除复制体改调框架构建助手；多屏 DPI 行为不回退
      > ✅ 已交付（2026-10-26）：新增 `huiyu_gui_build::embed_windows_dpi_manifest()`（lib 层，见
      > 本 crate `src/lib.rs`），designer/build.rs 收缩为一行调用（经 `[build-dependencies]` 引入
      > 仓内 `huiyu-gui-build`，仅 std）。多屏 DPI 行为不回退（判据/命令逐字同源）。
      > **边界（架构约束）**：脚手架复制给下游独立 crate 的 `rust-template/build.rs`（含 example 现用副本）
      > 必须保持**自包含内联**——工具 `ensure_compile_inputs` 只写模板、不注入 `[build-dependencies]`，
      > `cargo install` 场景下游拿不到本 lib，故不能改调；这条「模板内联 / 仓内 crate 调 lib」的双轨是
      > 有意为之，非遗留重复。
- [x] L5 语言/文件 IO 去重（小项）：
      `project.rs::lang_for_path`（扩展名→语言键）与框架 `CodeLang::from_str`（`code.rs` 已直接认
      `rs`/`rust`、`ui`/`huiyu`/`dsl`、`toml`/`cargo`）重复同一决策——应用侧只是把 `rs` 改写成 `rust`
      再喂给框架、框架又 `from_str` 解析回来。文件扫描的体积守卫（`read_text_file` 2MB 上限）、
      `SKIP_DIRS` 目录黑名单属通用桌面 IO。宜由框架 `Code` 组件按文件名/扩展直接定语言，通用文本读取
      下沉 `huiyu-gui-common`。
      验收 = `Code` 接受路径自动定语言；designer 删 `lang_for_path`，文本读取改调 common 门面
      > ✅ 已交付（2026-10-26）：框架 `CodeLang` 新增 `from_path()`（按扩展名定语言，复用 `from_str` 别名表）
      > 与 `key()`；`Code::set_attr` 增认 `path`/`file`/`source-file` 属性直接按路径定语言。designer 删
      > `lang_for_path`（`open_file` 改 `CodeLang::from_path(path).key()`）；`read_text_file` 下沉
      > `huiyu-gui-common::util::file_util`（2MB 体积守卫 + 二进制兜底），designer 改调之。
      > **边界**：`SKIP_DIRS` 目录黑名单是设计器工程扫描的域内策略，保留在 `project.rs`（不属通用件）。
- [x] L6 Android SDK/adb 定位链统一（候选，落地前需核实）：
      `device/adb.rs::resolve_adb` 手写 SDK 根发现链（手填覆盖 > `ANDROID_HOME`/`ANDROID_SDK_ROOT` >
      `%LOCALAPPDATA%\Android\Sdk` > 各盘 `X:\Android\Sdk` > `$HOME/Android/Sdk`），注释自陈
      「定位链与打包脚本 build_android.ps1 的已验证逻辑对齐」——同一「SDK/adb 在哪」的知识散落在
      应用侧与 `huiyu-gui-build` 打包链路两处。宜由框架 build 层单一发现源，应用与打包脚本同调
      （与 ReadMe 记录的资源层 crate-roots 发现属同族问题）。
      验收 = SDK/adb 定位归 `huiyu-gui-build` 门面一处，designer 与 android 打包脚本同调、无重复候选表
      > ✅ 已交付（2026-10-26，核实后修正原表述）：`resolve_adb` 从 designer 移入框架
      > `huiyu_gui_build` lib 层（`src/lib.rs`）为单一 Rust 发现源；designer `adb.rs` 改
      > `pub use huiyu_gui_build::resolve_adb`、删本地候选表，designer 加 `[dependencies] huiyu-gui-build`。
      > **核实修正**：原条目暗示 designer 与打包「两处 Rust 重复」——实为打包侧 SDK 发现只在
      > `build_android.ps1`（跨语言 PowerShell），Rust 侧唯一实现即 designer 这一份。故本项实际交付
      > =「把唯一 Rust 实现归位框架共享层」；**跨语言 ps1 与 Rust 候选表对齐**不属本 Rust 去重范围，
      > 留作后续（若做宜由 CLI 读出 lib 的候选再注入 ps1，而非双向复制）。
- [x] L7 事件取文本 → 框架 `Event` 访问器（本会话 2026-10-27 新识别，纯去重快赢）：
      `designer` 的 `workbench.rs` 与 `designer.rs` 各手写一份 `fn event_text(event:&Event)->String`
      （`event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string()`，合计 15 处调用点复制），
      而 `Event` 只暴露裸字段 `value: Option<Value>`、无取文本便捷方法——「从事件载荷读输入框文本」
      是所有宿主视图共用的通用读取，不该每个 app 手搓同一段（双份维护必漂移）。
      验收 = 框架 `Event::text()` 落地、designer 删本地 `event_text` 改调方法、行为逐字一致
      > ✅ 已交付（2026-10-27）：`huiyu-gui-core/src/event/event.rs` 的 `impl Event` 新增
      > `pub fn text(&self) -> String`（读 `value` 字符串、无值/非串返回空串）；`workbench.rs`（13 处）
      > 与 `designer.rs`（2 处）删本地 `event_text`、`event_text(event)` 全改 `event.text()`。
      > **零回归**：新增方法而非改既有签名；`cargo check -p huiyu-gui-designer` 全链路（common/ui/
      > graphics/macros/core/platform-desktop/门面/designer）编译干净。
- [x] L8 跨视图传值（带载荷的原地导航）→ 框架导航原语：
      四屏架构（工作台①/设计②/向导③/调试④ + 首页⑤）经 `navigate_to_view_in_place(ui_name)` 原地切换，
      视图重建即丢其内部态；故 `project.rs` 手搓进程级静态量 `PENDING_PROJECT_ROOT`（`set/take` 消费式，
      向导→工作台传新工程根）与 `CURRENT_PROJECT_ROOT`（`set/get` 非消费式，供离开工作台再返回时恢复
      项目树）在视图间回传路径。「原地切视图 + 传 payload + 返回态恢复」是任何多视图 app 都需要的通用
      能力，框架只提供无参 `navigate_to_view_in_place`，逼应用用进程级 `static + Mutex` 影子传值
      （易漏清、跨视图耦合、并发隐患）。宜由框架提供带载荷的原地导航基座（如
      `navigate_in_place_with(key, payload)` + 目标视图一次性取回，或视图级返回栈/上下文袋）。
      验收 = 框架落地带 payload 的原地导航/返回基座，designer 删 `PENDING/CURRENT_PROJECT_ROOT` 静态改调之
      > ✅ 已交付（2026-10-27）：新增框架模块 `huiyu-gui-core/src/app/nav_context.rs`——进程级
      > key→value 上下文袋（`OnceLock<Mutex<HashMap>>`，`set`/`get`（持久式）/`take`（消费式）/`remove`），
      > 并在 `Application` 上新便捷原语 `navigate_to_view_in_place_with(ui_name, key, value)`（先 set 再原地导航）。
      > designer `project.rs` 删 `PENDING_PROJECT_ROOT`/`CURRENT_PROJECT_ROOT` 两个进程级 `static + Mutex`
      > 及其读写函数，改为本工程两个语义键（`PENDING_ROOT_KEY`/`CURRENT_ROOT_KEY`）的薄封装委托框架袋；
      > `welcome.rs` `goto_workbench` 改用 `navigate_to_view_in_place_with` 一步带 payload 导航。
      > 经 `huiyu_gui::core::app::nav_context` 可达。**零回归**：`cargo check -p huiyu-gui-designer` 全链路
      > 编译干净，core `nav_context` 4 项单测全绿（消费式/持久式/缺键/覆盖）。

> **本会话（2026-10-27）落地的四屏重构与 L1/L2 关系**：主编辑工作区①去 5-Tab 改四区布局、
> ②设计/③向导/④调试拆为可原地导航的独立视图（新增 `view/{designer,wizard,debug}.rs` + 对应
> `assets/ui/*.ui` 外壳）——`designer.rs` 复用 `crate::design` 纯函数、未改序列化本体。曾据「放入框架」
> 字面意图尝试把 `design.rs` 原样搬入 `huiyu-gui-core/src/ui/`，随即核实**不可行且不合推荐**：
> `#[derive(FieldAccessor)]` 展开体引用 `::huiyu_gui::` 门面全路径（`common::Value`/`core::...::register_*`/`ctor`），
> 在 core 内部无 `::huiyu_gui` 作用域必编译失败；且该有损序列化器本应被 M9 A1 无损 AST / A2 catalog
> **替换**而非移植（见 L1/L2）。故已撤销该误建文件，`design.rs` 依 M17-L1/L2 推荐**留在应用侧**待框架地基。

**建议交付序**：L4 → L5 → L3（前两项是纯去重/复制消除，快赢低风险；L3 需框架新增原语、体量大）；
L1/L2 随 M9 A1/A2/C1 主体落地时顺带拆除应用影子实现（不单列排期）；L6 先核实再定。

**交付状态（2026-10-27）**：L7 落地（`Event::text()` 消除 `event_text` 双份复制，designer 全链路编译干净）；
L8 落地（框架 `nav_context` 上下文袋 + `navigate_to_view_in_place_with`，designer 删影子静态改调之，
nav_context 4 单测全绿）。**L1/L2 维持不动**（本会话四屏重构后经核实：
`design.rs` 有损序列化器不宜原样移植入 core——`FieldAccessor` derive 门面路径限制 + 应由 M9 替换），
仍随 M9 A1/A2/C1 主体推进拆除。

**交付状态（2026-10-26）**：L3/L4/L5/L6 全部落地并通过 designer(9)+example(16)+core/common/build
单测回归（编译干净）；L1/L2 仍为待框架地基（M9 A1/A2/C1）的绿地项，随其主体推进。

**验收**：L1–L6 均以「应用侧删除越界实现 + 框架侧对应门面落地 + 原功能回归全绿」为准；
其中 L1/L2 复用 M9 的 diff-free 与 catalog 一致性门禁，L3/L4 以 designer+example 双宿主迁移后行为不回退为线。

---

## 已关闭里程碑（指针）

> 以下里程碑整体交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)。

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
   进行中里程碑的已完成部分同样归档（如 M8 已交付档），本文件只留未完成项（真机待验项一律留在本文件）。
