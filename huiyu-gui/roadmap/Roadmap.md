# Huiyu GUI Roadmap

> 本文件为路线图总索引；**当前进行中：M29 · 布局能力补齐**（2026-11-10 点名开工，G0 / G1 / G1b / G1c / G2 /
> G3 / G4 / G7 已交付归档，余项 **G5**（定档前不得开工）/ **G6** `opacity` 见下文
> [M29 · 布局能力补齐](#m29--布局能力补齐p1进行中)）与
> **M26 · 状态机与隐式动画**（P0，**2026-11-14** 交付 V1-V6 并归档，仅余 `[~]` 实机走查，
> 见下文 [M26](#m26--状态机与隐式动画p0已完成v1-v6-已交付-2026-11-14)）、
> **M39 · 条件分支指令 if / else-if / else**（P1，**2026-11-13** 交付 B1-B6 并归档，仅余实机走查，
> 见下文 [M39](#m39--条件分支指令-if--else-if--elsep1进行中)）、
> **M33 · 键盘导航、声明式动作与无障碍最小集**（P1，**2026-11-14** 交付 K1-K4 + 五处同步并归档，
> 判据 5 依赖 M37·W4 `test_driver` 拆期，见下文 [M33](#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-依赖-w4-拆期)）、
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
> 两章正文见下文 [M79](#m79--在途-await-的抢占式取消p1已交付2026-11-18-门禁全过) /
> [M80](#m80--整树重建回注的锁竞争兜底p1已交付2026-11-18-门禁全过)；`[x]` 项与判据读数已在章内就地回写
> （两章**尚未整章归档**，留读数便于溯源；下次归档巡检时按维护规则第 4 条连正文一起移入 RoadmapFinished）。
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
> P0–P3 全档 + 布局能力已按用户指示整批登记为
> **[对照 QML 盘点立项批次（M26–M37）](#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工)**——
> 判据已定、**开工顺序待点名**（M29 / M33 / M39 已被点名），其中 M28 / M30 / M37 含**未拍板不得开工**的前置项（见该批次开头）。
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

## 对照 QML 盘点立项批次（M26–M37 · 2026-11-10 登记，M29 已部分开工）

> **触发来源**：用户诉求（2026-11-10「参考 QML 还缺哪些功能」盘点后的选型结论 —— P0–P3 四档全部登记，
> 布局能力 L1/L2/L3 一并立项）。
>
> **本批次是登记不是排期**：12 条均为「判据已定、开工顺序待用户点名」。依维护规则第 3 条，
> 每条自带「优先级依据」一行；调整优先级时须在该条就地留原因。
> **2026-11-10 首次点名**：用户「按收益最大化，先开始一部分」⇒ **M29 的 G0 + G1 已交付**（下面 M29 段
> 只留未完成项）；其余 11 条仍未开工。
>
> **与 M25 的关系**：M25 覆盖 P0 档的「表达式 + 字段级最小回灌」两半；M26 / M27 / M31 的
> `when:` / `active:` / `{{}}` 条件**必须复用** M25 的 `interp::eval` 出口，**不得早于 M25 收尾开工**，
> 否则会把求值器写第二遍（M25·C2 刚收口的两份重复实现就是前车之鉴）。
>
> **三条待拍板（未确认不得自行推进）**
> - **M28** 与 **M37 的命名空间部分**：与 M22 已登记的「不做」边界直接冲突 ⇒ 需**显式重开** M22 边界；
> - **M30**：anchors 与现有 `weight` / 交叉轴对齐 / M29 主轴分布**同时作用时的优先级覆盖规则**未定 ⇒
>   语义必须先定死（两套布局语义互相覆盖会表现为静默错乱，比缺功能更糟）。
>
> **不在本批次（既有定案，勿重复推荐、勿在各条内顺带做）**：OS 原生拖出/拖入（M15 维持不做）、
> glTF 骨架动画（M8 维持不做）、`preventDefault`/捕获阶段/跨视图冒泡（M24 边界）、
> 响应式属性系统与 property change 通知（M25 边界）、自定义 shader（本批次 M34 登记不做）。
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

## M26 · 状态机与隐式动画（P0）——已完成（V1-V6 已交付 2026-11-14）

> **交付记录归档（维护规则第 4 条）**：触发来源 / 优先级依据 / 现状核实（2026-11-10）/ 本轮范围 /
> V1-V6 落地明细 / 偏差登记五条 / 判据 1-5 的实测依据已全部移入 →
> **[RoadmapFinished · M26 已交付部分](RoadmapFinished.md#m26--状态机与隐式动画p0已交付部分v1-v62026-11-14)**。
> 本段只留真机待验项与「边界与不做」。

**验收判据**（1-5 已交付并归档，见上指针）

- [~] 实机：折叠卡片页（collapsed/expanded + 300ms 过渡手感 · 颜色交叉可见）；隐式面板 background-color 翻转自动补间；
   V5 冲突诊断仅一次 warn（后续翻转仅 padding 变化，颜色始终跟随绑定值）。

**边界与不做**：状态继承与多状态叠加、`onEntry`/`onExit` 脚本钩子、状态持久化；非数值/非颜色的补间（文本内容本身、
图片切换等）一律立即赋值；`opacity` 全渲染链接线本轮不做（淡入观感改由颜色/背景过渡承载）；**不**依赖属性/property-change
通知系统（M25 边界不动）；折叠卡片 height 变化涉及父 VLayout 回流的手感为实机项（无头判据钉的是 tween 端点/告警去重/高频门计数，
不判视觉重排）。
**states ≠ 依赖属性系统**（M25 边界不变，勿在本条内顺带做 property change 通知）。

---

## M27 · Loader 动态装载与按需实例化（P0）——待开工

> **触发来源**：QML `Loader` / `Component`。
> **一句话目标**：运行期按条件装载一段 `.ui` 子树或自定义组件，装载前不占布局、不建 widget、不请求资源。
> **优先级依据**：P0 表达力档，但净收益依赖 M31（虚拟化）与首屏优化诉求才完整，故与 M26 同批、可后置半档。
>
> **现状核实（2026-11-10）**
> - 无 `Loader` / `Component.createObject`（零命中）；**已有** `include:` **编译期**展开（`#[view]` 宏内联，
>   `documents/include.md`）与 `Repeater`（数据驱动展开）⇒ Loader 的净新增是**运行期 + 异步 + 可卸载**，
>   不是「再做一个 include」。
> - 装载正道只有一条：`build_widgets_recursive`（`widget_factory.rs:4556`）是「组件树 → widget 实例」
>   唯一入口，且**内含四处绑定登记点之一** ⇒ Loader **必须复用它**，否则装载进来的子树静默无绑定
>   （正是 M25 反复钉的漏登记炸点）。
> - `.ui` 文本 → `Component` 树的解析能力已具备（`huiyu-gui-ui` parse 链 + designer 同源使用）。

- [ ] **L1 DSL**：`Loader { source: "ui/part/header.ui" active: {{show_header}} as: "header" }`；
  `source` 支持 `{{}}`（M25 出口）⇒ 路径可由表达式切换。
- [ ] **L2 装载/卸载**：`active` 假→真 ⇒ parse → `build_widgets_recursive` → 挂到占位处；真→假 ⇒
  **反向销毁**（widget_registry 摘除 + `attr_bindings.retain` + M25·B1 三张表同步摘除）。
- [ ] **L3 异步不阻塞**：解析与资源预取走 `background_task::Task` 两段式（M23·G8 已交付），
  **回主线程挂载**；装载中不得持 VIEW_REGISTRY 读锁（锁序 `windows → window → VIEW_REGISTRY →
  widget_registry → 单 widget`）。
- [ ] **L4 占位语义**：未装载时 Loader 的 `width`/`height`/`wrap_content` 参与布局，装载后由子件替换 ⇒
  须与 `locate` 的 `is_floating_component`（`locate.rs:51`–`:53`）与 `is_hidden_component`
  （`:68`–`:71`）零/非零占位口径对齐，写进文档判据。
- [ ] **L5 `onLoaded` / `onUnloaded`**：沿用 `#[callback]` 体系，**不新造事件类型**。
- [ ] **五处同步**：①②③④⑤ 全适用（新 tag `Loader` + `source`/`active`/`as` 进 `pair("Loader", &[..])` 字母序）。

**验收判据**

1. 未激活 ⇒ widget_registry 内**无**子件实例（计数断言）且无图片/网络资源请求。
2. 激活后子件绑定生效 —— 含 **`ScrollView` / `Dialog` / `Badge` 内嵌件里**的 Loader
   （与 M25·V3 同一类钉子：登记点覆盖面）。
3. 反复激活/卸载 1000 次 ⇒ `attr_bindings` / `field_attrs` / `widget_registry` 无单调增长
   （**泄漏判据**；卸载路径漏 `retain` 是本项目最典型的静默泄漏形态）。
4. 装载期间 UI 帧不阻塞：`HYGUI_PERF=1` 下 `callback=` 无长尾（沿用 M23 判据口径）。
5. `source` 指向不存在的文件 ⇒ `warn_once` + 占位保留，**不 panic**。

**边界与不做**：不做对象池/虚拟内存式伪装（`as` 只是命名句柄）；不做子树热重载（既有 `.ui` 热重载通道
已覆盖）；不做 QML 匿名 `Component` 原型（DSL 文件即原型）。

---

## M28 · 自定义组件对外契约（P2）——待拍板

> **触发来源**：QML `signal` / `required property` / `property alias`；M22 已交付双通道但把这三项**登记不做**。
> **一句话目标**：自定义组件能对外声明「信号 + 必传属性 + 属性别名」，使用方在 DSL 里即可约束与连线。
> **优先级依据**：定 **P2 而非 P0** —— M22 双通道已跑通「自定义组件 + 回调 + 静态属性」，本条收益是
> 契约约束与可读性，**不解锁任何新能力面**。
>
> **前置拍板（未确认不得开工）**：本条与 **M22 已登记的「不做」边界直接冲突**
> （归档见 `RoadmapFinished.md` M22 段）。用户 2026-11-10 指示「P0–P3 全部登记」⇒ 登记成立，
> 但**开工仍需显式重开 M22 边界**；未重开即实现视为越权推进。
>
> **现状核实（2026-11-10）**：无 `signal` / `Connections` / 事件总线（零命中）；**已有** `#[callback]` 宏 +
> `invoke_callback`（`widget_factory.rs:602`）回调通道，以及 M24 落地的 `global_api` 双通道门面 ⇒
> 信号应长在 `#[callback]` 的**声明侧**，**不新建第二条派发链**。无 `required` 校验：DSL 属性读取只有
> `ui/builder.rs` 的 `get_attr_*` 回退默认值 ⇒「必传未传」当前静默走默认值。无属性别名：
> 自定义组件 DSL 属性名 == Rust 字段名（M22 B 通道实现者自读静态属性，铁律）。

- [ ] **S1 `signal name(参数...)`** ⇒ 编译期生成「组件内 `emit_name(args)`」+「使用方 DSL `on-name: handler`」
  两侧桩；派发**复用 `invoke_callback`**（含其重入降级 `defer_if_reentrant` 语义）。
- [ ] **S2 `required: true`** ⇒ 构建期检查使用方是否传该属性；未传 ⇒ `warn_unknown_tag_once` 同族诊断
  （进程级去重）+ 该实例**不阻断渲染**（降级默认值，保持既有行为兼容）。
- [ ] **S3 `alias`**（内部子件属性透出为组件属性）⇒ 实现为属性读写代理表，走 `set_widget_attr` /
  `get_attr_string`（`builder.rs:152`）既有出口，不新造属性通道。
- [ ] **S4 catalog 与设计器**：新关键字进 `ATTRS` 判定 + 属性面板可编辑 + A1 CST 无损往返
  （designer D3 门禁取样须含带 signal/required 的真实页面）。
- [ ] **五处同步**：①②③④⑤ 全适用；**另加** `huiyu-gui-macros/src/lib.rs` 的
  `#[view]` / `#[view_impl]` / `#[callback]` 三个宏解析面 —— 那是本条主战场。

**验收判据**

1. 漏传 `required` 属性 ⇒ 诊断出现且**只出现一次**（去重）；页面其余部分正常渲染。
2. `emit` 信号 ⇒ 使用方 `on-*` handler 收到、参数按序到达、`await` 语义与既有 `#[callback]` 一致。
3. 信号名与既有事件类型名冲突 ⇒ **编译期拒绝**（不许绕过 `event/event.rs:224` 的 `from_str` 那张表）。
4. 别名读写代理结果 == 直接读写子件属性（等价性判据）。
5. 含 signal/required/alias 的 `.ui` 在设计器 parse→serialize **diff-free**。

**边界与不做**：不做 moc 式元对象/运行时反射；不做 `Connections { target: ... }` 任意对象连线
（一期只「组件内 emit → 使用方 on」）；不做命名空间前缀（归 M37，同样撞 M22 边界）。

---

## M29 · 布局能力补齐（P1）——进行中

> **触发来源**：QML Layouts 对照 + 用户 2026-11-10「布局新增项」选型（＝盘点里的 L1 + L2 档）；
> 同日用户「按收益最大化，先开始一部分」点名开工 ⇒ **G0 + G1 已交付**，依维护规则第 4 条归档于
> **[RoadmapFinished · M29](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10)**；
> 本段只留未完成项（**G5 / G6**）；**G1c 演示页 2026-11-11 补齐**、**G3 网格四项增强 2026-11-11 交付**、
> **G1b 自绘容器接入 2026-11-11 交付**（其 ⑤ 演示页与判据 1 实机重跑两项余项已于 **2026-11-13** 补齐，
> 见下「G1b 余项」两条）、**G2 换行 / G4 懒切页 StackLayout / G7 词法器放开 `|` 均已于 2026-11-13 交付**
> （M29 仅剩 G5 别名与 G6 `opacity` 两档未做）。
> **一句话目标**：补齐**主轴分布 / 换行 / 网格跨格 / 懒切页容器**，**不新增第二套布局引擎**。
> **优先级依据**：P1 —— 不解锁新范式但天天用到；且完全不动 locate 主结构，风险面最小。
>
> **交付记录归档（维护规则第 4 条）**：G0 / G1（2026-11-10）、G1b（2026-11-11）、
> **G1c / G2 / G3 / G4 / G7 与 G1b 余项（2026-11-11 ~ 2026-11-13，含判据 1-5 的实测读数、四宿主等值
> 表格与两只取证 oracle 的口径差异）** 已全部移入 →
> **[RoadmapFinished · M29 第二批](RoadmapFinished.md#m29--布局能力补齐p1已交付部分第二批2026-11-11-至-2026-11-13)**
> （前两批：[G0 + G1](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10) ·
> [G1b 自绘容器接入](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)）。
> **本段只留未完成项（G5 / G6）与 `[~]` 真机待验项**，`[x]` 条目正文不再重复；
> 各档的金标数字与实现细节以归档章为事实源。

- [ ] **G5 别名** —— **立项口径已被证伪，待定档；定档之前不得开工**（原文写的是「`Row` → `HLayout`、
  `Column` → `VLayout` 进 catalog `ALIASES`，零逻辑成本」，2026-11-10 源码核实为**假**）：
  ① **`Column` 这个名字已被占用** —— 它是 `Table` 的**列结构性 tag**（`RESERVED_TAGS` 在列，
  `widget_trait.rs:14895`/`:14913` 与 `widget_factory.rs` 五处 `tag == "Column"` 消费），做别名等于把
  表格列定义抢成竖向容器，必破版；`Row` 同理需**重新提名**。
  ② **别名不是「加一行表」** —— `ALIASES` + `canonical()` 只在 catalog / designer **反查面**消费，
  **不在构建主路径上**；既有别名（`Text` / `TextInput` / `ProgressBar`…）的真实形态是**工厂 match 臂的
  `|` 分支**（`widget_trait.rs:12449` `"Label" | "Text" =>`）。
  ③ **容器 tag 是硬编码字符串匹配** —— 全仓 40+ 处 `"VLayout"` 字面量判定（`widget_factory.rs` 12、
  `tab.rs` 10、`scrollview.rs` 7、`list.rs` 6），布局侧 `is_vertical = parent.tag == "VLayout"`
  更是只认一个名字 ⇒ 只加 `ALIASES` 行的结果是**新的空头登记**（目录查得到、设计器拖得出、构建认不出），
  正是 G0 刚堵住的那类洞。
  **前置定档**：需先在 `locate` / 工厂之前的**某个统一位置**做一次树遍历完成 tag 归一 —— 该位置未定档即开工
  视为越权。完整证据链见 [RoadmapFinished · M29](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10)
  的「立项口径更正」节。
- [ ] **G6 `opacity` 接线**（门禁⑭ 例外表已带理由认领）：需 Widget trait 级 alpha 通道
  （`widget_trait.rs` 里 `TODO: Widget trait 暂不支持 opacity` 是硬前提），还要与伪类色、`Label` 自绘、
  动画目标属性三处对齐口径 ⇒ 与「不动主结构」的批次约束冲突，故单独成档；接上后**必须**同步摘除例外条目
  （否则 `universal_attr_exceptions_are_still_needed` 反向追踪会红）。

- [ ] **五处同步适用性**（口径长期有效；G0 / G1 / G1b / G3 / G4 / G7 各档的实测明细已于 2026-11-11 ~ 2026-11-13 随交付归档，见上指针）：G0/G1/G2/G3 的属性**由 locate 泛化消费**
  ⇒ 只进 `UNIVERSAL_ATTRS` + ④⑤，**不进 `ATTRS` 字母序、不建工厂臂、不改组件结构体**（这正是 G0 里
  `align`/`gravity` 被误登记的成因）。**G0/G1 实际落地为**：③ `UNIVERSAL_ATTRS`（加 `justify-content`、
  摘 `border-style`）+ ④ `documents/container.md` + **门禁⑭**（泛化消费属性新增的长期守卫）；
  ⑤ 演示页**已于 2026-11-11 由 G1c 补齐** ⇒ G0/G1 的同步口径就此闭环。**G1b 实际落地为 ④**（同日，
  `documents/container.md` 的适用面 + 不适用清单 + 实现位置三面已改写；两份总表 `ReadMe.md §4.2/§7.7`
  与 `ReadMe-en.md §4.2/§7.6` 同口径同步，并修掉其中一条**从未存在过的**描述 —— 通用属性表把
  `h-align`/`v-align` 写成「layouts: `start/center/end/stretch`」，而实测全仓 `"stretch"` 零消费点）；其 **⑤ 已于 2026-11-13 补齐**
  （「G1b 余项」两条已于 2026-11-13 销项，实测记录已归档）—— 因不能照 G1c 的办法做（自绘容器的落位由宿主组件自己的绘制循环产出、`locate`
  拿不到），页面测改走「构造组件 → `List::get_clicked_child` 读回子件落位」形态（绘制与命中同口径），演示页
  `assets/ui/ac/layout_selfdraw.ui` + `src/view/layout_selfdraw.rs`。G6/G7 同为泛化消费，改 `locate` / 词法器即可，
  不动五处中的 ①②③（**G7 已于 2026-11-13 交付**：只改 `tokenizer.rs` 的 `PipeIdent`，仍不动 ①②③）；
  G4 新增 tag ⇒ ①②③④⑤ 全适用（**已于 2026-11-13 交付**，五处同步实测随 G4 归档，见上指针）；G5 在定档后重估。

**验收判据**（判据 1-5 已交付并归档，见上指针；此处只留未完成项与其 `[~]` 处置）

6. 越界绘制 ⇒ `needs_full_render` 必须置位：跨格、换行溢出、负 slack 三种情形各一条测试
   （增量渲染留残影在本案有先例，勿凭手感判断）。
   - [~] **G3 的处置（2026-11-11，跨格那一档，如实留因）**：`needs_full_render` 是 **core 脏区体系**里的
     registry 字段（`widget_trait.rs` 定义，由 `set_*_data` / show-hide / Splitter 回注等路径置位），
     而 `locate.rs` 只产出 `LayoutResult` ⇒ **布局侧无权置位**，故本条要求的「置位测试」在 G3 里落不到
     locate 上；改以两条实测代偿并写清覆盖面：
     · **缩放路径本就不可能留残影** —— `app.rs::handle_window_resize` 在尺寸变化时走
       `locate_with_size` + `build_widgets_for_view_sync`（**整树重建**），且**无论逻辑尺寸是否变化**
       都无条件 `on_dirty_update` + `win.draw()`（整幅 present，为的是 DPI 变化时缓冲区物理尺寸对齐）
       ⇒ `auto-fit` 随窗缩放的每一帧都是全量帧，不存在增量脏矩形漏画的空间；
     · **不越界不变式**代偿「越界绘制」的风险面：金标 `grid_col_span_merges_cells_by_two_tracks_plus_one_space`
       断言四件右/下缘不越 320×220，页测 `g3_grid_page_places_items_per_the_delivered_semantics` 对
       `grid.ui` 全部 7 个网格逐件断言右/下缘不越容器盒；
     · **未覆盖（诚实列出）**：显式 `rows` 下跨格仍可能溢出盒子 —— 那是定案语义 ② 保留的改造前既有行为
       （「装不下即照旧溢出」），**不**在本批不变式覆盖范围内；另：三种情形的**渲染侧置位测试均仍未做**
       （G1 的 `slack < 0` 金标只钉住布局侧不位移，不等于置位）。**换行那一档已随 G2 于 2026-11-13 处置**：
       布局侧由 `flow_wrap_plan_keeps_oversized_item_on_its_own_line`（超宽件独占一行）+ resize 路径整树重建
       （`app.rs::handle_window_resize` 无条件全量 present，与 G3 那档同一论证）代偿；**渲染侧 `needs_full_render`
       置位测仍未做**（与跨格、负 slack 两档同口径留因，布局侧无权置位、非本批能落在 locate 上）。
- [~] 实机：响应式表单页（`flex-wrap` + `justify-content` 随窗口缩放）、四页 `StackLayout` 切换手感。
  **G2/G4 演示页已就位可供手测**（`assets/ui/ac/flex_wrap.ui` + `assets/ui/ac/stack_layout.ui`），但「随窗口连续缩放的换行/切页手感」属人工体验判据、无头不可断言 ⇒ 仍未做（其几何正确性已由无头金标 + 判据 3/5 覆盖）。

**边界与不做**：不做 CSS 完整 flex（`order` / `flex-basis` / `align-self` 全家桶）；不做约束求解
（归 M30）；`PathLayout` 不在本条范围；`Splitter` 的**分隔面板布局本身**不在本条范围（只在 G1b 里
作为「子件对齐消费面」被顺带覆盖）。

---

## M30 · 锚点布局体系（P2）——待拍板

> **触发来源**：QML `anchors`（盘点里的 L3 档）。
> **一句话目标**：给 `.ui` 一套类 anchors 的关系定位，使**窗口任意缩放不破版**（现有 `FloatLayout`
> 只有绝对坐标 + 百分比，缩放即散版）。
> **优先级依据**：定 **P2 而非 P1** —— 能力价值高，但改造面横跨布局 / 命中测试 / 增量脏矩形 /
> 内嵌件容器（Splitter·Tab·ScrollView 的子件坐标系），属「另一量级」，不宜与 M29 混做。
>
> **前置拍板（不确认不得开工）**
> - **A0 优先级覆盖规则**：anchors 与 `weight`、与 `h-align`/`v-align`、与 M29·G1 分布**同时作用于同一
>   子件**时谁赢 —— 必须先出一张定案表。不定就实现 ⇒ 两套布局语义互相覆盖，表现为静默错乱。
> - **A0b 作用域**：anchors **只作用于 `FloatLayout` 内**（成本可控、语义清晰、能力面缩水）vs
>   全容器通用（需改主遍历结构）。**建议先做前者**，通用化列为该条的后续档。
>
> **现状核实（2026-11-10）**：无 `anchor*` 属性 —— 注意 `widget_factory.rs` 里命中的 `anchors`
> 全是**常驻层 `persistent_anchors`**（同名不同义，勿据此误判已有）；布局管线 `locate_component` 是
> **自顶向下单次遍历**，而 anchors 需要**依赖图求解** ⇒ 位置上必须在 `locate` 之前，结构上是新增阶段。

- [ ] **A1 属性组**：`anchor-left` / `-right` / `-top` / `-bottom`（取值 `parent` 或兄弟 `id`）+
  `anchor-margin-*` + `fill-to` + `center-in` + `anchor-h-spacing` / `v-spacing`。
- [ ] **A2 依赖图构建 + 环检测**：不可解（环 / 自相矛盾）⇒ **编译期诊断** + 该子件退化为绝对定位，
  不死循环、不 panic。
- [ ] **A3 求解落点**：新模块 `huiyu-gui-ui/src/layout/anchor.rs`，在 `locate_component` 之前对目标容器
  子集求解，产出 x/y/w/h 交回主流程（**不改主遍历结构**，降低回归面）。
- [ ] **A4 命中测试一致性**：anchors 结果必须进同一套矩形（`huiyu-gui-ui/src/tree/hitmap.rs`），
  否则点击区与绘制区错位。
- [ ] **A5 增量与 resize**：anchors 随窗口尺寸变化 ⇒ 命中 `apply_layout_bindings` 的整树重排分支
  （M25·B3 的前置门要认它）；resize 帧成本须实测（与 M19 高分屏成本剖面同一口径）。
- [ ] **五处同步**：属性组由 anchor 求解器泛化消费 ⇒ `UNIVERSAL_ATTRS` + ④⑤；若改做独立
  `AnchorLayout` tag ⇒ ①②③④⑤ 全适用。

**验收判据**

1. 环检测：`a→b→a` 出诊断且页面其余正常渲染，**不死循环**（带超时看门狗的测试）。
2. 任意缩放不破版：窗口从 min 到 200% 连续 50 档 resize，关键锚点件四边距离误差 ≤ 1px
   （求解结果可无头断言，不必截图）。
3. **与 A0 定案表 100% 覆盖**：`weight`+anchors、`justify-content`+anchors、`h-align`+anchors 三种混用
   结果与文档表格逐条一致（本条是该风险的唯一防线）。
4. 热区正确：anchors 定位件的点击/拖拽与绘制位置一致（复用 M15 拖拽测试夹具）。
5. resize 帧成本：200 个锚点件容器连续 resize 的单帧布局耗时**不劣于**同规模 `VLayout`。
- [~] 实机：一个真正"任意缩放不破版"的复杂页（左树 + 右详情 + 底状态栏）作为长期回归样板。

**边界与不做**：**不做 `ConstraintLayout`**（anchors 已覆盖其需求，而约束求解的不可解/冗余诊断成本
对本框架不成比例）；不做 `when` 条件锚点（动态切换由 A1 属性组 + M25 绑定表达）。

---

## M31 · 数据密集视图基座（P1）——待开工

> **触发来源**：性能侧缺口（QML `ListView` + `Delegate` 虚拟化 / `SortFilterProxyModel`，盘点 P1 档）。
> **一句话目标**：让 List/Tree 用上 Table 已有的视口裁剪；抽公共「模型驱动 + 可视区间 + 行件回收」基座；
> 在其上加 `GridView` 与排序过滤代理。
> **优先级依据**：P1 —— 这是**唯一的规模性性能缺口**，且与 M25·B4「整表 clone」叠加时最痛。
>
> **现状核实（2026-11-10，本条立项依据，务必先读）**
> - **Table 已裁剪**：`component/widget/table.rs:4683` 一带按 `start_row..visible_rows` 只渲染可视行。
> - **List 未裁剪**：`component/widget/list.rs:1553` 是 `for i in 0..effective_count` **全量遍历**；
>   **Tree 同样全量** ⇒ 万行 List 每次回灌/绘制都付全量代价。
> - `List` 的 `item-count` / `count` 只是**静态条目数量**（`documents/list.md:62`），**不是**多列网格
>   ⇒ `GridView` 净新增。
> - **Table 已有排序**（勿再误报为缺失）；无「过滤 / 代理模型」层。

- [ ] **D1 抽公共基座**：新建可视区间计算 + 行委托回收件（`huiyu-gui-core/src/component/virtual_view.rs`
  或等价位置），List / Tree / GridView 三家共用；**禁止**三家各写一份裁剪循环。
- [ ] **D2 List 接入**：按滚动偏移 + 行高算 `start..end`，委托行件**复用**（按模板 id 分桶）。
- [ ] **D3 Tree 接入**：先展平可见行序列（折叠节点不进序列），再复用 D2 同一区间逻辑。
- [ ] **D4 `GridView` 新 tag**：`model` + `delegate` + `columns`/`min-cell-width` + 滚动 + **走 D1 基座**。
  与 M29·G3 明确分工：G3 是**静态容器**，D4 是**模型驱动 + 虚拟化**。
- [ ] **D5 排序过滤代理**：做在**数据侧**而非逐组件（`index → source` 映射表供 D2 区间计算消费），
  DSL 形态二选一在开工时定案：`SortFilter { model: {{rows}} by: "name" order: "asc" match: {{kw}} }`
  或组件上 `sort-by` / `filter-by`。**数据本身不重排**（避免与 M25·B4 整表 clone 叠加）。
- [ ] **五处同步**：D1/D2/D3 不改 DSL ⇒ 只动 ④⑤（性能对照演示页）；D4 新 tag 全适用；
  D5 新属性 ⇒ ①②③ 适用。

**验收判据**

1. **裁剪生效**：10 000 行 List 的**委托实例数 ≤ 可视行数 + 缓冲**（计数断言；不写「应该更快」这类无判据条目）。
2. 滚动正确性：快速滚动/回滚后行内容与源数据一一对应（无错位、无重复行）——虚拟化的头号事故，
   用固定 seed 的区间序列断言。
3. 行件复用不串状态：选中 / 悬停 / 输入态随行号正确转移或被显式清除（口径写死）。
4. **与 M25 的接口**：脏集回灌时**只重灌可视区间**（`sync_view_data_for` 与 D1 区间取交集），
   非可视脏行走「按需取数」。
5. D5 代理：`index → source` 映射双射且稳定；点击过滤集第 3 行取到的确为源第 N 项。
6. **三后端门控**：判据 1–5 在 tiny-skia / vello_cpu / wgpu 三个 feature 下同样成立
   （后端矩阵口径见 M8·G2 先例）。
- [~] 实机：万行 List 与 2000 项 GridView 的滚动帧率与内存，与改造前**同页对照数字**。

**边界与不做**：不做数据流式增量加载（`documents/background_task.md` 已覆盖）；不做多级表头分组树；
**不做 `mark_dirty` 之外的响应式模型通知**（M25 边界）。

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
- [~] 实机：触摸板双指缩放图片页、长按弹菜单、四向 swipe 切换。

**边界与不做**：不做学习式手势识别；不做 >2 指复杂姿态；不做 OS 原生拖出（M15 维持不做）；
**不做 `preventDefault` 类阻断语义**（M24 已定案，本条只做归属仲裁）。

---

## M33 · 键盘导航、声明式动作与无障碍最小集（P1）——进行中（K1-K4 已交付，判据 5 依赖 W4 拆期）

> **触发来源**：QML `Tab` 焦点链 / `Shortcut` + `Action`、Qt 的无障碍桥接（盘点 P1 档）。
> **一句话目标**：Tab 键焦点链 + 可复用的 Action/Shortcut 声明 + 屏幕阅读器**最小语义数据面**。
> **优先级依据**：P1 —— 桌面可用性硬缺口（键盘完全走不通），且无障碍是合规前置。
>
> **交付记录归档（维护规则第 4 条）**：现状核实（2026-11-10）/ 本轮范围（2026-11-14）/
> K1 焦点链 · K2 模态焦点域 · K3 声明式 Action · K4 无障碍数据面的落地明细（含 29 项无头单测分布）/
> 五处同步 ③④⑤ 实测 / 判据 1-4 / 偏差登记五条已全部移入 →
> **[RoadmapFinished · M33 已交付部分](RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1已交付部分k1-k42026-11-14)**。
> 本段只留判据 5（阻塞拆期）与 `[~]` 真机待验项。

**验收判据**（1-4 已交付并归档，见上指针）

5. ⬜ **键盘可达性回归**：**本轮不做**——判据 5 依赖 `test_driver` 脚本化按键门面（M37·W4，当前未实现）⇒ 保持 `[ ]`、拆期；本轮以无头单测覆盖 K1-K4 核心行为，**不做全示例页脚本走查、不谎称取证**。
- [~] 实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`——**平台原生桥（UIA/AX/ATK）本轮显式不做**⇒ 仅无头数据面（`query_accessibility_tree`）为准，各端屏幕阅读器实机取证待有原生桥里程碑后补。

**边界与不做**：不做完整平台无障碍桥接（UIA/AX/ATK）；不做焦点动画与焦点管理可视化编辑；不做方向键网格导航
（Table/Tree 已有局部行为，通用化列后项）；不做 `test_driver` 门面本体（属 M37·W4，判据 5 依赖项）。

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
  `documents/scene3d.md`「渲染管线内部」节，**改动前必读**），**不逐粒子标脏**。
- [ ] **五处同步**：T1 的 `class` ⇒ `UNIVERSAL_ATTRS` + ④⑤；`Style` 新块 ⇒ catalog 登记 + designer
  A1 CST 无损；T5 新 tag ⇒ ①②③④⑤ 全适用。

**验收判据**

1. 选择器命中金标：≥ 20 例表（tag / class / id / 后代 × inline 覆盖 × 主题回退）逐例断言最终属性值。
2. 层叠表无歧义：同一属性被三个来源同时指定 ⇒ 结果与 T2 表一致（出现歧义即测试红）。
3. 系统切换联动：`set_system_scheme_mock(dark)` 喂参（仿既有 `should_sync_view` 测法）⇒ 已建视图
   属性重放且 **widget 实例数不变**。
4. T4 成本闸门表**进文档**，每个后端的「启用 / 降级」结论都有数字依据（**无数字不勾**）。
5. T5：粒子发射期间脏区仅覆盖粒子层矩形（不整页重绘），帧率不劣于同面积 Image 动画。
- [~] 实机：深浅色切换全示例页走查（图片与自定义色是否需要另一套调色板 —— 先记账不实现）；
  三后端模糊对照截图。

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
- [ ] **五处同步**：①② 工厂臂/LayoutType ⇒ P1/P2/P4 **不新增 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `UNIVERSAL_ATTRS` + `guess_kind` 已同步（`elide`/`max-lines`）；④ 文档 ⇒ `label.md`（elide/max-lines/measure_text/逗号回退）+ `button.md`/`tab.md`/`table.md`/`list.md`（elide/max-lines 属性行）；⑤ 演示页 ⇒ `ac/text_overflow`（elide 三档 × max-lines + run 切段 + measure_text 读数）+ `launcher.ui` 入口。**P3 的五处同步随 P3 本体一并推迟**（本轮不做）。

**验收判据**（1-3 已交付并归档，见上指针）

4. ⬜ RTL（P3）：**本轮不做**——镜像后 hit-test 与滚动边界正确无法在 Windows-only 无 RTL 页面下取证 ⇒ 保持 `[ ]`、拆期见 P3 条目；`direction` 不进 `UNIVERSAL_ATTRS`。
- [~] 实机：emoji / 图标字体在四端（含 M12 的 wasm 字体外置通道）落地对照截图；RTL 页面走查 —— **本机 Windows-only 无法四端取证**，run 切段机制以「缺字体不 panic、有则回退」的无头/代码审查为准，落地截图待有各端实机时补。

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
- [~] 实机：托盘菜单与 OS 通知（N3）——**本轮未做**（N3 阻塞未开工）；N1/N2/N4 的桌面实机走查待一次 GUI 会话补（无头门禁已覆盖核心行为）。

**边界与不做**：不做数据库 / SQL 接入（用户未选，且属独立能力域）；不做插件热加载；
不做多窗口工作区持久化；N3 的系统级前台焦点 API 与托盘/通知原生桥在拍板前不做（零 C-FFI）。

---

## M37 · 网络与生态（P3）——待拍板（部分）

> **触发来源**：Qt `WebSocket` / QtQuick Controls 版本化 / `TestCase` 类 UI 测试（盘点 P3 档）。
> **一句话目标**：WebSocket 与传输增强 + 组件库版本化与命名空间 + **UI 自动化测试基座**。
> **优先级依据**：P3；但 **W4 例外**——它是 M33 判据 5 与 M29 判据 1 的执行手段，
> 若那两条要先开工，W4 须**提前半档**。
>
> **现状核实（2026-11-10）**：`component/widget/network.rs:642` 只有 `TcpStream::connect_timeout`
> 做连通性探测；`hls_http.rs` 是自己写的 `std::net::TcpStream` 极简 HTTP（HLS 取分片专用）⇒
> **无 WebSocket、无上传/下载进度流、无断点续传**；`documents/network.md` 亦无 ws。
> 组件库：M22 双通道已交付，但**命名空间前缀在 M22 登记不做** ⇒ 本条 W3 **需重开该边界**（同 M28）。
> UI 自动化：designer 98 测 / core 631 测都是**单元**级，且 `invoke_callback` 是 `pub(crate)` ⇒
> **core 侧无公开的事件注入门面**（designer 进程内可用，外部不可）⇒ W4 是净新增。

- [ ] **W1 WebSocket**：连接 / 发送 / 心跳 / 自动重连（退避参数化）。
  **开工前置**：先出「四端实现方案对照表」再写代码 —— 桌面（纯 Rust 帧实现 vs 引库）、
  web（**必须** `web_sys` 原生 WS）、Android（JNI vs 纯 Rust）、iOS，受「零 C/FFI」与 wasm 体积约束。
  **方案未定不写实现**。
- [ ] **W2 传输增强**：上传（进度 / 取消 / 多文件，复用 `documents/upload.md` 组件底层）+
  下载（进度 / 断点续传 / 落盘目录选择）。
- [ ] **W3 组件库版本化与命名空间**：`manifest` 侧 `version` + 使用侧 `import "ui/lib/@1.2"` 式前缀。
  **前置：显式重开 M22 的「命名空间不做」边界**（未重开不得开工）。
- [ ] **W4 UI 自动化测试基座**：公开 `test_driver` 门面 —— 按 binding id 定位 widget → 注入事件 →
  读回属性 / 截图哈希对拍。目标**不是**做测试框架，而是让「键盘可达性」（M33 判据 5）与
  「布局等价性」（M29 判据 1）这类判据**可脚本化**；两条互为验收依赖。
- [ ] **五处同步**：W1/W2 新 tag/属性 ⇒ ①②③④⑤ 全适用；W3 动 catalog 与 include 解析面；
  W4 纯门面 + 文档。

**验收判据**

1. W1：与本地 echo 服务端往返 10 000 帧无丢包无乱序；断线自动重连且**不双发**；wasm 端经 `web_sys` 通过。
2. W2：进度单调不回退；取消后**无残留半文件**（或半文件可续传，二选一定死并写进文档）。
3. W4：**用它把 M33 判据 5 与 M29 判据 1 写成脚本**（自证消费 —— 不做无人使用的门面）。
- [~] 实机：Android 后台切换 / 网络切换下 WS 长连行为结论。

**边界与不做**：不做 HTTP/2、gRPC、MQTT（各为独立协议栈量级，用户未点名）；不做 OS 拖出（M15 维持不做）。

---

### 本批次建议开工顺序（依赖链，非排期）

1. **M25（进行中）收尾** → 表达式出口与脏集索引是 M26 / M27 / M31 的公共前置。
2. **M29 布局补齐** + **M35 文本**：都不动主结构、直接改善日常开发体验；M29 的 G0（`align`/`gravity`
   空头登记 + 防复发门禁）**已于 2026-11-10 插队交付**（连同 G1 主轴分布），G1c / G3 / **G1b**
   **已于 2026-11-11 交付** ⇒ 该档剩余顺序为
   **G2 换行 > G4 切页 > G6 `opacity` 接线 > G7 词法器放开 `|`**；
   **G1b 余项（⑤ 演示页 + 判据 1 实机重跑）建议与 G2 同批做**（两者都要一次 GUI 会话取证，
   且 G2 的换行金标本就要求同时钉住尺寸估算与实机读数）；G5 别名在定档前不入队（见该条）。
   **2026-11-16 状态**：G2 / G4 / G7 与 G1b 余项已于 2026-11-13 全部交付归档 ⇒ 本档只剩 **G5**（定档前不入队）
   与 **G6** `opacity`；M26 / M33 / M35 / M36 / M39 / M41 / M42 / M43 亦已各自点名交付，交付正文一律见各章「交付记录归档」指针。
3. **M31 虚拟化基座**：与 M25·B4 强耦合（脏集 × 可视区间交集），越晚做两边接口改动越大。
4. **M26 states / M27 Loader**：依赖 M25 求值器；M27 的卸载路径依赖 M25·B1 三张表的成对失效点。
5. **M32 手势 + M33 键盘/无障碍**：同一族「输入」，建议连续做；M33 判据 5 需 M37·W4 门面 ⇒
   **W4 提前半档**。
6. **M34 样式与视觉**：T4 前先出成本闸门表（无数字不实现）。
7. **M36 / M37（P3）**：发布期需求。
8. **M30 anchors** 与 **M28 / M37·W3**：各自含**待拍板项**，在拍板前不进入开工队列。

---

## M39 · 条件分支指令 if / else-if / else（P1）——进行中

> **触发来源**：用户 2026 需求「在 `.ui` 里为连续兄弟组件写类 Vue `v-if` 的互斥条件分支」。
> **一句话目标**：给**连续兄弟组件**标注 `if` / `else-if` / `else`，求值为真的**第一个**分支照常构建、
> 其余分支整棵子树不建件/不占位/不渲染/不响应事件——且**不新写第二个求值器**、不新增第二套显隐链路。
> **优先级依据**：P1 —— 高频表达力，且实现是既有 `hidden` 通道的语法糖，风险面小（不动 locate/build/render 主结构）。
>
> **交付记录归档（维护规则第 4 条）**：现状核实 / 与 M27 `Loader` 的正交性登记 / B1 折叠 pass ·
> B2 catalog 登记 · B3 唯一接线点 · B4 Repeater 行作用域 · B5 演示页 · B6 文档的落地明细 /
> 判据 1-6 的单测名已全部移入 →
> **[RoadmapFinished · M39 已交付部分](RoadmapFinished.md#m39--条件分支指令-if--else-if--elsep1已交付部分b1-b62026-11-13)**。
> **本里程碑未关闭**：真机走查未做 ⇒ 只归档已交付正文，不进「已关闭里程碑（指针）」清单。

**验收判据**（1-6 已交付并归档，见上指针）

- [~] 实机：`ac/conditional_branch` 演示页真机走查（五分区逐一验证显隐随字段翻转、Repeater 各行独立、失败容错不整页消失）。

**边界与不做**：`Badge` 根上的 v-if 不生效（`is_hidden_component` 对 Badge `hidden` 有自有语义、恒返 false，
一期登记为限制、不改 Badge 语义）；**List/Tree/Table 虚拟化行**行作用域 = **Phase 2**（在各行构建处逐行求值、
改动面较大、独立分期）；不做 v-show（仅显不隐、`visible` 语义另议）、命名空间前缀、`if`/`for` 语句块
（属 M27）、条件里赋值/副作用、依赖追踪/响应式属性系统（M25 边界不变）。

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
- [~] 实机：两窗同时显示 rail、尺寸相异，各自 resize / 最大化 → 两侧条带几何与内容内缩各自正确、
   高亮互不窜；关掉带 rail 的窗再开（id 复用）不残留旧实例。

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

- [~] 实机：`scripts/verify_rail_overlay.ps1` 基线像素 RGB(111,155,216) = `#6f9bd8`——`active-group` 高亮跨整树重建
   存活是本族唯一能被像素证实的判据（其余六件的态无固定像素基线，靠单测钉）。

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
> 本段只留 `[~]` 实机走查项与「边界与不做」。

**验收判据**（1-4 已交付并归档，见上指针）

- [~] 实机：本仓无「视图调过 `mark_dirty` 后再改集合」的页面，节流态无像素级现场；惰性默认态由
   分页演示页手测（翻页行数据须跟着换；该页现有 `request_data_sync` 已非必需，仅作保险）。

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
> **本段只留半成品与偏差余项**——下列每条在归档章都有对应的源码级依据，不得当作「已按立项交付」。

- [x] **X6（已交付 2026-11-18，本轮按原文后半句落地）`@command` 派发链与 ScrollView 内嵌的常驻断言**：
  原文设想「等 `test_driver`（M37·W4）」，本轮改走**「直接调派发入口 + 读回事件」的注册层测**那条替代方案，
  四条派发腿各补门禁（全部常驻 `#[cfg(feature = "tiny-skia")]`）：
  ① 主路径 Overlay 命中臂 → `dropdown_m43_tests::command_events_travel_the_overlay_chain_with_the_factory_mapped_value`
  （展开 + 注册 Overlay + `@visible-change=true` 且**无** Command；点第 2 行 ⇒ `Command{id:31,"copy"}` + 收起 + 注销 +
  `@visible-change=false`）；
  ② 兜底臂 → `command_still_dispatches_when_the_overlay_entry_does_not_claim_the_point`（摘掉条目后点面板行仍须派发并收起，
  不许静默吞掉）；
  ③ 反向判据 → `separator_and_disabled_rows_never_produce_a_command`（分割线/禁用项不派发且面板保持展开）；
  ④ 内嵌件真端到端 → `inner_dropdown_in_scrollview_dispatches_command_with_the_template_id`（顶层 ScrollView 内容模板里的
  Dropdown，以**模板 id** 注册 Overlay、以模板 id 派发 `@command="copy"`，并钉住**只派一次**）。
  ⚠ **与原文设想的差别（照登）**：原记「三处派发站点」实为**四处**（第四处 `scrollview.rs:3316` 是内嵌件冒泡臂）；
  而这条第四腿**实测不可达**——`handle_content_click` 的内层命中门是**子件自身矩形**（= 触发器），面板矩形落在其外，
  面板行永远由注册表 Overlay 命中臂接手 ⇒ 该臂的 `take_pending_command()` 定性为**防代码漂移的防御臂**，
  并以 `inner_dropdown_tests::panel_row_is_not_claimed_by_the_container` 钉住「容器不接手 ⇒ 不双发」。
  同批 ①②③ 一次通过（`--lib dropdown_m43` **9 passed / 0 failed**），④ 与 X11 的两条同批绿。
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
- [x] **X11（本轮 X6 取证时新发现，已修 + 门禁）ScrollView 滚动不收起内嵌 `Dropdown` 面板**：
  病例 —— `scrollview.rs::collapse_inner_expanded_selects` 的 tag 白名单里有 Select / DatePicker / ColorPicker /
  Cascader / TreeSelect / Tooltip / Pagination，**独独漏了 `Dropdown`**（一行 `|| c.tag == "Dropdown"`）。
  后果：浮层以屏幕坐标定锚、不随内容滚动，故内容一滚走菜单面板就**悬在屏幕原处**，且点早已滚出视口的行仍照常
  派发 `@command`（用户点到的是空白背景上的残留画面）。修法与 Select 同口径：滚动即 `hide()` + 冒泡
  `InnerSelectOverlayReq::Unregister(模板 id)` + 标脏子件，并**显式取走** `hide()` 置的 `pending_visible_change`
  （宿主侧收起不是用户主动折叠，不该冒成一条迟到的 `@visible-change`）。
  门禁：`scrollview.rs::inner_dropdown_tests::scrolling_collapses_the_inner_dropdown_and_bubbles_unregister`
  （收起 + 注销 + **无** `@visible-change` + 内嵌件标脏）。
  文档纠误：`documents/dropdown.md`「ScrollView 内嵌」一节原写「滚动时面板**跟随触发按钮位置更新**」——与实现和物理
  事实都不符，已整段改写；`documents/scrollview.md` 注意事项补上「滚动即收起」的完整组件清单与本条病例。
- [ ] **X12（观察项，本轮只登记、未修未实测）Tab 页没有浮层冒泡通道**：`grep` 取证 ——
  `take_pending_overlay()` 的 7 个调用站点**全部**是 ScrollView；`tab.rs` 里 `dropdown::Dropdown` 零命中、
  `InnerSelectOverlayReq` 零命中，页内件的 Select 臂只做失焦/悬停清理。⇒ 把 `Dropdown`（以及 Select / DatePicker
  等浮层类件）**直接写在 `TabPage` 里**（不套 ScrollView）时，容器侧无 Overlay 注册/注销通道可走。
  现有示例与业务页一律 `TabPage { ScrollView { … } }`，故该形态是否真的不可用**未实测**（需一条端到端用例定生死：
  是直接不可点、还是被注册表 `find_expanded_dropdown` 兜底臂接住）。修法与 ScrollView 同构（`pending_overlay` +
  宿主代标脏 + 滚动/切页收起），改动面在 Tab 的事件转发链，待排期。

**验收判据**（判据 1-8 的逐条实测状态已归档，见上指针）

- [~] 实机：分割按钮模式下主按钮与箭头区域的点击热区划分准确（竖线两侧不串击）；hover 触发在
   快速划过相邻 Dropdown 时不误展开（防抖生效）。
   ⚠ hover 一档此前**根本无法实机验证**——移动路径没接线（X9），面板永不展开；本轮接线后是**首次**可走查。
- [~] 实机（余项批次新增，无头单测只能钉几何数值、钉不了观感）：贴近视口右缘 / 下缘的 Dropdown 面板
   翻转与夹取不出屏（演示页 `ac/dropdown` 末节「靠右缘弹出」）；12 项长列表面板限高 8 行 + 滚轮滚动时
   高亮行与点击行**跟着滚动偏移走**、且背后内容不被带动（演示页「长列表限高滚动」节）；
   滚动条绘制位置与鼠标命中区一致；窗口 resize 后面板 bounds 不残留旧位置。

**边界与不做**：
- **不做级联子菜单**（M43 一期）：`DropdownItem` 内嵌套 `DropdownItem` 子节点的级联展开
  留给后续里程碑（ContextMenu 已有级联能力，但 Dropdown 的锚定方位与级联方向组合更复杂，
  一期不背这个复杂度）。
- **不做自定义触发器插槽**：触发器一期固定为 Button 外观（`label` + `icon`），不支持
  「任意子件作为触发器」（需要 `default` slot 机制，属 M28 自定义组件契约范畴）。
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

**已完成（交付正文已归档，见上指针）**

- [x] 第二批 12 条闭环：§11 / §17 / §20 ~ §25 / §30 ~ §33。其中 **§31（M67·H27）与 §33（M66·H26）为本轮新实现**，
  其余十条逐条回源码核实后确认早已交付（本轮零生产代码改动）。回归（commit 前复跑）：core **953 passed / 0 failed / 7 ignored**、
  ui **123 / 0**、build **22（bin）+ 1（lib）/ 0**、example **91 / 0**（依据：2026-11-17 本机无头单测读数）。
- [x] 顺带修掉一处与本批无关的既有单测竞态（`asset_image` 的进程级 `CACHE_EPOCH` 被并行用例 bump），
  只加**测试侧串行闸**，生产代码零改动。

**真机走查（已取证部分已归档，未覆盖面留在本小节）**

- [x] **M67·H27 窗级模态真机端到端走查**（2026-11-17，Windows 桌面 · 200% DPI）：
  `scripts/verify_window_modal.ps1` + 演示页 `ac/modal_window`（父）/ `ac/modal_child`、`ac/modal_child_wait`、
  `ac/modal_plain`（子）⇒ **31 passed / 0 failed**。已验：只挡父窗（另一独立窗与子窗自身照常）、
  父窗不灰显（A3/A7 顶带 **216000 采样点 0 差异**）、子窗「确定」与真 `WM_CLOSE` 标题栏 ✕ 两条回抛
  （✕ 时结果串为 `""`）、API 意图压过 DSL、非模态自报返回 false 且不误关窗、ghost owner 告警回落发起窗、
  模态期间 resize 到 967×604 仍不丢结果、`modal_active_count` 1→0。完整读数与偏差声明见
  [RoadmapFinished · 真机端到端走查读数](RoadmapFinished.md#真机端到端走查读数2026-11-17windows-桌面--200-dpi)。
- [x] **M66·H26 浮层位置真机走查**（同日同机）：`scripts/verify_floating_position.ps1` + 演示页
  `ac/floating_position` ⇒ **28 passed / 0 failed**。八个浮层在 1080×720 与 967×604 两档**逐像素符合契约**
  （位置容差 1.5px / 尺寸 0.5px）：单轴词按新内容区重算、`custom` + 显式 `x/y` 两档不动、
  `offset` 只移原点不改尺寸、非法词回落 center 且**告警全程恰好 1 条**、隐藏后落位保持。
  ❗ 去重口径纠误：告警按 **position DSL 字面量**去重（`FLOAT_POSITION_WARNED` 的键不含 ui_name/id，
  跨视图共享），**不是按 ui_name**；按 ui_name 去重的是 M67 的 `modal.rs::IN_PLACE_WARNED`。
- [x] **§31 业务真机四档复证 + 消息中心功能档**（2026-11-17，Windows 桌面 · 200% DPI，ecg-mis 改名副本 `ecg-mis-s31.exe`，
  PostMessage + PrintWindow 合成输入、不抢焦点）：G0 零额外输入子窗自现（open modal → 子窗首帧 ≈125ms、waitwin 首 poll 10ms / 二次 8ms，旧版滞留 28.8s）；
  G1 模态期间父窗「刷新」点击被吞（mark 后仅重绘、无 `filter: refresh`）；G3 真 `WM_CLOSE` 关子窗 ⇒ 子窗销毁 + 父窗存活且恢复响应（导航/查询照常）；
  G2 模态期间独立「申请单」窗点击照常派发（`[ApplyCase] close clicked`）⇒ 模态只挡父窗。功能档：页卡 2 翻页 `feed rows=5 total=20 page=2`、
  「全部已读」重拉 + 跨视图 `refresh_unread` 回灌无自锁（pump.stall 为既有 perf 噪声，旧备份同量级）。**M69 行集/分页跨整树重建存活**：子窗首灌 15 行 + 页卡 1/2 重建后仍在。
  ⚠ 探针局限（非模态缺陷）：合成 PostMessage 不转移 OS 焦点，独立窗内 `close_current_window()` 按焦点窗解析落到父窗 ⇒ 父被误关；
  真实点击会先激活独立窗故路由正确。空串/「确定」回抛沿用 M67 门禁（业务消息中心无确定按钮、无显式回抛日志）。

**本轮新发现并修复（§31 真机走查衍生 · 已交付 + 门禁 + 真机读数）**

- [x] **M68·H28（advice §31 衍生①）动态建窗入队未唤醒**：`UiMessage::CreateWindowForView` 只 push `pending_create_windows`，
  排空点在 backend `about_to_wait`；`ControlFlow::Wait` 下泵线程入队不唤醒 ⇒ 子窗滞留 28.8s 直到下一次任意输入。
  修法：新增 `UserEvent::PendingCreateWindows` 空操作唤醒 + 入队后 `proxy.send_event` + 四端 handler no-op 臂。
  门禁：真机零输入轮询读数（见上 G0）；唤醒时序无法无头单测覆盖（边界声明见 application.md §3.2）。
- [x] **M69·H29（advice §31 衍生②）整树重建冲掉命令式灌数**：动态建窗 / 原地导航二次 `build_widgets_for_view_sync`（clear+重建）
  冲掉 Table 行集与 List/Pagination 命令式态。修法：M41·R1 运行期态钩子搬 Table `source_data` 行集 + List 行集 + Pagination 三值（裸 usize），
  双守卫（快照侧无绑定且非空才认领 / 回注侧新实例已有行不覆盖）；`widget_factory` 判据表补 `data/options/model`（集合绑定登记在 options_bindings）。
  门禁：core 新增 10 颗（Table 4 + List 3 + Pagination 3），回归 core **963 passed / 0 failed / 7 ignored**、ui 123 / 0、example 91 / 0（workspace 全量）。
  真机：子窗 15 行 + 页卡 1/2 跨重建存活、翻页 page=2 生效（见上）。文档：table / list / pagination / application 四份新章。

**待实机确认（本轮走查未覆盖的通道，别当作已验）**

- [~] **M67·H27 非鼠标输入通道的拦截**：本轮只验了**鼠标左键点击**一条；
  键盘 / 滚轮 / 拖拽 / 悬停 / IME 虽同挂两个输入漏斗，但**未实测**。
  另：父窗标题栏最小化/关闭按钮不受拦截属边界声明，也未实测。
- [~] **M67·H27 另外三端**：只验 Windows 桌面；Android 单窗口 / Web 新标签页的「忽略声明 + 告警」
  路径只有无头单测覆盖，iOS 未跑。
- [~] **M66·H26 常驻层 +50 内缩与 DSL 显式坐标的先后关系**：浮层演示页未挂 rail，
  叠合观感**未实测**（需另做一个带常驻导航层的演示页才能取证）。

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

**已交付**（实现细节回写 `documents/table.md§文本划选与复制（M70·H30）`）

- [x] **几何单一真源**：单元格文本的字号 / 内边距 / 省略号截断 / 对齐落位 / 垂直居中从渲染分支收敛为
  `cell_text_geometry_of`，渲染与划选同调用（旧对齐用 `len()×字号×0.6` 估算，CJK 必错位）；
  落位 x 走 `col_x`、y 走 `slot_y` ⇒ 滚动 / 分组 / 折叠后划选依旧贴字，**零位置缓存**。
- [x] **单格内划选**：`begin_text_press` 在 `handle_mouse_pressed` 开头一次判定（覆盖全部早退分支，
  点别处自然清选区）；选区边界按**绘制串**计数、高亮与命中共用同一张逐字边界表；跨行/跨格拖动钳制在锚点格。
  表头 / gutter / 滚动条带 / 分组带 / 模板格 / 合并表不起锚。
- [x] **省略号口径**：默认与 `elide: end` 的绘制串是全文前缀 + `…` ⇒ 拖过省略号右缘可复制被盖住的**真实尾串**；
  `elide: start | middle` 非前缀，只取可见片段。
- [x] **仅 `Ctrl+C`**：沿用 Input/TextArea/Code 既有范式 `Ctrl+c → platform::clipboard_put`；
  **无选区不消费本次按键**（不拦其它组件的复制）；抬起清锚点、保留选区；数据重绑 / 排序 / 分组 / 换序作废。
- [x] **宿主接线 15 处**：table.rs 6 处 + `widget_trait.rs`（顶层 registry 按下 / 拖拽快路径 / 拖拽慢路径 /
  抬起 / 按键）5 处 + `scrollview.rs`（`is_inner_scrollbar_dragging` / `handle_content_drag` /
  `handle_mouse_release` / `handle_key_event`）4 处；悬停 I-beam 光标。
- [x] **门禁**：`table::text_select_tests` 新增 9 颗（含 1 颗选区高亮的像素 diff、1 颗不劫持用户剪贴板的反向断言）；
  回归 core **930 passed / 0 failed / 3 ignored**、`cargo check --workspace` 无 error 无 warning
  （2026-11-17 本机无头读数）。余项又并两颗（200% 贴字对账 + A 通道模板内嵌表），现共 11 颗，
  回归 core **940 passed / 0 failed / 3 ignored**（同一日读数）。

**待实机确认**

- [x] **高 DPI（200%）缩放下的贴字精度**（2026-11-17，本机正处 200% / dpi 192）：改把同一件事钉成
  无头像素对账 `selection_stays_on_the_glyphs_at_200_percent_scale`——离屏缓冲按物理尺寸建、
  `set_scale_factor(2.0)`，只按下帧与拖出选区帧逐像素比：差异像素**全部**落在物理行带 [72,108)
  与本列 x<600 内（带外零变化），且 200% 下整格划选仍取到全文 ⇒ 命中吃逻辑坐标、度量吃物理像素
  两边口径对得上。观感类判定（拖过列右缘、横向滚动条带的手感）与触屏仍留在下面。
- [x] **嵌套宿主内的表格**（三条事实各自落定，口径已回写 `documents/table.md`）：
  ① **A 通道 DSL 模板**（`Component { name: "X"; Table { … } }`）——新门禁
  `template_nested_table_is_selectable_through_the_host` 走真实 `locate` + `create_widget` +
  `ScrollView::handle_content_click` / `handle_content_drag`，可划选（M22 的展开在 `locate()` 之前，
  宿主拿到的 tag 就是 `Table`、命中的还是既有 Table 臂）；
  ② **`Dropdown` 根本没有内容插槽**（一期只有触发器 + `ContextMenuItem`，工厂只收菜单项子标签）
  ⇒ 台账里「Dropdown 内嵌表格」这个构造在本框架**不成立**，该表述按代码改正（要弹层里的表格
  请用 `Dialog` / `Popup` + ScrollView 承载）；
  ③ **B 通道源码自定义组件**内嵌表格：框架只有 `on_mouse_press` / `on_mouse_release` / `on_mouse_hover`
  三个通用钩子，拖拽链全按内置具体类型 downcast、且按下兜底臂不登记 `dragging_widget_id`（
  `widget_trait.rs` 三处 `is_interactive()` 消费点在 6401 / 7467 / 9271，均在按下 / 抬起 / 移动）
  ⇒ 现状起得了锚、跟不了手。属 `Widget` trait 面缺口（新增通用拖拽钩子），**另立专项**、不记在划选本轮。
- [~] 真机观感与触屏：拖过列右缘与横向滚动条带的观感、触屏长按拖动能否起锚
  （本机无触屏，无头与桌面鼠标都替代不了这一项）。

**边界与不做**：
- **Tab 页内直挂的 Table 不参与划选**：`TabControl::handle_content_click` 只转发 List / Tree，
  无 Table 按下臂 ⇒ 补齐需动 Tab 嵌套派发面，本轮不扩范围（放 Tab 页内的 ScrollView 里则可以）。
- **不做跨格矩形选区 / 双击选整格 / 选中即自动复制 / 右键菜单复制**（同上拍板）。
- **ScrollView 内表格「点别处不消选区」**：与既有 `selected_row` 行为一致，没有新增侵入（顶层表已清）。
- **不改 Table 的键盘导航与编辑链**（M33 口径逐字不变）。

---

## M79 · 在途 await 的抢占式取消（P1）——已交付（2026-11-18 门禁全过）

> **触发来源**：advice §37 建议 3（2026-11-18 关账时按「不自愈边界」登记的那一条）；
> 用户 2026-11-18「两个遗留都解决」⇒ 正式立项。
> **一句话目标**：把「看门狗只能报警、卡死的回调只能等重启」补成「判死即可打断在途 await，
> 任务在下一个让出点返回、在途标记回收、视图恢复可点」。
> **优先级依据**：P1 —— 不新增能力面，但把 M71/M72 已建的诊断链补上最后一环（诊断 → 止损）；
> 改动集中在 `callback_pump` 一处，不动泵与派发主结构。
>
> **现状核实（2026-11-18，源码为准）**
> - **已有**（M72·P2）：`State.cancels: HashMap<ViewId, Arc<AtomicBool>>`、`cancel_token_in`（提交时建令牌）、
>   `cancel_all_best_effort`（看门狗置位）、`take_next_in` 的取消分支（清队列 + 在途 + 探针 + 令牌）。
> - **缺口**：取消检查只在「一轮跑完后」的 `take_next_in` 处 ⇒ 任务 parked 在**不再被 poll 的 await** 里
>   时永远回不到那个检查点（正是 §37 缺口 3 的死法）；且 `AtomicBool` 置位**没有任何唤醒**——
>   任务不会被调度回来，令牌形同虚设。`run_view_queue`（`callback_pump.rs:963`）是裸
>   `while { run_round().await }`，无 `select!`。
> - 取消动作**默认关**（`HYGUI_CB_CANCEL_ON_STALL` 缺省 false），因为缺唤醒时它本来就没用。

**交付项**

- [x] **G1 可唤醒的取消令牌**：`CancelToken { flag: AtomicBool, notify: tokio::sync::Notify }`；
  `cancel()` = 置位 + `notify_one()`（permit 语义：置位发生在 `notified()` 注册之前也不丢唤醒）。
  替换现有 `Arc<AtomicBool>`，`cancel_token_in` 签名随动。
- [x] **G2 每轮 select!**：`run_view_queue` 把 `run_round(...)` 与 `token.cancelled()` 做 `tokio::select!`；
  取消胜出 ⇒ 丢弃该轮 future（回调体在 await 点被 drop），走取消收尾。
- [x] **G3 取消收尾**：抽出 `purge_cancelled_in(st, view_id)`（清 queues / inflight / probes / cancels，
  幂等）；取消后**不**补排水（队列已清），并打一条
  `perf|callback.cancel|<held_us>|view=…;handler=…;phase=cancelled;was=…;rounds=…;queued=…;held=…ms`
  （warn，`was=` 记停在哪一段、`held=` 记这轮已跑多久、`queued=` 记被丢弃的积压条数）。
- [x] **G4 `Phase::Cancelled`**（日志契约 `phase=cancelled`），同步 `documents/background_task.md`
  与 `scripts/verify_callback_stall.ps1` 的快照 grep 口径。
- [x] **G5 看门狗策略**：判死（心跳静止 ≥ `HYGUI_CB_DEADLOCK_MS`）**即**取消，不再要求 opt-in；
  `HYGUI_CB_CANCEL_ON_STALL=0` 可关（保留旧的「只报警」行为）。未判死时绝不取消 ⇒ 正常慢回调零影响。
- [x] **G6 夹具与门禁**：`callback_stress` 新增 `⑭ 永不返回的 await`（handler `cb_never`）；
  新增临时取证脚本 `scripts/verify_cb_cancel.ps1`（**不入版本库**，验完即删）——`cb-hang` + `HYGUI_CB_DEADLOCK_MS=1500` 起 example → 点 ⑭ →
  断言出现 `callback.deadlock` → `callback.cancel` → 再点 ① 出结果；`-Reverse` 腿
  （`HYGUI_CB_CANCEL_ON_STALL=0`）是反向对照。
  **落地时的口径修正（重要）**：夹具**不能只** `future::pending()` —— 看门狗判死看的是 `HEARTBEAT` 静止，
  而本页 `FrameAnimation` 每帧产生泵轮次，单纯 park 在 await 上心跳照跳、**永不判死**。故 `cb_never` 先
  同步忙等 `NEVER_BLOCK_MS`（`cb-hang` 档 3000ms > 阈值 1500ms）把泵心跳按住、再 park —— 这恰好也是
  「置位早于注册等待」这个 Notify permit 分支的真实触发形态。
  **另一处修正（夹具安全性）**：`pending()` 只在 `cb-hang` 档用。默认档的判死阈值是
  `stall_callback_ms() × 6` = 18s，1200ms 忙等永远等不到取消 ⇒ 若默认档仍 `pending()`，人手误点一下
  就把整页永久弄死。故拆出 `NEVER_PARK_MS`：`cb-hang` 档为 0（真·永不返回），默认档 20s 有界占用、
  到点自行返回。

**验收判据**

1. 点 ⑭ 后：`callback.deadlock`（看门狗）→ 紧随 `callback.cancel`（带 handler/phase/rounds/queued）→
   该视图 `inflight` 被回收，再点 ① await 正常返回（不重启进程）。
2. `HYGUI_CB_CANCEL_ON_STALL=0` ⇒ 行为与现状逐字一致（只告警、需重启），作为反向对照。
3. 正常慢回调（① await 300ms / ② 忙等）**不被取消**：取消只在心跳静止 ≥ 阈值时触发。
4. 取消后该视图队列归零，不出现 `InflightGuard` 的「未排空即退出」error 刷屏。
5. `cargo test -p huiyu-gui-core --lib` 全绿（新增 `purge_cancelled_in` / 令牌置位-唤醒的纯函数单测）。
6. 桌面复现通过；Web 无 OS 线程看门狗 ⇒ **结构性不可用**（如实登记，不接线）。

**实测读数（2026-11-18，桌面 Windows / client 2160x1440 @dpi192 scale 2.00）**

- 判据 1（forward，`scripts/verify_cb_cancel.ps1`）：`leg A cancel : view=3 handler=cb_never
  phase=cancelled was=in-callback rounds=0 queued=0 held=3001ms`（上一轮同形读数为 `held=3005ms`）；日志原文
  `perf|callback.cancel|~3000000|view=3;handler=cb_never;phase=cancelled;was=in-callback;rounds=0;queued=0;held=3000ms`，
  前一行看门狗 `callback.deadlock: … 已取消 1 个视图的在途回调`。
- 判据 1（恢复）：`leg B click : cb_await ran after the cancel` ⇒ `leg B recovered: yes`（不重启进程）。
- 判据 1（第二条 oracle）：`leg B on_tick : 43 round(s) in 1.2s`（同一视图 FIFO 仍在跑）；反向腿同口径为
  `0 round(s)`——两档有区分度，这一条现在能真正区分「活」与「僵死」。
- **取证口径修正（重要）**：`leg B` 原本在裸 `sleep` 后直接取 `Take-Since`，而该函数只读**已拉进池子**的行
  ⇒ 计数恒为 0（首轮因此误报 `NO - view stayed wedged`）。补一行 `Collect-New` 后为 43。同一个坑在 M80 的
  leg B 更危险（控制腿恒 0 = 永远不会失败的假绿），已一并修。
- 判据 4：`leg A leak : 0 guard error line(s) mentioning cb_never`（purge 后无 `InflightGuard` 误报）。
- 判据 2（`-Reverse`）：`deadlock present` / `no perf|callback.cancel line` / `cb_await` 四次点击全未出现 ⇒
  `RESULT: PASS - report-only path reproduced`（即 M72 前的「只报警、要重启」形态）。
- 判据 3：标定期内反复点 ① 的 `cb_await`（阈值同为 1500ms）**从未**被取消 —— 取消只在心跳静止时触发。
- 判据 5：`cargo test -p huiyu-gui-core --lib` ⇒ `953 passed; 0 failed; 4 ignored`；
  `cargo check --workspace --all-targets` ⇒ 完成，无 error、无 warning。
- 报告落盘：`target/m79/cancel_forward_report.txt` / `target/m79/cancel_reverse_report.txt`；
  原始日志 `target/m79/cancel_{forward,reverse}.log`。
- **两只脚本是临时取证产物**（用户 2026-11-18 定调）：`verify_cb_cancel.ps1` / `verify_rebuild_resync.ps1`
  一律**不入版本库、验完即清理**，`.gitignore` 的 `*.ps1` 因此保持不动；本文只保留命令形状与读数，
  不把脚本当常驻门禁引用。

**边界与不做**：同步死循环仍取消不了（只能 `HYGUI_CB_WATCHDOG_ABORT` 或外部重启）；
取消会丢弃正在写的半成品状态，业务需自行幂等；不做「取消后自动重试」；不做跨视图级联取消；
不做「取消即回滚模型」（没有事务语义）。
Web 无 OS 线程看门狗 ⇒ 本项**结构性不可用**（如实登记，未接线）。

---

## M80 · 整树重建回注的锁竞争兜底（P1）——已交付（2026-11-18 门禁全过）

> **触发来源**：advice §38 第 4 项（2026-11-18 遗留：Select 展开 `options_count=0`，面板空）；
> 用户 2026-11-18「两个遗留都解决」⇒ 正式立项。
> **一句话目标**：整树重建（resize / 热重载 / 最大化）时若视图锁正好被在途回调持着，
> 「回注被静默跳过」这条静默丢态路径要变成「登记延后 + 泵下一轮补做」。
> **优先级依据**：P1 —— 属静默丢数据（下拉空面板、`{{}}` 属性回退初值），且修复面只有一处判定。
>
> **现状核实（2026-11-18，源码为准）**
> - **已闭环的一半**：`set_select_options` 早已改走 `with_inner_widget_mut` 全递归寻址（M51·H11），
>   Tab 页内 Select 有单测 `tab_page_select_receives_options` 覆盖；重建后另有 M78·H40 的
>   「从 `view_ref` 回读 options」一条。⇒「options 送不进嵌套件」不复存在。
> - **真缺口**：`build_widgets_for_view_sync`（`widget_factory.rs`）的回注段两处
>   `view_ref.try_lock()`（数据/options 回读 ≈L3467、`{{}}` 属性绑定重放 ≈L3548）**失败即整段静默跳过**——
>   无日志、无补做。而回调任务在**整轮内跨 await** 持着 `view_ref` ⇒ resize / 热重载撞上在途慢回调，
>   就是「新树 options 恒 0、属性停回初值」，且此后没有任何路径再同步一次。
>   这正是 advice §38 记的「重建后 sync 不再重跑」。
> - 旁证：`Saving 0 select options before rebuild` 只说明「快照扫不到」，真正丢数据的是回读段被跳过。

**交付项**

- [x] **H1 失败即登记延后**：两处 `try_lock` 失败 ⇒ `deferred = true`；出 `VIEW_REGISTRY` 写锁后调
  `Self::request_data_sync(view_id)`（投 `UiMessage::SyncViewData`，泵下一轮补做，幂等）。
- [x] **H2 可观测**：`tracing::debug!("rebuild.resync_deferred: view=… 的视图锁被在途回调持有，数据/属性回注延后一轮补做")`，
  并在 `HYGUI_PERF=1` 下打一条 `perf|rebuild.deferred|0|view=…;cause=view-ref-busy`
  （第 2 段固定 `0`＝本次未花在等锁上的时间，绝不能阻塞去等锁；原因收在末尾 `cause=` 里，便于以后加第二类原因）。
- [x] **H3 幂等性核对**：`SyncViewData` 处理臂本就是「数据回灌 + 属性绑定 + 布局绑定」三步，
  重复执行有 memo 去重 ⇒ 不变更语义、不重复标脏。
- [x] **H4 门禁**：单测 `rebuild_resync_tests::resync_lock_try_never_awaits_and_reports_busy` 钉判定内核
  （锁被持有 ⇒ `try_lock` 立刻返回 busy 且**绝不 await**）；端到端用临时脚本 `scripts/verify_rebuild_resync.ps1`
  （**不入库**，验完即删；点 ① await 的同时脚本驱动 resize，最多 6 轮、奇偶交替两种交错），断言
  `perf|rebuild.deferred|…;cause=view-ref-busy` 与 `rebuild.resync_deferred` 成对出现，且空闲 resize 恒静默。
  **边界（如实登记）**：本页无 `options:` 绑定 ⇒ 脚本不断言下游 `Synced options for field=…`。
  M80 的新可观测面就是「登记延后 + 重新请求」这一对；真正的回灌走既有 `sync_view_data_inner`（无新路径），
  Select 具体结果由框架单测与 roadmap 里那次 `ac/select` 人工走查覆盖。

**验收判据**

1. 慢回调在途时 resize：日志出现 `rebuild.resync_deferred`，随后出现该字段的 RE-SYNC 成功行；
   点开下拉 `options_count > 0`（面板不再空）。
2. 无锁竞争（常态）时零额外开销：`deferred` 恒 false，`UiMessage::SyncViewData` 计数不变。
3. 连点 ④ + 反复 resize 20 次：`order_text` 仍为 1,2,3,…（不引入重复回灌导致的乱序/重入）。
4. `cargo test -p huiyu-gui-core --lib` 全绿；`cargo check --workspace` 无 error 无 warning。
5. advice §38 第 4 项可转 `[x]`（取证读数回写台账）。

**实测读数（2026-11-18，同 M79 环境）**

- 判据 1：leg A 第 3 次尝试命中（前两次 resize 与 300ms 回调没重叠上，`deferred=no` 属正常空振；脚本
  最多 6 轮且两种交错都覆盖）——
  `perf|rebuild.deferred|0|view=3;cause=view-ref-busy`，紧随
  `DEBUG huiyu_gui_core::ui::widget_factory: rebuild.resync_deferred: view=3 的视图锁被在途回调持有，数据/属性回注延后一轮补做`。
- 判据 2：`leg B idle resizes: 0 deferred line(s)`。这条现在是**真判据**：同一窗口内日志确有 6 次
  `Saving 0 select states … before ...`（即 6 次重建真发生了），丢开「重建没跑」这个可能。
  首版脚本在这里也漏了 `Collect-New`，计数据恒 0 ⇒ 控制腿永远不会失败（假绿）；已修并重跑。
- 判据 4：单测通过；套件 `953 passed; 0 failed; 4 ignored`；`cargo check --workspace --all-targets` 无 error 无 warning。
- 判据 3：本轮**未单独取数**（连点 ④ + 20 次 resize 的 `order_text` 顺序）—— `SyncViewData` 处理臂本就
  幂等（M42 口径未动），门禁的 6 轮反复回注已覆盖「反复补做不重复标脏」的路径；要硬门槛时再补一条脚本腿。
- 报告落盘：`target/m80/resync_report.txt`；原始日志 `target/m80/resync.log`。

**边界与不做**：不做「阻塞等锁」（会把 resize 变成第二个停摆源）；不做跨视图批量补做
（每视图各自 `request_data_sync`）；不在本项内改 options 的回灌时机/节流策略（M42 口径不动）。

---

## 回调可中断性批次（M81–M86）—— 2026-11-18 登记，M81–M85 已交付（M81 余项 G4–G6 同日收尾），M86 待复测

> **触发来源**：用户 2026-11-18「不考虑脚本的问题，只说框架能力的问题，停摆问题的遗留项目」盘点
> ⇒ 同日「ABCD 都加入 roadmap 并开始」。四组按主题归并成 6 个里程碑，字母编号保留在各条正文里便于对账：
> **A = 硬缺口（能力不存在）/ B = 粒度与归因 / C = 语义 / D = 证据**。
> **开工顺序**：M81 → M82 → M83 → M84 → M85 → M86（M85 成本最高、M86 以取证与文档为主）。
> **与 M71/M72/M79 的分界**：那三条只做到「停摆可见 + 在途可打断」，**不改**它们的判定与日志口径；
> 本批次只往上加「业务能看见、能配合、能补偿」的那一层。

**现状核实（2026-11-18，源码为准）**

| 编号 | 缺口 | 源码证据 |
|---|---|---|
| A1 | 不可让出的同步死循环取消不了 | `watchdog.rs:114` 注释 + `HYGUI_CB_WATCHDOG_ABORT` 分支（`:136-142` 直接 `std::process::abort()`） |
| A2 | 后台任务不可取消；取消漏线程 | `background_task.rs` 零 `cancel`/`abort`；`common/task.rs:299` 走 `spawn_blocking` |
| A3 | 取消对业务不透明 | `CancelToken` / `cancel_token_in` 全为 `pub(crate)`；`common/global_api.rs` 零命中 |
| A4 | Web 结构性无检测 | `watchdog.rs:172-176` wasm 空实现 |
| A5 | 无按回调的超时预算 | 只有全局 `HYGUI_CB_DEADLOCK_MS` |
| A6 | 无应用层停摆钩子 | 报警仅 `tracing::error!` + `%TEMP%` 工件 |
| A7 | abort 前无钩子 | 见 A1 同一段 |
| B1 | 取消是全量广播 | `cancel_all_best_effort` 遍历整个 `st.cancels` |
| B2 | 丢弃的积压无回执 | `purge_cancelled_in` 只把 `queued` 写进日志 |
| B3 | 归因只到泵内各段 | `Phase` 枚举只覆盖 landed/wait-view-lock/in-callback/in-replay/in-data-sync/in-redraw/draining |
| B4 | 采样精度 500ms | `watchdog.rs:34` `SAMPLE_MS` |
| B5 | 阈值全局一个值 | `DEADLOCK_MS` 单例 |
| C1 | 取消无回滚 | 框架不持模型快照 |
| C2 | 取消不重试 / 不级联 | `run_view_queue` 取消即 `return` |
| C3 | 业务不知道被打断在哪一步 | `PurgeInfo` 只进日志 |
| D1 | Android / iOS 未复测取消 | M79 章「实测读数」 |
| D2 | 渲染卡死未实测 | 现有夹具全是回调卡死 |

---

## M81 · 回调取消的对外暴露（A3 + A5 + C1 + C3）（P1）—— G1–G6 已交付（2026-11-18，端到端复测归 M86·P3）

> **触发来源**：本批次 A3/C1/C3/A5（用户点名 2026-11-18）。
> **一句话目标**：把「视图的取消令牌」从框架私有变成**回调体能拿到、能等、能挂清理回调**的公开句柄，
> 使业务从「事后被告知要幂等」变成「当场就能收尾」。
> **优先级依据**：P1 —— 其余五条（M82 钩子、M83 回执、M84 归因）都要靠这个句柄才拿得到上下文。

**交付项**

- [x] **G1 公开句柄**：`CancelHandle`（`view_id()` / `is_cancelled()` / `cancelled().await`）公开到
  `huiyu_gui_core::app::cancellation`。内部复用 M79 的 `CancelToken`（同一个 `Arc`），不新建第二条取消链。
- [x] **G2 回调体内可取**：`current_cancel_handle() -> Option<CancelHandle>`；落点是用 `task_local!` 的
  `CALLBACK_CANCEL` 只包住 `WidgetFactory::invoke_callback` 那一下，**不覆盖收尾三段**（否则框架收尾也会被
  当成「业务在协作」）。不在回调内（泵侧 / 后台线程 / 单测）返回 `None`，不 panic。
- [x] **G3 取消时清理钩子**：`CancelScope::new(f)` —— 被 drop 时若令牌已置位就执行 `f`，正常返回则静默；
  `disarm()` 可显式放弃。这是 C1「无回滚」在框架侧能给的最小答案：**回滚点交给业务，框架只负责确保它被调到**。
- [x] **G4 超时预算（A5）**：`CancelScope::deadline(ms)` —— 到点置位令牌，本轮在下一个让出点被丢弃；
  正常结束时 disarm，避免误伤下一轮（令牌按视图复用，必须用共享 disarm 标志）。
  **与原文的三处落法差别（已定，不是偏差扩大）**：① 预算用**一颗 `AtomicU64` 绝对到点时刻**（`0` = 未挂），
  撤预算走**按值 CAS**而非布尔标志位——标志位表达不了「这条是谁挂的」，嵌套 scope 与下一轮会互相误摘；
  ② 到点**不新建第二条抢占链**，而是折算成一次真实 `cancel()`，于是 `Drop` / `is_cancelled()` / 泵的
  `select!` 三侧读到同一个事实；③ `arm_deadline` 必须 `notify_one()`——等待侧可能已经 park 在纯
  `notified()` 上（它开始等时预算还没挂），不叫醒就只能等回调体自己下一次让出。
- [x] **G5 取消现场回传（C3）**：句柄上暴露 `last_cancel()` / `last_phase()` / `rounds()`。原文的
  「先把它从只写日志改成同时写一份到视图槽，与 M83 的回执队列合并实现」按**后半句**落地：
  **不另建 per-view 存储**（那要多一套 cap 与淘汰策略），句柄按 `view_id` **peek** M83 那条
  `CancelReport` 队列的最近一条。代价如实登记：与 `take_cancel_reports` 是同一份数据的两个消费口，
  业务把线索 drain 走之后句柄侧就读不到那条现场（框架不为此留影子副本，见 G5 两条门禁）。
- [x] **G6 文档与演示**：`background_task.md` 增「回调内的协作式取消（M81）」章（四件套 + 与看门狗档的分工 +
  边界 + 门禁/取证口径表）；示例页新增按钮 ⑰ `cb_cancel_scope`（挂 300ms 预算去 await 2s ⇒ 本轮被丢弃、
  `CancelScope` 写审计行、下一轮用 `last_phase()/rounds()` 回读现场）。
  **与原文的措辞差别**：原文写「取消时写审计 / 释放句柄」，「释放句柄」这个动作在实现里不存在
  （`CancelHandle` 是每次 `current_cancel_handle()` 现取的视图，没有可释放的东西）；能释放的是**清理与预算**，
  故演示按 `CancelScope::disarm()` / Drop 撤预算那条真实语义落地。

**当前落点（2026-11-18 G1–G6 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| G1 句柄 | `app/callback_pump.rs` 的 `CancelHandle`，经 `app/cancellation.rs` re-export 到 `pub` | `cancel_handle_exists_only_inside_the_callback_scope_and_shares_the_token`（含 `Arc::ptr_eq` 与置位后 `cancelled()` 立即就绪） |
| G2 作用域 | `CALLBACK_CANCEL` task_local 只包 `invoke_callback`；串行兜底 `run_one` 显式传 `None`（那条路没人能取消它，给假句柄就是误导） | 同上 + 泵侧与后台线程两个入口均断言 `None` |
| G3 清理 | `CancelScope`（`Drop` 中判令牌 + `disarm()` 取走闭包） | `cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out`（正常返回 / 已取消 / disarm / 作用域外四态） |
| G4 预算载体 | `CancelToken.deadline_ms: AtomicU64`（**绝对** ms since `BUDGET_START`，`0` = 未挂）+ `wait_cancelled` 的定时分支（未挂走纯 `notified()`，已挂走 `select!{notified, sleep_ms(剩余)}`，到点折算成 `cancel()`） | `cancel_scope_deadline_voids_the_round_at_the_next_yield_point`（复刻 `run_view_queue` 的竞速形状：取消分支胜出 / 未跑到末尾 / 清理执行 / 标志位置位 / 预算归零 / `held < 1500ms`） |
| G4 登记与收摊 | `CancelScope::deadline(ms)`（只挂预算）/ `arm_deadline(ms)`（替换=先按值撤旧再挂新；已置位返回 `false` 不静默接受）；`Drop` 末尾按值 CAS 撤预算 | `cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value`（正常走完撤干净 / 值不匹配不误摘别人的 / 已取消接不上且不留值） |
| G5 现场回传 | `CancelHandle::last_cancel()` / `last_phase()` / `rounds()` ← 纯函数 `latest_report_in(&State, view_id)`（从队尾往前找本视图最近一条，**peek 不取走**） | `latest_cancel_scene_is_per_view_and_newest_wins`（纯函数侧：per-view 过滤、最近一条、不串台）+ `cancel_handle_reads_the_scene_back_from_the_shared_report_queue`（接线侧：peek 命中 → 再 peek 仍在 → 被 `take_cancel_reports` drain 后读不到；与既有 drain 测共用 `REPORT_QUEUE_TEST_LOCK` 串行闸） |
| G6 | 文档 `documents/background_task.md`「回调内的协作式取消（M81）」章 + 门面 `app/cancellation.rs` 模块头清单与示例同步 + **对外口径 `ReadMe.md` §6.12.11② 补「业务自挂预算 + peek 现场」一条、⑥ 补 ⑰ 未上 Web 复点** + 夹具页按钮 ⑰ `cb_cancel_scope`（`#[state] audit: Arc<Mutex<Vec<String>>>` 承载审计行，因为清理闭包拿不到 `&mut self`） | `fixture_binds_all_callbacks_and_frame_tick`（挂载清单含 `cb_cancel_scope`）、`every_dsl_binding_names_a_real_field`、`state_field_is_invisible_to_binding_arms` |

- 判据 4 读数：`cargo test -p huiyu-gui-core --lib` → **955 passed / 0 failed / 4 ignored**；
  `cargo check --workspace --all-targets` → 无 error 无 warning。
- **判据 4 读数（G4–G6 收尾，2026-11-18）**：`cargo test -p huiyu-gui-core --lib -- --test-threads=1` ⇒
  **994 passed / 0 failed / 4 ignored**（990 + 本批 4 颗）；`cargo check --workspace --all-targets` ⇒ 无 error
  无 warning（只有第三方 `block v0.1.6` 的 future-incompat 提示）；`cargo test -p huiyu-gui-example --lib callback_stress`
  ⇒ 4 passed（夹具挂载清单已含 ⑰）。
- **默认并行档的一条红（照登，且已证明与 M81 无关）**：`cargo test -p huiyu-gui-core --lib`（libtest 默认并行）
  本机连续 4 次都是同一条红 —— `common::perf::tests::cpu_probe_distinguishes_wait_from_burn`
  （`busy_cpu≈147–152ms`、`wait_cpu=161–347ms`、`scope=proc`）。它的判据前提是「等待窗口里没有别的线程在烧 CPU」，
  而 macOS 的 CPU 口径是**进程级**，同批并行的其它测试线程会混进那 150ms。三条证据：① 该测单跑 3/3 绿；
  ② `--test-threads=1` 下 994 全绿；③ 把本里程碑 4 条新用例 `--skip` 掉**照样红**。
  故本批不动它的判据（改判据属另一件事），登记为**环境相关波动项**：要稳定读数请按串行口径跑。
- 仍归 M86·P3 的端到端腿：预算到点在**真泵 + 真视图**上的时序（单测只复刻竞速形状，不持真实 `view_ref`）、
  以及 ⑰ 在 Web/Android/iOS 上的可点性（Web 端夹具页 ⑭⑮⑯ 本就不渲染，⑰ 同形，无入口可点）。
- 判据 1 的「看门狗判死 → 句柄感知与清理都在本轮 future 被 drop 之前完成」属端到端时序，单测只钉住
  它的两半（置位即 `cancelled()` 就绪、取消时 `Drop` 触发且至多一次），真实泵上的先后留 M86·P3 复测取证。
- 判据 3（Web）目前只到同源编译（`platform-web` 在 workspace check 内通过），浏览器实测同样并入 M86·P3。

**验收判据**

1. 看门狗判死 → 回调体内 `handle.cancelled().await` 与 `CancelScope` 清理**都**在任务被 drop 之前完成
   （日志先后可验）；反向对照（不取消）时 `CancelScope` 不得执行。
2. 不在回调内调 `current_cancel_handle()` ⇒ `None`（泵侧、后台线程两个入口各一条单测）。
3. Web 端同源可用（`task_local!` 在 wasm 走 `thread_local` 实现，§6.12 已核）；无取消来源时句柄恒 `false`。
4. `cargo test -p huiyu-gui-core --lib` 全绿；`cargo check --workspace --all-targets` 无 error 无 warning。

**边界与不做**：不做框架级模型快照回滚（C1 只提供「清理点」）；不做自动重试/重放（C2 登记不做，
取消后的补偿由业务在 G3 的闭包里做）；不新增事件类型（回执走 M83 的队列，不走 `@xxx` 回调）。

---

## M82 · 停摆的应用层钩子与 abort 前钩子（A6 + A7）（P1）—— 接口已交付（端到端复测并入 M86·P3）

> **一句话目标**：判死 / 取消 / abort 三档都能回调到应用层（带快照），使应用能弹「操作超时」、上报监控、
> 或在 abort 前把现场落盘上传。
> **优先级依据**：P1 —— 框架侧已有 `StallSnapshot` 数据（`PurgeInfo` + dump），只缺一个出口；
> 且 abort 前钩子做不到时，`HYGUI_CB_WATCHDOG_ABORT` 永远只能当「外部守护收尸」用。

- [x] **H1 `set_stall_hook`**（native）：`fn(&StallEvent)`。钩子在**看门狗线程**上调用，模块头写明「不得取 `STATE` / 窗口锁 / 不得 await」。
- [x] **H2 abort 前钩子**：`set_pre_abort_hook(f)`，在 `std::process::abort()` 前同步执行，带**硬预算**
  （缺省 500ms，`HYGUI_CB_PRE_ABORT_MS` 可调，超时仍然 abort），避免钩子把「快速失败」变成「永久卡住」。
- [x] **H3 默认零成本**：未注册钩子时不额外分配、不改变现有日志与工件。

**当前落点（2026-11-18 H1–H3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| H1 事件 | `app/stall_hook.rs`：`StallKind` / `StallView` / `StallEvent` + `set_stall_hook` / `clear_stall_hook` | `stall_hook_receives_the_exact_snapshot_once_per_event` |
| H1 数据源 | `callback_pump::stalled_heads()`（复用 `try_state`，不写 `warned`，不卡阈值） | `stalled_heads_mirror_probes_without_touching_the_warn_cooldown` |
| H1 接线 | `watchdog`：取消 → 快照 + dump + 工件 → `emit(deadlock)` → （若 abort）`emit(aborted)` → `run_pre_abort()` → `abort()` | —（只读接线，端到端归 M86·P3） |
| H2 | `run_pre_abort_budgeted`：钩子跑在 `huiyu-pre-abort` 临时线程，`recv_timeout(预算)`；起不来线程时退化为同步执行，不静默跳过 | `pre_abort_hook_runs_at_most_once_within_budget` |
| 容错 | `emit` 里的 panic 被 `catch_unwind` 拦下（判据 ②） | `stall_hook_panic_never_escapes_emit` |

- **与原文的一处偏差（已定）**：`StallEvent` 用 `views: Vec<StallView>` + `primary()` 而非单套扁平字段。
  理由：现场就是「跨视图同灭」，只给一个视图会把「几个视图卡在同一 phase」这条事后无法重建的线索丢掉；
  `primary()` 仍提供「停留最久的那条」这个单视图入口，字段名与日志逐字对应。
- `StallKind::Cancelled` 已定义但**当前无产生者**（定点取消的回执在 M83）。
- 判据 ④ 读数：`cargo test -p huiyu-gui-core --lib` → **959 passed / 0 failed / 4 ignored**（M81 的 955 + 4 条新钩子用例）；
  `cargo check --workspace --all-targets` → 无 error 无 warning。
- 未覆盖（如实登记）：真实判死/abort 的端到端时序（钩子确实在看门狗线程上、abort 前返回）需 `HYGUI_CB_WATCHDOG_ABORT`
  实跑一次，归 M86·P3；wasm 侧无看门狗、也就无事件产生（`emit`/`run_pre_abort` 仅 native 编译）。

---

## M83 · 定点取消与丢弃回执（B1 + B2）（P2）—— 已交付（2026-11-18，端到端归 M86·P3）

> **一句话目标**：取消能只打一个视图（而不是全量广播），且「被丢掉的 N 次点击」有一条可读的回执。
> **优先级依据**：P2 —— 影响面取决于应用是否多视图并发，但 B2 是**静默丢数据**，必须在真业务接入前补上。

- [x] **K1 定点取消**：`global_api::cancel_view_callbacks(view_id) -> usize`（置位 + `notify_one`），
  看门狗改调「先找真停摆者（`phase=in-callback` 且 `held` 最长），命中则只取消它，未命中才回退全量」。
- [x] **K2 丢弃回执**：`purge_cancelled_in` 把 `PurgeInfo` 同时写入视图级回执队列；
  `global_api::take_cancel_reports() -> Vec<CancelReport>` 供业务补偿（含 `queued` 条数与 `handler`）。
- [x] **K3 队列上限不变**：回执队列同样有上限（缺省 32/进程），溢出只计数不堆积。

**当前落点（2026-11-18 K1–K3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| K1 定点取消 | `callback_pump::cancel_view_callbacks(view_id)`（置位 + `notify_one`，只动该视图）+ `global_api` 门面 | `targeted_cancel_only_hits_the_in_callback_view_and_falls_back_to_all` |
| K1 看门狗接线 | `cancel_stalled_best_effort(&heads)`：**先取快照再判谁真停摆**（置位后探针会被回收，顺序反了就再也分不出停在哪）；未命中回退全量；`HYGUI_CB_CANCEL_ON_STALL=0` 退回只报警 | 同上（含回退腿） |
| K2 回执 | `purge_cancelled_in` → `report_cancel` / `record_cancel_in` 写进进程级回执队列；`take_cancel_reports()` 取走，`cancel_reports_dropped()` 读溢出 | `cancel_reports_stop_at_the_cap_and_count_the_overflow`、`take_cancel_reports_drains_the_queue` |
| K3 上限 | `CANCEL_REPORT_CAP = 32`：溢出丢最旧、只累计计数（不堆积） | 同上 |

- 判据读数：`cargo test -p huiyu-gui-core --lib` ⇒ **963 passed / 0 failed / 4 ignored**（M82 的 959 + K1/K2/K3 四颗）；
  `cargo check --workspace --all-targets` 无 error 无 warning。
- 回执字段与 `perf|callback.cancel` 那一行**同源**（`queued` 可与日志逐字对照）⇒ 判据 ② 由单测钉住。
- 未覆盖（如实登记）：判据 ①「两个视图各有在途、只卡住一个 ⇒ 另一个不被取消」与判据 ③「连点 10 次再取消」的**真机点击时序**
  未跑（无头环境），单测只钉住「判据函数挑谁 + 回执内容与上限」两半；端到端归 M86·P3。

**验收判据**：① 两个视图各有在途回调、只卡住一个 ⇒ 另一个不被取消（与 M79 全量行为对照）；② 取消后
`take_cancel_reports()` 至少一条且 `queued` 与日志一致；③ 连点 10 次再取消 ⇒ 回执 `queued=10`、下一次点击照常执行。

---

## M84 · 主线程阶段归因与阈值分级（B3 + B4 + B5）（P2）—— 已交付；L5 真机复测发现结构缺口（`[~]`，2026-11-18）

> **一句话目标**：停摆发生时能回答「UI 主线程此刻在干什么」（事件分发 / resize 重建 / 全量光栅 / 增量光栅 / 上屏），
> 这是现有 dump 的唯一真盲区。
> **优先级依据**：P2 —— 与 M79 的取消不同，它只提升可诊断性；但 D2（渲染卡死）只能靠它取证。

- [x] **L1 主线程阶段标记**：`StallPhase` + `note_main_phase()`，落在主线程 handler 的各分支首尾（原子 `u8` + 进入时刻，零锁）。
- [x] **L2 dump 带主线程阶段**：工件与 `callback.deadlock` 行追加 `main=<阶段>;main_held=<ms>`；
  `cancelled=0` 且渲染档时措辞改成「渲染停摆」。
- [x] **L3 采样精度可调（B4）**：`HYGUI_CB_SAMPLE_MS`（缺省 500，下限 50）。
- [x] **L4 阈值分级（B5）**：`HYGUI_RENDER_DEADLOCK_MS` 只作用于渲染档，缺省沿用 `DEADLOCK_MS`。
- [~] **L5 实证 D2**：夹具页 ⑮ 就位且真机点通（dispatch ✓），但 2026-11-18 桌面复测发现钩子
  **永不消费**——Windows 正常渲染走泵线程 `RenderDirtyRequest` 路径未打 `incremental-render` 标，消费判据
  （`PHASE == IncrementalRender`）结构性不成立。修复方向见章末「L5 真机缺口（`[~]`）」。

**当前落点（2026-11-18 L1–L5 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| L1 阶段 | `app/main_phase.rs`：`StallPhase`（`idle`/`event-dispatch`/`resize-rebuild`/`full-draw`/`incremental-render`/`present`）+ `note_main_phase` + `enter()` 的 `MainPhaseGuard`（Drop 恢复上一档，嵌套安全）；写入方只有主线程，两个 `Relaxed` 原子 | `phase_strings_are_the_log_contract`、`enter_restores_the_previous_phase_and_same_phase_keeps_the_clock` |
| L1 打标 | 桌面 `handler.rs`（664 外壳 / 702 resize / 752+767 全量 / 770 present / 775 增量）、Android `handler.rs`（484 / 508 / 511 / 516 / 622）、iOS `handler.rs`（460 / 486 / 489 / 494 / 559） | —（接线，端到端归 P3） |
| L2 读数 | `watchdog::watch_loop` 两条臂（心跳静止 / 渲染档超阈）+ `describe_main_phase()` 同时进日志、工件首行、`StallEvent.dump`（**三处同一份文本**）；措辞按 `cancelled == 0 && main.is_render()` 分级 | — |
| L3 采样 | `watchdog::SAMPLE_MS` 读 `HYGUI_CB_SAMPLE_MS`（`.max(50)`） | — |
| L4 阈值 | `RENDER_DEADLOCK_MS` 读 `HYGUI_RENDER_DEADLOCK_MS`，缺省回落 `DEADLOCK_MS`；`StallPhase::is_render()` 含 `ResizeRebuild`（它内部含 `draw()`） | `phase_strings_are_the_log_contract`（`is_render` 三态） |
| L5 夹具 | `global_api::request_render_hang` → `main_phase::request_render_hang`；`app::render_dirty_window` 入口消费；夹具页 ⑮ `cb_render_hang`（`cb-hang` 档 3000ms / 缺省 600ms） | `render_hang_is_consumed_once_and_only_in_the_incremental_phase` |

- 判据读数：`cargo test -p huiyu-gui-core --lib` ⇒ **966 passed / 0 failed / 4 ignored**（M83 的 963 + L1/L5 三颗）；
  `cargo check --workspace --all-targets` 与 `cargo check -p huiyu-gui-example --features cb-hang` 均零告警。
- **L5 的关键设计**（不写下来下次必踩）：钩子只在「当前阶段 == `incremental-render`」时被消费。若无条件消费，泵侧
  同名调用会抢先取走 ⇒ 忙等落在 `huiyu-ui-loop` 上 ⇒ 看门狗只看到「泵停摆」，渲染那一臂永远验不到。

**L5 真机缺口（`[~]`，2026-11-18 桌面实测登记）**

- 实测读数（Windows 22H2，debug + `cb-hang`，watchdog `deadlock_ms=1500 / render_deadlock_ms=1500 /
  cancel_on_stall=true`）：点 ⑮ 后日志有 `cb-render-hang: requested=3000ms (debug_assertions=true)`，
  dispatch 也落到 `handler=cb_render_hang`——**但钩子永不消费**：无 `callback.deadlock` 报警、无「渲染停摆」
  措辞、无新工件，且 dispatch 之后日志连续无 3 秒空洞（忙等从未发生）。
- 根因链：消费点在 `render_dirty_window` 入口，判据是 `PHASE == IncrementalRender`（main_phase.rs）；
  打标只在桌面 `handler.rs` 的 `WindowEvent::RedrawRequested` 臂；而 Windows 正常业务每帧增量渲染由
  **泵线程**处理 `RenderDirtyRequest` 消息驱动（`UserEvent` 无此变体、该渲染臂未打标）⇒ 主线程阶段恒
  `idle` ⇒ 判据永不成立。
- 与「L5 的关键设计」的关系：注释那句「泵侧的同一函数调用不打标」在「渲染确实跑在主线程另一臂」的语义下
  成立，但在 Windows 上恰好覆盖了**全部**正常渲染路径——设计假设与真机渲染驱动路径错配，不是钩子写错。
- 修复方向（未实施，待定档）：① 在泵线程渲染消息处理点打 `IncrementalRender` 并放开消费（看门狗措辞会按
  `cancelled == 0 && main.is_render()` 正确落到「渲染停摆」）；② 或按平台登记口径：Windows 的渲染停摆目前
  表现为 stalled 臂 + `main=idle`，`HYGUI_RENDER_DEADLOCK_MS` 在 Windows 实际不生效。取 ① 前须先核实
  泵线程忙等时看门狗两条臂的先后。
- 判据 ④「默认档全静默」仍由常驻单测与 971 全绿间接保证；判据 ③（采样精度）无真机读数。

**验收判据**：① 渲染卡死场景出现 `main=FullDraw`（或 `IncrementalRender`）且 `cancelled=0`；② 回调节奏
卡死场景 `main=*` 不误报成渲染；③ `HYGUI_CB_SAMPLE_MS=100` 时检测延迟相应下降；④ 默认档全静默无回归。

---

## M85 · 可取消的后台任务（A2）（P3）—— 已交付；⑯ 真机全套转正（2026-11-18）

> **一句话目标**：`background_task::Task` 能被显式取消（置位 + 结果丢弃 + 回投一条 `Cancelled`），
> 并如实登记「`spawn_blocking` 里的线程杀不掉」这条物理边界。
> **优先级依据**：P3 —— 成本最高（要改任务状态机与回投语义），且业务目前可用「丢弃结果」绕过。

- [x] **N1 `Task::cancel()`**：置位取消标志；任务体若支持协作则自行退出，否则跑完后结果被丢弃；
  回投不再走 `TaskDone` 而是 `TaskCancelled`（复用同一 `skip_data_sync` 口径）。
- [x] **N2 线程边界文档**：`run_blocking` 取消后阻塞线程仍会跑完（`spawn_blocking` 不可中断），
  已写进 `background_task.md`，并在取消日志里注明 `thread_leaked=1`。
- [x] **N3 不引入 panic 式中断**（`abort` 任务会破坏 `spawn_blocking` 池语义）。

**当前落点（2026-11-18 N1–N3 已交付）**

| 项 | 落点 | 门禁 |
| --- | --- | --- |
| N1 状态机 | `background_task`：`TaskOutcome::Cancelled`；`State.cancelled`（`CANCEL_TTL=600s` / `CANCEL_MAX=64`）；`Task::cancel` 做三件事——摘归属（含已算完未取的结果）、记标记、立刻回投 | `cancel_clears_owner_queue_and_pending_result`、`cancel_is_idempotent_and_leaks_no_slot` |
| N1 回投 | `event.rs` 新增 `EventType::TaskCancelled` + `UiMessage::TaskCancelled`（**不入 `from_str`**，业务不写 `@task-cancelled`）；`dispatch(..., cancelled)` 选事件类型并跳过 `task.done_latency` | `take_reports_cancelled_for_the_cancel_event` |
| N1 收尾 | `deliver` 用 `finish_in` 三分支（`Delivered` / `Cancelled` / `Orphan`）：取消与「无人认领」日志口径分开，避免正常取消淹没真异常 | `deliver_drops_the_result_of_a_cancelled_task`、`deliver_keeps_the_result_of_a_live_task` |
| N1 门面 | `global_api::cancel_task(token) -> bool` | — |
| N2 取证 | `task.cancel` 打点 + 两条 warn 均带 `thread_leaked=1`；`background_task.md` 新增「取消（M85）」整章（含物理边界与日志表） | — |
| N3 | **未引入**任何 `abort` / panic 式中断；模块头点名理由 | — |
| 夹具 | ⑯ `cb_task_cancel`：起 3s 自旋任务 → 300ms 后 `Task::cancel` → 断言 done 段只拿到 `Cancelled` | 真机读数见下（2026-11-18） |

- 判据读数：`cargo test -p huiyu-gui-core --lib` ⇒ **971 passed / 0 failed / 4 ignored**（M84 的 966 + N1 五颗）；
  `cargo check --workspace --all-targets` 零 error 零 warning。
- 一处已修的自查缺陷：`prune_cancelled` 原先「先插标记再按 `CANCEL_MAX` 裁剪」⇒ 插完恰好越界一条。改为先理到
  `CANCEL_MAX - 1` 再插；否则「已取消」标记的存活长度取决于插的时机，判据 ③ 会偶发失败。
- **⑯ 桌面真机已取证（2026-11-18，debug + `cb-hang`，`scripts/` 外临时脚本按静态坐标点击、日志
  `handler=` 反证落点）**：`Task::cancel(token=1) → true`；取消当时一条 warn（含 `thread_leaked=1`），
  后台段跑完再一条 warn（结果丢弃）；`perf|task.cancel` 打点、`pump.lag|msg=TaskCancelled` 回投、done 段
  收到 `TaskOutcome::Cancelled`（`cb=5us`，无 `TaskDone`），视图此后照常可点；⑯ 不压住下方控件、
  静态坐标点击有效。**N1–N3 端到端转正**。
- 剩余未覆盖（如实登记）：Web / 无 TaskOps 的「取消恒 `false` + done 拿到 `Done`」仍只有单测与同源编译——
  Web 端夹具页 ⑭⑮⑯ 三颗按钮实测**不渲染**（见 M86·P3 与 ReadMe §6.12.11⑥），无入口可点。

**验收判据**：① 取消后 `TaskDone` 不再派发；② 取消一个已完成的 Task ⇒ 幂等无副作用；③ 取消 N 次无槽位泄漏。

---

## M86 · 物理边界登记与跨端复测（A1 + A4 + C2 + D1 + D2）（P3）—— P1/P2 已交付，P3 待复测（2026-11-18）

> **一句话目标**：把「做不到的」写清楚、把「没验的」验掉，避免后续再当缺口反复盘点。
> **优先级依据**：P3 —— 无代码风险，但它是本批次的收口判据（否则 M81–M85 的结论没有环境边界）。

- [x] **P1 文档：不可让出的同步死循环**（A1）：唯一出路是 `HYGUI_CB_WATCHDOG_ABORT` 或外部重启；
  与「取消只在 await 点生效」写成同一段。
- [x] **P2 文档：Web 结构性无检测**（A4）+ C2（不重试/不级联）登记到 README §6.12 与 `background_task.md`。
- [~] **P3 跨端复测（D1/D2）**：**2026-11-18 桌面腿已跑**——⑯ M85 全套转正、⑮ M84·L5 发现结构缺口
  （见 M84 章「L5 真机缺口」）；**Web 腿跑通但无入口**——⑭⑮⑯ 三颗按钮在 Web 端不渲染（serve 产物
  sha256 与磁盘一致、非旧构建；桌面同 DSL 正常），登记为观察项；Android（真机）/ iOS（Mac 运行）仍
  **环境阻塞未跑**。登记原因而非宣称通过。

**当前落点（2026-11-18 P1/P2 已交付）**

| 项 | 落点 | 口径要点 |
| --- | --- | --- |
| P1 同步死循环 | ReadMe §6.12.11③ + `background_task.md`「判死即打断在途 await（M79）」的边界列表 | 三条写在同一段：取消只在让出点生效 / 同步死循环唯一出路是 abort 或外部重启 / Web 连判死都没有 |
| P2 Web 无检测 | ReadMe §6.12.2 新增「不可让出」整行 + §6.12.11④ + `background_task.md`「注意」末条 | 强调「编译期就是空实现，不是配置问题」，Web 只剩分片 + console 桥事后可见 |
| P2 C2 | ReadMe §6.12.11⑤ + `background_task.md`「取消之后：不重试、不跨视图级联」 | 取消是终点不是分支；补偿点只有 `CancelScope` 与 done 段的 `Cancelled` 臂 |
| P3 | 本章 `[~]` | 桌面 ⑯ 已转正、⑮ 结构缺口登记（见 M84 章）；Web 无入口；Android/iOS 两端读数仍空 |

- 文档三处口径一致性（判据 ②）：`StallPhase` 取值表、`main=<阶段>;main_held=<ms>ms` 契约、
  「取消只在 `await` 点生效」三条在 ReadMe §6.12.2/§6.12.9/§6.12.11 与 `background_task.md` 中逐字一致。
- 本批次 `[~]` 项归属（判据 ③）：M81 判据 1/3 与 M82 端到端 → 本章 P3；M83 判据 ①③ → 本章 P3；
  M84·L5 真实点击已跑（结论=结构缺口，`[~]` 留在 M84 章）、M85·⑯ 已转正（M85 章）。**没有一项无声消失**。

**验收判据**：① 三端复测各有一次 `perf|callback.cancel` 读数（或明确登记阻塞原因）；② 文档三处口径一致；
③ 本批次各章 `[~]` 项全部有归属（做完或登记不做）。

---

## M71 · 回调停摆自检与在途兜底（P1）——已关闭（2026-11-18 全平台复测全过）

> **整章已归档** → **[RoadmapFinished · M71](RoadmapFinished.md#m71--回调停摆自检与在途兜底p1已关闭2026-11-18-全平台复测全过)**。
> 一句话：阶段探针 / 停摆自检 / 在途兜底 / 泵尾让出四件交付；2026-11-18 桌面 + Android + Web 复测均无停摆，
> iOS 仅打包未运行（边界，见归档「边界与不做」）。

---

## M72 · 回调阻塞根治（P1）——已关闭（2026-11-18 三端复测全过）

> **整章已归档** → **[RoadmapFinished · M72](RoadmapFinished.md#m72--回调阻塞根治p1已关闭2026-11-18-三端复测全过)**。
> 一句话：G1–G6 全部交付（含 G5 `HYGUI_CALLBACK_GATE=fail` 硬门槛），验收判据 1–5 全过，三端复测无停摆。
> 常驻门禁三件：`scripts/verify_callback_stall.ps1`（停摆五腿）/ `scripts/verify_cb_gate.ps1`（fail 档六腿）/
> `scripts/verify_web_cb_hang.mjs`（Web A–E 腿）。

---

## 已关闭里程碑（指针）

> 以下里程碑**已全部关闭**并交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

- **M72 · 回调阻塞根治（P1）** → [归档](RoadmapFinished.md#m72--回调阻塞根治p1已关闭2026-11-18-三端复测全过)
- **M71 · 回调停摆自检与在途兜底（P1）** → [归档](RoadmapFinished.md#m71--回调停摆自检与在途兜底p1已关闭2026-11-18-全平台复测全过)
- **M38 · 渲染合成收尾（P2）** → [归档](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)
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
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7/M10/M11/M12/M13/M14/M17/M18），
   便于溯源不断链；进行中里程碑的已完成部分同样归档，本文件只留未完成项
   （**真机待验项一律留在本文件**，用「待实机确认」小节或 `[~]` 标注）；
5. **状态标记口径**：`[ ]` 未做 · `[x]` 已交付（应尽快归档）· `[~]` 部分交付 / 环境阻塞 / 降级不做；
6. 本文件与 RoadmapFinished 之间的双向指针使用标题锚点（`文件#小节锚点`），改名标题时须同步修正反向链接。
