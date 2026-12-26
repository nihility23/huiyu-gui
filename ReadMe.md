**简体中文** | [English](ReadMe-en.md)

<div align="center">

![Huiyu GUI — 跨平台原生自绘 GUI 框架](docs/assets/cover.png)

**27 秒交互演示：三套主题换肤 · 组件目录切换 · Slider / CheckBox / Tab / Table / 分页表格实时交互**

![Huiyu GUI 27 秒交互演示](docs/assets/demo.gif)

[▶ 下载高清演示视频（MP4）](docs/assets/demo.mp4)

# Huiyu GUI

**纯 Rust · 跨平台 · 原生自绘的声明式 GUI 框架**

一份 `.ui` 声明 + Rust 视图模型，编译到 **桌面 / Web / Android / iOS**

[![Rust 2024](https://img.shields.io/badge/Rust-2024-dea584?logo=rust)](https://www.rust-lang.org/)
[![crates.io](https://img.shields.io/crates/v/huiyu-gui.svg)](https://crates.io/crates/huiyu-gui)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE-APACHE.txt)
[![Platforms](https://img.shields.io/badge/Platforms-Desktop%20%7C%20Web%20%7C%20Android%20%7C%20iOS-6d28d9)](#渲染与平台矩阵)

</div>

---

## 这是什么

Huiyu GUI 把「界面结构」与「业务逻辑」彻底分开：界面用 QML 风格的 `.ui` 文本文件按组件层级描述，编译期内嵌进二进制；逻辑用 Rust `struct`（视图模型）编写，通过 `#[view]` / `#[view_impl]` / `#[callback]` 三个宏与 UI 关联。以**组合复用**代替继承，渲染、布局、事件循环全部自持，不依赖任何系统控件库。

核心渲染栈 **纯 Rust 自绘**：默认以 **tiny-skia** 光栅化 + **cosmic-text** 排版，配合脏矩形增量与持久画布；需要更强算力时可切换 **wgpu GPU 直出**，并可选叠加 3D 场景。核心不引入 C/FFI 绑定，一套代码即可交付四端。

## 为什么选 Huiyu GUI

| 亮点 | 说明 |
|------|------|
| **一套代码，四端原生** | `app_main!` 统一生成桌面 / Web(WASM) / Android / iOS 入口；每端独立建窗、事件循环与呈现层，平台能力经能力槽注入，业务代码无需按平台分叉 |
| **纯 Rust 原生自绘** | tiny-skia + cosmic-text + resvg 构成完整自绘栈，不套壳系统控件、不依赖 C 运行时；四端视觉一致，打包与交叉编译更轻 |
| **CPU / GPU 双路径** | 默认 CPU 软渲（脏区增量 + 行带并行光栅 + 持久画布），`wgpu` feature 一键切 GPU 直出；Web 默认 WebGPU 并可回退 tiny-skia；另有 `vello-cpu` 纯 CPU 后端 |
| **声明式 DSL + 类型安全逻辑** | `{{字段}}` / `{{表达式}}` 绑定、`$field` / `$index` 模板变量、`@click` 等异步回调；`Include` 编译期内联，支持 DSL 模板与 Rust 工厂两条自定义组件通道 |
| **开箱即用的组件与能力** | 79 个内置 DSL 标签、19 种图表、Style 样式块与 token、主题换肤、i18n、状态机与隐式动画；摄像头 / 麦克风 / 音视频 / USB / WebView 等重型能力按需 feature 开启 |

## 渲染与平台矩阵

| 平台 | 光栅化 | 呈现 | 备注 |
|------|--------|------|------|
| 桌面（Windows / macOS / Linux） | tiny-skia CPU（默认，行带并行）/ `WgpuRender` GPU（opt-in）/ `vello-cpu` | softbuffer / wgpu swapchain | 增量脏矩形 + 持久画布，默认零回归 |
| Web（wasm32） | wgpu / WebGPU（默认）/ tiny-skia（soft 回退） | Canvas | 单画布，多窗走新标签页 |
| Android | tiny-skia CPU | `AndroidSurface` 零拷贝直写 | NativeActivity 入口 |
| iOS | tiny-skia CPU | `MetalSurface`（CAMetalLayer） | 代码与打包流水线就绪，真机未全验 |

## 主题换肤

内置 `Style` 样式块与 `var(--token)` 运行期语义色板：一套色板同时驱动命名 `Theme` 与样式 token，切换皮肤时**不重建组件树**，输入、滚动、分页等状态原样保留。运行 `cargo run -p huiyu-gui-example` 即可在主题条一键切换三套内置皮肤：

![Huiyu GUI 三套皮肤对比：默认蓝 / 护眼绿 / 典雅紫](docs/assets/skins-compare.png)

**默认蓝 · `#409EFF`**

![默认蓝皮肤下的 Huiyu GUI 示例中心](docs/assets/skin-blue.png)

**护眼绿 · `#18A058`**

![护眼绿皮肤下的 Huiyu GUI 示例中心](docs/assets/skin-green.png)

**典雅紫 · `#7C5CE0`**

![典雅紫皮肤下的 Huiyu GUI 示例中心](docs/assets/skin-purple.png)

## 示例中心（启动页）

启动页本身就是一份数据驱动的综合演示：30 个示例入口以「品牌徽标头 + 主题条 + 六列圆角卡片网格」呈现，不再逐卡片手写堆叠。

- **GridLayout + Repeater**：`GridLayout { columns: 6 }` 内嵌 `Repeater { model: {{cards}} }`，一份委托模板展开 30 张卡片（字形徽标 / 标题 / 描述 /「进入 →」），按 6 列 × 5 行自动排布；
- **单一回调反查**：卡片按钮统一 `@click: "goto_card"`，通过 `global_api::repeater_item_field(event.widget_id, "target")` 反查当前项目标视图；
- **主题条同样数据驱动**：`Repeater { model: {{themes}} }` 展开三套皮肤按钮，当前皮肤带 `✓` 标记，点击反查 `skin` 字段即时换肤；
- **语义样式换肤**：卡片 / 文字 / 边框 / 按钮走 `Style` 语义 class 与 `var(--page)` 等 token，三套主题只改色板、不重建组件树。

源码见 [`huiyu-gui-example/assets/ui/ac/launcher.ui`](huiyu-gui-example/assets/ui/ac/launcher.ui) 与 [`huiyu-gui-example/src/view/launcher.rs`](huiyu-gui-example/src/view/launcher.rs)。

## 30 秒上手

**1）依赖门面 crate：**

```toml
[dependencies]
huiyu-gui = "0.1"
```

**2）应用入口（`src/lib.rs`，四端统一）：**

```rust
pub mod view;   // 内含 #[view("zoo.ui")] 视图模块

huiyu_gui::app_main! {
    start_view = "zoo",   // 与 #[view("zoo.ui")] 的视图名对应
}
```

桌面 `src/main.rs` 只需一行，Web / Android / iOS 入口由宏自动生成：

```rust
huiyu_gui::app_main_bin!(my_app);
```

**3）视图模型（`src/view/zoo.rs`）：**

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

**4）界面声明（`assets/zoo.ui`）：**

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
        Label  { text: {{title}} font-size: 20px }
        Button { text: "点我" @click: "on_click" }
    }
}
```

**5）运行内置示例：**

```powershell
cargo run -p huiyu-gui-example
```

## 可选能力（Cargo Features）

| Feature | 作用 |
|---------|------|
| `wgpu` | 桌面切到 GPU 直出（`WgpuRender` + `GpuPresent`） |
| `3d` | 在 GPU 输出上叠加 `Scene3D` PBR 场景（桌面） |
| `tiny-skia` / `vello-cpu` | CPU 光栅后端；`tiny-skia` 亦作 Web 的 soft 回退 |
| `hy-par-raster` | 行带并行光栅化（桌面默认开启，运行期 `HYGUI_PAR_RASTER=0` 可 A/B） |
| `camera` / `audio` / `video` | 摄像头采集与录像、音频播放/麦克风、H.264/VP9/MJPEG 解码 |
| `webview` / `preview` | 系统 WebView 嵌入、PDF/Word/Excel/Markdown 文档预览（桌面） |

关闭的 feature 不参与编译，对应组件仍可解析与布局，只降级为占位。

## 工作区结构

应用侧只需依赖门面 crate `huiyu-gui`；框架按职责拆分：

| crate | 职责 |
|-------|------|
| `huiyu-gui` | 门面 crate，统一导出与 `app_main!` |
| `huiyu-gui-core` / `huiyu-gui-ui` | 核心运行时（应用/窗口/组件/事件）与 DSL 解析、布局求解、组件工厂 |
| `huiyu-gui-macros` | `#[view]` / `#[view_impl]` / `#[callback]` / `app_main!` 过程宏 |
| `huiyu-gui-graphics` | `Render` / `PresentSurface` 图形抽象 |
| `huiyu-gui-render-tiny-skia` / `-wgpu` / `-vello-cpu` | CPU / GPU / vello CPU 三档光栅后端 |
| `huiyu-gui-platform-desktop` / `-web` / `-android` / `-ios` | 四端建窗、事件循环与平台能力接入 |
| `huiyu-gui-common` / `huiyu-gui-build` | 共享原语与打包工具 |
| `huiyu-gui-example` / `huiyu-gui-designer` | 实机示例集与可视化设计器 |

## 文档与示例

- [组件使用手册全文](huiyu-gui/documents/zh/handbook.md) —— 组件索引、`.ui` 语法、数据绑定、事件与回调、布局、动画、打包发布
- [文档首页 / 总览](huiyu-gui/documents/zh/index.md) · [组件分文档索引](huiyu-gui/documents/zh/SUMMARY.md)
- [运行期开关（环境变量）参考手册](huiyu-gui/documents/zh/environment_variables.md) · [样式与主题](huiyu-gui/documents/zh/style.md)
- [Surface / Camera / GPU 使用说明](huiyu-gui/documents/zh/surface.md)
- [English README](ReadMe-en.md) · [English handbook](huiyu-gui/documents/en/handbook.md)
- [内置示例源码](huiyu-gui-example/src/view/) · [示例 `.ui` 资源](huiyu-gui-example/assets/)

## 许可

**Apache-2.0** —— 详见 [LICENSE-APACHE.txt](LICENSE-APACHE.txt)。

## 注意事项

### Html / WebView 网页显示不出来，或进入 Html 页时窗口卡住

**原因**：Windows 桌面端 Html 由系统 WebView2 渲染，属于多进程架构。若宿主进程链不允许 Chromium 创建 `renderer` 子进程（常见于 Git Bash、受限沙箱终端，或 EDR / DLP / WDAC 拦截），WebView2 的 browser 进程能起来但网页不会加载，wry 等待初始化回调会阻塞主线程，表现为空白或整窗卡死。这通常是启动环境/安全策略限制，而非框架代码或 WebView2 缺失。

**解决办法（按顺序尝试）**：

1. **换允许的启动链（最常见、最有效）**：从 **IDE 的 Run 配置 / PowerShell / cmd** 启动，不要用 Git Bash 或带沙箱的终端工具。
   ```powershell
   cargo run -p huiyu-gui-example
   ```
   或运行已构建的可执行文件：`.\target\debug\huiyu-gui-example.exe`。
2. **确认 WebView2 Runtime 已安装**：Win10/11 通常预装；若缺失，从微软官网安装 Microsoft Edge WebView2 Runtime（Evergreen）。
3. **放行 WebView2 子进程**：若仍空白，在安全软件/沙箱策略中允许 `msedgewebview2.exe` 及其子进程（renderer、gpu-process、utility/network、crashpad-handler），**不要向这些进程注入 DLL**；保留 WebView2 运行时目录的默认 ACL 与 LowIL 标记，以及应用用户数据文件夹（`<exe>.exe.WebView2`）的默认 ACL（LowIL / AppContainer 进程需能读取执行运行时、写入该文件夹）。
4. **不要以 SYSTEM / Windows 服务运行**：WebView2 不支持 Session 0，须在登录用户的交互会话中以标准用户权限运行。
5. **确认 `webview` feature 已开启**：未开启时 Html 只显示占位底色，属预期降级。

**验证是否修好**：在任务管理器中查看 `huiyu-gui-example.exe` 下是否出现带 `--type=renderer` 参数的 `msedgewebview2.exe` 子进程；有则网页可正常渲染。也可查看事件查看器（应用程序/系统日志）中 WDAC、AppLocker、受控文件夹访问或 DLP 的拦截记录，以及 `<exe>.exe.WebView2\EBWebView\Crashpad\reports\` 下的崩溃转储。

**兜底保护**：框架内置 **10 秒创建超时**，受限环境下最多停顿 10 秒即中止创建、恢复响应，并提示「网页加载失败：WebView 创建超时或系统 WebView 不可用」；同一组件在重新进入页面前不会反复重试。看到该提示时，按上述 1～4 项排查启动环境。

**Web（wasm）端说明**：Html 降级为 `<iframe>`，目标站点若设了 CSP `frame-ancestors`（如百度）会拒绝嵌入而显示空白，属预期行为，可换成允许嵌入的地址验证。
