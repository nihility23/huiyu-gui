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
> 2026-12-24：M34 的 T1（Style 样式块选择器 + `class` 属性）、T2（层叠与优先级 + 金标 20 例）及
> 对应五处同步与验收判据 1/2 已随 0.1.6 交付，归档至 [完成归档](RoadmapFinished.md#m34)；
> 同日经评估 T3/T4/T5 无实施必要（系统深浅色需四端原生绑定与「纯 Rust、不引 FFI」冲突且 T2 已覆盖换肤、
> 效果层受软渲染成本闸门约束、粒子场景窄且需改渲染管线），判据 3/4/5 与 T5 五处同步一并去除，
> M34 整章从在册去除，详见 [完成归档](RoadmapFinished.md#m34)。
> 2026-12-24：M36 四端统一补上纯 Rust 降级托盘 / 通知注入（Web / Android / iOS 对齐桌面 `Degraded` 档位），
> 降级实现上提 core `platform.rs`；真 OS 托盘 / Toast 在「不引 FFI、纯 Rust」已拍板约束下明确不做，
> M36 整章结清归档至 [完成归档](RoadmapFinished.md#m36)，本条从在册去除。

## 0.1.13 待续（自 0.1.12 顺延；本轮修复已入工作区，详见 [0.1.13 发布总结](../release/V-0-1/发布总结-0.1.13.md)）

- **advice #39：Tab header 装饰性 Label 的尺寸与空文本语义**（来源：`huiyu-api-tool` 真机联调反馈；优先级：高）
  - 缺口：`TabItemLayout` 中显式 `text: ""` 的装饰节点（dirty 圆点 / 计数 pill）被回退成页标题，且节点自身的 `height` / `border-radius` / `h-align` / `v-align` 未作用于背景盒，导致拉成整条页签高的竖条并压字。
  - 现状：已从 `.workbuddy/pending/0.1.13-advice39-tab-header.patch` 恢复并应用至当前工作区；`item_template_decorative_label_keeps_own_box_and_empty_text` 与真机页签核对通过。
- **advice #40–#47、#49–#54：0.1.13 真机高保真复刻框架缺口**（来源：`huiyu-api-tool/docs/gui/advice.md`；优先级：高）
  - 覆盖：`Tab → ScrollView → Repeater → Input` 下钻、空列表 `Empty` 占位归一化、Tab 顶缘指示线 / 页签竖分隔线、Splitter 面板内 `Select` 命中与 Overlay 冒泡/视口/反查、Tree 行模板 `auto-icon` / 逐行 `hidden` / `font-weight`、`Tab.bound_current` 绑定顺序、连续换肤 `var(--token)` 重放源、Repeater 合成节点 inline 基线快照（#48 为预留空号）。
  - 现状：全部在当前工作区框架侧修复，业务端不新增命令式绕过；对应回归单测与 `huiyu-api-tool` 真机点测见 `发布总结-0.1.13.md`。

- **advice #55：Style 属性选择器不随 `{{}}` 运行期绑定重算**（来源：`huiyu-api-tool` 真机高保真复刻反馈；优先级：中）
  - 现状：**仅登记于 `huiyu-api-tool/docs/gui/advice.md`，按用户口径本轮不修框架**；业务侧以声明式绑定颜色字段保持高保真。

**在册**：上述 0.1.13 条目共 22 条（#39、#40–#47、#49–#55），其中 21 条已在当前工作区修复并待正式发版，#55 仅登记待修（其余历史项见 [完成归档](RoadmapFinished.md)）。

---

## 维护规则

1. 本文件只保留未完成项与必要验收；完成项、明确不做和历史结清移入 [RoadmapFinished.md](RoadmapFinished.md)，不另留已关闭清单。
2. 新条目标明来源、优先级和可验证判据；组件用法回写 documents，性能数字随对应里程碑条目记录。
3. [ ] 表示未做，[~] 表示部分交付或待验；实现完成不能代替 OS 真机、性能或跨端证据。
4. 用户授权结清须注明未执行的验收，不得改写为通过；已证伪缺陷必须另留待办。
5. 改标题同步入站锚点，ReadMe 摘要与当前在册状态一致。