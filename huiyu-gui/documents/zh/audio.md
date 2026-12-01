# Audio 音频

## 概述

音频（Audio）组件用于播放音频文件。**纯 Rust 实现，不依赖任何 C 库**：解码与播放
由 [`rodio`](https://crates.io/crates/rodio)（内部 symphonia，纯 Rust）完成，支持
mp3 / wav / flac / ogg(vorbis) / mp4(aac) 等常见格式。

组件**不渲染任何 UI**（无控制条，也不可见），仅承担播放职责。播放控制通过 `set_attr`
（或 DSL 属性）触发，进度与结束通过 `@time`/`@ended` 回调暴露。

> 音频输出设备由进程级「音频宿主线程」独占管理（`MixerDeviceSink` 含非 `Send` 的
> `cpal::Stream`，不能放进要求 `Widget: Send` 的组件），各 Audio/Video 组件向宿主
> 申请各自独立的 `Player` 句柄，互不干扰。

::: warning 能力开关（默认关）
音频后端（`rodio` 输出 + `rusty_aac` 解码 + `cpal` 采集）由 core 的 `audio` feature 门控，
**默认关闭**。未开启时组件照常解析/布局，但**静音**：`AudioHost::new_player()` 恒返回错误，
`Audio` 的播放命令全部空转，`Microphone` 退化为「无内建后端」（只剩平台能力槽）。

```toml
huiyu-gui = { version = "0.1", features = ["audio"] }
```

`Video` 的音轨同样依赖本开关：只开 `video` 不开 `audio` 时视频画面正常、无声。
:::

## 代码演示

### 基础用法（自动播放、循环）

```qml
Audio {
    src: "assets/bgm.mp3"
    autoplay: true
    loop: true
    volume: 0.8
}
```

### 命令式控制（Rust / 回调）

```rust
audio.set_attr("src", "assets/bgm.mp3"); // 装载
audio.set_attr("play", "");              // 播放/继续
audio.set_attr("pause", "");             // 暂停
audio.set_attr("stop", "");              // 停止并复位
audio.set_attr("seek", "12");            // 跳转到 12 秒
audio.set_attr("volume", "0.5");         // 音量 0.0~1.0
audio.set_attr("loop", "true");          // 循环
```

### 监听进度与结束

```qml
Audio {
    src: "assets/bgm.mp3"
    autoplay: true
    @time: "on_audio_time"      # 播放中周期性触发，事件值 = 当前秒数(f64)
    @ended: "on_audio_ended"    # 播放到末尾触发
}
```

## Audio Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| src | 音频文件路径 | string | — | — |
| autoplay | 加载后自动播放 | bool | true/false | false |
| loop | 播放结束是否循环 | bool | true/false | false |
| volume | 音量 | number | 0.0~1.0 | 1.0 |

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

## Audio Events

| 事件 | 触发时机 | 事件值 |
|------|----------|--------|
| @time | 播放中周期性（动画 tick） | 当前播放位置（秒，f64） |
| @ended | 播放到末尾（未循环时） | 结束时位置（秒，f64） |

## 相关组件

- [Video 视频](video.md)
