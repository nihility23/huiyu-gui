# Huiyu GUI Roadmap

> 仅维护未完成项。全部交付记录见 [RoadmapFinished.md](RoadmapFinished.md)，性能读数见 [CpuPerfReport.md](CpuPerfReport.md)。
> 2026-12-09：M103 实现归档，M31/M40/M101 仅留剩余验收；历史授权结清不等于新增真机验证。
> 2026-12-10：M106 立项（Repeater 行集变化的增量建件），两条开工前提已代码取证闭合，见该章「前提确认」；同日交付改动 A（抽落位/烘值例程）与改动 B（按稳定 id 的子集 diff），两件均未接线。
> 2026-12-11：M106 交付 C（增量建件入口）+ D（分流闸门）并接线、E 真机复采（做成率 0/7）、F 按用户裁决落判据⑧；结论是宿主内层列表整体不在收益面内。

**在册**：12 个章节，31 条待办、13 条部分交付或待验。

| 章节 | 待办 | 部分/待验 |
|---|---|---|
| M102 · 提交面优化（P1） | 4 | 0 |
| M101 · GPU 性能优化与工装（P1） | 0 | 3 |
| M31 · 数据密集视图基座（P1，剩余取数边界） | 0 | 1 |
| M32 · 通用手势识别层（P1）——待开工 | 7 | 0 |
| M34 · 样式与视觉能力补齐（P2）——待开工 | 6 | 0 |
| M35 · RTL/bidi（P2） | 2 | 0 |
| M36 · 系统托盘与通知（P3） | 1 | 0 |
| M40 · 常驻层按窗口实例化（P2，待桌面验收） | 0 | 1 |
| advice 驱动批次（P2） | 1 | 2 |
| M104 · 流媒体接帧（P2） | 6 | 0 |
| M105 · 独立呈现面扩展（P1） | 4 | 0 |
| M106 · Repeater 增量建件（P1，A–F 已交付，收益面被宿主内层清零） | 0 | 6 |

---

## M102 · 提交面优化（P1）

> 来源：M101·C6 的 macOS 提交段瓶颈。目标：2160×1440 下局部上传的提交成本不随窗口面积线性增长，目标 <1–3ms。
> 实现记录见 [完成归档](RoadmapFinished.md#m102)，性能基线见 [CpuPerfReport.md](CpuPerfReport.md)。

- [ ] **提交耗时**：macOS / iOS 真机记录拖拽缩放与小脏帧的 `perf|present.surface`，核对 `buffer_mut/raster_copy/alpha_fixup/wait_drawable/upload/submit`、`regions`、`path`；判定提交段是否摆脱面积线性增长。
- [ ] **观感**：拖拽窗口、快速 hover、浮层开合无撕裂、闪烁或残影；覆盖 vsync / ProMotion 与多窗。
- [ ] **像素一致**：与 `HYGUI_METAL_XACT=1` 旧同步路径执行同一交互序列并对照截图。
- [ ] **回退**：验证 `HYGUI_METAL_RESIDENT=0` 及纹理/命令队列/blit 失败时回到整幅上传，切回后自动整幅同步。

**关键约束**：默认关闭 `HYGUI_METAL_RESIDENT`；驻留纹理三缓冲以避免 CPU 改写在飞帧。drawable 内容未定义，上传可局部、blit 必须整幅。resize 重建纹理池后的抖动仍需取证。Windows 开发机不能代替上述验收。

**另待评估**：`HYGUI_PAR_RASTER` 是否改为自适应默认档；Windows CPU 的 T1.2 DXGI 暂缓，依据见性能报告。

---

## M101 · GPU 性能优化与工装（P1）

实现与已通过判据见 [完成归档](RoadmapFinished.md#m101)，读数见 [CpuPerfReport.md](CpuPerfReport.md)。仅保留下列未闭环验收。

- [~] **G3 · GL 3D 兼容矩阵**：DX12/Vulkan 各 109 通过；GL 的 12 个 PBR 测试失败于深度纹理 textureLoad 的 GLSL 转换（本轮未改 Scene3D）。修复兼容或明确后端降级，再跑完整矩阵，不能用 2D 像素测试代替。
- [~] **G5 · 4K 视频页端到端**：300 帧新 Arc 上传探针已完成且稳态 tex_created=0；仍需真实视频页的整帧 ≤12ms、scale 2.00 和延迟分布。CPU 编码/提交墙钟不能当 GPU 时间或帧间隔。
- [~] **G6 · 呈现采样实验验收**：实验开关已交付；4K/scale 2.00 的真实 swapchain A/B、透明打洞像素与 GPU 带宽收益未采。按读数决定采用或明确不做，默认 copy 保留。

边界：不切换桌面默认后端，不将 swapchain 改局部 copy，不扩 Scene3D 合成链或宿主坐标保护。

---

## M31 · 数据密集视图基座（P1，剩余取数边界）

- [~] **判据④ · 完整快照边界**：等高 List/Grid 已按可视区取 payload；Table/Tree 及排序/过滤/变高仍读取完整快照，未达到全组件屏外按需取数。剩余需补相应模型接口与回归。统一代理、Grid 缺口和三后端 core 状态/命中矩阵结果已归档。

---

## M32 · 通用手势识别层（P1）——待开工

> **触发来源**：QML `TapHandler` / `PinchHandler` / `DragHandler` 等手势家族（盘点 P1 档）。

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

**边界与不做**：不做学习式手势识别；不做 >2 指复杂姿态；不做 OS 原生拖出（M15 维持不做）；
**不做 `preventDefault` 类阻断语义**（M24 已定案，本条只做归属仲裁）。

---

## M34 · 样式与视觉能力补齐（P2）——待开工

> **触发来源**：QML `Style` / 样式块、`ShaderEffect`（对照后排除）、Qt Quick 粒子（盘点 P2 档）。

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

**边界与不做**：不做 CSS 伪类 / 媒体查询 / 动画时间轴；**自定义 shader 登记不做**（`ShaderEffect`
与四端一致性 + 「零 C/FFI」现状冲突，量级远超本条）；RTL 归 M35。

---

## M35 · RTL/bidi（P2）

> 来源：字体/文本能力盘点。只保留 RTL/bidi 余项。

- [ ] **P3 · RTL/bidi**：先解决原登记的依赖限制与平台取证阻塞，再定镜像、hit-test、滚动边界方案；未拍板前不排期，不登记无人消费的 direction 属性。
- [ ] **P3 配套同步**：本体可用后同步 catalog、组件文档与演示页，四端分别记录支持或降级结论。

**验收**：RTL 页镜像后命中与滚动边界正确，各平台有证据。原依赖评估需开工时重新核实；不将未验证能力写作支持。

**边界**：完整 Unicode bidi/连字与原生桥须另行拍板；不扩富文本功能或重构字形缓存。

---

## M36 · 系统托盘与通知（P3）

> 来源：应用级能力盘点。只保留系统托盘与通知。

- [ ] **N3 · 系统托盘与 OS 通知**：原生 API/依赖策略待拍板，按 N3-a Windows 托盘、N3-b Windows Toast、N3-c macOS 托盘/通知、N3-d Android 通知渠道及权限、N3-e Web 授权通知拆分推进。未获各端环境前不声称四端可用。

**验收**：各端给出可用/降级/不适用三态与证据。依赖限制和原生桥未定前不排期。

**边界**：不做数据库、插件热加载、多窗工作区持久化。

---

## M40 · 常驻层按窗口实例化（P2，待桌面验收）

- [~] **OS 两窗观感与帧时**：实例隔离、真实 ensure/teardown 与双 renderer 像素测试已通过；仍需实际桌面双窗执行拖 A 改尺寸、核对 B 条带像素/高亮、关闭 A 后 B 继续工作，并采首帧与 resize 帧时。headless readback 不代替 OS presentation。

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

> 来源：2026-12-05 应用拉流、解码上屏与摄像头推流需求。框架只接收解码后帧并合成上屏，提供采集帧出口；编解码与 RTMP/WebRTC/SRT 会话归应用。

- [ ] **S2 · NV12 与 GPU 色转**：增加多平面纹理及 BT.601/709/2020、limited/full range uniform；按 adapter 能力申请 `TEXTURE_FORMAT_NV12`，保留 RGBA8 回退，wasm 不申请该 feature。覆盖桌面、render3d、render-wgpu 与 stream 的五处 device 创建入口。先在 vulkan/dx12/gl 上验证 create_texture/view/write_texture/sample_type 可行性。验收：4K 上传量 `w·h·1.5`（约 12.4MB）、相对同批 RGBA8 的 `upload_cpu` 中位下降 ≥40%、三后端与回退档截图通过。整帧 4K 达标另依赖 M101·G3/G4，不能用上传指标代替。
- [ ] **S3 · 交帧即刷**：将 `Application::request_redraw_dirty_for_view` 正主提为 pub，统一活跃窗口、按视图路由与静态入口的文档；Video/Camera 从仅依赖 33ms tick 改为事件优先、tick 兜底。验收：高帧率源不再被 33ms 压住，连投 100 条 dirty 至多合并为一条。后台入口只发消息，不碰 GPU/窗口锁；保留权限等待期 tick，不增加轮询旋钮。
- [ ] **S4 · 应用侧拉流样例**：SDK 解码后的帧经 Surface 流层上屏；示例仅用假帧或文件帧，不新增框架协议/解码依赖。复用流层交帧契约，明确 SDK 线程、帧交接与窗口重绘的边界。
- [ ] **S5 · 原始采集帧出口**：提供回调或 `capture_full`，保留原始分辨率、时间戳与帧序号；UI 预览允许单独降采样。验收：同一摄像头同时喂预览和应用侧编码，后者不阻塞 UI 泵。明确 `preview_target` 只是后端建议；S2 不替代 nokhwa 的 CPU 色转。
- [ ] **S6 · 中英文载体文档**：同步 camera/video/surface 文档，写明 Surface + premultiplied ImageData 可用、高频优先流层；Image 按尺寸缓存不能直接贴变化帧，Canvas 另有 CPU 预乘与缓存代价。补 Surface 的 stream 用法和 Video 职责边界。
- [ ] **S7 · 延迟与帧率实测**：改 callback_stress 夹具，量 `CursorMoved` 入队到 `render_dirty_window` 返回，取 4K/1080p 持续帧压力下 click/hover 延迟上界及帧率。与同批 RGBA8 基线对照，标后端、scale 与样本数；估算不得充作实测。

**实施次序**：S6/S3 → S4/S5；S2 先可行性验证，再实现色转；最后 S7。M101·G0/G3/G4 实现已交付，尚待整帧与跨端复验。沿用 2026-12-08“只出计划”的范围，本次不启动这些实现。

**开工前待定**：① 改 push_frame 签名或增 push_frame_nv12（倾向后者）；② NV12 先只覆盖流层或同做 image_entry（倾向先流层）；③ 是否提供拉流地址 DSL 属性（倾向不提供）。

**验收纪律**：同批 A/B 或金标单测；标明 tiny-skia/wgpu 档；插桩用例靠返回值断言，不能假设测试已装 tracing subscriber。可用 `perf_probe_gpu_frame_path` 重建渲染段基线。

**边界**：复用 M105，不另建呈现通路；不改变桌面默认后端与 video_player 轮询粒度；不支持 NV12 时登记降级并保留 RGBA8，不另写 CPU 色转；不可移除 image_cache 的 Weak 判活保护。

---

## M105 · 独立呈现面扩展（P1）

> 来源：2026-12-06 PresentSurface 流层需求。独立指纹理所有权、更新相位和绕过 UI 光栅，不是硬件视频层；swapchain 内容未定义，提交时仍须重建完整可见画面。

- [ ] **A1 · 生产者直写 GPU 纹理**：将 queue 安全交给生产者，定义跨线程 ring 所有权与回收；保留 CPU 槽回退。验收：4K stream 相对 P0 基线继续下降，直写与槽位同帧无撕裂。上传预乘归 M101·G5，NV12 归 M104·S2，不重复实现。
- [ ] **A2 · below 自动打洞**：prepare 登记 punch 需求并由框架执行，或在缺洞时告警一次。验收：调用方不写 punch_transparent 也能透出 below 层，补像素断言。
- [ ] **A3 · Camera/Video 组件接线**：接入既有 Surface stream 与两步交帧契约。验收：wgpu 摄像头页日志 layers≥1 且 UI 零脏仍交帧，tiny-skia 保持原路径并对照截图；无 hub、不支持后端、层数超限时无声回退。Surface DSL 本体不再重复立项。
- [ ] **A4 · 跨场景复测**：覆盖多窗口路由、resize 后矩形/scale、高 DPI、8 层与超限回退、其余五后端 None 路径；各留读数或截图，缺项不能宣称跨端可用。

**验收约束**：同页 A/B 或像素金标；core 渲染门与 present 的 stream_dirty 两级判断一致；active_count()==0 保持原 copy 路径，不为静态页增加合成 pass；工作区与 3d 矩阵无回退。

**边界**：编解码/协议栈归 M104，采集帧契约与文档归 S5/S6，延迟归 S7；不改默认后端、不实现其余五后端 stream_hub、不将 ring 纹理并回 image_cache。P0 合成、纹理池化及零拷贝记录见 [完成归档](RoadmapFinished.md#m105)。

---

## M106 · Repeater 行集变化的增量建件（P1）——进行中（A/B/C/D 已交付并接线，E 真机复验**已执行且结论为失守**，F 已按裁决交付判据⑧ ⇒ 收益面归零、剩一条边界结论）

> 来源：2026-12-10 应用侧（huiyu-meetting 会议房间聊天）真机 `HYGUI_PERF` 取证——展开/收起一次 Repeater：
> `expand_repeater_content` 4.58ms + locate 3.25ms + 建件同步 1.92ms，而 `changed_widgets=3`。
> 病灶不在布局，在「行集一变就把整视图件表清空重烘」：`widget_factory.rs` L8015 直调
> `build_widgets_for_view_sync`（L4374），内部 L4475 `widget_registry.clear()` + 四条绑定表 clear 后全量建件，
> 而快路径判据 `repeater_expansion_needed`（L9248）在「无记账 / 嵌套或长度变 / 签名变」三处一律 `true`、
> 不区分变化幅度（以上裸行号为 2026-12-11 C/D 接线后的当前值）。**本条只治「建件」这一腿，不改「布局」与「渲染」。**

条目严格有序，A 可独立提交（纯重构、零行为变化）。**裸行号已在 2026-12-10 B 交付后按当前文件重新校正**
（A/B 均为纯新增，故其插入点之后的旧锚点整体后移：`widget_factory.rs` L178 之后 +35、L8456 之后 +102，
`widget_trait.rs` `create_widget` 之前 +618）：

**2026-12-11 再校正一次**：C/D 亦为纯新增（`widget_factory.rs` +1147，`widget_trait.rs` +48），插入点在
`widget_factory.rs` L217（+15）/ L428（+17）/ L4485（+3）/ L4789（+507）/ 接线 L7934+L7989（净 +37）/
单测 L14604（+566）⇒ 上文 A/B 条目里未改写的历史裸行号，落在其后各段的依次按 +15 / +32 / +35 / +542 /
+579 / +1145 换算。**已接线的 C/D 条目一律写当前值**。

**2026-12-11 E 批次再校正（本条目内旧锚点换算表，不逐个改写）**：E 的取数设施（`repeater_strict` 短路 +
落空具名化）在生产段插了 5 行，本窗口的两例回归又把测试段抬了 46 行 ⇒ **C/D 条目里的生产裸行号一律 +5**
（入口 L4826 / 前置复核 L4853 / created 腿 L4929 / 增量收尾 `request_full_render` L4953 / `collect_layout_rects`
L4983 / `apply_rects_outside_scope` L5009 / `repeater_incremental_plan` L5105 / 接线段 L7944 拷账、L8014 判闸门、
L8038 试增量、L8052 回落），**测试与反查类锚点一律 +46**（`repeater_incremental_tests` L14657、存量
`incremental_reuse_keeps_head_ids_and_appends_tail` L14114、`repeater_context` L9417、`repeater_item_field`
L9435）。**E 条目本身写的是当前值**。

**2026-12-11 F 批次再校正（同上口径，不逐个改写）**：判据⑧ 在 `widget_factory.rs` 生产段插三处共 **+58**
（gate 文档表一行 ⇒ 函数签名 L5105→L5106；⑧ 拒因块十二行 L5152-5163；两个 helper 含文档 L5231-5276）⇒
**E 条目与 C/D 条目里凡 ≥ L5231 的生产裸行号一律再 +58**（判闸门 L8072、试增量 L8096、回落 L8110、拷账段
L8002、`repeater_context` L9475、唯一入表处 `registry.insert` L10162、宿主止步臂 L10358-10407 + `Tab`
专用臂 L10408）；L5105 之前（入口 L4826 / 前置复核 L4853 / created 腿 L4929 / 收尾 L4953 / `collect_layout_rects`
L4983 / `apply_rects_outside_scope` L5009）**逐字不动**。测试段另插两处共 **+37**（`wrapped` 夹具 + ⑧ 的正反
两例）⇒ **E 条目里的测试锚点一律 +58（模块起点 L14715）或 +95（⑧ 之后，如 L15395 / L15441）**。
**F 条目本身写的是当前值**。

- [~] **A · 抽公共落位/烘值例程**：`create_widget` 各 tag 分支把 `LayoutResult` 摊进字段是逐分支手写的
  （如 L17024 `input.x = layout.x`），无通用出口。抽 `apply_widget_rect(&mut dyn Widget, &LayoutResult)`
  （借 L326-327 的 `set_position`/`set_size`）与 `apply_baked_attrs(&mut dyn Widget, &Component) -> BakedFingerprint`
  （只重推烘值属性）。验收：抽取前后同一 DSL 逐字段相等（等价性单测）+ 既有 core/ui 全绿。
  **2026-12-10 交付**：六个条目落在 `widget_trait.rs` 的 `create_widget` 前（`BakedFingerprint` /
  `baked_attr_text` / `baked_attrs_of` / `apply_widget_rect` / `apply_baked_attrs` / `apply_baked_attrs_if_changed`），**未接入任何
  现有路径**（纯新增 618 行、零行为变更，待 C 接线）；等价性单测 `baked_survivor_update_tests` 9 例，core 1414 / ui 156 全绿。
  实施口径修正一处：烘值通道**不搬 tag 分支**，直接复用既有 `Widget::set_attr`（49 个覆写 + `widget_common_attr`
  兜底），故 A 的产物是「按 `set_attr` 重推」而非「按字段直写」。

  **A 阶段核出的四处偏差**（C 接线与 D 闸门的直接依据，逐条已落进函数文档注释）：
  1. **单位口径差**：`get_attr_float` 把 `dp` 折 ×96/160、`pt` 折 ×96/72，而运行期侧
     `attr_parse::parse_f32` 只 `strip_unit` 不换算 ⇒ 烘值文本必须**先折成裸像素**；不变式
     `parse_f32(baked) == get_attr_float` 由单测逐单位钉住。
  2. **布局族吞掉控件字段**：`is_layout_attr` 把 `padding`/`padding-*`/`margin`/`space`/`gap` 归布局，
     但 `Button.padding_*`、`Layout.padding`/`space` 同样是**控件字段**且在建件臂消费 ⇒ 这类属性
     发生行变化时增量拿不到新值，须归 D 闸门（或不增量的回落条件）。
  3. **`elide` / `max-lines` 建件腿零引用**（存量缺陷，非本批次引入）：`widget_trait.rs` 全篇不读这两个
     属性名 ⇒ 静态声明静默无效、而 `{{}}` 绑定腿却能写进字段。tripwire 单测
     `elide_and_max_lines_are_build_leg_gaps` 钉住现状；补建件腿属**改行为**，不夹在重构批次里做。
  4. **方法型 setter 非同值幂等**：`Image::set_src` 每次都清 `decoded`/`scaled_cache` 并可能起重解码线程
     （`Button::set_icon`、`Image::set_tint` 同类）⇒ C **只能**调 `apply_baked_attrs_if_changed`，
     无条件重推会把稳定行的图缓存反复抹掉。另：`Button::apply_size()` 是建件臂独有副作用
     （按 `size` 预设反改 height/font-size），含 `size` 的模板不在首版范围。
- [~] **B · 按稳定 id 的子集 diff**：左右两集同取 `ViewInfo.repeater_item_index`（id → (rid, item_index)，
  登记含注入项的**全部后代**）——`expand_repeater_content`（L7247）每轮**新建**这张表（L7292）、建件后才
  整体覆盖回 ViewInfo（L7332）⇒ **展开前读到的就是上轮注入全集**，天然满足「必须赶在覆盖前取」；
  逐槽对齐后得 `created / survivor / removed` 三列（另带 `slot_of` 与 `index_aligned`）。
  **不复用 `parse_cache::compute_incremental_update`（L294）**——它按 tag/属性差异算，与「骨架 id 保号 +
  尾部增删」（L8313-8327 已具备）不是一回事；且当前**有两处**调用者（`reload_view` L4697、
  `reload_view_sync` L4785，原记「只在 `reload_view` 打日志」不准）。
  **2026-12-10 交付**：`RepeaterDelta`（L201，紧跟 `RepeaterRenderState`）+ `repeater_slot_groups`（L9157）+
  `diff_repeater_slots`（L9203），**未接入任何现有路径**（纯新增 102 行、零行为变更，待 C 接线）；单测
  `repeater_expand_tests` 新增 9 例（含两例走真实展开的端到端），core 1423 / ui 156 全绿。算法定为
  **集合比 + `index_aligned` 自检**而非「按槽数算前缀长度」：后者把今天「前缀保号 + 尾部增删」的复用策略
  硬编码进 diff，将来改成按业务 key 复用就会把漂移静默算成保号。

  **B 阶段核出的四处事实**（C 接线与 D 闸门的直接依据，已落进函数文档注释）：
  1. **立项条目里的字段名不存在**：无 `ViewInfo.repeater_expansions`，实际是 `repeater_state`（L7280 读、
     L7331 覆盖），而它存的是骨架 `slots` 不是已建件 id，不能直接当集合用 ⇒ 左右两集改取 `repeater_item_index`。
  2. **不再遍历 `Component` 判「会不会建件」**：那等于抄第二份 `build_widgets_recursive` 跳过名单
     （`hidden` 截断 L9315 + 模板 tag 名单 L9293）而分叉。代价是把「判不准」推给 C：
     `survivor` 必须过 `registry.get(id)` 复核，查无此件即转建件（未知即全量）。
  3. **`survivor` 只代表 id 层面可复用，不代表件表真有实例**：`collect_ids_into`（L8444）无条件递归，
     静态 `hidden` 子树、`TabPage`/`ListItemLayout` 类模板 tag、内层 Repeater 的委托母版都进账却不建件
     （`nested_template_blinds_outer_delta_to_inner_churn` 断言每槽 4 个 id 里有 1 个不建件）。
  4. **内层 Repeater 的翻动对外层 delta 完全失明**（外层 `created/removed` 全空、`index_aligned` 仍为真，
     而内层 id 每轮整批改号）⇒ D 的闸门条件② `!st.nested` 是正确性所需、不是保守，已由同一例钉住。

  **顺带根治一处存量测试缺陷**：`COMPONENT_ID_COUNTER` 是进程级 `AtomicU64` 从 1 递增，而既有夹具把
  Repeater 锚点硬编码成 50 这类小值 ⇒ **并行跑窄子集**时计数器可能在同一棵树换号途中正好发出 50，骨架与
  锚点同号 ⇒ `expand_repeaters_in` 的 `children.retain(|c| !old_top_ids.contains(&c.id))` 把锚点自己摘掉
  （表现为注入项少一行）。全量跑时计数器早已越过该区间故不复现——即 E 的「`incremental_reuse_keeps_head_ids_and_appends_tail`
  不红」此前只在默认全量档成立。处置：`repeater_expand_tests` 引入 `const FID: u64 = 4_000_000_000` 统一抬号
  （只动夹具与注释、不动任何断言），现该模块**任意子集**可复现。
- [~] **C · 增量建件入口 `build_widgets_incremental_for_view_sync`**：不清件表；`removed` 摘 registry 与
  attr/options/layout/data 四张绑定表条目；`survivor` 就地跑 A 的两件例程刷几何与烘值；`created` 走全路径建件并登记。
  **按触及 id 保留绑定重放**（前提 1/2）⇒ 得先把 L4263-4377 的十几条 snapshot/restore 腿与 L4379+ 的 RE-SYNC
  闭包化（`view_ref` 借用范围收窄，避免与 factory 自持 `RwLock<ViewInfo>` 撞锁序）。收尾仍调
  `set_focus_source`、overlay diff、`close_stale_overlays`，并置 `attr_index_ready = false`（同 L4344 口径）。
  **2026-12-11 交付**：入口 L4821（形状照 L9738 `update_region` 那条「局部 drop + 局部 build」先例），分段为
  前置复核 L4845（`survivor` 有 id 件表查无此件 ⇒ 整轮回落，兑现 B 阶段事实 2/3）→ `removed` L4854 →
  `survivor` L4873 → **作用域外只刷几何** L4891 → `created` L4910，收尾 L4946 起与全量档逐条对齐
  （`set_focus_source` / overlay diff / `invalidate_attr_index()`（即原文的 `attr_index_ready = false`，仓内已有
  封装）/ 出写锁后 `sync_html_for_view` + `sync_video_for_view` + `close_stale_overlays` + advice 10.6 归还）。
  配套两件地基：`ViewInfo::baked_fingerprints`（L440，跨轮烘值指纹账；全量档 L4485 整表作废，否则增量档
  会把旧指纹当成「未变」而静默不刷）与 `WidgetRegistry::drop_widgets`（`widget_trait.rs` L2082，补齐 16 处
  侧表摘除、含状态机五张声明表——旧版只摘 `update_region` 时代那几张，而整树重建每轮 `clear()` 会兜住
  漏网表，故漏摘从未暴露）；返 `false` 即可直接回落（本批改过的每张表都在 `clear()` 覆盖范围内，不存在半增量态）。

  **C 阶段与 Roadmap 字面的三处口径差**（已按此实现，不静默）：
  1. **不做 snapshot/restore 闭包化，也不按触及 id 保留绑定重放**（原文那句前提 1/2 的改造量归零）。原因是
     闸门⑤ 已把「烘值后仍有残留绑定形态」整类拒掉 ⇒ 进增量档的 `survivor` 不可能需要视图级 RE-SYNC；而那些
     运行期态（滚动偏移/选中态/播放中的 Video/折叠态）因**实例根本没被销毁**而原地存活，搬运本身失去对象。
     省掉的正是立项要省的那笔成本（代价由闸门⑤ 承担：行数据解不出的字段一律回落全量）。
  2. **新增「作用域外只刷几何」腿**（L4891 + `apply_rects_outside_scope` L5004）：Roadmap 未列，但行增删会把
     Repeater 的后续兄弟与祖先链整体位移，不补这一步判据 3（两档像素一致）当场不成立。浮层宿主子树跳过
     （全量档会重跑 overlay 重注册与摆位腿，增量档不会，照布局矩形硬写会把正开着的浮层拽回流内位置）。
  3. **`LayoutResult` 是嵌套树、`locate_with_size` 返回根森林**（`locate.rs` L1261，顶层 `Vec` 只放根节点，
     单根页面 `len()==1`）⇒ 凡拿布局建表/计数处必须递归摊平（新增 `collect_layout_rects` L4978 /
     `count_layouts` L4989）。本条是端到端单测抓出的真缺陷（见 D 条目末）。
- [~] **D · 分流闸门（首版从严）**：`expand_repeater_content`（L7900）建件腿入口前判，全满足才走增量，否则**原路全量**：
  ① 本轮仅一个顶层 Repeater 变化；② `!st.nested`；③ delta 全落在其注入子树；④ 注入子树无浮层宿主 tag
  （Dialog/Drawer/ContextMenu…）；⑤ 烘值后**无残留绑定形态**（`Interpolation`、含 `{{` 的 `Template`、
  视图作用域 `Expression`）——否则需重放视图绑定，回落；⑥ 模板内无 B 通道自定义组件（前提 3）；
  ⑦ delta 占比超阈值（0.6 口径见 L315，本条自定并写进注释）。
  **2026-12-11 交付并接线**：`repeater_incremental_plan`（L5100，全程只读、不进 `WidgetRegistry`）接在
  `expand_repeater_content` 的 locate 之后 / 建件之前（L7989–8016）：`Some(delta)` 才试增量，`None` 或增量返
  `false` 都原路 `build_widgets_for_view_sync`（L8015）；两档各落一行 `perf::mark`（`repeater.incremental` /
  `repeater.full`）供 E 采命中率与降幅。七条实装为 ①②③④⑤⑤b⑤c⑥⑦⑧ 十条拒因（⑧ 由 F 批次补，见 F 条目），每条一行
  `repeater.gate:` 前缀的 `tracing::debug!`。**不只看结构差，必须比 `repeater_signature`**（行数 + 模板引用
  字段的值）才能覆盖到「行数没变、文本变了」那一类。入参口径：`old_sigs`/`old_index` 必须从展开前的
  `ViewInfo` 拷出（接线处 L7934 那十行），`new_index`/`state`/`enclosing`/`components` 取展开后那份。

  **D 阶段与 Roadmap 字面的三处口径差**：一、⑦ 原文未记分母，此处取**整页布局节点数**（而不是该 Repeater
  自己的行数）——本条比的是「增量 vs 整树重建」两笔成本，分母就该是整树；二、⑤b/⑤c 不在七条里，是偿还
  A 阶段偏差 2（布局族属性吞掉控件字段）与伪类表口径（`baked_attrs_of` 只读根表）的两笔欠债；三、判据 ③
  的「delta 全落在注入子树」由 `repeater_slot_groups` 按 rid 筛天然成立，额外只再校 `index_aligned`。
  ⚠ **2026-12-11 单测抓出两处真 bug（纯编译与存量档都看不到的）**：⑦ 的分母用了 `new_layouts.len()`
  （嵌套布局树的**根条数**，单根页面恒为 1）⇒ 任何 churn>0 的轮次都被判成不划算，增量档对增删行**永久
  失守**（只有 churn=0 的值刷新能过）；同时 2b 腿的矩形表只收了根节点 ⇒ head/foot 这类深层件全漏、几何
  补刷静默变 no-op。两者均由「嵌套树必须递归摊平/计数」这一个事实引起，修后 17 例全绿。
- [~] **E · 复验与常驻门禁**：新增三例（6→64 只 created；64→6 只 removed 且 survivor 保号；行值翻转时
  survivor 烘值刷新且反查仍命中）；现有 L13331 `incremental_reuse_keeps_head_ids_and_appends_tail` 不红；
  真机 `HYGUI_PERF` 复采同段交互，`sync` 腿耗时与建件次数下降（`changed_widgets` **不该**降，见判据 4）。
  **2026-12-11 进度（无头部分）**：三例已随 C/D 交付——`repeater_incremental_tests`（现 L14715）本批次 19 例（13 条
  纯函数逐条钉住闸门当时那九条拒因 + 3 条走真实 `expand_repeater_content` 的端到端（增长/收缩/同数换值）
  + 1 条对账落空回落 + 本条复采新增的 2 条范围缺陷，见下），且正是这几例抓出了上文 D 条目末那两处真 bug。
  （F 交付后现为 **21 例** = 15 纯函数钉十条拒因 + 6 端到端，存量锚点换算：`incremental_reuse_keeps_head_ids_and_appends_tail`
  现位于 L14172。）

  **2026-12-11 真机复采已执行（读数与命令全在 [CpuPerfReport · §8](CpuPerfReport.md)）**，两页 × 两档同 exe A/B：
  1. **`ui/ac/repeater`**（两个 Repeater、行在 `ScrollView` 内）：f0/f1 拒于①（一轮里两个 Repeater 同时变化），
     f2–f6 闸门**放行并给出 created/survivor/removed**，却**五轮全落空 `survivor-unbuilt`** 回落整树重建
     ⇒ 做成率 **0/7**；建件腿两档均值 14.5ms vs 12.1ms，逐帧差值正负混杂 ⇒ 只能断定「收益为零、白付一遍
     差分与对账」，不能断定闸门净增成本。
  2. **`ui/ac/conditional_branch`**（单 Repeater 在 `ScrollView` 内、行模板写 `if/else`）：**三轮采样全拒于 ⑤b/⑤c**
     ——`if/else` 语法糖折成行作用域 `hidden: {{…}}`，而 `hidden`/`padding` 属布局族、`baked_attrs_of` 不覆盖
     （A 阶段偏差 2）⇒ 默认档连闸门都进不去。**「Repeater 行内条件显隐」这条极常见的写法整体落在收益面之外**。
  3. **像素 A/B 已过，但绿得平凡**：repeater 页 f0–f6 七帧、conditional_branch 页 g0–g2 三帧，两档逐帧
     **diffPix=0 / maxDelta=0**（客户区 PNG 的 sha 前缀逐帧相同）⇒ 判据 3 形式上成立，只是因为**两档跑的都是
     同一条全量路**。示例项目里不存在「增量真做成」的页面，故判据 3 的**有效**验证仍缺靶页（见 F）。

  **复采钉出的根因（已从推断升级为两例常驻回归，现 L15395 / L15441）**：
  - `build_widgets_recursive` 走到 `ScrollView`（及 Badge/Dialog/Drawer/FloatLayout/Splitter/MenuBar）一律**止步
    不下钻**（L10358-10407，唯一入表处 `registry.insert` 在 L10162），行件由宿主 `cached_widget_map` 自持；而
    `WidgetRegistry::get/contains` 只查顶层 `widgets` ⇒ C 的前置复核（L4853）对宿主内层 survivor **恒判「没建过件」**。
    真机之所以连首轮都不给做，是因为夹具两个 Repeater ⇒ 首轮被①拒 ⇒ 走全量（行件进宿主缓存）⇒ 之后每轮必落空。
  - **更严重的一条（当前只有无头证据，真机上没有页面触发）**：C 的 created 腿（L4929）拿注入行节点切片直调
    `build_widgets_recursive`，**绕过宿主止步规则** ⇒ 单 Repeater 嵌 `ScrollView` 的页面闸门会放行、增量会「做成」，
    但新行建进**主注册表**，而宿主的 `content_template` 是建件当时 `component.children.clone()` 的快照
    （`widget_trait.rs` L20666-20675），只有 `set_content_template` 才清缓存重建（`scrollview.rs` L809）——增量档
    既不重建宿主也不换模板 ⇒ **新行不上屏、不参与命中**，`request_full_render()` 也救不回来。这是 C/D 接线**新引入
    的错画回归面**（已由 F 的判据⑧ 在闸门挡住；那例已从头等分叉取证改写为修复回归
    `scrollview_hosted_rows_stay_in_the_host_cache_after_gate_eight`）。

  ⇒ 本条**不得视为验收通过**：判据 3 的真机 A/B 已做但对象是「两档同路」，判据 4 要省的建件成本在真机上**一两都没省**。
  门禁复跑 core **1449 passed / 4 ignored**、ui **156 passed**（零回归零告警，2026-12-11；F 批次加两例后为 1451）。
- [~] **F · E 复验引出的范围缺陷处置（2026-12-11 立，同日按用户裁决取出路 1「判据⑧ 显式拒」交付并真机复采）**：
  1. **已交付 · 判据⑧ 显式拒**：Repeater 锚点的**祖先链**上出现内层宿主 tag ⇒ 闸门直接返 `None`，把
     `survivor-unbuilt` 的空落前移成一条可读拒因，并顺手堵住上面第二条错画面。实装三处：拒因块 L5152-5161
     （**执行上紧跟 ①**，故文档表里虽排末位、日志中却会盖过后面的 ④⑤⑤b —— 不是重复判据，只是早退）、
     名单 `inner_host_tag` L5238（11 个 tag：`ScrollView`/`Badge`/`Dialog`/`Drawer`/`FloatLayout`/`Splitter`/
     `MenuBar`/`ToolBar`/`SpeedDial`/`Dropdown`/`Tab`）、追链 `find_host_ancestor` L5259。名单逐条对齐
     `build_widgets_recursive` 的止步臂（L10358-10407 + `Tab` 专用臂 L10408），函数文档写明「改那一处必须同步改
     这里：多一项 ⇒ 错画，少一项 ⇒ 白落空一轮」。**两条口径**：一、只追祖先链、**不查注入子树内部**——行里
     自己嵌一个 `ScrollView` 合法（那宿主照常进主表），拦的只是「Repeater 住在宿主的内容区里」；二、⑧ 的名单与
     ④ 的浮层名单本就不同（④ 取 `is_floating_component` = `huiyu-gui-ui/src/tree/locate.rs` L59，不含
     ScrollView/Badge/Splitter/MenuBar/ToolBar/Dropdown/Tab），别当冗余。同一事实仓内早有先例：advice 10.6 的
     流层对账文档 L3068-3070、GridView 真实件档的孤儿告警 L8259-8262（「嵌在 ScrollView / Dialog / Tab /
     Splitter 等宿主自持容器里」）。
  2. **未采纳 · 结构性扩面**：让 C 认得宿主内层件——下钻宿主、走 ScrollView 那套内层插入/摘除 API、通知宿主重建
     `cached_widget_map`（或改 `content_template`），另需重定内层件的脏区与整帧重绘口径。工作量与风险高一个量级，
     且会碰 M31/虚拟化那条链 ⇒ **须先单独评审，本批不做**。M106 的可用面自此定格为「Repeater 直接挂在普通布局
     容器下的页面」，宿主内层列表整体在收益面之外。
  3. **仍待决**：「行模板带 `if/else`（⇒⑤b 恒拒）」要不要补布局族烘值覆盖——A 阶段偏差 2 那笔欠债原样留着；⑧
     只是把它盖在更靠前的拒因之后，一旦将来放开宿主内层（出路 2），它立刻重新变成主瓶颈。

  **F 的交付证据**（读数与命令见 [CpuPerfReport · §8.4](CpuPerfReport.md)）：门禁 core **1451 passed / 4 ignored**、
  ui **156 passed**、`cargo test --no-run` 零告警、release 重建通过（唯二 warning 是 `tally_unresolved_layout_bindings`
  never-used —— 其唯一调用点 L4745 在 `#[cfg(debug_assertions)]` 块内，属存量、非本批引入）；
  `repeater_incremental_tests` 19 例 → **21 例**（⑧ 的正反两例 L14935 / L14949，夹具 `wrapped` L14794 把整棵展开树
  包进指定容器），E 那例错画取证改写为修复回归 `scrollview_hosted_rows_stay_in_the_host_cache_after_gate_eight`
  （L15441）。真机同 exe 两档 × 两轮复采：repeater 页 f2–f6 五轮、conditional_branch 页三轮**全部改由
  `repeater.gate: 拒于⑧` 拦下**，日志里 `repeater.bail:` 与 `bail=survivor-unbuilt` 彻底消失；像素 A/B 两轮 7+7 帧
  + 3+3 帧 **diffPix=0 / maxDelta=0**，第二轮 PNG 的 sha 与第一轮逐帧相同；建件腿均值第一轮 13.79 vs 10.52ms、
  第二轮 11.44 vs 11.14ms ⇒ 跨轮抖动大于跨档差，判两档同路、差值属噪声。

  **代价（不粉饰）**：立项 3 期 + E 复验 + F 收口，**M106 收益面自此归零**——示例项目仅有的两个 Repeater 页，其行
  都落在宿主 `ScrollView` 内层，闸门放行面在真实页面上是空集。本批换回的是十条拒因的确定性、一条宿主内层的边界
  结论与 21 例常驻门禁。E 条目保持 `[~]`、「验收通过」不得勾；F 也不勾 `[x]`，因出路 2 与 ⑤b 欠债仍在册。

**前提确认（2026-12-10 代码取证）**

1. **模板内 `{{行字段}}`/`{{index}}` 被烘成字面量、不再是绑定**（repeater.rs L284-321，数字型布局属性经
   `coerce_baked_layout_value` L387 还原为 `Number/Weight/MatchParent/Values`）⇒ survivor 不会自动跟数据刷新，
   须靠 B 的重烘比对 + A 的 `apply_baked_attrs`；**指纹要在类型化之后比**，比原始串会把 `Number(24,"px")`
   与 `"24px"` 判成变化。
2. **行数据解不出的字段原样保留绑定形态**（L242、L287-291；`Expression` 只有 `hidden` 键按行求值 L297-302）
   ⇒ 这类件仍进 `attr_bindings` 走绑定重放 ⇒ 增量路径**不能整段跳过 RE-SYNC**（立项前的一版判断据此修正），
   只能按触及 id 收窄，或在闸门⑤直接回落。
   **2026-12-11 定案取后者**：闸门⑤ 把「烘值后仍有残留绑定」整类拒回全量，于是 C 根本不需要搬那十几条
   snapshot/restore 与 RE-SYNC 腿（代价：带视图级绑定的行模板拿不到增量收益，见 C 条目口径差 1）。
3. **`set_position`/`set_size` 是必填 trait 方法**（widget_trait.rs L326-327，无默认体），全仓 6 处空实现
   （L25011/L25077/L25417/L25970/L27077、custom_widget.rs L356）**均为 `#[cfg(test)]` 探针**，内置件无一空转
   ⇒ survivor 刷几何对内置件普遍成立；唯一风险面是 B 通道 `register_custom_widget` 的自实现（factory 签名
   custom_widget.rs L381 能拿到 `&LayoutResult` 却可无视），故入 D 条件⑥。
   **已被 A 的等价单测证实**：`apply_widget_rect_tracks_layout_and_moves_the_widget` 对 Label/Button/Image/
   MouseArea/HLayout 跳例断言「建件矩形 == `layout.*`」+「刷同矩形不变 / 刷新矩形生效」——即各 tag 臂
   确实只直传 `layout.x/y/width/height`（该函数内 `layout.` 仅此四种形态、共 93 处）。

**验收判据**

1. **件表守恒**：增量前后非该 Repeater 作用域的件 **id 与实例指针均不变**（`Arc::ptr_eq`），防误伤他树。
   —— 无头部分已由 `repeater_incremental_tests` 的增长/收缩两例覆盖（接线后的真机回归仍靠判据 3 的 A/B）。
2. **反查不变**：`repeater_context`（L9371）/ `repeater_item_field`（L9389）在增删行后仍指对行与字段
   （应用侧 `open_attachment` 这类按 `widget_id` 反查的回调不得失效）。
3. **行为等价**：同一交互序列在闸门「强开 / 强关」两档下像素一致（同 exe A/B，仿附录 A.6 的 `*_STRICT` 口径）。
   —— **2026-12-11 已执行**（[CpuPerfReport · §8](CpuPerfReport.md)：repeater 页七帧 + conditional_branch 页三帧，
   两档逐帧 diffPix=0）。⚠ 但这一条**当前不可判定**：默认档在真机上一次增量都没做成，两档走的是同一条全量路
   ⇒ 像素全等只证明「回落等价」，不证明「增量与全量等价」。后者的真机验证缺靶页（需要一个「单 Repeater +
   模板无布局族/伪类行绑定 + 不在宿主内层」的页面），无头侧则由 `repeater_incremental_tests` 的实例守恒 /
   祖先位移 / 文本刷新三例充当代替。
   **2026-12-11 F 修后复采**：两页共 10 轮全改由 ⑧ 拦下，两轮像素 A/B（7+7 帧 + 3+3 帧）仍逐帧全等 ⇒ 结论不变
   （两档同路、绿得平凡），但补法已明确——先造一个「单 Repeater + 模板无布局族/伪类行绑定 + 不在宿主内层」的靶页。
4. **收益口径**：本条省的是建件 + 十余条状态搬运，**不是重绘**；收起/展开会让内容整体位移，survivor 几何必变，
   故不以渲染读数充当证据。—— **2026-12-11 真机实测：这笔成本一分没省**（做成率 0/7，见 E 条目与 §8.1）；
   **F 的判据⑧ 之后照旧一分没省**，只是落空更早：白付的那一遍差分与对账省掉了，建件腿仍是整树重建
   （§8.4 两档均值同量级）。

**边界与不做**：不动 GridView 的可视区重注（`bake_window` 那条链属 M31）；不收窄整树 `locate`（`locate.rs` L1286 起
全部 `pub fn` 只吃整棵树，无子树重排入口，另立项再议）；不覆盖 resize / 热重载 / 绑定重放 / Table 变高；
**不拆 L4589 的 `request_full_render()`**（接线后现值 L4732）——其成因注释（现 L4728-4731：新实例防残影态归零 ⇒
增量渲染不刷父底 ⇒ 文字变短留残影）仍成立，安全条件只有「纯尾部追加 ∧ survivor 几何不变」，要动另立 1b
子项并附残影复现用例。**C 已接线后本条边界照守**：增量档收尾同样调 `reg.request_full_render()`（现值 L4953），
即「本批次只省建件、不省重绘」在代码里可直接验。

---

## 维护规则

1. 本文件只保留未完成项与必要验收；完成项、明确不做和历史结清移入 [RoadmapFinished.md](RoadmapFinished.md)，不另留已关闭清单。
2. 新条目标明来源、优先级和可验证判据；组件用法回写 documents，性能数字只在 CpuPerfReport 维护。
3. [ ] 表示未做，[~] 表示部分交付或待验；实现完成不能代替 OS 真机、性能或跨端证据。
4. 用户授权结清须注明未执行的验收，不得改写为通过；已证伪缺陷必须另留待办。
5. 改标题同步入站锚点，ReadMe 摘要与当前在册状态一致。
