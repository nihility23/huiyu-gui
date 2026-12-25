//! 示例换肤（仿 ecg-mis 的「语义色板 + Style 语义 class + 运行期 token」架构）。
//!
//! 三套皮肤与 ecg-mis 同款：**默认蓝 `#409EFF` / 护眼绿 `#18A058` / 典雅紫 `#7C5CE0`**，
//! 仅切换强调主色与配套语义色，保持浅色底，不刺眼、逐像素协调。
//!
//! # 皮肤怎么生效
//! [`SkinPalette`] 是皮肤颜色的**唯一真源**，一套语义 token 同时驱动两条链路：
//! 1. [`register_themes`] 由色板派生三套命名 `Theme`（`blue` / `green` / `purple`），
//!    `theme::set_theme_by_name` 切换渲染期控件默认色与 `:hover` / `:active` 伪类回退色；
//! 2. [`SkinPalette::tokens`] 注册到 `style_sheet::set_style_tokens`，
//!    `assets/ui/common/skin_styles.ui` 中按语义角色书写的 `var(--token)` 规则据此展开并重放到
//!    已建视图（含自绘组件模板），不重建 widget、输入/滚动/分页状态不丢。
//!
//! 新增一套皮肤只需在 [`Skin::palette`] 增加一个色板实例；新增一个换肤组件只需在
//! `skin_styles.ui` 选用已有语义 token，无需复制多组色值。
//!
//! # 换肤契约
//! - `Style` 层叠：`inline > #id > .class > tag > theme`；被标 `class` 的组件**不得**再内联
//!   对应颜色，否则 inline 会压过 Style。inline 若写 `var(--token)` 则仍随 token 重放展开。
//! - 色板 token 与 `skin_styles.ui` 的 `var(--token)` 引用一一对应，由
//!   [`tests::all_ui_tokens_match_palette_and_no_hardcoded_skin_colors`] 门禁钉住。
//! - 桌面皮肤偏好落 `<exe 同目录>/data/skin.txt`；Web / 移动端降级为内存态，仅存皮肤名，
//!   不含任何身份或凭据。

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use huiyu_gui::core::theme::{self, Color, Theme};
use huiyu_gui::core::ui::style_sheet;

/// 可选皮肤（与 ecg-mis 三套强调主色一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    /// 默认蓝（#409EFF）
    Blue,
    /// 护眼绿（#18A058）
    Green,
    /// 典雅紫（#7C5CE0）
    Purple,
}

/// 下拉/对话框展示顺序。
pub const ALL: [Skin; 3] = [Skin::Blue, Skin::Green, Skin::Purple];

/// 皮肤语义色板：换肤颜色的**唯一真源**。
///
/// 字段名与 `skin_styles.ui` 中的 `var(--token)` 一一对应（下划线转连字符）：
/// `bar_bg` → `--bar-bg`、`primary_light_hover` → `--primary-light-hover`。
/// 同时作为 [`theme_for`] 派生框架 `Theme` 的输入，避免色值在多处漂移。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkinPalette {
    // ---- 容器与文字 ----
    /// 页面底色（启动中心浅色画布，随主题淡染）
    pub page: &'static str,
    /// 常驻导航 Rail / 品牌标识底色（在浅色栏上保持 ≥ 5:1 对比度）
    pub bar_bg: &'static str,
    /// 页面主渐变背景
    pub bar_gradient: &'static str,
    /// 次级顶栏底色
    pub header_bg: &'static str,
    /// 组件库标题栏渐变（顶栏浅色主题渐变）
    pub header_gradient: &'static str,
    /// 卡片 / 内容区底色
    pub surface: &'static str,
    /// 侧栏 / 次级条带底色
    pub surface_alt: &'static str,
    /// 卡片描边 / 分隔线
    pub border: &'static str,
    /// 主文字色
    pub text: &'static str,
    /// 辅助文字色
    pub text_muted: &'static str,
    /// 滚动条滑块色
    pub scrollbar: &'static str,
    /// 组件目录侧栏底色
    pub sidebar_bg: &'static str,
    /// 组件目录项悬停底色
    pub sidebar_hover: &'static str,
    /// 目录项/磁贴默认底色
    pub tile_bg: &'static str,
    /// 目录项/磁贴描边
    pub tile_border: &'static str,
    /// 目录分组小标签与英文副标题色
    pub side_muted: &'static str,
    /// 目录项默认文字色
    pub side_text: &'static str,
    /// 顶栏主标题深色
    pub title_strong: &'static str,
    /// 组件磁贴默认文字色
    pub tile_text: &'static str,
    /// 底部提示条底色
    pub toast_bg: &'static str,
    // ---- 强调主色 ----
    pub primary: &'static str,
    pub primary_hover: &'static str,
    pub primary_pressed: &'static str,
    pub primary_light: &'static str,
    pub primary_border: &'static str,
    pub on_primary: &'static str,
    // ---- 语义状态（成功 / 警告 / 危险）----
    pub success: &'static str,
    pub success_light: &'static str,
    pub warning: &'static str,
    pub warning_light: &'static str,
    pub danger: &'static str,
    pub danger_light: &'static str,
    // ---- 图表与深色看板 ----
    pub chart_primary: &'static str,
    pub panel_bg: &'static str,
    pub panel_card: &'static str,
    pub panel_border: &'static str,
    pub panel_text: &'static str,
}

impl SkinPalette {
    /// 展开为框架运行期样式 token 表。
    pub fn tokens(self) -> HashMap<String, String> {
        HashMap::from([
            ("page".into(), self.page.into()),
            ("bar-bg".into(), self.bar_bg.into()),
            ("bar-gradient".into(), self.bar_gradient.into()),
            ("header-bg".into(), self.header_bg.into()),
            ("header-gradient".into(), self.header_gradient.into()),
            ("surface".into(), self.surface.into()),
            ("surface-alt".into(), self.surface_alt.into()),
            ("border".into(), self.border.into()),
            ("text".into(), self.text.into()),
            ("text-muted".into(), self.text_muted.into()),
            ("scrollbar".into(), self.scrollbar.into()),
            ("sidebar-bg".into(), self.sidebar_bg.into()),
            ("sidebar-hover".into(), self.sidebar_hover.into()),
            ("tile-bg".into(), self.tile_bg.into()),
            ("tile-border".into(), self.tile_border.into()),
            ("side-muted".into(), self.side_muted.into()),
            ("side-text".into(), self.side_text.into()),
            ("title-strong".into(), self.title_strong.into()),
            ("tile-text".into(), self.tile_text.into()),
            ("toast-bg".into(), self.toast_bg.into()),
            ("primary".into(), self.primary.into()),
            ("primary-hover".into(), self.primary_hover.into()),
            ("primary-pressed".into(), self.primary_pressed.into()),
            ("primary-light".into(), self.primary_light.into()),
            ("primary-border".into(), self.primary_border.into()),
            ("on-primary".into(), self.on_primary.into()),
            ("success".into(), self.success.into()),
            ("success-light".into(), self.success_light.into()),
            ("warning".into(), self.warning.into()),
            ("warning-light".into(), self.warning_light.into()),
            ("danger".into(), self.danger.into()),
            ("danger-light".into(), self.danger_light.into()),
            ("chart-primary".into(), self.chart_primary.into()),
            ("panel-bg".into(), self.panel_bg.into()),
            ("panel-card".into(), self.panel_card.into()),
            ("panel-border".into(), self.panel_border.into()),
            ("panel-text".into(), self.panel_text.into()),
        ])
    }
}

/// 解析 `#rrggbb` 为框架 `Color`；色板常量保证格式合法。
fn hex_color(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    assert!(h.len() == 6, "色板颜色须为 #rrggbb：{hex}");
    let channel = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).expect("非法十六进制色值");
    Color::rgb(channel(0), channel(2), channel(4))
}

impl Skin {
    /// 主题注册名（小写 ASCII，与本地持久化值一致）。
    pub fn name(self) -> &'static str {
        match self {
            Skin::Blue => "blue",
            Skin::Green => "green",
            Skin::Purple => "purple",
        }
    }

    /// 界面显示名。
    pub fn label(self) -> &'static str {
        match self {
            Skin::Blue => "默认蓝",
            Skin::Green => "护眼绿",
            Skin::Purple => "典雅紫",
        }
    }

    /// 本套皮肤的语义色板（与 ecg-mis 三色取色一致）。
    pub fn palette(self) -> SkinPalette {
        match self {
            Skin::Blue => SkinPalette {
                page: "#edf2f9",
                bar_bg: "#1e5eb8",
                bar_gradient: "linear-gradient(135deg, #eaf2fb 0%, #f3f0fb 60%, #eaf6f6 100%)",
                header_bg: "#ffffff",
                header_gradient: "linear-gradient(100deg, #e9f1ff, #f2f7ff)",
                surface: "#fbfcfe", surface_alt: "#f6f9fe", border: "#e4e7ed",
                text: "#303133", text_muted: "#909399", scrollbar: "#a9c4f2",
                sidebar_bg: "#f8fafd", sidebar_hover: "#eef2f8",
                tile_bg: "#ffffff", tile_border: "#e2e9f3",
                side_muted: "#a2adbd", side_text: "#5b677b",
                title_strong: "#152238", tile_text: "#3c4a61", toast_bg: "#1e293b",
                primary: "#2f6fed", primary_hover: "#4a8df5", primary_pressed: "#1d56d0",
                primary_light: "#eef5ff", primary_border: "#cfe0ff", on_primary: "#ffffff",
                success: "#17a673", success_light: "#e8f6ee",
                warning: "#E6A23C", warning_light: "#fdf6ec",
                danger: "#F56C6C", danger_light: "#fef0f0",
                chart_primary: "#3D7FF9",
                panel_bg: "#0e2b4e", panel_card: "#16375f", panel_border: "#2c517d", panel_text: "#9db8d6",
            },
            Skin::Green => SkinPalette {
                page: "#eaf4ef",
                bar_bg: "#1b7a4b",
                bar_gradient: "linear-gradient(135deg, #eaf7f0 0%, #f2f8f5 60%, #eaf6f6 100%)",
                header_bg: "#ffffff",
                header_gradient: "linear-gradient(100deg, #e6f7ef, #f1fbf6)",
                surface: "#fafdfb", surface_alt: "#f3faf6", border: "#dcebe2",
                text: "#303133", text_muted: "#8a9c92", scrollbar: "#9fd5b9",
                sidebar_bg: "#f8fafd", sidebar_hover: "#eef2f8",
                tile_bg: "#ffffff", tile_border: "#e2e9f3",
                side_muted: "#a2adbd", side_text: "#5b677b",
                title_strong: "#152238", tile_text: "#3c4a61", toast_bg: "#1e293b",
                primary: "#0f9d6e", primary_hover: "#22b884", primary_pressed: "#0a7f56",
                primary_light: "#eaf9f2", primary_border: "#c2ebd8", on_primary: "#ffffff",
                success: "#17a673", success_light: "#e8f6ee",
                warning: "#E6A23C", warning_light: "#fdf6ec",
                danger: "#D9534F", danger_light: "#fdf0ef",
                chart_primary: "#18A058",
                panel_bg: "#0e3324", panel_card: "#164431", panel_border: "#2c6b4e", panel_text: "#a0d8bc",
            },
            Skin::Purple => SkinPalette {
                page: "#f1eef9",
                bar_bg: "#5b42aa",
                bar_gradient: "linear-gradient(135deg, #f1edff 0%, #f7f3fd 60%, #f5f0fb 100%)",
                header_bg: "#ffffff",
                header_gradient: "linear-gradient(100deg, #f0ebff, #f8f5ff)",
                surface: "#fcfbfe", surface_alt: "#f7f4ff", border: "#e6dff5",
                text: "#303133", text_muted: "#948ca8", scrollbar: "#bba9ee",
                sidebar_bg: "#f8fafd", sidebar_hover: "#eef2f8",
                tile_bg: "#ffffff", tile_border: "#e2e9f3",
                side_muted: "#a2adbd", side_text: "#5b677b",
                title_strong: "#152238", tile_text: "#3c4a61", toast_bg: "#1e293b",
                primary: "#7a4fe8", primary_hover: "#9169f0", primary_pressed: "#6336d1",
                primary_light: "#f3efff", primary_border: "#ddd2fc", on_primary: "#ffffff",
                success: "#17a673", success_light: "#e8f6ee",
                warning: "#E6A23C", warning_light: "#fdf6ec",
                danger: "#E0528C", danger_light: "#fdf0f6",
                chart_primary: "#7C5CE0",
                panel_bg: "#241a4a", panel_card: "#33255e", panel_border: "#4d3c86", panel_text: "#c4b5ee",
            },
        }
    }

    /// 由名字还原皮肤；未知值回落默认蓝。
    pub fn from_name(name: &str) -> Self {
        ALL.iter().copied().find(|s| s.name() == name).unwrap_or(Skin::Blue)
    }
}

/// 由色板派生一套框架 `Theme`（渲染期回退色与 `:hover` / `:active` 伪类色，与 token 同源）。
fn theme_for(skin: Skin) -> Theme {
    let mut t = theme::get_registered_theme("light").unwrap_or_else(theme::light_theme);
    let p = skin.palette();
    let primary = hex_color(p.primary);
    t.primary_color = primary;
    t.on_primary_color = hex_color(p.on_primary);
    t.surface_color = hex_color(p.surface);
    t.background_color = hex_color(p.surface);
    t.on_surface_color = hex_color(p.text);
    t.on_background_color = hex_color(p.text);
    t.label_text_color = hex_color(p.text);
    t.border_color = hex_color(p.border);
    t.border_focused_color = primary;
    t.focus_ring_color = primary;
    t.button_bg_hover = hex_color(p.primary_hover);
    t.button_bg_pressed = hex_color(p.primary_pressed);
    t.button_border_hover = hex_color(p.primary_border);
    t.button_border_pressed = hex_color(p.primary_pressed);
    t.button_text_color = hex_color(p.primary);
    t.input_fg_color = hex_color(p.text);
    t.input_bg_normal = hex_color(p.surface);
    t.input_border_normal = hex_color(p.border);
    t.input_cursor_color = primary;
    t.input_border_hover = hex_color(p.primary_border);
    t.input_border_focused = primary;
    t.select_dropdown_bg = hex_color(p.surface);
    t.select_option_bg_hover = hex_color(p.primary_light);
    t.select_option_text_color = hex_color(p.text);
    t.list_scrollbar_color = hex_color(p.scrollbar);
    t.list_item_bg_hover = hex_color(p.primary_light);
    t.list_item_bg_selected = hex_color(p.primary_light);
    t.list_item_text_color = hex_color(p.text);
    t.list_button_bg_hover = hex_color(p.primary_light);
    t.list_button_text_hover = hex_color(p.primary);
    t.checkbox_checked_bg = primary;
    t.checkbox_hover_bg = hex_color(p.primary_light);
    t.checkbox_border_hover = primary;
    t.checkbox_text_color = hex_color(p.text);
    t.radio_selected_dot = primary;
    t.radio_border_focused = primary;
    t.radio_text_color = hex_color(p.text);
    t.dialog_bg_color = hex_color(p.surface);
    t.dialog_title_bg_color = hex_color(p.header_bg);
    t.dialog_mask_color = Color::rgba(0, 0, 0, 170);
    t
}

/// 注册三套命名主题（幂等；注册本身不改变当前生效主题）。
pub fn register_themes() {
    for skin in ALL {
        theme::register_theme(skin.name(), theme_for(skin));
    }
}

/// 把色板安装到框架主题与样式 token 表（幂等，不重建 widget）。
fn install(skin: Skin) {
    register_themes();
    theme::set_theme_by_name(skin.name());
    style_sheet::set_style_tokens(skin.palette().tokens());
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

fn store(skin: Skin) {
    let idx = ALL.iter().position(|s| *s == skin).unwrap_or(0) as u8;
    CURRENT.store(idx, Ordering::Relaxed);
}

/// 当前内存态皮肤（由 [`init`] 恢复、由 [`apply`] 更新）。
pub fn current() -> Skin {
    let idx = CURRENT.load(Ordering::Relaxed) as usize;
    ALL.get(idx).copied().unwrap_or(Skin::Blue)
}

/// 应用皮肤：安装色板 → 同步内存态 → 写本地偏好。
pub fn apply(skin: Skin) {
    install(skin);
    store(skin);
    imp::save(skin.name());
    tracing::debug!("[Skin] applied {} (theme={}, tokens={})", skin.label(), skin.name(), skin.palette().tokens().len());
}

/// 仅安装色板、不写本地偏好（单测隔离用）。
#[cfg(test)]
pub fn apply_without_persist(skin: Skin) {
    install(skin);
    store(skin);
}

/// 启动时恢复皮肤并同步内存态（不重写本地文件）。
pub fn init() -> Skin {
    let skin = Skin::from_name(&imp::load());
    install(skin);
    store(skin);
    tracing::debug!("[Skin] restored {} from local store", skin.label());
    skin
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod imp {
    use std::path::PathBuf;
    use tracing::warn;

    fn store_path() -> PathBuf {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("data");
        dir.join("skin.txt")
    }

    pub fn save(name: &str) {
        let path = store_path();
        if let Some(parent) = path.parent()
            && let Err(e) = std::fs::create_dir_all(parent) {
                warn!("[Skin] 创建数据目录失败（{}）：{e}；本次不落盘", parent.display());
                return;
            }
        if let Err(e) = std::fs::write(&path, name) {
            warn!("[Skin] 写入皮肤失败（{}）：{e}", path.display());
        }
    }

    pub fn load() -> String {
        std::fs::read_to_string(store_path())
            .unwrap_or_default()
            .trim()
            .to_string()
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
mod imp {
    pub fn save(_name: &str) {}
    pub fn load() -> String {
        String::new()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// 三套皮肤单测共用 style_sheet 全局 token / theme 表，串行执行避免并行踩踏。
    pub(crate) static TEST_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn skin_names_and_palettes_are_distinct() {
        assert_eq!(ALL.len(), 3);
        let mut names = std::collections::HashSet::new();
        for skin in ALL {
            assert!(names.insert(skin.name()));
            assert!(names.insert(skin.label()));
            assert_eq!(Skin::from_name(skin.name()), skin);
        }
        assert_eq!(Skin::from_name("unknown"), Skin::Blue);
    }

    #[test]
    fn register_themes_covers_all_skins_with_distinct_primary() {
        let _g = TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        register_themes();
        let mut primaries = std::collections::HashSet::new();
        for skin in ALL {
            let t = theme::get_registered_theme(skin.name()).expect("皮肤主题应已注册");
            assert_eq!(t.primary_color, hex_color(skin.palette().primary));
            assert_eq!(t.focus_ring_color, hex_color(skin.palette().primary));
            primaries.insert(t.primary_color);
        }
        assert_eq!(primaries.len(), ALL.len(), "三套皮肤主色应各不相同");
    }

    /// 仿 ecg-mis 换肤门禁：样式表引用的 token 必须与色板一一对应，
    /// 且业务 UI 不得硬编码随皮肤变化的色值。
    #[test]
    fn all_ui_tokens_match_palette_and_no_hardcoded_skin_colors() {
        let ui_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ui");
        fn visit(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    visit(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("ui") {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        visit(&ui_dir, &mut files);
        let styles = std::fs::read_to_string(ui_dir.join("common/skin_styles.ui"))
            .expect("读不到 common/skin_styles.ui");
        assert!(!styles.contains("group:"), "样式表不应再按皮肤分组复制规则");

        let mut refs = std::collections::HashSet::new();
        for path in &files {
            for line in std::fs::read_to_string(path).unwrap().lines() {
                let l = line.trim();
                if l.starts_with('#') || l.starts_with("//") {
                    continue;
                }
                let mut rest = l;
                while let Some(pos) = rest.find("var(--") {
                    let tail = &rest[pos + 6..];
                    let end = tail.find(')').expect("var 引用未闭合");
                    refs.insert(tail[..end].to_string());
                    rest = &tail[end + 1..];
                }
            }
        }
        assert!(refs.len() >= 20, "样式表应覆盖全部语义 token");

        for skin in ALL {
            let tokens = skin.palette().tokens();
            assert_eq!(tokens.len(), refs.len(), "{} 的 token 数应与 UI 引用一致", skin.label());
            for name in &refs {
                let value = tokens.get(name).unwrap_or_else(|| panic!("{} 缺少 token --{name}", skin.label()));
                assert!(
                    (value.starts_with('#') && value.len() == 7)
                        || value.starts_with("linear-gradient("),
                    "token --{name} 应为 #rrggbb 或 linear-gradient(...)：{value}"
                );
            }
        }
        // 禁止已 Style 化的主界面与全部组件示例页硬编码随皮肤变化的色值；
        // common/theme_switch_bar.ui 是三套皮肤色板预览（必须固定色值），
        // 未列入 SKINNED_UI 的底层探针页保留各自验证用固定配色。
        const SKINNED_UI: &[&str] = &[
            "ac/launcher.ui", "ac/all_components.ui", "ac/overview.ui",
            "ac/button.ui", "ac/label.ui", "ac/link.ui", "ac/input.ui", "ac/textarea.ui",
            "ac/choice.ui", "ac/select.ui", "ac/slider.ui", "ac/progress.ui", "ac/image.ui",
            "ac/qrcode.ui", "ac/badge.ui", "ac/divider.ui", "ac/collapse.ui", "ac/list_tree.ui",
            "ac/table.ui", "ac/table_page.ui", "ac/tab.ui", "ac/date.ui", "ac/tooltip.ui",
            "ac/canvas.ui", "ac/chart.ui", "ac/grid.ui", "ac/dialog.ui", "ac/carousel.ui",
            "ac/form.ui", "ac/nested_scrollview.ui", "ac/media.ui", "ac/animation.ui",
            "ac/nav_api.ui", "ac/menu_toolbar_api.ui", "ac/upload.ui", "ac/dialog_api.ui",
            "ac/surface.ui", "ac/mask.ui", "ac/pagination.ui", "ac/color_picker.ui",
            "ac/cascader.ui", "ac/context_menu.ui", "ac/keyboard.ui", "ac/tree_select.ui",
            "ac/scene3d.ui", "ac/path_animation.ui", "ac/path_layout.ui", "ac/swipe_layout.ui",
            "ac/behavior_animation.ui", "ac/speed_dial.ui", "ac/float_layout.ui", "ac/drawer.ui",
            "ac/code_editor.ui", "ac/dropdown_content.ui", "ac/ac_layout_justify.ui",
            "ac/ac_flex_wrap.ui", "ac/ac_text_overflow.ui", "ac/ac_stack_layout.ui",
            "ac/ac_layout_selfdraw.ui", "ac/ac_state_machine.ui",
        ];
        let mut palette_colors = std::collections::HashSet::new();
        for name in &refs {
            let values: Vec<String> = ALL.iter().map(|s| s.palette().tokens()[name].clone()).collect();
            if !values.iter().all(|v| v == &values[0]) {
                palette_colors.insert(values[0].to_ascii_lowercase());
            }
        }
        for path in &files {
            let rel = path.strip_prefix(&ui_dir).unwrap();
            if !SKINNED_UI.contains(&rel.to_str().unwrap_or("")) {
                continue;
            }
            for (i, line) in std::fs::read_to_string(path).unwrap().lines().enumerate() {
                let l = line.trim();
                if l.starts_with("//") || l.starts_with('#') {
                    continue;
                }
                let low = l.to_ascii_lowercase();
                if !["color:", "background-color:", "border-color:", "colors:"].iter().any(|k| low.contains(k)) {
                    continue;
                }
                for hex in &palette_colors {
                    assert!(
                        !low.contains(hex),
                        "{}:{} 硬编码皮肤色 {hex}，应改用 var(--token)：{l}",
                        path.display(), i + 1
                    );
                }
            }
        }
        for class in [
            ".skin-page", ".skin-bar", ".skin-card", ".skin-card-title", ".skin-card-desc",
            ".skin-muted", ".skin-divider", ".skin-primary-btn", ".skin-secondary-btn",
            ".skin-accent", ".skin-accent-icon", ".skin-icon-success", ".skin-icon-warning",
            ".skin-icon-danger", ".skin-panel", ".skin-panel-card", ".skin-panel-text",
        ] {
            assert!(styles.contains(&format!("selector: \"{class}\"")), "缺少语义角色规则 {class}");
        }
    }
}

#[cfg(test)]
mod path_animation_token_tests {
    #[test]
    fn path_animation_inline_tokens_are_expanded_without_style_rules() {
        let _g = super::tests::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        super::apply_without_persist(super::Skin::Purple);
        let content = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ui/ac/path_animation.ui"),
        ).unwrap();
        let (comps, _) = huiyu_gui::core::ui::parse_cache::parse_layout_cached("ui/ac/path_animation", &content);
        fn find_button<'a>(c: &'a [huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component]) -> Option<&'a huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component> {
            c.iter().find(|x| x.tag == "Button").or_else(|| c.iter().find_map(|x| find_button(&x.children)))
        }
        let ball = find_button(&comps).expect("path_animation 应有 Button");
        let bg = ball.attributes.get("background-color").map(huiyu_gui::huiyu_gui_ui::tree::style::attr_value_repr);
        assert_eq!(bg.as_deref(), Some("#7a4fe8"), "无 Style 块的页面 inline var(--primary) 也须展开: {bg:?}");
    }
}

#[cfg(test)]
mod all_ui_token_audit {
    use huiyu_gui::huiyu_gui_ui::tree::style::{
        attr_value_repr, expand_inline_style_tokens, ALL_STYLE_PROPS,
    };

    /// 全量 UI 门禁：每个 .ui 的 inline 样式属性（含伪类）里不得残留未展开的 `var(--token)`。
    /// 覆盖主链路与 `update_region` 动态片段两条装载路径——此前无 Style 块的页面与
    /// 动态装载的片段页会停在字面量 token（如 path_animation 移动块白底白字）。
    #[test]
    fn no_unexpanded_inline_style_tokens_across_all_ui() {
        let _g = super::tests::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let tokens = super::Skin::Blue.palette().tokens();
        let ui_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ui");
        fn visit(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { visit(&p, out); }
                else if p.extension().and_then(|s| s.to_str()) == Some("ui") { out.push(p); }
            }
        }
        let mut files = Vec::new();
        visit(&ui_dir, &mut files);
        assert!(files.len() > 100, "应扫描全量 UI 文件");
        for path in &files {
            let content = std::fs::read_to_string(path).unwrap();
            for raw in [false, true] {
                let mut comps = huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout(&content);
                if raw {
                    // 模拟 update_region：不抓 Style 块，直接对整棵原始树展开 inline。
                    expand_inline_style_tokens(&mut comps, &tokens);
                } else {
                    let mut snap = huiyu_gui::huiyu_gui_ui::tree::style::InlineStyleSnapshot::new();
                    huiyu_gui::huiyu_gui_ui::tree::style::capture_inline_styles(&comps, &mut snap);
                    // 不调用 extract_dsl_styles，避免污染进程级全局 Style 规则表。
                    huiyu_gui::huiyu_gui_ui::tree::style::apply_styles_with_tokens(
                        &mut comps, &[], None, &snap, &tokens,
                    );
                }
                fn check(comps: &[huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component], path: &std::path::Path, raw: bool) {
                    for c in comps {
                        if c.tag == "Style" { continue; }
                        for key in ALL_STYLE_PROPS {
                            if let Some(v) = c.attributes.get(*key) {
                                let s = attr_value_repr(v);
                                // `{{}}` 绑定表达式中的 `var(--token)` 由运行期 eval_binding_expr 展开。
                                if s.contains("{{") { continue; }
                                assert!(!s.contains("var(--"),
                                    "{} (raw={}) 的 {} 仍有未展开 token: {}", path.display(), raw, key, s);
                            }
                        }
                        for map in [&c.hover_attributes, &c.pressed_attributes, &c.clicked_attributes, &c.active_attributes] {
                            for (k, v) in map {
                                let s = attr_value_repr(v);
                                if s.contains("{{") { continue; }
                                assert!(!s.contains("var(--"),
                                    "{} (raw={}) 的伪类 {} 仍有未展开 token: {}", path.display(), raw, k, s);
                            }
                        }
                        check(&c.children, path, raw);
                    }
                }
                check(&comps, path, raw);
            }
        }
    }
}
