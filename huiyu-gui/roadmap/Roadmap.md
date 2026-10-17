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

**验收**：文档站点已达成（mdbook serve 可浏览 + 内置全文检索）；设计器/图表项按分期计划推进。

---

## M6 · 平台与渲染扩展（P2）

> 触发来源：用户诉求（2026-10）

- [ ] iOS 适配（重新纳入待办）：`huiyu-gui-platform-ios` 后端在既有两段式打包（Windows 编译 staticlib + Mac XcodeGen 组装）基础上补齐真机运行与交互事件接通，达可交付验收
- [x] 通过 wgpu 支持 3D 渲染：`gpu` feature 下引入 wgpu 后端承载 3D 图元/场景；**3D 能力为 `gpu` feature
      门控的硬前提**——未开启 `feature/gpu` 时 Scene3D 组件编译期保留（DSL 解析正常）、运行期在视口区绘制
      「需要启用 gpu feature」占位提示；2D 仍走既有 tiny-skia 软渲通路。实现：`huiyu-gui-core/src/render3d/`
      （types/uniforms/primitives/pipeline/texture + GpuContext 离屏 FBO/MSAA resolve + WGSL Cook-Torrance PBR），
      组件 `component/widget/scene3d.rs`（全局视口收集器 + auto-rotate tick），合成接入 `window/wgpu_surface.rs`
      （present 内 3D 离屏 pass + 单合成 pass 以矩形 quad 叠加到 swapchain，保留 2D UI 层）。示例 `assets/ac/scene3d.ui`、
      文档 `documents/scene3d.md`；`cargo check -p huiyu-gui-core --features gpu` / 无 gpu / `cargo test -- primitives` 均通过

**验收**：iOS 项以真机安装运行 + 鼠标/触摸联动为准；3D 项以 `cargo run --features gpu` 渲染 3D 示例通过为准，且关闭 `gpu` 时示例明确失败提示需开启该 feature。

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

## 维护规则

1. 完成项移入「已完成基线」表并附依据（实测/链接）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因。
