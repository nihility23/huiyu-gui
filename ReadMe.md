# Huiyu GUI 组件使用手册

> 语言：**中文（本文件）** · [English](ReadMe-en.md)（英文精简版，细节指回本手册与分文档）

> Huiyu GUI 的**总手册**，同时作为 `huiyu-gui/documents/` 各组件分文档的索引入口。
> 全部标签、属性、默认值、事件均**逐一核实自源码**：
> - DSL 组件构造权威来源：`huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `create_widget`
> - 事件权威来源：`huiyu-gui-core/src/event/event.rs` 的 `EventType`
>
> 分组件示例见仓库内 `assets/*.ui` 与 `huiyu-gui-example/src/view/`。

## 目录

1. [框架简介](#1-框架简介)
2. [组件总索引](#2-组件总索引)
3. [快速开始](#3-快速开始)
4. [`.ui` 文件语法](#4-ui-文件语法)
5. [数据绑定](#5-数据绑定)
6. [事件与回调](#6-事件与回调)
7. [布局系统](#7-布局系统)
8. [动画驱动模型](#8-动画驱动模型)
9. [典型模式小结](#9-典型模式小结)
10. [打包发布](#10-打包发布)
11. [自定义扩展组件](#11-自定义扩展组件)
12. [Roadmap](#12-roadmap)
13. [相关资源](#13-相关资源)
附录 A · [运行期开关（环境变量）速查](#附录-a--运行期开关环境变量速查)

---

## 1. 框架简介

Huiyu GUI 采用 **QML 风格的 `.ui` 声明式文件**描述界面结构，配合 Rust 侧的**视图模型（View Model）**承载数据与业务逻辑。核心特点：

- 界面用 `.ui` 文本文件描述（类似 QML），按组件层级嵌套。
- 业务逻辑用 Rust `struct` 编写，通过过程宏 `#[view("xxx.ui")]` 与 `#[view_impl]` 与 UI 关联。
- 支持**数据绑定**：`{{字段}}` 模型绑定、`{{表达式}}`（算术 / 比较 / 逻辑 / 三元 / 函数白名单 /
  模板混排，见 [§5.2 表达式绑定](#52-表达式绑定)）、`$字段` / `$index` 列表模板变量。
- 支持**事件绑定**：`@click` / `@change` 等指向 Rust 异步回调。
- 不支持继承，采用**组合复用**架构；渲染基于 tiny-skia（CPU），增量脏矩形 + 持久画布（2D
  图层模型与管线详见 [§3.6](#36-2d-图层模型与渲染管线)）；
  桌面可选启用 **wgpu GPU 直出**（GPU 光栅 + swapchain 呈现，`wgpu` / `3d` feature，详见 [§3.4](#34-gpu-直出后端wgpu--3d-feature)）。

---

## 2. 组件总索引

组件分为两类：

- **DSL 组件**：可在 `.ui` 文件里以标签形式直接书写（在 `create_widget` 的 `match tag` 中构造）。
- **API 组件**：只能在 Rust 侧通过命令式 API 调用（不在 `create_widget` 中，无 `.ui` 标签）。

> 除内置组件外，还可**不改框架源码**自行扩展组件（`.ui` DSL 模板通道 / Rust 源码工厂通道），见 [§11](#11-自定义扩展组件)。

> 每个组件在 `huiyu-gui/documents/` 下有一份独立分文档，统一含 **概述 / 代码演示 / Attributes / Events / 相关组件** 结构；所有属性、默认值、事件均逐一核实自源码 `create_widget` 与 `EventType`，不照搬第三方 UI 库。下表「分文档」列即指向对应文件。

### 2.1 DSL 组件（可写在 `.ui` 里）

| 分类 | 标签 | 子节点 | 说明 | 分文档                                                                |
|------|------|--------|------|--------------------------------------------------------------------|
| 基础 | `Button` | — | 常见操作按钮 | [button.md](huiyu-gui/documents/zh/button.md)                         |
| 基础 | `Link` | — | 文字形式的超链接 | [link.md](huiyu-gui/documents/zh/link.md)                             |
| 基础 | `Label` | — | 显示一段文本 | [label.md](huiyu-gui/documents/zh/label.md)                           |
| 基础 | `Image` | — | 图片容器，多种填充模式；`src` 支持本地/内嵌路径与远程 `http://` URL（原生端走内置零依赖 HTTP 取图，无 TLS） | [image.md](huiyu-gui/documents/zh/image.md)                           |
| 基础 | `Divider` | — | 区隔内容的分割线 | [divider.md](huiyu-gui/documents/zh/divider.md)                       |
| 基础 | `Tooltip` | — | 悬停提示 | [tooltip.md](huiyu-gui/documents/zh/tooltip.md)                       |
| 基础 | `Badge` | 内容子组件 | 内容右上角数字 / 圆点标记 | [badge.md](huiyu-gui/documents/zh/badge.md)                           |
| 基础 | `MenuBar` | `Menu` / `MenuItem` | 顶部菜单栏 | [menu_bar.md](huiyu-gui/documents/zh/menu_bar.md)                     |
| 基础 | `ToolBar` | `ToolButton` | 工具按钮条 | [tool_bar.md](huiyu-gui/documents/zh/tool_bar.md)                     |
| 布局 | `Window`（根） | 任意 | 应用窗口根节点 | [container.md](huiyu-gui/documents/zh/container.md)                   |
| 布局 | `HLayout` / `VLayout` / `BoxLayout` / `GridLayout` | 任意 | 布局容器（横 / 纵 / 盒 / 网格） | [container.md](huiyu-gui/documents/zh/container.md)                   |
| 布局 | `ScrollView` | 任意 | 超出可视区域滚动 | [scrollview.md](huiyu-gui/documents/zh/scrollview.md)                 |
| 布局 | `PathLayout` | 任意 | 子件沿路径（SVG path / 预设形状）采样分布 | [path_layout.md](huiyu-gui/documents/zh/path_layout.md)                 |
| 布局 | `SwipeLayout` | `Label` / `Button` | 列表行横滑揭示动作按钮（左滑删除） | [swipe_layout.md](huiyu-gui/documents/zh/swipe_layout.md)               |
| 布局 | `Splitter` | `SplitterPanel` | 可拖拽分隔的多面板容器（N 面板 / 逐面板 px 下限 / 双击复位 / 条上折叠 / 横竖混排靠嵌套） | [splitter.md](huiyu-gui/documents/zh/splitter.md)                     |
| 布局 | `Tab` | `TabPage` | 选项卡 | [tab.md](huiyu-gui/documents/zh/tab.md)                               |
| 布局 | `Form` | `FormItem` | 标签布局与校验 | [form.md](huiyu-gui/documents/zh/form.md)                             |
| 表单 | `Input` | — | 单行文本输入 | [input.md](huiyu-gui/documents/zh/input.md)                           |
| 表单 | `InputNumber` | — | 数字输入（`Input` 别名；范围 / 步进与失焦归一化） | [input_number.md](huiyu-gui/documents/zh/input_number.md)             |
| 表单 | `TextArea` | — | 多行文本输入 | [textarea.md](huiyu-gui/documents/zh/textarea.md)                     |
| 表单 | `RichEditor` | — | 富文本编辑（自绘工具栏与样式模型，别名 `RichText`） | [richtext.md](huiyu-gui/documents/zh/richtext.md)                     |
| 表单 | `Code` | — | 代码编辑器（语法高亮 rust/ui/toml、行号、只读；**默认只读**，等宽字体） | [code.md](huiyu-gui/documents/zh/code.md)                     |
| 表单 | `CheckBox` | — | 单个多选控件 | [checkbox.md](huiyu-gui/documents/zh/checkbox.md)                     |
| 表单 | `Radio` / `RadioGroup` | `Radio` / `Option` | 单选组 | [radio.md](huiyu-gui/documents/zh/radio.md)                           |
| 表单 | `Select` | `Option` | 下拉选择，支持 filterable | [select.md](huiyu-gui/documents/zh/select.md)                         |
| 表单 | `ColorPicker` | — | 颜色选择（调色面板，`@change` 值 = hex 串） | [color_picker.md](huiyu-gui/documents/zh/color_picker.md)             |
| 表单 | `Cascader` | — | 级联选择（多列面板，`@change` 值 = 各级 value 以 `/` 连接） | [cascader.md](huiyu-gui/documents/zh/cascader.md)                     |
| 表单 | `TreeSelect` | — | 下拉树勾选多选（数据与 Tree 同构） | [tree_select.md](huiyu-gui/documents/zh/tree_select.md)               |
| 表单 | `Switch` | — | 开关切换 | [switch.md](huiyu-gui/documents/zh/switch.md)                         |
| 表单 | `Slider` | — | 拖动改变数值 | [slider.md](huiyu-gui/documents/zh/slider.md)                         |
| 表单 | `Upload` | — | 文件上传（`max-files` / `accept`） | [upload.md](huiyu-gui/documents/zh/upload.md)                         |
| 数据 | `List` | `ListItemLayout` | 模板化数据列表（可 `sort-by` / `filter-by` 排序过滤代理） | [list.md](huiyu-gui/documents/zh/list.md)                             |
| 数据 | `GridView` | `GridItemLayout` | 模型驱动网格（`columns` / `min-cell-width`，虚拟可视区间） | [grid_view.md](huiyu-gui/documents/zh/grid_view.md)                   |
| 数据 | `Table` | `Column` / `TableColumnLayout` / `TableRowLayout` | 结构化表格 | [table.md](huiyu-gui/documents/zh/table.md)                           |
| 数据 | `Pagination` | — | 分页（总条数 / 页码 / 每页条数） | [pagination.md](huiyu-gui/documents/zh/pagination.md)                 |
| 数据 | `Tree` | `TreeItemLayout` | 层级展示与勾选 | [tree.md](huiyu-gui/documents/zh/tree.md)                             |
| 数据 | `Collapse` | `CollapseItem` / `Item` | 折叠展开内容区 | [collapse.md](huiyu-gui/documents/zh/collapse.md)                     |
| 数据 | `Progress` | — | 进度展示 | [progress.md](huiyu-gui/documents/zh/progress.md)                     |
| 数据 | `Loading` | — | 加载占位指示器 | [loading.md](huiyu-gui/documents/zh/loading.md)                       |
| 数据 | `Calendar` | — | 月历视图 | [calendar.md](huiyu-gui/documents/zh/calendar.md)                     |
| 数据 | `DatePicker` | — | 日期选择器 | [date_picker.md](huiyu-gui/documents/zh/date_picker.md)               |
| 数据 | `Carousel` | `CarouselItem` | 轮播 | [carousel.md](huiyu-gui/documents/zh/carousel.md)                     |
| 数据 | `Chart` | — | 图表（19 种类型，组件内自包含渲染） | [chart.md](huiyu-gui/documents/zh/chart.md)                           |
| 数据 | `Canvas` | — | 自定义绘制 | [canvas.md](huiyu-gui/documents/zh/canvas.md)                         |
| 数据 | `Surface` | — | 自绘曲面（仿 Android `SurfaceView` 的**命令**双缓冲，承接高频 / 自绘帧；⚠ 与呈现层 `PresentSurface` 无关，见 [§3.5](#35-分端渲染路径总览光栅--呈现层)） | [surface.md](huiyu-gui/documents/zh/surface.md)                         |
| 数据 | `Video` | — | 视频播放（本地 mp4/webm；Web 端叠加浏览器原生 `<video>`，远程 `.m3u8` / `.flv` 经宿主页播放器库） | [video.md](huiyu-gui/documents/zh/video.md)                           |
| 数据 | `Audio` | — | 音频播放（无可见 UI，进度 / 结束走 `@time` / `@ended`） | [audio.md](huiyu-gui/documents/zh/audio.md)                           |
| 数据 | `Html` | — | 系统 WebView 叠加网页（feature `sys-webview`，默认关闭，内部实现见 [html.md](huiyu-gui/documents/zh/html.md)） | [html.md](huiyu-gui/documents/zh/html.md)                       |
| 数据 | `Preview` | — | 文档预览（把 `pdf`/`word`/`excel`/`markdown` 渲染成真实页面位图上屏，与 Image/Video 同源软件渲染；feature `preview`，默认关闭，仅桌面真出图、其余端占位） | [preview.md](huiyu-gui/documents/zh/preview.md)                     |
| 交互 | `MouseArea` | — | 仿 QML `MouseArea`：不可见鼠标交互覆盖层（拖拽/点击/双击/滚轮/悬停） | [mouse_area.md](huiyu-gui/documents/zh/mouse_area.md)                         |
| 数据 | `QrCode` | — | 二维码编码组件 | [qr_code.md](huiyu-gui/documents/zh/qr_code.md)                       |
| 数据 | `Barcode` | — | 一维条码编码组件 | [barcode.md](huiyu-gui/documents/zh/barcode.md)                       |
| 数据 | `Breadcrumb` | `BreadcrumbItem` | 路径导航 | [breadcrumb.md](huiyu-gui/documents/zh/breadcrumb.md)                 |
| 数据 | `Steps` | `Step` | 流程步骤 | [steps.md](huiyu-gui/documents/zh/steps.md)                           |
| 浮层 | `Mask` | — | 半透明遮罩 / 聚光灯镂空（scrim） | [mask.md](huiyu-gui/documents/zh/mask.md)                             |
| 浮层 | `Dialog` | — | 模态对话框 | [dialog.md](huiyu-gui/documents/zh/dialog.md)                         |
| 浮层 | `Drawer` | — | 侧滑抽屉（`placement` 贴边滑出） | [drawer.md](huiyu-gui/documents/zh/drawer.md)                         |
| 浮层 | `Popup` | — | 浮层弹出面板 | [popup.md](huiyu-gui/documents/zh/popup.md)                           |
| 浮层 | `FloatLayout` | 内容子组件 | 非模态悬浮窗（拖拽/缩放/吸边/悬浮球） | [float_layout.md](huiyu-gui/documents/zh/float_layout.md)             |
| 浮层 | `SpeedDial` | `SpeedDialItem` | 悬浮按钮 FAB + 快捷动作子项 | [speed_dial.md](huiyu-gui/documents/zh/speed_dial.md)                 |
| 浮层 | `ContextMenu` | `ContextMenuItem` / `ContextMenuSeparator` | 右键菜单（支持级联），经 `@contextmenu` 弹出 | [context_menu.md](huiyu-gui/documents/zh/context_menu.md)             |
| 浮层 | `Notification` | — | 窗口四角常驻通知 | [notification.md](huiyu-gui/documents/zh/notification.md)             |
| 浮层 | `FileDialog` | — | 文件选择（`mode` / `filters`） | [file_dialog.md](huiyu-gui/documents/zh/file_dialog.md)               |
| 浮层 | `MessageBox` | — | 模态消息（`type`） | [message_dialog.md](huiyu-gui/documents/zh/message_dialog.md)         |
| 浮层 | `ProgressDialog` | — | 阻塞式进度（`min` / `max` / `progress`） | [progress_dialog.md](huiyu-gui/documents/zh/progress_dialog.md)       |
| 浮层 | `AnimalDialog` | `AnimalOption` | 示例封装弹窗 | [animal_dialog.md](huiyu-gui/documents/zh/animal_dialog.md)           |
| 动画 | `SpriteAnimation` | — | 逐帧图片 / 精灵图播放 | [sprite_animation.md](huiyu-gui/documents/zh/sprite_animation.md)     |
| 动画 | `FrameAnimation` | — | 每帧 `@triggered` 驱动 | [frame_animation.md](huiyu-gui/documents/zh/frame_animation.md)       |
| 动画 | `PropertyAnimation` | — | 目标属性 from→to 插值 | [property_animation.md](huiyu-gui/documents/zh/property_animation.md) |
| 动画 | `PathAnimation` | — | 目标控件沿路径运动 | [path_animation.md](huiyu-gui/documents/zh/path_animation.md)         |
| 动画 | `BehaviorAnimation` | — | 行为联动动画（滚动 / 手势驱动目标属性） | [behavior_animation.md](huiyu-gui/documents/zh/behavior_animation.md) |

### 2.2 非 DSL 组件（无 `.ui` 标签，Rust 侧 / 通用属性）

| 组件 | 分文档 | 入口 |
|------|--------|------|
| 边框样式 | [border.md](huiyu-gui/documents/zh/border.md) | 通用 `border` 属性 |
| 主题色彩 | [color.md](huiyu-gui/documents/zh/color.md) | `theme` / 颜色字面量 |
| 摄像头采集 | [camera.md](huiyu-gui/documents/zh/camera.md) | `global_api::camera_*` 门面（桌面 / Web / Android / iOS 四端各有采集后端，`open` 为异步受理）+ DSL `Surface` 承接上屏 |
| 麦克风采集 | [microphone.md](huiyu-gui/documents/zh/microphone.md) | `global_api::microphone_*` 门面（原生 cpal / Web `getUserMedia`，`open` 为异步受理；设备枚举 + 实时电平/PCM + WAV 录音） |
| 网卡与网络状态 | [network.md](huiyu-gui/documents/zh/network.md) | `global_api::network_*` 门面（原生 if-addrs 接口枚举；Web 为浏览器视角虚拟接口 + `navigator.onLine`） |
| USB 设备 | [usb.md](huiyu-gui/documents/zh/usb.md) | `global_api::usb_*` 门面（桌面 nusb：枚举 / 打开句柄 / bulk+中断读写 / 2s 轮询热插拔；Web/Android/iOS 未接入） |
| 运行期权限 | [permissions.md](huiyu-gui/documents/zh/permissions.md) | `global_api::permission_*` 门面（仅 Android：查询 / 发起授权框；清单声明由打包参数 `--permissions` 决定）；示例页 `ac/permissions` |
| 视图 / 命令门面 | [widget_factory.md](huiyu-gui/documents/zh/widget_factory.md) | `WidgetFactory::*`（视图注册、绑定同步、浮层显隐、Canvas/Surface/Tree/Video/RichEditor 命令式驱动） |
| 表达式绑定 | [binding_expression.md](huiyu-gui/documents/zh/binding_expression.md) | `{{表达式}}` 语法域、函数白名单、类型收敛、`$field` 作用域边界、诊断口径 |
| 条件分支指令 | [conditional_branch.md](huiyu-gui/documents/zh/conditional_branch.md) | `if` / `else-if` / `else` 连续兄弟互斥显隐的语法糖（折叠到 `hidden`、复用运行期求值出口；含 Repeater 行作用域） |
| 国际化 i18n | [i18n.md](huiyu-gui/documents/zh/i18n.md) | `tr` / `tr_fmt` 表达式函数 + `global_api::{tr, load_locale, set_locale}` 门面（Qt 风「源串即 key」+ 回退链；切换语言走全视图绑定重放、不重建；桌面读 `locales/*.toml`、Web/Android 需 baked catalog）；示例页 `ac/i18n` |
| 设置持久化 Settings | [settings.md](huiyu-gui/documents/zh/settings.md) | `global_api::settings_*` 门面（typed 键值 + 原子写 `.tmp`→`rename` + 节流；桌面落配置文件、Web/Android/iOS 内存降级不跨会话）；示例页 `ac/settings` |
| 命令行与单实例 | [app-args.md](huiyu-gui/documents/zh/app-args.md) | `argv::pre_parse`（`--hy-*` 框架保留 / `--` 之后透传）+ `global_api::app_args` + loopback TCP 单实例锁（次实例转发 argv 后退出、首实例尽力显窗）；桌面专属，Web/Android/iOS 不适用 |
| 文本测量 measure_text | [label.md](huiyu-gui/documents/zh/label.md#文本测量measure_text命令式) | `global_api::measure_text(text, style, max_width) -> (w, h)` + `MeasureStyle`（复用 `content_size_with_context` 同一布局侧估算出口、不写第二套；面向 `wrap_content` 调试与自绘预排，**非像素级真机度量**）；配合通用 `elide` / `max-lines`；示例页：组件示例库（全部组件 `ac/all_components`）→「文本溢出 elide/测量」分类 |
| 键盘导航 焦点链 | [focus_navigation.md](huiyu-gui/documents/zh/focus_navigation.md) | 通用 `focusable` / `tab-index` + Tab/Shift-Tab 焦点遍历 + `global_api::focus_next()/focus_prev()/focused_widget_id()` 门面（可聚焦件白名单写死、文本编辑器放行 Tab 缩进、模态焦点域封闭与归还含嵌套、`focus_ring_color` 走主题色）；示例页 `ac/focus_accessibility` |
| 声明式 Action | [action.md](huiyu-gui/documents/zh/action.md) | 视图内保留标签 `Action { id / text / shortcut / on-trigger }` + 消费点 `action: "save"`（Button/MenuItem/ToolButton 三引用折叠进**同一 handler + 同一快捷键**，快捷键复用既有全局表）；`Action` 走 `RESERVED_TAGS` 非可视件通道；示例页 `ac/focus_accessibility` |
| 状态机 / 声明式过渡 / 隐式动画 | [visual_state.md](huiyu-gui/documents/zh/visual_state.md) | 视图内保留标签 `VisualState { name / when / <覆盖块> }` + `VisualStateTransition { from / to / property / duration / easing }` + `ImplicitAnimation { property / duration / easing }`（宿主按**命名状态自我切换**、跃变时对数值/颜色**声明式补间**、隐式动画让宿主属性写入**自动过渡**；`when` 复用 M25 唯一求值器、V5 绑定优先、高频轮零补间；三标签走 `RESERVED_TAGS` 非可视件通道、仅作用宿主自身）；示例页：组件示例库（全部组件 `ac/all_components`）→「状态机/隐式动画」分类（-V4） |
| 无障碍查询（仅数据面） | [accessibility.md](huiyu-gui/documents/zh/accessibility.md) | 通用 `accessible-name` / `accessible-role` / `accessible-hidden` + `global_api::query_accessibility_tree(view_id) -> Vec<A11yNode>` 门面（源树遍历投影、`accessible-hidden` 子树不进树；**不含 UIA/AX/ATK 平台原生桥**）；示例页 `ac/focus_accessibility` |

> 上表组件**不在 `create_widget` 中**（无 `.ui` 标签）；而面包屑 / 菜单 / 工具栏 / 步骤条 / 上传 / 文件、消息、进度、动物弹窗等**均为 DSL 组件**，已列入 §2.1（其中对话框类另提供 `WidgetFactory::show_*` 命令式弹出）。

### 2.3 自绘组件重绘契约（Canvas / Surface）

`Canvas` 与 `Surface` 属**自绘组件**：内容不随数据绑定自动更新，何时重画 / 走哪条路径 / resize 后如何复原，全部由宿主视图在 `on_update` 里按契约实现。两者**共用同一套契约**（仅 Surface 无 `damage_rects` / `event-throttle` / `shape_count` 等 Canvas 专有 API）。

> ⚠ 本节的 `Surface` 是**组件**，与呈现层 trait `PresentSurface`（[§3.5](#35-分端渲染路径总览光栅--呈现层)）只差一个词、机制毫无关系：
> 前者的「双缓冲」换的是 `Vec<Shape>` **命令列表**，帧仍与相邻组件走同一条光栅与上屏通路；后者是「渲染帧 → 屏幕」的提交层，每窗一份。
> 逐维度对照与两条常见误读见 [§3.5 · 命名易混](#35-分端渲染路径总览光栅--呈现层)。

> 完整范式（渲染触发总纲、Resize 重绘 R-1/R-2、片段就绪首绘、全量 vs 增量、脏矩形、事件节流、分发与只读查询）见
> [Canvas · 重绘与刷新范式](huiyu-gui/documents/zh/canvas.md#重绘与刷新范式)，Surface 差异见
> [Surface · 重绘与刷新范式](huiyu-gui/documents/zh/surface.md#重绘与刷新范式与-canvas-共用契约)。

> **两条易踩的坑**（详见上述 canvas.md/surface.md）：
> - **一次性脏标记被快速连点重建提前消耗**→ 切页自绘页永久空白：侧栏 List `@click` 每次都发，连点会排队多条 `update_region`，共享的 `dirty` 被首条渲染消耗置 false，后续重建的空白曲面不再补绘。修法：补绘条件叠加**只读探测** `WidgetFactory::any_surface_blank()`（不标脏）自愈，并从源头对切页回调做**页码去重**。
> - **`update_region` 插槽首帧闪烁**：插槽内联默认内容若是稀疏占位、再在 `on_render` 异步 `update_region` 换入真实页，会先空白后跳出。改用在 `.ui` 里直接 `Include { src: "xxx.ui" }` **编译期内联**首屏真实内容，首帧即完整（见 §4.4）。

---

## 3. 快速开始

### 3.1 程序入口（`app_main!` 宏统一四端）

应用入口由门面宏 `app_main!` 在 **lib.rs crate 根**一次性生成桌面 / Web(WASM) / Android / iOS 四端入口，
启动页由宏参数指定（其余参数均可省略，每个参数行尾逗号必须保留）：

```rust
// src/lib.rs
pub mod view;   // #[view("zoo.ui")] 视图模块

fn configure(_app: &mut huiyu_gui_core::app::app::Application) { /* 主题等装配 */ }

huiyu_gui::app_main! {
    start_view = "zoo",                        // 与 #[view("zoo.ui")] 的视图名对应（启动页）
    configure = crate::configure,              // 可选：装配钩子 fn(&mut Application)
    assets = crate::assets::install_embedded_assets,     // 可选：Web/Android 内嵌资源注入（iOS 未内嵌，见 §10.4）
    desktop_setup = crate::init_logging,       // 可选：仅桌面前置（如日志）
}
```

桌面 bin 外壳仅两行（Web/Android/iOS 不经 `main`：wasm 由页面加载自动执行 `#[wasm_bindgen(start)]`
入口，Android 由系统按 `android_main` 导出符号调入，iOS 由 Xcode 壳的 `AppDelegate` 调
`huiyu_ios_main()`，三者均由宏生成）：

```rust
// src/main.rs
#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() { my_app::desktop_main(); }   // desktop_main() 由 app_main! 生成
```

展开规则与约束（函数参数需 `crate::` 全路径、wasm/android 目标需直接依赖
`wasm-bindgen` / `android-activity` 等）见宏定义处文档注释（`huiyu-gui/src/lib.rs`），
完整落地步骤对照 [§10](#10-打包发布) 与活样板 `huiyu-gui-example/src/lib.rs`。

### 3.2 视图模型（`zoo.rs`）

```rust
#[view("zoo.ui")]                 // 加载 assets/zoo.ui，并生成 ui_name / ui_str / ui_path 字段
pub struct ZooModel {
    pub options: Vec<ZooOption>,  // 可被 {{options}} 绑定
    pub data: Vec<ZooData>,       // 可被 {{data}} 绑定
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    // 视图创建后自动调用一次，用于初始化数据（时机语义与另外 4 个钩子见 [§3.7](#37-视图生命周期回调)）
    async fn on_create(&mut self) { /* 填充 options / data / ... */ }

    // UI 中 @click: "on_button_click" 对应的回调
    #[callback]
    async fn on_button_click(&mut self) {
        info!("[Zoo] Button clicked!");
    }
}
```

### 3.3 三个宏

- `#[view("xxx.ui")]`：声明结构体与 `assets/xxx.ui` 关联，生成 `ui_name` / `ui_str` / `ui_path` 字段与 `Default`，并处理 `{{字段}}` 绑定初始化。字段可加 `#[default = "字面量"]` 声明初值（走 `FromStr::from_str(lit).unwrap_or_default()`；解析失败回落 `Default::default()`）；同 impl 块若定义同步 `fn on_init(&mut self)`（无参、无返回），宏生成的 `new()` 会在 `Self::default()` 之后调用一次覆盖初值。详见 [§3.9](#39-字段初值-与-on_init-钩子)。
- `#[view_impl]`：用 `ctor` 以视图名（不含 `.ui`）注册视图工厂；为 `#[callback]` 方法生成 `CallbackHandler::handle_callback` 分发；支持生命周期方法 `on_create` / `on_destroy` / `on_update` / `on_render` / `on_leave`（各自的触发时机与调用点见 [§3.7](#37-视图生命周期回调)）。
- `#[callback]`：标注的异步方法可被 UI 的 `@事件` 绑定按方法名引用。

### 3.4 GPU 直出后端（`wgpu` / `3d` feature）

光栅与呈现是两个正交层（`Render` / `PresentSurface` trait，均定义于 `huiyu-gui-graphics`）。
GPU 直出的**全套实现**（`WgpuRender` GPU 光栅 + `GpuPresent` swapchain 呈现 + `render3d` 3D
子系统 + `window_parts` 建窗工厂）收敛在 `huiyu-gui-render-wgpu` crate，feature 门控：

- **桌面默认 tiny-skia CPU 软渲 + softbuffer 呈现（零回归）**；`--features wgpu` 切 GPU 直出；
- **Web 默认 wgpu 直出**（WebGPU）；可显式 `--no-default-features --features soft` 回退
  CPU 软渲 + `WebCanvasSurface`；
- `3d` 在 GPU 直出之上加 Scene3D PBR 合成，当前仅桌面（`glam`/`gltf` 为桌面专属依赖）。

```powershell
# 桌面 GPU 直出 + 3D 合成
cargo run -p huiyu-gui-example --features 3d
```

自己移植的应用，在应用 crate 的 `Cargo.toml` 加一段转发即可：

```toml
[features]
wgpu = ["huiyu-gui/wgpu"]
3d = ["huiyu-gui/3d"]
```

装配入口：桌面建窗走 core `create_window_parts()`（薄壳，开 `render-wgpu` 时转发
render-wgpu 的 `window_parts::create_gpu_window_parts`，泛型 rwh 窗口、不依赖 winit）；
Web 建窗由 `platform-web` 在异步任务里 await
`window_parts::create_gpu_window_parts_wasm`（canvas 构 `SurfaceTarget::Canvas` 传入）。

### 3.5 分端渲染路径总览（光栅 + 呈现层）

光栅有两档后端（tiny-skia CPU / wgpu GPU，feature 互斥）；呈现层由 `PresentSurface` trait
抽象（`Window.surface: Box<dyn PresentSurface>`）。**桌面**经 `create_window_parts()` 工厂装配；
**Android/Web/iOS** 需要平台专属句柄（`ANativeWindow` / `<canvas>` / `CAMetalLayer`），
由各自 platform 成员在建窗时直接注入：

```mermaid
flowchart TD
    EVT["事件 / 动画 / 回调触发重绘"] --> RDW["render_dirty_window() 或 draw()<br/>脏区增量 或 全量整树重建"]
    RDW --> RSEL{"光栅后端选择<br/>feature render-wgpu（门面 wgpu）"}
    RSEL -->|"关（桌面/Android/iOS 默认，Web soft）"| TINY["tiny-skia CPU 光栅化<br/>持久 pixmap（预乘 RGBA8）"]
    RSEL -->|"开（Web 默认开，桌面 opt-in）"| WGPR["WgpuRender GPU 光栅化<br/>离屏 → 持久 framebuffer 帧纹理"]
    TINY --> SEL{"呈现表面选择（PresentSurface）"}
    SEL -->|"桌面 win/linux 默认（mac 见下表）"| SB1["SoftbufferSurface（core）<br/>GDI / X11 CPU 拷贝"]
    SEL -->|"桌面 mac 默认"| MAC["MacSurface（core）<br/>CAMetalLayer 子层 drawable 上传"]
    SEL -->|"Android"| SB2["AndroidSurface（platform-android）<br/>present_rgba 零拷贝 + ANativeWindow 直写"]
    SEL -->|"iOS"| METAL["MetalSurface（platform-ios）<br/>CAMetalLayer drawable memcpy 后 present"]
    SEL -->|"Web soft"| WCV["WebCanvasSurface（platform-web）<br/>present_rgba 零拷贝 + 逐脏矩形 putImageData"]
    WGPR --> GPS["GpuPresent（render-wgpu）<br/>帧纹理 copy/blit 到 swapchain<br/>3d：同 pass 合成 Scene3D 离屏视口"]
```

| 端 | 光栅 | 呈现表面 | 上屏方式 | 备注 |
|------|------|----------|----------|------|
| 桌面（默认，win / linux） | tiny-skia CPU | `SoftbufferSurface`（core） | OS 图形接口 CPU 拷贝 | 支持 `present_with_damage` 脏区局部提交 |
| 桌面（默认，mac） | tiny-skia CPU | `MacSurface`（core，Metal） | `CAMetalLayer` 子层 drawable `replaceRegion` 整幅上传（`HYGUI_METAL_RESIDENT=1` 切到驻留纹理局部上传，见 §3.6 脏区三态的例外说明） | 绕开 softbuffer CG 后端每帧重建整幅 `CGImage` + WindowServer 整层重解码的 ~25ms 地板；构建失败或置 `HYGUI_SURFACE=softbuffer` 即回退上一行 |
| 桌面（`--features wgpu`） | `WgpuRender` GPU | `GpuPresent`（render-wgpu） | 逐脏矩形 `copy_texture_to_texture` | 无 CPU 回读；`3d` 改单 swapchain pass 全帧合成 |
| Android | tiny-skia CPU | `AndroidSurface`（platform-android） | 锁 `ANativeWindow` 缓冲后整幅 memcpy 写像素，guard 析构即 `unlockAndPost` | 无 GPU 路径；`present_rgba` 零拷贝取帧，省掉 softbuffer android 后端每帧的整幅转换 + 全幅分配 + 逐字节重排 |
| Web（默认） | `WgpuRender` GPU（WebGPU） | `GpuPresent`（render-wgpu） | canvas WebGPU swapchain | 异步建 device（`create_gpu_window_parts_wasm`） |
| Web（soft 回退） | tiny-skia CPU | `WebCanvasSurface`（platform-web） | 常驻 `ImageData` 原位写入 + 逐脏矩形 `putImageData` | `present_rgba` 零拷贝取帧；需 `--no-default-features --features soft` |
| iOS | tiny-skia CPU | `MetalSurface`（platform-ios） | `CAMetalLayer` drawable 整幅上传（同上，`HYGUI_METAL_RESIDENT=1` 走驻留通路） | softbuffer 无 iOS 后端；drawable 池化 ⇒ **直写通路**拿不到脏区收益 |

**命名易混：`Surface`（组件）≠ `PresentSurface`（呈现层）**——两个名字只差一个词，却分处**视图层**与**提交层**、机制毫无关系，
是「摄像头 / 视频帧该落在哪」这类选型问题上最常踩的坑。逐维度对照：

| 维度 | `Surface`（自绘**组件**） | `PresentSurface`（**呈现层** trait） |
|------|--------------------------|-------------------------------------|
| 定义处 | `huiyu-gui-core/src/component/widget/surface.rs`（`.ui` 里写 `Surface { id: … }`，建件点在 `widget_trait.rs` 的 `create_widget`） | `huiyu-gui-graphics/src/render.rs`（与光栅层 `Render` 同文件、互为正交两层） |
| 架构位置 | 视图树里的**一个节点**，与 `Canvas` 同属自绘件（见 [§2.3](#23-自绘组件重绘契约canvas--surface)） | **每窗一份**：`Window.surface: Box<dyn PresentSurface>`（`huiyu-gui-core/src/window/window.rs`），即上图的右半边 |
| 「缓冲」指什么 | **命令**双缓冲 `Vec<Shape>`：`lock_canvas()` 清后备 → 画 → `unlock_canvas_and_post()` 换到前台并标脏 | **像素**目标缓冲：softbuffer 窗口后备缓冲 / wgpu swapchain 纹理 / `CAMetalLayer` drawable / `ANativeWindow` 缓冲 |
| 一帧怎么到屏幕 | `render` 把前台 shape 裁剪到曲面矩形后逐条 `draw_shape` 压回**同一个** `Render`，与相邻组件一起光栅、一起提交 | 只负责最后一段「渲染帧 → 屏幕」：`resize` / `present`，按脏区局部或整幅提交；另有 `requires_main_thread_present()`（mac 旧同步档） |
| 谁实作 | 框架内置，**四端同一份**，应用不可替换 | 后端各一份：`SoftbufferSurface` / `MacSurface` 在 core，`GpuPresent` 在 render-wgpu，`AndroidSurface` / `MetalSurface` / `WebCanvasSurface` 在三个 platform 成员 |
| 应用怎么选 | 高频帧与自定义绘制的**默认载体**（摄像头预览即 `Surface` + `Shape::Image`，见 [camera.md](huiyu-gui/documents/zh/camera.md)） | **不由应用挑**：换呈现方式只能换 feature（`wgpu`）或换端；应用能主动用的是它的**能力扩展** `stream_hub`（见下） |

两条核实过的推论，写在这里以免继续被误读：

- **「`Surface` 有双缓冲 ⇒ 它是一块独立呈现面、视频帧不被 UI 重绘牵连」——不成立。** 桌面 / Web / iOS 上 `Surface` 组件换的只是一层
  命令列表，帧照旧走 UI 的光栅与整幅上屏（wgpu 档即 msaa → resolve → 合成）。全仓唯一「直写平台表面」的是 **Android 的呈现面**
  `AndroidSurface`（`huiyu-gui-platform-android/src/surface.rs`，锁 `ANativeWindow` 缓冲整幅拷贝）——⚠ 它是 `PresentSurface` 的实现，
  **与 `Surface` 组件无关，只是文件名撞了**。
- **要「高频帧不被 UI 重绘牵连」，落点在 `PresentSurface::stream_hub`（流层，M105），不在 `Surface` 组件。** 应用侧解码 / 采集线程经
  `Application::stream_surface()` 拿到 `StreamSurface`，`acquire_layer` 申请一块**该层自持的纹理**，逐帧 `StreamHandle::push_frame`
  交入预乘 RGBA8（生产者不碰 GPU、可在任意线程），**不进** UI 光栅通道，仅在 present 时与 UI 画面合成一次；层也可声明画在 UI 之下
  （须 UI 侧对该矩形调 `Render::punch_transparent` 打洞，否则表现为不可见）。交帧后仍须自行唤醒一次重绘
  （`Application::request_redraw_dirty()`）——层里没有定时器。目前**只有 `GpuPresent` 实作**，其余呈现面走 trait 默认 `None` ⇒ 取不到就应
  自动回落 `Surface` 组件通路；`Camera` / `Video` 组件也**尚未**接线到流层（Roadmap M105·A3）。⚠ 这条**仍然不是硬件视频层**：
  swapchain 每次 acquire 内容未定义，只要提交就得整幅重建可见画面——「独立」只落在**纹理所有权 + 更新相位 + 绕过 UI 光栅通道**
  三点上。契约、无头用例与真机读数见 [RoadmapFinished · M105](huiyu-gui/roadmap/RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)
  一节（原并列为出处的仓根流媒体建议文档已于 2026-12-08 删除，其载体选型结论已收进本节与 M105 归档章）。

> 上表只对照了本框架内两个同名概念。与 Android 官方 `SurfaceView` 的**功能级差异**（是否走硬件合成、能否跨线程 `lockCanvas`、`z-order-on-top` 是否真实生效、尺寸变化时旧帧处理路径）见 [surface.md · 与 Android SurfaceView 的差异](huiyu-gui/documents/zh/surface.md#与-android-surfaceview-的差异)——本框架的 `Surface` **仿的是 API 语义、不是硬件模型**，同名不等于同机制。

> 同批代码里还有两个**同名但无关**的第三方类型：`softbuffer::Surface`（core 构造 `SoftbufferSurface` 时内部持有）与
> wgpu 的 `SurfaceTarget`（Web 建窗把 `<canvas>` 构进去，见 §3.4）。

**渲染分辨率封顶（`render_scale`）**：core `Window` 另持 `render_scale`（与 `scale_factor` 分离），
把二者拆成两面——**呈现面恒为 OS 物理尺寸**，**渲染面 = 物理尺寸 × `render_scale`**，设备缩放用
`scale_factor × render_scale`；渲染完由光栅器在拷入呈现缓冲时**最近邻上采样**铺满
（`supports_upscale_output` + `set_output_size`，默认实现为不支持的降级＝按渲染面尺寸呈现）。
光栅与拷贝像素数按 `r²` 下降。输入坐标换算
仍用真 `scale_factor`，命中测试与布局不受影响。档位来源：`.ui` 根 `Window` 的 `render-scale` 属性、
`global_api::set_current_window_render_scale` / `set_window_render_scale`；Web 另由 `web_render_scale(dpr)`
求值，上限常量 `WEB_RENDER_SCALE_CAP`（`huiyu-gui-platform-web/src/handler.rs`）现为 `f32::MAX` = **不降采样**
（降采样会让高分屏文字发虚，而卡顿主因已由逐脏矩形上传解决）。

> **为什么不是「缩小呈现面让合成器拉伸」？** softbuffer 0.4 两个桌面后端都不做缩放：mac `cg.rs` 用
> `kCAGravityTopLeft` 1:1 贴图、win32 用 `Gdi::BitBlt(SRCCOPY)` 同坐标拷贝，呈现面小于表面时画面只占左上角。
> 故缩放必须由我们能控制的拷贝段（GPU 后端的 blit）完成，而非依赖合成器。
>
> **坑：OS 事件会把封顶抹掉。** 每次 `WindowEvent::Resized` 都要走
> `Window::sync_surface_transition()`（macOS 启动即发一次 `Resized`），它与 `resize_surface` 必须共用
> `scaled_render_size()` / `render_device_scale()` 两个助手，否则档位被整体还原回物理 2×。
>
> **坑：`.ui` 是编译期内嵌的。** `#[view]` 宏生成 `include_str!("../assets/ui/{name}.ui")`，
> 运行期改 `.ui` 再跑同一个二进制毫无影响——调档位必须重新构建才能测量。

> **为什么 `3d` 是桌面专属？** wgpu 本身跨平台（Vulkan/Metal/DX12/WebGPU），GPU 直出路径
> 桌面与 Web 均已接通；`3d`（Scene3D 组件 + render3d）受 `glam`/`gltf` 的桌面 target 声明
> 限制，wasm 下开启会因依赖无法解析而编译失败——属尚未接线的独立移植任务。
>
> 源码锚点：`Render` / `PresentSurface` trait 见 `huiyu-gui-graphics/src/render.rs`；
> `SoftbufferSurface` / `create_present_surface` / `create_window_parts`（薄壳）见
> `huiyu-gui-core/src/window/window.rs`；`WgpuRender` / `GpuPresent` / `window_parts` / `render3d`
> 全部在 `huiyu-gui-render-wgpu/src/`；`MetalSurface` 见 `huiyu-gui-platform-ios/src/metal_surface.rs`；
> `AndroidSurface` 见 `huiyu-gui-platform-android/src/surface.rs`；
> `WebCanvasSurface` 见 `huiyu-gui-platform-web/src/web_surface.rs`。

### 3.6 2D 图层模型与渲染管线

§3.4/§3.5 讲「一帧怎么**上屏**」，本节讲一帧怎么**画出来**。2D 侧不是 GPU 多层合成架构，
而是「**延迟显示列表 + 持久像素画布 + 脏矩形记账 + 浮层背景快照**」的 CPU 单管线：
光栅全部由 `huiyu-gui-render-tiny-skia` 的 `TinySkiaRender` 完成，帧调度状态机在
`huiyu-gui-core/src/app/app.rs` 的 `render_dirty_window()`。

```mermaid
flowchart TD
    A["组件树 render 阶段<br/>widget.render() 不直接写像素"] -->|"draw_shape / draw_image<br/>压入时烘焙当前裁剪交集"| B["显示列表 layers[0]<br/>Shape 图元（矩形/多边形/圆/线/文本/位图…）"]
    B -->|"present 时逐图元回放（flush_shapes / 呈现路径内联 dispatch）<br/>或 save_background 快照前显式 flush_shapes()"| C["tiny-skia CPU 逐图元光栅化<br/>登记脏区"]
    C --> D["持久 pixmap 画布<br/>（帧间不清空、不交换）"]
    D --> E["脏区记账 present_rects<br/>None＝全量 / Some(空)＝跳过 / Some(rects)＝局部"]
    E --> F["呈现层上屏（§3.4 / §3.5）<br/>softbuffer / wgpu / Metal / canvas"]
```

#### 图层＝单层显示列表（延迟光栅化）

`Layer`（`huiyu-gui-graphics/src/layer.rs`）= 一组 `Shape` 图元 + 尺寸；渲染器的 `layers`
是图层栈类型，但**当前全管线只用 `layers[0]` 单层**——组件 `render()` 阶段只把图元按绘制
顺序追加进列表，真正的像素写入推迟到回放（`flush_shapes()`，或呈现路径内的同构 dispatch）。
因此：

- **z-order 由声明/绘制顺序决定**（后画的盖先画的），不存在独立图层序——`Surface` 的
  `z-order-on-top` 只是合成提示，`Html` 原生 WebView 叠加是例外（系统合成器负责）。
- 位图（含每帧视频）也封装成 `Shape::Image` 入列延迟合成，而非即时写 pixmap，保证脏区
  记账、裁剪、预乘转换在一处统一处理。
- 文本经 cosmic-text shaping + swash 栅格化，测量宽度与字形位图各有缓存，
  `scale_factor` 变化时统一失效。

#### 裁剪：压入时烘焙、回放时按 mask 复用

渲染器维护逻辑坐标的 `clip_stack`（组件 `push_clip`/`pop_clip` 进出）。因回放时裁剪栈已
变化，`draw_shape` 在**压入时**就把栈上全部矩形的**交集**烘焙进图元属性——嵌套容器
（如 ScrollView 内 List）的子件永远受父视口约束，不会因子件自身 push 而「逃逸」。本框架
裁剪区恒为轴对齐矩形，回放矢量图元时把矩形物化成 tiny-skia `Mask` 参与 fill/stroke；
mask 按「裁剪窗矩形签名」做 **3 槽 LRU 缓存**（`ClipMaskCache`，覆盖「主滚动区 + 内嵌表格/
标签页」交替裁剪的常见场景）：同一父视口下的多个子件直接复用，跳过重建遮罩；**切换到新 clip 时也不再整幅 `mask.clear()`**（tiny-skia 要求遮罩与 pixmap 同
尺寸，典型 2MB memset），而是只清上一轮 `fill_path` 真正写脏的那块（缓存里的 `filled` 区域，
遮罩只有这一处写入入口，故非零区必落在旧 clip 矩形内）——代价与裁剪窗面积成正比而非与全屏
成正比（页内多个不同视口——ScrollView + Table + Tab 等——交替裁剪时每帧固定耗时的主因）。
滚动位移在分数缩放下按**物理像素**吸附（`(offset·sf).round()/sf`），避免半像素错位导致的
文字模糊与接缝条纹。

#### 渐变直填快路（线性渐变矩形）

tiny-skia 的渐变 shader 逐像素求值：整窗 `2160×1440` 的单条 `linear-gradient` 背景实测
**40~55ms**（约占整帧光栅的一半）。本框架的渐变全部来自 CSS 语义的 `linear-gradient(dir, …)`，
颜色只依赖沿方向的标量投影 `t`，因此 `draw_rectangle` 在「无圆角 / 无描边 / 无用户变换 / 四边设备
像素对齐」时走 `fill_linear_gradient()` 直填，按方向分三档：

| 情形 | 做法 | 成本（3.1M px） |
|------|------|-----------------|
| 轴向（一整行的 `t` 跨度不足半级） | 每行/每列算一次颜色，整段 `fill_span`（16B 步长整块写） | 数 ms |
| 其余方向（含整窗 `135deg`） | `t∈[0,1]` 预烘成 1024 级色表（4KB，在 L1），逐行 `i32` 定点推进 `t`，每像素「加法+移位+查表+32 位 store」 | **3.5~6.7ms**（1.1~2.1ns/px） |

护栏三条：①相邻色标间距 < 1/1023 且颜色差 > 4/255 → 交回 shader（否则量化把该段压成一级，
出现色阶断层）；②四边必须落在设备像素上（分数边界需抗锯齿）；③量化误差上界为「半级」＝
色标总跨度/2046（白→黑也只有 0.125/255），低于 8 位输出的一个台阶。等价性由
`gradient_fast_path_tests` 用「`paint_for` + `fill_rect` 旧路径」作参考逐像素对照（容差 2/255）。

> **诊断口径**：`render_to_buffer` 每帧打一行 `raster cost … max … us, slow>1ms N` 的**分相计时**，
> 外加 `slow shapes:` 明细（>800µs 图元的类型/几何/裁剪窗/圆角/渐变标记，top-8）、渐变快路命中时的
> `grad 直填 WxH 设备 px（横向/纵向/斜向）：… us`，以及行带并行的 `par N 带 × Hpx 最慢带 … 各带合计 …`
> （墙钟取最慢带，合计用于估并行加速比）。逐图元一次 `Instant::now()` 约 20ns（本页 166 个图元合计
> ~3µs），故**默认开启**，`HYGUI_RASTER_PROFILE=0` 可整体关掉。调优必须看
> 「**命中时**才打」的成功日志，不能只凭「没有『未接管』日志」推断快路生效——曾经因为诊断行被
> 采样脚本 `head` 截断，把「快路从未接管（整窗背景是 135° 斜向）」误判成「已接管」。

#### 裁剪遮罩的免付：包含关系 + 裁几何

tiny-skia 只要 `fill_path`/`fill_rect` 拿到 `Mask`，逐像素就从「直写」退化为「读 u8 遮罩 +
混合」——**同一个图形贵 14~46 倍**（370×400 圆角矩形无遮罩 97.5µs / 带全屏遮罩 1379µs；同面积
`fill_rect` 20.7µs / 950µs，约 10ns/px）。而本框架的裁剪区恒为轴对齐矩形，绝大多数图元本就
完整落在视口内部，遮罩对每个被触及像素都是满覆盖 255，纯属白付。故有两级免付：

1. **包含关系免遮罩**（`draw_path`）：形状包围盒（含描边垫 + 1px AA 余量）完整落在「裁剪矩形 ∩
   画布」内 ⇒ 直接不传 `Mask`，连遮罩槽都不碰（也不再触发 mask 未命中的「清旧区 + 整幅重填」，
   那是 ms 级）。判定用**交集**：裁剪窗越出画布的部分没有遮罩像素；逻辑坐标包围盒要先乘
   `scale_factor` 才能与设备坐标的裁剪窗比较。覆盖全部矢量图元（圆/椭圆/多边形/描边/弧/扇形）。
2. **裁几何**（`fill_clipped_round_rect`）：ScrollView 首尾总有半张卡片被视口边缘切到，切口落在
   **直边**上时可见区域仍是一个圆角矩形（被切那侧圆角归零），把几何裁小后直绘与遮罩硬切逐像素
   等价。三道回退护栏：切口切进四角圆弧（残弧不能近似成直角）、裁剪边非设备整像素（硬切会比
   遮罩的 AA 边多覆盖近半像素）、填充是渐变（端点绑定原矩形包围盒，换路径配色会整体漂移）。

实测（1.0 档 2160×1440，ScrollView 里 7~8 张圆角卡片）：单张 1.4~2.9ms → 全部降到 800µs 以下、
**从慢图元榜单消失**；首帧 `present` 60.4 → **33.3ms**（其中 `raster` 50.9 → 24.0ms，稳态
`raster` 13.7~19.4ms）。等价性由 `clip_mask_shape_inside_tests` 用「原路径 + 遮罩」作参考
**逐字节**对照，并断言命中时遮罩缓存计数为 0——正信号，不靠「没有『未接管』日志」推断。

#### 文本两趟化：把 shaping/字形栅格移出并行区

cosmic-text 的 `shape_until_scroll` 与 swash 的字形栅格化都要独占 `&mut FontSystem` /
`&mut SwashCache`，**天生互斥**：若让并行的各带在绘制途中各自抢锁，它们只会在同一把锁上排队，
白付竞争后比串行还慢。故文本绘制拆成两趟：

1. **第一趟（串行）** `warm_text_snapshot()`：遍历本帧图层，把所有 `Shape::Text` 预热成只读快照
   `Arc<TextSnapshot>`（`(内容,字体族,字号,颜色,缩放,字重,样式)` → `Arc<CachedTextBitmap>`）。
   整趟只加一次锁；同一帧内重复出现的文本（列表每行的同名列）只光栅化一次。
2. **第二趟（并行）** `draw_text_shape` 只查表 + blit：命中即写像素，**不再碰字体系统**。
   带模式走到「未命中」属预热漏项（两趟收集范围不一致的信号），会打一条日志。

顺序路径（无并行）`text_snapshot` 为 `None`，仍查原缓存表，行为与旧实现一致。实测首帧 62 个文本
图元：串行 `text` 桶 14.9~22.2ms → 各带合计 **2.5~3.6ms**（余下全在串行预热段）。

#### 行带并行光栅（feature `hy-par-raster`，默认关）

按图元并行会破坏 z 序（重叠图元必须串行合成），故只能**按行带**并行：把画布 y 范围切成 N 条带，
每条带一个只有带高的 pixmap + 独立坐标平移，带内严格按原顺序重放**全部**图元，带间像素不相交
⇒ 语义与串行完全等价。实现要点：

- **坐标**：主实例多两个字段 `band_y0`（`Some` 即带模式）/ `full_h`（整幅高）。所有 `draw_*` 经
  `scale_transform()` 自动落带（纵向平移 `-y0`），文本 blit 与裁剪矩形同步平移。带外的行不是
  「裁剪边界」而是**根本不存在**——凡是「是否覆盖整幅画布」的判定都必须用 `full_h`，用带高会把
  跨带图元误判成「没覆盖满」。
- **共享**：带实例除画布几何外全部 `Arc` 共享主实例的字体系统、字形缓存、宽度缓存。
- **写回**：`thread::scope` + `chunks_mut(band_h*stride)`，各带画完直接写自己那段行区间，
  **零中间缓冲**（不是「先合成再整体拷贝」）。带 pixmap 入池复用，省掉每帧新建 N 块 3MB 的零初始化。
- **门控**（不做门控反而掉帧）：图元数 < 24、带高 < 96px、核数 < 2 一律走原顺序路径；
  `HYGUI_PAR_RASTER=0` 运行期一键回退（A/B 用），`HYGUI_PAR_RASTER_BANDS=<n>` 覆盖带数。
- **同源 dispatch**：顺序路径与各带都调同一个 `draw_one`，避免「某些图元在并行下消失」的分叉。

实测（本机 2 物理核/4 逻辑核，1.0 档 2160×1440，166 图元）：首帧 `raster` 30.5 → **25.7ms（−16%）**；
临界路径（最慢带）8.3~11.1ms；带数越多临界路径越短、但各带合计越大（2 带 19.1 → 4 带 28.6ms，
每带各有一套遮罩缓存与 paint 重建）。首帧只拿到 16% 是因为 shaping/字形栅格全在**串行预热段**
（约 19~21ms，占首帧 raster 的 2/3）；稳态下这段近乎归零，墙钟 ≈ 最慢带，推算 1.6~2.3×。
完整数据、三个踩坑与单测清单见 Roadmap M19 的 T3⑤/T3⑥ 条。

#### 持久画布与滚动重绘

`pixmap` 跨帧**不清空、无双缓冲交换**（换缓冲方案会让未重绘组件隔帧回退、且每帧多一次
整幅拷贝）：增量帧只在上一帧像素上覆盖重绘变化组件。ScrollView 滚动走「清空内容区 +
视口裁剪内整页重绘」，**不复用**上一帧像素。早期为移动端性能启用的 `blit_scroll()` 条带
复用（在 pixmap 上把可视区逐行 memmove 平移，随后只补绘新露出的窄条）会残留未被补绘
条带覆盖的旧帧像素，且这类像素之后只会跟着平移继续搬运、无法自愈，叠加后形成竖直拖影
（Android 触屏拖动最明显），故已在所有平台**默认关闭**，仅保留环境变量
`HYGUI_SCROLL_BLIT=1` 供性能对比时临时开启。resize 重建缓冲当帧标记
`frame_reusable = false` 强制全量提交，之后恢复增量。

#### 滚动帧成本构成与两处冗余写入消除

离线探针（`scrollview.rs` 的 `scroll_frame_perf_probe`，文本密集页 @2160×1440 scale 2，
中位数）把一帧滚动拆成三相计量，结论是**剩余成本几乎全在「往像素上写」而不是「算」**：

| 相 | 内容 | 优化前 | 优化后（mac 口径） |
|----|------|--------|--------------------|
| 内容记录 | `ScrollView::render` 登记图元 + 立即执行的 `clear_rect` | 0.68ms | **0.03ms** |
| raster | 图元 → pixmap（填充 + 文字混合） | 3.95ms | **3.17ms** |
| copy | pixmap → 呈现缓冲（RGBA8→0RGB 重排） | 2.79ms 串行 / 1.54ms 并行 | **0.93ms** |
| 合计 | | 7.31ms 串行 / 5.71ms 并行 | **4.14ms** |

据此消掉两处整视口级别的重复写入，二者都只在**全量重绘路径**生效：

- **容器 `clear_rect` 消除**：底色是不透明纯色时紧随其后的底色填充会逐像素改写同一矩形，
  那一遍擦除纯属白付。前提条件 `int_scale && alpha == 255`：分数 DPI 下 `clear_rect` 的物理
  取整与填充裁剪求交可能差一列，省掉擦除就会把陈旧像素留在那列上（正是「滚动残影」那类
  **不可自愈**缺陷），故宁多付一遍铺底。
- **子件同色铺底消除**（`ChildCoat`，`HYGUI_CHILD_COAT=0` 回退）：容器刚把整块内容区铺成
  不透明纯色，视口内每个 Label 再铺一遍自己的同色底等于又写了一整个视口。是否可省**逐帧
  逐件核对**：① 子件解析底色与父层底色含 alpha 全等；② 子件条带（含为擦旧文字准备的
  `prev_bg_w` 区段）与本帧此前绘制过的兄弟矩形互不相交；③ 此前只画过 Label（非 Label 的
  真实绘制范围无从确证 → 整帧作废）；④ 整数 DPI 且无网格底纹。任一不满足即退回自铺，
  一帧内自愈、不留任何跨帧状态。
- **copy 相 swizzle 向量化**：`chunks_exact(4).enumerate()` 的逐字节拼法无法向量化，改为
  一次 4 字节读成 u32 后做 lane-wise 变换（`swizzle_rgba_to_0rgb`，纯安全代码、不依赖起址
  对齐）。同尺寸整幅对照：4051µs（3.1GB/s）→ 1057µs（11.8GB/s）。

守护测试：`child_coat_tests` 五条用例做「只切开关、逐像素比对」的等价性断言并校验省掉/
保留的遍数下界（防止两边都没省的空转），外加毒色测试——整块画布涂红后逼一次全量重绘，
结果不得残留任何毒色像素（整数与分数 DPI 两档都跑）。`swizzle_copy_tests` 对 swizzle
逐字节比对历史实现（含非对齐起点、源/目的长度不等）。

#### 脏区记账与提交决策

每个光栅操作即时登记脏区（矢量图元集中在 `draw_path` 一处：包围盒含用户变换、描边宽度
外扩、并与裁剪窗求交）。`full_damage` 原子标记覆盖首帧、resize、`clear()`、主题底色变化
等整屏场景。呈现路径有四条取帧形态：`render_to_buffer`（写 softbuffer `&[u32]`，逐像素 RGBA8→0RGB 重排）、
`render_to_rgba`（写 wgpu staging `Vec<u8>`，无重排）、`present_rgba`（**零拷贝**：把 tiny-skia 的
pixmap 本体连同脏区直接回调给呈现层，Web `<canvas>` 与 Android `AndroidSurface` 用，省掉一份全幅
RGBA 后备与每帧整幅 memcpy）、以及 `render_to_buffer_rgba`（仅作为 `present_rgba` 默认实现给不认识
RGBA 内部缓冲的渲染器兜底）。四条路径的脏区策略完全一致（无变化→跳过、整幅/超 60%→全量、否则逐矩形）。
**图元 dispatch 已收敛到单一入口**：四条路径都经 `flush_layers()` → `rasterize_layers()` → `draw_one()`
（行带并行也在 `rasterize_layers` 内部改道，各带调同一个 `draw_one`），新增图元变体只改 `draw_one`
一处即可，不会再出现「某条路径漏画某图元」。**脏区三态归一尚未完全收敛**：`present_rgba` 走
`take_frame_damage()`（把三态归一成 `FrameDamage::{Skip,Full,Rects}` 并统一把矩形裁到画布内），
`render_to_buffer` / `render_to_rgba` 仍在函数体内联同一套判定——**改判定口径时这几处必须同步改**。
脏区归并为三态：

| present_rects | 语义 |
|---------------|------|
| `Some(空)` | 画面无变化 → 呈现层**整帧跳过提交** |
| `None` | 全量提交（`full_damage`，或脏区总面积超窗口 **60%** 时升级为全量，逐块反而更慢） |
| `Some(rects)` | 只提交脏矩形（softbuffer `present_with_damage` / wgpu 局部上传记账 / canvas 逐矩形 `putImageData` 的 dirty 参数） |

> **例外：Metal 呈现面（mac `MacSurface` / iOS `MetalSurface`）的直写通路拿不到脏区收益。**
> `nextDrawable` 返回的 drawable 是池化的、内容未定义，无法只更新脏区，故该通路走 `render_to_buffer` +
> **始终整幅** `replaceRegion` 上传；仅靠 `Some(空)` 跳过无变化的帧（否则空闲时白耗 GPU 并闪烁）。
>
> **M102·T3（2026-12-08 落码，缺省关）提供了第二条通路**：置 `HYGUI_METAL_RESIDENT=1` 后，CPU 只把本帧脏区
> `replaceRegion` 进自建的**驻留三缓冲纹理**（`MTLStorageModeShared`），再 `nextDrawable` + 一条 blit **整幅**
> 拷进 drawable——省掉的是「整幅 CPU→GPU 上传」那一段，blit 仍整幅（drawable 内容未定义这一点不会因为驻留纹理而改变，
> 池化 drawable 上一轮的内容不能假设还是本 UI 的）。脏区→上传矩形的折算、damage 内 alpha 补齐两个决策都在
> `huiyu-gui-graphics/src/render.rs`（`upload_regions` / `force_opaque_in_damage`，cfg-free + 常驻单测）。
> ⚠ **该通路的收益与画面正确性只有 mac / iOS 真机能取证**（撕裂 / 闪烁 / vsync 对齐），四条判据在册未勾，
> 故默认**关**；见 [Roadmap.md · M102](huiyu-gui/roadmap/Roadmap.md#m102--提交面优化cpu-提交链路softbuffergdi--macos-iosurface2026-12-05-立项)。
>
> **例外：Android `AndroidSurface` 也拿不到脏区收益。** `ANativeWindow` 没有 buffer age 查询，
> `lock()` 拿到的可能是队列里任意一张缓冲（典型双缓冲即两帧前的内容），只写本帧脏区会让其余像素
> 停在旧帧；故它走 `present_rgba` 但**始终整幅**写入，仅用 `Some(空)` 跳过无变化的帧。相较旧路径
> （softbuffer android 后端 `age()` 恒 0 → 每帧强制整幅 + `vec![0; w*h]` 重建缓冲 + 逐字节重排，
> 1080×2400 桌面基准实测约 5.4ms/帧固定成本），省掉两次整幅遍历与一次全幅分配，滚动帧的固定税降到一次 memcpy。
>
> `present_rgba` 交出的像素切片**只在回调期间有效**（即渲染器的 pixmap 本体，下一帧会改写它），
> 呈现层不得跨帧持有，必须当场写进自己的缓冲（Web 侧就是当场写进常驻 `ImageData`）。

#### 浮层的「分层」：背景快照式两段合成

Dialog / Popup / Tooltip / 菜单等浮层**没有独立像素图层**，基础层与浮层的合成由
`render_dirty_window()` 状态机借一次全幅像素拷贝完成（`save_background` = clone pixmap，
`restore_background` = 整幅拷回并置 `full_damage`）：

1. **浮层弹出帧**：先脏组件重绘 + `flush_shapes()` 落像素（顺序不能反，否则快照存到
   clear 后的纯色底，收起浮层后整页变黑）→ `save_background()` → 叠画 overlay 与
   Notification（通知永远最顶）→ present。
2. **浮层悬停/动画帧**：`restore_background()` 还原干净基础层 → 只重画 overlay → present，
   **不重绘任何基础层组件**——这是浮层交互不掉帧的关键。
3. **浮层关闭帧**：还原背景 → 只补绘因浮层移除而变脏的组件（如 Select 收起的箭头）。

整树重绘（切页 / `needs_full_render`）则清背景快照走全量分支，避免旧页快照残留。

#### 全量重绘 vs 增量脏渲染（`needs_full_render`）

`render_dirty_window`（`app.rs`）每帧在两条路里二选一：**增量脏渲染**（只重绘 `dirty_widgets`
命中的组件，`render_dirty_widgets_only`）与**全量重绘**（`clear` 整帧 + 整棵
`render_tree_for_view_sync` + 常驻层 + overlay + present）。`WidgetRegistry::needs_full_render`
是切到后者的总开关——命中即下一帧强制走全量。绝大多数帧都该走增量，置全量是「重锤」，滥用会显著
拖慢渲染（`widget_trait.rs` 现存 **89 处** `needs_full_render = true`，几乎全归下面三类成因）。

**必须置全量的三类成因**：

| 成因 | 典型场景 | 为何增量擦不净 |
|------|----------|----------------|
| 目标件不在脏区体系 | Tab 页内件 / ScrollView 内部件 / Splitter 面板子件 / Dialog·Drawer·FloatLayout 内容件设属性或下钻灌数据 | 这些子件不进顶层 `widgets`，`render_dirty_widgets_only` 根本触达不到，只能整树重画 |
| 可见行数 / 命中区变化 | Tree 展开收起、Tab 切页 / 增删标签、Label 文本变短、Mask 显隐、Pagination 高亮 | 旧像素所在区域本帧不再被任何脏件覆盖，增量不清底 → 残影 |
| 浮层 / 模态框**关闭** | ContextMenu 点外关闭、FileDialog / MessageBox / ProgressDialog / AnimalDialog 关闭 | 关闭帧要恢复被遮住的宿主内容；内部源件不在脏区体系 |

**刻意不置全量（已降级为半增量合成）的关键边界**：

- **顶层件浮层的显隐跃变**（`show_/hide_float_layout`、`show_/hide_speed_dial`、`show_/hide_dialog`、
  `show_/hide_drawer`、`show_popup`、`show_/hide_tooltip` 等）：`register_overlay` 只置 `overlay_changed`、
  `unregister_overlay` 置 `overlay_removed + overlay_changed`，自然落入上一节的半增量合成分支，
  **不需要**全量——前提是浮层源件为**顶层件**且其 id 在 `widgets` 脏区体系内。给这类路径补
  `needs_full_render` 属过度重锤（本轮即有一处旧测试误断言此标志、后按合成契约校正）。
- **例外：通知**（`add_/remove_/update_notification`）**必须保持全量**——`notification_dirty` 不在
  `render_dirty_window` 的渲染门控内，去全量则无脏信号 → 命中早退门 → 通知根本不绘制、消失也擦不掉残留。
- **例外：内部件的浮层收起**（DatePicker / ColorPicker / Cascader / TreeSelect）——其宿主可能是
  ScrollView **内部件**，脏区体系触不到输入框，收起仍须全量刷新。

**两条通用红线**：

1. **值不变不标脏**：绑定重放（`set_widget_attr` 等）在每次事件回调后整体跑一遍，同值重放**不得**置
   `needs_full_render` / 登记 Overlay，否则每帧退化为整屏重合成（实测高分屏单帧 present ≈ 32 ms，直接
   钉死 UI 线程，表现为「打开工程后卡死、项目树点不开」）。
2. **别在 `on_update` 里放无条件全量副作用**（整屏标脏、`show_*` / `hide_*`）：`on_update` 位于渲染链
   末端，这样做会自激成持续重绘循环（见 §3.7「六条易踩的时机语义」第 4 条）；显隐意图应用
   `{{字段}}` 声明式绑定表达。

> 源码锚点：两条路的分派见 `huiyu-gui-core/src/app/app.rs` 的 `render_dirty_window`；全部触发点可直接
> 检索 `huiyu-gui-core/src/component/widget/widget_trait.rs` 内的 `needs_full_render = true`（按上表三类成因归类阅读即可）。

#### 自绘组件与视频：共用同一管线

- **Video**：原生端解码在后台线程，UI 侧只把最新帧作为 `Shape::Image` 塞进共享管线，没有
  自己的渲染通道；**Web(wasm32) 例外**——浏览器里跑不了 Rust 解码线程，由 `platform-web`
  叠加一个浏览器原生 `<video>`（本地 Blob / 远程 URL 直通 / `.m3u8`→hls.js / `.flv`→mpegts.js），
  解码与上屏全交浏览器，见 [video.md](huiyu-gui/documents/zh/video.md)。
- **Surface**：持有独立的 Shape 命令双缓冲（back/front buffer，仿 Android SurfaceView），
  但提交后仍在同一管线回放，最终与其它组件一样按声明顺序合成。
- **Canvas 静态层**：失效重烘焙时经 `rasterize_static_bitmap()` 把一批图元离屏光栅成
  一张预乘位图——临时把真实 pixmap 换出、装入透明 scratch 走相同 draw_* 路径，进出时
  暂存/还原脏区，**不污染真实画面**；此后每帧只 blit 这张位图。

> 源码锚点：显示列表/裁剪栈/脏区/持久画布与全部光栅实现见
> `huiyu-gui-render-tiny-skia/src/render/tiny_skia_render.rs`；`Layer`/`Shape` 定义见
> `huiyu-gui-graphics/src/layer.rs`、`shape.rs`；帧调度状态机见
> `huiyu-gui-core/src/app/app.rs` 的 `render_dirty_window`；浮层注册渲染见
> `widget_registry` 的 `render_overlays` / `render_notifications`。
>
> `3d` feature 的 Scene3D 离屏合成不改变本节 2D 管线：它只发生在 wgpu 呈现层
> `present()` 内（2D blit 之后同 pass 合成 3D 视口），详见
> [scene3d.md](huiyu-gui/documents/zh/scene3d.md)。

### 3.7 视图生命周期回调

视图模型一共**只有 5 个**生命周期钩子，名字固定、签名一律为 `async fn 钩子名(&mut self)`（无参数、
无返回值）。它们由 `#[view_impl]` 宏按**方法名**识别并转发到 `View` trait 的同名默认实现
（`huiyu-gui-core/src/ui/view.rs`）——即只有在自己的 `impl` 块里显式定义了才会被调，未定义则为空实现；
写成 `on_load` / `on_show` 等名字**不会有任何效果**（宏的匹配名单就是下表这 5 个）。
> ⚠ 另有一条**同步** `fn on_init(&mut self)` 钩子由 `#[view]` 宏（而非 `#[view_impl]`）识别、在 `new()` 里 `Default::default()` 之后调一次；
> 不进 `View` trait、不参与 async 生命周期，详见 [§3.9](#39-字段初值-default-与-on_init-钩子)。

| 钩子 | 触发时机（源码调用点） | 次数 | 典型用途 |
|------|----------------------|------|----------|
| `on_create` | 视图模型建树并注册进 `VIEW_REGISTRY` **之后**：`register_view_with_box`、`navigate_to_view` 原地替换路径 | 每次视图实例化 1 次 | 初始化/填充模型字段（`Vec` 数据、绑定字段初值） |
| `on_render` | 该视图**首帧渲染完成后**：`render_tree_for_view_async` 的 `first_render` 分支；各平台建窗与原地导航首帧路径调完即 `set_first_render_done` | 每视图 1 次（标志置位后不再触发） | 首帧后的一次性动作（打印、异步换入内容） |
| `on_update` | 每次**真正发生了重绘**的帧之后：`render_dirty_window` 末尾的 `on_dirty_update`；resize 路径则在 `draw()` **之前** | 0~N 次/秒，空闲帧不触发 | 自绘组件（Canvas/Surface）按重绘契约补绘，见 [§2.3](#23-自绘组件重绘契约canvas--surface) |
| `on_leave` | 视图被切走**前**（`navigate_to_view`）、窗口关闭前（`CloseRequested` / 程序化 `close_window`） | 每次切走或关窗 1 次 | 停动画、提交未保存输入、记录浏览状态 |
| `on_destroy` | `unregister_view` 中，视图**已从 `VIEW_REGISTRY` 摘除之后** | 每次视图注销 1 次 | 释放资源、落盘 |

同一次**原地导航**（非 `Window` 根）内的完整顺序：

```text
on_leave(旧视图) → 解析目标 .ui 并建新组件树 → 注册新视图 → on_create(新)
  → sync_view_data / apply_attr_bindings / apply_layout_bindings（模型→组件 首推）
  → unregister_view(旧) → on_destroy(旧)
  → 首帧渲染 + present → on_render(新) → 后续每次重绘提交后 → on_update(新)
```

用法骨架：

```rust
#[huiyu_gui_macros::view_impl]
impl ZooModel {
    async fn on_create(&mut self)  { /* 只改模型字段：填数据 / 设初值，随后会被绑定重放采纳 */ }
    async fn on_render(&mut self)  { /* 首帧后一次；往 Canvas 填图元需再 request_redraw() */ }
    async fn on_update(&mut self)  { /* 每次实际重绘后；只做与该帧相关的轻操作 */ }
    async fn on_leave(&mut self)   { /* 切走/关窗前 */ }
    async fn on_destroy(&mut self) { /* 注销后，此时已按视图名查不到自己 */ }
}
```

#### 六条易踩的时机语义

1. **`on_create` 里只改模型字段，不要直接写 widget**。启动路径下 `on_create` 跑在 `load_ui` 建的
   「孤儿组件树」上，而窗口真正渲染的是 `resumed` 中**另建**的一棵树（两者共享同一个模型 `Arc`，
   孤儿树随后由 `remove_orphan_view` 丢弃且**不触发 `on_destroy`**）。因此 `on_create` 中对模型字段的
   修改会被存活树重放绑定时读到，而 `set_widget_attr` / `with_*_by_name` 一类**按 widget 的直接写入会随孤儿树一起失效**。
2. **`on_create` 早于一切数据/绑定同步**（`sync_view_data` → `apply_attr_bindings` → `apply_layout_bindings`），
   所以它是填 `{{options}}` / `{{data}}` 这类绑定数据的正确位置；反过来，在 `on_create` 里**读** widget
   当前属性值是读不到业务值的（只能读到 .ui 静态声明）。
3. **`on_render` 在首帧 `present()` 之后才被回调**，所以在其中向 `Canvas` 新填的图元不会自动出现在已提交的
   首帧上：需额外调 `Application::request_redraw()`，且因走全量路径必须先复位画布脏区（`clear_damage_rects`），
   否则脏区之外空白。该重绘不会再回调 `on_render`，因此不会成环（与 `on_update` 同属「必须自行投递重绘」的
   两条生命周期路径，对照表见 [§6.7](#67-回调后自动重绘-vs-生命周期收尾手动重绘)）。
4. **`on_update` 不是定时器，也不是「每帧一次」**。`render_dirty_window` 在「无脏件 + 无浮层变化 + 不需全量 +
   帧可复用」时提前返回，**不触发** `on_update`；而一次点击会先重绘、再跑事件回调、再重绘，于是 `on_update`
   可在同一轮交互里**连续触发多次**。故不要把昂贵操作或无条件副作用（如 `show_*`/`hide_*`、整屏标脏）
   放在 `on_update` 里——会自激成持续重绘循环；这类需求应用模型字段 + `{{字段}}` 声明式绑定表达。
5. **`on_update` 里改模型字段不会自动刷新 UI**。绑定重放只发生在事件回调之后与 `update_region`/整树重建
   路径上，而 `on_update` 处于渲染链**末端**，它写的字段要等下一次回调/刷新才会被采纳。需要即时生效请走
   `update_region_from_view` 等显式刷新入口。
6. **钩子与事件回调同视图全序、跨视图并发**：每个钩子/回调调用前都会锁住该视图的模型
   （`view_ref.lock().await`），故同一视图的两次回调**永不重叠**（模型字段读写不会交错，这是既有前提）；
   但回调已是「UI 线程上的并发任务」而非 inline await——回调里 `await` 任何东西（IO、定时、锁）
   都**不再阻塞渲染**（渲染侧降级 `try_lock`，拿不到锁就沿用上帧并在回调收尾补投）。
   仍然会卡住画面的只剩一种情况：**同步烧 CPU、一个 `.await` 让出点都没有**的回调体，
   四端都不可抢占 → 请走 `task::run_blocking`（native）或 `task::chunked`（含 Web）
   （完整口径、护栏与验收见 [§6.12](#612-回调执行模型并发排队与不阻塞渲染)）。

> 另两条行为边界：**热重载**（改 `.ui` 文件）只重建组件树（`reload_view` → `build_widgets_for_view_sync`），
> **不重跑** `on_create`/`on_render`/`on_destroy`，模型字段保持不变；**关闭窗口**只触发 `on_leave`，
> 并不注销视图，故 `on_destroy` 到应用退出（`exiting()`）时才对其余存活视图统一执行。
>
> 新开窗口导航（目标为 `Window` 根）走的是另一分支，**不会**对来源视图触发 `on_leave`/`on_destroy`，
> 导航分派规则（`navigate_to_view` 按目标根标签分派 / `navigate_to_view_in_place` 强制原地 /
> `navigate_to_view_in_window` 按窗口 id 定点原地）见
> [application.md](huiyu-gui/documents/zh/application.md)。**Web 下「新开窗口」= 新开一个浏览器标签页**
> （一个标签页即一个顶层窗口，目标视图名经 URL `?view=` 传递给新实例），因此该分支对新标签页而言是全新视图，
> 而来源视图同样不被 leave/销毁。
> **Android 单窗口**：winit 的 Android 后端只有一个由 Activity 提供的窗口，core 依
> [`platform::supports_multi_window()`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-core/src/platform.rs)
> 把该分支降为**原地替换**——根是否为 `Window` 没有区别，目标界面直接在当前界面显示（来源视图照常
> leave/注销）。

### 3.8 常驻导航层（PersistentLayer / Rail）

面向「跨视图恒在的导航 / 工具条带」（典型如 IDE 左侧 Activity Bar）的**框架级原语**：
一个或多个由框架独占、**跨 [`navigate_to_view`](huiyu-gui/documents/zh/widget_factory.md) 不销毁**的常驻子视图，
停靠窗口四边通长条带、某个角落块，或以**覆盖式（overlay）自由矩形**悬浮于内容之上；贴边/角落型
主内容视图布局自动内缩让位，覆盖型不让位、事件走命中优先；渲染均在内容层之后叠加。

> **M18 扩展已全部交付**：多例并存（D1）+ 多边内容内缩（D2）+ 多例独立高亮（D3）+ 角落停靠（E1/E2）
> + 覆盖式 overlay（F1 命中优先通道 / F2 事件双轨 / F3 拦截-穿透粒度，2026-10-31）。

它把过去「N 个根视图各自 `Include` 一份 activity_bar 片段 + 各写 `nav_bg_*` 字段 + 各写 `nav_*` 回调」的
O(N×按钮数) 样板，收敛为「框架渲染 1~N 个 RailView + 内建 `:active` 高亮状态」。

#### 动机与收益

| 维度 | 改造前（各视图 `Include`） | 改造后（框架常驻层） |
|------|--------------------------|----------------------|
| 片段复用 | 每个根视图 `.ui` 各 `Include` 一份 | 内容视图不再 `Include`，框架独占渲染 |
| 高亮状态 | 各视图模型 5 个 `nav_bg_*` 字段手动设色 | 无字段，`:active` 内建状态自动维护 |
| 导航回调 | 各视图各 5 个 `nav_*`（N×5 份） | 仅 RailView 一处 5 个 `nav_*` |
| 切页销毁 | `Include` 随宿主视图重建 | 常驻视图跨导航不销毁 |

#### 核心类型（`huiyu-gui-core/src/ui/persistent_layer.rs`）

- `enum Dock { Left(f32) / Right(f32) / Top(f32) / Bottom(f32) }`：四边停靠方位，变体内值＝条带沿停靠轴的厚度。派生 `strip()`（厚度）/ `content_size()`（内容可用区）/ `content_offset()`（内容平移量）/ `rail_rect()`（常驻层自身矩形）。
- `enum Corner { TopLeft / TopRight / BottomLeft / BottomRight }`：角落方位（供 `LayerAnchor::Corner`）。
- `enum LayerPass { Blocking / Passthrough }`：覆盖层命中粒度——`Blocking` 拦截（矩形内鼠标归本层），`Passthrough` 仅装饰穿透（不吃任何鼠标事件）。
- `enum LayerAnchor { Edge(Dock) / Corner { corner, w, h } / Overlay { x, y, w, h, pass } }`：**停靠锚**统一形态——`Edge` 是四边通长条带（内缩整个内容区一边），`Corner` 是占用型角落块（贴某角 `w × h`、内容沿其所触两边让位），`Overlay` 是覆盖式自由矩形（：悬浮内容之上、内容**不让位**，`w/h` 传 `f32::INFINITY` = 沿该轴拉伸到窗口边）。便捷构造 `edge()` / `overlay()`（默认拦截）/ `overlay_pass()`；查询 `as_dock()` / `is_edge()` / `is_overlay()`。
- `enum LayerEventStrategy { DualFire / Exclusive / Ignored }` + `strategy_of(&LayerAnchor)`（双轨准绳）：贴边/角落 → `DualFire`（不相交双发）；覆盖+拦截 → `Exclusive`（命中优先独占）；覆盖+穿透 → `Ignored`（不吃鼠标）。配套 `blocking_overlay_hit(x, y, win_w, win_h) -> Option<ViewId>`（命中检测，后构建者在上层）与 `event_recipient_ids()`（双发收件集，剔除穿透装饰层）。
- `struct PersistentLayer { view_id, ui_name, anchor }`：已构建常驻层的运行时状态（`dock` 字段升级为 `anchor`）。
- 两个进程级 `static`（由单槽 `Option` 改为 **`Vec` 多槽**）：`PERSISTENT_SPEC: Vec<(String, LayerAnchor)>`（configure 登记的规格，此刻尚无窗口尺寸）与 `PERSISTENT: Vec<PersistentLayer>`（首次有真实尺寸后写入的已构建层）。登记顺序即构建顺序；同名 `ui_name` 去重。
- `NAV_GROUP = "nav"`：rail 各按钮统一所属的互斥选组名。
- `rail_active_key(ui_name)`：内容视图 `ui_name` → rail 上应 active 的按钮 `active-value` 的**查表映射**（单一读取源，内容视图无需感知高亮）。映射本身**不内置于框架**——由应用装配期经 `global_api::register_rail_active_key(ui_name, key)` 登记（存于 `RAIL_ACTIVE_KEYS` 表，同名去重；`clear_persistent_layers` 时随规格表一同清空）。
- `content_area(&[LayerAnchor], win_w, win_h) -> (dx, dy, avail_w, avail_h)`：**多边/角落合成内缩**核心（详见「布局」节）。
- `resolved_rect(&LayerAnchor, &[LayerAnchor], win_w, win_h) -> (x, y, w, h)`：某锚在**多锚并存**下的实际矩形（保证各 rail 互不相交）；`resolved_rail_rect(&Dock, &[Dock], ..)` 为四边条带兼容别名，内部转 `resolved_rect`。
- `inset_layouts_multi(&mut layouts, (dx, dy))` / `place_rail_layouts_at(&mut layouts, rx, ry)`：内容层平移让位 / 常驻层落位到指定原点（递归子节点）。

#### 生命周期

```text
configure 阶段（可多次登记多例）：
    global_api::set_persistent_layer("ui/rail",  Dock::Left(48.0))            // 四边条带
    global_api::set_persistent_layer("ui/topbar", Dock::Top(32.0))            // 第二条，多边并存
    global_api::set_persistent_layer_anchor("ui/status_corner",
        LayerAnchor::Corner { corner: Corner::BottomRight, w: 160.0, h: 28.0 }) // 角落停靠
    global_api::set_persistent_layer_overlay("ui/banner",
        0., 0., f32::INFINITY, 32., LayerPass::Blocking)     // 覆盖式全宽半透明顶条
    global_api::register_rail_active_key("ui/home", "welcome") // 内容视图→rail 高亮项映射（应用登记）
        │
        ▼  首次进入「有真实窗口尺寸」的 首帧渲染 / NavigateToView / handle_window_resize 公共入口
ensure_persistent_layer(win_w, win_h)   // 幂等：尺寸为 0 早退；遍历全部规格，逐条按 ui_name 判重构建
        │   create_view(ui_name) → locate（按 resolved_rect 的让角/内移矩形）→ place_rail_layouts_at
        │   → register_view_with_box → set_built(PersistentLayer{view_id, ui_name, anchor})
        ▼  此后每次导航
navigate_to_view(...)   // 内容视图正常 leave/destroy；unregister_view 对 is_persistent 的每条 rail_id 跳过 → 常驻层不销毁
                        // 切换成功后 sync_persistent_active(新内容 ui_name) → 仅对「拥有该 key」的 rail 点亮对应按钮
```

- **登记（多例）**：`global_api::set_persistent_layer(ui_name, dock)`（四边条带）或 `set_persistent_layer_anchor(ui_name, anchor)`（含角落），均在 `configure` 调用；**可多次调用登记多条**，同名 `ui_name` 去重。
- **惰性构建**：`WidgetFactory::ensure_persistent_layer` 由 app.rs 上述三入口按当前窗口尺寸触发，`win_w/win_h` 为 0 早退；内部遍历全部规格逐条构建，命中已建 `ui_name` 即跳过（幂等）。
- **不销毁守卫**：`WidgetFactory::unregister_view` 入口 `if is_persistent(view_id) { return; }`（命中任一常驻层即守卫），一处覆盖桌面 / 移动 / Web 各关闭、注销路径。
- **全量重置**：`WidgetFactory::clear_persistent_layers`（热重载/重装配）先 `clear_specs` + `take_built_ids` 摘空实例表，再逐个 `unregister_view` 真正销毁。

#### 布局：内容内缩 + 条带/角落绝对分流

约定：**内容层始终以 [`content_area`] 合成的「可用区」`(avail_w, avail_h)` 去 `locate_with_size`，再以 `(dx, dy)`
经 `inset_layouts_multi` 平移让位**；每条常驻层以 [`resolved_rect`] 给出的（随邻锚让角/内移后的）矩形定位，其自身
布局再经 `place_rail_layouts_at` 平移到该矩形原点。于是各层 widget 矩形**严格两两不相交**——这是「事件路由
无需坐标换算、双发不双触发」的关键前提。

`content_area(anchors, win_w, win_h) -> (dx, dy, avail_w, avail_h)` 的内缩规则：

| 锚形态 | 对所触边的影响 | 说明 |
|--------|----------------|------|
| `Edge(Left(w))` / `Right` / `Top` / `Bottom` | 对应边**累加** `Σ` | `dx=ΣLeft`、`dy=ΣTop`，`avail` 扣除四边 `Σ` |
| `Corner{corner, w, h}` | 所触两边取 **max** 后叠加 | **过预留**——受「单一矩形内容区」限制，角落连带让出整条所触边带 |
| `Overlay{x, y, w, h, pass}` | **贡献恒 0**（不让位） | 覆盖式悬浮于内容之上；事件互斥由命中优先（`blocking_overlay_hit`）而非不相交保证 |

`resolved_rect(target, all, win_w, win_h)` 的落位规则（保证 rail 间也不相交）：

- 垂直带（`Left`/`Right`）占满窗口高度；水平带（`Top`/`Bottom`）宽度**扣除左右垂直带**并从 `ΣLeft` 起算——即
  **角落归属垂直 rail**，`Left` + `Top` 并存时顶带让出左上角，二者互不相交。
- 角落块贴其角放置，并**内移至相邻边带之内**（`x` 越过 `ΣLeft`、`y` 越过 `ΣTop`，右边同理内移 `ΣRight`），
  从而与所触边的四边 rail 不重叠。
- 覆盖块**无需避让他锚**：可与边带/角落/内容矩形重叠，仅夹到窗口内；`w/h` 为 `INFINITY` 时沿该轴铺满剩余窗口。
- 仅四边条带（无角落）时，`content_area`/`resolved_rect` 与改造前的「Σ 四边 / 让角」公式逐项相等（零回归）。

落站点：`navigate_to_view` 原地分支、`app.rs::UiMessage::NavigateToView`、`Application::handle_window_resize`
（后者按 `resolved_rect` 对每条 rail 随新窗尺寸重排自身布局，四边/角落逐实例按各自锚重算，无漂移）。

#### 渲染：内容之后叠加常驻层

`WidgetFactory::render_persistent_tree_sync(render)` 在内容 `render_tree_for_view_sync` 之后，按构建顺序
**逐条**全量渲染全部 `persistent_view_ids()` 的 rail 树（各自落在不相交的条带/角落、天然互不覆盖）。接入点：
`RenderRequest`、`NavigateToView` 原地渲染、`render_dirty_window` 的全量 / overlay 各分支、`window.rs::draw()`。
增量帧下任一 rail 单独变脏由 `render_dirty_window` 的 `rail_dirty` 门控（`.any(|rail_id| ..)` 遍历判定）捕获并叠加，渲染后逐条 `clear_dirty` 复位。

#### 事件：双轨——绝对坐标双发 + 覆盖命中优先

`handle_inner_event` 各鼠标分支按**实例声明形态**分派两条去冲突轨道（`strategy_of` 准绳）：

- **不相交双发（贴边/角落，`DualFire`）**：解析出内容 `view_id` 后，`for rail_id in event_recipient_ids()` 对同一
  无符号坐标 `pos` 同时向每条收件 rail registry 派发（收集为 `Vec<(rail_id, Event)>`）。因各层矩形两两不相交，
  只有真正被命中的那层产生事件，不会双触发；每条 rail 的 `@click` 以其**所属 rail_id** 作 `view_id` 触发回调。
- **覆盖命中优先（拦截型覆盖层，`Exclusive`，F1）**：按下/悬停先经 `blocking_overlay_hit` 检测——命中即**只**
  派发该覆盖层 rail，内容层与其它层一律跳过（点击条带区只触发 rail、无双触发）；未命中则照旧双发。拦截命中时
  内容层仍经 `blur_focus_for_overlay_press` 补齐失焦副作用（对齐双发下内容收到按下的行为）；滚轮/双击/文件落点
  被拦截层吞掉，抬起（release）不门控以保证跨区拖拽手势必能收尾；手势拖拽进行中移动路径不门控（拖拽链需跨
  矩形边界连续喂放）。
- **装饰穿透（穿透型覆盖层，`Ignored`，F3）**：永不收件——按下/悬停/滚轮直接落到被覆盖内容，仅参与绘制叠加。

#### `:active` 内建高亮状态

第 4 个伪类桶（与 `:hover` / `:clicked` / `:pressed` 对称），专表「当前项选中 / 激活」：

- **词法**（`huiyu-gui-ui/src/tree/tokenizer.rs`）：`Component.active_attributes` + `parse_pseudo_block` 里 `"active" => 3`。
- **Button**（`huiyu-gui-core/src/component/widget/button.rs`）：`is_active` + `active_bg_color / active_border_color / active_text_color` + `active_bar_color / active_bar_width`。渲染时背景 / 边框 / 文字三链的状态优先级为 **disabled > active > pressed > clicked > hover > normal**——**active 压在 hover 之上**，根治「悬停覆盖当前项高亮」。`active_bar_width > 0` 时在按钮矩形左内缘画一条竖条指示器（高＝按钮高）。
- **接线**（`widget_trait.rs::create_widget_inner`）：读 `:active {}` 内 `background-color / border-color / color / active-bar-color / active-bar-width`；读顶层 `active`(bool) 设首帧初值、`active-group` / `active-value` 建选组索引。
- **互斥单选**（`WidgetRegistry`）：`handle_mouse_click` 命中带 `active-group` 的按钮后调 `apply_active_radio(group, id)`（组内其余清零、被点置一、标脏）；`set_active_by_key(group, key)` 供编程式设置（`sync_persistent_active` 用）。
- **选中态跨整树重建存活**：`is_active` 是 `#[bind(skip)]` 字段、不吃绑定重放，初值只由 DSL 静态 `active: true` 烘出；而 resize / 热重载 / 点选后回调改 `hidden:` 等属性都会走 `build_widgets_for_view_sync` 整树重建，故重建前回注清单按 **`(active-group, active-value)`**（而非 widget id）快照当前项、重建后经 `restore_active_selections` 回注（与滚动偏移 / Select 选中态同源）。回注带 `has_active_key` 成员守卫：热重载改了 `active-value` 文案时整组不动、保留 DSL 初值，不会把高亮整体清空。**未登记该态时内容页子标签栏会「内容切了、高亮恒回第一项」**（单 rail 导航不受影响，因 `sync_persistent_active` 会在导航后重新施加）。
- **多例独立高亮**：`set_active_by_key` 会把**整条 rail** 的同组按钮按「是否等于 key」整体设值——若不设限地施加到**不含该 key** 的另一条 rail，会清空它当前的高亮（「第二条 rail 被第一条的导航污染」）。故 `sync_persistent_active` 遍历全部 rail 时先经 `WidgetRegistry::has_active_key(group, key)`（只读成员探测）**守卫**，仅对真正拥有该 `active-value` 的 rail 施加。守卫后：导航型 rail 各自独立、装饰/工具型 rail 不受打扰；单 rail 时该守卫恒真 → 行为与改造前完全一致（零回归）。
- **热重载一致**（`huiyu-gui-core/src/ui/parse_cache.rs`）：属性等价比对纳入 `active_attributes`，避免缓存 / 热重载漏比对该桶。
- **消费范围（仅 `Button`）**：词法器对**任意**标签都会把 `:active {}` 解析进 `active_attributes`，但 `create_widget` 中**只有 `Button` 分支读取该桶并落到 `is_active` / `active_bar_*`**——给其它组件写 `:active` 会被解析却无消费、不产生视觉。若需要「选中行 / 选中项」语义，`List` / `Tree` 走的是 `:clicked`（`clicked_bg_color`），非 `:active`。另注意几处**同名不同义**的 `active` 与本状态无关：`Slider::set_active_icon`（选中图标切换）、`ScrollView` / `Table` / `TextArea` / `Tree` 内部 `is_active()`（滚动动画运行中）、DSL `Theme { active: true }`（注册后即应用为当前主题）。

#### DSL 写法（`rail.ui`）

```qml
VLayout {
    width: 48px
    height: match_parent
    background-color: #0d0f14
    border-right: 1px solid #2e3340

    Button { icon: "assets/image/welcome.png" width: 40px height: 40px
        active: true                       # 首帧初值（欢迎页高亮）
        active-group: "nav"                # 互斥选组：组内单选
        active-value: "welcome"            # 本按钮在组内的 key（与 rail_active_key 值对应）
        :hover { background-color: #22262f }
        :active {                          # 选中态样式（优先级压在 hover 之上）
            background-color: #2a2f3a
            active-bar-color: #4a94ff      # 左侧竖条颜色
            active-bar-width: 3px          # 左侧竖条宽度（0＝不画）
        }
        @click: "nav_welcome"
    }
    Button { ... active-group: "nav" active-value: "edit" @click: "nav_edit" }
    # ... designer / wizard / debug 同构（首帧不写 active: true）
}
```

RailView（`huiyu-gui-designer/src/view/rail.rs`）是**全仓唯一**持有这 5 个 `nav_*` 回调之处，各回调仅
`navigate_to_view_in_place("ui/xxx")`；当前项高亮无需任何模型字段，由框架 `sync_persistent_active` 依
应用登记的 `rail_active_key` 映射表自动点亮。

> rail 内部**主轴朝向需匹配停靠方位**：`Left/Right` 竖条带用 `VLayout` + `height: match_parent`；
> `Top/Bottom` 横条带用 `HLayout` + `width: match_parent`；`Corner` 角落块是其 `w × h` 矩形内的任意小布局。
> 横条带 `.ui` 示例（顶栏）：
>
> ```qml
> HLayout {
>     width: match_parent
>     height: 32px
>     background-color: #12151c
>     Button { text: "文件" active-group: "nav" active-value: "welcome" @click: "nav_welcome" }
>     Button { text: "编辑" active-group: "nav" active-value: "edit"    @click: "nav_edit" }
> }
> ```

##### 装配示例（`configure` 内）

**① 单边（最常见，与改造前完全一致）**：

```rust
fn configure(_app: &mut Application) {
    set_theme_by_type(ThemeType::DarkGray);
    // 常驻导航层（Rail）：左侧 48px Activity Bar；首次有真实窗口尺寸时框架惰性构建 ui/rail。
    global_api::set_persistent_layer("ui/rail", global_api::Dock::Left(48.0));
    // rail 高亮映射（应用业务约定，框架不内置具体视图名）：导航到内容视图时点亮对应按钮。
    global_api::register_rail_active_key("ui/welcome", "welcome");
    global_api::register_rail_active_key("ui/main", "edit");
}
```

**② 多例并存**——左侧竖条 + 顶部横栏，内容在**两轴**同时内缩让位，两条 rail 与内容三方两两不相交：

```rust
use global_api::Dock;

fn configure(_app: &mut Application) {
    set_theme_by_type(ThemeType::DarkGray);
    // 多次调用即登记多条常驻层；登记顺序＝构建顺序，同名 ui_name 去重。
    global_api::set_persistent_layer("ui/rail",    Dock::Left(48.0)); // 左竖条，占满高
    global_api::set_persistent_layer("ui/topbar",  Dock::Top(32.0));  // 顶横栏，让出左上角（归属左竖条）
    // 内容可用区 → x: 48.., y: 32.., w: win_w-48, h: win_h-32；两条 rail 各自独立高亮（D3）。
}
```

**③ 角落停靠**——右下常驻状态条（贴角、内容让位），与左侧导航条混用：

```rust
use global_api::{Dock, LayerAnchor, Corner};

fn configure(_app: &mut Application) {
    global_api::set_persistent_layer("ui/rail", Dock::Left(48.0));
    // 角落块：贴右下角 160×28，内容沿其触边（右 + 底）过预留让位；与左竖条互不相交。
    global_api::set_persistent_layer_anchor(
        "ui/status_corner",
        LayerAnchor::Corner { corner: Corner::BottomRight, w: 160.0, h: 28.0 },
    );
}
```

> 角落采「过预留」：受限于「内容 = 单一矩形」模型，角落块会连带让出它所触的整条边带（保证严格不相交、
> 事件不双触发），代价是内容比理论最小值略小。若要「只贴一角/一条、其余内容照旧」，用下方的覆盖式 overlay。

**④ 覆盖式 overlay**——左侧贴边让位 rail（双发）+ 顶部全宽半透明覆盖条（命中优先）同屏并存：

```rust
use global_api::{Dock, LayerPass};

fn configure(_app: &mut Application) {
    global_api::set_persistent_layer("ui/rail", Dock::Left(48.0)); // 贴边型：内容内缩、事件双发
    // 覆盖型：全宽 32px 顶条悬浮于内容之上（内容不让位、从其下方透出），点击顶条区只触发
    // banner rail、点击裸露内容区正常、无双触发；改 LayerPass::Passthrough 则整条仅装饰、鼠标穿透。
    // banner.ui 背景写 #rrggbbaa 带 alpha 色即半透明（渲染本就在内容之后叠加）。
    global_api::set_persistent_layer_overlay(
        "ui/banner", 0.0, 0.0, f32::INFINITY, 32.0, LayerPass::Blocking,
    );
}
```

#### 门面 API

| 入口 | 位置 | 作用 |
|------|------|------|
| `global_api::set_persistent_layer(ui_name, dock)` | `common/global_api.rs` | 登记四边条带常驻层规格；**可多次调用登记多例**（同名去重） |
| `global_api::set_persistent_layer_anchor(ui_name, anchor)` | 同上 | 登记任意停靠锚（四边 `Edge` / 角落 `Corner` / 覆盖 `Overlay`）的常驻层规格 |
| `global_api::set_persistent_layer_overlay(ui_name, x, y, w, h, pass)` | 同上 | 登记覆盖式常驻层：`w/h` 传 `f32::INFINITY` = 沿该轴拉伸到窗口边 |
| `global_api::register_rail_active_key(ui_name, key)` | 同上 | 登记「内容视图 → rail 高亮项」映射（应用业务约定，框架不内置具体视图名；同名去重） |
| `global_api::retain_persistent_on(&[ui_name])` | 同上 | **白名单**门控：rail 只显示在列出的内容界面，其余界面不显示（不叠加 / 不内缩 / 不收事件） |
| `global_api::exclude_persistent_on(&[ui_name])` | 同上 | **黑名单**门控：除列出的内容界面外都显示 rail（与 `retain_persistent_on` 互斥、后设覆盖先设） |
| `global_api::clear_persistent_retention()` | 同上 | 清除保留策略、恢复「全部界面显示」（默认态，零回归） |
| `global_api::Dock::Left(w)`（`pub use persistent_layer::Dock`） | 同上 | 四边停靠方位与条带厚度 |
| `global_api::LayerAnchor` / `Corner` / `LayerPass`（`pub use`） | 同上 | 停靠锚（`Edge`/`Corner`/`Overlay`）、角落方位与覆盖层命中粒度枚举 |
| `WidgetFactory::ensure_persistent_layer / sync_persistent_active / render_persistent_tree_sync / is_persistent / clear_persistent_layers` | `ui/widget_factory.rs` | 框架内部各站点调用（应用侧一般无需直接调） |

#### 按界面门控保留（retain / exclude）

rail 跨导航常驻、不销毁，但某些界面（登录页、全屏向导等）不希望出现常驻条带，且内容也不该为它让位。
框架提供**按内容界面 ui_name** 门控常驻层显隐的开关，两条互斥 API + 一个复位入口（存于进程级 `RETENTION`）：

| API | 语义 |
|-----|------|
| `retain_persistent_on(&[ui_name])` | **白名单**：只显示在列出的界面 |
| `exclude_persistent_on(&[ui_name])` | **黑名单**：除列出的界面外都显示 |
| `clear_persistent_retention()` | 恢复**全部界面显示**（未登记任何 retain/exclude 时即此默认态，零回归） |

- **默认全部显示**：不登记任何策略时，行为与引入本特性前逐字节一致。
- **二者互斥、后设覆盖先设**：`retain` 与 `exclude` 是两份对立清单，调用后者覆盖前者；`clear_retention` 回到全部显示。
- **登记时机**：`configure` / 装配期，与 `set_persistent_layer` / `register_rail_active_key` 同口径；运行期改动在**下一次导航 / resize / 整树重排**生效。

门控同时作用于**三条链路**：①渲染叠加（不画 rail）；②内容内缩让位**取消**（内容铺满整窗、不留白条）；③鼠标事件不再发给 rail。三处必须协同门控——若只停渲染而漏掉内容内缩，增量重绘时内容会盖住原 rail 区留出白条，故框架把全部「按整窗重排整树」的内缩站点都接入门控版锚 `persistent_anchors_for`（事件走 `event_recipient_ids_for`）。门控粒度＝**按内容界面统一作用于全部已登记 rail**（不区分单条 rail）。

```rust,ignore
fn configure(_app: &mut Application) {
    global_api::set_persistent_layer("ui/rail", Dock::Left(48.0));
    // 登录页不显示常驻条、内容铺满整窗；其余界面照旧显示 rail。
    global_api::exclude_persistent_on(&["ui/login"]);
}
```

#### 现状与边界

- **多例并存 ✓**：`PERSISTENT_SPEC` / `PERSISTENT` 为进程级 **`Vec` 多槽**，`set_persistent_layer(_anchor/_overlay)` 可多次调用登记多条常驻层（如左 + 顶 + 角落 + 覆盖），各自独立构建、跨导航均不销毁；同名 `ui_name` 去重。
- **停靠形态＝四边条带 + 角落块 + 覆盖式自由矩形 ✓**：`LayerAnchor::Edge(Dock)` 覆盖四边通长条带，`LayerAnchor::Corner` 支持占用型角落，`LayerAnchor::Overlay` 支持悬浮内容之上的自由矩形（含内部自由定位与全宽/全高覆盖条）。
- **事件模型＝双轨并存 ✓**：「不相交双发」（贴边/角落）与「overlay 命中优先」（覆盖）在同一多例常驻层体系按实例声明共存：贴边/角落仍靠「绝对坐标双发 + 矩形两两不相交」（零回归）；拦截型覆盖层命中时独占派发、不依赖不相交前提；穿透型不吃鼠标。覆盖层的把手（`layer-dock`）可把覆盖层拖泊回四边（厚度按窗口夹住）。
- **覆盖层命中粒度 ✓**：`LayerPass::Blocking` 拦截（命中优先，滚轮/双击/文件落点同口径吞掉）/ `LayerPass::Passthrough` 仅装饰穿透两态可配；与 §2.3 Mask/scrim 语义对齐。镂空区「聚光灯点穿」＝把覆盖层 `.ui` 拆为若干 Blocking 子矩形或多条 overlay 层组合，单矩形内无逐像素穿透位图。
- **rail 内部布局＝任意组件树，但朝向需匹配停靠方位**：`Left/Right` 竖条用 `VLayout` + `height: match_parent`，`Top/Bottom` 横条用 `HLayout` + `width: match_parent`，`Corner`/`Overlay` 为其 `w × h` 矩形内任意小布局；否则内容在窄条内排布观感不符。designer 当前仅用 `Left`（overlay 通道已就绪，尚无活样板接线）。
- **多例高亮各自独立 ✓**：`sync_persistent_active` 经 `has_active_key` 成员守卫，仅对拥有该 `active-value` 的 rail 施加，导航一条 rail 不清空其它 rail 的高亮。
- **内容层布局＝完全任意**：主内容视图照常书写任何 `.ui`，框架自动以 `content_area` 合成可用区缩减并 `inset_layouts_multi` 平移让位，无需内容侧感知。
- 内容视图**不再** `Include` 导航片段，也**无需**任何 `nav_bg_*` 字段；`rail_active_key` 是 `ui_name → 高亮 key` 的唯一读取源，映射由应用经 `register_rail_active_key` 登记，**新增根视图时在应用 `configure` 里加一行登记即可**（框架不感知具体视图名）。

> 源码锚点：核心状态 / 几何（`content_area` / `resolved_rect`）见 `huiyu-gui-core/src/ui/persistent_layer.rs`；
> 构建 / 同步 / 叠加 / 守卫见 `huiyu-gui-core/src/ui/widget_factory.rs` 的 `ensure_persistent_layer` /
> `sync_persistent_active` / `render_persistent_tree_sync` / `is_persistent` / `clear_persistent_layers`；渲染叠加
> 与事件双发、resize 逐实例重排见 `huiyu-gui-core/src/app/app.rs`；`:active` 词法见 `huiyu-gui-ui/src/tree/tokenizer.rs`、
> 渲染优先级见 `huiyu-gui-core/src/component/widget/button.rs`、接线与选组 / `has_active_key` 见
> `huiyu-gui-core/src/component/widget/widget_trait.rs`；几何单测见 `persistent_layer.rs` 的 `mod tests`；活样板见
> `huiyu-gui-designer/assets/ui/rail.ui` 与 `huiyu-gui-designer/src/view/rail.rs`。

---

### 3.9 字段初值 `#[default]` 与 `on_init` 钩子

> 落地自 advice.md §5.2，属 `#[view]` 宏的能力扩展；`#[view_impl]` 不受影响（on_init 保持同步、不进 View trait）。

**动机**：`#[view]` 生成的 `impl Default` 过去把所有业务字段一律塞 `Default::default()`——初值要么空串 / 0 / `None`，要么在 `on_create`（async）里手工填。空串初值会让绑定回放首帧闪空白，`on_create` 又不能覆盖「字段没绑 DSL、只想声明常量初值」这类需求。本节两条口子把这些样板从业务侧搬进宏生成。

#### `#[default = "字面量"]`：字段属性

**语法**：`#[view]` 结构体的任意字段可加 `#[default = "字符串字面量"]`。字符串内容由宏生成的 `impl Default` 用 `FromStr` 解析：

```rust
#[view("zoo.ui")]
pub struct ZooModel {
    #[default = "hello"]     // String → to_string("hello")
    pub title: String,
    #[default = "42"]        // i32 → i32::from_str("42").unwrap_or_default() = 42
    pub count: i32,
    #[default = "true"]      // bool → "true"/"false" 之外的字面量回落 Default::default() = false
    pub enabled: bool,
    #[default = ""]          // Option<String> → from_str("").ok() = Some("")
    pub maybe: Option<String>,
    #[default = "not_num"]   // i32 解析失败 → 0（unwrap_or_default 兜底，不 panic）
    pub n: i32,
}
```

**类型覆盖**：凡实现 `std::str::FromStr` 的类型均可（`String` / 数字 / `bool` / 自定义 `enum` 若 impl `FromStr`）。`Vec<T>` 不支持——字段本身绑不进 DSL，声明 `#[default]` 也无效但不会红编，回落 `Default::default()`（空 Vec）。

**与 `#[state]` 关系**：正交。`#[state]` 只影响是否进绑定臂（决策 D5，见 §5.5），`#[default]` 只影响 `impl Default` 生成。二者可共存：

```rust
#[state]
#[default = "(0,0)"]        // 坐标锚点：绑定臂不吃、初值仍生效
pub anchor: (i32, i32),
```

**剥属性**：`#[view]` 重发结构体定义时会同时剥掉 `#[state]` 与 `#[default]` 属性（`strip_state_attrs`），避免 rustc 在 name resolution 阶段报「unknown attribute」。业务侧无需注册额外 proc_macro。

#### `fn on_init(&mut self)`：同步生命周期钩子

**语法**：在同一 impl 块（`#[view_impl]` 与否均可）里定义 `fn on_init(&mut self)` 且**无参、无返回**——`#[view]` 生成的 `pub fn new()` 会自动改体为：

```rust
pub fn new() -> Self {
    let mut __hyui_v = ::core::default::Default::default();
    __hyui_v.on_init();
    __hyui_v
}
```

未检测到 `on_init` 时，`new()` 维持 `Self::default()` 逐字回归。判据（严格）：

| 写法 | 是否命中 | 原因 |
|------|----------|------|
| `fn on_init(&mut self) {}` | ✓ | 标准形态 |
| `pub fn on_init(&mut self) {}` | ✓ | `pub` 不影响 |
| `fn on_init(&self) {}` | ✗ | 参数须为 `&mut self` |
| `fn on_init(&mut self, _x: i32) {}` | ✗ | 不接受额外参数 |
| `fn on_init(&mut self) -> i32 { 0 }` | ✗ | 返回须为 `()`（含省略） |
| `impl Trait for Foo { fn on_init(&mut self) {} }` | ✗ | 仅吃 inherent `impl Foo` 块 |

**与 async `on_create` 的区别**：

| 维度 | `on_init` | `on_create` |
|------|-----------|-------------|
| 时机 | `new()` 内、`Default::default()` 之后，**视图尚未挂窗** | 视图建树并注册进 `VIEW_REGISTRY` **之后** |
| 签名 | 同步 `fn`（`&mut self`） | 异步 `async fn`（`&mut self`） |
| 识别方 | `#[view]` 宏扫描同 impl 块 | `#[view_impl]` 宏按名转发到 `View::on_create` |
| 典型用途 | 覆盖 `#[default]` 未表达的派生初值、拼接常量、注册一次性副作用 | 填 `Vec` 数据、发起异步加载、写 widget 之前修改模型字段 |
| 能否 `await` | 否（同步） | 是（异步） |

`on_init` 里**不能** `await`——若需要异步初始化仍走 `on_create`。二者可共存：`on_init` 先跑（同步、覆盖字段），随后走 `register_view_with_box` 触发 `on_create`。

#### 组合用法

```rust
#[view("zoo.ui")]
pub struct ZooModel {
    #[default = "hello"]
    pub title: String,
    #[default = "0"]
    pub count: i32,
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    /// 同步：new() 里 Default::default() 之后自动调一次；覆盖 #[default] 未表达的派生值。
    pub fn on_init(&mut self) {
        self.title = format!("{} · v1", self.title);
    }

    /// 异步：视图挂窗、注册完成后跑；填动态数据、发起请求。
    async fn on_create(&mut self) {
        self.count = fetch_count().await;
    }
}
```

**回归用例**：`huiyu-gui-macros` 的 `view_default_and_init_tests`（9 条，覆盖 `field_default_lit` 抽取 / `parse_file_has_on_init` 判据 / 签名负向 / trait impl 忽略 / `#[state] + #[default]` 共存）。展开侧行为由 workspace check 与 huiyu-gui-example 编译时锁定。

---

## 4. `.ui` 文件语法

`.ui` 文件是一棵组件树，根通常是 `Window`，缩进表示父子层级，`#` 起注释。

```qml
Window {
    title: "标题"
    width: 1000px
    height: 800px

    HLayout {                 # 水平布局
        width: match_parent
        Button { text: "OK" @click: "on_ok" }
    }
}
```

### 4.1 尺寸与单位

| 写法 | 含义 |
|------|------|
| `100px` / `100` | 固定像素（单位 `px` 可省略；`dp` / `pt` / `hx` 亦被解析换算） |
| `50%` | **百分比**：按父容器对应方向「内容区」尺寸的 50% 换算为像素（详见下） |
| `match_parent` | 填满父容器对应方向（等价于 `100%`） |
| `wrap_content` | 按内容自适应（布局容器常用） |
| `0` + `weight` | 配合 `weight` 在布局中按比例分配剩余空间 |

#### 百分比尺寸 `width: 50%` / `height: 30%`

`width` / `height` 支持百分比单位 `%`，**基准为父容器内容区**（已扣除父级 `padding` / `border` / 子件 `margin` 后的可用空间），语义对齐 CSS：

```qml
VLayout {
    width: match_parent
    height: match_parent          # 父容器铺满窗口
    Box {
        width: 60%                # 占父容器宽度的 60%
        height: 25%               # 占父容器高度的 25%
    }
    Box {
        width: 100%               # 等价于 match_parent
        weight: 1                 # 剩余高度由 weight 分配
    }
}
```

**换算与边界规则**（实现见 `huiyu-gui-ui::tree::locate` 的 [`resolve_number_px`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/locate.rs)）：

| 场景 | 行为 |
|------|------|
| 父容器尺寸**确定**（`px` / `match_parent` / 上层已解析出的百分比） | 子件 `50%` = 父内容区 × 0.5，逐层嵌套各自换算 |
| 百分比与 `weight` **混用**（HLayout / VLayout） | 百分比子件按「确定尺寸」计入已用空间，`weight` 子件再分配剩余空间 |
| `100%` | 等价 `match_parent`；`>100%` 不报错，按实际比例溢出父区 |
| 父容器为 `wrap_content`（自身尺寸待定） | 退化按运行时可用空间估算，非精确；建议此方向改用固定值或 `weight` |

> 词法器已把 `%` **原生识别为 `Unit` token**（`50%` → `AttrValue::Number(50.0, Some("%"))`），与 `px`/`dp` 等单位同路径进入解析，无需特殊语法。

#### 浮层组件的百分比与 `position`

浮层组件不参与父容器排布，其 `width` / `height` 百分比基准为**窗口**尺寸，并专属支持 `position` 九宫格定位。完整取值表、默认落位口径与示例见 [弹框与浮层组件总览 · §4](huiyu-gui/documents/zh/popup_components.md#4-百分比尺寸与-position-定位)。

### 4.2 通用属性（由 `Widget` trait 统一解析）

> **完整清单**：[通用属性权威清单](huiyu-gui/documents/zh/universal_attributes.md)以 `catalog::UNIVERSAL_ATTRS` 为准，逐项列出全部 48 项通用属性、历轮新增属性与定案用法；[布局属性 layout](huiyu-gui/documents/zh/layout.md) 单独成页（尺寸 / 间距 / 两轴对齐 / 主轴分配 / 偏移 / 浮层定位，附简短代码）；[English reference](huiyu-gui/documents/en/universal_attributes.md) 为同一清单的英文版。每份组件文档末尾的 `XXX Attributes` 章节也内嵌了同一份**中英双语**速查表，选中组件查阅时无需跨文档翻找。

| 属性 | 说明 |
|------|------|
| `x` / `y` | 流内子件＝相对布局落点的偏移（不占流位）；浮层 `position: custom` 下＝屏幕绝对坐标。两档语义与示例见 [layout.md](huiyu-gui/documents/zh/layout.md) |
| `width` / `height` | 尺寸，支持 `px` / `50%`（百分比）/ `match_parent` / `wrap_content`（详见 [§4.1](#41-尺寸与单位)） |
| `margin` | 外边距（像素） |
| `padding` | 内边距（像素，容器类生效；1~4 值简写，写了任一边 `padding-*` 则整体不生效） |
| `padding-left` / `padding-top` / `padding-right` / `padding-bottom` | 单边内边距，优先于 `padding` 简写（口径见 [§7.7](#77-自绘容器的统一布局口径)） |
| `space` | 布局容器内子组件间距（像素） |
| `weight` | 布局中子组件的相对权重 |
| `background-color` / `background` | 背景色：`#rrggbb` / `#rrggbbaa`，或颜色关键字 |
| `color` | 前景 / 文字颜色 |
| `font-size` | 字号（像素） |
| `border` | 边框简写：`"1px solid #888888"`（宽度 + 样式 + 颜色） |
| `border-width` / `border-color` | 分别设置边框宽度 / 颜色 |
| `border-radius` | 圆角半径（像素） |
| `h-align` / `v-align` | 交叉轴落位与内容对齐：水平 `left/center/right`、垂直 `top/center/bottom`（**没有** `start` / `end` / `stretch` 这几档，写了按「未声明」逐级回落）；`gravity` / `align` 是这两轴的双轴复合简写。消费面与不适用清单见 [§7.7](#77-自绘容器的统一布局口径) |
| `gravity` / `align` | `h-align` + `v-align` 的**双轴复合简写**：`center` 定两轴，`left` / `right` 只定水平，`top` / `bottom` 只定垂直，组合值裸写 `left\|bottom` 与引号版 `"left\|bottom"` **等价生效**（裸写时 `\|` 两侧不得留空格，要带空格用引号版）；逐轴回落链「子件显式 > 子件简写 > 容器显式 > 容器简写 > left/top」，主引擎与 9 类自绘容器同一出口 |
| `justify-content` | **主轴**剩余空间分配：`start`（缺省）/ `end` / `center` / `"space-between"` / `"space-around"` / `"space-evenly"`；`HLayout` / `VLayout` 与自绘容器的流式内容都消费，与 `weight` 互斥，容器 `wrap_content` 或有 `match_parent` 子件时自动退化 |
| `hidden` | 通用显隐位：不渲染、不占布局空间、不建控件、不参与交互，且**级联**整棵子树（与 `visible` 的区别见 [§7.7](#77-自绘容器的统一布局口径)） |
| `visible` | 是否可见：`true` / `false`（保留实例，仅切换显示） |
| `opacity` | 渲染层透明度系数（2026-11-20 交付）：`0.5`（≤1 按分数）/ `50%` 与 `"50%"`（两条路径同尺）/ `128`（>1 按 `0..255` 字节）三档归一，越界钳位、不可解析等价于没写（255）；**级联**整棵子树逐级相乘（父 `0.8` × 子 `0.5` ⇒ 子生效 `0.4`），`ScrollView` / `Tab` / `Splitter` / `Dialog` / `Drawer` / `FloatLayout` / `Badge` 七类宿主的**内层子件各自独立生效**（与宿主系数相乘）；与 `hidden` 的根本区别是 `opacity: 0` **仍占布局空间、仍可点**（类比 CSS `opacity:0` 而非 `display:none`，刻意不做命中与焦点屏蔽）；它是纯渲染作用域而非组件字段 ⇒ 不进任何 `set_attr`、`get_attr` 读不到，伪类块 `:hover { opacity }` **不生效**。支持 `{{}}` 绑定、`VisualState` 覆盖/过渡/`ImplicitAnimation`、`PropertyAnimation` 与 `BehaviorAnimation` 的 `opacity` 目标；口径详见 [container.md](huiyu-gui/documents/zh/container.md) 的 `opacity` 节与演示页 `ac/opacity` |

### 4.3 颜色

所有颜色属性（`background-color` / `color` / `border-color` / 各组件分组色，以及 [§6.9](#69-主题系统与自定义主题) 的 `Theme {}` 块字段）统一由 `parse_color` 解析，支持三类写法：

| 写法 | 格式 | 说明 |
|------|------|------|
| 3 位十六进制 | `#abc` | 简写，自动展开为 `#aabbcc`（不透明） |
| 6 位十六进制 | `#rrggbb` | 不透明色，如 `#409EFF` |
| 8 位十六进制 | `#rrggbbaa` | **带透明度**（alpha）色，末两位为 alpha：`00`＝全透明、`ff`＝全不透明 |
| 关键字 | `red` / `transparent` 等 | 见下 |

**关键字全集**：`red` / `green` / `blue` / `white` / `black` / `yellow` / `cyan` / `magenta` / `orange` / `purple` / `pink` / `gray`（`grey`）/ `lightgray` / `darkgray` / `brown` / `transparent`（＝`#00000000` 全透明）。

#### 带透明度的颜色（`#rrggbbaa`）

末两位 alpha 控制该颜色的不透明程度，绘制时按 alpha 与底层混合，可用于半透明遮罩、淡色分割线、悬浮高亮等：

```qml
Box {
    background-color: #00000066   # 黑色 40% 不透明的半透明遮罩底
    border-color:     #ffffff1a   # 白色约 10% 不透明的淡描边
}
```

> 词法器（`huiyu-gui-ui::tree::tokenizer`）已将 `#rrggbbaa` **原生识别为单个颜色 token**。此前 8 位十六进制会被拆成 `#rrggbb` + 残串导致解析断裂；现无论普通组件样式还是主题声明，写 alpha 色都可直接生效（对应单测 `color_8_hex_alpha_single_token`）。

> `transparent`（alpha=0）在 [§6.8 底色继承](#68-label-底色继承可免写-background-color) 中被视为「透明容器」，会**穿透**继承更上层祖先的纯色，而非铺透明底。


### 4.4 `Include` 标签（引用 / 复用其它 `.ui` 文件）

`Include` 是一个特殊的 DSL 标签，用于把**另一个 `.ui` 文件的内容原地内联**到当前位置，从而复用公共 UI 片段（如统一的页头、页脚、按钮组、表单骨架等）。它不产生任何组件节点——展开后其内容就像直接写在当前位置一样。

```qml
Container {
    width: match_parent
    height: match_parent

    # 引用公共页头（键写法，src / file / path 三者等价）
    Include { src: "common/header.ui" }

    HLayout {
        width: match_parent
        # 简写：省略键，直接给路径
        Include { "common/toolbar.ui" }
    }
}
```

**路径解析规则**

- `src` 路径**相对于当前 `.ui` 文件所在目录**解析（类似 C 的 `#include`）。
  例如 `assets/course/course_home.ui` 中写 `Include { src: "common/header.ui" }`，
  实际引用的是 `assets/course/common/header.ui`；若要引用 `assets/common/header.ui`，
  写成 `Include { src: "../common/header.ui" }`。
- 支持**递归 Include**：被引用的文件内部还可以继续 `Include` 别的文件。
- **循环引用会被检测并报错**（编译期直接 `compile_error!`），并设有递归深度上限作为兜底。
- 引用文件缺失同样在编译期报错。

**展开时机**

`Include` 在**编译期**由 `#[view]` 宏把 `.ui` 内容烤入 `ui_str` 时完成文本展开，运行期正常使用不受影响。
热重载（`reload_ui`）在运行时读盘后**会再次展开** `Include`，因此被引用的公共文件改动也能被热重载捕获。

**典型用法：内联 `update_region` 插槽的默认首屏（消除先空白后跳出闪烁）**

对于把某个容器（如 `ScrollView { id: "content_slot" }`）作为 `update_region` 插槽的 shell 视图，若插槽内联的默认内容只是
**稀疏占位**，再在 `on_render` 里异步 `update_region_from_view("content_slot", "首屏页")` 换入真实内容，会出现：
**首帧 paint 稀疏占位 → 异步换入后才变完整**，肉眼即「先短暂空白再跳出」。把首屏真实页直接 `Include` 进插槽，
编译期就展开、首帧即完整，无需异步换入：

```qml
ScrollView { id: "content_slot" width: 0 height: match_parent weight: 1
    # 编译期内联首屏页（同目录直接写文件名），首帧即完整；切页时仍走 update_region 替换本插槽子树
    Include { src: "overview.ui" }
}
```

> 配合要点：既然默认页已编译期内联，`on_render` 就**不应**再对同一插槽异步 `update_region` 该页（否则会二次重建闪烁），
> 只需高亮侧栏选中项。改 `.ui` 资源后 cargo 不自动重编（依赖不跟踪 `.ui`），需 `cargo clean -p <crate>` 强制重烤。

> 实现位置：展开逻辑为纯文本替换，落在 `huiyu-gui-ui` 的 `tree::include`（[`expand_includes`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/include.rs)），
> 由编译期宏（`huiyu-gui-macros::read_ui_file`）与运行期 `reload_ui` 共用。
>
> 分文档：[include.md](huiyu-gui/documents/zh/include.md)。

### 4.5 浮层组件对比与选型

框架中共有 **10 个浮层（悬浮）组件**（权威定义 `huiyu-gui-ui/src/tree/locate.rs` 的 `is_floating_component`），均不参与父容器排布、须声明在 `Window` 根部。**对比表（模态 / 显隐控制 / 内容形态 / 定位 / 用途）、命名命中两套口径、选型一句话、Tooltip 与 Notification 两个相关机制**统一见 [弹框与浮层组件总览](huiyu-gui/documents/zh/popup_components.md)；各组件属性/事件见文末分文档索引。浮层合成的底层机制仍见 [§3.6](#36-2d-图层模型与渲染管线)。

---

## 5. 数据绑定

### 5.1 模型字段绑定 `{{field}}`

视图模型的 `pub` 字段可直接绑定到组件属性：

```qml
Select { options: {{options}} }          # 绑定 Vec<SelectOption>
List   { data: {{data}} }                # 绑定 Vec<ZooData>
Slider { fill-color: {{slider_fill}} }   # 绑定 String 字段
```

`build_widgets_recursive` 会把 `{{field}}` 解析成 `attr_bindings`（widget_id → [(属性, 字段)]）与反向绑定表；当 Rust 侧修改字段并触发更新时，运行时经 `set_widget_attr → set_attr` 自动推送新值并重绘。

### 5.2 表达式绑定

`{{}}` 里可以写表达式而不只是字段名。求值是**单向纯函数**（表达式 → 值，无副作用、无依赖追踪），
实现集中在 `huiyu-gui-ui/src/tree/interp.rs`（独立子词法器 + 递归下降 + 求值 + `render_template`，
零新依赖）。完整口径（函数语义表、诊断矩阵、不做清单、设计器无损性）见
[binding_expression.md](huiyu-gui/documents/zh/binding_expression.md)，可运行演示见示例应用 `ac/binding_expression`。

**语法域（一期定死）**：数字（f64，不支持指数与单位后缀）/ 单双引号字符串 / `true` `false`；
视图 `pub` 字段名；一元 `-` `!`；二元 `+ - * / %`；比较 `< <= > >= == !=`；逻辑 `&& ||`（**短路**）；
三元 `c ? a : b`（可嵌套，括号内亦可）；括号；函数调用。
**表达式内不得出现 `}` 字符**（`{{` 的匹配规则即 `[^{}]*`）；字符串字面量里的 `{{}}` 是普通文本。

```qml
VLayout {
    width:  {{panel * ratio}}                 # 算术 → 布局通道（见下）
    height: {{round(panel * ratio * 0.55)}}
    hidden: {{count == 0}}                    # 比较 → 整棵子树不建件、不占位
}
Label {
    text: {{ok ? "状态正常" : "状态异常"}}       # 三元
    background-color: {{ok ? "#2ecc71" : "#e74c3c"}}
}
Label { text: `共 {{total}} 项 · 剩余 {{total - used}} · 已用 {{round(used / total * 100)}}%` }
Label { text: {{min(panel, 320)}} / {{clamp(panel, 200, 400)}} / {{upper(keyword)}}
        color: {{len(trim(keyword)) == 0 ? "#909399" : "#409EFF"}} }
```

**函数白名单**（定长表，不做动态注册；未知名 ⇒ 诊断）：
`min max abs clamp round floor ceil sgn len upper lower trim fmt` —— `min`/`max` 变长实参，
`clamp(v, lo, hi)` 与 `fmt(v, 小数位)` 固定 3 / 2 个，其余 1 个；`sgn(0) = 0`（刻意偏离 IEEE
`signum`），`len` 按字符计（中文算 1）。

**两条硬约束**（写表达式前必须知道，否则会拿到「保持原值」而不是想要的结果）：

1. **字段值恒按文本承载**：表达式取到的是 `get_field()` 的字符串，数值化按 `trim().parse::<f64>()`
   尝试。故算术操作数字段要用 `i32` / `f64` 等数值类型；`String` 里存的 `"220px"` **不能**参与算术。
   `+` 是唯一会退化成文本拼接的运算符（两侧都可转数才做数值加）；`==` / `!=` 数值优先、否则按文本
   比较（`{{flag == "true"}}` 成立）。
2. **运行期显隐请写 `hidden`**：`hidden` 属布局类属性（由布局引擎消费 ⇒ 命中即整棵子树不占位），
   而 `visible` **不是**布局属性，运行期只有 `FloatLayout` / `SpeedDial` / `Scene3D` 三类宿主读它
   ⇒ 普通 `Label` / `Button` 上写 `visible: {{count > 0}}` 不生效。

**布局类 vs 普通属性的下发通道**（属性名决定，二者不可互换）：

| 通道 | 属性名 | 链路 |
|---|---|---|
| 布局 | `width` `height` `x` `y` `weight` `min_*` `max_*` `padding*` `margin*` `space` `gap` `hidden` `opacity` | 求值 → `parse_layout_value`（`match_parent` / `wrap_content` / 带单位数值 / **裸数字按 px**）→ 写回组件属性树 → 重跑 locate → 复用 resize 的整树重建管线（保留滚动 / 焦点 / Tab / Tree 状态）；`opacity` 借用同一条「终值烘回组件树」通道，但**消费方是渲染层**（`ALPHA_OWN` 唯一真源 + 压弹栈）而非布局引擎，布局侧对它零计算 |
| 普通 | 其余全部 | 求值 → `set_widget_attr`（含同值短路） |

**作用域（一期写死，互不污染）**：`{{}}` 只看**视图字段**；行模板的 `$field` / `$index` **不参与**
表达式求值（`{{len($items)}}` ⇒ 「未知字段」诊断）。行内要按行算值，一期只能在 Rust 侧算好放进字段。

**不参与表达式的地方**：`options:` / `data:` / `model` 要的是字段名（行集），表达式只产出标量文本
⇒ 不登记并出**定向诊断**，而非静默丢弃。

**失败口径（绝不 panic）**：语法错 / 未知字段 / 未知函数 / 实参个数不符 / 除零 / `clamp` 越界 ⇒
一条**进程级去重**的 `warn` + 该属性**保持原值**；除零**绝不下传 NaN**（NaN 进布局会污染整页）。
**降级粒度是属性级冻结**：模板混排里**任一**标记失败 ⇒ **整句**保持原值（同串其余标记一起旧），
绝不下发带空洞的半旧文本——宁可整串旧，不给用户看半截（解释器层仍只负责「合成 + 回报诊断」，
冻结发生在下发出口 `eval_binding_expr`；常驻门禁 `template_eval_failure_freezes_the_whole_attribute`）。
纯字段名缺失**不算失败** ⇒ 仍出**空串**且不出诊断（与改造前逐字节一致 ⇒ 既有页面零行为变化）。

**值怎么上屏**：回调收尾是「三段 + 脏集」的最小回灌（① 标量绑定按字段快照只推变化过的字段
② 布局重排复用同一判据作前置门 ③ 行数据回灌按事件档位与脏集折 Skip / Only / Full），
详见 [§6.12.4](#6124-渲染让路与补投决策-d3) 与 [widget_factory.md · §8](huiyu-gui/documents/zh/widget_factory.md)。
`mark_dirty` 是**回灌节流工具，不是响应式属性系统**（与 QML 的 property change 通知不等价）；
且自 M42 起它是节流的**唯一 opt-in 入口**——视图不曾调用它，集合类字段就照走全量回灌（见 §6.12.4）。

**一期不做**：`a.b` 嵌套路径、`arr[0]` 索引、方法调用、`parent.*` / 按 id 引用、`if` / `for` 语句块、
赋值型双向绑定、嵌入 JS / Rhai 脚本引擎、响应式属性系统。

### 5.2.1 条件分支指令 `if` / `else-if` / `else`

给**连续兄弟组件**标注 `if` / `else-if` / `else` 即可写出**互斥条件分支**——求值为真的**第一个**分支
照常构建，其余分支整棵子树**不建件、不占位、不渲染、不响应事件**：

```qml
HLayout {
    Label { if: {{mode == 0}}      text: "模式 A" }
    Label { else-if: {{mode == 1}} text: "模式 B" }
    Label { else: true             text: "其它模式" }   # else 的值仅占位、被忽略
}
```

它是「给兄弟分支各算一个 `hidden` 标志」的**语法糖**，不是第二套显隐机制：建窗注册时
`WidgetFactory::transform_conditional_branches` 把一条条件链**折叠**成各分支的 `hidden: {{表达式}}`
（分支 k 的 `hidden = (C0)||…||(C_{k-1})||!(Ck)`，`else` 的 `hidden = (C0)||…`），命中语义交给运行期
既有 `hidden` 布局通道（布局绑定 → `eval_binding_expr` → 重排 → `is_hidden_component` 级联截断）。
**不新写第二个求值器**，locate / build / render / 事件 / 交互零改动。完整口径（分组规则、失败容错、
作用域模型、Badge 限制）见 [conditional_branch.md](huiyu-gui/documents/zh/conditional_branch.md)，可运行演示见
示例应用 `ac/conditional_branch`。

- **分组**：连续的指令兄弟构成一条链，中间插入无指令兄弟即断链；链首必须 `if`，`else` 后至多一条且
  居链尾，命中即锁定其后分支。孤立 `else-if`/`else`（无 `if` 前导）⇒ 告警并当普通件正常渲染（不静默隐藏）。
- **反应式**：折叠出的 `hidden` 表达式随其引用的**视图字段**变化经 `apply_layout_bindings` 重解析、整树重建。
- **作用域**：一期支持视图字段 + **Repeater 行模板**（按当前行字段/`index` 逐行求值显隐）；
  List / Tree / Table 的**虚拟化行**行作用域归 Phase 2。
- **失败口径**：条件求值失败（语法错/未知字段/除零）⇒ 去重诊断 + 该件的 `hidden` **保持原值不翻面**
  （与 §5.2 定案 A「失败保持原值」同源，不强制把该支当作假），绝不 panic、绝不整页消失。
- **边界**：`Badge` 根上的 v-if 不生效（`hidden` 对 Badge 有自有语义）；`if`/`else-if`/`else` 三键进
  `UNIVERSAL_ATTRS`、由条件 pass 泛化消费（满足 catalog 门禁⑭），设计器无损 CST 逐字节还原（`d3_full_flow_roundtrip_is_lossless` 已取样 `conditional_branch.ui`）。

### 5.3 列表 / 模板变量 `$field` / `$index`

List / Tree / Table / `GridView` 等数据源组件，在子模板里用 `$字段名` 引用当前项字段，`$index` 为序号：

```qml
List {
    width: match_parent
    height: 260px
    data: {{data}}
    ListItemLayout {
        HLayout {
            Label { text: $index }
            Label { text: $name }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

`GridView` 同族（模型 + 单元委托模板 + 可视区间虚拟化，`columns` 定列或 `min-cell-width` 自适应二选一）：

```qml
GridView {
    width: match_parent
    height: 220px          // 请写显式高度（wrap_content 暂无内容高估算）
    columns: 4
    cell-gap: 8px
    data: {{grid_data}}
    @click: "click_grid_item"
    GridItemLayout {
        VLayout {
            height: 76px
            Label { text: $index }
            Label { text: $name }
        }
    }
}
```

> 数据侧排序 / 过滤代理（`List` 的 `sort-by` / `sort-order` / `filter-by` / `filter-text`）走的是
> **视图映射**、源 `Vec` 不重排 ⇒ 模板里 `$index` 报**视图行号**，而 `@click` 报**源下标**。
> 口径见 [list.md · 排序与过滤代理](huiyu-gui/documents/zh/list.md) 与 [grid_view.md](huiyu-gui/documents/zh/grid_view.md)。

### 5.4 数据模型宏

```rust
// 选择器 / 单选组选项：需要 #[label] 与 #[value]
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label] pub label: String,
    #[value] pub value: String,
}

// 列表 / 表格数据项：字段通过 FieldAccessor 暴露给模板
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

// 树节点：用 #[key] 标记唯一键
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,
    pub name: String,
    pub children: Vec<ZooTreeData>,
}
```

---

## 6. 事件与回调

> 一次输入从操作系统 → winit → UI 消息循环 → 组件命中 → Rust 回调 → 重绘的完整链路，见 [§6.6 事件分发流程图](#66-事件分发流程图)。

### 6.1 合法事件全集（源码 `EventType::from_str`）

只有以下事件名能被识别并注册到回调分发（`@事件名: "回调方法名"`）：

| 字符串 | 变体 | 典型组件 |
|--------|------|----------|
| `click` | `Click` | Button / Link / List 项 / Tree 节点 |
| `focus` | `Focus` | Input / TextArea |
| `blur` | `Blur` | Input / TextArea / FormItem 校验 |
| `change` | `Change` | Input / TextArea / CheckBox / Switch / Select / Slider / RadioGroup |
| `input` | `Input` | Input（键入即时） |
| `clear` | `Clear` | Input（clearable 清空） |
| `select` | `Select` | Select / List |
| `triggered` | `Triggered` | FrameAnimation（每帧） |
| `filter` | `Filter` | Select（filterable） |
| `confirm` | `Confirm` | Dialog / 输入确认 |
| `cancel` | `Cancel` | Dialog / 输入取消 |
| `close` | `Close` | Dialog / Popup / Notification |
| `validate` | `Validate` | FormItem 校验结果 |
| `contextmenu` | `ContextMenu` | 任意组件右键，`value="x,y"` 窗口坐标（供在光标处弹上下文菜单） |
| `mousedown` | `MouseDown` | Canvas / MouseArea 左键按下，`value="x,y"` 区域局部坐标 |
| `mousedrag` | `MouseDrag` | Canvas / MouseArea 按下后拖动，`value="x,y"` 局部坐标（受 `event-throttle` 节流） |
| `mouseup` | `MouseUp` | Canvas / MouseArea 抬起，`value="x,y"` 局部坐标 |
| `mousemove` | `MouseMove` | Canvas / MouseArea 悬停移动（未按下划过），`value="x,y"` 局部坐标 |
| `mouseenter` / `entered` | `MouseEnter` | MouseArea 光标进入区域（需 `hover-enabled`），`value="x,y"` |
| `mouseleave` / `exited` | `MouseLeave` | MouseArea 光标离开区域（需 `hover-enabled`），`value="x,y"` |
| `doubleclick` / `dblclick` | `DoubleClick` | MouseArea / Table 双击，`value="x,y"` 局部坐标 |
| `wheel` | `Wheel` | MouseArea 滚轮（`onWheel`），`value="x,y,delta"`（delta 正=向上） |
| `dragstart` | `DragStart` | **应用内拖拽（DnD）**拖起（越过起拖阈值），路由到**源**组件，`value="x,y"` 窗口绝对坐标（见 §6.11） |
| `dragover` | `DragOver` | 拖拽经过**落点**（每次移动，仅命中落点才发），路由到**落点**组件，`value="x,y"`（见 §6.11） |
| `drop` | `Drop` | 在合法落点上方抬起提交，路由到**落点**组件，`value="x,y"` 落点坐标（见 §6.11） |
| `dragend` | `DragEnd` | 拖拽收尾（未命中落点抬起 / Escape 取消 / 源销毁），路由到**源**组件，`value="x,y"`（见 §6.11） |
| `keydown` | `KeyDown` | Input / TextArea / RichEditor（**仅聚焦时**按键，`value`=组合编码，见 §6.10） |
| `keyup` | `KeyUp` | 同上，松键时触发 |
| `globalkeydown` | `GlobalKeyDown` | **应用内全局**按键（与焦点无关，见 §6.10） |
| `globalkeyup` | `GlobalKeyUp` | 同上，全局松键 |

> `@finished`（PropertyAnimation）、`@hover` 等**不在** `EventType` 中，不会经通用回调分发触发——`PropertyAnimation::@finished` 由动画组件内部按方法名直接调用（见 [§8 动画驱动模型](#8-动画驱动模型)）。

### 6.2 事件绑定语法

```qml
Button { @click: "on_button_click" }
Input  { @change: "on_input_change" }
Slider { @change: "on_slider_change" }
```

`@click` / `@change` 等方法名对应 Rust 侧 `#[callback] async fn` 方法（按名字匹配）。

### 6.3 回调签名

```rust
// 无参回调（Button / Switch / CheckBox / 通知按钮等）
#[callback]
async fn on_button_click(&mut self) { /* ... */ }

// 带 Event 的回调（Input / Slider / Select 等 @change）
#[callback]
async fn on_input_change(&mut self, _event: &Event) { /* ... */ }

// 列表项点击：index + 当前项值
#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}

// 树节点点击：key + 当前节点值
#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### 6.4 在回调中读取事件数据

`Event` 提供 `value`（`Option<Value>`）与 `widget_id`：

```rust
#[callback]
async fn on_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    let widget_id = event.widget_id;
}
```

`Value` 枚举提供 `as_f64` / `as_f32` / `as_str` 等取值方法。

### 6.5 运行时更新组件属性（`set_widget_attr`）

在回调里可动态修改任意组件属性并触发增量重绘：

```rust
let registry = view_registry.lock().await;
if let Some(view_info) = registry.get_by_ui_name("zoo.ui") {
    let widget_registry = view_info.get_widget_registry();
    drop(registry);
    if let Ok(mut reg) = widget_registry.lock() {
        reg.set_widget_attr(widget_id, "icon", "assets/b.png");
        reg.set_widget_attr(widget_id, "fill-color", "#4caf7d");
        reg.set_widget_attr(widget_id, "track-thickness", "8");
    }
}
```

> 增量脏渲染**不清空旧像素**：改动几何（x / y / width / height）类属性可能留下拖影，需配合组件全量重绘或 `mark_dirty_full`。

### 6.6 事件分发流程图

输入事件与回调分发的完整链路（源码入口：`app.rs` 的 `window_event` / `handle_ui_message` / `handle_inner_event`，`widget_trait.rs` 的 `WidgetRegistry::handle_*`，`widget_factory.rs` 的 `WidgetFactory::dispatch_event`）：

```mermaid
flowchart TD
    OS["OS 输入（鼠标 / 键盘 / 窗口）"] --> WE["winit window_event() —— 主线程"]
    WE -->|"鼠标 / 键盘"| Q["转 UiMessage::InnerEvent，经 mpsc ui_sender 投递"]
    WE -->|"Redraw / Occluded / Focused / Moved"| FLAG["置重绘标记 needs_full_redraw / needs_full_present"]
    Q --> LOOP["handle_ui_message() —— tokio 异步 UI 消息循环"]
    FLAG --> LOOP
    LOOP -->|"合并高频 MouseMove / Wheel"| HIE["handle_inner_event() —— 按 InnerEvent 分支"]
    LOOP -->|"RenderRequest / RenderDirtyRequest"| RND["render_dirty_window()：增量 / 全量重绘"]
    HIE -->|"Pressed / Release / Move / Key / Wheel"| REG["WidgetRegistry：命中测试 + 更新组件状态（focused / hovered / value）"]
    REG -->|"标脏 dirty_widgets"| RND
    REG -->|"产出语义 Event（Click / Change / Input …）"| CB["route_event() 同步判路由 → spawn_callback() 入队"]
    CB --> MAP{"查 callback_handlers：(widget_id, event_type) → handler 名"}
    MAP -->|"命中"| HC["回调任务（UI 线程并发任务）：View::handle_callback() 分发到 callback 异步方法"]
    MAP -->|"未命中 → 兜底取 event.value 作 handler 名"| HC
    HC --> BIND["回调任务收尾：apply_attr_bindings_min + layout_bindings（门控）+ 低频 sync_view_data（按脏集分档）"]
    BIND --> RND
    RND --> OUT["present：上传画面到窗口"]
```

关键说明：

- **两段式线程**：winit 主线程只做“OS 事件 → `UiMessage`”的转换与投递，真正的组件命中、回调、重绘都在 tokio 异步 `handle_ui_message` 循环里执行。高频 `MouseMove` / `MouseWheel` 在进入处理前会被合并，避免堆积。IME Commit、`Html` 事件、`CloseRequested` 也一律**只投消息**，主线程不再 `block_on` 跑任何 UI 逻辑（详见 §6.12）。
- **命中在注册表、回调经映射表**：`WidgetRegistry` 命中测试后把组件的内部状态改掉（如 focused/hovered/选中值）并**标脏**，同时把语义化 `Event` 收集返回；事件与 Rust 方法的桥接靠构建期从 `.ui` 的 `@click: "xxx"` 收集的 `callback_handlers: (widget_id, EventType) → handler 名` 映射。
- **派发 = 「同步判路由」+「入队起任务」两步**：`route_event` 只同步算出本轮有没有 handler 命中（决定是否标脏/渲染），`spawn_callback` 把事件投进该视图的 FIFO。渲染**不等回调返回**——回调期间渲染照跑，`view_ref` 拿不到锁就沿用上帧、回调收尾再补投一次（§6.12）。
- **按下先绘一帧、回调终态由任务收尾补投**：命中产生 `Event` 前先重绘一次体现交互态（如选中高亮）；回调可能修改模型并经 `apply_attr_bindings_min`（字段级最小重放）回推组件，故回调任务收尾再补投一次重绘（其中的整表数据回灌 `sync_view_data` 只在低频事件后做、且按脏集分档，§6.12.4）。自绘组件（Canvas/Surface）与部分态变化会按契约走全量或增量重绘。

### 6.7 回调后自动重绘 vs 生命周期收尾手动重绘

**结论：`#[callback]` 回调里基本不需要手动 `Application::get_instance().request_redraw()`；只有 `on_render` / `on_update` 这两条「生命周期收尾」才需要各自投递一次重绘。**

事件回调（`@click` / `@change` / 画布鼠标事件等）被派发后，框架先渲染一帧体现交互态，回调本身作为**同 UI 线程的并发任务**执行（不再阻塞消息泵，见 §6.12），其**收尾必定补投一次脏渲染**（先 `apply_attr_bindings_min` 把 `{{}}` 绑定值按字段变化最小重放给组件，低频事件再按脏集分档补一次 `sync_view_data` 回灌行数据，最后投递 `RenderDirtyRequest`）。因此改动只要落到「组件状态 / `{{}}` 绑定 / 命令式 API 标脏」其中一条，画面就一定会刷新——只是「上屏的时刻」从「按下当帧」变为「回调返回后那一帧」；回调在 `await` 期间，其余渲染照常按节拍推进：

| 你在回调里做的事 | 谁负责渲染 | 要不要手动 `request_redraw()` |
|------|------|------|
| 改 `self.字段`（被 `{{字段}}` / `{{表达式}}` 绑定到 Label/Badge 等） | `apply_attr_bindings_min`→`set_widget_attr` 标脏；**文本变化时自动置 `needs_full_render`** | ❌ 不需要 |
| 改 `Vec<行>`（`data:` / `options` 绑定的 List / Table / Tree / Select） | 低频事件收尾回灌（`sync_view_data` 全量 / `sync_view_data_for` 按脏集）；布局类绑定命中时另走整树重排 | ❌ 不需要（但**高频事件后不回灌**，此时显式 `global_api::request_data_sync(view_id)`）——`mark_dirty("字段")` **只在视图曾显式标过集合字段时才改变回灌范围**（M42 惰性 opt-in，见 §6.12.4） |
| `reg.set_widget_attr(id, …)` 运行时改属性 | 该方法内部 `mark_dirty` | ❌ 不需要 |
| 命令式重绘 Canvas / Surface：`WidgetFactory::update_all_canvases` / `update_all_surfaces` | API 内部标脏宿主组件/容器**并登记 `needs_full_render`**，回调后自动整帧干净重绘 | ❌ 不需要 |
| 高频局部刷新：`WidgetFactory::update_all_canvases_incremental` + `set_damage_rect` | API 只标脏、**不**强制全量，回调后按脏区增量提交 | ❌ 不需要 |
| Tree / RichEditor / Video 命令式驱动（`with_tree_by_id` / `richtext_*` / `video_*`） | 这些 API 内部 `mark_dirty` 目标（含插槽宿主 ScrollView） | ❌ 不需要 |
| 弹层 / 通知 / 显隐（`show_popup` / `notification` / `show_dialog` 等） | Overlay 状态置 `overlay_changed`/`overlay_dirty`，回调后自动合成 | ❌ 不需要 |

**必须保留手动投递的两处生命周期路径**——它们的回调点**后面不会再自动渲染一帧**，若不自行投递，绘制结果要等到下一次用户事件才被动显示（首帧空白 / resize 后白屏）：

| 生命周期方法 | 触发时机 | 为什么需手动投递 |
|------|------|------|
| `on_render` | 首帧 `present()`**之后**才被回调一次 | 图元绘制晚于首帧提交，需 `request_redraw()` 触发下一次全量渲染把图元刷上屏（该渲染不再回调 `on_render`，无循环） |
| `on_update` | `render_dirty_window` **清脏之后**才被回调 | 本次 `mark_dirty` / `needs_full_render` 已错过当帧合成，需再投递一次重绘；务必用**尺寸快照 / 脏标志位**守卫，避免每次 `on_update` 都标脏导致连锁全量重绘掉帧 |

**约定与注意**：

- **唯一例外是高频事件的行数据**：`@scroll` / `@mousemove` / `@mousedrag` 的收尾**不做** `sync_view_data`（`data:` 绑定的 List/Tree/Table 不会自动重推），因为它们每帧都来，整表回灌是滚动卡顿的直接来源（§6.12.4）。`{{}}` 属性绑定在这类回调里照常自动回推；若滚动过程中确实要改行数据，请显式 `global_api::request_data_sync(view_id)`。
- 全量投递（`request_redraw`）刷新某画布前，仍需先对其 `clear_damage_rects`（`update_all_canvases` 的整块重绘语义内部已处理）；全量渲染入口 `render_tree_for_view_sync` 会统一 `reset_all_canvas_damage`，不会因遗留脏子矩形留白。
- 无背景的透明组件（如 Label）在**增量**重绘下会与上一帧叠印成乱码——`set_widget_attr` 在文本实际变化时已自动升级为全量，故绑定驱动的文本更新天然规避；自绘半透明内容也优先用全量语义的 `update_all_canvases`。
- 外部高频动画 / ECG 式逐帧画布：请改用 `update_all_canvases_incremental`，不要用会强制全量的 `update_all_canvases`，以免每帧整树重建掉帧。

### 6.8 Label 底色继承（可免写 `background-color`）

**背景**：`Label` 渲染时**始终铺一块不透明背景矩形**（增量重绘要靠它盖住上一帧文字，否则会叠印成残影）。旧实现下，未显式写 `background-color` 的 Label 一律铺 `theme.surface_color`（浅色主题＝白色），于是当它被放进**非白底容器**（彩色标题栏、灰底列表、卡片表头）时，就会出现刺眼的「白框」，甚至白底吞掉白字。

**现规则（构建期沿祖先链注入继承底色）**：Label 无显式 `background-color` 时，改铺「**最近的可继承纯色祖先**」的底色；找不到才回退主题色。等价于「父/祖先是什么纯色底，Label 就长什么样底」，从此在非白底容器里无需逐个补 `background-color`。

底色解析为**三级兜底**（`Label::render`）：

1. 自身显式 `background-color` → 直接用（字面覆盖，最高优先级）；
2. 否则用构建期注入的 `inherited_bg`（`BgSource`）：
   - `Explicit(c)`：继承到的**具体祖先字面色**（构建期烘焙，与主题无关）；
   - `ThemeSurface` / `ThemeBackground`：**动态读当前主题**的 `surface_color` / `background_color`，故运行时换肤仍跟随；
3. 二者皆无 → 回退 `theme.surface_color`（旧语义）。

**祖先链解析规则**（`compute_inherited_bg_map` / `node_solid_bg`，构建期一次 O(n) 遍历组件树，产出 `component.id → BgSource`）：

| 祖先节点情形 | 对子树的影响 |
|------|------|
| 有 `background-color`（非全透明） | 其纯色成为子树的继承源，**打断更上层的祖先链** |
| 无背景属性（透明容器） | 穿透，继续继承更上层的祖先色 |
| `background-color: transparent`（alpha=0） | 视为透明，穿透继承 |
| 带图片 / 渐变底（`background: url(...)` / `background-image`） | **中断继承并退化为 `ThemeSurface`**，绝不把祖父纯色铺在图片之上 |
| 根 `Window` 无自身底色 | 以 `ThemeBackground` 兜底播种，使整页 Label 跟随主题背景 |

**接入的构建路径**（覆盖全部 DSL 子树，Label 注入均在其 `create_widget` 之后按 `component.id` 命中）：

1. 主树 `build_widgets_recursive`（含 `register_view_*` / `navigate_to_view` / `build_widgets_for_view_sync` 四条全量构建入口）；
2. `update_region` 局部重建（以插槽节点自身底色为种子）；
3. `ScrollView` 内容子树（以该 ScrollView 自身 `background-color` 为种子）；
4. `Tab` / `TabPage` 内容子树（以 `TabControl` 自身 `background-color` 为种子）；
5. `Badge` 包裹的内容子件（其子 Label 由工厂内部创建、不进全局 registry，`apply_inherited_bg` 特判 `Badge` 后按 `bg_map` 转交 `Badge::inject_inherited_bg`，沿完整祖先链为其子 Label 播种继承色；含嵌套在 ScrollView/Tab 内的 Badge）。

**约定与注意**：

- 需要与祖先色**不同**的 Label，仍照旧显式写 `background-color`（第 1 级最高优先，覆盖继承）。
- 只有「有显式不透明祖先底」时才继承到具体色；若整条链都没有纯色，则回退主题色——此时若祖先其实是图片/渐变，图片容器已把链打断为 `ThemeSurface`，不会串色。
- 该继承是**构建期静态解析**（运行时模型是扁平 `id→widget`、无父子指针），故换肤只对「主题兜底」那两级生效；继承自字面色祖先的 Label 不随主题变（本就写死了颜色）。
- 悬停态（`is_hovered`）沿用同一 `base` 色做 1.1× 提亮，继承来的底色也会有 hover 反馈。
- **Badge 场景**：`Badge { Label {...} }` 包裹的内容 Label 由 Badge 内部创建（不进全局 registry），现已自动沿完整祖先链继承底色——把 Badge 放进彩色 / 灰底容器时，其内 Label 与该容器同色，**无需再手写 `background-color`**，白框问题消除。若 Badge 自身写了 `background-color`，则以其为种子向下传播。

---

### 6.9 主题系统与自定义主题

框架提供一套**全局主题**（`theme::Theme`），集中定义各组件在无显式样式时回退使用的默认颜色与字体。运行时通过全局静态 `RwLock` 持有当前主题，组件 `render` 时读取 `theme::get_theme()`，故**切换主题 + 全量重绘即可换肤**。

**三个预设主题**（`ThemeType` / 同名录入注册表）：

| 名称 | 类型枚举 | 基调 |
|------|----------|------|
| `light` | `ThemeType::Light` | 浅底深字（示例界面所用） |
| `gray` | `ThemeType::Gray` | 中性灰 |
| `dark_gray` | `ThemeType::DarkGray` | 深灰（框架 `Default`） |

**全局 API**（`huiyu_gui_core::theme`）：

| 函数 | 作用 |
|------|------|
| `set_theme(Theme)` | 直接应用一个主题实例（不记录名称） |
| `set_theme_by_type(ThemeType)` | 应用三个预设之一，并记录当前主题名 |
| `set_theme_by_name(&str) -> bool` | **按名切换**：命中注册表则应用并返回 `true`，否则保持现状 `false` |
| `register_theme(name, Theme)` | 注册 / 覆盖一个命名主题（不立即生效） |
| `get_registered_theme(name) -> Option<Theme>` | 取已注册主题克隆 |
| `list_themes() -> Vec<String>` | 列出全部已注册主题名 |
| `current_theme_name() -> String` | 当前生效主题名 |
| `get_theme()` | 读当前主题（返回 `RwLock` 读锁） |

> 注册表在启动即预置 `light` / `gray` / `dark_gray` 三项，因此 `set_theme_by_name("light")` 与 `set_theme_by_type(ThemeType::Light)` 等价。

#### 扩展自定义主题 · 方式一：Rust 运行期注册

`Theme` 的字段均为 `pub`，最省事的做法是**克隆一个预设为基准**，只改想覆盖的字段，再按名注册：

```rust
use huiyu_gui_core::theme::{light_theme, register_theme, set_theme_by_name, Color};

let mut rose = light_theme();            // 以浅色主题为基准
rose.primary_color = Color::rgb(233, 30, 99);
rose.background_color = Color::rgb(252, 228, 236);
rose.surface_color = Color::rgb(255, 245, 248);
register_theme("rose", rose);            // 注册，暂不生效

// 运行期任意时刻（如按钮回调）切换：
set_theme_by_name("rose");
// 切换后需触发一次全量重绘让所有组件按新主题重画：
// Application::get_instance().request_redraw();
```

#### 扩展自定义主题 · 方式二：`.ui` DSL 声明 `Theme { ... }` 块

在任意 `.ui` 文件里可写**顶层** `Theme { ... }` 块声明主题。它在**解析期被自动提取并注册**（`extract_dsl_themes`），**不会**作为组件参与布局：

```qml
Theme {
    name: "ocean"          # 必填：主题名（注册键）
    extends: "dark_gray"   # 可选：以某已注册主题为基准模板，未列字段沿用之；缺省为 dark_gray
    # active: true         # 可选：注册后立即应用为当前主题
    primary-color: #4fc3f7 # 颜色字段用 #rrggbb 或带 alpha 的 #rrggbbaa；键名下划线/连字符两种写法皆可
    surface-color: #0e2a38
    background-color: #08202e
    on-surface-color: #d7f3ff
    label-text-color: #e1f5fe
    font-size: 15          # 亦支持 font-family: "Microsoft YaHei"
}

Window { ... }             # 主题块之后照常写界面
```

- 可覆盖的键＝`Theme` 的全部字段名（连字符或下划线写法均可），包括各组件的 `button-*` / `input-*` / `select-*` / `list-*` / `checkbox-*` / `radio-*` 等分组色。
- `extends` 让自定义只需写「差异字段」，其余继承基准。
- 颜色值与全局样式属性同规格：`#rgb` / `#rrggbb` / `#rrggbbaa`（带 alpha）皆可，词法器已原生识别 8 位十六进制为单个颜色 token（此前会被拆断）。
- 声明式注册的主题同样进入全局注册表，可用 `set_theme_by_name("ocean")` 切换。

#### 运行时切换与重绘

主题影响的是组件**默认色**；已在 `.ui` 里写死 `background-color` 等显式样式的节点**不随主题变**。切换后必须触发一次**全量重绘**才能看到效果：

```rust
if set_theme_by_name("ocean") {
    Application::get_instance().request_redraw();   // clear 整帧 + 按新主题重建
}
```

> 与 §6.8 的边界：Label 底色继承中，`BgSource::ThemeSurface` / `ThemeBackground` 两级是**动态读当前主题**的，故换肤会跟随；而 `Explicit(c)`（继承自写死纯色祖先）在构建期烘焙，不随主题变。

#### 示例接线

`huiyu-gui-example` 的 `ac/launcher` 起始页演示了两种方式：

- Rust 侧：`main.rs` 注册 `rose`（克隆 `light_theme` 改色）。
- DSL 侧：`huiyu-gui-example/assets/ui/ac/launcher.ui` 顶部声明 `Theme { name: "ocean" ... }`。
- 顶部主题条 5 个按钮分别 `set_theme_by_name` 到 `light`/`gray`/`dark_gray`/`ocean`/`rose`，并在回调里 `request_redraw()`。

---

### 6.10 键盘事件与全局快捷键

#### 聚焦键盘事件 `@keydown` / `@keyup`

只向**当前聚焦**的文本输入组件（`Input` / `TextArea` / `RichEditor`）派发：按下触发 `@keydown`、松键触发 `@keyup`，`event.value` 为组合编码。**不改变组件文本内容**（编辑仍由内部逻辑完成），仅供快捷键判定 / Esc 关闭 / 松键确认等。

#### 组合键编码（`@keydown` / `@keyup` / 全局共用）

前缀顺序固定 `Ctrl+Shift+Alt+`，只有实际按下的修饰键才入前缀；字母归一为**小写**，命名键 / 功能键取其名：

| 按下 | `value` |
|------|---------|
| 字母 `s` | `s` |
| `Ctrl`+`S` | `Ctrl+s` |
| `Ctrl`+`Shift`+`D` | `Ctrl+Shift+d` |
| `Ctrl`+`Enter` | `Ctrl+Enter` |
| `Ctrl`+`←` | `Ctrl+ArrowLeft` |
| `Alt`+`F4` | `Alt+F4` |

> 无修饰键时即纯键名（`Enter` / `Backspace` / `Delete` / `Escape` / `ArrowUp` / `Home` / `Tab` 等，以及单字母）。

```qml
Input { placeholder: "聚焦后按 Ctrl+S / Enter / Esc" @keydown: "on_input_keydown" @keyup: "on_input_keyup" }
```

```rust
#[callback]
async fn on_input_keydown(&mut self, event: &Event) {
    let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
    match k {
        "Ctrl+s"     => { /* 保存 */ }
        "Ctrl+Enter" => { /* 提交 */ }
        "Escape"     => { /* 关闭 / 取消 */ }
        _ => {}
    }
}
```

#### 应用内全局快捷键（与焦点无关）

只要**窗口在前台**，无论焦点在哪个组件（甚至没有任何输入框聚焦），按键都会触发——用于 `Ctrl+S` 保存、`Ctrl+Shift+P` 命令面板等全局操作。提供两种声明方式，共用同一底层派发（`WidgetRegistry::dispatch_global_key`）：

**方式一：DSL `@globalkeydown` / `@globalkeyup`**

在任意组件（通常是 **shell / 根容器**）声明事件，回调**会对每个按键都触发**，在回调内 `match` 关心的组合（其余直接忽略，避免打字时频繁命中）：

```qml
VLayout {
    width: match_parent
    height: match_parent
    @globalkeydown: "on_global_key"     # 无论焦点在哪都会进入
}
```

```rust
#[callback]
async fn on_global_key(&mut self, event: &Event) {
    let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
    match k.as_str() {
        "Ctrl+Shift+g" => Application::notification("全局", "Ctrl+Shift+G", MessageType::Success, 2000),
        "Ctrl+Shift+p" => { /* 打开命令面板 */ }
        _ => {}
    }
}
```

**方式二：编程式 `WidgetFactory::register_global_shortcut`**

无需在任何 `.ui` 声明事件，直接按**精确组合**绑定一个回调方法名（命中才触发，无需 `match`）：

```rust
// 一般在 on_create 里注册（视图已注册到 VIEW_REGISTRY）
async fn on_create(&mut self) {
    WidgetFactory::register_global_shortcut("Ctrl+Alt+g", "on_global_prog");
}

#[callback]
async fn on_global_prog(&mut self, event: &Event) {
    // event.value 仍为命中的组合编码
}
```

> `#[view_impl]` 宏会把**所有** `#[callback]` 方法纳入 `handle_callback` 分发表，因此编程式注册的 `on_global_prog` 即使不出现在任何 `.ui` 中也能被正确调用。`combo` 需使用与上表一致的组合编码（字母小写）。

**实现链路（源码）**：`EventType::GlobalKeyDown/GlobalKeyUp`（`event.rs`）→ `build_widgets_recursive` 登记 `@globalkeydown` 并标记到 `WidgetRegistry::global_keydown_widgets`（`widget_factory.rs`）→ `app.rs::handle_inner_event` **入口**（模态挡板 `is_input_blocked` 之前）把 `KeyPressEvent`/`KeyReleaseEvent` 归一成组合名，交 `dispatch_global_key_app_level`：经 `WidgetFactory::global_key_views` 遍历**全部存活视图**，对登记过该键的视图逐个 `dispatch_global_key`（`widget_trait.rs`），事件再经 `dispatch_event` 回到 View。编程式则用高位合成 widget id（从 `0xFFFF_FFFF_FFFF` 递减）登记到 `callback_handlers` 与 `global_shortcuts`。

**注意**：
- 全局派发**是应用级的、不按「收到按键的窗口」归属**（`advice §8.2`）：只要按键落在本应用任一窗口，框架就问一遍**全部存活视图**，谁登记了这组键谁触发——包括登记在父窗、而当前前台是模态子窗的情形（模态挡板只拦指针/输入事件，不拦全局键）。同一个组合被多个视图登记则各自触发；没有任何视图登记 ⇒ 按未绑定处理，留一条 `debug` 日志（便于排查「按了没反应」）。
- 全局派发**不依赖聚焦**，与输入框自身的 `@keydown` 会**同时触发**（一次按键各走各的），互不干扰。
- `register_global_shortcut` 只对调用时**已存在**的视图生效；且 `WidgetRegistry` 若整体重建（`register_shortcut` 存入其中）会丢失——`update_region` 局部重建不清注册表，无影响。
- 不要将全局快捷键绑到与编辑冲突的组合（如 `Ctrl+c/v/x/a/z`）。

> 可运行演示见示例应用 `ac/keyboard` 页（`huiyu-gui-example`）。

---

### 6.11 应用内拖拽（DnD）

框架提供一套**应用内拖拽（Drag & Drop）**基座：把「按下 → 移动 → 抬起 / 取消」的原始鼠标序列统一转译为
`@dragstart / @dragover / @drop / @dragend` 事件族，用「**源**（拖起者）→ **落点**（放置目标）」的语义把跨组件
拖放编排收敛到注册表总线。

> **与组件「自理拖拽」的区别**：Splitter / FloatLayout / ScrollView / Canvas / SwipeLayout 的拖拽是**指针跟随**的局部
> 自理实现（走注册表 `dragging_widget_id` 快速路径）；DnD 则是**源—落点**语义（走独立的 `DragCoordinator` 会话总线）。
> 两套集合互不相交、并存零冲突——组件既可被 DnD 声明为源/落点，也可保留自身自理拖拽逻辑。

> **两种读法**：6.11.1–6.11.8 是**用法 + 各批交付明细**（急着用看这几节就够）；要把 DnD 当**可扩展子系统**读
> （四层职责边界、钩子族全表、改代码前必须自查的 10 条不变式、新增「可拖 / 可落」组件的四步），直接读 **§6.11.9**。

#### 6.11.1 事件族与时序语义

| 事件 | 触发时机 | 路由对象（`event.widget_id`） | `value` |
|------|----------|------------------------------|---------|
| `@dragstart` | 按下后移动**越过起拖阈值**（严格大于 4px）时派发一次 | **源**组件 | `"x,y"` 当前窗口绝对坐标 |
| `@dragover` | 拖拽进行中**每次移动**，且当帧命中某落点才发（未命中不发） | **落点**组件（供其高亮/接收） | `"x,y"` 当前坐标 |
| `@drop` | 拖拽在**合法落点**上方抬起提交时 | **落点**组件 | `"x,y"` 落点坐标 |
| `@dragend` | 收尾：未命中落点抬起 / Escape 取消 / 源组件被销毁 | **源**组件 | `"x,y"` 收尾坐标 |

关键约定：

- **`@drop` 与 `@dragend` 互斥**——抬起时命中落点只发 `@drop`，否则只发 `@dragend`，不会两者都发。
- 坐标一律**窗口逻辑像素绝对坐标**，与既有事件派发链路一致。
- 慢点/微抖不触发：按下后移动未越过阈值即抬起，视作普通点击（不进入拖拽、无 DnD 事件）。

#### 6.11.2 用 DSL 声明「谁是源 / 谁是落点」

任意组件用两个布尔属性声明拖拽能力，**可同时为源与落点**（用于自身重排）：

- `draggable: true` —— 该组件是**可拖拽源**；
- `drop-target: true` —— 该组件是**放置落点**。

两属性遵循**双路径铁律**（见 §11.3）：**静态字面量**（在 `create_widget` 构造时读取）与**运行期 `{{字段}}` 绑定**
（经 `set_widget_attr` 拦截）两处都接。真值判定接受 `true` / `1` / `on`。

```qml
ScrollView {
    draggable: true          # 静态：整块内容可被拖起
    @dragstart: "on_drag_start"
    @dragend: "on_drag_end"
}
Box {
    drop-target: true        # 静态：作为放置落点
    @dragover: "on_drag_over"   # 命中本落点时高亮
    @drop: "on_drop"            # 在此抬起提交
}
```

运行期可绑：`draggable: {{item_draggable}}`（模型字段为 `bool`/字符串时都识别为真值）。

> **同源组件可省 `drop-target`**：`Tab` / `List` / `Tree` / `Table` 把自己声明为**默认落点**
> （`dnd_self_target_default()`），只写 `draggable: true` 即得「拖起自身项 → 放回自身」的重排/分屏，
> 无需落点属性、无需 `@drop` 回写代码（见 §6.11.7）。`drop-target` 只在**跨组件**拖放（把 A 的项放进 B）
> 或需要接收 **OS 文件拖放**时才要写。

#### 6.11.3 回调签名

DnD 回调与普通事件回调同规格——按 DSL 里 `@事件名: "方法名"` 匹配到 `#[callback] async fn`，从 `Event` 读坐标：

```rust
#[callback]
async fn on_drag_start(&mut self, event: &Event) {
    // event.widget_id = 源组件 id；event.value = "x,y"（当前坐标）
}

#[callback]
async fn on_drag_over(&mut self, event: &Event) {
    // event.widget_id = 命中的落点组件 id（总线已把 DragOver 路由到落点，供其置高亮态）
}

#[callback]
async fn on_drop(&mut self, event: &Event) {
    // event.widget_id = 落点组件 id；event.value = "x,y" 落点坐标
    // event.item_index / event.item_data（若源组件填入了行级载荷，随事件透传）
}

#[callback]
async fn on_drag_end(&mut self, event: &Event) {
    // 收尾：event.widget_id = 源组件 id（未命中落点 / 取消都走这里）
}
```

#### 6.11.4 完整示例（源容器拖到落点容器）

```qml
Window {
    HLayout {
        width: match_parent
        height: match_parent
        Box {
            width: 300px
            height: match_parent
            draggable: true
            background-color: #eef2f7
            @dragstart: "on_start"
            @dragend: "on_end"
        }
        Box {
            width: 300px
            height: match_parent
            drop-target: true
            background-color: #f7eee6
            @dragover: "on_over"     // 命中时把底色提亮
            @drop: "on_drop"         // 落下：交换/追加并恢复
        }
    }
}
```

```rust
#[callback]
async fn on_over(&mut self, event: &Event) {
    self.set_drop_target_highlight(event.widget_id, true); // 内部用 set_widget_attr 改底色并标脏
}

#[callback]
async fn on_drop(&mut self, event: &Event) {
    self.set_drop_target_highlight(event.widget_id, false);
    // 拿到源（可由 @dragstart 记录的源 id / 或业务侧约定）与落点坐标 event.value 自行处理
}
```

> 高亮/重绘走常规的 `set_widget_attr`（会内部标脏，回调后框架自动渲染一帧，见 §6.7），无需手动 `request_redraw()`。

#### 6.11.5 命中规则与当前实现边界（源码为准）

- **落点/源命中**取「包含光标且**面积最小**」的组件（`hit_smallest_in`），倾向命中嵌套结构里的内层者。
- **容器内部下钻命中**（`has_drag_inner` + `drag_inner_hit`）：`ScrollView` / `Tab` 覆写后，总线把落在容器内的
  坐标按容器**滚动偏移**折算到内容空间（`ScrollView` 为 `(dx=scroll_offset_x, dy=scroll_offset)`、`Tab` 内容区为
  `(0, scroll_offset)`），交出命中且面积最小的内部子件再按其行级协议命中——故 `ScrollView` 里的一行 `List`、
  `Tab` 当前页里的 `Table` 都能作为源/落点被拖起/放置，无需注册在顶层。
- **行级载荷**（A3 能力协议 `hit_drag_item`/`drag_item_any`/`drop_index_at`）：`List` / `Tree` / `Table` 是**行级**拖拽源与
  落点，`Tab` 是**标签头 reorder** 源与落点；按下时携带源行 `item_index` + 完整数据快照（`drag_item_any` → `@drop` 的
  `item_data`/`item_any`，可 downcast 回原结构体），经过落点时 `@dragover`/`@drop` 的 `item_index` 携带**插入行位**。
- **插入指示线**：行级落点悬停时在 Overlay 层绘一条主色细线（纵向 List/Tree/Table=高 2px 横线，横向标签条=宽 2px 竖线），
  坐标由 `drag_insert_rect(index)` 给出并按容器偏移换算回屏幕。
- **边缘自动滚动**：光标悬停可滚动落点（List/Tree/Table/ScrollView/Tab 标签条）上/下（或左/右）边缘带内时，随每次
  移动步进滚动一小格，边拖边滚。
- **幽灵影像**：Active 时在 Overlay 层随光标绘制被拖行/标签的半透明影像。
- **已交付（A 组基座 + B 组同源接管 + C 组跨组件编排）**：事件族 + `DragCoordinator` 阈值状态机 + 注册表总线四挂点 + `draggable`/`drop-target` DSL 双路径 +
  容器内部下钻 + List/Tree/Table 行级协议 + Tab 标签头 reorder + 插入指示线 + 边缘自动滚动 + 幽灵影像；
  **Tab 同源排序与内容区四缘分屏**（B1）、**List/Tree/Table 同源行重排 + 视图模型回写通道**（B2）、
  **OS 跨应用文件拖放进窗口**（B3，仅桌面）、**TextArea/RichEditor 文字选区同源移动 + 跨控件复制**（B4）、
  **Input / Code 同法接入**（B4 残余，四个文本控件共用一套总线钩子）——详见 §6.11.7。
  C 组已落地：**容器内层子件的 DnD 能力位登记**（C0，按 id 下钻寻址）、**设计器组件箱拖进画布即打开**（C1）、
  **项目树文件行拖进编辑区标签条打开**（C2）、**可停靠面板把手**（C3，`layer-dock`/`layer-strip`）——详见 §6.11.8。
- **登记后续（尚不可用）**：
  - **B1 残余**：把标签**拖出窗口**成浮顶层窗、副栏迷你标签条内的页**起拖**（当前副栏页只能靠 × 合回）；
  - **B2 残余**：Tree 拖拽**改父子层级**、Table 行拖到表头做**列分组**；
  - **B3 残余**：把内容**拖出到 OS**（写剪贴板/拖文件出去）只做「只进不出」；Web / Android 平台未派发文件拖放事件；
  - **C2 残余**：设计器编辑区为**带外共享 `Code`**（`editor_tabs` 只是 34px 标签带、无内容区），故「拖到内容区四缘=分屏打开」
    在工作台尚未接通；该形态的**内容型 Tab** 版本已在示例页 `ac/tab` 实装，编辑区容器化后可直接复用一行回调；
  - **C3 残余**：常驻层换边只改锚位、**不做跨层吸附/嵌套停靠**；竖排条带拖到 `Top/Bottom` 需配套横排朝向的 `.ui`。

> 跨切面语义（能力属性/事件族/自动接管/模型回写/OS 拖放）的组件文档口径见 [拖拽与放置 dragDrop](huiyu-gui/documents/zh/drag_drop.md)。

#### 6.11.6 实现链路（源码）

- **事件族**：`EventType::{DragStart,DragOver,Drop,DragEnd}` + `from_str("dragstart"/"dragover"/"drop"/"dragend")`（`event/event.rs`）。
  注册与派发复用既有 `callback_handlers` 通用登记（`widget_factory.rs` 的 `EventType::from_str`），DSL `@dragstart` 等自动可登记，**无新登记点**。
- **纯逻辑协调器**：`event/drag.rs::DragCoordinator`（`DRAG_THRESHOLD_PX=4.0`、阶段 `Idle/Pending/Active`、
  `on_press/on_move/on_release/on_cancel`、源 id 与 item 载荷透传）——无渲染/无 widget 依赖，独立单测钉死时序。
- **注册表总线**：`WidgetRegistry` 持有 `drag: DragCoordinator` + `drag_last_target` + 能力集合 `draggable_ids`/`drop_target_ids`；
  四个挂点分别接在 `handle_mouse_click` 末尾 `drag_begin_at`（仅命中 `draggable_ids` 才 `on_press`）、
  `handle_mouse_drag` 的 `drag_move_events`、`handle_mouse_release` 的 `drag_release_events`、
  `handle_key_event` 的 Escape → `drag_cancel_events`。`DragOver`/`Drop` 的 `widget_id` 改路由到落点，`DragStart`/`DragEnd` 保持源。
- **能力位来源**：`set_drag_caps`/`set_draggable`/`set_drop_target`；静态路径在 `widget_factory.rs` `create_widget` 臂读
  `draggable`/`drop-target`（`AttrValue::Bool`/`String` truthy），运行期路径在 `widget_trait.rs` `set_widget_attr` 顶部拦截（这两个是
  注册表级能力位、不下发组件）。`drop_widgets`/`clear` 会联动清理集合并复位状态机。
  常驻层把手属性 `layer-dock`/`layer-strip`（C3）走**同一双路径**，登记进 `WidgetRegistry::layer_handles`（见 §6.11.8）。
- **行级能力协议**（`widget_trait.rs::Widget`，默认全 `None`/`false`，零回归）：`hit_drag_item`/`drag_item_any`/`drop_index_at`/
  `drag_insert_rect`/`drag_edge_scroll`/`has_drag_inner`/`drag_inner_hit`。List/Tree/Table/Tab 覆写前五个，ScrollView/Tab 覆写
  `has_drag_inner`+`drag_inner_hit`（交出命中内部子件与内容空间偏移 `(dx,dy)`）。总线 `resolve_drag_item`/`resolve_drop_index`/
  `resolve_drop_hint`/`edge_scroll` 先取顶层自身行级，再经 `drag_inner_hit` 下钻并按 `(dx,dy)` 折算喂内层。
- **视觉增强**：`WidgetRegistry` 新增 `drag_ghost`/`drag_source_any`/`drag_insert_rect` 字段，`render_overlays` 在 `drag.is_active()`
  时绘插入指示线 + 幽灵影像；`drag_move_events` 刷新插入线与驱动边缘自动滚动并标脏，`drag_release_events`/`drag_cancel_events` 复位。

#### 6.11.7 框架自动接管、模型回写与 OS 文件拖放（B 组）

**同源自动接管**：抬起时，总线先解析「实际处理放置的组件」的注册指针（`resolve_takeover_handler`：候选为注册落点 +
坐标命中的任意顶层），**仅当它与拖拽源是同一组件**（`Arc::ptr_eq`）才问该组件要不要就地处理（`dnd_auto_drop`）；
返回 `DndAuto::{Ignored, Reordered{from,to}, Restructured}`。跨组件拖放（源≠落点）**一律不接管**，落点语义全权交应用侧
`@drop`——框架不知道目标组件该怎么消化这枚数据。`@drop` 回调在接管后照旧派发。

接管后的索引统一按「移除前插入位」口径换算：`to = if insert > from { insert - 1 } else { insert }`，越界或 `to == from` 视为 `Ignored`。

| 组件 | 就地处理内容 | 不介入条件 |
|------|--------------|------------|
| `Tab` | 主标签条内拖动=页序重排；拖到内容区**四缘各 25%**（左/右=竖分栏、上/下=横分栏）=拆到副栏，该缘高亮预览 | 落在中间（Center）、或主栏仅剩一页 |
| `List` | 整行拖拽换序（`reorder_row`） | — |
| `Table` | 整行拖拽换序（`reorder_row`） | **排序激活时**（`sort_column.is_some()`）不改数据 |
| `Tree` | 根层换序（`reorder_root`，子节点随父整棵位移）；非根层按落点三分区跨父级搬运（`move_node`）；`drop-into: true` 时根层源的 Into 档也改搬运 | **过滤生效时**（一律不接管） |

Tab 分屏的副栏带迷你标签条 + 可拖分隔条（`split_bar` 属指针跟随的「自理拖拽」改 `split_ratio`，与 DnD 解耦）；
合回靠点副栏迷你标签条上该页右侧的 **×** 把手（与 `closable` 无关）。副栏页当前**不起拖**（`hit_drag_item` 只命中主条带）。

**模型回写**：同源重排完成后，框架把同一步移动写回视图模型——`WidgetFactory::reorder_view_bound_items` 按组件 id 在
`options_bindings`（主）/`reverse_bindings`（兜底）里查到 `data: {{field}}` 的字段名，调视图的 `reorder_field_items(field, from, to)`
（`#[view]` 宏的 `reorder_vec_arms` 生成），并刷新 `list/tree/table_data_cache`（否则窗口尺寸一变、整树重建就把顺序拽回去）。
回写时点在 `handle_mouse_release` 抬起后取 `take_dnd_reorder`；常驻层 rail 单独收集后回写，守锁序铁律
`VIEW_REGISTRY → view(AsyncMutex) → widget_registry(std Mutex)`。

> **回写边界**：`#[view]` 宏只为 **`Vec<T>` 字段**生成回写臂——单值字段、Select 的 `options` 字段拿不到回写，
> 框架只改视图内顺序，下一次数据同步会覆盖回来。组件自身声明的「不接管」条件优先级更高。

**OS 跨应用文件拖放（仅桌面）**：平台侧（`huiyu-gui-platform-desktop/src/handler.rs`）把 winit 的一批 `DroppedFile`
事件缓冲合并，合成一个 `InnerEvent::FileDropEvent`。批次终点与落点两处都不能靠 winit：其 `Drop` 实现**只发路径、
无任何批次结束标志**，而事件循环跑 `ControlFlow::Wait`——若坐等「其后首个非拖放事件」来冲刷，松手后鼠标不再进窗就没有
窗口事件，整批路径会一直悬挂到**下一次**拖放才被错发（表现为「只能拖一次」）；故收到 `DroppedFile` 时立刻
`request_redraw`，用一个必然到来的 `RedrawRequested` 充当批次终点。落点坐标在**本批首个** `DroppedFile` 到达时经
`GetCursorPos` + `ScreenToClient` 实时抓取（`win_client::cursor_in_client`，折 DPI 后存 `pending_pos`）——拖放期间 OLE 独占鼠标，
目标窗口收不到 `CursorMoved`，缓存的 `last_mouse_pos` 还是拖之前的旧值，直接用它第一次碰巧能命中、之后每次落点失配。
`app.rs` 派发 → `WidgetRegistry::handle_file_drop` 命中光标处声明了 `drop-target: true` 的组件，向它发 `@drop`：

| 字段 | 内容 |
|------|------|
| `item_data` | 全部文件绝对路径，**换行拼接**的文本 |
| `item_data_any` | `Vec<String>` 快照（推荐 downcast 取这个） |
| `value` | 落点坐标 `"x,y"` |

光标处无声明的落点则整批丢弃（外部拖放无应用内源，既不配发 `DragEnd` 也不发 `Drop`）。当前只做「**只进不出**」的
Drop 目标；把内容拖出到 OS 不做。

**文字选区拖拽（B4）**：`TextArea` / `RichEditor` 同时声明 `draggable: true` + `drop-target: true` 后，选中的文字即是一枚可拖项：
拖到本框内别处 = 就地移动（删原选区→按位移校正落点插入），拖到另一个文本框 = 复制插入（源不变）；只读框两侧均不生效。
总线侧新增三个默认关死的钩子：`dnd_requires_item_source`（true 时按下未命中具体项不进 Pending，避免文本区整体被当拖拽源与
原生扩展选区冲突；按下链同步让位：`draggable` 且落在非空选区内才交给 DnD，否则仍走原生拖动选区——该让位判定**顶层按下路径
与宿主内容点击路径**（`ScrollView::handle_content_click`，经注册表透传 `draggable_ids` 集合）两处都织入，只织顶层会让
示例页这类被注入 `content_slot` 的内层文本控件「按下即清选区、拖拽永起不来」）、`dnd_accepts_text` /
`dnd_insert_text`（抬起时若同源接管未发生且落点声明接受文字、拖拽载荷可 downcast 出 `String`，则在落点光标处复制插入）。
无头验证的障碍在于总线钩子只有 `(x, y)` 而无 `render`，文字坐标↔光标反算又需实时字宽测量：两控件均在**渲染期**缓存像素布局
（`TextArea` 缓存逐可视行的前缀累计字宽 `cached_layout`，`RichEditor` 捕获 `build_layout` 的逐字符边界屏幕坐标 `dnd_positions`），
交互期据此反算插入光标、选区包围盒与插入指示线；不改总线签名，既有总线测试零返工。同源移动为 `DndAuto::Restructured`，
**不进模型回写队列**（控件内部文本态，非 `Vec<T>` 模型位移）。

**文字选区拖拽的其余文本控件（B4 残余）**：单行 `Input` 与 `Code` 代码编辑器接入**完全同一套总线钩子**
（`dnd_requires_item_source` / `dnd_accepts_text` / `dnd_auto_drop` / `dnd_insert_text`），语义与只读保护与 TextArea/RichEditor 逐字一致，
差异仅在坐标反算的缓存口径：`Input` 渲染期缓存单行逐字符前缀宽 `dnd_char_x`（`TextArea.cached_layout` 的一维版），
`Code` 因**等宽字体**只需三个标量 `dnd_geom = (char_w, content_x, line_height)`（行号槽宽参与 `content_x`，长行/多行由裁剪兼顾），落点 `(行, 列)` 直接除得，同源移动需按 `(行, 列)` 三分支位移校正（同行/跨行尾/跨行下）。
文字拖拽一改内容文本，总线就在 `@drop` 之后按新增钩子 `Widget::dnd_text_snapshot()`（默认 `None`，四个文本控件覆写）
**补发 `@input`**（载荷为拖拽后全文），使逐键输入与拖拽改文回写模型走同一条链路——否则绑定型编辑器（如设计器编辑区
`text: {{current_code_text}}` + `@input: "on_code_input"`）的拖拽结果会被下一次绑定重放用旧文本盖掉。

> 可运行演示见示例应用：`ac/tab` 页的 `ac_dnd_tab`（B1 排序与四缘分屏）、`ac/list_tree` 与 `ac/table` 页的行重排段、
> `ac/list_tree` 页底部的 `ac_drop_zone`（B3 文件拖入即时回显）、`ac/textarea` 页的双框拖拽段（B4 框内移动/跨框复制）与
> `ac/richtext` 页（B4 编辑器内选区移动）、`ac/input` 页底部与 `ac/code_editor` 页底部的双框拖拽段（B4 残余：
> 单行输入框 / 代码编辑器）。设计器侧：控件库行拖进预览区（C1）、项目树文件行拖进编辑区标签条（C2）、
> 左侧 rail 顶部/底部两个把手（C3）。

#### 6.11.8 跨组件编排与可停靠面板（C 组）

**C0 · 容器内层子件的能力位登记**（C1/C2 的前置修复）：`draggable`/`drop-target` 过去只在工厂递归到**顶层**时登记，
写在 `ScrollView` / `Tab` / `Splitter` / `Dialog` / `Drawer` / `FloatLayout` / `Badge` **内部子件**上的能力位会漏登记（总线
也只按顶层寻址），表现为「属性写了不生效」。现由 `WidgetFactory::register_dnd_caps_tree` 沿 `children` 递归补齐
（与主递归共用同一份 `apply_dnd_caps` 口径），命中下钻则改走 `WidgetRegistry::dnd_widget(id)` **按 id 寻址**，
不再要求是顶层；运行期 `set_widget_attr` 路径同样递归。故设计器页片段（`assets/ui/pages/*.ui` 经 `Include` 烤入
`TabPage` 内容）里的 `List { draggable }` / `ScrollView { drop-target }` 与写在顶层完全等价。

**C1 · 组件箱拖进画布**（设计器）：`pages/designer.ui` 的控件库 `List` 声明 `draggable: true`（已有 `@click` 添加路径不变），
预览区 `preview_slot`（`ScrollView`）声明 `drop-target: true` + `@drop: "on_palette_drop"`。源≠落点→框架**不自动接管**，
`Drop` 路由到落点；回调优先把 `item_data_any` downcast 回被拖行的原结构体 [`PaletteItem`]，取不到则回退用
`event.source_index` 索引模型，两者都不可得（如 OS 文件拖入落在此区）则静默忽略。

**C2 · 项目树拖到标签条打开**（设计器）：`main.ui` 的 `project_tree`（`Tree`）声明 `draggable: true`，`editor_tabs`（`Tab` 标签带）
声明 `drop-target: true` + `@drop: "on_project_drop"`；回调 downcast [`ProjectNode`]（其 `id` 即绝对路径），文件则打开为新标签，
目录只回显状态。「拖到内容区四缘=分屏打开」需落点 Tab **拥有内容区**：工作台 `editor_tabs` 只是 34px 标签带（编辑区为
带外共享 `Code`），`drag_split_intent` 在零高内容区恒返回 `None`；该形态已在示例页 `ac/tab` 用内容型 Tab 完整实装
（一行 `handle_split_drop`），编辑区容器化后可直接接用。

**C3 · 可停靠面板把手（`layer-dock` / `layer-strip`）**：常驻层（`Window` 根下的 `layer-*` 节点，如设计器左侧 rail）支持两个把手属性，
**无需任何回调代码**：

| 属性 | 拖它做什么 | 释放后 |
|------|------------|--------|
| `layer-dock: "<层 id>"` | 拖到窗口**另一侧**松手 → 该层换边停靠（Qt Creator 拖标题风格） | `re_anchor` + `relayout_persistent_layers` 整窗重排 |
| `layer-strip: "<层 id>"` | 沿停靠轴拖动 → 改条带**厚度**（下限 `MIN_STRIP=24px`） | `set_strip` + 内容区随之内缩 |

- 把手值是该层的 **ui 名**；`WidgetRegistry` 把命中的组件当自带可拖位登记进 `layer_handles`（**不必再写 `draggable`**），
  未越拖拽阈值的按下仍是普通点击（不影响同一面板上的导航按钮）。
- 链路：`drag_release_events`（仅 `drag.is_active()` 时）排出 `LayerDragRequest` → app 的 MouseRelease 里 `take_dnd_layer()`
  **先收集、跳出 rail 循环后回写**（守锁序铁律 `VIEW_REGISTRY → view(AsyncMutex) → widget_registry(std Mutex)`）→
  `persistent_layer::apply_layer_drag`（`side_at`/`strip_at` 就近判定）→ `WidgetFactory::relayout_persistent_layers`。
- 面板**厚度唯一权威源是停靠规格**（`Dock::Left(48.0)` 与拖拽结果），因此 `.ui` 根宽应写 `match_parent` 而不是写死 48px；
  默认规格不变时观感与旧版逐字一致（零回归）。
- 朝向约束：竖排 `VLayout` 条带只在 `Left ⇄ Right` 之间保持观感，拖到 `Top/Bottom` 需配套横排朝向的 `.ui`
  （`HLayout` + `height: match_parent`）；框架侧四边停靠均已接通。

#### 6.11.9 DnD 地基（分层 / 钩子族全表 / 不变式 / 扩展指南）

6.11.1–6.11.8 讲「怎么用」与各批交付明细；本节把 DnD 当作**可扩展子系统**描述：由哪几层构成、每层只允许做什么、
新增一个「可拖 / 可落」组件必须满足什么契约。**接入新组件前先读本节**，再回头看 6.11.5 的命中细则。

**四层结构（依赖单向向下，下层不认识上层）**

| 层 | 源码 | 职责 | 依赖边界 |
|----|------|------|----------|
| **L0 会话状态机** | `event/drag.rs::DragCoordinator` | 只有 `Idle/Pending/Active` 三态、`DRAG_THRESHOLD_PX=4.0` 阈值、源 id 与行载荷透传，产出四个 DnD 事件 | 不碰渲染、不碰 widget，可独立单测（`event::drag` 自带时序测） |
| **L1 注册表总线** | `widget_trait.rs::WidgetRegistry`（`drag` / `draggable_ids` / `drop_target_ids` / `layer_handles`） | 能力位登记、四挂点驱动、源/落点/行级命中解析、容器下钻与坐标折算、Overlay 视觉（幽灵影像 + 插入指示线）、两个收尾队列 | 只调 L0 与 L2 钩子，不写业务语义 |
| **L2 组件能力协议** | `widget_trait.rs::Widget` 的 `dnd_*` / `drag_*` / `hit_drag_item` 等钩子 | 组件自述「我能不能被拖、能不能接落、这一项怎么接待」；**默认全部关死** | 只读写自身字段 |
| **L3 应用编排** | 视图 `#[callback]`、`View::reorder_field_items`、`persistent_layer::apply_layer_drag` | 跨组件放置语义、模型回写、常驻层换锚重排 | 消费 L1 的事件与队列 |

这套分层是硬约束：**L1 不许认识具体控件类型**（只按下钻钩子寻址），**L0 不许持有 widget**，
组件差异全部收敛在 L2 的默认空实现里——这也是 B4 能给四个文本控件接线而**不改任何总线签名**的原因。

**钩子族全表**（`impl Widget`，除注明外默认值即「不参与」）

| 组 | 钩子 | 默认 | 语义与当前覆写者 |
|----|------|------|------------------|
| 源识别 | `hit_drag_item(x,y)` | `None` | 命中第几项：`(行索引, 显示文本, 该项矩形)`（矩形取**组件自身坐标系**，总线换算到窗口）；List/Tree/Table/Tab |
| 源识别 | `drag_item_any(index)` | `None` | 该项完整数据（类型擦除，可 downcast 回原结构体）；同上 |
| 源识别 | `dnd_requires_item_source()` | `false` | `true`=**只有命中具体项才进 Pending**（否则整块组件都算拖拽源）；四个文本控件 |
| 落点识别 | `drop_index_at(x,y)` | `None` | 该坐标对应的插入位（`0..=count`）；List/Tree/Table/Tab |
| 落点识别 | `drag_insert_rect(index)` | `None` | 插入指示线矩形（组件自身坐标，总线换算到屏幕绘在 Overlay） |
| 落点识别 | `drag_edge_scroll(x,y)` | `false` | 命中上/下（或左/右）边缘带时步进滚动一小格并需重绘；可滚动落点 |
| 容器下钻 | `has_drag_inner()` / `drag_inner_hit(x,y)` | `false` / `None` | 交出**命中的内部子件**与内容空间偏移 `(dx,dy)`；ScrollView / Tab |
| 容器下钻 | `dnd_inner_find(id)` | `None` | **按 id** 取内部子件（C0：内层子件不进主注册表，故能力位与寻址都靠它） |
| 同源接管 | `dnd_self_target_default()` | `false` | `true`=写了 `draggable` 就默认也是自身落点；List/Tree/Table/Tab |
| 同源接管 | `owns_drag_drop_zone(x,y)` | `false` | `true`=该坐标由源容器独占（防内层 drop-target 抢走）；Tab 四缘分屏 |
| 同源接管 | `dnd_set_preview` / `dnd_clear_preview` | `false` | 拖拽悬停期登记/清除预览意图（Tab 四缘高亮、Table 分组列、Tree `drop-into` 的整行 Into 提示） |
| 同源接管 | `dnd_auto_drop(src_index,x,y)` | `Ignored` | 同源落地就地处理，返回 `DndAuto::{Ignored, Reordered{from,to}, Restructured}` |
| 文字 | `dnd_accepts_text()` / `dnd_insert_text(text,x,y)` | `false` | 接收文字选区并在落点光标处插入；**四个文本控件**（只读保护在 `dnd_insert_text` 内部判，不靠能力位） |
| text 语义 | `dnd_text_snapshot()` | `None` | 落地改文后的**全文快照**，总线据此在 `@drop` 之后补发 `@input` |
| 常驻层 | DSL `layer-dock` / `layer-strip` | — | 不走 `Widget` 钩子：工厂直接登记进 `layer_handles`，收尾排 `LayerDragRequest` |

**不变式（改 DnD 相关代码前逐条自查）**

1. **新钩子必须默认关死**（`Ignored` / `false` / `None`）——这是「新增能力零回归」的唯一保障，B1/B2/B4/C0 全部照此落地。
2. **`@drop` 与 `@dragend` 互斥**；但同源接管命中（`takeover.is_some()`）也算「合法释放」，故零 DSL 的自身重排也能走到 `Drop` 分支。
3. **坐标一律窗口逻辑像素绝对坐标**；唯一例外是下钻：内层子件自身的空间坐标 = 窗口坐标 **+** `(dx,dy)`（ScrollView 取滚动偏移，Tab 取内容区偏移），漏加就整条落点偏一个滚动量。
4. **同源判定用指针相等**（`Arc::ptr_eq`，兜底 `hid == t && src == Some(t)`），不是 id 相等——内层子件与顶层容器的 id 不同名域。
5. **插入位是「移除前」口径**：`to = if insert > from { insert - 1 } else { insert }`，越界或 `to == from` 视为未变化。按下标存储的选中/悬停/勾选态必须同映射位移（`dnd_mapped_index`）。
6. **总线钩子不给 `render`**：凡需字宽/行高的一切反算，一律在**渲染期**缓存标量（`TextArea.cached_layout` / `RichEditor.dnd_positions` / `Input.dnd_char_x` / `Code.dnd_geom`），交互期纯读缓存——故拖拽命中要求该控件**至少渲染过一帧**。
7. **标脏归组件**：钩子返回 `true` 表示「我改了，需要重绘」；结构性变化由总线追加 `needs_full_render`。禁止在钩子里自行 `request_redraw`。
8. **锁与 await**：注册表锁内只做同步钩子调用；跨 `await` 的回写（模型、常驻层重排）先 `take_dnd_reorder()` / `take_dnd_layer()` **收集出队**，跳出循环后再执行，守 `VIEW_REGISTRY → view(AsyncMutex) → widget_registry(std Mutex)` 锁序。
9. **能力位双路径**：静态字面量与运行期 `{{field}}` 都必须接（§11.3 铁律）；C0 之后登记沿 `children` 递归（`register_dnd_caps_tree` 与主递归共用 `apply_dnd_caps` 同一口径，不升第二套判断）。
10. **模型回写只覆盖 `Vec<T>`**：`reorder_view_bound_items` 经 `#[view]` 宏生成的回写臂生效，单值字段/Select `options` 拿不到，改了也会被下次数据同步盖回。
11. **让位判定双路径织入**：文本控件「按下落在既有非空选区 → 交给 DnD、跳过原生扩展选区」的守卫，顶层按下与宿主内容点击（`ScrollView::handle_content_click`）是两处独立代码，**必须同口径织入**——只织其一会让注入滚动容器的内层文本控件（示例页内容整体走 `content_slot`）按下即清选区、拖拽静默起不来（的 ScrollView 宿主缺守卫教训）。
12. **拖拽影像走保留 Overlay 条目，不新增第四份渲染分发**：`Active` 期由总线注册一枚保留 id `DRAG_GHOST_OVERLAY_ID = u64::MAX` 的 `OverlayEntry`（`render_fn` 空、`click_fn` 恒 `false`、bounds = 影像覆盖 ∪ 插入线），借既有 Overlay 能力拿到「渲染门转入 Overlay 分支」+「`save_background_regions` 快照干净底图供下帧擦影」+「松手 `unregister_overlay` 走移除分支收尾」三件现成能力，**不为拖拽另开一条绘制通路**。像素快照经 `Render::peek_region`（graphics 层 trait，默认 `None`、tiny-skia 覆写）**只读回读**，禁用 `render_to_buffer` / `present_rgba` 这类会消费脏区记账的出口；无 CPU 像素图的后端（wgpu / Web）自动退成合成卡片。因光标恒压在自己身上，四处输入判定（`has_blocking_overlay` / `mouse_in_overlay` / `click_in_overlay_bounds` / 右键 `in_overlay`）**必须对幽灵层豁免**，否则 `mousedrag` 立即断流；bounds 变化只能**重注册**（置 `overlay_changed`），仅 `mark_overlay_dirty` 会让旧位置擦不掉、拖出残影带。

**接入一个新组件：四步**

1. **先问能不能零代码**：只要「整块可拖 / 整块可落」，组件侧一行不改——DSL 写 `draggable: true` / `drop-target: true` 即可（能力位是注册表级的）。
2. **要行级/文字/结构语义才写钩子**：在 `impl Widget for Xxx` 里覆写上表对应项，**严格保持未命中即返回默认值**（不 panic、不改内部状态）。同源就地处理只做 `dnd_auto_drop`，跨组件语义一律留给应用侧 `@drop`。
3. **补几何缓存**（若需要坐标反算）：在 `render` 里把字宽/行高/内容原点存进 `RefCell` 缓存，交互期只读；不要改总线签名去要 `render`。
4. **补无头测 + 回归**：用 `WidgetRegistry` 直接驱动「按下 → 越阈值移动 → 抬起」并断言事件序列与载荷（不复用真实鼠标链）。既有测试基座：
   `widget_trait.rs::dnd_bus_tests`（总线四挂点/落点路由/能力位翻转/行级端到端/插入线与边缘滚动几何）、
   `widget_trait.rs::dnd_takeover_tests`（同源接管与模型回写入队）、
   `widget_factory.rs::dnd_caps_tree_tests`（C0 内层能力位与 `layer-dock` 登记）、
   `widget_trait.rs::drag_ghost_tests`（影像双形态、Overlay 条目仅在越阈值激活后建、不吃输入、跟随置脏、收尾撤层、窗口夹取）、
   `widget_trait.rs::drag_ghost_snapshot_tests`（需 `tiny-skia` 特征：`peek_region` 回读与夹取、带渲染器起拖抠到真快照、`render_overlays` 后光标处像素确被搬运）、
   `event/drag.rs` 的时序测（阈值边界/取消路径）。改完必跑 `cargo test -p huiyu-gui-core --lib`。

**给应用侧的两条捷径**

- **收尾队列**：`take_dnd_reorder() -> Option<(源 id, from, to)>`（同源重排回写模型）、`take_dnd_layer() -> Option<LayerDragRequest>`（常驻层换锚/改厚），二者都是「取出即清」，漏取会留到下一次抬起。
- **数据取法**：`event.item_data_any` 优先 downcast 回原结构体，退化用 `event.source_index` 索引模型，两者都不可得（如 OS 文件落在应用内落点）就静默忽略，不要误当业务数据。

### 6.12 回调执行模型：并发、排队与不阻塞渲染

本节是「回调不阻塞 UI 渲染」改造（Phase 0–4）落地后的**唯一权威口径**。改回调链路、写耗时回调、
或排查「画面卡住」之前先读完这里。

**线程全景图：回调与 UI 线程是什么关系**

一句话：**`#[callback]` 不在 OS 主线程上跑；它和 UI 泵同在一条名为 `huiyu-ui-loop` 的线程里，但它是泵之外的一个独立任务。** 下图是 native 三端（桌面 / Android / iOS）的完整分工 ——

```mermaid
flowchart TB
    subgraph MAIN["OS 主线程（winit 事件循环 / Android 主线程 / iOS 主线程）"]
        OS["系统输入：鼠标 / 键盘 / 触摸 / IME / 窗口消息"]
        EV["window_event()、平台 handler"]
        MBR["RedrawRequested / Resized（各端路径略有差异）：executor.block_on 内做 resize 去抖整树重建 + 全量 draw() 或增量 render_dirty_window，并在本线程 present"]
    end

    subgraph UILOOP["huiyu-ui-loop 线程（唯一 UI 上下文：tokio current_thread + block_on 永不停歇）"]
        PUMP["UI 泵：recv() → 合并高频事件 → route_event() 同步判路由"]
        REG["WidgetRegistry：命中测试 + 改组件内部态 + 标脏"]
        FIFO["每视图一条 FIFO：同视图串行，跨视图并发"]
        CB["回调任务：View::handle_callback() → 用户 async fn"]
        TAIL["收尾三段：标量绑定重放 → 布局重排 → 行数据回灌，再补投一次重绘"]
        RASTER["render_dirty_window()：布局 + tiny-skia 光栅（view_ref 用 try_lock，拿不到就沿用上帧）"]
    end

    subgraph BG["后台线程（仅 native）"]
        POOL["blocking 线程池：task::run_blocking"]
        BGT["自起线程：background_task::Task 的后台段"]
        BRIDGE["bridge Runtime（多线程）：只承接主线程 handler 里的 block_on"]
    end

    subgraph WD["看门狗线程（仅 native，非 wasm）"]
        WDT["每 500ms 采一次泵心跳：静止达阈值 → 取消在途回调 + 落盘现场工件"]
    end

    SCR["屏幕：present 在哪个线程渲染就在哪个线程提交（softbuffer / 默认 Metal）"]

    OS --> EV
    EV -->|"输入类事件 → UiMessage（mpsc）"| PUMP
    EV -->|"RedrawRequested / Resized"| MBR
    PUMP --> REG
    REG -->|"产出语义 Event"| FIFO
    FIFO --> CB
    CB -->|"await 重活"| POOL
    POOL -.->|"结果回投"| PUMP
    CB --> BGT
    CB --> TAIL
    TAIL --> RASTER
    PUMP -->|"RenderDirtyRequest"| RASTER
    RASTER -->|"本线程当场 present"| SCR
    MBR -->|"本线程当场 present"| SCR
    MBR --> BRIDGE
    WDT -.->|"cancel 令牌：丢弃在途 future（只在 await 点生效）"| CB
```

读图五条（这是理解后面所有小节的前提）：

- **OS 主线程不只投消息**：输入类事件翻成 `UiMessage` 投给泵；但 `RedrawRequested` / `Resized` 仍在本线程 `executor.block_on` 里跑（resize 去抖整树重建、全量 `draw()` / 增量 `render_dirty_window` + present）。Phase 1 之后它**不再** `block_on` 跑任何**用户回调**，但框架自己的渲染与重建仍在这里。
- **`huiyu-ui-loop` 是唯一的 UI 上下文**：泵、全部回调任务、定时器循环都在这条线程的 `current_thread` Runtime 上，`spawn_ui` 出去的任务**不会迁移线程**——所以视图交互态可以放心放 `thread_local` / `#[state]`，`debug_assert!(on_ui_thread())` 由运行时保证。
- **渲染有两个入口**：泵收到 `RenderDirtyRequest` 时在 ui-loop 渲染；OS 自发重绘走主线程的 `RedrawRequested` 分支。两处都会光栅，靠窗口 `Mutex` + 视图 `try_lock` 互斥；**`present` 是谁渲染谁提交**（softbuffer 与默认 Metal 都是 `requires_main_thread_present()==false`），只有 mac Metal 在 `HYGUI_METAL_XACT=1` 回退档才置 `needs_full_present` 回投主线程补一次 `republish_existing()`。
- **回调与泵「同线程、不同任务」**：泵 `recv()` 到事件后只做「判路由 + 入队」就立刻回 `recv()`，**不 await 回调本身**。因此回调 `await` IO / 锁期间，渲染、其它视图、其它窗口全部照常推进；同一视图的后续回调才排队（决策 D4）。
- **重活必须离开 `huiyu-ui-loop`**：纯计算走 `task::run_blocking`（blocking 池）或自己起线程（`background_task::Task`）；Web 两条都不通，只有 `task::chunked` 分片让出（§6.12.6）。

**Web（wasm）没有第二条线程**

浏览器只有一个 JS 主线程，上图里「主线程投消息 → 泵 → 回调 → 光栅 → 上屏」全部压在同一条线程上，`spawn_ui` 落到 `spawn_local` 的微任务：

```mermaid
flowchart TD
    subgraph JS["浏览器 JS 主线程（唯一线程）"]
        DOM["DOM 事件：click / key / resize / rAF / Promise 回调"] --> MSG["转 UiMessage"]
        MSG --> WEBPUMP["UI 泵：同样 recv() → route_event() → 入队"]
        WEBPUMP --> WEBCB["回调任务（spawn_local 微任务，与泵交替执行）"]
        WEBCB --> WEBTAIL["收尾 + render_dirty_window 光栅"]
        WEBPUMP --> WEBTAIL
        WEBTAIL --> SHOW["canvas / WebGL 上屏"]
    end
    WEBCB -.->|"等待 Promise / 定时器：让出控制权，帧继续"| DOM
    WEBCB ==>|"同步忙等：整页一起冻结"| NIL["无看门狗线程可观测，也没有取消：只能靠 task::chunked 预防"]
```

- Web 侧没有泵尾让出（`yield_now` 在浏览器会走 `setTimeout(0)`，把定时器钳位请进泵循环），也不需要——那边「一个浏览器事件 = 一条消息」，泵处理完必然让出。
- 因此 Web 上「回调卡住」的护栏只有 `perf|callback.slow`（判据是 `yields=0` 且墙钟超阈），它是**事后读数**，不是中断手段。
- Web 的 `RedrawRequested` 同样走 `executor.spawn` 起一条渲染任务（`block_on` 在 wasm 上直接 panic，见 `platform-web/src/executor.rs`），但仍在同一条线程，故上图不再单列；它比原生少的是「另一个线程能看见你卡住」。

**四端差异速查**

| 维度 | 桌面（Windows / Linux / macOS） | Web（wasm） | Android | iOS |
|---|---|---|---|---|
| 线程构成 | OS 主线程 + `huiyu-ui-loop` + 后台池 + 看门狗 | **仅 1 条**（JS 主线程） | 同桌面 | 同桌面 |
| 事件入口 | winit `window_event()` → `UiMessage` | 浏览器事件 → `UiMessage` | `android-activity` 主线程 → `UiMessage` | UIKit / CADisplayLink → `UiMessage` |
| 泵的驱动 | `huiyu-ui-loop` 上 `rt.block_on` 永不返回 | `spawn_local` 的 future 由 JS 微任务驱动 | 同桌面 | 同桌面 |
| 回调执行线程 | `huiyu-ui-loop`（与泵同线程，不迁移） | JS 主线程 | `huiyu-ui-loop` | `huiyu-ui-loop` |
| 回调 `await` 期间渲染 | 照常 | 照常 | 照常 | 照常 |
| 全量 / 增量渲染与上屏 | **两个入口**：ui-loop（泵与收尾补投）、OS 主线程（`RedrawRequested` 分支）；谁渲染谁 present | 同一条线程（`RedrawRequested` 走 `spawn`） | 同桌面 | 同桌面（`HYGUI_METAL_XACT=1` 时 present 回投主线程） |
| 同步忙等（零 `await`） | 冻住 UI 与泵，可由看门狗取消 / `run_blocking` 挪走 | **冻住整个标签页**，不可中断 | 同桌面 | 同桌面 |
| 停摆自检 + 判死取消 | ✅ 有 | ❌ 无（无第二条线程可观测） | ✅ 有（本轮未真机复测） | ✅ 有（本轮未真机复测） |
| 泵尾让出 `yield_to_callback_tasks` | ✅ | ❌（会引入定时器钳位） | ✅ | ✅ |
| 后台并行的唯一手段 | `run_blocking` / 自起线程 | `task::chunked` | `run_blocking` / 自起线程 | `run_blocking` / 自起线程 |

> 这张图与 §6.12.2 的「在等 / 在烧」判据、§6.12.7 的执行上下文契约是同一件事的三种表述：图看线程归属，表看故障分型，契约看谁能断言。

#### 6.12.1 一句话模型

回调**仍在 UI 线程上执行**，但从「泵 inline `await` 它」改成了「**同线程的并发任务**」：

```text
UI 泵（单任务）  recv() → route_event() 同步判路由 → spawn_callback() 入队 → 立刻回到 recv()
                                                    ↓
每视图一条 FIFO ──► CallbackScheduler ──► 该视图空闲时起一个回调任务（UI 线程并发）
                                                    ↓
                          View::handle_callback() → apply_*_bindings → sync_view_data（仅低频事件）→ 补投渲染
渲染（同线程）    每帧对各视图 view_ref 走 try_lock()：拿不到 = 有回调在跑 → 本帧沿用上帧
```

于是「回调在等什么」与渲染彻底解耦：回调 `await` IO / 锁 / Promise 期间，泵已回到 `recv()`，
其它视图、其它窗口、渲染管线全部照常推进。

#### 6.12.2 四类平台的物理边界（必须分清，否则承诺不可兑现）

| 回调慢的病因 | 判据（`perf|callback` 的 extra） | 桌面 | Web(wasm) | Android | iOS |
|---|---|---|---|---|---|
| **在等**（IO、锁、帧、Promise） | 墙钟高、`cpu%` 低 | ✅ 已不阻塞渲染 | ✅ 已不阻塞渲染 | ✅ | ✅ |
| **在烧**（纯计算、零 `await` 点） | 墙钟高、`cpu%` ≈ 100% | ✅ 可挪 `task::run_blocking` | ⚠️ **JS 单线程不可达**，只能 `task::chunked` 分片让出 | ✅ 同桌面 | ✅ 同桌面 |
| **不可让出**（同步死循环，全程零 `await`） | 无读数（线程被占死，连日志器都没机会跑） | ❌ 取消无效；唯一出路是 `HYGUI_CB_WATCHDOG_ABORT` 或外部重启（§6.12.11③） | ❌ 整页冻结且**结构性无检测**（§6.12.11④） | 同桌面 | 同桌面 |

> Web 侧「同步忙等冻结标签页」是语言契约，不是实现缺陷。任何声称能让 Web 也不阻塞同步回调的方案都不可信；
> 框架在这里能做到的是把「静默卡死」变成「一条 `warn` + 可测的让出点」。

#### 6.12.3 同视图全序（决策 D4）

- **跨视图并发、同视图串行**：每个 `ViewId` 一条 `VecDeque` + 一个「在途」标记，至多一个在途任务。
- 这是刻意保留的既有隐式前提：同一视图的模型字段读写、`sync_view_data` 时序**不会交叠**。
  代价是「一个视图里有一个慢回调时，该视图的后续回调排队」——危害面从改造前的「整条泵瘫、四端一起停」
  缩小为「单个视图让路」。
- 判读方法见验收夹具第 ④ 个按钮（计数 + 变长睡）：读数必须恒为 `1,2,3,…`，**出现重复或跳号即并发化过头**。

#### 6.12.4 渲染让路与补投（决策 D3）

- 渲染/只读取值路径上的 `view_ref` 已从 `lock().await` 降级为 `try_lock()`；拿不到锁记一条
  `perf|render.skip`（`reason=view_busy`）并登记该视图待补绘。生命周期路径（`on_create` / `on_destroy` / `on_leave`、
  注册、导航）仍用 `lock().await`——它们本就不与回调并发。
- 回调任务**收尾补投**一次脏渲染，故跳帧只丢中间态、**不丢终态**，无需应用侧做任何补偿。
- 收尾本身是**三段**（M25 后每段都按「有没有真变化」最小化，判据合一处、不各立一套）：

| 段 | 入口 | 触发范围 | 最小化判据 |
|---|---|---|---|
| ① 标量绑定重放 | `apply_attr_bindings_min` | **所有**事件（per-attr 短比较，成本与回灌不是一个量级） | 视图侧维护「字段值快照」，只推自上次观测以来**确实变过**的字段；未变字段其全部绑定整条跳过 |
| ② 布局重排 | `apply_layout_bindings`（前置门 `apply_layout_bindings_gated`） | 同上 | 复用 ① 算出的「有无**布局绑定**字段变化」；无变化 ⇒ 连 DSL 树克隆都省。`applied_layout`（解析值 + 窗口尺寸）兜底判据**保留不删**，两层互补 |
| ③ 行数据回灌 | `sync_view_data` / `sync_view_data_for` | **仅低频**事件（下表） | 按视图**脏集**折成 Skip / Only / Full 三档 |

- ③ 的事件档位沿用 M23 定案、本期未动：`Scroll` / `Wheel` / `MouseMove` / `MouseDrag` /
  `Input` 这类**每帧都来**的高频事件不回灌。它们是改造前从不走 `sync_view_data` 的路径
  （旧口径只有视图注册、点击派发、`UpdateRegion` 三条），而整表回灌要逐绑定字段 `clone` 全部行
  + 重建缓存 + 把目标组件标脏，Retina 软渲下每帧多付一次就等于把滚动帧率砍半。
- 低频档内再按脏集分三档（集合类绑定**不做自动 diff**——逐元素比较与整表 clone 同量级，
  属于「为省成本引入更高成本」，故改由视图侧显式声明）：

| 条件 | 档位 | 效果 |
|---|---|---|
| 高频事件 | 不回灌 | 与改造前一致 |
| 低频 + 视图参与脏集协议 + 脏集为空 | `Skip` | 整轮回灌跳过 |
| 低频 + 脏集非空 | `Only(fields)` | 只回灌列出的字段 |
| 低频 + 不参与协议 / 读不到脏集（宏视图**从未显式标过脏**、未挂 `view_ref`、或锁被回调持着而让路） | `Full` | **全量**，与改造前逐字一致 |

  「读不到脏集」必须折成 `Full` 而不是 `Skip`——把未知当成「没有脏字段」就是静默丢数据。**M42** 据此
  把宏视图改为**惰性 opt-in**：`#[view_impl]` 生成的 `dirty_fields()` 带一位 `throttle_enabled`，从未
  `mark_dirty` 过**集合类字段**（`Vec<T>` 绑定字段）就恒返回 `None` ⇒ 走全量，逐字等同改造之前；
  首次显式标脏才转入 `Some(..)` 节流（此后粘住，`clear_dirty` 不回退开关）。
  为什么必须改：宏生成实现原先**无条件**返回 `Some(&self.dirty_fields)`，而 `Some(&[])` 的语义是
  「本轮无字段变 ⇒ 整轮跳过」——每一个忘登记脏字段的视图（全仓当时一个也没有调过 `mark_dirty`）
  都因此稳定复现「换页码高亮会动、行数据不变」：高亮走 ① 的标量快照自动重放、行集走 ③ 的脏集。
  `set_field`（widget→model 回写）只登记字段名、**不**打开该开关——回写按定义只服务标量双向绑定。
  **`mark_dirty` 仍是回灌节流工具，不是响应式属性系统**（漏标只是这一轮不回灌、多标只是多回灌一条，
  不构成任何一致性契约）。
  回归保险：`HYGUI_SYNC_STRICT=1` 把 ③ 的低频档一律退回全量；`HYGUI_REPLAY_STRICT=1` 把 ①② 两段
  一并退回改造前的全量剖面（① 走 `apply_attr_bindings`、② 的前置门恒开）——两个开关是为**同一个 exe
  交叉跑两档**取证而加的（V1 的 before 基线），常态一律不开；开启不改变任何绑定终值，只改成本
  （由常驻门禁 `strict_replay_stage_matches_min_replay_end_state` 钉住）。
- ① 的**已知语义差异**：外部代码直接 `set_widget_attr` 覆盖了某个绑定属性后，若绑定字段本身没再
  变，下一轮**不会**把它「纠正回」模型值（省下的正是这笔纯浪费的下发）。需要强制纠正走
  `request_data_sync` / `update_region`，或让页面经历一次 resize / 热重载的整树重建——**全量重放只留在
  这几条**：四处 `apply_attr_bindings` 入口（视图注册、建窗注册、`UpdateRegion`、`SyncViewData` 消息），
  外加整树重建 `build_widgets_for_view_sync` 内的内联逐条重放（与 `apply_attr_bindings` 共用同一求值出口）。
- 回调里确实改了行数据时，仍可用 `global_api::request_data_sync(view_id)` 显式要求立刻回灌。
- 队列合并同理把 `Scroll` 也纳入「同件同类取最新」（其 `value` 是**绝对偏移**，非增量），
  滚动积压时一轮即达终态；`Wheel` 仍逐条保留（`value` 是 delta，合并即丢滚动量）。
- 收尾补投的 `RenderDirtyRequest` 参与 `coalesce_mouse_events` 的**段内折叠**（与定时器 tick 同级，
  按窗口去重至多一条、排在合并输入之后），不再充当高频事件的排序屏障。
- 极端情况（回调长期持锁）会连续跳帧，由 `render.skip` 计数 + 慢回调 `warn` 暴露。

#### 6.12.5 回调里 `await` 框架服务：已降级为「下帧生效」（Phase 3）

回调内 `await sync_view_data` / `apply_attr_bindings` / `apply_attr_bindings_min` /
`apply_layout_bindings` 这**四个会取本视图 `view_ref` 锁**的入口，改造前是**永久自锁**
（回调持着本视图 `view_ref`，再 `await` 同一把锁即永远 park，只能重启进程）。
（`platform::request_paste` / `pick_*` / `request_file_pick`、`global_api` 的导航与弹窗系列**不在**此表内：
它们不取视图锁、本就构不成重入环，前两者是同步返回或只等对话框槽，后者一律转投 `UiMessage`。）

现在这些入口统一走 `callback_pump::defer_if_reentrant(view_id)`：

- 判据是 `tokio::task_local!` 里记的「当前在回调任务内 + 该 view_id」（用 task-local 而非 thread_local：
  它随任务传播，wasm 同样可用，且并发任务交替时不会互相误判）。
- 命中即**转投对应 `UiMessage` 并立即返回**，效果在下帧生效；同时记一条 `perf|callback.reentrant`
  （`HYGUI_PERF=1` 下每次一条，用来把「靠降级才没卡死」的调用点揪出来）。
- 因此**只有一套 async API**：回调里继续写 `.await` 即可，语义与本文其余章节一致，不需要同步/异步双份入口。

#### 6.12.6 同步重活的两条出路

| API | 平台 | 行为 |
|---|---|---|
| `task::run_blocking(f) -> Result<T, TaskPanic>` | native（桌面/Android/iOS） | 把纯计算挪到 blocking 线程池，`await` 它期间 UI 线程空闲。返回 `Err` 表示任务体 panic（不静默）。**Web 无处可挪**：原地执行并留一条 `warn` |
| `task::chunked(total, per_chunk, work).await` | 全平台（Web 唯一手段） | 合作式分片：每片之间让出，让渲染能插进来。总时长不降反升（浏览器把 `yield_now` 钳到 ≥4ms/片），换来的是帧连续。单片粗到吃掉一帧时自动报 `perf|task.chunk.slow`，照它调小 `per_chunk` |

`task::supports_background_thread() -> bool` 用于在运行期区分这两条路（wasm 返回 `false`）。
Web Worker 真并行**不在本期**（需 COOP/COEP + atomics/bulk-memory，收益与风险均未定，另立 spike）。

#### 6.12.7 UI 线程契约现在是运行时保证（决策 D2、D6）

- 三个 native 平台的 `Executor` 持有**两个** runtime：`rt` 为 `Builder::new_current_thread()`，由 UI 泵独占驱动；
  `bridge` 为多线程 runtime，仅供主线程 handler 的 `block_on` 桥接。`current_thread` 下 `rt.spawn` 的任务
  **保证在驱动线程执行**，`thread_local` 契约从「注释里的约定」升级为运行时保证，并由 `Send` 在编译期把关。
- `platform::spawn_ui(fut) -> bool` 是这层的统一入口（wasm 落到 `spawn_local`）；返回 `false` 表示当前无 UI runtime 可驱动。
- 主线程 handler（winit / Android / iOS）**不跑用户回调**：IME Commit、`Preedit`、
  `Html` 事件、`CloseRequested` 全部改经 `ui_sender` 投 `UiMessage`。仍留在主线程的是
  `RedrawRequested` 的**整条重绘分支**（`handle_window_resize` 去抖重建、去抖后的 `draw()`、
  `republish_existing()`，以及无脏标志时走的增量 `render_dirty_window`，均在 `executor.block_on` 内）
  与 `ScaleFactorChanged` 的纯尺寸记账。
- `invoke_callback` 内有 `debug_assert!(on_ui_thread())`（UI 线程 id 由泵首帧登记），把契约变成可执行断言。
- `task::spawn` 在 wasm 不再静默丢弃任务体（debug 构建 `panic!`、release 记 `error!`）；
  载荷已扩到 `Box<dyn Any + Send>`（`spawn_any` / `take_result_any`），旧 `String` API 原样保留。

#### 6.12.8 `#[state]` 字段属性（决策 D5，Phase 4）

`#[view]` 结构体里标了 `#[state]` 的字段是**纯交互态**：字段照常存在、照常参与 `Default`，
但被宏的 8 处 DSL 绑定臂（`set_field` / `get_field` / `get_select_options` / `get_any_vec` /
`get_field_any` / `get_tree_items` / `reorder_vec` / `get_table_items`）整体跳过，因此**类型不受
`FromStr + Display` 之类绑定约束**，坐标元组、`Cell<_>`、句柄缓存都能直接放进视图模型。

```rust
#[view("ui/ac/mouse_area.ui")]
pub struct MouseAreaDemo {
    pub status_label: String,            // 参与 {{status_label}} 绑定
    #[state] pub ball: Cell<Option<(f32, f32)>>,   // 只在 Rust 侧读写，不进任何绑定臂
    #[state] pub radius: Cell<f32>,
}
```

这解掉了交互态此前只能塞进**无键 `thread_local!`** 的根因（那两个历史包袱已在
`huiyu-gui-example` 的 `ac/mouse_area`、`ac/evenodd_mask` 迁回视图字段）：线程局部跨视图实例残留，
`navigate_to_view_in_place` 反复进入会把上次的小球位置/选区「漏」进来，同页多实例必然串味。
迁回字段后每个实例各持一份，进入页面即回到初始态；`#[state]` 字段对绑定臂不可见这一点有单测把守
（`callback_stress.rs::state_field_is_invisible_to_binding_arms`）。

绘制闭包交给 `global_api::update_*_canvases` 时闭包内不能再借用 `self`，故取值走
`Cell::get()` 读成值（载荷须是 `Copy`）或先取一份 `Copy` 快照——两处迁移分别示范了这两种写法。

#### 6.12.9 仪表与验收

| 节点 | 含义 |
|---|---|
| `perf|pump.lag` | UI 泵单轮「处理耗时 + 上一轮结束后的空等时长」，改造前后对比的主指标 |
| `perf|pump.stall` | 单轮处理耗时超阈（泵被拖住的那一轮），`warn` 级、默认可见 |
| `perf|render.skip`（`reason=view_busy`） | 本帧因视图有回调在跑而让路 |
| `perf|callback` | 回调墙钟 + `handler=<名>,cb=<us>,attr=<us>,layout=<us>,sync=<us>,replay_calls=<实际下发条数>,replay_skipped=<短路条数>,yields=<让出次数>` 与 `cpu=<us>,cpu%=<占比>,scope=<thread\|proc\|none>`（Apple 系只有进程级近似；wasm 拿不到 CPU，`scope=none` 并只按墙钟判断）。`attr/layout/sync` 三栏严格对应收尾 ①②③ 三段、可相加；**门关时这些栏恒 0，一行都不多付** |
| `perf|callback.slow` | 慢回调护栏（**不受门控**）：墙钟超阈 **且** 回调体一次都没让出（让出次数由任务体外的 `CountYields` 适配器统计）——即「在烧」 |
| `perf|callback.reentrant` | 回调内 `await` 框架自身服务，已降级为转投消息 |
| `perf|callback.stall` | 某视图的回调任务**在同一个阶段停住**超阈（默认可见）：快照带 `phase=` / `held=` / `handler=` / `queued=` / `rounds=`，跨视图同时卡住时追加 `;also-stuck=[…]`（见 §6.12.10） |
| `perf|callback.lockwait` | 拿 `view_ref` 锁实际等了超阈那么久（默认可见），即「在等」而不是「在烧」的直接读数 |
| `perf|callback.cancel` | 定点取消真的摘掉某视图的在途回调（warn 级、不受门控）：`view=…;handler=…;phase=cancelled;was=…;rounds=…;queued=…`；积压条数同时进 `CancelReport`（M83，见 §6.12.11②） |
| `perf|task.cancel` | `Task::cancel` 真的取消了一条在途后台任务（warn 级），同条 warn 带 `thread_leaked=1`（M85，见 §6.12.11②） |
| `main=<阶段>;main_held=<ms>ms` | 判死行 / `%TEMP%` 工件 / `StallEvent` 三处共用的主线程归因读数；`<阶段>` 取值是契约（M84，见 §6.12.11①） |
| `perf|task.chunk.slow` | `task::chunked` 单片太粗，让出间隔已吃掉一帧 |

旋钮：`HYGUI_PERF=1` 开流水账（wasm 无 env 能力，恒关闭）；`HYGUI_PERF_SLOW_CB=<us>` 改慢回调阈值（默认 16000）；
`HYGUI_PERF_STALL_CB=<ms>` 改回调**停摆**阈值（默认 3000，同时是 `callback.stall` 与 `callback.lockwait` 的门槛，
两个读数共用一个旋钮才对得上账）；
`HYGUI_REPLAY_STRICT=1` / `HYGUI_SYNC_STRICT=1` 把收尾 ①② / ③ 退回改造前全量（**只用于对照取证**，见 §6.12.4）；
`HYGUI_CALLBACK_GATE` 控 L3 限流档（debug 默认 `Throttle`、release 默认 `Warn`）；
`HYGUI_CB_SAMPLE_MS=<ms>` 改看门狗采样间隔（默认 500，下限 50）；
`HYGUI_RENDER_DEADLOCK_MS=<ms>` 是**渲染档专用**判死阈值，缺省沿用 `HYGUI_CB_DEADLOCK_MS`；
`HYGUI_CB_CANCEL_ON_STALL=0` 关掉判死取消（只报警、要重启），反向对照门禁用它。

**验收夹具**：`huiyu-gui-example` 的 `ac/callback_stress` 页，六个按钮分别覆盖
① 等 300ms、② 忙等 200ms、③ 回调内 `await sync_view_data`、④ 计数 + 变长睡（全序断言）、
⑤ 忙等改 `run_blocking`、⑥ `chunked` 分片，并当场显示回调体自己的墙钟与 CPU 占比。
⑦–⑯ 是停摆 / 取消链的取证位：⑭ `cb_never`（永不返回的 await，验在途取消）、⑮ `cb_render_hang`（让主线程增量渲染先忙等，验「渲染停摆」措辞）、
⑯ `cb_task_cancel`（起 3s 后台活儿、300ms 后取消，验 `TaskCancelled` 回投），后两者见 §6.12.11。

读「画面有没有被冻住」的**主证据是顶栏的 Loading 转环**——它由渲染管线逐帧自转
（`WidgetRegistry::tick_loading_widgets`），既不取视图模型、也不排回调队列，**它转 = 帧还在提交**。
页内那组「帧 #N / 帧间隔」读数**不是**冻结证据：帧心跳 `on_tick` 本身也是本视图的回调，
按 §6.12.3 必须排队，故 `worst_gap_ms` 现在量的是「本视图回调链的排队延迟」。

#### 6.12.10 停摆自检与在途兜底

治理的故障形态是「**画面照常见效、所有视图的异步回调集体不动**」。
改造前这一形态**没有任何一行日志能回答最基本的一问**：任务没被轮询，还是 parked 在某个 `await`。
本轮先把静默死亡做成可诊断，同时修掉两条确凿缺陷：

| 机制 | 位置 | 作用 |
|---|---|---|
| 阶段探针 | `callback_pump::note_phase` / `Probe` | 每个让出点前标一次阶段并记进入时刻，同阶段重复标注**不**重置计时 |
| 停摆自检 | `CallbackScheduler::submit` → `perf|callback.stall` | 提交事件时顺手扫一遍探针：停留超阈即在**默认日志**打出快照（10s 冷却，不刷屏） |
| 等锁读数 | `WidgetFactory::invoke_callback` → `perf|callback.lockwait` | 把「等 `view_ref` 锁」与「跑回调体」拆成两个读数，「在等 vs 在烧」第一次可直接区分 |
| 在途兜底 | `callback_pump::InflightGuard` | `inflight` 标记挂在 `Drop` 上：panic / 任务被取消 / 正常跑完三种死法都经过它；队列非空却退出 ⇒ 记 `error!` 并补一个排水任务 |
| spawn 失败回滚 | `CallbackScheduler::submit` + `claim_backlog` / `undo_claim_in` | 起不来就反认领，条目**留在队列**（不丢事件），该视图下一次提交仍能重新起任务 |
| 泵尾让出 | `Application::yield_to_callback_tasks`（**仅 native**） | 有积压时泵每轮末尾显式 `yield_now`，不再把「回调被轮询」寄托在「泵恰好 park 在 `recv()`」上 |

**日志契约**（改字符串等于改契约）：`phase=` 取值 `spawned` / `wait-view-lock` / `in-callback` /
`in-replay` / `in-data-sync` / `in-redraw` / `draining`。读法三条：

- **完全没有** `perf|callback.stall` 行，而画面还在动 ⇒ 任务根本没被轮询（查 Runtime / 泵侧）；
- 有 `callback.stall` ⇒ 读 `phase=` 即知卡在哪个 `await`；`phase=in-callback` 卡点在用户回调体里，
  其余各档都属框架侧收尾；`rounds=0` 是「起任务后首轮就没走完」，与「跑了很久才卡住」两类分开；
- 多个视图卡在同一种 `phase` ⇒ 指向**锁环**（跨视图 ABBA）而不是单点卡死，此时 `also-stuck=[…]` 是唯一线索。

> 自检寄生在**提交路径**上而非常设定器：`callback_pump` 因 `task_local!` 不做 `tokio_with_wasm` 重定向，
> 起不了定时器；而「点什么都没反应」必然伴随用户继续点击，每次提交顺手看一眼时间戳即可（探针表为空时
> 只多一次 `is_empty`）。web 侧不接泵尾让出：那边「一个浏览器事件 = 一条消息」，泵处理完必然 park，
> 而 `yield_now` 会走 `setTimeout(0)` 把定时器钳位请进泵循环。

常驻门禁（`callback_pump::tests`，8 颗）：阈值与冷却矩阵、快照只报在途视图并带 `phase/handler/queued/rounds`
与降序、冷却内不重复刷屏、`stall_line` 焦点视图优先与 `also-stuck` 段、探针随在途任务生灭（无在途 ⇒ 不建，
排空 ⇒ 回收）、认领与反认领的原子对、同阶段不重置计时、泵尾让出判据只在真有积压时为真，以及走真实
`InflightGuard::drop` 的行为那颗：**panic 后在途标记被清、条目留在队列、补排水起不来也反认领**。
回归读数：`cargo test -p huiyu-gui-core --features tiny-skia` ⇒ `938 passed / 0 failed / 3 ignored`；
`cargo check --workspace --all-targets` 与 `--target wasm32-unknown-unknown` 均零告警。

**真机读数**（2026-11-17 Windows 桌面，常驻夹具 `scripts/verify_callback_stall.ps1`，示例页
`ac/callback_stress` 的 ①②⑫ 三颗按钮；点击坐标按 DSL 静态推算，再用日志里的 `handler=` 反证确实落点）：

- 阈值降到 `HYGUI_PERF_STALL_CB=1` 后，「① await 300ms」与「⑫ 回调内 panic」各留下一行
  `perf|callback.stall|1000|view=3;phase=in-callback;held=16ms;handler=cb_await;queued=1;rounds=0`
  （panic 那颗为 `handler=cb_panic`）⇒「卡在 await」第一次被日志**指名道姓**，`queued=1` 同帧证明 D4 排队可见；
  回到默认 3000ms 重跑五腿**全静默** ⇒ 合法慢回调不误报。
- ⚠ **自检的固有盲区已被实测确认**：「② 忙等 200ms」在两档阈值下都不产 `callback.stall`
  （忙等占死 UI 线程 ⇒ 期间根本没有提交可供寄生）。该案由 `perf|callback.slow` 兜住，实测
  `handler=cb_burn,yields=0,cpu=203125us,cpu%=102%` —— 「在等」与「在烧」各有各的护栏，不是漏报。
- panic 那颗顺带验到在途兜底的**真端**：`error!`「回调任务未排空即退出（panic）… `handler=cb_panic`
  停在 phase=in-callback（rounds=0），队列尚有 5 条待跑」，其后 `on_tick` 继续被 dispatch、再点 ① 仍能进
  `cb_await`（视图没被打成「此后只入队」的僵尸），进程不退出。Android / iOS / Web 三端未跑。

#### 6.12.11 本批次的能力边界与主线程归因（M83–M86）

本节把「新加的三类读数」与「框架做不到什么」钉在一起，避免把下面几条能力当万能。

**① 主线程阶段归因（M84）**。看门狗每轮除心跳外再读两个原子：主线程当前阶段与在该阶段的停留时长
（`StallPhase` = `idle` / `event-dispatch` / `resize-rebuild` / `full-draw` / `incremental-render` / `present`，
零锁零分配）。判死时日志、`%TEMP%` 工件、`StallEvent` 三处带**同一行** `main=<阶段>;main_held=<ms>ms`，
并按两条臂分别判定：

- 心跳静止 ≥ `HYGUI_CB_DEADLOCK_MS`（缺省 1500ms）⇒ 泵/UI 线程整体死，`held` = 心跳静止时长；
- 心跳仍推进、但主线程停在渲染档 ≥ `HYGUI_RENDER_DEADLOCK_MS`（缺省沿用上者）⇒ **渲染停摆**，
  `held` = 主线程在该档的停留时长。这一格在 M84 之前完全盲：心跳活着就不告警，于是「画面不动、回调照跑」
  没有任何一行日志可查（D2）。
- 措辞按 `cancelled == 0 && main.is_render()` 分级：一个回调都没取消、主线程又在光栅 ⇒ 报「渲染停摆」，
  否则报「回调/泵停摆」。方向弄反会把排查整体引到错误的一端。
- 采样间隔 `HYGUI_CB_SAMPLE_MS`（缺省 500，下限 50）：再小只是让看门狗自己变成负载，默认值不动即为零回归。
- 边界：只覆盖**打了标**的区间；handler 之外的同步长活儿（库里自己的忙等）显示 `idle`（按空闲处理，
  它确实没停在我们知道的任何一段里）。阶段是进程级单槽（主线程只有一条）；Web 无看门狗 ⇒ 有数无人读。
- 取证夹具：`ac/callback_stress` 的 ⑮ 按钮（`cb_render_hang`，仅 debug 构建生效）让**下一次主线程**增量渲染
  先忙等。钩子只在「当前阶段 == `incremental-render`」时被消费，泵侧的同一函数调用不消费——否则忙等会落在
  ui-loop 上，只验出「泵停摆」，验不到渲染那一臂。

**② 取消的两种粒度（M83 + M85）**。

- 回调轮次：`global_api::cancel_view_callbacks(view_id)` 只打一个视图（置位 + 唤醒），看门狗改为「先找真停摆者
  （`phase=in-callback` 且 `held` 最长），命中只取消它，未命中才回退全量」。被丢掉的积压经
  `global_api::take_cancel_reports()` 交回业务（`CancelReport` 含 `queued` 与 `handler`；队列上限 32/进程，
  溢出只计数不堆积）。
- 触发者除上面两个，业务还能在回调体内**给自己挂超时预算**（`CancelScope::deadline(ms)` /
  `arm_deadline(ms)`）：不必等看门狗阈值，到点折算成同一次取消、本轮在下一个让出点被丢弃。
  取消现场（断在哪一段、跑了几轮）可由 `current_cancel_handle()` 的 `last_phase()` / `rounds()` /
  `last_cancel()` **peek**（不取走）——与 `take_cancel_reports()` 是同一条队列的两个消费口。
  四件套用法与边界详见 [background_task.md](huiyu-gui/documents/zh/background_task.md)。
- 后台任务：`background_task::Task::cancel(token)`（等价 `global_api::cancel_task`）摘归属 + 作废结果 +
  回投 `UiMessage::TaskCancelled`，done 段拿到 `TaskOutcome::Cancelled`；详见
  [background_task.md](huiyu-gui/documents/zh/background_task.md#取消)。

**③ 做不到的：不可让出的同步死循环（A1）**。必须与第 ① 条同一段读，否则会误以为「判死即可救」：

- 取消（`CancelHandle` / 定点取消 / `Task::cancel`）**只能在让出点生效**：`await` 点、分片边界、
  闭包内部的显式检查。全程零 `await` 的同步死循环没有任何让出点，取消对它**不产生任何效果**；
- 这类停摆的唯一出路是 `HYGUI_CB_WATCHDOG_ABORT=<ms>`——判死后先发 `StallEvent{kind=Aborted}`、跑 abort 前钩子
  （硬预算，缺省 500ms），再 `std::process::abort()`，把「卡死」变成「崩溃」交给外部守护重启；或干脆由外部看守
  直接重启进程。Web 上没有第二条线程，连判死都不存在，只剩刷新页面。

**④ 做不到的：Web 结构性无检测（A4）**。wasm 只有一条 JS 主线程，看门狗、阶段归因、判死取消、`main=` 读数
**全部在编译期就是空实现**（不是配置问题，改 env 也没用）。Web 能做的只有两件：把同步重活改成
`task::chunked` / `chunked_adaptive` 分片（每片之间让出），以及事后经 console 桥看到 `callback.slow` /
`callback.stall_scale`（`?hygui-log=info` 以上）。故 §6.12.2 表里 Web 那一列「不可中断」是语言契约。

**⑤ 取消之后：不重试、不跨视图级联（C2）**。框架丢弃被取消的那一轮（回调 future 或后台结果）即结束，
**不自动重放、不自动重试**，也不因为 A 视图被取消去动 B 视图。补偿点只有两个：回调侧 `CancelScope` 的清理闭包
后台侧 done 段的 `Cancelled` 臂。业务若不在两处收尾，半成品写入就留在模型里——框架不持快照，
无法回滚（C1 边界）。

**⑥ 复测状态**。2026-11-18 桌面腿（Windows 22H2，debug + `cb-hang`，watchdog
`deadlock_ms=1500 / render_deadlock_ms=1500 / cancel_on_stall=true`）拿到两处结论：

- **⑯ M85 已转正（真机全套命中）**：`Task::cancel(token=1) → true`；两条 warn（取消当刻 + 后台段跑完，
  均带 `thread_leaked=1`）；`perf|task.cancel` 打点与 `pump.lag|msg=TaskCancelled` 回投；done 段收到
  `Cancelled`（`cb=5us`，无 `TaskDone`）；视图此后照常可点。
- **⑮ 桌面走不到——结构缺口，已降 `[~]`**：钩子登记成功（`cb-render-hang: requested=3000ms
  (debug_assertions=true)`，dispatch 也落到 `handler=cb_render_hang`），但**永不消费**：无
  `callback.deadlock` 报警、无「渲染停摆」措辞、无新工件，dispatch 后日志连续无 3 秒空洞。根因：Windows
  正常业务每帧增量渲染由**泵线程**处理 `RenderDirtyRequest` 消息驱动（`UserEvent` 无此变体、该渲染臂未打标），
  主线程阶段恒不等于 `incremental-render` ⇒ 消费判据永不成立。本条 ① 中「泵侧同一函数调用不打标」的设计
  在 Windows 上恰好覆盖了全部正常渲染路径；修复方向（未实施，详见 Roadmap M84 章「L5 真机缺口」）：泵线程
  渲染消息处理点打标并放开消费，或按平台登记「Windows 渲染停摆表现为 stalled 臂 + `main=idle`」。
- **Web 腿（2026-11-18 实测）**：CDP 驱动 Edge 进入夹具页成功，但 ⑭⑮⑯ 三颗按钮（含早于本批次的 ⑭）
  在 Web 端不渲染（整行/行尾缺失；serve 产物 sha256 与磁盘一致、非旧构建；桌面同 DSL 正常）⇒ ⑮⑯
  **无入口可点**，Web 侧读数仍空。且即使可见，按 ④ Web 结构性无检测、⑯ 只会走「就地执行」退化（
  `cancel → false`、done 拿到 `Done`）。缺行原因未定位，登记为观察项。
  同批 新增的 ⑰（回调内自挂预算）与 ⑮⑯ 排在同一行，**本次复测之后才加入、未上 Web 复点** ⇒
  按同一观察项对待（它的预算走等待侧同源代码，缺的是入口不是机制，但未经实测不得写成「Web 可用」）。
- 旧工件澄清：本轮脚本读取的 `huiyu-cb-deadlock-13360.txt`（`cb_never held=28146ms`，本地 15:13）是 M79
  取证残留；本次运行（本地 16:45）未产生新工件，该读数**不采信**。
- Android / iOS 「判死 → 取消 → 视图恢复」仍**环境阻塞未跑**，`perf|callback.cancel` 在这两端无实测读数；
  M81–M83 的端到端结论仍只到「同源编译通过 + 时序两半由单测钉住」。

Roadmap 中这两项分别以 `[~]`、`[x]` 登记，不接受任何「三端已验证」的说法。

---

## 7. 布局系统

### 7.1 `Window`（根容器）

```qml
Window {
    title: "Huiyu GUI Zoo - All Components"
    width: 1000px
    height: 800px
    # 子组件（布局 / 基础组件 / 浮层）
}
```

整个应用的顶层容器，可包含布局、组件，以及**浮层类组件**（`Popup` / `Dialog` 放在 `Window` 下，不随 ScrollView 滚动）。

支持 `borderless: true`（别名 `frameless`）无边框属性（仅建窗时生效），配合 `Application::close_current_window` / `drag_current_window` 实现自绘标题栏的关窗与拖动：属性、API 与注意事项详见 [container.md](huiyu-gui/documents/zh/container.md)，可运行演示见示例应用 `ac/borderless_window`。

### 7.2 `HLayout` / `VLayout` / `BoxLayout` / `GridLayout`

```qml
HLayout {                 # 水平排列
    width: match_parent
    height: wrap_content
    space: 8px
    background: #26262b
    border: 1px solid #444444
    border-radius: 6px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # 占满剩余横向空间
}
```

- `HLayout` 子组件从左到右；`VLayout` 从上到下；`BoxLayout` 自由 / 盒式定位；`GridLayout` 网格排列。
- 四者统一支持 `background` / `background-color`、`border`、`border-radius`。
- `space`：子组件间距；`weight`：按比例分配剩余空间。
- `padding-left` / `padding-top` / `padding-right` / `padding-bottom`：四边内边距，优先于 `padding` 简写；`hidden: true` 的子件不建件、不占位。精确口径（含 9 个自绘容器）见 [§7.7](#77-自绘容器的统一布局口径)。

### 7.3 `ScrollView`（滚动容器）

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 8px
    background-color: #1e1e23
    # ... 需要滚动的内容（会被内部包成一个 VLayout）
}
```

- 直接子节点会被自动包装为一个 `VLayout`（`space` 用作垂直间距）。
- 内容超出可视区域时在窗口边缘出现滚动条；支持双向（纵向 + 横向）滚动与嵌套 ScrollView。

### 7.4 `Splitter`（可拖拽分隔的多面板容器）

一个 `Splitter` 承载 **N 个面板 + N−1 条可拖拽分隔条**。面板用 `SplitterPanel` 显式声明（每个 `SplitterPanel` = 一个面板，其子节点为该面板内容）；未写 `SplitterPanel` 时**每个直接子件各占一个面板**。

```qml
Splitter {
    width: match_parent
    height: 420px
    direction: horizontal   # horizontal（左右，条竖直）/ vertical（上下，条水平）；注意是 direction，不是 orientation
    ratio: {{split_ratio}}  # 首条初始比例 0.0~1.0（多面板时其余条按均分）
    bar-thickness: 6
    min-ratio: 0.2          # 左/上侧比例下限（与面板 px 下限取更严者）
    max-ratio: 0.8

    SplitterPanel { min-width: 120px
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }
    SplitterPanel { min-width: 160px
        List { width: match_parent; height: match_parent data: {{items}} @select: "on_item_select" }
    }
    SplitterPanel {
        TextArea { width: match_parent; height: match_parent text: {{body}} @input: "on_body_input" }
    }
}
```

- **面板内子件按竖排堆叠**：带 `height: Npx` 的子件先占定高，其余按 `weight`（默认 1）分剩余高度，宽度铺满面板；拖条时子件随面板矩形实时重排。
- **两类尺寸约束并存**：`min-ratio`/`max-ratio` 是比例约束，`SplitterPanel` 的 `min-width`（水平主轴）/`min-height`（垂直主轴）是 px 硬下限，取更严者。两个方向的值都留档，运行期 `set_attr(id, "direction", ...)` 改方向会自动换用另一项，无需重建。
- **双击任一条** → 只把那条复位到默认比例（各条各自持有默认快照）。
- **条上折叠按钮**（`collapsible: true`）：每条沿长度方向分置两个箭头，各收起一侧面板——收起把面板压到它**自己的** `min-width`/`min-height`（不吃 `min-ratio`），再点同一箭头回到折叠前快照；拖走已折叠的条或双击复位会自动清除折叠态。命中与绘制同源，且**先于分隔条判定**。
- **光标形状**：悬停/拖拽分隔条时窗口光标按主轴切 `col-resize`（水平布局的竖条）/`row-resize`（垂直布局的横条），悬停折叠按钮为 `pointer`，离开自动回 `default`。形状由组件自述（`Widget::cursor_shape`）、`WidgetRegistry` 汇总去重后交 `Window::set_cursor_shape`；容器**下钻子件**，嵌套 Splitter / `Tab` 页内 / `ScrollView` 内容区的条都能由宿主正确表态。
- **事件**：拖条过程发 `@input`、抬起发 `@change`，值 = **被拖那条**的比例（比例未变不发）；点折叠按钮**即时**发 `@change`（无 `@input`、不经抬起定值）；内嵌 Splitter 拖条/折叠时以**内层 component id** 冒泡，`take_pending_events()` 逐层上抛，应用侧不必为嵌套额外接线；`Tab` 页内与 `ScrollView` 内容区的 Splitter 走同一冒泡链路。面板内子件的 `@click` / `@input` / `@change` 同样由容器冒泡派发。
- **横竖混排靠嵌套**：单控件只做单向，L 形 / T 形 / 宫格在面板里再放一个 `Splitter`，外层 `relayout` 级联驱动内层重排，各层各拖各的、各层各自双击复位。
- **重建不丢态**：面板子件不在主 `widgets` 表内，故滚动位置 / `Tree` 展开态 / 嵌套分隔比例的快照采集与回注都**递归下钻** `Splitter` 面板（resize / 热重载后位置仍在，见 §7.6）；子件可按 id 跨层寻址（`find_widget_by_id` 深钻），数据绑定与 `set_widget_attr` 正常下达。**例外**：快照只存比例、**不存折叠态**——重建后几何仍停在折叠位，但箭头方向与“原路展开”能力丢失（需跨重建请用 `ratio`/`collapsible` 数据绑定）。
- 配色：`background-color` 未设走主题 `surface_color`，`bar-color` 未设走主题 `border_color`，二者均可覆写；折叠箭头走 `theme.on_surface_color`、悬停 `theme.primary_color`。

> 属性 / API / N 面板 / 嵌套 / 重建语义完整说明见 [splitter.md](huiyu-gui/documents/zh/splitter.md)；可运行演示见示例应用「分割与分栏」页（`ac/divider`，含 S2 多面板、S4 三层嵌套与 ③ 面板折叠三段演示）。

### 7.5 `Tab`（选项卡）

```qml
Tab {
    width: match_parent
    height: 240px
    tab-height: 36px
    border: 1px solid #444
    TabPage { title: "Tab 1" VLayout { Label { text: "内容 1" } } }
    TabPage { title: "Tab 2" VLayout { Label { text: "内容 2" } } }
}
```

- 每个 `TabPage` 的 `title`（或 `text` / `label`）为标签文字；其首个子节点作为该页内容模板。

### 7.6 自带滚动条的组件清单

以下组件**内部自建滚动能力**（内容溢出自带滚动条，无需再包一层 `ScrollView`）；源码均位于
`huiyu-gui-core/src/component/widget/`：

| 组件 | 滚动方向 | 滚动条出现条件 | 说明 |
|------|----------|----------------|------|
| `ScrollView` | 纵向 + 横向 | 内容超出可视区 | 通用滚动容器；最外层纵向滚动条挂窗口右边缘统一管理；支持嵌套 ScrollView（滚轮边界转发） |
| `List` | 纵向 | 行总高超出组件高度 | 轨道/滑块色取 `theme.list_scrollbar_color`；支持滚轮与滑块拖拽 |
| `GridView` | 纵向 | 单元行总高超出组件高度 | 新增：轨道/滑块同取 `theme.list_scrollbar_color`，滚轮/滑块拖拽/悬停全套接线；可视区间只调虚拟化基座 `visible_cell_range`，内容总高与可滚上限走同一条 `content_extent()` 算式（详见 [grid_view.md](huiyu-gui/documents/zh/grid_view.md)）。**`height` 请写显式值**——布局层没有本件的 `wrap_content` 估算分支，写了只会拿到 0 高 |
| `Tree` | 纵向 | 展开节点总高超出组件高度 | 同取 `theme.list_scrollbar_color` |
| `Table` | 纵向 + 横向 | 行总高 / **可滚列**总宽超出组件尺寸 | 双滚动条（`draw_scrollbar_y` / `draw_scrollbar_x`）：滑块可拖拽、轨道点跳（命中带为整条轨道，横轴取叠加条带 8px、纵轴取 10px），滚轮滚纵、触控板横向手势滚横（`scroll_x_by`）；表头随横向滚动同步定位；`fixed: "left"/"right"` 锁定列不随横向滚动，横向轨道仅覆盖中部可滚视口（详见 [table.md](huiyu-gui/documents/zh/table.md)）。**宽度请写 `match_parent`**：写死像素且宽于外层 `ScrollView` 视口时，会同时出现「外层横条 + 表格横条」两条，后者还被外层裁掉一截拖不到 |
| `TextArea` | 纵向 | 文本行数超出可视高度 | 滚动条可拖拽（`scrollbar_geom` / `begin_scrollbar_drag`），滚轮亦可 |
| `RichEditor` | 纵向 | 富文本内容超出可视高度 | 同 TextArea，滑块支持拖拽 |
| `Tab` | 纵向（内容区）+ 横向（标签条） | 当前页内容总高超出内容区；标签总宽超出 Tab 宽度 | 内容区轨道/滑块为内置固定色（非主题键），支持滚轮滚动；标签条溢出时在条带底缘叠加一条**横向滚动条**（轨道色取 `theme.list_scrollbar_color`），滑块可拖拽、轨道可点跳；溢出时 `addable` 的 `+` 按钮**钉在条带右缘**不随标签滚出（同锁定列语义），标签可视区相应让出按钮宽；光标落在标签条上时滚轮**独占给标签条**横向推动（不再穿透外层 ScrollView），点击/新增标签自动滚入视口 |
| `Select` | 纵向（下拉面板） | 选项总高超出面板限高 | 面板自动限高 + 内部滚动，滑块取 `theme.list_scrollbar_color`；搜索过滤后同样适用 |
| `TreeSelect` | 纵向（下拉面板） | 展开树节点总高超出面板限高 | 同 Select，面板限高 + 滑块 |

> - **有滚动能力但无可见滚动条**：`Cascader`（面板内容支持滚轮滚动，不绘滑块）；`Input` 仅为光标/文本视口位移，不属滚动条范畴。
> - 判断组件是否需要再包 `ScrollView`：上表组件自身已处理溢出，直接给定高度即可；**不在表内**的组件（如长 `VLayout`、图片集）需要滚动时才包 `ScrollView`。
> - 滚动条底色与窗口/容器主题无关（是组件内部逻辑），若需自定义颜色可改 `theme.list_scrollbar_color`（对 List/GridView/Tree/Table/Select/TreeSelect 生效）。
> - **滚动位置在整树重建（resize / reload / 热重载）后保留，纵横两轴均覆盖**：`get_all_scroll_offsets()` 采集 `(组件 id, 纵向偏移, 横向偏移)`，`restore_scroll_offsets()` 在数据回填后回注（`WidgetFactory::build_widgets_for_view_sync`）。对应恢复入口：`ScrollView::restore_scroll_offset[_x]`（须先 `prepare_layout`）、`Table::restore_scroll_offset[_x]`、`Tab::restore_strip_scroll`（标签条横向）；List/GridView/Tree 无横向溢出能力。采集与回注均**递归下钻** `ScrollView` / `Tab` / `Splitter` 的内部子件（这些子件不在主 `widgets` 表内），故分隔面板里的 List/GridView/Tree 滚动位置、Tab 页内的滚动件同样跨重建保留；`Tree` 展开态（`get_all_tree_states`）与 `Splitter` 分隔比例（`get_all_splitter_ratios`）走同一套下钻口径。新增可滚轴时必须同步扩展该三元组，否则表现为「窗口一最大化就弹回起始位置」。

### 7.7 自绘容器的统一布局口径

`Table` / `ScrollView` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `FloatLayout` / `Splitter` 这 9 个容器的子件由**容器自己**建件与落位（不经过主布局引擎），但它们与顶层布局容器读的是**同一份 `.ui` 声明**，必须给出同样的几何。为此九者共用一套实现（`huiyu-gui-core/src/component/widget/layout_util.rs`），**六条规则**与主引擎（`huiyu-gui-ui/src/tree/locate.rs`）同源，后两条（对齐、分布）由 接入：

| 规则 | 结论 |
|------|------|
| 内边距 | `padding-left/top/right/bottom` 优先；**四边都为 0 时**才回落 `padding` 简写（1~4 值，如 `padding: 10px 20px`）。只要写了任一边，简写整体不再参与 |
| 间距 | `space` 只插在**相邻可见**子件之间：gap 总数 = `space × (可见子件数 − 1)`，首个之前、末个之后都不留 |
| 隐藏 | `hidden: true` 的子件**不建件、不占位、不占 gap**，且级联——隐藏一个容器即整棵子树跳过（`Badge` 例外，保留其自有语义） |
| 权重 | `weight: N` 吃「可用尺寸 − 固定尺寸合计 − gap 总数」后的余量，按 `N / ΣN` 分配 |
| 对齐 | **交叉轴**按五级回落摆子件：子件显式 `h-align`/`v-align` > 子件 `gravity` > 容器显式 > 容器 `gravity` > 贴左/贴顶。竖排流管水平落点、横排流管垂直落点；子件不比可用尺寸窄（高）时恒不移 |
| 分布 | **主轴**消费 `justify-content` 六档，与 `weight` 互斥；容器侧有 `match_parent` 子件时余量已被它吃掉，同样不再二次分布。未声明 / `start` ⇒ `(0, 0)`，落位逐位不变 |

分配公式（竖向 / 横向同构）：

```text
内容框宽 = 容器宽 − padding-left − padding-right
内容框高 = 容器高 − padding-top  − padding-bottom
可分配   = 内容框(宽|高) − Σ固定(宽|高) − gap 总数
weight 子件 = 可分配 × weight / Σweight
match_parent 子件（横向）= 可分配 / match_parent 子件数
```

固定尺寸只算**显式声明**的 `width` / `height`；`weight` 子件与 `match_parent` 子件都不计入固定合计。

```qml
# 同一份声明放进 Tab 页模板、Dialog / Drawer / FloatLayout 内容区、Splitter 面板或 ScrollView 内容模板，
# 子件的 x / y / 宽高结果一致（ScrollView 的内容宽另扣 10px 滚动条列）
VLayout {
    width: match_parent
    height: match_parent
    space: 12px
    padding-left: 16px
    padding-top: 12px
    padding-right: 4px
    padding-bottom: 8px

    Label { text: "标题" width: match_parent height: 24px }      # y = 12
    Label { text: "第二行" width: match_parent height: 20px }    # y = 12 + 24 + 12 = 48
    BoxLayout { width: match_parent weight: 1 }                  # 吃剩余高度
    Label { text: "备用行" width: match_parent height: 20px hidden: true }   # 不建件、不占位、不占 gap
}
```

九者的差异只在「读属性的那一层」：

| 容器 | 读在哪 | 说明 |
|------|--------|------|
| `Table` | 行模板 `HLayout` | 行内只做**水平**流，`padding-top/bottom` 不参与；行高由 `row-height` 决定，行模板声明 `height` 时以模板为准；比行高矮的单元格按交叉轴回落摆位，**绘制与命中同口径** |
| `Table`（列模板） | 单元格内 | 左右内边距固定 8px；子件间距取**首个可见子件**的 `space`（缺省 6px）；该路径没有承载容器级声明的节点 ⇒ 对齐/分布**不适用** |
| `ScrollView` | 内容模板的 `VLayout` / `Form` | 四边 `padding-*`；内容宽 = 容器宽 − 10px 滚动条独占列；`VLayout` 档另消费 `gravity` / `h-align` 与 `justify-content`（`Form` 只有垂直流，无交叉轴） |
| `ScrollView` | 内容模板的 `HLayout` / `BoxLayout` | 只认 `padding-left/right`，高度方向由子件自身或自然高度决定；`HLayout` 档另消费 `gravity` / `v-align` 与 `justify-content`（`BoxLayout` 是叠放容器、无主轴） |
| `List` / `Tree` | 行模板 `HLayout` | 只认 `padding-left/right`；`Tree` 另按 `indent-width × depth` 留出缩进列；两者都消费 `gravity` / `v-align` 与 `justify-content`，简写 `gravity` 与逐轴 `v-align` 等价 |
| `Tab` | 页模板 `VLayout` / `HLayout` | 未声明高的子件**填满**页内容区（此时交叉轴无余量可移，写 `gravity` 也不动） |
| `Dialog` / `Drawer` / `FloatLayout` | 内容区 | 内容区本身**不带**内边距：单子容器直接展开（自身的 `space` / `padding-*` / 两轴对齐分布都生效），多子走隐式竖排（`space` 固定 8px、未声明高按 32px 兜底），容器级声明取**宿主节点** |
| `Splitter` | 面板内容 | 同上，但隐式竖排 `space` 固定 0、容器级声明取 `SplitterPanel`；面板尺寸另受 `min-width` / `min-height` 约束，那一段分配本身**不适用**对齐/分布 |

> **口诀**：属性写在**容器节点**上才生效。`padding-*` / `space` 写在 `VLayout`、`HLayout`、`BoxLayout`、`Form` 上，不是写在 `Dialog` / `Splitter` / `Tab` 自身。
> 例外是 `Dialog` / `Drawer` / `FloatLayout` / `Splitter` 的**多子隐式竖排**：那条流本身就是个容器，`gravity` / `justify-content` 写在宿主节点（`Dialog { … }` / `SplitterPanel { … }`）上即生效，`padding-*` / `space` 仍请外包一层 `VLayout`。

三处**没有**交叉轴余量或主轴可分布，`gravity` / `h-align` / `v-align` / `justify-content` 在那里刻意**不适用**（不是静默躺着）：`Table` 的**列单元格模板**、`Splitter` 的**面板自身分配**（`panel_rect`）、`ScrollView` 内容模板里的 `GridLayout` / `PathLayout` 档。逐处的原因与等价写法见 [container.md · 不适用清单](huiyu-gui/documents/zh/container.md#不适用清单)。

四条容易踩的坑：

- **内容区没有留白**：`Dialog` / `Drawer` / `FloatLayout` / `Splitter` 多子时走的是隐式竖排，没有容器节点承载 `padding`；要留白请外包一层 `VLayout` 并声明 `padding-*`。
- **子件挤成 32px**：隐式竖排里未声明 `height` 的子件按 32px 兜底（只有单个子件时铺满），显式写 `height` 或用 `weight: 1`。
- **`padding` 与 `padding-*` 不叠加**：只要写了任一边 `padding-*`，简写整体被忽略（不是逐边合并）；需要四边同值就只写 `padding`。
- **`hidden` 之后无法按 id 命中**：隐藏子树不建件，`find_widget_by_id` 拿不到；需要保留实例只改可见性请用 `visible`。

> 完整对照（四边回落优先级、各容器落点逐项说明、`ScrollView` 里 `weight` 的余量来源等）见 [container.md · 自绘容器的统一布局口径](huiyu-gui/documents/zh/container.md#自绘容器的统一布局口径)。

---

## 8. 动画驱动模型

**结论：动画的推进与渲染既不在 winit GUI 主线程、也不在任何独立「渲染线程」，而是由 tokio UI 消息循环（后台异步任务）以 33ms 定时器节拍驱动并就地完成重绘。**

原生端（桌面 / Android）完整链路：

```text
33ms interval 任务（tokio worker 线程）
  └─ 投递 UiMessage::LoadingTick（≈30fps，见 platform-desktop/src/lib.rs）
       └─ UI 消息循环任务 handle_ui_message(LoadingTick)
            ├─ Camera::tick_paint_all()：摄像头帧上屏驱动（多窗全局一次）
            ├─ 逐窗口：
            │   ├─ registry.tick_cursor_blink()：聚焦输入组件光标闪烁（独立于动画）
            │   ├─ registry.has_animation_widgets() → tick_loading_widgets()
            │   │   ├─ 顶层动画组件（anim_widget_ids）逐一遍历推进
            │   │   └─ 顶层 ScrollView → scroll.tick_animations()
            │   │       └─ 遍历 anim_children（内部动画子集缓存）逐一遍历推进
            │   ├─ 有动画推进/光标变/摄像头新帧 → render_dirty_window()
            │   └─ FrameAnimation @triggered / PropertyAnimation @finished 事件
            │       → dispatch_event → render_dirty_window()
            └─ 最终 present()：上传到屏幕（内联在同一 tokio 任务）
```

| 角色 | 所在线程 | 说明 |
|------|----------|------|
| 动画节拍（33ms LoadingTick 定时器） | `huiyu-ui-loop` 线程上的 current_thread UI Runtime（`Executor::spawn`） | 常驻发送；空闲时由 `has_animation_widgets()` 快速跳过遍历 + `render_dirty_window` 无脏早退，空转开销极小 |
| 动画状态推进（tick/插值/帧号） | 同上（UI 消息循环任务） | 插值基于墙钟 `now_ms`，帧率上限 ≈30fps，与 vsync 解耦 |
| 事件回调执行 | **同一条 UI 线程**的并发任务（`callback_pump` 经 `spawn_ui` 起，见 §6.12） | 不再是泵内 inline `await`：回调 `await` 让出时泵与渲染照常轮询；同视图全序、跨视图并发 |
| 动画帧的合成与 present | 同上（同一 Runtime 内联执行） | 框架为 tiny-skia CPU 软渲染，**无独立渲染线程**；谁处理消息谁绘制 |
| winit GUI 主线程 | OS 事件线程 | 只做「OS 事件 → UiMessage」投递，以及 `RedrawRequested` / `Occluded` / `Focused` 等系统重绘时机用 `block_on`（走**多线程桥接 Runtime**）在本线程执行全量 `draw()`；建窗 / resize 重建等必须同步做完的桥接调用同样走 `bridge` |
| 视频 / 音频解码 | 专属后台线程（`video_player.rs` 的 `thread::Spawn`） | 唯一真正独立于 UI 的媒体线程；只负责产帧写入共享状态，UI 侧 `tick` 读帧序号判断是否需要重绘，解码线程不直接绘制。**Web 例外**：Video 无 Rust 解码线程，浏览器 `<video>` 叠加层自解码（见 §3.6 与 [video.md](huiyu-gui/documents/zh/video.md)） |
| Web（wasm） | 浏览器主线程 | 单线程模型：同样的 33ms 定时器由 JS 事件循环驱动，动画 tick 与渲染全部在浏览器主线程完成 |

#### 动画组件注册与识别

系统通过**两条路径**识别哪些组件需要每帧推进：

**路径 1：顶层注册表**（`WidgetRegistry::anim_widget_ids`）

当组件构建完成后写入 `WidgetRegistry::insert(id, widget)` 时，内部按 `downcast` 检测组件类型，命中以下 7 类则把 `id` 加入 `anim_widget_ids: HashSet<u64>`：

| 组件 | 动画内容 | 启动方式 |
|------|----------|----------|
| `Loading` | 旋转圈角度 | 构造即可见即自动转动 |
| `SpriteAnimation` | 逐帧图片/精灵图切换 | `auto-play: true` 构造即播；否则 `play()` API |
| `FrameAnimation` | 内部帧号 +1 | `running: true` 构造即启动 |
| `PropertyAnimation` | from→to 插值 | `auto-start: true` 构造即启动 |
| `Video` | 解码线程产帧读取（Web 为原生 `<video>` 叠加层） | `autoplay: true` 加载即播 |
| `Audio` | 播放进度检测 | `autoplay: true` 加载即播 |
| `Scene3D` (3d) | 自旋转角度 | `auto-rotate: true` 构造即转 |

删除组件时 (`remove`) 同步从 `anim_widget_ids` 移除，保证不空转。

**路径 2：ScrollView 内部动画子集**（`anim_children`）

ScrollView 的子组件**不在顶层 `widgets` 表中**（由内容模板缓存内部管理），故需单独筛选与驱动。

在 `ensure_content_widgets()`（内容首次构建 / `update_region` 重建时调用）内按 `tag` 筛选并缓存为 `anim_children: Vec<(WidgetPtr, u64)>`：

| tag 匹配 | 额外条件 | 动画内容 |
|----------|----------|----------|
| `Loading` | — | 旋转圈 |
| `Carousel` | — | 自动播放切片 |
| `SpriteAnimation` | — | 逐帧图片 |
| `PropertyAnimation` | — | 属性插值（写 `anim_rects`） |
| `FrameAnimation` | — | 帧驱动 + `@triggered` 冒泡 |
| `Video` | — | 解码帧读取 |
| `Progress` | `indeterminate: true` | 不确定态滑动条纹 |
| `Scene3D` | `cfg!(feature = "3d")` | 3D 自旋转 |

`has_animation()` 仅判断 `!anim_children.is_empty()`，供顶层 `has_animation_widgets()` 确定 LoadingTick 是否需要驱动该滚动容器。

#### LoadingTick 每帧推进流程（`tick_loading_widgets`）

源码：`huiyu-gui-core/src/component/widget/widget_trait.rs` 约 L1057–L1271

```
1. 遍历 anim_widget_ids（顶层）：
   ├─ Loading → tick() + mark_dirty(id)
   ├─ SpriteAnimation → tick(now_ms) + 帧切换时 mark_dirty
   ├─ FrameAnimation → tick() + 产出 @triggered Event
   ├─ PropertyAnimation → tick(now_ms) + 把插值写入 target 组件几何 + mark_dirty(target_id)
   ├─ Video → tick() + 新帧时 mark_dirty + 产出 @time/@ended
   ├─ Audio → tick() + 产出 @time/@ended
   └─ Scene3D(3d) → tick() + mark_dirty

2. 遍历顶层 ScrollView 组件：
   ├─ scroll.tick_animations()（内部同逻辑对 anim_children 逐组件推进）
   ├─ scroll.take_pending_events()（FrameAnimation @triggered 冒泡）
   └─ advanced = true → mark_dirty(scroll_id)（让增量渲染重绘该滚动区）

3. 返回 (has_anim, events)：
   ├─ has_anim = true → 调用 render_dirty_window() 触发增量渲染 + present
   └─ events 非空 → dispatch_event() + 再次 render_dirty_window
```

#### ScrollView 内部动画的特殊处理

- **mark_child_dirty**：与顶层不同，ScrollView 内部动画组件变化不直接登记主 `dirty_widgets`，而是记入 `dirty_children`——渲染时只重绘该子组件所在矩形，避免整页重绘。
- **PropertyAnimation**：插值写入 `anim_rects`（组件 id → 覆盖矩形），渲染模板内容时以此矩形替代布局位置绘制，并置 `needs_full_redraw`（动画改变了组件的可见位置，需确保旧位置像素被父背景覆盖）。
- **FrameAnimation**：`@triggered` 事件不能即时派发（在 ScrollView 渲染循环内会递归加锁），故缓存到 `pending_events`，由外层 `take_pending_events()` 在 tick 后统一取出并冒泡。
- **Scene3D（3d feature，自动开启 gpu）**：tick 推进旋转角 + `mark_child_dirty` 触发本帧重绘 → `Scene3D.render` 推入新姿态到全局视口收集器 → `present()` drain 收集器并离屏渲染 + 合成。若 Scene3D 不在 anim_children 中则只画 2D 占位底色、不产生 3D 画面。

#### 光标闪烁

独立于动画组件体系，由 `LoadingTick` 处理内 `registry.tick_cursor_blink()` 单独驱动。只要存在聚焦的输入组件（Input / TextArea / RichEditor）就每帧推进计数器，达到 `cursor_blink_interval`（约 500ms）时切换光标可见性、置 `cursor_changed=true` 触发增量重绘。

#### 摄像头帧驱动

`Camera::tick_paint_all()` 在 `LoadingTick` 处理**最开头**、窗循环**外**调用（多窗共持 `painted_seq`，放入窗循环会重复消耗新帧序号）。命中的曲面已在内部标脏，随动画路径一同渲染上屏。

#### 通知淡出

独立定时器（100ms）：仅在有通知活跃时投递 `UiMessage::NotificationTick`，按帧逐步减小 `opacity`，动画结束后自动关闭定时器。与动画组件共用 `render_dirty_window` 增量渲染路径。

#### 要点

- **想让动画跑就在视图里放对应组件即可**——上表全部动画组件及聚焦输入框光标闪烁共用同一个 33ms 节拍，无需应用侧自建定时器。
- **更高帧率 / 外部逐帧动画**（如 ECG）不要挤占该 30fps 节拍，应走 `update_all_canvases_incremental` + 自建消息投递（见 §6.7）。
- **锁保护跨线程渲染**：窗口对象为 `Arc<Mutex<Window>>`，动画渲染（tokio worker）与系统重绘（winit 主线程）可能在不同线程触碰同一窗口，故锁序固定 window → widget_registry，避免 ABBA 死锁。

> `SpriteAnimation` / `FrameAnimation` / `PropertyAnimation` 三个动画组件的属性、事件与用法详见分文档：[sprite_animation.md](huiyu-gui/documents/zh/sprite_animation.md)、[frame_animation.md](huiyu-gui/documents/zh/frame_animation.md)、[property_animation.md](huiyu-gui/documents/zh/property_animation.md)。注意：`@finished` 不经通用 `EventType` 分发，由动画组件按保存的方法名直接回调；`loop` 到终点会重置续播、不触发 finished。

---

## 9. 典型模式小结

1. **滚动长页面**：`ScrollView` 直接置于 `Window` 下并 `match_parent`，内容全放进去，滚动条统一在边缘。
2. **列表 / 表格数据**：Rust 侧 `Vec<T>` + `#[derive(FieldAccessor)]`，UI 里 `data: {{字段}}`，模板中 `$字段` / `$index`。
3. **选择器 / 单选选项**：`Vec<SelectOption>` + `#[derive(SelectOption)]`（`#[label]` / `#[value]`），`options: {{字段}}`；或内联 `Option` / `Radio` 子节点。
4. **动态改样式**：`@change` 回调里 `set_widget_attr(widget_id, "属性", 值)` 实时改外观（注意几何属性增量重绘残影）。
5. **弹窗 / 通知**：`Dialog` / `Popup` / `Drawer` 默认 `visible: false`，回调里 `show_dialog_by_ui_name` / `show_popup_by_ui_name` / `show_drawer_by_ui_name`（反操作 `hide_*`）；通知用 `Application::notification(...)`。
6. **动画**：属性动画用 `PropertyAnimation`（目标 + 属性 + 起止 + 缓动，`@finished` 组件内直调）；帧驱动用 `FrameAnimation` 的 `@triggered` 每帧回调 + `set_widget_attr` 联动；逐帧图片 / 精灵用 `SpriteAnimation`。示例见 `assets/animation.ui` 与 `huiyu-gui-example/src/view/animation.rs`。
7. **鼠标交互层（拖拽 / 框选 / 手势热区）**：用 `MouseArea` 叠加在 `Canvas` / 内容之上（放进 `BoxLayout` 堆叠），`@mousedown`/`@mousedrag`/`@mouseup` 收 `"x,y"` 局部坐标驱动拖拽，`@wheel` 收 `"x,y,delta"`、`@doubleclick` 复位、`@mouseenter`/`@mouseleave` 高亮。交互态（坐标 / 半径等）写在标了 `#[state]` 的视图字段上（不参与 DSL 绑定、类型不受 `FromStr + Display` 限制，见 §6.12.8），绘制走 Canvas 契约。可运行示例见 `huiyu-gui-example/assets/ui/ac/mouse_area.ui` 与 `huiyu-gui-example/src/view/mouse_area_demo.rs`（详见 [mouse_area.md](huiyu-gui/documents/zh/mouse_area.md)）。

---

## 10. 打包发布

事件循环接缝按平台拆在三个 backend 成员（`huiyu-gui-platform-desktop / -android / -web`），
对外统一由门面 crate `huiyu-gui` 的 **6 个平台 feature**（`windows / linux / mac / web / android / ios`）择一开启，
打包命令也随之按平台分道。以下均以仓库根为工作目录。

#### 门面 feature 总览（`huiyu-gui/Cargo.toml` 的 `[features]`，共 18 个）

最外层门面 crate 只暴露以下 18 个 feature（含 `default`），分四类。**渲染器与能力均为透传**——
真正的 `sys-*` 细粒度能力（filedialog/clipboard/camera-record/usb/hot-reload 等）由 core 定义、经平台
开关转发，**不在门面这 18 个对外 feature 里**（故 `cargo` 层面看不到它们）。

> **采集/播放类重能力默认关**：`camera` / `audio` / `video` 三项不随平台 feature 开启（依赖重：
> nokhwa / rodio+cpal / rusty_h264+vp9+jpeg），纯界面应用不必一并拖入。要摄像头预览、麦克风、
> 音视频播放时显式叠加对应开关；本仓 `huiyu-gui-example` 与 `huiyu-gui-designer` 均已显式开启，
> 演示页行为与改造前一致。三者关闭时组件仍存在（DSL 照常解析、布局照常参与），只是退化为占位
> ——`Camera::supported()` 只取决于平台能力槽、`Audio` 静音、`Video` 显示「解码未启用」文案。

| 分类 | feature | 引入内容 / 效果 | 默认 |
|------|---------|----------------|------|
| **平台开关** | `windows` / `linux` / `mac` | 各自 = `tiny-skia` + 一组 `sys-*`（filedialog/clipboard/network/usb）+ `hot-reload` + `platform-desktop`（不含 camera/audio/video） | `default` 含这三个 |
| | `web` | `platform-web` + `wasm-bindgen` + `render-wgpu`（GPU 直出）+ `platform-web/wgpu`；叠加 `tiny-skia` 即软渲回退 | 否 |
| | `android` | `tiny-skia` + `sys-network` + `platform-android` + `android-activity` | 否 |
| | `ios` | `tiny-skia` + `sys-network` + `platform-ios` | 否 |
| **渲染器**（互斥） | `tiny-skia` | CPU 软渲底座（core `tiny-skia` + 重导出 render-tiny-skia，并 `?/soft` 转发 platform-web）；桌面三端默认引入 | 经平台档引入 |
| | `wgpu` | GPU 直出全家桶（core `render-wgpu`），与 `tiny-skia` 互斥；桌面 opt-in、Web 默认已走此路 | 否 |
| | `vello-cpu` | vello_cpu 纯 CPU 软渲（第三后端，core `render-vello-cpu`）；与 tiny-skia 同开时优先它 | 否 |
| **可选能力** | `camera` | 摄像头采集（core `camera`：桌面 nokhwa 采集线程 + 录像落盘）；Android 需再叠 `android-camera` | 否 |
| | `audio` | 音频播放（rodio）+ 采集（cpal）后端（core `audio`，四端适用） | 否 |
| | `video` | 视频解码与播放引擎（core `video`：H.264/VP9/MJPEG 解码 + 解封装 + 播放线程） | 否 |
| | `android-camera` | Android NDK Camera2 采集后端（另需 `camera`）；部分 ROM 缺 libcamera2ndk.so 会**启动即闪退**，故默认关 | 否 |
| | `3d` | Scene3D 组件；开启即自动连带 `render-wgpu`（3D 合成在 GpuPresent 内完成） | 否 |
| | `webview` | `Html` 系统 WebView 真嵌；`?` 按需转发已启用平台 backend 的 `sys-webview`（桌面/iOS/Android） | 否 |
| | `preview` | 文档预览（`Preview` 组件：把 `pdf`/`word`/`excel`/`markdown` 渲染成真实页面位图，与 Image/Video 同源软件渲染）；下辖子开关 `preview-pdf`（zpdf）/ `preview-office`（docboss+betteroffice-xlsx）/ `preview-markdown`（pulldown-cmark）；重型排版/字体依赖仅桌面引入，Web/Android/iOS 或未开时退化为占位 | 否 |
| | `hy-par-raster` | 行带并行光栅（透传 core 同名 feature）；运行时仍可用 `HYGUI_PAR_RASTER=0` 对照 | 否 |
| **默认** | `default` | `= ["windows", "linux", "mac"]`（桌面平台底座；camera/audio/video 需显式开） | — |

> 使用方式见本节末 [§10.5 库发布](#105-库发布cratesio)：桌面直接用 `default`，其余平台
> `default-features = false` + 对应平台 feature；需要摄像头/音视频/GPU/3D/webview/并行光栅时额外叠加对应开关。

### 10.0 通用前置

| 项 | 说明 |
|------|------|
| Rust 工具链 | edition 2024 → 需 **Rust ≥ 1.85** |
| release 编译档 | 工作区根已配好 `opt-level=3` + `lto="fat"` + `codegen-units=1` + `panic="unwind"` + `strip=false`（**速度优先、保留符号以便回溯/profiling**），无需额外配置；另有体积/编译速度权衡用的 `release-fast`（thin LTO + `codegen-units=16`，经 `--fast` 选用，见 §10.0.1） |
| dev 性能档 | `[profile.dev]` 已开 `opt-level=2`，日常 `cargo run` 即可演示，无需 release 编译 |
| UI 资源 | `#[view]` 宏在**编译期**把 `.ui`（含 `Include` 展开）烤入二进制；图片等小资源由 `build.rs` 扫**应用 crate 内 `assets/`**（资源随 crate 归档，如 `huiyu-gui-example/assets/{image,fonts,video}`；桌面运行期由 `FsAssetProvider` 回退到各成员 crate 的 `assets/` 解析，引用串仍写 `assets/...`）经 `include_bytes!` 内嵌（Android 连字体一起内嵌），**无文件系统也能跑**；**Web 的字体不内嵌**（近 19MB 会把 wasm 顶到 26.7MB），改由打包工具随产物分发 + 宿主页 `init()` 前预取（见 §10.2）；**iOS 两个分支都不命中**（`build.rs` 只认 wasm32/android），见图资源缺口 §10.4 |
| 资源收录自检 | `build.rs` 生成 `hygui_assets.rs` 后以 `cargo::warning=` 打印：`[hygui] android: embedded 54 asset(s), 20.2 MB total (fonts included)` + 逐文件「内嵌键 + 体积」（超 40 个只列前 40，`cargo build -vv` 看全量，stdout 侧带绝对路径）+ 被跳过文件的**原因**（`.ui` 由 `#[view]` 烤入 / 白名单外如视频 / Web 字体走分发）；`assets/` 缺失或一个可内嵌文件都没有同样报警——资源漏收在构建期就能看见，不必等运行期 `asset not found` |
| 发布前自检 | `cargo check --workspace`；web：`cargo check -p huiyu-gui-platform-web --target wasm32-unknown-unknown`；android：`cargo check -p huiyu-gui-platform-android --target aarch64-linux-android`；iOS：`cargo check -p huiyu-gui-platform-ios --target aarch64-apple-ios`（均需 EXIT=0） |

#### 首次环境前置安装清单（按平台）

统一打包入口（§10.0.1）只负责**自动发现**工具链，机器上根本没装时帮不上忙。首次搭建构建环境请按本表先把前置装齐（以 Windows 主机示例，Linux/macOS 同理）：

| 平台 | 需先安装（一次性） | 要点 |
|------|------|------|
| 桌面 win/linux/mac | 无额外（Rust 工具链即可） | GUI 依赖主机系统库，跨系统构建自动拦截 |
| web | `rustup target add wasm32-unknown-unknown`；`cargo install wasm-pack --locked` | wasm-pack 自带 binaryen（wasm-opt 后段） |
| android | ① `rustup target add aarch64-linux-android`；② Android SDK（Android Studio 或 cmdline-tools 均可），再用 `sdkmanager` 装 `platform-tools`、`platforms;android-34`、`build-tools;34.0.0` 与 **`ndk;27.2.12479018`（r27 系，实测可用）**；③ JDK 17+（Temurin / Microsoft OpenJDK 17 等） | **NDK 必须落在 `<sdk>\ndk\<版本>` 下**（sdkmanager 默认即此布局），装到别处脚本发现不到（`ANDROID_NDK_HOME` 可显式指路）；Gradle 8.7 **无需安装**（工具内嵌 wrapper 钉定版本首跑联网拉取）；也无需 NDK clang 挂 PATH（链接走 rustup 自带 rust-lld，配置见仓根 `.cargo/config.toml`；**含 C/汇编的依赖**如 ring/openssl/zstd 由脚本自动导出 `CC/CXX/AR/RANLIB_aarch64[-_]linux[-_]android` 指向 NDK 的 `<triple><api>-clang`，并把 `ANDROID_NDK_HOME` 补进子进程，无需你自己写包装脚本） |
| ios | Mac 主机 + Xcode | Windows/Linux 主机不能出包，两阶段流程见 §10.4 |

**Android 还要二选一**（脚本靠它定位 SDK 根，两者都没有必报 `NDK not found`）：

- 设**用户级环境变量** `ANDROID_HOME=<SDK 根>`（设后需重开终端/IDE 才生效），或
- 壳工程 `target/android/<crate>/local.properties` 已写有 `sdk.dir`（脚手架在**生壳时**按 `ANDROID_HOME`
  自动写入——即先设变量再打包才会生成；不想设变量的话手写 `sdk.dir=<SDK 根>` 进该文件即可）。

`JAVA_HOME` 停在 Java 8 不用清空：脚本逐个候选探测主版本、取第一个 ≥17 覆盖（候选含 Android Studio /
JetBrains 自带 JBR、厂商 JDK 目录等，见 §10.0.2），实测全局 `JAVA_HOME=D:\soft\java8` 也能自动改用发现的 JDK 17；
本机一个 ≥17 都没有时**环境预检直接报错退出**（不会拖到 gradle 里报“变体与 Java 8 不兼容”），此时用
`HYGUI_JAVA_HOME=<JDK17 目录>` 显式指定。

**出错自查三步**（均为实测踩坑）：

1. `NDK not found` → SDK 根没找到（上面的二选一都不满足），或 `<sdk>\ndk\` 目录为空——用
   `sdkmanager --install "ndk;27.2.12479018"` 装上即可；
2. 报 `rfd … trait bound … is not satisfied`（且被打包 crate 显示为 `huiyu-gui`）→ **crate 名没带对**：本仓仓根名
   恰为门面 crate，缺省取目录名会误打包门面（其桌面 default features 拉入 `rfd`，Android 目标无后端直接编译失败）。
   用仓内别名 `cargo hygui-android`（已附带 `huiyu-gui-example` 位置参数）或显式 `cargo hygui android huiyu-gui-example`；
3. 改了 `huiyu-gui-build/assets/` 模板或脚本后行为没变 → PATH 上的 `cargo-hygui.exe` 是旧安装（模板以
   `include_str!` 烘焙进二进制，**改仓内模板 ≠ 改已安装二进制**），`cargo install --path huiyu-gui-build --force`
   重装，或改用仓内 `cargo hygui-*` 别名（`cargo run` 现重编、即时生效）；同族隐患：**遗留壳目录
   `<crate>\android\` 优先沿用、永不覆盖**，残留的旧壳会劫持新模板（缺新增的 `HuiyuIme.java` 等、dex 与 .so
   版本漂移可致选图回投等桥接静默失效），删掉它让工具按新模板重新生成到 `target/android/<crate>/`。

### 10.0.1 统一打包入口 huiyu-gui-build（推荐）

workspace 成员 [`huiyu-gui-build/`](huiyu-gui-build/src/main.rs)（零外部依赖的编排 CLI）+ 仓根
`.cargo/config.toml` 别名，把下述五平台流程收拢为一条命令。Android 的编排脚本与一份最小 Gradle 壳
工程模板以 `include_str!` 内嵌、Gradle Wrapper（含二进制 `gradle-wrapper.jar`）以 `include_bytes!`
**字节级内嵌进本二进制**（源文件在 `huiyu-gui-build/assets/`），故 `cargo install`
到别处也能独立运行（不再依赖仓内 scripts/ 文件、也不再需要本机安装 gradle）；各平台链路的细节事实源见 §10.1–10.3，工具只做编排、探测与拦截提示：

```text
cargo hygui <动作> [平台] [crate] [选项]

动作：build（缺省，打包产物）· run（打包后直接跑）· debug（debug 档 + 跑 + 拉日志）
平台：desktop|host|native（= 本机，动作后不写平台时的缺省）· windows|win · linux · mac|macos|darwin · web|wasm · android · ios · all · init
crate：被打包的 Cargo package 名（可选；缺省取项目根清单的 `[package] name`，虚拟 workspace 根则取目录名，见下方要点）
选项：--release（缺省档）· --fast（release-fast：thin LTO 提速编译）· --debug · --device <serial>（run/debug android）· --port <n> / --no-open（run/debug web）· --aab（仅 build android）· --orientation <值> / --permissions <p>（仅 android）· --features <list>（三端透传）· --no-default-features · --cargo "<args>" / -- <cargo 参数…>（底层 cargo 透传）· -h/--help
```

**旧写法照旧有效**：`cargo hygui android`（平台在前、无动作）等价 `cargo hygui build android`，故既有文档、CI 与
各 `hygui-*` 别名无需改写。动作与平台先后顺序不限（`cargo hygui android run` 与 `cargo hygui run android` 等价）。

**快捷别名**（`.cargo/config.toml` 已入库，参数可继续追加，如 `cargo hygui-android --aab`）：
因本仓根目录名为 `huiyu-gui`（门面 crate）、而真正的示例 crate 为 `huiyu-gui-example`，
所以各快捷别名已显式附带 `huiyu-gui-example` 位置参数，保证仓内开箱即用：

| 别名 | 等价于 | 说明 |
|------|--------|------|
| `cargo hygui <动作> [平台] [crate]` | 已安装的 `cargo-hygui` 外部子命令（仓内/仓外一致，需先 `cargo install` 一次；改源码即时生效则用下方 `hygui-*` 快捷别名） | 通用入口（crate 缺省取项目根清单包名 / 目录名） |
| `cargo hygui-win` / `hygui-linux` / `hygui-mac` | `… -- windows/linux/mac huiyu-gui-example` | 桌面档（需对应主机） |
| `cargo hygui-web` | `… -- web huiyu-gui-example` | wasm 出包 |
| `cargo hygui-android` | `… -- android huiyu-gui-example` | APK/AAB |
| `cargo hygui-init` | `… -- init huiyu-gui-example` | 只补齐工具托管生成物（build.rs / app.manifest / android 壳工程 / 签名配置），不打包 |
| `cargo hygui-all` | `… -- all huiyu-gui-example` | 本机桌面 + web + android，失败不中断、末尾汇总 |
| `cargo hygui-run` / `hygui-debug` | `… -- run/debug huiyu-gui-example` | 本机桌面运行 / 调试档运行（带回溯与日志） |
| `cargo hygui-run-web` | `… -- run web huiyu-gui-example` | 出 web 产物后起内置静态服务器（缺省 127.0.0.1:8080） |
| `cargo hygui-run-android` / `hygui-debug-android` | `… -- run/debug android huiyu-gui-example` | adb 安装并启动（debug 再拉 logcat） |

**各档实际执行的底层命令与产物**：

| 平台档 | 工具实际链路 | 产物位置（release；--debug 时 `release`→`debug`） |
|--------|-------------|------|
| windows / linux / mac | `cargo build -p huiyu-gui-example --bin huiyu-gui-example --release [--features <list>] [<cargo 透传参数>]`，先按主机 OS 拦截 | `target/release/huiyu-gui-example(.exe)` |
| web | 探测 `wasm-pack` → 用内嵌模板生成宿主页到 target/web/<crate>/ → **外置字体拷入产物并写清单 `assets/hygui-assets.json`** → `wasm-pack build huiyu-gui-example --target web --out-dir target/web/huiyu-gui-example/assets/js`（--debug 加 `--dev`；`--features <list>` 与 `--cargo`/`--` 参数作 wasm-pack 的 extra options 转给 `cargo build`）→ **写出播放器库到 `assets/js/vendor/`**（hls.js / mpegts.js / 适配层） | `target/web/huiyu-gui-example/`（`index.html` + `assets/js/`：glue.js+`.wasm`；+ `assets/js/vendor/`：视频流播放器库；+ `assets/hygui-assets.json` 与 `assets/fonts/`），serve 根即此目录（不污染源码 crate） |
| android | 内嵌 `build_android.ps1` 落临时文件后 `powershell -File … -RepoRoot <仓根> -Crate <crate> [-Release][-Fast][-Aab][-Orientation <方向>][-Features <列表>][-NoDefaultFeatures][-ExtraCargoArgs "<args>"]`（壳工程缺失时先用内嵌模板脚手架生成到 **`target/android/<crate>/`**（与 web/iOS 同处 target，不污染源码 crate；遗留的 `<crate>/android/` 若存在则**原样优先沿用**、不迁移不覆盖；NativeActivity 子类 + SAF 回投 Activity，example 也用同一模板、不再入库）；**自动注入内嵌 Gradle Wrapper** 后走 `gradlew.bat`（钉定 gradle 8.7）而非本机 gradle；自动发现 NDK/JDK → 交叉编译 → jniLibs → gradle） | `target/android/huiyu-gui-example/app/build/outputs/`（apk / bundle） |

示例矩阵：

```bash
cargo hygui windows                # 本机 exe（Windows 主机）
cargo hygui mac                    # 在 Windows 上执行会被拦截并提示改到对应主机/CI（退出码 1）
cargo hygui web                    # wasm-pack → target/web/<crate>/（本仓默认 crate 取仓根名 huiyu-gui，故常需显式传 huiyu-gui-example 或用 hygui-web 别名）
cargo hygui web --debug            # wasm-pack --dev（调试档，未经 -z/lto 体积优化）
cargo hygui android                # release APK（缺 keystore.properties 时自动生成开发用签名身份并签名；本仓示例目标用 cargo hygui-android 别名或显式传 huiyu-gui-example）
cargo hygui android --debug        # debug APK（自动签名，可直接 adb install）
cargo hygui android --aab          # release AAB（Play 上架格式）
cargo hygui android --orientation landscape   # 锁定横屏（壳 Activity 的 screenOrientation，经清单占位符注入）
cargo hygui android --permissions camera,microphone   # 仅声明摄像头+麦克风权限（不声明网络）
cargo hygui windows --features wgpu    # 编译期 feature（桌面/web/android 同一写法，逗号分隔、可重复书写）
cargo hygui build --cargo "-j 4 --offline"   # 并行度/离线模式等任意 cargo 构建参数透传
cargo hygui android -- --timings      # `--` 之后原样透传（这里出编译耗时报告）
cargo hygui all                    # 一次出本机三档，失败项末尾汇总后非零退出
cargo hygui run                    # 本机桌面（release 档）直接跑
cargo hygui debug                  # 本机桌面 debug 档 + RUST_BACKTRACE/RUST_LOG
cargo hygui run web --port 8081    # 出包后起内置静态服务器（换端口）
cargo hygui run android            # 打包 → adb 安装 → 启动
cargo hygui debug android --device emulator-5554   # 指定模拟器 + 持续拉 logcat
```

**运行 / 调试（`run` / `debug` 动作）**：两者是**单平台动作**（不进多平台 steps），构建完全复用上表的
`build_*` 链路（产物与打包档同源，不存在「另一个简化的 run 构建」），只把最后一步换成「跑起来」。缺省档位与
`build` 一致（release），`--debug` 切调试档；`debug` 动作固定 debug 档并带调试信息（桌面注入 `RUST_BACKTRACE=1`、
未设 `RUST_LOG` 时给 `debug`，两者都已显式设置则以用户为准；android 启动后持续拉 `adb logcat`）：

| 动作 × 平台 | 工具实际链路 |
|-------------|-------------|
| `run` / `debug`（desktop） | `cargo run -p <crate> --bin <crate> [--release｜--profile release-fast]`（macOS 先组 `.app` bundle 再 `open`，避开 WindowServer 不合成裸二进制窗口的老坑）；退出窗口即结束 |
| `run web` / `debug web` | 先走 web 档出包，再用**内置零依赖静态服务器**把 `target/web/<crate>/` 供出来：`127.0.0.1:8080`（`--port` 改）、自动开浏览器（`--no-open` 关）、`.wasm` 给 `application/wasm`、`Cache-Control: no-store`（改码即生效，不吃旧 wasm 缓存）、有 `.br`/`.gz` 旁挂时直传压好的字节；Ctrl+C 停止 |
| `run android` / `debug android` | 打包 APK → `adb install -r` → `am start -W -n <appId>/com.huiyu.gui.example.HuiyuActivity`；设备自动选（第一台 `device` 态，多台用 `--device <serial>`），无设备 / 未授权 / 装不上（签名冲突、USB 安装被禁、空间不足）都给可执行的下一步；`debug` 再按 pid 过滤拉 logcat |

不是所有组合都成立，参数阶段就会拦住并提示：`run/debug` 不支持 `all`（无法定义跑哪一个）、`ios`（需 Mac + Xcode）
与 `init`；`--aab` 只属 build（AAB 不能直装）；`--device` 仅 android、`--port`/`--no-open` 仅 web；
`debug` 动作与 `--release`/`--fast` 互斥（自相矛盾，报错而不静默忽略）。android 的 run/debug 依赖 `adb`
（自动探测 SDK 下的 `platform-tools`，也可挂进 PATH 或设 `HUIYU_ANDROID_SDK`），web 的内置服务器只绑回环地址、
不外暴。

要点：

- **前置依赖**：web 档需 `cargo install wasm-pack --locked`；android 档在**已按 §10.0 前置清单装好 SDK/NDK/JDK** 的前提下，
  无需再手动设环境变量（仅需 `ANDROID_HOME` 或壳内 `local.properties` 二者之一供定位 SDK）、也无需本机安装 gradle——
  工具打包前会把内嵌的 Gradle Wrapper（钉定 8.7）注入壳工程目录 `target/android/<crate>/`，脚本据此走 `gradlew.bat`/`./gradlew`
  （首次运行联网拉取钉定的发行包到 `~/.gradle/wrapper/dists`，之后复用缓存；`distributionUrl` 已指向国内腾讯
  镜像以适配大陆网络，海外主机可改回 `services.gradle.org`）；NDK / JDK 靠自动发现：「壳工程 `local.properties` 的
  `sdk.dir` → 缺失时回退 `ANDROID_HOME` / `ANDROID_SDK_ROOT`」**总是先定位 SDK**（不再受 NDK 是否显式指定影响），
  再由 `<sdk>/ndk/<最新版本>` 定位 NDK（`ANDROID_NDK_HOME` / `-NdkHome` 可显式覆盖）、SDK 同级目录找 `jdk`/`gradle`；
  **JDK 是版本感知选取**——候选（`HYGUI_JAVA_HOME` 显式指定 → `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio /
  JetBrains 自带 JBR → `Program Files` 下厂商 JDK 目录 → PATH 上形如 `<JAVA_HOME>\bin` 的条目）逐个探测主版本，
  取第一个 ≥17 者写入 `JAVA_HOME`，故**全局 `JAVA_HOME` 停在 JDK 8 也会被自动改用发现的 JDK 17**（AGP 8.5.2 要
  JDK 17+，老值会让 gradle 在依赖解析阶段报晦涩的“变体与 Java 8 不兼容”），一个 ≥17 都没有时**环境预检直接
  失败退出**并列出探测到的候选；发现的 NDK 版本会以 `-PndkVersion=<ver>` 传给 gradle，脚手架模板据此设置 AGP `ndkVersion` 完成
  `.so` strip（硬编码 `ndkVersion` 的定制壳如 example 会忽略该属性，行为不变）；
- **环境预检**（android 档）：`build_android.ps1` 在拉起第一个 cargo/gradle 进程前，先打印一段
  `--- environment preflight ---` 报告：`cargo --version`、rustup 为 `aarch64-linux-android` 预置的 std 目录、SDK 根、
  NDK 路径 + `Pkg.Revision` + host tag、链接用的 stub API 级别与壳工程 `minSdk`（交叉核对）、cc-rs 用的 clang 包装器、
  `JAVA_HOME` 路径 + 完整版本、gradle 启动器（wrapper 版本 + 发行包是否已缓存）。缺关键项时**直接退出码 1**并给出
  `fix:` 行（cargo 不在 PATH、`rustup target add` 未装、找不到 ≥17 的 JDK、gradle 启动器或 NDK 的 clang / llvm-ar /
  llvm-ranlib 缺失、NDK 半装），不再让这些缺口拖到 gradle 深处才炸成一段看不懂的日志；报告总在失败前打印，
  便于对照“检测到了什么 / 缺了什么”；
- **编译提速档 `--fast`**：release 默认档为速度优先（`opt-level=3` + fat LTO + `codegen-units=1`），日常联调/真机验证可用
  `--fast` 切到 `release-fast`（thin LTO + codegen-units=16），全量首编快约 40–60%，代价产物体积 +10–20%；
  对桌面与 android 生效（web 走 wasm-pack 自身档位、不传该 profile，故 web 始终吃满 release 档的 fat LTO），
  正式发版仍用不带 `--fast` 的默认 release；
- **屏幕方向 `--orientation`**（仅 android）：把 `android:screenOrientation` 交给打包参数决定——工具以
  `-PscreenOrientation=<值>` 传给 gradle，壳工程 `app/build.gradle` 把它映射成清单占位符
  `${screenOrientation}`，`AndroidManifest.xml` 的 `<activity>` 引用该占位符。不传 = 模板里的
  `unspecified`（随系统/自动旋转，与既有行为一致）；`landscape`/`portrait` 锁死方向，`sensor`/
  `fullSensor` 允许双向旋转，`locked` 锁当前方向；取值按清单枚举做白名单校验（拼错直接报参数错误、
  退出码 2，不会拖到 gradle 清单合并阶段才炸）。该属性**要求壳工程已接入占位符**：内嵌模板已带，
  老壳（本轮之前生成、或人为定制过的）需按 §10.3 自补；工具检测到缺占位符会打印警告，不静默失效；
- **清单权限 `--permissions`**（仅 android）：壳工程清单的权限声明交给打包参数决定——工具重写
  `AndroidManifest.xml` 中 `hygui:permissions:begin` 与 `hygui:permissions:end` 两行标记之间的
  `<uses-permission>` / `<uses-feature>` 块（标记之外的清单内容原样保留）。取值为逗号分隔的
  `network`（INTERNET）/ `camera`（CAMERA + feature required=false）/ `microphone`（RECORD_AUDIO +
  feature required=false），另收 `all` 与 `none`，别名 `internet`/`cam`/`mic`；拼错直接报参数错误。
  **不传 = 不动清单**（沿用壳工程既有声明，模板默认三组全开），故既有流程零变化；老壳工程没有标记行时
  工具只告警不改文件（同 `--orientation` 的占位符策略）。注意：它只管**声明**，CAMERA / RECORD_AUDIO
  的运行期授权框仍由应用调用（见 `documents/zh/permissions.md`）；
- **编译期 feature `--features` / `--no-default-features`**（三端通用）：取逗号分隔的 feature 名，可重复书写
  （`--features a,b` 与 `--features a --features b` 等价，重复项去重保序，纯空白取值报参数错误）；
  `--no-default-features` 关掉 crate 默认 feature，只留显式列出的。三端落地同源：桌面拼到
  `cargo build -p <crate> --bin <crate>`、android 经 `build_android.ps1 -Features <列表> -NoDefaultFeatures`
  拼到 `cargo build -p <crate> --lib --target aarch64-linux-android`、web 作为 wasm-pack 的
  `[EXTRA_OPTIONS]` 转给 `cargo build`（wasm-pack 0.13 自身无 `--features` 旗标，故追加在命令行末尾）。
  不传 = 完全沿用 crate 的默认 feature（既有行为零变化）；`all` 时同一组 feature 同时作用于三端，
  feature 只对单端有效时需自行取舍；启动日志会回显一行 `编译特性: …` 便于核对是否真生效；
- **cargo 参数透传 `--cargo "<args>"` / `--`**（build / run / debug 均可用）：把底层 cargo 的构建参数原样
  交给它。三种写法可混用且可重复：`--cargo "-j 4 --offline"`（按空白切分）、`--` 之后的全部参数（不再解析，
  任意旗标都行）、以及直接书写常见旗标（`-j/--jobs N`、`-j8`、`-v/-vv`、`-q`、`--offline`、`--locked`、
  `--frozen`、`--timings`、`--keep-going`、`--all-features`、`--config K=V`、`--color WHEN`、
  `--message-format F`、`-Z FLAG`；其余 `--xxx`/`--xxx=yyy` 一律原样透传，拼错由 cargo 报错）。落地位置：
  桌面与 `run` 拼到 `cargo build|run` 末尾、android 经 `-ExtraCargoArgs` 拼到脚本内 `cargo build` 末尾、
  web 作为 wasm-pack 的 extra options 转给 `cargo build`；启动日志回显一行 `cargo 透传: …` 供核对。
  **由工具决定的参数不能透传**：`--target` / `--profile` / `--target-dir` / `--manifest-path` / `-p` /
  `--bin` / `--lib`（含 `=` 写法及 `--cargo`/`--` 里的同款），解析期即报错（退出码 2）并给出替代写法——
  目标三元组、档位、产物目录与构建目标是各平台链路的前提，放开就错位。含空格的取值请用等号写法
  （`--config net.retry=3`）；iOS 链路由 `scripts/ios/` 自驱 cargo，透传参数不生效（会打印提示）；
- **产物清单**：每个平台成功后自动打印产物路径 + 体积 + 修改时间（相对仓根），便于快速定位 exe / pkg / APK；
- **资源收录自检**（web/android）：被打包 crate 的 `build.rs` 在生成内嵌资源表后，用 `cargo::warning=` 打印
  `[hygui] android: embedded 54 asset(s), 20.2 MB total (fonts included)` 与逐文件「键 + 体积」（超 40 个只列
  前 40，`cargo build -vv` 看全量），被跳过的文件连原因一起列出（`.ui` 由 `#[view]` 宏烤入 / 白名单外如视频 /
  Web 字体走分发）；`assets/` 缺失或一个可内嵌文件都没有时同样报警。故「图片/字体到底有没有被收录」在构建期
  就能确认，不再拖到运行期报 `asset not found`；该自检只在**工具生成的那份 `build.rs`** 里（已定制的老副本
  需自行同步模板，事实源 `huiyu-gui-build/assets/rust-template/build.rs`）；
- **自带打包文件（工具托管生成物）**：编排脚本、Gradle 壳工程模板（含 SAF 回投 Activity）、编译期输入模板
  （`build.rs` + `app.manifest`，Windows 产物的 PerMonitorV2 DPI 声明）与 Gradle Wrapper 均内嵌于
  `huiyu-gui-build`（`assets/{build_android.ps1,android-template/,rust-template/,android-wrapper/,web-template/}`）。
  因此**被打包 crate 只需保留 `Cargo.toml` + `src/`**：`cargo hygui <platform>` 开始前会自动补齐缺失的
  `build.rs`/`app.manifest`，缺壳工程时在 **`target/android/<crate>/`** 生成壳工程并注入 wrapper（遗留的
  `<crate>/android/` 只要存在就优先沿用，便于保住已定制壳）；**已存在的副本一律视为定制、不覆盖**
  （改了就不再跟随模板升级）。只用 `cargo run`/IDE 开发时，跑一次 `cargo hygui init`（仓内亦可 `cargo hygui-init`）
  把这些文件生成出来；壳工程现在落在 `target/android/<crate>/`，而仓根 `.gitignore` 已整体忽略 `target`，
  故壳工程（含 `local.properties` / `keystore.properties`）天然不入库；遗留位置的 `<crate>/android/` 与
  `build.rs`/`app.manifest` 仍属未跟踪的生成物，若不想被 `git add -A` 误提交需自行加忽略规则；
  release 签名身份同样托管：壳目录的 `keystore.properties` 缺失时工具会用 keytool 生成一把**开发/测试用**密钥，
  密钥与口令**持久化在仓库外**的 `~/.huiyu-android/`（`HYGUI_KEYSTORE_DIR` 可改址，`--no-sign` 可关），
  那个 properties 只是指针对象——删掉它不会换签名身份（已实测证书指纹不变）；
  壳工程应用包名（namespace / applicationId）可由 crate `Cargo.toml` 的 `[package.metadata.hygui] android-package`
  指定（缺省 `com.huiyu.<crate 下划线名>`；example 借此保持既有的 `com.huiyu.gui.example`）；
  仅重工具链（NDK/JDK）与 gradle 发行包本身无法内嵌——前者靠自动发现、后者由 wrapper 钉定版本联网拉取；
- **退出码**：`0` 成功 / `1` 打包失败（含平台步骤失败）/ `2` 参数错误（自动附 usage）；
- `cargo hygui all` 在非 Windows 主机用 `pwsh`（PowerShell 7+）调脚本；
- iOS 不在工具的平台档里（链接/签名必须 Xcode），打包走 `scripts/ios/` 两段式流水线，见 §10.4；
- 本工具为仓内开发/发布辅助（`publish = false`），不参与库发布与依赖树。
- **被打包 crate（位置参数）**：工具内无硬编码包名。位置参数 `[crate]` 指定被打包
  的 Cargo package 名（驱动 `cargo build -p`/`--bin`、`wasm-pack build`、android 的 `-Crate` 与 `.so` 名）；
  缺省取项目根清单的 `[package] name`（**独立 crate** 直接读清单），虚拟 workspace 根没有 `[package]`
  时退回根目录名（「目录名即 crate 名」的普通约定）。位置参数与清单包名只差 `-`/`_`（如目录名 `my-app`、
  包名 `my_app`）时按清单修正——`cargo build -p` 不认形变名。本仓仓根名为 `huiyu-gui`
  而示例 crate 为 `huiyu-gui-example`，故走快捷别名（已附带该位置参数）或显式传入；
- **项目根定位（运行期）**：工具不烙死编译时绝对路径，按 `HYGUI_ROOT` 环境变量 → 从当前工作目录
  逐级上溯 → 编译期 `CARGO_MANIFEST_DIR` 父级兜底三级解析。上溯命中规则覆盖三种工程布局：
  **workspace**（命中其下有 `<crate>/Cargo.toml` 的目录，在成员子目录里跑也照样上溯到工作区根）、
  **独立 crate / 非 workspace**（清单就在根上且包名匹配，或该 crate 自己声明了 `[workspace]` 脱离上层工作区）、
  **容器目录**（如 `~/code/` 下只放着 `my_app/`，会下沉到 crate 目录，使 `target/` 与 cargo 落点一致）。
  因此在工程内任意子目录执行 `cargo hygui` 均可；`cargo install` 到别处后，在工程目录内直接跑、
  或设 `HYGUI_ROOT=<项目根>` 即可定位被打包工程（Android 脚本与壳工程模板已内嵌，无需随带仓内文件）。

#### 10.0.2 复用到其他工作区 / 工程（独立二进制）

huiyu-gui-build（bin 名 `cargo-hygui`）自包含（Android 脚本、壳工程模板、编译期输入模板（build.rs / app.manifest）、Gradle Wrapper、Web 宿主页与播放器库均 `include_bytes!`/`include_str!` 编入），可单独安装后驱动**任意同构的 huiyu-gui 应用工程**。被打包 crate 只需 `Cargo.toml` + `src/`，其余由工具生成。

**安装**（本 crate `publish = false`，未上 crates.io，故**不能** `cargo install huiyu-gui-build`，只能从路径或 git）：

```bash
cargo install --path <仓根>/huiyu-gui-build          # 本机已有源码
cargo install --git https://gitee.com/nihility123/huiyu-gui.git huiyu-gui-build  # 从 git（可加 --branch）
```

安装产出唯一 bin **`cargo-hygui`**（按 cargo 外部子命令约定 `cargo-<name>` 命名，所以 `cargo hygui …` 在**任意目录**都能命中，无需别名；package 仍叫 `huiyu-gui-build`，`autobins=false` 不再生成额外同包名 bin）。默认装到 `~/.cargo/bin`（确保在 PATH）：

| 方式 | 前提与行为 |
| --- | --- |
| `cargo hygui <动作> [平台] [crate]`（**任意目录，含本仓**） | 命中 PATH 上的 `cargo-hygui.exe` 外部子命令（需先 `cargo install` 一次；改源码后需重装才生效） |
| `cargo hygui-win` / `-web` / `-android` / `-all` / `-run` / `-run-android` / `-debug` …（**仅本仓**） | 快捷别名 `= cargo run -p huiyu-gui-build --bin cargo-hygui -- <动作> [<平台>] huiyu-gui-example`，免安装、改源码即时生效 |

> ⚠ 本仓**故意不再定义 `hygui` 别名**：若同时存在 `hygui` 别名与已安装的 `cargo-hygui`，cargo 会报「别名遮蔽外部子命令」（将来变硬错误，rust-lang/cargo#10049）。仓内统一靠子命令，仓外也一样。cargo 外部子命令会把子命令名 `hygui` 作为首参传入，工具内部已自动吞掉。
>
> ⚠ **旧安装会静默按旧逻辑出包**（退出码 0、看不出异常），改 `huiyu-gui-build` 源码后务必
> `cargo install --path huiyu-gui-build --force` 重装，或改用仓内别名。实证：Web 字体外置那轮之后，
> 未重装的 `cargo hygui web` 不拷 `assets/fonts/`、不写 `assets/hygui-assets.json`、仍生成旧 `index.html`
> （无预取逻辑），而 wasm 里已不含字体 → 这组合会让页面直接缺字；用 `Get-Command cargo-hygui` 看
> `LastWriteTime` 即可判断 PATH 上那份是不是旧的。

**项目根定位**（三级解析，决定去哪找 crate 清单与写产物）：

1. **`HYGUI_ROOT=<项目根>`**（最可靠，可在任意目录跑）；
2. 从**当前工作目录逐级上溯**，三种布局都认：
   - **workspace**：命中其下有 `<crate>/Cargo.toml` 的目录（在成员子目录里执行也会上溯到工作区根）；
   - **独立 crate（非 workspace）**：清单就在根上、`[package] name` 与 `[crate]` 匹配，或该 crate 自己声明了 `[workspace]`（cargo 的 opt-out）；
   - **容器目录**：如 `~/code/` 下只放着 `my_app/`，会下沉到 crate 目录，`target/` 与 cargo 落点一致；
3. 编译期 `CARGO_MANIFEST_DIR` 父级兜底——仅当在源码仓内当场 `cargo run`/`cargo install --path` 时有意义；对「A 机安装、B 机使用」通常指向构建机路径、不可靠，故**外部使用请依赖 1 或 2**。

**对各平台工具链的要求**（工具只负责编排、不改依赖；产物命名遵本项目约定，不满足会报错）：

| 平台 | 需装什么（宿主机器） | 对目标 crate 的结构要求 |
| --- | --- | --- |
| 桌面 win/linux/mac | 仅需 `rustup` 对应 target（linux `x86_64-unknown-linux-musl`，win/mac 默认可省）；GUI 依赖主机系统库，跨系统自动拦截 | crate 提供与**包同名**的 `--bin`（`cargo build -p <pkg> --bin <pkg>`，workspace 成员与独立 crate 均适用）；`build.rs` + `app.manifest`（DPI 清单）缺失时由工具自动生成，故 Cargo.toml **不要**写 `build = "build.rs"`（依赖 cargo 自动发现） |
| web | `rustup target add wasm32-unknown-unknown` + `cargo install wasm-pack`（或 `avif`/`binaryen` 依赖由 wasm-pack 自拉） | crate 为 `crate-type=["cdylib"]` + `#[wasm_bindgen(start)]` web 入口（与本仓 example 同构）；宿主页 `index.html` 每次从内嵌模板生成到 `target/web/<crate>/`（源码 crate 目录不留 web 产物） |
| android | `rustup target add aarch64-linux-android`；**NDK r27c**（含 clang）、**JDK 17+**、Android SDK（build-tools 34 / platform android-34；本仓实测位于 `android_tools/`）。自动发现顺序：SDK 目录一律先取壳工程 `local.properties` 的 `sdk.dir`（由脚手架按环境变量自动生成）、缺失时回退 `ANDROID_HOME`/`ANDROID_SDK_ROOT`，NDK 由 `<sdk>/ndk/<最新>` 定位（`ANDROID_NDK_HOME`/`-NdkHome` 显式指定优先；版本以 `-PndkVersion` 传给 gradle 供模板 strip）、SDK 同级目录找 `jdk`/`gradle`；JDK **按版本感知挑选**：`HYGUI_JAVA_HOME` → `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio / JetBrains JBR → 厂商 JDK 安装目录 → PATH 上 `<JAVA_HOME>\bin` 形状，取第一个 ≥17（仅有 JDK 8 的 `JAVA_HOME` 会被自动改用） | crate 开 `cdylib`（android-activity native-activity），`.so` 名=lib 名=crate 名 `-`→`_`；壳工程缺失时在 **`target/android/<crate>/`** 自动生成完整壳工程（遗留的 `<crate>/android/` 若存在则优先沿用、不迁移）（NativeActivity 子类 `HuiyuActivity`，**带 dex 以承载 SAF 文件选择**，类 FQN 因 JNI 符号被 platform-android 硬编码而固定为 `com.huiyu.gui.example.HuiyuActivity`；`ndkVersion` 走 `hasProperty` 条件行）+ 注入 wrapper；包名可经 `[package.metadata.hygui] android-package` 指定；release 缺 `keystore.properties` 时工具自动生成开发用签名身份（密钥持久化在 `~/.huiyu-android/`，`--no-sign` 可关） |

**Gradle / JDK 版本要点**（已实测）：

- **Gradle 无需预装**：内嵌 Gradle Wrapper 已钉定 **8.7**，首次跑自动下载到 `~/.gradle/wrapper/dists`（`distributionUrl` 默认**国内腾讯镜像** `mirrors.cloud.tencent.com/gradle/gradle-8.7-bin.zip`；海外可改回 `services.gradle.org`）。
- **AGP 8.5.2 需 JDK 17+**（本仓按 17）：脚本会**逐个候选探测 Java 主版本**并取第一个 ≥17 覆盖 `JAVA_HOME`，因此
  全局 `JAVA_HOME` 停在 JDK 8 也不再报“变体与 Java 8 不兼容”（实测：导出 `ANDROID_NDK_HOME` + `JAVA_HOME=D:\soft\java8`
  仍自动改用发现的 JDK 17 并 `BUILD SUCCESSFUL`）；本机一个 ≥17 的 JDK 都没有时，环境预检**直接失败退出**并列出探测到的候选，
  此时用 `HYGUI_JAVA_HOME=<JDK 17+ 目录>` 显式指定即可。

**最小复用示例**（workspace 版：假设你的 workspace：`~/code/myws/` 含成员 `my_app`，目录名=crate 名）：

```bash
cargo install --git https://gitee.com/nihility123/huiyu-gui.git huiyu-gui-build
cd ~/code/myws
cargo hygui init my_app                       # （可选）先生成 build.rs/app.manifest/target/android 壳，后续纯 cargo run 也带 DPI 声明
cargo hygui web my_app                        # 出 target/web/my_app/（index.html + assets/js，不污染源码目录）
cargo hygui android my_app --debug            # 出 debug APK（缺壳工程则自动生成到 target/android/my_app/ + 注入 wrapper）
# 不在该 workspace 目录内时，显式指定项目根：
HYGUI_ROOT=~/code/myws cargo hygui android my_app --debug
```

**非 workspace（独立 crate）版**：`~/code/my_app/` 里直接放 `Cargo.toml` + `src/`，清单中加一行 `[workspace]`
（让 cargo 自成工作区；若该目录上层还有别的 `Cargo.toml`，这行就是脱离上层工作区的必要标记），然后：

```bash
cd ~/code/my_app
cargo hygui windows              # 无需 workspace、无需 members、也不用传 crate 名（缺省读清单包名）
cargo hygui web                  # 产物落 my_app/target/web/<包名>/
cargo hygui android --debug      # 壳工程生成到 my_app/target/android/<包名>/
```

工具会把 `build.rs` / `app.manifest` / 壳工程都写在 crate 源码目录旁与 `target/` 下，与 workspace 成员完全一致。

- **独立 crate 的 android 链接器要自带**：本节平台表里说的 `linker = "rust-lld"` 来自**本仓**的
  `.cargo/config.toml`，仓外目录的 crate 不会继承它——在自己 crate 根放一份同内容 `.cargo/config.toml`
  （`[target.aarch64-linux-android]` 一节即可），否则 cargo 退回系统 `cc` 链接，在装了 NDK 的机器上也会报链接错。
  桌面三档不需要它；web 想开 `+simd128` 再把 `[target.wasm32-unknown-unknown] rustflags` 一并写上（可选优化）。
- **包名 / 应用身份仍按清单走**：独立 crate 下 `[package.metadata.hygui] android-package`、`mac-bundle-id`
  同样在 crate 根清单里读（实测：目录名 `solo-android`、包名 `solo-app`、壳工程 `package=com.huiyu.solo` 三者各自生效）。

**局限**：与本项目强同构（bin 名=crate 名、lib/JS/`.so` 命名固定、目标 crate 为 workspace 成员子目录**或独立 crate 根**、ASCII）；结构不同需改工具或手敲底层命令。只支持 win/linux/mac 桌面（按 host 拦截）+ web + android；iOS 需 Xcode 工具链，不在此工具内（走 `scripts/ios/`，见 §10.4）。

### 10.1 桌面（Windows / Linux / macOS）

```bash
# Windows（MSVC）
cargo build --release -p huiyu-gui-example --bin huiyu-gui-example
# 产物：target\release\huiyu-gui-example.exe（单文件，可直接分发）

# Linux / macOS：在目标平台上构建（GUI 依赖 X11/Cocoa 系统库，不建议跨系统交叉）
cargo build --release -p huiyu-gui-example --bin huiyu-gui-example
# 产物：target/release/huiyu-gui-example
```

要点：

- **Windows 无控制台黑窗**：`main.rs` 已声明 `#![cfg_attr(windows, windows_subsystem = "windows")]`；
  日志写 stdout，重定向可捕获（`huiyu-gui-example.exe *> app.log`）。
- **高分屏字体清晰度**：`build.rs` 自动将 `app.manifest`（Per-Monitor V2 DPI 感知）嵌入
  windows-msvc 产物，无需手动携带 manifest。两份文件**不入库**，由 `huiyu-gui-build` 托管生成（事实源
  `huiyu-gui-build/assets/rust-template/`）：跑 `cargo hygui windows` 会自动补齐，纯 IDE/`cargo run` 开发则先跑一次
  `cargo hygui init`（未生成时仅表现为产物无 DPI 声明，编译不报错）。
- **运行时外部资源**：若应用 `.ui` 引用了 `assets/` 下的图片/视频等运行期资源（非字体），
  分发时需按相对路径携带对应目录（Web/Android 已内嵌则无需）。Web 端视频也可直接用远程
  `http(s)://` URL（mp4/webm 直通，`.m3u8`/`.flv` 经产物内播放器库），这类源不占产物体积，
  但受 CORS 与混合内容约束（详见 [video.md](huiyu-gui/documents/zh/video.md)）。
- Linux/macOS 产物为裸二进制；如需 `.deb`/`.rpm`/`.app` 等格式，建议引入
  [`cargo-bundle`](https://github.com/burtonageo/cargo-bundle) 或 [`cargo-generate-tarball`](https://github.com/Aarond5/cargo-generate-tarball) 等外部工具包装（本仓库未内置）。

### 10.2 Web（WASM）

```bash
# 前置（一次性）
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

# 构建（发布用默认 release；调试加 --dev）—— 日常直接走 cargo hygui web
wasm-pack build huiyu-gui-example --target web --out-dir target/web/huiyu-gui-example/assets/js
# 产物：target/web/huiyu-gui-example/assets/js/（.wasm + JS 绑定）+ assets/js/vendor/（播放器库）
# 宿主页与播放器库均由 cargo hygui web 从内嵌模板写出；裸 wasm-pack 不生成这两者
```

部署与验证：

1. 宿主页 `target/web/huiyu-gui-example/index.html`（每次构建由工具从 `huiyu-gui-build` 内嵌的 `assets/web-template/` 生成）：
   module script 引用 `./assets/js/huiyu_gui_example.js`，并在其之前同步加载
   `./assets/js/vendor/{hls.light.min.js,mpegts.js,hyvideo.js}`；页面还内置 panic/异常回显诊断，
   无需手写 `<canvas>`（winit 以 `with_append(true)` 自动挂载）。
2. **必须经 HTTP(S) 访问**（浏览器禁止 `file://` 加载 wasm）——首选工具内置的零依赖静态服务器：
   ```bash
   cargo hygui run web huiyu-gui-example        # 出包 + 起 127.0.0.1:8080（--port 改端口、--no-open 不开浏览器）
   ```
   它把 `target/web/<crate>/` 作为站点根，正确给 `.wasm` 的 `application/wasm`、`Cache-Control: no-store`（改码即生效）、
   并在 `.br`/`.gz` 旁挂存在时直传（配合下一条的预压缩）。也可换任意外部静态服务器（需自行保证上面两点）：
   ```bash
   npx --yes http-server target/web/huiyu-gui-example -p 8080 -c-1   # 根 = target/web/<crate>
   # 访问 http://localhost:8080/
   ```
3. 独立发布时把整个 `target/web/<crate>/` 目录（`index.html` + `assets/`：`js/`、`js/vendor/`、`fonts/`、`hygui-assets.json`）打包即可，保持 index.html 与 assets 的相对位置；
   图片已编译进 `.wasm`，**字体不在**——它随产物以 `assets/hygui-assets.json` + `assets/fonts/*` 分发，宿主页在 `init()` 前
   fetch 进 `window.__hyguiAssets`，wasm 内经 `PrefetchAssetProvider`（`huiyu-gui-platform-web/src/web_asset.rs`）同步取字节。
   这样 wasm 从 26.7MB 降到约 8MB，字体走浏览器 HTTP 缓存、与 wasm 并行下载；漏拷 `assets/` 会在宿主页直接硬报错并拒绝启动
   （字体缺失下 wasm 会在 shaping 处 panic，报错点更远）。全站为纯静态资源，可直接丢任意 CDN / Nginx / GitHub Pages。
4. 画布默认全屏（`index.html` 中 CSS `position:fixed + 100vw/100vh`；Rust 侧故意不设
   `with_inner_size`，否则内联 px 尺寸会覆盖 CSS），改宿主页时保留该约定；自写宿主页还需保留
   `window.hyguiGetAsset(path)`（同步返回 `Uint8Array`，未预取到返回 `null`）与 init() 前完成预取的时序，
   否则字体取不到。可选但建议同时提供 `window.hyguiReleaseAsset(path)`（删表项）：Rust 侧首次取走
   字体字节后会调它释放 JS 堆里那份约 19MB 的 `Uint8Array`（memo 供多窗口复用）；缺失时功能不受影响，
   只是内存回收不成立。
5. **wasm 优化的三处杠杆**（缺一处都会白干，配置已在仓内落位）：

   | 杠杆 | 落点 | 现值 |
   |------|------|------|
   | Rust 编译（跨 crate 内联） | 仓根 `Cargo.toml` `[profile.release]`（wasm-pack 默认走 release 档，故直接生效；`--fast` 对 web 无效） | `opt-level=3` + `lto="fat"` + `codegen-units=1` |
   | 指令集（SIMD） | 仓根 `.cargo/config.toml` `[target.wasm32-unknown-unknown] rustflags` | `-C target-feature=+simd128` |
   | wasm 后段（体积+指令级） | `huiyu-gui-example/Cargo.toml` `[package.metadata.wasm-pack.profile.release] wasm-opt` | `["-O3", "--enable-simd", "--strip-debug"]` |

   SIMD 只能配在 `.cargo/config.toml`：wasm-pack 无 rustc 参数入口（`--` 之后的参数透给 cargo，
   `cargo build` 顶层不认 `-C`），而 `RUSTFLAGS` 环境变量按 cargo 文档会整体忽略配置里的
   `rustflags`——临时设过 `RUSTFLAGS` 时需把 `-C target-feature=+simd128` 一并带上，否则静默失效。
6. **浏览器兼容底线**：`+simd128` 使产物要求 Chrome 91+ / Firefox 89+ / Safari 16.4+（2021~2023 分界），
   更老的 Safari 会在校验模块时失败；需兼容老 Safari 就删掉 `.cargo/config.toml` 那一节重编即可。
   验证 SIMD 是否真进了产物（不只看声明位）：用 wasm-pack 自带的 `wasm-opt` 关掉该特性去解析产物，
   真含向量指令会直接报校验错——
   ```powershell
   $wo = Get-ChildItem "$env:LOCALAPPDATA\.wasm-pack" -Recurse -Filter wasm-opt.exe | Select-Object -First 1 -ExpandProperty FullName
   & $wo --strip-target-features -o $env:TEMP\nf.wasm target/web/huiyu-gui-example/assets/js/huiyu_gui_example_bg.wasm
   & $wo --disable-simd -o $env:TEMP\p.wasm $env:TEMP\nf.wasm   # 报 “SIMD operations require SIMD” 即为真启用
   ```
7. `wasm-opt` 依赖 wasm-pack 自带的新版 binaryen（本机实测 0.13.1 / binaryen 117，默认已认 bulk-memory）。
   旧版校验器不认 bulk-memory 时曾只能设 `wasm-opt = false`，现已无需回退；若 web 打包报 wasm-opt 校验
   失败，先 `cargo install -f wasm-pack` 升级工具链，实在不行才把该项临时改回 `false`。
8. **性能基线探针**（`scripts/web-probe/`，给路线图里需真实运行时数据的项用，如已关闭的 M12）：

   ```bash
   node scripts/web-probe/serve.js                 # 不压缩：现状基线（默认 8090）
   node scripts/web-probe/serve.js --compress      # brotli：传输层优化对照
   # 用**可见的前台浏览器窗口**打开 http://127.0.0.1:8090/probe.html
   ```

   它不替换 `index.html`（产物照旧），只额外挂一层探针：预取/wasm 下载/init/首帧分段计时、
   逐帧主线程耗时（空闲帧 vs 重绘帧）、长任务与事件耗时、JS 堆与 **wasm 线性内存**（拦
   `WebAssembly.instantiate` 捞 `exports.memory`，`performance.memory` 不含这部分），并自动跑
   空闲/悬停/滚轮/点击/拖拽五个相位（合成事件直接派发到 canvas，无需外部注入）。结果看
   DevTools Console 的 `PROBE|` 行（最后一行 `PROBE|SUMMARY` 为全量 JSON），不开控制台时看标签页标题。
   服务必须给 COOP/COEP（否则 `measureUserAgentSpecificMemory` 不可用），故不能直接用 `http-server` 替。
   **一个坑**：页面处于隐藏态（后台标签/最小化/非交互桌面会话）时 rAF 实质冻结，帧类采样
   全部失真（探针会直接报 `vis=hidden`、`frames` 几乎不涨）——此时只有内存与传输数字可信。
9. **视频流播放器库（仅 Web）**：产物 `assets/js/vendor/` 由打包工具随宿主页写出（源文件
   `huiyu-gui-build/assets/web-template/vendor/`，`include_bytes!` 内嵌；不参与 Cargo 依赖树，
   原生构建不引用）：
   - `hls.light.min.js`（hls.js 1.7.3 light）+ `mpegts.js`（1.8.2），均为 Apache-2.0，负责远程
     `.m3u8` / `.flv` 播放（基于 MSE）；许可全文与升级步骤见同目录 `NOTICE.txt` / `LICENSE-*.txt`；
   - `hyvideo.js` 是轻量适配层，向 wasm 暴露 `window.__hyguiVideo.attach(el, url, 'hls'|'flv')`
     （返回 `hls.js` / `mpegts.js` / `native` / `unsupported`）与 `detach(el)`；`platform-web`
     只经该契约分派，不感知具体库 API；
   - 自写宿主页须保留这三个普通 `<script>` 且在 wasm `init()` 之前执行：缺失时 HLS 退化为
     浏览器原生播放（Safari/iOS 可播），FLV 告警且不创建叠加层；
   - 远程流受 CORS / 混合内容约束（https 页面不能拉 http），有声自动播放需用户手势；本地
     `.flv` / `.m3u8` 仍按 Blob 直给 `<video>`、浏览器无法解码。详见
     [video.md](huiyu-gui/documents/zh/video.md)。
10. **传输层压缩（强烈建议，零代码改动）**：外置字体与 wasm 都是高压缩比资源，实测
    `assets/fonts/msyh.ttc` 18.79MB → brotli q5 10.81MB（57.5%）/ gzip9 11.87MB（63.2%），
    wasm 7.93MB → br q5 3.29MB（41.5%）；两者都开时首屏传输 26.7MB → **14.1MB**。
    浏览器按 `Accept-Encoding` 透明解压，宿主页与 Rust 侧均无需改动。
    - **首选：直传预压缩旁挂**——release 构建（`cargo hygui web`，非 `--dev`）会自动用内嵌
      Node 脚本（brotli q11 + gzip）为 `.wasm` / 字体生成 `.br` / `.gz` 旁挂文件；服务器开启
      静态预压缩直传即可（`cargo hygui run web` 内置服务器已自动识别并直传；
      nginx `gzip_static on` + `brotli_static on`、Caddy `encode`，CDN/Netlify/Vercel 多数自动识别）。
      `HYGUI_NO_PRECOMPRESS=1` 可跳过预压缩。
    - **次选：运行期压缩**——未预压缩（debug 构建）时开服务器 gzip/brotli（nginx `gzip on` +
      `gzip_types` 含 `application/wasm` 与字体 MIME），浏览器同样透明解压；
      `scripts/web-probe/serve.js --compress` 即这种对照。
    - 验证（与不带 `Accept-Encoding` 的数字对比即为实际降幅）：
      ```bash
      curl -sI -H 'Accept-Encoding: br' http://localhost:8080/assets/fonts/msyh.ttc | grep -i content-encoding
      curl -s -o /dev/null -w '%{size_download}\n' -H 'Accept-Encoding: br' http://localhost:8080/assets/fonts/msyh.ttc
      ```
    - **字体格式约束**：fontdb / ttf-parser **不认 woff2**，外置方案只能用 `.ttf/.otf/.ttc`
      （清单由打包工具按字体扩展名扫描生成）。若做子集化，必须覆盖示例页全部中文 +
      Emoji/拉丁回退所需字形，缺字风险只能靠全量目视把关（打包工具不校验字形覆盖）。
      「字体未就绪时先用系统后备、加载完再切换」需把 shaping 改异步或加兜底路径，**明确不做**
      （见归档 ）；缺失字体的正确行为仍是宿主页硬报错且不启动 wasm。

### 10.3 Android

入口为 `example/src/android.rs` 的 `android_main`（android-activity **native-activity** 模式），
产物是 `.so` 动态库；Gradle 壳工程**不在仓内**——由 `huiyu-gui-build` 的内嵌模板（`assets/android-template/`）
在 `cargo hygui android` / `cargo hygui init` 时生成到 **`target/android/huiyu-gui-example/`**（settings/build.gradle +
带 SAF 回投 Activity 的 Manifest + Wrapper，已实测可出 APK；遗留的 `huiyu-gui-example/android/` 若仍存在则**原样优先沿用**，
想迁入 target 自行删除旧目录即可）。下述为手敲底层路径的参考（先跑一次
`cargo hygui init` 把壳工程生成出来）；日常统一走 `cargo hygui android`
（见 §10.0.1），它会自动注入内嵌的 Gradle Wrapper（钉定 8.7）并走 `gradlew`，因此不依赖本机安装的 gradle：

```bash
# 前置（一次性，完整安装步骤与踩坑自查见 §10.0「首次环境前置安装清单」）
rustup target add aarch64-linux-android
# 需要：Android SDK + **NDK 装在 <sdk>\ndk\<版本> 下**（r27 系实测可用，sdkmanager --install
# "ndk;27.2.12479018"，build-tools;34.0.0 + platforms;android-34 同法装上，license 全 y）、JDK 17+；
# Gradle 8.7 本路径手敲才需本机安装（走 cargo hygui 则由内嵌 wrapper 自动拉取）；
# 另需 ANDROID_HOME 或壳内 local.properties 的 sdk.dir 二者之一。

# 1) 交叉编译 .so（链接器配置见仓根 .cargo/config.toml：rust-lld + NDK sysroot -L 搜索路径）
cargo build --target aarch64-linux-android --release -p huiyu-gui-example

# 2) 拷入壳工程 jniLibs（壳工程由 cargo hygui init 生成到 target/android/<crate>/）
mkdir -p target/android/huiyu-gui-example/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libhuiyu_gui_example.so \
   target/android/huiyu-gui-example/app/src/main/jniLibs/arm64-v8a/

# 3) 打 APK（debug 自动签名，可直接 adb install；JAVA_HOME 指 JDK17，
#    local.properties 已由脚手架按 ANDROID_HOME / ANDROID_SDK_ROOT 自动生成，或手动写 sdk.dir 指向 SDK）
cd target/android/huiyu-gui-example
# 若无 wrapper则需本机 gradle；cargo hygui android 会自动注入钉定版本的 gradlew.bat，优先用它：
gradle assembleDebug --no-daemon
# 产物：app/build/outputs/apk/debug/app-debug.apk（约 26MB，含 NDK strip）
```

壳工程清单关键点：`app/src/main/AndroidManifest.xml` 的 activity 为 **NativeActivity 子类**
`com.huiyu.gui.example.HuiyuActivity`（不再声明 `hasCode="false"`：需 dex 装载该 Activity 以承载
SAF 文件选择回投；`meta-data` 的 `android.app.lib_name` = crate 名下划线形式 `huiyu_gui_example`）。
该类的包名与类名是**固定字面量**——`huiyu-gui-platform-android` 导出的 JNI 符号
`Java_com_huiyu_gui_example_HuiyuActivity_nDeliver` 由它派生，与 gradle 的 namespace/applicationId 无关。
Rust 侧调该类的静态桥（`openDocument`/`writeDocument`/`requestCameraPermission`）一律经
`JNIEnv::get_object_class(activity)` 取**Activity 运行时类**再 `call_static_method`，不得写字符串类名：
本 .so 由 NativeActivity 直接 `dlopen`、无 `JNI_OnLoad`，而 native 线程（`huiyu-ui-loop`、摄像头采集线程）
上的 `FindClass` 只认 boot classloader，写类名会 `ClassNotFoundException`（表现：面板不弹；
残留异常还会让该线程下一次 JNI 入口 abort，即「点上传直接闪退」）。
Activity 本身也不能从 `ndk-context` 取：android-activity 0.6 用 `activity.getApplication()` 初始化它，
拿到的是 **Application**（能当 Context 用于剪贴板，但上述桥方法的形参是 Activity，传错类型同样被 ART 拒绝）。
故 `huiyu-gui-platform-android` 在 `run()` 启动时用 `AndroidApp::activity_as_ptr()` 复制一份**自有**
全局引用（`install_activity`），`android_context()` 统一返回它。
`app/build.gradle` 声明 `abiFilters 'arm64-v8a'` 与 `compileOptions` 1.8；`defaultConfig` 里还有一行清单占位符
`manifestPlaceholders = [screenOrientation: (project.findProperty('screenOrientation') ?: 'unspecified')]`，
对应 `AndroidManifest.xml` 的 `<activity android:screenOrientation="${screenOrientation}">`——值由
`cargo hygui android --orientation <值>` 经 `-PscreenOrientation` 注入（见 §10.0.1；不传即 `unspecified`）。
`ndkVersion`（供 AGP 对 jniLibs 的 Rust `.so` 做 strip）不硬编码版本，而是
`if (project.hasProperty('ndkVersion')) ndkVersion = project.ndkVersion`，
由 `cargo hygui android` 传入实测发现的 NDK 版本（`-PndkVersion`）；老壳若硬编码 `ndkVersion` 会忽略该属性。

也可以不碰壳工程先验证链接：`cargo install cargo-ndk` 后
`cargo ndk -t arm64-v8a -o app/src/main/jniLibs build --release -p huiyu-gui-example`，
它会自动用 NDK clang 链接并直出 jniLibs（与上面 config.toml 的 rust-lld 方案二选一，
同时生效时 config.toml 的 linker 优先）。

要点：

- 资源与桌面/Web 同理：`.ui` 编译期内嵌，字体/图片由 `build.rs` 扫 `assets/` 的 `include_bytes!` 注入，
  APK 无需附带 `assets/` 目录（Android 无同源静态服务器，故字体仍内嵌，与 Web 相反）。构建脚本跑完会打印
  `[hygui] android: embedded N asset(s), X MB total` 与逐文件体积清单（超 40 个只列前 40，`cargo build -vv`
  看全量），被跳过的文件连原因一起列出（`.ui` / 视频 / 白名单外），资源漏收在构建期即暴露。
- 多 ABI：对每个目标（如 `armv7-linux-androideabi`、`x86_64-linux-android`）重复上述编译，
  把 `.so` 放到对应 `jniLibs/<abi>/` 子目录并在 `abiFilters` 中追加。
- **含 C/汇编的依赖不用额外配置**：ring / openssl / zstd / libsqlite3-sys 这类 crate 由 cc-rs 编译，
  脚本会导出 `CC/CXX/AR/RANLIB_aarch64[-_]linux[-_]android`（指向 NDK 的 `aarch64-linux-android<minSdk>-clang`
  包装器与 `llvm-ar` / `llvm-ranlib`）并补 `ANDROID_NDK_HOME`，故 `cargo hygui android` 一条命令就够，
  不需要把 NDK bin 挂 PATH、也不需要自写 CC 包装脚本。缺这层的典型报错就是
  `failed to find tool "aarch64-linux-android-clang": program not found`（cc-rs 再退一步找 `clang.exe` 后失败）；
  直接手敲 `cargo build --target aarch64-linux-android` 不经过本脚本，仍需自己设这些变量。
- release 签名由工具**托管**：`cargo hygui android`（非 `--debug`）打包前检查壳目录（`target/android/<crate>/`）的 `keystore.properties`，
  缺失就用 keytool 生成一把**开发/测试用**身份，密钥与口令**持久化在仓库外**的用户目录（默认
  `~/.huiyu-android/huiyu-release.jks` + `huiyu-release.properties` 存口令，`HYGUI_KEYSTORE_DIR` 可改址）；
  `keystore.properties` 只是四键指针（`storeFile` / `storePassword` / `keyAlias` / `keyPassword`），删掉后下次构建
  原地重建且**签名身份不变**（实测两次证书 SHA-256 一致，且不会重复调 keytool）。已存在则视为人工配置、原样尊重；
  `--no-sign` 跳过托管（出 `app-release-unsigned.apk`）；测试装机也可始终用 `--debug`（SDK debug keystore 自动签）。
  校验：`build-tools\34.0.0\apksigner verify --print-certs <apk>`（minSdk 24 只要求 v2，v1=false 无碍）。
- 手工写签名配置时两个坑（工具的生成器已按此实现）：`storeFile` 要写**绝对路径**——模板里
  `file(keystoreProps.getProperty('storeFile'))` 对相对路径是按 `app/` 工程目录解析、不是壳根目录；
  且 PKCS12 **不支持独立 key 口令**（keytool 会警告“正在忽略 -keypass”），`keyPassword` 必须与 `storePassword` 同值，
  否则签名任务取不回密钥。
- **正式发布前请换自有密钥**（工具生成的是开发用身份，口令由时间/进程号/线程号经哈希扩散得出）：删掉 `~/.huiyu-android/`
  与壳目录的 `keystore.properties`，用自有 keystore 重写该文件（口令没有真正入库，但也不该共享）。换密钥后
  旧包无法升级安装，需先 `adb uninstall <package>`。
- 屏幕方向（横竖屏控制）由**打包参数**决定，壳工程本身不硬编码：`cargo hygui android --orientation <值>`，
  取值即清单枚举——`unspecified`（缺省，随系统与自动旋转）/`portrait`/`landscape`（锁死）/`sensor`、
  `fullSensor`（可双向旋转）/`reverseLandscape` 等反向值/`locked`（锁当前）/`nosensor`。清单里的
  `configChanges` 已含 `orientation`，故用 `sensor` 旋转时**不会重建 Activity**（Rust 呈现面只做 resize）；
  但 Android 12L+ 在分屏/大屏上会忽略应用的方向请求（本壳 `targetSdk 34`，属该策略）。同一份壳工程
  可反复用不同参数出包，无需改文件。
- **清单权限由打包参数决定**：`cargo hygui android --permissions network,camera,microphone`
  （缺省不改清单；`none` 全不声明；可只挑需要的组）。工具把选中组写成 `AndroidManifest.xml` 里
  `hygui:permissions:begin/end` 标记间的声明块（`INTERNET` / `CAMERA` + `uses-feature required=false` /
  `RECORD_AUDIO` + `uses-feature required=false`），`INTERNET` 是普通权限（安装即授予），
  后两者是 dangerous 权限，必须运行期弹框：core 提供 `global_api::permission_*` 通用入口（
  查询 / 申请 / 轮询），示例页 `ac/permissions` 即网络/摄像头/麦克风的授权页。老壳工程若清单里没有
  标记行，工具会告警且不改文件（按 §10.3 自补标记即可）；
- 壳工程（现位于 `target/android/<crate>/`）与 `build.rs` / `app.manifest` 均为工具生成物且未入库，因此
  **`cargo clean`（以及 `git clean -xdf`）会把壳工程连同 `local.properties` / `keystore.properties` 一起删掉**：
  重跑 `cargo hygui init`（或直接打包）可恢复壳工程与签名配置（**签名身份在仓库外的 `~/.huiyu-android/`，不会变**），
  而 `local.properties` 已由脚手架按 `ANDROID_HOME` / `ANDROID_SDK_ROOT` **自动重建**（两个变量都没设时
  脚本仍会自动发现 SDK），不再需要手补。若要保住手工定制壳，请将其放在遗留位置 `<crate>/android/`
  （该位置仍被优先沿用，且不会被 `cargo clean` 影响）。
- 本仓库已在 Windows 上实测跑通「无 NDK PATH 环境下 rust-lld + sysroot 链接 → APK 构建签名」
  全链路；真机运行表现未验证（无 arm64 设备），安装后如黑屏先查 `adb logcat` 中
  `huiyu_gui_example` 的 panic 输出。

### 10.4 iOS

`huiyu-gui-platform-ios` 已是真实的 workspace 成员（门面 `ios = ["dep:huiyu-gui-platform-ios"]`），
后端与 desktop/android 成员同构、代码**已落地**；`cargo check --target aarch64-apple-ios` 在本机
（Windows，无需 Apple SDK）可通过。但 **iOS 不在 `cargo hygui` 的平台档里**（链接/签名必须 Xcode），
打包走 `scripts/ios/` 的两段式流水线；**真机/模拟器运行从未实测**（无 Apple 设备与签名），
下述「已实现」均只到「编译通路与接线就绪」这一层。

**代码接线（已完成）**

| 模块 | 内容 |
|------|------|
| `lib.rs::run()` | winit `EventLoop` + UI 消息通道（专用 `huiyu-ui-loop` 线程以 current_thread UI Runtime `block_on` 驱动，`spawn_ui` 落在同一条队列 → 回调任务不迁移线程，thread_local 契约由 Runtime 保证，见 §6.12.7）+ 通知/Loading 定时器 |
| `handler.rs` | 建全屏窗与事件转换，逐行沿用 android：`Touch`→鼠标语义、双击判定、`Resized`/`ScaleFactorChanged`、`Occluded`/`Focused`、软键盘 IME |
| `metal_surface.rs` | `PresentSurface` 的 Metal 实现（建窗时注入，不走 core 工厂）：`CAMetalLayer` 挂到 winit `WinitView` 的 backing layer 作子层，每帧 `render_to_buffer` → `nextDrawable` → `replaceRegion` 上传 → `present`；**两条上传通路**（M102·T3）：缺省档直写 drawable 整幅，`HYGUI_METAL_RESIDENT=1` 则先局部上传到自建驻留三缓冲纹理再整幅 blit 进 drawable；objc2 的 `MainThreadOnly` 以 `unsafe impl Send` 封装（见其 SAFETY 注释） |
| `ios_platform.rs` | `UIPasteboard` 剪贴板、`UIDocumentPickerViewController` 文件选择（主线程 dispatch + delegate 回投） |
| `ios_camera.rs` | `Camera` 组件采集后端（AVFoundation 会话 + 推帧回调） |
| `webview.rs`（`sys-webview`） | `Html` 组件的 wry/WKWebView 叠加，与桌面后端同构（指令回投主线程） |
| `logging.rs` | tracing → `NSLog` 桥（iOS 无控制台，不装订阅者则诊断日志全丢） |

入口由 `app_main!` 生成：iOS 无 `main`，`#[no_mangle] extern "C" fn huiyu_ios_main()` 由 Xcode 壳
工程的 `AppDelegate` 在 `didFinishLaunching` 后调用（符号名固定，壳工程模板按此声明 `extern`）。
产物是 `staticlib`（`.a`），区别于 Android 的 `.so`——iOS 不能动态加载 Rust 代码。

**打包（两段式，详表见 [scripts/ios/README.md](scripts/ios/README.md)）**

`rustc` 为 `aarch64-apple-ios` 生成机器码时强制依赖 Apple 的 `iPhoneOS.sdk`（经 `xcrun` 取得），
SDK 不随 Xcode 之外分发，故分两段：

```powershell
# Windows：类型检查 + 生成 Mac 包（不含 .a）
powershell -ExecutionPolicy Bypass -File scripts\ios\build_ios_windows.ps1
# 进阶：自备抽出的 iPhoneOS.sdk + 支持 arm64-apple-ios 的 clang 时，可在 Windows 真交叉编出 .a
#   $env:IOS_SDK_PATH="D:\ios_sdk\iPhoneOS.sdk"; $env:IOS_CLANG="D:\llvm\bin\clang.exe"
```

```bash
# Mac（场景 A，最简）：仓根一键出包
brew install xcodegen && rustup target add aarch64-apple-ios
TEAM_ID=<你的AppleTeamID> bash scripts/ios/package_ios_mac.sh
# 产物：scripts/ios/export/HuiyuApp.app；设了 TEAM_ID 时另有 HuiyuApp.ipa
# 场景 B：把 Windows 生成的 target/ios-bundle/ 拷到 Mac，在该目录内跑同一个脚本
```

壳工程在 `scripts/ios/ios-shell/`（XcodeGen：`project.yml` + `main.m`/`AppDelegate` + `Info.plist` + entitlements）。

要点与**已知缺口**：

- **资源未内嵌**：`build.rs` 只对 `wasm32` 与 `android` 目标生成 `include_bytes!` 资源表，
  **iOS 不在其列**，壳工程也不搬 `assets/`。而 `load_msyh_font()` 靠 `AssetProvider` 取
  `assets/fonts/msyh.ttc`，桌面档的 `FsAssetProvider` 在 iOS 上按 cwd（`/`）读不到 →
  **当前 iOS 产物没有字体（也无图片资源）**。补齐路子二选一：`build.rs` 把 ios 也归入内嵌档
  （与 Android 同），或把 `assets/` 加进壳工程 bundle 资源并将资源根指向 `[NSBundle mainBundle]`。
  真机首跑若文字空白/在 shaping 处报错，先查这一条。
- **Metal 呈现的脏区收益只有驻留通路能拿，且未真机取证**：drawable 池化、内容未定义，故缺省的直写通路
  始终整幅 `replaceRegion`，仅靠 `Some(空)` 跳过无变化帧；M102·T3 的驻留纹理通路已落码但**缺省关**
  （真机判据四条在册未勾，本机只能过 `cargo check --target aarch64-apple-ios` 类型校验）。
  详见 [§3.6](#36-2d-图层模型与渲染管线) 与 [Roadmap.md · M102](huiyu-gui/roadmap/Roadmap.md)。
- `Html` 叠加需显式开 `webview` feature 转发；真机若 wry 的 `build_as_child` 不被支持会
  warn 后退为占位底色，不 panic。
- 模拟器目标是 `aarch64-apple-ios-sim`（Apple Silicon）；上 App Store 需去掉模拟器产物。
  壳工程 `Info.plist` 已声明 `UISupportedInterfaceOrientations` 与 `NSCameraUsageDescription`（摄像头
  权限文案，缺它 `requestAccessForMediaType` 直接返回 Denied），自写壳勿漏；Bundle Identifier 必须
  与开发者账号 App ID 一致，否则签名失败；免费个人账号可真机跑，上架需付费账号。

**上架归档**（`package_ios_mac.sh` 只做到 build + 手工 zip 出 `.ipa`，不跑 archive）：

```bash
xcodebuild archive -scheme HuiyuApp -archivePath build/Huiyu.xcarchive
xcodebuild -exportArchive -archivePath build/Huiyu.xcarchive \
  -exportOptionsPlist ExportOptions.plist -exportPath build/   # App Store Connect API Key 签名
xcrun altool --upload-app -f build/Huiyu.ipa -t ios \
  --apiKey <KEY_ID> --apiIssuer <ISSUER_ID>                    # 或 Xcode Organizer 直传
```

Windows 上可做的预检（无需 Xcode）：

```bash
rustup target add aarch64-apple-ios
cargo check --target aarch64-apple-ios -p huiyu-gui-platform-ios -p huiyu-gui-example
```

`check` 不链接系统框架故可通过；真正的链接必须在 Mac 上进行。

### 10.5 库发布（crates.io）

对外发布以门面 crate `huiyu-gui` 为唯一入口，全部 11 个 members 版本同源
（`[workspace.package] version = "0.1.0"`，升版只改这一处）：

```bash
# 预检（不真发）：验证各 member 打包内容、依赖版本与 README/LICENSE 齐备
cargo publish --workspace --dry-run

# 正式按依赖拓扑序发布（common → … → core → platform-* → huiyu-gui）
cargo publish --workspace
```

使用方按平台择一 feature（与默认桌面行为对齐）：

```toml
# 桌面（默认即 windows+linux+mac 全开，可直接用默认 feature）
huiyu-gui = "0.1"

# 需要摄像头 / 音频（播放+麦克风）/ 视频播放时显式叠加能力开关（三项默认关）：
huiyu-gui = { version = "0.1", features = ["camera", "audio", "video"] }

# Web / Android / iOS：关默认后只开对应平台（+ 所需能力开关）
default-features = false
huiyu-gui = { version = "0.1", features = ["web"] }      # 或 ["android"] / ["ios"]
huiyu-gui = { version = "0.1", features = ["ios", "audio", "video"] }   # 叠加能力示例
```

> 注意：`web`/`android`/`ios` 是「受限平台」档，**不转发** core 的
> sys-filedialog/sys-clipboard/sys-network/hot-reload（故 `cargo` 层面看不到这些 feature），但平台
> 成员会**无条件注入自有实现**——iOS 的 `UIPasteboard` 剪贴板、`UIDocumentPicker` 文件选择、
> `AVFoundation` 摄像头都在 `platform-ios` 内部装好（见 §10.4），Android 经 JNI 桥同理。
> 音频/麦克风与视频解码**不在此列**：它们是按需能力，Android/iOS 同样要显式开 `audio` / `video`
> （只额外需要壳工程的 `NSMicrophoneUsageDescription` / `NSCameraUsageDescription` 权限声明）。
> `Html` 的原生叠加则需显式开 `webview` feature（桌面/iOS/Android 三档转发）。
> 发布前建议跑一遍 §10.0 的四端发布前自检。

---

## 11. 自定义扩展组件

本章说明**如何新增一个带 `.ui` 标签的自定义组件**。框架已交付**自定义组件双通道**（Roadmap M22）：
应用侧（示例工程 / 业务 crate）**不改 `huiyu-gui-core` 一行源码**即可扩展组件。

| 通道 | 怎么写 | 适用 | 要改 core？ |
|------|--------|------|--------------|
| **A · DSL 声明式模板** | `.ui` 顶层写 `Component { name: "ScoreCard" ... }`，使用处当普通标签写 | 内置组件的**组合复用**（带形参与默认值，多实例） | 否 |
| **B · Rust 源码组件** | `impl Widget` + `impl CustomWidget` 标记 trait，装配期 `register_custom_widget("Gauge", factory)` | 需要**自绘**、或组件独有的状态与交互逻辑 | 否 |
| **C · 内置组件** | 在 `create_widget_inner` 的 `match tag` 加臂 + 补 `catalog` 登记 | 框架自带组件（现状 77 个，`catalog::registered_count()`）的扩充 | 是 |

> 权威源码：A 通道 `huiyu-gui-core/src/ui/component_registry.rs`、B 通道 `huiyu-gui-core/src/ui/custom_widget.rs`、
> 三通道共同收口 `huiyu-gui-core/src/component/widget/widget_trait.rs` 的 `create_widget` / `create_widget_inner`。
> 逐条语义（展开五步、两级查找、边界与门禁计数）见分文档
> **[custom_component.md](huiyu-gui/documents/zh/custom_component.md)**；活样板：A 通道
> [custom_component.ui](huiyu-gui-example/assets/ui/ac/custom_component.ui)（`ScoreCard` 模板 + 双实例）、
> B 通道 [custom_component.rs](huiyu-gui-example/src/view/custom_component.rs)（`GaugeWidget` 仪表盘），
> 两者在示例工程「自定义组件」页同屏对比（共用模型字段 `score` 驱动）。
>
> 若「既有 DSL 组件组合 + `Canvas`/`Surface` 自绘」已够用，优先走 [§2.3](#23-自绘组件重绘契约canvas--surface)
> 的轻量路径——不新增标签、不注册组件，只在宿主视图里画。

### 11.1 通道注册点与同名冲突规则

| 关注点 | 落点（源码为准） |
|--------|------------------|
| A 通道的提取与展开 | `UiBuilder::parse` 链：`parse_layout` → `extract_dsl_themes` → `extract_dsl_component_defs` → `expand_custom_components`（`ui/builder.rs`）；缓存路径 `ui/parse_cache.rs::parse_layout_cached` 与片段重建 `ui/widget_factory.rs`（`update_region`）同样**先提取再展开**，三处口径一致 |
| B 通道的工厂查表 | `create_widget_inner` `match tag` 的 `_` 分支：`lookup_custom_widget_factory(tag)` 命中即由工厂实例化，产物与内置臂同一 `WidgetPtr` 形态；工厂返回 `None` 只记 debug（已注册 ≠ 未知） |
| 外壳统一收口 | `create_widget`（**不是** `create_widget_inner`）负责 `hidden: true` 全局收口与 `id:` → `Widget::set_dsl_id` 回填，A/B/C 三通道**免费共享**这两件事。注意按 `id` 寻址**不依赖**这次回填：主注册表内由 `WidgetRegistry::register_dsl_id` 索引承担（构建期在 `build_widgets_recursive` 登记），宿主内部件由宿主自持的模板 `id:` 明细承担（`Widget::inner_dsl_entries`）——任何 tag 写了 `id:` 即可命中，无需覆写 `dsl_id`/`set_dsl_id` |
| 同名优先级 | **内置 tag/别名 > A 模板 > B 工厂**：`register_custom_widget` 对空名与内置 tag 直接拒绝（返回 `false` + `warn`，判内置走 `component_registry::is_builtin_tag`）；与 A 模板同名时 warn「B 不可达」；同名重复注册 = 覆盖 + `warn`，返回 `true` |
| 未知标签诊断 | 两通道均未命中 → `warn_unknown_tag_once(tag)`（进程级去重，同 tag 只首告一次）+ debug 跳过后继续渲染，不再「写错组件名 → 页面空白无处可查」；`Component` 是保留字，定义块本身不进布局 |
| 组件目录（设计器/工具消费） | `catalog::entry(tag)` 动态查询层（C1）按「别名归一 → 内置静态表 → A 模板（属性 = 形参表）→ B 工厂（属性取自 `describe_custom_widget` 声明）」返回 `CatalogEntry{ source, attrs }`；另有 `custom_entries()`（A∪B 排序、同名只出 A 一条）与 `total_registered_count()`；`registered_count()`/`registered_tags()` 保持**内置静态口径不变** |
| 一致性门禁 | 内置臂的 tag/属性/事件名与 catalog 一致性由既有门禁①–⑤把守（**加 `match` 臂不补 catalog 会红**）；A/B 通道另由门禁⑥–⑧把守（A 命中 / B 声明命中 + 未声明兜底 / 双通道同名 A 优先不双列） |

对外入口都经门面 `huiyu-gui` 一处取齐（无需直依 `huiyu-gui-core`，除派生宏一处，见 §11.6）：

```rust
// A 通道：模板注册表（正常写 .ui 即由解析期自动注册，无需手调）
use huiyu_gui::core::ui::{
    register_component_def, lookup_component_def, is_registered_custom, list_component_defs, ComponentDef,
};
// B 通道：标记 trait + 工厂注册表 + 属性读取辅助
use huiyu_gui::core::ui::{
    register_custom_widget, describe_custom_widget, lookup_custom_widget_factory,
    is_registered_custom_widget, list_custom_widgets, custom_widget_attrs, CustomWidget, CustomWidgetFactory,
};
use huiyu_gui::core::ui::custom_widget::{
    get_attr_string, get_attr_float, get_attr_bool, get_attr_color, get_attr_color_style, get_attr_url,
};
```

### 11.2 A 通道 · DSL 声明式组件模板

```qml
// assets/ui/ac/custom_component.ui —— 定义块可放 .ui 任意位置，与使用处不分先后
Component {
    name: "ScoreCard"        // `name` 既标识这是定义块，也是注册后供使用处书写的 tag
    title: "总分"            // ↓ 其余顶层属性即「形参声明」，其值即默认值（声明即默认）
    score: 0
    accent: #409EFF

    VLayout {                // 模板体 = 一组内置组件（单根直接用；多根自动包一层 VLayout）
        width: match_parent
        height: wrap_content
        padding: 14px
        border: 1px solid #dcdfe6
        border-radius: 10px

        Label  { text: {{title}} font-size: 15px color: #1f2329 }
        Label  { text: {{score}} font-size: 26px color: {{accent}} }
        Button { text: "悬停看形参色" :hover { background-color: {{accent}} } }   // 伪类表里的形参同样被替换
    }
}

VLayout {
    ScoreCard { width: match_parent height: wrap_content title: "动态分数" score: {{score}} accent: #E6A23C }
    ScoreCard { width: match_parent height: wrap_content }   // 全默认形参；两实例 id 互不相交
}
```

展开语义（`component_registry::instantiate`，逐条已在无头门禁钉死）：

1. **定义块摘除**：`extract_dsl_component_defs` 只识别**顶层** `Component` 块，注册后从组件树移除，
   不进布局也不进构建（形态对齐 `Theme` 块）。内置名命中 → 忽略 + `warn`；嵌套写法（`Component` 套在别
   个组件里）→ 不注册也不摘除 + `warn`。
2. **形参合成**：以声明值（`def.params`）为底，使用处对**已声明为形参**的键覆盖；使用处写的**非形参键**
   收集为**透传属性**插回实例根——所以 `width` / `height` / `background-color` 这类几何与样式可在实例处直接控制。
3. **槽位替换两级查找**（`substitute_attrs`）：整值 `{{slot}}` 命中形参 → 字面替换；**未命中 → 原样保留**
   `Interpolation`，交给运行期 View 字段绑定驱动（这就是实例 1 里 `score: {{score}}` 能随模型刷新的原因）。
   反引号模板串（`AttrValue::Template`）内逐 `{{token}}` 做文本替换，实参为运行期绑定或未命中时保留 `{{...}}`。
4. **伪类表一并替换**：`Component` 的 `hover` / `clicked` / `pressed` / `active` 四张属性表与主属性表同走替换，
   故 `:hover { background-color: {{accent}} }` 成立。
5. **多根包裹**：模板体有多个根节点时自动包一层 `VLayout`（`width`/`height` 默认 `match_parent`，可被透传属性
   覆盖）；模板体为空则丢弃该实例 + `warn`。
6. **递归展开与成环防护**：模板里使用另一个模板（复合嵌套）逐层展开，深度守卫 `MAX_EXPAND_DEPTH = 64`
   （参照 `Include` 的做法）截断成环。展开发生在 `locate()` **之前**，产物是**普通内置组件子树**，因此布局 /
   事件 / 绑定 / 增量渲染全套机制零改动就识别它——`ScrollView` / `Tab` / `Badge` / `Dialog` 内容槽里的自定义
   tag 天然可出现。
7. **id 换发**：实例全子树在递归展开完毕后统一 `assign_new_ids()`，走进程级 `AtomicU64` 重新分配，
   **禁止**复用定义块里的 id，故同一定义块的第 N 次实例化与第 1 次 id 集合必不相交。

> **A 通道当前边界**（据源码与 Roadmap M22 登记，写文档前先确认别越界）：
> - 反引号混合模板串里**同时**含槽位与运行期实参时，未命中的槽位名会参与运行期字段查找——
>   让**槽位名与 View 字段名一致**才稳（已登记边界）。
> - 跨文件的模板级联加载（模板单独成文件被自动拉取）为**二期**；当前定义块随其所在解析单元注册进**全局**
>   注册表，注册之后全局可达。
> - A 通道**不能自绘**：需要 `impl Widget` 的走 B 通道。组件库以 crate 形式发布、`required property` 强制校验、
>   命名空间前缀、设计器里可视化编辑模板本体均本期不做（C2 未完成，只出数据不改交互面）。

### 11.3 双路径铁律：静态初值与运行期绑定必须两处都接

组件的每个属性都有**两条相互独立**的生效路径，只接一条就表现为「写了不生效」：

| 路径 | 时机 | 谁触发 | 组件侧落点 |
|------|------|--------|------------|
| **① 构建期静态初值** | 实例化一次（解析 → 布局 → `create_widget`） | 工厂 / `match` 臂自身 | 用 `get_attr_*` 家族读 `component.attributes` 写入字段 |
| **② 运行期绑定重放** | 每次 `#[callback]` 执行完（以及布局绑定变化触发重排） | `WidgetFactory::apply_attr_bindings_min` → `WidgetRegistry::set_widget_attr` → `Widget::set_attr(name, value)` | 在 `set_attr` 里把字符串解析回写字段（框架随后自动标脏重绘） |

- **新增属性必须两处都接**：只接 ① → 静态 `value: 66` 生效但 `value: {{score}}` 永远不动；只接 ② →
  首帧空值、点一下才跳出来。框架内 `Button` 的 `disabled` 曾踩此坑，后在 `Widget::set_attr` 显式补分支修复。
- **框架不做通用兜底**：`Widget::set_attr` 的默认实现只处理 `width`/`height`（经 `widget_common_attr` 收尾），
  **不会**替你把 `on: true` 这类自有属性写进字段——「写了属性不生效」先查工厂是否读取（此条已写进门面
  `ui/custom_widget.rs` 头注）。
- 三条通道的体现：**A 通道**无此风险（展开后就是内置组件，属性已由内置臂两处接好）；**B 通道** ① 在工厂里
  `get_attr_*` 自读、② 在 `impl Widget` 里覆写 `set_attr`；**C 路径** ① 在 `match` 臂里自读、② 由
  `#[derive(BindableWidget)]` 生成的 `set_bound_attr` 承接。
- 拖拽能力位 `draggable` / `drop-target` / `layer-dock` / `layer-strip` 同样遵循本铁律（见
  [§6.11.9](#6119-dnd-地基分层--钩子族全表--不变式--扩展指南)），但它们被 `WidgetRegistry::set_widget_attr`
  **拦截为注册表级能力位、不下发组件**，组件里不需要接。

### 11.4 B 通道 · Rust 源码组件（自绘 / 独有逻辑）

下例即仓库活样板 `huiyu-gui-example/src/view/custom_component.rs` 的 `GaugeWidget`（水平仪表盘），
**刻意只用 `Widget` 必填面 + `set_attr`/`dsl_id` 覆写**，不依赖任何内部私有基建：

```rust
use huiyu_gui::core::component::widget::widget_trait::{widget_common_attr, Widget};
use huiyu_gui::core::ui::custom_widget::{
    describe_custom_widget, get_attr_color, get_attr_float, register_custom_widget, CustomWidget,
};
use huiyu_gui::huiyu_gui_graphics::render::Render;
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component;

pub struct GaugeWidget { /* x/y/width/height/value/max/bar_color/dsl */ }

impl Widget for GaugeWidget {
    // —— 必填 7 方法，其余能力位全有默认实现 ——
    fn render(&self, render: &mut dyn Render) { /* 只读状态、只画，绝不改自身字段 */ }
    fn set_position(&mut self, x: f32, y: f32) { /* … */ }
    fn set_size(&mut self, width: f32, height: f32) { /* … */ }
    fn get_position(&self) -> (f32, f32) { (0.0, 0.0) /* … */ }
    fn get_size(&self) -> (f32, f32) { (0.0, 0.0) /* … */ }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    /// 铁律路径 ②：运行期 `{{}}` 绑定的重放入口（框架把模型最新值以字符串推回）。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "value" => self.value = parse_number(value),
            "max" => self.max = parse_number(value),
            "color" => { if let Some(c) = parse_hex_color(value) { self.bar_color = c; } }
            // 未识别属性回落公共 width/height 几何兜底
            _ => widget_common_attr(self, attr_name, value),
        }
    }

    /// 可选覆写：仅为 `dsl_id()` 自述与旧路径兼容。按 `id` 寻址不依赖它——主表命中走
    /// `WidgetRegistry` 的 `dsl_id` 索引，宿主内部件（`ScrollView` 内容 / `Tab` 页 / `Splitter`
    /// 面板 / `Dialog`、`Drawer`、`FloatLayout` 内容区）命中走宿主自持的模板 `id:` 明细
    /// （`Widget::inner_dsl_entries`），见 §11.8。
    fn dsl_id(&self) -> &str { &self.dsl }
    fn set_dsl_id(&mut self, id: &str) { self.dsl = id.to_string(); }
}

impl CustomWidget for GaugeWidget {}   // 标记 trait，零必填方法

/// 铁律路径 ①：工厂自读静态属性初值。返回 `None` = 本工厂不接这个标签（只记 debug、不告警）。
///
/// **几何也要工厂自己应用**：`create_widget` 外壳只统一收口 `hidden` 与 `set_dsl_id`、
/// **不设几何**，内置臂是在各自构造函数里吃 `layout` 的——B 通道同理，必须把
/// `layout.x/y/width/height` 写进控件，否则组件停在 (0,0) 零尺寸、实机上「槽位里看不见」。
fn gauge_factory(component: &Component, layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    let mut gauge = GaugeWidget::default();
    gauge.x = layout.x;
    gauge.y = layout.y;
    gauge.width = layout.width;
    gauge.height = layout.height;
    gauge.value = get_attr_float(component, "value").unwrap_or(0.0);
    gauge.max = get_attr_float(component, "max").unwrap_or(100.0);
    if let Some(c) = get_attr_color(component, "color") { gauge.bar_color = c; }
    Some(Box::new(gauge))
}

/// 属性元数据声明（可选但建议）+ 注册。一次注册全局可达。
pub fn register() {
    describe_custom_widget("Gauge", &["value", "max", "color"]);   // → catalog 第二来源（C1）
    register_custom_widget("Gauge", gauge_factory);
}
```

```rust
// huiyu-gui-example/src/lib.rs —— 注册时机：应用装配期 `configure()`，必须早于启动页解析
fn configure(_app: &mut huiyu_gui_core::app::app::Application) {
    view::custom_component::register();
}
```

实现者面对的能力面（`pub trait Widget: Send`，实例在注册表里的形态 `WidgetPtr = Arc<Mutex<Box<dyn Widget>>>`）：

| 类别 | 成员 | 说明 |
|------|------|------|
| **必填 7 个** | `render` / `set_position` / `set_size` / `get_position` / `get_size` / `as_any` / `as_any_mut` | 除此之外 `Widget` 全部成员都有默认实现（实测口径） |
| 交互能力位 | `is_interactive`（默认 `false`）/ `as_clickable`（默认 `None`）/ `cursor_shape`（默认 `None`） | 容器据 `is_interactive` 自动把本件纳入命中集合 |
| 命令式寻址 | `dsl_id` / `set_dsl_id`（默认空）/ `inner_dsl_entries`（默认空表，仅容器有意义） | `dsl_id`/`set_dsl_id` 为**可选**覆写，仅用于自述与旧路径兼容：主表命中走 `dsl_id` 索引、宿主内部件命中走宿主自持的 `id:` 明细，**两者都不依赖组件字段**（§11.8） |
| 绑定重放 | `set_attr(name, value)`（默认只兜 `width`/`height`） | 铁律路径 ②（§11.3） |
| **逐帧驱动** | `wants_tick()`（默认 `false`）/ `tick(now_ms) -> bool`（默认 `false`） | 覆写这一对即申领 ~30fps 节拍，见下方「自绘动画」 |
| 拖拽 | `hit_drag_item` / `drag_item_any` / `drop_index_at` / `dnd_*` 钩子族 | 按 §6.11.9 四步接入，新钩子默认关死 |
| 其余 | `set_rotation` / `get_rotation` / `is_scroll_view` | 按需覆写 |

要点：

- **工厂签名**：`type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>;`
  ——是**裸函数指针**不是闭包（因此可进全局注册表）；`Box<dyn CustomWidget> → Box<dyn Widget>` 由 trait
  upcasting 原生转换，锁纪律为「读锁即取即放拷 `fn` 指针，不跨工厂调用持锁」。
- **能免付费拿到能力**：`hidden: true` 收口、`id:` 回填、按 `id` 通配寻址（主表经索引、容器内部件经宿主明细，均零覆写）、脏矩形增量重绘、`{{}}` 绑定重放到 `set_attr`、
  经 catalog `entry("Gauge")` 可见——均无需额外接线（已有无头测钉死）。**但几何不在其内**：
  `set_position`/`set_size` 只在**布局重排**时被框架调用，首帧尺寸必须由工厂从 `layout` 应用
  （活样板 `GaugeWidget` 早期正是漏了这一步、门禁⑩已把它钉死）。
- **自绘动画（逐帧驱动钩子）**：`Widget::wants_tick()` + `Widget::tick(now_ms) -> bool` 是 B 通道
  拿 ~30fps 节拍的**唯一**正规通道（不必改 core 任何 `match` 臂、不必自建定时器）：

  ```rust
  // 活样板 `WaterRippleWidget`（水波纹进度球）：`tick` 返回 true 即被自动标脏重绘
  fn wants_tick(&self) -> bool { self.wave_speed.abs() > f32::EPSILON }
  fn tick(&mut self, now_ms: u64) -> bool {
      if self.wave_speed.abs() <= f32::EPSILON { return false; }
      let prev = std::mem::replace(&mut self.last_ms, now_ms);
      if prev == 0 { return true; }                       // 首帧只记基准，不用 epoch 算巨大 dt
      let dt = now_ms.saturating_sub(prev) as f32 / 1000.0;
      self.phase = (self.phase + dt * self.wave_speed).rem_euclid(std::f32::consts::TAU);
      true                                                 // 状态变了 → 标脏 → 本帧重画
  }
  ```

  三条语义（易踩）：① `wants_tick` **只在组件入注册表时被问一次**，故静止初值要取非 0、
  静止与否由 `tick` 自己短接（运行期把速度从 0 改回非 0 **不会**重新入表）；② `tick` 由框架的
  `LoadingTick`（~30fps）驱动，Web 平台的空闲保活标志已并入该判定，静止页不留空转开销；
  ③ `now_ms` 是真实毫秒时间戳，**按时间差算增量**，掉帧不失真。
- **第二个活样板 `WaterRippleWidget`**（`custom_component.rs`，同页 `custom_component.ui` 第三列）：
  圆形/方形水波纹进度球，属性名对齐设计器属性面板九栏（`progress` / `shape` / `wave-density` /
  `background-color` / `water-height` / `border-width` / `font-color` / `border-color` / `unfilled-color`，
  另有 `font-size` / `wave-speed` / `wave-phase` / `text` 四项微调）。它同时验证了 B 通道的三件事：
  工厂自读静态初值、`set_attr` 重放数值/枚举/颜色三类绑定、`tick` 驱动的持续自绘动画。
  注：`Render` 只提供**矩形裁剪**，圆形内的水面因此走「逐列解析求交」折返成填充带
  （见 `wave_band_points`），方形档也刻意做直角。
- **属性读取辅助与内部私有版的差异**（三处易踩，应用侧拿到的是 `ui/builder.rs` 的**公开版**）：

| 辅助 | 公开版（应用侧用这个） | `widget_trait` 内部私有版 | 实践影响 |
|------|--------------------------|---------------------------|----------|
| `get_attr_float` | 只取 `Number(v, _)` 的 `v`，**不做单位换算** | 按 `hx/dp/pt/px` 换算（`dp`=×96/160、`pt`=×96/72） | 应用侧写 `16dp` 读到的仍是 `16.0`，需换算自己乘 |
| `get_attr_color` | **只认 `AttrValue::Color`** | 额外接受 `AttrValue::String` | `color: #67C23A` 可取；`color: "red"`（带引号）**取不到**，裸写 `color: red` 为 Color 形态可取 |
| `get_attr_string` | `Interpolation` 与 `Expression`（M25 表达式）都回 `"{{原文}}"` 形态文本；`Template`（反引号）回含 `{{field}}` 的原始文本 | 不认 `Interpolation`/`Expression`/`Template`（返回 `None`） | 静态初值可能读到 `{{score}}` / `{{score * 2}}` 字面串——要么先判前缀，要么交给路径 ② |

  颜色解析全仓库唯一实现是 `ui/builder.rs::parse_color`：`#rgb` / `#rrggbb` / `#rrggbbaa` + 英文色名
  （`red`/`green`/…/`transparent`，大小写不敏感）。

### 11.5 C 路径 · 框架内置组件（五步接线）

仅当确实要新增**框架自带**组件（进 §2.1 索引表、跟官方组件同待遇）时才走这条路：

| 步骤 | 位置 | 做什么 |
|------|------|--------|
| ① 组件本体 | `huiyu-gui-core/src/component/widget/led.rs`（新建） | struct + `impl Widget`（+ 可选 `impl Clickable`） |
| ② 模块注册 | `component/widget/mod.rs` | 加 `pub mod led;` |
| ③ 标签工厂 | `widget_trait.rs` 的 `create_widget_inner` `match tag` | 新增 `"Led" =>` 分支：用 `get_attr_*` 自读静态初值（铁律路径 ①） |
| ④ 事件命中 | `widget_trait.rs` 的 `WidgetRegistry` 鼠标处理链 | 新增 downcast 分支：改状态 → 标脏 → 推 `Event`（见 §11.7） |
| ⑤ catalog 登记 | `huiyu-gui-core/src/catalog.rs` | `ATTRS` 加 `pair("Led", &[…])`；必要时补 `ALIASES` / `CONTAINERS` / `DATA_BOUND` / `category()` / `events()` |

```rust
// widget_trait.rs · create_widget_inner 的 match tag 中新增分支：
"Led" => {
    let mut led = crate::component::widget::led::Led::new(layout.x, layout.y, layout.width, layout.height);
    if let Some(on) = get_attr_bool(component, "on") { led.on = on; }
    if let Some(c) = get_attr_color(component, "on-color") { led.on_color = Some(c); }
    if let Some(r) = get_attr_float(component, "radius-ratio") { led.radius_ratio = r; }
    Some(Arc::new(Mutex::new(Box::new(led) as Box<dyn Widget>)))
}
```

> 第 ⑤ 步不是可选项：`catalog` 一致性门禁会直接报红——`every_factory_tag_is_registered`（每个 `match` 臂
> tag 必须登记）、`every_catalog_attr_is_consumed`（登记的属性必须真被工厂臂消费）、
> `every_catalog_event_is_valid`（`events()` 里的事件名必须在 `EventType::from_str` 有效集内）。
> 在 core 内可直用 `#[derive(BindableWidget)]` 自动接住路径 ②（应用侧使用限制见 §11.6）。

> 让新组件**可被拖起 / 作为落点 / 接行级或文字载荷**不在本章范围内：按 §6.11.9「接入一个新组件：四步」走——
> 能零代码就不改组件（`draggable` / `drop-target` 是注册表级能力位），确需语义才覆写 `dnd_*` / `drag_*` 钩子，
> 且**新钩子必须默认关死**（`None` / `false` / `Ignored`）。

### 11.6 参数绑定（`{{field}}` 数据绑定）与 `#[derive(BindableWidget)]`

组件侧**零额外代码**——链路全部由框架承担（三通道同一套）：

1. `.ui` 里 `value: {{score}}` 或 `value: {{score * 2 + 10}}` → 视图注册时登记 `attr_bindings`
   （widget_id → 属性名 + **绑定原文**；排查可开 tracing debug 看 `Registered binding` /
   `Applied attr binding` 日志）。
2. 每次 `#[callback]` 方法执行完毕，框架自动跑 `apply_attr_bindings_min`：按**字段值快照**只重放
   变化字段的绑定，取值仍经 `#[view]` 宏生成的 `get_field(...)`（字符串）+ `interp` 求值
   （全量 `apply_attr_bindings` 只剩视图注册 / 建窗注册 / `UpdateRegion` / `SyncViewData` 四处入口，
   resize 与热重载的整树重建另走内联重放，口径见 §6.12.4）。
3. 对目标组件调用 `WidgetRegistry::set_widget_attr(id, "value", "82")` → `Widget::set_attr("value", "82")`
   → 组件回写字段；该函数同时**自动标脏**（`dirty_widgets.insert(id)`；Label 文本未变不标脏、
   `text` 变化则置 `needs_full_render`）。顶层查不到时还会穿透 ScrollView / Splitter / Dialog / Drawer /
   FloatLayout 的内层。

`#[derive(BindableWidget)]`（生成 `set_bound_attr`，匹配规则见 `huiyu-gui-macros/src/lib.rs`）：

| 规则 | 说明 |
|------|------|
| 类型白名单 | `f32/f64/bool/String/Color/ColorStyle` 及各 `Option<…>`、全部整数类型；白名单外类型的字段自动跳过 |
| 名称匹配 | 字段原名 + 蛇形转 kebab 双拼法（`radius_ratio` 同时匹配 `radius_ratio` 与 `radius-ratio`） |
| `#[bind("别名")]` | 追加 DSL 属性名别名（如 Badge 的 `badge_type` ↔ `type`） |
| `#[bind(skip)]` | 显式排除某字段不参与绑定 |
| 自动跳过 | `x/y/width/height`（几何归布局系统管；`width: {{w}}` 这类**布局绑定**走独立 layout_bindings 通道触发重排，组件无需处理） |

> **应用侧用派生宏的前提**：宏展开码写死了 `::huiyu_gui_core::` 绝对路径。因此只依赖门面 `huiyu-gui` 的
> 工程需额外**直接依赖 `huiyu-gui-core`** 才编得过；否则就像活样板 `GaugeWidget` 那样**手写 `set_attr`**
> （本例中 `parse_number` 还要自己容忍 `"37"` / `"37px"` 这类回投形态）。

> `Vec<T>` 数据集绑定（`data: {{list}}` / `options: {{opts}}`）依赖 List/Table/Select 等组件的
> 专用接收通道（`set_list_data_any` 等），自定义组件首期建议只绑标量属性；确需列表型再参照
> `list.rs` 实现。视图侧 `Vec` 元素类型需 `#[derive(FieldAccessor)]`（`#[view]` 宏对每个 `Vec`
> 字段生成同步代码的硬性要求）。

### 11.7 事件与回调

- **事件名全集**由 `EventType::from_str`（`huiyu-gui-core/src/event/event.rs`）定义：`click` /
  `contextmenu` / `mousedown` / `mousedrag` / `mouseup` / `mousemove` / `mouseenter` / `mouseleave` /
  `doubleclick` / `wheel` / `dragstart` / `dragover` / `drop` / `dragend` / `focus` / `blur` / `change` /
  `sizechange` / `input` / `clear` / `select` / `triggered` / `filter` / `confirm` / `cancel` / `close` /
  `add` / `validate` / `time` / `ended` / `scroll` / `image` / `link` / `keydown` / `keyup` /
  `globalkeydown` / `globalkeyup` / `load` / `message` / `navigate` / `titlechange` / `evalresult` /
  `historystate`。`.ui` 里 `@xxx` 的 `xxx` 必须在该表内；**新增事件类型 = 扩 `EventType` 枚举 + `from_str`
  映射**，无需动其他登记处（但若进 catalog 的 `events()`，会由门禁④校验名字有效性）。
- **登记是通用的**：主递归对任意属性名 `attr_name.starts_with('@')` 一律收进
  `callback_handlers: (widget_id, EventType) → handler名`，**与组件是否内置无关**；`@globalkeydown` /
  `@globalkeyup` 额外登记全局快捷键表。所以自定义组件写 `@click: "xxx"` 不会报“未知事件”。
- **派发链**：

```
组件鼠标处理分支推 Event
  → WidgetFactory::dispatch_event（按 (widget_id, event_type) 查 handler 名）
  → view.handle_callback("toggle_led", &event)（#[view] 宏生成的路由）
  → View 的 #[callback] 方法执行
  → 自动 apply_attr_bindings / apply_layout_bindings（模型 → 组件回推，见 §11.6）
```

- **三通道怎么“推事件”差别很大**（诚实边界，别踩）：

| 通道 | 能直接用 `@click` 等交互吗 | 做法 |
|------|--------------------------|------|
| **A 通道** | ✅ 可用 | 三种接法可同时使用（详见组件文档 [`custom_component.md`](huiyu-gui/documents/zh/custom_component.md)「回调声明」节）：① 模板体内置元素上写 `@event: "handler"`，展开后走现成派发链（handler 需在使用处 View 存在，多实例路由同名 handler 区分不了实例）；② **回调形参**（推荐，对标 QML `onClicked`）：形参收 handler 名——`onTap: ""` + 体内 `@click: {{onTap}}` + 使用处 `onTap: "score_up"`，`@` 前缀属性同样参与形参替换（core 门禁⑬）；③ 使用处 tag 上直写 `@click: "handler"`，与非形参属性一同**透传插回实例根**（core 门禁⑭） |
| **B 通道** | ✅ 已接通（交付） | 组件自身覆写 `is_interactive()` 能力位 + `on_mouse_press`/`on_mouse_release`/`on_mouse_hover` 三通用钩子后，注册表以本组件 id 派发 `@click` 回投声明处 handler（按下即派发、恒消费返 `true`；容器内命中由容器代转）；活样板 `GaugeWidget`（example 门禁⑪–⑬，`ScrollView` 内同验） |
| **C 路径** | ✅ 可接（框架内部） | 在 `WidgetRegistry` 鼠标命中链（`handle_mouse_down` 的 `as_clickable` 分支群）为自己的组件加 downcast 分支，三步收尾——改状态、标脏、推事件 |

```rust
// 仅 C 路径（组件在 core 内）适用：
if let Some(led) = w.as_any_mut().downcast_mut::<crate::component::widget::led::Led>() {
    led.on = !led.on;                                                            // 1. 改状态
    self.dirty_widgets.insert(*id);                                              // 2. 标脏 → 增量重绘
    events.push(Event::new(EventType::Click, *id).with_value(led.on));           // 3. 派发 @click，value 带最新态
}
```

- **伪类 `:hover` / `:pressed` / `:active`**：对 A 通道模板内的**内置组件**肯定生效（展开后就是内置件，
  伪类表里的形参槽位同样被替换）；对 B 通道自研组件（已交付）：伪类色由工厂经
  `get_pseudo_color(component, "hover", "background-color")` 自读，框架不做通用兜底、未声明即 `None`，
  状态跃变由组件自己的 `on_mouse_press`/`on_mouse_hover` 钩子维护（活样板 `GaugeWidget`）。
- **事件载荷约定**（`Event` 结构，`event.rs`）：当前值放 `value`（View 侧从 `event.value` 取，`Value` 支持
  `as_str()` 等，亦可经 `Event::text()`）；列表型交互另填 `item_index`（落点索引）/ `source_index`（起拖原索引）/
  `item_data`（显示文本）/ `item_data_any`（整行数据，回调参数可 downcast 回具体结构体）。
- **交互能力自述**：覆写 `Widget::is_interactive() -> true`，`ScrollView` / `Tab` 等容器会据此把本组件
  自动纳入命中集合（现由 `scrollview.rs` 消费）；纯展示组件保持默认 `false`，避免抢占子件点击。其余能力位
  （`as_clickable` / `cursor_shape` / `hit_drag_item` / `dnd_*` 等）全有默认实现，按需覆写。
- **重绘契约**：状态变化只走事件/回调路径（`render` 内禁改状态）；若命中区或覆盖范围发生增减（如高亮
  扩散），追加 `self.needs_full_render = true` 擦除旧像素（参照 Pagination / DatePicker 的做法）。

### 11.8 视图侧完整用法与命令式访问

```qml
// assets/ui/ac/custom_component.ui（节选）——两通道共用一个模型字段 score
ScoreCard { width: match_parent height: wrap_content title: "动态分数" score: {{score}} accent: #E6A23C }
Gauge     { width: match_parent height: 84px          value: {{score}} max: 100     color: #67C23A }
Gauge     { width: match_parent height: 84px          value: 66         max: 100     color: #F56C6C }
```

```rust
// huiyu-gui-example/src/view/custom_component.rs（节选）
#[view("ui/ac/custom_component.ui")]
pub struct CustomComponentDemo {
    pub score: String,   // A 通道当形参实参透传、B 通道经 set_attr 重放，两路都跟着它变
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CustomComponentDemo {
    async fn on_create(&mut self) { self.score = "72".to_string(); }

    #[callback]
    async fn score_up(&mut self) { /* … clamp 0..100 */ }
}
```

命令式访问（无需任何组件代码）：使用处写 `id: "my_gauge"`，门面 `with_widget_by_id` 即可命中——
主注册表内走构建期 `dsl_id` 索引，宿主内部件（`ScrollView` 内容 / `Tab` 页 / `Splitter` 面板 /
`Dialog`、`Drawer`、`FloatLayout` 内容区）走宿主自持的模板 `id:` 明细，**任何 tag、在任何位置
都只要写 `id:`**；自定义组件如果需要 `dsl_id()` 自述，可加 `dsl: String` 字段并覆写 `Widget::dsl_id` /
`set_dsl_id`（`create_widget` 外壳会在 `id:` 存在时统一回填，**三通道免费享用**，但不影响命中）：

```rust
// 命中后框架自动标脏，无需手动请求重绘
global_api::with_widget_by_id::<GaugeWidget, _>("my_gauge", |g| { /* 读写 g */ });
global_api::with_widget_by_id_in_view::<GaugeWidget, _>(view_id, "my_gauge", |g| { /* … */ });
```

> **自定义组件的对外契约就是「使用处 `id` + `{{}}` 绑定 + handler 名字符串」三件**：A 通道回调的
> 三种接线见 §11.7 与组件文档「回调声明」节；带载荷的自定义 `signal` / 方法级对外 API（QML 的
> `function`/`signal` 语义）本期不做，已在 Roadmap M22「本期不做」登记。

### 11.9 编译、验证与当前边界

- `.ui` 文件在**编译期烤入**二进制（`#[view]` 生成 `include_str!`）：改了 `.ui` 而同轮未改该包任何 `.rs` 时，
  cargo 不会重编，须 `cargo clean -p <包名>` 强制重烤。
- DSL 双引号字符串**不支持转义引号**（`"[^"]*"` 正则解析），属性值内不得内嵌 `"`。
- **验证顺序**：`cargo build -p huiyu-gui-core` → `cargo test -p huiyu-gui-core`（含 catalog 一致性门禁）
  → 在 `huiyu-gui-example` 加样例页跑通显示/交互/绑定三态 → 纯逻辑（属性解析、状态机）补单元测试。
- 已有无头门禁计数：A 通道 14 测（模板命中实例化 / 形参两级查找 / 默认值兜底 / 两次展开 id 不相交 /
  循环定义不死循环 / `Component` 块不进布局 / 未知 tag 告警 / 复合嵌套逐层展开 / **回调形参替换** /
  **使用处 `@event` 透传实例根** 等）、B 通道 6 测（注册命中
  实例化 / `id:` 回填 / `hidden` 收口 / 内置拒覆盖 / 同名覆盖与双通道不串扰 / **`tick` 钩子由注册表驱动**）、
  catalog 第二来源 3 测（⑥–⑧）、示例页 13 测（双通道 DSL 齐备 / 工厂与 catalog 可见 / 工厂自读静态初值 /
  `set_attr` 重放三类值 / `tick` 相位推进与归一 / 水面顶点不溢出轮廓 / 默认色对齐参考面板 /
  **工厂必须应用 layout 几何** / 组件自身 `@click` 与伪类声明 / 伪类色工厂自读 / 鼠标三钩子态跃变）。
- 实机验收（`tools/drive.ps1` 截图取证）：水波纹球在位、随 `score` 联动升降、形状与波动开关按钮生效；
  波动关闭后经「最小化→还原」强制全量重绘帧，球体区域**像素级不变**（证明 B 通道组件在全量与增量
  两条渲染路径下都被正常绘制）。
- **余项状态（2026-11-09 路线图全量关闭后，写代码前先看这里）**：

| 项 | 状态 | 出处 |
|----|------|------|
| B 通道组件**自身**写 `@click` 的回投 | 已交付（`is_interactive` + 三通用钩子，example 门禁⑪–⑬钉死）；整页实机走查随 2026-11-09 路线图关闭结清 | Roadmap |
| 伪类 `:hover` / `:pressed` 对非内置组件生效 | 已交付（工厂 `get_pseudo_color` 自读 + 钩子自维态，门禁⑫/⑬） | Roadmap |
| `ScrollView { MyThing {} }` 等内容槽内自定义 tag 的可点可滚集成测 | 结构已覆盖；实机走查随 2026-11-09 路线图关闭结清 | Roadmap |
| 设计器消费面（工具箱读 `custom_entries()`、属性面板按形参表出条目） | 数据面已就绪；消费面转常设入口（随 2026-11-09 路线图关闭，不挂账） | Roadmap |
| 跨文件的模板级联加载、组件库 crate 化与版本化、`signal`/方法级对外 API、属性继承与 `required property` 校验、命名空间前缀 | 本期不做（已登记） | 已登记边界 |

### 11.10 运行期态自述钩子（整树重建不丢态）

**要解决的问题**：`WidgetFactory::build_widgets_for_view_sync` 会 `widget_registry.clear()` 后按 DSL 重烘
一整树**全新实例**，触发点比想象得多——resize / 最大化还原 / 热重载 / 导航内联换页，以及**任何走到整树
重建的属性变更**（例如点选后回调里改了某处 `hidden:`）。于是「只活在当前实例里、既非模型字段也非 DSL
静态初值」的运行期态必然归零，表现为一律**弹回初值**：Splitter 折叠弹回展开、Collapse 弹回全展开、
DatePicker 清空选值、Table 行序/勾选/高亮全丢、Tab 弹回第一页、Input 光标弹回行首。

此前这件事由工厂里**十几对手写** `get_all_*` + `restore_*` 完成，每加一个有状态组件就要去工厂加一对，
漏加即丢态；更糟的是每对各自维护一份「下钻哪几种容器」的白名单，覆盖面极不一致（典型：
`get_all_stacked_selections` 只扫顶层 ⇒ 嵌在 Splitter 面板里的静态 DSL Tab 选中页**必丢**）。
改为**组件自述 + 一条通用递归**（该对已删除，`TabControl` 选中页改走钩子）：

```rust
// huiyu-gui-core/src/component/widget/widget_trait.rs —— Widget trait（三钩子全有默认实现）
fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> { Vec::new() }   // 容器：无条件交出全部内部子件
fn runtime_state_snapshot(&self, _bound_attrs: &[String]) -> Option<RuntimeState> { None }
fn restore_runtime_state(&mut self, _state: RuntimeState) {}            // 回注：自行 downcast
```

`RuntimeState = Box<dyn Any + Send + Sync>`（类型擦除，故载荷字段**不受「绑定宏类型白名单」限制**，
`Vec` / `HashSet` / 元组 / `Option<元组>` 都能带）。递归只有一条口径：
`WidgetRegistry::collect_runtime_states`（深度优先，容器经 `child_widget_entries` 下钻）抓取、
`apply_runtime_states` 回注，回注时顶层未命中就走**同一条**递归 `find_widget_deep`——「抓得到却放不回去」
在结构上不可能出现。工厂侧只在重建前抓一次、在末尾回注一次，**新增组件/容器时工厂零改动**。

- **认领铁律：已有 `{{}}` 通道者绝不进快照**。快照入参 `bound_attrs` 是本件在 DSL 里声明了绑定的
  **目标属性名**清单（工厂由重建前那张 `attr_bindings` 折出）。绑定重放发生在回注**之前**，凡归模型所有
  的态（`Input.text`、`Pagination.current`、`Table.selected-row` …）若再塞进快照，回注就会拿重建前的旧值
  **盖掉模型刚推下来的新值**——这是本机制唯一能自己引入的回归，判据必须按属性名逐条问 `bound_attrs`
  （组件里普遍写成 `unbound("sort-column")` / `bound("text")` 闭包）。
  反过来，`BindableWidget` 宏只认 `f32/f64/bool/String/Color/Option<这些>/各整数`，`Vec` / `HashSet` /
  `Cell` / 元组**压根没有绑定通道**，这些才是必须靠钩子搬的「硬缺口」，实现里恒认领。
- **无态则不交载荷**：各件的 `runtime_state_snapshot` 先过一道 `is_idle()`（未折叠 / 未选值 / 未排序 /
  无编辑痕迹 ⇒ 返 `None`），避免为绝大多数「一生没被交互过」的实例多付一次回注与标脏。
- **载荷类型不符静默忽略**：`restore_runtime_state` 一律 `let Ok(st) = state.downcast::<XxxRuntimeState>()
  else { return }`。热重载可能把某处换成了别的 tag，旧载荷与新实例无关——panic 或强行套用都比「保持
  DSL 初值」更糟。件在新树里彻底不存在（被删）同样静默丢弃。
- **条数/尺寸变化取交集并钳制**：面板数变了按 `resize`+`truncate`（Splitter）、页变少了靠
  `select_page` 的越界自保（Tab）、文本变短把 `cursor`/`selection` 钉回字符数以内（Input）、行集变了把
  已回注的纵向偏移钳到新 `max_scroll_offset`（Table）。
- **按 key 寻址、下标不入库**（Table）：`data` 的行序会随排序/分组/树展开而变，按下标搬运会与重建后的
  新序错位，故勾选与选中都以 `TableItemData::key` 为凭据 `position` 找回下标（与 `tree_expanded` /
  `collapsed_groups` 本就按 key 存储同口径）。**同 key 的多行本就不可区分**（只会复位到首行），故快照里
  对 key 集 sort + dedup，载荷语义即「已勾选 key 的集合」，也不再受 `HashSet` 迭代序影响。
- **集合类态以「快照权威」整体替换，不与 DSL 初值并入**（Table 的 `tree_expanded` / `collapsed_groups`）：
  典型分歧是 DSL `expand-all: true` 下用户手动折叠——旧实例已把隐式全展开物化成显式集合，回注须同时关掉
  隐式标志，否则被折叠的节点会重新撑开。**已知边界**：`expand-all` 下折叠掉**所有**分支会得到空集，与
  「从未动过」不可区分（组件不记 DSL 原始标志），此时保持重建后的 DSL 初值。
- **瞬态与跨件态刻意不认领**：`is_pressed` / `is_hovered` 是指针瞬态（重建后无意义）；`is_expanded`
  （DatePicker 下拉面板）**故意不回注**——面板是 Overlay，旧面板矩形与单元格编码已随旧实例销毁，只把
  展开标志置上会画出一个「看得见但点不动」的面板。

**已接入清单**：

| 组件 | 载荷 | 认领条件 |
|------|------|----------|
| `Button` | `is_clicked`（`:clicked` 态） | 恒认领；`is_active` 走 active-group 独立对（见下）、`is_pressed`/`is_hovered` 不搬 |
| `Collapse` | 各 `CollapseItem` 的 `is_expanded`（`Vec<bool>`） | 恒认领（无绑定通道）；全展开 = 初值则不交 |
| `DatePicker` | 选值（单选/范围两端）+ 面板浏览年月 + `display_text` | 恒认领——`year/month/selected_day` 是 `#[bind(skip)]`、`range_start/end` 是元组，**一个绑定通道都不存在** |
| `Input` | 光标 / 选区 / 横向偏移 / 焦点 / 获焦时文本快照 / IME 预编辑 / 密文显隐 | 除 `password_revealed` 外均须**未绑 `text`/`value`**（`text` 还须非空才认领，未绑定时文本本身也得搬否则回退占位值） |
| `Splitter` | 逐条折叠侧 + 折叠前比例快照 | 恒认领（`collapsed` 是 `#[bind(skip)]` 且 `set_attr` 不认）；`boundaries`（拖定比例）仍走 `get_all_splitter_ratios` |
| `TabControl` | 选中页 + 分屏 pane 选中页 | 恒认领；数据驱动页仍走 `restore_data_tab_pages`，本钩子只管索引 |
| `Table` | 排序列与方向 / 分组列 / 选中行 / 勾选集 / 折叠组 / 树展开集 | 前三者须**未绑** `sort-column`/`group-column`/`selected-row`（三者中只有 `selected-row` 有下发通道，且直到后来覆写 `set_attr` 才真实存在，此前那句「须未绑」只是注释里预留的白名单；另两者既未登记 catalog 也全仓零消费点，写 `{{}}` 只会连带让快照不认领、属性本身不生效——已知边界）；后三者是 `HashSet`，恒认领 |
| 容器 `child_widget_entries` | —— | `Splitter` / `TabControl` / `ScrollView` / `Dialog` / `Drawer` / `FloatLayout` 已覆写 |

**仍走独立手写对的例外**（各有硬性不适配理由，勿「顺手统一」）：

| 态 | 为什么不走钩子 |
|----|----------------|
| `active-group` 选中项 | 记的是 **`(group, active-value)`** 而非 widget id（**跨件**组态）；逐件自述会在同组成员间互相清零 |
| Tab 数据驱动页集 | 载荷是 `Vec<TabDynamicPage>` 且必须**先于**选中索引回注，与 `restore_data_tab_pages` 同一原子步骤 |
| Tree 展开/选中、Select 选中与选项、SpeedDial 显隐、滚动偏移、Splitter 比例、Video 播放态 | 已有 `set_*`/`get_all_*` 门面且带副作用（Video 要重载引擎并 seek 续播，`restore_runtime_state` 签名里拿不到新实例的引擎句柄语义） |

回注顺序是**约束**而非风格：`restore_data_tab_pages` → `restore_active_selections` → Tree → SpeedDial →
滚动偏移 → Splitter 边界 → **`apply_runtime_states`** → Video。三条理由：① 选中索引要钳到已回填好的页集；
② 折叠标志须与折叠后的边界同帧到位，否则箭头指反；③ 钩子跑在 `{{}}` 绑定重放与数据回填**之后**，
不与绑定下发抢顺序。

**扩展四步**：

1. 新增**有状态组件**：定义 `pub struct XxxRuntimeState { … }` → 覆写 `runtime_state_snapshot`（先查
   `bound_attrs`、再判 `is_idle`）与 `restore_runtime_state`（downcast 失败即 `return`）→ 补一条
   「改态 → 快照 → 灌进全新实例 → 断言态存活」的 roundtrip 单测。**工厂与注册表都不用改**。
2. 新增**容器**：覆写 `child_widget_entries` 无条件交出全部内部子件 `(id, ptr)`（含不可见的页/面板，
   常与 `inner_widget_entries` 同源直接转发）。漏覆写的后果是该容器**内部**所有组件的态静默不搬。
3. 别把已有绑定通道的属性加进快照；要搬的是「组件自己偷偷改、模型永远不知道」的那部分。
4. 需要视觉变化时不必自己标脏——`apply_runtime_states` 回注后统一 `dirty_widgets.insert(id)`，
   整树重建末尾另有 `request_full_render()` 兜底。

**验证**：`widget_trait.rs` 的 `mod tests` 用 `StateProbe` 钉死三条递归契约（子件不进主注册表也必须被抓到
且按各自 `bound_attrs` 下发 / 回注能沿递归放回并标脏 / 未知 id 与外来载荷静默忽略）；七个组件各有
roundtrip 单测（含「绑定在场则不认领」「条数变少不越界」「同 key 塌到首行」等负例）；端到端不挂工厂级测
（`build_widgets_for_view_sync` 需全局 view registry 夹具），由 `scripts/verify_rail_overlay.ps1` 实机闸门承担
（截图像素基线，见 §3.8 常驻导航层）。

---

## 12. Roadmap

完整路线图唯一维护在 **[huiyu-gui/roadmap/Roadmap.md](huiyu-gui/roadmap/Roadmap.md)**。**当前在册章节（2026-12-05 清理批次后共 13 章，同日新增 M104 ⇒ 14 章，2026-12-06 再新增 M105 ⇒ 现 15 章）**：
**M101 · CPU / GPU 双链路性能瓶颈评估与优化路线**（P1，2026-12-04 立项；在册 `[ ]` 的口径是「判据全项闭合」而非「做过一次实验」）、
**M102 · 提交面优化**（2026-12-05 立项，基线与优化轮 1 已交付，余 `HYGUI_PAR_RASTER` 自适应默认档等待办）、
**M103 · 回测期暴露的框架与工装缺口**（2026-12-05 自 M90 摘出的 6 条**真实缺口**，不随授权结清）、
**M104 · 流媒体接入（拉流渲染 / 摄像头推流）**（P2，2026-12-05 立项，**框架不做编解码、不做协议栈**（用户定案），登记「接帧契约（NV12 + GPU 色转）/ 交帧即刷 / 拉流样例 / 采集帧出口 / 载体定案 / 端到端延迟实测」**六条待办**；立项时的第七条 **S1（GPU 纹理陈旧命中，已实测复现的画面正确性缺陷）已于 2026-12-06 交付并归档** → [RoadmapFinished · M104 S1](huiyu-gui/roadmap/RoadmapFinished.md#m104--流媒体接入s1-gpu-纹理陈旧命中修复2026-12-06-交付已交付部分)，M101·G5 未被顺带销项；实测与取证原见仓根一份流媒体建议文档，该文档已于 2026-12-08 删除 ⇒ 现以归档章为唯一出处）（[章](huiyu-gui/roadmap/Roadmap.md#m104--流媒体接入拉流渲染--摄像头推流p22026-12-05-立项)）、
**M105 · 独立呈现面（视频 / 摄像头帧的流层旁路）**（P1，2026-12-06 依用户指令「PresentSurface 方案，实现支持」立项并**同日交付 P0**：能力挂在 `PresentSurface::stream_hub`（**不是** `Render`），层自持 ring 纹理、present 时在 swapchain 上与 UI 画面合成一次，其余五后端走 trait 默认 `None` ⇒ 零改动且 `None` 即能力探测；**这不是硬件视频层**（backbuffer 未定义 ⇒ 只要提交仍须整幅重建可见画面），「独立」落在**纹理所有权 + 更新相位 + 绕过 UI 光栅通道**三点上。P0 与同批的接帧降本（原登记为「§10 步 1」：纹理复用池 + 零拷贝，⇒ **M101·G5 转 `[~]`**）已归档 → [RoadmapFinished · M105 P0](huiyu-gui/roadmap/RoadmapFinished.md#m105--独立呈现面流层p0-已交付部分2026-12-06-交付)，余 A1–A4（生产者直写纹理 / `below` 层自动打洞 / DSL 绑线与 `Camera`·`Video` 接线 / 多窗·高 DPI·多层真机复测）；**无头用例、三处负对照与四轮真机读数只登记在上面那一个归档章内**，Roadmap 只留指针、原仓根实测文档已于 2026-12-08 删除）（[章](huiyu-gui/roadmap/Roadmap.md#m105--独立呈现面视频--摄像头帧的流层旁路p12026-12-06-立项并同日交付-p0)）、
**M31 · 数据密集视图基座**（2026-11-21 交付 D1-D5：`component/virtual_view.rs` 成为全仓「滚动偏移 → 该渲染哪几行」的**唯一算式**，List / Tree 行循环上界改走该区间，**D4 新增 `GridView` 模型驱动网格、D5 为 `List` 接上排序过滤代理**；余判据 3·4·6 与 `GridView` 四项已登记缺口）、
**M32 · 通用手势识别层**（待开工）、**M34 · 样式与视觉能力补齐**（待开工）、
**M35 · 文本能力补齐**（2026-11-13 交付 P1/P2/P4，P3 RTL/bidi 因「零 C/FFI」铁律阻塞拆期）、
**M36 · 应用级能力补齐**（2026-11-13 交付 N1/N2/N4，N3 托盘 / 通知同受该铁律阻塞）、
**M40 · 常驻层按窗口实例化（rail per-window）**（P2，W5 三条对外语义未拍板不得开工）、
**M41 · 运行期态自述钩子**（2026-11-15 交付 R1，整树重建不丢态，见 §11.10，余 R2/R3 待迁评估）、
**M43 · Dropdown 下拉菜单**（2026-11-16 交付 D1-D7 一期，余 X1-X8 偏差与两处半成品）、
**advice 驱动批次（外部 ecg-mis 台账 · M44–M69）**（第二批已交付 + 真机走查已取证 + §31 衍生两缺口已修，余台账编号对账与业务侧回退收尾），
以及批次总章 [对照 QML 盘点立项批次（M26–M37）](huiyu-gui/roadmap/Roadmap.md#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工)。
**M29 · 布局能力补齐已于 2026-11-20 整章关闭**（G0/G1/G1b/G1c/G3 于 2026-11-11 交付归档，G2/G4/G7 于 2026-11-13 交付、G1b 余项同批补齐，**G5** 由用户拍板「不做」、**G6** `opacity` 于 2026-11-20 按「全量覆盖（含内层件独立生效）」交付 ⇒ G0–G7 十档全清，归档见 [RoadmapFinished · M29 第三批与整章关闭](huiyu-gui/roadmap/RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)）；
M26 / M27 / M28 / M29 / M30 / M33 / M37 / M38 / M39 / M42 / M90 等其余各章均已关闭，逐条一行链接见 Roadmap.md 文末
**[已关闭里程碑（指针）](huiyu-gui/roadmap/Roadmap.md#已关闭里程碑指针)**。

> ⚠ **2026-12-05 授权结清口径**（Roadmap.md 维护规则第 7 条）：本批将 Roadmap.md 内**全部 `[~]` 真机 / 回测待验项按用户显式授权视为通过并结清**；
> 这是**非真机取证结论**、本轮未取得任何新读数，结清**不等于「已验证通过」**，后续复现的问题按**新 bug 重新立项**（本批即据 M90 摘出 6 条已证伪缺口另立 M103）。

上述各条**已完成正文一律依维护规则第 4 条移入 [RoadmapFinished.md](huiyu-gui/roadmap/RoadmapFinished.md)**（`[~]` 真机待验项默认留在 Roadmap.md，仅在用户显式授权时方可随章结清归档，见上条口径）⇒ Roadmap.md 各章只留触发来源、未完成 `[ ]` 项与「边界与不做」；
**M25 · 表达式绑定与字段级最小回灌**已于 2026-11-13 关闭，整章归档
[RoadmapFinished · M25](huiyu-gui/roadmap/RoadmapFinished.md#m25--表达式绑定与字段级最小回灌p1已关闭2026-11-13)；
2026-11-10 同日按用户指示将「对照 QML 盘点」的 P0–P3 全档与布局能力
整批登记为 **M26–M37**，判据已定、开工顺序待点名（**M29 已被点名，并于 2026-11-20 十档全清整章关闭**，**M27 已于 2026-11-20 交付**），批次内已无「未拍板不得开工」的前置项（**M30 / M37 / M28 已于 2026-11-20 明确不做**，三章整章作废归档）；
2026-11-09 曾按用户指示将当时全部里程碑关闭）；已完成基线、各里程碑全记录与余项销项明细
（[2026-11-09 全量关闭记录](huiyu-gui/roadmap/RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)）
归档于 **[RoadmapFinished.md](huiyu-gui/roadmap/RoadmapFinished.md)**；里程碑概览：

- **M1–M4（P0–P2）**：iOS 集成、触摸事件接通、平台能力补齐、组件体验与主题、渲染与文本、工程质量
  —— 已全部处理完毕，归档于 RoadmapFinished「已完成基线」表
- **M5 · 生态**：已关闭——文档站点与 Chart 三轮扩充（19 种）完成；设计器升格为 M9，图表扩充转常设入口
- **M6 · 平台扩展（P2，已关闭）**：Android 真嵌 WebView 全链路（JNI 直嵌 + 白屏根因修复 + 桌面 Html
  回归取证）已交付；真机安装验收为环境阻塞（非代码缺口）、iOS 真机为平台硬缺口，随 2026-11-09 关闭销项
- **M7 · Html/WebView 组件完善**：已关闭（仅 Android 真嵌项移入 M6）
- **M8 · Scene3D（P2，已关闭）**：两档能力 + 渐变天空 IBL（C4）+ 方向光阴影（C3）
  + 射线拾取与实体级 `@click`（D3）+ 法线贴图与 metallic-roughness 贴图（B3，TBN 多纹理槽）
  + 命令式 API 与实体数据绑定（F4，三层 with_scene3d_by_id + 顶层 `{{field}}` 广播）
  + 实体变换动画（E1，PropertyAnimation 拓展 5 个 3D 变体）
  + z-order 可控双层合成（F2，blit 预乘 alpha 混合 + 2D 打透明洞使 3D 穿透）
  + 多窗口健壮性（F5，视口收集器按 window_id 路由，window_id 流经 Render 单源）
  + 可选 MSAA 与分数缩放折算（G2/G4：`msaa: 1|4` 双管线 + resolve 降级；`physical_size`/`visible_scissor`
  单源化并修正高 DPI scissor 越界）已交付并归档（第十一档）；实机取证也已归档（第十二档）：
  **G2 后端矩阵**（`WGPU_BACKEND` 已接通：Vulkan/DX12 全绿，GL 下 Scene3D 因 naga 不支持 depth
  `textureLoad` 整体不可用）→ **G2 关闭**；**G4 实机 200%** rect→物理与 scissor 折算精确无越界；
  G4 分数缩放真机回归随 2026-11-09 关闭结清，E3 glTF 骨架动画维持不做
- **M9 · DSL 可视化设计器（P2，已关闭）**：`.ui` 所见即所得编辑器——反解与元数据基座、
  编辑器核心、无损往返与代码生成、工程化接入四大域。**验收范围内代码全部交付并进常驻门禁**（designer 全量 98 测绿）：
  无损引擎 A1 无损 CST（`ui/tree/ast.rs`，ac/*.ui 字节级 diff-free）/ A2 catalog（`core/catalog.rs`，71 组件 + 5 一致性门禁）/
  A3 模板索引 / C1 规范化不动点 / B4 命令栈 undo-redo / C2 ViewModel 骨架 / B1 命中反查引擎（`ui/tree/hitmap.rs`）；
  编辑器主线 **B1 画布（含选中框 + 8 向把手高亮，余项经 装饰型 Overlay 关闭）/ B2 组件树 / B3 属性面板 /
  B5 布局直操 / C3 实时预览运行模式 / D1 载体 / D2 工程视图 / D3 最小闭环往返无损全部交付**；
  **F 设备调试工作台**五大能力（F1 设备自动发现 / F2 实时 logcat / F3 一键打包→安装→启动 / F4 截屏预览 /
  F5 运行期内容视图独立顶层窗）亦已交付（F3/F4 以 AVD 真机取证）。
  各 GUI 交互项随 2026-11-09 关闭结清，F6 与 E 边界转常设入口；逐项销项见
  [2026-11-09 全量关闭记录](huiyu-gui/roadmap/RoadmapFinished.md#2026-11-09-全量关闭记录roadmap-剩余里程碑全部关闭)
- **M10 · 路径与滑动交互组件（P2）**：PathAnimation 路径动画、PathLayout 路径布局、
  SwipeLayout 滑动操作容器、BehaviorAnimation 行为联动动画四新组件
- **M11 · Tab 组件增强（P1，已关闭）**：标签项自定义 DSL 模板、`tab-position` 四方位、
  命名内容模板池 + `type` 键数据驱动动态页，及 `×` 关闭按钮命中缺陷修复
- **M12 · Web 字体外置与呈现层遗留成本（P2，已关闭）**：字体字节多份驻留、明文分发阻塞首屏、
  缺字体诊断前置、`present_rgba` 默认实现告警、clip 遮罩剩余成本——字体外置使 wasm
  26.7MB→7.9MB 带出的五项代价，均非阻塞；五项代码/单测已全部交付且拿到运行时实测，
  整章已归档（强制 GC 后 JS 堆 64.4→45.1MB、双窗口取数恒为 1、首屏 26.98→14.26MB(br)、
  空清单首条报错即根因、遮罩命中率 98.9%）；仅剩非阻塞的逐帧节奏基线（需可见前台浏览器跑探针页）
- **M13 · USB 设备接入（P2，已交付·仅桌面）**：`Usb` 静态门面 + `platform::UsbOps` 能力槽，
  桌面 `nusb` 后端 = 枚举 + 句柄 + bulk/中断读写 + 2s 轮询热插拔；Web WebUSB / Android UsbManager /
  iOS 按方案明确不做（文档 [`usb.md`](huiyu-gui/documents/zh/usb.md)、示例 `ac/usb`）
- **M14 · 麦克风直播能力与网络详情（P1，已交付）**：软静音与软件增益、推送式 PCM sink、采集时间戳、
  `open_with` 参数化与切设备、网络只读详情（网关/DNS/DHCP/MTU/MAC）+ 快照缓存 + 计费网络判定；
  网卡改 IP 与推流协议栈明确不做（文档 [`microphone.md`](huiyu-gui/documents/zh/microphone.md) /
  [`network.md`](huiyu-gui/documents/zh/network.md)）
- **M15 · 拖拽体系与类 IDEA 交互（P2，已关闭）**：拖拽事件族（`@dragstart/@dragover/@drop/@dragend`）
  与注册表拖拽总线基座（A 组）、List/Tree/Table 行拖拽重排 + Tab 四缘分屏 + 桌面文件拖入 +
  四个文本控件（TextArea/RichEditor/Input/Code）的文字选区拖拽（B 组）、容器内层子件能力位登记 +
  设计器组件箱拖入画布 + 项目树拖入标签条 + 可停靠面板把手（C 组）**已交付**；
  后续增强两批（B1 拖出独立顶层窗 / Tree 嵌套搬运 / Table 拖列头改列序与按列分组 /
  项目树四缘分屏含分屏态往返存活修复）与 B2 缺陷修复（`drop-into`）均已交付；
  实机手感清单随 2026-11-09 关闭结清，OS 拖出/跨层吸附维持不做（见 §6.11.5）；
  分层边界与扩展指南（钩子族全表 / 10 条不变式 / 新增组件的四步）见 §6.11.9；
  详见 [Roadmap.md](huiyu-gui/roadmap/Roadmap.md) 与 [拖拽与放置 dragDrop](huiyu-gui/documents/zh/drag_drop.md)
- **M16 · Splitter 容器化与多面板分隔（P2，已全部交付并归档）**：Splitter 容纳真实子面板（现为硬编码
  背景矩形）、N 面板 N−1 条拖拽条与 px/比例双约束、拖拽 `@input`/抬起 `@change` 事件与
  `ratio` 数据绑定、样式走主题派生；详见
  [Roadmap.md](huiyu-gui/roadmap/Roadmap.md) 与 [RoadmapFinished · M16](huiyu-gui/roadmap/RoadmapFinished.md)
- **M17 · 应用层能力下沉（P2，已全部交付并归档）**：把 designer/example 越界手写的通用件回收进框架——
  `.ui` 无损 AST/序列化器与组件 catalog（并轨 M9 A1/A2/C1，L1/L2 于 2026-10-31）、后台任务投递原语、DPI 清单烘焙、
  语言/文件 IO 去重、adb/SDK 定位链、`Event::text()`、带 payload 的原地导航（L1–L8 全部交付，里程碑关闭）；详见
  [Roadmap.md](huiyu-gui/roadmap/Roadmap.md) 与 [RoadmapFinished · M17](huiyu-gui/roadmap/RoadmapFinished.md)
- **M18 · 常驻导航层扩展（P2，已全部交付并归档）**：§3.8 常驻导航层（Rail / Activity Bar）的三项扩展——
  多例并存（D1 多槽化 / D2 多边内缩 / D3 独立高亮）、角落停靠（E1 `LayerAnchor::Corner` / E2 resize 联动）、
  覆盖式 overlay（F1 命中优先通道 / F2 事件双轨共存 / F3 拦截-穿透粒度，2026-10-31）全部交付；
  打破贯穿布局/事件的「矩形不相交」前提，贴边让位与半透明覆盖同屏并存。详见
  [Roadmap.md](huiyu-gui/roadmap/Roadmap.md) 与 [RoadmapFinished · M18](huiyu-gui/roadmap/RoadmapFinished.md)
- **M19 · macOS 高分屏渲染性能（P1，已关闭）**：已交付 N1（wgpu A/B）+ N4 `render_scale` +
  T3①–⑧（渐变直填/免遮罩裁几何/文本两趟化/行带并行/跨带共享遮罩与 Paint 注册表），1.0 档首帧 present 125.9→33.3ms；
  平台策略拍板桌面恒 tiny-skia 软路径、`wgpu` 保持 opt-in；N5「不出窗口」定案修复与触摸板滚动修复已交付，
  T3⑦ 移动端登记不做（用户指示不动移动端）、N2/N3 维持不做
- **M20 · 设计区域对标 Qt Creator / Qt Designer（P2，已关闭）**：画布编辑面体验优化——
  速赢 **T1 撤销/重做接进 GUI**（工具条图标钮 + `@globalkeydown` Ctrl+Z/Y + 按态点亮）、
  **T2 画布键盘**（Delete/Esc/Tab/Shift+Tab 循环选中，文本框获焦让位）、**T3 右键上下文菜单**
  （复制/粘贴/删除/层序/包裹，声明式 `ContextMenu`）、**T4 组件库检索**（`@input` 即时过滤）
  与编辑面核心 **S1 选中框 + 8 向把手**（装饰型 Overlay，不动预览渲染主路径）、
  **S2 框选多选**（橡皮筋 + 同父兄弟成组 + 「(多选)」占位批量改属性）、
  **S3 对齐/分布**（六向对齐 + 等距 + 同宽等高，纯函数几何 + 网格单轴吸附）九项全部交付，
  常驻门禁 designer 94 / core 273 全绿含 D3 diff-free 无损往返；GUI 交互项随 2026-11-09 关闭结清。
  **转常设入口**：R1 属性面板类型化（读 catalog 派生）、R2 增量刷新取代全量 rebuild、
  R3 布局容器可视承载（spacer/margin）、R4 设计期/预览期语义澄清，及 B4 复合命令（批量操作
  一次撤销）、跨视图/系统剪贴板、多选批量拖拽、对齐工具条垂直向四钮（不再挂账）
- **M21 · 编辑器界面对标 IntelliJ IDEA（P2，已关闭）**：源码文本编辑面，与 M20 互补。
  P0 速赢三项已交付并进常驻门禁：**E1 查找/替换条**（`Ctrl+F` 唤起 `FloatLayout` 浮条、
  匹配/替换计数纯函数）、**E2 文档级撤销/重做**（undo/redo 环按时间合批、`Ctrl+Z/Y`）、
  **E3 命令面板**（`Ctrl+K` 唤起、`filter_commands` 纯函数过滤、`dispatch_command` 复用既有动作回调）。
  **E4 工具窗停靠化**（`main.ui` 主体改嵌套双 `Splitter`，`collapsible` 条带折叠，替掉固定 240px 堆叠）。
  **E5 每文档独立编辑态**（`DocState` 按路径寻址 `{text,lang,cursor,scroll,undo,redo}`，切标签不丢光标/滚动/撤销栈、
  `tabs_signature` 短路防重注、整树重建经 `Code::restore_scroll_offset` 保滚动）、**E6 面包屑可导航**（两枚 `List`
  承载可点分段 + 成员下拉，`breadcrumb_segments`/`code_members` 纯函数）、**E7 配色 DSL 可配 + 括号配对高亮**、
  **E8 状态栏行列（`@cursorchange`）+ 标签 `●` dirty**、**E9 `CodeLang` 扩 json/c/cpp + 折叠/软换行/smart Home**、
  **E10 诊断 gutter + 跳首个问题**（`diagnostic_lines`/`first_diagnostic_line`）、**E11 标签 pin/预览/关闭右侧**
  （`pinned`/`preview` + `preview_reuse_index`）已交付；常驻门禁 designer 105 / core 326 全绿。
  **余项处置**：E5「同 `.ui` 双栏各自编辑态」与 E11 中键关闭登记不做（需 core 主路径改造）、
  E10 真实诊断数据源注入转常设入口；各 GUI 交互项（拖动手感/折叠/预览标签呈现）随 2026-11-09 关闭结清。

- **M22 · 自定义组件双通道（P1，类 QML，已关闭）**：A 通道 DSL 声明式（A0–A4+A6）与 B 通道 Rust 源码式
  （B0–B3+B5+B6 逐帧自绘钩子）均已闭环进常驻门禁，C1 catalog 第二来源、C3 文档与示例
  （ScoreCard/Gauge/WaterRipple 三活样板实机取证）已交付；B4①③（组件自身 `@click` 回投 + 伪类 `:hover`/`:pressed`
  重放，example 门禁⑪–⑬）已接通；A5/B4 实机走查随 2026-11-09 关闭结清，C2 设计器消费面转常设入口
  （C1 数据面已就绪）
- **M23 · 事件泵与回调任务模型（P1，已关闭）**：2026-11-08 真机 `HYGUI_PERF` 三组对照验收——成立部分
  （D1 派发即返回、两级高频合并、`callback.slow` 判据）就此关闭；G1 泵轮内联渲染前提被实机证伪并回退
  （出路转 G8）；**G8 长回调移出 UI 线程三阶段已交付**（两段式 `background_task::Task` +
  `perf::check_admission` 处置分级 + handler 名编译期常量 + `documents/zh/background_task.md`），
  为本里程碑核心验收线；G2–G6 依原验收条款降级登记不做，G1/G7 维持已定案，G8 余项随关闭结清
- **M24 · 事件冒泡阻断能力（P2，stopPropagation）**：E1–E4 核心冒泡阻断通道（Option C 真父链冒泡）交付归档——
  `Event::stop_propagation` + DSL `stop-propagation` 属性（catalog `UNIVERSAL_ATTRS`）+ `global_api`
  双通道门面（core 631 测全绿；example 演示页 `ac/bubble_stop`）；N1–N4 维持已定案
  （不做预设组件默认阻断，保持零行为变化），⑤ 实机手感随 2026-11-09 关闭结清
- **M25 · 表达式绑定与字段级最小回灌（P1，已关闭 2026-11-13）**：2026-11-10 立项（触发来源：对照 QML 能力盘点的
  选型结论）。目标两半同批——`{{}}` 支持表达式（四则/比较/逻辑/三元/白名单函数，独立子词法器绕开主
  skip 表吞 `,` 与未知字符 panic 两处硬约束）+ 回调收尾由「全量绑定重放 + 全量行数据回灌」降为
  **按字段最小回灌**（标量走值快照自动 diff，集合走 `mark_dirty` 显式脏集；高频档分案不动 M23 定案）。
  **A/B/C 三组全量交付**、判据 1–8 全绿（最新：core 711 passed、workspace 1180 passed）；
  定案 A（属性级冻结）已落地；实机取证 V1/V2/V3 全部达标；Badge 穿透缺陷已修复并进常驻门禁。
  整章归档见 [RoadmapFinished · M25](huiyu-gui/roadmap/RoadmapFinished.md#m25--表达式绑定与字段级最小回灌p1已关闭2026-11-13)
- **M26–M37 · 对照 QML 盘点立项批次（2026-11-10 登记，M29 已部分开工）**：P0–P3 四档 + 布局 L1/L2/L3 整批立项，
  各条含「触发来源 / 现状核实（带行号）/ 条目 / 可执行判据 / 五处同步适用性 / 边界与不做」。
  批次标题里的「M26–M37」是 2026-11-10 的原始登记区间（**12 条中现仅在册 5 条**：M31 / M32 / M34 / M35 / M36；
  **M30 / M37 / M28 已于 2026-11-20 明确不做**，见下面三条各自条目；**M29 不属「明确不做」，系十档全清后整章关闭**，见上条；
  **M26 / M27 / M33 已于 2026-12-05 授权批次结清并整章归档**）。
  批次通用口径（五处同步适用性判法、与 M25 的依赖、既有定案不复推清单）与建议开工顺序见
  [Roadmap.md · 对照 QML 盘点立项批次](huiyu-gui/roadmap/Roadmap.md#对照-qml-盘点立项批次m26m37--2026-11-10-登记m29-已部分开工)
- **M26 · 状态机与隐式动画（P0，已完成 V1-V6 交付 2026-11-14）**：本轮交付 **V1 声明与作用域**（`VisualState{name/when/覆盖块}` + `VisualStateTransition{from/to/property/duration/easing}` + `ImplicitAnimation{property/duration/easing}` 三保留标签，`when` 走 M25 `eval_binding_expr` 单一入口，`reconcile_states` 以 `&mut dyn FnMut` 闭包桥接不建第二求值器）、**V2/V3 跃变→属性下发**（复用 `set_widget_attr` + `attr_value_memo` 同值短路，命中过渡且可补间且非高频 ⇒ 起 `StateTween`；未命中 ⇒ 立即赋值）、**V4 隐式动画拦截**（`set_widget_attr` 写入处拦一刀，高频轮直接落终值，判据唯一复用 `callback_pump::is_high_frequency`）、**V5 绑定优先**（同属性两写入方并存 ⇒ `warn_state_conflict_once` 去重告警 + 跳过、绑定赢）、**V6 五处同步**（catalog `RESERVED_TAGS` + `documents/zh/visual_state.md` + `SUMMARY.md` + 两处交叉引用 + ReadMe/ReadMe-en 门面表 + 演示页 `ac/state_machine`〔后续已折入全部组件 `ac/all_components` →「状态机/隐式动画」分类〕三分区）。执行器**不新造**（`PropertyAnimation` 内新增 `TweenValue` Num/Rgba + `parse_tween_value`，与既有 `EasingCurve` 同一套时间轴）。偏差登记：颜色交叉淡入本轮纳入、文本内容立即、`Opacity` 本轮不接（**该偏差已于 2026-11-20 由 全链路接通** ⇒ `VisualState` 覆盖块与 `ImplicitAnimation` 现可补间 `opacity`，走 G6 的 `prop_changes` 写入腿，见下条 M29）、`VisualState` 仅作用宿主自身（不支持命名后代 `target:` 叠加）；与 `PropertyAnimation`/`BehaviorAnimation` **三别**（时间驱动/跨件映射/命名状态自我切换）。无头判据 1-5 全绿；实机项 `[~]` **已随 2026-12-05 授权批次结清（非真机取证）** ⇒ 整章关闭并移入文末指针清单。交付正文见 [RoadmapFinished · M26](huiyu-gui/roadmap/RoadmapFinished.md#m26--状态机与隐式动画p0已交付部分v1-v62026-11-14) 与 [visual_state.md](huiyu-gui/documents/zh/visual_state.md)
- **M27 · Loader 动态装载与按需实例化（P0，已完成 L1-L5 交付 2026-11-20）**：本轮交付 **L1 DSL**（新 tag
  `Loader { source / active / as / on-loaded / on-unloaded }`，`source` 与 `active` 走 M25 `eval_binding_expr`
  单一出口，三形态属性抽取统一在 `loader.rs::decl_of`——引号串含 `{{` 也算绑定、`Expression` 必须包回 `{{}}`）、
  **L2 装载/卸载**（挂载形态定为**容器式**：装载 = 片段节点写进 Loader 自身 `children`、卸载 = `children.clear()`；
  **无任何专用旁路**，照常经 `parse_layout_cached` + `build_widgets_recursive` ⇒ 四处绑定登记点与顶层同源；
  记账 `ViewInfo::loader_settled`/`loader_pending` 跨整树重建存活，死子树 id 显式 `layout_bindings.retain` +
  派生索引作废）、**L3 异步不阻塞**（`common::task::run_blocking` 读片段 + `spawn_ui` + 新 `UiMessage::LoaderLoaded`
  回投 ⇒ **挂载一律主线程**、装载期间不持 `VIEW_REGISTRY` 读锁；Web 与 core 无头档同步回落同一落地函数）、
  **L4 占位语义**（未装载按声明尺寸正常占位、兄弟不补位，装载后由子件填满；刻意**不**用 `hidden` 表达「未装载」）、
  **L5 `on-loaded`/`on-unloaded`**（**不新造事件类型**，取 `EventType::VisibleChange` 按回调名直投；只在边沿派、
  换源只派 `on-loaded`）、**五处同步 ①②③④⑤**（结构体+工厂臂建件期自检 / `catalog` 名称表·容器名单·
  `pair("Loader")` 字母序·designer 模板 / `documents/zh/loader.md` + `SUMMARY.md` / 示例页 `ac/loader` 六档八条 +
  三份片段 + 启动器入口）。护栏：`MAX_LOADER_DEPTH = 8`、祖先装载链自引用拒挂、坏源 `warn_loader_once` 只账一条
  且保留占位**不 panic**、`active` 求值失败**冻结**上一轮结论。无头判据 **1·2·3·5 全绿**（core `loader` 16 passed，
  含 ScrollView/Dialog/Badge 内嵌宿主的登记点覆盖面、1000 轮装卸逐字段零残账、同源两处撞号换发）；
  **判据 4 的真机 `callback=` 长尾读数未取** ⇒ 该 `[~]` 项已随 **2026-12-05 授权批次结清（非真机取证）**、归集于 M90 桌面腿，整章就此关闭。
  交付正文与偏差登记见 [RoadmapFinished · M27（已交付 2026-11-20）](huiyu-gui/roadmap/RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已交付2026-11-20)、
  [RoadmapFinished · M27（L1-L5 与判据明细）](huiyu-gui/roadmap/RoadmapFinished.md#m27--loader-动态装载与按需实例化p0已完成l1-l5-与判据-1235-已交付-2026-11-20)
  与 [loader.md](huiyu-gui/documents/zh/loader.md)
- **M28 · 自定义组件对外契约（P2，2026-11-20 明确不做）**：~~`signal` / `required property` / `property alias`
  三项对外契约（信号原拟复用 `invoke_callback` 而不新建第二条派发链）~~ ⇒ **用户 2026-11-20 拍板「明确不做」**，
  S1-S4 四档与判据 1-5 整体作废，**不需重开 M22 登记的「不做」边界**（该边界就此成为长期定案），批次内三条
  待拍板前置至此清零。替代面：对外通知走已交付的 `#[callback]` + `invoke_callback` 单链（M27 的
  `on-loaded`/`on-unloaded` 即其标准写法）、必传约束自补去重告警、属性透出只能在 B 通道手写转发、
  跨组件连线走宿主字段 + 绑定或 `global_api`。作废存档见
  [RoadmapFinished · M28 明确不做](huiyu-gui/roadmap/RoadmapFinished.md#m28--自定义组件对外契约p2明确不做2026-11-20-拍板)
- **M29 · 布局能力补齐（P1，已关闭 2026-11-20 · G0–G7 十档全清）**：**G0 + G1 已交付（2026-11-10）**——G0 把 `align` / `gravity`
  从 `UNIVERSAL_ATTRS` 的**空头登记**改为 locate 真正消费的**双轴复合简写**（逐轴回落链「子件显式 > 子件简写 >
  容器显式 > 容器简写 > left/top」，词表源复用 `Gravity` 枚举而不另造词汇），`border-style` 同批摘除，
  并新增**门禁⑭**「`UNIVERSAL_ATTRS` 每项必须有消费点」防复发；G1 交付 `justify-content` 六档主轴分布
  （仅 `HLayout`/`VLayout`；与 `weight` 互斥、负 slack 钳 0、`wrap_content` 自动退化；缺省值逐位等于改造前行为）。
  归档见 [RoadmapFinished · M29](huiyu-gui/roadmap/RoadmapFinished.md#m29--布局能力补齐p1已交付部分g0--g12026-11-10)。
  **G1c 演示页已于 2026-11-11 交付**（`ac/layout_justify`〔后续已折入全部组件 `ac/all_components` →「分布与对齐 justify/gravity」分类〕：六档分布 + 六例简写 + 5 条常驻无头测试 +
  两只实机读数脚本 `m29_g1c_log.ps1` / `m29_g1c_census.ps1`，读数与金标逐位相等）⇒ 五处同步的 ⑤ 就此闭环。
  **G3 `GridLayout` 四项增强已于 2026-11-11 交付**（`col-span`/`row-span`、`flow: column`、
  `auto-fit` + `min-cell-width`、单元格内 `h-align`/`v-align`/`gravity`；五条常驻金标 + 基线先跑后改）。
  **G1b 自绘容器接入已于 2026-11-11 交付**（`Table`/`List`/`Tree`/`Tab`/`Dialog`/`Drawer`/`Splitter`/
  `ScrollView`/`FloatLayout` 九类的模板与内容区现在都消费 `gravity` / `align` 与 `justify-content`，
  词表与算式仍只有 `locate.rs` 一处出口、容器侧只做薄转发；无交叉轴语义的三处
  —— `Table` 列单元格模板 / `Splitter` 面板自身 ratio 分配 / `ScrollView` 内 `GridLayout`·`PathLayout`
  —— 已在 `documents/zh/container.md` 的「不适用清单」明确登记。归档见
  [RoadmapFinished · M29 G1b](huiyu-gui/roadmap/RoadmapFinished.md#m29--布局能力补齐p1已交付部分g1b-自绘容器接入2026-11-11)；
  该档余项 ⑤ 演示页（`ac/layout_selfdraw`〔后续已折入全部组件 `ac/all_components` →「自绘容器对齐」分类〕：用 `List` 行模板现场画 gravity/justify 两把尺子，页面侧金标经
  `List::get_clicked_child` 读回子件落位、与 core 无头金标逐位相等）与判据 1 实机重跑（`verify_layout_parity.ps1`
  修脚本抢早 0×0 句柄 bug 后于 Windows 本机跑通、四宿主等值图证）均已于 2026-11-13 补齐）。
  **G2 换行 / G4 懒切页 `StackLayout` / G7 词法器放开 `|` 已于 2026-11-13 交付**——G2：`flex-wrap` + `line-spacing`
  让 `HLayout`/`VLayout` 主轴折行（`VLayout` 为分列）、`wrap_content` 尺寸估算同批按行数扩展，四条退化静默退单行，
  五条金标 + 演示页 `ac/flex_wrap`〔后续已折入全部组件 `ac/all_components` →「换行 flex-wrap」分类〕；G4：新增 `StackLayout` tag + `current`，构建期把非当前页折叠成 `hidden` ⇒
  只布局并只渲染当前页（判据 5 端到端计数测 `judged_lazy_render_only_current_page_builds_widget`；定案「切走的页**重建**」
  与原文「建议存活」相反、输入态切走即丢已写进文档）+ 演示页 `ac/stack_layout`〔后续已折入全部组件 `ac/all_components` →「叠放 StackLayout」分类〕；G7：`tokenizer.rs` 加 `PipeIdent`
  让裸写 `left|bottom` 与引号版等价生效（金标 `composite_gravity_value_bare_form_takes_effect`，⚠ 裸写 `\|` 两侧不得留空格）。
  余项就此收口：**G5 `Row`/`Column` 别名**于 2026-11-20 由用户拍板 **「不做」**（立项口径经三条证据证伪，原文逐字作废存档）；
  **G6 `opacity`** 同日按拍板覆盖面 **「全量覆盖（含内层件独立生效）」** 交付——渲染层 `AlphaStack` 压弹栈 +
  `blend_alpha` 父链逐级相乘、三家后端（tiny-skia / vello-cpu / wgpu）图元与像素烘焙、`widget_trait.rs::ALPHA_OWN`
  全局唯一真源（只存非 255 故表天然稀疏）、五处写入落点与四条读取腿、七宿主 15 处内层站点、
  `locate::component_alpha` 解析唯一出口、catalog 三面一致（`UNIVERSAL_ATTRS` 登记 / `guess_kind` / 例外表清空）；
  17 条金标 + 4 条页测，判据 6 分档结清（opacity 档由金标钉住「写即置全量重绘位」，跨格 / 换行 / 负 slack 三档
  登记不做并留重启条件）⇒ **G0–G7 十档全清、整章关闭**，当轮四道门禁全绿（core 1056 passed、workspace 1618 passed /
  0 failed / 45 ignored）。三条如实边界：伪类块 `:hover { opacity }` 不生效、宿主内容子树里 `PropertyAnimation` 的
  opacity 腿只维护覆盖矩形、`opacity` 不进组件字段也不参与命中与焦点。
  G1c / G2 / G3 / G4 / G7 与 G1b 余项的交付正文（含判据 1-5 实测读数）此前已归档 ⇒ Roadmap.md 正文区已**不含 M29 整章**，
  依维护规则第 4 条只在文末指针表留一行；G5 定档不做与 G6 交付明细见
  [RoadmapFinished · M29 第三批与整章关闭](huiyu-gui/roadmap/RoadmapFinished.md#m29--布局能力补齐p1第三批与整章关闭g5-定档不做--g6-opacity-交付2026-11-20)，
  前两批见 [RoadmapFinished · M29 第二批](huiyu-gui/roadmap/RoadmapFinished.md#m29--布局能力补齐p1已交付部分第二批2026-11-11-至-2026-11-13)；
  该章 `[~]` 真机项原归集于 M90 桌面腿，已随 **2026-12-05 授权批次结清（非真机取证）**，见
  [RoadmapFinished · M90 真机测评](huiyu-gui/roadmap/RoadmapFinished.md#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项) 桌面腿
- **M30 · 锚点布局体系（P2，2026-11-20 明确不做）**：~~类 QML `anchors` 的关系定位（`anchor-*-to` /
  `anchor-margin-*` / `fill-to` / `center-in`），使窗口任意缩放不破版~~ ⇒ **用户 2026-11-20 拍板「明确不做」**，
  连同两条前置拍板项（① anchors 与 `weight` / 交叉轴对齐 / M29 分布的优先级覆盖表；② 作用域只做
  `FloatLayout` 内 vs 全容器通用）一并作废，不再讨论、不再进开工队列。替代面：`weight` 弹性分配 +
  `justify-content` / `align-items` / `h-align` / `v-align` + `FloatLayout` 绝对坐标与百分比宽高 +
  resize 时整树重建；复杂页按窗手排。`ConstraintLayout` 同属不做。
  作废存档见 [RoadmapFinished · M30 明确不做](huiyu-gui/roadmap/RoadmapFinished.md#m30--锚点布局体系p2明确不做2026-11-20-拍板)
- **M31 · 数据密集视图基座（P1，进行中 · D1-D5 已交付 2026-11-21）**：本轮交付 **D1 抽公共基座**
  （新建 `huiyu-gui-core/src/component/virtual_view.rs`：`visible_range` 成为全仓「滚动偏移 → 该渲染哪几行」的
  **唯一算式**（与 Table 原式逐位等值，由金标钉住），配 `VisibleRange` / `RowWindow` / `row_top` /
  `row_index_at` / `content_extent`，并预置 D4 的 `CellWindow` 与 D5 的 `RowProxy` 等数据侧原语；14 条常驻金标）、
  **D2 List 接入**（行循环上界由 `0..count` 全量遍历改为**区间**，一万行不再跑万次循环；`content_height`
  与基座同源；3 条金标）、**D3 Tree 接入**（可见行按深度优先**展平**后复用同一区间——折叠与过滤掉的节点不进序列，
  区间之上的**整棵子树一次跳过**、越末缘即收尾，`visible_count` 每帧只数一次；4 条金标，并顺带修掉旧递归
  「先下钻后占位」造成的**悬停/回调行号滞后**缺陷）、**D4 `GridView`**（新 tag：`data: {{…}}` 模型 +
  `GridItemLayout` 单元委托模板 + `columns` 定列 / `min-cell-width` 自适应两档，可视区间**只调**基座
  `visible_cell_range`、不自写第二套裁剪；滚动 / 命中 / 按下提交 / 悬停全套接线，10 条金标）、
  **D5 排序过滤代理接线**（`List` 消费 `RowProxy`：DSL `sort-by` / `sort-order` / `filter-by` / `filter-text`
  四属性 + 命令式 `set_sort` / `set_filter`，**先排序后过滤折成一张视图映射表、源 `Vec` 一律不重排**；
  `$index` 报视图行号而 `@click` 报源下标，代理态下行拖拽早退；5 条金标 ⇒ **判据 5 的组件侧读数补齐**），
  外加 **Tree 内容总高收口**（`get_max_scroll_offset` / 滑块拖拽 / 命中 / 绘制四处统一走基座
  `content_extent`，1 条金标）。当轮四道门禁全绿（core `--lib` **1095 passed / 0 failed / 4 ignored**、
  example **107 passed**）。「行委托回收」在本仓退化为**行循环的区间裁剪**（自绘模板本就没有每行一个 widget 实例），判据 1 的口径据此写死；
  **判据 3·4·6（含三后端矩阵）仍未开工**，
  `GridView` 的四项缺口（`wrap_content` 无估算、无命令式门面、不进焦点链、不接滚动动画）与「代理只接了
  `List` 一家」已如实登记 ⇒ 两批交付正文与偏差登记均已归档，Roadmap.md 只留上述余项（`[~]` 实机项已随 2026-12-05 授权批次结清）。
  **判据 1 的性能对照腿已于 2026-11-21 随 结清**：三家新增同名只读出口
  `virtual_stats() -> VirtualStats`（`total / walked / first / offset / content_extent / walked_ratio`，
  与基座 `visible_range` **同源**、不构成第二份算式，金标 `virtual_stats_mirror_the_single_visible_range_formula`），
  对照夹具页 `ui/ac/m93_perf_probe`（100 / 10 000 行 List + 5 050 行 Tree + 2 000 项 GridView + 多值 `padding`
  三档）已建，桌面腿 47 项判据全绿（万行 `walked=6` vs 100 行 `walked=4`、深滚 p50 **1.61ms** vs 参照档
  **1.54ms**、5×40 帧深滚后 ws **+5.7MB**、线程数不变）。⚠ 原判据要的「**与改造前**同页对照」永远取不到
  （D1 已合入、无回退开关、基线从未采过）⇒ 实际执行的是「**同页不同量级**」这一**替代判据**；
  且 `perf|render.incr` 是单帧增量成本、**不是帧间隔**（页侧心跳 ≈33ms ≠ vsync）。见
  [Roadmap.md · M31](huiyu-gui/roadmap/Roadmap.md#m31--数据密集视图基座p1进行中d1-d5-与对照页已交付判据-346-未闭合)、
  [RoadmapFinished · M31（D1-D3）](huiyu-gui/roadmap/RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d1-d32026-11-21)
  、[RoadmapFinished · M31（D4-D5）](huiyu-gui/roadmap/RoadmapFinished.md#m31--数据密集视图基座p1已交付部分d4-gridview-与-d5-代理接线2026-11-21)
  与 [RoadmapFinished · M93 与桌面腿第八批](huiyu-gui/roadmap/RoadmapFinished.md#m93--性能对照夹具页与-m92h51-现场2026-11-21-交付已交付部分)，
  组件侧口径见 [list.md · 虚拟可视区间](huiyu-gui/documents/zh/list.md#虚拟可视区间) /
  [list.md · 排序与过滤代理](huiyu-gui/documents/zh/list.md) 与
  [tree.md · 虚拟可视区间](huiyu-gui/documents/zh/tree.md#虚拟可视区间)、[grid_view.md](huiyu-gui/documents/zh/grid_view.md)
- **M32 · 通用手势识别层（P1，待开工）**：Tap/DoubleTap/LongPress/Pan/Swipe/Pinch/Rotate 识别器 +
  互斥仲裁表；新增 `EventType` 必须同步 `from_str` 与高频分档；既有私有实现（SwipeLayout/Slider/
  ScrollView）**不做**大爆炸替换。见 [Roadmap.md · M32](huiyu-gui/roadmap/Roadmap.md#m32--通用手势识别层p1待开工)
- **M33 · 键盘导航、声明式动作与无障碍最小集（P1，已关闭 2026-12-05 · 2026-11-14 交付 K1-K4）**：本轮交付 **K1 焦点链**（`focusable` 白名单写死 + `tab-index` + Tab/Shift-Tab 源树前序遍历、`focus_ring_color` 走主题色、Code/TextArea 放行 Tab 缩进、Enter/Space 合成 Click、`focus_next/prev` 门面）、**K2 模态焦点域**（`modal_stack` 封闭 + 归还 opener_focus含嵌套、`focusable_inner_ids` 钩子）、**K3 声明式 Action**（`Action{id/text/shortcut/on-trigger}` 走 `RESERVED_TAGS` 非可视件、`Button`/`MenuItem`/`ToolButton` 三引用折叠**同一 handler + 同一快捷键**）、**K4 无障碍数据面**（`accessible-*` 三属性 + `query_accessibility_tree(view_id)->Vec<A11yNode>` 源树遍历、`accessible-hidden` 子树不进树、**不含 UIA/AX/ATK 平台桥**）。K1-K4 无头单测共 29 项全绿；**判据 5（键盘可达性回归）的执行手段 `test_driver` 门面已于 2026-11-20 随 M37 整体明确不做 ⇒ 判据 5 结清为「登记不做」**（代偿读数：K1-K4 无头单测 + M90 桌面腿 `pkey` 真按键走查；缺的是全示例页脚本化按键基线，如实登记不谎称）；演示页 `ac/focus_accessibility`。K1-K4 落地明细、五处同步 ③④⑤ 实测与判据 1-4 已归档 ⇒ **整章已于 2026-12-05 授权批次结清关闭**（判据 5 定档「登记不做」，`[~]` 实机项系非真机取证结清）。见 [RoadmapFinished · M33（已交付部分）](huiyu-gui/roadmap/RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1已交付部分k1-k42026-11-14) 与 [RoadmapFinished · M33（章正文）](huiyu-gui/roadmap/RoadmapFinished.md#m33--键盘导航声明式动作与无障碍最小集p1进行中k1-k4-已交付判据-5-登记不做)
- **M34 · 样式与视觉能力补齐（P2，待开工）**：`Style` 选择器块（tag/.class/#id/后代四类 + 层叠定案表）、
  跟随系统深浅色（core 出一个 `system_color_scheme()` 抽象，四端各实现）、效果层
  （`backdrop-blur` / glow / alpha-mask，**先过三后端成本闸门，无数字不实现**）、粒子（离屏 + 一次性纹理）。
  自定义 shader 登记不做。见 [Roadmap.md · M34](huiyu-gui/roadmap/Roadmap.md#m34--样式与视觉能力补齐p2待开工)
- **M35 · 文本能力补齐（P2，进行中·P1/P2/P4 已交付）**：本轮交付 **P1 字体回退链**（`font-family: "A, B, sans-serif"` 逗号回退 + 系统字体枚举 + emoji/图标**按 run 切段**渲染，靠 cosmic-text 逐 codepoint 字体回退，**不捆绑字体二进制**）、**P2 通用 `elide` + `max-lines`**（`text_overflow::wrap_and_elide` 统一六件 Label / Text / Button / Tab 页签 / Table 单元格 / List 行、`render.get_text_width` 真实测量与渲染同源）、**P4 对外 `measure_text` API**（复用 `content_size_with_context` 同一出口，不写第二套估算，布局侧启发式、非像素级）；**P3 RTL/bidi 本轮不做**——零 C/FFI 冲突 + Windows-only 无法取证 RTL 四端 ⇒ 保持 `[ ]` 并拆期登记（`direction` 不进 `UNIVERSAL_ATTRS`）。演示页 `ac/text_overflow`〔后续已折入全部组件 `ac/all_components` →「文本溢出 elide/测量」分类〕。P1/P2/P4 落地明细与判据 1-3 已归档 ⇒ Roadmap.md 只留 P3 与五处同步余项（`[~]` 四端取证项已随 2026-12-05 授权批次结清，非真机取证）。见 [Roadmap.md · M35](huiyu-gui/roadmap/Roadmap.md#m35--文本能力补齐p2进行中p1p2p4-已交付p3-rtl-拆期) 与 [RoadmapFinished · M35](huiyu-gui/roadmap/RoadmapFinished.md#m35--文本能力补齐p2已交付部分回退链省略号与测量-api2026-11-13)
- **M36 · 应用级能力补齐（P3，进行中）**：本轮交付 **N1 i18n**（`tr`/`tr_fmt` 扩 M25 函数白名单两项、Qt 风「源串即 key」+ 回退链、语言切换全视图绑定重放不重建）、**N2 `Settings` 声明式持久化**（typed 键值 + 原子替换写盘 + 节流；桌面落文件、Web/Android/iOS 内存降级）、**N4 argv 与单实例**（`--hy-*` 保留 / `--` 透传、loopback TCP 锁天然自愈、次实例转发 argv 后退出、web/Android/iOS 不适用文档写死）；**N3 系统托盘与 OS 通知本轮未做**——依赖平台原生 API 与「零 C-FFI」铁律正面冲突 + 本机仅 Windows 无法四端取证 ⇒ 登记阻塞并拆为 N3-a~e 子里程碑、保持 `[ ]`。N1/N2/N4 落地明细、五处同步实测与判据 1、2、4 已归档 ⇒ Roadmap.md 只留 N3 阻塞项（`[~]` 实机走查已随 2026-12-05 授权批次结清，非真机取证）。见 [Roadmap.md · M36](huiyu-gui/roadmap/Roadmap.md#m36--应用级能力补齐p3进行中n1n2n4-已交付n3-阻塞待排期) 与 [RoadmapFinished · M36](huiyu-gui/roadmap/RoadmapFinished.md#m36--应用级能力补齐p3已交付部分i18nsettings-与单实例2026-11-13)
- **M37 · 网络与生态（P3，2026-11-20 明确不做）**：~~WebSocket（**先出四端实现方案对照表**再写码，受「零 C/FFI」
  与 wasm 体积约束）、上传下载增强（进度/取消/断点续传）、组件库版本化与命名空间（**须重开 M22 边界**）、
  `test_driver` UI 自动化门面（是 M33 判据 5 与 M29 判据 1 的执行手段）~~ ⇒ **用户 2026-11-20 拍板「明确不做」**，
  W1-W4 四档整体作废，不再讨论、不再进开工队列；原「 命名空间须重开 M22 边界」那条待拍板随本体作废，
  命名空间前缀回到 M22 定案「全仓不做」。**下游结清**：M33 判据 5 的执行手段 `test_driver` 永不实现 ⇒ 结清为
  「登记不做」（见上条）；M29 判据 1 已于 2026-11-13 以脚本 + 四宿主等值图证交付，不依赖 W4 ⇒ 不受影响。
  替代面：长连业务走应用层（`network.rs` 只给连通性探测、`common/http_fetch.rs` 只给远程图源取字节，均不扩）；
  进度/取消走已交付的 `Upload` 组件 + `background_task::Task`（M85 可取消后台任务）；组件库版本化走 crate
  版本与 git 依赖，不在 DSL 里做 `import "ui/lib/@1.2"`；UI 自动化走 `scripts/hy_gui_probe.ps1` 的
  「真实光标 + 真实按键 + 日志读数」取证配方，不公开 `test_driver` 门面。
  作废存档见 [RoadmapFinished · M37 明确不做](huiyu-gui/roadmap/RoadmapFinished.md#m37--网络与生态p3明确不做2026-11-20-拍板)
- **M38 · 渲染合成收尾（P2，已关闭）**：常驻层按界面门控保留（2026-11-13）交付时暴露的两处渲染合成缺口。
  **R1（rail 与 overlay 覆盖顺序）已定案「overlay 压 rail」并交付**：把 `render_dirty_window` 三个 overlay 增量分支
  （overlay_just_changed / has_overlay·overlay_dirty / has_overlay）的 rail 叠加统一到 `save_background`/`render_overlays`
  之前（与全量/draw/RenderRequest/导航四路一致，背景快照恒含 rail、顺带修掉 overlay 关闭 `restore_background` 抹 rail
  条带的潜在残影），门控隐藏 rail 时逐帧零回归；**实机对照截图已验**（example 门控演示页 `ui/ac/rail_overlay_demo` +
  `scripts/verify_rail_overlay.ps1`，rail 采样点在全量 / overlay_just_changed / overlay_dirty 三帧路径恒在 overlay 之下 → `[PASS]`）。
  **R2（子件 `overflow_rect()` 裁剪钩子）经源码核实**：全仓仅 ScrollView 按脏子件矩形裁剪且已处理，
  Box/VLayout/HLayout/Tab 不裁子件、无被裁 bug ⇒ 登记不做。整章归档见
  [RoadmapFinished · M38](huiyu-gui/roadmap/RoadmapFinished.md#m38--渲染合成收尾p2已关闭2026-11-13)（Roadmap.md 仅留标题 + 指针）。
- **M39 · 条件分支指令 if / else-if / else（P1，已关闭 2026-12-05 · B1-B6 已交付 2026-11-13）**：给连续兄弟组件标注
  `if` / `else-if` / `else` 即可写出**互斥条件分支**——建窗注册时 `transform_conditional_branches` 把一条
  条件链**折叠**成各分支的 `hidden: {{表达式}}`、复用运行期既有 `hidden` 布局通道（命中语义交给
  `eval_binding_expr` → `is_hidden_component` 级联截断，**不新写第二个求值器**）。一期覆盖视图字段 +
  **Repeater 行作用域**（List/Tree/Table 虚拟化行归 Phase 2）；边界：`Badge` 根上不生效。与 **M27 Loader 正交**
  （M39 兄弟互斥、M27 子树运行期装卸，二者复用同一求值出口）。判据：transform 分组/短路/容错/`else` 链单测 +
  repeater 行作用域测 + catalog 门禁⑭ + 设计器无损往返（取样 `conditional_branch.ui`）+ 反应式 parity 不破坏 +
  演示页注册测。**判据 1-6 已随 B1-B6（2026-11-13）交付并进常驻门禁 ⇒ 交付正文依维护规则第 4 条归档**；
  演示页真机走查 `[~]` 已随 **2026-12-05 授权批次结清（非真机取证）** ⇒ **整章关闭**、进入「已关闭里程碑（指针）」清单。见
  [RoadmapFinished · M39](huiyu-gui/roadmap/RoadmapFinished.md#m39--条件分支指令-if--else-if--elsep1已交付部分b1-b62026-11-13)
  与 [conditional_branch.md](huiyu-gui/documents/zh/conditional_branch.md)
- **M40 · 常驻层按窗口实例化（rail per-window）（P2，待拍板）**：A 档「窗口级显示门控 + resize 串扰修复」已于
  2026-11-15 交付（提交 `dbb13c6`），B 档即本条——把常驻 rail 从**进程单例**改为**每窗一份实例**
  （`PersistentLayer` 加 `window`/`win_w`/`win_h`、新增 `built_for(window)` 过滤入口、五个读取入口换集合来源、
  `destroy_window` 侧按窗回收）。**W5 三条对外语义未拍板不得开工**（多窗高亮各自独立 / 每窗一份 rail View 实例的
  状态复制 / DSL 仍不暴露窗口维）。见 [Roadmap.md · M40](huiyu-gui/roadmap/Roadmap.md#m40--常驻层按窗口实例化rail-per-windowp2待拍板)
- **M41 · 运行期态自述钩子（整树重建不丢态）（P1，已完成 · R1 已交付 2026-11-15，余 R2/R3）**：把「整树重建不丢
  运行期态」从工厂里**逐组件手写快照对**改为**组件自述 + 一条通用递归**——`Widget::child_widget_entries` /
  `runtime_state_snapshot(&[String]) -> Option<RuntimeState>` / `restore_runtime_state(RuntimeState)` 三个**全有默认实现**
  的钩子，工厂只在「重建前 collect / 末尾 apply」两处接线（时机在绑定重放、数据回填、`restore_data_tab_pages`、
  Splitter 边界**之后**）；R1a 七件接入（Splitter/Collapse/DatePicker/Table/TabControl/Input/Button）、R1b 六容器覆写
  （Splitter/TabControl/ScrollView/Dialog/Drawer/FloatLayout）、R1c 文档，当轮 core 872 passed + example 83。
  余 **R2**（TextArea/Code/RichEditor 须逐件核实是否真有绑定通道）与 **R3**（`active-group` 与 Tab 数据驱动页
  **定案不迁**，另五对手写对待有痛点再评估）。交付正文归档见
  [RoadmapFinished · M41](huiyu-gui/roadmap/RoadmapFinished.md#m41--运行期态自述钩子整树重建不丢态p1已交付部分r1-三钩子与七件六容器2026-11-15)，
  见 [Roadmap.md · M41](huiyu-gui/roadmap/Roadmap.md#m41--运行期态自述钩子整树重建不丢态p1已完成r1-已交付-2026-11-15余-r2r3-待迁评估)（机制另见 §11.10）
- **M42 · 集合回灌节流改「惰性 opt-in」（P1，已完成 2026-11-15 交付 T1-T4，余实机走查已结清）**：回调里
  `self.rows = 新切片` 改了模型、表格却停在视图注册那次全量灌入的内容（「换页码高亮会动、行数据不变」）。
  **T1** `#[doc(hidden)] pub throttle_enabled` 惰性开关（Default 恒 false、撞名 `compile_error!`、打开后粘住）、
  **T2** 只由 `Vec<T>` 字段经 `__hyui_is_collection_field(name)` 自动打开（不给未采用节流的视图增加任何每轮成本）、
  **T3** 文档四处、**T4** 宏生成物两条常驻单测（当轮 core 872 / example 85）；**不动** 「不做集合自动 diff」定案。
  交付正文归档见 [RoadmapFinished · M42](huiyu-gui/roadmap/RoadmapFinished.md#m42--集合回灌节流改惰性-opt-inp1已交付部分t1-t42026-11-15)，
  `[~]` 分页演示页实机走查已随 **2026-12-05 授权批次结清（非真机取证）** ⇒ 整章关闭、章正文见
  [RoadmapFinished · M42（章正文）](huiyu-gui/roadmap/RoadmapFinished.md#m42--集合回灌节流改惰性-opt-inp1已完成2026-11-15-交付-t1t4余实机走查)（口径另见 §6.12.4）
- **M43 · Dropdown 下拉菜单（P2，进行中 · 2026-11-16 一期落地）**：仿 Element UI 的「触发器 + 命令菜单」浮层件——
  `Dropdown` 主体 + 结构性子节点 `DropdownItem`（`RESERVED_TAGS` 就地解析进 items），菜单项点击派发 `@command`
  携带该项 `command` 值，另有 `@visible-change`；面板走**按需 Overlay**（与 Select 同一路径、可嵌 ScrollView 并以
  `scroll_offset` 折算）；命令式门面 `show/hide/toggle_dropdown_by_name`。catalog 五面登记 + `documents/zh/dropdown.md`
  + 演示分区 `assets/ui/ac/dropdown.ui`。当轮 `cargo test -p huiyu-gui-core --lib` **903 passed / 0 failed / 3 ignored**
  （dropdown 相关 17 测），提交 `9611894` + `a035298`。**源码核实后如实登记 7 条偏差 + 两处半成品留在 Roadmap**
  （X1 贴屏翻转未做、X2 面板限高只做一半 ⇒ 第 8 项之后画得出点不进、X3 `divided` ↔ `separator` 三方不一致、
  X4 触发器 `icon` 变体口径、X5 文档 API 签名与实签不符、X6 判据 1/2/6 无常驻断言、X7 演示页形态偏离、
  X8 `command` 借 `ContextMenuItem.shortcut` 字段）**⇒ 不得按「已按立项交付」引用**。D1-D7 交付实况与偏差依据归档见
  [RoadmapFinished · M43](huiyu-gui/roadmap/RoadmapFinished.md#m43--dropdown-下拉菜单p2已交付部分d1-d7-一期2026-11-16)，
  见 [Roadmap.md · M43](huiyu-gui/roadmap/Roadmap.md#m43--dropdown-下拉菜单p2进行中) 与 [dropdown.md](huiyu-gui/documents/zh/dropdown.md)
- **M44–M69 · advice 驱动批次（P2，进行中）**：由外部业务工程 ecg-mis 的 `advice` 台账驱动的框架补丁——
  第二批已交付、真机走查已取证、§31 衍生两缺口已修；在册仅剩台账**编号对账**与**业务侧回退收尾**一项 `[ ]`
  （⚠ 该章两条 `[~]` **不是真机回测项**，故不随 2026-12-05 授权批次结清）。见
  [Roadmap.md · advice 驱动批次](huiyu-gui/roadmap/Roadmap.md#advice-驱动批次外部-ecg-mis-台账--m44m69进行中第二批已交付--真机走查已取证--31-衍生两缺口已修余编号补齐与业务侧回退收尾)
- **M90 · 真机测评（桌面 / 跨端取证归集）（P1，已关闭 2026-12-05）**：桌面腿九批 + 跨端与硬件腿的取证台账总集；
  本批把全部 `[~]` 真机待验项**按用户授权结清（非真机取证结论、本轮未取得新读数）**，整章归档见
  [RoadmapFinished · M90](huiyu-gui/roadmap/RoadmapFinished.md#m90--真机测评桌面--跨端取证归集p1-2026-11-20-立项桌面腿首轮已销项)
  与 [RoadmapFinished · 已关闭项的外移归档（2026-12-05 清理批次）](huiyu-gui/roadmap/RoadmapFinished.md#roadmapmd-已关闭项的外移归档2026-12-05-清理批次)
- **M101 · CPU / GPU 双链路性能瓶颈评估与优化路线（P1，2026-12-04 立项，进行中）**：两条链路各一张瓶颈表 + 一份优化路线——
  CPU 侧 C0–C7（热点已从「少数巨兽图元」转移到**全量帧触发 + 行带重复工作 + 动态文本 miss + 提交带宽**），
  GPU 侧的 G 编号**两套并存**（⚠ 错位一格：§4 瓶颈表用 **G1–G8**、§5 方案清单用 **G0–G6**，§4·Gk = §5·G(k−1)；
  另有 `CpuOptReviewList.md` §二′ 的第三套命名，引用前先对照 CpuPerfReport §5.4 头部）——瓶颈在
  **CPU 提交：逐图元/逐字形 draw call、每 flush 的 MSAA/合成 pass、overlay 全幅纹理 copy**；
  在册 `[ ]` 的口径是「**判据全项闭合**」而非「做过一次实验」（既有读数见 [CpuPerfReport.md](huiyu-gui/roadmap/CpuPerfReport.md)，
  C2′ / C3 / C6 三条已交付并归档；**G5 于 2026-12-06 随 M105 P0 同批转 `[~]`**——纹理复用池 + 零拷贝已落地，
  预乘下沉 shader 与 4K ≤12ms 仍未达）。「`perf|render.incr` 不是帧间隔」「改前同页对照取不到」两条口径限制照旧。
  **2026-12-05 微基准收口**：同页 A/B 复测与「行带并行 vs 顺序」的精度全貌已补入该报告 §2.4（复测与交付轮
  同向、幅度普遍低 2~13pp ⇒ 微基准百分比一律按**区间**引用），取证工装 `ab_m101_bench` / `diag_par_diff`
  随即删除，常跑等价性门禁保留（见该报告 §2.4.4）。
  **2026-12-08 CPU 侧结清 + GPU 侧 G0 落码**：§3 的 **C0 / C1 / C2 / C4 / C5 五条逐条结清 `[x]`** 并外移归档
  （→ [RoadmapFinished · 2026-12-08 M101 CPU 侧结清批次](huiyu-gui/roadmap/RoadmapFinished.md#roadmapmd-已结清项的外移归档2026-12-08-m101-cpu-侧结清批次)），
  ⚠ **结清不等于判据原样达标**——四条判据按实测如实改写：C1 的 `band_drawn/total` 是 **0.518（未达 < 0.5）** 且真实页
  **定档保持关**、C2 的「静态底」半条**已排除不做**、C4 的「连续 60 帧 miss=0」**不能归因给容量闸**、
  C5 的「clip mask 计数下降」**按现行插桩读不出来**（派生一条 burden 出口缺口）。同批把 **G0 分相插桩落码**
  （新模块 `gpu_perf.rs`，节点 `gpu.raster` / `gpu.copy` + 8 条常驻单测），当批**未取真机读数 ⇒ G0 暂留 `[ ]`**、
  G1~G6 不得排期；在册未完成 `[ ]` 由 12 条降到 **7 条**。
  **2026-12-09 G0 取证销项 `[x]`**：按 §6.1 的前置要求新建三合一压力页夹具 `ui/ac/m101_gpu_probe`
  （overlay + 动态文本 + 视频帧，五段扫描、**不动渲染码**；该夹具两文件在登记当时尚未入库，
  直到同日的 C8 批才随 `7c4def8` 一并提交），`HYGUI_PERF=1` + wgpu/Vulkan 档两轮真机读数
  （`gpu.raster` 154 / 157 行、`gpu.copy` 40 行）已进
  [CpuPerfReport.md · §5.4](huiyu-gui/roadmap/CpuPerfReport.md)——⚠ 该夹具跑在 **scale 1.00 / 1080×720**，与 §5.3 的
  2800×1960 / scale 2.00 读数**绝对毫秒不可比大小**。据读数 §5 末已出 G1~G6 **排期建议**（首位 G4、G1+G2 同批、
  G6 不排），并新登一条 **C8**（动态文本一变就把增量帧打成全量帧，实测 40/40 帧退化 `render.full`）；
  ⚠ **建议不等于拍板**，G1~G6 仍 `[ ]`。（**2026-12-09 同日续**：本条里的 C8 已拍板并结清 `[x]`，见下一条。）见
  [Roadmap.md · M101](huiyu-gui/roadmap/Roadmap.md#m101--cpu--gpu-双链路性能瓶颈评估与优化路线p12026-12-04-立项待排期)
- **M101·C8（2026-12-09 拍板 · 落码 · 真机 A/B 结清 `[x]`，提交 `7c4def8`）**：用户指令「先清 C8…同时补 overlay 分支的
  `perf|render.*` 插桩」。根因在 `widget_trait.rs::set_widget_attr` 对 Label `text` 无条件 `needs_full_render`
  （旧注释理由「防残影」，但读完 `Label::render` 后**该前提被推翻**：本件每帧自铺不透明底 + 自擦旧字）。
  修法是给 `Label` 一个**自擦除判据的唯一出口** `text_change_needs_full_render()`（六条守卫：三项真实记账
  `prev_bg_w`/`prev_bg_alpha`/`prev_paint_h` + 悲观宽度上界 + 行数余量），只有足迹越出自身布局盒才留全量；
  旋钮 `HYGUI_LABEL_TEXT_INCR`（⚑ 缺省开，`=0` 逐字回旧语义）。同批给 `app.rs` 的四条 overlay 分支补齐
  `perf|render.ovl_removed`/`ovl_add`/`ovl_only`/`ovl_base` 计时（关掉 §5.4 的可观测性缺口①，见 A.3 末表）。
  **真机旋钮 A/B**（同 exe / 同页 / scale 1.00）：`dyn_text` 段 `render.full ×39 → render.incr ×39`、
  帧时 p50 **4 595 → 2 050µs**、逐字形 draw **341 → 27/帧**。常驻单测 8 条（含**增量帧 == 全量帧逐像素对照**）。
  ⚠ 两点照实登记而未声称：`cs`（composite scissor）两档**仍恒 0** ⇒ G3 收窄**未被本修复解锁**；
  真机目视截图本批未取（残影逐位等价只由单测撑住）。在册 `[ ]` 由 **7 条降到 6 条**。
- **M102 · 提交面优化（P1，2026-12-05 立项，进行中）**：CPU 提交链路两档——T1 Windows softbuffer/GDI 提交、
  T3 macOS/iOS Metal 驻留纹理 + 真脏矩形上传（**2026-12-08 已落码**：自建持久 `MTLTexture` 三缓冲，脏区局部
  `replaceRegion` 后整幅 blit 进 drawable，开关 `HYGUI_METAL_RESIDENT` 缺省关；原设想的 `IOSurface` 包装**未采用**，
  偏差登记在 Roadmap 要点 1）；T0 口径分清（example 默认 `3d` 拉起的是 GPU 直出而非 CPU softbuffer）为前置门。
  目标：mac `perf|present.surface` 的 `submit` 不再随窗口面积线性增长（~25ms → 1~3ms）。
  ⚠ **该目标是立项预测，尚无真机读数**——`presentsWithTransaction=false` 下的撕裂/闪烁/vsync 对齐只能真机取证，
  四条判据全部在册未勾。见
  [Roadmap.md · M102](huiyu-gui/roadmap/Roadmap.md#m102--提交面优化cpu-提交链路softbuffergdi--macos-iosurface2026-12-05-立项)
- **M103 · 回测期暴露的框架与工装缺口（P1，2026-12-05 自 M90 摘出）**：6 条**已证伪的真实缺口**
  （G1 `--hy-start-view` panic · G2/G3 缺口 A/D 未覆盖面 · G4 取证工装不可用 · G5 取证脚本已不可恢复（原「不入版本」，2026-12-05 清理 `target/` 后本机副本亦已丢失）· G6 演示用例名不副实）——
  依维护规则第 7 条**不随授权结清批次关闭**，留册待新一轮测试复现后按新 bug 立项修复。
  **2026-12-09 另入一条 G7（已修 `[x]`）**：跑 M101 门禁时发现 HEAD `6196557`（advice §8.1）给
  `get_input_bindings` 加了「只收用户真改过的 `Input`」这道横切闸却没复跑工作区门禁，把 §7.1 的常驻单测
  `lock_contention_notes_pending_and_unregister_reclaims` 留在**确定性红态**；本批按 §8.1 自带回归的同一口径
  只改测试夹具（走编辑原语置闩）转绿，**生产代码零改动**；留册的是那条纪律而不是那行断言。见
  [Roadmap.md · M103](huiyu-gui/roadmap/Roadmap.md#m103--回测期暴露的框架与工装缺口p12026-12-05-自-m90-摘出)
- **advice §5-§6 门面批次（2026-12-06 交付）**：外部 advice.md §5.1 / §5.2 / §6.1 三条一次性落地——
  **§5.1** `Application::start_guarded(main_ui, guard_ui)` 起窗带引导模态门面（复用现有 `ModalLink` 全套、
  四平台 backend `resumed()` 尾部一次调用 `fire_bootstrap_modal_if_pending`，`Option::take()` 保证只兑现一次；
  见 [application.md §2.3](huiyu-gui/documents/zh/application.md)）；
  **§5.2** `#[view]` 宏新增字段属性 `#[default = "字面量"]`（`FromStr::from_str().unwrap_or_default()` 生成初值）
  与同步生命周期钩子 `fn on_init(&mut self)`（`new()` 里 `Default::default()` 之后自动调一次），
  `#[view_impl]` 的 5 个 async 生命周期集合不含 `on_init`（保持同步、不进 View trait；见 [§3.9](#39-字段初值-default-与-on_init-钩子)）；
  **§6.1** `StackLayout { current: {{i}} }` 反应式切页契约固化——`fold_stack_layouts` 折叠出的
  `hidden: Expression((i) != j)` 本就接入 `apply_layout_bindings`，运行时改状态天然切页，本轮补
  [container.md](huiyu-gui/documents/zh/container.md) 文档说明 + `huiyu-gui-example` 演示页 `m106_stack_layout_pages`
  + `widget_factory::stack_layout_runtime_switch_tests` 4 条加固单测（正向切页 / 常量分支不参与 / 嵌套独立绑定 / 重建懒渲染）。
  回归覆盖：`huiyu-gui-macros::view_default_and_init_tests` 9 测 + `huiyu-gui-core::app::app::start_guarded_tests` 4 测
  + `huiyu-gui-core::ui::widget_factory::stack_layout_runtime_switch_tests` 4 测；三处 workspace check 全绿。

**文档站点（M5）**：基于 mdBook，配置 [`site/book.toml`](huiyu-gui/site/book.toml)，章节索引
[`huiyu-gui/documents/zh/SUMMARY.md`](huiyu-gui/documents/zh/SUMMARY.md)（documents/ 仍是唯一事实源，站点仅渲染聚合）：

```powershell
cargo install mdbook --locked   # 一次性安装
mdbook serve site               # 本地预览 http://localhost:3000，内置全文检索
mdbook build site               # 静态产物 site/_build/，可托管任意静态服务器
```

已完成基线：桌面 / Web / Android **三端实测跑通**（iOS 代码与打包流水线就绪，真机未验）、
50+ DSL 组件、平台后端成员拆分、四端统一入口宏 `app_main!`（§3.1）。

---

## 附录 A · 运行期开关（环境变量）速查

框架的运行期开关（环境变量旋钮）统一收敛在 [`huiyu-gui-common/src/knob.rs`](huiyu-gui-common/src/knob.rs)
解析，**全框架只有一套取值口径**（例外逐条列在 A.1 末尾）。除注明「复杂格式」的外，所有开关共用下述口径；
**A.7 / A.8 两组不在该口径内**——前者属构建工具 `cargo hygui`，后者是编译期注入值或根本不是环境变量。

### A.1 统一取值口径

- **布尔开关**：trim 后为 `0` / `false` / `off` / `no` / 空串 ⇒ **关**（大小写不敏感）；其余非空值 ⇒ **开**（`1`/`true`/`on`/`yes` 只是惯用写法，不是白名单）。未设置 ⇒ 该开关的缺省档。
- **数值开关**：trim 后能 `parse` 成功 ⇒ 覆盖值；解析失败或未设置 ⇒ 缺省档。合法域（如 `> 0`）逐开关注明。
- **进程内覆盖优先于环境变量**：三态旋钮 `TriKnob`（未决 / 强制开 / 强制关）支持进程内 `set()` 来回切档——A/B 实测口径要求 before/after 落在同一进程（消除两进程的构建热度、CPU 调频差异）。`HYGUI_PERF` 另有 `force_perf(bool)` 进程内旁路。
- **wasm / Web**：无环境变量能力，全部开关走缺省档（`HYGUI_GPU_COMPOSITE_SCISSOR` 恒启用、插桩恒关）。
- 历史口径差异已统一：旧 core/wgpu 的 `!= "0"` 口径下 `false`/`off` 曾被当作「开」，现一律为「关」。
- **本附录是全集**：全仓 `HYGUI_` 前缀标识符共 **54** 个（含 `build_android.ps1` 侧的 `HYGUI_JAVA_HOME`），
  除 5 个单测占位（`HYGUI_TEST_KNOB_NO_ENV*`）与 1 个宏生成符号名（`HYGUI_UI_DEPS_<视图名>`，**不是**
  环境变量）外，其余 **48 条逐条在册**（A.2–A.8）——其中 47 条是环境变量开关（A.2–A.7），1 条是编译期
  注入值（`HYGUI_UI_ASSETS_STAMP`，A.8）。2026-12-08 按解析站点逐个复核（`TriKnob::` / `env_flag` /
  `env_parsed` / `env_present` / `env_raw` / 直读 `std::env::var*` 六类），缺省档与合法域均以源码为准；
  **2026-12-09 随 M101·C8 新增 `HYGUI_LABEL_TEXT_INCR`（入 A.3），两个总数各 +1。**
- ⚠ **两处至今未收敛到手写口径的例外**（改行为前请按现状理解，别按 A.1 推）：
  `HYGUI_DISABLE_MSAA` 走 `std::env::var_os` 的**旧口径**「非空且 ≠ `"0"`」⇒ 设 `false` / `off` 会被当成
  「**已禁用**」，与统一口径**相反**；`HYGUI_METAL_XACT` 走**正向白名单** `"1" | "true" | "yes"` ⇒ 写 `on` /
  `yes` 之外的值（含 `enable`）一律为「关」。二者都**不是** `TriKnob`，无进程内切档能力。

### A.2 性能插桩与护栏（诊断开关）

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_PERF` | perf 单行日志总门（`perf\|<节点>\|<耗时us>\|<指标>`），CPU/GPU 两条链路同一口径 | `1` 开；缺省**关** |
| `HYGUI_PERF_SLOW_CB` | 慢回调墙钟阈值（us） | `>0`；缺省 16000（≈一帧 60fps） |
| `HYGUI_PERF_STALL_CB` | 回调停摆阈值（ms），同时是等锁告警门槛 | `>0`；缺省 3000 |
| `HYGUI_CB_TRACE` | 回调每轮入口抓栈（停摆 dump 附入口栈；取证开关，每轮毫秒级开销） | 缺省**关** |
| `HYGUI_RASTER_PROFILE` | tiny-skia 光栅分相计时与慢图元榜 | 缺省**开**；`0` 关（排除插桩对微基准的影响） |
| `HYGUI_CLIP_STATS_EVERY` | 遮罩缓存命中率日志间隔（次）。⚠ 该计数是**自进程累计、不逐帧归零**，只适合看长期命中率，**不能**用来读「某一帧的 mask 访问是否下降」（M101·C5 结清时踩过） | `>0`；缺省 600 |
| `HYGUI_CB_SAMPLE_MS` | 回调看门狗采样间隔（ms） | `≥50`；缺省 500 |
| `HYGUI_CB_DEADLOCK_MS` | 回调判死阈值（ms） | `>0`；缺省 = 停摆阈值 × 6 |
| `HYGUI_RENDER_DEADLOCK_MS` | 渲染档判死阈值（ms，只作用于渲染泵阶段） | `>0`；缺省 = 回调判死阈值 |
| `HYGUI_CB_WATCHDOG_ABORT` | idle 达此值（ms）→ 落盘后 abort（快速失败自愈） | 缺省 0 = **关**；建议 ≥ 判死阈值 × 3 |
| `HYGUI_CB_CANCEL_ON_STALL` | 判死时取消各视图在途回调 | 缺省**开**；`0` 退回「只报警」 |
| `HYGUI_CB_PRE_ABORT_MS` | abort 前钩子硬预算（ms，超时照样 abort） | `>0`；缺省 500 |
| `HYGUI_CB_GATE_WARMUP_MS` | 回调门禁预热窗（ms，窗内只留痕不判死） | 缺省 3000；`0` 关闭预热 |
| `HYGUI_CB_GATE_EXEMPT` | `fail` 档的**豁免名单**：逗号分隔的 handler 名或 `view:<id>`（trim + 转小写；空项与 `none` 被剔除——`none` 专供 CI 写「显式无豁免」而不留空串陷阱） | 复杂格式；缺省空名单 |
| `HYGUI_CALLBACK_GATE` | 慢回调处置档位：`warn`（只升级日志）/ `throttle`（丢弃**新到达**的同 handler 事件，首次触发必投通知）/ `panic`（`debug_assert!` 形态，仅 dev；release 等价 `warn`）/ `fail`（**CI 硬门槛**：单次阻塞型慢回调即落 `callback.gate.violation` 并 `exit(2)`，不等 L2/L3 计数） | 复杂格式（大小写不敏感，非法值按未设置）；缺省按构建模式 debug=`throttle` / release=`warn`；wasm 恒按构建模式 |
| `HYGUI_CB_YIELD_ROUNDS` | 回调泵一轮最多让出几轮（`advice §6.1`）；`0` 退回本项之前的「一次不让出」形态（对照取证用），非法值回落缺省 | `≥0`；缺省 8（`PUMP_YIELD_ROUNDS`） |

> ⚠ `HYGUI_CB_DEADLOCK_MS` 有一个**example 侧**的默认覆盖：`huiyu-gui-example` 开 `cb-hang` feature 时，
> 若该变量**未显式设置**，装配期会 `set_var` 成 `1500`（`huiyu-gui-example/src/lib.rs`）——这是为了让
> 「不开看门狗也会有 `callback.stall_scale`」那条验收腿能单独调大阈值。跑 example 的 cb-hang 夹具时读到的
> 判死阈值**不等于**框架缺省（框架缺省 = 停摆阈值 × 6 = 18000ms）。

### A.3 CPU 渲染链路旋钮（tiny-skia / vello-cpu / 控件层）

带 ⚑ 的是 `TriKnob` 三态旋钮：环境变量与进程内 `set()` 双通道，供同页 A/B。

| 环境变量 | 作用 | 缺省 |
|---|---|---|
| `HYGUI_PAR_RASTER` | 行带并行光栅总门（两后端共用）。`0` 强制串行一键回退；**显式设置**（含 `=1`）跳过 D2 自适应门、行为同旧版（微基准/A/B 用）；未设置时由自适应门按 C1 生效与否定档 | 编译侧：三个桌面 target 经 **target 专属依赖默认开** `hy-par-raster`（见 `huiyu-gui/Cargo.toml` 尾部注释），非桌面需显式 `--features hy-par-raster`；运行侧：缺省走 D2 自适应门，而 C1（`HYGUI_BAND_CULL`）默认关 ⇒ **实际恒串行** |
| `HYGUI_PAR_RASTER_BANDS` | 并行带数覆写（`1` = 不切带）。逻辑核数会超订内存带宽，按机型标定最优带数 | 未设置 = 逻辑核数 |
| `HYGUI_PAR_COPY` | copy 段（整幅 swizzle）并行的**独立**回退旋钮，与光栅并行分开归因 | **开** |
| ⚑ `HYGUI_BAND_CULL` | C1 带级图元裁剪：每带只画包围盒落在带内的图元 | **关**（标定结论：保持关） |
| ⚑ `HYGUI_DAMAGE_SPLIT` | C2 假全量拆多矩形提交 | **关**（滚动场景不放行，已标定） |
| ⚑ `HYGUI_OVERLAY_PARTIAL_BG` | C2′ 浮层背景快照局部化（`=0` 回退整幅 clone 路径） | **开** |
| ⚑ `HYGUI_TEXT_CACHE_CAP` | C4 文本位图缓存容量闸（防无界增长） | **开** |
| ⚑ `HYGUI_TEXT_SHAPE_CACHE` | C4 shaping/布局缓存（动态文本只重排变化行） | **开** |
| ⚑ `HYGUI_BLIT_CLIP_HOIST` | C5 文本 blit 裁剪判定外提（逐位等价） | **开** |
| `HYGUI_C3_HOVER_CLIP` | C3 hover 行裁剪总开关（控件内行区间裁剪） | **开**；`0` 回退整控件重绘 |
| `HYGUI_WIDGET_ROW_DIRTY` | C3 通用钩子（注册表级脏行 → 局部重绘） | **开** |
| `HYGUI_SCROLL_BLIT` | ScrollView 滚动 blit 快路径（**默认关**：分数 DPI 下有滚动残影缺陷，正确性优先） | **关**；`1` 临时打开做性能对比 |
| `HYGUI_CHILD_COAT` | 子件冗余铺底消除 | **开**；`0` 留 A/B 对照 |
| `HYGUI_CURSOR_ENTER_DEDUP_MS` | CursorEntered 兜底全量重绘的去重窗长（ms） | 200；`0` = 关闭去重回退旧行为 |
| ⚑ `HYGUI_LABEL_TEXT_INCR` | **M101·C8**（2026-12-09）：绑定文本变化时是否由 Label 自身的**上一帧真实足迹**回答「要不要整帧」——本件每帧都自铺不透明底色 + 自擦旧字（`prev_bg_w`/`prev_bg_alpha`/`prev_paint_h` 三项记账），只要新文本的足迹不越出自身布局盒就走**增量帧**（旧行为：`text` 一变就无条件 `needs_full_render`，一帧只改一个 Label 也把整树重绘）。判据唯一出口 `Label::text_change_needs_full_render`，越界/未渲染/盒尺寸非法仍升全量 | **开**；`=0` 逐字回旧语义（同 exe 一键 A/B）；真机效果见 [CpuPerfReport.md · §5.4 结论 5](huiyu-gui/roadmap/CpuPerfReport.md) |

> ⚠ **上表 ⚑ 旋钮的机制计数只有一部分进日志**：`perf\|raster.bands` 单行给 `drawn=/ratio/text_hit=`，
> 而 `shape_hit` / `blit_hoist` / `swizzle_px` / `damage_*` / `text_evict` 五项仅存在于 `Burden::snapshot()`
> （其唯一消费方 `ab_m101_bench` 工装已于 2026-12-05 删除）⇒ 真机侧**复采不到**，做 A/B 时别把这些指标
> 当成可用读数。缺口登记与结清依据见
> [RoadmapFinished · 2026-12-08 M101 CPU 侧结清批次](huiyu-gui/roadmap/RoadmapFinished.md#roadmapmd-已结清项的外移归档2026-12-08-m101-cpu-侧结清批次)。

**core 侧脏渲染分腿的日志节点（受 `HYGUI_PERF` 总门，CPU/GPU 两条链路共用）**——实现见
[`huiyu-gui-core/src/common/perf.rs`](huiyu-gui-core/src/common/perf.rs) 模块头与 `app.rs::render_dirty_window`。
六条分支各有自己的节点，**不要把它们当同一个「渲染耗时」求平均**：

| 节点 | 对应分支 | 备注 |
|---|---|---|
| `perf\|render.full\|<us>\|…` | `needs_full_render \|\| !frame_reusable` 的全量支（排在其余三支**之前**） | 拆 `lock_wait/draw_tree/overlay/present` |
| `perf\|render.incr\|<us>\|…` | 只重画脏件 + 背景恢复的增量支 | 拆 `draw/present`；⚠ 是单帧渲染耗时、**不是帧间隔** |
| `perf\|render.ovl_removed\|<us>\|…` | 浮层关尽（**2026-12-09 随 C8 新增**） | `path=restore`（有背景快照，只恢复 + 补画脏件）/ `path=refull`（无快照，退回整树）——两腿差一个量级，故单列该列 |
| `perf\|render.ovl_add\|<us>\|…` | 浮层新开 / 重注册 | 含 `save_background_smart` |
| `perf\|render.ovl_only\|<us>\|…` | 仅浮层脏、**不重画基础层** | 带 `base_redraw=false` |
| `perf\|render.ovl_base\|<us>\|…` | 有浮层 + 基础层也有脏件 | 带 `base_redraw=true` |

以上六行的 extra 统一带 `dirty=<脏件数>/<总件数>`；**2026-12-09 起全量支与增量支也追加 `ovl=<浮层条目数>`**
（新出口 `WidgetRegistry::overlay_count()`），以便把「overlay 存在时的 full/incr」单独切出来。其中**后四条 overlay 分支此前**零计时
（即 §5.4 登记的可观测性缺口①），背景见该报告 §5.4 末「两个 G0 自身的可观测性缺口」。

### A.4 GPU 直出链路（wgpu）

| 环境变量 | 作用 | 缺省 |
|---|---|---|
| `HYGUI_GPU_COMPOSITE_SCISSOR` | composite 趟增量帧的脏区 scissor 收窄（评审清单 §二′ 口径的「G1」，= Roadmap M101 **§5·G3** 的第三子项；⚠ 与 M101 §4 瓶颈表编号**错位一格**，引用前先看 CpuPerfReport §5.4 头部的编号对照） | **开**；`0` 一键回退全屏合成；wasm 恒启用 |
| `HYGUI_DISABLE_MSAA` | 强制不给 Scene3D 建 4x MSAA 管线（`GpuContext::pipeline_msaa4` 留 `None` ⇒ 视口自动降 1x）。逃生场景：某些驱动「管线能建、但 resolve 实测不生效」。**与性能无关的开关**——GL 后端下 Scene3D 整体不可用是 naga 翻不出 GLSL 所致，与本开关无关（已真机取证） | 缺省**关**（即照常尝试 4x）；⚠ 旧口径「非空且 ≠ `0`」⇒ `false`/`off` 也算禁用，见 A.1；非 `TriKnob` |
| `HYGUI_STREAM_MAX_LAYERS` | 一个 `StreamHub` 愿意承接的**流层数**上限（`advice §6.3`，M105 P0）。上限理由不是显存而是 present 热路径固定开销：每层每帧一次 `write_buffer` + 一次 draw call + 一次锁；`0` 会造出「永远申请不到层」的注册表，故越界一律夹住并留一条 warn | 缺省 **8**；合法域 `1..=32`（`MAX_LAYERS_HARD_CAP`）；进程内读一次；亦可 `StreamHub::with_max_layers` 程序化指定 |

**GPU 分相日志的两个节点（M101·G0，2026-12-08 落码、2026-12-09 取证销项，受 `HYGUI_PERF` 总门）**——实现集中在
[`huiyu-gui-render-wgpu/src/gpu_perf.rs`](huiyu-gui-render-wgpu/src/gpu_perf.rs)。取数夹具为 example 侧压力页
`ui/ac/m101_gpu_probe`（`--hy-start-view=ui/ac/m101_gpu_probe` 直达，五段扫描 dyn_text / video_frame /
overlay_toggle / all_three / idle），真机读数与结论见
[CpuPerfReport.md · §5.4](huiyu-gui/roadmap/CpuPerfReport.md)：

| 节点 | 触发边界 | 字段 |
|---|---|---|
| `perf\|gpu.raster\|<us>\|…` | **一次 `render_pass` 落帧批次**（恒 2 pass + 1 submit）；一帧多次 flush 就出多行 | `encode_us,submit_us,us_per_draw,draws,draws_shape,draws_image,draws_text,glyph_new,shape_calls,upload_bytes,tex_upload_bytes,atlas_upload_bytes,tex_created,pass_count,msaa,cs,win` |
| `perf\|gpu.copy\|<us>\|kind=…` | 一次「纯拷贝型」提交 | 公共 `kind,encode_us,submit_us,bytes,win`；`kind=save_bg` / `restore_bg` 另给 `frame=WxH`（restore 再带 `full_damage=1`），`kind=scroll_blit` 另给 `moved=WxH,dy=` |

⚠ **口径五条（读 GPU 日志前先看）**：① `encode_us`/`submit_us` 是 **CPU 侧墙钟**，wgpu 提交异步无栅栏 ⇒
**答不了「GPU 跑了多久」**；② 行是**批次边界不是帧边界**，多窗口靠 `win=` 区分；③ 与 `present.surface`
的命名**有意不同**——那边把单位写进值（`flush=120us`），本节点键名带 `_us`、值纯整数，便于脚本直接做除法；
④ `cs=1` 表示本批 composite 脏区**真收窄**（`composite_scissor()` 返回 `Some`）——本帧首趟 / 本批无命令 /
脏区并集 ×2 ≥ 整幅 / 本开关关 时为 `cs=0`；`shape_calls` 只计**真做 CPU shaping** 的次数（缓存命中不计），
故它是 M101·G2 验收句里「`Buffer::new` 次数」的可读代理；⑤ 累加器每行 `take()` **无条件归零**，读数是
「本批次增量」而非「自进程累计」（与 `HYGUI_CLIP_STATS_EVERY` 那条相反）。
**vello-cpu 后端至今零插桩**（不在 G0 打点位内）。

### A.5 链路选择与平台

| 环境变量 | 作用 | 取值 |
|---|---|---|
| `HYGUI_SURFACE` | mac CPU 软渲档强制回退 softbuffer 呈现（Metal 表面构造失败也会自动回退） | **只认一个字面量**：trim 后大小写不敏感等于 `softbuffer`（`env_raw` 手比，不走布尔口径）；其余任意值等同未设置 |
| `HYGUI_METAL_XACT` | mac 旧同步呈现模式（D6/T3 前的兼容路径，仅 mac）：置真后 `requires_main_thread_present()` 为真，core 会把非主线程 present 回投主线程 republish | 缺省**关**；⚠ **正向白名单** `1` / `true` / `yes` 三值——写 `on` / `enable` 都是「关」，见 A.1 |
| `HYGUI_METAL_RESIDENT` | **M102·T3** Metal 驻留纹理通路：脏区局部 `replaceRegion` 进自建三缓冲纹理 → 整幅 blit 进 drawable（`TriKnob`，mac 与 iOS 共用，每帧读一次以便同进程 A/B） | 缺省**关**（无真机读数；`=1` 开，任一环节失败自动退回直写通路）。⚠ 每帧读一次 = 一次 relaxed 原子 load，档位本身进程内 `set()` 即时生效 |
| `HYGUI_RENDER_SCALE` | 渲染分辨率封顶系数（压低重载交互帧的光栅像素数，不改输入坐标口径） | `0 < r ≤ 4`，越界或解析失败 ⇒ 回退入参缺省；**`OnceLock` 只在建窗时读一次**，故它只是「初值」——运行期动态切换走 `global_api::set_*_render_scale` |
| `HYGUI_TEXT_SUBPIXEL_ORDER` | LCD 子像素排列（BGR 扩展屏彩边抑制） | `bgr` ⇒ BGR；其余（含未设置）⇒ RGB；`OnceLock` 进程内读一次 |

### A.6 DSL 语义与绑定重放的对照开关（正确性，不是性能）

这四条改的是**行为剖面**而非耗时，缺省档都是「已标定后的正解」，`*_STRICT` 两条只为对照取证而存在。
⚑ 同 A.3，指 `TriKnob` 三态旋钮（进程内 `set()` 优先于环境变量）。

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_STRICT_DSL` | DSL **严格档**（`advice §4.2`）：把「只可能是写错」的构建期形态（`else` 之后还有条件分支、重复 `else`）从 `warn` 升级为**构建期 panic**，消息前缀 `[HYGUI_STRICT_DSL]`，CI 可据此把这类写法挡在合入前。默认关的理由：既有页面里可能已躺着一条无害的后置分支，为一条诊断把界面打崩不是框架该擅自做的取舍 | ⚑ `TriKnob`，缺省**关**；进程内旁路 `WidgetFactory::set_strict_dsl(bool)`（跑完须复位）；详见 [conditional_branch](huiyu-gui/documents/zh/conditional_branch.md) |
| `HYGUI_INPUT_EDIT_GUARD` | 绑定重放护栏（`advice §7.2`）：`Input` / `TextArea` 在「**本框聚焦** 且 **自上次被接受的推入后又改过内容**」时跳过 `value` / `text` 覆盖、光标也不弹到文末，避免陈旧模型值抹掉用户刚敲的字；**重新获焦**或推入被接受即解除（**失焦不清闩**——闩位兼作「框内文本归用户所有」的反写判据，见 `advice §8.1`）。作用域外一律照旧覆盖，应用侧 `set_widget_attr` 仍是强制归一的逃生通道 | ⚑ `TriKnob`，缺省**开**；`=0` 逐字退回旧剖面；进程内旁路 `WidgetFactory::set_input_edit_guard(false)`；详见 [input](huiyu-gui/documents/zh/input.md)、[textarea](huiyu-gui/documents/zh/textarea.md) |
| `HYGUI_SYNC_STRICT` | 低频事件收尾（阶段 ③）一律退回**全量回灰**，忽略视图侧脏字段集——回归保险兼判据 6 的对照面 | 缺省**关**（走最小重放）；详见 [widget_factory](huiyu-gui/documents/zh/widget_factory.md) |
| `HYGUI_REPLAY_STRICT` | 回调收尾的 ①② 两段（字段级最小重放 + 布局前置门）一律退回改造前的**全量**语义。与 ③ 的 `HYGUI_SYNC_STRICT` 配对，同一 exe 交叉跑两档即可量化降幅 | 缺省**关**；两档**终值恒等、只有成本不同**（由门禁 `strict_replay_stage_matches_min_replay_end_state` 钉住） |

### A.7 构建 / 打包工具用（`cargo hygui`，不是框架运行期开关）

这四条由 `huiyu-gui-build`（CLI 工具）与其内嵌脚本读取，**不影响应用运行行为**，故单列一组，别与 A.2–A.6 混用。

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_ROOT` | 显式指定项目根：workspace 根、**独立 crate**（非 workspace）目录、或仅含 `<crate>/` 的容器目录皆可（三者由 `normalize_root` 收敛）。指向不存在的目录 ⇒ 打一条警告并继续自动定位。独立二进制跨工程使用时尤为关键 | 缺省从当前目录逐级上溯定位，再兜底编译期清单目录的父级 |
| `HYGUI_KEYSTORE_DIR` | 工具生成的 release 签名身份存放目录（**仓库外**，跨 clean/clone 持久） | 缺省 `<用户目录>/.huiyu-android`（`USERPROFILE` → `HOME` → 相对 `.huiyu-android`） |
| `HYGUI_NO_PRECOMPRESS` | 跳过 web release 产物的 brotli / gzip 预压缩旁挂（缺 node 时也会自动跳过） | ⚠ **任意非空值即生效**（`var_os` + 非空判定，不走 A.1 布尔口径）⇒ 写 `HYGUI_NO_PRECOMPRESS=0` 同样是「跳过」 |
| `HYGUI_JAVA_HOME` | Android 打包的 JDK **显式指定档**，优先级最高：`HYGUI_JAVA_HOME` → 可用的 `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio / JetBrains JBR → 厂商 JDK 安装目录 → PATH 中 `<JAVA_HOME>\bin` 形态，取第一个 **≥17**（只有 JDK 8 的 `JAVA_HOME` 会被自动改用） | 由 `huiyu-gui-build/assets/build_android.ps1` 读取（不在 Rust 侧）；详见 [§10 打包发布](#10-打包发布) |

### A.8 编译期注入与易混淆标识（不是运行期开关）

| 标识 | 说明 |
|---|---|
| `HYGUI_UI_ASSETS_STAMP` | `build.rs` 算出的 assets 内容指纹，经 `cargo:rustc-env` 注入（三处：`huiyu-gui/build.rs:243`、`huiyu-gui-example/build.rs:243`、`huiyu-gui-build/assets/rust-template/build.rs:243`）。⚠ **2026-12-08 复核：全仓无任何 `env!` / `option_env!` 消费方** ⇒ 目前是**孤儿值**，改它不会有任何可观察效果。它**不承担**「改 `.ui` 就强制重编」的职责——那件事的机制是 `#[view]` 宏把资源编译期烤进二进制，改 `.ui` 后须 `cargo clean -p <crate>` 强制重烤（见 [§4](#4-ui-文件语法) 末与 [§11](#11-自定义扩展组件) 的同一口径）。登记在册待决定「接线还是删除」 |
| `HYGUI_UI_DEPS_<视图名>` | `#[view]` 宏为每个视图生成的依赖登记**结构体名**（`huiyu-gui-macros/src/lib.rs:1117`），**不是环境变量**；列在此处只为把它从 `HYGUI_` 统计里排除，避免误当开关 |
| `HYGUI_TEST_KNOB_NO_ENV*` | `huiyu-gui-common/src/knob.rs` 单测里的**占位名**（刻意不设这些变量），非对外开关 |

### A.9 性能标定数据从哪来

开关的标定依据（哪些开、哪些关、为什么）见 [`huiyu-gui/roadmap/CpuPerfReport.md`](huiyu-gui/roadmap/CpuPerfReport.md)
（CPU 链路）与其中引用的 GPU 轮结论；采集方法：`HYGUI_PERF=1` + `scripts/parse_perf_v4.py` 按 ANGLE 分段聚合 p50/p95
（该脚本与 A/B 驱动已随 2026-12-05「整理文件夹」提交 `ff9267d` 从工作区删除，取回命令见该报告 §6）。
仓内的隔离微基准工装（`#[ignore]` 的 `ab_m101_bench` / `diag_par_diff`）已于 2026-12-05 结清删除，
读数与取回路径记在该报告 §2.4；新增同类基准前先看该节，避免再造第二份夹具。

📍 **GPU 直出链路的分相读数**单列该报告 **§5.4**（M101·G0，2026-12-09 取证）；取数夹具是 example 侧压力页
`ui/ac/m101_gpu_probe`（三合一：overlay + 动态文本 + 视频帧，五段扫描）——**同类 GPU 分相取证请复用它，别再新建第二份夹具**。
⚠ 该页跑在 **scale 1.00 / 1080×720**，与同报告 §5.3（2800×1960 / scale 2.00）的绝对毫秒**不可比大小**，
跳节引用前按同一 scale 重跑。

**另有两条不带 `HYGUI_` 前缀、但框架/工具确实认的环境变量**（列此以免被当成「只读 HYGUI_」的漏网）：
`WGPU_BACKEND=vulkan|dx12|gl|metal|webgpu`（后端名语法见 `wgpu::Backends::from_comma_list`）由
[`huiyu-gui-render-wgpu/src/lib.rs`](huiyu-gui-render-wgpu/src/lib.rs) 的 `instance_from_env()` 读取，
未设置时与 `Instance::default()` 逐位等价——桌面三后端取证矩阵（含 GL 下 Scene3D 不可用的复现）全靠它；
`RUST_LOG` 是 tracing 的标准变量，`cargo hygui` 在 **debug 档**下仅在用户**未设置**时注入 `RUST_LOG=debug`
（已设则沿用其值），运行档不碰。

---

## 13. 相关资源

- 分组件文档目录：`huiyu-gui/documents/`（组件索引见本文 [§2 组件总索引](#2-组件总索引)；可检索站点见 [§12](#12-roadmap)）
- 英文手册：[ReadMe-en.md](ReadMe-en.md)（精简版：简介 / 组件索引 / 快速开始 / DSL 语法 / 绑定 / 事件 / 布局 / 打包 / 自定义组件）
- 内置示例：`assets/zoo.ui`、`assets/animation.ui`、`assets/login.ui`、`assets/course_list.ui` 等
- 示例工程：`huiyu-gui-example/src/view/`
- 权威源码：`huiyu-gui-core/src/component/widget/widget_trait.rs`（`create_widget`）、`huiyu-gui-core/src/event/event.rs`（`EventType`）
