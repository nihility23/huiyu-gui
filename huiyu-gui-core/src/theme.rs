use huiyu_gui_ui::style::color::Color;
use once_cell::sync::Lazy;
use std::sync::RwLock;

/// 主题类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeType {
    /// 浅色主题
    Light,
    /// 灰色主题
    Gray,
    /// 深灰色主题（默认）
    DarkGray,
}

/// 全局渲染主题，包含所有组件的默认颜色、字体等属性
#[derive(Debug, Clone)]
pub struct Theme {
    // ====== 全局字体 ======
    pub font_family: String,
    pub font_size: f32,

    // ====== 基础颜色 ======
    /// 主色调（用于选中、聚焦、链接等强调元素）
    pub primary_color: Color,
    /// 主色调上的文字/图标颜色
    pub on_primary_color: Color,
    /// 表面背景（卡片、输入框、下拉面板等）
    pub surface_color: Color,
    /// 表面上的文字颜色
    pub on_surface_color: Color,
    /// 整体窗口/页面背景
    pub background_color: Color,
    /// 背景上的文字颜色
    pub on_background_color: Color,
    /// 边框默认颜色
    pub border_color: Color,
    /// 聚焦态边框颜色
    pub border_focused_color: Color,

    // ====== Button 按钮 ======
    pub button_bg_normal: Color,
    pub button_bg_hover: Color,
    pub button_bg_pressed: Color,
    pub button_bg_disabled: Color,
    pub button_border_normal: Color,
    pub button_border_hover: Color,
    pub button_border_pressed: Color,
    pub button_border_disabled: Color,
    pub button_text_color: Color,

    // ====== Label 标签 ======
    pub label_text_color: Color,

    // ====== Input 输入框 ======
    pub input_bg_normal: Color,
    pub input_bg_hover: Color,
    pub input_fg_color: Color,
    pub input_placeholder_color: Color,
    pub input_cursor_color: Color,
    pub input_selection_color: Color,
    pub input_border_normal: Color,
    pub input_border_hover: Color,
    pub input_border_focused: Color,
    pub input_clear_button_bg: Color,
    pub input_clear_x_color: Color,

    // ====== Select 选择器 ======
    pub select_dropdown_bg: Color,
    pub select_option_bg_normal: Color,
    pub select_option_bg_hover: Color,
    pub select_arrow_color: Color,
    pub select_option_text_color: Color,

    // ====== List 列表 ======
    pub list_item_bg_normal: Color,
    pub list_item_bg_hover: Color,
    pub list_item_bg_selected: Color,
    pub list_scrollbar_color: Color,
    /// List 内嵌 Button 正常背景
    pub list_button_bg_normal: Color,
    /// List 内嵌 Button hover 背景
    pub list_button_bg_hover: Color,
    /// List 内嵌 Button 正常文字
    pub list_button_text_normal: Color,
    /// List 内嵌 Button hover 文字
    pub list_button_text_hover: Color,
    /// List 内嵌 Label 文字
    pub list_item_text_color: Color,

    // ====== CheckBox 复选框 ======
    pub checkbox_checked_bg: Color,
    pub checkbox_unchecked_bg: Color,
    pub checkbox_hover_bg: Color,
    pub checkbox_border_normal: Color,
    pub checkbox_border_hover: Color,
    pub checkbox_check_mark_color: Color,
    pub checkbox_text_color: Color,

    // ====== Radio 单选框 ======
    pub radio_selected_dot: Color,
    pub radio_unselected_bg: Color,
    pub radio_border_normal: Color,
    pub radio_border_focused: Color,
    pub radio_text_color: Color,
}

impl Default for Theme {
    fn default() -> Self {
        dark_gray_theme()
    }
}

// ==================== 三种预设主题 ====================

/// 浅色主题（白色背景，深色文字）
pub fn light_theme() -> Theme {
    Theme {
        font_family: "Microsoft YaHei".to_string(),
        font_size: 14.0,
        primary_color: Color::rgb(66, 133, 244),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(255, 255, 255),
        on_surface_color: Color::rgb(33, 33, 33),
        background_color: Color::rgb(245, 245, 245),
        on_background_color: Color::rgb(33, 33, 33),
        border_color: Color::rgb(200, 200, 200),
        border_focused_color: Color::rgb(66, 133, 244),

        button_bg_normal: Color::rgb(240, 240, 240),
        button_bg_hover: Color::rgb(210, 220, 240),
        button_bg_pressed: Color::rgb(180, 200, 235),
        button_bg_disabled: Color::rgb(230, 230, 230),
        button_border_normal: Color::rgb(200, 200, 200),
        button_border_hover: Color::rgb(100, 150, 220),
        button_border_pressed: Color::rgb(66, 120, 200),
        button_border_disabled: Color::rgb(220, 220, 220),
        button_text_color: Color::rgb(33, 33, 33),

        label_text_color: Color::rgb(33, 33, 33),

        input_bg_normal: Color::rgb(255, 255, 255),
        input_bg_hover: Color::rgb(250, 250, 250),
        input_fg_color: Color::rgb(33, 33, 33),
        input_placeholder_color: Color::rgb(160, 160, 160),
        input_cursor_color: Color::rgb(66, 133, 244),
        input_selection_color: Color::rgba(66, 133, 244, 80),
        input_border_normal: Color::rgb(200, 200, 200),
        input_border_hover: Color::rgb(150, 150, 160),
        input_border_focused: Color::rgb(66, 133, 244),
        input_clear_button_bg: Color::rgba(180, 180, 190, 200),
        input_clear_x_color: Color::rgb(100, 100, 110),

        select_dropdown_bg: Color::rgb(255, 255, 255),
        select_option_bg_normal: Color::rgb(255, 255, 255),
        select_option_bg_hover: Color::rgb(235, 240, 250),
        select_arrow_color: Color::rgb(80, 80, 90),
        select_option_text_color: Color::rgb(33, 33, 33),

        list_item_bg_normal: Color::rgb(255, 255, 255),
        list_item_bg_hover: Color::rgb(238, 242, 250),
        list_item_bg_selected: Color::rgba(66, 133, 244, 40),
        list_scrollbar_color: Color::rgba(180, 180, 190, 180),
        list_button_bg_normal: Color::rgb(235, 235, 240),
        list_button_bg_hover: Color::rgb(210, 220, 240),
        list_button_text_normal: Color::rgb(50, 50, 55),
        list_button_text_hover: Color::rgb(30, 30, 35),
        list_item_text_color: Color::rgb(33, 33, 33),

        checkbox_checked_bg: Color::rgb(66, 133, 244),
        checkbox_unchecked_bg: Color::rgb(255, 255, 255),
        checkbox_hover_bg: Color::rgb(238, 242, 250),
        checkbox_border_normal: Color::rgb(200, 200, 200),
        checkbox_border_hover: Color::rgb(150, 150, 170),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(33, 33, 33),

        radio_selected_dot: Color::rgb(66, 133, 244),
        radio_unselected_bg: Color::rgb(255, 255, 255),
        radio_border_normal: Color::rgb(200, 200, 200),
        radio_border_focused: Color::rgb(66, 133, 244),
        radio_text_color: Color::rgb(33, 33, 33),
    }
}

/// 灰色主题（中性灰背景）
pub fn gray_theme() -> Theme {
    Theme {
        font_family: "Microsoft YaHei".to_string(),
        font_size: 14.0,
        primary_color: Color::rgb(80, 130, 220),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(220, 220, 225),
        on_surface_color: Color::rgb(40, 40, 45),
        background_color: Color::rgb(200, 200, 205),
        on_background_color: Color::rgb(40, 40, 45),
        border_color: Color::rgb(160, 160, 170),
        border_focused_color: Color::rgb(80, 130, 220),

        button_bg_normal: Color::rgb(190, 190, 198),
        button_bg_hover: Color::rgb(160, 175, 205),
        button_bg_pressed: Color::rgb(130, 155, 200),
        button_bg_disabled: Color::rgb(180, 180, 188),
        button_border_normal: Color::rgb(160, 160, 170),
        button_border_hover: Color::rgb(100, 140, 210),
        button_border_pressed: Color::rgb(70, 115, 190),
        button_border_disabled: Color::rgb(175, 175, 182),
        button_text_color: Color::rgb(40, 40, 45),

        label_text_color: Color::rgb(40, 40, 45),

        input_bg_normal: Color::rgb(235, 235, 240),
        input_bg_hover: Color::rgb(228, 228, 235),
        input_fg_color: Color::rgb(40, 40, 45),
        input_placeholder_color: Color::rgb(140, 140, 145),
        input_cursor_color: Color::rgb(80, 130, 220),
        input_selection_color: Color::rgba(80, 130, 220, 90),
        input_border_normal: Color::rgb(165, 165, 175),
        input_border_hover: Color::rgb(130, 135, 150),
        input_border_focused: Color::rgb(80, 130, 220),
        input_clear_button_bg: Color::rgba(170, 170, 180, 200),
        input_clear_x_color: Color::rgb(110, 110, 118),

        select_dropdown_bg: Color::rgb(225, 225, 232),
        select_option_bg_normal: Color::rgb(220, 220, 228),
        select_option_bg_hover: Color::rgb(195, 205, 225),
        select_arrow_color: Color::rgb(80, 80, 90),
        select_option_text_color: Color::rgb(40, 40, 45),

        list_item_bg_normal: Color::rgb(222, 222, 228),
        list_item_bg_hover: Color::rgb(200, 208, 222),
        list_item_bg_selected: Color::rgba(80, 130, 220, 55),
        list_scrollbar_color: Color::rgba(160, 160, 172, 180),
        list_button_bg_normal: Color::rgb(195, 195, 205),
        list_button_bg_hover: Color::rgb(170, 182, 208),
        list_button_text_normal: Color::rgb(50, 50, 58),
        list_button_text_hover: Color::rgb(28, 28, 35),
        list_item_text_color: Color::rgb(40, 40, 45),

        checkbox_checked_bg: Color::rgb(80, 130, 220),
        checkbox_unchecked_bg: Color::rgb(222, 222, 228),
        checkbox_hover_bg: Color::rgb(200, 208, 222),
        checkbox_border_normal: Color::rgb(165, 165, 175),
        checkbox_border_hover: Color::rgb(130, 138, 158),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(40, 40, 45),

        radio_selected_dot: Color::rgb(80, 130, 220),
        radio_unselected_bg: Color::rgb(215, 215, 223),
        radio_border_normal: Color::rgb(162, 162, 172),
        radio_border_focused: Color::rgb(80, 130, 220),
        radio_text_color: Color::rgb(40, 40, 45),
    }
}

/// 深灰色主题（当前默认，深色背景+浅色文字）
pub fn dark_gray_theme() -> Theme {
    Theme {
        font_family: "Microsoft YaHei".to_string(),
        font_size: 14.0,
        primary_color: Color::rgb(100, 150, 250),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(50, 50, 55),
        on_surface_color: Color::rgb(220, 220, 220),
        background_color: Color::rgb(38, 38, 42),
        on_background_color: Color::rgb(220, 220, 220),
        border_color: Color::rgb(80, 80, 90),
        border_focused_color: Color::rgb(100, 150, 250),

        button_bg_normal: Color::rgb(80, 80, 85),
        button_bg_hover: Color::rgb(100, 150, 250),
        button_bg_pressed: Color::rgb(80, 130, 200),
        button_bg_disabled: Color::rgb(60, 60, 65),
        button_border_normal: Color::rgb(100, 100, 110),
        button_border_hover: Color::rgb(120, 170, 255),
        button_border_pressed: Color::rgb(60, 110, 180),
        button_border_disabled: Color::rgb(80, 80, 90),
        button_text_color: Color::rgb(220, 220, 220),

        label_text_color: Color::rgb(220, 220, 220),

        input_bg_normal: Color::rgb(50, 50, 55),
        input_bg_hover: Color::rgba(60, 60, 65, 255),
        input_fg_color: Color::rgb(220, 220, 220),
        input_placeholder_color: Color::rgb(120, 120, 120),
        input_cursor_color: Color::rgb(100, 150, 250),
        input_selection_color: Color::rgba(100, 150, 250, 128),
        input_border_normal: Color::rgb(80, 80, 90),
        input_border_hover: Color::rgb(100, 100, 110),
        input_border_focused: Color::rgb(100, 150, 250),
        input_clear_button_bg: Color::rgba(100, 100, 110, 200),
        input_clear_x_color: Color::rgb(200, 200, 200),

        select_dropdown_bg: Color::rgb(45, 45, 50),
        select_option_bg_normal: Color::rgb(60, 60, 70),
        select_option_bg_hover: Color::rgb(70, 70, 80),
        select_arrow_color: Color::rgb(220, 220, 225),
        select_option_text_color: Color::rgb(220, 220, 220),

        list_item_bg_normal: Color::rgb(50, 50, 55),
        list_item_bg_hover: Color::rgb(70, 70, 80),
        list_item_bg_selected: Color::rgba(100, 150, 250, 100),
        list_scrollbar_color: Color::rgba(100, 100, 110, 180),
        list_button_bg_normal: Color::rgb(60, 60, 70),
        list_button_bg_hover: Color::rgb(90, 90, 110),
        list_button_text_normal: Color::rgb(220, 220, 220),
        list_button_text_hover: Color::rgb(255, 255, 255),
        list_item_text_color: Color::rgb(220, 220, 220),

        checkbox_checked_bg: Color::rgb(100, 150, 250),
        checkbox_unchecked_bg: Color::rgb(50, 50, 55),
        checkbox_hover_bg: Color::rgb(70, 70, 80),
        checkbox_border_normal: Color::rgb(100, 100, 110),
        checkbox_border_hover: Color::rgb(120, 120, 130),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(220, 220, 220),

        radio_selected_dot: Color::rgb(64, 158, 255),
        radio_unselected_bg: Color::rgb(55, 55, 65),
        radio_border_normal: Color::rgb(100, 100, 110),
        radio_border_focused: Color::rgb(64, 158, 255),
        radio_text_color: Color::rgb(220, 220, 220),
    }
}

// ==================== 全局主题管理 ====================

static CURRENT_THEME: Lazy<RwLock<Theme>> = Lazy::new(|| RwLock::new(dark_gray_theme()));

/// 获取当前主题的只读引用
pub fn get_theme() -> std::sync::RwLockReadGuard<'static, Theme> {
    CURRENT_THEME.read().unwrap()
}

/// 设置全局主题
pub fn set_theme(theme: Theme) {
    *CURRENT_THEME.write().unwrap() = theme;
}

/// 通过预设类型设置主题
pub fn set_theme_by_type(theme_type: ThemeType) {
    match theme_type {
        ThemeType::Light => set_theme(light_theme()),
        ThemeType::Gray => set_theme(gray_theme()),
        ThemeType::DarkGray => set_theme(dark_gray_theme()),
    }
}
