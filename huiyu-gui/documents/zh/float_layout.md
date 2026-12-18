# FloatLayout 悬浮窗

## 概述

悬浮窗（FloatLayout）是浮于所有内容之上的**非模态悬浮面板**：经 Overlay 层渲染，点面板外**不关闭**；显隐可用 DSL 的 `visible: {{字段}}` 声明式绑定模型字段（框架在绑定重放中按状态跃变自动注册/注销 Overlay），也可用按 `name` 的命令式 API 触发。面板内可承载**真实可交互子组件**（Input / Button / CheckBox 等），子件由 FloatLayout 内部布局并持有（不进主 `WidgetRegistry`），点击 / 字符 / 按键事件从主注册表下钻转发进面板，子件的 `@click/@change/@input` 经冒泡派发，`{{}}` 双向绑定实时回写模型。

与 [Dialog](dialog.md) 的差异：无模态遮罩、无内置按钮、无标题栏；拖拽改由**面板空白处**发起（Dialog 用标题栏）；额外支持**右下角缩放手柄、拖近窗口边缘自动吸边、右上角收起为圆形悬浮球**（点球复展）。

## 代码演示

浮层组件须声明在 `Window` 根部（脱离内容 ScrollView，方能被按名命中）：

```qml
Window {
    # ... 页面内容
    FloatLayout {
        name: "fl_demo"
        visible: false
        x: 240
        y: 160
        width: 320
        height: 220
        min-width: 200
        min-height: 140
        background-color: #ffffff
        border-color: #dcdfe6
        border-width: 1px
        border-radius: 10px
        VLayout {
            width: match_parent
            height: match_parent
            space: 10px
            Label { text: "悬浮窗内容" font-size: 16px font-weight: bold }
            Input { placeholder: "请输入姓名" text: {{float_name}} }
            CheckBox { text: "同意条款" checked: {{float_checked}} }
            Button { text: "提交" background-color: #67c23a @click: "on_float_submit" }
        }
    }
}
```

```rust
// 按钮回调按名切换显隐
#[callback]
async fn on_toggle_float(&mut self) {
    huiyu_gui::core::common::global_api::toggle_float_layout_by_name("fl_demo");
}

// 内容子件 @click 经事件 value 冒泡命中同名回调；{{}} 绑定已回写模型字段
#[callback]
async fn on_float_submit(&mut self) {
    debug!("提交 name={} checked={}", self.float_name, self.float_checked);
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/float_layout.ui`（说明页片段）+ `huiyu-gui-example/assets/ui/ac/all_components.ui` 壳根部 `fl_demo` 面板（启动中心「悬浮窗 FloatLayout」分类页）。

## FloatLayout Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name | 组件名，供按名 show / hide / toggle | string | — | 空 |
| id | DSL 字符串标识 | string | — | 空 |
| visible | 是否显示（兼容 `true` / `"true"` 两种写法），支持 `{{字段}}` 绑定驱动显隐 | boolean | true / false | false |
| x / y | 面板初始坐标（浮层不参与父容器排布；未写则走默认居中） | number (px) | — | — |
| width / height | 面板尺寸 | number (px) | — | — |
| position | 九宫格定位，覆盖 x / y 自动计算（浮层通用，见 ReadMe §4.1） | string | center / top-left / … / bottom-right | center（未写 x/y 时） |
| min-width / min-height | 缩放手柄拖拽的下限尺寸 | number (px) | — | 160 / 120 |
| background-color | 面板背景色（支持渐变） | color | — | 主题弹层底色 |
| border-color / border-width | 面板边框色 / 宽 | string / number | — | 主题边框 |
| border-radius | 面板圆角半径 | number (px) | — | 8 |
| collapsible | 是否显示并启用右上角「收起」球；`false` 时隐藏并禁用（已收起态点球复展不受限） | boolean | true / false | true |

内容子组件的内容区为面板整块四边各留 16px 内边距的绝对矩形，子件在其中手动布局。
<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

## 交互行为

| 交互 | 行为 |
|------|------|
| 拖面板空白处 | 移动面板（指针与面板同速平移） |
| 拖右下角手柄 | 缩放面板（14px 命中区，不小于 min-width / min-height） |
| 拖 / 缩放到距窗口边缘 < 24px | 释放时自动吸边贴齐 |
| 点右上角圆钮 | 收起为 56px 圆形悬浮球；点球复展（还原收起前矩形） |
| 点右上角圆钮（`collapsible: false`） | 球隐藏且点击放行为拖拽移动；已收起态点球仍可复展（否则无法还原） |
| 点面板外 | **不关闭**（非模态，事件穿透到底层） |

## 运行时 API（global_api）

| 方法 | 说明 |
|------|------|
| `show_float_layout_by_name(name)` | 按 `name` 显示悬浮窗（注册 Overlay） |
| `hide_float_layout_by_name(name)` | 按 `name` 隐藏（注销 Overlay，清除焦点与拖拽态） |
| `toggle_float_layout_by_name(name)` | 按 `name` 切换显隐 |

常规「随页面/随状态显隐」请优先写 `visible: {{字段}}`（由框架代管 Overlay 注册/注销）；按名命令式 API 面向无法用模型字段表达的临时触发场景。

## 收起能力开关（collapsible）

悬浮窗的「关闭」是收起为悬浮球（非模态、点外不关），`collapsible: false` 隐藏并禁用右上角收起球，点球区放行给拖拽移动：

```qml
FloatLayout {
    name: "fl_locked"
    collapsible: false   # 隐藏收起球；面板无法被用户收起，只能拖拽 / 缩放
}
```

- 只锁「收起」入口：若面板已处于收起态（如程序化收起或上次会话遗留），点球复展不受 `collapsible` 限制，否则无法还原。
- 悬浮窗本身点面板外不关闭（非模态固有），无需遮罩类开关。
- 门禁测试：`default_ball_collapses_panel`、`collapsible_false_blocks_ball_click_and_falls_to_drag`、`collapsible_false_still_expands_from_ball`（float_layout.rs）。

## 支持的内容子组件

与 Dialog 相同：

- 交互型：`Input`、`TextArea`、`Button`、`CheckBox`、`Switch`、`Radio`、`Slider`
- 展示型：`Label`、`Image`
- 容器型：`VLayout`、`HLayout`、`Box`（多个子节点隐式竖向堆叠）

::: warning 限制
- 悬浮窗内**不支持**再嵌套自绘 Overlay 组件（`Select` / `DatePicker` / `ContextMenu` 等）。
- 必须声明在 `Window` 根部：若放进 `update_region` 插槽的 ScrollView 片段内，按名显隐 API 无法命中。
:::

::: tip 内容子件交互（原与 Dialog 相同的三项限制已收口）
- 表单校验等全局编排：内容子件虽不进主表，但深读写沿 `child_widget_entries` 递归下钻，字段可被校验/收集。
- `draggable` / `drop-target`：内容子件声明后经宿主 `host_dnd_child_caps` 参与拖拽坐标命中。
- 窗口 resize 整树重建：内容子件的运行期态（草稿、选中项等）经 `runtime_state_snapshot`/`restore_runtime_state` 回注；**面板位置与收起态**仍回到声明值（属浮层几何，不纳入普通运行态快照）。
:::

## 内容子件按 id 寻址

浮层内容子件不进主注册表，但**只要写了 `id:`，就能被 `global_api::with_widget_by_id`
命中** —— 子件在构建时把模板的 `id:` 记进 `Widget::inner_dsl_entries` 明细交出
（不要求子件覆写 `Widget::dsl_id`），嵌套容器逐层递归覆盖。内容不在脏区体系内，
命中后走整帧重绘；内容重建后旧 `id` 立即失效。

## 相关组件

- [容器布局统一口径：padding-* / space / hidden / weight](container.md#自绘容器的统一布局口径)
- [Dialog 对话框](dialog.md)
- [Drawer 侧滑抽屉](drawer.md)
- [Popup 弹出面板](popup.md)
- [SpeedDial 悬浮按钮](speed_dial.md)
