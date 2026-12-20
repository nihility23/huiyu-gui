# Huiyu GUI Roadmap

> 仅维护未完成项。全部交付记录见 [RoadmapFinished.md](RoadmapFinished.md)。
> 2026-12-09：M103 实现归档，M31/M40/M101 仅留剩余验收；历史授权结清不等于新增真机验证。
> 2026-12-10~11：M106（Repeater 行集变化的增量建件）已按用户裁决结清归档：四期 A–D 交付并接线、E 真机复采、F 落
> 判据⑧，结论是宿主内层列表整体不在收益面内。A–F 的交付回顾与「明确不做」正文只住在
> [完成归档 · M106](RoadmapFinished.md#m106)，本章曾留 X1–X3 三条边界余项（已于 2026-12-20 补记归档并去除，见下方同日说明）。
> 2026-12-18：原 ecg-mis `advice.md` 开放节 §79~§82 已并入本文件对应章节，不再单独立账：
> §79→M32、§80→M34、§81→M35/M36、§82→M101/M102/M104/M105/M40；只补录原台账有而本文件缺的施工细节，
> 与既有条目重复的描述不再另抄一份。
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
> 证明 memcpy 是瓶颈后再评估，A4（跨场景复测）降级为「需对外宣称跨端可用时才启动」的验收项，二者保留在册但不排期。
> 2026-12-20：M31 判据④「完整快照边界」经代码取证确认文档欠账——可视区取数接口（`Tree::visible_range`/
> `Table::visible_rows`/`GridView::bake_window`/`model_rows` 惰性句柄）与常驻测试均在位，"Table/Tree 及排序/过滤/变高
> 保留完整快照"是结清时钉死的设计决策（不包装成全惰性），补记入 [完成归档](RoadmapFinished.md#m31)，本条从在册去除。

**在册**：8 个章节，27 条待办、6 条部分交付或待验。

| 章节 | 待办 | 部分/待验 |
|---|---|---|
| M102 · 提交面优化（P1） | 4 | 0 |
| M101 · GPU 性能优化与工装（P1） | 0 | 3 |
| M32 · 通用手势识别层（P1）——待开工 | 7 | 0 |
| M34 · 样式与视觉能力补齐（P2）——待开工 | 6 | 0 |
| M36 · 系统托盘与通知（P3，桌面降级已交付） | 2 | 1 |
| advice 驱动批次（P2） | 1 | 2 |
| M104 · 流媒体接帧（P2） | 5 | 0 |
| M105 · 独立呈现面扩展（P1，A2 天然规避已归档） | 2 | 0 |

---

## M102 · 提交面优化（P1）

> 来源：M101·C6 的 macOS 提交段瓶颈。台账来源：advice §82（2026-12-18 并入）。目标：2160×1440 下局部上传的提交成本不随窗口面积线性增长，目标 <1–3ms。
> 实现记录见 [完成归档](RoadmapFinished.md#m102)。

- [ ] **提交耗时**：macOS / iOS 真机记录拖拽缩放与小脏帧的 `perf|present.surface`，核对 `buffer_mut/raster_copy/alpha_fixup/wait_drawable/upload/submit`、`regions`、`path`；判定提交段是否摆脱面积线性增长。
- [ ] **观感**：拖拽窗口、快速 hover、浮层开合无撕裂、闪烁或残影；覆盖 vsync / ProMotion 与多窗。
- [ ] **像素一致**：与 `HYGUI_METAL_XACT=1` 旧同步路径执行同一交互序列并对照截图。
- [ ] **回退**：验证 `HYGUI_METAL_RESIDENT=0` 及纹理/命令队列/blit 失败时回到整幅上传，切回后自动整幅同步。

**关键约束**：默认关闭 `HYGUI_METAL_RESIDENT`；驻留纹理三缓冲以避免 CPU 改写在飞帧。drawable 内容未定义，上传可局部、blit 必须整幅。resize 重建纹理池后的抖动仍需取证。Windows 开发机不能代替上述验收。

**另待评估**：~~`HYGUI_PAR_RASTER` 是否改为自适应默认档~~ ✅ 已落地（D2，`4272f5a` 起未设 env = 按页面工作量自适应定带数；`=0` 一键串行、`=1` 满带强切、`HYGUI_PAR_RASTER_BANDS=n` 覆写保留）；Windows CPU 的 T1.2 DXGI 暂缓。

---

## M101 · GPU 性能优化与工装（P1）

实现与已通过判据见 [完成归档](RoadmapFinished.md#m101)。仅保留下列未闭环验收。台账来源：advice §82（2026-12-18 并入）。

- [~] **G3 · GL 3D 兼容矩阵**：DX12/Vulkan 各 109 通过；GL 的 12 个 PBR 测试失败于深度纹理 textureLoad 的 GLSL 转换（本轮未改 Scene3D）。修复兼容或明确后端降级，再跑完整矩阵，不能用 2D 像素测试代替。
- [~] **G5 · 4K 视频页端到端**：300 帧新 Arc 上传探针已完成且稳态 tex_created=0；仍需真实视频页的整帧 ≤12ms、scale 2.00 和延迟分布。CPU 编码/提交墙钟不能当 GPU 时间或帧间隔。
- [~] **G6 · 呈现采样实验验收**：实验开关已交付；4K/scale 2.00 的真实 swapchain A/B、透明打洞像素与 GPU 带宽收益未采。按读数决定采用或明确不做，默认 copy 保留。

边界：不切换桌面默认后端，不将 swapchain 改局部 copy，不扩 Scene3D 合成链或宿主坐标保护。

---

## M32 · 通用手势识别层（P1）——待开工

> **触发来源**：QML `TapHandler` / `PinchHandler` / `DragHandler` 等手势家族（盘点 P1 档）。
> **台账来源**：advice §79（2026-12-16 框架全面测试登记，2026-12-18 并入）。

- [ ] **H1 识别器**：新建 `huiyu-gui-core/src/input/gesture.rs`：`Tap{count}` / `DoubleTap` /
  `LongPress{duration}` / `Pan{axis}` / `Swipe{direction}` / `Pinch{scale, rotation}` / `Rotate`，
  纯几何 + 时间状态机，**不持视图锁**（锁序铁律）。
- [ ] **H2 事件接入**：新增 `EventType` 变体 ⇒ **必须同步** `event/event.rs:224` 的 `from_str`、
  派发/冒泡链、`is_high_frequency` 三处（历史教训：漏 `from_str` ⇒ DSL 写 `on-pinch:` 静默不响）。
- [ ] **H3 分档归属**：`Pan` / `Pinch` 归**高频**（走 M23 两级合并通道，不回灌数据）；
  `LongPress` / `Tap` 归低频 ⇒ 直接复用 M25·B4 的三档判据，不另立门。
- [ ] **H4 互斥仲裁表**：同一触点在手势识别期间的事件归属规则**定死成表** ——
  长按触发后不再发 tap；Pan 移动超阈值则取消 LongPress；`Pan` 与 `ScrollView` 滚动竞争按轴向归属；
  两指→一指降级为 Pan。此表是本条的正确性来源，先写文档再写实现（落 `documents/zh/gesture.md`，
  作为实现与测试的唯一正确性来源）。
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

**边界与不做**：不做学习式手势识别；不做 >2 指复杂姿态；不做 OS 原生拖出（M15 维持不做）；
**不做 `preventDefault` 类阻断语义**（M24 已定案，本条只做归属仲裁）。

---

## M34 · 样式与视觉能力补齐（P2）——待开工

> **触发来源**：QML `Style` / 样式块、`ShaderEffect`（对照后排除）、Qt Quick 粒子（盘点 P2 档）。
> **台账来源**：advice §80（2026-12-16 框架全面测试登记，2026-12-18 并入）。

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

> 来源：应用级能力盘点。只保留系统托盘与通知。台账来源：advice §81（2026-12-18 并入）。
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

## advice 驱动批次（P2）

> 来源：外部 ecg-mis advice 台账。源码中的 M/H 编号与本路线图有重号，溯源以 advice §N 为准。

- [~] **编号对账**：仍缺 M46·H6、M64·H24 的历史证据；需台账历史版本或当时会话，不能臆造映射。其余映射见完成归档。
- [~] **外部业务收尾**：剩业务仓 cargo check 与台账回写，沿用“只改不 commit”授权；本仓不代报完成。
- [ ] **统一编号体系**：决定 advice 独立前缀或并入连续 M 号，再同步源码溯源注释。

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

## M104 · 流媒体接帧（P2）

> 来源：2026-12-05 应用拉流、解码上屏与摄像头推流需求。台账来源：advice §82（2026-12-18 并入，S2~S7 与本文件逐条一致）。框架只接收解码后帧并合成上屏，提供采集帧出口；编解码与 RTMP/WebRTC/SRT 会话归应用。

- [ ] **S2 · NV12 与 GPU 色转**：增加多平面纹理及 BT.601/709/2020、limited/full range uniform；按 adapter 能力申请 `TEXTURE_FORMAT_NV12`，保留 RGBA8 回退，wasm 不申请该 feature。覆盖桌面、render3d、render-wgpu 与 stream 的五处 device 创建入口。先在 vulkan/dx12/gl 上验证 create_texture/view/write_texture/sample_type 可行性。验收：4K 上传量 `w·h·1.5`（约 12.4MB）、相对同批 RGBA8 的 `upload_cpu` 中位下降 ≥40%、三后端与回退档截图通过。整帧 4K 达标另依赖 M101·G3/G4，不能用上传指标代替。
- [ ] **S4 · 应用侧拉流样例**：SDK 解码后的帧经 Surface 流层上屏；示例仅用假帧或文件帧，不新增框架协议/解码依赖。复用流层交帧契约，明确 SDK 线程、帧交接与窗口重绘的边界。
- [ ] **S5 · 原始采集帧出口**：提供回调或 `capture_full`，保留原始分辨率、时间戳与帧序号；UI 预览允许单独降采样。验收：同一摄像头同时喂预览和应用侧编码，后者不阻塞 UI 泵。明确 `preview_target` 只是后端建议；S2 不替代 nokhwa 的 CPU 色转。
- [ ] **S6 · 中英文载体文档**：同步 camera/video/surface 文档，写明 Surface + premultiplied ImageData 可用、高频优先流层；Image 按尺寸缓存不能直接贴变化帧，Canvas 另有 CPU 预乘与缓存代价。补 Surface 的 stream 用法和 Video 职责边界。
- [ ] **S7 · 延迟与帧率实测**：改 callback_stress 夹具，量 `CursorMoved` 入队到 `render_dirty_window` 返回，取 4K/1080p 持续帧压力下 click/hover 延迟上界及帧率。与同批 RGBA8 基线对照，标后端、scale 与样本数；估算不得充作实测。

**实施次序**：S6 → S4/S5（S3 交帧即刷已于 0.1.3 交付归档）；S2 先可行性验证，再实现色转；最后 S7。M101·G0/G3/G4 实现已交付，尚待整帧与跨端复验。沿用 2026-12-08“只出计划”的范围，本次不启动这些实现。

**开工前待定**：① 改 push_frame 签名或增 push_frame_nv12（倾向后者）；② NV12 先只覆盖流层或同做 image_entry（倾向先流层）；③ 是否提供拉流地址 DSL 属性（倾向不提供）。

**验收纪律**：同批 A/B 或金标单测；标明 tiny-skia/wgpu 档；插桩用例靠返回值断言，不能假设测试已装 tracing subscriber。可用 `perf_probe_gpu_frame_path` 重建渲染段基线。

**边界**：复用 M105，不另建呈现通路；不改变桌面默认后端与 video_player 轮询粒度；不支持 NV12 时登记降级并保留 RGBA8，不另写 CPU 色转；不可移除 image_cache 的 Weak 判活保护。

---

## M105 · 独立呈现面扩展（P1）

> 来源：2026-12-06 PresentSurface 流层需求。台账来源：advice §82（2026-12-18 并入）。独立指纹理所有权、更新相位和绕过 UI 光栅，不是硬件视频层；swapchain 内容未定义，提交时仍须重建完整可见画面。
> 2026-12-20 代码取证：A2 已由框架自动打洞天然满足（提交 `336ac33` 早于登记），归档去除；A1/A4 保留但暂不排期，理由见各条。

- [ ] **A1 · 生产者直写 GPU 纹理（暂不排期）**：将 queue 安全交给生产者，定义跨线程 ring 所有权与回收；保留 CPU 槽回退。验收：4K stream 相对 P0 基线继续下降，直写与槽位同帧无撕裂。上传预乘归 M101·G5，NV12 归 M104·S2，不重复实现。
  **暂缓理由**：当前"生产者只 memcpy 到 ring slot、present 阶段 `write_texture`"是刻意的架构选择（生产者不碰 GPU、不依赖 device 归属），`push_frame` 一次 4K memcpy 约 12MB 是几十微秒级、瓶颈在 present/vsync 而非 memcpy。直写要引入跨线程 ring 所有权 + queue 移交 + 提交序同步，复杂度高、收益未量化。**启动前提**：先由 S7 实测证明 memcpy 确为瓶颈；否则不动。
- [ ] **A4 · 跨场景复测（不是开发任务，按需启动的验收项）**：覆盖多窗口路由、resize 后矩形/scale、高 DPI、8 层与超限回退、其余五后端 None 路径；各留读数或截图，缺项不能宣称跨端可用。
  **降级理由**：本条无代码目标、纯补证据，且部分已被覆盖——多窗口路由由 M40 桌面双窗验收覆盖；五后端 None 路径有 `acquire_layer→None→CPU` 回落单测；`max_layers` 可配 + 超限 warn + `set_rect` 按 scale 换算均有代码和测试，缺的只是真机读数。**启动前提**：某天真要对外宣称"跨端流层可用"时才启动；当前框架口径本就是"wgpu 高频旁路 + 其余后端 CPU 回落"，从未宣称跨端流层可用。

**验收约束**：同页 A/B 或像素金标；core 渲染门与 present 的 stream_dirty 两级判断一致；active_count()==0 保持原 copy 路径，不为静态页增加合成 pass；工作区与 3d 矩阵无回退。

**边界**：编解码/协议栈归 M104，采集帧契约与文档归 S5/S6，延迟归 S7；不改默认后端、不实现其余五后端 stream_hub、不将 ring 纹理并回 image_cache。P0 合成、纹理池化及零拷贝记录见 [完成归档](RoadmapFinished.md#m105)。

---

## 维护规则

1. 本文件只保留未完成项与必要验收；完成项、明确不做和历史结清移入 [RoadmapFinished.md](RoadmapFinished.md)，不另留已关闭清单。
2. 新条目标明来源、优先级和可验证判据；组件用法回写 documents，性能数字随对应里程碑条目记录。
3. [ ] 表示未做，[~] 表示部分交付或待验；实现完成不能代替 OS 真机、性能或跨端证据。
4. 用户授权结清须注明未执行的验收，不得改写为通过；已证伪缺陷必须另留待办。
5. 改标题同步入站锚点，ReadMe 摘要与当前在册状态一致。