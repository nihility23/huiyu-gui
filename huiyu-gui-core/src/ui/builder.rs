//! UI 构建器模块
//! 提供 UI 布局文件的解析、定位和构建功能，支持从文件或字符串内容创建 UI 组件树

use huiyu_gui_ui::tree::tokenizer::{parse_layout, Component, AttrValue};
use huiyu_gui_ui::tree::locate::{locate, locate_with_window_config, locate_with_window_config_and_size, LayoutResult, LocateResult};
use huiyu_gui_ui::style::color::Color;
use std::path::Path;
use std::fs;

/// UI 构建器结构体
/// 提供解析 UI 布局文件和执行布局计算的功能
pub struct UiBuilder;

impl UiBuilder {
    /// 从文件路径解析 UI 布局
    /// 
    /// # 参数
    /// - `path`: UI 布局文件路径
    /// 
    /// # 返回值
    /// 返回解析后的组件列表，如果文件读取失败则返回错误信息
    pub fn parse_file(path: &Path) -> Result<Vec<Component>, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        Self::parse(&content)
    }

    /// 从字符串内容解析 UI 布局
    /// 
    /// # 参数
    /// - `content`: UI 布局的字符串内容
    /// 
    /// # 返回值
    /// 返回解析后的组件列表
    pub fn parse(content: &str) -> Result<Vec<Component>, String> {
        let mut components = parse_layout(content);
        // 提取并注册 DSL 声明的顶层 `Theme { ... }` 块，避免其进入布局/构建。
        crate::theme::extract_dsl_themes(&mut components);
        // 提取并注册顶层 `Component { name: "X" ... }` 自定义组件模板，
        // 并从组件树摘除（定义块本身不参与布局/构建），使使用处 `X { ... }` 可经注册表命中。
        crate::ui::component_registry::extract_dsl_component_defs(&mut components);
        // 在布局前把命中注册表的自定义 tag 就地展开为模板克隆内联子树（形参已替换、id 已换发）。
        crate::ui::component_registry::expand_custom_components(&mut components);
        Ok(components)
    }

    /// 对组件树执行布局计算（使用默认窗口配置）
    /// 
    /// # 参数
    /// - `tree`: 解析后的组件树
    /// 
    /// # 返回值
    /// 返回每个组件的布局结果列表
    pub fn locate(tree: &[Component]) -> Vec<LayoutResult> {
        locate(tree)
    }

    /// 对组件树执行布局计算（使用窗口配置）
    /// 
    /// # 参数
    /// - `tree`: 解析后的组件树
    /// 
    /// # 返回值
    /// 返回包含窗口配置的定位结果
    pub fn locate_with_window_config(tree: &[Component]) -> LocateResult {
        locate_with_window_config(tree)
    }

    /// 对组件树执行布局计算（使用指定的窗口配置和尺寸）
    /// 
    /// # 参数
    /// - `tree`: 解析后的组件树
    /// - `width`: 窗口宽度
    /// - `height`: 窗口高度
    /// 
    /// # 返回值
    /// 返回包含窗口配置的定位结果
    pub fn locate_with_window_config_and_size(tree: &[Component], width: u32, height: u32) -> LocateResult {
        locate_with_window_config_and_size(tree, width, height)
    }

    /// 从文件构建完整的 UI（解析 + 定位）
    /// 
    /// # 参数
    /// - `path`: UI 布局文件路径
    /// 
    /// # 返回值
    /// 返回布局结果列表，如果处理失败则返回错误信息
    pub fn build_from_file(path: &Path) -> Result<Vec<LayoutResult>, String> {
        let components = Self::parse_file(path)?;
        Ok(Self::locate(&components))
    }

    /// 从字符串内容构建完整的 UI（解析 + 定位）
    /// 
    /// # 参数
    /// - `content`: UI 布局的字符串内容
    /// 
    /// # 返回值
    /// 返回布局结果列表
    pub fn build_from_content(content: &str) -> Vec<LayoutResult> {
        let components = Self::parse(content).unwrap_or_default();
        Self::locate(&components)
    }
}

pub fn parse_color(value: &str) -> Option<Color> {
    let value = value.trim();
    // 主题 token 是全仓唯一的颜色解析入口：任何颜色属性（color / background-color /
    // border-color / box-shadow / colors / tint / 伪类色…）只要出现 `var(--token)`，
    // 都在这里按当前运行期样式 token 表展开，业务层无需为每个属性单独写 token 解析。
    // 未登记 token 时展开结果与原串相同 → 直接返回 None（不递归）。
    if value.contains("var(--") {
        let tokens = crate::ui::style_sheet::style_tokens();
        let expanded = huiyu_gui_ui::tree::style::expand_token_refs(value, &tokens);
        return if expanded != value { parse_color(&expanded) } else { None };
    }
    // CSS `color-mix(in srgb, <color> <pct>%, <color> [pct%])`：阴影 / 强调色半透明派生
    // 不再需要业务层按皮肤手写十六进制（advice §4）。
    if value.to_ascii_lowercase().starts_with("color-mix(") {
        return parse_color_mix(value);
    }
    if value.starts_with('#') {
        let hex = value.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color::rgba(r, g, b, a))
            }
            _ => None,
        }
    } else if let Some(inner) = value
        .strip_prefix("rgba(")
        .and_then(|s| s.strip_suffix(')'))
        .or_else(|| value.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')))
    {
        // CSS `rgb(r, g, b)` / `rgba(r, g, b, a)`：通道支持 0–255 数值或百分比，
        // 使 `color-mix(in srgb, rgb(255,0,0) 25%, transparent)` 与 `var(--token)` 同口径可解析。
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let channel = |p: &str| -> Option<u8> {
            let p = p.trim();
            let v = if let Some(pct) = p.strip_suffix('%') {
                pct.trim().parse::<f32>().ok()? / 100.0 * 255.0
            } else {
                p.parse::<f32>().ok()?
            };
            Some(v.round().clamp(0.0, 255.0) as u8)
        };
        let r = channel(parts[0])?;
        let g = channel(parts[1])?;
        let b = channel(parts[2])?;
        let a = if parts.len() == 4 { channel(parts[3])? } else { 255 };
        Some(Color::rgba(r, g, b, a))
    } else {
        // 内置英文色名关键字全集（ReadMe 记录的那一套）。本函数是全仓库唯一的颜色解析实现：
        // widget_trait 通过 `pub(crate) use` 再导出本函数供各 widget 复用，widget_factory 与
        // gradient_util::parse_color_style / resolve_paint 均直接调用本函数，故色名与大小写行为全局一致。
        match value.to_lowercase().as_str() {
            "red" => Some(Color::rgb(255, 0, 0)),
            "green" => Some(Color::rgb(0, 255, 0)),
            "blue" => Some(Color::rgb(0, 0, 255)),
            "white" => Some(Color::rgb(255, 255, 255)),
            "black" => Some(Color::rgb(0, 0, 0)),
            "yellow" => Some(Color::rgb(255, 255, 0)),
            "cyan" => Some(Color::rgb(0, 255, 255)),
            "magenta" => Some(Color::rgb(255, 0, 255)),
            "orange" => Some(Color::rgb(255, 165, 0)),
            "purple" => Some(Color::rgb(128, 0, 128)),
            "pink" => Some(Color::rgb(255, 192, 203)),
            "gray" | "grey" => Some(Color::rgb(128, 128, 128)),
            "lightgray" | "lightgrey" => Some(Color::rgb(192, 192, 192)),
            "darkgray" | "darkgrey" => Some(Color::rgb(64, 64, 64)),
            "brown" => Some(Color::rgb(165, 42, 42)),
            "transparent" => Some(Color::rgba(0, 0, 0, 0)),
            _ => None,
        }
    }
}

/// 解析 `color-mix(in srgb, <color> [pct%], <color> [pct%])`（sRGB 线性权重混合）。
///
/// 两个色各带可选百分比；只给一个百分比时另一色取 `100% - pct`，都不给时各 50%。
/// 支持 `transparent` 作其中一色（用于 `var(--primary) 30%, transparent` 这类主题阴影）。
/// 非 `srgb` 色彩空间或格式非法一律返回 `None`，不 panic、不猜色。
fn parse_color_mix(value: &str) -> Option<Color> {
    let inner = value.trim().strip_prefix("color-mix(")?.strip_suffix(')')?.trim();
    let parts = split_top_level_commas(inner);
    if parts.len() != 3 || !parts[0].trim().eq_ignore_ascii_case("in srgb") {
        return None;
    }
    let parse_side = |raw: &str| -> Option<(Color, Option<f32>)> {
        let raw = raw.trim();
        // 末尾百分比：`#409EFF 30%` / `transparent 70%` / `var(--primary) 30%`（已展开）。
        let (color_str, pct) = match raw.rsplit_once(char::is_whitespace) {
            Some((c, p)) if p.ends_with('%') => (c.trim(), Some(p.trim_end_matches('%').parse::<f32>().ok()? / 100.0)),
            _ => (raw, None),
        };
        Some((parse_color(color_str)?, pct))
    };
    let (c1, p1) = parse_side(parts[1])?;
    let (c2, p2) = parse_side(parts[2])?;
    let (w1, w2) = match (p1, p2) {
        (Some(a), Some(b)) => (a / (a + b), b / (a + b)),
        (Some(a), None) => (a, (1.0 - a).max(0.0)),
        (None, Some(b)) => ((1.0 - b).max(0.0), b),
        (None, None) => (0.5, 0.5),
    };
    // CSS Color 5 的 srgb 混合按预乘 alpha 做：透明一侧不把自身 RGB 混进结果。
    // 否则 `color-mix(in srgb, var(--primary) 30%, transparent)` 会把透明黑混入，
    // 主色被压暗成 (19,47,77)，而正确结果应是主色原 RGB + 30% alpha。
    let a1 = (c1.alpha as f32 / 255.0) * w1;
    let a2 = (c2.alpha as f32 / 255.0) * w2;
    let alpha = (a1 + a2).clamp(0.0, 1.0);
    let mix = |v1: u8, v2: u8| -> u8 {
        if alpha <= 0.0 {
            0
        } else {
            ((v1 as f32 * a1 + v2 as f32 * a2) / alpha)
                .round()
                .clamp(0.0, 255.0) as u8
        }
    };
    Some(Color::rgba(
        mix(c1.red, c2.red),
        mix(c1.green, c2.green),
        mix(c1.blue, c2.blue),
        (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
    ))
}

/// 按顶层逗号切分（忽略 `rgb(…)` / `var(…)` 等括号内部逗号）。
fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

pub fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    // 词法层取值口径统一走 AttrValue::keyword（attr_enum 模块），与 locate 侧同源，
    // 避免两处复制的 match 分支日后漂移（Interpolation/Expression/Template 初值口径）。
    component.attributes.get(key).and_then(|v| v.keyword())
}

pub fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, _)) => Some(*v),
        _ => None,
    }
}

/// 读取布尔属性（`true`/`false` 字面量）。：与 get_attr_* 全集一并对外可读，
/// 供源码通道实现者在工厂里自读静态属性（与 widget_trait 私有版语义一致）。
pub fn get_attr_bool(component: &Component, key: &str) -> Option<bool> {
    match component.attributes.get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
        // 兼容 DSL 布尔字面量与字符串写法（与 widget_trait::get_attr_bool / MouseArea::set_attr 同口径）
        Some(AttrValue::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// 读取 URL 属性（`url("...")` 形态）；容忍纯字符串写法（与 widget_trait 私有版一致）。
pub fn get_attr_url(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 获取组件属性的颜色值
/// 
/// # 参数
/// - `component`: 目标组件
/// - `key`: 属性名
/// 
/// # 返回值
/// 返回解析后的 Color 对象
pub fn get_attr_color(component: &Component, key: &str) -> Option<Color> {
    match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => parse_color(c),
        _ => None,
    }
}

/// 获取组件属性的颜色样式值（同时支持纯色与 `linear-gradient(...)` 渐变）。
///
/// 兼容两种词法形态：`#rrggbb` 被解析为 [AttrValue::Color]，而命名色或
/// 带引号的渐变串被解析为 [AttrValue::String]。属性缺失或无法识别时返回 `None`，
/// 由调用方自行选择主题兜底。
pub fn get_attr_color_style(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color_style::ColorStyle> {
    let raw: Option<&String> = match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => Some(c),
        Some(AttrValue::String(s)) => Some(s),
        _ => None,
    };
    raw.and_then(|s| crate::ui::gradient_util::parse_color_style(s))
}

#[cfg(test)]
mod color_token_and_mix_tests {
    use super::*;

    #[test]
    fn parse_color_expands_style_tokens_and_color_mix() {
        let prev = crate::ui::style_sheet::style_tokens();
        let mut tokens = huiyu_gui_ui::tree::style::StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        crate::ui::style_sheet::set_style_tokens(tokens);

        assert_eq!(parse_color("var(--primary)"), Some(Color::rgb(0x40, 0x9E, 0xFF)));
        assert_eq!(parse_color("var(--missing)"), None);
        // color-mix(in srgb, var(--primary) 30%, transparent) ⇒ 主色 + 30% alpha
        let mixed = parse_color("color-mix(in srgb, var(--primary) 30%, transparent)").unwrap();
        assert_eq!((mixed.red, mixed.green, mixed.blue), (0x40, 0x9E, 0xFF));
        assert_eq!(mixed.alpha, 77); // 0.30 * 255 ≈ 76.5
        // 双色等权混合
        let half = parse_color("color-mix(in srgb, #ff0000, #0000ff)").unwrap();
        assert_eq!((half.red, half.green, half.blue, half.alpha), (128, 0, 128, 255));
        // 顶层逗号切分不得被 var()/rgb() 内部逗号干扰
        assert!(parse_color("color-mix(in srgb, rgb(255,0,0) 25%, transparent)").is_some());
        assert_eq!(parse_color("color-mix(in lab, #ff0000, #0000ff)"), None);
        crate::ui::style_sheet::set_style_tokens(prev);
    }
}
