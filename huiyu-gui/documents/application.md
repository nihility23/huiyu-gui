# Application 应用与窗口管理

## 概述

`Application` 是 huiyu-gui 的**应用单例**，负责事件循环、窗口集合、主题、导航、重绘与通知等应用级控制。
它是 `tokio` runtime + `winit` 事件循环的宿主：`exec()` 内部构建 `EventLoop`、起异步 UI 消息循环，
并注册通知 / Loading 定时器。

- 定义：[`huiyu-gui-core/src/app/app.rs`](../../huiyu-gui-core/src/app/app.rs) 的 `pub struct Application`
- 导入：`use huiyu_gui_core::app::app::Application;`
- 单例：`Application::new()` 首次创建、`Application::get_instance()` 后续获取；实例方法多在 `&self` / `&mut self` 上，
  通过 `Application::get_instance().xxx()` 调用；一部分是静态方法（窗口查询、通知）。

```rust
let app = Application::new();
app.set_start_view("ac/launcher");
app.run();   // 阻塞直到所有窗口关闭
```

---

## 1. 单例与生命周期

| 方法 | 签名 | 说明 |
|------|------|------|
| `new` | `pub fn new() -> &'static mut Self` | 创建或获取应用单例（`Once` 保证只初始化一次）。 |
| `get_instance` | `pub fn get_instance() -> &'static mut Self` | 获取已初始化的单例（必须在 `new()` 之后调用）。 |
| `exec` | `pub fn exec(&'static mut self)` | 启动事件循环，**阻塞**直到所有窗口关闭。内部建 `EventLoop`、起 UI 消息循环与定时器。 |
| `run` | `pub fn run(&'static mut self)` | 语义入口，内部直接调用 `exec()`。 |

## 2. 配置（须在 `run()` 之前调用）

| 方法 | 签名 | 说明 |
|------|------|------|
| `set_start_view` | `pub fn set_start_view(&mut self, ui_name: &str)` | 设置启动视图（`.ui` 名，不含扩展亦可）。 |
| `set_theme` | `pub fn set_theme(&mut self, theme: Theme)` | 设置全局主题实例。 |
| `set_theme_type` | `pub fn set_theme_type(&mut self, theme_type: ThemeType)` | 按预设类型设置主题。 |

## 3. 导航

| 方法 | 签名 | 说明 |
|------|------|------|
| `navigate_to_view` | `pub fn navigate_to_view(&self, ui_name: &str)` | **常规导航入口**：按**目标视图的根标签**自动分派——根为 `Window` → **新建一个顶层窗口**承载；根为非 `Window`（如 `VLayout`）→ 在当前（焦点）窗口内原地替换内容。**Android 例外**：单窗口平台，一律原地替换（见下方平台差异）。 |
| `navigate_to_view_in_place` | `pub fn navigate_to_view_in_place(&self, ui_name: &str)` | 对上述规则的**显式豁免**：**始终在当前窗口内原地替换**，即使目标是 `Window` 根视图也不新建窗口（`Window` 作透明容器）。仅在确需复用同一窗口时使用。 |

> 平台差异：「新建一个顶层窗口」由各平台自己解释。桌面/iOS 是真实系统窗口；
> **Web 是一个新的浏览器标签页**（一个标签页即一个顶层窗口）：core 先问 [`WindowOps`](../../huiyu-gui-core/src/platform.rs) 能力槽能否接管，
> `huiyu-gui-platform-web` 的实现开 `window.open("<本页地址>?view=<ui_name>", "_blank")`，新标签页启动时读该 `?view=`
> 参数覆盖编译期 `start_view`、首帧即渲染目标视图。代价：新标签页是**全新实例**，不共享当前页的模型状态；
> 弹窗被浏览器拦截时降级为当前页跳转（不静默丢点击）。页内再 append 一个 `<canvas>` 并不是「另一个窗口」（
> 会与铺满视口的原画布重叠），故 Web 不走 `CreateWindowForView` 建窗路径。
>
> **Android 只有一个窗口**：Activity 只提供一个 NativeWindow，winit 的 Android 后端不支持第二次
> `create_window`。core 的 `platform::supports_multi_window()` 在 Android 返回 `false`，因此
> `navigate_to_view` 对 `Window` 根视图也走**原地替换**——根是否为 `Window` 对 Android 没有区别，
> 只保证目标界面在当前界面显示出来（`Window` 作透明容器，仅渲染其内部主体）。

> 语义约定：`Window` 根代表一个独立顶层窗口（Web 下即一个标签页），因此 `navigate_to_view("xxx")` 跳到 `Window` 根界面会**另开新窗**（Android 例外：原地替换）；
> 想要单窗口内翻页，把子页的根写成 `VLayout`/`HLayout` 等布局标签即可。
> 新开窗口只增加窗口、不会关闭发起导航的窗口；原地替换会 leave/注销旧视图。
>
> 约定俗成的例外：同一应用内的「首页」标签与组件总览页的「返回首页」属于**在当前窗口内返回**，
> 必须走 `navigate_to_view_in_place`——首页（`ac/launcher`、`exam/exam_home` 等）根为 `Window`，用 `navigate_to_view`
> 会在每次返回时多弹一个窗口。反之，独立的 `Window` 根演示页不必提供返回按钮，关掉自己的窗口即回到发起导航的窗口。

```rust
Application::get_instance().navigate_to_view("ac/camera");            // Window 根 → 新开窗口（Web：新标签页；Android：原地替换）
Application::get_instance().navigate_to_view("ac/all_components");     // VLayout 根 → 当前窗口替换
Application::get_instance().navigate_to_view_in_place("ac/launcher"); // 强制复用当前窗口
```

## 4. 重绘

| 方法 | 签名 | 说明 |
|------|------|------|
| `request_redraw` | `pub fn request_redraw(&self)` | 对当前（第一个）窗口请求一次**全量**重绘（`clear` 整帧后重建所有组件再 `present`）。 |
| `request_redraw_dirty` | `pub fn request_redraw_dirty(&self)` | 请求一次**增量（脏区）**重绘：不清 pixmap，仅重绘被 `mark_dirty` 的组件并按脏区局部提交。 |

契约要点：
- **全量 vs 增量**：全量清空整帧重建，无需任何组件处于脏态；增量沿用上一帧、只重画脏组件。
- **无背景透明组件**（如 Label）在增量下会与上一帧叠印成乱码，此类场景走全量。
- 走 `request_redraw`（全量）刷新某画布前，须先对其 `clear_damage_rects`（或 `WidgetFactory::clear_canvas_damage_rects`）复位，否则整帧清空后脏子区外会留白。

## 5. 局部更新（插槽）

| 方法 | 签名 | 说明 |
|------|------|------|
| `update_region` | `pub fn update_region(&self, slot: &str, content: &str)` | 用 `content`（UI 片段字符串）替换当前视图中 `id == slot` 节点的子树，仅重建并重绘该区域。 |
| `update_region_from_view` | `pub fn update_region_from_view(&self, slot: &str, ui_name: &str)` | 同上，但片段取自已注册视图 `ui_name` 的 UI 内容——把每个区域写成一个 `.ui` 文件按名引用。 |

> `slot` 目标节点建议是能自绘背景 + 内容的组件（推荐 `ScrollView`），其视口矩形由父布局固定，
> 新内容无论高矮都在同一矩形内干净覆盖旧内容。

## 6. 窗口查询（静态方法）

| 方法 | 签名 | 说明 |
|------|------|------|
| `get_windows` | `pub fn get_windows() -> WindowMap` | 获取窗口映射表克隆。 |
| `get_current_window_id` | `pub fn get_current_window_id() -> Option<u64>` | **当前活跃窗口** ID：优先拥有键盘焦点的窗口，无焦点窗口时回退窗口表首个（多窗口下据此把重绘/命令式 API 打到用户正在交互的窗口）。 |
| `get_current_view_size` | `pub fn get_current_view_size() -> Option<(f32, f32)>` | 当前窗口绑定视图的**逻辑尺寸**；被写锁占用时返回 `None`（非阻塞）。用于固定尺寸画布的 resize 重绘检测。 |
| `get_window_id_by_view_id` | `pub fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64>` | 按视图 ID 查窗口 ID。 |
| `get_all_window_ids` | `pub fn get_all_window_ids() -> Vec<u64>` | 所有窗口 ID。 |
| `get_focused_window_id` | `pub fn get_focused_window_id() -> Option<u64>` | 当前拥有键盘焦点的窗口 ID。 |

## 7. 通知

| 方法 | 签名 | 说明 |
|------|------|------|
| `notification` | `pub fn notification(title: &str, message: &str, message_type: MessageType, duration_ms: u64)` | 在当前窗口 overlay 层弹出自动消失的通知。`message_type`：`Info` / `Warning` / `Error` / `Success`；`duration_ms` 自动关闭延迟（常用 3000）。 |

```rust
use huiyu_gui_core::component::widget::common::MessageType;
Application::notification("提示", "操作成功", MessageType::Success, 2500);
```

## 8. 事件与消息通道

| 方法 | 签名 | 说明 |
|------|------|------|
| `get_ui_sender` | `pub fn get_ui_sender() -> Option<UiSender>` | 获取 UI 消息发送端克隆（内部各方法据此投递 `UiMessage`）。 |
| `send_user_event` | `pub fn send_user_event(&self, user_event: UserEvent)` | 向 winit 事件循环投递用户自定义事件。 |

---

## 相关

- [WidgetFactory 公用方法](widget_factory.md)
- [事件分发流程图（ReadMe §6.6）](../../ReadMe.md)
