# PropertyAnimation 属性动画

## 概述

属性动画（PropertyAnimation）对目标控件的指定属性（x / y / width / height / opacity）在 `from` 与 `to` 之间做平滑插值过渡，可配置持续时间、缓动曲线、循环、反向等。它是**非可视组件**，由渲染管线帧同步驱动，通过 `target` 指向要动画的控件。可在 `.ui` 文件中以 `PropertyAnimation` 声明。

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
PropertyAnimation {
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

### 滚动字幕（Marquee）

把一个带背景的 `Label`（固定宽度）的 `x` 从视口右外动画到左外，配合 `loop: true` + `linear` 缓动即得循环滚动的字幕条。
当目标处于 `ScrollView`（如示例的 `content_slot`）内部时，属性动画的绝对 `x` 会被**裁剪到视口矩形**
（`[self.x, self.x + inner_width]`），两端溢出的文字自动不可见，且不会污染相邻区域。

```qml
Label {
    id: "marquee_text"
    text: "欢迎使用 huiyu-gui 属性动画滚动字幕，由 PropertyAnimation 驱动，从右侧进入向左循环滚动，溢出部分自动裁剪。"
    font-size: 18px
    color: #ffd54d
    background-color: #1f2329
    width: 900px
    height: 40px
    v-align: center
}
PropertyAnimation {
    target: "marquee_text"
    property: "x"
    # x 为绝对坐标语义：起点取视口右缘外（隐藏进入），终点取 左缘 - 文本宽（完全移出左边）
    from: 1060
    to: -680
    duration: 10000
    easing: "linear"
    loop: true
    auto-start: true
}
```

> `from`/`to` 为绝对坐标，需根据目标所在容器（如 `content_slot` 视口 `x[221,1050]`）选取，
> 使文字能完整从右侧进入、并从左侧完全退出（避免循环回到起点时文字残影）。
> DSL 数字字面量支持可选前导负号（如 `to: -680`），因此终点可取到负值以让文字完全移出视口左侧。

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
- `property` 的 `opacity`（`alpha`）**已实装**（M29·G6）：插值结果写进渲染层的透明度作用域（`ALPHA_OWN`
  唯一真源），**不是**控件字段 ⇒ 目标件与它的整棵子树一同变淡。取值支持 `0..1` 分数、`0..255` 字节
  与 `%` 三种形态，换算尺与 DSL 静态声明完全相同。详见 [Container 通用属性 opacity](container.md)。
- `duration` 为 0 时立即到达结束值。
- `reverse` 为真时以 `to → from` 方向插值。
- 缓动值别名：`width`/`w`、`height`/`h`、`opacity`/`alpha`；`ease-in-out`/`easeinout` 等两种写法均可。
- 循环播放到达终点会重置计时继续，因此循环动画**不会**触发 `@finished`。
- `x`/`y` 为**绝对坐标语义**（非相对偏移）；若目标在 `ScrollView` 内，动画矩形会被横向裁剪到视口 `[self.x, self.x + inner_width]`，移出部分不绘制（适用于滚动字幕）。若目标在顶层且移出容器，可能在相邻组件上残留拖影，位移区间应尽量落在容器内。
:::

## 相关组件

- [状态机与隐式动画 visualState](visual_state.md)（**三别**：PropertyAnimation = 时间驱动的一次性补间、按 `target` 指向它件；visual_state = 宿主按**命名状态自我切换 + 自我过渡**，无需独立驱动件）
- [FrameAnimation 帧动画](frame_animation.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
