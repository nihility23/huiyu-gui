//! 主题管理模块
//! 
//! 定义了 GUI 应用的全局主题系统，包括主题类型枚举、主题结构体、
//! 三种预设主题（浅色/灰色/深灰色）以及全局主题的获取与设置接口。
//! 
//! 主题包含了所有 UI 组件（按钮、输入框、列表、复选框等）的默认颜色、
//! 字体等视觉属性，通过全局静态变量 + 读写锁的方式实现运行时切换。

pub use huiyu_gui_ui::style::color::Color;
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
    /// 字体族名称（如 "Microsoft YaHei"）
    pub font_family: String,
    /// 默认字体大小（逻辑像素）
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
    /// 按钮正常状态背景色
    pub button_bg_normal: Color,
    /// 按钮悬停状态背景色
    pub button_bg_hover: Color,
    /// 按钮按下状态背景色
    pub button_bg_pressed: Color,
    /// 按钮禁用状态背景色
    pub button_bg_disabled: Color,
    /// 按钮正常状态边框颜色
    pub button_border_normal: Color,
    /// 按钮悬停状态边框颜色
    pub button_border_hover: Color,
    /// 按钮按下状态边框颜色
    pub button_border_pressed: Color,
    /// 按钮禁用状态边框颜色
    pub button_border_disabled: Color,
    /// 按钮文字颜色
    pub button_text_color: Color,

    // ====== Label 标签 ======
    /// 标签文字颜色
    pub label_text_color: Color,

    // ====== Input 输入框 ======
    /// 输入框正常状态背景色
    pub input_bg_normal: Color,
    /// 输入框悬停状态背景色
    pub input_bg_hover: Color,
    /// 输入框前景（文字）颜色
    pub input_fg_color: Color,
    /// 输入框占位符颜色
    pub input_placeholder_color: Color,
    /// 输入框光标颜色
    pub input_cursor_color: Color,
    /// 输入框选中文字高亮颜色
    pub input_selection_color: Color,
    /// 输入框正常状态边框颜色
    pub input_border_normal: Color,
    /// 输入框悬停状态边框颜色
    pub input_border_hover: Color,
    /// 输入框聚焦状态边框颜色
    pub input_border_focused: Color,
    /// 输入框清除按钮背景色
    pub input_clear_button_bg: Color,
    /// 输入框清除按钮图标（×）颜色
    pub input_clear_x_color: Color,
    /// 输入框禁用状态背景色
    pub input_bg_disabled: Color,
    /// 输入框禁用状态边框颜色
    pub input_border_disabled: Color,
    /// 输入框禁用状态前景（文字）颜色
    pub input_fg_disabled: Color,
    /// 输入框校验错误状态边框颜色（minlength 不满足时）
    pub input_border_error: Color,

    // ====== Select 选择器 ======
    /// 下拉面板背景色
    pub select_dropdown_bg: Color,
    /// 选项正常状态背景色
    pub select_option_bg_normal: Color,
    /// 选项悬停状态背景色
    pub select_option_bg_hover: Color,
    /// 下拉箭头颜色
    pub select_arrow_color: Color,
    /// 选项文字颜色
    pub select_option_text_color: Color,

    // ====== List 列表 ======
    /// 列表项正常状态背景色
    pub list_item_bg_normal: Color,
    /// 列表项悬停状态背景色
    pub list_item_bg_hover: Color,
    /// 列表项选中状态背景色
    pub list_item_bg_selected: Color,
    /// 滚动条颜色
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
    /// 选中状态背景色
    pub checkbox_checked_bg: Color,
    /// 未选中状态背景色
    pub checkbox_unchecked_bg: Color,
    /// 悬停状态背景色
    pub checkbox_hover_bg: Color,
    /// 正常状态边框颜色
    pub checkbox_border_normal: Color,
    /// 悬停状态边框颜色
    pub checkbox_border_hover: Color,
    /// 勾选标记（✓）颜色
    pub checkbox_check_mark_color: Color,
    /// 复选框文字颜色
    pub checkbox_text_color: Color,
    /// 禁用状态背景色
    pub checkbox_bg_disabled: Color,
    /// 禁用状态边框颜色
    pub checkbox_border_disabled: Color,
    /// 禁用状态文字颜色
    pub checkbox_text_disabled: Color,

    // ====== Radio 单选框 ======
    /// 选中圆点颜色
    pub radio_selected_dot: Color,
    /// 未选中状态背景色
    pub radio_unselected_bg: Color,
    /// 正常状态边框颜色
    pub radio_border_normal: Color,
    /// 聚焦状态边框颜色
    pub radio_border_focused: Color,
    /// 单选框文字颜色
    pub radio_text_color: Color,
}

/// 默认主题实现，使用深灰色主题作为默认值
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
        input_bg_disabled: Color::rgb(240, 240, 240),
        input_border_disabled: Color::rgb(220, 220, 220),
        input_fg_disabled: Color::rgb(170, 170, 170),
        input_border_error: Color::rgb(220, 80, 60),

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
        checkbox_bg_disabled: Color::rgb(240, 240, 240),
        checkbox_border_disabled: Color::rgb(220, 220, 220),
        checkbox_text_disabled: Color::rgb(170, 170, 170),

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
        input_bg_disabled: Color::rgb(210, 210, 215),
        input_border_disabled: Color::rgb(195, 195, 200),
        input_fg_disabled: Color::rgb(150, 150, 155),
        input_border_error: Color::rgb(200, 70, 50),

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
        checkbox_bg_disabled: Color::rgb(210, 210, 215),
        checkbox_border_disabled: Color::rgb(195, 195, 200),
        checkbox_text_disabled: Color::rgb(150, 150, 155),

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
        input_bg_hover: Color::rgb(60, 62, 70),
        input_fg_color: Color::rgb(220, 220, 220),
        input_placeholder_color: Color::rgb(120, 120, 120),
        input_cursor_color: Color::rgb(100, 150, 250),
        input_selection_color: Color::rgba(100, 150, 250, 128),
        input_border_normal: Color::rgb(80, 80, 90),
        input_border_hover: Color::rgb(100, 130, 180),
        input_border_focused: Color::rgb(100, 150, 250),
        input_clear_button_bg: Color::rgba(100, 100, 110, 200),
        input_clear_x_color: Color::rgb(200, 200, 200),
        input_bg_disabled: Color::rgb(45, 45, 48),
        input_border_disabled: Color::rgb(65, 65, 72),
        input_fg_disabled: Color::rgb(100, 100, 105),
        input_border_error: Color::rgb(200, 70, 50),

        select_dropdown_bg: Color::rgb(45, 45, 50),
        select_option_bg_normal: Color::rgb(60, 60, 70),
        select_option_bg_hover: Color::rgba(100, 150, 250, 50),
        select_arrow_color: Color::rgb(220, 220, 225),
        select_option_text_color: Color::rgb(220, 220, 220),

        list_item_bg_normal: Color::rgb(50, 50, 55),
        list_item_bg_hover: Color::rgba(100, 150, 250, 40),
        list_item_bg_selected: Color::rgba(100, 150, 250, 100),
        list_scrollbar_color: Color::rgba(100, 100, 110, 180),
        list_button_bg_normal: Color::rgb(60, 60, 70),
        list_button_bg_hover: Color::rgb(80, 110, 170),
        list_button_text_normal: Color::rgb(220, 220, 220),
        list_button_text_hover: Color::rgb(255, 255, 255),
        list_item_text_color: Color::rgb(220, 220, 220),

        checkbox_checked_bg: Color::rgb(100, 150, 250),
        checkbox_unchecked_bg: Color::rgb(50, 50, 55),
        checkbox_hover_bg: Color::rgb(70, 80, 100),
        checkbox_border_normal: Color::rgb(100, 100, 110),
        checkbox_border_hover: Color::rgb(100, 150, 250),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(220, 220, 220),
        checkbox_bg_disabled: Color::rgb(45, 45, 48),
        checkbox_border_disabled: Color::rgb(65, 65, 72),
        checkbox_text_disabled: Color::rgb(100, 100, 105),

        radio_selected_dot: Color::rgb(64, 158, 255),
        radio_unselected_bg: Color::rgb(55, 55, 65),
        radio_border_normal: Color::rgb(100, 100, 110),
        radio_border_focused: Color::rgb(64, 158, 255),
        radio_text_color: Color::rgb(220, 220, 220),
    }
}

// ==================== 全局主题管理 ====================

/// 当前全局主题实例，使用懒初始化 + 读写锁保证线程安全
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
