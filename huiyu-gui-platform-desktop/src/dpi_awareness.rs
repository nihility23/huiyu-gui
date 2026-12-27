//! 进程 DPI 感知声明模块（自 huiyu-gui-core `common/dpi_awareness.rs` 整体迁入）。
//!
//! ⚠ 与 huiyu-gui-platform-android 的同名文件同源：android 成员内该模块为 no-op
//! （Windows API 与 Android 无关），本成员保留完整 Windows 实现。
//!
//! Windows 下若进程未显式声明 DPI 感知，系统会以「位图拉伸（DPI
//! virtualization）」方式运行应用：应用按 96dpi 逻辑分辨率渲染，再由
//! DWM 整体放大到物理屏幕。在 150%/200% 缩放屏上，这会让窗口（尤其
//! 是最大化后铺满整屏时）的文字发虚、边缘模糊。
//!
//! winit 0.30 默认 `dpi_aware = false`，不会主动声明进程感知；本工程也
//! 未附带 application manifest。因此必须在创建任何窗口/线程之前，主动把
//! 进程声明为 Per-Monitor V2 感知。声明后 `GetDpiForWindow` 返回真实 DPI、
//! winit 报告的 scale_factor 即为真实缩放（200% 屏为 2.0），渲染缓冲区按
//! 物理像素构建、文字按物理字号光栅化，画面恢复原生清晰度。
//!
//! 声明时机至关重要：Windows 下「进程默认 DPI 上下文」只影响其之后新建的
//! 线程，若在 tokio 工作线程 / winit 事件循环线程已创建之后才声明，那些线程
//! 仍停留在 unaware 上下文，其窗口随之被系统虚拟化。故用 `#[ctor]` 在 CRT
//! 启动阶段（main 之前、任何线程/窗口都不存在时）执行。非 Windows 平台为空实现。

/// CRT 启动阶段自动声明 DPI 感知，确保先于 tokio 工作线程与 winit 事件循环线程创建。
#[cfg(target_os = "windows")]
#[ctor::ctor(unsafe)]
fn init_dpi_aware_on_startup() {
    set_process_dpi_aware();
}

/// 查询指定窗口当前真实 DPI，返回缩放因子（dpi / 96.0）；非 Windows 或取不到返回 `None`。
///
/// 存在理由（实测根因）：winit 0.30.13 在跨屏（主屏 200% → 扩展屏 100%）拖拽时，OS 层
/// Per-Monitor V2 已生效（`GetDpiForWindow` 正确返回 96），但 winit **既不派发
/// `ScaleFactorChanged`、其 `Window::scale_factor()` 也停留在建窗时（主屏）的 2.0**。
/// 若沿用 winit 的陈旧 scale 去反推逻辑尺寸并按其放大渲染，界面会在 100% 屏上翻倍变大
/// 且稳态不纠正。故在每次 `Resized`（跨屏必伴随物理尺寸变化）时以本函数取权威 DPI，
/// 重设 `Window::scale_factor` 与渲染缩放，绕开 winit 的失灵路径。
///
/// 与 `set_process_dpi_aware` 同源：`GetDpiForWindow` 自 Win10 1607 起提供，为避免旧系统
/// 因符号缺失导致整个 exe 加载失败，运行期 `LoadLibraryW + GetProcAddress` 解析；取不到
/// 返回 `None`，调用方回退到 winit 的 `scale_factor()`。
#[cfg(target_os = "windows")]
pub fn window_dpi_scale(hwnd: isize) -> Option<f32> {
    use std::ffi::c_void;
    if hwnd == 0 {
        return None;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
    }
    unsafe {
        let module_name: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        let user32 = LoadLibraryW(module_name.as_ptr());
        if user32.is_null() {
            return None;
        }
        let addr = GetProcAddress(user32, c"GetDpiForWindow".as_ptr());
        if addr.is_null() {
            return None;
        }
        type GetDpi = unsafe extern "system" fn(isize) -> u32;
        let get_dpi: GetDpi = std::mem::transmute(addr);
        let dpi = get_dpi(hwnd);
        if dpi == 0 {
            None
        } else {
            Some(dpi as f32 / 96.0)
        }
    }
}

/// 非 Windows 平台无 Windows DPI API，恒返回 `None`（调用方回退 winit scale_factor）。
#[cfg(not(target_os = "windows"))]
pub fn window_dpi_scale(_hwnd: isize) -> Option<f32> {
    None
}

/// 在 Windows 上声明进程为 Per-Monitor V2 DPI 感知；其他平台无操作。
///
/// 幂等：若感知上下文已被（如宿主程序的 manifest）设定，底层 API 会返回失败，
/// 此时尊重既有设置、静默跳过即可。
pub fn set_process_dpi_aware() {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::c_void;
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 的定义为 ((DPI_AWARENESS_CONTEXT)-4)，
        // 其旧版回退 DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE 为 -3。
        const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = -4isize as *mut c_void;
        const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE: *mut c_void = -3isize as *mut c_void;

        #[link(name = "user32")]
        unsafe extern "system" {
            fn SetProcessDPIAware() -> i32;
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn LoadLibraryW(name: *const u16) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
        }

        unsafe {
            // SetProcessDpiAwarenessContext 自 Win10 1703 起提供。为避免在更旧系统上因
            // 符号缺失导致整个可执行文件加载失败，这里通过 LoadLibraryW + GetProcAddress
            // 运行期解析（LoadLibraryW 可确保 user32 已映射，GetModuleHandleW 则可能返回
            // NULL）；拿不到则逐级回退到 SetProcessDpiAwareness / SetProcessDPIAware。
            let module_name: Vec<u16> = "user32.dll\0".encode_utf16().collect();
            let user32 = LoadLibraryW(module_name.as_ptr());
            let ctx_name = c"SetProcessDpiAwarenessContext".as_ptr();
            let addr = if user32.is_null() {
                std::ptr::null_mut()
            } else {
                GetProcAddress(user32, ctx_name)
            };

            let mut declared = false;
            if !addr.is_null() {
                type SetCtx = unsafe extern "system" fn(*mut c_void) -> i32;
                let set_ctx: SetCtx = std::mem::transmute(addr);
                // 先试 Per-Monitor V2，失败再退回到旧的 Per-Monitor（V1）。
                declared = set_ctx(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) != 0
                    || set_ctx(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE) != 0;
            }

            if !declared {
                // 更旧的 Win10 之前的系统：至少声明 System DPI 感知，避免完全 unaware
                // 的位图拉伸。若感知已被外部设定，此调用同样无害地返回 FALSE。
                SetProcessDPIAware();
            }
        }
    }
}
