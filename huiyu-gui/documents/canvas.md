# Canvas 画布

## 概述

画布（Canvas）是一块 2D 绘图区域，可在其中绘制矩形、圆、椭圆、弧/扇形、线段、折线、多边形、图像、文本等图形，支持**平移/缩放/旋转变换**（仿 HTML5/Android Canvas 的矩阵状态模型）与**奇偶填充规则（Even-Odd）**（自交留空、多轮廓挖孔）。它实现了 `Widget` trait，可通过 `.ui` 文件的 `Canvas` 标签声明；绘制内容以命令列表（`Vec<Shape>`）存储，`render` 时依次输出。配合视图的 `on_update` 生命周期回调，即可实现逐帧动画。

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

### 基础图形

| 方法 | 说明 |
|------|------|
| `clear_shapes()` | 清空所有已存储的绘制命令（不重置变换矩阵） |
| `draw_rect(x, y, width, height, color)` | 绘制填充矩形（坐标为绝对坐标） |
| `draw_rect_with_border(x, y, width, height, fill, stroke, stroke_width)` | 绘制带描边的矩形 |
| `draw_round_rect(x, y, width, height, radius, color)` | 绘制圆角矩形（填充） |
| `draw_round_rect_with_border(...)` | 绘制圆角矩形（填充 + 描边） |
| `draw_circle(cx, cy, radius, color)` | 绘制填充圆形 |
| `draw_circle_with_border(cx, cy, radius, fill, stroke, w)` | 绘制圆形（填充 + 描边） |
| `draw_circle_outline(cx, cy, radius, color, w)` | 绘制圆轮廓（仅描边） |
| `draw_ellipse(cx, cy, radius_a, radius_b, color)` | 绘制椭圆（中心 + 两半轴，填充） |
| `draw_ellipse_with_border(...)` | 绘制椭圆（填充 + 描边） |
| `draw_ellipse_in_box(x, y, width, height, color)` | 绘制轴对齐椭圆（外接矩形定位） |
| `draw_arc(cx, cy, radius, start, end, color, w)` | 绘制弧线段（仅描边，弧度制） |
| `draw_sector(cx, cy, radius, start, end, color)` | 绘制扇形（饼图区，填充） |
| `draw_sector_with_border(...)` | 绘制扇形（填充 + 描边） |
| `draw_triangle(p1, p2, p3, color)` | 绘制三角形（填充） |
| `draw_triangle_with_border(...)` | 绘制三角形（填充 + 描边） |
| `draw_line(x1, y1, x2, y2, color, width)` | 绘制线段 |
| `draw_path(points, color, width)` | 单 Shape 绘制一条折线 |
| `draw_paths(subpaths, color, width)` | 单 Shape 一次描边多条折线/线段 |
| `draw_text(x, y, text, font_size, color)` | 绘制文本 |
| `draw_image(data, w, h, dst_x, dst_y, dst_w, dst_h)` | 绘制 RGBA 图像到目标矩形 |
| `add_shape(shape)` | 添加任意 `Shape` |

### 多边形与奇偶填充（Even-Odd）

| 方法 | 说明 |
|------|------|
| `draw_polygon(points, color)` | 填充多边形（环绕规则 Non-Zero） |
| `draw_polygon_even_odd(points, color)` | 填充多边形（**奇偶规则**）：自交处（如五角星中心）留空 |
| `draw_polygon_with_border(points, fill, stroke, w, even_odd)` | 多边形填充 + 描边，可选奇偶规则 |
| `fill_path(points, color)` / `fill_path_even_odd(points, color)` | 填充闭合路径（单轮廓） |
| `fill_contours(contours, color, even_odd)` | 多轮廓填充；`even_odd: true` 时内层轮廓挖孔（矩形内挖孔、双环等） |
| `draw_ring(cx, cy, outer_r, inner_r, color)` | 奇偶规则双轮廓圆环（外覆内挖） |

奇偶规则即“从某点向无穷远引射线，与轮廓交点数为奇数则在图形内、偶数则在图形外”，
适合自交多边形与挖孔轮廓的填充（对应 SVG `fill-rule: evenodd`）。

### 变换（平移 / 缩放 / 旋转）

| 方法 | 说明 |
|------|------|
| `save()` / `restore()` | 压栈 / 弹栈当前变换矩阵（成对使用） |
| `translate(dx, dy)` | 在当前变换右侧复合平移（后续绘制相对移动） |
| `scale(sx, sy)` | 在当前变换右侧复合缩放 |
| `rotate(rad)` | 绕当前变换原点旋转（弧度） |
| `rotate_at(rad, cx, cy)` | 绕画布坐标点 (cx, cy) 旋转 |
| `set_transform(affine)` / `reset_transform()` | 直接设置 / 重置为单位阵 |
| `transform`（字段） | 当前 `Affine` 仿射矩阵，可直接读 |

变换在绘制调用时**烘焙到各 Shape 的绘制属性**，渲染时与 DPI 缩放复合后作用于填充与描边：

```rust
canvas.save();
canvas.rotate_at(0.3, cx, cy);      // 绕中心旋转约 17°
canvas.draw_rect(x, y, w, h, color);
canvas.restore();                    // 后续绘制不受旋转影响

// 奇偶规则五角星：依次连接五个尖角（边自交），重叠的中心区留空
canvas.draw_polygon_even_odd(&star_points, color);
```

::: warning 注意
- 绘制方法的坐标为**屏幕绝对坐标**（可基于 `canvas.x / canvas.y / width / height` 计算相对位置）。
- 每次动画更新应先 `clear_shapes()` 再重绘，否则命令会累积；`clear_shapes()` **不会**重置变换矩阵，若用过 `translate/rotate` 等，应在每帧起始处调用 `reset_transform()`（或保证 `save/restore` 成对）避免跨帧累积。
- 变换对矢量图形（矩形/圆/路径等）生效；`draw_text` 的文本走位图排版通道，**不受变换矩阵影响**（无法旋转/缩放文字）。
- 弧/扇形角度为弧度制，与 `Sector`/`Arc` 几何一致：以 x 轴正方向为 0，屏幕 y 轴向下，视觉顺时针方向对应角度增大。
- 位于 ScrollView 内时，滚动平移作用于几何坐标；若同时携带旋转等非平移变换，滚动时变换锚点不随内容位移（边界情况，普通用法无影响）。
- 任何绘制调用都会置脏标志 `dirty`，触发重绘。
- `background-color` / `border-color` 也可在运行时通过 `set_attr` 动态更新。
:::

## 相关组件

- [Image 图片](image.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [Loading 加载](loading.md)
