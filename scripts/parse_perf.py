# -*- coding: utf-8 -*-
"""解析 example stdout 的 perf| 行，输出各节点 p50/p95/mean/n 与关键分相。

用法: python parse_perf.py <log> [--phase 段名]
"""
import re, statistics, sys

def pctl(v, q):
    if not v: return 0.0
    s = sorted(v)
    i = min(len(s) - 1, max(0, round(q * (len(s) - 1))))
    return s[i]

def main():
    log = sys.argv[1]
    rows = {"render.incr": [], "render.full": [], "present.surface": []}
    incr_draw = []
    swizzle = []
    raster = []
    dmg_full = dmg_rects = 0
    phases = []
    cur = None
    for line in open(log, encoding="utf-8", errors="replace"):
        m = re.search(r"perf\|([\w.]+)\|(\d+)\|(.*)", line)
        if "### PHASE" in line:
            cur = line.strip()
            phases.append(cur)
        if not m: continue
        node, us, extra = m.group(1), int(m.group(2)), m.group(3)
        if node not in rows: continue
        rows[node].append(us)
        if node == "render.incr":
            dm = re.search(r"draw=(\d+)", extra)
            if dm: incr_draw.append(int(dm.group(1)))
        if node == "present.surface":
            sm = re.search(r"swizzle=(\d+)", extra); rm = re.search(r"raster=(\d+)", extra)
            if sm: swizzle.append(int(sm.group(1)))
            if rm: raster.append(int(rm.group(1)))
            fm = re.search(r"dmg\(full/rects/skip/in\)=(\d+)/(\d+)", extra)
            if fm: dmg_full += int(fm.group(1)); dmg_rects += int(fm.group(2))
    print(f"== {log}")
    for node, v in rows.items():
        if not v:
            print(f"  {node}: n=0")
            continue
        print(f"  {node}: n={len(v)} p50={pctl(v,0.5)}us p95={pctl(v,0.95)}us mean={statistics.mean(v):.0f}us max={max(v)}us")
    if incr_draw:
        nz = [x for x in incr_draw if x > 0]
        print(f"  incr draw= nonzero n={len(nz)} p50={pctl(nz,0.5) if nz else 0}")
    if raster:
        nz = [x for x in raster if x > 0]
        print(f"  present raster= p50={pctl(raster,0.5)} p95={pctl(raster,0.95)} (nonzero n={len(nz)})")
    if swizzle:
        print(f"  present swizzle= p50={pctl(swizzle,0.5)} p95={pctl(swizzle,0.95)} sum={sum(swizzle)}us")
    print(f"  dmg full={dmg_full} rects={dmg_rects}")
    for p in phases: print(f"  {p}")

if __name__ == "__main__":
    main()
