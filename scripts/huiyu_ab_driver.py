# -*- coding: utf-8 -*-
"""真机 A/B 驱动 v3（消息注入版）：
启动 example → PostMessage WM_LBUTTONDOWN 点击「开始五段滚动采样」→ 等自动滚动
→ PostMessage WM_MOUSEMOVE 扫掠 List/Tree 区（hover）→ 杀进程。
不经真实光标，不受窗口 z 序 / 前台 / 最小化影响，也不扰动宿主桌面。
用法: python huiyu_ab_driver.py <exe_path> <stdout_log> <phase_tag>
"""
import ctypes, os, subprocess, sys, time

u32 = ctypes.windll.user32

try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    u32.SetProcessDPIAware()

DESIGN_W, DESIGN_H = 1400.0, 980.0
WM_MOUSEMOVE = 0x0200
WM_LBUTTONDOWN = 0x0201
WM_LBUTTONUP = 0x0202

class RECT(ctypes.Structure):
    _fields_ = [("left", ctypes.c_long), ("top", ctypes.c_long),
                ("right", ctypes.c_long), ("bottom", ctypes.c_long)]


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
    """逻辑坐标 → 物理客户区坐标 → WM_MOUSEMOVE（lParam: y<<16 | x）。"""
    px, py = int(lx * sf), int(ly * sf)
    u32.PostMessageW(hwnd, WM_MOUSEMOVE, 0, (py << 16) | (px & 0xFFFF))


def post_click(hwnd, lx, ly, sf):
    # 关键：MouseInput 处理器读的是 app.last_mouse_pos（最近一次 CursorMoved），
    # 不是按钮消息的 lParam ⇒ 必须先发一条 WM_MOUSEMOVE 把位置送进去，再发按下/抬起。
    post_move(hwnd, lx, ly, sf)
    time.sleep(0.05)
    px, py = int(lx * sf), int(ly * sf)
    lp = (py << 16) | (px & 0xFFFF)
    u32.PostMessageW(hwnd, WM_LBUTTONDOWN, 1, lp)  # MK_LBUTTON
    time.sleep(0.05)
    u32.PostMessageW(hwnd, WM_LBUTTONUP, 0, lp)


def sweep(hwnd, rect, seconds, sf):
    """逻辑坐标矩形内 Z 字形扫掠（每点一个 WM_MOUSEMOVE）。"""
    (l, t), (r, b) = rect
    deadline = time.time() + seconds
    while time.time() < deadline:
        for ly in range(t, b, 11):          # 逻辑 11px ≈ 物理 22px 步进
            for lx in range(l, r, 18):      # 逻辑 18px ≈ 物理 36px
                post_move(hwnd, lx, ly, sf)
                time.sleep(0.010)
            for lx in range(r, l, -18):
                post_move(hwnd, lx, ly, sf)
                time.sleep(0.010)


def main():
    exe, log_path, tag = sys.argv[1], sys.argv[2], sys.argv[3]
    env = dict(os.environ)
    env["HYGUI_PERF"] = "1"
    with open(log_path, "w", encoding="utf-8", errors="replace") as f:
        f.write(f"### PHASE {tag} EXE {exe} START {time.strftime('%H:%M:%S')}\n")
        f.flush()
        proc = subprocess.Popen(
            [exe, "--hy-start-view=ui/ac/m93_perf_probe"],
            stdout=f, stderr=subprocess.STDOUT, env=env, cwd=os.path.dirname(exe))
        time.sleep(8)
        wins = find_window_for_pid(proc.pid)
        if not wins:
            f.write(f"### WINDOW NOT FOUND pid={proc.pid}\n")
            f.flush(); proc.terminate(); return
        hwnd, title = wins[0]
        cr = RECT(); u32.GetClientRect(hwnd, ctypes.byref(cr))
        cw = cr.right - cr.left
        sf = cw / DESIGN_W
        f.write(f"### WINDOW {title} client={cw}x{cr.bottom-cr.top} sf={sf:.3f}\n")
        f.flush()

        # 1) 点击「开始五段滚动采样」：pp_sweep 实测落位 (12,815)-(202,849)，中心 (107,832)
        post_click(hwnd, 107, 832, sf)
        f.write("### CLICK start_sweep\n"); f.flush()
        time.sleep(14)  # 五段 40帧×33ms×5 ≈ 6.6s + 长尾余量

        # 2) hover 扫掠（客户区逻辑坐标）
        f.write("### HOVER LIST\n"); f.flush()
        sweep(hwnd, ((14, 42), (910, 338)), 8, sf)     # List 区 (12,38)-(904,340)
        f.write("### HOVER TREE\n"); f.flush()
        sweep(hwnd, ((14, 374), (910, 550)), 16, sf)   # Tree 区 (12,372)-(904,552)
        f.write("### HOVER SWEEP DONE\n"); f.flush()
        time.sleep(2)
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            ctypes.windll.kernel32.TerminateProcess(int(proc._handle), 1)
        f.write(f"### DONE rc={proc.poll()}\n")


if __name__ == "__main__":
    main()
