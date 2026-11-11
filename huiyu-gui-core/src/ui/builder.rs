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
        // M22·A0/A1：提取并注册顶层 `Component { name: "X" ... }` 自定义组件模板，
        // 并从组件树摘除（定义块本身不参与布局/构建），使使用处 `X { ... }` 可经注册表命中。
        crate::ui::component_registry::extract_dsl_component_defs(&mut components);
        // M22·A2/A3/A4：在布局前把命中注册表的自定义 tag 就地展开为模板克隆内联子树（形参已替换、id 已换发）。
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
    pub fn locate(tree: &Vec<Component>) -> Vec<LayoutResult> {
        locate(tree)
    }

    /// 对组件树执行布局计算（使用窗口配置）
    /// 
    /// # 参数
    /// - `tree`: 解析后的组件树
    /// 
    /// # 返回值
    /// 返回包含窗口配置的定位结果
    pub fn locate_with_window_config(tree: &Vec<Component>) -> LocateResult {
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
    pub fn locate_with_window_config_and_size(tree: &Vec<Component>, width: u32, height: u32) -> LocateResult {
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

pub fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::Interpolation(s)) => Some(format!("{{{{{}}}}}", s)),
        // M25·A3：表达式与纯字段绑定同口径——初值给出 `{{原文}}` 标记（而非已求不出的值），
        // 随后 `apply_attr_bindings` 重放时会用求值结果覆盖。口径一致才能避开
        // 「有绑定时无初值、无绑定时有初值」这类两边不一致的隐性分支。
        Some(AttrValue::Expression(s)) => Some(format!("{{{{{}}}}}", s)),
        // 模板：初值直接用反引号内的原始文本（含 {{field}} 标记），随后的
        // apply_attr_bindings 会用模型字段就地替换；无标记时即为纯静态文本。
        Some(AttrValue::Template(s)) => Some(s.clone()),
        _ => None,
    }
}

pub fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, _)) => Some(*v),
        _ => None,
    }
}

/// 读取布尔属性（`true`/`false` 字面量）。M22·B3：与 get_attr_* 全集一并对外可读，
/// 供源码通道实现者在工厂里自读静态属性（与 widget_trait 私有版语义一致）。
pub fn get_attr_bool(component: &Component, key: &str) -> Option<bool> {
    match component.attributes.get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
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
