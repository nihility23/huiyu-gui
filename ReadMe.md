# Huiyu GUI 组件使用手册

> Huiyu GUI 的**总手册**，同时作为 `huiyu-gui/documents/` 各组件分文档的索引入口。
> 全部标签、属性、默认值、事件均**逐一核实自源码**：
> - DSL 组件构造权威来源：`huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `create_widget`
> - 事件权威来源：`huiyu-gui-core/src/event/event.rs` 的 `EventType`
>
> 分组件示例见仓库内 `assets/*.ui` 与 `huiyu-gui-example/src/view/`。

## 目录

1. [框架简介](#1-框架简介)
2. [组件总索引](#2-组件总索引)
3. [快速开始](#3-快速开始)
4. [`.ui` 文件语法](#4ui-文件语法)
5. [数据绑定](#5-数据绑定)
6. [事件与回调](#6-事件与回调)
7. [布局系统](#7-布局系统)
8. [组件详解](#8-组件详解)
9. [典型模式小结](#9-典型模式小结)
10. [打包发布](#10-打包发布)
11. [Roadmap](#11-roadmap)
12. [相关资源](#12-相关资源)

---

## 1. 框架简介

Huiyu GUI 采用 **QML 风格的 `.ui` 声明式文件**描述界面结构，配合 Rust 侧的**视图模型（View Model）**承载数据与业务逻辑。核心特点：

- 界面用 `.ui` 文本文件描述（类似 QML），按组件层级嵌套。
- 业务逻辑用 Rust `struct` 编写，通过过程宏 `#[view("xxx.ui")]` 与 `#[view_impl]` 与 UI 关联。
- 支持**数据绑定**：`{{字段}}` 模型绑定、`$字段` / `$index` 列表模板变量。
- 支持**事件绑定**：`@click` / `@change` 等指向 Rust 异步回调。
- 不支持继承，采用**组合复用**架构；渲染基于 tiny-skia（CPU），增量脏矩形 + 持久画布 + 滚动像素复用（2D
  图层模型与管线详见 [§3.6](#36-2d-图层模型与渲染管线)）；
  桌面呈现层可选启用 **wgpu GPU swapchain**（`gpu` feature，详见 [§3.4](#34-gpu-呈现层feature-gpu)）。

---

## 2. 组件总索引

组件分为两类：

- **DSL 组件**：可在 `.ui` 文件里以标签形式直接书写（在 `create_widget` 的 `match tag` 中构造）。
- **API 组件**：只能在 Rust 侧通过命令式 API 调用（不在 `create_widget` 中，无 `.ui` 标签）。

> 每个组件在 `huiyu-gui/documents/` 下有一份独立分文档，统一含 **概述 / 代码演示 / Attributes / Events / 相关组件** 结构；所有属性、默认值、事件均逐一核实自源码 `create_widget` 与 `EventType`，不照搬第三方 UI 库。下表「分文档」列即指向对应文件。

### 2.1 DSL 组件（可写在 `.ui` 里）

| 分类 | 标签 | 子节点 | 说明 | 分文档                                                                |
|------|------|--------|------|--------------------------------------------------------------------|
| 基础 | `Button` | — | 常见操作按钮 | [button.md](huiyu-gui/documents/button.md)                         |
| 基础 | `Link` | — | 文字形式的超链接 | [link.md](huiyu-gui/documents/link.md)                             |
| 基础 | `Label` | — | 显示一段文本 | [label.md](huiyu-gui/documents/label.md)                           |
| 基础 | `Image` | — | 图片容器，多种填充模式 | [image.md](huiyu-gui/documents/image.md)                           |
| 基础 | `Divider` | — | 区隔内容的分割线 | [divider.md](huiyu-gui/documents/divider.md)                       |
| 基础 | `Tooltip` | — | 悬停提示 | [tooltip.md](huiyu-gui/documents/tooltip.md)                       |
| 基础 | `Badge` | 内容子组件 | 内容右上角数字 / 圆点标记 | [badge.md](huiyu-gui/documents/badge.md)                           |
| 基础 | `MenuBar` | `Menu` / `MenuItem` | 顶部菜单栏 | [menu_bar.md](huiyu-gui/documents/menu_bar.md)                     |
| 基础 | `ToolBar` | `ToolButton` | 工具按钮条 | [tool_bar.md](huiyu-gui/documents/tool_bar.md)                     |
| 布局 | `Window`（根） | 任意 | 应用窗口根节点 | [container.md](huiyu-gui/documents/container.md)                   |
| 布局 | `HLayout` / `VLayout` / `BoxLayout` / `GridLayout` | 任意 | 布局容器（横 / 纵 / 盒 / 网格） | [container.md](huiyu-gui/documents/container.md)                   |
| 布局 | `ScrollView` | 任意 | 超出可视区域滚动 | [scrollview.md](huiyu-gui/documents/scrollview.md)                 |
| 布局 | `Splitter` | — | 可拖拽分隔条（`direction` / `ratio`） | [splitter.md](huiyu-gui/documents/splitter.md)                     |
| 布局 | `Tab` | `TabPage` | 选项卡 | [tab.md](huiyu-gui/documents/tab.md)                               |
| 布局 | `Form` | `FormItem` | 标签布局与校验 | [form.md](huiyu-gui/documents/form.md)                             |
| 表单 | `Input` | — | 单行文本输入 | [input.md](huiyu-gui/documents/input.md)                           |
| 表单 | `TextArea` | — | 多行文本输入 | [textarea.md](huiyu-gui/documents/textarea.md)                     |
| 表单 | `CheckBox` | — | 单个多选控件 | [checkbox.md](huiyu-gui/documents/checkbox.md)                     |
| 表单 | `Radio` / `RadioGroup` | `Radio` / `Option` | 单选组 | [radio.md](huiyu-gui/documents/radio.md)                           |
| 表单 | `Select` | `Option` | 下拉选择，支持 filterable | [select.md](huiyu-gui/documents/select.md)                         |
| 表单 | `Switch` | — | 开关切换 | [switch.md](huiyu-gui/documents/switch.md)                         |
| 表单 | `Slider` | — | 拖动改变数值 | [slider.md](huiyu-gui/documents/slider.md)                         |
| 表单 | `Upload` | — | 文件上传（`max-files` / `accept`） | [upload.md](huiyu-gui/documents/upload.md)                         |
| 数据 | `List` | `ListItemLayout` | 模板化数据列表 | [list.md](huiyu-gui/documents/list.md)                             |
| 数据 | `Table` | `Column` / `TableColumnLayout` / `TableRowLayout` | 结构化表格 | [table.md](huiyu-gui/documents/table.md)                           |
| 数据 | `Tree` | `TreeItemLayout` | 层级展示与勾选 | [tree.md](huiyu-gui/documents/tree.md)                             |
| 数据 | `Collapse` | `CollapseItem` / `Item` | 折叠展开内容区 | [collapse.md](huiyu-gui/documents/collapse.md)                     |
| 数据 | `Progress` | — | 进度展示 | [progress.md](huiyu-gui/documents/progress.md)                     |
| 数据 | `Loading` | — | 加载占位指示器 | [loading.md](huiyu-gui/documents/loading.md)                       |
| 数据 | `Calendar` | — | 月历视图 | [calendar.md](huiyu-gui/documents/calendar.md)                     |
| 数据 | `DatePicker` | — | 日期选择器 | [date_picker.md](huiyu-gui/documents/date_picker.md)               |
| 数据 | `Carousel` | `CarouselItem` | 轮播 | [carousel.md](huiyu-gui/documents/carousel.md)                     |
| 数据 | `Canvas` | — | 自定义绘制 | [canvas.md](huiyu-gui/documents/canvas.md)                         |
| 数据 | `Html` | — | 系统 WebView 叠加网页（feature `sys-webview`，默认关闭，见 §8.3 内部实现） | [html.md](huiyu-gui/documents/html.md)                       |
| 交互 | `MouseArea` | — | 仿 QML `MouseArea`：不可见鼠标交互覆盖层（拖拽/点击/双击/滚轮/悬停） | 见 [MouseArea](#mousearea鼠标交互覆盖层)                         |
| 数据 | `QrCode` | — | 二维码编码组件 | [qr_code.md](huiyu-gui/documents/qr_code.md)                       |
| 数据 | `Barcode` | — | 一维条码编码组件 | [barcode.md](huiyu-gui/documents/barcode.md)                       |
| 数据 | `Breadcrumb` | `BreadcrumbItem` | 路径导航 | [breadcrumb.md](huiyu-gui/documents/breadcrumb.md)                 |
| 数据 | `Steps` | `Step` | 流程步骤 | [steps.md](huiyu-gui/documents/steps.md)                           |
| 浮层 | `Dialog` | — | 模态对话框 | [dialog.md](huiyu-gui/documents/dialog.md)                         |
| 浮层 | `Popup` | — | 浮层弹出面板 | [popup.md](huiyu-gui/documents/popup.md)                           |
| 浮层 | `Notification` | — | 窗口四角常驻通知 | [notification.md](huiyu-gui/documents/notification.md)             |
| 浮层 | `FileDialog` | — | 文件选择（`mode` / `filters`） | [file_dialog.md](huiyu-gui/documents/file_dialog.md)               |
| 浮层 | `MessageBox` | — | 模态消息（`type`） | [message_dialog.md](huiyu-gui/documents/message_dialog.md)         |
| 浮层 | `ProgressDialog` | — | 阻塞式进度（`min` / `max` / `progress`） | [progress_dialog.md](huiyu-gui/documents/progress_dialog.md)       |
| 浮层 | `AnimalDialog` | `AnimalOption` | 示例封装弹窗 | [animal_dialog.md](huiyu-gui/documents/animal_dialog.md)           |
| 动画 | `SpriteAnimation` | — | 逐帧图片 / 精灵图播放 | [sprite_animation.md](huiyu-gui/documents/sprite_animation.md)     |
| 动画 | `FrameAnimation` | — | 每帧 `@triggered` 驱动 | [frame_animation.md](huiyu-gui/documents/frame_animation.md)       |
| 动画 | `PropertyAnimation` | — | 目标属性 from→to 插值 | [property_animation.md](huiyu-gui/documents/property_animation.md) |

### 2.2 非 DSL 组件（无 `.ui` 标签，Rust 侧 / 通用属性）

| 组件 | 分文档 | 入口 |
|------|--------|------|
| 边框样式 | [border.md](huiyu-gui/documents/border.md) | 通用 `border` 属性 |
| 主题色彩 | [color.md](huiyu-gui/documents/color.md) | `theme` / 颜色字面量 |

> 上表组件**不在 `create_widget` 中**（无 `.ui` 标签）；而面包屑 / 菜单 / 工具栏 / 步骤条 / 上传 / 文件、消息、进度、动物弹窗等**均为 DSL 组件**，已列入 §2.1（其中对话框类另提供 `WidgetFactory::show_*` 命令式弹出）。

### 2.3 自绘组件重绘契约（Canvas / Surface）

`Canvas` 与 `Surface` 属**自绘组件**：内容不随数据绑定自动更新，何时重画 / 走哪条路径 / resize 后如何复原，全部由宿主视图在 `on_update` 里按契约实现。两者**共用同一套契约**（仅 Surface 无 `damage_rects` / `event-throttle` / `shape_count` 等 Canvas 专有 API）。

> 完整范式（渲染触发总纲、Resize 重绘 R-1/R-2、片段就绪首绘、全量 vs 增量、脏矩形、事件节流、分发与只读查询）见
> [Canvas · 重绘与刷新范式](huiyu-gui/documents/canvas.md#重绘与刷新范式)，Surface 差异见
> [Surface · 重绘与刷新范式](huiyu-gui/documents/surface.md#重绘与刷新范式与-canvas-共用契约)。

> **两条易踩的坑**（详见上述 canvas.md/surface.md）：
> - **一次性脏标记被快速连点重建提前消耗**→ 切页自绘页永久空白：侧栏 List `@click` 每次都发，连点会排队多条 `update_region`，共享的 `dirty` 被首条渲染消耗置 false，后续重建的空白曲面不再补绘。修法：补绘条件叠加**只读探测** `WidgetFactory::any_surface_blank()`（不标脏）自愈，并从源头对切页回调做**页码去重**。
> - **`update_region` 插槽首帧闪烁**：插槽内联默认内容若是稀疏占位、再在 `on_render` 异步 `update_region` 换入真实页，会先空白后跳出。改用在 `.ui` 里直接 `Include { src: "xxx.ui" }` **编译期内联**首屏真实内容，首帧即完整（见 §4.4）。

---

## 3. 快速开始

### 3.1 程序入口（`app_main!` 宏统一三端）

应用入口由门面宏 `app_main!` 在 **lib.rs crate 根**一次性生成桌面 / Web(WASM) / Android 三端入口，
启动页由宏参数指定（其余参数均可省略，每个参数行尾逗号必须保留）：

```rust
// src/lib.rs
pub mod view;   // #[view("zoo.ui")] 视图模块

fn configure(_app: &mut huiyu_gui_core::app::app::Application) { /* 主题等装配 */ }

huiyu_gui::app_main! {
    start_view = "zoo",                        // 与 #[view("zoo.ui")] 的视图名对应（启动页）
    configure = crate::configure,              // 可选：装配钩子 fn(&mut Application)
    assets = crate::assets::install_embedded_assets,     // 可选：Web/Android 内嵌资源注入
    desktop_setup = crate::init_logging,       // 可选：仅桌面前置（如日志）
}
```

桌面 bin 外壳仅两行（Web/Android 不经 `main`：wasm 由页面加载自动执行 `#[wasm_bindgen(start)]`
入口，Android 由系统按 `android_main` 导出符号调入，两者已由宏生成）：

```rust
// src/main.rs
#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() { my_app::desktop_main(); }   // desktop_main() 由 app_main! 生成
```

展开规则与约束（函数参数需 `crate::` 全路径、wasm/android 目标需直接依赖
`wasm-bindgen` / `android-activity` 等）见宏定义处文档注释（`huiyu-gui/src/lib.rs`），
完整落地步骤对照 [§10](#10-打包发布) 与活样板 `huiyu-gui-example/src/lib.rs`。

### 3.2 视图模型（`zoo.rs`）

```rust
#[view("zoo.ui")]                 // 加载 assets/zoo.ui，并生成 ui_name / ui_str / ui_path 字段
pub struct ZooModel {
    pub options: Vec<ZooOption>,  // 可被 {{options}} 绑定
    pub data: Vec<ZooData>,       // 可被 {{data}} 绑定
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    // 视图创建后自动调用一次，用于初始化数据
    async fn on_create(&mut self) { /* 填充 options / data / ... */ }

    // UI 中 @click: "on_button_click" 对应的回调
    #[callback]
    async fn on_button_click(&mut self) {
        info!("[Zoo] Button clicked!");
    }
}
```

### 3.3 三个宏

- `#[view("xxx.ui")]`：声明结构体与 `assets/xxx.ui` 关联，生成 `ui_name` / `ui_str` / `ui_path` 字段与 `Default`，并处理 `{{字段}}` 绑定初始化。
- `#[view_impl]`：用 `ctor` 以视图名（不含 `.ui`）注册视图工厂；为 `#[callback]` 方法生成 `CallbackHandler::handle_callback` 分发；支持生命周期方法 `on_create` / `on_destroy` / `on_update` / `on_render` / `on_leave`。
- `#[callback]`：标注的异步方法可被 UI 的 `@事件` 绑定按方法名引用。

### 3.4 GPU 呈现层（`gpu` feature）

默认窗口呈现走 softbuffer（CPU 软 blit）。开启桌面专属的 `gpu` feature 后，呈现层替换为
wgpu swapchain（光栅仍由 tiny-skia 在 CPU 完成，只换“最后一帧上屏”）；GPU 初始化失败
自动回退 softbuffer。仅桌面生效，iOS/Android/Web 不受影响（各端呈现路径全览见 [§3.5](#35-分端渲染路径总览呈现层)）。

```powershell
cargo run -p huiyu-gui-example --features gpu
```

自己移植的应用，在应用 crate 的 `Cargo.toml` 加一段转发即可：

```toml
[features]
gpu = ["huiyu-gui/gpu"]
```

验证：日志（需 `RUST_LOG` 含 `huiyu_gui_core::window=debug`）出现
`present surface: WgpuSurface (feature gpu)` 即生效；上屏耗时从 ~100ms 降到 ~5ms（
分段计时见 `[PERF-wgpu]` DEBUG 日志）。注意它**不加速 tiny-skia 光栅本身**，
每帧大图重采样（摄像头/视频）导致的帧率瓶颈需另行优化。

### 3.5 分端渲染路径总览（呈现层）

所有平台的**光栅化完全相同**——tiny-skia 在 CPU 上把组件树画成一帧 `&[u32]` 像素；
平台差异只在「**最后一帧怎么上屏**」。呈现层由 core 的 `PresentSurface` trait 抽象
（`Window.surface: Box<dyn PresentSurface>`），除 iOS 由 platform-ios 直接注入
`MetalSurface` 外，其余端经 `create_present_surface()` 工厂按 feature/目标择一实现：

```mermaid
flowchart TD
    EVT["事件 / 动画 / 回调触发重绘"] --> RDW["render_dirty_window() 或 draw()<br/>脏区增量 或 全量整树重建"]
    RDW --> TINY["tiny-skia CPU 光栅化<br/>（所有端一致，无 GPU 渲染管线）"]
    TINY --> PIX["Window pixmap：一帧 &amp;[u32] 像素"]
    PIX --> SEL{"呈现表面选择<br/>create_present_surface()<br/>（iOS 由 platform-ios 注入，不走工厂）"}
    SEL -->|"桌面 win/mac/linux<br/>gpu feature 关（默认）"| SB1["SoftbufferSurface<br/>GDI / CoreGraphics / X11 CPU 拷贝<br/>present p50 ≈ 100ms"]
    SEL -->|"桌面<br/>gpu feature 开"| WGPU["WgpuSurface<br/>wgpu swapchain 纹理拷贝提交 ≈ 5ms"]
    WGPU -.->|"GPU 初始化失败<br/>运行时自动回退"| SB1
    SEL -->|"Android"| SB2["SoftbufferSurface<br/>ANativeWindow 队列 buffer 提交"]
    SEL -->|"Web wasm32"| SB3["SoftbufferSurface<br/>canvas 2D ImageData 提交<br/>浏览器合成器上屏"]
    SEL -->|"iOS"| METAL["MetalSurface（platform-ios 实现）<br/>CAMetalLayer：memcpy 进 drawable 纹理后 present<br/>（softbuffer 0.4.8 无 iOS 后端）"]
```

| 端 | 呈现表面 | 上屏方式 | 备注 |
|------|----------|----------|------|
| 桌面（默认） | `SoftbufferSurface` | OS 图形接口 CPU 拷贝 | 支持 `present_with_damage` 脏区局部提交 |
| 桌面（`--features gpu`） | `WgpuSurface` | wgpu swapchain 纹理拷贝提交 | 仅换「上屏」一步；运行时失败回退 softbuffer |
| Android | `SoftbufferSurface` | `ANativeWindow` 队列 buffer 提交 | 无 GPU 呈现路径 |
| Web (wasm32) | `SoftbufferSurface` | canvas 2D `ImageData`，浏览器合成器负责合成 | 无 GPU 呈现路径 |
| iOS | `MetalSurface`（platform-ios） | `CAMetalLayer` drawable 纹理 memcpy 后 present | softbuffer 无 iOS 后端，故自研实现 |

> **为什么 `gpu` 是桌面专属？** wgpu 本身跨平台（Vulkan/Metal/DX12/WebGPU），限制在
> 本项目的接线范围：`WgpuSurface` 的 cfg 门控为
> `all(feature = "gpu", any(windows, target_os = "macos", target_os = "linux"))`
> （`huiyu-gui-core/src/window/window.rs`），且该 feature 只解决桌面 softbuffer 的
> GDI 整幅拷贝痛点。移动端/Web 各有独立呈现路径且无等价瓶颈，若要接入需分别处理
> SurfaceTexture 生命周期 / CAMetalLayer / WebGPU canvas，属独立的移植任务。
>
> 源码锚点：`PresentSurface` / `SoftbufferSurface` / `create_present_surface` 见
> `huiyu-gui-core/src/window/window.rs`；`WgpuSurface` 见
> `huiyu-gui-core/src/window/wgpu_surface.rs`；`MetalSurface` 见
> `huiyu-gui-platform-ios/src/metal_surface.rs`。

### 3.6 2D 图层模型与渲染管线

§3.4/§3.5 讲「一帧怎么**上屏**」，本节讲一帧怎么**画出来**。2D 侧不是 GPU 多层合成架构，
而是「**延迟显示列表 + 持久像素画布 + 脏矩形记账 + 浮层背景快照**」的 CPU 单管线：
光栅全部由 `huiyu-gui-render-tiny-skia` 的 `TinySkiaRender` 完成，帧调度状态机在
`huiyu-gui-core/src/app/app.rs` 的 `render_dirty_window()`。

```mermaid
flowchart TD
    A["组件树 render 阶段<br/>widget.render() 不直接写像素"] -->|"draw_shape / draw_image<br/>压入时烘焙当前裁剪交集"| B["显示列表 layers[0]<br/>Shape 图元（矩形/多边形/圆/线/文本/位图…）"]
    B -->|"present 时随 render_to_buffer / render_to_rgba 回放<br/>或 save_background 快照前显式 flush_shapes()"| C["tiny-skia CPU 逐图元光栅化<br/>登记脏区"]
    C --> D["持久 pixmap 画布<br/>（帧间不清空、不交换）"]
    D --> E["脏区记账 present_rects<br/>None＝全量 / Some(空)＝跳过 / Some(rects)＝局部"]
    E --> F["呈现层上屏（§3.4 / §3.5）<br/>softbuffer / wgpu / Metal"]
```

#### 图层＝单层显示列表（延迟光栅化）

`Layer`（`huiyu-gui-graphics/src/layer.rs`）= 一组 `Shape` 图元 + 尺寸；渲染器的 `layers`
是图层栈类型，但**当前全管线只用 `layers[0]` 单层**——组件 `render()` 阶段只把图元按绘制
顺序追加进列表，真正的像素写入推迟到回放（`flush_shapes()`，或呈现时
`render_to_buffer`/`render_to_rgba` 内嵌的同构 dispatch）。因此：

- **z-order 由声明/绘制顺序决定**（后画的盖先画的），不存在独立图层序——`Surface` 的
  `z-order-on-top` 只是合成提示，`Html` 原生 WebView 叠加是例外（系统合成器负责）。
- 位图（含每帧视频）也封装成 `Shape::Image` 入列延迟合成，而非即时写 pixmap，保证脏区
  记账、裁剪、预乘转换在一处统一处理。
- 文本经 cosmic-text shaping + swash 栅格化，测量宽度与字形位图各有缓存，
  `scale_factor` 变化时统一失效。

#### 裁剪：压入时烘焙、回放时按 mask 复用

渲染器维护逻辑坐标的 `clip_stack`（组件 `push_clip`/`pop_clip` 进出）。因回放时裁剪栈已
变化，`draw_shape` 在**压入时**就把栈上全部矩形的**交集**烘焙进图元属性——嵌套容器
（如 ScrollView 内 List）的子件永远受父视口约束，不会因子件自身 push 而「逃逸」。本框架
裁剪区恒为轴对齐矩形，回放矢量图元时把矩形物化成 tiny-skia `Mask` 参与 fill/stroke；
mask 按「裁剪窗矩形签名」**单槽缓存**：同一父视口下的多个子件直接复用，跳过逐图元重建
全屏 mask（曾是「只重绘一小块动画却耗时数毫秒」的主因）。滚动条带的裁剪边界按
**物理像素**对齐后反除回逻辑浮点，避免半像素接缝条纹。

#### 持久画布与滚动原地平移

`pixmap` 跨帧**不清空、无双缓冲交换**（换缓冲方案会让未重绘组件隔帧回退、且每帧多一次
整幅拷贝）：增量帧只在上一帧像素上覆盖重绘变化组件。ScrollView 滚动走 `blit_scroll()`：
直接在 pixmap 上把可视区按位移**逐行 memmove 原地平移**（按位移方向反向行序拷贝防
覆盖），源区与目标区都登记为脏，随后只补绘新露出的条带；嵌套 ScrollView 与顶层共用该
逻辑（父先平移，子在当前画面上自我平移）。resize 重建缓冲当帧标记 `frame_reusable = false`
强制全量提交，之后恢复增量。

#### 脏区记账与提交决策

每个光栅操作即时登记脏区（矢量图元集中在 `draw_path` 一处：包围盒含用户变换、描边宽度
外扩、并与裁剪窗求交）。`full_damage` 原子标记覆盖首帧、resize、`clear()`、主题底色变化
等整屏场景。呈现时（`render_to_buffer` 写 softbuffer `&[u32]`，`render_to_rgba` 写 wgpu
staging `Vec<u8>`，两者同构）取脏区并归并为三态：

| present_rects | 语义 |
|---------------|------|
| `Some(空)` | 画面无变化 → 呈现层**整帧跳过提交** |
| `None` | 全量提交（`full_damage`，或脏区总面积超窗口 **60%** 时升级为全量，逐块反而更慢） |
| `Some(rects)` | 只提交脏矩形（softbuffer `present_with_damage` / wgpu 局部上传记账） |

#### 浮层的「分层」：背景快照式两段合成

Dialog / Popup / Tooltip / 菜单等浮层**没有独立像素图层**，基础层与浮层的合成由
`render_dirty_window()` 状态机借一次全幅像素拷贝完成（`save_background` = clone pixmap，
`restore_background` = 整幅拷回并置 `full_damage`）：

1. **浮层弹出帧**：先脏组件重绘 + `flush_shapes()` 落像素（顺序不能反，否则快照存到
   clear 后的纯色底，收起浮层后整页变黑）→ `save_background()` → 叠画 overlay 与
   Notification（通知永远最顶）→ present。
2. **浮层悬停/动画帧**：`restore_background()` 还原干净基础层 → 只重画 overlay → present，
   **不重绘任何基础层组件**——这是浮层交互不掉帧的关键。
3. **浮层关闭帧**：还原背景 → 只补绘因浮层移除而变脏的组件（如 Select 收起的箭头）。

整树重绘（切页 / `needs_full_render`）则清背景快照走全量分支，避免旧页快照残留。

#### 自绘组件与视频：共用同一管线

- **Video**：解码在后台线程，UI 侧只把最新帧作为 `Shape::Image` 塞进共享管线，没有
  自己的渲染通道。
- **Surface**：持有独立的 Shape 命令双缓冲（back/front buffer，仿 Android SurfaceView），
  但提交后仍在同一管线回放，最终与其它组件一样按声明顺序合成。
- **Canvas 静态层**：失效重烘焙时经 `rasterize_static_bitmap()` 把一批图元离屏光栅成
  一张预乘位图——临时把真实 pixmap 换出、装入透明 scratch 走相同 draw_* 路径，进出时
  暂存/还原脏区，**不污染真实画面**；此后每帧只 blit 这张位图。

> 源码锚点：显示列表/裁剪栈/脏区/持久画布与全部光栅实现见
> `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`；`Layer`/`Shape` 定义见
> `huiyu-gui-graphics/src/layer.rs`、`shape.rs`；帧调度状态机见
> `huiyu-gui-core/src/app/app.rs` 的 `render_dirty_window`；浮层注册渲染见
> `widget_registry` 的 `render_overlays` / `render_notifications`。
>
> `3d` feature 的 Scene3D 离屏合成不改变本节 2D 管线：它只发生在 wgpu 呈现层
> `present()` 内（2D blit 之后同 pass 合成 3D 视口），详见
> [scene3d.md](huiyu-gui/documents/scene3d.md)。

---

## 4. `.ui` 文件语法

`.ui` 文件是一棵组件树，根通常是 `Window`，缩进表示父子层级，`#` 起注释。

```qml
Window {
    title: "标题"
    width: 1000px
    height: 800px

    HLayout {                 # 水平布局
        width: match_parent
        Button { text: "OK" @click: "on_ok" }
    }
}
```

### 4.1 尺寸与单位

| 写法 | 含义 |
|------|------|
| `100px` / `100` | 固定像素（单位 `px` 可省略；`dp` / `pt` / `hx` 亦被解析换算） |
| `50%` | **百分比**：按父容器对应方向「内容区」尺寸的 50% 换算为像素（详见下） |
| `match_parent` | 填满父容器对应方向（等价于 `100%`） |
| `wrap_content` | 按内容自适应（布局容器常用） |
| `0` + `weight` | 配合 `weight` 在布局中按比例分配剩余空间 |

#### 百分比尺寸 `width: 50%` / `height: 30%`

`width` / `height` 支持百分比单位 `%`，**基准为父容器内容区**（已扣除父级 `padding` / `border` / 子件 `margin` 后的可用空间），语义对齐 CSS：

```qml
VLayout {
    width: match_parent
    height: match_parent          # 父容器铺满窗口
    Box {
        width: 60%                # 占父容器宽度的 60%
        height: 25%               # 占父容器高度的 25%
    }
    Box {
        width: 100%               # 等价于 match_parent
        weight: 1                 # 剩余高度由 weight 分配
    }
}
```

**换算与边界规则**（实现见 `huiyu-gui-ui::tree::locate` 的 [`resolve_number_px`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/locate.rs)）：

| 场景 | 行为 |
|------|------|
| 父容器尺寸**确定**（`px` / `match_parent` / 上层已解析出的百分比） | 子件 `50%` = 父内容区 × 0.5，逐层嵌套各自换算 |
| 百分比与 `weight` **混用**（HLayout / VLayout） | 百分比子件按「确定尺寸」计入已用空间，`weight` 子件再分配剩余空间 |
| `100%` | 等价 `match_parent`；`>100%` 不报错，按实际比例溢出父区 |
| 父容器为 `wrap_content`（自身尺寸待定） | 退化按运行时可用空间估算，非精确；建议此方向改用固定值或 `weight` |

> 词法器已把 `%` **原生识别为 `Unit` token**（`50%` → `AttrValue::Number(50.0, Some("%"))`），与 `px`/`dp` 等单位同路径进入解析，无需特殊语法。

#### 浮层组件的百分比与 `position`

`Popup` / `Dialog` / `MessageBox` / `ProgressDialog` / `FileDialog` / `AnimalDialog` / `ContextMenu` 等**浮层组件**不参与父容器排布，其 `width` / `height` 同样支持百分比（基准为**窗口**尺寸）。此外浮层专属支持 `position` 九宫格定位，自动计算居中/贴边坐标：

```qml
Dialog {
    position: center          # 九宫格：使 x/y 自动按 (窗口 - 自身) 比例定位
    width: 40%                # 窗口宽度的 40%
    height: 35%               # 窗口高度的 35%
    title: "提示"
    modal: true
}
```

| `position` 取值 | 说明 |
|-----------------|------|
| `center` | 水平垂直居中（默认，未识别值亦退化为居中） |
| `top-left` / `top-center` / `top-right` | 顶部三档 |
| `center-left` / `center-right` | 垂直居中、左右贴边 |
| `bottom-left` / `bottom-center` / `bottom-right` | 底部三档 |

> 未设置 `position` 时，浮层沿用显式 `x` / `y` 属性定位；设置 `position` 则覆盖 `x` / `y` 自动计算。坐标公式 `x = x_frac × (窗口宽 − 自身宽)`（见 [`compute_floating_pos`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/locate.rs)）。

### 4.2 通用属性（由 `Widget` trait 统一解析）

| 属性 | 说明 |
|------|------|
| `x` / `y` | 绝对坐标（在 Box / 绝对布局中生效） |
| `width` / `height` | 尺寸，支持 `px` / `50%`（百分比）/ `match_parent` / `wrap_content`（详见 [§4.1](#41-尺寸与单位)） |
| `margin` | 外边距（像素） |
| `padding` | 内边距（像素，容器类生效） |
| `space` | 布局容器内子组件间距（像素） |
| `weight` | 布局中子组件的相对权重 |
| `background-color` / `background` | 背景色：`#rrggbb` / `#rrggbbaa`，或颜色关键字 |
| `color` | 前景 / 文字颜色 |
| `font-size` | 字号（像素） |
| `border` | 边框简写：`"1px solid #888888"`（宽度 + 样式 + 颜色） |
| `border-width` / `border-color` | 分别设置边框宽度 / 颜色 |
| `border-radius` | 圆角半径（像素） |
| `h-align` / `v-align` | 内容对齐（Label 支持 `left/center/right`、`top/center/bottom`；布局支持 `start/center/end/stretch`） |
| `visible` | 是否可见：`true` / `false` |

### 4.3 颜色

所有颜色属性（`background-color` / `color` / `border-color` / 各组件分组色，以及 [§6.9](#69-主题系统与自定义主题) 的 `Theme {}` 块字段）统一由 `parse_color` 解析，支持三类写法：

| 写法 | 格式 | 说明 |
|------|------|------|
| 3 位十六进制 | `#abc` | 简写，自动展开为 `#aabbcc`（不透明） |
| 6 位十六进制 | `#rrggbb` | 不透明色，如 `#409EFF` |
| 8 位十六进制 | `#rrggbbaa` | **带透明度**（alpha）色，末两位为 alpha：`00`＝全透明、`ff`＝全不透明 |
| 关键字 | `red` / `transparent` 等 | 见下 |

**关键字全集**：`red` / `green` / `blue` / `white` / `black` / `yellow` / `cyan` / `magenta` / `orange` / `purple` / `pink` / `gray`（`grey`）/ `lightgray` / `darkgray` / `brown` / `transparent`（＝`#00000000` 全透明）。

#### 带透明度的颜色（`#rrggbbaa`）

末两位 alpha 控制该颜色的不透明程度，绘制时按 alpha 与底层混合，可用于半透明遮罩、淡色分割线、悬浮高亮等：

```qml
Box {
    background-color: #00000066   # 黑色 40% 不透明的半透明遮罩底
    border-color:     #ffffff1a   # 白色约 10% 不透明的淡描边
}
```

> 词法器（`huiyu-gui-ui::tree::tokenizer`）已将 `#rrggbbaa` **原生识别为单个颜色 token**。此前 8 位十六进制会被拆成 `#rrggbb` + 残串导致解析断裂；现无论普通组件样式还是主题声明，写 alpha 色都可直接生效（对应单测 `color_8_hex_alpha_single_token`）。

> `transparent`（alpha=0）在 [§6.8 底色继承](#68-label-底色继承可免写-background-color) 中被视为「透明容器」，会**穿透**继承更上层祖先的纯色，而非铺透明底。


### 4.4 `Include` 标签（引用 / 复用其它 `.ui` 文件）

`Include` 是一个特殊的 DSL 标签，用于把**另一个 `.ui` 文件的内容原地内联**到当前位置，从而复用公共 UI 片段（如统一的页头、页脚、按钮组、表单骨架等）。它不产生任何组件节点——展开后其内容就像直接写在当前位置一样。

```qml
Container {
    width: match_parent
    height: match_parent

    # 引用公共页头（键写法，src / file / path 三者等价）
    Include { src: "common/header.ui" }

    HLayout {
        width: match_parent
        # 简写：省略键，直接给路径
        Include { "common/toolbar.ui" }
    }
}
```

**路径解析规则**

- `src` 路径**相对于当前 `.ui` 文件所在目录**解析（类似 C 的 `#include`）。
  例如 `assets/course/course_home.ui` 中写 `Include { src: "common/header.ui" }`，
  实际引用的是 `assets/course/common/header.ui`；若要引用 `assets/common/header.ui`，
  写成 `Include { src: "../common/header.ui" }`。
- 支持**递归 Include**：被引用的文件内部还可以继续 `Include` 别的文件。
- **循环引用会被检测并报错**（编译期直接 `compile_error!`），并设有递归深度上限作为兜底。
- 引用文件缺失同样在编译期报错。

**展开时机**

`Include` 在**编译期**由 `#[view]` 宏把 `.ui` 内容烤入 `ui_str` 时完成文本展开，运行期正常使用不受影响。
热重载（`reload_ui`）在运行时读盘后**会再次展开** `Include`，因此被引用的公共文件改动也能被热重载捕获。

**典型用法：内联 `update_region` 插槽的默认首屏（消除先空白后跳出闪烁）**

对于把某个容器（如 `ScrollView { id: "content_slot" }`）作为 `update_region` 插槽的 shell 视图，若插槽内联的默认内容只是
**稀疏占位**，再在 `on_render` 里异步 `update_region_from_view("content_slot", "首屏页")` 换入真实内容，会出现：
**首帧 paint 稀疏占位 → 异步换入后才变完整**，肉眼即「先短暂空白再跳出」。把首屏真实页直接 `Include` 进插槽，
编译期就展开、首帧即完整，无需异步换入：

```qml
ScrollView { id: "content_slot" width: 0 height: match_parent weight: 1
    # 编译期内联首屏页（同目录直接写文件名），首帧即完整；切页时仍走 update_region 替换本插槽子树
    Include { src: "overview.ui" }
}
```

> 配合要点：既然默认页已编译期内联，`on_render` 就**不应**再对同一插槽异步 `update_region` 该页（否则会二次重建闪烁），
> 只需高亮侧栏选中项。改 `.ui` 资源后 cargo 不自动重编（依赖不跟踪 `.ui`），需 `cargo clean -p <crate>` 强制重烤。

> 实现位置：展开逻辑为纯文本替换，落在 `huiyu-gui-ui` 的 `tree::include`（[`expand_includes`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/include.rs)），
> 由编译期宏（`huiyu-gui-macros::read_ui_file`）与运行期 `reload_ui` 共用。

---

## 5. 数据绑定

### 5.1 模型字段绑定 `{{field}}`

视图模型的 `pub` 字段可直接绑定到组件属性：

```qml
Select { options: {{options}} }          # 绑定 Vec<SelectOption>
List   { data: {{data}} }                # 绑定 Vec<ZooData>
Slider { fill-color: {{slider_fill}} }   # 绑定 String 字段
```

`build_widgets_recursive` 会把 `{{field}}` 解析成 `attr_bindings`（widget_id → [(属性, 字段)]）与反向绑定表；当 Rust 侧修改字段并触发更新时，运行时经 `set_widget_attr → set_attr` 自动推送新值并重绘。

### 5.2 列表 / 模板变量 `$field` / `$index`

List / Tree / Table 等数据源组件，在子模板里用 `$字段名` 引用当前项字段，`$index` 为序号：

```qml
List {
    width: match_parent
    height: 260px
    data: {{data}}
    ListItemLayout {
        HLayout {
            Label { text: $index }
            Label { text: $name }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

### 5.3 数据模型宏

```rust
// 选择器 / 单选组选项：需要 #[label] 与 #[value]
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label] pub label: String,
    #[value] pub value: String,
}

// 列表 / 表格数据项：字段通过 FieldAccessor 暴露给模板
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

// 树节点：用 #[key] 标记唯一键
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,
    pub name: String,
    pub children: Vec<ZooTreeData>,
}
```

---

## 6. 事件与回调

> 一次输入从操作系统 → winit → UI 消息循环 → 组件命中 → Rust 回调 → 重绘的完整链路，见 [§6.6 事件分发流程图](#66-事件分发流程图)。

### 6.1 合法事件全集（源码 `EventType::from_str`）

只有以下事件名能被识别并注册到回调分发（`@事件名: "回调方法名"`）：

| 字符串 | 变体 | 典型组件 |
|--------|------|----------|
| `click` | `Click` | Button / Link / List 项 / Tree 节点 |
| `focus` | `Focus` | Input / TextArea |
| `blur` | `Blur` | Input / TextArea / FormItem 校验 |
| `change` | `Change` | Input / TextArea / CheckBox / Switch / Select / Slider / RadioGroup |
| `input` | `Input` | Input（键入即时） |
| `clear` | `Clear` | Input（clearable 清空） |
| `select` | `Select` | Select / List |
| `triggered` | `Triggered` | FrameAnimation（每帧） |
| `filter` | `Filter` | Select（filterable） |
| `confirm` | `Confirm` | Dialog / 输入确认 |
| `cancel` | `Cancel` | Dialog / 输入取消 |
| `close` | `Close` | Dialog / Popup / Notification |
| `validate` | `Validate` | FormItem 校验结果 |
| `contextmenu` | `ContextMenu` | 任意组件右键，`value="x,y"` 窗口坐标（供在光标处弹上下文菜单） |
| `mousedown` | `MouseDown` | Canvas / MouseArea 左键按下，`value="x,y"` 区域局部坐标 |
| `mousedrag` | `MouseDrag` | Canvas / MouseArea 按下后拖动，`value="x,y"` 局部坐标（受 `event-throttle` 节流） |
| `mouseup` | `MouseUp` | Canvas / MouseArea 抬起，`value="x,y"` 局部坐标 |
| `mousemove` | `MouseMove` | Canvas / MouseArea 悬停移动（未按下划过），`value="x,y"` 局部坐标 |
| `mouseenter` / `entered` | `MouseEnter` | MouseArea 光标进入区域（需 `hover-enabled`），`value="x,y"` |
| `mouseleave` / `exited` | `MouseLeave` | MouseArea 光标离开区域（需 `hover-enabled`），`value="x,y"` |
| `doubleclick` / `dblclick` | `DoubleClick` | MouseArea / Table 双击，`value="x,y"` 局部坐标 |
| `wheel` | `Wheel` | MouseArea 滚轮（`onWheel`），`value="x,y,delta"`（delta 正=向上） |
| `keydown` | `KeyDown` | Input / TextArea / RichEditor（**仅聚焦时**按键，`value`=组合编码，见 §6.10） |
| `keyup` | `KeyUp` | 同上，松键时触发 |
| `globalkeydown` | `GlobalKeyDown` | **应用内全局**按键（与焦点无关，见 §6.10） |
| `globalkeyup` | `GlobalKeyUp` | 同上，全局松键 |

> `@finished`（PropertyAnimation）、`@hover` 等**不在** `EventType` 中，不会经通用回调分发触发——`PropertyAnimation::@finished` 由动画组件内部按方法名直接调用（见 [§8 动画](#8-组件详解)）。

### 6.2 事件绑定语法

```qml
Button { @click: "on_button_click" }
Input  { @change: "on_input_change" }
Slider { @change: "on_slider_change" }
```

`@click` / `@change` 等方法名对应 Rust 侧 `#[callback] async fn` 方法（按名字匹配）。

### 6.3 回调签名

```rust
// 无参回调（Button / Switch / CheckBox / 通知按钮等）
#[callback]
async fn on_button_click(&mut self) { /* ... */ }

// 带 Event 的回调（Input / Slider / Select 等 @change）
#[callback]
async fn on_input_change(&mut self, _event: &Event) { /* ... */ }

// 列表项点击：index + 当前项值
#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}

// 树节点点击：key + 当前节点值
#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### 6.4 在回调中读取事件数据

`Event` 提供 `value`（`Option<Value>`）与 `widget_id`：

```rust
#[callback]
async fn on_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    let widget_id = event.widget_id;
}
```

`Value` 枚举提供 `as_f64` / `as_f32` / `as_str` 等取值方法。

### 6.5 运行时更新组件属性（`set_widget_attr`）

在回调里可动态修改任意组件属性并触发增量重绘：

```rust
let registry = view_registry.lock().await;
if let Some(view_info) = registry.get_by_ui_name("zoo.ui") {
    let widget_registry = view_info.get_widget_registry();
    drop(registry);
    if let Ok(mut reg) = widget_registry.lock() {
        reg.set_widget_attr(widget_id, "icon", "assets/b.png");
        reg.set_widget_attr(widget_id, "fill-color", "#4caf7d");
        reg.set_widget_attr(widget_id, "track-thickness", "8");
    }
}
```

> 增量脏渲染**不清空旧像素**：改动几何（x / y / width / height）类属性可能留下拖影，需配合组件全量重绘或 `mark_dirty_full`。

### 6.6 事件分发流程图

输入事件与回调分发的完整链路（源码入口：`app.rs` 的 `window_event` / `handle_ui_message` / `handle_inner_event`，`widget_trait.rs` 的 `WidgetRegistry::handle_*`，`widget_factory.rs` 的 `ViewRegistry::trigger_event_with_callback`）：

```mermaid
flowchart TD
    OS["OS 输入（鼠标 / 键盘 / 窗口）"] --> WE["winit window_event() —— 主线程"]
    WE -->|"鼠标 / 键盘"| Q["转 UiMessage::InnerEvent，经 mpsc ui_sender 投递"]
    WE -->|"Redraw / Occluded / Focused / Moved"| FLAG["置重绘标记 needs_full_redraw / needs_full_present"]
    Q --> LOOP["handle_ui_message() —— tokio 异步 UI 消息循环"]
    FLAG --> LOOP
    LOOP -->|"合并高频 MouseMove / Wheel"| HIE["handle_inner_event() —— 按 InnerEvent 分支"]
    LOOP -->|"RenderRequest / RenderDirtyRequest"| RND["render_dirty_window()：增量 / 全量重绘"]
    HIE -->|"Pressed / Release / Move / Key / Wheel"| REG["WidgetRegistry：命中测试 + 更新组件状态（focused / hovered / value）"]
    REG -->|"标脏 dirty_widgets"| RND
    REG -->|"产出语义 Event（Click / Change / Input …）"| CB["ViewRegistry::trigger_event_with_callback()"]
    CB --> MAP{"查 callback_handlers：(widget_id, event_type) → handler 名"}
    MAP -->|"命中"| HC["View::handle_callback()：view_impl 分发到 callback 异步方法"]
    MAP -->|"未命中 → 兜底取 event.value 作 handler 名"| HC
    HC --> BIND["apply_attr_bindings()：模型改动回推组件（model → widget）"]
    BIND --> RND
    RND --> OUT["present：上传画面到窗口"]
```

关键说明：

- **两段式线程**：winit 主线程只做“OS 事件 → `UiMessage`”的转换与投递，真正的组件命中、回调、重绘都在 tokio 异步 `handle_ui_message` 循环里执行。高频 `MouseMove` / `MouseWheel` 在进入处理前会被合并，避免堆积。
- **命中在注册表、回调经映射表**：`WidgetRegistry` 命中测试后把组件的内部状态改掉（如 focused/hovered/选中值）并**标脏**，同时把语义化 `Event` 收集返回；事件与 Rust 方法的桥接靠构建期从 `.ui` 的 `@click: "xxx"` 收集的 `callback_handlers: (widget_id, EventType) → handler 名` 映射。
- **回调前后各重绘一次**：命中产生 `Event` 前先重绘一次体现交互态（如选中高亮）；回调可能修改模型并经 `apply_attr_bindings` 回推组件，故回调后再重绘一次。自绘组件（Canvas/Surface）与部分态变化会按契约走全量或增量重绘。

### 6.7 回调后自动重绘 vs 生命周期收尾手动重绘

**结论：`#[callback]` 回调里基本不需要手动 `Application::get_instance().request_redraw()`；只有 `on_render` / `on_update` 这两条「生命周期收尾」才需要各自投递一次重绘。**

事件回调（`@click` / `@change` / 画布鼠标事件等）派发结束后，框架**必定**自动渲染一帧（见 §6.6：`handle_inner_event` 分支末尾统一调 `render_dirty_window`，回调内先 `apply_attr_bindings` 把模型改动回推组件）。因此改动只要落到「组件状态 / `{{}}` 绑定 / 命令式 API 标脏」其中一条，画面就会自动刷新：

| 你在回调里做的事 | 谁负责渲染 | 要不要手动 `request_redraw()` |
|------|------|------|
| 改 `self.字段`（被 `{{字段}}` 绑定到 Label/Badge 等） | `apply_attr_bindings`→`set_widget_attr` 标脏；**文本变化时自动置 `needs_full_render`** | ❌ 不需要 |
| `reg.set_widget_attr(id, …)` 运行时改属性 | 该方法内部 `mark_dirty` | ❌ 不需要 |
| 命令式重绘 Canvas / Surface：`WidgetFactory::update_all_canvases` / `update_all_surfaces` | API 内部标脏宿主组件/容器**并登记 `needs_full_render`**，回调后自动整帧干净重绘 | ❌ 不需要 |
| 高频局部刷新：`WidgetFactory::update_all_canvases_incremental` + `set_damage_rect` | API 只标脏、**不**强制全量，回调后按脏区增量提交 | ❌ 不需要 |
| Tree / RichEditor / Video 命令式驱动（`with_tree_by_id` / `richtext_*` / `video_*`） | 这些 API 内部 `mark_dirty` 目标（含插槽宿主 ScrollView） | ❌ 不需要 |
| 弹层 / 通知 / 显隐（`show_popup` / `notification` / `show_dialog` 等） | Overlay 状态置 `overlay_changed`/`overlay_dirty`，回调后自动合成 | ❌ 不需要 |

**必须保留手动投递的两处生命周期路径**——它们的回调点**后面不会再自动渲染一帧**，若不自行投递，绘制结果要等到下一次用户事件才被动显示（首帧空白 / resize 后白屏）：

| 生命周期方法 | 触发时机 | 为什么需手动投递 |
|------|------|------|
| `on_render` | 首帧 `present()`**之后**才被回调一次 | 图元绘制晚于首帧提交，需 `request_redraw()` 触发下一次全量渲染把图元刷上屏（该渲染不再回调 `on_render`，无循环） |
| `on_update` | `render_dirty_window` **清脏之后**才被回调 | 本次 `mark_dirty` / `needs_full_render` 已错过当帧合成，需再投递一次重绘；务必用**尺寸快照 / 脏标志位**守卫，避免每次 `on_update` 都标脏导致连锁全量重绘掉帧 |

**约定与注意**：

- 全量投递（`request_redraw`）刷新某画布前，仍需先对其 `clear_damage_rects`（`update_all_canvases` 的整块重绘语义内部已处理）；全量渲染入口 `render_tree_for_view_sync` 会统一 `reset_all_canvas_damage`，不会因遗留脏子矩形留白。
- 无背景的透明组件（如 Label）在**增量**重绘下会与上一帧叠印成乱码——`set_widget_attr` 在文本实际变化时已自动升级为全量，故绑定驱动的文本更新天然规避；自绘半透明内容也优先用全量语义的 `update_all_canvases`。
- 外部高频动画 / ECG 式逐帧画布：请改用 `update_all_canvases_incremental`，不要用会强制全量的 `update_all_canvases`，以免每帧整树重建掉帧。

### 6.8 Label 底色继承（可免写 `background-color`）

**背景**：`Label` 渲染时**始终铺一块不透明背景矩形**（增量重绘要靠它盖住上一帧文字，否则会叠印成残影）。旧实现下，未显式写 `background-color` 的 Label 一律铺 `theme.surface_color`（浅色主题＝白色），于是当它被放进**非白底容器**（彩色标题栏、灰底列表、卡片表头）时，就会出现刺眼的「白框」，甚至白底吞掉白字。

**现规则（构建期沿祖先链注入继承底色）**：Label 无显式 `background-color` 时，改铺「**最近的可继承纯色祖先**」的底色；找不到才回退主题色。等价于「父/祖先是什么纯色底，Label 就长什么样底」，从此在非白底容器里无需逐个补 `background-color`。

底色解析为**三级兜底**（`Label::render`）：

1. 自身显式 `background-color` → 直接用（字面覆盖，最高优先级）；
2. 否则用构建期注入的 `inherited_bg`（`BgSource`）：
   - `Explicit(c)`：继承到的**具体祖先字面色**（构建期烘焙，与主题无关）；
   - `ThemeSurface` / `ThemeBackground`：**动态读当前主题**的 `surface_color` / `background_color`，故运行时换肤仍跟随；
3. 二者皆无 → 回退 `theme.surface_color`（旧语义）。

**祖先链解析规则**（`compute_inherited_bg_map` / `node_solid_bg`，构建期一次 O(n) 遍历组件树，产出 `component.id → BgSource`）：

| 祖先节点情形 | 对子树的影响 |
|------|------|
| 有 `background-color`（非全透明） | 其纯色成为子树的继承源，**打断更上层的祖先链** |
| 无背景属性（透明容器） | 穿透，继续继承更上层的祖先色 |
| `background-color: transparent`（alpha=0） | 视为透明，穿透继承 |
| 带图片 / 渐变底（`background: url(...)` / `background-image`） | **中断继承并退化为 `ThemeSurface`**，绝不把祖父纯色铺在图片之上 |
| 根 `Window` 无自身底色 | 以 `ThemeBackground` 兜底播种，使整页 Label 跟随主题背景 |

**接入的构建路径**（覆盖全部 DSL 子树，Label 注入均在其 `create_widget` 之后按 `component.id` 命中）：

1. 主树 `build_widgets_recursive`（含 `register_view_*` / `navigate_to_view` / `build_widgets_for_view_sync` 四条全量构建入口）；
2. `update_region` 局部重建（以插槽节点自身底色为种子）；
3. `ScrollView` 内容子树（以该 ScrollView 自身 `background-color` 为种子）；
4. `Tab` / `TabPage` 内容子树（以 `TabControl` 自身 `background-color` 为种子）；
5. `Badge` 包裹的内容子件（其子 Label 由工厂内部创建、不进全局 registry，`apply_inherited_bg` 特判 `Badge` 后按 `bg_map` 转交 `Badge::inject_inherited_bg`，沿完整祖先链为其子 Label 播种继承色；含嵌套在 ScrollView/Tab 内的 Badge）。

**约定与注意**：

- 需要与祖先色**不同**的 Label，仍照旧显式写 `background-color`（第 1 级最高优先，覆盖继承）。
- 只有「有显式不透明祖先底」时才继承到具体色；若整条链都没有纯色，则回退主题色——此时若祖先其实是图片/渐变，图片容器已把链打断为 `ThemeSurface`，不会串色。
- 该继承是**构建期静态解析**（运行时模型是扁平 `id→widget`、无父子指针），故换肤只对「主题兜底」那两级生效；继承自字面色祖先的 Label 不随主题变（本就写死了颜色）。
- 悬停态（`is_hovered`）沿用同一 `base` 色做 1.1× 提亮，继承来的底色也会有 hover 反馈。
- **Badge 场景**：`Badge { Label {...} }` 包裹的内容 Label 由 Badge 内部创建（不进全局 registry），现已自动沿完整祖先链继承底色——把 Badge 放进彩色 / 灰底容器时，其内 Label 与该容器同色，**无需再手写 `background-color`**，白框问题消除。若 Badge 自身写了 `background-color`，则以其为种子向下传播。

---

### 6.9 主题系统与自定义主题

框架提供一套**全局主题**（`theme::Theme`），集中定义各组件在无显式样式时回退使用的默认颜色与字体。运行时通过全局静态 `RwLock` 持有当前主题，组件 `render` 时读取 `theme::get_theme()`，故**切换主题 + 全量重绘即可换肤**。

**三个预设主题**（`ThemeType` / 同名录入注册表）：

| 名称 | 类型枚举 | 基调 |
|------|----------|------|
| `light` | `ThemeType::Light` | 浅底深字（示例界面所用） |
| `gray` | `ThemeType::Gray` | 中性灰 |
| `dark_gray` | `ThemeType::DarkGray` | 深灰（框架 `Default`） |

**全局 API**（`huiyu_gui_core::theme`）：

| 函数 | 作用 |
|------|------|
| `set_theme(Theme)` | 直接应用一个主题实例（不记录名称） |
| `set_theme_by_type(ThemeType)` | 应用三个预设之一，并记录当前主题名 |
| `set_theme_by_name(&str) -> bool` | **按名切换**：命中注册表则应用并返回 `true`，否则保持现状 `false` |
| `register_theme(name, Theme)` | 注册 / 覆盖一个命名主题（不立即生效） |
| `get_registered_theme(name) -> Option<Theme>` | 取已注册主题克隆 |
| `list_themes() -> Vec<String>` | 列出全部已注册主题名 |
| `current_theme_name() -> String` | 当前生效主题名 |
| `get_theme()` | 读当前主题（返回 `RwLock` 读锁） |

> 注册表在启动即预置 `light` / `gray` / `dark_gray` 三项，因此 `set_theme_by_name("light")` 与 `set_theme_by_type(ThemeType::Light)` 等价。

#### 扩展自定义主题 · 方式一：Rust 运行期注册

`Theme` 的字段均为 `pub`，最省事的做法是**克隆一个预设为基准**，只改想覆盖的字段，再按名注册：

```rust
use huiyu_gui_core::theme::{light_theme, register_theme, set_theme_by_name, Color};

let mut rose = light_theme();            // 以浅色主题为基准
rose.primary_color = Color::rgb(233, 30, 99);
rose.background_color = Color::rgb(252, 228, 236);
rose.surface_color = Color::rgb(255, 245, 248);
register_theme("rose", rose);            // 注册，暂不生效

// 运行期任意时刻（如按钮回调）切换：
set_theme_by_name("rose");
// 切换后需触发一次全量重绘让所有组件按新主题重画：
// Application::get_instance().request_redraw();
```

#### 扩展自定义主题 · 方式二：`.ui` DSL 声明 `Theme { ... }` 块

在任意 `.ui` 文件里可写**顶层** `Theme { ... }` 块声明主题。它在**解析期被自动提取并注册**（`extract_dsl_themes`），**不会**作为组件参与布局：

```qml
Theme {
    name: "ocean"          # 必填：主题名（注册键）
    extends: "dark_gray"   # 可选：以某已注册主题为基准模板，未列字段沿用之；缺省为 dark_gray
    # active: true         # 可选：注册后立即应用为当前主题
    primary-color: #4fc3f7 # 颜色字段用 #rrggbb 或带 alpha 的 #rrggbbaa；键名下划线/连字符两种写法皆可
    surface-color: #0e2a38
    background-color: #08202e
    on-surface-color: #d7f3ff
    label-text-color: #e1f5fe
    font-size: 15          # 亦支持 font-family: "Microsoft YaHei"
}

Window { ... }             # 主题块之后照常写界面
```

- 可覆盖的键＝`Theme` 的全部字段名（连字符或下划线写法均可），包括各组件的 `button-*` / `input-*` / `select-*` / `list-*` / `checkbox-*` / `radio-*` 等分组色。
- `extends` 让自定义只需写「差异字段」，其余继承基准。
- 颜色值与全局样式属性同规格：`#rgb` / `#rrggbb` / `#rrggbbaa`（带 alpha）皆可，词法器已原生识别 8 位十六进制为单个颜色 token（此前会被拆断）。
- 声明式注册的主题同样进入全局注册表，可用 `set_theme_by_name("ocean")` 切换。

#### 运行时切换与重绘

主题影响的是组件**默认色**；已在 `.ui` 里写死 `background-color` 等显式样式的节点**不随主题变**。切换后必须触发一次**全量重绘**才能看到效果：

```rust
if set_theme_by_name("ocean") {
    Application::get_instance().request_redraw();   // clear 整帧 + 按新主题重建
}
```

> 与 §6.8 的边界：Label 底色继承中，`BgSource::ThemeSurface` / `ThemeBackground` 两级是**动态读当前主题**的，故换肤会跟随；而 `Explicit(c)`（继承自写死纯色祖先）在构建期烘焙，不随主题变。

#### 示例接线

`huiyu-gui-example` 的 `ac/launcher` 起始页演示了两种方式：

- Rust 侧：`main.rs` 注册 `rose`（克隆 `light_theme` 改色）。
- DSL 侧：`assets/ac/launcher.ui` 顶部声明 `Theme { name: "ocean" ... }`。
- 顶部主题条 5 个按钮分别 `set_theme_by_name` 到 `light`/`gray`/`dark_gray`/`ocean`/`rose`，并在回调里 `request_redraw()`。

---

### 6.10 键盘事件与全局快捷键

#### 聚焦键盘事件 `@keydown` / `@keyup`

只向**当前聚焦**的文本输入组件（`Input` / `TextArea` / `RichEditor`）派发：按下触发 `@keydown`、松键触发 `@keyup`，`event.value` 为组合编码。**不改变组件文本内容**（编辑仍由内部逻辑完成），仅供快捷键判定 / Esc 关闭 / 松键确认等。

#### 组合键编码（`@keydown` / `@keyup` / 全局共用）

前缀顺序固定 `Ctrl+Shift+Alt+`，只有实际按下的修饰键才入前缀；字母归一为**小写**，命名键 / 功能键取其名：

| 按下 | `value` |
|------|---------|
| 字母 `s` | `s` |
| `Ctrl`+`S` | `Ctrl+s` |
| `Ctrl`+`Shift`+`D` | `Ctrl+Shift+d` |
| `Ctrl`+`Enter` | `Ctrl+Enter` |
| `Ctrl`+`←` | `Ctrl+ArrowLeft` |
| `Alt`+`F4` | `Alt+F4` |

> 无修饰键时即纯键名（`Enter` / `Backspace` / `Delete` / `Escape` / `ArrowUp` / `Home` / `Tab` 等，以及单字母）。

```qml
Input { placeholder: "聚焦后按 Ctrl+S / Enter / Esc" @keydown: "on_input_keydown" @keyup: "on_input_keyup" }
```

```rust
#[callback]
async fn on_input_keydown(&mut self, event: &Event) {
    let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
    match k {
        "Ctrl+s"     => { /* 保存 */ }
        "Ctrl+Enter" => { /* 提交 */ }
        "Escape"     => { /* 关闭 / 取消 */ }
        _ => {}
    }
}
```

#### 应用内全局快捷键（与焦点无关）

只要**窗口在前台**，无论焦点在哪个组件（甚至没有任何输入框聚焦），按键都会触发——用于 `Ctrl+S` 保存、`Ctrl+Shift+P` 命令面板等全局操作。提供两种声明方式，共用同一底层派发（`WidgetRegistry::dispatch_global_key`）：

**方式一：DSL `@globalkeydown` / `@globalkeyup`**

在任意组件（通常是 **shell / 根容器**）声明事件，回调**会对每个按键都触发**，在回调内 `match` 关心的组合（其余直接忽略，避免打字时频繁命中）：

```qml
VLayout {
    width: match_parent
    height: match_parent
    @globalkeydown: "on_global_key"     # 无论焦点在哪都会进入
}
```

```rust
#[callback]
async fn on_global_key(&mut self, event: &Event) {
    let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
    match k.as_str() {
        "Ctrl+Shift+g" => Application::notification("全局", "Ctrl+Shift+G", MessageType::Success, 2000),
        "Ctrl+Shift+p" => { /* 打开命令面板 */ }
        _ => {}
    }
}
```

**方式二：编程式 `WidgetFactory::register_global_shortcut`**

无需在任何 `.ui` 声明事件，直接按**精确组合**绑定一个回调方法名（命中才触发，无需 `match`）：

```rust
// 一般在 on_create 里注册（视图已注册到 VIEW_REGISTRY）
async fn on_create(&mut self) {
    WidgetFactory::register_global_shortcut("Ctrl+Alt+g", "on_global_prog");
}

#[callback]
async fn on_global_prog(&mut self, event: &Event) {
    // event.value 仍为命中的组合编码
}
```

> `#[view_impl]` 宏会把**所有** `#[callback]` 方法纳入 `handle_callback` 分发表，因此编程式注册的 `on_global_prog` 即使不出现在任何 `.ui` 中也能被正确调用。`combo` 需使用与上表一致的组合编码（字母小写）。

**实现链路（源码）**：`EventType::GlobalKeyDown/GlobalKeyUp`（`event.rs`）→ `build_widgets_recursive` 登记 `@globalkeydown` 并标记到 `WidgetRegistry::global_keydown_widgets`（`widget_factory.rs`）→ `app.rs` 的 `KeyPressEvent`/`KeyReleaseEvent` 分支在 `dispatch_key_down/up` 后追加 `dispatch_global_key`（`widget_trait.rs`）→ 事件经 `trigger_event_with_callback` 回到 View。编程式则用高位合成 widget id（从 `0xFFFF_FFFF_FFFF` 递减）登记到 `callback_handlers` 与 `global_shortcuts`。

**注意**：
- 全局派发**不依赖聚焦**，与输入框自身的 `@keydown` 会**同时触发**（一次按键各走各的），互不干扰。
- `register_global_shortcut` 只对调用时**已存在**的视图生效；且 `WidgetRegistry` 若整体重建（`register_shortcut` 存入其中）会丢失——`update_region` 局部重建不清注册表，无影响。
- 不要将全局快捷键绑到与编辑冲突的组合（如 `Ctrl+c/v/x/a/z`）。

> 可运行演示见示例应用 `ac/keyboard` 页（`huiyu-gui-example`）。

---

## 7. 布局系统

### 7.1 `Window`（根容器）

```qml
Window {
    title: "Huiyu GUI Zoo - All Components"
    width: 1000px
    height: 800px
    # 子组件（布局 / 基础组件 / 浮层）
}
```

整个应用的顶层容器，可包含布局、组件，以及**浮层类组件**（`Popup` / `Dialog` 放在 `Window` 下，不随 ScrollView 滚动）。

### 7.2 `HLayout` / `VLayout` / `BoxLayout` / `GridLayout`

```qml
HLayout {                 # 水平排列
    width: match_parent
    height: wrap_content
    space: 8px
    background: #26262b
    border: 1px solid #444444
    border-radius: 6px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout` 子组件从左到右；`VLayout` 从上到下；`BoxLayout` 自由 / 盒式定位；`GridLayout` 网格排列。
- 四者统一支持 `background` / `background-color`、`border`、`border-radius`。
- `space`：子组件间距；`weight`：按比例分配剩余空间。

### 7.3 `ScrollView`（滚动容器）

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 8px
    background-color: #1e1e23
    # ... 需要滚动的内容（会被内部包成一个 VLayout）
}
```

- 直接子节点会被自动包装为一个 `VLayout`（`space` 用作垂直间距）。
- 内容超出可视区域时在窗口边缘出现滚动条；支持双向（纵向 + 横向）滚动与嵌套 ScrollView。

### 7.4 `Splitter`（可拖拽分隔）

```qml
Splitter {
    width: match_parent
    height: 160px
    direction: horizontal   # horizontal / vertical（注意是 direction，不是 orientation）
    ratio: 0.5              # 初始分隔比例 0.0~1.0
    bar-thickness: 6
    min-ratio: 0.2
    max-ratio: 0.8
}
```

### 7.5 `Tab`（选项卡）

```qml
Tab {
    width: match_parent
    height: 240px
    tab-height: 36px
    border: 1px solid #444
    TabPage { title: "Tab 1" VLayout { Label { text: "内容 1" } } }
    TabPage { title: "Tab 2" VLayout { Label { text: "内容 2" } } }
}
```

- 每个 `TabPage` 的 `title`（或 `text` / `label`）为标签文字；其首个子节点作为该页内容模板。

### 7.6 自带滚动条的组件清单

以下组件**内部自建滚动能力**（内容溢出自带滚动条，无需再包一层 `ScrollView`）；源码均位于
`huiyu-gui-core/src/component/widget/`：

| 组件 | 滚动方向 | 滚动条出现条件 | 说明 |
|------|----------|----------------|------|
| `ScrollView` | 纵向 + 横向 | 内容超出可视区 | 通用滚动容器；最外层纵向滚动条挂窗口右边缘统一管理；支持嵌套 ScrollView（滚轮边界转发） |
| `List` | 纵向 | 行总高超出组件高度 | 轨道/滑块色取 `theme.list_scrollbar_color`；支持滚轮与滑块拖拽 |
| `Tree` | 纵向 | 展开节点总高超出组件高度 | 同取 `theme.list_scrollbar_color` |
| `Table` | 纵向 + 横向 | 行总高 / **可滚列**总宽超出组件尺寸 | 双滚动条（`draw_scrollbar_y` / `draw_scrollbar_x`）：滑块可拖拽、轨道点跳（命中带为整条轨道，横轴取叠加条带 8px、纵轴取 10px），滚轮滚纵、触控板横向手势滚横（`scroll_x_by`）；表头随横向滚动同步定位；`fixed: "left"/"right"` 锁定列不随横向滚动，横向轨道仅覆盖中部可滚视口（见 §8 Table）。**宽度请写 `match_parent`**：写死像素且宽于外层 `ScrollView` 视口时，会同时出现「外层横条 + 表格横条」两条，后者还被外层裁掉一截拖不到 |
| `TextArea` | 纵向 | 文本行数超出可视高度 | 滚动条可拖拽（`scrollbar_geom` / `begin_scrollbar_drag`），滚轮亦可 |
| `RichEditor` | 纵向 | 富文本内容超出可视高度 | 同 TextArea，滑块支持拖拽 |
| `Tab` | 纵向（内容区）+ 横向（标签条） | 当前页内容总高超出内容区；标签总宽超出 Tab 宽度 | 内容区轨道/滑块为内置固定色（非主题键），支持滚轮滚动；标签条溢出时在条带底缘叠加一条**横向滚动条**（轨道色取 `theme.list_scrollbar_color`），滑块可拖拽、轨道可点跳；溢出时 `addable` 的 `+` 按钮**钉在条带右缘**不随标签滚出（同锁定列语义），标签可视区相应让出按钮宽；光标落在标签条上时滚轮**独占给标签条**横向推动（不再穿透外层 ScrollView），点击/新增标签自动滚入视口 |
| `Select` | 纵向（下拉面板） | 选项总高超出面板限高 | 面板自动限高 + 内部滚动，滑块取 `theme.list_scrollbar_color`；搜索过滤后同样适用 |
| `TreeSelect` | 纵向（下拉面板） | 展开树节点总高超出面板限高 | 同 Select，面板限高 + 滑块 |

> - **有滚动能力但无可见滚动条**：`Cascader`（面板内容支持滚轮滚动，不绘滑块）；`Input` 仅为光标/文本视口位移，不属滚动条范畴。
> - 判断组件是否需要再包 `ScrollView`：上表组件自身已处理溢出，直接给定高度即可；**不在表内**的组件（如长 `VLayout`、图片集）需要滚动时才包 `ScrollView`。
> - 滚动条底色与窗口/容器主题无关（是组件内部逻辑），若需自定义颜色可改 `theme.list_scrollbar_color`（对 List/Tree/Table/Select/TreeSelect 生效）。
> - **滚动位置在整树重建（resize / reload / 热重载）后保留，纵横两轴均覆盖**：`get_all_scroll_offsets()` 采集 `(组件 id, 纵向偏移, 横向偏移)`，`restore_scroll_offsets()` 在数据回填后回注（`WidgetFactory::build_widgets_for_view_sync`）。对应恢复入口：`ScrollView::restore_scroll_offset[_x]`（须先 `prepare_layout`）、`Table::restore_scroll_offset[_x]`、`Tab::restore_strip_scroll`（标签条横向）；List/Tree 无横向溢出能力。新增可滚轴时必须同步扩展该三元组，否则表现为「窗口一最大化就弹回起始位置」。

---

## 8. 组件详解

> 每个组件列出：`.ui` 示例、可写属性、**源码默认值**、支持事件。属性名严格取自 `create_widget`。
> 按类别分组：**基础 → 表单 → 数据展示 → 浮层 → 动画**。

### 8.1 基础组件

#### Button（按钮）

```qml
Button {
    text: "Button"
    width: 100px
    height: 36px
    font-size: 14px
    background-color: #409eff
    color: #ffffff
    border-width: 1
    border-color: #409eff
    border-radius: 4px
    hover-background-color: #66b1ff    # hover 态
    @click: "on_button_click"
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `text` | `""` | 按钮文字 |
| `font-size` | `14` | 字号 |
| `background-color` | 主题 | 背景色 |
| `color` | 主题 | 文字色 |
| `border-width` / `border-color` | — | 边框 |
| `border-radius` | `0` | 圆角 |
| `hover-background-color` / `hover-border-color` / `hover-color` | — | 悬停态样式 |

- 事件：`@click`。

#### Link（文字链接）

```qml
Link { text: "查看更多" width: 90px height: 32px type: "primary" underline: true @click: "on_link_click" }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `text` | `""` | 链接文字 |
| `font-size` | `14` | 字号 |
| `type` | default | 语义色：`default` / `primary` / `success` / `info` / `danger` / `warning`（`LinkType::from_str`） |
| `underline` | 组件默认（true） | 下划线（仅 `Bool` 字面量生效） |
| `disabled` | false | 禁用（置灰、不可点击） |
| `href` | — | 跳转地址（仅数据记录，业务在回调处理） |
| `icon` | — | 文字前图标字形 |
| `color` | — | 显式文字色（覆盖 `type`） |

- 事件：`@click`（禁用不触发）。

#### Label（文本标签）

```qml
Label { text: "Label" font-size: 14px color: #e0e0e0 width: 120px height: 36px h-align: center v-align: center }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `text` | `""` | 文本 |
| `font-size` | `14` | 字号 |
| `color` | `theme.label_text_color` | 文字色 |
| `background-color` | 继承祖先底色 | 背景色；不写时自动铺「最近纯色祖先」底（无祖先则回退主题 surface），见 §6.8 |
| `border-width` / `border-color` | — | 边框 |
| `border-radius` | `0` | 圆角 |
| `h-align` | left | `left` / `center` / `right` |
| `v-align` | top | `top` / `center` / `bottom` |
| `hover-background-color` / `hover-color` | — | 悬停态 |

- 事件：可绑定 `@click`（作为可点文本时）。

#### Image（图片）

```qml
Image { width: 160px height: 120px src: "assets/a.jpg" fit: cover border-radius: 8px }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `src` | — | 图片路径 |
| `fit` | fill | `contain` / `cover` / `fill` / `fit-width` / `fit-height` / `scale-down` / `none` |
| `border-radius` | — | 圆角 |
| `background-color` / `border-color` | — | 背景 / 边框 |

#### Divider（分割线）

```qml
Divider { width: match_parent height: 20px orientation: horizontal style: dashed text: "或" color: #888 thickness: 1 margin: 8 }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `orientation` | horizontal | `horizontal` / `vertical` |
| `style` | solid | `solid` / `dashed` / `dotted` |
| `color` | 组件默认 | 线色 |
| `thickness` | 组件默认 | 线宽 |
| `margin` | 组件默认 | 端部留白 |
| `text` | — | 中线文字 |

#### Tooltip（工具提示）

```qml
Tooltip { text: "提示信息" direction: top delay: 500 gap: 8 max-width: 200 font-size: 12 }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `text` | 组件默认 | 提示内容 |
| `direction` | 组件默认 | 弹出方位（`TooltipDirection::from_str`） |
| `delay` | 组件默认 | 悬停延迟（毫秒，`delay_ms`） |
| `gap` | 组件默认 | 与目标间距 |
| `max-width` | 组件默认 | 最大宽度 |
| `font-size` | 组件默认 | 字号 |

#### Badge（徽标，包裹型）

把任意内容子组件写进 `Badge { }`，标记叠加在内容右上角。子组件由 Badge 内部创建渲染、不进入全局 `WidgetRegistry`，事件经 Badge 转发。

```qml
Badge {
    width: 60px height: 36px
    value: "128"
    max: 99              # 超过显示 "99+"
    type: danger         # primary / success / warning / info / danger
    is-dot: false
    show-zero: true
    Label { text: "Inbox" width: match_parent height: match_parent h-align: center v-align: center }
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `value` | `""` | 徽标内容，可 `{{}}` 绑定；空且非 dot 时不显示标记 |
| `max` | — | 数字上限（超出显示 `{max}+`） |
| `is-dot` | `false` | 小圆点模式（忽略 value） |
| `hidden` | `false` | 隐藏标记（内容仍显示） |
| `type` | — | 主题色，未指定为 `danger` 红 |
| `show-zero` | `true` | value 为 0 时是否显示 |
| `color` | — | 自定义背景色（覆盖 `type`） |
| `font-size` | 组件默认 | 标记字号 |
| `background-color` | — | 区域背景（清除残影） |

- 与相邻组件建议保留 ≥ 40px 间距，避免标记重叠兄弟组件。

#### QrCode（二维码）

```qml
QrCode { width: 160px height: 160px data: "https://example.com" level: M quiet-zone: 2 color: #000000 background-color: #ffffff }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `data`（回退 `value` / `text`） | — | 编码内容（最后设置，按最终等级编码） |
| `level` | M | 纠错等级 `L` / `M` / `Q` / `H` |
| `quiet-zone` | 组件默认 | 留白模块数 |
| `color` / `background-color` | 组件默认 | 前景 / 背景色 |

#### Barcode（条形码）

```qml
Barcode { width: 240px height: 80px data: "123456789012" show-text: true font-size: 12 }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `data`（回退 `value` / `text`） | — | 编码内容 |
| `show-text` | 组件默认 | 是否显示码文 |
| `font-size` | 组件默认 | 码文字号 |
| `color` / `background-color` | 组件默认 | 前景 / 背景色 |

### 8.2 表单组件

#### Input（单行输入）

```qml
Input {
    width: 200px
    height: 36px
    placeholder: "请输入"
    value: {{form.name}}
    clearable: true
    maxlength: 20
    @change: "on_input_change"
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `placeholder` | 组件默认 | 占位提示 |
| `value` | `""` | 初始值（可 `{{}}` 绑定） |
| `font-size` | 组件默认（仅设置时生效） | 字号 |
| `prefix-icon` / `suffix-icon` | — | 前 / 后置图标（URL） |
| `prefix-icon-width` / `-height`、`suffix-icon-width` / `-height` | — | 图标尺寸 |
| `clearable` | 组件默认 | 可一键清空 |
| `readonly` / `disabled` | 组件默认 | 只读 / 禁用 |
| `password` / `show-password` | 组件默认 | 密码框 / 显隐切换 |
| `maxlength` / `minlength` | — | 长度限制 |
| `border-width` / `border-color` / `border-radius` | 组件默认 | 边框 |
| `background-color` / `color` | 组件默认 | 背景 / 文字色 |
| `placeholder-font-color` / `placeholder-font-size` | 组件默认 | 占位符样式 |
| `hover-background-color` / `hover-border-color` | — | 悬停态 |

- 事件：`@change`、`@input`、`@focus`、`@blur`、`@clear`。

#### TextArea（多行输入）

```qml
TextArea { width: 200px rows: 3 line-height: 22 wrap: true placeholder: "多行输入" @change: "on_ta_change" }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `placeholder` | 组件默认 | 占位 |
| `value` | `""` | 初始文本 |
| `font-size` | 组件默认 | 字号 |
| `readonly` | 组件默认 | 只读 |
| `line-height` | 组件默认 | 行高（像素） |
| `rows` | 组件默认 | 显示行数（会据此计算高度） |
| `wrap` | 组件默认 | 是否自动换行 |
| `border-width` / `border-color` / `border-radius` | 组件默认 | 边框 |

- 事件：`@change`、`@input`、`@focus`、`@blur`。

#### CheckBox（复选框）

```qml
CheckBox { text: "同意" checked: true font-size: 16 color: #409eff @change: "on_checkbox_change" }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `text` | `""` | 右侧文字 |
| `checked` | `false` | 是否勾选 |
| `font-size` | `16` | 字号 |
| `font-family` | `微软雅黑` | 字体 |
| `font-weight` | `normal` | 字重 |
| `size` | `medium` | 尺寸：`small` / `medium` / `large`（`CheckBoxSize::from_str`） |
| `disabled` | `false` | 禁用 |
| `color` | — | 勾选色 |
| `border-width` / `border-color` / `border-radius` | — | 外框 |

- 事件：`@change`。

#### Radio / RadioGroup（单选组）

```qml
RadioGroup {
    width: 200px
    height: 36px
    direction: horizontal      # horizontal / vertical
    spacing: 20
    font-size: 14
    Radio { label: "选项 A" value: "1" }
    Radio { label: "选项 B" value: "2" }
    @change: "on_radio_change"
}
```

- `Radio` 与 `RadioGroup` 均构造为同一个 `RadioGroup`；子节点 `Radio` / `Option` 作为选项。
- 选项文字：`label`（回退 `text` → `value`）；选项值：`value`（回退 `key` → `label`），建议用字符串。

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `font-size` | 组件默认 | 字号 |
| `direction` | horizontal | 排列方向 |
| `item-height` | 组件默认 | 单项高度 |
| `radio-size` | 组件默认 | 圆点尺寸 |
| `spacing` | 组件默认 | 选项间距 |
| `border-color` | — | 边框色 |

- 事件：`@change`（选中变化）。

#### Select（下拉选择器）

```qml
# 方式一：绑定模型（Vec<SelectOption>）
Select { width: 180px height: 36px options: {{options}} filterable: true @change: "on_select_change" }

# 方式二：内联 Option 子节点
Select {
    width: 180px
    Option { label: "北京" value: "bj" }
    Option { label: "上海" value: "sh" }
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `options` | 空 | `{{Vec<SelectOption>}}` 绑定 |
| `Option`（子节点） | — | 内联项：`label`（回退 `text` → `value`）+ `value`（回退 `key` → `label`） |
| `background-color` | — | 背景色 |
| `border-width` / `border-color` / `border-radius` | 组件默认 | 边框 |
| `filterable` | 组件默认 | 可搜索过滤（等价 `searchable`） |
| `hover-background-color` | — | 悬停态 |

- 事件：`@change`、`@select`、`@filter`（filterable）。

#### Switch（开关）

胶囊形开关：点击在「开 / 关」两态间切换，比 `CheckBox` 更强调当前状态。开启态轨道填充主题色（或 `color` 指定的 `active_color`）、圆形滑块靠右；关闭态轨道置灰、滑块靠左；悬停时轨道颜色提亮。实际绘制尺寸按布局盒的 `宽 × 2/3`、`高 × 1/2` 计算并在盒内居中。

```qml
Switch { width: 60px height: 36px checked: false color: #409eff @change: "on_switch_change" }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `checked` | `false` | 初始开关状态（`"true"` / `"1"` 视为开启） |
| `color` | 主题 `primary_color` | 开启态轨道填充色（`active_color`） |
| `width` / `height` | — | 布局盒尺寸（绘制时取 2/3 宽、1/2 高并居中） |

- 事件：仅 `@change`——点击后 `checked` **确实发生改变**才派发，`event.value.as_bool()` 为新状态；**无 `@click` / `@focus` / `@blur`**。
- 无 `disabled` 拦截：点击总会 `toggle()`，如需禁用请在回调内自行判断并回写状态。
- 可作 `Form` 字段控件参与校验 / 重置（`get_field_value`、`reset_form_fields_by_ui_name` 均支持 Switch）。
- 命令式：`set_checked(bool)` / `toggle()` 改变状态；`set_widget_attr(id, "color", "#...")` 动态换开启色。

#### Slider（滑块）

```qml
Slider {
    width: 200px
    height: 40px
    min: 0
    max: 100
    value: 50
    step: 1
    show-value: true
    fill-color: #409eff
    @change: "on_slider_change"
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `min` + `max` | 组件默认 | **需同时给出**才 `set_range` |
| `value` | 组件默认 | 当前值 |
| `step` | 组件默认 | 步长 |
| `orientation` | horizontal | `horizontal` / `vertical` |
| `show-value` | 组件默认 | 显示数值 |
| `icon` / `hover-icon` / `active-icon` | — | 手柄正常 / 悬停 / 拖拽图标 |
| `track-color` / `fill-color` / `handle-color` | 组件默认 | 轨道 / 填充 / 手柄色（经 `set_attr`） |
| `handle-width` / `handle-height` | 组件默认 | 手柄尺寸 |
| `track-thickness` | 组件默认 | 轨道厚度 |

- 事件：`@change`（`event.value.as_f32()` 取值）。属性可 `{{}}` 绑定，实现运行时换色换图。

#### Form / FormItem（表单）

`Form` 负责标签宽度 / 位置 / 行内排列等下发；`FormItem` 渲染单个字段的标签、必填星号、校验错误并包裹一个输入控件。

```qml
Form {
    width: 400px height: wrap_content
    label-width: 90px
    label-position: right
    FormItem {
        label: "名称" prop: "name" required: true
        Input { width: match_parent height: 36px placeholder: "请输入名称" }
    }
    FormItem {
        label: "邮箱" prop: "email" type: "email"
        Input { width: match_parent height: 36px }
    }
    FormItem {
        label: "年龄" prop: "age" type: "number" min: 0 max: 150 message: "年龄需在 0~150 之间"
        Input { width: match_parent height: 36px }
    }
}
```

| 层级 | 属性 | 默认值 | 说明 |
|------|------|--------|------|
| `FormItem` | `label` | `""` | 标签文字 |
| `FormItem` | `label-width` | `80` | 标签区宽（下发给项） |
| `FormItem` | `label-position` | — | `left` / `right` / `top`（`LabelPosition::from_str`） |
| `FormItem` | `prop` | — | 字段绑定名 |
| `FormItem` | `required` | `false` | 必填（兼容字符串 `true`） |
| `FormItem` | `show-message` / `hide-required-asterisk` | 组件默认 | 错误提示 / 星号开关 |
| `FormItem` | `font-size` | 组件默认 | 字号 |
| `FormItem` | `min` / `max` | — | 数值 / 长度范围 |
| `FormItem` | `min-length`（回退 `minlength`）/ `max-length`（回退 `maxlength`） | — | 字符长度范围 |
| `FormItem` | `pattern` | — | 正则 |
| `FormItem` | `type` | — | 类型校验 `number` / `email` / `url` / `phone` / `date` |
| `FormItem` | `message` | — | 自定义错误消息 |

```rust
#[callback]
async fn on_submit(&mut self) {
    let ok = huiyu_gui_core::ui::widget_factory::WidgetFactory::validate_form_by_ui_name(&self.ui_name);
    debug!("[form] validate = {}", ok);
}
#[callback]
async fn on_reset(&mut self) {
    huiyu_gui_core::ui::widget_factory::WidgetFactory::reset_form_fields_by_ui_name(&self.ui_name);
}
```

- 自动校验：字段 `@blur` / `@change` 时按规则校验并在字段下方显示红字，同时在 `FormItem` 派发 `@validate`（`event.value` 是否通过、`event.item_data` 为 prop、`event.old_value` 为错误消息）。
- 命令式 API：`validate_form_by_ui_name`、`reset_form_fields_by_ui_name`、`clear_form_validate_by_ui_name`。支持字段控件：`Input` / `TextArea` / `Select` / `CheckBox` / `Switch`。

### 8.3 数据展示组件

#### List（列表）

```qml
List {
    width: match_parent height: 260px
    item-height: 40
    background-color: #26262b
    border: 1px solid #444
    data: {{data}}
    ListItemLayout {
        HLayout { height: 40px
            Label { text: $index }
            Label { text: $name weight: 1 }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `item-count`（回退 `count`） | 组件默认 | 条目数量 |
| `item-height` | 组件默认 | 行高 |
| `background-color` | — | 背景 |
| `border-width` / `border-color` / `border-radius` | 组件默认 | 边框 |
| `hover-background-color` | — | 悬停行色 |
| `data` | — | `{{Vec<T>}}` 绑定（`#[derive(FieldAccessor)]`） |
| `ListItemLayout` | — | 行模板；内部首个子节点作为模板根 |

- 事件：模板内组件可 `@click`，回调 `(index: usize, item_value: ItemValue<T>)`。

> **List 的 `@click` 语义：每次点击都触发，不去重「重复选中同一项」。**
> 源码（`WidgetRegistry::handle_inner_event` 的 List 分支）每次命中条目都会**无条件** `selected_index = Some(index)` 并派发一个 `EventType::Click`，即便点的就是当前已选中项也一样。这与 **Tab** / **RadioGroup** 不同——后者只在 `selected_index != old_index`（选中项**发生变化**）时才派发 `@change`，重复点当前项被忽略。
>
> 因此把 List 用作**分类 / 导航侧栏**（点击切换右侧内容）时，重复点击同一分类会触发多次回调；若回调里再做 `update_region` 整树重建，快速连点会排队多条重建消息、反复重建同一子树（曾表现为「切到自绘曲面页时波形被重建为空白」）。两种应对：
>
> - **应用层去重（推荐，不改框架语义）**：视图模型记录当前页码，切换回调开头对「页码未变」直接返回。示例见 `huiyu-gui-example` 的 `ac/all_components`：`apply_category(index)` 开头 `if index == self.current_page { return; }`，仅在真正切换分类时才 `update_region` 并更新 `current_page`。
> - **框架层对齐（改动更大）**：给 List 增加一个仅在索引变化时派发的 `@select` 语义事件（与 Tab/Radio 一致），导航类列表改用 `@select` 而非 `@click`。当前 List 的 `@click` 刻意保持「每次都发」，以兼容「把列表当按钮网格、需要对同一项重复操作」的场景。

#### Table（表格）

```qml
Table {
    width: match_parent height: 240px
    row-height: 36 header-height: 40
    background-color: #26262b
    hover-bg-color: #33333a
    data: {{table_data}}
    Column { field: "name" title: "Name" width: 150 fixed: "left" }
    Column { field: "age"  header: "Age" width: 80 editable: true }
    Column { field: "city" title: "City" width: 200 }
    Column { field: "op"   title: "操作" width: 90 fixed: "right" }
}
```

| 层级 | 属性 | 默认值 | 说明 |
|------|------|--------|------|
| `Table` | `row-height` / `header-height` | 组件默认 | 行高 / 表头高 |
| `Table` | `background-color` / `border-color` / `border-width` | 组件默认 | 样式 |
| `Table` | `hover-bg-color` | — | 悬停行色 |
| `Table` | `data` | — | `{{Vec<T>}}` 行数据 |
| `Column` / `TableColumnLayout` | `field` | `""` | 数据字段名 |
| `Column` | `title`（回退 `header`） | `""` | 列标题 |
| `Column` | `width` | `100` | 列宽 |
| `Column` | `editable` | `false` | 可编辑 |
| `Column` | `fixed` | 不锁定 | 锁定列：`"left"` / `"right"`（`true`/`1` 等同 `left`），不随横向滚动 |
| `TableRowLayout` | — | — | 行模板（取首个子节点） |

- **锁定列（fixed）**：声明 `fixed: "left"/"right"` 的列固定在表格左/右缘，横向滚动只作用于其余列；锁定带以不透明底色叠画遮挡滚到其下方的可滚列，命中（排序/点击/双击/悬停）与横向滚动条轨道均按锁定/可滚分区计算。无锁定列时行为与旧版完全一致。
  已知边界：`span-method` 合并不应跨越锁定/可滚分区边界；`TableRowLayout` 模板行模式不支持锁定列。
- **宽度用 `match_parent`，不要把表格宽度写成固定像素**：Table 自身已处理列溢出（自绘横向滚动条），若同时被包在 `ScrollView` 内且表宽超出视口，会出现外层横条 + 表格横条**两条并存**，而表格那条的一部分被外层裁掉——观感即「横向滚动条不好使/拖不动」。
- **滚动条拖拽必须双链路接通**：Table 的滚动条拖拽态记在组件内部（`is_dragging_scrollbar_x/y`，公开只读判定 `is_scrollbar_dragging()`），
  而鼠标移动事件由宿主派发——顶层走 `dragging_widget_id` 快速/慢速路径，被包在 `ScrollView` 内时走 `find_drag_candidates` + `handle_content_drag`。
  组件放进滚动容器后“看得见滚动条却拖不动”，通常就是这两处之一漏登记（详见 §7.6）。
- **横纵偏移均跨重建保留**：`scroll_offset_x` 与 `scroll_offset_y` 一起进 `get_all_scroll_offsets()` / `restore_scroll_offsets()`，恢复入口 `restore_scroll_offset_x` 按新表宽下的 `max_scroll_x()` 钳制（窗口变宽、溢出量变小时越界部分自动截掉）。

#### Tree（树形）

```qml
Tree {
    width: match_parent height: 220px
    row-height: 32 indent-width: 20
    checkable: true
    data: {{tree_data}}
    TreeItemLayout { HLayout { Label { text: $name } } }
    @click: "click_tree_item"
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `row-height` | 组件默认 | 行高 |
| `indent-width` | 组件默认 | 缩进宽度 |
| `checkable` | `false` | 复选框（兼容 `Bool` / 字符串 `true` / `1` / 数字非 0） |
| `background-color` / `border-width` / `border-color` / `border-radius` | 组件默认 | 样式 |
| `hover-background-color` | — | 悬停行色 |
| `data` | — | 含 `children`、`#[key]` 的树数据 |
| `TreeItemLayout` | — | 节点模板 |

- 事件：`@click`，回调 `(key: Value, item_value: ItemValue<T>)`。

#### Collapse（折叠面板）

```qml
Collapse {
    width: match_parent
    mode: accordion          # accordion / multiple
    header-height: 40
    CollapseItem { title: "面板1" content: "内容1" expanded: true }
    CollapseItem { title: "面板2" content: "内容2" disabled: false }
}
```

| 层级 | 属性 | 默认值 | 说明 |
|------|------|--------|------|
| `Collapse` | `mode` | multiple | `accordion`（互斥）/ 其它为 multiple |
| `Collapse` | `header-height` | 组件默认 | 头部高度 |
| `CollapseItem` / `Item` | `title` | `""` | 面板标题 |
| `CollapseItem` / `Item` | `content`（回退 `text`） | `""` | 面板内容 |
| `CollapseItem` / `Item` | `expanded` | `false` | 默认展开（兼容 `true` 字符串） |
| `CollapseItem` / `Item` | `disabled` | `false` | 禁用 |

#### Progress（进度条）

```qml
Progress { width: 200px height: 20px min: 0 max: 100 value: 60 show-percentage: true status: success }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `min` + `max` | 组件默认 | **需同时给出**才 `set_range` |
| `value` | 组件默认 | 当前进度 |
| `show-percentage` | 组件默认 | 显示百分比文字 |
| `indeterminate` | 组件默认 | 不确定（忙碌）模式 |
| `orientation` | horizontal | `horizontal` / `vertical` |
| `status` | normal | `success` / `warning` / `error` / `normal` |
| `fill-color` / `track-color` | 组件默认 | 进度 / 轨道色 |
| `bar-thickness` | 组件默认 | 进度条厚度 |

- 每次渲染全量重绘固定轨道矩形，无拖影。

#### Loading（加载指示器）

```qml
Loading { width: 60px height: 50px size: medium text: "加载中" show-text: false color: #409eff }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `size` | medium | `small` / `medium` / `large` |
| `text` | — | 加载文字 |
| `show-text` | 组件默认 | 是否显示文字 |
| `color` | 组件默认 | 指示色 |

- 由帧循环（`UiMessage::LoadingTick`）驱动旋转动画，无需事件。

#### Calendar（日历）

```qml
Calendar { width: 300px height: 280px year: 2026 month: 9 selected-day: 30 first-day-of-week: 1 }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `year` / `month` | 当前年 / 月 | 初始浏览年月 |
| `selected-day` | — | 初始选中日 |
| `first-day-of-week` | 组件默认 | 周起始日 |

#### DatePicker（日期选择器）

```qml
DatePicker { width: 200px height: 36px year: 2026 month: 9 day: 30 placeholder: "选择日期" @change: "on_date_change" }
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `year` / `month` / `day` | 组件默认 | 初始年月日（给 `day` 会生成 `yyyy-MM-dd` 显示文本） |
| `placeholder` | 组件默认 | 占位 |

- 事件：`@change`（选定日期后）。面板浏览月与选中日期自动对齐。

#### Carousel（轮播）

```qml
Carousel {
    width: match_parent height: 200px
    autoplay: true interval: 3000
    CarouselItem { content: "幻灯片 1" }
    CarouselItem { text: "幻灯片 2" }
}
```

| 层级 | 属性 | 默认值 | 说明 |
|------|------|--------|------|
| `Carousel` | `autoplay` | 组件默认 | 自动播放 |
| `Carousel` | `interval` | 组件默认 | 切换间隔（毫秒） |
| `CarouselItem` | `content`（回退 `text`） | `""` | 幻灯片内容 |

#### Canvas（自绘画布）

自绘组件，内容不随数据绑定自动更新，重绘时机 / 路径 / resize 复原由宿主视图在 `on_update` 里按契约实现。完整属性与范式见 [§2.3 自绘组件重绘契约](#23-自绘组件重绘契约-canvas--surface) 与 [canvas.md](huiyu-gui/documents/canvas.md)。

#### MouseArea（鼠标交互覆盖层）

仿 QML `MouseArea`：一个**本身不可见**（可选调试底色/边框）的矩形区域，专门**捕获并转发鼠标交互信号**，不承担绘制职责。典型用法是叠加在 `Canvas` / 内容之上（放进 `BoxLayout`——堆叠布局，两子件均 `match_parent` 即叠于同一矩形，`MouseArea` 声明在后 z 序更高、透明但拦截鼠标），由应用层 `#[callback]` 据信号维护交互状态。

与 `Canvas` 复用同一套「区域 → 局部坐标」鼠标派发机制：`@mousedown`/`@mousedrag`/`@mouseup`/`@mousemove` 的 `value` 统一为**区域左上角局部坐标** `"x,y"`（`@wheel` 额外携带增量 `"x,y,delta"`，delta 正=向上；`@click` 在抬起仍位于区域内时补发；`@doubleclick` 命中区域即触发）。`MouseArea` 结构体近似无状态，仅记录按下态与 `containsMouse` 供事件序列判定。

```qml
# BoxLayout 为堆叠布局：Canvas 打底绘制，MouseArea 透明覆盖其上捕获全部鼠标事件
BoxLayout {
    width: match_parent
    height: 0
    weight: 1

    Canvas { id: "ma_canvas" width: match_parent height: match_parent background-color: #eef3fb }

    MouseArea {
        id: "ma_overlay"
        width: match_parent
        height: match_parent
        hover-enabled: "true"       # 开启 @mouseenter/@mouseleave/@mousemove
        accepted-buttons: "left"    # left / right / all（决定按下/点击/拖拽/抬起信号）
        event-throttle: "16"        # @mousedrag/@mousemove 前缘节流（毫秒，0=不节流）
        @mousedown:   "on_area_down"
        @mousedrag:   "on_area_drag"
        @mouseup:     "on_area_up"
        @click:       "on_area_click"
        @doubleclick: "on_area_double"   # 别名 @dblclick
        @wheel:       "on_area_wheel"
        @mouseenter:  "on_area_enter"    # 别名 @entered
        @mouseleave:  "on_area_leave"    # 别名 @exited
        @mousemove:   "on_area_move"
    }
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `x` / `y` / `width` / `height` | 布局给定 | 区域矩形（局部坐标基准；命中判定 `is_inside` 以此为准） |
| `enabled` | `true` | 为 `false` 时不派发任何按下/拖拽/抬起/点击/双击/滚轮/悬停信号（QML `enabled`） |
| `hover-enabled` | `false` | 是否开启悬停信号 `@mousemove`/`@mouseenter`/`@mouseleave`（QML `hoverEnabled`） |
| `accepted-buttons` | `"left"` | 接受的鼠标按键 `"left"` / `"right"` / `"all"`（仅决定按下/点击/拖拽/抬起；右键恒经 `@contextmenu` 全局派发） |
| `event-throttle` | `0` | 高频 `@mousedrag`/`@mousemove` 前缘节流间隔（毫秒，`0`=不节流） |
| `background-color` / `border-*` | 空（透明） | 可选调试底色/边框，用于可视化命中区域；默认完全不可见 |

- 事件（QML 信号对齐）：`@mousedown`(pressed)、`@mousedrag`(positionChanged·拖拽)、`@mouseup`(released)、`@click`(clicked)、`@doubleclick`/`@dblclick`(doubleClicked)、`@wheel`(wheel)、`@mouseenter`/`@entered`(entered)、`@mouseleave`/`@exited`(exited)、`@mousemove`(positionChanged·悬停)、`@contextmenu`(右键)。
- `containsMouse`（QML 同名）：进入/离开时分别触发 `@mouseenter`/`@mouseleave`，应用侧可据此维护高亮态。

**可运行示例**：启动中心「MouseArea 鼠标交互」卡片（`assets/ac/mouse_area.ui` + `huiyu-gui-example/src/view/mouse_area_demo.rs`）演示了**覆盖层拖拽**（把小球拖到光标处）、滚轮缩放半径、双击复位居中、悬停进入/离开高亮描边与实时光标坐标回报。回调中解析局部坐标的范式：

```rust
// 从 "x,y" 局部坐标字符串解析
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

// @mousedrag：拖拽态下把绘制目标跟随到当前光标局部坐标，重绘 Canvas
#[callback]
async fn on_area_drag(&mut self, event: &Event) {
    if let Some((lx, ly)) = parse_xy(event) {
        // 交互态（小球位置 / 半径 / 是否拖拽）受 #[view] 字段类型限制，用 thread_local 承载
        BALL.with(|b| b.set((lx, ly)));
        self.status_label = format!("拖拽中 @ ({:.0}, {:.0})", lx, ly);
        self.repaint();   // WidgetFactory::update_all_canvases 命中 ma_canvas 重排图元（回调后自动整帧重绘）
    }
}
```

> 与 `Canvas` 鼠标交互的区别：`Canvas` 既绘制又接收鼠标；`MouseArea` **只接收鼠标、不绘制**，适合把「交互层」与「可视内容」解耦（如覆盖在任意组件树 / 图片 / 表格上方做框选、拖放、手势热区）。改 `.ui` 资源后需 `cargo clean -p huiyu-gui-example` 强制重烤。

#### Html（网页嵌入）

在窗口上叠加一块**系统 WebView**（真实网页）。Html 在 DSL 里只占一个矩形并绘制**占位底色**，真实网页由各平台 backend 把原生 webview / iframe 定位到该矩形的物理像素区域。由 feature `sys-webview` 门控（**默认关闭**）。

```qml
Html {
    id: "demo_web"                 # webview 句柄（缺省由工厂以自增 html_<数字id> 填充）
    url: "https://example.com"     # 外链，非空时优先于 html；支持 {{}} 绑定切换页面
    # html: "<h1>内联片段</h1>"     # 内联 HTML（url 为空时用；多行标记不走 {{}}）
    width: match_parent
    height: 0
    weight: 1
    background-color: #f5f5f5      # 占位底色：叠加成功被原生层盖住，失败 / 未开 feature 时露出
    visible: true                  # false 时隐藏 webview 且不铺占位底色；支持 {{}} 绑定
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `id` | `html_<数字id>`（自增） | webview 句柄，平台侧据此幂等创建 / 更新 / 销毁叠加层 |
| `url` | 空 | 远程 / 本地 URL，非空优先于 `html`，支持 `{{}}` 绑定 |
| `html` | 空 | 内联 HTML 片段，不走 `{{}}` 绑定 |
| `background-color` | `#f5f5f5` | 占位底色 |
| `visible` | `true` | 显隐，支持 `{{}}` 绑定 |

##### 内部实现方案

**核心约束**：本框架为软件渲染（tiny-skia → softbuffer / wgpu），[wry](https://docs.rs/wry) 无法把网页画进 framebuffer；桌面 / iOS 创建的是**原生子窗口 webview**、Web 端为绝对定位 `<iframe>`，均叠加在窗口之上。`wry::WebView` 是 `!Send`，只能在**创建它的那个线程**操作。

**具体实现流程图**（自 `.ui` 声明 → 主线程投递 → 原生 webview 叠加，含新标签拦截与「原生侧→DSL 事件」双回路）：

```mermaid
flowchart TD
    A[".ui: Html { id / url|src / html / new-window / hosts / @load… }<br/>create_widget 建 Html widget（仅占位矩形）"] --> B["建树后 / resize·DPI 重建后 / update_region 局部刷新后"]
    B --> C["sync_html_for_view(view_id)"]
    C --> D["collect_html_ops()<br/>收集 handle + content + 逻辑矩形 + visible + new_window + hosts（仅顶层注册表）"]
    H["#[callback] 内按句柄调用<br/>platform::html_evaluate / html_evaluate_result / html_go_back / html_set_visible …"] --> P
    D --> P["platform 能力槽<br/>html_upsert / set_bounds / set_visible / evaluate / evaluate_result / go_back / go_forward / reload / close"]
    P --> Q{"webview_available()?"}
    Q -->|"否：sys-webview 关 / 平台无实现"| R["安全 no-op<br/>html.rs render 画占位底色"]
    Q -->|"是"| S["注入体 DesktopWebview / IosWebview<br/>仅持 Arc&lt;EventLoopProxy&gt;，本身 Send+Sync"]
    S -->|"proxy.send_event(UserEvent::HtmlOp(HtmlCommand))"| T["主线程 user_event → apply_html_command"]
    T --> U{"HtmlCommand 分支"}
    U -->|"Upsert 句柄不存在"| V["WebViewBuilder::build_as_child(winit Window)<br/>同线程同父 HWND；挂 new_window/navigation/page_load/title/ipc handler；creating 重入守卫"]
    U -->|"Upsert 已存在"| W["内容未变仅 set_bounds；变了 load_url/load_html"]
    U -->|"Navigate"| X["load_url（target=_blank 转入本窗）"]
    U -->|"Evaluate/GoBack/GoForward/Reload/Close"| Y["evaluate_script / go_back / go_forward / reload / remove→drop"]
    U -->|"EvaluateResult"| EV["evaluate_script_with_callback"]
    V --> Z["wry::WebView（WebView2 子窗口）<br/>存于 DesktopApp::webviews，恒叠在客户区之上"]
    W --> Z
    X --> Z
    Y --> Z
    EV --> Z
    Z -.->|"页面内 target=_blank / window.open"| N["new_window_req_handler：Deny 新窗口<br/>+ send_event(HtmlCommand::Navigate)"]
    N -.-> T
    Z -.->|"@load / @navigate / @titlechange / @message(ipc.postMessage) / @evalresult"| E["wry handler 捕获→ proxy.send_event(UserEvent::HtmlEvent(HtmlEventMsg))"]
    E -.-> ET["主线程 user_event → dispatch_html_event<br/>window_id→view_id, handle→widget_id, trigger_event_with_callback 命中 DSL 回调"]
```

**线程模型（主线程，非独立 worker）**：`wry::WebView` `!Send`，且 Windows 的 WebView2 **硬性要求 controller 的创建与其父窗口在同一 UI 线程**——跨线程 `build_as_child` 只会得到空白子窗。故 WebView 的创建与全部操作都放在 **winit 主线程**的 `user_event` 回调里（parent 直接用 winit `Window` 本体，其自身 `impl HasWindowHandle`，同线程同父合法）。

> 历史纠偏：本组件一度被迁到独立 `huiyu-webview` worker 线程，理由是「`build_as_child` 内部 `wait_with_pump` 会重入尚未返回的 winit `WndProc` → 整窗卡死」。经真机取证，**该重入假设不成立**（winit 的 user_event 不会被 wry 的消息泵重派），当时的卡死真凶另有其因（`.ui` 词法器 panic 打死 UI 线程），worker 方案反而因跨线程 parent 得到空白页。故已回退主线程模型，与 iOS 后端同构。若将来真机复现主线程 build 重入挂死，再迁可重入的 tao。

**能力槽（core 只定义、platform 注入）**：复用剪贴板 / 文件选择同款范式，`platform.rs` 定义 `WebviewOps` trait（9 个同步、发射后不管的方法：`upsert` / `set_bounds` / `set_visible` / `evaluate` / `evaluate_result` / `go_back` / `go_forward` / `reload` / `close`）与 `HtmlContent{ Url(String), Html(String) }` 内容枚举；`OnceLock<Mutex<Slots>>` 中的 `webview: Option<Arc<dyn WebviewOps>>` 为能力槽，各 backend 启动时经 `set_webview_ops(..)` 注入。**core 不依赖 wry**。便捷入口 `webview_available()` / `html_upsert` / `html_set_bounds` / `html_set_visible` / `html_evaluate` / `html_evaluate_result` / `html_go_back` / `html_go_forward` / `html_reload` / `html_close` 在未注入后端时全部**安全 no-op**（不 panic）。

**投递（单跳，主线程执行）**：`UserEvent` 有两条 Html 相关变体——`HtmlOp(HtmlCommand)`（宿主→webview 命令）与 `HtmlEvent(HtmlEventMsg)`（webview 原生侧→DSL 事件回投）。`HtmlCommand` 为纯数据、全 owned 枚举（`Upsert{ handle, window_id, content, x, y, w, h, new_window, hosts }` / `SetBounds{..}` / `SetVisible{..}` / `Evaluate{..}` / `EvaluateResult{..}` / `GoBack`/`GoForward`/`Reload{ handle, window_id }` / `Close{..}` / `Navigate{ handle, window_id, url }`）。注入体 `DesktopWebview` / `IosWebview`（各持 `Arc<EventLoopProxy<UserEvent>>`、本身不含 WebView 故满足 `Send + Sync`）把每次便捷入口调用打包成 `HtmlCommand`，经 `proxy.send_event(UserEvent::HtmlOp(cmd))` 投回**主线程**（第一跳亦是唯一一跳）。主线程 `user_event` 的 `HtmlOp` 臂直接 `apply_html_command(app, &mut webviews, &mut creating, cmd)` 对真实 `WebView` 增删改查——`webviews: HashMap<(window_id, handle), (wry::WebView, HtmlContent)>`（值含上次已加载内容，供内容未变时跳过重复导航）由 `DesktopApp` 持有，`creating: HashSet<(window_id, handle)>` 为创建重入守卫。Upsert 幂等：句柄不存在则 `WebViewBuilder::new().with_bounds(rect).with_url/with_html(..)` 并挂 `with_new_window_req_handler`/`with_navigation_handler`/`with_on_page_load_handler`/`with_document_title_changed_handler`/`with_ipc_handler` 后 `build_as_child(&*window)`，已存在则内容比对后 `load_url/load_html` + `set_bounds`。坐标为客户区**逻辑像素**，主线程按窗口 `scale_factor` 换算物理 `Rect`（`to_rect`）。Web 端单线程 wasm 直接操作 iframe DOM、无需代理。

**事件回投（webview→DSL，单跳主线程）**：wry 的 `on_page_load_handler` / `navigation_handler` / `document_title_changed_handler` / `ipc_handler`（页面内 `window.ipc.postMessage`）/ `evaluate_script_with_callback` 捕获到页面事件后，均经 `event_loop_proxy` 投递 `UserEvent::HtmlEvent(HtmlEventMsg{ window_id, handle, kind })`（kind 为 `Load`/`Navigate`/`TitleChange`/`Message`/`EvalResult`，均携带 `String` 载荷）。主线程 `user_event` 的 `HtmlEvent` 臂调 `WidgetFactory::dispatch_html_event(window_id, handle, kind)`：据 `window_id` 反查 `view_id`、据 `handle` 在顶层注册表定位组件数字 id，组装 `Event`（载荷同时写入 `item_data` 供 `String` 回调参数取用、写入 `value` 供 `Value` 参数取用）走 `trigger_event_with_callback` 命中 DSL 的 `@load`/`@navigate`/`@titlechange`/`@message`/`@evalresult` 回调。仅桌面 / iOS（`sys-webview`）接线；Web / Android 不产出此类事件。

**位置同步与生命周期**（`widget_factory.rs`）：

- `sync_html_for_view(view_id)`：经 `WidgetRegistry::collect_html_ops()` 收集该视图的 Html（handle + content + 矩形 + visible），解析 `Application::get_window_id_by_view_id`，逐个幂等 `html_upsert` + `html_set_visible`。坐标为客户区**逻辑像素**，主线程按窗口 `scale_factor` 换算物理像素（`to_rect`）。在**建树后 / `handle_window_resize`（resize · 最大化 · DPI）重建后 / `update_region` 局部刷新后**各调一次，与 canvas / 媒体同步钩子同构、幂等。
- ⚠ `collect_html_ops` 只扫**顶层注册表**：放进 ScrollView 内容缓存里的 Html 不被收集——这是「不随滚动」限制的直接体现，Html 须置于非滚动顶层布局。
- 销毁：视图移除 / 导航（`unregister_view`）、孤儿回收（`remove_orphan_view`）经 `close_html_for_view` 逐 handle `html_close`（发 `HtmlCommand::Close` → 主线程 `webviews.remove(..)` → drop → 原生子窗口随之销毁）；窗口 `CloseRequested` 时桌面 backend 在**主线程**直接 `self.webviews.retain(|(wid, _), _| *wid != window_id)` 清掉本窗名下全部 `WebView`，防泄漏。
- 锁序：`sync_html_for_view` / `close_html_for_view` **须在释放 `VIEW_REGISTRY` 写锁之后调用**（内部再取 VIEW 读锁 + widget_registry + windows，持写锁调用会自死锁）。

**feature 门控**：`sys-webview` 默认关闭。core `[features]` 有 `sys-webview = []`（不加入 `default`）；`huiyu-gui-platform-desktop` / `-ios` 的 `sys-webview = ["huiyu-gui-core/sys-webview", "dep:wry", ..]`（parent 直接用 winit `Window`，其自身 `impl HasWindowHandle`，同线程同父，无需再单独引入 `windows` / `raw-window-handle`）；门面 `huiyu-gui` 透出 `webview = ["huiyu-gui-platform-desktop?/sys-webview", "huiyu-gui-platform-ios?/sys-webview"]`（`?` 仅当对应 optional dep 已启用才转发）。关闭时不注入槽，Html 纯占位渲染，桌面零回归；`cargo tree` 已验证 feature 关闭时 core 不拉入 wry / webview2。

**渲染与交互**：`html.rs` 的 `render` 只画占位底色矩形；`is_interactive()` 恒 false（webview 自身捕获鼠标键盘，事件穿过软件画布无意义）。

**各平台实现矩阵**：

| 平台 | 注入体 | 后端 | 真嵌 |
|------|--------|------|:---:|
| 桌面（Win / macOS / Linux-X11） | `webview.rs::DesktopWebview`（投主线程）→ `user_event` 主线程 `apply_html_command` | wry child webview（`build_as_child` + `set_bounds(Rect)`，`WebView` 存于 `DesktopApp::webviews`，**全程主线程**） | ✅ |
| Web（wasm32） | `web_platform.rs::WebWebview`（thread_local iframe 表） | 绝对定位 `<iframe>`（url→`src`、html→`srcdoc`） | ✅ |
| iOS | `webview.rs::IosWebview`（与桌面同构） | wry（WKWebView） | ⚠ 真机不支持子窗口 / 边界时 warn 退化占位 |
| Android | `android_platform.rs::AndroidWebview` | NativeActivity 无 Java View 宿主，各方法全 no-op 桩 | ❌ 仅占位；真嵌需换 tao / 自定义 Activity（后续里程碑） |

**叠加模型固有限制**：webview 恒在最上层、不能被任何 HuiYu 组件遮挡、不受圆角 / [Mask](huiyu-gui/documents/mask.md) 遮罩影响、不参与 [ScrollView](huiyu-gui/documents/scrollview.md) 裁剪 / 滚动。请把 Html 视作一块**固定位置**的嵌入区域。

**可运行示例**：`assets/ac/html.ui` + `huiyu-gui-example/src/view/html.rs`（启动中心「Html 网页」卡片，`HtmlView`），演示建树后自动叠加、按句柄 `platform::html_evaluate` 改写网页内容、`html_set_visible` 显隐；并演示导航历史（`html_go_back`/`go_forward`/`reload`）、`html_evaluate_result` 取回 `document.title`、`window.ipc.postMessage` 触发 `@message`，以及 `@load`/`@navigate`/`@titlechange`/`@message`/`@evalresult` 事件回投到 DSL 回调并回显。完整属性 / 事件 / 生命周期 / API 见分文档 [html.md](huiyu-gui/documents/html.md)。

### 8.4 浮层组件

#### Dialog（对话框）

```qml
Dialog {
    x: 300 y: 200 width: 360 height: 240
    title: "提示"
    content: "这是一段对话框内容。"
    modal: true
    visible: false
    @confirm: "on_dialog_ok"
    @cancel: "on_dialog_cancel"
    @close: "on_dialog_close"
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `title` | `""` | 标题 |
| `content` | `""` | 内容 |
| `modal` | 组件默认 | 模态（兼容 `Bool` 与字符串 `false` / `0`） |
| `visible` | 组件默认（常设 `false`） | 可见（兼容字符串 `true` / `1`） |

- 显示（Rust）：`WidgetFactory::show_dialog_by_ui_name(&self.ui_name)`。事件：`@confirm` / `@cancel` / `@close`。

#### Popup（弹出面板）

```qml
Popup {
    x: 300 y: 200 width: 280 height: 160
    content: "点击外部关闭。"
    shadow: true
    close-on-click-outside: true
    padding: 12
    visible: false
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `content` | `""` | 内容文本 |
| `close-on-click-outside` | 组件默认 | 点击外部关闭（兼容字符串） |
| `shadow` | 组件默认 | 阴影（兼容字符串） |
| `visible` | 组件默认（常设 `false`） | 可见 |
| `padding` | 组件默认 | 内边距（字符串数字） |

- 显示（Rust）：`WidgetFactory::show_popup_by_ui_name(&self.ui_name)`。`Popup` / `Dialog` 置于 `Window` 下作为浮层，不随滚动偏移。

#### Notification（通知）

`.ui` 中可声明（默认作为浮层配置），更常用 Rust 命令式弹出：

```rust
#[callback]
async fn notify_info(&mut self) {
    huiyu_gui_core::app::app::Application::notification(
        "Info", "这是一条信息通知",
        huiyu_gui_core::component::widget::common::MessageType::Info,
        3000, // 时长（毫秒）
    );
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `title` / `message` | `""` | 标题 / 内容 |
| `type` | info | `warning` / `error` / `success` / `info`（含 `warn` / `err` / `ok` 简写） |
| `duration` | 组件默认 | 显示时长（毫秒） |
| `position` | top-right | `top-right` / `top-left` / `bottom-right` / `bottom-left` / `top-center` / `bottom-center` |
| `show-close` | 组件默认 | 关闭按钮 |
| `visible` | 组件默认 | 是否可见 |

- 事件：`@close`；按钮可 `@click`。

### 8.5 动画组件

#### 动画驱动模型（线程归属）

**结论：动画的推进与渲染既不在 winit GUI 主线程、也不在任何独立「渲染线程」，而是由 tokio UI 消息循环（后台异步任务）以 33ms 定时器节拍驱动并就地完成重绘。**

原生端（桌面 / Android）完整链路：

```text
33ms interval 任务（tokio worker 线程）
  └─ 投递 UiMessage::LoadingTick（≈30fps，见 platform-desktop/src/lib.rs）
       └─ UI 消息循环任务 handle_ui_message(LoadingTick)
            ├─ Camera::tick_paint_all()：摄像头帧上屏驱动（多窗全局一次）
            ├─ 逐窗口：
            │   ├─ registry.tick_cursor_blink()：聚焦输入组件光标闪烁（独立于动画）
            │   ├─ registry.has_animation_widgets() → tick_loading_widgets()
            │   │   ├─ 顶层动画组件（anim_widget_ids）逐一遍历推进
            │   │   └─ 顶层 ScrollView → scroll.tick_animations()
            │   │       └─ 遍历 anim_children（内部动画子集缓存）逐一遍历推进
            │   ├─ 有动画推进/光标变/摄像头新帧 → render_dirty_window()
            │   └─ FrameAnimation @triggered / PropertyAnimation @finished 事件
            │       → trigger_event_with_callback → render_dirty_window()
            └─ 最终 present()：上传到屏幕（内联在同一 tokio 任务）
```

| 角色 | 所在线程 | 说明 |
|------|----------|------|
| 动画节拍（33ms LoadingTick 定时器） | tokio runtime worker | 常驻发送；空闲时由 `has_animation_widgets()` 快速跳过遍历 + `render_dirty_window` 无脏早退，空转开销极小 |
| 动画状态推进（tick/插值/帧号） | tokio worker（UI 消息循环任务） | 插值基于墙钟 `now_ms`，帧率上限 ≈30fps，与 vsync 解耦 |
| 动画帧的合成与 present | 同上（同一任务内联执行） | 框架为 tiny-skia CPU 软渲染，**无独立渲染线程**；谁处理消息谁绘制 |
| winit GUI 主线程 | OS 事件线程 | 只做「OS 事件 → UiMessage」投递，以及 `RedrawRequested` / `Occluded` / `Focused` 等系统重绘时机用 `block_on` 在本线程执行全量 `draw()` |
| 视频 / 音频解码 | 专属后台线程（`video_player.rs` 的 `thread::Spawn`） | 唯一真正独立于 UI 的媒体线程；只负责产帧写入共享状态，UI 侧 `tick` 读帧序号判断是否需要重绘，解码线程不直接绘制 |
| Web（wasm） | 浏览器主线程 | 单线程模型：同样的 33ms 定时器由 JS 事件循环驱动，动画 tick 与渲染全部在浏览器主线程完成 |

#### 动画组件注册与识别

系统通过**两条路径**识别哪些组件需要每帧推进：

**路径 1：顶层注册表**（`WidgetRegistry::anim_widget_ids`）

当组件构建完成后写入 `WidgetRegistry::insert(id, widget)` 时，内部按 `downcast` 检测组件类型，命中以下 7 类则把 `id` 加入 `anim_widget_ids: HashSet<u64>`：

| 组件 | 动画内容 | 启动方式 |
|------|----------|----------|
| `Loading` | 旋转圈角度 | 构造即可见即自动转动 |
| `SpriteAnimation` | 逐帧图片/精灵图切换 | `auto-play: true` 构造即播；否则 `play()` API |
| `FrameAnimation` | 内部帧号 +1 | `running: true` 构造即启动 |
| `PropertyAnimation` | from→to 插值 | `auto-start: true` 构造即启动 |
| `Video` | 解码线程产帧读取 | `auto-play: true` 构造即播 |
| `Audio` | 播放进度检测 | `auto-play: true` 构造即播 |
| `Scene3D` (3d) | 自旋转角度 | `auto-rotate: true` 构造即转 |

删除组件时 (`remove`) 同步从 `anim_widget_ids` 移除，保证不空转。

**路径 2：ScrollView 内部动画子集**（`anim_children`）

ScrollView 的子组件**不在顶层 `widgets` 表中**（由内容模板缓存内部管理），故需单独筛选与驱动。

在 `ensure_content_widgets()`（内容首次构建 / `update_region` 重建时调用）内按 `tag` 筛选并缓存为 `anim_children: Vec<(WidgetPtr, u64)>`：

| tag 匹配 | 额外条件 | 动画内容 |
|----------|----------|----------|
| `Loading` | — | 旋转圈 |
| `Carousel` | — | 自动播放切片 |
| `SpriteAnimation` | — | 逐帧图片 |
| `PropertyAnimation` | — | 属性插值（写 `anim_rects`） |
| `FrameAnimation` | — | 帧驱动 + `@triggered` 冒泡 |
| `Video` | — | 解码帧读取 |
| `Progress` | `indeterminate: true` | 不确定态滑动条纹 |
| `Scene3D` | `cfg!(feature = "3d")` | 3D 自旋转 |

`has_animation()` 仅判断 `!anim_children.is_empty()`，供顶层 `has_animation_widgets()` 确定 LoadingTick 是否需要驱动该滚动容器。

#### LoadingTick 每帧推进流程（`tick_loading_widgets`）

源码：`huiyu-gui-core/src/component/widget/widget_trait.rs` 约 L1057–L1271

```
1. 遍历 anim_widget_ids（顶层）：
   ├─ Loading → tick() + mark_dirty(id)
   ├─ SpriteAnimation → tick(now_ms) + 帧切换时 mark_dirty
   ├─ FrameAnimation → tick() + 产出 @triggered Event
   ├─ PropertyAnimation → tick(now_ms) + 把插值写入 target 组件几何 + mark_dirty(target_id)
   ├─ Video → tick() + 新帧时 mark_dirty + 产出 @time/@ended
   ├─ Audio → tick() + 产出 @time/@ended
   └─ Scene3D(3d) → tick() + mark_dirty

2. 遍历顶层 ScrollView 组件：
   ├─ scroll.tick_animations()（内部同逻辑对 anim_children 逐组件推进）
   ├─ scroll.take_pending_events()（FrameAnimation @triggered 冒泡）
   └─ advanced = true → mark_dirty(scroll_id)（让增量渲染重绘该滚动区）

3. 返回 (has_anim, events)：
   ├─ has_anim = true → 调用 render_dirty_window() 触发增量渲染 + present
   └─ events 非空 → trigger_event_with_callback() + 再次 render_dirty_window
```

#### ScrollView 内部动画的特殊处理

- **mark_child_dirty**：与顶层不同，ScrollView 内部动画组件变化不直接登记主 `dirty_widgets`，而是记入 `dirty_children`——渲染时只重绘该子组件所在矩形，避免整页重绘。
- **PropertyAnimation**：插值写入 `anim_rects`（组件 id → 覆盖矩形），渲染模板内容时以此矩形替代布局位置绘制，并置 `needs_full_redraw`（动画改变了组件的可见位置，需确保旧位置像素被父背景覆盖）。
- **FrameAnimation**：`@triggered` 事件不能即时派发（在 ScrollView 渲染循环内会递归加锁），故缓存到 `pending_events`，由外层 `take_pending_events()` 在 tick 后统一取出并冒泡。
- **Scene3D（3d feature，自动开启 gpu）**：tick 推进旋转角 + `mark_child_dirty` 触发本帧重绘 → `Scene3D.render` 推入新姿态到全局视口收集器 → `present()` drain 收集器并离屏渲染 + 合成。若 Scene3D 不在 anim_children 中则只画 2D 占位底色、不产生 3D 画面。

#### 光标闪烁

独立于动画组件体系，由 `LoadingTick` 处理内 `registry.tick_cursor_blink()` 单独驱动。只要存在聚焦的输入组件（Input / TextArea / RichEditor）就每帧推进计数器，达到 `cursor_blink_interval`（约 500ms）时切换光标可见性、置 `cursor_changed=true` 触发增量重绘。

#### 摄像头帧驱动

`Camera::tick_paint_all()` 在 `LoadingTick` 处理**最开头**、窗循环**外**调用（多窗共持 `painted_seq`，放入窗循环会重复消耗新帧序号）。命中的曲面已在内部标脏，随动画路径一同渲染上屏。

#### 通知淡出

独立定时器（100ms）：仅在有通知活跃时投递 `UiMessage::NotificationTick`，按帧逐步减小 `opacity`，动画结束后自动关闭定时器。与动画组件共用 `render_dirty_window` 增量渲染路径。

#### 要点

- **想让动画跑就在视图里放对应组件即可**——上表全部动画组件及聚焦输入框光标闪烁共用同一个 33ms 节拍，无需应用侧自建定时器。
- **更高帧率 / 外部逐帧动画**（如 ECG）不要挤占该 30fps 节拍，应走 `update_all_canvases_incremental` + 自建消息投递（见 §6.7）。
- **锁保护跨线程渲染**：窗口对象为 `Arc<Mutex<Window>>`，动画渲染（tokio worker）与系统重绘（winit 主线程）可能在不同线程触碰同一窗口，故锁序固定 window → widget_registry，避免 ABBA 死锁。

#### SpriteAnimation（精灵 / 逐帧动画）

```qml
SpriteAnimation {
    width: 120px height: 120px
    src: "assets/run.png" columns: 8 rows: 1 total-frames: 8
    fps: 12 loop: true auto-play: true
}
# 或逐帧图片：frame-paths: "assets/f1.png,assets/f2.png,assets/f3.png"
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `src` + `columns` / `cols` + `rows` + `total-frames` / `frames` | — | 精灵图切片 |
| `frame-paths` | — | 逗号分隔的逐帧图片路径 |
| `fps` | 组件默认 | 帧率 |
| `loop` | 组件默认 | 循环播放 |
| `auto-play` | 组件默认 | 自动播放（为真时构造即 `play()`） |
| `flip-horizontal` / `flip-vertical` | 组件默认 | 翻转 |

#### FrameAnimation（帧驱动器，非可视）

用于在 Rust 侧以"每帧一次"驱动自定义逻辑，常与 `Progress` / `Label` 联动：

```qml
FrameAnimation {
    running: true
    @triggered: "on_frame_tick"     # 或 @trigger
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `running` | 组件默认 | 是否运行（仅此一属性） |

- 事件：`@triggered`（别名 `@trigger`）。每帧使内部帧号 +1，派发 `Event(Triggered).with_value(frame)`；回调中用 `event.value.as_f64()` 读取帧号，再 `set_widget_attr` 驱动其它组件。

#### PropertyAnimation（属性动画，非可视）

对目标组件的几何 / 透明度属性做 `from → to` 插值：

```qml
PropertyAnimation {
    target: "progressBar"     # 目标组件的 {{binding}} / id
    property: "width"         # x / y / width / height / opacity
    from: 20
    to: 520
    duration: 2000
    easing: ease-in-out       # linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic
    loop: false
    reverse: false
    auto-start: true
    @finished: "on_pa_finished"   # 组件内部按方法名直接调用
}
```

| 属性 | 默认值 | 说明 |
|------|--------|------|
| `target` | — | 目标组件（绑定名 / 标识） |
| `property` | 组件默认 | `x` / `y` / `width` / `height` / `opacity`（`AnimatableProperty::from_str`） |
| `from` / `to` | 组件默认 | 起止值 |
| `duration` | 组件默认 | 时长（毫秒，`duration_ms`） |
| `easing` | 组件默认 | 缓动曲线（`EasingCurve::from_str`） |
| `loop` | 组件默认 | 循环 |
| `reverse` | 组件默认 | 反向 |
| `auto-start` | 组件默认 | 自动开始（为真时构造即 `start()`） |

- **重要**：`@finished` 不经过通用 `EventType` 分发（`from_str("finished")` 返回 `None`），由动画组件在到达终点时按其保存的方法名直接回调；`loop` 到终点会重置续播、不触发 finished。

---

## 9. 典型模式小结

1. **滚动长页面**：`ScrollView` 直接置于 `Window` 下并 `match_parent`，内容全放进去，滚动条统一在边缘。
2. **列表 / 表格数据**：Rust 侧 `Vec<T>` + `#[derive(FieldAccessor)]`，UI 里 `data: {{字段}}`，模板中 `$字段` / `$index`。
3. **选择器 / 单选选项**：`Vec<SelectOption>` + `#[derive(SelectOption)]`（`#[label]` / `#[value]`），`options: {{字段}}`；或内联 `Option` / `Radio` 子节点。
4. **动态改样式**：`@change` 回调里 `set_widget_attr(widget_id, "属性", 值)` 实时改外观（注意几何属性增量重绘残影）。
5. **弹窗 / 通知**：`Dialog` / `Popup` 默认 `visible: false`，回调里 `show_dialog_by_ui_name` / `show_popup_by_ui_name`；通知用 `Application::notification(...)`。
6. **动画**：属性动画用 `PropertyAnimation`（目标 + 属性 + 起止 + 缓动，`@finished` 组件内直调）；帧驱动用 `FrameAnimation` 的 `@triggered` 每帧回调 + `set_widget_attr` 联动；逐帧图片 / 精灵用 `SpriteAnimation`。示例见 `assets/animation.ui` 与 `huiyu-gui-example/src/view/animation.rs`。
7. **鼠标交互层（拖拽 / 框选 / 手势热区）**：用 `MouseArea` 叠加在 `Canvas` / 内容之上（放进 `BoxLayout` 堆叠），`@mousedown`/`@mousedrag`/`@mouseup` 收 `"x,y"` 局部坐标驱动拖拽，`@wheel` 收 `"x,y,delta"`、`@doubleclick` 复位、`@mouseenter`/`@mouseleave` 高亮。交互态（坐标 / 半径等）受 `#[view]` 字段类型限制用 thread_local 承载，绘制走 Canvas 契约。可运行示例见 `assets/ac/mouse_area.ui` 与 `huiyu-gui-example/src/view/mouse_area_demo.rs`（详见 [MouseArea](#mousearea鼠标交互覆盖层)）。

---

## 10. 打包发布

事件循环接缝按平台拆在三个 backend 成员（`huiyu-gui-platform-desktop / -android / -web`），
对外统一由门面 crate `huiyu-gui` 的 **6 个平台 feature**（`windows / linux / mac / web / android / ios`）择一开启，
打包命令也随之按平台分道。以下均以仓库根为工作目录。

### 10.0 通用前置

| 项 | 说明 |
|------|------|
| Rust 工具链 | edition 2024 → 需 **Rust ≥ 1.85** |
| release 体积档 | 工作区根已配好 `opt-level="z"` + `lto` + `codegen-units=1` + `panic="abort"` + `strip`，无需额外配置 |
| dev 性能档 | `[profile.dev]` 已开 `opt-level=2`，日常 `cargo run` 即可演示，无需 release 编译 |
| UI 资源 | `#[view]` 宏在**编译期**把 `.ui`（含 `Include` 展开）烤入二进制；Web/Android 另将字体/图片经 `include_bytes!` 内嵌（`example/src/assets.rs`），**无文件系统也能跑** |
| 发布前自检 | `cargo check --workspace`；web：`cargo check -p huiyu-gui-platform-web --target wasm32-unknown-unknown`；android：`cargo check -p huiyu-gui-platform-android --target aarch64-linux-android`（均需 EXIT=0） |

### 10.0.1 统一打包入口 huiyu-gui-build（推荐）

workspace 成员 [`huiyu-gui-build/`](huiyu-gui-build/src/main.rs)（零外部依赖的编排 CLI）+ 仓根
`.cargo/config.toml` 别名，把下述五平台流程收拢为一条命令。Android 的编排脚本与一份最小 Gradle 壳
工程模板以 `include_str!` 内嵌、Gradle Wrapper（含二进制 `gradle-wrapper.jar`）以 `include_bytes!`
**字节级内嵌进本二进制**（源文件在 `huiyu-gui-build/assets/`），故 `cargo install`
到别处也能独立运行（不再依赖仓内 scripts/ 文件、也不再需要本机安装 gradle）；各平台链路的细节事实源见 §10.1–10.3，工具只做编排、探测与拦截提示：

```text
cargo hygui <platform> [crate] [选项]

平台：windows|win · linux · mac|macos|darwin · web|wasm · android · all
crate：被打包的 Cargo package 名（可选；缺省取 workspace 根目录名，见下方要点）
选项：--release（缺省档）· --fast（release-fast：thin LTO 提速编译）· --debug · --aab（仅 android）· -h/--help
```

**快捷别名**（`.cargo/config.toml` 已入库，参数可继续追加，如 `cargo hygui-android --aab`）：
因本仓根目录名为 `huiyu-gui`（门面 crate）、而真正的示例 crate 为 `huiyu-gui-example`，
所以各快捷别名已显式附带 `huiyu-gui-example` 位置参数，保证仓内开箱即用：

| 别名 | 等价于 | 说明 |
|------|--------|------|
| `cargo hygui <platform> [crate]` | 已安装的 `cargo-hygui` 外部子命令（仓内/仓外一致，需先 `cargo install` 一次；改源码即时生效则用下方 `hygui-*` 快捷别名） | 通用入口（crate 缺省取仓根目录名） |
| `cargo hygui-win` / `hygui-linux` / `hygui-mac` | `… -- windows/linux/mac huiyu-gui-example` | 桌面档（需对应主机） |
| `cargo hygui-web` | `… -- web huiyu-gui-example` | wasm 出包 |
| `cargo hygui-android` | `… -- android huiyu-gui-example` | APK/AAB |
| `cargo hygui-init` | `… -- init huiyu-gui-example` | 只补齐工具托管生成物（build.rs / app.manifest / android 壳工程 / 签名配置），不打包 |
| `cargo hygui-all` | `… -- all huiyu-gui-example` | 本机桌面 + web + android，失败不中断、末尾汇总 |

**各档实际执行的底层命令与产物**：

| 平台档 | 工具实际链路 | 产物位置（release；--debug 时 `release`→`debug`） |
|--------|-------------|------|
| windows / linux / mac | `cargo build -p huiyu-gui-example --bin huiyu-gui-example --release`，先按主机 OS 拦截 | `target/release/huiyu-gui-example(.exe)` |
| web | 探测 `wasm-pack` → 用内嵌模板生成宿主页到 target/web/<crate>/ → `wasm-pack build huiyu-gui-example --target web --out-dir target/web/huiyu-gui-example/assets/js`（--debug 加 `--dev`） | `target/web/huiyu-gui-example/`（`index.html` + `assets/js/`：glue.js+`.wasm`），serve 根即此目录（不污染源码 crate） |
| android | 内嵌 `build_android.ps1` 落临时文件后 `powershell -File … -RepoRoot <仓根> -Crate <crate> [-Release][-Fast][-Aab]`（目标 crate 缺 `android/` 时先用内嵌模板生成壳工程（NativeActivity 子类 + SAF 回投 Activity，example 也用同一模板、不再入库）；**自动注入内嵌 Gradle Wrapper** 后走 `gradlew.bat`（钉定 gradle 8.7）而非本机 gradle；自动发现 NDK/JDK → 交叉编译 → jniLibs → gradle） | `huiyu-gui-example/android/app/build/outputs/`（apk / bundle） |

示例矩阵：

```bash
cargo hygui windows                # 本机 exe（Windows 主机）
cargo hygui mac                    # 在 Windows 上执行会被拦截并提示改到对应主机/CI（退出码 1）
cargo hygui web                    # wasm-pack → target/web/<crate>/（本仓默认 crate 取仓根名 huiyu-gui，故常需显式传 huiyu-gui-example 或用 hygui-web 别名）
cargo hygui web --debug            # wasm-pack --dev（调试档，未经 -z/lto 体积优化）
cargo hygui android                # release APK（缺 keystore.properties 时自动生成开发用签名身份并签名；本仓示例目标用 cargo hygui-android 别名或显式传 huiyu-gui-example）
cargo hygui android --debug        # debug APK（自动签名，可直接 adb install）
cargo hygui android --aab          # release AAB（Play 上架格式）
cargo hygui all                    # 一次出本机三档，失败项末尾汇总后非零退出
```

要点：

- **前置依赖**：web 档需 `cargo install wasm-pack --locked`；android 档**无需再手动设环境变量、也无需本机安装 gradle**——
  工具打包前会把内嵌的 Gradle Wrapper（钉定 8.7）注入目标 `android/`，脚本据此走 `gradlew.bat`/`./gradlew`
  （首次运行联网拉取钉定的发行包到 `~/.gradle/wrapper/dists`，之后复用缓存；`distributionUrl` 已指向国内腾讯
  镜像以适配大陆网络，海外主机可改回 `services.gradle.org`）；NDK / JDK 靠自动发现：「壳工程 `local.properties` 的
  `sdk.dir` → 缺失时回退 `ANDROID_HOME` / `ANDROID_SDK_ROOT`」**总是先定位 SDK**（不再受 NDK 是否显式指定影响），
  再由 `<sdk>/ndk/<最新版本>` 定位 NDK（`ANDROID_NDK_HOME` / `-NdkHome` 可显式覆盖）、SDK 同级目录找 `jdk`/`gradle`；
  **JDK 是版本感知选取**——候选（`HYGUI_JAVA_HOME` 显式指定 → `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio /
  JetBrains 自带 JBR → `Program Files` 下厂商 JDK 目录 → PATH 上形如 `<JAVA_HOME>\bin` 的条目）逐个探测主版本，
  取第一个 ≥17 者写入 `JAVA_HOME`，故**全局 `JAVA_HOME` 停在 JDK 8 也会被自动改用发现的 JDK 17**（AGP 8.5.2 要
  JDK 17+，老值会让 gradle 在依赖解析阶段报晦涩的“变体与 Java 8 不兼容”），一个 ≥17 都没有时保留原值并在告警里
  列出探测结果；发现的 NDK 版本会以 `-PndkVersion=<ver>` 传给 gradle，脚手架模板据此设置 AGP `ndkVersion` 完成
  `.so` strip（硬编码 `ndkVersion` 的定制壳如 example 会忽略该属性，行为不变）；
- **编译提速档 `--fast`**：release 默认档为体积优先（`opt-level=z` + fat LTO），日常联调/真机验证可用
  `--fast` 切到 `release-fast`（thin LTO + codegen-units=16），全量首编快约 40–60%，代价产物体积 +10–20%；
  对桌面与 android 生效（web 走 wasm-pack 自身档位），正式发版仍用不带 `--fast` 的默认 release；
- **产物清单**：每个平台成功后自动打印产物路径 + 体积 + 修改时间（相对仓根），便于快速定位 exe / pkg / APK；
- **自带打包文件（工具托管生成物）**：编排脚本、Gradle 壳工程模板（含 SAF 回投 Activity）、编译期输入模板
  （`build.rs` + `app.manifest`，Windows 产物的 PerMonitorV2 DPI 声明）与 Gradle Wrapper 均内嵌于
  `huiyu-gui-build`（`assets/{build_android.ps1,android-template/,rust-template/,android-wrapper/,web-template/}`）。
  因此**被打包 crate 只需保留 `Cargo.toml` + `src/`**：`cargo hygui <platform>` 开始前会自动补齐缺失的
  `build.rs`/`app.manifest`，缺 `android/` 时生成壳工程并注入 wrapper；**已存在的副本一律视为定制、不覆盖**
  （改了就不再跟随模板升级）。只用 `cargo run`/IDE 开发时，跑一次 `cargo hygui init`（仓内亦可 `cargo hygui-init`）
  把这些文件生成出来；example 的 `.gitignore` 已忽略 `/build.rs`、`/app.manifest`、`/android/`（本仓壳工程不再入库）；
  release 签名身份同样托管：`android/keystore.properties` 缺失时工具会用 keytool 生成一把**开发/测试用**密钥，
  密钥与口令**持久化在仓库外**的 `~/.huiyu-android/`（`HYGUI_KEYSTORE_DIR` 可改址，`--no-sign` 可关），
  那个 properties 只是指针对象——删掉它不会换签名身份（已实测证书指纹不变）；
  壳工程应用包名（namespace / applicationId）可由 crate `Cargo.toml` 的 `[package.metadata.hygui] android-package`
  指定（缺省 `com.huiyu.<crate 下划线名>`；example 借此保持既有的 `com.huiyu.gui.example`）；
  仅重工具链（NDK/JDK）与 gradle 发行包本身无法内嵌——前者靠自动发现、后者由 wrapper 钉定版本联网拉取；
- **退出码**：`0` 成功 / `1` 打包失败（含平台步骤失败）/ `2` 参数错误（自动附 usage）；
- `cargo hygui all` 在非 Windows 主机用 `pwsh`（PowerShell 7+）调脚本；
- iOS 暂无打包档（门面 `ios` feature 仍为空占位，方案见 §10.4）；
- 本工具为仓内开发/发布辅助（`publish = false`），不参与库发布与依赖树。
- **被打包 crate（位置参数）**：工具内无硬编码包名。位置参数 `[crate]` 指定被打包
  的 Cargo package 名（驱动 `cargo build -p`/`--bin`、`wasm-pack build`、android 的 `-Crate`与 `.so` 名）；
  缺省取 workspace 根目录名（普通工程「目录名即 crate 名」直接适用）。本仓仓根名为 `huiyu-gui`
  而示例 crate 为 `huiyu-gui-example`，故走快捷别名（已附带该位置参数）或显式传入；
- **仓根定位（运行期）**：工具不再烙死编译时绝对路径，按 `HYGUI_ROOT` 环境变量 → 从当前工作目录
  逐级上溯（有 `[crate]` 时命中首个「含 `Cargo.toml` 且其下有 `<crate>/Cargo.toml`」的 workspace 根，
  无则命中首个含 `Cargo.toml` 的祖先）→ 编译期 `CARGO_MANIFEST_DIR` 父级兜底 三级解析。
  因此在仓内任意子目录执行 `cargo hygui` 均可；`cargo install` 到别处后，在其 workspace 目录内直接跑、
  或设 `HYGUI_ROOT=<仓根>` 即可定位被打包工程（Android 脚本与壳工程模板已内嵌，无需随带仓内文件）。

#### 10.0.2 复用到其他工作区 / 工程（独立二进制）

huiyu-gui-build（bin 名 `cargo-hygui`）自包含（Android 脚本、壳工程模板、编译期输入模板（build.rs / app.manifest）、Gradle Wrapper、Web 宿主页均 `include_bytes!`/`include_str!` 编入），可单独安装后驱动**任意同构的 huiyu-gui 应用工程**。被打包 crate 只需 `Cargo.toml` + `src/`，其余由工具生成。

**安装**（本 crate `publish = false`，未上 crates.io，故**不能** `cargo install huiyu-gui-build`，只能从路径或 git）：

```bash
cargo install --path <仓根>/huiyu-gui-build          # 本机已有源码
cargo install --git https://gitee.com/nihility123/huiyu-gui.git huiyu-gui-build  # 从 git（可加 --branch）
```

安装产出唯一 bin **`cargo-hygui`**（按 cargo 外部子命令约定 `cargo-<name>` 命名，所以 `cargo hygui …` 在**任意目录**都能命中，无需别名；package 仍叫 `huiyu-gui-build`，`autobins=false` 不再生成额外同包名 bin）。默认装到 `~/.cargo/bin`（确保在 PATH）：

| 方式 | 前提与行为 |
| --- | --- |
| `cargo hygui <platform> [crate]`（**任意目录，含本仓**） | 命中 PATH 上的 `cargo-hygui.exe` 外部子命令（需先 `cargo install` 一次；改源码后需重装才生效） |
| `cargo hygui-win` / `-web` / `-android` / `-all` …（**仅本仓**） | 快捷别名 `= cargo run -p huiyu-gui-build --bin cargo-hygui -- <platform> huiyu-gui-example`，免安装、改源码即时生效 |

> ⚠ 本仓**故意不再定义 `hygui` 别名**：若同时存在 `hygui` 别名与已安装的 `cargo-hygui`，cargo 会报「别名遮蔽外部子命令」（将来变硬错误，rust-lang/cargo#10049）。仓内统一靠子命令，仓外也一样。cargo 外部子命令会把子命令名 `hygui` 作为首参传入，工具内部已自动吞掉。

**仓根定位**（三级解析，决定去哪找 `<crate>/Cargo.toml` 与写产物）：

1. **`HYGUI_ROOT=<被打包 workspace 根>`**（最可靠，可在任意目录跑）；
2. 从**当前工作目录逐级上溯**：命中首个「含 `Cargo.toml` 且其下有 `<crate>/Cargo.toml`」的目录（前提：你的工程是 workspace、目标 crate 是其成员子目录）；
3. 编译期 `CARGO_MANIFEST_DIR` 父级兜底——仅当在源码仓内当场 `cargo run`/`cargo install --path` 时有意义；对「A 机安装、B 机使用」通常指向构建机路径、不可靠，故**外部使用请依赖 1 或 2**。

**对各平台工具链的要求**（工具只负责编排、不改依赖；产物命名遵本项目约定，不满足会报错）：

| 平台 | 需装什么（宿主机器） | 对目标 crate 的结构要求 |
| --- | --- | --- |
| 桌面 win/linux/mac | 仅 `rustup` 对应 target（linux `x86_64-unknown-linux-musl`，win/mac 默认可省）；GUI 依赖主机系统库，跨系统自动拦截 | crate 提供与**包同名**的 `--bin`（`cargo build -p <pkg> --bin <pkg>`）；`build.rs` + `app.manifest`（DPI 清单）缺失时由工具自动生成，故 Cargo.toml **不要**写 `build = "build.rs"`（依赖 cargo 自动发现） |
| web | `rustup target add wasm32-unknown-unknown` + `cargo install wasm-pack`（或 `avif`/`binaryen` 依赖由 wasm-pack 自拉） | crate 为 `crate-type=["cdylib"]` + `#[wasm_bindgen(start)]` web 入口（与本仓 example 同构）；宿主页 `index.html` 每次从内嵌模板生成到 `target/web/<crate>/`（源码 crate 目录不留 web 产物） |
| android | `rustup target add aarch64-linux-android`；**NDK r27c**（含 clang）、**JDK 17+**、Android SDK（build-tools 34 / platform android-34；本仓实测位于 `android_tools/`）。自动发现顺序：SDK 目录一律先取 `local.properties` 的 `sdk.dir`、缺失时回退 `ANDROID_HOME`/`ANDROID_SDK_ROOT`，NDK 由 `<sdk>/ndk/<最新>` 定位（`ANDROID_NDK_HOME`/`-NdkHome` 显式指定优先；版本以 `-PndkVersion` 传给 gradle 供模板 strip）、SDK 同级目录找 `jdk`/`gradle`；JDK **按版本感知挑选**：`HYGUI_JAVA_HOME` → `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio / JetBrains JBR → 厂商 JDK 安装目录 → PATH 上 `<JAVA_HOME>\bin` 形状，取第一个 ≥17（仅有 JDK 8 的 `JAVA_HOME` 会被自动改用） | crate 开 `cdylib`（android-activity native-activity），`.so` 名=lib 名=crate 名 `-`→`_`；`<crate>/android/` 缺失则自动生成完整壳工程（NativeActivity 子类 `HuiyuActivity`，**带 dex 以承载 SAF 文件选择**，类 FQN 因 JNI 符号被 platform-android 硬编码而固定为 `com.huiyu.gui.example.HuiyuActivity`；`ndkVersion` 走 `hasProperty` 条件行）+ 注入 wrapper；包名可经 `[package.metadata.hygui] android-package` 指定；release 缺 `keystore.properties` 时工具自动生成开发用签名身份（密钥持久化在 `~/.huiyu-android/`，`--no-sign` 可关） |

**Gradle / JDK 版本要点**（已实测）：

- **Gradle 无需预装**：内嵌 Gradle Wrapper 已钉定 **8.7**，首次跑自动下载到 `~/.gradle/wrapper/dists`（`distributionUrl` 默认**国内腾讯镜像** `mirrors.cloud.tencent.com/gradle/gradle-8.7-bin.zip`；海外可改回 `services.gradle.org`）。
- **AGP 8.5.2 需 JDK 17+**（本仓按 17）：脚本会**逐个候选探测 Java 主版本**并取第一个 ≥17 覆盖 `JAVA_HOME`，因此
  全局 `JAVA_HOME` 停在 JDK 8 也不再报“变体与 Java 8 不兼容”（实测：导出 `ANDROID_NDK_HOME` + `JAVA_HOME=D:\soft\java8`
  仍自动改用发现的 JDK 17 并 `BUILD SUCCESSFUL`）；本机一个 ≥17 的 JDK 都没有时才会保留原值并告警列出探测到的候选，
  此时用 `HYGUI_JAVA_HOME=<JDK 17+ 目录>` 显式指定即可。

**最小复用示例**（假设你的 workspace：`~/code/myws/` 含成员 `my_app`，目录名=crate 名）：

```bash
cargo install --git https://gitee.com/nihility123/huiyu-gui.git huiyu-gui-build
cd ~/code/myws
cargo hygui init my_app                       # （可选）先生成 build.rs/app.manifest/android 壳，后续纯 cargo run 也带 DPI 声明
cargo hygui web my_app                        # 出 target/web/my_app/（index.html + assets/js，不污染源码目录）
cargo hygui android my_app --debug            # 出 debug APK（缺 android/ 自动生成壳 + 注入 wrapper）
# 不在该 workspace 目录内时，显式指定仓根：
HYGUI_ROOT=~/code/myws cargo hygui android my_app --debug
```

**局限**：与本项目强同构（bin 名=crate 名、lib/JS/`.so` 命名固定、目标 crate 名为 workspace 成员子目录、建 ASCII）；结构不同需改工具或手敲底层命令。仅支持 win/linux/mac 桌面（按 host 拦截）+ web + android；iOS 暂无档。

### 10.1 桌面（Windows / Linux / macOS）

```bash
# Windows（MSVC）
cargo build --release -p huiyu-gui-example --bin huiyu-gui-example
# 产物：target\release\huiyu-gui-example.exe（单文件，可直接分发）

# Linux / macOS：在目标平台上构建（GUI 依赖 X11/Cocoa 系统库，不建议跨系统交叉）
cargo build --release -p huiyu-gui-example --bin huiyu-gui-example
# 产物：target/release/huiyu-gui-example
```

要点：

- **Windows 无控制台黑窗**：`main.rs` 已声明 `#![cfg_attr(windows, windows_subsystem = "windows")]`；
  日志写 stdout，重定向可捕获（`huiyu-gui-example.exe *> app.log`）。
- **高分屏字体清晰度**：`build.rs` 自动将 `app.manifest`（Per-Monitor V2 DPI 感知）嵌入
  windows-msvc 产物，无需手动携带 manifest。两份文件**不入库**，由 `huiyu-gui-build` 托管生成（事实源
  `huiyu-gui-build/assets/rust-template/`）：跑 `cargo hygui windows` 会自动补齐，纯 IDE/`cargo run` 开发则先跑一次
  `cargo hygui init`（未生成时仅表现为产物无 DPI 声明，编译不报错）。
- **运行时外部资源**：若应用 `.ui` 引用了 `assets/` 下的图片/视频等运行期资源（非字体），
  分发时需按相对路径携带对应目录（Web/Android 已内嵌则无需）。
- Linux/macOS 产物为裸二进制；如需 `.deb`/`.rpm`/`.app` 等格式，建议引入
  [`cargo-bundle`](https://github.com/burtonageo/cargo-bundle) 或 [`cargo-generate-tarball`](https://github.com/Aarond5/cargo-generate-tarball) 等外部工具包装（本仓库未内置）。

### 10.2 Web（WASM）

```bash
# 前置（一次性）
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

# 构建（发布用默认 release；调试加 --dev）—— 日常直接走 cargo hygui web
wasm-pack build huiyu-gui-example --target web --out-dir target/web/huiyu-gui-example/assets/js
# 产物：target/web/huiyu-gui-example/assets/js/（.wasm + JS 绑定）；宿主页 target/web/huiyu-gui-example/index.html 由工具每次从内嵌模板生成
```

部署与验证：

1. 宿主页 `target/web/huiyu-gui-example/index.html`（每次构建由工具从 `huiyu-gui-build` 内嵌的 `assets/web-template/` 生成；它引用 `./assets/js/huiyu_gui_example.js`，
   并内置了 panic/异常回显诊断）；页面无需手写 `<canvas>`，winit 以 `with_append(true)` 自动挂载。
2. **必须经 HTTP(S) 访问**（浏览器禁止 `file://` 加载 wasm），任意静态服务器即可：
   ```bash
   npx --yes http-server target/web/huiyu-gui-example -p 8080 -c-1   # 根 = target/web/<crate>
   # 访问 http://localhost:8080/
   ```
3. 独立发布时把整个 `target/web/<crate>/` 目录（`index.html` + `assets/js/`）打包即可，保持 index.html 与 assets/js 的相对位置；
   字体/图片已编译进 `.wasm`（无需额外资源目录）；全站为纯静态资源，可直接丢任意 CDN / Nginx / GitHub Pages。
4. 画布默认全屏（`index.html` 中 CSS `position:fixed + 100vw/100vh`；Rust 侧故意不设
   `with_inner_size`，否则内联 px 尺寸会覆盖 CSS），改宿主页时保留该约定。
5. `example/Cargo.toml` 已配 `wasm-pack.profile.release.wasm-opt = false`（自带旧版 wasm-opt
   不识别现代 rustc 的 bulk-memory 输出），勿删该配置否则 release 构建失败。

### 10.3 Android

入口为 `example/src/android.rs` 的 `android_main`（android-activity **native-activity** 模式），
产物是 `.so` 动态库；Gradle 壳工程**不在仓内**——由 `huiyu-gui-build` 的内嵌模板（`assets/android-template/`）
在 `cargo hygui android` / `cargo hygui init` 时生成到 `huiyu-gui-example/android/`（settings/build.gradle +
带 SAF 回投 Activity 的 Manifest + Wrapper，已实测可出 APK）。下述为手敲底层路径的参考（先跑一次
`cargo hygui init` 把壳工程生成出来）；日常统一走 `cargo hygui android`
（见 §10.0.1），它会自动注入内嵌的 Gradle Wrapper（钉定 8.7）并走 `gradlew`，因此不依赖本机安装的 gradle：

```bash
# 前置（一次性）
rustup target add aarch64-linux-android
# 需要：Android NDK（r27c 实测可用）、JDK 17、Gradle 8.7、Android SDK
#（build-tools;34.0.0 + platforms;android-34，sdkmanager --install 即可，license 全 y）

# 1) 交叉编译 .so（链接器配置见仓根 .cargo/config.toml：rust-lld + NDK sysroot -L 搜索路径）
cargo build --target aarch64-linux-android --release -p huiyu-gui-example

# 2) 拷入壳工程 jniLibs
mkdir -p huiyu-gui-example/android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libhuiyu_gui_example.so \
   huiyu-gui-example/android/app/src/main/jniLibs/arm64-v8a/

# 3) 打 APK（debug 自动签名，可直接 adb install；JAVA_HOME 指 JDK17，
#    local.properties 写 sdk.dir 指向 SDK 目录，或设 ANDROID_HOME / ANDROID_SDK_ROOT）
cd huiyu-gui-example/android
# 若无 wrapper则需本机 gradle；cargo hygui android 会自动注入钉定版本的 gradlew.bat，优先用它：
gradle assembleDebug --no-daemon
# 产物：app/build/outputs/apk/debug/app-debug.apk（约 26MB，含 NDK strip）
```

壳工程清单关键点：`app/src/main/AndroidManifest.xml` 的 activity 为 **NativeActivity 子类**
`com.huiyu.gui.example.HuiyuActivity`（不再声明 `hasCode="false"`：需 dex 装载该 Activity 以承载
SAF 文件选择回投；`meta-data` 的 `android.app.lib_name` = crate 名下划线形式 `huiyu_gui_example`）。
该类的包名与类名是**固定字面量**——`huiyu-gui-platform-android` 导出的 JNI 符号
`Java_com_huiyu_gui_example_HuiyuActivity_nDeliver` 由它派生，与 gradle 的 namespace/applicationId 无关。
`app/build.gradle` 声明 `abiFilters 'arm64-v8a'` 与 `compileOptions` 1.8；`ndkVersion`（供 AGP 对 jniLibs 的
Rust `.so` 做 strip）不硬编码版本，而是 `if (project.hasProperty('ndkVersion')) ndkVersion = project.ndkVersion`，
由 `cargo hygui android` 传入实测发现的 NDK 版本（`-PndkVersion`）；老壳若硬编码 `ndkVersion` 会忽略该属性。

也可以不碰壳工程先验证链接：`cargo install cargo-ndk` 后
`cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release -p huiyu-gui-example`，
它会自动用 NDK clang 链接并直出 jniLibs（与上面 config.toml 的 rust-lld 方案二选一，
同时生效时 config.toml 的 linker 优先）。

要点：

- 资源与桌面/Web 同理：`.ui` 编译期内嵌，字体/图片由 `assets.rs` 的 `include_bytes!` 注入，
  APK 无需附带 `assets/` 目录。
- 多 ABI：对每个目标（如 `armv7-linux-androideabi`、`x86_64-linux-android`）重复上述编译，
  把 `.so` 放到对应 `jniLibs/<abi>/` 子目录并在 `abiFilters` 中追加。
- release 签名由工具**托管**：`cargo hygui android`（非 `--debug`）打包前检查 `<crate>/android/keystore.properties`，
  缺失就用 keytool 生成一把**开发/测试用**身份，密钥与口令**持久化在仓库外**的用户目录（默认
  `~/.huiyu-android/huiyu-release.jks` + `huiyu-release.properties` 存口令，`HYGUI_KEYSTORE_DIR` 可改址）；
  `keystore.properties` 只是四键指针（`storeFile` / `storePassword` / `keyAlias` / `keyPassword`），删掉后下次构建
  原地重建且**签名身份不变**（实测两次证书 SHA-256 一致，且不会重复调 keytool）。已存在则视为人工配置、原样尊重；
  `--no-sign` 跳过托管（出 `app-release-unsigned.apk`）；测试装机也可始终用 `--debug`（SDK debug keystore 自动签）。
  校验：`build-tools\34.0.0\apksigner verify --print-certs <apk>`（minSdk 24 只要求 v2，v1=false 无碍）。
- 手工写签名配置时两个坑（工具的生成器已按此实现）：`storeFile` 要写**绝对路径**——模板里
  `file(keystoreProps.getProperty('storeFile'))` 对相对路径是按 `app/` 工程目录解析、不是 `android/`；
  且 PKCS12 **不支持独立 key 口令**（keytool 会警告“正在忽略 -keypass”），`keyPassword` 必须与 `storePassword` 同值，
  否则签名任务取不回密钥。
- **正式发布前请换自有密钥**（工具生成的是开发用身份，口令由时间/进程号/线程号经哈希扩散得出）：删掉 `~/.huiyu-android/`
  与 `<crate>/android/keystore.properties`，用自有 keystore 重写该文件（口令没有真正入库，但也不该共享）。换密钥后
  旧包无法升级安装，需先 `adb uninstall <package>`。
- `android/`（壳工程）与 `build.rs` / `app.manifest` 均为工具生成物、已被 example 的 `.gitignore` 忽略，因此
  **`git clean -xdf` 会把它们连 `local.properties` / `keystore.properties` 一起删掉**：重跑 `cargo hygui init`（或直接打包）
  可恢复壳工程与签名配置（身份不变），唯独 **`local.properties` 的 `sdk.dir` 需自补**（或设 `ANDROID_HOME` /
  `ANDROID_SDK_ROOT` 让脚本自动发现）。
- 本仓库已在 Windows 上实测跑通「无 NDK PATH 环境下 rust-lld + sysroot 链接 → APK 构建签名」
  全链路；真机运行表现未验证（无 arm64 设备），安装后如黑屏先查 `adb logcat` 中
  `huiyu_gui_example` 的 panic 输出。

### 10.4 iOS

当前 `ios` feature 为空占位（门面 `Cargo.toml` 里 `ios = []`，无 backend 成员），
**尚不可打包发布**。本节给出完整的接入方案与发布步骤；因 iOS 链接/签名必须依赖
macOS + Xcode，A 部分的编译预检可在 Windows 完成，B 部分未在本仓库实测（如实标注）。

**A. 代码集成（新增平台成员，与 -desktop/-android/-web 同构）**

1. 新建 workspace 成员 `huiyu-gui-platform-ios`，目录结构对齐 `-android`：
   `lib.rs`（事件循环入口）、`handler.rs`（窗口构建与事件转换）、`executor.rs`（tokio
   current-thread 运行时，从 android/desktop 成员复制即可，iOS 非受限 async 环境）；
   `[lib] crate-type = ["staticlib", "rlib"]`，内部按 `cfg(target_os = "ios")` 短路成空壳，
   host 构建互不干扰。
2. 门面接线：`huiyu-gui/Cargo.toml` 加 `huiyu-gui-platform-ios = { workspace = true, optional = true }`
   并把 `ios = []` 改为 `ios = ["dep:huiyu-gui-platform-ios"]`（不开 sys-*，与 web/android 对齐）；
   workspace `[dependencies]` 表与 `members` 同步登记。
3. 事件循环：winit 0.30 自带 iOS（UIKit）后端，但 iOS 真正的进程入口是
   `UIApplicationMain`，没有 `main()`：用 objc2 实现 AppDelegate，在
   `didFinishLaunchingWithOptions` 里创建 `EventLoop` 并进入 `run_app`；触摸事件映射到
   现有 Pointer* 事件链（参考 android 成员 handler.rs 的事件分发骨架）。
4. 渲染 surface（**核心难点**）：softbuffer 0.4.8 不支持 iOS——其 cg 后端只匹配
   `RawWindowHandle::MacOS`，iOS handle 落 `Unsupported`（已核实其源码
   `backends/cg.rs`）。需把 `TinySkiaRender` 的像素提交层换为：
   - 首选：`CAMetalLayer`（CamdenKit 或 objc2-metal），每帧把 tiny-skia 位图 memcpy 进
     drawable texture 后 present（与 android 成员用 ANativeWindow 同位替代）；
   - 起步备选：`CALayer.contents` 直接挂 CGImage（实现简单但每帧全量拷贝，仅验证用）。
5. example 入口 `src/ios.rs`：复用 `crate::configure(app)` 装配；导出 `#[no_mangle]
   pub extern "C" fn huiyu_ios_main()` 供 ObjC 侧 AppDelegate 调用（与 web/android 入口同模式）。
6. Windows 上可做的验证（无需 Xcode）：
   ```bash
   rustup target add aarch64-apple-ios
   cargo check --target aarch64-apple-ios -p huiyu-gui-platform-ios -p huiyu-gui-example
   ```
   check 不链接系统框架故可通过；真正的链接必须在 Mac 上进行。

**B. 打包发布步骤（在 macOS / CI 上执行，未实测）**

前置：macOS + Xcode 15+；`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`；
Apple Developer 账号（免费个人账号可真机跑，上架发布需付费 $99/年）。

```bash
# 1) 编出静态库（含 A 部分集成完成后的 example）
cargo build --release -p huiyu-gui-example --target aarch64-apple-ios
# 产物：target/aarch64-apple-ios/release/libhuiyu_gui_example.a

# 2) 生成 Xcode 壳工程（二选一）
#    a. cargo install cargo-ios → cargo ios init com.huiyu.gui demo-ios
#       （自动管理 rust/ios 集成依赖，cargo ios build 一步出包）
#    b. xcodegen：手写 yml，声明壳工程：链接第 1 步的 .a + UIKit/Metal framework，
#       并在 ObjC AppDelegate 中调 huiyu_ios_main()

# 3) 真机/模拟器调试：Xcode GUI 打开壳工程选 Signing Team 直接 Run

# 4) 归档上传（App Store / TestFlight）
xcodebuild archive -scheme HuiyuExample -archivePath build/Huiyu.xcarchive
xcodebuild -exportArchive -archivePath build/Huiyu.xcarchive \
  -exportOptionsPlist ExportOptions.plist -exportPath build/   # App Store Connect API Key 签名
xcrun altool --upload-app -f build/Huiyu.ipa -t ios \
  --apiKey <KEY_ID> --apiIssuer <ISSUER_ID>                    # 或 Xcode Organizer 直传
```

要点：

- `.ui`/字体/图片资源仍编译期内嵌（`assets.rs` 的 `include_bytes!`），壳工程无需附带资源目录；
  但 iOS 不能动态加载 Rust 代码，务必走 staticlib（区别于 Android 的 `.so`）。
- 模拟器目标为 `aarch64-apple-ios-sim`（Apple Silicon）；上 App Store 需去掉模拟器目标产物。
- Info.plist 声明 `UISupportedInterfaceOrientations`；Bundle Identifier 必须与开发者账号
  App ID 一致，否则签名失败。
- 剪贴板/文件选择等 sys-* 能力在 iOS 无一档接入（与 web/android 同口径），后续如需
  再单独扩展 objc2 实现。

### 10.5 库发布（crates.io）

对外发布以门面 crate `huiyu-gui` 为唯一入口，全部 11 个 members 版本同源
（`[workspace.package] version = "0.1.0"`，升版只改这一处）：

```bash
# 预检（不真发）：验证各 member 打包内容、依赖版本与 README/LICENSE 齐备
cargo publish --workspace --dry-run

# 正式按依赖拓扑序发布（common → … → core → platform-* → huiyu-gui）
cargo publish --workspace
```

使用方按平台择一 feature（与默认桌面行为对齐）：

```toml
# 桌面（默认即 windows+linux+mac 全开，可直接用默认 feature）
huiyu-gui = "0.1"

# Web / Android：关默认后只开对应平台
default-features = false
huiyu-gui = { version = "0.1", features = ["web"] }      # 或 ["android"]
```

> 注意：`web`/`android`/`ios` 不开 sys-filedialog/sys-clipboard/sys-audio/hot-reload
> 等系统能力（受限平台无对应后端）；发布前建议跑一遍 §10.0 的三端发布前自检。

---

## 11. Roadmap

完整路线图（含每项验收标准与当前进展）唯一维护在 **[huiyu-gui/roadmap/Roadmap.md](huiyu-gui/roadmap/Roadmap.md)**，
已完成基线与已关闭里程碑归档于 **[RoadmapFinished.md](huiyu-gui/roadmap/RoadmapFinished.md)**；里程碑概览：

- **M1–M4（P0–P2）**：iOS 集成、触摸事件接通、平台能力补齐、组件体验与主题、渲染与文本、工程质量
  —— 已全部处理完毕，归档于 RoadmapFinished「已完成基线」表
- **M5 · 生态**：已关闭——文档站点与 Chart 三轮扩充（19 种）完成；设计器升格为 M9，图表扩充转常设入口
- **M6 · 平台扩展（P2）**：iOS 真机可交付；Android 真嵌 WebView（JNI 直嵌方案实现已交付，待编译验证与真机验收）
- **M7 · Html/WebView 完善**：已关闭（仅 Android 真嵌项移入 M6）
- **M8 · Scene3D（P2，进行中）**：两档能力已交付；剩余阴影/IBL/拾取/实体动画/多窗口等
- **M9 · DSL 可视化设计器（P2）**：`.ui` 所见即所得编辑器——反解与元数据基座、编辑器核心、
  无损往返与代码生成、工程化接入四大域 14 子项

**文档站点（M5）**：基于 mdBook，配置 [`site/book.toml`](site/book.toml)，章节索引
[`huiyu-gui/documents/SUMMARY.md`](huiyu-gui/documents/SUMMARY.md)（documents/ 仍是唯一事实源，站点仅渲染聚合）：

```powershell
cargo install mdbook --locked   # 一次性安装
mdbook serve site               # 本地预览 http://localhost:3000，内置全文检索
mdbook build site               # 静态产物 site/_build/，可托管任意静态服务器
```

已完成基线：桌面 / Web / Android 三端实测跑通、50+ DSL 组件、平台后端成员拆分、
三端统一入口宏 `app_main!`（§3.1）。

---

## 12. 相关资源

- 分组件文档目录：`huiyu-gui/documents/`（组件索引见本文 [§2 组件总索引](#2-组件总索引)；可检索站点见 [§11](#11-roadmap)）
- 内置示例：`assets/zoo.ui`、`assets/animation.ui`、`assets/login.ui`、`assets/course_list.ui` 等
- 示例工程：`huiyu-gui-example/src/view/`
- 权威源码：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`create_widget`）、`huiyu-gui-core/src/event/event.rs`（`EventType`）
