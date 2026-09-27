//! DPI（每英寸点数）处理模块
//! 
//! 提供跨平台的 DPI 缩放功能，用于在不同分辨率和缩放比例下
//! 正确计算 UI 元素的物理尺寸。支持从窗口或显示器获取 DPI 信息，
//! 并提供多种单位（px、hx、dp、pt）之间的转换。

use winit::window::Window;
use winit::monitor::MonitorHandle;

/// DPI（每英寸点数）信息结构体
/// 
/// 封装了与显示缩放相关的所有参数，包括缩放因子、基础 DPI 和有效 DPI。
/// 用于在逻辑像素和物理像素之间进行转换。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dpi {
    /// 缩放因子（由操作系统提供，如 1.0、1.5、2.0 等）
    pub scale_factor: f64,
    /// 基础 DPI 值（Windows/macOS/Linux 各不相同）
    pub base_dpi: f32,
    /// 有效 DPI 值（= scale_factor × base_dpi）
    pub effective_dpi: f32,
}

impl Dpi {
    /// Windows 平台的基础 DPI 值
    pub const BASE_DPI_WINDOWS: f32 = 96.0;
    /// macOS 平台的基础 DPI 值
    pub const BASE_DPI_MACOS: f32 = 72.0;
    /// Linux 平台的基础 DPI 值
    pub const BASE_DPI_LINUX: f32 = 96.0;

    /// 从窗口句柄创建 DPI 实例，自动获取缩放因子并计算有效 DPI
    pub fn from_window(window: &Window) -> Self {
        let scale_factor = window.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        tracing::debug!(
            "Dpi::from_window: scale_factor={}, effective_dpi={}",
            scale_factor, effective_dpi
        );

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    /// 从显示器句柄创建 DPI 实例
    pub fn from_monitor(monitor: &MonitorHandle) -> Self {
        let scale_factor = monitor.scale_factor();
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        tracing::debug!(
            "Dpi::from_monitor: scale_factor={}, effective_dpi={}",
            scale_factor, effective_dpi
        );

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    /// 从指定的缩放因子创建 DPI 实例（用于测试或手动指定 DPI）
    pub fn from_scale_factor(scale_factor: f64) -> Self {
        let base_dpi = Self::get_base_dpi();
        let effective_dpi = (scale_factor as f32) * base_dpi;

        Self {
            scale_factor,
            base_dpi,
            effective_dpi,
        }
    }

    /// 根据当前编译目标平台获取对应的基础 DPI 值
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

    /// 将逻辑像素值按缩放因子放大（f32 版本）
    pub fn scale(&self, value: f32) -> f32 {
        value * self.scale_factor as f32
    }

    /// 将逻辑像素值按缩放因子放大（f64 版本）
    pub fn scale_value(&self, value: f64) -> f64 {
        value * self.scale_factor
    }

    /// 将物理像素值按缩放因子缩小为逻辑像素（f32 版本）
    pub fn unscale(&self, value: f32) -> f32 {
        value / self.scale_factor as f32
    }

    /// 将像素（px）单位值转换为物理像素（基于 96 DPI）
    pub fn convert_px(&self, value: f32) -> f32 {
        value * self.effective_dpi / 96.0
    }

    /// 将水平像素（hx）单位值转换为物理像素
    pub fn convert_hx(&self, value: f32) -> f32 {
        value * self.effective_dpi / 96.0
    }

    /// 将设备独立像素（dp）单位值转换为物理像素（基于 160 DPI，Android 风格）
    pub fn convert_dp(&self, value: f32) -> f32 {
        value * self.effective_dpi / 160.0
    }

    /// 将点（pt）单位值转换为物理像素（基于 72 DPI，印刷标准）
    pub fn convert_pt(&self, value: f32) -> f32 {
        value * self.effective_dpi / 72.0
    }

    /// 根据指定的单位字符串（px/hx/dp/pt）将值转换为物理像素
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

/// 默认 DPI 实现：使用缩放因子 1.0（无缩放）
impl Default for Dpi {
    fn default() -> Self {
        Self::from_scale_factor(1.0)
    }
}
