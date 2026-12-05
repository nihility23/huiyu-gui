# -*- coding: utf-8 -*-
"""D4 评估探针：真实光标入窗后，合成扫掠 List / Tree / GridView，
采集各控件 hover 增量帧的 present.surface damage 形态与成本。
Tree 带 C3 钩子（dirty_region_hint），List/GridView 没有 —— 同机对照。

用法: python d4_hover_probe.py <exe> <log>
"""
import ctypes, os, subprocess, sys, time
from datetime import datetime, timezone

u32 = ctypes.windll.user32
k32 = ctypes.windll.kernel32

try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    u32.SetProcessDPIAware()

DESIGN_W, DESIGN_H = 1400.0, 980.0
WM_MOUSEMOVE = 0x0200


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


def sweep(hwnd, rect, seconds, sf, step=4.0, hz=0.01):
    """水平往返扫掠矩形区（与 v4 驱动 hover 角度同口径）。"""
    (l, t), (r, b) = rect
    deadline = time.time() + seconds
    x, direction = l, 1
    while time.time() < deadline:
        y = t + ((x - l) * (b - t) / max(1.0, (r - l))) if r > l else t
        post_move(hwnd, x, y, sf)
        x += step * direction
        if x >= r:
            x, direction = r, -1
        elif x <= l:
            x, direction = l, 1
        time.sleep(hz)


def main():
    exe, log_path = sys.argv[1], sys.argv[2]
    env = dict(os.environ)
    env["HYGUI_PERF"] = "1"
    env["HYGUI_CURSOR_ENTER_DEDUP_MS"] = os.environ.get("PROBE_DEDUP_MS", "200")
    with open(log_path, "w", encoding="utf-8", errors="replace") as f:
        proc = subprocess.Popen([exe, "--hy-start-view=ui/ac/m93_perf_probe"],
                                stdout=f, stderr=subprocess.STDOUT, env=env,
                                cwd=os.path.dirname(exe))
        time.sleep(6)
        wins = find_window_for_pid(proc.pid)
        if not wins:
            f.write(f"### WINDOW NOT FOUND pid={proc.pid}\n")
            proc.terminate()
            return
        hwnd, title = wins[0]
        cr = RECT()
        u32.GetClientRect(hwnd, ctypes.byref(cr))
        sf = (cr.right - cr.left) / DESIGN_W
        f.write(f"### WINDOW {title} sf={sf:.3f}\n")

        # 窗口置顶，确保真实光标命中本窗口客户区（否则 winit 判"不在窗内"，
        # 每条合成 move 都触发 entered→leave 循环——handler.rs 注释场景①）。
        u32.SetWindowPos(hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_TOPMOST, NOMOVE|NOSIZE
        # 真实光标放进客户区空白处（设计坐标 1150,900：按钮区以下、无交互控件）。
        pt = POINT()
        u32.ClientToScreen(hwnd, ctypes.byref(pt))
        real_x = pt.x + int(1150 * sf)
        real_y = pt.y + int(900 * sf)
        u32.SetCursorPos(real_x, real_y)
        time.sleep(1)  # 让真实 entered 的那次全帧放完

        f.write(f"### ANGLE hover_list {datetime.now(timezone.utc).isoformat()}\n")
        sweep(hwnd, ((14, 42), (910, 138)), 6, sf)
        f.write(f"### ANGLE hover_tree {datetime.now(timezone.utc).isoformat()}\n")
        sweep(hwnd, ((14, 374), (910, 550)), 10, sf)
        f.write(f"### ANGLE hover_grid {datetime.now(timezone.utc).isoformat()}\n")
        sweep(hwnd, ((14, 590), (910, 790)), 6, sf)
        f.write(f"### ANGLE hover_done {datetime.now(timezone.utc).isoformat()}\n")

        time.sleep(1)
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            k32.TerminateProcess(int(proc._handle), 1)
        f.write(f"### DONE rc={proc.poll()}\n")


if __name__ == "__main__":
    main()
