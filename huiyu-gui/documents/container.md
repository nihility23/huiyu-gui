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

#### 无边框窗口（`borderless`）

在 Window 根声明 `borderless: true`（别名 `frameless`，等价 `decorations: false`），**建窗时**移除系统标题栏与边框装饰。无边框后窗口的移动与关闭需自绘标题栏并经 API 自理：

```qml
Window {
    title: "无边框窗口"
    borderless: true            # 别名 frameless；等价 decorations: false
    width: 720px
    height: 460px

    BoxLayout {                 # 自绘标题条：内容层 + 拖动捕获层叠放
        width: match_parent
        height: 48px
        HLayout {
            width: match_parent height: match_parent
            Label { text: "按住此条可拖动" width: 0 weight: 1 }
            Button { text: "✕" @click: "on_close_click" }
        }
        MouseArea {             # 只盖标题条左侧，避开 ✕ 按钮
            width: 420px height: 48px
            @mousedown: "on_titlebar_mousedown"
        }
    }
}
```

```rust
#[callback] async fn on_close_click(&mut self) {
    Application::close_current_window();  // 主线程销毁窗口；末窗则退出应用
}
#[callback] async fn on_titlebar_mousedown(&mut self, _event: &Event) {
    Application::drag_current_window();   // 系统级拖动（Windows/macOS/X11 有效）
}
```

窗口操作 API（`Application` 关联函数，任意线程可调、内部回投 winit 主线程执行）：

| API | 说明 |
|------|------|
| `close_window(window_id)` | 关闭指定 ID 窗口；桌面端在主线程走与点击系统关闭按钮一致的销毁流程 |
| `close_current_window() -> bool` | 关闭当前活跃窗口（优先焦点窗，无焦点回退首窗） |
| `drag_window(window_id)` | 对指定窗口发起系统级拖动，需处于鼠标按下上下文 |
| `drag_current_window() -> bool` | 拖动当前活跃窗口，配合无边框自绘标题栏的 `@mousedown` |
| `set_window_icon(window_id, path)` | 运行时替换指定窗口的标题栏 / 任务栏图标（`path` 为资源路径，空/加载失败则清除回默认） |
| `set_current_window_icon(path) -> bool` | 替换当前活跃窗口的图标 |
| `set_default_window_icon(path)` | 设置**全局默认图标**（一般在 `configure` 调一次）：此后建窗时凡 DSL 未声明 `icon` 的窗口都沿用它；已声明 `icon` 的窗口以自身为准 |

> 💡 图标也可**声明式**指定：`Window { icon: "资源路径" }`，建窗时即应用（Windows 下替换任务栏默认图标）。`icon` 经 `asset_image::load_rgba` 解码为 RGBA8，支持 PNG/JPG 等；路径为空或解码失败则保留系统默认图标，不影响建窗。运行时替换仅在桌面端生效（Web/Android 无系统任务栏图标概念，静默忽略）。


> ⚠ 无边框属系统窗口装饰，**仅建窗时生效**：须经 `navigate_to_view` 以 Window 根视图另开新窗；原地导航（`navigate_to_view_in_place`）复用旧窗口，边框配置不会应用。可运行演示见示例应用 `ac/borderless_window`（启动中心「无边框窗口」卡片）。**Android 单窗口**：`Window` 根导航也走原地替换（不建新窗），且 Android 本身无系统窗口装饰概念，`borderless` 不适用（界面恒为全屏 Activity）。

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
