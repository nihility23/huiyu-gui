# Progress 进度条

## 概述

进度条（Progress）展示操作的进度或者完成率，支持线性方向、状态色与不确定（indeterminate）动画。

## 代码演示

### 基础用法

```qml
Progress {
    width: 200px
    height: 20px
    value: 60
    min: 0
    max: 100
    show-percentage: true
}
```

### 状态类型

`status` 决定进度条配色语义。

```qml
Progress { value: 100 status: success }
Progress { value: 70  status: warning }
Progress { value: 40  status: error }
```

### 不确定进度

不知道总进度时，开启 `indeterminate` 显示循环动画。

```qml
Progress {
    width: 200px
    indeterminate: true
}
```

### 垂直方向与自定义色

```qml
Progress {
    width: 20px
    height: 160px
    orientation: vertical
    value: 45
    fill-color: #4c8bf5
    track-color: #33333a
    bar-thickness: 12
}
```

### 百分比文字位置

`show-percentage` 打开后，`text-position` 控制文字沿主轴的位置：`start`（头部）/ `center`（居中，默认）/ `end`（尾部）。主轴随 `orientation` 切换——水平沿宽度（start=左、end=右），垂直沿高度（因自底向上填充，start=底、end=顶）。

```qml
Progress { width: 200px show-percentage: true text-position: start }
Progress { width: 200px show-percentage: true text-position: center }
Progress { width: 200px show-percentage: true text-position: end }
```

## Progress Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 当前进度值 | number | — | — |
| min / max | 取值范围 | number | — | 0 / 100 |
| show-percentage | 是否显示百分比文字 | boolean | true / false | false |
| text-position | 百分比文字位置（沿主轴，随方向切换） | string | start / center / end | center |
| indeterminate | 不确定进度动画 | boolean | true / false | false |
| orientation | 方向 | string | horizontal / vertical | horizontal |
| status | 进度状态 | string | normal / success / warning / error | normal |
| fill-color | 进度填充色 | string | 颜色值 | 按 status 取主题色 |
| track-color | 轨道底色 | string | 颜色值 | 主题色 |
| bar-thickness | 进度条粗细 | number (px) | — | — |

## 运行时方法（命令式）

| 方法 / 属性 | 说明 |
|------|------|
| `set_value(f32)` / `set_range(min, max)` | 运行期推进进度 / 改范围 |
| `set_widget_attr(id, "value", ..)` | 最常见：回调中推进进度 |
| `set_widget_attr(id, "status", ..)` | 切换 `normal`/`success`/`warning`/`error` 语义色 |
| `set_widget_attr(id, "indeterminate", ..)` | 开/关不确定动画 |

```rust
// 在回调中推进进度
reg.set_widget_attr(widget_id, "value", "80");
```

## 相关组件

- [Slider 滑块](slider.md)
- [Loading 加载中](loading.md)
