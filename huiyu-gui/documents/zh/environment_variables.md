# 运行期开关（环境变量）参考手册

> 本文是 `HYGUI_*` 环境变量的**权威详解**：每个变量的用途、取值、缺省、读取时机、相互作用与配套读数。
> [ReadMe 附录 A](../../../ReadMe.md#附录-a--运行期开关环境变量速查) 是**速查表**，本文是**说明书**；两者口径一致，细节以源码为准。
>
> 解析入口：[`huiyu-gui-common/src/knob.rs`](../../../huiyu-gui-common/src/knob.rs) —— 全框架共用一套取值口径（例外逐条注明）。
> 单测占位名、宏生成符号、已固化删除的旋钮不算对外开关，见文末 [已固化 / 删除清单](#10-已固化--删除清单迁移对照)。

## 目录

- [1. 总览：三层配置与变量地图](#1-总览三层配置与变量地图)
- [2. 统一取值口径](#2-统一取值口径)
- [3. 诊断开关（A.2，15 个）](#3-诊断开关a215-个)
- [4. CPU 渲染链路（A.3，3 个）](#4-cpu-渲染链路a33-个)
- [5. GPU 直出链路（A.4，2 个）](#5-gpu-直出链路a42-个)
- [6. 链路选择与平台（A.5，3 个）](#6-链路选择与平台a53-个)
- [7. DSL 语义与绑定重放（A.6，3 个）](#7-dsl-语义与绑定重放a63-个)
- [8. 构建 / 打包工具（A.7，4 个）](#8-构建--打包工具a74-个)
- [9. 非 `HYGUI_` 前缀但生效的变量（3 个）](#9-非-hygui_-前缀但生效的变量3-个)
- [10. 已固化 / 删除清单（迁移对照）](#10-已固化--删除清单迁移对照)
- [11. 日常速查与排错](#11-日常速查与排错)

---

## 1. 总览：三层配置与变量地图

框架有**三层**配置手段，别混用：

| 层 | 手段 | 生效时机 | 本文是否覆盖 |
|---|---|---|---|
| 编译期 | `Cargo.toml` 的 `profile` / `features` | 构建时，写进二进制 | 否（见 [ReadMe §编译与特性](../../../ReadMe.md)） |
| 运行期 | `HYGUI_*` 环境变量 + 非前缀变量 | 进程启动时读一次为主 | **是** |
| 构建工具 | `cargo hygui` 动作参数 + A.7 变量 | 打包/运行时由工具读取 | 是（A.7） |

```mermaid
flowchart TD
    ROOT["运行期配置"] --> DIAG["A.2 诊断开关（15）<br/>插桩 / 看门狗 / 门禁 / 泵让出"]
    ROOT --> CPU["A.3 CPU 渲染（4）<br/>并行光栅 / 带数 / 脏区拆分 / 降采样脏区"]
    ROOT --> GPU["A.4 GPU 直出（2）<br/>MSAA 逃生 / 流层上限"]
    ROOT --> LINK["A.5 链路选择（3）<br/>软渲 / 渲染缩放 / 降采样锐化"]
    ROOT --> DSL["A.6 DSL 语义（3）<br/>严格档 / 重放对照"]
    ROOT --> BUILD["A.7 构建工具（4）<br/>项目根 / 签名目录 / 预压缩 / JDK"]
    ROOT --> OTHER["非前缀（3）<br/>WGPU_BACKEND / RUST_LOG / RUST_BACKTRACE"]
    DIAG -.->|"复合预设"| DIAGALL["HYGUI_DIAG"]
```

**当前生效总数**：`HYGUI_*` 32 个 + 非前缀 3 个。日常真正需要接触的只有 4 个：`HYGUI_PERF`、`HYGUI_RENDER_SCALE`、`WGPU_BACKEND`、`HYGUI_SURFACE`；其余大多默认关、不设即无开销（`HYGUI_DOWNSCALE_SHARPEN` 现默认 0.4 且仅 100% DPI 原生/降采样档生效，`HYGUI_TEXT_LIGHT_GAMMA` 默认 2.2 且随字形缓存一次算定、无逐帧开销）。

---

## 2. 统一取值口径

```mermaid
flowchart TD
    START["读取 HYGUI_XXX"] --> KIND{"变量类型？"}
    KIND -->|布尔| BOOL["trim 后 0 / false / off / no / 空 ⇒ 关<br/>其余非空 ⇒ 开"]
    KIND -->|数值| NUM["trim 后 parse 成功 ⇒ 覆盖<br/>失败 / 未设置 ⇒ 缺省"]
    KIND -->|复杂格式| COMPLEX["档位 / 名单 / 字面量<br/>按各自语义解析"]
    KIND -->|三态 TriKnob| TRI["进程内 set() 优先<br/>未决时才读 env"]
    BOOL --> WASM{"target = wasm32？"}
    NUM --> WASM
    COMPLEX --> WASM
    TRI --> WASM
    WASM -->|是| DEF["恒走缺省档<br/>无环境变量能力"]
    WASM -->|否| LOCK["OnceLock：进程内只读一次<br/>运行中改 env 不生效"]
```

- **布尔**：trim 后为 `0` / `false` / `off` / `no` / 空串 ⇒ **关**（大小写不敏感）；其余非空值 ⇒ **开**（`1`/`true`/`on`/`yes` 只是惯用写法，不是白名单）。
- **数值**：trim 后能 `parse` 成功 ⇒ 覆盖值；解析失败或未设置 ⇒ 缺省档。合法域（如 `> 0`）逐开关注明。
- **复杂格式**：`HYGUI_CALLBACK_GATE` 档位、`HYGUI_CB_GATE_EXEMPT` 名单、`HYGUI_SURFACE` 字面量、`HYGUI_NO_PRECOMPRESS` 非空判定——各有独立语义，逐条在表内注明。
- **历史口径差异已统一**：旧 core/wgpu 的 `!= "0"` 口径下 `false`/`off` 曾被当作「开」，现一律为「关」。2026-12-20 最后收敛的例外是 `HYGUI_DISABLE_MSAA`（原 `var_os` 旧口径把 `false`/`off` 误判为禁用，现走 `env_flag`）。

### 2.1 读取时机：`TriKnob` 与 `OnceLock`

```mermaid
flowchart LR
    ENV["环境变量"] --> DECIDE{"使用哪种旋钮？"}
    DECIDE -->|TriKnob| TK["未决 / 强制开 / 强制关<br/>进程内 set() 可反复切档<br/>适合同进程 A/B"]
    DECIDE -->|OnceLock| OL["首次读取即固化<br/>运行中改 env 无效<br/>适合进程级常量"]
    TK --> AB["before / after 同一进程<br/>消除构建热度与 CPU 调频噪声"]
    OL --> RE["需切档 ⇒ 改程序化入口<br/>如 set_render_scale / with_max_layers"]
```

- **TriKnob**（⚑）：环境变量与进程内 `set()` 双通道，`set()` 优先。A/B 实测要求 before/after 落在同一进程，故保留此通道。
- **OnceLock**：每进程只读一次，运行中改环境变量不生效。要运行期切档须走程序化入口（`global_api::set_*_render_scale`、`StreamHub::with_max_layers` 等）。
- **wasm / Web**：无环境变量能力，全部开关走缺省档（插桩恒关）。

### 2.2 复合预设 `HYGUI_DIAG`（2026-12-20 新增）

```mermaid
flowchart LR
    DIAG["HYGUI_DIAG<br/>perf,trace / all / off"] --> PERF["组 perf<br/>⇒ HYGUI_PERF=1"]
    DIAG --> TRACE["组 trace<br/>⇒ HYGUI_CB_TRACE=1"]
    PERF --> FINE{"细粒度变量<br/>显式设置？"}
    TRACE --> FINE
    FINE -->|是| WIN["细粒度优先<br/>例：DIAG=all + PERF=0 ⇒ perf 仍关"]
    FINE -->|否| OPEN["按预设开"]
```

一行打开一组**默认关的布尔取证开关**：

- 取值 = 逗号分隔的组名（trim + 大小写不敏感）：`perf`（性能流水账总门）、`trace`（回调入口抓栈）、`all`（两组全开）、`off`/`none`（全关，缺省）。
- 未设置 / 未知 token 一律忽略。
- **组内细粒度变量显式设置优先**——老配置零回归。
- 只收布尔开关；数值阈值与复杂格式变量本质是**参数**，各有独立数值，仍各自独立设置，不并入预设。

---

## 3. 诊断开关（A.2，15 个）

### 3.1 总表

| 环境变量 | 作用 | 取值 / 缺省 | 读取时机 |
|---|---|---|---|
| `HYGUI_DIAG` | 复合预设：`perf` / `trace` / `all` / `off` | 缺省 `off`；细粒度显式设置优先 | OnceLock |
| `HYGUI_PERF` | perf 单行日志总门（`perf\|<节点>\|<耗时us>\|<指标>`），CPU/GPU 两条链路同一口径 | `1` 开；缺省**关** | OnceLock（另有 `force_perf(bool)` 进程内旁路） |
| `HYGUI_PERF_SLOW_CB` | 慢回调墙钟阈值（us） | `>0`；缺省 16000（≈一帧 60fps） | OnceLock |
| `HYGUI_PERF_STALL_CB` | 回调停摆阈值（ms），同时是等锁告警门槛 | `>0`；缺省 3000 | OnceLock |
| `HYGUI_CB_TRACE` | 回调每轮入口抓栈（停摆 dump 附入口栈；取证开关，每轮毫秒级开销） | 缺省**关** | OnceLock |
| `HYGUI_CLIP_STATS_EVERY` | 遮罩缓存命中率日志间隔（次） | `>0`；缺省 600 | OnceLock |
| `HYGUI_CB_SAMPLE_MS` | 回调看门狗采样间隔（ms） | `≥50`；缺省 500 | OnceLock |
| `HYGUI_CB_DEADLOCK_MS` | 回调判死阈值（ms） | `>0`；缺省 = 停摆阈值 × 6 | OnceLock |
| `HYGUI_RENDER_DEADLOCK_MS` | 渲染档判死阈值（ms，只作用于渲染泵阶段） | `>0`；缺省 = 回调判死阈值 | OnceLock |
| `HYGUI_CB_WATCHDOG_ABORT` | idle 达此值（ms）→ 落盘后 abort（快速失败自愈） | 缺省 0 = **关**；建议 ≥ 判死阈值 × 3 | OnceLock |
| `HYGUI_CB_PRE_ABORT_MS` | abort 前钩子硬预算（ms，超时照样 abort） | `>0`；缺省 500 | OnceLock |
| `HYGUI_CB_GATE_WARMUP_MS` | 回调门禁预热窗（ms，窗内只留痕不判死） | 缺省 3000；`0` 关闭预热 | OnceLock |
| `HYGUI_CB_GATE_EXEMPT` | `fail` 档豁免名单：逗号分隔 handler 名或 `view:<id>` | 复杂格式；缺省空名单 | OnceLock |
| `HYGUI_CALLBACK_GATE` | 慢回调处置档位：`warn` / `throttle` / `panic` / `fail` | 缺省按构建模式 debug=`throttle` / release=`warn` | OnceLock |
| `HYGUI_CB_YIELD_ROUNDS` | 回调泵一轮最多让出几轮；`0` 退回「一次不让出」 | `≥0`；缺省 8 | OnceLock |

> ⚠ `HYGUI_CLIP_STATS_EVERY` 的计数是**自进程累计、不逐帧归零**，只适合看长期命中率，**不能**用来读「某一帧的 mask 访问是否下降」（M101·C5 结清时踩过）。

### 3.2 慢回调分级与处置

```mermaid
flowchart TD
    CB["回调执行"] --> WALL{"墙钟 ≥ 阈值<br/>且 yields == 0？"}
    WALL -->|否| OK["正常"]
    WALL -->|是| L1["L1：callback.slow<br/>阈值 PERF_SLOW_CB（16ms）"]
    L1 --> COUNT["5s 窗口累计<br/>同一 handler + view"]
    COUNT --> L2{"≥ 3 次？"}
    L2 -->|是| BLOCK["L2：callback_blocking"]
    L2 -->|否| WAIT["继续累计"]
    BLOCK --> L3{"≥ 10 次<br/>且高频档事件？"}
    L3 -->|是| GATE["L3：进入 CALLBACK_GATE 处置"]
    GATE --> G1["warn：只升级日志"]
    GATE --> G2["throttle：丢弃新到达的同 handler 事件"]
    GATE --> G3["panic：dev 断言"]
    GATE --> G4["fail：单次即 exit(2)"]
```

- **判据**：`wall_us >= slow_callback_us() && yields == 0` —— 纯耗时长但中途有让出的不算；阻塞型（整条 UI 线程被占死）才算。
- **L2**（5s 窗口累计 3 次）升级 `callback_blocking`；**L3**（10 次）才进入处置，且**只有高频档事件**能走到 L3——用户点一下就该有反馈，丢弃点击是「静默丢交互」，比卡一下更糟。
- **窗口而非总计数**：总计数会让「跑了半小时偶发三次」的正常程序永久挂着限流态；窗口内没有新违规即自然回落，不需要清理线程。

### 3.3 回调门禁四变量（联动示意）

这四个变量是上一组问题的直接答案，放在一张图里看它们如何协作：

```mermaid
flowchart TD
    DET["阻塞型慢回调"] --> WIN["5s 窗口累计<br/>3次→L2 · 10次→L3"]
    WIN --> GATE{"CALLBACK_GATE<br/>处置档位"}
    GATE -->|warn| LOG["只升级日志<br/>release 默认"]
    GATE -->|throttle| DROP["丢弃新到达的同 handler 事件<br/>debug 默认 · 首次必投通知"]
    GATE -->|panic| PAN["debug_assert!<br/>仅 dev · release 等价 warn"]
    GATE -->|fail| FAIL["CI 硬门槛<br/>单次即 exit(2)"]
    FAIL --> EX1{"预热窗内？<br/>WARMUP_MS 默认 3000"}
    EX1 -->|是| PASS["只留痕不判死"]
    EX1 -->|否| EX2{"名单命中？<br/>CB_GATE_EXEMPT"}
    EX2 -->|是| PASS
    EX2 -->|否| EX3{"exempt_once 已申请？"}
    EX3 -->|是| PASS
    EX3 -->|否| DIE["callback.gate.violation<br/>exit(2)"]
```

**`HYGUI_CALLBACK_GATE`** — 处置档位，整套门禁的总开关：

- `warn`（release 默认）：只升级日志，不改行为，保底不影响现网。
- `throttle`（debug 默认）：丢弃**新到达**的同 handler 事件（在途任务不取消），首次触发必投一条通知，避免静默丢交互。
- `panic`（仅 dev 手工）：`debug_assert!` 形态，release 下等价 `warn`。
- `fail`（**CI 硬门槛**）：单次阻塞型慢回调即落 `callback.gate.violation` 并 `exit(2)`，不等 L2/L3 计数；只在 CI 开，绝不入发布产物。
- `OnceLock` 进程内读一次，非法值按未设置，wasm 恒按构建模式默认。

**`HYGUI_CB_GATE_WARMUP_MS`**（默认 3000）— 只在 `fail` 档有意义：进程起点（**首个 UI 泵轮次**，不是"首次慢回调"）后的这段时间内命中只留痕、不判死，用来盖住首帧字体 shaping、首个大表构建这类一次性重活。设 `0` 关闭预热——回放门禁会显式设 0，否则读数会被预热窗吃掉。

**`HYGUI_CB_GATE_EXEMPT`** — 也是只在 `fail` 档生效的白名单：逗号分隔的 handler 名或 `view:<id>`（trim + 转小写，空项和 `none` 被剔除，`none` 专供 CI 写"显式无豁免"）。用于把已知合理的慢回调从判死里摘出来。

三道豁免按固定顺序判定：**预热窗 → 名单 → 一次性**。前两道**不消耗**一次性豁免（否则一次首帧预热就把留给运行期某时刻的唯一名额白白吃掉）。第三道 `exempt_once(reason)` 不是环境变量，是代码里主动申请的一次性豁免，用完即失效。

### 3.4 看门狗与判死

- `HYGUI_CB_SAMPLE_MS`：看门狗采样间隔（默认 500ms，`≥50`）。
- `HYGUI_CB_DEADLOCK_MS`：回调判死阈值（默认 = 停摆阈值 × 6 = 18000ms）。
- `HYGUI_RENDER_DEADLOCK_MS`：渲染泵阶段判死阈值（默认 = 回调判死阈值）。
- `HYGUI_CB_WATCHDOG_ABORT`：idle 达此值（ms）→ 落盘后 abort（快速失败自愈），默认 0 = 关，建议 ≥ 判死阈值 × 3。
- `HYGUI_CB_PRE_ABORT_MS`：abort 前钩子硬预算（默认 500ms，超时照样 abort）。

> ⚠ `HYGUI_CB_DEADLOCK_MS` 有一个 **example 侧**的默认覆盖：`huiyu-gui-example` 开 `cb-hang` feature 时，若该变量**未显式设置**，装配期会 `set_var` 成 `1500`（`huiyu-gui-example/src/lib.rs`）——为了让「不开看门狗也会有 `callback.stall_scale`」那条验收腿能单独调大阈值。跑该夹具时读到的判死阈值**不等于**框架缺省。

### 3.5 回调泵让出 `HYGUI_CB_YIELD_ROUNDS`（默认 8）

- 跟门禁无关，是回调泵尾的让出配额：`yield_now` 只给一个 poll 窗口，同拍齐发的多个 `Timer` 在队列里排成一串，跑完一条就回泵，形成"这拍跑 1 轮、下拍空 1 轮"交替，被空掉的恰是上屏那轮（实测 `1轮:5682 / 2轮:189 / 0轮:189`）。
- 让出几轮即可把当拍已入队的事件就地排空；上限必须有界（防回调里 `loop { spawn_ui(..) }` 把泵钉死）。
- `0` 退回"一次不让出"的旧形态，仅供对照取证。

### 3.6 perf 日志节点（受 `HYGUI_PERF` 总门）

**core 侧脏渲染分腿**——六条分支各有自己的节点，**不要把它们当同一个「渲染耗时」求平均**：

| 节点 | 对应分支 |
|---|---|
| `perf\|render.full\|<us>\|…` | 全量支（排在其余三支之前），拆 `lock_wait/draw_tree/overlay/present` |
| `perf\|render.incr\|<us>\|…` | 增量支，拆 `draw/present`；⚠ 是单帧渲染耗时、**不是帧间隔** |
| `perf\|render.ovl_removed\|<us>\|…` | 浮层关尽，`path=restore` / `path=refull` 两腿差一个量级 |
| `perf\|render.ovl_add\|<us>\|…` | 浮层新开 / 重注册，含 `save_background_smart` |
| `perf\|render.ovl_only\|<us>\|…` | 仅浮层脏、不重画基础层，`base_redraw=false` |
| `perf\|render.ovl_base\|<us>\|…` | 有浮层 + 基础层也脏，`base_redraw=true` |

以上六行 extra 统一带 `dirty=<脏件数>/<总件数>` 与 `ovl=<浮层条目数>`。

**数据缺口**：`perf\|raster.bands` 单行给 `drawn=/ratio/text_hit=`，而 `shape_hit` / `blit_hoist` / `swizzle_px` / `damage_*` / `text_evict` 五项仅存在于 `Burden::snapshot()`（唯一消费方已删除）⇒ 真机侧**复采不到**，做 A/B 时别把它们当可用读数。

---

## 4. CPU 渲染链路（A.3，4 个）

| 环境变量 | 作用 | 缺省 / 取值 |
|---|---|---|
| `HYGUI_PAR_RASTER` ⚑ | 行带并行总门（tiny-skia / vello-cpu 共用）：除图元光栅切带外，也覆盖 tiny-skia 面积降采样及其后轻度锐化（`HYGUI_DOWNSCALE_SHARPEN`）的输出行切带；`0` 强制串行一键回退；**显式设置**（含 `=1`）跳过 D2 自适应门、行为同旧版；未设置时按页面工作量自适应定带数 | 编译侧：三个桌面 target 默认开 `hy-par-raster`；运行侧缺省 = **D2 自适应档**。两者另设 256K 输出像素门槛，低于门槛不付线程起停开销 |
| `HYGUI_PAR_RASTER_BANDS` | 并行带数覆写（`1` = 不切带）。逻辑核数会超订内存带宽，按机型标定最优带数 | 未设置 = 逻辑核数 |
| `HYGUI_DAMAGE_SPLIT` ⚑ | C2 假全量拆多矩形提交 | **关**（滚动场景不放行，已标定） |
| `HYGUI_DOWNSCALE_DAMAGE_SPLIT` ⚑ | C2-D 降采样档专用放行：矢量超采样下整幅面积降采样远贵于普通 swizzle，故 `bbox_over` 时不再强取整幅拷贝，改走逐矩形脏区分支；只影响降采样路径 | **开**（`0` 强制回退做同页 A/B）。依据：3.0× 主屏实测整幅 `copy` 109ms vs 逐矩形脏带 15ms，旧「滚动不放行」标定在整幅约 10ms 的无降采样时代做出，结论反转 |

**⚑ = TriKnob 三态旋钮**：环境变量与进程内 `set()` 双通道，供同页 A/B。

> ⚠ `logical cores` 超订内存带宽时并行反而亏——`PAR_RASTER_BANDS` 是标定旋钮，不是"越大越快"。

---

## 5. GPU 直出链路（A.4，2 个）

| 环境变量 | 作用 | 缺省 / 取值 |
|---|---|---|
| `HYGUI_DISABLE_MSAA` | 强制不给 Scene3D 建 4x MSAA 管线（`pipeline_msaa4` 留 `None` ⇒ 视口自动降 1x）。逃生场景：某些驱动「管线能建、但 resolve 实测不生效」。**与性能无关**——GL 后端下 Scene3D 整体不可用是 naga 翻不出 GLSL 所致 | 统一布尔口径（A.1）；缺省**关**（照常尝试 4x）；非 TriKnob |
| `HYGUI_STREAM_MAX_LAYERS` | 一个 `StreamHub` 愿意承接的流层数上限（M105 P0）。上限理由不是显存而是 present 热路径固定开销：每层每帧一次 `write_buffer` + draw call + 锁；`0` 会造出「永远申请不到层」的注册表，故越界夹住并留 warn | 缺省 **8**；合法域 `1..=32`；进程内读一次；亦可 `StreamHub::with_max_layers` 程序化指定 |

**GPU 分相日志**（受 `HYGUI_PERF` 总门，`huiyu-gui-render-wgpu/src/gpu_perf.rs`）：

| 节点 | 触发边界 |
|---|---|
| `perf\|gpu.raster\|<us>\|…` | 一次 `render_pass` 落帧批次（1× 为 1 pass，4× 为 2 pass；均 1 submit）；一帧多次 flush 就出多行 |
| `perf\|gpu.copy\|<us>\|kind=…` | 一次「纯拷贝型」提交，`kind=save_bg` / `restore_bg` / `scroll_blit` |

⚠ **口径五条**：① `encode_us`/`submit_us` 是 CPU 侧墙钟，wgpu 提交异步无栅栏 ⇒ 答不了「GPU 跑了多久」；② 行是**批次边界不是帧边界**，多窗口靠 `win=` 区分；③ 与 `present.surface` 命名有意不同（那边把单位写进值，本节点键名带 `_us`、值纯整数）；④ `cs=1` 表示本批 composite 脏区真收窄；⑤ 累加器每行 `take()` 无条件归零，读数是「本批次增量」而非「自进程累计」（与 `HYGUI_CLIP_STATS_EVERY` 相反）。**vello-cpu 后端至今零插桩**。

---

## 6. 链路选择与平台（A.5，2 个）

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_SURFACE` | mac CPU 软渲档强制回退 softbuffer 呈现（Metal 表面构造失败也会自动回退） | **只认一个字面量**：trim 后大小写不敏感等于 `softbuffer`；其余任意值等同未设置 |
| `HYGUI_RENDER_SCALE` | 渲染分辨率封顶系数（压低重载交互帧的光栅像素数，不改输入坐标口径） | `0 < r ≤ 4`，越界或解析失败 ⇒ 回退入参缺省；**OnceLock 只在建窗时读一次**，运行期动态切换走 `global_api::set_*_render_scale` |
| `HYGUI_DOWNSCALE_SHARPEN` | 输出轻度反锐化掩模，抵消「蒙一层雾」。两条路径生效：① 矢量超采样（`render_scale>1`）面积降采样后；② **100% DPI 屏的原生 1.0× 档**（不设 `HYGUI_RENDER_SCALE`，直接锐化重排后的输出，滚动帧只多 ~2ms，是低 DPI 屏「清晰 + 流畅」的推荐用法）。高 DPI 屏（scale>1 且不降采样）与最近邻放大档不生效 | `0 ~ 1.5`，**缺省 0.4（开）**；`0` = 不锐化基线，>1.0 可能有可见光晕。代价是对本帧脏区的二次遍历（行切带并行）；200% 主屏原生档与最近邻放大档自动短路为 0，无额外开销。OnceLock 只在渲染器构造时读一次，结果存实例字段 |
| `HYGUI_TEXT_LIGHT_GAMMA` | 近白色字覆盖度提亮：字形 2× 超采样降采样后，对**近白色字**（相对亮度 > 0.85）的覆盖度做幂曲线 `a' = 255·(a/255)^(1/γ)`，让深色底上的白字（顶栏导航、表格浮层）笔画变实、不再发淡断续；深色字与白底浅灰字不受影响 | `0.5 ~ 3`，**缺省 2.2**；`1` = 关闭。只在字形超采样路径（桌面 100% DPI 屏）生效，200% 主屏与 web 不变。零额外帧开销（随字形位图缓存一次算定）。OnceLock 进程内只读一次 |

---

## 7. DSL 语义与绑定重放（A.6，3 个）

这些开关改的是**行为剖面**而非耗时，缺省档都是「已标定后的正解」；`*_STRICT` 只为对照取证与运行期回退而存在。

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_STRICT_DSL` ⚑ | DSL 严格档：把「只可能是写错」的构建期形态（`else` 之后还有条件分支、重复 `else`）从 `warn` 升级为**构建期 panic**，消息前缀 `[HYGUI_STRICT_DSL]`，CI 可据此挡在合入前 | TriKnob，缺省**关**；进程内旁路 `WidgetFactory::set_strict_dsl(bool)`（跑完须复位）；详见 [conditional_branch](conditional_branch.md) |
| `HYGUI_SYNC_STRICT` | 低频事件收尾（阶段 ③）一律退回**全量回灰**，忽略视图侧脏字段集——回归保险兼判据 6 的对照面 | 缺省**关**（走最小重放）；详见 [widget_factory](widget_factory.md) |
| `HYGUI_REPLAY_STRICT` | 回调收尾的 ①② 两段（字段级最小重放 + 布局前置门）一律退回改造前的**全量**语义。与 ③ 的 `HYGUI_SYNC_STRICT` 配对 | 缺省**关**；两档**终值恒等、只有成本不同**（由门禁 `strict_replay_stage_matches_min_replay_end_state` 钉住） |

无 ⚑ 的 `*_STRICT` 都是 `OnceLock` **每进程只读一次**，运行中改环境变量不生效。

---

## 8. 构建 / 打包工具（A.7，4 个）

这四条由 `huiyu-gui-build`（CLI 工具）与其内嵌脚本读取，**不影响应用运行行为**。

| 环境变量 | 作用 | 取值 / 缺省 |
|---|---|---|
| `HYGUI_ROOT` | 显式指定项目根：workspace 根、独立 crate 目录、或仅含 `<crate>/` 的容器目录皆可（由 `normalize_root` 收敛）。指向不存在的目录 ⇒ 警告并继续自动定位 | 缺省从当前目录逐级上溯定位，再兜底编译期清单目录的父级 |
| `HYGUI_KEYSTORE_DIR` | 工具生成的 release 签名身份存放目录（**仓库外**，跨 clean/clone 持久） | 缺省 `<用户目录>/.huiyu-android` |
| `HYGUI_NO_PRECOMPRESS` | 跳过 web release 产物的 brotli / gzip 预压缩旁挂（缺 node 时也会自动跳过） | ⚠ **任意非空值即生效**（`var_os` + 非空判定，不走 A.1 布尔口径）⇒ 写 `=0` 同样是"跳过" |
| `HYGUI_JAVA_HOME` | Android 打包的 JDK 显式指定档，优先级最高：`HYGUI_JAVA_HOME` → 可用的 `JAVA_HOME` → `<sdk 同级>\jdk\*` → Android Studio / JetBrains JBR → 厂商 JDK → PATH 中 `<JAVA_HOME>\bin` 形态，取第一个 **≥17** | 由 `huiyu-gui-build/assets/build_android.ps1` 读取（不在 Rust 侧） |

---

## 9. 非 `HYGUI_` 前缀但生效的变量（3 个）

| 变量 | 作用 | 缺省 |
|---|---|---|
| `WGPU_BACKEND` | `vulkan\|dx12\|gl\|metal\|webgpu`（语法见 `wgpu::Backends::from_comma_list`），由 `huiyu-gui-render-wgpu/src/lib.rs` 的 `instance_from_env()` 读取 | 未设置时与 `Instance::default()` 逐位等价；桌面三后端取证矩阵全靠它 |
| `RUST_LOG` | tracing 标准变量；`cargo hygui debug` 仅在用户**未设置**时注入 `RUST_LOG=debug` | 运行档不碰 |
| `RUST_BACKTRACE` | `cargo hygui debug` 动作**无条件**注入 `1`（源码直接 `cmd.env("RUST_BACKTRACE", "1")`，注释所述"显式设置则以他为准"与代码不一致，以代码为准） | 仅 debug 动作注入 |

---

## 10. 已固化 / 删除清单（迁移对照）

下列名字在源码里已**无读取点**，仅作迁移对照。多数是"默认已开的性能旋钮固化"——环境变量通道删除、行为恒开或恒关；进程内 `set()` 若原是 ⚑ 仍保留。

| 分组 | 已删除 | 现状 |
|---|---|---|
| CPU | `HYGUI_PAR_COPY`、`HYGUI_BAND_CULL`、`HYGUI_OVERLAY_PARTIAL_BG`、`HYGUI_TEXT_CACHE_CAP`、`HYGUI_TEXT_SHAPE_CACHE`、`HYGUI_BLIT_CLIP_HOIST`、`HYGUI_C3_HOVER_CLIP`、`HYGUI_WIDGET_ROW_DIRTY`、`HYGUI_SCROLL_BLIT`、`HYGUI_CHILD_COAT`、`HYGUI_LABEL_TEXT_INCR` | 固化恒开 |
| CPU | `HYGUI_CURSOR_ENTER_DEDUP_MS` | 固化为常量 200 |
| CPU | `HYGUI_TEXT_SUBPIXEL_ORDER` | 2026-12-22 子像素路径整体删除（实测比灰度 AA 更糊）；文字统一走灰度 + 桌面 100% 屏 2× 超采样 |
| GPU | `HYGUI_GPU_COMPOSITE_SCISSOR`、`HYGUI_GPU_BATCH`、`HYGUI_GPU_TEXT_CACHE`、`HYGUI_GPU_PREMULTIPLY` | 固化恒开 |
| GPU | `HYGUI_GPU_MSAA_1X`、`HYGUI_GPU_PRESENT_SAMPLE` | 实验开关删除（默认 4×，呈现恒走原 copy 通路） |
| 平台 | `HYGUI_METAL_XACT`、`HYGUI_METAL_RESIDENT` | 前者恒 false、后者通路保留但产品档恒关 |
| 护栏 | `HYGUI_INPUT_EDIT_GUARD`、`HYGUI_CB_CANCEL_ON_STALL`、`HYGUI_RASTER_PROFILE` | 固化恒开（前者保留进程内旁路 `WidgetFactory::set_input_edit_guard(false)`） |
| DSL | `HYGUI_REPEATER_STRICT` | 2026-12-20 固化恒 false（做成率 0/7、两档逐帧像素全等） |
| DSL | `HYGUI_REPEATER_LOCAL` | 固化恒开 |
| 注入 | `HYGUI_UI_ASSETS_STAMP` | 孤儿注入删除（三处 `build.rs` 改为逐文件 `cargo:rerun-if-changed`） |
| 非开关 | `HYGUI_UI_DEPS_<视图名>` | `#[view]` 宏生成的依赖登记**结构体名**，不是环境变量 |
| 非开关 | `HYGUI_TEST_KNOB_NO_ENV*` | `knob.rs` 单测占位名，刻意不设 |

---

## 11. 日常速查与排错

**日常只需记住 4 个**：

```bash
HYGUI_PERF=1                  # 打开 perf 日志（排查卡顿/耗时）
HYGUI_RENDER_SCALE=1.5        # 矢量超采样（>1 时字形在更细网格光栅化后降采样）
WGPU_BACKEND=vulkan          # 指定 GPU 后端（取证矩阵）
HYGUI_SURFACE=softbuffer     # mac 强制软渲回退
```

**低 DPI 屏清晰度（已默认）**：扩展屏为 100% DPI 时**无需设任何环境变量**，输出轻度锐化 0.4 已默认生效（**不要**设 `HYGUI_RENDER_SCALE`）：文字变清晰的同时滚动帧保持流畅（1920×1017 实测滚动帧 ~10ms）。叠加 1.5× 超采样虽然同样清晰，但每帧多付 2.25 倍像素的光栅与降采样（同机实测 ~19ms/帧、p90 40ms），且拖回 200% 主屏会叠成 3.0× 倍率而明显卡顿。需要完全退回无锐化基线时设 `HYGUI_DOWNSCALE_SHARPEN=0`。

**按症状找变量**：

| 症状 | 先看 |
|---|---|
| 卡顿、想知道哪一帧慢 | `HYGUI_PERF=1` → `perf\|render.full` / `perf\|render.incr` / `perf\|gpu.raster` |
| 回调卡死 / 页面冻结 | `HYGUI_PERF_STALL_CB`、`HYGUI_CB_DEADLOCK_MS`、`HYGUI_CB_WATCHDOG_ABORT` |
| 想复现"点了没反应" | `HYGUI_CALLBACK_GATE=throttle`（debug 默认已开） |
| CI 要拦住慢回调 | `HYGUI_CALLBACK_GATE=fail` + `HYGUI_CB_GATE_WARMUP_MS=0` + `HYGUI_CB_GATE_EXEMPT=none` |
| 高刷视频帧率上不去 | `HYGUI_STREAM_MAX_LAYERS`、`HYGUI_DISABLE_MSAA`（逃生） |
| 并行光栅反而更慢 | `HYGUI_PAR_RASTER_BANDS` 标定，必要时 `HYGUI_PAR_RASTER=0` 串行回退 |

**排错心法**：多数开关是 `OnceLock` 进程内读一次——改完环境变量必须**重启进程**；需要同进程切换的走 ⚑ TriKnob 的 `set()` 或程序化入口。`HYGUI_DIAG` 是唯一能一行打开两个布尔取证开关的复合预设，但细粒度显式设置会覆盖它。

---

> 维护口径：新增 / 删除开关时，同步更新 [`knob.rs`](../../../huiyu-gui-common/src/knob.rs)、本文与 [ReadMe 附录 A](../../../ReadMe.md#附录-a--运行期开关环境变量速查)；不以漂移的固定总数代替源码核对。相关：[Surface](surface.md)、[widget_factory](widget_factory.md)、[ReadMe §3.5 渲染路径](../../../ReadMe.md#35-分端渲染路径总览光栅--呈现层)。
