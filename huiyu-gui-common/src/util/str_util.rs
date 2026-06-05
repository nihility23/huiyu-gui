//! # 字符串处理工具
//!
//! 提供字符串相关的判断和验证功能，主要用于数值格式检查。

/// 判断字符串是否为有效的整数表示
///
/// 支持以 `+` 或 `-` 开头的有符号整数字符串，
/// 去除符号位后验证剩余部分是否全部为数字字符。
///
/// # 参数
/// - `s`: 待检查的字符串切片
///
/// # 返回值
/// 如果字符串是合法的整数格式则返回 `true`，否则返回 `false`
pub fn is_number(s: &str) -> bool {
    if s.starts_with("+") || s.starts_with("-") {
        return is_all_digits(&s[1..])
    }
    is_all_digits(s)
}

pub fn is_all_digits(s: &str) -> bool {
    if s.is_empty() { return false;};
    s.chars().all(|c| c.is_digit(10))
}