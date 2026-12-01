# Huiyu GUI

> 一个用 **Rust** 编写、以 **QML 风格 `.ui` 声明式 DSL** 描述界面的跨平台 GUI 框架。
> 一份 UI 声明 + Rust 视图模型，即可编译到 **桌面 / Web(WASM) / Android / iOS** 四端运行。

---

## 这是什么

Huiyu GUI 把「界面结构」与「业务逻辑」清晰分离：

- **界面**用 `.ui` 文本文件按组件层级嵌套描述（类似 QML），编译期由 `#[view("xxx.ui")]` 宏内嵌进二进制。
- **逻辑**用 Rust `struct`（视图模型 View Model）编写，通过 `#[view]` / `#[view_impl]` / `#[callback]` 三个宏与 UI 关联。
- **数据与事件**靠绑定打通：`{{字段}}` / `{{表达式}}` 绑定模型、`$字段` / `$index` 列表模板变量、`@click` / `@change` 等指向 Rust 异步回调。
- **架构**不做继承，走**组合复用**；渲染基于 tiny-skia（CPU 软渲，默认零回归），桌面/Web 可选启用 **wgpu GPU 直出**；核心遵循「**零 C/FFI**」铁律。

框架自带 **50+ DSL 组件**、布局系统、动画驱动模型、主题系统、国际化、设置持久化，以及摄像头 / 麦克风 / 网络 / USB / 富文本 / 图表 / 3D 等能力，覆盖从常规表单到多媒体应用的场景。

---

## 核心特性

| 方向 | 能力 |
|------|------|
| 声明式 UI | QML 风格 `.ui` DSL、组件层级嵌套、编译期内嵌资源 |
| 视图模型 | `#[view]` 结构体绑定 `.ui`、`#[callback]` 异步事件回调、五段生命周期钩子 |
| 数据绑定 | `{{字段}}` 模型绑定、`{{表达式}}`（算术/比较/三元/函数白名单/模板混排）、`if/else-if/else` 条件分支 |
| 布局 | `HLayout`/`VLayout`/`BoxLayout`/`GridLayout`、`weight` 弹性分配、`justify`/`gravity` 对齐、`flex-wrap` 换行、`FloatLayout` 绝对坐标与百分比 |
| 动画 | 属性动画 / 行为联动动画 / 路径动画 / 帧动画 / **状态机与隐式动画** |
| 渲染 | CPU 软渲（脏矩形增量 + 持久画布）；GPU 直出（`wgpu`/`3d` feature 门控）；渲染分辨率封顶 |
| 跨端一致 | 桌面 / Web / Android / iOS 四端统一入口宏 `app_main!`、平台能力槽抽象 |
| 应用级 | i18n、设置持久化、命令行参数与单实例、无障碍查询（数据面）、全局快捷键 |
| 硬件/媒体 | 摄像头采集与录像、麦克风、网络状态、USB、音频/视频、WebView 嵌入 |

---

## 支持平台

| 平台 | 光栅 | 呈现 | 备注 |
|------|------|------|------|
| 桌面（Win/mac/Linux） | tiny-skia CPU（默认）/ `WgpuRender` GPU（opt-in） | softbuffer / wgpu swapchain | 默认零回归，脏区局部提交 |
| Web（wasm32） | wgpu 默认（WebGPU）/ tiny-skia（soft 回退） | canvas | 单画布，多窗走新标签页 |
| Android | tiny-skia CPU | `AndroidSurface` 零拷贝直写 | 单窗口（`Window` 根也原地替换） |
| iOS | tiny-skia CPU | `MetalSurface`（CAMetalLayer） | 代码与打包流水线就绪，真机未全验 |

---

## 工作区结构

框架按职责拆成多个 crate，应用侧只需依赖门面 crate `huiyu-gui`：

| crate | 职责 |
|-------|------|
| `huiyu-gui` | 面向用户的**门面 crate**，统一导出与 `app_main!` 宏 |
| `huiyu-gui-core` | 应用/窗口/组件/事件/操作的**核心运行时**（`create_widget`、`EventType`、`render_dirty_window`） |
| `huiyu-gui-ui` | 组件工厂、布局求解（`locate.rs`）、DSL 解析产物 |
| `huiyu-gui-macros` | 过程宏 `#[view]` / `#[view_impl]` / `#[callback]` / `app_main!` |
| `huiyu-gui-graphics` | `Render` / `PresentSurface` 等图形层抽象 |
| `huiyu-gui-render-tiny-skia` / `-wgpu` / `-vello-cpu` | 三档光栅后端（CPU / GPU / vello CPU） |
| `huiyu-gui-platform-desktop` / `-web` / `-android` / `-ios` | 各端建窗、事件循环与平台能力接入 |
| `huiyu-gui-common` | 跨 crate 共享的错误、工具、资源、i18n、设置原语 |
| `huiyu-gui-designer` | 可视化**设计器**（工作台 / 画布 / 项目管理） |
| `huiyu-gui-example` | **实机示例集**（含「组件示例库」`ac/all_components`） |
| `huiyu-gui-build` | 打包工具（Android / Web 产物流水线） |

---

## 快速开始

**1）应用入口（`src/lib.rs`，四端统一）：**

```rust
pub mod view;   // 内含 #[view("zoo.ui")] 视图模块

huiyu_gui::app_main! {
    start_view = "zoo",   // 与 #[view("zoo.ui")] 的视图名对应（启动页）
}
```

**2）视图模型（`src/view/zoo.rs`）：**

```rust
#[view("zoo.ui")]
pub struct ZooModel {
    pub title: String,          // 可被 {{title}} 绑定
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    async fn on_create(&mut self) { self.title = "Hello Huiyu GUI".into(); }

    #[callback]                 // 供 UI 的 @click 引用
    async fn on_click(&mut self) { /* 业务逻辑 */ }
}
```

**3）界面声明（`assets/zoo.ui`）：**

```qml
Window {
    title: "示例"
    width: 480
    height: 320
    VLayout {
        width: match_parent
        height: match_parent
        space: 12px
        padding: 24px
        Label { text: {{title}} font-size: 20px }
        Button { text: "点我" @click: "on_click" }
    }
}
```

**4）运行（桌面）：**

```powershell
cargo run -p huiyu-gui-example
```

> 完整的入口展开规则、GPU feature 装配、四端打包步骤见总手册
> [ReadMe.md · 快速开始](../../../ReadMe.md#3-快速开始) 与 [§10 打包发布](../../../ReadMe.md#10-打包发布)。

---

## 文档导航

- **组件总索引与全部说明** → 左侧目录（[完整索引见 ReadMe §2](../../../ReadMe.md#2-组件总索引)）
- [应用入口 application](application.md) · [组件工厂 widget_factory](widget_factory.md) · [通用属性 universal_attributes](universal_attributes.md)
- [布局属性 layout](layout.md) · [容器与布局 container](container.md) · [表达式绑定 binding_expression](binding_expression.md) · [条件分支 conditional_branch](conditional_branch.md)
- [国际化 i18n](i18n.md) · [设置持久化 settings](settings.md) · [自定义组件 custom_component](custom_component.md)
- [界面自动化 ui_automation](ui_automation.md) · [无障碍 accessibility](accessibility.md) · [权限 permissions](permissions.md)

> 权威事实源：DSL 组件构造见 `huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `create_widget`，
> 事件见 `huiyu-gui-core/src/event/event.rs` 的 `EventType`。全部属性、默认值、事件均逐一核实自源码。
> 可直接运行的示例见仓库内 `huiyu-gui-example/`（启动中心 `ac/launcher` → 组件示例库 `ac/all_components`）。

---

## 许可

**Apache-2.0**（声明于工作区根 `Cargo.toml` 的 `workspace.package.license`）。
