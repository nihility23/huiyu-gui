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

## 片段自带逻辑：共享回调（M63·H23）

`Include` 只做**文本内联**、不带逻辑：片段 `.ui` 里写的 `@click: "mc_close"` 会被登记进**宿主视图**的
回调路由表（见上表「回调 handler 收集同样基于展开后内容」），而派发末端只有宿主 `#[view_impl]` 宏
生成的分派臂那一种可执行体。宿主没实现同名 `#[callback]` 方法时，事件就是「发出来了没人接」——
过去连日志都不打，于是 N 个宿主各抄一份逐字同形的转发壳，片段「只维护一处」的初衷在此环被拆回 N 处。

框架因此开了一条**跨视图共享**的回调通道：片段自带的逻辑写在宿主之外，按 handler 名**登记一次**，
宿主不实现该名字时框架自动回落执行它。

```rust
use huiyu_gui::core::event::Event;
use huiyu_gui::core::ui::view::View;
use huiyu_gui::core::event::callback::SharedCallback;
use huiyu_gui::core::common::global_api;

/// 片段 `common/message_center.ui` 里 `@click: "mc_close"` 的实现（与宿主无关）。
struct McClose;

#[huiyu_gui::core::async_trait::async_trait]
impl SharedCallback for McClose {
    async fn handle(&self, _view: &mut dyn View, _event: &Event) {
        message_center::close().await;
    }
}

// configure / 装配期登记一次，之后 9 个宿主页都不必再抄 `mc_close` 转发壳
global_api::register_global_callback("mc_close", std::sync::Arc::new(McClose));

// 只有一行、无需 await 的逻辑可直接用闭包形态
global_api::register_global_callback_fn("mc_toggle", |view, _event| {
    view.set_field("mc_open", "false");
});
```

派发规则（三级回落，实现在 `WidgetFactory::invoke_callback`）：

1. **宿主自己实现了**同名 `#[callback]` 方法 ⇒ 走宿主，共享实现不会劫持它。判定依据是宏据
   `#[callback]` 方法名生成的 `CallbackHandler::handles_callback`（未标宏注解的视图落回默认 `false`）。
2. 宿主没实现、共享表里有该名字 ⇒ 把**宿主视图本身 + 原始事件**交给共享实现执行。
3. 两边都没有 ⇒ 仍按原路落进宏的兜底臂，并输出一条**按 `(view_id, handler 名)` 去重**的 `warn!`，
   带上 `(widget_id, EventType)`、该视图已登记的路由条数与共享表条数。

> ⚠ 与 `register_global_shortcut` 的分工：那条只把 `combo → handler 名` 灌进各视图的路由表，
> 末端照旧解析到**宿主方法**；本条换掉的正是那个末端（名字可以不对应任何宿主方法）。
>
> ⚠ 命名建议给片段自带的 handler 加前缀（`mc.` / `common.`）。表是**进程级、按名字逐字匹配**的：
> 名字恰好撞上一个「本该由宿主实现却漏写了」的方法时，共享实现会把它接走 —— 那会掩盖一个真 bug。
>
> ⚠ 共享实现只拿到 `&mut dyn View`，**拿不到宿主具体类型**。要读写宿主状态请走 `View` 已有的泛型
> 出口（`set_field` / `get_field` / `get_field_any`）；需要宿主专有行为时，那个名字就留给宿主的
> `#[callback]` 方法（规则 1 天然优先）。
>
> ⚠ **不**在「路由表里根本查不到这个 `(widget_id, event_type)`」时告警：`dispatch_event` 返回 `false`
> 的语义是「该件未注册这一事件的回调」，调用方据此**继续向上冒泡**（子件没绑 click 就交给父容器），
> 那是正常语义；在此 `warn!` 会被 hover / move 一类每帧都来的事件刷屏。

## 相关组件

- [Label 标签](label.md)
- [Container 容器](container.md)
- [ScrollView 滚动视图](scrollview.md)

> `.ui` 文件语法（含 Include 标签）以仓库根 `ReadMe.md` 为准。
