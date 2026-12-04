# -*- coding: utf-8 -*-
"""窗口状态探针：启动 base.exe，枚举其窗口的 rect/cloak/最小化/显示器归属，并截窗口矩形图。"""
import ctypes, subprocess, sys, time, os

u32 = ctypes.windll.user32
dwm = ctypes.windll.dwmapi
try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    u32.SetProcessDPIAware()

class RECT(ctypes.Structure):
    _fields_ = [("left", ctypes.c_long), ("top", ctypes.c_long),
                ("right", ctypes.c_long), ("bottom", ctypes.c_long)]

def find_windows_for_pid(pid):
    out = []
    @ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
    def cb(hwnd, _l):
        wpid = ctypes.c_ulong(0)
        u32.GetWindowThreadProcessId(hwnd, ctypes.byref(wpid))
        if wpid.value == pid and u32.IsWindowVisible(hwnd):
            out.append(hwnd)
        return True
    u32.EnumWindows(cb, None)
    return out

def describe(hwnd):
    buf = ctypes.create_unicode_buffer(256)
    u32.GetWindowTextW(hwnd, buf, 256)
    r = RECT(); u32.GetWindowRect(hwnd, ctypes.byref(r))
    cloaked = ctypes.c_uint(0)
    dwm.DwmGetWindowAttribute(ctypes.c_void_p(hwnd), 14, ctypes.byref(cloaked), 4)  # DWMWA_CLOAKED
    mi = ctypes.c_ulong(0); u32.GetMonitorInfoW  # noqa
    hmon = u32.MonitorFromWindow(hwnd, 2)  # MONITOR_DEFAULTTONEAREST
    return dict(title=buf.value, rect=(r.left, r.top, r.right, r.bottom),
                iconic=bool(u32.IsIconic(hwnd)), cloaked=cloaked.value, hmon=hmon)

exe = sys.argv[1]
env = dict(os.environ); env["HYGUI_PERF"] = "1"
logf = open(r"C:\Users\Administrator\AppData\Local\Temp\huiyu_ab\probe.log", "w", encoding="utf-8")
proc = subprocess.Popen([exe, "--hy-start-view=ui/ac/m93_perf_probe"],
                        stdout=logf, stderr=subprocess.STDOUT, env=env, cwd=os.path.dirname(exe))
time.sleep(8)
for hwnd in find_windows_for_pid(proc.pid):
    d = describe(hwnd)
    print(hwnd, d)
    from PIL import ImageGrab
    l, t, r_, b = d["rect"]
    img = ImageGrab.grab(bbox=(max(0, l), max(0, t), r_, b))
    img.save(r"C:\Users\Administrator\AppData\Local\Temp\huiyu_ab\probe_win.png")
    print("shot size", img.size)
# 显示器枚举
monitors = []
@ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(RECT), ctypes.c_void_p)
def moncb(hmon, _dc, rect, _d):
    monitors.append((hmon, (rect.left, rect.top, rect.right, rect.bottom)))
    return True
u32.EnumDisplayMonitors(None, None, moncb, None)
print("monitors:", monitors)
print("SM_CXSCREEN", u32.GetSystemMetrics(0), "SM_CXVIRTUAL", u32.GetSystemMetrics(76), "X virtual origin", u32.GetSystemMetrics(76+1) if False else u32.GetSystemMetrics(77))
proc.terminate()
