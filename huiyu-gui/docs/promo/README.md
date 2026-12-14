# Huiyu GUI —— 用 Rust 与声明式 UI，写一次，跑遍四端

> **一套 QML 风格的界面语言，一套 Rust 视图模型，编译出桌面 / Web / Android / iOS 四个平台的原生应用。**
>
> 不依赖继承、不依赖运行时解释器、不依赖第三方 UI 绑定——界面是 `.ui` 文本，逻辑是 Rust `struct`，
> 由编译期宏把两者焊在一起。79 个内置声明式组件、中文 + 英文各 103 份文档、100+ 个可运行演示页，全部来自同一套源码。

![演示：启动中心滚动 → 组件库滚动 → 逐个组件演示](huiyu-gui-demo.mp4)

> 上方视频由 `huiyu-gui-example` 实机录制：启动中心滚动浏览全部示例入口、进入全部组件库后
> 滚动展示所有组件分组与菜单分类，再逐个点击 Button / Input / Select / Slider / Image / Code /
> Link / Divider / Carousel 等 17 个组件页的真实交互。

---

## 为什么选择 Huiyu GUI

| 痛点 | Huiyu GUI 的答案 |
| --- | --- |
| 多端 UI 各写一套，逻辑重复、体验漂移 | `app_main!` 一个宏生成四端入口，视图模型共享，界面 `.ui` 四端同源 |
| 命令式拼界面啰嗦，改一行布局要重编译整包 | `.ui` 声明式描述层级与绑定，`{{表达式}}` 增量回灌，不整表重绘 |
| 传统 GUI 框架重的继承树、深的生命周期 | **无继承、组合复用**；5 个生命周期钩子，语义清晰 |
| 解释型 UI 运行时慢、包体大 | 编译期内嵌 `.ui`（`#[view]` 宏烤入），运行期零文件依赖、零 DSL 解释器 |
| 想换肤 / 做主题，牵一发动全身 | 主题字段统一，DSL 与 Rust 双通道自定义主题，运行时一键切换全量重绘 |
| 数据密集列表卡顿 | 字段级最小回灌 + 集合惰性节流 + 虚拟化基座（List / Tree / Table / GridView） |

---

## 核心特性

### 1. 声明式界面，编译期内嵌

界面用类 QML 的 `.ui` 文件描述，组件层级 + 属性 + 绑定一目了然：

```qml
Window {
    title: "示例"
    width: 800px  height: 600px
    VLayout {
        width: match_parent  height: match_parent  space: 12px
        Label { text: "你好，{{name}}" font-size: 20px }
        Input { width: match_parent placeholder: "输入…" @change: "on_input" }
        Button { text: "提交" @click: "on_submit" }
    }
}
```

`#[view("demo.ui")]` 宏在编译期把 `.ui` 内容烤进二进制并登记视图，产物不依赖运行期文件系统。

### 2. Rust 视图模型 + 强类型回调

```rust
#[view("demo.ui")]
pub struct DemoModel {
    pub name: String,
}

#[view_impl]
impl DemoModel {
    async fn on_create(&mut self) { self.name = "Huiyu".into(); }

    #[callback]
    async fn on_submit(&mut self) { /* 业务逻辑 */ }
}
```

`@click` / `@change` 等事件按方法名分发到 `#[callback]` 异步方法——UI 声明与业务实现解耦，
IDE 可跳转、可补全、类型可检查。

### 3. 表达式绑定（不是简单插值）

`{{}}` 内是单向纯函数表达式：算术、比较、逻辑（短路）、三元、括号、函数白名单：

```qml
Label {
    text: {{ok ? "状态正常" : "状态异常"}}
    color: {{ok ? "#2ecc71" : "#e74c3c"}}
}
Label { text: `共 {{total}} 项 · 已用 {{round(used / total * 100)}}%` }
```

`min max abs clamp round floor ceil sgn len upper lower trim fmt` 开箱即用；
`hidden: {{count == 0}}` 整棵子树不建件、不占位。

### 4. 79 个内置组件，覆盖完整交互面

- **基础**：Button / Label / Link / Image / Icon / Divider / Tooltip / Badge
- **布局**：HLayout / VLayout / BoxLayout / GridLayout / ScrollView / Tab / Splitter / Form / PathLayout / SwipeLayout …
- **表单**：Input / TextArea / CheckBox / Radio / Select / Cascader / TreeSelect / Switch / Slider / ColorPicker / DatePicker …
- **数据展示**：List / Tree / Table / GridView / Repeater / Carousel / Chart（19 种图表）
- **反馈与浮层**：Dialog / Drawer / Notification / Menu / ContextMenu / Progress / Mask …
- **高级**：RichEditor / Code 编辑器 / Scene3D（PBR + 着色 + 射线拾取）/ Html（内嵌 WebView）/ Video / Camera …

组件文档在 `huiyu-gui/documents/`（中文 + 英文各 103 份），属性、默认值、事件逐一核实自源码。

### 5. 四端同源，一个代码库

```rust
huiyu_gui::app_main! {
    start_view = "demo",
    configure  = crate::configure,
}
```

- **桌面**（Windows / macOS / Linux）：tiny-skia CPU 软渲 + softbuffer 呈现（macOS 默认 `MacSurface` Metal），零回归；可选 `wgpu` GPU 直出、`3d` feature
- **Web**：wasm-pack 产出 WASM，默认 WebGPU 直出，可回退 CPU 软渲
- **Android**：NDK 产出 `.so`，`android_main` 入口，真嵌 WebView、相机/音频权限
- **iOS**：`cargo hygui ios` 生成 `target/ios-bundle/` 一键包（交叉编译 `.a`），链接/签名与出 `.app`/`.ipa` 需 Mac + Xcode

资源（图片 / 字体 / 视频）由 `build.rs` 扫描 `assets/` 自动内嵌，应用侧零声明。

### 6. 主题与换肤

内置浅色 / 深色 / 灰色主题（对齐 Element Plus 取色），运行时一键切换全量重绘；
自定义主题走两条通道：

- **Rust 侧**：`register_theme("rose", build_rose_theme())` + `set_theme_by_name("rose")`
- **DSL 侧**：在 `.ui` 里声明 `Theme { name: "ocean" extends: "dark_gray" … }`，解析期自动注册

演示视频中可见浅色 → 深色 → 玫瑰的实时切换效果。

### 7. 为数据密集场景而生的虚拟化

`component/virtual_view.rs` 是全仓「滚动偏移 → 该渲染哪几行」的唯一算式，
List / Tree / Table / GridView 共用同一套可视区间计算；GridView 真实件委托档
（`delegate-mode: widgets`）只建视口内的十来格，128 条数据换数据中位从 10–16ms 降到 1–2ms。

---

## 快速上手

### 环境

- Rust 稳定版工具链（`rustup`），Windows / macOS / Linux 均可
- Web 端：`wasm-pack` + `wasm32-unknown-unknown` 目标；Android：`rustup target add aarch64-linux-android` + Android SDK（含 NDK）/ JDK 17+（`cargo-ndk` 仅可选手动链接验证）；iOS：非 Mac 侧只需 Rust 工具链即可类型检查与生成 `target/ios-bundle/`，链接/签名/出 `.app`/`.ipa` 需 Mac + Xcode

### 三步跑起来

```bash
# 1. 拉取仓库后，进入工作区
cd huiyu-gui

# 2. 运行示例（桌面，tiny-skia CPU 软渲）
cargo run -p huiyu-gui-example

# 3. 可选：GPU 直出 + 3D
cargo run -p huiyu-gui-example --features 3d
```

启动后进入「示例中心」：可切换主题、点卡片进入各演示页；
「组件示例库」按分类汇集全部 DSL 组件，点击任意条目即可联动左侧菜单查看演示。

### 自己的项目

在 crate 根放三样东西：`src/lib.rs`（`app_main!`）、`src/main.rs`（两行桌面外壳）、
`assets/xxx.ui` + `src/view/xxx.rs`（视图模型）。完整样板直接参考 `huiyu-gui-example/`。

---

## 仓库导航

| 目录 | 作用 |
| --- | --- |
| `huiyu-gui` | 门面 crate：`app_main!` 宏、四端入口转发 |
| `huiyu-gui-core` | 核心：组件工厂、事件、主题、应用、视图模型 |
| `huiyu-gui-ui` | UI 层：DSL 解析、布局、表达式求值、命中测试 |
| `huiyu-gui-graphics` | 图形抽象：`Render` / `PresentSurface` trait |
| `huiyu-gui-render-tiny-skia` | 默认 CPU 光栅后端 |
| `huiyu-gui-render-wgpu` | GPU 光栅 + swapchain + 3D 子系统 |
| `huiyu-gui-platform-*` | 桌面 / Web / Android / iOS 平台入口 |
| `huiyu-gui-designer` | `.ui` 所见即所得设计器 |
| `huiyu-gui-build` | `cargo hygui` 打包脚手架 |
| `huiyu-gui-example` | 四端共享的示例应用（`assets/ui/` 下 117 个 `.ui` 演示页） |
| `huiyu-gui/documents/` | 组件分文档（zh + en） |
| `ReadMe.md` / `ReadMe-en.md` | 完整使用手册 |

---

## 演示视频

- 文件：[huiyu-gui-demo.mp4](huiyu-gui-demo.mp4)（110 秒，1280×884，20fps）
- 内容：启动中心滚动浏览全部示例入口 → 进入全部组件库 → 右侧内容滚动展示所有组件分组 → 左侧菜单滚动展示所有分类 → 逐个点击 17 个组件页（Button / Label / Link / Input / TextArea / Select / Slider / Image / Code / Badge / Divider / PagedTable / Tab / Canvas / Chart / Carousel / Animation）→ 返回首页
- 录制方式：`huiyu-gui-example` 桌面版实机运行，ffmpeg 窗口区域录制

---

## 一句话总结

**Huiyu GUI 把「声明式界面 + 强类型业务逻辑 + 编译期内嵌 + 四端同源」装进一个纯 Rust 框架里——
写一次 `.ui` 和 `struct`，桌面、Web、Android、iOS 一起跑。**

> 详见完整手册 [`ReadMe.md`](../../../ReadMe.md) · 组件文档 [`huiyu-gui/documents/`](../../documents/) · 示例 [`huiyu-gui-example/`](../../../huiyu-gui-example/)
