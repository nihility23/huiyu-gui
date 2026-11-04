# Slider 滑块

## 概述

滑块（Slider）通过拖动改变数值，适合表示连续性或区间性的设置，如音量、进度、主题切换等。

## 代码演示

### 基础用法

```qml
Slider {
    width: 200px
    height: 40px
    min: 0
    max: 100
    value: 50
    step: 1
    show-value: true
    @change: "on_slider_change"
}
```

```rust
#[callback]
async fn on_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    info!("[zoo] Slider value = {}", value);
}
```

### 垂直方向

```qml
Slider {
    width: 40px
    height: 200px
    orientation: vertical
    min: 0
    max: 100
    value: 30
}
```

### 区间选择（双柄 range）

`range: true` 开启区间模式，`value` 为下界手柄、`end-value` 为上界手柄，拖动任一手柄即选择一段区间；两柄互不越过对方，填充绘制在两柄之间。此模式下的 `@change` / `@input` 事件载荷为数组 `[下界, 上界]`（不再是单个数）。

```qml
Slider {
    width: 360px
    height: 40px
    min: 0
    max: 100
    value: 30
    end-value: 70
    range: true
    range-color: #409eff
    show-value: true
    @input: "on_range_input"
}
```

```rust
#[callback]
async fn on_range_input(&mut self, event: &Event) {
    if let Some(arr) = event.value.as_ref().and_then(|v| v.as_array()) {
        let lo = arr.first().and_then(|v| v.as_f32()).unwrap_or(0.0);
        let hi = arr.get(1).and_then(|v| v.as_f32()).unwrap_or(0.0);
        info!("[zoo] Slider range = [{}, {}]", lo, hi);
    }
}
```

### 样式设置

除既有配色（`track-color` / `fill-color` / `handle-color`）与尺寸（`handle-width` / `handle-height` / `track-thickness`）外，还支持：

- `handle-shape`：手柄形状，`rect`（矩形，默认，带描边）或 `circle`（圆形，无描边）。
- `show-marks`：是否按 `step` 在轨道上绘制分段刻度（刻度总数过多时自动省略）。
- `range-color`：区间模式下两柄之间选中段的独立颜色（未设则回退 `fill-color` / `color` / 默认蓝）。

```qml
Slider {
    min: 0
    max: 100
    step: 10
    value: 40
    handle-shape: circle
    show-marks: true
    track-thickness: 6
    fill-color: #e6a23c
}
```

### 自定义手柄图标与配色

`icon` / `hover-icon` / `active-icon` 分别对应手柄的正常 / 悬停 / 拖拽三种状态的图片；结合 `{{字段}}` 绑定与 `set_widget_attr`，可实现"滑动切换主题"的动态效果。

```qml
Slider {
    min: 0
    max: 100
    value: 70
    show-value: true
    icon: {{slider_icon}}
    track-color: {{slider_track_color}}
    fill-color: {{slider_fill_color}}
    handle-color: {{slider_handle_color}}
    handle-width: 24
    handle-height: 24
    track-thickness: 5
    @change: "on_dynamic_slider_change"
}
```

```rust
#[callback]
async fn on_dynamic_slider_change(&mut self, event: &Event) {
    let widget_id = event.widget_id;
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    // 按数值区间切换图标与配色
    let (icon, fill) = if value < 30.0 { ("assets/image/a.jpg", "#e05c5c") } else { ("assets/image/b.png", "#4caf7d") };
    let registry = view_registry.lock().await;
    let reg = registry.get_by_ui_name("zoo.ui").unwrap().get_widget_registry();
    reg.lock().unwrap().set_widget_attr(widget_id, "icon", icon);
    reg.lock().unwrap().set_widget_attr(widget_id, "fill-color", fill);
}
```

## Slider Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| min / max | 取值范围 | number | — | 0 / 100 |
| value | 当前值（区间模式为下界） | number | — | — |
| end-value | 区间模式上界值（仅 `range: true` 时生效，夹取到 `[value, max]`） | number | — | max |
| range | 是否区间（双柄）模式 | boolean | true / false | false |
| step | 拖动步长 | number | — | — |
| orientation | 排列方向 | string | horizontal / vertical | horizontal |
| show-value | 是否显示当前数值 | boolean | true / false | false |
| icon | 手柄图标（正常态，图片路径） | string | — | — |
| hover-icon | 手柄图标（悬停态） | string | — | — |
| active-icon | 手柄图标（拖拽态） | string | — | — |
| track-color | 滑轨底色 | string | 颜色值 | 主题色 |
| fill-color | 已填充段颜色 | string | 颜色值 | 主题色 |
| range-color | 区间选中段（两柄之间）独立颜色 | string | 颜色值 | 回退 fill-color |
| handle-color | 手柄颜色 | string | 颜色值 | 主题色 |
| handle-shape | 手柄形状 | string | rect / circle | rect |
| show-marks | 按 step 绘制分段刻度 | boolean | true / false | false |
| track-thickness | 滑轨厚度 | number (px) | — | — |
| handle-width / handle-height | 手柄尺寸 | number (px) | — | — |

## Slider Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @input | **拖动滑块过程中**，值每次发生变化时实时触发 | 单值：`event.value.as_f32()`；区间：`event.value.as_array()` → `[下界, 上界]` |
| @change | **点击/按下**滑轨或手柄（`handle_mouse_click`）时触发 | 同上，区间模式载荷为数组 `[下界, 上界]` |

::: tip 区间模式事件载荷
`range: true` 时 `@change` / `@input` 的 `event.value` 为数组变体 `Value::Array([下界, 上界])`，
用 `event.value.as_ref().and_then(|v| v.as_array())` 取切片，再 `arr[0].as_f32()` / `arr[1].as_f32()` 分别读两柄值。
:::


```qml
Slider {
    min: 0
    max: 100
    value: {{volume}}
    @input:  "on_volume_input"
    @change: "on_volume_change"
}
```

::: tip @input 与 @change
- `@input` 在拖动过程中随值变化**实时、多次**触发（仅当值确实改变时派发，避免抖动）。
- `@change` 在鼠标**按下定位**的那一刻触发一次。
- 拖动**松开**时不额外派发 `@change`（与 Element 的"松手提交"略有差异）。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_value(f32)` / `set_range(min, max)` / `set_step(f32)` | 运行期设值 / 范围 / 步长 |
| `set_range_mode(bool)` / `set_end_value(f32)` | 开启 / 关闭区间模式，设置区间上界 |
| `set_orientation(dir)` | 水平 / 垂直方向 |
| `set_icon` / `set_hover_icon` / `set_active_icon` | 设三态手柄图标 |
| `set_widget_attr(id, "icon"/"fill-color"/.., ..)` | 动态改图标与配色（如主题联动） |

## 相关组件

- [Progress 进度条](progress.md)
- [Switch 开关](switch.md)
