//! 主题管理模块
//! 
//! 定义了 GUI 应用的全局主题系统，包括主题类型枚举、主题结构体、
//! 三种预设主题（浅色/灰色/深灰色）以及全局主题的获取与设置接口。
//! 
//! 主题包含了所有 UI 组件（按钮、输入框、列表、复选框等）的默认颜色、
//! 字体等视觉属性，通过全局静态变量 + 读写锁的方式实现运行时切换。

pub use huiyu_gui_ui::style::color::Color;
use once_cell::sync::Lazy;
use std::collections::HashMap;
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
    ///  通用焦点环颜色：注册表为「无自带焦点态」的可聚焦件（Button/CheckBox/Link…）
    /// 代画的键盘焦点描边取此色。**默认取强调色**（与 `primary_color` 同值），杜绝硬编码。
    pub focus_ring_color: Color,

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

    // ====== Dialog / Popup 浮层 ======
    /// 对话框 / 弹出面板的默认背景色（未显式设置 background-color 时使用的「底色」）
    pub dialog_bg_color: Color,
    /// 模态遮罩（半透明蒙版）颜色
    pub dialog_mask_color: Color,
    /// 标题栏背景色（Dialog / Drawer 顶部标题条的填充色）
    pub dialog_title_bg_color: Color,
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
        // Element Plus 浅色令牌：主色 #409EFF · 文字 #303133/#606266/#909399 · 边框 #dcdfe6
        primary_color: Color::rgb(64, 158, 255),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(255, 255, 255),
        on_surface_color: Color::rgb(48, 49, 51),
        background_color: Color::rgb(242, 243, 245),
        on_background_color: Color::rgb(48, 49, 51),
        border_color: Color::rgb(220, 223, 230),
        border_focused_color: Color::rgb(64, 158, 255),
        focus_ring_color: Color::rgb(64, 158, 255),

        button_bg_normal: Color::rgb(255, 255, 255),
        button_bg_hover: Color::rgb(236, 245, 255),
        button_bg_pressed: Color::rgb(217, 236, 255),
        button_bg_disabled: Color::rgb(245, 247, 250),
        button_border_normal: Color::rgb(220, 223, 230),
        button_border_hover: Color::rgb(160, 207, 255),
        button_border_pressed: Color::rgb(64, 158, 255),
        button_border_disabled: Color::rgb(235, 238, 245),
        button_text_color: Color::rgb(96, 98, 102),

        label_text_color: Color::rgb(48, 49, 51),

        input_bg_normal: Color::rgb(255, 255, 255),
        input_bg_hover: Color::rgb(255, 255, 255),
        input_fg_color: Color::rgb(96, 98, 102),
        input_placeholder_color: Color::rgb(168, 171, 178),
        input_cursor_color: Color::rgb(64, 158, 255),
        input_selection_color: Color::rgba(64, 158, 255, 80),
        input_border_normal: Color::rgb(220, 223, 230),
        input_border_hover: Color::rgb(192, 196, 204),
        input_border_focused: Color::rgb(64, 158, 255),
        input_clear_button_bg: Color::rgba(168, 171, 178, 150),
        input_clear_x_color: Color::rgb(168, 171, 178),
        input_bg_disabled: Color::rgb(245, 247, 250),
        input_border_disabled: Color::rgb(235, 238, 245),
        input_fg_disabled: Color::rgb(192, 196, 204),
        input_border_error: Color::rgb(245, 108, 108),

        select_dropdown_bg: Color::rgb(255, 255, 255),
        select_option_bg_normal: Color::rgb(255, 255, 255),
        select_option_bg_hover: Color::rgb(245, 247, 250),
        select_arrow_color: Color::rgb(168, 171, 178),
        select_option_text_color: Color::rgb(96, 98, 102),

        list_item_bg_normal: Color::rgb(255, 255, 255),
        list_item_bg_hover: Color::rgb(245, 247, 250),
        list_item_bg_selected: Color::rgba(64, 158, 255, 40),
        list_scrollbar_color: Color::rgba(144, 147, 153, 180),
        list_button_bg_normal: Color::rgb(245, 247, 250),
        list_button_bg_hover: Color::rgb(236, 245, 255),
        list_button_text_normal: Color::rgb(96, 98, 102),
        list_button_text_hover: Color::rgb(64, 158, 255),
        list_item_text_color: Color::rgb(96, 98, 102),

        checkbox_checked_bg: Color::rgb(64, 158, 255),
        checkbox_unchecked_bg: Color::rgb(255, 255, 255),
        checkbox_hover_bg: Color::rgb(236, 245, 255),
        checkbox_border_normal: Color::rgb(220, 223, 230),
        checkbox_border_hover: Color::rgb(64, 158, 255),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(96, 98, 102),
        checkbox_bg_disabled: Color::rgb(245, 247, 250),
        checkbox_border_disabled: Color::rgb(235, 238, 245),
        checkbox_text_disabled: Color::rgb(192, 196, 204),

        radio_selected_dot: Color::rgb(64, 158, 255),
        radio_unselected_bg: Color::rgb(255, 255, 255),
        radio_border_normal: Color::rgb(220, 223, 230),
        radio_border_focused: Color::rgb(64, 158, 255),
        radio_text_color: Color::rgb(96, 98, 102),

        dialog_bg_color: Color::rgb(255, 255, 255),
        dialog_mask_color: Color::rgba(0, 0, 0, 128),
        dialog_title_bg_color: Color::rgb(245, 247, 250),
    }
}

/// 灰色主题（中性灰背景）
pub fn gray_theme() -> Theme {
    Theme {
        font_family: "Microsoft YaHei".to_string(),
        font_size: 14.0,
        // Element 中性浅灰变体：主色沿用 #409EFF · 底色取 Element 填充梯度 #f0f2f5/#ebedf0
        primary_color: Color::rgb(64, 158, 255),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(240, 242, 245),
        on_surface_color: Color::rgb(48, 49, 51),
        background_color: Color::rgb(235, 237, 240),
        on_background_color: Color::rgb(48, 49, 51),
        border_color: Color::rgb(220, 223, 230),
        border_focused_color: Color::rgb(64, 158, 255),
        focus_ring_color: Color::rgb(64, 158, 255),

        button_bg_normal: Color::rgb(245, 247, 250),
        button_bg_hover: Color::rgb(236, 245, 255),
        button_bg_pressed: Color::rgb(217, 236, 255),
        button_bg_disabled: Color::rgb(240, 242, 245),
        button_border_normal: Color::rgb(220, 223, 230),
        button_border_hover: Color::rgb(160, 207, 255),
        button_border_pressed: Color::rgb(64, 158, 255),
        button_border_disabled: Color::rgb(235, 238, 245),
        button_text_color: Color::rgb(96, 98, 102),

        label_text_color: Color::rgb(48, 49, 51),

        input_bg_normal: Color::rgb(245, 247, 250),
        input_bg_hover: Color::rgb(250, 251, 252),
        input_fg_color: Color::rgb(96, 98, 102),
        input_placeholder_color: Color::rgb(168, 171, 178),
        input_cursor_color: Color::rgb(64, 158, 255),
        input_selection_color: Color::rgba(64, 158, 255, 80),
        input_border_normal: Color::rgb(220, 223, 230),
        input_border_hover: Color::rgb(192, 196, 204),
        input_border_focused: Color::rgb(64, 158, 255),
        input_clear_button_bg: Color::rgba(168, 171, 178, 150),
        input_clear_x_color: Color::rgb(168, 171, 178),
        input_bg_disabled: Color::rgb(240, 242, 245),
        input_border_disabled: Color::rgb(235, 238, 245),
        input_fg_disabled: Color::rgb(192, 196, 204),
        input_border_error: Color::rgb(245, 108, 108),

        select_dropdown_bg: Color::rgb(245, 247, 250),
        select_option_bg_normal: Color::rgb(245, 247, 250),
        select_option_bg_hover: Color::rgb(235, 238, 245),
        select_arrow_color: Color::rgb(168, 171, 178),
        select_option_text_color: Color::rgb(96, 98, 102),

        list_item_bg_normal: Color::rgb(245, 247, 250),
        list_item_bg_hover: Color::rgb(235, 238, 245),
        list_item_bg_selected: Color::rgba(64, 158, 255, 40),
        list_scrollbar_color: Color::rgba(144, 147, 153, 180),
        list_button_bg_normal: Color::rgb(235, 238, 245),
        list_button_bg_hover: Color::rgb(236, 245, 255),
        list_button_text_normal: Color::rgb(96, 98, 102),
        list_button_text_hover: Color::rgb(64, 158, 255),
        list_item_text_color: Color::rgb(96, 98, 102),

        checkbox_checked_bg: Color::rgb(64, 158, 255),
        checkbox_unchecked_bg: Color::rgb(245, 247, 250),
        checkbox_hover_bg: Color::rgb(236, 245, 255),
        checkbox_border_normal: Color::rgb(220, 223, 230),
        checkbox_border_hover: Color::rgb(64, 158, 255),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(96, 98, 102),
        checkbox_bg_disabled: Color::rgb(240, 242, 245),
        checkbox_border_disabled: Color::rgb(235, 238, 245),
        checkbox_text_disabled: Color::rgb(192, 196, 204),

        radio_selected_dot: Color::rgb(64, 158, 255),
        radio_unselected_bg: Color::rgb(245, 247, 250),
        radio_border_normal: Color::rgb(220, 223, 230),
        radio_border_focused: Color::rgb(64, 158, 255),
        radio_text_color: Color::rgb(96, 98, 102),

        dialog_bg_color: Color::rgb(240, 242, 245),
        dialog_mask_color: Color::rgba(0, 0, 0, 128),
        dialog_title_bg_color: Color::rgb(235, 238, 245),
    }
}

/// 深灰色主题（当前默认，深色背景+浅色文字）
pub fn dark_gray_theme() -> Theme {
    Theme {
        font_family: "Microsoft YaHei".to_string(),
        font_size: 14.0,
        // Element Plus 暗色令牌：主色 #409EFF · 文字 #e5eaf3/#cfd3dc/#909399 · 边框 #4c4d4f · 底色 #141414/#1d1e1f
        primary_color: Color::rgb(64, 158, 255),
        on_primary_color: Color::rgb(255, 255, 255),
        surface_color: Color::rgb(29, 30, 31),
        on_surface_color: Color::rgb(229, 234, 243),
        background_color: Color::rgb(20, 20, 20),
        on_background_color: Color::rgb(229, 234, 243),
        border_color: Color::rgb(76, 77, 79),
        border_focused_color: Color::rgb(64, 158, 255),
        focus_ring_color: Color::rgb(64, 158, 255),

        button_bg_normal: Color::rgb(29, 30, 31),
        button_bg_hover: Color::rgb(64, 158, 255),
        button_bg_pressed: Color::rgb(51, 126, 204),
        button_bg_disabled: Color::rgb(20, 20, 20),
        button_border_normal: Color::rgb(76, 77, 79),
        button_border_hover: Color::rgb(102, 177, 255),
        button_border_pressed: Color::rgb(51, 126, 204),
        button_border_disabled: Color::rgb(55, 56, 58),
        button_text_color: Color::rgb(207, 211, 220),

        label_text_color: Color::rgb(229, 234, 243),

        input_bg_normal: Color::rgb(20, 20, 20),
        input_bg_hover: Color::rgb(29, 30, 31),
        input_fg_color: Color::rgb(229, 234, 243),
        input_placeholder_color: Color::rgb(141, 144, 149),
        input_cursor_color: Color::rgb(64, 158, 255),
        input_selection_color: Color::rgba(64, 158, 255, 128),
        input_border_normal: Color::rgb(76, 77, 79),
        input_border_hover: Color::rgb(88, 88, 91),
        input_border_focused: Color::rgb(64, 158, 255),
        input_clear_button_bg: Color::rgba(111, 114, 119, 200),
        input_clear_x_color: Color::rgb(163, 166, 173),
        input_bg_disabled: Color::rgb(16, 16, 16),
        input_border_disabled: Color::rgb(49, 50, 51),
        input_fg_disabled: Color::rgb(111, 114, 119),
        input_border_error: Color::rgb(245, 108, 108),

        select_dropdown_bg: Color::rgb(29, 30, 31),
        select_option_bg_normal: Color::rgb(29, 30, 31),
        select_option_bg_hover: Color::rgb(38, 39, 39),
        select_arrow_color: Color::rgb(163, 166, 173),
        select_option_text_color: Color::rgb(207, 211, 220),

        list_item_bg_normal: Color::rgb(20, 20, 20),
        list_item_bg_hover: Color::rgb(38, 39, 39),
        list_item_bg_selected: Color::rgba(64, 158, 255, 80),
        list_scrollbar_color: Color::rgba(111, 114, 119, 180),
        list_button_bg_normal: Color::rgb(29, 30, 31),
        list_button_bg_hover: Color::rgb(64, 158, 255),
        list_button_text_normal: Color::rgb(207, 211, 220),
        list_button_text_hover: Color::rgb(255, 255, 255),
        list_item_text_color: Color::rgb(207, 211, 220),

        checkbox_checked_bg: Color::rgb(64, 158, 255),
        checkbox_unchecked_bg: Color::rgb(20, 20, 20),
        checkbox_hover_bg: Color::rgb(38, 39, 39),
        checkbox_border_normal: Color::rgb(76, 77, 79),
        checkbox_border_hover: Color::rgb(64, 158, 255),
        checkbox_check_mark_color: Color::rgb(255, 255, 255),
        checkbox_text_color: Color::rgb(207, 211, 220),
        checkbox_bg_disabled: Color::rgb(16, 16, 16),
        checkbox_border_disabled: Color::rgb(49, 50, 51),
        checkbox_text_disabled: Color::rgb(111, 114, 119),

        radio_selected_dot: Color::rgb(64, 158, 255),
        radio_unselected_bg: Color::rgb(20, 20, 20),
        radio_border_normal: Color::rgb(76, 77, 79),
        radio_border_focused: Color::rgb(64, 158, 255),
        radio_text_color: Color::rgb(207, 211, 220),

        dialog_bg_color: Color::rgb(29, 30, 31),
        dialog_mask_color: Color::rgba(0, 0, 0, 153),
        dialog_title_bg_color: Color::rgb(38, 39, 39),
    }
}

// ==================== 全局主题管理 ====================

/// 当前全局主题实例，使用懒初始化 + 读写锁保证线程安全
static CURRENT_THEME: Lazy<RwLock<Theme>> = Lazy::new(|| RwLock::new(dark_gray_theme()));

/// 命名主题注册表：主题名 -> 主题模板。
///
/// 启动即预注册三个预设（`light` / `gray` / `dark_gray`），用户既可在 Rust 侧调用
/// [`register_theme`] 注册自定义主题，也可在 `.ui` 文件里用 `Theme { ... }` 块声明（由
/// [`extract_dsl_themes`] 在解析期提取并注册）。注册后需经 [`set_theme_by_name`] 应用。
static THEME_REGISTRY: Lazy<RwLock<HashMap<String, Theme>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("light".to_string(), light_theme());
    map.insert("gray".to_string(), gray_theme());
    map.insert("dark_gray".to_string(), dark_gray_theme());
    RwLock::new(map)
});

/// 当前生效主题的名称，用于 `extends` 继承基准与运行时查询。
static CURRENT_THEME_NAME: Lazy<RwLock<String>> = Lazy::new(|| RwLock::new("dark_gray".to_string()));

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
    let (name, theme) = match theme_type {
        ThemeType::Light => ("light", light_theme()),
        ThemeType::Gray => ("gray", gray_theme()),
        ThemeType::DarkGray => ("dark_gray", dark_gray_theme()),
    };
    set_theme(theme);
    *CURRENT_THEME_NAME.write().unwrap() = name.to_string();
}

// ==================== 自定义主题注册与命名切换 ====================

/// 注册（或覆盖）一个命名主题。注册本身不改变当前生效主题，需再调用 [`set_theme_by_name`] 应用。
pub fn register_theme(name: &str, theme: Theme) {
    THEME_REGISTRY.write().unwrap().insert(name.to_string(), theme);
}

/// 按名称获取已注册主题的克隆；不存在返回 `None`。
pub fn get_registered_theme(name: &str) -> Option<Theme> {
    THEME_REGISTRY.read().unwrap().get(name).cloned()
}

/// 列出所有已注册主题的名称。
pub fn list_themes() -> Vec<String> {
    THEME_REGISTRY.read().unwrap().keys().cloned().collect()
}

/// 当前生效主题的名称。
pub fn current_theme_name() -> String {
    CURRENT_THEME_NAME.read().unwrap().clone()
}

/// 按名称应用主题：命中注册表则切换并记录名称、返回 `true`；未命中保持现状返回 `false`。
pub fn set_theme_by_name(name: &str) -> bool {
    match get_registered_theme(name) {
        Some(theme) => {
            set_theme(theme);
            *CURRENT_THEME_NAME.write().unwrap() = name.to_string();
            true
        }
        None => false,
    }
}

// ==================== DSL `Theme { ... }` 块支持 ====================

/// 从 DSL `Theme { ... }` 组件构造主题（不含注册副作用）。
///
/// 约定属性（键名连字符/下划线均可）：
/// - `name`：**必填**，主题名（注册键）。
/// - `extends`：可选，继承的已注册主题名作为基准模板（缺省为 `dark_gray`）；未列出的字段沿用基准。
/// - `active`：可选布尔，为 `true` 时注册后立即应用为当前主题。
/// - 其余按字段名覆盖：颜色字段（如 `primary-color`、`surface-color`）取 `#rrggbb`；
///   `font-family` 取字符串，`font-size` 取数值。
///
/// 返回 `(name, theme, active)`；`name` 缺失时返回 `None`。
pub fn theme_from_component(
    comp: &huiyu_gui_ui::tree::tokenizer::Component,
) -> Option<(String, Theme, bool)> {
    use huiyu_gui_ui::tree::tokenizer::AttrValue;

    let name = attr_str(comp, "name")?;
    let base = attr_str(comp, "extends")
        .or_else(|| attr_str(comp, "extend"))
        .and_then(|b| get_registered_theme(&b))
        .unwrap_or_else(dark_gray_theme);
    let active = matches!(comp.attributes.get("active"), Some(AttrValue::Bool(true)));

    let mut theme = base;
    if let Some(f) = attr_str(comp, "font-family") {
        theme.font_family = f;
    }
    if let Some(s) = attr_num(comp, "font-size") {
        theme.font_size = s;
    }

    // 逐颜色字段覆盖：键名同时尝试下划线与连字符两种写法。
    macro_rules! set_color_fields {
        ($($field:ident),* $(,)?) => {
            $(
                if let Some(c) = attr_color(comp, stringify!($field)) {
                    theme.$field = c;
                }
            )*
        };
    }
    set_color_fields!(
        primary_color, on_primary_color, surface_color, on_surface_color,
        background_color, on_background_color, border_color, border_focused_color,
        focus_ring_color,
        button_bg_normal, button_bg_hover, button_bg_pressed, button_bg_disabled,
        button_border_normal, button_border_hover, button_border_pressed, button_border_disabled,
        button_text_color, label_text_color,
        input_bg_normal, input_bg_hover, input_fg_color, input_placeholder_color,
        input_cursor_color, input_selection_color, input_border_normal, input_border_hover,
        input_border_focused, input_clear_button_bg, input_clear_x_color, input_bg_disabled,
        input_border_disabled, input_fg_disabled, input_border_error,
        select_dropdown_bg, select_option_bg_normal, select_option_bg_hover, select_arrow_color,
        select_option_text_color,
        list_item_bg_normal, list_item_bg_hover, list_item_bg_selected, list_scrollbar_color,
        list_button_bg_normal, list_button_bg_hover, list_button_text_normal,
        list_button_text_hover, list_item_text_color,
        checkbox_checked_bg, checkbox_unchecked_bg, checkbox_hover_bg, checkbox_border_normal,
        checkbox_border_hover, checkbox_check_mark_color, checkbox_text_color,
        checkbox_bg_disabled, checkbox_border_disabled, checkbox_text_disabled,
        radio_selected_dot, radio_unselected_bg, radio_border_normal, radio_border_focused,
        radio_text_color,
        dialog_bg_color, dialog_mask_color, dialog_title_bg_color,
    );

    Some((name, theme, active))
}

/// 扫描顶层组件，提取并注册其中的 `Theme { ... }` 块，并将其从组件列表中移除
/// （使主题声明不会被当作普通 widget 参与布局/构建）。就地修改 `components`。
pub fn extract_dsl_themes(components: &mut Vec<huiyu_gui_ui::tree::tokenizer::Component>) {
    let mut i = 0;
    while i < components.len() {
        if components[i].tag == "Theme" {
            let comp = components.remove(i);
            match theme_from_component(&comp) {
                Some((name, theme, active)) => {
                    register_theme(&name, theme);
                    if active {
                        set_theme_by_name(&name);
                    }
                    tracing::debug!("已注册 DSL 主题: {}{}", name, if active { "（已应用）" } else { "" });
                }
                None => {
                    tracing::debug!("DSL Theme 块缺少 name 属性，已忽略");
                }
            }
            // 移除后不推进 i，继续检查同一位置的新元素
        } else {
            i += 1;
        }
    }
}

/// 读取组件属性字符串值（键名兼容连字符/下划线）。
fn attr_str(
    comp: &huiyu_gui_ui::tree::tokenizer::Component,
    field: &str,
) -> Option<String> {
    use huiyu_gui_ui::tree::tokenizer::AttrValue;
    let hyphen = field.replace('_', "-");
    comp.attributes
        .get(field)
        .or_else(|| comp.attributes.get(hyphen.as_str()))
        .and_then(|v| match v {
            AttrValue::String(s) => Some(s.clone()),
            _ => None,
        })
}

/// 读取组件属性数值（键名兼容连字符/下划线，忽略单位）。
fn attr_num(
    comp: &huiyu_gui_ui::tree::tokenizer::Component,
    field: &str,
) -> Option<f32> {
    use huiyu_gui_ui::tree::tokenizer::AttrValue;
    let hyphen = field.replace('_', "-");
    comp.attributes
        .get(field)
        .or_else(|| comp.attributes.get(hyphen.as_str()))
        .and_then(|v| match v {
            AttrValue::Number(n, _) => Some(*n),
            _ => None,
        })
}

/// 读取组件属性颜色（键名兼容连字符/下划线；兼容 Color 与 String 两种存法）。
fn attr_color(
    comp: &huiyu_gui_ui::tree::tokenizer::Component,
    field: &str,
) -> Option<Color> {
    use huiyu_gui_ui::tree::tokenizer::AttrValue;
    let hyphen = field.replace('_', "-");
    comp.attributes
        .get(field)
        .or_else(|| comp.attributes.get(hyphen.as_str()))
        .and_then(|v| match v {
            AttrValue::Color(s) => crate::ui::builder::parse_color(s),
            AttrValue::String(s) => crate::ui::builder::parse_color(s),
            _ => None,
        })
}
