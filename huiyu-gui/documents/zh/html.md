# Html 网页

## 概述

Html 组件在窗口上嵌入一块**系统 WebView**（真实网页）。它实现了 `Widget` trait，可通过 `.ui` 文件的 `Html` 标签声明，在布局里占据一个矩形；实际网页由各平台 backend 把原生 webview / iframe 定位到该矩形的物理像素区域。

本框架为**软件渲染**（tiny-skia → softbuffer / wgpu），[wry](https://docs.rs/wry) 无法把网页画进我们的 framebuffer，它在桌面 / iOS 创建的是**原生子窗口 webview**，叠加在窗口客户区之上；Web(wasm) 端则以绝对定位的 `<iframe>` 叠加在满屏 `<canvas>` 之上。

特性由 feature `sys-webview` 门控（**默认关闭**）：

- **关闭时**：`platform::webview_available()` 为 false，Html 退化为纯**占位底色矩形**，桌面行为零回归；
- **开启时**：core 侧的便捷入口（`html_upsert` / `html_evaluate` …）走真实叠加。core 仅定义 [`WebviewOps`] 抽象槽，真实实现由各平台 backend 在启动时注入（与剪贴板 / 文件选择同款能力槽范式）。

::: warning 叠加模型的固有限制
webview 是独立于软件画布的原生层，因此：

- **恒在最上层**：不能被任何 HuiYu 组件遮挡，不受圆角 / 遮罩（[Mask](mask.md)）影响；
- **跟随滚动平移但不被裁剪**：位于 [ScrollView](scrollview.md) 内时，网页位置随滚动实时平移，但 webview 是原生层无法被软件裁剪；完全滚出视口时自动隐藏，部分可见时仍以完整矩形显示（超出视口的部分不会被切掉）；
- **自身捕获鼠标键盘**：落在矩形内的指针 / 按键由网页消化，不再进入框架的事件链路（故 `is_interactive()` 恒为 false）。

首版按「整块矩形叠加」实现，请将 Html 组件视作一块**可跟随滚动平移**的嵌入区域使用。放在 ScrollView 内时，滚动会自动更新叠加层位置；但webview无法被父容器裁剪，部分溢出视口时仍露出完整矩形。
:::

## 代码演示

### 在 UI 中声明网页

```qml
# 外链 URL
Html {
    id: "demo_web"
    url: "https://example.com"
    width: match_parent
    height: 0
    weight: 1
    background-color: #f5f5f5
}

# 本地 html 文件路径（src 为 url 的等价别名，贴合 <iframe src> 命名）
Html {
    id: "local_web"
    src: "assets/web/index.html"
    width: match_parent
    height: 0
    weight: 1
}

# 内联 HTML（url/src 均为空时使用；内容常为多行标记，不走 {{}} 绑定）
Html {
    id: "inline_web"
    html: "<h1>Hello</h1><p>内联片段</p>"
    width: 480px
    height: 320px
}
```

> `url` / `src`（同义）与内联 `html` **二选一**：`url`（次为 `src`）非空优先走 URL/本地路径，否则用 `html`。同一 `id`（句柄）的更新走**幂等 upsert**。
>
> `src`/`url` 可是 `http(s)://` 外链、`file://` 路径，或**裸本地 html 文件路径**（如 `assets/web/index.html`）。裸本地路径由桌面 backend 解析为绝对 `file:///` URL（从可执行文件目录逐级上溯查找），因此页面内的相对资源（css/js/图片）能以该文件所在目录为基址正确加载。

### 运行时按句柄驱动叠加层

页面打开时，框架在建树后自动调用 `sync_html_for_view` 幂等地 upsert 出叠加层；窗口 resize / DPI 变化经同一 sync 跟随校正边界。宿主视图可按**句柄**（= DSL 的 `id`）经 [`huiyu_gui_core::platform`] 的便捷入口进一步驱动：

```rust
use huiyu_gui_core::platform;

let window_id = /* 目标窗口 id，如 global_api::get_current_window_id() */;
let handle = "demo_web";

// 在网页内执行一段 JS
platform::html_evaluate(handle, window_id, "document.body.style.background='#ffe9a8';");

// 显隐叠加层
platform::html_set_visible(handle, window_id, false);
```

未注入后端（feature 关闭、或平台无实现）时，以上入口全部**安全 no-op**，不会 panic。

完整可运行示例见 `huiyu-gui-example` 的 `ac/html.ui`（启动中心「Html 网页嵌入」卡片）。

## Html Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | webview 句柄，平台侧据此幂等地创建 / 更新 / 销毁叠加层 | string | — | `html_<数字id>`（缺省自增） |
| url | 远程 URL 或本地 html 文件路径（非空时优先于 html）。支持 `{{}}` 绑定 | string | — | 空 |
| src | `url` 的等价别名（贴合 `<iframe src>` / Video 命名），语义同为外链或本地 html 路径。不走 `{{}}` 绑定；`url` 已给出时以 `url` 为准 | string | — | 空 |
| html | 内联 HTML 片段（url/src 均为空时使用）。不走 `{{}}` 绑定 | string | — | 空 |
| background-color | 占位底色：叠加成功后被原生层盖住；失败 / 未开 feature 时露出此色 | color | 颜色值 | `#f5f5f5` |
| visible | 是否可见：false 时隐藏 webview 且不铺占位底色。支持 `{{}}` 绑定 | bool | true / false | true |
| new-window | 页面内 `target="_blank"` / `window.open` 的处置策略：`same`=在当前叠加窗内导航；`deny`=直接忽略（不开新窗也不跳转）；`external`=转系统默认浏览器打开 | string | same / deny / external | `same` |
| hosts | 逗号分隔的导航主机白名单（如 `"baidu.com,wenku.baidu.com"`）。非空时经 wry `navigation_handler` 拦截越界导航（返回 false 阻止）；空=不限制 | string | — | 空 |

几何 `width` / `height` / `weight` 等与其它组件一致，由布局系统解析为绝对坐标后换算物理像素交给平台侧。

### 事件（`@事件名: "回调方法"`）

webview 原生侧可把若干页面事件**回投**到宿主 DSL 回调（`#[callback] async fn(&mut self, 参数: String)`，参数即事件载荷，取自 `event.item_data`）。仅需原生端（桌面 / iOS / Android，`sys-webview`）后端；Web 未接线，不会触发：

| 事件 | 触发时机 | 回调参数（String） |
|------|------|------|
| `@load` | 页面开始 / 完成加载，或创建失败 | `"started"` / `"finished"` / `"error"` |
| `@navigate` | 页面即将导航到新 URL（早于 `hosts` 白名单判定，始终上报） | 目标 URL |
| `@titlechange` | 文档标题变化 | 新标题文本 |
| `@message` | 页面内 JS 调用 `window.ipc.postMessage(msg)`（JS→Rust 数据桥） | 字符串载荷 |
| `@evalresult` | `html_evaluate_result` 执行的 JS 求值完成并回传结果 | 结果的 JSON 字符串 |
| `@historystate` | `html_query_history` 查询导航历史状态完成 | `"can_back=true,can_forward=false"` |

```qml
Html {
    id: "demo_web"
    url: "https://example.com"      # Web 端为 iframe，禁嵌站点（如百度）会被 CSP 拒绝，见「Web 端禁嵌限制」
    new-window: "same"
    @load: "on_web_load"          # fn on_web_load(&mut self, state: String)
    @message: "on_web_message"    # fn on_web_message(&mut self, msg: String)
    @evalresult: "on_eval_result" # fn on_eval_result(&mut self, result: String)
}
```
<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

## 生命周期与位置同步

- **创建 / 更新**：视图建树后（`build_widgets_for_view_sync` 末尾）、`update_region` 局部刷新后、`handle_window_resize`（resize / 最大化 / DPI）重建后，都会调用 `sync_html_for_view(view_id)`，遍历该视图注册表中的 Html 组件（包括 ScrollView 内层 Html，按当前 scroll_offset 折算屏幕坐标），逐个幂等 `html_upsert`（同时校正 bounds 与可见性）。
  滚动时由 `update_html_overlay_for_scroll` 实时更新（无需等待全树 rebuild）。
- **销毁**：视图移除 / 导航切换（`unregister_view`）、孤儿视图回收（`remove_orphan_view`）时调用 `close_html_for_view`（逐 handle 发 `HtmlCommand::Close` → 主线程 `webviews.remove(..)` → drop → 销毁原生子窗口）；窗口 `CloseRequested` 时桌面 backend 在**主线程**直接 `self.webviews.retain(|(wid, _), _| *wid != window_id)` 清掉本窗名下全部 `WebView`，iOS backend 同款主线程 `retain`，防止泄漏。

## 平台能力槽 API（`platform` 模块）

core 定义 [`WebviewOps`] trait（`Send + Sync`），各平台注入实现；对外便捷入口：

| 入口函数 | 说明 |
|------|------|
| `webview_available() -> bool` | 是否已注入可用后端 |
| `html_upsert(handle, window_id, content, x, y, w, h, new_window, hosts)` | 幂等创建 / 更新叠加层（content 为 `HtmlContent::Url` 或 `HtmlContent::Html`；坐标为逻辑像素；`new_window`/`hosts` 见属性表） |
| `html_set_bounds(handle, window_id, x, y, w, h)` | 仅更新位置尺寸 |
| `html_set_visible(handle, window_id, visible)` | 显隐叠加层 |
| `html_evaluate(handle, window_id, js)` | 在网页内执行 JS（只写，不回传结果） |
| `html_evaluate_result(handle, window_id, js)` | 执行 JS 并把求值结果经 `@evalresult` 事件**异步回传**（`evaluate_script_with_callback`） |
| `html_go_back(handle, window_id)` / `html_go_forward` / `html_reload` | 导航历史：后退 / 前进 / 重载 |
| `html_query_history(handle, window_id)` | 查询导航历史状态（can_go_back/can_go_forward），结果经 `@historystate` 事件异步回传 |
| `html_close(handle, window_id)` | 销毁叠加层 |

`wry::WebView` 是 `!Send`、只能在创建它的那个线程操作。Windows 的 WebView2 更**硬性要求 controller 的创建与其父窗口同一 UI 线程**（跨线程 `build_as_child` 只会得到空白子窗），故桌面 / iOS 把 WebView 的创建与全部操作都放在 **winit 主线程**的 `user_event` 回调里；parent 直接用 winit `Window` 本体（其自身 `impl HasWindowHandle`），同线程同父合法。

> 历史纠偏：本组件一度被迁到独立 `huiyu-webview` worker 线程，理由是「`build_as_child` 内部 `wait_with_pump` 会重入尚未返回的 winit `WndProc` → 整窗卡死」。经真机取证，**该重入假设不成立**（winit 的 user_event 不会被 wry 的消息泵重派），当时的卡死真凶另有其因（`.ui` 词法器 panic 打死 UI 线程），worker 方案反而因跨线程 parent 得到空白页。故已回退主线程模型。若将来真机复现主线程 build 重入挂死，再迁可重入的 tao。

投递为**单跳（主线程执行）**：桌面 / iOS 的 `DesktopWebview` / `IosWebview`（本身不含 WebView、仅持 `Arc<EventLoopProxy<UserEvent>>`，满足 `Send + Sync`）把每次便捷入口调用打包成 owned `HtmlCommand`，经 `event_loop_proxy` 投递为 `UserEvent::HtmlOp`（**投回主线程**）；主线程 `user_event` 的 `HtmlOp` 臂直接调 `apply_html_command(..)`：按窗口 `scale_factor` 将逻辑坐标换算成物理 `Rect`，再对 `WebView`（存于 `DesktopApp::webviews`，以 `(window_id, handle)` 为键）真正 `build_as_child` / `load_url` / `set_bounds` / `evaluate_script` / `remove`。Web 端 wasm 单线程直接操作 iframe DOM，无代理。

## 内外交互（宿主 ⇄ 网页）

Html 叠加层与宿主框架之间是**单向可编程、双向可点击**的关系：宿主可主动命令网页，网页则把自身交互留给页面，仅「新标签跳转」一类请求会回调到宿主。分两个方向说明。

### 内 → 外（宿主 Rust → 网页）

全部经 `platform` 便捷入口、以**句柄**（= DSL 的 `id`）+ `window_id` 定位目标 webview，未注入后端时安全 no-op：

| 目的 | 入口 | 落到 webview 的操作 |
|------|------|------|
| 换页面 / 内容 | `html_upsert(handle, wid, HtmlContent::Url/Html, x, y, w, h)` | 已存在则 `load_url` / `load_html`（同句柄幂等，不新建窗口） |
| 绑定驱动换页 | `.ui` 里 `url: {{当前页}}`，回调改模型字段 | 绑定重放 → 组件 `url` → 下一次 `sync_html_for_view` 幂等 upsert |
| 执行 JS | `html_evaluate(handle, wid, js)` | `evaluate_script(js)`：改 DOM、调页面函数、设样式等（只写不回） |
| 执行 JS 并取回结果 | `html_evaluate_result(handle, wid, js)` | `evaluate_script_with_callback(js)`：结果经 `@evalresult` 异步回宿主 |
| 导航历史 | `html_go_back` / `html_go_forward` / `html_reload` | `go_back` / `go_forward` / `reload` |
| 查询导航历史 | `html_query_history(handle, wid)` | `can_go_back()` + `can_go_forward()`，结果经 `@historystate` 事件回传 |
| 显隐 | `html_set_visible(handle, wid, bool)` | `set_visible` |
| 移动 / 缩放 | `html_set_bounds(handle, wid, x, y, w, h)` | `set_bounds`（逻辑像素→物理） |
| 销毁 | `html_close(handle, wid)` | `remove` → drop → 原生子窗口销毁 |

> ℹ️ `html_evaluate` 只写不回（不取返回值）；若需从页面**读回数据**，用 `html_evaluate_result`（结果经 `@evalresult` 事件异步回投），或由页面主动 `window.ipc.postMessage` 经 `@message` 回投（见下「外 → 内」）。

宿主侧典型用法（见示例 `huiyu-gui-example/src/view/html.rs`）：

```rust
use huiyu_gui_core::platform;
let wid = huiyu_gui_core::common::global_api::get_current_window_id().unwrap();
platform::html_evaluate("demo_web", wid, "document.getElementById('title').textContent='已被 Rust 改写';");
platform::html_set_visible("demo_web", wid, false);
```

### 外 → 内（网页 → 宿主）

- **鼠标 / 键盘**：落在 Html 矩形内的指针与按键**全部由网页自身消化**，框架收不到、也不会触发任何 HuiYu 组件回调（故 `is_interactive()` 恒 false）。页面里的按钮、表单、`onclick` 等都在网页内闭环工作。
- **新标签请求（`target="_blank"` / `window.open`）→ 按 `new-window` 策略处置**：这类动作会向宿主发起 WebView2 的 `NewWindowRequested`。单 webview 叠加模型没有独立新窗口，若不处理会被 wry 直接吞掉，表现为「链接点了没反应」（百度首页多数链接即此类，只有「百度一下」这种同标签提交才生效）。已注册 `new_window_req_handler`：`new-window: "same"`（默认）时 `Deny` 原窗口请求并经事件循环投递 `HtmlCommand::Navigate`，在**当前 webview 内**加载该 URL（退化为同窗跳转）；`new-window: "deny"` 时仅吞掉、不跳转；`new-window: "external"` 时转系统默认浏览器打开该 URL（桌面 `cmd /C start` / `open` / `xdg-open`，iOS 仅记录日志）。
- **JS → Rust 数据桥（`@message`）：已接线**。桌面 / iOS 后端在 `WebViewBuilder` 上挂了 `with_ipc_handler`（wry 会向页面注入 `window.ipc`）。页面内 `window.ipc.postMessage(msg)` 会经 `event_loop_proxy` 回投为 `UserEvent::HtmlEvent`，主线程按句柄命中 DSL 的 `@message` 回调。
- **页面事件回投（`@load` / `@navigate` / `@titlechange` / `@evalresult`）**：后端分别挂 `with_on_page_load_handler` / `with_navigation_handler`（兼 `hosts` 白名单拦截）/ `with_document_title_changed_handler`，及 `evaluate_script_with_callback` 的结果回调；它们均经 `event_loop_proxy` 投递 `UserEvent::HtmlEvent(HtmlEventMsg)`，主线程 `user_event` 臂调 `WidgetFactory::dispatch_html_event(window_id, handle, kind)`：据 `window_id` 反查 `view_id`、据 `handle` 在顶层注册表定位组件数字 id，组装 `Event`（载荷同时写入 `item_data` 与 `value`）走 `dispatch_event` 命中对应 `@事件` 回调。

> ⚠ **Web 不触发事件回投**：Web 走 iframe 直接操作 DOM（无 wry 事件回调），事件通道仅原生端（桌面 / iOS / Android，`sys-webview`）有效。Web 端 `target=_blank` 也由 iframe sandbox 的 `allow-popups` 自然开浏览器新标签，与桌面同窗拦截不同。
>
> Android 的事件通道与桌面同构：Java 桥 `HuiyuWebview` 在 `WebViewClient` / `WebChromeClient` 回调里调 `nEvent(key, kind, payload)`，由 `platform-android/src/webview.rs` 导出符号接住，投递 `UserEvent::HtmlEvent` 后走同一个 `dispatch_html_event`。

### 交互能力速查

| 方向 | 能力 | 现状 |
|------|------|:---:|
| 宿主 → 网页 | 换内容 / 换页、执行 JS、显隐、移动缩放、导航历史（back/forward/reload）、查询历史状态、销毁 | ✅ |
| 宿主 → 网页 | 执行 JS **取回结果**（`html_evaluate_result` → `@evalresult`） | ✅ |
| 布局 → 网页 | ScrollView 滚动时叠加层跟随平移（完全离屏自动隐藏，不可裁剪） | ✅ |
| 网页 → 宿主 | 新标签链接（`target=_blank`/`window.open`）按 `new-window` 策略拦截（same 同窗 / deny 忽略 / external 系统浏览器） | ✅ |
| 网页 → 宿主 | `@load`/`@navigate`/`@titlechange`/`@message`/`@historystate` 事件回投至 DSL 回调 | ✅（桌面/iOS/Android） |
| 网页 → 宿主 | `window.ipc.postMessage` JS→Rust 数据桥（`@message`） | ✅（桌面/iOS/Android） |
| 网页 → 宿主 | 页面鼠标键盘交互 | 由网页自吞，不回调框架 |

## Web 端禁嵌限制（CSP / X-Frame-Options）

Web(wasm) 端的 Html 组件落成一层 `<iframe>`，因此**目标站点的反嵌入策略对它生效**：

- 站点响应头带 `X-Frame-Options: DENY` / `SAMEORIGIN`，或 `Content-Security-Policy: frame-ancestors …` 白名单（例如 `https://www.baidu.com` 只允许 `'self'` 与 `https://chat.baidu.com` 等自有站点）时，浏览器**直接拒绝渲染**，Console 报 `Framing 'https://www.baidu.com/' violates the following Content Security Policy directive: "frame-ancestors …"`。这是**目标站点侧的安全策略，框架无法绕过**：请改用允许被嵌入的地址（如 `https://example.com`），或自建服务端代理改写响应头。
- 桌面 / iOS（wry child webview）与 Android（`android.webkit.WebView`）是**原生 WebView，不是 iframe**，不受该策略约束——同一份 `.ui` 在原生端能显示被 Web 端拒绝的站点。
- 拒载在 Web 端**无法可靠察觉**（跨域 iframe 在错误页上同样触发 `load`，且内容不可读），故没有「加载失败」事件或占位提示；Html 区域空白时请先看 Console 是否有上述报错。

sandbox 随内容形态切换（[`web_platform.rs`](../../../huiyu-gui-platform-web/src/web_platform.rs) 的 `desired_sandbox`）：`url` 内容为 `allow-scripts allow-same-origin allow-forms allow-popups`（第三方站点需要自己的 cookie / storage）；`html`（`srcdoc`）内容**不含 `allow-same-origin`**——srcdoc 文档的 origin 继承宿主页，若同时开放脚本与同源，内嵌脚本可读写宿主 DOM / cookie 并移除自身 sandbox（等价于无沙箱，Chrome 会告警），故按最小权限收紧。

> ℹ️ `url` 内容下 Chrome Console 仍会打印 `An iframe which has both allow-scripts and allow-same-origin … can escape its sandboxing`——这是保留第三方站点 cookie / storage 能力的必然代价，且跨域页面并不具备该逃逸路径，属预期行为；`html`（srcdoc）内容已不含此组合，不会再提示。

## 各平台支持矩阵

| 平台 | 后端 | 是否真嵌 | 说明 |
|------|------|:------:|------|
| 桌面（Windows / macOS / Linux-X11） | wry child webview | ✅ | `sys-webview` 开启后生效；逻辑像素经窗口 `scale_factor` 换算物理像素定位 |
| Web（wasm32） | 绝对定位 `<iframe>` | ✅ | 无需 feature；`url`→`src`、`html`→`srcdoc`；画布全屏 `fixed`，故逻辑坐标即视口 CSS 坐标。⚠ 受目标站点 `X-Frame-Options` / CSP `frame-ancestors` 禁嵌限制（见上一节） |
| iOS | wry（WKWebView） | ⚠ | 与桌面同构实现；`sys-webview` 开启后生效。iOS 上 wry 的原生子窗口 / 边界能力弱于桌面，真机若不支持则记录 warn 并退化为占位色块 |
| Android | JNI 直嵌 `android.webkit.WebView` | ✅ | `sys-webview` 开启后生效，Java 桥 `HuiyuWebview`（壳模板 + example 已同步）把 WebView 挂到 NativeActivity 窗口的 content 父容器（`android.R.id.content`），SurfaceView 挖洞保证叠加在自绘画布之上；逻辑像素经窗口 `scale_factor` 换算物理像素，作为 FrameLayout 的尺寸/边距。需清单声明 `INTERNET` |

::: warning Android 说明
Android 不走 wry（其 Android 后端要求 `AppCompatActivity` 且单 Activity 单 WebView，与 NativeActivity + 自绘画布 + 多句柄叠加冲突），而是 JNI 直嵌框架自带 `android.webkit.WebView`，叠加语义与桌面一致（恒最上层、按矩形定位、自捕获触摸），同样受本章开头的叠加模型限制。三点实现约束：

1. **桥类必须经 ClassLoader 加载**：JNI 调用跑在 winit 事件循环线程（android_native_app_glue 的 native 线程），`FindClass` 在那里只认 boot classloader，找不到应用 dex 里的 `HuiyuWebview`；故 Rust 侧取 Activity 的 `ClassLoader.loadClass` 后再调静态桥方法，**且桥类不是 Activity 类**（误用 `GetObjectClass(activity)` 会得到 `HuiyuActivity`，每次调用 `NoSuchMethodError`，表现为 Html 区域只剩占位底色 = 白屏）。
2. **本地路径能力弱于桌面**：只支持 `file:///` 绝对路径（相对路径无法解析，Rust 侧 warn 后原样交给 WebView）；明文 `http://` 受系统 `usesCleartextTraffic` 限制（targetSdk ≥ 28 默认禁），外链请用 `https`。
3. **真机验收**：见 Roadmap（Android 真嵌 WebView）。
:::

## 相关组件

- [Surface 曲面](surface.md)
- [Canvas 画布](canvas.md)
- [Video 视频](video.md)
