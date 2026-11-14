# Drawer 侧滑抽屉

## 概述

抽屉（Drawer）是从窗口边缘（左 / 右 / 上 / 下）滑出的面板，常用于筛选面板、详情面板、导航菜单等需要临时占用一侧空间的交互。Drawer 与 Dialog 同属 Overlay 浮层，放在页面根（或 `Window`）下、而非 ScrollView 内，不随滚动偏移，也不参与主布局排布。

面板由**全窗半透明遮罩 + 贴边面板 + 标题栏（含 ✕ 关闭按钮）+ 自定义内容区**合成；`placement` 决定贴边轴：左 / 右抽屉占满窗口高度（宽度由 `width` 控制，缺省 30%），上 / 下抽屉占满窗口宽度（高度由 `height` 控制，缺省 30%）。

## 代码演示

### 基础用法

声明时默认隐藏（`visible: false`），由按钮回调触发显示。

```qml
Window {
    # ... 页面内容
    Drawer {
        placement: right
        width: 30%
        title: "个人信息"
        visible: false
        close-on-click-modal: true
        @close: "on_drawer_close"
    }
}
```

```rust
#[callback]
async fn open_drawer(&mut self) {
    huiyu_gui::core::common::global_api::show_drawer_by_ui_name(&self.ui_name);
}

#[callback]
async fn close_drawer(&mut self) {
    huiyu_gui::core::common::global_api::hide_drawer_by_ui_name(&self.ui_name);
}
```

完整示例见组件示例库「侧滑抽屉 Drawer」一页：页面片段 `huiyu-gui-example/assets/ui/ac/drawer.ui`，抽屉本体声明在
`huiyu-gui-example/assets/ui/ac/all_components.ui` 的 shell 根部，回调在 `huiyu-gui-example/src/view/all_components.rs`。
（Drawer 本体须放在 shell 根 / 页面根，不能放进 `content_slot` 这类会局部重建的插槽。）

## Drawer Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placement | 滑出方向（贴边轴） | string | `left` / `right` / `top` / `bottom` | `right` |
| width | 左 / 右抽屉面板宽度（百分比基准为窗口宽） | number (px/%) | — | 30% |
| height | 上 / 下抽屉面板高度（百分比基准为窗口高） | number (px/%) | — | 30% |
| title | 标题栏文字 | string | — | — |
| content | 内容文本（无自定义子件时的纯文本展示） | string | — | — |
| visible | 是否可见 | boolean | true / false | false |
| close-on-click-modal | 点击遮罩（面板外部）是否关闭抽屉 | boolean | true / false | true |
| closable | 是否显示并启用右上角 ✕ 关闭按钮；`false` 时隐藏（遮罩关闭不受影响） | boolean | true / false | true |
| background-color | 面板背景色（支持渐变） | color | — | 主题 `dialog_bg_color` |
| border-color / border-width | 面板边框色 / 宽 | string / number | — | 主题边框 |

::: tip 与 Dialog 的差异
- 面板**贴边定位**，无 `position` 九宫格、无标题栏拖动；
- 无内置「确定 / 取消」按钮，关闭途径只有：**✕（可禁用）/ 点遮罩（可禁用）/ Esc / 编程 hide**（抽屉内子件的下拉面板开着时，`Esc` 先收面板）；
- 左 / 右抽屉的 `height` 与上 / 下抽屉的 `width` 恒为窗口全尺寸，声明无效。
:::

## Drawer Events

任一关闭途径都会**同时**派发一个通用 `@click`（value 恒为 `"close"`）和语义化 `@close`：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @close | ✕ 按钮 / 点遮罩 / Esc / `hide_drawer_by_ui_name` 关闭时 | 无 value |
| @click | 上述任一关闭动作都会**额外**派发 | `event.value` = `"close"` |

```rust
#[callback]
async fn on_drawer_close(&mut self) {
    debug!("抽屉已关闭");
}
```

## 关闭路径锁定（closable / close-on-click-modal）

抽屉两条用户关闭途径各有独立开关，便于做强制阅读 / 强制填写的侧栏：

```qml
Drawer {
    placement: right
    closable: false             # 隐藏并禁用右上角 ✕（✕ 区落回面板内，不关闭）
    close-on-click-modal: false # 点遮罩不再关闭（吞掉点击，保持显示）
    @close: "on_drawer_close"
}
```

- 两个开关都关掉后，抽屉只能经编程 `hide_drawer_by_ui_name` / `visible` 绑定关闭。
- `closable` 只管 ✕；遮罩关闭由 `close-on-click-modal` 独立管，互不影响。
- 门禁测试：`default_close_paths_work`、`closable_false_blocks_close_button_click`、`close_on_click_modal_false_blocks_mask_but_x_still_closes`（drawer.rs）。

## 自定义内容（抽屉内放表单）

与 Dialog 一致，`Drawer` 支持在 DSL 中声明**子组件**作为可交互内容区。子组件由 Drawer 内部布局并持有（不进主注册表），在 Overlay 层内随面板渲染；`{{}}` 双向绑定实时回写模型。

事件派发不再走「按类型 downcast 转发」那套白名单：一次派发期间抽屉的内容子件会被**临时主表化**
（浮层宿主内容子件作用域，代码里称 **HostScope**），随后跑的就是与顶层组件**完全相同**的那条分发链——
点击 / 抬起 / 拖拽 / 移动 / 滚轮 / 按键 / 字符 / IME / 剪贴板粘贴全部覆盖，因此**所有内置组件**在抽屉里
都能真的被点亮（含自身要弹浮层面板的 `Select` / `DatePicker` 等，见下）。派发结束主表逐字复原，
子件的脏态折算为面板 Overlay 重绘；滚轮落在面板内**只滚子件**，不会把背面被遮住的 `ScrollView`/`Table` 带走。

```qml
Drawer {
    placement: right
    width: 30%
    title: "个人信息"
    visible: false
    @close: "on_drawer_close"

    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "姓名：" }
        Input    { placeholder: "请输入姓名" text: {{drawer_name}} }
        Select   { placeholder: "角色" data: {{role_options}} value: {{drawer_role}} }
        DatePicker { value: {{drawer_date}} }
        CheckBox { text: "接收通知" checked: {{drawer_enabled}} }
        Button   { text: "面板内提交" @click: "on_drawer_submit" }
    }
}
```

```rust
// 内容子件的 {{}} 双向绑定会回写到模型；内部 Button 的 @click 走事件 value 冒泡命中本回调
#[callback]
async fn on_drawer_submit(&mut self) {
    debug!("提交 name={:?} enabled={}", self.drawer_name, self.drawer_enabled);
}
```

### 支持的内容子组件

**全部组件**——白名单已作废，口径与 [`dialog.md` 「支持的内容子组件」](dialog.md#支持的内容子组件) 逐字一致：
表单型（含 `Select` / `DatePicker` / `ColorPicker` / `Cascader` / `TreeSelect` / `Upload`）、数据与导航型
（`List` / `Table` / `Tree` / `Tab` / `Pagination` / `Collapse`…）、展示型（`Label` / `Image` / `Code` / `Canvas`…）
均可直接写在抽屉里；`VLayout` / `HLayout` / `Box` 仍参与抽屉的内容堆叠布局，而 `ScrollView` / `Splitter` /
`Mask` / `MouseArea` 这类自持内容的容器按**叶子件**整体创建，其内部子件走容器自己的既有链路（两层能力叠加）。

子件自己弹浮层面板时（如 `Select` 下拉）：展开的面板叠在抽屉之上，点选项的那一次点击**不进**作用域
（面板矩形在子件矩形之外），改由既有的「Overlay 命中 → 源组件处理」链路接手——与 `ScrollView` 内部件完全同构。
面板开着时按 `Esc` 先收面板、**不会**穿透去关抽屉；抽屉关闭（✕ / 遮罩 / `hide_drawer` / `visible` 绑定置 `false`）
都会连带回收其子件留下的浮层，不留孤儿。

::: warning 已知限制
- 抽屉内子件的 `draggable` / `drop-target` 不生效：这两个集合是**建树期**按主注册表登记的，子件不入主表。
- 焦点不在抽屉内子件时，`@keydown` / `@keyup` 仍归顶层件（作用域按焦点指针定位宿主）。
- 内容子件不进入主 `WidgetRegistry`（临时换表只存活于单次派发期间），故依赖全局遍历的编排（如表单校验）对其静默不生效。
- 窗口 resize 触发整树重建后，内容子件的运行期交互态（焦点、临时输入等）会重置。
:::

门禁测试（`widget_trait::host_scope_content_tests`、`drawer.rs`）：
`drawer_child_button_click_goes_through_generic_chain`、`drawer_child_select_opens_panel_commits_and_releases`、
`wheel_inside_drawer_scrolls_only_child_list`、`typing_goes_into_drawer_child_input`、
`hide_drawer_purges_child_dropdown`、`binding_style_close_is_self_healed_on_next_press`。

## 内容子件按 id 寻址

抽屉内容子组件不进主注册表，但**只要写了 `id:`，就能被 `global_api::with_widget_by_id`
命中** —— 内容子在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。命中后走整帧重绘；
内容重建后旧 `id` 立即失效。

## 模态焦点域（M33·K2）

Drawer 打开时，键盘焦点被**封闭**在其作用域内：`Tab`/`Shift-Tab` 只在抽屉内可聚焦件循环、出不去；
关闭后焦点**归还**给打开前的焦点件（嵌套由模态栈逐层处理）。内容子件的可聚焦 id 经
`Widget::focusable_inner_ids` 钩子纳入作用域。见 [键盘焦点导航 focus_navigation](focus_navigation.md)。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Dialog 对话框](dialog.md)
- [Popup 弹出面板](popup.md)
- [Button 按钮](button.md)
