# Huiyu GUI Roadmap

> 本文件是**进行中**路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 已完成基线与已关闭里程碑全部归档于 **[RoadmapFinished.md](RoadmapFinished.md)**（本文件对应位置只留指针）。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11 与 P2 的 M10 已全部交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩编译/真机验收；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（仅剩 G2/G4 两项即可关闭里程碑，收尾在即）
> → **M12 Web 呈现层遗留成本**（非阻塞内存/传输开销，其中 W3 诊断近零成本可先行）
> → **M14 麦克风直播能力与网络详情**（P1；A 组三项纯 core 改动、四端零平台代码，可直接开工）
> → **M13 USB 设备接入**（本轮只交付方案，待排期；先做 U1 契约骨架）
> → **M9 DSL 可视化设计器**（全新绿地大项，周期最长，排最后）。

---

## M6 · 平台扩展（P2）

> 触发来源：用户诉求（2026-10）

- [ ] iOS 真机可交付：`huiyu-gui-platform-ios` 在既有两段式打包基础上补齐真机运行与交互事件接通；
      验收 = 真机安装运行 + 鼠标/触摸联动
- [~] Android 真嵌 WebView（原 M7#13 转入）：**方案与实现代码已交付**——放弃 wry（其 Android 后端
      要求 AppCompatActivity 且单 Activity 单 WebView，与 NativeActivity + 自绘画布 + 多句柄叠加冲突），
      改为 JNI 直嵌框架自带 `android.webkit.WebView`：Java 桥 `HuiyuWebview`（壳模板 + example 已同步，
      WebView 挂 content 父容器、SurfaceView 挖洞保证恒在画布之上，叠加语义同桌面）；Rust 侧
      `platform-android/webview.rs`（`sys-webview` feature 门控，门面 `webview` 已转发 android、
      example android 已开启）；manifest 补 INTERNET。
      待办 = aarch64-linux-android 编译验证 + 桌面回归 + 真机安装验收（同窗导航与事件回投）

---

## M8 · Scene3D 3D 渲染能力完善（P2，进行中）

> 触发来源：用户诉求（2026-10）。第一/二档交付与实机补修记录已归档 →
> [RoadmapFinished · M8 已交付部分](RoadmapFinished.md#m8--scene3d-已交付部分第一二档--实机补修里程碑仍在进行)。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

**未完成**

- [ ] G2 可选 MSAA（`msaa: 1|4`；基础设施已在 OffscreenTargets，GL 后端 resolve 兼容性需真机矩阵）
- [ ] G4 分数缩放实机回归验收（scale 折算链路已随池化 key 保留）
- [ ] E3 glTF 骨架动画——**明确不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

**建议交付序**：~~C4~~（已交付 → RoadmapFinished M8 第三档）→ ~~C3~~（已交付 → RoadmapFinished M8 第四档）→ ~~D3~~（已交付 → RoadmapFinished M8 第五档）→ ~~B3~~（已交付 → RoadmapFinished M8 第六档）→ ~~F4~~（已交付 → RoadmapFinished M8 第七档）→ ~~E1~~（已交付 → RoadmapFinished M8 第八档）→ ~~F2~~（已交付 → RoadmapFinished M8 第九档）→ ~~F5~~（已交付 → RoadmapFinished M8 第十档）→ 其余按需。

**验收**：各子项以行为可见 + 单测/headless 回读 + 三配置 check 全绿为准；全部完成或明确不做后关闭里程碑
（关闭时本章整节移入 RoadmapFinished，此处留指针）。

---

## M12 · Web 字体外置与呈现层的遗留成本（P2）

> 触发来源：Web 性能优化交付后的遗留清单（用户要求登记，2026-10）。该轮已落三项优化
> （`Render::present_rgba` 零拷贝取帧、`ClipMaskCache.filled` 区域清理、字体外置使 wasm
> 27,353.6KB → 8,310,025B），但方案本身带出三项新增代价（W1–W3），另有两处受库/API 约束、
> 本轮无法就地解决的残留开销（W4–W5）。均为**非阻塞**项：现有产物功能正确、只是内存与首屏传输吃亏。
>
> **排期前置**：W1/W2/W5 的收益与优先级须以浏览器 DevTools Performance + Memory 基线为准
> （该轮只做到四目标 check 全绿与产物核对，无任何运行时数据）。
>
> **基线现状（2026-10-21 探针取证）**：探针已入库 = `scripts/web-probe/serve.js` + `probe.html`
> （COOP/COEP 开 `measureUserAgentSpecificMemory`、`--compress` 切 brotli 对照；结果走
> `console` 的 `PROBE|` 行与标签页标题）。跑法见 ReadMe §10.2。**已实测成立**：① 画布
> `3072x1666 @dpr2` = 5.1Mpx → 整幅 RGBA 一份 **20.5MB**（present 与 ImageData 的成本基准面）；
> ② 内存驻留：预取后 JS 堆 `19.8MB`（就是那份字体 `Uint8Array`），首帧后 `wasm 线性内存 4.3 → 59.3MB`、
> JS 堆 78–130MB（W1 量级成立）；③ 传输：`msyh.ttc` brotli q5 = **57.5%**、q9 = **53.3%**、
> gzip9 = 63.2%；wasm 7.93MB → br q5 **41.5%** → 首屏总传输 26.7MB → **14.1MB**（W2 收益下限已坐实）；
> ④ 本地回环冷启动：字体 fetch 19.7MB/274ms、与 wasm 8.31MB 下载并行，`init()` 152ms。
> **尚缺**：逐帧节奏与长任务分布——本机自动化浏览器页面始终 `visibilityState=hidden`（rAF 实质冻结，
> 8s 仅 2 帧，只有截图能顶出帧），帧类数据不可信。现有少量真实帧样本（同尺寸下帧内主线程耗时
> `p50 4.7–10.1ms / p95 14.6–19.3ms`）提示**单帧已超 60fps 预算**，但该数字含事件+渲染+present，
> 且无法区分空闲帧——故 W1/W5 排序仍需一次**可见前台浏览器**跑（用户侧执行探针页即可）。

- [ ] W1 字体字节多份驻留（外置方案的净增内存代价）：**根因** = `platform-web/src/web_asset.rs`
      的 `PrefetchAssetProvider::load` 每次命中预取表都 `Uint8Array::to_vec()`（拷 18.8MB），而宿主侧
      `window.__hyguiAssets` 那份**无释放通道、永久驻留**；fontdb 经 `load_font_data(Vec<u8>)` 又自持一份，
      且每新建一个窗口就多一个 `TinySkiaRender::new()` → 多一套 `FontSystem` + 多一次读取。
      稳态 = JS 1 份 + fontdb N 份（N=窗口数）；JS 那份可消，fontdb 那份因其 API 要求 owned 字节而难以归零。
      **已实测**：预取完成后 JS 堆 +19.8MB（即字体本体），wasm 线性内存从 init 后的 4.3MB 涨到
      59.3MB（含 5.1Mpx 的 20.5MB pixmap + 字体拷入份），两者相加就是单窗口稳态开销。
      **方案** = ① 取完即释放：宿主补 `window.hyguiReleaseAsset(path)`（`delete` 掉表项），Rust 侧加一次性
      memo（`OnceLock<Vec<u8>>`）供后续渲染器共享，避免二次取数落空；② 更省则 `hyguiGetAsset` 返回后
      由 Rust 立即通知释放（与 ① 同构，只是时机不同）；③ 多窗口共享同一 `FontSystem`（改渲染层构造，
      风险面大，先不纳入）。
      验收 = 浏览器 Memory 面板可见字体 ArrayBuffer 在 init 后被回收；双窗口场景 Rust 侧字体拷贝次数=1
      （临时计数日志或单测断言）；三配置 check 全绿
- [ ] W2 字体明文分发且阻塞 `init()`：**根因** = `stage_web_fonts` 原样 `fs::copy`（`assets/fonts/msyh.ttc`
      19,704,352B 未压缩），宿主页虽与 wasm 下载**并行**发起 fetch，但必须 `await` 完才 `init()`，
      首屏时间取决于「最慢那份」。**实测压缩收益**（本机 brotli/gzip 直接压产物）：
      `msyh.ttc` 18.79MB → br q5 10.81MB（57.5%）/ br q9 10.02MB（53.3%）/ gzip9 11.87MB（63.2%）；
      `wasm` 7.93MB → br q5 3.29MB（41.5%）——即仅开服务器压缩，首屏传输 26.7MB → 14.1MB。
      **方案** = ① 文档化传输层压缩：服务器开 gzip/brotli 即可（上面的实测就是依据），浏览器透明解压、
      `index.html` 与 Rust 侧**均无需改动**，补进 ReadMe §10.2；
      ② 可选离线子集化，但**格式受限**：fontdb/ttf-parser 不认 woff2，外置只能是 `.ttf/.otf/.ttc`，
      且子集须覆盖中文 + Emoji/拉丁回退所需字形，缺字风险由示例页全量目视把关；③ 「字体未就绪先用
      后备」需把 shaping 改异步或留兜底，改动面过大，**明确本期不做**、只登记。
      验收 = `curl -H 'Accept-Encoding: br'` 对比传输体积；ReadMe §10.2 有压缩与格式约束一节；
      若做子集，示例页中文/Emoji/箭头不缺字
- [ ] W3 空清单缺字体的报错点离根因太远：**根因** = `assets/` 无字体时 `stage_web_fonts` 写 `[]`，
      宿主页「预取 0 项」照常 `init()` → `load_msyh_font` 全部候选 miss → 空 fontdb → 文本 shaping 处
      `expect("no default font found")` panic（与 cosmic-text 按 `Style` 硬过滤字面同一族坑），
      报错落在渲染层、排查者看不到「清单里没字体」这一真实原因。桌面/Android 不受影响。
      **方案** = wasm 入口做一次显式预检：取不到字体即在 `console::error` 打印**含清单内容与候选路径**
      的诊断（先于 panic），宿主页 `list.length === 0` 时给可见告警；不改「字体缺失必须失败」这一语义
      （空 fontdb 下任何文字都画不出，静默降级只会更糟）。
      验收 = 删掉 `assets/fonts/` 后起页面，**首条** DOM 报错即指出字体资源缺失及缺失路径，而非 cosmic-text panic 栈
- [ ] W4 `Render::present_rgba` 默认实现的全幅分配：**根因** = 目前仅 tiny-skia 覆写了该方法；trait 默认实现
      每次调用 `vec![0u8; w*h*4]`（1080p 约 8MB）再走 `render_to_buffer_rgba` 整幅拷贝。桌面 GPU 走
      `render_to_rgba` 不受影响，但**任何新增 `Render` 实现都会静默吃到这笔开销**（无提示、无断言）。
      **方案** = 采最小侵入：保留默认实现（兼容第三方渲染器），加一次性 `tracing::warn!`
      「未覆写 present_rgba：Web 呈现路径存在一次全幅分配+拷贝」；不在 trait 里挂内部状态（会破对象安全）。
      验收 = 三配置 check 全绿 + 桌面软渲/GPU 两条路径回归无变化；告警只在未覆写的实现上出现一次
- [ ] W5 clip 遮罩的剩余成本：**根因** = 本轮只消掉「切换 clip 时全屏 memset」（`Mask` 只有 `clear()`、
      无 `clear_rect`，故改按 `ClipMaskCache.filled` 逐行 `fill(0)`）；但 `fill_path` 的**整幅遮罩重新光栅化**
      成本仍在，且遮罩必须与 pixmap 同尺寸（tiny-skia 硬约束，做不了局部小遮罩）、缓存**只有单槽**——
      页内 ScrollView / Table / Tab 多个不同视口交替裁剪时仍被打穿，每次打穿付一次全屏 fill。
      **方案** = ① 按 clip rect 做 2–3 槽 LRU 替掉单槽（多视口交替即命中）；② 先插桩确认命中率再决定槽数；
      ③ 无裁剪窗口的常见情形走免遮罩直绘分支。
      验收 = 多视口示例页（表格 + 滚动列表 + 标签页）的 Performance profile 中遮罩相关耗时可量化下降；
      补纯函数级单测钉住「区域清理不残留旧遮罩」（防增量残影回归）

**建议交付序**：先拿浏览器 Performance + Memory 基线（无数据则 W1/W2/W5 无法排序）→
W3（纯诊断、成本最低且直击部署踩坑）→ W1（内存）→ W5（耗时，依赖插桩）→ W2（压缩为主、改动近零）→
W4（防御性告警，顺手）。

**验收总则**：沿用项目惯例——三配置 check 全绿 + 单测/headless 可验项走单测；
耗时与内存类收益须给出前后 DevTools 数据对比（不得只以「代码上应该更快」结案）；
涉及产物布局/宿主页契约的改动同步 ReadMe §10.2 与 `huiyu-gui-build/assets/web-template/index.html`。

---

## M14 · 麦克风直播能力与网络详情（P1）

> 触发来源：用户诉求（2026-10）「microphone / network 还有啥建议；network 改网卡 IP、网关这类 API；
> 音视频直播时开关麦克风」。本轮已就两个组件的**现状与缺口**给出结论（源码 + 文档 + 示例页 + 四端后端
> 全部核对），本里程碑只登记**结论与落地顺序**，未写任何实现代码。
>
> **两条前置结论（后续所有子项都以它们为前提）**
> 1. **网卡改 IP / 网关不进 `Network` 门面**：需管理员/root、iOS 无公开 API、Android 10+ 对非系统应用
>    封死静态 IP、Web 不可能，且与 `documents/network.md`「只做看、不做管」的既有定位冲突；
>    替代物是**只读网络详情**（网关/DNS/DHCP/MTU/MAC）+ 快照缓存，见 C 组。
> 2. **直播开关麦克风不能用 `open`/`close` 表达**：close 会释放设备，重开要重新授权/重新协商格式，
>    中间有 200~700ms 空档且会反复触发系统「麦克风使用中」提示。改用**软静音**，见 A1。
>
> **改动面判断**：A 组（软静音 / 推送 sink / 时间戳）全部落在 `publish_pcm` 这一个**四端唯一汇聚点**，
> 平台后端零改动；B1 里的 Web constraint 参数化是唯一必须先动平台后端的项。

**A 采集面补齐（P0，纯 core，四端零平台代码）**

- [ ] A1 软静音与软件增益：新增 `set_muted(id, bool)` / `is_muted(id)` / `set_gain_db(id, f32)`，在
      `core/src/component/widget/microphone.rs` 的 `publish_pcm` 内单点生效（原生 cpal 线程与 Web
      ScriptProcessor 都经此入共享态，故一处实现四端全生效）。三条语义必须先钉死：
      ① `level` / `peak` 仍反映**原始**电平（静音时电平表照常跳动，用户才知道设备没坏），另给
      `level_out` 表示实际送出的电平；② 静音段录音**写 0 而不是跳过**，`recorded_frames` 照常累加
      （保证 WAV 时长与音画对齐）；③ 文档写清 `muted` 与 `close` 的区别——要「系统指示灯灭」才用 close，
      代价是重新授权与重新协商。
      验收 = 单测钉住「muted 时 sink 收到全 0、`seq` 连续、`recorded_frames` 与未静音一致」；
      示例页加静音按钮，静音时电平仍动、录音文件时长不变；三配置 check 全绿
- [ ] A2 推送式 PCM sink：新增 `set_sink(id, Option<Arc<dyn Fn(&MicrophoneChunk) + Send + Sync>>)` +
      `dropped_chunks(id)`。**根因** = 现 `publish_pcm` 每次 `s.chunk = Some(..)` 覆盖最新块，而示例页是
      30fps 里每 3 帧读一次（约 100ms），cpal 一块约 10~21ms → 100ms 只读到 5 块中的 1 块；预览语义下
      「最新覆盖」是对的，但直播是块流语义，不能覆盖。**契约（四条，缺一条就会被误用）**：
      ① 回调在采集线程执行，不得阻塞（>5ms 即爆音）；② 回调内不得再调任何 `Microphone::*`
      （`publish_pcm` 此刻可能已持注册表/共享锁，直接自死锁）；③ 消费慢时丢最旧并计入 `dropped_chunks`，
      绝不无限堆积；④ sink 必须在**释放 shared 锁之后**调用，不得在锁内跑用户代码。
      实现建议 = 无界通道 + 独立分发线程；顺带把采集回调里每块 `buf.clone()` 的分配改为
      `Arc<[i16]>` 或缓冲池。
      验收 = 接 sink 后收到的块数与 cpal 回调次数一致（不丢块）；高负载消费下 `dropped_chunks` 单调递增
      且采集不被拖慢；Web 端同样生效
- [ ] A3 采集时间戳：`MicrophoneChunk` 增 `timestamp_us: u64`，`CameraFrame` 同增。约定以**实例 open
      时刻为 t0 的单调时钟**（不用 Unix 时间：Web/Android 的系统时钟可被改）；cpal 取
      `InputCallbackInfo.timestamp()`，Web 取 `AudioContext.currentTime`。跨设备对齐需应用侧自行对齐两个
      t0，文档写明。
      验收 = 时间戳单调不减且与 `seq` 同步递增；12s 采集的斜率误差 <1%（日志/单测断言）

**B 参数化与设备切换（P1）**

- [ ] B1 `open_with(id, &MicrophoneOptions)`：字段 `index` / `sample_rate` / `channels` /
      `echo_cancel` / `noise_suppress` / `auto_gain` / `buffer_frames`；旧 `open(id, index, rate)` 保留并
      内部转调，示例与文档零改动。两个真生效点：`pick_config` 现在只做「优先单声道 + 期望采样率，
      退化到默认」，`channels` 要改这里；三个 constraint 目前被
      `platform-web/src/web_microphone.rs` 的 `get_user_audio` **硬关**，要改成参数（唯一必须先动平台后端的项）。
      文档须标注：**AEC/NS/AGC 仅 Web 生效**；桌面无等价物（cpal 不提供，webrtc-audio-processing 是 C++，
      违反纯 Rust 铁律）→ 桌面只有软增益 + 可选噪声门，AEC 明确不做。
      验收 = Web 端开启后 `getSettings()` 回读为 true；桌面端三开关为 no-op 且不报错；示例页标注生效平台
- [ ] B2 `switch_device(id, index) -> bool`：保留 id 与 muted/gain 设置，内部 close+open 后按现有
      `report_opened` / `report_error` 契约回报。注意现 `open` 对无效 index **不返回 false**（稍后经
      `error` 回报），切设备语义需要先校验并立即返回 false + 可读 error。Web 需等一次授权完成后
      `deviceId` 才稳定。
      验收 = 切换后 `sample_rate` / `channels` 反映新设备、muted/gain 保持；无效 index 返回 false 且 error 可读
- [ ] B3 权限预查询 `microphone_permission() -> PermissionState { Unknown, Prompt, Granted, Denied }`：
      Web 走 Permissions API、Android 走既有 `PermissionOps`（`checkSelfPermission`）、桌面/iOS 返回
      `Granted`（无运行期权限概念）。
      验收 = Web 拒绝后返回 `Denied`；示例页据此显示「去授权」而不是点了才失败

**C 网络只读详情与快照（P1）**

- [ ] C1 接口详情扩展：`NetworkInterfaceInfo` 增 `gateway: Option<IpAddr>` / `dns: Vec<IpAddr>` /
      `is_dhcp: Option<bool>` / `mtu: Option<u32>` / `hw_addr: Option<String>`（顺带补掉模块文档里
      「不含 MAC 地址」这条已知取舍）。数据源：Windows 一次 `GetAdaptersAddresses`（`FirstGatewayAddress` /
      `FirstDnsServerAddress` / `Mtu` / `PhysicalAddress`，需给 workspace 的 `windows` 0.62 加
      `Win32_NetworkManagement_IpHelper` feature，与 wry 同主版本不产生重复编译）；Linux
      `/proc/net/route` + `/sys/class/net/*/address`；macOS `AF_LINK` + sysctl；Android 经 JNI
      `LinkProperties`（可选，取不到留 `None`）；Web 恒空。
      验收 = Windows 真机上网关/DNS/掩码与本机 `ipconfig` 一致；取不到时字段为 `None` 而非 0/空串；三端 check 全绿
- [ ] C2 `snapshot()` 与 TTL 缓存：一次性返回 interfaces + online + connection_type + metered，
      `is_online()` / `connection_type()` 改走缓存。**根因** = 现两个派生 API 各自完整枚举一次系统接口表，
      直播里逐帧查会疯狂打系统调用（`documents/network.md` 已提示「同一帧要多个结论请自行基于
      `list_interfaces()` 算」，本项把这个提示变成 API 保证）。
      验收 = 同一帧内连续调用 N 次只发生 1 次系统枚举（计数断言）；`refresh()` 后立即反映变化
- [ ] C3 `is_metered()` / `save_data()`：供直播前提示「当前是移动网络/省流量模式，是否继续」。
      Android `isActiveNetworkMetered`、iOS `isExpensive`、Web `connection.saveData`、Windows NLM（COM，
      成本高，可先返回 `None`）。返回 `Option<bool>` 而非 `bool`——取不到与「不计费」必须区分。
      验收 = Web/Android 实测；不支持时返回 `None`

**D 诊断与变化通知（P2）**

- [ ] D1 `tcp_ping(host, port, timeout)` / `dns_lookup(host)`：纯 Rust `TcpStream::connect_timeout`
      （沿用 `hls_http` 那套写法）+ `ToSocketAddrs` 计时，返回耗时统计。**必须在后台线程跑并回投**，
      不得在 UI 消息循环里同步等待。
      验收 = 断网时 3s 内返回错误而非挂起；回环 <5ms；耗时与 `curl` 同量级
- [ ] D2 网络变化通知 `set_change_listener(Option<Arc<dyn Fn(NetworkEvent) + Send + Sync>>)`：Web 先做
      （`online`/`offline` + `connection.change`），桌面 `NotifyIpInterfaceChange`（windows-rs）后续。
      重复 set 以最后一次为准。
      验收 = Web 端关 Wi-Fi / 拔网线后回调 2s 内触发
- [ ] D3 PCM 格式工具：i16→f32、下混、重采样（编码器普遍要 48kHz 单声道 f32）。纯 Rust 手写或选
      `rubato`。
      验收 = 纯函数单测（长度/边界/静音保持）；48k→44.1k→48k 往返 RMS 误差在阈值内

**E 登记不做（写清理由，避免反复讨论）**

- [ ] E1 网卡改 IP / 网关 / DNS：**明确不做（不进 `Network` 门面）**。理由见章首前置结论；若将来确有
      需求，另立 `NetworkConfigOps` 能力槽，走系统工具（Windows `netsh`、Linux `nmcli`、macOS
      `networksetup`）+ 管理员预检 + 记录旧配置 + 干跑 diff + 应用后探活网关 + 失败自动回滚 + 全程后台线程，
      四端支持矩阵照实写（iOS/Web 恒不可用）
- [ ] E2 Wi-Fi 扫描 / SSID / 信号强度：**明确不做**（iOS 需 NEHotspotHelper 审批、Web 无、
      Android 要位置权限且 9.0+ 受限）
- [ ] E3 流量统计：**明确不做**（四端口径差异过大，且需常驻采样）
- [ ] E4 桌面 AEC：**明确不做**（无纯 Rust 实现；只在 Web 端按 B1 开启）
- [ ] E5 视频编码 / 推流协议：**框架不做**。H.264 纯 Rust 编码器无成熟实现（`rusty_h264` 只解不编）；
      AV1 有 `rav1e` 但 RTMP 不适用；要推 H.264 只能走平台硬编（Android MediaCodec / iOS VideoToolbox /
      Web MediaRecorder），那是另一个 `PlatformEncoderOps` 能力槽的量级。音频侧反而可行
      （`rusty_aac` 已在依赖内且带 AAC-LC 编码，正是 RTMP/FLV 的标准音频编码），但**框架只做采集面**，
      编码与封装留应用层。

**直播链路边界（须回写 `documents/microphone.md`）**

- 框架提供：`Camera` 的 RGBA 帧 + `Microphone` 的 PCM 块 + A3 的单调时间戳 + A2 的推送 sink；
- 框架不提供：编码器、封装格式、RTMP / RTMPS / WebRTC / SRT 协议栈；
- 文档要写清「为什么不做」：卡点在视频编码器而非采集，避免用户以为补完 A 组就能直接推流；
- 另补两节既有缺口说明：`AudioHost` 只能选默认输出设备（监听/回放受限）；iOS `AVAudioSession` 在
  PlayAndRecord / Playback 间切换、Android audio focus + `MODE_IN_COMMUNICATION` 属壳侧职责。

**建议交付序**：A1 → A2 → A3（P0 三项同批交付，纯 core、四端零平台代码、可一次回归）→
B1（Web constraint 参数化，唯一平台后端改动）→ C1 → C2 → C3（网络详情 + 快照 + 计费）→
B2 → B3 → D1 → D2 → D3。E 组只登记、不排期。

**验收总则**：沿用项目惯例——三配置 check 全绿 + 纯函数/契约项走单测；示例页（`ac/microphone.ui`、
`ac/network.ui` 与 `view/microphone.rs`、`view/network.rs`）新增卡位并**标注生效平台**；
文档回写 `documents/microphone.md` / `documents/network.md`（含「已知取舍」与上述边界），
Windows 专属数据源（C1）须在真机与本机 `ipconfig` 对账。

---

## M13 · USB 设备接入（仅方案，P2）

> 触发来源：用户诉求（2026-10）「增加类似 camera 的麦克风 / 网卡 / USB 组件，USB 先给方案计划，不落地」。
> **本轮只交付本方案，不写任何实现代码**；同批的麦克风与网卡已落地（见 `documents/microphone.md`、
> `documents/network.md`），USB 定位与它们同构：**非 DSL 组件**（无 widget 实例、不参与布局与绘制），
> `Usb` 静态门面 + `platform::UsbOps` 能力槽（桌面内建、Web/Android 注入），按 `id` 管理句柄，
> **open 异步受理 → 平台侧 report_opened / report_error → close 只置停止标志、绝不 join**。

**现状与硬约束**

- 项目铁律「纯 Rust、原生端严禁 C/FFI」直接排除 `rusb`（libusb C 绑定）与分发 libusb 动态库；
  桌面侧应选纯 Rust 的 `nusb`（Linux usbfs/udev、macOS IOKit、Windows WinUSB，全 Rust、无 C 依赖）。
- 四端能力差距是**平台政策**而非实现难度：iOS 无通用 USB 主机 API（仅 MFi / ExternalAccessory 特定设备）；
  Web 的 WebUSB 只能由**用户手势**选设备（无法静默枚举全表）；Android 必须走 `UsbManager`（JNI）+ 授权 Intent。
- 故 v1 范围锁定为「**枚举 + 描述符 + 批量/中断传输**」，明确**不含**：驱动安装、内核 HID 独占、
  CDC-ACM 之上的串口协议解析、固件升级与热插拔自动重连策略。

**分档方案（建议交付序 U1 → U2 → U3 → U4；U5 只登记）**

- [ ] U1 门面与能力槽骨架（零平台代码，先立契约）：`UsbDeviceInfo`（vid/pid/序列号/厂商/产品/总线地址/设备类）、
      `list_devices()`、`is_supported()`、`open(id)` / `close(id)`、批量端点读写、`hotplug` 事件回调；
      状态与错误读取沿用 `error(id)` + `is_open(id)`。
      验收 = 三目标 check 全绿；无后端时 `open` 返回 `false` 且 `error` 给出原因；`Usb` 不出现在 `create_widget`
- [ ] U2 桌面后端（`nusb`）：枚举 + 热插拔监听 + bulk/interrupt 端点读写。平台前置需写入文档：
      Windows 目标设备须绑定 WinUSB（Zadig 或设备侧 MS OS 描述符），Linux 需 udev 规则放行非 root，
      macOS 沙箱需 `com.apple.security.device.usb` 授权。
      验收 = 在自定义 HID / CDC / U 盘上跑通「枚举 → 打开 → 读一帧 → 关闭」；未绑定 WinUSB 的设备给出可读错误而非 panic
- [ ] U3 Web 后端（WebUSB）：`navigator.usb.requestDevice()` 必须用户手势触发 → 只能「用户选哪台才有哪台」，
      与桌面「列出全部」语义不同，须在示例页与文档显式标注；`getDevices()` 仅返回此前已授权设备；
      要求安全上下文（HTTPS / localhost）。
      验收 = Chrome/Edge 上可选中设备并读到描述符；Firefox/Safari 上 `is_supported()` 为 false
- [ ] U4 Android 后端（JNI）：`UsbManager` 枚举 + `ACTION_USB_PERMISSION` 授权广播 + `openDevice` →
      `ParcelFileDescriptor` 传输（壳 Activity 静态桥形式，与相机/RECORD_AUDIO 权限桥同一模式）；
      manifest 补 `android.hardware.usb.host`（required=false）与 device_filter。
      验收 = OTG 真机上枚举到设备、授权后能读一帧；未接设备时页面给出空态而非报错
- [ ] U5 iOS：**明确不做**（无通用 USB 主机访问；MFi / ExternalAccessory 需苹果认证的特定硬件与协议），
      仅在文档登记「iOS 上 `is_supported()` 恒 `false`」，避免示例页误导

**与既有组件的差异（实施前必须对齐）**

- Camera / Microphone 是「持续采流」，USB 是「命令 + 请求/响应」：v1 **不设固定采集线程**，读写由调用方在回调里发起；
  若出现长时收包需求，再引入可选的接收线程（沿用 Report / publish 模式）。
- WebUSB 的「手势选设备」无法用 `list_devices()` 抽象：v1 直接暴露 `usb_request_device()` 语义；
  `list_devices()` 在 Web 上只返回**已授权**设备。

**验收总则**：各档以「目标平台真实设备上跑通枚举 + 一次批量传输」为硬验收，check 全绿只是前置；
文档需单列《USB 平台差异与用户授权》一节（Web 手势选设备、Windows WinUSB 绑定、Linux udev、
Android 授权 Intent、iOS 不支持）。

---

## M9 · DSL 可视化设计器（WYSIWYG .ui 编辑器）（P2）

> 触发来源：用户诉求（2026-10），由原 M5「`.ui` 可视化设计器」单项升格为大项。
> 目标：桌面设计器应用，对 `.ui` 文件**开得了、看得见、改得动、存得回**——所见即所得生成/维护
> QML 风格 DSL，产物保持人写风格、可直接进工程编译。两条核心约束贯穿全部子项：
> ① **往返无损**：打开→保存不劣化文件（注释、属性顺序、格式风格保留），设计器不产生"机器味"文件；
> ② **元数据驱动**：工具箱与属性面板从组件体系自身派生，组件/属性/事件扩充时设计器**零手工同步**
> （一致性由测试钉住，与本项目「文档基于源码核实」同一哲学）。

**A 反解与元数据基座（一切的前提）**

- [ ] A1 `.ui` 无损 AST：现 tokenizer/parser（`huiyu-gui-ui/src/tree/`）只产出丢弃位置的求值树，
      需补**源码区间（行列）、注释附着、属性原始顺序**三类保真信息；Include 展开发生在其后
      （设计器编辑未展开原文，展开树仅用于预览）。
      验收 = `parse → serialize` 对 `assets/ac/*.ui` 全集字节级 diff-free 回归测试
- [ ] A2 组件元数据注册表（catalog）：逐 tag 登记——可构造性、可容纳子标签集、属性表
      （名称/值类型/枚举域/默认值/单位）、事件表（`@event`）、绑定约定（`{{field}}`/`$field`）。
      权威源 = `create_widget` 工厂臂 + `EventType::from_str`；登记方式=Rust 侧声明宏集中声明 +
      **一致性单测**（catalog 属性与工厂臂 attr_keys 逐项比对，防漂移）。
      验收 = 50+ DSL 组件全量登记、一致性测试进常驻门禁
- [ ] A3 示例模板索引：`assets/ac/*.ui` 整理为可按组件/场景检索的片段库（页内节级切分 + 标签登记），
      供设计器「插入现成示例」；验收 = 每组件至少一个可直插片段

**B 编辑器核心**

- [ ] B1 画布实时预览：设计器**用本框架渲染被编辑的 `.ui`**（自举 dogfooding，预览即运行时），
      点击命中反查 AST 节点（复用 registry 命中链）、选中框高亮、悬停显示 tag+id
- [ ] B2 组件树面板：Tree 组件展示层级，与画布选中双向联动；拖拽重排且实时校验 A2 容器规则
      （非法落点拒绝并提示）
- [ ] B3 属性面板：按 A2 元数据自动生成表单——字符串/数值(带单位)/颜色(拾色器)/枚举(下拉)/布尔分组渲染，
      `@event` 绑定从视图模型 `#[callback]` 清单下拉选择；编辑实时写回 AST 并刷新画布
- [ ] B4 编辑操作与撤销：插入/删除/复制/粘贴组件，全部操作走**命令模式**作用于 AST，
      统一 undo/redo 栈；验收 = 任意操作序列撤销到任意中间态且往返无损不破
- [ ] B5 布局直接操纵：画布内拖动位置与调整尺寸（Box/绝对布局），`match_parent`/`wrap_content`/
      百分比/`weight` 的可视化切换指示，对齐参考线与间距提示；布局容器（HLayout/VLayout/Grid）
      以预览态呈现子件排布而非真实坐标堆叠

**C 代码生成与往返**

- [ ] C1 `.ui` 序列化器：AST→文本，保留原文件缩进/空行/注释位置，新增节点按项目统一风格落盘；
      验收 = 打开→保存→再打开字节级 diff-free（与 A1 同一测试基线扩展）
- [ ] C2 ViewModel 骨架生成：从 `.ui` 的 `{{field}}`/`$field`/`@event` 反推并生成/更新
      `#[view("x.ui")]` 结构体字段与回调桩（缺失的 `#[callback]` 方法补 `todo!` 骨架），
      与既有模型字段冲突时只提示不覆盖
- [ ] C3 实时预览运行模式：编辑即重解析重绘预览窗（同进程路径先行），支持交互态试穿
      （hover/点击/事件回调断点提示）；跨进程 `cargo` 重烤全链路为后续增强

**D 工程化接入**

- [ ] D1 设计器载体：新 workspace 成员 `huiyu-gui-designer`（仅桌面 feature，复用
      core + platform-desktop + `gpu`），`app_main!` 入口；不进门面发布 feature 矩阵
- [ ] D2 工程视图：assets 目录多文件浏览、`Include` 引用图（被引片段跳转与"正被 N 处引用"提示，
      防止误改公共片段）
- [ ] D3 最小闭环验收（**里程碑底线**）：在 ≥2 个真实页面（建议 `button.ui` + `form.ui`）走通
      「打开→选中→改属性→挪位置→保存→重开 diff-free→示例工程重烤运行看到变化」全流程

**E 边界与后续（只登记不展开）**

- 主题 `Theme {}` 块编辑、动画时间轴（PropertyAnimation 曲线）、Scene3D 视口内 3D 编辑、
  设计器 Web 版、多窗口/多页工程向导——均标注后续，待 D3 闭环后另立批次评估。

**建议交付序**：A1 → A2 → B1 → B3 → C1 → B2 → B4 → B5 → C2 → C3 → D1–D3（A1/A2 是一切的地基；
B1 提前到 C1 之前是为了用「预览正确性」反向校验 A 组）。

**验收**：A 组以 diff-free 往返与一致性单测为准（无头可验）；B/C 组以设计器实机操作可用性为准
（交用户确认）；D3 全流程通过即里程碑最低验收线。E 组不计入本期验收。

---

## 已关闭里程碑（指针）

> 以下里程碑整体交付完毕，完整记录归档于 [RoadmapFinished.md](RoadmapFinished.md)。

- **M11 · Tab 组件增强（P1）** → [归档](RoadmapFinished.md#m11--tab-组件增强p1已关闭)：T1 标签项自定义模板
  + T2/T3 `tab-position` 四方位 + T4 `TabTemplate`/`type`/data 驱动动态页 + T5 关闭按钮 × 缺陷修复，全部交付。
- **M10 · 路径与滑动交互组件（P2）** → [归档](RoadmapFinished.md#m10--路径与滑动交互组件p2已关闭)：
  PathAnimation / PathLayout / SwipeLayout / BehaviorAnimation 四组件 + `path_geom.rs` 共用基座全部交付。
- **M7 · Html/WebView 组件完善（P2）** → [归档](RoadmapFinished.md#m7--htmlwebview-组件完善p2已关闭)：
  #1–#12/#14 完成（仅 #13 Android 真嵌转入 M6）。
- **M5 · 生态（P3）** → [归档](RoadmapFinished.md#m5--生态p3已关闭)：文档站点化 + Chart 三轮扩充完成
  （设计器升格为 M9；图表扩充转常设入口）。

---

## 维护规则

1. **完成项/已关闭里程碑移入 [RoadmapFinished.md](RoadmapFinished.md)** 并附一行依据，本文件对应位置
   只留指针；实现细节回写各组件文档（`huiyu-gui/documents/`）；
2. 新增条目须注明触发来源（用户诉求/性能数据/平台政策）；
3. 优先级可因需求调整，但调整时在本文件留一行原因；
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7/M10/M11），便于溯源不断链；
   进行中里程碑的已完成部分同样归档（如 M8 已交付档），本文件只留未完成项。
