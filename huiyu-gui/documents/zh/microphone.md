# Microphone 麦克风采集

## 概述

麦克风采集（Microphone）是**按平台分叉后端的音频输入门面**：采集侧把单声道/多声道 16bit PCM 写入共享状态，同时算出**块级 RMS 电平与峰值**；UI 侧把电平喂给 [Progress](progress.md) 做电平表、把 PCM 读出来自行处理或落盘成 WAV。直播场景另有三项采集面能力：**软静音/软件增益**（不关设备闭麦）、**推送式 PCM sink**（块流消费，不丢块）、**单调时间戳**（音视频对齐）。消费侧完全平台无关，四端只是「谁把 PCM 写进来」不同：

| 平台 | 后端 | 采集方式 |
|------|------|----------|
| 桌面（Windows=WASAPI / macOS=CoreAudio / Linux=ALSA） | core 内建 `cpal` 输入流 | 独立采集线程（回调里只算电平 + 投递 PCM） |
| Android | core 内建 `cpal`（AAudio） | 同上；开流前先过 `RECORD_AUDIO` 运行期授权 |
| iOS | core 内建 `cpal`（RemoteIO AudioUnit） | 同上；需壳侧把 `AVAudioSession` 切到 `PlayAndRecord` |
| Web | `huiyu-gui-platform-web` 注入 `MicrophoneOps` | `getUserMedia` → `AudioContext` + `ScriptProcessor` 音频回调 |

::: warning Microphone 不是 DSL 组件
`Microphone` 标签不会被 `create_widget` 解析——它是**纯静态 API 门面**（按 `id` 管理多路采集），在 Rust 回调中命令式调用；DSL 侧只需要普通 `Label` / `Progress` 承接数值，用 `{{字段}}` 绑定。
:::

非桌面端（含 Android/iOS 的 Web 形态自建宿主）的能力由平台 crate 在启动时经 `platform::set_microphone_ops` 注入；原生内建后端由 core 的 `sys-microphone` feature 门控（**默认关闭**，由门面 `audio` 一并开启——见下方「能力开关」）。两端都没有时 `open` 返回 `false`，`error` 给出原因。

::: warning 能力开关（默认关）
`cpal` 采集后端由 core 的 `sys-microphone` feature 门控，门面侧统一经 `audio` 开启（它同时打开
播放后端 `sys-audio`）。未开启时 `cpal` 不进依赖图，`Microphone::supported()` 只取决于平台能力槽
（Web 恒可，其余未注入即 `false`），`list_devices()` 返回空表。

```toml
huiyu-gui = { version = "0.1", features = ["audio"] }
```
:::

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

完整示例见 `huiyu-gui-example/assets/ui/ac/microphone.ui` + `view/microphone.rs`（启动中心「麦克风采集」页：设备枚举 / 打开关闭 / 切换设备 / 实时三电平表（原始 RMS、峰值、送出电平）/ 软静音与增益 / 推送 sink 计数 / 权限状态 / WAV 录音）。

## Microphone API（global_api 门面函数，按 `id` 多路管理）

| 函数 | 说明 |
|------|------|
| `microphone_open(id, index, sample_rate) -> bool` | **异步受理**打开第 `index` 号输入设备：`true` 仅表示请求已发出；`sample_rate` 传 `0` 用系统默认；同 id 重复调用先关旧再开新（内部转调 `open_with`） |
| `microphone_open_with(id, &MicrophoneOptions) -> bool` | 完整参数打开（声道 / Web 约束 / 缓冲帧数），见「打开参数与设备切换」 |
| `microphone_switch_device(id, index) -> bool` | 切设备（B2）：保留 muted/gain/sink；序号非法**立即**返回 `false` 并写 `error` |
| `microphone_permission() -> PermissionState` | 权限预查询（B3）：`Unknown` / `Prompt` / `Granted` / `Denied`，见「权限预查询」 |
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
| `microphone_capture(id) -> Option<MicrophoneChunk>` | 取最近一块完整 PCM（`pcm: Arc<Vec<i16>>` 交错采样、`sample_rate` / `channels` / `seq` / `timestamp_us`），克隆 `Arc` 代价低（**最新覆盖**语义，直播取流用 sink） |
| `microphone_set_muted(id, bool)` / `microphone_is_muted(id)` | 软静音（A1）：只把**送出**的 PCM 置 0，设备保持打开 |
| `microphone_set_gain_db(id, f32)` / `microphone_gain_db(id)` | 软件增益（dB，钳到 `-60~60`；在采集回调里逐块缩放并限幅） |
| `microphone_level_out(id)` / `microphone_peak_out(id)` | 静音/增益**之后**的送出电平（`level` / `peak` 仍为原始值） |
| `microphone_set_sink(id, Option<MicrophoneSink>)` / `microphone_dropped_chunks(id)` | 推送式 PCM 消费（A2），见「推送式 PCM sink」 |
| `microphone_resample_i16(input, from, to)` / `microphone_encode_wav(pcm, rate, ch)` | PCM 工具（D3），见「PCM 工具」 |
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

枚举结果里 `index` 即 `open` / `open_with` 要用的序号；`switch_device` 也会先用同一份清单校验序号是否存在。

::: warning Web 端要调两次
浏览器在用户授权前不给 `label`（名称一律为空）、`deviceId` 也可能只是临时值，而枚举又是异步的。故 Web 上正确的用法是：**先 `microphone_open` 走完一次授权**，之后再调 `microphone_list_devices()` 才会拿到带真名称的完整列表。
:::

## 打开参数与设备切换（B1 / B2）

`microphone_open_with` 收 `MicrophoneOptions`（全部字段可选，`None` 表示用后端默认值）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `index` | `Option<usize>` | 设备序号：`None` = **系统默认输入设备**；`Some(i)` = `microphone_list_devices` 返回的 `index` |
| `sample_rate` | `Option<u32>` | 期望采样率（`None` 或 `0` = 系统默认） |
| `channels` | `Option<u16>` | 期望声道数（`None` = 单声道优先；原生在 `pick_config` 里协商） |
| `echo_cancel` / `noise_suppress` / `auto_gain` | `Option<bool>` | **仅 Web 生效**（`getUserMedia` 三个约束）；桌面/移动原生为 no-op |
| `buffer_frames` | `Option<u32>` | 原生 = `BufferSize::Fixed`；Web = `ScriptProcessor` 块大小（钳到 256~16384、按 256 对齐） |

```rust
use huiyu_gui::core::common::global_api::{self, MicrophoneOptions};

let ok = global_api::microphone_open_with("mic0", &MicrophoneOptions {
    index: None, // 系统默认设备；要指定设备填 list_devices 返回的 index
    sample_rate: Some(48_000),
    channels: Some(1),
    echo_cancel: Some(true),
    noise_suppress: Some(true),
    auto_gain: Some(false),
    buffer_frames: Some(1024),
});
```

切设备用 `microphone_switch_device(id, index)`：内部是「校验序号 → close → 重新 open」，**保留** muted / gain / sink，采样率沿用当前实例的实际值。与旧 `open` 的差异：序号非法时**立即返回 `false`** 并写入 `error`（不打扰现有采集）；旧 `open` 对无效 index 只会在稍后经 `error(id)` 回报。Web 端 `deviceId` 要等一次授权完成后才稳定。

## 电平与 PCM

- **电平口径**：`level` 是该块所有采样点的 RMS（不区分声道），`peak` 是绝对值最大值，均已归一化到 `0.0~1.0`；`level_db = 20*log10(level)`，静音块钳到 `-120` 而不是 `-inf`。
- **数据格式**：`MicrophoneChunk.pcm` 为 `i16` **交错**采样（`channels` 个一组），采样率以 `sample_rate` 为准（可能与请求值不同——后端会协商）。
- **消费方式**：UI 高频刷新只需 `level` / `peak`；要做事后分析（波形、ASR、上传）用 `read_pcm` 免拷贝读整块，或直接 `start_record` 落盘；直播取流用 `set_sink`（块流语义，不覆盖、不丢块）。
- **电平双口径**：`level` / `peak` 是原始输入；`level_out` / `peak_out` 是静音/增益后实际送出的值。静音时前者照常跳动，后者为 0。
- **节奏**：核心不做节流，每收到一块就更新共享态。UI 侧建议挂 `FrameAnimation` 并自行节流（示例为 30fps 里每 3 帧读一次、每 1s 刷新一次统计文本），既够顺滑又不浪费重绘。

## 直播开关：软静音与软件增益（A1）

直播里「闭麦」**不能用 `close` 表达**：close 会释放设备，重开要重新授权/重新协商格式，中间有 200~700ms 空档，还会反复触发系统「麦克风使用中」提示。正确做法是软静音：

```rust
global_api::microphone_set_muted("mic0", true);   // 设备保持打开，只把送出的 PCM 置 0
global_api::microphone_set_gain_db("mic0", 6.0);  // 软件增益 +6dB（钳到 -60~60）
```

三条语义（实现集中在 `publish_pcm` 一处，四端一致）：

1. **电平分两套**：`level` / `peak` 仍是**原始输入**（静音时电平表照常跳动，用户才知道设备没坏）；`level_out` / `peak_out` 是实际送出的电平；
2. **静音段录音写 0 而不是跳过**：`recorded_frames` 照常累加，保证 WAV 时长与音画对齐；
3. **`muted` 与 `close` 的区别**：只有要「系统麦克风指示灯灭」才用 `close`，代价是重新授权与重新协商。

增益在采集回调里逐块乘 `10^(dB/20)` 并限幅到 `i16` 范围（过大将失真）。AEC / NS / AGC 只经 `MicrophoneOptions` 在 Web 生效，桌面没有等价物（cpal 不提供，纯 Rust 无 webrtc-audio-processing 级别的实现），桌面可用只有这条软增益。

## 推送式 PCM sink（A2）

`capture` / `read_pcm` 是**最新覆盖**语义：每块到来都会替换共享状态里上一块。示例页 30fps 里每 3 帧读一次（约 100ms），而 cpal 一块约 10~21ms → 100ms 只能读到 5 块里的 1 块。预览无所谓，直播是块流语义，不能覆盖，故提供推送式消费：

```rust
use std::sync::Arc;

let sink: global_api::MicrophoneSink = Arc::new(|chunk: &global_api::MicrophoneChunk| {
    // 编码/推流在这里消费 chunk.pcm（i16 交错）、sample_rate、channels、seq、timestamp_us
    // ⚠ 这里不能再调任何 Microphone::*，也不要长时间阻塞
    let _ = chunk;
});
global_api::microphone_set_sink("mic0", Some(sink));
// 之后可读 global_api::microphone_dropped_chunks("mic0") 观察消费是否跟不上
global_api::microphone_set_sink("mic0", None); // 取消
```

四条契约（缺一条就会被误用）：

1. 原生端回调在**独立分发线程**（`mic-sink`）执行，不在采集回调里（避免用户代码拖慢采集）；Web 端没有可起线程的环境，回调直接在音频回调线程同步调用；
2. 回调内不得再调任何 `Microphone::*`（会与采集/分发路径互相等待）；
3. 消费慢时**丢最旧**并计入 `dropped_chunks`（队列容量 32 块），绝不无限堆积；
4. 回调在**释放共享锁之后**调用，不在锁内跑用户代码。

同一个 id 上重复 `set_sink` 以最后一次为准，旧分发线程会被关闭（不 join）。

## 采集时间戳（A3）

`MicrophoneChunk.timestamp_us` 是以**该实例 `open` 时刻为 t0 的单调时钟**（不用 Unix 时间：Web/Android 的系统时钟可被改）。[CameraFrame](camera.md) 同增 `timestamp_us`，且同一约定；音视频对齐时两边都以各自 start 为 0，应用侧只需对齐两个 t0。

多设备同时采集时各设备各有自己的 t0；跨设备对齐需要自行处理两个起点。时间戳与 `seq` 同步递增，可用于丢块检测与播放时钟控制。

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
- 桌面端会按「请求采样率 → 设备支持格式」协商；只在可构建的 `F32/I16/U16` 里挑（WASAPI 会把 U8/I24/I32 等一并列为支持，不能照单全收）；协商或开流失败会**自动退回系统默认配置 + 默认缓冲**再试一次，仍失败才经 `error` 回报；真实采样率以 `microphone_sample_rate` 为准。
- `index` 为枚举序号（Web 按 `enumerate_devices` 的 `audioinput` 顺序，`0` 走浏览器默认设备）；传 `None` 在桌面走 `default_input_device`，**不能把 `None` 折成枚举 0 号**（Windows 枚举顺序不等于默认设备，0 号可能是 ToDesk Virtual Audio 等虚拟声卡，采到的只是循环缓冲/静音）；**旧 `open`** 对无效序号不会返回 `false`，而是稍后经 `error(id)` 回报；需要立即失败语义用 `microphone_switch_device`（它先校验序号）。
- 平台没有采集能力时（未注入后端且未开启 `sys-microphone`）`open` 返回 `false` 且不会 panic，可用 `microphone_supported()` 先行降级提示。
:::

### 权限预查询（B3）

`microphone_permission()` 返回 `PermissionState { Unknown, Prompt, Granted, Denied }`：

| 平台 | 判定方式 |
|------|----------|
| Android | `PermissionOps::is_granted(RECORD_AUDIO)`：已授予 → `Granted`；本进程请求过仍未授予 → `Denied`；否则 `Prompt` |
| Web | 后端缓存 `getUserMedia` 结果：成功 → `Granted`，`NotAllowed` / `SecurityError` → `Denied`，未试过 → `Prompt` |
| 桌面 / iOS | 无运行期权限概念，返回 `Prompt`（首次开流时由系统弹框） |
| 无采集后端 | `Unknown` |

示例页据此在「直播控制」一行显示「已授权 / 待授权 / 已拒绝」，拒绝时引导去系统/浏览器设置，而不是点了才失败。

## PCM 工具（D3）

- `microphone_resample_i16(input, from, to)`：线性插值重采样（纯函数），适合语音预览；高质量重采样请交给专业库。
- `microphone_encode_wav(pcm, rate, channels)`：把任意 16bit PCM 打包成完整 WAV（RIFF/PCM16，44 字节头）。
- `MicrophoneChunk::to_f32()` / `to_mono()` / `to_wav()`：归一化到 `-1.0~1.0`、多声道取平均、整块打包 WAV。
- 典型预处理：`to_mono()` 后按 `microphone_resample_i16(_, 48_000, 16_000)` 得到编码器常用的 16kHz 单声道。

## 直播链路边界

- 框架提供：`Camera` 的 RGBA 帧 + `Microphone` 的 PCM 块 + 单调时间戳 + 推送 sink；
- 框架**不提供**：编码器、封装格式、RTMP / RTMPS / WebRTC / SRT 协议栈。卡点在**视频编码器**（H.264 纯 Rust 编码器无成熟实现；`rusty_h264` 只解不编），不是采集；
- 音频侧 `rusty_aac` 已在依赖内且带 AAC-LC 编码（RTMP/FLV 的标准音频编码），但框架只做采集面，编码与封装留应用层；
- `AudioHost` 只能选默认输出设备（监听/回放受限）；iOS `AVAudioSession` 在 `PlayAndRecord` / `Playback` 间的切换、Android audio focus + `MODE_IN_COMMUNICATION` 属壳侧职责。

## 相关组件

- [Progress 进度条](progress.md)
- [FrameAnimation 帧动画](frame_animation.md)
- [Audio 音频播放](audio.md)
- [Camera 摄像头采集](camera.md)
- [Usb USB 设备接入](usb.md)
- [Permissions 运行期权限](permissions.md)
