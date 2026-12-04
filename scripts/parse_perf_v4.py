# -*- coding: utf-8 -*-
"""解析 v4 多角度日志：按 ANGLE 标记分段，输出各角度 n/p50/p95/帧率/段耗时。"""
import re, sys
from datetime import datetime

ANSI = re.compile(r"\x1b\[[0-9;]*m")

def ts(line):
    m = re.search(r"(\d{4}-\d{2}-\d{2}T[\d:.]+)Z", ANSI.sub("", line))
    if not m:
        return None
    return datetime.fromisoformat(m.group(1)).timestamp()

def parse(path):
    phase = "startup"
    out = {}
    marks = {}          # angle -> (first_ts, last_ts)
    first_perf_ts = None
    startup_ts = None
    cpu_wall = None
    lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    for line in lines:
        if line.startswith("###"):
            parts = line.split()
            if parts[1] == "ANGLE" if len(parts) > 1 else False:
                phase = parts[2] if len(parts) > 2 else phase
                continue
            if parts[1] == "CPU" if len(parts) > 1 else False:
                cpu_wall = float(parts[2])
                phase = "post"
                continue
            continue
        t = ts(line)
        if t is None:
            continue
        if startup_ts is None and "Starting Huiyu" in line:
            startup_ts = t
        m = re.search(r"perf\|([\w.]+)\|(\d+)\|(.*)", line)
        if m:
            if first_perf_ts is None:
                first_perf_ts = t
            node, us, extra = m.group(1), int(m.group(2)), m.group(3)
            d = out.setdefault(phase, {}).setdefault(node, [])
            d.append((t, us))
            if node == "render.incr":
                dm = re.search(r"draw=(\d+)", extra); pm = re.search(r"present=(\d+)", extra)
                out[phase].setdefault("ri_draw", []).append((t, int(dm.group(1)) if dm else 0))
                out[phase].setdefault("ri_present", []).append((t, int(pm.group(1)) if pm else 0))
                bm = re.search(r"bands=(\d+)/(\d+)", extra)
                if bm:
                    out[phase].setdefault("ri_bands", []).append((t, int(bm.group(1)), int(bm.group(2))))
            if node == "render.full":
                dm = re.search(r"draw_tree=(\d+)", extra); pm = re.search(r"present=(\d+)", extra)
                out[phase].setdefault("rf_tree", []).append((t, int(dm.group(1)) if dm else 0))
                out[phase].setdefault("rf_present", []).append((t, int(pm.group(1)) if pm else 0))
            if node == "window.draw":
                dm = re.search(r"tree=(\d+)", extra); pm = re.search(r"present=(\d+)", extra)
                out[phase].setdefault("wd_tree", []).append((t, int(dm.group(1)) if dm else 0))
                out[phase].setdefault("wd_present", []).append((t, int(pm.group(1)) if pm else 0))
    return out, startup_ts, first_perf_ts, cpu_wall

def p(v, q):
    if not v: return 0
    s = sorted(v); return s[min(len(s)-1, round(q*(len(s)-1)))]

def summarize(path, label):
    out, startup_ts, first_perf_ts, cpu_wall = parse(path)
    print(f"\n===== {label} =====")
    if startup_ts and first_perf_ts:
        print(f"  startup->first-frame: {(first_perf_ts-startup_ts)*1000:.0f} ms")
    if cpu_wall:
        print(f"  total CPU: {cpu_wall:.2f}s")
    angles = ["startup", "click_reset", "click_read", "sweep5", "idle",
              "hover_list", "hover_tree", "hover_grid",
              "wheel_list", "wheel_grid", "resize"]
    for a in angles:
        d = out.get(a, {})
        if not d: continue
        # 段墙钟（取该段所有 perf 行首尾）
        all_ts = [t for v in d.values() for (t, _u) in v]
        dur = (max(all_ts) - min(all_ts)) if all_ts else 0
        row = []
        for node in ["render.incr", "render.full", "window.draw", "ri_draw", "ri_present", "rf_tree", "rf_present", "wd_tree", "wd_present"]:
            v = [u for (_t, u) in d.get(node, [])]
            if not v: continue
            fps = f" fps={len(v)/dur:.1f}" if dur > 0.5 and node in ("render.incr", "render.full", "window.draw") else ""
            row.append(f"{node}: n={len(v)} p50={p(v,0.5)} p95={p(v,0.95)}µs{fps}")
        if row:
            print(f"  [{a}] span={dur:.1f}s")
            for r in row:
                print(f"    {r}")
    return out

if __name__ == "__main__":
    base = r"C:\Users\Administrator\AppData\Local\Temp\huiyu_ab"
    b = summarize(base + r"\v4_base.log", "BASE (522e832, M101 前)")
    h1 = summarize(base + r"\v4_head_on.log", "HEAD (全开)")
    h2 = summarize(base + r"\v4_head_off.log", "HEAD (旋钮全关)")
