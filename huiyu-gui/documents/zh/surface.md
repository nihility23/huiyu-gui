# Surface 曲面

## 概述

曲面（Surface）仿 Android `SurfaceView` 设计：在视图层级中嵌入一块**独立的绘制曲面**，拥有自己的绘制缓冲与生命周期状态机，适合承载需要高频 / 自定义绘制的区域（实时曲线、动画帧、类视频画面等），与相邻普通组件的绘制彼此隔离。

它实现了 `Widget` trait，可通过 `.ui` 文件的 `Surface` 标签声明。

与 [Canvas 画布](canvas.md) 的区别在于：

- **Canvas** 是「命令录制型」画布，调用 `draw_*` 即入队，`render` 时直接输出；
- **Surface** 采用 Android SurfaceView 的**双缓冲 + lock/post** 模型：绘制命令写入「后备缓冲」，调用 `unlock_canvas_and_post()` 提交后才交换到「前台缓冲」并标脏重绘，从而避免半帧撕裂；并显式管理 `created / changed / destroyed` 生命周期，**销毁后不再输出任何内容**（连背景与边框也不绘制）。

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

## 运行时属性（set_attr）

通过 `set_attr` / `set_widget_attr` 的属性推送或数据绑定可在运行时更新以下属性：

| 属性名 | 效果 |
|------|------|
| `id` | 设置曲面 id |
| `background-color` / `border-color` | 更新颜色并标脏 |
| `z-order-on-top` | `true` / `1` 视为真 |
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
