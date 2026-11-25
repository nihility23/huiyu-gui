//! 属性字符串解析工具
//!
//! 供 [`BindableWidget`] 派生宏生成的 `set_bound_attr` 在运行时把 `{{}}` 绑定解析出的
//! 字符串值回填到组件的强类型字段。各类型解析集中于此，避免逐组件重复实现，
//! 也保证与构建期 [`crate::ui::builder`] 的解析语义一致。

/// 解析浮点属性值：剥离 DSL 单位后缀（`px`/`hx`/`dp`/`pt`/`xh`）与首尾空白后转 f32。
///
/// 绑定值来自模型字段的 `to_string`，通常是纯数字；但为兼容用户把带单位的字面量
/// 经模板传入（如 `"24px"`），这里统一做一次单位剥离。
pub fn parse_f32(value: &str) -> Option<f32> {
    let s = strip_unit(value);
    s.parse::<f32>().ok()
}

/// 解析整数属性值：剥离单位后先按 f64 再取整，兼容 `"3"` 与 `"3.0"` 两种写法。
pub fn parse_i64(value: &str) -> Option<i64> {
    let s = strip_unit(value);
    if let Ok(i) = s.parse::<i64>() {
        return Some(i);
    }
    s.parse::<f64>().ok().map(|f| f.round() as i64)
}

/// 解析布尔属性值：`"true"`/`"1"`/`"yes"` 为真，其余为假。
pub fn parse_bool(value: &str) -> bool {
    matches!(value.trim().to_lowercase().as_str(), "true" | "1" | "yes")
}

/// 解析 CSS 风格 `padding` 简写为 `(left, top, right, bottom)`（advice §67）。
///
/// 1 值 = 四边同值；2 值 = 上下 / 左右；3 值 = 上 / 左右 / 下；4 值 = 上 / 右 / 下 / 左。
/// 每段走 [`parse_f32`]（带 `px`/`dp`/`pt` 单位也可）。
/// 任一值解析失败、或段数超过 4 段 ⇒ 整体 `None`（不静默当 0 写进去，避免把布局改坏却毫无反馈）。
pub fn parse_padding(value: &str) -> Option<(f32, f32, f32, f32)> {
    let vals: Vec<f32> = value
        .split_whitespace()
        .map(parse_f32)
        .collect::<Option<Vec<f32>>>()?;
    match vals.as_slice() {
        [a] => Some((*a, *a, *a, *a)),
        [v, h] => Some((*h, *v, *h, *v)),
        [t, h, b] => Some((*h, *t, *h, *b)),
        [t, r, b, l] => Some((*l, *t, *r, *b)),
        _ => None,
    }
}

/// 剥离数值字符串尾部的已知单位与空白。
fn strip_unit(value: &str) -> &str {
    let v = value.trim();
    for unit in ["px", "hx", "dp", "pt", "xh"] {
        if let Some(stripped) = v.strip_suffix(unit) {
            return stripped.trim();
        }
    }
    v
}
