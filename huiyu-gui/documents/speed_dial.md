# SpeedDial 悬浮按钮

## 概述

悬浮按钮（Speed-Dial，即 Floating Action Button）是常驻浮于内容之上的**圆形触发钮**：不占布局、声明在 `Window` 根部，经 Overlay 常驻渲染；点击触发钮以**非模态 Overlay** 展开一组子项（数据项 + 自绘，仿 [ContextMenu](context_menu.md)），再点触发钮或点外部收起。按下触发钮后轻点为开合、拖动则移动 FAB 位置（位移阈值 4px）。

显隐是组件自身能力：`visible` 支持 `{{字段}}` 绑定，模型字段变化后框架在绑定重放中**仅在状态跃变时**注册/注销常驻 Overlay（见 §显隐控制），业务侧无需在 `on_update` 里逐帧比对、按名命令式调用 show/hide。

与 [FloatLayout](float_layout.md)（悬浮面板）互补：SpeedDial 承载「一组快捷动作」，FloatLayout 承载「可交互内容区」。

## 代码演示

```qml
Window {
    # ... 页面内容
    SpeedDial {
        name: "sd_linear"
        visible: false
        position: "bottom-right"
        width: 56px
        height: 56px
        icon: "+"
        background-color: #2196F3
        icon-color: #ffffff
        direction: up
        arrangement: linear
        item-shape: circle
        item-size: 44px
        spacing: 12px
        SpeedDialItem { icon: "★" @click: "on_sd_fav" }
        SpeedDialItem { icon: "✎" @click: "on_sd_edit" }
        SpeedDialItem { icon: "⚙" enabled: false }
    }
}
```

```rust
// 子项 @click 回调名经事件 value 路由命中视图上的同名 #[callback]
#[callback]
async fn on_sd_fav(&mut self) { self.speed_dial_status = "收藏（on_sd_fav）".to_string(); }
```

## 显隐控制

**首选声明式**：`visible: {{字段}}` 绑定模型 bool 字段，切页/改状态时只改字段，框架在回调后的绑定重放中自动注册/注销 Overlay。

```qml
SpeedDial {
    name: "sd_linear"
    visible: {{speed_dial_shown}}   # 随模型字段显隐，无需任何命令式调用
    # ...
}
```

```rust
// 切换分类页时只置字段：UpdateRegion 的绑定重放会据此同步 FAB 显隐
fn apply_category(&mut self, index: usize) {
    self.speed_dial_shown = PAGES.get(index).map(|p| *p == "ac/speed_dial").unwrap_or(false);
    huiyu_gui::core::common::global_api::get_instance().update_region_from_view("content_slot", PAGES[index]);
}
```

按名命令式 API（`show_speed_dial_by_name` 等）仅用于无法用模型字段表达的临时触发场景。

完整示例见 `huiyu-gui-example/assets/ui/ac/speed_dial.ui`（说明页片段）+ `huiyu-gui-example/assets/ui/ac/all_components.ui` 壳根部三个 FAB（`sd_linear` 线性圆钮 / `sd_pill` 胶囊+面板底 / `sd_grid` 网格排布，启动中心「悬浮按钮 SpeedDial」分类页）。

## SpeedDial Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| name | 组件名，供按名 show / hide / toggle | string | — | 空 |
| id | DSL 字符串标识 | string | — | 空 |
| visible | 是否显示（控制常驻 Overlay 注册/注销），兼容 `true` / `"true"` 两种写法；支持 `{{字段}}` 绑定 | boolean | true / false | false |
| width / height | 触发钮尺寸 | number (px) | — | 56 |
| position | 九宫格定位（浮层通用，见 ReadMe §4.1） | string | center / top-left / … / bottom-right | — |
| icon | 触发钮图标字形（emoji / unicode 符号）；默认 `+` 与展开态 `×` 为矢量线条绘制，粗细随按钮尺寸缩放，自定义字符串走文本字形 | string | — | `+` |
| background-color | 触发钮背景色 | color | — | `#2196F3` |
| icon-color | 触发钮图标颜色 | color | — | 白色 |
| direction | 子菜单展开方向 | string | `up` / `down` / `left` / `right` | up |
| arrangement | 子项排布方式 | string | `linear` / `grid`（纵向 2 列 / 横向 2 行） | linear |
| item-shape | 子项外观 | string | `circle`（纯图标圆钮）/ `pill`（图标+文字胶囊） | circle |
| item-size | 子项尺寸（圆直径 / 胶囊高度） | number (px) | — | 40 |
| item-width | 子项宽度（仅 pill 生效） | number (px) | — | 110 |
| spacing | 子项间距 | number (px) | — | 12 |
| show-panel-bg | 是否绘制子菜单圆角背景面板 | boolean | true / false | false |
| panel-bg-color | 面板背景色 | color | — | 白色 94% 不透明 |
| panel-radius | 面板圆角半径 | number (px) | — | 16 |

## SpeedDialItem 子项

子节点标签 `SpeedDialItem`（亦兼容 `SpeedDial-Item`），为**数据项**而非真实 Widget（仿 MenuBar 菜单项，由浮层自绘）：

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| label / text | 文本标签（pill 形状显示于图标右侧；circle 可留空） | string | 空 |
| icon | 图标字形 | string | 无 |
| enabled / disabled | 是否可用（false 置灰、悬停不高亮、点击不派发） | boolean | true |
| background-color | 子项背景覆盖色 | color | 内置浅灰 |
| @click | 点击该子项派发的回调名 | string | — |

## SpeedDial Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击展开的子项（收起子菜单的同时） | `event.value` = 该子项 `@click` 声明的回调名，按 value 路由命中视图同名 `#[callback]` |

禁用子项与面板外点击只作收起/悬停刷新，不派发事件。

## 运行时 API（global_api）

| 方法 | 说明 |
|------|------|
| `show_speed_dial_by_name(name)` | 按 `name` 显示（注册常驻 Overlay） |
| `hide_speed_dial_by_name(name)` | 按 `name` 隐藏（收起子菜单并注销 Overlay） |
| `toggle_speed_dial_by_name(name)` | 按 `name` 切换显隐 |

::: tip 优先用声明式
常规「随页面/随状态显隐」请写 `visible: {{字段}}`（§显隐控制）：按名命令式调用需要一个与组件实际可见态比对的查询入口，
而该比对在 `on_update` 里就是每帧轮询——框架的绑定重放本就能在状态跃变时代为注册/注销 Overlay，无谓的轮询与全量重绘应当避免。
:::

::: warning 注意
- 浮层组件须声明在 `Window` 根部，放进 `update_region` 插槽的 ScrollView 片段内将无法被按名命中。
- 子项为数据项自绘，不支持在 `SpeedDialItem` 内再声明子组件；子项配色除 `background-color` 外为内置硬编码（悬停淡蓝、禁用灰字）。
- 拖动 FAB 的新位置与运行期显隐**跨整树重建（resize / 最大化）保留**：框架在重建前采集 `(name, 可见态, 坐标)`、建树后按 `name` 回注并重注册浮层。**前提**是组件声明了 `name`；无名实例不参与持久化，重建后回到声明坐标与 DSL 默认显隐。
:::

## 相关组件

- [FloatLayout 悬浮窗](float_layout.md)
- [ContextMenu 右键菜单](context_menu.md)
- [MenuBar 菜单栏](menu_bar.md)
- [Button 按钮](button.md)
- [Dropdown 下拉菜单](dropdown.md)
