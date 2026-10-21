# Huiyu GUI Roadmap

> 本文件是**进行中**路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 已完成基线与已关闭里程碑全部归档于 **[RoadmapFinished.md](RoadmapFinished.md)**（本文件对应位置只留指针）。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

---

## M11 · Tab 组件增强（P1，最急切）

> 触发来源：用户诉求（2026-10）。当前 `tab.rs` 标签栏恒置于内容区**上方**、样式仅
> `tab-style: Card | Line` 两种内置固定态（选中/未选中配色写死走主题），既无法自定义外观，
> 也不能改变标签栏摆放方位；且动态 `+` 追加的页 `append_page` 只建空 `TabPage`（无 `content_template`）、
> 工厂仅构建期调 `add_page_with_template`，运行时无从给动态页配内容。本里程碑各项均为可验收项
> （T1–T4 行为增强 + T5 已知缺陷修复），**优先级最高，排在其余里程碑之前**。

- [ ] T1 标签栏自定义模板（嵌入一段 DSL）：支持在 `Tab` 内**嵌入一段自定义 DSL 作为标签项模板**
      （复用框架既有模板机制：`TabPage.content_template` / `List` 的 `ListItemLayout` 单元格模板范式），
      每个标签按该模板子树渲染其外观——可自由组合图标、文字、角标、任意子组件，并以当前选中态驱动样式，
      **取代逐属性配色配置**（不再走"背景色/文字色/圆角…"枚举属性路线）。
      验收 = `assets/ac/tab.ui` 新增示例页以嵌入 DSL 模板渲染标签栏（含选中/未选中两态）；
      `create_widget` 的 Tab 分支采集模板子树、标签测量/命中/横滚几何按模板实际尺寸折算
- [ ] T2 `tab-position` 属性（`top | bottom`）：新增 DSL 属性 `tab-position`，标签栏可置于内容区上方
      （默认，等价现状）或下方；内容区与标签条的上下划分随之外置，选中/悬停命中坐标同步折算。
      验收 = 示例页展示 `bottom` 布局、点击/溢出横滚命中无偏移
- [ ] T3 `tab-position` 属性（`left | right`）：标签栏置于内容区左侧或右侧，标签卡片**竖向堆叠**、
      内容区按左右划分（较 `top/bottom` 需新增竖向排布与尺寸计算分支）；溢出时改为竖向滚动。
      验收 = 示例页展示 `left`/`right` 竖排布局 + 溢出滚动可用
- [ ] T4 内容模板池 + `type` 键 + 数据驱动动态页：解决"每页内容格式不同、且标签可运行时增删"——
      内容**不由 label 文本决定**（label 只作显示），而由稳定 `type` 键解析一棵预声明的命名模板。
      ① DSL 新增 `TabTemplate { name: "x" …内容子树… }` 命名模板池（工厂采集进 Tab 的 `name→Component` 表，
      与 `TabPage.content_template` 懒构建同族）；② `TabPage { title type }` 按 `type` 引用模板（静态页由内联
      子节点改为可引用命名模板）；③ 动态页三档落点：`add-template: "x"`（`+` 克隆默认模板，零回调）、
      `@add` 携 `(idx,title)` 交 View 调运行时 API `add_page_typed(title,type)`/`set_page_content(idx,type)`
      （复用「组件动态编辑 API」三段式：组件层可变方法 + registry `with_tab_by_id` + Factory 分发）、
      `data: {{tabs}}`（item=`{label,type}`，Tab 按数据建页、按 type 解析内容，push 一条即动态加页，静态/动态统一）；
      ④ 顺带修 `create_widget` Tab 分支只取 `TabPage.children.first()` 的限制——多子节点包进隐式 `VLayout`
      （仿 ScrollView L10616）。
      验收 = 示例页展示"多页不同格式 + 点 `+` 按 `add-template` 追加带内容页 + `data` 驱动增删"；
      内容选择走 `type` 而非 label；动态加页后切页/滚动/命中正常
- [ ] T5 关闭按钮 `×` 不好使（已知缺陷修复，触发来源：用户实机反馈 2026-10）：`closable: true`
      的标签点 `×` 删除**不稳定**——疑点集中在两处，需先定位再修：① **命中区与绘制位不同源**：
      × 的点击判定（`handle_mouse_pressed` / `update_strip_hover`）与渲染落点（Card / Line 两风格各自
      计算 × 坐标）分属多处，任一处几何口径不一致即导致点击落空或误触相邻标签；竖向（left/right）
      × 已改挂交叉轴，横向（top/bottom）仍需核对；② **片段内派发不稳**：`update_region` 注入宿主
      ScrollView 的 Tab，其 `@close` 经条带命中→`TabStripAction::Closed`→回调派发链路，删除后
      `selected_index` 回退、内容缓存失效重建是否即时反映到视图待核。
      验收 = 四方位（top/bottom/left/right）× 均能删除对应页并派发 `@close`（携 `idx,title`），
      删后选中索引正确回退、内容区即时重建无残留、相邻标签不误触；命中/绘制几何收敛为单一来源；
      三配置 check 全绿 + 交用户实机确认手感

**建议交付序**：T1 → T2 → T3；T4 独立于 T1–T3（内容侧，可并行），建议排在 T1 之后、按需插队（动态加页诉求强烈时优先）。
T2/T3 共享 `tab-position` 枚举与布局重构，先做水平向 T2 再做竖向 T3。
T5 为独立缺陷修复，不依赖 T1–T4，可插队优先处理（用户实机手感受阻项）。

**验收总则**：沿用项目惯例——行为可见 + 三配置 check 全绿；观感/手感项交用户实机确认；新增 DSL 属性
须在 `create_widget` 的 Tab 分支显式读取（勿假设通用兜底路径），并同步 `documents/tab.md` 与 `assets/ac` 示例页。

---

## M5 · 生态（P3）——已关闭

→ 归档记录见 [RoadmapFinished · M5](RoadmapFinished.md#m5--生态p3已关闭)
（设计器升格为下方 M9 大项；图表扩充转常设入口）。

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
      待办 = aarch64-linux-android 编译验证 + 桌面回归 + 真机安装验收（同窗导航与事件回投）

---

## M7 · Html/WebView 组件完善（P2）——已关闭

→ 归档记录见 [RoadmapFinished · M7](RoadmapFinished.md#m7--htmlwebview-组件完善p2已关闭)
（仅 #13 Android 真嵌项留在上方 M6）。

---

## M8 · Scene3D 3D 渲染能力完善（P2，进行中）

> 触发来源：用户诉求（2026-10）。第一/二档交付与实机补修记录已归档 →
> [RoadmapFinished · M8 已交付部分](RoadmapFinished.md#m8--scene3d-已交付部分第一二档--实机补修里程碑仍在进行)。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

**未完成**

- [ ] G2 可选 MSAA（`msaa: 1|4`；基础设施已在 OffscreenTargets，GL 后端 resolve 兼容性需真机矩阵）
- [ ] G4 分数缩放实机回归验收（scale 折算链路已随池化 key 保留）
- [ ] E3 glTF 骨架动画——**明确不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

**建议交付序**：~~C4~~（已交付 → RoadmapFinished M8 第三档）→ ~~C3~~（已交付 → RoadmapFinished M8 第四档）→ ~~D3~~（已交付 → RoadmapFinished M8 第五档）→ ~~B3~~（已交付 → RoadmapFinished M8 第六档）→ ~~F4~~（已交付 → RoadmapFinished M8 第七档）→ ~~E1~~（已交付 → RoadmapFinished M8 第八档）→ ~~F2~~（已交付 → RoadmapFinished M8 第九档）→ ~~F5~~（已交付 → RoadmapFinished M8 第十档）→ 其余按需。

**验收**：各子项以行为可见 + 单测/headless 回读 + 三配置 check 全绿为准；全部完成或明确不做后关闭里程碑
（关闭时本章整节移入 RoadmapFinished，此处留指针）。

---

## M9 · DSL 可视化设计器（WYSIWYG .ui 编辑器）（P2）

> 触发来源：用户诉求（2026-10），由原 M5「`.ui` 可视化设计器」单项升格为大项。
> 目标：桌面设计器应用，对 `.ui` 文件**开得了、看得见、改得动、存得回**——所见即所得生成/维护
> QML 风格 DSL，产物保持人写风格、可直接进工程编译。两条核心约束贯穿全部子项：
> ① **往返无损**：打开→保存不劣化文件（注释、属性顺序、格式风格保留），设计器不产生"机器味"文件；
> ② **元数据驱动**：工具箱与属性面板从组件体系自身派生，组件/属性/事件扩充时设计器**零手工同步**
> （一致性由测试钉住，与本项目「文档基于源码核实」同一哲学）。

**A 反解与元数据基座（一切的前提）**

- [ ] A1 `.ui` 无损 AST：现 tokenizer/parser（`huiyu-gui-ui/src/tree/`）只产出丢弃位置的求值树，
      需补**源码区间（行列）、注释附着、属性原始顺序**三类保真信息；Include 展开发生在其后
      （设计器编辑未展开原文，展开树仅用于预览）。
      验收 = `parse → serialize` 对 `assets/ac/*.ui` 全集字节级 diff-free 回归测试
- [ ] A2 组件元数据注册表（catalog）：逐 tag 登记——可构造性、可容纳子标签集、属性表
      （名称/值类型/枚举域/默认值/单位）、事件表（`@event`）、绑定约定（`{{field}}`/`$field`）。
      权威源 = `create_widget` 工厂臂 + `EventType::from_str`；登记方式=Rust 侧声明宏集中声明 +
      **一致性单测**（catalog 属性与工厂臂 attr_keys 逐项比对，防漂移）。
      验收 = 50+ DSL 组件全量登记、一致性测试进常驻门禁
- [ ] A3 示例模板索引：`assets/ac/*.ui` 整理为可按组件/场景检索的片段库（页内节级切分 + 标签登记），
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

**建议交付序**：A1 → A2 → B1 → B3 → C1 → B2 → B4 → B5 → C2 → C3 → D1–D3（A1/A2 是一切的地基；
B1 提前到 C1 之前是为了用「预览正确性」反向校验 A 组）。

**验收**：A 组以 diff-free 往返与一致性单测为准（无头可验）；B/C 组以设计器实机操作可用性为准
（交用户确认）；D3 全流程通过即里程碑最低验收线。E 组不计入本期验收。

---

## M10 · 路径与滑动交互组件（P2）

> 触发来源：用户诉求（2026-10）。四个全新 DSL 组件，现有代码零对应（已全库 grep 核实无
> `PathAnimation`/`PathLayout`/`BehaviorAnimation`/`SwipeLayout` 及同义实现）；
> 命名即 DSL tag。通用基础设施依赖：曲线采样/弧长参数化（路径两项共用）、
> PropertyAnimation tick 驱动链、既有手势路由（抽屉/ScrollView 已验证的内容空间坐标惯例）。

- [ ] PathAnimation 路径动画：组件沿声明式路径（SVG 风格 `"M... L... C... Q... A..."`）运动，
      位置按弧长均速/缓动推进、可选朝向沿切线；属性 `path`/`duration`/`curve`/`rotate-along`/`repeat`，
      进度由 tick 驱动（接入 PropertyAnimation 同族机制）。
      验收 = 贝塞尔/圆弧采样与弧长参数化纯函数单测 + 示例页（小球沿 S 形/圆环轨迹运动）
- [ ] PathLayout 路径布局：容器把子件按弧长沿路径**均匀分布**，位相可偏置、可选朝向跟随切线
      （弧形菜单/环形排布场景）；布局为纯函数（路径+子件数→坐标/角度），重排仅写 position。
      验收 = 分布计算单测（含封闭路径首尾不重叠）+ 示例页（半圆弧形图标菜单）
- [ ] SwipeLayout 滑动操作容器：列表项级水平滑出动作面板（前/后缘各可挂一组按钮），
      拖拽跟手、松手回弹/吸附展开、同时只允许一项处于展开态、点击动作项触发回调后自动收起；
      与既有侧滑抽屉区别：条目内嵌而非窗口级。垂直滚动嵌套时水平手势判定走 slop 阈值。
      验收 = 手势状态机单测（方向锁定/回弹判定）+ 示例页（待办列表左滑删除）
- [ ] BehaviorAnimation 行为联动动画：**手势/滚动驱动的声明式属性联动**——一个组件的交互量
      （拖拽距离/滚动偏移）映射到另一组件的属性（位移/高度/透明度），典型场景：顶栏折叠、
      下拉刷新头缩放、视差。概念最抽象，首项先落方案设计（DSL 声明形式、驱动源采集点、
      与 ScrollView 增量重绘链的接线），评审后实现。
      验收 = 方案记录进本文件 + 顶栏折叠实例可实机演示

**建议交付序**：PathAnimation → PathLayout（同基座，弧长库复用）→ SwipeLayout（独立手势栈，
风险隔离）→ BehaviorAnimation（依赖面最广，最后做）。

**验收总则**：沿用项目惯例——行为可见 + 纯函数/状态机单测 + 三配置 check 全绿；观感/手感项
（动画平滑、滑动手势跟手度）单独交用户实机确认；各组件交付时同步 `documents/*.md` 与
`assets/ac` 示例页（含 launcher 入口卡片）。

---

## M12 · Web 字体外置与呈现层的遗留成本（P2）

> 触发来源：Web 性能优化交付后的遗留清单（用户要求登记，2026-10）。该轮已落三项优化
> （`Render::present_rgba` 零拷贝取帧、`ClipMaskCache.filled` 区域清理、字体外置使 wasm
> 27,353.6KB → 8,310,025B），但方案本身带出三项新增代价（W1–W3），另有两处受库/API 约束、
> 本轮无法就地解决的残留开销（W4–W5）。均为**非阻塞**项：现有产物功能正确、只是内存与首屏传输吃亏。
>
> **排期前置**：W1/W2/W5 的收益与优先级须以浏览器 DevTools Performance + Memory 基线为准
> （该轮只做到四目标 check 全绿与产物核对，无任何运行时数据）。
>
> **基线现状（2026-10-21 探针取证）**：探针已入库 = `scripts/web-probe/serve.js` + `probe.html`
> （COOP/COEP 开 `measureUserAgentSpecificMemory`、`--compress` 切 brotli 对照；结果走
> `console` 的 `PROBE|` 行与标签页标题）。跑法见 ReadMe §10.2。**已实测成立**：① 画布
> `3072x1666 @dpr2` = 5.1Mpx → 整幅 RGBA 一份 **20.5MB**（present 与 ImageData 的成本基准面）；
> ② 内存驻留：预取后 JS 堆 `19.8MB`（就是那份字体 `Uint8Array`），首帧后 `wasm 线性内存 4.3 → 59.3MB`、
> JS 堆 78–130MB（W1 量级成立）；③ 传输：`msyh.ttc` brotli q5 = **57.5%**、q9 = **53.3%**、
> gzip9 = 63.2%；wasm 7.93MB → br q5 **41.5%** → 首屏总传输 26.7MB → **14.1MB**（W2 收益下限已坐实）；
> ④ 本地回环冷启动：字体 fetch 19.7MB/274ms、与 wasm 8.31MB 下载并行，`init()` 152ms。
> **尚缺**：逐帧节奏与长任务分布——本机自动化浏览器页面始终 `visibilityState=hidden`（rAF 实质冻结，
> 8s 仅 2 帧，只有截图能顶出帧），帧类数据不可信。现有少量真实帧样本（同尺寸下帧内主线程耗时
> `p50 4.7–10.1ms / p95 14.6–19.3ms`）提示**单帧已超 60fps 预算**，但该数字含事件+渲染+present，
> 且无法区分空闲帧——故 W1/W5 排序仍需一次**可见前台浏览器**跑（用户侧执行探针页即可）。

- [ ] W1 字体字节多份驻留（外置方案的净增内存代价）：**根因** = `platform-web/src/web_asset.rs`
      的 `PrefetchAssetProvider::load` 每次命中预取表都 `Uint8Array::to_vec()`（拷 18.8MB），而宿主侧
      `window.__hyguiAssets` 那份**无释放通道、永久驻留**；fontdb 经 `load_font_data(Vec<u8>)` 又自持一份，
      且每新建一个窗口就多一个 `TinySkiaRender::new()` → 多一套 `FontSystem` + 多一次读取。
      稳态 = JS 1 份 + fontdb N 份（N=窗口数）；JS 那份可消，fontdb 那份因其 API 要求 owned 字节而难以归零。
      **已实测**：预取完成后 JS 堆 +19.8MB（即字体本体），wasm 线性内存从 init 后的 4.3MB 涨到
      59.3MB（含 5.1Mpx 的 20.5MB pixmap + 字体拷入份），两者相加就是单窗口稳态开销。
      **方案** = ① 取完即释放：宿主补 `window.hyguiReleaseAsset(path)`（`delete` 掉表项），Rust 侧加一次性
      memo（`OnceLock<Vec<u8>>`）供后续渲染器共享，避免二次取数落空；② 更省则 `hyguiGetAsset` 返回后
      由 Rust 立即通知释放（与 ① 同构，只是时机不同）；③ 多窗口共享同一 `FontSystem`（改渲染层构造，
      风险面大，先不纳入）。
      验收 = 浏览器 Memory 面板可见字体 ArrayBuffer 在 init 后被回收；双窗口场景 Rust 侧字体拷贝次数=1
      （临时计数日志或单测断言）；三配置 check 全绿
- [ ] W2 字体明文分发且阻塞 `init()`：**根因** = `stage_web_fonts` 原样 `fs::copy`（`assets/fonts/msyh.ttc`
      19,704,352B 未压缩），宿主页虽与 wasm 下载**并行**发起 fetch，但必须 `await` 完才 `init()`，
      首屏时间取决于「最慢那份」。**实测压缩收益**（本机 brotli/gzip 直接压产物）：
      `msyh.ttc` 18.79MB → br q5 10.81MB（57.5%）/ br q9 10.02MB（53.3%）/ gzip9 11.87MB（63.2%）；
      `wasm` 7.93MB → br q5 3.29MB（41.5%）——即仅开服务器压缩，首屏传输 26.7MB → 14.1MB。
      **方案** = ① 文档化传输层压缩：服务器开 gzip/brotli 即可（上面的实测就是依据），浏览器透明解压、
      `index.html` 与 Rust 侧**均无需改动**，补进 ReadMe §10.2；
      ② 可选离线子集化，但**格式受限**：fontdb/ttf-parser 不认 woff2，外置只能是 `.ttf/.otf/.ttc`，
      且子集须覆盖中文 + Emoji/拉丁回退所需字形，缺字风险由示例页全量目视把关；③ 「字体未就绪先用
      后备」需把 shaping 改异步或留兜底，改动面过大，**明确本期不做**、只登记。
      验收 = `curl -H 'Accept-Encoding: br'` 对比传输体积；ReadMe §10.2 有压缩与格式约束一节；
      若做子集，示例页中文/Emoji/箭头不缺字
- [ ] W3 空清单缺字体的报错点离根因太远：**根因** = `assets/` 无字体时 `stage_web_fonts` 写 `[]`，
      宿主页「预取 0 项」照常 `init()` → `load_msyh_font` 全部候选 miss → 空 fontdb → 文本 shaping 处
      `expect("no default font found")` panic（与 cosmic-text 按 `Style` 硬过滤字面同一族坑），
      报错落在渲染层、排查者看不到「清单里没字体」这一真实原因。桌面/Android 不受影响。
      **方案** = wasm 入口做一次显式预检：取不到字体即在 `console::error` 打印**含清单内容与候选路径**
      的诊断（先于 panic），宿主页 `list.length === 0` 时给可见告警；不改「字体缺失必须失败」这一语义
      （空 fontdb 下任何文字都画不出，静默降级只会更糟）。
      验收 = 删掉 `assets/fonts/` 后起页面，**首条** DOM 报错即指出字体资源缺失及缺失路径，而非 cosmic-text panic 栈
- [ ] W4 `Render::present_rgba` 默认实现的全幅分配：**根因** = 目前仅 tiny-skia 覆写了该方法；trait 默认实现
      每次调用 `vec![0u8; w*h*4]`（1080p 约 8MB）再走 `render_to_buffer_rgba` 整幅拷贝。桌面 GPU 走
      `render_to_rgba` 不受影响，但**任何新增 `Render` 实现都会静默吃到这笔开销**（无提示、无断言）。
      **方案** = 采最小侵入：保留默认实现（兼容第三方渲染器），加一次性 `tracing::warn!`
      「未覆写 present_rgba：Web 呈现路径存在一次全幅分配+拷贝」；不在 trait 里挂内部状态（会破对象安全）。
      验收 = 三配置 check 全绿 + 桌面软渲/GPU 两条路径回归无变化；告警只在未覆写的实现上出现一次
- [ ] W5 clip 遮罩的剩余成本：**根因** = 本轮只消掉「切换 clip 时全屏 memset」（`Mask` 只有 `clear()`、
      无 `clear_rect`，故改按 `ClipMaskCache.filled` 逐行 `fill(0)`）；但 `fill_path` 的**整幅遮罩重新光栅化**
      成本仍在，且遮罩必须与 pixmap 同尺寸（tiny-skia 硬约束，做不了局部小遮罩）、缓存**只有单槽**——
      页内 ScrollView / Table / Tab 多个不同视口交替裁剪时仍被打穿，每次打穿付一次全屏 fill。
      **方案** = ① 按 clip rect 做 2–3 槽 LRU 替掉单槽（多视口交替即命中）；② 先插桩确认命中率再决定槽数；
      ③ 无裁剪窗口的常见情形走免遮罩直绘分支。
      验收 = 多视口示例页（表格 + 滚动列表 + 标签页）的 Performance profile 中遮罩相关耗时可量化下降；
      补纯函数级单测钉住「区域清理不残留旧遮罩」（防增量残影回归）

**建议交付序**：先拿浏览器 Performance + Memory 基线（无数据则 W1/W2/W5 无法排序）→
W3（纯诊断、成本最低且直击部署踩坑）→ W1（内存）→ W5（耗时，依赖插桩）→ W2（压缩为主、改动近零）→
W4（防御性告警，顺手）。

**验收总则**：沿用项目惯例——三配置 check 全绿 + 单测/headless 可验项走单测；
耗时与内存类收益须给出前后 DevTools 数据对比（不得只以「代码上应该更快」结案）；
涉及产物布局/宿主页契约的改动同步 ReadMe §10.2 与 `huiyu-gui-build/assets/web-template/index.html`。

---

## 维护规则

1. **完成项/已关闭里程碑移入 [RoadmapFinished.md](RoadmapFinished.md)** 并附一行依据，本文件对应位置
   只留指针；实现细节回写各组件文档（`huiyu-gui/documents/`）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因；
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7），便于溯源不断链；
   进行中里程碑的已完成部分同样归档（如 M8 已交付档），本文件只留未完成项。
