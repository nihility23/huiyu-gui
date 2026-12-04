# M101 · CPU 链路优化完整方案与真机验证手册（2026-12-04）

> **用途**：拿这份文档去真机验证。§1 是方案本体（每项做什么、改了哪里、实测多少），§2 是全部旋钮，§3 是验证操作手册（构建 → 三层验证 → 判据 → 回退）。
> **关联文档**：方案细化 [CpuPerfImplementation.md](CpuPerfImplementation.md) ｜ 同进程 A/B 读数 [CpuPerfComparison.md](CpuPerfComparison.md) ｜ 真机多角度实测 [CpuPerfRealMachineReport.md](CpuPerfRealMachineReport.md) ｜ 汇报一页纸 [CpuPerfOnePager.md](CpuPerfOnePager.md)。

---

## 1. 方案总览（C0–C6，8 项已落地）

| 编号 | 名称 | 解决什么问题 | 核心做法 | 状态 | 微基准实测（同进程 A/B，逐位一致） |
|---|---|---|---|---|---|
| C0 | 归因插桩 | 看不见每帧时间花在哪 | `perf.rs`：TriKnob 旋钮 + `HYGUI_PERF=1` 单行日志（`perf\|节点\|us\|字段`） | ✅ 已落地 | 支撑设施 |
| C1 | 带级图元裁剪 | 同一图元被 n 条并行带重复光栅化 | 预热趟产出每图元 y 区间 `spans`，每带只画包围盒落在本带内的图元；无 bbox / 烘焙变换一律不裁（保守不漏像素） | ✅ 落地，**默认关待定档** | geo 夹具 p50 **−89.3%**（38 436→4 108µs），band_ratio 1.0→0.52 |
| C2 | 假全量拆多矩形 | 脏区包围盒很大但实际并集很小，整幅提交 | 按**真实并集**面积闸（‰级）拆成多矩形局部提交 | ✅ 落地，**默认关待标定** | 窄双带夹具 p50 **−97.3%**（592→16µs），swizzle 2 073 600px→0 |
| C2′ | 浮层背景快照局部化 | 浮层（dropdown/tooltip）每帧整幅 clone 背景 + 整幅回写 + 置全量 damage | `Render::save_background_regions` 按浮层 bounds 只快照/只回写局部区域，登记局部 damage；通知/大区域/>16 矩形自动回退整幅 | ✅ 落地，**默认开** | 整周期 p50 **−79.3%**（5 770→1 193µs），含浮层位移 6px 场景 |
| C3 | Table/Tree hover 行裁剪 | 一行 hover 变化触发整个控件可见行重画 | 记录 hover 行前值 → `hover_damage` → `render_hover_rows_only`（清背景矩形→push_clip→只画新旧 2 行→pop_clip）；合并单元格/跨行跳变/tooltip/嵌套滚动自动回退整绘。另有 Widget trait 通用钩子 `dirty_region_hint`（Code/ScrollView 待接入） | ✅ 落地，**默认开** | 8 行夹具 hover 帧 p50 **−71.5%**（4 164→1 188µs），band 60/328→0/0 |
| C4 | 文本两级缓存 + 帧代际 LRU | 整段文本位图缓存「超限整表清空」（曾 +6748%）；shaping 每帧重算 | 位图缓存改**帧代际 LRU**（连续两帧未用才淘汰，cap×4 硬上限）+ shaping/布局缓存（key 不含颜色，AA 路径 `SwashCache::with_pixels` 重放） | ✅ 落地，**默认开** | 阻断修复（+6748%→+7.7% 噪声）；颜色逐帧页 p50 **−18.0%**，shape hit 0→40/40 |
| C5 | 文本 blit 裁剪外提 | 逐像素做画布边界 + clip 窗比较 | `blit_axis_range` 把逐像素比较外提为行/列区间，命中走免遮罩快路 | ✅ 落地，**默认开** | 120 段文本夹具 p50 **−17.4%**（3 699→3 057µs） |
| C6 | alpha 补齐局部化（mac 路径） | mac `cpu_buf` 每帧**整幅扫描**补 alpha | `force_opaque_in_damage` 只对 damage 矩形 `\|= 0xFF00_0000`，无 damage 回退整幅；Windows 本就 `present_with_damage` 无需改 | ✅ 落地，**默认开** | 1080p 微基准 **−98.3%**（352.0→5.8µs） |
| — | 假全量形态归因 | 「包围盒 >60% 判全量」误判 | 归入 C2 拆分解决 | ✅ | 拆分夹具 −96.8% |

**未立项（有意不做，勿当成欠账）**：C2 应用级静态底（触发全量帧的场景本身让底图失效，收益窗口窄）；C6 mac IOSurface 双缓冲（另立 **M102** 里程碑：submit ~25ms 地板 → <1~3ms，需真机验撕裂/闪烁）；Code/ScrollView 的行脏 hint（钩子已就位，待其具备脏行状态后覆写一个方法即接入）。

---

## 2. 旋钮清单（验证前必读）

| 环境变量 | 控制 | 默认档 | 显式设法 |
|---|---|---|---|
| `HYGUI_BAND_CULL` | C1 带级裁剪 | **关**（改像素的保守默认） | `=1` 开 / `=0` 关 |
| `HYGUI_DAMAGE_SPLIT` | C2 假全量拆分 | **关**（待阈值标定） | `=1` 开 / `=0` 关 |
| `HYGUI_OVERLAY_PARTIAL_BG` | C2′ 浮层背景局部化 | **开** | `=0` 一键回退整幅 |
| `HYGUI_C3_HOVER_CLIP` | C3 hover 行裁剪（控件内） | **开** | `=0` 回退整控件重绘 |
| `HYGUI_WIDGET_ROW_DIRTY` | C3 通用钩子（注册表级） | **开** | `=0` 回退 |
| `HYGUI_TEXT_CACHE_CAP` | C4 位图缓存帧代际 LRU | **开** | `=0` 回退容量闸旧行为 |
| `HYGUI_TEXT_SHAPE_CACHE` | C4 shaping/布局缓存 | **开** | `=0` 关 |
| `HYGUI_BLIT_CLIP_HOIST` | C5 blit 外提 | **开** | `=0` 关 |
| `HYGUI_PAR_RASTER` | 带并行光栅化（hy-par-raster feature） | 随 feature | `=0` 强制单线程 |
| `HYGUI_PERF` | perf 插桩日志 | 关 | `=1` 开 |
| `HYGUI_RENDER_SCALE` | 渲染分辨率封顶系数（性能档） | 默认 | `=0.5` 半分辨率 |
| `HYGUI_METAL_XACT` | mac 旧同步模式（仅 mac） | 关 | `=1` 回退旧路径 |

> ⚠ **关键口径**：C1/C2 默认**关**（改像素语义的新路保守默认），C2′/C3/C4/C5/C6 默认**开**。
> ⚠ TriKnob 是三态：**进程内强制档 > 环境变量 > 默认档**。同进程 A/B 必须用进程内切档（微基准已内置），跨进程 A/B 用环境变量。

---

## 3. 真机验证操作手册

### 3.0 环境要求

1. **窗口必须稳定可见**：宿主反复最小化窗口会让 `Occluded/Focused/CursorEntered` 三条 Windows 补偿路径（`handler.rs:828/855/870`）连续强制全量 draw()（实测 42ms/帧），hover 腿数据会被污染。若在远程桌面/虚拟机验证，present 段会被显示链路拖慢（本机实测有效带宽仅 ~1.7GB/s，vs 本地 8.4GB/s 上限）。
2. 记录 DPI 与物理分辨率（所有帧时分相随面积线性变化，跨机对比需同面积）。
3. 显卡驱动/软渲路径：CPU 链路验证用默认 tiny-skia 后端即可。

### 3.1 构建

```bash
# HEAD（含全部优化）
cargo build --release -p huiyu-gui-example --features hy-par-raster

# 基线（M101 之前）
git worktree add ../huiyu-gui-base 522e832
cd ../huiyu-gui-base
CARGO_TARGET_DIR=<主仓>/target cargo build --release -p huiyu-gui-example --features hy-par-raster
```

### 3.2 第一层：微基准 A/B（最硬证据，5 分钟）

不依赖窗口可见性，同进程 4 轮 `off→on→off→on` 交叉 + **逐位一致断言**（8 项全过才算过）：

```bash
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-render-tiny-skia \
  --features hy-par-raster -- --ignored --nocapture ab_m101_bench
# C6 微基准
CARGO_INCREMENTAL=0 cargo test --release -p huiyu-gui-core c6_opaque_damage_bench -- --ignored --nocapture
```

**通过条件**：`EXIT=0`；输出中 C1 band_cull / C2 damage_split / C2′ overlay_partial_bg / C4 text_cache_cap / C4 shape_cache / C5 blit_clip_hoist / C3 hover_clip 各项 `bytes equal OK`；off→on p50 读数与 §1 表同量级。

### 3.3 第二层：真机端到端 A/B（约 3 分钟/组）

```bash
# 消息注入驱动（不经真实光标，不受窗口遮挡影响；v4 含 8 角度）
python scripts/huiyu_ab_driver_v4.py <exe> <stdout.log> <TAG>          # 默认档
python scripts/huiyu_ab_driver_v4.py <exe> <stdout.log> <TAG> knobsoff # 全部优化关
# 显式全开（含默认关的 C1/C2）：
HYGUI_BAND_CULL=1 HYGUI_DAMAGE_SPLIT=1 python scripts/huiyu_ab_driver_v4.py ...

python scripts/parse_perf_v4.py   # 按 ANGLE 分段输出 n/p50/p95/fps
```

**三种跑法与报告里的三组对应**：

| 跑法 | 对应报告组名 | 生效优化项 |
|---|---|---|
| BASE 二进制 + 默认 | **① BASE·优化前** | 无（优化代码不存在） |
| HEAD 二进制 + 不设环境变量 | **② HEAD·优化开（默认档）** | C2′/C3/C4/C5/C6 开；C1/C2 关（默认档） |
| HEAD 二进制 + `knobsoff` | **③ HEAD·优化关（全关）** | 全部关 ≈ 行为等同 ① |

> 判读规则：**② − ③ = 同一二进制内优化旋钮净效应**（最干净）；② − ① 含跨二进制噪声只能看方向；① ≈ ③ 证明基线慢不是编译差异。真机帧时被 present 主导（滚动帧 96%），三组端到端差异落在噪声内**属预期**，判读看 `draw=`/`present=` 分相与目视验收。

**读数解读**（`perf\|render.incr\|us\|draw=X,present=Y,dirty=A/B`）：

| 字段 | 含义 | M101 后的合理读数 |
|---|---|---|
| `draw=` | CPU 光栅段 | 滚动帧 ~0.5ms；滚轮小脏区帧 ~16µs |
| `present=` | 提交段（buffer_mut + damage 拷贝 + 上屏） | **整帧主导**（滚动帧 ~13ms、hover 全量帧 ~37ms）——这不是回退，是瓶颈在提交面 |
| `dirty=A/B` | 本帧脏控件数/总数 | 1~7/25 正常 |
| 空闲静置 | — | **0 渲染帧**（只有心跳） |

**通过条件**：HEAD vs BASE——① 端到端帧时**不劣化**（预期在噪声内，因为 present 占 96%；不要把「没变快」判成「优化无效」，分相数据说明一切）；② `draw=` 分相不劣化且滚轮增量帧 ≤100µs；③ CPU 全程占用不显著上升（两轮复测，轮间方差 >10%，±15% 内算噪声）；④ 空闲零重绘。

### 3.4 第三层：目视验收清单（人工，逐项打勾）

> 这一层是微基准替代不了的——z 序、alpha、残影只有人眼能确认。**在窗口稳定可见的环境做。**

| # | 场景 | 操作 | 通过标准 | 对应项 |
|---|---|---|---|---|
| V1 | 下拉框展开/收起 | 反复开关一个 dropdown ≥20 次，移动鼠标划过展开区 | 无残影、无闪烁；收起后背景完整复原 | C2′ |
| V2 | 浮层横向位移 | 展开浮层后移动鼠标使其位移 ≥6px 再收起 | 位移路径上无旧内容残留 | C2′ |
| V3 | tooltip 跟随 | 悬停控件让 tooltip 出现并缓慢移动 | tooltip 拖尾区域背景完整 | C2′ |
| V4 | 通知 toast | 触发一条通知再等它消失 | 出现/消失两帧无残影（通知场景自动回退整幅，属预期） | C2′ |
| V5 | 大表格 hover | 100+ 行表格逐行快速上下移动鼠标 | hover 高亮跟手、无整行残影、无漏画行 | C3 |
| V6 | 大树 hover | 展开的树上快速划过相邻行 / 跳行（隔 3+ 行） | 相邻行流畅；**跳行帧允许整控件重绘（护栏回退，非 bug）** | C3 |
| V7 | 合并单元格表格 hover | 划过含合并单元格的行 | 无错位/漏画（合并单元格自动回退整绘） | C3 |
| V8 | 长滚动 + 文本 | 万行列表快速深滚 | 无文本残影、无错字重绘 | C4 |
| V9 | 带裁剪的列表 | 视口边缘斜切图形/圆角卡片滚动 | 边缘无 1px 级缺像素 | C1（需 `HYGUI_BAND_CULL=1` 显式开） |
| V10 | mac 专属（如适用） | 任意交互 | 无因 alpha 缺失的黑块/透明异常 | C6 |

**任一项发现残影/漏画** → 先按 §3.5 回退对应旋钮确认可恢复，再报 bug 附场景与 `HYGUI_PERF=1` 日志。

### 3.5 回退预案（一键一档，全部可独立回退）

| 症状 | 回退动作 |
|---|---|
| 浮层残影 | `HYGUI_OVERLAY_PARTIAL_BG=0`（回整幅快照路径） |
| hover 行残影/漏画 | `HYGUI_C3_HOVER_CLIP=0` 或 `HYGUI_WIDGET_ROW_DIRTY=0` |
| 文本错乱/闪烁 | `HYGUI_TEXT_SHAPE_CACHE=0`，再不行 `HYGUI_TEXT_CACHE_CAP=0` |
| 边缘缺像素 | `HYGUI_BAND_CULL=0` |
| 整体异常兜底 | `HYGUI_DAMAGE_SPLIT=0 HYGUI_BAND_CULL=0` + 上述全部 `=0` ≈ 回到 M101 前行为 |

---

## 4. 预期结论（先写好，验证完对照）

1. **微基准层**：8 项逐位一致断言全过、各项降幅与 §1 表同量级 —— 这层是硬证据，失败即回归。
2. **真机端到端层**：滚动帧全帧 ~13ms（draw 占 3~4%、present 占 96%）、hover 全量帧 ~40ms、空闲零重绘、滚轮增量帧 ~53µs@63fps、首帧 ~12ms —— HEAD 与 BASE 差异在噪声内**属预期**，不是优化无效：光栅段已被压到整帧的零头，剩余大头在提交面。
3. **目视层**：V1–V10 全过 —— 逐位一致夹具已覆盖像素正确性，人眼确认的是真机 z 序与 alpha。
4. 若 present 段要优化 → 走 **M102**（mac IOSurface 双缓冲 + softbuffer 持久缓冲），预期端到端 2.5~4.5×。

> **口径红线**（M90 延续）：页侧节拍是 LoadingTick 非 vsync，所有毫秒数是单帧渲染成本分相，不得换算 FPS；微基准百分比是放大夹具上界，不得写成产品帧率结论。
