use winit::window::Window;
use winit::monitor::MonitorHandle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dpi {
    pub scale_factor: f64,
    pub base_dpi: f32,
    pub effective_dpi: f32,
}

impl Dpi {
    pub const BASE_DPI_WINDOWS: f32 = 96.0;
    pub const BASE_DPI_MACOS: f32 = 72.0;
    pub const BASE_DPI_LINUX: f32 = 96.0;

    pub fn from_window(window: &Window) -> Self {
        let scale_factor = window.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        tracing::info!(
            "Dpi::from_window: scale_factor={}, effective_dpi={}",
            scale_factor, effective_dpi
        );

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    pub fn from_monitor(monitor: &MonitorHandle) -> Self {
        let scale_factor = monitor.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        tracing::info!(
            "Dpi::from_monitor: scale_factor={}, effective_dpi={}",
            scale_factor, effective_dpi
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
