# Container 布局容器

## 概述

布局容器用于组织页面上组件的排列方式。Huiyu GUI 提供 `Window`（根容器）、`HLayout` / `VLayout`（线性流式）、`BoxLayout` / `FrameLayout`（叠放）、`GridLayout`（网格）五类容器，配合 [ScrollView 滚动容器](scrollview.md) 构建完整页面。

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
| `get_default_window_icon() -> String` | 读取当前全局默认图标路径；空串表示未设置（经 `global_api` 调用） |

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

### BoxLayout（堆叠布局）

`BoxLayout` 是**叠放**容器，不是线性流式布局：所有非浮层子件占据同一块可用区域，各自按 `h-align` / `v-align` 定位（容器级值作为默认，子件自身声明可覆盖），按 `.ui` 声明顺序绘制，**后声明者覆盖在上层**。它**不消费** `space` / `weight`，也不按行/列推进。

```qml
BoxLayout {
    width: match_parent
    height: 200px
    h-align: center          # 容器级默认；子件可各自覆盖
    v-align: center

    Image { src: "assets/image/b.png" width: 120px height: 90px }
    Label { text: "居中叠放" font-size: 16px }   # 绘制在 Image 之上
}
```

### FrameLayout（叠放，等价 BoxLayout）

`FrameLayout` 与 `BoxLayout` 同义（源码中直接委托 box 布局）：子件全部叠放在容器内，按 `h-align` / `v-align` 对齐（默认左上角），后声明者在上层。保留该标签只为兼容旧 `.ui`，新页面建议直接用 `BoxLayout`。

### GridLayout（网格布局）

按**行优先**把非浮层子件填进等宽等高单元格；单元格尺寸缺省时由容器尺寸等分：

```qml
GridLayout {
    width: match_parent
    height: 240px
    columns: 3          # 别名 cols；不写且未给 rows 时 = 子件数（即单行）
    space: 8px          # 别名 gap / spacing
    # column-width / col-width、row-height 可固定单元格尺寸（缺省按容器等分）

    Button { text: "1" }
    Button { text: "2" }
    Button { text: "3" }
    Button { text: "4" }
}
```

- 单元格宽 = `(可用宽 - space×(列数-1)) / 列数`，高同理；`column-width` / `row-height` > 0 时改用固定值。
- 只给 `rows` 时列数 = `ceil(子件数 / rows)`；两属性同给时 `columns` 决定列数、`rows` 直接生效（超出 `rows` 的子件继续往下排）。
- 浮层子件（`Popup` / `Dialog` 等）**不参与网格**，走自身 `x` / `y` 定位。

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
| space | 子组件间距（`HLayout` / `VLayout` / `GridLayout`；`BoxLayout` 不消费） | number (px) | — | 0 |
| columns / cols | `GridLayout` 列数 | number | — | 0（= 子件数，单行） |
| rows | `GridLayout` 行数 | number | — | 0（按列数反推） |
| column-width / col-width | `GridLayout` 固定列宽 | number (px) | — | 0（等分容器宽） |
| row-height | `GridLayout` 固定行高 | number (px) | — | 0（等分容器高） |
| margin | 外边距 | number (px) | — | 0 |
| padding | 内边距 | number (px) | — | 0 |
| background / background-color | 背景色 | string | 颜色值 | — |
| border | 边框 | string | `"1px solid #888888"` | — |
| border-radius | 圆角半径 | number (px) | — | — |
| box-shadow | 阴影（多层圆角矩形叠加的软阴影，绘于背景之下，只余外偏移/模糊晕环可见） | string | `"偏移X 偏移Y [模糊] [扩散] [颜色]"`，数值可省 `px` 后缀，颜色支持 `#rrggbb` / `rgba(...)` 等；缺省半透黑 | —（无阴影） |
| h-align / v-align | 子组件对齐：`BoxLayout` / `FrameLayout` 为叠放定位，`HLayout` / `VLayout` 为交叉轴对齐 | string | h：left / center / right；v：top / center / bottom | h: left，v: top |

## 相关组件

- [ScrollView 滚动容器](scrollview.md)
- [PathLayout 路径布局](path_layout.md)
- [Divider 分割线](divider.md)
