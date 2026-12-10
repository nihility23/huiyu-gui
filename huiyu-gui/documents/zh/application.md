# Application 应用与窗口管理

## 概述

`Application` 是 huiyu-gui 的**应用单例**，负责事件循环、窗口集合、主题、导航、重绘与通知等应用级控制。
它是 `tokio` runtime + `winit` 事件循环的宿主：`exec()` 内部构建 `EventLoop`、起异步 UI 消息循环，
并注册通知 / Loading 定时器。

- 定义：[`huiyu-gui-core/src/app/app.rs`](../../../huiyu-gui-core/src/app/app.rs) 的 `pub struct Application`
- 导入：`use huiyu_gui_core::app::app::Application;`，公开门面 `use huiyu_gui_core::common::global_api;`
- 单例：`Application::new()` 首次创建；外部取单例用 `global_api::get_instance()`（`Application::get_instance`
  已降级为 `pub(crate)`，仅 core 内部使用）。实例方法多在 `&self` / `&mut self` 上，即
  `global_api::get_instance().xxx()`；静态方法（窗口查询、通知）也统一经 `global_api` 门面调用。

```rust
let app = Application::new();
app.set_start_view("ac/launcher");
app.run();   // 阻塞直到所有窗口关闭
```

---

## 1. 单例与生命周期

| 方法 | 签名 | 说明 |
|------|------|------|
| `new` | `pub fn new() -> &'static mut Self` | 创建或获取应用单例（`Once` 保证只初始化一次）。 |
| `get_instance` | `pub(crate) fn get_instance() -> &'static mut Self` | 获取已初始化的单例（必须在 `new()` 之后调用）。对外经 `global_api::get_instance()`（签名相同）。 |
| `exec` | `pub fn exec(&'static mut self)` | 启动事件循环，**阻塞**直到所有窗口关闭。内部建 `EventLoop`、起 UI 消息循环与定时器。 |
| `run` | `pub fn run(&'static mut self)` | 语义入口，内部直接调用 `exec()`。 |

## 2. 配置（须在 `run()` 之前调用）

| 方法 | 签名 | 说明 |
|------|------|------|
| `set_start_view` | `pub fn set_start_view(&mut self, ui_name: &str)` | 设置启动视图（`.ui` 名，不含扩展亦可）。 |
| `start_guarded` | `pub fn start_guarded(&mut self, main_ui: &str, guard_ui: &str)` | 起窗即挂一层模态引导：主视图先建、`guard_ui` 自动浮起。见 §2.3。 |
| `set_theme` | `pub fn set_theme(&mut self, theme: Theme)` | 设置全局主题实例。 |
| `set_theme_type` | `pub fn set_theme_type(&mut self, theme_type: ThemeType)` | 按预设类型设置主题。 |

### 2.1 视图的两轴名字：`view_name` 与 `ui_name`

每个运行期视图（`ViewInfo`）同时挂两个名字，**只有一根轴能用来寻址**：

| 轴 | 内容 | 用途 |
|----|------|------|
| `ui_name` | 来源 `.ui` 路径，**不含 `.ui` 后缀**（如 `ui/login`） | 唯一的寻址键：`navigate_to_view`、常驻层保留名单（`retain_persistent_on` / `exclude_persistent_on` 及其 `*_on_window` 变体）、按名开关的浮层与表单 API |
| `view_name` | 展示名：`Window` 根取 `title`，非 `Window` 根取 `.ui` 名 | 日志 / 调试 / 标题类展示，**不参与**按名寻址 |

启动窗的内容视图也必须按 `.ui` 路径登记 `ui_name`。此前各平台建窗时把**窗口标题**同时填进了两根轴，
于是启动页成了唯一一处「名单写对了却不生效」的界面——业务只能把标题串也塞进名单来绕（例如
`exclude_persistent_on(&["ui/login", "心电信息管理系统"])`）。现在 `WindowDefinition` 带上来源 `.ui` 名
（由 `locate_multi_window` 产出后由各平台 `load_ui` 盖印，因为「来自哪个文件」不属于 DSL 内容），
建窗时统一经 `WindowDefinition::view_ui_name()` 取用：

```rust
// 启动页 login.ui（根为 Window，title: "心电信息管理系统"）——现在只需写 `.ui` 名
WidgetFactory::exclude_persistent_on(&["ui/login"]);
```

| 写法 | 改造前 | 改造后 |
|------|----------|----------|
| 名单写 `"ui/login"` | 启动页**不命中**（登记的是标题） | 命中 |
| 名单写 `"心电信息管理系统"`（标题） | 命中 | **不命中**（标题不再是寻址键） |
| 改 `.ui` 里的 `title` | 名单跟着一起失效 | 无影响 |
| 拿不到来源 `.ui` 名的调用点 | —— | `view_ui_name()` 回落 `title`，行为与改造前一致（零回归） |

边界提醒：

- `.ui` 名以 `#[view("x.ui")]` 宏的注册名为准（宏内已 `strip_suffix(".ui")`），**框架不做后缀归一化**——名单里多写一个 `.ui` 就是不命中。
- 多 `Window` 根的一个 `.ui`（一次产出多条窗口定义）里，每条定义都盖印同一个来源名 ⇒ 它们的启动视图共用该 `ui_name`；要区分请给各窗不同的 `.ui` 文件。
- 原地导航（`navigate_to_view_in_place`）建出的视图本来就按 `.ui` 名登记，与本节口径一致；改造只补齐了启动路径这条偏差。

> 常驻层（Rail）的门控语义见 [WidgetFactory 视图与组件工厂](widget_factory.md)；门控链为
> `WidgetFactory::view_ui_name(view_id)` → `is_persistent_retained_for_view(window, view_id)`。
> 回归用例：`huiyu-gui-ui` 的 `tree::locate::tests::window_definition_ui_name_prefers_source_over_title`（生产端：盖印/回落），
> `huiyu-gui-core` 的 `ui::persistent_layer::tests::startup_view_gate_addresses_content_by_source_ui_name`（消费端：名单按 `.ui` 路径命中启动页）。

### 2.2 页面自述常驻层开关：门控两层 → 三层 → 四层 → 数据驱动

§2.1 把「名单写什么才能命中」钉对了，但没回答「谁来写这份名单」。常驻层登记后**默认对所有窗口、
所有界面叠加**，关掉它只有四道口，分别对应 `ui::persistent_layer::is_retained_for(window, content_ui_name)`
里按序短路的四层（前一层命中即返回，不再往下）：

| 层 | 入口 | 作用域 | 何时用 |
|----|------|--------|--------|
| ⓪ 运行期按页显隐 | `global_api::set_persistent_visible(window, view_id, visible).await`；同一层另有一个写入者 = DSL 绑定 `rail-visible: {{表达式}}`（见下文） | 单个运行期窗口 × 单个内容界面 | **唯一「调用即见效」的口**：回调里命令式收起 / 展开 rail，当场完成内容内缩重排 + 全量重绘（清残影）；现值读取 `global_api::is_persistent_retained_for_view` |
| ① 窗口级 | `WidgetFactory::set_persistent_retained_for_window(window, bool)`、`retain/exclude_persistent_on_window` | 单个运行期窗口 | 弹层窗 / 独立预览窗整窗不要 rail（需持有 window_id）；**登记制**，下一次导航 / resize 生效 |
| ② 界面级 DSL | 内容 `.ui` 根写 `persistent-layer: none`（别名 `dialog: true`） | 该 `.ui` 作为内容界面的一切窗口 | **静态首选**：对话框页自述「不要顶栏」，业务不必持 window_id |
| ③ 进程级名单 | `WidgetFactory::retain_persistent_on` / `exclude_persistent_on` | 全进程所有窗口 | 批量页面集中管控；**逐字匹配 `.ui` 名、不带后缀**，漏写不报错 |

```rust
// 「收起 / 展开侧边导航」按钮：回调里即时见效，无需再触发导航或 resize。
#[callback]
async fn nav_toggle_rail(&mut self, _event: &Event) {
    let w = huiyu_gui_core::common::global_api::get_current_window_id();
    let shown = huiyu_gui_core::common::global_api::is_persistent_retained_for_view(w, self.view_id);
    huiyu_gui_core::common::global_api::set_persistent_visible(w, self.view_id, !shown).await;
}
```

⓪ 层的覆盖按**内容界面 `ui_name`** 登记、随窗持久：重新导航回该页保持收起态；要交还①②③三层
策略走 `persistent_layer::clear_runtime_visible` 摘除。窗口销毁时框架随窗自动回收（`destroy_window`）。
隐藏态语义与「本窗不显示 rail」完全同口径：锚集为空 ⇒ 内容回收铺满整窗、rail 不吃鼠标、拦截型
命中不吞点击，三个门控入口一并短路。

⓪ 层有**两个写入者**，共用同一条「重排 + 全量重绘」落地通路，区别只在值从哪来：

| 写入者 | 值从哪来 | 何时用 |
|---|---|---|
| `set_persistent_visible` | 业务传参 | 收起/展开按钮这类**命令式**意图 |
| DSL 绑定 `rail-visible: {{表达式}}` | 模型字段当前值 | 「有数据才显示常驻层」这类**数据驱动**判据 |

绑定侧不需要业务写任何代码：每次导航 / resize 的内缩重排、以及每轮回调收尾各重求值一次，
**值翻转**才登记覆盖并落地；同值幂等、绝不重复整树重建。写法、`Vec` 行数旁路、真值分级与
「求值失败冻结门控」的边界见
[Container · 常驻层显隐绑定](container.md)（门禁：`ui::widget_factory::rail_visible_tests`、
`ui::persistent_layer::tests::rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`）。
两者并存时**最后写者胜**；绑定值没翻时不抢控制权（不会把手动收起的状态顶回去）。

```rust
// 改造前（只能进应用装配期的名单，漏一个页就默默多一条顶栏）
WidgetFactory::exclude_persistent_on(&["ui/apply_case", "ui/history_case"]);
// 现在：这两行可以删掉，改由 `ui/apply_case.ui` / `ui/history_case.ui` 自己在 `Window` 根写
//     persistent-layer: none
```

实现偏差登记：原方案要求「框架在建窗时为该窗写 `WINDOW_RETENTION`」，
但四端建窗入口共 7 处且均需 window_id（Web 甚至没有真实 window_id）。核实**所有门控站点都汇聚到
`is_retained_for`** 后，改为新增一层「按内容 `.ui` 名」的 DSL 声明表 `DSL_RETENTION`：

- 回报点只有一个 —— [`parse_cache::parse_layout_cached`](../../../huiyu-gui-core/src/ui/parse_cache.rs)
  是全仓唯一同时拿着「来源 `ui_name`」与「已解析 DSL 树」的口子（四端 `load_ui`、`navigate_to_view`、
  热重载全走它），**解析与缓存命中两条分支都回报**；故四端零平台改动。
- 语义差别：声明跟着**页面**而不是跟着**窗口**——同一个对话框 `.ui` 不论被 `navigate_to_view` 新开几次窗都一致生效。
  要按窗细控仍走①（它压过 DSL）。
- 「新建顶层窗默认不叠」：**未做**。那会把默认值从「全叠」翻成「全不叠」，挨个页面反过来声明，
  存量工程与示例中心里的 rail 演示当场改观；本条只加一条更具体的关闭口，默认面逐位不变。
- 解析三态（`WindowConfig::persistent_layer: Option<bool>`）：`None` = 未声明 ⇒ 与改造前完全一致，既有
  `.ui` 不改一行也不会命中新层（零回归护栏）；非法取值去重 `warn` 后同样按未声明处理。

> DSL 写法、取值词表与完整边界见 [Container · Window 常驻层开关](container.md)。
> 回归用例：`huiyu-gui-ui` 的 `tree::locate::tests::window_config_parses_persistent_layer_switch`（解析侧），
> `huiyu-gui-core` 的 `ui::persistent_layer::tests::dsl_persistent_layer_switch_beats_process_list`（优先级与回报链）。

### 2.3 起窗带引导模态：`start_guarded`

免登录会议大厅、首次使用条款、License 弹窗等「进入主界面之前必须先确认一次」的场景，过去要么把主视图 `set_start_view` 换成引导页再 `navigate_to_view` 到主视图（主视图的窗口生命周期从属于引导页，✕ 关引导会连带没主界面可回），要么业务在 `on_render` 里手动 `open_modal_view` 一次（首帧闪、依赖当前窗已注册）。advice.md §5.1 把这条常见组合抽成一层**门面 API**：

```rust
// 起窗即「主视图 + 引导层」：主视图先建、guard_ui 自动作为模态浮起。
app.start_guarded("ui/meeting/room", "ui/meeting/lobby");
app.run();
```

**语义**：
- `main_ui` 是起始视图（等价 [`set_start_view`](#2-配置须在-run-之前调用)），框架照常规流程建窗、注册、渲染；
- `guard_ui` 是引导视图，**其 DSL 根须写 `Window { modal: true }`**——走 `decide_modal` 的 API 意图最高分支（见 §3.1 表格），否则退化为普通导航；
- 主视图**必须实现 `on_modal_result`**（见 §3.1 的父视图回调范例）：`event.text()` 是 `guard_ui` 带回的结果串，业务据此决定 `navigate_to_view` 换页 / 什么都不做继续用主视图 / 取消则 `Application::close_current_window()`；
- 若 `guard_ui` ✕ 关闭返回空串 `""`，视为取消；框架不猜意图，交给业务在 `on_modal_result` 里判定。

**兑现时机**（各平台 backend `resumed()` 尾部一次调用 `Application::fire_bootstrap_modal_if_pending`）：
主窗口已 `windows.insert(window_id, win)` 完毕、`get_current_window_id` / `get_current_view_id` 都能解析到主视图，
此刻以主窗为父发起一次 `open_modal_view_from(guard, main_window_id, main_view_id)`。用 `Option::take()` 保证**进程生命周期内只兑现一次**——后续 navigate 回主视图不会重复弹引导。

**边界**：
- Android 单窗口 / Web 新标签页无「父窗」可拦截，模态退化为普通导航并去重 `warn` 一次（与 `open_modal_view` 完全一致，见 §3.1 平台说明）；
- 若 `main_ui` 因异常未能建起，`pending_bootstrap_modal` 保留至下次泵（下次 `NavigateToView` 到任意视图都会尝试弹）——不阻塞启动、无副作用；
- `start_guarded` 与 `set_start_view` 互斥——本方法内部已设起始视图，重复调用 `set_start_view` 会覆盖起始视图但保留 pending。

回归用例：`huiyu-gui-core` 的 `app::app::start_guarded_tests`（4 条，覆盖字段登记 / 一次性兑现 / 无 pending 时 no-op）。

**实机演示页**（advice §5.1 · bootstrap-modal 端到端肉眼化）：
- 主视图 `huiyu-gui-example/src/view/m107_bootstrap_guarded.rs` + `assets/ui/ac/m107_bootstrap_main.ui`（Window 根）：
  `on_modal_result` 按 `event.text()` 分三档（`accepted` / `rejected` / 空串归 ✕/取消），
  三计数器 `accept_count` / `reject_count` / `cancel_count` 各绑 `#[default = "0"] i32`（顺带示范 §5.2）；
  「重新弹一次」按钮走 `global_api::open_modal_view` 演示 `pending_take` 之后仍可复用模态链路。
- 引导子窗 `huiyu-gui-example/src/view/m107_bootstrap_guard.rs` + `assets/ui/ac/m107_bootstrap_guard.ui`
  （Window `modal: true` + `persistent-layer: none` 根）：三档出口 + 自计按钮（证明拦截只挡父窗不误伤子窗）。
- 触发方式：`cargo run -p huiyu-gui-example -- --hy-start-view=ui/ac/m107_bootstrap_main`——
  configure 检测到该 argv 覆盖时改走 `Application::start_guarded(main, guard)`，
  主窗落地 → `fire_bootstrap_modal_if_pending` 自动浮起引导子窗（全程无须 `on_create` 手动 open_modal_view）。
- 单测：`view::m107_bootstrap_guarded::tests::*` 4 条 + `view::m107_bootstrap_guard::tests::*` 2 条（覆盖三档分桶、
  状态读数、`#[default]` + `on_init` 端到端展开、引导窗 DSL 三出口）。

## 3. 导航

| 方法 | 签名 | 说明 |
|------|------|------|
| `navigate_to_view` | `pub fn navigate_to_view(&self, ui_name: &str)` | **常规导航入口**：按**目标视图的根标签**自动分派——根为 `Window` → **新建一个顶层窗口**承载；根为非 `Window`（如 `VLayout`）→ 在当前（焦点）窗口内原地替换内容。**Android 例外**：单窗口平台，一律原地替换（见下方平台差异）。 |
| `navigate_to_view_in_place` | `pub fn navigate_to_view_in_place(&self, ui_name: &str)` | 对上述规则的**显式豁免**：**始终在当前窗口内原地替换**，即使目标是 `Window` 根视图也不新建窗口（`Window` 作透明容器）。仅在确需复用同一窗口时使用。 |
| `navigate_to_view_in_window` | `pub fn navigate_to_view_in_window(&self, ui_name: &str, window_id: u64)` | `navigate_to_view_in_place` 的**定点窗口版**：按 `window_id` 点名目标窗原地切页；`window_id == 0` 时退化回「当前活跃窗」焦点解析（与 `_in_place` 同口径）。用于已知发起窗、且同一批操作还要销毁若干附属窗的场景——关窗摘表在 winit 主线程、与 UI 消息队列不同步，靠焦点解析可能把新视图切到一扇马上要销毁的窗上。 |
| `open_modal_view` | `pub fn open_modal_view(ui_name: &str)`（`global_api`） | **模态**新开窗口：新窗存活期间父窗输入被拦截，关闭时向父视图回抛 `on_modal_result`。详见下方 §3.1。 |

> 平台差异：「新建一个顶层窗口」由各平台自己解释。桌面/iOS 是真实系统窗口；
> **Web 是一个新的浏览器标签页**（一个标签页即一个顶层窗口）：core 先问 [`WindowOps`](../../../huiyu-gui-core/src/platform.rs) 能力槽能否接管，
> `huiyu-gui-platform-web` 的实现开 `window.open("<本页地址>?view=<ui_name>", "_blank")`，新标签页启动时读该 `?view=`
> 参数覆盖编译期 `start_view`、首帧即渲染目标视图。代价：新标签页是**全新实例**，不共享当前页的模型状态；
> 弹窗被浏览器拦截时降级为当前页跳转（不静默丢点击）。页内再 append 一个 `<canvas>` 并不是「另一个窗口」（
> 会与铺满视口的原画布重叠），故 Web 不走 `CreateWindowForView` 建窗路径。
>
> **Android 只有一个窗口**：Activity 只提供一个 NativeWindow，winit 的 Android 后端不支持第二次
> `create_window`。core 的 `platform::supports_multi_window()` 在 Android 返回 `false`，因此
> `navigate_to_view` 对 `Window` 根视图也走**原地替换**——根是否为 `Window` 对 Android 没有区别，
> 只保证目标界面在当前界面显示出来（`Window` 作透明容器，仅渲染其内部主体）。

> 语义约定：`Window` 根代表一个独立顶层窗口（Web 下即一个标签页），因此 `navigate_to_view("xxx")` 跳到 `Window` 根界面会**另开新窗**（Android 例外：原地替换）；
> 想要单窗口内翻页，把子页的根写成 `VLayout`/`HLayout` 等布局标签即可。
> 新开窗口只增加窗口、不会关闭发起导航的窗口；原地替换会 leave/注销旧视图。
>
> 约定俗成的例外：同一应用内的「首页」标签与组件总览页的「返回首页」属于**在当前窗口内返回**，
> 必须走 `navigate_to_view_in_place`——首页（`ac/launcher`、`exam/exam_home` 等）根为 `Window`，用 `navigate_to_view`
> 会在每次返回时多弹一个窗口。反之，独立的 `Window` 根演示页不必提供返回按钮，关掉自己的窗口即回到发起导航的窗口。

```rust
global_api::get_instance().navigate_to_view("ac/camera");            // Window 根 → 新开窗口（Web：新标签页；Android：原地替换）
global_api::get_instance().navigate_to_view("ac/all_components");     // VLayout 根 → 当前窗口替换
global_api::get_instance().navigate_to_view_in_place("ac/launcher"); // 强制复用当前窗口
global_api::get_instance().navigate_to_view_in_window("ui/login", owner); // 点名某扇窗原地切页（0 = 活跃窗）
```

### 3.1 窗级模态（`modal` / `owner` / `on_modal_result`）

过去「模态」只属于**页内浮层对话框**（`Dialog` / `MessageBox` / `ProgressDialog`）：`Window` 根上写
`modal: true` 等于没写，开新窗的入口也没有 owner / 父窗入参，于是「新开一个窗口挡住发起窗口」只能靠
业务把每个框逐页内联成页内 `Dialog`。现在顶层窗口有了**窗级模态**。

| 入口 | 形态 | 说明 |
|------|------|------|
| DSL 声明 | 目标 `.ui` 根 `Window { modal: true }` | 走普通 `navigate_to_view` 即生效；父窗取**发起导航那一刻**的活跃窗口 |
| DSL 指名父视图 | `Window { modal: true, owner: "ui/xxx" }` | 按 `ui_name` 反查该视图当前所在的窗作为父窗；未命中任何存活视图 ⇒ 告警并回落发起窗口 |
| API（当前窗为父） | `global_api::open_modal_view(ui_name)` | 与 DSL 声明等价；两者同时存在时**以 API 为准** |
| API（显式父窗） | `global_api::open_modal_view_from(ui_name, owner_window_id, owner_view_id)` | 发起处不在父窗上下文时用（后台任务回投 / 全局快捷键 / 共享回调） |
| 子窗自报结果并关窗 | `global_api::close_modal_view_with_result(value) -> bool` | 在子窗回调里调；返回 `false` = 调用方不是模态子窗，**不会**误关普通窗口 |
| 只关窗不带结果 | `Application::close_current_window()` 或点标题栏 ✕ | 父视图同样收到结果回调，只是结果串为空 |
| 诊断 | `global_api::modal_active_count()` | 当前存活的模态归属条数 |

```qml
# ui/user_editor.ui —— 目标视图根必须是 Window
Window {
    width: 520
    height: 360
    title: "新增用户"
    modal: true
    # owner: "ui/user_list"   # 可选：指名父视图，不写则取发起导航的窗口
    persistent-layer: none    # 弹层窗通常不叠常驻导航条（见 §2.2）
    # ... 表单 + 确定/取消按钮
}
```

```rust
// 父视图：打开
#[callback]
async fn on_add_user(&mut self) {
    huiyu_gui_core::common::global_api::open_modal_view("ui/user_editor");
}

// 父视图：接结果（handler 名固定为 on_modal_result）
#[callback]
async fn on_modal_result(&mut self, event: &huiyu_gui_core::event::Event) {
    let child = event.item_data.clone().unwrap_or_default(); // 子视图 ui_name，如 "ui/user_editor"
    let value = event.text();                                // 结果串；✕ 关窗时为 ""
    if !value.is_empty() {
        // 按 value 刷新列表 / 落库…
    }
    let _ = (child, value);
}

// 子视图：「确定」按钮
#[callback]
async fn on_ok(&mut self) {
    huiyu_gui_core::common::global_api::close_modal_view_with_result("saved:42");
}
```

结果事件的载荷口径（固定，业务不需要按 widget id 寻址）：

| 字段 | 值 |
|------|-----|
| `event_type` | `Close` |
| `event.text()` / `event.value` | 子窗自报的结果串；直接 ✕ 关窗时为 `""` |
| `event.item_data` | 子视图 `ui_name`（多个框共用一个父视图时据此辨认「是哪个框回来了」） |
| `event.widget_id` | 合成 id `0x0000_F000_0000_0001`（与真实组件 id、全局快捷键合成 id 两个区间都不重叠） |

契约与边界（写死，免得每个业务项目各自试一遍）：

- **只挡父窗**。其它独立顶层窗不受影响 —— 这是「窗级模态」而非「应用级模态」。父窗画面照旧渲染、
  **不灰显**；被吞掉的是鼠标 / 键盘 / 滚轮 / 拖拽 / 悬停 / IME。
- **拦截发生在框架输入链**（`handle_inner_event` 与 IME 入口两个漏斗），不做系统级
  `EnableWindow(parent, FALSE)` / GTK modal hint。因此 OS 仍会把焦点派给父窗、父窗标题栏的
  最小化 / 关闭按钮**不在**拦截范围内。
- **只在真新开窗口时成立**。目标根不是 `Window`、`navigate_to_view_in_place`、Android 单窗口
  （`platform::supports_multi_window()` 为假）、Web 被平台接管成新浏览器标签页（两页不共享内存）
  这几种情形都**没有父窗可挡** ⇒ 模态声明被忽略并**按 `ui_name` 去重告警一次**，其余行为逐字不变。
  这些场景要「挡住底层操作」请用页内 [`Dialog { modal: true }`](dialog.md)。
- **不会把父窗永久挡死**：子视图一旦从注册表消失（关窗 / 导航注销），归属在下一次输入判定时惰性摘除；
  `close_modal_view_with_result` 也是**先定窗再写结果**，定不到窗就整个放弃，不留「已写结果却永不关窗」的残局。
- 结果回抛走**按 handler 名直投**，不依赖 `(widget_id, event_type)` 路由表 —— 后者会在视图整体重建
  （resize / 热重载）时被清空，父窗在模态期间恰好 resize 一次就会静默丢结果。执行段仍是与真实点击
  同一条回调链，故 `#[callback]` 成员方法与 [`register_global_callback`](include.md) 的共享实现两种接法都成立；
  父视图没实现该名字时只记一条 debug，不报错。
- **归属建立晚于开窗调用返回**（2026-11-17 实机实测）：`navigate_to_view` / `open_modal_view` 返回时
  新窗尚未走完视图注册，归属是在那之后几毫秒才登记的 ⇒ **在开窗回调里立即读
  `modal_active_count()` 会得到 `0`**，这不是「模态没生效」。要拿真值请延后一拍读
  （演示页 `ac/modal_window` 的做法：开窗后重新武装本页的单次 `Timer`，到点再刷读数），
  或直接以「父窗点击无响应」为行为判据。

> 门禁测试（`huiyu-gui-core`）：`window::modal::tests::input_block_hits_owner_window_only`、
> `modal_decl_and_api_intent_both_link`、`result_payload_carries_value_and_child_name`、
> `synthetic_id_avoids_shortcut_band`、`link_lifecycle_set_result_then_take`、
> `window::window::tests::window_modal_decl_reads_root_only`。
>
> 真机端到端走查（Windows 桌面 · 200% DPI）：`scripts/verify_window_modal.ps1` + 演示页
> `ac/modal_window`（父）/ `ac/modal_child`、`ac/modal_child_wait`、`ac/modal_plain`（子），
> **31 项全绿**；读数与未覆盖面见
> [RoadmapFinished · 真机走查读数](../../roadmap/RoadmapFinished.md)。

### 3.2 动态建窗的即时唤醒

`navigate_to_view` 新开窗口 / `open_modal_view` 走的是**队列 + 主线程排空**两步：UI 泵收到
`UiMessage::CreateWindowForView` 后只把 `view_id` 推进 `pending_create_windows`，真正建窗在 backend 的
`about_to_wait` 里排空（`winit::window::Window` 必须在创建线程建）。

::: warning 旧行为：子窗滞留到下一次无关 OS 事件
`ControlFlow::Wait` 下事件循环处理完本轮事件即休眠。泵线程入队后若不主动唤醒，`about_to_wait`
根本不会被调到 ⇒ 新窗要等到**下一次无关的鼠标/键盘/定时器事件**才出现。
2026-11-17 真机实测：模态子窗滞留 **28.8s**，直到一次无关点击才建窗——表现为「点了消息按钮没反应，
过很久突然弹出来」，而且很难归因到建窗路径。
:::

现在入队后立即经 `event_loop_proxy` 投一枚 **`UserEvent::PendingCreateWindows`**（空操作唤醒变体）：

| 项 | 口径 |
|----|------|
| 唤醒本身 | 唯一目的就是把事件循环从 `Wait` 的休眠里叫醒，随即走 `about_to_wait` 排空 |
| 四端臂 | 桌面 / Android / iOS / Web 均为 **no-op**（排空仍由 `about_to_wait` 统一负责，不在臂里建窗） |
| 无 proxy 时 | 静默跳过（无头单测 / 尚未装配 `event_loop_proxy` 的启动阶段） |
| 变体定义 | 无条件定义（跨 target 类型一致），与 `ImePoll` / `RepublishWindow` 同一套口径 |

修后同日同机实测：**零额外输入**轮询下子窗 **12ms** 自现（探针只等窗、不发任何点击/按键）。
本项无法用无头单测覆盖（需真事件循环的休眠/唤醒语义），门禁为真机零输入轮询读数。

同类唤醒先例：Android 软键盘的 `UserEvent::ImePoll`（不唤醒则「点输入框第一次没键盘」）、
mac Metal 的 `UserEvent::RepublishWindow`（持锁态不能同步 `request_redraw`，否则 ABBA 死锁）。

## 4. 重绘

| 方法 | 签名 | 说明 |
|------|------|------|
| `request_redraw` | `pub fn request_redraw(&self)` | 对当前（第一个）窗口请求一次**全量**重绘（`clear` 整帧后重建所有组件再 `present`）。 |
| `request_redraw_dirty` | `pub fn request_redraw_dirty(&self)` | 请求一次**增量（脏区）**重绘：不清 pixmap，仅重绘被 `mark_dirty` 的组件并按脏区局部提交。 |
| `request_redraw_for_view` | `pub fn request_redraw_for_view(view_id: ViewId)`（`global_api`） | 请求**指定视图所在窗口**全量重绘。多窗口下用它把重绘精确打到目标窗口（`Application` 上的同名方法为 `pub(crate)`）。 |
| `request_redraw_dirty_for_view` | `pub fn request_redraw_dirty_for_view(view_id: ViewId)`（`global_api`） | 同上，按脏区增量重绘。 |
| `request_view_update` | `pub fn request_view_update(view_id: ViewId) -> bool`（`global_api`） | 显式要求目标视图**跑一次 `View::on_update`**。内部按不可反的顺序做「先顶开脏渲染早退门、再投一次脏渲染」两步（手工拼错一半的症状是「数据明明改了、屏幕不更新」，故收进框架）。返回该视图是否在册——**不代表** `on_update` 一定跑成（拿不到视图锁仍会让路一帧）。口径与跨视图写模型三件套见 [WidgetFactory · 跨视图读写与显式催刷](widget_factory.md)。 |

契约要点：
- **全量 vs 增量**：全量清空整帧重建，无需任何组件处于脏态；增量沿用上一帧、只重画脏组件。
- **无背景透明组件**（如 Label）在增量下会与上一帧叠印成乱码，此类场景走全量。
- 走 `request_redraw`（全量）刷新某画布前，须先对其 `clear_damage_rects`（或 `global_api::clear_canvas_damage_rects`）复位，否则整帧清空后脏子区外会留白。

### 4.1 渲染分辨率封顶（`render-scale`）

高分屏（Retina 2×）下软光栅后端按物理像素绘制，像素数是逻辑的 4 倍。`render-scale` 让**渲染面**按比例缩小、再由渲染层最近邻上采样铺满**呈现面**（呈现面恒为 OS 物理尺寸），光栅与拷贝成本按 `r²` 下降，代价是边缘与文字变软。

| 入口 | 签名 | 说明 |
|------|------|------|
| `.ui` 根 `Window` 属性 | `render-scale: 0.5`（或 `50%`） | 该窗口启动档位，合法区间 `(0, 4]`，越界仅告警并退回 `1.0`。**`.ui` 由 `#[view]` 宏编译期内嵌，改档位必须重新构建才生效**。 |
| `set_current_window_render_scale` | `pub fn set_current_window_render_scale(scale: f32)`（`global_api`） | 运行期调整当前活跃窗口，立即重建渲染面并重绘。 |
| `set_window_render_scale` | `pub fn set_window_render_scale(window_id: u64, scale: f32)`（`global_api`） | 运行期调整指定窗口。 |

契约要点：
- `1.0` 与旧行为逐位一致（零回归）；`0.5` 在 2160×1440 Retina 上实测首帧 present 126ms → 50ms（约 2.5×）。
- 窗口 `Resized` / 跨屏 `ScaleFactorChanged` 会重新计算，档位在窗口生命周期内保持，不会被打回物理分辨率。
- 文本 shaping 与字形缓存的开销与渲染面分辨率无关，低档位下这部分占比会上升（见 Roadmap 的 T0 分相表）。
- 触摸/鼠标坐标不受影响：命中测试与布局仍用逻辑坐标，只有光栅面被封顶。

## 5. 局部更新（插槽）

| 方法 | 签名 | 说明 |
|------|------|------|
| `update_region` | `pub fn update_region(&self, slot: &str, content: &str)` | 用 `content`（UI 片段字符串）替换当前视图中 `id == slot` 节点的子树，仅重建并重绘该区域。 |
| `update_region_from_view` | `pub fn update_region_from_view(&self, slot: &str, ui_name: &str)` | 同上，但片段取自已注册视图 `ui_name` 的 UI 内容——把每个区域写成一个 `.ui` 文件按名引用。 |

> `slot` 目标节点建议是能自绘背景 + 内容的组件（推荐 `ScrollView`），其视口矩形由父布局固定，
> 新内容无论高矮都在同一矩形内干净覆盖旧内容。

## 6. 窗口查询（静态方法）

| 方法 | 签名 | 说明 |
|------|------|------|
| `get_windows` | `pub fn get_windows() -> WindowMap` | 获取窗口映射表克隆。 |
| `get_current_window_id` | `pub fn get_current_window_id() -> Option<u64>` | **当前活跃窗口** ID：优先拥有键盘焦点的窗口，无焦点窗口时回退窗口表首个（多窗口下据此把重绘/命令式 API 打到用户正在交互的窗口）。 |
| `get_current_view_id` | `pub fn get_current_view_id() -> Option<ViewId>`（`global_api`） | 当前窗口绑定的**视图 ID**。配合 `with_*_by_id_in_view` / `update_canvases_in_view` 把操作精确限定到当前视图（`Application` 上的同名方法为 `pub(crate)`）。 |
| `get_current_view_size` | `pub fn get_current_view_size() -> Option<(f32, f32)>`（`global_api`） | 当前窗口绑定视图的**逻辑尺寸**；被写锁占用时返回 `None`（非阻塞）。用于固定尺寸画布的 resize 重绘检测。 |
| `get_window_id_by_view_id` | `pub fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64>`（`global_api`） | 按视图 ID 查窗口 ID。 |
| `get_all_window_ids` | `pub fn get_all_window_ids() -> Vec<u64>`（`global_api`） | 所有窗口 ID。 |
| `get_focused_window_id` | `pub fn get_focused_window_id() -> Option<u64>` | 当前拥有键盘焦点的窗口 ID。 |

## 7. 通知

| 方法 | 签名 | 说明 |
|------|------|------|
| `notification` | `pub fn notification(title: &str, message: &str, message_type: MessageType, duration_ms: u64)`（`global_api`） | 在当前窗口 overlay 层弹出自动消失的通知。`message_type`：`Info` / `Warning` / `Error` / `Success`；`duration_ms` 自动关闭延迟（常用 3000）。 |
| `notification_with_position` | `pub fn notification_with_position(title: &str, message: &str, message_type: MessageType, duration_ms: u64, position: NotificationPosition)`（`global_api`） | 同上，并指定六向弹出位置。`NotificationPosition`：`TopRight` / `BottomRight` / `TopLeft` / `BottomLeft` / `TopCenter` / `BottomCenter`（枚举位于 `component::widget::notification`）。 |

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::common::MessageType;
use huiyu_gui_core::component::widget::notification::NotificationPosition;

global_api::notification("提示", "操作成功", MessageType::Success, 2500);
global_api::notification_with_position(
    "提示", "右下角弹出", MessageType::Info, 3000, NotificationPosition::BottomRight,
);
```

## 8. 事件与消息通道

| 方法 | 签名 | 说明 |
|------|------|------|
| `get_ui_sender` | `pub fn get_ui_sender() -> Option<UiSender>` | 获取 UI 消息发送端克隆（内部各方法据此投递 `UiMessage`）。 |
| `send_user_event` | `pub fn send_user_event(&self, user_event: UserEvent)` | 向 winit 事件循环投递用户自定义事件。 |

## 9. 命令行 argv 与单实例（`app_main!` 桌面入口）

`app_main!` 生成的 `desktop_main()` 在 `Application::new()` **之前**依次做两件事（均仅桌面生效，
Web/Android/iOS 入口不调 ⇒ 不适用）：

1. **argv 预解析**：`argv::pre_parse(std::env::args())` 把命令行归成框架保留位（`--hy-*`）与应用可读表，
   供 `global_api::app_args()` / `framework_args()` 读取；
2. **单实例占用**：`single_instance::acquire_or_forward(app_id)` 抢不到锁则为次实例，已把自身 argv
   转发给首实例后 `std::process::exit(0)`（不新开窗口）；抢到则待 `run()` 装配 `event_loop_proxy` 后起 accept 线程。

> 完整口径（argv 分词规则、单实例机制、跨平台可用/降级/不适用、偏差登记）见 [命令行参数与单实例 app-args](app-args.md)。

## 10. `app_main!` 的构建期约束：`cfg(hygui_embedded_assets)` 必须由应用 crate 登记

宏体在 Web/Android/iOS 入口与 `include!` 处使用 `#[cfg(hygui_embedded_assets)]`（置位者为本 crate 的
`build.rs`，它扫描 `assets/` 生成 `$OUT_DIR/hygui_assets.rs`）。`app_main!` 是 `#[macro_export]` 宏，**展开后的
代码属于应用 crate**，而 rustc 的 `check-cfg` 登记不跨 crate 继承——在框架 Cargo.toml 里登记一万行也没用。
应用 crate 未登记时，每次 `cargo build` / IDE 构建都多一条：

```text
warning: unexpected `cfg` condition name: `hygui_embedded_assets`
```

后果不只是一行噪声：业务侧无法把 `#![deny(warnings)]` 当 CI 门禁，只能整块 `allow(unexpected_cfgs)` 消音，
而该 allow 会连带屏蔽将来真正写错的 cfg。

三种合法修法（任选一即可，均以**应用 crate**为作用域）：

| 场景 | 做法 |
|------|------|
| `cargo hygui` 脚手架 / `init` 生成的新 crate | 无需处理：模板 `build.rs` 的 `main()` 已**无条件**输出 `cargo::rustc-check-cfg=cfg(hygui_embedded_assets)`（登记与置位分离：没有资源时 cfg 不置位，但名字仍是预期的） |
| 仓内 crate（可声明 build-dependency）且自带定制 `build.rs` | 在 `main()` 里加一行 `huiyu_gui_build::register_embedded_asset_cfg();`（与 `embed_windows_dpi_manifest()` 同源，设计器即此法） |
| 不依赖本工具的独立定制 `build.rs` / 不想改脚本 | `build.rs` 里直接 `println!("cargo::rustc-check-cfg=cfg(hygui_embedded_assets)");`，或在该 crate `Cargo.toml` 加：`[lints.rust]` + `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(hygui_embedded_assets)'] }` |

工具侧行为：`cargo hygui <动作>` 每次都会补齐 `build.rs`/`app.manifest`，但**只补缺失、不覆盖已有**（定制脚本归用户）。
因此当它检测到已存在的 `build.rs` 与 `Cargo.toml` 两处都没登记时，会打印上述三种修法的可执行指引；
判定按行取「`rustc-check-cfg` 与该 cfg 名同行」或「调用了 `register_embedded_asset_cfg`」，仅在注释里提到名字不算。

> **为什么不改用 cargo feature**：实测（本工具链 rustc 1.98）未声明的 `feature` **值**同样报 `unexpected_cfgs`，
> 换机制并不消除警告；且 feature 需应用侧手写开关，会丢掉 `build.rs` 对「资源是否存在 / 是否内嵌目标」的自动判定。
> 故保留 cfg 机制 + 登记约束。

> **另一个常见后果：crate 根本没有 `build.rs`**。此时警告只在带该 lint 的构建里出现，而实质问题更大——
> Web/Android 产物**不会内嵌任何资源**，运行期取不到图片/字体。补上模板 `build.rs`（跑一次 `cargo hygui init`）即可，
> 桌面目标不受影响（仍走运行期 `FsAssetProvider`）。

---

## 11. UI 消息泵的 panic 边界

四端（桌面 / Android / iOS / Web）的泵都是同一形状：`recv().await → Application::handle_ui_message(..).await`，
跑在专用的 `huiyu-ui-loop` 线程上、由 `rt.block_on` 驱动。因此**任何**一处 panic 都会把 `block_on`
连带打死：线程没了、**进程却不退** —— 窗口还在、标题栏还能拖、其他线程照旧跑，但整屏不再重绘
也不再响应任何点击。更坏的是 panic 会把当时正持着的 `std::sync::Mutex`（widget registry / `Window`）
污染成 poisoned，于是日志里只剩别处 `unwrap()` 的 `PoisonError` 噪声，真正的元凶被淹没。

`handle_ui_message` 现在就是这条链上**唯一**的 panic 边界（内部实现逐条分发拆到
`handle_ui_message_inner`，入口签名不变，backend 无需改动）：

| 阶段 | 行为 |
|------|------|
|拦住 | `catch_unwind` 包住单次 poll（core 不引 `futures`，组合子就地实现）；panic 过的 future 当场丢弃、绝不重 poll |
|打全栈 | 框架自装的 panic 钩子在**现场**抓 `Backtrace::force_capture()`（链式保留原钩子），等 unwind 到 catch 点再抓只能抓到「谁在兜底」；默认钩子只在 `RUST_BACKTRACE` 开时打栈，而报障的人往往没开 |
|继续 | 一条 `tracing::error`（位置 + 载荷 + 栈），泵接着处理下一条消息 |
|终态降级 | **连续** panic 达 5 次（`PUMP_PANIC_SHUTDOWN`）即视为锁已不可恢复，走 `UserEvent::DestroyWindow` 拆掉全部窗口退出（幂等、只生效一次），而不是留一个点不动的界面 |

::: tip 为什么阈值之后选择关窗而不是继续跑
单次 panic 被拦住后界面通常还是好的（那一条交互丢了）；而**连续** panic 几乎只有一种成因：
数据锁已被污染、每条消息都在同一处再崩。此时继续跑只会刷屏，而「不崩屏的冻结」对使用者与
排障都是最坏组合 —— 宁可退出让日志里那份完整栈去定位。
:::

业务侧口径：**不要把本边界当成「可以不修 panic」的理由**。降级只保证「现场可见 + 不会僵死」，
不保证被拦住那一条交互的后续状态一致。组件内的空态 / 越界类 panic 必须在组件自己里兜住
（例：[Pagination 空数据与越界页码](pagination.md#空数据与越界页码m52h12)）。

## 相关组件

- [Container 容器](container.md)
- [WidgetFactory 公用方法](widget_factory.md)
- [Notification 通知](notification.md)
- [命令行参数与单实例 app-args](app-args.md)
- [国际化 i18n](i18n.md)
- [设置持久化 settings](settings.md)

> 视图生命周期、事件分发流程图等框架级说明见仓库根 `ReadMe.md`（§3.7 / §6.6），该文件不在本站点章节内。

## 非 Window 启动页与每窗常驻层（2026-12-09）

框架保留参数写作 --hy-start-view=ui/ac/loader。非空且非 Window 的根布局自动包默认 Window，输出 warn，并保留原模型和 ui_name；空树仍报错。

同一 rail DSL 在每个保留它的窗口各建独立 ViewId、尺寸与高亮，销毁窗口只注销该窗实例。运行期拖动只影响当前窗，新窗继承 spec 默认；不跨窗共享 hover/动画/字段态。None 诊断集合可读全部实例，运行期渲染按所属窗过滤。示例 rail_overlay_demo 可打开第二个带 rail 的窗口。
