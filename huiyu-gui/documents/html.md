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
- **不参与滚动与裁剪**：位于 [ScrollView](scrollview.md) 内时，网页位置只在该视图**建树 / resize / 局部刷新**时按当时矩形同步一次，**不随滚动平移、不被裁剪**；
- **自身捕获鼠标键盘**：落在矩形内的指针 / 按键由网页消化，不再进入框架的事件链路（故 `is_interactive()` 恒为 false）。

首版按「整块矩形叠加」实现，请将 Html 组件视作一块**固定位置**的嵌入区域使用。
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

几何 `width` / `height` / `weight` 等与其它组件一致，由布局系统解析为绝对坐标后换算物理像素交给平台侧。

## 生命周期与位置同步

- **创建 / 更新**：视图建树后（`build_widgets_for_view_sync` 末尾）、`update_region` 局部刷新后、`handle_window_resize`（resize / 最大化 / DPI）重建后，都会调用 `sync_html_for_view(view_id)`，遍历该视图**顶层注册表**中的 Html 组件，逐个幂等 `html_upsert`（同时校正 bounds 与可见性）。
  ⚠ 同步只扫**顶层注册表**（`collect_html_ops`）：放进 ScrollView 内容缓存里的 Html 不被收集——这也是「不随滚动」限制的直接体现，请把 Html 放在非滚动的顶层布局。
- **销毁**：视图移除 / 导航切换（`unregister_view`）、孤儿视图回收（`remove_orphan_view`）时调用 `close_html_for_view`；窗口 `CloseRequested` 时桌面 backend 经 `close_window_on_worker(window_id)` 通知 worker 线程按 `window_id` 清掉本窗名下的全部 `WebView`（在 **worker 线程** drop → 销毁原生子窗口），iOS backend 则在其主线程直接 `retain` 掉，防止泄漏。

## 平台能力槽 API（`platform` 模块）

core 定义 [`WebviewOps`] trait（`Send + Sync`），各平台注入实现；对外便捷入口：

| 入口函数 | 说明 |
|------|------|
| `webview_available() -> bool` | 是否已注入可用后端 |
| `html_upsert(handle, window_id, content, x, y, w, h)` | 幂等创建 / 更新叠加层（content 为 `HtmlContent::Url` 或 `HtmlContent::Html`；坐标为逻辑像素） |
| `html_set_bounds(handle, window_id, x, y, w, h)` | 仅更新位置尺寸 |
| `html_set_visible(handle, window_id, visible)` | 显隐叠加层 |
| `html_evaluate(handle, window_id, js)` | 在网页内执行 JS |
| `html_close(handle, window_id)` | 销毁叠加层 |

`wry::WebView` 是 `!Send`、只能在创建它的那个线程操作。**桌面（Windows）额外需要独立线程**：wry 的 Windows 后端在 `build_as_child` 内部调 `webview2_com::wait_with_pump`（以 `GetMessage(None,0,0)` 泵送本线程全部消息）同步等 WebView2 的异步 COM 初始化；若在 winit 的 `user_event` 回调里直接建 webview，嵌套泵会重入尚未返回的 winit `WndProc`（winit 0.30 不可重入）→ 整窗卡死。因此桌面把 WebView 的创建与全部操作交给一个**自带 STA COM + `GetMessage/DispatchMessage` 消息泵的专用后台线程 `huiyu-webview`**。

投递分两跳：桌面 / iOS 的 `DesktopWebview` / `IosWebview`（本身不含 WebView，满足 `Send + Sync`）先把每次调用打包成 owned `HtmlCommand` 经 `event_loop_proxy` 投递为 `UserEvent::HtmlOp`（**第一跳，投回主线程**）；主线程 `user_event` 的 `dispatch_from_main` **只读窗口、按 `scale_factor` 换算物理矩形、抽原生 HWND**，再把携带物理坐标 + 父 `HWND` 的消息 `PostMessageW` 投给 worker（**第二跳，仅桌面**）；worker 线程在自己带泵的上下文里真正 `build_as_child` / 增删改查。iOS / Web 无此第二跳：`user_event`（主线程）/ wasm 单线程直接操作。

## 各平台支持矩阵

| 平台 | 后端 | 是否真嵌 | 说明 |
|------|------|:------:|------|
| 桌面（Windows / macOS / Linux-X11） | wry child webview | ✅ | `sys-webview` 开启后生效；逻辑像素经窗口 `scale_factor` 换算物理像素定位 |
| Web（wasm32） | 绝对定位 `<iframe>` | ✅ | 无需 feature；`url`→`src`、`html`→`srcdoc`；画布全屏 `fixed`，故逻辑坐标即视口 CSS 坐标 |
| iOS | wry（WKWebView） | ⚠ | 与桌面同构实现；`sys-webview` 开启后生效。iOS 上 wry 的原生子窗口 / 边界能力弱于桌面，真机若不支持则记录 warn 并退化为占位色块 |
| Android | no-op 桩 | ❌ | NativeActivity 无 Java View 宿主，wry 的 Android `WebView` 无法叠加。Html 退化为占位色块；真实嵌入需改用 tao / 自定义 Activity，属后续独立里程碑 |

::: warning Android 说明
Android 端 `install()` 注入的 `AndroidWebview` 各方法为空实现（`webview_available()` 为真但不做叠加），Html 仅显示占位底色。若需真正的网页嵌入，需要把应用宿主从 NativeActivity 换成可承载 Java `WebView` View 的自定义 Activity（配合 tao），这是与本组件解耦的后续里程碑。
:::

## 相关组件

- [Surface 曲面](surface.md)
- [Canvas 画布](canvas.md)
- [Video 视频](video.md)
