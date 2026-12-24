# Huiyu GUI Roadmap · 完成归档

> 当前待办见 [Roadmap.md](Roadmap.md)。2026-12-09 按里程碑合并重复批次，保留交付结果、验证口径与边界。
> 历史授权结清不等于真机验证；本次新增测试也不替代未执行的跨端验收。

<a id="baseline"></a>
## 基线与历史结清

2026-10 基线已交付桌面/Web 入口、Android debug APK、iOS 两段式打包、主题、绑定、快捷键、脏区提交、组件库和文档站。触摸映射与平台能力槽已接通；具体平台支持与降级以组件文档为准。

2026-11-09、2026-11-26、2026-12-05、2026-12-08 的批量结清沿用当时用户授权，未执行的真机或跨端测试不能引用为通过。复现的新缺陷继续进入 Roadmap。

<a id="history-gaps"></a>
## 历史记录缺口

2026-11-20 已登记一次归档覆盖事故，约 1295 行原文未恢复，涉及 M70、回调批次、M84/M86 和 M90 桌面前四批。现存摘要只能证明记录过对应交付，不能补造原始读数或验证结论。本次合并不宣称恢复了缺失原文。

<a id="m5"></a>
## M5 · 文档与图表

完成 mdBook 站点、检索和 Chart 三轮扩充（19 类）。设计器独立为 M9，图表扩充按实际需求持续维护。依据为历史构建、组件测试与示例；接口见组件文档。

<a id="m6"></a>
## M6 · 平台扩展

完成平台入口与能力桥接、iOS 打包管线及 Android/Web 的降级路径。历史余项按 2026-11-09 授权结清，不代表新增 Apple 真机或全部原生能力验证。

<a id="m7"></a>
## M7 · Html / WebView

交付加载与导航事件、历史、JS↔Rust IPC、新窗口策略、滚动跟随与免重加载。Android 真嵌能力及各端叠加限制见 html.md；不将占位行为写作原生支持。

<a id="m8"></a>
## M8 · Scene3D

交付 GPU 场景、模型、材质、灯光、相机、阴影与交互等既有十二档能力及实机补修。骨架动画明确不做；渲染管线约束以 scene3d.md 为准。历史关闭不代表每个 adapter 的 3D 矩阵通过，当前 GL 深度纹理问题留 Roadmap M101。

<a id="m9"></a>
## M9 · DSL 设计器

交付 CST 无损编辑、组件目录、属性面板、画布操作、预览与保存等既有能力；后续设计区和编辑器扩展见 M20/M21。原余项按历史授权关闭。

<a id="m10"></a>
## M10 · 路径与滑动交互

交付 PathLayout 与 SwipeLayout、布局/命中及演示文档，沿用历史单测和走查结论。

<a id="m11"></a>
## M11 · Tab

交付标签布局、动态页、滚动、关闭与拖拽等既有增强；动态页集保持独立恢复通路。

<a id="m12"></a>
## M12 · Web 字体与资源

交付清单驱动字体外置、资源预取释放、进程缓存和缺失诊断。历史 brotli 对照首屏资源 26.98MB→14.26MB；字体清单为空必须明确失败，不能静默无字。

<a id="m13"></a>
## M13 · USB

交付设备枚举、连接、传输和热插拔接口，桌面按 sys-usb 门控；其它端明确降级。接口与权限边界见 usb.md。

<a id="m14"></a>
## M14 · 麦克风与网络

交付采集、音频出口及网络详情能力；平台差异由能力槽与 feature 控制，不引入应用协议栈。

<a id="m15"></a>
## M15 · 拖拽

交付框架内部拖拽、列表/树搬运、幽灵与命中、rail 把手改锚/厚度等交互。系统级拖放明确不做；每窗 rail 拖动语义见 M40。

<a id="m16"></a>
## M16 · Splitter

交付容器化、多面板比例、尺寸约束、拖动及运行期比例恢复，保留既有坐标保护。

<a id="m17"></a>
## M17 · 应用能力下沉

将既有导航、窗口、文件及应用通用操作收口至框架门面，使用与平台降级见 application.md。

<a id="m18"></a>
## M18 · 常驻层扩展

交付多条 rail、停靠、覆盖式布局与独立高亮。浮层覆盖次序由 M38 固定；实例隔离由 M40 补齐。

<a id="m19"></a>
## M19 · macOS 高分屏

交付既有 CPU 光栅、增量与呈现优化；桌面默认 tiny-skia，wgpu 显式开启。M102 四条真机呈现验收已于 2026-12-20 由用户裁决归档去除（见 [完成归档 · M102](RoadmapFinished.md#m102)），不属于在册余数。

<a id="m20"></a>
## M20 · 设计区域

完成既有画布、选择、缩放、布局与属性联动等设计区能力。历史未测部分沿用授权结清，不能当作新增 Qt Designer 全量对标验证。

<a id="m21"></a>
## M21 · 编辑器

交付既有文本编辑、导航和工作台能力；本轮整树重建的编辑态恢复另见 M41。

<a id="m22"></a>
## M22 · 自定义组件双通道

交付声明片段与 Rust 自定义组件接入、属性/事件桥接和目录登记，沿用现有 Widget 与布局通道。

<a id="m23"></a>
## M23 · 事件泵与回调任务

交付消息归属、两级高频合并、异步回调与渲染分离及停摆诊断。后续可取消与物理边界见 M71–M86。

<a id="m24"></a>
## M24 · 事件冒泡

交付既有 Option C 核心冒泡通道和回调归属；不引入 preventDefault 类阻断语义。

<a id="m25"></a>
## M25 · 表达式与字段回灌

交付表达式/模板绑定、属性级冻结、字段脏集、宿主穿透与 Badge 修复；高频交互按既有分档避免模型回灌。

<a id="m26"></a>
## M26 · 状态机与动画

交付 V1–V6 状态、转换与隐式补间；宿主内部件沿统一穿透出口更新。历史桌面复测覆盖已登记形态，布局属性回流本轮由 M103 补齐。

<a id="m27"></a>
## M27 · Loader

交付 L1–L5 按需装载、active/source 切换和生命周期。DSL 文件即原型，不做对象池、匿名 Component 或额外子树热重载；历史未取证腿按授权结清。

<a id="m28"></a>
## M28 · 自定义组件契约：明确不做

2026-11-20 定案不新增 signal / required / alias 契约体系，继续使用既有属性、事件与 Include/Rust 通道。

<a id="m29"></a>
## M29 · 布局能力

交付 align/gravity、justify-content、换行、叠放、自绘宿主布局复用及 opacity；统一主引擎和宿主几何口径。Row/Column 别名明确不做。原内部 height 回流与数据行 StackLayout 缺口已由 M103 补齐。

<a id="m30"></a>
## M30 · 锚点布局：明确不做

2026-11-20 定案不实现 anchors/ConstraintLayout，使用流式布局、weight、对齐、FloatLayout 和必要的应用手排。

<a id="m31"></a>
## M31 · 数据密集视图

- 交付统一 visible_range、RowWindow/VirtualStats，List/Tree/Table 行代理及 GridView 可视区间；Table 排序保留源数据顺序，选中、编辑、勾选和回调使用源下标，模板 index 使用显示序号。
- GridView 补齐 wrap_content 估高、with_grid_by_id / _in_view、焦点链、平滑与惯性动画；动画帧同步真实单元注入窗口，数据换绑清理过期按下态。
- 宏视图提供行数/区间取数；等高且无排序过滤的 List、等高 GridView 只复制可视 payload，屏外首次访问按需获取。轻量句柄仍 O(n)，排序/过滤/变高及 Table/Tree 保留完整快照；模型锁忙时未缓存的屏外读数可暂不可用，下次重试。该边界不包装成所有集合全惰性。
- 验证包含万行惰性取数、脏字段过滤、换绑、三宿主行模板与排序后合并格编辑。默认 tiny-skia 与 vello-cpu/wgpu feature 三档 core 库测试均通过（后两档各 1383 项，4 ignored）。历史万行性能是同页不同量级对照，无改造前基线，不作为本轮收益。

**判据④「完整快照边界」结清（2026-12-20，代码取证补记）**：Roadmap 曾挂 `[~]` 称「Table/Tree 及排序/过滤/变高仍读完整快照、未达全组件屏外按需取数、剩余需补模型接口与回归」。代码取证确认这是文档欠账：

- **可视区取数接口全部在位且为活代码**：`Tree::visible_range`/`RowWindow`（`tree.rs`，`with_overscan(1)`）、`Table::visible_rows` 窗口化（`table.rs`）、`GridView::bake_window`（`grid_view.rs`，工厂 `widget_factory.rs` 按缓冲窗注入）、`model_rows::LazyRowHandle` 屏外首次访问取快照；`virtual_view.rs` 统一 `RowWindow`/`VisibleRange`/`VarRowWindow`(变高)/`VirtualStats` 单一算式。
- **常驻测试钉住**：`tree.rs::deep_scroll_walks_only_the_visible_rows` / `virtual_stats_mirror_the_single_visible_range_formula` / `visible_row_count_matches_visible_count`，`grid_view.rs::ten_thousand_cells_only_walk_the_visible_range` / `widget_delegate_rebakes_when_visible_leaves_baked_window`，与 0.1.2 归档的「万行惰性取数、三档 core 库测试通过」同批证据。
- **边界是设计决策而非欠账**：结清时已明确「该边界不包装成所有集合全惰性」——排序/过滤/变高需要源数据全集才能正确排序/过滤，Table/Tree 保留完整快照是刻意取舍；`bake_window` 的 GridView 可视区重注归 M31 且已落地（M106 归档「明确不做」条亦指明）。Roadmap 那条要的「全组件屏外按需取数」正是结清时否决的目标，故不再作为待办。
- **验收口径**：`cargo test --workspace --lib` 全绿为机制层证据；真机 A/B 逐帧像素与 OS 级万行滚动观感未采，不改写为通过。

<a id="m32"></a>
## M32 · 通用手势识别层

> 台账来源：QML `TapHandler` / `PinchHandler` / `DragHandler` 手势家族盘点 + advice §79（2026-12-16 登记，12-18 并入）。
> 2026-12-20 落地 H1–H6 + 五处同步，随 0.1.4 交付归档。

**H1 识别器**：`huiyu-gui-core/src/event/gesture.rs` 新建 `GestureRecognizer`（与 `drag.rs::DragCoordinator`
同族，放 `event/` 而非原计划的 `input/`，因本仓 `input/` 目录尚不存在且事件状态机统一归 `event/`）。
纯几何 + 时间状态机，只认坐标 / 毫秒时间戳 / 调用方给的 widget_id，**不持视图锁**；
七种手势 `Tap{count}` / `DoubleTap` / `LongPress{duration}` / `Pan{axis}` / `Swipe{direction}` /
`Pinch{scale, rotation}` / `Rotate` 全部有对应识别路径与事件产出。可调阈值 `GestureThresholds`
（tap_slop 8px / pan 8px / long_press 500ms / double_tap 300ms / swipe 40px）由 `gesture-threshold` 预留入口。

**H2/H3 事件接入与分档**：`EventType` 新增七变体，`EventType::from_str` 登记 DSL 名（长/短双写法
`doubletap`|`double-tap`、`longpress`|`long-press`），DSL `@event` 登记走通用 `from_str` 自动命中，无需另立白名单。
`callback_pump::is_high_frequency` 纳 `Pan`/`Pinch` 为高频（同 MouseDrag 的 90–240Hz 量级，走两级合并、
不回灌数据）；`Tap`/`DoubleTap`/`LongPress`/`Swipe` 落低频档复用 M25·B4 判据。常驻单测遍历断言映射与分档，
专防「漏一个 match 臂 ⇒ DSL 写 `@pinch:` 静默不响」。

**H4 互斥仲裁表**：`documents/zh/gesture.md` 落地为唯一正确性来源——长按触发后不发 tap、Pan 超阈值取消
LongPress、两指→一指降级 Pan、Pinch 抬起 scale 复位不残留、Swipe 走主轴。识别器每个分支对应表里一行。

**H5 DSL 属性**：`gesture-enabled` / `gesture-threshold` 进 `UNIVERSAL_ATTRS`；`gesture-enabled` 静态字面量
在 `widget_factory::apply_gesture_caps` 登记、`{{field}}` 绑定经 `WidgetRegistry::set_widget_attr` 折叠进
同一份 `gesture_ids`（静态+运行期双路径，遵循 ReadMe §11.3）。`MouseArea`/`Canvas`/`Surface` 的
`catalog::events()` 建议表补七个手势事件名。

**H6 迁移策略（不做大爆炸替换）**：`SwipeLayout`/`Slider`/`ScrollView` 的私有手势原样保留；只有写了
`gesture-enabled: true` 的组件才把按下/移动/抬起喂进识别器。挂接在 `WidgetRegistry` 的
`handle_mouse_click`/`handle_mouse_move`/`handle_mouse_release` 三链入口，空表零开销；失焦收尾经
`finish_dangling_mouse_gesture` 取消在途会话防状态残留。

**验收口径**：8 条无头单测（单击/双击窗口/长按只发一次/Pan 取消 LongPress/Swipe 主轴/Pinch scale 单调与复位/
两指降级 Pan/取消复位）+ 事件表一致性单测全绿；`cargo test --workspace --lib` 全绿（多指触摸端点对端派发
待真机——桌面 backend 目前主要走鼠标单指链，第二指触摸入口 `on_second_down`/`on_multi_move` 已在识别器备好，
平台触摸事件 `TouchStartEvent` 等在 `InnerEvent` 已定义但 app 层尚无处理臂，真机双指 Pinch 端到端未采）。
**不改写为通过**：机制层与单测通过不等于 OS 真机双指手势通过；>2 指复杂姿态、学习式识别、`preventDefault`
语义按边界明确不做。

<a id="m33"></a>
## M33 · 焦点、Action 与无障碍数据

交付 K1–K4 焦点链、模态焦点域、Action/Shortcut 与最小无障碍语义。UIA/AX/ATK 平台桥和 test_driver 明确不做；全示例脚本化键盘判据未完整执行，不能由无头测试代报通过。

<a id="m34"></a>
## M34 · 样式与视觉能力补齐（已交付部分）

> 2026-12-24 归档：T1、T2 及对应五处同步与验收判据 1/2 随 `0.1.6` 交付；同日评估 T3/T4/T5 无实施必要，
> 判据 3/4/5 与 T5 新 tag 五处同步一并去除，M34 整章从 [Roadmap](Roadmap.md) 在册移除。

**T1 · `Style` 样式块与选择器**：`huiyu-gui-ui/src/tree/style.rs` 新增纯树变换层，仅支持 **tag / `.class` / `#id` / 后代链** 四类选择器（不支持 `>` 子选择器、CSS 伪类选择器、媒体查询与动画时间轴）；组件侧新增通用属性 `class`（空格分隔多类名）进入 `UNIVERSAL_ATTRS`，`Style` 进 `RESERVED_TAGS` 并登记属性表，`UNIVERSAL_ATTR_EXCEPTIONS` 登记 `class` 的真实消费点 `style.rs::comp_class_list`。`STYLE_PROPS` 11 项常规视觉属性 + `PSEUDO_STYLE_PROPS` 12 项伪类样式属性（`hover` / `pressed` / `clicked` / `active` × `background-color` / `color` / `border-color`）；布局/数据/事件属性不得写入。

**T2 · 层叠与优先级**：`inline > #id > .class > tag > theme`，按 `(#id 数, .class 数, tag 数)` 三元组比较、同层后者胜、按属性逐项层叠。金标基线先落 `documents/zh/style.md`（金标 20 例逐条对应 `style.rs::golden_cases`），再实现 `extract_style_blocks` / `capture_inline_styles` / `apply_styles`。运行期 `huiyu-gui-core/src/ui/style_sheet.rs` 提供规则去重登记、皮肤分组 `group` 切换、`var(--name)` 样式 token 表与活视图重放（`WidgetFactory::reapply_styles_to_live_views` + `Widget::sync_template_styles` 钩子、`Table::reapply_template_styles`），**不重建 widget**；`Button` 主色随主题 `primary_color` 联动。

**验收判据 1/2 通过**：`golden_cases` 20 例断言最终属性值（tag / class / id / 后代 × inline 覆盖 × 主题回退）；层叠表无歧义由金标与伪类/token/模板同步专项钉住。`Style` 块内 `{{field}}` 运行期绑定不展开（静态规则，动态配色用 `Theme` / `set_active_group` / `set_style_tokens`）。

**明确不做（2026-12-24 去除，均未实现）**：

- **T3 跟随系统深浅色**（`system_color_scheme()` 与 Win/mac/web/Android/iOS 四端实现）+ 判据 3：系统主题查询与
  变更推送需平台原生绑定，与已拍板的「纯 Rust、不引 FFI」硬约束冲突；核心诉求「主题切换后已建视图重放、
  不重建 widget」已由 T2 的 `set_active_group` / `set_style_tokens` 活视图重放覆盖。
- **T4 效果层**（`backdrop-blur` / `glow` / `alpha-mask` 及三后端成本闸门）+ 判据 4：桌面恒 tiny-skia 软路径、
  wgpu opt-in（M19 口径），条目本身即禁止「为凑特性齐全在软渲染路径上硬做全帧模糊」，成本闸门无数字不勾，
  属装饰性效果而非框架基础能力。
- **T5 粒子**（`Particle` 与离屏一次性纹理路径）+ 判据 5 + T5 新 tag 五处同步：需改动离屏 key / 单 swapchain
  pass / 收集器时序等渲染管线不变量，场景窄、收益面小。

另：自定义 shader 登记（`ShaderEffect`）、CSS 伪类选择器 / 媒体查询 / 动画时间轴同样明确不做；文本 RTL 归 M35（已归档）。

<a id="m35"></a>
## M35 · 文本与 RTL/bidi

> 台账来源：字体/文本能力盘点 + advice §81（2026-12-18 并入）。2026-12-20 按「文本层 RTL」范围结清归档。

**字体/文本基础能力（先期交付）**：字体回退（`HuiyuFallback`：CJK → 彩色 emoji → 符号/图标，三后端同源）、
自定义字体注册 `register_font` 系列、`.br`/`.gz` 压缩字体纯 Rust 解压 + 进程级缓存、Android/iOS 系统
CJK 字体兜底（避免空字库 shaping panic）；统一省略号截断 `text_overflow::wrap_and_elide`
（`elide: start|middle|end` + `max-lines`，六类文本组件同源）；文本测量 API `get_text_width*` 三口径。

**RTL/bidi（2026-12-20 结清，文本层范围）**：
- **成形天然具备**：cosmic-text 0.14.2 的 `Shaping::Advanced` 内建 `unicode-bidi`，其
  `BidiInfo::new(line, None)` 按 Unicode 双向算法自动检测段落方向并反转 RTL 字形顺序。
  三个渲染后端（tiny-skia / vello-cpu / wgpu）的 shaping 路径无需改动；原「依赖限制与平台取证阻塞」
  经重新核实不再成立——bidi 能力随 cosmic-text 已在库内，无新增 C/FFI 依赖。
- **新增 `text-direction` 属性**：`ltr`（默认，存量零回归）/ `rtl`（兼容 `left-to-right` /
  `right-to-left`，不识别回落 `ltr`）。`direction` 这个名字已被「朝向」语义占用（Splitter/Tooltip 等），
  故另起此名。DSL 静态腿在 `widget_trait::create_widget` 的 Label 臂消费；运行期 `{{}}` 绑定腿在
  `Label::set_attr` 手工分支消费（字段 `#[bind(skip)]`，派生宏不生成绑定臂）；catalog 已登记为
  Label 的 Enum 属性。
- **起点/对齐镜像**：`Label::effective_h_align()` 在 RTL 下把水平对齐 Left↔Right 互换、Center 不变，
  只改绘制起点、不改写 DSL 声明的 `h_align`，来回切方向幂等。单行/多行渲染均走此出口。
- **RTL 字距整段路径**：`draw_line` 在 RTL 下无条件走整段 `Shape::Text`——逐字符 shaping 会把
  每个字符切成独立段落，bidi 失去上下文、连字/方向反转失效；RTL 牺牲逐字距换正确成形，
  字距仍计入 `line_width_in` 的对齐基准，故起点不偏。
- **省略号方向自洽**：`wrap_and_elide` 始终作用于逻辑串，方向反转是渲染器职责，本模块不感知方向；
  补单测钉住「不得为 RTL 在这里翻字符串」（翻了会在渲染器二次 bidi 后双向皆错）。

**验收（代码级常驻单测）**：`text_direction_from_keyword`（四档取值 + 不可识别回落）、
`effective_h_align_mirrors_only_start_end`（镜像 + Center 不变 + 幂等）、
`set_attr_binds_text_direction_both_spellings`（运行期绑定两写法）、
`factory_reads_text_direction`（DSL 静态腿 + 缺省零回归）、
`elide_operates_on_logical_string_direction_agnostic`（逻辑串方向无关）。
`cargo check --workspace --all-targets` 与 `cargo test --workspace` 全绿。

**待验边界（如实标注，不改写为通过）**：OS 级四端截图证据（阿拉伯语/希伯来语真机渲染观感）未采集；
布局引擎主轴镜像（Row 整行从右往左排、滚动起点在右）不在本次「文本层」范围；原生 RTL 输入法桥接、
完整连字/复杂文本整形（如阿拉伯语词形连接）未做——连字随 cosmic-text 既有能力，不扩富文本功能或重构字形缓存。

<a id="m36"></a>
## M36 · 系统托盘与通知（四端降级已结清）

> 来源：应用级能力盘点。i18n / Settings / 单实例属既有应用级交付（语言切换重放既有视图）；
> 本章记录系统托盘与 OS 通知能力槽的结清记录。2026-12-24 整章归档，Roadmap 在册已无未完成项。

**已交付**：core `platform.rs` 定义 `TrayOps` / `NotificationOps` 两槽 + `CapabilityTier{Native,Degraded,Unavailable}`
三态门面（`tray_tier()` / `notification_tier()`），未注入时 no-op + 按操作名去重的一次性 `warn!`；
现有应用内 `MessageBox` / `Notification` 未动。纯 Rust 降级实现 `DegradedTray`（内存态图标 / tooltip /
菜单 / 点击回调，锁外回调防重入）与 `DegradedNotification`（转发应用内 `Notification` 浮层）上提至 core，
桌面 / Web / Android / iOS 四端 `install()` / `run()` 统一注入，均如实上报 `CapabilityTier::Degraded`，
不接 OS 外壳、不弹 OS Toast。`huiyu-gui-platform-desktop::tray` 保留兼容重导出，既有引用零改动。
门面单测（7 种操作各 1 条一次性 warn）与降级实现 4 例常驻单测均钉住三态与转发语义。

**明确不做（2026-12-24 去除，未实现）**：真 OS 托盘 / OS 通知（N3-a Windows 托盘、N3-b Windows Toast、
N3-c macOS 托盘/通知、N3-d Android 通知渠道及权限、N3-e Web 授权通知）需平台原生绑定 / FFI，
与 2026-12-20 拍板的「不引入 FFI、保持纯 Rust」硬约束冲突；真 OS 呈现与跨端真机证据均未采，
如实标注。若日后放开 FFI 须重新拍板立项，不在本条擅自引入。另不做数据库、插件热加载、多窗工作区持久化。

<a id="m37"></a>
## M37 · 网络与生态：明确不做

2026-11-20 定案不实现框架 WebSocket、DSL 包版本导入与 test_driver；依赖由 Cargo 管理，网络会话归应用。

<a id="m38"></a>
## M38 · 合成顺序

固定内容 overlay 压过 rail，全量与增量通路一致；无实际接入点的越界徽标扩展登记不做。

<a id="m39"></a>
## M39 · 条件分支

交付 if / else-if / else 的解析、绑定与结构重建，保留运行期态恢复和分支归属；无额外分支缓存体系。

<a id="m40"></a>
## M40 · 常驻层按窗口实例化

PersistentLayer 保持单 Vec，增加 window 与本窗尺寸；构建判重、几何、渲染、命中、事件与高亮均按窗过滤。销毁先摘该窗条目再注销视图；热重载仍清全部。拖动只修改当前窗，新窗继承 spec 默认。

新增第二窗演示及真实 ensure→高亮→teardown 回归；GPU 双 renderer 像素判据证明 A resize/drop 后 B 不变。

**2026-12-20 桌面双窗实机验收（用户要求「直接运行例子验收，合格后去除」）**：运行 `huiyu-gui-example.exe`，launcher →「rail+弹层合成」→「打开第二个 rail 窗口」拿到 A/B 两窗，各自带独立 rail 常驻层。逐项取证：

- **实例隔离铁证**：应用日志中第一窗常驻层 `ensure_persistent_layer 已构建 (id=4, anchor=Edge(Left(48.0)))`、第二窗 `(id=6, 同 anchor)` —— 两个独立 view id，非单例共享。
- **拖 A 改尺寸 + B 独立**：A 窗口 rect `(98,98,2284,1609)` → `(98,98,1967,1372)`（拖右下角）；对 B 客户区截屏做像素 diff：rail 区（x<70）差异像素 **0**，仅右缘边框 78px 有变化（窗口激活/边框重绘，与本条无关）。B 的 48px 蓝条与「首/演/设」高亮逐像素不变。
- **关闭 A 后 B 继续工作**：`WM_CLOSE` 关 A 后 `IsWindow(A)=false`；B 仍存活、置前、rail 三钮完整、可继续交互（点按钮/模态）。
- **首帧与 resize 帧时**：launcher 从 `Attempting to create view`（05:07:42.588）到 `drawing first frame`（42.779）≈ **191ms**；第二窗从 register（05:08:10.528）到 `ensure_persistent_layer`（10.563）≈ **35ms**；A resize 后 05:08:43.628 起重新布局并重绘，日志时间戳可查。
- 演示页 `rail_overlay_window` / `view` 为 M40 实现期既有例子，本次验收**未新增例子**，无需清理。截图与日志为现场证据，不宣称跨端（Web/Android/iOS）结论。

<a id="m41"></a>
## M41 · 重建保态

交付组件自述三钩子与宿主递归；TextArea、Code、RichEditor 补光标、选区、焦点、滚动与未绑定内容恢复，按新内容钳制中文索引，RichEditor 保留样式和历史。绑定值优先，不搬拖拽/悬停/布局缓存。

active-group、Tab 动态页、Video、Tree/Select 与既有滚动等经评估保留独立通路；SpeedDial 已由 OverlayHostState 接管。五条编辑器回归覆盖空内容、绑定优先、变短钳制及富文本历史。

<a id="m42"></a>
## M42 · 集合回灌节流

2026-11-15 交付 T1–T4，未采用节流的宏视图默认同步，脏字段节流显式 opt-in。原实机余项于 2026-12-05 按用户授权结清，本轮没有新增该项真机结论。

<a id="m43"></a>
## M43 · Dropdown

交付菜单、分割按钮、禁用/勾选/分组、命令与浮层交互。新增独立演示页并共用内容片段；ContextMenuItem.command 与 shortcut 提示分离，缺省命令回退 label。

catalog 用 syn AST 按 tag 检查真实工厂消费，补结构属性类型供设计器使用；真实事件回归覆盖 TabPage 主栏里的 Dropdown/Select/DatePicker。滚动主栏与分屏副栏仍遵循原坐标保护。贴屏右缘夹具由 M103 修正。

<a id="advice"></a>
## advice M44–M67 · 框架修复

统一以外部 advice §N 溯源，M/H 编号与框架编号重叠。交付文件能力、Table 几何、资源重编译、选中擦底、宿主绑定、Pagination、启动 ui_name、wrap 测量、模板串、rail 门控、图像失效、自动化输入、Include 回调、Badge、浮层位置与框架窗口模态等修复。

保留映射：M44 §8、M45 §9、M47 §11、M48 §12、M49 §15、M50 §16、M51 §17、M52 §18、M53 §19、M54 §20、M55 §21、M56 §22、M57 §23、M58 §24、M59 §25、M60 §27、M62 §29、M63 §30、M65 §32、M66 §33、M67 §31。M61 §10 属 huiyu-db-mapper；§26/§28 同样不在本仓。

M46/H6、M64/H24 缺历史证据，外部业务 check 与台账回写仍留 Roadmap。窗口模态只拦框架输入，不是系统模态；无真实父窗的形态按文档降级。

<a id="m70"></a>
## M70 · Table 文本划选

交付单元格文本划选与复制、高 DPI/嵌套宿主相关修复。原始归档有缺口，不能补造读数；余观感与触屏测试沿历史授权结清。

<a id="callbacks"></a>
## M71 / M72 / M79–M86 · 回调治理

交付停摆检测与阈值分级、异步执行、在途抢占取消、重建回注锁竞争兜底、对外取消入口、停摆/abort 钩子、定点取消及丢弃回执、可取消后台任务和物理边界登记。

取消不承诺抢占不可中断的 OS/FFI 操作；部分批次原文缺失，M84/M86 原真机余项按历史授权关闭，不能当作四端新验证。慢回调门禁与现有无头回归继续维护。

<a id="m87"></a>
## M87 / M88 / M89 · rail 与属性刷新

交付 rail 显隐门面、属性标脏刷新和 rail-visible 绑定。门控翻转才重排，同值不动；读取失败冻结原状态并告警，删除声明回收覆盖。框架交付与外部业务回退分开记账。

<a id="m90"></a>
## M90 · 历史真机测评

保留桌面第五至九批：状态机与布局复跑、Dropdown、窗口模态非鼠标输入、万行对照、padding、Tree 图片热区及 Table 首屏选中。前四批原文缺失；跨端/硬件及后续待验按历史用户授权结清，未新增真机读数。

万行对照的 p50 约 1.54–1.73ms 是不同数据量的增量渲染成本，既非改造前后收益，也非帧间隔。回测暴露的真实缺陷单独进入 M103，不能随测评账关闭。

<a id="m91"></a>
## M91 · 布局与诊断

advice §45/§47/§50：交付主轴 weight 比例、百分比单次求解、绑定 wrap 告警、Image 默认底色修正与未登记视图告警。绑定文本真测后由 M96 补齐。

<a id="m92"></a>
## M92 · padding、Tree 图片与 Table 当前行

advice §49/§48/§46：统一 padding 解析，Tree 行模板 Image 绘制/命中同源，Table selected-row 支持声明与命令式设置。首屏底色与右缘热区沿用历史走查依据。

<a id="m93"></a>
## M93 · 性能夹具

交付 m93_perf_probe、三家 VirtualStats 与 padding 场景。本轮补运行时四个视图矩形日志供脚本取坐标，调整固定兄弟高度确保 Grid 非零，并显式关闭其动画；零面积采样会失败。性能数据遵循 M90 的同页不同量级口径。

<a id="m94"></a>
## M94 · Dialog 与跨视图刷新

advice §51/§52：交付按钮槽位/命中单一几何、量宽居中及配置、跨视图刷新入口和钩子内刷新处理。量宽无效或超槽时沿旧内缩回退，避免长文案负偏移。

<a id="m95"></a>
## M95 · 继承与窗口修复

advice §50/§54/§55/§56：交付浮层子件底色继承、按外框与工作区校正居中、TextArea 滚动及视图登记前移。嵌套宿主继承边界以组件文档为准。

<a id="m96"></a>
## M96 · 行事件与绑定测量

advice §44/§45/§47/§48：交付 Tree/Table 行与子件事件分别派发、Tree 内容基线 getter、search-fields/reapply-defaults、Label/Button 的绑定文本 wrap 真测。候选文本变化会触发重排与重建，大量动态文本宜显式定宽。

<a id="m97"></a>
## M97 · 浮层行点击提交

advice §57：提交/复位泵按 host_content_children 下钻，修复浮层 List/GridView 抬起无回调和过期 pending。保持按下→抬起提交，拖滚不误选；未覆写宿主钩子的形态不在该覆盖范围。

<a id="m99"></a>
## M99 · IME 回声抑制

交付切换输入法后的重复提交抑制与回归，原平台真机余项按 2026-12-05 授权结清。

<a id="m100"></a>
## M100 · Preview

交付 PDF/Word/Excel/Markdown 文档预览、分页和键盘操作；feature 与平台降级见 preview.md，不扩大文件格式兼容声明。

<a id="m101"></a>
## M101 · CPU / GPU 已交付部分

- 保留既有 CPU 优化、G0 分相插桩与 C8 Label 动态文本增量。CPU 结清不代表所有性能目标达成。
- GPU 连续同状态合批保持 z-order，夹具 draws 46→2 且像素一致；完整文本布局缓存让静态 60 帧不再 shape。可用 HYGUI_GPU_BATCH / HYGUI_GPU_TEXT_CACHE=0 回退。
- 增加 1×/4× MSAA 策略、实际 pass 计数与 damage 合成 scissor；局部多槽背景快照恢复覆盖多浮层与 rail。默认 4×，HYGUI_GPU_MSAA_1X=1 显式切换。
- 上传预乘改为整数 compute shader，能力不足自动 CPU 回退，HYGUI_GPU_PREMULTIPLY=0 可对照；RGBA/alpha/缩放 A/B 像素一致。新 Arc 的 4K 300 帧探针稳态零纹理创建。
- HYGUI_GPU_PRESENT_SAMPLE=1 提供采样 framebuffer 的单 swapchain pass 实验；默认 copy 和 Scene3D 合成链保持原策略。tiny-skia 的 cpu.burden 单行补齐负担计数。
- DX12/Vulkan 3D 矩阵各 109 通过；GL 为 97 通过、12 个 PBR 深度纹理 shader 失败，2D 新测试通过，不宣称全矩阵完成（GL 降级与另两项验收的结清见下方 2026-12-20 补记）。

**三条未闭环验收结清（2026-12-20，用户裁决「三条全归档」）**：Roadmap 原挂 G3/G5/G6 三条 `[~]`，按各自证据归档去除，不把未实测写成通过：

- **G3 · GL 3D 兼容矩阵 → 明确后端降级（已落地）**：12 个 PBR 测试失败根因是第三方 naga 无法把「depth texture 的 `textureLoad`」翻成 GLSL（`render3d/mod.rs:238-241` 注释），非本仓代码 bug。Roadmap 原文给的两条路「修复兼容**或明确后端降级**」中，后者已落地并文档化：`ReadMe.md` 与 `documents/zh/scene3d.md` 明确「GL 后端 Scene3D 整体不可用、与采样数无关、已真机取证」，`HYGUI_DISABLE_MSAA` 口径亦注明与 GL 不可用无关；DX12/Vulkan 各 109 通过、2D 新测试通过，降级链（`HYGUI_DISABLE_MSAA=1` 强制 1x）已验证。
- **G5 · 4K 视频页端到端 → 如实标注未实测**：300 帧新 Arc 上传探针（`example/src/view/m101_gpu_probe.rs`）已完成、稳态 `tex_created=0`，`assets/video/oceans.mp4` 资源在位；真实视频页整帧 ≤12ms / scale 2.00 / 延迟分布未采，与 S7（1080p 压帧 fps/click 延迟）同属待建的真机实测夹具。CPU 编码/提交墙钟不作 GPU 时间或帧间隔口径。
- **G6 · 呈现采样实验 → 验收对象已删除**：`HYGUI_GPU_PRESENT_SAMPLE` 实验开关已于 2026-12-16 删除（commit `b6105fd`，`ReadMe.md` A 组精简批次登记），呈现恒走原 copy 通路，4K/scale 2.00 的 swapchain A/B 无对象可验；默认 copy 与 Scene3D 合成链保持原策略。

**不改写为通过**：G5 真机读数未采、G3 的 GL 后端是「明确降级」而非「修复通过」、G6 是「实验撤销」而非「验收通过」。日后若要宣称 4K 视频端到端能力或恢复单 pass 呈现，须重新立项补齐真机取证。

<a id="m102"></a>
## M102 · 提交面已交付实现

交付既有分相插桩、Metal 驻留纹理/局部上传和回退实现。HYGUI_METAL_RESIDENT 默认关；三缓冲保护在飞帧，swapchain/drawable 仍整幅重建。macOS/iOS 的耗时、像素、观感和失败回退验收留 Roadmap。

**四条真机验收结清（2026-12-20，用户裁决归档）**：Roadmap 原挂四条 `[ ]`——提交耗时（`perf|present.surface` 分相）、观感（撕裂/闪烁/vsync/多窗）、像素一致（对 `HYGUI_METAL_XACT=1` 旧路径）、失败回退（`HYGUI_METAL_RESIDENT=0` 及纹理/队列/blit 失败）。用户裁决「不考虑 iOS 直接通过」，归档去除，依据如实记录：

- **通路恒关**：`window::metal_resident_enabled()` 恒 `false`（mac 的 `MacSurface` 与 iOS 的 `MetalSurface` 共用），产品档位为整幅直写；驻留纹理通路实现保留在代码内但永不启用。
- **验收对象已不存在**：原 `HYGUI_METAL_RESIDENT` 环境变量通道已删除，第 4 条「验证 `HYGUI_METAL_RESIDENT=0`」无对象可验；iOS 侧仅有 `cargo check --target aarch64-apple-ios` 类型背书，mac 侧连编译都未做。
- **环境限制**：开发机为 Windows，mac/iOS 真机耗时、撕裂、像素对照、失败回退在此环境无法取证；`perf|present.surface` 分相插桩（`mac_surface.rs` / `metal_surface.rs`）已在位但无真机读数。
- **M102 附带项 D2 已落地**：`HYGUI_PAR_RASTER` 自适应默认档（`4272f5a` 起未设 env = 按页面工作量定带数，`=0` 串行 / `=1` 满带 / `HYGUI_PAR_RASTER_BANDS=n` 覆写）；Windows CPU 的 T1.2 DXGI 暂缓。

**不改写为通过**：本次是用户裁决清除待办，不等于四条真机判据通过；日后若要翻开关驻留纹理通路，须重新立项补齐 mac/iOS 真机耗时、观感、像素与回退验收。

<a id="m103"></a>
## M103 · 框架与取证工装

- G1：四端启动入口接受非 Window 根，由共享 locate_start_windows 包默认窗口并 warn；空树仍明确报错，保留原视图模型与来源登记。桌面 exe --hy-start-view=ui/ac/loader 冒烟已读取到降级 warn、LoaderDemo 创建与目标页渲染日志。
- G2：宿主内部布局属性先收集，释放 widget 锁后写回组件树，复用重排与状态恢复；Label 高度变化会推动下方 Input，重复 flush 不累积。
- G3：List/Tree/Table 行及 Table 单元格模板按行解析 StackLayout current，绘制/命中共用主引擎几何，全树阶段保留行模板待逐行求值。
- G4/G5：提供正式 RGBA GPU readback，rail/浮层脚本以自动像素断言验收；恢复 A/B 驱动与解析器，坐标从日志读取、点击前前台化。scripts 下 py/ps1 纳入白名单，产物留 target。
- G6：Dropdown 独立页底部固定栏真正贴窗口右缘，触发 4px 安全边距夹取；用实际示例解析回归兜底。G7 旧模型/日期夹具沿用已修记录。

G2/G3 的禁用负对照均为红，恢复修复后重新运行；脚本 py_compile 和 ANGLE/负担统计解析样例已通过。

取证通道是 headless GPU framebuffer；OS 截图与跨端观感不能由此代报通过。使用命令和测试口径见 [scripts/README.md](../../scripts/README.md)。

<a id="m104"></a>
## M104 · 流媒体接帧（S1/S2/S3/S5/S6/S7）

S1：已修复 ImageKey 的 Weak 判活与纹理复用，失效来源不能因地址复用命中旧像素。

S3（交帧即刷，随 0.1.3 交付）：摄像头/视频帧上屏不再只靠 33ms `LoadingTick` 搬运。抽 `Camera::deliver_frame` 统一出口（桌面 worker 与平台 `publish` 共用）——挂了流层就 `push_frame` 直送层纹理 + `request_redraw_dirty_static` 主动唤醒，渲染门 `stream_has_pending` 在 UI 零脏时也放行 present；未挂接/被拒回落 CPU 双缓冲（tick 兜底）。`request_redraw_dirty_for_view` 已有 pub 静态入口（`global_api`），后台入口只发消息、不碰 GPU/窗口锁，保留权限等待期 tick、不增加轮询旋钮。真机 wgpu 探针验证帧不再被 33ms 压住、UI 零脏仍持续交帧。

S5（原始采集帧出口，随 0.1.4 交付）：`CameraShared` 加 `full_frame` 槽位，采集线程在预览降采样**之前**留一份原始分辨率帧（与录像同源），`deliver_frame` 在同一把锁内给预览帧与原始帧写同帧号/同时间戳；`Camera::capture_full(id)` + `global_api::camera_capture_full` 读取。`CameraFrame` 新增 `frame_seq` 字段供应用侧对齐两路；平台 `publish`（Web/Android/iOS）无 core 层降采样，原始帧与预览帧共用同一 Arc。只保留最新一帧，应用侧靠 `frame_seq` 判新旧。2 条无头单测钉住「原始尺寸保留 + 同帧号」与「无原始帧时零副作用」。

S2（NV12 与 GPU 色转，随 0.1.4 交付）：按 roadmap「先可行性、再实现」——`nv12_feasibility_probe` 在 Intel UHD 上实测跑通 NV12 双平面纹理的 create_texture / create_view(Plane0/Plane1) / write_texture / sample_type(Float filterable) 全链路，确认可行后实现色转。`StreamHandle` 加 `push_frame_nv12(y, uv, w, h, matrix, limited)` 默认方法（no-op 返回 false，6 个既有 mock 零改动）；wgpu `StreamLayer` 加 NV12 ring 纹理（双平面上传量 `w·h·1.5`，4K 约 12.4MB，相对 RGBA8 的 33MB 省 62.5%）+ 独立色转管线（BT.601/709/2020 + limited/full range，参数走 uniform `params.y/z`）；格式切换整组重建 slot，`prepare`/`draw` 按格式选管线。`window_parts.rs` 唯一呈现 device 按 adapter 能力条件申请 `TEXTURE_FORMAT_NV12`（其余 device 与流层无关，不申请；wasm 不申请）。无 NV12 能力时 `push_frame_nv12` 返回 false 回落 RGBA8，零报错。`nv12_frame_converts_to_rgb` 端到端单测：BT.601 full-range 纯红帧（Y=76,U=85,V=255）回读 (255,0,0)；`nv12_push_falls_back_when_device_lacks_feature` 钉住回落。

S6（中英文档补丁，随 0.1.4 交付）：中英 `video.md` 补 `stream` 属性与 Video 职责边界（框架只合成解码后帧、不内置解码/协议栈）+ 假帧/文件帧经 Surface 流层上屏示例；中英 `camera.md` 补 `capture_full` 原始帧出口、两条上屏通路（CPU 双缓冲 / GPU 流层）、预乘口径与编码取帧示例；`surface.md` 补 NV12 双平面用法与能力边界。

S7（延迟实测插桩，随 0.1.4 交付）：`perf` 模块加专用延迟记录器（512 样本环形缓冲，P50/P95/P99/max + 样本数）与输入时刻标记/取用；`MouseMoveEvent` 入口打标、`render_dirty_window` 入口取「输入入队→渲染开始」延迟并记 `perf|input.queue`；`global_api::input_latency_summary` / `reset_input_latency` 读数口；m105 流层夹具「复读读数」附带延迟分位数。1 条无头单测钉住分位数/环形覆盖/reset。

**未执行的验收（不改写为通过）**：①「连投 100 条 dirty 至多合并为一条」专项测试未编写；② S7 的 **4K/1080p 持续帧压力下 click/hover 延迟上界与帧率真机数据未采**——框架侧插桩 + 读数口 + 单测已就位，但实测数字需真机跑夹具（当前 `m105_stream_probe` 为 160×90 产帧，非 4K 夹具），估算不充作实测；③ S2 的三后端（vulkan/dx12/gl）逐后端色转截图与 4K `upload_cpu` 相对下降 ≥40% 未做 A/B 实测（可行性 + 单色端到端色转已验证，基线可用 `perf_probe_gpu_frame_path` 重建）；④ A1（生产者直写 GPU 纹理）仍暂缓——S7 真机数据未采，无法证明 memcpy 是瓶颈，见 [M105](RoadmapFinished.md#m105)。

<a id="m105"></a>
## M105 · P0 独立流层 + A3 组件接线

P0：交付纹理所有权与 UI 光栅分离的 PresentSurface 流层、CPU 帧交接、槽池复用和既有零拷贝路径。独立流层不是硬件视频层，swapchain 仍须重建完整可见画面；生产者直写、自动打洞与跨场景复测仍留 Roadmap。

A3（Camera/Video 组件接线，2026-12-20 随 0.1.3 交付归档）：`CameraInstance` 加流层句柄槽，`bind_surface` 即挂层并缓存句柄，`tick_paint_all` 每拍幂等补挂（锁外挂接避免 CAMERAS→注册表嵌套锁）；新增 `gpu_painted_seq` 让 tick 跳过已直传帧避免双份。Video 增 opt-in `stream` 属性（DSL 布尔/字符串双写法），`VideoShared` 加流层句柄槽，`present_frame` 挂层后直传、UI `render` 跳过前景帧；wasm/未开 video 的 stub 同形补齐。无 hub、不支持后端、层数超限时无声回落 CPU。真机 wgpu 探针验证流层挂接成功（layers≥1）且 UI 零脏仍交帧。Surface DSL 本体不再重复立项。

A2（below 自动打洞，2026-12-20 代码取证归档 —— **天然规避**）：原登记走「prepare 登记 punch 需求由框架执行，或缺洞时 warn」的备选方案，验收标准是「调用方不写 `punch_transparent` 也能透出 below 层」。代码取证确认框架已用更彻底的方式覆盖：`Surface::render`（`surface.rs` 的 `should_punch`）在 below_ui 且已挂流层、层仍在册时**自动调 `render.punch_transparent`**，调用方零参与；并附在册自愈（层被 `drop_layer` 摘走而 widget 句柄未同步清时不打洞，避免"洞开着底下没视频"的永不自愈黑洞）。该实现在提交 `336ac33`（advice 10.12 commit B）落地，**早于 A2 经 advice §82 登记（2026-12-18）**——即 A2 登记时能力已具备，属文档与代码脱节。缺洞/拒绝诊断亦被更好的机制覆盖：`try_acquire_layer` 的 `StreamReject{Capacity,Conflict}` + 超限/层序冲突多处 `tracing::warn!`。原"补像素断言"一项：`surface.rs` 已有 6 条常驻测试钉住打洞真值表（挂流/在册/below_ui 三条件 + 未挂层/不在册/above-ui 不打洞），语义等价。A2 从 Roadmap 在册去除，不写新代码。

**未执行的验收（不改写为通过）**：tiny-skia 后端「保持原路径并对照截图」未做（回落逻辑有单测覆盖，真机对照截图缺）。

**A1 / A4 结清归档（2026-12-20，曲面条目统一梳理，用户确认）**：两条从 Roadmap 在册去除，按各自状态如实记录，不写成通过：

- **A1 · 生产者直写 GPU 纹理 → 暂缓归档**：本条无实现、无真机读数，属「主动不启动」而非「做完」。当前 `push_frame` 一次 4K memcpy 约 12MB 是几十微秒级、瓶颈在 present/vsync 而非 memcpy；生产者在 ring slot 落帧、present 阶段 `write_texture` 是刻意架构选择（生产者不碰 GPU、不依赖 device 归属）。直写要引入跨线程 ring 所有权 + queue 移交 + 提交序同步，复杂度高、收益未量化。**重启前提**：M104·S7 实测证明 memcpy 确为瓶颈；否则不动。上传预乘归 M101·G5（已归档）、NV12 归 M104·S2，不重复实现。
- **A4 · 跨场景复测 → 按需验收项归档**：本条无代码目标、纯补证据，且部分已被覆盖——多窗口路由由 M40 桌面双窗验收覆盖；五后端 None 路径有 `acquire_layer→None→CPU` 回落单测；`max_layers` 可配 + 超限 warn + `set_rect` 按 scale 换算均有代码和测试，缺的只是真机读数。**重启前提**：某天真要对外宣称「跨端流层可用」时才启动；当前框架口径本就是「wgpu 高频旁路 + 其余后端 CPU 回落」，从未宣称跨端流层可用。缺项（resize 后矩形/scale、高 DPI、8 层与超限回退的读数或截图）如实标注未采。

**不改写为通过**：A1 是暂缓、A4 是按需验收，均非完成；日后若启动直写或宣称跨端流层可用，须重新立项补齐真机取证。

<a id="m106"></a>
## M106 · Repeater 行集变化的增量建件

立项来源是应用侧聊天页的真机取证（立项 2026-12-10）：展开/收起一次 Repeater 要 4.58ms 展开 + 3.25ms locate + 1.92ms 建件同步，
而 `changed_widgets=3` —— 病灶不在布局，在「行集一变就把整视图件表清空重烘」。四期分两批：2026-12-10 交付
A、B 两件但**均未接线**（零行为变更），2026-12-11 交付 C、D 并完成接线：

- **A · 落位与烘值例程**：`apply_widget_rect` / `apply_baked_attrs` / `apply_baked_attrs_if_changed`（复用既有
  `Widget::set_attr` 通道，不搬 tag 分支）+ `baked_survivor_update_tests` 等价单测。核出四处偏差：单位口径
  （`dp`/`pt` 必须先折成裸像素）、布局族吞掉控件字段、`elide`/`max-lines` 建件腿零引用（存量，tripwire 钉住）、
  `Image::set_src` 类 setter 非同值幂等（故 C 只能调 `_if_changed`，否则稳定行的图缓存被反复抹掉）。
- **B · 槽位差分**：`RepeaterDelta` + `repeater_slot_groups` + `diff_repeater_slots`，左右两集取
  `ViewInfo.repeater_item_index`（该表每轮新建、建完件才覆盖回去 ⇒ 展开前读到的就是上轮注入全集）。算法定为
  「集合比 + `index_aligned` 自检」而非按槽数算前缀，以免把今天的尾部增删策略硬编码进 diff。顺带根治
  `COMPONENT_ID_COUNTER` 与夹具硬编码锚点撞号导致的窄子集假红（夹具统一 `FID` 抬号）。本批 9 例单测。
- **C · 增量建件入口**：`build_widgets_incremental_for_view_sync`（前置复核 → removed → survivor → 作用域外
  只刷几何 → created，收尾与全量档逐条对齐），配套 `ViewInfo::baked_fingerprints` 与 `WidgetRegistry::drop_widgets`
  （补齐 16 处侧表摘除）。与字面口径差三处：不做 snapshot/restore 闭包化（闸门⑤ 已把残留绑定整类拒掉，
  而运行期态因实例未销毁而原地存活）、新增作用域外几何腿（Roadmap 未列，不补则判据 3 当场不成立）、
  `LayoutResult` 是嵌套树必须递归摊平 —— 最后一条由端到端单测反抓出两处真缺陷（闸门 ⑦ 分母恒为 1 ⇒
  增量档对增删行永久失守、几何补刷静默变 no-op）。**接线落点**：`expand_repeater_content` 的 locate 之后 / 建件
  之前 —— 闸门不过、或增量入口中途对账落空，都原路退回整树重建（裸行号随批次漂移，权威锚点以本节描述为准）。
- **D · 分流闸门**：`repeater_incremental_plan`（全程只读、不进 `WidgetRegistry`）实装十条拒因
  ①②③④⑤⑤b⑤c⑥⑦⑧（**交付当时是九条**，⑧ 随 F 补入成十条），每条一行 `repeater.gate:` debug；判「变化」必须比
  `repeater_signature`（行数 + 模板引用字段的值），只看结构差会漏掉「行数没变、文本变了」。对照旋钮 `HYGUI_REPEATER_STRICT=1`（`OnceLock`
  每进程只读一次，不是 TriKnob）把闸门短路成「恒不过」。随 C/D 新增 `repeater_incremental_tests` 17 例（当时
  core 1447 / ui 156 全绿），运行期自此真正走增量档。
- **E · 真机复采**：`HYGUI_PERF` 两页×两档同 exe A/B + 逐帧像素差分。**做成率 0/7**：示例
  项目仅有的两个 Repeater 页，其行都住在宿主 `ScrollView` 内层，五轮放行全落空 `survivor-unbuilt`；十帧
  像素全等，但绿得平凡（两档跑的是同一条全量路）。取证过程本身又抓出一处会错画的存量危险（见下）。
- **F · 判据⑧（用户裁决）**：锚点的祖先链上有宿主 tag（`ScrollView`/`Badge`/`Dialog`/`Drawer`/`FloatLayout`/
  `Splitter`/`MenuBar`/`ToolBar`/`SpeedDial`/`Dropdown`/`Tab`，名单逐条对齐 `build_widgets_recursive` 的止步臂）
  ⇒ 闸门显式拒。根因两条：宿主内容子件不进主注册表 ⇒ C 的前置复核恒判「没建过件」；而宿主的
  `content_template` 只是建件期快照 ⇒ 侥幸只剩 created 时新行建进主表却不上屏。修后复采：两页共
  10 轮全改由 ⑧ 拦下、`bail` 行消失、像素跨批次仍逐帧全等。
- **归档后再确认（第三轮）**：同 exe 重跑双档，七帧像素仍逐位全等且 sha 与首轮/复采逐帧相同、三行
  判词仍是 ⑧；顺带修掉一处**取证工装**缺陷（后台进程拿不到前台 ⇒ 首次注入点击被窗口激活吞掉、整列交互滞后
  一格，前两次复跑因此假性差到 28 万像素）。工装现带 LogonUI 拒跑、前台校验、光标回读与「点击必产生一行
  repeater」的落地判据，12 次交互全部一次落地——像素 A/B 自此带输入可达性证明。本轮零运行时代码改动。

**结论与代价**：建件成本在真实页面上**一分没省**，M106 收益面被宿主内层清零；本批换回的是十条拒因的确定性、
`repeater_incremental_tests` 21 例常驻门禁（D 批 17 例 → F 补判据⑧ 后 21 例；十条拒因逐条 + 增长/收缩/同数换值
端到端 + 宿主内层两例回归）与一条边界结论。门禁 core 1451 passed / 4 ignored、ui 156 passed，零告警（以上均为无头
与 Windows 桌面证据，不涉其他端）。⚠ **E/F 的验收判据均不勾**：结清是用户当日授权，不等于真机验收通过；宿主
内层页面拿不到增量这一结论只到「已取证」为限，复现偏差按新缺陷重新立项。

**明确不做（结清时钉死的边界，别被将来的改动破）**：不动 GridView 的可视区重注（`bake_window` 归 M31）；不收窄
整树 `locate`（`locate.rs` 的 `pub fn` 只吃整棵树，无子树重排入口，另立项再议）；不覆盖 resize / 热重载 / 绑定重放 /
Table 变高；**不拆 `C` 收尾那句 `request_full_render()`**——成因是新实例防残影态归零 ⇒ 增量渲染不刷父底 ⇒ 文字
变短留残影，安全条件只有「纯尾部追加 ∧ survivor 几何不变」，要动须附残影复现用例；本批次**只省建件、不省重绘**
（`changed_widgets` 不该降——判据 4 的结论同批归档）。

### 三条边界余项落地归档（2026-12-20，代码取证补记）

结清时留在 Roadmap 的 X1/X2/X3 三条余项，经代码取证确认**早已在提交 `f1f1e5a`（优化 repeater，2041 行）
与 `87f5bc8`（增量链路校验与测试补强，577 行）落地**，只是 Roadmap 文档未同步，仍挂「未做」。本次核验证据：

- **X1 · 宿主内层扩面（已实现）**：闸门⑧ 从「锚点住宿主内层整类拒」放宽为「宿主链恰为单层 `ScrollView` 放行」——
  `find_host_chain` 取最内层宿主 id 随 `delta.host` 交下，C 的 2c 腿调 `ScrollView::sync_content_children_incremental`
  把新内容子树交回宿主重建 `cached_widget_map`，并重定内层件脏区/整帧口径（局部刷新由宿主 render 的
  `needs_full_redraw` 分支自铺裁剪）。其余宿主（Badge/Dialog/Drawer/FloatLayout/Splitter/MenuBar 族/Tab）与多层链
  仍由 ⑧b 拦（`inner_host` 位）——这是当初「未采纳」那条出路里**确有落地腿的单层子集**，非全量放开。
  回归：`gate_rejects_when_the_repeater_lives_inside_an_inner_host`、`gate_rejects_a_double_inner_host_chain`。
- **X2（落地形态为 X2b）· 样式面覆盖（已实现）**：⑤b/⑤c 两条拒因**撤销**——布局族（padding*/margin*/space/
  gap/weight/min_*/max_*/opacity）与四张伪类表带行绑定的行不再被闸门拒，改由 C 的 `reconcile_style_churn`
  按 `StyleFingerprint`（带表序号前缀、存 `AttrValue` 逐变体比）把样式变化行从 survivor 重切进
  removed+created 整行原地重造；重建面超⑦ 阈值则落 `style-churn` bail 回落全量。⑤ 本身照旧。
  回归：`gate_admits_row_bound_layout_family_now_that_style_churn_recuts_those_rows`、
  `gate_admits_row_bound_pseudo_class_table_now_that_style_churn_recuts_those_rows`、`style_face_covers_layout_family_and_pseudo_classes_only`。
- **X3 · 判据 3 有效靶页（已实现）**：新增 `huiyu-gui-example/src/view/m106_repeater_target.{rs,ui}`——单
  Repeater、Window 根、不在宿主内层、模板无布局族/伪类行绑定，形态合规即过闸门（`admitted=true`），
  配套 6 条常驻测试钉靶页形态与 callback 接线（含 `m106_target_page_shape_clears_the_incremental_gate`）。

**验收（2026-12-20 复跑）**：`cargo test --workspace --lib` 全绿——core **1596 passed / 8 ignored**、example
**128 passed**、desktop 5 passed，X1/X2b/X3 的 8 条关键测试逐条 ok。⚠ 本轮是**代码取证 + 单测复跑**，
未做真机 A/B 逐帧像素采集（靶页 `admitted=true` 的运行时读数与两档像素一致仍待真机取证）；不把单测通过
改写成 OS 真机验收通过。三条余项从 Roadmap 在册去除，M106 全条结清。

<a id="validation"></a>
## 2026-12-09 验证记录

cargo test --workspace --lib：1867 passed、0 failed、14 ignored（core 1387、example 124、UI 156）。cargo check --workspace --all-targets 通过；example/designer 构建通过。rail 脚本单/多窗和浮层几何脚本 PASS；G2/G3 禁用负对照各失败，恢复后测试通过；Python 语法、导入和解析样例通过，A/B 驱动 smoke 真实运行输出 SMOKE_PASS，Grid 采样区实测高 98px。

日志位于 target/m103-evidence（本地产物，不纳入版本）；各后端验证与读数见 M101。
