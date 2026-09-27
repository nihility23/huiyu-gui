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

## Progress Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 当前进度值 | number | — | — |
| min / max | 取值范围 | number | — | 0 / 100 |
| show-percentage | 是否显示百分比文字 | boolean | true / false | false |
| indeterminate | 不确定进度动画 | boolean | true / false | false |
| orientation | 方向 | string | horizontal / vertical | horizontal |
| status | 进度状态 | string | normal / success / warning / error | normal |
| fill-color | 进度填充色 | string | 颜色值 | 按 status 取主题色 |
| track-color | 轨道底色 | string | 颜色值 | 主题色 |
| bar-thickness | 进度条粗细 | number (px) | — | — |

## Progress Methods（Rust 侧动态更新）

```rust
// 在回调中推进进度
reg.set_widget_attr(widget_id, "value", "80");
```

## 相关组件

- [Slider 滑块](slider.md)
- [Loading 加载中](loading.md)
