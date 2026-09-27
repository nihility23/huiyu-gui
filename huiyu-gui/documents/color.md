# Color 色彩

## 概述

Huiyu GUI 采用统一的 **主题（Theme）** 系统管理所有组件的默认配色与字体。框架内置三套预设主题：浅色（Light）、灰色（Gray）、深灰色（DarkGray，默认）。组件未显式设置颜色时，一律取自当前主题。

## 颜色值写法

`.ui` 中的颜色属性支持两种写法：

| 写法 | 说明 | 示例 |
|------|------|------|
| `#rrggbb` | 十六进制 RGB | `#4c8bf5` |
| `#rrggbbaa` | 十六进制 RGBA（含透明度） | `#4c8bf580` |
| 颜色关键字 | 内置英文色名 | `red` / `green` / `blue` / `white` / `black` / `yellow` / `cyan` / `magenta` / `orange` / `purple` / `pink` / `gray` / `lightgray` / `darkgray` / `brown` / `transparent` |

```qml
Button { background-color: #4c8bf5 }
Label  { color: white }
Divider{ color: #66667080 }
```

## 主题核心色板（深灰默认主题）

| 语义 | 主题字段 | 色值 |
|------|----------|------|
| 主色调 primary | `primary_color` | `#6496fa` |
| 主色上的文字 | `on_primary_color` | `#ffffff` |
| 表面背景（卡片/输入框/下拉） | `surface_color` | `#323237` |
| 表面文字 | `on_surface_color` | `#dcdcdc` |
| 窗口/页面背景 | `background_color` | `#26262a` |
| 背景文字 | `on_background_color` | `#dcdcdc` |
| 默认边框 | `border_color` | `#50505a` |
| 聚焦边框 | `border_focused_color` | `#6496fa` |

## 切换主题（Rust 侧）

```rust
use huiyu_gui_core::theme::{set_theme_by_type, ThemeType};

// 应用启动时设置全局主题
set_theme_by_type(ThemeType::Light);
```

也可通过 `set_theme(Theme { ... })` 传入自定义主题实例，覆盖任意字段。

## 组件语义色（节选）

| 组件 | 关注点 | 主题字段 |
|------|--------|----------|
| Button | 正常 / 悬停 / 按下 / 禁用背景 | `button_bg_normal` / `button_bg_hover` / `button_bg_pressed` / `button_bg_disabled` |
| Input | 占位符 / 光标 / 选中高亮 | `input_placeholder_color` / `input_cursor_color` / `input_selection_color` |
| Select | 下拉背景 / 选项悬停 | `select_dropdown_bg` / `select_option_bg_hover` |
| List | 条目悬停 / 选中 / 滚动条 | `list_item_bg_hover` / `list_item_bg_selected` / `list_scrollbar_color` |
| CheckBox | 选中背景 / 勾选标记 | `checkbox_checked_bg` / `checkbox_check_mark_color` |
| Radio | 选中圆点 | `radio_selected_dot` |

## 相关组件

- [Border 边框](border.md)
- [Button 按钮](button.md)
