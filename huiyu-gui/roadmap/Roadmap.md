# Huiyu GUI Roadmap

> 本文件为路线图总索引；**当前进行中：M25**（2026-11-10 依「对照 QML 能力盘点」的用户选型结论立项，
> 见下文 [M25 · 表达式绑定与字段级最小回灌](#m25--表达式绑定与字段级最小回灌p1进行中)）与
> **M29 · 布局能力补齐**（2026-11-10 同日按「收益最大化」点名开工，**G0 + G1 已交付归档**，
> 2026-11-11 续交 **G1c / G3 / G1b**（G1b 亦已归档），余项 G2 / G4 / G5 / G6 / G7 见下文
> [M29 · 布局能力补齐](#m29--布局能力补齐p1进行中)）。
> 2026-11-10 同日追加：P0–P3 全档 + 布局能力已按用户指示整批登记为
> **[对照 QML 盘点立项批次（M26–M37）](#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工)**——
> 判据已定、**开工顺序待点名**（M29 已被点名并部分交付），其中 M28 / M30 / M37 含**未拍板不得开工**的前置项（见该批次开头）。
> 2026-11-13 追加 → 同日交付并关闭：**M38 · 渲染合成收尾**（常驻层 rail 与内容 overlay 的覆盖顺序 + 子件越界
> 徽标的裁剪区扩展）——常驻层按界面门控保留交付时暴露的两处缺口。**R1（覆盖顺序）已定案并交付**（overlay 压
> rail，对齐 `render_dirty_window` 三个 overlay 增量分支，实机对照截图已验）；**R2（裁剪钩子）经源码核实无其它
> 容器接入点、登记不做**。整章已归档 → [RoadmapFinished · M38](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)
> （本文件仅留标题 + 指针，见下文 [M38](#m38--渲染合成收尾p2已关闭)）。
> 2026-11-09 整理：按用户指示将当时全部里程碑关闭，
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

## M25 · 表达式绑定与字段级最小回灌（P1）——进行中

> **触发来源**：用户诉求（2026-11-10「对照 QML 能力盘点」后选定）+ 性能侧既有定案（M19 成本剖面 /
> M23 收尾分档）+ `huiyu-gui-designer/框架改造与待确认能力.md` §2.4 记录的 `$field`/`{{}}` 作用域坑。
>
> **一句话目标**：让 `.ui` 里的 `{{}}` 能写表达式（`{{w * 0.6}}` / `{{count > 0}}` /
> `{{ok ? "#2ecc71" : "#e74c3c"}}`），并把回调收尾的「全量绑定重放 + 全量行数据回灌」降为
> **按字段最小回灌**。
>
> **为何两半必须同批**：表达式的「一条绑定引用多个字段」正是字段级 diff 所需的前置倒排索引；
> 先做表达式再做最小回灌，会把绑定登记面（四处）与索引重建各做两遍。

> **进度（2026-11-11）**：A / B / C 三组**全部交付**并已进常驻无头门禁（判据 1–7：ui 侧词法与金标表、
> core 侧「判据 3~7」五测 + 三档决策纯函数测）；判据 8 的四条存量门禁**本轮实跑全绿**（见下「判据 8
> 实跑记录」）；文档三面（`documents/binding_expression.md` 新建、`ReadMe.md` §5.2 与 §6.12.4、
> `documents/widget_factory.md` §8）与示例演示页 `ac/binding_expression`
> 同步落地。**余 V1 / V2 / V3 实机取证** ⇒ 本条维持「进行中」。各条**就地留因**已写明与规划文本的偏离
> （维护规则第 3 条），下一轮读本节以代码为准，勿按本节早期行号定位——改造后 `widget_factory.rs` 已增长。

### 现状与成本剖面（2026-11-10 源码核实，开工前必读）

- **只有整值插值，无表达式**：`AttrValue::Interpolation(String)` 走 `expect_ident()` +
  `expect(Token::InterpolationEnd)`（`huiyu-gui-ui/src/tree/tokenizer.rs:684`、`:757`），而 Ident
  词法类是 `[a-zA-Z_$@][a-zA-Z0-9_$@\-]*`（`:167`）——**不含** `.` `+` `*` `/` `(` `)`；且
  `#[logos(skip r"[ \t\n\r,;]+")]`（`:115`）会把函数实参的 `,` 当属性分隔符吞掉；词法器遇未识别字符
  **直接 `panic!("Unexpected character in UI file")`**（`:278`，该处注释记载了历史上 logos Err
  打死 UI 线程整窗卡死的事故）。⇒ 表达式**不可能**沿用主词法器，必须独立子词法器（定案 A1）。
  **2026-11-11 注**：该 panic 已由本里程碑 **A5** 取消（现分支＝「跳过该非法片段 + `warn_lex_once`
  去重告警」，定位以 `tokenizer.rs` 的 `Err(_) =>` 臂为准）⇒ 立项依据成立，但**引用时勿再把
  「未识别字符会 panic」当作当前行为**（M29·G7 与 `documents/container.md` 的旧措辞已同批改过）。
- **取值面只认精确字段名**：`#[view_impl]` 生成的 `get_field_inner` 是 `match name { "字段" => .. }`
  字符串臂（`huiyu-gui-macros/src/lib.rs:1180`、臂生成 `:1049`），**无路径拆分** ⇒ `a.b` 本期不做。
- **收尾三段的真实成本**（每个回调之后，`invoke_callback` 尾部 ①② + `run_round` 尾部 ③）：
  - ① `apply_attr_bindings`（`huiyu-gui-core/src/ui/widget_factory.rs:3359`）逐条绑定
    `get_field()` → 堆分配 `String` → `set_widget_attr`；后者虽有 `attr_value_memo`「同值不标脏」
    （`component/widget/widget_trait.rs:1261`），但**仍无条件 `w.set_attr()` + 取
    `Arc<Mutex<widget>>` 锁 + 再分配一次 memo key** ⇒ 未变字段付的是「分配 + 锁 + 组件写入」
    三件套，省的只是标脏。
  - ② `apply_layout_bindings`（`:3547`）：无布局绑定的视图在锁内早返回；有则整表求值 + 比对
    `applied_layout`（`:124`），变化时走**整树重建**。
  - ③ `sync_view_data`（`:1922`）：按 `options_bindings` 逐字段 `get_field_as_any_vec` →
    **整表 clone** → `set_*_data` 重建缓存 →（Table `height: wrap_content` 还要按行数重排、
    Repeater 要展开委托）。由 `app/callback_pump.rs` 的 `is_high_frequency`（`:407`）/
    `needs_data_sync`（`:438`）分档，低频事件后**全量**执行。
- **计时窗有盲区**：`perf|callback` 只出 `cb=` 与 `bindings=` 两栏（`widget_factory.rs:684`），
  `bindings=` 混算 ①+②，而 ③ 完全落在计时窗**之外**（在 `invoke_callback` 返回之后的 `run_round`
  里）⇒ 现在无法回答「回灌到底占收尾成本多少」，故必须先补记账（A0）再决定 B 组深度。
- **模板串有两份重复的 naive 扫描实现**：`apply_attr_bindings` 内联扫描（`:3379`）与
  `eval_layout_expr`（`:3511`）各写一遍 `find("}}")` + `get_field`，字段去重与缺字段兜底口径
  已在漂移边缘 ⇒ 本期一并收口（C2）。
- **绑定登记面有四处**（新增 `AttrValue` 变体必须**四处都接**，漏一处即某类容器内静默不绑定）：
  `build_widgets_recursive`（定义 `:4556`，分支 `:4729`）、`register_scrollview_inner_bindings`
  （`:4893` / `:4923`）、`register_dialog_inner_bindings`（`:4972` / `:5000`）、
  `register_badge_inner_bindings`（`:5028` / `:5054`）——均在 `huiyu-gui-core/src/ui/widget_factory.rs`。

### A 组 · 表达式绑定（语法与求值）

- [x] **A0 收尾三分记账（前置档：先核算下界，再决定改造深度）**（2026-11-11 交付）：`perf|callback`
  的 `bindings=` 已拆为 `attr=` / `layout=` / `sync=` 三栏，并加 `replay_calls=` / `replay_skipped=`
  计数；③ 已纳入计时——记账点从 `invoke_callback` **搬到 `callback_pump::run_round`**（三段里唯一
  四栏齐全之处，①② 在 `invoke_callback` 内、③ 在其后），`sync=` 用 `perf::now_opt()` 取样，
  **门关恒 0、连一行都不多付**。
  **就地留因（两处偏离）**：
  ① 判据里「三页各出一组 before 数字」**未在实机采集**（本轮为无头交付）⇒「①+② 占比 < 20% 即收缩
    B 组」这条阈值**未经核算**，B 组**按原范围全量交付**。降幅判定改用**结构性计数**
    （`replay_calls` vs 全量 `calls`，由 `only_changed_fields_reach_their_own_widget` 与
    `min_replay_equals_full_replay_over_random_sequence` 每次 `cargo test` 复现）。
    ⇒ 若 V1 实机读数不达标，依 A0 结论回退 B2/B3 深度，**禁止改判据凑达标**。
  ② 总时长取**四段之和**而非整轮墙钟：段间框架开销（取快照、排队等锁）不计入 ⇒ 各栏严格可加、
    聚合不重复计时，代价是它比整轮墙钟略小（读 V1 按此口径）。
- [x] **A1 表达式词法（独立子词法器，不动主 skip 表）**（2026-11-11 交付）：主词法器按定案新增
  `RawToken::InterpRaw`（`#[regex(r"\{\{[^{}]*\}\}")]` 抢占最长匹配 ⇒ 整段原文、内部不再拆 token），
  表达式 token 化由 `interp.rs` 自有子词法器完成；原 `panic!("Unexpected character in UI file")`
  那条臂已改**容错**（历史炸点摘除，`tokenizer.rs` 内注释留案）。`{{` 内纯字段名仍判给
  `AttrValue::Interpolation`、含运算符/函数/三元判给 `AttrValue::Expression`（分流口 `interp::is_pure_field`）。
  **语法边界写死**：表达式内不得出现 `}` 字符（字符串字面量含 `}` 属不支持域，按 A5 出诊断）。
  门禁：`expression_forms_parse_to_expression`（判据 1 前半）+ 残留不支持写法的容错测。
  **被否备选（勿再走一遍）**：给主 `RawToken` 加 `+ - * / ( ) . ,` 运算符臂——`,;/` 在 skip 表里
  同时承担「属性分隔」与 `AttrValue::Values` 数组语义（如 `values: 1,2,3`），改 skip 即全局破；
  `px|hx|dp|pt|xh` 的 Unit 规则与 `-` 前导负数规则会与运算符抢匹配。
- [x] **A2 语法域（一期定死，不留开放清单）**（2026-11-11 交付）：字面量＝数字（f64）/ 单双引号字符串 /
  `true` `false`；标识符＝视图字段名；一元 `-` `!`；二元 `+ - * / %`；比较 `< <= > >= == !=`；
  逻辑 `&& ||`（**短路已实现**）；三元 `c ? a : b`（可嵌套）；括号；函数白名单定长 13 个＝
  `min max abs clamp round floor ceil sgn len upper lower trim fmt`（`Function::ALL`，arity 各异：
  `min/max` 变长、`clamp` 3、`fmt` 2、其余 1；未知名/实参数不符 ⇒ 诊断并在文本里附全表）。
  类型收敛：结果按「文本」下发（数值文本化不带 `.0` 尾巴），布局类属性经既有 `parse_layout_value`
  转换，**未新造第二套布局值解析**（裸数字按 px 消费，与写 `240px` 同一条路）。
  **就地留因（一处偏离）**：`+` 的判据落成为「**两侧都可转数** ⇒ 数值加，否则文本拼接」，
  比规划文本的「任一侧为字符串 ⇒ 拼接」更宽——因为字段值**恒按文本承载**（`get_field` 只出字符串），
  按原文实现会让 `{{n1 + n2}}`（两个数字字段）退化成 `"103"` 拼接，是静默错值。
  `-` 一律按减法解释（不再走「整体当字段名 ⇒ 静默空值」的旧路）。
- [x] **A3 AST 与登记（编译期解析一次，禁止每帧重解析）**（2026-11-11 交付）：`AttrValue` 已新增
  `Expression(String /*原文，不含花括号*/)`；**`Interpolation` 语义逐字不变**（纯字段名继续走它 ⇒
  既有页面零行为变化、既有门禁不破）。`attr_bindings` 的既有类型
  `HashMap<u64, Vec<(String, String)>>` **未动**（expr 列继续存原文，入表时由 `wrap_expr_binding`
  包回 `{{}}`，以守住 designer 反查与组件删除的 `retain` 路径）；求值结果类型**复用
  `huiyu_gui_common::value::Value`**，未新建第三套值类型；四处登记点全部接住 `Expression`。
  **就地留因（一处偏离）**：AST / 字段集的 intern 表**没有**放成 `ViewInfo` 的
  `expr_ast` + `expr_fields` 两张字段，而是落在 `interp.rs` 的进程级
  `AST_INTERN` / `FIELDS_INTERN`（`ast_of` / `bound_fields`，容量上限 4096、超出**只跳过登记不扩容**）。
  理由：同一原文跨视图/跨轮复用，视图级两张表会各存一份、且必须随四处登记点各自失效；
  进程级一处收口 ⇒ 既「禁止每帧重解析」，又不新增需要成对失效的状态。
  失败项**不入表**（每次重算，避免把语法错固化成条目）。门禁 `ast_intern_reuses_same_arc`。
- [x] **A4 求值器落点**（2026-11-11 交付）：已建 `huiyu-gui-ui/src/tree/interp.rs`（与
  tokenizer/ast/edit/hitmap 同级，1381 行含测试）：`parse` / `ast_of` ⇒ `Ast`，
  `eval(&Ast, &dyn Fn(&str) -> Option<String>) -> Result<Value, Diag>`，
  `render_template(src, field) -> (String, Option<Diag>)`（C2 的统一出口），
  `fields_of_binding` / `bound_fields`（喂 B1）。**零新依赖**（未引 pest/nom），定案理由不变。
- [x] **A5 编译期与运行期诊断（绝不 panic）**（2026-11-11 交付）：语法错 / 未知字段 / 未知函数 /
  实参数不符 / 除零 / 取模零 / 结果非有限 ⇒ 一律 `Err(Diag)` + 该属性**保持原值不变**，
  日志走 `warn_diag_once`（进程级去重，键为 `src\u{1}offset`，同 M22·A6 口径）；
  NaN/inf 由 `ok_num` 在出口处拦截，**绝不下传**（Slider「勿用 NAN 作哨兵」的同一条教训）。
  纯字段名缺值沿用旧口径 ⇒ **空串且不出诊断**（既有页面写错字段名时行为逐字不变）。
  门禁：`golden_eval_table_err_never_panics`（22 条反向逐条要求「诊断而非 panic」）+
  `div_zero_is_diagnosis_not_nan` + `warn_diag_once_dedups`。
- [x] **A6 设计器无损确认（近零改动）**（2026-11-11 交付）：A1 无损 CST 的 `TokKind::Interp` 本就按
  **整段原文**捕获 ⇒ `parse → serialize` 字节级 diff-free 天然成立；含表达式的取样页已进清单
  （**就地留因**：规划文本写的取样项是 `d3_real_page`，实际落点是常驻门禁
  `d3_full_flow_roundtrip_is_lossless`，取样清单现为 `button.ui / form.ui / binding_expression.ui`）。
  属性面板对表达式按 `AttrKind::Interp` 渲普通文本框即可，**表达式高亮/补全登记后项**（不排期）。

### B 组 · 字段级最小回灌

- [x] **B1 字段倒排索引（建表点与失效点必须成对）**（2026-11-11 交付）：`ViewInfo` 已加
  `field_attrs`（字段 → 绑它的条目）、`bound_scalar_fields`（键集，判据 3 的对照面）、
  `field_stamp`（上次**推送之后**的字段值快照）、`attr_index_ready`（派生索引是否与两张绑定表对齐）。
  **就地留因（三处偏离，均为「成对」这一目标的落地形态）**：
  ① 条目类型不是 `Vec<(u64, String)>` 而是 `Vec<BoundAttr { widget_id, attr, expr, layout }>`——
    带上 **expr 原文**（否则变化字段找不到求值输入）与 **`layout` 标记**（布局绑定只参与「变了没有」
    的判定，绝不在 ① 段下发，必须留给 ② 段的重排通道）。
  ② 失效点**不是**逐处手工同步 `clear()` / `retain()`，而是**一个建表点 + 三个失效点**：
    建表点唯一（`ViewInfo::ensure_attr_index`，在最小重放的写锁窗口里惰性重建），
    失效点只翻一个布尔（`with_view_data` / `with_layout_bindings` / `invalidate_attr_index`，
    后者覆盖整树重建的 clear + 就地重登记与 `UpdateRegion` 的 retain）。
    ⇒ 「八个入口各自维护一份索引」这个必然漂移的形态被结构性排除；重建时**同时清空 `field_stamp`**
    （绑定集变了，沿用旧快照会把新增绑定判成「字段没变」而永不推送）。
  ③ `field_stamp` 的 `None` 语义与规划文本**相反且必须相反**：规划写的是「`None` = 未取过 = 必推」，
    落地为「**键不存在** = 没观测过 ⇒ 必推」，「键存在且值为 `None`」= 视图确实没这个字段 ⇒ **有效观测**、
    不必每轮重复推。首轮无快照 ⇒ 全部推一次，这正是判据 5（最小 ≡ 全量）的地基。
    ⚠ 渲染让路（`lock_for_render` 失败）时**绝不写快照**——写了等于把「没推」固化成「已推」。
- [x] **B2 最小重放入口 `apply_attr_bindings_min(view_id)`**（2026-11-11 交付）：已替换 `invoke_callback`
  的调用点（该处是**唯一**生产调用点），原 `apply_attr_bindings` **保留为全量入口**。
  流程与规划一致：短锁把索引与快照搬到栈上 → **释放** → 锁视图 → 逐字段 `get_field` 与 `field_stamp`
  比对 → 只对变化字段遍历 `field_attrs` 调 `set_widget_attr`（同一条绑定按 `seen` 去重）→ 推完写回快照。
  **就地留因（两处）**：
  ① 第一步用的是短**写**锁而非读锁（`take` / `ensure_attr_index` 都要改 `ViewInfo`），锁内不做任何
    求值与下发；返回值为新增的 `MinReplay { calls, skipped, applied, changed_layout }`（规划未定返回形态，
    `calls` 与 `ReplayOutcome::calls` 同口径以便直接对比降幅）。
  ② 「保留全量入口」的实际覆盖面是**四处**调用点——视图注册（`register_view_with_box`）、建窗注册
    （`register_view_with_components_and_view_ref`，注释记载的「组件重建晚于首轮 apply」重推路径）、
    `UiMessage::UpdateRegion`、`UiMessage::SyncViewData`（含 `request_data_sync`）；
    resize / 热重载的**整树重建**不经过这两者，而是 `build_widgets_for_view_sync` 内**内联**逐条重放
    （M25·A3 已把它改走 `eval_binding_expr` 同一出口，补上了「重建后表达式绑定停在标记原文」的缺口）。
  三条铁律全部落地：① 首行 `defer_if_reentrant`，且**第四个锁视图入口**已同步写进
    `app/callback_pump.rs` 模块头那句「需要降级的只有会锁视图的…」清单；② 持 `VIEW_REGISTRY` 锁期间
    绝不调 `set_widget_attr`（锁序不变）；③ **让路绝不写快照**（`applied = false` ⇒ 调用方按「未知」
    退回全量语义，`changed_layout` 此时不可信）。
- [x] **B3 布局绑定同享脏集**（2026-11-11 交付）：新增前置门 `apply_layout_bindings_gated(view_id, Option<bool>)`，
  由 `invoke_callback` 用 ① 段 `MinReplay.changed_layout` 喂入——`Some(false)` ⇒ **直接 return**，
  连 `components` 克隆都省；`None`（本轮没推 ⇒ 未知）⇒ 照常执行，宁可多排不可漏排。
  **`applied_layout` 兜底判据保留不删**（两层独立：字段没变 / 字段变了但解析值与窗口尺寸都没变）。
  口径提示：`changed_layout` 是**保守**判据（只要有一条变化字段挂在布局绑定上即为 `true`），
  它只负责「要不要进 `apply_layout_bindings`」，进之后的比对逻辑一字未改 ⇒ 零行为变化风险。
- [x] **B4 集合字段（`data:` / `options`）不做自动 diff，改显式脏集**（2026-11-11 交付）：
  自动 diff 的否决结论成立并落地（逐元素比较与「整表 clone + 重建缓存」同量级 ⇒ 为省成本引入更高成本）。
  已交付：`ui/view.rs` 的 `View` trait 加 `dirty_fields` / `clear_dirty`（默认实现 ⇒ 存量视图零成本）；
  `#[view_impl]` 生成隐藏字段 `dirty_fields` + `pub fn mark_dirty(&mut self, field: &str)`（去重 push），
  并对同名用户字段 `compile_error!`（保留名）；`set_field`（widget → model 回写）**自动登记**已落地。
  新增 `sync_view_data_for(view_id, &dirty)`（空脏集 ⇒ 整轮直接返回）与 `view_dirty_fields(view_id)`
  （同步 `try_lock` 读数，可在 `run_round` 安全调用）；三档决策折成纯函数
  `plan_view_sync(dirty, strict) -> SyncPlan{Skip,Only,Full}`，判据 6 据此可直喂参数测。
  收尾策略与规划一致：高频 ⇒ 不回灌（**M23 分档表一字未动**）；低频 + 空脏集 ⇒ 跳过整轮；
  低频 + 非空 ⇒ 只回灌脏字段。回归保险 `HYGUI_SYNC_STRICT=1` ⇒ 低频一律全量（开启时**跳过**脏集读取，
  免得为调试开关多出 `view_busy` 跳帧计数、污染 V1/V2 读数口径）。
  **就地留因（两处偏离）**：
  ① `View::dirty_fields()` 返回 **`Option<&[String]>`** 而非规划文本的 `&[String]`——必须能区分
    「该视图**不参与**协议 / 未挂 `view_ref` / 锁被回调持着而让路」（= 未知）与「参与且本轮无脏字段」
    （= 可跳过）。把未知折成 `Skip` 就是**静默丢数据**，故 `plan_view_sync` 里 `(false, None) ⇒ Full`。
    `mark_dirty` 落在宏生成的**固有方法**（非 trait 方法）：trait 默认实现访问不到宏追加的隐藏字段。
  ② `clear_dirty` 的默认实现为空，且口径写死「**让路早退不得清**」——清了等于宣布「已回灌」而实际什么都没做。
  文档定位已按要求写死「**`mark_dirty` 是回灌节流工具，不是响应式属性系统**」
  （`ReadMe.md` §6.12.4、`documents/binding_expression.md` §10、`documents/widget_factory.md` §8 三处同口径，
  均明确不等价于 QML 的 property change 通知）。

### C 组 · 收口与一致性

- [x] **C1 五处同步的适用性判定（结论：本期不新增 DSL 属性名）**（2026-11-11 交付）：判定成立并照此执行
  ——表达式只改「值怎么算」⇒ catalog `ATTRS` 与 `UNIVERSAL_ATTRS` **一字未动**、`create_widget` 工厂臂
  **未动**、组件结构体字段与 setter **未动**；属性读取面在 `ui/builder.rs` 的 `get_attr_string` 补了
  `Expression` ⇒ 回退原文（`{{..}}` 字面），与 `Interpolation` 同口径；自定义组件 B 通道实现者自读
  静态属性读到的即该原文（铁律不变）。catalog 一致性门禁全绿（判据 8）。
  **就地留因（一处既有差异，非本期引入）**：core 内 `widget_trait.rs` 另有一个**同名私有**
  `get_attr_string`，只认 `String / Color / Url` ⇒ 对 `Interpolation / Expression / Template` 一律返回
  `None`。C1 只要求补公开门面那一处，故私有版维持原状；两套读取口径的差异已写进
  `ReadMe.md` §11.4 的对照表，避免后来者按公开版预期去读私有版。
- [x] **C2 模板扫描统一收口**（2026-11-11 交付）：`apply_attr_bindings` 的内联字节扫描与
  `eval_layout_expr` **两份副本都已删除**，收口成唯一下发出口 `WidgetFactory::eval_binding_expr`
  （三形态：裸字段 / `{{表达式}}` / 反引号模板），模板渲染走 `interp::render_template`（失败标记出**空串**、
  整句照常下发、只回传首条诊断，偏移换算回整串）。与「`is_high_frequency` / `needs_data_sync` 合并成一处
  `matches!`」是同一条防漂移路数。
- [x] **C3 作用域边界写死**（2026-11-11 交付）：`{{}}` 表达式只看**视图字段**——标识符词法类不含 `$ @`，
  故 `{{len($items)}}` 出**定向诊断**「未知字段 `$items`（表达式只看视图字段；`$field` 行模板作用域不参与）」，
  而不是静默空值。文档已体现（`documents/binding_expression.md` §6 作用域表、`ReadMe.md` §5.2）。
  同批把「数据源绑定不接受表达式」也定成定向诊断而非静默丢弃：`wrap_expr_binding` 对
  `options` / `data` / `model` 三处**不登记**表达式并给出「需要数据源字段名，表达式一期只产出标量文本」
  的诊断 ⇒ 避免叠加 designer §2.4 记录的 `$`/`{{}}` 混用坑。

### 验收判据

**门禁（常驻、无头）**

1. **词法**：`{{a + b}}`、`{{min(a, b)}}`、`{{c ? "x" : "y"}}` 经 `parse_layout` 产出
   `AttrValue::Expression` 且**不 panic**；`{{a +}}` 出诊断不 panic；含 `* / ( ) ,` 的写法不再触发
   `Unexpected character in UI file`（钉住 A1 的炸点已消除）。
2. **求值金标表 ≥ 40 条**：优先级（`1 + 2 * 3`）、括号、除零、字符串 `+`、`clamp` 越界钳制、
   三元嵌套、布尔逻辑短路、`len("")`、带单位结果（`{{w + 20}}px`）逐条断言。
3. **索引一致性**：`bound_scalar_fields` 与「`attr_bindings` 全部 expr（含模板与表达式）引用字段集」
   双向包含；**模板多字段必须全登记**（漏登即「改了字段画面不动」的静默 bug）。
4. **最小性**：两 Label 分别绑 `a` / `b`，只改 `a` ⇒ `b` 对应 widget 的 `set_attr` 调用计数为 0
   （cfg(test) 计数 hook，或以 `attr_value_memo` 是否被写入为观测量）。
5. **等价性（防倒退主判据）**：随机 200 步字段改写序列下，全量 `apply_attr_bindings` 与
   `apply_attr_bindings_min` 产出的**全部绑定属性终值逐一相等**。
6. **三档交叉**：高频 ⇒ 不回灌；低频 + 空脏集 ⇒ 不回灌；低频 + 非空脏集 ⇒ 只回灌脏字段；
   `HYGUI_SYNC_STRICT=1` ⇒ 低频一律全量（喂参数直测，仿现有 `should_sync_view` 的测法）。
7. **重入**：回调内 `await apply_attr_bindings_min(自己)` 必须转投消息并立即返回
   （补进 `sync_view_data_inside_callback_is_deferred_instead_of_deadlocking` 同族）。
8. **存量门禁全绿**：`cargo test -p huiyu-gui-core --lib`、`cargo test --workspace`、
   `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown`、`cargo check --workspace`；
   catalog 的一致性门禁不得因新增 `AttrValue` 变体而失配。

**判据 → 常驻门禁落点（1–7 已于 2026-11-11 全部落地；8 的四条命令实跑记录见下）**

| 判据 | 常驻测试 |
|------|------|
| 1 词法 | `tokenizer.rs::expression_forms_parse_to_expression` + 残留不支持写法的容错测（不 panic 即产物为属性值） |
| 2 金标表 | `interp.rs::golden_eval_table_ok`（正向 **68** 条）+ `golden_eval_table_err_never_panics`（反向 **22** 条），条数下限 `>= 40` 断言在测试内钉死 |
| 3 索引一致性 | `field_index_matches_the_produced_binding_tables` —— 输入来自**生产端** `build_widgets_recursive`（手写一张表去和派生索引比 = 与自己对齐，什么都没验到） |
| 4 最小性 | `only_changed_fields_reach_their_own_widget`（**就地留因**：未新起 cfg(test) 计数 hook，观测量取 `MinReplay.calls` —— 它就是结构性下发计数，比 hook 少一处测试专用状态） |
| 5 等价性 | `min_replay_equals_full_replay_over_random_sequence`（200 步、可复现伪随机源，失败可原样重跑） |
| 6 三档交叉 | `callback_pump` 的 `plan_view_sync` 参数直喂测 + `dirty_set_three_states_and_partial_sync`（执行侧读数，含「未知 ⇒ Full」） |
| 7 重入 | `apply_attr_bindings_min_inside_callback_is_deferred_too`（第四个入口进降级清单）+ `min_replay_inside_callback_is_deferred`（降级轮**不得写快照**） |

**判据 8 实跑记录（2026-11-11，四条全绿，日志留 `target/`）**

| 命令 | 结果 |
|------|------|
| `cargo test -p huiyu-gui-core --lib` | `662 passed; 0 failed; 3 ignored`（`m25_core_test2.log`；较原记录 +1 = V1 对照档用的 `strict_replay_stage_matches_min_replay_end_state`） |
| `cargo test --workspace` | 33 个 `test result: ok` 行、**0 个 FAILED**（最大组 703 passed；`m25_test.log`） |
| `cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` | `Finished`，零 error（`m25_wasm_check.log`） |
| `cargo check --workspace` | `Finished`，零 error（`m25_ws_check.log`） |

新增 `AttrValue::Expression` 变体未使 catalog 一致性门禁失配（`catalog::tests::*` 全绿，含
`every_factory_tag_is_registered` / `every_toolbox_tag_is_constructible` / `template_tags_all_registered`）；
判据 3–7 的五个 core 侧常驻测试在 `--lib` 单独运行下亦逐个 `ok`，说明不依赖 `--workspace` 的构建顺序。

**待实机确认（按维护规则留本文件）**

- [x] **V1 成本达标**：`HYGUI_PERF=1` 下 `ac/layout_bind` + `exam` 的点击/输入回调帧，`attr=`
  在「只改一个字段」场景降幅 **≥ 50%**（按绑定条数折算），且日志出现 `replay_skipped > 0`；
  不达标 ⇒ 依 A0 记账结论回退或收缩 B 组，**禁止改判据凑达标**。
  **实机读数（2026-11-11 完成，Windows / 3072x1920 / DPI 192 / 逻辑 1080x720）**：before 档由新增的
  运行期 kill-switch `HYGUI_REPLAY_STRICT=1` 复现（① 退回 `apply_attr_bindings` 全量、② 的门恒开），
  **同一个 exe 交叉跑两档**，排除了构建差异与机器差异；采集器 `scripts/m25_v1b.ps1`，
  日志 `target/m25_v/v1{,_b}_{after,before}.log`，解析 `scripts/m25_parse.ps1`。
  | 腿 | 页 / handler | 帧数 | `attr=` p50（after → before） | 降幅 | `replay_calls` | `replay_skipped` |
  |---|---|---|---|---|---|---|
  | A | `ac/layout_bind` / `cycle_bg` | 60 | 329 → 972 us | **66.2%** | 3 → 3（相等） | 8 → 7 |
  | B | `ac/binding_expression` / `toggle_ok` | 61 | 175 → 1031 us | **83.0%** | 2 → 2（相等） | 11 → 8 |
  两腿 `replay_calls` **逐档相等** ⇒ 降幅不是「少推了东西」换来的（两档**真正变值**的绑定条数一致）。
  计数口径按源码为准：strict 档 `skipped` 是 memo 同值命中、**仍照常 `set_widget_attr`**（纯浪费的下发），
  min 档 `skipped` 是「字段没变 ⇒ 整条跳过」（取值与下发一起省），故 3/2 这条相等才说明得了问题；
  与常驻门禁 `strict_replay_stage_matches_min_replay_end_state`（钉两档**绑定终值逐条相等**）互证；
  `layout=` 一并从 63 / 86 us 归 **0**（B3 的门把「没有布局字段变」那轮的 DSL 树克隆 + 逐条求值整笔省下）。
  **就地留因（判据点名的 `exam` 页构不成读数，不是漏采）**：`assets/ui/exam/*.ui` 九个页面里
  **一条 `{{}}` 绑定都没有**（全目录 grep 零命中）⇒ `field_attrs` 为空，最小重放在写锁内即返回，
  全量档同样空转 ⇒ 该腿按构造只能是定性证据。它实测到的恰是这条设计意图成立：进入 `exam` 的
  那一帧 `attr=5us / calls=0 / skipped=0`，**无绑定页面不为收尾三段付任何固定成本**。
  降幅证据因此由腿 A + 腿 B 给出（66.2% / 83.0%，均 ≥ 50%）。
- [~] **V2 不劣化**：Slider 拖动、触摸板滚动无掉帧，`callback_stress` 夹具读数不劣于 M23 归档口径。
  **实机读数（2026-11-11 完成，同一 exe 两档交叉）**：`scripts/m25_v2.ps1` 合成**真实输入**
  （`SetCursorPos` + `WM_LBUTTONDOWN/UP` 拖 Slider、`WM_MOUSEWHEEL` 洪水 480 条 = M23 事件数口径：
  先 20 条冲到底、退 10 条回中段、再 240 组 ±1 交替，避免单向钳位后事件空转），
  每档跑 7 个相位；日志 `target/m25_v/v2_{after,before}.log` →
  聚合 `scripts/m25_v2_parse.ps1` → `v2_{after,before}_metrics.txt`。
  | 相位 | fps（after / before） | pump.stall | callback.slow | render.skip | 载体 handler `attr=` p50 | 同帧 `total` p50 |
  |---|---|---|---|---|---|---|
  | `ac_idle` | 0 / 0（无脏不画，事件驱动正常） | 0 / 0 | 0 / 0 | 0 / 0 | – | – |
  | `ac_drag`（Slider 拖动） | 29.6 / 29.7 | 0 / 0 | 0 / 0 | 0 / 0 | `on_slider_input` 4 / 953 | 99 / 1050 |
  | `wheel_idle` | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | – | – |
  | `wheel_flood`（滚轮洪水） | 60.0 / 60.5 | 3 / 2 | 0 / 0 | 0 / 0 | `on_content_scroll` 5 / 982 | 109 / 1094 |
  | `stress_idle` | 29.8 / 29.9 | 114 / 75 | 0 / 0 | 0 / 0 | `on_tick` 211 / 920 | 217 / 929 |
  | `stress_burn`（忙等 200ms） | 27.5 / 28.5 | 42 / 30 | 6 / 6 | 0 / 0 | `cb_burn` 10 / 981 | 200031 / 201003 |
  | `stress_await`（等 300ms） | 32.0 / 31.7 | 0 / 5 | 0 / 0 | 61 / 61 | `cb_await` 436 / 1510 | 309054 / 307679 |
  **判读**：① 判据前半**达标**——七相位 fps 差最大 1.0（`stress_burn`，且该相位帧时被回调体自己的
  200ms 忙等吃掉，与收尾成本无关），其余 ≤0.6%，非 `await` 相位 `render.skip` 两档同为 0 ⇒ 无掉帧回归；
  ② 两高频载体的收尾单次成本降约 **10×**（`attr=` −99.5%），`total` 同幅收敛；
  ③ M23 的三条**定性不变式**在 Windows 全部复现：在烧 ⇒ `callback.slow=6`（每次点击一条）、
  在等 ⇒ `render.skip=61` 且 `callback.slow=0`、空闲 ⇒ `callback.slow=0`。
  **就地留因（四项，均不改判据）**：
  1. 「不劣于 **M23 归档口径**」的数值级对照**仍欠**：M23 归档采自另一台机 / 另一 DPI / 另一渲染后端，
     绝对值不可跨平台比，本轮只比形状。可比的形状一致（在烧/在等/空闲三态、无 `callback.slow` 泄漏）；
     不一致的是 `pump.lag:InnerEvent` 的合并比——本机 480 → 484/485 ≈ **1:1**，而 M23 的 ref 组是
     **4.7:1**。这不是回归，而是**本机泵没有落后**（无积压可折）⇒ 该项要数值级闭合须在 M23 原采集机重跑。
  2. `pump.stall` 在两档间**无一致方向**（`stress_idle` 114/75、`stress_burn` 42/30、`stress_await` 0/5），
     且该页 `render.incr` p50 两档几乎相同（15722 / 15842us）恰压 16000us 阈值 ⇒ 判为阈值抖动跨越，
     不是成本差异；`pump.stall` 本就不受门控、只按 `handle_us >= slow_callback_us()` 出 `warn`。
  3. `wheel_flood` 的 `render.incr` total p50 4233 vs 1603 看着像回归，拆分量后排除
     （`scripts/m25_v2_split.ps1`）：`present` p50 604 / 585 相同、`draw` p90 7715 / 6937 同量级、
     ≥16ms 帧 1/975 vs 2/963、fps 60.0 / 60.5 ⇒ 归因软渲光栅与 OS 抖动，收尾三段不触碰光栅器。
  4. **非钳位 setter 的读数口径**（V1/V2 通用陷阱）：演示页里 `panel ±80`、`ratio ±0.05` 这类
     **带 clamp 的步进 setter** 连点到边界后字段值不再变化 ⇒ 该轮回调 `attr=` 会因「字段没变」直接归零，
     读数看着极优但什么都没测到。取证必须选**必然变值的离散 setter**（V1 腿 B 用 `toggle_ok`、
     V2 用拖动/滚轮这类每帧都改值的载体），或在两次点击之间插一次反向步进。
- [~] **V3 实机演示页**：四例逐帧截图吻合——`width: {{panel * 0.6}}`、
  ``text: `共 {{len(items)}} 项，剩余 {{total - used}}` ``、`visible: {{count > 0}}`、
  `background-color: {{ok ? "#2ecc71" : "#e74c3c"}}`；并验证 **ScrollView / Dialog / Badge
  内嵌件**里的表达式绑定同样生效（四处登记点的回归钉子）。
  **实机取证（2026-11-11 完成）**：`scripts/m25_v3.ps1` 进入 `ac/binding_expression` 后按 9 步点击采集。
  观测量不靠肉眼比截图——每步以「**点击前**取的日志字符游标 → 下一个 `perf|render.incr` **或**
  `perf|render.full` 帧边界」切出**一个整帧**（布局类变更走 full，只认 incr 会取到中间态），
  再从 `Label::render called: x=,y=,w=,h=,text='..'` 读**机器可读终值**（数值与几何都在文本里，
  比截图强），同时存 9 张 PNG `target/m25_v/v3_s{0..8}_*.png` 留视觉证据；汇总 `v3_labels.txt`。
  | 规划例 | DSL | 实测帧内终值 |
  |---|---|---|
  | 布局类表达式 | `width: {{panel * ratio}}` | `panel 640 × ratio 0.6 = 384`；内层 Label 实测 **`w=348`** = 384 − 32 padding − 4 border（几何也算对上了）；`ratio 0.7` 时 `448 / w=412` |
  | 模板混排 | `` text: `共 {{total}} 项 · 剩余 {{total - used}} · 已用 {{round(used / total * 100)}}%` `` | `共 20 项 · 剩余 12 · 已用 40%`（`used` 步进后） |
  | 三元 | `{{ok ? "状态正常…" : "状态异常…"}}` | 翻转后 `状态异常（ok = false）` |
  | 显隐 | `hidden: {{count == 0}}`（见下方既有留因） | `待办…` 块**整体消失**，其下提示行上移到 `y=337`（原内容在 348）⇒ 整棵子树不占位 |
  **ScrollView 内嵌件**钉子同样命中（四处登记点里的内嵌件维度）：内层 `内层也跟着算：640 / 2 = 320 ·
  不能被 7 整除` 随 `panel` 同步重算，复位后变 `560 / 2 = 280 · 能被 7 整除` ⇒ 表达式绑定确实推得进
  ScrollView 内容子树，且走的是同一条通道。
  **就地留因（内嵌件钉子只覆盖到 ScrollView 一处）**：`Dialog` / `Badge` 两处**没有可测对象**——
  `binding_expression.ui` 里根本没有这两个 tag（grep 零命中）；`badge.ui` 26 个 `Badge` 中只有 1 个带
  绑定（`value: {{badge_count}}`），而那是 **Badge 自身**的属性、其内嵌 `Button` 的 `text` 是字面量；
  Dialog 内嵌件仅有的绑定在 `all_components.ui` L178-179（`text: {{dlg_name}}` / `checked: {{dlg_enabled}}`），
  二者都是**纯字段**形态（`AttrValue::Interpolation`）而非表达式，且初值为空、要键盘输入才有可观测量。
  ⇒ 不是「测不到」而是「**表达式**形态的内嵌件用例数为 0」。补齐须先在演示页新增内嵌件表达式用例，
  **本轮不为凑判据改页面**，登记为覆盖面缺口（无头侧对应的是 `widget_factory.rs` 的
  `tab_template_inner_bindings_are_collected` 一族登记点测试）。
  **就地留因（一处必须偏离规划文本）**：显隐例实际写的是 **`hidden: {{count == 0}}`** 而不是
  `visible: {{count > 0}}` —— `is_layout_attr` 含 `hidden` 而**不含** `visible`，`visible` 运行期只有
  `FloatLayout` / `SpeedDial` / `Scene3D` 三类宿主消费 ⇒ 照规划文本写会得到「表达式驱动显隐不生效」的
  错误演示（该历史遗留到 M26 才统一，页面注释与本条留因同口径）。
  页内还额外钉了**除零诊断**例与嵌套三元、`%` 取模、ScrollView 内层跟随计算三处，覆盖比规划的四例更宽。
  **⚠ 实机暴露一处真缺陷（登记为待拍板，本轮只报、未改任何 Rust 源码）**：除零例的**失败降级粒度**，
  三处口径两两不一致——
  | 口径 | 说法 | 依据 |
  |---|---|---|
  | 运行期实测 | 任一标记失败 ⇒ **整个属性保持原值**（三个标记一起旧） | `eval_binding_expr` 拿到 `diag` 即 `return None`；`total=0` 后模板仍是 `共 20 项 · 剩余 12 · 已用 40%`，而**同帧**的比较类标签已更新为 `已全部用完`（⇒ 排除采样偏差：全日志 45956 行里模板从未出现 `共 0 项`，取证脚本 `scripts/m25_v3_trace.ps1` → `target/m25_v/v3_trace.txt`；本次运行里 `handler=zero_total` 出现两次（坐标标定阶段一次 + 取证一次），两次之后的模板帧都是旧值） |
  | 解释器契约 | 失败标记出**空串**、其余标记照常、整串**照常下发** | `interp::render_template` 的文档 + 常驻门禁 `render_template_mixes_static_text_and_exprs`（`assert_eq!(s, "ab")` 把这条钉死） |
  | 演示页注释 | 「只让那一个标记出诊断并**保留旧值**，其余标记照常渲染」 | `binding_expression.ui` L73 / L135 ⇒ 第三种口径，**没有任何一层实现它** |
  定性：调用侧与**被门禁钉住的库契约**相悖——C2 收口时把「整值表达式失败 ⇒ 绝不下传 `NaN`/空串」这条
  本该只管形态 2（`{{表达式}}` 整值）的政策，一并套到了形态 3（混排模板）上；改造前的内联扫描对模板是
  无条件整串下发（复合标记根本不求值、缺字段出空串），故属**新引入的政策分歧**而非数值回归。
  危害面有界：只影响「模板里含复合表达式且该表达式运行期出错」这一窄场景——纯字段缺值仍走 `Ok(空串)`、
  不出诊断、不受影响。
  **两种定案都成立、但必须选一个（需用户拍板，勿由实现侧默认）**：
  - **(A) 维持属性级冻结**（安全性优先：宁可整串旧，也不下发带空洞的文本）⇒ 须改 `render_template`
    的文档 + 那条门禁断言，并把演示页 L73/L135 注释改成属性级；
  - **(B) 按门禁契约恢复标记级**（表达力优先：其余标记照常刷新）⇒ `eval_binding_expr` 需区分
    「整值表达式」与「混排模板」，后者即便有诊断也下发 `out`；⚠ 布局属性走这条路时 `width=""`
    会被 `parse_layout_value` 落成 `AttrValue::String` ⇒ 定 (B) 必须同时定死**布局侧**的失败态，
    否则会换来「表达式一除零控件尺寸就漂」的新静默 bug。

### 涉及文件

**新增**
- `huiyu-gui-ui/src/tree/interp.rs`（子词法器 + 递归下降 + 求值 + `render_template`）
- `huiyu-gui/documents/binding_expression.md`（语法域、函数白名单、类型收敛、`$field` vs `{{}}`
  作用域、不做清单、诊断口径）
- `huiyu-gui-example/assets/ui/ac/binding_expression.ui` + `huiyu-gui-example/src/view/binding_expression.rs`

**改动**
- `huiyu-gui-ui/src/tree/tokenizer.rs`：`InterpRaw` token、`AttrValue::Expression`、去 panic 臂
- `huiyu-gui-core/src/ui/widget_factory.rs`：`ViewInfo` 五张新表、`apply_attr_bindings_min`、
  `sync_view_data_for`、四处绑定登记点、`apply_layout_bindings` 前置门、`invoke_callback` 调用点切换
- `huiyu-gui-core/src/ui/builder.rs`：`get_attr_string` 对 `Expression` 回退原文
- `huiyu-gui-core/src/ui/view.rs`：`dirty_fields` / `clear_dirty` 默认实现
- `huiyu-gui-core/src/app/callback_pump.rs`：收尾三段与脏集策略、重入入口清单由「三个」改「四个」
- `huiyu-gui-core/src/common/perf.rs`：`attr=` / `layout=` / `sync=` 拆栏与 `replay_calls` /
  `replay_skipped` 计数（门关零开销）
- `huiyu-gui-macros/src/lib.rs`：`mark_dirty` + `dirty_fields` 字段生成 + `set_field` 自动登记
- `huiyu-gui-ui/src/tree/{ast,edit,hitmap}.rs`：新 `AttrValue` 变体的 match 臂（缺臂由编译器逐处报出，
  无需人工清单）
- `huiyu-gui-example/src/view/mod.rs` + `assets/ui/ac/launcher.ui`：演示页注册与入口按钮
- `ReadMe.md`：§5 数据绑定扩写表达式语法域；§6.12.4 收尾口径按「三段 + 脏集」改写
- `huiyu-gui/documents/widget_factory.md`：绑定同步门面新增两入口 + 收尾分档表

**交付补记（2026-11-11，实际改动面比上表略宽）**
- 上表全部落地，另加：`documents/SUMMARY.md` 登记新章节（mdBook 不登记即站点不可达）、
  新文档 `binding_expression.md` 与 `widget_factory.md` §8 互链。
- `ReadMe.md` 顺带修正 **7 处会因 M25 失真的既有描述**（§1 特性句、§2.2 文档索引、§6.6 mermaid 与
  两条正文、§6.7 上屏表、§11.3 ②、§11.4 `get_attr_string` 差异行、§11.6 步骤 1-2、§6.12.5 降级入口清单）
  ——避免「代码改了文档没改」的静默失真。
- 全量重放的真实覆盖面是**四处** `apply_attr_bindings` 调用点（视图注册 / 建窗注册 /
  `UpdateRegion` / `SyncViewData`），另有整树重建 `build_widgets_for_view_sync` 的**内联**逐条重放
  （共用 `eval_binding_expr` 出口）；文档与代码注释都按这一口径写，不写「三条路径」。
- `ReadMe-en.md`（精简英文版，Roadmap 原表未列）同步修掉 **5 处会因 M25 失真的句子**：§1 特性句补表达式、
  §5.1 收尾改 `apply_attr_bindings_min` 并补表达式段落、§6.4 派发链两行（`apply_layout_bindings_gated` /
  `sync_view_data_for`）、高频档那条「`{{}}` 每次回调全量重放」的旧结论、重入降级清单
  ——最后一处顺带纠正了**改造前就写错**的清单（原英文把 `request_paste` / `request_file_pick` 列进降级表，
  而 `callback_pump.rs` 模块头 Phase 3 明确它们**不取视图锁、不在表内**，真正要降级的是四个锁视图入口）；
  中文版 `ReadMe.md` §6.12.5 有**同一处旧误列**，已按同口径改为「四个锁视图入口 + 括号写明不在表内的原因」。
- **实机取证轮（2026-11-11 收尾）交付物**：取证脚本 **19 个**（未纳入版本库，留 `scripts/`）——
  `hygui_win.ps1`（窗口标定 + 合成鼠标/滚轮基座）、`m25_v1.ps1` / `m25_v1b.ps1`（V1 两腿两档交叉）、
  `m25_v2.ps1` + `m25_v2_parse.ps1` + `m25_v2_split.ps1` + `m25_v2_probe.ps1`（V2 七相位帧指标）、
  `m25_v3.ps1` + `m25_v3_trace.ps1` + `m25_v3_test.ps1`（V3 逐帧日志取证）、
  `m25_parse.ps1` / `m25_grep_log.ps1`（日志读数）、`m25_discover.ps1` / `m25_click_probe.ps1` /
  `m25_probe*.ps1`（坐标标定与入口探查）、`m25_ast_check.ps1`（脚本纯 ASCII 体检）。
  原始证据留 `target/m25_v/`（两档日志 + metrics 七相位表 + `v3_trace.txt` 时序证据 + `wf_old.rs` 改造前对照源）。
  本轮**唯一新增代码面**是运行期 kill-switch `HYGUI_REPLAY_STRICT`（①② 退回全量剖面，供同一 exe 交叉取
  before 基线）；除它以外未动任何 Rust 源码。文档口径已回写：`ReadMe.md` / `ReadMe-en.md` /
  `documents/binding_expression.md` / `documents/widget_factory.md`。
- **本轮新登记的待拍板项**：V3 实机暴露的表达式失败降级**粒度分歧**（`eval_binding_expr` 的属性级冻结 /
  `interp::render_template` 被门禁钉死的标记级下发 / `binding_expression.ui` 注释承诺的标记级保留旧值
  ——三种口径并存，详见上表 V3 段 ⚠ 条目）。按「只报不改」登记，等用户定 (A) 或 (B) 后再动实现与门禁。

### 边界与不做（登记）

- `a.b` 嵌套路径、`arr[0]` 索引、方法调用、`parent.*` / 按 id 引用、`if` / `for` 语句块、
  赋值型双向绑定语法扩展 —— 一期全部不做；`{{}}` 保持「表达式 → 值」的**单向纯函数**语义。
- **嵌入 JS / Rhai 等脚本引擎：否决**。四端一致性代价（wasm 体积、`std::time` 在 wasm 的既有陷阱）
  与「零 C/FFI」现状不可接受，且会把类型收敛问题扩散到全部组件属性面。
- **不建响应式属性系统 / property change 通知**：B4 的 `mark_dirty` 只是节流口径，与 QML 的
  notify 语义不等价；真做依赖属性属另一量级改造，另立条目，勿在本里程碑内顺带。
- 行模板 `$field` 与表达式作用域的**统一**（designer §2.4 诉求）不在本期，C3 只保证二者不互相污染。
- 表达式高亮 / 补全 / 类型检查（设计器侧）登记后项，不排期。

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

## M26 · 状态机与隐式动画（P0）——待开工

> **触发来源**：QML `States` / `Transitions` / `Behavior`（P0 档剩余项）。
> **一句话目标**：`.ui` 里声明可视状态与状态间过渡；属性被赋值时按声明自动补间。
> **优先级依据**：属语言核心表达力，但被 M25 的表达式出口卡住（`when:` 条件必须走同一求值器）。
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

- [ ] **V1 声明与作用域**：容器或视图根上挂 `VisualState { name: "expanded" <属性覆盖块> }` 与
  `VisualStateTransition { from: "collapsed" to: "expanded" ... }`；激活条件 `when: {{表达式}}`
  —— **必须走 M25 `interp::eval`**，不写第二个求值器。
- [ ] **V2 属性集切换 = 一次批量 `set_widget_attr`**：复用既有下发链与 `attr_value_memo` 同值短路
  （`component/widget/widget_trait.rs:1261`）；**禁止**新起渲染路径或直改 widget 内部字段
  （否则增量脏区与主题回退全破）。
- [ ] **V3 过渡**：状态切换时按 `(from, to, property)` 匹配声明，命中 ⇒ 实例化 `PropertyAnimation`；
  未命中 ⇒ 立即赋值（不得默默吞掉过渡声明，须能在无头测试里区分两条路径）。
- [ ] **V4 隐式动画**：`ImplicitAnimation { property: "height" duration: 200 easing: "outQuad" }`，
  在 `set_widget_attr`（`widget_trait.rs:1202`）写入处拦一刀（有匹配声明 ⇒ 起补间而非直写）。
  **硬约束**：高频写入路径一律不补间 —— `is_high_frequency`（`app/callback_pump.rs:407`）的
  Scroll/Wheel/MouseMove/MouseDrag/Input 引发的赋值**直接赋值**，否则拖动期间补间队列堆积 + 手感抖动；
  **沿用既有分档判据，不另立门**。
- [ ] **V5 与 `{{}}` 绑定的优先级定死**：绑定值优先，状态**只改未被绑定的属性**（绑定属性归 M25·B1
  索引掌管）；同一属性两个写入方并存 ⇒ 必须出诊断而不是隐式覆盖。
- [ ] **V6 五处同步**：①②③④⑤ **全适用**（新增 `VisualState` / `VisualStateTransition` /
  `ImplicitAnimation` 三个 tag，均需 catalog 登记，否则设计器与 `warn_unknown_tag_once` 会判未知 tag）。

**验收判据**

1. 未知状态名 / `from`-`to` 拼错 ⇒ `warn_once` + 退化为立即赋值，**不 panic**。
2. 同一属性同时被绑定与状态覆盖 ⇒ 编译期或首次求值出诊断（钉 V5）。
3. 高频路径**零补间**：拖 Slider 100 帧 ⇒ `ImplicitAnimation` 命中计数为 0。
4. 状态切换后的属性终值 == 直接赋同样值的终值（截图 diff-free，状态不引入渲染差异）。
5. catalog 一致性门禁全绿；`#[state]` 宏既有语义回归（D5 决策不被破坏）。
- [~] 实机：折叠卡片页（collapsed/expanded + 200ms 过渡手感）；按钮 `visible` 切换走隐式淡入。

**边界与不做**：状态继承与多状态叠加、`onEntry`/`onExit` 脚本钩子、状态持久化。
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
> 本段只留未完成项（G2 / G4 / G5 / G6 / G7）；**G1c 演示页 2026-11-11 补齐**、**G3 网格四项增强
> 2026-11-11 交付**、**G1b 自绘容器接入 2026-11-11 交付**（余下 ⑤ 演示页与判据 1 实机重跑两项待验，
> 见下）。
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
  example 常驻测试现 **53 测全绿**（本页贡献 5 条）。裸写 `left|bottom` 的失效形态属 G7、已由
  `composite_gravity_value_requires_quotes` 钉住 ⇒ **不**在页面上写裸版本（那会是「写了不响」的误导示范）。
- [ ] **G2 换行**：`flex-wrap: true` + `line-spacing` ⇒ 属性名**定死为 `flex-wrap`**，与尺寸关键字
  `wrap_content` 在阅读上区分开。**真实成本不在排布循环**，而在容器 `wrap_content` 尺寸估算须按行数
  扩展（`content_size_with_context`，`:1722` 一带的注释正是「历史上 wrap_content 与未写该属性混为一谈」
  的事故现场）⇒ 两处必须同批改，否则多行内容溢出盒子压兄弟件。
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
- [ ] **G4 新增 `StackLayout`**：`current: {{i}}`，**只布局并只渲染当前页**。净收益＝懒渲染 + 无装饰
  （现有 `Tab` 带 tab 条；`BoxLayout` 全量参与布局与绘制，切页即全画）。实现复用 BoxLayout 主体 +
  一层 `current` 过滤，**不新写布局**。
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
- [ ] **G7 词法器放开 `|`**：组合值 `gravity: left|bottom` 当前**必须加引号**才能生效。裸写**不再 panic**
  —— M25·A5 已把 `tokenizer.rs` 的「未识别字符」分支（现 `:297`–`:317`，行号随该文件改动漂移，以
  `Err(_) =>` 臂定位）改为「跳过该非法片段 + `warn_lex_once` 去重告警」（游标由 logos 的 `error()`
  前跳到字符边界，**绝不能再手动 `bump`**，否则会命中 logos 的 `is_boundary` 断言）；后果是
  `left` 与 `bottom` 退化成 `AttrValue::Values(len==2)`，落到 `gravity` 的取值口即「该轴未声明」
  逐级回落 ⇒ 现状态从「炸」变成**写了不响**（静默失效，同样要防）。放开须与 M25·A1 子词法器同批评估
  —— `px|hx|dp|pt|xh` 的 Unit 规则会与 `|` 抢最长匹配。`composite_gravity_value_requires_quotes`
  （`locate.rs`，注释已按现状态改写）常驻钉住「组合值必须加引号」这一结论，改动时它会变红并提醒同步
  `documents/container.md` 的措辞。
- [ ] **五处同步适用性**（G0/G1 已按此执行，实测结果记在下）：G0/G1/G2/G3 的属性**由 locate 泛化消费**
  ⇒ 只进 `UNIVERSAL_ATTRS` + ④⑤，**不进 `ATTRS` 字母序、不建工厂臂、不改组件结构体**（这正是 G0 里
  `align`/`gravity` 被误登记的成因）。**G0/G1 实际落地为**：③ `UNIVERSAL_ATTRS`（加 `justify-content`、
  摘 `border-style`）+ ④ `documents/container.md` + **门禁⑭**（泛化消费属性新增的长期守卫）；
  ⑤ 演示页**已于 2026-11-11 由 G1c 补齐** ⇒ G0/G1 的同步口径就此闭环。**G1b 实际落地为 ④**（同日，
  `documents/container.md` 的适用面 + 不适用清单 + 实现位置三面已改写；两份总表 `ReadMe.md §4.2/§7.7`
  与 `ReadMe-en.md §4.2/§7.6` 同口径同步，并修掉其中一条**从未存在过的**描述 —— 通用属性表把
  `h-align`/`v-align` 写成「layouts: `start/center/end/stretch`」，而实测全仓 `"stretch"` 零消费点）；其 **⑤ 未做**且不能照 G1c 的
  办法做 —— 自绘容器的落位由宿主组件自己的绘制循环产出、`locate` 拿不到，页面测须改成「构造组件后
  断言 widget 位置」那一形态，故登记为该档余项（见下「待实机确认」）。G6/G7 同为泛化消费，
  改 `locate` / 词法器即可，不动五处中的 ①②③；
  G4 新增 tag ⇒ ①②③④⑤ 全适用；G5 在定档后重估。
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
3. G2 换行金标：固定宽子件 + 容器宽 ⇒ **行数、每行 y、`wrap_content` 容器高**三者联合断言
   （钉「尺寸估算同步」这个坑，只测排布等于没测）。
4. ✅ **G3 跨格**（2026-11-11 已交付）：`col-span: 2` 单元宽 == 两列宽 + 1×`space`；`auto-fit` 在容器宽三档取值下列数正确且**不除零**。
   实测：320×220 / `columns: 3 space: 10` ⇒ 单元 100×66.6667，故 `col-span: 2` 件宽恰 **210 = 2×100 + 1×10**、
   `row-span: 2` 件高 **143.333 = 2×66.667 + 10**（金标 `grid_col_span_merges_cells_by_two_tracks_plus_one_space`）；
   `auto-fit` + `min-cell-width: 100` + `space: 10` 三档容器宽 300/500/800 ⇒ 列数 **2/4/7**（格宽 145/117.5/105.714），
   四条退化各测一次（宽 50 ⇒ 1 列、`min-cell-width: 0px` ⇒ 整个 auto-fit 视同未声明、`auto-fit: false` ⇒ 忽略 min、
   `width: 0px` ⇒ 1 列且格宽 `is_finite()`）⇒ 全路径 `cols ≥ 1`，**无除零**
   （金标 `grid_auto_fit_derives_column_count_without_zero_division`）。
5. G4 懒渲染：N 页 `StackLayout`，`current` 切换 ⇒ 非当前页**不进布局、不进 render**（计数 hook）；
   并定死「切走的页 widget 实例存活还是重建」——**建议存活**，否则 `TextField` 输入态会丢（写进文档）。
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
       （G1 的 `slack < 0` 金标只钉住布局侧不位移，不等于置位），换行那一档随 G2 一并处置。
- [~] 实机：响应式表单页（`flex-wrap` + `justify-content` 随窗口缩放）、四页 `StackLayout` 切换手感。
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
- [~] **G1b 余项 · ⑤ 演示页**：G1c 那套「把页面 DSL 喂给 `locate`」的页测形态对本档不成立
  （自绘容器落位出自宿主组件绘制循环，`locate` 拿不到）⇒ 需新增「构造组件 → 断言 widget 位置」的
  页面侧金标与一张可视页；本轮只交付了无头 11 条金标 + ④ 文档。
- [~] **G1b 余项 · 判据 1 实机重跑**：`scripts/verify_layout_parity.ps1` 依赖 Windows GUI 会话
  （`EnumWindows` + `BitBlt`/LockBits），本轮工作环境为 macOS 且本机无 `pwsh` ⇒ **未重跑**，
  实机读数仍停留在 G3 之后那次（上方 `[x]` 条）。无头侧由 ①② 两点覆盖。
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

## M33 · 键盘导航、声明式动作与无障碍最小集（P1）——待开工

> **触发来源**：QML `Tab` 焦点链 / `Shortcut` + `Action`、Qt 的无障碍桥接（盘点 P1 档）。
> **一句话目标**：Tab 键焦点链 + 可复用的 Action/Shortcut 声明 + 屏幕阅读器**最小语义数据面**。
> **优先级依据**：P1 —— 桌面可用性硬缺口（键盘完全走不通），且无障碍是合规前置。
>
> **现状核实（2026-11-10）**
> - **有聚焦态、无焦点链**：`app/app.rs:2002`–`:2004` 有 `blur_focus_for_overlay_press` 与按 blur 触发的
>   表单校验（`run_form_validation`），但**无** `tab_index` / `next_focus` / 焦点序遍历（零命中）⇒ 净新增。
> - 快捷键体系已在基线内 ⇒ **Action 只做「把已有快捷键 + 回调聚成可复用声明」**，不新造按键派发器。
> - 无障碍全仓零命中（`accessib` / `a11y` / `role` / `VoiceOver`）⇒ 净新增。

- [ ] **K1 焦点链**：`focusable`（**可聚焦件白名单写死在文档里**，不靠猜）+ `tab-index` +
  容器内 Tab / Shift-Tab 遍历（仅可视 & enabled & 非 hidden 进链）；焦点可见样式（focus ring）
  **走主题色**，不硬编码颜色。
- [ ] **K2 模态焦点域**：`Dialog` / `Popup` / `Drawer` 打开时焦点**封闭在其内**（遮罩已有，缺焦点约束），
  关闭后**归还**打开前的件 —— 含嵌套 Dialog。**这是本条最容易漏的回归点**，判据单列。
- [ ] **K3 声明式 Action**：`Action { id: "save" text: "保存" shortcut: "ctrl+s" on-trigger: ... }`，
  消费点 `Button` / `Menu` / `ToolBar` 用 `action: "save"` 引用 ⇒ 一份定义多处复用；
  快捷键注册**复用现有表**；重复 `id` ⇒ 诊断。
- [ ] **K4 无障碍最小集（只做数据面，不做平台桥接）**：`accessible-name` / `accessible-role` /
  `accessible-hidden` 三属性 + 公开查询门面 `query_accessibility_tree(view_id) -> Vec<A11yNode>`。
  **显式声明边界**：Windows UIA / macOS AX / Linux ATK 各是独立里程碑量级，本条**不含**。
- [ ] **五处同步**：K1/K4 属性 ⇒ `UNIVERSAL_ATTRS`（`draggable` / `drop-target` / `stop-propagation`
  已是同族先例）+ ④⑤；K3 新 tag `Action` ⇒ ①②③④⑤ 全适用。

**验收判据**

1. Tab 序：8 件混合容器页面，Tab/Shift-Tab 遍历序列与 `tab-index` 覆盖结果一致；不可聚焦件不在链上。
2. **模态封闭与归还**：Dialog 打开 → Tab 出不去 → 关闭后焦点回到打开前的件（嵌套两层 Dialog 各测一次）。
3. Action 单定义三消费：同一 `action: "save"` 在三处触发的是**同一 handler 与同一快捷键**。
4. A11y 树查询：结构 / 可见名 / role 正确；`accessible-hidden` 件不进树；disabled 件带状态位。
5. **键盘可达性回归**：所有 example 交互页的主路径可用键盘完成（脚本化按键序列 + 无头状态断言，
   消费 M37·W4 的门面 —— 两条互为验收依赖，开工顺序见本批末尾）。
- [~] 实机：VoiceOver（mac）/ 讲述人（Win）能否读到 `accessible-name`（预期「部分可达」，
  原生桥接不在本条）。

**边界与不做**：不做完整平台无障碍桥接；不做焦点动画与焦点管理可视化编辑；不做方向键网格导航
（Table/Tree 已有局部行为，通用化列后项）。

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

## M35 · 文本能力补齐（P2）——待开工

> **触发来源**：用户诉求（designer《框架改造与待确认能力.md》§2.3 记录的 emoji 不落地）+
> QML `FontLoader` / `Text.elide` / `horizontalAlignment` 与 RTL（盘点 P2 档）。
> **一句话目标**：字体回退链与内联图标、RTL/bidi、**通用**省略号与最大行数、对外文本测量 API。
> **优先级依据**：P2，但 §2.3 是**已知用户体验缺口** ⇒ 本批 P2 里建议最先开工。
>
> **现状核实（2026-11-10）**：`rich_text.rs` 头部注释明确「不依赖 emoji」；`elide` / `max-lines`
> 零命中（各件局部处理，口径不一）；无 `direction` / `rtl` / bidi；**无对外测量 API**，但内部已有
> `content_size_with_context`（`locate.rs:1722` 一带）⇒ 对外 API **必须复用它**，不新写第二套估算
> （那里的注释记载了"wrap_content 与未写属性混为一谈"的历史事故）。

- [ ] **P1 字体回退链 + 内联图标 run**：`font-family: "PingFang SC, Noto Sans CJK SC, sans-serif"`
  逗号回退 + 系统字体枚举 + 把 emoji / 图标字体**按 run 切段**渲染（缺口来自 §2.3）。
- [ ] **P2 通用省略号与行数**：`elide: start|middle|end` + `max-lines: n`，**统一**到 Label / Text /
  Button / Tab 页签 / Table 单元格 / List 行（现状是各件局部实现且行为不一致）。
- [ ] **P3 RTL/bidi**：`direction: rtl` + 段落级镜像；布局镜像由容器 `direction` 驱动，文本 bidi
  只承诺「能显示不破坏」，**不承诺复杂脚本**。
- [ ] **P4 对外测量 API**：`measure_text(text, style, max_width) -> (w, h)` + 尺寸自适应钩子，
  供用户自绘与 `wrap_content` 调试；**走 `content_size_with_context` 同一出口**。
- [ ] **五处同步**：P2/P3 属性 ⇒ `UNIVERSAL_ATTRS` + 各件文档（④，多个文件）+ ⑤；P4 是 API 面 ⇒
  core 门面 + 文档；P1 涉及字体资源面 ⇒ 与 M12「Web 字体外置」归档口径对齐。

**验收判据**

1. 回退链金标：给含缺失字形的字符串 ⇒ 逐字体尝试、最终落到可用字体且**不 panic**；
   **必须覆盖 wasm 端**（`platform-web/src/web_asset.rs:22` 注释记载了 `no default font found` panic 事故）。
2. `elide` 三档 × `max-lines` 组合：固定宽度下断行数与末行省略号位置（含中英混排、含 CJK 标点
   不误断行）。
3. **测量一致性**：同文案同宽度，`measure_text` 高 == 布局实际高（钉 P4 复用同一出口）。
4. RTL：镜像后 hit-test 与滚动边界正确（`ScrollView` 起始方向），无负坐标越界。
- [~] 实机：emoji / 图标字体在四端（含 M12 的 wasm 字体外置通道）落地对照截图；RTL 页面走查。

**边界与不做**：不做完整 Unicode bidi 算法与连字 shaping（需引入 rustybinder / harfbuzz 量级依赖，
与「零 C/FFI」冲突，须单独拍板另立条目）；不做富文本编辑能力增强；不做字形缓存重构（M12 已收口）。

---

## M36 · 应用级能力补齐（P3）——待开工

> **触发来源**：Qt `Translations` / `Qt Settings` / `SystemTrayIcon` / 命令行与单实例（盘点 P3 档）。
> **一句话目标**：i18n + 设置持久化 + 系统托盘与 OS 通知 + 命令行参数与单实例。
> **优先级依据**：P3 —— 都是"发布才需要"的能力，不阻塞开发期体验；但 N1（i18n）与 M25 函数白名单
> 有耦合，**改动面小可搭车**。
>
> **现状核实（2026-11-10）**：i18n / `tr` 零命中；Settings 持久化零命中；托盘零命中；
> **注意** `documents/notification.md` 是**应用内**通知组件，与系统通知不是一回事；
> `std::env::args` / 单实例锁零命中。**已有**文件对话框 / USB / 相机 / 麦克风 / 网络
> （M17 / M13 / M6 / M14 交付）⇒ 本条不碰这些。

- [ ] **N1 i18n**：`tr("确定")` 视图方法 + `locales/{lang}.toml` 资源 + 语言回退链 +
  DSL `{{tr("key")}}` / `{{tr_fmt("hi", [name])}}` ⇒ **只需扩 M25 函数白名单两项，不新造模板引擎**；
  另需设计器「抽取待译串」列表能力。
- [ ] **N2 Settings 持久化**：`Settings { name: "app" ... }` 声明式键值 → 平台配置目录
  （路径口径与 designer `project.rs` 既有持久化一致）；写盘**节流 + 原子替换**（不留半截文件）。
- [ ] **N3 系统托盘 + OS 级通知**：托盘仅桌面两端（菜单 / 气泡 / 最小化驻留）；OS 通知四端各走原生
  （Win Toast / mac 现代通知 API / Android 通知渠道 / web 需用户授权）。
  **Linux 桌面不在四端内 ⇒ 显式标注不适用**，不得留"应该支持"。
- [ ] **N4 argv 与单实例**：`app_main!` 前置解析（`--` 透传 + 框架侧保留 `--hy-*` 前缀）+
  单实例（已有窗口则激活并把 argv 转给首实例）；**web / Android 语义不适用 ⇒ 文档写死不适用**，不硬做。
- [ ] **五处同步**：本条多数不改 DSL 属性面 ⇒ 主要是 core 门面 + 平台层 + ④⑤；
  N1 的 `tr` 需动 M25 函数白名单表（③④适用）。

**验收判据**

1. i18n：切语言后已渲染文本**全部更新且不重建视图**；缺失 key 回退源串（不出现空文本）；
   wasm 端资源内嵌的体积增量有数字。
2. Settings：写入中途被 kill 后文件仍可解析（原子性判据）；键类型往返一致。
3. 托盘 / 通知：**四端各自「可用 / 降级 / 不适用」三态结论写进文档并各有取证**，
   不许出现未经核实的"支持"。
4. 单实例：二次启动不新窗、argv 转给首实例；异常退出残留锁文件能**自愈**。
- [~] 实机：mac / Win 双端托盘菜单与通知；Android 通知渠道权限流程。

**边界与不做**：不做数据库 / SQL 接入（用户未选，且属独立能力域）；不做插件热加载；
不做多窗口工作区持久化。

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

## M38 · 渲染合成收尾（P2）——已关闭

> R1（rail 与内容 overlay 覆盖顺序，定案 = overlay 压 rail，对齐 `render_dirty_window` 三个 overlay 增量分支）
> 代码交付 + 实机对照截图已验（example 门控演示页 `ui/ac/rail_overlay_demo` + `scripts/verify_rail_overlay.ps1` `[PASS]`）；
> R2（子件越界徽标裁剪区扩展）经源码核实无其它容器接入点、登记不做。整章归档 →
> [RoadmapFinished · M38](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)；详见下方「已关闭里程碑（指针）」。

---

## 已关闭里程碑（指针）

> 以下里程碑**已全部关闭**并交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)；
> 各里程碑余项销项明细见 [2026-11-09 全量关闭记录](RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)。

- **M38 · 渲染合成收尾（P2）** → [归档](RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)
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
