# Huiyu GUI Roadmap

> 本文件是项目路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

## 已完成基线（2026-10）

| 能力 | 状态 | 依据 |
|------|------|------|
| 桌面（Windows / Linux / macOS） | ✅ 实测 | winit + softbuffer + tiny-skia 全软渲；exe 单文件分发 |
| Web（WASM） | ✅ 实测 | wasm-pack 出包，canvas 全屏（CSS 100vw/100vh），浏览器渲染验证通过 |
| Android（arm64-v8a） | ✅ debug APK 实测出包 | rust-lld + NDK sysroot 交叉链接，Gradle 壳工程由 `huiyu-gui-build` 内嵌模板生成到 `huiyu-gui-example/android/`（含 SAF 回投 Activity），33MB 可 adb install |
| 组件库 | ✅ 50+ DSL 组件 | 索引见 ReadMe §2；文档 `huiyu-gui/documents/` |
| 主题 / 数据绑定 / 快捷键 / 脏矩形增量提交 | ✅ | ReadMe §5/§6.9/§6.10 |
| 平台后端成员拆分 | ✅ | `huiyu-gui-platform-desktop / -web / -android` 三成员 + 门面六 feature（windows/linux/mac/web/android/ios） |
| 三端统一入口宏 `app_main!` | ✅ | 门面 `huiyu-gui/src/lib.rs`；用法 ReadMe §3.1 |
| 触摸事件接通（原 M1.5） | ✅ | 三平台 handler Touch→鼠标语义映射 + web `touch-action:none`；真机/浏览器联动验证经用户确认 |
| 平台能力补齐（原 M2，P1） | ✅ | 三端剪贴板/文件选择统一抽象（能力槽+`picked://` 动态资源表）、Upload 接线、Android AAB+签名模板、`huiyu-gui-build` 内嵌构建管线（`assets/build_android.ps1`）、Android sys-audio 编译通路；能力矩阵无空洞（Web 音频明确「不支持」记录） |
| 组件体验与主题（原 M2.5，P1） | ✅ | 经用户确认处理完毕 |
| 渲染与文本（原 M3，P1） | ✅ | 经用户确认处理完毕 |
| 工程质量（原 M4，P2） | ✅ | 经用户确认处理完毕 |
| iOS 集成（原 M1，P0） | ✅ 关闭 | 经用户确认不再作为待办跟踪 |

---

## M5 · 生态（P3，远期）

- [x] 组件文档站点化（mdBook：`site/book.toml` + `huiyu-gui/documents/SUMMARY.md` 索引 60 篇分 8 组；
      `mdbook build site` 通过（64 页 + 全文检索索引 searchindex 生成），`mdbook serve site` 本地预览，
      静态产物 `site/_build/` 已 gitignore；用法见 ReadMe §11）
- [ ] `.ui` 可视化设计器（所见即所得生成 DSL，反解现有 `.ui` 全集为前提）
- [ ] 图表等高级组件持续扩充（对照 `assets/ac/` 示例覆盖面）
      - [x] Chart 扩充 4 种新图表类型：area(面积图)、donut(环形图)、gauge(仪表盘)、stacked-bar(堆叠柱状图)，合计 11 种；
            新增 `center-text`、`gauge-min`/`gauge-max` 属性；示例 `chart.ui` / 文档 `chart.md` 已同步
      - [x] Chart 再扩充 4 种类型：rose(玫瑰图/南丁格尔)、funnel(漏斗图，图例含占首层转化率)、heatmap(热力图，
            新增 `matrix`/`categories-y` 属性)、waterfall(瀑布图，支持负增量与 0 基线双向轴)，合计 15 种；
            示例 `chart.ui` 第 9-12 节、文档 `chart.md`、别名单测与 `split_matrix` 解析测试已同步（cargo test chart 5/5）
      - [x] Chart 第三轮扩充 4 种类型：bubble(气泡图，新增 `bubble-size` 第三维、面积∝sqrt 映射、大先画小后画防遮挡)、
            kline(K线/蜡烛图，复用 matrix 每行 open/close/low/high、红涨绿跌、colors 前两项可覆涨跌色)、
            stacked-area(堆叠面积图)、percent-bar(百分比堆叠柱，Y 轴固定 0-100)，合计 19 种；
            堆叠类图双系列图例/第二系列色抽取为 `draw_two_series_legend`/`second_color` 公用助手（stacked-bar 同步复用）；
            示例 `chart.ui` 第 13-15 节、文档 `chart.md`、别名与 `kline_rows` 行过滤单测已同步
            （cargo test chart 6/6；example 重烤后 11/11，实机观感待用户确认）

**验收**：文档站点已达成（mdbook serve 可浏览 + 内置全文检索）；设计器/图表项按分期计划推进。

---

## M6 · 平台与渲染扩展（P2）

> 触发来源：用户诉求（2026-10）

- [ ] iOS 适配（重新纳入待办）：`huiyu-gui-platform-ios` 后端在既有两段式打包（Windows 编译 staticlib + Mac XcodeGen 组装）基础上补齐真机运行与交互事件接通，达可交付验收
- [x] 通过 wgpu 支持 3D 渲染：`3d` feature 下引入 wgpu 后端承载 3D 图元/场景；**3D 能力由独立 `3d` feature 门控
      （`3d` 自动开启 `gpu`，`gpu` 为纯 2D GPU 呈现）**——未开启 `3d` 时 Scene3D 组件编译期整体剔除，
      DSL 中 `Scene3D` 标签按未知控件跳过不创建（无占位渲染）。实现：`huiyu-gui-core/src/render3d/`
      （types/uniforms/primitives/pipeline/texture + GpuContext 离屏 FBO + WGSL Cook-Torrance PBR），
      组件 `component/widget/scene3d.rs`（全局视口收集器 + auto-rotate tick + 整树帧标志），合成接入 `window/wgpu_surface.rs`
      （present 内 3D 离屏 pass + 单合成 pass 以矩形 quad 叠加到 swapchain，保留 2D UI 层）；hover 闪烁以
      mark/take_full_tree_render 显式整树帧判据根治。示例 `assets/ac/scene3d.ui`、文档 `documents/scene3d.md`；
      `--features 3d / gpu / 无门控` 三配置 check + `cargo test --features 3d render3d`（9 项）均通过。
      Scene3D 后续完整能力规划见 M8

**验收**：iOS 项以真机安装运行 + 鼠标/触摸联动为准；3D 项以 `cargo run -p huiyu-gui-example --features 3d` 渲染 3D 示例通过为准，且仅开 `gpu` / 全关时页面无 Scene3D 组件。

---

## M7 · Html/WebView 组件完善（P2）

> 触发来源：用户诉求（2026-10）。背景：Html 组件已支持 `src`/`url` 内嵌网页、`target="_blank"` 链接拦截转同窗，
> 叠加模型（webview 恒最上层、不被 HuiYu 组件遮挡、不参与裁剪/滚动）为固有约束。以下按优先级分组，编号沿用评估清单。

**已完成**
- [x] resize / DPI 重建 / 局部刷新引发的整树 re-sync 每次 `load_url` 导致网页重新加载（丢滚动位置与表单状态）——
      `webviews` 表值改为 `(WebView, 上次内容)`，`HtmlContent` 加 `PartialEq`，Upsert 内容未变则仅 `set_bounds` 跳过导航
      （desktop 与 ios 后端同步修改；`Navigate` 不改记上次内容，故用户点链接后 resize 不回退页面）
- [x] **新建「原生侧→DSL 回调」事件总线**：core 新增 `UserEvent::HtmlEvent(HtmlEventMsg)` + `HtmlEventKind{Load/Navigate/TitleChange/Message/EvalResult}`
      + `EventType::{HtmlLoad/HtmlNavigate/HtmlTitleChange/HtmlMessage/HtmlEvalResult}`（`from_str` 映 `load/navigate/titlechange/message/evalresult`）；
      `WidgetFactory::dispatch_html_event(window_id, handle, kind)` 据 `window_id`→`view_id`、`handle`→组件数字 id 路由命中 `@事件` 回调（载荷写 `item_data`+`value`）。
      下列 #3/#4/#5/#6/#7 均建立在此总线上，desktop/ios 接线、web/android 兑底不产出。

**A 正确性 / 体验**
- [x] #2 `target="_blank"` / `window.open` 策略可配：新增 `new-window: same|deny|external` 属性（same=本窗导航、deny=忽略、
      external=转系统默认浏览器打开）。desktop 用 `std::process::Command`(cmd/open/xdg-open)，iOS 降级为日志记录
- [x] #3 加载态反馈：接 wry `with_on_page_load_handler`（Started/Finished）+ 创建失败 `Load("error")` → `@load` 事件

**B 功能补全**
- [x] #4 JS 结果取回：接 `evaluate_script_with_callback`→ `platform::html_evaluate_result`，结果经 `@evalresult` 异步回投；
      `html.md` 中「evaluate 只写不回、无法取回结果」的过时表述已订正
- [x] #5 JS↔Rust 数据桥：接 `with_ipc_handler`（网页 `window.ipc.postMessage` → Rust `@message` 事件），补齐真正的外→内通信
- [x] #6 导航历史与白名单：`go_back` / `go_forward` / `reload` 命令（`html_go_back`/`html_go_forward`/`html_reload`），
      加 `with_navigation_handler`（hosts 白名单）与 `@navigate` 事件；
      `can_go_back`/`can_go_forward` 查询接口：`html_query_history` + `@historystate` 事件回投（payload="can_back=true,can_forward=false"）
- [x] #7 标题变化：`with_document_title_changed_handler` → `@titlechange` 事件

**C 健壮性**
- [x] #8 审计同类「函数词被当属性名」的 tokenizer panic 隐患：`url` 是唯一带副作用解析的关键字（lookahead 已修），
      新增 3 条回归单测（url 作属性名 / url() 函数值 / 两者同行）
- [x] #9 `build_as_child` 失败除 `warn` 外回投 `@load("error")` 供业务侧感知
- [x] #10 重入创建防护：`creating: HashSet<(u64,String)>` 守卫已入位（desktop/ios）

**D 文档 / 示例**
- [x] #11 `huiyu-gui-example` 演示页增加内外交互闭环（@load/@message/@evalresult 回显 + 导航历史 + eval 取回 + JS→Rust IPC）
- [x] #12 Web 端 `target="_blank"`（iframe allow-popups）与桌面同窗拦截差异已补进 `html.md` / ReadMe

**E 平台 / 远期**
- [ ] #13 Android 真嵌 WebView（需自定义 Activity，非当前叠加模型）
- [x] #14 ScrollView 内的 Html 跟随平移：扩展 `collect_html_ops` / `find_html_widget_id_by_handle` 穿透 ScrollView 内层，
      新增 `update_html_overlay_for_scroll` 在 `handle_mouse_wheel` / `handle_mouse_drag` 每次滚动后将 webview 叠加层
      重新定位到屏幕坐标（内容 y − scroll_offset），完全滚出视口时自动隐藏

**验收**：#1–#14 均 `cargo check -p huiyu-gui-platform-desktop --features sys-webview` + `cargo test -p huiyu-gui-example html` 通过；
事件回投的实机交互（点链接 / 页面 IPC）待 `cargo run -p huiyu-gui-example` 真机验证。文档（ReadMe §8.3 / `documents/html.md`）已同步。

---

## M8 · Scene3D 3D 渲染能力完善（P2）

> 触发来源：用户诉求（2026-10）。基线：M6 的 wgpu 3D 已落地并以独立 `3d` feature 门控（`3d` 自动开 `gpu`）。
> 现状能力（源码核实）：程序化网格仅 cube/sphere(32×32)/plane 三种；单方向光 + 环境光（`SceneUniform` 只取 `lights[0]`）；
> 单 PBR 材质（baseColor/metallic/roughness，纹理槽恒绑 1×1 白图，贴图工厂 `texture.rs` 已备未接线）；
> 单实体 auto-rotate（硬编码 rotY×rotX(0.3)）；相机固定 (0,1,distance) 注视原点；离屏按 (槽位,宽,高) 缓存 + 单 pass quad 叠加，
> 背景 clear 硬编码 navy，不感知 2D 裁剪/滚动，3D 恒在 2D blit 之上。以下按域分组列完整功能计划，各域独立可验收、分期交付。
>
> **2026-10 分档交付（本批）**：经用户确认按「分档推进」执行——本批实现可编译、可单测/无头回读验证的项
> （A1/A2/A3/B1/B2/C1/C2/D1/E2/F3/G1 + H）；重型/需肉眼验收项（B3/C3/C4/D2/D3/E1 动画体系/F1/F2/F4/F5/G2/G3/G4）
> 明确标注后续。验证依据：`cargo test -p huiyu-gui-core --features 3d render3d` 14/14（含 headless 离屏回读×2、
> 新图元×2、多光打包/截断×2、GLB 解析×2）；`--features 3d / gpu / 无门控` 三配置 check 零警告。
> 注：本批无肉眼验证环境，示例页新能力（多实体/贴图/透明背景等）的实机观感待用户 `cargo run -p huiyu-gui-example --features 3d` 确认。

**A 几何与模型加载**
- [x] A1 程序化图元扩充：cylinder、cone、torus、capsule（`primitives.rs` + `ensure_mesh` 注册表 + DSL `mesh` 枚举；
      单测验证顶点数/单位法线/索引越界）
- [x] A2 glTF 2.0 模型加载（.glb/内嵌 .gltf）：`gltf` crate（仅 import+utils，3d 门控）CPU 解析第一个 mesh 的全部
      primitive（位置/法线/UV0/索引，缺法线/UV 兑底），按路径全局缓存 + 负缓存；GpuContext 首渲惰性上传；
      DSL `model="x.glb"`（mesh 自动为 gltf）。**范围限制**（如实标注）：不支持节点层级变换/多 mesh/内嵌贴图材质
      （PBR 参数由 Scene3D 属性提供）；骨架蒙皮解析后丢弃（见 E3）。验收：GLB 手工样本解析单测通过；实机加载外部
      glb 待用户提供模型后确认
- [x] A3 多实体场景：DSL `<Entity3D>` 子标签（mesh/model/材质/position/scale/rotation-offset/各自 auto-rotate），
      无子标签时顶层属性驱动隐式单实体（旧页面行为不变）；工厂臂 children 解析 + `Viewport3DEntry.entities` 多实体绘制

**B 材质与纹理**
- [x] B1 baseColor 贴图接线：`texture` 属性 → `asset_image::load_rgba`（AssetProvider + image 解码 + 全局解码缓存）
      → `TextureHandle::from_rgba` → model binding 1 真实绑定；无贴图/加载失败回退 1×1 白图（等价纯色）
- [x] B2 材质参数补全：`uv-tiling`/`uv-offset`（sampler 改 Repeat 寻址，顶点级 UV 变换）、`emissive`（tonemap 前叠加）、
      `unlit`（shader 提前返回分支，仅 γ 校正）；`ModelUniform` 128B 布局测试钩钉
- [ ] B3 法线贴图 + metallic-roughness 贴图（需 TBN 矩阵与多纹理槽扩展）——**后续批次**

**C 光照与环境**
- [x] C1 多光源：`SceneUniform` 扩为光源数组（GpuLight 48B×4，MAX_LIGHTS=4，超限截断），directional + point
      （点光位置 + smooth 窗口衰减 `clamp(1-d/r,0,1)²`），DSL `<Light>` 子标签；WGSL 多光循环累加，
      diffuse/f0 由基础色独立导出（glTF 规范）；uniform 映射/截断单测通过。
      （验收细分：headless 回读区分两盏不同位置点光的光照差异未做，待后续）
- [x] C2 背景可配：`background` 属性（sRGB→线性）替换硬编码 navy clear，同时驱动离屏清屏与 2D 占位底色（一致不闪）
- [ ] C3 方向光阴影映射（shadow map + PCF）——**后续批次**（需深度预 pass + 第二 render target）
- [ ] C4 IBL/环境光贴图——**后续批次**

**D 相机与交互**
- [x] D1 相机属性补全：`camera-position`/`camera-target`/`camera-near`/`camera-far`（`camera-up` 保持固定 Y，未暴露——
      奇异点处理成本高、用例罕见）
- [ ] D2 orbit 交互：视口内拖拽旋转/滚轮缩放——**后续批次**（需接入事件派发链 + 连续 mark_dirty）
- [ ] D3 拾取与事件——**后续批次**

**E 动画**
- [ ] E1 实体变换动画：实体 position/rotation/scale 静态属性已可用（A3），但接入 PropertyAnimation/关键帧/ViewModel
      驱动——**后续批次**
- [x] E2 旋转参数化：`rotation-axis`（任意转轴，无需归一化）+ 实体级 `rotation-offset`（初始欧拉角），
      替换硬编码 rotY×rotX(0.3)；每实体独立转角推进
- [ ] E3 glTF 骨架动画：**明确不做**（本里程碑范围外；蒙皮数据解析后丢弃，需动画夹/骨骼缓冲/每帧 skinning UB 整套体系）

**F 合成与 2D/3D 集成**
- [ ] F1 视口裁剪与滚动跟随——**后续批次**
- [ ] F2 z-order 可控——**后续批次**
- [x] F3 透明合成（实现层）：`background` 带 alpha（如 `#1a1a2680`）时离屏 clear alpha<1，合成 quad 管线本就
      straight-alpha 混合 → 3D 区域与 2D 底层透明叠加；2D 占位色同步 alpha。实机观感待用户确认
- [ ] F4 命令式 API 与数据绑定——**后续批次**
- [ ] F5 多窗口健壮性（收集器按 window_id 路由）——**后续批次**（单窗用例不受影响，维持已知限制）

**G 性能与质量**
- [x] G1 逐帧分配削减：scene/model/quad 三类 uniform 缓冲+绑定组按稳定 key 池化（尺寸/贴图路径入 key，变更自动重建），
      每帧仅 `write_buffer` + `bg.clone()`；网格/glTF/贴图/离屏目标跨帧缓存；buffer 加 COPY_DST
- [ ] G2 可选 MSAA：`msaa: 1|4` 属性——**后续批次**（基础设施已在 OffscreenTargets，GL 后端 resolve 兼容性需真机矩阵）
- [ ] G3 隐藏页暂停 tick——**后续批次**
- [ ] G4 分数缩放回归实测——待实机验收（scale 折算链路已随池化 key 一致性保留）

**H 文档、示例与测试**
- [x] H1 `documents/scene3d.md` 全量重写同步（多实体/多光/贴图/glTF/新属性表/管线时序）；ReadMe §8.5 四处
      Scene3D 门控描述订正 gpu→3d
- [x] H2 `assets/ac/scene3d.ui` 扩充：新图元行（cylinder/cone/torus/capsule + rotation-axis）、多实体+方向光/点光
      （`<Entity3D>`/`<Light>` 实法）、贴图×uv-tiling/unlit/半透明背景对比。
      glTF 演示需外部 .glb 资产、orbit 演示依赖 D2，均未入本批
- [x] H3 测试矩阵：render3d 14 项（新图元单位法线/索引合法性、uniform 尺寸/多光映射/截断、GLB 解析/负缓存、
      headless 离屏回读 + 合成时序×2）；`--features 3d / gpu / 无门控` 三配置 check + 示例注册测试已入本批门禁，
      作为后续常驻回归

**建议交付序**（首批已按此推进）：A1/B1/C1/G1 本批完成；下批候选：D2 → F1 → C3/C4 → B3 → 其余按需求推进。

**验收**：各子项以其描述行为可见 + 对应 headless 回读/单测通过 + 三 feature 配置编译全绿为准；全部子项完成或明确标注不做的范围后关闭里程碑。条目状态变化随开发同步更新。

---

## 维护规则

1. 完成项移入「已完成基线」表并附依据（实测/链接）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因。
