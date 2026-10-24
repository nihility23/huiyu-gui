# Include 文件引用

## 概述

`Include` 是一个 DSL 标签，用于在 `.ui` 文件中**引用（内联）另一个 `.ui` 文件的内容**，
从而复用公共 UI 片段（页头、页脚、按钮组、表单骨架等）。它不产生任何组件节点——
展开后其内容就像直接写在当前位置一样。

展开为**纯文本替换**，在编译期由 `#[view]` 宏烤入 `ui_str` 时完成；热重载（`reload_ui`）
运行时读盘后会再次展开，因此被引用的公共文件改动也能被热重载捕获。

## 代码演示

### 基本用法（键写法）

```qml
Container {
    width: match_parent
    height: match_parent

    # src / file / path 三个键等价
    Include { src: "common/header.ui" }
}
```

### 简写（省略键）

```qml
HLayout {
    width: match_parent
    Include { "common/toolbar.ui" }
}
```

### 递归引用

被引用的文件内部可以继续 `Include` 别的文件：

```qml
# common/header.ui
VLayout {
    Include { src: "common/logo.ui" }
    Label { text: "页头标题" font-size: 20px }
}
```

## Include 属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 被引用文件路径（也可写 `file` / `path`） | string | 相对路径字符串 | — |

> 也可省略键，直接写 `Include { "path.ui" }`。

## 路径解析规则

- 路径**相对于当前 `.ui` 文件所在目录**解析（类似 C 的 `#include`）。
  例如 `assets/course/course_home.ui` 中写 `Include { src: "common/header.ui" }`，
  实际引用 `assets/course/common/header.ui`；若要引用 `assets/common/header.ui`，
  写成 `Include { src: "../common/header.ui" }`。
- 支持 `..` / `.` 相对片段。

## 约束与错误

- **循环引用**会被检测并报错（编译期直接 `compile_error!`）。
- 设有递归深度上限（`32`）作为失控兜底。
- 引用文件**缺失**同样在编译期报错。
- `Include` 块内不应再嵌套花括号（块体以首个 `}` 结束），保持 `Include { src: "..." }` 的简单形态。

## 展开时机

| 场景 | 入口 | 说明 |
|------|------|------|
| 编译期烤入 | `huiyu-gui-macros::read_ui_file` | `#[view]` 宏读 `.ui` 后展开，写入 `ui_str`；回调 handler 收集同样基于展开后内容 |
| 运行期热重载 | 生成的 `reload_ui`（经 `huiyu_gui_core::ui::expand_ui_includes`） | 读盘后再次展开，保证热重载不丢 `Include` |

核心展开函数：[`huiyu-gui-ui/src/tree/include.rs`](../../huiyu-gui-ui/src/tree/include.rs) 的 `expand_includes`。

## 典型用法：内联 `update_region` 插槽的默认首屏

把某容器作为 `update_region` 插槽的 shell 视图时，若插槽内联默认内容只是**稀疏占位**、再在 `on_render` 异步
`update_region_from_view` 换入真实页，会先空白后跳出（首帧闪烁）。将首屏真实页直接 `Include` 进插槽，**编译期**就展开、
首帧即完整：

```qml
ScrollView { id: "content_slot" width: 0 height: match_parent weight: 1
    Include { src: "overview.ui" }   # 同目录直接写文件名
}
```

> 配合要点：默认页已编译期内联，`on_render` **不应**再对同一插槽异步 `update_region` 该页（否则二次重建闪烁）。
> 改 `.ui` 后 cargo 不自动重编，需 `cargo clean -p <crate>` 强制重烤。
> 完整背景见仓库根 `ReadMe.md`「§4.4 `Include` 标签」与「§2.3 自绘组件重绘契约」。

## 相关组件

- [Label 标签](label.md)
- [Container 容器](container.md)
- [ScrollView 滚动视图](scrollview.md)

> `.ui` 文件语法（含 Include 标签）以仓库根 `ReadMe.md` 为准。
