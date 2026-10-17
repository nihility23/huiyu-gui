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

**A 几何与模型加载**
- [ ] A1 程序化图元扩充：cylinder、cone、torus、capsule（`render3d/primitives.rs` 扩展 + `ensure_mesh` 注册表 + DSL `mesh` 枚举）
- [ ] A2 glTF 2.0 模型加载（.glb/.gltf）：节点层级/索引网格/UV/baseColor 纹理；DSL 新增 `model-src` 属性，资源路径走既有
      FsAssetProvider/`picked://` 动态资源表；验收：示例加载一个外部 glb 场景渲染正确
- [ ] A3 多实体场景：DSL 支持嵌套 `<Entity3D>` 子标签（mesh/位置/旋转/缩放/材质覆盖），替代当前隐式单 entity；
      `Viewport3DEntry.entities` 通道已就绪，只差 DSL 解析与工厂接线

**B 材质与纹理**
- [ ] B1 baseColor 贴图接线：图片解码（png/jpg→RGBA）→ `TextureHandle::from_rgba` 真实绑定（当前恒绑 1×1 白占位），
      新增 `texture` 属性；回归例用 `checkerboard` 验证 UV 映射
- [ ] B2 材质参数补全：UV tiling/offset、emissive 自发光色、unlit 无光照模式（shader 分支或独立管线）
- [ ] B3 法线贴图 + metallic-roughness 贴图（随 A2 对齐 glTF PBR metallic-roughness 工作流）

**C 光照与环境**
- [ ] C1 多光源：`SceneUniform` 扩为光源数组（directional + point + spot，上限 8），DSL 嵌套 `<Light>` 子标签；
      验收：headless 回读测试区分两盏不同位置点光的光照差异
- [ ] C2 背景可配：`background-color` 属性替换硬编码 navy clear（`render3d/mod.rs` clear 色与 `scene3d.rs` 2D 垫底色两处同步）
- [ ] C3 方向光阴影映射（shadow map + PCF 软阴影）
- [ ] C4 IBL/环境光贴图：金属材质反射保真依赖此项链；先行简化版（纯色辐照 + 程序环境球），后接 glTF 纹理

**D 相机与交互**
- [ ] D1 相机属性补全：`camera-position`/`camera-target`/`camera-up`（当前位置固定 (0,1,camera-distance) 注视原点）
- [ ] D2 orbit 交互：视口内左拖旋转 / 滚轮缩放 / 右拖平移（命中测试经 MouseArea 链，更新球坐标参数 + mark_dirty 连续重绘）
- [ ] D3 拾取与事件：点击拾取（逆 MVP + 包围球/深度测试），派发 `@click` 回调载荷 entity id；为 3D 对象预留鼠标事件透传

**E 动画**
- [ ] E1 实体变换动画：position/rotation/scale 接入既有 PropertyAnimation/关键帧体系（ViewModel 数据绑定可驱动）
- [ ] E2 旋转参数化：auto-rotate 扩展为旋转轴向量 + 速度向量（替换硬编码 rotY×rotX(0.3)）
- [ ] E3 glTF 骨架动画（A2 后）：skinning + 动画夹播放，tick 链驱动（含 ScrollView 内双接线约束）

**F 合成与 2D/3D 集成**
- [ ] F1 视口裁剪与滚动跟随：合成 quad 遵守父容器 clip 与 ScrollView 视口（滚出裁剪/隐藏；当前整矩形恒盖 UI 上不裁剪）
- [ ] F2 z-order 可控：`layer="above|below"` 语义，使弹窗/下拉等浮动 2D 组件可盖在 3D 之上（当前单 pass 时序 3D 恒在 2D blit 之上）
- [ ] F3 透明合成：`background="transparent"` 时 3D 结果与 2D 下层背景 alpha 混合（quad 输出带 alpha）
- [ ] F4 命令式 API 与数据绑定：global_api 增加 Scene3D 控制槽（增删实体/改变换/改材质）；`{{}}` 属性绑定覆盖 3D 属性
- [ ] F5 多窗口健壮性：全局 `VIEWPORT_COLLECTOR`/`FULL_TREE_RENDERED` 按 window_id 路由（当前多窗共享存在串扰风险，已知限制）

**G 性能与质量**
- [ ] G1 逐帧分配削减：uniform buffer/bind group 按 (视口,实体) 缓存或 staging 池化（当前每帧每实体 create_buffer_init×2 + create_bind_group×2）
- [ ] G2 可选 MSAA：`msaa: 1|4` 属性（当前默认单采样系 GL 后端 resolve 兼容性所致，按选项开启 + 后端自动回退）
- [ ] G3 动画帧率控制：页面隐藏/不可见时暂停 auto-rotate tick 推帧，避免离屏 GPU 空耗
- [ ] G4 分数缩放回归：125%/150% DPI 下离屏尺寸与 quad rect 物理像素折算对齐（scale 已传入，需实测验收）

**H 文档、示例与测试**
- [ ] H1 `documents/scene3d.md` / ReadMe 随各域落地同步（含 `3d` feature 语义：自动开 gpu、未开时 DSL 跳过 Scene3D）
- [ ] H2 `assets/ac/scene3d.ui` 扩展示例：多实体/贴图/orbit 交互/glTF 演示页
- [ ] H3 测试矩阵：render3d headless 回读族扩展（新图元逐一、UV checkerboard、glb 解析快照、阴影烟雾）；
      `--features 3d / gpu / 无门控` 三配置 check 作为常驻门禁

**建议交付序**：A1 → B1 → C1 → D2 → A2 → F1/F3 → C3/C4 → 其余按需求推进。

**验收**：各子项以其描述行为可见 + 对应 headless 回读/单测通过 + 三 feature 配置编译全绿为准；全部子项完成或明确标注不做的范围后关闭里程碑。条目状态变化随开发同步更新。

---

## 维护规则

1. 完成项移入「已完成基线」表并附依据（实测/链接）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因。
