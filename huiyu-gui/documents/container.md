# Container 布局容器

## 概述

布局容器用于组织页面上组件的排列方式。Huiyu GUI 提供 `Window`（根容器）、`HLayout` / `VLayout`（线性布局）、`BoxLayout` 等容器，配合 [ScrollView 滚动容器](scrollview.md) 构建完整页面。

## 代码演示

### Window（根容器）

整个应用的顶层容器，可包含布局、组件以及浮层类组件（`Popup` / `Dialog` 放在 `Window` 下、不随滚动偏移）。

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px
    # ... 子组件
}
```

### HLayout / VLayout（线性布局）

```qml
HLayout {                 # 水平排列；VLayout 为垂直排列
    width: match_parent
    height: wrap_content
    space: 8px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout`：子组件从左到右排列；`VLayout`：从上到下排列。
- `space`：子组件之间的间距（参与布局偏移计算）。
- `weight`：在兄弟组件中按比例分配剩余空间。

### BoxLayout

`BoxLayout` 与线性布局接口一致（`space`、`weight`、背景边框均支持），用于需要通用盒模型排列的场景。

```qml
BoxLayout {
    width: match_parent
    height: 200px
    space: 12px
    # ... 子组件
}
```

### 尺寸与单位

| 写法 | 含义 |
|------|------|
| `100px` / `100` | 固定像素（单位 `px` 可省略） |
| `match_parent` | 填满父容器（横向或纵向） |
| `wrap_content` | 按内容自适应（布局容器常用） |
| `0` + `weight` | 配合 `weight` 按比例分配剩余空间 |

## Container Attributes（通用）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| width / height | 尺寸 | — | px / match_parent / wrap_content | — |
| space | 子组件间距（仅布局容器） | number (px) | — | 0 |
| margin | 外边距 | number (px) | — | 0 |
| padding | 内边距 | number (px) | — | 0 |
| background / background-color | 背景色 | string | 颜色值 | — |
| border | 边框 | string | `"1px solid #888888"` | — |
| border-radius | 圆角半径 | number (px) | — | — |
| h-align / v-align | 子组件对齐 | string | start / center / end / stretch | — |

## 相关组件

- [ScrollView 滚动容器](scrollview.md)
- [Divider 分割线](divider.md)
