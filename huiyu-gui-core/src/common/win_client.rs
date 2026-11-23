//! 窗口客户区**真实物理像素**查询（Windows）：客户区尺寸与当前光标落点。
//!
//! 存在理由（实测回归）：winit 0.30.13 在跨屏切换 DPI（主屏 200% → 扩展屏 100%）后，
//! `Window::inner_size()` 会滞后于 OS 真实客户区——实测在 3840×2034 的客户区上返回
//! 1920×1017（正好是真实值的一半）。若按它建渲染缓冲，pixmap 只有客户区一半，
//! present 时被 DWM 2× 拉伸，表现为「拖到扩展屏后整屏文字发虚、笔画变糊」。
//!
//! 但直接调 `GetClientRect` 也不够：该 API 的结果取决于**调用线程的 DPI 上下文**。
//! 实测（窗口位于 100% 扩展屏、客户区真值 1884×1001、系统 DPI 192 = 主屏 200%）：
//!
//! | 线程上下文 | GetClientRect |
//! |---|---|
//! | 进程自身（PMv2）/ PMv1 / UNAWARE | **1884×1001（真值）** |
//! | SYSTEM_AWARE | 3768×2002（×2，**反向虚拟化**） |
//!
//! **坑（实测回归）**：曾为绕开 winit 陈旧值把线程切到 `SYSTEM_AWARE`，结果在
//! 「主屏 200% + 扩展屏 100%」下拿到 2× 尺寸 —— 布局按 3768 计算，右侧 460px 诊断面板
//! 被挤到窗口外、波形区只画得下 6 个导联（用户反馈「放大后诊断啥都没了」）。原因是
//! SYSTEM_AWARE 语义下 Win32 会按 `系统DPI / 窗口DPI` 把客户区**放大**到系统 DPI 坐标。
//!
//! 正确做法：按**窗口自己的 DPI 感知上下文**取值（`GetWindowDpiAwarenessContext`）。
//! PMv2 窗口在该上下文下直接返回物理像素，跨屏、系统缩放怎么改都不失真。

/// 取指定 HWND 的客户区尺寸（**真实物理像素**）；失败返回 `None`。
///
/// 非 Windows 平台恒返回 `None`（调用方回退 winit），保持跨平台行为不变。
#[cfg(target_os = "windows")]
pub fn client_size(hwnd: isize) -> Option<(u32, u32)> {
    use std::ffi::c_void;

    if hwnd == 0 {
        return None;
    }

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }

    /// 运行期解析 user32 里的导出符号（旧系统缺符号时返回 None，行为同改前）。
    unsafe fn resolve(module: &str, name: &str) -> Option<*mut c_void> {
        let module_name: Vec<u16> = format!("{}\0", module).encode_utf16().collect();
        let handle = unsafe { LoadLibraryW(module_name.as_ptr()) };
        if handle.is_null() {
            return None;
        }
        let sym_name: Vec<u8> = format!("{}\0", name).into_bytes();
        let addr = unsafe { GetProcAddress(handle, sym_name.as_ptr()) };
        if addr.is_null() {
            None
        } else {
            Some(addr)
        }
    }

    // 线程 DPI 上下文切换：SetThreadDpiAwarenessContext / GetWindowDpiAwarenessContext 自
    // Win10 1607 起提供，运行期解析，避免旧系统因符号缺失导致 exe 加载失败。
    let set_ctx: Option<unsafe extern "system" fn(*mut c_void) -> *mut c_void> = unsafe {
        resolve("user32.dll", "SetThreadDpiAwarenessContext")
            .map(|addr| std::mem::transmute(addr))
    };
    let get_win_ctx: Option<unsafe extern "system" fn(isize) -> *mut c_void> = unsafe {
        resolve("user32.dll", "GetWindowDpiAwarenessContext")
            .map(|addr| std::mem::transmute(addr))
    };

    // 按**窗口自身**的 DPI 感知上下文取客户区（见模块头实测表）：PMv2 窗口在此上下文下
    // 直接得到物理像素。此前写死 SYSTEM_AWARE 会在「窗口 DPI ≠ 系统 DPI」时拿到
    // ×(系统DPI/96) 的反向虚拟化尺寸，把整页布局放大、右侧面板挤出屏幕。
    let win_ctx = get_win_ctx.and_then(|get| unsafe {
        let ctx = get(hwnd);
        if ctx.is_null() { None } else { Some(ctx) }
    });
    let prev = match (set_ctx, win_ctx) {
        (Some(set), Some(ctx)) => Some(unsafe { set(ctx) }),
        _ => None,
    };

    let mut r = Rect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: hwnd 来自 winit 窗口句柄；Rect 为合法 C 布局栈结构体。
    let ok = unsafe { GetClientRect(hwnd, &mut r) };

    // 还原调用方原有上下文（prev 为 NULL 时表示切换失败/不可用，无需还原）。
    if let (Some(set), Some(p)) = (set_ctx, prev) {
        if !p.is_null() {
            unsafe { set(p) };
        }
    }

    if ok == 0 {
        return None;
    }
    let w = (r.right - r.left).max(0) as u32;
    let h = (r.bottom - r.top).max(0) as u32;
    Some((w, h))
}

/// 非 Windows 平台无 Win32 客户区概念，恒 `None`。
#[cfg(not(target_os = "windows"))]
pub fn client_size(_hwnd: isize) -> Option<(u32, u32)> {
    None
}

/// 取**当前光标**落在指定 HWND 客户区内的物理像素坐标；失败返回 `None`。
///
/// 存在理由（OS 文件拖放「只能拖一次」的根因）：跨应用拖放期间鼠标被**源进程**（资源管理器）
/// 的 OLE 拖放循环捕获，目标窗口既不收 `WM_MOUSEMOVE`，winit 也就不发 `CursorMoved`，
/// 于是应用侧缓存的 `last_mouse_pos` 长期停留在「拖放前鼠标离开本窗口那一刻」的陈旧值上。
/// 拿它去命中 `drop-target` 就会时灵时不灵（第一次拖之前若刚好在窗口内动过鼠标则命中，
/// 之后每次拖放都落空）。`Window::cursor_position` 在本 winit 版本（0.30.13）并不存在，
/// 故直读 OS 现状：`GetCursorPos` 在 PMv2 进程里返回物理屏幕坐标，`ScreenToClient` 按
/// **窗口自身** DPI 上下文折算为客户区物理像素（与 [`client_size`] 同口径，无需切上下文）。
/// 调用方再按 DPI 折成逻辑像素以匹配组件坐标。
#[cfg(target_os = "windows")]
pub fn cursor_in_client(hwnd: isize) -> Option<(f32, f32)> {
    if hwnd == 0 {
        return None;
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    // 两个 API 自 Win2000 即存在于 user32，可直接静态链接（同 GetClientRect）。
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn ScreenToClient(hwnd: isize, point: *mut Point) -> i32;
    }

    let mut p = Point { x: 0, y: 0 };
    // SAFETY: Point 为合法 C 布局（两个 i32）的栈结构体；hwnd 来自 winit 窗口句柄。
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return None;
    }
    if unsafe { ScreenToClient(hwnd, &mut p) } == 0 {
        return None;
    }
    Some((p.x as f32, p.y as f32))
}

/// 非 Windows 平台无 Win32 光标 API，恒 `None`（调用方回退缓存鼠标位，行为同改前）。
#[cfg(not(target_os = "windows"))]
pub fn cursor_in_client(_hwnd: isize) -> Option<(f32, f32)> {
    None
}

/// 取**当前光标**在屏幕上的物理像素坐标；失败返回 `None`。
///
/// 存在理由（advice §55 建议 7）：独立窗（`display-mode: centered`）不该钉死在主屏 ——
/// 多屏机器上主窗拖到副屏时，居中窗会一律跳回主屏正中。缺的不是算式而是 **monitor 来源**，
/// 故以「光标所在显示器」作锚点（非模态独立窗的最低要求；模态窗理想应相对**父窗**所在显示器，
/// 但动态建窗的 pending 队列只带 `view_id`、拿不到父窗句柄 ⇒ 本批以光标显示器作等价达成并留开放项）。
/// `GetCursorPos` 在 PMv2 进程里直接返回物理屏幕坐标（与 [`cursor_in_client`] 同一 API，只是不做
/// `ScreenToClient` 折算），供 [`work_area_at`] 选显示器用。
#[cfg(target_os = "windows")]
pub fn cursor_screen_pos() -> Option<(i32, i32)> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    // GetCursorPos 自 Win2000 即存在于 user32，可直接静态链接（同 GetClientRect）。
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
    }
    let mut p = Point { x: 0, y: 0 };
    // SAFETY: Point 为合法 C 布局（两个 i32）的栈结构体。
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return None;
    }
    Some((p.x, p.y))
}

/// 非 Windows 平台无 Win32 光标 API，恒 `None`（调用方回落 winit 显示器，行为同改前）。
#[cfg(not(target_os = "windows"))]
pub fn cursor_screen_pos() -> Option<(i32, i32)> {
    None
}

/// 取**给定点所在显示器**的工作区矩形 `(left, top, right, bottom)`（物理像素）；失败返回 `None`。
///
/// 存在理由（advice §55 建议 2）：`display-mode: centered` 旧算式用 `monitor.size()`（**整屏**）居中，
/// 80px 任务栏带被当成可用空间 ⇒ 窗口底边必然吃进任务栏（实测查看器压 51px）。要扣任务栏就得取
/// **工作区**而非整屏。winit 0.30.13 无 `MonitorHandle::work_area()`（取证：全 `src` 搜不到 `work_area`），
/// 故平台侧自取：`MonitorFromPoint`（`MONITOR_DEFAULTTONEAREST`，光标越界时就近吸附）→ `GetMonitorInfoW`
/// 的 `rcWork`。比 `SPI_GETWORKAREA` 强的地方是**逐显示器**（后者只给主屏），与建议 7 的副屏锚点配套。
/// PMv2 进程里 `rcWork` 即物理像素，与 [`cursor_screen_pos`] / winit `outer_size` 同口径。
#[cfg(target_os = "windows")]
pub fn work_area_at(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    // MonitorFromPoint / GetMonitorInfoW 自 Win2000/XP 即存在于 user32，可静态链接。
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromPoint(pt: Point, flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(hmonitor: *mut c_void, info: *mut MonitorInfo) -> i32;
    }
    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    // SAFETY: 三个结构体均为合法 C 布局；HMONITOR 句柄只透传给 GetMonitorInfoW。
    let hmon = unsafe { MonitorFromPoint(Point { x, y }, MONITOR_DEFAULTTONEAREST) };
    if hmon.is_null() {
        return None;
    }
    let mut info = MonitorInfo {
        cb_size: std::mem::size_of::<MonitorInfo>() as u32,
        rc_monitor: Rect { left: 0, top: 0, right: 0, bottom: 0 },
        rc_work: Rect { left: 0, top: 0, right: 0, bottom: 0 },
        dw_flags: 0,
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info) } == 0 {
        return None;
    }
    let r = info.rc_work;
    Some((r.left, r.top, r.right, r.bottom))
}

/// 非 Windows 平台无 Win32 监视器 API，恒 `None`（调用方回落 winit 显示器整屏矩形，行为同改前）。
#[cfg(not(target_os = "windows"))]
pub fn work_area_at(_x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
    None
}

/// 取窗口原生句柄（Windows 为 HWND，其它平台恒 0）。
///
/// 建窗时调用一次并缓存：顶层窗口句柄生命周期内不变，可避开运行期
/// `window_handle()` 在跨屏 DPI 切换瞬间的短暂失败（见 [`client_size`] 模块注释）。
pub fn hwnd_of<W: raw_window_handle::HasWindowHandle>(window: &W) -> isize {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::RawWindowHandle;
        if let Ok(handle) = window.window_handle() {
            if let RawWindowHandle::Win32(w32) = handle.as_raw() {
                return w32.hwnd.get() as isize;
            }
        }
    }
    let _ = window;
    0
}
