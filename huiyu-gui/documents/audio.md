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

## Audio Events

| 事件 | 触发时机 | 事件值 |
|------|----------|--------|
| @time | 播放中周期性（动画 tick） | 当前播放位置（秒，f64） |
| @ended | 播放到末尾（未循环时） | 结束时位置（秒，f64） |

## 相关组件

- [Video 视频](video.md)
