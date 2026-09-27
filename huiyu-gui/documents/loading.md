# Loading 加载中

## 概述

加载中（Loading）用于区块内容加载时的占位指示，避免用户以为页面无响应。

## 代码演示

### 基础用法

```qml
Loading {
    width: 60px
    height: 50px
    size: medium
    show-text: false
}
```

### 带文字的加载

```qml
Loading {
    width: 120px
    height: 60px
    size: large
    text: "Loading..."
    show-text: true
    color: #4c8bf5
}
```

## Loading Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| size | 尺寸 | string | small / medium / large | medium |
| text | 加载文字 | string | — | — |
| show-text | 是否显示加载文字 | boolean | true / false | — |
| color | 指示器颜色 | string | 颜色值 | 主题色 |

## 相关组件

- [Progress 进度条](progress.md)
- [Notification 通知](notification.md)
