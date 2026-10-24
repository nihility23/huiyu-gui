# Microphone 麦克风采集

## 概述

麦克风采集（Microphone）是**按平台分叉后端的音频输入门面**：采集侧把单声道/多声道 16bit PCM 写入共享状态，同时算出**块级 RMS 电平与峰值**；UI 侧把电平喂给 [Progress](progress.md) 做电平表、把 PCM 读出来自行处理或落盘成 WAV。消费侧完全平台无关，四端只是「谁把 PCM 写进来」不同：

| 平台 | 后端 | 采集方式 |
|------|------|----------|
| 桌面（Windows=WASAPI / macOS=CoreAudio / Linux=ALSA） | core 内建 `cpal` 输入流 | 独立采集线程（回调里只算电平 + 投递 PCM） |
| Android | core 内建 `cpal`（AAudio） | 同上；开流前先过 `RECORD_AUDIO` 运行期授权 |
| iOS | core 内建 `cpal`（RemoteIO AudioUnit） | 同上；需壳侧把 `AVAudioSession` 切到 `PlayAndRecord` |
| Web | `huiyu-gui-platform-web` 注入 `MicrophoneOps` | `getUserMedia` → `AudioContext` + `ScriptProcessor` 音频回调 |

::: warning Microphone 不是 DSL 组件
`Microphone` 标签不会被 `create_widget` 解析——它是**纯静态 API 门面**（按 `id` 管理多路采集），在 Rust 回调中命令式调用；DSL 侧只需要普通 `Label` / `Progress` 承接数值，用 `{{字段}}` 绑定。
:::

非桌面端（含 Android/iOS 的 Web 形态自建宿主）的能力由平台 crate 在启动时经 `platform::set_microphone_ops` 注入；原生内建后端由 core 的 `sys-microphone` feature 门控（默认开启）。两端都没有时 `open` 返回 `false`，`error` 给出原因。

## 代码演示

DSL 侧用普通组件承接电平与状态（无需任何专用标签）：

```qml
VLayout {
    Progress { width: match_parent height: 22px value: {{level_percent}} min: 0 max: 100 show-percentage: true }
    Label { text: {{level_text}} font-size: 13px color: #606266 width: match_parent height: 24px }
    HLayout {
        Button { text: "打开麦克风" @click: "open_microphone" }
        Button { text: "开始录音" @click: "start_record" }
        Button { text: "停止录音" @click: "stop_record" }
    }
    # 30fps 逐帧驱动：轮询共享态后经绑定回推上面两个组件
    FrameAnimation { running: true @triggered: "on_frame_tick" }
}
```

Rust 回调侧命令式控制（经 `global_api` 门面，底层转发 core 静态门面 `Microphone`）：

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn open_microphone(&mut self) {
    // ⚠ **异步受理**：返回 true 只代表「请求已发出」，此刻还在授权 / 开流中。
    // UI 消息循环是单线程顺序消费，回调里任何长等待都会冻结整条循环，故不同步等结果。
    if !global_api::microphone_open("mic0", 0, 48_000) {
        // 返回 false 只表示「本平台根本发不出请求」（无后端 / Web 非安全上下文），后续不会再有回报
        self.status = global_api::microphone_error("mic0").unwrap_or_else(|| "打开失败".to_string());
        return;
    }
    self.status = "已请求打开（首次会弹授权），就绪后电平表自动跳动".to_string();
}

#[callback]
async fn on_frame_tick(&mut self) {
    if !global_api::microphone_is_open("mic0") {
        return;
    }
    // 归一化 0.0~1.0（1.0 = 0 dBFS 满量程）；level_db 为 dBFS（负值）
    let level = global_api::microphone_level("mic0");
    let peak = global_api::microphone_peak("mic0");
    let db = global_api::microphone_level_db("mic0");
    self.level_percent = level * 100.0;              // 绑定到 Progress.value
    self.level_text = format!("RMS {level:.3}（{db:.1} dBFS） · 峰值 {peak:.3}");
}

#[callback]
async fn start_record(&mut self) {
    // 原生：独立写盘线程边收边落盘；Web：内存累积，stop 时打包 Blob 下载（path 仅作文件名）
    global_api::microphone_start_record("mic0", "out.wav");
}
```

完整示例见 `assets/ac/microphone.ui` + `view/microphone.rs`（启动中心「麦克风采集」页：设备枚举 / 打开关闭 / 实时双电平表 / WAV 录音）。

## Microphone API（global_api 门面函数，按 `id` 多路管理）

| 函数 | 说明 |
|------|------|
| `microphone_open(id, index, sample_rate) -> bool` | **异步受理**打开第 `index` 号输入设备：`true` 仅表示请求已发出；`sample_rate` 传 `0` 用系统默认；同 id 重复调用先关旧再开新 |
| `microphone_close(id) -> bool` | 关闭并请求回收采集线程（立即返回，不等 join，避免冻结 UI 事件循环）；进行中的录音随之结束 |
| `microphone_is_open(id) -> bool` | 该路是否已**真正就绪**（采集侧回报后置位，非「已受理」） |
| `microphone_error(id) -> Option<String>` | 最近一次打开 / 采集失败描述（授权被拒、设备被占、参数不支持等） |
| `microphone_supported() -> bool` | 当前平台是否具备采集后端（供页面提前给出「本平台不支持」文案） |
| `microphone_list_devices() -> Vec<MicrophoneDevice>` | 枚举输入设备，返回项的 `index` 即 `microphone_open` 要用的序号 |
| `microphone_level(id) -> f32` | 最近一块的 RMS 电平，归一化 `0.0~1.0`（`1.0` = 0 dBFS） |
| `microphone_peak(id) -> f32` | 最近一块的峰值，归一化 `0.0~1.0` |
| `microphone_level_db(id) -> f32` | 最近一块电平的 dBFS（`20*log10(level)`，静音下限钳到 `-120`），适合做音量刻度 |
| `microphone_sample_rate(id) -> u32` | 实际生效采样率（后端协商后的值，未打开为 `0`） |
| `microphone_channels(id) -> u16` | 实际声道数（未打开为 `0`） |
| `microphone_seq(id) -> u64` | 块序号（每收到一块 +1；`0` 表示尚无数据），UI 侧用于判断是否有新数据 |
| `microphone_capture(id) -> Option<MicrophoneChunk>` | 取最近一块完整 PCM（`pcm: Arc<Vec<i16>>` 交错采样、`sample_rate` / `channels` / `seq`），克隆 `Arc` 代价低 |
| `microphone_read_pcm(id, f) -> Option<R>` | 免拷贝读最近一块：闭包内直接访问共享 PCM |
| `microphone_start_record(id, path) -> bool` | 开始录音（WAV / 16bit PCM）；已在录音或未就绪返回 `false` |
| `microphone_stop_record(id) -> Option<String>` | 停止录音并收尾 WAV，返回保存目标（原生为文件路径、Web 为下载文件名）；未在录音返回 `None` |
| `microphone_is_recording(id) -> bool` | 是否正在录音 |
| `microphone_recorded_frames(id) -> u64` | 已写出的采样帧数（= 采样点总数 / 声道数），用于录音进度 |

## 设备枚举

多输入设备（笔记本内置麦克风 + USB 声卡 + 蓝牙耳机）需要让用户挑选，用 `microphone_list_devices()` 拿清单：

```rust
let devices = global_api::microphone_list_devices();
for d in &devices {
    // MicrophoneDevice { index, name, unique_id, is_default }
    println!("[{}] {}{}", d.index, d.name, if d.is_default { "（默认）" } else { "" });
}
```

枚举只读设备清单，**不碰设备、不开流、不弹授权框**，与 `microphone_open` 的异步受理是两回事。但四端能给出的信息完整度不同：

| 平台 | 时机 | 名称 / 标识 |
|------|------|-------------|
| 桌面 / Android / iOS | 当场向 cpal 查询，数十毫秒内返回 | 设备名；`unique_id` 退化为设备名（cpal 无跨平台唯一 id） |
| Web | `enumerateDevices` 是 Promise，不能同步等 | **立即返回缓存并在后台刷新**：首次调用多半是空表 |

::: warning Web 端要调两次
浏览器在用户授权前不给 `label`（名称一律为空）、`deviceId` 也可能只是临时值，而枚举又是异步的。故 Web 上正确的用法是：**先 `microphone_open` 走完一次授权**，之后再调 `microphone_list_devices()` 才会拿到带真名称的完整列表。
:::

## 电平与 PCM

- **电平口径**：`level` 是该块所有采样点的 RMS（不区分声道），`peak` 是绝对值最大值，均已归一化到 `0.0~1.0`；`level_db = 20*log10(level)`，静音块钳到 `-120` 而不是 `-inf`。
- **数据格式**：`MicrophoneChunk.pcm` 为 `i16` **交错**采样（`channels` 个一组），采样率以 `sample_rate` 为准（可能与请求值不同——后端会协商）。
- **消费方式**：UI 高频刷新只需 `level` / `peak`；要做事后分析（波形、ASR、上传）用 `read_pcm` 免拷贝读整块，或直接 `start_record` 落盘。
- **节奏**：核心不做节流，每收到一块就更新共享态。UI 侧建议挂 `FrameAnimation` 并自行节流（示例为 30fps 里每 3 帧读一次、每 1s 刷新一次统计文本），既够顺滑又不浪费重绘。

## WAV 录音

- **原生（桌面 / Android / iOS）**：`start_record` 先写 44 字节占位 RIFF/PCM16 头，起一条**独立写盘线程**；采集回调只往无界通道 `send` 一块 PCM，文件写入与停止时的长度回填都在该线程完成（音频回调里做文件 IO 会直接造成爆音/丢帧）。
- **Web**：没有可阻塞线程，改为在内存累积 PCM，`stop_record` 时一次性生成完整 WAV 交平台层用 `<a download>` 触发下载；此时 `path` 只作为**下载文件名**。
- **收尾时序**：`stop_record` 立即返回，原生写盘线程可能还要几毫秒才把 `RIFF` / `data` 长度回填完；若紧接着立刻读该文件，请给一点时间或轮询文件长度稳定。
- `close` 会同时结束进行中的录音（等价于先 `stop_record`）。

## 平台权限要求

| 平台 | 需事先声明 | 运行时行为 |
|------|------------|------------|
| 桌面 | 无 | 系统隐私设置全局拒绝时打开失败，经 `error` 回报 |
| Web | 页面必须在**安全上下文**（HTTPS 或 `localhost`），否则拿不到 `navigator.mediaDevices` | 浏览器弹授权框；拒绝后 `error` 给出「麦克风授权被拒绝」 |
| Android | `AndroidManifest.xml`：`<uses-permission android:name="android.permission.RECORD_AUDIO"/>`（建议同时声明 `<uses-feature android:name="android.hardware.microphone" android:required="false"/>`） | 采集线程开流前经 `PermissionOps` 能力槽请求运行期授权，等结果最多 30s；被拒 / 超时则回报错误 |
| iOS | `Info.plist`：`NSMicrophoneUsageDescription`（缺失时系统直接拒绝并可能判违规） | 壳侧启动时把 `AVAudioSession` 设为 `PlayAndRecord` + `DefaultToSpeaker` + `MixWithOthers` 并 `setActive`（cpal 只开 RemoteIO、不配置会话），首次录音由系统弹授权框 |

::: warning 注意
- `android.permission.RECORD_AUDIO` 由 core 的采集线程主动申请（经 `platform::PermissionOps`，由 `huiyu-gui-platform-android` 注入桥接实现）；`requestPermissions` 只能主线程调用，故桥内 `runOnUiThread` 投递，NativeActivity 不回投授权结果 → 只能轮询 `checkSelfPermission` 确认。
- iOS 无需在 Rust 侧申请：`AVAudioSession` 配好后系统在首次访问音频输入时自动弹框。
- 桌面端会按「请求采样率 → 设备支持格式」协商；请求值不可用时回落到设备默认采样率，真实值以 `microphone_sample_rate` 为准。
- `index` 为枚举序号（Web 按 `enumerate_devices` 的 `audioinput` 顺序，`0` 走浏览器默认设备）；无效序号不会让 `open` 返回 `false`，而是稍后经 `error(id)` 回报。
- 平台没有采集能力时（未注入后端且未开启 `sys-microphone`）`open` 返回 `false` 且不会 panic，可用 `microphone_supported()` 先行降级提示。
:::

## 相关组件

- [Progress 进度条](progress.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [Audio 音频播放](audio.md)
- [Camera 摄像头采集](camera.md)
