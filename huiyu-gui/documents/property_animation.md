# PropertyAnimation 属性动画

## 概述

属性动画（PropertyAnimation）对目标控件的指定属性（x / y / width / height / opacity）在 `from` 与 `to` 之间做平滑插值过渡，可配置持续时间、缓动曲线、循环、反向等。它是**非可视组件**，由渲染管线帧同步驱动，通过 `target` 指向要动画的控件。可在 `.ui` 文件中以 `PropertyAnimation`（别名 `PropAnim`）声明。

## 代码演示

### 平移动画

对 id 为 `myButton` 的控件，将其 `x` 从 0 动画到 200，耗时 500ms，缓入缓出。

```qml
PropertyAnimation {
    target: "myButton"
    property: "x"
    from: 0
    to: 200
    duration: 500
    easing: "ease-in-out"
    auto-start: true
    @finished: "on_anim_finished"
}
```

```rust
#[callback]
async fn on_anim_finished(&mut self) {
    // 动画完成后回调
}
```

### 尺寸 + 循环

```qml
PropAnim {
    target: "box"
    property: "width"
    from: 100
    to: 300
    duration: 800
    easing: "out-bounce"
    loop: true
    auto-start: true
}
```

## PropertyAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| target | 目标控件的 ui_name（id） | string | — | 无 |
| property | 要动画化的属性 | string | x / y / width / height / opacity | x |
| from | 起始值 | number | — | 0 |
| to | 结束值 | number | — | 100 |
| duration | 持续时间（毫秒） | number | — | 300 |
| easing | 缓动曲线 | string | linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic | linear |
| loop | 是否循环播放 | boolean | true / false | false |
| reverse | 是否反向（to → from） | boolean | true / false | false |
| auto-start | 创建后是否自动开始 | boolean | true / false | false |

## PropertyAnimation Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @finished | 动画完成（未循环且到达结束值）时触发 | — |

## PropertyAnimation API

| 方法 | 说明 | 返回 |
|------|------|------|
| `start()` | 开始播放（重置进度） | — |
| `pause()` / `resume()` | 暂停 / 恢复 | — |
| `stop()` | 停止并回到起始值 | — |
| `tick(now_ms)` | 帧同步驱动，插值并返回属性是否变化 | `bool` |
| `apply_to_widget(widget)` | 将当前插值应用到目标控件 | — |
| `is_running()` / `is_finished()` | 播放中 / 已完成 | `bool` |

::: warning 注意
- `property` 的 `opacity`（`alpha`）当前仅预留，`Widget` trait 暂未支持透明度，应用时无实际效果。
- `duration` 为 0 时立即到达结束值。
- `reverse` 为真时以 `to → from` 方向插值。
- 缓动值别名：`width`/`w`、`height`/`h`、`opacity`/`alpha`；`ease-in-out`/`easeinout` 等两种写法均可。
- 循环播放到达终点会重置计时继续，因此循环动画**不会**触发 `@finished`。
:::

## 相关组件

- [FrameAnimation 帧动画](frame_animation.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
