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
| value | 当前值 | number | — | — |
| step | 拖动步长 | number | — | — |
| orientation | 排列方向 | string | horizontal / vertical | horizontal |
| show-value | 是否显示当前数值 | boolean | true / false | false |
| icon | 手柄图标（正常态，图片路径） | string | — | — |
| hover-icon | 手柄图标（悬停态） | string | — | — |
| active-icon | 手柄图标（拖拽态） | string | — | — |
| track-color | 滑轨底色 | string | 颜色值 | 主题色 |
| fill-color | 已填充段颜色 | string | 颜色值 | 主题色 |
| handle-color | 手柄颜色 | string | 颜色值 | 主题色 |
| track-thickness | 滑轨厚度 | number (px) | — | — |
| handle-width / handle-height | 手柄尺寸 | number (px) | — | — |

## Slider Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @input | **拖动滑块过程中**，值每次发生变化时实时触发 | `event.value.as_f64()` 取当前值；`event.widget_id` |
| @change | **点击/按下**滑轨或手柄（`handle_mouse_click`）时触发，`value` 为按下后定位的新值 | `event.value.as_f64()` 取当前值；`event.widget_id` |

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
| `set_orientation(dir)` | 水平 / 垂直方向 |
| `set_icon` / `set_hover_icon` / `set_active_icon` | 设三态手柄图标 |
| `set_widget_attr(id, "icon"/"fill-color"/.., ..)` | 动态改图标与配色（如主题联动） |

## 相关组件

- [Progress 进度条](progress.md)
- [Switch 开关](switch.md)
