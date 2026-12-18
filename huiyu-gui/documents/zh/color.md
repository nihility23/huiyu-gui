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

## 渐变色（linear-gradient）

`background-color` 与 `border-color` 支持 CSS 风格的 **线性渐变** `linear-gradient(...)`。渐变由渲染后端按图形包围盒原生绘制，填充与描边均适用。

> ⚠️ 在 `.ui` DSL 中，渐变值**必须整体加双引号**——词法器把 `,`、`;` 视为分隔符且不识别括号，加引号后整串作为一个字符串属性值解析。

### 语法

```
linear-gradient(<方向>, <色标1> [<位置1>%], <色标2> [<位置2>%], ...)
```

| 部分 | 说明 | 可选值 |
|------|------|--------|
| 方向 | 渐变走向 | 8 个关键字：`to right` / `to left` / `to top` / `to bottom` / `to top left` / `to top right` / `to bottom left` / `to bottom right`；或角度 `Ndeg`（如 `45deg`、`90deg`） |
| 色标 | 颜色 + 可选位置 | 颜色写法同上表（`#rrggbb` / `#rrggbbaa` / 英文色名），可选追加 `位置%`（如 `#30cfd0 20%`）；**至少 2 个色标**，缺省位置时按色标数均分 |

```qml
Button { background-color: "linear-gradient(to right, #30cfd0, #330867)" }
Label  { background-color: "linear-gradient(45deg, #a1c4fd, #c2e9fb)" }
Input  { border-color: "linear-gradient(to bottom, #6496fa, #ec6fed)" border-width: 2 }
```

::: tip 范围说明
- 本期渐变仅支持**背景色** `background-color` 与**边框色** `border-color`。
- **文字色 `color` 暂不支持渐变**（文字走单色字形光栅化，需另建遮罩填充路径）。`color` 写 `linear-gradient(...)` 不会静默忽略：解析期经统一诊断出口报一条降级告警并提示改用纯色；渐变只用于 `background-color` / `border-color`。
:::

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
