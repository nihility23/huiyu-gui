# Huiyu GUI Roadmap

> 本文件为路线图**总索引 + 当前进行中登记**：已关闭里程碑一律整章移入 [RoadmapFinished.md](RoadmapFinished.md)，
> 正文区只保留各章未完成项（真机待验项一律留本文件，依维护规则第 4 条），文末另立
> [「已关闭里程碑（指针）」](#已关闭里程碑指针)清单登记一行链接。**M29 · 布局能力补齐** 已于 2026-11-20 十档全清
> 整章关闭（明细见 [RoadmapFinished · M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)）；
> **M26 / M39 真机腿** 已于 2026-11-21 清理批次全部 `[x]` 销项并整章移出（章身见
> [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次) ⑤ / ⑥ 组）。
> **2026-11-26 现状**：① **主题补全** —— 五套主题（light / gray / dark_gray / rose / ocean）已按 Element Plus 令牌补全色值，
> 运行时切换 + 换色应用经 `huiyu-gui-example` 单测验证通过（122 passed；属调色板日常维护、非编号里程碑，不单列章）；
> ② **M90 跨端与硬件腿 6 条 `[~]`** 已按用户授权（仅 Windows 桌面为准、其余按完成关闭）整批 `[x]` 外移至
> [RoadmapFinished · M90 跨端与硬件腿关闭（2026-11-26 用户授权批次）](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)（非真机取证），
> 但桌面腿 9 条 `[~]` + 取证工具链缺口 1 条 `[ ]` 仍在册 ⇒ [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项) **整章不关闭**。
> **此刻仍在册的里程碑**：除下面已点名交付、正文仍留本文件的六章（M33 / M35 / M36 / M41 / M42 / M43）外，另有
> M27（余判据 4 真机）· M31（进行中）· M32 / M34（待开工）· M40（待拍板）· M70（余观感与触屏）· M84 `[~]` /
> M86（P3 待复测）· advice 批次 M87–M97（均已交付，正文移入归档、本文件仅存指针）· M99（2026-11-24 已交付，余真机腿）：
> **M33 · 键盘导航、声明式动作与无障碍最小集**（P1，**2026-11-14** 交付 K1-K4 + 五处同步并归档，
> 判据 5 的执行手段 M37·W4 `test_driver` 已于 **2026-11-20 明确不做** ⇒ 判据 5 结清为「登记不做」，
> 见下文 [M33](#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-登记不做)）、
> **M35 · 文本能力补齐**（P2，**2026-11-13** 交付 P1/P2/P4 并归档，P3 RTL 阻塞拆期，
> 见下文 [M35](#m35--文本能力补齐p2进行中p1p2p4-已交付p3-rtl-拆期)）、
> **M36 · 应用级能力补齐**（P3，**2026-11-13** 交付 N1/N2/N4 并归档，N3 阻塞拆期，
> 见下文 [M36](#m36--应用级能力补齐p3进行中n1n2n4-已交付n3-阻塞待排期)）、
> **M41 · 运行期态自述钩子（整树重建不丢态）**（P1，**2026-11-15** 交付 R1（三钩子 + 一条通用递归 + 七件六容器）
> 并归档，余 R2/R3 待迁评估，见下文 [M41](#m41--运行期态自述钩子整树重建不丢态p1已完成r1-已交付-2026-11-15余-r2r3-待迁评估)）、
> **M42 · 集合回灌节流改惰性 opt-in**（P1，**2026-11-15** 交付 T1–T4 并归档，余实机走查，
> 见下文 [M42](#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)）、
> **M43 · Dropdown 下拉菜单**（P2，**2026-11-16** 交付 D1-D7 一期并归档主体，D4 两处半成品与 7 条偏差
> 留在本文件，见下文 [M43](#m43--dropdown-下拉菜单p2进行中)）。
> **M71 / M72 · 回调停摆与回调阻塞**（P1，**2026-11-18** 全平台复测全过后**已关闭并整章归档**：
> 自检与在途兜底见 [M71 归档](RoadmapFinished.md#m71--回调停摆自检与在途兜底p1已关闭2026-11-18-全平台复测全过)，
> 根治层见 [M72 归档](RoadmapFinished.md#m72--回调阻塞根治p1已关闭2026-11-18-三端复测全过)）。
> **M79 / M80 · 在途取消与重建回注兜底**（P1，**2026-11-18** 立项并**同日交付**，闭环 advice §37 建议 3 与 §38 第 4 项）：
> M79 把看门狗的「只报警」补成「判死即打断在途 await」（可唤醒取消令牌 + 每轮 `select!`）；
> M80 把「整树重建时视图锁在途 ⇒ 回注被静默跳过」补成「登记延后 + 下一轮补做」。
> 两章已于 **2026-11-20 归档巡检查关并整章归档**（维护规则第 4 条，正文移入 [RoadmapFinished.md](RoadmapFinished.md)），
> 正文区不留指针段，一行链接见文末[「已关闭里程碑（指针）」](#已关闭里程碑指针)。
> **M87 / M88 / M89 · rail 运行期显隐 + 集合自动标脏 + rail-visible 绑定**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §43 / §44）：
> 三批框架侧均已结清（M89 真机手感已于同日走查通过）⇒ 依维护规则第 4 条于 **2026-11-26 整理**时整段移入归档，
> 交付明细 / 门禁 / 落点见 **[RoadmapFinished · advice 驱动批次 M87–M89](RoadmapFinished.md#advice-驱动批次-m87m89p22026-11-20-同日交付已交付部分header-外移归档2026-11-26)**，本文件不再重复正文。
> **M91 · advice §45 / §47 / §50（H46–H50 · 布局语义分叉 + Image 缺省铺底 + 导航静默）**（P2，**2026-11-20** 同日交付）：
> 交付明细 / 门禁 / 真机腿读数见归档章 **[RoadmapFinished · advice 驱动批次 M91](RoadmapFinished.md#advice-驱动批次-m912026-11-20-交付已交付部分)**。
> **M92 · advice §46 / §48 / §49（H51–H53 · padding 单一出口 + Tree 行模板 Image + Table 当前行）**（P2，**2026-11-21** 同日交付）：
> 交付明细 / 门禁 / 边界与不做 / 真机腿归集见归档章 **[RoadmapFinished · advice 驱动批次 M92](RoadmapFinished.md#advice-驱动批次-m922026-11-21-交付已交付部分)**。
> **M93 · 性能对照夹具页与 M92·H51 现场（H54–H55 · M31 判据 1 同页对照腿，非 advice 批次）**（P1，**2026-11-21** 同日交付）：
> 交付明细 / 判据表 / 读数表见归档章 **[RoadmapFinished · M93](RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)**，桌面腿第八批读数见 **[RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)**。
> **M94 · advice §51 / §52（H56–H60 · Dialog 内置按钮观感与可配面 + 跨视图刷新通路）**（P2，**2026-11-21** 同日交付）：
> 交付明细 / 17 颗新增判据点名 / 建议 5 定案理由 / 本批未开工见归档章 **[RoadmapFinished · M94](RoadmapFinished.md#m94--dialog-内置按钮观感与跨视图刷新通路advice-驱动批次2026-11-21-交付已交付部分)**。
> **M95 · advice §50 / §54 / §55 / §56（H61–H64 · 浮层继承底色 + 建窗居中校正 + TextArea 滚动 + view 登记前移）**（P2，**2026-11-23** 起分档交付）：
> 交付明细 / 门禁 / 边界与不动宏定案见归档章 **[RoadmapFinished · advice 驱动批次 M95 / M96 / M97](RoadmapFinished.md#advice-驱动批次-m95--m96--m97p22026-11-21-至-2026-11-24-交付已交付部分header-外移归档2026-11-26)**。
> **M96 · advice §44 / §45 / §47 / §48（H65–H68 · Tree 行事件冒泡 + 内容基线 getter + 搜索面/默认重放 + wrap_content 绑定文本真测）**（P2，**2026-11-24** 同日交付）：
> 交付明细 / 门禁 / 风险登记 / advice 迁移见归档章 **[RoadmapFinished · advice 驱动批次 M95 / M96 / M97](RoadmapFinished.md#advice-驱动批次-m95--m96--m97p22026-11-21-至-2026-11-24-交付已交付部分header-外移归档2026-11-26)**。
> **M97 · advice §57（H69 · 浮层里 List / GridView 抬起提交与复位）**（P2，**2026-11-23** 同日交付，桌面腿已销项）：
> 交付明细 / 四条门禁 / advice 迁移 / 业务回退腿见归档章 **[RoadmapFinished · advice 驱动批次 M95 / M96 / M97](RoadmapFinished.md#advice-驱动批次-m95--m96--m97p22026-11-21-至-2026-11-24-交付已交付部分header-外移归档2026-11-26)**。
> **M27 · Loader 动态装载与按需实例化**（P0，**2026-11-20** 点名「实现 loader」并**同日交付** L1-L5 +
> 五处同步 ①②③④⑤）：新增非可视化中转件 `Loader`（`huiyu-gui-core/src/component/widget/loader.rs`），
> 运行期按 `active`（字面或 `{{}}`）装载/卸载一段 `.ui` 片段 —— 装载走 `parse_layout_cached` +
> `build_widgets_recursive`（**复用唯一正道**，绑定登记点与 themes / 自定义组件展开同源），
> 卸载反向销毁并 `layout_bindings.retain` 剪枝；`source` 亦可绑定 ⇒ 同一块位置换挂另一份片段（换源只派
> `on-loaded`，不虚构卸载边沿）；读片段走 `run_blocking` 两段式并回投 `UiMessage::LoaderLoaded`，
> **挂载一律主线程**，Web / core 无头档同步回落；未装载按声明尺寸占位（不进 `is_floating_component`、
> 不走 `hidden`）；坏源去重告警一次 + 占位保留 + 不 panic + 同源不再读盘、换源才重试；
> `MAX_LOADER_DEPTH = 8` 与祖先装载链自引用拒挂护栏。门禁：`cargo test -p huiyu-gui-core --lib loader`
> ⇒ **15 passed / 0 failed**（判据 1/2/3/5 + L5 边沿 + 自引用）；`cargo test -p huiyu-gui-example --lib`
> ⇒ **101 passed / 0 failed**（演示页六档覆盖面）。文档 `documents/zh/loader.md`、演示
> `assets/ui/ac/loader.ui` + `src/view/loader.rs`（片段经 `include_str!` + `register_dynamic_asset` 内联，
> 四端同源）。交付明细见归档章
> **[RoadmapFinished · M27 Loader 已交付](RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已交付2026-11-20)**，
> 本文件 M27 章只留判据 4 的真机帧时读数（已归集 M90 桌面腿）与「边界与不做」。
> **回调可中断性批次（M81–M86）**（P1–P3，**2026-11-18** 按用户「ABCD 都加入 roadmap 并开始」立项并当日起工 M81）：
> M71/M72/M79 解决的是「停摆能不能被看见 / 能不能被打断」，本批次补的是**打断之后业务侧的协作面**：
> A3 取消令牌对外 + A6/A7 停摆与 abort 钩子 + B1/B2 定点取消与丢弃回执 + B3–B5 主线程归因与阈值分级 +
> A2 可取消后台任务 + A1/A4/C2/D1/D2 边界与复测。详见下文「回调可中断性批次（M81–M86）」。
> **2026-11-18 收盘**：M81–M85 代码全部交付（`cargo test -p huiyu-gui-core --lib` ⇒ 971 passed / 0 failed / 4 ignored，
> `cargo check --workspace --all-targets` 零 error 零 warning），M86 的 P1/P2 文档已登记进 ReadMe §6.12.11 与
> `background_task.md`；唯 P3 三端复测**环境阻塞**，以 `[~]` 留在 M86 章。
> **同日 M81 余项收尾（照登上面那句的不准确处）**：该「M81–M85 代码全部交付」当时对 M81 只覆盖到 **G1–G3**
> （G4 超时预算 / G5 现场回传 / G6 文档与演示当时仍是 `[ ]`）。现已补齐，M81 章标题改为「G1–G6 已交付」，
> 读数更新为 `cargo test -p huiyu-gui-core --lib -- --test-threads=1` ⇒ **994 passed / 0 failed / 4 ignored**
> （默认并行档另有 1 条**与 M81 无关**的环境敏感红，已按三条证据登记在 M81 章）。
> **2026-11-18 晚间复测**：桌面腿跑出两处结论——⑯ M85 真机**全套转正**（`cancel → true` / `TaskCancelled`
> 回投 / `thread_leaked=1` / done 段拿到 `Cancelled` 全命中）；⑮ M84·L5 发现**结构缺口**（钩子登记成功但
> 永不消费：Windows 正常渲染走泵线程 `RenderDirtyRequest` 路径未打标，消费判据结构性不成立，L5 降 `[~]`）。
> Web 腿跑通但 ⑭⑮⑯ 三颗按钮在 Web 端不渲染（无入口可点，登记观察项）。读数回写 ReadMe §6.12.11⑥ 与
> M84/M85/M86 三章。
> **依维护规则第 4 条：已完成正文一律移入归档、`[~]` 真机待验项一律留在本文件** ⇒ 上述各条均已把
> 「交付明细 / 判据实测 / 偏差登记」搬入 [RoadmapFinished.md](RoadmapFinished.md)，本文件各章只留
> 触发来源、未完成 `[ ]` 项、`[~]` 实机项与「边界与不做」，并在章内「交付记录归档」指针处给出对应归档章。
> **2026-11-20 归档巡检（第二轮）**：M43 的 X6 / X11 两条、advice 批次第二批小结与 §31 衍生的 M68 / M69 两条、
> M70 的交付正文与两条已销项、M84 的 L1–L4 与当前落点表、M86 的 P1 / P2 与当前落点表、批内 A1–D2 现状核实表
> 已全部移出 ⇒ **本文件此刻不含任何 `[x]` 条目**，只剩 `[ ]` 待办、`[~]` 真机待验项与「边界与不做」。
> ⚠ **2026-11-21 注（不改写上面原文，该断言此后已失真）**：「本文件此刻不含任何 `[x]`」只对 **2026-11-20 那次
> 归档巡检**成立。此后 **M90 的销项条目按该章既有体例就地留 `[x]` + 读数 + 归档指针**（桌面腿第一至第八批
> 如此，共 3 条；缺口 A–F 小节 6 条），且 **M31 的「性能对照演示页」与「依赖未开工」的万行对照项**
> 本轮也已就地 `[x]` ⇒ 本文件此刻 `[x]` 共 **11** 条，「不含任何 `[x]`」不再成立。
> 即本文件的 `[x]` 已不等价于「正文未归档」；维护规则第 4 条对本章的适用口径是「**交付正文已移入
> 归档、本处只留带读数的销项记录与指针**」，逐章 `[x]` 的整批外移仍属未做的收尾（同 M90 缺口 A–F 小节那句
> 「重整动作仍待做」）。
> **2026-11-21 清理批次已兑现上面那笔收尾（不改写原文）**：那 **11** 条 `[x]` 的正文（M90 桌面腿 3 条 +
> 缺口 A–F 6 条 +「依赖未开工」1 条 + M31 对照页 1 条）已整批逐字外移 ⇒ 本文件此刻 `[x]` = **0**，
> 「本文件此刻不含任何 `[x]` 条目」自 2026-11-20 归档巡检以来首次重新成立；每处只留一条带结论与
> **现行判据边界**的指针回指 →
> [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)。
> **2026-11-20 真机测评归集（M90 立项）**：M26–M86 共 18 章里的 21 条 `[~]` 真机待验项已整批移入 → [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)（桌面腿 11 / 跨端与硬件腿 7→6〔2026-11-20 M37 明确不做后，WS 长连那条取证对象永不实现〕/ 依赖未开工 2→1〔2026-11-20 M30 明确不做后〕/ 首轮销项 1），各章只留出处指针；桌面腿首轮已跑通 M41 像素基线并归档，取证脚本标定漂移登记为该章前置缺口。
> **2026-11-21 桌面腿第八批（M93）后的计数更新**：**依赖未开工 1 → 0**（唯一一条「万行 List / 2000 项 GridView
> 帧率与内存」已取到真机读数并销项）；桌面腿在册仍 **13**（M92 观感项只销 H51 一档、**按余面收窄不销**）、
> 累计归集仍 **23**（销项不减总数）⇒ 该章**不因某一档清空而关闭**（仍有 9 + 6 条 `[~]` 与 1 条工具链缺口）。
> **2026-11-21 随 M94 交付再 +1 条桌面腿**（本批五条无头判据的观感合记为一条，见上面 M94 段）
> ⇒ 桌面腿 **13 → 14**、累计 **23 → 24**、待验 `[~]` 9 → **10**（上面那句只到 M93 时点，按铁律原文不动、只在此追加）。
> **2026-11-20 桌面腿第二轮（M39 条件分支走查）**：①②③④ 通过并归档（四处站点缺口当场修复，见归档章）；⑤ 判据实测与 `documents/zh/conditional_branch.md` §6 旧口径相反 ⇒ **2026-11-20 拍板「改文档口径」**（以实现为准：求值失败 ⇒ 该件 `hidden` 保持原值不翻面，即 M25·C2 定案 A），文档/ReadMe/演示页四处措辞已改，M39 桌面腿**整条关闭**并归档；同轮登记 `propagate_form_attrs` 站点缺口一条（未修）。
> P0–P3 全档 + 布局能力已按用户指示整批登记为
> **[对照 QML 盘点立项批次（M26–M37）](#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工)**——
> 判据已定、**开工顺序待点名**（M29 / M33 / M39 已被点名，M27 已于 **2026-11-20** 点名并当日交付）；
> **M30（锚点布局）、M37（网络与生态）已于 2026-11-20 由用户拍板「明确不做」**，
> **M28（自定义组件对外契约）同日拍板「不做」**，三章整章作废归档（见批次开头「已结清」段）。
> **已关闭里程碑一律整章移入 [RoadmapFinished.md](RoadmapFinished.md)**（含 M25 表达式绑定与字段级最小回灌、
> M38 渲染合成收尾等），本文件不再重复正文，仅在文末[「已关闭里程碑（指针）」](#已关闭里程碑指针)留一行链接；
> 新里程碑立项时再在本文件恢复登记。
> 2026-11-09 整理：按用户指示将当时全部里程碑关闭，各里程碑余项的最终处置（已交付 / 随关闭结清 /
> 登记不做 / 转常设入口 / 维持已定案）统一归档于
> **[RoadmapFinished · 2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)**。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

---

## M102 · 提交面优化（CPU 提交链路：softbuffer/GDI + macOS IOSurface，2026-12-05 立项）

> **方案**：[M102SubmissionPlan.md](M102SubmissionPlan.md)。旧「仅 mac IOSurface」扩展为两条路线：
> T1 Windows CPU softbuffer/GDI 提交、T3 macOS IOSurface 双缓冲。
> **GPU 直出链路（WgpuRender + GpuPresent）是独立链路，不在本里程碑范围，另行立项。**
> **前置门**：T0 口径分清必须先做——真机日志证实 example 默认 `3d` 拉起 `render-wgpu`，
> 此前的真机 A/B 跑的是 GPU 直出而非 CPU softbuffer，`render.incr` 的 `present=` 是 GPU 链路读数；
> 第 0 步是把 example 默认 `3d` 移出、在 CPU softbuffer 产物上重建基线并做提交段拆相。
>
> **CPU 链路基线已出（T0.0 完成，2026-12-05）**：[CpuLinkBaselineReport.md](CpuLinkBaselineReport.md)。
> 判定门实测：主导段是 `raster_copy`（光栅+swizzle，hover 全帧 14.5ms、sweep 增量 7.5ms），
> GDI BitBlt 仅占 25~35% ⇒ **T1.2 DXGI 暂缓**；P0 = hover 补偿去重 + swizzle（BGRA 直渲/SIMD）；
> 并行光栅真机全帧净损失（raster 9.6 vs 6.9ms、总 CPU 3.6×）⇒ PAR_RASTER 建议改自适应默认档。

> **触发来源**：M101 · C6 落地后的遗留项——mac `MetalSurface` v1 仍是「常驻 `cpu_buf` + 整幅 `replaceRegion`」，submit ~25ms 地板（M19 `present.surface` 读数）只能靠它解决。C6 的 alpha 补齐已局部化（352→5.8µs，−98.3%），但那只是提交前的整幅前处理；drawable 内容未定义，**真脏矩形上传必须自建驻留缓冲**，故单独立里程碑，不混入 CPU 链路批次。

**目标**：mac 提交段 `submit` 不再随窗口面积线性增长，2160×1440 copy/submit 段 3~12.6ms / ~25ms → **<1~3ms**。

**方案要点**（承接 [CpuPerfImplementation.md](CpuPerfImplementation.md) §7）：
1. 自建持久 `MTLTexture`（`MTLStorageModeManaged/Private`，推荐 IOSurface 包装以进 CABuffer 生命周期）承载上一帧内容，双缓冲轮换；
2. Render 侧脏矩形列表 → `MTLRegion` 局部 `replaceRegion`，`nextDrawable` 后 blit 到 drawable（drawable 本身仍不做局部更新）；
3. `presentsWithTransaction=false` 下局部上传的**撕裂 / 闪烁 / vsync 对齐**是真机验收核心，本 Windows 开发机**无法取证** ⇒ 全部验收项必须真机执行；
4. alpha 补齐沿用已落地的 `force_opaque_in_damage`（只补 damage 矩形），双缓冲后「上一帧内容驻留」使局部上传语义成立。

**验收判据**：
- [ ] `perf|present.surface` 的 `submit` 不随窗口面积线性增长（2160×1440 拖拽缩放 + 常态小脏帧各留读数）；
- [ ] 真机目视：拖拽窗口 / 快速 hover / 浮层开合三场景无撕裂、无闪烁、无残影；
- [ ] 像素一致：与旧路径（`HYGUI_METAL_XACT=1` 旧同步模式）同交互序列截图对照；
- [ ] 回退：任何一档出问题一键回退常驻 `cpu_buf` 整幅上传。

**风险**：IOSurface 大小随窗口 resize 的重建抖动；多窗口 / display 链接（ProMotion）帧调度；Metal API 误用导致的层内容校验崩溃。均需真机，预估改动集中在 `mac_surface.rs` 单文件 + Render 脏矩形透传，不动 core 渲染管线。

---

## M101 · CPU / GPU 双链路性能瓶颈评估与优化路线（P1，2026-12-04 立项，待排期）

> **触发来源**：用户诉求（2026-12-04「通读代码，综合评定 CPU 目前的性能瓶颈、GPU 情况下的性能瓶颈、是否有优化空间、能大概提升多少，两个链路，最后分别给一个优化方案，放到 roadmap.md」）。
> **取证口径**：结论以**静态代码通读 + 仓内既有真机读数**为准；「预计提升」是按热点结构与既有 A/B 基线做的**区间估算**，不是本轮新实测。所有引用数字都带出处；开工第一件事是补齐插桩并跑 A/B（见 §6），**没有新读数不得把估算写成结论**。
> **范围**：2D 桌面 / Web 主路径；3D（feature `3d`）只登记、不列入本轮优化目标。

### 0. 两条链路（本次评估对象）

| 链路 | 代码路径 | 终点 |
|---|---|---|
| **A · CPU 软栅格**（桌面默认；Web 可 `--features tiny-skia`） | DSL 解析 / `locate` 布局 → `WidgetFactory::render_tree_for_view_sync` 或 `WidgetRegistry::render_dirty_widgets` → `Shape` 缓冲进 `Layer` → `TinySkiaRender::rasterize_layers`（顺序 / `hy-par-raster` 行带并行）→ 持久 `pixmap` → `render_to_buffer` 写 RGBA→0RGB → softbuffer / macOS `MetalSurface` `cpu_buf` 上屏 | `huiyu-gui-core/src/app/app.rs:1421` → `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1040/1266/3955` → `huiyu-gui-core/src/window/window.rs:162` |
| **B · GPU 直出**（Web 默认；桌面 `--features wgpu` opt-in） | 同一套树/脏件渲染 → `WgpuRender::draw_shape` 立即 lyon 剖分并入延迟流 → `render_pass` 上传 vbo/ibo/ubo、逐命令 draw → MSAA→resolve→合成进持久 framebuffer → `GpuPresent` 整幅 copy 到 swapchain | `huiyu-gui-render-wgpu/src/wgpu_render.rs:774/1112` → `huiyu-gui-render-wgpu/src/gpu_present.rs:280` |

**上游共用**：`render_dirty_window` 是全量/增量、overlay、常驻层（rail）、通知五路的分流点；两条链路共用同一份「要不要重画、重画哪些件」的决策。**该决策比后端像素成本更全局**，故 §1 与 §3 单列，不归到任何一条后端。

### 1. 已有基础（避免重复造轮子 / 重复立项）

- 插桩：`huiyu-gui-core/src/common/perf.rs` 的 `HYGUI_PERF` 门控；`perf|render.full` / `render.incr` (`app.rs:1565/1741`)、`perf|present.surface` (`window.rs:219`，含 `buffer_mut/raster_copy/submit/raster/swizzle` 四段)、RasterProfile 的 `raster cost …` / `slow shapes:` (`tiny_skia_render.rs:4121`)。**wgpu 与 vello-cpu 两个 crate 内零 `perf::` 调用**（本轮 grep 确认）——GPU 链路目前只有总时长，无分相。
- 已交付且不应回退：整窗渐变 1024 级 LUT 直填（`tiny_skia_render.rs:3230`）、clip mask 三槽 LRU + 跨带共享注册表（`:240/285`）、文本位图/宽度双缓存 + 行带两趟法（`:95/103/2692`）、滚动 `blit_scroll` 原地 memmove（`:3859`）、脏区并集 60% 判整幅（`:3977`）、行带并行与页面适配（`huiyu-gui-graphics/src/render.rs:626`）、macOS `MetalSurface` 常驻 `cpu_buf`（`huiyu-gui-core/src/window/mac_surface.rs:161`）、wgpu 持久 vbo/ibo/ubo 与字形 atlas（`wgpu_render.rs:230/143`）。
- 虚拟化已解决「数据量进循环上界」：万行 List 深滚 `walked=6~7/10000`、5 050 叶 Tree `walked=8`、2 000 项 GridView `walked=4`，`perf|render.incr` 与 100 行参照档同量级（p50 1.54~1.73ms，p95 最高 5.47ms 为首屏建件长尾）——出处 [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。**本轮不以「行数多」为瓶颈，也不得把 `render.incr` 当帧率。**

### 2. CPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级（引用 / 静态推定） |
|---|---|---|---|
| C1 | **行带并行把整页图元在每条带重画一遍**：各带对 `lr` 全量 `draw_one`，只靠目标 pixmap 高度裁掉像素，路径构建 / 渐变 shader / 文本 blit 的 CPU 工作仍 ×带数 | `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs:1336-1346`；对照 `huiyu-gui-render-vello-cpu/src/render/vello_cpu_render.rs:182/556` 已按行区间过滤 | 历史 4 带并行对首帧 `raster` 仅 −16%（30.5→25.7ms，[M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3⑥）；几何密集页收益被重复工作吃掉 |
| C2 | **全量帧触发面宽**：`needs_full_render` / `!frame_reusable` / overlay 增、删、hover / rail 脏 / 通知，任一命中即整树重渲或整幅背景快照 | `app.rs:1506/1535/1580/1628/1659/1677`；`widget_factory.rs:5080/9137` | 整树递归 + 全窗渐变 + 全量 swizzle 一起付；Retina 2160×1440 稳态 `present` 17~25ms（M19 T3④ 后），首帧中位 33.3ms |
| C3 | **脏粒度是「整个控件」**：`render_dirty_widgets` 只按 widget id 调 `widget.render`，Table/Code/Tree 一动即整件重画 | `widget_trait.rs:4688-4708` | 小脏帧 p50 1.5~1.8ms 已不错，但 `list_big_top` p95 5.47ms 首屏长尾（M90 第八批），大控件局部更新无路可走 |
| C4 | **文本缓存按整段内容做 key**：动态文本（时间、计数、输入中文字）每帧 miss，重付 shaping + swash + 超采样盒式降采样；缓存无容量闸，仅 `resize` 清 | `tiny_skia_render.rs:2496-2548/2555-2679` | 首帧 62 个文本图元 shaping 桶 14.9~22.2ms（M19 T0/T3⑤）；静态文本预热后 2.5~3.6ms ⇒ 动态文本每帧都在付首帧价 |
| C5 | **边缘裁剪仍走 tiny-skia mask blitter**：完整落在 clip 内已免遮罩，被视口切到的图元仍要逐像素「读 u8 遮罩 + 混合」≈10ns/px | `tiny_skia_render.rs:2010-2175/3001-3230`；量级见 [M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) T3④ 根因 | 卡片/表格被视口切边密集时，慢图元重新上榜 |
| C6 | **提交面受内存带宽限制**：pixmap→0RGB 整幅 swizzle 12.4MB/帧，微基准 2.96ms 已到 8.4GB/s；in-app 9ms 主体是 softbuffer 每帧新分配冷页；mac `MetalSurface` 已省 CGImage，但仍整幅 `replaceRegion` | `tiny_skia_render.rs:4017-4032`；`window.rs:180-211`；`mac_surface.rs:14/26/232` | 全量提交时 copy 3~12.6ms（M19 T0），`render_scale<1` 还要逐行上采样 swizzle |
| C7 | **上游锁与整树重建**：`render_dirty_window` 多次按 window→registry 锁序取锁，rail 单独探测每个 registry，整树帧重置 Canvas damage / badge 表 | `app.rs:1445-1497/1522-1550`；`widget_factory.rs:5087-5099` | 常驻帧里锁等待被单列计量（`perf|render.incr` 的 `lock_wait=`），控件多时全帧标记放大；非像素瓶颈但会顶住交互 |

**综合结论（CPU）**：瓶颈已经从「早期少数巨兽图元」（渐变、遮罩，已各降 10×/2×）转移到 **「全量帧触发 + 行带重复工作 + 动态文本 miss + 提交带宽」** 四个结构性成本；虚拟化让「数据量」不再是瓶颈，`render.incr` p50 已压到毫秒级。

### 3. CPU 链路：优化方案（目标：全量帧变脏区帧、每带只画带内图元）

> 预期均指**同页 A/B 的 p50 / p95 变化**，区间为估算（不确定度约 ±50%），以 §6 的新读数为准；先做 C0 插桩，再按 C1→C2→C4/C5→C3→C6 顺序推进。
>
> **汇报一页纸**：[CpuPerfOnePager.md](CpuPerfOnePager.md)（结论、实测收益、剩余项决策一页汇总）。**完整方案与真机验证手册**：[M101PlanAndValidation.md](M101PlanAndValidation.md)（C0–C6 方案本体、全量旋钮表与默认档、三层验证操作手册与判据、目视验收 V1–V10 清单、逐项回退预案）。
>
> **真机对比报告（多角度完整版）**：[CpuPerfRealMachineReport.md](CpuPerfRealMachineReport.md)（example 实测，BASE(522e832) vs HEAD，8 角度：启动/点击/五段滚动/空闲/hover三区/滚轮/resize/CPU——端到端被 present 段主导——滚动帧光栅仅 3.7%、提交 ~96%；空闲零重绘、小脏区增量帧 53µs@63fps、全场景零回退；真机实证「下一个杠杆在提交面」，见 M102（CPU 提交链路；GPU 直出链路另行立项）。
>
> **落地与实测（2026-12-04）**：逐项派工步骤见 [CpuPerfImplementation.md](CpuPerfImplementation.md)；同进程交叉 A/B 读数与历史基线对比见 [CpuPerfComparison.md](CpuPerfComparison.md)。已落地旋钮实测（最终轮）：C1 −86.9%、C2（假全量形态）−96.8%、C5 −16.1%、C4 shaping 缓存 −17.6%（均逐位一致）；**C4 阻断已解除**（帧代际 LRU）；**C2′ 浮层背景快照局部化实测 p50 −79.3% / p95 −67.3%，逐位一致、默认开、可一键回退**；**C3 Table/Tree hover 行裁剪（限定场景）实测 p50 −71.5%，逐位一致**；**C6 alpha 补齐局部化（mac 路径）微基准 352.0→5.8µs（−98.3%），附逐像素单测**。遗留两个失败单测已修（单测全绿）。C2 应用级静态底 / C6 mac IOSurface 双缓冲仍未实现；准入判断见 [CpuPerfComparison.md](CpuPerfComparison.md) §8（C6 Windows 侧已完成）。微基准与放大夹具读数不得直接当产品帧率，未落地项仍是估算。

- [ ] **C0 · 补齐归因（P0）**：在 `rasterize_bands` 记录每带「实际绘制图元数 / 总图元数 / 带内被裁掉的字节数」，在 `draw_text_shape` 记录 `text_cache hit/miss`（含 miss 的文本 hash），把两者汇入 `HYGUI_PERF` 单行；延续 M19 教训——**「无 bail 日志」不等于「走快路」，成功路径也要打命中日志**。验收：同一夹具页可输出 `band_drawn/total`、`text hit ratio`，可直接进采样表。
- [ ] **C1 · 带级图元裁剪（P0，最大单点）**：在 `draw_shape` 入层时给 `Shape` 附逻辑包围盒（含描边宽度 + 1px AA 余量），`rasterize_bands` 第一趟按 `[y0-margin, y0+h+margin)` 过滤后再派发；全高背景等跨带图元只允许命中带绘制，避免 vello 那套「行区间」在 tiny-skia 缺席。预期：几何/渐变密集页 `raster` **−25~40%**（4 带理论上可压掉约 3/4 的重复几何工作，保守折算），首帧 17~33ms → 10~20ms。验收：开/关 `HYGUI_PAR_RASTER` 两路截图逐像素比对（容差 0），`band_drawn/total` 在视口页 < 0.5。
- [ ] **C2 · 静态底 / 背景缓存层（P0）**：把整窗背景、固定装饰等不随交互变化的图元栅格化为独立持久层，小脏帧直接复用；对 `damage_bounds` 超 60% 的「包围盒假全量」再拆成多矩形提交，而不是整幅 swizzle。预期：overlay 开关、rail hover 等「全量帧」**−30~50%**，稳态 17~25ms → 10~17ms。验收：同一交互序列 `perf|render.full` 次数下降、`present.surface.swizzle` 不再每帧出现整幅值。
- [x] **C2′ · 浮层背景快照局部化（P0，2026-12-04 同日交付）**：Render 新增 `save_background_regions`，tiny-skia 按 `get_overlay_bounds()` 只快照/恢复浮层区域并登记局部 damage（不再置 `full_damage`）；六处调用点收口 `WidgetRegistry::save_background_smart`，通知存在或浮层覆盖 >80% 自动回退整幅。`HYGUI_OVERLAY_PARTIAL_BG=0` 一键回退。实测浮层帧整周期 p50 **5 770→1 193µs（−79.3%）**、p95 −67.3%，逐位一致 OK（含浮层位移 6px）。**待办**：真机目视四态确认无残影；三后端矩阵不回退。详见 [CpuPerfComparison.md](CpuPerfComparison.md) §3/§4。

- [x] **C3 · 控件内脏区下沉（P1，2026-12-04 限定场景 + 通用钩子双轨交付）**：① 限定切口——Table/Tree 记录 hover 行前值，hover 变化帧只重画新旧 2 行（`render_hover_rows_only` + `push_clip`），登记局部 damage；合并单元格、跨行跳变、跨 header、嵌套滚动、带 tooltip 帧一律**自动回退整绘**。② 通用钩子——Widget trait `dirty_region_hint`（默认 None）+ Render trait `add_damage_hint`（默认 no-op，tiny-skia 求交登记脏区），两条脏渲染路径收口共用 `render_dirty_widget_one`（透明度/增量标记/ScrollView 注入/hint 单点维护），`HYGUI_WIDGET_ROW_DIRTY=0` 一键回退；Code/ScrollView 待具备脏行状态后覆写接入。实测 hover 变化帧 p50 **4 164→1 188µs（−71.5%）**、p95 −66.5%，band 60/328→0/0、swizzle 整幅→0，8 行夹具逐字节一致；钩子单测 4 条 + 回归 core 1283/0、tiny-skia 55/0。详见 [CpuPerfComparison.md](CpuPerfComparison.md) §3/§4/§8.4。
- [ ] **C4 · 文本两级缓存 + 容量闸（P1）**：在整段位图缓存之前加 `(family,size,weight,style,sf,flags,max_width)` 的 shaping/布局缓存，动态内容变更只重排受影响行；`text_bitmap_cache` 加 LRU 上限（建议 512 条，超限淘汰最久未用）与命中日志。预期：动态文本桶 15~25ms → **2~4ms（5~10×）**，文本密集页整帧 10~20%。验收：输入/时钟夹具页连续 60 帧 `text miss` 为 0 或仅新字符首次出现一次。**2026-12-04 阻断已解除**：整表清空改为帧代际 LRU 后，700 条夹具 p50 4 655→5 013µs（噪声区）、p95 −1.6%，命中率保持 700/700；新增 shaping 缓存（颜色逐帧变化页 −18.0% p50，shape hit 40/40）。详见 [CpuPerfComparison.md](CpuPerfComparison.md) §1/§3。
- [ ] **C5 · 免遮罩判定泛化（P1）**：把「包围盒完整落在 clip ∩ canvas 内 ⇒ clip=None」从圆角矩形扩到 stroke 路径、图像、`blit_cached_text` 的边界裁剪；被视口边缘切到的几何继续走既有「裁几何」路线。预期：`raster` 再 **−10~20%**，视口切边页慢图元榜清空。验收：clip mask 访问计数下降、像素逐位一致。
- [x] **C6 · 提交面减负（P2，2026-12-04 alpha 补齐局部化交付；IOSurface 双缓冲另立里程碑）**：mac `MetalSurface` 的 `cpu_buf` 强制不透明从**整幅扫描**改为只补 `take_present_damage` 矩形（`force_opaque_in_damage`，越界自动裁剪，附逐像素单测）；微基准 1920×1080 **352.0→5.8µs（−98.3%）**。Windows softbuffer 侧已用 `present_with_damage`（本轮无需再改）。**未做**：IOSurface/持久纹理双缓冲（drawable 内容未定义，须自建驻留缓冲解决 submit ~25ms 地板；当前 Windows 机无法真机验证撕裂/闪烁，单独立项）。详见 [CpuPerfComparison.md](CpuPerfComparison.md) §8.5。

**CPU 链路合计预期**：几何/文本密集全量帧 **1.5~2.5×**（更大改动需 C1+C2+C4 全部落地）；常态小脏帧 **1.2~1.8×**；首屏长尾可压到 3ms 档。**不承诺 60fps 结论**：`perf|render.incr` 不是帧间隔（M90 口径限制继续生效）。

### 4. GPU 链路：瓶颈评定

| # | 瓶颈 | 代码证据 | 影响与量级 |
|---|---|---|---|
| G1 | **零分相插桩**：wgpu / vello-cpu crate 内没有任何 `perf::` 调用，只有 core 层 `render.incr` 总数 | `huiyu-gui-render-wgpu/src/*.rs` 与 `huiyu-gui-render-vello-cpu/src/*.rs` grep 无命中 | 目前**无法**把「CPU 编码 / draw call / GPU pass / present」分开，任何 GPU 优化都无法验收 |
| G2 | **一图元一 draw call、一字形一 draw call**：`DrawCmd`/`TextCmd`/`ImageCmd` 逐条 `set_pipeline`+`set_vertex_buffer`+`set_index_buffer`+`set_scissor_rect`+`set_bind_group`+`draw_indexed`；`DrawUniform` 224B 逐图元占一个动态 offset 槽 | `wgpu_render.rs:62-93/816-844/1246-1286`；`pipeline.rs:15-38`；`wgpu_render.rs:1510-1517` | 典型页 173 图元（M19 行带日志）+ 数百字形 ⇒ 每 flush 数百至上千 draw；overlay 路径一帧多次 flush（`app.rs:1542/1652/1693`）⇒ 翻倍。**瓶颈在 CPU 提交，不在像素着色** |
| G3 | **每段文字每帧重做 shaping**：`draw_text` 每次 `Buffer::new` + `set_text(Shaping::Advanced)` + `shape_until_scroll`；只有 `text_width_cache` 与 `glyph_cache`，没有 layout 缓存 | `wgpu_render.rs:1353-1392/1412-1448/1473-1518` | CPU 侧重复付 cosmic-text shaping；静态文本滚动时尤其不值；文本预热的收益只落在 atlas，不落在布局 |
| G4 | **每 flush 一组全屏 MSAA×4 → resolve → 全屏合成 pass**：`SAMPLE_COUNT=4`；msaa 每趟 Clear，合成整幅 quad 写 framebuffer；叠加 overlay 时多组 | `pipeline.rs:15`；`wgpu_render.rs:1112-1146/1289-1310` | 显存与带宽约 4× 单采样；全屏 quad 至少 1 次/flush；纯文本/图片页用不上几何 AA 也照付 |
| G5 | **overlay 背景快照与滚动 blit 都是整幅纹理 copy**：`save_background` / `restore_background` 全尺寸 copy 且 restore 置 `full_damage`；滚动还需 `scratch_texture` 两趟 copy | `wgpu_render.rs:2019-2087/2164-2225` | hover / 下拉 / 模态开关帧付 2~3 次全幅纹理拷贝 + 全量提交；2160×1440 单幅约 12MB |
| G6 | **瞬态图像逐帧建纹理**：视频帧等非缓存图像每帧 CPU 预乘（逐像素整数除法）+ `create_texture` + `create_view` + `create_bind_group` + `write_texture` | `wgpu_render.rs:969-1068/1073-1107` | Web 上每帧新建 `GPUBuffer`/纹理对象，是 GC / 驱动抖动源；视频密集页 CPU 与显存分配双高 |
| G7 | **呈现面整幅 copy 是设计约束，不是 bug**：`GpuPresent` 把持久 framebuffer 整幅 `copy_texture_to_texture` 到 swapchain，因为 acquire 的 backbuffer 内容未定义，局部搬会造成 hover 黑屏 | `gpu_present.rs:285-336` | 每帧一次全幅纹理 copy；**不要**按 CPU 脏区口径直接改成局部 copy（会引入黑屏回归） |
| G8 | **已验证的巨大基础优势**：同机同页 2160×1440@2.0，软路径首帧 present 107 993µs vs wgpu 5 帧 1 724~9 012µs（中位 ≈4.8ms，12~63×） | [RoadmapFinished · M19 N1](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分) | GPU 链路**剩余**空间是命令/文本/ pass 编排，不是「换 GPU 光栅」；桌面默认仍 tiny-skia 是用户定案，本轮不改 |

**综合结论（GPU）**：GPU 直出已经把高 DPI 下 108ms 的首帧压到中位 4.8ms；当前瓶颈转移到 **CPU 侧 shaping + 逐图元/逐字形 draw call + 每 flush 的 MSAA/合成 pass + overlay 全幅纹理 copy**。物理 GPU 光栅本身没有明显结构性浪费。

### 5. GPU 链路：优化方案（目标：把 O(图元+字形) 的提交压成 O(状态切换)）

> 预期同样为静态估算；G0 未出读数前 G1~G6 一律不排期。顺序 G0 → G1/G2 → G3/G4 → G5 → G6。

- [ ] **G0 · 先补 GPU 分相插桩（P0，前置）**：在 `render_pass` / `draw_text` / `queue_image` / `GpuPresent::present` 内按 `perf::enabled()` 门控打点，至少输出 `draws=`、`glyph_new=`、`upload_bytes=`、`pass_count=`、`msaa=`、`encode_us`/`submit_us`；沿用 `perf|<节点>|<耗时us>|<附加指标>` 格式，Web(wasm32) 恒关。验收：同一页能看到一次 hover 帧的完整分相，能算出每个字形/图元摊到多少微秒。
- [ ] **G1 · 按状态合批 draw call（P0，最大单点）**：连续同管线 + 同 uniform 值的 `Shape` 合并为一个 draw（动态 offset 槽复用）；`TextCmd` 按相同 scissor 的连续段合并（顶点已在同一 `text_vertices`，只需把多字形索引拼进同一 `first_index..index_count`）；同 `ImageEntry` 的图像合并。保留流内顺序以守 z-order。预期：draw 数从 O(图元+字形) 降到 O(状态切换数)，文本密集页 CPU 提交 **−40~70%**、帧时 **1.5~2.5×**；简单页 10~25%。验收：G0 的 `draws` 在固定夹具页下降 ≥ 5×，截图与基线逐像素一致。
- [ ] **G2 · 文本布局缓存（P0）**：新增 `(content,family,size,weight,style,sf,max_width)` → glyph jobs 的缓存，命中直接跳到 `ensure_glyph` / 顶点生成；与既有 `glyph_cache`（atlas 落位）+ `text_width_cache` 形成三级缓存。预期：静态文本 shaping CPU **−80~95%**，文本密集页整帧 **20~40%**。验收：连续 60 帧 `Buffer::new` 调用次数为 0 或仅新文本首次出现时有。
- [ ] **G3 · pass 与 MSAA 策略化（P1）**：同一帧基础层/overlay 尽量合并为一次 `render_pass`；`SAMPLE_COUNT` 做成策略——几何密集页 4×、文本/图片主导页 1×（必要时配合线宽/分辨率为观感补偿）；合成 pass 用 scissor 限定到本帧脏区。预期：带宽 **−30~60%**、GPU 时间 **10~25%**。验收：`pass_count` 在 overlay 帧不再翻倍；`WGPU_BACKEND=vulkan|gl|dx12` 三端截图通过（现有 59/59 矩阵保留）。
- [ ] **G4 · overlay 背景快照局部化（P1）**：把 `backup_texture` 从全幅改为按 overlay bounds 的多槽局部快照；`restore_background` 只 copy 对应矩形，`full_damage` 改局部 damage；同时处理多 overlay / rail 覆盖的重叠口径。预期：overlay hover / 下拉开关帧 **−30~60%**。验收：同页 `upload/copy 字节数` 与 `full_damage` 次数下降，且无「收起后旧面板残影」回归（app.rs:1632-1638 那类历史 bug 的单测保留）。
- [ ] **G5 · 图像上传池化 + 预乘下沉（P1）**：按尺寸建 transient 纹理环形池，复用 `Texture`/`View`/`BindGroup`；非预乘像素的逐整数除法挪到 staging 批量写或 shader 完成。预期：视频/图片密集帧 **30~60%**，Web 侧对象分配抖动消失。验收：连续 300 帧视频页 `create_texture` 次数为 0（稳态），CPU `upload_texture` 段不再进慢榜。
- [ ] **G6 · 呈现面单 pass 直出实验（P2，可选）**：评估把「framebuffer→swapchain 全幅 copy」改为现有 3D 路径那种「单 swapchain pass + 2D blit 采样 framebuffer」，省掉一次全幅纹理 copy；须保持透明 punch 洞与预乘混合语义。预期：省一次 12~22MB 全幅 copy，帧时 **5~15%**；改动大，作为独立实验，**不通过就登记不做**，不得回退现网稳定性。
- [ ] **不做（本轮）**：不把桌面默认后端从 tiny-skia 切 wgpu（2026-10-28 用户定案）；不把 `GpuPresent` 改成按 CPU 脏区局部 copy（backbuffer 未定义 ⇒ hover 黑屏）；不动 Scene3D 的 3D 合成链；不为优化拆掉 `host_content_children` 的坐标保护。

**GPU 链路合计预期**：文本/控件密集页整帧 **1.5~2.5×**（G1+G2 落地后），overlay 密集帧再加 G4 的 **1.3~1.7×**；简单页 **1.1~1.3×**；显存占用随 G3 降 50~75%（仅 MSAA 纹理部分）。上限受 `GpuPresent` 全幅 copy 与 present 节拍约束，**不承诺线性叠加**。

### 6. 门禁、验收与不做

1. **基线夹具**：复用 `ui/ac/m93_perf_probe`（万行 List / 5 050 叶 Tree / 2 000 项 GridView + 100 行参照档），另加一页「overlay 开关 + 动态文本 + 视频帧」三合一压力页；`HYGUI_PERF=1` + 固定 scale（现有桌面腿 scale 2.00）、固定窗口几何、同页 A/B（开关用已有 `HYGUI_PAR_RASTER` / 新增局部旋钮）。
2. **每条优化的最小判据**：① 帧时 p50/p95 的 before/after 表（含样本数）；② 与后端无关 burden 指标（CPU：`band_drawn/total`、`text hit ratio`、`swizzle us`；GPU：`draws`、`glyph_new`、`pass_count`、`copy 字节数`）；③ 截图/单测逐位对照；④ 三条回归：`overlay 收起无残影`、多窗口 id 路由、`WGPU_BACKEND` 三端矩阵（现有 59/59〔`3d` 矩阵〕与 62/0〔工作区单测〕基线不得回退）。
3. **估算不可当结论**：§3 / §5 的区间是基于代码热点与 M19／M90 既有读数的预测；若 A/B 读数落在区间外，按实测改写本文件并留一行原因（维护规则第 3 条）。
4. **工具链注意**：`scripts/verify_*.ps1` 被 `.gitignore:8` 排除，本机脚本换机不复现；新门禁脚本须随本里程碑一并解决入版问题，否则读数只能以 `target/<编号>/leg/` 工件与本文表格为准。
5. **口径限制照旧**：`perf|render.incr` 是单帧渲染耗时，不是帧间隔；M31「改造前同页对照」永远取不到，本轮同样只做「同页开关 A/B」，不得写成「改前/改后对照」。

---

## M100 · Preview 文档预览组件（P2，2026-12-01 立项并同日交付）

> **触发来源**：用户诉求「新增内置组件，把 pdf / word / excel / markdown 渲染成真实视觉页面」。
>
> **交付内容**：新增 DSL 组件 `Preview`（`huiyu-gui-core/src/component/widget/preview.rs`），把 `src`
> 指向的文档栅格成 RGBA 页面位图、经 `render.draw_shape(Shape::Image)` 上屏——与 Image/Video 同源的软件渲染
> 模型，不走任何平台原生视图；内置分页导航（滚轮 / 工具栏 ‹ › / 键盘 PageUp·PageDown·Home·End），翻页派 `@change`
> （值=当前页）、首次取页冲刷 `@load`。
>
> **五处同步**（依批次口径 ①–⑤）：
> ① 结构体字段 + setter（`preview.rs`：`src`/`kind`/`page`/`fit`/`show_toolbar`/`background_color` + 内在 `set_src`/`apply_type`/`goto_page`/`wheel_page`/`click_page`/`key_page`）；
> ② `create_widget` 工厂臂（`widget_trait.rs`）+ 滚轮 / 点击 / 按键三处事件路由臂（downcast `Preview` → 命中判定 → dirty → `@change`/`@load`）；
> ③ catalog `ATTRS` `pair("Preview", &[background-color, fit, page, show-toolbar, src, type])` + `category` Media + `events` `change`/`load` + TOOLBOX + TEMPLATES；
> ④ `documents/{zh,en}/preview.md` + 两侧 `SUMMARY.md` 索引 + `ReadMe.md`/`ReadMe-en.md` 组件与 feature 表；
> ⑤ `huiyu-gui-example` 演示页 `ac/preview`（`assets/ui/ac/preview.ui` + `src/view/preview.rs` + `assets/docs/demo.md`）与启动中心卡片入口。
>
> **后端与 feature 门控**：组件本体无条件编译，真/桩分叉全在 `preview_backend`（`#[cfg]`/`#[path]` 桩替换，video_player 范式）。
> 桌面专属重型依赖经 feature `preview`（= `preview-pdf` zpdf + `preview-office` docboss/betteroffice-xlsx + `preview-markdown`
> pulldown-cmark/cosmic-text）门控、默认关；非桌面或未开 feature ⇒ `render_page` 恒 `None`，退化为占位色块，零回归。
> Word 后端定案 **docboss**（`docboss-core::read` → `docboss-layout::layout_document` → `docboss-render::render_page` 出 RGBA，git 依赖 tag v0.3.0，库 crate 未发 crates.io）。
>
> **门禁**：`cargo test -p huiyu-gui-core --lib catalog` ⇒ 20 条一致性全绿；工厂臂单测 `factory_builds_preview_with_src_type_page`（默认/桩构建）；
> `cargo check -p huiyu-gui-core`（默认关）与 `--features preview`（开）双绿；`cargo check -p huiyu-gui-example` 默认与 `--features preview` 双绿 +
> `cargo test -p huiyu-gui-example preview_view_is_registered` 通过。
>
> **真机腿（`[~]` 归 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)）**：桌面 PDF/Word/Excel/Markdown
> 逐类翻页观感与保真度对照、长时间滚动的缓存淘汰与内存曲线、DPI 折算清晰度，尚未真机取证；无头侧仅验证解析/分页/事件契约。

---

## 对照 QML 盘点立项批次（M26–M37 · 2026-11-10 登记，M29 已部分开工）

> **触发来源**：用户诉求（2026-11-10「参考 QML 还缺哪些功能」盘点后的选型结论 —— P0–P3 四档全部登记，
> 布局能力 L1/L2/L3 一并立项）。
>
> **本批次是登记不是排期**：12 条均为「判据已定、开工顺序待用户点名」（**现实际 8 条**，M30 / M37 / M28 已于
> 2026-11-20 明确不做并移出，见下方「已结清」段；**M29 同日整章关闭并移出**，见文末关闭指针清单）。依维护规则第 3 条，
> 每条自带「优先级依据」一行；调整优先级时须在该条就地留原因。
> **2026-11-10 首次点名**：用户「按收益最大化，先开始一部分」⇒ **M29 的 G0 + G1 已交付**（当时那句
> 「下面 M29 段只留未完成项」的指引已随该章整章归档而失效，按铁律不删原文、只在此标注）；其余 11 条当时仍未开工。
> **2026-11-20 再次点名**：用户「实现 loader」⇒ **M27 的 L1-L5 与五处同步当日交付**（见 M27 章归档指针）。
>
> **与 M25 的关系**：M25 覆盖 P0 档的「表达式 + 字段级最小回灌」两半；M26 / M27 / M31 的
> `when:` / `active:` / `{{}}` 条件**必须复用** M25 的 `interp::eval` 出口，**不得早于 M25 收尾开工**，
> 否则会把求值器写第二遍（M25·C2 刚收口的两份重复实现就是前车之鉴）。
>
> **待拍板：无**（2026-11-20 收盘 —— 最后一条 M28 已由用户拍板「不做」，随本体作废，原「与 M22 边界冲突需
> 显式重开」的前置项不再存在；本批次此后**不存在「未拍板不得开工」的条目**）。
>
> **已结清（2026-11-20 用户拍板，三条里程碑整体明确不做）**
> - ~~M30 anchors 与 `weight` / 交叉轴对齐 / M29 主轴分布同时作用时的优先级覆盖规则~~ ——
>   **M30 锚点布局体系整体不做**，两个前置拍板项（A0 优先级覆盖规则 / A0b 作用域）随本体作废删除；
>   原章逐字存档见 [RoadmapFinished · M30 明确不做](RoadmapFinished.md#m30--锚点布局体系p2明确不做2026-11-20-拍板)。
> - ~~M37 WebSocket / 上传下载增强 / 组件库版本化与命名空间 / `test_driver` UI 自动化基座~~ ——
>   **M37 整体不做**，W1-W4 四档一并作废（含原「M37·W3 命名空间需重开 M22 边界」那条待拍板）；
>   **下游处置（三处已同步）**：① M33 判据 5「键盘可达性回归」因执行手段 `test_driver` 永不实现而
>   **结清为登记不做**（代偿：K1-K4 的 29 项无头单测 + M90 桌面腿 `scripts/hy_gui_probe.ps1` 的
>   `key` / `pkey` 真按键走查读数；缺的是「全示例页脚本化按键序列 + 无头断言基线」，如实登记不谎称）；
>   ② M29 判据 1 本就已于 2026-11-13 以脚本 + 四宿主等值图证交付，不依赖 W4 ⇒ **不受影响**；
>   ③ M90 跨端与硬件腿的「Android 后台 / 网络切换下 WS 长连行为」一条取证对象永不实现 ⇒ **删除**
>   （该腿 7 → 6）；命名空间前缀回到 M22 定案「全仓不做」。
>   原章逐字存档见 [RoadmapFinished · M37 明确不做](RoadmapFinished.md#m37--网络与生态p3明确不做2026-11-20-拍板)。
> - ~~M28 `signal` / `required property` / `property alias`（自定义组件对外契约）~~ ——
>   **M28 整体不做**（用户 2026-11-20 拍板），S1-S4 四档与五条判据随本体作废；**与 M22 定案重新一致**
>   （M22 早已把这三项登记不做，M28 立项即「重开边界」的候选，现既不重开也不实现）⇒
>   自定义组件契约面维持现状：`#[callback]` 回调 + 静态属性双通道，**无 signal / 无 required 校验 / 无别名**。
>   下游只一处引用需同步：M43「任意子件作为触发器」原写「属 M28 契约范畴」⇒ 该范畴永不实现，
>   已就地改标「不做」。原章逐字存档见
>   [RoadmapFinished · M28 明确不做](RoadmapFinished.md#m28--自定义组件对外契约p2明确不做2026-11-20-拍板)。
>   （**本批次条目数 12 → 10 → 9**：M30、M37、M28 已移出，标题里的「M26–M37」是 2026-11-10 的原始登记区间，不改名以免断链。）
>
> **另移出备案（2026-11-20）**：**M29 布局能力补齐**不属于「明确不做」，而是**十档全清后整章关闭**
> （G5 作废 + G6 交付），依维护规则第 4 条整章移入归档 ⇒ 本批次在册条目数 **9 → 8**；
> 在册八条现为 M26 / M27 / M31 / M32 / M33 / M34 / M35 / M36。
> **2026-11-21 清理批次续记（不改写上面原文）**：上面那句「在册八条」已少一条 —— **M26 状态机与
> 隐式动画**的唯一真机腿已随 2026-11-20 桌面腿第五批 `[x]` 销项、**M39 条件分支指令**的桌面腿已随
> 同日第二批整条关闭 ⇒ 两章依维护规则第 4 条移出，**在册七条**现为 M27 / M31 / M32 / M33 / M34 /
> M35 / M36（**M39 本就不在上面那份批次清单里**——它的触发来源是用户 2026 需求、不是 QML 盘点，
> 只是顶部索引那段把它与批次内各章并列在册；此处一并登记，免后续检索漏项）。
>
> **不在本批次（既有定案，勿重复推荐、勿在各条内顺带做）**：OS 原生拖出/拖入（M15 维持不做）、
> glTF 骨架动画（M8 维持不做）、`preventDefault`/捕获阶段/跨视图冒泡（M24 边界）、
> 响应式属性系统与 property change 通知（M25 边界）、自定义 shader（本批次 M34 登记不做）、
> **WebSocket / 上传下载进度与断点续传 / 组件库版本化与命名空间 / `test_driver` UI 自动化门面**
> （M37 全档，2026-11-20 明确不做）、**类 QML anchors 关系定位与约束求解**（M30 全档，同日明确不做）、
> **自定义组件对外的 signal / required / alias 契约**（M28 全档，同日明确不做，与 M22 定案一致）。
>
> **本批次通用的「五处同步」口径**（各条只标适用性，不重复展开）：
> ① 组件结构体字段 + setter；② `create_widget` 工厂臂（`widget_factory.rs`）；
> ③ catalog `ATTRS` 的 `pair(tag, &[属性字母序])`，若属性由 locate/事件泛化消费则改登记
> `UNIVERSAL_ATTRS`（`catalog.rs:152` 一带）；④ `huiyu-gui/documents/<组件>.md`；
> ⑤ `huiyu-gui-example` 演示页（含 `src/view/mod.rs` 注册与 `assets/ui/ac/launcher.ui` 入口）。
> **新增 tag ⇒ ①–⑤ 全适用；只改已有属性语义 ⇒ 通常只动 ③④⑤；
> 只加「由布局/事件引擎泛化消费」的属性 ⇒ 只动 `UNIVERSAL_ATTRS` + ④⑤，不建工厂臂。**
> 另：新增 `EventType` 变体必须同步 `event/event.rs:224` 的 `from_str`（漏登记 ⇒ DSL 写 `on-xxx:` 静默不响）。

---

## M27 · Loader 动态装载与按需实例化（P0）——已完成（L1-L5 与判据 1/2/3/5 已交付 2026-11-20）

> **触发来源**：QML `Loader` / `Component`。
> **一句话目标**：运行期按条件装载一段 `.ui` 子树或自定义组件，装载前不占布局、不建 widget、不请求资源。
> **优先级依据**：P0 表达力档，但净收益依赖 M31（虚拟化）与首屏优化诉求才完整，故与 M26 同批、可后置半档。
> **2026-11-20 用户点名开工**（「实现 loader」）⇒ L1 / L2 / L3 / L4 / L5 + 五处同步 ①②③④⑤ 当日全部交付。
>
> **交付记录归档（维护规则第 4 条）**：现状核实 / L1-L5 逐条落地明细 / 五处同步落点 /
> 判据 1·2·3·5 与 L5 边沿、自引用护栏的无头读数 / 偏差登记 ⇒ 全部移入 →
> **[RoadmapFinished · M27 Loader 已交付](RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已交付2026-11-20)**。
> 事实源同时见 `huiyu-gui/documents/loader.md`（④）与 `huiyu-gui-example/assets/ui/ac/loader.ui`
> + `huiyu-gui-example/src/view/loader.rs`（⑤ 六档演示页）。
> **本段只留 `[~]` 真机待验项与「边界与不做」**，`[x]` 正文不再重复。
> **本里程碑未整体关闭**（判据 4 仍是 `[~]`）⇒ 依维护规则第 4 条**不进**文末「已关闭里程碑（指针）」清单，
> 处置口径与 M26 / M33 / M39 一致（有 `[~]` 留本文件的章一律不列关闭指针）。
> **2026-11-21 清理批次注（不改写上面原文，该句里的两个名字此后已失效）**：上面那句「处置口径与
> M26 / M33 / M39 一致」只到 2026-11-20 成立 —— M26 的唯一真机腿已随桌面腿**第五批** `[x]` 销项、
> M39 的桌面腿已随**第二批**整条关闭 ⇒ 两章已于 2026-11-21 依维护规则第 4 条整章移出（见文末清单）。
> **本条自己的结论不受影响**：判据 4 的 `[~]` 仍未取证 ⇒ 本章照旧不列关闭指针。同口径的现存例子还有
> M33（其 VoiceOver / 讲述人那条 `[~]` 挂在 M90 跨端腿未销）与 M84（L5 真机复测发现的结构缺口那条
> `[~]` 至今留在 M84 章内未销）。

**验收判据**（判据 1·2·3·5 已交付并归档，见上指针；此处只留未取真机读数的一条）

- [~] **判据 4 · 装载期间 UI 帧不阻塞**：无头侧只钉住**结构事实**（读片段与解码走
  `background_task::run_blocking`、挂载一律回主线程、装载中不持 `VIEW_REGISTRY` 读锁、
  Web 与 core 无头档同步回落），**`HYGUI_PERF=1` 下 `callback=` 无长尾的真机读数仍未取**
  ⇒ 取证现场：桌面腿进 `ui/ac/loader` 页，连点「② active 取反」与「③ 换源」各 20 次，
  读 `callback=` 分布是否被片段解析拉出长尾（沿用 M23 判据口径）。
  —— 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见桌面腿。

**边界与不做**：不做对象池/虚拟内存式伪装（`as` 只是命名句柄）；不做子树热重载（既有 `.ui` 热重载通道
已覆盖）；不做 QML 匿名 `Component` 原型（DSL 文件即原型）。

---

## M31 · 数据密集视图基座（P1）——进行中（D1-D5 与对照页已交付，判据 3/4/6 未闭合）

> **交付记录归档（维护规则第 4 条，三批）**：
>
> - [RoadmapFinished · M31 已交付部分（D1-D3，2026-11-21）](RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d1-d32026-11-21)：
>   立项依据与现状核实（2026-11-10 立项 + 2026-11-21 开工前复核）/ **D1 抽公共基座**（`component/virtual_view.rs`
>   的公开出口、三条回落、修掉的 3 处半成品缺陷、14 条常驻金标）/ **D2 List 接入**（3 条金标）/
>   **D3 Tree 接入**（4 条金标，并顺带修掉旧递归「先下钻后占位」造成的**行号滞后**缺陷）/ 判据 1·2 无头读数 /
>   偏差登记四条 / 四道门禁读数（core **1077 passed**）；
> - [RoadmapFinished · M31 已交付部分（D4 GridView 与 D5 代理接线，2026-11-21）](RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d4-gridview-与-d5-代理接线2026-11-21)：
>   **D3 余项收口**（Tree 内容总高四处统一走基座 `content_extent`，1 条金标）/ **D4 `GridView` 组件本体**
>   （新建 `grid_view.rs` 1051 行，可视区间只调 `visible_cell_range`，**10 条金标**）/ **D5 代理接线**
>   （`List` 消费 `RowProxy`：`sort-by`/`sort-order`/`filter-by`/`filter-text` + `set_sort`/`set_filter`，
>   **5 条金标 ⇒ 判据 5 的组件侧读数就此补齐**）/ 五处同步 ①②③④⑤ 实测（含演示页 `ac/list_tree` 三段与
>   2 条演示页金标）/ **三处静默失效缺陷**修复（hover 唯一入口、ScrollView 内嵌七臂、`GridItemLayout` 五处跳过臂）/
>   偏差登记六条 / 四道门禁读数（core `--lib` **1095 passed / 0 failed / 4 ignored**、example **107 passed**）；
> - [RoadmapFinished · M93 交付批次（2026-11-21）](RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)
>   与 [M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)：
>   判据 1 的**真机侧读数**已随 **M93·H54/H55** 取到 —— 三家 `virtual_stats()` 只读出口（3 条金标）+
>   对照夹具页（6 条演示页金标）+ 桌面腿 47 项判据（结构 / 分段帧时 / 前后内存 / padding 几何与像素）。
>
> 本段只留**判据 3·4·6**、**代理扩到 Table/Tree** 与 `[~]` 真机待验项。
>
> **硬约束（仍然生效，勿在新代码里破坏）**：全仓「滚动偏移 → 该渲染哪几行」**只允许 `virtual_view::visible_range` 一处算式**；
> 禁止 List / Tree / GridView 各写一份 `continue` 式裁剪。Table 的原始算式已由金标
> `range_replicates_the_table_formula_bit_for_bit` 钉成逐位等价 ⇒ 改基座等于同时改三家，须重跑判据 6 矩阵。
> **消费侧同受此约束（M93 起有正规出口）**：演示页 / 取证脚本 / 业务代码要读「走了几行、首行是谁」
> **只能**调 `List/Tree/GridView::virtual_stats()`（金标 `virtual_stats_mirror_the_single_visible_range_formula`
> 断的是它与基座区间的**同源性**），**禁止**按 `height / item-height` 之类自估可视行数（那等于写出第二份算式）。

- ~~**性能对照演示页（万行 List / 深树 Tree / 2000 项 GridView）未建**~~ ⇒ **已 `[x]` 销项并整条外移**（2026-11-21
  由 M93·H54 / H55 结清：页已建、桌面腿第八批 47 项判据全绿，`walked` 与 `total` 脱钩的逐位读数已取）
  ——正文与读数 → [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ④ 组（原始归档章在同一文件的「M90 · 真机测评——桌面腿第八批销项」）。
  ⚠ **一条判据边界必须留在本文件**（它是 M31 剩余判据的现行约束，不只是历史）：原判据里「**与改造前**同页
  对照」那半**永远取不到**（M31·D1 已合入、无 feature 回退开关、改造前基线从未采过）⇒ 本轮实际执行的是
  「**同页不同量级**」这一替代判据，**不得**引用为「改前 / 改后对照成立」。
- [ ] **代理扩到 `Table` / `Tree`**（D5 偏差 6）：`RowProxy` 目前**只有 List 一个消费方**，
  `Table` 仍是自己的私有排序实现。同一套映射表接进 Table/Tree 属后续批次，勿按「三组件已统一代理」引用。
- [ ] **`GridView` 四项已登记缺口**（D4 偏差 1-4，非疏漏而是刻意不扩面）：`height: wrap_content` 无估算分支
  （落 `locate.rs` 缺省 50px）、无 `with_grid_by_id` 命令式门面、不进焦点链白名单、不接滚动动画泵。
  逐条口径见归档章「偏差登记」。

**验收判据**（1·2·5 已交付并归档，见上指针）

3. 行件复用不串状态：选中 / 悬停 / 输入态随行号正确转移或被显式清除（口径写死）。
   ⇒ **未取读数**：本仓无行实例复用（见归档章「判据 1 的本仓形态」），开工前须先把「状态」口径定死
   （`hovered_row_index` / `selected_path` 按行号存 ⇒ 换模型时是否跟着平移），否则断言无对象。
4. **与 M25 的接口**：脏集回灌时**只重灌可视区间**（`sync_view_data_for` 与 D1 区间取交集），
   非可视脏行走「按需取数」。**未开工**。
6. **三后端门控**：判据 1–5 在 tiny-skia / vello_cpu / wgpu 三个 feature 下同样成立
   （后端矩阵口径见 M8·G2 先例）。**本轮未跑矩阵** ⇒ 保持 `[ ]`，不得引用为已覆盖。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做数据流式增量加载（`documents/zh/background_task.md` 已覆盖）；不做多级表头分组树；
**不做 `mark_dirty` 之外的响应式模型通知**（M25 边界）；**不改布局层的 `wrap_content` 估算**（D4 缺口 1 据此登记，
改动面涉及全部 `wrap_content` 用户，须另立条目）。

---

## M32 · 通用手势识别层（P1）——待开工

> **触发来源**：QML `TapHandler` / `PinchHandler` / `DragHandler` 等手势家族（盘点 P1 档）。
> **一句话目标**：把双指缩放/旋转、长按、滑动方向识别做成**通用识别器 + 多手势仲裁**，
> 而不是每个组件各写一套私有判定。
> **优先级依据**：P1 —— 移动端体验的直接缺口，且不触核心渲染路径。
>
> **现状核实（2026-11-10）**：无 `pinch` / `rotate` / `long-press` / 通用 swipe 方向语义；**已有**
> 触摸事件链路（基线「触摸接通」）、`SwipeLayout` 内的**私有**滑动判定（M10 交付）、
> `Slider` / `ScrollView` 各自私有拖动、`MouseArea` 的按下/移动/拖拽 + `draggable` / `drop-target`
> （M15）⇒ 净新增是「**识别器 + 互斥仲裁**」，**不是从零接触摸**。

- [ ] **H1 识别器**：新建 `huiyu-gui-core/src/input/gesture.rs`：`Tap{count}` / `DoubleTap` /
  `LongPress{duration}` / `Pan{axis}` / `Swipe{direction}` / `Pinch{scale, rotation}` / `Rotate`，
  纯几何 + 时间状态机，**不持视图锁**（锁序铁律）。
- [ ] **H2 事件接入**：新增 `EventType` 变体 ⇒ **必须同步** `event/event.rs:224` 的 `from_str`、
  派发/冒泡链、`is_high_frequency` 三处（历史教训：漏 `from_str` ⇒ DSL 写 `on-pinch:` 静默不响）。
- [ ] **H3 分档归属**：`Pan` / `Pinch` 归**高频**（走 M23 两级合并通道，不回灌数据）；
  `LongPress` / `Tap` 归低频 ⇒ 直接复用 M25·B4 的三档判据，不另立门。
- [ ] **H4 互斥仲裁表**：同一触点在手势识别期间的事件归属规则**定死成表** ——
  长按触发后不再发 tap；Pan 移动超阈值则取消 LongPress；`Pan` 与 `ScrollView` 滚动竞争按轴向归属；
  两指→一指降级为 Pan。此表是本条的正确性来源，先写文档再写实现。
- [ ] **H5 DSL**：`on-tap` / `on-double-tap` / `on-long-press` / `on-swipe` / `on-pinch` +
  `gesture-enabled` / `gesture-threshold`（进 `UNIVERSAL_ATTRS`，同 `draggable` 先例）。
- [ ] **H6 既有私有实现的迁移策略**：**不做大爆炸替换** —— `SwipeLayout` / `Slider` / `ScrollView`
  保持现状，只有新组件用识别器；迁移列为常设入口（一次性替换会把已验收的手感全部打回）。
- [ ] **五处同步**：H2/H3/H5 ⇒ `EventType` 表 + `UNIVERSAL_ATTRS` + ④⑤；H1/H4/H6 纯内部。

**验收判据**

1. 双指缩放：给定两指距离序列 ⇒ `scale` 单调正确、抬起后不残留、"两指→一指"降级为 Pan。
2. LongPress 与 Pan 竞争：按下后移动超阈值 ⇒ **不出** long-press；静止超时长 ⇒ 出且**只出一次**。
3. 高频分档：Pinch/Pan 期间**不回灌数据**（与 M25 判据 6 同族交叉测试）。
4. **事件表一致性**：新增的每个 `EventType` 在 `from_str` / 冒泡链 / 高频判据三处都登记
   （测试遍历枚举全变体断言，专防"漏一个 match 臂"）。
5. 无头可测：识别器纯函数化 —— 喂「坐标 + 时间戳序列」即可断言，不依赖真机。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做学习式手势识别；不做 >2 指复杂姿态；不做 OS 原生拖出（M15 维持不做）；
**不做 `preventDefault` 类阻断语义**（M24 已定案，本条只做归属仲裁）。

---

## M33 · 键盘导航、声明式动作与无障碍最小集（P1）——进行中（K1-K4 已交付，判据 5 登记不做）

> **触发来源**：QML `Tab` 焦点链 / `Shortcut` + `Action`、Qt 的无障碍桥接（盘点 P1 档）。
> **一句话目标**：Tab 键焦点链 + 可复用的 Action/Shortcut 声明 + 屏幕阅读器**最小语义数据面**。
> **优先级依据**：P1 —— 桌面可用性硬缺口（键盘完全走不通），且无障碍是合规前置。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-14）/
> K1 焦点链 · K2 模态焦点域 · K3 声明式 Action · K4 无障碍数据面的落地明细（含 29 项无头单测分布）/
> 五处同步 ③④⑤ 实测 / 判据 1-4 / 偏差登记五条已全部移入 →
> **[RoadmapFinished · M33 已交付部分](RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1已交付部分k1-k42026-11-14)**。
> 本段只留判据 5（**2026-11-20 结清为登记不做**，非拆期挂账）与 `[~]` 真机待验项。

**验收判据**（1-4 已交付并归档，见上指针）

5. ⬜ **键盘可达性回归**：**结清为登记不做**（2026-11-20 拍板）——原文写「依赖 `test_driver` 脚本化按键门面（M37·W4）
   ⇒ 保持 `[ ]`、拆期」，而 **M37 已整体明确不做** ⇒ 该执行手段永不实现，本条不再以「拆期待补」挂账（挂着等于永久欠一笔不可能还的账）。
   **代偿取证（已实有，不谎称为判据 5 的完整形态）**：K1-K4 无头单测 29 项（焦点链 / 模态焦点域 / Action 快捷键 /
   a11y 数据面）+ M90 桌面腿用 `scripts/hy_gui_probe.ps1` 的 `key` / `pkey` 真按键走查读数（键盘输入拦截项）。
   ⇒ **缺的部分**：全示例页的脚本化按键序列 + 无头断言基线。要恢复本判据须先重开 M37·W4 `test_driver` 门面。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做完整平台无障碍桥接（UIA/AX/ATK）；不做焦点动画与焦点管理可视化编辑；不做方向键网格导航
（Table/Tree 已有局部行为，通用化列后项）；不做 `test_driver` 门面本体（**原拟归 M37·W4；M37 已于 2026-11-20 明确不做
⇒ 全仓不做**，判据 5 已据此结清）。

---

## M34 · 样式与视觉能力补齐（P2）——待开工

> **触发来源**：QML `Style` / 样式块、`ShaderEffect`（对照后排除）、Qt Quick 粒子（盘点 P2 档）。
> **一句话目标**：选择器式样式块 + 跟随系统深浅色 + 效果层（模糊 / 发光 / 遮罩）+ 粒子。
> **优先级依据**：P2 —— 价值在"少写重复属性"与"观感"，不解锁能力面；其中 T4 效果层受三后端代价
> 差异制约，**必须先过成本闸门再动手**。
>
> **现状核实（2026-11-10）**：`theme.rs` 已有 `register_theme` / `get_registered_theme`（`:475` / `:480`）
> 与 DSL `Theme { ... }` 块声明（`:583` 注册路径）⇒ **主题底座已有，缺「选择器命中」与「系统外观跟随」**；
> `prefers-color-scheme` / `system_theme` 零命中；代码里的 `blur` 全是 focus-blur（与视觉模糊无关）；
> 粒子 / shader 零命中。

- [ ] **T1 样式块选择器**：`Style { selector: "Button.primary" background-color: ... }`，
  支持 **tag / `.class` / `#id` / 后代** 四类（**只做这四类**）；组件侧新增 `class` 属性（`UNIVERSAL_ATTRS`）。
- [ ] **T2 层叠与优先级定死**：`inline 属性 > #id > .class > tag > theme`；冲突时高优先级覆盖，
  同层后者胜。**这张表是 T1 的唯一正确性来源 ⇒ 先写文档再写实现**，否则样式命中不可推理。
- [ ] **T3 跟随系统深浅色**：core 只出一个 `system_color_scheme()` 抽象，四端各自实现
  （Win / mac 平台层查询 + 变更推送，web `matchMedia`，Android / iOS platform API）；主题切换后
  **已建视图**要重放（复用既有 theme 应用路径，**禁止重建 widget**）。
- [ ] **T4 效果层**：`backdrop-blur`（背景模糊）、`glow` / `outer-glow`、`alpha-mask`（alpha / 渐变遮罩）。
  **成本闸门（先做、不做完不许写实现）**：三后端各出一张「单件 800×600 模糊」帧耗时表；
  某后端超预算 ⇒ 该后端**降级为不实现 + 文档标注**（沿用 M19「桌面恒 tiny-skia 软路径、wgpu opt-in」
  的处置口径）。**禁止**为凑特性齐全在软渲染路径上硬做全帧模糊。
- [ ] **T5 粒子**：`Particle { texture: ... emitting: {{on}} rate: 40 life: 1.2 shape: "circle" }`
  ⇒ 走**离屏 + 一次性纹理**路径（离屏 key / 单 swapchain pass / 收集器时序等不变量见
  `documents/zh/scene3d.md`「渲染管线内部」节，**改动前必读**），**不逐粒子标脏**。
- [ ] **五处同步**：T1 的 `class` ⇒ `UNIVERSAL_ATTRS` + ④⑤；`Style` 新块 ⇒ catalog 登记 + designer
  A1 CST 无损；T5 新 tag ⇒ ①②③④⑤ 全适用。

**验收判据**

1. 选择器命中金标：≥ 20 例表（tag / class / id / 后代 × inline 覆盖 × 主题回退）逐例断言最终属性值。
2. 层叠表无歧义：同一属性被三个来源同时指定 ⇒ 结果与 T2 表一致（出现歧义即测试红）。
3. 系统切换联动：`set_system_scheme_mock(dark)` 喂参（仿既有 `should_sync_view` 测法）⇒ 已建视图
   属性重放且 **widget 实例数不变**。
4. T4 成本闸门表**进文档**，每个后端的「启用 / 降级」结论都有数字依据（**无数字不勾**）。
5. T5：粒子发射期间脏区仅覆盖粒子层矩形（不整页重绘），帧率不劣于同面积 Image 动画。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做 CSS 伪类 / 媒体查询 / 动画时间轴；**自定义 shader 登记不做**（`ShaderEffect`
与四端一致性 + 「零 C/FFI」现状冲突，量级远超本条）；RTL 归 M35。

---

## M35 · 文本能力补齐（P2）——进行中（P1/P2/P4 已交付，P3 RTL 拆期）

> **触发来源**：用户诉求（designer《框架改造与待确认能力.md》§2.3 记录的 emoji 不落地）+
> QML `FontLoader` / `Text.elide` / `horizontalAlignment` 与 RTL（盘点 P2 档）。
> **一句话目标**：字体回退链与内联图标、RTL/bidi、**通用**省略号与最大行数、对外文本测量 API。
> **优先级依据**：P2，但 §2.3 是**已知用户体验缺口** ⇒ 本批 P2 里建议最先开工。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-13）/
> P1 字体回退链与 run 切段 · P2 通用 `elide`+`max-lines` 六件接线 · P4 `measure_text` 门面的落地明细 /
> 判据 1-3 / 偏差登记三条已全部移入 →
> **[RoadmapFinished · M35 已交付部分](RoadmapFinished.md#m35--文本能力补齐p2已交付部分回退链省略号与测量-api2026-11-13)**。
> 本段只留 P3（阻塞拆期）、判据 4 与 `[~]` 四端取证项。

- [ ] **P3 RTL/bidi**：**本轮不做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：段落级镜像 + 文本 bidi 与「**零 C/FFI**」现状正面冲突（完整 Unicode bidi 须引 rustybinder/harfbuzz 量级依赖），须单独拍板另立条目；
  - **环境阻塞**：本机仅 **Windows**，判据 4「hit-test 与滚动边界正确」需 RTL 页面走查 + 四端取证**无法进行** ⇒ 不得在未取证下谎称支持；
  - 因此 `direction` 属性**本轮不进 `UNIVERSAL_ATTRS`**（避免登记无人消费的属性、触发⑭门禁）。
- [ ] **五处同步**：①② 工厂臂/LayoutType ⇒ P1/P2/P4 **不新增 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `UNIVERSAL_ATTRS` + `guess_kind` 已同步（`elide`/`max-lines`）；④ 文档 ⇒ `label.md`（elide/max-lines/measure_text/逗号回退）+ `button.md`/`tab.md`/`table.md`/`list.md`（elide/max-lines 属性行）；⑤ 演示页 ⇒ `ac/text_overflow`〔后续已折入全部组件 `ac/all_components` →「文本溢出 elide/测量」分类，独立页与 `launcher.ui` 入口已删〕（elide 三档 × max-lines + run 切段 + measure_text 读数）+ `launcher.ui` 入口。**P3 的五处同步随 P3 本体一并推迟**（本轮不做）。

**验收判据**（1-3 已交付并归档，见上指针）

4. ⬜ RTL（P3）：**本轮不做**——镜像后 hit-test 与滚动边界正确无法在 Windows-only 无 RTL 页面下取证 ⇒ 保持 `[ ]`、拆期见 P3 条目；`direction` 不进 `UNIVERSAL_ATTRS`。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做完整 Unicode bidi 算法与连字 shaping（需引入 rustybinder / harfbuzz 量级依赖，
与「零 C/FFI」冲突，须单独拍板另立条目）；不做富文本编辑能力增强；不做字形缓存重构（M12 已收口）。

---

## M36 · 应用级能力补齐（P3）——进行中（N1/N2/N4 已交付，N3 阻塞待排期）

> **触发来源**：Qt `Translations` / `Qt Settings` / `SystemTrayIcon` / 命令行与单实例（盘点 P3 档）。
> **一句话目标**：i18n + 设置持久化 + 系统托盘与 OS 通知 + 命令行参数与单实例。
> **优先级依据**：P3 —— 都是"发布才需要"的能力，不阻塞开发期体验；但 N1（i18n）与 M25 函数白名单
> 有耦合，**改动面小可搭车**。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-13）/
> N1 i18n · N2 `Settings` 持久化 · N4 argv 与单实例的落地明细 / 五处同步实测 / 判据 1、2、4 /
> 偏差登记五条已全部移入 →
> **[RoadmapFinished · M36 已交付部分](RoadmapFinished.md#m36--应用级能力补齐p3已交付部分i18nsettings-与单实例2026-11-13)**。
> 本段只留 N3（阻塞拆期）、判据 3 与 `[~]` 实机走查项。

- [ ] **N3 系统托盘 + OS 级通知**：**本轮未做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：托盘与 OS 通知均须**平台原生 API**（Win `Shell_NotifyIcon`/Toast、mac `NSStatusItem`/`UNUserNotificationCenter`、Android `NotificationManager` via JNI、web `Notification` 需用户授权），与「**零 C/FFI**」铁律正面冲突，须单独拍板（同「完整 Unicode shaping」那类需引入原生桥的前置）；
  - **环境阻塞**：本机仅 **Windows**，mac / Android / web 三端**无法取证** ⇒ 判据 3「四端各自可用/降级/不适用三态结论 + 各有取证」本轮**无法满足**，不得在未取证下谎称支持；
  - **拆为独立子里程碑**（后续拍板 + 具备各端实机后逐子推进）：N3-a 桌面托盘（Win 先行取证）、N3-b Win Toast 通知、N3-c mac 托盘 + 通知、N3-d Android 通知渠道（含权限流程）、N3-e web 通知（用户授权）。

**验收判据**（1、2、4 已交付并归档，见上指针）

3. ⬜ 托盘 / 通知（N3）：**本轮未做**——依赖铁律冲突（零 C-FFI）+ 环境阻塞（本机仅 Windows），四端「可用/降级/不适用」取证无法进行 ⇒ 保持 `[ ]`、拆期见 N3 条目。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做数据库 / SQL 接入（用户未选，且属独立能力域）；不做插件热加载；
不做多窗口工作区持久化；N3 的系统级前台焦点 API 与托盘/通知原生桥在拍板前不做（零 C-FFI）。

---

### 本批次建议开工顺序（依赖链，非排期）

1. **M25（进行中）收尾** → 表达式出口与脏集索引是 M26 / M27 / M31 的公共前置。
2. **M29 布局补齐** + **M35 文本**：都不动主结构、直接改善日常开发体验；M29 的 G0（`align`/`gravity`
   空头登记 + 防复发门禁）**已于 2026-11-10 插队交付**（连同 G1 主轴分布），G1c / G3 / **G1b**
   **已于 2026-11-11 交付** ⇒ 该档剩余顺序为
   **G2 换行 > G4 切页 > G6 `opacity` 接线 > G7 词法器放开 `|`**；
   **G1b 余项（⑤ 演示页 + 判据 1 实机重跑）建议与 G2 同批做**（两者都要一次 GUI 会话取证，
   且 G2 的换行金标本就要求同时钉住尺寸估算与实机读数）；G5 别名在定档前不入队（见该条）。
   **2026-11-16 状态**：G2 / G4 / G7 与 G1b 余项已于 2026-11-13 全部交付归档 ⇒ 当时本档只剩 **G5**（定档前不入队）
   与 **G6** `opacity`；M26 / M33 / M35 / M36 / M39 / M41 / M42 / M43 亦已各自点名交付，交付正文一律见各章「交付记录归档」指针。
   **2026-11-20 收盘（不改写上面原文）**：**G5 已拍板不做、G6 `opacity` 已交付** ⇒ M29 十档全清、**整章关闭并归档**，
   本条队列就此只剩 **M35 文本**的 P3 RTL 拆期余面；M29 的交付明细与三条如实边界见
   [RoadmapFinished · M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)。
3. **M31 虚拟化基座**：与 M25·B4 强耦合（脏集 × 可视区间交集），越晚做两边接口改动越大。
   **2026-11-21 状态（不改写上面原文）**：**D1-D5 已全部交付**（基座 / List / Tree / `GridView` / 排序过滤代理接线），
   本档只剩 **判据 4**（M25 脏集 × 可视区间交集，即上面那句耦合点）、判据 3·6 与性能对照演示页
   ⇒ 队列里 M31 的剩余优先级由「整章待开工」降为「只剩与 M25 收尾绑定的那一档」。
4. **M26 states / M27 Loader**：依赖 M25 求值器；M27 的卸载路径依赖 M25·B1 三张表的成对失效点。
   （**M27 已于 2026-11-20 点名交付**⇒ 本档只剩 M26 的实机走查余面。）
5. **M32 手势 + M33 键盘/无障碍**：同一族「输入」，建议连续做。
   （原文此处的「M33 判据 5 需 M37·W4 门面 ⇒ **W4 提前半档**」已作废：**M37 于 2026-11-20 整体明确不做**，
   判据 5 随之结清为登记不做 ⇒ 本档不再有任何前置依赖。）
6. **M34 样式与视觉**：T4 前先出成本闸门表（无数字不实现）。
7. **M36（P3）**：发布期需求。
   （原与之并列的 **M37 已于 2026-11-20 明确不做**，整章作废归档，不再列队。）
8. ~~**M28**：含**待拍板项**（须显式重开 M22 边界），在拍板前不进入开工队列。~~
   **M28 已于 2026-11-20 由用户拍板「不做」**⇒ 本条整章作废归档，不再列队（前置拍板项随本体消失，
   M22 的「不做」边界无需重开，重新成为全仓定案）。
   （**M30 anchors 已于 2026-11-20 明确不做**，连同 A0/A0b 两个前置拍板项一并删除，不再列队；
   原与本条并列的 **M37·W3 命名空间前缀**亦随 M37 作废，回到 M22 定案「全仓不做」。）

---

## M40 · 常驻层按窗口实例化（rail per-window）（P2）——待拍板

> **触发来源**：用户诉求（2026-11-15 把常驻层多窗缺陷分 A/B 两档推进；A 档「窗口级显示门控 + resize
> 串扰修复」已交付，提交 `dbb13c6`，**B 档即本条**——A 档注释里登记的那笔欠账）。
> **一句话目标**：把常驻 rail 从**进程单例**改为**每窗一份实例**，让「两个都显示 rail 的窗口各有各的
> 几何与高亮」成立；A 档遗留的「后 resize 者改写共享 rail」随之消失。
> **优先级依据**：定 **P2 而非 P1** —— A 档已掐断「不显示 rail 的窗污染别人」这条通道，剩余缺陷只在
> 「多窗同时显示 rail 且尺寸不同」这一形态出现；designer / example 当前均为单主窗，无痛点上报。
> 本条是**结构性改动**（实例表 + 生命周期），不是补门控，不得在其他里程碑里顺带做。
>
> **前置拍板（未确认不得开工）**：见 **W5** 三条语义 —— 尤其「多窗高亮各自独立」与「每窗一份 rail 视图
> 实例」两条是**对外语义变更**，先定死再动手（两套语义互相覆盖会表现为静默错乱，比缺功能更糟）。
>
> **现状核实（2026-11-15，A 档交付后，四条不读必做重复或撞名）**
> - 实例表**没有窗口维**：`PersistentLayer { view_id, ui_name, anchor }`（`persistent_layer.rs:237`）、
>   `PERSISTENT: Lazy<RwLock<Vec<PersistentLayer>>>`（`:251`）；`ensure_persistent_layer` 的幂等判重集合
>   取全局 `currents()` 的 `ui_name`（`widget_factory.rs:3655`）⇒ 同名 rail 全进程只建**一条**，
>   这正是串扰的物理来源（一条 rail 只可能有一份几何）。
> - **不需要新注册机制**：rail 视图本就每次经 `register_view_with_box("persistent_rail", ui_name, …)`
>   （`:3674`）拿一个**新** `ViewId` ⇒ 按窗建多份只是「少去重一次」，`ViewInfo` / widget_registry 天然隔离。
> - **几何层零改动**：`resolved_rect`（`persistent_layer.rs:497`）与 `content_area`（`:463`）都是吃
>   `win_w/win_h` 的纯函数 ⇒ 只欠「按窗把各自的尺寸喂进去」，数学不必重写。
> - **参数穿透 A 档已完成**：`window: Option<u64>` 已贯到全部六个入口 —— `ensure_persistent_layer`
>   （`:3638`）/ `build_view_content_with_persistent_inset`（`:3702`）/ `relayout_persistent_layers`（`:3733`）/
>   `render_persistent_tree_sync`（`:3812`）/ `event_recipient_ids_for`（`:3556`）/ `blocking_overlay_hit_for`
>   （`:3570`）/ `sync_persistent_active_for`（`:3798`）⇒ **本条不再新增任何参数穿透**，只换「集合从哪来」。
> - rail 自身 `ViewInfo` 的 `window_width/height` 存的是**条带矩形**尺寸（构建时用 `rw/rh` 去 locate，
>   `:3672`），**不是整窗尺寸** ⇒ 想按窗重算几何必须在实例上另存整窗 w/h，不能反读 rail 的注册表项。
> - **守卫与回收两处会破**：`is_persistent(view_id)`（`persistent_layer.rs:334`）被导航/注销两处守卫使用
>   （`widget_factory.rs:5522`、`:5708`）；`destroy_window`（`app.rs:1099`）现在只清窗口级策略、**不销毁
>   rail 视图**——单例时代这是正确的，按窗后就变成每开一窗泄漏一份 rail。

- [ ] **W1 实例表加窗口维（字段化，不分表）**：`PersistentLayer` 增 `window: u64` + `win_w: f32` + `win_h: f32`；
  `PERSISTENT` **保持 `Vec`**，读取统一走新增过滤入口 `built_for(window: Option<u64>) -> Vec<PersistentLayer>`
  （`None` ⇒ 全部，供热重载 / 无头 / 诊断）。**明确不采** `HashMap<u64, Vec<PersistentLayer>>`：那样要为
  `is_persistent(view_id)` 与「按 rail_id 反查所属窗」另养一张索引表，两处写入点迟早漂移（本项目最典型的
  静默错乱形态就是「两张表只改了一张」，见 `re_anchor` / `set_strip` 必须同改两表的先例，`persistent_layer.rs:380`）。
- [ ] **W2 构建判重按窗**：`ensure_persistent_layer` 的 `built` 集合改为 `built_for(window)` 的 `ui_name` ⇒
  每窗各建一份 rail（独立 `ViewId` / 独立运行期态）；落位几何一律用**本窗** `win_w/win_h` 并写回实例。
- [ ] **W3 五个读取入口换集合来源**：渲染叠加（`widget_factory.rs:3817`）、事件收件（`persistent_layer.rs:589`
  `event_recipient_ids`）、拦截命中（`:573` `blocking_overlay_hit` 的 `win_w/win_h` 改取该窗实例存储值）、
  高亮同步（`:3782`）、rail 重排循环（`widget_factory.rs:3744` 与 `app.rs:1996`）全部只遍历 `built_for(window)`。
  **A 档的显示门控一律保留**：两者语义不同 —— 门控管「该不该显示」，本档管「显示的是哪一份」。去掉任一侧
  都会把已修好的缺陷重新打开。
- [ ] **W4 生命周期**：`destroy_window` 在**投递 `UserEvent::DestroyWindow` 之前**、且不持 windows 锁的上下文里
  调 `teardown_persistent_layers_for_window(window_id)`：take 该窗条目 → 逐个 `unregister_view`。顺序必须是
  「先摘表再注销」，与 `clear_persistent_layers`（`widget_factory.rs:3477`）同法——否则 `is_persistent` 守卫会把
  销毁静默跳过（泄漏）。热重载路径的 `clear_persistent_layers` 保持清**全部**窗口。
- [ ] **W5 语义定案（三条，未拍板不得开工）**：
  ① 多窗 rail 的 `:active` 高亮**各自独立**（每窗 rail 只反映本窗内容页）。A 档 `sync_persistent_active_for`
  已按发起窗走，B 档后天然成立；若产品要「全局同步高亮」须另加跨窗广播，**默认不做**。
  ② 接受**每窗一份 rail View 实例**的状态复制：rail 页内 hover / 动画 / 字段态不再跨窗一致
  （designer 的 `ui/rail` 与 example 的 rail 页均无运行期字段态 ⇒ 现网零观感差异）。
  ③ DSL 仍**不暴露**窗口维（沿用 A 档 4 个 Rust 门面），不在本档开 `persistent-layer` 声明语法。
- [ ] **W6 多窗验证载体（判据 4 的前置）**：`huiyu-gui-example` 增一条「第二窗也显示 rail」的路径（经
  `navigate_to_view` 另开新窗 + `retain_persistent_on_window` 登记），并把 `scripts/verify_rail_overlay.ps1`
  扩出多窗分支：拖 A 窗改尺寸 → 采 B 窗 rail 条带像素，断言**不变位**（这是本档唯一能被像素证实的判据）。

**验收判据**

1. 单测：同 `ui_name` 在两窗 ⇒ 两条不同 `view_id`、各自 `win_w/win_h`；对 A 窗做 `resolved_rect` 重排后
   B 窗条目几何**逐字段不变**（串扰终判）。
2. 单测：`teardown_persistent_layers_for_window(A)` ⇒ A 的条目从实例表消失、B 的保留且
   `is_persistent(b_rail_id)` 仍为真（守卫不被误伤）。
3. 单测：单窗（`window` 恒同一 id）时集合与 A 档逐条一致 ⇒ **零回归**；`built_for(None)` 返回全部 ⇒
   热重载 / 无头路径不破（沿用 A 档 `RETENTION_TEST_LOCK` 那套串行 + 钉基准手法防并行 flaky）。
4. `cargo test -p huiyu-gui-core --lib` 全绿 + `cargo build -p huiyu-gui-example -p huiyu-gui-designer`；
   `scripts/verify_rail_overlay.ps1` **单窗分支仍 PASS**（不许为了多窗改动把 overlay 合成次序换掉）。
- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：不做「每窗不同 rail 内容」（同 `ui_name` 同一份 DSL，只允许几何 / 高亮差异）；不做 rail
跨窗共享状态与同步高亮；不把常驻层重构为 `AppShell` / 嵌入式容器（那是另一桩结构性立项，与本条并列、
勿合并）；不动 M18 已归档的自由停靠 / 覆盖式语义；M15·C3 的拖把手改锚与厚度（`re_anchor`/`set_strip`）本档
仍按**当前窗**作用，不做「一次拖改全部窗」的多窗版。

**成本与风险**：改动集中在 `persistent_layer.rs`（结构 + 1 个过滤 API）与 `widget_factory.rs`（5 个入口的集合
来源）+ `app.rs`（destroy 一处回收；resize / nav 两处 A 档已就位）。风险最大两点：**W4 的销毁时机**（持错锁
⇒ ABBA，顺序反了 ⇒ rail 视图泄漏）与**实例数随窗口数线性增长**（`VIEW_REGISTRY` 条目、每窗首帧多一次整树
构建）——后者须靠判据 4 的 `HYGUI_PERF` 帧时无长尾来兜。

---

## M41 · 运行期态自述钩子（整树重建不丢态）（P1）——已完成（R1 已交付 2026-11-15，余 R2/R3 待迁评估）

> **触发来源**：用户报障（2026-11-14 designer 统计分析页 7 个子标签 `active-group: "stattab"`：点「危急值统计」后
> 内容页切过去了、高亮仍停在「工作量统计」）。根因不止 active-group 一处，而是**整个缺陷族**的冰山一角。
> **一句话目标**：把「整树重建不丢运行期态」从工厂里**逐组件手写快照对**改为**组件自述 + 一条通用递归**，
> 使新增有状态组件 / 容器时工厂零改动、覆盖面不再漂移。
> **优先级依据**：定 **P1** —— 这不是缺功能而是**静默缺陷族**：任何走到 `build_widgets_for_view_sync` 的属性变更
> （点选回调里改一处 `hidden:` 即触发）都会把 Splitter 折叠 / Collapse 展开 / DatePicker 选值 / Table 排序勾选 /
> Tab 选中页 / Input 光标 / Button `:clicked` 全部弹回初值，无告警、无 panic，只能靠肉眼走查发现。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-14 六条，含 `Video` 同名 inherent 对的撞名核实）/
> R1 三钩子与一条通用递归 · R1a 七件接入 · R1b 六容器覆写 · R1c 文档的落地明细 / 判据 1-4
> （含 872 passed 的当轮数字）已全部移入 →
> **[RoadmapFinished · M41 已交付部分](RoadmapFinished.md#m41--运行期态自述钩子整树重建不丢态p1已交付部分r1-三钩子与七件六容器2026-11-15)**。
> 本段只留 R2 / R3 与 `[~]` 实机像素基线项。

- [ ] **R2 同类缺口待迁**：`TextArea`（`cursor` / `selection_start|end` / `cursor_visible`）、`Code`（`cursor_line` /
  `cursor_col`）、`RichEditor`（同族）—— 现均未覆写钩子，改造前后都不搬。迁前须逐件核实**是否真有绑定通道**
  （`usize` 在宏白名单内，`pub cursor: usize` 可能被生成了 `set_attr("cursor")` 臂 ⇒ 有通道者按铁律**不认领**）。
- [ ] **R3 手写对收敛评估**：`active-group`（跨件组态，记 `(group, active-value)` 而非 widget id，逐件自述会在同组
  成员间互相清零）与 Tab 数据驱动页（载荷是 `Vec<TabDynamicPage>` 且必须**先于**选中索引回注）**定案不迁**；
  `Video` 的同名 inherent 对、Tree / Select / SpeedDial / 滚动偏移 / Splitter 比例五对是否迁，待有实际痛点再评估
  （现都工作正常，为统一而统一只会新增回归面）。

**验收判据**（1-4 已交付并归档，见上指针）


- **R1 族真机项已销项（2026-11-20 桌面腿首轮）**：rail 基线像素 `#6f9bd8` 与 overlay 三条路径对照读数已归档 → [**M90 · 真机测评——桌面腿第一批销项（2026-11-20）**](RoadmapFinished.md#m90--真机测评桌面腿第一批销项2026-11-20)。

**边界与不做**：不做「运行期态持久化到 settings」（跨会话是另一回事）；不认领指针瞬态（`is_pressed` / `is_hovered`）
与 Overlay 派生态（DatePicker `is_expanded` 只把标志置上会画出「看得见但点不动」的面板）；不给 `expand-all` 下
「折叠掉所有分支」这种边界加额外载荷位（会让**所有**树表都交载荷，代价不均衡，已作已知边界写进文档）；
**不新增 DSL 属性 / 事件 / tag** ⇒ 五处同步只动 ④（`ReadMe.md` §11.10），无 catalog / 工厂臂 / 演示页改动；
端到端不挂工厂级测（`build_widgets_for_view_sync` 需全局 view registry 夹具），由注册层契约测 + 实机闸门承担。

---

## M42 · 集合回灌节流改「惰性 opt-in」（P1）——已完成（2026-11-15 交付 T1–T4，余实机走查）

> **触发来源**：用户报障 + 定性结论（业务侧分页/统计类视图：回调里 `self.rows = 新切片` 改了模型，
> 表格却永远停在视图注册那次全量同步灌入的内容——「换页码高亮会动、行数据不变」）。
> **一句话目标**：把「忘登记脏字段 ⇒ 静默陈旧」从宏视图的**默认结局**里移除，同时不给未采用
> 节流的视图增加任何每轮成本。
> **优先级依据**：P1 静默缺陷族。响应式一致性本该由框架保证「模型改了就回灌」；让每个业务视图
> 为一句话的切片手动登记脏字段既易漏（用户侧 9 个分页视图此前全漏）又反直觉。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-15 四条，含「本仓 `mark_dirty` 零调用」的取证）/
> T1 惰性开关 · T2 只由集合字段打开 · T3 文档四处同步 · T4 宏生成物单测 / 判据 1-4
> （含 core 872、example 85 的当轮数字）已全部移入 →
> **[RoadmapFinished · M42 已交付部分](RoadmapFinished.md#m42--集合回灌节流改惰性-opt-inp1已交付部分t1-t42026-11-15)**。
> 本段只留实机走查项的出处指针（正文已归集至 M90 桌面腿）与「边界与不做」。

**验收判据**（1-4 已交付并归档，见上指针）

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：
- **不做集合自动 diff**（M25·B4 定案不动）：逐元素比较与被它替代的「整表 clone + 重建缓存」同量级，
  属「为省成本引入更高成本」；真正的响应式属性系统 / property change 通知是另一量级改造（M25 边界）。
  ⇒ 本里程碑只修「默认形态（①）」，不把「②自动 diff」混进来。
- 不改三档语义、不改高频档表（`is_high_frequency` / `needs_data_sync` 一字未动）；不改
  `HYGUI_SYNC_STRICT` 对照口径。
- 不回收本仓分页演示里的 `request_data_sync`（它现在是冗余保险，删了会让该页失去唯一手动兜底，
  且属示例侧而非框架侧）。

---

## M43 · Dropdown 下拉菜单（P2）——进行中

> **触发来源**：用户诉求（2026-11-16「仿照 Element UI Dropdown 新增独立下拉菜单组件」）。
> **一句话目标**：新增 `Dropdown` 组件——一个触发元素 + 一个浮层菜单面板，菜单项点击后派发 `@command`
> 事件并携带该项的 `command` 标识值，供业务侧按值分发动作。
> **优先级依据**：定 **P2** —— 现有 `Select` / `ContextMenu` / `SpeedDial` 各覆盖一档，但缺一个**通用的
> 「触发器 + 命令菜单」**组件；业务侧想让按钮点击后弹出「操作列表」并拿到被点击项的 command 值，
> 目前只能借 ContextMenu 绕路（需声明在 Window 根部 + 手动坐标传递）。
>
> **交付记录归档（2026-11-16 一期主体已落地）**：立项原文（一期边界 / 与四个组件的分工 / 现状核实五条）、
> **D1-D7 交付实况表**（逐项给源码锚点）、**判据 1-8 实测状态**、**偏差登记七条**、源码锚点段已全部移入 →
> **[RoadmapFinished · M43 已交付部分](RoadmapFinished.md#m43--dropdown-下拉菜单p2已交付部分d1-d7-一期2026-11-16)**。
> 当轮取证：`cargo test -p huiyu-gui-core --lib` **903 passed / 0 failed / 3 ignored**（dropdown 相关 17 测：`dropdown.rs` 16 条 + `widget_trait.rs::hide_drawer_purges_child_dropdown`）。
>
> **余项批次已核销（2026-11-18）**：**X1 贴屏翻转/夹取、X2 面板限高与滚动（绘制高==命中高）、X3 `separator` 定名、
> X4 触发器 `icon` 口径（⚠ 病历前提证伪，只做了口径统一）、X5 文档按实签改写**，外加本轮**新发现的 X9**
> （鼠标移动路径上**完全没有** Dropdown 臂 ⇒ 面板项恒不高亮、`trigger: "hover"` 永不展开）全部闭环，并顺手核销一处
> master 既有门禁红（`DatePicker.icon` / `icon-size` 工厂未读）。逐条源码锚点、门禁名、**返工记录**与
> 「X4 病历为何不成立」的取证 →
> **[RoadmapFinished · M43「余项核销（2026-11-18）」章](RoadmapFinished.md#余项核销2026-11-18)**。
> 该批次取证：`cargo test -p huiyu-gui-core --lib` **990 passed / 0 failed / 4 ignored**（`--lib dropdown` 名单 32 测全绿）。
>
> **X6 与 X11 两条 `[x]` 已于 2026-11-20 归档巡检移出**（`@command` 派发链四条腿的常驻门禁；ScrollView 滚动
> 不收起内嵌 `Dropdown` 面板的病例修复与 `dropdown.md` / `scrollview.md` 两处文档纠误）→
> **[RoadmapFinished · M43 余项批次 X6 与 X11](RoadmapFinished.md#m43--dropdown-下拉菜单p2已交付部分余项批次-x6-与-x112026-11-18-交付)**。
>
> **本段只留未完成 `[ ]` 项与 `[~]` 真机待验项**——下列每条在归档章都有对应的源码级依据，不得当作「已按立项交付」。

- [ ] **X7 演示页形态待定**：立项要求独立演示页 `ac/dropdown` + `launcher.ui` 入口，实交付为
  `all_components` 页的**分区 fragment**（`assets/ui/ac/dropdown.ui` + `src/view/all_components.rs`）。
  是否升格为独立 view **由用户定**；现有分区已可手测，且已有常驻门禁
  `example_dropdown_page_matches_factory_semantics` 钉住它与工厂口径一致。
- [ ] **X8 `command` 借用 `ContextMenuItem.shortcut` 字段（技术债）**：`item.shortcut = Some(command)`
  （`widget_trait.rs:18456`）点击时再取回。一期可用，但与 ContextMenu 的「行尾快捷键提示」共字段
  ⇒ 若日后 Dropdown 要显示 shortcut、或 ContextMenu 要按 command 派发，两处互相覆盖。
  独立数据字段（`ContextMenuItem::command` 或 Dropdown 自有项类型）为正解，待排期。
- [ ] **X10 catalog 两处按名判定的盲区（余项批次取证时发现，未动）**：
  ① 门禁 `every_catalog_attr_is_consumed` 是对工厂源码的**纯文本搜索** `FACTORY_SRC.contains("\"attr\"")`
  （`catalog.rs:1165-1189`）⇒ `icon` 这类通用属性名只要在**任何**工厂臂出现过就算「已消费」，
  真正没读的 `DatePicker.icon` 抓不到（本轮是靠专有名 `icon-size` 才暴露）。
  ② `guess_kind` 按属性名全局判类，`separator` 被归为 `AttrKind::Url`（沿 Breadcrumb 的用法），
  而 `DropdownItem` / `MenuItem` 的 `separator` 是 **bool** ⇒ 设计器侧属性分类会给出错的编辑器。
  正解是「按 `(tag, attr)` 二元组判定 + 逐 tag 的 kind 表」，改动面波及设计器，待排期。
- [ ] **X12（观察项，本轮只登记、未修未实测）Tab 页没有浮层冒泡通道**：`grep` 取证 ——
  `take_pending_overlay()` 的 7 个调用站点**全部**是 ScrollView；`tab.rs` 里 `dropdown::Dropdown` 零命中、
  `InnerSelectOverlayReq` 零命中，页内件的 Select 臂只做失焦/悬停清理。⇒ 把 `Dropdown`（以及 Select / DatePicker
  等浮层类件）**直接写在 `TabPage` 里**（不套 ScrollView）时，容器侧无 Overlay 注册/注销通道可走。
  现有示例与业务页一律 `TabPage { ScrollView { … } }`，故该形态是否真的不可用**未实测**（需一条端到端用例定生死：
  是直接不可点、还是被注册表 `find_expanded_dropdown` 兜底臂接住）。修法与 ScrollView 同构（`pending_overlay` +
  宿主代标脏 + 滚动/切页收起），改动面在 Tab 的事件转发链，待排期。

**验收判据**（判据 1-8 的逐条实测状态已归档，见上指针）

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：
- **不做级联子菜单**（M43 一期）：`DropdownItem` 内嵌套 `DropdownItem` 子节点的级联展开
  留给后续里程碑（ContextMenu 已有级联能力，但 Dropdown 的锚定方位与级联方向组合更复杂，
  一期不背这个复杂度）。
- **不做自定义触发器插槽**：触发器一期固定为 Button 外观（`label` + `icon`），不支持
  「任意子件作为触发器」（需要 `default` slot 机制，**原属 M28 自定义组件契约范畴 ⇒ M28 已于
  2026-11-20 明确不做，该范畴永不实现**，本条边界就此转为长期定案）。
- **不做 Checkbox / Radio 菜单项**：`MenuItemType` 已有变体但 Dropdown 一期不消费，
  待有实际业务场景再接入。
- **不做动画过渡**：面板展开/收起为即时显隐，不接 M26 的 `VisualState` / `ImplicitAnimation`
  （一期先保证功能正确，动画体验后续优化）。
- 五处同步 ⑤ 演示页不挂截图基线（Dropdown 无固定像素锚点判据，靠功能走查）。

---

## advice 驱动批次（外部 ecg-mis 台账 · M44–M69）——进行中（第二批已交付 + 真机走查已取证 + §31 衍生两缺口已修，余编号补齐与业务侧回退收尾）

**触发来源**：外部业务仓 `ecg-mis` 还原原型时登记的框架缺口台账 `advice.md`（维护规则第 2 条的「用户诉求」），
**非本仓自发立项**。源码注释里的 `Mxx·Hx（advice §N）` 即该批次编号，**与本文件自有编号至少在 M34 与 M43 两处重号**
（本文件 M34 = 样式与视觉能力补齐、M43 = Dropdown；注释 `M34·H1–H5` = 浮层宿主 HostScope、`M43·H3` = advice §6），
且 **H 号自身也重号**（`M34·H3` 孤儿浮层自愈 vs `M43·H3` Tab click）⇒ 引用时**以 `advice §N` 为唯一可靠键**。

该批次自 M44 起从未登记进本 Roadmap，**2026-11-17 按维护规则第 1/4 条补录**：编号映射（22 条，含 1 条属外部仓）、
逐条框架落点、本轮新实现两条（M66·H26 浮层位置词表 / M67·H27 窗级模态）的落地明细、门禁测试名与回归读数
已整章移入 **RoadmapFinished.md 末章《advice 驱动批次 M44–M67（外部 ecg-mis 台账）——已交付部分（2026-11-17 补录）》**；
取证、建议原文与业务侧绕过回退动作在外部仓 `ecg-mis/advice-finished.md`（§1~§33 已全部归档）。

**已完成（`[x]` 正文已移出本文件，此处只留索引 · 2026-11-20 归档巡检）**

- 第二批 12 条闭环小结与回归读数、顺带修掉的 `asset_image` 竞态；M67·H27 窗级模态（31 项）、
  M66·H26 浮层位置（28 项）、§31 业务四档 + 消息中心功能档三条真机走查结论；§31 衍生两条
  （M68·H28 动态建窗入队未唤醒、M69·H29 整树重建冲掉命令式灌数）的落地明细与门禁 →
  **[RoadmapFinished · advice 驱动批次补充](RoadmapFinished.md#advice-驱动批次补充外部-ecg-mis-台账-m44m69已交付部分第二批小结三条真机走查与-31-衍生两条2026-11-17-交付)**；
  逐条完整读数另见同文件
  [真机端到端走查读数](RoadmapFinished.md#真机端到端走查读数2026-11-17windows-桌面--200-dpi)。
  下面三个小节只留**未覆盖面**（`[~]`）与**未完成项**（`[ ]` / `[~]`）。

**待实机确认（本轮走查未覆盖的通道，别当作已验）**

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**未完成项**

- [~] **编号补齐**（2026-11-17 第二轮对账，**扫全三仓** huiyu-gui / ecg-mis / huiyu-db-mapper）：
  已取证两条 —— **`M47·H7 = advice §11`**（`application.md §10` 正文标号 ↔ 台账 §11 的 ✅ 块反向指回该章）、
  **`M61·H21 = advice §10` 的 DML 行数问**（先前判「查无」是因为只扫了框架仓；标记在业务仓 6 处注释，
  落点 huiyu-db-mapper ⇒ **属排除范围**，本仓无交付物）。映射表已补登入归档。
  **仍查无：`M46`（H6）/ `M64`（H24）** —— 三仓 `.rs/.md/.ui/.toml/.ps1/.py` 全量扫描仍零标记
  ⇒ 保持待补，**不臆造映射、也不补齐成看起来连续**（需台账历史版本或当时会话记录）。
  ❗ 另发现重号面比原记的大（M34 也重号、H 号自身重号、本 Roadmap 里程碑内部子项是第三套 H）
  ⇒ 对账时字面搜 `H6` 会命中 M32 手势层子项，**不可误认**；详见归档「编号对账」一节。
- [~] **业务侧绕过回退**（外部仓，用户已拍板「全量按台账口径 / 只改不 commit」）：§21/§22/§25 核实早已回退、§33 26 处 Dialog 改 center、
  §30 删 81 颗转发壳、§31 两片段收敛模态窗 + 删旧片段（真机四档已复证）；§17 判不可回退、§24 判无需回退。余：业务仓 cargo check + 台账回写（不 commit）。
  各条回退动作写在 `ecg-mis/advice-finished.md` 对应节顶部的 ✅ 复核块，台账见该仓 `roadmap.md` §12。
- [ ] **advice 批次与本 Roadmap 的编号体系统一**：两套 M 号重号易误读，是否把 advice 批次改挂独立前缀
  （如 `A-Mxx`）或并入本 Roadmap 连续编号，待拍板；改动须同步全仓源码注释里的溯源标记。

**边界与不做**：
- **不做系统级模态**（不调 `EnableWindow` / GTK modal hint）：拦截只在框架输入链的两个漏斗，
  OS 仍会把焦点派给父窗，父窗标题栏的最小化/关闭按钮不在拦截范围。
- **模态只在真新开窗口时成立**：目标根不是 `Window`、`navigate_to_view_in_place`、Android 单窗口、
  Web 新标签页四种情形无父窗可挡 ⇒ 忽略声明并按 ui_name 去重告警一次，其余行为逐字不变；
  这些场景要挡底层请用页内 `Dialog { modal: true }`。
- **浮层位置只认单一权威 `huiyu-gui-ui/src/tree/locate.rs`**：不得在组件侧另写一套 position 计算
  （本轮曾在 `dialog.rs` 重复实现 133 行，已完整回退、该文件净零改动）。
- §10 / §26 / §28 属 **huiyu-db-mapper**（另一仓库），用户明确排除，不在本仓交付范围。

---

## M70 · Table 单元格文本划选与复制（P2）——已完成（代码 + 门禁 + 高 DPI / 嵌套宿主销项 2026-11-17，余观感与触屏）

> **触发来源**：用户诉求（2026-11-17「table 里面的文本数据要能鼠标涂上并复制内容」），**非 advice 台账**；
> 编号续 advice 批次的 M/H 序列取 **M70·H30**，避免与 M44–M69 断号。
> **一句话目标**：表格纯文本单元格可用鼠标**单格内划选** + `Ctrl+C` 复制，不动既有行选中 / 列宽拖拽 /
> 双击编辑 / 滚动条拖拽语义。
> **优先级依据**：P2 —— 不解锁新能力面，但属「看得到却复制不了」的高频痛点。
>
> **两项拍板（开工前 AskUserQuestion 已定）**：选区范围 =单格内划选（不做跨格矩形、不做双击选整格）；
> 复制触发 =仅 `Ctrl+C`（不做选中即自动复制、不做右键菜单）。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：实现细节（几何单一真源 / 单格内划选 /
> 省略号口径 / 仅 `Ctrl+C` / 宿主接线 15 处 / 11 颗常驻门禁与回归读数）与「待实机确认」里已销掉的两条
> `[x]`（高 DPI 200% 贴字精度的无头像素对账、嵌套宿主三条事实 A 通道 / Dropdown 构造不成立 / B 通道缺口）
> 已全部移入 → **[RoadmapFinished · M70 已交付部分](RoadmapFinished.md#m70--table-单元格文本划选与复制p2已交付部分代码门禁与两条已销项2026-11-17-交付)**
> （实现口径同时回写 `documents/zh/table.md` §文本划选与复制）。本段只留真机观感与触屏项的出处指针（正文已归集至 M90 跨端与硬件腿）与「边界与不做」。

**待实机确认**

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

**边界与不做**：
- **Tab 页内直挂的 Table 不参与划选**：`TabControl::handle_content_click` 只转发 List / Tree，
  无 Table 按下臂 ⇒ 补齐需动 Tab 嵌套派发面，本轮不扩范围（放 Tab 页内的 ScrollView 里则可以）。
- **不做跨格矩形选区 / 双击选整格 / 选中即自动复制 / 右键菜单复制**（同上拍板）。
- **ScrollView 内表格「点别处不消选区」**：与既有 `selected_row` 行为一致，没有新增侵入（顶层表已清）。
- **不改 Table 的键盘导航与编辑链**（M33 口径逐字不变）。

---

## 回调可中断性批次（M81–M86）—— 2026-11-18 登记；M81/M82/M83/M85 已关闭并整章归档（2026-11-20 归档巡检），M84 `[~]` 余项与 M86 复测留在本文件

> **触发来源**：用户 2026-11-18「不考虑脚本的问题，只说框架能力的问题，停摆问题的遗留项目」盘点
> ⇒ 同日「ABCD 都加入 roadmap 并开始」。四组按主题归并成 6 个里程碑，字母编号保留在各条正文里便于对账：
> **A = 硬缺口（能力不存在）/ B = 粒度与归因 / C = 语义 / D = 证据**。
> **开工顺序**：M81 → M82 → M83 → M84 → M85 → M86（M85 成本最高、M86 以取证与文档为主）。
> **与 M71/M72/M79 的分界**：那三条只做到「停摆可见 + 在途可打断」，**不改**它们的判定与日志口径；
> 本批次只往上加「业务能看见、能配合、能补偿」的那一层。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：立项时的「现状核实（2026-11-18，源码为准）」
> A1–D2 十五条缺口表（同步死循环不可取消 / 后台任务不可取消 / 取消对业务不透明 / Web 结构性无检测 /
> 无按回调超时预算 / 无应用层停摆钩子 / abort 前无钩子 / 取消全量广播 / 积压无回执 / 归因只到泵内各段 /
> 采样精度 500ms / 阈值单例 / 无回滚 / 不重试不级联 / 各端与渲染卡死未实测）连同源码证据已全部移入 →
> **[RoadmapFinished · 本批次立项现状核实](RoadmapFinished.md#回调可中断性批次m81m86已交付部分立项现状核实-a1d22026-11-18-源码取证)**。
> 各条缺口的处置结果见文末「已关闭里程碑（指针）」里的 M81/M82/M83/M85 四章，以及下文 M84 / M86 两章的
> `[~]` 余项与「L5 真机缺口」登记。

---

## M84 · 主线程阶段归因与阈值分级（B3 + B4 + B5）（P2）—— 已交付；L5 真机复测发现结构缺口（`[~]`，2026-11-18）

> **一句话目标**：停摆发生时能回答「UI 主线程此刻在干什么」（事件分发 / resize 重建 / 全量光栅 / 增量光栅 / 上屏），
> 这是现有 dump 的唯一真盲区。
> **优先级依据**：P2 —— 与 M79 的取消不同，它只提升可诊断性；但 D2（渲染卡死）只能靠它取证。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：L1–L4 的交付明细与「当前落点」表
> （`StallPhase` 与 `note_main_phase` 的三端打标行号、dump 三处同一份文本、采样与渲染阈值两个环境变量、
> 夹具 ⑮ 的门禁名与当轮回归读数、以及「钩子只在增量渲染档消费」的关键设计）已移入 →
> **[RoadmapFinished · M84 已交付部分](RoadmapFinished.md#m84--主线程阶段归因与阈值分级b3b4-与-b5p2已交付部分l1l4-与当前落点2026-11-18-交付)**。
> 本段只留 L5 的 `[~]` 结构缺口登记（非测评项，故不归入 M90）。

- [~] **L5 实证 D2**：夹具页 ⑮ 就位且真机点通（dispatch ✓），但 2026-11-18 桌面复测发现钩子
  **永不消费**——Windows 正常渲染走泵线程 `RenderDirtyRequest` 路径未打 `incremental-render` 标，消费判据
  （`PHASE == IncrementalRender`）结构性不成立。修复方向见章末「L5 真机缺口（`[~]`）」。

**L5 真机缺口（`[~]`，2026-11-18 桌面实测登记）**

- 实测读数（Windows 22H2，debug + `cb-hang`，watchdog `deadlock_ms=1500 / render_deadlock_ms=1500 /
  cancel_on_stall=true`）：点 ⑮ 后日志有 `cb-render-hang: requested=3000ms (debug_assertions=true)`，
  dispatch 也落到 `handler=cb_render_hang`——**但钩子永不消费**：无 `callback.deadlock` 报警、无「渲染停摆」
  措辞、无新工件，且 dispatch 之后日志连续无 3 秒空洞（忙等从未发生）。
- 根因链：消费点在 `render_dirty_window` 入口，判据是 `PHASE == IncrementalRender`（main_phase.rs）；
  打标只在桌面 `handler.rs` 的 `WindowEvent::RedrawRequested` 臂；而 Windows 正常业务每帧增量渲染由
  **泵线程**处理 `RenderDirtyRequest` 消息驱动（`UserEvent` 无此变体、该渲染臂未打标）⇒ 主线程阶段恒
  `idle` ⇒ 判据永不成立。
- 与「L5 的关键设计」（已随「当前落点」表归档，见上指针）的关系：注释那句「泵侧的同一函数调用不打标」在「渲染确实跑在主线程另一臂」的语义下
  成立，但在 Windows 上恰好覆盖了**全部**正常渲染路径——设计假设与真机渲染驱动路径错配，不是钩子写错。
- 修复方向（未实施，待定档）：① 在泵线程渲染消息处理点打 `IncrementalRender` 并放开消费（看门狗措辞会按
  `cancelled == 0 && main.is_render()` 正确落到「渲染停摆」）；② 或按平台登记口径：Windows 的渲染停摆目前
  表现为 stalled 臂 + `main=idle`，`HYGUI_RENDER_DEADLOCK_MS` 在 Windows 实际不生效。取 ① 前须先核实
  泵线程忙等时看门狗两条臂的先后。
- 判据 ④「默认档全静默」仍由常驻单测与 971 全绿间接保证；判据 ③（采样精度）无真机读数。

**验收判据**：① 渲染卡死场景出现 `main=FullDraw`（或 `IncrementalRender`）且 `cancelled=0`；② 回调节奏
卡死场景 `main=*` 不误报成渲染；③ `HYGUI_CB_SAMPLE_MS=100` 时检测延迟相应下降；④ 默认档全静默无回归。

---

## M86 · 物理边界登记与跨端复测（A1 + A4 + C2 + D1 + D2）（P3）—— P1/P2 已交付，P3 待复测（2026-11-18）

> **一句话目标**：把「做不到的」写清楚、把「没验的」验掉，避免后续再当缺口反复盘点。
> **优先级依据**：P3 —— 无代码风险，但它是本批次的收口判据（否则 M81–M85 的结论没有环境边界）。

> **交付记录归档（维护规则第 4 条 · 2026-11-20 归档巡检）**：P1（A1 同步死循环）与 P2（A4 Web 结构性无检测
> + C2 不重试、不跨视图级联）两条文档条目、「当前落点」表（ReadMe §6.12.2 / §6.12.9 / §6.12.11 与
> `background_task.md` 的逐条口径）及判据 ②「三处口径逐字一致」的实测说明已移入 →
> **[RoadmapFinished · M86 已交付部分](RoadmapFinished.md#m86--物理边界登记与跨端复测a1a4c2d1-与-d2p3已交付部分p1p2-与当前落点2026-11-18-交付)**。
> 本段只留本批次 `[~]` 项归属台账；P3 的跨端复测余项已归集至 M90 跨端与硬件腿（见上指针）。

- 本条真机待验项已归集至 → [**M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项**](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)，见对应腿（2026-11-20 M90 立项归集）。

- 本批次 `[~]` 项归属（判据 ③）：M81 判据 1/3 与 M82 端到端 → 本章 P3；M83 判据 ①③ → 本章 P3；
  M84·L5 真实点击已跑（结论=结构缺口，`[~]` 留在 M84 章）、M85·⑯ 已转正（M85 章）。**没有一项无声消失**。

**验收判据**：① 三端复测各有一次 `perf|callback.cancel` 读数（或明确登记阻塞原因）；② 文档三处口径一致；
③ 本批次各章 `[~]` 项全部有归属（做完或登记不做）。

---

## M90 · 真机测评（桌面 / 跨端取证归集）（P1）—— 2026-11-20 立项，桌面腿首轮已销项

> **触发来源**：用户诉求（2026-11-20「真机测评尤其 iOS / Web / Android 单独列一个项目，其余的关闭，
> 桌面端直接测试」）。
> **一句话目标**：把原先散在 M26–M86 共 18 个章里的 `[~]` 真机待验项**一次性归集到本章**统一取证与销项，
> 各章只留一行出处指针。本里程碑**不改代码**，只产读数与结论。
> **优先级依据**：P1 —— 未取证项横跨 18 个里程碑，散记状态下「读得出、判不准」；归集后每条腿只有一个归属，
> 也便于按环境（本机 / 各端真机 / 硬件外设）分批约现场。
> **归档口径**：`[~]` 仍全部留在本文件（维护规则第 4 条「真机待验项一律留在本文件」），本章即其唯一落点；
> 桌面腿跑通一条即当场 `[x]` 并**整批移入** [RoadmapFinished.md](RoadmapFinished.md)，本节不留 `[x]` 正文。
> **2026-11-21 清理批次已兑现上面那句「本节不留 `[x]` 正文」**：本小节原 **10** 条 `[x]` 正文
> （桌面腿 3 · 缺口 A–F 6 ·「依赖未开工」1）已逐字外移至
> [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
> 的 ① / ② / ③ 三组，原处各留一条带结论的指针 ⇒ 本文件此刻 `[x]` = **0**（同批另移出 M31 章一条，属该章自身 ⇒ ④ 组）。
> **判据**：① 每条腿只认**读数或写死的阻塞原因**，禁止无取证宣称通过（沿用 M86 判据 ①）；
> ② 条目正文一律逐字搬自原章并标出处，销项时不得改写历史措辞；③ 原各章 `[~]` 项**全部有归属**，
> 没有一项无声消失（本轮共归集 21 条：桌面腿 11 · 跨端与硬件腿 7 · 依赖未开工 2 · 首轮销项 1；
> **2026-11-20 随 M27 交付新增桌面腿一条**（判据 4 帧时读数）⇒ 桌面腿 11 → **12**、累计 **22**；
> **2026-11-21 随 M92 交付再新增一条**（三条无头判据的观感合记为一条）⇒ 桌面腿 12 → **13**、累计 **23**；
> **2026-11-21 桌面腿第八批（M93）销 1 收窄 1**（销「依赖未开工」的万行对照项；M92 观感项只销其中 H51 一档）
> ⇒ **归集总数不因销项而减**：累计仍 **23**、桌面腿在册仍 **13**（M92 那条只**按余面收窄**、不销），
> 「依赖未开工」小节在册 1 → **0**，「取证工具链缺口」整条仍 `[ ]`（见本节末）；
> **2026-11-21 随 M94 交付再新增一条**（本批五条无头判据的观感合记为一条）⇒ 桌面腿 13 → **14**、累计 **24**。
> **2026-11-22 桌面腿第九批（M92 收尾）销 1**：M92 观感项的 ① H53 与 ② H52 一并取证全绿（**35 passed / 0 failed**，fix5）
> ⇒ **归集总数不因销项而减**：累计仍 **24**、桌面腿在册 **14 → 13**（M92 那条整体转 `[x]`、正文就地保留以便追溯三档口径）；
> 取证脚本 `scripts/verify_m92_visual.ps1` 本轮修三处 PowerShell 大小写陷阱（详见 [review.md § D](../../review.md)）；
> 本小节顶层 `- [~]` 现逐行实数 **9**（跨端与硬件腿 6、工具链缺口 1、M94 观感 1、另 1 项属其他未列小节 ⇒ 与上面「桌面腿 13」的口径不同，后者含跨端与工具链）。
> **2026-11-26 用户授权批次就地补记（不改写上面原文）**：跨端与硬件腿六条经用户显式授权「仅测 Windows 桌面、
> 其余按完成关闭」整批 `[x]` 并逐字外移至
> [RoadmapFinished · M90 跨端与硬件腿关闭（2026-11-26 用户授权批次）](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)
> ⇒ **跨端与硬件腿在册 `[~]` 6 → 0**（非取证、系用户取舍，见该归档章诚实声明）；桌面腿 **9 条 `[~]`** +
> 取证工具链缺口 **1 条 `[ ]`** 一律不动（本轮复证无任何可用像素通道，详见上面「桌面腿」小节首段 2026-11-26 复证）。
> 本批后 M90 在册真实待验项 = 桌面腿 9（`[~]`）+ 工具链缺口 1（`[ ]`）+ 跨端 0 ⇒
> **M90 整章仍不关闭**（桌面腿仍有 `[~]`、工具链缺口仍有 `[ ]`）；上面「顶层 `- [~]` 逐行实数 9」的
> 旧口径含跨端与工具链，本批只从该口径中扣除跨端 **6**，不重写上面那句登记时的历史实数。

### 桌面腿（Windows 22H2 · 200% DPI 本机可取证，逐条销项）

> **2026-11-26 环境复证（本批桌面腿 `[~]` 一律不销、就地强化阻塞口径）**：本轮用户授权「真机测试 +
> 仅 Windows 桌面为准」后重搭取证工装（`target/m100/probe_lib.ps1`），复测确认**取证工具链缺口比原登记更硬、
> 无任何可用像素通道**：
> ① `Graphics.CopyFromScreen` 任意尺寸抛「句柄无效」（`GetInputDesktop()=0`）——原样仍在；
> ② **`PrintWindow` 对本应用返回纯白/纯黑**（同一采样点在浅色/深灰/玫瑰三档主题下恒 `(255,255,255)`、
> 品牌栏区恒 `(0,0,0)`）——因桌面后端走 **wgpu GPU 交换链**合成，GDI 读不到帧缓冲 ⇒ 原「降级用 PrintWindow」
> 通道对**本应用同样无效**；③ 框架保留位 `--hy-start-view` 对 **VLayout 根**页直接 panic
> （`handler.rs::start_view root must be Window tag, but found: VLayout`）——loader / dropdown / modal / table 等
> **全部组件演示页均 VLayout 根** ⇒ 无法首帧直落、只能经 launcher 导航（观感项即便到位也无像素通道可判）；
> ④ 本构建**无 `Button::render` 绝对矩形日志**，既有脚本写死坐标标定不可复现。
> ⇒ 下面桌面腿的**观感 / 浮层 / 像素级判据类** `[~]`（M34 走查 · M36 托盘 · M43 Dropdown 余项 ·
> M66 叠合 · M67 滚轮拖拽 IME · M94 Dialog 居中）**全部保持 `[~]`、不销项**（遵循判据①「禁止无取证宣称通过」
> 与本章多处「不得默认通过」）。
> **本轮已取到的唯一真实读数**：launcher 主题按钮经 `PostMessage(WM_LBUTTONDOWN/UP)` 点击后，日志
> `perf|callback handler=theme_light / theme_dark_gray / theme_rose` 逐条命中并触发全量重排/重绘 ⇒ **M34 的
> 「切换机制」链路成立（回调接线无误）**，可作为该条机制子项的取证，但不足以销整条（观感走查 / 三后端模糊
> 对照 / 调色板判定仍无通道）。

> **已销项（2026-11-20 首轮）**：M41·R1 族像素基线（rail `#6f9bd8` + overlay 三条渲染路径对照）→
> **[RoadmapFinished · M90 桌面腿第一批销项](RoadmapFinished.md#m90--真机测评桌面腿第一批销项2026-11-20)**；同轮附带复证 M38·R1
> 「overlay 恒压 rail」合成不变量（该里程碑已关闭，只登记复证）。
> 首轮同时暴露的取证脚本标定漂移见本节末「取证工具链缺口」，**桌面腿批量销项以此为前置**。
>
> **已销项（2026-11-20 第二轮）**：M39 五分区的 ①②③④ 与「Repeater 行作用域 / 隐藏支不占位 / resize 后行不丢」
> 全部通过 ⇒ 走查正文与逐位读数、连同本轮当场修复的四处站点缺口入档 →
> **[RoadmapFinished · M90 桌面腿第二批销项](RoadmapFinished.md#m90--真机测评桌面腿第二批销项m39-条件分支2026-11-20)**。
> M39 的 ⑤ 当轮记为「实测与文档口径相反 ⇒ 待拍板」，**2026-11-20 已拍板改文档口径**（详见下面 M39 条的归档指针），
> M39 桌面腿至此**整条关闭**。
>
> **已销项（2026-11-20 第三轮）**：M26 的**通过面**（V1 状态跃变判定 · V5 绑定优先去重告警）连同读数、
> 不通过面的根因定性（两条框架缺口 A/B）与取证方法学踩坑入档 →
> **[RoadmapFinished · M90 桌面腿第三批销项](RoadmapFinished.md#m90--真机测评桌面腿第三批销项m26-视觉状态机2026-11-20)**。
> M26 整条**不关闭**——V2/V3/V4 的渲染落地实测不成立，留在下方条目待拍板。
>
> **已销项（2026-11-20 第四轮）**：M29·G2 `flex-wrap` 五档落位（实机逐位对上无头金标）+ 三档窗口缩放
> （定宽尺子不变形、`match_parent`/`weight` 回流生效）通过 ⇒ 读数入档 →
> **[RoadmapFinished · M90 桌面腿第四批销项](RoadmapFinished.md#m90--真机测评桌面腿第四批销项m29-flex-wrap--stacklayout2026-11-20)**。
> M29 整条**不关闭**——G4 `StackLayout` 实测「一页都不渲染」（缺口 D），且「手感」仍属人工判据。
>
> **2026-11-20 第五轮补记（缺口 A/B/C/D 全修后复测）**：上面两处「不关闭」已被本轮读数推翻 ——
> M26 V2/V3/V4 转通过、M29·G4 转通过，两条 `[~]` **同日销项**，读数入档 →
> **[RoadmapFinished · M90 桌面腿第五批销项](RoadmapFinished.md#m90--真机测评桌面腿第五批销项缺口-abcd-修后复测m26-复跑--m29g4-复跑--form-下沉2026-11-20)**。
> **同日晚些时候的第六轮补记（不改写上面原文）**：上面那句「M29 整条不关闭」的判据是「G4 未过 + G5/G6 未结清」，
> 两项此后**均已消解**（G4 由缺口 D 修复转通过、G5 拍板不做、G6 `opacity` 交付）⇒ **M29 已于 2026-11-20 整章关闭并归档**；
> 本小节里 M29 相关的 `[~]` 真机项（连续缩放换行手感、四页切页手感、G2/G4 读数）**逐字留在原位不动**，
> 仍随 M90 桌面腿追验 —— 里程碑关闭不等于真机待验项清零（维护规则第 4 条）。
> ⚠ 上面第三批 / 第四批两个链接指向的归档节正文在 18:19 的一次误写里丢失（详见
> `RoadmapFinished.md` 文末「本文件的完整性事故与待补区间」），标题与读数结论已在本条内以
> 「已销项 / 不通过面」形式保留，逐字原文待 IDE Local History 复原后回灌。
>
> **已销项（2026-11-21 第八批，M93 对照页 + M92·H51 现场）**：本轮桌面腿一次性吃了两个入口——
> ① 下面「依赖未开工」小节的**万行 List / 5000 叶 Tree / 2000 项 GridView 帧率与内存**读数（对照页
> `ui/ac/m93_perf_probe` 本轮新建，47 项判据全绿）；② 下面 M92 观感项的 **H51 多值 `padding`** 一档
> （夹具同页补齐）⇒ 正文、逐位读数、像素凭据、现场环境口径与**四条如实偏差**入档 →
> **[RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)**。
> 本批**只取证不修码**（`core` 侧仅新增只读出口 `virtual_stats()`，见 M93 章）；M92 的 **H53 / H52 两档本轮未跑**，
> 那条 `[~]` 只收窄不销；H51 的实测口径与 M92 归档章的措辞有出入，已按「原文不删 + 就地订正」处理（见下条）。

- ~~实机：折叠卡片页（M26 · `collapsed/expanded` 过渡手感、隐式面板补间、V5 去重告警）／响应式表单页 +
  四页 `StackLayout`（M29·G2 `flex-wrap` 五档 + G4 切页）~~ ⇒ **两条均已 `[x]` 销项并整条外移**
  （M26：第三轮取到「V2/V3/V4 渲染落地不通过」→ 第五批缺口 A/B 修后复测**转通过**；M29：第四轮 G4
  「一页都不渲染」→ 第五批缺口 D 修后复测**转通过**）⇒ 逐位读数、像素凭据与当轮登记的缺口原文 →
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ① 组。⚠ 该文件里「桌面腿第三 / 第四批」两章的**正文已随 2026-11-20 18:19 的误写事故丢失**
  （列事故清单第 8 / 9 项 ⇒ 本节上方「已销项（第三轮）/（第四轮）」两段里指向它们的链接仍是断链，
  本批不修）⇒ ① 组搬来的这份摘要是这两批读数**目前唯一存活的正文**（属「部分读数摘要」，
  不冒充逐字原章）；「桌面腿第五批」章完好，可直接引用。M26 章本体已于同日整章关闭（见文末清单）。
- [~] 实机：深浅色切换全示例页走查（图片与自定义色是否需要另一套调色板 —— 先记账不实现）；
  三后端模糊对照截图。
  —— 出处：M34 章「验收判据」判据 5 之后（2026-11-20 归集入 M90）
- [~] 实机：托盘菜单与 OS 通知（N3）——**本轮未做**（N3 阻塞未开工）；N1/N2/N4 的桌面实机走查待一次 GUI 会话补（无头门禁已覆盖核心行为）。
  —— 出处：M36 章「验收判据」判据 3 之后（2026-11-20 归集入 M90）
- [~] 实机：两窗同时显示 rail、尺寸相异，各自 resize / 最大化 → 两侧条带几何与内容内缩各自正确、
   高亮互不窜；关掉带 rail 的窗再开（id 复用）不残留旧实例。
  —— 出处：M40 章「验收判据」判据 4 之后（2026-11-20 归集入 M90）
- [~] 实机：本仓无「视图调过 `mark_dirty` 后再改集合」的页面，节流态无像素级现场；惰性默认态由
   分页演示页手测（翻页行数据须跟着换；该页现有 `request_data_sync` 已非必需，仅作保险）。
  —— 出处：M42 章「验收判据」（2026-11-20 归集入 M90）
- ~~实机：分割按钮模式下主按钮与箭头区域的点击热区划分准确（竖线两侧不串击）；hover 触发在快速划过相邻
  Dropdown 时不误展开（防抖生效）~~ ⇒ **已 `[x]` 销项并整条外移**（2026-11-20 桌面腿第六批，缺口 E 修后
  **首次**可走查，六条判据全命中）→
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ① 组（原始归档章为该文件的「M90 · 真机测评——桌面腿第六批销项」）。
- [~] 实机（余项批次新增，无头单测只能钉几何数值、钉不了观感）：贴近视口右缘 / 下缘的 Dropdown 面板
   翻转与夹取不出屏（演示页 `ac/dropdown` 末节「靠右缘弹出」）；12 项长列表面板限高 8 行 + 滚轮滚动时
   高亮行与点击行**跟着滚动偏移走**、且背后内容不被带动（演示页「长列表限高滚动」节）；
   滚动条绘制位置与鼠标命中区一致；窗口 resize 后面板 bounds 不残留旧位置。
  —— 出处：M43 章「验收判据」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第六批：四档已取证、本条按余面收窄**（读数正文见
  [RoadmapFinished · M90 第六批](RoadmapFinished.md#m90--真机测评桌面腿第六批销项缺口-ef-修复--m43-dropdown-余项2026-11-20)）：
  ① 限高：`dd_long` 面板高 71 = 8×32 + 2×4 ⇒ 可见 8 行 + 细滚动条，面板内 `wheel -Notch 3` 位移 4 行而
  页面 `[SV_SCROLL]` 零新增（`scroll` 恒 90）、背后内容不动，点「四川」得 `@command -> sichuan`；
  ② 纵向贴边：`dd_edge_right` 面板 y 582..653 在触发器 655..692 **之上**（下缘翻上生效）；resize 到
  client 1274×1029 与 2134×1369 各展开一次，两档均无孤儿浮层（`overlay_just_removed=true / has_overlay=false`）；
  ③ 方位词：`dd_top` 面板 263..340 在触发器 337..372 之上、`dd_bottom_end` 面板右缘与触发器右缘逐像素对齐
  （col 952 ⇒ 逻辑 476）。
  **余项两条仍 `[~]`（不得默认通过，无头与图像扫描都替代不了）**：高亮行是否随滚动偏移重算（本轮只验
  「行集随滚动换」与「点击行随偏移」，未验高亮跟随）；滚动条绘制位置与命中区是否逐像素一致（未验条带命中）。
  ⚠ 顺带钉死一处**演示用例名不副实**：`dd_edge_right` 的父 HLayout 为 `justify-content: end` + 38px 内边距、
  面板宽恒等于触发器宽 ⇒ 横向读数为面板 913.5..1040 / 触发器 911.5..1042，右缘对齐、距窗口右缘 40，
  **永远到不了** `vw−pw−4` 的夹取门槛，故「靠右缘弹出」在这份演示页上**结构性不可达**；横向夹取逻辑本体
  由单测 `dropdown_panel_rect_adheres_to_viewport` 兜底（演示文案未改，登记待办）。
- [~] **M67·H27 非鼠标输入通道的拦截**：本轮只验了**鼠标左键点击**一条；
  键盘 / 滚轮 / 拖拽 / 悬停 / IME 虽同挂两个输入漏斗，但**未实测**。
  另：父窗标题栏最小化/关闭按钮不受拦截属边界声明，也未实测。
  —— 出处：advice 驱动批次「待实机确认」（2026-11-20 归集入 M90）
  **2026-11-20 桌面腿第七批：键盘 + 悬停已取正反两向读数，本条按余面收窄（不销项）**。
  现场：`ui/ac/modal_window` 页开 ① DSL 模态子窗，日志
  `M67·H27: 模态归属建立 child=4(ui/ac/modal_child) owner_window=2163964 owner_view=3`；
  - 鼠标点击：模态期间 `pclick` 父窗「父窗计数 +1」**零 `parent incr` 日志**、计数恒 2；子窗关掉后同一 `pclick`
    得 `parent incr -> 3`、再按 Enter 得 `-> 4` ⇒ 拦截不是永久闩锁。
  - 键盘：对照组先点该按钮（计数 1）再 `pkey enter`，M33·K1 合成 `@click` ⇒ `parent incr -> 2`；
    模态期间同样 `pkey enter` **零日志**、计数仍 4。
  - 悬停：同一像素点 (195,143) 在 `:hover` 背景色上做对照——未拦截时读 `RGB(133,206,97)`（= `#85ce61`，
    即 ② 按钮 hover 色），模态期间读 `RGB(103,194,58)`（= `#67C23A`，基色）⇒ 移动事件被吞。
  - 边界：模态期间父窗画面照旧渲染、不灰显（截图 `m67_modal_open.png`）；点父窗「← 返回首页」不导航（view 仍 3）。
  - 子窗自身不受挡：真实光标点子窗「取消 · 只关窗」正常关窗，父窗 readout 回 `模态归属条数 = 0`。
  **仍 `[~]` 的三条（本轮无正差观测量，不得默认通过）**：滚轮 / 拖拽——该演示页父窗无滚动量、无拖拽目标，
  取不到「有 vs 无」读数（两者与已验证的 Moved/Click 同属 `InnerEvent`，拦截点在 `app.rs::handle_inner_event`
  match 之前，属代码级推理而非实测）；IME——桌面无输入法现场，第二漏斗 `ime_event_to_window` 的 early-return
  只做了行读；父窗标题栏系统按钮的边界声明仍未实测。
  读数正文 → `RoadmapFinished.md`「M90 · 桌面腿第七批销项」。
- [~] **M66·H26 常驻层 +50 内缩与 DSL 显式坐标的先后关系**：浮层演示页未挂 rail，
  叠合观感**未实测**（需另做一个带常驻导航层的演示页才能取证）。
  —— 出处：advice 驱动批次「待实机确认」（2026-11-20 归集入 M90）

- [~] **M27 判据 4 · Loader 装载期间 UI 帧不阻塞**：`HYGUI_PERF=1` 下进 `ui/ac/loader` 页，连点
  「② active 取反」与「③ 换源」各 20 次 ⇒ `callback=` 无长尾（片段解析 + 建件不得把单轮回调拉进停摆档），
  且反复装卸后页面不涨驻留件（无头金标 `criterion2_a_thousand_toggle_cycles_leave_no_residue` 已钉账目面，
  本条只补**帧时读数**）。
  —— 出处：M27 章「验收判据」（2026-11-20 随 M27 交付新增）

- ~~**M92 三条交付的桌面观感（advice §46 / §48 / §49）**~~ ⇒ **三档 ①②③ 全销，本条整体 `[x]`**
  （③ 由第八批 M93·H51 现场销项，① H53 与 ② H52 由第九批一次性 35/0 全绿，读数正文与 PS 陷阱修复实录 →
  [RoadmapFinished · M90 桌面腿第九批](RoadmapFinished.md) · 本轮现场凭据 `target/m92v/leg/{report.txt, readings.txt, evidence.log, H52-tree-after-clicks.png, H53-*.png}`）。
  下面正文逐字保留（维护规则第 4 条「销项时不得改写历史措辞」），仅供追溯三档口径：
  本批三条全部只有无头判据，需一次桌面腿走查补齐观感——
  ① **H53 `selected-row` 首屏底色**：进 `ui/ac/table` 页（演示表 DSL id = `ac_selected_table`），未点任何行时
  第 2 行（`selected-row: 1`）就应带 `:clicked` 声明的底色，且点别行后原行退色（金标
  `initial_selection_lights_up_the_row_without_any_click` 是 `cfg(tiny-skia)` 逐像素取样，非实机帧）；
  ② **H52 Tree 行模板 `Image`**：进 `ui/ac/list_tree` 页（行模板 `tree_item.ui` 是经 `Include` 引进去的**片段**、
  不是独立视图），两行节点应各画一枚胶囊切图、等比缩放不拉伸、`badge` 为空的那行**不留占位矩形**；
  顺带走查 H52 余项那条热区——点画面上「查看」按钮**右缘**要能触发（修复前热区比画面左移 22px）；
  ③ **H51 `ScrollView` 内四值 `padding`**：**示例内当前没有任何多值 `padding` 现场**（全量扫
  `huiyu-gui-example/assets/ui` 零命中）⇒ 本条要么先补一处夹具（照 M91 `m91_flow_probe.ui` 的做法加进
  既有滚动页即可），要么直接走查 ecg-mis 的原报现场，取到「四边留白真的出现」的读数才算销项。
  取证入口现成：`scripts/hy_gui_probe.ps1` 的 `content_slot` 注入 + `--hy-start-view` 首帧直落。
  —— 出处：M92 章「边界与不做」（2026-11-21 随 M92 交付新增）
  **2026-11-21 桌面腿第八批（M93）：上面 ③（H51）已取证销项，本条按余面收窄 —— ① ② 两档仍 `[~]`**。
  ③ 的现场按上文「要么先补一处夹具」那半落地：夹具建在**新建对照页** `ui/ac/m93_perf_probe` 第 ⑤ 段
  （三格并排，`pd_h_box` = `ScrollView` 内 HLayout 四值 `padding: 24px 12px 12px 12px`、`pd_g_box` =
  GridLayout 二值 `padding: 10px 20px`、`pd_s_box` = 单边压简写 `padding: 40px 5px` + `padding-left: 1px`）。
  真机读数（logical，scale 2.00，逐位见归档）：容器高 `pd_h_box` **62** = 子件 26 + 上档 24 + 下档 12、
  `pd_g_box` **50** = 30 + 10 + 10、`pd_s_box` **26**（bands=0，`ScrollView` 标签自身 padding 仍是 no-op）；
  子件位移 `dx h/g/s = 12 / 20 / 1`、`dy h/g/s = 18 / 10 / 0`；像素 `pd_h_box`(+3,+3)=`(240,242,245)`（读到留白带）、
  `pd_s_box`(+3,+3)=`(230,162,60)`（件色，无留白带）⇒ **「四边留白真的出现」在 HLayout / GridLayout 两档成立**，
  简写优先级（单边值整体压过简写 ⇒ left 取 1 而非 5）与 `GridLayout` 列距（cell pitch 200.3）同轮对上。
  ⚠ **但 `dy=18` 不是 `padding-top`**：18 = (62−26)/2 是 `v-align: center` 的结果 ⇒ 上下档**吃进容器尺寸**、
  却**不推开**横向流的子件，对账只能用 `box.h − child.h = 上档 + 下档`，**不得**按 `child.dy` 断言上档；
  此口径与 M92 归档章原话有出入，已按「原文逐字保留 + 就地追加订正」处理（见该章「2026-11-21 措辞订正」子条）。
  **仍 `[~]` 的两档（本批未跑，不得默认通过）**：① H53 `selected-row` 首屏底色（需 `ui/ac/table` 页实机逐像素
  对照，金标是 `cfg(tiny-skia)` 离屏取样、非实机帧）；② H52 Tree 行模板 `Image` 胶囊切图与「查看」按钮
  **右缘**热区（需 `ui/ac/list_tree` 页现场，本轮无读数）。
  读数正文 → [RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)。
  **2026-11-22 桌面腿第九批（M92 收尾）：上面 ① ② 两档全绿销项 ⇒ 本条整体 `[x]`**。① H53 首屏选中底色现场：
  未点任何行时 `#ecf5ff` band 恰好落在 Table 自报的 y(row1)=519.0（delta=0.0），其它 5 行零染色；点行 3 后原行退色至
  (255,255,255)，点击后与首屏 band **逐字节相同**（一条渲染分支）；imperative 入口 `set_selected_row(2)` 与 `clear_selected_row()`
  各自到位。② H52 Tree 行模板 Image 与右缘热区现场：三行节点各画一枚 42px index chip 且随深度步进 20px；row0 224x80 源在
  56x20 槽内 Contain 精确等比（ink 56.0x20.0），row1 256x256 源在同槽内**不拉伸**（ink 18.5x15.0 aspect=1.23），badge
  为空的那行零占位（ink px=[0] 阈值 20）；点画面上「查看」按钮**右缘**（修复前热区左移 22px）触发子件 handler 得
  echoes=[2,2]（2 = 行事件 + 子件事件），点 id 标签位（按钮画面外）得 echoes=1（仅行事件）⇒ **热区不再比画面左移**；
  遗留子项「child A 折叠 → 展开的两叶进入栅格」按「band 允许少 1 + `[SV_CLICK_TREE]` 报的行索引必须 2→4」双条件通过
  （band 少 1 是**选中行被 selected style 覆盖、跳出 (235,235,240) 扫描的固有脆弱**，framework 自报的行索引是唯一独立
  交叉验证通道）。全程 `panicked lines = 0 / ERROR lines = 0`。本批**未动 core**，只在 prelude 修了三处 PowerShell
  大小写陷阱（`$script:K ↔ $k` / `$script:CW ↔ $cw` / `$script:CH ↔ $ch`），修复实录与 PITFALL 注释
  → `scripts/verify_m92_visual.ps1:349-355, 783-798, 1385-1389`；跨会话引用另见 [review.md § D](../../review.md)。
  ⚠ 上面「① ② 两档仍 `[~]`」一句与紧接的两条 `[~]` 描述系**第八批登记当时的实数**，本轮不改写原文；
  以本段为准：M92 `[x]` 全条销项，桌面腿在册 14 → **13**、累计仍 **24**。

- [~] **M94 五条交付的桌面观感（advice §51 / §52）**：本批五条全部只有无头判据，需一次桌面腿走查补齐观感——
  ① **H56 内置按钮文字是否真居中**：进 `ui/ac/all_components` 页（Dialog 块已声明 `confirm-text: 保存` /
  `cancel-text: 关闭` / `button-width: 88px`），两颗内置按钮的文字应在**槽内水平居中**（改造前恒 `box_x + 10`
  靠左、文案越长越偏）。⚠ 无头金标 `text_start_is_centered_by_measurement` 用的是**桩渲染器按「字符数 × 8」估宽**
  （`NoopRender`），**真实字体后端量出的宽度只有实机能验** —— 本条是这条算式第一次真跑；另需注意量宽失败会
  **静默回落 `+10`**（`DIALOG_BUTTON_LEGACY_PAD`），故实机若仍读到老摆位，**先判「是兜底还是没修」再下结论**
  （对照同一帧里 `Label` 的文本宽度读数即可分辨）；
  ② **H57 六项覆写的生效时机**：改 `.ui` 里的文案 / 宽度 / 颜色后**必须关掉再打开对话框**才见像素
  （`create_overlay_entry` 的建帧快照），若「重开仍不变」才是缺陷；
  ③ **H58 / H59 跨视图通路无可观测量**（行为面已由无头判据钉住），只走查 ecg-mis 原报现场
  「列表页提交后查看器/列表数据跟不跟着刷」这一端到端观感即可，不作独立销项门槛；
  ④ **H60** 若真机出现「打开对话框即 CPU 拉满」，第一嫌疑是补做被误接成**投消息**（每帧全量回灌环，
  论证见归档章），属本条走查要顺带排除的风险，不是待验内容本身。
  取证入口现成：`scripts/hy_gui_probe.ps1` + `--hy-start-view`；⚠ 本机屏幕捕获通道会**瞬时全尺寸罢工**
  （见本节末「取证工具链缺口」）⇒ 须按 M93 那轮的**能力预检 + 判据降级**口径处置。
  —— 出处：M94 归档章「本批未开工 / 不做」（2026-11-21 随 M94 交付新增）

#### 桌面腿取证顺带登记的框架缺口（2026-11-20 拍板四条全修 · 进行中）

> 桌面腿取证（M39 第二轮 · M26 第三轮 · M29 第四轮）除销项与修复外，还暴露四条缺口。它们不是测评项，
> 但取证入口只有桌面腿，故登记在此，销项时一并核。四条全部修完后本小节整体归档，本处只留一行指针。
>
> **2026-11-20 追加**：同一入口在第五/第六批又暴露两条（E · Dropdown 分割主区点击、F · 平滑滚动帧不消费
> Overlay 注销）⇒ 本小节实际为 **A–F 六条**，六条**均已修复**（A/B/C/D 见第五批归档，E/F 见第六批归档）；
> 「整体归档只留一行指针」的重整动作仍待做（归档文件 11-18→11-20 区间 1295 行缺失未复原，见
> RoadmapFinished.md 事故节，暂不动刀）。

- ~~**缺口 A–F 六条**（A · 宿主内部件的补间与立即赋值落不到件上／B · `Layout` 未实现 `Widget::set_attr`／
  C · `propagate_form_attrs` 的站点覆盖不全／D · `StackLayout` 页子件不建件／E · Dropdown 分割主区点击被吞／
  F · 平滑滚动帧不消费 `pending_overlay`）~~ ⇒ **六条全部已修并 `[x]` 销项，正文整批外移**：每条的根因复核、
  修复落点、单测名与当轮门禁读数（1011 → 1015 → 1021 → 1026 → 1028 passed）逐字见
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ② 组 ⇒ 上面那句「『整体归档只留一行指针』的重整动作仍待做」**就此兑现**。
  ⚠ **两笔未覆盖面随本条留在本文件**（外移正文里也有，摘要不丢、不得默认通过）：
  ① 缺口 A 的 `height` 类布局属性**只做半**——内部件经 `set_attr` 改的只是**自身矩形**、不回流父级重排
  ⇒「卡片展开把下方内容顶开」这类效果仍需宿主重排才成立（与 `opacity` 同性质，已转列未接线登记）；
  ② 缺口 D **只接了六家自绘宿主**（ScrollView / Dialog / Drawer / FloatLayout / Splitter / Tab），
  `list.rs` 的行模板测量族站点结构不同、本轮未接叠放族 ⇒ **List / Tree / Table 行模板内直写
  `StackLayout` 仍不展开子件**（真机复测只覆盖 ScrollView 站点）。

### 跨端与硬件腿（环境阻塞，长期挂账）

> 本机只有 Windows 桌面 + 鼠标键盘：Android 真机 / iOS（需 Mac）/ Web 呈现链 / 触屏与触摸板手势 /
> 平台无障碍原生桥均**无现场**。这些腿一律保持 `[~]` 并写死阻塞原因，**不得**降级为「已交付」。
> **2026-11-20 销项**：原「Android 后台切换 / 网络切换下 WS 长连行为结论」一条随 **M37 明确不做**删除
> （取证对象 `test_driver`/WebSocket 永不实现，留着只是空挂 `[~]`）；**本腿条目数 7 → 6**。
> **2026-11-26 用户授权关闭（本小节 `[~] 6 → 0`）**：用户显式指令「跨平台的只测 Windows 桌面端，通过认为完成、
> 关闭、移动到 finished、清理 roadmap」⇒ 下面 6 条按此授权**整批关闭并逐字外移**至
> [RoadmapFinished · M90 跨端与硬件腿关闭（2026-11-26 用户授权批次）](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。
> ⚠ **诚实口径**：关闭系**用户显式决定覆盖上面「长期挂账、不得降级为已交付」那句**，**非真机取证**——本机无任何
> 各端现场、本轮未取得任何各端读数；后续若上 Android / iOS / Web / 触屏真机需自行重开。

- ~~实机：触摸板双指缩放图片页、长按弹菜单、四向 swipe 切换。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权，非真机取证）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M32 章「验收判据」判据 5 之后。
- ~~实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`（平台原生桥本轮显式不做）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M33 章「验收判据」判据 5 之后。
- ~~实机：emoji / 图标字体在四端落地对照截图；RTL 页面走查（本机 Windows-only 无法四端取证）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M35 章「验收判据」判据 4 之后。
- ~~**M67·H27 另外三端**：Android 单窗口 / Web 新标签页 / iOS 的「忽略声明 + 告警」路径（仅无头覆盖）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：advice 驱动批次「待实机确认」。
- ~~真机观感与触屏：拖过列右缘与横向滚动条带观感、触屏长按拖拽起锚（本机无触屏）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M70 章「待实机确认」。
- ~~**P3 跨端复测（D1/D2）**：Web 腿无入口 / Android / iOS 环境阻塞未跑（桌面腿已跑）。~~ ⇒ **已 `[x]` 关闭（2026-11-26 用户授权）并整条外移**
  → [归档](RoadmapFinished.md#m90--跨端与硬件腿关闭2026-11-26-用户授权批次)。出处：M86 章「P3 的 `[~]` 跨端复测余项」。

### 依赖未开工里程碑（开工前不可测）

> 一条的取证对象尚未实现（M31 虚拟化待开工）⇒ 只能先取**改造前基线**，
> 「对照数字」的后半须等里程碑交付。基线可在本轮顺手采，采到即在本节登记读数。
> **2026-11-20 销项**：原第二条「M30 anchors 判据 5 的复杂页任意缩放回归样板」随 M30 **明确不做**
> 一并删除（取证对象永不实现，留着只是空挂 `[~]`）；原前言「两条」改「一条」。
> **2026-11-21 桌面腿第八批（M93）销项后：本小节 1 → 0 条待验项**（唯一一条「万行 List / 2000 项 GridView
> 帧率与内存」已取到真机读数并 `[x]`）⇒ 按本里程碑判据 ③，**「依赖未开工」这一档已清空**；但 M90 整章
> **不关闭**（桌面腿仍有 **9** 条 `[~]`、跨端与硬件腿仍有 **6** 条、工具链缺口 1 条），本节标题保留以备后续
> 里程碑再归集同类项。上面「只能先取**改造前基线**」那句的前提（基线可在本轮顺手采）**从未成立**
> —— D1 已合入且无 feature 回退开关 ⇒ 实际执行的是**同页不同量级**对照，详见下条的替代判据声明。
> ⚠ **2026-11-21 清理批次就地订正（不改写上面原文）**：上面那句「桌面腿仍有 **9** 条 `[~]`」是**登记当时**的实数，
> 其后 M94 随交付又归集一条观感项（见本章前言末句「桌面腿 13 → **14**」）⇒ 本小节顶层 `- [~]` 现逐行实数为
> **10** 条（跨端与硬件腿 6、工具链缺口 1 不变）。准确口径为 **10 · 6 · 1**；「M90 整章不关闭」的结论不受影响。
> **2026-11-26 用户授权批次再就地补记（不改写上面原文）**：上面「跨端与硬件腿仍有 **6** 条」已随本批
> 用户授权关闭整批外移 ⇒ **跨端 6 → 0**（口径见本章前言末段与「跨端与硬件腿」小节的 2026-11-26 补记）；
> 桌面腿 **9 条 `[~]`** + 工具链缺口 **1 条 `[ ]`** 不变 ⇒ 「M90 整章不关闭」的结论**依旧成立**（准确余量以桌面腿与工具链两个小节各自的实数为准）。

- ~~实机：万行 List 与 2000 项 GridView 的滚动帧率与内存，与改造前**同页对照数字**~~ ⇒ **已 `[x]` 销项并整条外移**
  （2026-11-21 桌面腿第八批 M93·H54 / H55：对照页 `ui/ac/m93_perf_probe` 已建、47 项判据全绿，结构 /
  分段帧时 / 前后内存三组读数齐 ⇒ 本小节待验项 1 → 0）→
  [已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  的 ③ 组（原始归档章为该文件的「M90 · 真机测评——桌面腿第八批销项」）。
  ⚠ **两条口径限制继续生效**（不只历史，后续引用本档读数时同样受约束）：
  ① 「与**改造前**同页对照」这半**永远取不到**——M31·D1 已合入、无 feature 回退开关、改造前基线从未采过
  ⇒ 实际执行的是「**同页不同量级**」替代判据，**不得**据此宣称「改前 / 改后对照成立」；
  ② `perf|render.incr` 是**单帧增量渲染耗时**、页侧采样心跳是 `FrameAnimation`（`LoadingTick` ≈33ms）
  **而非 vsync** ⇒ 只能断言「行数量级不进入单帧成本」，**不得**引用为帧率 / 掉帧结论。

### 取证工具链缺口（2026-11-20 桌面腿首轮实测暴露）

- [ ] **`scripts/verify_*.ps1` 的坐标与日志标定普遍漂移**（本轮实测）：
  ① `verify_rail_overlay.ps1` 点「打开模态对话框」被吞 —— 脚本只在进入演示页前前台化一次，
  原地导航后窗口失焦，`mouse_event` 落在无焦点的 winit 窗上不产生 Click（手工补 `SetForegroundWindow`
  后同一坐标即点通，`open_dialog` 回调与 `Created Dialog ... modal` 日志齐备）；本地已补该调用，
  但脚本仍因采样原点跳变读出纯黑（rail 采样落到窗外）⇒ 需按当前窗几何重标定；
  ② `verify_floating_position.ps1` 直接红在入口——`row-0 entry buttons (184x22) not found in render log`
  ⇒ launcher 入口按钮几何 / `Button::render` 日志格式与脚本标定不符。
  **影响面**：桌面腿多条 `[~]` 依赖这两类脚本，标定不修则只能逐条手工驱动取证（本轮 M41 即手工取证）。
  修法：把点击/采样坐标改为**从运行时 `Button::render` / `Label::render` 日志现取**（M25 取证配方的口径），
  不再硬编码；并在每次 click 前统一前台化。
  **2026-11-21 第八批补注（不改写上文）**：上面这条修法在**本轮新建**的 `scripts/verify_m93_perf.ps1` 里已按口径
  落地——点击与采样坐标**全部从运行时 `Button::render` / `Label::render` 日志现取**（零硬编码）、窗口钉到确定性
  原点（本轮 client origin `(13,58)`，可见度 95%）、屏幕捕获加**一次性能力预检 + 尺寸钳制**（本机
  `Graphics.CopyFromScreen` 对**任意尺寸含 64×64** 整体抛「句柄无效」，伴随 `GetInputDesktop()` 返 0 /
  `FindWindow('Progman')=0` / `logonui` 在跑 ⇒ 捕获不可用时判据**降级 SKIP-with-reason**，不硬失败）、点击走
  **SendInput → `PostMessage`（WM_MOUSEMOVE / LBUTTONDOWN / LBUTTONUP，lParam = client **物理**像素）→ 日志核对**
  三段兜底（桌面后端 winit 0.30.13 从消息 lParam 取游标位置，故不依赖输入桌面是否解锁；本轮实际走 `input` 段）。
  ⚠ **整条仍保持 `[ ]`**：既有 `verify_rail_overlay.ps1`（采样原点跳变读出纯黑）与 `verify_floating_position.ps1`
  （`row-0 entry buttons (184x22) not found in render log` 直接红在入口）**两处症状原样仍在**、新配方未回灌
  ⇒ 不得据本轮宣称工具链缺口已修；回灌需一次专门的复标定。
  ⚠ 另登记一条事实：`.gitignore:8` 的 `*.ps1` 使**全部取证脚本不入版本**（含本轮 H55 交付的
  `verify_m93_perf.ps1`，历轮 `verify_m91_flow.ps1` 等同病）⇒ 脚本只存在于本机、换机不可复现，
  销项依据以 `target/m93/leg/{report.txt,readings.txt}` 与归档正文为准。本轮**不改** `.gitignore`
  ——该规则属仓库级策略，改它需单独拍板，不在 M93 范围内。

**验收判据**

1. 桌面腿每条都有一次带读数的走查记录（像素 RGB / 日志行 / 截图三选二），销项即归档；
2. 跨端腿每条都写死阻塞原因（缺设备 / 缺主机 / 缺外设 / 缺原生桥），不得空挂；
3. 本节 `[~]` 清零或全部转为「已登记不做」时本里程碑关闭，整章移入归档并在文末清单登记一行。

---

## M99 · IME 提交回声抑制（切换输入法重复输入）（P1）—— 已交付（2026-11-24，真机腿待验）

> **触发来源**：用户报告（2026-11-24「input/textarea 等待输入的框，当切换输入法的时候，会出现重复输入」）。
> **根因定性**（读源取证，非实测）：框架的 Commit 链与字符链各自都是**单通道写入**（桌面
> `Ime::Commit` → `handle_ime_commit`、`KeyPressEvent` → `handle_char_input`；安卓 `commitText` →
> `UiMessage::ImeText(kind=0)`），重复来自**平台/输入法在切换瞬间把同一串文本经两条通道各送一次**：
> - Windows：提交串的 WM_CHAR 会挂到确认键的 pending keydown 上（winit `keyboard.rs::finalize` 把
>   logical_key 折成同串 `Key::Character`，仅单字素结果命中）经字符链再写一遍；或 winit
>   `event_loop.rs` 的 `WM_IME_COMPOSITION`（GCS_RESULTSTR）与 `WM_IME_ENDCOMPOSITION`（Hangul 兜底臂）
>   对同一结果串各提交一次；
> - Android：切换输入法 App 时旧 IME 的 `commitText` 与系统 `finishComposingText` 补提交各送一次。
>
> **落点**（`huiyu-gui-core/src/component/widget/widget_trait.rs`，`WidgetRegistry` 级、Input/TextArea/
> RichEditor/Select 过滤/Table 编辑统一生效）：
> - **Commit-vs-Commit 去重**（`handle_ime_commit_inner`）：逐字相同、其间无非空合成串的第二份提交丢弃；
>   非空 Preedit（重新组字）解除护栏 ⇒ 合法的「再打同一个词」放行；
> - **Commit-vs-字符回声抑制**（`handle_char_input_inner`）：字符逐字命中刚提交串的未消费部分且**非 ASCII**
>   才吞；任一不匹配立即清护栏。ASCII 刻意不登记——组字字母键在组字态被 IME 吃掉、切英文后接打的
>   首字母永不构成回声，杜绝「吞掉切英文后的第一个字母」这类次生回归；
> - 两条抑制都 `debug!` 自报（release 编译期裁剪），真机复现时先看这两行即可定性是哪条通道在重。
> **边界（如实登记）**：语音 / 手写等「不经合成直投」的输入法**连写同一个字**且其间无任何合成事件时，
> 第二份会被 Commit-vs-Commit 判据误吞（罕见；`debug!` 可查，出现后再按输入法白名单收窄判据）。
> **门禁**：`cargo test -p huiyu-gui-core --lib` ⇒ **1188 passed / 0 failed / 4 ignored**（新增
> `ime_echo_guard_tests` 2 条：双提交只落一份 + 组字放行 + 空 Preedit 不自证清白；字符回声逐字吞 +
> 不匹配清护栏 + ASCII 提交不登记护栏）；`cargo check --workspace --all-targets`、业务仓
> `cargo check -p ecg-mis-front --all-targets` 均通过。
> **真机腿 `[~]`**：Windows 真机（微软拼音 / 搜狗各一）在 Input 与 TextArea 组字态切 Ctrl+Shift、
> Shift 中英、Win+Space 三种切换各打一轮；安卓真机搜狗 ↔ 讯飞切换各打一轮。判据：框内不出现重复串、
> 且 logcat / 终端出现 `IME commit echo suppressed` 行即定性。
>
> **同日复查补丁（缺陷二则 + 性能结论，2026-11-24）**：自查护栏实现后修掉两处会**误吞合法输入**的缺口——
> ① **护栏不随焦点迁移清理**（`last_ime_commit` / `ime_composed_since_commit` / `ime_commit_echo_pending`
> 原为纯注册表级常驻）：A 框提交后焦点切到 B 框，B 里的合法同文直投会被基线误吞、直投字符可能撞上 A
> 残余的字符回声护栏。现 `set_widget_focused_state`（Tab 环 / 模态归还路径）与
> `handle_mouse_click_inner`（点击聚焦五处 `EventType::Focus` 派发点合一检测）在焦点落位时调
> `reset_ime_echo_guard()` 整组复位——护栏语义收窄为「同一次焦点会话内、提交批次紧随的回声」，
> 而回声必在焦点迁移动作之前抵达，语义自洽。② **非空组字开始不清字符回声残余**：回声挂在提交
> 批次确认键的 pending keydown 上、必先于下一次击键抵达，故 `handle_ime_preedit_inner` 的非空分支
> 顺带清 `ime_commit_echo_pending`（原只在 Commit 路径覆盖）。补门禁 2 条
> `focus_change_resets_ime_echo_guard` / `composition_start_clears_char_echo_pending` ⇒
> **1190 passed / 0 failed / 4 ignored**。**性能结论**：护栏逐事件 O(1)（最多两次 `String::clone` +
> 一次 `chars().skip(1).collect()`，仅护栏激活时发生），对打字热路径无可测影响；`cargo check` 期间
> 仅存的两条 dead_code 警告系既有代码（`has_pending` 等），与本补丁无关。

## 已关闭里程碑（指针）

> 以下里程碑**已全部关闭**并交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。
> M79–M85 六章为 **2026-11-20 归档巡检**移入（批内 M84 的 `[~]` 真机余项与 M86 复测仍留在本文件，见各章）。

- **M85 · 可取消的后台任务（A2）（P3）** → [归档](RoadmapFinished.md#m85--可取消的后台任务a2p3-已关闭2026-11-18-交付)
- **M83 · 定点取消与丢弃回执（B1+B2）（P2）** → [归档](RoadmapFinished.md#m83--定点取消与丢弃回执b1b2p2-已关闭2026-11-18-交付)
- **M82 · 停摆的应用层钩子与 abort 前钩子（A6+A7）（P1）** → [归档](RoadmapFinished.md#m82--停摆的应用层钩子与-abort-前钩子a6a7p1-已关闭2026-11-18-交付)
- **M81 · 回调取消的对外暴露（A3+A5+C1+C3）（P1）** → [归档](RoadmapFinished.md#m81--回调取消的对外暴露a3a5c1c3p1-已关闭2026-11-18-交付)
- **M80 · 整树重建回注的锁竞争兜底（P1）** → [归档](RoadmapFinished.md#m80--整树重建回注的锁竞争兜底p1-已关闭2026-11-18-门禁全过)
- **M79 · 在途 await 的抢占式取消（P1）** → [归档](RoadmapFinished.md#m79--在途-await-的抢占式取消p1-已关闭2026-11-18-门禁全过)
- **M72 · 回调阻塞根治（P1）** → [归档](RoadmapFinished.md#m72--回调阻塞根治p1已关闭2026-11-18-三端复测全过)
- **M71 · 回调停摆自检与在途兜底（P1）** → [归档](RoadmapFinished.md#m71--回调停摆自检与在途兜底p1已关闭2026-11-18-全平台复测全过)
- **M39 · 条件分支指令 if / else-if / else（P1）** → [归档（B1-B6 已交付部分，2026-11-13）](RoadmapFinished.md#m39--条件分支指令-if--else-if--elsep1已交付部分b1-b62026-11-13)；
  2026-11-21 清理批次整章移出，章身原文与桌面腿关闭结论见
  [RoadmapFinished · 已关闭项的外移归档 ⑥ 组](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
  （真机腿结论的现场登记仍在**上方** M90 章「已销项（2026-11-20 第二轮）」那段）
- **M38 · 渲染合成收尾（P2）** → [归档](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)
- **M37 · 网络与生态（P3）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m37--网络与生态p3明确不做2026-11-20-拍板)
- **M30 · 锚点布局体系（P2）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m30--锚点布局体系p2明确不做2026-11-20-拍板)
- **M29 · 布局能力补齐（P1）** → [归档（2026-11-20 十档全清：G0-G4/G7 交付 + G5 拍板不做 + G6 `opacity` 交付；`[~]` 真机项仍留本文件 M90 小节）](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)
- **M28 · 自定义组件对外契约（P2）** → [归档（2026-11-20 明确不做，作废存档）](RoadmapFinished.md#m28--自定义组件对外契约p2明确不做2026-11-20-拍板)
- **M26 · 状态机与隐式动画（P0）** → [归档（V1-V6 已交付部分，2026-11-14）](RoadmapFinished.md#m26--状态机与隐式动画p0已交付部分v1-v62026-11-14)；
  2026-11-21 清理批次整章移出，章身原文与真机腿 `[x]` 销项读数见
  [RoadmapFinished · 已关闭项的外移归档 ⑤ 组（读数摘要在 ① 组）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次)
- **M25 · 表达式绑定与字段级最小回灌（P1）** → [归档](RoadmapFinished.md#m25--表达式绑定与字段级最小回灌p1已关闭2026-11-13)
- **M24 · 事件冒泡阻断能力（stopPropagation）（P2）** → [归档](RoadmapFinished.md#m24--事件冒泡阻断核心通道option-c已交付部分)
- **M23 · 事件泵与回调任务模型（P1）** → [归档](RoadmapFinished.md#m23--事件泵与回调任务模型实机验证暴露的缺口p1已关闭2026-11-09)
- **M22 · 自定义组件双通道（类 QML）（P1）** → [归档](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分已关闭-2026-11-09)
- **M21 · 编辑器界面对标 IntelliJ IDEA（P2）** → [归档](RoadmapFinished.md#m21--编辑器界面对标-intellij-ideap2已交付部分已关闭-2026-11-09)
- **M20 · 设计区域对标 Qt Creator / Qt Designer（P2）** → [归档](RoadmapFinished.md#m20--设计区域对标-qt-creator--qt-designerp2已交付部分已关闭-2026-11-09)
- **M19 · macOS 高分屏渲染性能（P1）** → [归档](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)
- **M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）** → [归档](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分里程碑已关闭)
- **M17 · 应用层能力下沉（P2）** → [归档](RoadmapFinished.md#m17--应用层能力下沉p2已关闭)
- **M16 · Splitter 容器化与多面板分隔（P2）** → [归档](RoadmapFinished.md#m16--splitter-容器化与多面板分隔p2已关闭)
- **M14 · 麦克风直播能力与网络详情（P1）** → [归档](RoadmapFinished.md#m14--麦克风直播能力与网络详情p1已关闭)
- **M13 · USB 设备接入（P2）** → [归档](RoadmapFinished.md#m13--usb-设备接入p2已关闭)
- **M12 · Web 字体外置与呈现层遗留成本（P2）** → [归档](RoadmapFinished.md#m12--web-字体外置与呈现层遗留成本p2已关闭)
- **M11 · Tab 组件增强（P1）** → [归档](RoadmapFinished.md#m11--tab-组件增强p1已关闭)
- **M10 · 路径与滑动交互组件（P2）** → [归档](RoadmapFinished.md#m10--路径与滑动交互组件p2已关闭)
- **M7 · Html/WebView 组件完善（P2）** → [归档](RoadmapFinished.md#m7--htmlwebview-组件完善p2已关闭)
- **M5 · 生态（P3）** → [归档](RoadmapFinished.md#m5--生态p3已关闭)

---

## 维护规则

1. **完成项/已关闭里程碑移入 [RoadmapFinished.md](RoadmapFinished.md)** 并附一行依据，本文件对应位置
   只留指针；实现细节回写各组件文档（`huiyu-gui/documents/`）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因；
4. 里程碑整体关闭时**整章移入归档**（正文区不留指针段，一律只在文末「已关闭里程碑（指针）」
   清单登记一行链接，如 M5/M7/M10/M11/M12/M13/M14/M17/M18/M71/M72/M79/M80/M81/M82/M83/M85，
   归档章首保留回指该清单的反向链接，溯源不断链）；进行中里程碑的已完成部分同样归档，本文件只留未完成项
   （**真机待验项一律留在本文件**，用「待实机确认」小节或 `[~]` 标注）；
5. **状态标记口径**：`[ ]` 未做 · `[x]` 已交付（应尽快归档）· `[~]` 部分交付 / 环境阻塞 / 降级不做；
6. 本文件与 RoadmapFinished 之间的双向指针使用标题锚点（`文件#小节锚点`），改名标题时须同步修正反向链接。
