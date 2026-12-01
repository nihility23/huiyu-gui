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

通过 `global_api::update_canvas_by_ui_name` 拿到画布闭包，先 `clear_shapes` 清空，再逐图绘制。

```rust
async fn on_update(&mut self) {
    self.canvas_frame = self.canvas_frame.wrapping_add(1);
    let frame = self.canvas_frame;

    huiyu_gui_core::common::global_api::update_canvas_by_ui_name(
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

## 重绘与刷新范式

Canvas/Surface 等**自绘组件**的内容不随数据绑定自动更新——框架只负责把 `Vec<Shape>` 命令列表渲染到画布，
而"何时该重画、用哪条路径重画、resize 后如何复原"由应用遵循以下契约实现。这是把画布/图表/富交互画布
做对、做高性能的核心心智模型。

### 1. 渲染触发总纲：`on_update` 是重绘入口

框架**不会主动替你重绘画布**。视图的 `on_update` 在每次脏渲染收尾时被回调；`handle_window_resize`
（最大化/拖拽）在整树重建后也会经 `on_dirty_update` 补调一次 `on_update`。因此所有"该不该重画"的判断都写在 `on_update` 里。

### 2. Resize 重绘范式（消除最大化白屏）

窗口 resize 会走 `handle_window_resize` → **整树重建（清空画布 `shapes`）** → `win.draw()`（present 空画布）→ `on_update`。
若 `on_update` 不识别出"刚发生过 resize"，画布就停留在被清空状态 → **白屏**。识别信号取决于画布在 `.ui` 里的尺寸写法：

| 子范式 | 适用画布 | resize 检测信号 | 参照实现 |
|--------|----------|-----------------|----------|
| **R-1 画布尺寸检测** | 自适应 `match_parent`（画布尺寸随窗口变） | 比对 `canvas.width/height` 与上次 `painted_w/h` 快照 | `evenodd_mask` |
| **R-2 窗口尺寸检测** | 固定尺寸（如 `width:420px`，画布尺寸不随窗口变） | 比对**窗口逻辑尺寸** `global_api::get_current_view_size()` 与上次快照 | `all_components` |

::: warning 关键坑
- 对**固定尺寸**画布误用 R-1：`canvas.width/height` 永不随窗口变化，检测**永不触发** → 最大化白屏。必须改用 R-2。
- 两种范式都应以 `>0.5` 阈值做"真正变化才重绘"的比对，避免在每次 `on_update`（含鼠标移动等被动回调）都重绘，形成掉帧风暴。
- 读尺寸务必用**只读**通道（见范式 7），不要用会标脏的 `update_all_canvases` 去读尺寸。
:::

### 3. 片段就绪首绘范式（`update_region` 局部重建）

经 `update_region` 换入的画布，要到**片段重建后的渲染收尾**才存在。范式：切页时置一次性 `dirty` 标志 →
`on_update` 里调绘制入口，**命中（画布存在并完成绘制）才复位标志并请求重绘**；未命中则保留标志等下一次收尾。
可让绘制入口返回"是否全部命中"的布尔值，天然过滤"当前不在该页"的情况（不在该页时不重绘、无副作用）。

::: warning 一次性脏标记会被「快速连点重建」提前消耗（自愈补绘）
把 List / 侧栏点击作为切页触发时，`@click` **每次点击都发**（不去重同项，见 [List](list.md)）。快速连点同一分类会
**先排队多条 `update_region` 消息、再逐条各重建一个全新空自绘组件**；而宿主模型里那个**共享的一次性 `dirty`
标志会被第一条消息的渲染收尾消耗置 false**，其后重建出的空白组件因 `dirty` 已为假、且窗口尺寸未变（不触发
resize 检测）→ **跳过补绘、永久空白**（曾表现为「连点两次曲面后波形空白，只有点按钮才画」）。

稳妥做法：补绘条件**不要只看点击时置的一次性 `dirty`**，而是再叠加一个**只读的实际内容探测**——按缓冲是否
为空决定是否补绘，与消息数量 / 排序无关，天然自愈：

- **Surface**：`Surface::has_content()`（前台缓冲非空）；跨视图只读探测用 `global_api::any_surface_blank()`（含
  插槽 ScrollView 内部的曲面），把它 `||` 进 `on_update` 的补绘条件即可。该探测**只读、不 `mark_dirty`**，可每渲染安全
  调用而不成「读→脏→重绘→再读」死循环（自绘组件固定尺寸时补绘必产内容，立即收敛）。
- **Canvas**：同构隐患可用 `canvas.shape_count() == 0` 判断「重建后尚未烘焙图元」并按需补绘（参照曲面自愈思路）。

更优是从**源头去重**：切页回调记录当前页码，对「页码未变」直接 `return`（见 [List](list.md) 的应用层去重范式），
正常连点即不再触发第二条 `update_region`；只读探测作为兜底，两者叠加互不冲突。
:::

### 4. 全量 vs 增量重绘范式

| 方法 | 行为 | 适用 | 注意 |
|------|------|------|------|
| `Application::request_redraw()` | `clear()` 整帧后递归重建**所有**组件再 `present` | 首绘、resize、需整体复原 | 走全量刷新画布前，必须先 `clear_damage_rects` 复位，否则脏区外空白 |
| `Application::request_redraw_dirty()` | 不清屏，沿用上一帧像素，只重绘被 `mark_dirty` 的组件、按脏区局部提交 | 内容局部变化 | 无背景的透明组件（如 Label）增量重绘会**叠印成乱码**，此类应回退全量 |

### 5. 脏矩形局部重绘范式（`damage_rects`）

"脏"分两级、互不等同：
1. **组件级** `dirty_widgets`：决定增量路径**重画哪些 widget**。
2. **画布级** `Canvas::damage_rects`：在被标脏的画布**内部**再把绘制裁剪收窄到脏子区，配合逐图元剔除跳过子区外图元。

面向 Chart/Surface"局部变化"：`global_api::set_canvas_damage_rect(id, x, y, w, h)` 登记脏子区 + `request_redraw_dirty` 提交。
需整体复原时先 `clear_damage_rects`（或 `global_api::clear_canvas_damage_rects`）复位为整画布绘制。

### 6. 事件驱动重绘范式（鼠标交互 + 节流）

画布支持 `@mousedown` / `@mousedrag` / `@mouseup`（及 hover `@mousemove`），坐标以画布局部 `lx,ly` 经 `event.value` 下发。
高频的 `@mousedrag`/`@mousemove` 可用 DSL 属性 **`event-throttle`**（毫秒，`0`=不节流）做**前缘节流**：
超过间隔才派发一次，`@mouseup` 始终带终值补偿不丢最后位置。`@mousedown`/`@mouseup` 不节流。

### 7. 分发与只读查询范式

- **命令式分发（会标脏）**：`global_api::update_all_canvases(|c| …)` 遍历全部画布、按 `c.id` 分发绘制，内部会 `mark_dirty`。仅用于"内容已变、需重画"。
- **分发变体选型**：`update_all_canvases_incremental`（增量、不强制整帧）；`update_canvases_in_view(view_id, …)` /
  `update_canvases_in_view_incremental(view_id, …)`（限定视图，多窗口下避免误触其它窗口的画布）；返回值均为命中并标脏的画布数。
- **纯读取（不标脏）**：`global_api::read_canvas_by_id(id, |c| …)` 只读画布状态（如尺寸）。在 `on_update` 里读尺寸**必须**用它——误用 `update_all_canvases` 读尺寸会副作用标脏整块画布，引发连锁全量重绘卡顿。
- **限定视图读取**：`global_api::read_canvas_by_id_in_view(view_id, id, |c| …)`，多视图存在同名 `id` 时配合 `global_api::get_current_view_id()` 精确定位。
- **队列管理（静态层 + 叠加层）**：`canvas.shape_count()` 取快照位 → 每帧 `canvas.truncate_shapes(mark)` 砍回静态层末尾再追加叠加层，静态层 `shapes` 完全复用、免重烘焙。（`n==0` 不重置 `painted_x/y`；回到初始态请用 `clear_shapes`。）

## Canvas Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| background-color | 画布背景色 | string | 颜色值 | 无（透明） |
| border-color | 边框颜色 | string | 颜色值 | 无 |
| border-width | 边框宽度 | number (px) | — | 无（1） |
| border-radius | 边框圆角 | number (px) | — | 0 |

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
