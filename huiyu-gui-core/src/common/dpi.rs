use winit::window::Window;
use winit::monitor::MonitorHandle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dpi {
    pub scale_factor: f64,
    pub base_dpi: f32,
    pub effective_dpi: f32,
}

#[cfg(target_os = "windows")]
mod windows_raw_dpi {
    use std::ffi::c_void;

    type HMONITOR = *mut c_void;
    type HWND = *mut c_void;
    type UINT = u32;
    type HRESULT = i32;

    const MONITOR_DEFAULTTONEAREST: UINT = 2;
    const MDT_RAW_DPI: UINT = 2;
    const MDT_EFFECTIVE_DPI: UINT = 0;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromWindow(hwnd: HWND, dwFlags: UINT) -> HMONITOR;
    }

    #[link(name = "shcore")]
    unsafe extern "system" {
        fn GetDpiForMonitor(hmonitor: HMONITOR, dpiType: UINT, dpiX: *mut UINT, dpiY: *mut UINT) -> HRESULT;
    }

    pub fn get_raw_dpi_for_hwnd(hwnd: *mut c_void) -> Option<f32> {
        unsafe {
            let hmonitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if hmonitor.is_null() {
                tracing::warn!("MonitorFromWindow returned null");
                return None;
            }

            let mut raw_x: UINT = 0;
            let mut raw_y: UINT = 0;
            let raw_result = GetDpiForMonitor(hmonitor, MDT_RAW_DPI, &mut raw_x, &mut raw_y);

            let mut eff_x: UINT = 0;
            let mut eff_y: UINT = 0;
            let eff_result = GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut eff_x, &mut eff_y);

            tracing::info!(
                "GetDpiForMonitor: raw=({},{}) result={}, effective=({},{}) result={}",
                raw_x, raw_y, raw_result, eff_x, eff_y, eff_result
            );

            if raw_result >= 0 && raw_x > 0 {
                Some(raw_x as f32)
            } else {
                None
            }
        }
    }
}

impl Dpi {
    pub const BASE_DPI_WINDOWS: f32 = 96.0;
    pub const BASE_DPI_MACOS: f32 = 72.0;
    pub const BASE_DPI_LINUX: f32 = 96.0;

    pub fn from_window(window: &Window) -> Self {
        let scale_factor = window.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let system_dpi = (scale_factor as f32) * base_dpi;

        let raw_dpi = Self::get_raw_dpi_from_window(window);
        tracing::info!(
            "Dpi::from_window: scale_factor={}, system_dpi={}, raw_dpi={:?}",
            scale_factor, system_dpi, raw_dpi
        );

        let effective_dpi = if let Some(raw) = raw_dpi {
            if (raw - system_dpi).abs() > 1.0 {
                tracing::info!("Using raw DPI {} (differs from system DPI {})", raw, system_dpi);
                raw
            } else {
                tracing::info!("Raw DPI {} same as system DPI, using resolution-based estimation", raw);
                Self::estimate_physical_dpi_from_window(window, system_dpi)
            }
        } else {
            tracing::info!("Raw DPI not available, using resolution-based estimation");
            Self::estimate_physical_dpi_from_window(window, system_dpi)
        };

        tracing::info!("Final effective_dpi={}", effective_dpi);

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    pub fn from_monitor(monitor: &MonitorHandle) -> Self {
        let scale_factor = monitor.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let system_dpi = (scale_factor as f32) * base_dpi;

        let effective_dpi = Self::estimate_physical_dpi_from_monitor(monitor, system_dpi);
        tracing::info!(
            "Dpi::from_monitor: scale_factor={}, system_dpi={}, estimated effective_dpi={}",
            scale_factor, system_dpi, effective_dpi
        );

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    pub fn from_scale_factor(scale_factor: f64) -> Self {
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    fn estimate_physical_dpi_from_window(window: &Window, system_dpi: f32) -> f32 {
        if let Some(monitor) = window.current_monitor() {
            Self::estimate_physical_dpi_from_monitor(&monitor, system_dpi)
        } else {
            system_dpi
        }
    }

    fn estimate_physical_dpi_from_monitor(monitor: &MonitorHandle, system_dpi: f32) -> f32 {
        let size = monitor.size();
        if size.width == 0 || size.height == 0 {
            return system_dpi;
        }

        let diag_pixels = ((size.width as f64).powi(2) + (size.height as f64).powi(2)).sqrt();
        let scale_factor = monitor.scale_factor();

        let assumed_inches = if diag_pixels > 3400.0 { 15.6 }
            else if diag_pixels > 2800.0 { 17.0 }
            else if diag_pixels > 2200.0 { 24.0 }
            else if diag_pixels > 1700.0 { 27.0 }
            else { 32.0 };
        let physical_dpi = diag_pixels / assumed_inches;

        tracing::info!(
            "estimate_physical_dpi: resolution={}x{}, diag_pixels={:.0}, scale_factor={:.1}, system_dpi={:.0}, assumed_inches={:.1}, physical_dpi={:.1}",
            size.width, size.height, diag_pixels, scale_factor, system_dpi, assumed_inches, physical_dpi
        );

        physical_dpi as f32
    }

    #[cfg(target_os = "windows")]
    fn get_raw_dpi_from_window(window: &Window) -> Option<f32> {
        use raw_window_handle::HasWindowHandle;
        let handle = window.window_handle().ok()?;
        let raw = handle.as_raw();
        match raw {
            raw_window_handle::RawWindowHandle::Win32(win32_handle) => {
                let hwnd = win32_handle.hwnd.get() as *mut std::ffi::c_void;
                windows_raw_dpi::get_raw_dpi_for_hwnd(hwnd)
            }
            _ => None,
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn get_raw_dpi_from_window(_window: &Window) -> Option<f32> {
        None
    }

    fn get_base_dpi() -> f32 {
        #[cfg(target_os = "windows")]
        {
            Self::BASE_DPI_WINDOWS
        }
        #[cfg(target_os = "macos")]
        {
            Self::BASE_DPI_MACOS
        }
        #[cfg(target_os = "linux")]
        {
            Self::BASE_DPI_LINUX
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            Self::BASE_DPI_WINDOWS
        }
    }

    pub fn scale(&self, value: f32) -> f32 {
        value * self.scale_factor as f32
    }

    pub fn scale_value(&self, value: f64) -> f64 {
        value * self.scale_factor
    }

    pub fn unscale(&self, value: f32) -> f32 {
        value / self.scale_factor as f32
    }

    pub fn convert_px(&self, value: f32) -> f32 {
        value * self.effective_dpi / 96.0
    }

    pub fn convert_hx(&self, value: f32) -> f32 {
        value * self.effective_dpi / 96.0
    }

    pub fn convert_dp(&self, value: f32) -> f32 {
        value * self.effective_dpi / 160.0
    }

    pub fn convert_pt(&self, value: f32) -> f32 {
        value * self.effective_dpi / 72.0
    }

    pub fn convert_with_unit(&self, value: f32, unit: Option<&str>) -> f32 {
        match unit {
            Some("px") => self.convert_px(value),
            Some("hx") => self.convert_hx(value),
            Some("dp") => self.convert_dp(value),
            Some("pt") => self.convert_pt(value),
            _ => value * self.effective_dpi / 96.0,
        }
    }
}

impl Default for Dpi {
    fn default() -> Self {
        Self::from_scale_factor(1.0)
    }
}
