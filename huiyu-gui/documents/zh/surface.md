# Surface 曲面

## 概述

曲面（Surface）仿 Android `SurfaceView` 设计：在视图层级中嵌入一块**独立的绘制曲面**，拥有自己的绘制缓冲与生命周期状态机，适合承载需要高频 / 自定义绘制的区域（实时曲线、动画帧、类视频画面等），与相邻普通组件的绘制彼此隔离。

它实现了 `Widget` trait，可通过 `.ui` 文件的 `Surface` 标签声明。

与 [Canvas 画布](canvas.md) 的区别在于：

- **Canvas** 是「命令录制型」画布，调用 `draw_*` 即入队，`render` 时直接输出；
- **Surface** 采用 Android SurfaceView 的**双缓冲 + lock/post** 模型：绘制命令写入「后备缓冲」，调用 `unlock_canvas_and_post()` 提交后才交换到「前台缓冲」并标脏重绘，从而避免半帧撕裂；并显式管理 `created / changed / destroyed` 生命周期，**销毁后不再输出任何内容**（连背景与边框也不绘制）。

## 与 Android SurfaceView 的差异

Huiyu GUI 的 `Surface` **只仿了 Android `SurfaceView` 的 API 语义**（三态生命周期 + `lockCanvas` / `unlockCanvasAndPost`），**并未仿它的硬件模型**：换的是**命令列表**而不是**像素缓冲**，帧仍走同一条 `Render` 与整幅上屏。九维对照如下（源码锚点：`huiyu-gui-core/src/component/widget/surface.rs`）：

| 维度 | Android `SurfaceView` | Huiyu GUI `Surface` | 差异 |
|------|----------------------|--------------------|------|
| 合成方式 | SurfaceFlinger **独立硬件层**，App 窗口与该 Surface 由系统合成器分别合成 | 与相邻组件同走**同一个 `Render`**、同一次整幅上屏（`render()` 里 `push_clip` + `draw_shape` 逐条压回 UI 通道） | ⚠ UI 一动帧仍被牵连重画 |
| 缓冲类型 | `BufferQueue`（**像素**缓冲，生产者/消费者模型） | `Vec<Shape>`（**命令**双缓冲，仅「提交原子性」语义与 Android 等价） | 完全不同：Android 交的是位图，本框架交的是绘制命令 |
| 线程模型 | `SurfaceHolder#lockCanvas` 可跨线程调用，绘制不占 UI 主线程 | `lock_canvas(&mut self)` 借用语义即独占，只能宿主线程持有 | 无跨线程绘制能力，后台线程需自行回投 |
| Z-order | `setZOrderOnTop(true)` 真正把 Surface 层置顶（穿透普通 View） | `z-order-on-top` 仅是**合成提示**，实际叠放由 `.ui` 声明顺序决定 | 当前实现下该字段**不生效** |
| 生命周期触发方 | 系统触发（Activity 切换 / View 挂载 / Window 状态变化） | 应用手动 `create()` / `destroy()`；`set_size` 尺寸变化时自动 `notify_changed()` | 无系统级自动回调，需应用自驱动 |
| 尺寸变化行为 | 系统重建 BufferQueue，旧帧丢弃 | `notify_changed()` 仅 `changed_count += 1` + 标脏，**不清空 `front_buffer`** | 已提交内容按新尺寸需应用自己重画一帧 |
| 帧节拍 | 系统 vsync 驱动 SurfaceFlinger 提交，与 App 主循环解耦 | 提交后走 `request_redraw_dirty`，跟 UI 主循环节拍 | 帧率被 UI 循环绑死，UI 卡则视频卡 |
| 透明度 | `PixelFormat.TRANSLUCENT`（独立 surface alpha，可与窗口背景混合） | 通过 `background-color` 的 alpha 通道 + `Shape::Image` 的预乘 alpha | 无独立 surface alpha，混合发生在 UI 光栅阶段 |
| 句柄模型 | `SurfaceView` + `SurfaceHolder` + `Surface` 三层解耦，`lockCanvas` 从 holder 拿 | 直接在 `&mut Surface` 上 `lock_canvas`，无 holder 层 | API 表面看相似，语义层次不同 |

### 三条易踩点

1. **「双缓冲」名字撞车**：Android 是**像素双缓冲**（生产者/消费者线程交替访问 framebuffer），这里是**命令双缓冲**（`Vec<Shape>` 前后景互换）。两者都能避免半帧撕裂，但只有前者能做到「UI 一动不牵连视频帧」——本框架该能力落在 `PresentSurface::stream_hub`（[ReadMe §3.5](../../../ReadMe.md#35-分端渲染路径总览光栅--呈现层)），**不在** `Surface` 组件的缓冲模型里 —— 但 `Surface` 可以用 `stream: "true"` 把这条通道挂到自己身上，详见 [GPU 流层通道](#gpu-流层通道高频帧旁路)。
2. **`z-order-on-top` 当前不生效**：它是为将来接入独立合成层保留的字段。目前让某块内容「盖在其他组件之上」的唯一做法，是把该组件在 `.ui` 里**声明在末尾**（单渲染通道下 z 序 = 声明序）。
3. **`notify_changed()` 不清空 `front_buffer`**：Android 尺寸变会重建 buffer、旧帧自然丢弃；本框架只标脏，`render` 仍会把旧一帧按新尺寸画出来（可能溢出或留白）。resize 后**必须应用自己 `lock → draw → post` 一帧**，参见 [Canvas · 重绘与刷新范式](canvas.md#重绘与刷新范式)。

### 选型指引

| 需求 | 推荐通路 |
|------|---------|
| 中低频自绘 + 需要子区脏矩形 / 事件节流 / 静态层+叠加层 | `Canvas`（`damage_rects` / `event-throttle` / `truncate_shapes`） |
| 高频帧（30~60fps 视频 / 摄像头）与 UI 同层可接受 | `Surface` 组件（当前 Camera 预览即用此路） |
| 高频帧需要**绕过 UI 光栅通道**、UI 一动视频不牵连 | `PresentSurface::stream_hub`（M105 流层，**仅 `GpuPresent` 实装**；见 [ReadMe §3.5](../../../ReadMe.md#35-分端渲染路径总览光栅--呈现层)） |
| 一次性静态位图（报告出图、缩略图，不进组件树） | 离屏 API `huiyu_gui::render_offscreen`（见门面 crate） |

## 应用场景与选型边界

### 仓内已实际接线的场景

| # | 场景 | 接线位置 | 驱动节拍 | 说明 |
|---|------|---------|---------|------|
| 1 | **摄像头实时预览上屏** | `Camera::bind_surface` + `Camera::tick_paint_all`（`huiyu-gui-core/src/component/widget/camera.rs`） | `LoadingTick` 33ms | 采集线程产 RGBA 帧 → 主线程把 `Shape::Image` 提交到 `Surface` 双缓冲；DSL 侧 `Surface { id: cam_surface … }` 声明在 `assets/ui/ac/camera.ui`。**这是仓内唯一由框架自动驱动的场景** |
| 2 | **示例页自绘演示**（波形曲线、网格散点） | `all_components.rs::AcSurface` + `assets/ui/ac/surface.ui` | 切页时提交一次（R-2 复原） | 演示 `lock_canvas → draw_* → unlock_canvas_and_post` 三段式；宿主 `on_update` 里调 `paint_all()` |

### 文档语义上鼓励的场景

模块注释（`surface.rs` 顶部）把 `Surface` 定位为「高频 / 自定义绘制区域」，与相邻普通组件的绘制彼此隔离：

1. **实时曲线**（ECG、示波器、股票 K 线）——每次采样点变化整帧重画，帧内不需子区脏矩形。
2. **动画帧承载**（逐帧位图 / 精灵图 / 类视频画面）——`Shape::Image` 逐帧替换，不需每帧重排 shape 列表。
3. **一次性绘制的静态图**（首屏热力图、报表封面）——`create → lock → 绘制 → post → destroy` 单向生命周期。
4. **需要「提交原子性」避免半帧撕裂**的自绘区——Canvas 是命令入队即出，Surface 是 `post` 才换前台。

### Surface vs Canvas 选型边界

两者同属「自绘件」、共用同一套重绘契约，但适用面不同：

| 需求 | 选哪个 | 原因 |
|------|--------|------|
| 鼠标交互密集（拖拽 / 悬停节流） | **Canvas** | 有 `damage_rects` / `event-throttle` / `shape_count` / `truncate_shapes` 静态层+叠加层原语 |
| 高频帧整帧替换、无子区脏矩形 | **Surface** | 双缓冲提交语义、letterbox 无残影（`render` 先铺背景再裁前台） |
| 单帧内多次 `draw_*`、只关心最终结果 | **Surface** | 未 `post` 的后备内容不会出现在前台，避免中间态闪烁 |
| 跨多次调用累积绘制（增量绘制路径） | **Canvas** | `lock_canvas()` 会**清空后备缓冲**，Surface 只有一帧窗口 |
| 擦除内容但保留曲面 | **Canvas**（`clear_shapes`）或 Surface（`clear_and_post()`） | Surface 的 `clear_and_post` 提交空帧 |
| 销毁后不输出任何内容（连背景/边框都不画） | **Surface** | `destroy()` 后 `render` 直接 `return`；Canvas 无对应态 |

### 不适用的场景（重要边界）

- ❌ **「独立硬件层视频，UI 一动不牵连」**——`Surface` 自身换的是 `Vec<Shape>` 命令列表，帧仍走同一条 `Render` 与整幅上屏，与 Canvas 同管线。**正解**是 `PresentSurface::stream_hub`（M105 流层，目前仅 `GpuPresent` 实装）；`Camera` / `Video` 已接线（M105·A3 已归档），可经 `stream: "true"` 交帧旁路，见 [GPU 流层通道](#gpu-流层通道高频帧旁路)。
- ❌ **需要真实置顶的浮层**——`z-order-on-top` 只是合成提示，实际叠放顺序由 `.ui` 声明顺序决定。
- ❌ **非宿主线程绘制**——`lock_canvas(&mut self)` 借用语义即独占，跨线程需自行加锁并回投主线程（当前无该用法）。
- ❌ **高频鼠标交互 + 事件节流**——`Surface` 有事件白名单（`catalog.rs:332`），但未实装 `event-throttle`，高频鼠标事件会直接透传触发重绘；该场景需回到 `Canvas`。
- ❌ **需要局部擦除 / 子区脏矩形优化**——`Surface` 无 `damage_rects`，每次 `post` 都整体重画；内容大、只变少部分的场景不适合。

### 典型接线模板（宿主视图 `on_update`）

```rust
// 场景 A：切页首绘（对应 ac/surface.ui 的 AcSurface）
// resize 与 any_surface_blank 两个只读探测兼容“快速连点提前消耗 dirty”场景
if (self.surface_dirty || surface_resize || global_api::any_surface_blank()) && AcSurface::paint_all() {
    self.surface_dirty = false;
}

// 场景 B：外部数据源驱动（对应 Camera 的 tick_paint_all）
// 由 LoadingTick 或后台线程推帧序号变化触发；只命中目标曲面、不登记全量渲染
global_api::update_all_surfaces(|surface| {
    if surface.id == "my_surface" { paint_frame(surface); }
});

// 场景 C：低频局部刷新（一次命中、无自动重绘）
// 适用于报表、首屏静态图：`update_all_surfaces` 中按 id 命中，命中后才标脏
global_api::update_all_surfaces(|surface| {
    if surface.id != "report_cover" { return; }
    if !surface.lock_canvas() { return; }
    // ... 绘制 ...
    surface.unlock_canvas_and_post();
});
```

> 完整模板参考：`huiyu-gui-example/src/view/all_components.rs::AcSurface`（切页首绘）、`huiyu-gui-core/src/component/widget/camera.rs::tick_paint_all`（逐帧驱动）。

## 代码演示

### 在 UI 中声明曲面

```qml
Surface {
    id: my_surface
    width: 460px
    height: 160px
    background-color: #101418
    border-color: #409EFF
    border-width: 1px
    border-radius: 8px
    z-order-on-top: false
}
```

### 提交一帧（lock → 绘制 → unlockAndPost）

通过 `global_api::update_all_surfaces` 遍历全部曲面，按其 `id` 分发绘制逻辑。绘制命令只在锁定期间写入后备缓冲，`post` 后才提交到前台。

```rust
use huiyu_gui_core::component::widget::surface::Surface;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::common::global_api;

fn paint_wave(surface: &mut Surface) {
    // 曲面无效时先重建（对应 surfaceCreated）
    if !surface.is_valid() {
        surface.create();
    }
    // 锁定后备缓冲开始绘制；曲面非 Created 态时返回 false
    if !surface.lock_canvas() {
        return;
    }
    let (x, y, w, h) = (surface.x, surface.y, surface.width, surface.height);
    surface.draw_text((x + 14.0) as i32, (y + 22.0) as i32,
        "波形曲线".to_string(), 13.0, Color::rgb(255, 255, 255));

    let mid = y + h * 0.6;
    let amp = (h * 0.28).max(1.0);
    let steps = 60usize;
    let left = x + 16.0;
    let right = x + w - 16.0;
    let blue = Color::rgb(64, 158, 255);
    let mut prev = (left as i32, mid as i32);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let px = left + (right - left) * t;
        let py = mid + (t * std::f32::consts::PI * 4.0).sin() * amp;
        surface.draw_line(prev.0, prev.1, px as i32, py as i32, blue, 2.0);
        prev = (px as i32, py as i32);
    }
    // 提交：后备缓冲交换到前台并标脏重绘（对应 unlockCanvasAndPost）
    surface.unlock_canvas_and_post();
}
```

宿主视图通常在 `on_update` 中按需提交一帧，与 Canvas 的逐帧驱动方式一致。

## 重绘与刷新范式（与 Canvas 共用契约）

Surface 与 [Canvas 画布](canvas.md) 是**同一套自绘组件重绘契约**——框架都不替应用重绘内容，「何时重画、走哪条路径、resize 后如何复原」全部写在宿主视图的 `on_update` 里。完整范式清单见 [Canvas · 重绘与刷新范式](canvas.md#重绘与刷新范式)，此处仅列出两者共用部分与 Surface 的差异。

**共用的范式**（语义与 Canvas 完全一致）：

- **渲染触发总纲**：`on_update` 是唯一重绘入口；`handle_window_resize`（最大化/拖拽）整树重建后经 `on_dirty_update` 补调 `on_update`。
- **Resize 重绘（消除白屏）**：resize 会整树重建、清空 Surface 内容，`on_update` 必须识别出"刚发生 resize"再重新 `lock→绘制→post` 一帧。同样分 **R-1 画布尺寸检测**（自适应 `match_parent`）与 **R-2 窗口尺寸检测**（固定尺寸，用 `global_api::get_current_view_size()` 比对窗口逻辑尺寸）——参照 `all_components` 的 `AcSurface`（固定尺寸曲面即靠 R-2 复原）。
- **片段就绪首绘**：经 `update_region` 换入的曲面，`on_update` 里调绘制入口、**命中才复位 dirty 标志并请求重绘**。
  ⚠ **一次性 `dirty` 会被快速连点重建提前消耗**：侧栏 List `@click` 每次点击都发，连点同一页会排队多条 `update_region`，
  共享的 `dirty` 被第一条渲染消耗置 false，后续重建的空白曲面因 `dirty` 已假、尺寸未变而**跳过补绘、永久空白**。修法：
  补绘条件额外叠加**只读探测** `global_api::any_surface_blank()`（不标脏、可每渲染安全调用）自愈；更优是从源头对切页
  回调做**页码去重**（页码未变直接 `return`）。详见 [Canvas · 片段就绪首绘范式](canvas.md#3-片段就绪首绘范式update_region-局部重建)。
- **全量 vs 增量重绘**：`request_redraw`（整帧清空重建）/ `request_redraw_dirty`（只重画被标脏组件、局部提交）；无背景透明组件在增量下叠印的注意同样适用。

**Surface 与 Canvas 的差异**：

| 范式 | Canvas | Surface |
|------|--------|---------|
| 内容模型 | 命令录制队列 `Vec<Shape>`，`draw_*` 即入队、`render` 直接输出 | 双缓冲 `lock_canvas → draw_* → unlock_canvas_and_post`，只有 `post` 后才交换到前台 |
| 逐帧擦除 | `clear_shapes()` | 锁定即清空后备缓冲；擦除前台用 `clear_and_post()` |
| 脏矩形 `damage_rects` | ✅ 有 | ❌ 无（Surface 走双缓冲整体提交，不做画布内子区裁剪） |
| 事件节流 `event-throttle` / 鼠标交互事件 | ✅ 有 | ❌ 无 |
| 队列管理 `shape_count` / `truncate_shapes`（静态层+叠加层） | ✅ 有 | ❌ 无（提交模型下用 `clear` / 重新 `lock` 构建整帧） |

> 因此在 Surface 上**不要**寻找 `damage_rects` / `truncate_shapes` 等 Canvas 专有 API；resize 白屏的修法与 Canvas 的 R-2 完全相同，只是"重绘"体现为重新提交一帧而非重放 `Vec<Shape>`。

## Surface Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | 曲面标识，多曲面场景据此分发绘制逻辑 | string | — | 空 |
| background-color | 曲面背景色 | string | 颜色值 | 无（透明） |
| border-color | 边框颜色 | string | 颜色值 | 无 |
| border-width | 边框宽度 | number (px) | — | 无（1） |
| border-radius | 边框圆角 | number (px) | — | 0 |
| z-order-on-top | 层级提示，见下方注意事项 | bool | true / false | false |
| fit | 图像帧适配模式（`set_frame*` 与 GPU 流层共用），语义同 CSS `object-fit` | string | contain / cover / fill / none | contain |
| stream | 挂接 GPU 流层的意图声明；后端不支持时静默回落 CPU 双缓冲 | string / bool | "true" / true | false |
| below-ui | GPU 流层的合成次序；true 时流层画在 UI 之下，并让 UI 在本矩形打透明洞（仅 `stream: "true"` 挂接后参与合成，CPU 双缓冲通路无意义） | bool | true / false | false |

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

## 生命周期

曲面的状态由 `SurfaceState` 表示，构造时即进入 `Created`（对应 `SurfaceView` 被添加到窗口触发 `surfaceCreated`）。构造起 `created_count` 记为 1。

| 状态 | 含义 |
|------|------|
| `Uncreated` | 尚未创建，不可绘制 |
| `Created` | 有效，可锁定并绘制，前台内容会被渲染 |
| `Destroyed` | 已销毁，双缓冲释放，`render` 不输出任何内容 |

| API | 对应 Android 回调 | 说明 |
|------|------|------|
| `state()` | — | 返回当前 `SurfaceState` |
| `is_valid()` | — | 是否处于 `Created` 态（可锁定绘制） |
| `has_content()` | — | **只读**：前台缓冲是否已有已提交内容（至少成功 post 过一帧）。用于探测「曲面存在但未绘制」，据实补绘（不标脏、不触发重绘） |
| `create()` | `surfaceCreated` | 从 Destroyed/Uncreated 恢复到 Created，清空双缓冲并标脏，`created_count += 1` |
| `notify_changed()` | `surfaceChanged` | Created 态下记录尺寸变更（`changed_count += 1`）并标脏；`set_size` 尺寸变化时自动调用 |
| `destroy()` | `surfaceDestroyed` | 进入 Destroyed，释放双缓冲、退出锁定态，`destroyed_count += 1` |

`created_count` / `changed_count` / `destroyed_count` 为公开计数字段，便于示例或调试观测各类生命周期事件的触发次数。

## Surface API（缓冲与绘制）

| 方法 | 说明 |
|------|------|
| `lock_canvas() -> bool` | 锁定后备缓冲开始一帧绘制；仅 Created 态成功，锁定会清空后备缓冲 |
| `is_locked() -> bool` | 当前是否处于锁定态 |
| `unlock_canvas_and_post()` | 提交后备缓冲到前台、解锁并标脏；未锁定或曲面无效时为无害空操作 |
| `clear()` | 清空后备缓冲（仅影响当前正在构建的一帧） |
| `clear_and_post()` | 立即提交一个「空帧」到前台，用于擦除曲面内容 |
| `draw_rect(x, y, w, h, color)` | 绘制填充矩形（绝对坐标） |
| `draw_rect_with_border(x, y, w, h, fill, stroke, stroke_width)` | 绘制带描边的矩形 |
| `draw_circle(cx, cy, radius, color)` | 绘制填充圆形 |
| `draw_line(x1, y1, x2, y2, color, width)` | 绘制线段 |
| `draw_text(x, y, text, font_size, color)` | 绘制文本 |
| `draw_path(points, color, width)` | 绘制一条连续折线（单个 Shape 一次 stroke） |
| `draw_paths(subpaths, color, width)` | 多条独立折线/线段合并为单个 Shape |
| `add_shape(shape)` | 追加任意 `Shape` 到后备缓冲 |

### API 对照与选型（常用交帧入口）

Surface 同时提供「自绘原语」「整帧贴入」「流层直推」三类入口，选错通路通常不会报错，只会表现为多一次整幅转换、帧率上不去或画面停在旧值。先按下表定位：

| 入口 | 调用位置 | 线程 | 实际通路 | 什么时候用 |
|------|---------|------|---------|-----------|
| `lock_canvas()` → `draw_*` → `unlock_canvas_and_post()` | Surface 实例 | UI 线程 | CPU 命令双缓冲，随后跟 UI 一起光栅/上屏 | 自绘波形、网格、文本、多形状组合；需要完全控制一帧内绘制顺序 |
| `set_frame(rgba, w, h)` | Surface 实例 / `global_api::set_surface_frame` | UI 线程 | **只走 CPU**：内部把未预乘 RGBA 预乘后贴成 `Shape::Image` | 外部 RGBA 帧（解码器输出多为未预乘），低频或后端不支持流层 |
| `set_frame_premultiplied(rgba, w, h)` | Surface 实例 / `global_api::set_surface_frame_premultiplied` | UI 线程 | **自动择路**：已挂流层则 `StreamHandle::push_frame`，否则回落 CPU 双缓冲 | 视频 / 摄像头帧首选；alpha 恒为 255 时省掉每帧整幅预乘转换 |
| `stream_handle()` → `push_frame(rgba, w, h)` | `StreamHandle` 句柄 | 任意生产者线程 | **仅 GPU 流层**，失败返回 `false`（不自动回落） | 解码 / 采集线程按原生节拍直推；句柄脱离 widget 锁长期持有，交帧后须自行 `request_redraw_dirty()` |
| `clear()` / `clear_and_post()` | Surface 实例 | UI 线程 | CPU 双缓冲：清后备缓冲 / 提交空帧 | 擦除曲面；已挂流层时应改走 `detach_stream()` 或让生产者停止交帧 |
| `attach_stream()` / `detach_stream()` | Surface 实例 / `global_api::attach_surface_stream` / `detach_surface_stream` | UI 线程 | 控制 GPU 流层的挂接状态 | DSL 未声明 `stream: "true"` 时运行期开关；失败自动回落 CPU |
| `is_stream_attached()` | Surface 实例 / `global_api::is_surface_stream_attached(id)` | 任意 | 只读探测，不挂接、不标脏 | 判断是否需要准备 CPU 兜底；**唯一的挂接状态查询口** |
| `sync_stream_rect()` | Surface 实例 | UI 线程 | 只同步流层显示矩形 | `set_position` / `set_size` 已自动调用；仅绕过布局手动移动位置时补一次 |

::: tip 三个最容易踩的区别
1. **预乘不是格式差异，是通路开关**：`set_frame` 与 `set_frame_premultiplied` 参数同为 RGBA8；只有后者在挂层时走 GPU 直传。把摄像头/视频帧交给前者会白白做一次整幅 alpha 转换，且即使挂了流层也仍然走 CPU。
2. **UI 线程 vs 生产者线程**：`set_frame*` 要拿 `&mut Surface`（或经 id 门面），天然适配 tick / 回调；生产者线程不要争 widget 锁，拿 `stream_handle()` 后直接 `push_frame`，自己负责唤醒重绘。
3. **`fit` 只有一份真值**：DSL `fit:` 或 `set_attr("fit", …)`。CPU 与 GPU 两条通路都读它；需要「这一帧用 cover、下一帧恢复 contain」时，改成先改属性再交帧、交完改回，不再有按帧覆盖入口。
:::

### 已移除的重复接口（迁移映射）

| 旧接口 | 替换方式 |
|--------|---------|
| `Surface::peek_stream_ready()` | 用 `Surface::is_stream_attached()`（函数体原本完全相同） |
| `Surface::push_stream_frame(rgba, w, h)` | UI 线程用 `set_frame_premultiplied(Arc::new(rgba), w, h)`；生产者线程用 `stream_handle().unwrap().push_frame(&rgba, w, h)` + `request_redraw_dirty()` |
| `Surface::set_frame_contain / set_frame_cover / set_frame_fill` | 先 `set_attr("fit", "cover")` 再 `set_frame*`；交完再 `set_attr("fit", "contain")` 恢复。GPU 流层每帧同步当前 `fit`，无需手动同步 |

## GPU 流层通道（高频帧旁路）

上表所有 `draw_*` 都走 UI 那条光栅通道。在 wgpu 后端可以把**像素帧**改走 **GPU 流层**：帧写进层自持的纹理，
只在 present 时与 UI 画面合成一次，于是「一次 hover 触发整页重画 + 顺带重传视频纹理」这条链被切断 ——
这正是上文「不适用的场景」里点名的那条正解（`PresentSurface::stream_hub`，源码锚点 `huiyu-gui-render-wgpu/src/stream.rs`）。

### 开启

```qml
Surface {
    id: cam_preview
    stream: "true"        // 挂接意图；后端不支持 / 名额已满 ⇒ 带原因 warn 一条后回落 CPU 双缓冲
    fit: "contain"        // contain / cover / fill / none（默认 contain）
    below-ui: false       // true 时流层画在 UI 之下，UI 在本矩形打透明洞（默认 false = 画在 UI 之上）
}
```

运行期等价入口 `global_api::attach_surface_stream(id)`；挂接是否成功用
`global_api::is_surface_stream_attached(id)` 只读探测（未起窗 / 后端不支持 / 挂接失败均为 `false`，
不必自己试错）。生产者线程可经 `Surface::stream_handle()` 长期持有句柄，脱离 widget 的
`Arc<Mutex<..>>` 锁直接 `push_frame`。

### 层数名额与拒绝原因

| 维度 | 口径 |
|------|------|
| 上限档位 | 缺省 **8**，可经环境变量 `HYGUI_STREAM_MAX_LAYERS` 覆盖（进程启动读一次）；实际生效档位夹在 `1..=32`，越界值回落并 warn。程序化构造走 `StreamHub::with_max_layers` |
| 为什么是 8 | 不是显存（显存由单层边长上限与 ring 深度界定），而是 present 热路径的固定开销：每层每帧一次 `write_buffer` + 一次 draw call + 一次锁 |
| 上限作用域 | **每个呈现面（`StreamHub`）一份**，不是全局常量 —— 多窗口各得各的名额。`global_api::stream_layer_capacity()` 读的就是当前后端实际生效的那一档，返回 `0` 表示后端根本不支持流层 |
| 拒绝原因 | 挂接失败不再是一句 `None`。`try_acquire_layer` 区分 **名额已满**（`StreamReject::Capacity`：该减层数或调高旋钮）与 **同 id 层序声明冲突**（`StreamReject::Conflict`：同一 id 想用相反的 `below_ui`，该改 DSL，复用无望）；`Surface` 侧带 id 与原因 warn 一条再回落 CPU |
| 「后端不支持」在哪 | 不在这两种原因里 —— 那种情况压根拿不到注册表（`stream_hub()` 返 `None`）。两条信息分头问：问注册表得「支持与否」，问表面得「为什么没给我层」 |

### 名额回收与在册枚举

登记表持 **弱引用**（`Weak<StreamLayer>`）：宿主 `Surface` 被分支重建 / 切布局销毁后，只要句柄 drop，
下一次合成遍历就自动剔除该登记项，名额与纹理一起释放 —— **不需要任何人记得 `drop_layer`**。

改造前是硬登记：分支重建留下的孤儿层会永久吃掉名额，两次切布局后整页静默退回 CPU 通路且不可恢复。

配套的两个诊断出口：

```rust
use huiyu_gui_core::common::global_api;

// 当前呈现面上真实活着的层（弱持有 ⇒ 残留只可能来自应用自己养的持有者）
let alive = global_api::stream_layers();
let cap = global_api::stream_layer_capacity();   // 0 = 后端不支持流层
println!("流层 {alive:?} / 上限 {cap}");
```

::: warning 排查顺序
视频墙 / 多路预览「先是 GPU 直传、跑一会儿整页变卡」时，先看 `stream_layers()` 的读数是否只剩不该在的 id，
再看日志里那条带原因的挂接失败 warn；两边都正常才需要去怀疑生产者节拍。
:::

### NV12 双平面帧（S2，省上传带宽）

除 RGBA8 外，流层可直接接 **NV12 4:2:0 双平面帧**（M104·S2）：生产者交 Y 平面（`w×h`）
与 UV 平面（`w×h/2`，U/V 交错），GPU 侧做色转，**上传量 `w·h·1.5`**（4K 约 12.4MB，
相对 RGBA8 的 33MB 省 62.5%）。色转矩阵与量程在交帧时指定：

```rust
// 解码线程拿到 NV12 帧（框架不碰解码），交流层句柄：
let handle = global_api::surface_stream_handle("rtc_cell_0").unwrap();
// matrix: 0=BT.601 / 1=BT.709 / 2=BT.2020；limited=true 表示 16–235 量程
let ok = handle.push_frame_nv12(&y_plane, &uv_plane, w, h, 1, false);
if !ok {
    // 后端不支持 NV12 / 尺寸非偶数 / 层已释放 ⇒ 回落 RGBA8（转色后 push_frame）
    handle.push_frame(&rgba, w, h);
}
```

- **能力边界**：仅 wgpu 后端且 device 申请到 `TEXTURE_FORMAT_NV12` 时生效；其余后端
  `push_frame_nv12` 恒返回 `false`，调用方按上例回退。**框架不内置 CPU 色转**
  （NV12→RGBA 的 nokhwa 转换只在摄像头采集侧，拉流帧的色转归应用侧回退分支）。
- **尺寸约束**：4:2:0 要求宽高都为偶数；`w/h` 超单边上限或平面字节不足一律拒收。
- **与 S5 的关系**：摄像头原始帧出口 `camera_capture_full` 返回的是 RGBA（采集侧已转），
  不走 NV12 通路；NV12 面向**应用侧解码后直接交帧**的拉流场景。
- **实测口径**：可行性（create_texture/view/write_texture/sample_type）与端到端色转
  由 `huiyu-gui-render-wgpu` 的 `nv12_feasibility_probe` / `nv12_frame_converts_to_rgb`
  覆盖；4K 上传量对比 `'perf_probe_gpu_frame_path'` 的 RGBA8 基线，估算不充作实测。

### 帧适配（fit）落到哪一侧

`fit` 有**两条通路**，两侧共用同一张词表（`SurfaceFit::parse` / `SurfaceFit::as_str`），杜绝
「这里写 `cover`、后端认不出」的静默失配：

- **CPU 双缓冲通路**：`set_frame*` 按 `fit` 折算目标矩形后画 `Shape::Image`；
- **GPU 流层通路**：由后端在层 uniform 里折算 —— `contain` / `none` 用 quad 收缩表达留白，
  `cover` / `none` 溢出用 uv 子矩形表达裁切。

两条改档路径都会把新的 `fit` 登记到已挂接的层上：DSL 静态声明（建件期）、运行期 `set_attr("fit", …)`
（含数据绑定）。`set_frame` / `set_frame_premultiplied` 每次交帧时都会同步当前 `fit`，
不再提供按帧覆盖的临时入口；需要临时改档时先改属性、交完再改回。

### `below-ui`：流层画在 UI 之下与打洞

`below-ui` 只决定 **GPU 流层**与 UI 画面的合成次序（默认 `false` = 流层画在 UI 之上，历史行为零回归）：

- `below-ui: true` 时，流层画在 UI **之下**，同时 `Surface::render` 在本矩形调 `Render::punch_transparent`
  把 UI 帧擦成全透明（预乘 alpha=0），让下层视频透出——全窗 Passthrough overlay 上的协作光标等 UI 内容便不会被视频帧抹掉；
  打洞态下 `render` **同时跳过背景与前台缓冲**（铺回去等于没打洞）。不支持打洞的后端 `punch_transparent` 为 no-op，自然退回「被 UI 遮盖」的旧表现。
- **三条件全真才打洞**：`below_ui == true`、已持流层句柄、且该 id 仍在呈现面**在册**（`Surface::should_punch`）。
  句柄在但层已被 `drop_layer` 摘走时不打洞（否则留下「洞开着、底下没视频」的永不自愈黑洞），回落到画背景/前台缓冲，待下一次挂接恢复。
- 仅在 `stream` 挂接后参与合成，**CPU 双缓冲通路下无意义**；未挂流层时即使 `below-ui: true` 也不打洞（否则只会把父背景擦成透明黑块）。
- `below-ui` 在 DSL 建件期先于 `stream` 落地，决定 `try_acquire_layer(&id, below_ui)` 的层序；运行期改 `below-ui` 会更新字段并 warn 一条，但已挂接的层序不可热切换（需先 detach 再 attach 才生效）。
- 门禁测试：`below_ui_punches_hole_and_skips_background`、`below_ui_without_stream_does_not_punch`、
  `stale_stream_handle_must_not_punch`、`below_ui_attr_parses_and_flips_back`、`runtime_state_restores_stream_layer_and_punch_after_rebuild`（`surface.rs`）。

## 运行期态（整树重建接续）

整树重建（窗口 resize、切页、数据变更触发的全量重建）会造出全新的 `Surface` 实例。若不接续：已挂接的流层句柄、
`below-ui`、前台缓冲全归零——视频格的流层靠生产者线程长期持有仍在呈现面在册，新实例却「不知已挂接、不声明 below_ui」
⇒ 重建首帧不再打洞，不透明背景把视频整格盖掉，直到下一拍业务侧 `sync_layers` 重挂才恢复（全量更新时视频「抖一下 / 闪一帧」的框架侧根因）；
CPU 通路（如共享屏）则前台缓冲空了首帧就是空白。为此 `Surface` 实现运行期态快照/恢复（`runtime_state_snapshot` / `restore_runtime_state`）：

| 项 | 搬运口径 |
|----|----------|
| 早退 | 全新即默认的曲面返回 `None`：无流层 / hub、`!stream_wanted`、`below_ui != Some(true)`、`fit == Contain`、`Created` 态、未锁定、前后缓冲皆空、`created_count <= 1` 且 `changed_count == destroyed_count == 0` |
| 流层相关 | `stream_layer` / `stream_hub` / `stream_wanted` 原样接续，重建首帧即能继续与 UI 合成 |
| `below-ui` / `fit` | 对应属性**未用 `{{}}` 绑定**时才认领；被绑定时归模型所有，保留绑定重放后的新值 |
| 生命周期与内容 | `state` / `locked` / `back_buffer` / `front_buffer` / `painted_x,y` / `created_count` / `changed_count` / `destroyed_count` 全搬；CPU 前台缓冲跨重建存活，按「新位置 − 旧烘焙原点」平移继续显示 |
| 几何 | **不搬** `id/x/y/width/height`（新实例已按最新布局与 DSL 重建） |

回注后若持有流层，立即用**新几何与最新 `fit`** 对齐：`layer.set_rect(self.x, self.y, self.width, self.height)` +
`layer.set_fit(self.fit.as_str())`，并标 `dirty = true`（否则重建首帧层还停在旧位置或旧档位，与 CPU 通路表现分叉）。
门禁测试：`runtime_state_restores_stream_layer_and_punch_after_rebuild`、`runtime_state_restores_cpu_front_buffer_and_origin`、
`runtime_state_is_none_for_pristine_surface`、`runtime_state_skips_bound_fit_and_below_ui`（`surface.rs`）。

## 运行时属性（set_attr）

通过 `set_attr` / `set_widget_attr` 的属性推送或数据绑定可在运行时更新以下属性：

| 属性名 | 效果 |
|------|------|
| `id` | 设置曲面 id |
| `background-color` / `border-color` | 更新颜色并标脏 |
| `z-order-on-top` | `true` / `1` 视为真 |
| `fit` | 更新帧适配档；**已挂接 GPU 流层时同步登记到层上**（未知取值 warn 一次并保持上一有效档） |
| `below-ui` | 更新字段并标脏；**已挂接流层时只 warn，层序不热切换**（需先 detach 再 attach） |
| `stream` | `true` 时挂接 GPU 流层（等价于 `global_api::attach_surface_stream(id)`） |
| `create` | 值为 `true` 时触发 `create()`（重建曲面） |
| `destroy` | 值为 `true` 时触发 `destroy()`（销毁曲面） |

::: warning 注意
- **绘制需先锁定**：`draw_*` 写入的是后备缓冲，必须 `lock_canvas()` 开始、`unlock_canvas_and_post()` 提交后才会显示；未提交的后备内容不会出现在前台。
- **销毁即不可见**：`destroy()` 后曲面进入 Destroyed 态，`render` 不再输出包括背景、边框在内的任何内容，需 `create()` 恢复。
- **坐标为屏幕绝对坐标**：可基于 `surface.x / y / width / height` 计算相对位置；`width` / `height` 小于 2 时应跳过绘制。
- **滚动平移**：前台内容按「当前位置 − 烘焙原点」平移并裁剪到曲面矩形，随 ScrollView 滚动同步移动。
- **z-order-on-top 为合成提示**：本框架为单渲染通道，实际叠放次序由 `.ui` 声明顺序决定；该字段供支持独立曲面后端时参考，可经运行时属性更新。
:::

## 相关组件

- [Canvas 画布](canvas.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [Chart 图表](chart.md)
