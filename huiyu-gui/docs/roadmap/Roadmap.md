# Huiyu GUI Roadmap

> 仅维护未完成项。全部交付记录见 [RoadmapFinished.md](RoadmapFinished.md)。
> 2026-12-09：M103 实现归档，M31/M40/M101 仅留剩余验收；历史授权结清不等于新增真机验证。
> 2026-12-10~11：M106（Repeater 行集变化的增量建件）已按用户裁决结清归档：四期 A–D 交付并接线、E 真机复采、F 落
> 判据⑧，结论是宿主内层列表整体不在收益面内。A–F 的交付回顾与「明确不做」正文只住在
> [完成归档 · M106](RoadmapFinished.md#m106)，本章曾留 X1–X3 三条边界余项（已于 2026-12-20 补记归档并去除，见下方同日说明）。
> 2026-12-20：M104·S3（交帧即刷）与 M105·A3（Camera/Video 接线）实现完成并经真机验证，随 0.1.3
> 交付归档至 [完成归档](RoadmapFinished.md#m104) / [完成归档](RoadmapFinished.md#m105)；
> 未执行的验收项（100 条 dirty 合并测试、tiny-skia 对照截图）在归档记录中逐项注明，不改写为通过。
> 2026-12-20：M35 按「文本层 RTL」范围落地——cosmic-text `Shaping::Advanced` 内建 bidi 自动分段
> （成形天然具备），新增 `text-direction: rtl` 属性 + 起点/对齐镜像 + RTL 字距整段路径，常驻单测钉住；
> 布局引擎主轴不变。归档至 [完成归档](RoadmapFinished.md#m35)；未执行的 OS 级四端截图在归档中如实标注为待验。
> 2026-12-20：M36 按「纯 Rust、不引 FFI、桌面降级先行」落地：core 新增 `TrayOps`/`NotificationOps`
> 能力槽 + 三态档位门面；桌面注入降级实现（内存态托盘 + 应用内通知浮层）。本条转为部分交付，
> 真 OS 托盘/Toast 与 Web/Android/iOS 接入仍留开放项，不冒充原生。
> 2026-12-20：M40 桌面双窗实机验收通过（拖 A 改尺寸后 B rail 区逐像素一致、关闭 A 后 B 继续工作、
> 首帧与 resize 帧时已采），归档至 [完成归档](RoadmapFinished.md#m40)，本条从在册去除。
> 2026-12-20：M106 三条边界余项（X1 宿主内层扩面 / X2b 样式面重切撤销⑤b⑤c / X3 判据 3 靶页）经代码
> 取证确认已在提交 `f1f1e5a`/`87f5bc8` 落地（2041+577 行 + 靶页 + 8 条常驻测试），仅文档未同步；
> 补记入 [完成归档](RoadmapFinished.md#m106)，本条从在册去除。M105 的 A2 经代码取证确认已由框架自动打洞
> 天然满足（`should_punch`，提交 `336ac33` 早于登记），归档去除；A1（生产者直写 GPU 纹理）暂缓至 S7 实测
> 证明 memcpy 是瓶颈后再评估，A4（跨场景复测）降级为「需对外宣称跨端可用时才启动」的验收项；二者于同日
> 曲面条目统一梳理中移入 [完成归档](RoadmapFinished.md#m105)（见下方同日说明），M105 整章从在册去除。
> 2026-12-20：M31 判据④「完整快照边界」经代码取证确认文档欠账——可视区取数接口（`Tree::visible_range`/
> `Table::visible_rows`/`GridView::bake_window`/`model_rows` 惰性句柄）与常驻测试均在位，"Table/Tree 及排序/过滤/变高
> 保留完整快照"是结清时钉死的设计决策（不包装成全惰性），补记入 [完成归档](RoadmapFinished.md#m31)，本条从在册去除。
> 2026-12-20：M102 四条 mac/iOS 真机验收（提交耗时/观感/像素一致/回退）经用户裁决「不考虑 iOS 直接通过」
> 归档去除——驻留纹理通路产品档位恒关（`metal_resident_enabled() -> false`）、`HYGUI_METAL_RESIDENT`
> 环境变量通道已删除、验收对象已不存在；补记入 [完成归档](RoadmapFinished.md#m102)，如实标注真机验收未做、日后翻档须重新立项。
> 2026-12-20：M101 三条未闭环验收经用户裁决「三条全归档」去除——G3 按「明确后端降级」出路已落地（naga 无法把
> depth texture 的 `textureLoad` 翻成 GLSL，Scene3D 在 GL 后端整体不可用、已文档化）、G6 验收对象
> （`HYGUI_GPU_PRESENT_SAMPLE`）已删除、G5（4K 真机实测）如实标注未采；补记入 [完成归档](RoadmapFinished.md#m101)。
> 2026-12-20：独立曲面条目统一梳理（保留/优化/归档三档，用户确认）——S4 并入 S6 示例片段（A3 已用 Camera/Video
> 真机验证流层直传，拉流样例与 SDK 解码帧上屏同属文档示例范围）；S5 收窄为「原始分辨率出口 + 双路不阻塞」；
> S6 缩为两处文档补丁；S7 保留并明确为 A1 的前置；M105 的 A1（暂缓至 S7 结论）、A4（按需验收项）移入
> [完成归档](RoadmapFinished.md#m105)，M105 整章从在册去除。
> 2026-12-20：M32 通用手势识别层落地（H1–H6 + 五处同步）——纯几何/时间状态机 `event/gesture.rs`
> （Tap/DoubleTap/LongPress/Pan/Swipe/Pinch/Rotate + 互斥仲裁表）、EventType 七变体与 DSL 名、
> Pan/Pinch 高频分档、`gesture-enabled`/`gesture-threshold` 双路径属性、仲裁表文档、8 条无头单测，
> 随 0.1.4 交付归档至 [完成归档](RoadmapFinished.md#m32)，本条从在册去除。
> 2026-12-20：M104 流媒体接帧四条（S2/S5/S6/S7）实现落地——S5 `Camera::capture_full` 原始分辨率出口
> （与预览帧同帧号）+ 门面；S2 NV12 双平面流层（GPU 色转 BT.601/709/2020 + limited/full，wgpu 申请
> feature、其余后端回落 RGBA8）+ 可行性/端到端色转单测；S6 中英 video/camera 文档补 `stream`/职责边界/示例；
> S7 `perf` 输入→渲染延迟记录器（P50/P95/P99/max + 门面 + 夹具读数）。随 0.1.4 交付归档至
> [完成归档](RoadmapFinished.md#m104)，本条从在册去除。4K 真机延迟/帧率实测未采，如实标注。

**在册**：2 个章节，8 条待办、1 条部分交付或待验。

| 章节 | 待办 | 部分/待验 |
|---|---|---|
| M34 · 样式与视觉能力补齐（P2）——待开工 | 6 | 0 |
| M36 · 系统托盘与通知（P3，桌面降级已交付） | 2 | 1 |

---

## M34 · 样式与视觉能力补齐（P2）——待开工

> **触发来源**：QML `Style` / 样式块、`ShaderEffect`（对照后排除）、Qt Quick 粒子（盘点 P2 档）。

- [ ] **T1 样式块选择器**：`Style { selector: "Button.primary" background-color: ... }`，
  支持 **tag / `.class` / `#id` / 后代** 四类（**只做这四类**）；组件侧新增 `class` 属性（`UNIVERSAL_ATTRS`）。
- [ ] **T2 层叠与优先级定死**：`inline 属性 > #id > .class > tag > theme`；冲突时高优先级覆盖，
  同层后者胜。**这张表是 T1 的唯一正确性来源 ⇒ 先写文档再写实现**（落 `documents/zh/style.md` 作为金标基线），
  否则样式命中不可推理。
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

**边界与不做**：不做 CSS 伪类 / 媒体查询 / 动画时间轴；**自定义 shader 登记不做**（`ShaderEffect`
与四端一致性 + 「零 C/FFI」现状冲突，量级远超本条）；文本 RTL 归 M35（已归档）。

---

## M36 · 系统托盘与通知（P3，桌面降级已交付）

> 来源：应用级能力盘点。只保留系统托盘与通知。
> 2026-12-20 用户拍板策略：**不引入 FFI、保持纯 Rust；桌面降级先行，其余平台待实现**。
> 依此，「是否引入平台 crate / 是否允许 FFI」已定案为否，N3-a~e 的真原生拆分不再按原计划推进。

- [~] **N3 · 平台抽象与降级（桌面部分已交付）**：core `platform.rs` 新增 `TrayOps` /
  `NotificationOps` 两槽 + `CapabilityTier` 三态（Native/Degraded/Unavailable）门面；
  未注入端 no-op + 一次性 `warn!`（不静默），现有应用内 `MessageBox` / `Notification` 未动。
  桌面 backend 注入纯 Rust 降级实现（`tray.rs`）：内存态图标/tooltip/菜单/点击回调 +
  通知转发应用内浮层，不接 OS 外壳、不弹 OS Toast。常驻单测钉住三态与转发。
  **余项**：Web / Android / iOS 三端仍待实现（门面当前为 Unavailable + warn，不冒充可用）。
- [ ] **N3 · 真 OS 托盘 / OS 通知**：需在「不引 FFI」约束下重新评估各端原生绑定可行性
  （N3-a Windows 托盘、N3-b Windows Toast、N3-c macOS 托盘/通知、N3-d Android 通知渠道及权限、
  N3-e Web 授权通知）。现状：桌面以 `Degraded` 档位承接语义，真原生未实现；未获各端环境前不声称可用。

**验收**：三态档位已由 `tray_tier()` / `notification_tier()` 暴露且有单测；各端证据仍缺
（桌面降级为代码/单测证据，真 OS 呈现与 Web/Android/iOS 均未采）。

**边界**：不做数据库、插件热加载、多窗工作区持久化；真原生接入若必须 FFI，须重新拍板，不在本条擅自引入。

---

## 维护规则

1. 本文件只保留未完成项与必要验收；完成项、明确不做和历史结清移入 [RoadmapFinished.md](RoadmapFinished.md)，不另留已关闭清单。
2. 新条目标明来源、优先级和可验证判据；组件用法回写 documents，性能数字随对应里程碑条目记录。
3. [ ] 表示未做，[~] 表示部分交付或待验；实现完成不能代替 OS 真机、性能或跨端证据。
4. 用户授权结清须注明未执行的验收，不得改写为通过；已证伪缺陷必须另留待办。
5. 改标题同步入站锚点，ReadMe 摘要与当前在册状态一致。