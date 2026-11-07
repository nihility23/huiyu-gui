# MouseArea 鼠标交互覆盖层

## 概述

`MouseArea` 仿 QML `MouseArea`：一个**本身不可见**（可选调试底色 / 边框）的矩形区域，专门**捕获并转发鼠标交互信号**，不承担绘制职责。典型用法是叠加在 `Canvas` / 内容之上（放进 `BoxLayout`——堆叠布局，两子件均 `match_parent` 即叠于同一矩形，`MouseArea` 声明在后 z 序更高、透明但拦截鼠标），由应用层 `#[callback]` 据信号维护交互状态。

与 `Canvas` 复用同一套「区域 → 局部坐标」鼠标派发机制：`@mousedown`/`@mousedrag`/`@mouseup`/`@mousemove` 的 `value` 统一为**区域左上角局部坐标** `"x,y"`（`@wheel` 额外携带增量 `"x,y,delta"`，delta 正=向上；`@click` 在抬起仍位于区域内时补发；`@doubleclick` 命中区域即触发）。`MouseArea` 结构体近似无状态，仅记录按下态与 `containsMouse` 供事件序列判定。

## 代码演示

`BoxLayout` 为堆叠布局：`Canvas` 打底绘制，`MouseArea` 透明覆盖其上捕获全部鼠标事件。

```qml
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

回调中解析局部坐标的范式：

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
    if self.dragging.get() {
        if let Some((lx, ly)) = parse_xy(event) {
            let (gx, gy) = self.grab.get();
            self.ball.set(Some((lx - gx, ly - gy)));
            self.status_label = format!("拖拽中 @ ({:.0}, {:.0})", lx, ly);
            self.repaint();   // global_api::update_all_canvases 命中 ma_canvas 重排图元（回调后自动整帧重绘）
        }
    }
}
```

交互态（小球位置 / 半径 / 是否拖拽 / 抓取偏移）直接放视图字段，用 `#[state]` 标记：
坐标元组这类既无 DSL 文本可对偶、也不满足 `FromStr + Display` 的类型，标了 `#[state]`
就会被 `#[view]` 宏的全部绑定臂跳过，于是状态跟着页面实例走（重复进入即复位），
不再需要无键 `thread_local`（见 `view/mouse_area_demo.rs`）。用 `Cell` 承载是因为
`repaint` 的绘制闭包交给全局画布遍历、闭包内不能再借用 `self`。

## MouseArea Attributes

| 参数 | 说明 | 默认值 |
|------|------|--------|
| `x` / `y` / `width` / `height` | 区域矩形（局部坐标基准；命中判定 `is_inside` 以此为准） | 布局给定 |
| `enabled` | 为 `false` 时不派发任何按下/拖拽/抬起/点击/双击/滚轮/悬停信号（QML `enabled`） | `true` |
| `hover-enabled` | 是否开启悬停信号 `@mousemove`/`@mouseenter`/`@mouseleave`（QML `hoverEnabled`） | `false` |
| `accepted-buttons` | 接受的鼠标按键 `"left"` / `"right"` / `"all"`（仅决定按下/点击/拖拽/抬起；右键恒经 `@contextmenu` 全局派发） | `"left"` |
| `event-throttle` | 高频 `@mousedrag`/`@mousemove` 前缘节流间隔（毫秒，`0`=不节流） | `0` |
| `background-color` / `border-*` | 可选调试底色/边框，用于可视化命中区域；默认完全不可见 | 空（透明） |

## MouseArea Events

事件与 QML 信号对齐：

| 事件 | QML 信号 | `event.value` |
|------|----------|---------------|
| `@mousedown` | pressed | `"x,y"` 局部坐标 |
| `@mousedrag` | positionChanged·拖拽 | `"x,y"` 局部坐标（受 `event-throttle` 节流） |
| `@mouseup` | released | `"x,y"` 局部坐标 |
| `@click` | clicked | 抬起仍位于区域内时补发 |
| `@doubleclick` / `@dblclick` | doubleClicked | `"x,y"` 命中区域即触发 |
| `@wheel` | wheel | `"x,y,delta"`（delta 正=向上） |
| `@mouseenter` / `@entered` | entered | `"x,y"`（需 `hover-enabled`） |
| `@mouseleave` / `@exited` | exited | `"x,y"`（需 `hover-enabled`） |
| `@mousemove` | positionChanged·悬停 | `"x,y"`（需 `hover-enabled`） |
| `@contextmenu` | 右键 | 恒经全局右键派发 |

- `containsMouse`（QML 同名）：进入 / 离开时分别触发 `@mouseenter`/`@mouseleave`，应用侧可据此维护高亮态。

## 可运行示例

启动中心「MouseArea 鼠标交互」卡片（`huiyu-gui-example/assets/ui/ac/mouse_area.ui` + `huiyu-gui-example/src/view/mouse_area_demo.rs`）演示了**覆盖层拖拽**（把小球拖到光标处）、滚轮缩放半径、双击复位居中、悬停进入/离开高亮描边与实时光标坐标回报。

> 与 `Canvas` 鼠标交互的区别：`Canvas` 既绘制又接收鼠标；`MouseArea` **只接收鼠标、不绘制**，适合把「交互层」与「可视内容」解耦（如覆盖在任意组件树 / 图片 / 表格上方做框选、拖放、手势热区）。改 `.ui` 资源后需 `cargo clean -p huiyu-gui-example` 强制重烤。

## 相关组件

- [Canvas 画布](canvas.md)
- [Surface 曲面](surface.md)
- [Image 图片](image.md)
