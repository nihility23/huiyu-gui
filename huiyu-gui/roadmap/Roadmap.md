# Huiyu GUI Roadmap

> 本文件为路线图总索引；**当前无进行中条目**。2026-11-09 整理：按用户指示将全部里程碑关闭，
> 各里程碑余项的最终处置（已交付 / 随关闭结清 / 登记不做 / 转常设入口 / 维持已定案）统一归档于
> **[RoadmapFinished · 2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)**。
> 本文件每个里程碑只留标题与指针（ReadMe §12 仅留摘要链接）；新里程碑立项时再在本文件恢复登记。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

---

## M6 · 平台扩展（P2）——已关闭

> Android 真嵌 WebView 全链路（JNI 直嵌 + 白屏根因修复 + 桌面 Html 回归取证）已交付；余项处置：
> Android 真机安装验收为**环境阻塞**（非代码缺口）、iOS 真机为平台硬缺口，随 2026-11-09 全量整理销项 →
> [RoadmapFinished · M6](RoadmapFinished.md#m6--平台扩展p2已交付部分)。

---

## M8 · Scene3D 3D 渲染能力完善（P2）——已关闭

> 第一至十二档交付、实机补修与 G2 后端矩阵 / G4 200% 取证均已归档（G2 就此关闭）；
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。
> 余项处置：G4 分数缩放真机回归**随关闭结清**、E3 glTF 骨架动画**维持不做** →
> [RoadmapFinished · M8](RoadmapFinished.md#m8--scene3d-已交付部分第一至十二档--实机补修已关闭2026-11-09)。

---

## M9 · DSL 可视化设计器（WYSIWYG .ui 编辑器）（P2）——已关闭

> 无损底座（A1 无损 CST / A2 catalog / A3 模板索引 / B4 命令栈 / C1 序列化器 / C2 骨架生成）、
> 编辑器主线（B1/B2/B3/B5/C3/D1/D2/D3）与 F 设备调试工作台（F1–F5）全部交付并归档
> （designer 98 测常驻门禁；里程碑底线 D3 往返无损达成，B1 选中框高亮经 M20·S1 关闭）。
> 余项处置：各 GUI 交互项**随关闭结清**，F6 与 E 边界**转常设入口** →
> [RoadmapFinished · M9](RoadmapFinished.md#m9--dsl-可视化设计器p2已交付部分)。

---

## M15 · 拖拽体系与类 IDEA 交互（P2）——已关闭

> A/B/C 三组 + 两批后续增强（B1 拖出独立顶层窗 / Tree 嵌套搬运 / Table 拖列头改列序与按列分组 /
> 项目树四缘分屏含分屏态往返存活修复）与 B2 缺陷修复（`drop-into`）全部交付并归档；
> 分层与钩子族全表见 ReadMe §6.11.9，用户指南见 `documents/drag_drop.md`。
> 余项处置：实机手感清单**随关闭结清**，OS 拖出/跨层吸附**维持不做** →
> [RoadmapFinished · M15](RoadmapFinished.md#m15--拖拽体系与类-idea-交互p2已交付)。

---

## M17 · 应用层能力下沉（P2）——已关闭

> L1–L8 全部交付（L1/L2 于 2026-10-31 随 M9 A1/A2/C1 底座落地同批拆除应用影子），整章归档 →
> [RoadmapFinished · M17](RoadmapFinished.md#m17--应用层能力下沉p2已关闭)；详见下方「已关闭里程碑（指针）」。

---

## M18 · 常驻导航层扩展（多例 / 自由停靠 / 覆盖式）（P2）——已关闭

> A 组（多例 D1/D2/D3）+ B 组（角落停靠 E1/E2）+ C 组（overlay F1 命中优先通道 / F2 事件双轨 /
> F3 拦截-穿透粒度）**全部交付**——C 组于 2026-10-31 交付，打破贯穿布局/事件的「矩形不相交」前提；
> 无头门禁 6 项进常驻（core 304 → 310 测绿），实机可用性按 Roadmap 口径交用户确认。完整记录归档于
> [RoadmapFinished · M18](RoadmapFinished.md#m18--常驻导航层扩展p2已交付部分里程碑已关闭)；使用文档见
> ReadMe §3.8（已按双轨口径改写）。

---

## M19 · macOS 高分屏渲染性能（P1）——已关闭

> N1（wgpu A/B 一边倒）+ N4 `render_scale` + T3①–⑧ + N5「不出窗口」定案修复（macOS 主线程 ↔ UI
> 线程 ABBA 死锁）+ 触摸板滚动修复 + mac 默认 `hy-par-raster` + `.app` 打包固化进 `cargo hygui mac`
> 均已交付归档（1.0 档首帧 present 125.9ms → 33.3ms，临界路径 8.3~11.1ms；桌面恒 tiny-skia 软路径，
> `wgpu` 保持 opt-in）。余项处置：T3⑦ 移动端**登记不做**（用户指示不动移动端）、N2/N3 **维持不做** →
> [RoadmapFinished · M19](RoadmapFinished.md#m19--macos-高分屏渲染性能p1已交付部分)。

---

## M20 · 设计区域对标 Qt Creator / Qt Designer 的体验优化（P2）——已关闭

> P0 速赢 T1–T4 与 P1 编辑面核心 S1–S3 九项交付归档（designer 94 / core 273 / ui 64 / common 2 门禁全绿，
> 含 D3 diff-free 无损往返与 core 装饰层回归）。余项处置：R1–R4 结构改造与顺延项**转常设入口**、
> 实机确认清单**随关闭结清** →
> [RoadmapFinished · M20](RoadmapFinished.md#m20--设计区域对标-qt-creator--qt-designerp2已交付部分已关闭-2026-11-09)。

---

## M21 · 编辑器界面对标 IntelliJ IDEA 的体验优化（P2）——已关闭

> P0 速赢 E1–E3 + P1 停靠化 E4 + 编辑核心 E5–E11 主体交付归档（designer 105 / core 326 门禁全绿）。
> 余项处置：E5「同 `.ui` 双栏各自编辑态」与 E11 中键关闭**登记不做**（需 core 主路径改造）、
> E10 真实诊断数据源注入**转常设入口**、实机确认清单**随关闭结清** →
> [RoadmapFinished · M21](RoadmapFinished.md#m21--编辑器界面对标-intellij-ideap2已交付部分已关闭-2026-11-09)。

---

## M22 · 自定义组件双通道（类 QML：DSL 声明式 + Rust 源码式，自动接入零改框架源码）（P1）——已关闭

> A 组 DSL 声明式 + B 组 Rust 源码式两通道及 C1/C3 生态配套交付归档（「零改框架源码」硬证据
> 2026-10-30 实机取证；使用文档 `documents/custom_component.md` 与 ReadMe §11.4）。
> 余项处置：A5/B4 实机走查**随关闭结清**、C2 设计器消费面**转常设入口**（C1 数据面已就绪）→
> [RoadmapFinished · M22](RoadmapFinished.md#m22--自定义组件双通道类-qmlp1已交付部分已关闭-2026-11-09)。

---

## M23 · 事件泵与回调任务模型：实机验证暴露的缺口（P1）——已关闭

> 2026-11-08 真机 `HYGUI_PERF` 三组对照验收：成立部分（D1 派发即返回、两级高频合并、`callback.slow`
> 判据）就此关闭；G1 泵轮内联渲染前提被实机证伪并回退（出路转 G8）；**G8 长回调移出 UI 线程三阶段
> 已交付**（两段式 `background_task::Task` + `perf::check_admission` 处置分级 + handler 名编译期常量 +
> `documents/background_task.md`），为本里程碑核心验收线。
> 余项处置：G2–G6 **登记不做**（依原验收条款降级）、G1/G7 **维持已定案**、G8 余项**随关闭结清** →
> [RoadmapFinished · M23](RoadmapFinished.md#m23--事件泵与回调任务模型实机验证暴露的缺口p1已关闭2026-11-09)。

---

## M24 · 事件冒泡阻断能力（stopPropagation，必要组件按需拦截）（P2）——已关闭

> E1–E4 核心冒泡阻断通道（Option C 真父链冒泡）交付归档：`Event::stop_propagation` + DSL
> `stop-propagation` 属性（catalog `UNIVERSAL_ATTRS`）+ `global_api` 双通道门面（core 631 测全绿；
> example 演示页 `ac/bubble_stop`）。
> 余项处置：N1–N4 **维持已定案**（交付通用通道，不做预设组件默认阻断，保持零行为变化；定案见
> `documents/widget_factory.md` §13）、⑤ 实机手感**经用户确认（2026-11-09）** →
> [RoadmapFinished · M24](RoadmapFinished.md#m24--事件冒泡阻断核心通道option-c已交付部分)。

---

## 已关闭里程碑（指针）

> 全部里程碑已交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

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
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7/M10/M11/M12/M13/M14/M17/M18），
   便于溯源不断链；进行中里程碑的已完成部分同样归档，本文件只留未完成项
   （**真机待验项一律留在本文件**，用「待实机确认」小节或 `[~]` 标注）；
5. **状态标记口径**：`[ ]` 未做 · `[x]` 已交付（应尽快归档）· `[~]` 部分交付 / 环境阻塞 / 降级不做；
6. 本文件与 RoadmapFinished 之间的双向指针使用标题锚点（`文件#小节锚点`），改名标题时须同步修正反向链接。
