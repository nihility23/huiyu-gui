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
> → **M19 macOS 高分屏渲染性能**（P1，实测：软路径 Retina 首帧 present 108ms；**N1 wgpu A/B 一边倒
> （GPU 路径 1.7~9ms，12~63×）但 2026-10-28 用户拍板「默认使用 tiny-skia」——wgpu 仅 opt-in，
> N2/N3 降级不做，N4 render_scale 升为 mac 默认配置主线**；另有「偶发不出窗口」伴随登记待现场取证 N5）
> → **M15 拖拽体系与类 IDEA 交互**（**A/B/C 三组已全部交付（2026-10-29，含原「本期仅登记」的 C3）**：基座 +
> Tab/List/Tree/Table 行重排与分屏 + OS 文件拖入 + 四控件文字选区拖拽 + 容器内层能力位登记 + 设计器拖入/拖开
> + 可停靠面板把手；待用户实机确认手感后即可整节归档 RoadmapFinished）
> → **M16 Splitter 容器化与多面板分隔**（组件级快赢项，与 M15 解耦可穿插先行）
> → **M17 应用层能力下沉**（designer/example 越界手写的通用件回收进框架，L1/L2 并轨 M9）
> → **M18 常驻导航层扩展**（§3.8 Rail 的多例 / 自由停靠 / 覆盖式三项突破，A 组多例可独立先行）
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

- [x] A1 `.ui` 无损 AST：现 tokenizer/parser（`huiyu-gui-ui/src/tree/`）只产出丢弃位置的求值树，
      需补**源码区间（行列）、注释附着、属性原始顺序**三类保真信息；Include 展开发生在其后
      （设计器编辑未展开原文，展开树仅用于预览）。
      验收 = `parse → serialize` 对 `huiyu-gui-example/assets/ui/ac/*.ui` 全集字节级 diff-free 回归测试
- [x] A2 组件元数据注册表（catalog）：逐 tag 登记——可构造性、可容纳子标签集、属性表
      （名称/值类型/枚举域/默认值/单位）、事件表（`@event`）、绑定约定（`{{field}}`/`$field`）。
      权威源 = `create_widget` 工厂臂 + `EventType::from_str`；登记方式=Rust 侧声明宏集中声明 +
      **一致性单测**（catalog 属性与工厂臂 attr_keys 逐项比对，防漂移）。
      验收 = 50+ DSL 组件全量登记、一致性测试进常驻门禁
- [x] A3 示例模板索引：`huiyu-gui-example/assets/ui/ac/*.ui` 整理为可按组件/场景检索的片段库（页内节级切分 + 标签登记），
      供设计器「插入现成示例」；验收 = 每组件至少一个可直插片段

**B 编辑器核心**

- [ ] B1 画布实时预览：设计器**用本框架渲染被编辑的 `.ui`**（自举 dogfooding，预览即运行时），
      点击命中反查 AST 节点（复用 registry 命中链）、选中框高亮、悬停显示 tag+id
- [ ] B2 组件树面板：Tree 组件展示层级，与画布选中双向联动；拖拽重排且实时校验 A2 容器规则
      （非法落点拒绝并提示）
- [ ] B3 属性面板：按 A2 元数据自动生成表单——字符串/数值(带单位)/颜色(拾色器)/枚举(下拉)/布尔分组渲染，
      `@event` 绑定从视图模型 `#[callback]` 清单下拉选择；编辑实时写回 AST 并刷新画布
- [x] B4 编辑操作与撤销：插入/删除/复制/粘贴组件，全部操作走**命令模式**作用于 AST，
      统一 undo/redo 栈；验收 = 任意操作序列撤销到任意中间态且往返无损不破
- [ ] B5 布局直接操纵：画布内拖动位置与调整尺寸（Box/绝对布局），`match_parent`/`wrap_content`/
      百分比/`weight` 的可视化切换指示，对齐参考线与间距提示；布局容器（HLayout/VLayout/Grid）
      以预览态呈现子件排布而非真实坐标堆叠

**C 代码生成与往返**

- [x] C1 `.ui` 序列化器：AST→文本，保留原文件缩进/空行/注释位置，新增节点按项目统一风格落盘；
      验收 = 打开→保存→再打开字节级 diff-free（与 A1 同一测试基线扩展）
- [x] C2 ViewModel 骨架生成：从 `.ui` 的 `{{field}}`/`$field`/`@event` 反推并生成/更新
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

> **进度（2026-10-28，无头可验部分已全部交付并进常驻门禁）**：
> - **A1** 落地 `huiyu-gui-ui/src/tree/ast.rs`——自写 trivia 捕获分词 + 无损 CST（有序属性/注释附着/字节区间），
>   「字节级 diff-free 由构造保证」；门禁 `diff_free_ac_corpus_all`（ac/*.ui 约 66 文件全绿，ui lib 62 测）。
>   运行时求值树（tokenizer/locate）**零改动并存**，预览/构建仍复用旧路径（零回归）。
> - **A2** 落地 `huiyu-gui-core/src/catalog.rs`——从 `create_widget` 工厂臂脚本抽取 71 组件 / 549 属性名全量登记；
>   5 项一致性门禁（工厂 tag↔catalog 双向、属性确被工厂消费、事件名合法、分类不悬空）全绿。
> - **A3** 落地 `tree/index.rs`——运行期按目录扫描、A1 逐节点切可直插片段、按 tag/场景索引；片段自洽 diff-free 门禁绿。
> - **C1** 落地 `ast.rs::to_styled`——不依赖原 trivia 的规范化写回器；`c1_styled_fixed_point_over_corpus`
>   （全语料 open→save→reopen 不动点 + 产物字节自洽）全绿。
> - **B4** 落地 `tree/edit.rs`——命令模式（SetAttr/Insert/Remove/Move）+ undo/redo 栈，命令自存快照可逆；
>   6 门禁测（含「撤销到任意中间态 = 重放该态」且每步 parse→serialize 自洽 + to_styled 不动点）全绿。
> - **C2** 落地 `tree/scaffold.rs`——从 CST 反推 `{{}}`/`$` 字段与 `on-` 回调，生成骨架 + `merge_against`
>   冲突只提示不覆盖分类；4 无头测绿。
> - **B1（引擎层）** 落地 `tree/hitmap.rs`——画布命中反查的**无头几何/索引逻辑**：布局树
>   （`locate::LayoutResult`）按绘制序（深/后优先）点命中 + `widget id ↔ CST 路径` 双向索引 +
>   `build_hitmap` 遍历 CST 登记；7 无头测绿（半开矩形/嵌套子优先/后声明兄弟在上/正反查一致）。
>   id 由装配方（designer）建树时登记，不依赖 core、不碰渲染路径（零回归）。
> - **B1（designer 装配）** 落地 `huiyu-gui-designer/src/canvas.rs` + 改造 `view/designer.rs`——设计模式
>   画布**改以 A1 无损 CST 为单一权威源**（`DesignCanvas` 叠 B4 `Editor` + B1 `HitMap`），预览走 C1
>   `to_styled` 注 `preview_slot`、增删改走命令栈、新增 `undo_edit/redo_edit` 回调；`design.rs` 有损影子（M17·L1）
>   在“设计模式”视图中被 CST 单一源取代（`workbench.rs` 内嵌副本未动，零回归）。designer bin 编译干净
>   + `canvas.rs` 8 无头测绿（预览不动点/add/set/remove+undo/展平路径/hit_select 反查）。
>
> **仍待（B1 画布鼠标命中接线/B2/B3/B5/C3/D1–D3）**：均为设计器 GUI 交互正确性（画布实时预览渲染/视觉高亮/
> 鼠标点击→hitmap 反查选中接线/属性面板表单渲染/组件树拖拽/布局直接操纵/实时预览运行/工程闭环），
> 依本里程碑自带验收口径「交用户实机确认」。驱动它们的无损编辑引擎（A1/A2/A3/C1/B4/C2 + B1 命中反查索引
> + designer CST 画布）已全部就绪并钉死门禁；不在无法实机验证时盲改 designer 渲染主路径致回归。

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

- [x] A1 拖拽事件族与语义（**2026-10-27 交付地基**）：`EventType` 新增 `DragStart / DragOver / Drop / DragEnd` 四变体，
      `from_str` 同步映射（DSL `@dragstart/@dragover/@drop/@dragend`，注册与派发链复用
      `callback_handlers`，见 ReadMe §11.5，无需新登记点）；新增纯逻辑协调器 `event/drag.rs::DragCoordinator`
      （起拖阈值 `DRAG_THRESHOLD_PX=4.0`、严格大于才起拖、Escape/移出取消收尾、源 id 与 item 载荷透传）。
      验收 = 事件时序单测 8 项全绿（start→over×N→drop / 未命中→dragend / 取消→dragend / 慢点·阈值边界不
      误触发 / 空闲 no-op / 载荷透传 / from_str 映射），`cargo test -p huiyu-gui-core --lib event::drag` 通过、
      core lib 编译干净。**剩余（归 A2）**：注册表按下/移动/抬起链驱动本协调器 + 落点命中 + 幽灵影像 + 边缘自动滚动
- [x] A2 注册表层拖拽总线：**已交付（2026-10-28）**——`WidgetRegistry` 持有 A1 `drag:DragCoordinator`
      （复用既有协调器，不新造状态机），四挂点接线：按下链末尾 `drag_begin_at`（仅命中
      `draggable_ids` 才 `on_press`）、移动链 `drag_move_events`（越阈值发 `DragStart@源`、进行中发
      `DragOver@落点`）、抬起链 `drag_release_events`（命中落点→`Drop@落点`、否则→`DragEnd@源`，
      **Drop/DragEnd 互斥**符合 A1 语义）、按键链 Escape→`drag_cancel_events`。落点/源命中用
      `hit_smallest_in`（矩形命中且面积最小者，倾向内层）；`DragOver/Drop` 的 `widget_id` 改路由到落点
      组件（供其高亮/接收），`DragStart/DragEnd` 保持源。能力位集合 `draggable_ids`/`drop_target_ids`
      经 `set_drag_caps` 填充，`drop_widgets`/`clear` 联动清理并复位状态机。**与既有自理拖拽零冲突**：
      Splitter/FloatLayout/Scrollview/Canvas/Swipe 仍走 `dragging_widget_id` 白名单，本总线独立并存
      （A3 前无人声明 draggable → `begin` 不命中 → 天然零回归）。
      验收 = 跨容器落点命中集成测 `dnd_bus_tests`（over+drop 路由落点 / 未命中 dragend 路由源 /
      无源空闲 no-op / 运行期能力位翻转 / **List 行级源→落点携插入索引端到端** / **插入线与边缘滚动几何**）全绿
      + core `--lib` 全量回归无新失败（仅 `audio_host` AAC 既有失败与本项无关）+ designer/example 编译干净；
      FloatLayout/SwipeLayout/Scrollview/Splitter 既有回归全绿（零回归硬线，无头可验）。
      **视觉增强已全部交付（2026-10-28，与 A3 同批）**：Overlay 层幽灵影像绘制 + 悬停容器边缘自动滚动（移动/ tick
      驱动）+ ScrollView/Tab 内部下钻命中（见 A3）+ 行级插入指示线渲染。
- [x] A3 组件接入协议：**框架协议双路径 + 行级能力协议 + 首批组件接入已全部交付（2026-10-28）**——DSL `draggable: true` /
      `drop-target: true` 两处都接（遵循 ReadMe §11.3 双路径铁律）：静态字面量在 `create_widget` 臂经 truthy 闭包读
      `AttrValue::Bool/String` → `set_drag_caps`；运行期 `{{field}}` 经 `set_widget_attr` 顶部拦截（这两个是
      注册表级能力位、不下发组件）。粒度 setter `set_draggable`/`set_drop_target` 就绪。事件族
      `@dragstart/@dragover/@drop/@dragend` 复用既有 `callback_handlers` 通用登记，无需新登记点。
      **行级能力协议**（`Widget` trait，默认全 `None`/`false` 零回归）：`hit_drag_item`/`drag_item_any`/`drop_index_at`/
      `drag_insert_rect`/`drag_edge_scroll`/`has_drag_inner`/`drag_inner_hit`。**首批接入**：List/Tree/Table 行级源+落点
      全量覆写，`@drop` 携插入行 `item_index` 与源行完整数据快照（可 downcast 回原结构体）；Tab 标签头 reorder
      源/落点（插入竖线）；**容器下钻**：ScrollView/Tab 覆写 `has_drag_inner`+`drag_inner_hit`，总线按容器滚动偏移
      `(dx,dy)` 折算坐标后命中内部子件（`hit_drag_item` 签名交回偏移）。插入指示线 + 边缘自动滚动 + 幽灵影像均已接。
      验收 = `dnd_bus_tests` 行级源→落点携插入索引端到端测 + List 插入线/边缘滚动几何测全绿，core `--lib` 无新失败；
      List→Tree 跨组件拖一行实机可用性 = 交用户真机确认（交互类）

**B 组件级拖拽交互（类 IDEA 行为）**

- [x] B1 Tab 拖拽排序与分屏：**已交付（2026-10-29）——框架自动接管、零 DSL 即得**——`Tab` 只写
      `draggable: true`（无需 `drop-target`、无需 `@drop` 回写代码）即得：① 主标签条内拖动=插入竖线跟随
      光标、松手换页序（选中项跟被拖页走，`reorder_page`）；② 拖到内容区四缘（各 25%，左/右=竖分栏、
      上/下=横分栏）=该缘高亮预览、松手拆入**副栏**（`drag_split_intent`+`move_tab_to_split`）；③ 副栏自带
      迷你标签条 + 可拖分隔条（改 `split_ratio` 两块内容随之重排重建），点迷你标签条上的 × 合回主栏
      （`merge_split_back`，与 `closable` 无关）。同源判定与接管落在 `Widget::dnd_self_target_default`/
      `owns_drag_drop_zone`/`dnd_set_preview`/`dnd_auto_drop`（Tab 声称整块矩形，防内层 List/Table 抢插入线）。
      > 不介入：落在中间区（Center）或主栏仅剩一页（仅照旧派发 `@drop`）；拖出窗口浮为独立顶层窗仍为后续增强；
      > 副栏迷你标签条上的页当前**不起拖**（`hit_drag_item` 只命中主条带），故副栏内页序重排
      > （`reorder_split_page`）仅作应用侧原语。自动接管只改 Tab 内部结构，不回写 `set_pages_from_data` 的模型。
      验收 = `split_tests` 10 项几何/语义单测全绿（四缘意图/拆栏合回/比例夹取/选中位移）+ 示例页
      `assets/ui/ac/tab.ui` 新增 `ac_dnd_tab` 演示段（.ui 解析通过）；实机排序/分屏/合回可用性 = 交用户确认（交互类）
- [x] B2 List/Tree/Table 行拖拽重排：**已交付行内重排与模型回写通道（2026-10-29）——框架自动接管、零 DSL**
      ——三类组件均声明 `dnd_self_target_default()=true`，只写 `draggable: true` 即得：插入线跟随、近缘自动
      滚动、松手就地换序并即时重绘；按下标存储的状态同一移动映射位移（List 选中/悬停；Table 选中/悬停/编辑行
      + 勾选集 + 编辑覆盖缓存 + 最近提交；Tree 选中路径首级索引，子树随父整体位移）。**回写通道**：
      `View::reorder_field_items(name, from, to)`（宏为 `Vec<T>` 字段生成臂）+ `WidgetFactory::reorder_view_bound_items`
      + app 层抬起后回写，使模型仍是权威源（顺带刷新 `*_data_cache`，resize 整树重建后不会把序拽回）。
      `@drop` 照旧派发（`source_index`=原索引、`item_index`=插入位、`item_data_any`=行完整数据）。
      > 不接管（有意保留给应用侧 `@drop`）：Table 排序激活时（行序由排序列定）、Tree 过滤生效时与嵌套层
      > （非根）时。跨组件拖放（源≠落点）仍全权交应用侧。
      > **仍待（B2 未拆部）**：Tree 节点落入另一节点改父子（需路径级回写 + 容器规则校验，复用 M9 B2 思路）、
      > Table 行拖到表头=按列分组（原本即登记不展开）。
      验收 = core `dnd_takeover_tests` 9 项全绿（端到端起拖→插入线→换序→回写入队、零 DSL 能力位回归、
      选中/勾选跟行走、Table 排序态拒接管、Tree 只接管根层）+ core `--lib` 150 项无新增失败
      （仅 `audio_host` AAC 既有环境失败与本项无关）+ `cargo check --workspace --all-targets` 零错误 +
      示例页 `ac/list_tree.ui`、`ac/table.ui` 演示段；实机拖拽可用性 = 交用户确认（交互类）
- [x] B3 OS 跨应用拖放（桌面优先）：**已交付（2026-10-29，随 A2/B2 同批落地本次补钉与示例）**——
      接入 winit 窗口级 `DroppedFile`：platform-desktop 的 handler 缓冲一批路径、于其后首个非拖放事件时
      合并派发 `InnerEvent::FileDropEvent`（winit 无批次结束标志，一次拖入多文件只出一个 `@drop`），
      app 层转给 `WidgetRegistry::handle_file_drop` → 命中光标处声明了 `drop-target` 的组件即派发 `@drop`
      （`item_data`=换行拼接的绝对路径、`item_data_any`=`Vec<String>`、`value`="x,y"），未命中则整批丢弃。
      首期只做**只进不出的 Drop 目标**；拖出到 OS 登记不做（平台差异大），Web/Android 未接该事件。
      验收 = 新增无头测 `os_file_drop_routes_to_declared_target`（命中落点发事件且两种形态携带/未命中不发）
      + designer/example 编译干净 + 示例页 `ac/list_tree.ui` 新增 `ac_drop_zone` 拖入区与 `on_ac_file_drop` 回显；
      真实 OS 拖拽可用性 = 交用户确认（交互类）
- [x] B4 文字选区拖拽（含残余）：**已交付（2026-10-29）——TextArea/RichEditor/Input/Code 四控件同源移动 + 跨控件复制，框架自动接管、零 @drop 代码**
      ——四控件同时声明 `draggable: true` + `drop-target: true` 即得：选中一段文字拖到本框内别处 = 就地移动
      （删原选区→按位移校正落点插入，落点在选区内/紧贴不接管）；拖到另一个文本框 = 复制插入（源不变）；
      只读框两侧均不生效。总线侧新增三个默认关死钩子：`dnd_requires_item_source`（按下未命中具体项不进 Pending，
      避免文本区整体被当拖拽源；按下链同步让位：落在非空选区内才交 DnD，否则仍走原生拖动扩展选区）、
      `dnd_accepts_text`/`dnd_insert_text`（同源接管未发生且载荷可 downcast 出 `String` 时，在落点光标处复制插入）。
      障碍：总线钩子只有 `(x,y)` 无 `render`，而文字坐标↔光标反算需实时字宽测量——两控件均在**渲染期**缓存像素
      布局（TextArea `cached_layout` 逐可视行前缀累计字宽；RichEditor 捕获 `build_layout` 逐字符边界屏幕坐标
      `dnd_positions`，因其行高随标题/列表/字号/图片/表格逐行不等），交互期反算；不改总线签名，既有总线测试零返工。
      > 同源移动返回 `DndAuto::Restructured`，**不进模型回写队列**（控件内部文本态，非 `Vec<T>` 模型位移）。
      > **B4 残余（2026-10-29 同批补交）**：单行 `Input` 与 `Code` 接入**完全同一套总线钩子**，语义与只读保护逐字一致，
      > 差异仅在坐标反算的缓存口径：`Input` 渲染期缓存单行逐字符前缀宽 `dnd_char_x`（`TextArea.cached_layout` 的一维版），
      > `Code` 因**等宽字体**只缓存三个标量 `dnd_geom = (char_w, content_x, line_height)`（行号槽宽参与 `content_x`）；
      > `Code` 的选区基座（`sel_start/sel_end` + `sel_ordered`/`delete_selection`/`caret_at_cached`/`selection_screen_rect`）
      > 与 `Ctrl+A/C/X/V`（走 `platform::clipboard_put/get`）随本批补齐，同源移动按 `(行, 列)` 三分支位移校正
      > （同行选区 / 跨行尾行 / 落点在选区下方）；`Input` 额外采**密文态密码框不可拖出**保护（防把密码原文拖进别的框）。
      > **本批另修一处真实缺陷**：自动落地的文字拖拽原先**只发 `@drop`**（仅置 dirty + needs_full_render），
      > 绑定型编辑器（设计器编辑区 `text: {{current_code_text}}` + `@input: "on_code_input"`）的拖拽结果会被下一次
      > 绑定重放用旧文本盖回；现新增 `Widget::dnd_text_snapshot()`（默认 `None`，`Input`/`TextArea`/`Code`/`RichEditor` 覆写），
      > 总线在 `@drop` **之后**按快照补发 `@input`（载荷为拖拽后全文），与逐键输入同一条链路，既有函数签名零改动。
      > 拖选区到非文本 `drop-target`（如投进 List/Table）仍交应用侧 `@drop`，框架不知目标如何消化。
      验收 = 新增无头测 TextArea 7 项（命中仅在选区内/同源前后移动/区内忽略/跨控件插入/只读保护/
      总线端到端同源移动/总线跨控件复制）+ RichEditor 5 项同口径全绿 + 残余侧 **Input 8 项**（同上口径 + 密文态保护）
      + **Code 11 项**（选区基座往返/跨行删插/逐 token 高亮不回归/跨行移动/缘滚动步进行/只读保护/总线端到端）全绿，
      且总线两测断言 **`@input` 存于返回值且排在 `@drop` 之后、载荷为拖拽后全文、挂对控件 id**（Input/TextArea/Code 三份）；
      core `--lib` **201 passed / 0 failed / 4 ignored** + `cargo test -p huiyu-gui-example --lib` 16 passed +
      `cargo check --workspace --all-targets` 零错误 +
      示例页 `ac/textarea.ui` 双框拖拽段与 `ac/richtext.ui` 编辑器 `draggable`/`drop-target` 声明、
      `ac/input.ui` 底部双框段、新建 `ac/code_editor.ui` 页（底部双 Rust 代码框拖拽段，已进 `#[view]` 注册与门禁测）；
      设计器侧编辑区 `Code` 已接 `draggable`+`drop-target`（`main.ui`）；文档侧新建组件分文档 `documents/code.md`
      （支持语言只有 4 种、默认只读、`@focus` 仅非只读才发、**无 `@keydown/@keyup`**、不可 DSL 配的几项颜色、
      `.ui` 字符串不支持 `\"` 转义等逐条核实自源码），并补 `SUMMARY.md`、ReadMe §2.1 组件索引行与
      `drag_drop.md`/`input.md`/`textarea.md` 交叉链接。实机选区拖拽可用性 = 交用户确认（交互类）

**C IDE 场景接入（huiyu-gui-designer，与 M9 协同）**

- [x] C0 容器内层子件的 DnD 能力位登记与按 id 寻址（**C1/C2 的前置修复，2026-10-29 交付**）：`draggable`/`drop-target`
      过去只在工厂递归到**顶层**时登记，写在 `ScrollView` / `Tab` / `Splitter` / `Dialog` / `Drawer` / `FloatLayout` /
      `Badge` **内部子件**上的能力位会漏登记（总线亦只按顶层寻址），表现为「属性写了不生效」。
      现由 `WidgetFactory::register_dnd_caps_tree` 沿 `children` 递归补齐（与主递归**共用同一份 `apply_dnd_caps` 口径**，
      不升第二套判断），命中下钻改走 `WidgetRegistry::dnd_widget(id)` 按 id 寻址（返回 `(组件指针, 局部偏移)`），
      **不再要求是可拖位的顶层**；运行期 `set_widget_attr` 路径同样递归。故设计器页片段（`assets/ui/pages/*.ui` 经
      `Include` 烤入 `TabPage` 内容）里的 `List { draggable }` / `ScrollView { drop-target }` 与写在顶层完全等价。
      验收 = 新增无头测 `dnd_caps_tree_tests`（ScrollView 内层 draggable 成拖拽源 / 未声明能力位的内层**不**成源 /
      `layer-dock` 静态属性登记把手并改停靠位）全绿 + core `--lib` 无新失败 + designer/example 编译干净
- [x] C1 组件箱拖入画布：**已交付（2026-10-29，简化版口径）**——`pages/designer.ui` 的控件库 `List` 声明
      `draggable: true`（原有 `@click` 添加路径不变），预览区 `preview_slot`（`ScrollView`）声明 `drop-target: true` +
      `@drop: "on_palette_drop"`。源≠落点→框架**不自动接管**，`Drop` 路由到落点；回调优先把 `item_data_any`
      downcast 回被拖行的原结构体 [`PaletteItem`]，取不到则回退用 `event.source_index` 索引模型，两者都不可得
      （如 OS 文件拖入落在此区）则静默忽略。落点为画布容器本身（非 AST 区域反查），与 M9 命中反查不冲突。
      验收 = 既有 `@drop` 派发链无头测覆盖（C0 测保证容器内层落点可命中）+ designer 编译干净 +
      `pages/designer.ui` 与 `view/designer.rs::on_palette_drop` 接线（实机拖入手感 = 交用户确认）
- [x] C2 项目树文件拖到编辑区标签条：**已交付（2026-10-29）**——`main.ui` 的 `project_tree`（`Tree`）声明
      `draggable: true`，`editor_tabs`（`Tab` 标签带）声明 `drop-target: true` + `@drop: "on_project_drop"`；回调 downcast
      [`ProjectNode`]（其 `id` 即绝对路径），文件则打开为新标签、目录只回显状态。
      > **仍待（登记）**：「拖到内容区四缘 = 分屏打开」需落点 Tab **拥有内容区**——工作台 `editor_tabs` 只是 34px
      > 标签带（编辑区为带外共享 `Code`），`drag_split_intent` 在零高内容区恒返 `None`；该形态已在示例页 `ac/tab`
      > 用内容型 Tab 完整实装（一行 `handle_split_drop`），编辑区容器化（归 M16 S1 同型下钻）后可直接接用。
      验收 = 同 C1（总线路由与 `@drop` 派发由既有无头测覆盖）+ designer 编译干净 + `main.ui`/`workbench.rs::on_project_drop`
      接线（实机拖开文件 = 交用户确认）
- [x] C3 可停靠面板把手（`layer-dock` / `layer-strip`）：**已交付（2026-10-29，本期不只登记）**——常驻层
      （`Window` 根下的 `layer-*` 节点，如设计器左侧 rail）新增两个把手属性，**无需任何回调代码**：
      `layer-dock: "<层 ui 名>"` 拖到窗口**另一侧**松手→该层换边停靠（Qt Creator 工具窗风格）；
      `layer-strip: "<层 ui 名>"` 沿停靠轴拖动→改条带**厚度**（下限 `MIN_STRIP=24px`，内容区随之内缩）。
      `WidgetRegistry` 把命中的组件当自带可拖位登记进 `layer_handles`（**不必再写 `draggable`**），未越起拖阈值的
      按下仍是普通点击（不影响同一面板上的导航按钮）。链路：`drag_release_events`（仅 `drag.is_active()` 时）排出
      `LayerDragRequest` → app MouseRelease 里 `take_dnd_layer()` **先收集、跳出 rail 循环后回写**（守锁序铁律
      `VIEW_REGISTRY → view(AsyncMutex) → widget_registry(std Mutex)`）→ `persistent_layer::apply_layer_drag`
      （`side_at`/`strip_at` 就近判定）→ `WidgetFactory::relayout_persistent_layers` 沿用 resize 那条同源重排通路。
      > 面板**厚度唯一权威源是停靠规格**（`Dock::Left(48.0)` 与拖拽结果），因此 `.ui` 根宽应写 `match_parent`；
      > 默认规格不变时观感与旧版逐字一致（零回归）。朝向约束：竖排 `VLayout` 条带只在 `Left ⇄ Right` 之间保持观感，
      > 拖到 `Top/Bottom` 需配套横排朝向的 `.ui`（`HLayout` + `height: match_parent`）；框架侧四边停靠均已接通。
      > **仍待（登记）**：换边后的旧像素残影靠 `render_dirty_window` 的全量渲染清（无头不可验，待实机确认）；
      > 不做跨层/跨窗口吸附与拖出为独立浮窗。
      验收 = 新增无头测 `persistent_layer::tests`（`re_anchor_and_set_strip_keep_both_tables_in_sync` / `side_at_picks_nearest_edge` /
      `strip_at_measures_from_docked_side_and_clamps` / `apply_layer_drag_moves_and_resizes_then_reports_change` /
      内容区四缘与角落保留区几何）+ `dnd_caps_tree_tests::static_layer_dock_attr_registers_handle_and_moves_dock` 全绿
      + core `--lib` 201 passed / 0 failed + `cargo check --workspace --all-targets` 零错误 + 设计器左侧 rail 顶部/底部
      两个把手接线（实机拖缘/拖换边 = 交用户确认）

**建议交付序**：A1 → A2 → A3 → B1 → B2 → B3 → B4（含残余）→ C0 → C1 → C2 → C3。
A 组与 M9 无依赖可先行独立交付；**C 组已全部展开（含原「本期仅登记」的 C3）**，其中 C0 为 C1/C2 的能力位前置修复。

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
      > Splitter 仍无 DSL 事件派发（历史现状，非本次引入）；Splitter 内嵌子件的滚动偏移未纳入重建快照
      > （✅ 第三项已由 S6 补齐，2026-10-29）。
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
      > （构建时按当时方向已解，属边缘场景）——✅ 已由 S6 改为双方向留档 + 按 current direction 投影重解；
      > Splitter 内嵌子件滚动偏移仍未纳入重建快照（同 S1）——✅ 已由 S6 递归下钻补齐。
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
- [x] S4 方向增强（双向混合：由嵌套表达）：**已交付（2026-10-29）**——单控件双向混排维持「**明确不做**」，
      改由**嵌套**完整承载：① 几何——外层 `relayout` 级联调用面板内 `Splitter::relayout`，内层子件随新矩形
      重排（不经级联则停在 `build_children` 阶段的宿主占位矩形上）；② 交互三层下钻——`hit_content_child`
      深钻到最内层条、`handle_content_drag`/`handle_content_mouse_release` 续传并以**内层 component id**
      冒泡 `@input`/`@change`（外层的 `take_pending_events` 逐层上抛）、`nested_bar_hovered`/`nested_dragging`
      驱动悬停高亮与 `is_pressed = is_dragging || nested_dragging()`；③ 各层自持 `default_boundaries`，双击
      只复位**那一层**的那条；④ 外层比例变化时内层边界不动、仅按新宽度重新铺满。
      验收 = 示例页 `ac/divider.ui` 新增「S4 三层嵌套」段（横→竖→横，A/B/C/D 四区相互嵌套）+ splitter
      **3 条 S4 单测全绿**（级联重排 / 内层拖拽只改内层且以内层 id 冒泡 / 内外条互不干扰）+ splitter 全量
      21 单测、core 全量 208 通过；真机逐层拖拽与双击复位 = 交用户确认（交互类）
- [x] S5 样式主题化：**已交付（2026-10-28）**——去除 `splitter.rs` 硬编码底色：新增 `background_color: Option<ColorStyle>`
      与 `bar_color: Option<Color>` 字段（经 `BindableWidget` 派生宏自动绑定 `background-color`/`bar-color`）；
      render 改为「DSL 覆写优先 + 主题派生兜底」——面板走 `theme.surface_color`、分隔条走 `theme.border_color`，
      悬停/指示点由条色朝白混色派生（`lighten` 助手）、拖拽态仍呈 `theme.primary_color`；
      `create_widget` "Splitter" 臂同步显式读取两属性（双路径铁律）。验收 = splitter 6 单测全绿（新增两条覆写用例）。
      > 未决子项（登记）：悬停光标形状（col-resize/row-resize）依赖平台层光标 API，本项未含，仍作高亮反馈。
- [x] S6 重建态快照覆盖容器内部子件（本会话识别，2026-10-29）：**已交付**——
      缺口：容器内部子件（Splitter 面板 / Tab 页 / ScrollView 内容）**不在主 `widgets` 表**，而
      `get_all_scroll_offsets`/`get_all_tree_states`/`get_all_splitter_ratios` 原只下钻 ScrollView/Tab，
      Splitter 面板内的滚动位置、Tree 展开态、**嵌套 Splitter 边界**全部漏采 → resize / reload / 热重载后
      丢态，直接违反 ReadMe §7.6 的「重建后保留」承诺。
      修复：① 三套采集各加 Splitter 分支（`inner_widget_entries()` 递归）；② 回注侧
      `apply_scroll_offset_by_id`/`apply_tree_state_by_id` 新增第三段 Splitter 下钻，`restore_splitter_ratio`
      顶层未命中 → 经新 helper `find_nested_widget`（下钻 ScrollView/Tab/Splitter）定位后回注并置
      `needs_full_render`（内部子件不在脏区体系内）；③ `Splitter::find_widget_by_id`/`set_inner_widget_attr`
      由「只看直接子件」改**递归下钻嵌套 Splitter**（深嵌套孙件才能被绑定推送与属性下钻命中）；
      ④ `panel_min_px` 改「双方向留档 `panel_min_decl` + 按当前 direction 投影 `refresh_panel_min`」，
      `set_direction` 变向即重解（补 S2 登记缺口）。
      验收 = splitter 新增 **4 条无头单测**（方向切换重解面板 min px / 嵌套孙件经外层寻址并设属性 /
      嵌套 Splitter 比例进快照且回注命中 / 面板内 List 滚动偏移采集与回注）+ splitter 21 单测全绿 +
      core 全量 208 通过（4 ignored）+ `example --all-targets` 编译干净。
      > 仍登记为后续：`Tab` 页内嵌 Splitter 的 `@input`/`@change` 冒泡（需 TabControl 补 pending_events 同款
      > 上抛）；悬停光标形状（同 S5 未决子项）；面板折叠/展开按钮（S2 后续增强）。

**建议交付序**：S1 → S2 → S3 → S4 → S5（S1 是一切的地基：不容器化则多面板/事件值都无意义）；
S6 为收口补齐项（快照/寻址下钻），在 S4 之后、随 S5 一并验收。

**验收**：S1–S3 以示例页实拖可用 + 既有 Splitter 在 ScrollView/Tab 内转发回归全绿为准；
S4 以嵌套示例可跑为准；S6 以无头单测覆盖「嵌套重排 / 跨层寻址 / 快照下钻」为准；
拖拽残留轨迹回归专项确认（任何重绘优化不得回到增量路径）。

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

## M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）

> 触发来源：用户诉求（2026-10-27）——在 §3.8 常驻导航层（PersistentLayer / Rail）现有能力基础上，
> 追加三项扩展：**① 多条边同时挂常驻层（多例）② 自由定位 / 角落停靠 ③ 半透明覆盖内容式停靠（overlay）**。
> 三者当前**均不支持**，属对既有单例、四边贴靠、矩形不相交三大前提的突破。与 M15/M16/M17 解耦，可独立推进。
>
> **现状缺口**（源码为准，`huiyu-gui-core/src/ui/persistent_layer.rs` + `widget_factory.rs` + `app.rs`）：
> ① **全局单例**：`PERSISTENT_SPEC` / `PERSISTENT` 均为进程级 `Lazy<RwLock<Option<..>>>` 单槽，
> `set_spec` 再调即覆盖，`ensure_persistent_layer` 见 `persistent_view_id().is_some()` 幂等早退——
> 结构上只能存在**一个**常驻层，无法多边并存。
> ② **仅四边贴靠**：`enum Dock { Left(f32)/Right(f32)/Top(f32)/Bottom(f32) }` 只有单轴条带，无自由坐标 /
> 角落 / 二维 extent；`strip()/content_size()/content_offset()/rail_rect()` 全套几何都假设「沿单一停靠轴扣一条带」。
> ③ **强制矩形不相交**：事件路由靠「内容 ≥ dock、常驻 < dock、两层在停靠轴严格不相交」做**绝对坐标双发**、
> 免坐标换算（`inset_layouts` + `app.rs` 双发）——这与「半透明覆盖内容」的诉求**天然冲突**，覆盖态必须改走
> overlay 命中优先通道，不能沿用双发。
> ④ **高亮映射单播**：`rail_active_key(ui_name)` 是「内容视图 → 单个高亮 key」的全局唯一映射，
> `sync_persistent_active` 只点亮一条 rail；多例下「谁随内容变化而高亮」需重新定义语义。

**A 多例改造（一切的前提，B/C 均依赖）**

- [x] D1 常驻层规格/实例多槽化：`PERSISTENT_SPEC`→`Vec<(String, Dock)>`、`PERSISTENT`→`Vec<PersistentLayer>`
      （或 `Vec` + 稳定 `rail_id` 句柄）；`set_persistent_layer` 语义从「覆盖」改「追加」（另留 `clear_persistent_layers`
      全量重置入口供热重载/重装配）；`ensure_persistent_layer` 去早退、逐个规格幂等构建缺失实例；
      `persistent_view_id()`→`persistent_view_ids()->Vec`、`persistent_dock()`→逐实例查询；`is_persistent(view_id)`
      改「命中集合任一」。
      验收 = configure 登记 Left(48)+Top(32) 两条，首帧两条各自构建、跨导航均不销毁；单条旧用例零回归
      > **交付（2026-10-27）**：`persistent_layer.rs` 两静态由 `Option` 改 `Vec`；`set_spec` 追加并按 `ui_name` 去重，
      > 新增 `specs()/currents()/persistent_view_ids()/persistent_docks()` 复数入口，单数入口保留为「首个」以兼容内容内缩等
      > 单轴语义；`is_persistent` 改「命中任一」；新增 `clear_specs()/take_built_ids()` 供重置。
      > `widget_factory.rs`：`ensure_persistent_layer` 去早退、遍历规格逐条幂等构建（按 `ui_name` 判重）；
      > `sync_persistent_active`/`render_persistent_tree_sync` 遍历全部 rail；新增 `clear_persistent_layers`（先摘实例表
      > 再 `unregister_view`，绕开 `is_persistent` 守卫真正销毁）。
      > `app.rs`：脏门控 `rail_dirty`、rail 脏位清除、resize 落位、按下/抬起/移动双发、`@click` 回调触发全部改为遍历
      > `persistent_view_ids()`；`rail_events` 改 `Vec<(rail_id, Event)>` 使各 rail 回调以自身视图触发。
      > 单条旧用例经 `cargo build -p huiyu-gui-designer` + `cargo test -p huiyu-gui-core --lib`（98 passed）验证零回归。
      > **剩余（归 D2/D3）**：多边内容内缩叠加（现仍只按「首个 dock」内缩单轴）、多例高亮独立语义（`rail_active_key`
      > 仍全局单映射）——属 D2/D3，本条不含。
- [x] D2 多边内容内缩合成：`inset_layouts`/`Dock` 几何从「单停靠轴扣一条带」升级为**多停靠带叠加**——
      内容可用区 = 窗口扣除（左+右宽、上+下高）后矩形，内容平移 = (Σleft, Σtop)。`app.rs` 内容 `locate_with_size`
      按合成可用区、渲染/事件双发遍历**所有** rail_id。
      验收 = 左条带 + 顶条带并存时，内容矩形在**两轴**同时内缩、与四条边各自条带严格不相交；无重叠/无坐标偏移
      > **交付（2026-10-27）**：`persistent_layer.rs` 新增纯几何 `content_area(&[Dock], w, h) -> (dx, dy, aw, ah)`
      > （dx=ΣLeft、dy=ΣTop、aw=w-ΣLeft-ΣRight、ah=h-ΣTop-ΣBottom）、`inset_layouts_multi`、
      > `resolved_rail_rect`（垂直带占满高、水平带宽度扣除左右带并从 ΣLeft 起算——**角落归属垂直 rail，
      > 任意两条 rail 互不相交**，避免 Left+Top 并存时左上角重叠导致事件双触发）、`place_rail_layouts_at`。
      > `widget_factory.rs` 加 `persistent_docks()`（已构建优先、回退规格），`ensure`/`navigate` 内缩与落位改走合成几何；
      > `app.rs` 导航/resize 内容 `locate` 按 `content_area`、rail 循环按 `resolved_rail_rect` 落位。
      > 单条停靠带时 `content_area`/`resolved_rail_rect` 结果与旧 `content_size`+`content_offset`/`rail_rect`
      > 逐项相等（旧 `inset_layouts`/`place_rail_layouts` 保留为委托新函数的兼容点）。
      > 验收单测 `ui::persistent_layer::tests`：5 项 headless 几何断言全绿（单边零回归、Left+Top 双轴内缩、
      > 四边累加、单边 rail_rect 不漂移、Left+Top 角落让位后三方两两不相交）。designer 构建 + core `103 passed` 零回归。
- [ ] D3 多例高亮语义：明确「多条 rail 各自 `active-group` 独立」（每 rail 一个 registry，组名可复用 `"nav"`）；
      `rail_active_key` 从全局单映射改为**按 rail 归属**（或仅「导航型 rail」参与内容高亮，装饰/工具型 rail 不高亮）；
      `sync_persistent_active` 遍历应同步的 rail。
      验收 = designer 现有单 rail 高亮行为不回退；新增第二条 rail 不污染第一条的当前项高亮
      > **交付（2026-10-27）**：根因是 [`set_active_by_key`] 会把整条 rail 的同组按钮按「等于 key 才亮」
      > 整体设值——施加到不含该 key 的 rail 上会清空其当前高亮（即污染）。解法：`WidgetRegistry::has_active_key`
      > 只读成员资格守卫，`sync_persistent_active` 仅对**真正拥有该 `active-value`** 的 rail 施加高亮。
      > 效果：导航型 rail 各自独立（内容视图映射到的 key 落在哪条 rail 就只点哪条），装饰/工具型 rail
      > （不含 nav 组或不含该 key）不受打扰；designer 单 rail 时该 rail 必含当前 key、守卫恒真 → 零回归。
      > `rail_active_key` 仍为「内容 ui → key」全局映射（单一映射源不变），归属判定下沉到 registry 成员探测，
      > 无需按 rail 拆表即达成「按 rail 归属」语义。core `103 passed` + designer 构建零回归。
      >
      > **A 组（D1/D2/D3）多例地基整体完成**——「多边并存 + 内容双轴内缩 + 高亮不串」达成，可独立交付关闭；
      > 后续 B（自由/角落停靠）、C（覆盖式 overlay）按需单列推进。

**B 自由定位与角落停靠（扩展 `Dock` 语义，依赖 A）** ✅ 已交付（E1 独立 `LayerAnchor` 角落停靠 + E2 resize/DPI 逐实例重算；内部自由矩形归 C 组 overlay）

- [x] E1 `Dock` 表达力扩展：在四边单轴条带外，新增「角落 + 二维 extent」与「自由矩形锚」形态
      （如 `Dock::Corner(边组合, w, h)` 或独立的 `LayerAnchor { rect_or_margin, z }` 规格，避免把 `Dock` 撑成巨石枚举）。
      设计须与 D2 内容内缩兼容（角落/自由层是**占用**内容区一角，还是**悬浮不占位**——按 overlay 与否分流，见 C）。
      验收 = 示例：右上角一块常驻信息条（贴角、内容让位）与自由坐标小工具条各一，构建/重排/resize 正确
      > **交付（独立 `LayerAnchor` 规格 + 占用型角落）**：新增 `LayerAnchor { Edge(Dock) | Corner{corner,w,h} }`
      > + `Corner{TopLeft/TopRight/BottomLeft/BottomRight}`——`Dock` 四边枚举原样包进 `Edge`、零改动，避免巨石枚举
      > （采用户选定形态）。存储 `PERSISTENT_SPEC` 元素 `Dock`→`LayerAnchor`、`PersistentLayer.dock`→`anchor`；
      > 登记入口 `set_spec`（包 Edge）保留 + 新增 `set_anchor`；读回 `persistent_anchors()`（全锚）/`persistent_docks()`
      > （仅 Edge，兼容点）。`content_area` 改吃 `&[LayerAnchor]`：Edge 对所触边**累加**、Corner 对所触两边**取 max**
      > 后叠加（**过预留**——受「单一矩形内容区」限制，角落连带让出整条所触边带，保证严格不相交）。
      > `resolved_rect(&LayerAnchor,&[LayerAnchor],..)`：Edge 沿用 D2 公式，Corner 贴角并**内移至相邻边带之内**
      > （`x` 越过 `ΣLeft`、右边内移 `ΣRight`…）与边 rail 不重叠；`resolved_rail_rect` 保留为 Edge 兼容别名内部转 `resolved_rect`。
      > `widget_factory`/`app.rs` navigate/resize 全链改用 anchors。真「贴一角其余照旧」的内部自由矩形无法用单矩形表达，
      > 归 C 组 overlay。**验收**：2 项新 headless 单测（`content_area_corner_reserves_two_axes` 角落双轴过预留、
      > `corner_block_yields_to_edge_and_content_is_disjoint` 角落内移避让边带且三方两两不相交）。
- [x] E2 resize 与 DPI 联动：多例 + 自由锚在 `handle_window_resize` 下逐实例按各自锚重算 `rail_rect`/`locate`，
      比例厚度（px vs %）语义与 §3.8 一致。
      验收 = 窗口缩放时四条边/角落各层落位无漂移，纯 headless `locate` 断言可验
      > **交付**：`app.rs` `handle_window_resize` 内容块按 `content_area(&anchors,..)` 内缩、rail 循环逐实例
      > `resolved_rect(&layer.anchor,&rail_anchors,logical_w,logical_h)` 重算落位（Edge/Corner 统一路径），与新窗尺寸
      > 严格绑定；DPI 重算仍走既有 `size_changed`/`draw()` 链未动。厚度本期恒为 px（与 §3.8 现状一致，% 未登记）。
      > `resolved_rect`/`content_area` 单测均按 `(win_w,win_h)` 参数化断言四边/角落在不同尺寸下无漂移，覆盖 E2 验收。
      > designer 构建 + core `105 passed`（含 7 项 persistent_layer 几何单测）零回归。

**C 覆盖式（overlay）常驻层（打破不相交前提，依赖 A，部分依赖 B）**

- [ ] F1 overlay 通道接入：覆盖式常驻层**不再**要求与内容矩形不相交，改复用框架既有浮层 z-order 与命中优先
      （`register_overlay` / Overlay 绘制层，见 ReadMe §2.3、§4 浮层与 FloatLayout/Dialog 路径）——
      rail 在上层命中，事件优先派发 rail、被覆盖内容不重复触发；渲染在内容之后叠加（沿用
      `render_persistent_tree_sync` 但走 overlay 绘制序）。
      验收 = 半透明覆盖条带下，点击条带区只触发 rail、点击裸露内容区正常；无双触发/无穿透误命
- [ ] F2 事件模型双轨：把「不相交双发」（贴边让位型）与「overlay 命中优先」（覆盖型）两条路径在同一多例常驻层
      中共存——每个实例按声明（贴边 vs 覆盖）选择去冲突策略；`app.rs` 事件派发按实例策略分派。
      验收 = 同屏并存「左贴边让位 rail（双发）+ 顶部半透明覆盖条（overlay）」交互互不串扰，各自事件语义正确
- [ ] F3 命中/穿透粒度：覆盖层是否吃鼠标（`is_interactive` 门禁、镂空聚光灯可点穿）按需登记，与 §2.3 Mask/scrim 语义对齐。
      验收 = 覆盖层可配「拦截 / 仅装饰穿透」两态并生效

**边界与明确不做（本期只登记）**

- 常驻层「可拖拽改厚度/停靠位」（用户运行时拖动 rail 换边）依赖 M15 拖拽基座与 M16 Splitter 容器化，本里程碑不做、仅留接口余地。
- 多例上限量、跨窗口常驻层共享（多 `window_id` 各一套）不在本期范围。

**建议交付序**：D1 → D2 → D3（A 组多例是一切地基）→ E1 → E2（自由/角落）→ F1 → F2 → F3（覆盖式最难，
放最后，因它要打破「不相交」这一贯穿布局/事件的核心前提）。若仅需「多边并存」，A 组即可独立交付关闭；
B/C 各自可延后单列。

**验收**：A 组以「两条 rail 并存 + 内容双轴内缩 + 高亮不串」构建期 `locate`/几何单测 + designer 单 rail 零回归为准；
B 组以角落/自由锚示例在 resize 下落位正确为准；C 组以「贴边让位 + 半透明覆盖」同屏并存、事件无双触发/无穿透
误命的实机交互可用性为准（交用户确认）。全部完成后回写 ReadMe §3.8「现状与边界」（届时「仅四边 / 单例 /
不相交」三条限制需相应改写）。

> 源码锚点：规格/实例静态与几何派生见 `huiyu-gui-core/src/ui/persistent_layer.rs`；构建/同步/叠加/幂等早退见
> `huiyu-gui-core/src/ui/widget_factory.rs` 的 `ensure_persistent_layer`/`sync_persistent_active`/
> `render_persistent_tree_sync`/`is_persistent`；内容内缩落位与事件双发见 `huiyu-gui-core/src/app/app.rs`
> （`inset_layouts`/`place_rail_layouts` 调用点、`rail_id` 双发、`handle_window_resize`）；overlay 命中优先范式参照
> `documents/float_layout.md`、`documents/mask.md` 与 `widget_factory.rs` overlay 注册路径；活样板
> `huiyu-gui-designer/{assets/ui/rail.ui, src/view/rail.rs}`、装配点 `huiyu-gui-designer/src/main.rs::configure`。

---

## M19 · macOS 高分屏渲染性能（P1）

> 触发来源：用户诉求 + 实测数据（2026-10-27）——release 版 example 在 macOS 运行**卡**，Windows 不卡。
> 本节登记实测取证与源码根因；改进项先登记、逐条评估后展开。

**实测取证**（本机 macOS 13.6.7 Retina，`cargo build -p huiyu-gui-example --release`，fat LTO + opt-level=3）：

- 启动中心逻辑 1080×720 → **物理 2160×1440 @ scale 2.0**（日志 `Logical size: 1080x720, Physical size: 2160x1440, Scale factor: 2`）。
- 首帧（full damage）`present cost = 107 993 µs ≈ 108 ms`（`window.rs::present` 计时，含图元光栅 +
  pixmap→buffer 整幅 swizzle + CG 上传）——单帧交互理论上限 ≈ 9 fps，与「卡」的体感吻合。
- **空闲不转**：idle CPU 0.1%（`ControlFlow::Wait` + 无脏不提交早退 + 定时器保活守卫均有效）——
  问题只在**交互帧**（hover/移动/resize/导航）的单帧成本，不是空转。

**根因分析**（源码为准，多因叠加；解释「macOS 卡、Windows 不卡」）：

1. **Retina 4× 像素量**：桌面默认 CPU 软渲（tiny-skia），光栅、字形（2× 字号逐像素栅格）、整幅
   RGBA→0RGB swizzle 拷贝全部随**物理**像素数线性走——同窗口 2160×1440 = 311 万像素，而 Windows
   100% 缩放同窗口 1080×720 = 78 万像素，**4 倍成本差**。这是两端差异的第一放大项。
2. **macOS 呈现端脏区优化归零**：`softbuffer 0.4.8` 的 macOS 后端 `backends/cg.rs` 中
   `present_with_damage(self, _damage) { self.present() }`——**忽略脏矩形**，每帧重建整幅 `CGImage` +
   `CALayer.setContents` 整窗提交；而 `backends/win32.rs` 实现了真正的分块 BitBlt。框架辛苦算出的
   脏区在 macOS 只剩「pixmap→buffer 少拷贝」半截收益，**上传恒整屏**，高频 hover 帧逐帧全额付出。
3. **光栅单核**：`tiny-skia 0.12.0` **已无** `multithread` feature（0.11 及以前有，registry 实物 Cargo.toml
   核实仅剩 `std/simd/png-format`），整窗光栅在单线程完成，多核 Mac 用不上。
4. **GPU 路径未启用**：`render-wgpu`（GPU 光栅 + 直出）是 opt-in feature，release example 默认未开；
   桌面默认恒为 tiny-skia + softbuffer 软路径。

**改进候选**（先取证再动手，均须给出前后帧耗时对比）：

- [x] N1 macOS A/B 实测 `--features wgpu`（GPU 光栅+直出）release 版帧耗时——**2026-10-27 已测，一边倒**：
      同机同页（2160×1440 @ scale 2.0），软路径首帧 present **107 993 µs** vs wgpu 版启动序列 5 帧
      **1 724 ~ 9 012 µs**（中位 ≈ 4.8ms，提速 **12~63×**），全程 0 error/panic、空闲后无新增帧
      （无脏不重绘守卫在 GPU 路径同样生效）。日志 `/tmp/huiyu_wgpu_run.log`。
      **遗留**：交互帧（hover/拖窗/resize）逐帧分布与用户体感终确认待补窗口实测后进行
- [~] N2 光栅并行化评估：**按 N1 达标降级为登记不做**——GPU 路径下光栅不再在 CPU，分带 rayon 并行
      只在「必须保留软路径」的场景才有意义；若未来出现 wgpu 不可用环境（软件设备/受限 WebView）再重启
- [~] N3 macOS 提交路径优化：**按 N1 达标降级为登记不做**——自研 `PresentSurface` 的的收益上限是
      「软路径少上传」，仍改变不了软路径 4× 像素光栅的大头；wgpu 直出已整体绕开 softbuffer cg 后端
- [x] N4 `render_scale` 接线（**2026-10-28 已交付**，mac 默认配置主线）：DSL `render-scale` +
      两处门面 + 桌面建窗/DPI 站点统一口径 + 渲染层最近邻上采样铺满；实测见下方执行记录 T2

**伴随登记（2026-10-28）· mac 偶发「运行不出窗口」（进程存活）**：触发来源=用户诉求（终端
`cargo run --release` 软路径，**经常**出现、进程一直活着但屏幕无窗；自动化连跑 5/5 未复现）。
三个源码嫌疑（按现场表现三分）：

1. **`resumed` 主线程 block_on 链死锁**（嫌疑最大，与「进程活着没窗口」吻合）：主线程在事件循环
   回调内连续 block_on（`load_ui` 注册视图 → 逐窗 `register_view_with_components*` →
   `build_view_content_with_persistent_inset` → `windows` 写锁插入表），若 UI 循环线程某条消息
   处理中持全局注册表锁并 await 一个只有主线程 `user_event` 才能兑现的回投（proxy 事件在 resumed
   返回前无法派发），即成环——窗口创建与 `set_visible(true)` 都排在链后，永不出窗；
2. **窗口已绘制但未浮上来**：`set_visible(true)` 已执行、present 已提交，但 OS 层窗口未成为
   前台可见（winit 0.30.13 已有 activateIgnoringOtherApps，理论不该，需现场排除）；
3. **（仅 wgpu 形态）GPU 初始化 panic 即退**：`window_parts.rs` 四处 `expect`（adapter/device/
   format）时序在 `create_window` 之后、`set_visible(true)` 之前，失败即「进程秒退 + 屏幕零痕迹」
   ——用户现场为「进程活着」，本条与该现象不符，仅在建 wgpu 版时留意。

**现场判定三步**（下次不出窗口时执行，日志尾线即分诊器）：
① `tail -30` 运行日志——停在 `=== Creating window ===`/`Calculating layout` 之前 → 嫌疑 1；
出现 `present cost` 却无窗 → 嫌疑 2；
② `P=$(pgrep -f huiyu-gui-example); sample $P 3 -mayDie > /tmp/hy_stuck.txt`——主线程栈若停在
`block_on`/`futex_wait`（tokio 锁等待）即坐实嫌疑 1 并给出持锁环；
③ cmd+tab / Dock 确认窗口是否其实存在（区分嫌疑 2）。
取证后再定修复方案（候选：注册/构建链挪出主线程回调、或锁序审计 + 超时告警），先取证不动手。

- [ ] N5 按上述三步完成一次现场取证（需用户侧复现窗口），据栈定位归因并登记修复项

**执行记录（2026-10-28，T0 → T3⑥ 已落地；桌面 P1 并行在本机实测 −16%，移动端 T3⑦ 待真机）**

*T0 分相 + 类别桶*（release，1.0 档 2160×1440，5 帧）：`present` = **raster 70~128ms + copy 3~12.6ms
+ buffer_mut 3µs~5.8ms + submit 29µs~29.6ms**，raster 恒占 **75~95%** ⇒ 计划里「T3 的条件（raster 为
绝对大头）」成立。桶内：`text` 首帧 25ms、字形缓存预热后 1.8~2.7ms（62 图元）；`vector` 68~126ms
（104 图元）；单图元 max **39.7~55.5ms**、`slow>1ms` 仅 11~17 个 ⇒ **少数巨兽**，不是普遍偏贵。

*T1 零拷贝 CG 提交面：暂缓（前提被证伪）*。计划假设「upload 是大头」，实测不成立：softbuffer
0.4.8 `cg.rs` 的 `present_with_damage` 虽忽略脏区，但 `CGDataProvider` 直接包住 buffer、**不复制像素**，
`submit` 实测 29~33µs（偶发 29.6ms 为 CA 事务提交尖峰）。真正可省的只剩 `buffer_mut` 每帧
`vec![0; w*h]`（12MB ≈ 5.8ms）。且落点受依赖方向限制（`platform-desktop → core`，core 无法反向
构造平台 surface），需改成「渲染器自持呈现面」而非 core 工厂——收益 ~6ms/帧，暂不排期。

*T2 `render_scale` 接线：已交付*。DSL `render-scale`（`(0,4]`，支持 `%`）+ `global_api`
`set_current_window_render_scale` / `set_window_render_scale` + 桌面建窗两处与 Moved/Resized/
ScaleFactorChanged 三处统一走 `render_device_scale()`；`resize_surface` 与 `sync_surface_transition`
收敛到同一个 `surface_render_sizes()`（此前每次 `Resized` 都把封顶整体还原成全物理 2×，macOS 启动
即发一次）。渲染层新增 `supports_upscale_output()` / `set_output_size()`，tiny-skia 在拷入呈现缓冲时
**最近邻上采样铺满**（softbuffer cg 用 `kCAGravityTopLeft`、win32 用 `BitBlt`，都不拉伸，铺满必须在
渲染层做）；不支持上采样的后端保持「呈现面 == 渲染面」旧口径并告警一次。单测 3 个（全量上采样 /
脏区映射到输出空间 / `out==pixmap` 恒等零回归）。

⚠ **两个已修的坑**：① `.ui` 由 `#[view]` 宏 `include_str!` **编译期内嵌**，运行期改 `.ui` 再跑旧
二进制毫无影响（此前全部 render-scale A/B 因此作废，必须改档 → 重建成 → 再测）；② 上采样全量分支
曾用 `pixmap` 字节长度做目标下标边界判据，输出大于 pixmap 时提前 `continue`——0.5 档实际只铺满顶部
1/4 行（copy 只要 1.6ms 的「假快」）。判据必须是 `buffer.len()`，已由单测锁死。

*T3① 轴向渐变直填：已交付*。T0 的慢图元明细定位到唯一巨兽：**`rect 1080x720 grad` = 整窗渐变
背景，单图元 39.7~55.5ms**（占 raster 43~60%、占 present ~40%），量级远超并行能拿的份额。根因是
tiny-skia 渐变 shader 逐像素求值（2160×1440 ≈ 12.9ns/px）。修法 `fill_linear_gradient()` 的第一形态
`fill_axis_gradient()`：轴向渐变 + 设备像素对齐 + 无圆角/描边/变换的矩形，退化为「每行/每列算一次
颜色 + 整段填充」，不满足条件原样交回 shader。

⚠ **结论纠错**：该形态上线后「没有任何『未接管』日志」曾被误读成「快路已生效」。实际上一行诊断在
采样时被 `head` 截断，把 bail 日志补进采样脚本后立刻看到真相——整窗背景是
`linear-gradient(135deg, ...)`，`dir=(0.7071,0.7071)`，**方向非轴向，快路从未接管**，44ms 一直是
shader 在跑（这也解释了 0.5 档 777k px 也是 11.2ms ≈ 同样 14ns/px 的巧合）。教训：诊断日志必须
进采样表格，且「无日志」不能等同于「走了快路」，要有一条**命中时**才打的成功日志。

*T3② 任意方向直填（1024 级 LUT + 整数定点）：已交付（本里程碑最大单点收益）*。轴向只是特例，
真正的通用解是：线性渐变的 `t` 是仿射量，可把 `t ∈ [0,1]` 预烘成 1024 级色表（4KB，恰好在 L1），
逐行用 `i32` 定点推进 `t`，每像素只做「一次加法 + 移位 + 查表 + 32 位 store」；轴向（一整行 `t` 跨度
不足半级）仍走「每行/每列算一次 + 整段填」。三道护栏：①相邻色标间距 < 1/1023 且颜色差 > 4/255 时
交回 shader（否则量化会把该段压成一级、出现色阶断层）；②四边必须设备像素对齐；③无圆角/描边/用户
变换。量化误差上界「半级」＝色标总跨度/2046（白→黑也只有 0.125/255），低于 8 位输出台阶。

实测（release，本机 2 物理核）：

| 项 | 1.0 档（2160×1440） | 0.5 档（渲染 1080×720 → 上采样） |
|---|---|---|
| 整窗渐变单图元 | **43.1~45.3ms → 3.5~6.7ms**（≈10×，1.1~2.1ns/px） | **11.1~11.2ms → 1.1~1.9ms**（≈9×） |
| 整帧 `raster` | 87~115ms → **41~63ms** | 44ms → **10~12ms**（稳态） |
| 首帧 `present` | ~125.9ms（T0 起点）→ **59.7/60.4ms** | 44.5/49.9ms → **45.0/40.7ms** |
| `present` 中位 | —（1.0 档空闲后基本不再出帧） | 47.2ms → **42.1ms**（n=48，28.1~70.6） |

单测 5 个（垂直 / 水平 3 色标 / 斜向 / 斜向 3 色标真实配色 / 色标过密兜底），全部以
`paint_for` + `fill_rect` 旧路径作参考实现逐像素对照（容差 2/255）。过程中被单测抓到一个真 bug：
「四舍五入半级」写成了 `+ SCALE/2`（半张色表 ≈ 512 级偏移），正确是 `+ (0.5 << 16)`。

*T3④ 免遮罩直绘 + 裁几何：已交付（第二个巨兽，也是最反直觉的一个）*。T0 归因里
`rect 185x200/r12 clip1070x574` ×7~8 每张 1.4~2.9ms、合计 12~18ms，第一反应是「圆角矩形走
`draw_path` 通用路径、进不了矩形直填快路」。用 tiny-skia 微基准一测（370×400 设备像素、
2160×1440 pixmap）才发现**圆角几何根本不贵**：

| 场景 | 耗时 |
|---|---|
| `fill_path` 圆角矩形（无 clip） | **97.5 µs**（0.66ns/px） |
| 同上**带全屏裁剪遮罩** | **1379 µs（14×）** |
| `fill_rect` 内区 322×352（无 clip） | 20.7 µs |
| 同上带遮罩 | **950 µs（46×）** |
| `fill_path` 同尺寸整窗圆角矩形 | 790 µs |

真凶是 **tiny-skia 的遮罩 blitter**：只要传了 `Mask`，逐像素从「直写」退化成「读 u8 遮罩 +
混合」，约 10ns/px。而这些卡片完整落在 ScrollView 视口（1070×574）内部，遮罩对每个被触及
像素都是满覆盖 255——纯属白付。修法两处，都在渲染器内部、零 API 变更：

1. **`draw_path` 按包含关系免遮罩**：形状包围盒（含描边垫 + 1px AA 余量）完整落在「裁剪矩形 ∩
   画布」内时直接 `clip = None`，连遮罩槽都不碰（连带收益：不再触发 mask 未命中的
   `clear_mask_region` + 整幅 `fill_path`，那是 ms 级）。判定必须用**交集**而非裁剪矩形本身
   ——裁剪窗越出画布的部分没有遮罩像素；比较前还要把逻辑坐标包围盒乘 `scale_factor`。覆盖面是
   全图元（圆/椭圆/多边形/描边/弧/扇形），不只圆角。
2. **被视口边缘切到的圆角矩形改「裁几何」**：ScrollView 首尾总会有半张卡片，切口落在**直边**上
   时可见区域仍是一个圆角矩形（被切那侧圆角归零），用同口径贝塞尔路径直绘，与遮罩硬切逐像素
   等价。三道回退护栏：切口切进四角圆弧（残弧不能近似成直角）、裁剪边非设备整像素（硬切会比
   遮罩的 AA 边多覆盖近半像素）、填充是渐变（端点绑定原矩形包围盒，换路径配色会整体漂移）。

实测（release，1.0 档 2160×1440）：

| 项 | T3② 后 | T3④ 后 |
|---|---|---|
| 单张卡片 | 1.4~2.9ms ×7~8（合计 12~18ms） | **从慢图元榜单消失**（全部 < 800µs） |
| 首帧 `raster` 中位 | 50.9ms | **24.0ms（2.1×）** |
| 首帧 `present` 中位 | 60.4ms | **33.3ms（1.8×）** |
| 稳态 `raster` | 26~33ms | **13.7~19.4ms** |
| 稳态 `present`（raster + copy） | 29~39ms | **17~25ms** |

单测 6 个（`clip_mask_shape_inside_tests`）：①完整落在裁剪内 ⇒ 像素与「无裁剪」逐字节一致
**且**遮罩缓存计数为 0（正信号，不再靠「没日志」推断）；②被切到时裁剪语义不变；③与参考实现
（原路径 + 遮罩）逐字节一致；④切口进圆弧必须回退；⑤裁剪边非整像素必须回退；⑥形状与裁剪窗
完全重合时与遮罩路径一致。

⚠ **踩坑记录**：第一次落地只做了①，跑出来「慢图元从 7 张缩到 1 张」，剩下那张 ~1ms 是第一个
真正需要遮罩的形状在付 mask **未命中**（清旧区 + 整幅重填 2140×1148）。补②之后卡片全部消失。
另：`copy` 也顺手验过——现有 `chunks_exact(4)` 标量 swizzle 单独跑 12.4MB 只要 **2.96ms
（8.4GB/s，已到带宽上限）**，in-app 的 9ms 主体是 softbuffer 每帧新分配 12.4MB 的**冷页**，
属 T1「零拷贝呈现面」范畴，swizzle 无快路可拿（已用微基准排除，避免白改）。

*T3⑤ 文本两趟化：已交付（T3⑥ 的前置项）*。cosmic-text 的 `shape_until_scroll` 与 swash 的字形
栅格化都要独占 `&mut FontSystem` / `&mut SwashCache`，天生互斥——让 n 个带线程在绘制途中各自抢锁，
只会在同一把锁上排队，白付竞争后比串行还慢。故拆两趟：

1. **第一趟（串行）** `warm_text_snapshot()`：遍历本帧图层，把所有 `Shape::Text` 预热进
   `text_bitmap_cache`，取出只读快照 `Arc<TextSnapshot>`（`TextCacheKey`＝内容/族/字号/颜色/
   缩放/字重/样式 → `Arc<CachedTextBitmap>`）。整趟只加一次锁（逐条 `lock()` 是 O(n) 次 futex 往返）；
   同一帧内同段文本重复出现（列表每一行的同名列）靠 `contains_key` 早退，只算一次。
2. **第二趟（各带并行）** `draw_text_shape` 优先查快照（`Some(snapshot)` 时连缓存表的锁都不抢），
   命中即 blit；`None`（顺序路径）仍查原缓存表，行为与旧实现一致。带模式下走到「未命中」属
   **预热漏项**，打一条日志以便定位「两趟收集范围与绘制范围不一致」。

顺带把「需独占字体状态」的那段从 `draw_text_shape` 抽成 `rasterize_text_bitmap()`，让预热能直接
复用同一份光栅化实现（含子像素/超采样两条分支），不必为预热伪造一次绘制。

实测（首帧，62 个文本图元）：串行路径 `text` 桶 **14.9~22.2ms**；两趟化后同一帧各带 `text` 桶合计
仅 **2.5~3.6ms**（余下的 shaping/swash 全在第一趟、不计入任何带）——这正是 T3⑥ 串行段的硬地板。

*T3⑥ 行带并行：已交付（feature `hy-par-raster` 默认关）*。按本节下方「架构 / 耦合点 / 门控」实现，
关键取舍与实测如下。

**实现要点**：`band_y0: Option<i32>` + `full_h: u32` 两个字段让同一个 `draw_*` 在带实例里自动落带
（`Transform::from_row(sf,0,0,sf,0,-y0)`，文本 blit 直接减 `dy`、裁剪矩形同步平移）；带 pixmap 只有
带高，越界由 tiny-skia 按尺寸拒绝。带实例除画布几何外**全部 `Arc` 共享**主实例的字体系统/字形缓存/
宽度缓存。写回走 `std::thread::scope` + `chunks_mut(band_h*stride)`，各带画完直接
`copy_from_slice` 到自己的行段，**零中间缓冲**；带 pixmap 进 `band_pool` 复用，避免每帧新建
4 块 3MB（零初始化 memset）。门控三道：图元数 < 24、带高 < 96px、核数 < 2 都走原顺序路径；
运行期 `HYGUI_PAR_RASTER=0` 一键回退做 A/B，`HYGUI_PAR_RASTER_BANDS=<n>` 覆盖带数。

**实测（本机 2 物理核 / 4 逻辑核，1.0 档 2160×1440，166 图元 = 62 文本 + 104 矢量，release）**：

| 项 | 串行（`HYGUI_PAR_RASTER=0`） | 4 带并行 | 变化 |
|---|---|---|---|
| 首帧 `raster`（6 轮交替，中位） | 30.5ms（29.7~42.4） | **25.7ms**（24.9~28.7） | **−16%** |
| 首帧 `raster`（带数标定那批 3 轮，中位） | 32.3ms | **27.2ms** | −16% |
| 各带 `text` 桶合计 | —（串行即 14.9~22.2ms） | 2.5~3.6ms | 文本几乎全落到串行预热段 |
| 矢量桶 | 14.5~20.2ms | 24.3~29.6ms（各带合计） | **↑1.6×**（每带固定开销） |
| 临界路径（最慢带） | — | 8.0~11.1ms | 并行墙钟 ≈ 预热段 + 最慢带 |

带数标定（每档各 3 轮中位；用「临界路径 / 总计算量」两列，因为它们与首帧冷热、总帧数无关）：

| 带数 | 最慢带（临界路径） | 各带合计（总计算量） |
|---|---|---|
| 2 带 × 720px | 11.5ms | 19.1ms |
| 3 带 × 480px | 10.5ms | 23.1ms |
| 4 带 × 360px | **8.3ms** | 28.6ms |

带数越多临界路径越短、总计算量越大（每带各有一套 `ClipMaskCache` 与 `paint_for` 重建，遮罩形状在
4 条带里各建一次）。本机 4 带墙钟最好，故默认沿用 `available_parallelism()`（逻辑核，上限 8）；
不同机型的最优带数无普适解，留 `HYGUI_PAR_RASTER_BANDS` 标定。

**为什么首帧只拿到 −16%（而不是 Amdahl 估的上限）**：首帧的 shaping + 字形栅格全落在
`warm_text_snapshot` 的**串行**段（约 19~21ms，占首帧 raster 的 2/3），并行只作用于其后的矢量/位图
blit（8~11ms）。稳态（字形缓存已热）时串行段近乎归零，墙钟 ≈ 最慢带 **8.3~11.1ms**，对照串行稳态
（`text` 2~3ms + 矢量 14~18ms ≈ 16~21ms）约 **1.6~2.3×**——与本节按核数估的 1.25~1.4×（那时还没算
T3⑤ 把文本移出并行段）方向一致、幅度更高。

⚠ **本 demo 采不到稳态帧**：example 只在启动瞬间渲染 1~3 帧即进入空闲（`ControlFlow::Wait`），
25s 采样仅 3 帧；hot-reload 只重建组件树、不投递重绘（8s 内零新增帧）。故上表「稳态」是**按临界
路径推算**、并由 T3④ 时期的稳态串行帧实测做对照，不是直接测出的并行稳态帧。

⚠ **三个已修的坑**：
1. **免遮罩判定误用带高**（★ 最严重，一度让并行比串行还慢）：`shape_inside_clip` 的「画布下界」
   被写成带的行范围，于是横跨两条带的卡片永远判不出「完整落在视口内」，每条带都白建一次遮罩；
   遮罩路径逐像素读改写比直写慢 10~46×（见 T3④），`vector` 各带合计因此从 14ms 抬到 **42~60ms**，
   并行整体**倒退 10%**。判定必须用整幅 `full_h`——带外的行不是「裁剪边界」而是根本不存在。
   已加回归单测 `band_inside_clip_judged_against_full_canvas`（正例跨带须命中、负例裁剪切到一半须回退）。
2. **`full_h` 从不随 resize 更新**（顺带查出）：`full_clip` 判定与渐变的纵向 clamp 会一直用旧高度；
   现于 `resize` / `resize_preserving` 同步（仅主实例，带实例每帧新建）。
3. **feature 转发链缺失**：`Cargo.toml` 注释里写的 `--features hy-par-raster` 在 example 上根本跑不通
   ——`dep/feat` 语法只认**直接依赖**，render crate 是传递依赖，必须逐层转发
   （`core` → 门面 `huiyu-gui` → `example`，弱依赖用 `?/`）。

单测 5 个（`par_raster_tests`）：①`parallel_matches_sequential_bytes`——同帧同实例参数、只切
`PAR_RASTER_TEST_OVERRIDE`，行带与顺序路径**逐字节**一致；②`band_plan_covers_full_canvas`——切带
覆盖整幅、不漏行；③`band_plan_bails_when_not_worth_it`——图元数/带高不足时回退串行；
④`band_inside_clip_judged_against_full_canvas`——带模式免遮罩按整幅画布判定（跨带正例命中、
裁剪切到一半负例回退）；⑤`band_damage_reports_whole_strip`——带模式脏区按整条带上报。
`--features hy-par-raster` 下 34 passed + 1 预失（缺 `msyh.ttc` 的既有项）。

*性能插桩（`raster cost` / `slow shapes` / `grad 直填`）：已随本轮重建并升级*。`render_to_buffer` 每帧
打一行分相计时，括注分「顺序」与「par」两种形态（`par N 带 × Hpx 最慢带 … 各带合计 …`），外加
`slow shapes:` top-8（>800µs 图元的类型/几何/裁剪窗/圆角/渐变标记）与渐变快路命中日志。
逐图元 `Instant::now()` 约 20ns，本页 166 图元合计 ~3µs，相对毫秒级光栅可忽略，故默认开启；
`HYGUI_RASTER_PROFILE=0` 可整体关掉。带模式只累加分桶、不维护慢图元榜——同一图元每带都画一次，
上榜会把同一行重复 N 次反而盖住真凶。

*T3③ 行带并行：跨平台方案（2026-10-28 登记；P0 前置项见本节末「现状对齐」；桌面 P1 已按此交付，
见上方 T3⑥）*

**事实：除 Web 默认（GPU）外，四端光栅都是「tiny-skia 单线程、整窗一次跑完」。**

| 平台 | 默认光栅后端 | `render_scale` 上采样 | 并行可行性 | 已知数据 |
|---|---|---|---|---|
| 桌面 mac/win/linux | tiny-skia CPU（平台策略已拍板恒软路径） | ✅ `render_to_buffer` 已上采样 | ✅ 直接可用 | **已实测**：1.0 档 raster 占 present 75~85% |
| 桌面 `--features wgpu` | `WgpuRender` GPU | ❌ 回退缩小呈现面 | ❌ 光栅在 GPU，无意义 | — |
| Android | tiny-skia CPU + `AndroidSurface`（`present_rgba` 零拷贝） | ❌ 未接（不走 `render_to_buffer`） | ✅ | 待实测；无 copy 段 ⇒ raster 占比更高 |
| iOS | tiny-skia CPU + `MetalSurface`（`render_to_buffer` + 整幅 `replaceRegion`） | ✅ 同上采样路径 | ✅ | 待实测 |
| Web（默认） | `WgpuRender`（WebGPU） | — | ❌ | — |
| Web（soft 回退） | tiny-skia CPU + `WebCanvasSurface`（零拷贝） | ❌ 未接 | ⚠️ 需 `SharedArrayBuffer`（COOP/COEP） | 多数宿主拿不到 |

**收益估算（Amdahl = `raster 占比 × (1 - 1/N_eff)`）**

| 平台 | 物理核（典型） | `N_eff`（含内存带宽/cache 折损，经验 0.6~0.75×N） | 估算倍数 |
|---|---|---|---|
| 本机 mac（**2 物理核** / 4 逻辑） | 2 | ≈1.4 | **≤1.4×**（上限，实测占比 85% 时 ~1.3×） |
| Windows 笔记本（4 核 + 1080p 100%） | 4 | ≈2.6 | 1.8~2×（raster 绝对值本就小） |
| Android（8 核 2+6） | 8 | ≈3.5 | **2~2.5×**（无 copy 段） |
| iOS（6 核） | 6 | ≈3 | 1.8~2.2×（整幅 `replaceRegion` 是固定税） |
| Web-soft（4 核，wasm 线程有开销） | 4 | ≈2 | 1.6~1.9×（且常因缺 SAB 不可用） |

⚠ **并行后瓶颈会转移，必须与「零拷贝呈现面」配套**，否则收益被固定税吃掉（2026-10-28 实测：0.5 档
present 42.1ms 里 raster 只占 10~12ms，`submit`（CA 事务提交）23ms 才是大头 ⇒ **0.5 档并行几乎无收益**；
并行只在 1.0 档（raster 占 85%）成立）。移动端走 `present_rgba` 零拷贝、无此税，收益比率天然更好。

**架构：只能按「行带」并行，不能按图元并行。**
- 按图元并行会破坏 z-order（重叠图元必须串行合成）。
- 正确做法：把脏区 bbox 的 **y 范围切成 N 个连续带**，每带独立 pixmap（`w × band_h`）+ 独立坐标平移，
  **带内严格按原绘制顺序重放全部图元**；带与带像素不相交 ⇒ 语义与串行完全等价；收尾 N 个带 memcpy
  回主 pixmap 对应行段（整幅 12MB，计入 copy 段）。
- **切带必须负载均衡，不能等分**：等分会把重图元全挤进一个带。光栅前用「图元包围盒面积 × 类型权重」
  算一张**行负担直方图**，在累计和上切 N 段——既保证 y 连续（像素不重叠），又均衡负载。带数取
  `核数 × 2~3`（让 rayon 摊平残余不均），带高对齐 32/64 行的倍数。

**必须改动的耦合点（成本的真实来源）**

| 耦合点 | 现状 | 需要做的 |
|---|---|---|
| `ClipMaskCache` | mask 与 pixmap 同尺寸（全屏 2MB+） | 每带一套 `w × band_h` mask 缓存，`clear_mask_region` 记账随带 |
| 文本 blit | 直接 `pixmap.data_mut()` 手写混合 | 目标改带 pixmap；shaping 与字形栅格**留在单线程预生成**，并行只做 blit（**两趟法**） |
| 图元坐标 | 绝对坐标 | `draw_*` 入口注入 `y_off = -band_y`，越界由 tiny-skia 按带尺寸自动裁 |
| `save_background` / `restore_background` | 全幅 clone / 回拷 | 保持串行，不参与并行 |
| `blit_scroll` | 已默认关闭（拖影） | 不用管 |

> **两趟法是成败关键**：cosmic-text shaping + swash 栅格是**有锁的共享状态**，让 N 个线程直接进去抢锁，
> 收益会被锁竞争吃光甚至变负。顺序必须是「单线程 shaping → 字形位图入缓存 → 再并行 blit」。

**门控（不做门控反而会掉帧）**
- 脏区面积 < 0.5M px 或图元数 < 12 → **走现有单线程路径，零回归**；只对全量帧 / 大脏区帧并行。
  （落地取「图元数 < 24 或带高 < 96px」两条，脏区面积阈值未用——带路由发生在 `rasterize_layers`，
  此时脏区账尚未结算。）
- feature `hy-par-raster` 默认关；运行期 `HYGUI_PAR_RASTER=0` 一键回退（A/B 用），
  `HYGUI_PAR_RASTER_BANDS=<n>` 覆盖带数（原方案拟名 `HYGUI_RASTER_THREADS`）。
- 默认带数取 `available_parallelism()`（逻辑核，上限 8）。原方案拟「取物理核（available/2）避免
  2P/4L 超订」，但实测超订反而更好：4 带临界路径 8.3ms < 3 带 10.5ms < 2 带 11.5ms，墙钟也是 4 带最优
  （总计算量虽大 50%，但 4 条带真并行吃掉）⇒ 保留逻辑核默认，另留旋钮给别的机型标定。

**平台差异处理**

| 平台 | 额外要做 |
|---|---|
| 桌面 | 无（直接收益） |
| Android | worker 线程 `setpriority`（ART/JIT 与后台线程会被降权，不设则小核上跑不动）；**默认线程数压到 2** 避免大核全开触发热节流；只在 `render_scale ≥ 1.0` 的大帧启用 |
| iOS | 无特殊；但优先级低于并行——先解决整幅 `replaceRegion` 的固定税更划算 |
| Web-soft | 需 `wasm-bindgen-rayon` + `SharedArrayBuffer` + COOP/COEP 响应头，多数宿主不满足 ⇒ **默认不做，仅留 feature 门**；Web 默认走 wgpu 本就无必要 |
| wgpu 路径 | 不做（光栅在 GPU） |

**阶段与工作量**

| 阶段 | 内容 | 验收 |
|---|---|---|
| **P0 前置**（建议先做，理由见下） | ① 定位「巨兽图元」（实测单图元 max 44~97ms ⇒ 极少数图元吃掉 vector 桶 60~70%）；② 文本两趟化（text 桶与分辨率弱相关 ⇒ 缓存/逐字混合是主因）；③ 零拷贝呈现面（省每帧 `buffer_mut`） | 各给前后 present 对比 |
| **P1 桌面行带并行** | 架构 + 耦合点 + 门控全部 + 单测（带边界接缝像素级一致 / 门控回退 / `out==pixmap` 恒等零回归） | 本机 1.0 档 60 → ~46ms（1.3×）；264 个既有测试不变 |
| **P2 Android/iOS** | 补计时插桩（`present_rgba` / `replaceRegion` 分段）→ 实测 raster 占比 → 决定是否启用；Android 加线程优先级 | 需真机，raster 占比 ≥ 60% 才开 |
| **P3 Web-soft** | 仅登记，不排期 | — |

工作量：P1 是 **3~5 天的侵入式改造**（15 个 `draw_*` 的目标绑定 + mask 缓存 + 文本 blit + 带切分器）；
P0 的巨兽定位半天，单点优化 1~2 天可拿 30~50%。

**顺序建议（比方案本身更重要）**
1. **先 P0，不要直接上并行**：并行最多拿 `1/N_eff`，P0 是「把那部分工作量直接变没」，对**所有平台同时
   生效**且不引入线程语义风险；并行对低端设备还有热节流反噬。
2. **并行只做桌面 P1，移动端按实测决定**；移动端更该先吃 `render_scale`（已交付 4~9× 像素↓）+ 零拷贝。
3. **并行与零拷贝呈现面必须同批交付**，否则桌面并行后固定税占比上升。
4. 风险点：本机仅 2 物理核，P1 上限 1.3~1.4×；若目标是体验，**「0.5 档 `render_scale` + P0 单点优化」
   的组合收益（已实测 43.1ms → 3.5ms 级）远大于并行**。

**现状对齐（2026-10-28 落地后回看这条方案）**
- **P0①「巨兽定位」已交付且结论被证实**：巨兽只有 1 个（整窗 135° 渐变背景 40~55ms），做成 T3①②
  直填后 **43.1~45.3ms → 3.5~6.7ms（≈10×）**，一次性拿到的比全部并行上限（1.3×）还多一个量级
  ⇒ 「先 P0 再并行」的顺序判断成立。
- **P0③「零拷贝呈现面」前提被证伪**：softbuffer 0.4.8 cg 的 `CGDataProvider` 不复制像素，`submit` 仅
  29~35µs；`buffer_mut` 在 1.0 档实测只有 4~6µs（缓冲被复用），仅 0.5 档首帧出现 5.8ms（新分配）。
  ⇒ 该项不排期（详见上方 T1）。
- **P0②「文本两趟化」已交付**（T3⑤）：串行预热 + 各带只查表 blit，把 shaping/字形栅格整段移出并行区，
  首帧 `text` 桶从串行的 14.9~22.2ms 变成各带合计 2.5~3.6ms。
- **端口径刷新**：1.0 档 present 59.7ms = raster 50.9 + copy 8.5 + buffer_mut 5µs + submit 35µs
  （raster 占 85%，并行适用）；0.5 档 present 42.1ms = raster 10~12 + copy 5.0 + buffer_mut 1.5 +
  **submit 23**（raster 仅占 25%，**并行不适用**，该档瓶颈属 T1/N3「macOS 提交路径」范畴）。
- **T3④ 落地后并行上限再降一档**：1.0 档稳态已到 `present 17~25ms = raster 13.7~19.4 +
  copy 3.1~6.2`，raster 占比从 85% 落到 **~78%**，2 物理核的并行收益上限随之降到 **~1.25×**
  （原估 1.3~1.4×）。每完成一个 P0 单点，并行的账面收益就再薄一层——「先单点、后并行」的顺序
  判断第三次被数据证实。

*待办（按 ROI 排序）*
- [x] T3⑤ 文本两趟化：**2026-10-28 已交付**——串行 `warm_text_snapshot` 预热 + 各带只查表 blit，
      shaping/字形栅格整段移出并行区（实施细节与实测见上方 T3⑤）
- [x] T3⑥ 行带并行 P1（桌面，feature `hy-par-raster` 默认关）：**2026-10-28 已交付**——按上方
      「架构 / 耦合点 / 门控」实现 + 5 个单测；本机（2 物理核/4 逻辑核）首帧 `raster` 30.5 → 25.7ms
      （−16%，首帧瓶颈是串行预热段），临界路径 8.3~11.1ms，稳态推算 1.6~2.3×
- [ ] T3⑧ 削减每带固定开销（T3⑥ 的后续项）：各带合计随带数上升（2 带 19.1 → 4 带 28.6ms），
      主因是每带一套 `ClipMaskCache`（同一裁剪形状在 N 条带各建一次遮罩）与 `paint_for` 重建。
      候选：遮罩按「裁剪窗 ∩ 带行范围」预建后只读共享、渐变 LUT 提到带外共享
- [ ] T3⑦ 移动端并行 P2：先补 `present_rgba`（Android）/ `replaceRegion`（iOS）分段计时（**需真机**），
      raster 占比 ≥ 60% 才启用；Android 另需 worker 线程 `setpriority` + 线程数压到 2
- [ ] 已登记缺口（两条，均为**预先失败**、与本次改动无关）：①`huiyu-gui-render-tiny-skia` 的
      `text_style_tests::italic_request_survives_font_db_without_italic_face` 读
      `<crate>/../assets/fonts/msyh.ttc`（实际字体在 `huiyu-gui-example/assets/fonts/`）；
      ②`huiyu-gui-core` 的 `audio_host::tests::decode_oceans_aac_full_length` 读
      `oceans.mp4`（位于 `huiyu-gui-example/assets/video/`）。两者都需改成按 crate 定位资源
- [ ] 顺手修：`huiyu-gui-build/src/main.rs` 的 `if rel == "gradlew"`（`rel: &&str`）在 unix 下
      `cargo check --all-targets` 编译不过（Windows 因 `#[cfg(unix)]` 未暴露），已改 `*rel`

**验收**：N1–N4 各以「改进前后 `present cost` 实测对比 + 用户体感确认」为准；若 N1 判定 wgpu 达标，
N2/N3 降级为登记不做。

**平台策略拍板（2026-10-28，用户决策「默认使用 tiny-skia」）**：桌面默认**恒 tiny-skia 软路径**
——现状即如此（门面 `windows/linux/mac` 三 feature 均含 tiny-skia，example/designer 默认构建均软路径），
**零代码改动**；`wgpu` 保持显式 opt-in，mac 高分屏卡顿场景自行 `--features wgpu`（实测 12~63× 收益）。
**否决**「把桌面默认切 wgpu」：Cargo feature 无法只切 mac，会连带 Windows/Linux 默认变更——
两端现网「不卡」且 2D GPU 直出无同等级实测背书，不为 mac 单项收益扰动两端默认。
由此 **N4 `render_scale` 从「兜底项」升为 mac 默认配置体验优化的主线路径**。

> 源码锚点：`present cost` 计时、呈现表面选择（`create_window_parts`/`SoftbufferSurface`）与 `render_scale`
> 封顶见 `huiyu-gui-core/src/window/window.rs`；软渲光栅 + 脏区拷贝见
> `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`（`render_to_buffer`）；softbuffer 后端差异见
> `~/.cargo/.../softbuffer-0.4.8/src/backends/{cg.rs, win32.rs}`；桌面建窗装配见
> `huiyu-gui-platform-desktop/src/handler.rs`（`render_scale: 1.0` 两处硬编码）。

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
