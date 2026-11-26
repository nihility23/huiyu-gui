# Huiyu GUI Roadmap

> 本文件为路线图总索引；**M29 · 布局能力补齐已于 2026-11-20 整章关闭并归档**（2026-11-10 点名开工，
> G0 / G1 / G1b / G1c / G2 / G3 / G4 / G7 交付归档；**G5** 别名由用户拍板「不做」、三条证伪证据升为长期定案；
> **G6** `opacity` 按拍板覆盖面「全量覆盖（含内层件独立生效）」当日交付、四道门禁全绿 ⇒ 十档全清）——
> 依维护规则第 4 条整章移出正文区，一行链接见文末[「已关闭里程碑（指针）」](#已关闭里程碑指针)，
> 交付明细见 [RoadmapFinished · M29 第三批与整章关闭](RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)；
> 本批次此刻仍在册的里程碑为（**2026-11-21 清理批次**：M26 / M39 两条的真机腿已**全部 `[x]` 销项**
> ⇒ 依维护规则第 4 条整章关闭并移出，登记见文末[「已关闭里程碑（指针）」](#已关闭里程碑指针)，
> 章身原文见 [RoadmapFinished · 已关闭项的外移归档（2026-11-21 清理批次）](RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-11-21-清理批次) ⑤ / ⑥ 组）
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
> **M87 · rail 常驻层运行期按页显隐**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §43 建议 1）：
> 门控从三层扩为四层（运行期显隐 ＞ 窗口级 ＞ DSL ＞ 进程级名单），新增即时显隐 API
> `global_api::set_persistent_visible(window, view_id, visible).await`——登记覆盖后当场复用
> `relayout_persistent_layers` 完成内容内缩重排 + rail 落位，末尾按 M15·C3 口径请求全量渲染清残影；
> 覆盖随窗持久、`destroy_window` 自动回收。门禁：`cargo test -p huiyu-gui-core --lib` 全绿
> （新增 `runtime_visible_override_beats_all_policy_layers` / `set_persistent_visible_api_flips_gate_per_window_view`）；
> 文档见 `documents/application.md` §2.2；建议 2（rail `.ui` 的 `visible` 绑定驱动）已由 **M89·H45** 交付，见下一条。
> **M88 · 集合绑定赋值即自动标脏（廉价指纹 diff）**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §44 建议 1）：
> `#[view_impl]` 宏为每个 `Vec<T>` 绑定字段生成 `(len, 首行键)` 廉价指纹（不 clone 整表；Select 类取
> `label\u{1f}value`、其余取 `TableItemData::key(首行)`，键通道与回灌通道同源），回调收尾在
> `view_dirty_fields` 读数入口把指纹 diff **并档**进脏集——手动脏恒取并集、自动 diff **永不**产生整轮跳过、
> 存在指纹判不了的名单外绑定字段时退回全量（正确性优先）；快照提交与 `clear_dirty` 同落点（回灌确实做完
> 才推进，早退轮不固化）。门禁：`cargo test -p huiyu-gui-core --lib` ⇒ 1006 passed / 0 failed
> （新增 `collection_diff_merge_never_introduces_silence` / `auto_dirty_fingerprint_promotes_and_commits_at_the_right_spots`）；
> 文档口径已订正（`binding_expression.md` §10 / `view.rs` / 宏 `mark_dirty` doc：`mark_dirty` 退化为可选的
> 强制节流 / 补漏手段）；建议 2（更细粒度 diff）与建议 3（响应式 setter）**未做**（§44 定案不做），
> 业务侧 35 处手打 `mark_dirty` 的回退属 ecg-mis 侧动作，维持 advice §44 开放。
> **M89 · rail 常驻层显隐的数据驱动绑定（`rail-visible`）**（P2，**2026-11-20** 立项并**同日交付**，闭环 advice §43 建议 2）：
> `Window` 根新增 DSL 绑定属性 `rail-visible: {{表达式}}`（别名 `rail_visible` / `persistent-layer-visible` /
> `persistent_layer_visible`；**只接受绑定形态**，布尔字面量与双引号串按未声明处理，免得形态写错被当成恒真/恒假
> 悄悄改掉显隐默认），入 `WindowConfig.rail_visible` 时统一归一为带 `{{}}` 的原文。绑定**不是第五层门控**，而是
> ⓪ 层 `RUNTIME_VISIBILITY` 的**第二个写入者**（与 M87·H43 的即时 API 同层同表）：值翻转才写表并复用
> 「`relayout_persistent_layers` 重排 + 全量重绘」，同值一次不动（边沿触发）。取值走 `View::get_field` 与新增
> `View::collection_row_count` 双通道——派生宏对 `Vec<T>` 的 `get_field` 恒为 `None`，故 `{{table_items}}` 由宏生成的
> `__hyui_collection_len` 回报行数；真值判据 `interp::truth_of_text` 与表达式内同档（`"0"` 假、`"0px"` 真）。
> 两处接线：`build_view_content_with_persistent_inset` 头部**只登记门控、不重排**（防递归重建），
> `callback_pump::run_round` 收尾 `sync_rail_visible_binding`（翻转即重排）；未用到该特性时靠 `HAS_RAIL_BINDING`
> 原子护栏零成本早退。求值口径比绑定重放**严一档**：引用到既不可读为标量、也不在集合名单的字段 ⇒ 判为失败并
> **冻结门控**（去重 warn），避免拼错字段名让 rail 凭空收起。删掉 DSL 那一行 ⇒ 条目摘除**并跨窗回收**该页的运行期
> 覆盖，判定交还三层策略（否则「改了 .ui 也不生效」换个形态复发）。门禁：`cargo test -p huiyu-gui-core --lib` ⇒
> **1011 passed / 0 failed / 4 ignored**（新增 `rail_visible_binding_flips_only_on_value_change` /
> `rail_visible_row_count_and_comparison_forms_agree` / `rail_visible_eval_failure_freezes_the_gate` /
> `rail_visible_wiring_is_inert_without_declaration` / `rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`）；
> `cargo test -p huiyu-gui-ui --lib` ⇒ 127 passed（新增 `truth_of_text_shares_the_expression_gradation`）；
> `cargo check --workspace --all-targets` 零 error 零 warning。文档见 `documents/container.md`（新增
> 「常驻层显隐绑定（rail-visible）」小节）、`application.md` §2.2（⓪ 层两个写入者）、`binding_expression.md` §3·§9；
> `rail-visible` 由 locate / `WindowConfig` 泛化消费，依 flex-wrap 先例**不进** catalog `ATTRS` / `UNIVERSAL_ATTRS`。
> 无头判据钉的是「门控翻转 + 重排被发起」；真机手感已于 **2026-11-20 走查通过**（ecg-mis `case_manage.ui` 声明
> `rail-visible: {{case_rows}}`，像素三态读数：显示态 band 0.86 / 末条蓝行 48 / 内容首行 y=50，收起态 band 0.00 /
> 内容首行 y=0，12 次翻转零漂移、同帧双判据 8/8 无撕裂帧、rail 带下方死带 0px、单帧成本 18ms 与 30-50ms），
> 读数与结论见 `advice-finished.md` §43 修复进展第 8 项，工装为 `scripts/verify_rail_visible.ps1`。
> **M91 · advice §45 / §47 / §50 建议落地批次（布局语义分叉 + Image 缺省铺底 + 导航静默）**（P2，
> **2026-11-20** 立项并**同日交付**，子项 **H46–H50**）：
> **H46**（§45 建议 1）`flow_child_size` 的 `width` 零值分支补读子件自身 `weight` ⇒ 横排主轴
> `width: 0 + weight: N` 与纵轴同为「余量 × N ÷ ΣN」（此前只除以 ΣN，三栏 `25/50/25` 各领行宽 1%）；
> **未写** `weight` 的 `width: 0` 仍走改造前均分算式（零回归护栏，`locate_component` 的
> `has_weight && is_width_zero` 回收条件不接手 ⇒ **建议 1 的完整收敛未做**，如实登记）。
> **H47**（§45 建议 2）新增 `LayoutContext::slot_resolved`（仅流式摆放循环与 `calculate_box_layout` 置真）
> + `is_percent_declared` ⇒ 百分比子件**只求解一次**（此前父解成槽位、子件自绘又拿槽位折一遍，
> `50%` 变 1/4 栏宽）；root / `Window` / `Form` / `GridLayout` / `PathLayout` / 行模板等入口一律 `false`
> ⇒ 逐位不变。**H48**（§45 建议 3 短期档）`is_bound_text_declared` + `warn_bound_wrap_once` +
> `BOUND_WRAP_WARNED` ⇒ 「绑定文本 × `wrap_content`」的常量兜底（Label 100 / Button 80）由静默失效改为
> 进程级去重点名告警；**完整解未做**（布局层是只读 DSL 树的纯函数，拿不到运行期模型值，需一条
> 「绑定值下发到布局期」的架构通道）。**H49**（§47）`Image::render` 背景矩形改为
> `background_color.is_some() || decoded_ref.is_none()` ⇒ 位图就绪且未声明背景时不再铺框架内置深灰
> （图标切图的一圈灰底消失，业务侧 `background-color: transparent` 绕过可删）；解码未完成前照旧铺占位底，
> 故大图切换不闪父容器背景。**H50**（§50 建议 1）`is_view_registered` + `warn_unregistered_view_once` 接在
> `navigate_to_view` 的前置判定处 ⇒ 未登记工厂的 `ui_name` 不再静默返回 `None`，改打 `M91·H50:` 点名 warn
> （判定顺序与 `create_view` 逐字一致：`VIEW_FACTORY_REGISTRY` ∪ `CONTENT_VIEWS`，空串判假）。
> 门禁四道全绿：`cargo test -p huiyu-gui-core --lib` ⇒ **1031 passed / 0 failed / 4 ignored**；
> `cargo test --workspace` ⇒ core **1073 passed / 0 failed / 8 ignored**、ui **131 passed / 0 failed**、其余
> 各 crate 全 0 failed；`cargo check -p huiyu-gui-example --target wasm32-unknown-unknown` 与
> `cargo check --workspace` 均 exit 0。文档同步：`documents/container.md`（`weight` 说明、尺寸单位表、
> 新增「百分比只求解一次」与「`wrap_content` 遇到绑定文本」两小节、六条规则权重行、常见问题三条、实现位置三行）、
> `documents/image.md`（`background-color` 行与代码注释、新增「背景铺底的时机」小节）。
> **同日补真机腿（桌面腿，2026-11-20）**：`scripts/verify_m91_flow.ps1` 用框架保留位
> `--hy-start-view=ui/ac/m91_flow_probe` 首帧直落夹具页（不动启动中心 ⇒ 不影响其它腿写死的入口坐标），
> **26 项判据全绿 / exit 0**：三栏 `weight: 25/50/25` 与 `25%/50%/25%` 各自实读 **250/500/250**、缝隙 0.0、
> 跨距 1000.0，像素分界正好落在 `x+247 → x+253` 之间；224×80 透明四角胶囊切图画在 112×40 框内，
> 未声明背景的左枚四角 `(255,255,255)`（到旧缺省底 `(45,45,50)` 的 L1 距离 **625**）、显式声明
> `#f56c6c` 的右枚四角 `(245,108,108)`；绑定文本 + `wrap_content` 实宽 **100**、日志 `M91·H48:` 恰 1 条；
> 真实鼠标连点两次「导航未登记视图」只出 **1 条** `M91·H50:`、九件读数逐字不变、顶层窗口数 1。
> 图证与读数表见归档章「真机腿销项」一节（工件目录 `target/m91/leg/`）。仍未覆盖：§47「大图切换不闪底」
> 与 H48 的完整解（按真实字符串量宽）。
> **四道门禁随之复跑**（示例 app 新增夹具页 ⇒ workspace 测试计数变化）：core `--lib` 1031 / 0 / 4 不变，
> `cargo test --workspace` ⇒ core **1073 / 0 / 8**、ui **131 / 0**、example **95 → 98 / 0**
> （新增三条 `m91_flow_probe` 接线断言）、其余各 crate 0 failed；wasm 与 `cargo check --workspace` 均 exit 0
> （日志 `target/m91/gates/`）。外部台账 `advice.md` §45 第 5 项 / §47 第 4 项 / §50 第 5 项的
> 「本节维持开放」已改写为「真机复拍已跑」，各节仍各自保留未覆盖的那半笔。
> **顺带修掉一处与本批无关的既有单测竞态**：`scrollview.rs` 的 `CHILD_COAT_STATS` 原为进程级
> `AtomicU64`，而记账表 `CHILD_COAT` 是线程局部 ⇒ `cargo test --workspace`（feature 统一后 core 测试二进制
> 从 1035 条涨到 1081 条）并行档下 `different_bg_never_skips` 会被别的线程掺进 `skipped` 笔数而稳定假失败
> （`--test-threads=1` 即绿）；计数改 thread_local `Cell<u64>` 后两档皆绿，**生产逻辑零改动**。
> 本批未开工：§46（Table 选中行）、§48（Tree 四约束）、§49（`ScrollView` padding 多值）、§50 建议 2/3。
> （**2026-11-21 注**：上句里的 §46 / §48 / §49 已由次日的 **M92** 批次交付（见下段），§50 建议 2/3 仍未开工
> ⇒ 按铁律不删原文、只在此标注。）
> 交付明细与读数表见归档章
> **[RoadmapFinished · advice 驱动批次 M91](RoadmapFinished.md#advice-驱动批次-m912026-11-20-交付已交付部分)**。
> **M92 · advice §46 / §48 / §49 建议落地批次（padding 两套答案 + Tree 行模板 Image + Table 当前行）**（P2，
> **2026-11-21** 立项并**同日交付**，子项 **H51–H53**）：
> **H51**（§49）`padding` 的读点收口到**唯一出口** `layout_util::padding`（→ `locate::get_padding`）——
> `ScrollView::get_container_padding` 原是第二份私有实现（四边只认连字符写法、简写只认单个
> `AttrValue::Number`，遇 `Values` 恒 `None`）⇒ `padding: 24px 12px 12px 12px` 与四边 `padding-*` 在滚动容器内
> **静默丢成 0**，同一份声明在顶层容器却生效；`calc_grid_child_positions` 的「读单值再两侧对称」同批改读四值。
> 同类分叉两处一并收口：`Table::cell_tag_hpad`（只认单个数字、其余落回缺省 10）、`Popup` 工厂臂（只匹配
> `AttrValue::String` ⇒ catalog 登记了的 `padding` 怎么写都不响）。**唯一行为差异**是负数简写折回 0，
> 未声明恒 `(0,0,0,0)`、单值档逐位同前。**H52**（§48 建议 1）`render_item_with_template` 的分派表新增 `Image` 档
> （此前落 `_ => {}` 静默不画）：`src` 支持 `{{field}}` 逐行插值、四道早退一笔不画、Contain 等比后槽内居中、
> 位图走 `get_or_load_icon`（含失败负缓存）。**H52 余项**：取证时发现的相邻缺陷——自动节点图标让绘制右移
> `16+6=22` 而命中侧 `content_start_x` 漏了该段 ⇒ 新增 `node_icon_room(path)` 按同判据补回（绘制与命中不再各说一套）。
> **H53**（§46 建议 1 + 3）`Table` 补齐对外入口：DSL `selected-row`（含 `none` 清空与 `{{}}` 绑定重放）+
> `set_selected_row` / `clear_selected_row`（越界忽略、不夹取、不自动滚动、不派 `@click`，与
> `List::set_selected_index` 同口径），首次覆写 `Widget::set_attr`（只认该键、其余回落 `widget_common_attr`，
> 且幂等无副作用）；程序化选中与鼠标点击走 `draw_row_background` 的**同一条**渲染分支 ⇒ 建议 3 成立。
> 顺带把 M41·R1 那句「已绑 `selected-row` 者不认领」的注释变成事实。
> 门禁四道全绿：`cargo test -p huiyu-gui-core --lib` ⇒ **1116 passed / 0 failed / 4 ignored**（基线 1095 ⇒ **+21**，
> 与本批新增判据逐条对上）；`cargo test --workspace` ⇒ core **1158 / 0 / 8**、ui **135**、designer **113**、
> example **107**、其余各 crate 全 0 failed 且**逐位不变**；`cargo check -p huiyu-gui-example
> --target wasm32-unknown-unknown` 与 `cargo check --workspace` 均 exit 0，**无新增告警**（日志 `target/m25r/`）。
> 文档同步（依「只改已有属性语义 ⇒ 动 ③④⑤」）：`catalog.rs` `Table` 的 `ATTRS` 加 `selected-row`、
> `documents/container.md`（H51 单一出口 + 常见问题 + 实现位置）、`documents/table.md`（「当前行」小节 + 两张表）、
> `documents/tree.md`（行模板支持标签的**逐条可对代码**名单 + `icon` 双画陷阱）、演示页 `ac/table.ui` +
> `ac/tree_item.ui` + `src/view/all_components.rs`。
> **本批未开工 / 不做**：§46 建议 2（`:selected` 伪类）判为**不做**（需四处表联动扩词汇，且等价路径已具备）、
> §48 建议 2-4、§50 建议 2/3（沿用 M91 余项）、`Popup.padding` 仍是单值字段、`sort-column` / `group-column`
> 全仓零消费点（顺带查出，只登记未填）、**`ScrollView` 标签自身的 `padding` 至今仍是 no-op**（回写 advice 台账时
> 查出：组件无 padding 字段、catalog 的 `ScrollView` 行未登记、工厂臂 `widget_trait.rs:18531-18591` 一个字都不读，
> 且直接子件被包成合成 `VLayout` 时只塞 `space` 不继承 `padding` ⇒ 与 §49 标题说的「只认单值简写」是两件事，
> 本批未填）；**真机腿未跑** ⇒ 三条一律只有无头判据，归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。
> 交付明细、判据表与「边界与不做」见归档章
> **[RoadmapFinished · advice 驱动批次 M92](RoadmapFinished.md#advice-驱动批次-m922026-11-21-交付已交付部分)**。
> **M93 · 性能对照夹具页与 M92·H51 现场（M31 判据 1 的同页对照腿）**（P1，**2026-11-21** 按取证结论开工并
> **同日交付**，子项 **H54–H55**；**非 advice 批次** ⇒ 外部台账本轮零回写）：
> **H54** 先开只读出口再建页 —— `List` / `Tree` / `GridView` 三家同名
> [`virtual_stats() -> VirtualStats`](RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)
> （`list.rs:1564` / `tree.rs:1796` / `grid_view.rs:297`）把「本帧走了几行 / 首行是谁 / 内容多长」对外可读，
> 而**不新增第二份算式**（M31 硬约束：可视区间只许 `virtual_view::visible_range` 一处算式 ⇒ 消费侧禁止自估）；
> 夹具页 `huiyu-gui-example/assets/ui/ac/m93_perf_probe.ui` + `src/view/m93_perf_probe.rs` 一页摆下
> **100 行 / 10 000 行 List + 50×100=5 000 叶 Tree + 2 000 项 GridView**（① – ④ 段）与**多值 `padding` 三档 +
> `ScrollView` 标签反例**（⑤ 段，即 M92·H51 欠的那个现场），5 段 × 40 帧深滚采样；④ 文档三份各加
> 「结构读数出口 `virtual_stats()`」一节；**不进 `launcher.ui`**，走保留位 `--hy-start-view` 首帧直落。
> **H55** = 该页的 M90 桌面腿**第八批**（`scripts/verify_m93_perf.ps1`，**47 项判据全绿**）：结构 / 分段帧时 /
> 前后内存 / padding 几何 + 像素四条通道全部取到真机读数 —— 万行 `walked=6`（100 行为 4）、
> `list_big_deep` p50 **1.61ms** vs 参照档 `list_small` p50 **1.54ms**（同量级）、5×40 帧深滚后 ws **+5.7MB**、
> 线程数不变；H51 一档坐实「上下档**吃进容器高**（`pd_h_box` 62=26+24+12）但 `HLayout` 把子件**纵向居中**
> （`dy=18`）」⇒ **就地订正 M92 归档章**「横向流不吃上下档」的措辞边界，并按实测重写判据（`box.h − child.h`）。
> 门禁四道全绿：core `--lib` **1119 / 0 / 4**（M92 基线 1116 ⇒ **+3**，三条 `virtual_stats` 金标）；
> `cargo test --workspace` ⇒ core **1161 / 0 / 8**、example **107 → 113（+6 演示页金标）**、其余逐位不变；
> wasm 与 `cargo check --workspace` 均 exit 0，**无新增告警**（③ 仍只有 `app/stall_hook.rs` 两条既有 dead-code）。
> **如实登记的偏差**：M31 原文要的「**与改造前**同页对照」**永远取不到**（D1 已合入、无回退开关、基线从未采过）
> ⇒ 改按「**同页不同量级**」这一**替代判据**执行；`perf|render.incr` 是单帧增量成本**不是帧间隔**
> （页侧心跳 `LoadingTick`≈33ms ≠ vsync）；`list_big_top` 段 p95 **5.47ms** 有一次性首帧长尾（只登记不粉饰）；
> 屏幕捕获通道在本机会**瞬时全尺寸罢工**（连 64×64 都抛「句柄无效」）⇒ 脚本按**能力预检 + 判据降级**处置，
> 并把 PostMessage 点击兜底落地。交付明细、判据表与读数表见归档章
> **[RoadmapFinished · M93](RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)** 与
> **[RoadmapFinished · M90 桌面腿第八批](RoadmapFinished.md#m90--真机测评桌面腿第八批销项m93-对照页与-m92h51-现场2026-11-21)**。
> **M94 · advice §51 / §52 建议落地批次（Dialog 内置按钮观感与可配面 + 跨视图刷新通路）**（P2，
> **2026-11-21** 立项并**同日交付**，子项 **H56–H60**）：
> **H56**（§51 建议 1 + 3）Dialog 内置「确定 / 取消」的**几何单一真源 + 量宽居中**——改造前绘制侧与命中侧
> 各写一份 `x+width-160` / `x+width-80` / `y+height-45`、文字起点是字面量 `box_x + 10`（用户实拍「确定」
> 明显靠左的成因）。现收口为 `Dialog::button_slots`（绘制与命中同取它）+ `centered_text_x` + `centered_text_y`
> 三个出口，**缺省档逐位等于改造前**（`bw=70` ⇒ 槽位不变），只动「文字在槽内怎么摆」；居中算式
> `box_x + (bw − get_text_width) / 2` ⇒ 14 号两个 CJK 字起点 `+10` → `+21`，纵向 `box_y + (30 − 字号) / 2`
> ⇒ `+7` → `+8`（**本批唯一观感变化**）。**建议 3 的兜底刻意回落旧算式**：测量值非有限 / `≤ 0`（无头与桩
> 渲染器）/ 宽出槽位三种情况一律取 `DIALOG_BUTTON_LEGACY_PAD = 10` ⇒「修居中」不给量宽不可用的后端添新错位。
> 顺带一处收缩护栏：面板宽 < `2×70+20` 时按 `fit = (width − 20) / 2`（下限 40）收窄按钮而非画到框外。
> **H57**（§51 建议 2）内置按钮 chrome 开放为**六项 DSL 属性** `confirm-text` / `cancel-text` /
> `button-width` / `button-font-size` / `confirm-color` / `cancel-color`（颜色与 `Button` 共用
> `gradient_util::resolve_paint`、两颗各自独立）⇒ **五处同步** ①字段 + 生效值出口 / ②工厂臂 /
> ③`catalog.rs` Dialog 行 / ④`documents/dialog.md` / ⑤演示页 `ac/all_components.ui` 的 Dialog 块；
> 缺省不写仍是「确定 / 取消」+ 70×30 + 14 号 + 主题色 ⇒ 存量 12 处 `show-buttons: true` 页面**零观感变化**。
> **H58**（§52 建议 1）跨视图类型识别口与读写门面：`View::as_any()` / `as_any_mut()`（**trait 缺省 `None`**
> ⇒ 手写 `impl View` 的存量视图零破坏，`#[view_impl]` 宏代生 `Some(self)`；advice 原案的 `&dyn Any` 改成
> `Option` 是为了让「没提供类型识别」成为**可读的第三种失败**而非 panic）+ `global_api::with_view::<T,_,_>` /
> `with_view_mut::<T,_,_>` / `view_id_by_ui_name`，失败分三档 `ViewAccessError`（`NotRegistered` /
> `NoTypeIdentity` / `TypeMismatch` —— §52 抱怨的正是「拼错一半就是静默不刷新」）。`with_view_mut` 取锁用
> **`lock().await`（必达）**而非 `try_lock` 让路（改数据属「结果不可丢路径」）；就地写明 **ABBA 锁环警告**
> 与两条规避；改完模型**不自动回灌**，刷不刷由调用方决定。**H59**（§52 建议 3 + 4）
> `global_api::request_view_update(view_id) -> bool` 把那条未成文时序收进框架：① 先顶门
> （`try_lock` 注册表后 `request_full_render()`，拿不到就让路）② 再 `request_redraw_dirty_for_view`——
> **顺序反了**会被 `render_dirty_window` 开头的「全 `no_dirty` 即 `return`」挡在收尾之前，症状正是
> 「数据明明改了、屏幕不更新」；返回值只表示「在册」，**不代表** `on_update` 一定跑到。建议 4 同步订正
> `View::on_update` 的 trait 文档（它只在脏渲染收尾与 resize 收尾两条路径被回调，`request_redraw*` 走的是
> `RenderRequest` 那条臂、根本不叫 `on_update`）。**H60**（§52 建议 5 · **改造版，非照原案**）钩子里
> `await` 框架服务由**静默失效**改成本轮生效：`callback_pump` 增 `LIFECYCLE_HOOK` task_local 与
> `DeferredService { DataSync, AttrReplay, LayoutReplay }` 掩码 + `scoped_lifecycle(view, fut)`，
> 旧 `defer_if_reentrant` 改为带位版 `defer_service_if_reentrant`（四个服务入口各带自己的位），
> `on_dirty_update` **`drop(v)` 之后**按掩码就地补做。**不采纳原案「转投 `UiMessage::SyncViewData`」**——
> 该臂末尾 → `render_dirty_window` → 收尾正是 `on_update` ⇒ 业务把「刷一下自己」无条件写在 `on_update` 里
> （极常见形态）即闭合**每帧全量回灌消息环**，比原缺陷严重一个量级。
> 门禁四道全绿（runner `scripts/m94_run_gates.ps1`，日志 `target/m94/gates/`）：`cargo test -p huiyu-gui-core
> --lib` ⇒ **1135 passed / 0 failed / 4 ignored**（M93 基线 1119 ⇒ **+16**）；`cargo test --workspace` ⇒
> core **1177 / 0 / 8**、designer **113**、example **113 → 114（+1）**、ui **135**、graphics **9**、
> common **19**、tiny-skia **35/2**、vello-cpu **19**、wgpu **62**、build **1** + cargo-hygui **22**，
> 其余逐位不变且**全日志 `^warning` 0 条**；`cargo check -p huiyu-gui-example
> --target wasm32-unknown-unknown` 与 `cargo check --workspace` 均 exit 0（③ 仍只有 `app/stall_hook.rs`
> 两条既有 dead-code）。**中途自查出一条本批新告警并就地清掉**（不留 `#[allow]` 掩盖）：带位改造后旧包装
> `defer_if_reentrant` 只剩 `#[cfg(test)]` 在用 ⇒ wasm 腿报 `is never used`；处置是删包装、判据文档并入带位版、
> 测试侧改用模块内同名简写调 `DataSync` 档，判据与语义逐字不变。
> 文档同步：`documents/dialog.md`（新章「内置『确定 / 取消』按钮的摆位与覆写」）、
> `documents/widget_factory.md`（新章「跨视图读写与显式催刷」七行 API 表 + `on_update` 真实触发口径 +
> H60 补记，并把 §11 的 `on_dirty_update` 行改为「唯一触发口 + 就地补做」）、`documents/application.md` §4
> 重绘表新增 `request_view_update` 一行。
> **本批未开工 / 不做**：§52 建议 2（`set_collection_field`）判为**被建议 1 吸收**（有了 `as_any_mut`，
> 按名写入口只是它的受限特例且丢类型检查）；**不开 `button-height` 与按钮间距口**（高 30 与底部留白 15
> 共同锚在 `button_area_height = 50` 那条带上，单独放开会让「按钮」与「为按钮留的带」互相打架）；
> **不做运行期即时重录 Overlay**（需 Overlay 支持按 id 局部重录，改动面远超本批）⇒ 那六项属性是
> `create_overlay_entry` 的**建帧快照**，只在「下一次 show」或「整树重建且当时可见」才见像素，而
> `handle_mouse_click` 每次实读字段 ⇒ 不存在「看不见却点得到」；H56 的纵向居中按**字号**而非字体行高
> （与 `button.rs` 同口径，行高需向 render 侧再开一个测量口）；**§53 属另一仓 `huiyu-db-mapper`**
> （`update_by_key` 写不出 NULL / `update_with_null` 含主键），与 §10 / §26 / §28 同档，**本仓不做**、
> 只在外部台账登记；**真机腿未跑** ⇒ 五条一律只有无头判据，「内置按钮是否真的居中了」**尚无像素读数**，
> 归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。
> 交付明细、17 颗新增判据点名、建议 5 的定案理由与「本批未开工 / 不做」见归档章
> **[RoadmapFinished · M94](RoadmapFinished.md#m94--dialog-内置按钮观感与跨视图刷新通路advice-驱动批次2026-11-21-交付已交付部分)**。
> **M95 · advice §50 / §54 / §55 / §56 建议落地批次（浮层继承底色 + 建窗居中校正 + TextArea 滚动 + view 登记前移）**（P2，
> **2026-11-23** 立项，H61 当日交付；§55 / §56 / §50 为后续子项 H62+，随各节完成在本章追加，M95 整体关闭时再依维护规则第 4 条整章移入归档）：
> **H61**（§54 建议 1–5）浮层宿主（`Dialog` / `Drawer` / `FloatLayout`）内容子树的**继承底色注入**——这三类宿主的子件
> 不走主递归（不进 registry、不参与主布局引擎），而在各自 `build_content_children → emit_* → create_and_push` 里裸调
> `create_widget`，那条链历史上从不碰 `apply_inherited_bg` ⇒ 继承链在浮层门口断开，表现为「灰底弹窗里每条 Label 压一条白底
> 横条」（Label 兜底 `surface_color`=245 系浅色 255，面板兜底 `dialog_bg_color`=245，两个常量的差值就是那块白）。收口为共享出口
> `widget_trait::overlay_content_bg_map(host)`（seed = `node_solid_bg(host).or(Some(ThemeDialogBg))`，再 `compute_inherited_bg_map`），
> 与 ScrollView / Tab 内层同构：三宿主各持一份 `content_bg_map` 字段、在 `build_content_children` 重建时重算（置于 `is_empty`
> 早退之前，重建后旧 id 随之失效）、在 `create_and_push` 建件后按 id 查表注入。新增 `BgSource::ThemeDialogBg` 变体（**传枚举变体
> 而非烘死色值** ⇒ 运行期换主题 `set_theme_by_type` 仍跟得上），三处消费点同步：`label.rs` render 解析、`button.rs::erase_backdrop`
> （与 `ThemeBackground` 同档可铺，不同于渐变断链的 `ThemeSurface`）、`check_box.rs::erase_bg_color`；`widget_factory::
> button_inherited_bg_tests` 指纹新增 kind 3。**建议 4 点名的「第四条链」Popup 判为不适用**：`popup.rs` 只有 `content` 文本、
> `create_overlay_entry` 自绘矩形 + 文本，`create_widget` 的 "Popup" 分支不建内容子件 ⇒ 无继承可注入（其面板兜底本就是
> `dialog_bg_color`，`popup.rs:137`）；「`Popup { Label }` 写了不响」是另一处独立缺陷，另行登记不并入本节。边界如实登记：
> 宿主内再套 `ScrollView` 时内层模板仍按 ScrollView 自身底色 seed（本批未打通跨宿主二次继承）。
> 门禁：`cargo test -p huiyu-gui-core --lib content_label_receives_the_inherited_bg` ⇒ **3 passed / 0 failed**（dialog /
> drawer / float_layout 各一条，四档断言钉死：宿主显式纯色→`Explicit`、宿主无底→kind 3 `ThemeDialogBg`、嵌套白底 VLayout→
> 取最近白色、Label 自带底色→`None` 不被注入覆盖）；`cargo test -p huiyu-gui-core --lib` ⇒ **1138 passed / 0 failed / 4 ignored**
> （M94 基线 1135 ⇒ **+3**，与本批新增判据逐条对上）；`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、**无新增告警**。
> 文档同步：`documents/label.md`（属性表 `background-color` 默认值列改为「沿父链继承的底色，最终兜底 `theme.surface_color`（不是透明）」
> + warning 段「无背景」错误措辞订正为「背景解析成透明」+ 新增「默认底色与继承链（M95·H61，advice §54）」整节，含三级兜底 /
> 四类建件路径（主递归 · ScrollView+Tab · 三条浮层宿主链 · Popup 不参与）/ 两种不进继承情形（渐变图片断链、全透明穿透）/ 枚举变体不烘死）。
> **H62**（§55 建议 1/2/3/5/6/7/8）`display-mode: centered` 的**建窗后校正**——旧算式在建窗前按「客户区尺寸 + 整屏居中」
> 推算落位（标题栏没算、任务栏没扣，1480×860 需求在 3072×1920 + 80px 任务栏主屏上偏右下 `(+13,+35.5)`）。现抽出纯函数
> `handler.rs::centered_origin(work, outer_w, outer_h)`：① 入参取**外框**尺寸（调用方给 `outer_size()`，标题栏那一圈已在内）；
> ② 基准取**工作区**（Windows 走 `win_client::work_area_at` 的 `rcWork`，已扣任务栏）；③ **双向夹取**（左上不越 `work` 原点、
> 右下不越 `work` 边界，旧算式只有 `.max(0)` 管左上半边 ⇒ `min` 补齐右下）。`correct_centered_placement` 在**置可见前**施加
> （两条路径此前都已 `with_visible(false)` 建窗、末尾才 `set_visible(true)` ⇒ 无需新增生命周期阶段，无闪烁），工作区来源优先
> 光标所在显示器的 per-monitor 工作区（`win_client::cursor_screen_pos` + `work_area_at`）、取不到回落 `current_monitor` 整屏；
> 首窗（`create_window` 路径）与动态建窗（`CreateWindowForView` 路径）**共用此函数**（此前两份逐字相同算式改一处漏一处），
> `centered` 与显式 `x/y` 同时声明时 **centered 优先**。外框读到 0（极端未映射态）不动，维持系统落位（零回归）。
> 门禁：`cargo test -p huiyu-gui-platform-desktop --lib` ⇒ **1 passed / 0 failed**（`centered_origin_uses_outer_size_and_work_area`
> 钉的是**换算**本身而非「进了 centered 分支」这一结论：扣任务栏工作区 `3072×1840` 下外框 `2986×1791` → `(43,24)`、
> 整屏 `3072×1920` 下 → `(56,100)`、窗口大于工作区退化左上、负坐标多显示器、边界不越界各一档）。**边界如实登记**：
> 非 Windows / 取不到光标显示器时回落 `current_monitor` 整屏近似**不扣任务栏**；建议 2 原要的「模态窗关联**父窗**所在显示器」
> 以「**光标所在**显示器」等价达成（发起模态那一刻光标即在父窗上）。文档见 `documents/container.md` centered 小节。
> **H63**（§56 建议 1–4）`TextArea` 滚动的**公开运行期入口**与 `scroll-on-set`——缺口是「程序化改文本后拿不到 `render` 上下文，
> 无法把非自发的文本变更（点诊断项追加一行）滚到可见处」。新增无 `render` 的 `scroll_to_end()`（写越界定值 `1e7` 交每帧
> `widget_trait` 的 `scroll_y.clamp(0.0, max_scroll)` 落真正底部；不取 `f32::MAX` 防滚动条几何 `inf`；同步 `auto_scroll_cursor`
> + 取消旧动画防下一帧聚焦分支拉回）与 `scroll_to_cursor()`（无 `render` 时光标可视行取自渲染缓存 `cached_layout`，未渲染回退
> **逻辑行**近似，钳位用 `max_scroll_cache`）。同形态四件各补两个对称入口：`Code`（`scroll_to_end`=`max_scroll()`、
> `scroll_to_cursor`=`reveal_cursor()`）、`Input`（**横向**，走 `dnd_char_x` 缓存）、`RichEditor`（`dnd_positions` 缓存还原内容 y）。
> `scroll-on-set` DSL（**仅 TextArea**）：`keep`（缺省，视图原地不动、零回归）/ `end`（写完滚到底）/ `caret`（写完滚到光标），
> `set_text` 末尾按值 consult；五处同步 ①`scroll_on_set` 字段（`#[bind(skip)]`）②`widget_trait.rs` TextArea 工厂臂 `get_attr_string`
> ③`catalog.rs` TextArea 行加 `scroll-on-set` ④`documents/textarea.md`（属性表 + 运行期方法表 + 滚到底两种写法 tip）。
> 门禁：`cargo test -p huiyu-gui-core --lib textarea::tests` ⇒ **11 passed / 0 failed**（新增 4 条无渲染判据：keep 未聚焦不动、
> `scroll_to_end` 落底不越 `max`、`scroll_to_cursor` 按缓存行跟随、`scroll-on-set` 驱动 set_text 后视图）；四件方法随 workspace check 编译通过。
> **边界如实登记**：`scroll_to_cursor` 软换行长行未渲染时按逻辑行近似会有偏差；`RichEditor` 聚焦时 `scroll_to_end` 会被随后的
> `update_scroll` 光标跟随覆盖（属预期）。回退条件（advice §56）已满足：业务可将 `scroll_diag_to_end` 换成 `|ta| ta.scroll_to_end()`。
> **H64**（§50 建议 3）`open_modal_view` **入口同步早退**——改造前未登记视图会把 `None` 透传：`request_open` 先记一条模态意图
> （父窗被挡却永等不到子窗关闭）、再投 `NavigateToView` → `navigate_to_view` 深处返回 `None` ⇒ 悬挂归属 + 深处静默。现将
> `open_modal_view_from` 体抽成无 `&self` 的 `open_modal_view_from_impl`（方法体只用关联函数、不碰实例字段 ⇒ 无头可测），入口
> 先 `is_view_registered` 判定，未登记即点名 `warn_unregistered_open_modal`（复用 `UNREGISTERED_VIEW_WARNED` 去重表、独立
> `modal\u{1}` 命名空间免与导航侧互相吞没）并**直接返回**（不 `request_open`、不投递导航）。**门禁**：新增
> `open_modal_view_unregistered_does_not_dangle_pending`（未登记目标入口早退后 `modal::has_pending` 为假、`active_count` 为 0）；
> `cargo test -p huiyu-gui-core --lib` ⇒ **1143 passed / 0 failed / 4 ignored**；`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、**无新增告警**。
> **本批未开工**：§50 **建议 2**（`#[view]` 登记 ctor 前移，或缺 `#[view_impl]` 时 `compile_error!`）**判为不动宏、如实登记为未做**——
> `impl View`（含 `get_field_any` / collection 指纹 / diff / len 全部绑定臂）与 `register_block`（`|| Box::new(Struct::default())` 需
> `Struct: View` 方能强转 `Box<dyn View>`）**都由 `#[view_impl]` 生成**，「登记 ctor 前移到 `#[view]」在逻辑上必须连 `impl View` 一起搬，
> 是波及全仓 21 个业务视图、本仓无法验证下游的重型宏改造；`compile_error!` 变体又受 proc-macro 同 crate 展开顺序不保证 + 误伤合法
> 「只 `#[view]`、从不导航」写法双重风险。建议 1（运行期点名 `warn!`，M91·H50）+ 建议 3（入口同步早退，本批）已从导航点与发起点
> **两头**闭合该缺口的可观测面，收益不再依赖宏改造 ⇒ 维持「不动宏」定案。
> **M96 · advice §44 / §45 / §47 / §48 建议落地批次（Tree 行事件路由冒泡 + 内容基线 getter + 搜索面/默认重放 + wrap_content 绑定文本真测）**（P2，
> **2026-11-24** 立项并同日交付四条：H65 · H66 · H67 · H68；§44 建议 1 与 §47 建议 1 已随历批交付，本批只销未做的四条，整节迁至 advice-finished.md，§53 留开放）：
> **H65**（§48 建议 2）Tree / Table **行级 `@click` 与行内子件 `@click` 互不抢占（两者都跑 · 冒泡）**——旧写法在三处派发点（widget_trait 顶层
> Tree/Table、scrollview 内层 Tree/Table、splitter 面板内 Tree）各 push 两条 Click 事件（行事件 value=None、子件事件 value=handler），同一 widget_id
> 同一 `EventType::Click`；而 `WidgetFactory::callback_route` 先按 `(widget_id, event_type)` 查路由表、命中即返回、**不看 value** ⇒ 写了行级 `@click` 后
> 子件事件也命中行级 handler，子件 handler 永不被用。收口为 `Event` 新增 `pub child_handler: Option<String>` + `with_child_handler` builder（默认 `None` ⇒
> 其余事件逐字不变），`callback_route` 抽出纯函数 `resolve_handler_name(child, routed, value)`：child ⇒ routed ⇒ value 三档优先级；三处派发点的
> **子件事件**各补一行 `.with_child_handler(handler.clone())`（保留 `.with_value(handler)` 与行事件 push ⇒ 行事件不设 child_handler、路由表命中行级 handler；
> 子件事件靠 child_handler 命中子件 handler ⇒ 两条都派发 = 冒泡）。**零回归护栏**：child_handler 仅 Tree/Table 子件设，其余事件恒 None ⇒ callback_route
> ②③ 与改造前逐字一致；未写行级 `@click` 时行事件路由 miss、value=None 不发，子件事件 child_handler 命中 ⇒ 与旧 value 兜底同结果。
> 门禁：`callback_route_child_tests` 模子 4 条（child 压过 routed 与 value / child 空回落到 routed / child+routed 皆空回落到 value / 三者全空 None），
> 无头不依赖真实 ViewRef/VIEW_REGISTRY。文档 `documents/tree.md` 属性表 tip 段与「行事件与子件事件同时触发（M96·H65）」小节。
> **H66**（§48 建议 3）`Tree::content_start_x() -> f32` **公开 getter**——业务自建表头对齐内容列时只能猜 depth-0 基线（`x + 20 + if checkable { 20 } else { 0 }`），
> 而 `get_clicked_child` 里同一表达式是私有硬编码，两套口径早晚漂移。新增 `pub fn content_start_x(&self) -> f32`（**与命中测试同源**：把 `get_clicked_child`
> depth-0 档的基线表达式改调本 getter，避免两份词表）；私有 `base_content_x` 承担内部复用。节点图标 22px 与模板 Label `x+10` 内缩**属数据/模板相关**，
> 不并入本 getter，`documents/tree.md` 里说明业务侧「Label `x+10` 内缩 + Image/`{{icon}}` 22px 步进」的对齐推导。门禁：`tree_content_start_x_matches_hit_baseline`
> （x=12 非 0 暴露「getter 抹平 self.x」这一潜在回归：默认 `content_start_x()==32`、`set_checkable(true) ⇒ 52`、`set_checkable(false)` 回落到 32）。
> 文档 `documents/tree.md` 新增「## 自建表头如何与内容列对齐（M96·H66）」整节 + 语义表 + tip。
> **H67**（§48 建议 4）`search-fields` + `reapply-defaults` **两条 Tree 属性**——① `search-fields: "name,org_code"`（逗号切分、trim、跳空）把 rebuild_filter 的
> `self_match` 从「只看 display_value + key」拓展到「按声明字段 `get_value(f).contains(needle)`」；空清单 ⇒ 逐字等于改造前（零回归）。结构体新增
> `pub search_fields: Vec<String>`、`new()` 置空、`set_attr("search-fields", ...)` 走 `parse_key_list` 并 `rebuild_filter`。② `reapply-defaults: true` 把 `set_data`
> 的 `apply_defaults(false)` 提升为 `apply_defaults(self.reapply_defaults)` ⇒ 每次数据刷新强制重放 `default-expand-*` / `default-selected` / `default-checked`；
> 默认 `false` 保持既有「应用一次即冻结」语义（现有回归 `defaults_apply_once_and_survive_data_refresh` 不打折）。五处同步：结构体字段 + set_attr 两臂
> + widget_trait Tree 工厂臂两条字面量消费（catalog 门禁③）+ catalog.rs L159 pair("Tree") 属性表两条 + L359 Bool truthy 名单一条（search-fields 是逗号串、不进 Bool）
> + documents/tree.md。门禁：`search_fields_match_hits_declared_field`（SearchNode 携带 `org_code` 字段；声明 ⇒ 只该行命中，未声明 ⇒ 零回归命中 0）、
> `reapply_defaults_off_keeps_once_semantics`（默认 false，折叠后二次 set_data 保持折叠）、`reapply_defaults_true_reapplies_on_data_refresh`（开关开启 ⇒ 二次 set_data 重新铺开）。
> **H68**（§45 建议 3 · **完整解**）`wrap_content` **绑定文本走解析后字符串测量**——旧写法（M91·H48 短期档）把「Label/Button × `text: {{x}}` × `width: wrap_content`」
> 落 100/80 常量兜底并 `warn_bound_wrap_once` 点名；根因是布局层只读 DSL 树的纯函数、拿不到运行期字符串。收口为**接入既有布局绑定通道**（与 `hidden` / `width`
> 绑定同源）：新增判据 `WidgetFactory::is_wrap_bound_text_candidate(attr_name, component) -> bool`（四条同时成立：`attr=="text"` ∧ `text` 值为绑定形态
> Interpolation/Expression/Template ∧ `tag ∈ {Label, Button}` ∧ `width == WrapContent`）；**三处登记点**（主递归 / register_scrollview_inner_bindings /
> register_dialog_inner_bindings）各三档（Interpolation / Expression / Template）在 else 分支额外调 `push_layout_binding(text 表达式)`（**保留** 原 attr_bindings
> 登记不互斥，运行期文本显示不回退）；`parse_layout_value` 对 `text` / `title` **强制** 返回 `AttrValue::String(v.to_string())`（防数字串/布尔串被拆成 Number/Bool
> 落错测量臂）；`warn_bound_wrap_once` 降级：新增 `is_layout_channel_wrap_text_candidate`（dimension=="width" ∧ tag ∈ {Label, Button} ∧ is_bound_text_declared）
> 判据，候选集合内**直接 return 不告警**，只对未接入通道的形态（非 Label·Button / 非 wrap 轴）仍发。文档 `documents/container.md` 「wrap_content 遇到绑定文本」小节
> 改写为「M91·H48 短期档 → M96·H68 完整解」，含判据表（三维度：attr/tag/width）+ 值形态表（4 档 String 语义）+ 未接边界 + 两条代价 ⚠ 注。
> **风险登记**（如实、不阻塞归档）：① 命中判据的每个 `text` 变化都触发 `apply_layout_bindings` 的**整树重排 + 重建**（原只 `set_widget_attr`）；门控集合
> 极窄（四条同时成立），业务原本显式定宽 / `weight` 的卡头不受波及，但同屏大量 `wrap_content` 绑定 Label 的极端场景应改定宽或 `max-width` 兜住；
> ② 首帧 locate 时 `text` 仍是未解析 Interpolation/Expression ⇒ 初值仍兜底，首轮 `sync_view_data` 或任一回调后重排才量准（与 `hidden` / `width` 绑定同节奏，
> 非本批新引入的退化）；③ 真机测量观感（卡头 Label 随字符串变宽/换行）留作业务侧复拍腿，归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)。
> 门禁：`wrap_bound_text_candidate_tests` 模子 8 条（三档候选形态：Interpolation/Expression/Template；四档非候选零回归：字面 text、定宽、非 Label·Button tag、
> 非 text attr；`parse_layout_value_text_stays_string` 钉 text/title 保 String、width 仍保 Number）+ `locate.rs::substitute_text_bakes_string_and_measures`（值一旦进树
> 即真测：手工烘 `AttrValue::String` 长串 ⇒ `calculate_content_size_with_context` 随字符数增长且 > 100 兜底 + 定宽零回归对照）+ 保留 M91·H48 兜底金标
> `bound_text_wrap_content_falls_back_and_is_recognized` 头注就地补注「M96·H68 起候选集合走真测、本条只钉非候选集合的兜底数值不变」。
> **本批全量门禁**：`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、仅 `has_pending` 一处 pre-existing dead_code 告警（与 M95·H64 同条，非本批新增）；
> `cargo test -p huiyu-gui-core --lib` ⇒ **1159 passed / 0 failed / 4 ignored**（M95 基线 1143 ⇒ **+16**，与本批新增判据 H65 4 条 + H66 1 条 + H67 3 条 + H68 8 条对上）；
> `cargo test -p huiyu-gui-ui --lib` ⇒ **136 passed / 0 failed**（含 `substitute_text_bakes_string_and_measures` 与本批唯一新增 ui 侧金标）；
> `cargo test -p huiyu-gui-core --lib tree::` ⇒ **39 passed / 0 failed**；`cargo test -p huiyu-gui-core --lib catalog::` ⇒ **20 passed / 0 failed**；
> `cargo test -p huiyu-gui-core --lib callback_route` ⇒ **4 passed / 0 failed**。
> **advice 迁移**：§44 / §45 / §47 / §48 四节整节迁至 `E:\code\rust_workspace\ecg-mis\advice-finished.md`（§44 建议 1 闭环 / 2·3 判不做 ⇒ 仅剩业务回退腿；
> §45 建议 1·2 闭环 / 建议 3 本批闭环；§47 建议 1 闭环 / 建议 2 判取舍 ⇒ 真机腿登记；§48 建议 1·2·3·4 全部有定论）；§53 落点在另一仓 huiyu-db-mapper、
> 不在本仓实现、维持 advice.md 开放。
> **M97 · advice §57 建议 1 落地批次（浮层里 List / GridView 抬起提交与复位）**（P2，**2026-11-23** 立项并同日交付 H69；本节建议 1、3、4 本批闭环，建议 2 沿原推荐判不做 ⇒ §57 整节迁至 advice-finished.md）：
> **H69**（§57 建议 1 + 建议 3 + 建议 4）**抬起提交泵与复位泵按 `host_content_children` 钩子下钻**——旧写法两条泵（`WidgetRegistry::commit_pending_list_clicks` 与 `reset_all_list_pending`）只遍历 `self.widgets` 顶层 + ScrollView 一层 downcast（List / GridView / ScrollView 三档），Dialog / Drawer / Tab 的内容子件由 `begin_host_scope` 仅在单次派发内临时主表化、派发末尾 `end_host_scope` 换回 ⇒ 提交时机早已出作用域，这张 List 在泵眼里不存在，行画得出、悬停有色、点下去 @click 不派发且 `selected_index` 不落（真机侧表现 = 项目侧「选择对比历史检查」候选框无响应）；同一形状下陈旧 pending 也不会在下一次按下入口被清 ⇒ 旁路主表化后即变过期提交。改法：**两条泵均同一形状拓到浮层宿主**——主循环内将「非 List/GridView/ScrollView」的顶层件按钩子取 `w.host_content_children()` 快照（与 `begin_host_scope` 同一钩子、无新 downcast 白名单），释放宿主锁后再逐项子件 downcast，走与主表同款的三档 `handle_mouse_pressed` 写路径与 `has_pending_press` → `build_pending_click_events` 提交路径（内层 ScrollView 递归）；**dirty 折算与 `end_host_scope` 同口径**：子件 id 不在真实主表、`dirty_widgets.insert(cid)` 画不出 ⇒ 改为提交贡献事件后置 `overlay_dirty = true`（宿主 Overlay 那层整体重绘）；复位不产事件、也不动脏集合（下一帧自然重绘）。**前提与 `begin_host_scope` 一致**：宿主 `position_children` 已将面板原点叠加进子件 `base_x/base_y`、`get_position()` 返窗口绝对坐标。**覆盖清单**：Dialog (`dialog.rs`) / Drawer (`drawer.rs`) / Tab (`tab.rs`) 三家均覆写钩子 ⇒ 自动接入；**FloatLayout 未覆写** ⇒ 本轮不适用，日后接入钩子即自动受益、无需再改 core（建议 4 契约探针就钉这一条）。风险：新分支只在「顶层件不是 List/GridView/ScrollView**且** `host_content_children` 非空」时命中 ⇒ 既有主表派发链逐字不变（M34·H2/M78·H39/M51·H11 历轮回归零折损）。门禁（`widget_trait::host_scope_content_tests` +4）：`dialog_child_list_click_commits_on_release`（Dialog 内 List 写 pending ⇒ 泵拿回一条 Click 且携子件 id + item_index=Some(0) + `overlay_dirty == true`）、`drawer_child_gridview_click_commits_on_release`（Drawer + GridView 同形状，钉件种与宿主都非特例）、`reset_all_list_pending_clears_host_children_stale_pending`（复位后 pending 清、提交无事件、`overlay_dirty` 不被误触）、`pump_traverses_host_hook_not_hardcoded_widget_type`（自定义探针件 HostProbe 只覆写钩子、不属于 Dialog/Drawer/Tab 任何一家 ⇒ 泵仍扫得到子件 ⇒ 钉住「按钩子驱动、非按类型硬编码」契约）。文档：`documents/list.md` 新增「在浮层宿主里点行也能提交（M97·H69）」整节（含覆盖清单表 + FloatLayout 例外 + tip + 四条门禁名），`documents/dialog.md`与`documents/drawer.md` 各在「相关组件」行内补一句指向 list.md 同节的交叉引用（不重复正文）。
> **本批全量门禁**：`cargo check --workspace --all-targets` ⇒ 9 crate 全 exit 0、仅 `has_pending` 一处 pre-existing dead_code 告警（与 M95·H64 / M96·H68 同条，非本批新增）；`cargo test -p huiyu-gui-core --lib` ⇒ **1163 passed / 0 failed / 4 ignored**（M96 基线 1159 ⇒ **+4**，与本批新增四条门禁逐条对上）；`cargo test -p huiyu-gui-core --lib host_scope_content_tests::` ⇒ **11 passed / 0 failed**（历史 7 + 本批 4）。
> **advice 迁移**：§57 整节迁至 `E:\code\rust_workspace\ecg-mis\advice-finished.md`（建议 1 = 本批交付；建议 2 = 沿原推荐判不做，理由沿用那节所写「改回按下当场发出会重开触屏滚动误触坑」；建议 3 = 随建议 1 同批交付；建议 4 = 四条无头门禁落地 ⇒ 四条全部有定论）。业务侧回退腿（`ecg_viewer.ui` 的挑选框 `Tree` 换回 `List` + 门禁 `compare_pick_dialog_is_bound_in_the_ui` 两条反向源码断言「必须 `Tree {`」/「不得 `List {`」同步撤销）已同日完成。
> **真机腿桌面已跑（2026-11-23 用户手跑）**：启动 ecg-mis-front，心电查看器里「叠加对比」弹出的 `history_pick_dialog` 内容控件已换回 `List` ⇒ 点行正常派发 `@click`（`on_history_pick(index)` 接到、对比落地），本轮 M97·H69 桌面腿就此销项。跨端 / 移动端「触屏滚动不误提交 + 选中高亮当帧落地」与同一弹框里嵌 Select 开下拉后提交 ⇒ 仍归集 [M90 · 真机测评](#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项) 后续销项。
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
> ⇒ **101 passed / 0 failed**（演示页六档覆盖面）。文档 `documents/loader.md`、演示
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
> **2026-11-20 桌面腿第二轮（M39 条件分支走查）**：①②③④ 通过并归档（四处站点缺口当场修复，见归档章）；⑤ 判据实测与 `documents/conditional_branch.md` §6 旧口径相反 ⇒ **2026-11-20 拍板「改文档口径」**（以实现为准：求值失败 ⇒ 该件 `hidden` 保持原值不翻面，即 M25·C2 定案 A），文档/ReadMe/演示页四处措辞已改，M39 桌面腿**整条关闭**并归档；同轮登记 `propagate_form_attrs` 站点缺口一条（未修）。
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

**边界与不做**：不做数据流式增量加载（`documents/background_task.md` 已覆盖）；不做多级表头分组树；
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
- [ ] **五处同步**：①② 工厂臂/LayoutType ⇒ P1/P2/P4 **不新增 DSL widget 或布局 tag** ⇒ 不涉及；③ catalog ⇒ `UNIVERSAL_ATTRS` + `guess_kind` 已同步（`elide`/`max-lines`）；④ 文档 ⇒ `label.md`（elide/max-lines/measure_text/逗号回退）+ `button.md`/`tab.md`/`table.md`/`list.md`（elide/max-lines 属性行）；⑤ 演示页 ⇒ `ac/text_overflow`（elide 三档 × max-lines + run 切段 + measure_text 读数）+ `launcher.ui` 入口。**P3 的五处同步随 P3 本体一并推迟**（本轮不做）。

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
> （实现口径同时回写 `documents/table.md` §文本划选与复制）。本段只留真机观感与触屏项的出处指针（正文已归集至 M90 跨端与硬件腿）与「边界与不做」。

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
