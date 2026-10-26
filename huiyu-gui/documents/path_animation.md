# PathAnimation 路径动画

## 概述

路径动画（PathAnimation）沿**声明式路径**（SVG path 或预设形状）驱动目标控件平滑运动：按弧长参数化推进、可配缓动曲线。与 [PropertyAnimation](property_animation.md) 一样是**非可视组件**（不绘制自身），由渲染管线帧同步驱动（`tick_loading_widgets` 每帧调用）。

`target` 指向目标控件的 DSL 字符串 `id`，每帧把路径采样点写为目标控件的绝对坐标。

## 代码演示

```qml
BoxLayout {
    id: "track_area"
    width: match_parent
    height: 320px
    background-color: #f5f7fa

    Button { id: "ball" text: "●" width: 28px height: 28px background-color: #409EFF border-radius: 14px }

    # 小球沿 S 形贝塞尔路径往复运动
    PathAnimation {
        target: "ball"
        path: "M 300,120 C 420,40 620,200 780,120 L 780,300 C 620,380 420,220 300,300"
        duration: 6000
        easing: "ease-in-out"
        repeat: true
        auto-start: true
    }
    # 预设圆弧路径：菱形沿整圆轨道
    PathAnimation {
        target: "ball2"
        path-preset: "arc(540,220,140,0,360)"
        duration: 5000
        easing: "linear"
        rotate-along: true
        repeat: true
    }
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/path_animation.ui`（启动中心「路径动画 PathAnimation」分类页，两条路径两种目标）。

## PathAnimation Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| target | 目标控件的 DSL `id` | string | — | — |
| path | SVG path 字符串（`M/L/C/Q/A/Z` 等命令），坐标为**绝对坐标**语义，需落在可视区内 | string | — | — |
| path-preset | 预设形状（`path` 存在时忽略本属性） | string | `line(x1,y1,x2,y2)` / `arc(cx,cy,r,startDeg,endDeg)` / `ellipse(cx,cy,rx,ry,startDeg,endDeg)` | — |
| duration | 单次运动时长 | number (ms) | — | 3000 |
| easing | 缓动曲线 | string | `linear` / `ease-in` / `ease-out` / `ease-in-out` / `out-bounce` / `in-out-cubic` | linear |
| rotate-along | 朝向是否跟随切线 | boolean | true / false | false |
| repeat | 是否循环播放 | boolean | true / false | false |
| auto-start | 创建后是否自动开始 | boolean | true / false | true |

`path` 与 `path-preset` 均缺失（或预设串非法）时回退为水平线段 `M 0,0 L 100,0`。

## PathAnimation Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @finished | 非循环模式播放到终点（状态转为 Finished）时 | — |

## 运行时方法（PathAnimation 实例）

`start()` / `stop()`（回到起点）/ `pause()` / `resume()` / `is_running()` / `is_finished()`；循环模式到达终点时自动从头重播，不派发 @finished。

::: warning 注意
- `path` 坐标是绝对坐标语义：示例嵌于右侧内容槽时，坐标需落在 content_slot 可视区内，否则目标会运动到不可见位置。
- `rotate-along` 已解析并逐帧产出切线角度（经 `PathRotation` 属性写向目标的 `set_rotation`），但当前各 Widget 的 `set_rotation` 均为默认空实现，**目标暂不会真实旋转**，仅位置生效。
- `target` 未命中任何控件 id 时本组件静默无效。
:::

## 相关组件

- [PropertyAnimation 属性动画](property_animation.md)
- [BehaviorAnimation 行为联动动画](behavior_animation.md)
- [PathLayout 路径布局](path_layout.md)
- [SpriteAnimation 精灵动画](sprite_animation.md)
