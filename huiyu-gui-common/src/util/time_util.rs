//! # 时间处理工具
//!
//! 提供获取当前系统时间和格式化时间的功能，支持毫秒/微秒/纳秒精度的时间戳获取。

use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local};

/// 获取当前时间戳（毫秒精度），等同于 [`get_current_time_millis`]
///
/// 返回自 UNIX 纪元（1970-01-01 00:00:00 UTC）以来的毫秒数
pub fn get_current_timestamp() -> u128 {
    get_current_time_millis()
}

/// 获取当前时间的毫秒级时间戳
///
/// 返回自 UNIX 纪元以来的毫秒数（u128 类型，避免溢出）
pub fn get_current_time_millis() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_millis()
}

/// 获取当前时间的微秒级时间戳
///
/// 返回自 UNIX 纪元以来的微秒数（u128 类型，避免溢出）
pub fn get_current_time_micros() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_micros()
}

/// 获取当前时间的纳秒级时间戳
///
/// 返回自 UNIX 纪元以来的纳秒数（u128 类型，避免溢出）
pub fn get_current_time_nanos() -> u128 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!");

    duration.as_nanos()
}

/// 将本地日期时间格式化为标准时间字符串
///
/// 格式：`YYYY-MM-DD HH:MM:SS`（如 2024-01-15 10:30:45）
///
/// # 参数
/// - `time`: 本地时区的 DateTime 引用
pub fn format_time_normal(time : &DateTime<Local>) -> String {
    Local::now();
    time.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 将本地日期时间格式化为纯日期字符串
///
/// 格式：`YYYY-MM-DD`（如 2024-01-15）
///
/// # 参数
/// - `time`: 本地时区的 DateTime 引用
pub fn format_time_date(time : &DateTime<Local>) -> String {
    Local::now();
    time.format("%Y-%m-%d").to_string()
}

/// 使用自定义格式字符串格式化本地日期时间
///
/// # 参数
/// - `time`: 本地时区的 DateTime 引用
/// - `format`: chrono 兼容的格式化模式字符串（如 `"%Y-%m-%d %H:%M:%S"`）
pub fn format_time(time : &DateTime<Local>, format : &str) -> String {
    Local::now();
    time.format(format).to_string()
}
