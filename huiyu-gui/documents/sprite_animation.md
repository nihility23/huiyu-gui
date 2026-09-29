# SpriteAnimation 精灵动画

## 概述

精灵动画（SpriteAnimation）用于播放逐帧动画，支持两种模式：**精灵图模式**（一张大图按 `columns × rows` 网格切割为多帧）和**逐帧图片序列模式**（逗号分隔的多张图片路径）。可配置帧率、循环、自动播放与水平/垂直翻转。可在 `.ui` 文件中以 `SpriteAnimation`（别名 `SpriteAnim`）声明。

## 代码演示

### 精灵图模式

一张 `hero.png` 按 4 列 3 行切割，共 12 帧，以 24 FPS 循环播放。

```qml
SpriteAnimation {
    src: "assets/hero.png"
    columns: 4
    rows: 3
    total-frames: 12
    fps: 24
    loop: true
    auto-play: true
}
```

### 逐帧图片序列

```qml
SpriteAnim {
    frame-paths: "f0.png,f1.png,f2.png,f3.png"
    fps: 12
    flip-horizontal: true
}
```

## SpriteAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 精灵图路径（网格切割模式） | string | 图片路径 | 无 |
| columns / cols | 精灵图水平帧数 | number | — | 1 |
| rows | 精灵图垂直帧数 | number | — | 1 |
| total-frames / frames | 总帧数（默认 `columns × rows`） | number | — | columns*rows |
| frame-paths | 逐帧图片路径列表（逗号分隔） | string | — | 空 |
| fps | 帧率 | number | — | 12 |
| loop | 是否循环播放 | boolean | true / false | true |
| auto-play | 创建后是否自动播放 | boolean | true / false | true |
| flip-horizontal | 是否水平翻转 | boolean | true / false | false |
| flip-vertical | 是否垂直翻转 | boolean | true / false | false |

## SpriteAnimation API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_sprite_sheet(path, cols, rows, total)` | 设置精灵图模式 | — |
| `add_frame_path(path)` | 追加一帧图片（序列模式） | — |
| `set_fps(fps)` | 设置帧率（同步计算帧间隔） | — |
| `play()` / `pause()` / `resume()` / `stop()` | 播放 / 暂停 / 恢复 / 停止（回第一帧） | — |
| `goto_frame(frame)` | 跳转到指定帧 | — |
| `tick(now_ms)` | 由定时器驱动推进帧，返回帧是否变化 | `bool` |
| `is_playing()` | 是否正在播放 | `bool` |

## SpriteAnimationState

`Stopped`（停止，回到第一帧）/ `Playing`（播放中）/ `Paused`（暂停）。

::: warning 注意
- **当前渲染为占位实现**：以随帧渐变的色块 + 左下角 `F{帧号}` 文本呈现，真正的精灵图裁剪/翻转渲染尚未接入（源码中标记为 TODO）。`flip-*`、`src`、`frame-paths` 会被正确解析并影响帧推进逻辑，但暂不改变实际图像输出。
- 序列模式下 `add_frame_path` 会以列表长度覆盖 `total_frames`。
- 非循环播放到达末帧后自动进入 `Stopped`。
:::

## 相关组件

- [FrameAnimation 帧动画](frame_animation.md)
- [PropertyAnimation 属性动画](property_animation.md)
- [Image 图片](image.md)
