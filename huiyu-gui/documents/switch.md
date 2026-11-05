

# Switch 开关

## 概述

开关（Switch）用于在两种状态（开 / 关）之间切换，视觉上比复选框更强调"当前状态"。

## 代码演示

### 基础用法

```qml
Switch {
    width: 60px
    height: 36px
    checked: true
    @change: "on_switch_change"
}
```

```rust
#[callback]
async fn on_switch_change(&mut self, event: &Event) {
    info!("[zoo] Switch toggled");
}
```

### 自定义开启色

```qml
Switch {
    width: 60px
    height: 36px
    color: #4caf7d        # 开启态轨道颜色
}
```

### 多色示例

同一行并排放多个不同颜色的开关，用于对照 `color` 的效果：

```qml
HLayout {
    width: match_parent
    height: wrap_content
    space: 24px
    v-align: center
    Switch { checked: true width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #4caf7d width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #e6a23c width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #f56c6c width: 60px height: 32px @change: "on_switch_change" }
    Switch { checked: true color: #8e44ad width: 60px height: 32px @change: "on_switch_change" }
}
```

### 尺寸

绘制尺寸不等于 `width` / `height`：胶囊高取 `height / 2`、宽取 `width × 2/3`（下限分别为 12px / 24px），再在布局区域内水平垂直居中；滑块直径 = 胶囊高 − 4px。故同样的 `width` / `height` 可得到三档观感：

```qml
Switch { checked: true color: #409eff width: 44px height: 24px }
Switch { checked: true color: #409eff width: 60px height: 32px }
Switch { checked: true color: #409eff width: 80px height: 44px }
```

::: tip 颜色作用范围
- `color` 只作用于**选中态**轨道；选中态 hover 时各通道再 ×1.15 提亮。
- 未选中态轨道为源码固定灰（`#5a5a60`，hover 时 `#787880`），滑块恒为白色 —— 因此给一个未选中的 Switch 设 `color` 看不到效果，切换为开后才生效。
:::

## Switch Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| checked | 初始是否开启 | boolean | true / false | false |
| color | 开启态颜色 | string | 颜色值 | 主题色 |
| width / height | 开关尺寸 | number (px) | — | — |

## Switch Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击开关、开/关状态**发生改变**时触发 | `event.value.as_bool()` = 新状态（true/false）；`event.widget_id` |

::: warning 注意
- 仅当切换前后 `checked` 不同才派发 `@change`。Switch 无 `@click` / `@focus` / `@blur`。
- 与 CheckBox 不同：源码中 Switch 的点击处理**未做 disabled 拦截**，若需禁用请自行在回调中判断。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_checked(bool)` | 运行期设置开关态 |
| `toggle()` | 切换开关 |
| `checked`（字段） | 直接读取当前状态 |
| `set_widget_attr(id, "color", ..)` | 动态改开启态颜色 |

## 相关组件

- [Checkbox 多选框](checkbox.md)
- [Radio 单选框](radio.md)
