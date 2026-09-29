# Canvas 画布

## 概述

画布（Canvas）是一块 2D 绘图区域，可在其中绘制矩形、圆形、线段、文本等基础图形。它实现了 `Widget` trait，可通过 `.ui` 文件的 `Canvas` 标签声明；绘制内容以命令列表（`Vec<Shape>`）存储，`render` 时依次输出。配合视图的 `on_update` 生命周期回调，即可实现逐帧动画。

## 代码演示

### 在 UI 中声明画布

```qml
Canvas {
    id: my_canvas
    width: 300px
    height: 200px
    background-color: #1e1e23
    border-color: #409EFF
    border-width: 1px
    border-radius: 6px
}
```

### 在 on_update 中绘制

通过 `WidgetFactory::update_canvas_by_ui_name` 拿到画布闭包，先 `clear_shapes` 清空，再逐图绘制。

```rust
async fn on_update(&mut self) {
    self.canvas_frame = self.canvas_frame.wrapping_add(1);
    let frame = self.canvas_frame;

    huiyu_gui_core::ui::widget_factory::WidgetFactory::update_canvas_by_ui_name(
        &self.ui_name,
        move |canvas| {
            canvas.clear_shapes();
            // 随帧移动的矩形
            let offset = (frame % 200) as i32;
            canvas.draw_rect(canvas.x as i32 + 10 + offset, canvas.y as i32 + 10, 100, 60,
                huiyu_gui_core::theme::Color::rgb(70, 130, 180));
            // 居中圆形
            canvas.draw_circle(canvas.x + canvas.width / 2.0, canvas.y + canvas.height / 2.0, 40.0,
                huiyu_gui_core::theme::Color::rgb(220, 80, 60));
            // 底部水平线
            canvas.draw_line(canvas.x as i32 + 10, canvas.y as i32 + canvas.height as i32 - 30,
                canvas.x as i32 + canvas.width as i32 - 10, canvas.y as i32 + canvas.height as i32 - 30,
                huiyu_gui_core::theme::Color::rgb(100, 200, 100), 2.0);
            // 帧号文本
            canvas.draw_text(canvas.x as i32 + 10, canvas.y as i32 + 80,
                format!("Frame: {}", frame), 14.0, huiyu_gui_core::theme::Color::rgb(200, 200, 200));
        }
    );
}
```

## Canvas Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| background-color | 画布背景色 | string | 颜色值 | 无（透明） |
| border-color | 边框颜色 | string | 颜色值 | 无 |
| border-width | 边框宽度 | number (px) | — | 无（1） |
| border-radius | 边框圆角 | number (px) | — | 0 |

## Canvas API

| 方法 | 说明 |
|------|------|
| `clear_shapes()` | 清空所有已存储的绘制命令 |
| `draw_rect(x, y, width, height, color)` | 绘制填充矩形（坐标为绝对坐标） |
| `draw_rect_with_border(x, y, width, height, fill, stroke, stroke_width)` | 绘制带描边的矩形 |
| `draw_circle(center_x, center_y, radius, color)` | 绘制填充圆形 |
| `draw_line(x1, y1, x2, y2, color, width)` | 绘制线段 |
| `draw_text(x, y, text, font_size, color)` | 绘制文本 |
| `add_shape(shape)` | 添加任意 `Shape` |

::: warning 注意
- 绘制方法的坐标为**屏幕绝对坐标**（可基于 `canvas.x / canvas.y / width / height` 计算相对位置）。
- 每次动画更新应先 `clear_shapes()` 再重绘，否则命令会累积。
- 任何绘制调用都会置脏标志 `dirty`，触发重绘。
- `background-color` / `border-color` 也可在运行时通过 `set_attr` 动态更新。
:::

## 相关组件

- [Image 图片](image.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [Loading 加载](loading.md)
