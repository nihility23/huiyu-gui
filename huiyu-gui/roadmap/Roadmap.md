# Huiyu GUI Roadmap

> 本文件是**进行中**路线图的唯一维护处；[ReadMe §11](../../ReadMe.md#11-roadmap) 仅留摘要链接。
> 已完成基线与已关闭里程碑全部归档于 **[RoadmapFinished.md](RoadmapFinished.md)**（本文件对应位置只留指针）。
> 原则：条目必须可验收（勾完即事实），不写无排期依据的空想项；状态变化随开发同步更新。

已完成基线（桌面/Web/Android/iOS 管线、50+ 组件库、主题/绑定/快捷键/增量渲染、
`app_main!` 统一入口、触摸接通、能力补齐、文档站点、Chart 19 种、Html #1–#12/#14、
wgpu 3D 两档）→ [RoadmapFinished · 已完成基线](RoadmapFinished.md#已完成基线2026-10)

> **剩余里程碑按轻重缓急排序**（原 P1 的 M11、M14 与 P2 的 M10、M13 已交付关闭，见下方「已关闭里程碑」）：
> **M6 平台交付缺口**（Android 真嵌代码已交付、仅剩编译/真机验收；iOS 真机是平台硬缺口）
> → **M8 Scene3D 收尾**（G2/G4 代码已交付，仅剩实机验收即可关闭里程碑）
> → **M12 Web 呈现层遗留成本**（非阻塞内存/传输开销，其中 W3 诊断近零成本可先行）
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
      **2026-10-24 修复（白屏根因）**：`with_bridge` 误把 `activity_class`（= `HuiyuActivity` 运行期类）当
      调用目标，而 `upsert` / `setBounds` / `evaluate` 等静态桥方法全部声明在 `HuiyuWebview` 上 →
      每次调用 `NoSuchMethodError`、被 `with_bridge` 吞成一条 warn，WebView 从未创建（现象 = Html
      区域只剩占位底色，观感即白屏）。改为经 Activity 的 `ClassLoader.loadClass` 取桥类：native
      线程 `FindClass` 只认 boot classloader，字符串类名同样取不到应用类，二者都不能用。
      待办 = 桌面回归 + 真机安装验收（同窗导航与事件回投）；aarch64-linux-android 编译已验证（2026-10-24）

---

## M8 · Scene3D 3D 渲染能力完善（P2，进行中）

> 触发来源：用户诉求（2026-10）。第一至十一档交付与实机补修记录已归档 →
> [RoadmapFinished · M8 已交付部分](RoadmapFinished.md#m8--scene3d-已交付部分第一至十一档--实机补修里程碑仍在进行)。
> 架构不变量（收集器时序、离屏 key、单 swapchain pass、缓存四态决策）见
> `documents/scene3d.md`「渲染管线内部」节，改动前必读。

**未完成**

- [~] G2 可选 MSAA：**代码已交付**（`msaa: 1|4`、4x 管线/resolve/能力降级/quad 池 key 含采样数，
      细节见归档第十一档）。剩余 = GL 后端真机矩阵——`msaa: 4` 的 resolve 表现；异常时用
      `HYGUI_DISABLE_MSAA=1` 验证降级路径后登记后端差异。
      验收 = `msaa: 4` 视口边缘抗锯齿可见（与 1x 并排可辨）、默认 1 逐位零回归、三配置 check 全绿
- [~] G4 分数缩放：**折算已单源化并 headless 验收**（`physical_size`/`visible_scissor`，含既有越界
      bug 修正，细节见归档第十一档）。剩余 = 实机回归——Windows 125%/150% 与 Android/iOS 高分屏下
      3D 视口与周边 2D 像素对齐、无错位/无越界裁剪
- [ ] E3 glTF 骨架动画——**明确不做**（蒙皮/骨骼/动画夹整套体系超出本里程碑范围）

**建议交付序**：~~C4~~（已交付 → RoadmapFinished M8 第三档）→ ~~C3~~（已交付 → RoadmapFinished M8 第四档）→ ~~D3~~（已交付 → RoadmapFinished M8 第五档）→ ~~B3~~（已交付 → RoadmapFinished M8 第六档）→ ~~F4~~（已交付 → RoadmapFinished M8 第七档）→ ~~E1~~（已交付 → RoadmapFinished M8 第八档）→ ~~F2~~（已交付 → RoadmapFinished M8 第九档）→ ~~F5~~（已交付 → RoadmapFinished M8 第十档）→ ~~G2 + G4~~（已交付 → RoadmapFinished M8 第十一档）→ 其余按需。

**交付进展（2026-10-24）**：G2、G4 代码/单测/示例/文档已全部交付并归档（见上方归档链接第十一档）；
`huiyu-gui-render-wgpu --features 3d` 59/59、`huiyu-gui-core --features 3d` 104/104、三配置 check
（example `--features 3d`、默认、`--features wgpu`）全绿。
**尚待用户侧**（取证后即可关闭 M8 并归档）：① G4 实机回归——Windows 125%/150% 系统缩放
（及 Android/iOS 高分屏）下 3D 视口对齐与裁剪；② G2 GL 后端真机矩阵——`msaa: 4` 的 resolve 表现，
异常时用 `HYGUI_DISABLE_MSAA=1` 验证降级路径。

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

- [~] W1 字体字节多份驻留（外置方案的净增内存代价）：**根因** = `platform-web/src/web_asset.rs`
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
      **交付（2026-10-24，代码/探针已完成，Memory 面板复验待用户侧）**：宿主页补 `hyguiReleaseAsset`；
      `PrefetchAssetProvider::load` 取数后立即 release，并把字节写入进程内 memo（实际实现为
      `Mutex<HashMap<path, Vec<u8>>>` 而非单条 `OnceLock`——同页可能要取多个资产），后续窗口/渲染器
      直接命中 memo，不再二次取数；新增 `js_fetch_count()` 探针供双窗口断言；方案③（共享 FontSystem）不做。
- [~] W2 字体明文分发且阻塞 `init()`：**根因** = `stage_web_fonts` 原样 `fs::copy`（`assets/fonts/msyh.ttc`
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
      **交付（2026-10-24，文档已完成，curl 实测待用户侧）**：ReadMe §10.2 新增第 10 条
      「传输层压缩（强烈建议，零代码改动）」——实测数字、release 自动预压缩旁挂（brotli q11 + gzip，
      `HYGUI_NO_PRECOMPRESS` 可跳过）、nginx/Caddy 配置、curl 验证命令，以及字体格式约束
      （fontdb/ttf-parser 不认 woff2，只能 ttf/otf/ttc）与「字体未就绪后备明确不做」。
- [~] W3 空清单缺字体的报错点离根因太远：**根因** = `assets/` 无字体时 `stage_web_fonts` 写 `[]`，
      宿主页「预取 0 项」照常 `init()` → `load_msyh_font` 全部候选 miss → 空 fontdb → 文本 shaping 处
      `expect("no default font found")` panic（与 cosmic-text 按 `Style` 硬过滤字面同一族坑），
      报错落在渲染层、排查者看不到「清单里没字体」这一真实原因。桌面/Android 不受影响。
      **方案** = wasm 入口做一次显式预检：取不到字体即在 `console::error` 打印**含清单内容与候选路径**
      的诊断（先于 panic），宿主页 `list.length === 0` 时给可见告警；不改「字体缺失必须失败」这一语义
      （空 fontdb 下任何文字都画不出，静默降级只会更糟）。
      验收 = 删掉 `assets/fonts/` 后起页面，**首条** DOM 报错即指出字体资源缺失及缺失路径，而非 cosmic-text panic 栈
      **交付（2026-10-24，代码已完成，删字体实测待用户侧）**：`install_prefetched_assets` 末尾调
      `preflight_fonts()`——复用 `FONT_CANDIDATE_PATHS`（与 `load_msyh_font` 同源）比对清单，缺失即用
      `web_sys::console::error_1` 打印清单内容/候选路径/打包指引（wasm 无 tracing subscriber，必须走 console）；
      宿主页 `list.length === 0` 时 `console.error` + `report()` 可见告警。
- [~] W4 `Render::present_rgba` 默认实现的全幅分配：**根因** = 目前仅 tiny-skia 覆写了该方法；trait 默认实现
      每次调用 `vec![0u8; w*h*4]`（1080p 约 8MB）再走 `render_to_buffer_rgba` 整幅拷贝。桌面 GPU 走
      `render_to_rgba` 不受影响，但**任何新增 `Render` 实现都会静默吃到这笔开销**（无提示、无断言）。
      **方案** = 采最小侵入：保留默认实现（兼容第三方渲染器），加一次性 `tracing::warn!`
      「未覆写 present_rgba：Web 呈现路径存在一次全幅分配+拷贝」；不在 trait 里挂内部状态（会破对象安全）。
      验收 = 三配置 check 全绿 + 桌面软渲/GPU 两条路径回归无变化；告警只在未覆写的实现上出现一次
      **交付（2026-10-24，已完成）**：默认实现内函数级 `static AtomicBool` 一次性 `tracing::warn!`（含尺寸），
      不挂 trait 内部状态、不破对象安全；tiny-skia 覆写路径完全不受影响。
- [~] W5 clip 遮罩的剩余成本：**根因** = 本轮只消掉「切换 clip 时全屏 memset」（`Mask` 只有 `clear()`、
      无 `clear_rect`，故改按 `ClipMaskCache.filled` 逐行 `fill(0)`）；但 `fill_path` 的**整幅遮罩重新光栅化**
      成本仍在，且遮罩必须与 pixmap 同尺寸（tiny-skia 硬约束，做不了局部小遮罩）、缓存**只有单槽**——
      页内 ScrollView / Table / Tab 多个不同视口交替裁剪时仍被打穿，每次打穿付一次全屏 fill。
      **方案** = ① 按 clip rect 做 2–3 槽 LRU 替掉单槽（多视口交替即命中）；② 先插桩确认命中率再决定槽数；
      ③ 无裁剪窗口的常见情形走免遮罩直绘分支。
      验收 = 多视口示例页（表格 + 滚动列表 + 标签页）的 Performance profile 中遮罩相关耗时可量化下降；
      补纯函数级单测钉住「区域清理不残留旧遮罩」（防增量残影回归）
      **交付（2026-10-24，代码/单测已完成，Performance 复验待用户侧）**：`clip_mask` 改
      `Mutex<Vec<ClipMaskCache>>` 的 3 槽 LRU（命中零重建；未命中且满槽时只清最旧槽的 `filled` 区再重填）；
      全幅 clip 走免遮罩直绘；`clip_mask_stats()` 暴露命中/未命中，每 600 次访问打一条命中率 DEBUG；
      resize 清空缓存。单测 6 项：区域外扩/清理/防残影 3 项 + 真实 `draw_path` 端到端像素回归 3 项
      （交替 clip 命中、槽驱逐后重建正确、全幅 clip 不触碰缓存）。

**建议交付序**：先拿浏览器 Performance + Memory 基线（无数据则 W1/W2/W5 无法排序）→
W3（纯诊断、成本最低且直击部署踩坑）→ W1（内存）→ W5（耗时，依赖插桩）→ W2（压缩为主、改动近零）→
W4（防御性告警，顺手）。

**交付进展（2026-10-24）**：W1–W5 代码、文档与单测已全部落地，三配置 check 全绿
（host `--workspace --all-targets`、wasm32 example + platform-web(soft)、aarch64-linux-android）；
`huiyu-gui-render-tiny-skia` 单测 16/16、`huiyu-gui-example` 16/16 通过。
**尚待用户侧运行时验收**（取得数据后方可整体关闭并归档）：① 可见前台浏览器跑
`scripts/web-probe/probe.html`，给出 W1 内存与 W5 遮罩耗时前后对比；② 删 `assets/fonts/` 起页面，
核对首条报错即字体缺失；③ `curl` 对比 br/gzip 传输体积。

**验收总则**：沿用项目惯例——三配置 check 全绿 + 单测/headless 可验项走单测；
耗时与内存类收益须给出前后 DevTools 数据对比（不得只以「代码上应该更快」结案）；
涉及产物布局/宿主页契约的改动同步 ReadMe §10.2 与 `huiyu-gui-build/assets/web-template/index.html`。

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

- **M14 · 麦克风直播能力与网络详情（P1）** → [归档](RoadmapFinished.md#m14--麦克风直播能力与网络详情p1已关闭)：
  A 组（软静音/增益、推送式 PCM sink、块时间戳）、B 组（`open_with` 参数化、切设备、权限预查）、
  C 组（网卡详情/2s 快照/计费与省流量）、D 组（TCP 探测/DNS/变化监听/PCM 格式工具）全部交付；
  E 组（改 IP 网关 DNS、Wi-Fi 扫描、流量统计、桌面 AEC、视频编码推流）按登记不做。
- **M13 · USB 设备接入（P2）** → [归档](RoadmapFinished.md#m13--usb-设备接入p2已关闭)：
  U1 门面与能力槽 + U2 桌面 nusb 后端简单落地（枚举 / 句柄 / bulk+interrupt 读写 / 2s 轮询热插拔）；
  Web / Android / iOS 按登记不做（WebUSB 手势授权、UsbManager JNI、iOS 无通用主机 API）。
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
4. 里程碑整体关闭时**整章移入归档**（本文件留标题 + 指针一段，如 M5/M7/M10/M11/M13/M14），便于溯源不断链；
   进行中里程碑的已完成部分同样归档（如 M8 已交付档），本文件只留未完成项。
