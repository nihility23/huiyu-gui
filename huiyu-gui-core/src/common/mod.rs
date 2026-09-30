//! 通用工具模块
//! 
//! 提供跨模块使用的通用工具和类型定义，包括：
//! - `dpi`：DPI 缩放与单位转换
//! - `dpi_awareness`：进程 DPI 感知声明（Windows）
//! - `global`：全局枚举类型（如鼠标按钮）

pub mod global;
pub mod dpi;
pub mod dpi_awareness;
