# 键盘焦点导航 focus_navigation

## 概述

框架提供一套**中心化的键盘焦点遍历**：按 `Tab` / `Shift-Tab` 沿「焦点链」在可聚焦件间前后移动，
`Enter` / `Space` 激活当前焦点件，浮层（Dialog/Drawer/FloatLayout）打开时焦点**封闭**在其作用域内、
关闭时**归还**给打开前的焦点件。全程无需逐件写按键逻辑，也不新增标签——只要组件命中可聚焦白名单
即自动参与遍历。

- 白名单口径（唯一来源）：`huiyu-gui-core/src/component/widget/focus_util.rs`（`is_focusable_tag` 等，纯标签、无依赖）。
- 焦点链收集 / 推进 / 模态栈 / 焦点环：`huiyu-gui-core/src/component/widget/widget_trait.rs`
  （`collect_focus_chain` / `WidgetRegistry::handle_key_event` / `render_focus_ring` / `sync_modal_frames`）。
- 源树快照：`WidgetRegistry::set_focus_source`（`WidgetFactory` 每次顶层建表后写入本视图折叠完毕的 `Vec<Component>`）。
- 调试 / 无头测试门面：`global_api::focus_next()` / `focus_prev()` / `focused_widget_id()`。
- 可运行演示：示例应用 `ac/focus_accessibility`（源码见 `huiyu-gui-example/src/view/focus_accessibility.rs`
  + `assets/ui/ac/focus_accessibility.ui`）。

---

## 1. 可聚焦件清单（写死文档，不靠猜）

`is_focusable_tag` 白名单——**只列实际具备键盘语义的组件**，命中者才进 Tab 焦点链：

`Button`、`Input`、`TextArea`、`RichEditor`、`Code`、`Select`、`DatePicker`、`ColorPicker`、
`Cascader`、`TreeSelect`、`CheckBox`、`Switch`、`Radio`、`Slider`、`Link`、`List`、`Tree`、`Table`、`Tab`。

- `TimePicker` 等仓内无对应 widget 的标签**不列入**（写了也不建件、无从聚焦）。
- 逐件 **opt-out**：任一可聚焦件写 `focusable: false` 即退出遍历，无需新增标签。

## 2. 焦点链的构建（`collect_focus_chain`）

从视图的**源组件树前序遍历**收集 widget id，入链条件全满足者方计入：

1. `is_focusable_tag(tag)` 命中白名单；
2. 未 `hidden`（复用 `locate::is_hidden_component` 口径，命中即**整棵子树**跳过、不下钻）；
3. `visible != false`、`enabled != false`、`disabled != false`；
4. 未显式 `focusable: false`；
5. 该 id 已在主注册表建件（`is_built`）——浮层内部件不在主表，交 §5 模态作用域处理。

**排序键**：`tab-index > 0` 者按升序**优先**排在前组；其余（`<= 0` / 缺省）按树序稳定排在后组。
`tab-index` 为整数属性（`AttrKind::Number`），写在组件上即覆盖其树序位置。

焦点链**每次按键现算**（`current_focus_chain`），故局部重建件后新链自动反映最新建件情况。

## 3. Tab / Shift-Tab 遍历

`WidgetRegistry::handle_key_event` 顶部拦截：

- `key == "Tab"` 且当前焦点件**不是**合法吃 Tab 缩进的文本编辑器（`Code`/`TextArea`/`RichEditor`）
  ⇒ **消费** Tab：`advance_focus(chain, current, forward = !shift)` 推进、置新 `focused_id`、
  对新件置起自身焦点态（若有）、标脏新旧两件、整帧重绘以刷新焦点环；返回失焦件产生的 `@blur/@change`
  事件（Tab 键本身不再派发业务）。
- 焦点落在 `Code`/`TextArea`/`RichEditor` 时，Tab **放行**给组件做缩进（`eats_tab_for_indent_tag`），零回归。
- 单行 `Input` 的 Tab 语义是「移到下一焦点件」，不在放行之列。
- 空链 / 当前 id 已脱链（销毁或被过滤）：`advance_focus` 前进取链首、后退取链尾（环绕）。

鼠标点击可聚焦件时，中心焦点指针会跟随到被点件（`focus_id_hit_in_chain` 取几何命中面积最小者），
使随后的 Tab 从此件续接遍历。

## 4. 键盘激活（Enter / Space）

- **Enter**（`handle_key_event`）：焦点件命中 `enter_activates_tag`（`Button` / `Link`）且实现了
  `Clickable` ⇒ 合成一条 `@click`。`Select`/`Table`/`Tab` 等的 Enter 仍由既有逐件逻辑负责，不在此列（避免回归）。
- **Space**（`handle_char_input`）：焦点件命中 `space_activates_tag`（`Button`/`Link`/`CheckBox`/`Switch`/`Radio`）
  且可点击 ⇒ 合成 `@click`。文本件的空格留给打字，绝不在列。

> 边界（诚实标注）：富交互件（Table 单元格移动、Tree 展开、Tab 切换等）的完整键盘语义仍由**各件既有**
> `handle_key` 承担，本里程碑只做「跨件遍历 + 基础激活」，不接管方向键通用网格导航。

## 5. 焦点可见样式（主题色焦点环）

`render_focus_ring` 在 `render_overlays` 末尾对 `focused_id` 件矩形画一圈 2px 圆角描边，颜色取
`theme.focus_ring_color`（**走主题色、不硬编码**）。仅对**无自带焦点态**的件画通用环
（`needs_generic_focus_ring`）；`Input`/`TextArea`/`RichEditor`/`Code`/`Select` 会置起自身 `is_focused`、
在其 `render` 里自绘聚焦边界，故**跳过**通用环（避免「双框」）。焦点变化即标脏新旧两件并触发整帧重绘。

## 6. 模态焦点域（K2：封闭 + 归还）

浮层（`Dialog`/`Drawer`/`FloatLayout`）打开时焦点应「锁在里面」、关闭后应回到打开前的焦点件。

- **模态栈** `modal_stack: Vec<ModalFrame>`：每帧记 `{ source_id, opener_focus, scope_ids }`——
  栈天然支持**嵌套**（两层 Dialog 各压各弹）。
- **压栈 / 出栈**由 `sync_modal_frames` 按各宿主当前 `is_visible` 对账：检测到新可见宿主即 push
  （`opener_focus` 记打开前的 `focused_id`），检测到已关即自顶向下 pop 并 `pop_modal_and_restore`
  **归还**焦点（`focused_id = opener_focus`，若该件仍建件存活则置起其焦点态、标脏）。
- **封闭**：`effective_focus_chain` 在栈非空时只取**栈顶** `scope_ids` 子序列循环 ⇒ Tab 出不去；
  栈顶作用域件全为浮层内部件（不在主注册表）时退化用 `scope_ids` 原序，保证仍在域内循环。
- **浮层内部件**：Dialog/Drawer/FloatLayout 的内容子件不在主注册表，其可聚焦 id 经宿主新增钩子
  `Widget::focusable_inner_ids() -> Vec<u64>`（默认空；三宿主遍历各自 `content_children` 递归、
  命中白名单者交出）纳入 `scope_ids`。
- **Esc** 关系：既有 `Escape → dialog.hide()` 链**不动**；归还逻辑挂在 hide 之后（下一次按键入口的
  `sync_modal_frames` 对账时自然出栈归还）。

## 7. 属性登记与门禁

- `focusable`（`AttrKind::Bool`）、`tab-index`（`AttrKind::Number`）进 `catalog::UNIVERSAL_ATTRS`；
  消费点分别在 `collect_focus_walk`（读 `focusable` / `tab-index` 字面量）⇒ 满足门禁⑭
  `every_universal_attr_has_a_consumption_point`。

## 8. 已知边界与不做

- **判据 5（键盘可达性回归 = 脚本化按键序列 + 无头断言）不再依赖独立 `test_driver` 门面**：
  该门面已于 2026-11-20 整体拍板「明确不做」（决策与影响面存档见 `docs/roadmap/RoadmapFinished.md` 的
  「网络与生态（明确不做）」节）。替代路径有两条：
  1. **无头回归**：复用既有焦点单测（`focus_chain_tests` / `focus_modal_tests` / `a11y_tests` 的表驱动与
     脚本化按键序列用例）与示例页测试对真实 `.ui` 的焦点链 / Tab 顺序 / 无障碍树投影断言；`global_api`
     提供无障碍查询（`query_accessibility_tree`）与事件注入（`trigger_widget_event(_by_id)`）；
     `focus_next` / `focus_prev` / `focused_widget_id` 需当前真实窗口，无头侧驱动同实现的
     `WidgetRegistry` 方法（辅助函数仅放 `#[cfg(test)]` 或示例测试模块，不新增公开 API）。
  2. **真按键脚本**：走平台级输入注入工具（Windows `SendInput` / macOS `CGEvent` / 自动化脚本；历史脚本
     `scripts/hy_gui_probe.ps1` 当前仓未含的 `pkey enter` 读数可作真机取证参考），框架内不内置驱动门面。
- **明确未做**：屏幕阅读器实机取证（Windows 开发机，VoiceOver/讲述人无法本机取证，且 UIA/AX/ATK 原生桥显式不做）。
- 不做焦点动画、不做方向键通用网格导航（Table/Tree 局部行为维持既有）、不做可视化焦点编辑。

## 9. 实现位置

- 白名单：`huiyu-gui-core/src/component/widget/focus_util.rs`。
- 链收集 / 推进 / 拦截 / 焦点环 / 模态栈：`huiyu-gui-core/src/component/widget/widget_trait.rs`。
- 源树快照写入：`WidgetRegistry::set_focus_source`（由 `widget_factory::register_view_with_box` 顶层建表后调用）。
- 门面：`huiyu-gui-core/src/common/global_api.rs`（`focus_next` / `focus_prev` / `focused_widget_id`）。
- 常驻测试：`widget_trait.rs` 的 `focus_chain_tests`（混合容器走查、tab-index、过滤表驱动、hidden 子树截断、
  `advance_focus` 环绕/脱链、文本件放行、脚本化 Tab/Shift-Tab/Enter 序列）+ `focus_modal_tests`（模态栈 LIFO、
  `sync_modal_frames`、封闭与归还、`focusable_inner_ids` 钩子、嵌套模态内脚本化移焦）+ `a11y_tests`
  （无障碍投影与 `query_accessibility_tree`）+ 示例 `focus_accessibility.rs` 测试（真实 `.ui` 的 Tab 链顺序与无障碍树投影）。

---

## 相关

- [声明式动作 action](action.md)（`Enter`/`Space` 激活的 Button 常绑定 Action）
- [无障碍 accessibility](accessibility.md)（同一源树的可访问性投影）
- [对话框 dialog](dialog.md) / [侧滑抽屉 drawer](drawer.md) / [悬浮窗 floatLayout](float_layout.md)（模态焦点域宿主）
