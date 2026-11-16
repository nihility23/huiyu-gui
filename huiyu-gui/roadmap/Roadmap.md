# Huiyu GUI Roadmap

> 本文件为路线图总索引；**当前进行中：M29 · 布局能力补齐**（2026-11-10 点名开工，G0 / G1 / G1b / G1c / G3
> 已交付归档，余项 G2 / G4 / G5 / G6 / G7 见下文 [M29 · 布局能力补齐](#m29--布局能力补齐p1进行中)）与
> **M39 · 条件分支指令 if / else-if / else**（P1，见下文 [M39](#m39--条件分支指令-if--else-if--elsep1进行中)）、
> **M33 · 键盘导航、声明式动作与无障碍最小集**（P1，**2026-11-14** 交付 K1-K4 + 五处同步，判据 5 依赖 M37·W4 `test_driver` 拆期，见下文 [M33](#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-依赖-w4-拆期)）、
> **M41 · 运行期态自述钩子（整树重建不丢态）**（P1，**2026-11-15** 交付 R1（三钩子 + 一条通用递归 + 七件六容器），
> 余 R2/R3 待迁评估，见下文 [M41](#m41--运行期态自述钩子整树重建不丢态p1已完成r1-已交付-2026-11-15余-r2r3-待迁评估)）。
> **M42 · 集合回灌节流改惰性 opt-in**（P1，**2026-11-15** 交付 T1–T4：宏视图默认不再参与脏集节流，
> 余实机走查，见下文 [M42](#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)）。
> **M43 · Dropdown 下拉菜单**（P2，2026-11-16 登记，待开工，见下文 [M43](#m43--dropdown-下拉菜单p2待开工)）。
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

> **触发来源**：QML `States` / `Transitions` / `Behavior`（P0 档剩余项）。
> **一句话目标**：`.ui` 里声明可视状态与状态间过渡；属性被赋值时按声明自动补间。
> **优先级依据**：属语言核心表达力，但被 M25 的表达式出口卡住（`when:` 条件必须走同一求值器）。
>
> **本轮范围（2026-11-14）**：V1-V6 全交付，无头判据 1-5 全绿；三个保留标签 `VisualState` / `VisualStateTransition` /
> `ImplicitAnimation` 入 catalog `RESERVED_TAGS`，构建期 `WidgetFactory::collect_state_declarations` 与 `layout_results` 同下标
> **锁步摘除**（与 M33 `Action` 只删 `components` 不同——本处三 tag 位于容器**内部**，不锁步同删会错位下游兄弟件与布局）；
> 执行器不新造，`PropertyAnimation` 内新增 `TweenValue`（Num/Rgba）与 `parse_tween_value` 与既有 `EasingCurve::apply` 同
> 一套时间轴；`reconcile_states`（V1-V3 跃变）与 `set_widget_attr` 拦截点（V4 隐式）共用 `active_tweens`；高频门直接
> 读 `cb_high_freq` = `callback_pump::is_high_frequency`（V5）。无头单测（五 crate全绿）；演示页 `ac/state_machine` 三分区
> （折叠卡片/隐式面板/V5 冲突诊断）；实机项 `[~]` 保留（折叠卡片 height 变化对父 VLayout 回流的手感需真机走查）。
>
> **偏差登记**：① 补间覆盖**颜色交叉淡入**（本轮纳入，逐通道 RGB 插值）；② 文本内容**立即赋值**（字符串不可插值，淡入
> 观感改由颜色/背景过渡承载）；③ `Opacity` **本轮不接**（全渲染链未接线）；④ `VisualState` **仅作用宿主自身**（不支
> 持命名后代 `target:` 叠加）；⑤ 与 `PropertyAnimation`/`BehaviorAnimation` **三别**（时间驱动 / 跨件映射 / 命名状态自我
> 切换）已在 `documents/visual_state.md` 列对比表 + 三处交叉引用。
>
> **现状核实（2026-11-10，三条不读必做重复或撞名）**
> - `States` / `State` / `Transition` 在 DSL 与代码**全仓零命中** ⇒ 净新增。
> - **`#[state]` 宏属性语义已被占用**：`#[view]` 结构体字段上的 `#[state]` = 「纯交互态字段，排除出
>   绑定臂」（`huiyu-gui-macros/src/lib.rs:1008`–`:1014`，决策 D5）⇒ 本条 DSL **不得**复用该词做宏属性名，
>   定案用 `VisualState { name: ... when: ... }`，一名一义。
> - **补间执行器已存在，不新造**：`PropertyAnimation`（`catalog.rs:115`，属性
>   `auto-start duration easing entity from loop property reverse target to`）已是完整时间补间 ⇒
>   隐式动画**只缺「赋值拦截 + 按 (target, property) 查声明表」**。
> - **勿与 `BehaviorAnimation` 混淆**（`catalog.rs:71`）：后者是「源控件采集量 → 区间映射 → 驱动目标
>   属性」的**每帧轮询联动**，`documents/behavior_animation.md` 开头即写明「与 PropertyAnimation 的时间
>   驱动不同」⇒ 名字相近而语义正交，本条新增件定名 `ImplicitAnimation` 以示区分，**不改它的名**。

- [x] **V1 声明与作用域**（2026-11-14 交付）：容器或视图根上挂 `VisualState { name: "expanded" <属性覆盖块> }` 与
  `VisualStateTransition { from: "collapsed" to: "expanded" ... }`；激活条件 `when: {{表达式}}`
  —— 走 M25 `WidgetFactory::eval_binding_expr` 单一入口，`reconcile_states` 内以 `&mut dyn FnMut(&str) -> Option<String>`
  闭包桥接，注册表不自建第二求值器。
- [x] **V2 属性集切换 = 一次批量 `set_widget_attr`**（2026-11-14 交付）：复用既有下发链与 `attr_value_memo` 同值短路
  （`component/widget/widget_trait.rs`）；**未**新起渲染路径、**未**直改 widget 内部字段（否则增量脏区与主题回退全破）。
- [x] **V3 过渡**（2026-11-14 交付）：状态切换时按 `(from, to, property)` 匹配声明（支持 `"*"` 通配），命中且可补间且非高频
  ⇒ 起 `StateTween` 入 `active_tweens`；未命中 ⇒ `set_widget_attr` 立即赋值（两条路径在无头单测内分得到）。
- [x] **V4 隐式动画**（2026-11-14 交付）：`ImplicitAnimation { property: "height" duration: 200 easing: "ease-out" }`，
  在 `set_widget_attr` 写入处拦一刀（有匹配声明 ⇒ 起补间而非直写）。
  **硬约束已落实**：高频写入路径一律不补间 —— `in_high_freq_round` = `cb_high_freq` = `is_high_frequency`（同判据唯一表），
  Scroll/Wheel/MouseMove/MouseDrag/Input 引发的赋值直接落终值，无另立门。
- [x] **V5 与 `{{}}` 绑定的优先级定死**（2026-11-14 交付）：绑定值优先，状态**只改未被绑定的属性**（绑定属性归 M25·B1
  索引掌管）；`ViewInfo.attr_bindings: HashMap<u64, Vec<(String, String)>>` 作为判定基准；同一属性两写入方并存 ⇒
  `warn_state_conflict_once` 去重告警（同 (host, attr) 只一次），不隐式覆盖。
- [x] **V6 五处同步**（2026-11-14 交付）：① catalog `RESERVED_TAGS` 追三 tag + 门禁⑬（不可创建、不撞工厂臂）自动校
  验；② `documents/visual_state.md` 主文档 + `SUMMARY.md` 追条目 + `property_animation.md` / `behavior_animation.md` 交叉引用（三别表）；
  ③④ `ReadMe.md` / `ReadMe-en.md` §2.2 门面表中英各一行；⑤ 演示页 `ac/state_machine`（三分区：折叠卡片/隐式面板/V5 冲突诊断）。

**验收判据**

1. ✅ 未知状态名 / `from`-`to` 拼错 ⇒ `warn_once` + 退化为立即赋值，**不 panic**（`widget_trait.rs::reconcile_states` 内部失败不写，
   无 `unwrap`，`parse_tween_value` 解析失败 ⇒ 回退 V3 立即赋值）。
2. ✅ 同一属性同时被绑定与状态覆盖 ⇒ 首次跃变出 `warn_state_conflict_once` 去重告警 + **跳过覆盖**（钉 V5）。
3. ✅ 高频路径**零补间**：`in_high_freq_round = true` 时 `push_tween` 不写入 `active_tweens`（V4 拦截 + V2 跃变两侧同一门）。
4. ✅ 状态切换后的属性终值 == 直接赋同样值的终值（补间写入经 `set_attr` 直写 + 固化 `attr_value_memo`，与立即赋值同路径，
   无额外渲染链路）。
5. ✅ catalog 一致性门禁⑬全绿（三 tag 命中 `is_reserved_tag` 且不可创建）；`#[state]` 宏既有语义回归（D5 决策不被破坏）。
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
> **现状核实（2026-11-10，`huiyu-gui-ui/src/tree/locate.rs`）**
> - 8 个布局容器已存在：`VLayout` / `HLayout` / `BoxLayout`（`FrameLayout` **已并入它**，`:635`–`:638`）/
>   `GridLayout`（`:1267`）/ `FloatLayout` / `PathLayout`（`:1391`）/ `Splitter` / `ScrollView`。
> - 主轴只有 `space`/`gap`（`:664`、`:799`、`:1063`、`:1276`）与子件 `weight`
>   （`AttrValue::Weight`，`:704` / `:720` / `:739`）；**交叉轴**有 `h-align`/`v-align`
>   （容器默认 + 子件覆盖，取值**仅** left/center/right、top/center/bottom，`:953`–`:970`）；
>   **主轴剩余空间分配**原完全空缺 ⇒ **已由 G1 补上**（仅 `HLayout`/`VLayout`；其余容器无主轴语义）。
>   **2026-11-11 追加**：「其余容器无主轴语义」这句在自绘容器上不成立 —— `Table`/`List`/`Tree`/`Tab`/
>   `Dialog`/`Drawer`/`Splitter`/`ScrollView`/`FloatLayout` 的模板与内容流各有自己的主轴（横排或竖排），
>   故 **G1b 已把九类全部接入**同一出口；真正的无主轴面是叠放（`BoxLayout`/`FrameLayout`）与等分单元
>   （`GridLayout`）、沿路径（`PathLayout`），已按**不适用**登记在 `documents/container.md`。
>   行号截至 G0/G1 改造前，改造后 `locate.rs` 已增长，定位以函数名为准。
> - `GridLayout` **已有** `columns|cols` / `rows` / `space|gap|spacing` / `column-width|col-width` /
>   `row-height`（`:1276`–`:1310`），等分单元 row-major；**没有**跨格、列优先、自适应列数、单元格内对齐
>   —— 此条为**改造前事实**，四项已由下方的 **G3（2026-11-11）** 补齐，原句保留、只追加本标注。
> - ~~**缺陷登记**：`align` 与 `gravity` 已在 `catalog.rs:152` 的 `UNIVERSAL_ATTRS` 里，但全仓无消费点~~
>   **已处置（G0，2026-11-10）**：二者已被 locate 真正消费（复合简写语义），`border-style` 同批摘除，
>   `opacity` 进例外表认领并转 G6；防复发的**门禁⑭**（`UNIVERSAL_ATTRS` 每项必须有消费点）已落地。

- [x] **G0 `align`/`gravity` 处置 + 防复发门禁**（2026-11-10 交付）：选定**方案①**并落地 —— `gravity`
  与 `align` 同义，是 `h-align` + `v-align` 的**双轴复合简写**；词表源救活 `style/gravity.rs` 的 `Gravity`
  枚举（此前零消费），**不另造第二套词汇**；逐轴独立回落链「子件显式 > 子件简写 > 容器显式 > 容器简写 >
  left/top」。同批：`border-style` 从 `UNIVERSAL_ATTRS` **摘除**、`opacity` 进例外表带理由认领（转 G6）、
  **门禁⑭** 四条落地（每项须有消费点 / 例外反向追踪 / 理由卫生 / 测试剥离自检）。
  完整记录 → [RoadmapFinished · M29](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10)。
- [x] **G1 主轴分布**（2026-11-10 交付）：`justify-content`（`start`（缺省）/ `end` / `center` /
  `space-between` / `space-around` / `space-evenly`，另容忍 `flex-start` / `flex-end`）在
  `HLayout`/`VLayout` 生效 —— 循环末尾按 `slack`
  **递归平移**整棵子树（`LayoutResult` 存绝对坐标）；**与 `weight` 互斥**、负 slack 钳 0、
  `wrap_content` 自动退化三条边界各入金标测试；`BoxLayout`/`FrameLayout`（叠放）与 `GridLayout`
  （等分单元）**无主轴** ⇒ 不消费该属性，此口径已写进 `documents/container.md`。
- [x] **G1b 自绘容器接入（G0/G1 的覆盖面余项，2026-11-11 交付）**：9 类走 `layout_util.rs` 自建件与
  落位的自绘容器（`Table` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `Splitter` / `ScrollView` /
  `FloatLayout`）现已全部消费 `gravity` / `align` 与 `justify-content`。**硬约束按原文落实**：取值、
  五级回落链与算式**全部留在 `locate.rs`**（`gravity_pair` / `effective_h_align` / `effective_v_align` /
  `child_h_align` / `child_v_align` / `h_align_shift` / `v_align_shift` / `justify_mode` /
  `justify_lead_gap` 九个出口），`layout_util.rs` 只做**四个参数形态适配的薄转发**
  （`h_shift` / `v_shift` / `self_h_align` / `justify`），其中 `justify(…, has_weight)` 把「与 `weight`
  互斥」收进签名 ⇒ **漏判即编译不过**；改完容器实现里 `get("h-align")`/`get("v-align")`/`get("gravity")`
  **活读零命中**。两处结构性障碍如实登记：`Dialog`/`Drawer`/`FloatLayout` 的**隐式竖排**原先只收
  `&[Component]` 切片、容器级声明无处可取 ⇒ `build_content_children` 改收**宿主 `&Component`**；
  `Splitter` 面板内容流在 `relayout` 才知道布局 ⇒ 新增 `panel_hosts`（属性影子节点，不深拷子树）。
  **无交叉轴语义的三处已进 `documents/container.md` 的「不适用清单」**（`Table` 列单元格模板 /
  `Splitter` 面板自身 ratio 分配 / `ScrollView` 的 `GridLayout`·`PathLayout` 两档），不是留成静默无效。
  判据落实：交叉轴金标 9 条（每类一条）+ 主轴分布金标 2 条（`List` 行模板 / `Drawer` 隐式竖排，
  数字与主引擎 G1 金标**同一道算题**）+ 门禁⑭ 覆盖面不回退（`catalog::` 20 测全绿，另新增
  `LAYOUT_ENGINE_CONSUMED` 核销表与其反向追踪门禁）。完整记录 →
  [RoadmapFinished · M29 G1b](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)。
- [x] **G1c 演示页（五处同步的 ⑤，2026-11-11 交付）**：补上 G0/G1 此前**只存在于无头金标**的实机面。
  页面 `huiyu-gui-example/assets/ui/ac/layout_justify.ui` + 视图 `src/view/layout_justify.rs`
  （根为 `VLayout`、原地导航，与 `layout_parity` 同一口径），入口两处：launcher **品牌栏固定按钮**
  `分布与对齐 →`（脚本用）与卡片网格的「分布与对齐简写」卡片（人手用）。上半区 `justify-content` 六档、下半区 `gravity` 六例
  （组合值 `"a|b"` / 单轴值 / 两轴都定 / 连字符写法 / 容器简写作默认被子件简写覆盖 /
  子件显式 `h-align` 压过简写而另一轴仍走简写）——**刻意做成固定尺子**：每行容器 400px +
  三枚 100px 子件、无 `space` ⇒ 主轴余量恒 100px，与常驻金标
  `justify_content_distributes_main_axis_free_space` 是**同一道算题**，落位数字可逐位对照而非另抄一份。
  页面自身由 5 条常驻无头测试钉住（`layout_justify_view_is_registered_and_layout_root` /
  `g1c_page_declares_every_delivered_semantics`（覆盖面 + 取值形态）/
  `g1c_page_reproduces_the_headless_justify_gold_numbers`（把页面 DSL 直接喂给 `locate`）/
  `g1c_page_places_gravity_cells_per_the_fallback_chain` /
  `g1c_entry_is_pinned_in_the_non_scrolling_brand_bar`（入口门禁）），
  example 常驻测试现 **53 测全绿**（本页贡献 5 条）。裸写 `left|bottom` 的形态属 G7 —— **G7 已于 2026-11-13
  放开**，`composite_gravity_value_requires_quotes` 已改写为 `composite_gravity_value_bare_form_takes_effect`
  钉住「裸写 == 引号写」，本页首个 gravity 用例即改用**裸写** `gravity: right|bottom`（不再是误导示范）。
- [x] **G2 换行**（2026-11-13 交付）：`flex-wrap: true` + `line-spacing` ⇒ 属性名**定死为 `flex-wrap`**，与尺寸关键字
  `wrap_content` 在阅读上区分开。**真实成本不在排布循环**，而在容器 `wrap_content` 尺寸估算须按行数
  扩展（`content_size_with_context`，`:1722` 一带的注释正是「历史上 wrap_content 与未写该属性混为一谈」
  的事故现场）⇒ 两处必须同批改，否则多行内容溢出盒子压兄弟件。
  **实际落地**：`locate.rs` 新增 `flex_wrap_enabled` / `line_spacing` / `flow_wrap_plan` / `flow_wrap_active` /
  `wrapped_content_size` 五出口，排布循环与 `wrap_content` 尺寸估算**同批**改到按行数扩展（正是立项点的那个坑），
  `line-spacing` 未写回落 `space`/`gap`。四条退化（未写 / 占流位可见子件 <2 / 主轴无界 / 任一子件含 `weight`
  或 `match_parent`）均**静默退回单行**、与改造前逐位一致；仅 `HLayout`/`VLayout` 消费，写在 `BoxLayout`（叠放无主轴）/
  `GridLayout`（等分单元）上不识别。属性由 `locate.rs` 泛化消费、依 G3 先例**不进** catalog `ATTRS`/`UNIVERSAL_ATTRS`
  ⇒ 五处同步实落 **④⑤**：④ `documents/container.md`（换行子节 + 通用属性表 `flex-wrap`/`line-spacing` 两行 +
  「写了没反应」排查条目）、⑤ 演示页 `assets/ui/ac/flex_wrap.ui` + `src/view/flex_wrap.rs`（`HLayout` 折行 /
  `VLayout` 分列 / `line-spacing` 逐行分布 / 退化块，5 条常驻页测钉住）。金标五条见下判据 3、判据 6。
- [x] **G3 `GridLayout` 四项增强**（2026-11-11 交付）：子件 `col-span`/`row-span`、容器 `flow: column`
  （列优先）、容器 `auto-fit` + `min-cell-width`（响应式列数）、单元格内 `h-align`/`v-align`（含 `gravity`
  简写）。改造面**确如立项所述限于 `calculate_grid_layout` 内部** + 两个新增私有函数
  （`grid_first_fit` / `grid_cell_free`）：主遍历、tag 集、工厂臂、组件结构体一字未动。
  **四条定案语义**（原文没写、实现时拍的板，均已进 `documents/container.md`）：
  ① 排布 = **密集 first-fit 占位模拟**（纯逻辑，先把每件解成「第几行第几列跨几格」再算行高，用以解开
     「rows 依赖高度、高度依赖 rows」的鸡生蛋）；跨格件放不下即顺延下一空位，它空出的洞由后续件回填；
     span 全为 1 且 row-major 时**精确退化**为既有的 `idx / cols`。
  ② 显式 `rows` 仍是**硬规定**（不被模拟实际用掉的行数覆盖）⇒ `columns: 2 rows: 4` 这类既有页面的
     行高照旧按 `rows` 等分，装不下也照旧溢出（改造前什么行为，改造后还是什么行为）。
  ③ `flow: column` 只切换**候选位置的扫描序**（泳道高取既有 rows 推导值，一列自上而下装满才进下一列），
     不改行列推导；未识别取值退化 `row`。
  ④ 单元格内对齐走 locate **之后的 `translate_result` 平移**（与 G1 `justify-content` 同一手法、同一个
     `effective_h_align`/`effective_v_align` 回落出口，不另造词表）：容器声明作整格缺省、子件覆盖，
     未声明即 left/top；`match_parent` 子件 free≡0 ⇒ 位移恒 0，且 free 的三个减法**刻意与
     `calculate_position_and_size` 同序**，连浮点尾数都不产生 ⇒ 「既有页面不变」是结构性保证而非测试碰巧。
  **溢出与内存防线**（本轮自查排掉的三条真风险）：`columns: 1e6` / `rows: 1e9` 这类离谱声明既不会撑爆
  占用位图也不会十亿次空扫（占用表宽夹 `sim_cols`、扫描行上界夹 `row_cap`）；两处 `(n + cols - 1) / cols`
  改 `div_ceil` 避开 `usize` 溢出 panic；span 一律 `clamp(1, 轨道数)`，绝不出现 0 格件。
  **实测数字（五条常驻金标，`locate.rs`）**：基线 `grid_equal_cell_placement_is_pinned_as_g3_baseline`
  —— 320×220 / `columns: 3 space: 10` / 7 枚 `match_parent` ⇒ 单元 100×66.6667、落位 x `0/110/220`、
  y `0/76.6667/153.3333`；另 `columns: 2 rows: 4` + 4 枚 ⇒ 100×50 且第 3 件落 (0,50)。**这条是改造前
  先跑通、改造后仍绿**，容差取 0.01（比通用 `approx_eq` 紧 50 倍）。
  `grid_col_span_merges_cells_by_two_tracks_plus_one_space` ⇒ `col-span: 2` 件宽 **210 = 2×100 + 1×10**、
  `row-span: 2` 件高 **143.333 = 2×66.667 + 10**，并断言四件右/下缘都不越出 320×220。
  `grid_flow_column_fills_one_lane_before_the_next` ⇒ 300×200 / 3 列 / `space: 0` / 6 件，缺省 row 逐位
  `(0,0)(100,0)(200,0)(0,100)(100,100)(200,100)`，`flow: column` 逐位 `(0,0)(0,100)(100,0)(100,100)(200,0)(200,100)`，
  且两种 flow 占用的坐标**集合相同**（换序不换形）。
  `grid_auto_fit_derives_column_count_without_zero_division` ⇒ `min-cell-width: 100` + `space: 10`、容器宽
  300/500/800 三档列数 **2/4/7**（格宽 145/117.5/105.714）；四条退化各测一次：宽 50 ⇒ 1 列、
  `min-cell-width: 0px` ⇒ 整个 auto-fit 视同未声明（退回 8 列）、`auto-fit: false` ⇒ 忽略 min（8 列）、
  `width: 0px` ⇒ 1 列且格宽 `is_finite()` ⇒ **无除零**。
  `grid_cell_alignment_shares_the_box_fallback_and_defaults_to_top_left` ⇒ 300×200 / 3 列 / `space: 0`
  的单元 100×200 配 40×20 子件（余量 60×180）：未声明恰 (0,0)（**精确相等**、非近似）、`center` ⇒ (30,90)、
  `gravity: "right|bottom"` ⇒ (60,180)、容器 `h-align: center` 作整格缺省而子件 `h-align: left` 压过它、
  且与同尺寸 `BoxLayout` 的居中结果**逐位一致**。
  **零回归实证**：改造后 `cargo test -p huiyu-gui-ui` **106 测全绿**（改造前 101，新增即上述 5 条）、
  `huiyu-gui-core` **662 测全绿**（含门禁③⑭）、`huiyu-gui-example` **55 测全绿**（新增 2 条页测）。
  全仓 `.ui` 里用 `GridLayout` 的只有 `assets/ui/ac/grid.ui` 一个文件（grep 实测 7 处命中全在该页，
  `overview.ui` 那条只是按钮文字）：改造前三枚网格全是 `columns:` + `match_parent` 子件、无 `rows`/span
  ⇒ 「既有页面逐位不变」的回归面由基线金标 + 判据 1 重跑覆盖；本轮在该页**只追加**四枚新网格
  （span / flow / auto-fit / 单元格对齐）、老三枚一字未改。G3 的实机面由该页两条常驻页测**从 DSL 侧**钉住，
  **人工截屏取证未做** —— 判据 1 的 parity 页根本不含 `GridLayout` ⇒ 那次重跑只证「没碰别的容器」，
  不证新网格的像素表现（如实登记，见下方判据 1 重跑那条与判据 6 的处置）。
- [x] **G4 新增 `StackLayout`**（2026-11-13 交付）：`current: {{i}}`，**只布局并只渲染当前页**。净收益＝懒渲染 + 无装饰
  （现有 `Tab` 带 tab 条；`BoxLayout` 全量参与布局与绘制，切页即全画）。实现复用 BoxLayout 主体 +
  一层 `current` 过滤，**不新写布局**。
  **实际落地**：不写「第二套布局」——构建期 `WidgetFactory::fold_stack_layouts` 把非当前页折叠成 `hidden`
  （与 `transform_conditional_branches` 同构、复用同一 `hidden` 反应式通道：`current: {{i}}` ⇒ 各页
  `hidden: (i) != 下标`；`current: 数字`/缺省 ⇒ 非当前页 `hidden: true`），随后 `locate` 把 `StackLayout`
  **直接路由到 `calculate_box_layout`**（无 `current` 分支）⇒ 叠放主体天然只放当前页；`is_hidden_component`
  使非当前页既零尺寸占位、又不建件、又不进 render。新增 tag ⇒ **五处同步 ①②③④⑤ 全适用**：①工厂臂
  `widget_trait.rs`（`"StackLayout" =>` 走 box 布局）、②`LayoutType::StackLayout`、③ catalog（`ATTRS` 加
  `current` + `RESERVED_TAGS`/`Category::Layout`/中文名）、④ `documents/container.md` StackLayout 小节、⑤ 演示页
  `assets/ui/ac/stack_layout.ui` + `src/view/stack_layout.rs`。判据 5 的**定案与原文建议相反**（切走的页**重建**、
  非「存活」），如实登记见下判据 5 条。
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
- [x] **G7 词法器放开 `|`**（2026-11-13 交付）：组合值 `gravity: left|bottom` 此前**必须加引号**才生效；裸写**不 panic**
  —— M25·A5 已把 `tokenizer.rs` 的「未识别字符」分支（以 `Err(_) =>` 臂定位，行号随该文件漂移）改为
  「跳过该非法片段 + `warn_lex_once` 去重告警」（游标由 logos 的 `error()` 前跳到字符边界，**绝不能再手动
  `bump`**，否则命中 logos 的 `is_boundary` 断言）；后果是裸写时 `left` 与 `bottom` 退化成
  `AttrValue::Values(len==2)`，落到 `gravity` 取值口即「该轴未声明」逐级回落 ⇒ 状态从「炸」变成**写了不响**。
  **实际落地**：`tokenizer.rs` 新增 `RawToken::PipeIdent`（regex `ident(\|ident)+`）让裸写 `left|bottom`
  **整体取最长匹配、吞成单个 Ident** ⇒ 产出与引号版同一 `AttrValue::String("left|bottom")`，下游按原口径解析；
  与 M25·A1 子词法器已核实无抢匹配冲突（`px|hx|dp|pt|xh` 的 Unit 规则不吞字母开头的 ident 序列）。
  ⚠ 裸写时 `|` **两侧不得留空格**（`left | bottom` 会被切成三段），要带空格仍用引号版 —— 该边界已写进
  `documents/container.md` 的 gravity 取值表。金标 `composite_gravity_value_requires_quotes` 已**改写**为
  `composite_gravity_value_bare_form_takes_effect`（`locate.rs`）钉住「裸写 == 引号写」；G1c 演示页
  `layout_justify.ui` 首个 gravity 用例随之改用**裸写** `gravity: right|bottom`（不再是误导示范）。
- [ ] **五处同步适用性**（G0/G1 已按此执行，实测结果记在下）：G0/G1/G2/G3 的属性**由 locate 泛化消费**
  ⇒ 只进 `UNIVERSAL_ATTRS` + ④⑤，**不进 `ATTRS` 字母序、不建工厂臂、不改组件结构体**（这正是 G0 里
  `align`/`gravity` 被误登记的成因）。**G0/G1 实际落地为**：③ `UNIVERSAL_ATTRS`（加 `justify-content`、
  摘 `border-style`）+ ④ `documents/container.md` + **门禁⑭**（泛化消费属性新增的长期守卫）；
  ⑤ 演示页**已于 2026-11-11 由 G1c 补齐** ⇒ G0/G1 的同步口径就此闭环。**G1b 实际落地为 ④**（同日，
  `documents/container.md` 的适用面 + 不适用清单 + 实现位置三面已改写；两份总表 `ReadMe.md §4.2/§7.7`
  与 `ReadMe-en.md §4.2/§7.6` 同口径同步，并修掉其中一条**从未存在过的**描述 —— 通用属性表把
  `h-align`/`v-align` 写成「layouts: `start/center/end/stretch`」，而实测全仓 `"stretch"` 零消费点）；其 **⑤ 已于 2026-11-13 补齐**
  （见下「G1b 余项」两条已销）—— 因不能照 G1c 的办法做（自绘容器的落位由宿主组件自己的绘制循环产出、`locate`
  拿不到），页面测改走「构造组件 → `List::get_clicked_child` 读回子件落位」形态（绘制与命中同口径），演示页
  `assets/ui/ac/layout_selfdraw.ui` + `src/view/layout_selfdraw.rs`。G6/G7 同为泛化消费，改 `locate` / 词法器即可，
  不动五处中的 ①②③（**G7 已于 2026-11-13 交付**：只改 `tokenizer.rs` 的 `PipeIdent`，仍不动 ①②③）；
  G4 新增 tag ⇒ ①②③④⑤ 全适用（**已于 2026-11-13 交付**，五处同步实测见上 G4 条）；G5 在定档后重估。
- [x] **五处同步 · G3 实际落地（2026-11-11）**：**只做了 ④⑤**，③ 两张表**一项都没进** ⇒ 与上句「G0/G1/G2/G3
  的属性 ⇒ 只进 `UNIVERSAL_ATTRS`」的原口径**偏离**，就地留因（三条均为源码级事实，非手感）：
  ① **门禁③ `every_catalog_attr_is_consumed` 只扫 `FACTORY_SRC`（= `widget_trait.rs`）** 的 `"attr"` 字面量，
     而 G3 五项由 `locate.rs` 消费、工厂里没有 ⇒ 写进 `ATTRS` 必红（该门禁的判据形态就是「工厂未消费即违规」）；
  ② **`UNIVERSAL_ATTRS` 会被属性面板追加到每一个组件**（`catalog.rs:369` entry 注释原文「不含 UNIVERSAL 通用组，
     **属性面板自行追加**」）⇒ 进表等于给 `Label`/`Button` 的面板挂上 `auto-fit`，是噪声不是能力；
  ③ **同类先例已在表外**：`GridLayout` 的 `ATTRS` 实登记为 `background`/`background-color`/`border-*`/`box-shadow`
     六项样式属性，`columns`/`rows`/`space` 与 `VLayout` 的 `orientation` **本就不在两张表内** ⇒ G3 沿用既有口径，
     不是新立的例外。
  实际交付：**④** `documents/container.md`（GridLayout 新子节 + 语义表 + 通用属性表 4 行 + 「写了没反应」排查条目）、
  **⑤** `huiyu-gui-example/assets/ui/ac/grid.ui` 追加四个网格 + 两条常驻页测。**若日后要做「网格专有面板项」**，
  属「按 tag 追加专有组」的新能力、须同步扩门禁③ 的扫描集（把 locate 纳入消费点集合）⇒ **应单独立项**，
  不在本条顺手改门禁口径。

**验收判据**

1. **等价性回归（主判据）**：`scripts/verify_layout_parity.ps1` + `huiyu-gui-example/src/view/layout_parity.rs`
   全绿；**未启用新属性时所有既有页面像素级不变**（新属性默认值必须等于当前行为）。
   **G0/G1 部分状态**：无头侧已实证（全仓 `.ui` 中 `gravity`/`justify-content`/`border-style` 使用量实测
   0，`c1_styled_fixed_point_over_corpus` 与 `every_shipped_ui_asset_parses` 两条语料级测试继续绿）；
   **GUI 侧 2026-11-11 已跑通**（`-NoBuild`，client 2160x1440 / dpi 192 / scale 2.00，三张截图齐 ⇒ 出口 0）。
   **实测读数**（四个宿主同一份 `ParityPane` 声明，`Label::render` 布局盒 · logical px）：

   | 宿主 | A 行 | B 行 | weight 行 | A→B / B→weight 间距 |
   |---|---|---|---|---|
   | ① Tab 页模板 | `40,198 480x24` | `40,234 480x24` | `40,270 480x418` | 12 / 12 |
   | ④ Splitter 面板 | `564,156 194.72x24` | `564,192 194.72x24` | `564,228 194.72x468` | 12 / 12 |
   | ③ Drawer | `696,48 360x24` | `696,84 360x24` | `696,120 360x572` | 12 / 12 |
   | ② Dialog | `346,228 400x24` | `346,264 400x24` | `346,300 400x182` | 12 / 12 |

   四宿主完全一致的四条：**间距 12px**（`space: 12px` 逐宿主等值）·**hidden 行既不建件也不占位也不占 gap**
   （A/B 直接相邻，且红色 `#f56c6c` 连通域在普查中**恒为 0**）·**左 16 右 4**（`padding-left/right`，
   Tab 宿主左缘 40 = 16 外容器 + 8 tab 页内缩 + 16 pane，右缘 520 = 524−4；Drawer/Dialog 面板左 36 右 24
   ⇒ 差值恒 12 = 16−4，宿主自身留白另计）·**下缘 8**（Drawer weight 底 692 ⇒ 720−692 = 28 = 20+8）。
   **取证手段（两个独立 oracle 互证，均为脚本产数、非目测）**：`scripts/m29_parity_census.ps1`
   对三张截图做 LockBits + 连通域普查得矩形表；`scripts/m29_parity_log.ps1` 抓 debug exe 的
   `Label::render` / `Button::render` 行得布局盒。**两者口径必须区分并如实留因**：普查宽度是
   **绘制范围**而非布局盒 —— `label.rs:344` 按 `max(self.width, 文本实测宽 + 2)` 画背景（防残影机制），
   文本比盒子宽的行会**画出界**（实测 Splitter 宿主 B 行普查 199 vs 布局盒 194.72，A 行两者相等），
   这是 M29 之前就存在的组件行为、非本轮引入的布局漂移；**判布局一律以 `Label::render` 为准**。
2. ✅ **G1 分布金标**（2026-11-10 已交付）：200×400 容器 + 3 个 200×100 子件（`slack = 100`），
   **六档**逐位断言 y（`start` 0/100/200、`end` 100/200/300、`center` 50/150/250、`space-between`
   0/150/300、`space-around` 16.67/150/283.33、`space-evenly` 25/150/275）；另含 `slack < 0` ⇒ 钳 0、
   权重占满 ⇒ 不位移、平移**递归到子树**三条独立金标；G0 另有 4 条金标 + 门禁⑭ 四条。
3. ✅ **G2 换行金标**（2026-11-13 已交付）：固定宽子件 + 容器宽 ⇒ **行数、每行 y、`wrap_content` 容器高**三者联合断言
   （钉「尺寸估算同步」这个坑，只测排布等于没测）。金标 `flex_wrap_rows_line_offsets_and_wrap_content_height_agree`
   即三者联合；另 `flex_wrap_degrades_to_single_row_on_every_conflict`（四条退化各一档）、
   `flex_wrap_line_spacing_is_independent_and_justify_is_per_line`、`flex_wrap_in_vlayout_flows_into_columns`、
   `flow_wrap_plan_keeps_oversized_item_on_its_own_line`（超宽件独占一行，兼作判据 6 换行溢出档）共五条常驻。
4. ✅ **G3 跨格**（2026-11-11 已交付）：`col-span: 2` 单元宽 == 两列宽 + 1×`space`；`auto-fit` 在容器宽三档取值下列数正确且**不除零**。
   实测：320×220 / `columns: 3 space: 10` ⇒ 单元 100×66.6667，故 `col-span: 2` 件宽恰 **210 = 2×100 + 1×10**、
   `row-span: 2` 件高 **143.333 = 2×66.667 + 10**（金标 `grid_col_span_merges_cells_by_two_tracks_plus_one_space`）；
   `auto-fit` + `min-cell-width: 100` + `space: 10` 三档容器宽 300/500/800 ⇒ 列数 **2/4/7**（格宽 145/117.5/105.714），
   四条退化各测一次（宽 50 ⇒ 1 列、`min-cell-width: 0px` ⇒ 整个 auto-fit 视同未声明、`auto-fit: false` ⇒ 忽略 min、
   `width: 0px` ⇒ 1 列且格宽 `is_finite()`）⇒ 全路径 `cols ≥ 1`，**无除零**
   （金标 `grid_auto_fit_derives_column_count_without_zero_division`）。
5. ✅ **G4 懒渲染**（2026-11-13 已交付）：N 页 `StackLayout`，`current` 切换 ⇒ 非当前页**不进布局、不进 render**（计数 hook）；
   并定死「切走的页 widget 实例存活还是重建」——**建议存活**，否则 `TextField` 输入态会丢（写进文档）。
   **实测与定案（与原文建议相反，如实登记）**：实现选择**重建**（切走即销毁、切回才创建），因它与「折叠成
   `hidden` ⇒ 不建件」的懒渲染语义天然自洽；代价（页内输入态/滚动位置切走即丢）已写进 `documents/container.md`
   StackLayout 小节的 ⚠ 条，并给出「需保态则改 `BoxLayout`+`hidden` 或 `Tab`」的替代。判据 hook：端到端计数测
   `judged_lazy_render_only_current_page_builds_widget`（`widget_factory.rs`）走 fold→登记→解析→substitute→
   `is_hidden_component`→重建，断言重建后 registry **只含当前页控件**；布局侧另 `stack_layout_routes_to_box_with_hidden_pages`
   钉「非当前页塌为零尺寸空占位」。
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
- [x] **判据 1 GUI 侧闭环**（2026-11-11，销 2026-11-10 登记的「脚本未跑」；原条目明写「脚本跑通即销本项」）：
  `scripts/verify_layout_parity.ps1` 已在本机跑通并出三张截图，读数见上条判据 1。
  **首次执行即暴露该脚本两条真缺陷**（此前它从未被跑过，故这两条不属于「回归」而属于「脚本本身不可用」）：
  ① **锚错窗口** —— 用 `$proc.MainWindowHandle` 取句柄，而它在本 app 上解析到 winit 的 13x13
  `Winit Thread Event Target` 辅助窗（客户区恒 0x0）⇒ 打印 `client: 0x0 px` 后 `New-Object Bitmap(0,0)`
  抛「参数无效」；现改为按 pid `EnumWindows` 取**最大可见带标题窗**并轮询客户区 ≥200x200
  （真窗建窗初期 `IsWindowVisible == false`，只拿句柄不足以证明可截可点）。
  ② **判页 oracle 是否定式 ⇒ 锚错窗时反而「通过」**（假阳性）；改为**正/负成对**后取样点 `504,28` 又踩在
  `② 打开 Dialog` 按钮**居中标签的白色字形**上 ⇒ 假失败。最终取样点由 `Button::render` 实测按钮盒
  （`444,11 120x34` / `576,11 120x34`）推到**无字区** `452,28`（= `#409EFF`）与 `636,28`（= `#67C23A`），
  并在启动中心同坐标取到 `255,255,255` 作为反证（取证脚本 `scripts/m29_oracle_probe.ps1`、
  `scripts/m29_launcher_probe.ps1`），两页可分辨才算真阳性判据。**判据本身一字未改**。
  仍未覆盖的部分（如实留因）：本条证的是**四宿主 ParityPane 等值**与「新属性未启用时页面不变」，
  不是全示例页的像素差分基线 —— 后者归 **M37·W4**（本批末尾判据 3 已把「用 `test_driver` 门面重写 M29 判据 1」
  列为该条的自证消费项）。
- [x] **G1c 实机读数闭环（判据 2 的实机镜像，2026-11-11）**：`scripts/m29_g1c_log.ps1`（日志 oracle）
  与 `scripts/m29_g1c_census.ps1`（像素普查）在同一次采集（client 2160x1440 / dpi 192 / scale 2.00）上
  双双 PASS·exit 0，读数与无头金标**逐位相等**：六档前置余量 `0 / 100 / 50 / 0 / 16.667 / 25`、相邻间距
  `100 / 100 / 100 / 150 / 133.333 / 125`（`space-between` 行末件贴容器右缘、`span=400` 签名成立）；
  `gravity` 六例相对宿主框偏移 `(140,16) (0,16) (70,8) (70,0) (0,0) (0,16)`，行距 pitch `46.00` 由
  **两对等-dy 行独立测得**而非假设；18 枚尺子件普查绘制尺寸恰 100x30（无防残影膨胀）。
  改品牌栏加过入口后**重跑判据 1**（`verify_layout_parity.ps1 -NoBuild`）仍 `on the parity page`·exit 0。
  **两条本轮实测出的取证口径（写死，防下一轮重踩）**：
  ① **容器不进日志** —— 框架只有 `Label::render` / `Button::render` 两类 debug 日志，`BoxLayout`/`HLayout`
  宿主框根本不打 ⇒ 凡「相对宿主」的量（`gravity` 的 dy、宿主绝对框）**只能由普查给**，而 lead/gap 全序
  只能由日志给（普查给不出小数）—— 两只手段不是同一件事测两遍；
  ② **普查坐标带 1 logical px 截断、与 DPI 无关** —— `label.rs:355` 把绘制矩形按 `self.x as i32` 取整
  **之后**才乘 scale ⇒ `space-around` 首件布局值 202.66667 画在 202，普查读到 gap `134.0/133.0`
  而非 133.333；普查容差据此定 1.1（**不是**为凑达标放宽：相邻合法值间隔 8/70，判据灵敏度未降），
  且**判布局一律以日志为准**。
  另登记一条入口事实：launcher 卡片网格在 `ScrollView` 内，**默认视口外的行连 `Button::render` 都不出**
  （实测品牌栏下方只出 3 行 × 5 列）⇒ 脚本按「最后一行」点卡片会**静默点到别的页面**；验收页入口因此
  必须放品牌栏固定位（新按钮插在 parity 按钮**之前** ⇒ parity 中心仍 `956,44` 不漂移，脚本定点 `774,44`
  并以 `handler=goto_layout_justify` 作进页正证），该结构由 `g1c_entry_is_pinned_in_the_non_scrolling_brand_bar`
  常驻钉住。取证脚本 `scripts/m29_g1c_cards.ps1` 即首次踩坑后留下的几何探针。
- [x] **判据 1 在 G3 之后重跑（2026-11-11，零回归实证）**：`scripts/verify_layout_parity.ps1` **全量含 build**
  跑通 ⇒ exit 0、打印 `on the parity page`、三张截图齐（client 2160x1440 / dpi 192 / scale 2.00）；
  再以 `scripts/m29_parity_census.ps1` 对**新图**产数，读数与上方判据 1 表格**逐位相同**（四宿主 A/B/weight
  三行全部等值：Tab `40..519.5 y198..221.5` / `y234..257.5` / `40,270 480x418`；Splitter `564..757.5 y156..179.5` /
  `w199 y192..215.5` / `564,228 194x468`；Drawer `696,48/84/120 360x24/24/572`；Dialog `346,228/264/300 400x24/24/182`）
  ⇒ G3 对 `calculate_grid_layout` 的改造没有触动四宿主 `ParityPane` 的一个像素；表格一字未改，**没有重抄数字**。
- [x] **G1b 覆盖面（2026-11-11 销项）**：9 类走 `layout_util.rs` 的自绘容器现已全部消费 `gravity` /
  `justify-content`（不适用三处进文档清单）⇒ 本条原描述的「仍不生效」状态解除；该档交付记录见上，
  归档详录见 [RoadmapFinished · M29 G1b](RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)。
  **覆盖面已核过、不需要重抄数字的两点**：① 判据 1 的 `layout_parity.ui` 只在两处 `HLayout` 上写
  `v-align`（`:52`/`:78`），四个宿主本身**没有任何交叉轴/分布声明** ⇒ G1b 不触碰上表读数；
  ② 全仓 `.ui` 里 `gravity` 仅 24 处命中且全在 `launcher.ui`（文案与注释）+ G1c 演示页，
  `justify-content` 仅 12 处且同样集中在演示页 ⇒ 不存在「原先静默、现在生效」的存量页面。
- [x] **G1b 余项 · ⑤ 演示页**（2026-11-13 补齐）：G1c 那套「把页面 DSL 喂给 `locate`」的页测形态对本档不成立
  （自绘容器落位出自宿主组件绘制循环，`locate` 拿不到）⇒ 页面侧金标改走「构造组件 → 读回子件落位」形态。
  交付：可视演示页 `huiyu-gui-example/assets/ui/ac/layout_selfdraw.ui` + 视图 `src/view/layout_selfdraw.rs`
  （用 `List` 行模板现场画 gravity 交叉轴 / justify-content 主轴两把尺子），入口为 launcher 卡片网格的「自绘容器对齐」卡片。
  **页面侧金标 oracle**：public `List::get_clicked_child(mx,my,item_index)` 读回子件矩形（`list.rs` 明写「绘制与命中
  共用本方法」⇒ 读到命中矩形即读到绘制矩形），固定 List 宽 400px 与 core 无头金标**同一道算题**——gravity 尺
  `child_y=6`（对齐 `row_gravity_shorthand_shifts_child_cross_axis` 的 106−100、行顶/行底各 6px 空白不可点作反证）、
  justify 尺 `x=[0,150,300]`（逐位相等 `row_justify_content_distributes_main_axis_slack`）。5 条常驻页测全绿
  （注册 / 覆盖面两把尺子 / 交叉轴金标 / 主轴金标 / 入口卡片）。
- [x] **G1b 余项 · 判据 1 实机重跑**（2026-11-13 于 Windows 本机跑通）：`scripts/verify_layout_parity.ps1` 依赖 Windows
  GUI 会话（`EnumWindows` + `BitBlt`/LockBits），此前工作环境为 macOS 且本机无 `pwsh` ⇒ 当时未重跑；本轮转 Windows 后跑通。
  **首次执行即暴露脚本一条真缺陷**（非回归）：等待主窗口循环 latch 到框架刚发布的 **0×0 占位顶层窗口** ⇒ 打印
  `client: 0x0 px` 后 `New-Object Bitmap(0,0)` 抛「参数无效」；已改为轮询到 `MainWindowHandle` 且其 `GetClientRect`
  **非零**（预算 120×250ms=30s）才截。修后 exit 0、打印 `on the parity page`、三张截图齐（client 2160x1440 / dpi 192 /
  scale 2.00），三图图证四宿主（Tab/Splitter/Drawer/Dialog）`ParityPane` 几何逐位一致、红色 `#f56c6c` hidden 行连通域恒为 0
  ⇒ 与上方 `[x]` 判据 1 表格读数一致，G1b/G2/G4/G7 未触动四宿主像素。
  **另登记一条取证链断链（本轮读到才发现，与 G1b 无关）**：本文件多处引用的
  `scripts/m29_parity_census.ps1` / `m29_parity_log.ps1` / `m29_g1c_log.ps1` / `m29_g1c_census.ps1` /
  `m29_oracle_probe.ps1` / `m29_launcher_probe.ps1` / `m29_g1c_cards.ps1`（以及 M25 的
  `scripts/m25_*.ps1` 一族）**在仓库里并不存在**——`git ls-files scripts` 只有
  `verify_layout_parity.ps1` 一个文件，且 `.gitignore` 没有屏蔽 `scripts` ⇒ 这些脚本从未入库，
  只活在当时的取证机上。下一轮要复核数字须先补提交脚本，否则这些「实测读数」不可重放。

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
> **现状核实（2026-11-10）**
> - **有聚焦态、无焦点链**：`app/app.rs:2002`–`:2004` 有 `blur_focus_for_overlay_press` 与按 blur 触发的
>   表单校验（`run_form_validation`），但**无** `tab_index` / `next_focus` / 焦点序遍历（零命中）⇒ 净新增。
> - 快捷键体系已在基线内 ⇒ **Action 只做「把已有快捷键 + 回调聚成可复用声明」**，不新造按键派发器。
> - 无障碍全仓零命中（`accessib` / `a11y` / `role` / `VoiceOver`）⇒ 净新增。
>
> **本轮范围（2026-11-14）**：交付 **K1（焦点链）+ K2（模态焦点域）+ K3（声明式 Action）+ K4（无障碍数据面）+ 五处同步**；
> **判据 5（键盘可达性回归）本轮不做**（依赖 M37·W4 `test_driver` 脚本化按键门面，当前未实现）。⇒ M33 整体**未全闭**（判据 5 未完），继续留在本文件、不移归档。

- [x] **K1 焦点链**（2026-11-14 交付）：
  - 白名单 `component/widget/focus_util.rs::is_focusable_tag`（**写死清单**、含 `needs_generic_focus_ring`/`eats_tab_for_indent_tag`/`enter_activates_tag`/`space_activates_tag` 四谓词）；`focusable: false` 显式退出；
  - registry 级 `focused_id: Option<u64>` 中心指针（与既有逐件 `is_focused` 取并集、零回归）；`collect_focus_chain` 源树前序、排序键 `(tab-index>0 升序优先 · 其余树序)`，`enabled!=false`/非 hidden/非 visible=false 才入链；
  - `handle_key_event` 顶部拦截 Tab/Shift-Tab：Code/TextArea/RichEditor（吃 Tab 缩进）放行既有分支（零回归），否则消费 Tab 沿链 `advance_focus`；Enter/Space 命中 focused_id 且件可激活 ⇒ 合成一条 `Click`（键盘激活）；
  - 焦点可见样式走主题色 `theme.rs::focus_ring_color`（默认取强调色、不硬编码）；registry 渲染末尾 `render_focus_ring` 对**无自带焦点态**件画通用环，Input/TextArea/Select 等自绘焦点边的件跳过（避免双框）；
  - 门面 `global_api::focus_next()/focus_prev()/focused_widget_id()`；无头单测 8 项（链构建 / tab-index 覆盖 / 不可聚焦与 hidden/disabled 过滤 / Shift 逆序 / 文本件放行）。
- [x] **K2 模态焦点域**（2026-11-14 交付）：
  - `modal_stack: Vec<ModalFrame{ source_id, opener_focus, scope_ids }>`；`show_dialog/show_popup/show_drawer`（及 visible 跃变开合）push 记打开前 `focused_id`，hide/注销 pop **归还** opener_focus（若仍存活）并标脏；嵌套用栈天然逐层各压各弹；
  - **封闭**：`advance_focus` 时栈非空 ⇒ 链仅取栈顶 `scope_ids` 子序列循环 ⇒ Tab 出不去；
  - 浮层内部件钩子 `fn focusable_inner_ids(&self)->Vec<u64>`（默认空；Dialog/Drawer/FloatLayout 遍历 `content_children` 递归 override）；Esc→hide 既有链不动，归还挂在 hide 之后补 `pop_modal_and_restore`；无头单测 6 项（push/pop 捕获归还含嵌套顺序 / scope 封闭 / 钩子）。
- [x] **K3 声明式 Action**（2026-11-14 交付）：
  - `app/action.rs`：`ActionDef{ id, text, shortcut, handler, owner }` + 进程级 `ACTION_REGISTRY: Mutex<HashMap>`（register/get/warn-on-重复-保留先者）+ `normalize_shortcut`；
  - 构建期 pass `widget_factory::collect_action_definitions`（`transform_conditional_branches` 同级，从源树**摘除** `tag=="Action"` 节点、不建件）+ `apply_action_bindings` 三消费（Button/ToolButton/MenuItem 读 `action:` ⇒ 折叠同一 `@click` handler、文本缺省取 `ActionDef.text`、MenuItem 补 `shortcut` 行尾提示）；`register_view_with_box` 顶部登记 + 复用 `register_global_shortcut` 装 `shortcut→on-trigger`；无头单测 9 项（解析/摘除/去重诊断 / round-trip / 三消费同一 id→同一 handler + 同一 shortcut）。
- [x] **K4 无障碍最小集（只做数据面、不做平台桥接）**（2026-11-14 交付）：
  - `component/widget/a11y.rs::A11yNode{ role, name, enabled, visible, hidden_from_a11y, children }`；`widget_trait.rs::build_a11y_nodes` 遍历源树（`accessible-hidden==true` 连同子树**不进树**）；`default_a11y_role` 按 tag 映射 + `accessible-role` 覆盖；`name` 取 `accessible-name` 否则回退 `text`/`label`/`title`；disabled 件带 `enabled:false` 状态位、仍进树；
  - 门面 `global_api::query_accessibility_tree(view_id)->Vec<A11yNode>`；无头单测 6 项（结构 / 默认 role 映射 / name 优先级与回退 / accessible-hidden 整节点剔除 / disabled·hidden 保留状态位）；
  - **显式边界**：Windows UIA / macOS AX / Linux ATK 各是独立里程碑量级，本条**不含**。
- [x] **五处同步**（2026-11-14 交付）：③ catalog ⇒ `UNIVERSAL_ATTRS` 追加 `focusable`/`tab-index`/`accessible-name`/`accessible-role`/`accessible-hidden`/`action` + `guess_kind` 归类 + `RESERVED_TAGS` 追加 `Action`（门禁⑭消费点满足：focusable/tab-index/accessible-* 在 widget_trait 非测试码、action 在 widget_factory 消费）；④ 文档 ⇒ 新建 `focus_navigation.md`/`action.md`/`accessibility.md`、`SUMMARY.md` 索引、`button/label/dialog/drawer/popup/tab/table/list.md` 交叉引用；⑤ 演示页 ⇒ `ac/focus_accessibility`（四分区：Tab 走查 / 模态封闭归还嵌套 / Action 三消费 / 无障碍树读数）+ `launcher.ui` 入口。**①② 见下方偏差登记**（Action 非可视件）。

**验收判据**

1. ✅ **Tab 序**（K1）：`collect_focus_chain` 纯函数测钉住 8 件混合容器页面——Tab/Shift-Tab 序列与 `tab-index` 覆盖结果一致；不可聚焦件・hidden・disabled 不在链上；Code/TextArea 放行 Tab。
2. ✅ **模态封闭与归还**（K2）：`modal_stack` push/pop 单测钉住 Dialog 打开→焦点封闭于栈顶 `scope_ids`→关闭归还 opener_focus（嵌套两层各测一次、逐层各压各弹）；`focusable_inner_ids` 钩子测。
3. ✅ **Action 单定义三消费**（K3）：`collect_action_definitions` 解析/摘除/去重诊断测 + `ACTION_REGISTRY` round-trip + 三消费（Button/MenuItem/ToolButton）同一 `action:"save"` ⇒ **同一 handler + 同一快捷键**（合成 id 一致性）断言。
4. ✅ **A11y 树查询**（K4）：`build_a11y_nodes` 测钉住结构 / 可见名 / role 正确；`accessible-hidden` 件不进树（连同子树剔除）；disabled 件带状态位仍进树。
5. ⬜ **键盘可达性回归**：**本轮不做**——判据 5 依赖 `test_driver` 脚本化按键门面（M37·W4，当前未实现）⇒ 保持 `[ ]`、拆期；本轮以无头单测覆盖 K1-K4 核心行为，**不做全示例页脚本走查、不谎称取证**。
- [~] 实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`——**平台原生桥（UIA/AX/ATK）本轮显式不做**⇒ 仅无头数据面（`query_accessibility_tree`）为准，各端屏幕阅读器实机取证待有原生桥里程碑后补。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① K3 `Action` 非可视件，走 `RESERVED_TAGS` 保留标签 + 构建期折叠通道（同 `Menu`/`MenuItem` 先例）⇒ **无工厂臂、无 `LayoutType`**，与原文「K3 新 tag ⇒ ①②③④⑤ 全适用」作诚实偏差；② focus ring 走通用 registry 绘制（`render_focus_ring`），Input/TextArea/Select 等自绘焦点边界的件**保留原生焦点边、不叠加通用环**；③ a11y 走**源树遍历**投影（`build_a11y_nodes`），不引 Widget trait 运行时内省、**平台桥不做**；④ 判据 5 依赖 M37·W4 `test_driver` 未实现 ⇒ 阻塞登记、保持 `[ ]`、拆期；⑤ `ActionDef` 随进程存续（`ACTION_REGISTRY` 进程级），**未接入视图销毁自动反注册**（与原文“生命周期随视图注册/销毁成对”假设作偏差）。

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
> **现状核实（2026-11-10）**：`rich_text.rs` 头部注释明确「不依赖 emoji」；`elide` / `max-lines`
> 零命中（各件局部处理，口径不一）；无 `direction` / `rtl` / bidi；**无对外测量 API**，但内部已有
> `content_size_with_context`（`locate.rs:1722` 一带）⇒ 对外 API **必须复用它**，不新写第二套估算
> （那里的注释记载了"wrap_content 与未写属性混为一谈"的历史事故）。
>
> **本轮范围（2026-11-13）**：交付 **P1（字体回退链 + run 切段机制）+ P2（通用 elide/max-lines 六件）+ P4（`measure_text` 门面）**；
> **P3 RTL/bidi 本轮不做**（见其阻塞登记）。⇒ M35 整体**未全闭**（P3 未完），继续留在本文件、不移归档。

- [x] **P1 字体回退链 + 内联图标 run**（2026-11-13 交付）：`font-family: "PingFang SC, Noto Sans CJK SC, sans-serif"`
  逗号回退 + 系统字体枚举 + 把 emoji / 图标字体**按 run 切段**渲染（缺口来自 §2.3）。
  - 共享解析 `huiyu-gui-common/src/util/font_util.rs::family_chain`：按 `,` 切分、`trim`、去空、识别 `generic`（`sans-serif|serif|monospace`）；
  - 三后端 `family_for` 改**逗号回退链**（`tiny_skia_render.rs` / `wgpu_render.rs`（新增等价入口并在 `draw_text`/`measure_text_width` 用它取代裸 `Family::Name`）/ `vello_cpu_render.rs`）：沿链取第一个在 `known_families` 命中的族 → `Family::Name(hit)`，全链未命中落 `family_fallback`；
  - **run 切段机制**：不再把缺字形强制折叠到单一替身族，交由 cosmic-text `FontFallbackIter` 逐 codepoint 跨 face 回退（emoji/图标即靠此切段）；护栏 = 回退链解析不引入禁用逐字形 fallback 的写法；
  - **不新增字体二进制**、不改 `build.rs` 内嵌清单（对齐 M12「Web 字体外置」）。彩色 emoji 落地依赖各端系统 emoji face 是否在 `FontSystem` 内，机制保证「缺字体不 panic、有则正常渲染」。
- [x] **P2 通用省略号与行数**（2026-11-13 交付）：`elide: start|middle|end` + `max-lines: n`，**统一**到 Label / Text / Button / Tab 页签 / Table 单元格 / List 行。
  - 共享工具 `huiyu-gui-core/src/component/widget/text_overflow.rs`：`Elide` 枚举 + `from_str`、`wrap_and_elide`（`render.get_text_width` 真实测量、逐字软换行与 `render_multiline` 同源、`max_lines` 截断、末行按 `mode` 加 `…`）；
  - 六件接线（`String elide` + `usize max_lines` 字段）：Label（`set_bound_attr` 自动认 + `render_singleline`/`render_multiline` 改调）、Button（derive + 截断站点分流）、Tab（`display_title` + set_attr 手动臂 + 三处标题绘制）、Table（`fit_text` start/middle 走 `wrap_and_elide`、end 保留既有）、List（`elide_row_text` + `render_label_at`）；Table/List 工厂读在 `widget_trait.rs`；
  - catalog ③：`UNIVERSAL_ATTRS` 追加 `"elide"`/`"max-lines"`、`guess_kind` 归 Enum/Number；⑭ 消费点：`locate.rs::calculate_content_size_with_context` Label 分支真读 `elide`（单行 + `max-width` 钳宽）与 `max-lines`（截断估算行数→盒高），渲染侧与盒高同源。
- [ ] **P3 RTL/bidi**：**本轮不做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：段落级镜像 + 文本 bidi 与「**零 C/FFI**」现状正面冲突（完整 Unicode bidi 须引 rustybinder/harfbuzz 量级依赖），须单独拍板另立条目；
  - **环境阻塞**：本机仅 **Windows**，判据 4「hit-test 与滚动边界正确」需 RTL 页面走查 + 四端取证**无法进行** ⇒ 不得在未取证下谎称支持；
  - 因此 `direction` 属性**本轮不进 `UNIVERSAL_ATTRS`**（避免登记无人消费的属性、触发⑭门禁）。
- [x] **P4 对外测量 API**（2026-11-13 交付）：`global_api::measure_text(text, style, max_width) -> (w, h)` + `MeasureStyle`。
  - 构造合成 `Component{tag:"Label", attributes:{text, font-size, multiline, line-height, width:max_width}}`，`w`/`h` 走 `content_size_with_context` **同一启发式出口**（不新写第二套估算），故判据 3「measure_text 高 == 布局实际高」天然同源成立；
  - 诚实边界：这是**布局侧估算**、非渲染侧真实 shaping，折行数与真机可差 ±1 行 ⇒ 面向 `wrap_content` 调试与自绘预排，**不承诺与光栅像素逐位相等**（已在 `global_api` 顶注 + `label.md`「文本测量」小节标注）。
- [ ] **五处同步**：①② 工厂臂/LayoutType ⇒ P1/P2/P4 **不新增 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `UNIVERSAL_ATTRS` + `guess_kind` 已同步（`elide`/`max-lines`）；④ 文档 ⇒ `label.md`（elide/max-lines/measure_text/逗号回退）+ `button.md`/`tab.md`/`table.md`/`list.md`（elide/max-lines 属性行）；⑤ 演示页 ⇒ `ac/text_overflow`（elide 三档 × max-lines + run 切段 + measure_text 读数）+ `launcher.ui` 入口。**P3 的五处同步随 P3 本体一并推迟**（本轮不做）。

**验收判据**

1. ✅ 回退链金标（P1）：`family_chain` 单测（单族 / 多逗号 / 含空白 / 含 generic / 全空串）+ 三后端可测的纯函数分支（链中首个存在的族被选中、全缺落 `family_fallback` 不 panic）已交付；
   **wasm 端**：`family_for` 逗号回退链在三后端口径一致（本轮改造点），「库为空」诊断靠既有 `load_msyh_font` 注入路径、**不新增字体二进制** ⇒ `no default font found` 预防保持。
2. ✅ `elide` 三档 × `max-lines` 组合（P2）：`wrap_and_elide` 单测覆盖固定宽度下行数与末行省略号位置（含中英混排、含 CJK 标点不误断、`max_lines=0` 不限、宽度足以容纳全行时不加省略号），`cap==Some(1)` 与 `Middle` 预算边界均已钉死。
3. ✅ **测量一致性**（P4）：`measure_text` **复用** `content_size_with_context` 同一启发式出口，判据「measure_text 高 == 布局实际高」天然同源成立；`measure_text_tests` + 演示页 `measure_text_reads_are_sane_for_page_sample` 覆盖窄容器折更多行更高、`max_lines` 截断。
4. ⬜ RTL（P3）：**本轮不做**——镜像后 hit-test 与滚动边界正确无法在 Windows-only 无 RTL 页面下取证 ⇒ 保持 `[ ]`、拆期见 P3 条目；`direction` 不进 `UNIVERSAL_ATTRS`。
- [~] 实机：emoji / 图标字体在四端（含 M12 的 wasm 字体外置通道）落地对照截图；RTL 页面走查 —— **本机 Windows-only 无法四端取证**，run 切段机制以「缺字体不 panic、有则回退」的无头/代码审查为准，落地截图待有各端实机时补。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① P1 **不捆绑 emoji / 图标字体二进制**、不改 `build.rs` 内嵌清单（对齐 M12「Web 字体外置」）——彩色 emoji 落地依赖各端系统 face 是否在 `FontSystem` 内，机制只保证逐 codepoint 回退不 panic；② **per-Label `font-family` 不被渲染消费**（`label.rs` render 恒用 `theme.font_family`），故逗号回退链作用于**主题级** font_family，文档 / 演示不以单条 `font-family` 误导；③ `measure_text` 走**布局侧启发式估算**（CJK≈1em、其余≈0.75em），与渲染侧真实 shaping 可差 ±1 行，**不承诺与光栅像素逐位相等**。

**边界与不做**：不做完整 Unicode bidi 算法与连字 shaping（需引入 rustybinder / harfbuzz 量级依赖，
与「零 C/FFI」冲突，须单独拍板另立条目）；不做富文本编辑能力增强；不做字形缓存重构（M12 已收口）。

---

## M36 · 应用级能力补齐（P3）——进行中（N1/N2/N4 已交付，N3 阻塞待排期）

> **触发来源**：Qt `Translations` / `Qt Settings` / `SystemTrayIcon` / 命令行与单实例（盘点 P3 档）。
> **一句话目标**：i18n + 设置持久化 + 系统托盘与 OS 通知 + 命令行参数与单实例。
> **优先级依据**：P3 —— 都是"发布才需要"的能力，不阻塞开发期体验；但 N1（i18n）与 M25 函数白名单
> 有耦合，**改动面小可搭车**。
>
> **现状核实（2026-11-10）**：i18n / `tr` 零命中；Settings 持久化零命中；托盘零命中；
> **注意** `documents/notification.md` 是**应用内**通知组件，与系统通知不是一回事；
> `std::env::args` / 单实例锁零命中。**已有**文件对话框 / USB / 相机 / 麦克风 / 网络
> （M17 / M13 / M6 / M14 交付）⇒ 本条不碰这些。
>
> **本轮范围（2026-11-13）**：交付 **N1（i18n）+ N2（Settings）+ N4（argv 与单实例）**；**N3 本轮不写代码**（见其阻塞登记）。
> ⇒ M36 整体**未全闭**（N3 未完），继续留在本文件、不移归档。

- [x] **N1 i18n**（2026-11-13 交付）：Qt 风「源串即 key」。
  - 数据层 `huiyu-gui-common/src/i18n.rs`：进程级 catalog 表 + 回退链（`CURRENT` 精确 → 去区域主语言 → `FALLBACK` → **源串本身**），纯 std、零依赖；
  - 求值接线 `interp.rs`：函数白名单增 `tr`（arity 1）/`tr_fmt`（arity ≥ 2、可变长实参）两臂；
  - 门面 `global_api`：`tr` / `tr_fmt` / `load_locale`（经 `asset::global_provider` 读 `assets/locales/{lang}.toml`、手写极简 flat-TOML 解析）/ `set_locale`（**全视图 `apply_attr_bindings` 重放、不重建**）/ `locale` / `available_locales`；
  - 设计器 `huiyu-gui-designer/src/i18n_extract.rs`：抽 `.ui` 的 text/label/placeholder 字面量、去重清单；
  - 演示页 `ac/i18n`（中英切换 + 静态/动态 `tr` + Rust 侧 `tr_fmt`）+ `locales/{zh,en}.toml` + `launcher.ui` 入口；文档 `documents/i18n.md`。
- [x] **N2 Settings 持久化**（2026-11-13 交付）：
  - 数据层 `huiyu-gui-common/src/settings.rs`：进程级 typed 键值表 + **原子写**（先 `<name>.toml.tmp` 再 `fs::rename`）+ **节流**（`set` 只标脏、`maybe_flush` 距上次 ≥ 800ms 才落、`flush` 强制）；配置目录口径 Win `%APPDATA%` / mac `~/Library/Application Support` / Linux `$XDG_CONFIG_HOME|~/.config`；
  - 门面 `global_api::settings_*`（`init/get/set/remove/flush/persistent/keys`，**cfg 门控**：仅桌面落文件、Web/Android/iOS 内存降级）；
  - 演示页 `ac/settings`（计数 `I64` + 文本 `String` 双向绑定、重启读回、持久性口径如实显示、并展示 `app_args()`）；文档 `documents/settings.md`。
- [ ] **N3 系统托盘 + OS 级通知**：**本轮未做（阻塞登记 + 拆期，保持 `[ ]`）**。
  - **依赖铁律冲突**：托盘与 OS 通知均须**平台原生 API**（Win `Shell_NotifyIcon`/Toast、mac `NSStatusItem`/`UNUserNotificationCenter`、Android `NotificationManager` via JNI、web `Notification` 需用户授权），与「**零 C/FFI**」铁律正面冲突，须单独拍板（同「完整 Unicode shaping」那类需引入原生桥的前置）；
  - **环境阻塞**：本机仅 **Windows**，mac / Android / web 三端**无法取证** ⇒ 判据 3「四端各自可用/降级/不适用三态结论 + 各有取证」本轮**无法满足**，不得在未取证下谎称支持；
  - **拆为独立子里程碑**（后续拍板 + 具备各端实机后逐子推进）：N3-a 桌面托盘（Win 先行取证）、N3-b Win Toast 通知、N3-c mac 托盘 + 通知、N3-d Android 通知渠道（含权限流程）、N3-e web 通知（用户授权）。
- [x] **N4 argv 与单实例**（2026-11-13 交付）：
  - argv `huiyu-gui-core/src/app/argv.rs`：`pre_parse` 把命令行归成框架保留位（`--hy-*`，一期仅识别不赋义）与应用可读表（`--` 之后原样透传、`argv[0]` 跳过）；门面 `app_args` / `framework_args`；
  - 单实例 `app/single_instance.rs`：按 `app_id` FNV-1a 派生 loopback TCP 端口 `TcpListener::bind`（无锁文件、**天然自愈**）；首实例 accept 线程收次实例 argv（长度前缀分帧）→ 记观测位 `last_secondary_args` + 投 `UserEvent::SecondaryArgs`；次实例转发后 `process::exit(0)`；desktop handler 据事件**尽力显窗**（`set_minimized(false)`+`set_visible(true)`），系统级前台置前**降级不做**；
  - 接线 `app_main!` 的 `desktop_main()`：`Application::new()` 前置 `pre_parse` + `acquire_or_forward`，`platform_desktop::run()` 内 `event_loop_proxy` 就绪后 `start_server`；`UserEvent::SecondaryArgs` 变体无条件定义、四端 handler 各接线（android/ios/web 兜底忽略）；
  - 文档 `documents/app-args.md`；argv 展示挂 `ac/settings`。
- [x] **五处同步**（2026-11-13）：①② 工厂臂/LayoutType ⇒ N1/N2/N4 **不新增可视化 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `tr`/`tr_fmt` 是**表达式函数**（非属性）⇒ 不改 `ATTRS/UNIVERSAL_ATTRS`；④ 文档 ⇒ 新建 `i18n.md`/`settings.md`/`app-args.md`、`SUMMARY.md` 索引、`binding_expression.md` 白名单补两项、`application.md` 交叉引用；⑤ 演示页 ⇒ `ac/i18n`、`ac/settings`（含 `app_args()`）。**N3 的五处同步随 N3 本体一并推迟**（本轮不做）。

**验收判据**

1. ✅ i18n（N1）：无头 `set_locale` 全视图重放测（注册含 `text:{{tr("确定")}}` 的视图，`register_catalog("en",…)` 后 `set_locale("en")` 断言属性变 "OK"、**不重建**）；缺失 key 回退源串测（绝不出空文本）；
   wasm 体积：偏差登记 —— `.toml` 不入编译期内嵌表（`build.rs` `is_embeddable` 只内嵌字体/图片），故 Web/Android `load_locale` 返 `false`、须应用 baked catalog 回退，locale 文本增量按 KB 计。
2. ✅ Settings（N2）：原子写 round-trip 测（先写 `.tmp` 再 `rename`、无残留）+ 「kill 中途仍可解析」判据 + typed get/set 归一四型 + 节流位 `maybe_flush` 门控测；键类型往返一致。
3. ⬜ 托盘 / 通知（N3）：**本轮未做**——依赖铁律冲突（零 C-FFI）+ 环境阻塞（本机仅 Windows），四端「可用/降级/不适用」取证无法进行 ⇒ 保持 `[ ]`、拆期见 N3 条目。
4. ✅ 单实例（N4）：`try_acquire` 空闲端口判 Primary、被占判 Secondary（并转发）测；`forward_argv`+`handle_conn` 长度前缀分帧无损 round-trip 测；drop 首实例后端口可再 `acquire`（**自愈**、无残留锁文件）测；argv `pre_parse` 归类（`--hy-*`/`--` 透传/其余入 `app_args`）测。
- [~] 实机：托盘菜单与 OS 通知（N3）——**本轮未做**（N3 阻塞未开工）；N1/N2/N4 的桌面实机走查待一次 GUI 会话补（无头门禁已覆盖核心行为）。

**偏差登记（相对原文，写入对应文档、不谎报为遵循原文）**：① `tr_fmt` 采可变长实参（表达式子文法无数组字面量 `[...]`）；② i18n/Settings `.toml` 手写极简 flat 子集、不引 `toml`/`serde`；③ Settings 仅桌面落盘、Web/Android/iOS 内存降级不跨会话持久；④ 单实例用 loopback TCP 锁、「激活已有窗口」系统级前台置前降级不做、argv/单实例 Web/Android/iOS 不适用；⑤ 语言切换只更新经 `{{tr(...)}}` 绑定文本、静态字面量不自动翻译。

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
> **现状核实**：`hidden` 已是**唯一**的样件门（`is_hidden_component`，级联整棵子树）且属布局类属性
> （`is_layout_attr`）⇒ 天然享受「布局绑定 → `eval_binding_expr` 重解析 → 整树重建」的反应式全链路；
> M25 已收敛出**单一求值出口** `eval_binding_expr` → `interp::eval`。故本条只需在构建期把条件链
> **折叠成 `hidden` 表达式**，下游零改动。
>
> **与 M27 `Loader` 的区别（并列登记、勿合并）**：M39 是**兄弟互斥分支折叠到 `hidden`**（构建期语法糖、
> 复用运行期显隐通道、无生命周期）；M27 是**子树运行期装载 / 卸载**（净新增 parse/建件/反向销毁与泄漏判据）。
> 二者复用同一求值出口 `eval_binding_expr` 但语义正交。

- [x] **B1 折叠 pass**（`widget_factory.rs`）：`transform_conditional_branches` 递归遍历每个 children 列表，
  把**连续**指令兄弟游程切成一条链，逐支合成 `hidden: {{表达式}}`（分支 k = `(C0)||…||(C_{k-1})||!(Ck)`、
  `else` = `(C0)||…`）；纯文本合成、**不预判真假**（故建窗时无需模型初值）。链首非 `if`、`else` 后再生分支、
  重复 `else`、值不可识别 ⇒ 各出 `warn` 诊断并保守处理（当普通件渲染 / 强制永隐 / 视为恒不成立），绝不 panic。
- [x] **B2 catalog 登记**：`UNIVERSAL_ATTRS` 追加 `"if"`/`"else-if"`/`"else"`（由条件 pass 泛化消费、
  不建工厂臂、不下发给组件，与 `stop-propagation`/`layer-dock` 同族）；`guess_kind` 把 `if`/`else-if` 归 `AttrKind::Bool`。
- [x] **B3 唯一接线点**：`register_view_with_box` 顶部（`build_widgets_recursive` 登记绑定与 `ViewInfo::new`
  存源树**之前**）调用一次折叠 pass ⇒ 后续 locate/resize/`update_region` 克隆的已是折叠树，无需重复跑。
- [x] **B4 Repeater 行作用域**（Phase 1）：`repeater.rs::bake_attr_value` 对 `key=="hidden"` 的 `Expression`
  调 `bake_hidden_expression`（`ast_of`+`fields_of`+按行 `resolve_token`+`eval`，**整条字段可解才烘**成字面串、
  否则保留 `Expression` 交视图兜底）；`gather_fields_node` 把 `hidden` 表达式引用的行字段计入变更签名，
  防 `already_built` 快路径跳过重烘。
- [x] **B5 演示页**（五处同步之 ⑤）：`huiyu-gui-example` 的 `ac/conditional_branch`（`.ui` + `.rs` +
  `view/mod.rs` 注册 + `launcher.ui` 卡片入口），五分区覆盖三分支互斥 / 无 else 全隐 / Repeater 行作用域 /
  容器内嵌套 if-else / `&&` 短路与除零失败容错。
- [x] **B6 文档**（五处同步之 ④）：新建 `documents/conditional_branch.md`；`SUMMARY.md` 索引、
  `binding_expression.md`（§5 hidden 注 + §11 两项覆盖标注 + §12 取样说明 + 相关）、`container.md`
  （hidden FAQ 交叉引用）、根 `ReadMe.md`（§2.2 索引行 + §5.2.1 新小节 + §12 摘要）全部同步。

**验收判据**

1. `transform_conditional_branches` 单测：三分支互斥（恰一支未强制 hidden）、断链（无指令兄弟分隔成两条独立链）、
   孤立 `else-if`/`else` 无前导 `if` ⇒ 不隐藏出诊断、首个 `else-if` 命中 ⇒ 其后 `else` 也 hidden、
   求值失败视为不命中、同树跑两遍**幂等**。
2. Repeater 行作用域测：各行按自身行字段独立显隐；表达式含视图字段（整条不可解）⇒ 保留 `Expression` 兜底。
3. **catalog 门禁⑭** `every_universal_attr_has_a_consumption_point`：`if`/`else-if`/`else` 均有消费点（pass 即消费者）绿。
4. **设计器无损往返** `d3_full_flow_roundtrip_is_lossless`：取样清单已含 `conditional_branch.ui`，parse→serialize **diff-free**。
5. **反应式 parity 不破坏**：折叠出的 `hidden` 走既有布局脏门；`HYGUI_REPLAY_STRICT` 与最小重放**终值一致**
   （`strict_replay_stage_matches_min_replay_end_state` 仍绿）。
6. 演示页注册测 `conditional_branch_view_is_registered_and_layout_root`：三指令关键字 / 表达式 / 9 回调齐备、根非 Window。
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
> **现状核实（2026-11-14，六条不读必做重复或撞名）**
> - 旧机制是工厂 `build_widgets_for_view_sync` 里**十几对** `get_all_*` + `restore_*`，每加一个有状态组件就要去
>   工厂加一对，**漏加即丢态**——本次报的 active-group 就是这么漏的。
> - **覆盖面漂移是结构性的**：每对手写对各自维护一份「下钻哪几种容器」的白名单。`get_all_stacked_selections`
>   只扫顶层 `widgets` ⇒ 嵌在 Splitter 面板 / ScrollView 里的静态 DSL Tab 选中页**必丢**（本批已删除该对）。
> - **认领判据只有一条**：`BindableWidget` 宏的类型白名单（`huiyu-gui-macros/src/lib.rs`，只认
>   `f32/f64/bool/String/Color/ColorStyle/Option<这些>/各整数`，其余 `_ => continue`）⇒ `Vec` / `HashSet` / `Cell` /
>   元组**压根没有绑定通道**，这些才是必须搬的「硬缺口」；已有通道的属性归模型所有，**搬了就是用重建前的旧值
>   盖掉模型刚推下来的新值**（即本机制唯一能自己引入的回归）。
> - `clear()` 不清 `focused_id` ⇒ Input 不搬焦点会出现「注册表认为有焦点、控件自报无焦点」的错位（光标看不见、
>   按键无处可去）。
> - widget id 跨重建稳定（`select_states` / `scroll_offsets` 一直按 id 回注即证）⇒ `bound_attrs` 用**重建前**那张
>   `attr_bindings` 折出即可。
> - **撞名核实**：`Video` 已有**同名不同签**的 inherent 方法 `snapshot_runtime_state` /
>   `restore_runtime_state(&VideoRuntimeState)`（非 trait 方法，走 `get_all_video_states` / `restore_video_states` 专属
>   通道，要重载引擎 + seek 续播）⇒ trait 钩子取名 `runtime_state_snapshot`（与 inherent 那位词序错开）；`Video`
>   那对本批**不动**，收敛登记在 R3。

- [x] **R1 三钩子 + 一条通用递归**（2026-11-15 交付）：`Widget::child_widget_entries` /
  `runtime_state_snapshot(&[String]) -> Option<RuntimeState>` / `restore_runtime_state(RuntimeState)`（全有默认实现 ⇒
  零回归）；`RuntimeState = Box<dyn Any + Send + Sync>` 绕开类型白名单；`WidgetRegistry::collect_runtime_states` 深度
  优先抓取（按 id 下发各自 `bound_attrs`）、`apply_runtime_states` 回注（顶层未命中走**同一条**递归 `find_widget_deep`，
  「抓得到却放不回去」在结构上不可能），回注后统一标脏。工厂只两处接线：重建前 `collect`、末尾 `apply`（时机：在
  绑定重放 / 数据回填 / `restore_data_tab_pages` / Splitter 边界**之后**）。
- [x] **R1a 七个组件接入**：`Splitter`（`collapsed` + `collapse_saved`）、`Collapse`（各项 `is_expanded`）、
  `DatePicker`（选值 + 浏览年月 + `display_text`）、`Table`（排序 / 分组列 / 选中 / 勾选 / 折叠组 / 树展开，**按 key
  寻址**、下标不入库）、`TabControl`（选中页 + 分屏 pane 选中页，**删除** `get_all_stacked_selections` 对）、`Input`
  （光标 / 选区 / 横向偏移 / 焦点 / 获焦文本快照 / IME 预编辑 / 密文显隐）、`Button`（`is_clicked`）。
- [x] **R1b 六个容器覆写 `child_widget_entries`**：`Splitter` / `TabControl` / `ScrollView` / `Dialog` / `Drawer` /
  `FloatLayout`（均直接转发 `inner_widget_entries`）。
- [x] **R1c 文档**：`ReadMe.md` §11.10「运行期态自述钩子」（三钩子签名 / 认领铁律 / 已接入清单 / 仍走手写对的例外
  及理由 / 回注顺序约束 / 扩展四步）。
- [ ] **R2 同类缺口待迁**：`TextArea`（`cursor` / `selection_start|end` / `cursor_visible`）、`Code`（`cursor_line` /
  `cursor_col`）、`RichEditor`（同族）—— 现均未覆写钩子，改造前后都不搬。迁前须逐件核实**是否真有绑定通道**
  （`usize` 在宏白名单内，`pub cursor: usize` 可能被生成了 `set_attr("cursor")` 臂 ⇒ 有通道者按铁律**不认领**）。
- [ ] **R3 手写对收敛评估**：`active-group`（跨件组态，记 `(group, active-value)` 而非 widget id，逐件自述会在同组
  成员间互相清零）与 Tab 数据驱动页（载荷是 `Vec<TabDynamicPage>` 且必须**先于**选中索引回注）**定案不迁**；
  `Video` 的同名 inherent 对、Tree / Select / SpeedDial / 滚动偏移 / Splitter 比例五对是否迁，待有实际痛点再评估
  （现都工作正常，为统一而统一只会新增回归面）。

**验收判据**

1. ✅ 注册表层三条契约单测（`widget_trait.rs` 的 `StateProbe` 探针，刻意不借真实容器）：子件**不进主注册表**也必须
   被抓到且按各自 `bound_attrs` 下发 / 回注能沿递归放回并标脏 / 未知 id 与外来载荷静默忽略不 panic。
2. ✅ 七件各有 roundtrip 单测，含负例：「绑定在场则不认领」（Table `sort-column`、Input `text`/`show-password`）、
   「条数变少不越界」（Collapse truncate、Tab 页数缩减、Splitter 面板增删）、「同 key 塌到首行」（Table）、
   「全初值不交载荷」（各件 `is_idle`）。
3. ✅ `cargo test -p huiyu-gui-core --all-features --lib` 全绿（872 passed / 7 ignored）+ `cargo test -p huiyu-gui-example`
   全绿（83）+ `cargo build -p huiyu-gui-example -p huiyu-gui-designer`。
4. ✅ **无第二份口径**：抓取与回注共用同一条递归；`get_all_stacked_selections` 全仓只剩注释里的历史指称。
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
> **现状核实（2026-11-15，四条决定方案形状）**
> - 三态编码本就为「绝不静默丢数据」而设计：`View::dirty_fields()` 的 trait 文档自陈「若空切片即
>   代表跳过整轮，等于让每一个既有页面在第一次点击后 List/Table 不再更新，那属静默回归」，默认
>   实现因此返回 `None`；而 `#[view_impl]` 宏却无条件 `Some(&self.dirty_fields)`（原 `macros/lib.rs:1677`），
>   把这条底线从默认结局又塞了回来（与 `view.rs` 作者自陈直接冲突）。
> - `Some(&[])` = 参与且无脏字段 ⇒ `plan_view_sync` 折成 `Skip`（`callback_pump.rs:517`）；脏集只能靠
>   `mark_dirty` 或 `set_field`（widget→model 回写）填充。
> - **本仓零调用**：`self\.mark_dirty(` 在 example / designer 两个业务 crate 里 0 命中 ⇒ 每一个宏视图
>   都正落在「恒 `Some(空)` ⇒ Skip」里。本仓的分页演示是靠 `on_paged_change` 里显式
>   `global_api::request_data_sync(view_id)` 绕过去的，其注释还停在「点击收尾已有一次回灌」的旧口径。
> - 标量属性不受影响：① 段 `apply_attr_bindings_min` 按字段值快照自动最小重放，无需业务登记
>   ——这正是「高亮会动、行不变」只发生在集合类字段上的原因（也解释了为何本缺陷能长期隐身）。

- [x] **T1 惰性 opt-in 开关**：`#[view]` 生成的结构体追加 `#[doc(hidden)] pub throttle_enabled: bool`
  （`Default` 恒 `false`；与 `dirty_fields` 同列保留名，用户源码撞名给定向 `compile_error!`）；
  `#[view_impl]` 生成的 `dirty_fields()` 改为开关为真才交出脏集，否则 `None`。开关一旦打开即**粘住**
  （`clear_dirty` 不回退），避免视图自己声明的节流语义时灵时不灵。
- [x] **T2 开关只由「标到集合类字段」打开**：宏按 `binding_fields` 里 `Vec<T>` 型字段折出集合名单并
  生成 `__hyui_is_collection_field(name)`，`mark_dirty` 命中名单才置真。判据与下面各绑定臂用的同一句
  `Vec` 识别完全一致，**不另建第二套**；标到名单外（打错字段名 / 纯标量）⇒ 不打开，失败面仍是
  「多回灌」而不是「静默丢数据」（与框架对「未知」的一贯态度同向）。`set_field` 只登记字段名、
  **不**打开开关——回写按定义只服务标量双向绑定（`Vec<T>` 字段的 set 臂是空块），否则用户敲一次
  输入框就把整个从未登记过的视图拖进静默 Skip。
- [x] **T3 文档四处同步**：`ui/view.rs` trait 文档（M42 修订段 + `clear_dirty` 粘住口径）；
  `sync_view_data_for` / `view_dirty_fields` 工厂侧口径；`ReadMe.md` §5.2 / §6.7 表 / §6.12.4 三档表与其下
  整段；`documents/widget_factory.md` §8 分档与「何时需要 `request_data_sync`」；
  `documents/binding_expression.md` §10 要点。
- [x] **T4 单测**（`huiyu-gui-example` · `all_components.rs`）：`collection_throttle_is_lazy_opt_in` 四段
  （默认 `None` / 标量标脏与回写不打开 / 标 `paged_data` 后交出脏集 / 清脏后仍 `Some(空)`）+ 空集合
  名单分支的 `view_without_vec_fields_never_opts_in`。判据只能钉在**宏生成物**上——core 侧单测只看
  得到手写 `impl View` 替身，测不到真正的默认结局。

**验收判据**

1. ✅ 未 `mark_dirty` 过的宏视图 `dirty_fields() == None` ⇒ 走 `SyncPlan::Full`，逐字等同 M25·B4 之前；
   「回调里改 `Vec<行>` 不登记」重新会自动上屏（本次报障的正面判据，`collection_throttle_is_lazy_opt_in` ①②）。
2. ✅ 显式标过集合字段的视图行为不变：`Some(fields)` ⇒ `Only`，清脏后 `Some(&[])` ⇒ `Skip`（同测 ③④）——
   已按节流口径写过代码的视图不被本次改动掀翻。
3. ✅ 框架侧零改动、零新增成本：`plan_view_sync` 三档表与 `sync_view_data_inner` 过滤逻辑一字未动，
   `dirty_fields()` 只多读一个 `bool`；`cargo test -p huiyu-gui-core --all-features --lib` 872 passed / 7 ignored、
   `cargo test -p huiyu-gui-example --lib` 85 passed、`cargo build -p huiyu-gui-example -p huiyu-gui-designer` 全绿。
4. ✅ 回归保险照旧可用：`HYGUI_SYNC_STRICT=1` 仍把低频档一律折成全量（对照面不变）。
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

## M43 · Dropdown 下拉菜单（P2）——待开工

> **触发来源**：用户诉求（2026-11-16「仿照 Element UI Dropdown 新增独立下拉菜单组件」）。
> **一句话目标**：新增 `Dropdown` 组件——一个触发元素（按钮或任意子件）+ 一个浮层菜单面板，
> 菜单项点击后派发 `@command` 事件并携带该项的 `command` 标识值，供业务侧按值分发动作。
> **优先级依据**：定 **P2** —— 现有 `Select` / `ContextMenu` / `SpeedDial` 各自覆盖了「数据绑定选择」/
> 「右键浮层菜单」/「FAB 快捷组」场景，但缺少一个**通用的「触发器 + 命令菜单」**组件：
> 业务侧想让一个按钮点击后弹出「操作列表」并拿到被点击项的 command 值，目前只能借 ContextMenu
> 绕路（需声明在 Window 根部 + 手动坐标传递），不如 Dropdown 直接内嵌来得自然。
>
> **与现有组件的边界（不读必做重复）**
> - **vs Select**：Select 是「选中一项 → 回写值 → 主体显示选中项」，有 `options` 数据绑定与
>   `@change` 值回灌；Dropdown 是「点一项 → 派发 command 标识」，**不回写任何值到主体**，
>   主体永远是触发器本身的外观（按钮/文字/任意图标）。
> - **vs ContextMenu**：ContextMenu 由 `@contextmenu` 右键事件触发、声明在 Window 根部、
>   支持级联子菜单；Dropdown 由**左键 click / hover** 触发、**声明在触发器旁边**（就地 Overlay），
>   不做级联（M43 一期）。
> - **vs SpeedDial**：SpeedDial 是 FAB 常驻浮层 + 子项展开；Dropdown 是按需弹出、不常驻。
> - **vs MenuBar**：MenuBar 是顶部水平菜单条；Dropdown 是单点触发。
>
> **现状核实（2026-11-16，五条不读必做重复或撞名）**
> - 全仓无 `Dropdown` tag（零命中）⇒ 净新增。
> - Overlay 注册/注销模式已有三处成熟实现：`Select::create_overlay_entry`、
>   `ContextMenu`（常驻 Overlay）、`SpeedDial`（常驻 Overlay + 显隐跃变注册）。
>   Dropdown 走 **Select 同款的按需注册路径**（展开时注册、收起时注销），不另起新通道。
> - `ContextMenuItem` 数据结构（`label` / `icon` / `shortcut` / `enabled` / `submenu`）
>   已被 ContextMenu 与 SpeedDial 复用；Dropdown 的菜单项**直接复用 `ContextMenuItem`**
>   （与 SpeedDial 复用同一数据项模式一致），不新造 `DropdownItem`。
> - `MenuItemType` 四变体（`Normal` / `Checkbox` / `Radio` / `Separator`）已具备；
>   Dropdown 一期只消费 `Normal` + `Separator` + `disabled` 态，`Checkbox` / `Radio` 留待后续按需接入。
> - 触发器外观：一期用**内建 Button 样式**（与 `Button` 组件同款主题色 + 箭头图标），
>   不做「任意子件触发器」插槽（那是 M44+ 的事，需要 `default` slot 机制支撑）。

- [ ] **D1 DSL 与 catalog 登记**：新 tag `Dropdown` + 子节点 `DropdownItem`（别名 `dropdown-item`）；
  `Dropdown` 属性：`trigger`（触发方式 `click` / `hover`）、`placement`（弹出方位
  `bottom` / `bottom-start` / `bottom-end` / `top` / `top-start` / `top-end`）、
  `hide-on-click`（点击菜单项后是否自动收起，默认 `true`）、`split`（是否为分割按钮模式，
  默认 `false`）、`disabled`（整体禁用）、`size`（`large` / `default` / `small`）、
  `icon`（触发按钮图标字形）、`label`（触发按钮文本）、`@command`（菜单项点击回调，
  `event.value` = 被点击项的 `command` 值）。
  `DropdownItem` 属性：`label` / `command` / `icon` / `disabled` / `divided`（该项下方是否画分割线）。
  catalog `pair("Dropdown", &[..])` 字母序登记 + `DropdownItem` 进 `RESERVED_TAGS` 子节点门禁。
- [ ] **D2 组件结构体与工厂臂**：`component/widget/dropdown.rs` 新建；`#[derive(BindableWidget)]`
  `pub struct Dropdown` 含 `trigger_mode` / `placement` / `hide_on_click` / `split` / `is_disabled` /
  `size` / `icon` / `label` / `items: Vec<ContextMenuItem>` / `is_expanded` / `is_hovered` /
  `scroll_offset`（ScrollView 内嵌时面板 y 折算，同 Select 模式）。
  `widget_factory.rs` 新增 `"Dropdown"` 工厂臂 + `collect_dropdown_items` 递归摘子节点为
  `ContextMenuItem` 数据项（仿 SpeedDial 的 `collect_speed_dial_items` 模式）。
- [ ] **D3 主体渲染与触发交互**：
  - **普通模式**：渲染一个按钮外观（背景色 + 文本 + 右侧下拉箭头 `▼`），hover 变色、pressed 下沉色，
    与 `Button` 组件视觉一致（共享主题字段 `button_bg_normal` / `button_bg_hover` / `button_fg`）。
  - **分割按钮模式（`split: true`）**：左侧为主按钮区域（点击触发 `@click`，不展开菜单）、
    右侧为窄箭头区域（点击/悬停展开菜单），中间画一条竖线分隔。
  - 触发逻辑：`trigger: "click"` ⇒ 点击主体切换 `is_expanded`；`trigger: "hover"` ⇒ 鼠标进入主体
    展开、离开主体且离开面板区域时收起（防抖 150ms，与 ContextMenu 子面板展开防抖同参数）。
- [ ] **D4 菜单面板 Overlay 渲染**：展开时调 `create_overlay_entry` 注册 Overlay（仿 Select 同款
  按需注册/注销路径）：
  - 面板定位：按 `placement` 计算锚点矩形（主体正下方 / 正上方，start/end 对齐主体左/右缘）；
    贴屏边界翻转（超屏宽翻到对侧、超屏高夹取可视区，复用 ContextMenu 的 `clamp_to_viewport`
    逻辑）。
  - 面板外观：白底 + 圆角 + 阴影 + 1px 边框（与 Select 下拉面板视觉一致）；内部项按 `label`
    渲染文本行，hover 高亮底，disabled 灰字，`divided` 项底画分割线。
  - 面板限高：超过 `MAX_DROPDOWN_ROWS`（默认 8）项时内部滚动（同 Select 的
    `dropdown_scroll_shared` AtomicU64 模式）。
  - 点击面板项：取该项 `command` 值登记到 `pending_command`，`hide_on_click` 为真时同时收起面板；
    收起后由 ScrollView / registry 派发 `@command` 事件（`event.value = command`）。
- [ ] **D5 事件派发与 ScrollView 内嵌**：
  - `@command`：点击菜单项时派发，`event.value` = 该项 `command` 字符串。
  - `@visible-change`：面板展开/收起时派发，`event.value` = `"true"` / `"false"`。
  - ScrollView 内嵌：在 `scrollview.rs` 的 `handle_content_click` / `handle_overlay_click` 分发链
    中新增 Dropdown 分支（仿 Select 的 `downcast_mut::<Select>` 模式）：点击主体时展开 + 注册
    Overlay + 标脏子件；点击面板项时取 command + 收起 + 注销 Overlay + 派发 `@command`。
  - `is_interactive_tag` 白名单追加 `"Dropdown"`（使 ScrollView 内嵌时点击能命中）。
- [ ] **D6 命令式 API**：经 `WidgetRegistry` 向下转型为 `Dropdown` 后可调用：
  - `set_items(Vec<ContextMenuItem>)` 整体替换菜单项；
  - `add_item(label, command)` / `add_separator()` 追加项；
  - `show()` / `hide()` / `toggle()` 控制面板显隐；
  - `is_expanded() -> bool` 查询当前展开态。
  `global_api` 侧：`show_dropdown(name)` / `hide_dropdown(name)`（按名操作，仿 SpeedDial 模式）。
- [ ] **D7 五处同步**：
  ① `Dropdown` 结构体字段 + setter（D2）；
  ② `widget_factory.rs` 工厂臂（D2）；
  ③ catalog `pair("Dropdown", &[..])` 字母序 + `DropdownItem` 进 `RESERVED_TAGS`（D1）；
  ④ `huiyu-gui/documents/dropdown.md` 主文档 + `SUMMARY.md` 在「按钮与选择」分组追一行 +
    `select.md` / `context_menu.md` / `speed_dial.md` / `menu_bar.md` 相关组件交叉引用；
  ⑤ `huiyu-gui-example` 演示页 `ac/dropdown`（三分区：普通按钮下拉 / 分割按钮 / hover 触发 + 禁用项），
    `src/view/mod.rs` 注册 + `assets/ui/ac/launcher.ui` 入口。

**验收判据**

1. `Dropdown` 在 DSL 中声明 + `@command` 回调绑定 ⇒ 点击菜单项后回调被命中且 `event.value` == 该项 `command`
   （普通模式 + 分割按钮模式各一条用例）。
2. `trigger: "hover"` ⇒ 鼠标移入主体 150ms 后展开、移出主体且移出面板 150ms 后收起；展开中鼠标在面板内
   移动不意外收起。
3. `hide-on-click: true`（默认）⇒ 点击菜单项后面板立即收起；`hide-on-click: false` ⇒ 面板保持展开，
   可连续点击多项。
4. `disabled: true` ⇒ 点击/悬停均不展开、主体灰显；菜单项 `disabled: true` ⇒ 该项灰显、hover 不高亮、
   点击不派发 `@command`。
5. `split: true` ⇒ 主按钮区域点击派发 `@click`（不展开菜单）、箭头区域点击展开菜单。
6. ScrollView 内嵌 Dropdown ⇒ 点击主体正常展开 Overlay 面板（面板不随内容滚动，以屏幕坐标渲染，
   与 Select 内嵌行为一致）；滚动时面板跟随主体位置更新（`scroll_offset` 折算）。
7. catalog 一致性门禁：`DropdownItem` 命中 `is_reserved_tag` 且不可独立创建；`Dropdown` 属性
   字母序与 `pair` 登记一致。
8. `cargo test -p huiyu-gui-core --all-features --lib` 全绿 + `cargo build -p huiyu-gui-example`；
   演示页 `ac/dropdown` 三分区实机走查通过。
- [~] 实机：分割按钮模式下主按钮与箭头区域的点击热区划分准确（竖线两侧不串击）；hover 触发在
   快速划过相邻 Dropdown 时不误展开（防抖生效）。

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

## 已关闭里程碑（指针）

> 以下里程碑**已全部关闭**并交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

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
