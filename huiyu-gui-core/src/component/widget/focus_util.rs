//! M33·K1 键盘焦点遍历的**公共口径**（写死文档、不靠猜）：
//! - [`is_focusable_tag`]：可聚焦标签白名单——命中者才进 Tab 焦点链；
//! - [`needs_generic_focus_ring`]：哪些可聚焦件需由注册表**代画**通用焦点环。
//!
//! 权威文档见 `documents/focus_navigation.md`。逐件可用 DSL `focusable: false` 显式 opt-out，
//! 无需新增标签即可退出遍历（消费点见 `widget_trait::collect_focus_chain`）。
//!
//! 设计约束：本模块只判**标签**，不读任何属性字符串（属性消费点在 widget_trait / widget_factory），
//! 以保持纯函数、无依赖、易单测。

/// 可聚焦标签白名单：命中者进入 Tab 焦点链（可再被 `focusable: false` 逐件排除）。
///
/// 口径：**只列实际具备键盘语义的组件**（首版取有焦点/交互响应者），不做「凡是件都能聚焦」的泛化。
/// `TimePicker` 等仓内无对应 widget 的标签不列入（写了也不建件、无从聚焦）。
pub fn is_focusable_tag(tag: &str) -> bool {
    matches!(
        tag,
        "Button"
            | "Input"
            | "TextArea"
            | "RichEditor"
            | "Code"
            | "Select"
            | "DatePicker"
            | "ColorPicker"
            | "Cascader"
            | "TreeSelect"
            | "CheckBox"
            | "Switch"
            | "Radio"
            | "Slider"
            | "Link"
            | "List"
            | "Tree"
            | "Table"
            | "Tab"
    )
}

/// 是否需由注册表**代画**通用焦点环。
///
/// 口径与 `set_widget_focused_state` 严格对齐：仅对**会被置起自身 `is_focused`、进而在其
/// `render` 里自绘聚焦边界**的件（Input/TextArea/RichEditor/Code/Select）跳过通用环（避免「双框」）。
/// 其余可聚焦件（Button/CheckBox/Switch/Radio/Link/List/Tree/Table/Tab/DatePicker/…）无自带焦点态，
/// 一律返回 `true` 交注册表画环——否则它们在 Tab 后毫无视觉反馈（比可能的双框更糟）。
pub fn needs_generic_focus_ring(tag: &str) -> bool {
    if !is_focusable_tag(tag) {
        return false;
    }
    !matches!(tag, "Input" | "TextArea" | "RichEditor" | "Code" | "Select")
}

/// 「放行 Tab 做缩进」的文本编辑件：聚焦于这些件时，Tab 键应交回组件本身（插缩进/制表符），
/// 而非触发焦点遍历。单行 `Input` 不在此列（其 Tab 语义为「移到下一焦点件」）。
pub fn eats_tab_for_indent_tag(tag: &str) -> bool {
    matches!(tag, "TextArea" | "RichEditor" | "Code")
}

/// 按 **Enter** 合成一条 `@click`（键盘激活）的可聚焦件。刻意收窄到「Enter 即触发」语义明确、
/// 且不与其他 Enter 既有行为冲突者：Button / Link。Select（Enter 选中展开项）、Table/Tab 等的 Enter
/// 仍由既有逐件 `handle_key` 处理，故不在此列（避免回归）。
pub fn enter_activates_tag(tag: &str) -> bool {
    matches!(tag, "Button" | "Link")
}

/// 按 **空格** 合成一条 `@click`（键盘激活）的可聚焦件。Button/Link 之外，勾选类
/// （CheckBox/Switch/Radio）按惯例空格切换——但其切换语义走自身 `@change`（鼠标点击路径），
/// 合成 `@click` 仅在件实现了 `Clickable` 时才生效，未实现则无副作用（诚实边界：富交互件的键盘
/// 激活语义留待后续里程碑）。文本类件的空格须留给打字，绝不在列。
pub fn space_activates_tag(tag: &str) -> bool {
    matches!(tag, "Button" | "Link" | "CheckBox" | "Switch" | "Radio")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_lists_only_keyboard_semantic_widgets() {
        for t in [
            "Button", "Input", "TextArea", "RichEditor", "Code", "Select", "DatePicker", "ColorPicker",
            "Cascader", "TreeSelect", "CheckBox", "Switch", "Radio", "Slider", "Link", "List", "Tree",
            "Table", "Tab",
        ] {
            assert!(is_focusable_tag(t), "{t} 应为可聚焦");
        }
        // 非交互 / 无键盘语义件不入白名单。
        for t in ["Label", "Image", "Divider", "Icon", "VLayout", "HLayout", "ScrollView", "Progress", "Loading", "TimePicker"] {
            assert!(!is_focusable_tag(t), "{t} 不应为可聚焦");
        }
    }

    #[test]
    fn generic_ring_skips_self_drawn_focus_borders() {
        // 会被置 is_focused、自绘聚焦边界的件：不画通用环（与 set_widget_focused_state 口径一致）。
        for t in ["Input", "TextArea", "RichEditor", "Code", "Select"] {
            assert!(!needs_generic_focus_ring(t), "{t} 自绘焦点边界，应跳过通用环");
        }
        // 其余可聚焦件（无自带焦点态）：一律画通用环，否则 Tab 后无视觉反馈。
        for t in ["Button", "CheckBox", "Switch", "Radio", "Link", "List", "Tree", "Table", "Tab", "DatePicker", "Slider"] {
            assert!(needs_generic_focus_ring(t), "{t} 应画通用焦点环");
        }
        // 非可聚焦件：不画环。
        assert!(!needs_generic_focus_ring("Label"));
    }

    #[test]
    fn keyboard_activation_sets_are_narrow_and_disjoint_from_text() {
        assert!(enter_activates_tag("Button"));
        assert!(enter_activates_tag("Link"));
        assert!(!enter_activates_tag("Select")); // Select 的 Enter 走既有展开项选中
        assert!(!enter_activates_tag("TextArea")); // 文本件 Enter 换行
        assert!(space_activates_tag("CheckBox"));
        assert!(space_activates_tag("Button"));
        assert!(!space_activates_tag("Input")); // 空格须留给打字
        assert!(!space_activates_tag("TextArea"));
    }

    #[test]
    fn tab_indent_pass_through_covers_multiline_text() {
        assert!(eats_tab_for_indent_tag("TextArea"));
        assert!(eats_tab_for_indent_tag("RichEditor"));
        assert!(eats_tab_for_indent_tag("Code"));
        // 单行 Input 不吃 Tab（Tab 用于移焦）。
        assert!(!eats_tab_for_indent_tag("Input"));
        assert!(!eats_tab_for_indent_tag("Button"));
    }
}
