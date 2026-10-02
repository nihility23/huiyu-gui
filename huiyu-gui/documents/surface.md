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

通过 `WidgetFactory::update_all_surfaces` 遍历全部曲面，按其 `id` 分发绘制逻辑。绘制命令只在锁定期间写入后备缓冲，`post` 后才提交到前台。

```rust
use huiyu_gui_core::component::widget::surface::Surface;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;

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

## Surface Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | 曲面标识，多曲面场景据此分发绘制逻辑 | string | — | 空 |
| background-color | 曲面背景色 | string | 颜色值 | 无（透明） |
| border-color | 边框颜色 | string | 颜色值 | 无 |
| border-width | 边框宽度 | number (px) | — | 无（1） |
| border-radius | 边框圆角 | number (px) | — | 0 |
| z-order-on-top | 层级提示，见下方注意事项 | bool | true / false | false |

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

通过 `WidgetFactory` 的属性推送或数据绑定可在运行时更新以下属性：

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
