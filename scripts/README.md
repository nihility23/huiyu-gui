# 取证与回归脚本

仓库的 `.gitignore` 忽略 `*.ps1` / `*.py` / `*.mjs` / `*.png`，**当前仓内 `scripts/` 下只有这份 README.md**，
下列脚本均为**历史取证脚本**（从未或不随当前提交入库），需要复现时请从 git 历史提交取回后再运行。
日志、像素产物和临时文件写到 `target`。PowerShell 按本进程策略执行，不修改系统策略。

> 历史脚本清单（当前仓内不存在，命令保留供取回后照用）：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify_rail_overlay.ps1 -Backend dx12 -MultiWindow
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify_floating_position.ps1
python scripts/huiyu_ab_driver_v4.py target/release/huiyu-gui-example.exe target/ab.log GPU
python scripts/parse_perf_v4.py target/ab.log
# 仅验证真实区域可见及点击（不生成完整性能结论）
python scripts/huiyu_ab_driver_v4.py target/debug/huiyu-gui-example.exe target/smoke.log SMOKE smoke
```

rail 脚本要求真实 GPU readback 的 PIXEL_PASS 标记，适配器不可用不能冒充通过。MultiWindow 额外跑每窗生命周期与双 renderer 像素测试；证明 framebuffer 隔离，OS 双窗截图、resize 观感和帧时仍须单独采。浮层脚本跑布局/演示夹具金标，不声称已人工走查。

A/B 驱动仅用于 Windows 桌面，几何来自 M93Perf 日志，每次点击前恢复并前台化测试窗口；禁止复用其它页面的固定坐标。解析器按 ANGLE 分段，接受日志路径参数，区分 gpu.raster/gpu.copy/present.surface/cpu.burden。插桩是 CPU 墙钟，不能直接当 GPU 时间或帧间隔。

关键回归：internal_height_push_reflows_sibling_and_survives_rebuild、row_template、m31_lazy_rows_tests、per_window_tests、sorted_merged_cell_edits_source_anchor。测试输出与负对照日志见 target/m103-evidence（属本地产物，不入库）。
