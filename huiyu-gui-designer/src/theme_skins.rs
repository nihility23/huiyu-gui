//! 5 套护眼主题皮肤（0.1.8 · 阶段 5）。
//!
//! 对齐原型屏⑦–⑩与屏⑫护眼主题下拉：暮蓝灰（暗）、豆沙绿、暖米纸、雾蓝灰、浅茶棕。
//! 全部避开纯黑纯白与高饱和蓝光，降低长时间设计/调试的视觉刺激。
//!
//! # 实现口径
//!
//! - 直接复用框架 [`theme::register_theme`] / [`theme::set_theme_by_name`]，不重建 CST、
//!   不污染设计器 Undo 栈；设计器工作台 `refresh_theme_colors()` 从 `get_theme()` 派生全部
//!   `{{c_*}}` 语义色，故注册命名 Theme 后整个 IDE 外壳自动同步换肤。
//! - 偏好持久化到 `<exe>/data/skin.txt`（与 example/skin_store 同口径），重启保留。

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use huiyu_gui::core::theme::{
    Color, Theme, dark_gray_theme, get_registered_theme, light_theme, register_theme, set_theme_by_name,
};

/// 护眼皮肤标识与展示名（顺序即色板顺序）。
pub const ALL: &[(&str, &str)] = &[
    ("dusk_slate", "暮蓝灰 · 暗色护眼"),
    ("sage_green", "豆沙绿 · 浅色低蓝光"),
    ("warm_cream", "暖米纸 · 暖浅低蓝光"),
    ("misty_blue", "雾蓝灰 · 冷浅低蓝光"),
    ("light_tea", "浅茶棕 · 暖浅低蓝光"),
];

/// 单套护眼色板（全部为原型定稿色值）。
#[derive(Debug, Clone, Copy)]
pub struct SkinPalette {
    pub name: &'static str,
    pub dark: bool,
    pub bg: &'static str,
    pub panel: &'static str,
    pub canvas: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub primary: &'static str,
    pub border: &'static str,
    pub success: &'static str,
    pub warn: &'static str,
    pub error: &'static str,
}

pub const PALETTES: &[SkinPalette] = &[
    SkinPalette {
        name: "dusk_slate", dark: true,
        bg: "#252B30", panel: "#323A41", canvas: "#20262B",
        text: "#DFE3E6", muted: "#93A0A8", primary: "#3C7E9E", border: "#4A555E",
        success: "#6FA982", warn: "#C8A85E", error: "#C86E5E",
    },
    SkinPalette {
        name: "sage_green", dark: false,
        bg: "#E3ECE2", panel: "#E0EADF", canvas: "#F1F6EF",
        text: "#26372A", muted: "#5A6B5E", primary: "#3A7A5B", border: "#B9CBB8",
        success: "#5C946E", warn: "#B08E45", error: "#B85F50",
    },
    SkinPalette {
        name: "warm_cream", dark: false,
        bg: "#EFE8DB", panel: "#E8DFCF", canvas: "#FAF6EE",
        text: "#3A3228", muted: "#6E6355", primary: "#9A6632", border: "#CFC3AE",
        success: "#6A9264", warn: "#B58D42", error: "#B46351",
    },
    SkinPalette {
        name: "misty_blue", dark: false,
        bg: "#E6EDF1", panel: "#E0E8ED", canvas: "#F2F6F8",
        text: "#283941", muted: "#5C707A", primary: "#4A7C96", border: "#B9CAD3",
        success: "#609474", warn: "#B6934A", error: "#B96456",
    },
    SkinPalette {
        name: "light_tea", dark: false,
        bg: "#F0E9E3", panel: "#E9DFD6", canvas: "#F9F4EF",
        text: "#3B2F27", muted: "#6F6258", primary: "#8E6445", border: "#D2C4B8",
        success: "#6B956F", warn: "#B28B46", error: "#B56252",
    },
];

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// 解析 `#rrggbb` 为框架 `Color`（非法回退中性灰）。
pub fn hex_color(s: &str) -> Color {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Color::rgb(128, 128, 128);
    }
    let h = |a: u8, b: u8| -> u8 {
        let d = |c: u8| match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => 0,
        };
        d(a) * 16 + d(b)
    };
    let b = s.as_bytes();
    Color::rgb(h(b[0], b[1]), h(b[2], b[3]), h(b[4], b[5]))
}

/// 由色板派生完整框架 `Theme`（在暗/亮基准上覆盖全部核心字段）。
pub fn theme_for(p: &SkinPalette) -> Theme {
    let mut t = if p.dark { dark_gray_theme() } else { light_theme() };
    let bg = hex_color(p.bg);
    let panel = hex_color(p.panel);
    let canvas = hex_color(p.canvas);
    let text = hex_color(p.text);
    let muted = hex_color(p.muted);
    let primary = hex_color(p.primary);
    let border = hex_color(p.border);
    t.background_color = bg;
    t.on_background_color = text;
    t.surface_color = panel;
    t.on_surface_color = text;
    t.primary_color = primary;
    t.on_primary_color = Color::rgb(250, 248, 244);
    t.border_color = border;
    t.border_focused_color = primary;
    t.focus_ring_color = primary;
    t.button_bg_normal = panel;
    t.button_bg_hover = mix(panel, primary, 0.18);
    t.button_bg_pressed = mix(panel, primary, 0.30);
    t.button_border_normal = border;
    t.button_border_hover = primary;
    t.button_border_pressed = primary;
    t.button_text_color = text;
    t.label_text_color = text;
    t.input_bg_normal = canvas;
    t.input_bg_hover = canvas;
    t.input_fg_color = text;
    t.input_placeholder_color = muted;
    t.input_cursor_color = primary;
    t.input_border_normal = border;
    t.input_border_hover = primary;
    t.input_border_focused = primary;
    t.dialog_bg_color = panel;
    t.dialog_title_bg_color = panel;
    t.list_item_bg_normal = canvas;
    t.list_item_bg_hover = mix(canvas, primary, 0.14);
    t.list_item_bg_selected = mix(canvas, primary, 0.26);
    t.list_item_text_color = text;
    t.checkbox_checked_bg = primary;
    t.checkbox_border_normal = border;
    t.checkbox_text_color = text;
    t.radio_selected_dot = primary;
    t.radio_border_focused = primary;
    t.radio_text_color = text;
    t.select_dropdown_bg = panel;
    t.select_option_bg_normal = canvas;
    t.select_option_bg_hover = mix(canvas, primary, 0.14);
    t.select_option_text_color = text;
    t.select_arrow_color = muted;
    t.input_border_error = hex_color(p.error);
    t
}

/// 当前护眼色板的三态状态色（成功/警告/错误），供工作台输出状态徽标绑定。
pub fn status_colors(name: &str) -> (&'static str, &'static str, &'static str) {
    palette_by_name(name)
        .map(|p| (p.success, p.warn, p.error))
        .unwrap_or(("#6FA982", "#C8A85E", "#C86E5E"))
}

/// 线性混色（`ratio` 为 `b` 的权重）。
fn mix(a: Color, b: Color, ratio: f32) -> Color {
    let r = |x: u8, y: u8| (x as f32 * (1.0 - ratio) + y as f32 * ratio).round() as u8;
    Color::rgb(r(a.red, b.red), r(a.green, b.green), r(a.blue, b.blue))
}

/// 注册全部 5 套命名主题（幂等；注册本身不改变当前主题）。
pub fn register_all() {
    for p in PALETTES {
        register_theme(p.name, theme_for(p));
    }
}

/// 加载偏好并应用（首次默认暮蓝灰）。
pub fn init() -> &'static str {
    register_all();
    let saved = load_preferred();
    let name = palette_by_name(&saved).map(|p| p.name).unwrap_or(PALETTES[0].name);
    apply(name);
    name
}

/// 按名应用护眼皮肤：安装命名 Theme + 记录当前索引 + 持久化偏好。
pub fn apply(name: &str) -> bool {
    if !get_registered_theme(name).is_some() {
        register_all();
    }
    if !set_theme_by_name(name) {
        return false;
    }
    if let Some(idx) = PALETTES.iter().position(|p| p.name == name) {
        CURRENT.store(idx as u8, Ordering::Relaxed);
        save_preferred(name);
    }
    true
}

/// 当前护眼皮肤名。
pub fn current() -> &'static str {
    let idx = CURRENT.load(Ordering::Relaxed) as usize;
    PALETTES.get(idx).map(|p| p.name).unwrap_or(PALETTES[0].name)
}

/// 皮肤名 → 展示名（非护眼主题原样返回）。
pub fn display_name(name: &str) -> String {
    ALL.iter().find(|(id, _)| *id == name).map(|(_, label)| label.to_string()).unwrap_or_else(|| name.to_string())
}

pub fn palette_by_name(name: &str) -> Option<&'static SkinPalette> {
    PALETTES.iter().find(|p| p.name == name)
}

fn store_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("skin.txt")
}

fn load_preferred() -> String {
    std::fs::read_to_string(store_path())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn save_preferred(name: &str) {
    let path = store_path();
    if let Some(parent) = path.parent()
        && let Err(e) = std::fs::create_dir_all(parent) {
            tracing::warn!("[Skin] 创建偏好目录失败（{}）：{}", parent.display(), e);
            return;
        }
    if let Err(e) = std::fs::write(&path, name) {
        tracing::warn!("[Skin] 写入偏好失败（{}）：{}", path.display(), e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_eye_care_palettes_are_registered() {
        register_all();
        assert_eq!(ALL.len(), 5);
        assert_eq!(PALETTES.len(), 5);
        for p in PALETTES {
            assert!(get_registered_theme(p.name).is_some(), "主题 {} 未注册", p.name);
        }
    }

    #[test]
    fn hex_color_parses_expected_values() {
        let c = hex_color("#3C7E9E");
        assert_eq!((c.red, c.green, c.blue), (60, 126, 158));
        assert_eq!(hex_color("#gg0011").red, 128);
    }

    #[test]
    fn theme_for_derives_core_fields_from_palette() {
        for p in PALETTES {
            let t = theme_for(p);
            assert_eq!(t.background_color, hex_color(p.bg));
            assert_eq!(t.surface_color, hex_color(p.panel));
            assert_eq!(t.primary_color, hex_color(p.primary));
            assert_eq!(t.on_surface_color, hex_color(p.text));
        }
    }
}
