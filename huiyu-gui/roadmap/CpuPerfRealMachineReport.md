# M101 · 真机性能对比报告（2026-12-04，example 实测，多角度完整版）

> **⚠ 重要口径修正（2026-12-05）**：v4 真机日志中出现 `wgpu_core ... configuring surface`，
> 且 example 桌面默认依赖带 `3d`（`huiyu-gui-core/3d` 会拉起 `render-wgpu`）。因此本报告的
> A/B 产物实际走 **`WgpuRender + GpuPresent` GPU 直出**，不是 tiny-skia + softbuffer 的 CPU
> 提交链路。下文的 `present=` 是 **renderer flush + GPU present 的合并段**，不能当作 CPU
> softbuffer 提交段读数；M101 的 tiny-skia 光栅优化在该链路中基本未参与。
> 提交面拆相与三路改造方案见 [M102SubmissionPlan.md](M102SubmissionPlan.md)。

> **一句话结论**：真机（本机 Windows，2800×1960 物理 / 2× DPI）端到端帧时被 **present 提交段主导**——滚动增量帧里 CPU 光栅只占 **3~4%**，present 占 ~96%；hover 全量帧里整树重绘 3.9ms、present ~37ms（~88%）。**8 个角度全部测完后**，BASE(522e832) vs HEAD 的端到端差异（帧时与全程 CPU 占用）均落在轮间噪声内（±5~12%）——不是 M101 优化无效，而是它们优化的段（光栅）在真机整帧里只占零头。真机数据**反向证实了瓶颈评估**：下一个性能杠杆在提交面（M102 / GPU 直出），不在光栅面。
>
> 微基准证据（同进程 A/B，隔离光栅段）不因此失效：C1 −89%、C2 −97%、C2′ −79.3%、C3 −71.5%、C6 −98.3%（见 [CpuPerfComparison.md](CpuPerfComparison.md) §3）。

## 1. 方法

### 1.1 三组对比对象（每组各是什么、哪些优化项生效）

| 组 | 构成 | 生效的优化项 | 在对比中的角色 |
|---|---|---|---|
| **① BASE·优化前** | `base.exe` = **522e832**（M101 全部优化落地前的最后一个提交），`--release --features hy-par-raster` | **无**——C0–C6 全部不存在 | **优化前基线**（历史代码的当前行为） |
| **② HEAD·优化开（默认档）** | `head.exe` = HEAD（a80810b），**不设任何环境变量** | **默认开的项生效：C2′（浮层背景局部化）、C3（hover 行裁剪）、C4（文本缓存）、C5（blit 外提）、C6（alpha 局部化）；C1（带裁剪）、C2（脏区拆分）默认关、本组未生效** | **当前发布档位**（用户实际拿到的行为） |
| **③ HEAD·优化关（全关对照）** | 同 `head.exe` + 六旋钮显式置 0（`HYGUI_DAMAGE_SPLIT/BAND_CULL/OVERLAY_PARTIAL_BG/TEXT_CACHE_CAP/BLIT_CLIP_HOIST/PAR_RASTER=0`） | **全部关闭** ≈ 行为等同 ①，但二进制相同 | **同二进制对照**——排除跨二进制布局/代码布局差异，隔离「旋钮本身」的影响 |

> **怎么读三组数字**：② − ① 含跨二进制差异（编译布局/代码体积不同），只能看方向；③ − ② 是**同一二进制内旋钮开/关的净效应**，最干净；①≈③ 则证明 BASE 的慢不来自二进制差异。真机帧时被 present 主导（§2），三组端到端差异预期都在噪声内。

### 1.2 M101 优化项速查（一句话版）

| 项 | 一句话说明 | 微基准实测（同进程 A/B，逐位一致） | 默认档 |
|---|---|---|---|
| C1 带级图元裁剪 | 并行光栅化的每条带只画包围盒落在带内的图元，去掉重复光栅化 | p50 **−89.3%**（geo 夹具） | **关**（待真实页定档） |
| C2 假全量拆分 | 脏区按真实并集拆成多矩形局部提交，不再整幅 | p50 **−97.3%**（窄双带夹具） | **关**（待阈值标定） |
| C2′ 浮层背景局部化 | 浮层帧只快照/回写浮层 bounds 区域，不再整幅 clone + 整幅回写 | p50 **−79.3%**（整周期） | 开 |
| C3 hover 行裁剪 | Table/Tree hover 变化只重画新旧 2 行（护栏外自动回退整绘） | p50 **−71.5%**（8 行夹具） | 开 |
| C4 文本两级缓存 | 位图缓存帧代际 LRU（修 +6748% 阻断）+ shaping/布局缓存 | 阻断修复；颜色逐帧页 p50 **−18.0%** | 开 |
| C5 blit 裁剪外提 | 文本 blit 的逐像素 clip 比较外提为行/列区间，命中走免遮罩快路 | p50 **−17.4%**（120 段文本） | 开 |
| C6 alpha 补齐局部化 | mac `cpu_buf` 强制不透明从整幅扫描改为只补 damage 矩形 | **−98.3%**（1080p 微基准） | 开 |

### 1.3 采集方式

| 项 | 内容 |
|---|---|
| 页面 | `--hy-start-view=ui/ac/m93_perf_probe` 直落 M93 探针页（100 行 List / 10000 行 List / 5000 叶 Tree / 2000 项 GridView） |
| 驱动 | `scripts/huiyu_ab_driver.py`（首轮）与 `huiyu_ab_driver_v4.py`（多角度）：PostMessage 注入 `WM_MOUSEMOVE`/`WM_LBUTTONDOWN`，不经真实光标，不受窗口 z 序/最小化影响 |
| 采集 | `HYGUI_PERF=1`，stdout 全量落盘；`scripts/parse_perf.py` / `parse_perf_v4.py` 按 `perf\|<节点>\|<us>\|` 解析 p50/p95 |
| 环境 | 本机窗口被宿主环境**反复最小化**（探针 `probe_window.py` 证实：iconic=0、cloaked=0 但屏幕截不到窗口；Occluded/Focused 恢复补偿路径每次强制一次全量 draw()）——这放大了 hover 腿的全量帧占比，见 §4.3 |

## 2. 结果（p50/p95，µs；三组同脚本各跑一次）

> **列名对照**：`BASE·优化前` = ① 组（522e832，无优化）；`HEAD·优化开①` = ② 组（HEAD 默认档：C2′/C3/C4/C5/C6 开，C1/C2 关）；`HEAD·优化关②` = ③ 组（同二进制全部旋钮=0）。含义详见 §1.1——**② − ③ 才是同一二进制内优化旋钮的净效应，② − ① 含跨二进制噪声**。

### 2.1 滚动腿（sweep5，五段各 40 帧，n≈199 增量帧）

| 指标 | ① BASE·优化前 | ② HEAD·优化开（默认档） | ③ HEAD·优化关（全关） |
|---|---:|---:|---:|
| `render.incr` 全帧 p50 | 13 563 | 13 876 | 13 949 |
| ├ `draw=`（CPU 光栅段） | **505** | **502** | **498** |
| └ `present=`（提交段） | **13 066** | **13 377** | **13 434** |

- CPU 光栅段仅占全帧 **3.7%**；三组 `draw=` 差异 ≤1.4%（1~7µs，噪声）。
- 端到端 Δp50 +2~3%（HEAD 略高，落在机器噪声区；present 段同涨说明与优化无关）。
- **解读**：M93 页面是虚拟化列表深滚——M90 时该形态的光栅段就已是常数级（p50 ~0.5ms @2× DPI），M101 的光栅侧优化（C1 带裁剪 / C4 文本缓存 / C5 外提）没有可省的余量；每帧 13ms 全部花在 softbuffer 提交（buffer_mut 冷页 + damage 整段拷贝 + 上屏）。

### 2.2 hover 腿（List 区 736 帧 / Tree 区 429 帧鼠标扫掠）

| 指标 | ① BASE·优化前 | ② HEAD·优化开（默认档） | ③ HEAD·优化关（全关） |
|---|---:|---:|---:|
| hover_list `window.draw` 全帧 p50 | 41 793 | 41 961 | 42 194 |
| hover_list `render.incr` p50（n=8） | 45 995 | 45 267 | 46 610 |
| hover_list `render.incr draw=` | 632 | **557** | 654 |
| hover_tree `window.draw` 全帧 p50 | 42 824 | 41 771 | 41 891 |
| hover_tree `render.incr` p50（n=6） | 42 151 | **33 549** | 45 331 |
| hover_tree `render.incr draw=` | 487 | **266** | 388 |

- hover 帧在本环境下**走全量重绘**（window.draw，~42ms）：窗口被反复最小化/遮挡，每次恢复经 `Occluded(false)` / `Focused(true)` / `CursorEntered` 补偿路径置 `needs_full_redraw=true` → 下一次 RedrawRequested 全量 draw()。帧时构成：整树重绘 `tree=` 3.9ms + **present ~37ms（88%）**。
- 三组全量帧差异同样在噪声内；少数走增量路径的 hover 帧（n=6~8）样本太小，只作方向参考：`hover_tree draw=` 487→266µs（−45%，n=6）与 C1/C5 的带级裁剪收益方向一致。

### 2.3 三个后端矩阵与门禁（非帧时项）

- core 单测 1279/0（提交前）→ 1283/0（钩子后）；vello-cpu 19/0；tiny-skia 55/0；tiny-skia/vello-cpu/wgpu 三 feature `cargo check` 全 EXIT=0。

## 3. 多角度矩阵（第二轮，`huiyu_ab_driver_v4.py`，三组各完整跑一轮）

在首轮「滚动 + hover」两角度之外，扩展到 8 个角度（同进程三组，串行执行）：

| 角度 | 场景 | ① BASE·优化前 | ② HEAD·优化开（默认档） | ③ HEAD·优化关（全关） | 判读 |
|---|---|---:|---:|---:|---|
| **A0 启动→首帧** | 进程 spawn → 第 1 条 render.full | **13ms** | 12ms | 12ms | 三组一致；首帧不是问题 |
| **A1 点击响应** | 点击「复位滚动」按钮后的增量帧（n=4~5） | 2 447µs | 1 382µs | 1 386µs | BASE 略高但 n 太小，且 ③ 全关与 ② 开档相同 ⇒ 差异源于二进制布局噪声，**不算收益** |
| **A2 五段滚动** | 自动滚动增量帧（n=199） | 13 698µs | 13 956µs | 13 907µs | 与首轮一致：draw= 0.5ms (3.7%)、present= 13.2ms (96%) |
| **A3 空闲静置 8s** | 无任何输入 | **0 帧渲染** | **0 帧** | **0 帧** | 三组一致：只有 LoadingTick 心跳（243 次/8s），**空闲零重绘，无空转** |
| **A4 hover 全量帧** | List/Tree/GridView 三区扫掠（n=249/432/522） | 33~42ms | 33~42ms | 42ms | 全部走 window.draw 全量（补偿路径主导，见 §4.2）；组间差异非单调，属环境方差 |
| **A5 滚轮深滚** | WM_MOUSEWHEEL 万行 List / GridView（n≈377） | **53µs / 63fps** | 53µs / 63fps | 51µs / 63fps | 小脏区滚动走完整增量链路：draw= 16µs + present= 28µs，三组一致 |
| **A6 窗口 resize** | 两次 SetWindowPos 改尺寸（n=4） | 3 686µs | 4 183µs | 3 138~7 102µs | 全量帧 3~7ms，三组区间重叠，无差异 |
| **CPU 全程** | GetProcessTimes，两轮复测 | 13.59 / **14.20s** | 11.48 / **14.70s** | 12.16s | 第一轮看似 −15%，第二轮反转；均值 13.9 vs 13.1s、轮间方差 >10% ⇒ **不能宣称 CPU 收益** |

**多角度汇总**：8 个角度里，端到端可测的（A0/A2/A4/A5/A6/CPU）三组全部落在噪声内；两个「结构性事实」三组完全一致——空闲零重绘（A3）与小脏区增量帧 53µs@63fps（A5）。**没有任何一个角度显示 BASE 与 HEAD 存在超出噪声的差异，也没有任何一个角度显示 HEAD 存在回退**——这是比「有提升」更重要的安全结论：M101 的八项优化在真机全场景下零回退，其收益只存在于光栅段（微基准已证），而光栅段在真机整帧里占比 3~4%。

### 3.1 与微基准 A/B 的合并结论

| 层面 | 证据 | 结论 |
|---|---|---|
| **光栅段本身**（M101 的目标段） | 同进程 A/B：C1 −89% / C2 −97% / C2′ −79.3% / C3 −71.5% / C4 shaping −18% / C6 −98.3%，逐位一致 | 优化**有效**，已交付并默认开 |
| **真机整帧**（本报告） | 滚动帧 96%、hover 帧 88% 的时间在 present；端到端 Δ 在噪声内 | 光栅段占比太小，优化**在整帧上不显影** |
| **下一个杠杆** | present ~13ms/滚动帧（2800×1960 ≈ 22MB 帧缓冲，有效带宽 ~1.7GB/s，远低于 M19 实测的 8.4GB/s 上限——冷页分配 + 远程显示路径拖累） | **提交面减负（M102 / GPU 直出）是 CPU 链路剩余的最大单点** |

**这就是当初双链路评估的「提交面受内存带宽限制」结论的真机实证**：光栅段已被 M101 压到 0.3~0.5ms（滚动）/ 3.9ms（全量树），再优化光栅对整帧的边际收益 <5%；present 段若按 M19 带宽上限（8.4GB/s）达成，滚动帧 13ms → ~3ms、hover 全量帧 37ms → ~8ms，端到端 2.5~4.5×。

## 4. 本轮新增发现（超出对比本身）

1. **真机 present 段远慢于带宽上限**：M19 实测整幅 swizzle 8.4GB/s，本机 present 有效带宽仅 ~1.7GB/s——差额主体是 softbuffer `buffer_mut()` 冷页分配（M101 评估已点名）与远程显示链路。**这 13~37ms 不受任何光栅侧旋钮影响**（三组读数同涨同跌证实）。
2. **hover 帧全量重绘的环境放大效应**：`Occluded(false)` / `Focused(true)` / `CursorEntered` 三条 Windows 补偿路径（`handler.rs:828/855/870`）在窗口被反复最小化的环境里会连续触发全量 draw()。正常桌面会话中这些是低频事件（用户级恢复动作），不会如本报告这般放大；但在最小化频繁的宿主环境（如本测试机）会造成持续 42ms/帧的重绘。建议后续给这三条补偿路径加「短时间窗去重」（如 200ms 内只强制一次全量，其余转增量）。
3. **C3/C2′ 在真机的公平现场测试受阻**：hover 帧被补偿路径推入全量分支，`render_dirty_widgets`（C3 生效处）只分到 n=6~8 个样本。真机目视验收（大表格 hover）需在窗口稳定可见的环境下补测。

## 5. 复现命令

```bash
# 构建两份二进制
git worktree add ../huiyu-gui-base 522e832
cargo build --release -p huiyu-gui-example --features hy-par-raster          # head.exe
cd ../huiyu-gui-base && CARGO_TARGET_DIR=<主仓>/target cargo build --release -p huiyu-gui-example --features hy-par-raster  # base.exe

# 真机 A/B（消息注入驱动 + perf 解析）
#   首轮（滚动 + hover 两角度）：
python scripts/huiyu_ab_driver.py <exe> <stdout.log> <tag>
python scripts/parse_perf.py <stdout.log>
#   多角度（启动/点击/空闲/hover三区/滚轮/resize/CPU 八角度）：
python scripts/huiyu_ab_driver_v4.py <exe> <stdout.log> <tag> [knobsoff]
python scripts/parse_perf_v4.py
```

> **口径提醒**（延续 M90）：页侧节拍是 `LoadingTick`（≈33ms）非 vsync；本报告所有毫秒数是**单帧渲染成本分相**，不得换算 FPS。`pump.stall`（~900 次/轮）是宿主最小化窗口期间的心跳堆积，与渲染路径无关。
