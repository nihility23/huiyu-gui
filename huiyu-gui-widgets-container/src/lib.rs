#![allow(unused_variables)] // 统一构造签名 fn(&Component,&LayoutResult,f32) 的必然结果
//! `huiyu-gui-widgets-container`：`container` 域控件构造工厂集合。
//!
//! 由 core `create_widget_inner` 按控件域外迁而来，通过阶段 1 的
//! [`register_widget_factory`] 注册到统一构造表；`huiyu-gui-widgets` 装配层按序调用各域 `register()`。

use huiyu_gui_core::component::widget::widget_trait::{
    Widget, WidgetPtr, register_widget_factory,
    collect_dropdown_items,
    get_attr_bool,
    get_attr_border,
    get_attr_box_shadow,
    get_attr_color,
    get_attr_color_style,
    get_attr_float,
    get_attr_string
};
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use std::sync::{Arc, Mutex};

/// 本域负责的内置 tag 清单（供装配层与 catalog 门禁核验）。
pub const DOMAIN_TAGS: &[&str] = &[
    "FormItem",
    "Splitter",
    "PathLayout",
    "SwipeLayout",
    "Carousel",
    "Collapse",
    "HLayout",
    "Layout",
    "BoxLayout",
    "GridLayout",
    "FrameLayout",
    "StackLayout",
    "Repeater",
    "Loader",
    "Dialog",
    "FloatLayout",
    "Drawer",
    "Popup",
    "ContextMenu",
    "ScrollView",
    "MenuBar",
    "SpeedDial",
    "ToolBar",
    "FileDialog",
    "MessageBox",
    "ProgressDialog",
    "AnimalDialog",
    "Dropdown",
    "Form",
    "Rectangle",
    "VLayout",
    "Tab",
    "TabControl",
];

/// 将本域所有内置 tag 的构造函数登记进 core 全局工厂表（幂等）。
pub fn register() {
    register_widget_factory("FormItem", construct_form_item);
    register_widget_factory("Splitter", construct_splitter);
    register_widget_factory("PathLayout", construct_path_layout);
    register_widget_factory("SwipeLayout", construct_swipe_layout);
    register_widget_factory("Carousel", construct_carousel);
    register_widget_factory("Collapse", construct_collapse);
    register_widget_factory("HLayout", construct_h_layout);
    register_widget_factory("Layout", construct_layout);
    register_widget_factory("BoxLayout", construct_box_layout);
    register_widget_factory("GridLayout", construct_grid_layout);
    register_widget_factory("FrameLayout", construct_frame_layout);
    register_widget_factory("StackLayout", construct_stack_layout);
    register_widget_factory("Repeater", construct_repeater);
    register_widget_factory("Loader", construct_loader);
    register_widget_factory("Dialog", construct_dialog);
    register_widget_factory("FloatLayout", construct_float_layout);
    register_widget_factory("Drawer", construct_drawer);
    register_widget_factory("Popup", construct_popup);
    register_widget_factory("ContextMenu", construct_context_menu);
    register_widget_factory("ScrollView", construct_scroll_view);
    register_widget_factory("MenuBar", construct_menu_bar);
    register_widget_factory("SpeedDial", construct_speed_dial);
    register_widget_factory("ToolBar", construct_tool_bar);
    register_widget_factory("FileDialog", construct_file_dialog);
    register_widget_factory("MessageBox", construct_message_box);
    register_widget_factory("ProgressDialog", construct_progress_dialog);
    register_widget_factory("AnimalDialog", construct_animal_dialog);
    register_widget_factory("Dropdown", construct_dropdown);
    register_widget_factory("Form", construct_form);
    register_widget_factory("Rectangle", construct_rectangle);
    register_widget_factory("VLayout", construct_v_layout);
    register_widget_factory("Tab", construct_tab);
    register_widget_factory("TabControl", construct_tab_control);
}

/// `"FormItem"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_form_item(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::form::{FormItem, FormRule, LabelPosition};
            let mut form_item = FormItem::new(layout.x, layout.y, layout.width, layout.height);
            form_item.label = get_attr_string(component, "label").unwrap_or_default();
            form_item.label_width = get_attr_float(component, "label-width").unwrap_or(80.0);
            if let Some(p) = get_attr_string(component, "label-position") {
                form_item.label_position = LabelPosition::from_dsl(&p);
            }
            if let Some(prop) = get_attr_string(component, "prop") {
                form_item.prop = prop;
            }
            if let Some(r) = get_attr_bool(component, "required") {
                form_item.required = r;
            } else if get_attr_string(component, "required").as_deref() == Some("true") {
                form_item.required = true;
            }
            if let Some(sm) = get_attr_bool(component, "show-message") {
                form_item.show_message = sm;
            }
            if let Some(ha) = get_attr_bool(component, "hide-required-asterisk") {
                form_item.hide_required_asterisk = ha;
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                form_item.font_size = fs;
            }
            // 校验规则
            let rule = FormRule { min: get_attr_float(component, "min").map(|v| v as f64), max: get_attr_float(component, "max").map(|v| v as f64), min_length: get_attr_float(component, "min-length").or_else(|| get_attr_float(component, "minlength")).map(|v| v as usize), max_length: get_attr_float(component, "max-length").or_else(|| get_attr_float(component, "maxlength")).map(|v| v as usize), pattern: get_attr_string(component, "pattern"), vtype: get_attr_string(component, "type"), message: get_attr_string(component, "message") };
            form_item.rules = rule;
            tracing::debug!("Created FormItem: label={}, prop={}, required={}, label_width={}", form_item.label, form_item.prop, form_item.required, form_item.label_width);
            Some(Arc::new(Mutex::new(Box::new(form_item) as Box<dyn Widget>)))
}

/// `"Splitter"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_splitter(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut splitter = huiyu_gui_core::component::widget::splitter::Splitter::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(direction) = get_attr_string(component, "direction") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => splitter.set_direction(huiyu_gui_core::component::widget::splitter::SplitDirection::Vertical),
                    _ => splitter.set_direction(huiyu_gui_core::component::widget::splitter::SplitDirection::Horizontal),
                }
            }
            if let Some(ratio) = get_attr_float(component, "ratio") {
                splitter.set_split_ratio(ratio);
            }
            // 多面板边界声明 `boundaries: "0.24,0.80"`（逗号分隔、各条中心比例）。
            // `ratio` 只能设第一条且会在 build_children 面板数变化时被均分重置，
            // 三面板及以上须走本属性——在 build_children 后按实际条数应用并刷新双击复位快照。
            let boundaries_decl = get_attr_string(component, "boundaries");
            if let Some(thickness) = get_attr_float(component, "bar-thickness") {
                splitter.bar_thickness = thickness;
            }
            if let Some(min_ratio) = get_attr_float(component, "min-ratio") {
                splitter.min_ratio = min_ratio;
            }
            if let Some(max_ratio) = get_attr_float(component, "max-ratio") {
                splitter.max_ratio = max_ratio;
            }
            // 条上折叠按钮开关（默认关，不影响既有不写该属性的页面）
            if let Some(collapsible) = get_attr_bool(component, "collapsible") {
                splitter.collapsible = collapsible;
            }
            // 样式主题化（S5）：面板底色 / 分隔条色，静态字面量显式读取（双路径铁律）
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                splitter.background_color = Some(bg);
            }
            if let Some(bar) = get_attr_color(component, "bar-color") {
                splitter.bar_color = Some(bar);
            }
            // S1 容器化：由 DSL 子节点（SplitterPanel 或隐式前两子）构建面板子件，
            // 子件不进主布局引擎，由 Splitter 内部持有并按当前面板矩形布局。
            if !component.children.is_empty() {
                splitter.build_children(&component.children);
            }
            // 面板数确定后再应用多边界声明（set_boundaries 逐条夹取到合法区间），
            // 并同步双击复位快照——否则 default_boundaries 仍是均分值。
            if let Some(s) = boundaries_decl.as_deref() {
                let bs: Vec<f32> = s.split(',')
                    .filter_map(|t| t.trim().parse::<f32>().ok())
                    .collect();
                if !bs.is_empty() {
                    splitter.set_boundaries(&bs);
                    splitter.default_boundaries = splitter.boundaries.clone();
                }
            }

            tracing::debug!("Created Splitter: direction={:?}, ratio={}", splitter.direction, splitter.split_ratio);
            Some(Arc::new(Mutex::new(Box::new(splitter) as Box<dyn Widget>)))
}

/// `"PathLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_path_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 解析路径源
            let path_str = get_attr_string(component, "path");
            let preset_str = get_attr_string(component, "path-preset");
            let path_source = match (&path_str, &preset_str) {
                (Some(_), _) => huiyu_gui_core::component::widget::path_geom::PathSource::SvgPath(path_str.unwrap()),
                (None, Some(p)) => {
                    match huiyu_gui_core::component::widget::path_geom::parse_path_attr(None, Some(&AttrValue::String(p.clone()))) {
                        Ok(ps) => ps,
                        Err(_) => huiyu_gui_core::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
                    }
                }
                (None, None) => huiyu_gui_core::component::widget::path_geom::PathSource::SvgPath("M 0,0 L 100,0".to_string()),
            };

            let mut pl = huiyu_gui_core::component::widget::path_layout::PathLayout::new(
                layout.x, layout.y, layout.width, layout.height, path_source
            );

            if let Some(dist_str) = get_attr_string(component, "distribute") {
                pl.distribute = match dist_str.as_str() {
                    "spacing" => huiyu_gui_core::component::widget::path_geom::DistributeMode::Spacing,
                    _ => huiyu_gui_core::component::widget::path_geom::DistributeMode::Uniform,
                };
            }
            if let Some(off) = get_attr_float(component, "offset") {
                pl.offset = off;
            }
            if let Some(rot) = get_attr_bool(component, "rotate-along") {
                pl.rotate_along = rot;
            }
            if let Some(sp) = get_attr_float(component, "spacing") {
                pl.spacing = sp;
            }

            tracing::debug!("Created PathLayout at ({}, {}) size ({}, {})",
                pl.x, pl.y, pl.width, pl.height);
            Some(Arc::new(Mutex::new(Box::new(pl) as Box<dyn Widget>)))
}

/// `"SwipeLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_swipe_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 滑动操作容器
            let mut sl = huiyu_gui_core::component::widget::swipe_layout::SwipeLayout::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(ih) = get_attr_float(component, "item-height") {
                sl.item_height = ih;
            }
            if let Some(aw) = get_attr_float(component, "action-width") {
                sl.action_width = aw;
            }
            // 解析子组件中的 Label/内容行
            for child in &component.children {
                if child.tag == "Label"
                    && let Some(AttrValue::String(text)) = child.attributes.get("text") {
                        sl.item_labels.push(text.clone());
                    }
                // 动作按钮（简化解析：Button 子件视为动作项）
                if child.tag == "Button" {
                    let label = match child.attributes.get("text") {
                        Some(AttrValue::String(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let handler = match child.attributes.get("@click") {
                        Some(AttrValue::String(s)) => Some(s.clone()),
                        _ => None,
                    };
                    sl.trailing_actions.push(huiyu_gui_core::component::widget::swipe_layout::ActionItem {
                        label,
                        click_handler: handler,
                        background_color: None,
                    });
                }
            }
            sl.ensure_offsets_capacity();

            tracing::debug!("Created SwipeLayout at ({}, {}) size ({}, {}) items={}",
                sl.x, sl.y, sl.width, sl.height, sl.item_labels.len());
            Some(Arc::new(Mutex::new(Box::new(sl) as Box<dyn Widget>)))
}

/// `"Carousel"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_carousel(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut carousel = huiyu_gui_core::component::widget::carousel::Carousel::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(autoplay) = get_attr_bool(component, "autoplay") {
                carousel.set_autoplay(autoplay);
            }
            if let Some(interval) = get_attr_float(component, "interval") {
                carousel.set_autoplay_interval(interval as u64);
            }

            // 从子节点解析 CarouselItem
            for child in &component.children {
                if child.tag == "CarouselItem" {
                    let content = get_attr_string(child, "content")
                        .or_else(|| get_attr_string(child, "text"))
                        .unwrap_or_default();
                    // 带 image/src 的项渲染为图片幻灯片，否则为纯文本幻灯片
                    if let Some(src) = get_attr_string(child, "image")
                        .or_else(|| get_attr_string(child, "src")) {
                        carousel.add_image_item(&content, &src);
                    } else {
                        carousel.add_item(&content);
                    }
                }
            }

            tracing::debug!("Created Carousel with {} items", carousel.get_item_count());
            Some(Arc::new(Mutex::new(Box::new(carousel) as Box<dyn Widget>)))
}

/// `"Collapse"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_collapse(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut collapse = huiyu_gui_core::component::widget::collapse::Collapse::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(mode) = get_attr_string(component, "mode") {
                collapse.set_mode(huiyu_gui_core::component::widget::collapse::CollapseMode::from_dsl(&mode));
            }
            if let Some(header_height) = get_attr_float(component, "header-height") {
                collapse.set_header_height(header_height);
            }
            // 内容几何：与布局侧（locate / ScrollView 自然高度）的取值口径保持一致，
            // 否则两侧各按自己的默认值估算，容器高度会对不上组件实际绘制范围。
            if let Some(v) = get_attr_float(component, "content-line-height") {
                collapse.set_content_line_height(v);
            }
            if let Some(v) = get_attr_float(component, "content-padding") {
                collapse.set_content_padding(v);
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                collapse.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-color") {
                collapse.header_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-text-color") {
                collapse.header_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "content-color") {
                collapse.content_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "text-color") {
                collapse.content_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "border-color") {
                collapse.border_color = c;
            }
            if let Some(c) = get_attr_color(component, "arrow-color") {
                collapse.arrow_color = c;
            }
            // 悬停 / 禁用两态的头底与文字色：与常态同样开放给 DSL，否则整套配色只能覆盖常态，
            // 鼠标一移上去就跳回内置深色常量（浅色主题面板尤其明显）。
            if let Some(c) = get_attr_color(component, "header-hover-color") {
                collapse.header_hover_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-hover-text-color") {
                collapse.header_hover_text_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-disabled-color") {
                collapse.header_disabled_bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "header-disabled-text-color") {
                collapse.header_disabled_text_color = c;
            }

            // 解析子组件作为面板项
            for child in &component.children {
                if child.tag == "CollapseItem" || child.tag == "Item" {
                    let title = child.attributes.get("title")
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let content = child.attributes.get("content")
                        .or(child.attributes.get("text"))
                        .and_then(|v| match v {
                            AttrValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let expanded = child.attributes.get("expanded")
                        .and_then(|v| match v {
                            AttrValue::Bool(b) => Some(*b),
                            AttrValue::String(s) => Some(s == "true"),
                            _ => None,
                        })
                        .unwrap_or(false);
                    let disabled = child.attributes.get("disabled")
                        .and_then(|v| match v {
                            AttrValue::Bool(b) => Some(*b),
                            AttrValue::String(s) => Some(s == "true"),
                            _ => None,
                        })
                        .unwrap_or(false);

                    collapse.items.push(huiyu_gui_core::component::widget::collapse::CollapseItem {
                        title,
                        content,
                        is_expanded: expanded,
                        disabled,
                    });
                }
            }

            tracing::debug!("Created Collapse at ({}, {}) size ({}, {}), items={}, mode={:?}",
                layout.x, layout.y, layout.width, layout.height, collapse.items.len(), collapse.mode);
            Some(Arc::new(Mutex::new(Box::new(collapse) as Box<dyn Widget>)))
}

/// `"HLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_h_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::HLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created HLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"Layout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 字面量 "direction" 必须出现在宏外：catalog 门禁③ 用 syn::Visit 扫 create_widget_inner
            // 的 arm body 抓属性字面量，宏 token stream 不会被遍历（写在 matches! 里会被判未消费）。
            let direction_raw = get_attr_string(component, "direction");
            // 方向判定收敛到共享 Direction：与 locate::flow_direction 用同一份词表，
            // 非法值回落 Layout 缺省纵向（与收敛前 vertical 初值一致）。
            let vertical = direction_raw
                .as_deref()
                .and_then(|s| huiyu_gui_ui::tree::attr_enum::parse_enum_opt::<huiyu_gui_ui::tree::attr_enum::Direction>(
                    s, &format!("{}.direction", component.tag),
                ))
                .unwrap_or_default()
                .is_vertical();
            let lt = if vertical {
                huiyu_gui_core::component::widget::layout::LayoutType::VLayout
            } else {
                huiyu_gui_core::component::widget::layout::LayoutType::HLayout
            };
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                lt, layout.x, layout.y, layout.width, layout.height
            );
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created Layout (vertical={}) at ({}, {}) size ({}, {})", vertical, layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"BoxLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_box_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::BoxLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created BoxLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"GridLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_grid_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::GridLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created GridLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"FrameLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_frame_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::FrameLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created FrameLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"StackLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_stack_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 叠放容器：与 BoxLayout/FrameLayout 同族，自身仅绘背景/边框/阴影；
            // 子件由框架主递归按需创建（非当前页已在构建期 fold 成 hidden，不进入本递归）。
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::StackLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created StackLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"Repeater"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_repeater(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 重复器（类 QML Repeater）：非可视化容器，自身不绘制、不把子节点建成 widget。
            // 委托模板 = 其直接子节点整体快照（保留原始 {{字段}} 未烘值形态），交
            // WidgetFactory 在数据到达后克隆、烘值、注入父布局容器并重排。
            let mut repeater = huiyu_gui_core::component::widget::repeater::Repeater::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                repeater.id = id;
            }
            // 数据源属性名：model 与 data 二者之一，取到哪个记哪个（值以 Interpolation 承载）。
            for key in ["model", "data"] {
                if let Some(AttrValue::Interpolation(field)) = component.attributes.get(key) {
                    repeater.model_field = Some(field.clone());
                    break;
                }
            }
            repeater.set_delegate_templates(component.children.clone());
            tracing::debug!("Created Repeater anchor at ({}, {}) with {} delegate nodes",
                layout.x, layout.y, repeater.delegate_templates.len());
            Some(Arc::new(Mutex::new(Box::new(repeater) as Box<dyn Widget>)))
}

/// `"Loader"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_loader(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 动态装载器：非可视化中转件，自身不绘制。
            // 装载结论**不记在控件里**（控件实例会随整树重建换掉），而记在
            // ViewInfo::loader_settled；这里只把声明属性逐条显式读出来做建件期自检，
            // 真正「读片段 + 改树 + 重排」在 WidgetFactory::sync_loaders。
            let mut loader = huiyu_gui_core::component::widget::loader::Loader::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                loader.id = id;
            }
            // `as` = 命名句柄（不是作用域、不是对象池），原样留存供按名反查/日志点名。
            loader.alias = get_attr_string(component, "as");
            // 建件期自检一：没有 `source` 又没把 `active` 写成 false 的 Loader 会永久停在占位盒里
            // ——那是「写了不报错、也什么都不发生」的静默形态，必须在建件时就点名一次（进程级去重）。
            let has_source = component.attributes.contains_key("source");
            let explicitly_off = matches!(component.attributes.get("active"), Some(AttrValue::Bool(false)));
            if !has_source && !explicitly_off {
                huiyu_gui_core::component::widget::loader::warn_loader_once(
                    &format!("missing-source:{}", component.id),
                    &format!(
                        "Loader(id={}, as={:?}) 未声明 source，装载区将保持空白（要常态不装载请写 active: false）",
                        loader.id, loader.alias
                    ),
                );
            }
            // 建件期自检二：`on-loaded` / `on-unloaded` 的值必须是回调名串。二者不建事件路由
            // （明确「不新造事件类型」），运行期由 WidgetFactory 经 dispatch_named_callback
            // 直投，故这里只能也必须在此校验写法——写成表达式/数字时直投会拿到空名字、静默不跑。
            for key in ["on-loaded", "on-unloaded"] {
                if let Some(value) = component.attributes.get(key)
                    && !matches!(value, AttrValue::String(_)) {
                        huiyu_gui_core::component::widget::loader::warn_loader_once(
                            &format!("bad-handler-attr:{key}:{}", component.id),
                            &format!(
                                "Loader(id={}) 的 `{key}` 必须是带引号的 #[callback] 方法名字符串，当前写法不会触发回调",
                                loader.id
                            ),
                        );
                    }
            }
            tracing::debug!("Created Loader anchor at ({}, {}) size ({}, {}) alias={:?}",
                layout.x, layout.y, layout.width, layout.height, loader.alias);
            Some(Arc::new(Mutex::new(Box::new(loader) as Box<dyn Widget>)))
}

/// `"Dialog"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_dialog(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut dialog = huiyu_gui_core::component::widget::dialog::Dialog::new(
                layout.x, layout.y, layout.width, layout.height, ""
            );

            // 解析属性
            // 组件名（供 find_dialog_id_by_name 按名显隐）
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                dialog.name = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("title") {
                dialog.title = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                dialog.content = s.clone();
            }
            // 布尔属性兼容两种写法：`modal: true`（Bool token）与 `modal: "true"`（字符串）
            match component.attributes.get("modal") {
                Some(AttrValue::Bool(b)) => dialog.is_modal = *b,
                Some(AttrValue::String(s)) => dialog.is_modal = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => dialog.is_visible = *b,
                Some(AttrValue::String(s)) => dialog.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                dialog.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                dialog.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                dialog.border_width = Some(bw);
            }
            // 是否显示内置确定/取消按钮（`show-buttons: false` 隐藏，内容区铺满做成全自定义）
            match component.attributes.get("show-buttons") {
                Some(AttrValue::Bool(b)) => dialog.show_buttons = *b,
                Some(AttrValue::String(s)) => dialog.show_buttons = s != "false" && s != "0",
                _ => {}
            }
            // 内置「取消」按钮缺省隐藏；需要双按钮时声明 `show-cancel: true`
            match component.attributes.get("show-cancel") {
                Some(AttrValue::Bool(b)) => dialog.show_cancel = *b,
                Some(AttrValue::String(s)) => dialog.show_cancel = s != "false" && s != "0",
                _ => {}
            }
            // 右上角 × 开关（`closable: false` 隐藏并禁用；遮罩/内置按钮关闭不受影响）
            match component.attributes.get("closable") {
                Some(AttrValue::Bool(b)) => dialog.closable = *b,
                Some(AttrValue::String(s)) => dialog.closable = s != "false" && s != "0",
                _ => {}
            }
            // 点遮罩（对话框外部）是否关闭（模态/非模态统一管；`mask-closable: false` 时只能走 × / 内置按钮）
            match component.attributes.get("mask-closable") {
                Some(AttrValue::Bool(b)) => dialog.mask_closable = *b,
                Some(AttrValue::String(s)) => dialog.mask_closable = s != "false" && s != "0",
                _ => {}
            }
            // 内置「确定/取消」的可配面。此前文案是绘制闭包里
            // 的两个字面量、宽度/字号/底色全写死 ⇒ 破坏性操作要红「确定」、要「关闭」代替「取消」
            // 只能整块自绘底栏。未声明时逐位等于改造前（`button.rs` 那套管法，缺省不覆盖）。
            if let Some(s) = get_attr_string(component, "confirm-text") {
                dialog.confirm_text = s;
            }
            if let Some(s) = get_attr_string(component, "cancel-text") {
                dialog.cancel_text = s;
            }
            if let Some(v) = get_attr_float(component, "button-width") {
                dialog.button_width = Some(v);
            }
            if let Some(v) = get_attr_float(component, "button-font-size") {
                dialog.button_font_size = Some(v);
            }
            if let Some(s) = get_attr_string(component, "confirm-color") {
                dialog.confirm_color = Some(s);
            }
            if let Some(s) = get_attr_string(component, "cancel-color") {
                dialog.cancel_color = Some(s);
            }
            // 记录 Overlay 源 id（事件打标签用），= Dialog 的 component.id
            dialog.dialog_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 标题栏之下、内置按钮（若有）之上，
            // 左右各留 PAD。子件由 Dialog 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                let (cx, cy, cw, ch) = dialog.content_area_rect();
                if !component.children.is_empty() {
                    dialog.build_content_children(component, cx, cy, cw, ch);
                }
            }

            tracing::debug!("Created Dialog at ({}, {}) size ({}, {}), title='{}', modal={}, visible={}, show_buttons={}, content_children={}",
                layout.x, layout.y, layout.width, layout.height, dialog.title, dialog.is_modal, dialog.is_visible, dialog.show_buttons, dialog.content_children.len());
            Some(Arc::new(Mutex::new(Box::new(dialog) as Box<dyn Widget>)))
}

/// `"FloatLayout"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_float_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut fl = huiyu_gui_core::component::widget::float_layout::FloatLayout::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // 组件名（供 find_float_layout_by_name 按名显隐）/ 字符串 id
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                fl.name = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("id") {
                fl.id = s.clone();
            }
            // 布尔属性兼容两种写法：`visible: true`（Bool token）与 `visible: "true"`（字符串）
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => fl.is_visible = *b,
                Some(AttrValue::String(s)) => fl.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(v) = get_attr_float(component, "min-width") { fl.min_width = v; }
            if let Some(v) = get_attr_float(component, "min-height") { fl.min_height = v; }
            if let Some(v) = get_attr_float(component, "max-width") { fl.max_width = Some(v); }
            if let Some(v) = get_attr_float(component, "max-height") { fl.max_height = Some(v); }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                fl.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                fl.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                fl.border_width = Some(bw);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                fl.border_radius = r;
            }
            // 右上角「收起」球开关（`collapsible: false` 隐藏并禁用；已收起态点球复展不受限）
            match component.attributes.get("collapsible") {
                Some(AttrValue::Bool(b)) => fl.collapsible = *b,
                Some(AttrValue::String(s)) => fl.collapsible = s != "false" && s != "0",
                _ => {}
            }
            // 右下角 resize 手柄开关（缺省 true 保持既有浮窗行为；内联编辑条可关）
            match component.attributes.get("resizable") {
                Some(AttrValue::Bool(b)) => fl.resizable = *b,
                Some(AttrValue::String(s)) => fl.resizable = s != "false" && s != "0",
                _ => {}
            }
            // 记录 Overlay 源 id（事件打标签用），= FloatLayout 的 component.id
            fl.float_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 面板整块四边各留 PAD（未声明 padding 时
            // 沿用缺省 16px；声明 `padding: 0` 等则按声明值，使紧贴尺寸的内联编辑条不被 16px 内边距挤没）。
            // 子件由 FloatLayout 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                let (pl, pt, pr, pb) = if component.attributes.contains_key("padding")
                    || component.attributes.contains_key("padding-left")
                    || component.attributes.contains_key("padding-top")
                    || component.attributes.contains_key("padding-right")
                    || component.attributes.contains_key("padding-bottom") {
                    huiyu_gui_core::component::widget::layout_util::padding(component)
                } else {
                    (16.0, 16.0, 16.0, 16.0)
                };
                let cx = layout.x + pl;
                let cy = layout.y + pt;
                let cw = (layout.width - pl - pr).max(0.0);
                let ch = (layout.height - pt - pb).max(0.0);
                if !component.children.is_empty() {
                    fl.build_content_children(component, cx, cy, cw, ch);
                    // 声明式聚焦：子件 `focused: true` 时自动聚焦其 Input/TextArea
                    if component.children.iter().any(|c| get_attr_bool(c, "focused").unwrap_or(false)) {
                        fl.focus_declared_input();
                    }
                }
            }

            tracing::debug!("Created FloatLayout at ({}, {}) size ({}, {}), name='{}', visible={}, children={}",
                layout.x, layout.y, layout.width, layout.height, fl.name, fl.is_visible, fl.children.len());
            Some(Arc::new(Mutex::new(Box::new(fl) as Box<dyn Widget>)))
}

/// `"Drawer"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_drawer(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut drawer = huiyu_gui_core::component::widget::drawer::Drawer::new(
                layout.x, layout.y, layout.width, layout.height, ""
            );

            // 解析属性
            if let Some(AttrValue::String(s)) = component.attributes.get("title") {
                drawer.title = s.clone();
            }
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                drawer.content = s.clone();
            }
            // 滑出方向：left / right / top / bottom（缺省 right）；坐标与贴边尺寸已由 locate 按 placement 算好
            if let Some(AttrValue::String(s)) = component.attributes.get("placement") {
                use huiyu_gui_core::component::widget::drawer::DrawerPlacement;
                drawer.placement = match s.to_lowercase().replace('_', "-").as_str() {
                    "left" => DrawerPlacement::Left,
                    "top" => DrawerPlacement::Top,
                    "bottom" => DrawerPlacement::Bottom,
                    _ => DrawerPlacement::Right,
                };
            }
            // 布尔属性兼容两种写法：`visible: true`（Bool token）与 `visible: "true"`（字符串）
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => drawer.is_visible = *b,
                Some(AttrValue::String(s)) => drawer.is_visible = s == "true" || s == "1",
                _ => {}
            }
            match component.attributes.get("close-on-click-modal") {
                Some(AttrValue::Bool(b)) => drawer.close_on_click_modal = *b,
                Some(AttrValue::String(s)) => drawer.close_on_click_modal = s != "false" && s != "0",
                _ => {}
            }
            // 右上角 ✕ 开关（`closable: false` 隐藏并禁用；遮罩关闭由 close-on-click-modal 独立管）
            match component.attributes.get("closable") {
                Some(AttrValue::Bool(b)) => drawer.closable = *b,
                Some(AttrValue::String(s)) => drawer.closable = s != "false" && s != "0",
                _ => {}
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                drawer.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                drawer.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                drawer.border_width = Some(bw);
            }
            // 记录 Overlay 源 id（事件打标签用），= Drawer 的 component.id
            drawer.drawer_id = component.id;
            // 构建自定义内容子组件：内容区绝对矩形 = 标题栏之下、面板底边之上，
            // 左右各留 PAD。子件由 Drawer 内部手动布局、持有并在 Overlay 内渲染（不进主注册表）。
            {
                const PAD: f32 = 20.0;
                let cx = layout.x + PAD;
                let cy = layout.y + drawer.title_bar_height;
                let cw = (layout.width - 2.0 * PAD).max(0.0);
                let ch = (layout.height - drawer.title_bar_height - PAD).max(0.0);
                if !component.children.is_empty() {
                    drawer.build_content_children(component, cx, cy, cw, ch);
                }
            }

            tracing::debug!("Created Drawer at ({}, {}) size ({}, {}), title='{}', visible={}, content_children={}",
                layout.x, layout.y, layout.width, layout.height, drawer.title, drawer.is_visible, drawer.content_children.len());
            Some(Arc::new(Mutex::new(Box::new(drawer) as Box<dyn Widget>)))
}

/// `"Popup"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_popup(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut popup = huiyu_gui_core::component::widget::popup::Popup::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 解析属性
            if let Some(AttrValue::String(s)) = component.attributes.get("content") {
                popup.content = s.clone();
            }
            // 布尔属性兼容 Bool token 与字符串两种写法
            match component.attributes.get("close-on-click-outside") {
                Some(AttrValue::Bool(b)) => popup.close_on_click_outside = *b,
                Some(AttrValue::String(s)) => popup.close_on_click_outside = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("shadow") {
                Some(AttrValue::Bool(b)) => popup.show_shadow = *b,
                Some(AttrValue::String(s)) => popup.show_shadow = s != "false" && s != "0",
                _ => {}
            }
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => popup.is_visible = *b,
                Some(AttrValue::String(s)) => popup.is_visible = s == "true" || s == "1",
                _ => {}
            }
            // （同类收口，Popup 不在  的九类名单内）：这条读法此前只认
            // `AttrValue::String`，而 tokenizer 把 `padding: 20px` 存成 `AttrValue::Number(20,"px")`、
            // 把 `padding: 8px 12px` 存成 `AttrValue::Values` —— 两种写法都到不了 `popup.padding`，
            // 组件恒用缺省 12。catalog 的 Popup 行明确登记了 `padding` ⇒ 属「写了不响」。
            // 现在数字档（单值 / 1~4 值简写 / `padding-*` 单边）走统一出口；字符串档原样保留，
            // 未声明 ⇒ 两档都不命中 ⇒ 仍用缺省 12（既有页面逐像素不变）。
            // 注：Popup 只有一枚 f32（内容左上角偏移，横竖共用），故取横向档 `pl`；
            //     非对称声明的纵向差异受字段形状限制暂未生效，已登记为余项。
            let (pad_l, _pad_t, _pad_r, _pad_b) = huiyu_gui_core::component::widget::layout_util::padding(component);
            let numeric = matches!(component.attributes.get("padding"), Some(AttrValue::Number(_, _)) | Some(AttrValue::Values(_)));
            if numeric || pad_l > 0.0 {
                popup.padding = pad_l.max(0.0);
            } else if let Some(AttrValue::String(s)) = component.attributes.get("padding")
                && let Ok(p) = s.parse::<f32>() {
                    popup.padding = p;
                }
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                popup.name = s.clone();
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                popup.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                popup.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                popup.border_width = Some(bw);
            }

            tracing::debug!("Created Popup at ({}, {}) size ({}, {}), content='{}', close_on_click_outside={}, shadow={}, visible={}, padding={}",
                layout.x, layout.y, layout.width, layout.height, popup.content, popup.close_on_click_outside, popup.show_shadow, popup.is_visible, popup.padding);
            Some(Arc::new(Mutex::new(Box::new(popup) as Box<dyn Widget>)))
}

/// `"ContextMenu"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_context_menu(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut menu = huiyu_gui_core::component::widget::context_menu::ContextMenu::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                menu.name = s.clone();
            }
            match component.attributes.get("close-on-click-outside") {
                Some(AttrValue::Bool(b)) => menu.close_on_click_outside = *b,
                Some(AttrValue::String(s)) => menu.close_on_click_outside = s != "false" && s != "0",
                _ => {}
            }
            // 菜单项：子节点 ContextMenuItem { label/text: "..." }（亦兼容 MenuItem 别名）；
            // 分割线：子节点 ContextMenuSeparator { }（或 MenuItem { type: "separator" }），占一行且不可点击；
            // 级联子菜单：项内再嵌套 ContextMenuItem 子节点，悬停父项时在其右侧展开子面板（可任意深度）；
            // 富样式：icon / shortcut(accelerator/key) / enabled|disabled / color / background-color(bg) /
            //         font-size / font-family / font-weight(bold) 均可逐项覆盖。
            fn build_context_menu_items(children: &[Component]) -> Vec<huiyu_gui_core::component::widget::context_menu::ContextMenuItem> {
                use huiyu_gui_core::component::widget::context_menu::ContextMenuItem;
                fn attr_bool(ch: &Component, key: &str) -> Option<bool> {
                    match ch.attributes.get(key) {
                        Some(AttrValue::Bool(b)) => Some(*b),
                        Some(AttrValue::String(s)) => Some(!(s == "false" || s == "0")),
                        _ => None,
                    }
                }
                let mut out = Vec::new();
                for ch in children {
                    let tag = ch.tag.to_lowercase();
                    if tag == "contextmenuseparator" || tag == "menu-separator" || tag == "menuseparator" {
                        out.push(ContextMenuItem::separator());
                    } else if tag == "contextmenuitem" || tag == "menu-item" || tag == "menuitem" {
                        let is_sep = get_attr_string(ch, "type")
                            .map(|t| t.trim().eq_ignore_ascii_case("separator"))
                            .unwrap_or(false);
                        if is_sep {
                            out.push(ContextMenuItem::separator());
                            continue;
                        }
                        let label = get_attr_string(ch, "label").or_else(|| get_attr_string(ch, "text"));
                        let kids = build_context_menu_items(&ch.children);
                        match label {
                            Some(l) if !l.is_empty() => {
                                let mut node = if kids.is_empty() {
                                    ContextMenuItem::leaf(l)
                                } else {
                                    ContextMenuItem::branch(l, kids)
                                };
                                if let Some(ic) = get_attr_string(ch, "icon") {
                                    node.icon = Some(ic);
                                }
                                if let Some(sc) = get_attr_string(ch, "shortcut")
                                    .or_else(|| get_attr_string(ch, "accelerator"))
                                    .or_else(|| get_attr_string(ch, "key"))
                                {
                                    node.shortcut = Some(sc);
                                }
                                // §84 逐项 @select：菜单项级 `@select` / `command` 烘进 command，
                                // 命中时经 child_handler 直投该项回调；未声明则回落菜单级 @select。
                                if let Some(cmd) = get_attr_string(ch, "command")
                                    .or_else(|| get_attr_string(ch, "@select"))
                                {
                                    node.command = Some(cmd);
                                }
                                node.enabled = match attr_bool(ch, "enabled") {
                                    Some(v) => v,
                                    None => !attr_bool(ch, "disabled").unwrap_or(false),
                                };
                                if let Some(c) = get_attr_color(ch, "color") {
                                    node.color = Some(c);
                                }
                                if let Some(c) = get_attr_color_style(ch, "background-color").or_else(|| get_attr_color_style(ch, "bg")) {
                                    node.background_color = Some(c);
                                }
                                if let Some(s) = get_attr_float(ch, "font-size") {
                                    node.font_size = Some(s);
                                }
                                if let Some(f) = get_attr_string(ch, "font-family") {
                                    node.font_family = Some(f);
                                }
                                if let Some(w) = get_attr_string(ch, "font-weight") {
                                    node.bold = w.eq_ignore_ascii_case("bold") || w == "true" || w == "700";
                                }
                                if attr_bool(ch, "bold").unwrap_or(false) {
                                    node.bold = true;
                                }
                                out.push(node);
                            }
                            _ => {
                                if !kids.is_empty() {
                                    out.extend(kids);
                                }
                            }
                        }
                    }
                }
                out
            }
            menu.items = build_context_menu_items(&component.children);

            tracing::debug!("Created ContextMenu name='{}' at ({}, {}) size ({}, {}) with {} root items",
                menu.name, layout.x, layout.y, layout.width, layout.height, menu.items.len());
            Some(Arc::new(Mutex::new(Box::new(menu) as Box<dyn Widget>)))
}

/// `"ScrollView"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_scroll_view(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut scroll = huiyu_gui_core::component::widget::scrollview::ScrollView::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                scroll.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                scroll.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                scroll.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                scroll.border_radius = border_radius;
            }
            // 滚轮滚动速度倍率（默认 1.0）：乘到本容器及其内部 List/Tree/Table/TextArea 的滚轮增量上。
            if let Some(speed) = get_attr_float(component, "scroll-speed") {
                scroll.scroll_speed = speed.max(0.0);
            }
            // 渐进曲线（默认开）：滚轮逐格补间 + 轨道点击/程序化跳转 ease-out。`scroll-easing="off"` 关闭。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                scroll.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            // 惯性(momentum)（默认开）：连续滚轮/触屏拖动后按末速度指数衰减滑行。`scroll-inertia="off"` 关闭。
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                scroll.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            // 网格底纹（设计器画布类区域）：`grid-size: 24px` 声明间距（<=0 不画），`grid-color` 声明点色。
            // 只能由容器自绘——本容器底色不透明，外部叠放的画布永远被它盖住。
            if let Some(step) = get_attr_float(component, "grid-size") {
                scroll.grid_size = step;
            }
            if let Some(gc) = get_attr_color_style(component, "grid-color") {
                scroll.grid_color = Some(gc);
            }

            // 存储内容模板：将直接子节点包装成 VLayout（space 属性用于垂直间距），
            // 复用 ScrollView 内部的 VLayout 布局机制进行垂直堆叠。
            // （M106·X1）拼装与 `space` 取值都收到 `ScrollView::wrap_content_template` 唯一出口：增量
            // 落地腿送进去的模板必须与本腿建出来的逐字同形，否则两腿各修一处就会在「滚动列表 +
            // Repeater」页面上分叉。
            if !component.children.is_empty() {
                scroll.set_content_template(Some(huiyu_gui_core::component::widget::scrollview::ScrollView::wrap_content_template(component)));
            }

            tracing::debug!("Created ScrollView at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)))
}

/// `"MenuBar"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_menu_bar(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::menu_bar::{MenuBar, MenuItem};
            // 尊重显式宽度（如头部账号菜单芯片）；未给宽度（wrap_content→0）时回退 200
            let mut mb = MenuBar::new(layout.x, layout.y, if layout.width > 1.0 { layout.width } else { 200.0 });
            mb.height = if layout.height > 1.0 { layout.height } else { 30.0 };
            // 字符串 id：供 WidgetFactory::with_menu_bar_by_id 命令式定位（on_create/回调动 态编辑菜单）
            if let Some(id) = get_attr_string(component, "id") {
                mb.id = id;
            }
            // theme: light → 融入浅底（白色头部）；默认深色保持历史外观
            if let Some(t) = get_attr_string(component, "theme") {
                mb.light = t.trim().eq_ignore_ascii_case("light");
            }
            // 顶级菜单文字字号（默认 14）与项左右内边距（默认 20，越大项间距越宽松）
            if let Some(fs) = get_attr_float(component, "font-size") {
                mb.font_size = fs;
            }
            if let Some(ip) = get_attr_float(component, "item-padding") {
                mb.item_padding = ip;
            }
            // 下拉子项解析：MenuItem { label shortcut enabled checked @click } 为普通项；
            // 级联分支：Menu { label ... }（与顶级 Menu 同标签，嵌在 Menu 内任意深度）→ 悬停展开子面板；
            // 分割线：子节点 MenuSeparator{} 或 MenuItem { type: "separator" }（与 ContextMenu 写法一致）。
            fn parse_menu_bar_items(children: &[Component]) -> Vec<MenuItem> {
                let mut out: Vec<MenuItem> = Vec::new();
                for sub in children {
                    let tagl = sub.tag.to_lowercase();
                    if tagl == "menuseparator" || tagl == "menu-separator" || tagl == "contextmenuseparator" {
                        out.push(MenuItem::set_separator());
                        continue;
                    }
                    if tagl == "menu" {
                        // 级联分支项：自身无 @click 时仅展开子面板；子项递归解析（可任意深度）
                        let sl = get_attr_string(sub, "label")
                            .or_else(|| get_attr_string(sub, "text"))
                            .unwrap_or_default();
                        let mut bitem = MenuItem::new(&sl);
                        if let Some(sc) = get_attr_string(sub, "shortcut") {
                            bitem = bitem.with_shortcut(&sc);
                        }
                        if let Some(h) = get_attr_string(sub, "@click") {
                            bitem = bitem.with_click_handler(&h);
                        }
                        let kids = parse_menu_bar_items(&sub.children);
                        if !kids.is_empty() {
                            bitem = bitem.with_submenu(kids);
                        }
                        out.push(bitem);
                        continue;
                    }
                    if tagl == "menuitem" || tagl == "menu-item" {
                        if get_attr_string(sub, "type")
                            .map(|t| t.trim().eq_ignore_ascii_case("separator"))
                            .unwrap_or(false)
                        {
                            out.push(MenuItem::set_separator());
                            continue;
                        }
                        let sl = get_attr_string(sub, "label")
                            .or_else(|| get_attr_string(sub, "text"))
                            .unwrap_or_default();
                        let mut sitem = MenuItem::new(&sl);
                        if let Some(sc) = get_attr_string(sub, "shortcut") {
                            sitem = sitem.with_shortcut(&sc);
                        }
                        if let Some(h) = get_attr_string(sub, "@click") {
                            sitem = sitem.with_click_handler(&h);
                        }
                        // enabled 默认 true；显式 enabled:false 或 disabled:true 时置灰
                        let enabled = match sub.attributes.get("enabled") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => !(s == "false" || s == "0"),
                            _ => true,
                        };
                        let disabled = match sub.attributes.get("disabled") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s != "false" && s != "0",
                            _ => false,
                        };
                        sitem = sitem.with_enabled(enabled && !disabled);
                        // checked: true → 项前绘 ✓（原型勾选项：显示侧边栏 / 问题 / 编译输出 / 符号查找）
                        let checked = match sub.attributes.get("checked") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s == "true" || s == "1",
                            _ => false,
                        };
                        sitem.checked = checked;
                        out.push(sitem);
                    }
                }
                out
            }
            for child in &component.children {
                if child.tag == "Menu" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    let mut item = MenuItem::new(&label);
                    if let Some(sc) = get_attr_string(child, "shortcut") {
                        item = item.with_shortcut(&sc);
                    }
                    let submenu = parse_menu_bar_items(&child.children);
                    if !submenu.is_empty() {
                        item = item.with_submenu(submenu);
                    }
                    mb.add_menu(item);
                }
            }
            Some(Arc::new(Mutex::new(Box::new(mb) as Box<dyn Widget>)))
}

/// `"SpeedDial"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_speed_dial(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::speed_dial::{
                SpeedDial, SpeedDialArrangement, SpeedDialDirection, SpeedDialItem, SpeedDialItemShape,
            };
            // 触发钮默认圆形 56x56；显式给定宽高时尊重之
            let w = if layout.width > 1.0 { layout.width } else { 56.0 };
            let mut sd = SpeedDial::new(layout.x, layout.y, w);
            sd.height = if layout.height > 1.0 { layout.height } else { w };
            if let Some(id) = get_attr_string(component, "id") {
                sd.id = id;
            }
            // 名称标识（供 find_speed_dial_by_name 按名显隐）
            if let Some(AttrValue::String(s)) = component.attributes.get("name") {
                sd.name = s.clone();
            }
            // 可见性（浮层常驻 Overlay 注册开关）：兼容 `visible: true`（Bool）与 `visible: "true"`（字符串），默认 false。
            // `visible: {{字段}}`（Interpolation）在本处落默认 false，真实显隐由绑定重放走
            // [`WidgetRegistry::set_widget_attr`] 的 SpeedDial 分支代发（在那里注册/注销 Overlay）。
            match component.attributes.get("visible") {
                Some(AttrValue::Bool(b)) => sd.is_visible = *b,
                Some(AttrValue::String(s)) => sd.is_visible = s == "true" || s == "1",
                _ => {}
            }
            if let Some(icon) = get_attr_string(component, "icon") {
                sd.icon = icon;
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                sd.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "icon-color") {
                sd.icon_color = c;
            }
            if let Some(d) = get_attr_string(component, "direction") {
                sd.direction = match d.trim().to_lowercase().as_str() {
                    "down" => SpeedDialDirection::Down,
                    "left" => SpeedDialDirection::Left,
                    "right" => SpeedDialDirection::Right,
                    _ => SpeedDialDirection::Up,
                };
            }
            if let Some(a) = get_attr_string(component, "arrangement") {
                sd.arrangement = match a.trim().to_lowercase().as_str() {
                    "grid" => SpeedDialArrangement::Grid,
                    _ => SpeedDialArrangement::Linear,
                };
            }
            if let Some(s) = get_attr_string(component, "item-shape") {
                sd.item_shape = match s.trim().to_lowercase().as_str() {
                    "pill" => SpeedDialItemShape::Pill,
                    _ => SpeedDialItemShape::Circle,
                };
            }
            if let Some(v) = get_attr_float(component, "item-size") {
                sd.item_size = v;
            }
            if let Some(v) = get_attr_float(component, "item-width") {
                sd.item_width = v;
            }
            if let Some(v) = get_attr_float(component, "spacing") {
                sd.spacing = v;
            }
            if let Some(b) = get_attr_bool(component, "show-panel-bg") {
                sd.show_panel_bg = b;
            }
            if let Some(c) = get_attr_color(component, "panel-bg-color") {
                sd.panel_bg_color = c;
            }
            // §84 子项配色可覆写（此前仅 background-color 可配，其余硬编码）
            if let Some(c) = get_attr_color(component, "item-bg-color") {
                sd.item_bg = c;
            }
            if let Some(c) = get_attr_color(component, "item-fg-color") {
                sd.item_fg = c;
            }
            if let Some(c) = get_attr_color(component, "item-disabled-fg-color") {
                sd.item_disabled_fg = c;
            }
            if let Some(c) = get_attr_color(component, "item-hover-bg-color") {
                sd.item_hover_bg = c;
            }
            if let Some(r) = get_attr_float(component, "panel-radius") {
                sd.panel_radius = r;
            }
            // 子项解析：SpeedDialItem { label icon enabled background-color @click }
            for child in &component.children {
                let tagl = child.tag.to_lowercase();
                if tagl == "speeddialitem" || tagl == "speed-dial-item" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .unwrap_or_default();
                    let mut item = SpeedDialItem::new(&label);
                    if let Some(ic) = get_attr_string(child, "icon") {
                        item = item.with_icon(ic);
                    }
                    if let Some(h) = get_attr_string(child, "@click") {
                        item = item.with_click_handler(&h);
                    }
                    if let Some(c) = get_attr_color(child, "background-color") {
                        item = item.with_background_color(c);
                    }
                    let enabled = match child.attributes.get("enabled") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => !(s == "false" || s == "0"),
                        _ => true,
                    };
                    let disabled = match child.attributes.get("disabled") {
                        Some(AttrValue::Bool(b)) => *b,
                        Some(AttrValue::String(s)) => s != "false" && s != "0",
                        _ => false,
                    };
                    item = item.with_enabled(enabled && !disabled);
                    sd.add_item(item);
                }
            }
            Some(Arc::new(Mutex::new(Box::new(sd) as Box<dyn Widget>)))
}

/// `"ToolBar"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_tool_bar(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::tool_bar::{ToolBar, ToolBarButton};
            let mut tb = ToolBar::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 40.0 });
            if let Some(bw) = get_attr_float(component, "button-width") {
                tb.button_width = bw;
            }
            let mut idx = 0usize;
            for child in &component.children {
                if child.tag == "ToolButton" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    // icon 值单字符按字符图标渲染，多字符视为图片资源路径（构建期解码缓存）。
                    let btn = match get_attr_string(child, "icon") {
                        Some(s) if s.chars().count() == 1 => {
                            ToolBarButton::new(&label, idx).with_icon(s.chars().next().unwrap())
                        }
                        Some(s) => ToolBarButton::new(&label, idx).with_icon_src(&s),
                        None => ToolBarButton::new(&label, idx),
                    };
                    tb.buttons.push(btn);
                    if let Some(h) = get_attr_string(child, "@click")
                        && let Some(btn) = tb.buttons.last_mut() {
                            btn.click_handler = Some(h);
                        }
                    idx += 1;
                }
            }
            Some(Arc::new(Mutex::new(Box::new(tb) as Box<dyn Widget>)))
}

/// `"FileDialog"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_file_dialog(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::file_dialog::{FileDialog, FileDialogMode};
            let w = if layout.width > 1.0 { layout.width } else { 480.0 };
            let h = if layout.height > 1.0 { layout.height } else { 360.0 };
            let mut fd = FileDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") {
                fd = fd.with_title(&t);
            }
            let mode = get_attr_string(component, "mode").unwrap_or_else(|| "open".to_string());
            fd.mode = match mode.as_str() {
                "save" => FileDialogMode::Save,
                "directory" => FileDialogMode::Directory,
                _ => FileDialogMode::Open,
            };
            if let Some(filters) = get_attr_string(component, "filters") {
                for f in filters.split(',') {
                    let f = f.trim();
                    if !f.is_empty() { fd.add_filter(f); }
                }
            }
            Some(Arc::new(Mutex::new(Box::new(fd) as Box<dyn Widget>)))
}

/// `"MessageBox"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_message_box(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::message_dialog::MessageBox;
            use huiyu_gui_core::component::widget::common::MessageType;
            let w = if layout.width > 1.0 { layout.width } else { 400.0 };
            let h = if layout.height > 1.0 { layout.height } else { 200.0 };
            let mut mb = MessageBox::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { mb = mb.with_title(&t); }
            if let Some(m) = get_attr_string(component, "message") { mb = mb.with_message(&m); }
            if let Some(mt) = get_attr_string(component, "type") {
                mb = mb.with_type(match mt.as_str() {
                    "warning" => MessageType::Warning,
                    "error" => MessageType::Error,
                    "success" => MessageType::Success,
                    _ => MessageType::Info,
                });
            }
            Some(Arc::new(Mutex::new(Box::new(mb) as Box<dyn Widget>)))
}

/// `"ProgressDialog"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_progress_dialog(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::progress_dialog::ProgressDialog;
            let w = if layout.width > 1.0 { layout.width } else { 420.0 };
            let h = if layout.height > 1.0 { layout.height } else { 180.0 };
            let mut pd = ProgressDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { pd = pd.with_title(&t); }
            if let Some(m) = get_attr_string(component, "message") { pd = pd.with_message(&m); }
            let min = get_attr_float(component, "min").unwrap_or(0.0);
            let max = get_attr_float(component, "max").unwrap_or(100.0);
            pd.set_range(min, max);
            if let Some(p) = get_attr_float(component, "progress") { pd.set_progress(p); }
            Some(Arc::new(Mutex::new(Box::new(pd) as Box<dyn Widget>)))
}

/// `"AnimalDialog"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_animal_dialog(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::animal_dialog::AnimalDialog;
            let w = if layout.width > 1.0 { layout.width } else { 420.0 };
            let h = if layout.height > 1.0 { layout.height } else { 360.0 };
            let mut ad = AnimalDialog::new(layout.x, layout.y, w, h);
            if let Some(t) = get_attr_string(component, "title") { ad = ad.with_title(&t); }
            // §84 配色可覆写（默认即原内置深色方案）
            if let Some(c) = get_attr_color(component, "bg-color") { ad.bg_color = c; }
            if let Some(c) = get_attr_color(component, "border-color") { ad.border_color = c; }
            if let Some(c) = get_attr_color(component, "title-color") { ad.title_color = c; }
            if let Some(c) = get_attr_color(component, "item-color") { ad.item_color = c; }
            if let Some(c) = get_attr_color(component, "accent-color") { ad.accent_color = c; }
            for child in &component.children {
                if child.tag == "AnimalOption" {
                    let name = get_attr_string(child, "name").unwrap_or_default();
                    let icon = get_attr_string(child, "icon").and_then(|s| s.chars().next()).unwrap_or('?');
                    let desc = get_attr_string(child, "description").unwrap_or_default();
                    if !name.is_empty() {
                        ad.add_animal(&name, icon, &desc);
                    }
                }
            }
            Some(Arc::new(Mutex::new(Box::new(ad) as Box<dyn Widget>)))
}

/// `"Dropdown"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_dropdown(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::dropdown::Dropdown;
            let h = if layout.height > 1.0 { layout.height } else {
                // 按 size 预设高度
                let sz = get_attr_string(component, "size").unwrap_or_else(|| "default".to_string());
                match sz.as_str() {
                    "large" => 40.0,
                    "small" => 24.0,
                    _ => 32.0,
                }
            };
            let mut dd = Dropdown::new(layout.x, layout.y, layout.width, h);
            // 顶层属性
            if let Some(v) = get_attr_string(component, "name") { dd.name = v; }
            if let Some(v) = get_attr_string(component, "trigger") { dd.trigger_mode = v; }
            if let Some(v) = get_attr_string(component, "placement") { dd.placement = v; }
            if let Some(v) = get_attr_bool(component, "hide-on-click") { dd.hide_on_click = v; }
            if let Some(v) = get_attr_bool(component, "split") { dd.split = v; }
            if let Some(v) = get_attr_string(component, "size") { dd.size = v; }
            if let Some(v) = get_attr_string(component, "label") { dd.label = v; }
            // 触发器图标与 DropdownItem 的 icon 同口径走 `get_attr_string`
            // （`icon: "★"` 这类带引号字面量是 AttrValue::String，原 `get_attr_url` 只是碰巧也收 String）
            if let Some(v) = get_attr_string(component, "icon") { dd.icon = Some(v); }
            if let Some(v) = get_attr_bool(component, "disabled") { dd.is_disabled = v; }
            // `show-trigger: false` ⇒ 仅作菜单宿主：触发器背景/边框/图标/文字/箭头全不绘制。
            // 静态属性只在建件期由本臂消费，漏读会让 DSL 写法静默失效（只在本字段上补了
            // `set_bound_attr` 通道是不够的：无 `{{}}` 绑定的页面永远走不到绑定重放）。
            if let Some(v) = get_attr_bool(component, "show-trigger") { dd.show_trigger = v; }
            // 子节点解析：DropdownItem → ContextMenuItem 数据项
            dd.set_items(collect_dropdown_items(&component.children));
            tracing::debug!("Created Dropdown at ({},{}) size ({},{}) with {} items",
                layout.x, layout.y, layout.width, h, dd.item_count());
            Some(Arc::new(Mutex::new(Box::new(dd) as Box<dyn Widget>)))
}

/// `"Form"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_form(_component: &Component, _layout: &LayoutResult, _dpi: f32) -> Option<WidgetPtr> {
    None
}

/// `"Rectangle"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_rectangle(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::VLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created VLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"VLayout"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_v_layout(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut layout = huiyu_gui_core::component::widget::layout::Layout::new(
                huiyu_gui_core::component::widget::layout::LayoutType::VLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color_style(component, "background") {
                layout.set_background_style(bg_color);
            } else if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                layout.set_background_style(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            } else if let Some(bc) = get_attr_color_style(component, "border-color") {
                let bw = get_attr_float(component, "border-width").unwrap_or(1.0);
                layout.set_border_style(bw, bc);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            layout.box_shadow = get_attr_box_shadow(component);
            tracing::debug!("Created VLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
}

/// `"Tab"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_tab(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut tab = huiyu_gui_core::component::widget::tab::TabControl::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(tab_height) = get_attr_float(component, "tab-height") {
                tab.tab_height = tab_height;
            }

            // 页签宽三口子须排在**建页之前**——add_page 按当前策略折算新页宽。
            // tab-padding（页签内边距，文字宽 + 2×pad）/ tab-item-width（整条等宽）/ tab-overflow（ellipsis 缩略）
            if let Some(p) = get_attr_float(component, "tab-padding") {
                tab.tab_padding = Some(p);
            }
            if let Some(w) = get_attr_float(component, "tab-item-width") {
                tab.tab_item_width = Some(w);
            }
            if let Some(ov) = get_attr_string(component, "tab-overflow") {
                tab.tab_overflow = if ov == "ellipsis" {
                    huiyu_gui_core::component::widget::tab::TabOverflow::Ellipsis
                } else {
                    huiyu_gui_core::component::widget::tab::TabOverflow::Scroll
                };
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tab.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tab.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tab.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tab.border_radius = border_radius;
            }
            if let Some(closable) = get_attr_bool(component, "closable") {
                tab.closable = closable;
            }
            if let Some(addable) = get_attr_bool(component, "addable") {
                tab.addable = addable;
            }
            // 锁定切换（switchable="false"）：点击主栏/副栏页签均不切换，程序化 select_page 仍可用
            if let Some(sw) = get_attr_bool(component, "switchable") {
                tab.switchable = sw;
            }
            // 溢出滚动两端箭头图标（横向=左/右、竖向=上/下）：可经属性配置，缺省纯文字 "<"/">"
            if let Some(g) = get_attr_string(component, "scroll-arrow-prev")
                .or_else(|| get_attr_string(component, "scroll-arrow-left")) {
                tab.scroll_arrow_prev = g;
            }
            if let Some(g) = get_attr_string(component, "scroll-arrow-next")
                .or_else(|| get_attr_string(component, "scroll-arrow-right")) {
                tab.scroll_arrow_next = g;
            }
            if let Some(style) = get_attr_string(component, "tab-style") {
                tab.tab_style = match style.as_str() {
                    "line" | "underline" => huiyu_gui_core::component::widget::tab::TabStyle::Line,
                    _ => huiyu_gui_core::component::widget::tab::TabStyle::Card,
                };
            }
            // 标签条配色：可选，未声明时渲染回退主题档（与本次改动前行为一致）
            // `tab-bg-color` 标签条底色 / `tab-text-color` 常规页签文字色 / `tab-text-active-color` 选中页签文字色
            if let Some(c) = get_attr_string(component, "tab-bg-color") {
                tab.tab_bg_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-text-color") {
                tab.tab_text_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-text-active-color") {
                tab.tab_text_active_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-active-bg-color") {
                tab.tab_active_bg_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-active-pressed-bg-color") {
                tab.tab_active_pressed_bg_color = Some(c);
            }
            // advice #42 / #43：选中指示线顶缘位置、页签右缘竖分隔线
            if let Some(p) = get_attr_string(component, "tab-indicator-position") {
                tab.tab_indicator_top = p.trim() == "top";
            }
            if let Some(d) = get_attr_string(component, "tab-item-divider") {
                tab.tab_item_divider = matches!(d.trim(), "true" | "1" | "yes");
            }
            // advice #61：条带左内边距（padding-left / tab-strip-padding-left），兼容 Number 与带单位字符串
            let strip_pad = |key: &str| {
                get_attr_float(component, key).or_else(|| {
                    get_attr_string(component, key)
                        .and_then(|s| huiyu_gui_core::ui::attr_parse::parse_f32(&s))
                })
            };
            if let Some(pl) = strip_pad("padding-left").or_else(|| strip_pad("tab-strip-padding-left"))
                && pl > 0.0 {
                    tab.strip_padding_left = pl;
                }
            if let Some(fs) = get_attr_float(component, "tab-font-size")
                && fs > 0.0 { tab.tab_font_size = fs; }
            if let Some(sp) = get_attr_float(component, "tab-item-spacing")
                && sp >= 0.0 { tab.tab_item_spacing = sp; }
            if let Some(w) = get_attr_string(component, "tab-active-font-weight") {
                tab.tab_active_font_weight = matches!(w.as_str(), "bold" | "700" | "600" | "true");
            }
            if let Some(av) = get_attr_string(component, "active-value") {
                tab.active_value = av;
            }
            // T2/T3：标签栏摆放方位（top/bottom/left/right，缺省 top）
            if let Some(pos) = get_attr_string(component, "tab-position") {
                tab.tab_position = match pos.as_str() {
                    "bottom" => huiyu_gui_core::component::widget::tab::TabPosition::Bottom,
                    "left" => huiyu_gui_core::component::widget::tab::TabPosition::Left,
                    "right" => huiyu_gui_core::component::widget::tab::TabPosition::Right,
                    _ => huiyu_gui_core::component::widget::tab::TabPosition::Top,
                };
            }
            // 标签条主轴长度 `tab-width`（与 `tab-height` 交叉轴厚度对称）。
            // 须排在 tab_position 之后——% 按 Tab 自身**主轴**尺寸换算（横向=layout.width、
            // 竖向=layout.height），标签条是 Tab 内部布局参数，不取父容器可用区。
            // 未声明时 tab_width 保持 None ⇒ strip_main_extent 回退组件主轴尺寸（零回归）。
            if let Some(av) = component.attributes.get("tab-width") {
                let main_axis = match tab.tab_position {
                    huiyu_gui_core::component::widget::tab::TabPosition::Left | huiyu_gui_core::component::widget::tab::TabPosition::Right => layout.height,
                    _ => layout.width,
                };
                // px/%/dp/pt 与串式写法的折算统一走 AttrValue::resolve_length_px（纯函数、可脱离工厂单测）。
                if let Some(px) = av.resolve_length_px(main_axis) {
                    tab.tab_width = Some(px.max(0.0));
                }
            }
            // 字符串 id：供 WidgetFactory::with_tab_by_id 命令式按 id 定位（如运行时切换 tab_position）
            if let Some(id) = get_attr_string(component, "id") {
                tab.id = id;
            }
            // 从子节点解析标签页（T4：命名内容模板池 + type 键 + first-child 包裹修复）
            let mut item_tpl: Option<huiyu_gui_ui::tree::tokenizer::Component> = None;
            // 把一段子节点集合折算为内容模板：单→直接取，多→包裹进 VLayout（修复仅首子被采用），空→自身
            let wrap_content = |c: &huiyu_gui_ui::tree::tokenizer::Component| -> huiyu_gui_ui::tree::tokenizer::Component {
                use huiyu_gui_ui::tree::tokenizer::Component as Cmp;
                match c.children.len() {
                    0 => c.clone(),
                    1 => c.children.first().unwrap().clone(),
                    _ => {
                        let mut v = Cmp::new("VLayout".to_string());
                        v.children = c.children.clone();
                        v
                    }
                }
            };
            for child in &component.children {
                match child.tag.as_str() {
                    // T1：标签项自定义模板（一段嵌入 DSL），整条标签栏共用；非标签页，采集后于循环后应用以折算各页宽度
                    "TabItemLayout" | "TabLabelTemplate" => {
                        // advice #33：`TabItemLayout` 是逻辑包裹标签，不是可绘制组件；
                        // 取其内容子树作为 item_template 根（单子直接取、多子包 VLayout），
                        // 否则 `render_tab_item` 会把它落进 `_ => render_child_component`
                        // 按 id 查不到 widget ⇒ 整条标签栏空白。
                        item_tpl = Some(wrap_content(child));
                    }
                    // advice §24：标签条左/上、右/下附加操作插槽（各取最后一个声明）。
                    "TabLeading" => tab.set_leading_slot(child.clone()),
                    "TabTrailing" => tab.set_trailing_slot(child.clone()),
                    // T4：命名内容模板入池（键=name/type/key），供 TabPage 以 type 引用、或 data 动态页实例化
                    "TabTemplate" | "PageTemplate" | "TabContentTemplate" => {
                        let name = get_attr_string(child, "name")
                            .or_else(|| get_attr_string(child, "type"))
                            .or_else(|| get_attr_string(child, "key"))
                            .unwrap_or_default();
                        if !name.is_empty() {
                            let content = wrap_content(child);
                            tab.register_template(&name, content);
                        }
                    }
                    "TabPage" | "TabItem" => {
                        let title = get_attr_string(child, "title")
                            .or_else(|| get_attr_string(child, "text"))
                            .or_else(|| get_attr_string(child, "label"))
                            .unwrap_or_default();
                        if title.is_empty() {
                            continue;
                        }
                        // 页签禁用（disabled="true"）：灰显不可点，其余页正常切换
                        let page_disabled = get_attr_bool(child, "disabled").unwrap_or(false);
                        let page_idx = if child.children.is_empty() {
                            // 无内联内容：带 type 键则引用命名模板（内容构建/渲染时惰性解析），否则空页仅标题
                            match get_attr_string(child, "type")
                                .or_else(|| get_attr_string(child, "template"))
                                .or_else(|| get_attr_string(child, "key"))
                            {
                                Some(k) => tab.add_page_with_type(&title, &k),
                                None => tab.add_page(&title),
                            }
                        } else {
                            // 有内联内容：单子直接取，多子包裹进 VLayout（first-child 包裹修复）
                            let content = wrap_content(child);
                            tab.add_page_with_template(&title, content)
                        };
                        if page_disabled {
                            tab.set_page_disabled(page_idx, true);
                        }
                        // 兼容字面 Bool 与布局绑定烘回的 String("true"/"false") 两种形态
                        let page_hidden = match child.attributes.get("hidden") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s.trim().eq_ignore_ascii_case("true"),
                            _ => false,
                        };
                        if page_hidden {
                            tab.set_page_hidden(page_idx, true);
                        }
                        // 业务键值（`value` / `active-value`），供 `active-value` 与 `select_page_by_value` 定位
                        if let Some(v) = get_attr_string(child, "value")
                            .or_else(|| get_attr_string(child, "active-value"))
                            && let Some(mut page) = tab.page_mut(page_idx) {
                                page.value = v;
                            }
                        // 逐枚页签宽（`TabPage { width: 96 }`）
                        if let Some(w) = get_attr_float(child, "width") {
                            tab.set_page_width(page_idx, w);
                        }
                        // 逐页 header 模板变量（`TabPage { data-method: "GET" }` ⇒ `{{method}}`），
                        // 供 `TabItemLayout` 渲染方法徽标等复合页签内容（advice §23）。
                        let mut header_vars = std::collections::HashMap::new();
                        for (k, v) in &child.attributes {
                            if let Some(key) = k.strip_prefix("data-") {
                                let val = match v {
                                    AttrValue::String(s) | AttrValue::Color(s)
                                    | AttrValue::Template(s) => s.clone(),
                                    AttrValue::Bool(b) => b.to_string(),
                                    AttrValue::Number(n, _) => format!("{}", n),
                                    // advice #33：运行期 `data-*={{field}}` 由 attr_bindings 回灌，
                                    // 建件期不可把变量名当字面值塞进 header_vars（否则 pill 显示字段名）
                                    AttrValue::Interpolation(_) | AttrValue::Expression(_) => continue,
                                    _ => continue,
                                };
                                header_vars.insert(key.to_string(), val);
                            }
                        }
                        if !header_vars.is_empty() {
                            tab.set_tab_item_vars(page_idx, header_vars);
                        }
                    }
                    _ => {}
                }
            }

            // 建件完成后统一钳制 + 按 `active-value` 选中初始业务页
            tab.clamp_selection();
            if !tab.active_value.is_empty() {
                tab.select_page_by_value(&tab.active_value.clone());
            }

            // T1：应用标签项模板（此时所有页已加入，据模板重算各页宽度）
            if let Some(t) = item_tpl {
                tab.set_item_template(t);
            } else {
                // 无模板时按当前策略统一重算（ellipsis 溢出压缩也在此落地）
                tab.refresh_page_widths();
            }

            tracing::debug!("Created TabControl at ({}, {}) size ({}, {}) with {} pages",
                layout.x, layout.y, layout.width, layout.height, tab.get_page_count());
            Some(Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)))
}

/// `"TabControl"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_tab_control(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut tab = huiyu_gui_core::component::widget::tab::TabControl::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(tab_height) = get_attr_float(component, "tab-height") {
                tab.tab_height = tab_height;
            }

            // 页签宽三口子须排在**建页之前**——add_page 按当前策略折算新页宽。
            // tab-padding（页签内边距，文字宽 + 2×pad）/ tab-item-width（整条等宽）/ tab-overflow（ellipsis 缩略）
            if let Some(p) = get_attr_float(component, "tab-padding") {
                tab.tab_padding = Some(p);
            }
            if let Some(w) = get_attr_float(component, "tab-item-width") {
                tab.tab_item_width = Some(w);
            }
            if let Some(ov) = get_attr_string(component, "tab-overflow") {
                tab.tab_overflow = if ov == "ellipsis" {
                    huiyu_gui_core::component::widget::tab::TabOverflow::Ellipsis
                } else {
                    huiyu_gui_core::component::widget::tab::TabOverflow::Scroll
                };
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                tab.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tab.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tab.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tab.border_radius = border_radius;
            }
            if let Some(closable) = get_attr_bool(component, "closable") {
                tab.closable = closable;
            }
            if let Some(addable) = get_attr_bool(component, "addable") {
                tab.addable = addable;
            }
            // 锁定切换（switchable="false"）：点击主栏/副栏页签均不切换，程序化 select_page 仍可用
            if let Some(sw) = get_attr_bool(component, "switchable") {
                tab.switchable = sw;
            }
            // 溢出滚动两端箭头图标（横向=左/右、竖向=上/下）：可经属性配置，缺省纯文字 "<"/">"
            if let Some(g) = get_attr_string(component, "scroll-arrow-prev")
                .or_else(|| get_attr_string(component, "scroll-arrow-left")) {
                tab.scroll_arrow_prev = g;
            }
            if let Some(g) = get_attr_string(component, "scroll-arrow-next")
                .or_else(|| get_attr_string(component, "scroll-arrow-right")) {
                tab.scroll_arrow_next = g;
            }
            if let Some(style) = get_attr_string(component, "tab-style") {
                tab.tab_style = match style.as_str() {
                    "line" | "underline" => huiyu_gui_core::component::widget::tab::TabStyle::Line,
                    _ => huiyu_gui_core::component::widget::tab::TabStyle::Card,
                };
            }
            // 标签条配色：可选，未声明时渲染回退主题档（与本次改动前行为一致）
            // `tab-bg-color` 标签条底色 / `tab-text-color` 常规页签文字色 / `tab-text-active-color` 选中页签文字色
            if let Some(c) = get_attr_string(component, "tab-bg-color") {
                tab.tab_bg_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-text-color") {
                tab.tab_text_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-text-active-color") {
                tab.tab_text_active_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-active-bg-color") {
                tab.tab_active_bg_color = Some(c);
            }
            if let Some(c) = get_attr_string(component, "tab-active-pressed-bg-color") {
                tab.tab_active_pressed_bg_color = Some(c);
            }
            // advice #42 / #43：选中指示线顶缘位置、页签右缘竖分隔线
            if let Some(p) = get_attr_string(component, "tab-indicator-position") {
                tab.tab_indicator_top = p.trim() == "top";
            }
            if let Some(d) = get_attr_string(component, "tab-item-divider") {
                tab.tab_item_divider = matches!(d.trim(), "true" | "1" | "yes");
            }
            // advice #61：条带左内边距（padding-left / tab-strip-padding-left），兼容 Number 与带单位字符串
            let strip_pad = |key: &str| {
                get_attr_float(component, key).or_else(|| {
                    get_attr_string(component, key)
                        .and_then(|s| huiyu_gui_core::ui::attr_parse::parse_f32(&s))
                })
            };
            if let Some(pl) = strip_pad("padding-left").or_else(|| strip_pad("tab-strip-padding-left"))
                && pl > 0.0 {
                    tab.strip_padding_left = pl;
                }
            if let Some(fs) = get_attr_float(component, "tab-font-size")
                && fs > 0.0 { tab.tab_font_size = fs; }
            if let Some(sp) = get_attr_float(component, "tab-item-spacing")
                && sp >= 0.0 { tab.tab_item_spacing = sp; }
            if let Some(w) = get_attr_string(component, "tab-active-font-weight") {
                tab.tab_active_font_weight = matches!(w.as_str(), "bold" | "700" | "600" | "true");
            }
            if let Some(av) = get_attr_string(component, "active-value") {
                tab.active_value = av;
            }
            // T2/T3：标签栏摆放方位（top/bottom/left/right，缺省 top）
            if let Some(pos) = get_attr_string(component, "tab-position") {
                tab.tab_position = match pos.as_str() {
                    "bottom" => huiyu_gui_core::component::widget::tab::TabPosition::Bottom,
                    "left" => huiyu_gui_core::component::widget::tab::TabPosition::Left,
                    "right" => huiyu_gui_core::component::widget::tab::TabPosition::Right,
                    _ => huiyu_gui_core::component::widget::tab::TabPosition::Top,
                };
            }
            // 标签条主轴长度 `tab-width`（与 `tab-height` 交叉轴厚度对称）。
            // 须排在 tab_position 之后——% 按 Tab 自身**主轴**尺寸换算（横向=layout.width、
            // 竖向=layout.height），标签条是 Tab 内部布局参数，不取父容器可用区。
            // 未声明时 tab_width 保持 None ⇒ strip_main_extent 回退组件主轴尺寸（零回归）。
            if let Some(av) = component.attributes.get("tab-width") {
                let main_axis = match tab.tab_position {
                    huiyu_gui_core::component::widget::tab::TabPosition::Left | huiyu_gui_core::component::widget::tab::TabPosition::Right => layout.height,
                    _ => layout.width,
                };
                // px/%/dp/pt 与串式写法的折算统一走 AttrValue::resolve_length_px（纯函数、可脱离工厂单测）。
                if let Some(px) = av.resolve_length_px(main_axis) {
                    tab.tab_width = Some(px.max(0.0));
                }
            }
            // 字符串 id：供 WidgetFactory::with_tab_by_id 命令式按 id 定位（如运行时切换 tab_position）
            if let Some(id) = get_attr_string(component, "id") {
                tab.id = id;
            }
            // 从子节点解析标签页（T4：命名内容模板池 + type 键 + first-child 包裹修复）
            let mut item_tpl: Option<huiyu_gui_ui::tree::tokenizer::Component> = None;
            // 把一段子节点集合折算为内容模板：单→直接取，多→包裹进 VLayout（修复仅首子被采用），空→自身
            let wrap_content = |c: &huiyu_gui_ui::tree::tokenizer::Component| -> huiyu_gui_ui::tree::tokenizer::Component {
                use huiyu_gui_ui::tree::tokenizer::Component as Cmp;
                match c.children.len() {
                    0 => c.clone(),
                    1 => c.children.first().unwrap().clone(),
                    _ => {
                        let mut v = Cmp::new("VLayout".to_string());
                        v.children = c.children.clone();
                        v
                    }
                }
            };
            for child in &component.children {
                match child.tag.as_str() {
                    // T1：标签项自定义模板（一段嵌入 DSL），整条标签栏共用；非标签页，采集后于循环后应用以折算各页宽度
                    "TabItemLayout" | "TabLabelTemplate" => {
                        // advice #33：`TabItemLayout` 是逻辑包裹标签，不是可绘制组件；
                        // 取其内容子树作为 item_template 根（单子直接取、多子包 VLayout），
                        // 否则 `render_tab_item` 会把它落进 `_ => render_child_component`
                        // 按 id 查不到 widget ⇒ 整条标签栏空白。
                        item_tpl = Some(wrap_content(child));
                    }
                    // advice §24：标签条左/上、右/下附加操作插槽（各取最后一个声明）。
                    "TabLeading" => tab.set_leading_slot(child.clone()),
                    "TabTrailing" => tab.set_trailing_slot(child.clone()),
                    // T4：命名内容模板入池（键=name/type/key），供 TabPage 以 type 引用、或 data 动态页实例化
                    "TabTemplate" | "PageTemplate" | "TabContentTemplate" => {
                        let name = get_attr_string(child, "name")
                            .or_else(|| get_attr_string(child, "type"))
                            .or_else(|| get_attr_string(child, "key"))
                            .unwrap_or_default();
                        if !name.is_empty() {
                            let content = wrap_content(child);
                            tab.register_template(&name, content);
                        }
                    }
                    "TabPage" | "TabItem" => {
                        let title = get_attr_string(child, "title")
                            .or_else(|| get_attr_string(child, "text"))
                            .or_else(|| get_attr_string(child, "label"))
                            .unwrap_or_default();
                        if title.is_empty() {
                            continue;
                        }
                        // 页签禁用（disabled="true"）：灰显不可点，其余页正常切换
                        let page_disabled = get_attr_bool(child, "disabled").unwrap_or(false);
                        let page_idx = if child.children.is_empty() {
                            // 无内联内容：带 type 键则引用命名模板（内容构建/渲染时惰性解析），否则空页仅标题
                            match get_attr_string(child, "type")
                                .or_else(|| get_attr_string(child, "template"))
                                .or_else(|| get_attr_string(child, "key"))
                            {
                                Some(k) => tab.add_page_with_type(&title, &k),
                                None => tab.add_page(&title),
                            }
                        } else {
                            // 有内联内容：单子直接取，多子包裹进 VLayout（first-child 包裹修复）
                            let content = wrap_content(child);
                            tab.add_page_with_template(&title, content)
                        };
                        if page_disabled {
                            tab.set_page_disabled(page_idx, true);
                        }
                        // 兼容字面 Bool 与布局绑定烘回的 String("true"/"false") 两种形态
                        let page_hidden = match child.attributes.get("hidden") {
                            Some(AttrValue::Bool(b)) => *b,
                            Some(AttrValue::String(s)) => s.trim().eq_ignore_ascii_case("true"),
                            _ => false,
                        };
                        if page_hidden {
                            tab.set_page_hidden(page_idx, true);
                        }
                        // 业务键值（`value` / `active-value`），供 `active-value` 与 `select_page_by_value` 定位
                        if let Some(v) = get_attr_string(child, "value")
                            .or_else(|| get_attr_string(child, "active-value"))
                            && let Some(mut page) = tab.page_mut(page_idx) {
                                page.value = v;
                            }
                        // 逐枚页签宽（`TabPage { width: 96 }`）
                        if let Some(w) = get_attr_float(child, "width") {
                            tab.set_page_width(page_idx, w);
                        }
                        // 逐页 header 模板变量（`TabPage { data-method: "GET" }` ⇒ `{{method}}`），
                        // 供 `TabItemLayout` 渲染方法徽标等复合页签内容（advice §23）。
                        let mut header_vars = std::collections::HashMap::new();
                        for (k, v) in &child.attributes {
                            if let Some(key) = k.strip_prefix("data-") {
                                let val = match v {
                                    AttrValue::String(s) | AttrValue::Color(s)
                                    | AttrValue::Template(s) => s.clone(),
                                    AttrValue::Bool(b) => b.to_string(),
                                    AttrValue::Number(n, _) => format!("{}", n),
                                    // advice #33：运行期 `data-*={{field}}` 由 attr_bindings 回灌，
                                    // 建件期不可把变量名当字面值塞进 header_vars（否则 pill 显示字段名）
                                    AttrValue::Interpolation(_) | AttrValue::Expression(_) => continue,
                                    _ => continue,
                                };
                                header_vars.insert(key.to_string(), val);
                            }
                        }
                        if !header_vars.is_empty() {
                            tab.set_tab_item_vars(page_idx, header_vars);
                        }
                    }
                    _ => {}
                }
            }

            // 建件完成后统一钳制 + 按 `active-value` 选中初始业务页
            tab.clamp_selection();
            if !tab.active_value.is_empty() {
                tab.select_page_by_value(&tab.active_value.clone());
            }

            // T1：应用标签项模板（此时所有页已加入，据模板重算各页宽度）
            if let Some(t) = item_tpl {
                tab.set_item_template(t);
            } else {
                // 无模板时按当前策略统一重算（ellipsis 溢出压缩也在此落地）
                tab.refresh_page_widths();
            }

            tracing::debug!("Created TabControl at ({}, {}) size ({}, {}) with {} pages",
                layout.x, layout.y, layout.width, layout.height, tab.get_page_count());
            Some(Arc::new(Mutex::new(Box::new(tab) as Box<dyn Widget>)))
}
