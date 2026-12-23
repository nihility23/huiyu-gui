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

### 带 slot：参数化占位

`Include` 块内除 `src` 外可写任意 `key: value`，在被引用文件文本中就地替换 `{{key}}`：

```qml
# common/setting_tab_bar.ui
HLayout {
    width: match_parent
    Button { text: "基本设置" active-value: "basic" active-group: "settab" @click: "tab_basic" }
    Button { text: "危急值维护" active-value: "{{active}}" active-group: "settab" @click: "tab_critical" }
}
```

```qml
# 各基础设置子页：一份标签栏模板，各自传入当前页高亮值
Include { src: "common/setting_tab_bar.ui" active: "critical" }
```

值的写法支持带引号字符串、裸字面量（含 `#409EFF` 颜色）、`{{view_field}}` 运行期绑定插值，
以及 `{ ... }` 子树内容槽；参数之间可用空白或逗号分隔，允许 `#` 行注释。

### 带 slot：内容插槽

把调用处的子树塞进模板的 `{{slot}}` / `{{content}}` 位置，适合统一页面骨架（页头 + 标签栏 + 正文）：

```qml
# common/setting_shell.ui
VLayout {
    width: match_parent
    Include { src: "setting_tab_bar.ui" active: "{{active}}" }
    {{content}}
}
```

```qml
# 具名内容槽（花括号配平扫描，子树内可含任意嵌套与字符串）
Include {
    src: "common/setting_shell.ui"
    active: "critical"
    content: {
        Label { text: "危急值维护正文" }
        Button { text: "新增" @click: "add_critical" }
    }
}

# 匿名内容槽简写：模板里写 {{slot}}
Include { src: "common/setting_shell.ui" active: "critical" } {
    Label { text: "危急值维护正文" }
}
```

### 条件占位：按实参选择属性片段

模板里可用 `{{if key == "value"}}...{{else}}...{{end}}` 根据实参选择文本分支（`!=` 亦可用，
`{{else}}` 可省，支持嵌套）。未命中且无 `{{else}}` 时产出空串，适合把整段属性按需开关：

```qml
# common/setting_tab_bar.ui
HLayout { width: wrap_content height: match_parent space: 8px v-align: center
    Button { text: "日志管理"
        {{if active == "log"}}font-weight: bold color: #409EFF active: true{{else}}color: #606266{{end}}
        {{if lock == "yes"}}hidden: {{sub_tabs_locked}}{{end}}
        background-color: transparent border-width: 0 border-radius: 6px width: wrap_content
        height: 32px v-align: center active-group: "settab" active-value: "log"
        :hover { color: #303133 background-color: transparent }
        :active { color: #303133 background-color: #f0f2f5 }
        @click: "tab_log"
    }
    # ...其余 6 颗按钮同理
}
```

```qml
# 各基础设置页：一行替换整条标签栏
Include { src: "common/setting_tab_bar.ui" active: "log" }
# user_manage.ui 额外开启权限隐藏（仅非当前页按钮带 hidden 绑定）
Include { src: "common/setting_tab_bar.ui" active: "user" lock: "yes" }
```

> 条件块在**文本内联前**求值，分支内未命中的 `{{view_field}}` 原样保留交宿主 View 运行期绑定；
> 未传的条件键恒为不相等（无 `{{else}}` 即整段消失），不会残留 `{{if ...}}` 或未知占位符。

## Include 属性

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 被引用文件路径（也可写 `file` / `path`） | string | 相对路径字符串 | — |
| 其它任意键 | slot 形参名，替换模板中的 `{{key}}` | string / 字面量 / `{{绑定}}` / `{ 子树 }` | — | 未传则保留原 `{{key}}` 交 View 运行期绑定 |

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
- `Include` 块体现在按花括号配平扫描（跳过字符串/反引号模板串与 `#` 注释），因此 `{ ... }`
  内容槽可包含任意嵌套子树；旧写法 `Include { src: "..." }` 完全兼容。
- slot 替换是**单遍文本替换**：未命中的 `{{key}}` 原样保留交宿主 View 运行期绑定；实参自身的
  `{{field}}` 不会被二次替换，可自然透传。slot **不跨层自动继承**，嵌套 `Include` 需显式传参。
- 内容槽文本以**宿主文件目录**为基准展开其中的 `Include`，避免相对路径漂移；依赖追踪同样覆盖
  主文件与所有被 `Include` 的文件。

## 展开时机

| 场景 | 入口 | 说明 |
|------|------|------|
| 编译期烤入 | `huiyu-gui-macros::read_ui_file` | `#[view]` 宏读 `.ui` 后展开，写入 `ui_str`；回调 handler 收集同样基于展开后内容 |
| 运行期热重载 | 生成的 `reload_ui`（经 `huiyu_gui_core::ui::expand_ui_includes`） | 读盘后再次展开，保证热重载不丢 `Include` |

核心展开函数：[`huiyu-gui-ui/src/tree/include.rs`](../../../huiyu-gui-ui/src/tree/include.rs) 的 `expand_includes`。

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

## 片段自带逻辑：共享回调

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

## TabPage src：把独立视图内联为标签页

`Include` 的展开器同时服务 `Tab` / `TabItem` 的 `src`（`view` 别名）：

```qml
Tab {
    active-value: "sys"
    TabPage { title: "用户管理" value: "user" src: "ui/user_manage" }
    TabPage { title: "系统设置" value: "sys" src: "ui/settings" }
}
```

目标 `.ui` 递归展开后内联为该页内容子树，`src` 属性被移除；路径支持 `ui/xxx`、`xxx.ui` 与相对路径，依赖追踪、循环检测与热重载同 `Include`。详见 [Tab 标签页](tab.md#业务键值隐藏绑定与视图内联)。

## 相关组件

- [Label 标签](label.md)
- [Container 容器](container.md)
- [ScrollView 滚动视图](scrollview.md)

> `.ui` 文件语法（含 Include 标签）以仓库根 `ReadMe.md` 为准。
