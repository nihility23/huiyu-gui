# FrameAnimation 帧动画

## 概述

帧动画（FrameAnimation）是一种**帧同步**驱动机制：它与渲染管线（场景图刷新周期）保持同步，在每一帧向处理器派发一次 `@triggered` 信号，用于驱动自定义动画。它本身是**非可视组件**，不绘制任何内容，仅负责"每帧给你一个信号"。`Loading`、`PropertyAnimation` 等组件内部即借助它做帧同步。

## 代码演示

### 基础用法

`running: true` 启动后，每帧触发 `@triggered` 指定的回调。

```qml
FrameAnimation {
    id: anim
    running: true
    @triggered: "on_frame_tick"
}
```

```rust
#[callback]
async fn on_frame_tick(&mut self) {
    // 每帧调用一次，可在此推进动画状态
    self.frame += 1;
}
```

## FrameAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| running | 是否运行（每帧派发触发信号） | boolean | true / false | false |

## FrameAnimation Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @triggered | 每帧触发一次（`@trigger` 为别名） | — |

## FrameAnimation API

| 方法 | 说明 | 返回 |
|------|------|------|
| `start()` | 开始运行 | — |
| `stop()` | 停止运行 | — |
| `reset()` | 重置帧计数为 0 | — |
| `tick()` | 由渲染管线每帧调用；运行中递增 `current_frame` 并返回是否需要触发回调 | `bool` |
| `is_running()` | 是否正在运行 | `bool` |

::: warning 注意
- `current_frame` 从 0 开始，运行期间每帧 +1，可作为动画相位来源。
- `tick()` 仅在 `running` 为 `true` 时返回 `true`，停止后不再触发回调。
- 该组件不可见，`width/height/x/y` 仅为满足 `Widget` trait，不影响显示。
:::

## 相关组件

- [PropertyAnimation 属性动画](property_animation.md)
- [Timer 定时器](timer.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
- [Loading 加载](loading.md)
- [Canvas 画布](canvas.md)
