# -*- coding: utf-8 -*-
"""真机多角度 A/B 驱动 v4（消息注入版）。

角度（按序）：
  A0 startup   —— 日志解析首帧延迟/建件耗时（本脚本只记 spawn 时刻）
  A1 click     —— 点击「复位滚动位置」「复读结构读数」按钮的响应帧
  A2 sweep5    —— 点击「开始五段滚动采样」后的五段自动滚动（增量帧）
  A3 idle      —— 静置 8s（空闲帧率/CPU）
  A4 hover     —— List(6s) / Tree(10s) / GridView(6s) 扫掠
  A5 wheel     —— WM_MOUSEWHEEL 深滚万行 List(6s) 与 GridView(6s)
  A6 resize    —— SetWindowPos 两次改尺寸（resize 全量帧）
  CPU          —— GetProcessTimes 差值 / 墙钟

用法: python huiyu_ab_driver_v4.py <exe> <log> <tag> [knobsoff]
"""
import ctypes, os, subprocess, sys, time

u32 = ctypes.windll.user32
k32 = ctypes.windll.kernel32

try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    u32.SetProcessDPIAware()

DESIGN_W, DESIGN_H = 1400.0, 980.0
WM_MOUSEMOVE = 0x0200
WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202
WM_MOUSEWHEEL = 0x020A


class RECT(ctypes.Structure):
    _fields_ = [("left", ctypes.c_long), ("top", ctypes.c_long),
                ("right", ctypes.c_long), ("bottom", ctypes.c_long)]


class POINT(ctypes.Structure):
    _fields_ = [("x", ctypes.c_long), ("y", ctypes.c_long)]


def find_window_for_pid(pid):
    result = []
    @ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
    def cb(hwnd, _l):
        wpid = ctypes.c_ulong(0)
        u32.GetWindowThreadProcessId(hwnd, ctypes.byref(wpid))
        if wpid.value == pid and u32.IsWindowVisible(hwnd):
            buf = ctypes.create_unicode_buffer(256)
            u32.GetWindowTextW(hwnd, buf, 256)
            if buf.value.strip():
                result.append((hwnd, buf.value))
        return True
    u32.EnumWindows(cb, None)
    return result


def post_move(hwnd, lx, ly, sf):
    px, py = int(lx * sf), int(ly * sf)
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, (py << 16) | (px & 0xFFFF))


def post_click(hwnd, lx, ly, sf):
    # MouseInput 处理器读 app.last_mouse_pos（最近一次 CursorMoved），先 move 再 click。
    post_move(hwnd, lx, ly, sf)
    time.sleep(0.05)
    px, py = int(lx * sf), int(ly * sf)
    lp = (py << 16) | (px & 0xFFFF)
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp)
    time.sleep(0.05)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp)


def post_wheel(hwnd, lx, ly, sf, delta):
    # WM_MOUSEWHEEL 的 lParam 是【屏幕】坐标；客户区坐标换算后发送。
    px, py = int(lx * sf), int(ly * sf)
    pt = POINT(px, py)
    u32.ClientToScreen(hwnd, ctypes.byref(pt))
    lp = (pt.y << 16) | (pt.x & 0xFFFF)
    wp = ((delta & 0xFFFF) << 16)
    u32.PostMessageW(hwnd, WM_MOUSEWHEEL, wp, lp)


def sweep(hwnd, rect, seconds, sf):
    (l, t), (r, b) = rect
    deadline = time.time() + seconds
    while time.time() < deadline:
        for ly in range(t, b, 11):
            for lx in range(l, r, 18):
                post_move(hwnd, lx, ly, sf)
                time.sleep(0.010)
            for lx in range(r, l, -18):
                post_move(hwnd, lx, ly, sf)
                time.sleep(0.010)


def deep_wheel(hwnd, rect, seconds, sf):
    (l, t), (r, b) = rect
    cx, cy = (l + r) // 2, (t + b) // 2
    deadline = time.time() + seconds
    i = 0
    while time.time() < deadline:
        post_wheel(hwnd, cx, cy, sf, -120 if i % 2 == 0 else 120)
        i += 1
        time.sleep(0.03)


def cpu_seconds(pid):
    h = k32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
    if not h:
        return None
    ct = ctypes.c_longlong(); et = ctypes.c_longlong()
    kt = ctypes.c_longlong(); ut = ctypes.c_longlong()
    ok = k32.GetProcessTimes(h, ctypes.byref(ct), ctypes.byref(et),
                             ctypes.byref(kt), ctypes.byref(ut))
    k32.CloseHandle(h)
    return (kt.value + ut.value) / 1e7 if ok else None


def restore_guard(hwnd):
    """宿主可能反复最小化窗口：还原（不发送输入，不扰动桌面）。"""
    if u32.IsIconic(hwnd):
        u32.ShowWindow(hwnd, 9)  # SW_RESTORE
        return True
    return False


def main():
    exe, log_path, tag = sys.argv[1], sys.argv[2], sys.argv[3]
    env = dict(os.environ)
    env["HYGUI_PERF"] = "1"
    if len(sys.argv) > 4 and sys.argv[4] == "knobsoff":
        for k in ["HYGUI_DAMAGE_SPLIT", "HYGUI_BAND_CULL", "HYGUI_OVERLAY_PARTIAL_BG",
                  "HYGUI_TEXT_CACHE_CAP", "HYGUI_BLIT_CLIP_HOIST", "HYGUI_PAR_RASTER"]:
            env[k] = "0"
    with open(log_path, "w", encoding="utf-8", errors="replace") as f:
        f.write(f"### PHASE {tag} EXE {exe} START {time.strftime('%H:%M:%S')}\n"); f.flush()
        t0 = time.time()
        proc = subprocess.Popen([exe, "--hy-start-view=ui/ac/m93_perf_probe"],
                                stdout=f, stderr=subprocess.STDOUT, env=env,
                                cwd=os.path.dirname(exe))
        time.sleep(6)
        wins = find_window_for_pid(proc.pid)
        if not wins:
            f.write(f"### WINDOW NOT FOUND pid={proc.pid}\n"); f.flush()
            proc.terminate(); return
        hwnd, title = wins[0]
        cr = RECT(); u32.GetClientRect(hwnd, ctypes.byref(cr))
        cw = cr.right - cr.left
        sf = cw / DESIGN_W
        f.write(f"### WINDOW {title} client={cw}x{cr.bottom-cr.top} sf={sf:.3f} t0={t0:.3f}\n"); f.flush()

        # A1 click：复位滚动位置 + 复读结构读数（两次点击响应帧）
        restore_guard(hwnd)
        post_click(hwnd, 285, 832, sf)
        f.write("### ANGLE click_reset\n"); f.flush(); time.sleep(2)
        post_click(hwnd, 443, 832, sf)
        f.write("### ANGLE click_read\n"); f.flush(); time.sleep(2)

        # A2 sweep5：五段自动滚动
        post_click(hwnd, 107, 832, sf)
        f.write("### ANGLE sweep5\n"); f.flush()
        for _ in range(7):
            restore_guard(hwnd)
            time.sleep(2)

        # A3 idle：静置 8s
        f.write("### ANGLE idle\n"); f.flush()
        for _ in range(4):
            restore_guard(hwnd)
            time.sleep(2)

        # A4 hover：List / Tree / GridView
        restore_guard(hwnd)
        f.write("### ANGLE hover_list\n"); f.flush()
        sweep(hwnd, ((14, 42), (910, 138)), 6, sf)      # 小 List 区
        f.write("### ANGLE hover_tree\n"); f.flush()
        sweep(hwnd, ((14, 374), (910, 550)), 10, sf)    # Tree 区
        f.write("### ANGLE hover_grid\n"); f.flush()
        sweep(hwnd, ((14, 590), (910, 790)), 6, sf)     # GridView 区
        f.write("### ANGLE hover_done\n"); f.flush()

        # A5 wheel：万行 List 与 GridView 深滚
        restore_guard(hwnd)
        f.write("### ANGLE wheel_list\n"); f.flush()
        deep_wheel(hwnd, ((14, 168), (910, 338)), 6, sf)
        f.write("### ANGLE wheel_grid\n"); f.flush()
        deep_wheel(hwnd, ((14, 590), (910, 790)), 6, sf)
        f.write("### ANGLE wheel_done\n"); f.flush()

        # A6 resize：两次改窗口尺寸（物理像素）
        restore_guard(hwnd)
        f.write("### ANGLE resize\n"); f.flush()
        for (w, h) in [(int(1500 * sf), int(1060 * sf)), (int(DESIGN_W * sf), int(DESIGN_H * sf))]:
            wr = RECT(); u32.GetWindowRect(hwnd, ctypes.byref(wr))
            u32.SetWindowPos(hwnd, 0, wr.left, wr.top, w, h, 0x0004)  # SW_NOZORDER
            time.sleep(2)
            restore_guard(hwnd)
        f.write("### ANGLE resize_done\n"); f.flush()
        time.sleep(2)

        cpu_end = cpu_seconds(proc.pid)
        f.write(f"### CPU {cpu_end}\n"); f.flush()
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            k32.TerminateProcess(int(proc._handle), 1)
        f.write(f"### DONE rc={proc.poll()}\n")


if __name__ == "__main__":
    main()
